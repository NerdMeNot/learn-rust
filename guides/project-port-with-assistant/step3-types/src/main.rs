// Summarise a CSV of orders: one line per customer, biggest spender first.
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::process;

const NAME_WIDTH: usize = 14;

/// Where each column is. Found once, from the header, instead of a string key per row.
struct Columns {
    customer: usize,
    quantity: usize,
    unit_price: usize,
    status: Option<usize>, // the file may not have one
}

/// One order that counts.
struct Order {
    customer: String,
    quantity: i64,
    unit_price: f64,
}

/// What one line of the file turned out to be.
enum Row {
    Order(Order),
    Cancelled,
    Bad,
}

/// One line of the report. Kept in a Vec, in the order customers first appear.
struct Customer {
    name: String,
    orders: u32,
    items: i64,
    total: f64,
}

impl Columns {
    fn find(headers: &csv::StringRecord) -> Columns {
        let find = |name: &str| headers.iter().position(|h| h == name);
        let (customer, quantity, unit_price) =
            (find("customer"), find("quantity"), find("unit_price"));
        let missing: Vec<&str> = [
            ("customer", customer),
            ("item", find("item")),
            ("quantity", quantity),
            ("unit_price", unit_price),
        ]
        .iter()
        .filter(|(_, index)| index.is_none())
        .map(|(name, _)| *name)
        .collect();
        if !missing.is_empty() {
            panic!("missing column(s): {}", missing.join(", "));
        }
        Columns {
            customer: customer.unwrap(),
            quantity: quantity.unwrap(),
            unit_price: unit_price.unwrap(),
            status: find("status"),
        }
    }
}

fn parse_row(record: &csv::StringRecord, columns: &Columns) -> Row {
    let status = columns.status.and_then(|i| record.get(i)).unwrap_or("");
    if status.trim().to_lowercase() == "cancelled" {
        return Row::Cancelled;
    }
    // Python's int() and float() ignore spaces around the number; Rust's parse() does not.
    let quantity = record
        .get(columns.quantity)
        .and_then(|q| q.trim().parse::<i64>().ok());
    let unit_price = record
        .get(columns.unit_price)
        .and_then(|p| p.trim().parse::<f64>().ok());
    match (quantity, unit_price) {
        (Some(quantity), Some(unit_price)) => Row::Order(Order {
            customer: record
                .get(columns.customer)
                .unwrap_or("")
                .trim()
                .to_string(),
            quantity,
            unit_price,
        }),
        _ => Row::Bad,
    }
}

fn read_rows(path: String) -> Vec<(u64, Row)> {
    let file = File::open(path.clone()).unwrap();
    let mut reader = csv::Reader::from_reader(file);
    let headers = reader.headers().unwrap().clone();
    if headers.is_empty() {
        return Vec::new();
    }
    let columns = Columns::find(&headers);
    let mut rows = Vec::new();
    for result in reader.records() {
        let record = result.unwrap();
        let line = record.position().unwrap().line();
        rows.push((line, parse_row(&record, &columns)));
    }
    rows
}

fn summarise(rows: Vec<(u64, Row)>) -> (Vec<Customer>, u32) {
    let mut customers: Vec<Customer> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut skipped = 0;
    for (line, row) in rows {
        let order = match row {
            Row::Order(order) => order,
            Row::Cancelled => continue,
            Row::Bad => {
                eprintln!("warning: line {}: skipped", line);
                skipped += 1;
                continue;
            }
        };
        let i = *index.entry(order.customer.clone()).or_insert_with(|| {
            customers.push(Customer {
                name: order.customer.clone(),
                orders: 0,
                items: 0,
                total: 0.0,
            });
            customers.len() - 1
        });
        customers[i].orders += 1;
        customers[i].items += order.quantity;
        customers[i].total += order.quantity as f64 * order.unit_price;
    }
    (customers, skipped)
}

fn print_report(mut customers: Vec<Customer>, skipped: u32) {
    if customers.is_empty() {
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
    let grand: f64 = customers.iter().map(|c| c.total).sum();
    let orders: u32 = customers.iter().map(|c| c.orders).sum();
    // A stable sort, like Python's sorted(): customers with the same total keep their order.
    customers.sort_by(|a, b| b.total.total_cmp(&a.total));
    for c in customers.iter() {
        let short = if c.name.len() > NAME_WIDTH {
            &c.name[..NAME_WIDTH]
        } else {
            &c.name
        };
        println!(
            "{:<width$} {:>6} {:>6} {:>10.2}",
            short,
            c.orders,
            c.items,
            c.total,
            width = NAME_WIDTH
        );
    }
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
    let (customers, skipped) = summarise(rows);
    print_report(customers, skipped);
}
