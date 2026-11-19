use crate::println;

pub mod pmm;
pub mod vmm;

pub fn init() {
    println!("[MEMORY] Initializing memory...");
    pmm::init();
    vmm::init();
    println!("[MEMORY] OK")
}
