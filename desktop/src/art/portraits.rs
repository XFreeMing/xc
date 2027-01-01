//! Layer order: robe, back hair, face, fringe, expression, accessories.
use super::*;

const INK: Color = 0x231d33;
const ROBES: [[Color; 4]; 6] = [
    [0xf9b395, 0xac322e, 0xf05c44, 0x682032],
    [0xafdcec, 0x204585, 0x3d8dde, 0x172c54],
    [0xa8dec2, 0x15745e, 0x24ae87, 0x174149],
    [0xd6bbee, 0x603b96, 0x9163cf, 0x3a245f],
    [0xffe2a8, 0x9f541f, 0xfbad33, 0x612932],
    [0x96dddf, 0x196d8b, 0x33c3c4, 0x17314a],
];
const HAIR: [[Color; 2]; 5] = [
    [0x382c43, 0x695065],
    [0x593041, 0x945467],
    [0x2c2a49, 0x59557a],
    [0x743d30, 0xbb6641],
    [0x5b607b, 0xabb7ce],
];
const SKIN: [[Color; 3]; 4] = [
    [0xd97b59, 0xffca91, 0xffdfaa],
    [0xe7987f, 0xffcfad, 0xffe8cf],
    [0xbf6447, 0xeea974, 0xfac288],
    [0x944332, 0xc87d56, 0xe19c71],
];

/// Component order: haircut, eyes, nose, mouth, accessory, robe, hair color, skin tone.
pub fn avatar(parts: [u8; 8]) -> Vec<u8> {
    portrait(parts, false, 0).rgba
}

fn portrait(parts: [u8; 8], in_battle: bool, _cloth: u8) -> Image {
    let [hair, eyes, nose, mouth, acc, robe, color, tone] = parts.map(usize::from);
    let [paper, cloth, trim, edge] = ROBES[robe % 6];
    let [tint, shine] = HAIR[color % 5];
    let [shadow, skin, lit] = SKIN[tone % 4];
    let mut c = Image::blank(36, 36);
    if !in_battle {
        c.rect(0, 0, 36, 36, paper);
        for i in 0..9 {
            c.pair(i, 34 - i * 2, 1, 2, 0xfff1cc);
        }
    }
    let kind = hair % 4;
    let style = hair / 4 % 4;
    if kind == 2 {
        for d in 0..if style == 1 { 2 } else { 1 } {
            let x = if in_battle && style != 1 {
                6 // Tie the ponytail behind the head, away from the weapon.
            } else if d == 1 {
                8
            } else {
                27
            };
            let y = if style == 2 { 12 } else { 6 };
            c.oval(x, y, 6, 6, INK);
            c.oval(x, y, 5, 5, tint);
            c.rect(x - 2, y - 4, 5, 1, shine);
            if style != 3 {
                c.rect(x - 2, y + 3, 7, 15, INK);
                c.rect(x - 2, y + 13, 8, 5, INK);
                c.rect(x, y + 6, 4, 10, tint);
                c.rect(x - 2, y + 2, 5, 2, trim);
            } else {
                c.rect(x - 4, y + 3, 8, 2, trim);
                c.rect(x - 5, y + 2, 2, 3, 0xffdf8a);
            }
        }
    }
    if kind == 1 {
        let h = [20, 15, 22, 18][style];
        c.rect(5, 11, 26, h, INK);
        c.rect(6, 15, 24, h - 6, tint);
        c.rect(8, 13, 19, h - 1, INK);
    }
    if !in_battle {
        c.rect(12, 27, 12, 5, INK);
        c.rect(14, 28, 8, 3, shadow);
        c.rect(8, 30, 20, 6, INK);
        c.rect(5, 32, 26, 4, INK);
        c.rect(4, 34, 28, 2, INK);
        c.rect(6, 33, 24, 3, cloth);
        c.rect(9, 31, 18, 4, cloth);
        for j in 0..5 {
            c.pair(9 + j, 31 + j, 3, 1, trim);
            c.pair(12 + j, 31 + j, 2, 1, 0xfff1cc);
            c.pair(7 - j, 33 + j, 2, 1, edge);
        }
        c.rect(16, 31, 4, 2, skin);
        c.rect(17, 34, 2, 2, 0xffc442);
    }
    c.rect(10, 7, 16, 22, INK);
    c.rect(8, 11, 20, 16, INK);
    c.rect(13, 28, 10, 2, INK);
    c.pair(5, 18, 4, 6, INK);
    c.pair(6, 19, 3, 4, shadow);
    c.pair(6, 19, 2, 2, skin);
    c.rect(9, 11, 18, 15, skin);
    c.rect(11, 10, 14, 18, skin);
    c.rect(14, 27, 8, 2, skin);
    c.rect(10, 14, 16, 11, lit);
    c.rect(12, 22, 12, 5, lit);
    c.rect(14, 25, 8, 3, lit);
    c.pair(10, 23, 4, 1, mix(shadow, 0xff7b7a, 140));
    c.pair(11, 22, 2, 1, mix(skin, 0xff7b7a, 115));
    let y = if kind == 2 { 4 } else { 3 };
    c.rect(11, y, 14, 7, INK);
    c.rect(8, y + 2, 20, 9, INK);
    c.rect(6, y + 5, 24, 6, INK);
    c.pair(6, 12, 4, 7, INK);
    c.rect(11, y + 1, 14, 8, tint);
    c.rect(8, y + 4, 20, 6, tint);
    c.rect(7, y + 6, 22, 4, tint);
    c.pair(7, 13, 2, 4, tint);
    match kind {
        0 => {
            let tufts = [
                [3, 2, 4, 2, 1, 3, 4],
                [2, 3, 4, 3, 2, 1, 1],
                [4, 3, 1, 0, 1, 3, 4],
                [1, 1, 0, 0, 0, 1, 1],
            ][style];
            if style == 0 {
                c.rect(13, 1, 3, 4, INK);
                c.rect(14, 2, 6, 3, tint);
                c.rect(5, 8, 3, 3, INK);
                c.rect(28, 7, 3, 4, INK);
            }
            if style == 1 {
                c.rect(21, 2, 4, 4, INK);
                c.rect(19, 3, 5, 3, tint);
            }
            for (j, l) in tufts.into_iter().enumerate() {
                let x = 8 + 3 * j as i32;
                c.rect(x, 10, 3, l + 2, INK);
                c.rect(x, 9, 2, l + 2, tint);
            }
            c.rect(10, 7, 6, 1, shine);
            c.rect(12, 6, 5, 1, shine);
            c.rect(19, 6, 3, 1, shine);
            c.rect(8, 9, 2, 1, shine);
        }
        1 => {
            c.rect(9, 9, 18, 6, INK);
            c.rect(9, 8, 18, 6, tint);
            c.rect(11, 7, 14, 1, shine);
            c.rect(10, 8, 3, 1, shine);
            c.rect(15, 8, 2, 1, shine);
            c.pair(7, 16, 2, [10, 6, 13, 8][style], tint);
            c.pair(6, 19, 1, 4, shine);
            match style {
                1 => {
                    c.pair(7, 22, 2, 2, trim);
                    c.rect(10, 13, 16, 1, INK);
                }
                2 => {
                    for x in 10..26 {
                        let l = (x - 11) / 4;
                        c.rect(x, 11 + l, 1, 4 - l, lit);
                        c.rect(x, 10 + l, 1, 1, INK);
                    }
                }
                3 => {
                    for x in [11, 16, 22] {
                        c.rect(x, 11, 1, 4, INK);
                        c.rect(x + 1, 13, 1, 2, skin);
                    }
                }
                _ => {
                    c.rect(19, 11, 1, 4, INK);
                    c.rect(20, 13, 1, 2, skin);
                }
            }
        }
        2 => {
            for i in 0..10 {
                let a = if style == 2 { 4 } else { (10 - i) / 2 };
                c.pair(8 + i, 9, 1, a + 2, INK);
                c.pair(8 + i, 8, 1, a + 2, tint);
            }
            c.pair(9, 9, 5, 1, shine);
            c.pair(12, 7, 4, 1, shine);
            c.pair(7, 17, 2, 4, INK);
            c.pair(8, 18, 1, 4, tint);
        }
        _ => {
            let curls: &[(i32, i32)] = match style {
                1 => &[
                    (9, 11),
                    (13, 7),
                    (18, 5),
                    (23, 6),
                    (27, 10),
                    (24, 12),
                    (13, 11),
                    (17, 10),
                ],
                2 => &[
                    (7, 15),
                    (29, 15),
                    (8, 10),
                    (27, 11),
                    (11, 7),
                    (16, 6),
                    (22, 7),
                    (16, 11),
                    (21, 11),
                ],
                3 => &[
                    (8, 12),
                    (12, 9),
                    (17, 8),
                    (24, 8),
                    (26, 11),
                    (21, 12),
                    (12, 12),
                ],
                _ => &[
                    (8, 12),
                    (11, 8),
                    (17, 6),
                    (23, 7),
                    (27, 11),
                    (24, 12),
                    (15, 11),
                ],
            };
            for &(x, a) in curls {
                c.oval(x, a, 4, 4, INK);
                c.oval(x, a, 3, 3, tint);
                c.rect(x - 2, a - 2, 3, 1, shine);
            }
        }
    }
    // Turn toward the opposing side. The fighter transform mirrors the blue team.
    if in_battle {
        c.location(1, 0, 0, 5);
    }
    c.pair(11, 16, 4, 1, mix(tint, shadow, 72));
    let eye = eyes % 10;
    if eye == 2 {
        c.pair(14, 17, 2, 1, INK);
    }
    match eye {
        3 | 7 => {
            let yy = if eye == 3 { 19 } else { 20 };
            c.pair(12, yy, 3, 1, INK);
            c.pair(11, yy + 1, 1, 1, INK);
            c.pair(15, yy + 1, 1, 1, INK);
            if eye == 7 {
                c.pair(12, 19, 3, 1, INK);
            }
        }
        6 | 9 => {
            c.pair(11, 20, 5, 1, INK);
            if eye == 9 {
                c.pair(11, 19, 2, 1, INK);
                c.pair(12, 21, 2, 1, tint);
            }
        }
        _ => {
            let h = [4, 3, 2, 0, 5, 4, 0, 0, 5, 0][eye];
            c.pair(11, 18, 5, 1, INK);
            c.pair(12, 18, 3, h, INK);
            if eye == 4 || eye == 8 {
                c.pair(11, 19, 5, 3, INK);
            }
            c.pair(13, 18 + h - 1, 1, 1, 0x95524a);
            c.pair(12, 19, 1, 1, 0xfffbeb);
            if eye == 1 || eye == 5 {
                c.pair(10, 17, 2, 1, INK);
            }
            if eye == 5 {
                c.pair(9, 18, 3, 1, INK);
                c.pair(11, 19, 1, 1, INK);
            }
            if eye == 8 {
                c.pair(12, 20, 3, 1, 0xffd270);
                c.pair(13, 19, 1, 3, 0xffeda8);
            }
        }
    }
    match nose % 6 {
        0 => c.rect(18, 22, 1, 1, shadow),
        1 => c.rect(17, 21, 1, 2, shadow),
        2 => {
            c.rect(18, 21, 1, 2, shadow);
            c.rect(17, 22, 1, 1, shadow);
        }
        3 => {
            c.rect(17, 21, 1, 1, shadow);
            c.rect(17, 22, 2, 1, shadow);
        }
        4 => c.rect(17, 22, 2, 1, shadow),
        _ => {
            c.rect(18, 20, 1, 2, shadow);
            c.rect(17, 22, 1, 1, shadow);
        }
    }
    match mouth % 8 {
        0 => {
            c.rect(16, 25, 4, 1, 0x813737);
            c.pair(15, 24, 1, 1, 0x813737);
        }
        1 => {
            c.rect(15, 24, 6, 2, 0x9b4543);
            c.rect(16, 24, 4, 1, 0xfff1cc);
            c.rect(16, 26, 4, 1, shadow);
        }
        2 => c.rect(16, 25, 4, 1, 0x904132),
        3 => {
            c.rect(15, 24, 6, 2, 0x682333);
            c.rect(16, 26, 4, 1, 0xec6558);
            c.rect(16, 24, 4, 1, 0xfff1cc);
        }
        4 => {
            c.rect(16, 24, 4, 2, 0x813737);
            c.rect(17, 25, 2, 1, 0xff877c);
        }
        5 => {
            c.rect(17, 25, 2, 1, 0x813737);
            c.pair(16, 24, 1, 1, 0x813737);
        }
        6 => c.rect(17, 24, 2, 2, 0x813737),
        _ => {
            c.rect(16, 25, 4, 1, 0x813737);
            c.rect(20, 24, 1, 1, 0x813737);
        }
    }
    if !matches!(acc % 5, 1 | 2) {
        c.reset();
    }
    match acc % 5 {
        1 | 2 => {
            let u = if acc % 5 == 1 { 2 } else { 1 };
            c.pair(9 + u, 16, 8 - 2 * u, 1, INK);
            c.pair(9 + u, 23, 8 - 2 * u, 1, INK);
            c.pair(9, 17, 1, 6, INK);
            c.pair(16, 17, 1, 6, INK);
            c.rect(17, 19, 2, 1, INK);
            c.pair(7, 18, 3, 1, INK);
            if acc % 5 == 1 {
                c.pair(9, 17, 2, 1, INK);
                c.pair(9, 22, 2, 1, INK);
                c.pair(15, 22, 2, 1, INK);
                c.pair(15, 17, 2, 1, INK);
            }
            c.pair(10, 19, 1, 2, 0xfff8e9);
        }
        3 => {
            c.rect(5, 12, 6, 2, 0xffd546);
            c.rect(7, 10, 2, 6, 0xffd546);
            c.rect(7, 12, 2, 2, 0xfffce0);
            c.rect(10, 15, 2, 1, 0xffd546);
        }
        4 => {
            c.rect(6, 11, 24, 3, cloth);
            c.rect(6, 11, 24, 1, trim);
            c.rect(17, 10, 2, 5, 0xffd546);
            c.rect(16, 11, 4, 3, 0xffd546);
            c.rect(17, 12, 2, 1, 0xfffce0);
            c.rect(3, 12, 4, 2, trim);
            c.rect(2, 14, 4, 1, cloth);
        }
        _ => (),
    }
    c
}

pub(super) fn skin(parts: [u8; 8]) -> Color {
    SKIN[usize::from(parts[7]) % SKIN.len()][1]
}

/// Draw above the scarf. Reduce hair and outer silhouette first, keeping the
/// pixels of the eyes, glasses, nose and mouth intact on the smaller soldiers.
pub(super) fn head(c: &mut Image, parts: [u8; 8], leader: bool, flash: bool) {
    styled_head(c, parts, leader, flash, 0);
}

pub(super) fn styled_head(c: &mut Image, parts: [u8; 8], leader: bool, flash: bool, cloth: u8) {
    const SMALL_X: &[usize] = &[
        0, 3, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
        28, 29, 30, 32,
    ];
    const SMALL_Y: &[usize] = &[
        0, 2, 3, 5, 6, 7, 9, 10, 11, 12, 14, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 28, 29,
        31, 32,
    ];
    let face = portrait(parts, true, cloth);
    let full: [usize; 36] = std::array::from_fn(|i| i);
    let (columns, rows, chin) = if leader {
        (&full[..], &full[..33], 30)
    } else {
        (SMALL_X, SMALL_Y, 24)
    };
    for (j, &y) in rows.iter().enumerate() {
        for (i, &x) in columns.iter().enumerate() {
            if (y >= 30 && (9..27).contains(&x)) || face.rgba[4 * (y * 36 + x) + 3] == 0 {
                continue;
            }
            let col = face.sample(x as i32, y as i32);
            let col = if flash && col != INK {
                mix(col, 0xfff4b7, 125)
            } else {
                col
            };
            c.rect(
                i as i32 - columns.len() as i32 / 2,
                j as i32 - chin,
                1,
                1,
                col,
            );
        }
    }
}
