#!/bin/bash

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

echo "Starting Test"

# Change to the script directory to find docker-compose.yml
cd "$SCRIPT_DIR"

# Start services
docker-compose up --build -d postgres

# Wait for postgres to be ready
echo "Waiting for PostgreSQL to be ready..."
until docker-compose exec postgres pg_isready -U benchmark_user -d diesel_benchmark; do
  sleep 2
done

echo "PostgreSQL is ready. Starting benchmark..."

# Run the benchmark
docker-compose up --build diesel-benchmark

# Show results
echo "Benchmark completed. Results:"
if [ -f "../../assets/batch_insert_performance_aggressive.png" ]; then
    echo "Charts generated:"
    echo "- assets/batch_insert_performance_aggressive.png"
    echo "- assets/operations_performance_aggressive.png"
else
    echo "Results files not found. Check docker logs:"
    docker-compose logs diesel-benchmark
fi

# Cleanup
echo "Cleaning up..."
docker-compose down -v

echo "Benchmark finished!"