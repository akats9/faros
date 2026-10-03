//! Basic functions for writing to the framebuffer

use crate::limine;

/// Scale an 8-bit channel into the framebuffer's layout for that channel
fn channel(value: u8, size: u8, shift: u8) -> u32 {
    let max = (1u32 << size) - 1;
    ((value as u32 * max / 255) << shift) as u32
}

pub fn draw(fb: &limine::FrameBuffer, r: u8) {
    for y in 0..fb.height {
        for x in 0..fb.width {
            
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

pub fn set_pixel(fb: &limine::FrameBuffer, x: u32, y: u32, r: u8, g: u8, b: u8) {
    let pixel = channel(r, fb.red_mask_size, fb.red_mask_shift)
        | channel(g, fb.green_mask_size, fb.green_mask_shift)
        | channel(b, fb.blue_mask_size, fb.blue_mask_shift);
    let offset = y * fb.pitch as u32 + x * 4;
    unsafe {
        (fb.address.add(offset as usize) as *mut u32).write_volatile(pixel);
    }
}