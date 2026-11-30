use crate::state::State;
use alloc::format;
use alloc::vec::Vec;
use core::fmt::Write;

use uefi::{
    CStr16, boot,
    proto::{
        BootPolicy,
        device_path::build::{DevicePathBuilder, media::FilePath},
    },
};

pub fn boot(state: &mut State, path: &CStr16) {
    let mut v = Vec::new();
    let mut builder = DevicePathBuilder::with_vec(v.as_mut());

    for node in state.dev_path.node_iter() {
        builder = builder.push(&node).unwrap();
    }
    builder = builder.push(&FilePath { path_name: path }).unwrap();

    let full_path = builder
        .finalize()
        .expect("[Chainloader]: Failed to finalize device path");

    if let Some(stdout) = state.stdout.as_mut() {
        stdout
            .write_str((format!("[Chainloader]: Target Path = {}", full_path)).as_str())
            .ok();
    }

    // Load EFI image
    let image = boot::load_image(
        state.img_handle,
        boot::LoadImageSource::FromDevicePath {
            device_path: full_path,
            boot_policy: BootPolicy::BootSelection,
        },
    )
    .expect("[Chainloader]: Failed to load image.");

    // Transfer execution
    boot::start_image(image).expect("[Chainloader]: Failed to start image.");

    // Refreshing global State
    state.refresh();
}
