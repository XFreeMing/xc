//! Hand-posed cut-ins above the weapon action. Local coordinates attach fine
//! engraved lines and inset panels to the same joints as the moving armour.
use super::*;

const BLACK: Color = 0x120e2b;
const IVORY: Color = 0xfff6cc;
const AMBER: Color = 0xffac34;
const OCHRE: Color = 0xb45a1c;
const EMBER: Color = 0xfa3f0e;
const RUBY: Color = 0xbb0d39;
const WINE: Color = 0x520e32;
const AZURE: Color = 0x039bfc;
const NAVY: Color = 0x17195d;
const TIDE: Color = 0x083b5f;
const MINT: Color = 0x70ffe6;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    match role {
        0 => crossing(c, t),
        1 => gauntlet(c, t),
        2 => glacier(c, t),
        3 => falcon(c, t),
        4 => armillary(c, t),
        5 => calligraphy(c, t),
        6 => starship(c, t),
        7 => squadron(c, t),
        _ => unreachable!(),
    }
}

fn plate<const N: usize>(
    c: &mut Image,
    at: impl Fn(i32, i32) -> Pt,
    points: [Pt; N],
    color: Color,
) {
    facet(c, &points.map(|(x, y)| at(x, y)), color);
}
fn edge<const N: usize>(c: &mut Image, at: impl Fn(i32, i32) -> Pt, points: [Pt; N], color: Color) {
    path(c, &points.map(|(x, y)| at(x, y)), 1, color);
}
fn flare(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    if r < 1 {
        return;
    }
    for d in [-1, 1] {
        facet(c, &[(x, y - 2), (x + d * r * 2, y), (x, y + 2)], col);
        facet(
            c,
            &[(x - 2, y), (x + d * r / 5, y + d * r), (x + 2, y)],
            col,
        );
        line(c, (x, y), (x + d * r, y), 1, SNOW);
        line(c, (x, y), (x + d * r / 7, y + d * r / 2), 1, SNOW);
    }
    c.oval(x, y, r / 5 + 1, r / 5 + 1, SNOW);
}

// A bright, tapered edge over a deeper second pass. Head first.
fn jet(c: &mut Image, start: Pt, end: Pt, w: i32, deep: Color, lit: Color) {
    for (width, tint, len) in [(w, deep, 1.), (w * 2 / 3, lit, 0.86), (w / 3, SNOW, 0.64)] {
        ribbon(c, &[start, lerp(start, end, len)], width.max(1), tint);
    }
}

fn crossing(c: &mut Image, t: f32) {
    let impact = ramp(t, 0.29, 0.59);
    for d in [-1, 1] {
        let f = ease(ramp(t, 0.03 + if d == 1 { 0.06 } else { 0. }, 0.46));
        let theta = 0.18 + 0.69 * (1. - f) + if d > 0 { 0.14 } else { 0.04 };
        let x = 235 - d * round((1. - f) * 108.) + d * round(76. * ease(ramp(t, 0.51, 0.80)));
        let y = 35 + d * 4;
        let at = |u: i32, v: i32| {
            let dx = u as f32;
            let dy = v as f32 - dx * dx * 0.00065;
            (x + d * round(dx + theta * dy), y + round(dy - theta * dx))
        };
        // Thin white leading edge, molten core and translucent-looking wake.
        for (s, w, col) in [
            (0, 19, 0x87103a),
            (-2, 15, 0xe02014),
            (-4, 10, 0xff6b16),
            (-4, 6, 0xffdb5d),
            (-4, 2, SNOW),
            (-14, 2, AMBER),
            (8, 2, EMBER),
        ] {
            let sweep = |u: f32| {
                let a = (u - 0.48) * 2.;
                at(round(140. * a), s + round(31. * a * a))
            };
            let points: [Pt; 41] = std::array::from_fn(|j| sweep(j as f32 / 40.));
            for i in 1..=40 {
                let size = round(w as f32 * arc(i as f32 / 40.));
                if size > 0 {
                    line(c, points[i - 1], points[i], size, col);
                }
            }
        }
        for i in 0..37 {
            let a = (i as f32 * 0.618 + t * 0.86).fract();
            let u = round(170. * a) - 67;
            let v = round((0.00095 * u as f32 * u as f32) - 6.);
            let h = round((3. + ((i * 19) % 18) as f32) * arc(a));
            let col = if i % 3 == 0 { AMBER } else { EMBER };
            plate(
                c,
                at,
                [
                    (u - 8, v + 5),
                    (u - 19, v - h - 4),
                    (u - 6, v - h / 2),
                    (u + 5, v),
                ],
                col,
            );
            edge(c, at, [(u - 4, v), (u - 10, v - h)], IVORY);
        }
        plate(c, at, [(-68, 6), (96, 1), (116, -8), (-66, -5)], WINE);
        plate(c, at, [(-66, -4), (111, -6), (92, 0), (-66, 3)], AMBER);
        plate(c, at, [(-65, -3), (111, -6), (92, -2), (-66, 1)], IVORY);
        edge(c, at, [(-57, 3), (33, 1), (92, 0), (116, -8)], SNOW);
        edge(c, at, [(-56, 5), (-6, 4), (46, 3), (87, -1)], 0x721544);
        edge(c, at, [(-57, -6), (-23, -6), (32, -5)], RUBY);
        for j in 0..12 {
            let u = j * 7 - 51;
            if j % 4 == 0 {
                line(c, at(u, -3), at(u + 3, 1), 1, SNOW);
            }
            edge(c, at, [(u, -3), (u + 4, -1)], GOLD);
        }
        // Braided grip and flame-shaped hand guard with a garnet centre.
        plate(c, at, [(-108, -4), (-61, -5), (-61, 5), (-108, 4)], BLACK);
        for i in 0..6 {
            let u = -105 + i * 6;
            plate(
                c,
                at,
                [(u, -3), (u + 4, 0), (u, 3), (u - 2, 0)],
                if i % 2 == 0 { EMBER } else { RUBY },
            );
            edge(c, at, [(u - 2, -3), (u + 2, 0)], AMBER);
        }
        for h in [-1, 1] {
            plate(
                c,
                at,
                [
                    (-70, 0),
                    (-77, 12 * h),
                    (-66, 9 * h),
                    (-51, 18 * h),
                    (-59, 7 * h),
                    (-42, 9 * h),
                    (-54, 0),
                ],
                BLACK,
            );
            plate(
                c,
                at,
                [
                    (-69, 0),
                    (-74, 10 * h),
                    (-66, 7 * h),
                    (-53, 16 * h),
                    (-62, 5 * h),
                    (-47, 8 * h),
                    (-58, 2 * h),
                ],
                OCHRE,
            );
            edge(
                c,
                at,
                [
                    (-74, 10 * h),
                    (-66, 7 * h),
                    (-53, 16 * h),
                    (-62, 5 * h),
                    (-47, 8 * h),
                ],
                GOLD,
            );
            edge(c, at, [(-70, 3 * h), (-65, h), (-54, 5 * h)], IVORY);
        }
        for u in [-107, -64] {
            let q = at(u, 0);
            c.oval(q.0, q.1, 6, 5, BLACK);
            c.oval(q.0, q.1, 5, 4, GOLD);
            c.oval(q.0, q.1, 3, 3, RUBY);
            c.rect(q.0 - 2, q.1 - 2, 3, 2, IVORY);
        }
    }
    for i in 0..56 {
        let q = (t * 1.72 + i as f32 * 0.217).fract();
        let a = i as f32 * 2.4 + q * 0.27;
        let p = |r: f32| {
            (
                235 + round(142. * r * a.cos()),
                36 + round(53. * r * a.sin() + q * q * 9.),
            )
        };
        line(
            c,
            p(q),
            p(q * 0.85),
            if i % 4 == 0 { 2 } else { 1 },
            if i % 2 == 0 { AMBER } else { EMBER },
        );
        if i % 3 == 0 {
            line(c, p(q), p(q * 0.94), 1, SNOW);
        }
    }
    if impact > 0. {
        let v = arc(impact);
        for i in 0..13 {
            let a = i as f32 * 2.411;
            jet(
                c,
                (235, 35),
                polar((235, 35), a, v * (18. + ((i * 37) % 32) as f32)),
                5,
                EMBER,
                GOLD,
            );
        }
        flare(c, (235, 35), round(26. * v), IVORY);
    }
}

fn gauntlet(c: &mut Image, t: f32) {
    let advance = ease(ramp(t, 0.10, 0.52));
    let x = 172 + round(127. * advance + 14. * ramp(t, 0.5, 0.76));
    let y = 41 + round(5. * (t * 9.).cos());
    let at = |u: i32, v: i32| (x + u + v / 5, y + v + u / 11);
    let plasma = 0x7a35e9;
    let shell = 0x6355b4;
    let edge_light = 0xc3bcff;
    for i in 0..28 {
        let q = (t * 2.5 + i as f32 * 0.618).fract();
        let h = i * 31 % 59 - 29;
        let a = at(-24 - round(q * 118.), h);
        jet(
            c,
            a,
            (a.0 - 24 - i % 5 * 13, a.1 - h / 5),
            2 + i % 4,
            plasma,
            if i % 3 == 0 { CYAN } else { edge_light },
        );
    }
    // Hydraulic frame, pipes and three independently locking vanes.
    plate(
        c,
        at,
        [
            (-132, -6),
            (-105, -18),
            (-64, -21),
            (-34, -29),
            (-3, -23),
            (13, 26),
            (-50, 23),
            (-95, 16),
        ],
        BLACK,
    );
    for j in -2..=2 {
        let v = j * 5;
        line(c, at(-140, v), at(-52, v * 2), 4, shell);
        line(c, at(-127, v - 1), at(-55, v * 2 - 1), 1, edge_light);
    }
    for j in 0..4 {
        let u = -108 + j * 20 - round(29. * (1. - out(ramp(t, 0.02 + j as f32 * 0.05, 0.34))));
        let local = |a, b| at(u + a, b);
        let r = 14 + j * 4;
        plate(
            c,
            local,
            [
                (-19, -r),
                (10, -r - 2),
                (22, -6),
                (21, 13),
                (4, r),
                (-15, r - 4),
                (-2, 7),
                (-3, -7),
            ],
            BLACK,
        );
        plate(
            c,
            local,
            [(-15, -r + 1), (9, -r), (17, -8), (2, -3), (-3, -9)],
            shell,
        );
        plate(c, local, [(-14, -r + 2), (8, -r), (1, -r + 7)], edge_light);
        plate(
            c,
            local,
            [(-2, 2), (13, -3), (18, 9), (4, r - 3), (-10, r - 5)],
            NAVY,
        );
        edge(c, local, [(7, -r), (19, -7), (18, 10), (4, r - 2)], CYAN);
        edge(c, local, [(8, -r), (20, -7), (19, 10)], SNOW);
        for n in 0..4 {
            let b = n * 3;
            edge(
                c,
                local,
                [(1, b + 3), (10, b)],
                if n == 0 { CYAN } else { plasma },
            );
        }
        c.oval(local(4, -4).0, local(4, -4).1, 3, 3, BLACK);
        line(c, local(3, -5), local(6, -4), 1, GOLD);
    }
    // The heel of the palm is visible under the folded fingers.
    plate(
        c,
        at,
        [
            (-49, -23),
            (-21, -34),
            (12, -30),
            (27, -15),
            (29, 18),
            (11, 34),
            (-31, 30),
            (-48, 11),
        ],
        BLACK,
    );
    plate(
        c,
        at,
        [(-46, -21), (-22, -31), (5, -27), (-10, -3), (-32, 1)],
        shell,
    );
    edge(c, at, [(-46, -21), (-21, -32), (12, -29)], edge_light);
    plate(
        c,
        at,
        [(-44, -20), (-25, -27), (-19, -22), (-33, -12)],
        0x8472e0,
    );
    for i in 0..4 {
        let v = -24 + i * 15;
        let split =
            round((1. - ease(ramp(t, 0.03 + i as f32 * 0.044, 0.30 + i as f32 * 0.02))) * 21.);
        let u = ([5, 9, 6, -1][i as usize]) + split;
        let joint = |a, b| at(a + u, b + v + split * (2 * i - 3) / 2);
        plate(
            c,
            joint,
            [
                (-21, -9),
                (11, -10),
                (26, -5),
                (26, 5),
                (12, 10),
                (-16, 8),
                (-22, 3),
            ],
            BLACK,
        );
        plate(
            c,
            joint,
            [(-16, -7), (10, -8), (19, -5), (10, -2), (-13, 0), (-19, 4)],
            0x6d67c7,
        );
        plate(
            c,
            joint,
            [(-7, -7), (8, -8), (15, -6), (9, -4), (-12, -3)],
            edge_light,
        );
        plate(c, joint, [(-16, 3), (10, -1), (12, 5), (-12, 7)], shell);
        plate(c, joint, [(12, -2), (24, -5), (24, 4), (13, 7)], NAVY);
        edge(c, joint, [(10, -7), (11, 1), (21, -1), (21, -4)], CYAN);
        edge(c, joint, [(8, 5), (-8, 6), (-16, 3)], plasma);
        edge(c, joint, [(-16, -7), (-5, -8)], SNOW);
        edge(c, joint, [(24, -4), (24, 4), (20, 5)], IVORY);
    }
    let thumb = |u, v| at(u - 25, v + 7 - round(13. * (1. - advance)));
    plate(
        c,
        thumb,
        [
            (-14, -4),
            (1, -12),
            (12, -8),
            (35, 15),
            (28, 25),
            (11, 24),
            (-12, 11),
        ],
        BLACK,
    );
    plate(
        c,
        thumb,
        [(-11, -2), (1, -10), (12, -5), (16, 4), (5, 11), (-9, 7)],
        plasma,
    );
    plate(
        c,
        thumb,
        [(6, 13), (19, 4), (32, 15), (26, 22), (14, 21)],
        shell,
    );
    edge(
        c,
        thumb,
        [(-11, -2), (0, -10), (8, -8), (15, 3), (4, 10)],
        edge_light,
    );
    edge(c, thumb, [(4, 14), (18, 5), (29, 13)], CYAN);
    edge(c, thumb, [(19, 8), (27, 13), (24, 16)], SNOW);
    for i in 0..3 {
        let b = 4 * i;
        edge(c, thumb, [(-7 + b, 2), (-3 + b, -3)], BLACK);
        edge(c, thumb, [(-6 + b, 3), (-2 + b, -2)], CYAN);
    }
    edge(c, at, [(-40, -16), (-22, -25), (-11, -22)], CYAN);
    plate(
        c,
        at,
        [
            (-52, -4),
            (-30, -9),
            (-39, -1),
            (-25, -3),
            (-42, 11),
            (-37, 3),
            (-49, 4),
        ],
        GOLD,
    );
    edge(c, at, [(-52, -4), (-30, -9), (-39, -1)], SNOW);
    for d in [-1, 1] {
        let u = 19. + 6. * (t * 38.).sin();
        let q = at(24, d * 17);
        let tip = at(36 + round(u), d * 6);
        let pts = [q, at(37, d * 25), at(34, d * 12), at(49, d * 16), tip];
        path(c, &pts, 4, plasma);
        path(c, &pts, 2, CYAN);
        path(c, &pts, 1, SNOW);
        flare(c, q, 6, CYAN);
    }
}

fn glacier(c: &mut Image, t: f32) {
    let rise = out(ramp(t, 0.05, 0.49));
    // A broken ridge in three planes. Each peak grows on an independent fault.
    for layer in 0..3 {
        for i in 0..9 {
            let seed = 17 * i + 23 * layer + i * i * 9;
            let h = round(
                (24 + seed * 7 % 37 - layer * 6) as f32
                    * out(ramp(
                        t,
                        0.03 + 0.02 * ((i + layer) % 5) as f32,
                        0.35 + layer as f32 * 0.06,
                    )),
            );
            let x = 121 + i * 28 + (seed * 3 % 19);
            let y = 64 + layer * 4;
            let lean = seed % 31 - 16;
            let at = |a, b| (x + a, y + b);
            let col = [0x373593, 0x14579c, 0x102763][layer as usize];
            let ridge = (lean, -h);
            plate(
                c,
                at,
                [
                    (-41, 0),
                    (-12, -h * 3 / 5),
                    ridge,
                    (11, -h * 2 / 3),
                    (49, 0),
                ],
                col,
            );
            plate(
                c,
                at,
                [
                    (-43, 0),
                    (-19, -h * 2 / 5),
                    ridge,
                    (lean - 2, -h / 2),
                    (-4, -h / 3),
                ],
                0x2473cd,
            );
            for k in 0..5 {
                let a = lean - 6 - k * 3;
                let top = (a, -h + 7 + k * 4);
                plate(
                    c,
                    at,
                    [ridge, top, (a - 24, -h / 5), (a + 1, -h / 2)],
                    if k % 2 == 0 { 0x499de5 } else { 0x2062a9 },
                );
                edge(c, at, [top, (a - 12, -h / 3)], 0x8bdfff);
            }
            plate(
                c,
                at,
                [
                    (-23, -h / 3),
                    ridge,
                    (lean + 17, -h / 2),
                    (lean + 4, -h * 4 / 5),
                    (lean, -h / 2),
                    (lean - 5, -h * 2 / 3),
                ],
                0x8cdeff,
            );
            plate(
                c,
                at,
                [
                    (-26, -h / 4),
                    ridge,
                    (lean + 6, -h * 4 / 5),
                    (lean, -h * 9 / 10),
                    (lean - 6, -h * 3 / 5),
                    (lean - 7, -h * 7 / 10),
                ],
                0xcdfcff,
            );
            edge(c, at, [(-17, -h / 2), ridge, (lean + 13, -h * 3 / 5)], SNOW);
            for j in 0..4 {
                let a = lean + 4 + j * 4;
                plate(
                    c,
                    at,
                    [
                        (a, -h * 3 / 5 + j * 4),
                        (a + 15, -h / 3 + j * 4),
                        (a + 9, -h / 3 + j * 3),
                    ],
                    0x1965b4,
                );
            }
        }
    }
    for i in 0..37 {
        let f = (t * 1.5 + i as f32 * 0.289).fract();
        let x = 125 + i * 79 % 229 + round(f * 22.);
        let y = 66 - round(68. * f);
        shard(
            c,
            (x, y),
            (x + 5, y - 3 - i % 7),
            1 + i % 2,
            if i % 2 == 0 { CYAN } else { PALE },
        );
    }
    let y = round(33. + 47. * (1. - rise) + (t * 9.).sin() * 3.);
    let at = |a: i32, b: i32| (239 + a + b / 7, y + b);
    for d in [-1, 1] {
        let side = |u, v| at(u * d, v);
        plate(
            c,
            side,
            [(0, -30), (15, -19), (40, -24), (33, 7), (21, 24), (0, 39)],
            BLACK,
        );
        plate(
            c,
            side,
            [(0, -28), (15, -17), (38, -22), (31, 7), (19, 23), (0, 36)],
            0x4b99d9,
        );
        plate(
            c,
            side,
            [
                (0, -27),
                (14, -13),
                (34, -20),
                (30, -12),
                (11, -7),
                (0, -15),
            ],
            SNOW,
        );
        plate(
            c,
            side,
            [(0, -22), (13, -11), (32, -17), (26, 5), (16, 19), (0, 32)],
            NAVY,
        );
        plate(
            c,
            side,
            [(0, -17), (14, -6), (27, -10), (15, 12), (0, 25)],
            0x0f61af,
        );
        plate(
            c,
            side,
            [(0, 0), (24, -8), (14, 11), (0, 24)],
            if d == 1 { 0x168ace } else { 0x174a8e },
        );
        for i in 0..3 {
            let a = i * 4;
            edge(
                c,
                side,
                [(29 - a, 4 - a), (22 - a, 13 - a), (22 - a, 10 - a)],
                PALE,
            );
        }
        edge(c, side, [(1, 32), (17, 18), (27, 3), (31, -10)], CYAN);
        for i in 0..3 {
            let a = i * 7;
            plate(
                c,
                side,
                [
                    (18 + a, -11 + a / 2),
                    (54 + a, -25 + a),
                    (38 + a, -9 + a),
                    (21 + a, -7 + a),
                ],
                0x2779c7,
            );
            plate(
                c,
                side,
                [(18 + a, -11 + a / 2), (54 + a, -25 + a), (36 + a, -13 + a)],
                PALE,
            );
        }
        edge(c, side, [(0, -27), (15, -17), (38, -22)], GOLD);
        edge(c, side, [(2, -5), (12, 1), (8, 9), (18, 4)], MINT);
        plate(
            c,
            side,
            [(0, -15), (6, 0), (0, 20)],
            if d == 1 { CYAN } else { SNOW },
        );
        flare(c, side(38, -22), 5, CYAN);
    }
    flare(c, at(0, 0), round(8. + 3. * (t * 14.).sin()), PALE);
}

fn feather(c: &mut Image, a: Pt, b: Pt, w: i32, bright: Color, shade: Color) {
    let m = lerp(a, b, 0.42);
    let h = (m.0 + w / 3, m.1 - w);
    let l = (m.0 - w / 3, m.1 + w);
    facet(c, &[a, h, b, l], BLACK);
    facet(c, &[a, (h.0, h.1 + 1), b, m], bright);
    facet(c, &[a, m, b, (l.0, l.1 - 1)], shade);
    line(c, h, b, 1, mix(bright, MINT, 94));
}

fn falcon(c: &mut Image, t: f32) {
    let k = ease(ramp(t, 0.02, 0.72));
    let x = 158 + round(144. * k);
    let y = 34 + round(12. * k - 4. * arc(k));
    let at = |a: i32, b: i32| (x + a, y + b);
    let flap = (t * 12. - 0.85).sin();
    for i in 0..31 {
        let q = (i as f32 * 0.316 + t * 2.).fract();
        let u = (i * 53 % 63) - 31;
        let a = at(-round(119. * q), u);
        let b = (a.0 - 20 - i * 5 % 33, a.1 - 7);
        jet(c, a, b, 1 + i % 3, JADE, MINT);
    }
    for i in -3..=3 {
        feather(
            c,
            at(-5, 0),
            at(-70 + i * 3, 4 * i - 4),
            4,
            0x27bbaf,
            0x094f65,
        );
    }
    // Far and near wings cross at the shoulder. The primaries flex from
    // their roots while the smaller coverts fan over the joints.
    for d in [-1, 1] {
        let bend = round((flap + 1.) * 9.);
        let wrist = at(-28, d * (21 - bend / 2));
        let span = if d > 0 { 94 } else { 113 };
        let wing = |u, v| at(u, d * (v - bend / 2));
        plate(
            c,
            wing,
            [
                (-span, 33),
                (-70, 23),
                (-29, 26),
                (6, 4),
                (-20, 0),
                (-56, 4),
                (-74, 10),
            ],
            0x075953,
        );
        plate(
            c,
            wing,
            [(-span + 9, 28), (-70, 24), (-28, 19), (-56, 12), (-81, 19)],
            0x0d796a,
        );
        for i in 0..9 {
            let root = lerp(wrist, at(-11, 3 * d), i as f32 / 13.);
            let u = -121 + i * 8 + if d > 0 { 24 } else { 0 };
            let v = round((38. - i as f32 * 4.9) - bend as f32 * (1. - i as f32 * 0.04));
            let tip = at(u, d * v);
            feather(
                c,
                root,
                tip,
                4,
                if d > 0 { 0x169179 } else { 0x25afad },
                0x062d4b,
            );
            let centre = lerp(root, tip, 0.67);
            let slit = (centre.0 + 3, centre.1 + 2 * d);
            ribbon(c, &[slit, (tip.0 + 3, tip.1 + 2 * d)], 2, 0x093c52);
            line(c, root, centre, 1, if i % 3 == 0 { GOLD } else { 0x149182 });
            if i % 2 == 0 {
                line(c, centre, tip, 1, 0x67eac1);
            }
            let seam = lerp(root, tip, 0.55);
            line(c, root, seam, 1, 0x52e7d0);
        }
        for row in 0..2 {
            for i in 0..6 {
                let b = lerp(wrist, at(6, 0), i as f32 / 8.);
                let a = (b.0 + row * 6 + 3, b.1 - d * row * 2);
                let tip = (a.0 - 34 + row * 6 + i, a.1 + d * (6 - row * 2));
                feather(
                    c,
                    a,
                    tip,
                    4,
                    if row == 1 { 0x31c29f } else { 0x0d9889 },
                    TIDE,
                );
            }
        }
        plate(
            c,
            at,
            [
                (-52, d * (24 - bend / 2)),
                (-29, d * (29 - bend / 2)),
                (12, d * 5),
                (-14, d * 8),
                (-31, d * 20),
            ],
            0x17928a,
        );
        edge(
            c,
            at,
            [
                (-55, d * (25 - bend / 2)),
                (-29, d * (29 - bend / 2)),
                (12, d * 5),
            ],
            GOLD,
        );
    }
    plate(
        c,
        at,
        [
            (-49, -9),
            (-12, -16),
            (17, -13),
            (37, -4),
            (44, 10),
            (33, 18),
            (-6, 12),
        ],
        TIDE,
    );
    for i in 0..6 {
        let a = i * 4;
        feather(c, at(19 - a, 1), at(-16 - a, 13 - i * 2), 5, JADE, 0x062c48);
    }
    // Hooked beak, gold brow, and a layered ivory mantle.
    plate(
        c,
        at,
        [
            (8, -11),
            (30, -14),
            (43, -3),
            (53, 2),
            (54, 14),
            (46, 9),
            (34, 10),
            (29, 15),
            (2, 5),
        ],
        BLACK,
    );
    plate(
        c,
        at,
        [(27, -3), (39, -4), (51, 2), (52, 11), (45, 5), (36, 6)],
        OCHRE,
    );
    plate(c, at, [(39, -3), (51, 2), (52, 8), (46, 3), (35, 4)], GOLD);
    edge(c, at, [(39, -3), (51, 2), (52, 8)], IVORY);
    plate(
        c,
        at,
        [
            (-20, -19),
            (10, -14),
            (20, -19),
            (31, -17),
            (42, -7),
            (38, 2),
            (34, 10),
            (15, 17),
            (16, 10),
            (-5, 11),
            (4, 4),
            (-9, 2),
            (2, -3),
        ],
        PALE,
    );
    plate(
        c,
        at,
        [(-22, -19), (18, -14), (40, -8), (25, -7), (0, -9)],
        SNOW,
    );
    plate(
        c,
        at,
        [
            (-4, -8),
            (20, -3),
            (38, -5),
            (34, 3),
            (23, 10),
            (27, 4),
            (13, 9),
            (17, 2),
        ],
        TIDE,
    );
    plate(c, at, [(12, -7), (38, -4), (32, 3), (23, 4)], BLACK);
    plate(c, at, [(20, -4), (35, -3), (30, 2), (25, 2)], GOLD);
    line(c, at(28, -3), at(28, 1), 3, BLACK);
    edge(c, at, [(6, -13), (26, -6), (43, -6)], AMBER);
    edge(c, at, [(13, -10), (26, -7), (43, -7)], IVORY);
    edge(c, at, [(31, -2), (31, -1)], IVORY);
    edge(c, at, [(41, 1), (47, 2), (51, 9), (47, 14)], BLACK);
    edge(
        c,
        at,
        [(40, -1), (46, 0), (50, 5), (50, 11), (47, 12)],
        AMBER,
    );
    plate(
        c,
        at,
        [(-27, -9), (-6, -12), (-18, -6), (1, -6), (-15, -2)],
        GOLD,
    );
    edge(c, at, [(-24, -10), (-14, -8), (-30, -4)], GOLD);
}

// The moving point of light is a moon, occulted on the far side of
// the globe. Orbit halves are layered separately for the same reason.
fn armillary(c: &mut Image, t: f32) {
    let center = (234, 35);
    let r = round(27. * out(ramp(t, 0.02, 0.37))) + 1;
    let sky = |a: f32, w: f32, h: f32, slope: f32| {
        let u = w * a.cos();
        (
            center.0 + round(u),
            center.1 + round(h * a.sin() + u * slope),
        )
    };
    for i in 0..110 {
        let z = (i * 131 % 107) as f32;
        let a = z * 0.371 + t * 0.58;
        let q = sky(a, 23. + z, 7. + z * 0.29, -0.07);
        c.rect(
            q.0,
            q.1,
            1 + i % 2,
            1,
            if i % 3 == 0 { IVORY } else { 0x9190ef },
        );
        if i % 13 == 0 {
            flare(c, q, 2 + i % 3, 0x9986e2);
        }
    }
    // Star chains are charted progressively from the horizon inward.
    for d in [-1, 1] {
        let route = |k: i32| {
            let s = k as f32;
            let y = round((t * 2. + s * 1.68).sin() * 11.);
            (234 + d * (121 - k * 14), 34 + y + d * (k * 3 - 15))
        };
        for k in 0..6 {
            let p = ramp(t, 0.03 + k as f32 * 0.052, 0.15 + k as f32 * 0.052);
            if p <= 0. {
                continue;
            }
            let a = route(k);
            let b = lerp(a, route(k + 1), p);
            line(c, a, b, 1, 0xdbacfa);
            flare(c, a, 2 + k % 3, if k % 2 == 0 { GOLD } else { PURPLE });
        }
    }
    for near in [false, true] {
        if near {
            // Atmosphere and cloud bands wrapping the planet's terminator.
            let (x, y) = center;
            c.oval(x, y, r + 3, r + 3, 0x4b34a0);
            for v in -r..=r {
                for u in -r..=r {
                    let q = r * r - u * u - v * v;
                    if q < 0 {
                        continue;
                    }
                    let depth = (q as f32).sqrt();
                    let light =
                        round((depth * 0.66 - u as f32 * 0.4 - v as f32) * 6.).clamp(0, 255);
                    let wind = (u as f32 * 0.13 + t * 5.).sin() * 2.;
                    let cloud = (v as f32 * 0.91 - u as f32 * 0.21 + wind - depth * 0.7).sin();
                    let day = if cloud > 0.61 {
                        0x7cc7ff
                    } else if cloud < -0.62 {
                        0x6237d5
                    } else {
                        0x4058ce
                    };
                    let ground = mix(0x16103e, day, light);
                    let edge = if u + v < 0 { PALE } else { 0x9375ff };
                    c.rect(x + u, y + v, 1, 1, mix(ground, edge, (188 - q * 3).max(0)));
                }
            }
            flare(c, (x - r / 2, y - r + 4), 9, GOLD);
        }
        for (id, (w, h, slope)) in [(115., 9., -0.16), (68., 23., 0.11), (38., 26., -0.45)]
            .into_iter()
            .enumerate()
        {
            let orbit = |a: f32| sky(a, w, h, slope + 0.06 * (t * 5.).cos());
            let origin = if near { 0. } else { PI };
            let track = |s: f32| orbit(origin + PI * s);
            stroke(c, track, 3, if id == 0 { 0x722243 } else { 0x43226b });
            stroke(c, track, 1, if id == 1 { 0xd8acff } else { GOLD });
            for j in 0..50 {
                let a = (j as f32 * TAU / 50. + t * (id + 1) as f32 * 0.91) % TAU;
                if (a < PI) != near {
                    continue;
                }
                let p = orbit(a);
                let f = if j % 5 == 0 { 1.12 } else { 1.04 };
                line(
                    c,
                    p,
                    lerp(center, p, f),
                    1,
                    if j % 5 == 0 { IVORY } else { AMBER },
                );
            }
            let phase = (t * (2. + id as f32 * 1.65) + id as f32 * 2.47) % TAU;
            if (phase < PI) == near {
                let q = orbit(phase);
                c.oval(q.0, q.1, 5, 5, 0x683368);
                c.oval(q.0 - 1, q.1 - 1, 4, 4, GOLD);
                c.oval(q.0 - 2, q.1 - 2, 3, 3, IVORY);
                flare(c, q, 5, AMBER);
            }
        }
    }
}

fn calligraphy(c: &mut Image, t: f32) {
    let width = round(86. * out(ramp(t, 0.01, 0.42))) + 2;
    let warp = |u: i32| 35 + round((u as f32 * 0.04 - t * 8.).sin() * 4.) - u / 15;
    // Brushed jet ink and dry marks scattered from the leading edge.
    for i in 0..43 {
        let a = (t * 1.6 + i as f32 * 0.346).fract();
        let d = if i % 2 == 0 { 1 } else { -1 };
        let u = d * round(47. + (66. + (i * 11 % 23) as f32) * a);
        let y = 35 + round((i as f32 * 2.1 + t).sin() * 29.) - u / 6;
        let q = (235 + u, y);
        ribbon(
            c,
            &[q, (q.0 + d * (10 + i % 31), q.1 - 4)],
            2 + i % 7,
            if i % 4 == 0 { 0x3178a5 } else { 0x070724 },
        );
        c.oval(
            q.0 + 4 * d,
            q.1 + 6,
            1 + i % 3,
            1 + i % 2,
            if i % 3 == 0 { 0x5179ab } else { BLACK },
        );
    }
    for u in -width..=width {
        let x = 230 + u;
        let y = warp(u);
        let h = 26 - u.abs() / 20;
        let fold = round((u as f32 * 0.057 + t * 5.).cos() * 27.) + 29 + (u * 71).rem_euclid(7);
        c.rect(x, y - h - 3, 1, h * 2 + 6, BLACK);
        c.rect(x, y - h - 2, 1, h * 2 + 4, OCHRE);
        c.rect(x, y - h, 1, h * 2, IVORY);
        c.rect(x, y - h + 1, 1, h * 2 - 2, mix(0xffecc1, 0x985f37, fold));
        for d in [-1, 1] {
            c.rect(x, y + d * (h - 3), 1, 1, 0xbf8850);
        }
        if u.abs() > 32 {
            let v = u as f32;
            let a = y + 10;
            let z = round((v * 0.13).sin() * 6. + (v * 0.42).sin() * 3.);
            c.rect(x, a + z - 9, 1, 14 - z, 0xb6a28b);
            c.rect(x, a + z / 2 - 1, 1, 8 - z / 2, 0x7a7875);
            c.rect(x, a + z / 3 + 4, 1, 4 - z / 3, 0x465168);
        }
    }
    for d in [-1, 1] {
        let x = 230 + d * width;
        let y = warp(d * width);
        let at = |u: i32, v: i32| (x + u + v / 8, y + v);
        for (w, col) in [(13, BLACK), (10, 0x6e3425), (6, 0xd08d46), (2, IVORY)] {
            line(c, at(0, -27), at(0, 27), w, col);
        }
        for h in [-1, 1] {
            for k in 0..6 {
                let v = h * (23 + k);
                line(
                    c,
                    at(-6, v),
                    at(6, v),
                    1,
                    [BLACK, GOLD, OCHRE, BLACK, IVORY, OCHRE][k as usize],
                );
            }
        }
    }
    // Use connected tapered strokes of 文, with a second pass for split hairs.
    let strokes = [
        [(224, 14), (232, 15), (236, 20), (232, 22)],
        [(202, 29), (213, 28), (251, 22), (264, 24)],
        [(245, 24), (238, 34), (224, 45), (199, 53)],
        [(212, 30), (228, 38), (250, 48), (273, 48)],
    ];
    let mut brush = strokes[0][0];
    for (i, points) in strokes.into_iter().enumerate() {
        let progress = 3. * ramp(t, 0.11 + i as f32 * 0.075, 0.19 + i as f32 * 0.075);
        for (j, pair) in points.windows(2).enumerate() {
            let f = (progress - j as f32).clamp(0., 1.);
            if f == 0. {
                continue;
            }
            brush = lerp(pair[0], pair[1], f);
            let w = [[5, 8, 5], [6, 5, 7], [8, 6, 4], [3, 6, 10]][i][j];
            if j == 2 {
                ribbon(c, &[pair[0], brush], w, BLACK);
            } else {
                line(c, pair[0], brush, w, BLACK);
            }
            line(
                c,
                (pair[0].0, pair[0].1 + w / 2),
                (brush.0, brush.1 + w / 3),
                1,
                0x182635,
            );
        }
    }
    if t > 0.36 && width > 58 {
        c.rect(176, 21, 10, 13, 0xb33524);
        path(
            c,
            &[
                (178, 22),
                (178, 31),
                (180, 29),
                (180, 26),
                (183, 26),
                (183, 32),
            ],
            1,
            IVORY,
        );
        c.rect(180, 23, 4, 1, IVORY);
    }
    let lift = round(26. * out(ramp(t, 0.41, 0.59)));
    let at = |u: i32, v: i32| {
        (
            brush.0 + u + v / 2 + lift,
            brush.1 + v - u * 4 / 5 - lift / 2,
        )
    };
    for (w, col) in [(9, BLACK), (6, OCHRE), (2, AMBER)] {
        line(c, at(17, 0), at(79, 0), w, col);
    }
    plate(
        c,
        at,
        [(0, 0), (7, -7), (19, -5), (20, 4), (12, 6), (5, 3)],
        BLACK,
    );
    plate(
        c,
        at,
        [(3, 0), (12, -5), (20, -4), (20, 2), (14, 3)],
        0x55778c,
    );
    edge(c, at, [(4, -1), (13, -5), (19, -4)], PALE);
    for j in 0..6 {
        line(
            c,
            at(18 + j, -4),
            at(18 + j, 4),
            1,
            [BLACK, GOLD, IVORY, OCHRE, GOLD, BLACK][j as usize],
        );
    }
}

fn starship(c: &mut Image, t: f32) {
    let launch = ease(ramp(t, 0.02, 0.82));
    let x = 146 + round(186. * launch);
    let y = 67 - round(54. * launch);
    let at = |u: i32, v: i32| (x + u + v / 5, y + v - u / 5);
    let steel = 0x51577c;
    let silver = 0xa6bed4;
    let alloy = 0xe4e3e6;
    let armour = 0x313652;
    for i in 0..31 {
        let age = (t * 2.4 + i as f32 * 0.618).fract();
        let u = 78 - round(age * 201.);
        let v = i * 31 % 66 - 33;
        line(
            c,
            at(u, v),
            at(u - i % 16 - 9, v + 1),
            1,
            if i % 4 == 0 { AMBER } else { 0x9294d4 },
        );
    }
    // Aft fins and the far engine bank.
    plate(
        c,
        at,
        [
            (-55, 3),
            (-81, -22),
            (-63, -24),
            (-23, -11),
            (-29, -26),
            (-16, -26),
            (2, -12),
            (32, -5),
        ],
        BLACK,
    );
    plate(c, at, [(-72, -19), (-65, -21), (-20, -7), (-39, -5)], steel);
    plate(c, at, [(-26, -24), (-17, -23), (-3, -12), (-18, -13)], RUBY);
    edge(c, at, [(-76, -22), (-63, -23), (-24, -11)], SNOW);
    for j in -1i32..=1 {
        let a = -65 + 7 * j.abs();
        let h = j * 11;
        let nozzle = |u, v| at(u + a, v + h);
        let len = round(76. + 20. * (t * 32. + j as f32).sin()) - j.abs() * 18;
        jet(c, nozzle(-2, 0), nozzle(-len, 4 * j), 13, 0x3143fb, CYAN);
        jet(c, nozzle(-8, -2), nozzle(-len - 14, 4 * j), 3, AZURE, SNOW);
        plate(
            c,
            nozzle,
            [(0, -6), (18, -8), (24, -4), (24, 5), (15, 8), (0, 6)],
            BLACK,
        );
        for k in 0..4 {
            let u = k * 4;
            edge(
                c,
                nozzle,
                [(u + 1, -5), (u, 1), (u + 3, 5)],
                if k == 0 { PALE } else { silver },
            );
        }
        flare(c, nozzle(-4, 0), 4, CYAN);
    }
    // Armoured keel, stepped prow and bridge in perspective.
    plate(
        c,
        at,
        [
            (-51, -18),
            (-14, -19),
            (21, -13),
            (51, -8),
            (84, -9),
            (104, -3),
            (89, 4),
            (63, 7),
            (36, 15),
            (-22, 20),
            (-49, 10),
        ],
        BLACK,
    );
    plate(
        c,
        at,
        [
            (-50, -15),
            (-15, -18),
            (18, -12),
            (38, -8),
            (-11, -4),
            (-46, -6),
        ],
        steel,
    );
    plate(
        c,
        at,
        [(-46, -11), (-7, -14), (25, -11), (14, -8), (-26, -6)],
        silver,
    );
    plate(
        c,
        at,
        [(-32, -18), (-26, -25), (-4, -25), (11, -15), (23, -13)],
        BLACK,
    );
    plate(c, at, [(-31, -19), (-26, -23), (-5, -23), (4, -18)], silver);
    edge(c, at, [(-27, -18), (-19, -20), (-1, -19)], CYAN);
    edge(c, at, [(-20, -24), (-21, -33)], alloy);
    edge(c, at, [(-16, -24), (-16, -29)], RED);
    for i in 0..7 {
        let u = -26 + i * 6;
        line(
            c,
            at(u, -13),
            at(u + 2, -13),
            1,
            if i % 2 == 0 { BLACK } else { IVORY },
        );
    }
    plate(
        c,
        at,
        [
            (-34, -2),
            (34, -9),
            (84, -8),
            (100, -4),
            (67, 1),
            (48, 0),
            (-4, 8),
        ],
        alloy,
    );
    plate(
        c,
        at,
        [(-20, -3), (28, -7), (41, -5), (31, -2), (-3, 4)],
        RUBY,
    );
    plate(c, at, [(26, -7), (61, -6), (70, -3), (39, -1)], steel);
    plate(
        c,
        at,
        [(45, -6), (66, -9), (75, -5), (69, -3), (48, -3)],
        BLACK,
    );
    edge(c, at, [(49, -5), (66, -8), (73, -5)], CYAN);
    plate(
        c,
        at,
        [(27, 6), (61, 2), (91, -2), (64, 7), (24, 12), (-14, 15)],
        armour,
    );
    edge(c, at, [(2, 7), (63, 0), (96, -2)], SNOW);
    edge(c, at, [(2, 13), (29, 9), (44, 9), (67, 5)], steel);
    for i in 0..11 {
        let u = 5 + i * 6;
        line(
            c,
            at(u, 10 - u / 10),
            at(u + 3, 10 - u / 10),
            1,
            if i % 3 == 0 { AMBER } else { CYAN },
        );
    }
    // Starboard launch bay, angular intake and sliding lower stabiliser.
    plate(
        c,
        at,
        [
            (-53, -7),
            (-24, -5),
            (9, 5),
            (24, 10),
            (2, 19),
            (-10, 17),
            (-36, 30),
            (-38, 18),
            (-51, 11),
        ],
        BLACK,
    );
    plate(
        c,
        at,
        [(-51, -5), (-23, -3), (17, 10), (-32, 7), (-42, 2)],
        silver,
    );
    plate(c, at, [(-37, 9), (-5, 10), (-35, 27), (-31, 17)], steel);
    plate(c, at, [(-47, -3), (-31, -2), (-12, 4), (-33, 4)], RED);
    edge(c, at, [(-47, -5), (-21, -2), (15, 9)], SNOW);
    edge(c, at, [(-35, 27), (-24, 20), (6, 11)], EMBER);
    for j in 0..4 {
        edge(c, at, [(-45 + 5 * j, 6), (-41 + 5 * j, 13)], CYAN);
    }
    flare(c, at(94, -4), 5, AMBER);
}

fn squadron(c: &mut Image, t: f32) {
    let f = ramp(t, 0.04, 0.81);
    for side in [-1i32, 1, 0] {
        let wing = side != 0;
        let x = 138 + round(277. * f) - if wing { 91 + 8 * side } else { 0 };
        let y = 43 + side * 22 - round(8. * arc(f)) + round(4. * (t * 8. + side as f32).sin());
        let bank = (t * 8. + side as f32 * 0.63).cos();
        let scale = if wing { 0.53 } else { 0.97 };
        let at = |u: i32, v: i32| {
            (
                x + round(scale * (u as f32 + v as f32 * 0.24)),
                y + round(scale * (v as f32 * (0.81 + 0.15 * bank) - u as f32 * 0.09)),
            )
        };
        let primary = if wing { 0x9db9dd } else { 0xe9f4ff };
        let accent = if side == 0 { FIRE } else { CYAN };
        for d in [-1, 1] {
            let root = at(-29, d * 6);
            let vapour = |s: f32| {
                (
                    root.0 - round(135. * s),
                    root.1
                        + round((s * 3.7 + bank).sin() * s * 10. + s * (d * 8 + side * 12) as f32),
                )
            };
            let trail: [Pt; 20] = std::array::from_fn(|j| vapour(j as f32 / 19.));
            ribbon(c, &trail, if wing { 2 } else { 4 }, 0x79aee8);
            ribbon(c, &trail, if wing { 1 } else { 2 }, SNOW);
            let tip = -26 + round(4. * (t * 24.).cos());
            jet(
                c,
                root,
                (root.0 + tip, root.1 + 2),
                if wing { 4 } else { 6 },
                AZURE,
                CYAN,
            );
            let fin = |a, b| at(a, b * d);
            plate(
                c,
                fin,
                [
                    (-35, 1),
                    (-48, 19),
                    (-34, 17),
                    (-31, 13),
                    (-35, 36),
                    (-23, 36),
                    (24, 4),
                ],
                BLACK,
            );
            plate(c, fin, [(-34, 4), (-45, 17), (-28, 13), (-8, 6)], 0x566ba0);
            plate(c, fin, [(-18, 7), (-33, 34), (-24, 34), (21, 5)], primary);
            plate(c, fin, [(-24, 11), (-31, 33), (-17, 21), (7, 10)], 0x56658f);
            plate(c, fin, [(-29, 30), (-31, 34), (-24, 34), (-18, 30)], accent);
            edge(c, fin, [(-32, 34), (-22, 28), (22, 5)], SNOW);
            edge(c, fin, [(-18, 25), (-8, 12), (0, 10)], NAVY);
            edge(c, fin, [(-10, 20), (15, 5)], 0x839fcc);
            edge(c, fin, [(-43, 18), (-30, 14)], accent);
            edge(c, fin, [(-17, 31), (-7, 31)], LIGHT);
            plate(c, fin, [(-31, 3), (-22, 13), (-8, 10), (14, 4)], 0x323b64);
            edge(c, fin, [(-32, 5), (-19, 9), (3, 6)], CYAN);
        }
        plate(
            c,
            at,
            [
                (-33, -7),
                (-13, -9),
                (17, -6),
                (64, 0),
                (18, 7),
                (-14, 10),
                (-34, 6),
                (-23, 0),
            ],
            BLACK,
        );
        plate(
            c,
            at,
            [(-30, -6), (17, -5), (61, 0), (20, 2), (-17, 1)],
            primary,
        );
        plate(c, at, [(-20, 1), (60, 0), (17, 5), (-30, 6)], 0x566690);
        plate(c, at, [(4, -2), (14, -5), (26, -4), (38, 0), (16, 3)], NAVY);
        edge(c, at, [(9, -2), (16, -4), (24, -3), (34, 0)], CYAN);
        edge(c, at, [(16, -3), (23, -2)], SNOW);
        edge(c, at, [(-27, -3), (-7, -3), (3, 0), (-21, 2)], accent);
        line(c, at(-7, -4), at(-7, 3), 1, BLACK);
        flare(c, at(-31, 5), if wing { 3 } else { 5 }, CYAN);
        flare(c, at(44, -2), if wing { 2 } else { 4 }, IVORY);
    }
}
