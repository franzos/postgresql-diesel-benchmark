CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE benchmark_entries (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    text_field VARCHAR NOT NULL,
    jsonb_field JSONB NOT NULL,
    number_field INTEGER NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);