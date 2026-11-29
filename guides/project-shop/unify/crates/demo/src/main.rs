//! `shop-demo`: the shop with three sample products, answering a fixed script.

use shop_api::Api;
use shop_storage::MemoryCatalog;

fn main() {
    let api = Api::new(Box::new(MemoryCatalog::new()));
    for request in ["LIST", "TOTAL TEA:2 POT"] {
        let response = api.handle(request);
        println!("> {request}\n{} {}", response.status, response.body);
    }
}
