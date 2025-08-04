// @generated automatically by Diesel CLI.

diesel::table! {
    benchmark_entries (id) {
        id -> Uuid,
        text_field -> Varchar,
        jsonb_field -> Jsonb,
        number_field -> Int4,
        created_at -> Timestamp,
    }
}