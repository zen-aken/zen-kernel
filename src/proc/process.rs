use core::{
    ptr::write_bytes,
    sync::atomic::{AtomicU64, Ordering},
};

use alloc::vec::Vec;
use spin::Mutex;

use crate::{
    boot::get_hhdm,
    memory::{
        KERNEL_PML4_VIRTUAL,
        pmm::phys_alloc,
        vmm::page_table::{NX, USER, WRITABLE, map},
    },
};

const USER_SPACE_TOP: u64 = 0x7FFF_FFFF_E000;
const USER_STACK_SIZE: usize = 16; // 64Kib

#[derive(Debug)]
#[repr(u8)]
#[allow(dead_code)]
pub enum State {
    Ready,
    Running,
    Blocked,
    Dead,
}

#[allow(dead_code)]
pub struct Process {
    pub pid: u64,
    pub state: State,
    pub pc: u64,
    pub sp: u64,
    pub regs: [u64; 16],
    pub pml4: u64,
}

impl Process {
    pub fn new(program_entry_address: u64) -> Process {
        let hhdm = get_hhdm();

        let kernel_pml4_virtual = KERNEL_PML4_VIRTUAL
            .get()
            .expect("[PANIC] Couldn't get KERNEL_PML4_VIRTUAL in proc::process::Process::new()");

        // PID
        let pid = NEXT_PID.fetch_add(1, Ordering::Relaxed);

        // Page Table
        let new_pml4_frame = phys_alloc().unwrap();
        let new_pml4 = (new_pml4_frame + hhdm) as *mut u64;
        let kernel_pml4 = *kernel_pml4_virtual as *mut u64;

        unsafe {
            write_bytes(new_pml4, 0, 512);
            for i in 256..512 {
                *new_pml4.add(i) = *(kernel_pml4).add(i);
            }
        }

        // Stack
        for i in 1..=USER_STACK_SIZE {
            let page = phys_alloc().unwrap();
            unsafe {
                map(
                    new_pml4_frame,
                    hhdm,
                    USER_SPACE_TOP - (i * 4096) as u64,
                    page,
                    USER | WRITABLE | NX,
                );
                write_bytes((page + hhdm) as *mut u64, 0, 512);
            }
        }

        Process {
            pid: pid,
            state: State::Ready,
            pc: program_entry_address,
            sp: USER_SPACE_TOP,
            regs: [0u64; 16],
            pml4: new_pml4_frame as u64,
        }
    }
}

pub static PID_TABLE: Mutex<Vec<Process>> = Mutex::new(Vec::new());
static NEXT_PID: AtomicU64 = AtomicU64::new(0);
