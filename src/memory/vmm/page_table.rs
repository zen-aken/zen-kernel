use core::arch::asm;

pub const PRESENT: u64 = 1 << 0;
pub const WRITABLE: u64 = 1 << 1;
pub const NX: u64 = 1 << 63;
const MASK: u64 = 0x000F_FFFF_FFFF_F000;

#[repr(C, align(4096))]
pub struct PML4(pub [u64; 512]);

pub fn map(
    phys_alloc: fn() -> Option<u64>,
    pml4: *mut PML4,
    hhdm: u64,
    virt: u64,
    phys: u64,
    flags: u64,
) {
    let idx = [
        (virt >> 39) & 0x1ff,
        (virt >> 30) & 0x1ff,
        (virt >> 21) & 0x1ff,
        (virt >> 12) & 0x1ff,
    ];

    let mut table = pml4;
    unsafe {
        for i in 0..3 {
            let e = &mut (*table).0[idx[i] as usize];
            if *e & PRESENT == 0 {
                let frame = phys_alloc().unwrap();
                core::ptr::write_bytes((hhdm + frame) as *mut u8, 0, 4096);
                *e = frame | PRESENT | WRITABLE;
            }
            table = (hhdm + (*e & MASK)) as *mut PML4;
        }
        (*table).0[idx[3] as usize] = (phys & MASK) | flags | PRESENT;
        asm!("invlpg [{}]", in(reg) virt, options(nostack, preserves_flags));
    }
}

pub fn map_range(
    phys_alloc: fn() -> Option<u64>,
    pml4: *mut PML4,
    hhdm: u64,
    virt: u64,
    phys: u64,
    flags: u64,
    size: usize,
) {
    let pages = (size + 4095) / 4096;
    for i in 0..pages {
        let off = (i * 4096) as u64;
        map(phys_alloc, pml4, hhdm, virt + off, phys + off, flags);
    }
}
