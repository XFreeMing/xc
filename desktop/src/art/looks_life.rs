//! Sea, earth, life, humanities and cinema. The collar, hip and off hand
//! share the rig's anchors. All trailing surfaces are behind the fighter.
use super::*;

fn foil(c: &mut Image, a: Pt, b: Pt, w: i32, base: Color, lit: Color) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dx.abs().max(dy.abs()).max(1);
    let (x, y) = (a.0 + dx / 3, a.1 + dy / 3);
    let h = (x - dy * w / n, y + dx * w / n);
    let l = (x + dy * w / n, y - dx * w / n);
    poly(c, &[a, h, b, l], base);
    poly(c, &[a, h, b], lit);
    line(c, a, b, 1, mix(lit, WHITE, 110));
}

fn sprig(c: &mut Image, (x, y): Pt, d: i32) {
    line(c, (x, y), (x + 4 * d, y - 14), 1, BRASS);
    for i in 0..4 {
        let p = (x + d * i, y - i * 3);
        for s in [-1, 1] {
            line(
                c,
                p,
                (p.0 + s * 2 + d, p.1 - 3),
                2,
                if s < 0 { 0xffd346 } else { 0xd47615 },
            );
            c.rect(p.0 + s * 2 + d, p.1 - 3, 1, 1, LIGHT);
        }
    }
}
fn vial(c: &mut Image, (x, y): Pt, col: Color) {
    c.rect(x - 1, y - 5, 3, 4, GOLD);
    c.oval(x, y, 3, 3, INK);
    c.oval(x, y, 2, 2, ICE);
    c.oval(x, y + 1, 2, 1, col);
    c.rect(x - 1, y - 1, 1, 2, WHITE);
}
fn heart(c: &mut Image, (x, y): Pt) {
    for d in [-1, 1] {
        c.oval(x + 2 * d, y - 1, 2, 2, 0xf33258);
        line(c, (x + 3 * d, y), (x, y + 3), 2, 0xda1340);
    }
    c.rect(x - 3, y - 2, 2, 1, WHITE);
    c.rect(x - 1, y - 1, 2, 3, 0xff7897);
}
fn film(c: &mut Image, at: impl Fn(i32) -> Pt, n: i32) {
    for i in 0..n {
        let (x, y) = at(i);
        c.rect(x, y, 1, 10, INK);
        for k in [1, 8] {
            if i % 3 != 0 {
                c.rect(x, y + k, 1, 1, LIGHT)
            }
        }
        if i % 7 < 6 {
            c.rect(x, y + 3, 1, 4, if i % 7 == 0 { 0xffcb89 } else { 0x82608d });
            c.rect(x, y + 6 - (i % 7 - 3).abs() / 2, 1, 1, 0xfba866);
        }
    }
}
fn ribbon_strip(c: &mut Image, t: f32, y: i32, length: i32, drop: i32, col: Color, edge: Color) {
    for i in 0..length {
        let q = i as f32 / length as f32;
        let h = round((drop as f32 + 3. * (t - 6. * q).sin()) * q) + y;
        let x = -6 - i;
        c.rect(x, h - 1, 1, 6, INK);
        c.rect(x, h, 1, 4, col);
        c.rect(x, h, 1, 1, edge);
        if i == length - 4 {
            c.rect(x, h, 1, 4, GOLD)
        }
    }
}

pub(super) fn back(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [dark, base, lit, trim, glow] = s.colors;
    let sway = round(2. * t.sin());
    match id {
        16 => {
            // Articulated flukes behind the air tanks.
            let tail = (-23, -15 + sway);
            path(c, &[(-5, -11), (-14, -6), (-22, -8), tail], 6, dark);
            path(c, &[(-6, -12), (-13, -7), (-21, -9), tail], 2, lit);
            foil(c, tail, (-30, -27 + sway), 4, base, lit);
            foil(c, tail, (-17, -25 + sway), 3, base, lit);
            for x in [-17, -12] {
                c.rect(x, -30, 6, 20, dark);
                c.rect(x + 1, -29, 4, 18, STEEL);
                c.rect(x + 1, -28, 1, 14, ICE);
                for y in [-27, -15] {
                    c.rect(x, y, 6, 2, trim)
                }
            }
            for i in 0..4 {
                let y = -29 - (i * 5 + round(t * 2.)).rem_euclid(14);
                ring(c, (-23 + (i % 3) * 3 + sway, y), 1 + i % 2, 1 + i % 2, glow);
            }
        }
        17 => {
            for (i, tip) in [(-16, -41), (-26, -36), (-28, -23), (-23, -13), (-17, -29)]
                .into_iter()
                .enumerate()
            {
                let gemlit = if i % 2 == 0 { trim } else { lit };
                line(c, (-8, -14), tip, 4, dark);
                foil(c, (-8, -14), tip, 5, base, gemlit);
                line(c, tip, (tip.0 + 3, tip.1 + 3), 1, glow);
                if i % 2 == 1 {
                    star(c, (tip.0, tip.1 + sway), 2, WHITE)
                }
            }
            poly(
                c,
                &[(-18, -17), (-7, -17), (-6, -6), (-15, -6), (-21, -10)],
                dark,
            );
            path(c, &[(-20, -13), (-14, -9), (-8, -10)], 2, trim);
        }
        18 => {
            for i in 0..3 {
                sprig(c, (-22 + i * 4, -22 - i * 2), if i == 0 { -1 } else { 1 })
            }
            for d in [-1, 1] {
                foil(c, (-16, -17), (-23 + d * 5, -27 + sway), 3, 0x396143, trim);
            }
            poly(c, &[(-25, -21), (-8, -21), (-10, -6), (-21, -7)], dark);
            for j in 0..5 {
                c.rect(-24 + j / 2, -20 + 2 * j, 13, 2, base);
                for i in 0..3 {
                    c.rect(-24 + i * 4 + j % 2 + j / 2, -20 + 2 * j, 3, 1, lit)
                }
            }
            c.rect(-26, -22, 17, 3, lit);
            c.rect(-25, -22, 15, 1, glow);
            ribbon_strip(c, t, -19, 23, 8, trim, glow);
        }
        19 => {
            let trunk = [(-5, -9), (-17, -14), (-23, -26), (-21, -34), (-26, -40)];
            path(c, &trunk, 4, 0x592a38);
            path(c, &trunk, 1, trim);
            for (x, y, d) in [
                (-22, -25, -1),
                (-17, -15, -1),
                (-21, -31, 1),
                (-21, -35, -1),
                (-17, -13, 1),
            ] {
                foil(c, (x, y), (x + d * 7, y - 7 + sway), 4, base, lit);
                foil(c, (x, y), (x + d * 8, y + 2 + sway), 3, 0x12604b, 0x8ecf56);
            }
            for x in [-27, -20, -13] {
                let q = (x + sway, -14 + x % 7);
                line(c, (x, -30), q, 1, GOLD);
                gem(c, q, 2, glow);
            }
            for j in 0..3 {
                foil(c, (-8, -17), (-26 + 6 * j, -5 + sway), 4, base, lit)
            }
        }
        20 => {
            for (i, tip) in [(-18, -42), (-24, -34), (-29, -26), (-27, -13)]
                .into_iter()
                .enumerate()
            {
                let a = (-6, -14);
                let mid = (tip.0 + 3, tip.1 + 6);
                foil(c, a, tip, 7, dark, base);
                path(c, &[a, mid, (mid.0 + 3, mid.1 - 3), tip], 2, trim);
                line(c, tip, mid, 1, glow);
                let y = tip.1 - (i as i32 * 4 + round(t * 4.)).rem_euclid(7);
                if y >= -43 {
                    c.rect(tip.0 + sway, y, 2, 2, trim)
                }
            }
            poly(
                c,
                &[(-15, -16), (-24, -5), (-8, -9), (-12, -5), (0, -7)],
                0x9d2330,
            );
            line(c, (-23, -5), (-12, -13), 2, trim);
        }
        21 => {
            // Five feather plates on the surgeon's folding rescue wing.
            for i in 0..5 {
                let tip = (-29 + i, -38 + 7 * i + sway);
                let root = (-7, -16 + i);
                foil(c, root, tip, 5, base, lit);
                path(
                    c,
                    &[root, (-17, -18 + i * 3), tip],
                    1,
                    if i == 2 { trim } else { ICE },
                );
            }
            ring(c, (-19, -30), 9, 9, GOLD);
            ring(c, (-19, -30), 7, 7, glow);
            star(c, (-26, -35 + sway), 2, LIGHT);
            ribbon_strip(c, t, -19, 21, 12, trim, glow);
        }
        22 => {
            let wing = -28 + sway;
            let root = (-5, -15);
            let route = [
                root,
                (-19, -36),
                (wing, -41),
                (wing + 1, -29),
                (-22, -20),
                (-28, -15),
                (-25, -7),
                (-17, -4),
                root,
            ];
            poly(c, &route, dark);
            path(c, &route, 1, lit);
            for (a, b) in [
                ((wing + 1, -38), (-18, -31)),
                ((wing + 2, -30), (-19, -23)),
                ((-24, -16), (-19, -9)),
                ((-20, -7), (-15, -6)),
            ] {
                poly(c, &[root, a, b], base);
                line(c, a, b, 2, trim);
                line(c, a, root, 1, lit);
            }
            gem(c, (-21, -28), 3, trim);
            gem(c, (-21, -12), 3, lit);
            for i in 0..3 {
                star(c, (-28 + i * 5, -24 - i * 7 + sway), 1, glow)
            }
        }
        23 => {
            // Split running blades and visible spring pistons.
            for i in 0..2 {
                let y = -26 + i * 9;
                let rail = [(-5, y + 7), (-17, y + 3), (-26 + i * 4, y - 8 + sway)];
                path(c, &rail, 6, dark);
                path(c, &rail, 4, base);
                path(c, &rail, 2, lit);
                line(c, rail[1], rail[2], 1, trim);
                gem(c, rail[1], 3, trim);
            }
            for i in 0..3 {
                line(
                    c,
                    (-9, -10 + i * 2),
                    (-27 + sway + i * 4, -10 + i * 2),
                    1,
                    trim,
                )
            }
            c.rect(-23, -18, 4, 1, WHITE);
            c.rect(-24, -16, 6, 1, lit);
        }
        24 => {
            let tail = [
                (-5, -9),
                (-16, -8),
                (-25, -12),
                (-26, -21 + sway),
                (-21, -25 + sway),
                (-18, -22 + sway),
            ];
            path(c, &tail, 7, dark);
            path(c, &tail, 5, lit);
            path(c, &tail, 2, trim);
            for p in tail.windows(2) {
                let q = ((p[0].0 + p[1].0) / 2, (p[0].1 + p[1].1) / 2);
                c.oval(q.0, q.1, 2, 2, dark);
            }
            gem(c, tail[5], 3, GOLD);
            for i in 0..3 {
                foil(c, (-6, -14), (-19, -26 + i * 6), 4, base, trim);
            }
        }
        25 => {
            poly(
                c,
                &[
                    (-6, -18),
                    (-18, -28),
                    (-17, -15),
                    (-26, -3 + sway / 2),
                    (-7, -6),
                ],
                dark,
            );
            path(c, &[(-17, -24), (-16, -15), (-23, -5), (-8, -9)], 2, lit);
            let boom = [(-10, -20), (-12, -34), (-19, -40), (-25, -36)];
            path(c, &boom, 3, dark);
            path(c, &boom, 1, GOLD);
            line(c, boom[3], (-25 + sway, -28), 1, trim);
            vial(c, (-25 + sway, -24), glow);
            for i in 0..5 {
                let q = (
                    -27 + (i * 7 % 9),
                    -12 - (i * 5 + round(t * 2.)).rem_euclid(25),
                );
                if i % 2 == 0 {
                    ring(c, q, 1, 1, trim)
                } else {
                    star(c, q, 2, glow)
                }
            }
        }

        26 => {
            // Bronze backplate with square scrolls and suspended jade bells.
            let p = (-16, -21);
            c.oval(p.0, p.1, 12, 16, dark);
            c.oval(p.0, p.1, 10, 14, base);
            ring(c, p, 11, 15, trim);
            for d in [-1, 1] {
                let y = -21 + 8 * d;
                path(
                    c,
                    &[
                        (-17, y + 4 * d),
                        (-24, y + 4 * d),
                        (-24, y - 4 * d),
                        (-18, y - 4 * d),
                        (-18, y),
                        (-21, y),
                    ],
                    2,
                    trim,
                );
                gem(c, (-21, y), 2, lit);
            }
            for x in [-25, -20] {
                line(c, (x, -13), (x + sway / 2, -7), 1, GOLD);
                gem(c, (x + sway / 2, -6), 3, lit);
            }
            gem(c, (-24, -21), 4, glow);
        }
        27 => {
            // A segmented moon halo and two lengths of wind-blown porcelain silk.
            for i in -14_i32..=14 {
                let x = -10 - round(((196 - i * i) as f32).sqrt());
                c.rect(x, -26 + i, 4, 1, trim);
                c.rect(x, -26 + i, 1, 1, glow);
                if i % 5 == 0 {
                    c.rect(x + 1, -26 + i, 3, 1, base)
                }
            }
            for (x, y) in [(-25, -17), (-18, -35), (-28, -29)] {
                gem(c, (x, y + sway), 2, lit);
            }
            ribbon_strip(c, t, -17, 24, 7, trim, lit);
            ribbon_strip(c, t + 1.7, -16, 19, 9, base, trim);
        }
        28 => {
            // Twin transducers and a pair of independent waveform displays.
            for (x, y, r, col) in [(-20, -29, 8, trim), (-17, -15, 6, glow)] {
                c.oval(x, y, r + 1, r + 1, dark);
                c.oval(x, y, r - 1, r - 1, base);
                ring(c, (x, y), r, r, col);
                ring(c, (x, y), r - 3, r - 3, lit);
                c.oval(x, y, 2, 2, col);
                for i in 0..3 {
                    let h = round(3. + 2. * (t * 2. + i as f32).sin());
                    c.rect(x - r - 1 + i * 3, y - h, 1, h * 2 + 1, col);
                }
            }
            ribbon_strip(c, t, -13, 20, 6, trim, glow);
        }
        29 => {
            // Folded tripod with locking orange clamps, strapped to a canvas pack.
            for i in 0..2 {
                let leg = [(-25 + i * 4, -34), (-14 + i * 3, -7)];
                path(c, &leg, 4, INK);
                path(c, &leg, 2, STEEL);
                c.rect(-27 + i * 4, -33, 5, 3, trim);
            }
            c.rect(-27, -38, 12, 5, INK);
            c.rect(-26, -38, 10, 1, ICE);
            c.rect(-25, -36, 3, 2, trim);
            c.rect(-22, -23, 14, 15, INK);
            c.rect(-21, -22, 12, 13, base);
            c.rect(-22, -22, 13, 6, lit);
            c.rect(-21, -21, 11, 1, LIGHT);
            for x in [-20, -14] {
                c.rect(x, -21, 2, 12, dark);
                c.rect(x - 1, -18, 4, 2, trim)
            }
        }
        30 => {
            for i in 0..3 {
                let stem = [(-25 + i * 5, -34 - i * 3), (-15 + i * 4, -10)];
                path(c, &stem, 5, dark);
                path(c, &stem, 3, trim);
                path(c, &stem, 1, LIGHT);
                c.oval(stem[0].0, stem[0].1, 2, 1, GOLD);
                c.oval(stem[0].0, stem[0].1, 1, 0, BRASS);
            }
            path(c, &[(-24, -25), (-14, -22), (-7, -25)], 3, base);
            path(c, &[(-24, -25), (-14, -22), (-7, -25)], 1, glow);
            ribbon_strip(c, t, -17, 23, 4, base, glow);
            ribbon_strip(c, t + 1., -16, 17, 8, lit, trim);
            star(c, (-25, -26 + sway), 2, LIGHT);
        }
        31 => {
            let p = (-18, -25);
            c.oval(p.0, p.1, 11, 11, dark);
            c.oval(p.0, p.1, 10, 10, lit);
            ring(c, p, 9, 9, trim);
            for i in 0..5 {
                let a = t * 0.6 + i as f32 * std::f32::consts::TAU / 5.;
                let (x, y) = (p.0 + round(6. * a.cos()), p.1 + round(6. * a.sin()));
                c.oval(x, y, 2, 2, dark);
            }
            gem(c, p, 3, trim);
            film(
                c,
                |i| (-28 + i, -14 + round(2. * (t + i as f32 * 0.32).sin())),
                22,
            );
        }
        _ => unreachable!(),
    }
}

// An upright grip occupies (0, 0). Arms, cards and airborne copies all use
// this exact drawing, so avoid relying on a sleeve to hide unfinished edges.
fn haft(c: &mut Image, y: i32, col: Color, wrap: Color) {
    c.rect(-1, y, 3, 7 - y, col);
    c.rect(-1, y, 1, 7 - y, mix(col, LIGHT, 130));
    for j in [-4, -1, 2, 5] {
        line(c, (-1, j), (1, j - 1), 1, wrap);
    }
    c.rect(-2, 5, 5, 2, GOLD);
    c.rect(-1, 5, 2, 1, LIGHT);
}
pub(super) fn weapon(c: &mut Image, id: u8, s: &Set) {
    let [dark, base, lit, trim, glow] = s.colors;
    match id {
        16 => {
            haft(c, -15, base, lit);
            for d in [-1, 1] {
                let fork = [(0, -10), (6 * d, -15), (8 * d, -23)];
                path(c, &fork, 3, trim);
                path(c, &fork, 1, WHITE);
                foil(c, (6 * d, -15), (9 * d, -25), 3, base, lit);
                line(c, (7 * d, -19), (4 * d, -21), 2, glow);
            }
            foil(c, (0, -10), (0, -27), 2, base, glow);
            line(c, (0, -23), (0, -15), 1, WHITE);
            gem(c, (0, -10), 4, lit);
            c.rect(-2, -6, 5, 2, trim);
        }
        17 => {
            haft(c, -19, dark, trim);
            poly(
                c,
                &[
                    (-10, -13),
                    (-8, -20),
                    (0, -24),
                    (9, -21),
                    (9, -15),
                    (5, -15),
                    (0, -18),
                    (-6, -17),
                ],
                base,
            );
            poly(
                c,
                &[
                    (-10, -13),
                    (-8, -20),
                    (0, -24),
                    (7, -22),
                    (1, -21),
                    (-6, -19),
                ],
                lit,
            );
            line(c, (-8, -20), (0, -24), 1, glow);
            c.rect(6, -22, 4, 8, trim);
            c.rect(9, -21, 1, 7, WHITE);
            foil(c, (-2, -17), (1, -26), 4, base, trim);
            gem(c, (0, -18), 3, lit);
            foil(c, (0, -9), (6, -15), 2, base, lit);
            c.rect(-2, -13, 5, 2, lit);
        }
        18 => {
            haft(c, -21, base, trim);
            poly(
                c,
                &[
                    (-10, -12),
                    (-8, -20),
                    (-5, -23),
                    (0, -25),
                    (7, -24),
                    (9, -19),
                    (3, -20),
                    (-3, -19),
                ],
                BRASS,
            );
            path(
                c,
                &[(-10, -12), (-6, -21), (-1, -23), (6, -23), (8, -19)],
                3,
                GOLD,
            );
            path(c, &[(-10, -12), (-5, -19), (0, -21), (7, -20)], 2, LIGHT);
            gem(c, (0, -21), 3, trim);
            foil(c, (0, -13), (7, -20), 3, 0x275548, trim);
            sprig(c, (1, -4), 1);
        }
        19 => {
            let branch = [
                (2, 7),
                (-1, 1),
                (1, -7),
                (-4, -11),
                (-6, -18),
                (-4, -22),
                (1, -25),
                (7, -23),
            ];
            path(c, &branch, 4, 0x814934);
            path(c, &branch, 1, GOLD);
            path(c, &[(1, -7), (6, -14), (7, -18)], 2, trim);
            for (a, b) in [
                ((-4, -18), (-9, -24)),
                ((5, -22), (10, -26)),
                ((5, -11), (9, -18)),
                ((-2, -8), (-8, -10)),
            ] {
                foil(c, a, b, 3, base, lit);
            }
            line(c, (2, -23), (2, -19), 1, GOLD);
            gem(c, (2, -16), 4, glow);
            star(c, (-7, -15), 2, LIGHT);
        }
        20 => {
            haft(c, -9, base, trim);
            let blade = [
                (-3, -7),
                (-8, -11),
                (-6, -14),
                (-8, -18),
                (-5, -25),
                (1, -27),
                (7, -23),
                (6, -18),
                (8, -15),
                (4, -6),
            ];
            poly(c, &blade, base);
            poly(
                c,
                &[(-2, -9), (-2, -17), (2, -25), (6, -21), (5, -14), (3, -8)],
                dark,
            );
            poly(
                c,
                &[
                    (-3, -9),
                    (-6, -14),
                    (-4, -16),
                    (-5, -23),
                    (1, -27),
                    (0, -17),
                ],
                base,
            );
            path(
                c,
                &[(-7, -11), (-5, -14), (-7, -18), (-4, -24), (1, -27)],
                2,
                lit,
            );
            path(
                c,
                &[(1, -27), (7, -23), (6, -18), (8, -15), (4, -7)],
                1,
                trim,
            );
            path(
                c,
                &[(1, -7), (-1, -14), (3, -17), (0, -20), (2, -26)],
                3,
                trim,
            );
            path(
                c,
                &[(1, -7), (-1, -14), (3, -17), (0, -20), (2, -26)],
                1,
                glow,
            );
            path(
                c,
                &[(-9, -10), (-6, -6), (0, -5), (6, -6), (9, -10)],
                3,
                base,
            );
            gem(c, (0, -6), 4, trim);
        }
        21 => {
            haft(c, -9, STEEL, trim);
            poly(
                c,
                &[(-3, -7), (-3, -21), (0, -26), (4, -27), (4, -14), (1, -7)],
                STEEL,
            );
            poly(c, &[(-2, -9), (-2, -20), (1, -24), (3, -25), (2, -12)], ICE);
            line(c, (2, -24), (1, -12), 1, WHITE);
            for d in [-1, 1] {
                foil(c, (0, -8), (9 * d, -16), 3, base, lit);
                foil(c, (0, -7), (8 * d, -9), 2, base, lit);
            }
            heart(c, (0, -9));
        }
        22 => {
            haft(c, -14, base, GOLD);
            for i in -9_i32..=9 {
                let x = round(((81 - i * i) as f32).sqrt());
                let w = 1 + (9 - i.abs()) / 3;
                c.rect(-x, -17 + i, w, 1, GOLD);
                c.rect(-x, -17 + i, 1, 1, LIGHT);
            }
            for d in [-1, 1] {
                foil(c, (2, -17), (2 + d * 7, -23), 4, base, lit);
                foil(c, (2, -16), (2 + d * 5, -12), 3, base, trim);
                c.rect(2 + d * 4, -21, 2, 1, LIGHT);
            }
            line(c, (2, -19), (2, -14), 1, GOLD);
            star(c, (4, -25), 2, trim);
            gem(c, (0, -8), 3, lit);
        }
        23 => {
            // An open C-shaped forearm cuff, pivot and telescoping shaft.
            let brace = [
                (0, 6),
                (0, -5),
                (3, -10),
                (3, -20),
                (0, -23),
                (-5, -23),
                (-7, -20),
                (-7, -16),
            ];
            path(c, &brace, 5, dark);
            path(c, &brace, 3, lit);
            path(c, &brace, 1, WHITE);
            c.rect(-2, 4, 5, 4, base);
            c.rect(-2, 6, 5, 1, trim);
            line(c, (3, -10), (8, -14), 3, base);
            line(c, (3, -10), (8, -14), 1, trim);
            line(c, (3, -17), (9, -20), 2, trim);
            gem(c, (2, -10), 4, trim);
            c.rect(-9, -18, 4, 3, trim);
            line(c, (-5, -4), (4, -4), 2, STEEL);
        }
        24 => {
            c.oval(0, -5, 8, 7, base);
            c.rect(-6, -7, 13, 10, lit);
            for i in -1_i32..=1 {
                let x = i * 6;
                let h = -26 + i.abs() * 4;
                poly(
                    c,
                    &[
                        (x - 3, -8),
                        (x - 2, -17),
                        (x + 2, h),
                        (x + 2, -14),
                        (x + 1, -7),
                    ],
                    STEEL,
                );
                path(c, &[(x - 3, -8), (x - 2, -17), (x + 2, h)], 1, trim);
                line(c, (x, -16), (x, -10), 1, LIGHT);
                c.rect(x - 2, -10, 5, 4, dark);
                c.rect(x - 1, -9, 3, 1, GOLD);
            }
            gem(c, (0, -5), 4, glow);
            c.rect(-6, 1, 13, 3, dark);
            c.rect(-5, 2, 11, 1, GOLD);
        }
        25 => {
            haft(c, -10, dark, lit);
            let bottle = [
                (-2, -21),
                (2, -21),
                (3, -17),
                (8, -13),
                (8, -8),
                (4, -5),
                (-4, -5),
                (-8, -8),
                (-8, -13),
                (-3, -17),
                (-2, -21),
            ];
            poly(c, &bottle, base);
            path(c, &bottle, 1, ICE);
            c.oval(0, -10, 7, 4, glow);
            c.oval(0, -12, 6, 2, trim);
            c.rect(-3, -24, 7, 4, BRASS);
            c.rect(-4, -21, 9, 2, GOLD);
            c.rect(-3, -20, 4, 1, LIGHT);
            path(c, &[(-6, -10), (-6, -13), (-3, -16)], 2, WHITE);
            path(c, &[(-8, -8), (0, -5), (8, -8)], 2, GOLD);
            gem(c, (0, -6), 3, trim);
            ring(c, (6, -24), 2, 2, trim);
            star(c, (-7, -18), 2, glow);
        }
        26 => {
            haft(c, -23, base, trim);
            for d in [-1, 1] {
                poly(
                    c,
                    &[
                        (0, -23),
                        (5 * d, -21),
                        (10 * d, -23),
                        (8 * d, -16),
                        (10 * d, -9),
                        (4 * d, -12),
                        (0, -11),
                    ],
                    trim,
                );
                poly(
                    c,
                    &[(0, -21), (8 * d, -19), (7 * d, -14), (9 * d, -11), (d, -13)],
                    base,
                );
                path(
                    c,
                    &[(d, -13), (5 * d, -14), (5 * d, -18), (2 * d, -17)],
                    1,
                    glow,
                );
                c.rect(d * 3, -17, 1, 2, WHITE);
                line(c, (10 * d, -23), (9 * d, -17), 1, LIGHT);
            }
            foil(c, (0, -17), (0, -27), 3, base, lit);
            gem(c, (0, -11), 3, glow);
        }
        27 => {
            haft(c, -9, base, glow);
            let edge = [
                (-10, -14),
                (-8, -20),
                (-5, -24),
                (0, -26),
                (5, -24),
                (8, -20),
                (10, -14),
            ];
            poly(
                c,
                &[
                    (-10, -14),
                    (-8, -20),
                    (-5, -24),
                    (0, -26),
                    (5, -24),
                    (8, -20),
                    (10, -14),
                    (0, -4),
                ],
                trim,
            );
            path(c, &edge, 2, base);
            for q in edge {
                line(c, (0, -4), q, 1, lit);
            }
            for (x, y) in [(-5, -16), (2, -20), (4, -13)] {
                line(c, (x - 2, y), (x + 2, y), 2, base);
                line(c, (x, y - 2), (x, y + 2), 2, base);
                c.rect(x, y, 1, 1, WHITE);
            }
            path(
                c,
                &[(0, -4), (-2, -12), (0, -16), (-2, -22), (1, -25)],
                1,
                GOLD,
            );
            gem(c, (0, -5), 3, glow);
        }
        28 => {
            haft(c, -10, base, trim);
            for d in [-1, 1] {
                let fork = [(0, -8), (5 * d, -12), (5 * d, -25)];
                let col = if d == 1 { glow } else { trim };
                path(c, &fork, 5, dark);
                path(c, &fork, 3, col);
                path(c, &fork, 1, LIGHT);
                for i in 0..3 {
                    c.rect(d * 9, -21 + i * 3, 1, 2, col);
                }
                gem(c, (5 * d, -24), 3, col);
            }
            gem(c, (0, -12), 3, lit);
        }
        29 => {
            c.rect(-2, -6, 5, 11, STEEL);
            c.rect(-9, -13, 19, 11, dark);
            c.rect(-9, -12, 19, 2, STEEL);
            c.rect(-8, -4, 16, 1, lit);
            c.rect(-7, -8, 4, 4, trim);
            c.rect(-7, -7, 3, 1, LIGHT);
            c.rect(5, -9, 3, 6, base);
            c.rect(-5, -23, 11, 16, STEEL);
            for y in [-21, -17, -14, -10] {
                c.rect(-6, y, 13, 3, dark);
                c.rect(-6, y, 13, 1, STEEL);
                c.rect(-4, y, 2, 2, ICE);
                c.rect(1, y, 1, 2, lit);
            }
            c.rect(-6, -20, 13, 1, trim);
            c.rect(-7, -25, 15, 4, dark);
            c.oval(0, -24, 7, 2, glow);
            c.rect(-6, -22, 13, 1, trim);
            c.oval(0, -24, 5, 1, 0x305d9c);
            c.rect(-4, -25, 3, 1, WHITE);
            star(c, (7, -14), 3, LIGHT);
        }
        30 => {
            haft(c, -23, BRASS, trim);
            c.oval(0, -15, 7, 7, base);
            c.oval(0, -15, 5, 7, lit);
            c.oval(0, -15, 3, 6, glow);
            c.oval(0, -15, 1, 4, trim);
            for y in [-21, -9] {
                c.rect(-6, y, 13, 2, GOLD);
                c.rect(-4, y, 7, 1, LIGHT);
            }
            path(c, &[(-9, -20), (0, -25), (9, -20)], 2, trim);
            gem(c, (0, -24), 3, GOLD);
            for d in [-1, 1] {
                line(c, (5 * d, -8), (7 * d, -3), 1, lit);
                c.rect(7 * d - 1, -4, 3, 3, glow);
            }
        }
        31 => {
            c.rect(-2, -10, 5, 14, lit);
            c.rect(-1, -7, 3, 9, dark);
            poly(c, &[(-3, -4), (-9, -21), (9, -21), (3, -4)], lit);
            poly(c, &[(-3, -5), (-5, -20), (0, -20), (0, -5)], trim);
            c.oval(0, -21, 10, 4, glow);
            c.oval(0, -21, 8, 3, dark);
            c.oval(0, -21, 3, 2, lit);
            c.rect(-5, -9, 11, 3, base);
            c.rect(-4, -8, 9, 1, GOLD);
            for y in [-14, -11] {
                c.rect(3, y, 2, 2, WHITE)
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn front(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [dark, base, lit, trim, glow] = s.colors;
    let sway = round(t.sin());
    match id {
        16 => {
            let hose = [(-16, -21), (-17, -16), (-14, -13), (-7, -13), (0, -17)];
            path(c, &hose, 4, dark);
            path(c, &hose, 2, trim);
            path(c, &hose, 1, LIGHT);
            c.oval(0, -17, 4, 4, dark);
            c.oval(0, -17, 3, 3, trim);
            c.oval(0, -17, 2, 2, base);
            c.rect(-1, -18, 2, 2, glow);
            for d in [-1, 1] {
                line(c, (2 * d, -9), (6 * d, -8), 1, glow);
            }
        }
        17 => {
            for (i, tip) in [(-17, -23), (-13, -22), (-9, -21)].into_iter().enumerate() {
                foil(c, (-9, -15), tip, 3, base, if i == 1 { trim } else { lit });
            }
            path(c, &[(-15, -16), (-10, -14), (-6, -17)], 2, dark);
            path(c, &[(-15, -17), (-10, -15), (-6, -18)], 1, trim);
            for d in [-1, 1] {
                foil(c, (2 * d, -13), (7 * d, -18), 2, base, lit);
                foil(c, (2 * d, -10), (9 * d, -7), 2, base, trim);
            }
            gem(c, (0, -16), 4, trim);
            star(c, (-14, -20 + sway), 1, glow);
        }
        18 => {
            poly(c, &[(-4, -17), (4, -17), (6, -7), (-6, -7)], 0x416537);
            for d in [-1, 1] {
                line(c, (6 * d, -21), (3 * d, -16), 2, trim);
                c.rect(3 * d, -17, 1, 2, GOLD);
            }
            c.rect(-3, -12, 7, 4, dark);
            c.rect(-2, -11, 5, 3, lit);
            line(c, (0, -13), (-2, -15), 2, 0xc1ea74);
            line(c, (0, -12), (1, -15), 1, WHITE);
        }
        19 => {
            for d in [-1, 1] {
                foil(c, (d * 3, -16), (d * 11, -22), 3, base, lit);
                foil(c, (d * 4, -15), (d * 10, -17), 2, base, glow);
                foil(c, (d * 2, -12), (d * 9, -5 + sway), 3, base, lit);
                line(c, (d * 5, -13), (d * 7, -8), 1, GOLD);
            }
            foil(c, (0, -11), (0, -3), 3, base, glow);
            gem(c, (0, -16), 4, glow);
        }
        20 => {
            poly(
                c,
                &[
                    (-16, -22),
                    (-10, -19),
                    (-6, -22),
                    (-5, -17),
                    (-10, -14),
                    (-16, -16),
                ],
                dark,
            );
            path(c, &[(-16, -21), (-10, -16), (-5, -18)], 2, trim);
            path(c, &[(-16, -21), (-10, -16), (-5, -18)], 1, glow);
            for d in [-1, 1] {
                path(c, &[(5 * d, -19), (3 * d, -16), (0, -14)], 2, trim);
                line(c, (3 * d, -16), (0, -14), 1, glow);
                foil(c, (d * 5, -12), (d * 10, -7), 3, base, lit);
            }
            gem(c, (0, -16), 3, glow);
        }
        21 => {
            for d in [-1, 1] {
                poly(
                    c,
                    &[
                        (d * 6, -21),
                        (d * 2, -16),
                        (d * 3, -13),
                        (d * 6, -8),
                        (d * 4, -14),
                        (d * 7, -18),
                    ],
                    lit,
                );
                line(c, (d * 5, -12), (d * 8, -6), 1, trim);
            }
            heart(c, (0, -16));
            // Shoulder strap of the field kit.
            line(c, (-8, -21), (-15, -12), 2, trim);
            c.rect(-18, -14, 7, 3, INK);
            c.rect(-20, -12, 11, 8, dark);
            c.rect(-19, -11, 9, 6, WHITE);
            c.rect(-19, -10, 9, 1, base);
            heart(c, (-15, -8));
        }
        22 => {
            for d in [-1, 1] {
                foil(c, (0, -16), (6 * d, -19), 2, base, lit);
                foil(c, (0, -16), (5 * d, -13), 2, base, trim);
                for i in (0..3).rev() {
                    let x = d * (3 + 4 * i);
                    foil(
                        c,
                        (d * (1 + i), -12),
                        (x, -4 - i + sway),
                        3,
                        base,
                        if i == 1 { trim } else { lit },
                    );
                    c.rect(x, -5 - i + sway, 1, 1, glow);
                }
            }
            gem(c, (0, -16), 3, GOLD);
        }
        23 => {
            for i in 0..2 {
                let y = -19 + i * 3;
                path(c, &[(-4, y), (0, y + 2), (4, y)], 2, dark);
                path(c, &[(-4, y), (0, y + 2), (4, y)], 1, trim);
            }
            for i in 0..2 {
                line(c, (-10, -8 + i * 2), (-6, -7 + i * 2), 1, trim)
            }
            line(c, (4, -11), (7, -8), 2, lit);
        }
        24 => {
            for d in [-1, 1] {
                for i in 0..3 {
                    let x = d * (2 + i * 3);
                    foil(c, (x, -20), (x + d, -14 - i), 2, trim, LIGHT);
                }
                line(c, (d * 5, -13), (d * 6, -8), 1, trim);
            }
            gem(c, (0, -15), 3, GOLD);
        }
        25 => {
            line(c, (-6, -19), (6, -11), 3, dark);
            line(c, (-6, -19), (6, -11), 1, GOLD);
            c.oval(0, -16, 3, 3, GOLD);
            c.oval(1, -17, 2, 2, base);
            star(c, (2, -18), 1, glow);
            for i in 0..2 {
                vial(c, (-4 + 7 * i, -8), if i == 0 { trim } else { glow });
            }
        }
        26 => {
            poly(
                c,
                &[(-15, -22), (-7, -21), (-5, -17), (-10, -12), (-16, -16)],
                dark,
            );
            path(
                c,
                &[(-15, -21), (-10, -21), (-8, -17), (-13, -17), (-13, -19)],
                2,
                trim,
            );
            for d in [-1, 1] {
                path(
                    c,
                    &[
                        (0, -18),
                        (6 * d, -19),
                        (5 * d, -15),
                        (2 * d, -15),
                        (2 * d, -17),
                    ],
                    2,
                    trim,
                );
                c.rect(3 * d, -17, 1, 1, glow);
                c.rect(5 * d - 2, -11, 5, 5, dark);
                c.rect(5 * d - 1, -10, 3, 3, lit);
                c.rect(5 * d, -9, 1, 2, GOLD);
            }
            line(c, (0, -18), (0, -14), 1, glow);
        }
        27 => {
            for d in [-1, 1] {
                let scallop = [
                    (2 * d, -12),
                    (6 * d, -14),
                    (11 * d, -8),
                    (9 * d, -5),
                    (4 * d, -6),
                ];
                poly(c, &scallop, trim);
                path(c, &scallop, 1, lit);
                line(c, (6 * d, -10), (8 * d, -8), 2, base);
                line(c, (2 * d, -15), (7 * d, -20), 2, trim);
            }
            path(
                c,
                &[(-1, -18), (1, -15), (-1, -12), (2, -9), (0, -5)],
                1,
                glow,
            );
            gem(c, (0, -15), 2, GOLD);
        }
        28 => {
            for d in [-1, 1] {
                let col = if d == 1 { glow } else { trim };
                poly(
                    c,
                    &[(d * 7, -21), (d * 8, -18), (d * 2, -12), (d * 3, -16)],
                    col,
                );
                c.rect(6 * d - 1, -11, 3, 4, col);
            }
            gem(c, (0, -15), 2, WHITE);
        }
        29 => {
            for d in [-1, 1] {
                c.rect(d * 4 - 2, -18, 5, 9, dark);
                for y in [-18, -13] {
                    c.rect(d * 4 - 2, y, 4, 4, base);
                    c.rect(d * 4 - 2, y, 4, 1, lit);
                    c.rect(d * 4, y + 1, 1, 1, trim);
                }
            }
            path(c, &[(-6, -20), (0, -14), (6, -20)], 1, trim);
            c.rect(-2, -15, 5, 6, dark);
            c.rect(-1, -14, 3, 4, WHITE);
            c.rect(-1, -14, 3, 2, glow);
            line(c, (-7, -20), (-12, -12), 2, base);
            c.rect(-15, -13, 8, 7, dark);
            ring(c, (-11, -10), 3, 3, STEEL);
            gem(c, (-11, -10), 2, glow);
        }
        30 => {
            line(c, (-6, -21), (5, -12), 2, trim);
            line(c, (6, -21), (-5, -12), 2, GOLD);
            gem(c, (0, -16), 3, glow);
            c.rect(-1, -11, 3, 7, lit);
            c.rect(0, -10, 1, 5, trim);
        }
        31 => {
            poly(c, &[(-5, -20), (5, -20), (0, -12)], WHITE);
            for d in [-1, 1] {
                poly(c, &[(0, -17), (4 * d, -19), (4 * d, -15)], glow);
                line(c, (d * 6, -18), (d * 2, -13), 1, trim);
            }
            c.rect(-1, -18, 3, 3, GOLD);
        }
        _ => unreachable!(),
    }
}

// The rig moves this layer with the free wrist. The medical case and
// backup camera remain on their shoulder straps, leaving a hand free.
pub(super) fn offhand(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [dark, base, lit, trim, glow] = s.colors;
    let sway = round(t.sin());
    match id {
        16 => {
            c.oval(-12, -13, 5, 5, INK);
            c.oval(-12, -13, 4, 4, lit);
            c.oval(-12, -13, 3, 3, dark);
            line(c, (-12, -13), (-10, -15 + sway), 1, glow);
            c.rect(-13, -12, 1, 1, GOLD);
        }
        17 => {
            gem(c, (-11, -12), 3, lit);
        }
        18 => {
            sprig(c, (-10, -9), -1);
            line(c, (-13, -13), (-9, -14), 2, trim);
        }
        19 => {
            line(c, (-11, -13), (-14 + sway, -9), 1, trim);
            gem(c, (-14 + sway, -9), 3, GOLD);
        }
        20 => {
            c.rect(-14, -14, 8, 4, base);
            for x in [-13, -10, -7] {
                line(c, (x, -13), (x - 2, -9), 1, trim)
            }
        }
        22 => {
            let y = -13 + sway;
            line(c, (-11, -12), (-16, y), 1, GOLD);
            star(c, (-16, y), 3, trim);
        }
        23 => {
            let brace = [(-12, -16), (-15, -14), (-14, -11), (-9, -10)];
            path(c, &brace, 4, dark);
            path(c, &brace, 2, lit);
            gem(c, (-14, -15), 3, trim);
        }
        24 => {
            c.oval(-11, -13, 5, 5, dark);
            c.oval(-11, -13, 4, 4, lit);
            c.oval(-11, -12, 2, 1, dark);
            for x in [-13, -11, -9] {
                c.rect(x, -15, 1, 2, dark);
                c.rect(x, -17, 1, 2, WHITE)
            }
        }
        25 => {
            c.rect(-13, -16, 5, 2, GOLD);
            star(c, (-14, -10 + sway), 2, trim);
        }
        26 => {
            gem(c, (-11, -11), 3, trim);
        }
        27 => {
            line(c, (-12, -12), (-15, -7 + sway), 1, GOLD);
            gem(c, (-15, -7 + sway), 2, lit);
        }
        28 => {
            c.rect(-15, -15, 10, 6, dark);
            for j in 0..3 {
                let h = 3 + round((t * 2. + j as f32 * 2.).sin());
                c.rect(
                    -14 + j * 3,
                    -10 - h,
                    2,
                    h,
                    if j == 1 { WHITE } else { glow },
                );
            }
        }
        30 => {
            for d in [-1, 1] {
                let x = -11;
                poly(
                    c,
                    &[(x, -13), (x + 7 * d, -15), (x + 7 * d, -9), (x, -7)],
                    trim,
                );
                for y in [-12, -10] {
                    line(c, (x + d, y), (x + 6 * d, y - 1), 1, BRASS);
                }
                line(c, (x, -7), (x + 7 * d, -9), 2, base);
                star(c, (x + 5 * d, -17 + sway), 1, LIGHT);
            }
        }
        31 => {
            c.rect(-17, -13, 13, 9, INK);
            path(c, &[(-17, -13), (-17, -5), (-5, -5), (-5, -13)], 1, trim);
            c.rect(-16, -9, 11, 1, glow);
            for i in 0..3 {
                let x = -16 + 4 * i;
                line(c, (x, -11), (x + 2, -13), 1, LIGHT);
                line(c, (x, -7), (x, -6), 1, lit);
            }
            line(c, (-17, -15), (-5, -18 + sway), 3, INK);
            for i in 0..3 {
                line(c, (-16 + i * 4, -14 - i), (-14 + i * 4, -16 - i), 1, WHITE);
            }
        }
        _ => {}
    }
}
