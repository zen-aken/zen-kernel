use core::arch::asm;

use crate::arch::x64::{gdt, idt, tss};

// MSR
pub const EFER: u32 = 0xC000_0080;
pub const STAR: u32 = 0xC000_0081;
pub const LSTAR: u32 = 0xC000_0082;
pub const FSMAKS: u32 = 0xC000_0084;

#[inline(always)]
pub fn read_cr2() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr2", out(reg) v, options(nomem, nostack, preserves_flags));
    }
    v
}

#[inline(always)]
pub fn read_cr3() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr3", out(reg) v, options(nomem, nostack, preserves_flags));
    }
    v
}

#[inline(always)]
pub fn load_cr3(pml4_phys: u64) {
    unsafe {
        asm!("mov cr3, {}", in(reg) pml4_phys, options(nostack));
    }
}

#[inline(always)]
pub fn write_msr(msr: u32, v: u64) {
    unsafe {
        asm!("wrmsr", in("ecx") msr, in("eax") v as u32, in("edx") (v >> 32) as u32);
    }
}

#[inline(always)]
pub fn read_msr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    unsafe {
        asm!("rdmsr", in("ecx") msr, out("eax") lo, out("edx") hi);
    }
    ((hi as u64) << 32) | lo as u64
}

pub fn init() {
    gdt::init();
    idt::init();
    tss::init();
}
