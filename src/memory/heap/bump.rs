use core::{
    alloc::{GlobalAlloc, Layout},
    cell::UnsafeCell,
};

pub struct Allocator {
    pub next: UnsafeCell<usize>,
    pub end: usize,
}

unsafe impl Sync for Allocator {}

unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe {
            let next = self.next.get();
            let start = (*next + layout.align() - 1) & !(layout.align() - 1);
            let new = match start.checked_add(layout.size()) {
                Some(n) if n <= self.end => n,
                _ => return core::ptr::null_mut(),
            };
            *next = new;
            start as *mut u8
        }
    }

    unsafe fn dealloc(&self, _: *mut u8, _: Layout) {}
}
