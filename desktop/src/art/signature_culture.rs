//! Motorsport, football, climbing, culinary arts and rescue.
use super::*;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    match role {
        43 => overtake(c, t),
        44 => goal(c, t),
        45 => summit(c, t),
        46 => banquet(c, t),
        47 => deluge(c, t),
        _ => unreachable!(),
    }
}

fn overtake(c: &mut Image, t: f32) {
    let u = ramp(t, 0.04, 0.79);
    let x = 73 + round(365. * u);
    let y = 50 - round(13. * arc(u));
    let pos = |(a, b): Pt| (x + a, y + b + a / 16);
    let hull = |c: &mut Image, v: &[Pt], col| {
        facet(c, &v.iter().copied().map(pos).collect::<Vec<_>>(), col)
    };
    // Short parallel highlights on the banked track recede into a vanishing point.
    for i in 0..16 {
        let u = (t * 2. + i as f32 * 0.171).fract();
        let a = 125 + round(258. * u);
        let b = 53 + i % 4 * 4 + (a - 240) / 11;
        line(
            c,
            (a - 38, b - 3),
            (a, b),
            if i % 4 == 0 { 2 } else { 1 },
            [0x6730aa, 0x955cff, 0x333275, 0x253064][i as usize % 4],
        );
    }
    for i in 0..9 {
        let h = (i - 4) * 4;
        let dx = round(12. * (i as f32 + 61. * t).cos());
        ribbon(
            c,
            &[
                pos((-25, h)),
                pos((-95, h + 4)),
                pos((-143 + dx, h + 3)),
                pos((-181 + dx, h - 10)),
            ],
            if i % 3 == 0 { 5 } else { 2 },
            [0x6a41fa, 0x00caff, 0xff245d, 0xff9a33][i as usize % 4],
        );
    }
    bolt(c, pos((-175, 1)), pos((-53, -4)), t * 25., CYAN);
    hull(
        c,
        &[
            (-84, -16),
            (-41, -12),
            (-28, -26),
            (-18, -26),
            (-6, -8),
            (21, -8),
            (73, 3),
            (83, 17),
            (-65, 17),
        ],
        0x141025,
    );
    hull(
        c,
        &[(-82, -26), (-55, -26), (-48, -8), (-74, -10)],
        0x971139,
    );
    hull(
        c,
        &[(-85, -27), (-53, -27), (-39, -22), (-75, -22)],
        0xff2f4b,
    );
    line(c, pos((-84, -27)), pos((-49, -27)), 2, 0xffc652);
    hull(
        c,
        &[
            (-47, -9),
            (-26, -25),
            (-20, -25),
            (-8, -9),
            (24, -7),
            (74, 4),
            (85, 14),
            (6, 14),
            (-46, 10),
        ],
        0xee1637,
    );
    hull(c, &[(-33, -6), (9, -6), (-14, 8), (-44, 9)], 0x801449);
    hull(
        c,
        &[
            (-41, -10),
            (-26, -24),
            (-18, -23),
            (-25, -14),
            (1, -11),
            (-22, -11),
        ],
        0xff773b,
    );
    hull(c, &[(-37, 5), (-21, -5), (5, -5), (-14, 1)], 0xffbe55);
    hull(
        c,
        &[(-34, 13), (-7, 8), (14, -3), (48, 3), (9, 2), (-4, 14)],
        0xfafffd,
    );
    hull(c, &[(5, 13), (26, 5), (56, 4), (76, 12)], 0xa90847);
    hull(c, &[(54, 11), (84, 8), (91, 16), (56, 16)], 0x0a1636);
    line(c, pos((68, 12)), pos((88, 11)), 2, 0xff4858);
    // Tinted canopy, helmet and crash hoop.
    hull(c, &[(-17, -10), (-9, -20), (7, -20), (23, -7)], 0x122242);
    hull(c, &[(-8, -19), (6, -18), (14, -11), (-3, -12)], 0x2685fc);
    path(
        c,
        &[
            pos((-15, -10)),
            pos((-8, -19)),
            pos((6, -18)),
            pos((18, -9)),
        ],
        2,
        CYAN,
    );
    line(c, pos((17, -8)), pos((67, 2)), 2, 0xffdf90);
    line(c, pos((-37, 16)), pos((41, 16)), 2, 0x1ce4fd);
    for (d, r) in [(-54, 19), (48, 16)] {
        let wheel = pos((d, 5));
        disc(c, wheel, r, 0x121024);
        for (offset, col) in [(1, 0x55315e), (4, 0xf5415b), (7, 0x6d5c9b)] {
            ring(c, wheel, r - offset, r - offset, 1, col);
        }
        for i in 0..6 {
            let a = i as f32 * TAU / 6. + 64. * t;
            ribbon(
                c,
                &[
                    polar(wheel, a, (r - 6) as f32),
                    polar(wheel, a + 0.42, 5.),
                    wheel,
                ],
                3,
                0x8895fa,
            );
        }
        c.oval(wheel.0, wheel.1, 4, 4, 0x0b59bd);
        c.oval(wheel.0, wheel.1, 2, 2, PALE);
        stroke(
            c,
            |q| polar(wheel, -PI + 2.4 * q, (r - 2) as f32),
            2,
            0xff8952,
        );
    }
    gleam(c, pos((75, 6)), 6);
}

fn goal(c: &mut Image, t: f32) {
    let u = out(ramp(t, 0.03, 0.56));
    let hit = arc(ramp(t, 0.4, 0.73));
    let flow = |s: f32| (125 + round(168. * s), 66 - round(32. * arc(s) + 23. * s));
    let (x, y) = flow(u);
    let ball = (x + round(16. * hit), y);
    // The mesh bows out where the spinning ball stretches it.
    let net = |i: i32, j: i32| {
        let f = (1. - (i - 4).abs() as f32 / 5.).max(0.) * (1. - (j - 4).abs() as f32 / 5.).max(0.);
        (
            277 + i * 9 - j * 3 + round(f * hit * 28.),
            10 + j * 8 + i / 2 + round(f * hit * 4.),
        )
    };
    for i in 0..=9 {
        for j in 0..=8 {
            if i < 9 {
                line(c, net(i, j), net(i + 1, j), 1, 0x429090);
            }
            if j < 8 {
                line(c, net(i, j), net(i, j + 1), 1, 0x6bbea3);
            }
        }
    }
    for (w, col) in [(5, 0x205358), (3, 0x7bffcf), (1, SNOW)] {
        path(c, &[net(0, 8), net(0, 0), net(9, 0), net(9, 8)], w, col);
    }
    for i in -5i32..=5 {
        let track = |s: f32| {
            let f = s * u;
            let (x, y) = flow(f);
            (
                x + round(s * hit * 16.),
                y + round((i as f32 * 3. + (f * 8. + t * 20.).sin() * 4.) * arc(s)),
            )
        };
        stroke(
            c,
            track,
            if i.abs() < 2 { 7 } else { 2 },
            [0x22e994, 0x3a9b7c, 0xc4ff38, 0x178175, 0x01d1cb, 0x64fecc][i.unsigned_abs() as usize],
        );
    }
    for i in 0..13 {
        let a = i as f32 * 2.4 + t;
        let b = polar(ball, a, 31. + (i % 4) as f32 * 5.);
        ribbon(
            c,
            &[polar(ball, a, 21.), b],
            3,
            if i % 2 == 0 { 0xaaff38 } else { CYAN },
        );
    }
    let r = round(15. + arc(u) * 10. + hit * 5.);
    disc(c, ball, r + 2, 0x7fff56);
    let (x, y) = ball;
    c.oval(x, y, r, r, 0x4096a1);
    c.oval(x - 2, y - 2, r - 2, r - 2, 0x92dcdf);
    c.oval(x - 4, y - 5, r - 5, r - 5, 0xfffdeb);
    let flat = (x - 3, y - 2);
    let poly = |p: Pt, r: f32, a: f32| -> [Pt; 5] {
        std::array::from_fn(|i| polar(p, a + TAU * i as f32 / 5., r))
    };
    for i in 0..5 {
        let a = t * 11. + i as f32 * TAU / 5.;
        let b = polar(ball, a, r as f32 * 0.79);
        line(c, flat, b, 1, INK);
        facet(c, &poly(b, r as f32 * 0.26, a + PI), 0x15233b);
        line(
            c,
            polar(b, a + 1.1, 4.),
            polar(ball, a + 0.62, r as f32 * 0.78),
            1,
            0x366374,
        );
    }
    facet(c, &poly(flat, r as f32 * 0.41, t * 11.), 0x192841);
    gleam(c, (x - r * 2 / 3, y - r * 2 / 3), 5);
}

fn summit(c: &mut Image, t: f32) {
    let rise = round(16. * (1. - out(ramp(t, 0.01, 0.36))));
    for i in (0..=21).rev() {
        let r = round(((21 * 21 - i * i) as f32).sqrt());
        for d in [-1, 1] {
            line(
                c,
                (265 - r, 29 + d * i + rise),
                (265 + r, 29 + d * i + rise),
                1,
                mix(0xffebaa, 0xfb3a76, (21 + d * i) * 6),
            );
        }
    }
    for (i, (x, y, w)) in [
        (299, 28, 58),
        (166, 25, 65),
        (205, 19, 45),
        (277, 34, 44),
        (239, 22, 72),
        (189, 40, 53),
        (316, 44, 56),
    ]
    .into_iter()
    .enumerate()
    {
        let h = 82 - y;
        let y = y + rise;
        let pt = |a: i32, b: i32| (x + a * w / 100, y + b * h / 100);
        let fill = |c: &mut Image, pts: &[Pt], col| {
            facet(
                c,
                &pts.iter().map(|&(a, b)| pt(a, b)).collect::<Vec<_>>(),
                col,
            )
        };
        let light = if i < 4 { 0x6797ce } else { 0xe8ffff };
        let shadow = if i < 4 { 0x2b3d7e } else { 0x142463 };
        fill(
            c,
            &[
                (-100, 100),
                (-53, 55),
                (-40, 51),
                (0, 0),
                (20, 25),
                (34, 33),
                (62, 68),
                (78, 72),
                (112, 100),
            ],
            shadow,
        );
        fill(
            c,
            &[(0, 0), (-19, 71), (2, 51), (-9, 92), (47, 96), (12, 53)],
            0x2254ac,
        );
        fill(
            c,
            &[
                (0, 0),
                (-49, 63),
                (-34, 53),
                (-75, 100),
                (-24, 66),
                (-28, 75),
            ],
            0x327bd1,
        );
        fill(
            c,
            &[
                (0, 0),
                (-13, 33),
                (-9, 25),
                (-5, 42),
                (2, 27),
                (19, 46),
                (12, 24),
                (34, 43),
                (20, 24),
            ],
            0x85c5ef,
        );
        fill(
            c,
            &[
                (0, 0),
                (-40, 51),
                (-28, 42),
                (-35, 62),
                (-11, 25),
                (-16, 42),
                (-2, 18),
                (3, 26),
            ],
            light,
        );
        fill(
            c,
            &[(0, 0), (13, 23), (36, 40), (53, 58), (32, 30), (21, 24)],
            0xffba85,
        );
        ribbon(c, &[pt(-32, 46), pt(-51, 57), pt(-95, 95)], 2, 0x7babe3);
    }
    let route = [
        (135, 77),
        (184, 64),
        (216, 59),
        (205, 51),
        (228, 41),
        (239, 22),
    ];
    for (i, w) in route.windows(2).enumerate() {
        let u = (t * 14. - i as f32).clamp(0., 1.);
        if u <= 0. {
            break;
        }
        let b = lerp(w[0], w[1], u);
        line(c, w[0], b, 2, 0xf56824);
        line(c, w[0], b, 1, GOLD);
        star(c, b, if u < 1. { 6 } else { 3 }, LIGHT);
    }
    let flag = out(ramp(t, 0.31, 0.47));
    let y = 22 - round(flag * 20.);
    line(c, (239, 24), (239, y), 3, INK);
    line(c, (239, 24), (239, y), 1, GOLD);
    for i in 0..round(49. * flag) {
        let d = round(2.5 * (t * 14. - i as f32 * 0.15).sin());
        let h = 13 - (i - 30).max(0) / 2;
        let x = 239 - i;
        c.rect(x, y + 1 + d, 1, h, mix(0xf5242e, 0x8f1141, 90 - d * 44));
        c.rect(x, y + 1 + d, 1, 2, 0xff713a);
        c.rect(x, y + h + d, 1, 1, 0xffab51);
    }
    if flag > 0.6 {
        gleam(c, (228, y + 9), 4);
    }
    for i in 0..12 {
        let x = 95 + (round(t * 92.) + i * 73) % 249;
        let y = 45 + (i * 11) % 39;
        ribbon(c, &[(x, y), (x + 18, y - 3), (x + 54, y - 3)], 2, 0x6e95c4);
    }
}

fn fire(c: &mut Image, p: Pt, h: i32, t: f32) {
    if h <= 0 {
        return;
    }
    for i in -6i32..=6 {
        let x = p.0 + i * 8;
        let v = t * 21. + i as f32 * 2.72;
        let heat = h - round((i.abs() * 3) as f32 + v.cos() * 11.);
        for (col, w, f) in [
            (0xc30e29, 19, 1.),
            (0xff4e13, 14, 0.9),
            (0xffae00, 9, 0.67),
            (0xfff582, 5, 0.43),
        ] {
            let route: [Pt; 10] = std::array::from_fn(|k| {
                let u = k as f32 / 9.;
                (
                    x + round((u * 9. + v).sin() * 5. + u * 12.),
                    p.1 - round(f * u * heat as f32),
                )
            });
            ribbon(c, &route, w, col);
        }
    }
}

fn banquet(c: &mut Image, t: f32) {
    let y = 48 + round(5. * (t * 15.).cos());
    fire(c, (243, y + 25), 54, t);
    let a = (130, y - 21);
    let b = (201, y + 6);
    line(c, a, b, 11, INK);
    line(c, a, b, 7, BRONZE);
    line(c, (131, y - 24), (186, y - 3), 2, 0xffb253);
    for i in 0..3 {
        line(
            c,
            (175 + i * 5, y - 8 + i * 2),
            (172 + i * 5, y + 1 + i * 2),
            3,
            GOLD,
        );
    }
    for j in 0..25 {
        let w = round(57. * (1. - (j as f32 / 25.).powi(2)).sqrt());
        let col = mix(0x12112c, 0x55547a, j * 8);
        line(c, (236 - w, y + j), (236 + w, y + j), 1, col);
        c.rect(236 - w + 1, y + j, 4, 1, 0xe55f32);
        c.rect(236 + w - 4, y + j, 4, 1, 0xfdb04d);
    }
    c.oval(236, y, 57, 9, 0xffc86a);
    c.oval(236, y, 55, 7, 0x5f2030);
    c.oval(238, y + 3, 46, 4, 0xff6724);
    for i in 0..21 {
        let f = (t * 1.75 + i as f32 * 0.381).fract();
        let x = 184 + round(f * 102.);
        let y = y - round((18 + (i * 13) % 27) as f32 * arc(f));
        let a = f * 8. + i as f32;
        match i % 4 {
            0 => {
                disc(c, (x, y), 5, 0xe42e28);
                c.oval(x - 2, y - 2, 2, 1, 0xffc86b);
                leaf(c, (x + 1, y - 4), a, 4, GREEN);
            }
            1 => {
                for (w, col) in [(7, 0xb73b14), (4, 0xffed91)] {
                    stroke(c, |s| polar((x, y), a + s * 4.9, 5.), w, col);
                }
                for k in 0..3 {
                    let p = polar((x, y), a + k as f32 * 1.4, 5.);
                    c.rect(p.0, p.1, 2, 3, 0xff683e);
                }
            }
            2 => {
                shard(c, polar((x, y), a, 9.), polar((x, y), a, -9.), 5, 0x0b8248);
                leaf(c, (x, y), a, 8, 0x99ff42);
            }
            _ => {
                shard(c, polar((x, y), a, 7.), polar((x, y), a, -7.), 6, 0xf7861c);
                line(c, (x - 3, y - 2), (x + 3, y - 2), 2, 0xffed79);
            }
        }
    }
    for i in 0..4 {
        let trail: [Pt; 29] = std::array::from_fn(|k| {
            let a = k as f32 * 0.106 + 0.25 * i as f32 + t * 5.2;
            (
                238 + round(90. * a.cos()),
                y - 8 + round(26. * a.sin() - 19. * a.cos()),
            )
        });
        ribbon(
            c,
            &trail,
            7 - i,
            [0xe62810, 0xff881c, 0xffde54, 0xfffbb6][i as usize],
        );
    }
    gleam(c, (285, y + 2), 6);
}

fn deluge(c: &mut Image, t: f32) {
    let reach = out(ramp(t, 0.06, 0.64));
    fire(c, (313, 75), round(54. * (1. - ramp(t, 0.37, 0.62))), t);
    let route = |s: f32| (138 + round(181. * s), 80 - round(50. * arc(s) + 16. * s));
    let (x, y) = route(reach);
    for i in -6..=6 {
        let col = [
            0x1270b4, 0x34ffff, 0x9beeff, 0x1eabf7, 0x1887d3, 0x1c56ba, 0x153586,
        ][((i + 6) / 2) as usize];
        stroke(
            c,
            |u| {
                let f = u * reach;
                let (x, y) = route(f);
                (
                    x,
                    y + i * 3 + round((f * 13. - t * 11. + i as f32 * 0.24).sin() * 4.),
                )
            },
            6,
            col,
        );
    }
    for i in 0..16 {
        let u = (t * 2.1 + i as f32 * 0.529).fract();
        let (x, y) = route(u * reach);
        let d = round(12. * (t * 12. + i as f32 * 2.2).sin());
        let w = 3 + i % 6;
        let p = (x, y + d - 7);
        let trail: [Pt; 17] = std::array::from_fn(|j| {
            let a = j as f32 * 0.31;
            (
                p.0 + round((w as f32 + a) * a.cos()),
                p.1 + round((w as f32 + a) * a.sin()),
            )
        });
        ribbon(c, &trail, 4, if i % 3 == 1 { 0x118df4 } else { PALE });
        c.oval(x - 7, y + d - 19, 2, 2, CYAN);
    }
    let face = |c: &mut Image, pts: &[Pt], col| {
        facet(
            c,
            &pts.iter().map(|&(a, b)| (x + a, y + b)).collect::<Vec<_>>(),
            col,
        )
    };
    // Water gathers into a dragon's brow, whiskers and jaws before impact.
    face(
        c,
        &[
            (-49, -41),
            (-11, -26),
            (-14, -34),
            (8, -14),
            (25, -7),
            (23, 9),
            (4, 10),
            (-2, 15),
            (-14, 4),
            (-34, -13),
        ],
        0x0c367e,
    );
    face(
        c,
        &[
            (-49, -41),
            (-19, -26),
            (-20, -33),
            (8, -15),
            (24, -7),
            (10, -4),
            (-11, -14),
        ],
        0x5ddfff,
    );
    face(
        c,
        &[(-18, -8), (-4, -3), (3, 5), (22, 5), (18, 10), (-4, 13)],
        0x36cafb,
    );
    face(c, &[(-13, -9), (0, -4), (8, 2), (3, 9)], SNOW);
    face(c, &[(-15, -20), (4, -11), (-5, -10)], GOLD);
    ribbon(
        c,
        &[
            (x, y - 17),
            (x - 20, y - 32),
            (x - 36, y - 35),
            (x - 54, y - 54),
        ],
        6,
        PALE,
    );
    for i in 0..2 {
        stroke(
            c,
            |u| {
                (
                    x + 17 - round(67. * u),
                    y + 5 + i * 6 + round((u * 7. + t * 15.).sin() * 8.),
                )
            },
            2,
            0x9dffff,
        );
    }
    splash(c, (x + 12, y + 6), ramp(t, 0.32, 0.66), PALE, 27, 46.);
}
