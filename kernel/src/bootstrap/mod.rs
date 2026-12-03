mod gdt;
mod idt;

use common::BootInfo;

unsafe extern "sysv64" {
    unsafe fn load_gdt();
}

#[unsafe(no_mangle)]
pub extern "sysv64" fn bootstrap(gdt: *mut gdt::GdtEntry, gdt_len: u64) {
    // Setup GDT
    let gdt = unsafe { core::slice::from_raw_parts_mut(gdt, gdt_len as usize) };
    gdt::setup_gdt(gdt);
    unsafe {
        load_gdt();
    }
}
