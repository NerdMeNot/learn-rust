```rust
use std::future::Future;
use std::panic;
use std::sync::Arc;

use tokio::task::{JoinError, JoinSet};

/// Runs `f` on every item with at most `limit` invocations in flight at once,
/// returning the results in the same order as `items`.
///
/// Notes:
/// - Must be called from within a Tokio runtime (each item runs as a spawned task).
/// - A `limit` of 0 is treated as 1, since otherwise no progress could be made.
/// - If `f` (or the future it returns) panics, the panic is propagated to the
///   caller and all remaining in-flight tasks are aborted.
/// - If the returned future is dropped, all in-flight tasks are aborted.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
{
    let limit = limit.max(1);
    let f = Arc::new(f);

    let mut results: Vec<Option<R>> = Vec::with_capacity(items.len());
    results.resize_with(items.len(), || None);

    // Dropping the JoinSet aborts every task still in it, which gives us
    // cleanup on both panic propagation and cancellation of this future.
    let mut tasks: JoinSet<(usize, R)> = JoinSet::new();

    for (index, item) in items.into_iter().enumerate() {
        // At capacity: wait for one task to finish before starting another.
        if tasks.len() >= limit {
            if let Some(joined) = tasks.join_next().await {
                store(&mut results, joined);
            }
        }

        let f = Arc::clone(&f);
        tasks.spawn(async move { (index, f(item).await) });
    }

    // Drain whatever is still running.
    while let Some(joined) = tasks.join_next().await {
        store(&mut results, joined);
    }

    results
        .into_iter()
        .map(|slot| slot.expect("every task stores exactly one result"))
        .collect()
}

fn store<R>(results: &mut [Option<R>], joined: Result<(usize, R), JoinError>) {
    match joined {
        Ok((index, value)) => results[index] = Some(value),
        Err(err) if err.is_panic() => panic::resume_unwind(err.into_panic()),
        // Tasks are never aborted while we are still awaiting them, so this
        // only happens if the runtime is shutting down underneath us.
        Err(err) => panic!("map_concurrent task was cancelled: {err}"),
    }
}
```

I have not compiled or tested this.

- **Zero limit:** a `limit` of 0 is treated as 1 rather than hanging or panicking. Say if you would prefer an assertion there.
- **Panics:** a panic in `f` is re-raised in the caller with its original payload.