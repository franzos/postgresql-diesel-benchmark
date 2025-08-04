# Load Balanced PostgreSQL Configuration

## Architecture

```
Rust App → HAProxy → Primary (writes) + 2 Read Replicas (parallel reads)
```

### Components

- **HAProxy**: SQL-aware load balancer
  - Routes writes (`INSERT`, `UPDATE`, `DELETE`) → Primary
  - Routes reads (`SELECT`, `COUNT`) → Round-robin across 2 replicas
  - Completely transparent to application

- **PostgreSQL Primary**: Handles all write operations
- **PostgreSQL Replica 1 & 2**: Handle read operations in parallel
- **Independent Instances**: Each has same schema, load balancing without replication complexity

## Configuration

Uses optimized PostgreSQL settings:
- Primary: 256MB shared_buffers, optimized for writes
- Replicas: 256MB shared_buffers, optimized for reads
- All instances get same schema via Diesel migrations

---

Run with: `bash run-benchmark.sh`