use core::arch::asm;

use crate::{memory::pmm::phys_alloc, phys_to_virt};

pub const PRESENT: u64 = 1 << 0;
pub const WRITABLE: u64 = 1 << 1;
pub const USER: u64 = 1 << 2;
pub const PWT: u64 = 1 << 3;
pub const PCD: u64 = 1 << 4;
pub const NX: u64 = 1 << 63;
const MASK: u64 = 0x000F_FFFF_FFFF_F000;

#[repr(C, align(4096))]
pub struct PML4(pub [u64; 512]);

/// Maps a virtual address to physical address in page table.
///
/// # Params
/// * `pml4`  - Physical address of pml4 table.
/// * `hhdm`  - Higher half offset.
/// * `virt`  - Virtual address to map (page-aligned).
/// * `phys`  - Physical address of the frame (page-aligned).
/// * `flags` - Leaf entry flag bits (`WRITABLE`, `NX`, ...). `PRESENT` is added automatically.
///
/// # Returns
/// Nothing.
pub fn map(pml4: u64, virt: u64, phys: u64, flags: u64) {
    let idx = [
        (virt >> 39) & 0x1ff,
        (virt >> 30) & 0x1ff,
        (virt >> 21) & 0x1ff,
        (virt >> 12) & 0x1ff,
    ];

    let mut table = phys_to_virt!(pml4) as *mut PML4;
    unsafe {
        for i in 0..3 {
            let e = &mut (*table).0[idx[i] as usize];
            if *e & PRESENT == 0 {
                let frame = phys_alloc().unwrap();
                core::ptr::write_bytes(phys_to_virt!(frame) as *mut u8, 0, 4096);
                *e = frame | PRESENT | WRITABLE | (flags & USER);
            }
            if flags & USER != 0 {
                *e |= USER
            };
            table = phys_to_virt!(*e & MASK) as *mut PML4
        }
        (*table).0[idx[3] as usize] = (phys & MASK) | flags | PRESENT;
        asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags));
    }
}

/// Maps a virtual address range to physical address range in page table.
///
/// # Params
/// * `pml4`  - Physical address of pml4 table.
/// * `hhdm`  - Higher half offset.
/// * `virt`  - Virtual address to map (page-aligned).
/// * `phys`  - Physical address of the frame (page-aligned).
/// * `flags` - Leaf entry flag bits (`WRITABLE`, `NX`, ...).
/// * `size`  - Range size in bytes, rounded up to a multiple of 4 KiB.
///
/// # Returns
/// Nothing.
pub fn map_range(pml4: u64, virt: u64, phys: u64, flags: u64, size: usize) {
    let pages = (size + 4095) / 4096;
    for i in 0..pages {
        let off = (i * 4096) as u64;
        map(pml4, virt + off, phys + off, flags);
    }
}
