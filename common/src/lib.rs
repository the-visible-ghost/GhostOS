#![no_std]

pub mod gfx;
pub mod mmap;
pub mod phdrs;

use crate::{gfx::buffer::BufferRef, phdrs::ProgramHeader};

#[repr(C, align(8))]
#[derive(Debug)]
pub struct BootInfo<'a> {
    pub framebuffer: BufferRef<'a>,
    pub page_count: u64,
    pub alloc_base: u64,
    pub memory_map: mmap::MemoryMap<'a>,
    pub prog_headers: &'a [ProgramHeader],
}
