use alloc::vec::Vec;
use core::fmt::Write;
use elf::{ElfBytes, endian::AnyEndian};
use uefi::{
    boot, cstr16,
    mem::memory_map::{MemoryMap, MemoryMapMut},
};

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

    // Adapting UEFI memory map
    let mut uefi_mmap = boot::memory_map(boot::MemoryType::LOADER_DATA)
        .expect("Unable to fetch the UEFI memory map");
    uefi_mmap.sort();
    let mut mmap_entries = Vec::with_capacity(uefi_mmap.len());
    mmap_entries.extend(uefi_mmap.entries().map(|entry| {
        common::mmap::MemoryEntry::new(
            entry.ty.0,
            entry.phys_start,
            entry.virt_start,
            entry.page_count,
        )
    }));

    let gfxop = state.gfxop.as_mut().unwrap();
    let boot_info = common::BootInfo {
        framebuffer: common::gfx::buffer::BufferRef::new(
            common::gfx::buffer::Resolution::from(gfxop.current_mode_info().resolution()),
            gfxop.current_mode_info().stride(),
            unsafe {
                core::slice::from_raw_parts_mut(
                    gfxop.frame_buffer().as_mut_ptr().cast(),
                    gfxop.frame_buffer().size(),
                )
            },
        ),
        memory_map: common::mmap::MemoryMap::new(mmap_entries.as_ptr(), mmap_entries.len()),
        prog_headers: &mut common::phdrs::Headers {
            ptr: prog_headers.as_mut_ptr(),
            len: prog_headers.len() as u64,
        } as *mut common::phdrs::Headers,
    };

    // Launching kernel
    unsafe {
        let kernel: extern "sysv64" fn(&common::BootInfo) -> ! = core::mem::transmute(kernel_entry);
        let _ = uefi::system::with_stdout(|stdout| {
            writeln!(stdout, "--- --- --- Launching GhostOS Kernel --- --- ---\n")
        });

        let mmap = boot::exit_boot_services(None);
        kernel(&boot_info);
    }
}
