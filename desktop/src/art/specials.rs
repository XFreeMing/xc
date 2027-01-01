//! Contact arcs, improvised classroom weapons and the larger relic props.
use super::*;

pub(super) fn element(c: &mut Image, center: Pt, e: usize, t: f32, scale: f32) {
    if !(0.0..0.92).contains(&t) {
        return;
    }
    let col = TINT[e];
    let (x, y) = center;
    for i in 0..8 {
        let a = (i as f32 * 2.4 + 0.5).sin() * 1.42 - FRAC_PI_2;
        let k = ramp(t, 0., 0.59 + (i * 11 % 8) as f32 * 0.045);
        if k >= 1. {
            continue;
        }
        let r = scale * (20. + (i * 31 % 17) as f32);
        let d = round((1. - k) * 5.);
        let (px, dy) = polar(center, a, out(k) * r);
        let py = dy + round(k * k * 21.);
        match e {
            0 => {
                c.oval(px, py, d, d + 1, FIRE);
                c.line(
                    px,
                    py,
                    px + round((t * 13. + i as f32).sin() * 3.),
                    py - d * 2,
                    d / 2 + 1,
                    FIRE,
                );
                c.oval(px, py + 1, d / 2, d, GOLD);
            }
            1 if i % 2 == 0 => bolt(
                c,
                (px, py),
                polar(center, a, out(k) * r * 0.65),
                t * 17. + i as f32,
                col,
            ),
            2 => shard(c, (px - d, py + d), (px + d, py - d * 2), d / 2, CYAN),
            3 => leaf(c, (px, py), a + 6. * k, d, col),
            4 => star(c, (px, py), d + 1, GOLD),
            5 => {
                c.oval(px, py, d, d, INK);
                c.rect(px, py, d, 1, col);
            }
            _ => star(c, (px, py), d, LIGHT),
        }
    }
    let r = round(out(ramp(t, 0., 0.81)) * 32. * scale);
    if t < 0.55 {
        ring(c, (x, y + 21), r, 3 + r / 8, 1, col);
    }
}

// An accelerating curved sweep with a tapered trailing edge.
fn slash(c: &mut Image, center: Pt, r: i32, rotation: f32, span: f32, width: f32, col: Color) {
    for i in 0..=74 {
        let t = i as f32 / 74.;
        let a = rotation + span * (t - 0.5);
        let w = round(width * arc(t));
        let point = |d| polar(center, a, (r + d) as f32);
        line(c, point(-w), point(w / 2), 2, mix(col, DARK, 75));
        line(c, point(-w * 3 / 4), point(w / 2), 2, col);
        line(c, point(0), point(w / 3), 1, LIGHT);
    }
}

pub(super) fn melee(c: &mut Image, id: u8, p: f32, after: f32) {
    let col = gear::trail_color(id);
    let t = ramp(p, 0.15, 1.);
    let x = 200 + round(90. * t * t);
    // Start at the moving grip. The streak must stay in front of the face.
    let grip = 180 + round(80. * ramp(0.44 * (0.39 + 0.61 * p), 0.24, 0.44).powi(2));
    let center = (x - 31, 91);
    let a = PI * (t - 1.) + after * 2.;
    let r = round(9. * (1. - ramp(after, 0., 0.53)));
    if r == 0 {
        return;
    }
    // New melee props inherit a motion, but keep their own sprite and tint.
    let motion = if id < gear::GENERATED {
        id
    } else {
        match weapon(id).pattern {
            Pattern::Thrust => 1,
            Pattern::Smash => 4,
            _ => 0,
        }
    };
    match motion {
        0 | 2 | 3 | 5 | 12 => {
            slash(c, center, 34, a, 2.32, r as f32, col);
            match id {
                2 => {
                    for j in 0..4 {
                        leaf(c, (x - j * 10, 76 + j * 8), a * 2., 5, GREEN);
                    }
                }
                3 => {
                    for j in 0..5 {
                        shard(c, (x - 12 * j, 96), (x - 12 * j + 7, 84), 2, CYAN);
                    }
                }
                5 => {
                    slash(c, center, 26, a - 0.1, 2.6, 4., GOLD);
                    ring(c, (x - 8, 88), 12, 12, 2, LIGHT);
                }
                12 => {
                    ring(c, center, 34, 34, 1, CYAN);
                    slash(c, center, 35, a + PI, 2.3, 6., CYAN);
                }
                _ => star(c, polar(center, a + 0.67, 35.), r + 2, GOLD),
            }
        }
        1 | 7 | 14 => {
            for i in -1i32..=1 {
                let h = if id == 7 { 12 } else { 5 };
                let end = (x - i.abs() * 4, 88 + i * h);
                let start = (grip + 9, 97 - i * 2);
                ray(c, start, end, if i == 0 { 4 } else { 1 }, col);
                if id == 1 {
                    bolt(c, start, end, p * 7. + i as f32, PURPLE);
                }
                if id == 7 {
                    shard(c, (end.0 - 13, end.1), end, 4, CYAN);
                }
                if id == 14 {
                    star(c, end, r / 2 + 1, GOLD);
                }
            }
        }
        4 | 9 | 10 | 15 => {
            let q = (x, 47 + round(57. * t * t));
            let tilt = if id == 9 { 0.62 } else { 0. };
            slash(c, (x - 24, 98), 38, a + tilt - 0.52, 2.11, 6., col);
            for i in -2..=2 {
                let tail = (q.0 + i * 4 - 13, q.1 - 32 + i * 2);
                if id == 10 {
                    bolt(c, tail, q, 7. * p, col);
                } else {
                    ray(c, tail, (q.0 + i * 4, q.1), 1, col);
                }
            }
            gear::echo(c, id, q, 1.67 * t + tilt, 0.85);
            if after > 0. {
                for i in -3i32..=3 {
                    let (x, y) = (x + round(14. * out(after * 1.6)) * i, 115);
                    shard(
                        c,
                        (x, y),
                        (x + i * 2, y - r * (4 - i.abs())),
                        4,
                        if id == 4 { FIRE } else { col },
                    );
                }
            }
        }
        6 | 13 | 16 => {
            let q = (x, 85 + round(8. * (t * PI + 0.8).sin()));
            let pivot = if id == 16 { (x - 8, 65) } else { (x - 12, 89) };
            ray(c, (grip + 9, 95), pivot, r / 2, col);
            line(c, pivot, q, r, INK);
            if id == 6 {
                slash(c, (x - 9, 88), 12, a + 0.84, 4.1, 5., INK);
            }
            if id == 13 {
                splash(c, q, t * 0.69, INK, 12, 26.);
            }
            c.oval(q.0, q.1, r, r, INK);
        }
        8 => {
            let mut prev = (grip + 6, 96);
            for i in 1..=9 {
                let q = (
                    grip + 6 + (x - grip) * i / 9,
                    86 + round((i as f32 * 0.94 - p * 13.).sin() * 9.),
                );
                ray(c, prev, q, 2, PURPLE);
                orb(c, q, 2, LIGHT);
                prev = q;
            }
        }
        11 => {
            for i in [-1, 0, 1] {
                slash(
                    c,
                    (center.0 + i * 7, center.1 - i * 4),
                    37,
                    a + 0.24,
                    1.9,
                    3.,
                    GREEN,
                );
            }
        }
        17 => {
            let q = (207 + round(87. * t), 87 - round(30. * arc(t)));
            let mut prev = MUZZLE;
            for i in 1..=15 {
                let mut next = lerp(MUZZLE, q, i as f32 / 15.);
                next.1 += round(5. * (t * 14. + i as f32 * 0.58).sin());
                line(c, prev, next, 3, INK);
                line(c, prev, next, 1, LIGHT);
                prev = next;
            }
            for i in 0..8 {
                shard(c, q, polar(q, PI * i as f32 / 4. + t * 12., 15.), 3, GREEN);
            }
            orb(c, q, 9, GREEN);
        }
        _ => unreachable!(),
    }
}

fn great_blade(c: &mut Image, p: f32, gold: bool) {
    let t = ease(ramp(p, 0., 0.93)) * (1. - ease(ramp(p, 1.31, 2.11)));
    if t <= 0. {
        return;
    }
    let base = (191, 97);
    let a = -1. + 1.06 * ease(ramp(p, 0., 1.08));
    let length = t * if gold { 241. } else { 273. };
    let tail = polar(base, a, length);
    let h = if gold { 8 } else { 6 };
    for i in -h..=h {
        let dy = |q: Pt| polar(q, a + FRAC_PI_2, i as f32);
        let col = if i == -h || i == h {
            DARK
        } else if i >= h - 2 {
            LIGHT
        } else if gold {
            if i < 0 { GOLD } else { FIRE }
        } else if i < 0 {
            0x4688bc
        } else {
            CYAN
        };
        let q = if gold {
            tail
        } else {
            polar(tail, a, -((h - i) * 2) as f32)
        };
        line(c, dy(base), dy(q), 2, col);
    }
    line(c, base, tail, 2, LIGHT);
    for j in 0..=if gold { 6 } else { 1 } {
        let q = polar(
            base,
            a,
            if gold {
                length * j as f32 / 6.
            } else {
                12. + j as f32 * 4.
            },
        );
        let edge = if gold { 10. } else { 16. - j as f32 * 4. };
        line(
            c,
            polar(q, a + FRAC_PI_2, edge),
            polar(q, a - FRAC_PI_2, edge),
            4,
            if gold { GOLD } else { FIRE },
        );
        star(c, q, 5, LIGHT);
    }
    for j in 0..12 {
        let k = (p * 1.3 + j as f32 / 12.).fract();
        let q = polar(base, a, length * k);
        line(
            c,
            (q.0 - 12, q.1 - 12),
            (q.0 + 12, q.1 - 12),
            1,
            if gold { GOLD } else { PALE },
        );
    }
    star(c, tail, 13, if gold { FIRE } else { CYAN });
}
fn fireworks(c: &mut Image, p: f32, after: f32) {
    if p < 1. {
        let q = (203 + round(90. * p), 84 - round(48. * arc(p)));
        for j in 1..8 {
            let t = (p - j as f32 * 0.023).max(0.);
            star(
                c,
                (203 + round(90. * t), 84 - round(48. * arc(t))),
                9 - j,
                gear::RAINBOW[j as usize % 6],
            );
        }
        gear::echo(c, 37, q, (p - 0.5) * 0.7, 1.14 + p * 0.44);
    } else {
        for j in 0..7 {
            let f = (after - j as f32 * 0.045) * 1.45;
            if !(0.0..1.).contains(&f) {
                continue;
            }
            let q = if j == 0 {
                TARGET
            } else {
                (162 + j * 40, 41 + (j * 29) % 30)
            };
            let col = gear::RAINBOW[j as usize % 6];
            let r = if j == 0 { 61. } else { 29. };
            for i in 0..21 {
                let a = TAU * i as f32 / 21. + j as f32;
                let d = out(f) * r;
                let mut q1 = polar(q, a, d);
                q1.1 += round(f * f * 23.);
                line(c, q1, lerp(q1, q, 0.28 * (1. - f)), 2, col);
                star(c, q1, round((1. - f) * 3.), LIGHT);
            }
            if j == 0 && f < 0.52 {
                let x = q.0;
                c.oval(x, 86, 19, 19, GOLD);
                c.oval(x, 83, 17, 15, 0xffed60);
                c.rect(x - 8, 78, 3, 6, DARK);
                c.rect(x + 6, 78, 3, 6, DARK);
                c.oval(x, 92, 8, 5, DARK);
                c.rect(x - 9, 86, 19, 5, 0xffed60);
                c.rect(x - 4, 94, 8, 2, PINK);
            }
        }
    }
}
fn vortex(c: &mut Image, q: Pt, p: f32, dark: bool) {
    let v = ramp(p, 0., 0.8) * (1. - ramp(p, 1.5, 2.38));
    let (x, y) = q;
    let r = round(27. * v);
    if dark {
        ring(c, q, r + 4, r + 4, 4, PURPLE);
        c.oval(x, y, r, r, 0x130d2b);
        ring(c, q, r * 2, r / 3, 2, CYAN);
    } else {
        gear::echo(c, 40, q, 0., 0.95);
    }
    for j in 0..34 {
        let d = (j as f32 * 0.19 + p * 0.8).fract();
        let a = p * 6. + j as f32 * 0.73;
        let q = if dark {
            polar(q, a, (r as f32 + 54. * (1. - d)) * v)
        } else {
            (
                x + round((9. + d * 30.) * a.cos() * v),
                111 - round(d * v * 74.),
            )
        };
        if dark {
            leaf(
                c,
                q,
                a + FRAC_PI_2,
                3 + j % 6,
                if j % 3 == 0 { LIGHT } else { PURPLE },
            );
        } else {
            line(
                c,
                q,
                (q.0 + round(a.sin() * 13.), q.1 - 1),
                2,
                if j % 2 == 0 { GREEN } else { LIGHT },
            );
        }
    }
}

pub(super) fn cast(c: &mut Image, v: Volley, p: f32, after: f32) {
    let id = v.id;
    let w = weapon(id);
    let t = p.min(1.);
    let q = lerp(MUZZLE, TARGET, t);
    let (x, y) = q;
    let f = ramp(p, 0., 0.75) * (1. - ramp(after, 0.15, 0.75));
    if f <= 0. && after > 0. {
        return;
    }
    let col = w.color;
    match id {
        18 => projectiles::arrows(c, id, p, 1),
        19 => projectiles::arrows(c, id, p, 3),
        20 | 25 | 35 => {
            let count = if id == 20 {
                3
            } else if id == 25 {
                9
            } else {
                21
            };
            for i in 0..count {
                let k = p - i as f32 / count as f32 * 1.15;
                if !(0.0..1.51).contains(&k) {
                    continue;
                }
                let (a, b) = lerp(MUZZLE, TARGET, k);
                let b = b + round((k * 7. + i as f32 * 2.).sin() * if id == 35 { 7. } else { 12. });
                if id == 25 {
                    let r = (i * 5) % 7 + 3;
                    ring(c, (a, b), r, r, 2, 0x51b4ff);
                    c.rect(a - r / 2, b - r / 2, 3, 2, PALE);
                } else if id == 20 {
                    orb(c, (a, b), 6, GOLD);
                    star(c, (a + 3, b - 4), 4, LIGHT);
                } else {
                    ray(c, (a - 13, b), (a, b), 2, gear::RAINBOW[i as usize % 6]);
                }
            }
        }
        21 | 33 => {
            let q = lerp(MUZZLE, TARGET, t * (1. - ease(ramp(after, 0.27, 0.73))));
            for i in 0..18 {
                let (x, y) = lerp(MUZZLE, q, i as f32 / 18.);
                if id == 21 {
                    ring(
                        c,
                        (x, y),
                        3,
                        7,
                        1,
                        if i % 2 == 0 { LIGHT } else { 0x864f5a },
                    );
                } else {
                    c.rect(x, y - 6, 6, 12, if i % 3 == 0 { GOLD } else { 0x7238bf });
                }
            }
            if id == 33 {
                bolt(c, MUZZLE, q, p * 23., PURPLE);
            }
            gear::echo(c, id, q, FRAC_PI_2, 1.3);
        }
        22 | 32 => {
            for i in -1i32..=1 {
                if i == 0 && id == 32 {
                    continue;
                }
                slash(
                    c,
                    (x - 21, y + 9 * i),
                    26,
                    i as f32 * (0.2 + 0.44 * t),
                    1.8,
                    7. * f,
                    col,
                );
            }
        }
        23 | 28 => {
            if id == 23 {
                bolt(c, MUZZLE, q, p * 15., PURPLE);
            }
            for i in 0..4 {
                if id == 28 {
                    let v = (p - 0.68 - i as f32 * 0.19) * 2.;
                    if (0.0..1.).contains(&v) {
                        let end = (284 + 9 * i, 98);
                        bolt(c, (end.0 + 11, 20), end, v * 15., PURPLE);
                        ring(c, end, round(41. * v), round(9. * v), 2, LIGHT);
                    }
                } else {
                    let a = x - i * 16;
                    let b = y - round(12. * (p * 4. + i as f32).sin());
                    c.oval(a, b, 4, 3, PURPLE);
                    c.rect(a + 2, b - 12, 2, 12, PALE);
                    c.rect(a + 2, b - 12, 6, 2, PALE);
                }
            }
        }
        24 => {
            for i in 0..6 {
                orb(
                    c,
                    (x - 11 * i, y + round(6. * (p * 4. + i as f32).sin())),
                    6,
                    0xff364a,
                );
            }
            star(c, (x + 4, y - 5), 5, CYAN);
        }
        26 => {
            gear::echo(c, id, q, p * TAU, 1.);
            bolt(c, (x - 39, y), q, 15. * p, col);
            ring(c, q, 25, 7, 1, CYAN);
        }
        27 | 34 => {
            for j in 0..if id == 27 { 1 } else { 8 } {
                let k = (p - j as f32 * 0.127).clamp(0., 1.);
                let q = lerp((219 + j * 15, 16), (293 + j * 13, 91), k);
                if k > 0. && k < 1. {
                    ray(c, (q.0 - 24, q.1 - 27), q, 3, GOLD);
                    star(c, q, if id == 27 { 16 } else { 8 }, LIGHT);
                }
                if k == 1. {
                    splash(c, q, (p - 1. - j as f32 * 0.127) * 2., GOLD, 7, 26.);
                }
            }
        }
        29 => {
            ray(c, MUZZLE, q, 3, CYAN);
            gear::echo(c, id, q, FRAC_PI_2, 1.25);
            for i in 0..7 {
                ring(c, (x - 8 * i, y + 9), 6, 4, 1, PALE);
            }
        }
        30 | 41 => {
            let n = if id == 41 { 13 } else { 28 };
            for i in (0..n).rev() {
                let k = (p + i as f32 / n as f32).fract() * t;
                let (x, y) = lerp(MUZZLE, TARGET, k);
                let y = y + round((i as f32 * 8.6 + p * 12.).sin() * k * 13.);
                let r = round(f * (6. + 5. * k));
                c.oval(x, y, r, r, FIRE);
                c.oval(x + 1, y + 1, r * 2 / 3, r * 2 / 3, GOLD);
            }
            if id == 41 {
                orb(c, q, round(16. * f), FIRE);
                star(c, q, 10, GOLD);
            }
        }
        31 => {
            let q = (x, y - round(30. * arc(t)));
            ray(c, (q.0 - 32, q.1 + 3), q, 6, FIRE);
            gear::echo(c, id, q, 0.6 + 1.86 * t, 1.2);
        }
        36 | 42 => great_blade(c, p, id == 42),
        37 => fireworks(c, p, after),
        38 => {
            bolt(c, (180, 59), q, p * 18., PURPLE);
            gear::echo(c, id, (x, y - 14), p * TAU, 1.3);
            bolt(c, (x, y - 22), (x + 16, 111), p * 18., CYAN);
        }
        39 | 40 => vortex(c, (x, 77), p, id == 39),
        43 => {
            gear::echo(c, id, (224, 61), 0., 1.4);
            mountains(c, x, f);
        }
        44 => {
            gear::echo(c, id, (234, 57), PI * t, 1.1);
            for j in 0..19 {
                let d = (p + j as f32 * 0.136).fract();
                let x = 249 + 19 * j % 107;
                let y = 30 + round(76. * d);
                shard(c, (x + 4, y - 9), (x, y + 4), 3, CYAN);
            }
        }
        45 => {
            for i in 0..6 {
                let a = 1.9 + i as f32 * 0.29;
                let point = polar((295, 91), a - PI, 52. * (1. - t) + 16.);
                gear::echo(c, 45, point, a, 0.88);
                bolt(c, (point.0, 33), point, p * 15., PURPLE);
            }
        }
        46 => system(c, q, p),
        47 => erase(c, p, 47),
        _ => unreachable!(),
    }
}

pub(super) fn mountains(c: &mut Image, x: i32, t: f32) {
    let h = round(54. * t);
    for i in -3i32..=3 {
        let a = x + i * 12;
        let top = 111 - h * (5 - i.abs()) / 5;
        let b = a + 4 * i;
        shard(
            c,
            (a, 115),
            (b, top),
            10,
            if i % 2 == 0 { INK } else { 0x6063a8 },
        );
        c.line(a - 9, 114, b, top, 2, INK);
        c.rect(b - 2, top + 3, 5, 3, LIGHT);
    }
    for i in 0..17 {
        let t = ((i * 43 % 23) as f32 * 0.14 + t).fract();
        let xx = x - 45 + i * 6;
        let y = 112 - round(h as f32 * t);
        c.oval(xx, y, 1 + i % 4, 2 + i % 3, INK);
    }
}
fn system(c: &mut Image, q: Pt, p: f32) {
    let v = ramp(p, 0., 0.43) * (1. - ramp(p, 1., 2.));
    for j in 0..3 {
        let r = round((21. + j as f32 * 12.) * v);
        let a = p * 6. + TAU * j as f32 / 3.;
        let col = [CYAN, PINK, GOLD][j];
        ring(c, q, r, r / 2, 1, col);
        orb(
            c,
            (
                q.0 + round(a.cos() * r as f32),
                q.1 + round(a.sin() * r as f32 * 0.5),
            ),
            6,
            col,
        );
    }
    star(c, q, round(15. * v), GOLD);
}
fn erase(c: &mut Image, p: f32, id: u8) {
    if p > 1.87 {
        return;
    }
    let end = 198 + round(101. * p);
    for i in 0..16 {
        let yy = 56 + i * 4;
        let width = round((p * 38. + i as f32 * 1.5).sin() * 6.) + 26;
        let col = if i % 3 == 0 { 0xffedcd } else { LIGHT };
        c.rect(end - width, yy, width, 2, col);
        c.rect(end - width - 5 - i % 4 * 6, yy, 4, 2, col);
    }
    gear::echo(
        c,
        id,
        (end, 82),
        if id == 47 { 0.42 } else { 0. },
        if id == 47 { 1.9 } else { 1.28 },
    );
    splash(c, (end, 107), (p * 1.4).fract(), PALE, 9, 24.);
}

pub(super) fn toy(c: &mut Image, id: u8, p: f32, after: f32) {
    if after >= 0.9 {
        return;
    }
    let t = p.min(1.);
    let (x, y) = lerp(MUZZLE, TARGET, t);
    let f = 1. - ramp(after, 0.32, 0.89);
    match id {
        58 => {
            let q = if p <= 0.49 {
                (x, 103 - round(arc((p * 4.1 + 0.19).fract()) * 20.))
            } else {
                (x, 87 - round(52. * arc(ramp(p, 0.49, 1.))))
            };
            c.rect(309, 56, 3, 38, PALE);
            c.rect(283, 80, 28, 4, FIRE);
            for j in 0..5 {
                c.line(284 + j * 6, 84, 289 + j * 4, 96, 1, LIGHT);
            }
            gear::echo(c, id, q, p * 4. * PI, 0.83);
        }
        75 => {
            c.rect(203, 115, 113, 2, CYAN);
            for i in 0..4 {
                let k = ramp(p, 0.96 + i as f32 * 0.036, 1.82);
                let (x, y) = (294 + i * 8 + round(35. * k), 108 - round(57. * arc(k)));
                line(c, (x, y), polar((x, y), k * 7. - FRAC_PI_2, 14.), 5, LIGHT);
                c.oval(x, y, 4, 7, PALE);
                c.rect(x - 3, y - 6, 7, 2, FIRE);
            }
            gear::echo(c, 75, (x, 100), -0.19 * p, 1.1);
        }
        93 => {
            if t < 1. {
                gear::echo(c, 93, (x, y - round(44. * arc(t))), p * TAU, 1.);
            } else {
                for i in -1..=1 {
                    let x = 298 + i * 30;
                    let v = ramp(after, 0., 0.43);
                    let yy = 107 - round(40. * v) + 8 * i;
                    c.rect(x - 3, yy, 7, 107 - yy, FIRE);
                    c.oval(x, yy, round(16. * f), round(12. * f), GOLD);
                    c.oval(x, yy - 5, round(12. * f), round(7. * f), LIGHT);
                }
            }
        }
        111 => erase(c, p, id),
        131 => {
            gear::echo(c, id, (230, 61), (p * 14.).sin() * 0.65, 1.38);
            for n in 0..4 {
                let k = (p * 0.66 + n as f32 * 0.25).fract();
                slash(c, (228, 72), round(118. * k), 0., 1.45, 4. * f, GOLD);
            }
        }
        132 => {
            gear::echo(c, id, (258, 48), 0., 1.7);
            for i in 0..5 {
                let k = p - i as f32 * 0.21;
                if (0.49..1.08).contains(&k) {
                    let start = (248 + i * 6, 54);
                    bolt(c, start, (273 + i * 11, 117), k * 21., PURPLE);
                    ring(c, start, round(34. * k), round(30. * k), 2, GOLD);
                }
            }
        }
        133 => {
            let q = (x, 85 - round(36. * arc(t)));
            gear::echo(c, id, q, 0.4 - 0.8 * t, 1.76 * f);
            for j in 0..22 {
                let k = (p * 1.2 + j as f32 * 0.32).fract();
                let x = x + j * 7 - 74;
                let h = round((8. + after * 75.) * arc(k) * f);
                c.rect(x, 114 - h, 8, h, 0x319edd);
                c.oval(x, 114 - h, 6, 4, PALE);
            }
        }
        134 => {
            gear::echo(c, 134, (214, 88), 0.67 - t, 1.1);
            let q = (x, 78 - round(41. * arc(t)));
            if t < 1. {
                orb(c, q, 16, FIRE);
                star(c, q, 12, GOLD);
            } else {
                let r = round(34. * f);
                c.oval(294, 100, r + 7, 15, LIGHT);
                c.oval(314, 86, r, 17, LIGHT);
                c.oval(278, 84, 12, 15, LIGHT);
                orb(c, (295, 86), r / 2, GOLD);
            }
        }
        135 => {
            gear::echo(c, id, (205, 74), 1.12 * t, 1.31);
            vortex(c, (x, 81), p, false);
        }
        136 => system(c, (x, 73), p),
        137 => {
            for i in 0..3 {
                let a = 244 + i * 24;
                let k = ramp(p, 0.08 + i as f32 * 0.28, 0.38 + i as f32 * 0.28);
                if k == 0. {
                    continue;
                }
                let yy = if i == 1 { 29 } else { 51 };
                let point = lerp((a, yy), (a, 86), k);
                line(c, (a, yy), point, 7, INK);
                if i == 2 {
                    line(c, (244, 86), point, 6, INK);
                }
                if k < 1. {
                    gear::echo(c, 137, (point.0 + 7, point.1 - 9), 3.63, 1.3);
                }
            }
            if p >= 0.96 {
                mountains(c, 300, f);
            }
        }
        143 => {
            gear::echo(c, 143, (226, 52), (p * 9.).sin() * 0.17, 1.32);
            for i in 0..29 {
                let t = (p + i as f32 * 0.071).fract();
                let (x, y) = (239 + (i * 73) % 132, 22 + round(93. * t));
                let w = round((t * 12. + i as f32).cos().abs() * 6.);
                c.rect(x - w, y, w * 2, 11, LIGHT);
                for j in 1..=3 {
                    c.rect(x - w + 1, y + 2 * j, w * 2 - 2, 1, 0x8ba6cd);
                }
                c.rect(x - 1, y + 7, 2, 2, FIRE);
            }
        }
        _ => unreachable!("unhandled toy {id}"),
    }
}
