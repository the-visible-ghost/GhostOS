use alloc::vec;
use alloc::{borrow::ToOwned, string::String, vec::Vec};
use uefi::fs::FileSystem;

#[derive(Debug)]
pub struct Entry {
    pub title: String,
    pub submenu: Option<Vec<Entry>>,
}

#[derive(Debug)]
pub struct Config {
    source: Vec<u8>,
    pub theme: String,
    pub entries: Vec<Entry>,
}

impl Config {
    pub fn load(fs: &mut FileSystem) -> Option<Config> {
        None
    }
}

pub fn demo_config() -> Config {
    Config {
        source: vec![],
        theme: "default".to_owned(),
        entries: vec![],
    }
}
