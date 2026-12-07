use crate::limine::MemmapEntryType;
use crate::arch::aarch64::mm::hhdm_offset;
use crate::arch::aarch64::mm::{PAGE_SIZE, alloc::alloc_table};
use crate::{EXECUTABLE_ADDR_REQUEST, FRAMEBUFFER, MEMMAP_REQUEST, halt};
use crate::{graphics, limine};

use super::{
    alloc,
    PhysicalAddress,
    VirtualAddress
};

use core::ptr;

const PAGE_MASK: u64 = !0xfff;
const INDEX_MASK: u64 = 0x1ff;
const PA_MASK: u64 = 0x0000_ffff_ffff_f000;

pub const PTE_VALID:    u64 = 1 << 0;
pub const PTE_TABLE:    u64 = 1 << 1; 
pub const PTE_PAGE:     u64 = 1 << 1;
pub const PTE_AF:       u64 = 1 << 10;
pub const PTE_INNER_SH: u64 = 3 << 8;
pub const PTE_OUTER_SH: u64 = 2 << 8;
pub const PTE_AP_RW:    u64 = 0 << 6;
pub const PTE_AP_RO:    u64 = 2 << 6;
pub const PTE_PXN:      u64 = 1 << 53;
pub const PTE_UXN:      u64 = 1 << 54;

#[inline]
pub const fn pte_attr(idx: u64) -> u64 {
    idx << 2
}

/// Normal WB RAM (MAIR attr0 = 0xff). PXN, EL1 RW
pub const PTE_NORMAL: u64 = 
    PTE_VALID |
    PTE_TABLE |
    PTE_AF |
    PTE_INNER_SH |
    PTE_AP_RW |
    PTE_UXN |
    
    pte_attr(0);

/// Kernel text: Normal WB, EL1 RX (no PXN)
pub const PTE_KERNEL_RX: u64 = 
    PTE_VALID |
    PTE_TABLE |
    PTE_AF |
    PTE_INNER_SH |
    PTE_AP_RO |
    PTE_UXN |
    pte_attr(0);

/// Device nGnRnE (MAIR attr1 = 0x00)
pub const PTE_DEVICE: u64 = 
    PTE_VALID |
    PTE_TABLE |
    PTE_AF |
    PTE_OUTER_SH |
    PTE_AP_RW |
    PTE_UXN |
    PTE_PXN |
    pte_attr(1);

pub struct PageMap {
    root: *mut [u64; 512],
    root_pa: PhysicalAddress,
}

impl PageMap {
    pub fn new() -> Self {
        let root = alloc::alloc_table();
        Self {
            root_pa: VirtualAddress::new(root as u64).to_phys(),
            root,
        }
    }

    pub fn root_pa(&self) -> PhysicalAddress {
        self.root_pa
    }

    pub fn map_page(&self, va: VirtualAddress, pa: PhysicalAddress, flags: u64) {
        assert!(va.as_u64() & 0xfff == 0 && pa.as_u64() & 0xfff == 0);

        unsafe {
            let l0 = &mut *self.root;
            let l1 = next_table(&mut l0[index(va, 39)]);
            let l2 = next_table(&mut l1[index(va, 30)]);
            let l3 = next_table(&mut l2[index(va, 21)]);
            l3[index(va, 12)] = (pa.as_u64() & PA_MASK) | flags;
        }
    }

    pub fn map_range(&self, mut va: VirtualAddress, mut pa: PhysicalAddress, len: u64, flags: u64) {
        let mut va = va.as_u64();
        let mut pa = pa.as_u64();
        let end = va + len;
        va &= PAGE_MASK;
        pa &= PAGE_MASK;
        while va < end {
            self.map_page(VirtualAddress::new(va), PhysicalAddress::new(pa), flags);
            va += PAGE_SIZE;
            pa += PAGE_SIZE;
        }
    }
}

#[inline]
fn index(va: VirtualAddress, shift: u32) -> usize {
    ((va.as_u64() >> shift) & INDEX_MASK) as usize
}

unsafe fn next_table(entry: &mut u64) -> &'static mut [u64; 512] {
    if *entry & PTE_VALID == 0 {
        let table = alloc_table();
        *entry = VirtualAddress::new(table as u64).to_phys().as_u64() | PTE_VALID | PTE_TABLE;
        return &mut *table;
    }

    let next_pa = *entry & PA_MASK;
    let next_pa = PhysicalAddress::new(next_pa);
    let v = VirtualAddress::from(next_pa).as_mut_ptr() as *mut [u64; 512];
    &mut *v
}

unsafe extern "C" {
    static kernel_start: u8;
    static kernel_end: u8;
    static heap_start: u8;
    static heap_end: u8;
}

pub fn paging_bringup() {
    alloc::init();

    let map = PageMap::new();

    // kernel image
    let Some(exec_addr_re) = EXECUTABLE_ADDR_REQUEST.response() else { halt(); };
    let kernel_phys = exec_addr_re.phys();
    let kernel_virt = exec_addr_re.virt();
    let start_va = ptr::addr_of!(kernel_start) as u64;
    let end_va = ptr::addr_of!(kernel_end) as u64;
    let kernel_len = end_va - start_va;
    map.map_range(kernel_virt, kernel_phys, kernel_len, PTE_NORMAL);

    // Back the kernel heap with mapped frames
    let heap_start_va = ptr::addr_of!(heap_start) as u64;
    let heap_end_va = ptr::addr_of!(heap_end) as u64;
    let mut va = heap_start_va;
    while va < heap_end_va {
        let pa = alloc::alloc_frame();
        map.map_page(VirtualAddress::new(va), pa, PTE_NORMAL);
        va += PAGE_SIZE;
    }

    // HHDM: every usable / reclaimable / kernel / framebuffer PA
    let Some(memmap) = MEMMAP_REQUEST.response() else { halt(); };
    for entry in memmap.entries() {
        match entry.entry_type() {
            MemmapEntryType::Usable 
            | MemmapEntryType::BootloaderReclaimable
            | MemmapEntryType::ExecutableAndModules
            | MemmapEntryType::Framebuffer => {
                let base = PhysicalAddress::new(entry.base());
                map.map_range(
                    VirtualAddress::from(base), 
                    base, 
                    entry.length(), 
                    PTE_NORMAL
                );
            },
            MemmapEntryType::Unknown => {
                panic!("UNKNOWN ENTRY TYPE FOR MEMMAP ENTRY");
            },
            _ => {},
        }
    }

    // UART on QEMU virt
    // TODO: Parse from dtb
    let uart_base = PhysicalAddress::new(0x0900_0000);
    map.map_range(VirtualAddress::from(uart_base), uart_base, PAGE_SIZE, PTE_DEVICE);

    // check if framebuffer is mapped
    let Some(fb_response) = FRAMEBUFFER.response() else { halt(); };
    for fb in fb_response.framebuffers() {
        if fb.memory_model == limine::MEMORY_MODEL_RGB && fb.bpp == 32 {
            graphics::set_pixel(fb, fb.height as u32 / 2, fb.width as u32 / 2, 0xff, 0x00, 0x00);
        }
    }

    switch_ttbr1(map.root_pa());
}

pub fn switch_ttbr1(root_pa: PhysicalAddress) {
    let root_pa = root_pa.as_u64();
    unsafe {
        core::arch::asm!(
            "dsb ish",
            "msr ttbr1_el1, {pa}",
            "isb",
            "tlbi vmalle1is",
            "dsb ish",
            "isb",
            pa = in(reg) root_pa,
            options(nostack),
        );
    }
}