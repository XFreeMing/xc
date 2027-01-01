//! cargo run --locked --manifest-path mini-tools/export/Cargo.toml
//! The game consumes the generated files directly. No Rust or WASM at runtime.
#![allow(dead_code, unused_imports)]
#[path = "../../desktop/src/armory.rs"]
mod armory;
#[path = "../../desktop/src/questions.rs"]
mod questions;
mod wardrobe {
    include!(concat!(env!("OUT_DIR"), "/wardrobe.rs"));
}
mod art {
    include!(concat!(env!("OUT_DIR"), "/art.rs"));
    include!("scenery.rs");
}
use serde_json::{Value, json};
use std::{fs, path::Path};

const OUTPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../wechat");

fn data() -> Value {
    let bank: Vec<_> = questions::bank()
        .iter()
        .map(|q| {
            let labels: Vec<_> = (0..q.option_count()).map(|i| q.label(i)).collect();
            assert!(labels.len() >= 4 && labels.len() > q.key());
            assert_eq!(q.text.chars().nth(q.position), Some(q.target));
            json!({
                "text": q.text, "target": q.target, "position": q.position,
                "instruction": q.instruction(), "explain": q.explain,
                "labels": labels, "answer": q.key()
            })
        })
        .collect();
    let prices: Vec<Vec<_>> = wardrobe::NAMES
        .iter()
        .enumerate()
        .map(|(slot, names)| {
            (0..names.len() as u8)
                .map(|id| wardrobe::price(slot, id).unwrap())
                .collect()
        })
        .collect();
    let forms: Vec<_> = (0..armory::PARTNER_NAMES.len() as u8)
        .map(|id| [1, 2, 3].map(|stage| wardrobe::form_name(id, stage)))
        .collect();
    let signatures: Vec<_> = (0..armory::ROLES.len() as u8)
        .map(armory::signature_weapon)
        .collect();
    let weapons: Vec<_> = armory::WEAPONS.iter().map(|w| w.name).collect();
    json!({
        "bank": bank, "pool": questions::pool(), "words": questions::WORDS,
        "roles": &armory::ROLES[..], "signatures": signatures, "weapons": weapons,
        "names": wardrobe::NAMES, "prices": prices, "forms": forms,
        "evolution": [0, 0, wardrobe::evolution_cost(2).unwrap(), wardrobe::evolution_cost(3).unwrap()],
        "tiers": armory::TIERS, "required": armory::REQUIRED
    })
}

fn png(name: &str, w: usize, h: usize, pixels: &[u8]) {
    let path = Path::new(OUTPUT).join("art").join(format!("{name}.png"));
    let mut encoder = png::Encoder::new(fs::File::create(path).unwrap(), w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(pixels)
        .unwrap();
}

fn sheet(
    name: &str,
    cols: usize,
    rows: usize,
    w: usize,
    h: usize,
    draw: impl Fn(usize) -> Option<Vec<u8>>,
) {
    let mut pixels = vec![0; cols * rows * w * h * 4];
    for i in 0..cols * rows {
        let Some(cell) = draw(i) else { continue };
        assert_eq!(cell.len(), w * h * 4);
        assert!(
            cell.chunks_exact(4).any(|p| p[3] > 0),
            "empty sprite {name} {i}"
        );
        for (row, src) in cell.chunks_exact(w * 4).enumerate() {
            let start = ((i / cols * h + row) * cols + i % cols) * w * 4;
            pixels[start..start + src.len()].copy_from_slice(src);
        }
    }
    png(name, w * cols, h * rows, &pixels);
}

fn main() {
    fs::create_dir_all(Path::new(OUTPUT).join("art")).unwrap();
    // Preserve all classroom IDs (including the retired legacy cards).
    assert_eq!(questions::pool().len(), 540);
    assert_eq!(armory::ROLES.len(), 48);
    assert_eq!(armory::WEAPONS.len(), 192);
    assert_eq!(wardrobe::NAMES.map(|items| items.len()), [9, 17, 13]);
    fs::write(
        Path::new(OUTPUT).join("data.js"),
        format!("module.exports = {}\n", data()),
    )
    .unwrap();

    png("sunset", 480, 132, &art::sunset());
    png("portrait", 240, 184, &art::portrait());
    sheet("roles", 8, 6, 72, 64, |i| Some(art::role_figure(i as u8)));
    // Each tier occupies six rows, preserving the ID order within each tier.
    let weapons = armory::WEAPONS.len();
    assert_eq!(weapons * armory::TIERS.len(), 32 * 36);
    sheet("weapons", 32, 36, 40, 40, |i| {
        Some(art::mastery_icon((i % weapons) as u8, i / weapons))
    });
    // Two 24-slot sections for paints and clothing, then one 16-slot
    // section for each companion form. Index 0 means no companion.
    sheet("styles", 8, 12, 40, 40, |i| match i {
        0..=8 => Some(art::item_icon(0, i as u8, 1)),
        24..=40 => Some(art::item_icon(1, (i - 24) as u8, 1)),
        48.. if (1..=12).contains(&(i % 16)) => {
            let variant = art::companion_form((i % 16) as u8, (i / 16 - 2) as u8);
            Some(art::item_icon(2, variant, 0))
        }
        _ => None,
    });
    sheet("dresses", 8, 2, 72, 64, |i| {
        let id = (i + 1) as u8;
        let avatar = if id > 8 {
            [2, 0, 0, 1, 1, 1, 0, 0]
        } else {
            [0, 0, 0, 0, 1, 0, 0, 0]
        };
        let model = art::model(avatar, 0, [1 + i as u8 % 8, id, 0], 1, 0.);
        Some(
            model
                .chunks_exact(80 * 4)
                .flat_map(|row| &row[4 * 4..76 * 4])
                .copied()
                .collect(),
        )
    });
}

#[test]
fn game_catalog_matches_classroom() {
    let script = fs::read_to_string(Path::new(OUTPUT).join("data.js")).unwrap();
    let shipped: Value =
        serde_json::from_str(script.strip_prefix("module.exports = ").unwrap()).unwrap();
    let current = data();
    for (field, value) in current.as_object().unwrap() {
        assert!(
            shipped.get(field) == Some(value),
            "Update {field} with cargo run --locked --manifest-path mini-tools/export/Cargo.toml"
        );
    }
}
