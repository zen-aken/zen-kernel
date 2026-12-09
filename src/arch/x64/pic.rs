#![allow(dead_code)]

use crate::arch::x64::io::{io_wait, outb};

const PIC1: u16 = 0x20;
const PIC2: u16 = 0xA0;
const PIC1_COMMAND: u16 = PIC1;
const PIC2_COMMAND: u16 = PIC2;
const PIC1_DATA: u16 = PIC1 + 1;
const PIC2_DATA: u16 = PIC2 + 1;
const PIC_EOI: u16 = 0x20;

const ICW1_ICW4: u8 = 0x01;
const ICW1_SINGLE: u8 = 0x02;
const ICW1_INTERVAL4: u8 = 0x04;
const ICW1_LEVEL: u8 = 0x08;
const ICW1_INIT: u8 = 0x10;

const ICW4_8086: u8 = 0x01;
const ICW4_AUTO: u8 = 0x02;
const ICW4_BUF_SLAVE: u8 = 0x08;
const ICW4_BUF_MASTER: u8 = 0x0C;
const ICW4_SFNM: u8 = 0x10;

/// Remaps the Programmable Interrupt Controller (PIC).
///
/// # Arguments
/// * `offset_1` - Vector offset for the master PIC.
/// * `offset_2` - Vector offset for the slave PIC.
///
/// # Example
/// ```
/// pic_remap(0x20, 0x28);
/// ```
fn pic_remap(offset_1: u8, offset_2: u8) {
    unsafe {
        outb(PIC1_COMMAND, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC2_COMMAND, ICW1_INIT | ICW1_ICW4);
        io_wait();
        outb(PIC1_DATA, offset_1);
        io_wait();
        outb(PIC2_DATA, offset_2);
        io_wait();
        outb(PIC1_DATA, 4);
        io_wait();
        outb(PIC2_DATA, 2);
        io_wait();

        outb(PIC1_DATA, ICW4_8086);
        io_wait();
        outb(PIC2_DATA, ICW4_8086);
        io_wait();
    }
}

/// Disables both the master and slave Programmable Interrupt Controllers (PIC).
fn pic_disable() {
    unsafe {
        outb(PIC1_DATA, 0xFF);
        outb(PIC2_DATA, 0xFF);
    }
}

/// Initializes the interrupt controllers.
///
/// Remaps the legacy 8259 PIC to vectors `0xE0` and `0xE8`,
/// then disables the PIC to prevent legacy IRQ delivery.
/// The Local APIC (LAPIC) remains enabled and operational.
pub fn init() {
    pic_remap(0xE0, 0xE8);
    pic_disable();
}
