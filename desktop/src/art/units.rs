//! Soldiers, standards and timed combat effects at native resolution.
use super::*;
include!("sprites.rs");
#[path = "acting.rs"]
mod acting;
pub use acting::movement;
#[path = "impact.rs"]
mod impact;
use impact::{Pose, Strike};
#[path = "arsenal.rs"]
mod arsenal;
#[path = "gear.rs"]
mod gear;
pub use gear::{coated_icon, mastery_icon};
#[path = "defeat.rs"]
mod defeat;
#[path = "roles.rs"]
mod roles;
#[path = "uniforms.rs"]
mod uniforms;
#[path = "volley.rs"]
mod volley;
#[cfg(target_arch = "wasm32")]
pub use roles::role_face;
pub use roles::role_icon;
pub use volley::{hit_time as volley_hit_time, story_scene};
#[path = "familiar.rs"]
mod familiar;
#[path = "regalia.rs"]
mod regalia;
#[path = "silk.rs"]
mod silk;
use regalia::Outfit;

const PALETTES: [[Color; 14]; 2] = [
    [
        0x241728, 0x462036, 0x841f31, 0xcc2c30, 0xfe5041, 0xff9670, 0xffeb97, 0xffb83d, 0xa34c21,
        0xfffee0, 0x94b6da, 0x4b5074, 0x24223e, 0xffc491,
    ],
    [
        0x1c1932, 0x24224e, 0x173b87, 0x2068c9, 0x3197ff, 0x87deff, 0xfff6c2, 0xf2b557, 0xa95727,
        0xefffff, 0x9ac7ec, 0x45537d, 0x252746, 0xffcba0,
    ],
];

/// Weapon icons in formation order: bow, sabre, shield.
pub fn weapon(kind: usize) -> Vec<u8> {
    let mut c = Image::blank(16, 16);
    for (y, row) in SHAPES[kind % 3].iter().enumerate() {
        for (x, b) in row.bytes().enumerate() {
            let col = match b {
                b'x' => 0x321e32,
                b'y' => 0xffb43b,
                b'h' => 0xffef9c,
                b'r' => 0xbd4934,
                b's' => 0xfff7dc,
                b'b' => 0x7fc1e9,
                b'u' => 0x3c5991,
                b'g' => 0x8c5a39,
                _ => continue,
            };
            c.rect(x as i32, y as i32, 1, 1, col);
        }
    }
    c.rgba
}

fn standard(c: &mut Image, team: usize, t: f32) {
    let p = PALETTES[team];
    c.location([27, 453][team], 107, team, 5);
    c.oval(0, 0, 6, 1, 0x572238);
    c.rect(-1, -57, 3, 58, p[0]);
    c.rect(0, -56, 1, 57, 0xd47939);
    c.rect(-2, -53, 5, 3, p[7]);
    c.rect(-1, -53, 2, 2, p[6]);
    c.rect(-1, -57, 3, 2, p[2]);
    c.rect(0, -58, 1, 3, p[7]);
    c.line(-2, -56, 0, -60, 1, p[6]);
    c.line(0, -60, 2, -56, 1, p[7]);
    c.rect(-21, -50, 25, 2, p[0]);
    c.rect(-22, -50, 25, 1, p[7]);
    for i in 0..19_i32 {
        let y = -48 + round((t * 3.8 + i as f32 * 0.23).sin() * i as f32 * 0.1);
        let x = -2 - i;
        let d = (9 - i).abs();
        let len = 26 + round(d as f32 * 0.58);
        c.rect(x, y, 1, len + 1, p[0]);
        c.rect(x, y, 1, len, p[2]);
        c.rect(
            x,
            y + 1,
            1,
            len - 3,
            if (i as f32 * 0.33 + t * 3.).sin() > 0.36 {
                p[4]
            } else {
                p[3]
            },
        );
        if i == 0 || i == 18 {
            c.rect(x, y, 1, len - 1, p[7]);
        }
        c.rect(x, y + len - 4, 1, 1, p[7]);
        if d < 7 {
            c.rect(x, y + 5 + d, 1, 13 - 2 * d, p[6]);
            if d < 4 {
                c.rect(x, y + 8 + d, 1, 7 - 2 * d, p[2]);
            }
        }
    }
    c.rect(-3, -5, 7, 6, p[0]);
    c.rect(-2, -5, 5, 4, p[8]);
    c.rect(-2, -5, 5, 1, p[7]);
    c.rect(-3, -50, 3, 2, p[6]);
    c.rect(-20, -50, 3, 2, p[6]);
    c.rect(-2, -1, 6, 1, p[0]);
    c.reset();
}

// Let the upper body rise and fall against the belt while the boots stay planted.
fn sprite(c: &mut Image, mask: &[&str], ox: i32, bob: i32, p: &[Color; 14], pose: Pose) {
    for (y, row) in mask.iter().enumerate() {
        let row_y = y as i32 - mask.len() as i32;
        for (x, code) in row.bytes().enumerate() {
            let v = match code {
                b'0'..=b'9' => code - b'0',
                b'a'..=b'd' => code - b'a' + 10,
                _ => continue,
            };
            let (y, h) = if row_y < -7 {
                (row_y + bob, 1)
            } else if row_y == -7 {
                (row_y + bob, 1 - bob)
            } else {
                (row_y, 1)
            };
            let col = ox + x as i32;
            let lean = pose.lean * (-row_y - 4).clamp(0, 21) / 21;
            let boot = pose.stride * (row_y + 7).max(0) * col.signum() / 6;
            c.rect(col + lean + boot, y, 1, h, p[v as usize]);
        }
    }
}

fn armament(c: &mut Image, weapon: usize, p: &[Color; 14], leader: bool, action: f32) {
    match weapon {
        0 => {
            let h = if leader { 12 } else { 9 };
            let width = if leader { 7. } else { 5. };
            for j in -h..=h {
                let z = round(width * (1. - (j as f32 / h as f32).powi(2)));
                c.rect(z - 1, j, 4, 1, p[0]);
                c.rect(z, j, 2, 1, p[7]);
                c.rect(z + 1, j, 1, 1, if j.abs() < h / 2 { p[8] } else { p[6] });
                if j.abs() == h - 2 {
                    c.rect(z - 1, j, 4, 1, p[6]);
                }
            }
            let pull = -3 - round(4. * action);
            for s in [-1, 1] {
                c.line(0, s * h, pull, 0, 1, p[6]);
                c.line(8, s * 2, 11, 0, 2, p[0]);
            }
            c.line(pull - 2, 0, 10, 0, 2, p[8]);
            c.line(pull, 0, 11, 0, 1, p[6]);
            c.line(8, -2, 11, 0, 1, p[9]);
            c.line(8, 2, 11, 0, 1, p[10]);
        }
        1 => {
            let h = if leader { 17 } else { 12 };
            let (sin, cos) = (action * 0.91).sin_cos();
            let turn = |x: i32, y: i32| {
                (
                    round(x as f32 * cos - y as f32 * sin),
                    round(x as f32 * sin + y as f32 * cos),
                )
            };
            let (x, y) = turn(-3, 4);
            let (a, b) = turn(4, -3);
            c.line(x, y, a, b, 3, p[0]);
            c.line(x + 1, y, a, b, 1, p[7]);
            for layer in 0..4 {
                for i in 0..h {
                    let tip = (i - h + 4).max(0);
                    let (offset, w, col) = match layer {
                        0 => (-2 + tip, 7 - tip, p[0]),
                        1 => (-1 + tip, 5 - tip, p[11]),
                        2 => (
                            tip,
                            4 - tip,
                            if (h / 2..h / 2 + 2).contains(&i) {
                                p[9]
                            } else {
                                p[10]
                            },
                        ),
                        _ => (2 + tip / 2, 2 - tip / 2, p[9]),
                    };
                    let u = 3 + i - i * i / (h * 3);
                    let v = -3 - i;
                    let (x, y) = turn(u + offset, v);
                    let (a, b) = turn(u + offset + w - 1, v);
                    c.line(x, y, a, b, if action.abs() > 0.1 { 2 } else { 1 }, col);
                }
            }
            let (x, y) = turn(0, -6);
            let (a, b) = turn(7, 0);
            c.line(x, y, a, b, 3, p[8]);
            c.line(x, y, a, b, 2, p[7]);
            c.rect(x, y, 3, 2, p[6]);
            c.rect(2, -3, 3, 3, p[3]);
        }
        _ => {
            for j in -7_i32..=7 {
                let v = j.abs();
                let y = -10 + v * 2 / 5;
                let h = 21 - v * 11 / 10;
                let x = j + 3;
                c.rect(x, y, 1, h, p[0]);
                if v < 7 {
                    c.rect(x, y + 1, 1, h - 2, if j < 0 { p[8] } else { p[7] });
                    c.rect(x, y + 1, 1, 1, p[6]);
                    c.rect(x, y + 2, 1, h - 5, p[7]);
                }
                if v < 5 {
                    c.rect(x, y + 3, 1, h - 6, if j < 0 { p[2] } else { p[3] });
                    c.rect(x, y + 3, 1, 1, p[4]);
                }
                if v < 4 {
                    c.rect(x, -5 + v, 1, 9 - 2 * v, p[8]);
                    c.rect(x, -5 + v, 1, 8 - 2 * v, p[6]);
                }
            }
            c.rect(2, -3, 3, 4, p[4]);
            c.rect(2, -3, 2, 1, p[9]);
            for x in [-3, 9] {
                c.rect(x, -5, 1, 2, p[6]);
                c.rect(x, 3, 1, 1, p[6]);
            }
        }
    }
    if weapon != 2 {
        c.rect(-2, -1, 4, 4, p[0]);
        c.rect(-1, -1, 3, 3, p[13]);
        c.rect(-1, -1, 3, 1, p[6]);
    }
}

struct Fighter {
    team: usize,
    x: i32,
    y: i32,
    leader: bool,
    weapon: usize,
    kit: Loadout,
    pose: Pose,
    student: Option<[u8; 8]>,
    style: [u8; 3],
}

/// Standalone try-on. Team colors follow the wearer, not the facing direction.
#[allow(dead_code, reason = "also compiled directly by qa/battle-preview.cjs")]
pub fn model(parts: [u8; 8], team: usize, style: [u8; 3], weapon: usize, t: f32) -> Vec<u8> {
    fitting(
        parts,
        team,
        style,
        Loadout::EMPTY,
        Some(weapon),
        t,
        (80, 64, 38, 60),
    )
}

/// Try on the student's actual role and weapon using the battle renderer.
/// The display flag removes the field shadow and changes the companion orbit.
pub fn equipped_model(
    parts: [u8; 8],
    team: usize,
    style: [u8; 3],
    kit: Loadout,
    sheathed: bool,
    t: f32,
) -> Vec<u8> {
    // Reserve a fixed margin for the longest implements and the tallest crowns.
    // Never stretch or recenter a moving figure to fit an individual frame.
    fitting(
        parts,
        team,
        style,
        kit,
        sheathed.then_some(3),
        t,
        (96, 72, 41, 66),
    )
}

fn fitting(
    parts: [u8; 8],
    team: usize,
    style: [u8; 3],
    mut kit: Loadout,
    sample: Option<usize>,
    t: f32,
    (w, h, x, y): (i32, i32, i32, i32),
) -> Vec<u8> {
    let weapon = if let Some(kind) = sample {
        kit.weapon = Loadout::EMPTY.weapon;
        if kind == 3 { 3 } else { kind % 3 }
    } else {
        1
    };
    let mut c = Image::blank(w, h);
    Fighter {
        team: team % 2,
        x,
        y,
        leader: true,
        weapon,
        kit,
        pose: Pose::default(),
        student: Some(parts),
        style,
    }
    .draw(
        &mut c,
        if t.is_finite() {
            t.rem_euclid(3600.)
        } else {
            0.
        },
        true,
    );
    c.rgba
}

/// The full-length catalog model uses the very same pose and layers as a
/// player. Keep enough room beyond both shoulders for the silhouette.
pub fn role_figure(id: u8) -> Vec<u8> {
    let frame = role_motion(id, 0., 0.);
    // Frame the stance at its native resolution. Resampling the entire
    // character to fit a long weapon erases single-pixel features.
    let mut left = 112;
    let mut right = 0;
    for (i, px) in frame.as_chunks::<4>().0.iter().enumerate() {
        if px[3] != 0 {
            left = left.min(i % 112);
            right = right.max(i % 112 + 1);
        }
    }
    let x = ((left + right) / 2).saturating_sub(36).min(112 - 72);
    let mut card = Vec::with_capacity(72 * 64 * 4);
    for y in 18..82 {
        let start = 4 * (y * 112 + x);
        card.extend_from_slice(&frame[start..start + 72 * 4]);
    }
    card
}

/// Isolated model for the movement viewer. Use the same release clock as a
/// regular strike, with the camera tracking the hero instead of the projectile.
pub fn role_motion(id: u8, time: f32, phase: f32) -> Vec<u8> {
    let mut c = Image::blank(112, 88);
    let id = if (id as usize) < crate::armory::ROLES.len() {
        id
    } else {
        0
    };
    let phase = if (0.0..1.0).contains(&phase) {
        phase
    } else {
        0.
    };
    let time = if time.is_finite() { time } else { 0. };
    let u = volley::pose_phase(phase, 0);
    Fighter {
        team: 0,
        x: 46,
        y: 80,
        leader: true,
        weapon: 0,
        kit: Loadout::new(crate::armory::signature_weapon(id), id),
        pose: Pose {
            cast: u,
            ..Pose::default()
        },
        student: Some(roles::role_face(id)),
        style: [0; 3],
    }
    .draw(&mut c, time, true);
    c.rgba
}

/// A standalone companion, independent of the student's clothing.
pub fn companion(id: u8, t: f32) -> Vec<u8> {
    familiar::portrait(
        id,
        if t.is_finite() {
            t.rem_euclid(3600.)
        } else {
            0.
        },
    )
}

pub fn item_icon(slot: usize, id: u8, weapon: usize) -> Vec<u8> {
    if slot == 0 {
        arsenal::icon(id, weapon % 3)
    } else if slot == 2 {
        familiar::icon(id)
    } else if let Some(dress) = silk::Dress::new(id) {
        dress.icon()
    } else {
        regalia::icon(id)
    }
}

impl Fighter {
    fn draw(&self, c: &mut Image, time: f32, display: bool) {
        let Self {
            team,
            x,
            y,
            leader,
            weapon,
            kit,
            pose,
            student,
            style,
        } = *self;
        let Loadout {
            weapon: gear, role, ..
        } = kit;
        let mut p = PALETTES[team];
        let team = if display { 0 } else { team };
        let [finish, cloth, pet] = if student.is_some() { style } else { [0; 3] };
        // The default clothing slot follows the profession. An explicit suit
        // or gown always wins, even with the profession's signature weapon.
        let outfit = Outfit::new(cloth);
        let dress = silk::Dress::new(cloth);
        if let Some(parts) = student {
            p[13] = portraits::skin(parts);
        }
        let action = pose.swing;
        if pose.flash {
            for col in &mut p[1..] {
                *col = mix(*col, 0xfff4b7, 176);
            }
        }
        let t = time * 4. + x as f32 * 0.03;
        let career = student.is_some() && (role as usize) < crate::armory::ROLES.len();
        let uniform = career && dress.is_none() && outfit.is_none();
        let rig = if career {
            acting::rig(role, time, pose)
        } else {
            acting::Rig::default()
        };
        // Earned skins have shorter, fixed sleeves. Project the same gestures
        // onto their scarf, stride, weapon and head anchors.
        let mut pose = pose;
        if career && !uniform {
            pose.lean = (rig.lean * 2 / 3).clamp(-4, 4);
            pose.duck = rig.bob.clamp(-2, 2);
            pose.stride = ((rig.feet[1].0 - rig.feet[0].0 - 12) / 2).clamp(-2, 4);
        }
        let scale = if uniform {
            if leader { 5 } else { 4 }
        } else if leader {
            6
        } else {
            5
        };
        let dir = if team == 1 { -1 } else { 1 };
        if !display {
            c.oval(x - dir * 3, y, if leader { 18 } else { 11 }, 2, 0x793642);
            c.oval(x, y, if leader { 13 } else { 7 }, 1, 0x4a253a);
        }
        let lift = if career && pose.cast > 0. {
            0
        } else {
            pose.lift
        };
        let y = y
            - lift
            - if career && !uniform {
                (-rig.bob - 2).max(0)
            } else {
                0
            };
        if leader && pet != 0 {
            // Career implements occupy the front of the display. Use the
            // battlefield's rear companion pose with room for animated plumes.
            if display && career {
                familiar::draw(c, pet, (x + 9, y + 5), team, time, false, false);
            } else {
                familiar::draw(c, pet, (x, y), team, time, display, false);
            }
            c.reset();
        }
        c.location(x, y, team, scale);
        let d = if uniform {
            rig.bob
        } else if career || pose.duck != 0 {
            pose.duck
        } else {
            round(t.sin() * 0.63)
        };
        let bend = if uniform { rig.lean } else { pose.lean };
        let origin = |n: i32| x + dir * (n * scale + 2).div_euclid(5);
        let chin = if dress.is_some() {
            d - if leader { 24 } else { 14 }
        } else if uniform {
            ((d - 22) * scale + 2).div_euclid(5)
        } else {
            ((d - if leader { 16 } else { 10 }) * scale + 2).div_euclid(5)
        };
        if let Some(silk) = dress {
            c.location(origin(bend / 2), y + chin, team, if leader { 5 } else { 3 });
            silk.body(c, time, &p, leader, pose.stride);
        } else if uniform {
            uniforms::draw(c, role, &p, t, rig, pose.flash);
        } else {
            c.location(origin(bend / 2), y, team, scale);
            if let Some(gown) = outfit {
                c.location(origin(bend / 2), y + d, team, if leader { 6 } else { 3 });
                gown.mantle(c, time, &p);
            } else {
                let (w, len) = if leader { (19, 20) } else { (11, 14) };
                for i in 0..w {
                    let pos = i as f32;
                    let top =
                        -len + round(
                            (t + pos * 0.34).sin() * pos * 0.09
                                + pos * (0.41 - (bend.max(0) as f32) * 0.09),
                        ) + d;
                    let height = len - 3 - i * 38 / 100 - (i % 6_i32 - 3).abs() / 2;
                    let x = -i - 3;
                    c.rect(x, top, 1, height, p[0]);
                    c.rect(x, top + 1, 1, height - 3, p[2]);
                    if i + 1 < w {
                        c.rect(x, top + 1, 1, (height - 3) * 2 / 3 - i % 6 / 2, p[3]);
                        c.rect(x, top + 1, 1, 1, p[4]);
                    }
                    if (i + 1) % 6 != 0 {
                        c.rect(x, top + height - 2, 1, 1, p[7]);
                    }
                }
            }
            c.location(origin(bend), y, team, scale);
            if student.is_some() {
                // The original sprites combine helmets and bodies. Start at the
                // scarf instead, keeping the armor, sash and articulated boots.
                c.location(x, y, team, scale);
                if leader {
                    if outfit.is_none() {
                        for i in 0..20 {
                            let u = i as f32;
                            let lift = round((t + u * 0.27).sin() * u * 0.15);
                            let y = -17 + d + lift - i / 7;
                            let x = -i - 4 + bend / 2;
                            c.rect(x, y, 1, 5 - i / 10, p[0]);
                            c.rect(x, y + 1, 1, 3 - i / 10, p[3]);
                            c.rect(x, y + 1, 1, 1, if i > 16 { p[7] } else { p[4] });
                        }
                    }
                    sprite(c, &HERO[17..], -11, d, &p, pose);
                } else {
                    sprite(c, &TROOPER[13..], -7, d, &p, pose);
                }
            } else if leader {
                for i in 0..24 {
                    let f = i as f32;
                    let a = -33
                        - round(7. * (0.19 * f).sin() + 3. * (t + f * 0.22).sin() * f / 25.)
                        + d;
                    let h = 10 - i * 3 / 10;
                    c.rect(2 - i, a, 1, h, p[0]);
                    c.rect(2 - i, a + 1, 1, h - 2, p[2]);
                    c.rect(2 - i, a + 1, 1, h - 3, p[3]);
                    c.rect(2 - i, a + 1, 1, (h * 2 / 5).max(1), p[4]);
                    if (6..=10).contains(&i) {
                        c.rect(2 - i, a + 1, 1, 1, p[5]);
                    }
                }
                c.rect(-1, -35 + d, 5, 4, p[7]);
                c.rect(0, -36 + d, 3, 2, p[6]);
                c.location(x, y, team, scale);
                sprite(c, HERO, -11, d, &p, pose);
                c.location(origin(bend), y, team, scale);
                for k in [-1, 1] {
                    let x = 5 * k;
                    c.line(x - 1, -27 + d, x + k * 5 - 1, -30 + d, 5, p[0]);
                    c.line(x + k * 6 - 1, -31 + d, x + k * 7 - 1, -35 + d, 4, p[0]);
                    c.line(x, -26 + d, x + k * 5, -29 + d, 3, p[8]);
                    c.line(x, -27 + d, x + k * 6, -31 + d, 2, p[7]);
                    c.line(x + k * 6, -30 + d, x + k * 7, -34 + d, 2, p[7]);
                    c.line(x + k * 7, -35 + d, x + k * 6, -30 + d, 1, p[6]);
                    c.line(x, -27 + d, x + k * 5, -30 + d, 1, p[6]);
                }
                c.rect(-1, -28 + d, 4, 3, p[7]);
                c.rect(0, -29 + d, 2, 5, p[4]);
                c.rect(0, -29 + d, 1, 2, p[9]);
                c.rect(8, -24 + d, 1, 4, p[6]);
            } else {
                match weapon {
                    0 => {
                        // Pale fletching, a cloth hood and a low brim.
                        for (a, b) in [(-12, -19), (-10, -22)] {
                            c.line(a, b, -4, -10, 2, p[0]);
                            c.line(a, b, -4, -10, 1, p[8]);
                            c.rect(a, b, 2, 3, p[9]);
                            c.rect(a + 1, b + 1, 1, 2, p[10]);
                        }
                        p[11] = p[3];
                        p[12] = p[2];
                        p[10] = p[4];
                    }
                    1 => {
                        c.line(-1, -25 + d, -6, -27 + d, 4, p[0]);
                        c.rect(-6, -26 + d, 6, 2, p[3]);
                        c.rect(-5, -26 + d, 4, 1, p[5]);
                        c.rect(-8, -25 + d, 3, 2, p[4]);
                    }
                    _ => {
                        c.rect(-3, -26 + d, 6, 3, p[0]);
                        c.rect(-2, -25 + d, 4, 2, p[7]);
                        c.rect(-1, -25 + d, 3, 1, p[6]);
                    }
                }
                c.location(x, y, team, scale);
                sprite(c, TROOPER, -7, d, &p, pose);
            }
            if let Some(gown) = outfit {
                c.location(origin(bend / 2), y + d, team, if leader { 6 } else { 4 });
                gown.plate(c, &p);
            }
        }
        // Weapon 3 is a fitting-room-only pose with both sleeves visible.
        if uniform && role == 44 && kit.matching_set() {
            acting::football(c, rig, kit, finish, time);
        } else if !display || weapon != 3 {
            let (grip_x, grip_y) = match (leader, weapon) {
                _ if uniform => rig.hand,
                _ if career => {
                    let (x, y) = rig.hand;
                    let tuck = if leader { 0 } else { 3 };
                    (
                        (x * 2 / 3).clamp(6, 14) - tuck,
                        (y * 2 / 3).clamp(-17, -5) + tuck,
                    )
                }
                (true, _) if gear < crate::armory::WEAPONS.len() as u8 => (10, -12),
                (false, _) if gear < crate::armory::WEAPONS.len() as u8 => (8, -8),
                (true, 0) => (10, -12),
                (true, 2) => (11, -11),
                (true, _) => (8, -11),
                (false, 0) => (8, -9),
                (false, 2) => (10, -9),
                (false, _) => (5, -7),
            };
            let reach =
                if student.is_some() && weapon == 0 && gear >= crate::armory::WEAPONS.len() as u8 {
                    1
                } else {
                    0
                };
            let gx = grip_x
                + if uniform {
                    bend
                } else {
                    reach + round(3. * action) + bend / 2
                };
            let gy = grip_y
                + d
                + if !career && weapon == 1 {
                    round(4. * action.min(0.))
                } else {
                    0
                };
            // Keep the larger painted bow and shield clear of the floor in low stances.
            let gy =
                if display && career && gear == Loadout::EMPTY.weapon && matches!(weapon, 0 | 2) {
                    gy.min(-11)
                } else {
                    gy
                };
            c.location(origin(gx), y + (gy * scale + 2).div_euclid(5), team, scale);
            if gear < crate::armory::WEAPONS.len() as u8 {
                gear::held(
                    c,
                    kit,
                    finish,
                    leader,
                    action,
                    time,
                    career.then_some(rig.angle),
                );
                c.rect(-2, -1, 4, 4, p[0]);
                c.rect(-1, -1, 3, 3, p[13]);
                c.rect(-1, -1, 3, 1, p[6]);
            } else if (1..=8).contains(&finish) {
                arsenal::draw(c, finish, weapon, &p, leader, action, time);
            } else {
                armament(c, weapon, &p, leader, action);
            }
        }
        if let Some(parts) = student.filter(|_| uniform) {
            c.location(origin(bend), y + chin, team, 5);
            acting::head(c, role, parts, leader, pose.flash, rig);
        } else if let Some(mut parts) = student {
            if rig.blink && !matches!(parts[1], 3 | 6 | 7 | 9) {
                parts[1] = 6;
            }
            c.location(origin(bend), y + chin, team, 5);
            portraits::styled_head(c, parts, leader, pose.flash, cloth);
            if let Some(silk) = dress {
                c.location(origin(bend), y + chin, team, if leader { 5 } else { 4 });
                silk.crown(c, time);
            } else if let Some(gown) = outfit {
                c.location(
                    origin(bend),
                    y + chin - if leader { 24 } else { 19 },
                    team,
                    if leader { 5 } else { 4 },
                );
                gown.crest(c, time);
                if leader {
                    c.location(origin(bend), y + chin, team, 5);
                    gown.motes(c, time);
                }
            } else if leader {
                // A small gilded crest replaces the helmet without hiding hair.
                for i in -7i32..=7 {
                    let d = i.abs();
                    let height = if d < 3 { 7 - d } else { d - 1 };
                    c.rect(i, -25 - height, 1, height + 1, p[0]);
                    c.rect(i, -24 - height, 1, height - 2, p[7]);
                    c.rect(i, -25 - height, 1, 1, p[6]);
                }
                c.rect(-6, -27, 13, 1, p[8]);
                c.rect(-1, -30, 3, 4, p[3]);
                c.rect(-1, -30, 2, 2, p[5]);
                c.rect(-1, -30, 1, 1, p[9]);
                c.rect(-5, 0, 11, 2, p[3]);
                c.rect(-3, 0, 8, 1, p[4]);
                c.rect(3, 0, 2, 1, p[5]);
            }
        }
        c.reset();
        if leader && pet != 0 && display && !career {
            familiar::draw(c, pet, (x, y), team, time, true, true);
            c.reset();
        }
    }
}

// No combat pose, weapon or armor until the team earns a soldier for this slot.
fn waiting(c: &mut Image, team: usize, x: i32, y: i32, parts: [u8; 8], cloth: u8, time: f32) {
    c.oval(x, y, 8, 1, 0x643041);
    c.location(x, y, team, 5);
    let mut p = PALETTES[team];
    p[13] = portraits::skin(parts);
    if let Some(dress) = silk::Dress::new(cloth) {
        c.location(x, y - 14, team, 3);
        dress.body(c, time, &p, false, 0);
        c.location(x, y - 14, team, 5);
        portraits::styled_head(c, parts, false, false, cloth);
        c.location(x, y - 14, team, 4);
        dress.crown(c, time);
        c.reset();
        return;
    }
    sprite(c, ROBE, -7, 0, &p, Pose::default());
    c.location(x, y - 10, team, 5);
    portraits::styled_head(c, parts, false, false, cloth);
    if let Some(gown) = Outfit::new(cloth) {
        gown.trim(c);
        c.location(x, y - 29, team, 4);
        gown.crest(c, time);
    }
    c.reset();
}

fn spark(c: &mut Image, x: i32, y: i32, k: f32, side: usize, n: i32) {
    let p = PALETTES[side];
    for j in 0..n {
        let a = (j as f32 * 2.39996) + side as f32;
        let life = 0.62 + ((j * 31 + 9) % 39) as f32 * 0.01;
        let f = (k / life).clamp(0., 1.);
        if f >= 1. {
            continue;
        }
        let d = (18 + (j * 41 + 17) % 21) as f32 * (1. - (1. - f).powi(2));
        let (dy, dx) = a.sin_cos();
        let trail = 0.48 + f * 0.52;
        let h = y + round(f * f * 12. - f * 10.);
        let (tx, ty) = (x + round(dx * d), h + round(dy * d));
        let (bx, by) = (x + round(dx * d * trail), h + round(dy * d * trail));
        if f < 0.49 && j % 3 == 1 {
            c.line(tx - 1, ty - 1, bx - 1, by - 1, 3, p[3]);
        }
        let color = [p[4], p[6], p[9]][j as usize % 3];
        c.line(tx, ty, bx, by, if f < 0.26 { 2 } else { 1 }, color);
        if f < 0.66 && j % 3 == 0 {
            c.rect(tx, ty, 2, 2, p[6]);
        }
    }
    if k < 0.37 {
        let s = 1. - k / 0.37;
        // A short, bright four-point flash remains visible on golden armor.
        let r = round(18. * s);
        for v in -r..=r {
            let reach = round((r - v.abs()).pow(4) as f32 / (r.max(1).pow(3)) as f32);
            c.rect(x - reach - 1, y + v, 2 * reach + 3, 1, p[4]);
            c.rect(x - reach, y + v, 2 * reach + 1, 1, p[6]);
        }
        c.oval(x, y, round(6. * s), round(5. * s), 0xfffff1);
        c.rect(x - r, y, r * 2 + 1, 1, p[9]);
        c.rect(x, y - r, 1, r * 2 + 1, p[9]);
    }
}

fn arrow(c: &mut Image, p: [Color; 14], from: i32, to: i32, v: f32, height: i32, offset: i32) {
    if !(0.0..1.).contains(&v) {
        return;
    }

    let dir = (to - from).signum();
    let x = from + round((to - from) as f32 * v);
    let angle = v * std::f32::consts::PI;
    let y = 94 + offset - round(height as f32 * angle.sin());
    // Orient the arrow to the tangent of its own trajectory, including
    // follow-up shots whose firing positions differ from the commander's.
    let slope =
        height as f32 * std::f32::consts::PI * angle.cos() / (to - from).abs().max(1) as f32;
    let dy = |len: i32| round(slope * len as f32);
    c.line(x - dir * 22, y + dy(22), x, y, 1, p[4]);
    c.line(x - dir * 15 - 1, y + dy(15) - 1, x - 1, y - 1, 3, p[1]);
    for s in [-1, 1] {
        c.line(
            x - dir * 5 - 1,
            y + dy(5) + s * 3 - 1,
            x - 1,
            y - 1,
            3,
            p[1],
        );
        c.line(
            x - dir * 16,
            y + dy(16) + s * 2,
            x - dir * 12,
            y + dy(12),
            2,
            p[3],
        );
    }
    c.line(x - dir * 14, y + dy(14), x, y, 1, p[6]);
    c.line(x - dir * 5, y + dy(5) - 3, x, y, 1, p[9]);
    c.line(x - dir * 5, y + dy(5) + 3, x, y, 1, p[6]);
}

fn attack(c: &mut Image, side: usize, u: f32, from: i32, to: i32, kind: usize, full: bool) {
    let p = PALETTES[side];
    let s = if side == 1 { -1 } else { 1 };
    if !(0.05..0.96).contains(&u) {
        return;
    }
    match kind {
        0 => {
            for j in 0..if full { 5 } else { 2 } {
                let v = (u - 0.13 - j as f32 * 0.026) / 0.36;
                arrow(c, p, from, to, v, 9 + 9 * j, 2);
            }
        }
        1 => {
            for j in (0..32).rev() {
                let t = ((u - 0.25) / 0.43) * 1.44 - j as f32 * 0.016;
                if !(0.0..1.).contains(&t) {
                    continue;
                }
                let a = -2.24 + t * 3.4;
                let r = 30. - j as f32 * 0.22;
                let col = match j {
                    0..=3 => p[9],
                    4..=10 => p[6],
                    11..=19 => p[4],
                    _ => p[3],
                };
                c.rect(
                    to - s * 17 + s * round(a.cos() * r),
                    94 + round(a.sin() * 23.),
                    3,
                    3,
                    col,
                );
                if full {
                    c.rect(
                        to - s * 21 + s * round(a.cos() * r),
                        102 + round(a.sin() * 20.),
                        2,
                        2,
                        col,
                    );
                }
            }
        }
        _ => {
            if u < 0.73 {
                for y in -21_i32..=20 {
                    let x = from
                        + s * (10
                            + (22 - y.abs()) * 13 / 22
                            + round((u * std::f32::consts::PI).sin() * 8.));
                    c.rect(x - 1, y + 94, 4, 2, p[2]);
                    c.rect(x, y + 94, 2, 2, p[6]);
                    c.rect(x - s * 3, y + 94, 2, 1, p[4]);
                    if full {
                        c.rect(x - s * 7, y + 94, 2, 1, p[5]);
                    }
                }
            }
            if (0.25..0.58).contains(&u) {
                let v = (u - 0.25) / 0.33;
                for j in 0..12 {
                    c.rect(
                        from + round((to - from) as f32 * v) - j * s,
                        109 - j * 8 / 5,
                        3,
                        2,
                        if j % 2 == 0 { p[4] } else { p[6] },
                    );
                }
            }
        }
    }
    if u >= 0.49 {
        spark(
            c,
            to,
            96,
            (u - 0.49) / 0.44,
            side,
            if full { 30 } else { 18 },
        );
    }
}

// Each category has its own cue. Parallel arrows arrive at once, successive
// arrows follow one another, and a turn catches the incoming shot first.
fn skill(c: &mut Image, team: usize, kind: usize, u: f32, from: i32, to: i32) {
    let p = PALETTES[team];
    let dir = if team == 0 { 1 } else { -1 };
    let origin = HOME[team];
    match kind {
        3 | 5 => {
            let follow = if kind == 5 { 0.22 } else { 0. };
            arrow(c, p, from, to, (u - 0.13) / 0.36, 16, 3);
            arrow(
                c,
                p,
                origin - dir * (HOME[0] - FRONT),
                to,
                (u - 0.13 - follow) / 0.36,
                29,
                -6,
            );
            if u >= 0.49 {
                spark(c, to, 97, (u - 0.49) / 0.33, team, 14);
            }
            if u >= 0.49 + follow {
                spark(c, to, 88, (u - 0.49 - follow) / 0.28, team, 15);
            }
        }
        4 => {
            if u < 0.38 {
                for i in 0..27 {
                    let a = i as f32 * 2.39996;
                    let r = (8 + i % 6 * 5) as f32 * (1. - u / 0.38);
                    let col = [p[5], p[6], p[9]][i % 3];
                    let (y, x) = a.sin_cos();
                    c.line(
                        from + round(r * x),
                        91 + round(r * y),
                        from + round((r + 5.) * x),
                        91 + round((r + 5.) * y),
                        1,
                        col,
                    );
                }
            }
            attack(c, team, u, from, to, 1, true);
            if (0.46..0.86).contains(&u) {
                let d = round((u - 0.46) * 85.);
                for s in [-1, 1] {
                    c.line(to + s * d, 114, to + s * (d + 6), 109, 2, p[6]);
                    c.rect(to + s * (d + 9), 106, 2, 2, p[5]);
                }
            }
        }
        6 => {
            if (0.18..0.6).contains(&u) {
                for j in 0..10 {
                    let x = from - dir * (24 + j * 15 % 43);
                    let y = 80 + j * 4;
                    c.line(
                        x,
                        y,
                        x - dir * (9 + j * 7 % 24),
                        y + 1,
                        1,
                        [p[6], p[4], p[5]][j as usize % 3],
                    );
                }
            }
            attack(c, team, u, from, to, 1, false);
        }
        7 => {
            arrow(
                c,
                PALETTES[1 - team],
                to,
                from + dir * 20,
                (u - 0.02) / 0.2,
                7,
                -1,
            );
            if (0.22..0.52).contains(&u) {
                spark(c, from + dir * 22, 94, (u - 0.22) / 0.30, team, 15);
            }
            attack(c, team, u, from, to, 2, true);
        }
        8 => {
            if u < 0.52 {
                let d = 28 - round(13. * (u / 0.28).min(1.));
                for dx in [-1, 1] {
                    for dy in [-1, 1] {
                        let x = to + dx * d;
                        let y = 94 + dy * d;
                        c.line(x, y, x - 7 * dx, y, 2, p[4]);
                        c.line(x, y, x, y - 7 * dy, 2, p[6]);
                    }
                }
            }
            arrow(c, p, from, to, (u - 0.24) / 0.25, 5, 1);
            if u >= 0.49 {
                spark(c, to, 94, (u - 0.49) / 0.4, team, 25);
            }
        }
        9 => {
            let radius = round(28. + 165. * u);
            for j in 0..24 {
                let a = j as f32 * 0.26 + u * 3.5;
                let x = from + round(a.cos() * radius as f32);
                let y = 108 + round(a.sin() * radius as f32 * 0.12);
                c.line(x, y, x + 5, y, 1, if j % 2 == 0 { p[6] } else { p[4] });
            }
            for j in 0..3 {
                let v = (u - j as f32 * 0.17) / 0.55;
                if !(0.0..1.).contains(&v) {
                    continue;
                }
                let x = from - dir * (HOME[0] - FRONT + j * SPACING);
                let y = 78 - round(v * 16.);
                let r = round((v * std::f32::consts::PI).sin() * 6.);
                c.line(x - r, y, x + r, y, 2, p[6]);
                c.line(x, y - r, x, y + r, 2, p[9]);
            }
        }
        _ => {}
    }
}

// Positions measured from each team's outside edge. Allow room for the
// widest trooper (drawn bow) and for the commander's full wind-up/recoil.
const HOME: [i32; 2] = [178, 302];
const FRONT: i32 = 121;
const SPACING: i32 = 36;

#[allow(clippy::too_many_arguments)]
pub(super) fn battle(
    c: &mut Image,
    t: f32,
    hands: &[Vec<usize>; 2],
    elite: &[Vec<bool>; 2],
    squad: &Squad,
    cue: Option<Cue>,
) {
    let Squad {
        lineup,
        styles,
        kits,
    } = squad;
    let volley = match cue {
        Some(Cue::Volley {
            team,
            level,
            combo,
            u,
        }) => volley::Volley::new((team, level, combo, u), kits),
        _ => None,
    };
    let effect = match cue {
        Some(Cue::Battle(a, b, u)) => Some((a, b, u)),
        Some(Cue::Fall { loser, u, .. }) if loser < 2 => {
            Some((2, 1 - loser, (0.66 + u * 1.4).min(1.)))
        }
        _ => volley.map(|v| v.motion()),
    };
    let (actor, kind, phase) = effect
        .filter(|&(who, _, u)| who <= 2 && u > 0. && u < 1.)
        .unwrap_or((3, 1, 0.));
    let strike = Strike::new(actor, kind, phase).map(|hit| hit.equipped(styles, lineup));
    let t = strike.map_or(t, |hit| hit.body_time(t));
    let mut pos = HOME;
    let mut poses = [Pose::default(); 2];
    let mut arms = [1; 2];
    if let Some(hit) = strike {
        hit.backdrop(c);
        for team in 0..2 {
            (pos[team], arms[team], poses[team]) = hit.leader(team);
        }
        // The attacker follows a career-specific pose clock. Keep the weapon
        // travel distance and preserve the defender's existing recoil.
        if actor < 2 {
            poses[actor].cast = phase;
        }
        if let Some(v) = volley {
            let x = if actor == 0 {
                pos[actor]
            } else {
                c.width - pos[actor]
            };
            v.charge(c, (x, 92 - poses[actor].lift));
        }
    } else if actor < 2 {
        // Word skills keep their separate cues, including the non-contact scout.
        let weapon = match kind {
            3 | 5 | 8 => 0,
            4 | 6 => 1,
            _ => 2,
        };
        let wind_time = match kind {
            4 => 0.32,
            6 => 0.27,
            _ => 0.18,
        };
        let charge = ((phase - wind_time) / (0.46 - wind_time)).clamp(0., 1.);
        let pullback = ((phase - 0.66) / 0.32).clamp(0., 1.);
        let wind = (phase / wind_time).min(1.) * (1. - charge);
        let jab = charge * (1. - pullback);
        let dir = if actor == 0 { 1 } else { -1 };
        let step = if kind == 9 {
            0.
        } else {
            [3., 91., 27.][weapon]
        };
        pos[actor] += dir * round(step * jab - 6. * wind);
        arms[actor] = weapon;
        poses[actor].swing = jab - wind * 0.31;
        poses[actor].cast = phase;
        if phase > 0.5 && kind != 9 {
            pos[1 - actor] +=
                dir * round((((phase - 0.5) / 0.49).min(1.) * std::f32::consts::PI).sin() * 7.);
            if (0.51..0.63).contains(&phase) {
                poses[1 - actor].flash = true;
                arms[1 - actor] = 2;
            }
        }
    }
    for team in 0..2 {
        standard(c, team, t);
        let dir = if team == 0 { 1 } else { -1 };
        let classic = lineup[team].iter().all(Option::is_none);
        for (j, &student) in lineup[team][1..].iter().enumerate() {
            // A student stays in the same place as new troops arrive. The
            // default scene retains its original ordering for unassigned teams.
            let item = hands[team].get(j).copied();
            let weapon_id = kits[team][j + 1].weapon;
            if item.is_none()
                && (student.is_none() || weapon_id >= crate::armory::WEAPONS.len() as u8)
            {
                if let Some(parts) = student {
                    let x = 240 - dir * (240 - FRONT + j as i32 * SPACING);
                    waiting(c, team, x, 111 - j as i32, parts, styles[team][j + 1][1], t);
                }
                continue;
            }
            let rank = if classic {
                hands[team].len().min(3) - 1 - j
            } else {
                j
            } as i32;
            let (advance, mut pose) = if let Some(hit) = strike {
                hit.troop(team, rank)
            } else {
                (round(poses[team].swing.max(0.) * 5.), Pose::default())
            };
            if actor == team && volley.is_some_and(|v| v.impact_power() >= 2) {
                let wait = rank as f32 * 0.044;
                pose.cast = ((phase - wait) / (1. - wait)).clamp(0., 1.);
            }
            let x = 240 - dir * (240 - FRONT + rank * SPACING - advance);
            let y = 111 - rank;
            Fighter {
                team,
                x,
                y,
                leader: false,
                weapon: item.unwrap_or(1),
                kit: kits[team][j + 1],
                pose,
                student,
                style: styles[team][j + 1],
            }
            .draw(c, t, false);
            if item.is_some() && elite[team].get(j) == Some(&true) {
                let yy = y - if student.is_some()
                    && (styles[team][j + 1][1] != 0
                        || (kits[team][j + 1].role as usize) < crate::armory::ROLES.len())
                {
                    47
                } else if student.is_some() {
                    42
                } else {
                    36
                } + round((team as f32 + t * 3. + j as f32).sin());
                c.oval(x, yy, 3, 3, 0x6b2e31);
                c.rect(x - 4, yy, 9, 1, 0xffe270);
                c.rect(x, yy - 4, 1, 9, 0xffe070);
                c.rect(x - 1, yy - 1, 3, 3, 0xffbd26);
                c.rect(x, yy - 1, 1, 2, 0xffffff);
            }
        }
    }
    if let Some(hit) = strike {
        for (team, &x) in pos.iter().enumerate() {
            hit.behind(c, team, x);
        }
    }
    for team in if actor == 0 { [1, 0] } else { [0, 1] } {
        if let Some(Cue::Fall { loser, variant, u }) = cue
            && team == loser
        {
            defeat::draw(c, squad, loser, variant, u, t);
            continue;
        }
        Fighter {
            team,
            x: pos[team],
            y: 114,
            leader: true,
            weapon: arms[team],
            kit: kits[team][0],
            pose: poses[team],
            student: lineup[team][0],
            style: styles[team][0],
        }
        .draw(c, t, false);
    }
    if let Some(hit) = strike {
        let full = actor < 2 && hands[actor].iter().filter(|&&w| w == kind).count() >= 3;
        if let Some(v) = volley {
            v.cast(c);
            hit.contact(c, v.impact_power());
        } else {
            hit.front(c, pos, full);
        }
        hit.shake(c);
    } else if actor < 2 {
        skill(c, actor, kind, phase, pos[actor], pos[1 - actor]);
    }
}
