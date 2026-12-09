use crate::{
    arch::x64::cpu::{IA32_EFER, IA32_LSTAR, IA32_SFMASK, IA32_STAR, read_msr, write_msr},
    memory::pmm::phys_alloc,
    phys_to_virt, println,
    timer::TICK_COUNT,
};

static mut KERNEL_RSP: u64 = 0;
static mut USER_RSP: u64 = 0;

pub fn init() {
    unsafe {
        let top = phys_to_virt!(phys_alloc().unwrap() + 4096);
        KERNEL_RSP = top;
    }

    // turn on syscall extension
    write_msr(IA32_EFER, read_msr(IA32_EFER) | 1);
    // Write kernel code and segment address to STAR to switch segments on syscall
    write_msr(IA32_STAR, (0x10u64 << 48) | (0x08u64 << 32));
    // Write syscall handler address to LSTAR
    write_msr(IA32_LSTAR, syscall_entry as *const () as u64);
    // Mask IF, TF, DF for safety
    write_msr(IA32_SFMASK, 0x100 | 0x200 | 0x400);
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
            unsafe { core::arch::asm!("sti; hlt") }
            println!(
                "tick count {}",
                TICK_COUNT.load(core::sync::atomic::Ordering::Relaxed)
            )
        },
        _ => u64::MAX,
    }
}

// fn sys_write(dest: u64, str: *const u8, len: usize) {}
