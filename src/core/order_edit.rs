use serde::{Deserialize, Serialize};

use super::calculate_orders::CalculateOrderTemplate;
use super::production_map::ProductionMapDefinition;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderEditSource {
    pub map: ProductionMapDefinition,
    pub template: CalculateOrderTemplate,
    pub revision: i64,
    #[serde(default)]
    pub restrictions: OrderEditRestrictions,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderEditRestrictions {
    pub locked_layer_indices: Vec<usize>,
    pub dimensions_locked: bool,
    pub layer_structure_locked: bool,
    pub unresolved_materials: bool,
}

impl OrderEditRestrictions {
    /// Inventory assignments have no layer ID. Lock every matching layer of a
    /// material family; an unknown family must never unlock a possible match.
    pub(crate) fn for_materials(
        template: &CalculateOrderTemplate,
        assignments: &[Vec<String>],
    ) -> Self {
        if assignments.is_empty() {
            return Self::default();
        }
        let layers = template.effective_layers();
        let mut locked = std::collections::BTreeSet::new();
        let mut unresolved_materials = false;
        for identities in assignments {
            let matches: Vec<_> = layers
                .iter()
                .enumerate()
                .filter_map(|(index, layer)| {
                    let alternatives = layer.effective_alternatives();
                    identities
                        .iter()
                        .any(|identity| {
                            material_identity_matches(identity, &layer.material_id)
                                || material_identity_matches(identity, &layer.material)
                                || alternatives.iter().any(|alt| {
                                    material_identity_matches(identity, &alt.material_id)
                                        || material_identity_matches(identity, &alt.material)
                                })
                        })
                        .then_some(index)
                })
                .collect();
            if matches.is_empty() {
                unresolved_materials = true;
                locked.extend(0..layers.len());
            } else {
                locked.extend(matches);
            }
        }
        Self {
            locked_layer_indices: locked.into_iter().collect(),
            dimensions_locked: true,
            layer_structure_locked: true,
            unresolved_materials,
        }
    }
}

pub(crate) fn material_identity_matches(identity: &str, material: &str) -> bool {
    let normalize = |value: &str| value.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let identity = normalize(identity);
    let material = normalize(material);
    if material.is_empty() {
        return false;
    }
    if identity == material {
        return true;
    }
    // Legacy roll names can be "CPP 1000/35". Only a complete, numeric
    // width/micron suffix is accepted, never a substring (PE != PET).
    let Some(suffix) = identity.strip_prefix(&format!("{material} ")) else {
        return false;
    };
    let Some((width, micron)) = suffix.split_once('/') else {
        return false;
    };
    let positive = |value: &str| {
        let value = value.trim().replace(',', ".");
        !value.is_empty()
            && value.chars().all(|c| c.is_ascii_digit() || c == '.')
            && value.parse::<f64>().is_ok_and(|n| n.is_finite() && n > 0.0)
    };
    positive(width) && positive(micron)
}

/// Called with the server's current policy, including again under DB locks.
/// The policy echoed by a client is never used to authorize a change.
pub(crate) fn validate_material_edit(
    source: &OrderEditSource,
    template: &CalculateOrderTemplate,
) -> Result<(), OrderEditError> {
    let original = &source.template;
    let restrictions = &source.restrictions;
    let before = original.effective_layers();
    let after = template.effective_layers();
    if restrictions.layer_structure_locked && before.len() != after.len() {
        return Err(OrderEditError::Locked(
            "Xomashyo ulangan buyurtmada qatlam qo‘shish yoki olib tashlash mumkin emas. Ulanmagan qatlamning material turi va mikronini o‘zgartirish mumkin",
        ));
    }
    for &index in &restrictions.locked_layer_indices {
        let same_material_spec = before.get(index).zip(after.get(index)).is_some_and(|(before, after)| {
            before.material_id == after.material_id
                && before.material == after.material
                && before.micron == after.micron
                && before.effective_alternatives() == after.effective_alternatives()
        });
        if !same_material_spec {
            return Err(OrderEditError::Invalid(format!(
                "{}-qatlamga xomashyo ulangan yoki bog‘lanishini aniq ajratib bo‘lmadi. Bu qatlamning material turi, mikroni va o‘rnini o‘zgartirib bo‘lmaydi. Buyurtmani qayta ochib joriy cheklovlarni tekshiring",
                index + 1,
            )));
        }
    }
    if restrictions.dimensions_locked
        && (original.frame_product_size_mm != template.frame_product_size_mm
            || original.frame_count != template.frame_count
            || original.edge_allowance_mm != template.edge_allowance_mm
            || original.products != template.products)
    {
        return Err(OrderEditError::Locked(
            "Xomashyo ulangan buyurtmada kadr eni, kadr soni, chet qo‘shimchasi va mahsulotlar joylashuvini o‘zgartirib bo‘lmaydi: bu qiymatlar ulangan rulonlarning eniga bog‘liq",
        ));
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum OrderEditError {
    #[error("Buyurtma bazada topilmadi. Buyurtmalar ro‘yxatini yangilang")]
    NotFound,
    #[error("{0}")]
    Locked(&'static str),
    #[error(
        "Tahrirlash oynasi ochilgandan keyin buyurtma ma’lumotlari o‘zgargan. Eski ma’lumotlar bilan saqlash bloklandi. Buyurtmani qayta ochib, o‘zgarishlarni yangidan kiriting"
    )]
    Conflict,
    #[error("{0}")]
    Invalid(String),
    #[error("{message}")]
    Storage {
        code: &'static str,
        message: String,
    },
    #[error(
        "Server buyurtmaning tahrirlash ma’lumotlarini o‘qiy yoki saqlay olmadi. Bu kiritgan ma’lumotlaringizdagi xato emas. Buyurtmani qayta ochib holatini tekshiring; muammo takrorlansa mas’ul administratorga murojaat qiling"
    )]
    Store,
}

pub(crate) fn check_queue_position(
    map: &ProductionMapDefinition,
    sequences: &std::collections::BTreeMap<String, Vec<String>>,
    states: &std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<
            String,
            super::production_map::queue_state::ApparatusQueueOrderState,
        >,
    >,
) -> Result<(), OrderEditError> {
    use super::production_map::{chain, queue_state::first_actionable_order_id};
    // Only entry stages can start this untouched order. A downstream queue
    // head still waits for its physical predecessors and must not block edits.
    let initial_apparatuses = chain::linear_work_stages(map)
        .into_iter()
        .filter(|stage| chain::previous_work_stages_for_node(map, &stage.node_id).is_empty())
        .filter_map(|stage| stage.apparatus_id)
        .collect::<std::collections::BTreeSet<_>>();
    let order_id = map.id.as_str();
    for (apparatus, sequence) in sequences {
        if !initial_apparatuses.contains(apparatus) {
            continue;
        }
        let empty = std::collections::BTreeMap::new();
        if sequence.first().is_some_and(|id| id == order_id)
            || first_actionable_order_id(sequence, states.get(apparatus).unwrap_or(&empty))
                == Some(order_id)
        {
            return Err(OrderEditError::Locked(
                "Buyurtma production mapdagi boshlang‘ich apparat navbatida birinchi yoki ishga tushirish uchun birinchi hisoblanadi. Boshlang‘ich bosqichdagi navbatini tekshiring. Faqat birinchi bo‘lmagan va hech qanday harakat boshlanmagan buyurtmani tahrirlash mumkin",
            ));
        }
    }
    Ok(())
}

impl From<super::production_map::ProductionMapError> for OrderEditError {
    fn from(error: super::production_map::ProductionMapError) -> Self {
        use super::production_map::ProductionMapError;
        match error {
            ProductionMapError::MapNotFound => Self::NotFound,
            ProductionMapError::StoreFailed => Self::Store,
            _ => Self::Invalid(error.to_string()),
        }
    }
}

/// The edit changes calculation inputs, never the route. Reject inputs that
/// require a different operation or cannot fit any existing route candidate.
pub(crate) fn prepare_route(
    original: &CalculateOrderTemplate,
    template: &CalculateOrderTemplate,
    map: &mut ProductionMapDefinition,
    apparatus: &[super::apparatus_standard::RuntimeApparatusConfiguration],
) -> Result<(), OrderEditError> {
    use super::apparatus_standard::{
        ExecutionOperation as Operation, ProcessTechnology as Technology,
    };
    use super::production_map::{ProductionMapNodeKind, automatic, pechat};
    let invalid = |reason: &str| OrderEditError::Invalid(reason.into());
    if original.status.trim().to_lowercase() != template.status.trim().to_lowercase() {
        return Err(invalid(
            "Buyurtma turi o‘zgartirilgan. Mavjud production mapni saqlash uchun Paket/Rulon/Flexo turini avvalgi qiymatiga qaytaring",
        ));
    }
    if (original.effective_layers().len() > 1) != (template.effective_layers().len() > 1) {
        return Err(invalid(
            "Material qatlamlari o‘zgarishi laminatsiya yo‘nalishini o‘zgartirishni talab qiladi. Mavjud production map bilan tahrirlash uchun bir qatlamli/ko‘p qatlamli tuzilishni avvalgidek qoldiring",
        ));
    }
    if original.production_options != template.production_options {
        return Err(invalid(
            "Bosma usuli, sovuq yelim yoki diametr sozlamalari o‘zgartirilgan. Ular mavjud production mapga bog‘langan. Ushbu sozlamalarni avvalgi qiymatlariga qaytaring",
        ));
    }
    if !template.frame_count.is_finite()
        || template.frame_count <= 0.0
        || template.frame_count.fract() != 0.0
        || template.frame_count > 1024.0
    {
        return Err(invalid(
            "Kadr soni noto‘g‘ri. 1 dan 1024 gacha butun son kiriting",
        ));
    }
    if template.roll_count.is_none_or(|count| count <= 0) {
        return Err(invalid(
            "Rang soni kiritilmagan yoki 0 dan katta emas. 0 dan katta rang sonini kiriting",
        ));
    }
    let catalog = apparatus
        .iter()
        .map(|a| (a.runtime.apparatus_id.clone(), a))
        .collect::<std::collections::BTreeMap<_, _>>();
    let cut_ids = apparatus
        .iter()
        .filter(|a| a.runtime.execution_profile.operation == Operation::Cut)
        .map(|a| a.runtime.apparatus_id.clone())
        .collect();
    for node in map
        .nodes
        .iter()
        .filter(|n| n.kind == ProductionMapNodeKind::Apparatus)
    {
        let stage_error = |reason: &str| invalid(&format!("«{}» bosqichi: {reason}", node.title));
        let id = node.canonical_apparatus_id().ok_or_else(|| stage_error("apparat identifikatori yo‘q. Mas’ul administrator production mapdagi apparat bog‘lanishini tekshirishi kerak"))?;
        let canonical = catalog.get(&id).ok_or_else(|| stage_error("apparat katalogdan topilmadi. Mas’ul administrator apparat sozlamalarini tekshirishi kerak"))?;
        if !canonical.has_coherent_source() || !canonical.is_active() {
            return Err(stage_error(
                "apparat faol emas yoki sozlamalari mos emas. Mas’ul administrator apparat sozlamalarini tekshirishi kerak",
            ));
        }
        let profile = &canonical.runtime.execution_profile;
        if profile.operation == Operation::Cut
            && !node.rezka_frame_groups.is_empty()
            && (node.rezka_frame_groups.iter().any(|n| *n <= 0)
                || node
                    .rezka_frame_groups
                    .iter()
                    .try_fold(0_i64, |sum, n| sum.checked_add(*n))
                    != node.rezka_kadr_count)
        {
            return Err(stage_error(
                "Rezka kadr guruhlari jami bosqichdagi kadr soniga teng emas. Mas’ul administrator production mapdagi Rezka bo‘linishini tekshirishi kerak",
            ));
        }
        if profile.operation == Operation::Print && !node.flexo_lak {
            if let Some(options) = &template.production_options {
                let technology = match options.print_method {
                    automatic::PrintMethod::Flexo => Technology::Flexographic,
                    automatic::PrintMethod::Metal => Technology::Rotogravure,
                };
                if profile.technology != technology {
                    return Err(stage_error(
                        "tanlangan bosma usuli bu apparatga mos emas. Bosma usulini avvalgi qiymatiga qaytaring",
                    ));
                }
            }
            let width = template
                .print_val_size_mm
                .unwrap_or(if template.products.is_empty() {
                    template.frame_product_size_mm * template.frame_count
                } else { crate::core::order_layout::useful_width(&template.products) });
            if !pechat::apparatus_profile_can_handle_order(
                canonical,
                template.roll_count,
                Some(width),
            ) {
                return Err(stage_error(
                    "kiritilgan rang soni yoki bosma eni apparat imkoniyatiga mos emas. Rang soni, val o‘lchami va kadr enini tekshiring",
                ));
            }
            if profile.technology != Technology::Flexographic {
                let colors = pechat::pechat_color_stations(canonical).ok_or_else(|| stage_error("apparatning rang stansiyalari sozlanmagan. Mas’ul administrator apparat sozlamalarini tekshirishi kerak"))?;
                if !pechat::pechat_can_handle_order(
                    colors,
                    template.roll_count,
                    template.print_val_size_mm.or(map.width_mm),
                ) {
                    return Err(stage_error(
                        "kiritilgan rang soni yoki val o‘lchami bosma apparatga mos emas. Rang soni va val o‘lchamini tekshiring",
                    ));
                }
            }
        } else {
            let widths = automatic::stage_input_widths(map, &node.id, &cut_ids);
            if widths.is_empty()
                || widths.into_iter().any(|width| {
                    !pechat::apparatus_profile_can_handle_order(canonical, None, Some(width))
                        || (profile.operation == Operation::Laminate
                            && !automatic::lamination_fits(canonical, width))
                })
            {
                return Err(stage_error(
                    "hisoblangan material eni apparat yoki laminatsiya chegaralariga mos emas, yoxud bosqichga kiruvchi en aniqlanmadi. Kadr eni, kadr soni va chet qo‘shimchasini tekshiring",
                ));
            }
        }
    }
    bind_edited_product(original, template, map)
}

// The catalog validates the revision before route preparation. A new SKU
// may replace the same combo's end product, never a fixed stage input.
fn bind_edited_product(
    original: &CalculateOrderTemplate,
    template: &CalculateOrderTemplate,
    map: &mut ProductionMapDefinition,
) -> Result<(), OrderEditError> {
    use super::production_map::ProductionMapNodeKind;

    if let Some(previous) = &original.combo {
        let same_combo = template.combo.as_ref().is_some_and(|next| {
            previous.id == next.id
                && original.customer_ref == template.customer_ref
                && previous.item_code == original.item_code
                && next.item_code == template.item_code
                && map.combo.as_ref() == Some(next)
        });
        if !same_combo {
            return Err(OrderEditError::Locked(
                "Buyurtmani boshqa komboga o‘tkazib bo‘lmaydi",
            ));
        }
    }
    if original.item_code == template.item_code {
        return Ok(());
    }

    let mut end_product = None;
    for node in &mut map.nodes {
        if node.item_code.trim().is_empty() {
            continue;
        }
        if original.combo.is_none()
            || node.kind != ProductionMapNodeKind::End
            || node.item_code != original.item_code
        {
            return Err(OrderEditError::Invalid(
                "Production map bosqichlari avvalgi mahsulotga bog‘langan. Boshqa mahsulot tanlab saqlab bo‘lmaydi; avvalgi mahsulotni qayta tanlang".into(),
            ));
        }
        end_product = Some(node);
    }
    if let Some(node) = end_product {
        node.item_code.clone_from(&template.item_code);
    }
    Ok(())
}

/// Colour approval belongs to the printed product, artwork, substrate and
/// dimensions. Changing the planned quantity alone does not invalidate it.
pub(crate) fn print_preflight_requires_recheck(
    before: &CalculateOrderTemplate,
    after: &CalculateOrderTemplate,
) -> bool {
    before.combo != after.combo
        || before.products != after.products
        || before.item_code != after.item_code
        || before.color != after.color
        || before.roll_count != after.roll_count
        || before.image_id != after.image_id
        || before.image_url != after.image_url
        || before.effective_layers() != after.effective_layers()
        || before.frame_product_size_mm != after.frame_product_size_mm
        || before.frame_count != after.frame_count
        || before.edge_allowance_mm != after.edge_allowance_mm
        || before.print_val_size_mm != after.print_val_size_mm
        || before.status != after.status
        || before.production_options != after.production_options
}

pub(crate) fn calculation_map_changed(
    before: &ProductionMapDefinition,
    after: &ProductionMapDefinition,
) -> bool {
    before.products != after.products
        || before.product_code != after.product_code
        || before.title != after.title
        || before.customer_name != after.customer_name
        || before.roll_count != after.roll_count
        || before.width_mm != after.width_mm
        || before.print_val_size_mm != after.print_val_size_mm
        || before.order_kg != after.order_kg
        || before.base_length != after.base_length
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod material_tests;
