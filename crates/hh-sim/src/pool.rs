//! A grid's worker threads: a grid (`axes`, `experiment`, the searches) runs its games
//! on `--threads` workers, and results come back in item order, so the output is the
//! same on any thread count.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// `f(0..n)` on up to `threads` threads, each taking the next index as it frees;
/// results in index order, so the output never depends on the thread count.
pub(crate) fn par_map<T: Send>(n: usize, threads: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    // Wasm has no threads to spawn (the farm's bundle): its work runs inline. Native keeps a
    // spawned thread even for one (its 2 MiB stack, not the main thread's 1 MiB on Windows).
    if cfg!(target_arch = "wasm32") {
        return (0..n).map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<Option<T>>> = Mutex::new((0..n).map(|_| None).collect());
    // A farm run's file tree (files.rs) goes with the work to each thread.
    let tree = crate::files::current();
    std::thread::scope(|sc| {
        for _ in 0..threads.clamp(1, n.max(1)) {
            sc.spawn(|| {
                crate::files::with_tree(tree.clone(), || loop {
                    let j = next.fetch_add(1, Ordering::SeqCst);
                    if j >= n {
                        break;
                    }
                    let r = f(j);
                    out.lock().expect("no panics while held")[j] = Some(r);
                })
            });
        }
    });
    out.into_inner().expect("threads joined").into_iter().map(|r| r.expect("every job ran")).collect()
}
