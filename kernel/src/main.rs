#![no_std]
#![no_main]

extern crate common;

mod bootstrap;
mod memory;
pub mod serial;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "sysv64" fn kernel_main(boot_info: &mut common::BootInfo) {
    kprintln!("Hello World! This is Ghost Kernel <3");
    kprintln!("boot_info = {:#?}", boot_info);

    boot_info.framebuffer.test2();

    kprintln!();
    unsafe { core::arch::asm!("hlt", options(nomem, nostack)) };
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    kprintln!();
    kprintln!("================ KERNEL PANIC ================");

    if let Some(location) = info.location() {
        kprintln!(
            "Location: {}:{}:{}",
            location.file(),
            location.line(),
            location.column()
        );
    }

    kprintln!("Message: {}", info.message());

    kprintln!("==============================================");
    kprintln!();

    loop {
        unsafe { core::arch::asm!("cli; hlt", options(nomem, nostack)) };
    }
}
