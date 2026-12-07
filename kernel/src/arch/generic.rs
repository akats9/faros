#[cfg(feature = "aarch64")]
use crate::arch::aarch64;

/// Abstractions for generic code such as exception init

pub fn exception_init() {
    #[cfg(feature = "aarch64")]
    aarch64::exceptions::set_exception_vectors();
}