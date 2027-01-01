//! Pixel insignia for the class awards ceremony.
use super::{Image, festival, mix};

// Outline, shadow, base, highlight, gleam.
const METAL: [[u32; 5]; 3] = [
    [0x582139, 0xb45321, 0xffab23, 0xffdf57, 0xfffbc0],
    [0x232756, 0x4664a4, 0x84b6ed, 0xc6e8ff, 0xffffff],
    [0x531f3b, 0xa13f37, 0xea7640, 0xffb575, 0xffe5b4],
];

fn glint(c: &mut Image, x: i32, y: i32, r: i32, col: u32) {
    c.rect(x - r, y, 2 * r + 1, 1, col);
    c.rect(x, y - r, 1, 2 * r + 1, col);
    c.rect(x - 1, y - 1, 3, 3, 0xffffef);
}

pub fn backdrop() -> Vec<u8> {
    let mut c = festival::sky();
    // Gold filigree on either side of the calligraphic title.
    for j in 0..28 {
        c.pair(149 + j, 14, 1, 1, mix(0x705071, 0xffda7c, j * 10));
    }
    for i in 0..5 {
        c.pair(178 + i, 10 + i, 1, 9 - i * 2, 0xffd36c);
        c.pair(177 - i, 10 + i, 1, 9 - i * 2, 0xf0a148);
    }
    c.pair(176, 13, 4, 3, 0xfffcc1);
    c.pair(158, 11, 16, 1, 0xcd854d);
    c.pair(163, 17, 11, 1, 0xcd854d);
    for x in [145, 334] {
        glint(&mut c, x, 14, 3, 0xffbe56);
    }
    c.rgba
}

fn crown(c: &mut Image) {
    let [ink, shade, base, light, shine] = METAL[0];
    for (j, row) in [
        "..............**",
        ".............*ww",
        ".............*yy",
        "..***.......*yww",
        ".*wwy*......*yww",
        ".*wyo**....*ywyw",
        "..*yowo*..*ywyyw",
        "...*yowo**ywyyo*",
        "...*ywyyywyyyo*r",
        "....*wyowyyyo*rh",
        "....*wyoyyyyo*rr",
        "....*yooooooor*r",
        ".....*wwwwwwwyo*",
        ".....*yyyyyyyyyy",
        ".....*oooooooooo",
        "......**********",
    ]
    .into_iter()
    .enumerate()
    {
        for (i, v) in row.bytes().enumerate() {
            let col = match v {
                b'*' => ink,
                b'o' => shade,
                b'y' => base,
                b'w' => shine,
                b'r' => 0xe32938,
                b'h' => 0xff9c80,
                _ => continue,
            };
            c.pair(44 + i as i32, j as i32, 1, 1, col);
        }
    }
    c.pair(50, 13, 4, 1, light);
}

/// 120×60. The 36×36 opening receives the same avatar used in the roster.
pub fn crest(rank: usize) -> Vec<u8> {
    let [ink, shade, base, light, shine] = METAL[rank - 1];
    let mut c = Image::blank(120, 60);
    // Let the skyline show through the shafts of light behind each portrait.
    for (i, pixel) in c.rgba.chunks_exact_mut(4).enumerate() {
        let x = (i % 120) as f32 - 59.5;
        let y = (i / 120) as f32 - 42.;
        let fade = (1. - (x / 60.).powi(2) - (y / 42.).powi(2)).max(0.);
        let ray = (x.atan2(-y) * 12.).cos().max(0.).powi(4);
        let alpha = (fade * (95. + 150. * ray)) as u32;
        pixel.copy_from_slice(&(light << 8 | alpha).to_be_bytes());
    }
    // Layer the shorter flight feathers over the long, upswept outer pair.
    for (x, y, len) in [(2, 13, 42), (6, 25, 38), (12, 35, 32), (21, 44, 23)] {
        for j in 0..len {
            let top = y + (j * (len * 2 - j) * 11) / (len * len);
            let h = (2 + j * 2 / 3).min(13);
            c.pair(x + j, top, 1, h, ink);
            if h > 3 {
                c.pair(x + j, top + 1, 1, h - 2, shade);
                c.pair(x + j, top + 1, 1, (h - 2) * 3 / 4, base);
                c.pair(x + j, top + 1, 1, (h - 1) / 2, light);
                c.pair(x + j, top + 1, 1, 2, shine);
            }
        }
    }
    // Stepped bevel with polished corners.
    for (r, col) in [(23, ink), (22, light), (21, base), (20, shade), (19, ink)] {
        for y in -r..r {
            let cut = (y.max(-y - 1) + 6 - r).max(0);
            c.rect(60 - r + cut, 37 + y, 2 * (r - cut), 1, col);
        }
    }
    c.pair(44, 15, 10, 1, shine);
    c.pair(38, 21, 1, 11, shine);
    c.pair(36, 34, 4, 5, shade);
    c.pair(36, 35, 4, 3, light);
    c.pair(37, 36, 2, 1, shine);
    if rank == 1 {
        crown(&mut c);
    } else {
        for (j, half) in [1, 1, 2, 2, 3, 8, 7, 6, 5, 4, 4, 5, 5, 5]
            .into_iter()
            .enumerate()
        {
            let notch = (j as i32 - 10).max(0);
            c.pair(60 - half, j as i32, half - notch, 1, shade);
            c.pair(61 - half, j as i32, half - notch - 1, 1, light);
        }
        c.rect(58, 6, 3, 3, shine);
    }
    glint(&mut c, 37, 19, 4, light);
    glint(&mut c, 84, 46, 3, light);
    glint(&mut c, 91, 13, 3, light);
    c.pair(16, 11, 2, 2, shine);
    c.pair(24, 6, 1, 1, light);
    c.pair(6, 44, 1, 1, light);
    c.rgba
}

/// Folded silk tails and a bright face for the winner's name.
pub fn ribbon(rank: usize) -> Vec<u8> {
    let [ink, shade, base, light, shine] = METAL[rank - 1];
    let mut c = Image::blank(120, 22);
    for j in 0..17 {
        let inset = (8 - (j - 8i32).abs()) / 2;
        c.pair(inset, j + 5, 17 - inset, 1, ink);
        if (1..16).contains(&j) {
            c.pair(
                inset + 1,
                j + 5,
                15 - inset,
                1,
                if j < 4 { base } else { shade },
            );
        }
    }
    for j in 0..5 {
        c.pair(10 + j, 17 + j, 7 - j, 1, ink);
    }
    for (inset, col) in [(0, ink), (1, shine), (2, base)] {
        c.rect(9 + inset, inset, 102 - 2 * inset, 18 - 2 * inset, col);
    }
    for j in 0..13 {
        c.rect(11, 2 + j, 98, 1, mix(light, base, j * 15));
    }
    c.pair(12, 1, 18, 1, 0xfffbe7);
    c.rgba
}

pub fn medal(rank: usize) -> Vec<u8> {
    let [ink, shade, base, light, shine] = METAL[rank - 1];
    let mut c = Image::blank(23, 21);
    for i in 0..6 {
        c.pair(4 - i / 2, 14 + i, 7 - i / 2, 1, shade);
        c.pair(5 - i / 2, 14 + i, 4 - i / 2, 1, base);
    }
    for (r, col) in [(9, ink), (8, shine), (7, base), (6, light)] {
        c.oval(11, 9, r, r, col);
    }
    c.rect(6, 3, 3, 2, shine);
    c.rgba
}

pub fn cup() -> Vec<u8> {
    let [ink, shade, base, light, shine] = METAL[0];
    let mut c = Image::blank(30, 30);
    c.rect(1, 5, 28, 7, light);
    c.rect(3, 7, 24, 6, ink);
    c.pair(2, 11, 2, 2, base);
    c.pair(4, 13, 6, 2, base);
    c.rect(13, 15, 4, 9, base);
    c.rect(13, 17, 1, 6, shine);
    for y in 3..18 {
        let x = 6 + (y - 3) * (y - 3) / 33;
        c.rect(x, y, 30 - 2 * x, 1, base);
        c.rect(x + 1, y, 2, 1, light);
        c.rect(28 - x, y, 2, 1, shade);
    }
    c.rect(5, 2, 20, 2, shine);
    glint(&mut c, 15, 10, 4, shine);
    c.rect(10, 22, 10, 2, light);
    c.rect(7, 24, 16, 4, shade);
    c.rect(7, 24, 16, 1, base);
    c.rect(11, 25, 8, 2, shine);
    c.rgba
}
