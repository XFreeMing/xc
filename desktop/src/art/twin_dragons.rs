//! Two serpents cross the sky, catch the spinning pearl and break it apart.
use super::*;

const PEARL: Pt = (240, 51);

#[derive(Clone, Copy)]
struct Scales {
    shadow: Color,
    base: Color,
    ridge: Color,
    crest: Color,
}

const EMBER: Scales = Scales {
    shadow: 0x810d38,
    base: 0xd51c35,
    ridge: 0xff6a24,
    crest: 0xffcf3e,
};
const FROST: Scales = Scales {
    shadow: 0x212c81,
    base: 0x1569de,
    ridge: 0x21d4ef,
    crest: 0x97ffff,
};

// Local coordinates face the snout, independent of which party is attacking.
fn serpent(c: &mut Image, u: f32, head: Pt, dir: i32, s: Scales) {
    let p = |dx: i32, dy: i32| (head.0 + dir * dx, head.1 + dy);
    let phase = u * 14. + dir as f32 * 0.28;
    let spine = |i: i32| {
        let t = i as f32 / 66.;
        let wave = (t * 12. - phase).sin() * 14.;
        p(
            -i * 3,
            round((12. + wave) * ramp(t, 0., 0.16) - 19. * t * t),
        )
    };
    // Layer the armour plates from tail to neck. Leave the gold belly exposed.
    for i in (2..=66).rev() {
        let (x, y) = spine(i);
        let r = 16 - i * 15 / 66;
        c.oval(x, y, r + 2, r + 2, DARK);
    }
    for i in (2..=66).rev() {
        let (x, y) = spine(i);
        let r = 16 - i * 15 / 66;
        if i % 3 == 0 {
            shard(c, (x, y), (x - dir * (r + 4), y - r * 2), r / 3, s.crest);
        }
        c.oval(
            x,
            y,
            r + 1,
            r + 1,
            if i % 3 == 0 { s.shadow } else { s.ridge },
        );
        c.oval(x, y, r, r, if i % 2 == 0 { s.base } else { s.shadow });
        c.oval(x, y + r / 2, r - 1, r / 2, s.crest);
        c.oval(
            x,
            y - r / 4,
            r,
            r * 3 / 4,
            if i % 3 == 0 { s.ridge } else { s.base },
        );
        if i % 2 == 0 {
            c.oval(x, y - r / 2, r / 3, r / 5, s.ridge);
        }
    }
    // Mane and whiskers stream backwards with the undulating neck.
    for i in -4..=4 {
        let f = i as f32;
        let mane = |t: f32| {
            let tip = 1. - t;
            let curl = (phase * 2. + 6. * tip + f).sin() * 4.;
            p(
                -round(tip * (64. - f.abs() * 6.)),
                round(tip * (f * 8. + curl)),
            )
        };
        trail(
            c,
            mane,
            1.,
            1.,
            17.,
            if i % 2 == 0 { s.ridge } else { s.crest },
        );
    }
    // Branching antlers in ivory with a dark keyline.
    for n in [0, 1] {
        let root = p(n * 15 - 11, -8);
        let fork = p(n * 16 - 27, -26);
        for (w, col) in [(7, DARK), (5, s.crest), (2, LIGHT)] {
            line(c, root, fork, w, col);
            line(c, fork, p(n * 15 - 39, -27), w - 1, col);
            line(c, p(n * 15 - 39, -27), p(n * 15 - 49, -38), w - 1, col);
            line(c, fork, p(n * 15 - 22, -39), (w - 2).max(1), col);
        }
    }
    let oval = |c: &mut Image, a: Pt, rx, ry, col| c.oval(a.0, a.1, rx, ry, col);
    let gape = round(9. * ease(ramp(u, 0.37, 0.51)) * (1. - ease(ramp(u, 0.66, 0.79))));
    let jaw = p(25, 17 + gape);
    oval(c, head, 22, 19, DARK);
    oval(c, head, 20, 18, s.base);
    oval(c, p(11, 10), 9, 7, DARK);
    line(c, p(5, 7), jaw, 11, DARK);
    line(c, p(5, 7), jaw, 7, s.ridge);
    line(c, p(6, 5), p(25, 14 + gape), 4, s.shadow);
    shard(c, p(24, 16 + gape), p(26, 9 + gape), 2, LIGHT);
    // Long muzzle, nostril, lip and fangs.
    line(c, p(7, 1), p(29, 1), 14, DARK);
    line(c, p(7, 0), p(29, 0), 11, s.ridge);
    oval(c, p(28, -3), 8, 7, DARK);
    oval(c, p(28, -3), 7, 6, s.ridge);
    oval(c, p(31, -5), 3, 2, DARK);
    line(c, p(5, 4), p(34, 4), 3, s.crest);
    for x in [13, 20, 30] {
        shard(
            c,
            p(x, 6),
            p(x - 2, if x == 30 { 15 } else { 11 }),
            2,
            LIGHT,
        );
    }
    // A swept eyebrow over a dark socket and slit pupil.
    oval(c, p(2, -4), 11, 7, s.shadow);
    oval(c, p(3, -4), 10, 7, DARK);
    oval(c, p(3, -4), 7, 5, LIGHT);
    oval(c, p(5, -3), 3, 4, s.crest);
    line(c, p(5, -6), p(5, -1), 3, DARK);
    oval(c, p(4, -4), 1, 1, LIGHT);
    for (w, col) in [(9, DARK), (6, s.crest), (2, LIGHT)] {
        line(c, p(-19, -19), p(-5, -15), w, col);
        line(c, p(-5, -15), p(14, -7), w, col);
    }
    for i in 0..3 {
        let cheek = p(-8, 3 + i * 5);
        shard(c, cheek, p(-26, 1 + i * 9), 3, s.crest);
    }
    for side in [-1, 1] {
        let whisker = |t: f32| {
            let k = 1. - t;
            let angle = phase + 8. * k;
            p(
                25 - round(k * 75.),
                side * round(6. + k * (33. + 8. * angle.cos())),
            )
        };
        trail(c, whisker, 1., 1., 3., s.crest);
    }
}

fn pearl(c: &mut Image, u: f32, radius: i32) {
    if radius < 2 {
        return;
    }
    let (x, y) = PEARL;
    let (sn, cs) = (u * 10.).sin_cos();
    c.oval(x, y, radius + 3, radius + 3, GOLD);
    c.oval(x, y, radius + 2, radius + 2, LIGHT);
    let half = radius as f32 * 0.5;
    for i in -radius..=radius {
        for j in -radius..=radius {
            if i * i + j * j > radius * radius {
                continue;
            }
            let a = i as f32 * cs + j as f32 * sn;
            let b = j as f32 * cs - i as f32 * sn;
            let dist = a * a + (b.abs() - half).powi(2);
            let white = if dist < half * half * 0.12 {
                b > 0.
            } else if dist < half * half {
                b < 0.
            } else {
                a < 0.
            };
            c.rect(x + i, y + j, 1, 1, if white { PALE } else { 0x120c33 });
        }
    }
}

pub(super) fn draw(c: &mut Image, u: f32, first: Color, second: Color) {
    let enter = out(ramp(u, 0.09, 0.39));
    let retreat = ease(ramp(u, 0.68, 0.94));
    let power = enter * (1. - retreat);
    let charge = ease(ramp(u, 0.09, 0.35));
    let strike = ramp(u, 0.61, 0.94);
    let scale = charge * (1. - ease(ramp(u, 0.54, 0.63)));
    light(c, PEARL, 82, mix(first, second, 128), scale * 0.76);
    if power > 0. {
        for (dir, s) in [(1, EMBER), (-1, FROST)] {
            let lunge = arc(ramp(u, 0.47, 0.67));
            let x = round(282. - 218. * power - 8. * lunge);
            let y = 47 + round(5. * (u * 15.).sin() + 8. * lunge + 29. * (1. - power));
            let head = (240 - dir * x, y);
            light(c, head, 104, s.ridge, power * 0.84);
            serpent(c, u, head, dir, s);
            let breath = ramp(u, 0.46, 0.61);
            if breath > 0. && u < 0.74 {
                let from = (head.0 + dir * 28, head.1 + 13);
                let to = lerp(from, PEARL, breath);
                let width = round(11. * breath * (1. - ramp(u, 0.64, 0.74)));
                if width > 0 {
                    ray(c, from, to, width, s.ridge);
                }
                star(c, to, width, s.crest);
            }
        }
    }
    pearl(c, u, round(14. * scale));
    if strike > 0. && strike < 1. {
        for i in 0..26 {
            let a = i as f32 * TAU / 26.;
            let col = if i % 2 == 0 { EMBER.ridge } else { FROST.ridge };
            let path = |t: f32| {
                let p = polar(PEARL, a + t * 0.77, (125. + (i % 4) as f32 * 30.) * t);
                (p.0, PEARL.1 + (p.1 - PEARL.1) / 3)
            };
            let k = out(strike);
            trail(c, path, k, 0.48 * (1. - strike), 6. * (1. - strike), col);
            star(c, path(k), round(5. * (1. - strike)), col);
        }
    }
}
