//! Sunset at Luoxia Ford, painted once at the internal pixel resolution.
use super::*;

struct Noise(u32);
impl Noise {
    fn pick(&mut self, max: i32) -> i32 {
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
            // Rock faces catch sunlight on the slope towards the water.
            let lit = (by - ay) * (240 - x) > 0;
            let face = if lit {
                (bx - x).min(x - ax) * 2 / 3 + 2 + wav
            } else {
                0
            };
            for row in y..84 {
                let mut col = if row < y + face { light } else { base };
                let haze = (row - 46).max(0) * 2 + (91 - (240 - x).abs()).max(0);
                col = mix(col, 0xffc58e, haze);
                c.rect(x, row, 1, 1, col);
            }
        }
    }
}

fn tower(c: &mut Image, x: i32, y: i32, n: i32) {
    let dark = 0x78415d;
    let wall = 0x9c5364;
    let edge = 0xe98564;
    for i in 0..n {
        let w = 11 - i * 2;
        let b = y - i * 9;
        c.rect(x - w + 4, b - 7, 2 * w - 7, 9, dark);
        c.rect(x - w + 5, b - 5, 2 * w - 9, 5, wall);
        c.rect(x + w - 4, b - 5, 1, 5, edge);
        for v in (-(w - 5) / 3..=(w - 5) / 3).map(|v| v * 3) {
            c.rect(x + v, b - 4, 1, 3, 0xffc781);
            c.rect(x + v, b - 2, 1, 1, edge);
        }
        for j in 0..4 {
            c.rect(x - w + j * 2, b - 7 - j, 2 * w + 1 - j * 4, 1, dark);
            c.rect(x + w - j * 2, b - 7 - j, 2, 1, edge);
        }
        c.rect(x - w - 1, b - 7, 2 * w + 3, 1, dark);
        c.rect(x - w + 1, b - 6, 2 * w - 1, 1, edge);
        for d in [-1, 1] {
            c.line(x + d * (w - 2), b - 7, x + d * (w + 2), b - 8, 1, dark);
            c.rect(x + d * (w + 2), b - 9, 1, 2, dark);
            c.rect(x + d * (w - 1), b - 5, 1, 2, 0xffc384);
        }
    }
    c.rect(x - 1, y - n * 9 - 4, 3, 4, dark);
    c.rect(x, y - n * 9 - 10, 1, 9, dark);
    c.rect(x - 1, y - n * 9 - 7, 3, 1, dark);
    c.rect(x, y - n * 9 - 11, 1, 1, 0xffdb8a);
}
fn pine(c: &mut Image, x: i32, y: i32, h: i32, col: Color) {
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
    for _ in 0..37 {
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
        (0, 0x5d548f),
        (19, 0xb17091),
        (43, 0xf5937b),
        (66, 0xffd088),
        (93, 0xfbe1a5),
    ];
    for seg in stops.windows(2) {
        let (y0, a) = seg[0];
        let (y1, b) = seg[1];
        for y in y0..y1 {
            let color = mix(a, b, (y - y0) * 255 / (y1 - y0));
            c.rect(0, y, 480, 1, color);
            for x in 150..330 {
                let d = (x - 240) * (x - 240) + (y - 54) * (y - 54);
                if d < 4225 {
                    c.rect(x, y, 1, 1, mix(color, 0xffd68f, 175 - d / 25));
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
    c.oval(240, 56, 19, 19, 0xffedaa);
    c.oval(240, 56, 18, 18, 0xfffbc8);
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
        0xf29777,
        0xffbd83,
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
        0xda7374,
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
        0xa4516c,
        0xd37775,
    );
    for side in 0..2 {
        c.location(if side == 1 { 480 } else { 0 }, 0, side, 5);
        let a = if side == 1 { 144 } else { 151 };
        tower(
            &mut c,
            a,
            if side == 1 { 71 } else { 68 },
            if side == 1 { 2 } else { 3 },
        );
        tower(&mut c, 89, 75, 2);
        for x in [63, 106, 126] {
            tower(&mut c, x, 77 + r.pick(5), 1);
        }
        for x in 0..232 {
            let h =
                69 + round((x as f32 * 0.083).sin() * 2.) + (x - a).max(0) * 24 / 100 + r.pick(3);
            let col = mix(0x794565, 0xe6917a, (x - 125) * 2);
            c.rect(x, h, 1, 100 - h, col);
            if r.pick(4) == 0 {
                pine(&mut c, x, h + 1, 4 + r.pick(7), col);
            }
        }
    }
    c.reset();
    for k in 0..20 {
        let y = 83 + k;
        let tint = mix(0xf4906a, 0x95506a, k * 13);
        c.rect(0, y, 480, 1, tint);
        for _ in 0..12 {
            c.rect(
                142 + r.pick(190),
                y,
                2 + r.pick(16),
                1,
                mix(tint, 0xffcf85, r.pick(110)),
            );
        }
        let half = 16 + r.pick(10) - k / 2;
        c.rect(240 - half, y, half * 2, 1, 0xffae73);
        c.rect(237 - r.pick(14), y, 15 + r.pick(10), 1, 0xffce7e);
        c.rect(240 - r.pick(9), y, 3 + r.pick(10), 1, 0xffe896);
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
    c.rect(0, 93, 480, 1, 0xed9554);
    c.rect(0, 94, 480, 1, 0x983f43);
    c.rect(0, 99, 480, 3, 0x573348);
    c.rect(0, 99, 480, 1, 0xbc684b);
    for j in -8i32..8 {
        let x = 256 + j * 32;
        let dir = (240 - x).signum();
        c.rect(x - 2, 90, 5, 12, 0x482a40);
        c.rect(x - 1, 92, 3, 9, 0x843841);
        c.rect(x + dir, 92, 1, 8, 0xc05441);
        c.rect(x + dir * 2, 92, 1, 8, 0xfe9e52);
        c.rect(x - 3, 89, 7, 3, 0x673245);
        c.rect(x - 3, 89, 7, 1, 0xffbe65);
        c.rect(x - 2, 88, 5, 1, 0xe3754b);
        c.rect(x - 1, 87, 3, 1, 0xffd076);
        c.rect(x - 3, 100, 7, 2, 0x4d2a3f);
        c.rect(x - 2, 100, 5, 1, 0xb26449);
    }

    // Three rows of boards broaden toward the viewer. Keep the center warm
    // and the shaded ends subdued so every silhouette reads against the deck.
    for (row, (y, h)) in [(102, 4), (106, 5), (111, 6)].into_iter().enumerate() {
        for x in 0i32..480 {
            let glare = (155 - (x - 240).abs()).max(0);
            let surface = mix([0x9e5749, 0xb46049, 0xa95746][row], 0xffb759, glare);
            c.rect(x, y, 1, h, surface);
            c.rect(x, y, 1, 1, mix(0x683446, 0xbc5248, glare));
            c.rect(x, y + 1, 1, 1, mix(surface, 0xffcd7d, 75));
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
    for x in (0..480).step_by(23) {
        c.rect(x, 122, 22, 6, 0x583045);
        c.rect(x + 1, 122, 20, 1, 0x7e3d47);
        c.rect(x + 11, 129, 22, 3, 0x532d40);
    }
}
