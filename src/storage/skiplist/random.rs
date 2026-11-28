use std::{
    cell::Cell,
    sync::atomic::{AtomicU64, Ordering},
};

const GOLDEN_RATIO_64: u64 = 0x9E37_79B9_7F4A_7C15;

static SEED: AtomicU64 = AtomicU64::new(GOLDEN_RATIO_64);

thread_local! {
    static STATE: Cell<u64> = Cell::new(SEED.fetch_add(GOLDEN_RATIO_64, Ordering::Relaxed) | 1);
}

fn next() -> u64 {
    STATE.with(|state| {
        let mut x = state.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        state.set(x);
        x
    })
}

pub fn height(max: usize) -> usize {
    let mut height = 1;
    while height < max && next().is_multiple_of(4) {
        height += 1;
    }
    height
}
