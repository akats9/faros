//! Bindings for Limine boot protocol

#![allow(dead_code)]

use core::cell::UnsafeCell;

/// Prefix shared by every request ID
const COMMON_MAGIC: [u64; 2] = [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b];

const FRAMEBUFFER_MAGIC: [u64; 2] = [0x9d5827dcd881dd75, 0xa3148604f6fab11b];
const HHDM_MAGIC: [u64; 2] = [0x48dcf1cb8ad2b852, 0x63984e959a98244b];

/// Declares which revision of the protocol's baseline behavior we expect.
/// Limine zeroes the third word if it honored our request.
#[repr(C, align(8))]
pub struct BaseRevision(UnsafeCell<[u64; 3]>);
unsafe impl Sync for BaseRevision {}
impl BaseRevision {
    pub const fn new(revision: u64) -> Self {
        Self(UnsafeCell::new([
            0xf9562b2d5c95a6c8,
            0x6a7b384944536bdc,
            revision,
        ]))
    }

    pub fn is_supported(&self) -> bool {
        unsafe { (self.0.get() as *const u64).add(2).read_volatile() == 0 }
    }
}

/// From base revision 2 onward Limine only looks for requests between these two markers
/// which makes the scan cheap and deterministic
#[repr(C, align(8))]
pub struct RequestsStartMarker([u64; 4]);
unsafe impl Sync for RequestsStartMarker {}
impl RequestsStartMarker {
    pub const fn new() -> Self {
        Self([
            0xf6b8f4b39de7d1ae,
            0xfab91a6940fcb9cf,
            0x785c6ed015d3e316,
            0x181e920a7852b9d9,
        ])
    }
}

#[repr(C, align(8))]
pub struct RequestsEndMarker([u64; 2]);
unsafe impl Sync for RequestsEndMarker {}
impl RequestsEndMarker {
    pub const fn new() -> Self {
        Self([0xadc0e0531bb10d03, 0x9572709f31764c62])
    }
}

pub const MEMORY_MODEL_RGB: u8 = 1;

#[repr(C)]
pub struct FrameBuffer {
    pub address: *mut u8, 
    pub width: u64, 
    pub height: u64,
    pub pitch: u64, 
    pub bpp: u16,
    pub memory_model: u8, 
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    _unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *const u8,
}

#[repr(C)]
pub struct FramebufferResponse {
    pub revision: u64,
    count: u64,
    framebuffers: *const *const FrameBuffer,
}

impl FramebufferResponse {
    pub fn framebuffers(&self) -> &'static [&'static FrameBuffer] {
        unsafe {
            core::slice::from_raw_parts(
                self.framebuffers as *const &'static FrameBuffer,
                self.count as usize,
            )
        }
    }
}

#[repr(C)]
pub struct FramebufferRequest {
    id: [u64; 4],
    revision: u64,
    response: UnsafeCell<*const FramebufferResponse>,
}

unsafe impl Sync for FramebufferRequest {}

impl FramebufferRequest { 
    pub const fn new() -> Self {
         Self {
            id: [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                FRAMEBUFFER_MAGIC[0],
                FRAMEBUFFER_MAGIC[1],
            ],
            revision: 0,
            response: UnsafeCell::new(core::ptr::null()),
        }
    }

    pub fn response(&self) -> Option<&'static FramebufferResponse> {
        unsafe { self.response.get().read_volatile().as_ref() }
    }
}

#[repr(C)]
pub struct HHDMResponse {
    pub revision: u64,
    offset: u64,
}

#[repr(C)]
pub struct HHDMRequest {
    id: [u64; 4],
    revision: u64,
    response: UnsafeCell<*const HHDMResponse>,
}

unsafe impl Sync for HHDMRequest {}

impl HHDMRequest {
    pub const fn new() -> Self {
        Self {
            id: [
                COMMON_MAGIC[0],
                COMMON_MAGIC[1],
                HHDM_MAGIC[0],
                HHDM_MAGIC[1],
            ],
            revision: 0,
            response: UnsafeCell::new(core::ptr::null()),
        }
    }

    pub fn response(&self) -> Option<&'static HHDMResponse> {
        unsafe { self.response.get().read_volatile().as_ref() }
    }
}