use std::collections::{BTreeMap, BTreeSet};

use sqlx::{PgPool, Postgres, Transaction};

use crate::core::calculate_orders::CalculateOrderTemplate;
use crate::db::postgres_calculate_material::PostgresCalculateMaterialStore;
use crate::core::order_edit::{
    OrderEditError as Error, OrderEditRestrictions, OrderEditSource, check_queue_position,
    validate_material_edit,
};
use crate::core::production_map::{
    ProductionMapDefinition, ProductionMapService, QueueActionActor,
    queue_state::ApparatusQueueOrderState,
};

impl From<sqlx::Error> for Error {
    fn from(error: sqlx::Error) -> Self {
        tracing::error!(?error, "opened order edit persistence failed");
        let code = error.as_database_error().and_then(|error| error.code());
        let (code, reason) = match code.as_deref() {
            Some("42501") => ("order_edit_database_permission", "Serverning bazaga ulanish hisobi buyurtmaga bog‘liq ma’lumotni o‘qish, yozish yoki saqlash paytida himoyalash amalini bajara olmadi. Administrator serverning baza ruxsatlari va migratsiyalarini tekshirishi kerak. Bu sizning hisobingiz yoki kiritgan KG qiymatingizdagi xato emas."),
            Some("55P03") => ("order_edit_database_busy", "Buyurtmaga bog‘liq ma’lumotlar boshqa amal tomonidan band qilingan. Server saqlash uchun ularning bo‘shashini kutdi, ammo kutish muddati tugadi. Birozdan keyin buyurtmani qayta ochib urinib ko‘ring."),
            Some("40P01" | "40001") => ("order_edit_database_conflict", "Buyurtmani saqlash boshqa bir vaqtda bajarilayotgan amal bilan to‘qnashdi. Baza ushbu tahrirni bekor qildi. Buyurtmani qayta ochib, o‘zgarishlarni yana saqlang."),
            Some("57014") => ("order_edit_database_timeout", "Bazada buyurtmani tekshirish yoki saqlash so‘rovi bajarilish vaqtida to‘xtatildi; so‘rov vaqti tugagan bo‘lishi mumkin. Buyurtmani qayta ochib holatini tekshiring."),
            Some("42P01" | "42703" | "42883") => ("order_edit_database_schema", "Server kodi kutayotgan baza jadvali, maydoni yoki funksiyasi mavjud emas. Administrator serverga mos baza migratsiyalarini o‘rnatishi kerak."),
            Some("23503") => ("order_edit_database_reference", "Buyurtma bog‘langan mahsulot, apparat yoki boshqa yozuv bazada topilmadi. Buyurtmani qayta oching; administrator uning bog‘lanishlarini tekshirishi kerak."),
            Some("23505") => ("order_edit_database_duplicate", "Saqlanayotgan buyurtma yoki unga bog‘liq yozuvning noyob qiymati bazada takrorlanyapti. Administrator takrorlangan yozuvni tekshirishi kerak."),
            Some("23514" | "23502" | "22003" | "22P02") => ("order_edit_database_value", "Buyurtmadagi qiymat bazaning majburiy maydon, son chegarasi yoki ma’lumot formati talabiga mos kelmadi. Administrator server logidagi maydon tafsilotini tekshirishi kerak."),
            Some(code) if code.starts_with("08") || matches!(code, "57P01" | "57P02" | "57P03" | "53300") => ("order_edit_database_unavailable", "Serverning baza bilan aloqasi uzildi yoki baza hozir ulanishni qabul qilmayapti. Administrator baza xizmatini tekshirishi kerak. Buyurtmani qayta ochib, saqlangan holatini tekshiring."),
            _ => match error {
                sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed | sqlx::Error::Io(_) | sqlx::Error::Tls(_) => ("order_edit_database_unavailable", "Server bazaga ulana olmadi yoki bo‘sh ulanishni o‘z vaqtida ololmadi. Administrator baza xizmatini tekshirishi kerak. Buyurtmani qayta ochib, saqlangan holatini tekshiring."),
                sqlx::Error::ColumnDecode { .. } | sqlx::Error::Decode(_) | sqlx::Error::ColumnNotFound(_) => ("order_edit_database_format", "Bazada saqlangan buyurtma ma’lumotining formati server kutayotgan formatga mos emas. Administrator saqlangan ma’lumot va server versiyasini tekshirishi kerak."),
                _ => ("order_edit_database_failed", "Buyurtmani bazada tekshirish yoki yozish vaqtida kutilmagan xato yuz berdi. Aniq texnik tafsilot server logiga yozildi; administrator buyurtma raqami va xato vaqtiga qarab uni tekshirishi kerak."),
            },
        };
        Self::Storage { code, message: reason.into() }
    }
}

fn invalid_stored_data(context: &str, error: serde_json::Error) -> Error {
    tracing::error!(context, ?error, "opened order edit data format failed");
    Error::Storage {
        code: "order_edit_database_format",
        message: format!("{context} server kutayotgan formatga mos emas. Administrator shu buyurtmaning bazada saqlangan ma’lumotlarini tekshirishi kerak."),
    }
}

pub(super) async fn load_source(
    tx: &mut Transaction<'_, Postgres>,
    id: &str,
) -> Result<OrderEditSource, Error> {
    let (map, calculation, revision) =
        sqlx::query_as::<_, (serde_json::Value, Option<serde_json::Value>, i64)>(
            "SELECT m.map_json, o.calculation_json, o.calculation_revision
         FROM mini_orders o JOIN mini_production_maps m ON m.id = o.id WHERE o.id = $1",
        )
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(Error::NotFound)?;
    let map: ProductionMapDefinition = serde_json::from_value(map)
        .map_err(|error| invalid_stored_data("Buyurtmaning ishlab chiqarish xaritasi", error))?;
    if id.starts_with("template-") || map.order_number.trim().is_empty() {
        return Err(Error::Locked("Faqat ochilgan buyurtmani tahrirlash mumkin"));
    }
    let mut template: CalculateOrderTemplate = match calculation {
        Some(value) => serde_json::from_value(value)
            .map_err(|error| invalid_stored_data("Buyurtmaning saqlangan hisob-kitobi", error))?,
        None => {
            // Legacy fallback only accepts an unambiguous order-specific input,
            // never another order with the same product code.
            let values = sqlx::query_scalar::<_, serde_json::Value>(
                "SELECT payload_json FROM mini_quick_order_templates
                 WHERE payload_json->>'source_map_id' IN ($1, 'template-' || $1)
                    OR (payload_json->>'order_number' = $2 AND $2 <> '')",
            )
            .bind(id)
            .bind(&map.order_number)
            .fetch_all(&mut **tx)
            .await?;
            let layers = sqlx::query_scalar::<_, serde_json::Value>(
                "SELECT layers_json FROM mini_order_products WHERE order_id = $1",
            )
            .bind(id)
            .fetch_all(&mut **tx)
            .await?;
            legacy_calculation(values, &map, &layers)?
        }
    };
    template.source_map_id = map.id.clone();
    template.order_number = map.order_number.clone();
    template.code = map.code.clone();
    template.kg = map.order_kg.unwrap_or(template.kg);
    let assignments = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT a.item_code, COALESCE(a.payload_json->>'item_name', ''),
                COALESCE(s.item_code, ''), COALESCE(s.item_name, '')
         FROM mini_raw_material_assignments a
         LEFT JOIN mini_raw_material_stock s ON lower(s.barcode) = lower(a.barcode)
         WHERE a.order_id = $1",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|(code, name, stock_code, stock_name)| vec![code, name, stock_code, stock_name])
    .collect::<Vec<_>>();
    let restrictions = OrderEditRestrictions::for_materials(&template, &assignments);
    Ok(OrderEditSource {
        map,
        template,
        revision,
        restrictions,
    })
}

fn legacy_calculation(
    values: Vec<serde_json::Value>,
    map: &ProductionMapDefinition,
    layers: &[serde_json::Value],
) -> Result<CalculateOrderTemplate, Error> {
    if values.is_empty() {
        return Err(Error::Locked(
            "Bu buyurtmaning dastlabki Calculate hisob-kitobi bazada saqlanmagan va unga mos shablon topilmadi. Bu hozir kiritgan ma’lumotlaringizdagi xato emas. Hisob-kitobni taxmin qilib o‘zgartirmaslik uchun tahrirlash bloklandi. Mas’ul administratorga buyurtma raqamini yuboring",
        ));
    }
    let candidates = values
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<CalculateOrderTemplate>, _>>()
        .map_err(|error| invalid_stored_data("Buyurtmaning eski hisob-kitob shabloni", error))?;
    // Order numbers are stronger evidence than reusable source-map links.
    // Never select by recency or product alone, and never fall back to a weaker
    // link when an explicit order-specific record exists but is incompatible.
    let has_exact_order = candidates
        .iter()
        .any(|t| t.order_number.trim() == map.order_number.trim());
    let same = |a: f64, b: f64| a.is_finite() && b.is_finite() && (a - b).abs() < 0.001;
    let same_optional = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (None, None) => true,
        _ => false,
    };
    let mut matches = Vec::new();
    for template in candidates {
        let identity_matches = if has_exact_order {
            template.order_number.trim() == map.order_number.trim()
        } else {
            template.order_number.trim().is_empty()
                && (template.source_map_id.trim() == map.id
                    || template.source_map_id.trim() == format!("template-{}", map.id))
        };
        let width = crate::core::formula::derive_width_mm(
            Some(template.frame_product_size_mm),
            Some(template.frame_count),
            Some(template.edge_allowance_mm),
        )
        .ok();
        if !identity_matches
            || template.item_code.trim() != map.product_code.trim()
            || template.product.trim() != map.title.trim()
            || !same_optional(width, map.width_mm)
            || template.roll_count != map.roll_count
            || !same_optional(template.print_val_size_mm, map.print_val_size_mm)
            || (template.kg != 0.0 && !map.order_kg.is_some_and(|kg| same(template.kg, kg)))
            || layers.len() != 1
            || layers[0]
                != serde_json::to_value(template.effective_layers()).map_err(|_| Error::Store)?
        {
            continue;
        }
        matches.push(template);
    }
    match matches.len() {
        0 => Err(Error::Locked(
            "Buyurtmaning Calculate shablonlari topildi, lekin order raqami, mahsulot, o‘lcham, rang yoki materiallari saqlangan buyurtmaga mos kelmadi. Noto‘g‘ri hisob-kitobni yuklamaslik uchun tahrirlash bloklandi. Mas’ul administrator buyurtma va shablonlarni tekshirishi kerak",
        )),
        1 => matches.pop().ok_or(Error::Store),
        _ => Err(Error::Locked(
            "Bu buyurtmaga mos bir nechta Calculate shabloni topildi. Order raqami, o‘lcham va materiallar bo‘yicha ham yagona nusxani ajratib bo‘lmadi. Tahrirlash uchun mas’ul administrator buyurtma va shablon bog‘lanishini tekshirishi kerak",
        )),
    }
}

// All of these tables remain locked during save. Only pure material
// attachment/detachment is exempted from the history gate below.
const ACTIVITY_TABLES: &[&str] = &[
    "mini_queue_action_events",
    "mini_order_run_sessions",
    "mini_order_progress_events",
    "mini_progress_batches",
    "mini_raw_material_assignments",
    "mini_raw_material_events",
    "mini_opening_wip_intakes",
    "mini_opening_wip_batches",
    "mini_order_control_states",
    "mini_order_freeze_requests",
    "mini_apparatus_order_transfers",
    "mini_production_order_lifecycle_events",
    "mini_apparatus_schedule_reservations",
    "mini_qolip_order_notes",
    "mini_finished_goods_stock",
    "mini_laminatsiya_astatka_reports",
    "mini_rezka_astatka_reports",
    "mini_bosma_astatka_reports",
    "mini_preparation_operations",
    "mini_returned_paint_images",
    "mini_returned_paint_requests",
];

fn activity_reason(table: &str) -> &'static str {
    match table {
        "mini_queue_action_events" => {
            "Buyurtma bo‘yicha apparat navbatida amal bajarilgan. Navbat amallari tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_order_run_sessions" => {
            "Buyurtmada apparatdagi ish sessiyasi ochilgan. Ish keyin to‘xtatilgan yoki tugatilgan bo‘lsa ham tahrirlash taqiqlangan"
        }
        "mini_order_progress_events" | "mini_progress_batches" => {
            "Buyurtmada ishlab chiqarish natijasi yoki WIP partiyasi qayd etilgan. Ishlab chiqarish tarixini tekshiring. Harakat boshlangan buyurtmani tahrirlash taqiqlangan"
        }
        "mini_raw_material_assignments" | "mini_raw_material_events" => {
            "Buyurtmada xomashyo ishlatish yoki ombor harakati qayd etilgan. Oddiy ulash/ajratishdan tashqari xomashyo tarixi mavjud buyurtmani tahrirlash taqiqlangan"
        }
        "mini_opening_wip_intakes" | "mini_opening_wip_batches" => {
            "Buyurtmada boshlang‘ich yarim tayyor mahsulot (opening WIP) ochilgan. Opening WIP tarixini tekshiring. Keyin bekor qilingan bo‘lsa ham tahrirlash taqiqlangan"
        }
        "mini_order_control_states" | "mini_order_freeze_requests" => {
            "Buyurtmada muzlatish yoki boshqaruv holati qayd etilgan. Buyurtma holati tarixini tekshiring. Holat keyin tiklangan bo‘lsa ham tahrirlash taqiqlangan"
        }
        "mini_apparatus_order_transfers" => {
            "Buyurtmani boshqa apparatga ko‘chirish qayd etilgan. Ko‘chirish tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_production_order_lifecycle_events" => {
            "Buyurtmaning ishlab chiqarish holati o‘zgartirilgan. Buyurtma tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_apparatus_schedule_reservations" => {
            "Buyurtma uchun apparatda ishlab chiqarish vaqti band qilingan. Ish jadvalini tekshiring. Bandlov keyin bekor qilingan bo‘lsa ham uning tarixi tahrirlashni bloklaydi"
        }
        "mini_qolip_order_notes" => {
            "Buyurtma bo‘yicha qolip bo‘limida yozuv kiritilgan. Qolip bo‘limidagi buyurtma yozuvini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_finished_goods_stock" => {
            "Buyurtma bo‘yicha tayyor mahsulot ombor yozuvi mavjud. Tayyor mahsulot tarixini tekshiring. Bunday buyurtmani tahrirlash taqiqlangan"
        }
        "mini_laminatsiya_astatka_reports" => {
            "Buyurtmada laminatsiya qoldig‘i hisoboti kiritilgan. Laminatsiya tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_rezka_astatka_reports" => {
            "Buyurtmada Rezka qoldig‘i hisoboti kiritilgan. Rezka tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_bosma_astatka_reports" => {
            "Buyurtmada bosma qoldig‘i hisoboti kiritilgan. Bosma tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        "mini_preparation_operations" => {
            "Buyurtmada tayyorlov amali qayd etilgan. Tayyorlov bo‘limidagi buyurtma tarixini tekshiring. Harakat boshlangan buyurtmani tahrirlash taqiqlangan"
        }
        "mini_returned_paint_images" | "mini_returned_paint_requests" => {
            "Buyurtmada bo‘yoq qaytarish yozuvi mavjud. Bo‘yoq qaytarish tarixini tekshiring. Harakat tarixi bor buyurtmani tahrirlash taqiqlangan"
        }
        _ => {
            "Buyurtmada harakat tarixi mavjud. Mas’ul administrator buyurtma tarixini tekshirishi kerak. Tahrirlash taqiqlangan"
        }
    }
}

pub(super) async fn check_eligible(
    tx: &mut Transaction<'_, Postgres>,
    id: &str,
) -> Result<(), Error> {
    let pristine = sqlx::query_scalar::<_, bool>(
        "SELECT lifecycle_status = 'released' AND lifecycle_version = 0
         FROM mini_production_maps WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(Error::NotFound)?;
    if !pristine {
        return Err(Error::Locked(
            "Buyurtmaning ishlab chiqarish holati avval o‘zgartirilgan yoki hali chiqarilgan holatda emas. Buyurtma tarixini tekshiring. Faqat hech qanday harakat boshlanmagan buyurtmani tahrirlash mumkin",
        ));
    }
    for table in ACTIVITY_TABLES {
        if *table == "mini_raw_material_assignments" {
            continue;
        }
        let query = if *table == "mini_raw_material_events" {
            // NULL/legacy/unrecognized events fail closed. Usage and reversed
            // consumption still block edits, even when their net quantity is 0.
            "SELECT EXISTS(SELECT 1 FROM mini_raw_material_events WHERE order_id = $1
             AND (event_type IN ('order_reserved', 'order_unreserved')
                  AND source_type = 'order_assignment' AND qty_delta = 0
                  AND stock_status_before = 'available'
                  AND stock_status_after = 'available') IS NOT TRUE)".to_string()
        } else {
            format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE order_id = $1)")
        };
        if sqlx::query_scalar::<_, bool>(&query)
            .bind(id)
            .fetch_one(&mut **tx)
            .await?
        {
            return Err(Error::Locked(activity_reason(table)));
        }
    }
    let (work_started, material_unavailable, has_preflight) =
        sqlx::query_as::<_, (bool, bool, bool)>(
        "SELECT EXISTS(
             SELECT 1 FROM mini_queue_states q WHERE q.order_id = $1 AND q.state <> 'pending'
             AND (q.state <> 'print_preflight' OR NOT EXISTS(
                 SELECT 1 FROM mini_print_preflight_holds h WHERE h.order_id = q.order_id
                 AND h.canonical_apparatus_id = q.canonical_apparatus_id
                 AND h.status IN ('running', 'passed')))),
         EXISTS(SELECT 1 FROM mini_raw_material_stock WHERE reserved_order_id = $1)
         OR EXISTS(
             SELECT 1 FROM mini_raw_material_assignments a
             LEFT JOIN mini_raw_material_stock s ON lower(s.barcode) = lower(a.barcode)
             WHERE a.order_id = $1 AND (s.id IS NULL OR s.status <> 'available'
                 OR s.reserved_order_id <> '' OR NOT (s.qty > 0 AND s.qty < 'Infinity'::float8))),
         EXISTS(SELECT 1 FROM mini_queue_states WHERE order_id = $1 AND state = 'print_preflight')",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    if work_started {
        return Err(Error::Locked(
            "Buyurtma apparatda kutish holatida emas: ish boshlangan yoki holati o‘zgartirilgan. Apparatdagi buyurtma holatini tekshiring. Bunday buyurtmani tahrirlash taqiqlangan",
        ));
    }
    if material_unavailable {
        return Err(Error::Locked(
            "Ulangan xomashyo ishlatishga olingan, tugagan yoki ombordagi yozuvi mavjud emas. Xomashyo holatini tekshiring. Faqat ishlatish boshlanmagan xomashyo bilan buyurtmani tahrirlash mumkin",
        ));
    }
    // A colour trial reserves the apparatus and becomes first actionable, but
    // has no production session or material use. The history/state guards
    // above remain authoritative, including at save time under database locks.
    if has_preflight {
        Ok(())
    } else {
        check_queues(tx, id).await
    }
}

async fn check_queues(tx: &mut Transaction<'_, Postgres>, id: &str) -> Result<(), Error> {
    let maps = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT map_json FROM mini_production_maps ORDER BY updated_at DESC, id ASC",
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(serde_json::from_value)
    .collect::<Result<Vec<ProductionMapDefinition>, _>>()
    .map_err(|error| invalid_stored_data("Navbatdagi buyurtmalarning ishlab chiqarish xaritasi", error))?;
    let sequences = sqlx::query_as::<_, (String, serde_json::Value)>(
        "SELECT canonical_apparatus_id, order_ids FROM mini_queue_sequences",
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .map(|(key, value)| serde_json::from_value::<Vec<String>>(value).map(|ids| (key, ids)))
    .collect::<Result<BTreeMap<_, _>, _>>()
    .map_err(|error| invalid_stored_data("Apparatdagi buyurtmalar ketma-ketligi", error))?;
    let frozen = sqlx::query_scalar::<_, String>(
        "SELECT order_id FROM mini_order_control_states WHERE state = 'frozen'",
    )
    .fetch_all(&mut **tx)
    .await?
    .into_iter()
    .collect::<BTreeSet<_>>();
    let sequences =
        ProductionMapService::effective_apparatus_sequences_for_maps(&maps, &sequences, &frozen);
    let mut states: BTreeMap<String, BTreeMap<String, ApparatusQueueOrderState>> = BTreeMap::new();
    for (apparatus, order, state) in sqlx::query_as::<_, (String, String, String)>(
        "SELECT canonical_apparatus_id, order_id, state FROM mini_queue_states",
    )
    .fetch_all(&mut **tx)
    .await?
    {
        states.entry(apparatus).or_default().insert(
            order,
            ApparatusQueueOrderState::parse(&state).ok_or_else(|| Error::Storage {
                code: "order_edit_database_format",
                message: "Apparat navbatida server tanimaydigan buyurtma holati saqlangan. Administrator navbatdagi holatlarni tekshirishi kerak.".into(),
            })?,
        );
    }
    let map = maps
        .iter()
        .find(|map| map.id == id)
        .ok_or(Error::NotFound)?;
    check_queue_position(map, &sequences, &states)
}

pub(super) async fn save(
    pool: &PgPool,
    original: &OrderEditSource,
    map: &ProductionMapDefinition,
    template: &CalculateOrderTemplate,
    actor: &QueueActionActor,
) -> Result<OrderEditSource, Error> {
    let mut tx = pool.begin().await?;
    // A bounded, short critical section also excludes writers from other
    // backend processes. In-process production actions share the service guard.
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await?;
    sqlx::query("SET LOCAL statement_timeout = '10s'")
        .execute(&mut *tx)
        .await?;
    super::super::postgres_production_map::lock_order_for_edit_tx(&mut tx, &original.map.id)
        .await?;
    sqlx::query("LOCK TABLE mini_production_maps, mini_orders, mini_queue_sequences, mini_queue_states IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx).await?;
    for table in ACTIVITY_TABLES.iter().copied().chain([
        "mini_raw_material_stock",
        "mini_order_products",
        "mini_quick_order_templates",
    ]) {
        if matches!(table, "mini_raw_material_events" | "mini_preparation_operations") {
            // The narrowly scoped definer only locks these append-only tables;
            // it does not grant permission to alter their historical records.
            sqlx::query("SELECT public.mini_lock_order_edit_history($1)")
                .bind(table)
                .execute(&mut *tx)
                .await?;
        } else {
            sqlx::query(&format!("LOCK TABLE public.{table} IN SHARE ROW EXCLUSIVE MODE"))
                .execute(&mut *tx)
                .await?;
        }
    }
    let current = load_source(&mut tx, &original.map.id).await?;
    if current.revision != original.revision
        || current.map != original.map
        || current.template != original.template
    {
        return Err(Error::Conflict);
    }
    if map.id != current.map.id
        || map.code != current.map.code
        || map.order_number != current.map.order_number
    {
        return Err(Error::Conflict);
    }
    check_eligible(&mut tx, &map.id).await?;
    validate_material_edit(&current, template)?;
    if current.restrictions.dimensions_locked && current.map.width_mm != map.width_mm {
        return Err(Error::Locked("Xomashyo ulangan buyurtmaning umumiy enini o‘zgartirib bo‘lmaydi"));
    }
    // updated_at is also the implicit queue ordering key. Editing must not
    // move the order (or other orders) when no explicit sequence was saved.
    let queue_position = sqlx::query_scalar::<_, String>(
        "SELECT updated_at::text FROM mini_production_maps WHERE id = $1",
    )
    .bind(&map.id)
    .fetch_one(&mut *tx)
    .await?;
    super::super::postgres_production_map::save_edited_map_tx(&mut tx, map).await?;
    if crate::core::order_edit::print_preflight_requires_recheck(&current.template, template) {
        // The shared order advisory lock also serializes preflight decisions
        // and Start. Retain the reservation, but retire the old specification's
        // decision version. Quantity-only edits preserve the colour result.
        sqlx::query(
            "UPDATE mini_print_preflight_holds h SET status = 'running', revision = revision + 1,
             actor_role = $2, actor_ref = $3, actor_display_name = $4,
             updated_at_unix = EXTRACT(EPOCH FROM now())::BIGINT
             WHERE h.order_id = $1 AND h.status IN ('running', 'passed')
             AND EXISTS(SELECT 1 FROM mini_queue_states q WHERE q.order_id = h.order_id
                 AND q.canonical_apparatus_id = h.canonical_apparatus_id AND q.state = 'print_preflight')",
        )
        .bind(&map.id)
        .bind(&actor.role)
        .bind(&actor.ref_)
        .bind(&actor.display_name)
        .execute(&mut *tx)
        .await?;
    }
    let payload = serde_json::to_value(template).map_err(|_| Error::Store)?;
    let audit = serde_json::json!({ "actor": actor, "before": current.template, "after": template, "revision": current.revision + 1, "restrictions": current.restrictions });
    sqlx::query("UPDATE mini_orders SET calculation_json = $2, calculation_revision = calculation_revision + 1,
        calculation_edit_log = calculation_edit_log || jsonb_build_array($3::jsonb || jsonb_build_object('at', now())) WHERE id = $1")
        .bind(&map.id).bind(payload).bind(audit).execute(&mut *tx).await?;
    super::save_order_tx(&mut tx, map, template)
        .await
        .map_err(|_| Error::Store)?;
    sqlx::query("UPDATE mini_production_maps SET updated_at = $2::text::timestamptz WHERE id = $1")
        .bind(&map.id)
        .bind(queue_position)
        .execute(&mut *tx)
        .await?;
    // An editable layer may now use an already assigned material family.
    // Return restrictions calculated for the newly saved layer list as well.
    let saved = load_source(&mut tx, &map.id).await?;
    tx.commit().await?;
    Ok(saved)
}

pub(super) async fn apply_scanned_roll_plan(
    pool: &PgPool,
    order_id: &str,
    apparatus: &str,
    scanned_barcodes: &[String],
    is_print_stage: bool,
    actor: &QueueActionActor,
) -> Result<bool, crate::core::mini_orders::MiniOrderError> {
    let order_id = order_id.trim();
    let apparatus = apparatus.trim();
    if order_id.is_empty() || order_id.starts_with("template-") || scanned_barcodes.is_empty() {
        return Ok(false);
    }
    let normalized_barcodes: Vec<String> = scanned_barcodes
        .iter()
        .map(|barcode| barcode.trim().to_ascii_lowercase())
        .filter(|barcode| !barcode.is_empty())
        .collect();
    if normalized_barcodes.is_empty() {
        return Ok(false);
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    sqlx::query("SET LOCAL lock_timeout = '5s'")
        .execute(&mut *tx)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    super::super::postgres_production_map::lock_order_for_edit_tx(&mut tx, order_id)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;

    let has_stage_progress: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM mini_progress_batches
            WHERE order_id = $1 AND lower(btrim(apparatus)) = lower($2)
         )",
    )
    .bind(order_id)
    .bind(apparatus)
    .fetch_one(&mut *tx)
    .await
    .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    if has_stage_progress {
        tx.commit()
            .await
            .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
        return Ok(false);
    }

    let Some((map_value, calculation_value, queue_position)) =
        sqlx::query_as::<_, (serde_json::Value, Option<serde_json::Value>, String)>(
            "SELECT m.map_json, o.calculation_json, m.updated_at::text
             FROM mini_orders o
             JOIN mini_production_maps m ON m.id = o.id
             WHERE o.id = $1",
        )
        .bind(order_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?
    else {
        return Ok(false);
    };
    let Some(calculation_value) = calculation_value else {
        return Ok(false);
    };
    let mut map: ProductionMapDefinition = serde_json::from_value(map_value)
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let original_template: CalculateOrderTemplate = serde_json::from_value(calculation_value)
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let layers = original_template.effective_layers();
    if !layers
        .iter()
        .any(crate::core::formula::LayerInput::has_alternatives)
    {
        return Ok(false);
    }

    let scan_rows = sqlx::query_as::<_, (String, String, Option<f64>)>(
        "SELECT COALESCE(NULLIF(btrim(s.item_code), ''), a.item_code, ''),
                COALESCE(NULLIF(btrim(s.item_name), ''), a.payload_json->>'item_name', ''),
                s.micron::double precision
         FROM unnest($1::text[]) AS scanned(barcode)
         LEFT JOIN mini_raw_material_stock s ON lower(btrim(s.barcode)) = scanned.barcode
         LEFT JOIN mini_raw_material_assignments a
           ON lower(btrim(a.barcode)) = scanned.barcode AND a.order_id = $2",
    )
    .bind(&normalized_barcodes)
    .bind(order_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;

    let scans: Vec<crate::core::formula::ScannedRollSpec> = scan_rows
        .into_iter()
        .map(|(item_code, item_name, micron)| crate::core::formula::ScannedRollSpec {
            item_code,
            item_name,
            micron,
        })
        .filter(|scan| !scan.item_code.trim().is_empty() || !scan.item_name.trim().is_empty())
        .collect();

    if scans.is_empty() {
        return Ok(false);
    }
    let catalog = PostgresCalculateMaterialStore::list_on(&mut tx)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let Some(updated_layers) = crate::core::formula::select_planned_layers_from_scans(
        &layers,
        &scans,
        &catalog,
        is_print_stage,
    ) else {
        return Ok(false);
    };

    let mut updated_template = original_template.clone();
    updated_template.layers = updated_layers;
    let updated_template = crate::core::calculate_orders::hydrate_template_layers(updated_template);
    let calc_response = crate::core::formula::calculate_with_material_catalog(
        crate::core::formula::CalculateRequest {
            products: updated_template.products.clone(),
            kg: Some(map.order_kg.unwrap_or(updated_template.kg)),
            frame_product_size_mm: Some(updated_template.frame_product_size_mm),
            frame_count: Some(updated_template.frame_count),
            edge_allowance_mm: Some(updated_template.edge_allowance_mm),
            waste_percent: Some(updated_template.waste_percent),
            roll_count: updated_template.roll_count,
            layers: updated_template.effective_layers(),
            ..crate::core::formula::CalculateRequest::default()
        },
        &catalog,
    )
    .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let Some(planned_length) = calc_response
        .results
        .first()
        .map(|result| result.rounded_length)
    else {
        return Ok(false);
    };
    map.base_length = Some(planned_length);

    super::super::postgres_production_map::save_edited_map_tx(&mut tx, &map)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let payload = serde_json::to_value(&updated_template)
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    let audit = serde_json::json!({
        "source": "apparatus_material_scan",
        "apparatus": apparatus,
        "barcodes": scanned_barcodes,
        "actor": actor,
        "before": original_template,
        "after": updated_template,
    });
    sqlx::query(
        "UPDATE mini_orders
         SET calculation_json = $2,
             calculation_revision = calculation_revision + 1,
             calculation_edit_log = calculation_edit_log || jsonb_build_array($3::jsonb || jsonb_build_object('at', now()))
         WHERE id = $1",
    )
    .bind(&map.id)
    .bind(payload)
    .bind(audit)
    .execute(&mut *tx)
    .await
    .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    super::save_order_tx(&mut tx, &map, &updated_template).await?;
    sqlx::query("UPDATE mini_production_maps SET updated_at = $2::text::timestamptz WHERE id = $1")
        .bind(&map.id)
        .bind(queue_position)
        .execute(&mut *tx)
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    tx.commit()
        .await
        .map_err(|_| crate::core::mini_orders::MiniOrderError::StoreFailed)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
