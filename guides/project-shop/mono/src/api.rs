//! The shop's API: one text request in, a status and a body out.
//!
//! | Request | Meaning |
//! | --- | --- |
//! | `PUT <sku> <cents> <name...>` | add or replace a product |
//! | `GET <sku>` | show a product |
//! | `LIST` | show every product |
//! | `TOTAL <sku>:<quantity> ...` | price an order |

use crate::catalog::{Catalog, order_total};
use crate::error::Error;
use crate::money::Money;
use crate::product::{Product, Sku};

/// What [`Api::handle`] returns. The status numbers follow HTTP's meanings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Response {
    /// 200 ok, 201 created, 400 bad request, 404 not found, 500 server error.
    pub(crate) status: u16,
    /// Text for the caller.
    pub(crate) body: String,
}

/// The handler. It owns a catalog behind the [`Catalog`] trait and does not
/// know which kind.
pub(crate) struct Api {
    catalog: Box<dyn Catalog>,
}

impl Api {
    /// An API on top of `catalog`.
    pub(crate) fn new(catalog: Box<dyn Catalog>) -> Api {
        Api { catalog }
    }

    /// Runs one request line.
    pub(crate) fn handle(&self, request: &str) -> Response {
        match self.run(request) {
            Ok(response) => response,
            Err(e) => Response { status: status_of(&e), body: e.to_string() },
        }
    }

    fn run(&self, request: &str) -> Result<Response, Error> {
        // Up to four pieces: the name of a PUT is everything after the price.
        let parts: Vec<&str> = request.trim().splitn(4, ' ').collect();
        match parts.as_slice() {
            ["PUT", sku, cents, name] => {
                // SKUs come from the admin tool, already checked.
                let sku = Sku(sku.to_string());
                let price: Money = cents.parse()?;
                self.catalog.put(Product { sku, name: name.trim().to_string(), price })?;
                Ok(Response { status: 201, body: "stored".into() })
            }
            ["GET", sku] => {
                let sku: Sku = sku.parse()?;
                let product = self.catalog.get(&sku)?.ok_or(Error::NotFound(sku))?;
                Ok(Response { status: 200, body: product.to_string() })
            }
            ["LIST"] => {
                let lines: Vec<String> =
                    self.catalog.list()?.iter().map(Product::to_string).collect();
                Ok(Response { status: 200, body: lines.join("\n") })
            }
            ["TOTAL", _, ..] => {
                let mut lines = Vec::new();
                for word in request.split_whitespace().skip(1) {
                    let (sku, quantity) = word.split_once(':').unwrap_or((word, "1"));
                    let quantity: u32 = quantity
                        .parse()
                        .ok()
                        .filter(|q| *q > 0)
                        .ok_or_else(|| Error::InvalidQuantity(quantity.to_string()))?;
                    lines.push((sku.parse()?, quantity));
                }
                let total = order_total(&*self.catalog, &lines)?;
                Ok(Response { status: 200, body: total.to_string() })
            }
            _ => Ok(Response { status: 400, body: format!("unknown request {request:?}") }),
        }
    }
}

fn status_of(error: &Error) -> u16 {
    match error {
        Error::NotFound(_) => 404,
        Error::Store(_) => 500,
        _ => 400,
    }
}
