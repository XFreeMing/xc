//! Music, visual arts, craft, public life and sport. Each costume has a
//! moving silhouette behind the wearer and a separate layer over the coat.
use super::*;

const WOOD: Color = 0x6c3433;
const COPPER: Color = 0xcc7842;
const SILVER: Color = 0xc9d5e9;
const DENIM: Color = 0x263251;
const TOMATO: Color = 0xf14e39;
const JADE: Color = 0x39c782;
const MINT: Color = 0x98f8cf;
const BERRY: Color = 0xd23561;
const SKY: Color = 0x5bcaff;
const PAINT: [Color; 6] = [0xfc4267, 0xfd8b37, 0xffde5b, 0x52e087, 0x46ddfc, 0xad89fc];

// Folded ribbons taper from a knot, with the shaded hem following the
// same travelling wave as the upper edge.
fn sash(c: &mut Image, t: f32, root: Pt, reach: i32, drop: i32, width: i32, tint: Color) {
    for n in 0..reach {
        let u = n as f32 / reach as f32;
        let phase = t - u * 6.;
        let x = root.0 - n;
        let y = root.1 + round((drop as f32 + phase.sin() * 3.5) * u);
        let h = (width - round(u * u * width as f32 * 0.65)).max(1);
        let tone = mix(tint, INK, round(72. + 68. * phase.cos()));
        c.rect(x, y - 1, 1, h + 2, INK);
        c.rect(x, y, 1, h, tone);
        c.rect(x, y, 1, 1, mix(tint, LIGHT, 80));
        if h > 3 {
            c.rect(x, y + h - 1, 1, 1, mix(tone, INK, 75));
        }
    }
}

fn coiled(c: &mut Image, p: Pt, r: i32, spin: f32) {
    for i in 0..10 {
        let (sin, cos) = (spin + i as f32 * std::f32::consts::TAU / 10.).sin_cos();
        let x = p.0 + round(r as f32 * cos);
        let y = p.1 + round(r as f32 * sin);
        c.rect(x - 1, y - 1, 3, 3, INK);
        c.rect(x - 1, y - 1, 2, 2, COPPER);
        c.rect(x, y, 1, 1, GOLD);
    }
    for (k, color) in [(0, INK), (1, BRASS), (2, GOLD), (3, WOOD), (4, DENIM)] {
        if r > k {
            c.oval(p.0, p.1, r - k, r - k, color);
        }
    }
    gem(c, p, 2, ICE);
}

fn music_note(c: &mut Image, x: i32, y: i32, col: Color) {
    c.rect(x + 1, y - 7, 1, 8, col);
    line(c, (x + 1, y - 7), (x + 4, y - 5), 1, col);
    c.oval(x, y, 2, 1, col);
    c.rect(x - 1, y - 1, 1, 1, LIGHT);
}

fn paintbrush(c: &mut Image, root: Pt, tip: Pt, col: Color) {
    line(c, root, tip, 4, INK);
    line(c, root, tip, 2, COPPER);
    line(c, tip, (tip.0 - 1, tip.1 - 2), 3, SILVER);
    c.oval(tip.0 - 2, tip.1 - 4, 2, 4, INK);
    c.oval(tip.0 - 2, tip.1 - 4, 1, 3, col);
    c.rect(tip.0 - 3, tip.1 - 7, 1, 3, WHITE);
}

fn plume(c: &mut Image, base: Pt, tip: Pt, width: i32, lit: Color, shadow: Color) {
    let (a, b) = base;
    let (x, y) = tip;
    let p = ((x + a) / 2, (y + b) / 2);
    let side = if x < a { -1 } else { 1 };
    let l = (p.0 + side * width, p.1 + width);
    let r = (p.0 - side * width, p.1 - width);
    poly(c, &[base, l, tip], shadow);
    poly(c, &[base, r, tip], lit);
    path(c, &[base, r, tip, l, base], 1, INK);
    line(c, base, tip, 1, mix(lit, shadow, 100));
}

pub(super) fn back(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [dark, base, lit, accent, glow] = s.colors;
    let pulse = round(1.7 * t.sin());
    match id {
        32 => {
            // Swept tails and a curved piano keyboard on the conductor's cape.
            sash(c, t, (-6, -14), 16, 6, 7, dark);
            for i in 0..16 {
                let x = -12 - i;
                let y = -21 + round((i as f32 * 0.23 - t).sin() * 1.5) - i * i / 22;
                c.rect(x, y, 1, 12, INK);
                c.rect(x, y + 1, 1, 10, lit);
                c.rect(x, y + 3, 1, 7, if i % 3 == 0 { DENIM } else { WHITE });
                if i % 3 == 0 && i != 9 {
                    c.rect(x, y + 2, 1, 5, INK);
                }
                c.rect(x, y + 10, 1, 1, GOLD);
            }
            music_note(c, -25, -33 + pulse, glow);
            music_note(c, -18, -28 - pulse, lit);
        }
        33 => {
            for (idx, col) in [(0, BERRY), (1, SKY), (2, GOLD)] {
                paintbrush(c, (-13, -14), (-25 + idx * 4, -30 - idx * 2 + pulse), col);
            }
            c.rect(-21, -25, 12, 16, INK);
            c.rect(-20, -24, 10, 14, COPPER);
            c.rect(-19, -24, 2, 14, BRASS);
            for y in [-22, -15] {
                c.rect(-20, y, 10, 3, WOOD);
                c.rect(-18, y, 2, 2, GOLD);
            }
            for j in 0..4 {
                let (x, y) = (-27 + j * 3, -13 + round((t + j as f32).sin() * 4.));
                c.oval(x, y, 1, 2, PAINT[j as usize]);
            }
        }
        34 => {
            // A staircase of floating arcade blocks. The chips drift
            // independently rather than remaining part of the jacket.
            for (i, (x, y, r)) in [
                (-24, -33, 4),
                (-18, -27, 3),
                (-22, -18, 5),
                (-15, -13, 3),
                (-25, -8, 2),
            ]
            .into_iter()
            .enumerate()
            {
                let y = y + round((t + i as f32).sin() * 1.7);
                let tone = if i % 2 == 1 { accent } else { glow };
                c.rect(x - r, y - r, r * 2 + 1, r * 2 + 1, INK);
                c.rect(
                    x - r + 1,
                    y - r + 1,
                    r * 2 - 1,
                    r * 2 - 1,
                    mix(tone, INK, 112),
                );
                c.rect(x - r + 1, y - r + 1, r * 2 - 1, r, tone);
                c.rect(x - r + 1, y - r + 1, 2, 2, WHITE);
                if r > 3 {
                    c.rect(x - 2, y, 5, 1, base);
                    c.rect(x, y - 2, 1, 5, base);
                }
            }
            sash(c, t, (-5, -21), 11, -2, 5, accent);
        }
        35 => {
            // A measuring tape and loose bolts of brocade.
            for (x, y, tint) in [(-22, -25, accent), (-16, -33, lit)] {
                line(c, (x, y), (-11, -14), 8, INK);
                line(c, (x, y), (-11, -14), 6, tint);
                c.oval(x, y, 5, 3, INK);
                c.oval(x, y - 1, 4, 2, SILVER);
                c.oval(x, y - 1, 2, 1, base);
            }
            for j in 0..32 {
                let a = j as f32 * 0.17;
                let x = -18 - round(9. * a.sin());
                let y = -19 + round(9. * a.cos() + 1.5 * (t + a).sin());
                c.rect(x - 1, y - 1, 4, 4, INK);
                c.rect(x, y, 3, 3, glow);
                if j % 2 == 0 {
                    c.rect(x, y, 1, 2, WOOD);
                }
            }
            sash(c, t, (-7, -15), 17, 5, 5, base);
        }
        36 => {
            // A peacock train of staggered eyespots, fringed with silk.
            for i in 0..6 {
                let tip = (
                    -18 - round(8. * (i as f32 * 0.61).sin()),
                    -35 + i * 5 + pulse,
                );
                plume(
                    c,
                    (-7, -14),
                    tip,
                    4,
                    if i % 2 == 0 { lit } else { glow },
                    base,
                );
                c.oval(tip.0, tip.1, 3, 3, dark);
                c.oval(tip.0, tip.1, 2, 2, GOLD);
                c.oval(tip.0, tip.1, 1, 1, 0x33388a);
            }
            sash(c, t, (-6, -14), 19, 5, 4, lit);
            sash(c, t + 2., (-7, -18), 19, -2, 2, accent);
        }
        37 => {
            // Split crimson judicial mantle, bordered with antique gold.
            for i in 0..20 {
                let x = -5 - i;
                let y = -22 + i / 3 + round(t.sin() * i as f32 * 0.1);
                let h = 18 - i / 3 - i % 6 / 2;
                c.rect(x, y, 1, h, INK);
                c.rect(x, y + 1, 1, h - 2, mix(accent, INK, 30 + (i % 6) * 28));
                c.rect(x, y + h - 3, 1, 1, GOLD);
            }
            // A ceremonial quill fixed to the shoulder.
            plume(c, (-11, -16), (-24, -39 + pulse), 4, glow, COPPER);
            plume(c, (-12, -16), (-27, -31 + pulse), 3, glow, BRASS);
            gem(c, (-15, -19), 4, lit);
        }
        38 => {
            for row in 0..2 {
                for i in 0..6 {
                    let x = -16 - i * 2 + row * 4;
                    let y = -10 - i * 5 + pulse + row * 5;
                    plume(
                        c,
                        (-7, -15),
                        (x, y),
                        4 - row,
                        lit,
                        if row == 0 { base } else { 0x89b5c6 },
                    );
                }
            }
            sash(c, t, (-8, -21), 18, 4, 3, accent);
        }
        39 => {
            // A miniature illuminated city model carried on a survey frame.
            for j in 0..4 {
                let x = -27 + j * 4;
                let h = [11, 19, 24, 13][j as usize];
                c.rect(x, -13 - h, 6, h, INK);
                c.rect(x + 1, -12 - h, 4, h - 2, base);
                c.rect(x + 1, -13 - h, 4, 1, glow);
                for k in 0..(h - 3) / 4 {
                    c.rect(
                        x + 1,
                        -10 - h + k * 4,
                        2,
                        2,
                        if (j + k) % 2 == 0 { glow } else { accent },
                    );
                }
                if j == 2 {
                    c.rect(x + 2, -43, 1, 6, accent);
                    star(c, (x + 2, -42), 2, glow);
                }
            }
            c.rect(-28, -15, 18, 5, INK);
            c.rect(-27, -14, 16, 1, accent);
            c.rect(-25, -12, 14, 1, glow);
        }
        40 => {
            for (x, y, w) in [(-23, -23, 14), (-24, -33, 12), (-17, -38, 7)] {
                c.rect(x, y, w, w, INK);
                c.rect(x + 1, y + 1, w - 2, w - 2, COPPER);
                c.rect(x + 1, y + 1, w - 2, w / 3, accent);
                c.rect(x + w / 2 - 1, y + 1, 2, w - 2, LIGHT);
                c.rect(x + 1, y + w / 3 + 1, w - 2, 1, BRASS);
            }
            for d in 0..3 {
                plume(c, (-17, -22), (-29 + d, -31 + 5 * d + pulse), 2, glow, lit);
            }
            sash(c, t, (-7, -21), 18, 7, 3, accent);
        }
        41 => {
            sash(c, t, (-5, -16), 20, 8, 5, base);
            for i in 0..5 {
                let x = -17 - round((i as f32 * 0.67).sin() * 9.);
                let y = -39 + i * 7 + pulse;
                let r = 2 + i % 3;
                c.oval(x, y, r + 1, r + 1, WOOD);
                c.oval(x, y, r, r, accent);
                ring(c, (x, y), r - 1, r - 1, glow);
                c.rect(x - 1, y - 1, 2, 2, dark);
            }
            star(c, (-22, -36 - pulse), 3, glow);
        }
        42 => {
            c.rect(-19, -32, 12, 21, INK);
            c.rect(-18, -31, 10, 18, WOOD);
            c.rect(-18, -29, 9, 4, accent);
            coiled(c, (-20, -25), 8, t * 0.3);
            coiled(c, (-24, -14), 5, -t * 0.7);
            coiled(c, (-21, -37), 5, -t * 0.7);
        }
        43 => {
            let wheel = (-17, -18);
            c.oval(wheel.0, wheel.1, 11, 12, INK);
            ring(c, wheel, 9, 10, DENIM);
            ring(c, wheel, 8, 9, STEEL);
            c.oval(wheel.0, wheel.1, 6, 7, lit);
            for j in 0..6 {
                let (a, b) = (j as f32 * std::f32::consts::TAU / 6. + t).sin_cos();
                line(
                    c,
                    wheel,
                    (wheel.0 + round(a * 6.), wheel.1 + round(b * 7.)),
                    2,
                    dark,
                );
            }
            gem(c, wheel, 3, glow);
            sash(c, t * 1.4, (-9, -22), 19, -10, 3, accent);
        }
        44 => {
            // Short bib tails and a striped team scarf.
            for d in [-1, 1] {
                sash(c, t + d as f32, (-5, -19), 20, d * 6, 4, base);
                for n in 0..4 {
                    let x = -23 + n;
                    let u = (18 - n) as f32 / 20.;
                    let y = -19 + round((d as f32 * 6. + (t + d as f32 - u * 6.).sin() * 3.5) * u);
                    c.rect(x, y, 1, 2, if n == 2 { accent } else { LIGHT });
                }
            }
            for j in 0..3 {
                line(
                    c,
                    (-27, -25 - j * 4 + pulse),
                    (-19 + j * 2, -24 - j * 4 + pulse),
                    1,
                    glow,
                );
            }
        }
        45 => {
            c.rect(-21, -32, 13, 23, INK);
            c.rect(-20, -31, 11, 21, base);
            c.rect(-20, -27, 11, 5, accent);
            c.rect(-20, -16, 11, 3, accent);
            c.rect(-18, -29, 2, 17, dark);
            for k in 0..4 {
                ring(
                    c,
                    (-20 + k, -24),
                    6,
                    11,
                    if k % 2 == 0 { BRASS } else { glow },
                );
            }
            c.rect(-23, -37, 12, 5, INK);
            c.rect(-22, -36, 11, 3, accent);
            c.rect(-20, -37, 2, 5, dark);
            sash(c, t, (-7, -20), 19, 6, 3, glow);
        }
        46 => {
            for j in 0..2 {
                let x = -24 + j * 7;
                c.rect(x, -34, 9, 25, INK);
                c.rect(x + 1, -33, 7, 21, WOOD);
                c.rect(x + 1, -32, 5, 20, COPPER);
                for y in [-31, -17] {
                    c.rect(x, y, 9, 3, BRASS);
                    c.rect(x + 1, y, 7, 1, GOLD);
                }
                c.oval(x + 4, -34, 4, 2, GOLD);
            }
            for j in 0..3 {
                plume(c, (-18, -32), (-28 + j * 5, -40 + pulse), 2, MINT, JADE);
            }
            sash(c, t, (-6, -21), 20, 4, 3, accent);
        }
        47 => {
            // Twin compressed-air cylinders and a pressure hose.
            ring(c, (-19, -20), 9, 12, INK);
            ring(c, (-19, -20), 8, 12, DENIM);
            for x in [-24, -16] {
                c.rect(x + 1, -35, 5, 6, INK);
                c.rect(x + 2, -34, 3, 5, GOLD);
                c.rect(x, -31, 9, 23, INK);
                c.rect(x + 1, -30, 7, 21, STEEL);
                c.rect(x + 2, -30, 3, 21, SILVER);
                for y in [-27, -15] {
                    c.rect(x, y, 9, 4, INK);
                    c.rect(x + 1, y + 1, 7, 2, accent);
                }
            }
            gem(c, (-22, -21), 3, glow);
        }
        _ => unreachable!(),
    }
}

// Shared material ramps for stitched details. A digit selects the
// corresponding shade of the outfit, independent of the class team.
fn stitch(c: &mut Image, s: &Set, (x, y): Pt, rows: &[&str]) {
    for (j, row) in rows.iter().enumerate() {
        for (i, byte) in row.bytes().enumerate() {
            let col = match byte {
                b'1'..=b'5' => s.colors[(byte - b'1') as usize],
                b'#' => INK,
                b'w' => WHITE,
                b'x' => SILVER,
                b's' => STEEL,
                b'c' => ICE,
                b'y' => LIGHT,
                b'g' => GOLD,
                b'b' => BRASS,
                b'r' => TOMATO,
                _ => continue,
            };
            c.rect(x + i as i32, y + j as i32, 1, 1, col);
        }
    }
}

pub(super) fn front(c: &mut Image, id: u8, s: &Set, _t: f32) {
    let [dark, base, lit, accent, glow] = s.colors;
    match id {
        32 => {
            stitch(
                c,
                s,
                (-8, -22),
                &[
                    "gggy3wwwwwww3yggg",
                    "ygg13#####131gggy",
                    "ggg13#44444#13ggg",
                    "bg132#44g44#231gb",
                    "..g123#####321g",
                    "..g#123wxw321#g",
                    "...2g13wxw31g2",
                    "...21g3wxw3g12",
                    "...211gxwxg112",
                    "...21g1gxg1g12",
                    "...21111g11112",
                ],
            );
        }
        33 => {
            // Crossback apron with a paint-stained pocket.
            stitch(
                c,
                s,
                (-6, -22),
                &[
                    "155.......551",
                    "155.......551",
                    ".15#xxxxx#51",
                    ".1wgxxxxggw1",
                    ".1wwwwwwwwx1",
                    ".1ww44wwwxx1",
                    ".1wxw4ww4xx1",
                    ".1wwwwwwwwx1",
                    ".1xxxxxxxxs1",
                    ".1w3333322x1",
                    ".1w2333322x1",
                    ".1wx22222sx1",
                    "#xwwwwwwwwxx#",
                    "#xww33www4xx#",
                    "#sxxxxxxxxss#",
                    ".###########",
                ],
            );
        }
        34 => {
            stitch(
                c,
                s,
                (-8, -21),
                &[
                    "55#33###.###33#55",
                    "55#3#444#444#3#55",
                    "1123#4ww4444#3211",
                    "..12#4444444#21",
                    "..122#44444#221",
                    "...122#444#221",
                    "...1122#4#2211",
                    "...51112#21115",
                    "...55511111555",
                    ".....5555555",
                ],
            );
        }
        35 => {
            // Bias-cut overdress, asymmetric embroidered hem.
            for i in 0..11 {
                let w = 3 + i;
                let y = -15 + i;
                c.rect(-w, y, w + 8, 1, INK);
                for j in -w + 1..8 {
                    let k = (j + i).rem_euclid(5);
                    c.rect(j, y, 1, 1, [base, lit, lit, base, dark][k as usize]);
                }
                c.rect(-w + 1, y, 2, 1, glow);
            }
            path(
                c,
                &[(-10, -7), (-3, -4), (0, -6), (3, -4), (8, -6)],
                1,
                accent,
            );
            stitch(
                c,
                s,
                (-7, -22),
                &[
                    "3gg3......3gg3",
                    "34wg3....3gw43",
                    "34wwg3..3gww43",
                    "34wxwg33gwxw43",
                    ".3xwxggggxwx3",
                    ".33xx5445xx33",
                    "...33544533",
                    "..42ggyygg24",
                ],
            );
            gem(c, (0, -13), 3, glow);
        }
        36 => {
            for d in [-1, 1] {
                line(c, (-7 * d, -22), (3 * d, -12), 3, dark);
                line(c, (-7 * d, -22), (3 * d, -12), 1, glow);
                for i in 0..3 {
                    let x = d * (3 + i * 2);
                    line(c, (x, -10), (x + 2 * d, -5 + i % 2), 2, glow);
                    c.rect(x + 2 * d, -6, 1, 1, GOLD);
                }
            }
            gem(c, (-1, -15), 3, GOLD);
            c.rect(-7, -12, 14, 2, accent);
        }
        37 => {
            // Pointed ermine collar, garnet panels, gilt scales.
            stitch(
                c,
                s,
                (-8, -22),
                &[
                    "444wwwwwwwwww444",
                    "4444wxwwwwxw4444",
                    "b4444wwwwww4444b",
                    "b14444wxxw44441b",
                    "b11444555544411b",
                    ".g14g111111g41g",
                    ".g14g1g11g1g41g",
                    ".g14g111111g41g",
                    ".g14g1g11g1g41g",
                    ".g14g111111g41g",
                    ".g14g111111g41g",
                    ".g14g111111g41g",
                ],
            );
            for d in [-1, 1] {
                line(c, (d * 6, -12), (d * 8, -5), 2, accent);
                line(c, (d * 5, -12), (d * 7, -5), 1, GOLD);
            }
        }
        38 => {
            for i in 0..4 {
                plume(c, (-4, -20), (-15 - i, -22 + 4 * i), 2, WHITE, base);
            }
            path(c, &[(-7, -21), (0, -16), (7, -21)], 2, GOLD);
            line(c, (5, -21), (-6, -12), 4, accent);
            line(c, (5, -22), (-6, -13), 1, glow);
            gem(c, (1, -18), 3, JADE);
        }
        39 => {
            // Surveyor's reflective cross straps.
            for d in [-1, 1] {
                line(c, (d * 6, -22), (d * 4, -13), 3, accent);
                line(c, (d * 6, -22), (d * 4, -13), 1, LIGHT);
            }
            c.rect(-6, -15, 13, 2, glow);
        }
        40 => {
            // Courier jacket and cross-body leather mail bag.
            line(c, (5, -22), (-10, -11), 4, WOOD);
            line(c, (5, -22), (-10, -11), 1, GOLD);
            c.rect(-3, -18, 4, 4, BRASS);
            c.rect(-2, -17, 2, 2, LIGHT);
            stitch(
                c,
                s,
                (-16, -15),
                &[
                    ".#############",
                    "#444444444444b#",
                    "#4gggggggggg4b#",
                    "#b4444444444bb#",
                    "#bbbbbggbbbbbb#",
                    "#b444g55g444bb#",
                    "#b4444gg4444bb#",
                    "#b4444444444bb#",
                    ".#bbbbbbbbbbb#",
                    "..###########",
                ],
            );
        }
        41 => {
            for d in [-1, 1] {
                line(c, (d * 7, -22), (0, -15), 3, dark);
                line(c, (d * 7, -22), (0, -15), 1, glow);
                for j in 0..4 {
                    let x = d * (2 + j * 2);
                    let y = -11 + j % 2;
                    c.oval(x, y, 2, 2, BRASS);
                    c.oval(x, y, 1, 1, GOLD);
                    c.rect(x, y, 1, 1, WOOD);
                    c.rect(x, y + 3, 1, 2, glow);
                }
            }
            gem(c, (0, -14), 4, glow);
        }
        42 => {
            // Copper boiler corset, goggles and a leather utility belt.
            for d in [-1, 1] {
                c.rect(d * 5 - 1, -22, 3, 12, WOOD);
                c.rect(d * 5, -22, 1, 9, GOLD);
                c.rect(d * 5 - 1, -18, 3, 2, glow);
            }
            c.rect(-7, -13, 15, 3, WOOD);
            c.rect(-6, -13, 13, 1, accent);
            gem(c, (0, -11), 3, glow);
            for x in [-2, 2] {
                c.oval(x, -18, 3, 3, BRASS);
                c.oval(x, -18, 2, 2, accent);
                c.rect(x - 1, -19, 2, 1, ICE);
            }
        }
        43 => {
            for j in 0..6 {
                let x = -6 + j;
                let y = -22 + j;
                c.rect(x, y, 2, 5, if j % 2 == 0 { WHITE } else { INK });
                c.rect(x + 2, y, 2, 4, if j % 2 == 0 { INK } else { WHITE });
            }
            for d in [-1, 1] {
                path(c, &[(d * 8, -21), (d * 4, -17), (d * 5, -12)], 2, accent);
                line(c, (d * 4, -16), (d * 5, -12), 1, glow);
            }
            c.rect(-7, -12, 14, 2, INK);
            c.rect(-2, -13, 4, 3, STEEL);
            c.rect(-1, -12, 2, 1, glow);
        }
        44 => {
            // A large stitched number on the striped shirt.
            stitch(
                c,
                s,
                (-8, -22),
                &[
                    "wwx33x....x33xww",
                    "xww332x..x233wwx",
                    "23ww22xxxx223ww3",
                    ".2333wwwwww3332",
                    ".23222222ww2232",
                    ".2322222ww22232",
                    ".232222ww222232",
                    ".232222ww222232",
                    ".232222ww222232",
                    ".232222ww222232",
                    ".xxxxxxxxxxxxxx",
                    ".wwwwwwwwwwwwww",
                ],
            );
            for d in [-1, 1] {
                c.rect(d * 6, -9, 2, 4, WHITE);
                c.rect(d * 4, -6, 3, 1, accent);
            }
        }
        45 => {
            for d in [-1, 1] {
                line(c, (6 * d, -22), (4 * d, -10), 3, DENIM);
                line(c, (6 * d, -22), (4 * d, -10), 1, accent);
                c.rect(4 * d - 1, -14, 3, 3, SILVER);
                c.rect(4 * d, -13, 1, 1, INK);
            }
            c.rect(-7, -12, 14, 2, dark);
            ring(c, (-9, -10), 3, 5, GOLD);
            ring(c, (-9, -10), 2, 4, BRASS);
            ring(c, (-4, -8), 2, 3, ICE);
            c.rect(0, -20, 1, 8, LIGHT);
        }
        46 => {
            // Double-breasted whites and contrasting knotted neckerchief.
            stitch(
                c,
                s,
                (-7, -22),
                &[
                    "ww4444444444ww",
                    "wwwrrrrrrrrwww",
                    "xwwww4444wwwwx",
                    "xwwww4444wwwwx",
                    "xww#ww4w4w#wwx",
                    "xwwwww4ww4wwwx",
                    "xww#ww4ww4#wwx",
                    "xwwwwwwwwwwwwx",
                    "xww#wwwwww#wwx",
                    "xwwwwwwwwwwwwx",
                    "44444444444444",
                    "rrrrrrrrrrrrrr",
                    ".#wwwwwwwwww#",
                    ".#wwxxxxxxww#",
                    ".#wwwwwwwwww#",
                    ".#xxxxxxxxxx#",
                ],
            );
        }
        47 => {
            // Fireproof panels with a reflective harness.
            for y in [-20, -14, -8] {
                let width = if y == -20 { 17 } else { 15 };
                c.rect(-width / 2, y, width, 3, dark);
                c.rect(-width / 2, y + 1, width, 1, accent);
            }
            for d in [-1, 1] {
                line(c, (5 * d, -22), (4 * d, -15), 3, dark);
                line(c, (5 * d, -22), (4 * d, -15), 1, glow);
            }
            c.rect(-1, -22, 2, 11, INK);
        }
        _ => unreachable!(),
    }
}

// The rig applies the free wrist's displacement from (-10, -12).
// The courier's shoulder bag and climber's carabiners stay on their straps.
pub(super) fn offhand(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [_, base, lit, accent, glow] = s.colors;
    match id {
        32 => {
            music_note(c, -13, -11, glow);
        }
        33 => {
            c.oval(-11, -12, 7, 6, INK);
            c.oval(-11, -12, 6, 5, 0xf7ba74);
            c.oval(-8, -11, 2, 2, WOOD);
            for (i, (x, y)) in [
                (-11, -16),
                (-14, -15),
                (-16, -13),
                (-15, -10),
                (-13, -9),
                (-10, -9),
            ]
            .into_iter()
            .enumerate()
            {
                c.rect(x, y, 2, 2, PAINT[i]);
            }
        }
        34 => {
            // Gamepad gauntlet.
            stitch(
                c,
                s,
                (-18, -15),
                &[
                    "..##########",
                    ".#xwwwwwwwwx#",
                    "#ww#wwwww4wwx#",
                    "#w###wsswwx3w#",
                    "#ww#wwwwwwwxx#",
                    "#xxxs####sxxx#",
                    "####......####",
                ],
            );
        }
        35 => {
            c.rect(-14, -16, 9, 2, BRASS);
            c.rect(-14, -8, 9, 2, BRASS);
            for i in 0..6 {
                c.rect(-13, -14 + i, 7, 1, if i % 2 == 0 { accent } else { glow });
            }
        }
        36 => {
            // Large embroidered floating sleeve with a scalloped edge.
            for i in 0..11 {
                let x = -8 - i;
                let y = -20 + round(i as f32 * (0.7 + 0.13 * t.sin()));
                let h = 6 + i / 2;
                c.rect(x, y, 1, h, INK);
                c.rect(x, y + 1, 1, h - 2, if i % 4 == 0 { base } else { lit });
                c.rect(x, y + h - 3, 1, 1, glow);
                c.rect(x, y + h - 2, 1, 1, accent);
            }
        }
        37 => {
            c.rect(-16, -16, 10, 12, INK);
            c.rect(-15, -15, 8, 10, BRASS);
            c.rect(-13, -14, 6, 7, 0x841b35);
            c.rect(-14, -7, 7, 2, LIGHT);
            star(c, (-11, -11), 2, GOLD);
        }
        38 => {
            // Gold-edged envelope with a wax stamp.
            stitch(
                c,
                s,
                (-17, -15),
                &[
                    "#############",
                    "#ywwwwwwwwwy#",
                    "#xywwwwwwwyx#",
                    "#wxywwwwwyxw#",
                    "#wwxyrrryxww#",
                    "#wwxxrrrxxww#",
                    "#xxwwxbxwwxx#",
                    "#wwwwwwwwwww#",
                    "#############",
                ],
            );
        }
        39 => {
            stitch(
                c,
                s,
                (-18, -17),
                &[
                    "...##...##...",
                    "###w5###w5###",
                    "#xww5wxwx5ww#",
                    "#5xw5wxxw55w#",
                    "#55555xxw555#",
                    "#wxx5x5555xw#",
                    "#wxx5wxww5ww#",
                    "#xww5xxww5xw#",
                    "###w5###w5###",
                    "...##...##...",
                ],
            );
            star(c, (-15, -12), 2, TOMATO);
        }
        41 => {
            // A bullion ingot, raised in the free hand.
            stitch(
                c,
                s,
                (-17, -17),
                &[
                    "..........###",
                    "###..#yy#.#5#",
                    "#5###yyyy#55#",
                    "#y55yyyyy55g#",
                    ".#55ggggggg#",
                    "..#ggggggg#",
                    "...#bbbbb#",
                    "....#####",
                ],
            );
        }
        42 => {
            coiled(c, (-11, -12), 5, t);
        }
        43 => {
            c.rect(-13, -14, 6, 4, accent);
            c.rect(-13, -14, 6, 1, WHITE);
        }
        44 => {
            c.rect(-14, -17, 7, 3, accent);
            c.rect(-14, -16, 7, 1, base);
        }
        46 => {
            line(c, (-11, -12), (-17, -21), 2, SILVER);
            c.oval(-16, -19, 3, 4, STEEL);
            c.oval(-16, -20, 2, 3, ICE);
        }
        47 => {
            c.oval(-10, -12, 5, 5, INK);
            c.oval(-10, -12, 4, 4, STEEL);
            c.oval(-10, -12, 3, 3, LIGHT);
            line(c, (-10, -12), (-8, -14), 1, TOMATO);
        }
        _ => {}
    }
}

// Upright in local grip coordinates. Matched bands of dark metal, bright
// metal and a specular line survive nearest-neighbour rotation in the hand.
fn hilt(c: &mut Image, top: i32, base: Color, trim: Color) {
    c.rect(-2, top, 5, 6 - top, INK);
    c.rect(-1, top, 3, 5 - top, base);
    c.rect(-1, top, 1, 5 - top, mix(base, WHITE, 87));
    for y in [top, -3, 4] {
        c.rect(-2, y, 5, 2, trim);
        c.rect(-2, y, 2, 1, LIGHT);
    }
}

pub(super) fn weapon(c: &mut Image, id: u8, s: &Set) {
    let [dark, base, lit, accent, glow] = s.colors;
    match id {
        32 => {
            // A conductor's baton wound round an open golden treble clef.
            hilt(c, -7, dark, GOLD);
            c.rect(0, -26, 2, 20, GOLD);
            c.rect(0, -26, 1, 20, LIGHT);
            let curl = [
                (0, -6),
                (-5, -9),
                (-6, -14),
                (-3, -18),
                (4, -21),
                (5, -24),
                (2, -26),
                (-1, -24),
                (-2, -18),
                (3, -9),
                (5, -11),
                (4, -14),
                (0, -14),
                (0, -12),
            ];
            path(c, &curl, 3, BRASS);
            path(c, &curl, 2, GOLD);
            path(c, &curl, 1, LIGHT);
            gem(c, (0, -7), 4, lit);
            star(c, (-6, -20), 3, glow);
            star(c, (7, -17), 2, WHITE);
        }
        33 => {
            hilt(c, -12, WOOD, GOLD);
            for (i, tone) in PAINT.into_iter().enumerate() {
                let x = i as i32 * 3 - 9;
                let y = -25 + (i as i32 % 3);
                c.rect(x, y, 3, -12 - y, tone);
                c.rect(x, y + 1, 1, 7, mix(tone, WHITE, 95));
                c.rect(x + 2, y - 1, 1, 6, mix(tone, INK, 65));
            }
            poly(
                c,
                &[(-9, -16), (8, -16), (8, -10), (2, -7), (-3, -7), (-9, -10)],
                STEEL,
            );
            c.rect(-8, -15, 16, 4, SILVER);
            c.rect(-6, -14, 6, 3, WHITE);
            c.rect(-9, -11, 18, 2, GOLD);
            c.rect(-3, -9, 5, 2, BRASS);
            gem(c, (0, -13), 3, accent);
        }
        34 => {
            hilt(c, -8, base, accent);
            stitch(
                c,
                s,
                (-6, -27),
                &[
                    "......5",
                    ".....5w5",
                    "....5ww55",
                    "...5ww55c5",
                    "...5w55cc5",
                    "...555ccc5",
                    "...55ccc15",
                    "...5ccc135",
                    "...5cc1335",
                    "...5c13335",
                    "...5133335",
                    "...5133c35",
                    "...533cc35",
                    "...53ccc35",
                    "...5ccc135",
                    "55.5cc1335.55",
                    "5555555555555",
                    "..332222233",
                    "..211444112",
                ],
            );
            gem(c, (0, -8), 4, accent);
            gem(c, (0, 5), 2, glow);
        }
        35 => {
            // Twin steel blades overlap only at the hinge.
            for d in [-1, 1] {
                let tip = (d * 8, -27);
                poly(c, &[tip, (d * 5, -10), (0, -6), (-d * 2, -9)], STEEL);
                poly(c, &[tip, (d * 3, -12), (0, -7), (-d, -10)], ICE);
                line(c, tip, (-d, -10), 1, LIGHT);
                line(c, (0, -7), (-d * 5, -1), 4, BRASS);
                line(c, (0, -7), (-d * 5, -1), 2, GOLD);
                for (w, col) in [(5, INK), (4, GOLD), (3, BRASS), (2, LIGHT)] {
                    ring(c, (d * 5, 1), w, w + 1, col);
                }
            }
            gem(c, (0, -7), 4, lit);
            star(c, (6, -22), 2, WHITE);
        }
        36 => {
            hilt(c, -5, dark, GOLD);
            for j in -3i32..=3 {
                let end = (j * 3, -26 + j * j);
                let p = [(0, -6), (end.0 - 1, end.1 + 1), end, (end.0 + 1, end.1 + 2)];
                poly(c, &p, if j % 2 == 0 { lit } else { glow });
                line(c, (0, -6), (end.0, end.1 + 3), 1, base);
                c.oval(end.0, end.1 + 2, 1, 2, GOLD);
                c.rect(end.0, end.1 + 2, 1, 2, dark);
                line(c, (0, -6), (j * 2, -14 + j * j / 3), 1, accent);
            }
            gem(c, (0, -7), 4, JADE);
            c.rect(-4, 0, 1, 6, BRASS);
            c.rect(-5, 3, 3, 4, GOLD);
        }
        37 => {
            hilt(c, -16, WOOD, GOLD);
            c.rect(-9, -22, 19, 11, WOOD);
            c.rect(-9, -21, 18, 3, COPPER);
            c.rect(-9, -21, 17, 1, GOLD);
            for x in [-10, 5] {
                c.rect(x, -24, 6, 15, BRASS);
                c.rect(x + 1, -23, 3, 13, GOLD);
                c.rect(x + 1, -22, 3, 4, LIGHT);
                c.rect(x + 2, -17, 1, 7, COPPER);
                c.rect(x + 3, -13, 2, 2, glow);
            }
            gem(c, (0, -17), 5, accent);
            star(c, (3, -23), 3, glow);
            c.rect(-3, 2, 7, 3, GOLD);
            c.rect(-2, 2, 2, 1, LIGHT);
        }
        38 => {
            // A white quill spelling out an olive branch.
            hilt(c, -8, dark, GOLD);
            for i in 0..5 {
                let a = (0, -6 - i * 3);
                let b = (8 - i, -10 - i * 4);
                plume(c, a, b, 2, WHITE, base);
                plume(c, a, (-6 + i, -12 - i * 3), 2, MINT, accent);
            }
            line(c, (0, -7), (4, -26), 2, GOLD);
            line(c, (0, -7), (4, -26), 1, LIGHT);
            for j in 0..3 {
                let a = (-j - 2, -6 - j * 3);
                let b = (-9, -6 - j * 4);
                line(c, a, b, 2, JADE);
                line(c, a, b, 1, MINT);
            }
            gem(c, (0, -7), 3, glow);
        }
        39 => {
            // A luminous T-square with a telescopic sliding gauge.
            hilt(c, -6, dark, accent);
            c.rect(-3, -24, 7, 19, base);
            c.rect(-2, -23, 5, 17, lit);
            c.rect(-2, -23, 1, 17, glow);
            for i in 0..8 {
                c.rect(1 - i % 2, -21 + i * 2, 2 + i % 2, 1, ICE);
            }
            c.rect(-10, -26, 21, 5, dark);
            c.rect(-10, -26, 21, 1, glow);
            c.rect(-9, -25, 19, 2, base);
            for j in -3..=3 {
                c.rect(j * 3, -25, 1, 2, WHITE);
            }
            c.rect(-7, -16, 15, 4, BRASS);
            c.rect(-6, -15, 13, 2, accent);
            gem(c, (0, -14), 3, glow);
        }
        40 => {
            hilt(c, -10, dark, accent);
            for d in [-1, 1] {
                for j in 0..3 {
                    plume(c, (3 * d, -18 + j * 2), (d * 10, -25 + j * 3), 2, glow, lit);
                }
                c.rect(d * 5 - 1, -10, 3, 5, base);
                c.rect(d * 5, -9, 1, 3, glow);
            }
            stitch(
                c,
                s,
                (-7, -20),
                &[
                    "....##yyy##",
                    "..##yy4g4yy##",
                    "##yy44ygy44yy##",
                    "#yy44yygyy44yy#",
                    "#bggyy4g4yyggb#",
                    "#b4gg4yyy4gg4b#",
                    "#b4ybgggggby4b#",
                    "#b4y4bbgbb4y4b#",
                    "#b4y4b555b4y4b#",
                    "#b4y4bg5gb4y4b#",
                    ".#by4bbgbb4yb#",
                    "..#bbbbgbbbb#",
                    "...#########",
                ],
            );
            star(c, (0, -24), 3, glow);
        }
        41 => {
            hilt(c, -9, WOOD, GOLD);
            c.rect(-10, -25, 21, 18, WOOD);
            c.rect(-9, -24, 19, 16, COPPER);
            c.rect(-8, -23, 17, 14, INK);
            for j in -2i32..=2 {
                let x = j * 3;
                c.rect(x, -22, 1, 13, STEEL);
                for y in [-21 + j % 2, -15 + (j % 2), -11] {
                    c.rect(x - 1, y, 3, 2, GOLD);
                    c.rect(x - 1, y, 2, 1, LIGHT);
                }
            }
            c.rect(-9, -18, 19, 2, BRASS);
            c.rect(-9, -18, 19, 1, glow);
            for x in [-9, 9] {
                for y in [-24, -8] {
                    c.rect(x - 1, y - 1, 3, 2, GOLD);
                    c.rect(x, y - 1, 1, 1, LIGHT);
                }
            }
        }
        42 => {
            hilt(c, -13, WOOD, GOLD);
            c.oval(0, -18, 8, 8, COPPER);
            c.oval(0, -19, 7, 7, GOLD);
            c.oval(-1, -19, 5, 6, glow);
            c.rect(-5, -22, 2, 3, LIGHT);
            c.rect(-4, -23, 3, 2, LIGHT);
            path(
                c,
                &[
                    (-2, -11),
                    (-2, -15),
                    (-4, -18),
                    (0, -16),
                    (4, -18),
                    (2, -15),
                    (2, -11),
                ],
                1,
                WOOD,
            );
            for i in 0..3 {
                c.rect(-4, -12 + i * 2, 9, 2, STEEL);
                c.rect(-4, -12 + i * 2, 8, 1, ICE);
            }
            star(c, (0, -18), 3, LIGHT);
            star(c, (8, -24), 2, glow);
        }
        43 => {
            c.rect(-8, -27, 3, 26, STEEL);
            c.rect(-7, -26, 1, 27, ICE);
            line(c, (-7, -9), (3, 5), 4, dark);
            line(c, (-7, -9), (3, 5), 2, accent);
            for x in 0..16 {
                let y = -26 + round((x as f32 * 0.37).sin() * 2.);
                for j in 0..13 {
                    let tone = if (x / 4 + j / 3) % 2 == 0 {
                        LIGHT
                    } else {
                        DENIM
                    };
                    c.rect(x - 5, y + j, 1, 1, if j == 12 { accent } else { tone });
                }
            }
            c.rect(-7, -14, 2, 7, GOLD);
        }
        44 => {
            // A miniature wind vortex keeps the ball just over the hand.
            for i in 0..4 {
                let y = -3 - i;
                ring(c, (0, y), 2 + i * 2, 2, if i % 2 == 0 { lit } else { glow });
            }
            c.oval(0, -16, 10, 10, STEEL);
            c.oval(0, -17, 10, 9, SILVER);
            c.oval(-1, -18, 8, 8, LIGHT);
            for j in 0..5 {
                let (sin, cos) = (j as f32 * std::f32::consts::TAU / 5. - 1.57).sin_cos();
                let p = (round(cos * 8.), -16 + round(sin * 8.));
                line(c, (0, -16), p, 1, STEEL);
                c.oval(p.0, p.1, 2, 2, INK);
            }
            poly(
                c,
                &[(-4, -17), (0, -20), (4, -17), (2, -13), (-2, -13)],
                DENIM,
            );
            c.rect(-5, -22, 2, 2, WHITE);
            c.rect(-7, -21, 2, 2, WHITE);
        }
        45 => {
            hilt(c, -10, base, glow);
            for d in [-1, 1] {
                let pts = [(0, -9), (d * 8, -14), (d * 9, -22), (d * 5, -17)];
                path(c, &pts, 3, STEEL);
                path(c, &pts, 1, ICE);
                poly(c, &[(d * 10, -25), (d * 4, -19), (d * 8, -19)], LIGHT);
            }
            c.rect(-1, -22, 3, 13, STEEL);
            poly(c, &[(-3, -20), (0, -27), (3, -20)], ICE);
            for y in [-10, -8, -6] {
                c.rect(-3, y, 7, 1, accent);
            }
            ring(c, (0, 3), 4, 4, GOLD);
            ring(c, (0, 3), 3, 3, BRASS);
        }
        46 => {
            hilt(c, -10, WOOD, COPPER);
            c.oval(0, -16, 10, 10, STEEL);
            c.oval(0, -17, 9, 9, SILVER);
            c.oval(0, -16, 8, 8, DENIM);
            c.oval(0, -15, 6, 5, INK);
            for (x, h) in [(-6, 5), (-3, 10), (0, 7), (3, 13), (6, 6)] {
                poly(c, &[(x - 3, -13), (x + 1, -13 - h), (x + 2, -13)], TOMATO);
                poly(c, &[(x - 2, -12), (x, -11 - h), (x + 2, -12)], GOLD);
                c.rect(x, -14, 1, 3, LIGHT);
            }
            for (x, y, col) in [
                (-4, -16, JADE),
                (1, -13, TOMATO),
                (4, -16, JADE),
                (0, -20, LIGHT),
            ] {
                c.oval(x, y, 2, 2, col);
                c.rect(x - 1, y - 1, 2, 1, LIGHT);
            }
            c.rect(-3, -8, 7, 2, STEEL);
            c.rect(-2, -8, 4, 1, ICE);
        }
        47 => {
            hilt(c, -20, dark, glow);
            path(c, &[(-3, -10), (-8, -7), (-8, 2), (-5, 5), (0, 6)], 4, INK);
            path(
                c,
                &[(-3, -10), (-8, -7), (-8, 2), (-5, 5), (0, 6)],
                2,
                TOMATO,
            );
            c.rect(-6, -17, 13, 14, dark);
            c.rect(-5, -16, 11, 11, base);
            c.rect(-3, -16, 3, 11, lit);
            for j in [-16, -8] {
                c.rect(-6, j, 13, 3, STEEL);
                c.rect(-5, j, 11, 1, LIGHT);
            }
            c.rect(-4, -24, 9, 7, STEEL);
            c.rect(-3, -23, 4, 6, SILVER);
            c.rect(-6, -25, 13, 4, DENIM);
            c.rect(-6, -24, 13, 2, glow);
            gem(c, (0, -11), 4, glow);
            star(c, (6, -25), 2, ICE);
        }
        _ => unreachable!(),
    }
}
