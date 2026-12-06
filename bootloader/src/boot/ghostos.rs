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

    let load_segments: Vec<_> = phdrs
        .into_iter()
        .filter(|header| header.p_type == elf::abi::PT_LOAD)
        .collect();

    let min_vaddr = load_segments
        .iter()
        .map(|header| header.p_vaddr)
        .min()
        .unwrap();

    let max_vaddr = load_segments
        .iter()
        .map(|header| header.p_vaddr + header.p_memsz)
        .max()
        .unwrap();

    let image_size = max_vaddr - min_vaddr;
    let page_count = image_size.div_ceil(4096);

    let pages = boot::allocate_pages(
        boot::AllocateType::AnyPages,
        boot::MemoryType::LOADER_DATA,
        page_count as usize,
    )
    .expect("Cannot allocate kernel pages");

    let base = pages.as_ptr() as u64;

    let prog_headers: Vec<common::phdrs::ProgramHeader> = Vec::with_capacity(load_segments.len());

    for header in load_segments {
        let segment_offset = header.p_vaddr - min_vaddr;
        let dst = unsafe { pages.as_ptr().add(segment_offset as usize) };
        let segment_start = header.p_offset as usize;
        let segment_end = (header.p_offset + header.p_filesz) as usize;

        let segment = &buffer[segment_start..segment_end];

        unsafe { core::ptr::copy_nonoverlapping(segment.as_ptr(), dst, segment.len()) };
    }

    let kernel_entry = base + (elf.ehdr.e_entry - min_vaddr);

    let gfxop = state.gfxop.as_mut().unwrap();
    let framebuffer = common::gfx::buffer::BufferRef::new(
        common::gfx::buffer::Resolution::from(gfxop.current_mode_info().resolution()),
        gfxop.current_mode_info().stride(),
        unsafe {
            core::slice::from_raw_parts_mut(
                gfxop.frame_buffer().as_mut_ptr().cast(),
                gfxop.frame_buffer().size(),
            )
        },
    );

    // let mut uefi_mmap =
    //     boot::memory_map(boot::MemoryType::LOADER_DATA).expect("Cant get UEFI memory map");
    // uefi_mmap.sort();
    // for entry in uefi_mmap.entries() {
    //     log::info!("{:?}", entry);
    // }

    // Launching kernel
    unsafe {
        let kernel: extern "sysv64" fn(&common::BootInfo) -> ! = core::mem::transmute(kernel_entry);
        let _ = uefi::system::with_stdout(|stdout| {
            writeln!(stdout, "--- --- --- Launching GhostOS Kernel --- --- ---\n")
        });

        let mmap = boot::exit_boot_services(None);

        kernel(&common::BootInfo {
            framebuffer,
            page_count,
            alloc_base: pages.as_ptr() as u64,
            memory_map: common::mmap::MemoryMap {
                buf: mmap.buffer(),
                meta: common::mmap::MemoryMapMeta {
                    map_size: mmap.meta().map_size,
                    desc_size: mmap.meta().desc_size,
                    map_key: core::mem::transmute(mmap.meta().map_key),
                    desc_version: mmap.meta().desc_version,
                },
                len: mmap.len(),
            },
            prog_headers: prog_headers.as_slice(),
        });
    }
}
