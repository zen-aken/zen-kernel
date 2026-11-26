pub mod page_table;

use core::ptr::write_bytes;
use limine::memmap;

use crate::{
    EXECUTABLE_ADDRESSES, MEMMAP,
    arch::x64::cpu::load_cr3,
    dprintln,
    memory::{
        MEMORY,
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

pub static mut PML4_ADDR: *mut PML4 = 0 as *mut PML4;

pub fn init() {
    unsafe {
        println!("[VMM] initializing...");
        let kaddr = EXECUTABLE_ADDRESSES.response().unwrap();
        let (kvirt, kphys) = (kaddr.virtual_base, kaddr.physical_base);
        MEMORY.kernel_pml4 = phys_alloc().unwrap();
        PML4_ADDR = (MEMORY.kernel_pml4 + MEMORY.hhdm) as *mut PML4;
        write_bytes(PML4_ADDR as *mut u8, 0, 4096);
        let (hhdm, kernel_pml4) = (MEMORY.hhdm, MEMORY.kernel_pml4);
        dprintln!(
            "[VMM] hhdm={:#x} kvirt={:#x} kphys={:#x} pml4 phys={:#x}",
            hhdm,
            kvirt,
            kphys,
            kernel_pml4
        );

        let sections = [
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
        ];

        for (name, base, end, flags) in sections {
            dprintln!(
                "[VMM] map {} {:#x}..{:#x} flags={:#x}",
                name,
                base,
                end,
                flags
            );
            map_range(
                MEMORY.kernel_pml4,
                MEMORY.hhdm,
                base,
                base - kvirt + kphys,
                flags,
                (end - base) as usize,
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
            dprintln!("[VMM] HHDM map {:#x}..{:#x}", base, end);
            map_range(
                MEMORY.kernel_pml4,
                MEMORY.hhdm,
                MEMORY.hhdm + base,
                base,
                NX | WRITABLE,
                (end - base) as usize,
            );
        }

        dprintln!("[VMM] loading CR3");
        load_cr3(MEMORY.kernel_pml4);
        dprintln!("[VMM] CR3 loaded");
        println!("[VMM] OK");
    }
}
