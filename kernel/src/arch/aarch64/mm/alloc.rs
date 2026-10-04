#![allow(dead_code)]

use core::{
    ptr, 
    sync::atomic::{AtomicU64, Ordering},
};

use crate::{
    HHDM_REQUEST,
    MEMMAP_REQUEST,
    halt,
    limine::MemmapEntryType,
};

use super::{
    HHDM,
    PhysicalAddress,
    VirtualAddress,
    PAGE_SIZE
};

static NEXT_PA: AtomicU64 = AtomicU64::new(0);
static REGION_END: AtomicU64 = AtomicU64::new(0);
static ENTRY_INDEX: AtomicU64 = AtomicU64::new(0);

/// Call once before any allocation. Safe to call only while Limine's
/// HHDM mapping of usable RAM is still live.
pub fn init() {
    let Some(hhdm) = HHDM_REQUEST.response() else { halt(); };
    let hhdm = hhdm.offset();
    HHDM.store(hhdm, Ordering::Relaxed);

    // Prime the first usable region
    next_region();
}

fn align_up(x: u64, align: u64) -> u64 {
    (x + align - 1) & !(align - 1)
}

fn next_region() -> bool {
    let Some(memmap) = MEMMAP_REQUEST.response() else { halt(); };
    let entries = memmap.entries();

    let mut i = ENTRY_INDEX.load(Ordering::Relaxed) as usize;
    while i < entries.len() {
        let e = entries[i];
        i += 1;
        ENTRY_INDEX.store(i as u64, Ordering::Relaxed);

        if e.entry_type() != MemmapEntryType::Usable {
            continue;
        }

        let start = align_up(e.base(), PAGE_SIZE);
        let end = e.base() + e.length();
        if start + PAGE_SIZE > end {
            continue;
        }

        NEXT_PA.store(start, Ordering::Relaxed);
        REGION_END.store(end, Ordering::Relaxed);
        return true;
    }

    false
}

/// Allocate one 4KiB physical frame. Returns the physical address.
/// The frame is zeroed through hhdm
pub fn alloc_frame() -> PhysicalAddress {
    loop {
        let pa = NEXT_PA.load(Ordering::Relaxed);
        let end = REGION_END.load(Ordering::Relaxed);

        if pa != 0 && pa + PAGE_SIZE <= end {
            NEXT_PA.store(pa + PAGE_SIZE, Ordering::Relaxed);

            let pa = PhysicalAddress::new(pa);
            let va = VirtualAddress::from(pa);
            unsafe {
                let va: *mut u8 = va.as_mut_ptr();
                ptr::write_bytes(va, 0, PAGE_SIZE as usize);
            }
            return pa;
        }

        if !next_region() {
            panic!("OUT OF USABLE FRAMES");
        }
    }
}

/// Allocate a zeroed page-table page. Returns an HHDM virtual pointer.
pub fn alloc_table() -> *mut [u64; 512] {
    let pa = alloc_frame();
    VirtualAddress::from(pa).as_mut_ptr() as *mut [u64; 512]
}