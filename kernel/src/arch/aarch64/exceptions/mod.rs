//! Exception handling for aarch64

use core::arch::{asm, global_asm};

global_asm!(include_str!("exception_vectors.s"));

/// Point VBAR_EL1 to the exception vectors
pub fn set_exception_vectors() {
    unsafe extern "C" { static exception_vectors: [u8;0]; }
    unsafe {
        let vector_addr = exception_vectors.as_ptr() as u64;

        if vector_addr & 0x7ff != 0 {
            panic!("EXCEPTION VECTORS MUST BE 2KB ALIGNED");
        }

        asm!(
            "msr vbar_el1, {}",
            "isb",
            in(reg) vector_addr,
            options(nostack, preserves_flags)
        );
    }
}

mod handlers;