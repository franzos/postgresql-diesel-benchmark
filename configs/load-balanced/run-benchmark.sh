#!/bin/bash

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Starting Test (LOAD BALANCED - HAProxy + 2 Read Replicas)"

# Change to the script directory to find docker-compose.yml
cd "$SCRIPT_DIR"

echo "Starting PostgreSQL primary..."
docker-compose up --build -d postgres-primary

echo "Waiting for primary to be ready..."
until docker-compose exec postgres-primary pg_isready -U benchmark_user -d diesel_benchmark; do
  sleep 2
done

echo "Starting read replicas..."
docker-compose up --build -d postgres-replica1 postgres-replica2

echo "Waiting for replicas to be ready..."
until docker-compose exec postgres-replica1 pg_isready -U benchmark_user -d diesel_benchmark; do
  sleep 2
done
until docker-compose exec postgres-replica2 pg_isready -U benchmark_user -d diesel_benchmark; do
  sleep 2
done

echo "Initializing schema on all instances..."
echo "Primary will be initialized by the benchmark container"
echo "Replicas will get same schema from running benchmark"

echo "Starting HAProxy load balancer..."
docker-compose up --build -d haproxy

echo "Waiting for HAProxy to initialize (10 seconds)..."
sleep 10

echo "Testing basic connectivity..."
docker-compose exec postgres-primary psql -U benchmark_user -d diesel_benchmark -c "SELECT 1" || echo "Primary connection test failed"

echo "Starting benchmark..."

# Run the benchmark
docker-compose up --build diesel-benchmark

# Show results
echo "Benchmark completed. Results:"
if [ -f "../../assets/batch_insert_performance_load-balanced.png" ]; then
    echo "Charts generated:"
    echo "- assets/batch_insert_performance_load-balanced.png"
    echo "- assets/operations_performance_load-balanced.png"
else
    echo "Results files not found. Check docker logs:"
    docker-compose logs diesel-benchmark
fi

# Cleanup
echo "Cleaning up..."
docker-compose down -v

echo "Benchmark finished!"