use std::fs;
use std::path::Path;

/// A minimal valid request file.
pub const PING: &str = "name = \"Ping\"\nmethod = \"GET\"\nurl = \"http://x\"\n";

/// Writes a file under `root`, creating parent folders.
pub fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
