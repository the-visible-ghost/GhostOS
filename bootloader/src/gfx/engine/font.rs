use core::todo;

use alloc::string::String;

use ab_glyph::FontVec;
use hashbrown::HashMap;
use uefi::fs::Path;

#[derive(Debug)]
pub struct Family {
    pub name: String,
    pub variants: HashMap<String, Variant>,
}

#[derive(Debug)]
pub struct Variant {
    pub name: String,
    pub font: FontVec,
}

pub fn load_from(path: &Path) -> Family {
    todo!();
}
