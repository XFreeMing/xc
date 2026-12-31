//! Evolved attacks. This pass always runs under the two player sprites.
//! The secondary strikes share the first hit's clock and carry no game state.
use super::*;

pub(super) fn halo(c: &mut Image, d: Dye, u: f32) {
    let r = 15. + out(u) * 20.;
    let point = |i: i32| {
        let a = u * 2.5 + TAU * i as f32 / 72.;
        (round(r * a.cos()), 62 + round(r * a.sin()))
    };
    for i in 0..72 {
        if i % 9 < 6 {
            let (x, y) = point(i);
            let (xx, yy) = point(i + 1);
            c.line(x, y, xx, yy, 1, d.2);
        } else if i % 9 == 7 {
            let (x, y) = point(i);
            glint(c, x, y, 2, GOLD);
        }
    }
}

// Sparkling blade-shaped light, tapered at both the joint and the tip.
fn plume(c: &mut Image, (x, y): (i32, i32), (xx, yy): (i32, i32), w: f32, d: Dye) {
    let (dx, dy) = (xx - x, yy - y);
    let n = dx.abs().max(dy.abs()).max(1);
    for i in 0..=n {
        let f = i as f32 / n as f32;
        let r = round((f * PI).sin() * w);
        let (a, b) = (x + dx * i / n, y + dy * i / n);
        for (k, col) in [(r + 1, d.1), (r, d.2), (r / 2, d.3), (0, WHITE)] {
            if dx.abs() > dy.abs() {
                c.rect(a, b - k, 1, k * 2 + 1, col)
            } else {
                c.rect(a - k, b, k * 2 + 1, 1, col)
            }
        }
    }
}

fn crescent(c: &mut Image, x: i32, y: i32, r: i32, d: Dye) {
    for j in -r..=r {
        let dx = round(((r * r - j * j) as f32).sqrt());
        let w = round(dx as f32 * 0.37);
        c.rect(x + dx - w - 1, y + j, w + 3, 1, d.1);
        c.rect(x + dx - w, y + j, w + 1, 1, d.2);
        c.rect(x + dx, y + j, 1, 1, WHITE);
    }
}
fn symbol(c: &mut Image, id: u8, (x, y): (i32, i32), r: i32, d: Dye) {
    match id {
        1 => {
            // five radial petals
            for i in 0..5 {
                let a = i as f32 * TAU / 5. + 0.3;
                let (u, v) = (x + round(a.cos() * r as f32), y + round(a.sin() * r as f32));
                c.oval(u, v, r / 2 + 2, r / 2 + 2, d.1);
                c.oval(u, v, r / 2 + 1, r / 2 + 1, d.2);
                c.rect(u - 1, v - 2, 2, 2, d.3);
            }
            c.oval(x, y, r / 2, r / 2, GOLD);
        }
        2 => {
            // Foxfire
            c.oval(x, y, r, r, d.1);
            let h = 2 * r;
            plume(c, (x, y + r), (x - r, y - h), r as f32 * 0.53, d);
            plume(c, (x, y + r), (x + r / 2, y - r), r as f32 * 0.5, d);
        }
        3 => {
            for i in 0..5 {
                let a = i as f32 * TAU / 5. - PI / 2.;
                plume(
                    c,
                    (x, y),
                    (
                        x + round(a.cos() * r as f32 * 1.5),
                        y + round(a.sin() * r as f32 * 1.5),
                    ),
                    r as f32 * 0.34,
                    d,
                );
            }
        }
        4 => {
            // Feather vanes
            for j in -2..=2 {
                let y = y + j * r / 2;
                plume(c, (x - r, y - r), (x + r, y), 1.5, d);
            }
        }
        5 => crescent(c, x - r / 2, y, r + 2, d),
        6 => {
            // Paw beans
            for j in [-3i32, -1, 1, 3] {
                let (x, y) = (x + j * r / 2, y - 2 * r + j.abs() * r / 3);
                c.oval(x, y, r / 3 + 1, r / 2 + 1, d.1);
                c.oval(x, y, r / 3, r / 2, d.2);
                c.rect(x, y - 1, 1, 1, WHITE);
            }
            c.oval(x, y, r, r, d.1);
            c.oval(x, y, r - 1, r - 1, d.2);
        }
        7 => {
            c.oval(x, y, r, r, d.1);
            c.oval(x, y, r - 1, r - 1, d.3);
            c.oval(x + 1, y + 1, r - 2, r - 2, d.2);
            glint(c, x - r / 2, y - r / 2, 2, WHITE);
        }
        _ => {
            for s in [-1, 1] {
                c.oval(x + s * r, y - r / 2, r - 1, r, d.1);
                c.oval(x + s * r, y - r / 2, r - 2, r - 1, d.2);
                c.oval(x + s * r / 2, y + r / 2, r / 2, r / 2, d.3);
                glint(c, x + s * r, y - r / 2, 1, d.3);
            }
            c.rect(x, y - r / 2, 1, r + 2, WHITE);
        }
    }
    glint(c, x, y, (r / 3).max(1), WHITE);
}

fn spirit(c: &mut Image, id: u8, myth: bool, n: i32, d: Dye, v: f32, fade: f32) {
    // The orb travels high over the commanders, then drops into the impact.
    let path = |u: f32, offset: f32| {
        let x = round(u * n as f32);
        let y = round(62. + 20. * u.powi(2) - (33. + offset) * (u * PI).sin());
        (x, y)
    };
    for track in -1i32..=1 {
        if track != 0 && !myth {
            continue;
        }
        let f = v + fade * 0.93 - track.abs() as f32 * 0.09;
        let offset = track as f32 * 10.;
        for i in 0..31 {
            let a = f - i as f32 * 0.019;
            if !(0.02..=1.).contains(&a) {
                continue;
            }
            let (x, y) = path(a, offset);
            let (xx, yy) = path(a - 0.019, offset);
            let w = if track == 0 { 1 + (30 - i) / 15 } else { 1 };
            c.line(x - 1, y - 1, xx - 1, yy - 1, w + 2, d.1);
            c.line(x, y, xx, yy, w, if i < 17 { d.3 } else { d.2 });
            if i % 7 == 6 {
                glint(
                    c,
                    x,
                    y + round((a * 23.).cos() * 7.),
                    2,
                    if myth { GOLD } else { d.3 },
                );
            }
        }
        if (0.03..1.).contains(&f) {
            symbol(c, id, path(f, offset), if track == 0 { 7 } else { 3 }, d);
        }
    }
    if fade <= 0.0 {
        return;
    }
    let reach = out(fade);
    if myth {
        match id {
            1 | 2 | 4 => {
                // A lotus, nine-tail fan or peacock volley.
                let count = if id == 1 { 3 } else { 4 };
                for j in -count..=count {
                    let a = j as f32 * 1.36 / count as f32;
                    let drift = if id == 2 {
                        6. * (fade * 10. + a * 5.).sin()
                    } else {
                        0.
                    };
                    let r = (58. + (j % 2) as f32 * 5.) * out(ramp(fade, 0., 0.58));
                    let end = (n + round(r * a.sin() + drift), 85 - round(r * a.cos()));
                    let close = ease(ramp(fade, 0.44, 0.91));
                    if close < 1. {
                        plume(
                            c,
                            (
                                n + round((end.0 - n) as f32 * close),
                                85 + round((end.1 - 85) as f32 * close),
                            ),
                            end,
                            if id == 4 { 2. } else { 5. },
                            d,
                        );
                    }
                }
            }
            3 => {
                for i in 0..8 {
                    let f = fade * 1.6 - (17 * i % 8) as f32 * 0.1;
                    if !(0.0..1.).contains(&f) {
                        continue;
                    }
                    let (x, y) = (n - 75 + i * 14 + round(f * 42.), 35 + round(f * 61.));
                    plume(c, (x - 10, y - 18), (x, y), 2.4, d);
                    symbol(c, 3, (x, y), 4, d);
                }
            }
            5 => {
                let r = round((fade * PI).sin() * 32.);
                if r > 2 {
                    crescent(c, n - 16, 51, r, d);
                    glint(c, n - 4, 46, r / 3, GOLD);
                }
            }
            6 | 8 => {
                for j in 0..4 {
                    let u = fade * 1.65 - j as f32 * 0.19;
                    if !(0.0..1.).contains(&u) {
                        continue;
                    }
                    let x = n - 42 + j * 26;
                    let y = 64 - 10 * (j % 2) - round(out(u) * 14.);
                    symbol(c, id, (x, y), round((PI * u).sin() * 7.) + 3, d);
                }
            }
            _ => tortoise(c, n, d, 1., fade),
        }
    }
    for j in 0..if myth { 9 } else { 6 } {
        let a = j as f32 * 2.67 + 0.23;
        let x = n + round(a.cos() * (12. + reach * 46.));
        let y = 77 - round(a.sin().abs() * (19. + reach * 38.)) + round(18. * fade * fade);
        if fade < 0.65 + (j % 4) as f32 * 0.09 {
            symbol(c, id, (x, y), if myth { 4 } else { 3 }, d);
        }
    }
}

pub(super) fn awaken(c: &mut Image, id: u8, stage: u8, n: i32, d: Dye, v: f32, fade: f32) {
    let myth = stage == 3;
    if id < 9 {
        return spirit(c, id, myth, n, d, v, fade);
    }
    let accent = familiar::livery(id, stage)[4];
    // Scattered scales lead the summon. Mythic storms also leave a comet wake.
    for j in 0..12 {
        let u = v + fade - j as f32 * 0.065;
        if !(0.01..1.).contains(&u) {
            continue;
        }
        let x = round(n as f32 * u);
        let y = round(63. - 38. * (u * PI).sin()) + j * 19 % 24 - 8;
        if myth {
            c.line(x - 12, y + 1, x, y, 1, d.2)
        }
        glint(c, x, y, if j % 3 == 0 { 3 } else { 1 }, accent);
    }
    if fade <= 0. {
        return;
    }
    let count = if myth { 12 } else { 7 };
    for i in 0..count {
        let angle = PI * (0.05 + 0.9 * i as f32 / (count - 1) as f32);
        let reach = 16. + out(fade) * (37. + (i * 37 % 22) as f32);
        let x = n + round(angle.cos() * reach);
        let y = 90 - round(angle.sin() * reach);
        if fade > 0.7 + 0.07 * (i % 4) as f32 {
            continue;
        }
        glint(c, x, y, 2 + i % 3, accent);
        if myth && fade < 0.6 {
            c.line(
                x,
                y,
                x - round(angle.cos() * 14.),
                y + round(angle.sin() * 14.),
                1,
                d.2,
            );
        }
    }
    // Awakened strikes leave a second, species-specific mark on the sky.
    if !myth && (0.13..0.90).contains(&fade) {
        let u = ramp(fade, 0.13, 0.90);
        let spread = out(u);
        for s in [-1, 1] {
            let x = n + s * round(14. + 38. * spread);
            match id {
                9 => {
                    let end = round(69. * u);
                    let mut a = (x, 18 + end);
                    for i in 1..=6 {
                        let b = (
                            x + s * (i % 2) * 9 - i * s,
                            18 + end + i * (8 - round(6. * u)),
                        );
                        ray(c, a, b, 2, d);
                        a = b;
                    }
                }
                10 => {
                    for j in 0..3 {
                        let y = 18 + j * 10 + round(u * 44.);
                        plume(c, (x - 13, y), (x + 17, y + 27), 2., d);
                    }
                }
                11 => {
                    for j in 0..3 {
                        let y = 74 - round((PI * u).sin() * (53 - j * 8) as f32);
                        plume(c, (x - s * 20, 88), (x + s * j * 8, y), 3., d);
                    }
                }
                _ => {
                    let h = round((PI * u).sin() * 68.);
                    plume(c, (x, 104), (x + s * 9, 104 - h), 7., d);
                }
            }
        }
    }
    // Delayed follow-through concentrates in the open sky above the impact.
    if !myth || !(0.15..0.94).contains(&fade) {
        return;
    }
    let u = ramp(fade, 0.15, 0.94);
    match id {
        9 => {
            for j in [-2i32, -1, 1, 2] {
                let lag = j.abs() as f32 * 0.07;
                let x = n + j * 24;
                let mut last = (x, 17);
                for i in 1..=10 {
                    let next = (
                        x - j * i * 2 + round((u * 23. + i as f32 * 17.).cos() * 7.),
                        17 + i * 7,
                    );
                    if (u - lag - 0.42..u - lag).contains(&(i as f32 * 0.042)) {
                        ray(c, last, next, 2, Dye(d.0, d.1, accent, WHITE));
                    }
                    last = next;
                }
            }
        }
        10 => {
            for i in -1..=1 {
                let p = |f: f32| {
                    (
                        n + 45 + i * 13 - round(f * 86.),
                        21 + i * 3 + round(f * 73.),
                    )
                };
                let f = (u * 1.85).min(1.);
                plume(
                    c,
                    p((u * 1.85 - 0.85).max(0.)),
                    p(f),
                    3.,
                    Dye(d.0, d.1, accent, WHITE),
                );
            }
        }
        11 => {
            for side in [-1, 1] {
                for j in 1..=7 {
                    let width = round((PI * u).sin() * (17 + j * 8) as f32);
                    plume(c, (n, 80), (n + side * width, 12 + j * 8), 3., d);
                }
            }
        }
        _ => {
            // A second tide of rising, faceted crystals at both edges.
            for side in [-1, 1] {
                for j in 0..6 {
                    let x = n + side * (26 + j * 9);
                    let h = round(
                        ((u * 1.24 - j as f32 * 0.05).clamp(0., 1.) * PI).sin()
                            * (89 - j * 6) as f32,
                    );
                    if h > 4 {
                        plume(c, (x, 110), (x + side * 10, 110 - h), 6., d);
                    }
                }
            }
        }
    }
}
