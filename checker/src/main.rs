use std::collections::HashSet;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).ok_or("usage: checker <file.csv>")?;
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let mut problems = 0;
    let mut seen = HashSet::new();

    for (i, row) in reader.records().enumerate() {
        let row = row?;

        // Flag an incident name that already appeared
        let incident = &row[0];
        if !seen.insert(incident.to_string()) {
            println!("row {}: duplicate incident '{}'", i + 2, incident);
            problems += 1;
        }

        // Flag empty cells
        for (name, value) in headers.iter().zip(row.iter()) {
            if value.trim().is_empty() {
                println!("row {}: '{}' is empty", i + 2, name);
                problems += 1;
            }
        }
    }

    println!("{problems} problem(s) found");
    if problems > 0 {
        std::process::exit(1);
    }
    Ok(())
}