//! Projectile choreography is expressed in units of flight time. A pellet,
//! its trail and its impact all use the same parametric path.
use super::*;
use Pattern::*;

fn trail(c: &mut Image, p: f32, path: impl Fn(f32) -> Pt, col: Color, steps: i32) {
    let mut prev = path(p);
    for i in 1..=steps {
        let q = path((p - i as f32 * 0.026).max(0.));
        line(
            c,
            prev,
            q,
            if i < 4 { 3 } else { 1 },
            if i == 1 { LIGHT } else { mix(col, DARK, 8 * i) },
        );
        prev = q;
    }
}

fn pellet(c: &mut Image, q: Pt, id: u8, col: Color, t: f32) {
    let (x, y) = q;
    match id {
        48 => {
            c.rect(x - 5, y - 3, 11, 7, 0xa14f33);
            c.rect(x - 4, y - 2, 9, 3, 0xffca89);
            c.rect(x + 4, y - 4, 2, 9, BRASS);
        }
        51 if t > 0.72 => {
            for j in 0..3 {
                let (a, b) = polar(q, j as f32 * 2.1, 3.);
                c.oval(a, b, 3, 3, 0xffeeac);
            }
            c.oval(x, y, 2, 2, GOLD);
        }
        60 | 97 | 118 => {
            leaf(c, q, 0., 6, FIRE);
            star(c, q, 4, GOLD);
        }
        61 => {
            c.line(x - 3, y, x + 4, y + 6, 4, BRASS);
            orb(c, q, 6, 0xffa2bd);
            c.oval(x + 2, y - 2, 3, 3, PALE);
        }
        62 | 78 => {
            ring(c, q, 3, 6, 2, col);
            c.rect(x - 2, y, 4, 1, LIGHT);
        }
        64 | 79 | 116 => star(c, q, 5, GOLD),
        66 => {
            c.line(x - 5, y + 4, x, y, 1, GREEN);
            c.line(x - 2, y - 2, x + 2, y + 2, 2, LIGHT);
            star(c, q, 3, PALE);
        }
        67 => {
            c.oval(x - 1, y - 3, 3, 2, PALE);
            c.oval(x, y, 5, 3, GOLD);
            c.rect(x, y - 3, 2, 7, DARK);
            c.rect(x + 3, y - 1, 1, 1, DARK);
        }
        82 | 115 => {
            star(c, q, 5, CYAN);
            for s in [-1, 1] {
                c.line(x - 3, y - 3 * s, x + 3, y + 3 * s, 1, PALE);
            }
        }
        96 | 100 => {
            c.oval(x, y, 5, 3, INK);
            c.oval(x - 2, y - 1, 4, 2, col);
        }
        119 => {
            c.rect(x - 1, y, 3, 4, LIGHT);
            c.oval(x, y - 2, 5, 3, RED);
            c.rect(x - 2, y - 4, 2, 2, LIGHT);
        }
        _ => orb(c, q, 3, col),
    }
}
const BRASS: Color = 0xb75a30;
const RED: Color = 0xf3334e;

pub(super) fn fire(c: &mut Image, v: Volley, p: f32, after: f32) {
    let id = v.id;
    let w = weapon(id);
    let col = gear::trail_color(id);
    let t = p.min(1.);
    let phase = v.u * TAU;
    match w.pattern {
        Shot(n) | Burst(n) | Helix(n) | Ricochet(n) => {
            let twist = matches!(w.pattern, Helix(_));
            let bounce = matches!(w.pattern, Ricochet(_));
            let gap = if n > 6 { 0.082 } else { 0.14 };
            for i in 0..n.max(1) {
                let k = p - i as f32 * gap;
                if !(0.0..1.28).contains(&k) {
                    continue;
                }
                if k < 0.1 {
                    star(c, MUZZLE, 6, col);
                }
                for s in 0..=u8::from(twist) {
                    let path = |r: f32| {
                        let (x, mut y) = lerp(MUZZLE, TARGET, r);
                        if twist {
                            y += round((r * TAU * 1.25).sin() * if s == 0 { 14. } else { -14. });
                        } else if bounce {
                            y = 91 - round(arc((r * 2.5 + 0.17).fract()) * 32.) + round(15. * r);
                        } else {
                            y += round((i as f32 * 5.1 + r * 5.).sin() * 4.);
                        }
                        if id == 114 {
                            y += round(18. * arc(r.min(1.)));
                        }
                        (x, y)
                    };
                    let tint = if s == 0 { col } else { PALE };
                    trail(c, k, path, tint, if bounce { 12 } else { 6 });
                    pellet(c, path(k), id, tint, k);
                }
            }
        }
        Snipe => {
            if t < 0.96 {
                let r = round(28. - 20. * t);
                line(c, MUZZLE, TARGET, 1, mix(col, DARK, 92));
                ring(c, TARGET, r, r, 2, col);
                for i in 0..4 {
                    let a = FRAC_PI_2 * i as f32;
                    ray(
                        c,
                        polar(TARGET, a, r as f32 - 5.),
                        polar(TARGET, a, r as f32 + 4.),
                        1,
                        col,
                    );
                }
                if id == 99 {
                    for i in 0..7 {
                        star(
                            c,
                            polar(TARGET, phase + i as f32 * TAU / 7., r as f32 + 5.),
                            4,
                            GOLD,
                        );
                    }
                }
                star(c, TARGET, 3, LIGHT);
            }
            if p > 0.87 && after < 0.58 {
                let end = lerp(MUZZLE, (453, 92), ramp(p, 0.87, 1.2));
                let start = lerp(MUZZLE, (438, 92), ramp(p, 1.2, 1.9));
                ray(c, start, end, 5 - round(after * 6.), col);
                star(c, end, 10, col);
                for j in 0..4 {
                    let q = (231 + j * 46, 90);
                    if q.0 < end.0 && q.0 > start.0 {
                        ring(c, q, 4, 12, 1, LIGHT);
                    }
                }
            }
            if id == 117 && (0.04..0.49).contains(&after) {
                bolt(c, (313, 9), TARGET, phase * 9., PURPLE);
            }
        }
        Scatter(n) | Split(n) => {
            let n = n.max(1);
            let split = matches!(w.pattern, Split(_));
            if split && p < 0.52 {
                let q = lerp(MUZZLE, TARGET, p);
                ray(c, MUZZLE, q, 4, col);
                orb(c, q, 10, col);
                for i in 0..6 {
                    pellet(c, polar(q, phase + i as f32 * TAU / 6., 9.), id, col, p);
                }
                return;
            }
            let start = if split {
                lerp(MUZZLE, TARGET, 0.52)
            } else {
                MUZZLE
            };
            let progress = if split { (p - 0.52) / 0.48 } else { p };
            if progress < 1.68 {
                if split {
                    splash(c, start, progress, col, 11, 24.);
                }
                for i in 0..n {
                    let f = if n == 1 {
                        0.
                    } else {
                        2. * i as f32 / (n - 1) as f32 - 1.
                    };
                    let path = |r| {
                        let (x, y) = lerp(start, TARGET, r);
                        (
                            x - round(12. * r * f * f),
                            y + round(r * f * (if split { 35. } else { 30. })),
                        )
                    };
                    let shade = if i % 2 == 0 { col } else { mix(col, LIGHT, 72) };
                    trail(c, progress, path, shade, 10);
                    pellet(c, path(progress), id, shade, progress);
                }
            }
        }
        Rocket(n) | Homing(n) => {
            let n = n.max(1);
            for i in 0..n {
                let k = i as f32 / n as f32;
                let f = p - k * 0.5;
                if f < 0. {
                    continue;
                }
                let guided = matches!(w.pattern, Homing(_));
                let end = if guided {
                    TARGET
                } else {
                    (TARGET.0 + i as i32 * 9, 94)
                };
                if f >= 1. {
                    splash(c, end, (f - 1.) * 1.8, col, 12, 31.);
                    if id == 121 && f < 1.23 {
                        bolt(c, (end.0 + 10, 21), end, phase * 6., col);
                    }
                    if id == 85 && f < 1.5 {
                        c.oval(end.0, 100, round(11. * (1.5 - f)), 6, INK);
                    }
                    continue;
                }
                let path = |r: f32| {
                    let (x, y) = lerp(MUZZLE, end, r);
                    if guided {
                        let a = k * TAU + r * 2.3;
                        (
                            x + round(30. * a.cos() * arc(r)),
                            y + round((-18. + 30. * a.sin()) * arc(r)),
                        )
                    } else {
                        (x, y - round((48. - k * 32.) * arc(r)))
                    }
                };
                let q = path(f);
                let (x, y) = q;
                trail(c, f, path, if id == 120 { CYAN } else { FIRE }, 10);
                let prev = path(f - 0.04);
                let a = ((y - prev.1) as f32).atan2((x - prev.0) as f32);
                if id == 141 {
                    leaf(c, q, a, 9, FIRE);
                    star(c, q, 4, GOLD);
                } else if id == 84 {
                    star(c, q, 8, GOLD);
                } else {
                    let tail = polar(q, a, -8.);
                    line(c, tail, q, 7, mix(col, DARK, 131));
                    line(c, tail, q, 5, col);
                    line(c, tail, q, 1, LIGHT);
                    shard(
                        c,
                        q,
                        polar(q, a, 7.),
                        3,
                        if id == 120 { ICE } else { LIGHT },
                    );
                    for s in [-1., 1.] {
                        line(
                            c,
                            tail,
                            polar(tail, a + s * 2.52, 5.),
                            2,
                            if id == 120 { CYAN } else { RED },
                        );
                    }
                    if id == 102 {
                        for s in [-1, 1] {
                            leaf(c, (x, y + s * 4), s as f32, 5, PALE);
                        }
                    }
                }
            }
        }
        Laser(n) => {
            let n = n.max(1);
            if t < 0.84 {
                orb(c, MUZZLE, round(8. * t), col);
                let p = lerp(MUZZLE, (244, 76), t);
                ray(c, MUZZLE, p, 1, col);
                if n > 1 {
                    shard(c, (p.0, 93), (p.0, 58), 6, CYAN);
                }
            } else if after < 0.39 {
                let origin = if n == 1 { MUZZLE } else { (243, 79) };
                ray(c, MUZZLE, origin, 4, col);
                for i in 0..n {
                    let offset = 2 * i as i32 - (n - 1) as i32;
                    let color = if id == 53 {
                        RED
                    } else {
                        gear::RAINBOW[(i as usize + w.element) % 6]
                    };
                    let mid = (293, 90 + offset * 7);
                    ray(c, origin, mid, 2, color);
                    ray(c, mid, (381, 80 - offset * 12), 2, color);
                    star(c, mid, 5, color);
                }
            }
        }
        Beam => {
            let r = round(12. * t * (1. - after));
            orb(c, MUZZLE, r, col);
            if p > 0.71 && after < 0.79 {
                let length = ramp(p, 0.71, 1.14) * (1. - ramp(after, 0.59, 0.79));
                let size = round(11. * length);
                let end = (
                    209 + round(153. * length),
                    85 + round(23. * (p * 5. + 1.).sin()),
                );
                if id == 140 {
                    gear::echo(c, id, (207, 69), PI, 1.45);
                }
                for i in -1..=1 {
                    let q = (end.0, end.1 + i * size);
                    ray(
                        c,
                        MUZZLE,
                        q,
                        if id == 140 { 5 } else { size / 2 },
                        if id == 140 {
                            [CYAN, GREEN, PURPLE][(i + 1) as usize]
                        } else {
                            col
                        },
                    );
                }
                for i in 0..6 {
                    let q = lerp(MUZZLE, end, (p * 2. + i as f32 / 6.).fract());
                    ring(c, q, 4, size + 6, 1, if id == 123 { INK } else { PALE });
                }
                star(c, end, size + 6, LIGHT);
                if id == 105 && after > 0. {
                    for i in 0..7 {
                        shard(c, (245 + i * 16, 117), (248 + i * 16, 104 - i * 2), 5, CYAN);
                    }
                }
            }
        }
        Rail(n) => {
            let charge = ramp(t, 0., 0.45);
            if p < 0.45 {
                orb(c, MUZZLE, round(12. * charge), col);
                for i in 0..3 {
                    ring(
                        c,
                        MUZZLE,
                        round(23. - charge * 15.) + i * 3,
                        25 - i * 4,
                        1,
                        col,
                    );
                }
            }
            if after < 0.61 {
                for s in [-1, 1] {
                    ray(
                        c,
                        (207, 89 + s * 10),
                        (213 + round(130. * charge), 89 + s * 10),
                        2,
                        col,
                    );
                }
                for i in 0..n.max(1) {
                    let f = (p - 0.45 - i as f32 * 0.23) / 0.55;
                    if !(0.0..1.75).contains(&f) {
                        continue;
                    }
                    let q = lerp(MUZZLE, TARGET, f);
                    ring(c, q, 9, 18, 2, LIGHT);
                    if id == 139 {
                        c.rect(q.0 - 8, q.1 - 8, 17, 16, 0x413593);
                        c.rect(q.0 - 6, q.1 - 6, 13, 8, PALE);
                        c.rect(q.0 - 6, q.1 + 4, 14, 2, GOLD);
                    } else {
                        orb(c, q, 10, col);
                        star(c, q, 7, LIGHT);
                    }
                    if f > 1. {
                        ring(
                            c,
                            TARGET,
                            round(20. * (f - 1.)),
                            round(38. * (f - 1.)),
                            2,
                            col,
                        );
                    }
                }
            }
        }
        Bow(n) | Bolt(n) | FanBolt(n) => arrows(c, id, p, n.max(1)),
        Magic(n) => magic(c, id, p, n.max(1)),
        Throw(n) | Disc(n) => thrown(c, id, p, n.max(1)),
        Ring => linked(c, v, p),
        Drone => drone(c, id, p),
        Blade | Thrust | Smash => specials::melee(c, id, p, after),
        Toy => {
            let path = |r: f32| {
                let (x, y) = lerp(MUZZLE, TARGET, r);
                (x, y - round(35. * arc(r) + 13. * (r * TAU).sin().abs()))
            };
            if p <= 1. {
                trail(c, t, path, col, 9);
                gear::echo(c, id, path(t), t * TAU, 0.9);
            } else {
                splash(c, TARGET, after * 1.8, col, 16, 41.);
            }
        }
        Legend => {
            // A hovering seal contracts, then drops vertically on the hit beat.
            let q = lerp((TARGET.0, 43), TARGET, ramp(t, 0.53, 1.).powi(2));
            let f = out(ramp(t, 0., 0.52)) * (1. - ramp(after, 0., 0.54));
            if f > 0. {
                let r = (28. + 12. * (1. - t)) * f;
                ring(c, q, round(r), round(r), 2, col);
                for i in 0..6 {
                    let a = phase + i as f32 * TAU / 6.;
                    let tip = polar(q, a, r);
                    line(c, tip, polar(q, a + TAU / 3., r), 1, GOLD);
                    star(c, tip, round(5. * f), LIGHT);
                }
                gear::echo(c, id, q, 0., 1.35 * f);
            }
        }
    }
}
const ICE: Color = 0x98ebff;

pub(super) fn arrows(c: &mut Image, id: u8, p: f32, n: u8) {
    let w = weapon(id);
    let col = gear::trail_color(id);
    let bow = matches!(w.pattern, Bow(_));
    let fan = matches!(w.pattern, FanBolt(_));
    if bow && p < 0.39 {
        let pull = round(11. * p / 0.39);
        for d in [-1, 1] {
            line(c, (202, 89 + 16 * d), (202 - pull, 89), 1, LIGHT);
        }
        star(c, (201 - pull, 89), 5, col);
        return;
    }
    for i in 0..n {
        let k = if bow {
            (p - 0.39) / 0.61
        } else if fan {
            p
        } else {
            p - i as f32 * 0.13
        };
        if !(0.0..1.68).contains(&k) {
            continue;
        }
        let j = 2. * i as f32 - (n - 1) as f32;
        let path = |t: f32| {
            let (x, y) = lerp(MUZZLE, TARGET, t);
            let a = if bow {
                arc(t) * (-10. + j * 4.)
            } else if fan {
                j * 3.8 * t
            } else {
                j * 2.7
            };
            (x, y + round(a))
        };
        let q = path(k);
        let rear = path(k - 0.26);
        line(c, rear, q, 3, if id == 55 { GOLD } else { col });
        line(c, rear, q, 1, LIGHT);
        shard(c, lerp(rear, q, 0.76), q, 3, col);
        for s in [-1, 1] {
            line(
                c,
                (rear.0 - 2, rear.1 + 3 * s),
                lerp(rear, q, 0.28),
                2,
                if id == 19 { PALE } else { col },
            );
        }
        if bow && w.element == 3 {
            leaf(c, (rear.0 - 5, rear.1 - 5), k * 8., 4, GREEN);
        } else if matches!(id, 107 | 126) {
            leaf(c, (rear.0 - 5, rear.1), j * 0.12, 6, col);
        } else if matches!(id, 71 | 125) && i > 0 {
            bolt(c, (q.0 - 9, q.1 - 4), q, p * 5., col);
        } else if id == 19 {
            shard(c, (rear.0, rear.1 + 6), (rear.0, rear.1 - 6), 4, INK);
        }
    }
}

fn magic(c: &mut Image, id: u8, p: f32, n: u8) {
    let col = gear::trail_color(id);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let k = p - 0.18 * (i as f32 / n as f32);
        if !(0.0..1.5).contains(&k) {
            continue;
        }
        let rain = matches!(id, 90 | 127 | 142);
        let path = |t: f32| {
            let launch = if rain {
                (294 + round(68. * a.cos()), 36 + round(12. * a.sin()))
            } else {
                polar((245, 65), a + 3. * t, 32.)
            };
            let target = if rain { (launch.0, 112) } else { TARGET };
            if t < 0.49 {
                lerp(MUZZLE, launch, ease(t / 0.49))
            } else {
                lerp(launch, target, ((t - 0.49) / 0.51).powi(2))
            }
        };
        let q = path(k);
        if k <= 1. {
            trail(c, k, path, col, 5);
            if id == 127 {
                shard(c, (q.0, q.1 - 6), q, 3, CYAN);
            } else if id == 142 {
                leaf(c, q, a + k, 5, GREEN);
            } else {
                orb(c, q, 4, col);
            }
            if id == 109 && k > 0.68 {
                bolt(c, q, TARGET, k * 29., PURPLE);
            }
            if id == 90 && k > 0.46 {
                c.oval(q.0, 37, 13, 6, INK);
            }
        } else if id == 142 {
            let h = round(26. * out(ramp(k, 1., 1.34)));
            let (x, y) = path(1.);
            c.rect(x - 1, y - h, 3, h, BRASS);
            for j in 1..=3 {
                c.oval(
                    x,
                    y - h + j * 3,
                    h / 3 + j,
                    h / 4,
                    if j % 2 == 0 { GREEN } else { 0x259361 },
                );
            }
        }
    }
}

fn thrown(c: &mut Image, id: u8, p: f32, n: u8) {
    let disc = matches!(weapon(id).pattern, Disc(_));
    let col = gear::trail_color(id);
    let mut last = None;
    for i in 0..n {
        let k = p - i as f32 * 0.15;
        if k < 0. || k > if disc { 2. } else { 1.39 } {
            continue;
        }
        let h = (i as f32 + 1.) * 9.;
        let path = |t: f32| {
            if disc {
                let a = (t - 1.) * PI;
                (
                    246 + round(53. * a.cos()),
                    82 + round((14. + h * 0.55) * a.sin()),
                )
            } else {
                let (x, y) = lerp(MUZZLE, TARGET, t);
                (x, y - round((if id == 57 { 16. } else { 6. } + h) * arc(t)))
            }
        };
        let q = path(k);
        trail(c, k, path, col, 8);
        if id == 91
            && let Some(prev) = last
        {
            bolt(c, prev, q, p * 5., col);
        }
        last = Some(q);
        let angle = if id == 57 {
            1.22 + k * 0.8
        } else if id == 92 {
            1.45
        } else {
            k * TAU * 1.65
        };
        gear::echo(c, id, q, angle, if n == 1 { 0.97 } else { 0.67 });
        if id == 73 {
            c.oval(q.0 - 9, q.1 - 7, 2, 1, DARK);
        }
    }
}

fn drone(c: &mut Image, id: u8, p: f32) {
    let col = gear::trail_color(id);
    let x = 165 + round(136. * ramp(p, 0., 2.18));
    let y = 88 - round(45. * (out(ramp(p, 0., 0.56)) - ease(ramp(p, 1.59, 2.11))));
    if p > 2.08 {
        return;
    }
    if id == 113 {
        for k in 0..13 {
            c.rect(x - 42 + k * 7, y + 10, 5, 2, GOLD);
        }
    }
    for s in 0..=i32::from(id == 130) {
        let q = (x + 87 * s, y + 4 * s);
        gear::echo(c, id, q, 0., 0.9);
        for i in 0..3 {
            let t = (p - 0.61 - 0.29 * i as f32) / 0.39;
            if (0.0..1.).contains(&t) {
                let end = lerp(q, (TARGET.0 + 6 * i - 3, TARGET.1), t);
                if id == 113 {
                    orb(c, end, 6, FIRE);
                } else {
                    ray(c, q, end, 3, col);
                    star(c, end, 5, LIGHT);
                }
            }
        }
    }
}

fn linked(c: &mut Image, v: Volley, p: f32) {
    let col = gear::trail_color(v.id);
    let mut prev = (179, 65);
    for (i, kit) in v.kits.iter().enumerate() {
        if kit.weapon == u8::MAX {
            continue;
        }
        let x = if i == 0 {
            179
        } else {
            FRONT - (i as i32 - 1) * SPACING
        };
        let q = (x, 61);
        ring(c, q, 10, 5, 2, GOLD);
        star(c, q, 5, TINT[crate::armory::role_element(kit.role)]);
        if i > 0 {
            ray(c, prev, q, 2, col);
            orb(
                c,
                lerp(q, prev, (p * 1.7 + i as f32 * 0.31).fract()),
                3,
                LIGHT,
            );
        }
        prev = q;
    }
    let start = (182, 61);
    if p < 0.55 {
        ring(c, start, round(p * 34.), round(p * 34.), 2, col);
        star(c, start, round(p * 22.), LIGHT);
    } else if p < 1.66 {
        let t = (p - 0.55) / 0.45;
        let q = lerp(start, TARGET, t.min(1.));
        let r = round(14. * (1. - ramp(p, 1., 1.66)));
        ray(c, start, q, r / 3, col);
        ring(c, q, r, r, 2, col);
        match v.id {
            76 => orb(c, q, r, INK),
            94 => {
                for y in [-6, 0, 6] {
                    leaf(c, (q.0, q.1 + y), 0., r, col);
                }
            }
            112 => {
                for j in -2..=2 {
                    shard(c, (q.0 - 6, q.1 + j * 7), (q.0 + r, q.1 + j * 7), 4, CYAN);
                }
            }
            129 => bolt(c, start, q, p * 27., PURPLE),
            138 => {
                orb(c, q, r, GOLD);
                for i in 0..7 {
                    star(c, polar(q, p + i as f32 * 0.9, 21.), 4, LIGHT);
                }
            }
            59 => star(c, q, r + 5, FIRE),
            _ => star(c, q, r + 5, col),
        }
    }
}
