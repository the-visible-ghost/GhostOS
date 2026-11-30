#![no_std]
#![no_main]

pub extern crate alloc;

use core::{fmt::Write, time::Duration};
use uefi::{
    Char16,
    prelude::*,
    proto::console::gop::{BltOp, BltPixel},
};

mod boot;
mod config;
mod gfx;
mod state;

use state::State;

/// WARNING: Do not use this function on dynamic values!
#[inline]
pub fn char16(c: char) -> Char16 {
    unsafe { Char16::from_u16_unchecked(c as u16) }
}

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    // Initialize the bootloader.
    let mut state = State::init(); // INFO: This is owned here to its eternal depths.

    // Hello World
    if let Some(stdout) = state.stdout.as_mut() {
        stdout.write_str("Hello from Ghost!\n").ok();
    }

    // Main Loop
    loop {
        // Register Keypress
        state.register_keypress();

        // Handle State Changes
        if state.handle().is_err() {
            break; // NOTE: The error is only returned by keypress 'q' for Quitting
        }

        // Update UI
        if let Some(gfxop) = state.gfxop.as_mut()
            && let Some(engine) = state.gfx_engine.as_mut()
        {
            engine.update();
            let _ = gfxop.blt(BltOp::BufferToVideo {
                buffer: unsafe {
                    core::slice::from_raw_parts(
                        engine.buffer.frame.as_ptr().cast::<BltPixel>(),
                        engine.buffer.frame.len(),
                    )
                },
                src: uefi::proto::console::gop::BltRegion::Full,
                dest: (0, 0),
                dims: engine.buffer.res.as_tup(),
            });
        }

        uefi::boot::stall(Duration::from_millis(16));
    }

    Status::SUCCESS
}
