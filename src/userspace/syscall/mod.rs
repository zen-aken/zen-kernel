use crate::{
    arch::x64::cpu::{EFER, FSMAKS, LSTAR, STAR, read_msr, write_msr},
    boot::get_hhdm,
    memory::pmm::phys_alloc,
    println,
};

static mut KERNEL_RSP: u64 = 0;
static mut USER_RSP: u64 = 0;

pub fn init() {
    let hhdm = get_hhdm();
    unsafe {
        let top = phys_alloc().unwrap() + hhdm + 4096;
        KERNEL_RSP = top;
    }

    // turn on syscall extension
    write_msr(EFER, read_msr(EFER) | 1);
    // Write kernel code and segment address to STAR to switch segments on syscall
    write_msr(STAR, (0x10u64 << 48) | (0x08u64 << 32));
    // Write syscall handler address to LSTAR
    write_msr(LSTAR, syscall_entry as *const () as u64);
    // Mask IF, TF, DF for safety
    write_msr(FSMAKS, 0x100 | 0x200 | 0x400);
}

#[unsafe(naked)]
extern "C" fn syscall_entry() {
    core::arch::naked_asm!(
        "mov [rip + {u}], rsp",
        "mov rsp, [rip + {k}]",
        "push rcx",
        "push r11",
        "mov rcx, rdx",
        "mov rdx, rsi",
        "mov rsi, rdi",
        "mov rdi, rax",
        "call {h}",
        "pop r11",
        "pop rcx",
        "mov rsp, [rip + {u}]",
        "sysretq",
        u = sym USER_RSP,
        k = sym KERNEL_RSP,
        h = sym syscall_handler,
    );
}

extern "C" fn syscall_handler(syscall_number: u64, in1: u64, in2: u64, _in3: u64) -> u64 {
    println!("syscall id: {}", syscall_number);
    match syscall_number {
        // write(str, len)
        0 => {
            let s = unsafe { core::slice::from_raw_parts(in1 as *const u8, in2 as usize) };
            if let Ok(t) = core::str::from_utf8(s) {
                crate::print!("{}", t);
            }
            0
        }
        1 => loop {
            unsafe { core::arch::asm!("hlt") }
        },
        _ => u64::MAX,
    }
}

// fn sys_write(dest: u64, str: *const u8, len: usize) {}
