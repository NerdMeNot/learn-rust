//! Summarise a CSV of orders: one line per customer, biggest spender first.
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt::{self, Write};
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
    /// i128, not i64: a sum of i64 quantities would need about 2^64 rows to overflow it.
    pub items: i128,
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

pub fn read_rows(path: &str) -> Result<Vec<(u64, Row)>, OrdersError> {
    // The path is copied into an error only when there is one.
    let csv_error = |source| OrdersError::Csv {
        path: path.to_owned(),
        source,
    };
    let file = File::open(path).map_err(|source| OrdersError::Open {
        path: path.to_owned(),
        source,
    })?;
    // flexible: a short or long row is the row's problem, not the file's (DictReader agrees).
    let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(file);
    // The header is borrowed from the reader only long enough to find the columns.
    let headers = reader.headers().map_err(csv_error)?;
    if headers.is_empty() {
        return Ok(Vec::new());
    }
    let columns = Columns::find(headers).map_err(|columns| OrdersError::MissingColumns {
        path: path.to_owned(),
        columns,
    })?;
    reader
        .records()
        .map(|result| {
            let record = result.map_err(csv_error)?;
            let line = record.position().map_or(0, csv::Position::line);
            Ok((line, parse_row(&record, &columns)))
        })
        .collect()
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
        // The row's String moves into the map; only a new customer's name is copied, once.
        let i = match index.entry(order.customer) {
            Entry::Occupied(e) => *e.get(),
            Entry::Vacant(e) => {
                customers.push(Customer {
                    name: e.key().clone(),
                    orders: 0,
                    items: 0,
                    total: 0.0,
                });
                *e.insert(customers.len() - 1)
            }
        };
        if let Some(c) = customers.get_mut(i) {
            c.orders += 1;
            c.items += i128::from(order.quantity);
            c.total += order.quantity as f64 * order.unit_price;
        }
    }
    (customers, skipped)
}

/// The report, as the text the original prints.
pub fn report(customers: &[Customer], skipped: u32) -> String {
    if customers.is_empty() {
        return "no orders\n".to_owned();
    }
    let mut out = String::new();
    // Writing to a String cannot fail, so each Result is dropped with `.ok()`.
    writeln!(
        out,
        "{:<NAME_WIDTH$} {:>6} {:>6} {:>10}",
        "customer", "orders", "items", "total"
    )
    .ok();
    // Sort references to the customers, not a copy of them.
    let mut ranked: Vec<&Customer> = customers.iter().collect();
    // A stable sort, like Python's sorted(): customers with the same total keep their order.
    ranked.sort_by(|a, b| b.total.total_cmp(&a.total));
    for c in ranked {
        // `.NAME_WIDTH$` is a precision: for a string, at most that many characters, not bytes.
        writeln!(
            out,
            "{:<NAME_WIDTH$.NAME_WIDTH$} {:>6} {:>6} {:>10.2}",
            c.name, c.orders, c.items, c.total
        )
        .ok();
    }
    // Summed in the order customers first appeared, as the original sums its dict:
    // adding floats in another order can change the last digit.
    let grand: f64 = customers.iter().map(|c| c.total).sum();
    let orders: u32 = customers.iter().map(|c| c.orders).sum();
    writeln!(out, "{} orders, {:.2} in total", orders, grand).ok();
    if skipped > 0 {
        writeln!(out, "{} row(s) skipped", skipped).ok();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use csv::StringRecord;

    fn columns() -> Columns {
        let headers =
            StringRecord::from(vec!["customer", "item", "quantity", "unit_price", "status"]);
        Columns::find(&headers).unwrap()
    }

    fn row(fields: &[&str]) -> Row {
        parse_row(&StringRecord::from(fields.to_vec()), &columns())
    }

    fn customer(name: &str, total: f64) -> Customer {
        Customer {
            name: name.to_owned(),
            orders: 1,
            items: 1,
            total,
        }
    }

    #[test]
    fn spaces_around_numbers_are_accepted_like_python() {
        let order = Order {
            customer: "Ana".to_owned(),
            quantity: 3,
            unit_price: 4.5,
        };
        assert_eq!(
            row(&["Ana", "pen", " 3", " 4.50 ", "paid"]),
            Row::Order(order)
        );
    }

    #[test]
    fn a_short_row_is_skipped_not_fatal() {
        assert_eq!(
            row(&["Zoë Kim", "desk lamp", "1"]),
            Row::Bad(BadRow::Missing("unit_price"))
        );
    }

    #[test]
    fn a_word_for_a_quantity_is_skipped() {
        assert_eq!(
            row(&["Ben", "pen", "three", "1.20", "paid"]),
            Row::Bad(BadRow::Quantity("three".to_owned()))
        );
    }

    #[test]
    fn a_cancelled_row_is_not_checked_further() {
        // The original tests the status first, so a cancelled row with a bad quantity
        // is not a skipped row.
        assert_eq!(
            row(&["Ben", "pen", "three", "1.20", " Cancelled"]),
            Row::Cancelled
        );
    }

    #[test]
    fn an_underscore_in_a_number_is_a_bad_row() {
        // A difference kept on purpose: Python's int("1_000") is 1000.
        assert_eq!(
            row(&["Ana", "pen", "1_000", "1.20", "paid"]),
            Row::Bad(BadRow::Quantity("1_000".to_owned()))
        );
    }

    #[test]
    fn items_add_up_past_i64_max_like_python_ints() {
        let order = |quantity| {
            Row::Order(Order {
                customer: "Ana".to_owned(),
                quantity,
                unit_price: 0.01,
            })
        };
        let (customers, skipped) = summarise(vec![(2, order(i64::MAX)), (3, order(i64::MAX))]);
        assert_eq!(skipped, 0);
        assert_eq!(customers[0].items, 2 * i128::from(i64::MAX));
    }

    #[test]
    fn names_are_cut_by_characters_not_bytes() {
        let text = report(
            &[
                customer("Ólafur Þórsson Jr", 1.0),
                customer("Đặng Thu Hà", 0.5),
            ],
            0,
        );
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[1], "Ólafur Þórsson      1      1       1.00");
        assert_eq!(lines[2], "Đặng Thu Hà         1      1       0.50");
    }

    #[test]
    fn equal_totals_keep_the_order_customers_first_appear_in() {
        let text = report(
            &[
                customer("Ben", 9.0),
                customer("Ana", 9.0),
                customer("Zoë", 9.0),
            ],
            0,
        );
        let names: Vec<&str> = text
            .lines()
            .skip(1)
            .take(3)
            .filter_map(|l| l.split(' ').next())
            .collect();
        assert_eq!(names, ["Ben", "Ana", "Zoë"]);
    }
}
