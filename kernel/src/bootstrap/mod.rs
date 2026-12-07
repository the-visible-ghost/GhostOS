mod gdt;
mod idt;
mod pt_map;

use common::BootInfo;

use crate::memory::{self, paging::PageTable, pmm::PhysicalAddress};

unsafe extern "sysv64" {
    unsafe fn halt();
    unsafe fn load_gdt();
    unsafe fn load_temp_idt();
    unsafe fn load_page_tables(pml4: PhysicalAddress);
}

#[unsafe(no_mangle)]
pub extern "sysv64" fn bootstrap(boot_info: &mut BootInfo, gdt: *mut gdt::GdtEntry, gdt_len: u64) {
    let mut mmu = memory::MMU::from_mmap(&boot_info.memory_map);
    let pml4 = unsafe { (mmu.alloc() as *mut PageTable).as_mut_unchecked() };
    pml4.clear_all();

    // Map higher half kernel
    pt_map::linear(
        pml4,
        &mut mmu,
        0xFFFFFFFF80000000 as *mut u8,
        memory::pmm::PhysicalAddress(boot_info.alloc_base),
        boot_info.page_count as usize,
        0b11,
    );

    // Map identity kernel
    pt_map::linear(
        pml4,
        &mut mmu,
        boot_info.alloc_base as *mut u8,
        memory::pmm::PhysicalAddress(boot_info.alloc_base),
        boot_info.page_count as usize,
        0b11,
    );

    // Identity Map boot_info
    pt_map::linear(
        pml4,
        &mut mmu,
        (((boot_info as *mut BootInfo as u64) >> 12) << 12) as *mut u8,
        PhysicalAddress(((boot_info as *mut BootInfo as u64) >> 12) << 12),
        1,
        0b10,
    );

    // identity Map GOP Framebuffer
    pt_map::linear(
        pml4,
        &mut mmu,
        boot_info.framebuffer.frame.as_ptr() as *mut u8,
        memory::pmm::PhysicalAddress(boot_info.framebuffer.frame.as_ptr() as u64),
        boot_info.framebuffer.frame.len() >> 12,
        0b10,
    );

    // identity Map UEFI Memory Map
    pt_map::linear(
        pml4,
        &mut mmu,
        boot_info.memory_map.buf.as_ptr(),
        memory::pmm::PhysicalAddress(boot_info.memory_map.buf.as_ptr() as u64),
        boot_info.framebuffer.frame.len() >> 12,
        0b10,
    );

    // Setup GDT
    let gdt = unsafe { core::slice::from_raw_parts_mut(gdt, gdt_len as usize) };
    gdt::setup_gdt(gdt);

    // Takeover Environment
    unsafe {
        load_gdt();
        load_temp_idt();
        load_page_tables(PhysicalAddress(pml4 as *mut PageTable as u64));
    }

    boot_info.framebuffer.test1();
}
