//! Choreography in attacker coordinates. The clock is seekable, including
//! the trails, so the armory scrubber and a live answer draw identical frames.
use super::*;

#[path = "lotus.rs"]
mod lotus;
#[path = "sunbow.rs"]
mod sunbow;
#[path = "thunder_gate.rs"]
mod thunder_gate;
#[path = "titan.rs"]
mod titan;
#[path = "twin_dragons.rs"]
mod twin_dragons;

pub(super) fn light(c: &mut Image, at: Pt, radius: i32, color: Color, energy: f32) {
    c.light(at, radius, color, energy);
}

pub(super) fn contact_light(c: &mut Image, v: Volley) {
    let t = (v.u - v.hit()) * crate::armory::duration(v.level) as f32;
    let flash = ramp(t, -0.04, 0.) * (1. - ramp(t, 0., 0.37));
    let reach = match v.level {
        2 => 40,
        3 => 53,
        5 => 65,
        _ => 82,
    };
    light(c, TARGET, reach, weapon(v.id).color, flash * 0.93);
}

/// Trace a tapered stroke back along the actual flight path.
pub(super) fn trail(
    c: &mut Image,
    path: impl Fn(f32) -> Pt,
    head: f32,
    length: f32,
    radius: f32,
    col: Color,
) {
    let point = |i: i32| path((head - length * (i as f32 / 20.)).clamp(0., 1.));
    for (width, tint) in [
        (radius + 1., mix(DARK, col, 85)),
        (radius, col),
        (radius * 0.45, LIGHT),
    ] {
        let mut prev = point(20);
        for i in (0..20).rev() {
            let q = point(i);
            let w = round(width * (1. - i as f32 / 20.));
            if w > 0 && q != prev {
                line(c, prev, q, w, tint);
            }
            prev = q;
        }
    }
}

pub(super) fn crosscut(c: &mut Image, u: f32, col: Color) {
    for (start, s, color) in [(0.61, 1, col), (0.87, -1, GOLD)] {
        let k = ramp(u, start, start + 0.63);
        if k <= 0. || k >= 1. {
            continue;
        }
        let cut = |t| {
            let x = round(84. * t) - 42;
            (TARGET.0 + x, TARGET.1 + s * (x * 3 / 4 + x * x / 165))
        };
        let head = ease(ramp(k, 0., 0.36));
        trail(c, cut, head, head * (1. - k * k), 7. * (1. - k), color);
        star(c, cut(head), round(6. * (1. - k)), LIGHT);
    }
}

pub(super) fn converge(c: &mut Image, u: f32, first: Color, second: Color, big: bool) {
    for (sign, color) in [(-1., first), (1., second)] {
        let path = |t| {
            let (x, y) = lerp((210, 58), TARGET, t);
            let wave = arc(t) * (t * PI * 1.4).cos();
            (x, y + round(sign * wave * if big { 39. } else { 26. }))
        };
        let head = ramp(u, 0.37, 0.61);
        let w = 1. - ramp(u, 0.61, 0.73);
        if head > 0. && w > 0. {
            trail(c, path, head, 0.78 * w, if big { 9. } else { 6. }, color);
            star(c, path(head), round(7. * w), color);
        }
    }
}

// A travelling split across the floor, with shards kicked up behind its tip.
pub(super) fn rupture(c: &mut Image, t: f32, first: Color, second: Color) {
    for side in [-1, 1] {
        let mut prev = (TARGET.0, 114);
        for i in 0..16 {
            let k = (t - i as f32 * 0.032) / 0.5;
            if k <= 0. {
                break;
            }
            let q = (TARGET.0 + side * (i + 1) * 10, 114 + (i * 17 % 7) - 3);
            if k < 1. {
                let col = if i % 2 == 0 { first } else { second };
                line(c, prev, q, 4, DARK);
                line(c, prev, q, 2, mix(col, DARK, round(230. * k)));
                if k < 0.34 {
                    line(c, prev, q, 1, LIGHT);
                }
                let h = round((8 + i * 13 % 25) as f32 * arc(k));
                let tip = (q.0 + side * h / 2, q.1 - h);
                if i % 3 == 0 {
                    shard(c, q, tip, h / 5, col);
                }
                star(c, tip, round(4. * (1. - k)), GOLD);
            }
            prev = q;
        }
    }
}

pub(super) fn sky(c: &mut Image, v: Volley, first: Color, second: Color, strength: f32) {
    let u = v.u;
    if strength <= 0. {
        return;
    }
    let rank = crate::armory::MILESTONES.partition_point(|&n| n <= v.level) as i32;
    for i in 0..rank * 9 {
        let t = (u * 0.8 + i as f32 * 0.38197).fract();
        let at = (
            (i * 137 + round(t * 26.)) % 480,
            (i * 73 % 108) + 12 - round(t * 17.),
        );
        let size = round(strength * arc(t) * if i % 6 == 0 { 4. } else { 1. });
        star(c, at, size, if i % 2 == 0 { first } else { PALE });
    }
    formation::flanks(c, v);
    match v.level {
        8 => swords(c, u, first, second),
        13 => shower(c, u, first, second),
        21 => phoenix(c, u, first),
        34 => eclipse(c, u, first, second),
        55 => lotus::draw(c, u, first, second),
        89 => thunder_gate::draw(c, u, first, second),
        144 => sunbow::draw(c, u, first, second),
        233 => twin_dragons::draw(c, u, first, second),
        _ => titan::draw(c, u, first, second),
    }
}

fn swords(c: &mut Image, u: f32, first: Color, second: Color) {
    // Eight swords fan out from the seal, pause, then dive point-first
    // in mirrored pairs. The first pair connects at the contact frame.
    for i in 0..8 {
        let offset = i as f32 - 3.5;
        let delay = offset.abs() - 0.5;
        let spread = out(ramp(u, 0.08 + delay * 0.03, 0.42));
        let dive = ramp(u, 0.52 + delay * 0.053, 0.61 + delay * 0.053).powi(2);
        let hilt = (
            250 + round(offset * 32.),
            28 + round(offset * offset * 1.85),
        );
        let aim = (TARGET.0 + round(offset * 10.), TARGET.1 + round(delay * 7.));
        let col = if i % 2 == 0 {
            mix(CYAN, first, 72)
        } else {
            mix(GOLD, second, 78)
        };
        if spread == 0. {
            continue;
        }
        light(c, hilt, 24, col, spread * (1. - dive) * 0.55);
        if dive >= 1. {
            splash(c, aim, (u - 0.61 - delay * 0.053) * 5., col, 9, 33.);
            continue;
        }
        let a = ((aim.1 - hilt.1) as f32).atan2((aim.0 - hilt.0) as f32);
        let tip = polar(hilt, a, spread * 37.);
        let end = lerp(lerp((210, 58), tip, spread), aim, dive);
        let grip = polar(end, a, -37. * spread);
        let pommel = polar(grip, a, -12. * spread);
        let guard = |s: f32| polar(grip, a + FRAC_PI_2, s * 9. * spread);
        if dive > 0. {
            ray(c, hilt, grip, 2, col);
        }
        line(c, pommel, grip, 5, DARK);
        line(c, pommel, grip, 2, GOLD);
        line(c, guard(-1.), guard(1.), 5, DARK);
        line(c, guard(-1.), guard(1.), 3, GOLD);
        shard(c, grip, end, round(4. * spread), col);
        star(
            c,
            grip,
            round(spread * (4. + 3. * ramp(u, 0.42, 0.51))),
            col,
        );
    }
}

// A fractured sun gathers mass, hangs over the field, then drops with a
// train of twelve smaller meteors. Stagger the landings across both ranks.
fn shower(c: &mut Image, u: f32, first: Color, second: Color) {
    for i in 0..12 {
        let k = (u - 0.13 - (i as f32 * 0.042)) / 0.26;
        if !(0.0..1.3).contains(&k) {
            continue;
        }
        let end = (68 + (i * 139 % 396), 113);
        let start = (end.0 - 113, -13);
        let path = |s| lerp(start, end, s);
        let col = if i % 3 == 0 { second } else { GOLD };
        if k < 1. {
            let q = path(k);
            trail(c, path, k, 0.45, 5., col);
            orb(c, q, 4, FIRE);
            star(c, q, 5, LIGHT);
        } else {
            splash(c, end, (k - 1.) / 0.3, col, 9, 31.);
        }
    }
    let drop = ramp(u, 0.49, 0.61).powi(2);
    let size = out(ramp(u, 0.09, 0.43)) * (1. - ease(ramp(u, 0.61, 0.72)));
    if size <= 0. {
        return;
    }
    let (x, y) = lerp((236, 51), TARGET, drop);
    let radius = round(size * 25.);
    let center = (x, y);
    light(c, center, 87, FIRE, size * 0.9);
    // Curved flames roll over the leading edge; the rock stays dark inside.
    for i in -6..=6 {
        let a = 3.77 + i as f32 * 0.21;
        let start = polar(center, a, radius as f32 * 0.82);
        let length = (63. + 18. * (i as f32 * 3.1 + 34. * u).sin()) * size;
        let tail = (start.0 - round(length), start.1 - round(length * 0.68));
        let path = |t| {
            let (x, y) = lerp(tail, start, t);
            (x, y + round(5. * arc(t) * (t * 6. + u * 34.).sin()))
        };
        trail(
            c,
            path,
            1.,
            1.,
            12. * size,
            if i % 2 == 0 { FIRE } else { first },
        );
    }
    for (r, col) in [
        (5, 0xb83142),
        (3, FIRE),
        (1, GOLD),
        (0, LIGHT),
        (-3, 0xf6521d),
        (-6, 0x53113b),
    ] {
        if radius + r > 0 {
            c.oval(x, y, radius + r, radius + r, col);
        }
    }
    for i in 0..9 {
        let a = i as f32 * TAU / 9. + u * 4.;
        let end = polar(center, a, radius as f32 * 0.86);
        let joint = polar(
            center,
            a + (i as f32 * 7.7).sin() * 0.31,
            radius as f32 * 0.57,
        );
        let inner = polar(center, a, radius as f32 * (0.08 + 0.14 * (i % 4) as f32));
        line(c, inner, joint, 3, FIRE);
        line(c, joint, end, 2, GOLD);
        let dist = radius as f32 + 5. + (1. - drop) * (10. + 5. * (a * 3.).cos());
        let rock = polar(center, a, dist);
        shard(
            c,
            rock,
            polar(rock, a + FRAC_PI_2, 12. * size),
            round(size * 4.),
            first,
        );
    }
    orb(c, center, radius / 4, GOLD);
}

// Curved, split-colour vanes. Scan from the shoulder out to the tip so
// each feather can bend independently and still taper to one pixel.
fn feather(c: &mut Image, root: Pt, tip: Pt, bend: f32, width: f32, pigment: Color) {
    let span = (tip.0 - root.0).abs();
    if span < 2 {
        return;
    }
    for i in 0..=span {
        let t = i as f32 / span as f32;
        let (x, y) = lerp(root, tip, t);
        let y = y + round(arc(t) * bend);
        let w = round(width * (1. - t) * (0.44 + 2.4 * t));
        let color = mix(pigment, GOLD, round(t * t * 196.));
        c.rect(x, y - w - 1, 1, 2 * w + 3, 0x73133c);
        c.rect(x, y - w, 1, 2 * w + 1, color);
        c.rect(x, y - w, 1, w, mix(color, GOLD, 95));
        c.rect(x, y - w, 1, 1, LIGHT);
        if w > 2 {
            c.rect(x, y + w / 2, 1, 1, GOLD);
            if t > 0.35 && (i + w) % 8 == 0 {
                line(
                    c,
                    (x, y + 1),
                    (x - (tip.0 - root.0).signum() * w, y + w),
                    1,
                    pigment,
                );
            }
        }
    }
}

fn phoenix(c: &mut Image, u: f32, first: Color) {
    let rise = out(ramp(u, 0.1, 0.39));
    let spread = rise * (1. - ease(ramp(u, 0.73, 0.95)));
    if spread < 0.03 {
        return;
    }
    let beat = (u * 15. - 4.).sin();
    let x = 237 + round(24. * ease(ramp(u, 0.51, 0.69)));
    let y = 80 - round(spread * (24. + 5. * beat));
    let breast = (x, y);
    let accent = mix(0xde1747, first, 90);
    light(c, breast, 118, 0xff471a, spread * 0.74);
    for s in [-1, 1] {
        for i in 0..3 {
            let tail = |t: f32| {
                let k = 1. - t;
                let phase = u * 16. - 7. * k + i as f32;
                (
                    x + s * round(k * spread * (126. - 23. * i as f32)),
                    y + round(spread * k * (25. + 19. * phase.sin() + i as f32 * 6.)),
                )
            };
            trail(
                c,
                tail,
                1.,
                1.,
                spread * 10.,
                if i == 1 { GOLD } else { accent },
            );
            star(c, tail(0.), round(5. * spread), GOLD);
        }
        // Long pinions flare first, then two rows of shorter coverts.
        for row in 0..3 {
            let count = 9 - row * 2;
            for i in (0..count).rev() {
                let f = i as f32 / (count - 1) as f32;
                let span = (160. - row as f32 * 40.) * spread;
                let lift = 37. + beat * 12. - f * 59. - row as f32 * 6.;
                let tip = (
                    x + s * round(span * (1. - 0.54 * f)),
                    y - round(spread * (lift + 3. * (f * 5. + u * 14.).sin())),
                );
                let root = (
                    x + s * round((1. - f) * 18. * spread),
                    y + round(10. * f * spread),
                );
                let pigment = [accent, 0xf04120, 0xb61744][row];
                feather(
                    c,
                    root,
                    tip,
                    (16. * f - 4. + beat * 6.) * spread,
                    (9. - row as f32 * 1.8) * spread,
                    pigment,
                );
                if row == 0 && i % 2 == 0 {
                    star(c, tip, round(4. * spread), GOLD);
                }
            }
        }
    }
    // S-curved neck, swept crown, dark eye marking and a hooked beak.
    let neck = |t: f32| {
        (
            x + round(spread * (11. * t - 9. * (t * PI).sin())),
            y + round(spread * (18. - 37. * t)),
        )
    };
    for i in 0..=24 {
        let t = i as f32 / 24.;
        let (a, b) = neck(t);
        let r = round(spread * (10. - 5. * t));
        c.oval(a, b, r + 1, r + 1, 0x8a1644);
        c.oval(a, b, r, r, FIRE);
        c.oval(a + r / 3, b, r * 2 / 3, r, GOLD);
        c.oval(a + r / 2, b, r / 3, r, LIGHT);
    }
    if spread > 0.35 {
        let (a, b) = neck(1.);
        let p = |dx: f32, dy: f32| (a + round(dx * spread), b + round(dy * spread));
        for i in 0..3 {
            let tip = p(-29. - 6. * i as f32, -13. + 8. * i as f32);
            feather(c, (a, b), tip, 4., 5. * spread, FIRE);
        }
        shard(c, p(0., -1.), p(15., 4.), round(4. * spread), GOLD);
        line(c, p(14., 4.), p(13., 7.), 1, GOLD);
        line(c, p(-6., -4.), p(5., 0.), 4, 0x651538);
        line(c, p(-2., -2.), p(4., 0.), 2, PALE);
        star(c, breast, round(9. * spread), LIGHT);
    }
    if u > 0.51 && u < 0.73 {
        let path = |t| lerp(neck(1.), TARGET, t);
        let k = ramp(u, 0.51, 0.61);
        trail(c, path, k, 1. - ramp(u, 0.61, 0.73), 13., GOLD);
    }
}

fn eclipse(c: &mut Image, u: f32, first: Color, second: Color) {
    let center = (241, 53);
    let cold = mix(0x41cfff, second, 70);
    let hot = mix(0xf561ff, first, 83);
    let grow = ease(ramp(u, 0.06, 0.37));
    let pull = ease(ramp(u, 0.43, 0.58));
    let blast = out(ramp(u, 0.61, 0.83));
    let fade = 1. - ease(ramp(u, 0.72, 0.96));
    let scale = (grow - 0.43 * pull + 0.57 * blast) * fade;
    if scale < 0.02 {
        return;
    }
    let r = round(23. * scale);
    let span = 143. * scale;
    let angular = u * 4. + 2.7 * pull + 0.88;
    let (x, y) = center;
    light(c, center, 108, 0x9637ff, scale * 0.86);
    for s in [-1., 1.] {
        for j in 0..=2 {
            let path = |t: f32| {
                let k = t * PI;
                let a = k + angular + j as f32 * 0.58;
                let reach = span * (1. - 0.76 * t);
                (
                    x + round(s * a.cos() * reach),
                    y + round(s * reach * (0.32 * a.sin() - 0.11 * a.cos())),
                )
            };
            let col = if j % 2 == 0 { hot } else { cold };
            trail(c, path, 1., 1., scale * 3., mix(INK, col, 158));
        }
    }

    // Sweep in from the edges, accelerating as the orbit contracts.
    for i in 0..24 {
        let k = (i as f32 * 0.618 + angular * 0.43).fract();
        let a = i as f32 * 2.4 + k * 1.8;
        let path = |f: f32| {
            let d = (1. - f) * 204. + r as f32;
            let angle = a + f * 0.73;
            (
                x + round(angle.cos() * d),
                y + round(angle.sin() * d * 0.35),
            )
        };
        let col = mix(
            INK,
            if i % 2 == 0 { cold } else { hot },
            round(200. * arc(k) * scale),
        );
        line(c, path((k - 0.16 * scale).max(0.)), path(k), 1, col);
    }
    if pull < 1. {
        let count = 4;
        for i in 0..count {
            let a = i as f32 * TAU / count as f32 + angular;
            let d = 129. * (1. - pull);
            let q = (x + round(a.cos() * d), y + round(a.sin() * d * 0.28));
            let size = round((11 - i % 4) as f32 * grow * (1. - pull));
            if size == 0 {
                continue;
            }
            let col = if i % 2 == 0 { cold } else { hot };
            orb(c, q, size, col);
            c.oval(q.0 + size / 3, q.1 - 1, size * 4 / 5, size * 4 / 5, INK);
            star(c, (q.0 - size, q.1), size / 2, PALE);
        }
    }

    // Back half of the disc bends up over the black sun. Its near half
    // crosses the dark core after the rim is drawn.
    for front in [false, true] {
        if front {
            for (dr, col) in [
                (6, 0x502985),
                (4, hot),
                (2, LIGHT),
                (0, cold),
                (-1, 0x28144c),
                (-3, 0x09051e),
            ] {
                let radius = r + round(dr as f32 * scale);
                if radius > 0 {
                    c.oval(x, y, radius, radius, col);
                }
            }
        }
        for j in -round(span)..=round(span) {
            let k = j as f32 / span;
            let curve = (1. - k * k).max(0.).sqrt();
            let lens = (1. - (j as f32 / (r + 3) as f32).powi(2)).max(0.).sqrt();
            let dy = if front {
                curve * 8. - lens * 5.
            } else {
                -curve * 7. - lens * 26.
            };
            let h = y + round(scale * (dy - k * 19.));
            let w = round(scale * curve * (3. + 1.5 * (k * 15. + angular * 3.).sin()));
            c.rect(x + j, h - w, 1, 2 * w + 1, 0x7b37da);
            c.rect(x + j, h - w / 2, 1, w + 1, if front { cold } else { hot });
            if w > 0 {
                c.rect(x + j, h, 1, 1, LIGHT);
            }
        }
    }
    if (0.55..0.91).contains(&u) {
        let end = lerp(center, TARGET, ramp(u, 0.55, 0.61));
        let energy = 1. - ease(ramp(u, 0.67, 0.91));
        ray(c, center, end, round(energy * 13.), cold);
        star(c, center, round(energy * 15.), LIGHT);
        if blast > 0. {
            for s in [-1, 1] {
                let end = (x + s * round(blast * 242.), y - s * 3);
                shard(c, center, end, round(9. * energy), hot);
                star(c, end, round(14. * energy), LIGHT);
                let p = (x + s * round(blast * 106.), y);
                line(c, lerp(p, center, 0.26 * energy), p, 2, cold);
                star(c, p, round(6. * energy), LIGHT);
            }
        }
    }
}

// Scan-convert convex facets in the same pixel space as the sprite artwork.
fn facet(c: &mut Image, points: &[Pt], color: Color) {
    let mut top = points[0].1;
    let mut bottom = top;
    for &(_, y) in points {
        top = top.min(y);
        bottom = bottom.max(y);
    }
    for y in top.max(0)..=bottom.min(c.height - 1) {
        let mut lo = i32::MAX;
        let mut hi = i32::MIN;
        let mut a = points[points.len() - 1];
        for &b in points {
            if a.1 != b.1 && y >= a.1.min(b.1) && y <= a.1.max(b.1) {
                let x = a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1);
                lo = lo.min(x);
                hi = hi.max(x);
            }
            a = b;
        }
        if lo <= hi {
            c.rect(lo, y, hi - lo + 1, 1, color);
        }
    }
}
