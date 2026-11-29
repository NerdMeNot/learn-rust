//! `order_total` on the real in-memory catalog. An integration test is a crate of
//! its own, linked to the one `shop_core` library that `shop-storage` uses too.

use shop_core::{Catalog, Money, Product, order_total};
use shop_storage::MemoryCatalog;

#[test]
fn totals_on_a_real_catalog() {
    let catalog = MemoryCatalog::new();
    let tea =
        Product { sku: "TEA".parse().unwrap(), name: "Tea".into(), price: Money::from_cents(450) };
    catalog.put(tea).unwrap();
    let lines = [("TEA".parse().unwrap(), 2)];
    assert_eq!(order_total(&catalog, &lines), Ok(Money::from_cents(900)));
}
