use crate::state::State;
use alloc::format;
use alloc::vec::Vec;
use core::fmt::Write;

use uefi::{
    CStr16,
    boot::{self, OpenProtocolParams},
    proto::{
        BootPolicy,
        device_path::build::{DevicePathBuilder, media::FilePath},
        loaded_image::LoadedImage,
    },
};

pub fn boot(state: &mut State, path: &CStr16, cmdline: &str) {
    let mut v = Vec::new();
    let mut builder = DevicePathBuilder::with_vec(v.as_mut());

    for node in state.dev_path.node_iter() {
        builder = builder.push(&node).unwrap();
    }
    builder = builder.push(&FilePath { path_name: path }).unwrap();

    let full_path = builder
        .finalize()
        .expect("[Linux]: Failed to finalize device path");

    if let Some(stdout) = state.stdout.as_mut() {
        stdout
            .write_str((format!("[Linux]: Kernel Path = {}", full_path)).as_str())
            .ok();
    }

    let mut cmdline: Vec<u16> = cmdline.encode_utf16().collect();
    cmdline.push(0);

    // Load EFI image
    let image = boot::load_image(
        state.img_handle,
        boot::LoadImageSource::FromDevicePath {
            device_path: full_path,
            boot_policy: BootPolicy::BootSelection,
        },
    )
    .expect("[Linux]: Failed to load kernel image.");

    // Pass cmdline
    unsafe {
        boot::open_protocol::<LoadedImage>(
            OpenProtocolParams {
                handle: image,
                agent: state.img_handle,
                controller: None,
            },
            boot::OpenProtocolAttributes::GetProtocol,
        )
        .expect("[Linux]: Failed to open LoadedImage protocol")
        .set_load_options(cmdline.as_ptr().cast(), (cmdline.len() * 2) as u32);
    }

    // Transfer execution
    boot::start_image(image).expect("[Linux]: Failed to start kernel image.");

    unreachable!("Linux Kernel wont return");
}
