#[cfg(feature = "aarch64")]
pub fn paging_bringup() {
    crate::arch::aarch64::mm::paging::paging_bringup();
}

#[cfg(feature = "aarch64")]
pub type PhysicalAddress = crate::arch::aarch64::mm::PhysicalAddress;

#[cfg(feature = "aarch64")]
pub type VirtualAddress = crate::arch::aarch64::mm::VirtualAddress;