// Summarise a CSV of orders: one line per customer, biggest spender first.
use std::collections::{BTreeMap, HashMap};
use std::env;
use std::fs::File;
use std::process;

const REQUIRED: [&str; 4] = ["customer", "item", "quantity", "unit_price"];
const NAME_WIDTH: usize = 14;

// Return (line number, row) pairs. An empty file has no rows.
fn read_rows(path: String) -> Vec<(u64, HashMap<String, String>)> {
    let file = File::open(path.clone()).unwrap();
    let mut reader = csv::Reader::from_reader(file);
    let headers = reader.headers().unwrap().clone();
    if headers.is_empty() {
        return Vec::new();
    }
    let mut missing = Vec::new();
    for c in REQUIRED.iter() {
        if !headers.iter().any(|h| h == *c) {
            missing.push(c.to_string());
        }
    }
    if missing.len() > 0 {
        panic!("missing column(s): {}", missing.join(", "));
    }
    let mut rows = Vec::new();
    for result in reader.records() {
        let record = result.unwrap();
        let line = record.position().unwrap().line();
        let mut row: HashMap<String, String> = HashMap::new();
        for (i, h) in headers.iter().enumerate() {
            row.insert(h.to_string(), record[i].to_string());
        }
        rows.push((line, row));
    }
    rows
}

fn summarise(
    rows: Vec<(u64, HashMap<String, String>)>,
) -> (BTreeMap<String, HashMap<String, f64>>, i32) {
    // A BTreeMap iterates in key order, so the report is the same on every run.
    let mut summary: BTreeMap<String, HashMap<String, f64>> = BTreeMap::new();
    let mut skipped = 0;
    for (line, row) in rows {
        let status = row
            .get("status")
            .unwrap_or(&"".to_string())
            .trim()
            .to_lowercase();
        if status == "cancelled" {
            continue;
        }
        let quantity: i32 = match row["quantity"].parse() {
            Ok(q) => q,
            Err(_) => {
                eprintln!("warning: line {}: skipped", line);
                skipped += 1;
                continue;
            }
        };
        let price: f64 = match row["unit_price"].parse() {
            Ok(p) => p,
            Err(_) => {
                eprintln!("warning: line {}: skipped", line);
                skipped += 1;
                continue;
            }
        };
        let customer = row["customer"].trim().to_string();
        let entry = summary.entry(customer.clone()).or_insert_with(|| {
            let mut m = HashMap::new();
            m.insert("orders".to_string(), 0.0);
            m.insert("items".to_string(), 0.0);
            m.insert("total".to_string(), 0.0);
            m
        });
        *entry.get_mut("orders").unwrap() += 1.0;
        *entry.get_mut("items").unwrap() += quantity as f64;
        *entry.get_mut("total").unwrap() += quantity as f64 * price;
    }
    (summary, skipped)
}

fn print_report(summary: BTreeMap<String, HashMap<String, f64>>, skipped: i32) {
    if summary.len() == 0 {
        println!("no orders");
        return;
    }
    println!(
        "{:<width$} {:>6} {:>6} {:>10}",
        "customer",
        "orders",
        "items",
        "total",
        width = NAME_WIDTH
    );
    let mut ranked: Vec<(String, HashMap<String, f64>)> = summary.clone().into_iter().collect();
    ranked.sort_by(|a, b| b.1["total"].partial_cmp(&a.1["total"]).unwrap());
    for (name, s) in ranked.iter() {
        let short = if name.len() > NAME_WIDTH {
            &name[..NAME_WIDTH]
        } else {
            &name
        };
        println!(
            "{:<width$} {:>6} {:>6} {:>10.2}",
            short,
            s["orders"],
            s["items"],
            s["total"],
            width = NAME_WIDTH
        );
    }
    let grand: f64 = summary.values().map(|s| s["total"]).sum();
    let orders: f64 = summary.values().map(|s| s["orders"]).sum();
    println!("{} orders, {:.2} in total", orders, grand);
    if skipped > 0 {
        println!("{} row(s) skipped", skipped);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: orders FILE");
        process::exit(2);
    }
    let path = args[1].clone();
    let rows = read_rows(path);
    let (summary, skipped) = summarise(rows);
    print_report(summary, skipped);
}
