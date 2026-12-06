pub mod madt;

use crate::{boot::BOOT_INFO, checksum, dprintln};

#[repr(C, packed)]
pub struct Acpi_Standard_Header {
    signature: [u8; 4],
    length: u32,
    revision: u8,
    checksum: u8,
    oemid: [u8; 6],
    oem_table_id: [u8; 8],
    oem_revision: u32,
    creator_id: u32,
    creator_revision: u32,
}

#[repr(C, packed)]
pub struct Rsdp {
    signature: [u8; 8],
    checksum: u8,
    oemid: [u8; 6],
    revision: u8,
    rsdt_address: u32,
}

#[repr(C, packed)]
pub struct Xsdp {
    signature: [u8; 8],
    checksum: u8,
    oemid: [u8; 6],
    revision: u8,
    rsdt_address: u32,

    length: u32,
    xsdt_address: u32,
    extended_checksum: u8,
    reserved: [u8; 3],
}
// RSDT address (Virtual address)
static RSDT_ADDRESS: spin::Once<u64> = spin::Once::new();

// If xsdp available this will be true
static XSDP_DETECTED: spin::Once<bool> = spin::Once::new();

// XSDT address (Virtual address)
static XSDT_ADDRESS: spin::Once<u64> = spin::Once::new();

pub fn init() {
    let boot_info = match BOOT_INFO.get() {
        Some(boot_info) => boot_info,
        None => panic!("[Panic] Can't find boot info at ACPI init."),
    };

    let rsdp = unsafe { (boot_info.rsdp as *const Rsdp).read_unaligned() };
    dprintln!(
        "[ACPI] RSDP signature: {}",
        str::from_utf8(&rsdp.signature).unwrap()
    );

    let check_sum = checksum!(boot_info.rsdp as *const u8, 20);
    if check_sum == true {
        dprintln!("[ACPI] RSDP Checksum valid")
    }

    dprintln!("[ACPI] OEM id {}", str::from_utf8(&rsdp.oemid).unwrap());
    dprintln!(
        "[ACPI] RSDT address {:#x}",
        rsdp.rsdt_address as u64 + boot_info.hhdm
    );
    RSDT_ADDRESS.call_once(|| rsdp.rsdt_address as u64 + boot_info.hhdm);

    dprintln!("[ACPI] Revision: {}", rsdp.revision);
    if rsdp.revision >= 2 {
        dprintln!("[ACPI] XSDP available");
        XSDP_DETECTED.call_once(|| true);

        let xsdp = unsafe { (boot_info.rsdp as *const Xsdp).read_unaligned() };
        dprintln!("[ACPI] length: {}", { xsdp.length });

        if checksum!(boot_info.rsdp as *const u8, 36) {
            dprintln!("[ACPI] XSDT checksum valid");
        }

        dprintln!(
            "[ACPI] XSDT address: {:x}",
            xsdp.xsdt_address as u64 + boot_info.hhdm
        );
        XSDT_ADDRESS.call_once(|| xsdp.xsdt_address as u64 + boot_info.hhdm);
    }
}

// pub fn find_xsdt_entry(signature: [u8; 4]) -> Option<u64> {
//     let base = unsafe { XSDT_ADDRESS };

//     let len = unsafe { ((base + 4) as *const u32).read_unaligned() };
//     let count = (len - 36) / 8;
//     println!("[ACPI] XSDT entry count: {}", count);

//     for i in 0..count as u64 {
//         let address = unsafe { ((base + 36 + i * 8) as *const u64).read_unaligned() };
//         let header =
//             unsafe { ((address + MEMORY.hhdm) as *const Acpi_Standard_Header).read_unaligned() };
//         if header.signature == signature {
//             println!(
//                 "[ACPI] Requested entry found: {}",
//                 core::str::from_utf8(&header.signature).unwrap()
//             );
//             return Some(address);
//         }
//     }
//     None
// }
