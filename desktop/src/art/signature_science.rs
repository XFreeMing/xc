//! Pixel tableaux for the science and engineering captains. Dimensions are
//! shared between the wide battle sky and the narrower 240×88 story crop.
use super::*;

const VOID: Color = 0x100e2c;
const ICE: Color = 0xbffff7;
const AMBER: Color = 0xffbe58;
const FLARE: Color = 0xffedac;

fn glint(c: &mut Image, (x, y): Pt, r: i32, light: Color) {
    if r <= 0 {
        return;
    }
    c.rect(x - r * 2, y, 4 * r + 1, 1, light);
    c.rect(x, y - r, 1, 2 * r + 1, light);
    star(c, (x, y), r * 2 / 3, SNOW);
}

fn ellipse((x, y): Pt, a: f32, width: f32, height: f32, lean: f32) -> Pt {
    let (s, k) = a.sin_cos();
    (x + round(k * width), y + round(s * height + k * lean))
}

fn curve<const N: usize>(f: impl Fn(f32) -> Pt) -> [Pt; N] {
    std::array::from_fn(|i| f(i as f32 / (N - 1) as f32))
}

// Skeins of light in an accretion disc. The near half obscures the
// singularity, while the far half vanishes behind it.
fn disk(c: &mut Image, t: f32, size: f32, front: bool) {
    for i in 0..30 {
        let f = i as f32 / 30.;
        let radius = size * (23. + 74. * f * f);
        let a = t * (8. - 5. * f) + i as f32 * 7.93;
        let phase = |u: f32| {
            ellipse(
                (236, 35),
                if front { u * PI } else { u * PI + PI },
                radius,
                radius * 0.142,
                radius * 0.21,
            )
        };
        let tint = match i % 6 {
            0 => 0xce4bc8,
            1 => 0xcd794f,
            2 => 0x8645b7,
            3 => 0x567fee,
            4 => 0xad4484,
            _ => 0x4b397e,
        };
        let light = mix(tint, 0xffefb5, round(180. * (1. - f)));
        let start = a.rem_euclid(1.);
        for j in 0..2 {
            let low = (start - j as f32).max(0.);
            let high = (start - j as f32 + 0.58 - f * 0.25).min(1.);
            if high > low {
                let pts = curve::<22>(|u| phase(low + (high - low) * u));
                ribbon(c, &pts, if i < 16 { 3 } else { 2 }, light);
                if i % 4 == 0 {
                    star(c, pts[0], 2, FLARE);
                }
            }
        }
    }
}

pub(super) fn collision(c: &mut Image, t: f32) {
    let at = (236, 35);
    let burst = out(ramp(t, 0.24, 0.45));
    let size = (0.22 + 0.78 * burst) * (1. - 0.85 * ease(ramp(t, 0.52, 0.85)));
    for i in 0..96 {
        let f = (i as f32 * 0.618 - t * 1.7).rem_euclid(1.);
        let a = i as f32 * 5.326 + t * (1. + f * 2.);
        let r = 22. + 116. * f;
        let b = ellipse(at, a, r, 0.30 * r, 0.05 * r);
        let tail = ellipse(at, a + 0.07, r + 7., r * 0.30, 0.05 * r);
        let hue = [0x7476f7, 0xa264bc, 0xfd9f60, 0xffd88d, 0x9850ad][i % 5];
        if i % 3 == 0 {
            line(c, b, tail, 1, hue);
        } else {
            c.rect(b.0, b.1, 1, 1, hue);
        }
    }
    disk(c, t, size, false);
    // Gravitational lens. Each arc catches a different part of the flare.
    let r = round(22. * size);
    for j in 0..=8 {
        let v = r + 8 - j;
        c.oval(
            at.0,
            at.1,
            v,
            v,
            [
                0x332269, 0x5f2d8f, 0x9c3983, 0xeb6d74, 0xffb366, 0xffdf91, 0xfffdf4, 0xffe7d1,
                0x8c43ab,
            ][j as usize],
        );
    }
    c.oval(236, 35, r, r, 0x080622);
    for i in 0..12 {
        let a = t * 7. + i as f32 * 2.401;
        let radius = (r - 2 + i % 8) as f32;
        ribbon(
            c,
            &curve::<18>(|u| polar(at, a + u * 1.68, radius + u * 3.)),
            2,
            [0xa348cc, 0xffb166, 0xe85795, 0x666dec, 0xfffff0][i as usize % 5],
        );
    }
    disk(c, t, size, true);
    for side in [-1, 1] {
        let col = if side < 0 { 0x69f3ff } else { 0xff709e };
        let stage = ease(ramp(t, 0.01, 0.30));
        let trail = |u: f32| {
            let f = 1. - stage * (1. - u);
            (
                236 + side * round((110. + 9. * (t * 7.).sin()) * f),
                35 + side * round((f * 6.3).sin() * 22. - f * 13.),
            )
        };
        let beam = curve::<48>(trail);
        for (w, tone) in [(5, mix(col, 0x5e3289, 164)), (3, col), (1, SNOW)] {
            ribbon(c, &beam, w, tone);
        }
        glint(c, trail(0.), 7, col);
        for j in 0..6 {
            let f = (t * 2.2 + j as f32 * 0.171).fract();
            star(c, trail(1. - f), 1 + j % 3, col);
        }
    }
    if burst > 0. {
        for i in 0..18 {
            let a = i as f32 * 2.4 + t * 0.88;
            let k = ramp(t, 0.27 + 0.007 * (i % 6) as f32, 0.57);
            let radius = (19. + 15. * (i % 5) as f32) * out(k);
            let track = curve::<15>(|u| {
                let q = 1. - u * 0.74;
                ellipse(at, a + u * u * 0.56, radius * q, radius * q * 0.42, -7. * q)
            });
            let col = [0xffbe66, 0xff8abf, 0xb49cff, ICE][i % 4];
            ribbon(c, &track, 2, col);
            star(c, track[0], 1 + i as i32 % 3, col);
        }
        glint(c, at, round(11. * arc(ramp(t, 0.28, 0.60))), SNOW);
    }
}

fn triangular_lattice(c: &mut Image, pts: [Pt; 3], depth: u8, light: Color, time: f32) {
    let [a, b, d] = pts;
    if depth == 0 {
        let amt = round(80. + 65. * (time * 12. + a.0 as f32 * 0.046 + a.1 as f32 * 0.13).sin());
        facet(c, &pts, mix(0x151541, light, amt));
        line(c, a, b, 1, light);
        line(c, a, d, 1, mix(light, 0x171243, 120));
        return;
    }
    let (ab, bd, ad) = (lerp(a, b, 0.5), lerp(b, d, 0.5), lerp(a, d, 0.5));
    line(c, ab, ad, 1, 0x593f9c);
    for child in [[a, ab, ad], [ab, b, bd], [ad, bd, d]] {
        triangular_lattice(c, child, depth - 1, light, time)
    }
}

pub(super) fn fractal(c: &mut Image, t: f32) {
    let open = out(ramp(t, 0.07, 0.38)) * (1. - 0.76 * ease(ramp(t, 0.53, 0.86)));
    let center = (236, 39);
    // The wings propagate outwards by recursive subdivision.
    for s in [-1, 1] {
        let x = |u: f32| 236 + round(u * open) * s;
        for i in 0..3 {
            let y = round((t * 7. + i as f32 * 1.2).sin() * 4.);
            let a = 55. + i as f32 * 28.;
            let pts = [(x(a), 11 + y), (x(a - 34.), 53 + y), (x(a + 33.), 53 + y)];
            triangular_lattice(c, pts, 3, [0x51c8d7, 0x766bc8, 0x9249a8][i], t);
        }
        for i in 0..12 {
            let q = (i as f32 * 0.732 + t * 1.33).fract();
            let a = x(52. + q * 67.);
            let b = 39 + round((q * 4. + i as f32).sin() * 27.);
            let size = 2 + i % 4;
            path(
                c,
                &[
                    (a, b - size),
                    (a - size, b + size),
                    (a + size, b + size),
                    (a, b - size),
                ],
                1,
                if i % 3 == 0 { FLARE } else { 0xab8afd },
            );
        }
    }
    let outer = [(236, 3), (170, 65), (302, 65)].map(|pt| lerp(center, pt, open));
    let tri = |r: f32| outer.map(|pt| lerp(center, pt, r));
    facet(c, &outer, 0x0e0c2a);
    for i in 0..7 {
        let f = (t * 2.4 + i as f32 / 7.).fract();
        let spin = 0.7 * (1. - f) * (t * 5.).sin();
        let [a, b, d] = tri(0.12 + f * 0.78).map(|(x, y)| {
            let (u, v) = ((x - 236) as f32, (y - 39) as f32);
            let (sn, cs) = spin.sin_cos();
            (236 + round(cs * u - sn * v), 39 + round(sn * u + cs * v))
        });
        path(
            c,
            &[a, b, d, a],
            1,
            mix(0x252063, 0xc379fe, round(f * 220.)),
        );
    }
    // Three beams interlock. Their illuminated inner faces alternate in
    // depth at each corner, like the steps of an impossible staircase.
    for i in 0..3 {
        let edge = |scale: f32, s: f32| lerp(tri(scale)[i], tri(scale)[(i + 1) % 3], s);
        let c1 = [0x4ce0e4, 0x9971ff, 0xe06fca][i];
        let c2 = [0x3768ac, 0x654096, 0x613b95][i];
        for (v, w, col) in [(1., 0.78, c1), (0.78, 0.58, c2)] {
            let face = [edge(v, 0.), edge(v, 1.), edge(w, 1.), edge(w, 0.)];
            facet(c, &face, col);
            line(c, face[0], face[1], 1, ICE);
            line(c, face[2], face[3], 1, VOID);
        }
        for j in 0..17 {
            let f = (j as f32 / 17. + t * 0.39).fract();
            let hue = if j % 3 == 0 { SNOW } else { 0x413d8d };
            if j % 3 == 1 {
                let l = edge(0.73, f);
                let r = edge(0.73, f + 0.037);
                let u = edge(0.59, f + 0.018);
                path(c, &[l, r, u, l], 1, FLARE);
            }
            line(c, edge(0.96, f), edge(0.88, f), 1, hue);
        }
    }
    for i in 0..3 {
        let a = outer[i];
        let b = outer[(i + 2) % 3];
        let d = outer[(i + 1) % 3];
        let m = tri(0.58)[i];
        let n = lerp(a, b, 0.22);
        let p = lerp(a, d, 0.22);
        facet(c, &[a, n, m, p], [0x79eef1, 0xaedaff, 0xffbad4][i]);
        line(c, n, m, 1, 0x42367f);
        line(c, a, m, 1, SNOW);
        glint(c, lerp(a, m, 0.5), 4, ICE);
    }
    // Counter-rotating arcs feed the portal from a horizontal magic circle.
    for side in [-1., 1.] {
        let route =
            curve::<50>(|u| ellipse((236, 63), t * 8. + u * PI * 0.9, 88. * side, 7. * side, 1.));
        ribbon(c, &route, 2, if side < 0. { ICE } else { 0xff9dd7 });
        glint(c, route[0], 3, FLARE);
    }
    let f = 2.2 * t;
    let center_star = curve::<4>(|u| polar(center, f + u * TAU, 9.));
    facet(c, &center_star, 0xf2b77f);
    path(c, &center_star, 1, FLARE);
    glint(c, center, 4, FLARE);
}

// A branching bolt follows a jagged channel rather than a sine wave. Only
// some forks remain ionised from one frame to the next.
fn lightning(c: &mut Image, a: Pt, b: Pt, seed: f32, branches: i32) {
    let pts = curve::<16>(|u| {
        let (x, y) = lerp(a, b, u);
        let n = arc(u);
        let amp = (branches + 1) as f32;
        let shift = |k: f32| (seed + u * k).sin() + 0.45 * (seed * 1.7 + u * (k * 3.)).sin();
        (
            x + round(n * amp * (shift(17.) + shift(6.))),
            y + round(n * amp * 0.82 * shift(24.4)),
        )
    });
    if branches > 0 {
        for i in [3, 6, 9, 12] {
            let x = if i % 2 == 0 { -1 } else { 1 };
            let (u, v) = pts[i];
            let off = round(4. * (seed + i as f32).sin()) + branches * 8;
            lightning(
                c,
                (u, v),
                (u + x * off, v + off / 2),
                seed + i as f32 * 1.3,
                branches - 1,
            );
        }
    }
    if branches == 0 {
        ribbon(c, &pts, 1, 0xa9cdff);
    } else {
        for (w, color) in [
            (2 * branches + 2, 0x5043ce),
            (2 * branches, 0x6facff),
            (branches + 1, SNOW),
        ] {
            ribbon(c, &pts, w, color);
        }
        path(c, &pts, 1, ICE);
    }
}

pub(super) fn storm(c: &mut Image, t: f32) {
    let size = out(ramp(t, 0.03, 0.36));
    let flash = (t * 46.).sin().max(0.);
    // A rolling wall of overlapping, backlit cloud banks.
    for layer in 0..3 {
        for j in 0..21 {
            let a = j as f32 * 5.83 + t * (0.52 + layer as f32 * 0.39);
            let width = 118. - layer as f32 * 26.;
            let x = 236 + round(a.cos() * width * size);
            let y = 15 + layer * 6 + round(a.sin() * 6. + (a * 6.).sin() * 3.);
            let r = round((11. + 7. * (a * 3.).cos() + layer as f32 * 3.) * size).max(2);
            for (v, tone) in [(0, 0x8a85d4), (2, 0x534d99), (5, 0x333067), (8, 0x231e4b)] {
                c.oval(
                    x,
                    y - v / 2,
                    r,
                    (r / 2 + 2 - v / 4).max(1),
                    mix(tone, 0xd9deff, round(60. * flash)),
                );
            }
        }
    }
    for i in 0..22 {
        let f = i as f32 / 22.;
        let a = i as f32 * 4.27 + t * (2.3 + f * 5.);
        let track = curve::<34>(|u| {
            ellipse(
                (236, 19 + round(f * 14.)),
                a + u * 2.2,
                (108. - 83. * f) * size,
                7.,
                -3.,
            )
        });
        let col = [0x34346a, 0x594c9f, 0x8e70d4, 0x70b3ff][i % 4];
        ribbon(c, &track, 4, col);
        if i % 3 == 0 {
            ribbon(c, &track, 1, ICE);
        }
    }
    let strike = out(ramp(t, 0.17, 0.38));
    for j in 0..3 {
        let a = t * 15. + j as f32 * 2.;
        let front = curve::<35>(|u| ellipse((236, 29), a + u * PI, 29. + 12. * j as f32, 6., -1.));
        ribbon(c, &front, 2, if j % 2 == 0 { ICE } else { 0x796ed6 });
    }
    let seed = (t * 23.).floor();
    for j in [-2i32, 2, -1, 1, 0] {
        let x = 236 + j * 41;
        let p = (x, 27 - j.abs() * 4);
        let q = (
            x + j * 12,
            34 + round((47. - j.abs() as f32 * 10.) * strike),
        );
        if j == 0 || (seed * 1.45 + j as f32 * 1.22).cos() > -0.47 {
            lightning(c, p, q, seed + j as f32 * 21., if j == 0 { 2 } else { 1 });
            glint(c, p, if j == 0 { 10 } else { 4 }, ICE);
        }
    }
    for i in 0..74 {
        let x = 104 + (i * 97) % 275;
        let y = round((t * 3. + i as f32 * 0.673).fract() * 58.) + 20;
        line(
            c,
            (x, y),
            (x - 2, y + 3 + i % 5),
            1,
            if i % 7 == 0 { ICE } else { 0x677fb3 },
        );
    }
}

fn spire(c: &mut Image, x: i32, base: i32, h: i32, r: i32, t: f32, distant: bool) {
    if h < 2 {
        return;
    }
    let shade = |col| {
        if distant {
            mix(col, 0x3f487f, 137)
        } else {
            col
        }
    };
    let top = base - h;
    let eaves = top + h * 2 / 5;
    c.rect(x - r, eaves, 2 * r + 1, base - eaves, shade(0x242042));
    c.rect(x - r, eaves, r + 1, base - eaves, shade(0x75629c));
    c.rect(x - r, eaves, 1, base - eaves, shade(0xd4afd8));
    c.rect(x + r - 1, eaves, 1, base - eaves, shade(0x9c789f));
    for i in 1..=(base - eaves) / 9 {
        let y = eaves + i * 9 - 4;
        c.rect(x - r, y, 2 * r, 1, shade(0x3d3058));
        for j in (-r + 2..r - 1).step_by(3) {
            let light = (j as f32 + t * 10. + x as f32).sin();
            let tint = shade(if light > 0. { 0xffde82 } else { 0xfc9067 });
            c.rect(x + j, y - 4, 1, 4, tint);
            c.rect(x + j - 1, y - 3, 1, 3, shade(0x211e43));
        }
    }
    for s in [-1, 1] {
        facet(
            c,
            &[(x, top), (x, eaves), (x + s * (r + 3), eaves)],
            shade(if s < 0 { 0xa777b1 } else { 0x2a2559 }),
        );
        line(
            c,
            (x, top),
            (x + s * (r + 3), eaves),
            1,
            shade(if s < 0 { FLARE } else { 0x655098 }),
        );
    }
    if r >= 4 {
        // Gold ribs follow the changing roof pitch.
        line(c, (x, top), (x - r / 2, eaves), 1, shade(0xe9a67e));
        line(c, (x, top), (x + r / 2, eaves), 1, shade(0x705598));
        c.rect(x - r - 1, eaves - 3, 1, 7, shade(FLARE));
        c.rect(x + r + 1, eaves - 3, 1, 7, shade(AMBER));
    }
    line(c, (x - r - 2, eaves), (x + r + 2, eaves), 1, shade(AMBER));
    c.rect(x, top - 3, 1, 5, shade(AMBER));
    if r >= 5 {
        let f = round((t * 17. + x as f32).sin() * 1.5);
        facet(
            c,
            &[
                (x + 1, top - 3),
                (x + 8, top - 2 + f),
                (x + 12, top - 3 + f),
                (x + 7, top + 1 + f),
                (x + 1, top),
            ],
            0xef676c,
        );
        glint(c, (x, top - 3), 3, FLARE);
    }
}

pub(super) fn citadel(c: &mut Image, t: f32) {
    let reveal = out(ramp(t, 0.01, 0.38));
    let y = 53 + round((t * 9.).sin() * 1.5 + 12. * (1. - reveal));
    // Terraced silhouette in front of a great gilded arc.
    for r in [38, 42, 43] {
        let a = curve::<72>(|q| {
            ellipse(
                (236, y - 2),
                PI + PI * q * reveal,
                r as f32 * 1.5,
                r as f32,
                0.,
            )
        });
        path(c, &a, 1, if r == 42 { 0xf9d382 } else { 0x9070a2 });
    }
    for i in -11i32..=11 {
        let x = 236 + i * 7 + round((i as f32 * 23.).sin() * 3.);
        let h = (42 - i.abs() * 2 + i * i * 37 % 13 - 9) as f32;
        spire(c, x, y - 3, round(h * reveal), 3, t, true);
    }
    for d in [-1, 1] {
        // Separate airborne bastions, connected by suspended chains.
        let mut anchor = (236 + d * 57, y - 3);
        for i in 0..2 {
            let x = 236 + d * (92 + 23 * i);
            let base = y - 13 - i * 9 + round((t * 10. + d as f32 * 3. + i as f32).sin() * 3.);
            let chain = curve::<25>(|u| {
                let (k, m) = lerp(anchor, (x, base), u);
                (k, m + round(arc(u) * 9.))
            });
            path(c, &chain, 1, 0xb49298);
            for k in (0..24).step_by(5) {
                let (x, y) = chain[k];
                c.rect(x, y, 1, 2, FLARE);
            }
            anchor = (x, base);
            facet(
                c,
                &[(x - 12, base), (x, base + 14), (x + 12, base)],
                0x251b47,
            );
            facet(
                c,
                &[(x - 12, base), (x - 3, base + 10), (x - 3, base)],
                0x73609d,
            );
            spire(
                c,
                x,
                base,
                round((23 - i * 7) as f32 * reveal),
                4 - i,
                t,
                false,
            );
            c.rect(x - 10, base - 3, 20, 4, 0x795486);
            for i in -2..=2 {
                let z = x + 4 * i;
                c.rect(z, base - 6, 2, 5, 0x463162);
                c.rect(z, base - 5, 1, 3, AMBER);
                c.rect(z, base + 2, 1, 10 - i * i * 2, 0xae81af);
            }
            line(c, (x - 12, base), (x + 12, base), 1, AMBER);
            glint(c, (x, base + 12), 3, ICE);
        }
        for j in 0..17 {
            let x = 236 + d * j * 4;
            let bottom = y + 23 - j + (j * 7 % 11) - 6;
            let tone = [0x39325c, 0x655078, 0x30264f, 0x272242][j as usize % 4];
            facet(
                c,
                &[(x - 8, y - 1), (x + 9, y - 1), (x + d * 2, bottom)],
                tone,
            );
            line(c, (x - 6, y), (x + d * 2, bottom), 1, 0x9168a0);
        }
        for j in [19, 48, 62] {
            let x = 236 + d * j;
            for n in -3..=3 {
                let fall = round((t * 3.5 + (n + j) as f32 * 0.63).fract() * 9.);
                let tone = [0x497ccc, 0x8dceff, 0xb3f6ff, 0x5da8e8, 0x6891d4][(n + 3) as usize % 5];
                c.rect(x + n, y, 1, 24 + fall - j / 4, tone);
                c.rect(x + n, y + fall, 1, 4, ICE);
            }
        }
        for (off, h, r) in [
            (60, 27, 4),
            (48, 39, 5),
            (34, 26, 5),
            (21, 42, 6),
            (13, 33, 3),
        ] {
            spire(
                c,
                236 + d * off,
                y,
                round(h as f32 * out(ramp(t, 0.03 + 0.002 * off as f32, 0.45))),
                r,
                t,
                false,
            );
        }
    }
    spire(c, 236, y, round(47. * reveal), 9, t, false);
    // Lit rose window and pointed vaulted entry.
    c.oval(236, y - 20, 6, 6, VOID);
    for i in 0..8 {
        let angle = i as f32 * PI / 4.;
        line(c, (236, y - 20), polar((236, y - 20), angle, 5.), 1, AMBER);
    }
    glint(c, (236, y - 20), 3, FLARE);
    for k in 0..2 {
        let v = y - k * 7;
        for j in -64i32..=64 {
            let b = v - j.abs() / 16;
            c.rect(
                236 + j,
                b - 4,
                1,
                7,
                if j % 4 == 0 { 0x665585 } else { 0x312b54 },
            );
            c.rect(236 + j, b - 5, 1, 1, AMBER);
            if j % 5 == 0 {
                c.rect(236 + j, b - 3, 1, 4, FLARE);
            }
        }
    }
    for (r, col) in [
        (10, 0x1e1845),
        (8, 0xf4bc7f),
        (7, 0x644a89),
        (5, 0xeda160),
        (3, FLARE),
    ] {
        facet(
            c,
            &[
                (236 - r, y + 2),
                (236 - r, y - r),
                (236, y - r * 2),
                (236 + r, y - r),
                (236 + r, y + 2),
            ],
            col,
        );
    }
    glint(c, (236, y), 6, FLARE);
}

// Offset, rotating layers of the network projected onto the sky. The
// hidden dimension controls the colour, drift and apparent node radius.
pub(super) fn network(c: &mut Image, t: f32) {
    let p = out(ramp(t, 0., 0.35));
    let plane = |layer: i32, j: i32| {
        let count = if layer == 0 { 10 } else { 9 - layer.abs() };
        let a =
            TAU * j as f32 / count as f32 + 0.7 * layer as f32 + t * (3.2 + layer as f32 * 0.54);
        let depth = a.sin();
        let dx = layer as f32 * 34.;
        let k = 1. - layer.abs() as f32 * 0.19;
        let at = (
            236 + round(p * (dx + k * depth * 16.)),
            35 + round(p * k * (a.cos() * 34. + depth * 8.)),
        );
        let hue = if layer < 0 { 0x55d9f3 } else { 0xc28bff };
        let tone = mix(0x283364, hue, round(144. + 99. * depth));
        (at, tone, depth)
    };
    for layer in -3i32..=3 {
        let n = if layer == 0 { 10 } else { 9 - layer.abs() };
        let light = ramp(t, layer as f32 * 0.045 + 0.15, layer as f32 * 0.045 + 0.29);
        for j in 0..n {
            let (a, col, _) = plane(layer, j);
            let (b, _, _) = plane(layer, j + 1);
            line(c, a, b, 1, col);
            if layer == 3 {
                continue;
            }
            for off in [-1, 0, 1] {
                let (end, tone, z) = plane(layer + 1, j + off);
                let dim = mix(0x191647, col, round((z + 1.4) * 57.));
                line(c, a, end, 1, dim);
                if (j + off + layer * 3) % 3 == 0 && light > 0. {
                    let f = (t * 5. + j as f32 * 0.317 + layer as f32 * 0.189).rem_euclid(1.);
                    let head = lerp(a, end, f);
                    line(c, lerp(a, end, (f - 0.37).max(0.)), head, 1, tone);
                    if z > 0. {
                        glint(c, head, 2, FLARE);
                    }
                }
            }
        }
    }
    for layer in -3i32..=3 {
        let n = if layer == 0 { 10 } else { 9 - layer.abs() };
        let light = ramp(t, layer as f32 * 0.045 + 0.15, layer as f32 * 0.045 + 0.29);
        for j in 0..n {
            let (at, tone, z) = plane(layer, j);
            let col = mix(tone, ICE, round(light * (z + 1.) * 45.));
            let r = (1 + round((1. + z) * light * 1.5)).max(1);
            let (x, y) = at;
            facet(
                c,
                &[
                    (x - r - 1, y),
                    (x, y - r - 1),
                    (x + r + 1, y),
                    (x, y + r + 1),
                ],
                VOID,
            );
            facet(c, &[(x - r, y), (x, y - r), (x + r, y), (x, y + r)], col);
            c.rect(x, y, 1, 1, SNOW);
            if r > 3 && j % 2 == 0 {
                glint(c, at, 3, col);
            }
        }
    }
    // The final layer resolves into a rotating octahedron.
    let center = (236, 35);
    for i in 0..3 {
        let a = i as f32 * TAU / 3. + t * 3.8;
        let p = curve::<49>(|f| {
            ellipse(
                center,
                a + f * 4.5,
                29.,
                11. + i as f32 * 2.,
                -18. + 18. * i as f32,
            )
        });
        ribbon(c, &p, 2, [0x5db9ff, 0x96ffe0, 0xb38df1][i]);
        glint(c, p[0], 4, ICE);
    }
    let crown = (236, 8);
    let lower = (236, 63);
    let vertices = |j: i32| ellipse(center, t * 5. + j as f32 * FRAC_PI_2, 19., 6., 0.);
    for i in 0..4 {
        let (a, b) = (vertices(i), vertices(i + 1));
        if b.0 >= a.0 {
            continue;
        }
        let hue = round(100. + 90. * ((i as f32 + 0.5) * FRAC_PI_2 + t * 5.).cos());
        facet(c, &[a, b, crown], mix(0x392e9b, 0x6cefee, hue));
        facet(c, &[a, b, lower], mix(0x231859, 0x9459e2, hue));
        path(c, &[a, crown, b, lower, a, b], 1, 0x9cf7ff);
        line(c, lerp(a, crown, 0.38), lerp(b, crown, 0.38), 1, 0xafffff);
    }
    glint(c, center, 6 + round(2. * (t * 28.).sin()), ICE);
}

pub(super) fn chip(c: &mut Image, t: f32) {
    let reveal = out(ramp(t, 0.01, 0.35));
    let green = 0x54efb7;
    // Copper traces fan out at 45 degrees, with separate signal and
    // return paths. Travelling pulses cross the joints without teleporting.
    for d in [-1i32, 1] {
        for j in -7i32..=7 {
            let lane = j.abs();
            let inner = 28 - lane * 2;
            let x = |n: i32| 236 + d * round(reveal * n as f32);
            let y = 34 + 4 * j;
            let mid = 34 + j * 3;
            let corner = 45 + (7 - lane) * 3 + ((j + 7) * 5) % 8;
            let end = 94 + ((j + 8) * 23) % 37;
            let v = y + ((j + 8) * 67 % 5) - 2;
            let trace = [
                (x(inner), mid),
                (x(corner - lane), mid),
                (x(corner), y),
                (x(end - 14), y),
                (x(end - 14 + (y - v).abs()), v),
                (x(end), v),
            ];
            let col = match lane % 3 {
                0 => 0xffce6d,
                1 => 0x35bb9e,
                _ => 0x969471,
            };
            path(c, &trace, 3, 0x153441);
            path(c, &trace, 1, col);
            let pad = *trace.last().unwrap();
            c.oval(pad.0, pad.1, 2, 2, col);
            c.rect(pad.0 - 1, pad.1 - 1, 2, 2, 0x122b43);
            let f = (t * 3. + lane as f32 * 0.18).fract();
            let segment = if f < 0.45 { 0 } else { 2 };
            let signal = lerp(
                trace[segment],
                trace[segment + 1],
                if segment == 0 {
                    f / 0.45
                } else {
                    (f - 0.45) / 0.55
                },
            );
            line(c, lerp(signal, trace[segment], 0.39), signal, 1, FLARE);
            if j % 2 == 0 {
                glint(c, signal, 2, FLARE);
            }
        }
    }
    let y = 33 + round((t * 10.).sin() * 2.);
    let lift = round(12. * (1. - ease(ramp(t, 0.1, 0.38))) + 6. * ease(ramp(t, 0.54, 0.76)));
    let project = |u: i32, v: i32, z: i32| (236 + (u - v), y + (u + v) / 2 - z);
    let block = |c: &mut Image, r: i32, z: i32, h: i32, colors: [Color; 3]| {
        let base = [(-r, -r), (r, -r), (r, r), (-r, r)];
        let top = base.map(|(u, v)| project(u, v, z));
        let bot = base.map(|(u, v)| project(u, v, z - h));
        for j in 1..=2 {
            facet(c, &[top[j], top[j + 1], bot[j + 1], bot[j]], colors[j]);
        }
        facet(c, &top, colors[0]);
        path(c, &[top[3], top[2], top[1]], 1, FLARE);
    };
    for d in [-1, 1] {
        for j in -6..=6 {
            let trace = |a, b, z| {
                if d > 0 {
                    project(a, b, z)
                } else {
                    project(b, a, z)
                }
            };
            let pin = [
                trace(20, j * 3, -5),
                trace(23, j * 3, -5),
                trace(26, j * 3, -8),
                trace(31, j * 3, -8),
            ];
            path(c, &pin, 3, 0x6d422e);
            path(c, &pin, 1, FLARE);
        }
    }
    block(c, 22, 1, 8, [0x987243, 0x442436, 0x653934]);
    block(c, 21, 2, 2, [0x1e3541, 0xffb457, 0x9d6850]);
    for j in -5..=5 {
        for d in [-1, 1] {
            let r = 16 * d;
            for (a, b) in [
                (project(r, j * 3, 3), project(r + 4 * d, j * 3, 3)),
                (project(j * 3, r, 3), project(j * 3, r + 4 * d, 3)),
            ] {
                line(c, a, b, 2, 0xd8884a);
                line(c, a, b, 1, AMBER);
            }
        }
    }
    block(c, 16, 5 + lift / 3, 3, [0xffd383, 0x643135, 0x94592a]);
    block(c, 14, 6 + lift / 2, 2, [0x182134, 0xe4995a, 0xf5b74c]);
    block(c, 11, 8 + lift, 2, [0x318d77, 0x195053, 0x33614a]);
    for u in -2..=2 {
        for v in -2..=2 {
            let (x, y) = project(u * 4, v * 4, 9 + lift);
            let hue = round(112. + 98. * (u as f32 * 0.77 + v as f32 * 1.41 + t * 15.).sin());
            facet(
                c,
                &[(x - 4, y), (x, y - 2), (x + 4, y), (x, y + 2)],
                mix(0x186055, green, hue),
            );
        }
    }
    let p = project(0, 0, 9 + lift);
    for j in -4i32..=4 {
        let (x, z) = project(j * 2, -j * 2, 10 + lift);
        let f = (t * 3. + j as f32 * 0.35).rem_euclid(1.);
        c.rect(
            x,
            z - round(14. * f),
            1,
            3,
            if j % 2 == 0 { ICE } else { green },
        );
    }
    glint(c, p, round(6. + 3. * (t * 19.).cos()), FLARE);
    for d in [-1, 1] {
        let pt = project(18 * d, 18 * d, 4);
        glint(c, pt, 3, AMBER);
    }
}

// The bridge is drawn from the far end towards us. Each successive bay
// projects to a longer span, thicker piers and a more pronounced cable sag.
pub(super) fn bridge(c: &mut Image, t: f32) {
    let open = out(ramp(t, 0.03, 0.44));
    let moon = (299, 20);
    c.oval(moon.0, moon.1, 17, 17, 0x417db3);
    c.oval(moon.0, moon.1, 16, 16, 0xc4dff2);
    c.oval(moon.0, moon.1, 14, 14, 0xfff3dc);
    for i in -3i32..=3 {
        let x = 291 + round(8. * (t * 1.4 + i as f32).sin()) + i * 8;
        let y = 22 + 3 * i;
        c.rect(
            x,
            y,
            6 + i.abs() * 2,
            1,
            if x < 284 { 0x6c75a4 } else { 0xc2dbed },
        );
    }
    for i in 0..45 {
        let x = 127 + i * 5;
        let h = 5 + (i * 71 + i * i * 5) % 16;
        let tone = [0x202345, 0x333563, 0x202553, 0x393c6f][i as usize % 4];
        c.rect(x, 49 - h, 6, h, tone);
        for j in 0..h / 3 {
            if (j + x) % 4 == 0 {
                c.rect(x + 1, 50 - h + j * 3, 2, 1, 0xafa4cd);
            }
        }
        if i % 3 == 0 {
            c.rect(x + 2, 45 - h, 1, 6, tone);
        }
    }
    for i in 0..165 {
        let f = (i * 437) % 223;
        let y = 51 + (i * 19 + f) % 26;
        let x = 124 + f + round((t * 6. + i as f32).sin() * 4.);
        let tone = if (x - 299).abs() < 13 {
            0x8fcdec
        } else {
            0x426492
        };
        c.rect(x, y, i % 7 + 1, 1, tone);
    }
    let stations = [
        (352, 39, 7),
        (321, 41, 14),
        (268, 45, 26),
        (179, 53, 43),
        (100, 61, 49),
    ];
    let edge = |(x, y, h): (i32, i32, i32), d: i32| (x + d * h / 4, y + d * h / 13);
    let height = |(x, y, h): (i32, i32, i32), d: i32| {
        let (x, y) = edge((x, y, h), d);
        (x, y - round(h as f32 * open))
    };
    for i in 1..5 {
        let a = stations[i - 1];
        let b = stations[i];
        for d in [1, -1] {
            let (start, end) = (edge(a, d), edge(b, d));
            let (far, near) = (height(a, d), height(b, d));
            let cable = |u: f32| {
                let pt = lerp(far, near, u);
                (
                    pt.0,
                    pt.1 + round((a.2 + b.2) as f32 * 0.28 * arc(u) * open),
                )
            };
            let suspension = curve::<44>(cable);
            path(c, &suspension, 3, 0x2a345b);
            path(c, &suspension, 1, if d > 0 { 0x57b3d6 } else { ICE });
            for j in 1..14 {
                let f = j as f32 / 14.;
                let x = cable(f);
                let y = lerp(start, end, f);
                line(c, x, y, 1, if d > 0 { 0x7f81b1 } else { 0x7faccb });
                if j % 3 == 0 {
                    c.rect(x.0, x.1, 1, 1, SNOW);
                }
            }
            let w = 1 + b.2 / 19;
            if i < 4 {
                let (x, y) = near;
                let z = end.1;
                c.rect(x - w - 2, y, 2 * w + 4, z - y + 18, 0x1e1c3e);
                c.rect(x - w - 1, y, 2 * w + 2, z - y + 16, 0x405b91);
                c.rect(x - w, y, w, z - y + 16, 0x78a2c3);
                c.rect(x - w - 1, y, 1, z - y + 14, ICE);
                for u in [0, 4, 7] {
                    let k = near.1 + (z - y) * u / 9;
                    c.rect(x - w - 1, k, 2 * w + 3, 2, 0x302654);
                    c.rect(x - w - 1, k, 2 * w + 3, 1, AMBER);
                }
                c.rect(x, y - 5, 1, 7, FLARE);
                glint(c, (x, y - 5), 3, AMBER);
            }
        }
        let (a1, a2) = (edge(a, -1), edge(a, 1));
        let (b1, b2) = (edge(b, -1), edge(b, 1));
        if i < 4 {
            let (l, r) = (height(b, -1), height(b, 1));
            for h in [3, b.2 / 3] {
                let f = (l.0, l.1 + h);
                let g = (r.0, r.1 + h);
                line(c, f, g, 4, 0x395283);
                line(c, f, g, 1, 0xb9e3ff);
            }
        }
        line(c, a2, b2, 5, 0x263362);
        facet(c, &[a1, a2, b2, b1], 0x425783);
        for j in 0..8 {
            let f = j as f32 / 8.;
            let lo = lerp(a2, b2, f);
            let hi = lerp(a1, b1, f);
            line(c, lo, hi, 1, 0x2d395d);
            let len = (lo.1 - hi.1).abs() / 2 + 1;
            c.rect(lo.0, lo.1 - len, 1, len, AMBER);
            c.rect(lo.0, lo.1 + 2, 1, 2, 0x97b3e0);
            if j % 2 == 0 {
                line(
                    c,
                    lerp(lo, hi, 0.5),
                    lerp(lerp(a1, a2, 0.5), lerp(b1, b2, 0.5), f + 0.11),
                    1,
                    0xe4c997,
                );
            }
        }
        line(c, a1, b1, 1, ICE);
        line(c, a2, b2, 1, AMBER);
        for j in 0..8 {
            let f = (t * 2.4 + j as f32 / 8.).fract();
            let tip = lerp(a2, b2, f);
            line(c, tip, lerp(a2, b2, (f + 0.09).min(1.)), 1, FLARE);
        }
    }
    let f = ease(ramp(t, 0.08, 0.68));
    let head = lerp((110, 59), (352, 39), f);
    ribbon(
        c,
        &curve::<18>(|u| (head.0 - round(63. * u), head.1 + round(u * 6.))),
        4,
        AMBER,
    );
    glint(c, head, 5, FLARE);
}

pub(super) fn heliostat(c: &mut Image, t: f32) {
    let sun = (221, 29);
    let r = 24. * out(ramp(t, 0.01, 0.35));
    for j in 0..84 {
        let a = j as f32 * 2.401 + t * 0.31;
        let f = (t * 1.68 + j as f32 * 0.383).fract();
        let p = polar(sun, a, r);
        let end = ellipse(sun, a, r + 93. * f, r + 24. * f, -5.);
        let tint = mix(0x93504a, 0xffb457, round(165. * (1. - f)));
        if j % 3 == 0 {
            line(c, lerp(p, end, 0.4), end, 1, tint);
        } else {
            c.rect(end.0, end.1, 1, 1, tint);
        }
    }
    // Plasma arcs loop between two active regions. Multiple shorter,
    // counter-rotating streams make the fringe boil.
    for i in 0..28 {
        let a = i as f32 * 2.33 + t * 0.79;
        let b = (a + 3. * t).sin() * 0.49;
        let loop_path = curve::<25>(|u| {
            let theta = a + u * b + 0.15 * (u * TAU).sin();
            let distance = r + arc(u) * (7. + 6. * (i as f32 * 0.43 + t * 11.).sin());
            ellipse(sun, theta, distance + arc(u) * 6., distance, 0.)
        });
        ribbon(c, &loop_path, 3, 0xe44428);
        ribbon(c, &loop_path, 1, 0xffb053);
    }
    let radius = round(r);
    let colors = [
        0xcd3f1f, 0xf46223, 0xff8526, 0xffa32e, 0xffc841, 0xffdf67, 0xffec94, 0xfff4bb,
    ];
    for x in -radius..=radius {
        for y in -radius..=radius {
            let d = (x * x + y * y) as f32;
            if d > r * r {
                continue;
            }
            let noise = ((x * 67 + y * 31 + x * y * 7) % 19) as f32 * 0.053;
            let h = x as f32 * 0.37 + y as f32 * 0.29 + t * 8.;
            let v = (x as f32 * 0.45 - t * 3. + (y as f32 * 0.35).sin() * 1.9).sin();
            let tone = round(5. - 3. * d / (r * r).max(1.) + noise + h.sin() + v);
            c.rect(
                sun.0 + x,
                sun.1 + y,
                1,
                1,
                colors[tone.clamp(0, 7) as usize],
            );
        }
    }
    ring(c, sun, radius, radius, 1, FLARE);
    let focus = (274 + round(20. * ease(ramp(t, 0.2, 0.63))), 27);
    for sign in [-1, 1] {
        for j in 0..5 {
            let d = sign * (11 + j * 23);
            let x = 236 + d;
            let y = 66 - j * j * 2 + round((t * 8. + j as f32).sin() * 2.);
            let m = (x, y);
            let angle = sign as f32 * (-0.14 - 0.15 * j as f32)
                + 0.7 * (1. - out(ramp(t, 0., 0.44)))
                + 0.1 * (t * 16. + j as f32).sin();
            let quad = |w: f32, h: f32| {
                let a = polar(m, angle, w);
                let b = polar(m, angle, -w);
                [
                    polar(a, angle + FRAC_PI_2, h),
                    polar(b, angle + FRAC_PI_2, h),
                    polar(b, angle - FRAC_PI_2, h),
                    polar(a, angle - FRAC_PI_2, h),
                ]
            };
            line(c, sun, m, 1, 0xffba5e);
            if t > 0.16 {
                line(c, m, lerp(m, focus, out(ramp(t, 0.16, 0.38))), 1, FLARE);
            }
            for (w, h, col) in [
                (12., 7., 0x571c32),
                (11., 6., 0xffb352),
                (10., 5., 0x232e56),
            ] {
                facet(c, &quad(w, h), col);
            }
            let [a, b, d, e] = quad(9., 4.);
            facet(c, &[a, b, d, e], 0x4278ae);
            facet(c, &[a, d, e], 0x9bd5e9);
            path(c, &[b, d, e], 1, ICE);
            for f in [0.25, 0.5, 0.75] {
                line(c, lerp(a, b, f), lerp(e, d, f), 1, 0x285183);
            }
            line(c, lerp(a, e, 0.5), lerp(b, d, 0.5), 1, 0x337198);
            let p = lerp(a, d, (t * 4. + j as f32 * 0.1).fract());
            star(c, p, 2, FLARE);
        }
    }
    let aim = ramp(t, 0.25, 0.44);
    let end = lerp(focus, (369, 51), aim);
    for (w, col) in [(6, 0xf67a33), (4, AMBER), (2, SNOW)] {
        ribbon(c, &curve::<18>(|q| lerp(focus, end, q)), w, col);
    }
    glint(c, focus, round(10. * aim), FLARE);
}
