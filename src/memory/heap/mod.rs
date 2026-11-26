mod bump;

use core::cell::UnsafeCell;

use crate::{
    dprintln,
    memory::{
        MEMORY,
        pmm::phys_alloc,
        vmm::page_table::{NX, PRESENT, WRITABLE, map_range},
    },
    println,
};

const HEAP_START: u64 = 0xFFFF_C900_0000_0000;
const HEAP_SIZE: usize = 64 * 1024; // 64Kib

#[global_allocator]
static BUMP_ALLOCATOR: bump::Allocator = bump::Allocator {
    next: UnsafeCell::new(HEAP_START as usize),
    end: HEAP_START as usize + HEAP_SIZE,
};

pub fn init() {
    println!("[HEAP] initializing...");
    dprintln!("[HEAP] start address: {:#x}", HEAP_START);
    dprintln!("[HEAP] size: {}", HEAP_SIZE);

    unsafe {
        // Map heap regions
        for off in (0..HEAP_SIZE).step_by(4096) {
            let heap_phys = phys_alloc().unwrap();
            map_range(
                MEMORY.kernel_pml4,
                MEMORY.hhdm,
                HEAP_START + off as u64,
                heap_phys,
                PRESENT | WRITABLE | NX,
                4096,
            );
        }
    }

    println!("[HEAP] OK");
}
