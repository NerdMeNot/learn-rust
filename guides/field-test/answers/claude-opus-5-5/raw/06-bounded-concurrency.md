```rust
//! Bounded-concurrency, order-preserving async mapping.

use std::future::Future;
use std::sync::Arc;

use tokio::task::JoinSet;

/// Runs `f` on every item, with at most `limit` operations in flight at once,
/// and returns the results in the same order as `items`.
///
/// A `limit` of `0` is treated as `1`.
///
/// Each operation is spawned as a Tokio task, so this must be called from
/// within a Tokio runtime (current-thread or multi-threaded).
///
/// # Panics
///
/// If any operation panics, the panic is propagated to the caller once it is
/// observed. All remaining in-flight operations are aborted.
///
/// # Cancellation
///
/// If the returned future is dropped before completion, all in-flight
/// operations are aborted and no further operations are started.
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

    // Dropping the JoinSet aborts every task still in it, which gives us
    // cleanup on both panic propagation and cancellation of this future.
    let mut set: JoinSet<(usize, R)> = JoinSet::new();
    let mut pending = items.into_iter().enumerate();

    loop {
        // Top up to `limit` in-flight operations.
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

        match set.join_next().await {
            Some(Ok((index, output))) => results[index] = Some(output),
            Some(Err(err)) => {
                if err.is_panic() {
                    std::panic::resume_unwind(err.into_panic());
                }
                // Tasks are only cancelled externally if the runtime is
                // shutting down; there is no meaningful result to return.
                panic!("map_concurrent: task was cancelled: {err}");
            }
            // Set is empty and nothing left to spawn.
            None => break,
        }
    }

    results
        .into_iter()
        .map(|r| r.expect("map_concurrent: every item produces exactly one result"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::map_concurrent;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    async fn check_order_and_limit(limit: usize) {
        let in_flight = Arc::new(AtomicUsize::new(0));
        let max_seen = Arc::new(AtomicUsize::new(0));

        let items: Vec<u64> = (0..20).collect();
        let (inf, max) = (Arc::clone(&in_flight), Arc::clone(&max_seen));
        let out = map_concurrent(items, limit, move |x| {
            let (inf, max) = (Arc::clone(&inf), Arc::clone(&max));
            async move {
                let now = inf.fetch_add(1, Ordering::SeqCst) + 1;
                max.fetch_max(now, Ordering::SeqCst);
                // Later items finish sooner, to scramble completion order.
                tokio::time::sleep(Duration::from_millis(20 - x)).await;
                inf.fetch_sub(1, Ordering::SeqCst);
                x * 2
            }
        })
        .await;

        assert_eq!(out, (0..20).map(|x| x * 2).collect::<Vec<_>>());
        let effective = limit.max(1);
        assert!(max_seen.load(Ordering::SeqCst) <= effective);
        assert_eq!(in_flight.load(Ordering::SeqCst), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn current_thread() {
        for limit in [0, 1, 3, 100] {
            check_order_and_limit(limit).await;
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn multi_thread() {
        for limit in [0, 1, 3, 100] {
            check_order_and_limit(limit).await;
        }
    }

    #[tokio::test]
    async fn empty_input() {
        let out: Vec<i32> = map_concurrent(Vec::<i32>::new(), 4, |x| async move { x }).await;
        assert!(out.is_empty());
    }

    #[tokio::test]
    #[should_panic(expected = "boom")]
    async fn propagates_panics() {
        map_concurrent(vec![1, 2, 3], 2, |x| async move {
            if x == 2 {
                panic!("boom");
            }
            x
        })
        .await;
    }
}
```

Notes on the design:
- **Ordering:** each task returns its original index alongside its result, and results are slotted into a pre-sized `Vec<Option<R>>`, so completion order doesn't matter.
- **Limit:** a `JoinSet` is topped up to `limit` tasks, and a new one is spawned only after one finishes, so at most `limit` run at once.
- **Runtimes:** it only relies on `JoinSet` (the `rt` feature), which works on both runtime flavors. The `Send + 'static` bounds you specified are exactly what `spawn` needs. `F` is shared through an `Arc`.
- **Failure handling:** a panic in any operation is re-raised in the caller with its original payload. Dropping the returned future aborts any work still in flight.