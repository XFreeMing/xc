//! Costume layers share anchor points between the fitting room and live battle.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Outfit {
    id: u8,
    // outline, shade, body, bright edge, light, contrasting inlay
    dyes: [Color; 6],
}

const DYES: [[Color; 6]; 9] = [
    [0x20192c, 0x662438, 0xc33531, 0xeb7650, 0xffefac, 0xe6a43a],
    [0x092936, 0x0e5352, 0x118875, 0x57d79a, 0xe3ffc5, 0xffcb58],
    [0x232457, 0x364d9c, 0x519de3, 0x95f6ff, 0xffffff, 0xc6c3ff],
    [0x451539, 0x9f1630, 0xf64224, 0xff9b1c, 0xfff4a7, 0xffdc35],
    [0x1c104e, 0x422092, 0x9037f4, 0xdc83ff, 0xfff5ff, 0x58ffff],
    [0x491745, 0xa12767, 0xf04e91, 0xffabc8, 0xffefdf, 0xffce50],
    [0x081936, 0x0e397f, 0x146ac7, 0x22d8df, 0xbffefd, 0xfcc56c],
    [0x160f3c, 0x2a2367, 0x5341ab, 0x9d8ff1, 0xffefb3, 0xffbb49],
    [0x26132c, 0x4d2a38, 0xc36521, 0xffac28, 0xfff7b8, 0xffdf65],
];

const WHITE: Color = 0xfffdf5;

fn star(c: &mut Image, x: i32, y: i32, r: i32, col: Color) {
    c.rect(x - r, y, 2 * r + 1, 1, col);
    c.rect(x, y - r, 1, r * 2 + 1, col);
    c.rect(x, y, 1, 1, WHITE);
}

impl Outfit {
    pub(super) fn new(id: u8) -> Option<Self> {
        (1..=8).contains(&id).then(|| Self {
            id,
            dyes: DYES[id as usize],
        })
    }

    fn flower(self, c: &mut Image, x: i32, y: i32) {
        let [ink, _, base, edge, lit, gold] = self.dyes;
        for (dx, dy) in [(0, -3), (3, -1), (2, 2), (-2, 2), (-3, -1)] {
            c.oval(x + dx, y + dy, 2, 2, ink);
            c.rect(x + dx - 1, y + dy - 1, 3, 3, edge);
            c.rect(x + dx - 1, y + dy - 1, 2, 1, lit);
            c.rect(x + dx, y + dy + 1, 1, 1, base);
        }
        c.rect(x - 1, y - 1, 3, 3, gold);
        c.rect(x, y, 1, 1, WHITE);
    }

    fn shard(self, c: &mut Image, x: i32, y: i32, tilt: i32, h: i32) {
        let [ink, dark, base, edge, lit, _] = self.dyes;
        for i in 0..h {
            let cx = x + i * tilt / h;
            let r = (i * 5 / h).min((h - i) * 7 / h).min(3);
            c.rect(cx - r - 1, y + i, 2 * r + 3, 1, ink);
            c.rect(
                cx - r,
                y + i,
                2 * r + 1,
                1,
                if i < h * 3 / 4 { base } else { dark },
            );
            c.rect(cx - r, y + i, r, 1, edge);
            c.rect(cx, y + i, 1, 1, lit);
        }
    }

    fn bolt(self, c: &mut Image, x: i32, y: i32, side: i32) {
        let [ink, _, base, _, lit, ice] = self.dyes;
        for (dy, w, col) in [(-1, 4, ink), (0, 3, base), (0, 2, ice), (0, 1, lit)] {
            let y = y + dy;
            c.line(x, y, x - 5 * side, y + 7, w, col);
            c.line(x - 5 * side, y + 7, x + side, y + 5, w, col);
            c.line(x + side, y + 5, x - 6 * side, y + 13, w, col);
        }
    }

    fn moon(self, c: &mut Image, x: i32, y: i32, r: i32) {
        let [ink, _, _, _, light, gold] = self.dyes;
        for j in -r..=r {
            let a = round(((r * r - j * j) as f32).sqrt());
            let b = round((((r - 1).pow(2) - (j + 1).pow(2)).max(0) as f32).sqrt());
            let w = (a + 2 - b).min(a * 2 + 1);
            c.rect(x - a - 1, y + j, w + 2, 1, ink);
            c.rect(x - a, y + j, w, 1, gold);
            c.rect(x - a, y + j, 1, 1, light);
        }
        star(c, x + 2, y - 1, 2, light);
    }

    // Taper both ends of a feather and give its upper edge a strong rim light.
    fn plume(self, c: &mut Image, tip: (i32, i32), root: (i32, i32), bend: i32) {
        let [ink, dark, base, edge, lit, accent] = self.dyes;
        let n = (root.0 - tip.0).abs().max(1);
        for i in 0..=n {
            let arch = i * (n - i) * 4;
            let x = tip.0 + i * (root.0 - tip.0).signum();
            let y = tip.1 + i * (root.1 - tip.1) / n + arch * bend / (n * n);
            let w = (arch * (if self.id == 8 { 8 } else { 6 }) / (n * n)).max(1);
            c.rect(x, y - 1, 1, w + 2, ink);
            c.rect(x, y, 1, w, if self.id == 8 { dark } else { base });
            c.rect(x, y, 1, if w > 3 { 2 } else { 1 }, edge);
            c.rect(x, y, 1, 1, if i * 3 < n { lit } else { accent });
            if w > 3 {
                c.rect(x, y + w - 1, 1, 1, dark);
            }
            if self.id == 8 && w > 2 {
                c.rect(x, y + 2, 1, 1, base);
                c.rect(x, y + w - 1, 1, 1, edge);
                if w > 5 {
                    c.rect(x, y + 3, 1, 1, if i % 4 == 0 { lit } else { edge });
                }
            }
        }
    }

    fn leaf(self, c: &mut Image, x: i32, y: i32, s: i32) {
        let [_, dark, _, edge, lit, _] = self.dyes;
        c.line(x, y, x - 5, y + s * 3, 2, dark);
        c.line(x, y, x - 5, y + s * 3, 1, edge);
        c.line(x - 2, y + s, x - 4, y + s * 2, 1, lit);
    }

    // Gold guardian coiling out of the pauldron. Each row is one pixel high.
    fn dragon(self, c: &mut Image, t: f32) {
        let [ink, dark, base, edge, lit, gold] = self.dyes;
        let nod = round((t * 2.7).sin() * 1.6);
        // The neck narrows as it bends into the cape. The moving shine follows
        // the scale rows, while the jaw and eye move together with the head.
        for i in 0..22 {
            let x = -14 - round(9. * (i as f32 * 0.14).sin());
            let y = -10 - i + nod;
            let r = 3 + i / 9;
            c.rect(x - r - 1, y, r * 2 + 3, 1, ink);
            c.rect(x - r, y, r * 2 + 1, 1, dark);
            c.rect(x - r, y, 2, 1, if i % 3 == 0 { base } else { gold });
            for j in 0..2 {
                let u = x - r + 3 + j * 3;
                let highlight = ((i + j * 2) as f32 - t * 11.).rem_euclid(20.) < 3.;
                c.rect(u, y, 3, 1, if i % 3 == j { base } else { edge });
                c.rect(u + 1, y, 1, 1, if highlight { lit } else { gold });
            }
            if i % 3 == 0 {
                c.line(x + r, y, x + r + 3, y - 3, 2, base);
                c.line(x + r, y, x + r + 3, y - 3, 1, gold);
            }
        }
        // Swept horns, luminous brow, open jaw, fangs and flowing beard.
        for (y, row) in [
            "..............L",
            "..........L..LG",
            "..........G.LG..L",
            "...........GGGGE",
            ".....L....GE..LLLG",
            "......GL.GG.LGGE.",
            ".....LELLGGLGEB..L",
            "....LGGEGGGGGLLGG",
            "....LEDDDLGGEGE..",
            ".LLLGDRRDDEGGGGLG",
            "LGDGGEDEGGELGGE.",
            "GEBGGGGGEELGGGLG",
            ".BDLLLEEBDGGEG.",
            "...LDDDDGGLGEB.",
            "......LGGLGEB.",
            "..EGGGGLBGEG.",
            "...EBGE.GEB.",
            "....GE.GE...",
            "....L..E....",
        ]
        .iter()
        .enumerate()
        {
            for (x, b) in row.bytes().enumerate() {
                let color = match b {
                    b'D' => ink,
                    b'B' => base,
                    b'E' => edge,
                    b'G' => gold,
                    b'L' => lit,
                    b'R' => {
                        if (t * 3.).cos() < -0.7 {
                            WHITE
                        } else {
                            0xff3340
                        }
                    }
                    _ => continue,
                };
                c.rect(x as i32 - 30, y as i32 - 43 + nod, 1, 1, color);
            }
        }
        self.plume(c, (-30, -11 + nod), (-8, -12), 3);
        self.plume(c, (-30, -17 + nod), (-9, -13), 2);
    }

    fn orrery(self, c: &mut Image, t: f32) {
        let [ink, dark, base, edge, lit, gold] = self.dyes;
        let y = -26 + round((t * 2.).sin());
        // Tilt the two moving rings in opposite directions around a crescent.
        for tilt in [-1, 1] {
            for i in 0..64 {
                let a = i as f32 * std::f32::consts::TAU / 64.;
                let (dy, dx) = a.sin_cos();
                let u = -19 + round(dx * 8. + tilt as f32 * dy * 3.);
                let v = y + round(dy * 11. - tilt as f32 * dx * 6.);
                c.rect(u, v, 2, 2, ink);
                c.rect(u, v, 1, 1, if dx < 0. { edge } else { base });
            }
        }
        c.oval(-19, y, 9, 9, dark);
        self.moon(c, -18, y, 10);
        for j in -5i32..6 {
            let w = 5 / (j.abs() + 1);
            c.rect(-19 - w, y + j, 2 * w + 1, 1, gold);
        }
        star(c, -19, y, 3, lit);
        for tilt in [-1, 1] {
            let (dy, dx) = (t * 1.9 + tilt as f32 * 1.3).sin_cos();
            let x = -19 + round(dx * 8. + tilt as f32 * dy * 3.);
            let v = y + round(dy * 11. - tilt as f32 * dx * 6.);
            star(c, x, v, 2, 0xa2f9ff);
        }
    }

    pub(super) fn mantle(self, c: &mut Image, t: f32, p: &[Color; 14]) {
        let [ink, dark, base, edge, lit, accent] = self.dyes;
        let wave = round((t * 3.6).sin() * 2.);
        // Broad folds across the back. Side tassels and wing silhouettes float
        // in the wind, independently of the head and the character's stride.
        for i in 0..22 {
            let x = -5 - i;
            let ripple = round((t * 4. + i as f32 * 0.21).sin() * i as f32 * 0.11);
            let y = -16 + i / 6 + ripple;
            let h = 15 - i / 5 - (i % 6 - 3i32).abs();
            c.rect(x, y, 1, h, ink);
            c.rect(x, y + 1, 1, h - 2, dark);
            if self.id != 8 && i % 6 != 0 {
                c.rect(x, y + 1, 1, h - 5, base);
            }
            c.rect(x, y + h - 3, 1, 1, accent);
            if i % 5 == 0 {
                c.rect(x, y + h - 2, 1, 1, lit);
            }
        }
        match self.id {
            1 => {
                for (x, y) in [(-21, -31 + wave), (-26, -24 - wave)] {
                    c.line(x, y, x + 6, -7, 3, ink);
                    c.line(x + 1, y, x + 6, -7, 2, base);
                    for k in 0..3 {
                        c.rect(x + k * 2, y + 2 + k * 6, 4, 1, accent);
                        self.leaf(c, x + k * 2, y + 2 + k * 6, if k == 1 { 1 } else { -1 });
                    }
                }
            }
            2 => {
                for (x, y, tilt, h) in [
                    (-17, -35, 3, 18),
                    (-23, -31, 6, 17),
                    (-29, -25, 10, 14),
                    (-27, -17, 8, 11),
                ] {
                    self.shard(c, x, y + wave, tilt, h);
                }
            }
            3 => {
                for i in 0..5 {
                    self.plume(c, (-29 + i, -9 - i * 6 + wave), (-9, -9 - i * 2), 3);
                }
            }
            8 => self.dragon(c, t),
            4 => {
                for i in 0..4 {
                    self.plume(c, (-30 + i * 3, -12 - i * 7 + wave), (-8, -11 - i * 2), -2);
                }
                self.bolt(c, -23, -29 + wave, 1);
                self.bolt(c, -17, -18 - wave, 1);
            }
            5 => {
                // An unfolded silk fan, edged ribs converging at the belt.
                for j in 0..25 {
                    let a = 2.91 + j as f32 * 0.057;
                    let x = -9 + round(21. * a.cos());
                    let y = -10 + round(21. * a.sin()) + wave;
                    c.line(-9, -9, x, y, 2, if j % 4 == 0 { dark } else { edge });
                    c.rect(x, y, 2, 2, if j % 4 == 0 { accent } else { base });
                }
                self.flower(c, -22, -17 + wave);
            }
            6 => {
                for i in 0..4 {
                    self.plume(c, (-28 + i, -12 - i * 5 + wave), (-9, -8 - i * 3), -4);
                }
                for i in 0..38 {
                    let a = i as f32 * 0.155 + 0.28 * (t * 3.).sin();
                    let r = 8. - i as f32 * 0.18;
                    let x = -23 + round(r * a.cos());
                    let y = -23 + round(r * a.sin()) + wave;
                    c.rect(x, y, 3, 3, edge);
                    c.rect(x, y, 2, 1, lit);
                    if i % 7 == 2 {
                        c.rect(x - 1, y - 2, 2, 1, WHITE);
                    }
                }
            }
            7 => self.orrery(c, t),
            _ => {}
        }
        // Red/blue pennant remains visible whichever outfit is equipped.
        for i in 0..12 {
            let y = -11 + i / 3 + round((t * 3. + i as f32 * 0.32).sin() * 1.5);
            c.rect(-9 - i, y, 1, 4, p[0]);
            c.rect(-9 - i, y + 1, 1, 2, p[3]);
            c.rect(-9 - i, y + 1, 1, 1, p[4]);
        }
    }

    pub(super) fn plate(self, c: &mut Image, p: &[Color; 14]) {
        let [ink, dark, base, edge, lit, accent] = self.dyes;
        let inset = if self.id == 8 { 0xfa3921 } else { edge };
        // Layered lapels follow the V of the team scarf. Keep the sleeves
        // detached from the hip panels so the silhouette reads at 1x.
        for s in [-1, 1] {
            for i in 0..=5 {
                let x = i * s;
                c.rect(x, -16, 1, 10, ink);
                c.rect(x, -15, 1, 8, dark);
                c.rect(x, -16, 1, 4 - i / 2, p[3]);
                c.rect(x, -16, 1, 1, p[5]);
                c.rect(x, -12 - i / 2, 1, 4, base);
                c.rect(x, -12 - i / 2, 1, 1, accent);
                c.rect(x, -9 - i / 2, 1, 1, edge);
                c.rect(x, -7, 1, 1, if i == 3 { lit } else { accent });
                let k = (i + 2) * s;
                let y = -6 - i / 3;
                c.rect(k, y, 1, 4, ink);
                c.rect(k, y + 1, 1, 2, if i % 3 == 0 { dark } else { base });
                c.rect(k, y + 2, 1, 1, if i % 3 == 0 { edge } else { accent });
            }
            // Bracers, knuckle plates, stepped pauldrons.
            let fist = 9 * s;
            c.oval(fist, -8, 3, 4, ink);
            c.rect(fist - 2, -10, 5, 4, dark);
            c.rect(fist - 1, -8, 3, 1, edge);
            c.rect(fist - 1, -6, 3, 1, base);
            c.rect(fist - 2, -7, 2, 1, lit);
            let spikes = match self.id {
                1 | 5 => [0, 1, 2, 2, 2, 1, 0, -1],
                2 | 4 => [0, 2, 3, 1, 2, 4, 0, 1],
                3 | 8 => [0, 1, 1, 2, 2, 3, 4, 6],
                6 => [0, 1, 2, 2, 1, 2, 3, 3],
                _ => [0, 1, 2, 3, 3, 2, 2, 1],
            };
            for (i, rise) in spikes.into_iter().enumerate() {
                let i = i as i32;
                let x = s * (i + 5);
                let y = -14 - rise;
                let end = -10 + i.min(7 - i) / 2;
                c.rect(x, y, 1, end - y + 1, ink);
                c.rect(x, y + 1, 1, end - y - 1, dark);
                c.rect(x, y + 1, 1, end - y - 3, base);
                c.rect(x, y + 1, 1, 1, if i < 4 { edge } else { lit });
                c.rect(x, end - 1, 1, 1, accent);
                if i > 3 && rise >= 2 {
                    c.rect(x, y + 2, 1, 2, edge);
                }
            }
        }
        match self.id {
            1 => self.leaf(c, -7, -13, 1),
            2 => self.shard(c, -10, -18, 1, 8),
            3 => self.plume(c, (-15, -18), (-5, -13), 1),
            4 => {
                c.line(-8, -16, -11, -13, 1, accent);
                c.line(-11, -13, -8, -13, 1, lit);
                c.line(-8, -13, -11, -10, 1, accent);
            }
            5 => self.flower(c, -9, -13),
            6 => {
                for x in [-11, -8] {
                    c.line(x - 1, -13, x, -12, 1, edge);
                    c.line(x, -12, x + 1, -13, 1, lit);
                }
            }
            7 => star(c, -9, -12, 3, lit),
            8 => {
                self.plume(c, (-16, -19), (-5, -14), 1);
                c.rect(-14, -14, 8, 4, ink);
                c.line(-14, -14, -8, -16, 2, edge);
                c.line(-14, -14, -8, -16, 1, lit);
                c.rect(-12, -13, 3, 1, inset);
                c.line(-14, -12, -9, -11, 1, accent);
                c.rect(-14, -11, 1, 2, lit);
            }
            _ => {}
        }
        for j in -3i32..=3 {
            let r = 3 - j.abs();
            c.rect(-r, -11 + j, r * 2 + 1, 1, ink);
            c.rect(1 - r, -11 + j, r * 2 - 1, 1, accent);
            c.rect(2 - r, -11 + j, r * 2 - 3, 1, inset);
        }
        c.rect(-1, -12, 2, 1, WHITE);
    }

    pub(super) fn trim(self, c: &mut Image) {
        let [_, dark, base, edge, _, accent] = self.dyes;
        c.rect(-5, 5, 11, 1, dark);
        c.rect(-1, 5, 3, 1, accent);
        for s in [-1, 1] {
            c.rect(s * 5, 1, 2, 4, base);
            c.rect(s * 5, 3, 2, 1, edge);
        }
    }

    // Anchor above the eyebrows. Even the longest pins end at the temples.
    pub(super) fn crest(self, c: &mut Image, t: f32) {
        let [ink, dark, base, edge, lit, accent] = self.dyes;
        let wave = round((t * 3.4).sin());
        match self.id {
            1 => {
                for i in -15i32..=15 {
                    let y = -10 + i.abs() / 2;
                    c.rect(i, y, 1, 1 - y, ink);
                    c.rect(i, y + 1, 1, -y - 1, if i % 4 == 0 { dark } else { base });
                    c.rect(i, y + 1, 1, 1, edge);
                    c.rect(i, 0, 1, 1, accent);
                }
                self.leaf(c, -6, -5, -1);
                self.leaf(c, -5, -4, 1);
            }
            2 => {
                for i in -2i32..=2 {
                    self.shard(c, i * 6, -12 + i.abs() * 2, -i * 2, 12 - i.abs() * 2);
                }
                star(c, 0, -3, 2, WHITE);
            }
            3 => {
                for i in 0..3 {
                    self.plume(c, (-16 + i * 5, -5 - i * 4 + wave), (2, 0), 1);
                }
                star(c, 1, 1, 2, accent);
            }
            4 => {
                for k in [-1, 1] {
                    self.plume(c, (k * 13, -9 + wave), (k * 2, -2), 2);
                }
                self.bolt(c, 2, -11, 1);
            }
            5 => {
                c.line(-14, 6, 0, -4, 2, dark);
                c.line(-14, 6, 0, -4, 1, accent);
                for i in [0, 3] {
                    c.line(-13 + i, 0, -15 + i + wave, 9 - i, 2, base);
                    c.rect(-15 + i + wave, 9 - i, 2, 2, accent);
                }
                self.flower(c, -7, -5);
                self.flower(c, -12, 0);
            }
            6 => {
                for k in [-1, 1] {
                    for i in 0..3 {
                        self.plume(c, (k * (15 - i), -9 + 4 * i), (k * 6, i), 1);
                    }
                }
                c.rect(-8, -1, 17, 2, accent);
                self.shard(c, 0, -8, 0, 12);
            }
            7 => {
                c.line(-10, -1, 0, 2, 1, accent);
                c.line(0, 2, 10, -1, 1, accent);
                self.moon(c, -5, -6, 6);
                star(c, 6, -4, 2 + wave, lit);
            }
            _ => {
                for (offset, size, col) in [(-1, 4, ink), (0, 3, base), (0, 2, accent), (0, 1, lit)]
                {
                    for s in [-1, 1] {
                        for (a, b, x, y) in [
                            (2, 0, 10, -4),
                            (10, -4, 13, -10),
                            (9, -4, 8, -8),
                            (12, -7, 15, -7),
                        ] {
                            c.line(
                                a * s + offset,
                                b + offset,
                                x * s + offset,
                                y + offset,
                                size,
                                col,
                            );
                        }
                    }
                }
                for i in -6i32..=6 {
                    let h = 9 - i.abs();
                    c.rect(i, -h, 1, h + 2, ink);
                    c.rect(i, 1 - h, 1, h, if i % 2 == 0 { accent } else { base });
                    c.rect(i, 0, 1, 1, lit);
                }
                c.oval(0, -3, 3, 3, ink);
                c.oval(0, -3, 2, 2, 0xfd3834);
                c.rect(-1, -4, 2, 1, lit);
            }
        }
    }

    pub(super) fn motes(self, c: &mut Image, t: f32) {
        let [_, _, base, edge, lit, gold] = self.dyes;
        for j in 0..(2 + self.id as i32 / 2) {
            let a = t * 0.52 + j as f32 * 0.381;
            let x = -19 - (j * 13 % 16) + round((a * 4.).sin() * 2.);
            let y = 10 - round(a.fract() * 44.);
            let col = if j % 2 == 0 { edge } else { gold };
            if j % 4 == 0 {
                star(c, x, y, 1, lit);
            } else if self.id == 3 {
                c.rect(x, y, 2, 3, base);
                c.rect(x, y + 1, 1, 2, gold);
            } else if self.id == 5 || self.id == 1 {
                c.line(x, y, x + 2, y - 1, 1, col);
            } else {
                c.rect(x, y, 1, 2, col);
            }
        }
    }
}

/// A miniature robe on a display form. The flared skirt and split collar
/// remain visible at 40 pixels instead of being hidden by a student's head.
pub(super) fn icon(id: u8) -> Vec<u8> {
    let coat = Outfit::new(id).unwrap_or(Outfit {
        id: 0,
        dyes: DYES[0],
    });
    let [ink, dark, base, edge, lit, accent] = coat.dyes;
    let mut c = Image::blank(40, 40);
    for side in 0..2 {
        c.location(20, 0, side, 5);
        for i in 0..14 {
            let y = 15 + (i - 6i32).abs() / 2;
            let h = 23 - (i % 5 - 2).abs() - i / 4;
            c.rect(i, y, 1, h + 15 - y, ink);
            c.rect(i, y + 1, 1, h + 13 - y, dark);
            c.rect(i, 36 - i / 4, 1, 1, accent);
            if i < 10 {
                c.rect(i, 27, 1, 9 - i / 3, ink);
                c.rect(i, 28, 1, 6 - i / 3, if i % 4 == 0 { dark } else { base });
                c.rect(i, 33 - i / 3, 1, 1, edge);
                c.rect(i, 34 - i / 3, 1, 1, lit);
            }
            if i < 8 {
                c.rect(i, 18, 1, 9, if id == 8 { dark } else { base });
                c.rect(i, 21 - i / 2, 1, 2, accent);
                c.rect(i, 21 - i / 2, 1, 1, lit);
                c.rect(i, 23 - i / 3, 1, 1, dark);
                c.rect(i, 25, 1, 3, ink);
                c.rect(i, 26, 1, 1, edge);
            }
        }
        // Wide pauldrons sit below the separate headpiece.
        for i in 0..10 {
            let x = i + 7;
            let up = match id {
                8 | 3 => i * i / 12,
                4 | 2 => (i % 4) * 2,
                6 => i / 3,
                _ => 2 - (i - 4i32).abs() / 2,
            };
            let y = 16 - up + i / 5;
            c.rect(x, y, 1, 27 - y, ink);
            c.rect(x, y + 1, 1, 24 - y, dark);
            c.rect(x, y + 1, 1, 4, if id == 8 { edge } else { base });
            c.rect(x, y + 1, 1, 1, lit);
            c.rect(x, y + 2, 1, 1, edge);
            c.rect(x, 21 + i / 3, 1, 1, accent);
            c.rect(x, 24 + i / 3, 1, 1, base);
        }
        match id {
            1 => coat.leaf(&mut c, 16, 18, -1),
            2 => coat.shard(&mut c, 15, 11, -4, 10),
            3 | 8 => coat.plume(&mut c, (18, 10), (7, 18), 1),
            4 => coat.plume(&mut c, (18, 12), (9, 19), 2),
            5 => coat.flower(&mut c, 12, 18),
            6 => {
                for i in 0..3 {
                    coat.plume(&mut c, (18 - i, 13 + 3 * i), (8, 17 + i), 0);
                }
            }
            7 => star(&mut c, 12, 17, 3, accent),
            _ => {}
        }
    }
    c.location(20, 0, 0, 5);
    c.oval(0, 26, 4, 4, ink);
    c.oval(0, 26, 3, 3, accent);
    c.oval(0, 26, 2, 2, if id == 8 { 0xf83621 } else { base });
    c.rect(-1, 24, 2, 1, lit);
    c.location(20, 12, 0, 4);
    if id == 0 {
        c.oval(0, -2, 10, 6, ink);
        c.oval(0, -2, 9, 5, 0x5d668e);
        c.rect(-8, -3, 16, 3, accent);
        c.rect(-2, -9, 4, 7, base);
        c.rect(-2, -5, 4, 3, lit);
    } else {
        coat.crest(&mut c, 0.);
    }
    c.rgba
}
