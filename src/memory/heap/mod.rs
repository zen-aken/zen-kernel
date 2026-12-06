mod bump;

use core::cell::UnsafeCell;

use crate::{
    boot::get_hhdm,
    dprintln,
    memory::{
        KERNEL_PML4_PHYSICAL,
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

    let hhdm = get_hhdm();

    let kernel_pml4_phys = KERNEL_PML4_PHYSICAL
        .get()
        .expect("[PANIC] Couldn't get KERNEL_PML4_PHYSICAL in memory::heap::init()");

    // Map heap regions
    for off in (0..HEAP_SIZE).step_by(4096) {
        let heap_phys = phys_alloc().unwrap();
        map_range(
            *kernel_pml4_phys,
            hhdm,
            HEAP_START + off as u64,
            heap_phys,
            PRESENT | WRITABLE | NX,
            4096,
        );
    }

    println!("[HEAP] OK");
}
