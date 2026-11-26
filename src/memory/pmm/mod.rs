use crate::println;
use bitmap::alloc_frame;

mod bitmap;

pub fn phys_alloc() -> Option<u64> {
    let addr = alloc_frame();
    addr
}

pub fn init() {
    println!("[PMM] Initializing...");
    bitmap::init();
    println!("[PMM] OK");
}
