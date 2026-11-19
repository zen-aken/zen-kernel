mod page_table;

use core::ptr::write_bytes;
use limine::memmap;

use crate::{
    EXECUTABLE_ADDRESSES, HHDM, MEMMAP,
    arch::x64::cpu::load_cr3,
    dprintln,
    memory::{
        pmm::phys_alloc,
        vmm::page_table::{NX, PML4, WRITABLE, map_range},
    },
    println,
};
unsafe extern "C" {
    static __limine_start: u8;
    static __limine_end: u8;
    static __text_start: u8;
    static __text_end: u8;
    static __rodata_start: u8;
    static __rodata_end: u8;
    static __data_start: u8;
    static __data_end: u8;
}

pub fn init() {
    println!("[VMM] initializing...");
    let hhdm = HHDM.response().unwrap().offset;
    let kaddr = EXECUTABLE_ADDRESSES.response().unwrap();
    let (kvirt, kphys) = (kaddr.virtual_base, kaddr.physical_base);
    dprintln!(
        "[VMM] hhdm={:#x} kvirt={:#x} kphys={:#x}",
        hhdm,
        kvirt,
        kphys
    );

    let pml4_phys = phys_alloc().unwrap();
    let pml4 = (pml4_phys + hhdm) as *mut PML4;
    unsafe { write_bytes(pml4 as *mut u8, 0, 4096) };
    dprintln!("[VMM] pml4 phys={:#x}", pml4_phys);

    let sections = unsafe {
        [
            (
                "limine",
                &__limine_start as *const u8 as u64,
                &__limine_end as *const u8 as u64,
                NX | WRITABLE,
            ),
            (
                "text",
                &__text_start as *const u8 as u64,
                &__text_end as *const u8 as u64,
                0,
            ),
            (
                "rodata",
                &__rodata_start as *const u8 as u64,
                &__rodata_end as *const u8 as u64,
                NX,
            ),
            (
                "data",
                &__data_start as *const u8 as u64,
                &__data_end as *const u8 as u64,
                NX | WRITABLE,
            ),
        ]
    };
    for (name, s, e, flags) in sections {
        dprintln!("[VMM] map {} {:#x}..{:#x} flags={:#x}", name, s, e, flags);
        map_range(
            phys_alloc,
            pml4,
            hhdm,
            s,
            s - kvirt + kphys,
            flags,
            (e - s) as usize,
        );
    }

    for e in MEMMAP.response().unwrap().entries() {
        match e.type_ {
            memmap::MEMMAP_USABLE
            | memmap::MEMMAP_ACPI_RECLAIMABLE
            | memmap::MEMMAP_ACPI_NVS
            | memmap::MEMMAP_BOOTLOADER_RECLAIMABLE
            | memmap::MEMMAP_EXECUTABLE_AND_MODULES
            | memmap::MEMMAP_FRAMEBUFFER => {}
            _ => continue,
        }
        let base = e.base & !0xFFF;
        let end = (e.base + e.length + 0xFFF) & !0xFFF;
        dprintln!("[VMM] hhdm map {:#x}..{:#x}", base, end);
        map_range(
            phys_alloc,
            pml4,
            hhdm,
            hhdm + base,
            base,
            NX | WRITABLE,
            (end - base) as usize,
        );
    }

    dprintln!("[VMM] loading CR3");
    load_cr3(pml4_phys);
    dprintln!("[VMM] CR3 loaded");
    println!("[VMM] OK");
}
