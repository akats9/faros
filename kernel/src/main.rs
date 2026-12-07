#![no_std]
#![no_main]

#![feature(default_field_values)]
#![feature(alloc_error_handler)]

extern crate alloc;

mod limine;

use core::panic::PanicInfo;
use spin::Once;

use crate::arch::generic::exception_init;
use crate::io::serial::*;

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: limine::BaseRevision = limine::BaseRevision::new(6);

#[used]
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER: limine::FramebufferRequest = limine::FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
pub static HHDM_REQUEST: limine::HHDMRequest = limine::HHDMRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static MEMMAP_REQUEST: limine::MemMapRequest = limine::MemMapRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static EXECUTABLE_ADDR_REQUEST: limine::ExecutableAddressRequest = limine::ExecutableAddressRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_start")]
static START_MARKER: limine::RequestsStartMarker = limine::RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static END_MARKER: limine::RequestsEndMarker = limine::RequestsEndMarker::new();

static BOOT_INFO: Once<BootInfo> = Once::new();

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    if !BASE_REVISION.is_supported() {
        halt();
    }
    
    let Some(fb_response) = FRAMEBUFFER.response() else {
        halt();
    };
    
    for fb in fb_response.framebuffers() {
        if fb.memory_model == limine::MEMORY_MODEL_RGB && fb.bpp == 32 {
            graphics::draw(fb, 0x0);
        }
    }
    
    generic_mm::paging_bringup();
    exception_init();
    mm::init_heap();
    
    for fb in fb_response.framebuffers() {
        if fb.memory_model == limine::MEMORY_MODEL_RGB && fb.bpp == 32 {
            graphics::draw(fb, 0xff);
        }
    }

    unsafe { uart_enable_rxim(); }
    serial_println!("\n");
    serial_println!("Hello world");
    serial_println_prefixed!("faros" ; color: "gb");

    halt();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt()
}

#[alloc_error_handler]
fn alloc_error(_layout: core::alloc::Layout) -> ! {
    halt()
}

pub fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfi")
        }
    }
}

pub struct BootInfo {
    pub hhdm_offset: u64 = 0,
}

pub fn init_boot_info(info: BootInfo) {
    BOOT_INFO.call_once(|| info);
}

pub fn boot_info() -> &'static BootInfo {
    BOOT_INFO.get().expect("BOOT INFO NOT INITIALIZED.")
}

mod arch;
mod graphics;
mod io;
mod mm;
mod generic_mm;
