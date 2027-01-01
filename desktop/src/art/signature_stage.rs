//! A moving film panorama, luminous stave, pigment, voxel castle and silk.
use super::*;

pub(super) fn draw(c: &mut Image, id: u8, t: f32) {
    match id {
        31 => panorama(c, t),
        32 => score(c, t),
        33 => paint_stroke(c, t),
        34 => maze(c, t),
        35 => brocade(c, t),
        36 => dance(c, t),
        _ => unreachable!(),
    }
}

fn panorama(c: &mut Image, t: f32) {
    let f = t * 2.8;
    for i in -1..=4 {
        let u = (i as f32 - f.fract()) * 0.235;
        let edge = |s: f32| {
            let a = (s * 5. + t * 3.).sin();
            (
                131 + round(227. * s),
                34 + round(11. * a),
                18 + round(5. * (s * 6. + 3.5).cos()),
            )
        };
        let (x0, y0, h0) = edge(u);
        let (x1, y1, h1) = edge(u + 0.235);
        let sky = [0x1a3061, 0x463391, 0x742254, 0x33235f, 0x104265];
        let lit = [0x46e2eb, 0xed95ef, 0xffb632, 0xff708a, 0x97fcd1];
        let n = (i + f.floor() as i32 + 5).rem_euclid(5) as usize;
        let sun = (
            24 + round(11. * (t * 12. + i as f32).sin()),
            -4 + round(4. * (t * 8. + i as f32).cos()),
        );
        for x in 0..x1 - x0 {
            let u = x as f32 / (x1 - x0) as f32;
            let h = h0 + round((h1 - h0) as f32 * u);
            let y = y0 + round((y1 - y0) as f32 * u);
            let at = x + x0;
            c.rect(at, y - h - 2, 1, 2 * h + 5, 0x090d24);
            for d in [-1, 1] {
                c.rect(
                    at,
                    y + (h + 2) * d,
                    1,
                    1,
                    if d < 0 { lit[n] } else { 0x825eac },
                );
                if x % 6 >= 2 {
                    c.rect(at, y + d * (h - 2) - 1, 1, 3, 0xcca887);
                }
            }
            if x < 2 || x > x1 - x0 - 3 {
                continue;
            }
            let b = h - 5;
            for v in -b..=b {
                let mut color = mix(sky[n], lit[n], (b + v) * 110 / b);
                if (x - sun.0).pow(2) + (v - sun.1).pow(2) < 52 {
                    color = 0xffecb3;
                }
                let d = (x + 17 * i + 144) % 27;
                let ridge = (d - 13).abs() * 2 / 3 - 2 + (x * 11 % 5) / 2;
                if v > ridge {
                    color = mix(0x15102b, sky[n], 132);
                }
                if v > b - (x - 13).abs() / 3 - 2 {
                    color = 0x15152e;
                }
                c.rect(at, y + v, 1, 1, color);
            }
        }
    }
    let head = (126 + round(t * 261.), 33 + round(12. * (t * 9.).sin()));
    ribbon(c, &[head, (head.0 - 119, head.1 + 3)], 3, GOLD);
    gleam(c, head, 7);
}

fn score(c: &mut Image, t: f32) {
    let curve = |x: i32| {
        (
            x,
            35 + round(
                13. * (x as f32 * 0.031 - t * 6.).sin() + 7. * (x as f32 * 0.054 + t * 1.2).sin(),
            ),
        )
    };
    for x in (99..381).step_by(3) {
        let (x, y) = curve(x);
        let f = (x as f32 * 0.052 - t * 10.).sin();
        let h = round(arc((x - 99) as f32 / 282.) * (10. + f * 8. + (x * 91 % 17) as f32));
        c.rect(x, y - h, 1, 2 * h, mix(0x361960, 0xbe5bec, h * 3));
    }
    for i in -2..=2 {
        let route = |s: f32| {
            let (x, y) = curve(97 + round(280. * s));
            (x, y + i * round(2. + 3. * arc(s)))
        };
        stroke(c, route, 2, 0x732867);
        stroke(c, route, 1, if i % 2 == 0 { 0xffc377 } else { 0xe392fd });
    }
    for i in 0..8 {
        let p = (t * 0.62 + i as f32 * 0.125).fract();
        let (x, y) = curve(105 + round(263. * p));
        let y = y + 3 + round(6. * (i as f32 * 5.2 + t * 6.).sin());
        let r = 2 + round(4. * arc(p));
        let color = if i % 3 == 0 { 0x53e9ff } else { GOLD };
        c.oval(x, y, r + 2, r, 0x46133d);
        c.oval(x, y, r + 1, r - 1, color);
        c.oval(x - 2, y + 1, r - 2, r - 3, 0xb15153);
        let top = (x + r, y - 3 * r - 4);
        line(c, (x + r, y), top, 3, 0x551736);
        line(c, (x + r, y), top, 2, color);
        ribbon(
            c,
            &[
                top,
                (x + r + 6, top.1 + 4),
                (x + r + 9, top.1 + 9),
                (x + r + 6, top.1 + 13),
            ],
            4,
            color,
        );
        c.rect(x - 2, y - r + 1, 4, 1, LIGHT);
    }
    // The lower loop of a treble clef curls around its stem.
    let x = 193 + round(7. * (t * 7.).sin());
    let clef = [
        (3, 36),
        (-3, 39),
        (-4, 45),
        (2, 48),
        (10, 43),
        (8, 35),
        (-3, 31),
        (-13, 40),
        (-11, 50),
        (-4, 55),
        (8, 54),
        (14, 46),
        (10, 37),
        (-2, 26),
        (-6, 17),
        (-4, 9),
        (2, 5),
        (4, 13),
        (-3, 32),
        (-2, 58),
        (1, 66),
        (-4, 70),
        (-10, 67),
    ];
    let path_pts = clef.map(|(u, v)| (x - u, v));
    for (w, col) in [(6, 0x280e36), (4, 0xb84934), (3, GOLD), (1, LIGHT)] {
        path(c, &path_pts, w, col);
    }
    gleam(c, (x, 8), 4);
}

fn paint_stroke(c: &mut Image, t: f32) {
    let end = out(ramp(t, 0.07, 0.605));
    let palette = [
        0xff305c, 0xff6133, 0xffb129, 0xfcdf61, 0x2ee690, 0x0fa9e8, 0x6263ff, 0x975ce8, 0xf848d5,
    ];
    let route = |u: f32| {
        (
            97 + round(225. * u),
            59 - round(31. * arc(u) + 10. * u + 8. * (u * 7. - 1.).sin()),
        )
    };
    for i in 0..63 {
        let v = i % 9;
        let j = i / 9;
        let tint = mix(
            palette[v],
            if j % 2 == 0 { 0x310b53 } else { 0xfff1bd },
            (i * 19 % 113) as i32,
        );
        let pts: [Pt; 47] = std::array::from_fn(|p| {
            let u = end * (1. - p as f32 * 0.021 * (0.6 + 0.0047 * (i * 47 % 100) as f32));
            let (x, y) = route(u);
            let noise = round((i as f32 + u * 11. + t * 8.).cos() * 3.);
            (x, y + round((v as f32 - 4.) * (1.1 + 2.9 * arc(u))) + noise)
        });
        ribbon(c, &pts, if j == 0 { 6 } else { 2 }, tint);
        c.rect(pts[46].0 - (i * 9 % 31) as i32, pts[46].1 - 5, 3, 1, tint);
    }
    let (x, y) = route(end);
    for i in 0..40 {
        let spread = 31. * (t * 2.3 + i as f32 * 0.241).fract();
        let b = polar((x, y), i as f32 * 2.33, spread);
        let r = if i % 5 == 0 { 2 } else { 1 };
        c.oval(b.0, b.1, r, r, palette[i % 9]);
    }
    for (d, w, col) in [
        (0, 12, 0x290e37),
        (0, 9, 0x792129),
        (-1, 4, 0xcd4a21),
        (-3, 1, 0xffd373),
    ] {
        line(c, (x + 11, y - 11 + d), (x + 66, y - 45 + d), w, col);
    }
    for n in [12, 15, 18, 51, 54] {
        let b = y - 3 - n * 2 / 3;
        line(c, (x + n - 2, b - 4), (x + n + 3, b + 4), 2, GOLD);
    }
    facet(
        c,
        &[
            (x - 8, y + 5),
            (x, y - 10),
            (x + 10, y - 14),
            (x + 17, y - 5),
            (x + 11, y + 3),
        ],
        0x1c1036,
    );
    ribbon(
        c,
        &[(x + 11, y - 9), (x + 1, y - 6), (x - 8, y + 5)],
        6,
        0xe3a6b4,
    );
    gleam(c, (x - 3, y), 6);
}

fn maze(c: &mut Image, t: f32) {
    let grid = [
        "1110110101111",
        "1010010110001",
        "1011010001101",
        "1001011101001",
        "1100000101011",
        "1001110100001",
        "1111010110111",
    ];
    let project = |x: i32, y: i32| (164 + x * 14 - y * 6, 57 + x * 2 - y * 7);
    for j in (0..7).rev() {
        for i in 0..13 {
            let (x, y) = project(i, j);
            let h = if grid[j as usize].as_bytes()[i as usize] == b'1' {
                round(6. * out(ramp(t, 0.02 + i as f32 * 0.015, 0.19 + i as f32 * 0.016)))
            } else {
                0
            };
            let light = (i - j * 2 + 19) % 7;
            let front = if light % 2 == 0 { 0x522085 } else { 0x381363 };
            facet(
                c,
                &[(x, y - h), (x + 14, y - h + 2), (x + 14, y + 9), (x, y + 7)],
                front,
            );
            facet(
                c,
                &[
                    (x + 14, y - h + 2),
                    (x + 8, y - h - 5),
                    (x + 8, y + 2),
                    (x + 14, y + 9),
                ],
                0x161737,
            );
            let top = [
                (x, y - h),
                (x + 14, y - h + 2),
                (x + 8, y - h - 5),
                (x - 6, y - h - 7),
                (x, y - h),
            ];
            facet(c, &top, if h > 0 { 0x9a61db } else { 0x17234b });
            path(c, &top, 1, if h > 0 { 0x61deff } else { 0x5346c5 });
            if light == 2 && h > 0 {
                c.rect(x + 2, y - h + 4, 8, 1, 0xfd4acf);
            }
        }
    }
    let route = [
        (2, 6),
        (2, 5),
        (3, 5),
        (3, 4),
        (5, 4),
        (5, 3),
        (6, 3),
        (6, 1),
        (9, 1),
        (9, 0),
    ];
    for (i, pair) in route.windows(2).enumerate() {
        let pos = |p: Pt| {
            let (x, y) = project(p.0, p.1);
            (x + 4, y - 6)
        };
        let u = ramp(t * 17., i as f32, i as f32 + 1.);
        if u <= 0. {
            break;
        }
        let b = lerp(pos(pair[0]), pos(pair[1]), u);
        ray(c, pos(pair[0]), b, 1, 0xff5093);
        if u < 1. || i == 8 {
            gleam(c, b, 5);
        }
    }
    let portal = (303, 26);
    for i in 0..4 {
        let a = t * 3. + i as f32 * FRAC_PI_2;
        let b = polar(portal, a, 17.);
        shard(c, polar(portal, a + 1.3, 17.), b, 3, 0x13e5ff);
    }
    gleam(c, portal, 7);
}

fn brocade(c: &mut Image, t: f32) {
    // Brocade in perspective. Cross the weft above and below the golden warp.
    for x in 99..373 {
        let u = (x - 99) as f32 / 274.;
        let z = 6. * u + t * 4.;
        let h = round((6. + 15. * arc(u)) * (z.cos() * 0.31 + 0.77));
        let y = 38 + round(11. * z.sin() - 8. * (z * 1.82).cos());
        for j in -h..=h {
            let dx = (x + round(86. * t)) % 40 - 20;
            let v = j * 18 / h;
            let dist = (v.abs() + dx.abs()) % 20;
            let motif = match dist {
                0 | 1 | 2 | 18 | 19 => GOLD,
                5 | 15 => 0xfcdcdf,
                7..=11 if (x + j) % 4 < 2 => 0xff4a91,
                _ if (x + j) % 2 == 0 => 0xb51069,
                _ => 0x92248e,
            };
            let color = if j.abs() == h {
                GOLD
            } else {
                mix(motif, 0x14094a, round((1. - z.sin()) * 64.))
            };
            c.rect(x, y + j, 1, 1, color);
        }
    }
    for d in [-1, 1] {
        for i in 0..4 {
            let route = |p: f32| {
                (
                    96 + round(291. * p),
                    39 + d * round(
                        (20. + i as f32 * 2.) * (p * 9. + t * 10. + i as f32 * 0.12).sin(),
                    ),
                )
            };
            stroke(c, route, 1, if i == 0 { LIGHT } else { 0x30deef });
        }
    }
    let center = (230 + round(18. * (t * 9.).sin()), 32);
    for i in 0..8 {
        let angle = i as f32 * TAU / 8. + t * 2.;
        shard(c, center, polar(center, angle, 25.), 6, 0x9d165e);
        shard(c, center, polar(center, angle, 20.), 4, 0xffb130);
    }
    gleam(c, center, 9);
}

fn dance(c: &mut Image, t: f32) {
    for i in 0..4 {
        let height = 20. + i as f32 * 2.;
        let stream = |u: f32| {
            let a = u * 9. + t * 9. + i as f32 * 1.24;
            (
                236 + round((u - 0.5) * 210. + 16. * a.cos()),
                37 + round(height * a.sin()),
            )
        };
        let trail: [Pt; 75] = std::array::from_fn(|j| stream(j as f32 / 74.));
        for (j, pair) in trail.windows(2).enumerate() {
            let wide = round((j as f32 * 0.13 + t * 5.).sin().abs() * 5.) + 1;
            line(
                c,
                pair[0],
                pair[1],
                wide,
                [0x844def, 0x23cfda, 0xff4282, 0xffaf32][i],
            );
            line(c, pair[0], pair[1], 1, 0xffdbef);
        }
    }
    let x = 237 + round(14. * (t * 6.).sin());
    let y = 31 - round(6. * (t * 14.).sin());
    for i in 0..8 {
        let f = i as f32 / 7.;
        let k = round((f - 0.5) * 69.);
        let tip = (
            x + k,
            y + 29 - k.abs() / 3 + round(4. * (t * 17. + f * 8.).sin()),
        );
        let skirt = [
            (x - 3, y),
            (x + k - 9, tip.1 - 3),
            tip,
            (x + k + 13, tip.1 - 4),
            (x + 3, y),
        ];
        facet(c, &skirt, if i % 2 == 0 { 0x98258b } else { 0xff4e90 });
        path(c, &skirt[1..4], 2, 0xffcf68);
    }
    let arm = (x - 17, y - 10 + round(6. * (t * 13.).sin()));
    let other = (x + 14, y - 17);
    line(c, (x, y + 5), (x - 6, y + 32), 4, 0x2a1647);
    line(c, (x - 6, y + 32), (x - 11, y + 37), 2, GOLD);
    for tip in [arm, other] {
        let wrist = (tip.0 * 2 - x, tip.1 - 6);
        ribbon(c, &[(x, y - 4), tip, wrist], 8, 0xffb7bc);
        ribbon(c, &[(x, y - 4), tip, wrist], 4, 0x712171);
    }
    facet(
        c,
        &[
            (x - 7, y - 9),
            (x + 7, y - 8),
            (x + 3, y + 6),
            (x - 4, y + 6),
        ],
        0x2b163d,
    );
    c.rect(x - 5, y + 2, 10, 3, GOLD);
    c.oval(x, y - 13, 5, 6, 0xffb784);
    c.oval(x + 2, y - 16, 6, 5, 0x231538);
    c.oval(x + 6, y - 20, 3, 4, 0x25183b);
    ribbon(
        c,
        &[(x + 5, y - 15), (x + 16, y - 13), (x + 28, y - 17)],
        5,
        0x20133f,
    );
    gleam(c, (x + 5, y - 19), 3);
}
