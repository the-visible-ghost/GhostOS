mod ast;
mod common;
mod error;
mod lexer;
mod object;
mod parser;
mod token;

use alloc::vec;
use alloc::vec::Vec;
use alloc::{borrow::ToOwned, string::String};
use uefi::fs::{FileSystem, Path};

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
        let config_path = Path::new(uefi::cstr16!("\\ghost\\init.blz"));
        let source = fs.read(config_path).expect("Failed to read config file");
        let mut lexer = lexer::Lexer::new(source.as_ref());

        Some(Config {
            source,
            theme: "default".to_owned(),
            entries: Vec::new(),
        })
    }
}

pub fn demo_config() -> Config {
    Config {
        source: vec![],
        theme: "default".to_owned(),
        entries: vec![],
    }
}
