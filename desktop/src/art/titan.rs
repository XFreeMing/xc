//! A six-armed celestial guardian. The hands rise in sequence, the six
//! elements converge on the breastplate and a curtain of light follows.
use super::*;

const BROWN: Color = 0x502039;
const COPPER: Color = 0xb94a21;
const BRASS: Color = 0xf7921b;
const IVORY: Color = 0xffed92;
const JADE: Color = 0x24fadd;
const MID: i32 = 240;
const FOCUS: Pt = (MID, 74);

fn gem(c: &mut Image, (x, y): Pt, size: i32, col: Color) {
    if size < 1 {
        return;
    }
    let top = (x, y - size);
    let bottom = (x, y + size);
    for s in [-1, 1] {
        let corner = (x + s * size * 3 / 4, y);
        let edge = (x + s * size / 3, y);
        facet(
            c,
            &[top, corner, bottom],
            mix(col, DARK, if s > 0 { 105 } else { 40 }),
        );
        facet(
            c,
            &[top, edge, bottom],
            mix(col, LIGHT, if s > 0 { 70 } else { 181 }),
        );
        line(c, corner, top, 1, LIGHT);
        line(c, corner, bottom, 1, col);
    }
}

fn arm(c: &mut Image, s: i32, tier: i32, u: f32, lift: f32, col: Color) -> Pt {
    // Upper arms lead the six separate arcs. The palms face up, with a
    // short thumb on the inside and overlapping fingers cradling each gem.
    let open = out(ramp(
        u,
        0.09 + tier as f32 * 0.045,
        0.37 + tier as f32 * 0.046,
    ));
    let wind = (u * 19. + tier as f32 * 1.3).sin();
    let draw_in = ease(ramp(u, 0.46, 0.58)) * (1. - out(ramp(u, 0.61, 0.72)));
    let reach = [66, 118, 179][tier as usize] - round(draw_in * (13 + 18 * tier) as f32);
    let drop = round((1. - lift) * 142.);
    let base = (MID + s * 29, 83 + drop);
    let hand = (
        MID + s * round(reach as f32 * (0.3 + 0.7 * open)),
        drop + 123 - round(open * (85. - tier as f32 * 17. + wind * 2. - draw_in * 14.)),
    );
    let elbow = (hand.0 - s * (7 + 11 * tier), hand.1 + 31);
    let wrist = (hand.0 - s * 4, hand.1 + 11);
    for (w, color) in [(22, DARK), (19, COPPER), (14, BRASS), (9, BROWN)] {
        line(c, base, elbow, w, color);
    }
    for i in 1..=4 {
        let p = lerp(elbow, base, i as f32 * 0.17);
        line(c, (p.0 + s * 3, p.1 - 7), (p.0 - s * 3, p.1 + 7), 3, GOLD);
    }
    for (w, tint) in [(22, DARK), (19, BRASS), (14, COPPER), (8, GOLD), (3, IVORY)] {
        line(c, elbow, wrist, w, tint);
    }
    orb(c, elbow, 10, BRASS);
    gem(c, elbow, 7, col);
    let p = |dx, dy| (hand.0 + s * dx, hand.1 + dy);
    for i in 0..4 {
        let joint = p(7 + 2 * i, -2 - i);
        let end = p(10 + 2 * i, -10 - i / 2);
        for (w, tint) in [(5, BROWN), (3, if i % 2 == 0 { IVORY } else { BRASS })] {
            line(c, p(0, 6), joint, w, tint);
            line(c, joint, end, w, tint);
        }
    }
    for (w, tint) in [(6, BROWN), (4, GOLD)] {
        line(c, p(0, 5), p(-9, 0), w, tint);
        line(c, p(-9, 0), p(-11, -6), w, tint);
    }
    c.oval(hand.0, hand.1 + 3, 9, 5, BRASS);
    line(c, p(-7, 0), p(7, 0), 2, IVORY);
    for (y, w, tint) in [(12, 9, BROWN), (12, 6, GOLD), (12, 3, COPPER)] {
        line(c, p(-12, y - 3), p(6, y + 2), w, tint);
    }
    gem(c, wrist, 5, col);
    let at = p(0, -18);
    let charge = open * (1. - ramp(u, 0.47, 0.59));
    if charge > 0. {
        let r = round(charge * (11. + 1.5 * wind));
        light(c, at, 34, col, charge * 0.91);
        ring(c, at, r + 2, r + 2, 1, col);
        gem(c, at, r, col);
        star(c, (at.0, at.1 - r), r / 3, LIGHT);
    }
    at
}

// Mirrored contours build a ridged bronze mask with an opening third eye.
fn guardian(c: &mut Image, y: i32, u: f32) {
    let flare = ramp(u, 0.28, 0.52) * (1. - ramp(u, 0.72, 0.89));
    for s in [-1, 1] {
        let p = |x: i32, h: i32| (MID + s * x, y + h);
        let plate =
            |c: &mut Image, vertices: [Pt; 4], col| facet(c, &vertices.map(|(x, h)| p(x, h)), col);
        plate(c, [(0, 48), (47, 65), (61, 111), (0, 112)], 0x411734);
        for j in (0..5).rev() {
            let k = j * 10;
            plate(
                c,
                [(0, 69 + k), (38, 59 + k), (35, 67 + k), (0, 79 + k)],
                COPPER,
            );
            line(c, p(0, 71 + k), p(40, 59 + k), 4, GOLD);
            line(c, p(0, 70 + k), p(40, 58 + k), 1, LIGHT);
        }
        // Three stepped pauldrons below the swept horns.
        for j in (0..3).rev() {
            let h = 46 + j * 8;
            plate(
                c,
                [(18, h + 15), (46, h), (78, h + 17), (38, h + 22)],
                BROWN,
            );
            plate(
                c,
                [(25, h + 13), (46, h + 2), (70, h + 14), (42, h + 19)],
                BRASS,
            );
            line(c, p(23, h + 12), p(46, h + 1), 2, IVORY);
            line(c, p(46, h + 1), p(71, h + 14), 2, GOLD);
            gem(c, p(46, h + 11), 5, JADE);
        }
        // Flared helmet, cheek guards and stepped chin.
        plate(c, [(0, 8), (25, 16), (36, 53), (0, 67)], DARK);
        plate(c, [(0, 12), (24, 17), (32, 51), (0, 65)], COPPER);
        plate(c, [(0, 17), (21, 22), (19, 52), (0, 66)], BROWN);
        plate(c, [(0, 31), (22, 33), (16, 51), (0, 59)], 0x221434);
        plate(c, [(3, 51), (21, 40), (14, 56), (2, 62)], BRASS);
        plate(c, [(6, 51), (18, 44), (13, 53), (7, 57)], COPPER);
        line(c, p(0, 64), p(14, 54), 2, IVORY);
        for i in 0..3 {
            let a = p(21, 27 + i * 9);
            let b = p(39 - i * 3, 18 + i * 17);
            shard(c, a, b, 6, GOLD);
            line(c, a, b, 1, IVORY);
        }
        // Gold antlers taper to the outside, away from the eyes.
        plate(c, [(12, 20), (38, 12), (54, 1), (39, 25)], COPPER);
        plate(c, [(14, 22), (38, 12), (54, 1), (32, 23)], GOLD);
        line(c, p(17, 21), p(40, 10), 2, IVORY);
        line(c, p(40, 10), p(54, 1), 1, LIGHT);
        plate(c, [(0, 7), (25, 15), (18, 27), (0, 35)], BRASS);
        plate(c, [(0, 12), (20, 19), (14, 24), (0, 28)], COPPER);
        line(c, p(0, 9), p(25, 15), 2, IVORY);
        line(c, p(3, 36), p(24, 25), 5, BRASS);
        line(c, p(3, 34), p(24, 24), 2, LIGHT);
        let eye = mix(0x56173d, JADE, round(255. * flare));
        facet(c, &[p(4, 39), p(20, 33), p(14, 41), p(7, 42)], eye);
        if flare > 0.3 {
            line(c, p(7, 40), p(17, 36), 2, LIGHT);
            star(c, p(12, 38), round(5. * flare), PALE);
        }
        line(c, p(2, 38), p(4, 48), 2, BRASS);
        line(c, p(0, 52), p(8, 50), 1, GOLD);
        line(c, p(0, 59), p(6, 55), 2, BRASS);
    }
    gem(c, (MID, y + 17), 17, GOLD);
    gem(c, (MID, y + 17), round(11. * flare), JADE);
    gem(c, (MID, y + 75), 14, GOLD);
    gem(c, (MID, y + 75), 9, 0xe5334e);
}

pub(super) fn draw(c: &mut Image, u: f32, first: Color, second: Color) {
    let lift = ease(ramp(u, 0.05, 0.32)) * (1. - ease(ramp(u, 0.74, 0.95)));
    if lift <= 0. {
        return;
    }
    let y = round(132. * (1. - lift));
    let sun = (MID, 56 + y);
    light(c, sun, 155, 0xff641a, lift * 0.86);
    for i in 0..52 {
        let a = i as f32 * TAU / 52. + u * 0.27;
        let col = if i % 2 == 0 { 0xff9932 } else { 0x94294b };
        let r = if i % 2 == 0 { 117. } else { 92. };
        let end = polar(sun, a, r * lift);
        shard(c, polar(sun, a, 36.), (end.0, end.1.min(111 + y)), 4, col);
    }
    for (r, col) in [
        (53, BROWN),
        (51, GOLD),
        (48, IVORY),
        (45, COPPER),
        (42, 0x831c37),
    ] {
        c.oval(sun.0, sun.1, r, r, col);
    }
    let mut palms = [(0, 0); 6];
    for s in [-1, 1] {
        for i in (0..3).rev() {
            let index = i as usize + if s > 0 { 3 } else { 0 };
            palms[index] = arm(c, s, i, u, lift, TINT[index]);
        }
    }
    guardian(c, y, u);
    for (i, from) in palms.iter().copied().enumerate() {
        let t = ramp(u, 0.44 + (i % 3) as f32 * 0.022, 0.58);
        if t > 0. && u < 0.65 {
            let path = |k| {
                let (x, y) = lerp(from, FOCUS, k);
                (x, y - round(arc(k) * 19.))
            };
            trail(c, path, t, 1. - ramp(u, 0.58, 0.65), 8., TINT[i]);
            star(c, path(t), 7, TINT[i]);
        }
    }
    let charge = ramp(u, 0.49, 0.59) * (1. - ramp(u, 0.64, 0.75));
    if charge > 0. {
        light(c, FOCUS, 81, GOLD, charge);
        star(c, FOCUS, round(charge * 38.), LIGHT);
        let beam = ramp(u, 0.58, 0.61);
        if beam > 0. {
            ray(
                c,
                FOCUS,
                lerp(FOCUS, TARGET, beam),
                round(charge * 18.),
                mix(first, GOLD, 166),
            );
        }
    }
    if u > 0.61 {
        let wave = out(ramp(u, 0.61, 0.89));
        for s in [-1, 1] {
            for j in 0..12 {
                let p = ramp(u, 0.61 + j as f32 * 0.016, 0.76 + j as f32 * 0.016);
                if p <= 0. || p >= 1. {
                    continue;
                }
                let col = TINT[j as usize % 6];
                let x = MID + s * (j + 1) * 19;
                let tip = (x + s * 18, 113 - round(130. * out(p)));
                let base = (x - s * 24, 113);
                let tail = lerp(base, tip, p * p);
                light(c, tip, 33, col, arc(p) * 0.73);
                shard(c, tail, tip, round(8. * arc(p)), col);
                star(c, tip, round(12. * arc(p)), LIGHT);
                splash(c, tip, p, second, 6, 26.);
            }
            let edge = (MID + s * round(243. * wave), 66);
            shard(c, FOCUS, edge, round(10. * arc(wave)), GOLD);
            star(c, edge, round(23. * arc(wave)), LIGHT);
        }
    }
}
