//! An ice bud unfolds in three whorls. Each petal detaches at the
//! instant of contact and carries its own facets into the debris.
use super::*;

fn petal(c: &mut Image, root: Pt, tip: Pt, w: f32, hue: Color) {
    let a = ((tip.1 - root.1) as f32).atan2((tip.0 - root.0) as f32);
    let spine = lerp(root, tip, 0.54);
    let jewel = lerp(root, tip, 0.38);
    for (sign, tint) in [(1., 0x1665bd), (-1., 0x5942b6)] {
        let outer = polar(spine, a + FRAC_PI_2, sign * w);
        let shoulder = polar(lerp(root, tip, 0.76), a + FRAC_PI_2, sign * w * 0.69);
        let base = polar(lerp(root, tip, 0.28), a + FRAC_PI_2, sign * w * 0.82);
        facet(c, &[root, base, outer, shoulder, tip], tint);
        facet(c, &[base, outer, jewel], mix(tint, hue, 94));
        facet(c, &[outer, shoulder, jewel], mix(tint, hue, 183));
        facet(
            c,
            &[jewel, shoulder, tip],
            mix(hue, PALE, if sign > 0. { 48 } else { 151 }),
        );
        for (p, q) in [
            (root, base),
            (base, outer),
            (outer, shoulder),
            (shoulder, tip),
        ] {
            line(c, p, q, 1, PALE);
        }
        line(c, jewel, lerp(outer, shoulder, 0.5), 1, hue);
    }
    line(c, root, tip, 1, LIGHT);
}

pub(super) fn draw(c: &mut Image, u: f32, first: Color, second: Color) {
    let grow = out(ramp(u, 0.07, 0.37));
    let break_up = ramp(u, 0.61, 0.92);
    let strength = grow * (1. - ease(break_up));
    if strength <= 0.01 {
        return;
    }
    let pulse = ramp(u, 0.49, 0.58) * (1. - ramp(u, 0.58, 0.64));
    let hue = mix(CYAN, second, 36);
    let center = (240, 111 - round(22. * grow));
    light(c, (240, 62), 107, 0x2cceff, 0.78 * strength);
    // The shelf of ice propagates out from the stem, not across the HUD.
    for s in [-1, 1] {
        for i in 0..10 {
            let t = ramp(u, 0.12 + i as f32 * 0.019, 0.43 + i as f32 * 0.014);
            let x = 240 + s * (20 + i * 21);
            let h = round((22 + (i * 41 % 61)) as f32 * strength * t);
            if h > 2 {
                let tip = (x + s * h / 4, 115 - h);
                shard(c, (x, 116), tip, h / 6, 0x387add);
                star(c, tip, round(4. * strength), hue);
            }
        }
    }
    // Open from the outer leaves inwards. The back row is higher,
    // the front row bends down to reveal the golden stamens.
    for row in 0..3 {
        let bloom = ease(ramp(u, 0.14 + row as f32 * 0.06, 0.4 + row as f32 * 0.04));
        let reach = [78., 65., 48.][row] * grow;
        let n = [5, 4, 3][row];
        for i in (0..n).rev() {
            let f = i as f32 / (n - 1) as f32;
            for s in [-1, 1] {
                if i == 0 && row == 0 && s < 0 {
                    continue;
                }
                let angle = -FRAC_PI_2
                    + s as f32 * (bloom * (1.15 * f + row as f32 * 0.23) + 0.1 * f - 0.08 * pulse);
                let drift = out(break_up) * (89. + 25. * i as f32);
                let mut root = polar(center, angle, drift);
                root.1 += row as i32 * 4 + round(116. * break_up * break_up);
                let len = reach * (1. + 0.45 * f * bloom) * (1. - out(break_up));
                let mut tip = polar(root, angle + s as f32 * 2. * break_up, len);
                tip.0 += s * round((f + 0.2) * bloom * 20. * strength);
                if len < 2. {
                    continue;
                }
                let col = [0x689aff, hue, 0x8afaff][row];
                petal(c, root, tip, (18. - row as f32 * 2.) * strength, col);
                star(
                    c,
                    tip,
                    round((3. + 2. * (u * 28. + i as f32).sin()) * strength),
                    PALE,
                );
            }
        }
        if row == 1 {
            for i in -5..=5 {
                let a = -FRAC_PI_2 + i as f32 * 0.19;
                let tip = polar(
                    center,
                    a,
                    (40. + 5. * (i as f32 * 2.).cos()) * bloom * strength,
                );
                line(c, center, tip, 2, GOLD);
                star(c, tip, round(5. * strength * bloom), LIGHT);
            }
        }
    }
    let seed = (240, center.1 - round(31. * grow));
    star(
        c,
        seed,
        round((12. + 18. * pulse) * strength),
        mix(GOLD, first, 44),
    );
    if break_up > 0. {
        splash(c, seed, break_up, hue, 51, 154.);
    }
}
