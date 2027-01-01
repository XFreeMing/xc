//! Render light separately from the world. Work in captain-relative coordinates
//! until the last pass so the bloom, haze and caster arc flip with the attack.
use super::*;

#[derive(Clone, Copy)]
struct Spectrum {
    deep: Color,
    flare: Color,
    rim: Color,
}

// Skylight, discharge and reflected edge. Specific to the spell's materials,
// independent of the element vote used by combos.
fn spectrum(id: u8) -> Spectrum {
    let (deep, flare, rim) = match id {
        0 | 20 | 46 => (0x1e0919, 0xff3812, 0xffc938),
        1 | 10 | 43 => (0x100929, 0x8944ff, 0x37eaff),
        2 | 45 => (0x071535, 0x208dff, 0x75fff3),
        3 | 19 | 44 => (0x031b22, 0x0ee79a, 0xe4fb67),
        4 | 9 | 26 | 37 => (0x0b0934, 0x945aff, 0xffce59),
        5 | 27 | 30 | 33 => (0x160c28, 0x318db6, 0xffc363),
        6 | 7 | 29 | 39 => (0x090f2f, 0x2883f8, 0xff7133),
        8 | 22 | 31 | 36 => (0x1d0738, 0xff3083, 0x46d9ff),
        11 | 23 | 28 | 38 => (0x190e35, 0x9773ff, 0xffba7c),
        12 | 25 | 34 | 40 => (0x080f31, 0x03e7da, 0x9775ff),
        13 | 14 | 16 | 47 => (0x041830, 0x14bafa, 0x59ffe3),
        15 | 18 | 41 | 42 => (0x230e24, 0xf6780a, 0xffdf62),
        17 | 32 | 35 => (0x100625, 0xb661ff, 0xff8e90),
        _ => (0x260a21, 0xed2875, 0xffcc73),
    };
    Spectrum { deep, flare, rim }
}

fn flecks(c: &mut Image, id: u8, t: f32, s: Spectrum) {
    let k = i32::from(id);
    let wind = match id {
        0 | 1 | 3 | 6 | 7 | 38 | 43 | 44 => 1,
        2 | 10 | 14 | 16 | 20 | 45 | 47 => -1,
        _ => 0,
    };
    for i in 1..=154 {
        let seed = (i * 1237 + 71 * i * i + k * 73) % 997;
        let d = (i % 7 + 1) as f32;
        let p = (seed as f32 * 0.021 + (0.44 + d * 0.14) * t).fract();
        let x = (seed * 11 + round(p * (33. + d * if wind > 0 { 24. } else { 4. }))) % 490;
        let y = (i * 183 + i * i * 3 + seed + round(p * if wind < 0 { d * 13. } else { -d * 6. }))
            .rem_euclid(109);
        let col = mix(s.flare, if i % 3 == 0 { s.rim } else { SNOW }, seed % 224);
        let col = mix(s.deep, col, round(arc(p) * (98. + d * 19.)));
        if wind == 1 {
            let length = 2 + seed % 23;
            line(
                c,
                (x - length, y + length / 6),
                (x, y),
                1,
                mix(s.deep, col, 90),
            );
            c.rect(x - 2, y, 3, 1, col);
        } else if wind < 0 {
            line(
                c,
                (x, y),
                (x + seed % 4, y + seed % 7),
                1,
                mix(s.deep, col, 150),
            );
            c.rect(x, y, 1, 1, col);
        } else if i % 13 == 0 {
            let r = round(3. * arc(p));
            c.rect(x - r, y, 2 * r + 1, 1, col);
            c.rect(x, y - r - 1, 1, 2 * r + 3, col);
            c.rect(x, y, 1, 1, SNOW);
        } else {
            c.rect(x, y, 1, 1, col);
        }
    }
}

fn stream(c: &mut Image, t: f32, s: Spectrum, role: u8) {
    // The first jets originate at the captain's feet. Their upper edges
    // continue through the apparition and turn down towards the other side.
    for i in 0..5 {
        let j = i as f32 - 2.;
        let reach = ramp(t, 0.045 + 0.018 * i as f32, 0.43 + 0.012 * i as f32);
        let tail = ramp(t, 0.28 + 0.014 * i as f32, 0.58 + 0.01 * i as f32);
        if tail >= reach {
            continue;
        }
        let point = |p: f32| {
            let a = (role % 6) as f32 * 0.3 + p * 4. + j * 0.65;
            (
                176 + round(
                    126. * p - (49. + 10. * j) * arc(p) * (1. - 2. * p)
                        + (a + t * 7.).sin() * 15. * arc(p),
                ),
                110 - round((54. + j * 7.) * arc(p) + p * 19. + a.cos() * 9. * arc(p)),
            )
        };
        let trail: [Pt; 45] =
            std::array::from_fn(|n| point(reach - (reach - tail) * n as f32 / 44.));
        let col = if i % 2 == 0 { s.flare } else { s.rim };
        ribbon(c, &trail, if i == 2 { 7 } else { 2 }, mix(s.deep, col, 140));
        ribbon(c, &trail, if i == 2 { 3 } else { 1 }, col);
        if i == 2 {
            ribbon(c, &trail[..26], 1, SNOW);
        }
        for n in (0..44).step_by(6) {
            let p = trail[n];
            c.rect(p.0 + round(8. * (j + n as f32).sin()), p.1 + 3, 1, 2, col);
        }
    }
    // A grazing pool of reflected light on the bridge.
    let wave = ramp(t, 0.12, 0.57);
    for i in 0..20 {
        let x = 174 + round(130. * wave) + (i * 53 % 89) - 44;
        let y = 109 + (i * 7 % 16);
        c.rect(
            x,
            y,
            3 + (i * 133 % 27),
            1,
            mix(s.deep, s.flare, 35 + i * 6),
        );
    }
}

fn impact(c: &mut Image, id: u8, t: f32, s: Spectrum) {
    let strike = ramp(t, 0.342, 0.482);
    let after = ramp(t, 0.48, 0.83);
    if strike <= 0. || after >= 1. {
        return;
    }
    let origin = match id {
        1 | 3 | 6 | 7 | 38 | 43 | 44 => (279, 38),
        2 | 11 | 14 | 19 | 27 | 34 | 39 | 45 => (253, 51),
        0 | 5 | 16 | 17 | 31 | 33 | 36 => (271, 43),
        _ => (235, 32),
    };
    let class = match id {
        1 | 10 | 12 | 13 | 21 | 28 | 42 => 0,
        0 | 3 | 5 | 16 | 22 | 32 | 33 | 35 | 36 | 38 | 43 | 44 | 47 => 1,
        2 | 11 | 14 | 17 | 19 | 20 | 27 | 34 | 39 | 45 => 2,
        _ => 3,
    };
    let q = lerp(origin, TARGET, strike);
    if after < 0.45 {
        let fade = 1. - after / 0.45;
        match class {
            0 => {
                for d in [-1, 1] {
                    let a = lerp((origin.0 + d * 17, origin.1 + 3), q, 1. - fade);
                    bolt(
                        c,
                        a,
                        q,
                        t * 26. + d as f32,
                        if d > 0 { s.rim } else { s.flare },
                    );
                }
            }
            1 => {
                for i in 0..3 {
                    let pts: [Pt; 28] = std::array::from_fn(|n| {
                        let p = strike * (1. - fade * n as f32 / 27.);
                        let (x, y) = lerp(origin, TARGET, p);
                        (x + round(arc(p) * (10. + i as f32 * 6.)), y)
                    });
                    ribbon(c, &pts, 7 - i * 2, if i == 0 { s.flare } else { s.rim });
                    ribbon(c, &pts, 2, LIGHT);
                }
            }
            2 => {
                for j in 0..7 {
                    let x = 239 + j * 13;
                    let u = ramp(t, 0.27 + 0.021 * j as f32, 0.441 + 0.014 * j as f32);
                    let h = round((36. + ((j * 13) % 24) as f32) * u * fade);
                    if h > 2 {
                        let tip = (x + 2 * j + 7, 110 - h);
                        shard(c, (x, 110), tip, 5, s.flare);
                        line(c, (x + 2, 110), tip, 1, s.rim);
                    }
                }
            }
            _ => {
                for i in 0..5 {
                    let a = lerp(
                        (origin.0 + 23 * (i - 2), origin.1 + ((i * 19) % 17)),
                        q,
                        1. - fade,
                    );
                    let b = lerp(a, q, strike);
                    ribbon(
                        c,
                        &[b, a],
                        if i == 2 { 7 } else { 3 },
                        if i % 2 == 0 { s.rim } else { s.flare },
                    );
                    line(c, a, b, 1, LIGHT);
                }
            }
        }
        if class != 2 {
            star(c, q, round(fade * 5.), LIGHT);
        }
    }
    if after > 0. {
        let a = out(after);
        for i in 0..30 {
            let phi = (i as f32 * 2.4 + id as f32 * 0.73).rem_euclid(PI);
            let length = (19 + (i * 79 % 68)) as f32;
            let pos = |p: f32| {
                (
                    TARGET.0 + round(phi.cos() * length * p * 1.38),
                    TARGET.1 - round(phi.sin() * length * p - 36. * p * p),
                )
            };
            let tip = pos(a);
            let col = if i % 2 == 0 { s.flare } else { s.rim };
            ribbon(
                c,
                &[tip, pos((a - arc(after) * 0.25).max(0.))],
                round(3. * (1. - after)),
                col,
            );
            c.rect(tip.0, tip.1, 1, 1, SNOW);
        }
    }
}

// Accumulate light on a quarter-resolution grid. Two tent filters give the
// focused light core and a wide halo, without blurring the actual pixel art.
const STRIDE: usize = 122;
const ROWS: usize = 35;
type Light = [i32; 3];
fn blur(src: &[Light], dst: &mut [Light], step: usize) {
    for i in step..src.len() - step {
        for k in 0..3 {
            dst[i][k] = (src[i - step][k] + src[i][k] * 2 + src[i + step][k]) >> 2;
        }
    }
}

fn light_map(layer: &Image) -> Vec<Light> {
    let mut map = vec![[0; 3]; STRIDE * ROWS];
    for (y, row) in layer.rgba.as_chunks::<{ 480 * 4 }>().0.iter().enumerate() {
        for (x, &[r, g, b, a]) in row.as_chunks::<4>().0.iter().enumerate() {
            if a == 0 {
                continue;
            }
            let brightness = (i32::from(r.max(g).max(b)) - 158).max(0);
            if brightness == 0 {
                continue;
            }
            let i = (y / 4 + 1) * STRIDE + x / 4 + 1;
            for (k, ch) in [r, g, b].into_iter().enumerate() {
                map[i][k] += (brightness * i32::from(ch) * i32::from(ch)) >> 19;
            }
        }
    }
    let mut temp = vec![[0; 3]; map.len()];
    blur(&map, &mut temp, 1);
    blur(&temp, &mut map, STRIDE);
    let mut wide = map.clone();
    for _ in 0..4 {
        blur(&wide, &mut temp, 1);
        blur(&temp, &mut wide, STRIDE);
    }
    for (rgb, halo) in map.iter_mut().zip(wide) {
        for k in 0..3 {
            rgb[k] = (rgb[k] + halo[k] * 2) / 2;
        }
    }
    map
}

pub(super) fn draw(c: &mut Image, id: u8, t: f32) {
    if !(0.0..0.88).contains(&t) {
        return;
    }
    let spectrum = spectrum(id);
    let mut layer = Image::blank(480, 132);
    let story = c.width == 240;
    flecks(&mut layer, id, t, spectrum);
    if !story {
        stream(&mut layer, t, spectrum, id);
    }
    super::paint(&mut layer, id, t);
    if !story {
        impact(&mut layer, id, t, spectrum);
    }
    let map = light_map(&layer);
    let glow = ease(ramp(t, 0.02, 0.255)) * (1. - ease(ramp(t, 0.555, 0.88)));
    let power = round(glow * 256.);
    let fill = round(255. * (arc(ramp(t, 0.39, 0.60))));
    let [_, red, green, blue] = spectrum.flare.to_be_bytes();
    let hue = [i32::from(red), i32::from(green), i32::from(blue)];
    let [_, dr, dg, db] = spectrum.deep.to_be_bytes();
    let deep = [i32::from(dr), i32::from(dg), i32::from(db)];
    let w = c.width as usize;
    let x0 = if story { 116 } else { 0 };
    let y0 = if story { -9 } else { 0 };
    for (dy, line) in c.rgba.chunks_exact_mut(w * 4).enumerate() {
        let y = dy as i32 + y0;
        if !(0..132).contains(&y) {
            continue;
        }
        let y = y as usize;
        let sy = y.saturating_sub(2);
        let row = (1 + sy / 4) * STRIDE + 1;
        let fy = (sy % 4) as i32;
        let depth = 88 + (132 - y as i32).min(72) * 2;
        let horizon = (85 - (y as i32 - 67).abs()).max(0);
        for (px, dst) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = x0 + if c.flip { w - 1 - px } else { px };
            let sx = x.saturating_sub(2);
            let i = row + sx / 4;
            let fx = (sx % 4) as i32;
            let xx = (240 - x as i32).abs();
            let focus = (236 - xx).max(0);
            let at = 4 * (y * 480 + x);
            let rgba = &layer.rgba[at..at + 4];
            let luma = (i32::from(dst[0]) * 3 + i32::from(dst[1]) * 5 + i32::from(dst[2])) / 9;
            let air = ((horizon * focus) >> 9)
                + ((luma * focus) >> 11)
                + ((fill * (145 - (x as i32 - 293).abs()).max(0)) >> 10);
            let mask = if rgba[3] == 0 { 0 } else { power };
            let darken = (power * depth) >> 8;
            for k in 0..3 {
                let a = map[i][k] * (4 - fx) + map[i + 1][k] * fx;
                let b = map[i + STRIDE][k] * (4 - fx) + map[i + STRIDE + 1][k] * fx;
                let light = (a * (4 - fy) + b * fy) >> 4;
                let old = i32::from(dst[k]);
                let shade = deep[k] + ((hue[k] * air) >> 8) + ((luma * focus) >> 12);
                let world = old + (((shade - old) * darken) >> 8);
                let base = world + (((i32::from(rgba[k]) - world) * mask) >> 8);
                // Cap reflected light on solid surfaces to preserve eyes and feather detail.
                let light = if mask > 0 {
                    (light * 5 / 8).min(72)
                } else {
                    light
                };
                let bloom = (light * (256 - base).max(0) * power) >> 16;
                dst[k] = (base + bloom).clamp(0, 255) as u8;
            }
            if mask > 0 {
                dst[3] = 255;
            }
        }
    }
}
