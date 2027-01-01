//! Weapon art shared by the battlefield, fitting room and collection icons.
//! Each piece is built around the grip before the wielder's pose is applied.
use super::*;

// Enamel shade, enamel, polished edge, light, inlay, reflected gold.
type Dyes = [Color; 6];
const INK: Color = 0x170f29;
const WHITE: Color = 0xfffff5;
pub(super) const DYES: [Dyes; 8] = [
    [0x073d3d, 0x009771, 0x41ec91, 0xcffff2, 0xb7f532, 0xffea85],
    [0x193373, 0x2163db, 0x47dfff, 0xe4ffff, 0x92abff, 0xffffff],
    [0x670f35, 0xe92336, 0xff6721, 0xfff88c, 0xffc01e, 0xffdc59],
    [0x291958, 0x7427ce, 0xb956ff, 0xfde5ff, 0x74efff, 0xbebaff],
    [0x622140, 0xcf2666, 0xff7aab, 0xffe7fa, 0xffc6cd, 0xffdc8b],
    [0x081f54, 0x0759bb, 0x00a7ef, 0x9dfffb, 0x13e5cd, 0xffda83],
    [0x1a154c, 0x373a9c, 0x8d87f5, 0xfffbd3, 0xffb531, 0xffde5d],
    [0x21182e, 0x8e461b, 0xffb112, 0xffffab, 0xff3c21, 0xffde42],
];

// Outer vanes. A single carving is reflected onto both limbs of a bow,
// the quillons of a blade or the shoulders of a shield.
const VANES: [[&str; 7]; 8] = [
    [
        "......h", "...hlme", "..hlme.", ".hlme..", ".le..hl", "ml.hlmm", "mmme...",
    ], // bamboo
    [
        "...h...", "..hhl..", "..hlm.h", ".hlmhhl", "hhlehml", "lmmlme.", "mmeee..",
    ], // crystal
    [
        "......h", "....hl.", "..hlle.", "hllemhl", "lmmhlm.", "mmlme..", "mme....",
    ], // phoenix
    [
        ".....hh", "...hhl.", "..hl...", "..llhlh", "...hll.", ".hll...", "hlm....",
    ], // lightning
    [
        "..hhh..", ".hlaah.", "hahlaah", "laalall", "mllalam", ".mlaam.", "..mmm..",
    ], // folding fan
    [
        "....hlh", "..hll..", ".hla.hl", "hlm.lml", "lm.hlm.", "mhlmm..", "mee....",
    ], // waves
    [
        "....ah.", ".....a.", ".h...a.", ".lh.aa.", "..haa..", "haa....", "ae.....",
    ], // crescent
    [
        "......h", "...hhl.", ".hhlmlh", "hlmell.", "lmehhlh", "melml..", "lem....",
    ], // dragon
];

fn vane(c: &mut Image, id: usize, x: i32, y: i32, sx: i32, sy: i32) {
    let [shade, body, edge, light, inlay, _] = DYES[id];
    for (j, row) in VANES[id].iter().rev().enumerate() {
        for (i, code) in row.bytes().enumerate() {
            let col = match code {
                b'e' => shade,
                b'm' => body,
                b'l' => edge,
                b'h' => light,
                b'a' => inlay,
                _ => continue,
            };
            c.rect(x + sx * i as i32, y + sy * j as i32, 1, 1, col);
        }
    }
}

fn gem(c: &mut Image, x: i32, y: i32, dyes: Dyes) {
    let [shade, _, _, light, inlay, gold] = dyes;
    for j in -2_i32..=2 {
        let r = 2 - j.abs();
        c.rect(x - r, y + j, 2 * r + 1, 1, if j > 0 { shade } else { gold });
    }
    c.rect(x - 1, y, 3, 1, inlay);
    c.rect(x, y - 1, 1, 3, light);
    c.rect(x, y, 1, 1, WHITE);
}

fn bow(c: &mut Image, id: usize, action: f32, glint: i32) {
    let [shade, body, edge, light, inlay, gold] = DYES[id];
    let pull = -4 - round(action * 4.);
    // The limbs flex inward with the draw, keeping the nock on the string.
    let h = 12 - round(action.abs());
    for s in [-1, 1] {
        c.line(1, h * s, pull, 0, 1, light);
        for j in 0..=h {
            let i = j * 12 / h;
            let x = match id {
                0 | 4 => 7 - i * i / 24,
                1 | 6 => 7 - (i - 3).max(0) * 2 / 3,
                2 | 5 => 7 - i / 2 + (i - 8).max(0) - (i - 9).max(0) * 2,
                _ => 7 - i / 2 + if (5..=7).contains(&i) { 2 } else { 0 },
            };
            c.rect(x - 1, j * s, 4, 1, shade);
            c.rect(
                x,
                j * s,
                2,
                1,
                if (j + glint) % 9 < 2 { light } else { body },
            );
            c.rect(x + 2, j * s, 1, 1, edge);
            if i == 10 || i == 3 {
                c.rect(x - 1, j * s, 4, 1, gold);
            }
        }
        vane(c, id, 5, 6 * s, 1, s);
        c.line(0, h * s, 3, (h - 1) * s, 1, light);
        c.line(pull - 3, s * 2, pull, 0, 1, edge);
        c.line(pull - 1, s * 2, pull + 2, 0, 1, inlay);
    }
    gem(c, 8, 0, DYES[id]);
    c.line(pull - 2, 0, 15, 0, 2, shade);
    c.line(pull, 0, 15, 0, 1, gold);
    for j in -3_i32..=3 {
        let k = j.abs();
        c.rect(12 - k, j, 6 - k, 1, if j > 0 { body } else { edge });
        c.rect(16 - k * 2, j, 2, 1, light);
    }
    c.rect(12, 0, 6, 1, WHITE);
}

fn blade(c: &mut Image, id: usize, glint: i32) {
    let [shade, body, edge, light, inlay, gold] = DYES[id];
    c.line(-5, 4, 3, -4, 3, shade);
    for i in -4..3 {
        c.rect(i, -i, 2, 1, if i % 2 == 0 { body } else { gold });
    }
    gem(c, -4, 5, DYES[id]);
    for i in 0_i32..=17 {
        // Spine curvature, trailing edge and leading edge for this profile.
        let u = 3 + (i * (52 - i) + 26) / 52;
        let (bend, back, cut) = match id {
            0 => (i * i / 96, 1, 2),
            1 => (0, if i % 6 <= 1 { 4 } else { 2 }, 3),
            2 => (i * i / 72, 1 + (i + 2) % 5, 3),
            3 => (if (6..=10).contains(&i) { -2 } else { 2 }, 2, 3),
            4 => (i * i / 86, 2, if i % 5 == 3 { 3 } else { 2 }),
            5 => (i * i / 100, if i % 4 < 2 { 4 } else { 2 }, 4),
            6 => ((i - 7).max(0).pow(2) / 21, 2, 4),
            _ => (1, if i % 5 == 1 { 5 } else { 3 }, 4),
        };
        let x = u + bend;
        let y = -3 - i;
        let r = cut.min(18 - i);
        let l = (-back).max(r - (17 - i) * 2);
        let flash = (i - glint).abs() <= 1;
        c.rect(x + l, y, r - l + 1, 1, shade);
        if r - l >= 2 {
            c.rect(x + l, y, 1, 1, if id == 7 { gold } else { edge });
            c.rect(x + l + 1, y, 1, 1, body);
            c.rect(x + 1, y, r, 1, if flash { light } else { edge });
            if id == 7 {
                c.rect(x - 1, y, 3, 1, INK);
            }
            if i % 4 == 1 || id == 3 {
                c.rect(x, y, 1, 1, inlay);
            }
        }
        c.rect(x + r, y, 1, 1, if flash || i >= 16 { WHITE } else { light });
    }
    c.line(-1, -7, 7, 1, 2, shade);
    c.line(-1, -7, 7, 1, 1, gold);
    vane(c, id, 3, -3, -1, -1);
    vane(c, id, 4, -3, 1, 1);
    gem(c, 3, -3, DYES[id]);
}

// Motifs are centered on the boss. The bright center stays legible on a
// nine-pixel troop shield even when its enamel field is foreshortened.
const CRESTS: [[&str; 9]; 8] = [
    [
        "....h...h",
        "l...h.hh.",
        ".ll.hhl..",
        "..llh....",
        "...hhh..h",
        "..h.h.hhl",
        ".hl.h.ll.",
        "....h....",
        "...hlh...",
    ],
    [
        "....h....",
        ".h..h..h.",
        "..hhhhh..",
        "..hlhlh..",
        "hhhhahhhh",
        "..hlhlh..",
        "..hhhhh..",
        ".h..h..h.",
        "....h....",
    ],
    [
        ".....a...",
        "....ah...",
        "...aha.h.",
        ".a.hha.a.",
        ".ahahhaa.",
        "aahhhhaa.",
        ".ahhhha..",
        "..ahaah..",
        "...aaa...",
    ],
    [
        "....hhhh.",
        "...hhhl..",
        "..hhal...",
        "..hhl....",
        ".hhhhhhl.",
        "....hhl..",
        "...hhl...",
        "..hhl....",
        ".hl......",
    ],
    [
        "...lhl...",
        "...hhh...",
        ".l.lhl.l.",
        "hhlhahlhh",
        "lhhaaahhl",
        "..hhahh..",
        "..hhlhh..",
        ".lhl.lhl.",
        ".ll...ll.",
    ],
    [
        "...hhhl..",
        "..hl..hl.",
        "..hl.hhl.",
        ".hl...l..",
        "hl..ahl.h",
        "...ahhahl",
        ".lahhahl.",
        "hhl...hl.",
        "l...ll...",
    ],
    [
        "....h....",
        ".a..h..a.",
        "...aha...",
        "..ahhha..",
        "hhhhhahhh",
        "..ahhha..",
        "...aha...",
        ".a..h..a.",
        "....h....",
    ],
    [
        "h.......h",
        ".h..h..h.",
        ".lhhhhl..",
        "hhllhllhh",
        ".aahhhaa.",
        ".llhhhll.",
        "...hlh...",
        "..hl.lh..",
        "...hhh...",
    ],
];

fn shield(c: &mut Image, id: usize, glint: i32) {
    let [shade, body, edge, light, inlay, gold] = DYES[id];
    for s in [-1, 1] {
        vane(c, id, 4 + 5 * s, -5, s, -1);
    }
    for j in -10_i32..=10 {
        let y = j.abs();
        let w = match id {
            0 => (9 - y / 5).min(10 - j),
            1 => (12 - y).min(7) + i32::from(y == 6),
            2 => (11 - y).min(8) + i32::from(y % 3 == 1),
            3 => (13 - y).min(8) - i32::from(y == 4),
            4 | 6 => round(((100 - y * y) as f32).sqrt() * 0.85),
            5 => (12 - y).min(8) + i32::from(y % 4 == 0),
            _ => (10 - y / 3).min(12 - y).min(10 - j),
        };
        let x = 4 - w;
        c.rect(x, j, 2 * w + 1, 1, if j > 4 { body } else { gold });
        if w > 1 && y < 9 {
            c.rect(x + 1, j, 2 * w - 1, 1, edge);
            c.rect(x + 1, j, 1, 1, light);
            if y < 8 && w >= 3 {
                c.rect(x + 2, j, 2 * w - 3, 1, shade);
                c.rect(x + 2, j, w - 2, 1, if id == 7 { INK } else { body });
                if (j + 10 - glint).abs() < 2 {
                    c.rect(x, j, 2, 1, WHITE);
                }
                if y == 4 {
                    c.rect(4 + w - 1, j, 1, 1, light);
                }
            }
        }
    }
    for (j, row) in CRESTS[id].iter().enumerate() {
        for (i, b) in row.bytes().enumerate() {
            let color = match b {
                b'h' => light,
                b'a' => inlay,
                b'l' => edge,
                _ => continue,
            };
            c.rect(i as i32, j as i32 - 5, 1, 1, color);
        }
    }
    c.rect(4, 6, 1, 2, gold);
    c.rect(3, 6, 3, 1, light);
}

// Inverse sample the blade so a full swing never opens a hole through
// its edge. The outline follows the silhouette, including detached points.
fn paint(c: &mut Image, id: usize, weapon: usize, scale: f32, action: f32, t: f32) {
    let mut ink = Image::blank(40, 40);
    ink.location(13, 23, 0, 5);
    let glint = round((t * 14.).rem_euclid(24.)) - 2;
    match weapon {
        0 => bow(&mut ink, id, action, glint),
        1 => blade(&mut ink, id, glint),
        _ => shield(&mut ink, id, glint),
    }
    let (sin, cos) = if weapon == 1 {
        (action * 0.91).sin_cos()
    } else {
        (0., 1.)
    };
    let at = |x: i32, y: i32| {
        let i = 13 + round((x as f32 * cos + y as f32 * sin) / scale);
        let j = 23 + round((y as f32 * cos - x as f32 * sin) / scale);
        if (0..40).contains(&i) && (0..40).contains(&j) {
            ink.sample(i, j)
        } else {
            0
        }
    };
    let r = round(if weapon == 1 { 29. } else { 18. } * scale);
    let [_, _, edge, light, inlay, _] = DYES[id];
    let pulse = (t * 4.).sin();
    for y in -r..=r {
        for x in -r..=r {
            let col = at(x, y);
            if col == 0 {
                continue;
            }
            for (u, v) in [(x + 1, y), (x - 1, y), (x, y - 1), (x, y + 1)] {
                if at(u, v) == 0 {
                    c.rect(u, v, 1, 1, INK);
                }
            }
            c.rect(x, y, 1, 1, col);
        }
    }
    let place = |x: f32, y: f32| {
        (
            round((x * cos - y * sin) * scale),
            round((x * sin + y * cos) * scale),
        )
    };
    let (ax, ay) = match weapon {
        0 => (14., -5.),
        1 => (16., -13.),
        _ => (14., 0.),
    };
    for n in 0..4 {
        let life = (t * 0.76 + n as f32 * 0.25).fract();
        let offset = (life * 5.9 + n as f32).sin() * 2.;
        let (x, y) = place(ax + offset, ay + 6. - 13. * life);
        if at(x, y) != 0 {
            continue;
        }
        c.rect(x, y, 1, 1, if n % 2 == 0 { inlay } else { light });
        if n % 2 == 0 && life < 0.55 {
            match id {
                0 | 4 => c.rect(x - 1, y + 1, 2, 1, edge),
                2 | 7 => c.rect(x, y + 1, 1, 2, edge),
                3 => c.line(x, y, x + 2, y - 2, 1, light),
                _ => c.rect(x + 1, y + 1, 1, 1, edge),
            }
        }
    }
    let (x, y) = match weapon {
        0 => place(9., -10.),
        1 => place(15., -19.),
        _ => place(10., -7.),
    };
    let k = if pulse > 0.55 { 2 } else { 1 };
    c.rect(x - k, y, k * 2 + 1, 1, light);
    c.rect(x, y - k, 1, k * 2 + 1, light);
    c.rect(x, y, 1, 1, WHITE);
}

pub(super) fn draw(
    c: &mut Image,
    id: u8,
    weapon: usize,
    p: &[Color; 14],
    leader: bool,
    action: f32,
    t: f32,
) {
    if !(1..=8).contains(&id) {
        return armament(c, weapon, p, leader, action);
    }
    paint(
        c,
        usize::from(id - 1),
        weapon,
        if leader { 1. } else { 0.76 },
        action,
        t,
    );
    if weapon != 2 {
        c.rect(-2, -1, 4, 4, p[0]);
        c.rect(-1, -1, 3, 3, p[13]);
        c.rect(-1, -1, 3, 1, p[6]);
    }
}

pub(super) fn icon(id: u8, weapon: usize) -> Vec<u8> {
    let mut c = Image::blank(40, 40);
    let weapon = weapon % 3;
    if !(1..=8).contains(&id) {
        for (i, px) in super::weapon(weapon).as_chunks::<4>().0.iter().enumerate() {
            if px[3] != 0 {
                c.rect(
                    4 + (i % 16) as i32 * 2,
                    4 + (i / 16) as i32 * 2,
                    2,
                    2,
                    Color::from_be_bytes([0, px[0], px[1], px[2]]),
                );
            }
        }
    } else {
        let (x, y, scale) = [(13, 20, 1.32), (11, 28, 1.26), (14, 20, 1.38)][weapon];
        c.location(x, y, 0, 5);
        paint(&mut c, usize::from(id - 1), weapon, scale, 0., 0.34);
    }
    c.rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_weapon_has_a_distinct_icon_with_a_clear_border() {
        let mut icons = std::collections::HashSet::new();
        for id in 0..=8 {
            for kind in 0..3 {
                let data = icon(id, kind);
                assert_eq!(data.len(), 40 * 40 * 4);
                assert!(data.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
                for (i, p) in data.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 40, 0 | 39) || matches!(i / 40, 0 | 39) {
                        assert_eq!(p[3], 0, "clipped icon {id}/{kind}");
                    }
                }
                assert!(icons.insert(data));
            }
        }
    }

    #[test]
    fn highlights_travel_on_all_equipment() {
        for id in 1..=8 {
            for kind in 0..3 {
                for hero in [true, false] {
                    let frame = |t| {
                        let mut c = Image::blank(80, 80);
                        c.location(40, 40, 0, if hero { 6 } else { 5 });
                        draw(&mut c, id, kind, &PALETTES[0], hero, 0., t);
                        c.rgba
                    };
                    assert_ne!(frame(0.), frame(0.7));
                }
            }
        }
    }
}
