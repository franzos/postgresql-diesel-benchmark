# Aggressive PostgreSQL Configuration

Settings that sacrifice data integrity for maximum performance (1M records/batch):

## Memory Settings (Extreme)
- `shared_buffers=512MB` - PostgreSQL's main memory cache for data pages
- `work_mem=64MB` - Memory per sort/hash operation (higher = faster queries)
- `maintenance_work_mem=256MB` - Memory for maintenance operations (VACUUM, INDEX)
- `effective_cache_size=2GB` - Tells planner how much OS cache is available
- `temp_buffers=32MB` - Memory for temporary tables

## Write Performance (UNSAFE)
- `synchronous_commit=off` - Don't wait for WAL writes (faster inserts, small crash risk)
- `fsync=off` - **DANGEROUS**: Skip disk sync (data loss on crash/power failure)
- `full_page_writes=off` - **DANGEROUS**: Skip full page writes (corruption risk)
- `wal_buffers=16MB` - Memory buffer for WAL before disk write
- `checkpoint_completion_target=0.9` - Spread checkpoint I/O over 90% of interval

## WAL (Write-Ahead Logging) - Extreme
- `max_wal_size=8GB` - Maximum WAL size before checkpoint (4x larger)
- `min_wal_size=2GB` - Minimum WAL files to keep (4x larger)
- `checkpoint_timeout=15min` - Longer checkpoint intervals (reduce I/O)
- `wal_writer_delay=1ms` - WAL writer runs very frequently
- `wal_compression=off` - Disable compression for maximum speed

## Storage (Maximum Concurrency)
- `random_page_cost=1.0` - Cost of random page access (assume fastest SSD)
- `effective_io_concurrency=300` - Expected concurrent I/O operations

## Background Writer (Aggressive)
- `bgwriter_delay=50ms` - Background writer runs more frequently
- `bgwriter_lru_maxpages=1000` - Write more pages per round
- `bgwriter_lru_multiplier=10.0` - Much more aggressive LRU scanning

## Commit Batching
- `commit_delay=10000` - Delay commits by 10ms to batch them
- `commit_siblings=10` - Only delay if 10+ other transactions active

## Connection & Lock Optimization
- `max_connections=300` - Allow more concurrent connections
- `max_locks_per_transaction=512` - Doubled lock capacity
- `tcp_keepalives_idle=600` - Connection optimization

## System Optimization
- `huge_pages=try` - Use huge pages if available (reduces memory overhead)

## Logging Disabled (Performance)
- `log_min_duration_statement=-1` - Disable statement duration logging
- `log_checkpoints=off` - Disable checkpoint logging
- `log_connections=off` - Disable connection logging
- `log_disconnections=off` - Disable disconnection logging
- `log_statement=none` - Disable all statement logging

## Dangerous Optimizations
- `autovacuum=off` - **DANGEROUS**: Disable autovacuum (tables will bloat)

---

Run with: `bash run-benchmark.sh`