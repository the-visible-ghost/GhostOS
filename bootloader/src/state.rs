use crate::boot::{chain, ghostos};
use crate::config::{Config, demo_config};
use crate::{boot::linux, gfx};

use alloc::format;
use core::fmt::Write;

use uefi::{
    boot::{self, OpenProtocolAttributes, OpenProtocolParams, ScopedProtocol},
    fs::FileSystem,
    proto::{
        console::{
            gop::GraphicsOutput,
            text::{Input, Key, Output, ScanCode},
        },
        device_path::DevicePath,
        loaded_image::LoadedImage,
        media::fs::SimpleFileSystem,
    },
};

#[derive(Debug, PartialEq, Eq)]
pub enum Page {
    BootMenu,
    Terminal,
    EditCmds,
}

#[derive(Debug)]
pub struct State {
    // Global State
    pub key: Option<Key>,
    pub page: Page,
    pub current: usize,

    // Things
    pub config: Config,
    pub filesys: FileSystem,
    pub gfx_engine: Option<gfx::Engine>,

    // Handles
    pub img_handle: uefi::Handle,
    pub dev_handle: uefi::Handle,

    // Protocols
    pub loaded_img: ScopedProtocol<LoadedImage>,
    pub dev_path: ScopedProtocol<DevicePath>,
    pub stdin: Option<ScopedProtocol<Input>>,
    pub stdout: Option<ScopedProtocol<Output>>,
    pub gfxop: Option<ScopedProtocol<GraphicsOutput>>,
}

impl State {
    pub fn init() -> State {
        let img_handle = boot::image_handle();

        // Exclusive - LoadedImage Protocol
        let loaded_img = boot::open_protocol_exclusive::<LoadedImage>(img_handle)
            .expect("Failed to open LoadedImage protocol");

        // Device Handle for current loaded image.
        let dev_handle = loaded_img
            .device()
            .expect("Unable to get device Handle for LoadedImage");

        // Shared - DevicePath Protocol
        let dev_path = unsafe {
            boot::open_protocol::<DevicePath>(
                OpenProtocolParams {
                    handle: dev_handle,
                    agent: img_handle,
                    controller: None,
                },
                OpenProtocolAttributes::GetProtocol,
            )
            .expect("Failed to open DevicePath Protocol")
        };

        // Shared - Console Input Protocol
        let stdin = boot::get_handle_for_protocol::<Input>()
            .and_then(|handle| unsafe {
                boot::open_protocol::<Input>(
                    OpenProtocolParams {
                        handle,
                        agent: img_handle,
                        controller: None,
                    },
                    OpenProtocolAttributes::GetProtocol,
                )
            })
            .ok();

        // Shared - Console Output Protocol
        let mut stdout = boot::get_handle_for_protocol::<Output>()
            .and_then(|handle| unsafe {
                boot::open_protocol::<Output>(
                    OpenProtocolParams {
                        handle,
                        agent: img_handle,
                        controller: None,
                    },
                    OpenProtocolAttributes::GetProtocol,
                )
            })
            .ok();

        // Shared - GraphicsOutput Protocol
        let mut gfxop = boot::get_handle_for_protocol::<GraphicsOutput>()
            .and_then(|handle| unsafe {
                boot::open_protocol::<GraphicsOutput>(
                    OpenProtocolParams {
                        handle,
                        agent: img_handle,
                        controller: None,
                    },
                    OpenProtocolAttributes::GetProtocol,
                )
            })
            .ok();

        // Shared - FileSystem
        let mut filesys = unsafe {
            boot::open_protocol::<SimpleFileSystem>(
                OpenProtocolParams {
                    handle: boot::locate_device_path::<SimpleFileSystem>(&mut &*dev_path)
                        .expect("SimpleFileSystem protocol is not supported by current device."),
                    agent: img_handle,
                    controller: None,
                },
                OpenProtocolAttributes::GetProtocol,
            )
            .map(FileSystem::new)
            .expect("Failed to initalize Filesystem")
        };

        // Load config.
        let config = Config::load(&mut filesys).unwrap_or(demo_config());

        // Clear Standard Output
        if let Some(stdout) = stdout.as_mut() {
            let _ = stdout.clear();
        }

        // Set Graphis Resolution
        let mut gfx_engine = None;
        if let Some(gfxop) = gfxop.as_mut()
            && let Some(res) = gfxop
                .modes()
                .max_by_key(|mode| {
                    let (width, height) = mode.info().resolution();
                    // if let Some(stdout) = stdout.as_mut() {
                    //     stdout
                    //         .write_str(format!("Res: {} x {}\n", width, height).as_str())
                    //         .ok();
                    // }
                    width * height
                })
                .map(|mode| {
                    let _err = gfxop.set_mode(&mode);
                    gfx_engine = Some(gfx::engine::Engine::load_theme(
                        &config.theme,
                        mode.info(),
                        &mut filesys,
                    ));
                    mode.info().resolution()
                })
        {
            #[allow(clippy::collapsible_if)]
            if let Some(stdout) = stdout.as_mut() {
                stdout
                    .write_str(format!("Max Res: {} x {}\n", res.0, res.1).as_str())
                    .ok();
            }
        }

        State {
            // State
            key: None,
            page: Page::BootMenu,
            current: 0,

            // Things
            config,
            filesys,
            gfx_engine,

            // Handles
            img_handle,
            dev_handle,

            // Protocols
            loaded_img,
            dev_path,
            stdin,
            stdout,
            gfxop,
        }
    }

    pub fn register_keypress(&mut self) {
        self.key = self
            .stdin
            .as_mut()
            .and_then(|stdin| stdin.read_key().ok().flatten());
    }

    fn handle_keypress(&mut self, key: Key) -> Result<(), ()> {
        match self.page {
            Page::BootMenu => match key {
                Key::Printable(key) => {
                    if key == crate::char16('q') {
                        return Err(()); // Quit on q pressed
                    } else if key == crate::char16('\r') || key == crate::char16(' ') {
                        // TODO: Run the selection.
                        if let Some(stdout) = self.stdout.as_mut() {
                            stdout.write_str("Select key pressed\n").ok();
                        }
                    } else if key == crate::char16('e') {
                        // self.page = Page::EditCmds;
                        linux::boot(
                            self,
                            uefi::cstr16!("\\vmlinuz-linux-lts"),
                            "root=UUID=191d3b8b-a379-490f-87bd-287b8585bedd rw resume=UUID=191d3b8b-a379-490f-87bd-287b8585bedd resume_offset=11245568 initrd=\\initramfs-linux-lts.img",
                        );
                    } else if key == crate::char16('t') {
                        ghostos::boot(self);
                    }
                }
                Key::Special(code) => match code {
                    ScanCode::DOWN | ScanCode::RIGHT => {
                        self.current = (self.current as isize + 1)
                            .rem_euclid(self.config.entries.len() as isize)
                            as usize;
                    }
                    ScanCode::UP | ScanCode::LEFT => {
                        self.current = (self.current as isize - 1)
                            .rem_euclid(self.config.entries.len() as isize)
                            as usize;
                    }
                    ScanCode::HOME => self.current = 0,
                    ScanCode::END => self.current = self.config.entries.len(),
                    ScanCode::ESCAPE => {}
                    _ => {}
                },
            },

            #[allow(unused_variables, clippy::single_match)]
            Page::Terminal => match key {
                Key::Printable(key) => {}
                Key::Special(code) => match code {
                    ScanCode::ESCAPE => self.page = Page::BootMenu,
                    _ => {}
                },
            },

            #[allow(unused_variables, clippy::single_match)]
            Page::EditCmds => match key {
                Key::Printable(key) => {}
                Key::Special(code) => match code {
                    ScanCode::ESCAPE => self.page = Page::BootMenu,
                    _ => {}
                },
            },
        }

        Ok(())
    }

    pub fn handle(&mut self) -> Result<(), ()> {
        if let Some(key) = self.key {
            self.handle_keypress(key)?;
            self.key = None;
        }

        Ok(())
    }

    pub fn refresh(&mut self) {
        todo!("Meow");
    }
}
