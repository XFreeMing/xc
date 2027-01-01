// Build the classroom modules in isolation, leaving the desktop package untouched.
use std::{env, fs, path::PathBuf};

fn main() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../desktop/src");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // The catalog precedes the Rune-specific fitting room. Compile the actual
    // price and form functions so these values never need a second source.
    println!("cargo:rerun-if-changed=../../desktop/src/wardrobe.rs");
    let wardrobe = fs::read_to_string(src.join("wardrobe.rs")).unwrap();
    let start = wardrobe.find("pub const CATEGORIES").unwrap();
    let end = wardrobe.find("pub fn form_color").unwrap();
    fs::write(out.join("wardrobe.rs"), &wardrobe[start..end]).unwrap();

    // Include the renderer in the same module as our portrait framing, so the
    // private sunset layer is available before the classroom places its teams.
    println!("cargo:rerun-if-changed=../../desktop/src/art.rs");
    let art = fs::read_to_string(src.join("art.rs")).unwrap();
    let dir = src.to_string_lossy().replace('\\', "/");
    fs::write(
        out.join("art.rs"),
        art.replace("//!", "//")
            .replace("#[path = \"art/", &format!("#[path = \"{dir}/art/")),
    )
    .unwrap();
}
