//! Summarise a CSV of orders: one line per customer, biggest spender first.
use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io;

pub const NAME_WIDTH: usize = 14;

/// The ways reading the file can fail. Each one ends the program, as in the original.
#[derive(Debug)]
pub enum OrdersError {
    /// The file could not be opened (Python: OSError).
    Open { path: String, source: io::Error },
    /// The CSV could not be read, for example bytes that are not UTF-8 (Python: ValueError).
    Csv { path: String, source: csv::Error },
    /// The header lacks columns the report needs (Python: the ValueError it raises).
    MissingColumns {
        path: String,
        columns: Vec<&'static str>,
    },
}

impl fmt::Display for OrdersError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrdersError::Open { path, .. } => write!(f, "cannot read {}", path),
            OrdersError::Csv { path, .. } => write!(f, "{}: not a readable CSV file", path),
            OrdersError::MissingColumns { path, columns } => {
                write!(f, "{}: missing column(s): {}", path, columns.join(", "))
            }
        }
    }
}

impl std::error::Error for OrdersError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OrdersError::Open { source, .. } => Some(source),
            OrdersError::Csv { source, .. } => Some(source),
            OrdersError::MissingColumns { .. } => None,
        }
    }
}

/// Why one row was skipped. A skipped row is a warning, not an error: the original
/// caught TypeError and ValueError for each row and went on.
#[derive(Debug, PartialEq)]
pub enum BadRow {
    Missing(&'static str),
    Quantity(String),
    Price(String),
}

impl fmt::Display for BadRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BadRow::Missing(column) => write!(f, "no {}", column),
            BadRow::Quantity(text) => write!(f, "quantity {:?} is not a whole number", text),
            BadRow::Price(text) => write!(f, "unit_price {:?} is not a number", text),
        }
    }
}

/// Where each column is. Found once, from the header, instead of a string key per row.
pub struct Columns {
    customer: usize,
    quantity: usize,
    unit_price: usize,
    status: Option<usize>, // the file may not have one
}

/// One order that counts.
#[derive(Debug, PartialEq)]
pub struct Order {
    pub customer: String,
    pub quantity: i64,
    pub unit_price: f64,
}

/// What one line of the file turned out to be.
#[derive(Debug, PartialEq)]
pub enum Row {
    Order(Order),
    Cancelled,
    Bad(BadRow),
}

/// One line of the report. Kept in a Vec, in the order customers first appear.
pub struct Customer {
    pub name: String,
    pub orders: u32,
    pub items: i64,
    pub total: f64,
}

impl Columns {
    /// The column positions, or the names of the required columns that are missing.
    pub fn find(headers: &csv::StringRecord) -> Result<Columns, Vec<&'static str>> {
        let find = |name: &str| headers.iter().position(|h| h == name);
        let required = ["customer", "item", "quantity", "unit_price"];
        let missing: Vec<&'static str> = required
            .iter()
            .copied()
            .filter(|name| find(name).is_none())
            .collect();
        match (find("customer"), find("quantity"), find("unit_price")) {
            (Some(customer), Some(quantity), Some(unit_price)) if missing.is_empty() => {
                Ok(Columns {
                    customer,
                    quantity,
                    unit_price,
                    status: find("status"),
                })
            }
            _ => Err(missing),
        }
    }
}

pub fn parse_row(record: &csv::StringRecord, columns: &Columns) -> Row {
    let status = columns.status.and_then(|i| record.get(i)).unwrap_or("");
    if status.trim().to_lowercase() == "cancelled" {
        return Row::Cancelled;
    }
    let Some(quantity) = record.get(columns.quantity) else {
        return Row::Bad(BadRow::Missing("quantity"));
    };
    let Some(unit_price) = record.get(columns.unit_price) else {
        return Row::Bad(BadRow::Missing("unit_price"));
    };
    // Python's int() and float() ignore spaces around the number; Rust's parse() does not.
    let Ok(quantity) = quantity.trim().parse::<i64>() else {
        return Row::Bad(BadRow::Quantity(quantity.to_string()));
    };
    let Ok(unit_price) = unit_price.trim().parse::<f64>() else {
        return Row::Bad(BadRow::Price(unit_price.to_string()));
    };
    let customer = record
        .get(columns.customer)
        .unwrap_or("")
        .trim()
        .to_string();
    Row::Order(Order {
        customer,
        quantity,
        unit_price,
    })
}

pub fn read_rows(path: String) -> Result<Vec<(u64, Row)>, OrdersError> {
    let file = match File::open(path.clone()) {
        Ok(file) => file,
        Err(source) => return Err(OrdersError::Open { path, source }),
    };
    // flexible: a short or long row is the row's problem, not the file's (DictReader agrees).
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(file);
    let headers = reader
        .headers()
        .map_err(|source| OrdersError::Csv {
            path: path.clone(),
            source,
        })?
        .clone();
    if headers.is_empty() {
        return Ok(Vec::new());
    }
    let columns = Columns::find(&headers).map_err(|columns| OrdersError::MissingColumns {
        path: path.clone(),
        columns,
    })?;
    let mut rows = Vec::new();
    for result in reader.records() {
        let record = result.map_err(|source| OrdersError::Csv {
            path: path.clone(),
            source,
        })?;
        let line = record.position().map_or(0, |p| p.line());
        rows.push((line, parse_row(&record, &columns)));
    }
    Ok(rows)
}

pub fn summarise(rows: Vec<(u64, Row)>) -> (Vec<Customer>, u32) {
    let mut customers: Vec<Customer> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut skipped = 0;
    for (line, row) in rows {
        let order = match row {
            Row::Order(order) => order,
            Row::Cancelled => continue,
            Row::Bad(why) => {
                eprintln!("warning: line {}: skipped ({})", line, why);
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
        if let Some(c) = customers.get_mut(i) {
            c.orders += 1;
            c.items += order.quantity;
            c.total += order.quantity as f64 * order.unit_price;
        }
    }
    (customers, skipped)
}

pub fn print_report(mut customers: Vec<Customer>, skipped: u32) {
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
