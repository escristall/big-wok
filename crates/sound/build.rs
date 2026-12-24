//! Embeds the speech clips in the binary.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/speech");
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut paths: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path().canonicalize().unwrap())
        .filter(|p| p.extension().is_some_and(|e| e == "ogg"))
        .collect();
    paths.sort();
    let mut list = String::from("&[\n");
    for path in paths {
        let id = path.file_stem().unwrap().to_string_lossy();
        writeln!(list, "    ({id:?}, include_bytes!({path:?})),").unwrap();
    }
    list.push(']');
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("speech.rs");
    fs::write(out, list).unwrap();
}
