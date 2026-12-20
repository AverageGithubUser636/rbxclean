//! Append-only UTF-8 log written next to the executable (`rbxclean.log`).

use std::fs::{File, OpenOptions};
use std::io::Write;

#[derive(Default)]
pub struct Logger {
    file: Option<File>,
}

impl Logger {
    pub fn new() -> Self {
        Self { file: None }
    }

    pub fn open(&mut self, exe_dir: &str) {
        let path = format!("{exe_dir}\\rbxclean.log");
        self.file = OpenOptions::new().create(true).append(true).open(path).ok();
    }

    pub fn log(&mut self, s: &str) {
        if let Some(f) = &mut self.file {
            let _ = f.write_all(s.as_bytes());
            let _ = f.write_all(b"\r\n");
        }
    }

    pub fn close(&mut self) {
        self.file = None;
    }
}
