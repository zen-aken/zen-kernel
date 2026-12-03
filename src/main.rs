#![feature(abi_x86_interrupt)]
#![no_std]
#![no_main]

mod arch;
mod debug;
mod drivers;
mod memory;
mod proc;
mod userspace;

extern crate alloc;

use crate::arch::x64::cpu;
use core::{arch::asm, panic::PanicInfo};
use limine::{
    BaseRevision, RequestsEndMarker, RequestsStartMarker,
    request::{ExecutableAddressRequest, HhdmRequest, MemmapRequest},
};

#[used]
#[unsafe(link_section = ".limine_requests_start")]
static START: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
pub static HHDM: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
pub static MEMMAP: MemmapRequest = MemmapRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
pub static EXECUTABLE_ADDRESSES: ExecutableAddressRequest = ExecutableAddressRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static END: RequestsEndMarker = RequestsEndMarker::new();

#[unsafe(no_mangle)]
extern "C" fn kernel() -> ! {
    assert!(BASE_REVISION.is_supported());

    cpu::init();
    memory::init();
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
