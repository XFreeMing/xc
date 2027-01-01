//! A morning on the road above Luoxia Ford. The static landscape is shared
//! by the six illustrations. The student and their companion are redrawn.
use super::*;
use landscape::{Noise, pine, tower};
use std::f32::consts::{PI, TAU};

const INK: Color = 0x191732;
const PEARL: Color = 0xfffee7;
const SUN: Color = 0xffd27c;

fn star(c: &mut Image, x: i32, y: i32, r: i32, tint: Color) {
    for a in -r..=r {
        let w = (r - a.abs()).pow(3) / (r * r);
        c.rect(x - w, y + a, w * 2 + 1, 1, tint);
    }
    c.rect(x - r / 2, y, r + 1, 1, PEARL);
    c.rect(x, y - r / 2, 1, r + 1, PEARL);
}

fn morning(c: &mut Image, rng: &mut Noise) {
    for y in 0..160 {
        let top = mix(0x22235e, 0x9c639b, y * 6);
        let low = mix(0xed8587, 0xffdc98, (y - 44) * 8);
        let col = mix(top, low, (y - 22) * 8);
        for x in 0..400 {
            let d = ((x - 292) * (x - 292) + (y - 60) * (y - 60)) as f32;
            let glow = 1. - (d.sqrt() / 137.).min(1.);
            let hue = mix(col, 0xff9164, round(glow * glow * 290.));
            let beam = (((y - 60) as f32).atan2((x - 292) as f32) * 21.)
                .cos()
                .max(0.);
            let hue = mix(
                hue,
                0xffeb9e,
                round(glow.powi(4) * 394. + glow * beam.powi(3) * 41.),
            );
            c.rect(x, y, 1, 1, hue);
        }
    }
    for _ in 0..86 {
        let x = rng.pick(400);
        let y = rng.pick(44);
        let col = mix(c.sample(x, y), PEARL, 180 - y * 3);
        c.rect(x, y, 1, 1, col);
    }
    for _ in 0..45 {
        let x = rng.pick(400);
        let y = rng.pick(49) + 9;
        let k = 7 + rng.pick(26);
        let accent = mix(c.sample(x, y), 0xffac8c, 40 + rng.pick(90));
        c.rect(x, y, k, 1, accent);
        c.rect(x + k / 5, y - 1, k / 3, 1, accent);
        c.rect(x + k + 3, y, 3, 1, accent);
    }
    for j in -26..=26 {
        let w = round(((26 * 26 - j * j) as f32).sqrt());
        c.rect(
            292 - w,
            56 + j,
            1 + w * 2,
            1,
            mix(PEARL, 0xffda77, (j + 15) * 7),
        );
    }
    for (x, y, w) in [
        (231, 42, 45),
        (251, 44, 18),
        (307, 49, 38),
        (313, 47, 39),
        (284, 64, 41),
    ] {
        c.rect(x, y, w, 1, 0xffde8c);
        c.rect(x + 4, y - 1, w / 3, 1, 0xffcf83);
        c.rect(x + 10, y + 1, w / 2, 1, PEARL);
    }
    for (x, y, r) in [
        (242, 28, 3),
        (255, 32, 2),
        (262, 29, 1),
        (335, 24, 3),
        (323, 28, 2),
    ] {
        c.line(x - r, y, x, y + 2, 1, 0x76416b);
        c.line(x, y + 2, x + r, y, 1, 0x76416b);
    }
}

// Jagged peaks catch horizontal bands of reflected light from the clouds.
fn ridge(c: &mut Image, rng: &mut Noise, points: &[(i32, i32)], base: Color, edge: Color) {
    for pair in points.windows(2) {
        let [(ax, ay), (bx, by)] = [pair[0], pair[1]];
        for x in ax..bx {
            let y = ay + (by - ay) * (x - ax) / (bx - ax) + rng.pick(3);
            let side = if x < 292 { 1 } else { -1 };
            let length = (x - ax).min(bx - x);
            let face = if (by - ay) * side > 0 {
                length * 2 + 2
            } else {
                0
            };
            let bright = 70 - (x - 292).abs();
            for v in y..127 {
                let k = v - y;
                let facet = (x + v * side).rem_euclid(12);
                let tint = if k == 0 && face > 0 {
                    mix(edge, SUN, 115)
                } else if k < face + facet / 4 {
                    if facet < 4 {
                        edge
                    } else {
                        mix(base, edge, 138)
                    }
                } else {
                    base
                };
                c.rect(
                    x,
                    v,
                    1,
                    1,
                    mix(tint, 0xffc780, bright.max(0) * 2 + (v - 61).max(0) * 2),
                );
            }
        }
    }
}

fn clouds(c: &mut Image, rng: &mut Noise, y: i32, low: Color, high: Color) {
    for i in 0i32..63 {
        let x = i * 7 - 17;
        let crest = y + round((x as f32 * 0.043).cos() * 3.) + rng.pick(6);
        let w = 12 + rng.pick(18);
        let h = 3 + rng.pick(6);
        let fog = 142 - (x - 292).abs();
        let bright = mix(high, 0xffefb6, fog);
        let dark = mix(low, 0xffb174, fog);
        c.oval(x, crest, w, h, bright);
        c.oval(x - 2, crest + 2, w + 1, h, mix(bright, dark, 125));
        c.oval(x, crest + 4, w + 2, h, dark);
        c.rect(x - w, crest + 4, w * 2, 13, dark);
        c.rect(x - w + 1, crest + h / 2, w / 2, 1, bright);
    }
}

fn pass(c: &mut Image) {
    // Sunlight through the academy gate at the far end of the road.
    for s in [-1, 1] {
        let x = 292 + 7 * s;
        c.rect(x - 1, 60, 3, 15, 0x9e4f59);
        c.rect(x - s, 62, 1, 13, 0xffae62);
        c.rect(x - 2, 72, 5, 3, 0x9e4554);
        c.rect(x - 2, 72, 5, 1, SUN);
        c.rect(292 + 11 * s, 61, 1, 5, 0xb35452);
        c.rect(291 + 11 * s, 63, 3, 2, 0xff833b);
        c.line(292 + 9 * s, 60, 292 + 15 * s, 58, 1, 0x77314b);
        c.rect(292 + 15 * s, 56, 1, 3, 0xbd5d51);
    }
    for i in 0..5 {
        let w = 12 - 2 * i;
        c.rect(292 - w, 60 - i, 2 * w + 1, 1, 0x873d52);
        c.rect(292 - w, 59 - i, 2 * w + 1, 1, 0xc85b4a);
    }
    c.rect(290, 52, 5, 4, 0xe47545);
    c.rect(292, 49, 1, 7, 0x9a4040);
    c.rect(282, 61, 21, 1, 0xff9a45);
    c.rect(284, 62, 17, 2, 0xad4c40);
    c.rect(289, 61, 7, 4, 0x813758);
    star(c, 292, 63, 1, SUN);
    c.light((292, 72), 17, 0xffac42, 0.81);
}

fn road(c: &mut Image, rng: &mut Noise) {
    // Horizon to foreground, with uneven slabs stretched by perspective.
    let bends = [
        (74, 292, 4),
        (80, 279, 6),
        (87, 301, 8),
        (98, 223, 13),
        (109, 260, 21),
        (123, 169, 65),
        (139, 112, 97),
        (160, 65, 133),
    ];
    for pair in bends.windows(2) {
        let [(a, x0, r0), (b, x1, r1)] = [pair[0], pair[1]];
        for y in a..b {
            let t = (y - a) as f32 / (b - a) as f32;
            let f = if y < 109 {
                0.5 - 0.5 * (t * PI).cos()
            } else if a == 109 {
                t * t * (2. - t)
            } else {
                t
            };
            let x = x0 + round((x1 - x0) as f32 * f);
            let r = r0 + round((r1 - r0) as f32 * t);
            let depth = y - 74;
            let hue = mix(0xffec81, 0xc57344, depth * 3);
            let rim = mix(0xffffcf, 0xffb051, depth * 2);
            let seam = |v| matches!(v, 76 | 79 | 83 | 88 | 94 | 101 | 110 | 121 | 134 | 149);
            let color = if seam(y) {
                mix(hue, 0x672445, 112)
            } else if seam(y - 1) {
                mix(hue, rim, 176)
            } else {
                hue
            };
            c.rect(x - r - 2, y, 2 * r + 5, 1, 0xfc904d);
            c.rect(x - r - 1, y, 2 * r + 3, 1, rim);
            c.rect(x - r + 1, y, 2 * r - 1, 1, color);
            for _ in 0..(r / 10 + 1) {
                let d = rng.pick(r * 2) - r;
                let w = 1 + rng.pick((r / 5).max(1)).min(r - d);
                let lum = mix(color, rim, 40 + rng.pick(95));
                c.rect(x + d, y, w, 1, lum);
            }
            if y > 109 && !seam(y) {
                let offset = if (122..135).contains(&y) || y >= 150 {
                    r / 3
                } else {
                    0
                };
                for i in [-2, -1, 0, 1] {
                    let k = x + offset + i * r * 2 / 3;
                    if (k - x).abs() < r - 5 {
                        c.rect(k, y, 2, 1, mix(hue, 0x7b3943, 120));
                        c.rect(k + 2, y, 1, 1, rim);
                    }
                }
            }
            let glare = r / 4 + rng.pick(1 + r / 3);
            c.rect(
                x - glare / 2 + r / 9,
                y,
                glare,
                1,
                mix(rim, PEARL, rng.pick(180)),
            );
        }
    }
}

fn grass(c: &mut Image, rng: &mut Noise) {
    for x in 0..400 {
        let y = if x < 100 {
            109 + x * 48 / 100
        } else {
            178 - (x - 100) * 26 / 100
        };
        for layer in 0..3 {
            let k = y + layer * 9 + rng.pick(5) + round(4. * (x as f32 * 0.11).sin());
            let tint = [0x9c4d66, 0x4c3157, 0x211e42][layer as usize];
            let tip = [0xffaa50, 0xc96047, 0x654261][layer as usize];
            let h = 3 + rng.pick(8);
            let d = rng.pick(7) - 2;
            c.rect(x, k, 1, 42, tint);
            c.line(x, k, x + d, k - h, 1, tint);
            c.line(x + d, k - h, x + d + 1, k - h - 2, 1, tip);
            if rng.pick(10) == 0 {
                c.rect(
                    x + d,
                    k - h - 2,
                    3,
                    2,
                    if x % 2 == 0 { SUN } else { 0xff7552 },
                );
            }
        }
    }
    for (x, y) in [
        (4, 144),
        (23, 152),
        (42, 158),
        (300, 148),
        (323, 136),
        (344, 144),
        (373, 126),
        (388, 139),
    ] {
        for i in 0..4 {
            let h = 14 + rng.pick(16);
            let d = 3 + i * 3;
            c.line(x, y, x + d, y - h, 1, 0x42315b);
            c.line(x + d, y - h, x + d + 4, y - h - 6, 2, 0xff9b47);
            c.line(x + d + 1, y - h - 2, x + d + 5, y - h - 6, 1, 0xffde87);
        }
    }
    for _ in 0..104 {
        let x = rng.pick(400);
        let y = 116 + rng.pick(44);
        if y < 177 - (x - 100) * 26 / 100 && y < 109 + x * 48 / 100 {
            continue;
        }
        c.rect(
            x,
            y,
            2 + rng.pick(3),
            1,
            if x % 3 == 0 { 0xe36239 } else { 0xffad43 },
        );
    }
}

fn scenery() -> Image {
    let mut c = Image::blank(400, 160);
    let mut rng = Noise(29751);
    morning(&mut c, &mut rng);
    ridge(
        &mut c,
        &mut rng,
        &[
            (0, 45),
            (30, 29),
            (63, 52),
            (93, 36),
            (134, 59),
            (155, 46),
            (176, 61),
            (219, 38),
            (254, 62),
            (267, 55),
            (292, 71),
            (329, 40),
            (350, 55),
            (385, 28),
            (400, 39),
        ],
        0xa35979,
        0xfa9274,
    );
    clouds(&mut c, &mut rng, 72, 0xce6578, 0xffc184);
    ridge(
        &mut c,
        &mut rng,
        &[
            (0, 54),
            (18, 33),
            (59, 64),
            (75, 58),
            (105, 78),
            (142, 57),
            (175, 79),
            (210, 67),
            (242, 80),
            (266, 74),
            (291, 79),
            (309, 71),
            (318, 75),
            (342, 59),
            (353, 61),
            (368, 54),
            (400, 39),
        ],
        0x5d3a68,
        0xd76566,
    );
    tower(&mut c, 354, 66, 3);
    for x in [8, 31, 43, 70, 327, 333, 340, 367, 376, 384, 396] {
        pine(&mut c, x, 67 + rng.pick(7), 10 + rng.pick(20), 0x593461);
    }
    clouds(&mut c, &mut rng, 85, 0x904b70, 0xffb977);
    clouds(&mut c, &mut rng, 97, 0x654169, 0xfa876b);
    clouds(&mut c, &mut rng, 112, 0x472e59, 0xc5798b);
    clouds(&mut c, &mut rng, 124, 0x522d5a, 0x9d5872);
    c.rect(0, 133, 400, 27, 0x412547);
    for i in 0..30 {
        let x = rng.pick(400);
        let y = 73 + rng.pick(42);
        let col = mix(c.sample(x, y), 0xffde98, 85);
        c.rect(x, y, 7 + i % 21, 1, col);
    }
    road(&mut c, &mut rng);
    pass(&mut c);
    c.light((292, 73), 70, 0xff8828, 0.63);
    grass(&mut c, &mut rng);
    maple(&mut c, &mut rng);
    c
}

/// A text-free 400 x 160 RGBA panel using the student and their chosen weapon.
pub fn journey_scene(avatar: [u8; 8], kit: Loadout) -> Vec<u8> {
    static SCENE: OnceLock<Image> = OnceLock::new();
    let mut c = SCENE.get_or_init(scenery).clone();
    student(&mut c, avatar);
    floating_weapon(&mut c, kit);
    c.rgba
}

fn student(c: &mut Image, parts: [u8; 8]) {
    let skin = portraits::skin(parts);
    c.oval(104, 138, 34, 3, 0xb9604b);
    c.oval(79, 140, 37, 2, 0xa3534c);
    c.oval(66, 142, 20, 1, 0x8a404c);
    c.location(110, 87, 0, 5);
    // Two ends of a red scarf, pulled away from the pass by a headwind.
    for j in [1, 0] {
        for n in 0..71 {
            let t = n as f32 / 71.;
            let k = t * 7.8 + j as f32 * 0.66;
            let x = -9 - n;
            let y = round(k.sin() * 6. - (15 - 6 * j) as f32 * t) + 4 * j;
            let h = 9 - round(7. * t) + (2. * k.cos()) as i32;
            c.rect(x, y, 1, h + 2, 0x62203f);
            c.rect(
                x,
                y + 1,
                1,
                h,
                if k.cos() > 0. { 0xef3a39 } else { 0xb12341 },
            );
            c.rect(x, y, 1, 1, 0xff9550);
        }
    }
    // A lifted back foot and a planted front sneaker.
    for (u, v, x, y) in [(-10, 23, -24, 40), (4, 24, 13, 42)] {
        c.line(u, v, x, y, 9, INK);
        c.line(u + 1, v, x + 1, y, 7, 0x283966);
        c.line(u + 6, v, x + 6, y, 2, 0x8198bc);
        if x < 0 {
            c.rect(x - 1, y + 1, 1, 7, INK);
            c.rect(x + 13, y + 5, 1, 7, INK);
            for j in 0..13 {
                let h = y + 1 + j / 3;
                c.rect(x + j, h, 1, 7, INK);
                c.rect(x + j, h + 1, 1, 4, if j < 7 { 0xaea4b3 } else { 0xffe6b8 });
                c.rect(x + j, h + 4, 1, 1, PEARL);
            }
            c.rect(x + 4, y + 3, 3, 1, 0xec663e);
            continue;
        }
        c.rect(x - 1, y, 11, 6, INK);
        c.rect(x - 1, y + 4, 15, 5, INK);
        c.rect(x, y + 2, 9, 5, 0xaea4b3);
        c.rect(x + 4, y + 3, 7, 4, 0xffe6b8);
        c.rect(x, y + 6, 13, 1, PEARL);
        c.rect(x + 6, y + 2, 3, 1, 0xec663e);
    }
    // The books poke out above the flap. A star charm hangs below it.
    c.rect(-28, 2, 20, 26, INK);
    c.rect(-29, 4, 20, 23, INK);
    c.rect(-31, 6, 23, 19, INK);
    c.rect(-29, 6, 18, 18, 0x6b3450);
    c.rect(-26, 3, 12, 8, 0xb55642);
    c.rect(-26, -2, 5, 13, 0x3a85a2);
    c.rect(-25, -1, 2, 9, 0xf3dfc4);
    c.rect(-20, -5, 6, 10, 0xc74540);
    c.rect(-19, -4, 3, 8, 0xffdfac);
    c.rect(-30, 8, 16, 9, INK);
    c.rect(-29, 9, 15, 6, 0xb95434);
    c.rect(-29, 9, 14, 1, 0xffae54);
    c.rect(-26, 14, 4, 5, 0xf4964d);
    c.rect(-25, 15, 2, 2, 0x6b3450);
    c.rect(-28, 21, 12, 3, 0x9d473b);
    c.line(-30, 14, -34, 21, 1, 0xffb548);
    star(c, -34, 22, 3, SUN);
    // Blue and white school jacket with a shoulder strap.
    c.rect(-13, 1, 25, 29, INK);
    c.rect(-10, 0, 21, 25, 0x385b93);
    c.rect(-9, 5, 20, 12, 0xffe7c3);
    c.rect(4, 6, 2, 21, 0xc5d5e4);
    c.rect(-10, 25, 20, 3, 0x274072);
    c.rect(-9, 25, 18, 1, 0x7288bd);
    c.rect(10, 5, 1, 18, SUN);
    c.line(-12, 2, -4, 20, 4, 0x653447);
    c.line(-11, 2, -3, 20, 2, 0xba6550);
    c.line(-13, 6, -15, 18, 8, INK);
    c.line(-15, 18, -6, 13, 8, INK);
    c.line(-12, 7, -14, 18, 6, 0x335393);
    c.line(-14, 18, -5, 14, 6, 0x476faf);
    c.line(-12, 8, -13, 17, 2, 0xe7d5c1);
    c.line(-13, 18, -4, 13, 2, 0xe7d5c1);
    c.rect(-7, 10, 8, 8, INK);
    c.rect(-6, 11, 6, 6, skin);
    c.rect(-5, 11, 4, 2, 0xffdfb9);
    c.rect(-5, 15, 5, 1, 0xdd815b);
    // Open palm under the hovering weapon.
    c.line(7, 6, 13, 14, 8, INK);
    c.line(13, 14, 24, 11, 8, INK);
    c.line(8, 6, 14, 14, 6, 0x4163a0);
    c.line(14, 14, 24, 12, 6, 0x517ab6);
    c.line(9, 6, 15, 14, 3, 0xfff3d0);
    c.line(15, 14, 25, 11, 3, 0xffeaca);
    c.rect(27, 11, 10, 6, INK);
    c.rect(34, 8, 6, 6, INK);
    c.rect(28, 12, 8, 4, skin);
    c.rect(34, 9, 5, 4, skin);
    c.rect(31, 10, 4, 3, 0xffdcac);
    c.rect(36, 9, 3, 1, SUN);
    c.rect(-14, -3, 27, 10, INK);
    c.rect(-13, -2, 25, 8, 0xb82846);
    c.rect(-9, -1, 22, 5, 0xe53737);
    c.rect(0, 4, 10, 1, 0xff8452);
    c.rect(10, 0, 2, 3, SUN);
    c.location(112, 87, 0, 8);
    portraits::head(c, parts, true, false);
    c.reset();
    c.light((135, 56), 31, 0xff822d, 0.52);
}

fn floating_weapon(c: &mut Image, kit: Loadout) {
    let tier = kit.tier.min(5);
    let (x, y) = (185, 57);
    let color = crate::armory::COLORS[tier];
    let tint = if tier == 0 { SUN } else { color };
    c.light((x, y), 47, tint, 0.69);
    c.light((x, y + 7), 30, SUN, 0.63);
    if tier > 0 {
        for i in 0..2 {
            for d in 0..(28 + 17 * tier) {
                let a = i as f32 * PI + 0.68 + d as f32 * 0.026;
                let r = 33. + (d as f32 * 0.12).cos();
                let (u, v) = (x + round(r * a.cos()), y + round(r * a.sin()));
                let col = mix(c.sample(u, v), tint, 235 - d as i32 * 2);
                c.rect(u, v, 1, 1, col);
            }
        }
    }
    if tier == 5 {
        for i in 0..16 {
            let a = i as f32 * TAU / 16.;
            let out = if i % 4 == 0 {
                46.
            } else if i % 2 == 0 {
                40.
            } else {
                36.
            };
            for r in 30..round(out) {
                let (u, v) = (x + round(a.cos() * r as f32), y + round(a.sin() * r as f32));
                let col = mix(c.sample(u, v), PEARL, 230 - (r - 30) * 11);
                c.rect(u, v, 1, 1, col);
            }
            star(
                c,
                x + round(a.cos() * 34.),
                y + round(a.sin() * 34.),
                if i % 4 == 0 { 4 } else { 1 },
                SUN,
            );
        }
    }
    let icon = mastery_icon(kit.weapon, tier);
    c.location(x, y, 0, 8);
    for (i, p) in icon.as_chunks::<4>().0.iter().enumerate() {
        if p[3] == 255 {
            c.rect(
                (i % 40) as i32 - 20,
                (i / 40) as i32 - 20,
                1,
                1,
                Color::from_be_bytes([0, p[0], p[1], p[2]]),
            );
        }
    }
    c.reset();
    for i in 0..19 {
        let k = i as f32 / 19.;
        let (a, b) = (148 + round(38. * k), 96 - round(k * k * 28.));
        let dx = round((k * 10.).sin() * 5.);
        if i % 4 == 0 {
            star(c, a + dx, b, 2, tint)
        } else {
            c.rect(a + dx, b, 1, 1, PEARL);
        }
    }
    c.light((149, 94), 13, tint, 0.74);
    for (i, (x, y)) in [
        (81, 32),
        (227, 44),
        (145, 117),
        (63, 102),
        (224, 81),
        (255, 15),
        (168, 12),
        (27, 27),
        (205, 101),
        (317, 117),
        (202, 22),
        (150, 32),
    ]
    .into_iter()
    .enumerate()
    .take(2 + tier * 2)
    {
        star(
            c,
            x,
            y,
            2 + (i % 3) as i32,
            if i % 2 == 0 { tint } else { SUN },
        );
    }
}

fn maple(c: &mut Image, rng: &mut Noise) {
    // The morning catches the outer tips of the old maple canopy.
    for (a, b, x, y, w) in [
        (-7, 112, 2, 74, 10),
        (2, 74, 14, 46, 9),
        (14, 46, 13, 21, 7),
        (12, 49, 27, 27, 5),
        (27, 28, 54, 12, 3),
        (41, 21, 58, 22, 2),
        (8, 54, 37, 42, 3),
        (28, 45, 42, 33, 2),
        (14, 38, 2, 24, 4),
        (4, 20, 47, 4, 6),
        (44, 4, 76, 10, 3),
        (75, 10, 91, 6, 1),
        (59, 9, 72, 15, 2),
        (14, 51, 6, 32, 5),
    ] {
        c.line(a, b, x, y, w, INK);
        c.line(a + w - 1, b, x + w - 1, y, 1, 0x833353);
        if w > 4 {
            c.line(a + 2, b + 1, x + 3, y, 2, 0x45204a);
        }
    }
    for (x, y, w) in [
        (1, 2, 35),
        (22, 4, 29),
        (43, 7, 20),
        (75, 0, 26),
        (13, 25, 17),
        (55, 12, 13),
        (32, 17, 11),
        (39, 35, 9),
        (3, 47, 14),
        (65, 16, 9),
        (92, 5, 8),
    ] {
        for _ in 0..w {
            let (a, b) = (x - w + rng.pick(2 * w), y - 7 + rng.pick(14));
            let k = 3 + rng.pick(6);
            c.oval(a, b, k, k / 2, 0x53204a);
            c.oval(
                a + 1,
                b + 2,
                k - 1,
                k / 3,
                if rng.pick(2) == 0 { 0x93314a } else { 0x782044 },
            );
            for _ in 0..4 {
                c.rect(
                    a + rng.pick(k + 1),
                    b + 2 + rng.pick(3),
                    2 + rng.pick(3),
                    1,
                    if rng.pick(4) == 0 { 0xff9048 } else { 0xda4041 },
                );
            }
        }
    }
    for (x, y) in [
        (32, 58),
        (48, 50),
        (66, 29),
        (72, 43),
        (117, 19),
        (144, 33),
        (77, 51),
        (53, 116),
        (20, 93),
        (109, 6),
        (153, 128),
        (247, 115),
        (345, 81),
    ] {
        c.line(x, y, x + 4, y - 2, 2, 0xc33b3c);
        c.rect(x + 2, y - 2, 2, 2, 0xf9783d);
        c.rect(x + 4, y - 2, 2, 1, SUN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory::REQUIRED;
    use std::collections::HashSet;

    #[test]
    fn journey_keeps_the_student_and_their_weapon_at_every_stage() {
        let avatar = [3, 1, 2, 0, 1, 0, 3, 1];
        let other = [1, 3, 2, 1, 0, 4, 2, 3];
        let face = |scene: &[u8]| {
            scene
                .chunks_exact(400 * 4)
                .skip(44)
                .take(40)
                .flat_map(|row| &row[94 * 4..130 * 4])
                .copied()
                .collect::<Vec<_>>()
        };
        let kit = Loadout::new(57, 1);
        let mut pictures = HashSet::new();
        let expected = face(&journey_scene(avatar, kit));
        assert_ne!(face(&journey_scene(other, kit)), expected);
        for effort in REQUIRED {
            for id in [0, 57, 143] {
                let loadout = Loadout::new(id, 1).with_effort(effort);
                let scene = journey_scene(avatar, loadout);
                assert_eq!(scene.len(), 400 * 160 * 4);
                assert_eq!(scene, journey_scene(avatar, loadout));
                assert_eq!(face(&scene), expected);
                assert!(scene.chunks_exact(4).all(|p| p[3] == 255));
                assert!(pictures.insert(scene));
            }
        }
    }
}
