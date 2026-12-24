//! Embeds `content/` in the binary, so that the wasm build needs no extra requests and a
//! copied native binary still runs.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let mut list = String::from("&[\n");
    visit(&root, &root, &mut list);
    list.push(']');
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("content.rs");
    fs::write(out, list).unwrap();
}

fn visit(root: &Path, dir: &Path, list: &mut String) {
    println!("cargo::rerun-if-changed={}", dir.display());
    let mut paths: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            visit(root, &path, list);
        } else if path.extension().is_some_and(|e| e == "ron") {
            println!("cargo::rerun-if-changed={}", path.display());
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let full = path.canonicalize().unwrap();
            writeln!(list, "    ({name:?}, include_str!({full:?})),").unwrap();
        }
    }
}
