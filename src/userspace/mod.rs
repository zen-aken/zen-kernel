mod syscall;

const USER_CODE: u64 = 0x40_0000;
const USER_STACK_PAGE: u64 = 0x7FFF_FFFF_E000;
const USER_STACK_TOP: u64 = USER_STACK_PAGE + 0x1000 - 16; // 0x7FFF_FFFF_EFF0

use crate::{
    memory::{
        MEMORY,
        pmm::phys_alloc,
        vmm::page_table::{NX, PRESENT, USER, WRITABLE, map},
    },
    println,
};
use core::{arch::asm, ptr::write_bytes};

static TEST_APP: &[u8] = include_bytes!("../../test.bin");

pub fn run_user() {
    syscall::init();

    assert!(TEST_APP.len() <= 4096);
    let code_page = phys_alloc().unwrap();
    let stack_page = phys_alloc().unwrap();
    unsafe {
        write_bytes((code_page + MEMORY.hhdm) as *mut u8, 0, 4096);
        write_bytes((stack_page + MEMORY.hhdm) as *mut u8, 0, 4096);
        core::ptr::copy_nonoverlapping(
            TEST_APP.as_ptr(),
            (code_page + MEMORY.hhdm) as *mut u8,
            TEST_APP.len(),
        );
        map(
            MEMORY.kernel_pml4,
            MEMORY.hhdm,
            USER_CODE,
            code_page,
            PRESENT | USER,
        );
        map(
            MEMORY.kernel_pml4,
            MEMORY.hhdm,
            USER_STACK_PAGE,
            stack_page,
            PRESENT | USER | WRITABLE | NX,
        );

        asm!(
            "push 0x1b",
            "push {sp}",
            "push 0x202",
            "push 0x23",
            "push {ip}",
            "iretq",
            sp = in(reg) USER_STACK_TOP,
            ip = in(reg) USER_CODE,
            options(noreturn)
        );
    }
}
