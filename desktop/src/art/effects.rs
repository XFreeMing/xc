//! Costume, weapon and companion cues. All motion uses the original strike
//! clock. Large effects go behind the cast, only small glints cross the blade.
use super::*;
use std::f32::consts::{PI, TAU};

const WHITE: Color = 0xffffee;
const GOLD: Color = 0xffd66b;
#[path = "summon.rs"]
mod summon;

// Shadow, saturated core, reflected light, incandescent edge.
#[derive(Clone, Copy)]
struct Dye(Color, Color, Color, Color);
const COLORS: [Dye; 20] = [
    Dye(0x092e30, 0x008357, 0x43ee90, 0xe3ffc4),
    Dye(0x19276b, 0x1572f4, 0x72e8ff, 0xf1ffff),
    Dye(0x710e34, 0xf1261d, 0xff8815, 0xffe380),
    Dye(0x350858, 0x8123dc, 0xef76ff, 0xbafcff),
    Dye(0x780e4a, 0xe32967, 0xff93c4, 0xffecd8),
    Dye(0x121b63, 0x164ed6, 0x15e4f9, 0xa9ffff),
    Dye(0x260850, 0x4732ac, 0xc393ff, 0xffdf86),
    Dye(0x52201e, 0xd4750d, 0xffc732, 0xfffbbb),
    Dye(0x361552, 0x9956ed, 0xe9a6ff, 0xc0f1ff),
    Dye(0x601848, 0xda4776, 0xffc7c8, 0xfff9da),
    Dye(0x1e2043, 0x2164cc, 0xf9b62a, 0xfff7b5),
    Dye(0x093939, 0x008974, 0x53eab7, 0xf8ffc8),
    Dye(0x372356, 0x8867de, 0xdac1ff, 0xfffffa),
    Dye(0x6a1247, 0xdc285f, 0xffafca, 0xffffad),
    Dye(0x002b61, 0x0273bf, 0x46f6de, 0xe6cffb),
    Dye(0x1d083b, 0x6124dc, 0xff6ecf, 0x89ffff),
    Dye(0x072b43, 0x007d7c, 0x26ffcc, 0xcafff4), // Azure Dragon
    Dye(0x381e3e, 0xaf5424, 0xffbc32, 0xfffce3), // White Tiger
    Dye(0x700c35, 0xf9230e, 0xff901b, 0xffff79), // Vermilion Bird
    Dye(0x141448, 0x2749cd, 0x579bff, 0x87ffff), // Black Tortoise
];

fn dye(id: u8) -> Option<Dye> {
    COLORS.get(id.wrapping_sub(1) as usize).copied()
}
fn companion_dye(id: u8, stage: u8) -> Dye {
    if stage == 1 {
        return COLORS[(id + 7) as usize];
    }
    let [ink, shadow, coat, light, accent] = familiar::livery(id, stage);
    match id {
        2 | 5 => Dye(ink, shadow, accent, light),
        6 | 8 | 12 => Dye(ink, coat, light, accent),
        _ => Dye(ink, shadow, coat, light),
    }
}

fn glint(c: &mut Image, x: i32, y: i32, r: i32, col: Color) {
    c.rect(x - r, y, 2 * r + 1, 1, col);
    c.rect(x, y - r, 1, 2 * r + 1, col);
    c.rect(x, y, 1, 1, WHITE);
}
fn ray(c: &mut Image, a: (i32, i32), b: (i32, i32), w: i32, d: Dye) {
    c.line(a.0 - 1, a.1 - 1, b.0 - 1, b.1 - 1, w + 2, d.1);
    c.line(a.0, a.1, b.0, b.1, w, d.2);
    if w >= 2 {
        c.line(a.0, a.1, b.0, b.1, 1, d.3);
    }
}
fn mark(c: &mut Image, x: i32, y: i32, id: u8, j: i32) {
    let Some(d) = dye(id) else { return };
    let s = if j % 2 == 0 { 1 } else { -1 };
    match id {
        1 | 12 => {
            // Leaf
            c.line(x - 2, y + s, x + 1, y - s, 2, d.1);
            c.line(x - 2, y + s, x + 1, y - s, 1, d.3);
        }
        2 => {
            // Ice crystal
            c.line(x - 1, y - 3, x - 1, y + 3, 2, d.1);
            for k in [-1, 1] {
                c.line(x - 2, y - k * 2, x + 2, y + k * 2, 1, d.2);
            }
            c.rect(x, y - 2, 1, 6, WHITE);
        }
        3 => {
            // Flame
            c.oval(x, y, 2, 2, d.1);
            c.line(x, y, x + s, y - 4, 2, d.2);
            c.rect(x, y, 1, 2, d.3);
        }
        4 => {
            for (a, b) in [
                ((x + s * 2, y - 4), (x - 1, y)),
                ((x + 1, y), (x - 2, y + 4)),
            ] {
                c.line(a.0, a.1, b.0, b.1, 2, d.1);
                c.line(a.0, a.1, b.0, b.1, 1, d.3);
            }
        }
        5 | 9 | 10 | 14 => {
            c.oval(x, y, 2, 1, d.1);
            c.rect(x - 1, y - 2, 2, 4, d.2);
            c.rect(x, y, 1, 1, d.3);
        }
        6 | 15 => {
            c.oval(x, y, 2, 2, d.2);
            c.oval(x + 1, y, 1, 1, d.1);
            c.rect(x - 1, y - 1, 1, 1, d.3);
        }
        8 => {
            c.oval(x, y, 2, 3, d.1);
            c.oval(x, y, 1, 2, d.2);
            c.rect(x, y - 1, 1, 2, d.3);
        }
        16 => {
            for k in [-1, 1] {
                c.rect(x + 2 * k - 1, y - 2, 2, 3, d.2);
                c.rect(x + k, y + 1, 1, 2, d.3);
            }
            c.rect(x, y - 1, 1, 3, WHITE);
        }
        _ => glint(c, x, y, 2 + j % 2, d.3),
    }
}

impl Strike {
    pub(super) fn palette(self, side: usize) -> [Color; 14] {
        let [weapon, cloth, pet] = self.looks[side];
        let mut p = PALETTES[side];
        if let Some(d) = dye(weapon)
            .or_else(|| dye(cloth))
            .or_else(|| species(pet).map(|(id, stage)| companion_dye(id, stage)))
        {
            p[1] = d.0;
            p[2] = d.0;
            p[3] = d.1;
            p[4] = d.2;
            p[5] = d.3;
            p[6] = d.3;
            p[9] = WHITE;
        }
        p
    }
    pub(super) fn edge(self, c: &mut Image, team: usize, x: i32, y: i32, j: i32) {
        let id = self.looks[team][0];
        if id != 0 {
            mark(c, x, y, id, j);
        }
    }
    pub(super) fn outfit(self, c: &mut Image, team: usize, x: i32) {
        let id = self.looks[team][1];
        let Some(d) = dye(id) else { return };
        let s = dir(team);
        let u = self.u;
        if !self.attacks(team) || !(0.05..0.88).contains(&u) {
            return;
        }
        let strength = ease(ramp(u, 0.05, 0.26)) * (1. - ramp(u, RELEASE, 0.88));
        // Two broken lines underfoot and a trail of petals/embers from the cape.
        let r = round(strength * 26.);
        for j in 0..64 {
            if j % 8 > 5 {
                continue;
            }
            let a = u * 7. + j as f32 * TAU / 64.;
            c.rect(
                x + round(a.cos() * r as f32),
                112 + round(a.sin() * 3.),
                2,
                1,
                if j % 8 < 3 { d.2 } else { d.3 },
            );
        }
        let v = ramp(u, 0.09, 0.82);
        for j in 0..8 {
            let life = (v + j as f32 * 0.267).fract();
            let spread = (14. + life * 43.) * strength;
            if spread < 9. {
                continue;
            }
            let tx = x - s * round(spread);
            let ty = 100 - j * 4 - round(life * 20.);
            if j % 3 == 1 {
                glint(c, tx, ty, 1, d.3);
            } else {
                mark(c, tx, ty, id, j);
            }
        }
    }
    pub(super) fn trail(self, c: &mut Image, side: usize, from: i32, full: bool) {
        let id = self.looks[side][0];
        let Some(d) = dye(id) else { return };
        let s = dir(side);
        let u = self.u;
        if self.weapon() == 0 {
            // Follow the exact parabolas of the first and last arrow.
            for j in [0, if full { 4 } else { 2 }] {
                for segment in 0..10 {
                    let v = (u - 0.21 - j as f32 * 0.018) / 0.23 - segment as f32 * 0.024;
                    if !(0.04..1.).contains(&v) {
                        continue;
                    }
                    let start = HOME[side] + s * 11;
                    let x = start + round((self.target() - start) as f32 * v);
                    let y = 96 - 2 * j - round((10 + 9 * j) as f32 * (v * PI).sin());
                    c.rect(x, y, 3, 1, if segment < 6 { d.3 } else { d.2 });
                    if segment == 8 {
                        mark(c, x, y, id, j);
                    }
                }
            }
        } else if self.weapon() == 2 && (0.22..0.62).contains(&u) {
            for j in 0..5 {
                let offset: i32 = 9 * (j - 2);
                mark(c, from + s * (38 - offset.abs() / 2), 96 + offset, id, j);
            }
        }
        if (HIT..0.91).contains(&u) {
            let v = ramp(u, HIT, 0.91);
            let reach = out(v);
            for j in 0..8 {
                if v > 0.7 + j as f32 * 0.04 {
                    continue;
                }
                let a = 0.43 + j as f32 * 0.37;
                let x = self.target() + s * round(a.cos() * (18. + reach * 37.));
                let y = 95 - round(a.sin() * (14. + reach * (24 + j * 9 % 27) as f32))
                    + round(v * v * 23.);
                if j % 3 == 0 {
                    glint(c, x, y, 1, d.3);
                } else if !(62..=92).contains(&y) {
                    mark(c, x, y, id, j);
                }
            }
        }
    }

    // This layer is behind every character. The summon starts above the
    // companion and converges with the weapon on the existing contact frame.
    pub(super) fn assist(self, c: &mut Image, side: usize) {
        let Some((id, stage)) = species(self.looks[side][2]) else {
            return;
        };
        if !(0.03..0.89).contains(&self.u) {
            return;
        }
        let d = companion_dye(id, stage);
        let s = dir(side);
        let x = HOME[side] - 30 * s;
        let length = (self.target() - x) * s;
        c.location(x, 0, side, 5);
        let charge = ramp(self.u, 0.04, 0.27);
        if stage == 3 && charge > 0. && charge < 1. {
            summon::halo(c, d, charge);
        }
        if (0.01..1.).contains(&charge) {
            let r = round(30. - charge * 22.);
            for i in 0..12 {
                let a = i as f32 * TAU / 12. + charge;
                c.rect(
                    round(r as f32 * a.cos()),
                    62 + round(r as f32 * a.sin()),
                    2,
                    2,
                    d.3,
                );
            }
        }
        let fly = ramp(self.u, 0.16, HIT);
        let fade = ramp(self.u, HIT, 0.88);
        if fly > 0. && fade < 1. {
            if stage > 1 {
                summon::awaken(c, id, stage, length, d, fly, fade);
            }
            if id < 9 && stage == 1 {
                fairy(c, id + 8, length, d, fly, fade);
            } else if id >= 9 {
                match id {
                    9 => dragon(c, length, d, fly, fade),
                    10 => tiger(c, length, d, fly, fade),
                    11 => phoenix(c, length, d, fly, fade),
                    _ => tortoise(c, length, d, fly, fade),
                }
            }
        }
        c.reset();
    }
}

fn fairy(c: &mut Image, id: u8, n: i32, d: Dye, v: f32, fade: f32) {
    for j in 0..19 {
        let u = v + fade * 0.67 - j as f32 * 0.033;
        if !(0.0..1.).contains(&u) {
            continue;
        }
        let x = round(u * n as f32);
        let y = 62 + round(30. * u - 38. * (u * PI).sin());
        if j % 5 == 0 {
            mark(c, x, y, id, j);
        } else {
            c.rect(x, y + round((u * 16.).sin() * 3.), 2, 2, d.2);
        }
        c.rect(x, y, 2, 1, d.3);
    }
}

// A segmented serpentine body with a plated underside, dorsal spikes,
// branching antlers and two trailing whiskers. Forked lightning follows.
fn dragon(c: &mut Image, n: i32, d: Dye, v: f32, fade: f32) {
    if fade < 0.51 {
        let head = round(n as f32 * (v + fade * 0.34));
        for i in (0..=87).rev() {
            let x = head - i;
            if x < 0 || x > n {
                continue;
            }
            let a = x as f32 / n as f32;
            let y = round(60. - 18. * (PI * a).sin() + 9. * (a * 11. - v * 6.).sin() + 12. * a);
            let h = round((1. - (i as f32 / 88.).powi(2)) * 6.).max(1);
            c.rect(x, y - h - 1, 1, h * 2 + 3, d.0);
            c.rect(x, y - h, 1, h * 2 + 1, d.1);
            c.rect(x, y - h, 1, 2, d.2);
            c.rect(x, y + h - 1, 1, 2, if i % 4 == 0 { GOLD } else { d.3 });
            if i % 6 == 0 {
                c.line(x - 4, y - h - 6, x, y - h, 2, d.1);
                c.line(x - 4, y - h - 6, x, y - h, 1, d.2);
                c.rect(x, y - 1, 1, 2, d.2);
            }
            if i == 0 {
                for (dx, dy) in [(-16, -12), (-10, -16), (-16, 2), (-13, 9)] {
                    c.line(x + dx, y + dy, x - 4, y - 2, 3, d.0);
                    c.line(x + dx, y + dy, x - 4, y - 2, 2, GOLD);
                    c.line(x + dx, y + dy, x - 4, y - 2, 1, WHITE);
                }
                c.oval(x, y, 11, 9, d.0);
                c.oval(x, y - 1, 10, 7, d.1);
                for j in 0..3 {
                    c.line(x - 11, y - 6 + j * 4, x - 4, y - 4 + j * 4, 2, d.2);
                    c.rect(x - 8, y - 5 + j * 4, 2, 1, WHITE);
                }
                c.rect(x + 3, y - 2, 15, 9, d.0);
                c.rect(x + 4, y - 2, 13, 4, d.2);
                c.rect(x + 13, y - 3, 4, 2, d.1);
                c.rect(x + 14, y - 2, 2, 1, d.0);
                c.rect(x + 6, y + 5, 12, 2, GOLD);
                for j in [7, 11, 15] {
                    c.rect(x + j, y + 2, 2, 2, WHITE);
                }
                c.line(x - 5, y - 8, x + 6, y - 4, 3, d.0);
                c.line(x - 5, y - 8, x + 6, y - 4, 2, d.2);
                c.line(x - 3, y - 5, x + 3, y - 3, 3, d.0);
                c.line(x - 2, y - 4, x + 3, y - 2, 2, WHITE);
                c.rect(x + 2, y - 3, 2, 2, 0xff9b15);
                c.line(x + 13, y + 1, x - 8, y + 11, 1, GOLD);
                c.line(x - 8, y + 11, x - 18, y + 7, 1, GOLD);
                c.line(x + 15, y, x + 19, y - 7, 1, GOLD);
                c.line(x + 19, y - 7, x + 16, y - 10, 1, GOLD);
            }
        }
    }
    if fade > 0. && fade < 0.69 {
        for fork in [-1, 0, 1] {
            let mut a = (n, 94);
            for i in 1..=9 {
                let edge =
                    n + fork * i * 5 + (i * 31 + fork * 9 + round(fade * 10.)).rem_euclid(17) - 8;
                let b = (edge, 94 - i * (8 - fork.abs() * 2));
                if i as f32 > fade * 12. {
                    ray(c, a, b, if fork == 0 { 3 } else { 1 }, d);
                }
                a = b;
            }
        }
    }
}

// Three independently delayed, tapered claw cuts. Each leaves an amber
// afterimage for a few frames before shrinking to a white point.
fn tiger(c: &mut Image, n: i32, d: Dye, v: f32, fade: f32) {
    let f = v + fade * 0.82;
    for j in 0..3 {
        let cut = f - j as f32 * 0.054;
        let point = |u: f32| {
            let x = round(u * (n - 20) as f32) + j * 10;
            let y = round(51. - 34. * (u * PI).sin() + 36. * u * u) + j * 9;
            (x, y)
        };
        // Paint complete arcs in layers. Adjacent brush strokes should
        // overlap along their glow without hiding the white cutting edge.
        for (offset, color) in [(2, d.1), (1, d.2), (0, WHITE)] {
            for i in 0..100 {
                let a = i as f32 * 0.01;
                if !(cut - 0.61..cut).contains(&a) {
                    continue;
                }
                let h = round(((cut - a) * PI / 0.61).sin() * 3.);
                let (x, y) = point(a);
                let (xx, yy) = point(a + 0.01);
                c.line(
                    x - offset,
                    y - h - offset,
                    xx - offset,
                    yy - h - offset,
                    h.max(1) + 2 * offset,
                    color,
                );
                if i % 11 == 0 && offset == 2 {
                    c.line(x - 4, y - h - 5, x, y - h - 1, 1, d.2);
                }
            }
        }
        if fade > 0. && fade < 0.77 {
            let x = n + j * 18 - 8;
            let y = 29 + j * 3 + round(fade * 39.);
            ray(c, (x - 27, y), (x + 10, 104), 3, d);
            ray(c, (x - 8, y + 22), (x - 27, y + 17), 1, d);
        }
    }
}

fn phoenix(c: &mut Image, n: i32, d: Dye, v: f32, fade: f32) {
    let k = round(n as f32 * v);
    let y = 60 - round(21. * (PI * v).sin()) + round(12. * v);
    let open = ease(ramp(v, 0., 0.42)) * (1. - ramp(fade, 0., 0.46));
    if open > 0. {
        for s in [-1, 1] {
            for j in 0..6 {
                let length = round(open * (18 + j * 4) as f32);
                let lift = round(open * (j * 8 - 13) as f32);
                for i in 0..length {
                    let t = i as f32 / length as f32;
                    let a = k + i * s;
                    let b = y - round(lift as f32 * t + 7. * (t * PI).sin());
                    let h = round(6. * (t * PI).sin());
                    c.rect(a, b, 1, h + 2, d.1);
                    c.rect(a, b, 1, h, d.2);
                    c.rect(a, b, 1, h / 2 + 1, d.3);
                }
            }
        }
        c.oval(k, y, 4, 8, d.1);
        c.oval(k, y - 2, 3, 6, d.2);
        c.line(k, y - 8, k + 6, y - 7, 2, d.3);
        c.rect(k + 1, y - 8, 2, 1, WHITE);
        for j in -1..=1 {
            ray(c, (k, y), (k - 16 + j * 10, y + 15), 2, d);
        }
    }
    for j in 0..13 {
        let u = v + fade * 0.5 - j as f32 * 0.039;
        if !(0.0..1.).contains(&u) {
            continue;
        }
        let x = round(n as f32 * u);
        let y = 66 - j * 19 % 28 + round(25. * u * u);
        ray(c, (x - 8, y - 4), (x, y), 2, d);
    }
    if (0.01..0.84).contains(&fade) {
        for j in -6..=6 {
            let x = n + j * 6;
            let h = round((1. - fade) * (26 + (j * 23i32).rem_euclid(55)) as f32);
            for i in 0..h {
                let r = (h - i) * 6 / h;
                let x = x + round((i as f32 * 0.2 + fade * 7.).sin() * 3.);
                c.rect(x - r, 98 - i, r * 2 + 1, 1, d.1);
                c.rect(x - r / 2, 98 - i, r + 1, 1, d.2);
                if i < h / 2 {
                    c.rect(x, 98 - i, 1, 1, d.3);
                }
            }
        }
    }
}

fn tortoise(c: &mut Image, n: i32, d: Dye, v: f32, fade: f32) {
    let k = round(n as f32 * ease(v));
    let y = 62 + round(18. * v - 23. * (v * PI).sin());
    let spin = (v + fade) * 1.8;
    let r = (8. + v * 3.) * (1. - ramp(fade, 0., 0.6));
    if r > 1. {
        for i in 0..7 {
            let a = spin + i as f32 * TAU / 6.;
            let offset = if i == 6 { 0. } else { r * 1.75 };
            let x = k + round(a.cos() * offset);
            let y = y + round(a.sin() * offset);
            let point = |j: i32| {
                let angle = spin + (j as f32 + 0.5) * TAU / 6.;
                (x + round(angle.cos() * r), y + round(angle.sin() * r))
            };
            for j in 0..6 {
                ray(c, point(j), point(j + 1), 2, d);
            }
            if i == 6 {
                c.oval(x, y, 6, 6, d.0);
                glint(c, x, y, 5, d.3);
            }
        }
    }
    if fade > 0. && fade < 0.94 {
        for s in [-1, 1] {
            let w = round(out(fade) * 85.);
            for i in 0..w {
                let h = round((i as f32 / w as f32).powi(3) * (1. - fade) * 50.);
                let x = n + i * s;
                c.rect(x, 111 - h, 1, h, d.1);
                c.rect(x, 111 - h, 1, 3, d.2);
                c.rect(x, 111 - h, 1, 1, d.3);
            }
            for i in 0..39 {
                let a = i as f32 * 0.15;
                let r = (18. - i as f32 * 0.35) * (1. - fade);
                let x = n + s * (w - round(17. * (1. - fade) - a.cos() * r));
                let y = 111 - round((1. - fade) * (47. + a.sin() * 19.));
                c.rect(x, y, 3, 3, d.2);
                c.rect(x, y, 2, 1, d.3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_forms_have_distinct_assists_and_settle_before_the_next_beat() {
        let mut attacks = std::collections::HashSet::new();
        let mut lineup: Lineup = [[None; 4]; 2];
        lineup[0][0] = Some([0; 8]);
        for id in 1..=12 {
            for stage in 1..=3 {
                let mut styles = [[[0; 3]; 4]; 2];
                styles[0][0][2] = companion_form(id, stage);
                assert_eq!(species(styles[0][0][2]), Some((id, stage)));
                for frame in 0..=32 {
                    let mut img = Image::blank(480, 132);
                    Strike::new(0, 1, frame as f32 / 32.)
                        .unwrap()
                        .equipped(&styles, &lineup)
                        .assist(&mut img, 0);
                    assert!(
                        img.rgba[..13 * 480 * 4].iter().all(|v| *v == 0),
                        "cropped assist {id} stage {stage}, frame {frame}"
                    );
                    if frame == 0 || frame >= 29 {
                        assert!(img.rgba.iter().all(|x| *x == 0));
                    } else if frame == 11 {
                        assert!(img.rgba.iter().any(|x| *x != 0));
                        assert!(
                            attacks.insert(img.rgba),
                            "duplicate effect {id} stage {stage}"
                        );
                    }
                }
            }
        }
        for (id, stage) in [(0, 1), (1, 0), (13, 2), (12, 4), (255, 255)] {
            assert_eq!(companion_form(id, stage), 0);
        }
    }
}
