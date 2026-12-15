//! What the integration tests share: writing a zip archive, or a folder of files, to test against.

use std::fs;
use std::io::Write;
use std::path::Path;

use zip::write::SimpleFileOptions;

/// One entry of a test archive.
pub enum Entry<'a> {
    /// A file and its bytes.
    File(&'a str, &'a [u8]),
    /// A folder.
    Folder(&'a str),
    /// A link and the path it points to.
    Link(&'a str, &'a str),
}

/// Writes a zip archive holding `entries`, in order, at `path`.
pub fn write_zip(path: &Path, entries: &[Entry]) {
    let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let options = SimpleFileOptions::default();
    for entry in entries {
        match entry {
            Entry::File(name, bytes) => {
                writer.start_file(*name, options).unwrap();
                writer.write_all(bytes).unwrap();
            }
            Entry::Folder(name) => writer.add_directory(*name, options).unwrap(),
            Entry::Link(name, target) => writer.add_symlink(*name, *target, options).unwrap(),
        }
    }
    writer.finish().unwrap();
}

/// Writes each file, by its path under `root` and its text, making the folders it needs.
pub fn write_files(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
}

/// Writes `text`, gzip-compressed, at `path`, making the folders it needs.
pub fn write_gz(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = fs::File::create(path).unwrap();
    let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    encoder.write_all(text.as_bytes()).unwrap();
    encoder.finish().unwrap();
}
