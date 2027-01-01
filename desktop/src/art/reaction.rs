//! Short, seekable aftershocks above the defender. The lower lanes are kept
//! open for the first elemental strike and the fighters' recoil.
use super::*;
use crate::armory::Reaction;

pub(super) fn draw(c: &mut Image, v: Volley) {
    let t = match v.level {
        2 => ramp(v.u, 0.52, 0.94),
        3..=21 => ramp(v.u, 0.69, 0.98),
        34.. => ramp(v.u, 0.78, 0.99),
        _ => return,
    };
    if t <= 0. || t >= 1. {
        return;
    }
    // Cap density at the 377-hit composition even if new milestones are added.
    let rank = crate::armory::MILESTONES
        .partition_point(|&n| n <= v.level)
        .min(12) as i32;
    let s = if rank == 1 {
        0.49
    } else {
        0.64 + 0.03 * rank as f32
    };
    let pulse = s * ramp(t, 0., 0.16) * (1. - ease(ramp(t, 0.67, 1.)));
    let source = (TARGET.0 - 17, TARGET.1 - 20);
    let hub = (
        TARGET.0 + round(32. * s),
        if v.level < 34 { 48 } else { 39 },
    );
    let point = |x, y| (hub.0 + round(s * x), hub.1 + round(s * y));
    let lead = v.plan.lead();
    let first = weapon(lead.kit.weapon).color;
    let second = v
        .plan
        .voices
        .iter()
        .flatten()
        .flat_map(|m| [TINT[m.element], weapon(m.kit.weapon).color])
        .find(|&col| col != first)
        .unwrap_or_else(|| mix(first, LIGHT, 135));
    let palette = [first, second];
    match v.plan.reaction {
        Reaction::Exchange => {
            let colors = v
                .plan
                .exchange()
                .map(|pair| pair.map(|i| TINT[i]))
                .unwrap_or(palette);
            let meet = ease(ramp(t, 0., 0.58));
            for (i, col) in colors.into_iter().enumerate() {
                let side = [-1., 1.][i];
                let path = |k| point(side * (1. - k) * 78., side * arc(k) * 12.);
                let q = path(meet);
                let radius = 14. * pulse * (1. - ramp(t, 0.49, 0.65));
                if radius > 0.5 {
                    finishers::trail(c, path, meet, 0.44, 6. * pulse, col);
                    ring(c, q, round(radius), round(radius), 3, col);
                    for j in 0..6 {
                        let a = j as f32 * TAU / 6. + side * t * 9.;
                        shard(
                            c,
                            polar(q, a, radius),
                            polar(q, a + side * 0.8, radius * 0.4),
                            1,
                            col,
                        );
                    }
                    orb(c, q, round(radius * 0.35), colors[1 - i]);
                }
                let f = ramp(t, 0.53, 1.);
                if f > 0. {
                    let r = round(77. * s * out(f));
                    ring(
                        c,
                        point(0., side * f * 7.),
                        r,
                        r / 4,
                        round(pulse * 3.),
                        col,
                    );
                    star(
                        c,
                        (hub.0 + round(side * r as f32), hub.1),
                        round(6. * pulse),
                        col,
                    );
                }
            }
            star(c, hub, round(19. * s * (1. - (t - 0.56).abs() * 5.)), LIGHT);
        }
        Reaction::Prism => {
            let top = point(0., -21. * pulse);
            let low = point(0., 21. * pulse);
            let end = lerp(source, hub, ramp(t, 0., 0.23));
            if t < 0.65 {
                ray(c, lerp(source, hub, ramp(t, 0.42, 0.65)), end, 3, first);
            }
            let spread = 1 + rank / 4;
            for i in -spread..=spread {
                let f = ramp(t, 0.18 + i.abs() as f32 * 0.035, 1.);
                if f <= 0. {
                    continue;
                }
                let col = mix(first, second, 128 + i * 127 / spread);
                let tip = point(128. - i.abs() as f32 * 7., 28. * i as f32 / spread as f32);
                let q = lerp(hub, tip, out(ramp(f, 0., 0.83)));
                ray(c, lerp(hub, tip, ease(ramp(f, 0.42, 1.))), q, 1, col);
                star(c, q, round(6. * pulse), col);
            }
            shard(c, top, low, round(13. * pulse), second);
            for x in [-1., 1.] {
                let edge = point(x * 12. * pulse, -4. * pulse);
                line(c, edge, hub, 1, LIGHT);
                line(c, edge, top, 1, LIGHT);
            }
            star(c, hub, round(8. * pulse), first);
        }
        Reaction::Orbit => {
            let r = round(14. * pulse);
            c.oval(hub.0, hub.1, r, r, first);
            c.oval(hub.0 + r / 3, hub.1 - r / 4, 4 * r / 5, 4 * r / 5, DARK);
            let count = 2 + rank / 5;
            for i in 0..count {
                let path = |k: f32| {
                    let a = TAU * (i as f32 / count as f32 + k * 1.16);
                    let reach = 76. * (1. - k * 0.78);
                    point(a.cos() * reach, (a.sin() * 0.27 - a.cos() * 0.11) * reach)
                };
                let q = path(t);
                let col = palette[i as usize % 2];
                finishers::trail(c, path, t, 0.29, 6. * pulse, col);
                star(c, q, round(8. * pulse), col);
            }
        }
        Reaction::Relay => {
            let count = 4 + rank / 3;
            let mut prev = source;
            for i in 0..count {
                let f = (t - i as f32 * 0.57 / count as f32) / 0.49;
                if f <= 0. {
                    break;
                }
                let q = point(
                    148. * i as f32 / count as f32 - 31.,
                    if i % 2 == 0 { -13. } else { 14. },
                );
                let col = palette[i as usize % 2];
                if f < 1. {
                    bolt(
                        c,
                        lerp(prev, q, ramp(f, 0.59, 1.)),
                        lerp(prev, q, ramp(f, 0., 0.17)),
                        t * 28.,
                        col,
                    );
                    if f > 0.17 {
                        let burst = ramp(f, 0.17, 1.);
                        let r = round(17. * s * out(burst));
                        ring(c, q, r, r, round(3. * pulse * (1. - burst)), col);
                        star(c, q, round(10. * pulse), col);
                    }
                }
                prev = q;
            }
        }
        Reaction::Fireworks => {
            for i in 0..2 + rank / 4 {
                let k = ramp(t, i as f32 * 0.075, 0.67 + i as f32 * 0.08);
                if k <= 0. || k >= 1. {
                    continue;
                }
                let q = point(
                    [0., 57., -54., 108., 32.][i as usize],
                    if i % 2 == 0 { -5. } else { 5. },
                );
                let col = palette[i as usize % 2];
                let path = |u| {
                    let (x, y) = lerp(source, q, u);
                    (x, y - round(13. * s * arc(u)))
                };
                let f = ramp(k, 0.29, 1.);
                if k < 0.46 {
                    finishers::trail(
                        c,
                        path,
                        ramp(k, 0., 0.29),
                        0.51 * (1. - f * 4.),
                        pulse * 4.,
                        col,
                    );
                }
                if f > 0. {
                    for j in 0..14 {
                        let a = j as f32 * TAU / 14. + i as f32;
                        let petal = |u| {
                            let (x, y) =
                                polar(q, a, s * out(u) * if j % 2 == 0 { 30. } else { 19. });
                            (x, y + round(s * u * u * 10.))
                        };
                        let tip = petal(f);
                        line(c, petal(f * f), tip, 2, col);
                        star(c, tip, round(4. * s * (1. - f * f)), LIGHT);
                    }
                    star(c, q, round(10. * s * (1. - f)), GOLD);
                }
            }
        }
        Reaction::Unison => {
            for i in 0..3 + rank / 5 {
                let f = ramp(t, i as f32 * 0.105, 0.58 + i as f32 * 0.105);
                if f <= 0. || f >= 1. {
                    continue;
                }
                let q = point(-26. + 127. * ease(f), 0.);
                let h = round(29. * s * arc(f));
                let w = h / 2;
                let col = palette[i as usize % 2];
                ring(c, q, w, h, 3, col);
                ring(c, q, w, h, 1, LIGHT);
                for side in [-1, 1] {
                    star(c, (q.0, q.1 + side * h), h / 4, col);
                }
            }
        }
        Reaction::Focus => {
            let f = ramp(t, 0., 0.54);
            if f < 1. {
                for j in 0..10 {
                    let path = |k: f32| {
                        let a = j as f32 * TAU / 10. + k * 1.8;
                        point(66. * a.cos() * (1. - k), 27. * a.sin() * (1. - k))
                    };
                    finishers::trail(c, path, f, 0.5, 5. * pulse, first);
                }
            }
            let fire = ramp(t, 0.49, 1.);
            let r = round(17. * pulse * f * (1. - fire));
            orb(c, hub, r, first);
            star(c, hub, r + r / 2, second);
            if fire > 0. {
                let q = point(130. * out(fire), 0.);
                shard(
                    c,
                    point(120. * fire * fire, 0.),
                    q,
                    round(13. * s * arc(fire)),
                    first,
                );
                star(c, q, round(11. * pulse), second);
            }
        }
        Reaction::Cross => {
            for (i, col) in palette.into_iter().enumerate() {
                let k = ramp(t, 0.15 * i as f32, 0.84 + 0.15 * i as f32);
                if k <= 0. || k >= 1. {
                    continue;
                }
                let path = |u| {
                    let x = 2. * u - 1.;
                    point(x * 88., [-1., 1.][i] * x * 28. + x * x * 3.)
                };
                let end = ease(ramp(k, 0., 0.61));
                let start = ease(ramp(k, 0.53, 1.));
                finishers::trail(c, path, end, end - start, 8. * s * arc(k), col);
                star(c, path(end), round(7. * s * arc(k)), col);
            }
            star(c, hub, round(14. * s * arc(ramp(t, 0.38, 0.78))), LIGHT);
        }
    }
}
