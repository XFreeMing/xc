//! Hou Yi's jade bow. One arrow splits into nine shafts of sunlight,
//! breaking the constellation from the closest sun to the farthest.
use super::*;

const AXIS: i32 = 56;
const JADE: Color = 0x13dea6;
const DEEP: Color = 0x085267;
const BRONZE: Color = 0x93401a;
const SUNS: [Pt; 9] = [
    (219, 13),
    (244, 14),
    (269, 17),
    (294, 24),
    (319, 35),
    (343, 50),
    (373, 54),
    (404, 55),
    (437, 52),
];

fn sun(c: &mut Image, p: Pt, phase: f32, size: f32) {
    let (x, y) = p;
    let r = round(size * 8.);
    if r < 1 {
        return;
    }
    light(c, p, 24, FIRE, size);
    for i in 0..8 {
        let a = phase + i as f32 * PI / 4.;
        let end = polar(p, a, size * if i % 2 == 0 { 13. } else { 10. });
        line(c, p, end, 2, FIRE);
        line(c, p, end, 1, GOLD);
    }
    for (k, col) in [(0, 0xbb2a25), (1, FIRE), (3, GOLD), (5, LIGHT)] {
        if r > k {
            c.oval(x, y, r - k, r - k, col);
        }
    }
}

fn flares(c: &mut Image, u: f32, tint: Color) {
    for (i, p) in SUNS.into_iter().enumerate() {
        let index = i as f32;
        let impact = 0.56 + index * 0.025;
        let t = ramp(u, impact, impact + 0.19);
        let launch = impact - 0.055;
        let size = out(ramp(u, 0.04 + index * 0.023, 0.21 + index * 0.023));
        if u < impact {
            sun(c, p, u * 5. + index, size);
        }
        if u > launch && t < 0.45 {
            let start = ((p.0 - 41).min(293), AXIS);
            let path = |k| lerp(start, p, k);
            trail(c, path, ramp(u, launch, impact), 1. - t * 2., 5., tint);
        }
        if t > 0. && t < 1. {
            let r = 1. - t;
            light(c, p, 45, GOLD, r);
            star(c, p, round(18. * r * r), LIGHT);
            for j in 0..14 {
                let a = j as f32 * TAU / 14. + index;
                let d = out(t) * if j % 2 == 0 { 39. } else { 24. };
                let mut q = polar(p, a, d);
                q.1 += round(50. * t * t);
                let col = if j % 2 == 0 { FIRE } else { tint };
                line(c, lerp(q, p, r * 0.36), q, 1, col);
                star(c, q, round(3. * r), GOLD);
            }
        }
    }
}

fn bow(c: &mut Image, u: f32, scale: f32, nock: i32, bend: f32, jade: Color) {
    let (x, y) = (218, AXIS);
    let pos = |dx: i32, dy: i32| {
        let flex = round(dy.abs() as f32 * 0.56 * bend);
        (
            x + round((dx - flex) as f32 * scale),
            y + round(dy as f32 * scale),
        )
    };
    light(c, (x, y), round(81. * scale), jade, 0.63 * scale);
    for side in [-1, 1] {
        let limb = |dx, dy| pos(dx, side * dy);
        let notch = limb(-29, 46);
        // Silk wisps trail the limb during draw and snap back on release.
        let ribbon = |t: f32| {
            let k = 1. - t;
            let wave = (k * 8. - u * 21.).sin() * 11.;
            (
                notch.0 - round(k * (78. + 51. * bend) * scale),
                notch.1 - side * round((41. + wave) * k * scale),
            )
        };
        trail(c, ribbon, 1., 1., 5. * scale, jade);
        star(c, ribbon(0.), round(4. * scale), PALE);
        line(c, notch, (nock, y), 3, DEEP);
        line(c, notch, (nock, y), 1, LIGHT);
        // Bent limbs have gold rims, a dark recess, and an inlaid jade spine.
        let points = [
            (0, 0),
            (1, 12),
            (-2, 19),
            (-11, 28),
            (-26, 36),
            (-31, 42),
            (-29, 46),
            (-17, 52),
        ];
        for (w, col) in [(13, DARK), (11, BRONZE), (9, GOLD), (6, DEEP), (3, jade)] {
            for (j, pair) in points.windows(2).enumerate() {
                let [(a, b), (d, e)] = [pair[0], pair[1]];
                let width = round((w - j as i32 / 2) as f32 * scale);
                if width > 0 {
                    line(c, limb(a, b), limb(d, e), width, col);
                }
            }
        }
        for i in 0..3 {
            let root = limb(-6 - i * 7, 18 + i * 5);
            let tip = limb(20 - i * 15, 41 + i * 3);
            shard(
                c,
                root,
                tip,
                round(5. * scale),
                if i == 1 { jade } else { GOLD },
            );
        }
        orb(c, limb(-6, 22), round(5. * scale), jade);
        star(c, notch, round((5. + 2. * (u * 28.).sin()) * scale), GOLD);
    }
    let w = round(5. * scale);
    c.rect(x - w, y - 2 * w, 2 * w + 1, 4 * w + 1, BRONZE);
    for j in -2..=2 {
        line(c, pos(-5, j * 4 - 1), pos(5, j * 4 + 1), 2, GOLD);
    }
}

fn arrow(c: &mut Image, tip: Pt, size: f32, jade: Color) {
    let (x, y) = tip;
    let tail = (x - round(196. * size), y);
    ray(c, tail, tip, round(4. * size), GOLD);
    for side in [-1, 1] {
        for i in 0..4 {
            let root = (tail.0 + round((13 + i * 8) as f32 * size), y);
            let end = (root.0 - round(19. * size), y + side * round(9. * size));
            line(c, root, end, 5, DEEP);
            line(c, root, end, 3, jade);
            line(c, root, end, 1, LIGHT);
        }
        let barb = (x - round(48. * size), y + side * round(15. * size));
        line(c, barb, tip, 5, BRONZE);
        line(c, barb, tip, 3, GOLD);
        line(c, barb, tip, 1, LIGHT);
        line(c, barb, (x - round(31. * size), y), 3, GOLD);
    }
    shard(c, (x - round(45. * size), y), tip, round(8. * size), jade);
    star(c, (x - round(29. * size), y), round(8. * size), LIGHT);
    light(c, tip, 37, GOLD, 0.78 * size);
}

pub(super) fn draw(c: &mut Image, u: f32, first: Color, second: Color) {
    let jade = mix(JADE, second, 59);
    let gold = mix(GOLD, first, 74);
    let scale = out(ramp(u, 0.08, 0.31)) * (1. - ease(ramp(u, 0.59, 0.82)));
    let pull = ease(ramp(u, 0.21, 0.43));
    let recoil = out(ramp(u, 0.5, 0.57));
    let bend = pull - recoil;
    let nock = 218 - round((43. + 88. * bend) * scale);
    if scale > 0.07 {
        bow(c, u, scale, nock, bend, jade);
    }
    let materialize = ease(ramp(u, 0.22, 0.38));
    let flight = ramp(u, 0.5, 0.64);
    if materialize > 0. {
        let tip = (
            nock + round(196. * materialize) + round(flight * 322.),
            AXIS,
        );
        if flight > 0. && u < 0.83 {
            let power = 1. - ease(ramp(u, 0.64, 0.83));
            let to = (tip.0.min(480), AXIS);
            ray(c, (nock, AXIS), to, round(11. * power), gold);
            for s in [-1, 1] {
                let path = |t: f32| {
                    let (x, y) = lerp((nock, AXIS), to, t);
                    (
                        x,
                        y + s * round((t * 11. - u * 36.).sin() * arc(t) * 16. * power),
                    )
                };
                trail(c, path, 1., 1., 4. * power, jade);
            }
        }
        if tip.0 < 685 {
            arrow(c, tip, materialize, jade);
        }
    }
    flares(c, u, gold);
}
