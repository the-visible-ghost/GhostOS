#![no_std]

pub extern crate alloc;

use gfx::buffer::Buffer;

use crate::{gfx::buffer::BufferRef, mmap::MemoryMap, phdrs::Headers};

pub mod gfx;
pub mod mmap;
pub mod phdrs;

#[repr(C)]
#[derive(Debug)]
pub struct BootInfo<'a> {
    pub framebuffer: BufferRef<'a>,
    pub memory_map: MemoryMap,
    pub prog_headers: *mut Headers,
}
