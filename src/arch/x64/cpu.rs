#![allow(dead_code)]

use core::arch::asm;

use crate::arch::x64::{gdt, idt, pic, tss};

// MSR
pub const IA32_APIC_BASE: u32 = 0x1B;
pub const IA32_XAPIC_DISABLE_STATUS: u32 = 0xBD;
pub const IA32_SYSENTER_CS: u32 = 0x174;
pub const IA32_SYSENTER_ESP: u32 = 0x175;
pub const IA32_SYSENTER_EIP: u32 = 0x176;
pub const IA32_EFER: u32 = 0xC000_0080;
pub const IA32_STAR: u32 = 0xC000_0081;
pub const IA32_LSTAR: u32 = 0xC000_0082;
pub const IA32_SFMASK: u32 = 0xC000_0084;

#[inline(always)]
pub fn read_cr2() -> u64 {
    let v: u64;
    unsafe {
        asm!("mov {}, cr2", out(reg) v, options(nomem, nostack, preserves_flags));
    }
    v
}

#[inline(always)]
#[allow(dead_code)]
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

pub fn enter_usermode(pml4: u64, entry: u64, rsp: u64) -> ! {
    unsafe {
        core::arch::asm!(
            "mov cr3, {cr3}",
            "push {ss}",
            "push {rsp}",
            "push {rflags}",
            "push {cs}",
            "push {rip}",
            "iretq",
            cr3 = in(reg) pml4,
            ss = in(reg) 0x1Bu64,
            rsp = in(reg) rsp,
            rflags = in(reg) 0x202u64,
            cs = in(reg) 0x23u64,
            rip = in(reg) entry,
            options(noreturn)
        );
    }
}

pub fn init() {
    gdt::init();
    idt::init();
    tss::init();
    pic::init();
}
