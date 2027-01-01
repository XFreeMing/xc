//! Sunset at Luoxia Ford, painted once at the internal pixel resolution.
use super::*;

pub(super) struct Noise(pub(super) u32);
impl Noise {
    pub(super) fn pick(&mut self, max: i32) -> i32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as i32 % max
    }
}

fn ridge(c: &mut Image, rng: &mut Noise, pts: &[(i32, i32)], base: Color, light: Color) {
    let mut wav = 0;
    for pair in pts.windows(2) {
        let [(ax, ay), (bx, by)] = [pair[0], pair[1]];
        for x in ax..bx {
            if rng.pick(3) > 0 {
                wav = (wav + rng.pick(3) - 1).clamp(-2, 2);
            }
            let y = ay + (by - ay) * (x - ax) / (bx - ax) + wav;
            // A narrow rim catches the light along the sun-facing ridge.
            // Stepped facets descend away from the crest in groups, so the
            // layers stay legible even behind a full row of fighters.
            let lit = (by - ay) * (240 - x) > 0;
            let face = (bx - x).min(x - ax) * 2 / 3 + 2 + wav;
            let sign = if x < 240 { 1 } else { -1 };
            let haze_at_x = (91 - (240 - x).abs()).max(0);
            let rim = mix(light, 0xffd591, 116);
            for row in y..84 {
                let depth = row - y;
                let vein = (x + sign * (row * 2 / 3)).rem_euclid(17);
                let col = match (lit, depth, vein) {
                    (true, 0, 2..=16) => rim,
                    (true, d, v) if d < face + v / 4 => light,
                    (true, d, 10..=16) if d < face + 9 => mix(base, light, 120),
                    (false, d, 0..=2) if d < face => mix(base, light, 78),
                    _ => base,
                };
                let haze = (row - 46).max(0) * 2 + haze_at_x;
                c.rect(x, row, 1, 1, mix(col, 0xffc58e, haze));
            }
        }
    }
}

pub(super) fn tower(c: &mut Image, x: i32, y: i32, n: i32) {
    let dark = 0x563454;
    let wall = 0x9d5365;
    let edge = 0xea875e;
    for i in 0..n {
        let w = 11 - i * 2;
        let b = y - i * 9;
        c.rect(x - w + 4, b - 7, 2 * w - 7, 9, dark);
        c.rect(x - w + 5, b - 5, 2 * w - 9, 5, wall);
        c.rect(x - w + 5, b - 5, w - 6, 5, 0x783d59);
        c.rect(x + w - 4, b - 5, 1, 5, edge);
        c.rect(x - w + 3, b - 1, 2 * w - 5, 1, dark);
        c.rect(x - 1, b - 1, w - 1, 1, 0xcf6f58);
        for v in (-(w - 5) / 3..=(w - 5) / 3).map(|v| v * 3) {
            c.rect(x + v - 1, b - 4, 2, 3, dark);
            c.rect(x + v, b - 4, 1, 3, 0xffce82);
            c.rect(x + v, b - 2, 1, 1, edge);
        }
        for j in 0..4 {
            c.rect(x - w + j * 2, b - 7 - j, 2 * w + 1 - j * 4, 1, dark);
            c.rect(x, b - 7 - j, w - j * 2, 1, 0x88445a);
            c.rect(x + w - j * 2, b - 7 - j, 2, 1, edge);
        }
        c.rect(x - w - 1, b - 7, 2 * w + 3, 1, dark);
        c.rect(x - w + 1, b - 6, 2 * w - 1, 1, 0xb95f5c);
        c.rect(x, b - 6, w, 1, edge);
        for d in [-1, 1] {
            c.line(x + d * (w - 2), b - 7, x + d * (w + 2), b - 8, 1, dark);
            c.rect(x + d * (w + 2), b - 10, 1, 3, dark);
            c.rect(x + d * (w + 2), b - 10, 1, 1, 0xffce7a);
            let bell = x + d * (w - 1);
            c.rect(bell, b - 5, 1, 4, 0xac5555);
            c.rect(bell - 1, b - 4, 3, 1, edge);
            c.rect(bell, b - 4, 1, 2, 0xffdc89);
        }
    }
    c.rect(x - 1, y - n * 9 - 4, 3, 4, dark);
    c.rect(x, y - n * 9 - 10, 1, 9, dark);
    c.rect(x + 1, y - n * 9 - 6, 1, 5, edge);
    c.rect(x - 1, y - n * 9 - 7, 3, 1, dark);
    c.rect(x, y - n * 9 - 11, 1, 1, 0xffdb8a);
}

// Both pennants fly with the wind towards the left side of the screen.
fn pennant(c: &mut Image, x: i32, y: i32, side: usize) {
    let (fabric, fold, rim) = if side == 0 {
        (0xac3045, 0x822947, 0xff9b56)
    } else {
        (0x565395, 0x473e76, 0x9ca1ce)
    };
    let d = if side == 0 { -1 } else { 1 };
    for i in 1..=14 {
        let wave = match i {
            4..=6 => -1,
            10..=12 => 1,
            _ => 0,
        };
        let h = 4 - i / 5;
        let u = x + i * d;
        c.rect(u, y + wave, 1, h, if i < 7 { fabric } else { fold });
        if i < 9 {
            c.rect(u, y + wave, 1, 1, rim);
        }
    }
}
pub(super) fn pine(c: &mut Image, x: i32, y: i32, h: i32, col: Color) {
    c.rect(x, y - h, 1, h, col);
    for i in 2..h - 2 {
        let l = 1 + (i % 4 + i / 3) * 2 / 3;
        c.rect(x - l, y - h + i, 2 * l + 1, 1, col);
    }
}

fn tree(c: &mut Image, r: &mut Noise, i: usize) {
    let shade = if i == 1 {
        [0x2c294d, 0x47365e, 0x735076, 0x975c81, 0xce7588, 0xfa9b89]
    } else {
        [0x3e203b, 0x6b2c42, 0x992e3f, 0xc34447, 0xed6046, 0xff9762]
    };
    for (x, y, a, b, w) in [
        (-10, 98, 9, 72, 14),
        (6, 74, 4, 46, 11),
        (6, 51, 22, 39, 8),
        (9, 63, 30, 53, 5),
        (24, 54, 44, 56, 3),
        (27, 55, 41, 39, 3),
        (35, 44, 60, 34, 2),
        (20, 42, 38, 22, 5),
    ] {
        for j in 0..w {
            c.line(
                x + j,
                y,
                a + j,
                b,
                1,
                if j < w * 3 / 4 { 0x322138 } else { 0x703348 },
            );
        }
    }
    for _ in 0..42 {
        let x = r.pick(78) - 8;
        let y = 14 + r.pick(26) + round(9. * (x as f32 * 0.13).cos());
        c.oval(
            x,
            y,
            5 + r.pick(9),
            4 + r.pick(6),
            shade[1 + r.pick(2) as usize],
        );
        c.oval(
            x + 1,
            y - 3,
            6 + r.pick(5),
            2 + r.pick(5),
            shade[2 + r.pick(3) as usize],
        );
        for _ in 0..8 {
            c.rect(
                x - 9 + r.pick(22),
                y - 8 + r.pick(15),
                r.pick(3) + 1,
                r.pick(2) + 1,
                shade[r.pick(6) as usize],
            );
        }
    }
    // Rim-lit boughs on the inside edge of the canopy. These little leaf
    // clusters share a direction with the distant clouds.
    for (x, y, w) in [
        (3, 47, 10),
        (22, 29, 17),
        (31, 43, 14),
        (47, 38, 13),
        (57, 29, 18),
        (64, 23, 13),
        (8, 36, 9),
        (28, 49, 8),
    ] {
        c.rect(x - 2, y, w, 2, shade[1]);
        c.rect(x, y - 2, w, 2, shade[3]);
        c.rect(x + 4, y - 3, w - 5, 2, shade[4]);
        c.rect(x + w, y - 2, 2, 1, shade[4]);
        c.rect(x + w - 2, y - 4, 4, 1, shade[5]);
        c.rect(x + w + 5, y - 2, 2, 1, shade[5]);
    }
    // Small windblown clusters break up the canopy against the open sky.
    for (x, y, w) in [
        (9, 31, 13),
        (26, 19, 11),
        (47, 27, 8),
        (63, 17, 8),
        (74, 12, 6),
    ] {
        c.oval(x, y, w, 4, shade[2]);
        c.oval(x + 1, y - 3, w - 2, 3, shade[3]);
        c.rect(x + 1, y - 5, w - 3, 1, shade[4]);
        c.rect(x + w - 1, y - 3, 3, 1, shade[5]);
        c.rect(x + w + 1, y + 1, 2, 1, shade[4]);
    }
    for _ in 0..17 {
        let x = r.pick(84);
        let y = 86 + r.pick(13);
        c.oval(
            x,
            y,
            5 + r.pick(9),
            3 + r.pick(5),
            shade[r.pick(3) as usize],
        );
        for _ in 0..6 {
            c.rect(
                x - 8 + r.pick(20),
                y - 6 + r.pick(6),
                r.pick(3) + 1,
                1,
                shade[1 + r.pick(5) as usize],
            );
        }
    }
    for _ in 0..18 {
        c.rect(
            r.pick(94),
            40 + r.pick(44),
            1 + r.pick(2),
            1,
            shade[3 + r.pick(3) as usize],
        );
    }
}
pub(super) fn sunset() -> Image {
    let mut c = Image::blank(480, 132);
    let mut r = Noise(7917);
    let stops = [
        (0, 0x474886),
        (19, 0x945896),
        (43, 0xf68a7a),
        (66, 0xffc97f),
        (93, 0xfbe1a5),
    ];
    for seg in stops.windows(2) {
        let (y0, a) = seg[0];
        let (y1, b) = seg[1];
        for y in y0..y1 {
            let color = mix(a, b, (y - y0) * 255 / (y1 - y0));
            c.rect(0, y, 480, 1, color);
            for x in 150..330 {
                let d = (x - 240) * (x - 240) + (y - 56) * (y - 56);
                if d < 4900 {
                    let glow = (4900 - d) * (4900 - d) / 125000;
                    c.rect(x, y, 1, 1, mix(color, 0xffda87, glow));
                }
            }
        }
    }
    for _ in 0..68 {
        let x = r.pick(480);
        let y = r.pick(67) + 4;
        let fill = if y > 39 { 0xffd89c } else { 0xee968b };
        let len = 8 + r.pick(43);
        let base = c.sample(x, y);
        let color = mix(base, fill, r.pick(93) + 40);
        c.rect(x, y, len, 1, color);
        c.rect(x + len / 4, y - 2, len / 2, 2, color);
        if r.pick(3) == 1 {
            c.rect(x + len * 3 / 7, y - 3, len / 6, 1, color);
        }
    }
    // Long, gold-edged wisps on either side of the open disk.
    for (x, y, len) in [
        (90, 18, 67),
        (144, 31, 62),
        (166, 23, 51),
        (218, 35, 25),
        (260, 27, 36),
        (291, 19, 43),
        (318, 28, 65),
        (364, 16, 22),
    ] {
        let sky = c.sample(x, y);
        let pink = mix(sky, 0xffa48a, 140);
        let lit = mix(sky, 0xffd18c, 165);
        c.rect(x + 5, y - 1, len - 6, 1, pink);
        c.rect(x + 9, y - 2, len / 2, 1, pink);
        c.rect(x, y, len, 1, lit);
        c.rect(x + len - 5, y + 1, 8, 1, pink);
        c.rect(x + len + 7, y + 1, 4, 1, lit);
    }
    c.oval(240, 56, 20, 20, 0xffd388);
    c.oval(240, 56, 19, 19, 0xffe999);
    for j in -18..=18 {
        let half = round(((18 * 18 - j * j) as f32).sqrt());
        let disc = mix(0xffffe4, 0xffe797, (j + 18) * 7);
        c.rect(240 - half, 56 + j, half * 2 + 1, 1, disc);
    }
    for i in 0..5 {
        c.rect(201 + r.pick(23), 56 + i * 4, 10 + r.pick(37), 1, 0xffcd88);
        c.rect(252 - r.pick(14), 53 + i * 4, 19 + r.pick(16), 1, 0xffda90);
    }
    ridge(
        &mut c,
        &mut r,
        &[
            (0, 40),
            (94, 36),
            (119, 40),
            (134, 36),
            (152, 53),
            (166, 46),
            (175, 47),
            (193, 41),
            (201, 48),
            (208, 46),
            (232, 64),
            (241, 70),
            (266, 54),
            (281, 55),
            (304, 38),
            (310, 44),
            (356, 34),
            (480, 45),
        ],
        0xe08474,
        0xffb77d,
    );
    ridge(
        &mut c,
        &mut r,
        &[
            (0, 42),
            (96, 43),
            (139, 55),
            (151, 48),
            (178, 63),
            (188, 55),
            (206, 65),
            (218, 65),
            (240, 79),
            (253, 76),
            (266, 65),
            (272, 67),
            (282, 56),
            (298, 58),
            (336, 39),
            (360, 55),
            (480, 36),
        ],
        0xbf5a70,
        0xf69372,
    );
    for _ in 0..24 {
        let x = 104 + r.pick(272);
        let y = 58 + r.pick(18);
        let haze = mix(c.sample(x, y), 0xffde9a, 76);
        c.rect(x, y, 9 + r.pick(35), 1, haze);
    }
    ridge(
        &mut c,
        &mut r,
        &[
            (0, 27),
            (86, 34),
            (113, 56),
            (127, 51),
            (158, 70),
            (173, 64),
            (187, 72),
            (214, 74),
            (245, 87),
            (286, 72),
            (302, 73),
            (336, 53),
            (348, 58),
            (384, 26),
            (480, 47),
        ],
        0x8e4a6a,
        0xce6b6b,
    );
    for side in 0..2 {
        c.location(if side == 1 { 480 } else { 0 }, 0, side, 5);
        let (a, base, floors) = if side == 1 {
            (144, 71, 2)
        } else {
            (151, 68, 3)
        };
        tower(&mut c, a, base, floors);
        pennant(&mut c, a, base - floors * 9 - 9, side);
        tower(&mut c, 89, 75, 2);
        for x in [63, 106, 126] {
            tower(&mut c, x, 77 + r.pick(5), 1);
        }
        for x in 0..232 {
            let h =
                69 + round((x as f32 * 0.083).sin() * 2.) + (x - a).max(0) * 24 / 100 + r.pick(3);
            let col = mix(0x633d61, 0xe6917a, (x - 125) * 2);
            c.rect(x, h, 1, 100 - h, col);
            if r.pick(4) == 0 {
                pine(&mut c, x, h + 1, 4 + r.pick(7), col);
            }
        }
        // A broken shoreline of tiled roofs, fading into the light.
        for (i, (x, y, w)) in [
            (125, 75, 15),
            (150, 77, 13),
            (176, 78, 11),
            (191, 80, 8),
            (207, 81, 6),
        ]
        .into_iter()
        .enumerate()
        {
            let y = y + ((side + i) % 2) as i32;
            let fog = (x - 115) * 2;
            let tiles = mix(0x472d4a, 0xe38c70, fog);
            let sun = mix(0xbb605f, 0xffad74, fog);
            let wall = mix(tiles, sun, 43);
            c.rect(x - w + 3, y - 1, 2 * w - 5, 84 - y, wall);
            c.rect(x - w, y - 2, 2 * w + 1, 1, tiles);
            c.rect(x - w + 3, y - 3, 2 * w - 5, 1, tiles);
            c.rect(x - w / 2, y - 4, w + 1, 1, tiles);
            c.rect(x + w / 2, y - 3, w / 2 - 2, 1, sun);
            c.rect(x - 1, y - 4, w / 2 + 2, 1, sun);
            for d in [-1, 1] {
                c.rect(x + d * w, y - 3, 1, 1, tiles);
            }
            for v in (-w + 4..w - 3).step_by(4) {
                c.rect(x + v, y, 1 + (i % 2) as i32, 1, sun);
            }
        }
    }
    c.reset();
    for k in 0..20 {
        let y = 83 + k;
        let tint = mix(0xe67f65, 0x784365, k * 13);
        c.rect(0, y, 480, 1, tint);
        for side in 0..2 {
            let x = 206 + (k / 3 + side) % 3 * 3;
            let bank = mix(0x674361, tint, 100 + k * 7);
            c.rect(if side == 0 { 0 } else { 480 - x }, y, x, 1, bank);
        }
        for _ in 0..12 {
            c.rect(
                142 + r.pick(190),
                y,
                2 + r.pick(16),
                1,
                mix(tint, 0xffcf85, r.pick(110)),
            );
        }
        // Fragment the reflection into longer glints towards the viewer.
        let half = 9 + r.pick(9) + k / 2;
        c.rect(240 - half, y, half * 2, 1, 0xff9e64);
        c.rect(237 - r.pick(14), y, 15 + r.pick(10), 1, 0xffc874);
        c.rect(240 - r.pick(9), y, 3 + r.pick(10), 1, 0xfff3aa);
        if k % 3 == 2 {
            c.rect(225 + k % 7, y, k + 6, 1, 0xffab62);
        }
    }
    for (x, y, s) in [
        (191, 36, 3),
        (201, 41, 2),
        (211, 37, 1),
        (272, 44, 2),
        (285, 40, 3),
        (294, 34, 2),
    ] {
        c.line(x - s, y - 1, x, y + 1, 1, 0x794357);
        c.line(x, y + 1, x + s, y - 1, 1, 0x794357);
    }
    for side in 0..2 {
        c.location(if side == 1 { 480 } else { 0 }, 0, side, 5);
        for x in 0..215 {
            let h = 78 + (x * x * 69) / 100000 + round((x as f32 * 0.1).sin() * 2.) + r.pick(4);
            c.rect(x, h, 1, 103 - h, 0x453359);
            if r.pick(5) == 0 {
                pine(&mut c, x, h + 1, 5 + r.pick(10), 0x453359);
            }
        }
        tree(&mut c, &mut r, side);
    }
    c.reset();
    bridge(&mut c, &mut r);
    c
}

fn bridge(c: &mut Image, r: &mut Noise) {
    // Copper post caps and a low rail leave the water visible through the center.
    c.rect(0, 93, 480, 3, 0x563041);
    c.rect(0, 93, 480, 1, 0xc66d4d);
    c.rect(0, 94, 480, 1, 0x983f43);
    c.rect(0, 99, 480, 3, 0x573348);
    c.rect(0, 99, 480, 1, 0xbc684b);
    for x in 0i32..480 {
        let glare = 230 - 2 * (x - 240).abs();
        c.rect(x, 93, 1, 1, mix(0xc66d4d, 0xffe58f, glare));
        c.rect(x, 99, 1, 1, mix(0x8b4849, 0xff9c56, glare));
    }
    for j in -8i32..8 {
        let x = 256 + j * 32;
        let dir = (240 - x).signum();
        for d in [-1, 1] {
            c.line(x + d * 3, 98, x + d * 5, 96, 1, 0x773048);
            c.rect(x + d * 3, 96, 1, 1, 0xb85b49);
        }
        c.rect(x - 2, 90, 5, 12, 0x482a40);
        c.rect(x - 1, 92, 3, 9, 0x843841);
        c.rect(x + dir, 92, 1, 8, 0xc05441);
        c.rect(x + dir * 2, 92, 1, 8, 0xfe9e52);
        c.rect(x - 3, 89, 7, 3, 0x673245);
        c.rect(x - 3, 89, 7, 1, 0xffbe65);
        c.rect(x - 2, 88, 5, 1, 0xe3754b);
        c.rect(x - 1, 87, 3, 1, 0xffd076);
        c.rect(x, 86, 1, 2, 0xffe997);
        c.rect(x + dir * 2, 89, 2, 1, 0xffeda5);
        c.rect(x - 2, 90, 5, 1, 0xba5740);
        c.rect(x - 3, 100, 7, 2, 0x4d2a3f);
        c.rect(x - 2, 100, 5, 1, 0xb26449);
    }

    // Three rows of boards broaden toward the viewer. Keep the center warm
    // and the shaded ends subdued so every silhouette reads against the deck.
    for (row, (y, h)) in [(102, 4), (106, 5), (111, 6)].into_iter().enumerate() {
        for x in 0i32..480 {
            let distance = (x - 240).abs();
            let glare = (143 - distance).max(0) + (76 - distance * 2).max(0);
            let wood = [0x904644, 0xb05643, 0x9b4343][row];
            let surface = mix(wood, 0xffbc61, glare);
            c.rect(x, y, 1, h, surface);
            c.rect(x, y, 1, 1, mix(0x683446, 0xbc5248, glare));
            c.rect(x, y + 1, 1, 1, mix(surface, 0xffdc8b, 43 + glare / 3));
        }
        for _ in 0..45 {
            let x = r.pick(480);
            let y = y + 1 + r.pick(h - 1);
            let col = if r.pick(3) == 0 { 0x612840 } else { 0xffd87a };
            c.rect(x, y, 2 + r.pick(12), 1, mix(c.sample(x, y), col, 65));
        }
        let width = 39 + row as i32 * 8;
        for j in -7..7 {
            let x = 240 + j * width + if row == 1 { 0 } else { width / 2 };
            let shift = (x - 240) * (h - 2) / 74;
            c.line(x, y + 1, x + shift, y + h - 1, 1, 0x783947);
            c.rect(x + shift + 3, y + h - 2, 1, 1, 0x873e42);
        }
    }
    c.rect(0, 117, 480, 15, 0x342238);
    c.rect(0, 117, 480, 1, 0xffaa5c);
    c.rect(0, 118, 480, 2, 0x893840);
    c.rect(0, 121, 480, 1, 0xb15944);
    for x in (0..480).step_by(32) {
        c.rect(x + 1, 122, 31, 6, 0x583045);
        c.rect(x + 2, 122, 29, 1, 0x7e3d47);
        c.rect(x + 17, 129, 31, 3, 0x532d40);
        c.rect(x + 19, 129, 26, 1, 0x713544);
        // Carved fittings, one centered directly below each post.
        c.rect(x - 5, 119, 11, 3, 0x381d37);
        c.rect(x - 3, 122, 7, 3, 0x381d37);
        c.rect(x - 4, 119, 9, 1, 0xc3694c);
        c.rect(x - 3, 120, 7, 1, 0x953e3b);
        c.rect(x - 2, 121, 5, 2, 0x783444);
        c.rect(x - 1, 122, 3, 1, 0xd6754b);
        c.rect(x, 121, 1, 3, 0xffb964);
    }
}
