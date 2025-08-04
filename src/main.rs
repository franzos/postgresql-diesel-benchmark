use diesel::prelude::*;
use diesel_benchmark::{establish_connection, models::*, schema::benchmark_entries::dsl::*};
use std::time::Instant;
use serde_json::json;
use clap::Parser;

const BATCH_SIZE: usize = 1_000_000;
const MAX_BATCHES: usize = 10;
const CHUNK_SIZE: usize = 1_000;

#[derive(Parser)]
#[command(name = "diesel-benchmark")]
#[command(about = "Diesel ORM PostgreSQL performance benchmark")]
struct Args {
    /// Configuration name (baseline, optimized, etc.)
    #[arg(long, default_value = "default")]
    config: String,
}

fn main() {
    dotenvy::dotenv().ok();
    let args = Args::parse();
    
    let mut connection = establish_connection();
    let mut batch_timings: Vec<(usize, u128)> = Vec::with_capacity(MAX_BATCHES);
    let mut operation_timings: Vec<(String, usize, u128)> = Vec::with_capacity(MAX_BATCHES * 4);

    println!("Starting Test (config: {})", args.config);
    
    // Insert data in batches and track interval UUIDs
    for batch in 1..=MAX_BATCHES {
        println!("Inserting batch {} of {}", batch, MAX_BATCHES);
        
        let batch_start = Instant::now();
        
        // Wrap entire batch in a single transaction for better performance
        connection.transaction::<_, diesel::result::Error, _>(|conn| {
            // Insert in chunks to avoid parameter limit
            for chunk_start in (0..BATCH_SIZE).step_by(CHUNK_SIZE) {
                let chunk_end = std::cmp::min(chunk_start + CHUNK_SIZE, BATCH_SIZE);
                let chunk_size = chunk_end - chunk_start;
                let mut chunk_entries = Vec::with_capacity(chunk_size);
                
                for i in (chunk_start + 1)..=(chunk_end) {
                    let text_field_value = format!("Entry {} in batch {}", i, batch);
                    let data_field = format!("Sample data for entry {}", i);
                    
                    chunk_entries.push(NewBenchmarkEntry {
                        text_field: text_field_value,
                        jsonb_field: json!({
                            "batch": batch,
                            "index": i,
                            "data": data_field
                        }),
                        number_field: (batch * 1000 + i) as i32,
                    });
                }
                
                let _inserted_chunk: Vec<BenchmarkEntry> = diesel::insert_into(benchmark_entries)
                    .values(&chunk_entries)
                    .get_results(conn)
                    .expect("Error saving new entries");
                
                if chunk_start % 10_000 == 0 {
                    println!("  Inserted {} entries", chunk_end);
                }
            }
            Ok(())
        }).expect("Transaction failed");
        
        let batch_duration = batch_start.elapsed().as_micros();
        println!("Batch {} completed in {}μs", batch, batch_duration);
        
        // Store batch timing for chart
        batch_timings.push((batch, batch_duration));
        
        // Run benchmark operations for this batch
        run_benchmark_operations(&mut connection, batch, &mut operation_timings);
    }
    
    // Generate charts
    generate_batch_chart(&batch_timings, &args.config);
    generate_operations_chart(&operation_timings, &args.config);
    
    println!("Benchmark completed! Charts generated:");
    println!("- assets/batch_insert_performance_{}.png", args.config); 
    println!("- assets/operations_performance_{}.png", args.config);
}

fn run_benchmark_operations(
    connection: &mut PgConnection,
    current_batch: usize,
    operation_timings: &mut Vec<(String, usize, u128)>,
) {
    println!("Running benchmark operations for batch {}", current_batch);
    
    // Test write entry
    let start = Instant::now();
    let _new_entry: BenchmarkEntry = diesel::insert_into(benchmark_entries)
        .values(&NewBenchmarkEntry {
            text_field: format!("Test entry for batch {}", current_batch),
            jsonb_field: json!({"test": true, "batch": current_batch}),
            number_field: (current_batch * 1000000) as i32,
        })
        .get_result(connection)
        .expect("Error saving test entry");
    let duration = start.elapsed().as_micros();
    println!("  Single write: {}μs", duration);
    operation_timings.push(("write".to_string(), current_batch, duration));
    
    // Test count all records
    let start = Instant::now();
    let record_count: i64 = benchmark_entries
        .count()
        .get_result(connection)
        .expect("Error counting records");
    let duration = start.elapsed().as_micros();
    println!("  Count all ({}): {}μs", record_count, duration);
    operation_timings.push(("count-all".to_string(), current_batch, duration));
    
    // Test filter by text field (exact match)
    let start = Instant::now();
    let _filtered_entries: Vec<BenchmarkEntry> = benchmark_entries
        .filter(text_field.eq(format!("Entry 1 in batch {}", current_batch)))
        .limit(10)
        .load(connection)
        .expect("Error filtering by text field");
    let duration = start.elapsed().as_micros();
    println!("  Text exact filter: {}μs", duration);
    operation_timings.push(("filter-text-exact".to_string(), current_batch, duration));
    
    // Test filter by text field (LIKE pattern)
    let start = Instant::now();
    let _filtered_entries: Vec<BenchmarkEntry> = benchmark_entries
        .filter(text_field.like(format!("Entry 1 in batch {}", current_batch)))
        .limit(10)
        .load(connection)
        .expect("Error filtering by text field with LIKE");
    let duration = start.elapsed().as_micros();
    println!("  Text LIKE filter: {}μs", duration);
    operation_timings.push(("filter-text-like".to_string(), current_batch, duration));
    
    // Test filter by JSONB field
    let start = Instant::now();
    let _filtered_entries: Vec<BenchmarkEntry> = benchmark_entries
        .filter(jsonb_field.retrieve_as_text("batch").eq(current_batch.to_string())
            .and(jsonb_field.retrieve_as_text("index").eq("1")))
        .limit(10)
        .load(connection)
        .expect("Error filtering by JSONB field");
    let duration = start.elapsed().as_micros();
    println!("  JSONB filter: {}μs", duration);
    operation_timings.push(("filter-field-jsonb".to_string(), current_batch, duration));
}


fn generate_batch_chart(batch_timings: &[(usize, u128)], config: &str) {
    use plotters::prelude::*;

    let filename = format!("/host/assets/batch_insert_performance_{}.png", config);
    let root = BitMapBackend::new(&filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let data = batch_timings;

    let max_duration = data.iter().map(|(_, d)| *d).max().unwrap_or(0);
    let min_duration = data.iter().map(|(_, d)| *d).min().unwrap_or(0);

    let mut chart = ChartBuilder::on(&root)
        .caption(&format!("Batch Insert Performance (1M records/batch) - {}", config), ("Arial", 40).into_font())
        .margin(20)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(
            1usize..MAX_BATCHES,
            min_duration.saturating_sub(min_duration / 10)..max_duration + (max_duration / 10)
        )
        .unwrap();

    chart
        .configure_mesh()
        .x_desc("Batch Number")
        .y_desc("Duration (μs)")
        .x_label_formatter(&|x| format!("{}", x))
        .y_label_formatter(&|y| format!("{}", y))
        .draw()
        .unwrap();

    chart
        .draw_series(LineSeries::new(data.iter().cloned(), &BLUE))
        .unwrap()
        .label("1M Records Insert Time")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], &BLUE));

    chart
        .draw_series(data.iter().map(|(x, y)| Circle::new((*x, *y), 4, BLUE.filled())))
        .unwrap();

    chart
        .configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();

    root.present().unwrap();
}

fn generate_operations_chart(operation_timings: &[(String, usize, u128)], config: &str) {
    use plotters::prelude::*;
    use std::collections::HashMap;

    let filename = format!("/host/assets/operations_performance_{}.png", config);
    let root = BitMapBackend::new(&filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    // Group results by operation
    let mut grouped_results: HashMap<String, Vec<(usize, u128)>> = HashMap::new();
    for (operation, interval, duration) in operation_timings {
        grouped_results
            .entry(operation.clone())
            .or_insert_with(Vec::new)
            .push((*interval, *duration));
    }

    // Get all durations for scaling
    let all_durations: Vec<u128> = operation_timings.iter().map(|(_, _, d)| *d).collect();
    let max_duration = all_durations.iter().max().cloned().unwrap_or(0);
    let min_duration = all_durations.iter().min().cloned().unwrap_or(0);

    let mut chart = ChartBuilder::on(&root)
        .caption(&format!("Individual Operations Performance - {}", config), ("Arial", 40).into_font())
        .margin(20)
        .x_label_area_size(60)
        .y_label_area_size(80)
        .build_cartesian_2d(
            1usize..MAX_BATCHES,
            min_duration.saturating_sub(min_duration / 10)..max_duration + (max_duration / 10)
        )
        .unwrap();

    chart
        .configure_mesh()
        .x_desc("Batch Number")
        .y_desc("Duration (μs)")
        .x_label_formatter(&|x| format!("{}", x))
        .y_label_formatter(&|y| format!("{}", y))
        .draw()
        .unwrap();

    // Define consistent colors for each operation
    let get_color_for_operation = |operation: &str| -> &RGBColor {
        match operation {
            "write" => &RED,
            "count-all" => &GREEN,
            "filter-text-exact" => &BLUE,
            "filter-text-like" => &RGBColor(255, 165, 0), // Orange
            "filter-field-jsonb" => &MAGENTA,
            _ => &BLACK,
        }
    };

    // Draw each operation as a separate line
    for (operation, data) in grouped_results {
        let color = get_color_for_operation(&operation);

        // Create more descriptive labels
        let label = match operation.as_str() {
            "write" => "Single Insert Operation",
            "count-all" => "Count All Records Query",
            "filter-text-exact" => "Text Exact Match Query",
            "filter-text-like" => "Text LIKE Pattern Query",
            "filter-field-jsonb" => "JSONB Field Filter Query",
            _ => &operation,
        };

        chart
            .draw_series(LineSeries::new(data.iter().cloned(), color))
            .unwrap()
            .label(label)
            .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 10, y)], color));

        chart
            .draw_series(data.iter().map(|(x, y)| Circle::new((*x, *y), 3, color.filled())))
            .unwrap();
    }

    chart
        .configure_series_labels()
        .background_style(&WHITE.mix(0.8))
        .border_style(&BLACK)
        .draw()
        .unwrap();

    root.present().unwrap();
}
