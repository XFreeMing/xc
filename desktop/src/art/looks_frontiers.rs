//! Fencers, explorers and creators. Each kit has its own rear silhouette,
//! sewn or plated details in front, and a separate weapon centred at the grip.
use super::*;

const RUBY: Color = 0xf32542;
const NAVY: Color = 0x283152;
const TEAL: Color = 0x087982;
const FROST: Color = 0x54f6ff;
const IVORY: Color = 0xffe9bb;

fn pin(c: &mut Image, (x, y): Pt, col: Color) {
    c.oval(x, y, 2, 2, INK);
    c.oval(x, y, 1, 1, col);
    c.rect(x, y - 1, 1, 1, WHITE);
}

fn feather(c: &mut Image, root: Pt, tip: Pt, shade: Color, lit: Color) {
    let m = ((root.0 + tip.0) / 2, (root.1 + tip.1) / 2);
    poly(c, &[root, (m.0, m.1 + 4), tip, (m.0, m.1 - 4)], INK);
    poly(c, &[root, (m.0, m.1 + 3), tip, m], shade);
    poly(c, &[root, (m.0, m.1 - 3), tip, m], lit);
    line(c, m, tip, 1, mix(lit, WHITE, 80));
}

pub(super) fn back(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [shadow, base, lit, trim, glow] = s.colors;
    let wave = round((t * 3.).sin() * 2.);
    match id {
        0 => {
            // The split mantle streams behind the smaller sheathed blade.
            for j in 0..5 {
                let tip = (-29 + j * 2, -33 + j * 7 + wave);
                let a = (-15 - j, -18 + j * 2);
                poly(c, &[(-3, -21), (-18, -20), tip, a, (-9, -6)], shadow);
                feather(c, (-6, -17), tip, base, lit);
                line(c, a, tip, 1, trim);
            }
            path(c, &[(-4, -20), (-19, -13), (-26, -5)], 4, shadow);
            path(c, &[(-4, -20), (-19, -13), (-26, -5)], 2, RUBY);
            for j in 0..3 {
                star(c, (-26 - j, -40 + j * 5 + wave), 1, glow);
            }
        }
        1 => {
            // A second, articulated tool arm locks onto the power pack.
            let chain = [(-4, -13), (-20, -10), (-26, -23), (-21, -32 + wave)];
            path(c, &chain, 8, INK);
            path(c, &chain, 6, base);
            path(c, &chain, 2, glow);
            for &(x, y) in &chain[1..] {
                c.oval(x, y, 4, 4, INK);
                c.oval(x, y, 3, 3, STEEL);
                pin(c, (x, y), trim);
            }
            for d in [-1, 1] {
                let claw = [
                    (-21, -34 + wave),
                    (-21 + d * 5, -37 + wave),
                    (-21 + d * 5, -40 + wave),
                    (-21 + d * 2, -42 + wave),
                ];
                path(c, &claw, 4, INK);
                path(c, &claw, 2, lit);
                line(c, claw[2], claw[3], 1, glow);
            }
        }
        2 => {
            for j in 0..2 {
                let x = -27 + j * 6;
                let a = [(x + 14, -6), (x, -36), (x, -41)];
                path(c, &a, 5, INK);
                path(c, &a, 3, if j == 0 { trim } else { ICE });
                line(c, (x - 1, -39), (x + 1, -39), 1, WHITE);
                line(c, (x + 1, -34), (x + 4, -29), 1, NAVY);
            }
            c.rect(-23, -26, 17, 22, INK);
            c.rect(-22, -25, 14, 19, base);
            c.rect(-22, -23, 14, 4, lit);
            for j in 0..3 {
                ring(
                    c,
                    (-19, -17),
                    6 - j,
                    9 - j,
                    if j % 2 == 0 { trim } else { GOLD },
                );
            }
            c.rect(-22, -27, 5, 6, NAVY);
            c.rect(-21, -26, 3, 5, IVORY);
        }
        3 => {
            for i in 0..5 {
                feather(
                    c,
                    (-8, -20),
                    (-29 + i * 3, -23 + i * 5 + wave / 2),
                    shadow,
                    if i % 2 == 0 { lit } else { base },
                );
            }
            // A small falcon riding high on the shoulder.
            let y = -29 + wave / 2;
            feather(c, (-20, y), (-27, y - 10), TEAL, lit);
            poly(
                c,
                &[
                    (-28, y + 6),
                    (-22, y - 1),
                    (-17, y - 5),
                    (-14, y),
                    (-20, y + 5),
                ],
                INK,
            );
            poly(
                c,
                &[(-26, y + 5), (-20, y - 1), (-17, y - 2), (-19, y + 2)],
                base,
            );
            c.oval(-18, y - 3, 4, 3, LIGHT);
            c.rect(-17, y - 4, 2, 2, INK);
            line(c, (-15, y - 3), (-13, y - 1), 2, trim);
            line(c, (-20, y + 2), (-25, y + 4), 1, GOLD);
        }
        4 => {
            let robe = [
                (-5, -21),
                (-17, -16),
                (-29, -16 + wave),
                (-23, -6),
                (-12, -2),
                (-3, -4),
            ];
            poly(c, &robe, shadow);
            path(c, &robe, 1, trim);
            for i in 0..3 {
                line(c, (-21 + i * 3, -14), (-15 + i * 3, -5), 1, base);
            }
            // Lunar crescent carved from a pair of offset arcs.
            for i in -17..=17 {
                let w = round((289. - (i * i) as f32).sqrt() * 0.71);
                let r = round((289. - (i * i) as f32).sqrt() * 0.40);
                c.rect(-14 - w, -25 + i, w - r + 1, 1, GOLD);
                c.rect(-14 - w, -25 + i, 1, 1, LIGHT);
            }
            for (x, y) in [(-27, -41), (-18, -32), (-25, -19), (-20, -7)] {
                star(c, (x, y + wave / 2), 2, glow);
            }
            line(c, (-26, -23), (-26, -12), 1, trim);
            gem(c, (-26, -12), 3, lit);
        }
        5 => {
            // A wind-bent scroll with the same brush seal as the calligraphy strike.
            let roll = [
                (-22, -39),
                (-12, -35),
                (-14, -20),
                (-19, -8),
                (-29, -5 + wave),
                (-24, -17),
            ];
            poly(c, &roll, IVORY);
            path(c, &roll, 1, BRASS);
            for i in 0..6 {
                let y = -32 + 3 * i;
                let x = -19 - i / 3;
                c.rect(x, y, 4 - i % 3, 1, shadow);
                c.rect(x + 1, y, 1, 2, base);
            }
            c.rect(-24, -13, 3, 3, trim);
            for (a, b) in [((-24, -40), (-11, -36)), ((-29, -6 + wave), (-18, -9))] {
                line(c, a, b, 3, INK);
                line(c, a, b, 1, GOLD);
            }
            for i in 0..2 {
                feather(c, (-7, -16), (-22, -5 - i * 5), base, lit);
            }
        }
        6 => {
            // A pressure pack with two independently flickering verniers.
            c.rect(-21, -31, 15, 21, INK);
            c.rect(-20, -30, 11, 18, base);
            for j in 0..2 {
                let x = -24 + 8 * j;
                c.rect(x - 3, -33, 7, 21, NAVY);
                c.rect(x - 2, -32, 5, 18, lit);
                c.rect(x - 2, -30, 5, 4, trim);
                c.rect(x + 1, -26, 2, 11, STEEL);
                c.rect(x - 3, -17, 7, 3, shadow);
                c.rect(x - 2, -15, 5, 1, glow);
                poly(
                    c,
                    &[(x - 2, -12), (x + 2, -12), (x, -5 + wave * (1 - j * 2))],
                    glow,
                );
                c.rect(x, -11, 1, 4, WHITE);
            }
            line(c, (-19, -31), (-21, -42), 1, ICE);
            star(c, (-21, -42), 2, RUBY);
        }
        7 => {
            poly(
                c,
                &[
                    (-8, -14),
                    (-28, -41),
                    (-26, -21),
                    (-18, -13),
                    (-26, -8),
                    (-24, -3),
                    (-6, -8),
                ],
                INK,
            );
            poly(
                c,
                &[
                    (-8, -15),
                    (-27, -39),
                    (-24, -21),
                    (-15, -13),
                    (-24, -8),
                    (-23, -5),
                ],
                lit,
            );
            poly(c, &[(-26, -35), (-11, -16), (-19, -19)], base);
            path(c, &[(-27, -39), (-24, -22), (-15, -13)], 1, WHITE);
            line(c, (-25, -31), (-20, -31), 2, trim);
            line(c, (-21, -21), (-27, -13), 3, NAVY);
            line(c, (-24, -16), (-28, -11 + wave), 2, glow);
            gem(c, (-20, -19), 3, trim);
        }
        8 => {
            for d in [-1, 1] {
                let orbit = |a: f32| {
                    (
                        -16 + round(a.cos() * 10.),
                        -23 + round(a.sin() * 15. + a.cos() * 7. * d as f32),
                    )
                };
                let mut last = orbit(0.);
                for i in 1..=42 {
                    let q = orbit(i as f32 * std::f32::consts::TAU / 42.);
                    line(c, last, q, 1, if d > 0 { trim } else { glow });
                    last = q;
                }
                gem(
                    c,
                    orbit(t * 3. * d as f32),
                    3,
                    if d > 0 { trim } else { glow },
                );
            }
            star(c, (-19, -22), 5, glow);
            star(c, (-26, -40 + wave), 2, trim);
        }
        9 => {
            for (x, y) in [(-19, -37), (-25, -26), (-13, -26), (-18, -14)] {
                let y = y + wave;
                let p = [(x, y - 5), (x + 5, y + 4), (x - 5, y + 4), (x, y - 5)];
                poly(c, &p, shadow);
                path(c, &p, 1, lit);
                path(
                    c,
                    &[(x - 2, y), (x + 2, y), (x, y + 3), (x - 2, y)],
                    1,
                    trim,
                );
            }
            gem(c, (-19, -28 + wave), 3, WHITE);
        }
        10 => {
            for (x, h) in [(-26, 4), (-21, 6), (-15, 4)] {
                let y = -32 + wave / 2;
                c.oval(x, y, h, h - 1, shadow);
                c.oval(x, y - 1, h - 1, h - 2, lit);
                c.rect(x - 2, y - h + 1, 3, 1, WHITE);
            }
            for j in 0..4 {
                let x = -28 + 4 * j;
                let y = -26 + round(20. * (t * 1.2 + j as f32 * 0.39).rem_euclid(1.));
                line(c, (x, y), (x - 1, y + 2), 1, glow);
            }
            poly(
                c,
                &[
                    (-19, -31),
                    (-26, -20),
                    (-21, -21),
                    (-27, -11),
                    (-16, -23),
                    (-21, -23),
                ],
                trim,
            );
            path(c, &[(-19, -30), (-25, -21), (-21, -22)], 1, WHITE);
        }
        11 => {
            for j in 0..3 {
                let x = -22 + j * 3;
                let y = -14 - 9 * j;
                let w = 7 - j;
                c.rect(x - w + 2, y, 2 * w - 3, 11, shadow);
                for k in -1..=1 {
                    c.rect(x + k * 2, y + 1, 1, 5, glow);
                }
                poly(c, &[(x - w, y), (x, y - 7), (x + w, y), (x, y + 1)], TEAL);
                path(
                    c,
                    &[
                        (x - w - 1, y - 1),
                        (x - w + 2, y + 1),
                        (x + w - 2, y + 1),
                        (x + w + 1, y - 1),
                    ],
                    1,
                    GOLD,
                );
                line(c, (x - w + 2, y - 1), (x, y - 6), 1, trim);
            }
            star(c, (-16, -40), 2, GOLD);
        }
        12 => {
            // Hovering cat automaton connected by a luminous cable.
            let x = -22;
            let y = -29 + wave;
            let p = [(-8, -11), (-19, -7), (-25, -10), (x, y + 4)];
            path(c, &p, 3, shadow);
            path(c, &p, 1, glow);
            for d in [-1, 1] {
                poly(
                    c,
                    &[(x + d * 6, y - 9), (x + d * 6, y - 1), (x, y - 3)],
                    STEEL,
                );
                line(c, (x + d * 5, y - 7), (x + d * 4, y - 4), 1, trim);
            }
            c.oval(x, y, 7, 5, lit);
            c.oval(x, y, 6, 4, shadow);
            for d in [-1, 1] {
                c.rect(x + d * 3 - 1, y - 1, 2, 3, glow);
            }
            c.rect(x - 3, y + 6, 7, 1, trim);
            star(c, (x, y + 9), 2, glow);
        }
        13 => {
            for i in 0..5 {
                let p = [
                    (-5, -15),
                    (-15 - i * 2, -23 + i * 2),
                    (-15 - i * 2, -33 + i * 5),
                    (-19 - i * 2, -37 + i * 5),
                ];
                path(c, &p, 3, shadow);
                path(c, &p, 1, trim);
                pin(c, p[3], glow);
            }
            c.rect(-27, -19, 13, 13, INK);
            c.rect(-26, -18, 11, 11, trim);
            c.rect(-25, -17, 9, 9, base);
            for j in 0..4 {
                c.rect(-29, -17 + 3 * j, 4, 1, GOLD);
            }
            gem(c, (-21, -13), 4, glow);
        }
        14 => {
            let beam = [(-17, -5), (-17, -37), (-29, -29), (-10, -29)];
            path(c, &beam, 5, INK);
            path(c, &beam, 3, trim);
            for j in 0..3 {
                let y = -10 - j * 6;
                path(c, &[(-20, y), (-14, y - 3), (-20, y - 6)], 1, lit);
            }
            line(c, (-27, -28), (-27, -17 + wave), 1, LIGHT);
            ring(c, (-26, -15 + wave), 3, 3, trim);
            c.rect(-21, -35, 8, 7, base);
            c.rect(-20, -34, 6, 3, glow);
            star(c, (-17, -39), 2, RUBY);
        }
        15 => {
            for j in 0..4 {
                let a = (-28 + j * 4, -37 + j * 9);
                let b = (a.0 - 2, a.1 + 7);
                poly(c, &[a, (a.0 + 9, a.1 - 3), (b.0 + 9, b.1 - 3), b], NAVY);
                path(
                    c,
                    &[a, (a.0 + 9, a.1 - 3), (b.0 + 9, b.1 - 3), b, a],
                    1,
                    ICE,
                );
                line(c, (a.0 + 4, a.1 - 1), (b.0 + 4, b.1 - 1), 1, STEEL);
            }
            for i in 0..10 {
                let a = t + i as f32 * std::f32::consts::TAU / 10.;
                let q = |r: f32| (-21 + round(a.cos() * r), -23 + round(a.sin() * r));
                line(c, q(6.), q(9.), 1, lit);
            }
            c.oval(-21, -23, 6, 6, base);
            c.oval(-21, -24, 5, 5, lit);
            star(c, (-21, -24), 4, WHITE);
        }
        _ => unreachable!(),
    }
}

fn lapel(c: &mut Image, d: i32, base: Color, col: Color) {
    poly(
        c,
        &[(6 * d, -22), (2 * d, -21), (0, -14), (7 * d, -18)],
        base,
    );
    path(
        c,
        &[(5 * d, -22), (3 * d, -18), (5 * d, -18), (0, -14)],
        1,
        col,
    );
}

pub(super) fn front(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [shadow, base, lit, trim, glow] = s.colors;
    let sway = round((t * 2.4).sin());
    match id {
        0 => {
            // Feathered pauldrons and diagonal sash.
            for i in 0..3 {
                let y = -18 + i * 3;
                poly(
                    c,
                    &[(-5, y), (-16, y - 5), (-12, y + 1), (-7, y + 2)],
                    shadow,
                );
                path(c, &[(-16, y - 5), (-11, y), (-7, y + 1)], 1, trim);
                line(c, (-12, y - 2), (-8, y), 1, lit);
            }
            path(c, &[(-5, -21), (0, -15), (6, -20)], 2, shadow);
            line(c, (-4, -20), (1, -15), 1, GOLD);
            gem(c, (1, -16), 3, trim);
            for j in [-5, 4] {
                line(c, (j, -11), (j * 2, -6), 1, GOLD);
            }
        }
        1 => {
            poly(
                c,
                &[
                    (-8, -21),
                    (-3, -18),
                    (0, -19),
                    (6, -19),
                    (4, -14),
                    (-5, -14),
                ],
                shadow,
            );
            path(c, &[(-6, -20), (0, -17), (5, -20)], 1, glow);
            gem(c, (0, -16), 3, trim);
            c.rect(-2, -12, 5, 2, glow);
        }
        2 => {
            for d in [-1, 1] {
                line(c, (d * 5, -21), (d * 2, -10), 2, shadow);
                line(c, (d * 5, -19), (d * 3, -13), 1, trim);
                c.rect(d * 5 - 2, -9, 4, 2, trim);
            }
            for i in 0..5 {
                let x = -9 + 4 * i;
                c.oval(x, -21 + i.min(4 - i), 2, 2, ICE);
                c.rect(x - 1, -22 + i.min(4 - i), 3, 2, WHITE);
            }
            pin(c, (0, -12), glow);
        }
        3 => {
            for j in 0..3 {
                feather(
                    c,
                    (-4, -21 + j),
                    (-17, -21 + j * 4),
                    shadow,
                    if j == 1 { lit } else { base },
                );
            }
            line(c, (5, -20), (-7, -9), 3, BRASS);
            line(c, (5, -20), (-7, -9), 1, trim);
            gem(c, (1, -16), 3, glow);
            c.rect(-14, -14, 9, 8, shadow);
            c.rect(-13, -13, 7, 6, BRASS);
            path(c, &[(-13, -12), (-10, -10), (-7, -12)], 1, trim);
            c.rect(-10, -10, 1, 2, glow);
            line(c, (3, -10), (8, -6), 1, glow);
        }
        4 => {
            for d in [-1, 1] {
                lapel(c, d, shadow, trim);
                poly(
                    c,
                    &[(d * 2, -10), (d * 6, -11), (d * 12, -3), (d * 7, -4)],
                    lit,
                );
                path(c, &[(d * 2, -11), (d * 8, -4), (d * 13, -3)], 1, GOLD);
            }
            gem(c, (0, -15), 3, glow);
            poly(
                c,
                &[(-12, -20), (-16, -12), (-19, -4), (-11, -7), (-8, -14)],
                base,
            );
            path(c, &[(-16, -12), (-19, -4), (-11, -7)], 1, trim);
            for (x, y) in [(-14, -10), (-10, -18), (2, -6), (6, -4)] {
                star(c, (x, y + sway), 1, IVORY);
            }
            c.rect(-4, -11, 1, 7, GOLD);
            gem(c, (-4, -5), 2, lit);
        }
        5 => {
            poly(
                c,
                &[(-7, -22), (0, -19), (7, -21), (2, -12), (-4, -12)],
                lit,
            );
            path(c, &[(-6, -21), (0, -16), (5, -20)], 1, base);
            line(c, (6, -21), (-3, -13), 2, shadow);
            line(c, (5, -21), (-4, -13), 1, glow);
            poly(c, &[(-5, -10), (5, -10), (12, -3), (-7, -3)], lit);
            path(c, &[(-5, -9), (2, -5), (9, -4)], 1, TEAL);
            path(c, &[(2, -11), (4, -8), (4 + sway, -4)], 2, trim);
        }
        6 => {
            path(c, &[(-7, -19), (-2, -17), (4, -17), (7, -20)], 3, lit);
            c.rect(-6, -18, 12, 8, shadow);
            c.rect(-5, -17, 10, 6, lit);
            c.rect(-4, -16, 4, 3, NAVY);
            c.rect(-4, -15, 3, 1, glow);
            for j in 0..2 {
                c.rect(1, -16 + j * 2, 3, 1, trim);
            }
            path(c, &[(-6, -14), (-11, -9), (-16, -10), (-18, -16)], 3, NAVY);
            path(c, &[(-6, -14), (-11, -9), (-16, -10), (-18, -16)], 1, ICE);
            c.rect(-13, -20, 6, 3, trim);
            c.rect(-11, -20, 2, 2, GOLD);
        }
        7 => {
            // Pilot harness, rank bars, and a scarf streaming over the wing root.
            poly(
                c,
                &[
                    (-7, -20),
                    (-18, -23 + sway),
                    (-13, -19),
                    (-19, -18 + sway),
                    (-7, -16),
                ],
                trim,
            );
            for d in [-1, 1] {
                line(c, (d * 6, -20), (d * 3, -11), 3, NAVY);
                line(c, (d * 6, -20), (d * 3, -11), 1, IVORY);
            }
            for j in 0..2 {
                path(
                    c,
                    &[(-13, -20 + j * 2), (-10, -19 + j * 2), (-8, -20 + j * 2)],
                    1,
                    GOLD,
                );
            }
            path(c, &[(-5, -22), (1, -19), (5, -21)], 2, trim);
            c.rect(-3, -17, 7, 4, shadow);
            c.rect(-2, -16, 5, 2, glow);
        }
        8 => {
            for d in [-1, 1] {
                lapel(c, d, lit, WHITE);
                poly(
                    c,
                    &[(d * 3, -11), (d * 6, -11), (d * 11, -5), (d * 6, -4)],
                    lit,
                );
                line(c, (d * 4, -11), (d * 8, -6), 1, WHITE);
            }
            pin(c, (0, -16), trim);
        }
        9 => {
            for d in [-1, 1] {
                poly(
                    c,
                    &[(d * 3, -11), (d * 7, -11), (d * 13, -4), (d * 3, -8)],
                    base,
                );
                path(
                    c,
                    &[(d * 3, -11), (d * 10, -6), (d * 2, -5), (d * 3, -11)],
                    1,
                    lit,
                );
                line(c, (d * 7, -20), (0, -15), 2, shadow);
                line(c, (d * 6, -19), (0, -15), 1, GOLD);
            }
            gem(c, (0, -15), 3, lit);
        }
        10 => {
            poly(
                c,
                &[
                    (-14, -21),
                    (-7, -22),
                    (0, -18),
                    (5, -21),
                    (9, -19),
                    (1, -12),
                    (-7, -15),
                    (-16, -12),
                ],
                trim,
            );
            path(c, &[(-13, -21), (-5, -21), (0, -17), (6, -21)], 1, LIGHT);
            path(c, &[(-14, -17), (-7, -19), (0, -14), (6, -18)], 1, shadow);
            for i in 0..2 {
                let x = -7 + 5 * i;
                line(c, (x, -14), (x + sway, -7), 1, IVORY);
                c.rect(x - 1 + sway, -9, 3, 2, trim);
            }
            path(c, &[(0, -12), (6, -6), (10, -6)], 2, GOLD);
            pin(c, (0, -15), glow);
        }
        11 => {
            for d in [-1, 1] {
                lapel(c, d, shadow, glow);
                poly(
                    c,
                    &[(d * 3, -11), (d * 8, -9), (d * 13, -3), (d * 3, -4)],
                    trim,
                );
                path(c, &[(d * 3, -8), (d * 7, -5), (d * 10, -5)], 1, GOLD);
            }
            poly(c, &[(-18, -21), (-10, -23), (-4, -18), (-14, -16)], TEAL);
            path(c, &[(-18, -21), (-15, -18), (-4, -18)], 1, GOLD);
            gem(c, (0, -14), 3, trim);
        }
        12 => {
            for d in [-1, 1] {
                poly(
                    c,
                    &[
                        (d * 8, -22),
                        (d * 13, -17),
                        (d * 10, -19),
                        (d * 5, -16),
                        (0, -18),
                    ],
                    shadow,
                );
                path(c, &[(d * 8, -22), (d * 5, -16), (0, -18)], 1, glow);
                path(c, &[(d * 4, -11), (d * 5, -7), (d * 10, -5)], 1, trim);
            }
            gem(c, (0, -16), 3, glow);
        }
        13 => {
            for d in [-1, 1] {
                path(c, &[(6 * d, -21), (4 * d, -17), (0, -17)], 1, trim);
                path(c, &[(5 * d, -14), (2 * d, -15), (2 * d, -18)], 1, glow);
            }
            c.rect(-3, -20, 7, 7, shadow);
            c.rect(-2, -19, 5, 5, GOLD);
            c.rect(-1, -18, 3, 3, TEAL);
        }
        14 => {
            for d in [-1, 1] {
                line(c, (d * 5, -21), (d * 2, -10), 3, trim);
                line(c, (d * 5, -21), (d * 2, -10), 1, IVORY);
            }
            c.rect(-7, -12, 14, 4, BRASS);
            for i in 0..2 {
                c.rect(-7 + i * 7, -12, 5, 3, trim);
            }
        }
        15 => {
            for d in [-1, 1] {
                lapel(c, d, lit, WHITE);
                for j in 0..3 {
                    let x = d * (2 + j * 3);
                    poly(
                        c,
                        &[(x, -11), (x + 3 * d, -10), (x + 5 * d, -4), (x, -6)],
                        if j % 2 == 0 { lit } else { trim },
                    );
                    line(c, (x, -10), (x + 3 * d, -5), 1, base);
                }
            }
            for i in 0..3 {
                feather(
                    c,
                    (-6, -18),
                    (-17, -23 + i * 4),
                    base,
                    if i == 1 { trim } else { lit },
                );
            }
            gem(c, (0, -16), 4, glow);
        }
        _ => unreachable!(),
    }
}

// Local offsets share the resting wrist at (-10, -12). Belts and shoulder
// pieces stay on the torso while these objects travel with the free hand.
pub(super) fn offhand(c: &mut Image, id: u8, s: &Set, t: f32) {
    let [shadow, base, lit, trim, glow] = s.colors;
    let sway = round((t * 2.4).sin());
    match id {
        0 => {
            poly(c, &[(-11, -12), (-16, -11), (-22, -4), (-15, -7)], lit);
            line(c, (-14, -8), (-22, -4), 1, LIGHT);
            line(c, (-16, -13), (-12, -8), 2, GOLD);
            c.rect(-12, -14, 4, 3, shadow);
        }
        1 => {
            c.rect(-17, -19, 12, 11, INK);
            c.rect(-16, -18, 10, 8, STEEL);
            for i in 0..2 {
                let x = -16 + i * 5;
                c.rect(x, -17, 4, 7, base);
                c.rect(x, -16, 4, 2, lit);
                c.rect(x, -11, 4, 1, glow);
            }
            path(c, &[(-16, -19), (-14, -22), (-8, -21), (-6, -19)], 2, trim);
            pin(c, (-11, -14), glow);
        }
        2 => {
            c.rect(-17, -16, 12, 10, NAVY);
            c.rect(-16, -15, 10, 8, trim);
            c.rect(-12, -14, 2, 6, WHITE);
            c.rect(-14, -12, 6, 2, WHITE);
            c.rect(-14, -18, 6, 2, STEEL);
        }
        5 => {
            for j in [0, 1] {
                let x = if j == 0 { -17 } else { -11 };
                poly(
                    c,
                    &[
                        (x, -18 + j),
                        (x + 6, -17 - j),
                        (x + 6, -9 - j),
                        (x, -10 + j),
                    ],
                    INK,
                );
                poly(
                    c,
                    &[
                        (x + 1, -17 + j),
                        (x + 5, -16 - j),
                        (x + 5, -10 - j),
                        (x + 1, -11 + j),
                    ],
                    IVORY,
                );
                for k in 0..2 {
                    c.rect(x + 2, -15 + k * 2, 3, 1, base);
                }
            }
            c.rect(-11, -17, 1, 9, trim);
        }
        7 => {
            c.rect(-13, -14, 6, 4, base);
            c.rect(-12, -13, 3, 1, trim);
        }
        8 => {
            c.rect(-16, -15, 10, 6, lit);
            c.rect(-15, -13, 8, 3, glow);
            poly(
                c,
                &[
                    (-15, -14),
                    (-12, -18),
                    (-12, -21),
                    (-10, -21),
                    (-10, -18),
                    (-7, -14),
                ],
                ICE,
            );
            line(c, (-13, -20), (-9, -20), 2, shadow);
            star(c, (-11, -13 + sway), 2, trim);
        }
        9 => {
            let a = (-12, -22 + sway);
            path(c, &[a, (-18, -11), (-7, -11), a], 2, trim);
            path(c, &[a, (-18, -11), (-7, -11), a], 1, LIGHT);
            gem(c, (-12, -15), 3, lit);
        }
        11 => {
            c.rect(-16, -16, 9, 8, shadow);
            for i in 0..2 {
                c.rect(-14 + i * 4, -15, 2, 5, glow);
            }
            c.rect(-17, -10, 11, 2, lit);
        }
        12 => {
            c.rect(-16, -17, 10, 7, shadow);
            c.rect(-15, -16, 8, 5, TEAL);
            path(c, &[(-14, -14), (-12, -15), (-11, -13), (-8, -14)], 1, glow);
            c.rect(-15, -10, 4, 1, trim);
        }
        13 => {
            c.rect(-16, -19, 10, 10, INK);
            c.rect(-15, -18, 8, 8, base);
            for i in 0..2 {
                let y = -16 + i * 3;
                path(c, &[(-15, y), (-12, y), (-10, y - 2), (-7, y - 2)], 1, trim);
                c.rect(-15, y, 2, 2, glow);
            }
        }
        14 => {
            ring(c, (-11, -11), 5, 5, trim);
            ring(c, (-11, -11), 4, 4, GOLD);
            c.rect(-12, -14, 3, 4, STEEL);
            c.rect(-14, -15, 7, 2, NAVY);
            c.rect(-14, -15, 3, 1, ICE);
        }
        15 => {
            c.oval(-11, -12, 4, 3, trim);
            star(c, (-11, -13), 3, lit);
        }
        _ => {}
    }
}

// Carbon-wrapped grip with a metal pommel.
fn grip(c: &mut Image, y: i32, accent: Color) {
    c.rect(-1, y, 3, 6 - y, BRASS);
    c.rect(-1, y, 1, 5 - y, GOLD);
    c.rect(-1, -4, 3, 8, NAVY);
    for j in [-4, -1, 2] {
        line(c, (-1, j + 1), (1, j), 1, accent);
    }
    c.rect(-2, 4, 5, 2, GOLD);
    c.rect(-2, 4, 2, 1, LIGHT);
}

// Offset parallel rays form an energy core with a one-pixel highlight.
fn seam(c: &mut Image, a: Pt, b: Pt, col: Color) {
    line(c, a, b, 3, col);
    line(c, a, b, 1, WHITE);
}

pub(super) fn weapon(c: &mut Image, id: u8, s: &Set) {
    let [shadow, base, lit, trim, glow] = s.colors;
    match id {
        0 => {
            grip(c, -9, RUBY);
            // Twin unequal falchions. The shorter one hooks inward.
            poly(
                c,
                &[(-2, -6), (-6, -15), (-6, -23), (-2, -18), (0, -8)],
                base,
            );
            path(c, &[(-6, -23), (-6, -17), (-3, -9)], 1, GOLD);
            line(c, (-5, -20), (-3, -15), 1, LIGHT);
            poly(
                c,
                &[(0, -6), (4, -11), (8, -26), (3, -22), (-1, -13)],
                shadow,
            );
            poly(c, &[(1, -8), (5, -14), (7, -25), (2, -18)], lit);
            path(c, &[(8, -26), (6, -15), (3, -10)], 1, LIGHT);
            path(c, &[(3, -14), (4, -18), (3, -17), (6, -23)], 1, GOLD);
            poly(
                c,
                &[
                    (-7, -10),
                    (-3, -7),
                    (4, -7),
                    (8, -12),
                    (6, -6),
                    (1, -3),
                    (-5, -5),
                ],
                BRASS,
            );
            path(c, &[(-7, -10), (-3, -7), (4, -7), (8, -12)], 1, GOLD);
            gem(c, (0, -6), 3, RUBY);
        }
        1 => {
            grip(c, -22, lit);
            c.rect(-2, -14, 5, 8, shadow);
            seam(c, (0, -14), (0, -8), glow);
            for d in [-1, 1] {
                let x = if d == 1 { 4 } else { -9 };
                poly(
                    c,
                    &[(d * 3, -22), (d * 9, -24), (d * 9, -11), (d * 4, -12)],
                    base,
                );
                c.rect(x, -23, 5, 12, lit);
                c.rect(x, -19, 5, 7, base);
                c.rect(x, -22, 5, 1, WHITE);
                for y in [-20, -17, -14] {
                    c.rect(x + 1, y, 3, 1, shadow);
                }
                c.rect(if d == 1 { 8 } else { -9 }, -20, 2, 7, glow);
            }
            c.rect(-3, -25, 7, 14, shadow);
            c.rect(-2, -24, 5, 2, trim);
            gem(c, (0, -17), 5, glow);
            path(c, &[(1, -21), (-1, -17), (1, -17), (-1, -13)], 1, WHITE);
        }
        2 => {
            path(c, &[(1, 6), (-2, -5), (1, -20)], 4, NAVY);
            path(c, &[(1, 6), (-2, -5), (1, -20)], 2, trim);
            for j in 0..3 {
                c.rect(-2, -2 - j * 3, 3, 1, INK);
            }
            poly(
                c,
                &[
                    (-9, -15),
                    (-6, -21),
                    (1, -24),
                    (7, -22),
                    (9, -18),
                    (4, -19),
                    (0, -18),
                    (-3, -14),
                    (-4, -17),
                ],
                base,
            );
            poly(
                c,
                &[(-9, -15), (-5, -21), (1, -24), (6, -22), (0, -21)],
                ICE,
            );
            path(c, &[(-9, -15), (-6, -21), (1, -24), (6, -22)], 1, WHITE);
            poly(c, &[(5, -20), (8, -23), (9, -16)], lit);
            gem(c, (0, -20), 3, trim);
            star(c, (-5, -22), 2, WHITE);
            line(c, (-2, 5), (4, 4), 2, ICE);
        }
        3 => {
            // Strung from the feathered nock to the lower recurve.
            path(c, &[(-5, -26), (-7, -7), (-6, 6)], 1, IVORY);
            path(
                c,
                &[(-5, -26), (1, -21), (3, -15), (1, -8), (0, 0), (-6, 6)],
                3,
                BRASS,
            );
            path(
                c,
                &[(-5, -26), (1, -21), (3, -15), (1, -8), (0, 0), (-6, 6)],
                1,
                GOLD,
            );
            for j in 0..3 {
                let y = -13 + j * 4;
                poly(
                    c,
                    &[(1, y), (9 - j, y - 9), (7 - j, y - 2), (1, y + 2)],
                    base,
                );
                line(c, (2, y), (9 - j, y - 9), 1, lit);
            }
            line(c, (-8, -7), (9, -7), 1, LIGHT);
            poly(c, &[(5, -10), (9, -7), (5, -4), (6, -7)], GOLD);
            path(c, &[(-9, -10), (-6, -7), (-9, -4)], 1, lit);
            gem(c, (1, -7), 3, glow);
        }
        4 => {
            grip(c, -11, lit);
            ring(c, (0, -16), 8, 8, GOLD);
            ring(c, (0, -16), 4, 10, lit);
            line(c, (-8, -11), (7, -21), 1, IVORY);
            c.oval(0, -16, 5, 5, shadow);
            c.oval(-1, -17, 4, 4, base);
            star(c, (-1, -17), 4, IVORY);
            path(c, &[(-9, -13), (3, -14), (9, -18)], 1, GOLD);
            for q in [(-7, -20), (6, -11), (0, -25)] {
                gem(c, q, 2, lit);
            }
        }
        5 => {
            grip(c, -15, TEAL);
            c.rect(-2, -15, 5, 9, shadow);
            c.rect(-2, -14, 1, 8, glow);
            for y in [-16, -13, -8] {
                c.rect(-3, y, 7, 2, GOLD);
            }
            poly(
                c,
                &[
                    (-3, -17),
                    (-4, -21),
                    (-2, -24),
                    (5, -27),
                    (3, -23),
                    (4, -20),
                    (2, -17),
                ],
                INK,
            );
            poly(
                c,
                &[(-3, -17), (-3, -20), (0, -23), (2, -19), (2, -17)],
                lit,
            );
            line(c, (-1, -20), (1, -23), 1, STEEL);
            path(c, &[(-2, -12), (-6, -10), (-7, -5), (-5, -2)], 1, trim);
            gem(c, (-5, -2), 2, RUBY);
            c.oval(6, -22, 1, 2, shadow);
        }
        6 => {
            // Twin boosters flank a swept wing with a blue canopy.
            poly(
                c,
                &[
                    (-2, 5),
                    (-3, -9),
                    (-8, -4),
                    (-7, -12),
                    (0, -25),
                    (8, -11),
                    (9, -4),
                    (3, -8),
                    (2, 5),
                ],
                shadow,
            );
            for d in [-1, 1] {
                let x = if d < 0 { -8 } else { 4 };
                c.rect(x, -21, 5, 13, base);
                c.rect(x, -20, 2, 10, lit);
                c.rect(x, -22, 5, 3, trim);
                c.rect(x, -18, 5, 1, NAVY);
                c.rect(x, -11, 5, 2, glow);
                line(c, (d * 6, -14), (d * 9, -4), 2, trim);
            }
            poly(c, &[(-3, -4), (-3, -17), (0, -27), (3, -17), (3, -5)], lit);
            poly(c, &[(0, -26), (3, -16), (2, -5), (0, -6)], base);
            poly(
                c,
                &[(-2, -15), (0, -20), (2, -15), (1, -13), (-1, -13)],
                NAVY,
            );
            line(c, (-1, -15), (0, -18), 1, glow);
            c.rect(-2, -6, 5, 3, trim);
            c.rect(-1, 2, 3, 3, lit);
        }
        7 => {
            for d in [-1, 1] {
                // Four swept blades around an off-axis turbine.
                poly(
                    c,
                    &[
                        (0, -10),
                        (d * 2, -25),
                        (d * 9, -18),
                        (d * 4, -18),
                        (d * 4, -12),
                    ],
                    STEEL,
                );
                poly(c, &[(0, -10), (d * 2, -25), (d * 3, -15)], lit);
                line(c, (d * 2, -25), (d * 9, -18), 1, WHITE);
                line(c, (d * 5, -21), (d * 8, -18), 2, trim);
                poly(
                    c,
                    &[(0, -10), (d * 9, -10), (d * 6, 2), (d * 5, -5), (d * 2, 3)],
                    base,
                );
                path(c, &[(d * 2, 3), (d * 5, -6), (d * 9, -10)], 1, ICE);
            }
            ring(c, (0, -10), 5, 5, WHITE);
            gem(c, (0, -10), 4, trim);
            c.rect(-1, -5, 3, 8, NAVY);
            c.rect(0, -3, 1, 6, glow);
        }
        8 => {
            c.rect(-2, -12, 5, 17, shadow);
            for d in [-1, 1] {
                let x = 5 * d;
                let col = if d == 1 { trim } else { glow };
                poly(
                    c,
                    &[
                        (x - 2, -24),
                        (x + 2, -24),
                        (x + 2, -7),
                        (0, -2),
                        (x - 2, -9),
                    ],
                    NAVY,
                );
                c.rect(x - 1, -25, 3, 14, base);
                c.rect(x - 1, -23, 3, 1, WHITE);
                c.rect(x, -24, 1, 15, col);
                for y in [-19, -16, -13] {
                    c.rect(x - 2, y, 5, 1, lit);
                }
                line(c, (x, -9), (0, -5), 2, col);
            }
            ring(c, (0, -13), 8, 5, trim);
            ring(c, (0, -15), 7, 4, glow);
            star(c, (0, -14), 4, WHITE);
            gem(c, (0, -6), 3, glow);
            c.rect(-1, 3, 3, 2, trim);
        }
        9 => {
            // A Penrose blade in three interwoven facets.
            for (p, col) in [
                ([(0, -26), (3, -24), (-6, -9), (-10, -8)], lit),
                ([(-10, -8), (-6, -9), (7, -9), (9, -5)], trim),
                ([(9, -5), (4, -8), (-1, -19), (2, -25)], base),
            ] {
                poly(c, &p, col);
            }
            path(
                c,
                &[(0, -26), (-10, -8), (-7, -5), (9, -5), (1, -23)],
                1,
                ICE,
            );
            path(c, &[(-4, -11), (0, -18), (4, -11), (-4, -11)], 1, GOLD);
            path(c, &[(-7, -7), (0, 5), (7, -7)], 2, lit);
            gem(c, (0, -13), 2, WHITE);
            gem(c, (0, -4), 3, trim);
        }
        10 => {
            c.rect(-1, -26, 3, 29, base);
            c.rect(0, -25, 1, 28, trim);
            path(c, &[(-6, 2), (-5, 5), (-1, 5), (0, 2)], 2, GOLD);
            poly(
                c,
                &[
                    (-9, -11),
                    (-7, -19),
                    (0, -24),
                    (7, -19),
                    (9, -11),
                    (5, -13),
                    (0, -10),
                    (-5, -13),
                ],
                shadow,
            );
            for d in [-1, 1] {
                poly(
                    c,
                    &[(0, -23), (d * 6, -19), (d * 9, -12), (d * 5, -15)],
                    lit,
                );
                poly(c, &[(0, -23), (d * 4, -14), (0, -12)], base);
                path(c, &[(0, -23), (d * 4, -14), (d * 9, -12)], 1, trim);
                c.rect(d * 8, -10, 1, 3, glow);
            }
            path(c, &[(1, -22), (-2, -17), (1, -17), (-1, -13)], 1, WHITE);
            star(c, (0, -25), 2, trim);
        }
        11 => {
            grip(c, -24, trim);
            for j in 0..3 {
                let y = -11 - j * 5;
                let w = 8 - j * 2;
                c.rect(-w + 2, y, w * 2 - 3, 5, shadow);
                for x in -w / 3..=w / 3 {
                    c.rect(x * 2, y + 1, 1, 2, glow);
                }
                poly(
                    c,
                    &[(-w, y), (0, y - 4), (w, y), (w - 2, y + 1), (-w + 2, y + 1)],
                    TEAL,
                );
                path(
                    c,
                    &[
                        (-w - 1, y - 1),
                        (-w + 1, y + 1),
                        (w - 1, y + 1),
                        (w + 1, y - 1),
                    ],
                    1,
                    GOLD,
                );
                line(c, (-w + 1, y), (0, y - 3), 1, trim);
            }
            star(c, (0, -25), 2, GOLD);
            gem(c, (0, -6), 2, trim);
        }
        12 => {
            for d in [-1, 1] {
                poly(
                    c,
                    &[(d * 2, -12), (d * 8, -23), (d * 9, -17), (d * 6, -10)],
                    lit,
                );
                poly(
                    c,
                    &[(d * 2, -9), (d * 9, -12), (d * 7, -5), (d * 5, -4)],
                    base,
                );
                line(c, (d * 3, -10), (d * 8, -18), 1, glow);
                line(c, (d * 6, -18), (d * 5, -25), 1, trim);
                line(c, (d * 4, -22), (d * 9, -23), 2, FROST);
                line(c, (d * 6, -5), (d * 9, -1), 1, trim);
            }
            c.oval(0, -14, 5, 6, shadow);
            c.oval(0, -16, 4, 3, TEAL);
            c.rect(-3, -16, 7, 2, glow);
            c.rect(-2, -16, 2, 1, WHITE);
            poly(c, &[(-3, -10), (3, -10), (0, 4)], NAVY);
            for y in [-7, -4, -1] {
                c.rect(-1, y, 3, 1, trim);
            }
            gem(c, (0, -10), 3, glow);
        }
        13 => {
            grip(c, -10, lit);
            poly(c, &[(-4, -8), (-4, -15), (5, -27), (3, -13), (0, -7)], base);
            poly(c, &[(-4, -15), (5, -27), (-2, -14), (-1, -8)], trim);
            path(c, &[(5, -27), (2, -14), (0, -9)], 1, WHITE);
            for j in 0..3 {
                let x = -6 + j * 2;
                path(c, &[(x, -6), (x, -11), (x - 2, -13)], 1, trim);
                c.rect(x - 3, -14, 2, 2, glow);
            }
            poly(
                c,
                &[(-7, -8), (0, -5), (7, -10), (4, -4), (0, -2), (-4, -3)],
                GOLD,
            );
            gem(c, (0, -6), 3, glow);
        }
        14 => {
            c.rect(-2, -23, 5, 28, shadow);
            c.rect(-1, -23, 3, 25, lit);
            for d in [-1, 1] {
                path(c, &[(0, -6), (d * 9, -11), (d * 8, -18), (0, -15)], 1, GOLD);
                path(c, &[(0, -16), (d * 5, -17), (d * 9, -11)], 3, STEEL);
                line(c, (d * 5, -17), (d * 9, -11), 1, WHITE);
                c.rect(d * 8 - 1, -12, 3, 4, trim);
                path(c, &[(0, -21), (d * 5, -20), (d * 4, -23)], 2, trim);
            }
            poly(c, &[(-3, -20), (0, -27), (3, -20), (0, -22)], ICE);
            c.rect(0, -22, 1, 18, NAVY);
            gem(c, (0, -7), 3, trim);
            c.rect(-2, 2, 5, 2, trim);
        }
        15 => {
            grip(c, -8, trim);
            for i in 0..8 {
                let a = std::f32::consts::TAU * i as f32 / 8.;
                let p = |r: f32, d: f32| (round(r * (a + d).cos()), -15 + round(r * (a + d).sin()));
                let tip = p(if i == 2 || i == 6 { 11. } else { 9. }, 0.);
                poly(
                    c,
                    &[p(5., -0.25), tip, p(6., 0.32)],
                    if i % 2 == 0 { lit } else { base },
                );
                line(c, p(5., -0.25), tip, 1, trim);
            }
            c.oval(0, -15, 6, 6, shadow);
            ring(c, (0, -15), 6, 6, GOLD);
            gem(c, (0, -15), 5, glow);
            star(c, (0, -15), 3, LIGHT);
        }
        _ => unreachable!(),
    }
}
