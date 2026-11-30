pub mod font;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use hashbrown::HashMap;
use uefi::{fs::FileSystem, proto::console::gop::ModeInfo};

use common::gfx::{
    buffer::{Buffer, BufferOwned, Resolution},
    color::Color,
};

#[derive(Debug)]
pub struct Assets {
    pub fonts: HashMap<String, font::Family>,
}

#[derive(Debug)]
pub struct Engine {
    pub buffer: Buffer<Vec<Color>>,
    pub assets: Assets,
    pub frame: u64,
}

impl Engine {
    pub fn load_theme(theme: &String, mode_info: &ModeInfo, fs: &mut FileSystem) -> Self {
        let resolution = Resolution::from(mode_info.resolution());

        Self {
            buffer: BufferOwned::new(
                resolution,
                mode_info.stride(),
                vec![Color::new(0, 0, 0, 0); resolution.num_pixels()],
            ),
            assets: Assets {
                fonts: HashMap::new(),
            },
            frame: 0,
        }
    }

    pub fn update(&mut self) {
        if self.frame == 0 {
            self.buffer.blackout();
            self.frame += 1;
            return;
        }
        match self.frame % 100 {
            00 => self.buffer.test1(),
            50 => self.buffer.test2(),
            _ => {}
        }
        self.frame += 1;
    }
}
