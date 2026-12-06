pub mod page_table;

use core::ptr::write_bytes;

use crate::{
    arch::x64::cpu::load_cr3,
    boot::{MemoryKind, get_executable_addresses, get_hhdm, get_memory_map},
    dprintln,
    memory::{
        KERNEL_PML4_PHYSICAL, KERNEL_PML4_VIRTUAL,
        pmm::phys_alloc,
        vmm::page_table::{NX, WRITABLE, map_range},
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

    let hhdm = get_hhdm();
    let memory_map = get_memory_map();
    let executable_addresses = get_executable_addresses();

    KERNEL_PML4_PHYSICAL.call_once(|| {
        phys_alloc().expect(
            "[PANIC] Couldn't allocate physical address for PML4 in memory::vmm::mod::init()",
        )
    });
    let kernel_pml4_physical = &KERNEL_PML4_PHYSICAL
        .get()
        .expect("[PANIC] Couldn't get KERNEL_PMl4_PHYSICAL in memory::vmm::mod::init()");

    KERNEL_PML4_VIRTUAL.call_once(|| *kernel_pml4_physical + hhdm);
    let kernel_pml4_virtual = KERNEL_PML4_VIRTUAL
        .get()
        .expect("[PANIC] Couldn't get KERNEL_PMl4_VIRTUAL in memory::vmm::mod::init()");

    unsafe {
        write_bytes(*kernel_pml4_virtual as *mut u8, 0, 4096);
        dprintln!(
            "[VMM] hhdm={:#x} kvirt={:#x} kphys={:#x} pml4 phys={:#x}",
            hhdm,
            executable_addresses.virtual_base,
            executable_addresses.physical_base,
            kernel_pml4_physical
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
                **kernel_pml4_physical,
                hhdm,
                base,
                base - executable_addresses.virtual_base + executable_addresses.physical_base,
                flags,
                (end - base) as usize,
            );
        }

        for i in 0..memory_map.length {
            let entry = memory_map.regions[i as usize];

            if entry.kind == MemoryKind::Reserved || entry.kind == MemoryKind::BadMemory {
                continue;
            }

            let base = entry.base & !0xFFF;
            let end = (entry.base + entry.length + 0xFFF) & !0xFFF;
            dprintln!("[VMM] HHDM map {:#x}..{:#x}", base, end);
            map_range(
                **kernel_pml4_physical,
                hhdm,
                hhdm + base,
                base,
                NX | WRITABLE,
                (end - base) as usize,
            );
        }

        dprintln!("[VMM] loading CR3");
        load_cr3(**kernel_pml4_physical);
        dprintln!("[VMM] CR3 loaded");
        println!("[VMM] OK");
    }
}
