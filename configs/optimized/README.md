# Optimized PostgreSQL Configuration

Settings that improve on the baseline for improved performance (1M records/batch):

## Memory Settings
- `shared_buffers=512MB` - PostgreSQL's main memory cache for data pages
- `work_mem=64MB` - Memory per sort/hash operation (higher = faster queries)
- `maintenance_work_mem=256MB` - Memory for maintenance operations (VACUUM, INDEX)
- `effective_cache_size=2GB` - Tells planner how much OS cache is available

## Write Performance
- `synchronous_commit=off` - Don't wait for WAL writes (faster inserts, small crash risk)
- `wal_buffers=16MB` - Memory buffer for WAL before disk write
- `checkpoint_completion_target=0.9` - Spread checkpoint I/O over 90% of interval

## WAL (Write-Ahead Logging)
- `max_wal_size=8GB` - Maximum WAL size before checkpoint
- `min_wal_size=2GB` - Minimum WAL files to keep

## Storage (SSD Optimized)
- `random_page_cost=1.1` - Cost of random page access (lower for SSD)
- `effective_io_concurrency=200` - Expected concurrent I/O operations

## Autovacuum (Heavy Insert Workload)
- `autovacuum_max_workers=3` - Number of autovacuum worker processes
- `autovacuum_naptime=30s` - Time between autovacuum runs
- `autovacuum_vacuum_threshold=500` - Min updates before VACUUM
- `autovacuum_analyze_threshold=250` - Min updates before ANALYZE

## Logging (Minimal Overhead)
- `log_min_duration_statement=1000` - Log queries taking >1 second
- `log_checkpoints=off` - Disable checkpoint logging
- `log_connections=off` - Disable connection logging
- `log_disconnections=off` - Disable disconnection logging

---

Run with: `bash run-benchmark.sh`