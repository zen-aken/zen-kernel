use crate::println;

pub mod heap;
pub mod pmm;
pub mod vmm;

pub static KERNEL_PML4_PHYSICAL: spin::Once<u64> = spin::Once::new();
pub static KERNEL_PML4_VIRTUAL: spin::Once<u64> = spin::Once::new();

pub fn init() {
    println!("[MEMORY] Initializing memory...");
    pmm::init();
    vmm::init();
    heap::init();
    println!("[MEMORY] Initialized.")
}
