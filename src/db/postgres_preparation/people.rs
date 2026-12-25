use super::*;

type Data = Result<Value, PreparationError>;

impl PostgresPreparationStore {
    pub(crate) async fn active_section(&self, id: &str) -> Result<bool, PreparationError> {
        Ok(sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM mini_production_sections WHERE id=$1 AND NOT archived)")
            .bind(id).fetch_one(&self.pool).await?)
    }

    pub(crate) async fn staff_cards(&self) -> Data {
        let items:Vec<Value> = sqlx::query_scalar(
        "WITH staff AS (
            SELECT 'worker'::text AS role,id,name,phone,level FROM mini_workers WHERE active
            UNION ALL SELECT role,id,name,phone,'' FROM mini_system_users WHERE role NOT IN ('director','hr')
        ), day AS (SELECT (now() AT TIME ZONE 'Asia/Tashkent')::date AS today)
        SELECT jsonb_build_object('id',s.id,'role',s.role,'name',s.name,'phone',s.phone,'level',s.level,
            'card',c.data,'revision',coalesce(c.revision,0),'work_date',day.today,'present',a.present,
            'checked_at',a.updated_at)
        FROM staff s CROSS JOIN day
        LEFT JOIN mini_people_cards c ON c.person_id=s.id AND c.role=s.role
        LEFT JOIN mini_people_attendance a ON a.person_id=s.id AND a.role=s.role AND a.work_date=day.today
        ORDER BY lower(coalesce(c.data->>'name',s.name)),s.id").fetch_all(&self.pool).await?;
        let sections: Value = sqlx::query_scalar(
            "SELECT coalesce(jsonb_object_agg(id,name),'{}'::jsonb) FROM mini_production_sections WHERE NOT archived"
        ).fetch_one(&self.pool).await?;
        Ok(json!({"items":items,"sections":sections}))
    }

    pub(crate) async fn save_staff_card(
        &self,
        role: &str,
        id: &str,
        revision: i64,
        data: Value,
        present: Option<bool>,
        editor: &str,
        work_date: &str,
    ) -> Result<bool, PreparationError> {
        let mut tx = self.pool.begin().await?;
        let saved=sqlx::query("INSERT INTO mini_people_cards(role,person_id,data,editor)
            SELECT $1,$2,$3,$4 WHERE (now() AT TIME ZONE 'Asia/Tashkent')::date=$6::text::date
              AND (($1='worker' AND EXISTS(SELECT 1 FROM mini_workers WHERE active AND id=$2))
                OR EXISTS(SELECT 1 FROM mini_system_users WHERE role=$1 AND id=$2 AND role NOT IN ('director','hr')))
              AND ($5::bigint=0 OR EXISTS(SELECT 1 FROM mini_people_cards WHERE role=$1 AND person_id=$2))
            ON CONFLICT(role,person_id) DO UPDATE SET data=excluded.data, editor=excluded.editor,
                updated_at=now(),revision=mini_people_cards.revision+1 WHERE mini_people_cards.revision=$5")
            .bind(role).bind(id).bind(data).bind(editor).bind(revision).bind(work_date)
            .execute(&mut *tx).await?.rows_affected();
        if saved == 0 {
            return Ok(false);
        }
        if let Some(value) = present {
            sqlx::query(
                "INSERT INTO mini_people_attendance(role,person_id,work_date,present,editor)
                VALUES($1,$2,$3::text::date,$4,$5) ON CONFLICT(role,person_id,work_date)
                DO UPDATE SET present=excluded.present,editor=excluded.editor,updated_at=now()
                WHERE mini_people_attendance.present IS DISTINCT FROM excluded.present",
            )
            .bind(role)
            .bind(id)
            .bind(work_date)
            .bind(value)
            .bind(editor)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(true)
    }

    pub(crate) async fn insert_incident(&self, row: Value) -> Result<bool, PreparationError> {
        Ok(sqlx::query(
            "INSERT INTO mini_people_incidents(id,occurred_at,area,place,description,action,editor)
            SELECT j.id,j.occurred_at,j.area,j.place,j.description,j.action,j.editor
            FROM jsonb_populate_record(NULL::mini_people_incidents,$1) j ON CONFLICT DO NOTHING",
        )
        .bind(row)
        .execute(&self.pool)
        .await?
        .rows_affected()
            == 1)
    }

    pub(crate) async fn people_incidents(&self, days: i32) -> Data {
        let rows:Vec<Value>=sqlx::query_scalar("SELECT to_jsonb(i)||jsonb_build_object('editor_name',s.name)
            FROM mini_people_incidents i LEFT JOIN mini_system_users s ON s.id=i.editor
            WHERE i.occurred_at>=(((now() AT TIME ZONE 'Asia/Tashkent')::date-($1::int-1))::timestamp AT TIME ZONE 'Asia/Tashkent')
            ORDER BY i.occurred_at DESC").bind(days).fetch_all(&self.pool).await?;
        Ok(json!({"items":rows}))
    }

    pub(crate) async fn director_molds(&self) -> Data {
        let rows: Vec<Value> = sqlx::query_scalar(include_str!("director_molds.sql"))
            .fetch_all(&self.pool)
            .await?;
        Ok(json!({"items":rows}))
    }

    pub(crate) async fn director_metrics(&self, days: i32, staff: bool) -> Data {
        let (start,end):(String,String)=sqlx::query_as(
            "SELECT (((now() AT TIME ZONE 'Asia/Tashkent')::date-($1::int-1))::timestamp AT TIME ZONE 'Asia/Tashkent')::text,now()::text")
            .bind(days).fetch_one(&self.pool).await?;
        let rows:Vec<Value>=sqlx::query_scalar(concat!(
            "WITH scoped_batches AS NOT MATERIALIZED (SELECT * FROM mini_progress_batches WHERE canonical_apparatus_id IS NOT NULL)",
            include_str!("../postgres_production_map/output_quantities.sql"),
            include_str!("director_metrics.sql")))
            .bind(&start).bind(&end).bind(&end).bind(staff).fetch_all(&self.pool).await?;
        Ok(json!({"items":rows}))
    }
}
