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
    /// An empty catalog.
    pub fn new() -> MemoryCatalog {
        MemoryCatalog::default()
    }

    /// A catalog that starts with three sample products, for demos.
    /// Only there with the `samples` feature on.
    #[cfg(feature = "samples")]
    pub fn with_samples() -> MemoryCatalog {
        let samples = [
            ("MUG", 1200, "Enamel mug"),
            ("POT", 2800, "Teapot"),
            ("TEA", 450, "Green tea, 100 g"),
        ];
        let items = samples
            .into_iter()
            .map(|(sku, cents, name)| {
                let sku: Sku = sku.parse().expect("the sample SKUs are valid");
                let product = Product {
                    sku: sku.clone(),
                    name: name.to_string(),
                    price: Money::from_cents(cents),
                };
                (sku, product)
            })
            .collect();
        MemoryCatalog { items: Mutex::new(items) }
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

    fn remove(&self, sku: &Sku) -> Result<bool, Error> {
        Ok(self.items()?.remove(sku).is_some())
    }

    fn list(&self) -> Result<Vec<Product>, Error> {
        Ok(self.items()?.values().cloned().collect())
    }
}
