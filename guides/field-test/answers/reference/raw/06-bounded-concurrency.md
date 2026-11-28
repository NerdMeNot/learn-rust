```rust
//! Running an async operation over many items, a bounded number at a time.

use std::future::Future;

use tokio::task::{JoinError, JoinSet};

/// Runs `f` on every item with at most `limit` calls in flight (0 counts as 1), and
/// returns the results in the order of `items`. If a call panics, so does this function.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
{
    let limit = limit.max(1);
    let mut slots: Vec<Option<R>> = Vec::with_capacity(items.len());
    slots.resize_with(items.len(), || None);
    let mut running = JoinSet::new();
    for (index, item) in items.into_iter().enumerate() {
        // Never more than `limit` tasks exist: wait for one to finish before starting the next.
        if running.len() >= limit
            && let Some(done) = running.join_next().await
        {
            store(&mut slots, done);
        }
        let call = f(item);
        running.spawn(async move { (index, call.await) });
    }
    while let Some(done) = running.join_next().await {
        store(&mut slots, done);
    }
    // Every index was spawned once and every task was joined, so every slot is filled.
    slots.into_iter().flatten().collect()
}

fn store<R>(slots: &mut [Option<R>], done: Result<(usize, R), JoinError>) {
    match done {
        Ok((index, result)) => {
            if let Some(slot) = slots.get_mut(index) {
                *slot = Some(result);
            }
        }
        // The tasks are never aborted, so a JoinError is a panic in `f`: pass it on.
        Err(error) => match error.try_into_panic() {
            Ok(payload) => std::panic::resume_unwind(payload),
            Err(error) => panic!("a task was cancelled: {error}"),
        },
    }
}
```
