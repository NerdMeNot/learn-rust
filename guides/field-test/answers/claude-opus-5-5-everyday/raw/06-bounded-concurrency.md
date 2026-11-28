```rust
//! Bounded-concurrency, order-preserving async map.

use std::future::Future;
use std::sync::Arc;

use tokio::task::{JoinError, JoinSet};

/// Runs `f` on every item in `items`, with at most `limit` invocations in
/// flight at once, and returns the results in the same order as `items`.
///
/// Each invocation runs as its own Tokio task, so with a multi-threaded
/// runtime the work can run in parallel. This function must be called from
/// within a Tokio runtime.
///
/// - A `limit` of `0` is treated as `1`, so the call can still finish.
/// - If any invocation panics, the panic is passed on to the caller. The
///   remaining tasks are aborted.
/// - If the returned future is dropped before it finishes, all in-flight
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

    // `R` is not required to be `Clone`, so build the slots one by one.
    let mut results: Vec<Option<R>> = (0..len).map(|_| None).collect();
    let mut set: JoinSet<(usize, R)> = JoinSet::new();

    for (index, item) in items.into_iter().enumerate() {
        // Wait for a free slot before starting another task.
        if set.len() >= limit {
            if let Some(joined) = set.join_next().await {
                let (i, r) = unwrap_join(joined);
                results[i] = Some(r);
            }
        }

        let f = Arc::clone(&f);
        set.spawn(async move { (index, f(item).await) });
    }

    // Collect whatever is still running.
    while let Some(joined) = set.join_next().await {
        let (i, r) = unwrap_join(joined);
        results[i] = Some(r);
    }

    results
        .into_iter()
        .map(|r| r.expect("every spawned task produces exactly one result"))
        .collect()
}

/// Returns a task's output, or passes on its panic to the caller.
fn unwrap_join<V>(joined: Result<V, JoinError>) -> V {
    match joined {
        Ok(v) => v,
        Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
        Err(e) => panic!("map_concurrent task failed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn preserves_order() {
        let items: Vec<u64> = (0..20).collect();
        let out = map_concurrent(items, 4, |x| async move {
            // Make later items tend to finish first.
            tokio::time::sleep(Duration::from_millis(20 - x)).await;
            x * 2
        })
        .await;
        assert_eq!(out, (0..20).map(|x| x * 2).collect::<Vec<_>>());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn respects_limit() {
        let current = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let (c, p) = (Arc::clone(&current), Arc::clone(&peak));

        let out = map_concurrent((0..50).collect::<Vec<usize>>(), 3, move |x| {
            let (c, p) = (Arc::clone(&c), Arc::clone(&p));
            async move {
                let now = c.fetch_add(1, Ordering::SeqCst) + 1;
                p.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(5)).await;
                c.fetch_sub(1, Ordering::SeqCst);
                x
            }
        })
        .await;

        assert_eq!(out, (0..50).collect::<Vec<_>>());
        assert!(peak.load(Ordering::SeqCst) <= 3);
        assert!(peak.load(Ordering::SeqCst) >= 1);
    }

    #[tokio::test]
    async fn empty_and_zero_limit() {
        let out: Vec<i32> = map_concurrent(Vec::<i32>::new(), 0, |x| async move { x }).await;
        assert!(out.is_empty());

        let out = map_concurrent(vec![1, 2, 3], 0, |x| async move { x + 1 }).await;
        assert_eq!(out, vec![2, 3, 4]);
    }

    #[tokio::test]
    #[should_panic(expected = "boom")]
    async fn propagates_panic() {
        let _ = map_concurrent(vec![1, 2, 3], 2, |x| async move {
            if x == 2 {
                panic!("boom");
            }
            x
        })
        .await;
    }
}
```