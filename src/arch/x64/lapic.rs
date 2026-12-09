#![allow(dead_code)]

use core::{
    ptr::write_volatile,
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{
    arch::x64::cpu::{IA32_APIC_BASE, read_msr, write_msr},
    dprintln,
    memory::{
        KERNEL_PML4_PHYSICAL,
        vmm::page_table::{PCD, PRESENT, PWT, WRITABLE, map},
    },
    phys_to_virt,
};

// Virtual address
static LAPIC_ADDRESS: AtomicU64 = AtomicU64::new(0);

const LAPIC_ID: u32 = 0x20;
const LAPIC_VERSION: u32 = 0x30;
const LAPIC_TASK_PRIORITY: u32 = 0x80;
const LAPIC_ARBITRATION_PRIORITY: u32 = 0x90;
const LAPIC_PROCESSOR_PRIORITY: u32 = 0xA0;
const LAPIC_END_OF_INTERRUPT: u32 = 0xB0;
const LAPIC_REMOTE_READ: u32 = 0xC0;
const LAPIC_LOGICAL_DESTINATION: u32 = 0xD0;
const LAPIC_DESTINATION_FORMAT: u32 = 0xE0;
const LAPIC_SPURIOUS_INTERRUPT_VECTOR: u32 = 0xF0;

pub fn init() {
    dprintln!("[LAPIC] Initializing lapic.");

    let msr = read_msr(IA32_APIC_BASE);
    let phys = msr & 0x000F_FFFF_FFFF_F000;
    let virt = phys_to_virt!(phys);
    dprintln!("[LAPIC] LAPIC phys: {:#x} virt: {:#x}", phys, virt);

    let pml4 = KERNEL_PML4_PHYSICAL
        .get()
        .expect("KERNEL_PML4_VIRTUAL not set in lapic::init()");
    map(*pml4, virt, phys, WRITABLE | PRESENT | PCD | PWT);

    LAPIC_ADDRESS.store(virt, Ordering::Relaxed);

    write_msr(IA32_APIC_BASE as u32, msr | (1 << 11));
    unsafe {
        write_volatile((virt + LAPIC_TASK_PRIORITY as u64) as *mut u32, 0);
        write_volatile(
            (virt + LAPIC_SPURIOUS_INTERRUPT_VECTOR as u64) as *mut u32,
            0x100 | 0xFF,
        );
        write_volatile((virt + 0x3E0) as *mut u32, 0x3); // divide by 16
        write_volatile((virt + 0x320) as *mut u32, 0x20 | (1 << 17)); // vector 0x20, periodic
        write_volatile((virt + 0x380) as *mut u32, 0x0010_0000); // initial count
    }
    dprintln!("[LAPIC] Initialization successful.")
}

pub fn end_of_interrupt() {
    let base = LAPIC_ADDRESS.load(Ordering::Relaxed);
    unsafe {
        write_volatile((base as u64 + LAPIC_END_OF_INTERRUPT as u64) as *mut u32, 0);
    }
}
