//! The two formation attacks and the deciding collision share a clock.
//! Body motion stops at contact. Sparks and the camera keep their own time.
use super::*;
#[path = "effects.rs"]
mod effects;

const HIT: f32 = 0.44;

fn ramp(u: f32, a: f32, b: f32) -> f32 {
    ((u - a) / (b - a)).clamp(0., 1.)
}
fn ease(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}
fn out(x: f32) -> f32 {
    1. - (1. - x).powi(3)
}
fn dir(team: usize) -> i32 {
    if team == 0 { 1 } else { -1 }
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub lean: i32,
    pub lift: i32,
    pub stride: i32,
    pub duck: i32,
    pub swing: f32,
    pub cast: f32,
    pub flash: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Strike {
    side: usize,
    kind: usize,
    u: f32,
    looks: [[u8; 3]; 2],
}
impl Strike {
    pub fn new(side: usize, kind: usize, u: f32) -> Option<Self> {
        (side == 2 || (side < 2 && kind < 3)).then_some(Self {
            side,
            kind,
            u,
            looks: [[0; 3]; 2],
        })
    }
    pub fn equipped(mut self, styles: &Styles, lineup: &Lineup) -> Self {
        for team in 0..2 {
            if lineup[team][0].is_some() {
                self.looks[team] = styles[team][0];
            }
        }
        self
    }
    pub fn body_time(self, t: f32) -> f32 {
        let lag = (self.u.clamp(HIT, RELEASE) - HIT) * (1. - ramp(self.u, RELEASE, 1.));
        t - lag * BEAT as f32
    }
    pub fn clash(self) -> bool {
        self.side == 2
    }
    pub fn attacks(self, team: usize) -> bool {
        self.clash() || team == self.side
    }
    fn lost(self, team: usize) -> bool {
        self.clash() && self.kind == 1 - team
    }
    fn weapon(self) -> usize {
        if self.clash() { 1 } else { self.kind }
    }
    fn target(self) -> i32 {
        if self.clash() {
            240
        } else {
            HOME[1 - self.side] - dir(self.side) * 12
        }
    }
    fn rush(self) -> f32 {
        ramp(self.u, 0.24, HIT).powi(2)
    }
    fn coil(self) -> f32 {
        ease(ramp(self.u, 0., 0.23)) * (1. - self.rush())
    }
    fn recoil(self) -> f32 {
        out(ramp(self.u, RELEASE, 0.77))
    }
    fn reset(self) -> f32 {
        ease(ramp(self.u, 0.78, 1.))
    }
    pub fn leader(self, team: usize) -> (i32, usize, Pose) {
        let s = dir(team);
        let mut pose = Pose::default();
        let push = self.recoil();
        let hold = 1. - self.reset();
        let wind = self.coil();
        let rush = self.rush();
        let step = rush * hold;
        let arc = |p: f32| 4. * p * (1. - p);
        if !self.attacks(team) {
            // Brace before the projectile or blade touches, then lift off and skid.
            let block = ease(ramp(self.u, 0.24, 0.4)) * (1. - push);
            let recoil = push * hold;
            pose.flash = (HIT..RELEASE + 0.03).contains(&self.u);
            pose.lean = round(block * 2. - recoil * 5.);
            pose.lift = round(arc(ramp(self.u, RELEASE, 0.81)) * [5., 9., 11.][self.kind]);
            pose.duck = round(2. * block + 2. * arc(ramp(self.u, 0.79, 0.91)));
            pose.stride = round(3. * recoil);
            pose.swing = block * 0.65 - recoil * 0.52;
            let x = HOME[team] - s * round([12., 17., 20.][self.kind] * recoil);
            return (x, if (0.21..0.79).contains(&self.u) { 2 } else { 1 }, pose);
        }
        let weapon = self.weapon();
        let windup = [7., 10., 9.][weapon];
        let distance = if self.clash() {
            30.
        } else {
            [4., 80., 88.][weapon]
        };
        let mut travel = (distance * rush - windup * wind) * hold;
        let follow = step * (1. - push);
        let mut swing = if weapon == 0 {
            // Draw until release, then let the string spring straight.
            ease(ramp(self.u, 0., 0.19)) * (1. - ramp(self.u, 0.20, 0.27))
        } else {
            -0.68 * wind
                + if self.clash() {
                    0.48 * follow
                } else {
                    1.05 * follow
                }
        };
        let mut lean = 4. * follow - 3. * wind;
        pose.duck = round(2. * wind + follow);
        pose.stride = round(3. * wind + 4. * step);
        pose.lift = round(arc(rush) * if weapon == 1 { 5. } else { 0. });
        if self.clash() {
            let recoil = push * hold;
            if self.lost(team) || self.kind == 2 {
                let lost = self.lost(team);
                travel -= if lost { 49. } else { 36. } * recoil;
                pose.lift += round(arc(ramp(self.u, RELEASE, 0.82)) * if lost { 14. } else { 6. });
                pose.flash = lost && (RELEASE..0.66).contains(&self.u);
                lean -= recoil * if lost { 6. } else { 3. };
                swing -= 0.64 * recoil;
                pose.duck += round(2. * arc(ramp(self.u, 0.8, 0.91)));
            } else {
                travel += 18. * recoil;
                lean += recoil * 4.;
                swing += 1.34 * recoil;
            }
        } else {
            // Follow through past the guard and recover in a separate, slower step.
            travel *= 1. - ease(ramp(self.u, 0.65, 0.98));
            swing += if weapon == 1 { 1.35 * push * hold } else { 0. };
            lean += push * hold * 2.;
        }
        pose.lean = round(lean);
        pose.swing = swing;
        (HOME[team] + s * round(travel), weapon, pose)
    }
    pub fn troop(self, team: usize, rank: i32) -> (i32, Pose) {
        let delay = rank as f32 * 0.029;
        let forward = self.attacks(team);
        let brace = ease(ramp(self.u, 0.10 + delay, 0.25 + delay));
        let run = ease(ramp(self.u, 0.26 + delay, HIT + delay));
        let stagger = out(ramp(self.u, RELEASE + delay, 0.74 + delay));
        let recover = 1. - ease(ramp(self.u, 0.75 + delay, 1.));
        let lost = self.lost(team) || !forward;
        let momentum = if forward {
            run * (12. - rank as f32 * 2.) - brace * 2.
        } else {
            0.
        };
        let push = if lost { 6. } else { 2. };
        let movement = (momentum - stagger * push) * recover;
        let accent = if lost { -stagger } else { run };
        let pose = Pose {
            lean: round(accent * 2. * recover),
            swing: accent * 0.58 * recover,
            duck: round(brace * (1. - run) * 1.5),
            stride: round(2. * run * recover),
            ..Pose::default()
        };
        (round(movement), pose)
    }
    // A brief contrast change behind the cast, never a white screen.
    pub fn backdrop(self, c: &mut Image) {
        let strength = ease(ramp(self.u, 0.08, 0.39)) * (1. - ease(ramp(self.u, RELEASE, 0.89)));
        let amount = round(strength * if self.clash() { 112. } else { 59. }) as u16;
        if amount != 0 {
            for px in c.rgba.as_chunks_mut::<4>().0 {
                for (v, tint) in px.iter_mut().zip([28u16, 17, 53]) {
                    *v = (((*v as u16) * (256 - amount) + tint * amount) >> 8) as u8;
                }
            }
        }
        let x = self.target();
        if (0.20..0.54).contains(&self.u) {
            let t = ramp(self.u, 0.20, 0.54);
            for side in 0..2 {
                let s = dir(side);
                let p = self.palette(side);
                for j in 0..12 {
                    let r = 1. - (j as f32 * 0.323 + t).fract();
                    let far = x - s * round(42. + r * 161.);
                    let y = 25 + (j * 37 + 13 * side as i32) % 87;
                    let len = round((1. - r) * (16 + j % 5 * 9) as f32);
                    c.line(
                        far,
                        y,
                        far + s * len,
                        y + (88 - y) / 8,
                        1,
                        if j % 3 == 0 { p[5] } else { p[3] },
                    );
                }
            }
        }
        for side in 0..2 {
            if self.attacks(side) {
                self.assist(c, side);
            }
        }
    }
    pub fn behind(self, c: &mut Image, team: usize, x: i32) {
        let s = dir(team);
        let p = self.palette(team);
        self.outfit(c, team, x);
        if self.attacks(team) && self.weapon() != 0 {
            let v = ramp(self.u, 0.24, 0.63);
            if v > 0. && v < 1. {
                dust(c, HOME[team] - s * 8, -s, v, 10);
                let stretch = (self.rush() * (1. - ramp(v, 0.5, 0.92))).sqrt();
                for j in 0..11 {
                    let len = round(stretch * (20 + j * 17 % 59) as f32);
                    if len <= 1 {
                        continue;
                    }
                    let y = 69 + j * 4;
                    let end = x - s * (8 + j * 5 % 20);
                    c.line(
                        end,
                        y,
                        end - s * len,
                        y + 1,
                        if j % 3 == 1 { 2 } else { 1 },
                        [p[2], p[4], p[6]][j as usize % 3],
                    );
                }
            }
        }
        if self.u > 0.69
            && (!self.attacks(team) || self.lost(team) || self.clash() && self.kind == 2)
        {
            dust(c, x, -s, ramp(self.u, 0.69, 1.), 12);
        }
    }
    pub fn front(self, c: &mut Image, xs: [i32; 2], full: bool) {
        let u = self.u;
        let x = self.target();
        let y = if self.clash() { 94 } else { 96 };
        for side in 0..2 {
            if !self.attacks(side) {
                continue;
            }
            let s = dir(side);
            let p = self.palette(side);
            let from = xs[side];
            self.trail(c, side, from, full);
            if (0.05..0.32).contains(&u) {
                let t = ramp(u, 0.05, 0.32);
                for j in 0..13 {
                    let (dy, dx) = (j as f32 * 2.4).sin_cos();
                    let r = 9. + (1. - t) * (18 + j % 4 * 6) as f32;
                    let k = from + s * 12;
                    c.line(
                        k + round(dx * r),
                        93 + round(dy * r),
                        k + round(dx * (r + 4.)),
                        93 + round(dy * (r + 4.)),
                        1,
                        if j % 2 == 0 { p[6] } else { p[5] },
                    );
                }
            }
            match self.weapon() {
                0 => {
                    for j in 0..if full { 5 } else { 3 } {
                        let v = (u - 0.21 - j as f32 * 0.018) / 0.23;
                        arrow(c, p, HOME[side] + s * 11, x, v, 10 + j * 9, 2 - j * 2);
                    }
                }
                1 => {
                    let v = ramp(u, 0.33, 0.65);
                    if v > 0. && v < 1. {
                        slash(
                            c,
                            (side, self),
                            from + s * 9,
                            99,
                            v,
                            if self.clash() { 30. } else { 38. },
                        );
                    }
                    if self.clash() && self.kind == side && (RELEASE..0.84).contains(&u) {
                        slash(
                            c,
                            (side, self),
                            from + s * 8,
                            96,
                            ramp(u, RELEASE, 0.84),
                            47.,
                        );
                    }
                }
                _ => {
                    if (0.18..0.67).contains(&u) {
                        let power = ease(ramp(u, 0.18, 0.36)) * (1. - ramp(u, RELEASE, 0.67));
                        let r = round(24. * power);
                        for j in -r..=r {
                            let k = from + s * (33 - j.abs() / 2);
                            c.rect(k - 2, 96 + j, 5, 1, p[3]);
                            c.rect(k - 1, 96 + j, 3, 1, p[5]);
                            c.rect(k, 96 + j, 1, 1, p[9]);
                            if full {
                                c.rect(k - s * 5, 96 + j, 2, 1, p[6]);
                            }
                        }
                    }
                }
            }
        }
        if u >= HIT {
            let progress = ramp(u, HIT, 0.96);
            if self.clash() || self.kind == 2 {
                for s in [-1, 1] {
                    dust(c, x, s, progress, 16);
                }
            }
            if self.clash() {
                fracture(c, x, y, progress, self);
            } else if self.kind == 2 {
                shockwave(c, x, self, progress);
            }
            burst(c, x, y, progress, self, full, 0);
        }
    }
    pub fn contact(self, c: &mut Image, level: u8) {
        if self.u >= HIT {
            let x = self.target();
            let t = ramp(self.u, HIT, 0.96);
            if level >= 3 {
                shockwave(c, x, self, t);
                for s in [-1, 1] {
                    dust(c, x, s, t, 12);
                }
            }
            burst(c, x, 94, t, self, false, level);
        }
    }
    pub fn shake(self, c: &mut Image) {
        let f = ((self.u - HIT) * 35.).floor() as i32;
        let (dx, dy): (i32, i32) = match f {
            0 => (3, -2),
            1 => (-2, 1),
            2 => (1, -1),
            3 => (-1, 0),
            4 => (1, 0),
            _ => return,
        };
        let direction = if self.clash() {
            dir(self.kind.min(1))
        } else {
            dir(self.side)
        };
        let dx = (if self.clash() { dx } else { dx / 2 }) * direction;
        let dy = if self.clash() { dy } else { dy / 2 };
        // Translate only the battlefield by integer pixels; repeat edge texels.
        let row_bytes = c.width as usize * 4;
        let shift = dy.unsigned_abs() as usize * row_bytes;
        let end = c.rgba.len() - shift;
        if dy > 0 {
            c.rgba.copy_within(..end, shift);
        } else if dy < 0 {
            c.rgba.copy_within(shift.., 0);
        }
        for i in 0..dy.unsigned_abs() as usize {
            let stationary = if dy > 0 { shift } else { end - row_bytes };
            let dest = if dy > 0 {
                i * row_bytes
            } else {
                end + i * row_bytes
            };
            c.rgba.copy_within(stationary..stationary + row_bytes, dest);
        }
        let amount = dx.unsigned_abs() as usize * 4;
        if amount != 0 {
            for row in c.rgba.chunks_exact_mut(row_bytes) {
                let limit = row_bytes - amount;
                if dx > 0 {
                    row.copy_within(..limit, amount);
                    for k in (0..amount).step_by(4) {
                        row.copy_within(amount..amount + 4, k);
                    }
                } else {
                    row.copy_within(amount.., 0);
                    for k in (limit..row_bytes).step_by(4) {
                        row.copy_within(limit - 4..limit, k);
                    }
                }
            }
        }
    }
}

fn dust(c: &mut Image, x: i32, s: i32, t: f32, count: i32) {
    if !(0.01..1.).contains(&t) {
        return;
    }
    for j in 0..count {
        let f = t * (1. + (j * 17 % 7) as f32 * 0.075);
        if f >= 1. {
            continue;
        }
        let k = x + s * round(out(f) * (7 + j * 19 % 49) as f32);
        let y = 115 + j % 3 - round(4. * f * (1. - f) * (3 + j * 23 % 15) as f32);
        let w = round((1. - f) * (2 + j % 5) as f32).max(1);
        if j % 3 == 1 {
            c.rect(k, y, 2, 2, 0x6b3544);
            c.rect(k, y, 2, 1, 0xffc375);
        } else {
            c.oval(k, y, w, w * 2 / 3, 0x96423d);
            c.oval(k, y - 1, w, w / 2, 0xf28a48);
            c.rect(k - w / 2, y - 1 - w / 2, w + 1, 1, 0xffdf94);
        }
        c.rect(k, 115 + j % 2, w * 2, 1, 0xffbe68);
    }
}

// A swept blade with a tapered point, an incandescent edge, and a cool or
// warm broken secondary rim. Draw the rim farthest from the wielder first.
fn slash(c: &mut Image, (side, hit): (usize, Strike), x: i32, y: i32, t: f32, r: f32) {
    let p = hit.palette(side);
    let s = dir(side);
    let start = -2.02 + 3.05 * ease(ramp(t, 0.32, 1.));
    let end = -2.02 + 3.05 * out(ramp(t, 0., 0.67));
    let n = round((end - start) * r * 1.7);
    if n <= 0 {
        return;
    }
    for j in 0..=n {
        let f = j as f32 / n as f32;
        let a = start + (end - start) * f;
        let (dy, dx) = a.sin_cos();
        if j % 13 == 4 {
            hit.edge(
                c,
                side,
                x + s * round(dx * (r + 5.)),
                y + round(dy * r),
                j / 13,
            );
        }
        let shape = (std::f32::consts::PI * f).sin();
        let thickness = round(shape * 8. * (1. - t * t)).max(1);
        for layer in -3..=thickness {
            if layer < 0 && (layer != -3 || !(0.24..0.81).contains(&f)) {
                continue;
            }
            let color = match layer {
                -3 => p[5],
                0 => p[1],
                1 => p[4],
                2 => p[5],
                3 | 4 => p[9],
                5 | 6 => p[6],
                _ => p[3],
            };
            let radius = r - layer as f32;
            c.rect(
                x + s * round(dx * radius),
                y + round(dy * radius * 0.94),
                2,
                2,
                color,
            );
        }
    }
}

// Two jagged branches split from the contact point, drawing the eye to the
// crossing blades. Retract the core first and leave coloured tips in the air.
fn fracture(c: &mut Image, x: i32, y: i32, t: f32, hit: Strike) {
    if t >= 0.45 {
        return;
    }
    let brightness = 1. - ramp(t, 0.17, 0.45);
    for team in 0..2 {
        let p = hit.palette(team);
        let s = dir(team);
        let points = [
            (0, 0),
            (14, 24),
            (12, 18),
            (35, 42),
            (31, 32),
            (57, 52),
            (64, 48),
            (93, 65),
        ];
        for (i, pair) in points.windows(2).enumerate() {
            if i as f32 > 2. + 5. * out(ramp(t, 0., 0.23)) || (i as f32) < 7. * ramp(t, 0.2, 0.45) {
                continue;
            }
            let tilt = if team == 0 { -3 } else { 4 };
            let (ax, ay) = pair[0];
            let (bx, by) = pair[1];
            let a = x - s * ax;
            let b = y - ay + ax * tilt / 55;
            let h = x - s * bx;
            let k = y - by + bx * tilt / 55;
            let width = if i < 5 && brightness > 0.45 { 2 } else { 1 };
            c.line(a - 1, b - 1, h - 1, k - 1, width + 2, p[3]);
            c.line(a, b, h, k, width, p[5]);
            if brightness > 0.42 {
                c.line(a, b, h, k, 1, p[9]);
            }
        }
    }
}

fn shockwave(c: &mut Image, x: i32, hit: Strike, t: f32) {
    let p = hit.palette(hit.side);
    let extent = out(t);
    for j in 0..168 {
        if (j / 9) % 5 < (t * 5.) as i32 {
            continue;
        }
        let (dy, dx) = (j as f32 * std::f32::consts::TAU / 168.).sin_cos();
        let a = x + round(dx * extent * 100.);
        let b = 113 + round(dy * extent * 13.);
        c.rect(a, b, 5, 2, p[3]);
        c.rect(a, b, 4, 1, p[6]);
    }
}

fn burst(c: &mut Image, x: i32, y: i32, t: f32, hit: Strike, full: bool, level: u8) {
    if t >= 1. {
        return;
    }
    let actor = hit.side;
    let clash = hit.clash();
    let power = if clash {
        1.
    } else if level > 0 {
        0.5 + f32::from(level) * 0.11
    } else {
        [0.46, 0.60, 0.65][hit.kind] + if full { 0.07 } else { 0. }
    };
    let side = |dx: f32| if clash { usize::from(dx > 0.) } else { actor };
    // The break in the rim opens up as the two fronts race away.
    let wave = ramp(t, 0.065, 0.79);
    if (clash || level >= 3) && wave > 0. && wave < 1. {
        let radius = (12. + out(wave) * 53.) * power;
        for i in 0..168 {
            if (i * 7 / 24) % 5 < (wave * 4.) as i32 {
                continue;
            }
            let (dy, dx) = (i as f32 * std::f32::consts::TAU / 168.).sin_cos();
            let p = hit.palette(side(dx));
            let px = x + round(dx * radius);
            let py = y + round(dy * radius * 0.73);
            let w = if wave < 0.38 { 3 } else { 1 };
            c.rect(px - 1, py - 1, w + 1, w + 1, p[4]);
            if wave < 0.63 {
                c.rect(px, py, w, w, p[6]);
            }
        }
    }
    // Bright tapered streaks break into embers, with independent velocity,
    // lifetime and gravity. The two halves carry their own team colours.
    for j in 0..if clash { 42 } else { 19 + i32::from(level) * 5 } {
        let v = t * (1. + (j * 31 % 13) as f32 * 0.073);
        if v >= 1. {
            continue;
        }
        let (dy, dx) = (j as f32 * 2.39996 + 0.17).sin_cos();
        let p = hit.palette(side(dx));
        let radius = (29 + j * 37 % 74) as f32 * power * (0.18 + out(v) * 0.82);
        let tail = radius * (0.30 + 0.68 * v.sqrt());
        let fall = round(v * v * 41. - v * 23.);
        let (a, b) = (x + round(dx * radius), y + round(dy * radius * 0.74) + fall);
        let (h, k) = (x + round(dx * tail), y + round(dy * tail * 0.74) + fall);
        if v < 0.41 {
            c.line(h - 1, k - 1, a - 1, b - 1, 3, p[3]);
        }
        c.line(h, k, a, b, 1, if j % 3 == 0 { p[5] } else { p[6] });
        if v < 0.69 {
            c.rect(a, b, 2, 2, p[9]);
        }
    }
    if t < 0.41 {
        let energy = (1. - ease(ramp(t, 0.14, 0.41))) * power;
        for j in 0..10 {
            let (dy, dx) = (j as f32 * std::f32::consts::TAU / 10. - 0.13).sin_cos();
            let p = hit.palette(side(dx));
            let length = energy
                * if j % 5 == 0 {
                    72.
                } else if j % 5 == 2 {
                    50.
                } else {
                    31.
                };
            // Paint outlines separately so a neighbouring pixel never erases the bright spine.
            for outline in [true, false] {
                for i in (0..round(length)).rev() {
                    let f = i as f32 / length;
                    let radius = round((1. - f).powi(3) * 8. * energy);
                    let a = x + round(dx * i as f32);
                    let b = y + round(dy * i as f32);
                    if outline {
                        c.rect(
                            a - radius - 1,
                            b - radius - 1,
                            2 * radius + 3,
                            2 * radius + 3,
                            p[4],
                        );
                    } else {
                        c.rect(
                            a - radius,
                            b - radius,
                            2 * radius + 1,
                            2 * radius + 1,
                            if f < 0.46 { p[6] } else { p[5] },
                        );
                    }
                }
            }
        }
        let r = round(14. * energy);
        for j in -r..=r {
            let span = r - j.abs();
            c.rect(x - span, y + j, span * 2 + 1, 1, 0xfffff1);
        }
        c.line(x - 2 * r, y + r, x + 2 * r, y - r, 2, 0xffffff);
        c.line(x - r, y - 2 * r, x + r, y + 2 * r, 1, 0xffffff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_holds_leaders_then_recoil_follows_the_result() {
        for side in 0..=2 {
            for cue in 0..=2 {
                let at = |u| Strike::new(side, cue, u).unwrap();
                for (team, &home) in HOME.iter().enumerate() {
                    assert_eq!(at(HIT).leader(team), at(RELEASE - 0.001).leader(team));
                    assert_eq!(at(1.).leader(team).0, home);
                }
                if side < 2 {
                    let (_, _, victim) = at(0.69).leader(1 - side);
                    assert!(victim.lift > 0);
                    continue;
                }
                let red = at(0.69).leader(0);
                let blue = at(0.69).leader(1);
                match cue {
                    0 => assert!(red.0 > HOME[0] && blue.0 > HOME[1] && blue.2.lift > red.2.lift),
                    1 => assert!(red.0 < HOME[0] && blue.0 < HOME[1] && red.2.lift > blue.2.lift),
                    _ => assert!(
                        red.0 + blue.0 == 480 && red.2.lift == blue.2.lift && red.2.lift > 0
                    ),
                }
            }
        }
    }
    #[test]
    fn every_shake_frame_is_opaque_and_all_attacks_settle() {
        let hands = [vec![0, 0, 0], vec![2, 1, 2]];
        let elite = [vec![true; 3], vec![false; 3]];
        let idle = scene(0., &hands, &elite, None);
        for side in 0..=2 {
            for cue in 0..=2 {
                for n in 0..=50 {
                    let frame = scene(0., &hands, &elite, Some((side, cue, n as f32 / 50.)));
                    assert!(frame.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
                    if n == 0 || n == 50 {
                        assert_eq!(frame, idle)
                    }
                }
            }
        }
    }
}
