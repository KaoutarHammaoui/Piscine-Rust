use std::path::Path;
use std::fs::OpenOptions;
use std::io::Write;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    let mut fl = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .expect("Failed to open r create file");
    fl.write_all(content.as_bytes()).expect("Failed to write to file");
}
