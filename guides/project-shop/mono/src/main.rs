//! `shop [--db FILE] [REQUEST...]`: the whole shop in one crate.

mod api;
mod catalog;
mod error;
mod file;
mod memory;
mod money;
mod product;

use std::io::{self, BufRead};
use std::process::ExitCode;

use api::Api;
use catalog::Catalog;
use file::FileCatalog;
use memory::MemoryCatalog;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let catalog: Box<dyn Catalog> = if args.first().map(String::as_str) == Some("--db") {
        if args.len() < 2 {
            eprintln!("shop: --db needs a file name");
            return ExitCode::from(2);
        }
        let path = args[1].clone();
        args.drain(..2);
        Box::new(FileCatalog::new(path))
    } else {
        Box::new(MemoryCatalog::new())
    };
    let api = Api::new(catalog);

    let requests: Vec<String> = if args.is_empty() {
        io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()).collect()
    } else {
        vec![args.join(" ")]
    };

    let mut failed = false;
    for request in requests {
        let response = api.handle(&request);
        println!("{} {}", response.status, response.body);
        failed |= response.status >= 400;
    }
    if failed { ExitCode::from(1) } else { ExitCode::SUCCESS }
}
