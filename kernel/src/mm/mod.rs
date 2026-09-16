//! Memory Management services

use crate::boot_info;

/// Get the hhdm offset from BOOT_INFO
fn hhdm_offset() -> u64 {
    boot_info().hhdm_offset
} 

/// Physical address wrapper type
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct PhysicalAddress(u64);

impl PhysicalAddress {
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub fn to_hhdm(self) -> VirtualAddress {
        VirtualAddress(self.0 + hhdm_offset())
    }
}

/// Virtual address wrapper type
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VirtualAddress(u64);

impl VirtualAddress {
    /// Already-virtual address. No offset added.
    pub const fn new(addr: u64) -> Self {
        Self(addr)
    }

    pub const fn as_u64(self) -> u64 {
        self.0
    }

    pub fn as_ptr<T>(self) -> *const T {
        self.0 as *const T
    }

    pub fn as_mut_ptr<T>(self) -> *const T {
        self.0 as *mut T
    }

    /// Only valid for addresses that came from hhdm.
    pub fn to_phys(self) -> PhysicalAddress {
        PhysicalAddress(self.0 - hhdm_offset())
    }
}

impl From<PhysicalAddress> for VirtualAddress {
    fn from(p: PhysicalAddress) -> Self {
        p.to_hhdm()
    }
}