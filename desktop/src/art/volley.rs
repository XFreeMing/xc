//! A strike has one release clock. The body moves, the projectile arrives,
//! then the defender recoils and the camera kicks on the very same frame.
use super::*;
use crate::armory::{Choreography, Formation, Pattern, TINT, Voice, WEAPONS, choreography, weapon};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[path = "finishers.rs"]
mod finishers;
#[path = "formation.rs"]
mod formation;
#[path = "fusion.rs"]
mod fusion;
#[path = "projectiles.rs"]
mod projectiles;
#[path = "reaction.rs"]
mod reaction;
#[path = "signature.rs"]
pub(super) mod signature;
#[path = "specials.rs"]
mod specials;

/// A still illustration for each story, without a captain or career label.
pub fn story_scene(id: u8) -> Vec<u8> {
    let mut c = Image::blank(240, 88);
    let tint = TINT[crate::armory::role_element(id)];
    for y in 0..88 {
        c.rect(0, y, 240, 1, mix(0x11132d, tint, (y / 4) * 4));
    }
    for i in 0..67 {
        let p = ((i * 73 + 5) % 240, (i * i * 19 + 33 * i + 7) % 80);
        if i % 9 == 0 {
            star(&mut c, p, 3, mix(tint, LIGHT, 124));
        } else {
            c.rect(p.0, p.1, 1, 1, mix(tint, LIGHT, i * 3));
        }
    }
    for x in 0..240 {
        let d = (120i32 - x).abs();
        let ridge = 83 - d / 9 - round((x as f32 / 9.).sin() * 4.);
        c.rect(x, ridge, 1, 88 - ridge, 0x232441);
        let front = 86 - d / 13 - round((x as f32 / 13.).cos() * 3.);
        c.rect(x, front, 1, 88 - front, 0x17182e);
    }
    c.location(-116, 9, 0, 5);
    signature::draw(&mut c, id, crate::armory::preview_phase(0));
    c.rgba
}

type Pt = (i32, i32);
const LIGHT: Color = 0xfffee2;
const DARK: Color = 0x261638;
const FIRE: Color = 0xff5226;
const GOLD: Color = 0xffca3d;
const CYAN: Color = 0x44e9ff;
const PALE: Color = 0xd6fbff;
const GREEN: Color = 0x44f699;
const PINK: Color = 0xff5aa5;
const PURPLE: Color = 0xb065ff;
const INK: Color = 0x292151;
const MUZZLE: Pt = (207, 89);
const TARGET: Pt = (293, 90);

fn ramp(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a)).clamp(0., 1.)
}
fn arc(t: f32) -> f32 {
    4. * t * (1. - t)
}
fn ease(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
fn out(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}
fn lerp(a: Pt, b: Pt, t: f32) -> Pt {
    (
        a.0 + round((b.0 - a.0) as f32 * t),
        a.1 + round((b.1 - a.1) as f32 * t),
    )
}
fn polar((x, y): Pt, angle: f32, r: f32) -> Pt {
    (x + round(angle.cos() * r), y + round(angle.sin() * r))
}
fn line(c: &mut Image, a: Pt, b: Pt, w: i32, col: Color) {
    c.line(a.0 - w / 2, a.1 - w / 2, b.0 - w / 2, b.1 - w / 2, w, col);
}
fn ray(c: &mut Image, a: Pt, b: Pt, w: i32, col: Color) {
    line(c, a, b, w + 3, mix(col, DARK, 100));
    line(c, a, b, w + 1, col);
    line(c, a, b, (w / 3).max(1), LIGHT);
}
fn ring(c: &mut Image, (x, y): Pt, rx: i32, ry: i32, w: i32, col: Color) {
    if rx <= 0 || ry <= 0 || w <= 0 {
        return;
    }
    let n = (rx.max(ry) * 4).max(16);
    let mut prev = (x + rx, y);
    for i in 1..=n {
        let a = TAU * i as f32 / n as f32;
        let next = (
            x + round(rx as f32 * a.cos()),
            y + round(ry as f32 * a.sin()),
        );
        line(c, prev, next, w, col);
        prev = next;
    }
}
fn star(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    if r < 1 {
        return;
    }
    gear::star(c, x, y, r, col);
}
fn orb(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    if r < 1 {
        return;
    }
    c.oval(x, y, r + 1, r + 1, mix(DARK, col, 86));
    c.oval(x, y, r, r, col);
    c.oval(
        x - r / 4,
        y - r / 4,
        r * 2 / 3,
        r * 2 / 3,
        mix(col, LIGHT, 139),
    );
    c.rect(x - r / 2, y - r / 2, 1 + r / 3, 1 + r / 3, LIGHT);
}
fn leaf(c: &mut Image, p: Pt, a: f32, r: i32, col: Color) {
    let front = polar(p, a, r as f32);
    let back = polar(p, a, -(r as f32));
    line(c, back, front, 2, col);
    line(c, lerp(p, back, 0.45), lerp(p, front, 0.62), 3, col);
    line(c, p, back, 1, LIGHT);
}
fn shard(c: &mut Image, from: Pt, to: Pt, w: i32, col: Color) {
    let middle = lerp(from, to, 0.4);
    let a = ((to.1 - from.1) as f32).atan2((to.0 - from.0) as f32);
    for i in -w..=w {
        let p = polar(middle, a + FRAC_PI_2, i as f32);
        let tint = if i < 0 {
            mix(col, PALE, 139)
        } else {
            mix(col, DARK, 61)
        };
        line(c, p, to, 2, tint);
        line(c, p, from, 2, tint);
    }
    line(c, from, to, 1, LIGHT);
}
fn bolt(c: &mut Image, a: Pt, b: Pt, seed: f32, col: Color) {
    let mut prev = a;
    let len = (a.0 - b.0).abs().max((a.1 - b.1).abs());
    let n = (len / 7).max(3);
    for i in 1..=n {
        let mut p = lerp(a, b, i as f32 / n as f32);
        let y = if i == n {
            0
        } else {
            round((i as f32 * 25.88 + seed).sin() * 6.)
        };
        if (b.0 - a.0).abs() > (b.1 - a.1).abs() {
            p.1 += y;
        } else {
            p.0 += y;
        }
        if i % 4 == 1 {
            line(c, p, (p.0 - 6, p.1 + 10), 1, col);
        }
        ray(c, prev, p, 1, col);
        prev = p;
    }
}
fn splash(c: &mut Image, p: Pt, t: f32, color: Color, count: i32, reach: f32) {
    if !(0.0..1.).contains(&t) {
        return;
    }
    for i in 0..count {
        let a = 2.4 * i as f32;
        let f = ramp(t, 0., 0.71 + (i * 7 % 5) as f32 * 0.07);
        if f >= 1. {
            continue;
        }
        let r = (0.6 + (i * 13 % 23) as f32 * 0.021) * reach;
        let mut q = polar(p, a, r * out(f));
        q.1 += round(f * f * 13.);
        let tail = lerp(q, p, 0.28 * (1. - f));
        line(c, tail, q, 2, color);
        star(c, q, round(4. * (1. - f)), mix(color, LIGHT, 84));
    }
}

// The role telegraphs the attack behind the player. The weapon determines
// what travels across the field and the element of the impact.
fn windup(c: &mut Image, role: u8, t: f32, v: f32, r: i32) {
    let x = HOME[0];
    match role {
        0 => {
            for i in -3i32..=3 {
                let p = (t * 1.8 + i as f32 * 0.28).rem_euclid(1.);
                let h = round((15. + 28. * arc(p)) * v);
                let a = x + i * r / 3;
                let b = a + round((p * TAU).sin() * 4.) - i;
                shard(c, (a, 111), (b, 111 - h), round(5. * v), FIRE);
                c.oval(a, 106, 3, h / 5, GOLD);
                star(c, (b, 108 - h), 2, GOLD);
            }
        }
        1 => {
            for side in [-1, 1] {
                let center = (x + side * r, 99 - round(31. * v));
                let radius = 7. * v;
                for i in 0..8 {
                    let a = t * side as f32 * 3. + i as f32 * TAU / 8.;
                    line(
                        c,
                        polar(center, a, radius - 1.),
                        polar(center, a, radius + 2.),
                        3,
                        GOLD,
                    );
                }
                ring(c, center, round(radius), round(radius), 3, TINT[1]);
                bolt(c, center, (x + side * 7, 107), t * 15., PURPLE);
                orb(c, center, 3, CYAN);
            }
        }
        2 => {
            for i in -3i32..=3 {
                let h = (20. + ((3 - i.abs()) * 14) as f32) * v;
                let a = x + i * r / 4;
                let tip = (a + i * 4, 111 - round(h));
                shard(c, (a, 111), tip, round(6. * v), CYAN);
                star(c, tip, 3, PALE);
            }
        }
        3 => {
            for i in 0..4 {
                let path = |f: f32| {
                    let a = (t * 1.3 + f * 0.52 + i as f32 * 0.25) * TAU;
                    (
                        x + round(a.cos() * (r + 5) as f32),
                        107 - round(v * (43. * f + a.sin() * 7.)),
                    )
                };
                let mut prev = path(0.);
                for j in 1..=21 {
                    let pt = path(j as f32 / 21.);
                    line(c, prev, pt, 1, if i % 2 == 0 { GREEN } else { PALE });
                    prev = pt;
                }
                leaf(c, prev, t * TAU + i as f32, 4, GREEN);
            }
        }
        4 => {
            let center = (x, 92 - round(16. * v));
            for i in 0..5 {
                let angle = t * 1.2 - FRAC_PI_2 + i as f32 * TAU / 5.;
                let a = polar(center, angle, (r + 4) as f32);
                let b = polar(center, angle + TAU * 0.4, (r + 4) as f32);
                line(c, a, b, 1, GOLD);
                star(c, a, 5, GOLD);
            }
        }
        _ => {
            let mut prev = (x, 112);
            for i in 0..=38 {
                let f = i as f32 / 38.;
                let a = FRAC_PI_2 + f * TAU * ramp(t, 0., 0.6);
                let q = polar((x, 84), a, (r + 4) as f32);
                let width = round((1. - f) * 7. * v);
                line(c, prev, q, width + 2, TINT[5]);
                line(c, prev, q, width + 1, INK);
                if i % 4 == 0 {
                    let (u, w) = polar(q, a, 8. * t + i as f32 % 5.);
                    c.oval(u, w, 3, 2, INK);
                }
                prev = q;
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Volley {
    team: usize,
    level: u16,
    plan: Choreography,
    u: f32,
    id: u8,
    kits: [Loadout; 4],
}

pub const fn hit_time(level: u16) -> f32 {
    if level >= 3 { 0.61 } else { 0.48 }
}

/// Map the entire skill, including any extra charge time, to the body's contact beat.
pub(super) fn pose_phase(u: f32, level: u16) -> f32 {
    let hit = hit_time(level);
    if u < hit {
        0.44 * u / hit
    } else {
        0.44 + 0.56 * (u - hit) / (1. - hit)
    }
}

impl Volley {
    pub fn new(
        (team, level, combo, u): (usize, u16, usize, f32),
        kits: &[[Loadout; 4]; 2],
    ) -> Option<Self> {
        if team >= 2 || !(u > 0. && u < 1.) {
            return None;
        }
        let mut kits = kits[team];
        if kits[0].weapon as usize >= WEAPONS.len() {
            kits[0] = Loadout::guest(team);
        }
        let level = crate::armory::milestone(level.into());
        Some(Self {
            team,
            level,
            plan: choreography(kits, combo, level),
            u,
            id: kits[0].weapon,
            kits,
        })
    }
    // Limit generic debris even at 377 consecutive answers. Higher tiers
    // spend their extra pixels on the signature silhouette instead.
    pub fn impact_power(self) -> u8 {
        self.level.min(5) as u8
    }
    fn hit(self) -> f32 {
        hit_time(self.level)
    }
    fn melee(self) -> bool {
        self.level < 3
            && (self.id < 17
                || (self.id >= gear::GENERATED && weapon(self.id).pattern.family() == 0))
    }
    pub fn motion(self) -> (usize, usize, f32) {
        let phase = pose_phase(self.u, self.level);
        (self.team, usize::from(self.melee()), phase)
    }
    fn orient(self, c: &mut Image) {
        c.location(if self.team == 0 { 0 } else { 480 }, 0, self.team, 5);
    }
    pub fn charge(self, c: &mut Image, shoulders: Pt) {
        let t = self.u / self.hit();
        let v = ramp(t, 0., 0.52) * (1. - ramp(t, 0.56, 0.87));
        let power = i32::from(self.impact_power());
        let col = weapon(self.id).color;
        let affinity = TINT[self.plan.lead().element];
        self.orient(c);
        if v > 0. {
            let r = round(25. * v) + 2 * power;
            ring(c, (175, 112), r, 3 + power, 2, affinity);
            windup(c, self.plan.lead().element as u8, t, v, r);
            for i in 0..5 + power * 2 {
                let d = (t * 1.45 + i as f32 * 0.173).fract();
                let p = (
                    175 + round((d * PI + i as f32 * 7.1).cos() * (r + 2) as f32),
                    110 - round(56. * d * v),
                );
                star(
                    c,
                    p,
                    round(3. * (1. - d)),
                    if i % 2 == 0 { affinity } else { col },
                );
            }
        }
        if self.level == 0 {
            signature::draw(c, self.plan.lead().kit.role, self.u);
        }
        if self.level >= 3 {
            fusion::gather(c, self);
        }
        if self.level >= 2 {
            formation::draw(c, self);
            finishers::contact_light(c, self);
        }
        self.wings(c, shoulders);
        c.reset();
    }

    // Grow from the student's shoulders. The wings track the actual lunge
    // and retreat and stay behind the face, blade and summoned creatures.
    fn wings(self, c: &mut Image, at: Pt) {
        let tier = self
            .plan
            .lead()
            .kit
            .tier
            .min(crate::armory::COLORS.len() - 1);
        let t = self.u / self.hit();
        let energy = ease(ramp(t, 0.13, 0.65)) * (1. - ease(ramp(self.u, self.hit(), 0.85)));
        if tier == 0 || energy < 0.04 {
            return;
        }
        let tint = crate::armory::COLORS[tier];
        let size = energy * if self.level >= 3 { 0.72 } else { 1. };
        let thrust = ease(ramp(t, 0.61, 1.));
        let reach = (18. + tier as f32 * 7.) * size;
        c.light(at, round(reach * 1.25), tint, 0.78 * energy);
        for side in [-1., 1.] {
            let wing = |a: f32, b: f32| (at.0 + round(side * reach * a), at.1 - round(reach * b));
            for i in (0..tier).rev() {
                let j = i as f32;
                let upper = 0.79 - j * 0.29 + 0.13 * (t * 4.3 - j * 0.18).sin();
                let feather = |k: f32| {
                    wing(
                        k * (1. - j * 0.055) + 0.10 * arc(k) - side * 0.27 * k * thrust,
                        k * upper + 0.1 * (1. - (PI * k).cos()) - arc(k) * 0.16,
                    )
                };
                let tip = feather(1.);
                if tier >= 3 {
                    let color = if i % 2 == 0 {
                        tint
                    } else {
                        mix(tint, gear::trail_color(self.id), 142)
                    };
                    let width = if tier == 5 { 9. } else { 4.5 };
                    finishers::trail(c, |k| feather(1. - k), 1., 1., width * size, color);
                }
                star(c, tip, round((4.6 - j * 0.51) * size), tint);
                if tier == 5 {
                    let k = (t * 1.22 + j * 0.28).fract();
                    let (x, y) = tip;
                    star(
                        c,
                        (x - round(k * reach * 0.46), y - round(k * reach * 0.42)),
                        round(3. * arc(k) * size),
                        LIGHT,
                    );
                }
            }
        }
    }
    pub fn cast(self, c: &mut Image) {
        self.orient(c);
        let w = weapon(self.id);
        let u = self.u / self.hit();
        // A 0..1 flight always reaches the guard at exactly the hit clock.
        let p = (u - 0.39) / 0.61;
        let after = ramp(self.u, self.hit(), 1.);
        if self.level == 2 {
            // Teammates release first. The captain retains their regular attack.
            let echo = self.plan.voices[1..]
                .iter()
                .flatten()
                .next()
                .copied()
                .unwrap_or(self.plan.lead());
            let color = weapon(echo.kit.weapon).color;
            splash(c, TARGET, (u - 0.72) * 2.9, color, 14, 39.);
            finishers::crosscut(c, u, color);
        }
        if self.level >= 3 {
            fusion::release(c, self);
        } else if p >= 0. {
            match self.id {
                0..=17 => specials::melee(c, self.id, p, after),
                gear::GENERATED.. if self.melee() => specials::melee(c, self.id, p, after),
                18..=47 => specials::cast(c, self, p, after),
                58 | 75 | 93 | 111 | 131..=137 | 143 => specials::toy(c, self.id, p, after),
                _ => projectiles::fire(c, self, p, after),
            }
            if after > 0. {
                specials::element(
                    c,
                    TARGET,
                    w.element,
                    after,
                    1. + self.plan.lead().kit.tier as f32 * 0.1,
                );
            }
        } else if u > 0.06 && !self.melee() {
            let r = round(ramp(u, 0.06, 0.38) * 7.);
            orb(c, MUZZLE, r, w.color);
            ring(c, MUZZLE, 14 - r, 14 - r, 1, LIGHT);
        }
        if self.level >= 2 {
            reaction::draw(c, self);
        }
        c.reset();
    }
}
