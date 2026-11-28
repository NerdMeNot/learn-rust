```rust
//! Bounded-concurrency, order-preserving async map built on Tokio.

use std::future::Future;
use std::panic;
use std::sync::Arc;

use tokio::task::JoinSet;

/// Runs `f` on every item, with at most `limit` operations in flight at once,
/// and returns the results in the same order as `items`.
///
/// - A `limit` of `0` is treated as `1`.
/// - Each operation is spawned as a Tokio task, so this works on both the
///   current-thread and the multi-threaded runtime. It must be called from
///   within a Tokio runtime.
/// - Tasks are spawned lazily: a new item is started only when a slot frees
///   up, so at most `limit` tasks exist at any moment.
/// - If any operation panics, the panic is propagated to the caller. The
///   remaining in-flight tasks are aborted when the internal `JoinSet` drops.
/// - If the returned future is dropped before completion, all in-flight
///   tasks are aborted.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = R> + Send + 'static,
{
    let limit = limit.max(1);
    let len = items.len();
    let f = Arc::new(f);

    let mut results: Vec<Option<R>> = Vec::with_capacity(len);
    results.resize_with(len, || None);

    let mut set: JoinSet<(usize, R)> = JoinSet::new();
    let mut pending = items.into_iter().enumerate();

    loop {
        // Fill the free slots.
        while set.len() < limit {
            let Some((index, item)) = pending.next() else {
                break;
            };
            let f = Arc::clone(&f);
            set.spawn(async move {
                let output = (*f)(item).await;
                (index, output)
            });
        }

        // Wait for one task to finish; `None` means nothing is left to run.
        match set.join_next().await {
            Some(Ok((index, output))) => {
                results[index] = Some(output);
            }
            Some(Err(err)) => {
                if err.is_panic() {
                    panic::resume_unwind(err.into_panic());
                }
                // Only reachable if the runtime is shutting down and cancels
                // our tasks; there is no sensible result to return.
                panic!("map_concurrent: task was cancelled: {err}");
            }
            None => break,
        }
    }

    results
        .into_iter()
        .map(|slot| slot.expect("map_concurrent: every task stores its result before completing"))
        .collect()
}
```

**How it works:** It keeps up to `limit` tasks in a `JoinSet`, each tagged with its item's index. Each time a task finishes, its result goes into the matching slot and the next item is spawned. Because the results are stored by index, the output order matches the input order even though tasks finish out of order.

**Why it works on both runtimes:**
- `JoinSet` only needs the `rt` feature.
- On the current-thread runtime, the spawned tasks run whenever `join_next().await` yields.

**Why there are no extra bounds:**
- `f` is shared across tasks through an `Arc`, which is why `F: Send + Sync` is enough.
- The results are kept as `Option<R>`, so `R` does not need to implement `Default` or `Clone`.