use core::fmt::Write;

use crate::arch::x64::io::outb;
use crate::drivers::serial::ns16550::SerialPort;

pub struct Debug {}

impl Debug {
    pub fn serial_print_char(c: u8) {
        unsafe {
            outb(SerialPort::COM1 as u16, c);
        }
    }

    pub fn serial_print(s: &str) {
        for c in s.bytes() {
            Debug::serial_print_char(c);
        }
    }
}

impl Write for Debug {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        Debug::serial_print(s);
        Ok(())
    }
}

#[macro_export]
macro_rules! print{
    ($($arg:tt)*) => {{
        let _ = core::fmt::Write::write_fmt(
            &mut $crate::debug::Debug {},
            format_args!($($arg)*),
        );
    }};
}

#[macro_export]
macro_rules! println {
    ($($arg:tt)*) => {{
        let _ = core::fmt::Write::write_fmt(
            &mut $crate::debug::Debug {},
            format_args!($($arg)*),
        );
        $crate::debug::Debug::serial_print("\n");
    }};
}

#[macro_export]
macro_rules! dprintln {
    ($($arg:tt)*) => {{
        #[cfg(feature = "debug")]
        $crate::println!($($arg)*);
    }};
}

#[macro_export]
macro_rules! checksum {
    ($base:expr, $len:expr) => {{
        let bytes = unsafe { core::slice::from_raw_parts($base as *const u8, $len as usize) };
        bytes.iter().fold(0u8, |s, &b| s.wrapping_add(b)) == 0
    }};
}

#[macro_export]
macro_rules! phys_to_virt {
    ($phys:expr) => {
        (($phys as u64) + $crate::boot::get_hhdm()) as u64
    };
}

#[macro_export]
macro_rules! virt_to_phys {
    ($virt:expr) => {
        (($phys as u64) - $crate::boot::get_hhdm()) as u64
    };
}
