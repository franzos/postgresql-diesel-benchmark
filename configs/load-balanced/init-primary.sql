-- Create replication user for streaming replication
CREATE USER replicator WITH REPLICATION ENCRYPTED PASSWORD 'replicator_pass';

-- Configure pg_hba.conf for replication access
-- Note: This will be added to pg_hba.conf through PostgreSQL environment variables