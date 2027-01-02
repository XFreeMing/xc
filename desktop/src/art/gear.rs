//! The catalog, the weapons in hand and the echoes in a volley share these
//! silhouettes. Their origin is the grip, with the tip pointing straight up.
use super::*;
#[path = "gadgets.rs"]
mod gadgets;
use crate::armory::weapon as spec;
use std::f32::consts::{PI, TAU};

const INK: Color = 0x1c122d;
const STEEL: Color = 0x637da4;
const ICE: Color = 0xadeaff;
const LIGHT: Color = 0xfffee5;
const GOLD: Color = 0xffc447;
const BRASS: Color = 0xab5729;
const RED: Color = 0xef333e;
const JADE: Color = 0x46df9a;
const GRIP: (i32, i32) = (20, 29);
pub(super) const RAINBOW: [Color; 6] = [0xff305c, 0xff972b, 0xffeb6c, 0x3befa8, 0x4be6ff, 0xb578ff];

// The first 144 entries have individually painted props and effects. New
// entries share the pattern's silhouette, with a matching gem and trail.
pub(super) const GENERATED: u8 = crate::armory::FIRST_RELIC;

pub(super) fn iridescent(id: u8, element: Color) -> Color {
    // Space adjacent catalog entries around the spectrum by ~137 degrees.
    let phase = usize::from(id) * 109 % (48 * RAINBOW.len());
    let i = phase / 48;
    let a = (phase % 48 * 256 / 48) as i32;
    mix(
        element,
        mix(RAINBOW[i], RAINBOW[(i + 1) % RAINBOW.len()], a),
        112,
    )
}

pub(super) fn trail_color(id: u8) -> Color {
    let element = spec(id).color;
    if id >= GENERATED {
        iridescent(id, element)
    } else {
        element
    }
}

fn rod(c: &mut Image, y: i32, edge: Color) {
    c.rect(-2, y, 5, 7 - y, INK);
    c.rect(-1, y, 3, 7 - y, BRASS);
    c.rect(-1, y, 1, 7 - y, GOLD);
    for j in [-6, -3, 0, 3] {
        c.rect(-1, j, 3, 1, edge);
    }
    c.rect(-2, 5, 5, 2, GOLD);
    c.rect(-1, 5, 2, 1, LIGHT);
}

fn bead(c: &mut Image, x: i32, y: i32, r: i32, col: Color) {
    c.oval(x, y, r, r, INK);
    c.oval(x, y, r - 1, r - 1, mix(col, INK, 104));
    c.oval(x, y - 1, r - 1, r - 2, col);
    c.rect(x - r / 2, y - r / 2, 1 + r / 3, 1 + r / 4, LIGHT);
}

pub(super) fn star(c: &mut Image, x: i32, y: i32, r: i32, col: Color) {
    for j in -r..=r {
        let w = (r - j.abs()).pow(2) / r.max(1);
        c.rect(x - w, y + j, 2 * w + 1, 1, col);
    }
    c.rect(x - r / 2, y, r + 1, 1, LIGHT);
    c.rect(x, y - r / 2, 1, r + 1, LIGHT);
}

fn point(c: &mut Image, x: i32, y: i32, h: i32, w: i32, col: Color) {
    for i in 0..h {
        let r = (h - i).min((i + 1) / 2).min(w);
        c.rect(x - r, y + i, 2 * r + 1, 1, STEEL);
        c.rect(x, y + i, r + 1, 1, col);
        c.rect(x + r, y + i, 1, 1, LIGHT);
    }
}

fn iron(c: &mut Image, id: u8, col: Color) {
    rod(c, -19, col);
    match id {
        0 | 36 => {
            for i in 0_i32..21 {
                let x = -i * i / 66;
                let w = (21 - i).min(if id == 0 { 5 + i / 6 } else { 10 });
                c.rect(x - 2, -6 - i, w, 1, STEEL);
                c.rect(x - 1, -6 - i, w - 2, 1, if id == 0 { ICE } else { col });
                c.rect(x + w - 3, -6 - i, 1, 1, LIGHT);
                if id == 36 && i % 4 == 1 {
                    c.rect(x - 2, -6 - i, 3, 1, GOLD);
                }
            }
            c.rect(-5, -6, 12, 3, GOLD);
            c.rect(-4, -6, 9, 1, LIGHT);
            bead(c, 0, -5, 3, col);
        }
        1 | 2 | 7 | 12 | 14 | 29 => {
            if matches!(id, 1 | 14) {
                for i in 0..5 {
                    c.line(
                        i - 3,
                        -16,
                        i * 2 - 8,
                        -9 + i % 2 * 3,
                        2,
                        if i % 2 == 0 { RED } else { col },
                    );
                }
            }
            if id == 2 || id == 12 {
                for s in [1, -1] {
                    if id == 2 && s < 0 {
                        continue;
                    }
                    for i in -7_i32..=7 {
                        let x = s * (6 - i * i / 11);
                        c.rect(x - 1, -17 + i, 3, 1, ICE);
                        c.rect(x + s, -17 + i, 1, 1, LIGHT);
                    }
                    c.line(0, -17, 6 * s, -17, 2, GOLD);
                }
            }
            if id == 7 || id == 29 {
                for s in [-1, 1] {
                    c.line(0, -9, 6 * s, -14, 2, col);
                    c.line(6 * s, -14, 6 * s, -22, 2, STEEL);
                    point(c, 6 * s, -25, 6, if id == 29 { 2 } else { 1 }, col);
                    if id == 29 {
                        c.line(6 * s, -21, 3 * s, -18, 1, LIGHT);
                    }
                }
            }
            let h = if id == 14 { 17 } else { 12 };
            point(
                c,
                0,
                -27,
                h,
                if id == 14 { 4 } else { 3 },
                if id == 1 { ICE } else { col },
            );
            bead(c, 0, -27 + h, 2, GOLD);
        }
        3 | 45 => {
            point(c, 0, -27, 23, 3, if id == 3 { ICE } else { col });
            for s in [-1, 1] {
                for i in 0..if id == 45 { 3 } else { 1 } {
                    c.line(
                        0,
                        -5,
                        s * (7 + i),
                        -7 - i * 3,
                        2,
                        if i == 1 { col } else { GOLD },
                    );
                    c.line(s * 3, -7 - i, s * (7 + i), -8 - i * 3, 1, LIGHT);
                }
            }
            c.rect(0, -22, 1, 14, LIGHT);
            bead(c, 0, -6, 3, col);
        }
        4 | 5 => {
            for s in [-1, 1] {
                if id == 4 && s < 0 {
                    continue;
                }
                for j in -9_i32..=9 {
                    let a = (j.abs() - 4).max(0);
                    let x = 12 - j * j / 20;
                    c.line(
                        s * a,
                        -16 + j,
                        s * x,
                        -16 + j,
                        1,
                        if j % 6 == 0 { col } else { STEEL },
                    );
                    c.rect(s * x - 1, -16 + j, 3, 1, ICE);
                    c.rect(s * (x + 1), -16 + j, 1, 1, LIGHT);
                }
            }
            c.rect(-2, -23, 5, 13, GOLD);
            bead(c, 0, -17, 3, col);
        }
        6 => {
            c.line(0, -9, 0, -24, 3, ICE);
            c.line(1, -24, 6, -24, 3, ICE);
            c.line(6, -24, 9, -20, 2, LIGHT);
            c.line(9, -20, 8, -17, 1, LIGHT);
            for j in -6_i32..=6 {
                c.rect(8 - j * j / 7, -1 + j, 2, 1, col);
            }
            c.rect(-2, -7, 9, 2, GOLD);
        }
        8 | 17 => {
            for i in 0..8 {
                let x = round((i as f32 * 0.73).sin() * 5.);
                bead(c, x, -6 - i * 2, 2, if i % 2 == 1 { col } else { GOLD });
            }
            if id == 17 {
                for i in 0..8 {
                    let (dy, dx) = (i as f32 * PI / 4.).sin_cos();
                    c.line(-4, -19, -4 + round(dx * 9.), -19 + round(dy * 9.), 2, LIGHT);
                }
                bead(c, -4, -19, 7, STEEL);
                bead(c, -4, -19, 4, col);
            } else {
                c.line(-4, -20, -2, -26, 2, LIGHT);
            }
        }
        9 | 13 | 15 | 42 => {
            let color = match id {
                9 => GOLD,
                13 => JADE,
                15 => 0xbe623b,
                _ => RED,
            };
            for i in 0..23 {
                let w = match id {
                    9 => 2 + i % 3 / 2,
                    13 => 1,
                    15 => 3 + i / 9,
                    _ => 3,
                };
                c.rect(-w, -4 - i, 2 * w + 1, 1, color);
                c.rect(-w, -4 - i, 2, 1, mix(color, INK, 126));
                c.rect(w - 1, -4 - i, 1, 1, LIGHT);
                if i % 5 == 0 || id == 42 && i > 16 {
                    c.rect(
                        -w - 1,
                        -4 - i,
                        2 * w + 3,
                        1,
                        if id == 9 { col } else { GOLD },
                    );
                }
                if id == 15 && i % 5 == 1 {
                    c.rect(-w - 2, -4 - i, 2, 2, ICE);
                    c.rect(w, -4 - i, 2, 2, ICE);
                }
            }
            if id == 42 {
                for i in 0..3 {
                    c.line(-5, -6 - i * 6, 5, -10 - i * 6, 2, GOLD);
                }
                bead(c, 0, -23, 3, col);
            }
        }
        10 => {
            c.rect(-10, -22, 21, 11, STEEL);
            c.rect(-9, -21, 18, 2, ICE);
            for s in [-1, 1] {
                c.rect(9 * s - 2, -24, 5, 15, GOLD);
                c.rect(9 * s - 1, -23, 2, 11, LIGHT);
            }
            bead(c, 0, -17, 4, col);
        }
        11 => {
            c.rect(-8, -12, 17, 8, col);
            for j in -1_i32..=1 {
                let x = j * 7;
                c.line(x, -12, x + 2, -22 + j.abs() * 3, 3, ICE);
                c.line(x + 2, -22 + j.abs() * 3, x + 5, -26 + j.abs() * 3, 2, LIGHT);
                bead(c, x, -11, 3, GOLD);
            }
        }
        16 => {
            c.rect(-3, -25, 6, 21, STEEL);
            c.rect(-3, -24, 2, 20, ICE);
            c.rect(-3, -20, 6, 3, col);
            c.rect(-1, -14, 13, 4, BRASS);
            c.rect(8, -15, 4, 6, GOLD);
            bead(c, 0, -12, 3, col);
        }
        _ => unreachable!(),
    }
}

fn inventions(c: &mut Image, id: u8, col: Color) {
    match id {
        18..=20 => {
            rod(c, -13, col);
            for s in [-1, 1] {
                if id == 20 {
                    c.line(0, -6, 8 * s, -17, 3, GOLD);
                    c.line(8 * s, -17, 0, -21, 1, LIGHT);
                    bead(c, 8 * s, -17, 2, col);
                } else {
                    for i in 0..14 {
                        let y = -17 + i * i / 22;
                        c.rect(s * i, y, 2, 3, if i % 4 == 0 { GOLD } else { col });
                        c.rect(s * i, y, 2, 1, LIGHT);
                    }
                    c.line(13 * s, -10, 0, 2, 1, ICE);
                    c.line(
                        3 * s,
                        -16,
                        10 * s,
                        -21,
                        2,
                        if id == 18 { JADE } else { RED },
                    );
                }
            }
            if id == 20 {
                bead(c, 0, -21, 5, GOLD);
                c.rect(-3, -20, 7, 2, INK);
            } else {
                if id == 19 {
                    c.rect(-3, -13, 7, 12, RED);
                    bead(c, 0, -8, 3, GOLD);
                }
                c.rect(0, -24, 1, 25, LIGHT);
                point(c, 0, -27, 7, 3, ICE);
            }
        }
        21 | 33 => {
            for j in 0..4 {
                c.line(
                    -4,
                    -j * 2,
                    5,
                    -j * 2 - 2,
                    2,
                    if j % 2 == 0 { ICE } else { STEEL },
                );
            }
            let fill = if id == 21 { RED } else { col };
            for i in 0..4 {
                let x = i * 5 - 8;
                let y = -22 + (i * 2 - 3_i32).abs();
                c.rect(x - 1, y, 5, -8 - y, fill);
                c.rect(x, y, 4, 2, LIGHT);
                c.rect(x + 2, y + 2, 2, -10 - y, mix(fill, INK, 86));
                if id == 33 {
                    c.rect(x, y + 4, 3, 3, GOLD);
                }
            }
            c.rect(-8, -14, 17, 7, fill);
            bead(c, -9, -13, 4, fill);
            c.rect(-7, -8, 15, 3, GOLD);
            if id == 33 {
                star(c, 1, -12, 6, LIGHT);
            }
        }
        22 | 34 => {
            rod(c, -20, col);
            let y = if id == 22 { -3 } else { -11 };
            for j in -90_i32..=90 {
                let a = j as f32 * if id == 22 { 0.0102 } else { 0.016 };
                let (dy, dx) = (a.cos(), a.sin());
                let r = if id == 22 { 19. } else { 15. };
                let h = if id == 22 { 19. } else { 10. };
                let x = round(dx * r);
                let top = y - round(dy * h);
                let stripe = if ((j + 90) / 20) % 2 == 0 {
                    col
                } else {
                    if id == 22 { GOLD } else { 0x6857df }
                };
                c.line(0, y, x, top, 1, stripe);
                c.rect(x, top, 1, 2, LIGHT);
            }
            for i in -4..=4 {
                let a = i as f32 * if id == 22 { 0.21 } else { 0.34 };
                c.line(
                    0,
                    y,
                    round(a.sin() * 14.),
                    y - round(a.cos() * if id == 22 { 17. } else { 9. }),
                    1,
                    BRASS,
                );
            }
            if id == 34 {
                star(c, 0, -22, 5, GOLD);
            }
        }
        23 => {
            c.rect(-3, -26, 7, 32, JADE);
            c.rect(-3, -26, 2, 32, 0x127f77);
            c.rect(2, -26, 1, 32, LIGHT);
            for y in [-26, -21, -3, 4] {
                c.rect(-3, y, 7, 2, GOLD);
            }
            for i in 0..5 {
                c.rect(-1, -19 + i * 3, 2, 2, INK);
            }
            c.line(2, -20, 8, -17, 1, GOLD);
            c.line(8, -17, 8, -8, 3, RED);
            bead(c, 8, -17, 2, col);
        }
        24 => {
            rod(c, -22, RED);
            for j in 0..3 {
                bead(c, 0, -7 - j * 8, 5, RED);
            }
            c.line(-3, -21, -3, -7, 1, GOLD);
            c.rect(-1, -28, 2, 2, BRASS);
        }
        25 | 35 | 41 => {
            c.rect(-4, -5, 5, 12, BRASS);
            c.rect(-6, -16, 13, 15, col);
            c.rect(-5, -13, 10, 10, STEEL);
            c.rect(-5, -13, 2, 9, ICE);
            if id == 35 {
                for (i, &rgb) in RAINBOW.iter().enumerate() {
                    let x = i as i32 * 3 - 8;
                    c.rect(x, -23, 3, 16, INK);
                    c.rect(x, -23, 2, 15, rgb);
                    c.rect(x, -22, 2, 1, LIGHT);
                }
                c.rect(-8, -10, 17, 2, GOLD);
            } else if id == 25 {
                bead(c, -7, -14, 5, ICE);
                c.rect(-4, -20, 9, 6, GOLD);
                for (x, y, r) in [(1, -24, 3), (8, -21, 2), (-6, -25, 2)] {
                    bead(c, x, y, r, ICE);
                }
            } else {
                for s in [-1, 1] {
                    c.line(s * 4, -12, s * 11, -23, 3, GOLD);
                    c.line(s * 3, -12, s * 8, -7, 2, RED);
                    c.rect(s * 4, -14, 2, 3, LIGHT);
                }
                c.rect(-6, -24, 13, 7, INK);
                c.rect(-6, -24, 13, 2, GOLD);
                c.rect(-5, -18, 11, 2, GOLD);
            }
            bead(c, 1, -5, 4, col);
        }
        26 | 28 | 40 | 46 => {
            let r = if id == 46 { 8 } else { 11 };
            bead(c, 0, -10, r, col);
            if id == 28 {
                c.oval(0, -12, 10, 8, RED);
                c.oval(0, -13, 9, 6, LIGHT);
                for s in [-1, 1] {
                    c.line(s * 12, -25, s * 4, -14, 2, BRASS);
                    bead(c, s * 4, -14, 2, GOLD);
                }
            } else if id == 40 {
                for y in 0..13 {
                    c.rect(
                        -12 + y,
                        -10 + y,
                        25 - 2 * y,
                        1,
                        if y % 4 == 0 { GOLD } else { col },
                    );
                }
                c.oval(0, -10, 13, 4, STEEL);
                bead(c, 0, -12, 5, GOLD);
            } else if id == 46 {
                for j in 0..180 {
                    let (dy, dx) = (j as f32 * TAU / 180.).sin_cos();
                    for s in [-1, 1] {
                        let x = round(dx * 12. + dy * 2.);
                        let y = round(dy * 5. - dx * 8.);
                        c.rect(s * x, -10 + y, 2, 1, if s == 1 { GOLD } else { ICE });
                    }
                }
                star(c, 0, -10, 6, LIGHT);
            } else {
                c.oval(0, -10, 8, 8, INK);
                c.oval(0, -10, 6, 6, ICE);
                c.oval(0, -10, 4, 4, INK);
                c.line(-9, -17, -3, -21, 2, LIGHT);
                c.line(9, -3, 3, 1, 2, GOLD);
            }
        }
        27 => {
            rod(c, -17, col);
            bead(c, 0, -16, 9, col);
            star(c, 0, -16, 13, GOLD);
            star(c, 0, -16, 8, LIGHT);
        }
        30 => {
            rod(c, -13, RED);
            c.rect(-4, -13, 9, 10, RED);
            c.rect(-4, -13, 9, 3, GOLD);
            for j in 0..15 {
                let r = (14 - j).min(5);
                let x = (j - 8_i32).max(0);
                c.rect(
                    x - r,
                    -13 - j,
                    2 * r + 1,
                    1,
                    [ICE, GOLD, RED][(j / 5) as usize],
                );
                c.rect(x - r, -13 - j, 1, 1, LIGHT);
            }
        }
        31 => {
            c.rect(-3, -17, 7, 20, LIGHT);
            for i in -1..=1 {
                c.line(
                    -1,
                    -14,
                    i * 7,
                    -26 + i.abs() * 2,
                    4,
                    if i == 0 { 0x218f62 } else { JADE },
                );
            }
            for s in [-1, 1] {
                c.line(s * 2, -7, s * 6, 1, 2, RED);
                c.line(s, 2, s, 6, 2, GOLD);
            }
            c.rect(-3, -11, 7, 3, col);
        }
        32 => {
            bead(c, 0, -10, 8, GOLD);
            for s in [-1, 1] {
                for i in -12_i32..=12 {
                    let x = 10 - i * i / 15;
                    c.rect(s * x - 2, -10 + i, 4, 1, col);
                    c.rect(s * (x + 2), -10 + i, 1, 1, LIGHT);
                }
            }
            star(c, 0, -10, 11, LIGHT);
        }
        _ => unreachable!(),
    }
}

fn relic(c: &mut Image, id: u8, col: Color) {
    match id {
        37 => {
            c.line(0, -19, 2, -25, 2, GOLD);
            c.line(2, -25, 7, -25, 2, GOLD);
            star(c, 7, -25, 4, RED);
            c.rect(-3, -23, 7, 5, BRASS);
            bead(c, 0, -10, 12, 0x423470);
            c.oval(0, -9, 9, 9, GOLD);
            c.oval(0, -10, 8, 7, 0xffdb58);
            for s in [-1, 1] {
                c.rect(s * 3 - 1, -13, 2, 4, INK);
                c.rect(s * 6 - 1, -9, 3, 2, RED);
                c.line(0, -5, 4 * s, -7, 2, INK);
            }
        }
        38 => {
            rod(c, -26, GOLD);
            for s in [-1, 1] {
                c.line(0, -7, 6 * s, -2, 3, RED);
                c.line(0, -16, s * 7, -11, 3, col);
            }
            c.oval(0, -15, 6, 10, BRASS);
            c.oval(-1, -16, 5, 9, 0xff9340);
            c.oval(0, -20, 5, 5, GOLD);
            bead(c, 2, -21, 3, LIGHT);
            c.rect(2, -22, 2, 2, INK);
            for i in 0..3 {
                c.line(-4, -17 + i * 3, 3, -14 + i * 3, 2, BRASS);
            }
        }
        39 => {
            c.oval(0, -22, 6, 4, col);
            c.oval(0, -22, 4, 2, INK);
            c.oval(0, -14, 11, 8, 0x5864d1);
            c.rect(-11, -16, 23, 18, 0x4748ad);
            c.rect(-9, -8, 19, 9, col);
            bead(c, 0, -9, 9, 0xac74ff);
            c.oval(0, -9, 6, 6, INK);
            for s in [-1, 1] {
                c.rect(s * 10, -13, 2, 6, GOLD);
                c.line(0, -9 + s * 6, s * 11, -9 + s * 2, 1, LIGHT);
            }
        }
        43 => {
            c.rect(-11, -23, 23, 25, LIGHT);
            c.oval(4, -17, 3, 3, RED);
            for i in -10_i32..=10 {
                let h = 13 - (i + 4).abs().min((i - 7).abs() + 3) * 2;
                c.rect(i, -2 - h, 1, h, STEEL);
                c.rect(i, -1 - h / 2, 1, h / 2, INK);
            }
            for s in [-1, 1] {
                c.rect(s * 11 - 2, -25, 5, 30, BRASS);
                c.rect(s * 11 - 1, -24, 2, 28, GOLD);
                c.rect(s * 11 - 2, -21, 5, 3, col);
            }
        }
        44 => {
            for s in [-1, 1] {
                c.rect(-10, -11 + s * 13, 21, 4, GOLD);
                c.rect(-9, -10 + s * 13, 19, 1, LIGHT);
                c.rect(s * 9, -21, 2, 23, BRASS);
                for i in 0..11 {
                    let w = (i * 4 / 5).max(1);
                    c.rect(-w, -10 + s * i, 2 * w + 1, 1, col);
                    c.rect(-w, -10 + s * i, 1, 1, LIGHT);
                    if i > 6 {
                        c.rect(2 - i / 2, -10 + s * i, i - 4, 1, GOLD);
                    }
                }
            }
            c.rect(0, -18, 1, 16, LIGHT);
        }
        47 => {
            c.rect(-8, -23, 17, 28, LIGHT);
            c.rect(-8, -23, 4, 28, 0xe3b8ac);
            c.rect(-8, -14, 17, 17, col);
            c.rect(-8, -14, 4, 17, 0x424386);
            c.rect(-8, 0, 17, 5, 0xff7b8a);
            c.rect(-8, 0, 4, 5, 0xb93657);
            star(c, 2, -7, 6, LIGHT);
        }
        _ => unreachable!(),
    }
}

fn sprite(id: u8, finish: u8) -> &'static Image {
    // Keep a lazy, bounded set of finished sprites. No allocations per echo.
    const COUNT: usize = crate::armory::WEAPONS.len();
    static CACHE: [OnceLock<Image>; COUNT * 9] = [const { OnceLock::new() }; COUNT * 9];
    let id = if id as usize >= COUNT { 0 } else { id };
    let finish = if finish > 8 { 0 } else { finish };
    CACHE[id as usize * 9 + finish as usize].get_or_init(|| build(id, finish))
}
fn build(id: u8, finish: u8) -> Image {
    let mut c = Image::blank(40, 40);
    c.location(GRIP.0, GRIP.1, 0, 5);
    let col = spec(id).color;
    match id {
        0..=17 | 29 | 36 | 42 | 45 => iron(&mut c, id, col),
        18..=35 | 40 | 41 | 46 => inventions(&mut c, id, col),
        37..=47 => relic(&mut c, id, col),
        crate::armory::FIRST_RELIC.. => uniforms::weapon(&mut c, id - crate::armory::FIRST_RELIC),
        _ => gadgets::draw(&mut c, id, col),
    }
    if let Some(&[shade, body, edge, light, inlay, gold]) =
        arsenal::DYES.get(finish.wrapping_sub(1) as usize)
    {
        // The profession tools add a five-color enamel ramp to the common
        // metal palette. Keep the black silhouette and speculars intact.
        let enamel = id
            .checked_sub(crate::armory::FIRST_RELIC)
            .map(|role| crate::armory::outfit(role).colors);
        for px in c.rgba.as_chunks_mut::<4>().0 {
            if px[3] == 0 {
                continue;
            }
            let color = Color::from_be_bytes([0, px[0], px[1], px[2]]);
            let dye = match color {
                INK | 0xffffff => continue,
                STEEL => shade,
                BRASS => body,
                ICE => edge,
                LIGHT => light,
                GOLD => gold,
                v if v == col => inlay,
                _ => {
                    if let Some(i) = enamel.and_then(|ramp| ramp.iter().position(|&v| v == color)) {
                        [shade, body, edge, gold, light][i]
                    } else {
                        // Nonmetal props (basketballs, books, etc.) keep the
                        // contrast of their original markings below the glaze.
                        mix(color, body, 82)
                    }
                }
            };
            px[..3].copy_from_slice(&dye.to_be_bytes()[1..]);
        }
    }
    c
}

// Inverse sample around the grip. Draw the outline in target pixels so the
// smallest soldiers still have a readable silhouette over the landscape.
fn paint(c: &mut Image, sprite: &Image, at: (i32, i32), angle: f32, scale: f32) {
    let (sin, cos) = angle.sin_cos();
    let sample = |x: i32, y: i32| {
        let i = 20 + round((x as f32 * cos + y as f32 * sin) / scale);
        let j = 19 + round((y as f32 * cos - x as f32 * sin) / scale);
        if (0..40).contains(&i) && (0..40).contains(&j) {
            sprite.sample(i, j)
        } else {
            0
        }
    };
    let n = round(25. * scale);
    for y in -n..=n {
        for x in -n..=n {
            let col = sample(x, y);
            if col == 0 {
                continue;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if sample(x + dx, y + dy) == 0 {
                    c.rect(at.0 + x + dx, at.1 + y + dy, 1, 1, INK);
                }
            }
            c.rect(at.0 + x, at.1 + y, 1, 1, col);
        }
    }
}

// Hold the painted grip at (0, 0). Unlike an icon or a flying echo, this
// rotation must not have a second, rounded translation from the blade centre.
fn in_hand(c: &mut Image, source: &Image, angle: f32, scale: f32) {
    let (sin, cos) = angle.sin_cos();
    let (sin, cos) = (sin / scale, cos / scale);
    // The furthest cell of the 40×40 sprite from its grip (20, 29) is
    // 35.3 pixels away. Keep one empty cell all around for the outline.
    const R: i32 = 37;
    const SIDE: usize = (2 * R + 1) as usize;
    let mut pixels = [[0; SIDE]; SIDE];
    let n = round(36. * scale);
    for y in -n..=n {
        for x in -n..=n {
            let u = GRIP.0 as f32 + x as f32 * cos + y as f32 * sin;
            let v = GRIP.1 as f32 + y as f32 * cos - x as f32 * sin;
            if !(-1.0..40.).contains(&u) || !(-1.0..40.).contains(&v) {
                continue;
            }
            pixels[(y + R) as usize][(x + R) as usize] = coverage(source, u, v);
        }
    }
    for y in -n..=n {
        for x in -n..=n {
            let (i, j) = ((x + R) as usize, (y + R) as usize);
            let color = pixels[j][i];
            if color == 0 {
                continue;
            }
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if pixels[(y + R + dy) as usize][(x + R + dx) as usize] == 0 {
                    c.rect(x + dx, y + dy, 1, 1, INK);
                }
            }
            c.rect(x, y, 1, 1, color);
        }
    }
}

// Use bilinear coverage only for the silhouette. A single nearest sample can
// erase the whole bowstring. Keep the closest painted colour for crisp inlays.
fn coverage(source: &Image, u: f32, v: f32) -> Color {
    let (x, y) = (u.floor() as i32, v.floor() as i32);
    let (du, dv) = (round(16. * (u - x as f32)), round(16. * (v - y as f32)));
    let (mut color, mut sum, mut best) = (0, 0, 0);
    for (j, wy) in [(y, 16 - dv), (y + 1, dv)] {
        for (i, wx) in [(x, 16 - du), (x + 1, du)] {
            if !(0..40).contains(&i) || !(0..40).contains(&j) {
                continue;
            }
            let pixel = source.sample(i, j);
            if pixel == 0 {
                continue;
            }
            let w = wx * wy;
            if w > best {
                color = pixel;
                best = w;
            }
            sum += w;
        }
    }
    // About a third of a cell keeps fine diagonal lines at 4/5 scale.
    if sum < 88 { 0 } else { color }
}

// The unadorned sprite is shared across students. Add the owner's light
// *after* fetching it so saved dyes and the sprite cache stay independent.
fn gleam(
    c: &mut Image,
    tier: usize,
    (x, y): (i32, i32),
    scale: f32,
    phase: f32,
    draw_weapon: impl FnOnce(&mut Image),
) {
    use crate::armory::COLORS;
    if tier == 0 || scale < 0.19 {
        return draw_weapon(c);
    }
    let tier = tier.min(COLORS.len() - 1);
    let hue = COLORS[tier];
    let wave = (phase * 3.6).sin();
    let angle = PI * 1.25 + wave * 0.26;
    let point = |a: f32, r: f32| {
        (
            x + round(a.cos() * r * scale),
            y + round(a.sin() * r * scale),
        )
    };
    c.light((x, y), round(19. * scale), hue, 0.43 + tier as f32 * 0.09);
    // Two opposing comets grow from sparks into sweeping gold arcs.
    let count = if tier == 1 { 1 } else { 2 };
    let span = [0., 0., 0.28, 0.87, 1.48, 2.37][tier];
    for side in 0..count {
        let head = angle + side as f32 * PI;
        for i in 0..round(span * 12.) {
            let a = head - i as f32 / 12.;
            let k = (head - a) / span;
            let radius = 16. + 2. * k;
            let (u, v) = point(a, radius);
            let (p, q) = point(a - 1. / 12., radius);
            let width = 1 + i32::from(tier >= 3 && k < 0.52 && scale > 0.64);
            c.line(u, v, p, q, width, mix(hue, INK, round(152. * k)));
            if tier == 5 && i % 4 == 2 {
                let (u, v) = point(a, 13.);
                c.rect(u, v, 1, 1, LIGHT);
            }
        }
    }
    draw_weapon(c);
    for side in 0..count {
        let a = angle + side as f32 * PI;
        let (u, v) = point(a, 16.);
        let size = 2.4 + tier as f32 * 0.52 - side as f32 + wave * 0.65;
        star(c, u, v, round(size * scale).max(1), hue);
        if tier >= 4 {
            let (u, v) = point(a - 0.52, 16.);
            star(c, u, v, round(scale * 1.6), hue);
        }
        if tier == 5 {
            let (u, v) = point(a + PI / 2., 16.);
            star(c, u, v, round(scale * 2.8), GOLD);
        }
    }
}

pub fn mastery_icon(id: u8, tier: usize) -> Vec<u8> {
    coated_icon(id, tier, 0)
}

pub fn coated_icon(id: u8, tier: usize, finish: u8) -> Vec<u8> {
    let id = if id < crate::armory::WEAPONS.len() as u8 {
        id
    } else {
        0
    };
    let mut c = Image::blank(40, 40);
    let family = spec(id).pattern.family();
    let tilt: f32 = match id {
        crate::armory::FIRST_RELIC.. => 0.36,
        26 | 28 | 37 | 39 | 40 | 43 | 44 | 46 => 0.,
        18 | 19 | 22 | 34 => 0.33,
        48.. if matches!(family, 1..=6) && id != 140 => 0.88,
        48.. if matches!(family, 7..=8) => 0.42,
        48.. if !matches!(id, 56 | 72 | 90 | 109 | 127 | 128 | 134 | 135 | 137 | 142) => 0.,
        _ => 0.65,
    };
    let source = sprite(id, finish);
    // Center the *visible* rotated outline, not the grip.
    let (sin, cos) = tilt.sin_cos();
    let (mut left, mut top, mut right, mut bottom) = (40f32, 40f32, -40f32, -40f32);
    for (n, px) in source.rgba.as_chunks::<4>().0.iter().enumerate() {
        if px[3] == 0 {
            continue;
        }
        let (x, y) = ((n % 40) as f32 - 20., (n / 40) as f32 - 19.);
        let (x, y) = (x * cos - y * sin, x * sin + y * cos);
        left = left.min(x);
        right = right.max(x);
        top = top.min(y);
        bottom = bottom.max(y);
    }
    let k = (33. / (right - left).max(bottom - top)).min(1.55);
    let center = (
        round(19.5 - (left + right) * k / 2.),
        round(19.5 - (top + bottom) * k / 2.),
    );
    gleam(&mut c, tier, (20, 20), 1., 0., |c| {
        paint(c, source, center, tilt, k)
    });
    c.rgba
}

pub(super) fn held(
    c: &mut Image,
    kit: Loadout,
    finish: u8,
    leader: bool,
    action: f32,
    t: f32,
    wrist: Option<f32>,
) {
    let id = kit.weapon;
    // Career figures already use a 5/5 or 4/5 canvas. Render their weapons
    // directly at that final resolution, including the one-pixel outline.
    let fifths = c.fifths;
    let bespoke = id >= crate::armory::FIRST_RELIC && wrist.is_some();
    let size = if bespoke {
        c.fifths = 5;
        fifths.min(5) as f32 / 5.
    } else if leader {
        0.97
    } else {
        0.67
    };
    let a = match id {
        crate::armory::FIRST_RELIC.. => {
            0.36 + action
                * if spec(id).pattern.family() == 0 {
                    1.03
                } else {
                    0.83
                }
        }
        48.. if matches!(spec(id).pattern.family(), 1..=8) => 1.35 + action * 0.15,
        48.. if matches!(spec(id).pattern.family(), 10..=13) => 0.12 + action * 0.14,
        18 | 19 | 20 | 21 | 25 | 33 | 35 | 41 => 1.38 - action * 0.32,
        26 | 28 | 37 | 39 | 40 | 43 | 44 | 46 => 0.32 + action * 0.36,
        _ => 0.56 + action * 0.94,
    };
    let a = wrist.map_or(a, |target| {
        if id >= crate::armory::FIRST_RELIC || spec(id).pattern.family() == 0 {
            target
        } else {
            a * 0.45 + target * 0.55
        }
    });
    let (sin, cos) = a.sin_cos();
    let at = (round(10. * size * sin), -round(10. * size * cos));
    gleam(c, kit.tier, at, size * 0.76, t, |c| {
        let source = sprite(id, finish);
        if bespoke {
            in_hand(c, source, a, size)
        } else {
            paint(c, source, at, a, size)
        }
    });
    if finish != 0 || kit.tier >= 3 {
        let d = (t * 0.71 + id as f32 * 0.11).fract();
        let r = round(2.6 * (1. - (2. * d - 1.).abs()));
        if r > 0 {
            star(
                c,
                round((11. + d * 13.) * size * sin),
                -round((11. + d * 13.) * size * cos),
                r,
                spec(id).color,
            );
        }
    }
    c.fifths = fifths;
}

pub(super) fn echo(c: &mut Image, id: u8, at: (i32, i32), angle: f32, scale: f32) {
    paint(c, sprite(id, 0), at, angle, scale);
}

pub(super) fn projection(c: &mut Image, kit: Loadout, at: (i32, i32), angle: f32, scale: f32) {
    gleam(c, kit.tier, at, scale, angle, |c| {
        echo(c, kit.weapon, at, angle, scale)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn career_weapons_turn_at_the_palm_and_keep_their_painted_pixels() {
        for role in 0..crate::armory::ROLES.len() as u8 {
            let kit = Loadout::new(crate::armory::signature_weapon(role), role);
            let source = sprite(kit.weapon, 0);
            let mut palette = std::collections::HashSet::from([INK]);
            let mut reach = 0_f32;
            for y in 0..40 {
                for x in 0..40 {
                    let pixel = source.sample(x, y);
                    if pixel != 0 {
                        palette.insert(pixel);
                        reach = reach.max(((x - GRIP.0) as f32).hypot((y - GRIP.1) as f32));
                    }
                }
            }
            for fifths in [4, 5] {
                for degrees in [-8_f32, 0., 17., 45., 71., 90., 107.] {
                    let [left, right] = [0, 1].map(|team| {
                        let mut c = Image::blank(80, 80);
                        c.location(40, 40, team, fifths);
                        held(
                            &mut c,
                            kit,
                            0,
                            fifths == 5,
                            0.,
                            0.,
                            Some(degrees.to_radians()),
                        );
                        assert_eq!(c.fifths, fifths);
                        c
                    });
                    assert_ne!(left.sample(40, 40), 0, "empty grip {role} at {degrees}°");
                    let mut extent = 0_f32;
                    for y in 0..80 {
                        for x in 0..80 {
                            let col = left.sample(x, y);
                            assert_eq!(col, right.sample(79 - x, y));
                            if col != 0 {
                                assert!(palette.contains(&col), "blurred inlay on {role}");
                                extent = extent.max(((x - 40) as f32).hypot((y - 40) as f32));
                            }
                        }
                    }
                    let expected = reach * fifths as f32 / 5.;
                    // Half a pixel of rounding and one pixel of ink.
                    assert!((extent - expected).abs() <= 1.75, "{role} at {degrees}°");
                }
            }
        }
    }

    #[test]
    fn every_grade_of_every_weapon_has_a_distinct_icon_inside_the_frame() {
        let mut icons = std::collections::HashSet::new();
        for tier in 0..crate::armory::TIERS.len() {
            for id in 0..crate::armory::WEAPONS.len() as u8 {
                let pixels = mastery_icon(id, tier);
                assert_eq!(pixels.len(), 40 * 40 * 4);
                assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
                for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 40, 0 | 39) || matches!(i / 40, 0 | 39) {
                        assert_eq!(p[3], 0, "clipped {id} stage {tier} at {i}");
                    }
                }
                assert!(icons.insert(pixels), "duplicate icon {id} stage {tier}");
            }
        }
    }

    #[test]
    fn every_finish_of_every_weapon_has_a_distinct_icon_inside_the_frame() {
        for id in 0..crate::armory::WEAPONS.len() as u8 {
            let mut seen = std::collections::HashSet::new();
            for finish in 0..=8u8 {
                let pixels = coated_icon(id, 0, finish);
                assert_eq!(pixels.len(), 40 * 40 * 4);
                assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
                for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 40, 0 | 39) || matches!(i / 40, 0 | 39) {
                        assert_eq!(p[3], 0, "clipped {id} finish {finish} at {i}");
                    }
                }
                assert!(seen.insert(pixels), "duplicate {id} finish {finish}");
            }
            assert_eq!(seen.len(), 9, "weapon {id}");
        }
    }
}
