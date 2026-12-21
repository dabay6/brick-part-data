//! What the integration tests share: writing a zip archive, or a folder of files, to test against;
//! running the program; reading the JSON it writes; and making the values several of them need.

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output};

use brick_part_data::checks::overlap::Overlap;
use brick_part_data::sources::pins::{Pins, read_pins};
use brick_part_data::tables::names::Placed;
use serde_json::Value;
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

/// Runs the program with `args`.
pub fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .output()
        .unwrap()
}

/// Runs the program in `dir` on `threads` threads, with `args`.
pub fn command(dir: &Path, threads: &str, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_brick-part-data"))
        .args(args)
        .current_dir(dir)
        .env("RAYON_NUM_THREADS", threads)
        .output()
        .unwrap()
}

/// Runs the joints command in `dir`, on the library in `ldraw` and the build in `out`.
pub fn joints(dir: &Path, threads: &str) -> Output {
    command(dir, threads, &["joints", "--ldraw", "ldraw", "--build", "out"])
}

/// The arguments of the connections command, run in a folder that holds the libraries in `ldraw` and
/// `shadow` and the pins in `pins.json`: it writes into `out`, the last argument.
pub const CONNECTIONS: [&str; 9] = [
    "connections",
    "--ldraw",
    "ldraw",
    "--shadow",
    "shadow",
    "--pins",
    "pins.json",
    "--out",
    "out",
];

/// The top and the bottom of a 2 x 2 plate, as the lines of an LDraw file.
pub const PLATE: &str = "4 16 -20 0 -20 20 0 -20 20 0 20 -20 0 20\n4 16 -20 8 -20 20 8 -20 20 8 20 -20 8 20\n";

/// An LDraw file of the update `update`, with `description` as its first line and `body` after its header.
pub fn ldraw_file(description: &str, update: &str, body: &str) -> String {
    format!(
        "0 {description}\n0 Author: Alice\n0 !LDRAW_ORG Part UPDATE {update}\n\
         0 !LICENSE Licensed under CC BY 4.0 : see CAreadme.txt\n0 BFC CERTIFY CCW\n{body}"
    )
}

/// The points of `name`'s connection file in `out`, where the connections command wrote in `dir`.
pub fn points(dir: &Path, name: &str) -> Vec<Value> {
    let file = json(&dir.join(format!("out/connections/{name}.json")));
    file["points"].as_array().unwrap().clone()
}

/// Checks that the program succeeded, and shows what it printed to stderr when it did not.
pub fn succeeds(output: &Output) {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

/// Reads the JSON file at `path`.
pub fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The parts that the list `file`, which a command wrote in `out`, holds.
pub fn list(out: &Path, file: &str) -> Vec<Value> {
    json(&out.join(file))["parts"].as_array().unwrap().clone()
}

/// The part called `name` in `parts`, a list a command wrote.
pub fn part<'a>(parts: &'a [Value], name: &str) -> &'a Value {
    parts.iter().find(|part| part["name"] == name).unwrap()
}

/// The pins the tests use.
pub fn pins() -> Pins {
    read_pins(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pins.json")).unwrap()
}

/// A set of `names`.
pub fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The faces of a closed box from `low` to `high`, as LDraw quads, the top (low y) last.
pub fn cuboid(low: [i32; 3], high: [i32; 3]) -> String {
    let [x0, y0, z0] = low;
    let [x1, y1, z1] = high;
    [
        format!("4 16 {x0} {y1} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x0} {y1} {z0} {x0} {y1} {z1} {x0} {y0} {z1}"),
        format!("4 16 {x1} {y0} {z0} {x1} {y1} {z0} {x1} {y1} {z1} {x1} {y0} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y1} {z0} {x0} {y1} {z0}"),
        format!("4 16 {x0} {y0} {z1} {x1} {y0} {z1} {x1} {y1} {z1} {x0} {y1} {z1}"),
        format!("4 16 {x0} {y0} {z0} {x1} {y0} {z0} {x1} {y0} {z1} {x0} {y0} {z1}"),
    ]
    .join("\n")
        + "\n"
}

/// `part` as a name draws it: where, how it is turned and in which color.
pub fn placed(part: &str, position: [f64; 3], rotation: [f64; 9], color: Option<u32>) -> Placed {
    Placed {
        part: part.to_owned(),
        position,
        rotation,
        color,
    }
}

/// One pair of `a` and `b` that overlaps in the set model `model`.
pub fn overlap(model: &str, a: &str, b: &str) -> Overlap {
    Overlap {
        model: model.to_owned(),
        parts: [a.to_owned(), b.to_owned()],
        pairs: 1,
    }
}
