//! Draw behind the fighters. Each role sets the launch geometry, each
//! weapon supplies a moving silhouette and emits its own kind of projectile.
use super::*;
use Formation::*;
use Pattern::*;

const HUB: Pt = (209, 49);

// Catalog IDs are stable. Two roles sharing an element and stance still
// have different highlights, orbital phases and release arcs.
fn aura(m: Voice) -> Color {
    let col = TINT[m.element];
    mix(col, gear::iridescent(m.kit.role, col), 130)
}

pub(super) fn draw(c: &mut Image, v: Volley) {
    let plan = v.plan;
    let u = v.u;
    let high = v.level >= 8;
    // Keep the middle of the high-level summon clear. Weapons fold into the
    // sky, then emerge from the same formation for the follow-up.
    let (fire, hit) = match v.level {
        2 => (0.07, 0.48 * 0.72),
        3 | 5 => (0.345, v.hit()),
        8..=21 => (0.49, v.hit()),
        _ => (0.63, 0.76),
    };
    if u >= hit {
        return;
    }
    let compact = v.level == 2;
    let spread = if high { 0.27 } else { fire };
    let rise = ease(ramp(u, 0., spread * 0.64));
    let hold = rise * (1. - ease(ramp(u, spread * 0.82, spread + 0.065)));
    let scale = match v.level {
        2 => 0.62,
        3 => 0.83,
        5 => 1.06,
        _ => 0.87,
    };
    if !compact && hold > 0.03 {
        crest(c, plan, u, hold * scale);
    }
    if high && u > spread + 0.065 && u < fire {
        return;
    }
    for (slot, m) in plan.voices.into_iter().enumerate().rev() {
        let Some(m) = m else { continue };
        let leader = slot == 0;
        if compact && leader && plan.count > 1 {
            continue;
        }
        let home = if leader {
            HOME[0]
        } else {
            FRONT - (slot as i32 - 1) * SPACING
        };
        let start = (home, 79);
        let tint = aura(m);
        let w = weapon(m.kit.weapon);
        let anchor = if compact {
            (home + 12, 75)
        } else {
            node(plan.formation, slot, scale)
        };
        if !compact && u < fire {
            let gather = ease(ramp(u, slot as f32 * 0.012, spread * 0.78));
            let path = |k| {
                let (x, y) = lerp(start, anchor, k);
                (x, y - round(arc(k) * (19. + 2. * slot as f32)))
            };
            let mut pt = path(gather);
            if gather < 1. {
                finishers::trail(c, path, gather, 0.45, 3., tint);
            } else if high {
                pt = lerp(HUB, anchor, hold);
            }
            ring(c, (home, 111), round(17. * hold), 4, 2, tint);
            let f = if high { hold } else { rise };
            if f > 0.06 {
                let radius = if leader { 21. } else { 12. };
                let r = round(radius * scale * f);
                finishers::light(c, pt, r * 2, w.color, 0.72);
                ring(c, pt, r + 2, r + 2, 1, tint);
                star(c, (pt.0 + r, pt.1), 4, LIGHT);
                let size = if leader { 1.42 } else { 0.85 };
                gear::projection(c, m.kit, pt, 0.4 + TAU * gather, size * f * scale);
            }
            continue;
        }
        if u < fire {
            continue;
        }
        let t = ramp(u, fire, hit);
        let p = if compact { t } else { ease(t) };
        let size = if compact {
            0.92
        } else if leader {
            1.22
        } else {
            0.68
        };
        shoot(
            c,
            m,
            (anchor, TARGET),
            slot,
            p,
            size * if compact { 1. } else { scale },
        );
    }
}

/// A high-level summon occupies the middle of the screen. Keep its outline
/// clear and show the party's weapons charging on the two outer edges.
pub(super) fn flanks(c: &mut Image, v: Volley) {
    let t = ramp(v.u, 0.27, 0.61);
    let energy = ease(ramp(t, 0., 0.36)) * (1. - ease(ramp(t, 0.67, 1.)));
    if energy < 0.04 {
        return;
    }
    for (i, member) in v.plan.voices.iter().enumerate() {
        let Some(m) = member else { continue };
        let side = if i % 2 == 0 { 1. } else { -1. };
        let front = i < 2;
        let id = m.kit.weapon;
        let hue = aura(*m);
        let color = gear::trail_color(id);
        let angle = t * PI + (m.kit.role as f32 * 2.4).sin() + if front { 0. } else { 1.6 };
        // Leave the first 25 rows for the classroom scoreboard.
        let x = if front { 31. } else { 81. };
        let q = (
            round(240. + side * ((x - 240.) - 16. * (1. - energy))),
            round(39. + 3. * angle.sin()),
        );
        let r = if front { 12. } else { 10. };
        let path = |k: f32| {
            let (x, y) = lerp(q, (240, 51), k);
            (x, y - round(arc(k) * (if front { 25. } else { -13. })))
        };
        let head = ramp(t, 0.29, 0.91);
        if head > 0. {
            finishers::trail(c, path, head, 0.58 * energy, 2.5 * energy, hue);
        }
        finishers::light(c, q, round(r * 2.6), color, energy * 0.66);
        ring(c, q, round(r * energy), round(r * energy), 1, hue);
        gear::projection(
            c,
            m.kit,
            q,
            side * (0.7 + angle.sin() * 0.36),
            energy * r * 0.052,
        );
    }
}

fn node(formation: Formation, i: usize, scale: f32) -> Pt {
    let (x, y) = match formation {
        Vanguard => [(26, 0), (-14, -21), (-53, 0), (-14, 21)],
        Circuit => [(0, 0), (-65, 7), (0, -35), (65, 7)],
        Bastion => [(0, -6), (-44, 5), (44, 5), (-78, -22)],
        Cyclone => [(0, 0), (-54, -19), (51, 19), (39, -28)],
        Zenith => [(0, 0), (-63, -20), (63, -20), (-101, 6)],
        Mirror => [(0, 0), (-52, 3), (52, 3), (0, -35)],
    }[i];
    (
        HUB.0 + round(x as f32 * scale),
        HUB.1 + round(y as f32 * scale),
    )
}

fn crest(c: &mut Image, plan: Choreography, u: f32, f: f32) {
    let hue = aura(plan.lead());
    let accent = weapon(plan.lead().kit.weapon).color;
    let at = |x: f32, y: f32| (HUB.0 + round(x * f), HUB.1 + round(y * f));
    finishers::light(c, HUB, round(79. * f), hue, 0.68);
    match plan.formation {
        Vanguard => {
            // Swept, layered feathers form a single forward-pointing spearhead.
            for s in [-1., 1.] {
                for j in 0..5 {
                    let k = j as f32;
                    let reach = 108. - k * 11. + 8. * (k + u * 25.).sin();
                    let root = at(67. - k * 12., s * k * 4.);
                    let tip = at(-reach, s * (13. + 6. * k));
                    shard(
                        c,
                        root,
                        tip,
                        round(7. * f),
                        if j % 2 == 0 { hue } else { GOLD },
                    );
                    star(c, tip, round(4. * f), LIGHT);
                }
                ray(c, at(-15., s * 38.), at(76., 0.), round(3. * f), accent);
            }
        }
        Circuit => {
            let mut prev = at(-105., -29.);
            for i in 0..5 {
                let q = at((i - 2) as f32 * 46., if i % 2 == 0 { -19. } else { 8. });
                let r = if i == 2 { 24. } else { 13. };
                bolt(c, prev, q, u * 31. + i as f32, hue);
                for j in 0..10 {
                    let a = TAU * (j as f32 * 0.1 + u * if i % 2 == 0 { 1. } else { -1. });
                    line(
                        c,
                        polar(q, a, (r - 2.) * f),
                        polar(q, a, (r + 4.) * f),
                        round(4. * f),
                        GOLD,
                    );
                }
                ring(c, q, round(r * f), round(r * f), 3, hue);
                ring(c, q, round((r - 3.) * f), round((r - 3.) * f), 1, LIGHT);
                orb(c, q, round(5. * f), accent);
                prev = q;
            }
        }
        Bastion => {
            for j in -5i32..=5 {
                let h = (39. - j.abs() as f32 * 3.) * if j % 2 == 0 { 1. } else { 0.73 };
                let top = at(j as f32 * 22., -h);
                let base = at(j as f32 * 14., 38.);
                shard(
                    c,
                    base,
                    top,
                    round(10. * f),
                    if j % 2 == 0 { hue } else { accent },
                );
                star(c, top, round(5. * f), PALE);
            }
            for s in [-1., 1.] {
                ray(c, at(s * 108., -3.), at(0., 36.), 2, hue);
            }
        }
        Cyclone => {
            for i in 0..4 {
                let path = |k: f32| {
                    let a = k * 4.7 + u * 13. + i as f32 * FRAC_PI_2;
                    let x = a.cos() * (59. + k * 42.);
                    at(x, a.sin() * (11. + 13. * k) + x * 0.21)
                };
                finishers::trail(
                    c,
                    path,
                    1.,
                    1.,
                    5. * f,
                    if i % 2 == 0 { hue } else { accent },
                );
                for j in 0..4 {
                    let q = path(j as f32 * 0.27);
                    leaf(c, q, u * 22. + j as f32, round(7. * f), hue);
                }
            }
        }
        Zenith => {
            for i in 0..5 {
                let pos = |j: i32| {
                    let a = TAU * (j as f32 / 5. + u * 0.38) - FRAC_PI_2;
                    at(93. * a.cos(), 36. * a.sin())
                };
                let q = pos(i);
                ray(c, q, pos(i + 2), 1, hue);
                star(c, q, round(11. * f), accent);
                star(c, q, round(6. * f), LIGHT);
            }
            ring(c, HUB, round(106. * f), round(40. * f), 1, hue);
        }
        Mirror => {
            for s in [-1., 1.] {
                let path = |t: f32| {
                    let a = (t * 1.46 + u * 0.97) * TAU;
                    at(
                        s * (59. + (48. - 24. * t) * a.cos()),
                        s * (32. - 17. * t) * a.sin(),
                    )
                };
                finishers::trail(c, path, 1., 1., 12. * f, hue);
                finishers::trail(c, path, 1., 1., 6. * f, INK);
                for i in 0..13 {
                    let (x, y) = path(i as f32 / 13.);
                    c.oval(x + round(11. * s), y - i % 4 * 3, 3, 2, INK);
                }
                orb(c, path(1.), round(6. * f), accent);
            }
        }
    }
}

// Path endpoints stay fixed at the formation node and the defender. Bending
// the middle by *both* stance and weapon keeps a wind bow different from an
// ice bow, including when a different teammate is leading the attack.
pub(super) fn shoot(c: &mut Image, m: Voice, (from, to): (Pt, Pt), slot: usize, t: f32, size: f32) {
    let id = m.kit.weapon;
    let col = gear::trail_color(id);
    let role = aura(m);
    let hand = if slot % 2 == 0 { 1. } else { -1. };
    let strength = size * (1. + 0.054 * m.kit.tier as f32);
    let radius = if slot == 0 { 6. } else { 4. };
    let phase = (id as f32 * 2.4 + m.kit.role as f32 * 1.73) % TAU;
    let path = |k: f32| {
        let (x, y) = lerp(from, to, k);
        let a = k * TAU;
        let (dx, dy) = match m.formation {
            Vanguard => (9., -10.),
            Circuit => (0., -19. + 9. * (a * 2. + phase).sin()),
            Bastion => (21. * hand, -13. - 18. * hand),
            Cyclone => (14. * a.cos(), -15. + 18. * (a + phase).sin()),
            Zenith => (26., -40.),
            Mirror => (hand * 26. * a.sin(), -17. + hand * 19. * a.cos()),
        };
        let bend = match m.pattern {
            Rocket(_) | Smash => -17.,
            Homing(_) | Helix(_) | Magic(_) => 14. * (a * 1.3 + phase).sin(),
            Ricochet(_) | Toy => -27. * arc((k * 2.5).fract()),
            Bow(_) | Throw(_) => -11.,
            Disc(_) | Ring | Legend => -13. * (a + phase).cos(),
            _ => 0.,
        };
        let height = if to == TARGET && from.1 > 70 { 18. } else { 0. };
        (
            x + round((dx + 7. * phase.cos()) * arc(k)),
            (y + round((dy + bend - height + 6. * phase.sin()) * arc(k))).max(17),
        )
    };
    let q = path(t);
    let n = if slot == 0 {
        m.payload.min(7)
    } else {
        m.payload.min(3)
    } as i32;
    let r = round(radius * strength);
    let theta = |a: Pt, b: Pt| ((b.1 - a.1) as f32).atan2((b.0 - a.0) as f32);
    let dir = theta(path((t - 0.06).max(0.)), q);
    let mut angle = if t < 0.05 { 0.4 } else { dir + FRAC_PI_2 };
    finishers::trail(c, path, t, 0.52, 4. * strength, role);
    match m.pattern {
        Blade => {
            let edge = |j: f32| polar(q, dir + (j - 0.5) * 2.8, 29. * strength);
            finishers::trail(c, edge, 1., 1., 8. * strength, col);
            angle += (t - 0.5) * 3.;
        }
        Thrust | Snipe | Rail(_) => {
            let tip = polar(q, dir, 24. * strength);
            shard(c, polar(q, dir, -22. * strength), tip, r, col);
            for i in 0..n {
                let pt = path((t - i as f32 * 0.13).max(0.));
                ring(c, pt, r + 2, 2 * r + 3, 1, LIGHT);
            }
        }
        Smash | Rocket(_) | Homing(_) => {
            for j in 0..n {
                let k = (t - j as f32 * 0.093).max(0.);
                let p = path(k);
                orb(c, p, r + 3 - j, col);
                star(c, p, r + 2, GOLD);
            }
            angle += if matches!(m.pattern, Smash) {
                t * TAU
            } else {
                0.
            };
        }
        Laser(_) | Beam | Drone => {
            for j in 0..n {
                let offset = (2 * j - n + 1) as f32 * 5. * arc(t);
                let mid = polar(lerp(from, q, 0.5), dir + FRAC_PI_2, offset);
                ray(c, from, mid, r / 2, col);
                ray(c, mid, q, r / 2, col);
            }
            star(c, q, r + 4, LIGHT);
        }
        Bow(_) | Bolt(_) | FanBolt(_) | Scatter(_) | Split(_) => {
            for j in 0..n {
                let s = (2 * j - n + 1) as f32 * 6. * arc(t);
                let tip = polar(q, dir + FRAC_PI_2, s);
                let tail = lerp(from, tip, 0.54);
                line(c, tail, tip, 2, col);
                if matches!(m.pattern, Scatter(_) | Split(_)) {
                    orb(c, tip, r / 2 + 1, col);
                } else {
                    shard(
                        c,
                        tip,
                        polar(tip, theta(from, tip), 13. * strength),
                        r / 2 + 1,
                        col,
                    );
                }
            }
        }
        Shot(_) | Burst(_) | Helix(_) | Ricochet(_) => {
            for j in 0..n {
                let k = (t - j as f32 * 0.074).max(0.);
                let pt = path(k);
                orb(c, pt, (r - j / 2).max(2), col);
                if matches!(m.pattern, Helix(_)) {
                    orb(
                        c,
                        (pt.0, pt.1 + round(16. * (phase + 12. * k).sin())),
                        r / 2 + 1,
                        role,
                    );
                }
            }
        }
        Magic(_) | Disc(_) | Throw(_) | Ring | Toy | Legend => {
            let radius = round(17. * strength);
            ring(c, q, radius, radius, 2, col);
            for i in 0..n.max(3) {
                let p = polar(
                    q,
                    phase + TAU * (t + i as f32 / n.max(3) as f32),
                    radius as f32,
                );
                star(c, p, r, role);
            }
            angle = phase + t * TAU;
        }
    }
    let fade = 1. - ease(ramp(t, 0.76, 1.));
    if fade * size > 0.06 {
        gear::projection(c, m.kit, q, angle, size * fade);
    }
}
