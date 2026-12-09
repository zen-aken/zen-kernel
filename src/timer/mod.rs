use core::sync::atomic::AtomicU64;

use crate::arch::x64::lapic;

pub static TICK_COUNT: AtomicU64 = AtomicU64::new(0);

pub fn init() {
    lapic::init();
}
