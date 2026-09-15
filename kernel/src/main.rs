#![no_std]
#![no_main]

mod limine;

use core::panic::PanicInfo;

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: limine::BaseRevision = limine::BaseRevision::new(6);

#[used]
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER: limine::FramebufferRequest = limine::FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_start")]
static START_MARKER: limine::RequestsStartMarker = limine::RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static END_MARKER: limine::RequestsEndMarker = limine::RequestsEndMarker::new();

fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfi")
        }
    }
}

/// Scale an 8-bit channel into the framebuffer's layout for that channel
fn channel(value: u8, size: u8, shift: u8) -> u32 {
    let max = (1u32 << size) - 1;
    ((value as u32 * max / 255) << shift) as u32
}

fn draw(fb: &limine::FrameBuffer) {
    for y in 0..fb.height {
        for x in 0..fb.width {
            let r = 0; 
            let g = (y * 255 / fb.height) as u8;
            let b = (x * 255 / fb.width) as u8;
            let pixel = channel(r, fb.red_mask_size, fb.red_mask_shift)
                | channel(g, fb.green_mask_size, fb.green_mask_shift)
                | channel(b, fb.blue_mask_size, fb.blue_mask_shift);
            let offset = y * fb.pitch + x * 4;
            unsafe {
                (fb.address.add(offset as usize) as *mut u32).write_volatile(pixel);
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    if !BASE_REVISION.is_supported() {
        halt();
    }

    let Some(response) = FRAMEBUFFER.response() else {
        halt();
    };

    for fb in response.framebuffers() {
        if fb.memory_model == limine::MEMORY_MODEL_RGB && fb.bpp == 32 {
            draw(fb);
        }
    }

    halt();
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt()
}