//! The debug checkpoints' rebuild, in a test binary of its own (383): `cargo test-all` starts
//! every binary at once, so a rebuild (one generalist career to timeline 4, ~20 s) runs from
//! the lane's first second beside the other tests. In `tests/cli.rs` it sorted last and
//! started after most of them, ~15-20 s later.

// As main.rs: games play about twice as fast on mimalloc.
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// 221: the saved debug checkpoints are rebuilt automatically when the rules, the config
/// or the player move (Matt, 2026-12-03): stale ones are written into the tree here, to be
/// committed with the change; the stale-checkpoint warning is the backstop.
#[test]
#[ignore = "slow lane: rebuilds stale debug checkpoints (one generalist career to timeline 4, ~20 s)"]
fn stale_checkpoints_are_rebuilt() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    // Under the lock a checkpoint-reading test takes too (`checkpoints::current`).
    if hh_sim::checkpoints::current(&root).unwrap().is_some() {
        assert_eq!(hh_sim::checkpoints::stale(&root).unwrap(), None);
    }
}
