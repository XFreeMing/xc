//! The last clash releases the losing commander in mid-air. Each landing
//! starts at that same pose, with separate flight, contact and recovery beats.
use super::*;
use std::f32::consts::{PI, TAU};

fn ramp(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0., 1.)
}
fn arc(p: f32) -> f32 {
    4. * p * (1. - p)
}
fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

// Rotate one freshly posed pixel figure about the waist. Only opaque texels
// take part so the hat, cape and the player's chosen face all travel together.
fn tumble(c: &mut Image, body: &Image, x: i32, y: i32, angle: f32, width: f32, height: f32) {
    let (sin, cos) = angle.sin_cos();
    for j in -39..=(116 - y).min(39) {
        for i in -40..=40 {
            let a = 44 + round((i as f32 * cos + j as f32 * sin) / width);
            let b = 44 + round((j as f32 * cos - i as f32 * sin) / height);
            if !(0..body.width).contains(&a) || !(0..body.height).contains(&b) {
                continue;
            }
            if body.rgba[((b * body.width + a) * 4 + 3) as usize] != 0 {
                c.rect(x + i, y + j, 1, 1, body.sample(a, b));
            }
        }
    }
}

fn skid(c: &mut Image, x: i32, u: f32) {
    if !(0.0..1.).contains(&u) {
        return;
    }
    for side in [-1, 1] {
        for k in 0..7 {
            let p = (u * 1.4 - k as f32 * 0.05).clamp(0., 1.);
            let x = x + side * (10 + round(p.sqrt() * (17. + (k * 13 % 16) as f32)));
            let y = 114 - round(arc(p) * (5. + (k * 7 % 15) as f32));
            let r = round((1. - p) * (4 + k % 4) as f32);
            if r == 0 {
                continue;
            }
            c.oval(x, y, r + 1, r, 0xb75d41);
            c.oval(x, y - 2, r, r - 1, 0xffcf80);
            c.rect(x - 1, y - r, 3, 1, 0xfff6c9);
        }
    }
}
fn dizzy(c: &mut Image, x: i32, y: i32, t: f32, chicks: bool) {
    for i in 0..3 {
        let angle = TAU * (t + i as f32 / 3.);
        let (dx, dy) = (round(angle.cos() * 17.), round(angle.sin() * 4.));
        let (x, y) = (x + dx, y + dy);
        if !chicks {
            gear::star(c, x, y, 4, 0xffac1a);
            continue;
        }
        let s = if dy > 0 { -1 } else { 1 };
        c.oval(x, y, 5, 4, 0x712d30);
        c.oval(x, y - 1, 4, 3, 0xffd429);
        c.oval(
            x - s * 3,
            y - round((angle * 4.).sin() * 2.),
            2,
            1,
            0xfff4c1,
        );
        c.rect(x + 2 * s, y - 2, 1, 2, 0x3a1c32);
        c.rect(x + 5 * s - 1, y, 3, 1, 0xff8327);
        c.rect(x - 1, y - 5, 1, 2, 0xffed6e);
    }
}
fn boots(c: &mut Image, x: i32, t: f32, ink: Color) {
    for (i, d) in [-1, 1].into_iter().enumerate() {
        let kick = round((t * 37. + PI * i as f32).sin() * 4.);
        let toe = x + d * (10 + kick);
        c.line(x + d * 4 - 3, 99, toe - 3, 83 + kick, 7, ink);
        c.line(x + d * 4 - 2, 99, toe - 2, 85 + kick, 5, 0x545073);
        c.rect(toe - 4, 80 + kick, 10, 7, ink);
        c.rect(toe - 3, 81 + kick, 8, 2, 0xfbae44);
        c.rect(toe - 2, 84 + kick, 6, 2, 0x896053);
    }
}

pub(super) fn draw(c: &mut Image, squad: &Squad, team: usize, variant: usize, u: f32, t: f32) {
    let u = u.clamp(0., 1.);
    let mode = variant % FALL_NAMES.len();
    let (launch, _, mut pose) = Strike::new(2, 1, 0.66).unwrap().leader(0);
    let landing = [0.32, 0.42, 0.31, 0.32, 0.66, 0.33][mode];
    let p = ramp(u, 0., landing);
    let settle = ramp(u, landing, 1.);
    let kick = ramp(u, 0., 0.13);
    let bounce = arc(ramp(settle, 0., 0.24));
    let squash = arc(ramp(settle, 0., 0.13));
    let mut x = launch - round(20. * p - 12. * p * p);
    let mut height = 1. - 0.28 * squash;
    let mut width = 1. + 0.23 * squash;
    let mut y = 94. - (1. - p) * pose.lift as f32 - arc(p) * 14. - bounce * 4. + squash * 6.;
    let angle;
    let wobble = (u * 43.).sin();
    let mut flip = false;
    let kit = squad.kits[team][0];
    let style = squad.styles[team][0];
    let ink = PALETTES[team][0];

    c.location(if team == 0 { 0 } else { 480 }, 0, team, 5);

    for i in 0..5 {
        let end = round(23. * (1. - kick));
        if end > 0 {
            c.line(x + 18, 83 + 6 * i, x + 18 + end, 85 + 6 * i, 1, 0xffdf8d);
        }
    }
    pose.lift = 0;
    pose.flash = false;
    pose.lean = round(pose.lean as f32 * (1. - kick));
    pose.swing = 0.;
    pose.duck = 1;
    pose.stride = round(3. + 2. * wobble);
    match mode {
        0 => {
            angle = -0.33 * arc(p) - 0.17 * settle;
            let sit = ease(ramp(u, 0.24, 0.43));
            y += sit * 10.;
            pose.lean -= round(sit * 2.);
        }
        1 => {
            angle = -PI * ease(p);
            y += settle * 10. - 14. * arc(p);
            pose.stride += round(kick * 4.);
        }
        2 => {
            let spin = (u / 0.55).min(1.);
            let a = TAU * 3. * (1. - (1. - spin).powi(2));
            width *= a.cos().abs().max(0.14);
            flip = a.cos() < 0.;
            x += round(7. * a.sin());
            let faint = ease(ramp(u, 0.62, 0.81));
            angle = (0.10 * wobble + 0.16 * (u * 18.).sin()) * (1. - faint) + 1.34 * faint;
            pose.lean = round(2. * (u * 21.).sin());
            y += 3. * settle + 5. * faint - 3. * arc(faint);
        }
        3 => {
            let roll = ramp(settle, 0., 0.61);
            let hop = ramp(settle, 0.61, 0.84);
            angle = -TAU * (p + roll) - PI * 0.48 * ease(hop);
            x += round(36. * roll - 8. * hop);
            y -= arc(roll) * 24. + arc(hop) * 9.;
            y += hop * 7.;
            pose.stride = round((u * 52.).sin() * 5.);
        }
        4 => {
            let drift = TAU * p * 1.63;
            x += round(19. * drift.sin() * kick);
            angle = -kick * drift.cos() * 0.94 * (1. - settle);
            y -= arc(p) * 23.;
            let flat = ease(ramp(u, landing - 0.09, landing + 0.03));
            height = 1. - flat * 0.77 + 0.05 * bounce;
            width = 1. + flat * 0.25;
            y += flat * 14.;
        }
        _ => {
            angle = -PI * 0.5 * ease(p) + 0.18 * bounce;
            y += 8. * p;
            pose.stride = round((u * 23.).sin() * 2.);
        }
    }

    c.oval(x, 115, 21 + round(6. * squash), 2, 0x663040);
    // The prop follows its own parabola and bounces before its owner lands.
    let toss = ramp(u, 0., 0.45);
    let tx = launch + 17 + round(24. * toss);
    let ty = round(89. + 20. * toss - 46. * arc(toss) - 5. * arc(ramp(u, 0.45, 0.58)));
    if kit.weapon != u8::MAX {
        gear::projection(c, kit, (tx, ty), 0.56 + toss * (TAU + 1.), 0.82);
    }
    if style[2] != 0 {
        c.reset();
        familiar::draw(
            c,
            style[2],
            (if team == 0 { x } else { 480 - x }, 112),
            team,
            t,
            false,
            false,
        );
        c.location(if team == 0 { 0 } else { 480 }, 0, team, 5);
    }
    let mut body = Image::blank(88, 72);
    Fighter {
        team,
        x: 44,
        y: 64,
        leader: true,
        weapon: 3,
        kit,
        pose,
        student: squad.lineup[team][0].map(|mut parts| {
            // Play the expression on the battle sprite only, leaving the saved portrait intact.
            parts[1] = if u < 0.27 {
                4
            } else {
                [9, 6, 8, 6, 4, 6][mode]
            };
            parts[3] = if u < 0.27 {
                4
            } else {
                [4, 2, 6, 4, 0, 6][mode]
            };
            parts
        }),
        style: [style[0], style[1], 0],
    }
    .draw(&mut body, t, true);
    // Clip the lower legs into the dust for the seated and half-buried poses.
    if (mode == 0 || mode == 1) && p >= 0.96 {
        let start = if mode == 0 { 54 } else { 56 };
        body.rgba[start * 88 * 4..].fill(0);
    }
    tumble(
        c,
        &body,
        x,
        round(y),
        angle,
        if flip { -width } else { width },
        height,
    );
    if mode == 0 && p > 0.94 {
        for k in [0, 1] {
            let yy = 108 + k * 4 - round((u * 27. + k as f32 * PI).sin() * 1.5);
            c.line(x - 3, yy - 4, x + 14, yy - 3, 6, ink);
            c.line(x, yy - 3, x + 14, yy - 2, 4, PALETTES[team][3]);
            c.rect(x + 13, yy - 6, 8, 9, ink);
            c.rect(x + 15, yy - 5, 5, 3, 0xffc65b);
        }
        dizzy(c, x - 5, 61, u * 1.4, false);
    }
    if mode == 1 && p > 0.95 {
        boots(c, x, u, ink);
        c.oval(x, 113, 23, 6, 0x71343d);
        for j in -3i32..=3 {
            let yy = 111 - (3 - j.abs()) * 2;
            c.oval(x + j * 6, yy, 6, 4, 0xbb6547);
            c.rect(x + j * 6 - 3, yy - 4, 5, 1, 0xffbd70);
        }
        c.line(x, 104, x, 90, 2, 0x216640);
        c.oval(x - 4, 91, 4, 2, 0x4aeb93);
        c.oval(x + 4, 88, 5, 2, 0xbdff69);
    }
    if mode == 2 && settle > 0.18 {
        let faint = ease(ramp(u, 0.62, 0.81));
        dizzy(
            c,
            x + round(20. * faint),
            57 + round(13. * faint),
            u * 1.8,
            true,
        );
    }
    if mode == 3 && settle > 0.67 {
        dizzy(c, x - 12, 78, u * 2., false);
    }
    if mode == 4 && settle > 0. {
        for i in 0..4 {
            let yy = 99 - round((settle * 21. + i as f32 * 1.7).sin() * 3.);
            c.line(x - 21 + i * 14, yy, x - 18 + i * 14, yy - 7, 2, 0xffefc5);
        }
    }
    if mode == 5 && p == 1. {
        // Snore bubbles and tiny Zs rise at different speeds.
        for j in 0..3 {
            let d = (u * 1.35 + j as f32 / 3.).fract();
            let (x, y) = (x - 14 + round(13. * d), 86 - round(30. * d));
            let w = 4 + round(d * 4.);
            c.rect(x, y, w, 2, 0xfff7d7);
            c.line(x + w - 2, y, x, y + w - 2, 2, 0xfff7d7);
            c.rect(x, y + w, w, 2, 0xfff7d7);
        }
    }
    skid(c, x, (u - landing) * 5.);
    if mode == 2 {
        skid(c, x, (u - 0.78) * 5.);
    }
    if mode == 3 {
        skid(c, x, (settle - 0.61) * 6.);
    }
    c.reset();
}
