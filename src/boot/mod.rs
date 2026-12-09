#![allow(dead_code)]

pub mod limine_loader;

use crate::{
    boot::limine_loader::{ACPI, EXECUTABLE_ADDRESSES, HHDM, MEMMAP},
    println,
};
use limine::memmap;

/// Memory map
///
/// `regions` - Check MemoryRegion struct
///
/// `length` - Count of memory regions
pub struct MemoryMap {
    pub regions: [MemoryRegion; 256],
    pub length: usize,
}

/// A contiguous physical memory region.
///
/// `base` - Physical start address.
///
/// `len` - Length in bytes.
///
/// `kind` - Region type.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MemoryRegion {
    pub base: u64,
    pub length: u64,
    pub kind: MemoryKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    Usable,
    Reserved,
    AcpiReclaimable,
    AcpiNvs,
    BootloaderReclaimable,
    Kernel,
    Framebuffer,
    BadMemory,
}

/// Kernel executable address
///
/// `physical_base` - Physical address of kernel start
///
/// `virtual_base` - Virtual address of kernel start
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutableAddress {
    pub physical_base: u64,
    pub virtual_base: u64,
}

/// Bootloader-independent boot data, filled once at startup by the
/// bootloader adapter. The rest of the kernel reads from this instead of
/// querying the bootloader again.
///
/// `hhdm` - Higher-half direct map offset.
///
/// `memory_map` - Check MemoryMap struct
///
/// `rsdp` - Virtual address of RSDP.
#[allow(dead_code)]
pub struct BootInfo {
    pub hhdm: u64,
    pub memory_map: MemoryMap,
    pub executable_address: ExecutableAddress,
    pub rsdp: u64,
}

/// Returns higher half kernel offset
pub fn get_hhdm() -> u64 {
    let hhdm = match HHDM.response() {
        Some(hhdm) => hhdm.offset,
        None => panic!("[PANIC] HHDM not found."),
    };
    hhdm
}

/// Returns memory map
pub fn get_memory_map() -> MemoryMap {
    let mut memory_map = MemoryMap {
        regions: [MemoryRegion {
            base: 0,
            length: 0,
            kind: MemoryKind::Reserved,
        }; 256],
        length: 0,
    };

    let memory_map_data = match MEMMAP.response() {
        Some(memory_map) => memory_map,
        None => panic!("[PANIC] Memory map not found."),
    };

    let mut len = 0;
    for entry in memory_map_data.entries() {
        if len >= 256 {
            panic!("[PANIC] Too many memory regions.")
        }

        let memory_region = MemoryRegion {
            base: entry.base,
            length: entry.length,
            kind: match entry.type_ {
                memmap::MEMMAP_USABLE => MemoryKind::Usable,
                memmap::MEMMAP_RESERVED => MemoryKind::Reserved,
                memmap::MEMMAP_ACPI_RECLAIMABLE => MemoryKind::AcpiReclaimable,
                memmap::MEMMAP_ACPI_NVS => MemoryKind::AcpiNvs,
                memmap::MEMMAP_BAD_MEMORY => MemoryKind::BadMemory,
                memmap::MEMMAP_BOOTLOADER_RECLAIMABLE => MemoryKind::BootloaderReclaimable,
                memmap::MEMMAP_EXECUTABLE_AND_MODULES => MemoryKind::Kernel,
                memmap::MEMMAP_FRAMEBUFFER => MemoryKind::Framebuffer,
                memmap::MEMMAP_MAPPED_RESERVED => MemoryKind::Reserved,
                _ => panic!("[PANIC] Unknown memory region type"),
            },
        };

        memory_map.regions[len] = memory_region;
        memory_map.length = len;
        len += 1;
    }
    memory_map
}

/// Returns kernel physical and virtual address
pub fn get_executable_addresses() -> ExecutableAddress {
    let executable_addresses = EXECUTABLE_ADDRESSES.response().expect(
        "[PANIC] Couldn't find executable address in boot::mod::set_executable_addresses()",
    );

    ExecutableAddress {
        physical_base: executable_addresses.physical_base,
        virtual_base: executable_addresses.virtual_base,
    }
}

/// Returns virtual address of rsdp
pub fn get_rsdp() -> u64 {
    let acpi_address = ACPI
        .response()
        .expect("[PANIC] Can't get HHDM in boot::get_rsdp")
        .address;

    println!("{:#x}", acpi_address as u64);
    acpi_address as u64
}
