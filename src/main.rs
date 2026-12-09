#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]

mod boot;

mod arch;
mod debug;
mod drivers;
mod memory;
mod proc;
mod timer;
mod userspace;

extern crate alloc;

use crate::arch::x64::cpu;
use core::{arch::asm, panic::PanicInfo};

#[unsafe(no_mangle)]
extern "C" fn kernel() -> ! {
    cpu::init();
    memory::init();
    timer::init();
    userspace::init();

    loop {
        unsafe {
            asm!("hlt", options(nomem, nostack));
        }
    }
}

#[panic_handler]
pub fn panic(info: &PanicInfo) -> ! {
    println!("{}", info.message());
    println!("{}", info);
    loop {
        unsafe { asm!("cli; hlt") }
    }
}
