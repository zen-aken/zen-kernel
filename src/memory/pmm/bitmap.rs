use crate::{
    boot::{MemoryKind, get_hhdm, get_memory_map},
    dprintln,
};

const FRAME_SIZE: usize = 4096; // 4Kib

static MEMORY_BITMAP: spin::Once<u64> = spin::Once::new();
static FRAME_COUNT: spin::Once<usize> = spin::Once::new();

/// Checks whether a physical frame is marked as allocated.
///
/// # Params
/// * `addr` - Physical address of the frame (frame-aligned).
///
/// # Returns
/// `true` if the frame is allocated, `false` if free.
fn is_allocated(addr: u64) -> bool {
    let bitmap = *MEMORY_BITMAP
        .get()
        .expect("[PANIC] Couldn't find MEMORY_BITMAP in memory::pmm::bitmap::is_allocated()")
        as *const u64;
    let frame = addr as usize / FRAME_SIZE;
    unsafe {
        let bit_group = *bitmap.add(frame / 64);
        (bit_group >> (frame % 64)) & 1 == 1
    }
}

/// Marks a physical frame as allocated in the bitmap.
///
/// # Params
/// * `addr` - Physical address of the frame (frame-aligned).
///
/// # Returns
/// Nothing.
fn set_allocated(addr: u64) {
    let bitmap = *MEMORY_BITMAP
        .get()
        .expect("[PANIC] Couldn't find MEMORY_BITMAP in memory::pmm::bitmap::set_allocated()")
        as *mut u64;
    let frame = addr as usize / FRAME_SIZE;
    unsafe {
        let bitmap = bitmap.add(frame / 64);
        *bitmap |= 1u64 << (frame % 64);
    }
}

/// Allocates one free physical frame (first-fit scan).
///
/// # Params
/// None.
///
/// # Returns
/// Physical address of the allocated frame, or None if out of memory.
pub fn alloc_frame() -> Option<u64> {
    let frame_count = *FRAME_COUNT
        .get()
        .expect("[PANIC] Can't find frame count in memory::pmm::bitmap::alloc_frame()");

    for i in 0..frame_count {
        let addr = (i * FRAME_SIZE) as u64;
        if !is_allocated(addr) {
            set_allocated(addr);
            return Some(addr);
        }
    }
    None
}

/// Frees a previously allocated physical frame.
///
/// # Params
/// * `addr` - Physical address returned by alloc_frame().
///
/// # Returns
/// Nothing.
pub fn dealloc_frame(addr: u64) {
    let bitmap = *MEMORY_BITMAP
        .get()
        .expect("[PANIC] Can't find frame count in memory::pmm::bitmap::dealloc_frame()")
        as *mut u64;
    let frame = addr as usize / FRAME_SIZE;

    unsafe {
        let bitmap_ = bitmap.add(frame / 64);
        *bitmap_ &= !(1u64 << (frame % 64));
    }
}

pub fn init() {
    let memory_map = get_memory_map();
    let hhdm = get_hhdm();

    // Print usable memory spaces & Get highest usable memory address
    let mut highest_end: u64 = 0;
    for i in 0..memory_map.length {
        let entry = memory_map.regions[i as usize];
        if entry.kind != MemoryKind::Usable {
            continue;
        }
        highest_end = highest_end.max(entry.base + entry.length);
        dprintln!(
            "[PMM] Entry: {:?} {:#x}..{:#x}",
            entry.kind,
            entry.base,
            entry.length
        );
    }

    // Find out frame count and bitmap length
    let frame_count = (highest_end / FRAME_SIZE as u64) as usize;
    let bitmap_len = (frame_count + 63) / 64;
    dprintln!("[PMM] Frame count: {}", frame_count);
    dprintln!("[PMM] Bitmap length: {}", bitmap_len);

    FRAME_COUNT.call_once(|| frame_count);

    // Set bitmap pointer address and fill whole bitmap as allocated
    let mut bitmap_phys = 0u64;
    for entry in memory_map.regions {
        if entry.kind != MemoryKind::Usable
            || entry.base == 0
            || (entry.length as usize) < bitmap_len * 8
        {
            continue;
        }

        MEMORY_BITMAP.call_once(|| entry.base + hhdm);

        unsafe {
            core::ptr::write_bytes((entry.base + hhdm) as *mut u64, 0xFF, bitmap_len * 8);
        }
        bitmap_phys = entry.base;
        break;
    }

    dprintln!(
        "[PMM] Bitmap address: {:#x}",
        *MEMORY_BITMAP.get().expect("") as u64
    );

    // Deallocate usable memory spaces
    dprintln!("[PMM] Deallocating usable memory space");
    for i in 0..memory_map.length {
        let entry = memory_map.regions[i as usize];
        if entry.kind != MemoryKind::Usable {
            continue;
        }
        let start = (entry.base + 4096 - 1) / FRAME_SIZE as u64;
        let end = (entry.base + entry.length) / FRAME_SIZE as u64;
        for i in start..end {
            dealloc_frame(i * FRAME_SIZE as u64);
        }
    }

    // Set bitmap address and null-pointer as allocated
    dprintln!("[PMM] Setting bitmap address as allocated");
    let bitmap_start = bitmap_phys / FRAME_SIZE as u64;
    let bitmap_end =
        (bitmap_phys + (bitmap_len * 8) as u64 + FRAME_SIZE as u64 - 1) / FRAME_SIZE as u64;
    for f in bitmap_start..bitmap_end {
        set_allocated(f * FRAME_SIZE as u64);
    }
    set_allocated(0);
}
