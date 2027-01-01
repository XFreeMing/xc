//! Thunder Gate descends between two storm banks. Its sliding red doors
//! expose the storm core just before the bolt travels to the guard.
use super::*;

const NIGHT: Color = 0x190e3e;
const BRONZE: Color = 0xbb5723;
const AMBER: Color = 0xffb232;

fn clouds(c: &mut Image, u: f32, strength: f32) {
    for side in [-1, 1] {
        for i in 0..10 {
            let x = 240 + side * (84 + i * 17 + round((1. - strength) * 188.));
            let y =
                41 + (i * 29 % 19) - round(9. * (i as f32 * 0.74 + 11. * u + side as f32).sin());
            let r = 13 + (i * 43 % 12);
            c.oval(x, y, r + 9, r, 0xa989ff);
            c.oval(x, y + 2, r + 9, r, 0x704dad);
            c.oval(x + side * 4, y + 5, r + 6, r - 2, 0x412870);
            c.oval(x, y + 12, r + 8, r - 5, 0x25144d);
            // Curls of mist below the storm shelf.
            c.oval(x - side * 10, y + 13, r, 7, 0x6b479a);
            c.oval(x - side * 11, y + 15, r, 7, 0x25144d);
            c.rect(x - r - 10, y + 19, 2 * r, 1, 0xb385ed);
            c.rect(x - r, y + 22, r, 1, 0x754ab5);
        }
    }
}

// Gilded ridgeline and layered tiles rising into sharp eaves at both ends.
fn roof(c: &mut Image, y: i32, span: i32) {
    for side in [-1, 1] {
        for i in 0..=span {
            let x = 240 + side * i;
            let lift = (i - span / 2).max(0);
            let curve = lift * lift * 48 / (span * span);
            let top = y - 14 + (i - span / 4).max(0) * 16 / span - curve;
            let base = y - curve;
            c.rect(x, top - 1, 1, base - top + 6, NIGHT);
            c.rect(
                x,
                top,
                1,
                base - top,
                [0x4975ab, 0x344d87, 0x1d2551, 0x232d5e][i as usize % 4],
            );
            c.rect(x, top, 1, 2, AMBER);
            c.rect(x, top, 1, 1, LIGHT);
            c.rect(x, base, 1, 3, BRONZE);
            c.rect(x, base, 1, 1, GOLD);
            if i % 4 == 0 {
                c.rect(x, base + 2, 2, 1, GOLD);
            }
        }
        for (x, h) in [(span, y - 12), (span / 4, y - 14)] {
            let x = 240 + side * x;
            let crest = (x + side * 4, h - 6);
            line(c, (x - side * 3, h + 1), crest, 4, BRONZE);
            line(c, (x - side * 3, h), crest, 2, GOLD);
            star(c, crest, 3, LIGHT);
        }
    }
}

fn gate(c: &mut Image, y: i32, gap: i32, u: f32, tint: Color) {
    // Steps and the receding, illuminated opening.
    for i in 0..4 {
        let w = 65 + i * 5;
        c.rect(240 - w, y + 96 + i * 3, w * 2, 3, NIGHT);
        c.rect(240 - w, y + 96 + i * 3, w * 2, 1, 0xb897ea);
    }
    for x in -gap..=gap {
        let col = mix(0x5921ca, tint, 255 - 7 * x.abs());
        c.rect(240 + x, y + 37, 1, 59, col);
        let f = (x as f32 * 0.97 + u * 9.).sin();
        let h = round(17. + 13. * f);
        c.rect(240 + x, y + 96 - h, 1, h, mix(col, LIGHT, 115));
    }
    for s in [-1, 1] {
        // The door panels slide behind the inner vermilion pillars.
        for dx in gap..=40 {
            let x = 240 + s * dx;
            let j = dx - gap;
            c.rect(
                x,
                y + 37,
                1,
                60,
                if j < 2 {
                    GOLD
                } else if j % 6 == 0 {
                    0x64133b
                } else {
                    0x9a2546
                },
            );
            if j % 7 == 4 {
                for k in 0..5 {
                    c.rect(x, y + 51 + 9 * k, 2, 2, AMBER);
                }
            }
        }
        if gap < 30 {
            let q = (240 + s * (gap + 7), y + 65);
            ring(c, q, 4, 5, 2, GOLD);
            star(c, (q.0, q.1 - 4), 3, LIGHT);
        }
        for d in [39, 64] {
            let x = 240 + s * d;
            for (w, col) in [(8, NIGHT), (6, 0x7b193f), (4, 0xce3340), (2, 0xf95b46)] {
                c.rect(x - w, y + 37, w * 2 + 1, 60, col);
            }
            c.rect(x - s * 6, y + 39, 2, 56, AMBER);
            for (dy, w) in [(40, 13), (45, 10), (50, 8), (89, 9), (94, 12)] {
                c.rect(x - w, y + dy, 2 * w + 1, 5, NIGHT);
                c.rect(x - w + 1, y + dy + 1, 2 * w - 1, 3, BRONZE);
                c.rect(x - w + 1, y + dy + 1, 2 * w - 1, 1, GOLD);
            }
            for k in 0..3 {
                line(
                    c,
                    (x - 5, y + 57 + k * 12),
                    (x + 5, y + 52 + k * 12),
                    2,
                    AMBER,
                );
            }
        }
        let x = 240 + s * 81;
        c.rect(x, y + 35, 1, 30, GOLD);
        c.oval(x, y + 51, 6, 7, 0xbe254a);
        c.oval(x, y + 51, 4, 6, FIRE);
        c.oval(x, y + 51, 2, 6, GOLD);
        c.rect(x - 4, y + 44, 9, 2, AMBER);
        c.rect(x - 4, y + 57, 9, 2, AMBER);
    }
    c.rect(176, y + 20, 129, 25, 0x782140);
    for i in -6..=6 {
        c.rect(240 + 9 * i, y + 21, 4, 12, GOLD);
    }
    roof(c, y + 22, 60);
    roof(c, y + 39, 91);
    c.rect(220, y + 33, 41, 13, NIGHT);
    c.rect(222, y + 34, 37, 10, AMBER);
    c.rect(223, y + 35, 35, 8, 0x2a155b);
    for s in [-1, 1] {
        c.rect(234 + s * 10, y + 39, 13, 1, GOLD);
    }
    star(c, (240, y + 39), 6, GOLD);
}

pub(super) fn draw(c: &mut Image, u: f32, first: Color, second: Color) {
    let strength = ease(ramp(u, 0.03, 0.28)) * (1. - ease(ramp(u, 0.71, 0.95)));
    if strength <= 0. {
        return;
    }
    let charge = ease(ramp(u, 0.29, 0.48)) * (1. - ease(ramp(u, 0.68, 0.79)));
    let y = -round((1. - strength) * 116.);
    let seed = (u * 38.).floor() * 3.2;
    let spark = mix(CYAN, second, 70);
    clouds(c, u, strength);
    for s in [-1, 1] {
        let eave = (240 + s * 94, y + 21);
        let fork = (240 + s * 141, 58);
        if strength > 0.6 {
            light(c, fork, 46, PURPLE, strength * 0.89);
            bolt(c, eave, fork, seed, PURPLE);
            bolt(c, fork, (240 + s * 215, 42), seed + 4., spark);
            bolt(c, fork, (240 + s * 126, 105), seed + 2., PURPLE);
            star(c, fork, 4, PALE);
        }
    }
    gate(c, y, round(34. * charge), u, mix(0xa788ff, first, 66));
    let core = (240, 69 + y);
    if charge > 0. {
        light(c, core, 58, 0x8762ff, charge * 0.88);
        for s in [-1, 1] {
            let p = (240 + s * round(32. * charge), 50 + y);
            bolt(c, p, core, seed, spark);
        }
        star(c, core, round(20. * charge), PALE);
    }
    if (0.515..0.78).contains(&u) {
        let end = lerp(core, TARGET, ramp(u, 0.515, 0.61));
        let power = 1. - ease(ramp(u, 0.62, 0.78));
        ray(c, core, end, round(12. * power), PURPLE);
        bolt(c, core, end, seed, spark);
        star(c, end, round(15. * power), LIGHT);
        // Forks strike from outside in, then recoil back to the eaves.
        for s in [-1, 1] {
            let from = (240 + s * 94, y + 21);
            let to = (240 + s * 113, 115);
            let head = lerp(from, to, out(ramp(u, 0.515, 0.62)) * power);
            bolt(c, from, head, seed + s as f32, PALE);
            star(c, head, round(9. * power), spark);
        }
    }
}
