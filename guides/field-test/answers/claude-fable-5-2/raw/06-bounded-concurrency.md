```rust
use std::future::Future;
use std::sync::Arc;

use tokio::task::{JoinError, JoinSet};

/// Runs `f` on every item with at most `limit` operations in flight at once
/// and returns the results in the same order as `items`.
///
/// A `limit` of 0 is treated as 1.
///
/// Each operation runs as its own tokio task, so this works on both the
/// current-thread and the multi-threaded runtime. If an operation panics,
/// the panic is propagated to the caller and the remaining operations are
/// aborted. Dropping the returned future also aborts all in-flight operations.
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

    // The JoinSet holds exactly the in-flight tasks; it aborts them all on drop.
    let mut in_flight: JoinSet<(usize, R)> = JoinSet::new();

    for (index, item) in items.into_iter().enumerate() {
        // Wait for a free slot before starting the next operation.
        while in_flight.len() >= limit {
            match in_flight.join_next().await {
                Some(joined) => store(&mut results, joined),
                None => break,
            }
        }

        let f = Arc::clone(&f);
        in_flight.spawn(async move { (index, f(item).await) });
    }

    // Drain whatever is still running.
    while let Some(joined) = in_flight.join_next().await {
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
        Err(err) => match err.try_into_panic() {
            // Re-raise the operation's panic in the caller.
            Ok(payload) => std::panic::resume_unwind(payload),
            // Only reachable if the task was cancelled, e.g. runtime shutdown.
            Err(err) => panic!("map_concurrent task did not complete: {err}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::map_concurrent;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    async fn check(limit: usize, expected_max: usize) {
        let current = Arc::new(AtomicUsize::new(0));
        let max_seen = Arc::new(AtomicUsize::new(0));
        let items: Vec<u64> = (0..20).collect();

        let (c, m) = (current.clone(), max_seen.clone());
        let out = map_concurrent(items.clone(), limit, move |n| {
            let (c, m) = (c.clone(), m.clone());
            async move {
                let now = c.fetch_add(1, Ordering::SeqCst) + 1;
                m.fetch_max(now, Ordering::SeqCst);
                // Later items finish sooner, to exercise ordering.
                tokio::time::sleep(Duration::from_millis(25 - n)).await;
                c.fetch_sub(1, Ordering::SeqCst);
                n * 2
            }
        })
        .await;

        assert_eq!(out, items.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert!(max_seen.load(Ordering::SeqCst) <= expected_max);
    }

    #[tokio::test]
    async fn current_thread() {
        check(3, 3).await;
        check(0, 1).await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn multi_thread() {
        check(3, 3).await;
        check(0, 1).await;
        check(100, 20).await;
    }

    #[tokio::test]
    async fn empty_input() {
        let out: Vec<u8> = map_concurrent(Vec::<u8>::new(), 4, |n| async move { n }).await;
        assert!(out.is_empty());
    }
}
```

I have not compiled this or run the tests here, so run `cargo test` before relying on it.