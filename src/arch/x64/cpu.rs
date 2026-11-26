use core::arch::asm;

use crate::arch::x64::{gdt, idt, tss};

#[inline(always)]
pub fn read_cr2() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr2", out(reg) v, options(nomem, nostack, preserves_flags));
    }
    v
}

#[inline(always)]
pub fn load_cr3(pml4_phys: u64) {
    unsafe {
        asm!("mov cr3, {}", in(reg) pml4_phys, options(nostack));
    }
}

pub fn init() {
    gdt::init();
    idt::init();
    tss::init();
}
