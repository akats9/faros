//! Memory Management.
//! Includes abstractions over arch-specific code and generic code.

use linked_list_allocator::LockedHeap;

unsafe extern "C" {
    static heap_start: u8;
    static heap_end: u8;
}

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();
pub fn init_heap() {
    unsafe {
        let start = core::ptr::addr_of!(heap_start) as *mut u8;
        let end = core::ptr::addr_of!(heap_end) as *const u8;
        let size = end as usize - start as usize;
        ALLOCATOR.lock().init(start, size);
    }
}

#[cfg(feature = "aarch64")]
pub fn paging_bringup() {
    crate::arch::aarch64::mm::paging::paging_bringup();
}

#[cfg(feature = "aarch64")]
pub type PhysicalAddress = crate::arch::aarch64::mm::PhysicalAddress;

#[cfg(feature = "aarch64")]
pub type VirtualAddress = crate::arch::aarch64::mm::VirtualAddress;

