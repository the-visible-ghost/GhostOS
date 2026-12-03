mod gdt;
mod idt;

use common::BootInfo;

unsafe extern "sysv64" {
    unsafe fn load_gdt();
    unsafe fn load_temp_idt();
}

#[unsafe(no_mangle)]
pub extern "sysv64" fn bootstrap(boot_info: &mut BootInfo, gdt: *mut gdt::GdtEntry, gdt_len: u64) {
    // Setup GDT
    let gdt = unsafe { core::slice::from_raw_parts_mut(gdt, gdt_len as usize) };
    gdt::setup_gdt(gdt);

    // Load GDT & Temp IDT
    unsafe {
        load_gdt();
        load_temp_idt();
    }

    boot_info.framebuffer.test2();
}
