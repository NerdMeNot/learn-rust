I'm using tokio in a Rust library crate (edition 2024). The only dependency is `tokio = { version = "=1.54.1", features = ["rt", "rt-multi-thread", "macros", "sync", "time"] }`; no other crates are available.

Please write `src/lib.rs` with a function that runs an async operation for every item, with at most `limit` operations in flight at once, and returns the results in the same order as the items:

```rust
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = R> + Send + 'static;
```

A `limit` of 0 should be treated as 1. It has to work on both the current-thread and the multi-threaded runtime.

Reply with the complete file in a single ```rust code block.
