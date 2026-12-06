use crate::{arch::x64::acpi::Acpi_Standard_Header, println};

#[repr(C, packed)]
struct Madt {
    header: Acpi_Standard_Header,
    lapic_address: u32,
    flags: u32,
}

// Virtual address
static mut MADT_ADDRESS: u64 = 0;

pub fn get_madt() {
    let madt_address = match find_xsdt_entry(*b"APIC") {
        Some(address) => address,
        None => panic!("[PANIC] Failed to get MADT address"),
    };
    unsafe {
        MADT_ADDRESS = madt_address + MEMORY.hhdm;
        println!("{:#x}", madt_address + MEMORY.hhdm)
    }
    unsafe { MADT_ADDRESS as *const Madt };
    let madt = unsafe { (MADT_ADDRESS as *const Madt).read_unaligned() };
    println!("{}", str::from_utf8(&madt.header.signature).unwrap());
    let addr = madt.lapic_address;
    println!("{:#x}", addr);
}
