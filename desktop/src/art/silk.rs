//! Silk robes share a waist and chin anchor; hair, jewelry and trailing silk
//! move independently so the student's expression stays legible in combat.
use super::*;

const WHITE: Color = 0xfffdf3;
const PEARL: Color = 0xfff0c2;
const GOLD: Color = 0xfab955;
const AMBER: Color = 0xb06338;

// Ink, folded fabric, silk, translucent edge, highlight, lining, gemstone.
const SILKS: [[Color; 7]; 8] = [
    [
        0x38185f, 0x5c39ae, 0x9473e7, 0xceadff, 0xffefff, 0x9cd2ff, 0xe969da,
    ],
    [
        0x632340, 0xad5274, 0xef8fa5, 0xffc8ce, 0xfff5ea, 0xe4bcef, 0xff5367,
    ],
    [
        0x15214f, 0x23468d, 0x448ee7, 0x94d5ff, 0xf8ffff, 0xffd35b, 0xff9835,
    ],
    [
        0x11353f, 0x106d65, 0x19aa88, 0x82ebc1, 0xe3ffe9, 0xffdb7d, 0xff9d35,
    ],
    [
        0x312658, 0x69519c, 0xb293e9, 0xf3d9fe, 0xfffffb, 0x93e8ff, 0xf593b4,
    ],
    [
        0x731d47, 0xbf265e, 0xf7557d, 0xffacca, 0xfff5e8, 0xb2edaf, 0xffda78,
    ],
    [
        0x0d205e, 0x22489b, 0x188cc6, 0x4ce6de, 0xd6fff4, 0xbdacfc, 0xe982ef,
    ],
    [
        0x29124a, 0x4a2498, 0x8650db, 0xe480fa, 0xffd9ff, 0x77e7ff, 0xff4fa6,
    ],
];

#[derive(Clone, Copy)]
pub(super) struct Dress {
    id: u8,
    colors: [Color; 7],
}

fn star(c: &mut Image, x: i32, y: i32, r: i32, light: Color) {
    c.rect(x - r, y, 2 * r + 1, 1, light);
    c.rect(x, y - r, 1, 2 * r + 1, light);
    c.rect(x, y, 1, 1, WHITE);
}

fn bead(c: &mut Image, x: i32, y: i32, gem: Color) {
    c.rect(x - 1, y - 1, 3, 3, AMBER);
    c.rect(x - 1, y - 1, 2, 2, GOLD);
    c.rect(x, y, 1, 1, gem);
    c.rect(x - 1, y - 1, 1, 1, WHITE);
}

fn lace(c: &mut Image, x: i32, y: i32, h: i32, t: f32, gem: Color) {
    for i in 0..h {
        let shift = round((t * 3.).sin() * i as f32 * 0.17);
        c.rect(
            x + shift,
            y + i,
            1,
            1,
            if i % 3 == 0 { WHITE } else { GOLD },
        );
    }
    bead(c, x + round((t * 3.).sin() * h as f32 * 0.17), y + h, gem);
}

impl Dress {
    pub(super) fn new(id: u8) -> Option<Self> {
        (9..=16).contains(&id).then(|| Self {
            id,
            colors: SILKS[(id - 9) as usize],
        })
    }

    fn bloom(self, c: &mut Image, x: i32, y: i32) {
        let [_, shade, _, edge, light, lining, _] = self.colors;
        for (dx, dy) in [(0, -2), (2, -1), (1, 1), (-1, 1), (-2, -1)] {
            c.rect(x + dx - 1, y + dy - 1, 3, 3, shade);
            c.rect(x + dx - 1, y + dy - 1, 2, 2, edge);
            c.rect(x + dx - 1, y + dy - 1, 2, 1, light);
        }
        c.rect(x - 1, y - 1, 2, 2, lining);
        bead(c, x, y, PEARL);
    }

    // A folded lotus petal or fin.
    fn petal(self, c: &mut Image, x: i32, y: i32, dx: i32, dy: i32) {
        let [ink, shade, body, edge, light, _, _] = self.colors;
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            let w = 1 + (i * 4 * (n - i) * 2) / (n * n);
            let px = x + i * dx / n;
            let py = y + i * dy / n;
            c.rect(px - w, py - w, 2 * w + 1, 2 * w + 1, ink);
        }
        for i in 0..=n {
            let w = (i * 4 * (n - i) * 2) / (n * n);
            let px = x + i * dx / n;
            let py = y + i * dy / n;
            c.rect(
                px - w,
                py - w,
                2 * w + 1,
                2 * w + 1,
                if i < n / 2 { shade } else { body },
            );
            c.rect(px - w, py - w, w + 1, 1, edge);
        }
        c.line(x, y, x + dx, y + dy, 1, light);
    }

    fn moon(self, c: &mut Image, x: i32, y: i32) {
        for i in -6i32..=6 {
            let a = round(((36 - i * i) as f32).sqrt());
            let b = round(((25 - (i + 1).pow(2)).max(0) as f32).sqrt());
            let w = (a - b + 2).min(a * 2 + 1);
            c.rect(x - a - 1, y + i, w + 2, 1, AMBER);
            c.rect(x - a, y + i, w, 1, GOLD);
            c.rect(x - a, y + i, 1, 1, PEARL);
        }
        star(c, x + 2, y - 1, 2, PEARL);
    }

    fn ear(self, c: &mut Image, s: i32, rabbit: bool, t: f32) {
        let [ink, _, _, edge, light, _, _] = self.colors;
        let h = if rabbit { 14 } else { 12 };
        for i in 0..h {
            let bend = if rabbit && s < 0 {
                (i - 8i32).max(0)
            } else {
                0
            };
            let x = s * (9 + i / 3 + round(t.sin() * i as f32 * 0.09) + bend);
            let y = -21 - i;
            let w = if rabbit { (h - i).min(3) } else { (h - i) / 2 };
            c.rect(x - w - 1, y, 2 * w + 3, 1, ink);
            c.rect(x - w, y, 2 * w + 1, 1, light);
            if i < h - 2 {
                c.rect(x - w / 2, y, w, 1, if i % 4 == 0 { edge } else { 0xffb6c6 });
            }
        }
    }

    pub(super) fn crown(self, c: &mut Image, t: f32) {
        let [ink, shade, body, edge, light, lining, gem] = self.colors;
        // Forehead chain and side pins stop above or outside the eye area.
        for x in -11i32..=11 {
            let y = -19 - x.abs() / 4;
            c.rect(x, y, 1, 2, if x % 2 == 0 { AMBER } else { GOLD });
            if x % 3 == 0 {
                c.rect(x, y, 1, 1, PEARL);
            }
        }
        bead(c, 0, -18, gem);
        match self.id {
            9 => {
                for (x, y) in [(-8, -28), (-13, -24), (-7, -22), (-2, -26), (8, -24)] {
                    self.bloom(c, x, y);
                }
                for j in 0..3 {
                    lace(c, -16 + j * 2, -20, 12 + j * 2, t + j as f32 * 0.1, lining);
                }
                self.petal(c, -12, -23, -6, -5);
                self.bloom(c, -13, -23);
            }
            10 | 13 => {
                for s in [-1, 1] {
                    self.ear(c, s, self.id == 13, t);
                }
                if self.id == 13 {
                    self.moon(c, -2, -26);
                    self.bloom(c, -10, -21);
                    lace(c, -14, -20, 16, t, lining);
                } else {
                    for i in -3i32..=3 {
                        let h = 9 - i.abs() * 2;
                        c.rect(i, -21 - h, 1, h, GOLD);
                        c.rect(i, -22 - h, 1, 2, PEARL);
                    }
                    c.oval(0, -25, 2, 3, gem);
                    c.rect(-1, -26, 1, 2, WHITE);
                    self.bloom(c, -10, -22);
                    self.bloom(c, 10, -22);
                    lace(c, -14, -20, 14, t, gem);
                }
            }
            11 => {
                for s in [-1, 1] {
                    for i in 0..3 {
                        c.line(0, -21, s * (6 + i * 4), -32 + i * 4, 2, AMBER);
                        c.line(0, -22, s * (6 + i * 4), -32 + i * 4, 1, GOLD);
                        star(c, s * (6 + i * 4), -32 + i * 4, 1, PEARL);
                    }
                    lace(c, s * 14, -21, 14, t, lining);
                }
                c.oval(0, -25, 5, 5, AMBER);
                c.oval(0, -25, 4, 4, GOLD);
                c.oval(0, -25, 3, 3, body);
                star(c, 0, -25, 3, WHITE);
            }
            12 => {
                for i in [-2i32, 2, -1, 1, 0] {
                    self.petal(c, 0, -21, i * 5, -10 + i.abs() * 2);
                    bead(c, i * 5, -31 + i.abs() * 2, lining);
                }
                for i in [-1, 1] {
                    lace(c, i * 14, -19, 14, t, lining);
                    c.line(0, -21, 15 * i, -22, 2, GOLD);
                    bead(c, 15 * i, -22, body);
                }
                c.oval(0, -22, 3, 3, PEARL);
                c.oval(0, -22, 2, 2, body);
                c.rect(0, -23, 1, 1, WHITE);
            }
            14 => {
                for s in [-1, 1] {
                    let x = s * 11;
                    for k in [-1, 1] {
                        for i in 0..7 {
                            let h = 2 + i;
                            c.rect(x + i * k, -26 - i, 1, h + 2, ink);
                            c.rect(x + i * k, -25 - i, 1, h, body);
                            c.rect(x + i * k, -25 - i, 1, 1, light);
                            c.rect(x + i * k, -24, 1, 1, edge);
                            if i > 2 {
                                c.rect(x + i * k, -22, 1, 2, shade);
                            }
                        }
                    }
                    self.bloom(c, x, -24);
                    lace(c, s * 14, -21, 11, t, gem);
                    c.oval(s * 15, -7, 2, 2, shade);
                    c.oval(s * 15, -8, 2, 2, body);
                    c.rect(s * 15, -9, 1, 1, WHITE);
                }
            }
            15 => {
                for s in [-1, 1] {
                    for j in 0..3 {
                        self.petal(c, 9 * s, -17, s * (6 + j), j * 5 - 7);
                    }
                    c.oval(10 * s, -16, 2, 2, lining);
                    lace(c, 14 * s, -13, 9, t, edge);
                }
                for i in -3i32..=3 {
                    self.petal(c, 0, -23, 2 * i, -7 + i.abs());
                }
                c.oval(0, -23, 3, 3, WHITE);
                c.oval(1, -22, 2, 2, lining);
            }
            _ => {
                for s in [-1, 1] {
                    self.petal(c, 8 * s, -20, s * 7, -10);
                    self.petal(c, 8 * s, -20, s * 8, -2);
                    c.line(8 * s, -20, 6 * s, -31, 1, lining);
                    star(c, 6 * s, -31, 1, light);
                    c.rect(11 * s, -25, 2, 3, gem);
                    bead(c, 8 * s, -20, lining);
                    lace(c, 14 * s, -18, 12, t, lining);
                }
                star(c, 0, -23, 3, lining);
            }
        }
    }

    // Two lobes with a moving, scalloped contour and inset eyespots.
    fn wings(self, c: &mut Image, t: f32, wide: bool) {
        let [ink, shade, base, edge, light, lining, gem] = self.colors;
        let span = if wide {
            26 + round((t * 3.).sin() * 2.)
        } else {
            18
        };
        for s in [-1, 1] {
            let n = if s < 0 { span } else { span * 2 / 3 };
            for i in 0..n {
                let x = (i + 7) * s;
                let h =
                    round(((i * (n - i)) as f32).sqrt() * if self.id == 16 { 0.95 } else { 0.64 });
                let y = 4 - i * if self.id == 16 { 24 } else { 18 } / n;
                let r = round(((i * (n - i)) as f32).sqrt() * 0.53);
                let b = 5 + i * 8 / n;
                for (a, w) in [(b, r), (y, h)] {
                    c.rect(x, a - w - 1, 1, 2 * w + 3, ink);
                    c.rect(x, a - w, 1, 2 * w + 1, shade);
                    c.rect(x, a - w + 1, 1, 2 * w - 2, base);
                    c.rect(
                        x,
                        a - w + 2,
                        1,
                        w - 1,
                        if self.id == 16 { gem } else { lining },
                    );
                    if self.id == 16 {
                        c.rect(x, a + w / 2, 1, w / 3, edge);
                    }
                    c.rect(x, a - w + 1, 1, 1, light);
                    c.rect(x, a + w - 1, 1, 1, lining);
                    if i % 5 == 1 {
                        c.rect(x, a - w, 1, 2, WHITE);
                    }
                }
            }
            for k in [0, 1] {
                let y = if k == 0 {
                    if self.id == 9 { -10 } else { -15 }
                } else {
                    12
                };
                let x = (n - 1) * s;
                c.line(8 * s, 4, x, y, 1, edge);
                c.oval(x, y, 3, 3, shade);
                c.oval(x, y, 2, 2, lining);
                c.rect(x - 1, y - 1, 2, 2, light);
            }
            if self.id == 16 {
                for k in 0..3 {
                    let tx = s * (n - 2 - 3 * k);
                    let ty = -20 + 2 * k;
                    c.oval(tx, ty, 1, 1, light);
                    c.line(s * 11, 1, tx, ty, 1, edge);
                }
            }
        }
    }

    fn tails(self, c: &mut Image, t: f32, wide: bool) {
        let [ink, shade, _, edge, light, lining, _] = self.colors;
        // Three separate curves keep the fur rounded even at a steep angle.
        let extent = if wide { 1.0 } else { 0.72 };
        for (k, (dx, dy)) in [(14., 31.), (24., 21.), (26., 6.)].into_iter().enumerate() {
            for pass in 0..2 {
                for i in 0..=24 {
                    let f = i as f32 / 24.;
                    let wave = (t * 3. + k as f32).sin() * f;
                    let x = -7 - round((f * dx + wave) * extent);
                    let y = 14 - round(f * dy + wave * 2. + (f * std::f32::consts::PI).sin() * 2.);
                    let r = 1 + round((f * std::f32::consts::PI).sin() * 4.);
                    if pass == 0 {
                        c.oval(x, y, r + 1, r + 1, ink);
                    } else {
                        c.oval(x, y, r, r, if i < 12 { shade } else { lining });
                        c.oval(x, y - 1, r - 1, r - 1, if i < 18 { light } else { edge });
                        if i % 3 == 0 {
                            c.rect(x - 1, y - r, 2, 1, WHITE);
                        }
                    }
                }
            }
        }
    }

    fn ribbon(self, c: &mut Image, t: f32, wide: bool) {
        let [ink, _, base, edge, light, _, _] = self.colors;
        let n = if wide { 27 } else { 17 };
        for i in 0..n {
            let f = i as f32 / n as f32;
            let x = -8 - i;
            let y = 6 + round((t * 3. + f * 6.).sin() * f * 8. + f * 2.);
            c.rect(x, y, 1, 6, ink);
            c.rect(x, y, 1, 4, base);
            c.rect(x, y, 1, 3, edge);
            c.rect(x, y, 1, 1, light);
            if i % 5 == 0 {
                c.rect(x, y + 4, 1, 1, PEARL);
            }
        }
    }

    pub(super) fn body(self, c: &mut Image, t: f32, p: &[Color; 14], wide: bool, stride: i32) {
        let [ink, shade, base, edge, light, lining, gem] = self.colors;
        let wave = round((t * 3.).sin() * 2.);
        match self.id {
            9 | 16 => self.wings(c, t, wide),
            10 => self.tails(c, t, wide),
            11 => {
                for i in 0..if wide { 90 } else { 0 } {
                    let (dy, dx) = (i as f32 * 0.07).sin_cos();
                    let x = round(dx * 20.);
                    let y = -10 + round(dy * 20.);
                    c.rect(x, y, 2, 2, shade);
                    c.rect(x, y, 1, 1, GOLD);
                    if i % 9 == 0 {
                        star(c, x, y, 2, PEARL);
                    }
                }
                self.moon(c, -20, -8);
            }
            12 => {
                self.petal(c, -11, 5, -11, -8);
                self.petal(c, -15, 3, -3, -10);
                self.petal(c, -15, 3, -8, -1);
                lace(c, -18, 4, 10, t, base);
            }
            13 => {
                c.oval(-14, 10, 8, 8, shade);
                c.oval(-14, 9, 7, 7, light);
                self.moon(c, -19, 7);
            }
            15 => {
                for dir in [-1, 1] {
                    self.petal(c, -11, 18, -12, dir * 5 + wave);
                }
                for i in 0..4 {
                    let y = -13 + i * 5 + wave;
                    c.oval(-19 - i % 2 * 4, y, 2, 2, edge);
                    c.oval(-19 - i % 2 * 4, y, 1, 1, shade);
                    c.rect(-20 - i % 2 * 4, y - 1, 1, 1, WHITE);
                }
            }
            _ => {}
        }
        self.ribbon(c, t, wide);
        // Flared two-layer skirt. Animated folds are staggered along the hem.
        for x in -22i32..=19 {
            let i = x.abs();
            let upper = 6 + (i - 4).max(0) * 14 / 17;
            let hem = 23 - (i - 10).max(0) / 3 - ((x + wave).rem_euclid(7) - 3).abs() / 2;
            let sway = stride * (i - 4).max(0) / 24;
            let q = x - sway;
            if x > -22 {
                let previous = x - 1 - stride * ((x - 1).abs() - 4).max(0) / 24;
                if previous + 1 < q {
                    c.rect(previous + 1, upper, 1, hem - upper, shade);
                }
            }
            c.rect(q, upper, 1, hem - upper + 1, ink);
            c.rect(q, upper + 1, 1, hem - upper - 1, shade);
            let panel = if matches!(self.id, 11 | 12) { 7 } else { 4 };
            let col = if i < panel {
                lining
            } else if i % 6 < 3 {
                base
            } else {
                edge
            };
            c.rect(q, upper + 1, 1, hem - upper - 3, col);
            c.rect(q, hem - 2, 1, 1, if i % 4 == 0 { WHITE } else { light });
            if i > 3 && i < 13 {
                c.rect(q, hem - 4, 1, 1, GOLD);
            }
            if self.id == 14 || self.id == 10 || self.id == 13 {
                let ruffle = 14 + (i % 6 - 3).abs() / 2 + i / 5;
                if ruffle < hem - 2 {
                    c.rect(q, ruffle, 1, 3, shade);
                    c.rect(q, ruffle, 1, 2, edge);
                    c.rect(q, ruffle + 1, 1, 1, light);
                    if i % 3 == 2 {
                        c.rect(q, ruffle + 2, 1, 1, GOLD);
                    }
                }
            }
            if self.id == 15 && i % 3 == 0 {
                for y in (upper + 1..hem - 3).step_by(3) {
                    c.rect(q, y, 2, 1, light);
                }
            }
        }
        for s in [-1, 1] {
            c.line(s * 3, 7, s * 7, 20, 1, GOLD);
            c.line(s * 4, 7, s * 9, 19, 1, light);
            bead(c, s * 7, 18, gem);
            for i in 0..7 {
                c.rect(s * i, -1, 1, 9, ink);
                c.rect(s * i, 0, 1, 7, if i < 4 { light } else { base });
                c.rect(s * i, 4 - i / 2, 1, 2, edge);
                c.rect(s * i, 4 - i / 2, 1, 1, GOLD);
            }
            // Wide sleeves, layered cuffs and pearl brooches.
            for i in 0..11 {
                let x = s * (6 + i);
                let y = i / 4 - 1;
                let h = 13 - (i - 6i32).abs() / 2 + wave / 2;
                c.rect(x, y, 1, h + 2, ink);
                c.rect(x, y + 1, 1, h, base);
                c.rect(x, y + 2, 1, h - 4, if i % 5 == 0 { light } else { edge });
                c.rect(x, y + h - 2, 1, 1, light);
                c.rect(x, y + h, 1, 1, GOLD);
            }
            if self.id == 9 || self.id == 14 {
                self.bloom(c, s * 11, 4);
            } else {
                bead(c, s * 11, 5, gem);
            }
            match self.id {
                9 | 16 => {
                    for i in 0..3 {
                        let x = s * (10 + i * 3);
                        let y = 14 + i;
                        c.rect(x, y, 2, 2, shade);
                        c.rect(x, y, 1, 1, light);
                    }
                }
                10 | 13 => {
                    for i in 0..4 {
                        c.oval((8 + 2 * i) * s, 11 + i % 2, 2, 2, light);
                    }
                }
                11 | 12 => {
                    c.line(s * 7, 9, s * 15, 19, 2, shade);
                    c.line(s * 7, 9, s * 15, 19, 1, GOLD);
                    bead(c, s * 12, 16, lining);
                    star(c, s * 15, 19, 1, PEARL);
                }
                14 => {
                    c.line(s * 9, 11, s * 13, 15, 1, lining);
                    c.oval(s * 13, 16, 2, 2, shade);
                    c.oval(s * 13, 15, 2, 2, base);
                    c.rect(s * 13, 14, 1, 1, WHITE);
                }
                _ => {}
            }
        }
        // A team-colored waist sash remains distinct from dress colors.
        c.rect(-8, 6, 17, 3, p[2]);
        c.rect(-8, 6, 17, 2, p[3]);
        c.rect(-7, 6, 14, 1, p[4]);
        for s in [-1, 1] {
            c.oval(s * 11, 9, 2, 2, p[13]);
            c.rect(s * 11 - 1, 7, 3, 1, light);
        }
        c.oval(0, 7, 3, 3, AMBER);
        c.oval(0, 7, 2, 2, GOLD);
        c.rect(-1, 6, 3, 3, gem);
        c.rect(-1, 6, 2, 1, WHITE);
        lace(c, 0, 9, 6, t, lining);
        if wide {
            for j in 0..8 {
                let f = (t * 0.46 + j as f32 * 0.377).fract();
                let x = -17 - (j * 11 % 16) + round((f * 5.).sin() * 2.);
                let y = 20 - round(f * 44.);
                if j % 3 == 0 {
                    star(c, x, y, 1, light);
                } else {
                    c.rect(x, y, 2, 1, lining);
                }
            }
        }
    }

    pub(super) fn icon(self) -> Vec<u8> {
        let mut c = Image::blank(40, 40);
        let mut p = PALETTES[0];
        p[2] = self.colors[1];
        p[3] = self.colors[2];
        p[4] = self.colors[3];
        c.location(20, 19, 0, 4);
        self.body(&mut c, 0.7, &p, false, 0);
        c.location(20, 31, 0, 4);
        self.crown(&mut c, 0.);
        c.rgba
    }
}
