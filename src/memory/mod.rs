use crate::{HHDM, println};

pub mod heap;
pub mod pmm;
pub mod vmm;

#[allow(dead_code)]
pub struct Memory {
    pub hhdm: u64,
    pub kernel_pml4: u64,
}

/// A general struct for all memory based variables
///
/// * `hhdm` - Higher half kernel offset
/// * `kernel_pml4` - Physical address of kernel PML4
pub static mut MEMORY: Memory = Memory {
    hhdm: 0,
    kernel_pml4: 0,
};

pub fn init() {
    println!("[MEMORY] Initializing memory...");
    unsafe {
        MEMORY.hhdm = HHDM.response().unwrap().offset;
    }
    pmm::init();
    vmm::init();
    heap::init();
    println!("[MEMORY] OK")
}
