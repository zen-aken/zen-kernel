use core::ptr::write_bytes;

use crate::{
    memory::{
        MEMORY,
        pmm::phys_alloc,
        vmm::page_table::{NX, PRESENT, USER, WRITABLE, map},
    },
    proc::process::{PID_TABLE, Process},
};

fn check_header(bytes: &[u8]) -> bool {
    // Header size and magic (0x7F + 'ELF') control
    if bytes.len() < 64 || bytes[0..4] != [0x7F, b'E', b'L', b'F'] {
        return false;
    }

    // Bit size (only 64 bit is supported)
    if bytes[4] != 2 {
        return false;
    }

    // Reject big endian (x64 is little endian only)
    if bytes[5] != 1 {
        return false;
    }

    // Accept only EXEC (2) type // NOTE: add shared library (3) type
    if u16::from_le_bytes([bytes[16], bytes[17]]) != 2 {
        return false;
    }

    // Architecture (only x64 is allowed for now) // NOTE: add arm support
    if u16::from_le_bytes([bytes[18], bytes[19]]) != 0x3E {
        return false;
    }

    // Program header entry size must be 56
    if u16::from_le_bytes([bytes[54], bytes[55]]) != 56 {
        return false;
    }

    // Program header table must fit inside the file
    let phoff = u64::from_le_bytes(bytes[32..40].try_into().unwrap()) as usize;
    let phnum = u16::from_le_bytes([bytes[56], bytes[57]]) as usize;
    match phnum.checked_mul(56).and_then(|n| n.checked_add(phoff)) {
        Some(end) if end <= bytes.len() => {}
        _ => return false,
    }

    true
}

pub fn load_elf(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < 64 || !check_header(bytes) {
        return None;
    }

    let entry_address = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
    let ph_offset = u64::from_le_bytes(bytes[32..40].try_into().unwrap()) as usize;
    let ph_size = u16::from_le_bytes([bytes[54], bytes[55]]) as usize;
    let ph_number = u16::from_le_bytes([bytes[56], bytes[57]]) as usize;

    if ph_size < 56 {
        return None;
    }
    match ph_number
        .checked_mul(ph_size)
        .and_then(|n| n.checked_add(ph_offset))
    {
        Some(end) if end <= bytes.len() => {}
        _ => return None,
    }

    let process = Process::new(entry_address);

    for i in 0..ph_number {
        let start = ph_offset + i * ph_size;
        let ph = &bytes[start..start + ph_size];

        // Skip the header if type is not LOAD
        let program_type = u32::from_le_bytes(ph[0..4].try_into().unwrap());
        if program_type != 1 {
            continue;
        }

        let program_flags = u32::from_le_bytes(ph[4..8].try_into().unwrap());
        let program_offset = u64::from_le_bytes(ph[8..16].try_into().unwrap()) as usize;
        let program_virtual_address = u64::from_le_bytes(ph[16..24].try_into().unwrap());
        let program_file_size = u64::from_le_bytes(ph[32..40].try_into().unwrap()) as usize;
        let program_memory_size = u64::from_le_bytes(ph[40..48].try_into().unwrap()) as usize;

        if program_file_size > program_memory_size || program_virtual_address % 4096 != 0 {
            return None;
        }
        match program_offset.checked_add(program_file_size) {
            Some(end) if end <= bytes.len() => {}
            _ => return None,
        }

        let mut flags = PRESENT | USER;
        if program_flags & 1 == 0 {
            flags |= NX;
        }
        if program_flags & 2 != 0 {
            flags |= WRITABLE;
        }

        for e in 0..((program_memory_size + 4095) / 4096) {
            let page = match phys_alloc() {
                Some(p) => p,
                None => return None,
            };

            let start = e * 4096;
            unsafe {
                write_bytes((page + MEMORY.hhdm) as *mut u8, 0, 4096);

                if start < program_file_size {
                    let n = core::cmp::min(4096, program_file_size - start);
                    let src = &bytes[program_offset + start..program_offset + start + n];
                    core::ptr::copy_nonoverlapping(
                        src.as_ptr(),
                        (page + MEMORY.hhdm) as *mut u8,
                        n,
                    );
                }

                map(
                    process.pml4,
                    MEMORY.hhdm,
                    program_virtual_address + (start as u64),
                    page,
                    flags,
                );
            }
        }
    }

    let pid = process.pid;
    // Add the process only after loading succeeded
    PID_TABLE.lock().push(process);

    Some(pid as usize)
}
