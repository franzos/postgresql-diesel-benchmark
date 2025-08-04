#!/bin/bash

echo "=================================="
echo "Diesel ORM PostgreSQL Load Tests"
echo "=================================="
echo "Running all configurations..."
echo ""

# Get the directory of this script
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# Array of configurations to run
CONFIGS=("baseline" "optimized" "aggressive" "load-balanced")

for config in "${CONFIGS[@]}"; do
    echo "🚀 Starting $config configuration..."
    echo "=================================="
    
    if [ -f "configs/$config/run-benchmark.sh" ]; then
        bash "configs/$config/run-benchmark.sh"
        
        # Check if charts were generated
        if [ -f "assets/batch_insert_performance_$config.png" ] && [ -f "assets/operations_performance_$config.png" ]; then
            echo "✅ $config benchmark completed successfully"
        else
            echo "❌ $config benchmark failed - charts not found"
        fi
    else
        echo "❌ Configuration script not found: configs/$config/run-benchmark.sh"
    fi
    
    echo ""
    echo "=================================="
    echo ""
done

echo "🎉 All benchmarks completed!"
echo ""
echo "Generated charts:"
for config in "${CONFIGS[@]}"; do
    if [ -f "assets/batch_insert_performance_$config.png" ]; then
        echo "  - assets/batch_insert_performance_$config.png"
        echo "  - assets/operations_performance_$config.png"
    fi
done
echo ""
echo "View results in README.md"