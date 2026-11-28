```rust
use std::future::Future;
use std::panic;
use std::sync::Arc;

use tokio::sync::Semaphore;

/// Runs `f` on every item with at most `limit` invocations in flight at once,
/// and returns the results in the same order as `items`.
///
/// Each item runs in its own spawned task. Tasks wait on a shared semaphore
/// before calling `f`, so no more than `limit` futures returned by `f` are
/// polled concurrently.
///
/// If any invocation of `f` panics, the remaining tasks are aborted and the
/// panic is propagated to the caller.
///
/// # Panics
///
/// Panics if `limit` is zero, or if a task panics.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
{
    assert!(limit > 0, "map_concurrent: limit must be greater than 0");

    let semaphore = Arc::new(Semaphore::new(limit));
    let f = Arc::new(f);

    let mut handles = Vec::with_capacity(items.len());
    for item in items {
        let semaphore = Arc::clone(&semaphore);
        let f = Arc::clone(&f);
        handles.push(tokio::spawn(async move {
            let _permit = semaphore
                .acquire_owned()
                .await
                .expect("semaphore is never closed");
            (*f)(item).await
        }));
    }

    let mut results = Vec::with_capacity(handles.len());
    let mut handles = handles.into_iter();
    while let Some(handle) = handles.next() {
        match handle.await {
            Ok(result) => results.push(result),
            Err(err) => {
                // Stop the remaining work before propagating the failure.
                for remaining in handles {
                    remaining.abort();
                }
                if err.is_panic() {
                    panic::resume_unwind(err.into_panic());
                }
                panic!("map_concurrent: task was cancelled: {err}");
            }
        }
    }

    results
}
```

Notes:
- `limit == 0` panics up front. With a zero-permit semaphore, every task would wait forever, so failing fast is better.
- If `f` panics, the panic is re-raised in the caller and the other in-flight tasks are aborted.
- I haven't compiled this. It uses only `tokio::spawn` and `tokio::sync::Semaphore`, so it needs just the `rt` and `sync` features from your existing dependency line.