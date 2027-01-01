//! Justice, diplomacy, planning, logistics, markets and innovation.
use super::*;

const MIDNIGHT: Color = 0x141333;
const GILT: Color = 0xf5ae4e;
const SHADE: Color = 0x8c462d;
const HALO: Color = 0xffe6a0;
const SILVER: Color = 0xc3d8ff;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    match role {
        37 => justice(c, t),
        38 => dove(c, t),
        39 => metropolis(c, t),
        40 => relay(c, t),
        41 => gold_tide(c, t),
        42 => revelation(c, t),
        _ => unreachable!(),
    }
}

fn flare(c: &mut Image, (x, y): Pt, r: i32, tone: Color) {
    if r < 1 {
        return;
    }
    line(c, (x - r * 2, y), (x + r * 2, y), 1, tone);
    line(c, (x, y - r), (x, y + r), 1, tone);
    star(c, (x, y), r * 2 / 3, SNOW);
}

fn trail<const N: usize>(path: impl Fn(f32) -> Pt) -> [Pt; N] {
    std::array::from_fn(|i| path(i as f32 / (N - 1) as f32))
}

fn jewel(c: &mut Image, (x, y): Pt, r: i32, light: Color, dark: Color) {
    let [a, b, d, e] = [
        (x, y - r * 3 / 2),
        (x + r, y),
        (x, y + r * 3 / 2),
        (x - r, y),
    ];
    let peak = (x - r / 3, y - 1);
    for (v, w, col) in [
        (a, b, light),
        (b, d, dark),
        (d, e, mix(light, dark, 130)),
        (e, a, SNOW),
    ] {
        facet(c, &[v, w, peak], col);
    }
    path(c, &[a, b, d, e, a], 1, HALO);
    c.rect(peak.0, peak.1, 2, 2, SNOW);
}

fn justice(c: &mut Image, t: f32) {
    let center = (236, 34);
    let settle = ease(ramp(t, 0.16, 0.61));
    let swing = round(12. * (t * 19.).sin() * (1. - settle));
    let reach = round(66. * out(ramp(t, 0., 0.29)));
    // A calibrated zodiac ring behind the fulcrum.
    for r in [27, 32, 34] {
        ring(
            c,
            center,
            r,
            r,
            1,
            if r == 32 { 0xd08c55 } else { 0x7a5284 },
        );
    }
    for j in 0..48 {
        let a = j as f32 * TAU / 48. + t * 0.6;
        let r = if j % 6 == 0 { 36. } else { 32. };
        line(
            c,
            polar(center, a, 29.),
            polar(center, a, r),
            1,
            if j % 6 == 0 { HALO } else { 0xbb7e64 },
        );
    }
    for d in [-1, 1] {
        let anchor = (236 + d * reach, 19 + d * swing);
        let (x, y) = anchor;
        // The beam rotates while the chains remain vertical under gravity.
        let pan = (x, y + 29);
        let col = if d < 0 { 0xb4dafa } else { 0xf4a6db };
        for k in [-1, 0, 1] {
            let last = (pan.0 + 21 * k, pan.1);
            line(c, anchor, last, 2, 0x723251);
            line(c, anchor, last, 1, HALO);
            for j in 1..7 {
                let (u, v) = lerp(anchor, last, j as f32 / 7.);
                c.rect(u - 1, v - 1, 3, 3, GILT);
                c.rect(u, v, 1, 1, 0x8c4861);
            }
        }
        let (u, v) = pan;
        // Layered crest behind each enamel bowl.
        for i in 0..6 {
            let y = v - 4 + i * 2;
            let a = (u + d * 16, y);
            let b = (u + d * (46 - i * 4), y - (7 - i) * 2);
            let tone = mix(col, 0x6e4dac, 32 * i);
            facet(
                c,
                &[
                    a,
                    (b.0 - d * 10, b.1 + 2),
                    b,
                    (b.0 - d * 5, b.1 + 6),
                    (u + d * 20, y + 3),
                ],
                tone,
            );
            line(c, a, b, 1, if i % 2 == 0 { HALO } else { col });
        }
        for (r, h, color) in [
            (26, 10, SHADE),
            (24, 8, GILT),
            (21, 7, 0x85457c),
            (18, 5, 0x382d6c),
        ] {
            c.oval(u, v, r, h, color);
        }
        c.oval(u, v - 2, 27, 4, 0xd18443);
        c.oval(u, v - 3, 26, 3, HALO);
        c.oval(u, v - 3, 23, 2, col);
        for j in -3..=3 {
            c.rect(u + j * 5, v + 3 - j * j / 4, 2, 2, HALO);
        }
        jewel(c, (u, v + 7), 5, col, 0x443687);
        let beam = trail::<32>(|f| {
            let a = lerp((236, 21), anchor, f);
            (a.0, a.1 - round(8. * arc(f)))
        });
        for (w, color) in [(6, 0x572b49), (4, 0xcd8444), (2, HALO)] {
            path(c, &beam, w, color);
        }
        for j in 0..3 {
            let end = (x + d * (11 - j * 2), y - 8 + j * 5);
            line(c, anchor, end, 3, GILT);
            line(c, anchor, end, 1, HALO);
        }
        jewel(c, anchor, 4, col, 0x573774);
        let k = (t * 3.2).fract();
        flare(c, lerp((x - 21, y + 29), anchor, k), 3, col);
    }
    for (width, tone) in [(5, SHADE), (4, GILT), (2, HALO), (1, 0x79405c)] {
        c.rect(236 - width, 9, 2 * width + 1, 47, tone);
    }
    for j in 0..4 {
        let a = 6 + j * 4;
        c.rect(236 - a, 52 + j * 3, 2 * a + 1, 4, SHADE);
        c.rect(236 - a, 52 + j * 3, 2 * a + 1, 1, HALO);
    }
    for (y, r) in [(9, 5), (21, 8), (53, 4)] {
        jewel(c, (236, y), r, 0x89d5ff, 0x49389f);
    }
    flare(c, (236, 21), round(8. * settle), HALO);
}

// Asymmetric rachis and paired vanes keep individual feathers legible as
// the wing stretches. The same anatomy is used for the falling feathers.
fn feather(c: &mut Image, root: Pt, tip: Pt, w: i32, lit: Color, shade: Color) {
    let a = ((tip.1 - root.1) as f32).atan2((tip.0 - root.0) as f32) + FRAC_PI_2;
    let a1 = polar(lerp(root, tip, 0.29), a, w as f32);
    let a2 = polar(lerp(root, tip, 0.7), a, 0.46 * w as f32);
    let b1 = polar(lerp(root, tip, 0.4), a, -0.88 * w as f32);
    let b2 = polar(lerp(root, tip, 0.74), a, -0.71 * w as f32);
    facet(c, &[root, a1, a2, tip], shade);
    facet(c, &[root, b1, b2, tip], lit);
    line(c, root, tip, 1, mix(lit, shade, 78));
    line(c, b2, tip, 1, lit);
}

fn dove(c: &mut Image, t: f32) {
    let fly = ease(ramp(t, 0.02, 0.83));
    let beat = (t * 17.5).sin();
    let x = 146 + round(174. * fly);
    let y = 44 - round(3. * beat);
    for j in 0..6 {
        let strip = trail::<42>(|u| {
            (
                x - round(u * 150.),
                y + round((u * 8. + j as f32 * 0.4 + t * 5.).sin() * u * 22.),
            )
        });
        ribbon(
            c,
            &strip,
            3,
            [0x7855a8, 0x806acb, 0xb89ade, 0xf3bfa6, 0x9bd5dd, 0xc98aa4][j],
        );
    }
    for j in 0..19 {
        let f = (t * 1.26 + j as f32 * 0.398).fract();
        let offset = (j * 53) % 142;
        let end = (
            x - offset - 16,
            round(16. + f * 49. + (t * 12. + j as f32).sin() * 8.),
        );
        feather(
            c,
            end,
            polar(end, f * 4. + j as f32, 11.),
            2,
            0xffefc9,
            0xa2beed,
        );
    }
    for j in 0..8 {
        let a = (x - 19, y + 6);
        let b = (x - 70 + j * 3, y + 8 + 3 * j);
        feather(c, a, b, 6, if j % 2 == 0 { SNOW } else { SILVER }, 0x766db1);
    }
    // Far wing fans out behind the neck.
    for i in 0..9 {
        let f = i as f32 / 8.;
        let tip = (
            x + 19 + round(32. * f),
            y - round((22. + 18. * beat) * (1. - 0.55 * f)),
        );
        feather(c, (x + 4, y - 3), tip, 6, 0xb9cbeb, 0x665b9f);
    }
    // Iridescent underside, curved breast and lifted neck.
    let hull = [
        (-41, 8),
        (-23, -2),
        (-8, -5),
        (7, -5),
        (17, -16),
        (33, -16),
        (31, -6),
        (27, 7),
        (17, 15),
        (6, 17),
        (-7, 16),
        (-25, 11),
    ]
    .map(|(u, v)| (x + u, y + v));
    facet(c, &hull, 0xb7bcf2);
    facet(
        c,
        &[
            (x - 37, y + 7),
            (x + 6, y - 4),
            (x + 20, y - 18),
            (x + 32, y - 14),
            (x + 26, y + 4),
            (x + 18, y + 11),
            (x + 3, y + 14),
        ],
        SNOW,
    );
    c.oval(x + 26, y - 15, 10, 9, 0xfce8d9);
    c.oval(x + 26, y - 17, 9, 7, 0xfff8ec);
    for j in 0..6 {
        let p = (x + 19 + j, y - 6 + j);
        line(c, p, (p.0 + 4, p.1 - 2), 1, 0x99cacc);
    }
    c.oval(x + 30, y - 16, 3, 3, 0xe6ab62);
    c.oval(x + 30, y - 16, 2, 2, MIDNIGHT);
    c.rect(x + 30, y - 17, 1, 1, SNOW);
    facet(
        c,
        &[(x + 35, y - 16), (x + 46, y - 12), (x + 35, y - 10)],
        0xffaf56,
    );
    line(c, (x + 36, y - 15), (x + 44, y - 12), 1, HALO);
    // Emerald olive branch.
    let tip = (x + 75, y - 4);
    line(c, (x + 40, y - 12), tip, 2, 0x438065);
    for i in 0..6 {
        let p = lerp((x + 41, y - 12), tip, (i + 1) as f32 / 7.);
        let q = (p.0 + 9, p.1 + if i % 2 == 0 { -7 } else { 8 });
        feather(c, p, q, 3, 0xb5f68b, 0x2ec988);
    }
    // Articulated shoulder, primaries and shorter coverts.
    for row in 0..3 {
        for j in (0..11).rev() {
            let u = j as f32 / 10.;
            let root = (x + 7 - round(17. * u), y + 1);
            let span = 1. - row as f32 * 0.24;
            let tip = (
                x - round(span * (13. + 54. * u)),
                y - round(span * ((9. + 26. * beat) * (1. - u * u * 0.51) + 6. * arc(u) - 13. * u)),
            );
            feather(
                c,
                root,
                tip,
                7 - row,
                if j % 3 == 0 { 0xffe3cf } else { 0xdde2ff },
                [0x727ac1, 0x8190c1, 0x9aabe2][row as usize],
            );
            line(c, lerp(root, tip, 0.59), tip, 1, 0xacaadb);
        }
    }
    c.oval(x + 7, y, 8, 5, 0xeeeefa);
    for j in 0..5 {
        let tip = (x - 15 + j * 3, y - 3 - j);
        feather(c, (x + 9, y + 2), tip, 4, 0xe2e6fe, 0x94a1c7);
    }
    for i in 0..7 {
        let px = x + 14 + i * 2;
        let py = y - 6 + i;
        c.rect(px, py, 2, 2, GILT);
    }
    jewel(c, (x + 23, y + 2), 3, 0x85ebce, 0x317eae);
    flare(c, (x + 23, y + 2), 4, HALO);
}

fn metropolis(c: &mut Image, t: f32) {
    // Three districts sit on an isometric plan. An express line sweeps
    // past the old town first, then lights the central tower and docks.
    let project = |u: i32, v: i32| (236 + u - v / 2, 45 + v / 2 + u / 9);
    let road = |u: i32, v: i32| project(u * 21, v * 23);
    let district = [road(-5, -1), road(5, -1), road(5, 2), road(-5, 2)];
    facet(c, &district, 0x151b3e);
    for j in -1..=2 {
        let a = road(-5, j);
        let b = road(5, j);
        line(c, a, b, 3, 0x30598b);
        line(c, a, b, 1, 0x8cbcff);
        for i in 0..9 {
            let f = (t * 0.63 + i as f32 * 0.17 + j as f32).rem_euclid(1.);
            let p = lerp(a, b, f);
            line(
                c,
                p,
                (p.0 + 6, p.1),
                1,
                if j % 2 == 0 { HALO } else { 0x68e8ed },
            );
        }
    }
    for i in -5..=5 {
        line(c, road(i, -1), road(i, 2), 1, 0x9278d3);
    }
    for j in -1..2 {
        for i in -5i32..5 {
            let (x, y) = project(i * 21 + 10, j * 23 + 12);
            let seed = (i + 7) * 111 + (j + 3) * 77 + (i * j + 8) * 29;
            let tower = i == 0 && j == 0;
            let rise = out(ramp(
                t,
                0.016 * (i + 6) as f32 + 0.03 * (j + 1) as f32,
                0.34 + 0.013 * (i + 4) as f32,
            ));
            if rise < 0.05 {
                continue;
            }
            let h = round(rise * if tower { 40. } else { (6 + seed % 18) as f32 });
            if (seed % 7 == 0 || (j == 1 && i.abs() == 2)) && !tower {
                for n in 0..3 {
                    let a = x - 5 + n * 4;
                    c.oval(a, y + 2, 5, 2, 0x152032);
                    c.rect(a, y - 4, 1, 6, 0x896476);
                    c.oval(a, y - 5, 4, 4, 0x136a69);
                    c.oval(a - 1, y - 6, 3, 2, 0x4abf99);
                }
                continue;
            }
            let light = [0x76cdf5, 0xf7aa85, 0x9599ff, 0x5dbdfc][seed as usize % 4];
            let deck = [(x - 9, y), (x - 4, y - 5), (x + 9, y - 3), (x + 4, y + 3)];
            let roof = deck.map(|(x, y)| (x, y - h));
            for k in [0, 3, 2] {
                let m = (k + 1) % 4;
                facet(
                    c,
                    &[roof[k], deck[k], deck[m], roof[m]],
                    if k == 3 { 0x334770 } else { 0x1a234d },
                );
                line(c, deck[k], roof[k], 1, mix(light, 0x192644, 130));
            }
            for n in 1..h / 3 {
                for w in 0..4 {
                    if (n + w + seed) % 4 == 0 {
                        continue;
                    }
                    let lit = if (n * 7 + w * 11 + seed) % 3 == 0 {
                        HALO
                    } else {
                        light
                    };
                    let lit = mix(
                        0x243653,
                        lit,
                        round(
                            255. * ramp(
                                t,
                                0.1 + 0.03 * (i + 5) as f32,
                                0.24 + 0.03 * (i + 5) as f32,
                            ),
                        ),
                    );
                    c.rect(x - 7 + w * 3, y - 3 * n + w / 2, 2, 1, lit);
                    if w % 2 == 0 {
                        c.rect(x + 5 + w, y - 3 * n + 1 - w / 2, 1, 1, lit);
                    }
                }
            }
            facet(c, &roof, mix(light, 0x302658, 97));
            line(c, roof[0], roof[3], 1, light);
            if tower {
                for k in [-6, 0, 6] {
                    c.rect(x + k, y - h, 1, h, 0x79e7ff);
                }
                c.rect(x - 4, y - h - 5, 8, 5, 0x292a55);
                c.rect(x, y - h - 10, 1, 11, SILVER);
                flare(c, (x, y - h - 10), 4, HALO);
            } else if seed % 3 == 0 {
                c.rect(x - 3, y - h - 4, 6, 3, 0x22335d);
                c.rect(x - 2, y - h - 6, 4, 3, 0x6976a0);
                c.rect(x, y - h - 8, 1, 4, 0xff9b69);
            } else {
                c.rect(x - 3, y - h - 3, 5, 2, 0x477598);
            }
        }
    }
    for (layer, tone) in [(0, 0xe28c5d), (3, 0x55daff)] {
        let route = |f: f32| {
            (
                109 + round(f * 250.),
                63 + round((f * PI * 2.5).sin() * 7.) + layer,
            )
        };
        path(c, &trail::<36>(route), 2, 0x36233d);
        path(c, &trail::<36>(route), 1, tone);
        let f = (t * 1.65 + layer as f32 * 0.23).fract();
        ribbon(c, &trail::<25>(|u| route((f - u * 0.25).max(0.))), 3, tone);
        flare(c, route(f), 4, HALO);
    }
}

fn parcel(c: &mut Image, (x, y): Pt, r: i32, t: f32) {
    // Brass corner guards, packing straps, a wax seal and a tracking light.
    let s = r / 2;
    let top = [(x - r, y - s), (x, y - r), (x + r, y - s), (x, y)];
    let lower = top.map(|(x, y)| (x, y + r));
    for (j, col) in [(3, 0xad5b38), (2, 0x744354)] {
        let k = (j + 1) % 4;
        facet(c, &[top[j], top[k], lower[k], lower[j]], col);
        for f in [0.12, 0.31, 0.65, 0.82] {
            let a = lerp(top[j], top[k], f);
            line(c, a, (a.0, a.1 + r), 1, 0xd28946);
        }
        let a = lerp(top[j], top[k], 0.5);
        line(c, a, (a.0, a.1 + r), 3, HALO);
        line(c, lower[j], lower[k], 1, GILT);
    }
    facet(c, &top, 0xf8a252);
    for j in 0..2 {
        let mid = |i| lerp(top[i], top[(i + 1) % 4], 0.5);
        line(c, mid(j), mid(j + 2), 2, HALO);
    }
    path(c, &[top[0], top[3], top[2]], 1, 0xffcf77);
    if r > 9 {
        jewel(c, (x, y + 4), 4, 0x52ffc9, 0x3976cb);
        for d in [-1, 1] {
            let lift = round((t * 26.).sin() * 3.);
            for i in 0..4 {
                let a = (x + d * (r - 1), y - s + i * 2);
                let b = (x + d * (r + 18 - 3 * i), y - s - 9 + 5 * i + lift);
                feather(
                    c,
                    a,
                    b,
                    3,
                    [0xdafaff, 0x95dfff, 0x62e8e2, 0x47acdb][i as usize],
                    0x40579b,
                );
            }
        }
    }
}

fn relay(c: &mut Image, t: f32) {
    // A rotating meridian grid, with long-haul arcs and floating depots.
    let center = (236, 67);
    c.oval(236, 71, 122, 58, 0x17264f);
    for r in [57, 58, 60] {
        ring(
            c,
            center,
            122,
            r,
            1,
            if r == 57 { 0x8fddea } else { 0x425389 },
        );
    }
    for i in 0..12 {
        let q = (t * 0.34 + i as f32 / 12.).fract() * 2. - 1.;
        let pts = trail::<25>(|u| {
            let a = u * FRAC_PI_2;
            (236 + round(122. * q * a.sin()), 67 - round(56. * a.cos()))
        });
        path(c, &pts, 1, 0x275188);
    }
    for j in 0..7 {
        let f = j as f32 / 7.;
        ring(
            c,
            (236, 67 - round(51. * f)),
            round(120. * (1. - f * f).sqrt()),
            6,
            1,
            0x2b5d90,
        );
    }
    for i in 0..145 {
        let x = ((i * 791) % 211) - 105;
        let y = 22 + i * 73 % 43;
        if x * x + 3 * (y - 65) * (y - 65) < 10500 && (x + 2 * y) % 7 < 3 {
            c.rect(
                236 + x,
                y,
                2,
                1,
                if i % 3 == 0 { 0x38cecc } else { 0x497eb3 },
            );
        }
    }
    let route = |i: usize, f: f32| {
        let stops = [(130, 54), (182, 42), (237, 56), (291, 39), (342, 52)];
        let p = lerp(stops[i], stops[i + 1], f);
        (p.0, p.1 - round(24. * arc(f)))
    };
    for i in 0..=4 {
        let (x, y) = if i == 4 { route(3, 1.) } else { route(i, 0.) };
        for layer in 0..3 {
            let r = 13 - 3 * layer;
            let z = y + 9 - 3 * layer;
            c.oval(x, z, r, 4, MIDNIGHT);
            ring(
                c,
                (x, z),
                r,
                3,
                1,
                [0x566bdb, 0x66caff, 0x97fff6][layer as usize],
            );
        }
        flare(c, (x, y), 4, 0x97fff6);
        if i == 4 {
            continue;
        }
        let arc = trail::<32>(|q| route(i, q));
        path(c, &arc, 3, 0x3d499b);
        path(c, &arc, 1, 0x96b9ff);
        let pulse = (4. * t + i as f32 * 0.1).fract();
        ribbon(c, &trail::<26>(|q| route(i, pulse * (1. - q))), 3, 0x36f2e8);
        if i % 3 == 0 {
            parcel(c, route(i, pulse), 6, t);
        }
    }
    let hop = 4. * ramp(t, 0.025, 0.74);
    let i = (hop as usize).min(3);
    let q = hop - i as f32;
    let (x, y) = route(i, q);
    parcel(c, (x, y - 6), 13, t);
    flare(c, (x - 7, y - 16), 4, HALO);
}

fn coin(c: &mut Image, (x, y): Pt, r: i32, a: f32, brightness: i32) {
    let w = round(a.cos().abs() * r as f32).max(1);
    let deep = |tone| mix(0x662645, tone, brightness);
    for (z, rx, ry, tint) in [
        (2, w + 1, r + 1, 0x5f2343),
        (1, w + 1, r + 1, 0xb8572c),
        (0, w, r, 0xffcb46),
        (0, w - 2, r - 2, 0xb75e2c),
        (0, w - 3, r - 3, 0xf29e32),
    ] {
        if rx > 0 && ry > 0 {
            c.oval(x + z, y, rx, ry, deep(tint));
        }
    }
    if w < 3 {
        return;
    }
    if r > 13 {
        for j in -r + 3..=r - 3 {
            let half =
                round((w - 3) as f32 * (1. - (j as f32 / (r - 2) as f32).powi(2)).max(0.).sqrt());
            let tone = (j as f32 * 0.12 + a * 2.3).sin();
            c.rect(
                x - half,
                y + j,
                2 * half + 1,
                1,
                mix(0xae522f, 0xfed459, round(116. + 72. * tone)),
            );
        }
        for quarter in 0..4 {
            let angle = FRAC_PI_2 * quarter as f32;
            let map = |u: i32, v: i32| {
                let off = polar((0, 0), angle, u as f32);
                let pos = polar(off, angle + FRAC_PI_2, v as f32);
                (x + pos.0 * w / 25, y + pos.1 * r / 25)
            };
            for side in [-1, 1] {
                let motif = [
                    map(10, side * 2),
                    map(10, side * 8),
                    map(13, side * 8),
                    map(13, side * 4),
                    map(16, side * 4),
                    map(16, 0),
                ];
                path(c, &motif, 2, SHADE);
                path(c, &motif, 1, HALO);
            }
        }
    }
    let p = |f: f32, k: f32| {
        (
            x + round(w as f32 * k * f.cos()),
            y + round(r as f32 * k * f.sin()),
        )
    };
    for j in 0..r {
        let f = j as f32 * TAU / r as f32;
        line(c, p(f, 0.76), p(f, 0.86), 1, deep(0xffde79));
    }
    let gleam = trail::<14>(|u| p(a * 0.37 + u * 1.9, 0.94));
    path(c, &gleam, 1, deep(HALO));
    if r >= 9 {
        let side = (w / 4).max(1);
        let h = r / 4;
        c.rect(x - side - 1, y - h - 1, side * 2 + 3, h * 2 + 3, deep(HALO));
        c.rect(x - side, y - h, side * 2 + 1, h * 2 + 1, deep(0x70302b));
        for d in [-1, 1] {
            c.rect(x - w / 6, y + d * r / 2, w / 3 + 1, 2, deep(HALO));
            c.rect(x + d * w / 2, y - r / 6, 2, r / 3 + 1, deep(HALO));
        }
    }
    if brightness > 200 && a.sin() > 0. {
        flare(c, p(a, 0.83), r / 3, HALO);
    }
}

fn gold_tide(c: &mut Image, t: f32) {
    // A rolling, breaking wave. Each stack of smaller coins leads the next.
    for i in 0..46 {
        let f = (i as f32 * 0.678 + t * 1.17).fract();
        let x = 111 + round(254. * f);
        let y = 13 + i * 41 % 48 + round((f * 7. + i as f32).sin() * 10.);
        let r = 2 + i % 5;
        coin(c, (x, y), r, t * 8. + i as f32, 123);
    }
    for j in 0..17 {
        let tide = trail::<64>(|f| {
            let d = f * 2. - 1.;
            let a = TAU * (1.08 * f - 0.72 * t) + j as f32 * 0.086;
            (
                236 + round(135. * d),
                41 + round(a.sin() * (22. - j as f32 * 0.35)) + j / 2,
            )
        });
        ribbon(
            c,
            &tide,
            if j % 3 == 0 { 3 } else { 1 },
            [0xf78538, 0xd64d35, 0x9f3f51, 0xffc94d, 0xffeba5][j as usize % 5],
        );
        if j % 2 == 0 {
            for k in 0..7 {
                let f = (t * 0.87 + k as f32 / 7. + j as f32 * 0.075).fract();
                let pt = tide[round(f * 63.) as usize];
                star(c, pt, 1 + k % 3, HALO);
            }
        }
    }
    for j in 0..13 {
        let f = (j as f32 / 13. + t * 0.37).fract();
        let a = TAU * (1.08 * f - 0.72 * t);
        let x = 106 + round(260. * f);
        let y = 36 + round((a + 0.29).sin() * 24.);
        coin(c, (x, y), 7 + round(3. * a.sin()), t * 11. + f * 6.7, 223);
    }
    // The source coin is engraved with an old square minting hole.
    let y = 34 + round((t * 13.).sin() * 4.);
    let r = round(25. * out(ramp(t, 0., 0.34)) * (1. - 0.85 * ramp(t, 0.55, 0.79)));
    coin(c, (236, y), r, (t - 0.43) * 10., 255);
    for i in 0..18 {
        let a = t * 3.2 + i as f32 * 2.4;
        let distance = r as f32 + ((t * 2.6 + i as f32 * 0.071).fract()) * 35.;
        let p = (
            236 + round(distance * a.cos()),
            y + round(0.73 * distance * a.sin()),
        );
        star(c, p, 1 + i % 3, HALO);
    }
}

fn cog(c: &mut Image, p: Pt, r: i32, spin: f32) {
    for i in 0..14 {
        let a = TAU * i as f32 / 14. + spin;
        line(
            c,
            polar(p, a, (r - 1) as f32),
            polar(p, a, (r + 3) as f32),
            4,
            0xb56842,
        );
        line(
            c,
            polar(p, a, r as f32),
            polar(p, a, (r + 3) as f32),
            1,
            HALO,
        );
    }
    for (w, tone) in [(5, SHADE), (3, GILT), (1, 0xffc87b)] {
        ring(c, p, r - 1, r - 1, w, tone);
    }
    for i in 0..6 {
        let a = TAU * i as f32 / 6. + spin;
        let b = polar(p, a, (r - 2) as f32);
        line(c, p, b, 3, SHADE);
        line(c, p, b, 1, GILT);
    }
    c.oval(p.0, p.1, 4, 4, GILT);
    c.oval(p.0, p.1, 2, 2, MIDNIGHT);
}

fn revelation(c: &mut Image, t: f32) {
    let ignite = out(ramp(t, 0.15, 0.34));
    let center = (236, 29);
    // A pair of brass escapements winds up the lamp.
    for d in [-1, 1] {
        cog(c, (236 + d * 49, 31), 21, t * 2.4 * d as f32);
        cog(c, (236 + d * 78, 47), 11, -t * 4.8 * d as f32);
        cog(c, (236 + d * 91, 25), 9, t * 5.5 * d as f32);
    }
    for i in 0..83 {
        let a = i as f32 * 2.4 + t * 0.26;
        let (s, k) = a.sin_cos();
        let f = (i as f32 * 0.07 + t * 1.72).fract();
        let at = |u: f32| {
            (
                236 + round(k * (28. + u * 108.)),
                29 + round(s * (26. + u * 22.)),
            )
        };
        let p = at(f * ignite);
        if i % 3 == 0 {
            line(c, at(f * f * ignite), p, 1, 0xcf6845);
        }
        if i % 7 == 0 {
            flare(c, p, 2 + i % 3, HALO);
        } else {
            c.rect(p.0, p.1, 1, 1, HALO);
        }
    }
    // A blown-glass envelope with a long neck. Paint the amber interior,
    // then the filament, then blue-violet reflections on the glass.
    for y in -25..=28 {
        let radius = if y <= 13 {
            round((655. - (y * y) as f32).sqrt())
        } else {
            11 + round(11. * (1. - ease((y - 13) as f32 / 15.)))
        };
        let v = y + center.1;
        for x in -radius..=radius {
            let u = x as f32 / radius as f32;
            let dist = ((x * x + y * y) as f32).sqrt();
            let heat = (1. - dist / 28.).max(0.);
            let base = mix(0x432948, 0xa26956, round(98. * (u + 1.)));
            let color = mix(base, 0xffba38, round(ignite * (heat * 190. + 49.)));
            c.rect(center.0 + x, v, 1, 1, color);
        }
        c.rect(236 - radius, v, 2, 1, 0xfeb875);
        c.rect(236 + radius - 1, v, 2, 1, 0xffdb8a);
    }
    for d in [-1, 1] {
        for j in 0..4 {
            let along = trail::<27>(|u| {
                let a = t * 15. + u * 6. + j as f32 * 1.67;
                let r = 28. + u * 49.;
                (236 + d * round(r), 35 + round((15. + u * 11.) * a.sin()))
            });
            ribbon(
                c,
                &along,
                if j == 0 { 2 } else { 1 },
                if j == 0 { 0xffd083 } else { 0xb36738 },
            );
            let pt = along[round(26. * (t * 2. + j as f32 * 0.31).fract()) as usize];
            star(c, pt, 3, 0xffdf94);
        }
        let pts = [(236 + d * 5, 55), (236 + d * 5, 43), (236 + d * 13, 26)];
        path(c, &pts, 3, 0x813336);
        path(c, &pts, 1, GILT);
        let reflection =
            trail::<18>(|u| polar(center, -FRAC_PI_2 + d as f32 * (0.5 + u * 0.73), 22.));
        ribbon(c, &reflection, 3, if d < 0 { SNOW } else { 0xffeca5 });
    }
    for j in 0..13 {
        let a = j as f32 * 2.4 + t * 1.57;
        let r = 5. + 16. * (t * 2.1 + j as f32 * 0.26).fract();
        let at = polar(center, a, r);
        line(c, at, polar(center, a, r + 2.), 1, HALO);
    }
    let filament = trail::<40>(|u| {
        (
            223 + round(26. * u),
            26 + round(4. * arc(u) + 2. * (u * 10. * PI).sin()),
        )
    });
    path(c, &filament, 3, 0xff7731);
    path(c, &filament, 1, HALO);
    flare(
        c,
        (236, 30),
        round((11. + 2. * (t * 19.).sin()) * ignite),
        SNOW,
    );
    for i in 0..4 {
        let y = 55 + i * 4;
        let r = 13 - i;
        c.rect(236 - r, y, 2 * r, 5, 0x35203c);
        line(c, (236 - r, y + 3), (236 + r, y), 3, 0x90645d);
        line(c, (236 - r + 1, y + 2), (236 + r, y - 1), 1, HALO);
    }
    c.rect(231, 70, 11, 3, GILT);
}
