use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};

#[cfg(feature = "samples")]
use shop_core::Money;
use shop_core::{Catalog, Error, Product, Sku};

/// A catalog that lives as long as the program.
#[derive(Debug, Default)]
pub struct MemoryCatalog {
    items: Mutex<BTreeMap<Sku, Product>>,
}

impl MemoryCatalog {
    /// An empty catalog, or, with the `samples` feature on, one that starts
    /// with three sample products.
    pub fn new() -> MemoryCatalog {
        let catalog = MemoryCatalog::default();
        #[cfg(feature = "samples")]
        for (sku, cents, name) in [("MUG", 1200, "Enamel mug"), ("POT", 2800, "Teapot"), ("TEA", 450, "Green tea, 100 g")] {
            let sku: Sku = sku.parse().expect("the sample SKUs are valid");
            let product = Product { sku: sku.clone(), name: name.to_string(), price: Money::from_cents(cents) };
            catalog.items.lock().unwrap().insert(sku, product);
        }
        catalog
    }

    fn items(&self) -> Result<MutexGuard<'_, BTreeMap<Sku, Product>>, Error> {
        self.items.lock().map_err(|_| Error::Store("lock poisoned".into()))
    }
}

impl Catalog for MemoryCatalog {
    fn get(&self, sku: &Sku) -> Result<Option<Product>, Error> {
        Ok(self.items()?.get(sku).cloned())
    }

    fn put(&self, product: Product) -> Result<(), Error> {
        self.items()?.insert(product.sku.clone(), product);
        Ok(())
    }

    fn list(&self) -> Result<Vec<Product>, Error> {
        Ok(self.items()?.values().cloned().collect())
    }
}
