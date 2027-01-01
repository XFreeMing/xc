//! The living world, care and the arts of remembering. Local paths use the
//! captain's facing, so the same anatomy and timing work for either side.
use super::*;

const INDIGO: Color = 0x14153a;
const LAGOON: Color = 0x087b98;
const CORAL: Color = 0xff4864;
const SEA: Color = 0x66ffe8;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    if !(0.02..0.87).contains(&t) {
        return;
    }
    match role {
        16 => tide(c, t),
        17 => geode(c, t),
        18 => harvest(c, t),
        19 => summertree(c, t),
        20 => caldera(c, t),
        21 => heartbeat(c, t),
        22 => metamorphosis(c, t),
        23 => ascension(c, t),
        24 => guardian(c, t),
        25 => elixir(c, t),
        26 => cauldron(c, t),
        27 => porcelain(c, t),
        28 => voices(c, t),
        29 => lens(c, t),
        30 => codex(c, t),
        _ => unreachable!(),
    }
}

fn cast(t: f32, start: f32, peak: f32) -> f32 {
    out(ramp(t, start, peak))
}

fn pose((x, y): Pt, sx: f32, sy: f32, theta: f32) -> impl Fn(Pt) -> Pt + Copy {
    let (sn, cs) = theta.sin_cos();
    move |(u, v)| {
        let (a, b) = (u as f32 * sx, v as f32 * sy);
        (x + round(a * cs - b * sn), y + round(a * sn + b * cs))
    }
}
fn plane<const N: usize>(c: &mut Image, p: impl Fn(Pt) -> Pt, patch: [Pt; N], col: Color) {
    facet(c, &patch.map(p), col);
}
fn ink<const N: usize>(c: &mut Image, p: impl Fn(Pt) -> Pt, route: [Pt; N], w: i32, col: Color) {
    path(c, &route.map(p), w, col);
}
fn glint(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    if r < 1 {
        return;
    }
    c.rect(x - 2 * r, y, 4 * r + 1, 1, col);
    c.rect(x, y - r, 1, r * 2 + 1, col);
    star(c, (x, y), r - 1, SNOW);
}
fn bead(c: &mut Image, (x, y): Pt, r: i32, dark: Color, col: Color) {
    if r < 1 {
        return;
    }
    c.oval(x, y, r, r, dark);
    c.oval(x, y, r - 1, r - 1, col);
    c.oval(x - r / 3, y - r / 3, r / 3, r / 3, SNOW);
}

// The tail lags the body as it arcs above a rolling wall of foam.
fn tide(c: &mut Image, t: f32) {
    let s = cast(t, 0.035, 0.31);
    let f = ramp(t, 0.08, 0.78);
    let x = 181 + round(146. * f);
    let y = 79 - round(50. * arc(f));
    let p = pose((x, y), s, s, 1.32 * (f - 0.56));
    for d in [-1, 1] {
        for i in 0..24 {
            let u = (t * 1.8 + i as f32 * 0.327).fract();
            let q = (
                236 + d * (48 + round((35. + (i * 11 % 54) as f32) * u)),
                67 - round((20. + (i * 31 % 41) as f32) * arc(u) * s),
            );
            let near = lerp(q, (236, 70), 0.08);
            line(c, q, near, 1 + i % 2, if i % 3 == 0 { LIGHT } else { CYAN });
        }
    }
    if f > 0. && f < 1. {
        let tail = round(9. * (t * 13.).sin()) - 10;
        let wing = round(6. * (t * 14.).cos());
        plane(
            c,
            p,
            [
                (-57, 9),
                (-73, 9 + tail),
                (-84, -1 + tail),
                (-102, -3 + tail),
                (-91, 5 + tail),
                (-82, 19 + tail),
                (-99, 26 + tail),
                (-105, 37 + tail),
                (-83, 33 + tail),
                (-68, 22 + tail),
                (-49, 18),
            ],
            0x17275b,
        );
        plane(
            c,
            p,
            [
                (-90, 2 + tail),
                (-76, 14 + tail),
                (-55, 11),
                (-70, 8 + tail),
                (-84, -2 + tail),
                (-102, -3 + tail),
            ],
            CYAN,
        );
        plane(
            c,
            p,
            [
                (-78, 20 + tail),
                (-57, 14),
                (-76, 27 + tail),
                (-104, 36 + tail),
                (-95, 28 + tail),
            ],
            0x287bbb,
        );
        plane(
            c,
            p,
            [(-43, 0), (-49, -13), (-41, -12), (-25, -4)],
            0x157492,
        );
        plane(
            c,
            p,
            [
                (-65, 11),
                (-51, 1),
                (-28, -11),
                (-4, -17),
                (21, -19),
                (46, -17),
                (68, -10),
                (77, -3),
                (75, 2),
                (66, 7),
                (52, 15),
                (28, 21),
                (8, 21),
                (-30, 14),
                (-65, 20),
            ],
            INDIGO,
        );
        plane(
            c,
            p,
            [
                (-64, 11),
                (-40, -4),
                (-21, -12),
                (8, -18),
                (37, -17),
                (62, -12),
                (73, -5),
                (74, -2),
                (59, 2),
                (42, 1),
                (17, 8),
                (-20, 6),
                (-36, 9),
                (-61, 15),
            ],
            0x1a4789,
        );
        plane(
            c,
            p,
            [
                (-55, 5),
                (-26, -10),
                (1, -16),
                (24, -19),
                (47, -16),
                (63, -11),
                (47, -11),
                (26, -13),
                (7, -9),
                (-5, -12),
                (-30, -5),
            ],
            0x1ba7bb,
        );
        ink(
            c,
            p,
            [
                (-50, 2),
                (-25, -10),
                (3, -17),
                (22, -19),
                (47, -16),
                (64, -11),
            ],
            1,
            SEA,
        );
        ink(
            c,
            p,
            [(-54, 8), (-16, -5), (-6, -4), (4, -9), (25, -10)],
            1,
            CYAN,
        );
        plane(
            c,
            p,
            [
                (-49, 16),
                (-24, 10),
                (4, 13),
                (24, 11),
                (40, 5),
                (61, 4),
                (76, 0),
                (59, 11),
                (37, 19),
                (17, 21),
                (-5, 19),
                (-23, 15),
            ],
            0x709ac3,
        );
        plane(
            c,
            p,
            [
                (-7, 15),
                (22, 13),
                (39, 7),
                (64, 4),
                (53, 12),
                (25, 19),
                (6, 18),
            ],
            PALE,
        );
        for i in 0..6 {
            let u = 4 + i * 8;
            ink(
                c,
                p,
                [(u, 14 - i), (u + 8, 14 - i), (u + 22, 9 - i)],
                1,
                0x2e6197,
            );
        }
        for i in 0..24 {
            let a = i * 47 % 72 - 29;
            let b = i * 7 % 12 - 8;
            let dot = p((a, b));
            if i % 7 == 0 {
                glint(c, dot, 2, SEA)
            } else {
                c.rect(dot.0, dot.1, 1, 1, CYAN)
            }
        }
        ink(c, p, [(27, 1), (33, 3), (39, 0)], 2, INDIGO);
        bead(c, p((33, 2)), 3, INDIGO, GOLD);
        plane(
            c,
            p,
            [
                (11, 7),
                (4, 17),
                (-13, 29 + wing),
                (-39, 34 + wing),
                (-29, 26 + wing),
                (-17, 13),
                (-7, 9),
            ],
            0x101d4e,
        );
        plane(
            c,
            p,
            [
                (8, 9),
                (-3, 17),
                (-14, 26 + wing),
                (-38, 34 + wing),
                (-22, 21 + wing),
                (-13, 12),
            ],
            0x1e72bb,
        );
        ink(
            c,
            p,
            [(-37, 34 + wing), (-21, 25 + wing), (-8, 13), (1, 11)],
            1,
            CYAN,
        );
        glint(c, p((44, -16)), 4, GOLD);
    }
    for j in 0..3 {
        let depth = [0x153e81, 0x087aa8, 0x179dd1][j];
        let span = round((111. - 8. * j as f32) * s);
        for u in -span..span {
            let a = u as f32 * 0.09 + 3. * j as f32 - t * 17.;
            let h = round((11. + 4. * a.sin() + 2. * (2.1 * a).cos() - 3. * j as f32) * s);
            c.rect(236 + u, 67 - h, 1, h + 3, depth);
            c.rect(236 + u, 66 - h, 1, 2, if j == 2 { SEA } else { CYAN });
        }
    }
    for d in [-1, 1] {
        let w = pose(
            (236 + 101 * d, 63),
            s * d as f32 * 0.85,
            s * (if d == 1 { 0.95 } else { 0.48 } + 0.18 * (t * 22. + d as f32).cos()),
            0.,
        );
        plane(
            c,
            w,
            [
                (-14, 3),
                (-4, -12),
                (1, -22),
                (-3, -31),
                (-10, -33),
                (-4, -37),
                (10, -33),
                (16, -23),
                (22, -2),
                (35, 5),
            ],
            0x13549c,
        );
        plane(
            c,
            w,
            [
                (-3, -1),
                (5, -18),
                (2, -24),
                (-6, -28),
                (-14, -26),
                (-10, -33),
                (0, -36),
                (10, -31),
                (13, -22),
                (8, -9),
            ],
            CYAN,
        );
        ink(
            c,
            w,
            [
                (-15, -25),
                (-11, -31),
                (0, -34),
                (8, -30),
                (17, -13),
                (21, -10),
            ],
            2,
            SNOW,
        );
        for i in 0..11 {
            let u = (t * 2.5 + i as f32 * 0.43).fract();
            let q = w((
                3 - round(u * (18. + (i * 7 % 32) as f32)),
                -29 - round(9. * arc(u) - 29. * u * u),
            ));
            bead(c, q, i % 3 + 1, CYAN, SNOW);
        }
    }
}

fn geode(c: &mut Image, t: f32) {
    for (i, (x, y, dx, h, r)) in [
        (182, 62, -49, 27, 9),
        (273, 64, 42, 43, 11),
        (205, 60, -34, 47, 12),
        (225, 61, -8, 39, 10),
        (261, 61, 11, 52, 9),
        (308, 66, 34, 22, 7),
        (240, 67, 1, 65, 16),
        (188, 66, 8, 38, 9),
        (282, 66, 45, 20, 9),
        (218, 68, -15, 27, 9),
        (252, 66, 25, 33, 8),
        (162, 68, -20, 14, 8),
        (235, 68, -4, 19, 7),
        (276, 68, 13, 20, 6),
        (213, 68, -35, 13, 6),
    ]
    .into_iter()
    .enumerate()
    {
        let a = 0.045 + i as f32 * 0.019;
        let k = cast(t, a, a + 0.16);
        if k <= 0. {
            continue;
        }
        let p = pose((x, y), k, k, (dx as f32).atan2(h as f32));
        let n = round((h as f32).hypot(dx as f32));
        let r2 = r / 2;
        let cap = -n + r + 3;
        let tip = (0, -n);
        let seam = (r2, cap + 3);
        let (cold, hot, light) = [
            (0x43277b, 0xc954ff, 0xffb9f0),
            (0x222471, 0x486cff, CYAN),
            (0x242378, 0x6d40dd, 0xfe91ff),
            (0x253582, 0x1584d6, SEA),
        ][i % 4];
        plane(c, p, [(-r, 1), (-r, cap), tip, (r, cap - 4), (r, 0)], cold);
        plane(c, p, [(-r, 0), (-r, cap), seam, (r2, 0)], hot);
        plane(c, p, [(-r, cap), tip, seam], light);
        plane(c, p, [tip, (r, cap - 4), seam], mix(hot, light, 89));
        plane(
            c,
            p,
            [(-r, cap), (-r2, cap + 2), (-r2 - 1, -n / 2), (-r, -3)],
            mix(light, hot, 80),
        );
        plane(c, p, [seam, (r, cap - 4), (r, -n / 3)], mix(cold, hot, 88));
        plane(
            c,
            p,
            [(-r, -n / 3), (r2, -n / 2 - 3), (r2, -n / 3), (-r, -n / 6)],
            mix(hot, light, 82),
        );
        plane(
            c,
            p,
            [(-r, -n / 4), (r2, -n / 3), (r2, 0), (-r, 0)],
            mix(hot, cold, 139),
        );
        ink(c, p, [(-r, -4), (-r, cap), tip, seam, (r2, -2)], 1, LIGHT);
        ink(c, p, [tip, (r, cap - 4), (r, -2)], 1, light);
        glint(
            c,
            p(seam),
            round(k * (3. + 2. * (t * 30. + i as f32).cos())),
            light,
        );
    }
    for i in 0..64 {
        let f = (t * 1.9 + i as f32 * 0.1337).fract();
        let k = cast(t, 0.08, 0.4);
        let u = round(((i * 97 % 185 - 92) as f32) * (0.7 + 0.45 * f));
        let q = (236 + u, 67 - round(k * arc(f) * (7 + i * 23 % 50) as f32));
        let r = 1 + i % 4;
        let color = if i % 3 == 0 { 0x6048b2 } else { 0x263262 };
        if i % 5 == 0 {
            glint(c, q, 2, PALE);
            continue;
        }
        facet(
            c,
            &[
                polar(q, 7. * f, r as f32),
                polar(q, 7. * f + 2., 1.6 * r as f32),
                polar(q, 7. * f - 2., r as f32),
            ],
            color,
        );
        line(
            c,
            q,
            polar(q, 7. * f, r as f32),
            1,
            if i % 2 == 0 { PURPLE } else { CYAN },
        );
    }
}

fn harvest(c: &mut Image, t: f32) {
    let sun = (269, 66 - round(43. * cast(t, 0.05, 0.5)));
    let r = round(20. * cast(t, 0.15, 0.5));
    ring(c, sun, r + 4, r + 4, 1, GOLD);
    for j in -r..=r {
        let w = round(((r * r - j * j) as f32).sqrt());
        c.rect(
            sun.0 - w,
            sun.1 + j,
            w * 2 + 1,
            1,
            mix(0xfff4ac, 0xff6d26, 6 * (j + r)),
        );
    }
    // Backlit grains ripen in a travelling wave, followed by the heavier near ears.
    for j in 0..3 {
        for i in 0..(33 - 12 * j) {
            let x = 125 + i * 220 / (32 - 12 * j) + j * 3;
            let a = i as f32 * 1.7 + j as f32 * 3.;
            let f = cast(t, 0.025 + 0.0007 * (x - 125) as f32 + j as f32 * 0.04, 0.42);
            let wind = (t * 10. - x as f32 * 0.028).sin();
            let h = round(f * (26. + 12. * j as f32 + 9. * a.cos()));
            let scale = 0.45 + 0.27 * j as f32;
            let root = (x, 70);
            let tip = (x + round((8. + 10. * wind + 7. * a.sin()) * f), 70 - h);
            let middle = (x + round(wind * 6.), 70 - h / 2);
            let gold = [0xbb5634, 0xf89c28, 0xffde58][j as usize];
            let shadow = [0x51283c, 0x752537, 0xad4915][j as usize];
            let light = [0xe57c2b, GOLD, LIGHT][j as usize];
            path(c, &[root, middle, tip], 2, shadow);
            path(c, &[root, middle, tip], 1, gold);
            for d in [-1, 1] {
                let end = (x + 18 * d, 70 - h / 2);
                facet(
                    c,
                    &[
                        (x, 69),
                        (x + 7 * d, 70 - h / 3),
                        end,
                        (x + 10 * d, 70 - h / 5),
                    ],
                    shadow,
                );
                line(c, (x + 7 * d, 70 - h / 3), end, 1, gold);
            }
            for k in 0..11 {
                let side = if k % 2 == 0 { 1 } else { -1 };
                let p = pose(
                    lerp(tip, middle, k as f32 * 0.096),
                    scale * side as f32,
                    scale * f,
                    wind * 0.43 + 0.25,
                );
                plane(c, p, [(0, 2), (0, -3), (6, -8), (6, -2), (2, 2)], shadow);
                plane(c, p, [(0, -1), (2, -5), (6, -8), (4, -3)], gold);
                ink(c, p, [(0, -1), (2, -5), (6, -8), (8, -15)], 1, light);
            }
            if j == 2 {
                glint(c, tip, round(2.5 + 2. * (a + t * 19.).sin()), GOLD)
            }
        }
    }
    for i in 0..38 {
        let z = (i as f32 * 0.38 + t * 0.85).fract();
        let at = (
            124 + round(z * 224.),
            43 - i * 21 % 35 - round(10. * (z * 7. + i as f32).cos()),
        );
        leaf(c, at, z * 8., 1 + i % 3, GOLD);
    }
}

fn summertree(c: &mut Image, t: f32) {
    let k = cast(t, 0.035, 0.39);
    let p = pose((232, 69), k, k, 0.);
    // Paired roots climb around a hollow of light. The smaller branches fork
    // above that hollow rather than radiating from a single centre.
    for i in 0..13 {
        let d = if i % 2 == 0 { 1 } else { -1 };
        let x = d * (17 + i * 5);
        let y = -50 + (i * 7 % 17);
        let trunk = [
            (d * 15, 0),
            (-d * 4, -9),
            (-d * 6, -19),
            (d * 4, -24),
            (d * 7, -31),
            (x / 2, y + 5),
            (x, y),
        ]
        .map(p);
        ribbon(c, &trunk, 11, 0x182c47);
        ribbon(c, &trunk, 7, 0x5e4155);
        ribbon(c, &trunk, 3, 0xb06a49);
        let root = [
            (d * 6, -16),
            (d * 11, -7),
            (x / 3, -4),
            (x * 2 / 3, -8 + i % 7),
            (x, 1),
        ]
        .map(p);
        ribbon(c, &root, 7, 0x143047);
        ribbon(c, &root, 3, 0x778454);
        if i % 3 == 1 {
            path(c, &root, 1, GOLD)
        }
    }
    for d in [-1, 1] {
        let b = [
            (-d * 16, 0),
            (d, -9),
            (d * 9, -15),
            (d * 8, -22),
            (-d * 10, -32),
            (-d * 40, -45),
        ]
        .map(p);
        ribbon(c, &b, 7, 0x213850);
        ribbon(c, &b, 3, 0xbd7d42);
        path(c, &b, 1, GOLD);
        ring(c, p((0, -18)), 5, 9, 1, SEA);
    }
    glint(c, p((0, -18)), round(4. + 2. * (t * 18.).sin()), GREEN);
    for i in 0..25 {
        let dx = (i * 67 % 157) - 78;
        let b = p((dx, -40 + dx.abs() / 9));
        let fall = (t * 9. + i as f32 * 1.3).sin();
        let end = (b.0 + round(fall * 3.), b.1 + (i * 17 % 21) + 5);
        line(c, b, end, 1, JADE);
        for j in 0..5 {
            leaf(
                c,
                lerp(b, end, j as f32 * 0.2),
                if j % 2 == 0 { 1.2 } else { 1.9 },
                2,
                0x26caa1,
            );
        }
        if i % 3 == 0 {
            glint(c, end, round(2. + fall), GOLD)
        }
    }
    // Foliage in overlapping scalloped tiers. Draw the underside first.
    for layer in 0..3 {
        for i in 0..(15 - 4 * layer) {
            let x: i32 = (i * 12 - 84 + layer * 24) + 3 * (i % 3);
            let y = -37 + x.abs() / 10 - (i * 7 % 9) - 6 * layer;
            let (x, y) = p((x, y - 5));
            let f = cast(t, 0.12 + layer as f32 * 0.05 + i as f32 * 0.006, 0.42);
            for j in 0..13 {
                let dx = (j * 11 + i * 13) % 23 - 11;
                let dy = (j * 19 + i * 17) % 13 - 4;
                let x = x + dx + round((t * 8. + j as f32).sin() * 2.);
                let y = y + dy;
                let r = round((4. + (i + j) as f32 % 5.) * f);
                c.oval(x, y, r, 2 * r / 3, 0x124659);
                c.oval(x, y - 2, r, r / 2, 0x08796e);
                c.oval(x - 1, y - 3, r - 2, r / 3, 0x1cbb86);
                c.rect(
                    x - 2,
                    y - 5,
                    r / 2,
                    2,
                    if j % 2 == 0 { 0x95f879 } else { SEA },
                );
                if (i + j * 5) % 11 == 0 {
                    glint(c, (x, y - 3), 2, GOLD)
                }
            }
        }
    }
    for i in 0..48 {
        let a = (i as f32 * 0.174 + t * 0.9).fract();
        let at = (
            147 + i * 73 % 180 + round(15. * (a * 6. + i as f32).sin()),
            17 + round(48. * a),
        );
        leaf(c, at, a * 5., 2, if i % 3 == 0 { GOLD } else { GREEN });
    }
}

fn caldera(c: &mut Image, t: f32) {
    let k = cast(t, 0.05, 0.42);
    let rim = (229 + round(2. * (t * 33.).cos()), 69 - round(36. * k));
    let p = pose(rim, k, k, 0.);
    for i in 0..29 {
        let a = (i as f32 * 0.13 + t * 1.35).fract();
        let (x, y) = p((round(a * (i * 31 % 146 - 73) as f32), -round(8. + a * 25.)));
        let r = 5 + i % 8;
        c.oval(x, y, r, r, 0x371e39);
        c.oval(x - 2, y + 3, r - 1, r - 2, 0x5f263c);
        c.oval(x, y + 5, r / 2, r / 2, 0x982636);
    }
    plane(
        c,
        p,
        [
            (-113, 36),
            (-82, 28),
            (-46, 20),
            (-22, 4),
            (-15, 0),
            (18, 0),
            (33, 10),
            (46, 13),
            (65, 25),
            (116, 36),
        ],
        0x1f1634,
    );
    for d in [-1, 1] {
        for i in 0..10 {
            let x = (i * 9 + 7) * d;
            let mid = (x / 2, 10 + (i * 5) % 17);
            plane(
                c,
                p,
                [(x, 36), mid, (x * 2 / 3, 18 + i), (x + 17 * d, 36)],
                if i % 2 == 0 { 0x63304b } else { 0x913242 },
            );
            let line = [
                (d * i, 0),
                (d * (i + 3), 6),
                (d * (i - 2), 9),
                mid,
                (x * 2 / 3 - 6 * d, 22 + i),
                (x * 2 / 3, 28 + i / 2),
                (x, 36),
            ]
            .map(p);
            if i % 2 == 0 {
                ribbon(c, &line, 6, 0xcb203a);
                ribbon(c, &line, 3, FIRE);
                path(c, &line, 1, GOLD);
                glint(c, line[3], 2, FIRE);
            }
        }
    }
    for i in 0..48 {
        let h = (t * 1.6 + i as f32 * 0.319).fract();
        let route = |u: f32| {
            p((
                round(u * (i * 61 % 218 - 109) as f32),
                round(30. * u * u - (18. + (i * 37 % 23) as f32) * arc(u)),
            ))
        };
        let tail = [
            route(h),
            route((h - 0.08).max(0.)),
            route((h - 0.22).max(0.)),
            route((h - 0.31).max(0.)),
        ];
        ribbon(c, &tail, 3 + i % 3, RED);
        ribbon(c, &tail, 2, FIRE);
        line(c, tail[0], tail[1], 1, GOLD);
        if i % 4 == 0 {
            bead(c, tail[0], 3, FIRE, 0x642338)
        }
    }
    for i in 0..19 {
        let dx = i - 9;
        let r = round((t * 28. + i as f32 * 2.).sin() * 6.);
        let q = p((dx, 0));
        let tip = p((dx * 3 + r, -22 + dx.abs() * 2 + r));
        shard(c, q, tip, 5, FIRE);
        shard(c, q, lerp(q, tip, 0.7), 3, GOLD);
    }
    c.oval(rim.0, rim.1, 17, 3, LIGHT);
    glint(c, rim, 7, GOLD);
}

fn heartbeat(c: &mut Image, t: f32) {
    let beat = (2. * (t * 17.).sin() - 0.55).max(0.);
    let s = cast(t, 0.08, 0.35) * (0.9 + 0.13 * beat);
    let center = (233, 34);
    let p = pose(center, s, s, 0.05 * (t * 15.).cos());
    // A pair of swept, articulated wings frame a faceted garnet.
    for d in [-1, 1] {
        let k = cast(t, 0.12, 0.45);
        let q = pose(center, k * d as f32, k, 0.15 * (t * 14.).sin() * d as f32);
        for i in (0..8).rev() {
            let x = 96 - i * 6 + (i * 13 % 7);
            let y = -25 + i * 7 + (i * 17 % 4);
            let start = (16 - i, 5 + i);
            plane(
                c,
                q,
                [
                    start,
                    (33, -11 + i * 4),
                    (62 - i * 3, y + 7),
                    (x, y),
                    (x - 14, y + 12),
                    (39 - i, y + 16),
                ],
                0x652763,
            );
            plane(
                c,
                q,
                [
                    start,
                    (33, -14 + i * 4),
                    (62 - i * 3, y + 4),
                    (x, y),
                    (x - 16, y + 9),
                    (38 - i, y + 12),
                ],
                mix(0xff75ad, 0x8d4085, i * 25),
            );
            ink(
                c,
                q,
                [start, (33, -14 + i * 4), (62 - i * 3, y + 4), (x, y)],
                1,
                0xffddc7,
            );
            plane(
                c,
                q,
                [
                    (33, -12 + i * 4),
                    (54 - i * 3, y + 7),
                    (x - 3, y + 1),
                    (53 - i * 2, y + 10),
                ],
                mix(0xf5ac89, 0xd74481, i * 31),
            );
            let b = q((x - 7, y + 2));
            if i % 3 == 0 {
                glint(c, b, 2, GOLD)
            }
        }
    }
    for d in [-1, 1] {
        let q = |(x, y)| p((d * x, y));
        plane(
            c,
            q,
            [
                (0, -12),
                (12, -22),
                (23, -21),
                (32, -12),
                (31, 1),
                (22, 13),
                (0, 30),
            ],
            0xb80e55,
        );
        plane(
            c,
            q,
            [(0, -12), (12, -22), (23, -21), (16, -13), (9, -4)],
            CORAL,
        );
        plane(c, q, [(23, -21), (32, -12), (29, 0), (16, -13)], 0xff92aa);
        plane(c, q, [(16, -13), (29, 0), (12, 13), (7, -3)], 0xea1854);
        plane(c, q, [(0, -12), (10, -4), (0, 28)], 0xff225e);
        plane(c, q, [(0, 30), (13, 4), (30, -1), (23, 12)], 0x851442);
        ink(
            c,
            q,
            [
                (0, -12),
                (12, -22),
                (23, -21),
                (32, -12),
                (31, 1),
                (22, 13),
                (0, 30),
            ],
            2,
            0xff9e99,
        );
    }
    for i in 0..12 {
        let d = if i % 2 == 0 { 1 } else { -1 };
        let u = (i as f32 * 0.33 + t * 1.3).fract();
        let a = (
            236 + d * (67 + round(42. * u)),
            60 - i * 23 % 48 - round(11. * arc(u)),
        );
        leaf(
            c,
            a,
            t * 8. + i as f32,
            3 + i % 4,
            if i % 3 == 0 { GOLD } else { CORAL },
        );
    }
    let sweep = ramp(t, 0.08, 0.49);
    let trace = [
        (121, 37),
        (146, 37),
        (156, 29),
        (165, 44),
        (171, 37),
        (189, 37),
        (198, 27),
        (206, 37),
        (220, 37),
        (228, 14),
        (239, 55),
        (248, 34),
        (259, 40),
        (274, 37),
        (290, 37),
        (300, 28),
        (308, 43),
        (317, 37),
        (351, 37),
    ];
    for (i, pair) in trace.windows(2).enumerate() {
        let u = (sweep * 18. - i as f32).clamp(0., 1.);
        if u > 0. {
            let tip = lerp(pair[0], pair[1], u);
            line(c, pair[0], tip, 4, 0x79144d);
            line(c, pair[0], tip, 2, 0xffe58b);
            line(c, pair[0], tip, 1, SNOW);
            if u < 1. {
                glint(c, tip, 7, GOLD)
            }
        }
    }
    glint(c, p((-18, -19)), 5, GOLD);
}

fn metamorphosis(c: &mut Image, t: f32) {
    let pulse = (t * 19. - 0.32).sin();
    let s = cast(t, 0.07, 0.35);
    let center = (
        219 + round(41. * ramp(t, 0.1, 0.78)),
        52 - round(15. * s + 4. * pulse),
    );
    let body = pose(center, s, s, -0.16);
    for d in [-1, 1] {
        let k = s * (0.77 + 0.23 * pulse);
        let p = pose(
            center,
            k * d as f32,
            s,
            0.09 * d as f32 * (t * 8.).sin() - 0.04,
        );
        // Veins separate iridescent scales. The long tails respond a half
        // beat after the forewing and leave particle trails in their wake.
        let dy = round(5. * (t * 16.).sin());
        let outer = [
            (2, 1),
            (22, -19),
            (47, -27),
            (78, -30),
            (74, -22),
            (70, -17),
            (72, -14),
            (57, -7),
            (55, -2),
            (42, 3),
            (53, 12),
            (49, 21),
            (69, 27 + dy),
            (43, 24),
            (34, 29),
            (21, 27),
            (7, 12),
        ];
        plane(c, p, outer, 0x24134f);
        ink(c, p, outer, 1, 0xff96ef);
        let cells = [
            [(4, -1), (23, -18), (49, -25), (31, -13)],
            [(14, -4), (42, -18), (70, -27), (52, -14)],
            [(9, 1), (42, -10), (61, -15), (49, -6)],
            [(6, 2), (43, -4), (52, -5), (41, 1)],
            [(5, 4), (38, 3), (47, 11), (19, 10)],
            [(6, 5), (19, 11), (42, 19), (27, 25)],
            [(6, 8), (21, 22), (22, 25), (13, 20)],
        ];
        for (i, [a, b, e, f]) in cells.into_iter().enumerate() {
            let cold = mix(0x5a30ba, 0x980f93, i as i32 * 25);
            let bright = mix(0x69fbff, 0xfe6ac2, i as i32 * 35);
            plane(c, p, [a, b, e, f], cold);
            let start = lerp(a, b, 0.53);
            let end = lerp(a, f, 0.55);
            plane(c, p, [start, b, e, f, end], bright);
            ink(c, p, [a, b, e], 1, PALE);
            line(c, p(a), p(end), 1, PINK);
        }
        for i in 0..7 {
            let x = 70 - i * 3;
            let y = -25 + i * 4;
            let q = p((x, y));
            c.oval(q.0, q.1, 1 + i % 2, 1, if i % 3 == 0 { GOLD } else { PINK });
        }
        ink(
            c,
            p,
            [
                (9, 13),
                (20, 24),
                (29, 26),
                (40, 22),
                (47, 21),
                (63, 26 + dy),
            ],
            1,
            GOLD,
        );
        for (x, y, r) in [(53, -20, 4), (34, 14, 8), (20, 8, 3)] {
            let q = p((x, y));
            bead(c, q, r, INDIGO, 0x7728ae);
            bead(c, q, r * 2 / 3, SEA, BLUE);
            glint(c, q, 2, PALE);
        }
        let tail = [
            (37, 19),
            (61, 23 + dy),
            (80, 20 + dy),
            (92, 9 + dy),
            (102, 8 + dy),
        ]
        .map(p);
        ribbon(c, &tail, 4, 0xb851ec);
        path(c, &tail, 1, CYAN);
        glint(c, tail[4], 4, CYAN);
        for i in 0..15 {
            let at = p((21 + i * 7 % 48, -13 - i * 7 % 11 + i * 19 % 25));
            c.rect(
                at.0,
                at.1,
                1 + i % 2,
                1,
                if i % 2 == 0 { GOLD } else { SNOW },
            );
        }
        ink(
            c,
            body,
            [(0, -7), (5 * d, -17), (14 * d, -22), (18 * d, -21)],
            1,
            GOLD,
        );
        glint(c, body((18 * d, -21)), 3, GOLD);
        for i in 0..8 {
            let f = (t * 1.3 + i as f32 * 0.13).fract();
            let q = (
                236 + d * (53 + round(54. * f)),
                61 - round(42. * arc(f)) + i * 7 % 14,
            );
            let w = 3 + round(3. * (t * 19. + i as f32).sin());
            for dir in [-1, 1] {
                let side = pose(q, dir as f32, 1., (i as f32 + t * 2.).cos() * 0.6);
                plane(
                    c,
                    side,
                    [(0, 0), (w, -3), (w - 2, 1), (w, 3), (0, 2)],
                    if i % 2 == 1 { PINK } else { SEA },
                );
            }
        }
    }
    shard(c, body((0, -10)), body((0, 20)), 4, GOLD);
    for y in [-7, -2, 5, 10] {
        bead(c, body((0, y)), 3, GOLD, 0x622177)
    }
    glint(c, body((0, 0)), 5, LIGHT);
}

fn ascension(c: &mut Image, t: f32) {
    let gate = (304, 34);
    let open = cast(t, 0.15, 0.47);
    for i in 0..15 {
        let a = (i as f32 * 0.31 + t * 1.6).fract();
        let q = (
            gate.0 + round((i * 23 % 79 - 39) as f32 * a),
            gate.1 - round(open * arc(a) * 32.),
        );
        line(c, q, (q.0, q.1 + 6), 1, GOLD);
    }
    for (r, col) in [(31, 0x6842b7), (27, 0xff935e), (23, LIGHT)] {
        ring(c, gate, round(open * (r - 6) as f32), r, 1, col);
    }
    for i in 0..7 {
        let k = cast(t, 0.035 + i as f32 * 0.045, 0.14 + i as f32 * 0.045);
        let a = (152 + i * 24, 66 - 7 * i + round(20. * (1. - k)));
        let p = pose(a, k, k, 0.);
        plane(
            c,
            p,
            [(-16, 0), (11, 0), (23, -7), (23, 0), (10, 7), (-16, 7)],
            0x472973,
        );
        plane(c, p, [(-16, 0), (11, 0), (23, -7), (-4, -7)], 0x9064f2);
        plane(c, p, [(-15, 1), (8, 7), (-14, 6)], 0x4d75d8);
        ink(c, p, [(-16, 3), (-16, 0), (11, 0), (23, -7)], 2, SEA);
        if i % 2 == 1 {
            glint(c, a, 3, CYAN)
        }
        for u in [0, 7, 13] {
            let at = p((u - 13, 5));
            line(
                c,
                at,
                (
                    at.0,
                    at.1 + round(k * (7. + 5. * (t * 15. + u as f32).sin())),
                ),
                1,
                0x926dfd,
            )
        }
        let foot = pose(a, k, k, if i % 2 == 0 { -0.22 } else { 0.12 });
        plane(
            c,
            foot,
            [
                (-9, -4),
                (-1, -6),
                (5, -10),
                (12, -9),
                (11, -5),
                (3, -4),
                (-6, -2),
            ],
            LIGHT,
        );
        line(c, foot((-6, -3)), foot((-5, -7)), 1, 0x6b3799);
    }
    let f = ramp(t, 0.08, 0.61);
    let run = pose(
        (153 + round(151. * f), 47 - round(31. * f + 7. * arc(f))),
        1.,
        1.,
        -0.1,
    );
    let arm = round(10. * (t * 29.).cos());
    for i in 0..19 {
        let f = (i as f32 * 0.139 + t * 1.3).fract();
        let q = run((-3 - i * 5, -4 + round(16. * (f - 0.5))));
        c.rect(
            q.0,
            q.1,
            2 + i % 6,
            1,
            if i % 2 == 1 { GOLD } else { 0xe75086 },
        );
    }
    let scarf = [
        run((0, -5)),
        run((-14, -8)),
        run((-27, -4)),
        run((-41, -7)),
        run((-64, -1)),
    ];
    ribbon(c, &scarf, 5, 0xf33d76);
    ribbon(c, &scarf, 2, GOLD);
    bead(c, run((4, -12)), 5, 0xffde87, INDIGO);
    for d in [-1, 1] {
        let leg = [
            (0, 4),
            (d * arm, 10 - d * 4),
            (d * arm - 6, 18),
            (d * arm - 2, 18),
        ]
        .map(run);
        let hand = [(2, -6), (-arm * d, 0), (-arm * d + 6, -7 * d)].map(run);
        for (w, col) in [(6, GOLD), (4, INDIGO)] {
            path(c, &leg, w, col);
            path(c, &hand, w - 1, col);
            line(c, run((2, -7)), run((0, 5)), w + 2, col);
        }
    }
}

fn guardian(c: &mut Image, t: f32) {
    let s = cast(t, 0.07, 0.38);
    let center = (197 + round(59. * t), 32);
    // Stripes follow the cheeks towards a single vanishing point at the nose.
    for d in [-1, 1] {
        let p = pose(center, d as f32 * s * 1.13, s * 1.1, 0.);
        plane(
            c,
            p,
            [
                (0, -23),
                (22, -18),
                (42, -27),
                (44, -17),
                (38, -7),
                (49, 6),
                (37, 5),
                (41, 13),
                (27, 11),
                (20, 21),
                (0, 32),
            ],
            0x242056,
        );
        plane(
            c,
            p,
            [
                (0, -21),
                (24, -16),
                (40, -25),
                (30, -6),
                (42, 7),
                (24, 6),
                (14, 20),
                (0, 25),
            ],
            0x2387aa,
        );
        plane(c, p, [(21, -14), (39, -25), (31, -10), (31, -18)], 0x89fbf1);
        plane(
            c,
            p,
            [(7, 6), (13, 1), (28, 0), (22, 13), (10, 21), (0, 17)],
            PALE,
        );
        plane(c, p, [(0, -20), (6, -19), (0, -4)], INDIGO);
        for i in 0..3 {
            plane(
                c,
                p,
                [
                    (6 + 5 * i, -18 + i),
                    (12 + 7 * i, -16 + i),
                    (6 + 3 * i, -5 + i),
                ],
                0x11346c,
            );
            ink(
                c,
                p,
                [(12, 10 + i * 2), (33, 12 + i * 4), (55, 9 + i * 6)],
                1,
                SEA,
            );
        }
        plane(
            c,
            p,
            [(6, 3), (13, -7), (32, -10), (23, -2), (11, 2)],
            INDIGO,
        );
        ink(c, p, [(10, 0), (15, -4), (25, -6)], 2, GOLD);
        glint(c, p((15, -4)), 3, LIGHT);
        plane(c, p, [(0, 6), (8, 7), (0, 13)], INDIGO);
        ink(c, p, [(0, 13), (8, 17), (14, 13)], 2, INDIGO);
        plane(c, p, [(8, 17), (14, 14), (11, 24)], LIGHT);
    }
    for i in 0..7 {
        let f = cast(t, 0.04 + i as f32 * 0.041, 0.19 + i as f32 * 0.043);
        let r = if i < 6 { 2 } else { 14 };
        let x = 131 + i * 29;
        let y = 61 + round((t * 15. + i as f32).sin() * 5.) - if i == 0 || i == 5 { 19 } else { 0 };
        let p = pose(
            (x, if i == 6 { 49 } else { y }),
            f * r as f32 / 10.,
            f * r as f32 / 10.,
            0.24,
        );
        if i == 6 {
            for j in 0..3 {
                let cut = [
                    (j * 9 + 14, -34),
                    (j * 9, -17),
                    (j * 9 - 24, 3),
                    (j * 9 - 52, 15),
                ]
                .map(p);
                ribbon(c, &cut, 5, CORAL);
                ribbon(c, &cut, 2, SNOW);
            }
        }
        if i == 6 {
            plane(
                c,
                p,
                [
                    (-14, 3),
                    (-5, -6),
                    (5, -6),
                    (13, 2),
                    (9, 8),
                    (0, 6),
                    (-9, 8),
                ],
                CORAL,
            );
            for (x, y) in [(-16, -10), (16, -10), (-6, -19), (6, -19)] {
                plane(
                    c,
                    p,
                    [(x - 4, y), (x + 1, y - 8), (x + 1, y - 11), (x + 4, y)],
                    GOLD,
                );
            }
        }
        for (dx, dy, size) in [
            (0, 1, 10),
            (-9, 4, 6),
            (9, 4, 6),
            (-16, -10, 5),
            (16, -10, 5),
            (-6, -19, 6),
            (6, -19, 6),
        ] {
            let q = p((dx, dy));
            let r = round(size as f32 * f * r as f32 / 10.);
            bead(c, q, r + 1, 0xff94bd, 0xbd225b);
            bead(c, q, r / 2, 0xfa456e, GOLD);
        }
        if i == 6 {
            glint(c, p((1, -5)), 6, GOLD)
        }
    }
}

fn elixir(c: &mut Image, t: f32) {
    let s = cast(t, 0.045, 0.32);
    let p = pose(
        (204, 39 + round(4. * (t * 15.).sin())),
        s,
        s,
        0.28 + 0.21 * (t * 11.).sin(),
    );
    for r in [32, 36] {
        ring(c, p((0, 3)), r, r, 1, if r == 32 { LAGOON } else { GOLD });
        for i in 0..8 {
            let a = t * 2. + i as f32 * PI / 4.;
            let b = a + 3. * PI / 4.;
            line(
                c,
                polar(p((0, 3)), a, 32.),
                polar(p((0, 3)), b, 32.),
                1,
                0x277897,
            );
            glint(c, polar(p((0, 3)), a, 36.), 2, GOLD);
        }
    }
    let glass = [
        (-7, -26),
        (7, -26),
        (7, -14),
        (19, -4),
        (23, 7),
        (20, 18),
        (10, 26),
        (-8, 26),
        (-20, 19),
        (-22, 6),
        (-18, -4),
        (-7, -14),
        (-7, -26),
    ];
    plane(c, p, glass, 0x24295a);
    ink(c, p, glass, 2, SEA);
    plane(
        c,
        p,
        [
            (-18, 0),
            (0, 4),
            (19, -3),
            (22, 7),
            (18, 17),
            (8, 24),
            (-7, 24),
            (-16, 20),
            (-21, 8),
        ],
        0x8230ce,
    );
    plane(
        c,
        p,
        [(-18, 0), (3, 5), (18, -2), (13, 12), (2, 19), (-12, 17)],
        0xe053c4,
    );
    ink(c, p, [(-18, 0), (-8, 3), (4, 4), (19, -3)], 2, 0xffbcef);
    ink(c, p, [(-5, -16), (-16, -4), (-19, 5), (-18, 8)], 3, PALE);
    ink(c, p, [(18, 0), (20, 5), (18, 14), (14, 18)], 2, CYAN);
    for y in [-26, -16] {
        line(c, p((-11, y)), p((11, y)), 6, BRONZE);
        line(c, p((-10, y - 2)), p((10, y - 2)), 2, GOLD);
        bead(c, p((0, y)), 3, GOLD, CYAN);
    }
    ink(
        c,
        p,
        [(-22, 11), (-6, 15), (0, 19), (8, 13), (22, 8)],
        2,
        GOLD,
    );
    shard(c, p((0, 8)), p((0, 23)), 6, GOLD);
    shard(c, p((0, 11)), p((0, 20)), 3, BLUE);
    for j in 0..3 {
        let f = |u: f32| {
            let (x, y) = p((0, -27));
            (
                x + round(122. * u),
                y + round(
                    42. * u + (8. + 5. * j as f32) * (8. * u - t * 16. + j as f32).sin() * arc(u),
                ),
            )
        };
        let reach = ramp(t, 0.08 + j as f32 * 0.04, 0.44 + j as f32 * 0.04);
        stroke(c, |u| f(u * reach), 2, [PURPLE, CYAN, PINK][j]);
        for i in 0..9 {
            let a = (t * 1.6 + i as f32 * 0.19 + j as f32 * 0.12).fract() * reach;
            let q = f(a);
            let r = 2 + (i + j) as i32 % 6;
            let col = [PINK, SEA, 0xab8bfe][(i + j) % 3];
            if a > 0.75 {
                glint(c, q, r, col);
                continue;
            }
            ring(c, q, r, r, 1, col);
            c.oval(q.0 - r / 3, q.1 - r / 2, 1, 1, SNOW);
        }
    }
}

fn cauldron(c: &mut Image, t: f32) {
    let s = cast(t, 0.03, 0.4);
    let center = (237, 72 - round(s * 37.));
    let p = pose(center, s, s, 0.);
    let gold = 0xffbf4c;
    let patina = 0x0d6769;
    for d in [-1, 1] {
        let q = |(x, y)| p((d * x, y));
        // A pair of dragon spirits wakes as the seal on the bronze vessel breaks.
        let a = 6. * (t * 13. + d as f32).sin();
        let dragon = pose(q((69, round(a))), d as f32 * s, s, -0.1);
        let route = [
            (-35, 6),
            (-12, 17),
            (8, 21),
            (26, 18),
            (37, 9),
            (34, -2),
            (23, -8),
            (6, -7),
        ]
        .map(dragon);
        path(c, &route, 11, patina);
        path(c, &route, 7, 0x20bbaa);
        path(c, &route, 2, GOLD);
        for ab in route.windows(2) {
            for j in 0..2 {
                let pos = lerp(ab[0], ab[1], j as f32 / 2.);
                shard(c, (pos.0, pos.1 - 2), (pos.0 + 7 * d, pos.1 - 8), 2, SEA);
            }
        }
        plane(
            c,
            dragon,
            [
                (18, -17),
                (-1, -16),
                (-8, -11),
                (-22, -9),
                (-23, -3),
                (-7, 0),
                (-13, 4),
                (2, 2),
                (16, -6),
                (29, -8),
            ],
            patina,
        );
        ink(
            c,
            dragon,
            [(-20, -9), (-9, -11), (-3, -16), (20, -16), (34, -20)],
            2,
            SEA,
        );
        ink(
            c,
            dragon,
            [(1, -15), (8, -23), (17, -24), (24, -30)],
            2,
            gold,
        );
        ink(c, dragon, [(7, -21), (17, -29)], 1, LIGHT);
        ink(
            c,
            dragon,
            [(-17, -5), (-11, -2), (-3, -3), (8, -7)],
            2,
            INDIGO,
        );
        ink(
            c,
            dragon,
            [(-13, -6), (-23, 3), (-10, 10), (10, 10), (20, 3)],
            1,
            SEA,
        );
        ink(
            c,
            dragon,
            [(-19, -6), (-22, 2), (-16, -4), (-11, -1), (-6, -4)],
            1,
            GOLD,
        );
        bead(c, dragon((0, -11)), 3, INDIGO, gold);
        glint(c, dragon((0, -11)), 2, gold);
        let handle = [(20, -15), (20, -27), (30, -27), (30, -15)];
        ink(c, q, handle, 5, 0x463037);
        ink(c, q, handle, 2, gold);
        plane(
            c,
            q,
            [(16, 9), (29, 6), (27, 24), (32, 29), (17, 29), (20, 23)],
            patina,
        );
        ink(c, q, [(27, 13), (26, 24), (31, 29), (17, 29)], 2, gold);
    }
    plane(
        c,
        p,
        [
            (-40, -15),
            (40, -15),
            (35, 7),
            (25, 16),
            (9, 19),
            (-9, 19),
            (-25, 16),
            (-35, 7),
        ],
        0x173d44,
    );
    for i in -33..=33 {
        let y = 16 - i * i / 120;
        let col = mix(
            0x146260,
            0x73c29b,
            round(114. + 100. * (i as f32 * 0.5).cos()),
        );
        line(c, p((i, -11)), p((i, y)), 1, col);
    }
    for d in [-1, 1] {
        let q = |(x, y)| p((d * x, y));
        for w in [5, 2] {
            let col = if w == 5 { 0x413734 } else { gold };
            ink(
                c,
                q,
                [
                    (2, 11),
                    (4, -7),
                    (14, -3),
                    (24, -7),
                    (22, 5),
                    (13, 7),
                    (9, 3),
                    (14, 0),
                    (18, 1),
                ],
                w,
                col,
            );
            ink(c, q, [(25, 4), (32, -3), (27, -6), (27, -2)], w, col);
            ink(c, q, [(0, 15), (17, 13), (34, 6)], w, col);
        }
        glint(c, q((15, 2)), 3, SEA);
    }
    for y in [-16, -11] {
        line(c, p((-42, y)), p((42, y)), 5, 0x72402e);
        line(c, p((-42, y - 1)), p((42, y - 1)), 2, gold);
    }
    for i in -5..=5 {
        bead(c, p((i * 7, -13)), 2, 0x8d491b, LIGHT);
    }
    shard(c, p((0, -12)), p((0, 13)), 4, GOLD);
    glint(c, p((0, -4)), 5, SEA);
}

fn porcelain(c: &mut Image, t: f32) {
    let pos = (236, 35);
    let k = 1. - ease(ramp(t, 0.055, 0.45));
    // A gold seam runs along exactly the same path on both shards.
    for d in [-1, 1] {
        let x = pos.0 + d * round(70. * k);
        let p = pose((x, pos.1 + d * round(16. * k)), 1., 1., d as f32 * k * 0.85);
        let side = |(x, y)| p((d * x, y));
        let body = [
            (0, -28),
            (16, -28),
            (9, -19),
            (12, -12),
            (25, -3),
            (29, 6),
            (27, 16),
            (16, 26),
            (17, 29),
            (0, 29),
            (d * 4, 16),
            (-d * 3, 4),
            (d * 2, -11),
        ];
        plane(c, side, body, if d == 1 { 0xb5ddeb } else { 0xfff4de });
        plane(
            c,
            side,
            [
                (13, -11),
                (25, -3),
                (29, 6),
                (27, 16),
                (16, 26),
                (11, 26),
                (21, 13),
                (23, 0),
            ],
            0x5e99bc,
        );
        ink(
            c,
            side,
            [
                (16, -28),
                (9, -19),
                (12, -12),
                (25, -3),
                (29, 6),
                (27, 16),
                (16, 26),
            ],
            1,
            LIGHT,
        );
        for (y, w) in [
            (-27, 16),
            (-24, 11),
            (-15, 11),
            (-12, 12),
            (23, 19),
            (26, 16),
            (29, 17),
        ] {
            line(c, side((0, y)), side((w, y)), 2, 0x194b9c);
        }
        ink(
            c,
            side,
            [(4, 22), (12, 15), (10, 8), (18, 3), (14, -7)],
            2,
            0x1d407d,
        );
        for (i, (x, y)) in [(14, -4), (8, 4), (19, 9), (11, 17)]
            .into_iter()
            .enumerate()
        {
            let q = side((x, y));
            for j in 0..5 {
                let a = (i + j * 5) as f32 * 1.51;
                let b = polar(q, a, 3.);
                c.oval(b.0, b.1, 2, 2, 0x2461be);
            }
            bead(c, q, 2, 0x183c79, LIGHT);
        }
        ink(
            c,
            p,
            [(0, -28), (2, -11), (-3, 4), (4, 16), (0, 29)],
            2,
            GOLD,
        );
        for j in 0..17 {
            let a = (t * 1.4 + j as f32 * 0.31).fract();
            let origin = polar(pos, TAU * a + j as f32, 22.);
            let q = (
                origin.0 + d * round((1. - a) * (97. - t * 52.)),
                origin.1 + round(13. * (a * 6. + j as f32).sin()),
            );
            let mid = lerp(origin, q, 0.73);
            let trace = [
                q,
                (mid.0 + d * 15, mid.1 - 6),
                lerp(q, origin, 0.52),
                origin,
            ];
            if j % 5 == 0 {
                ribbon(c, &trace, 2, 0x76b3ff)
            }
            if j % 3 == 0 {
                glint(c, q, 3, GOLD);
                continue;
            }
            let chip = pose(q, 1., 1., a * TAU);
            plane(
                c,
                chip,
                [(-6, 0), (3, -4), (6, -1), (2, 4)],
                if j % 2 == 0 { LIGHT } else { PALE },
            );
            ink(c, chip, [(-3, 1), (0, 0), (1, -3)], 2, BLUE);
        }
    }
    glint(c, (236, 39), round(7. * arc(ramp(t, 0.31, 0.57))), GOLD);
}

fn voices(c: &mut Image, t: f32) {
    let s = cast(t, 0.05, 0.38);
    for d in [-1, 1] {
        let x = 236 + d * round(57. + 39. * (1. - s));
        let y = 34 + d * round(6. * (t * 18.).sin());
        let p = pose((x, y), d as f32 * s, s, 0.05 * d as f32);
        let (color, deep, light) = if d == 1 {
            (SEA, 0x094479, 0xd8fff4)
        } else {
            (0xff788b, 0x550e68, 0xffce78)
        };
        for j in 0..5 {
            let v = (t * 2. + j as f32 * 0.16).fract();
            let tail = [
                (-16, 3),
                (-49, 0),
                (-69, round(13. * (v * TAU).sin())),
                (-95, 4),
            ]
            .map(p);
            ribbon(c, &tail, 3, color);
        }
        let frame = [
            (-42, -6),
            (-37, -15),
            (-20, -21),
            (20, -21),
            (39, -13),
            (45, -1),
            (42, 8),
            (33, 14),
            (20, 16),
            (32, 27),
            (13, 22),
            (5, 17),
            (-31, 15),
            (-42, 7),
            (-42, -6),
        ];
        plane(c, p, frame, deep);
        ink(c, p, frame, 2, color);
        ink(
            c,
            p,
            [(-36, -11), (-20, -18), (15, -18), (33, -13)],
            1,
            light,
        );
        ink(c, p, [(-30, 11), (2, 14), (28, 11), (38, 5)], 1, light);
        for j in 0..7 {
            let h = round((5. + 4. * (t * 17. + j as f32).sin()) * s);
            let dx = 8 * j - 24;
            if d == 1 {
                ink(
                    c,
                    p,
                    [(dx, -h), (dx + 4, 0), (dx, h), (dx - 3, 0), (dx, -h)],
                    2,
                    light,
                );
            } else {
                ink(
                    c,
                    p,
                    [(dx - 3, -h), (dx, -h + 3), (dx, h), (dx + 3, h - 2)],
                    2,
                    light,
                );
                ink(c, p, [(dx - 3, 1), (dx + 2, -2)], 1, light);
            }
        }
        for i in 0..6 {
            let a = (i as f32 * 0.17 + t * 1.5).fract();
            let at = p((round(a * 82. - 42.), -23 - round(7. * (a * TAU).sin())));
            glint(c, at, 2, color);
        }
        glint(c, p((39, -12)), 5, light);
    }
    let v = arc(ramp(t, 0.27, 0.71));
    shard(
        c,
        (237, round(34. - 28. * v)),
        (237, round(34. + 28. * v)),
        round(10. * v),
        GOLD,
    );
    glint(c, (237, 34), round(10. * v), GOLD);
}

fn lens(c: &mut Image, t: f32) {
    let k = cast(t, 0.03, 0.33);
    let p = pose((231, 38), k, k, 0.25 * (1. - k) - 0.06);
    let body = [
        (-62, -15),
        (-32, -15),
        (-22, -27),
        (14, -27),
        (23, -17),
        (53, -17),
        (59, -10),
        (59, 14),
        (50, 22),
        (-54, 22),
        (-62, 16),
    ];
    plane(c, p, body, 0x141935);
    ink(c, p, body, 2, 0x778dae);
    plane(
        c,
        p,
        [
            (-60, -15),
            (-32, -15),
            (-25, -24),
            (12, -24),
            (19, -15),
            (56, -15),
            (59, -9),
            (-60, -9),
        ],
        0x415b93,
    );
    ink(
        c,
        p,
        [(-55, -16), (-55, -20), (-39, -20), (-39, -16)],
        4,
        0x9db4cd,
    );
    ink(
        c,
        p,
        [(33, -17), (33, -22), (47, -22), (47, -16)],
        3,
        0x8d8da7,
    );
    for i in 0..9 {
        line(c, p((-56 + i * 3, -5)), p((-56 + i * 3, 16)), 1, 0x27325c);
    }
    for (x, y, r) in [(-46, -1, 4), (44, 10, 5)] {
        bead(c, p((x, y)), r, 0x6571a3, RED)
    }
    let center = p((0, 0));
    for (r, col) in [
        (31, INDIGO),
        (29, 0x9ddff1),
        (27, 0x343455),
        (24, 0x101739),
        (22, 0x4b72ad),
        (20, 0x0e1444),
    ] {
        c.oval(
            center.0,
            center.1,
            round(r as f32 * k),
            round(r as f32 * k),
            col,
        );
    }
    for i in 0..40 {
        let a = i as f32 * TAU / 40. + t * 2.;
        line(
            c,
            polar(center, a, 25. * k),
            polar(center, a, 28. * k),
            1,
            0x47648f,
        );
    }
    let blink = arc(ramp(t, 0.29, 0.58));
    for j in 0..8 {
        let a = j as f32 * PI / 4. + t * 4.;
        let r = (16. - 9. * blink) * k;
        let b = polar(center, a + 1.7, r);
        facet(
            c,
            &[
                polar(center, a, 20. * k),
                polar(center, a + PI / 4., 20. * k),
                b,
            ],
            mix(0x153c99, 0x56eaff, j * 22),
        );
        line(c, b, polar(center, a, 20. * k), 1, 0x8ed5e5);
    }
    glint(c, center, round(4. * blink), CYAN);
    for d in [-1, 1] {
        for h in [-1, 1] {
            let x = d * round(75. + 34. * (1. - k));
            ink(
                c,
                p,
                [(x - d * 20, 28 * h), (x, 28 * h), (x, 12 * h)],
                2,
                SEA,
            );
            for j in 0..6 {
                ink(
                    c,
                    p,
                    [
                        (x - d * (3 * j + 25), 28 * h),
                        (x - d * (3 * j + 25), 26 * h),
                    ],
                    1,
                    0x66adff,
                );
            }
        }
    }
    let flash = p((42, -9));
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let r = [54., 22., 9., 28., 12., 19.][i % 6];
        ribbon(c, &[flash, polar(flash, a, r * blink)], 4, GOLD);
    }
    glint(c, flash, round(14. * blink), LIGHT);
    for j in 0..4 {
        let q = p((-9 - j * 24, 7 + j * 5));
        ring(
            c,
            q,
            j + 3,
            j + 3,
            1,
            if j % 2 == 0 { 0x358cca } else { 0xff8451 },
        );
    }
}

fn codex(c: &mut Image, t: f32) {
    let s = cast(t, 0.025, 0.32);
    let origin = (235, 66 - round(6. * (t * 7.).sin()));
    for d in [-1, 1] {
        let p = pose(origin, d as f32 * s, s, -0.06);
        let cover = [(0, -18), (57, -37), (72, -30), (77, -3), (0, 6)];
        plane(c, p, cover, 0x7d2140);
        ink(c, p, cover, 2, GOLD);
        for page in 0..6 {
            let rise = round(4. * (t * 17. + page as f32).sin()) + page;
            let edge = [
                (0, -19),
                (19, -24 - rise),
                (42, -27 - rise),
                (65, -26 - rise),
                (70, -4 - rise),
                (41, -5 - rise),
                (20, -4 - rise),
                (0, 2),
            ];
            plane(c, p, edge, mix(0xffb255, LIGHT, 42 * page));
            ink(c, p, edge, 1, 0xa35339);
            if page == 5 {
                for j in 0..5 {
                    let mut x = 6;
                    for i in 0..9 {
                        let y = -17 + 3 * j + ((x - 40) * (x - 40)) / 135 - rise;
                        let w = (i * 7 + 3 * j) % 5 + 2;
                        ink(c, p, [(x, y), (x + w, y)], 1, 0x7e3942);
                        x += w + 2;
                    }
                }
            }
        }
        let turn = round((t * 14. + d as f32).cos() * 44.);
        plane(
            c,
            p,
            [
                (0, -18),
                (turn / 2, -32),
                (turn, -49),
                (turn + 5, -28),
                (0, 0),
            ],
            0xffd395,
        );
        ink(
            c,
            p,
            [
                (0, -18),
                (turn / 2, -32),
                (turn, -49),
                (turn + 5, -28),
                (0, 0),
            ],
            1,
            LIGHT,
        );
        // Burning glyphs pour off each page into an arc of starlight.
        for j in 0..23 {
            let f = (t * 1.5 + j as f32 * 0.317).fract();
            let dx = round(102. * f) + (j * 11 % 20) - 9;
            let dy = round(-12. - 39. * arc(f)) - j * 3 % 8;
            let b = pose(p((dx, dy)), 1., 1., f * 3.);
            let col = if j % 3 == 0 { SEA } else { GOLD };
            if j % 2 == 0 {
                glint(c, b((0, 0)), 2 + j % 4, col)
            } else {
                ink(c, b, [(-3, -3), (-3, 2), (3, 2), (3, -3), (-3, -3)], 1, col);
                ink(c, b, [(0, -3), (0, 2)], 1, LIGHT);
            }
        }
    }
    glint(c, (235, origin.1 - 22), 9, GOLD);
}
