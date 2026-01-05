use csv;
use std::error::Error;

fn main() {
    // Collect command-line arguments
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run <csv_file>");
        return;
    }

    // Call the file-reading function and handle any error at the top level
    if let Err(e) = read_from_file(&args[1]) {
        eprintln!("Error: {}", e);
    }
}

fn read_from_file(path: &str) -> Result<(), Box<dyn Error>> {
    // Create a CSV reader from the provided file path
    let mut reader = csv::Reader::from_path(path)
        .map_err(|e| format!("Failed to open CSV file '{}': {}", path, e))?;

    // Read and print CSV headers (only once)
    let headers = reader.headers()?;
    println!(
        "Headers: {}",
        headers.iter().collect::<Vec<&str>>().join(", ")
    );

    // Storing the number of columns in CSV file
    let expected_len = headers.len();

    // Iterate over each record in the CSV file
    for result in reader.records() {
        // Each record can fail independently, so we handle errors here as well
        let record = result.map_err(|e| format!("Failed to read a CSV record: {}", e))?;

        // Print the CSV record
        // If a row had fewer columns than its headers, or was malformed the program would have panicked.
        // Now, if a row has fewer columns than the headers, it will be skipped safely.
        if record.len() >= expected_len {
            println!("{}", record.iter().collect::<Vec<_>>().join(", "));
        } else {
            eprintln!("Skipping invalid record: {:?}", record);
        }
    }

    // Indicate successful execution
    Ok(())
}
