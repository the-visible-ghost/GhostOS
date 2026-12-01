#![no_std]

pub extern crate alloc;

pub mod gfx;
pub mod mmap;
pub mod phdrs;

use crate::{gfx::buffer::BufferRef, mmap::MemoryMap, phdrs::Headers};

#[repr(C)]
#[derive(Debug)]
pub struct BootInfo<'a> {
    pub framebuffer: BufferRef<'a>,
    pub memory_map: MemoryMap,
    pub prog_headers: *mut Headers,
}
