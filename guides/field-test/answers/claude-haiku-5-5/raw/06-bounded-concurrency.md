```rust
use std::sync::Arc;

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// Runs `f` on every item with at most `limit` operations in flight at once.
///
/// The results are returned in the same order as `items`. A `limit` of 0 is
/// treated as 1. If an operation panics, the panic is propagated to the caller.
/// Dropping the returned future aborts any operations still running.
pub async fn map_concurrent<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
    F: Fn(T) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = R> + Send + 'static,
{
    let limit = limit.max(1);
    let len = items.len();
    let f = Arc::new(f);
    let semaphore = Arc::new(Semaphore::new(limit));
    let mut tasks = JoinSet::new();

    for (idx, item) in items.into_iter().enumerate() {
        // Waits here until a slot is free, so at most `limit` tasks are alive at once.
        let permit = semaphore
            .clone()
            .acquire_owned()
            .await
            .expect("semaphore is never closed");
        let f = Arc::clone(&f);
        tasks.spawn(async move {
            let _permit = permit; // released when the task finishes
            (idx, f(item).await)
        });
    }

    let mut results: Vec<Option<R>> = (0..len).map(|_| None).collect();
    while let Some(joined) = tasks.join_next().await {
        match joined {
            Ok((idx, value)) => results[idx] = Some(value),
            Err(err) => {
                if err.is_panic() {
                    std::panic::resume_unwind(err.into_panic());
                }
                panic!("map_concurrent task was cancelled unexpectedly");
            }
        }
    }

    results
        .into_iter()
        .map(|r| r.expect("every task produces a result"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[tokio::test]
    async fn preserves_order() {
        let out = map_concurrent(vec![3u64, 1, 2], 2, |n| async move {
            tokio::time::sleep(Duration::from_millis(n * 10)).await;
            n * 100
        })
        .await;
        assert_eq!(out, vec![300, 100, 200]);
    }

    #[tokio::test]
    async fn respects_limit() {
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let (a, p) = (active.clone(), peak.clone());

        let out = map_concurrent((0..20usize).collect(), 3, move |i| {
            let (a, p) = (a.clone(), p.clone());
            async move {
                let now = a.fetch_add(1, Ordering::SeqCst) + 1;
                p.fetch_max(now, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(5)).await;
                a.fetch_sub(1, Ordering::SeqCst);
                i * 2
            }
        })
        .await;

        assert_eq!(out, (0..20).map(|i| i * 2).collect::<Vec<_>>());
        assert!(peak.load(Ordering::SeqCst) <= 3);
    }

    #[tokio::test]
    async fn zero_limit_runs_one_at_a_time() {
        let out = map_concurrent(vec![1, 2, 3], 0, |n: i32| async move { n + 1 }).await;
        assert_eq!(out, vec![2, 3, 4]);
    }

    #[tokio::test]
    async fn empty_input() {
        let out: Vec<i32> = map_concurrent(Vec::new(), 4, |n: i32| async move { n }).await;
        assert!(out.is_empty());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn multi_thread_preserves_order() {
        let out = map_concurrent((0..100usize).collect(), 8, |i| async move {
            tokio::time::sleep(Duration::from_millis((100 - i as u64) % 7)).await;
            i
        })
        .await;
        assert_eq!(out, (0..100).collect::<Vec<_>>());
    }
}
```

I haven't compiled this, since you asked for the file contents. Running `cargo test` will confirm it builds on your toolchain.