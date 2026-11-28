use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use solution::map_concurrent;
use tokio::time::{sleep, timeout};

/// Counts the calls in flight and remembers the most seen at once.
#[derive(Default)]
struct Gauge {
    now: AtomicUsize,
    max: AtomicUsize,
    calls: AtomicUsize,
}

impl Gauge {
    fn enter(&self) {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let n = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.max.fetch_max(n, Ordering::SeqCst);
    }
    fn leave(&self) {
        self.now.fetch_sub(1, Ordering::SeqCst);
    }
    fn max(&self) -> usize {
        self.max.load(Ordering::SeqCst)
    }
}

/// Runs map_concurrent over 0..n where each call sleeps `ms` and returns its item times 10.
async fn run(n: usize, limit: usize, ms: u64) -> (Vec<usize>, Arc<Gauge>) {
    let gauge = Arc::new(Gauge::default());
    let g = Arc::clone(&gauge);
    let items: Vec<usize> = (0..n).collect();
    let fut = map_concurrent(items, limit, move |i: usize| {
        let g = Arc::clone(&g);
        async move {
            g.enter();
            sleep(Duration::from_millis(ms)).await;
            g.leave();
            i * 10
        }
    });
    let out = timeout(Duration::from_secs(10), fut)
        .await
        .expect("map_concurrent did not finish within 10 s");
    (out, gauge)
}

fn expected(n: usize) -> Vec<usize> {
    (0..n).map(|i| i * 10).collect()
}

#[tokio::test]
async fn empty_input_gives_an_empty_vec() {
    let (out, gauge) = run(0, 4, 10).await;
    assert!(out.is_empty());
    assert_eq!(gauge.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn results_are_in_input_order_even_when_later_items_finish_first() {
    let items: Vec<u64> = (0..8).collect();
    let fut = map_concurrent(items, 8, |i: u64| async move {
        // Item 0 sleeps longest, item 7 shortest.
        sleep(Duration::from_millis((8 - i) * 15)).await;
        format!("item {i}")
    });
    let out = timeout(Duration::from_secs(10), fut)
        .await
        .expect("did not finish");
    let want: Vec<String> = (0..8).map(|i| format!("item {i}")).collect();
    assert_eq!(out, want);
}

#[tokio::test]
async fn every_item_is_processed_once() {
    let (out, gauge) = run(25, 4, 1).await;
    assert_eq!(out, expected(25));
    assert_eq!(gauge.calls.load(Ordering::SeqCst), 25);
}

#[tokio::test]
async fn never_more_than_limit_in_flight() {
    let (out, gauge) = run(20, 3, 10).await;
    assert_eq!(out, expected(20));
    assert!(
        gauge.max() <= 3,
        "{} calls were in flight at once, limit 3",
        gauge.max()
    );
}

#[tokio::test]
async fn runs_up_to_limit_at_once() {
    let (_, gauge) = run(20, 3, 20).await;
    assert_eq!(gauge.max(), 3, "calls should overlap up to the limit");
}

#[tokio::test]
async fn limit_larger_than_the_number_of_items() {
    let (out, gauge) = run(5, 100, 20).await;
    assert_eq!(out, expected(5));
    assert_eq!(gauge.max(), 5);
}

#[tokio::test]
async fn limit_one_runs_one_at_a_time() {
    let (out, gauge) = run(6, 1, 5).await;
    assert_eq!(out, expected(6));
    assert_eq!(gauge.max(), 1);
}

#[tokio::test]
async fn limit_zero_is_treated_as_one() {
    let (out, gauge) = run(6, 0, 5).await;
    assert_eq!(out, expected(6));
    assert_eq!(gauge.max(), 1);
}

#[tokio::test]
async fn the_limit_makes_it_faster_than_one_at_a_time() {
    // 12 calls of 50 ms: about 600 ms one at a time, about 150 ms four at a time.
    let start = Instant::now();
    let (out, _) = run(12, 4, 50).await;
    let took = start.elapsed();
    assert_eq!(out, expected(12));
    assert!(took < Duration::from_millis(450), "took {took:?}");
}

#[tokio::test]
async fn other_tasks_keep_running_meanwhile() {
    // On the current-thread runtime, a ticker started beside map_concurrent should wake up
    // on time: map_concurrent must not block the thread while it waits.
    let start = Instant::now();
    let ticker = async {
        sleep(Duration::from_millis(30)).await;
        start.elapsed()
    };
    let ((out, _), ticked_at) = tokio::join!(run(10, 2, 40), ticker);
    assert_eq!(out, expected(10));
    assert!(
        ticked_at < Duration::from_millis(150),
        "the ticker woke after {ticked_at:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn works_on_the_multi_threaded_runtime() {
    let (out, gauge) = run(40, 4, 5).await;
    assert_eq!(out, expected(40));
    assert!(gauge.max() <= 4, "{} in flight, limit 4", gauge.max());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn many_items_on_the_multi_threaded_runtime() {
    let (out, gauge) = run(2_000, 16, 0).await;
    assert_eq!(out, expected(2_000));
    assert!(gauge.max() <= 16, "{} in flight, limit 16", gauge.max());
}

#[tokio::test]
async fn results_need_not_be_clone() {
    struct NotClone(usize);
    let fut = map_concurrent(vec![1usize, 2, 3], 2, |i| async move { NotClone(i * 2) });
    let out = timeout(Duration::from_secs(10), fut)
        .await
        .expect("did not finish");
    let values: Vec<usize> = out.into_iter().map(|n| n.0).collect();
    assert_eq!(values, vec![2, 4, 6]);
}
