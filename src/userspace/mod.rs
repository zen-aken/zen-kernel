use crate::{
    arch::x64::cpu::enter_usermode,
    proc::{elf::load_elf, process::PID_TABLE},
};

mod syscall;

static INIT_PROCESS_BYTES: &[u8] = include_bytes!("../../test.elf");

pub fn init() {
    syscall::init();
    let pid = match load_elf(INIT_PROCESS_BYTES) {
        Some(pid) => pid,
        None => panic!("Init process PID not found."),
    };
    let (pml4, entry, rsp) = {
        let table = PID_TABLE.lock();
        let p = table.get(pid).unwrap();
        (p.pml4, p.pc, p.sp)
    };
    enter_usermode(pml4, entry, rsp)
}
