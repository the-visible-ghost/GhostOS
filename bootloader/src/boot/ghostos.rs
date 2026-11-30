use alloc::vec::Vec;
use elf::{ElfBytes, endian::AnyEndian, segment};
use uefi::{boot, cstr16};

use crate::state::State;

pub fn boot(state: &mut State) {
    let fs = &mut state.filesys;

    let buffer = fs
        .read(cstr16!("\\ghost-krnl"))
        .expect("Cant open \\ghost-krnl");

    let elf =
        ElfBytes::<AnyEndian>::minimal_parse(buffer.as_ref()).expect("Cannot parse ELF headers");

    let phdrs = elf.segments().expect("ELF contains no segments");

    let mut prog_headers: Vec<common::phdrs::ProgramHeader> =
        Vec::with_capacity(elf.ehdr.e_phnum as usize);
    let mut kernel_entry = elf.ehdr.e_entry;
    let mut set_kernel_offset = false;

    for header in phdrs {
        if header.p_type != elf::abi::PT_LOAD {
            continue;
        }

        let pages = boot::allocate_pages(
            boot::AllocateType::AnyPages,
            boot::MemoryType::LOADER_DATA,
            header.p_memsz.div_ceil(4096) as usize,
        )
        .expect("Cannot allocate pages");

        if !set_kernel_offset {
            set_kernel_offset = true;
            kernel_entry -= header.p_vaddr - pages.as_ptr() as u64;
        }

        let segment =
            &buffer[header.p_offset as usize..(header.p_offset + header.p_filesz) as usize];

        unsafe { core::ptr::copy_nonoverlapping(segment.as_ptr(), pages.as_ptr(), segment.len()) };

        prog_headers.push(common::phdrs::ProgramHeader {
            p_type: common::phdrs::HeaderType::LOAD,
            flags: header.p_flags,
            offset: header.p_offset,
            virt_addr: header.p_vaddr,
            phys_addr: pages.as_ptr() as u64,
            file_size: header.p_filesz,
            mem_size: header.p_memsz,
            align: header.p_align,
        });
    }
}
