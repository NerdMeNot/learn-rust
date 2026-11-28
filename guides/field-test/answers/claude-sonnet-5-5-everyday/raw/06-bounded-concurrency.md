```rust
//! Bounded-concurrency, order-preserving async map.

use tokio::task::JoinSet;

/// Runs `f` on every item in `items`, with at most `limit` futures in flight
/// at once, and returns the results in the same order as the input.
///
/// Each future is spawned as a tokio task, so this must be called from
/// within a tokio runtime. Work can run in parallel on a multi-threaded
/// runtime.
///
/// - A `limit` of `0` is treated as `1`.
/// - If any task panics, the panic is propagated to the caller and all
///   remaining tasks are aborted.
/// - If the returned future is dropped before completion, all in-flight
///   tasks are aborted.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = R> + Send + 'static,
{
    let limit = limit.max(1);
    let len = items.len();

    let mut results: Vec<Option<R>> = Vec::with_capacity(len);
    results.resize_with(len, || None);

    let mut pending = items.into_iter().enumerate();
    let mut set: JoinSet<(usize, R)> = JoinSet::new();

    // Fill the initial window.
    for (index, item) in pending.by_ref().take(limit) {
        let fut = f(item);
        set.spawn(async move { (index, fut.await) });
    }

    // Each time a task finishes, record its result and start the next item.
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((index, value)) => results[index] = Some(value),
            Err(err) if err.is_panic() => std::panic::resume_unwind(err.into_panic()),
            Err(err) => panic!("map_concurrent: task failed unexpectedly: {err}"),
        }

        if let Some((index, item)) = pending.next() {
            let fut = f(item);
            set.spawn(async move { (index, fut.await) });
        }
    }

    results
        .into_iter()
        .map(|r| r.expect("map_concurrent: every task should have produced a result"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::map_concurrent;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[tokio::test]
    async fn empty_input() {
        let out: Vec<u32> = map_concurrent(Vec::<u32>::new(), 4, |x| async move { x }).await;
        assert!(out.is_empty());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn preserves_order() {
        // Later items finish first, so completion order is reversed.
        let items: Vec<u64> = (0..20).collect();
        let out = map_concurrent(items, 5, |x| async move {
            tokio::time::sleep(Duration::from_millis(40 - 2 * x)).await;
            x * 10
        })
        .await;
        assert_eq!(out, (0..20).map(|x| x * 10).collect::<Vec<_>>());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn respects_limit() {
        let current = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));

        let (c, p) = (current.clone(), peak.clone());
        let out = map_concurrent((0..30).collect::<Vec<u32>>(), 3, move |x| {
            let (c, p) = (c.clone(), p.clone());
            async move {
                let now = c.fetch_add(1, Ordering::SeqCst) + 1;
                p.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(5)).await;
                c.fetch_sub(1, Ordering::SeqCst);
                x
            }
        })
        .await;

        assert_eq!(out, (0..30).collect::<Vec<_>>());
        assert!(peak.load(Ordering::SeqCst) <= 3);
        assert_eq!(current.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn zero_limit_is_treated_as_one() {
        let out = map_concurrent(vec![1, 2, 3], 0, |x| async move { x + 1 }).await;
        assert_eq!(out, vec![2, 3, 4]);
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

How it works:

- **Sliding window with `JoinSet`.** It spawns the first `limit` items. Each time one finishes, it starts the next one, so no more than `limit` tasks ever run at once. No semaphore is needed, and tasks are never spawned just to sit waiting.
- **Order.** Each task returns `(index, result)`, and the result goes into slot `index` of a pre-sized `Vec<Option<R>>`.
- **Edge cases.** A `limit` of `0` is treated as `1` so the function can't deadlock. A panic inside any task is re-raised in the caller with `resume_unwind`. When the `JoinSet` is dropped, either from that panic or because the caller cancels the future, all remaining tasks are aborted.
- **Where `f` runs.** `f(item)` is called on the calling task, and only the returned future is spawned. That's why `F` doesn't need to be wrapped in an `Arc`. If `f` does heavy synchronous work before returning its future, that work happens on the caller's task.