use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::NaiveDateTime;

#[derive(Queryable, Selectable, Debug, Serialize, Deserialize)]
#[diesel(table_name = crate::schema::benchmark_entries)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct BenchmarkEntry {
    pub id: Uuid,
    pub text_field: String,
    pub jsonb_field: serde_json::Value,
    pub number_field: i32,
    pub created_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::benchmark_entries)]
pub struct NewBenchmarkEntry {
    pub text_field: String,
    pub jsonb_field: serde_json::Value,
    pub number_field: i32,
}