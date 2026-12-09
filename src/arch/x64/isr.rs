use core::sync::atomic::Ordering;

use crate::{
    arch::x64::{cpu::read_cr2, lapic::end_of_interrupt},
    boot::get_hhdm,
    println,
    timer::TICK_COUNT,
};

#[repr(C)]
pub struct InterruptStackFrame {
    ip: usize,
    cs: usize,
    flags: usize,
    sp: usize,
    ss: usize,
}

pub extern "x86-interrupt" fn page_fault(stack_frame: InterruptStackFrame, error: u64) {
    let hhdm = get_hhdm();
    let cr2 = read_cr2();

    // Userspace addresses must be under HHDM offset otherwise page fault is for kernel memory space
    if cr2 < hhdm {
        // kill process and return
        println!("---------- User Page Fault ----------");
        println!("Fault address: {:#x}", cr2);
        println!("Error code:    {:#x}", error);
        println!(
            "present={} write={} user={} rsvd={} fetch={}",
            error & 1 != 0,
            error & 2 != 0,
            error & 4 != 0,
            error & 8 != 0,
            error & 16 != 0
        );
        println!("RIP:   {:#x}", stack_frame.ip);
        println!("CS:    {:#x}", stack_frame.cs);
        println!("FLAGS: {:#x}", stack_frame.flags);
        println!("SP:    {:#x}", stack_frame.sp);
        println!("SS:    {:#x}", stack_frame.ss);

        // for now
        unsafe {
            core::arch::asm!("hlt");
        }
        return;
    }

    // If the error is in the kernel then just write registers and halt the cpu
    println!("---------- Kernel Page Fault ----------");
    println!("Fault address: {:#x}", cr2);
    println!("Error code:    {:#x}", error);
    println!(
        "present={} write={} user={} rsvd={} fetch={}",
        error & 1 != 0,
        error & 2 != 0,
        error & 4 != 0,
        error & 8 != 0,
        error & 16 != 0
    );
    println!("RIP:   {:#x}", stack_frame.ip);
    println!("CS:    {:#x}", stack_frame.cs);
    println!("FLAGS: {:#x}", stack_frame.flags);
    println!("SP:    {:#x}", stack_frame.sp);
    println!("SS:    {:#x}", stack_frame.ss);

    unsafe {
        core::arch::asm!("cli; hlt", options(nomem, nostack));
    }
}

pub extern "x86-interrupt" fn double_fault(stack_frame: InterruptStackFrame, error: u64) -> ! {
    println!("---------- Double Fault ----------");
    println!("DOUBLE FAULT (error: {})", error);
    println!("RIP:   {:#x}", stack_frame.ip);
    println!("CS:    {:#x}", stack_frame.cs);
    println!("FLAGS: {:#x}", stack_frame.flags);
    println!("SP:    {:#x}", stack_frame.sp);
    println!("SS:    {:#x}", stack_frame.ss);

    loop {
        unsafe {
            core::arch::asm!("cli; hlt", options(nomem, nostack));
        }
    }
}

pub extern "x86-interrupt" fn timer_handler(_: InterruptStackFrame) {
    TICK_COUNT.fetch_add(1, Ordering::Release);
    end_of_interrupt();
}

pub extern "x86-interrupt" fn spurious_handler(_: InterruptStackFrame) {}
