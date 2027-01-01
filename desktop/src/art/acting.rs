//! Direction is local: the actor always faces +x. The battlefield reflects
//! the entire skeleton, including wrist rotation, for the opposing team.
use super::*;
#[path = "acting_culture.rs"]
mod culture;
#[path = "acting_frontiers.rs"]
mod frontiers;
#[path = "acting_life.rs"]
mod life;

#[derive(Clone, Copy)]
struct Key([i16; 12]);

// Shoulder offset, head angle, heel positions and heights, two wrists,
// weapon angle. Wrist targets move in the frame of the upper body.
const fn key(
    (lean, duck, tilt): (i16, i16, i16),
    (back, heel, front, toe): (i16, i16, i16, i16),
    (lx, ly): (i16, i16),
    (rx, ry): (i16, i16),
    angle: i16,
) -> Key {
    Key([
        lean, duck, tilt, back, heel, front, toe, lx, ly, rx, ry, angle,
    ])
}

pub struct Move {
    pub idle: &'static str,
    pub attack: &'static str,
    pub millis: u16,
    marks: [u8; 3],
    keys: [Key; 7],
}
const fn act(
    idle: &'static str,
    attack: &'static str,
    millis: u16,
    marks: [u8; 3],
    keys: [Key; 7],
) -> Move {
    Move {
        idle,
        attack,
        millis,
        marks,
        keys,
    }
}
pub fn movement(role: u8) -> &'static Move {
    match role {
        0..=15 => &frontiers::MOVES[role as usize],
        16..=31 => &life::MOVES[role as usize - 16],
        32..=47 => &culture::MOVES[role as usize - 32],
        _ => &frontiers::MOVES[0],
    }
}
type Pt = (i32, i32);
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rig {
    pub lean: i32,
    pub bob: i32,
    pub look: i32,
    pub feet: [Pt; 2],
    pub off: Pt,
    pub hand: Pt,
    pub angle: f32,
    pub blink: bool,
    pub cycle: f32,
    pub phase: f32,
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

// A monotone cubic preserves extended elbows and ground contact at extrema.
// Keep speed through passing poses; stopping at every key reads like a robot.
fn sample(keys: [Key; 4], t: f32, casting: bool) -> [f32; 12] {
    let slope = |a: f32, b: f32| {
        if a * b <= 0. {
            0.
        } else {
            2. * a * b / (a + b)
        }
    };
    std::array::from_fn(|i| {
        let [a, b, c, d] = keys.map(|k| f32::from(k.0[i]));
        // The hips lead, followed by the wrist, and finally the weapon.
        let offset = match i {
            0 | 1 => 0.11,
            2 => -0.08,
            3..=6 => 0.14,
            11 => -0.19,
            _ => -0.04,
        };
        let t = t + offset * (if casting { 1. } else { 1.4 }) * 4. * t * (1. - t);
        let h = t * (1. - t);
        b + (c - b) * smooth(t) + h * ((1. - t) * slope(b - a, c - b) - t * slope(c - b, d - c))
    })
}
impl Move {
    fn resting(&self, u: f32) -> [f32; 12] {
        let [a, b, c, ..] = self.keys;
        if u < 0.32 {
            sample([c, a, b, c], u / 0.32, false)
        } else if u < 0.64 {
            sample([a, b, c, a], (u - 0.32) / 0.32, false)
        } else {
            sample([b, c, a, b], (u - 0.64) / 0.36, false)
        }
    }
    fn casting(&self, t: f32) -> [f32; 12] {
        let [a, _, _, wind, pass, hit, follow] = self.keys;
        let [w, p, f] = self.marks.map(|v| f32::from(v) * 0.01);
        // Briefly lock on the registered hit. The follow-through has its own
        // timing; a thrower recoils before a hammer wielder regains balance.
        let marks = [0., w, p, 0.44, 0.49, f, 1.];
        let poses = [a, a, wind, pass, hit, hit, follow, a, a];
        let j = marks[1..].iter().position(|&m| m >= t).unwrap_or(5);
        let u = ((t - marks[j]) / (marks[j + 1] - marks[j])).clamp(0., 1.);
        sample(
            [poses[j], poses[j + 1], poses[j + 2], poses[j + 3]],
            u,
            true,
        )
    }
}
/// The drawings use an integer pixel grid. Constrain the destination before
/// solving the joint, so neither the upper nor lower link needs to stretch.
fn reachable(a: Pt, dx: f32, dy: f32, reach: f32) -> Pt {
    let k = reach / dx.hypot(dy).max(reach);
    (a.0 + round(dx * k), a.1 + round(dy * k))
}

pub(super) fn shoulder(side: i32) -> Pt {
    (8 * side, -18)
}

fn wrist(side: i32, x: f32, y: f32) -> Pt {
    // Keep a raised glove beside the cheek. The rear hand may still cross
    // the chest while drawing a bow or turning the pages of a book.
    let dy = (y + 18.) * 0.82;
    let clearance = if side > 0 {
        11. + 4. * smooth((1. - dy) / 6.)
    } else {
        3. + 12. * smooth((2. - dy) / 6.)
    };
    let out = (x * side as f32).max(clearance);
    let dy = dy.max(((12. - out) * 1.7).min(3.5));
    reachable(shoulder(side), (out - 8.) * side as f32, dy, 10.5)
}

/// Equal-length links meet on the perpendicular bisector of the endpoints.
/// Both arms fold down, both knees bend towards the opponent.
pub(super) fn joint(a: Pt, b: Pt, bend: i32) -> Pt {
    let (dx, dy) = ((b.0 - a.0) as f32, (b.1 - a.1) as f32);
    if a == b {
        return (a.0 + 5, a.1);
    }
    let len = dx.hypot(dy);
    let h = (5.5_f32.powi(2) - len * len * 0.25).max(0.).sqrt();
    let k = bend as f32 * h / len;
    (
        a.0 + round(dx * 0.5 - dy * k),
        a.1 + round(dy * 0.5 + dx * k),
    )
}

impl Rig {
    pub(super) fn hip(self, side: i32) -> Pt {
        (side * 4 + self.lean, self.bob - 11)
    }
}

pub(super) fn rig(role: u8, clock: f32, p: Pose) -> Rig {
    let script = movement(role);
    let cycle = (clock * 1000. / f32::from(script.millis)).rem_euclid(1.);
    let mut q = script.resting(cycle);
    let phase = p.cast.clamp(0., 1.);
    if phase > 0. {
        let target = script.casting(phase);
        let weight = smooth(phase / 0.13) * smooth((1. - phase) / 0.2);
        for i in 0..q.len() {
            q[i] += (target[i] - q[i]) * weight;
        }
    }
    let recoil = if phase > 0. { 0. } else { 1. };
    let lean = round(q[0] * 0.6 + p.lean as f32 * recoil).clamp(-5, 5);
    let step = p.stride as f32 * recoil;
    let jump = round(q[4].min(q[6])).max(0);
    let long = matches!(
        crate::armory::outfit(role).cut,
        crate::armory::Cut::Robe | crate::armory::Cut::Coat
    );
    // Keep the costume at its designed height; settle into a stance through
    // the knees instead of changing the length of the coat or the torso.
    let duck = round(q[1] * 0.53 + p.duck as f32 * recoil);
    let bob = if long {
        (duck - 2).clamp(-3, -1)
    } else {
        (duck - 1).clamp(-2, 1)
    } - jump;
    let blink = (clock * 0.29 + role as f32 * 0.112).fract();
    let mut r = Rig {
        lean,
        bob,
        look: round(q[2] / 13.).clamp(-1, 1),
        feet: [(0, 0); 2],
        off: wrist(-1, q[7], q[8]),
        hand: wrist(1, q[9], q[10]),
        angle: q[11].to_radians() + p.swing * recoil * 0.7,
        blink: clock > 0. && phase == 0. && blink > 0.968 && !p.flash,
        cycle,
        phase,
    };
    for (i, side) in [-1, 1].into_iter().enumerate() {
        let (hx, hy) = r.hip(side);
        let kick = role == 44 && side == 1;
        let raised = (round(q[4 + i * 2]) - jump).clamp(0, if kick { 8 } else { 5 });
        let y = -jump - raised;
        let height = (y - 4 - hy) as f32;
        let reach = (11_f32.powi(2) - height * height).max(0.).sqrt().floor() as i32;
        let x = round(q[3 + i * 2] + step * side as f32);
        let x = if kick {
            x
        } else {
            (x * side).clamp(4, 11) * side
        };
        let x = x.clamp(hx - reach, hx + reach);
        r.feet[i] = (x, y);
    }
    r
}

/// Face and headgear move as one sprite. Never shear or resample its
/// pixel grid. A single changed pixel can break glasses or shift an eye.
pub(super) fn head(
    c: &mut Image,
    role: u8,
    mut parts: [u8; 8],
    leader: bool,
    flash: bool,
    rig: Rig,
) {
    if rig.blink && !matches!(parts[1], 3 | 6 | 7 | 9) {
        parts[1] = 6;
    }
    let (x, y, side) = (c.x, c.y, usize::from(c.flip));
    let x = x + if side == 1 { -rig.look } else { rig.look };
    c.location(x, y, side, 5);
    portraits::styled_head(c, parts, leader, flash, 0);
    let (rise, k) = if leader { (25, 5) } else { (20, 4) };
    c.location(x, y - rise, side, k);
    roles::headgear(c, role);
}

// The foot lifts the ball into a juggle. The shot leaves the boot on
// the registered hit and returns from outside the frame on recovery.
pub(super) fn football(c: &mut Image, rig: Rig, kit: Loadout, finish: u8, time: f32) {
    let p = rig.phase;
    let (fx, fy) = rig.feet[1];
    let arc = |u: f32| 4. * u * (1. - u);
    let v = ((rig.cycle - 0.32) / 0.68).max(0.);
    let idle = (fx + 7 + round(11. * arc(v)), fy - 10 - round(15. * arc(v)));
    let blend = |(x, y): Pt, q: f32| {
        (
            x + round((idle.0 - x) as f32 * q),
            y + round((idle.1 - y) as f32 * q),
        )
    };
    let (x, y) = if p <= 0. {
        idle
    } else if p < 0.44 {
        let f = p / 0.44;
        blend(
            (fx + 7 + round(16. * arc(f)), fy - 10 - round(15. * arc(f))),
            1. - smooth(p / 0.14),
        )
    } else if p < 0.66 {
        let v = (p - 0.44) / 0.22;
        (19 + round(61. * v), -18 - round(v * 17. + arc(v) * 16.))
    } else if p < 0.77 {
        return;
    } else {
        let v = (p - 0.77) / 0.23;
        blend((76, -10 - round(13. * arc(v))), 1. - (1. - v).powi(2))
    };
    let a = time * 4.3 + p * std::f32::consts::TAU * 2.;
    if (0.45..0.66).contains(&p) {
        for (dy, length) in [(-3, 12), (1, 18), (5, 10)] {
            let rise = round((0.62 - p) * length as f32 * 5.);
            c.line(x - length, y + dy + rise, x - 4, y + dy, 2, 0x28ce96);
            c.line(x - length + 3, y + dy + rise, x - 4, y + dy, 1, 0xb5ffe7);
        }
    }
    let size = 7;
    let (rim, face, seam, patch) = arsenal::DYES.get(finish.wrapping_sub(1) as usize).map_or(
        (0x96c7f0, 0xfffbe8, 0x515377, 0x181432),
        |&[shade, body, edge, light, _, _]| (edge, light, body, shade),
    );
    c.oval(x, y, size + 1, size + 1, 0x140f2b);
    c.oval(x, y, size, size, rim);
    c.oval(x - 1, y - 1, size - 1, size - 1, face);
    let point = |a: f32, r: f32| (x + round(a.cos() * r), y + round(a.sin() * r));
    for i in 0..5 {
        let a = a + i as f32 * std::f32::consts::TAU / 5.;
        let (u, v) = point(a, 6.);
        c.line(x, y, u, v, 1, seam);
        c.oval(u, v, 1, 1, patch);
    }
    c.oval(x, y, 2, 2, 0x171531);
    c.rect(x - 3, y - 4, 2, 1, 0xffffff);
    if kit.tier > 0 {
        c.light((x, y), 11, crate::armory::COLORS[kit.tier], 0.18);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory::ROLES;
    use std::collections::HashSet;

    #[test]
    fn knees_and_elbows_keep_both_segments_at_sprite_scale() {
        for role in 0..ROLES.len() as u8 {
            for i in 0..=120 {
                let t = i as f32 / 120.;
                let clock = t * f32::from(movement(role).millis) / 1000.;
                for cast in [0., t] {
                    let r = rig(
                        role,
                        clock,
                        Pose {
                            cast,
                            ..Pose::default()
                        },
                    );
                    for (j, side) in [-1, 1].into_iter().enumerate() {
                        let (x, y) = r.feet[j];
                        for (a, b, d) in [
                            (r.hip(side), (x, y - 4), -1),
                            (shoulder(side), [r.off, r.hand][j], side),
                        ] {
                            let m = joint(a, b, d);
                            for (x, y) in [a, b] {
                                // Nominally 5.5 pixels, rounded once per axis.
                                let length = (x - m.0).pow(2) + (y - m.1).pow(2);
                                assert!(
                                    (23..=39).contains(&length),
                                    "role {role}, t={t}, cast={cast}, {a:?} to {m:?} to {b:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn head_moves_in_whole_pixels_without_changing_its_drawing() {
        for role in 0..ROLES.len() as u8 {
            for leader in [true, false] {
                for team in 0..2 {
                    let face = roles::role_face(role);
                    let mut base = Image::blank(64, 48);
                    base.location(32, 38, team, 5);
                    portraits::head(&mut base, face, leader, false);
                    let (height, k) = if leader { (25, 5) } else { (20, 4) };
                    base.location(32, 38 - height, team, k);
                    roles::headgear(&mut base, role);
                    for cast in [0., 0.19, 0.35, 0.44, 0.68, 0.92] {
                        let r = rig(
                            role,
                            0.,
                            Pose {
                                cast,
                                ..Pose::default()
                            },
                        );
                        let mut frame = Image::blank(64, 48);
                        frame.location(32 - if team == 1 { -r.look } else { r.look }, 38, team, 5);
                        head(&mut frame, role, face, leader, false, r);
                        assert!(
                            base.rgba == frame.rgba,
                            "head distorted for role {role} at {cast}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn gallery_preserves_every_opaque_stance_pixel() {
        let opaque = |frame: Vec<u8>| {
            frame
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] != 0)
                .copied()
                .collect::<Vec<_>>()
        };
        for role in 0..ROLES.len() as u8 {
            assert!(
                opaque(role_figure(role)) == opaque(role_motion(role, 0., 0.)),
                "gallery resampled or cropped role {role}"
            );
        }
    }

    // Suppress every cosmetic difference, including the face, palette, weapon,
    // cloth type, special effects and material animation. Only joints may vary.
    fn mannequin(role: u8, clock: f32, cast: f32) -> Vec<u8> {
        let r = rig(
            role,
            clock,
            Pose {
                cast,
                ..Pose::default()
            },
        );
        let mut c = Image::blank(112, 88);
        c.location(46, 80, 0, 5);
        uniforms::draw(&mut c, 0, &PALETTES[0], 0., r, false);
        c.location(46 + r.lean + r.hand.0, 80 + r.bob + r.hand.1, 0, 5);
        gear::held(&mut c, Loadout::new(0, 0), 0, true, 0., 0., Some(r.angle));
        c.rgba
    }

    #[test]
    fn stances_and_gestures_stay_distinct_in_the_same_kit() {
        let mut stances = HashSet::new();
        let mut idles = HashSet::new();
        let mut attacks = HashSet::new();
        let mut names = HashSet::new();
        for role in 0..ROLES.len() as u8 {
            let m = movement(role);
            assert!(names.insert(m.idle) && names.insert(m.attack));
            let cycle = f32::from(m.millis) / 1000.;
            let rest = mannequin(role, 0., 0.);
            let idle = [0.32, 0.64].map(|t| mannequin(role, cycle * t, 0.));
            let attack = [0.2, 0.38, 0.44, 0.65].map(|t| mannequin(role, 0., t));
            assert!(
                idle[0] != idle[1] && idle.iter().all(|f| f != &rest),
                "idle {role}"
            );
            assert!(attack[0] != attack[2] && attack[2] != rest, "attack {role}");
            assert!(stances.insert(rest), "stance {role}");
            assert!(idles.insert(idle), "idle pair {role}");
            assert!(attacks.insert(attack), "swing {role}");
        }
    }

    #[test]
    fn contact_is_on_the_battle_clock_and_returns_to_idle() {
        for role in 0..ROLES.len() as u8 {
            let m = movement(role);
            let [wind, pass, follow] = m.marks;
            assert!(0 < wind && wind < pass && pass < 44 && 49 < follow && follow < 100);
            let end = f32::from(m.millis) / 1000.;
            assert_eq!(mannequin(role, 0., 0.), mannequin(role, end, 0.));
            for hit in [volley::pose_phase(0.48, 0), volley::pose_phase(0.61, 5)] {
                let pose = m.casting(hit);
                assert_eq!(pose.map(round), m.keys[5].0.map(i32::from));
                assert_eq!(mannequin(role, 0., hit), mannequin(role, 0., 0.48));
            }
            for clock in [0., end * 0.32, end * 0.64] {
                assert!(
                    role_motion(role, clock, 1.) == role_motion(role, clock, 0.),
                    "reset {role}"
                );
                assert!(
                    mannequin(role, clock, 0.99999) == mannequin(role, clock, 0.),
                    "settle {role}"
                );
            }
        }
    }
}
