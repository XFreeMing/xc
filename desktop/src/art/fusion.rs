//! Team members send a colored spark and a recognizable weapon silhouette
//! from their actual slot. Three correct answers summon the core technique,
//! five add a field-wide pass. Higher tiers stage the elemental technique
//! in front of their own animated sky.
use super::*;
use crate::armory::COMBOS;

pub(super) fn gather(c: &mut Image, v: Volley) {
    let u = v.u;
    let [first, second] = COMBOS[v.plan.combo].elements.map(|e| TINT[e]);
    let strength = ease(ramp(u, 0., 0.3)) * (1. - ease(ramp(u, 0.62, 0.96)));
    // A twilight plate behind the party preserves faces and the HUD.
    let depth = match v.level {
        3 => 80.,
        5 => 135.,
        8 => 161.,
        13 => 193.,
        34.. => 235.,
        _ => 217.,
    };
    let fade = round(depth * strength) as u16;
    let horizon = match v.level {
        55 => 0x19468c,
        89 => 0x512885,
        144 => 0x983537,
        233 => 0x322359,
        377.. => 0x761b39,
        _ => mix(0x201234, first, if v.level >= 8 { 54 } else { 16 }),
    };
    for (y, row) in c.rgba.chunks_exact_mut(480 * 4).enumerate() {
        let sky = mix(0x0e0828, horizon, 255 - (y as i32 - 84).abs() * 3);
        let [_, r, g, b] = sky.to_be_bytes();
        for px in row.as_chunks_mut::<4>().0 {
            for (channel, dark) in px.iter_mut().zip([r, g, b]) {
                *channel = (((*channel as u16) * (256 - fade) + u16::from(dark) * fade) >> 8) as u8;
            }
        }
    }
    if v.level >= 8 {
        finishers::sky(c, v, first, second, strength);
    }
    if v.level == 5 && strength > 0. {
        for i in 0..56 {
            let t = (u * 1.1 + i as f32 * 0.173).fract();
            let x = (i * 137) % 478;
            let y = 112 - round(t * 100.);
            let len = round(strength * (4 + i % 7) as f32);
            if len == 0 {
                continue;
            }
            line(c, (x, y), (x + 2, y + len), 1, first);
            if i % 5 == 0 {
                star(c, (x, y), 3, LIGHT);
            }
        }
    }
}

fn dragon(c: &mut Image, x: i32, p: f32, big: bool, f: f32) -> Pt {
    let r = if big { 14. } else { 9. };
    let pos = |v: f32| {
        (
            x - round(v * if big { 177. } else { 94. }),
            77 - round((v * 10. + p * 6.).sin() * 13. + 9. * v),
        )
    };
    for i in (0..=48).rev() {
        let t = i as f32 / 48.;
        let (x, y) = pos(t);
        let d = round((1. - 0.83 * t) * r * f);
        if d <= 0 {
            continue;
        }
        c.oval(x, y, d + 2, d + 2, 0x9f1c3b);
        c.oval(x, y, d, d, FIRE);
        c.oval(x, y + d / 3, d * 2 / 3, d / 2, GOLD);
        if i % 3 == 0 {
            shard(c, (x, y - d / 2), (x - 12, y - d - 7), 3, GOLD);
            leaf(c, (x - 4, y + d + 5), 0.33, 4, GREEN);
        }
    }
    let (a, b) = pos(0.);
    if f > 0.45 {
        // Flared mane, ivory antlers, a dark brow and a projecting snout.
        for s in [-1, 1] {
            c.line(a - 5, b - 5, a - 18, b + s * 15, 4, FIRE);
            c.line(a - 8, b - 7, a - 21, b + s * 14, 2, GOLD);
        }
        c.line(a - 3, b - 9, a - 17, b - 23, 3, LIGHT);
        c.line(a - 13, b - 20, a - 13, b - 26, 2, LIGHT);
        c.rect(a - 4, b - 9, 14, 17, FIRE);
        c.rect(a + 6, b - 2, 16, 7, GOLD);
        c.rect(a + 6, b + 5, 11, 4, 0x8e193b);
        c.rect(a + 1, b - 8, 6, 5, LIGHT);
        c.rect(a + 4, b - 7, 3, 3, DARK);
        c.rect(a + 16, b - 1, 3, 2, DARK);
        c.line(a - 3, b - 13, a + 7, b - 9, 3, 0x721835);
        c.line(a + 8, b + 4, a + 23, b + 13, 2, GOLD);
    }
    (a + 20, b + 3)
}
fn thunder(c: &mut Image, x: i32, p: f32, big: bool, f: f32) {
    let spread = if big { 5 } else { 2 };
    for side in [-1, 1] {
        let center = (x + side * 32, 52);
        let r = round(16. * f);
        ring(c, center, r, r, 2, PURPLE);
        star(c, center, r / 2 + 2, LIGHT);
        bolt(c, center, (x, 82), p * 17., PURPLE);
    }
    for i in -spread..=spread {
        let k = (p * 2.5 + i as f32 * 0.278).fract();
        let top = (x + i * 21, 33 + round(9. * (i as f32 + p * 6.).sin()));
        let end = (top.0 + i * 3, 113);
        c.oval(top.0, top.1, 17, 7, 0x56339b);
        c.oval(top.0, top.1 - 4, 12, 6, 0x9057e9);
        star(c, top, 6, GOLD);
        if k < 0.61 && f > 0.23 {
            bolt(
                c,
                top,
                lerp(top, end, ramp(k, 0., 0.21)),
                k * 6.,
                if i % 2 == 0 { PURPLE } else { CYAN },
            );
            if k > 0.21 {
                ring(c, end, round(21. * k), 4, 2, GOLD);
            }
        }
    }
}
fn tsunami(c: &mut Image, x: i32, p: f32, big: bool, f: f32) {
    let span = if big { 123 } else { 73 };
    for j in 0..span {
        let s = j as f32 / span as f32;
        let h = round((1. - s).sqrt() * f * (47. + (0.23 * j as f32 + 7. * p).sin() * 7.));
        let (x, y) = (x - j, 114 - h);
        c.rect(x, y, 1, h, 0x1b3880);
        c.rect(x, y, 1, h * 3 / 4, 0x178dd8);
        c.rect(x, y, 1, h / 3, CYAN);
        c.rect(x, y - 1, 1, 3, PALE);
        if j % 9 == 0 {
            shard(c, (x, 113), (x + 15, y - 9), 5, PALE);
        }
    }
    for j in 0..12 {
        let k = (p + j as f32 * 0.084).fract();
        let q = (
            x + round(40. * k) - 16,
            111 - round(f * (27. + 54. * arc(k))),
        );
        c.oval(q.0, q.1, 6, 5, CYAN);
        c.oval(q.0, q.1 - 2, 4, 4, LIGHT);
    }
    if big && f > 0.47 {
        gear::echo(c, 133, (x - 24, 49), PI - 0.12, 1.43);
    }
}
fn blades(c: &mut Image, x: i32, p: f32, big: bool, f: f32, id: u8) {
    let n = if big { 14 } else { 8 };
    for j in 0..n {
        let t = j as f32 / n as f32;
        let r = (18. + t * 41.) * f;
        let a = p * 7. + t * 13.;
        let center = (x, 109 - round(t * 72.));
        ring(
            c,
            center,
            round(r),
            round(r / 5.),
            1,
            if j % 3 == 0 { LIGHT } else { GREEN },
        );
        let q = (x + round(r * a.cos()), center.1 + round(r * 0.23 * a.sin()));
        gear::echo(
            c,
            if j % 4 == 0 { id } else { 3 },
            q,
            a + FRAC_PI_2,
            if big { 0.78 } else { 0.58 },
        );
        if j % 3 == 0 {
            bolt(c, q, center, p * 14. + t, PURPLE);
        }
    }
}
fn meteors(c: &mut Image, x: i32, p: f32, big: bool, f: f32) {
    let n = if big { 14 } else { 7 };
    for i in 0..n {
        let k = (p + i as f32 * 0.145).fract();
        let target = (x + (i * 41) % if big { 208 } else { 135 } - 63, 116);
        let start = (target.0 - 80, 17);
        let q = lerp(start, target, k);
        ray(c, lerp(start, target, (k - 0.32).max(0.)), q, 4, FIRE);
        star(c, q, round(9. * f), GOLD);
        if k > 0.8 {
            splash(c, target, (k - 0.8) * 5., GOLD, 9, 21.);
        }
    }
    let q = (x, 74);
    let r = round(23. * f);
    ring(c, q, r + 6, r + 6, 2, GOLD);
    orb(c, q, r, FIRE);
    star(c, q, r + 4, GOLD);
}
fn ink(c: &mut Image, x: i32, p: f32, big: bool, f: f32) {
    let n = if big { 18 } else { 10 };
    for i in 0..n {
        let t = (p + i as f32 * 0.164).fract();
        let a = i as f32 * 2.4 + p * 4.;
        let q = polar((x - 14, 72), a, 77. * (1. - t) * f);
        if i % 2 == 1 {
            c.oval(q.0, q.1, 6, 3, INK);
            continue;
        }
        gear::echo(c, if i % 4 == 0 { 57 } else { 74 }, q, a - FRAC_PI_2, 0.68);
    }
    specials::mountains(c, x, f);
    if big {
        gear::echo(c, 137, (x - 15, 46), 3.9, 1.53);
    }
}

pub(super) fn release(c: &mut Image, v: Volley) {
    let u = v.u;
    let big = v.level == 5;
    // Let late-game summons land before the elemental follow-up. In
    // particular the dragon must not obscure the two competing breaths.
    let (launch, peak) = match v.level {
        34.. => (0.66, 0.75),
        8.. => (0.54, v.hit()),
        _ => (0.46, v.hit()),
    };
    let p = ramp(u, launch, peak);
    let after = ramp(u, v.hit(), 1.);
    let q = if v.level >= 34 {
        TARGET
    } else {
        lerp((210, 58), TARGET, ease(p))
    };
    let [primary, secondary] = COMBOS[v.plan.combo].elements;
    let col = TINT[primary];
    if v.level <= 5 {
        finishers::converge(c, u, col, TINT[secondary], big);
    }
    if after > 0. && v.level >= 5 {
        finishers::rupture(c, after, col, TINT[secondary]);
    }
    if u < launch {
        return;
    }
    let f = ease(p) * (1. - ease(ramp(after, 0.36, 0.97)));
    let x = q.0 + round(out(after) * if big { 45. } else { 17. });
    if f > 0.04 {
        // Fire the captain's weapon directly from the mouth, thundercloud,
        // wave crest, upper blade, falling star or calligraphy brush.
        let origin = match primary {
            0 => dragon(c, x - 9, u * 2., big, f),
            1 => {
                thunder(c, x, u * 2., big, f);
                (x, 36)
            }
            2 => {
                tsunami(c, x, u * 2., big, f);
                (x, 63)
            }
            3 => {
                blades(c, x, u * 2., big, f, v.id);
                (x, 46)
            }
            4 => {
                meteors(c, x, u * 2., big, f);
                (x, 74)
            }
            _ => {
                ink(c, x, u * 2., big, f);
                (x - 15, 46)
            }
        };
        accent(c, v, (x, 76), f, big);
        let t = ramp(u, peak - 0.03, if v.level >= 34 { 0.92 } else { 0.84 });
        if t > 0. && t < 1. {
            let size = if big { 1.18 } else { 0.94 };
            let end = (if v.level == 3 { 405 } else { 453 }, 98);
            formation::shoot(
                c,
                v.plan.lead(),
                (origin, end),
                0,
                out(t * 0.73) / out(0.73),
                size * f,
            );
        }
    }
    if after == 0. {
        star(c, q, 8, LIGHT);
    } else {
        specials::element(c, TARGET, secondary, after, if big { 1.8 } else { 1.2 });
    }
}

// Secondary techniques share the major silhouette of their first affinity.
// Their partner adds a second trajectory and a different contact element.
fn accent(c: &mut Image, v: Volley, (x, y): Pt, f: f32, big: bool) {
    let p = v.u;
    let radius = f * if big { 49. } else { 34. };
    let n = if big { 9 } else { 6 };
    let [e, s] = COMBOS[v.plan.combo].elements;
    let col = TINT[s];
    match (e, s) {
        (0, 1) => {
            let mut prev = (x, y);
            for i in 0..n {
                let q = (
                    x - i * 14,
                    y + round((i as f32 * 0.71 + p * 20.).sin() * radius * 0.54),
                );
                bolt(c, prev, q, p * 12., col);
                orb(c, q, 3, CYAN);
                prev = q;
            }
        }
        (2, 0) => {
            for i in 0..n {
                let q = (x - 53 + i * 13, 112);
                let t = (p * 3.7 + i as f32 * 0.25).fract();
                let h = round(radius * arc(t));
                shard(c, q, (q.0 + 5, q.1 - h), 4, FIRE);
                star(c, (q.0 + 6, q.1 - h), 4, GOLD);
            }
        }
        (5, 0) => {
            for i in 0..4 {
                let t = (p * 2.2 + i as f32 * 0.27).fract();
                let q = (x - 57 + i * 30, 46 + i % 2 * 14);
                line(c, (q.0 + 7, 109), q, 2, INK);
                splash(
                    c,
                    q,
                    t,
                    if i % 2 == 0 { GOLD } else { FIRE },
                    14,
                    radius * 0.56,
                );
            }
        }
        (1, 2) => {
            for i in -3..=3 {
                let q = (x + i * 21, 67 + round((p * 13. + i as f32).sin() * 16. * f));
                shard(c, (q.0, 112), q, 6, CYAN);
                ray(c, q, (x - i * 17, 121 - q.1), 1, PALE);
            }
        }
        (5, 1) => {
            for i in -2..=2 {
                let q = (x + 22 * i, 50 + i * i * 4);
                bolt(c, q, (q.0 - 15, 101), p * 16. + i as f32, col);
                star(c, q, 6, LIGHT);
            }
        }
        (2, 3) => {
            for i in 0..n {
                let a = TAU * (i as f32 / n as f32 + p);
                let q = polar((x - 12, y), a, radius * 0.91);
                gear::echo(c, 26, q, a, 0.47);
                leaf(c, (q.0 - 8, q.1 - 6), a - FRAC_PI_2, 6, GREEN);
            }
        }
        (4, 2) => {
            ring(
                c,
                (x, y),
                round(radius * 1.4),
                round(radius * 0.44),
                2,
                CYAN,
            );
            for i in 0..n {
                let a = TAU * (i as f32 / n as f32 + 1.5 * p);
                let q = (
                    x + round(a.cos() * radius * 1.4),
                    y + round(a.sin() * radius * 0.44),
                );
                shard(c, q, polar(q, a - FRAC_PI_2, 12.), 4, PALE);
            }
        }
        (3, 4) => {
            for i in 0..n {
                let t = (p * 2. + i as f32 * 0.54).fract();
                let q = (
                    x - 130 + round(213. * t),
                    39 + i * 8 + round((p * 23. + t).sin() * 9.),
                );
                gear::echo(c, 77, q, 0.37, 0.54);
                star(c, (q.0 + 10, q.1 - 5), 5, GOLD);
            }
        }
        (4, 5) => {
            let mut prev = (x - 61, 88);
            for i in 0..7 {
                let q = (
                    x - 60 + 18 * i,
                    53 + round((p * 12. + i as f32).sin() * 19.),
                );
                line(c, prev, q, 4, INK);
                line(c, prev, q, 1, LIGHT);
                star(c, q, 7, GOLD);
                prev = q;
            }
            gear::echo(c, 43, (x - 60, 89), 0., 0.94);
        }
        (a, b) if a == b => {
            // Concentric seals mark a party focused on one affinity.
            for i in 0..n {
                let a = TAU * (p + i as f32 / n as f32);
                let q = polar((x, y), a, radius);
                let end = polar((x, y), a + 0.33, radius);
                line(c, q, end, 3, col);
                line(c, q, end, 1, LIGHT);
                star(c, q, 4, col);
            }
        }
        _ => {}
    }
}
