//! A single, deterministic contact pulse for a quiz answer.
use super::{Image, mix, round};

/// Draw over the opaque 480×132 classroom scene. Each true target is a
/// *recipient* of damage. A simultaneous hit shares one clock and drawing.
pub fn quiz_impact(data: &mut [u8], targets: [bool; 2], roll: usize, progress: f32) {
    if data.len() != 480 * 132 * 4 || !targets.contains(&true) || !(0. < progress && progress < 1.)
    {
        return;
    }
    let mut fx = Image::blank(52, 46);
    fx.location(18, 26, 0, 5);
    let (edge, bright, white) = [
        (0xb6293e, 0xff992e, 0xfff8b3),
        (0x136e89, 0x34efbb, 0xdffff6),
        (0x483597, 0x65ceff, 0xecfcff),
    ][roll % 3];
    let t = ((progress - 0.4) / 0.6).max(0.);
    let pulse = (progress / 0.48).min((1. - progress) / 0.5).min(1.);
    let x = round(30. * (1. - progress / 0.42).max(0.));
    // A tapered streak arrives on the weapon side, below the chin.
    if progress < 0.52 {
        let tail = ((0.52 - progress) * 8.).min(1.);
        for (y, width) in [(-3, 12.), (0, 21.), (3, 8.)] {
            let len = round(width * pulse * tail);
            fx.rect(x, y - 1, len, 3, edge);
            fx.rect(x, y, len, 1, if y == 0 { white } else { bright });
        }
    }
    if t > 0. {
        let travel = 1. - (1. - t).powi(3);
        match roll % 3 {
            0 => {
                // A hot core bursts into embers, then gravity takes over.
                for (u, v) in [
                    (-15, -10),
                    (-5, -24),
                    (12, -22),
                    (25, -11),
                    (19, 5),
                    (5, 11),
                    (-11, 6),
                ] {
                    let point = |k: f32| (round(u as f32 * k), round(v as f32 * k + 8. * t * t));
                    let (a, b) = point(travel);
                    let (c, d) = point((travel - 0.48 * pulse).max(0.));
                    fx.line(c - 1, d - 1, a - 1, b - 1, 3, edge);
                    fx.line(c, d, a, b, 2, bright);
                    fx.rect(a, b, 1, 1, white);
                }
            }
            1 => {
                // Rotating ribbons widen as they rise from the ground.
                for j in 0..3 {
                    let width = 6. + j as f32 * 3. + 6. * travel;
                    let height = 10 - j * 7 - round(10. * t);
                    let point = |n: f32| {
                        let a = n * 0.14 + t * 9. + j as f32 * 2.;
                        (
                            round(width * a.cos()),
                            height + round(4. * a.sin() - 0.18 * n),
                        )
                    };
                    let arc: [_; 32] = std::array::from_fn(|n| point(n as f32));
                    for &[(x, y), (u, v)] in arc.array_windows() {
                        fx.line(x - 1, y - 1, u - 1, v - 1, 3, edge);
                    }
                    for (n, &[(x, y), (u, v)]) in arc.array_windows().enumerate() {
                        fx.line(x, y, u, v, 1, if n > 16 { white } else { bright });
                    }
                }
            }
            _ => {
                // Split, faceted ice crystals with a small glint on each tip.
                for (u, v, h) in [
                    (-13, -7, 5),
                    (-7, 4, 7),
                    (1, -11, 12),
                    (10, 1, 9),
                    (20, -5, 6),
                ] {
                    let a = round(u as f32 * travel);
                    let b = round(v as f32 * travel + 7. * t * t);
                    let h = round(h as f32 * pulse).max(1);
                    for row in -h..=h {
                        let w = (h - row.abs()) / 2;
                        fx.rect(a - w - 1, b + row, w * 2 + 3, 1, edge);
                        fx.rect(a - w, b + row, w * 2 + 1, 1, bright);
                        fx.rect(a - w, b + row, w + 1, 1, white);
                    }
                }
            }
        }
    }
    let r = round(2. * pulse + 6. * (1. - (progress - 0.49).abs() / 0.16).max(0.));
    fx.light((x, 0), 2 * r + 1, bright, 0.78 * pulse);
    fx.rect(x - r, 0, 2 * r + 1, 1, white);
    fx.rect(x, -r, 1, 2 * r + 1, white);
    fx.oval(x, 0, r / 2, r / 2, white);

    let fade = (progress.min(1. - progress) * 7.).min(1.);
    for (n, &[r, g, b, a]) in fx.rgba.as_chunks::<4>().0.iter().enumerate() {
        if a == 0 {
            continue;
        }
        let (x, y) = (184 + n % 52, 71 + n / 52);
        // Keep the entire face clear, including glasses and accessories.
        if x < 200 && y < 94 {
            continue;
        }
        for (side, &hit) in targets.iter().enumerate() {
            if !hit {
                continue;
            }
            let offset = 4 * (480 * y + if side == 0 { x } else { 479 - x });
            let pixel = &mut data[offset..offset + 4];
            let bg = u32::from_be_bytes([0, pixel[0], pixel[1], pixel[2]]);
            let fg = u32::from_be_bytes([0, r, g, b]);
            let color = mix(bg, fg, round(a as f32 * fade));
            pixel[..3].copy_from_slice(&color.to_be_bytes()[1..]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrored_quiz_hits_only_touch_the_selected_side_and_leave_faces_clear() {
        let draw = |sides, roll, t| {
            let mut frame = vec![32; 480 * 132 * 4];
            quiz_impact(&mut frame, sides, roll, t);
            frame
        };
        let blank = draw([false, false], 0, 0.5);
        for t in [0., 1., -1., 2., f32::NAN] {
            assert!(draw([true, true], 0, t) == blank);
        }
        let mut patterns = std::collections::HashSet::new();
        for roll in 0..3 {
            let peak = draw([true, false], roll, 0.5);
            assert!(peak != blank && patterns.insert(peak));
            for i in 1..20 {
                let t = i as f32 / 20.;
                let pair = draw([true, true], roll, t);
                let red = draw([true, false], roll, t);
                let blue = draw([false, true], roll, t);
                for (n, px) in red.as_chunks::<4>().0.iter().enumerate() {
                    let (x, y) = (n % 480, n / 480);
                    assert_eq!(*px, blue.as_chunks::<4>().0[480 * y + 479 - x]);
                    if x >= 240 || (x < 200 && y < 94) {
                        assert_eq!(*px, [32; 4]);
                    } else {
                        assert_eq!(*px, pair.as_chunks::<4>().0[n]);
                    }
                }
            }
        }
    }
}
