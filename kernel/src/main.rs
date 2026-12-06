#![no_std]
#![no_main]
#![allow(dead_code, unreachable_code)]

extern crate common;

mod bootstrap;
mod memory;

use core::panic::PanicInfo;

unsafe extern "sysv64" {
    #[allow(improper_ctypes)]
    pub fn com_print(msg: *const u8);
}

#[unsafe(no_mangle)]
pub extern "sysv64" fn kernel_main(boot_info: &mut common::BootInfo) {
    boot_info.framebuffer.test2();

    // TODO: Before anything could be executed, take over paging
    // or else non-inline function calls will page fault immediately

    // The page tables will contain identity for the kernel
    // so that current execution wont give page fault.
    //
    // And the page tables will contain higher-half for the kernel
    // so that kernel could transition to the virtual space.
    //
    // also map framebuffer and boot_info (identity or custom)

    #[allow(clippy::empty_loop)]
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
