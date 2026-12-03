#![no_std]

pub mod gfx;
pub mod mmap;
pub mod phdrs;

use uefi::mem::memory_map::MemoryMapOwned;

use crate::{gfx::buffer::BufferRef, phdrs::ProgramHeader};

#[repr(C, align(8))]
#[derive(Debug)]
pub struct BootInfo<'a> {
    pub framebuffer: BufferRef<'a>,
    pub memory_map: MemoryMapOwned,
    pub prog_headers: &'a [ProgramHeader],
}
