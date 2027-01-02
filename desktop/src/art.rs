//! Native, deterministic pixel artwork. All buffers are unpremultiplied RGBA8.
//! The scene is drawn at 480×132 and should be enlarged with nearest sampling.

use crate::armory::Loadout;
use std::sync::OnceLock;

#[path = "art/festival.rs"]
mod festival;
#[path = "art/honors.rs"]
pub mod honors;
#[path = "art/journey.rs"]
mod journey;
#[path = "art/landscape.rs"]
mod landscape;
#[path = "art/portraits.rs"]
mod portraits;
#[path = "art/quiz_impact.rs"]
mod quiz_impact;
#[path = "art/units.rs"]
mod units;
pub use journey::journey_scene;
pub use portraits::avatar;
pub use quiz_impact::quiz_impact;
#[allow(
    unused_imports,
    reason = "80x64 sprite API used by qa/battle-preview.cjs"
)]
pub use units::model;
#[cfg(target_arch = "wasm32")]
pub use units::role_face;
pub use units::{
    coated_icon, companion, equipped_model, item_icon, mastery_icon, movement, role_figure,
    role_icon, role_motion, story_scene, volley_hit_time, weapon,
};

type Color = u32;

fn round(x: f32) -> i32 {
    x.round() as i32
}

fn mix(a: Color, b: Color, alpha: i32) -> Color {
    let weight = alpha.clamp(0, 255) as u32;
    let mut out = 0;
    for shift in [0, 8, 16] {
        let start = (a >> shift) & 255;
        let end = (b >> shift) & 255;
        out |= ((start * (255 - weight) + end * weight) / 255) << shift;
    }
    out
}

#[derive(Clone)]
struct Image {
    width: i32,
    height: i32,
    rgba: Vec<u8>,
    x: i32,
    y: i32,
    flip: bool,
    fifths: i32,
}
impl Image {
    fn blank(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
            x: 0,
            y: 0,
            flip: false,
            fifths: 5,
        }
    }
    // Scale pixel edges before rasterizing. This keeps neighboring cells contiguous
    // when drawing the larger commander and flipping the blue team's sprites.
    fn location(&mut self, x: i32, y: i32, side: usize, fifths: i32) {
        self.x = x;
        self.y = y;
        self.flip = side == 1;
        self.fifths = fifths;
    }
    fn reset(&mut self) {
        self.location(0, 0, 0, 5);
    }
    fn sample(&self, x: i32, y: i32) -> Color {
        let p = ((y * self.width + x) * 4) as usize;
        Color::from_be_bytes([0, self.rgba[p], self.rgba[p + 1], self.rgba[p + 2]])
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let edge = |n: i32| (n * self.fifths + 2).div_euclid(5);
        let (a, b) = if self.flip {
            (-edge(x + w), -edge(x))
        } else {
            (edge(x), edge(x + w))
        };
        let left = (self.x + a).max(0);
        let right = (self.x + b).min(self.width);
        if left >= right {
            return;
        }
        let top = (self.y + edge(y)).max(0);
        let bottom = (self.y + edge(y + h)).min(self.height);
        let pixel = (color << 8 | 255).to_be_bytes();
        for row in top..bottom {
            let offset = row * self.width;
            for p in self.rgba[((offset + left) * 4) as usize..((offset + right) * 4) as usize]
                .as_chunks_mut::<4>()
                .0
            {
                p.copy_from_slice(&pixel);
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, to_x: i32, to_y: i32, size: i32, color: Color) {
        let dx = to_x - x;
        let dy = to_y - y;
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.rect(
                x + (dx * i + n / 2).div_euclid(n),
                y + (dy * i + n / 2).div_euclid(n),
                size,
                size,
                color,
            );
        }
    }
    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: Color) {
        for j in -ry..=ry {
            let len = round(
                rx as f32
                    * (1.0 - (j as f32 / ry.max(1) as f32).powi(2))
                        .max(0.0)
                        .sqrt(),
            );
            self.rect(x - len, y + j, len * 2 + 1, 1, color);
        }
    }
    // Bounded additive glow in the current sprite's coordinate system.
    fn light(&mut self, (x, y): (i32, i32), radius: i32, color: Color, energy: f32) {
        let edge = |n: i32| (n * self.fifths + 2).div_euclid(5);
        let radius = edge(radius);
        if radius <= 0 || energy <= 0. {
            return;
        }
        let x = self.x + if self.flip { -1 - edge(x) } else { edge(x) };
        let y = self.y + edge(y);
        let [_, r, g, b] = color.to_be_bytes();
        let weight = energy / (radius * radius) as f32;
        for j in (y - radius).max(0)..(y + radius + 1).min(self.height) {
            let row = j * self.width;
            let h = radius * radius - (j - y).pow(2);
            for i in (x - radius).max(0)..(x + radius + 1).min(self.width) {
                let d = h - (i - x).pow(2);
                if d <= 0 {
                    continue;
                }
                let power = (weight * d as f32).powi(2);
                let start = ((row + i) * 4) as usize;
                let pixel = &mut self.rgba[start..start + 4];
                if pixel[3] == 0 {
                    // Straight alpha for transparent weapon icons.
                    pixel.copy_from_slice(&[r, g, b, (255. * power) as u8]);
                    continue;
                }
                for (channel, tint) in pixel[..3].iter_mut().zip([r, g, b]) {
                    *channel = channel.saturating_add((tint as f32 * power) as u8);
                }
            }
        }
    }
    fn pair(&mut self, x: i32, y: i32, w: i32, h: i32, color: Color) {
        self.rect(x, y, w, h, color);
        self.rect(self.width - x - w, y, w, h, color);
    }
}

pub const BEAT: f64 = 0.94;
pub const RELEASE: f32 = 0.56;

/// Select the artwork only. Inventory keeps the base species and stage separate.
pub const fn companion_form(id: u8, stage: u8) -> u8 {
    match (id, stage) {
        (1..=12, 1..=3) => id + 12 * (stage - 1),
        _ => 0,
    }
}

fn species(form: u8) -> Option<(u8, u8)> {
    match form {
        1..=36 => Some(((form - 1) % 12 + 1, (form - 1) / 12 + 1)),
        _ => None,
    }
}

/// Red then blue. Slot 0 commands. Slots 1–3 follow the team's hand order.
/// An empty slot keeps the original armored fighter.
pub type Lineup = [[Option<[u8; 8]>; 4]; 2];
/// The same slots as Lineup, each carrying [weapon finish, outfit, companion].
pub type Styles = [[[u8; 3]; 4]; 2];

#[derive(Clone, Copy)]
pub struct Squad {
    pub lineup: Lineup,
    pub styles: Styles,
    pub kits: [[Loadout; 4]; 2],
}
impl Squad {
    pub fn fusion(&self, side: usize) -> usize {
        crate::armory::fusion(self.kits[side], self.styles[side].map(|s| s[2]))
    }
}

pub const FALL: f64 = 1.4;
pub const FALL_AT: f64 = BEAT * 2.66;
pub const FALL_NAMES: [&str; 6] = [
    "一屁股坐下",
    "倒栽葱",
    "晕头转向",
    "弹力翻滚",
    "纸片飘飘",
    "原地躺平",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Battle(usize, usize, f32),
    Volley {
        team: usize,
        level: u16,
        combo: usize,
        u: f32,
    },
    Fall {
        loser: usize,
        variant: usize,
        u: f32,
    },
}

/// Ambient seconds plus (actor, cue, normalized phase). For a red or blue
/// attacker, 0–2 are weapons and 3–9 are the word skills. Actor 2 is a duel
/// whose cue identifies the outcome (red 0, blue 1, draw 2).
#[cfg_attr(not(test), allow(dead_code))]
pub fn scene(
    t: f32,
    hands: &[Vec<usize>; 2],
    elite: &[Vec<bool>; 2],
    effect: Option<(usize, usize, f32)>,
) -> Vec<u8> {
    squad_scene(t, hands, elite, effect, &[[None; 4]; 2])
}

/// Like `scene`, with student portraits attached to the animated bodies.
#[cfg_attr(not(test), allow(dead_code))]
pub fn squad_scene(
    t: f32,
    hands: &[Vec<usize>; 2],
    elite: &[Vec<bool>; 2],
    effect: Option<(usize, usize, f32)>,
    lineup: &Lineup,
) -> Vec<u8> {
    styled_scene(t, hands, elite, effect, lineup, &[[[0; 3]; 4]; 2])
}

pub fn styled_scene(
    t: f32,
    hands: &[Vec<usize>; 2],
    elite: &[Vec<bool>; 2],
    effect: Option<(usize, usize, f32)>,
    lineup: &Lineup,
    styles: &Styles,
) -> Vec<u8> {
    let squad = Squad {
        lineup: *lineup,
        styles: *styles,
        kits: [[Loadout::EMPTY; 4]; 2],
    };
    armed_scene(
        t,
        hands,
        elite,
        &squad,
        effect.map(|(side, kind, u)| Cue::Battle(side, kind, u)),
    )
}

/// Both the classroom and the armory use this renderer and the same timing.
pub fn armed_scene(
    t: f32,
    hands: &[Vec<usize>; 2],
    elite: &[Vec<bool>; 2],
    squad: &Squad,
    cue: Option<Cue>,
) -> Vec<u8> {
    static LANDSCAPE: OnceLock<Image> = OnceLock::new();
    let mut img = LANDSCAPE.get_or_init(landscape::sunset).clone();
    let t = if t.is_finite() {
        t.rem_euclid(3600.)
    } else {
        0.
    };
    for j in 0..18 {
        let a = j as f32 * 8.91 + t * 0.82;
        img.rect(
            240 + round(a.cos() * 26.),
            84 + j % 11,
            2 + round(a.sin() * 2.),
            1,
            0xfff5ae,
        );
    }
    for j in 0..32 {
        let x = (j as f32 * 157. - t * (6 + j % 7) as f32).rem_euclid(496.);
        let y = (j as f32 * 41. + t * 5.).rem_euclid(108.);
        img.rect(
            round(x + (j as f32 + t).sin() * 6.),
            round(y),
            2,
            1,
            if j % 3 == 0 { 0xffe594 } else { 0xff8664 },
        );
    }
    units::battle(&mut img, t, hands, elite, squad, cue);
    for j in 0..15 {
        let x = (j as f32 * 43. + 9. * t).rem_euclid(480.);
        let y = 120. - (t * 7. + (j * 7) as f32).rem_euclid(33.);
        img.rect(
            round(x + (t * 3. + j as f32).sin() * 4.),
            round(y),
            1,
            1,
            if j % 2 == 0 { 0xff624a } else { 0xffd694 },
        );
    }
    img.rgba
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_geometry_and_transparency() {
        let idle = scene(0., &[vec![], vec![]], &[vec![], vec![]], None);
        assert_eq!(idle.len(), 480 * 132 * 4);
        assert!(idle.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
        let portrait = avatar([0; 8]);
        assert_eq!(portrait.len(), 36 * 36 * 4);
        assert!(portrait.as_chunks::<4>().0.iter().all(|px| px[3] == 255));
        for i in 0..3 {
            let small = weapon(i);
            assert_eq!(small.len(), 16 * 16 * 4);
            assert!(small.as_chunks::<4>().0.iter().any(|px| px[3] == 0));
            assert!(small.as_chunks::<4>().0.iter().any(|px| px[3] == 255));
        }
    }
    #[test]
    fn all_strikes_change_both_halves_and_resolve() {
        let hands = [vec![0, 1, 0], vec![2, 1, 2]];
        let elite = [vec![true], vec![false, true]];
        let idle = scene(0., &hands, &elite, None);
        for i in 0..2 {
            for w in 0..3 {
                let hit = scene(0., &hands, &elite, Some((i, w, 0.55)));
                for x in [0, 240 * 4] {
                    assert!(
                        idle.as_chunks::<{ 480 * 4 }>()
                            .0
                            .iter()
                            .zip(hit.as_chunks::<{ 480 * 4 }>().0.iter())
                            .any(|(a, b)| a[x..x + 240 * 4] != b[x..x + 240 * 4])
                    );
                }
                assert_eq!(scene(0., &hands, &elite, Some((i, w, 1.))), idle);
            }
        }
    }
    #[test]
    fn skills_have_distinct_cues_and_clash_resets() {
        let parties = [vec![0], vec![1]];
        let gold = [vec![], vec![true]];
        let idle = scene(0., &parties, &gold, None);
        let mut samples = std::collections::HashSet::new();
        for code in 3..=9 {
            let frame = scene(0., &parties, &gold, Some((0, code, 0.34)));
            assert_ne!(frame, idle);
            assert!(samples.insert(frame), "skill {code}");
        }
        let peak = scene(0., &parties, &gold, Some((2, 1, 0.51)));
        let center = (106 * 480 + 240) * 4;
        assert_ne!(idle[center..center + 4], peak[center..center + 4]);
        assert_eq!(scene(0., &parties, &gold, Some((2, 1, 1.0))), idle);
    }
    #[test]
    fn portrait_variants_are_distinct() {
        for (idx, n) in [16, 10, 6, 8, 5, 6, 5, 4].iter().enumerate() {
            let mut variants = std::collections::HashSet::new();
            for v in 0..*n {
                let mut a = [0; 8];
                a[idx] = v;
                assert!(variants.insert(avatar(a)), "part {idx}, variant {v}");
            }
        }
    }

    #[test]
    fn students_queue_nearest_first_and_equip_in_place() {
        fn changed_only_within(before: &[u8], after: &[u8], center: i32, reach: i32) {
            assert_ne!(before, after);
            for (i, (a, b)) in before.iter().zip(after).enumerate() {
                if a != b {
                    assert!(((i / 4 % 480) as i32 - center).abs() <= reach);
                }
            }
        }
        let empty = [vec![], vec![]];
        let stars = [vec![true; 3], vec![true; 3]];
        let mut lineup: Lineup = [[None; 4]; 2];
        let bare = scene(0., &empty, &stars, None);
        assert_eq!(squad_scene(0., &empty, &stars, None, &lineup), bare);
        let mut current = bare;
        for team in 0..2 {
            for (slot, x) in [178, 121, 85, 49].into_iter().enumerate() {
                let center = if team == 0 { x } else { 480 - x };
                lineup[team][slot] = Some([slot as u8, 0, 2, 1, 3, 0, 1, 0]);
                let next = squad_scene(0., &empty, &stars, None, &lineup);
                let reach = if slot == 0 { 31 } else { 15 };
                changed_only_within(&current, &next, center, reach);
                current = next;
            }
        }
        // Empty slots never display an elite star, even with stale metadata.
        assert_eq!(
            current,
            squad_scene(0., &empty, &[vec![], vec![]], None, &lineup)
        );
        let mut hands = empty;
        for team in 0..2 {
            for (weapon, x) in [121, 85, 49].into_iter().enumerate() {
                let center = if team == 0 { x } else { 480 - x };
                hands[team].push(weapon);
                let armed = squad_scene(0., &hands, &stars, None, &lineup);
                changed_only_within(&current, &armed, center, 22);
                current = armed;
            }
        }
        lineup[0][2] = None;
        let backup = squad_scene(0., &hands, &stars, None, &lineup);
        changed_only_within(&current, &backup, 85, 22);
        hands[0][1] = 2;
        changed_only_within(
            &backup,
            &squad_scene(0., &hands, &stars, None, &lineup),
            85,
            22,
        );
    }

    #[test]
    fn outfit_layers_preserve_faces_and_default_fighters() {
        let mut icons = std::collections::HashSet::new();
        let mut models = std::collections::HashSet::new();
        let parts = [0, 0, 0, 0, 1, 0, 0, 0];
        let default = model(parts, 0, [0, 0, 0], 1, 0.);
        let empty = [vec![], vec![]];
        let stars = [vec![], vec![]];
        let lineup = [[Some(parts); 4]; 2];
        let plain = squad_scene(0., &empty, &stars, None, &lineup);
        assert_eq!(
            plain,
            styled_scene(0., &empty, &stars, None, &lineup, &[[[0; 3]; 4]; 2])
        );
        for id in 0..=8 {
            let icon = item_icon(1, id, 0);
            assert_eq!(icon.len(), 40 * 40 * 4);
            assert_eq!(icon[3], 0);
            assert!(icons.insert(icon));
            let m = model(parts, 0, [id, id, 0], 1, 0.);
            assert_eq!(m.len(), 80 * 64 * 4);
            assert_eq!(m[3], 0);
            for y in 29..36 {
                let face = 4 * (y * 80 + 32)..4 * (y * 80 + 45);
                assert_eq!(m[face.clone()], default[face], "face hidden by {id}");
            }
            assert!(models.insert(m));
            if id > 0 {
                let mut styles = [[[0; 3]; 4]; 2];
                styles[0][1] = [id, 0, 0];
                assert_eq!(
                    plain,
                    styled_scene(0., &empty, &stars, None, &lineup, &styles)
                );
                styles[0][1] = [0, id, 0];
                assert_ne!(
                    plain,
                    styled_scene(0., &empty, &stars, None, &lineup, &styles)
                );
            }
        }
    }

    #[test]
    fn gowns_and_companions_are_independent() {
        let parts = [2, 0, 0, 1, 1, 1, 0, 0];
        let mut icons = std::collections::HashSet::new();
        let mut face = Image::blank(80, 64);
        face.location(38, 37, 0, 5);
        portraits::head(&mut face, parts, true, false);
        for id in 9..=16 {
            let robe = item_icon(1, id, 1);
            assert_eq!(robe, item_icon(1, id, 0));
            let pet = item_icon(2, id - 8, 0);
            for image in [robe, pet] {
                assert_eq!(image.len(), 40 * 40 * 4);
                assert!(image.iter().skip(3).step_by(4).any(|&v| v > 0));
                assert!(icons.insert(image));
            }
            let closed = model(parts, 0, [1, id, id - 8], 3, 0.);
            assert_eq!(closed, model(parts, 0, [4, id, id - 8], 3, 0.));
            assert_ne!(closed, model(parts, 0, [1, id, id - 8], 1, 0.));
            assert_ne!(closed, model(parts, 0, [1, id, id - 8], 3, 0.55));
            for y in 24..34 {
                let eyes = 4 * (y * 80 + 32)..4 * (y * 80 + 45);
                assert_eq!(closed[eyes.clone()], face.rgba[eyes], "dress {id}");
            }
        }
    }

    #[test]
    fn both_sizes_keep_student_features_without_portrait_background() {
        for leader in [false, true] {
            for (idx, n) in [(0, 16), (1, 10), (2, 6), (3, 8), (4, 5), (6, 5), (7, 4)] {
                let mut variants = std::collections::HashSet::new();
                for v in 0..n {
                    let mut parts = [0; 8];
                    parts[idx] = v;
                    let mut img = Image::blank(36, 36);
                    img.location(18, 30, 0, 5);
                    portraits::head(&mut img, parts, leader, false);
                    assert_eq!(img.rgba[3], 0);
                    assert_eq!(img.rgba[(35 * 36 + 18) * 4 + 3], 0);
                    assert!(
                        variants.insert(img.rgba),
                        "leader {leader}, part {idx}, variant {v}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "art/armory_tests.rs"]
mod armory_tests;
