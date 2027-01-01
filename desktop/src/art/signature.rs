//! On ordinary answers the chosen captain casts their own move in the sky.
//! The weapon still owns the foreground, and both casts share one hit clock.
use super::*;

#[path = "signature_civic.rs"]
mod civic;
#[path = "signature_culture.rs"]
mod culture;
#[path = "signature_frontiers.rs"]
mod frontiers;
#[path = "signature_life.rs"]
mod life;
#[path = "signature_stage.rs"]
mod stage;

const BLUE: Color = 0x316ae8;
const JADE: Color = 0x148e83;
const RED: Color = 0xce2647;
const BRONZE: Color = 0xab4d21;
const SNOW: Color = 0xffffff;
const SKY: Pt = (236, 32);

#[path = "atmosphere.rs"]
mod atmosphere;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    atmosphere::draw(c, role, t);
}

fn paint(c: &mut Image, role: u8, t: f32) {
    if !(0.0..0.88).contains(&t) {
        return;
    }
    match role {
        0..=15 => frontiers::draw(c, role, t),
        16..=30 => life::draw(c, role, t),
        31..=36 => stage::draw(c, role, t),
        37..=42 => civic::draw(c, role, t),
        43..=47 => culture::draw(c, role, t),
        // A newly registered role can cast immediately, even before a
        // dedicated ordinary attack has been drawn.
        _ => {
            let col = gear::iridescent(role, TINT[crate::armory::role_element(role)]);
            let n = 5 + role % 5;
            let phase = role as f32 * 2.4 + t * 5.;
            let at = |i: u8| {
                let a = phase + i as f32 * TAU / n as f32;
                (SKY.0 + round(78. * a.cos()), SKY.1 + round(21. * a.sin()))
            };
            for i in 0..n {
                ray(c, at(i), at(i + 2), 1, col);
                star(c, at(i), 6, LIGHT);
            }
            orb(c, SKY, 12, col);
            star(c, SKY, 8, GOLD);
        }
    }
}

fn path(c: &mut Image, pts: &[Pt], w: i32, col: Color) {
    for pair in pts.windows(2) {
        line(c, pair[0], pair[1], w, col);
    }
}

/// Palette facets share their edges without dark outlines between plates.
pub(in crate::art::units) fn facet(c: &mut Image, pts: &[Pt], color: Color) {
    if pts.len() < 3 {
        return;
    }
    let mut cuts = [0; 64];
    let mut low = pts[0].1;
    let mut high = low;
    for &(_, v) in pts {
        low = low.min(v);
        high = high.max(v);
    }
    for row in low..high {
        let mut n = 0;
        let mut prev = *pts.last().unwrap();
        for &(u, v) in pts {
            let (a, b) = prev;
            if (v > row) != (b > row) {
                cuts[n] = u + (a - u) * (row - v) / (b - v);
                n += 1;
            }
            prev = (u, v);
        }
        cuts[..n].sort_unstable();
        for &[first, last] in cuts[..n].as_chunks::<2>().0 {
            c.rect(first, row, last - first + 1, 1, color);
        }
    }
}

/// Points run from the thick end to the vanishing tip.
fn ribbon(c: &mut Image, pts: &[Pt], width: i32, tint: Color) {
    if pts.len() < 2 {
        return;
    }
    let steps = (pts.len() - 1) as f32;
    for (i, pair) in pts.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let len = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for d in 0..=len {
            let t = d as f32 / len as f32;
            let p = lerp(a, b, t);
            let w = round(width as f32 * (1. - (i as f32 + t) / steps)).max(1);
            c.rect(p.0 - w / 2, p.1 - w / 2, w, w, tint);
        }
    }
}

fn stroke(c: &mut Image, route: impl Fn(f32) -> Pt, w: i32, col: Color) {
    let mut prev = route(0.);
    for i in 1..=48 {
        let p = route(i as f32 / 48.);
        line(c, prev, p, w, col);
        prev = p;
    }
}

fn disc(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    c.oval(x, y, r + 2, r + 2, DARK);
    c.oval(x, y, r, r, col);
}

fn gleam(c: &mut Image, at: Pt, r: i32) {
    star(c, at, r + 2, BRONZE);
    star(c, at, r + 1, GOLD);
    star(c, at, r - 1, SNOW);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory::{ROLES, preview_phase};
    use std::collections::HashSet;

    #[test]
    fn every_signature_has_a_distinct_moving_sky_with_the_same_weapon() {
        let mut squad = Squad {
            lineup: [[Some([0; 8]); 4]; 2],
            styles: [[[0; 3]; 4]; 2],
            kits: [[Loadout::new(0, 0); 4]; 2],
        };
        for team in 0..2 {
            let mut skies = HashSet::new();
            for id in 0..ROLES.len() as u8 {
                squad.kits[team][0].role = id;
                let sky = |u| {
                    let cue = Some(Cue::Volley {
                        team,
                        level: 0,
                        combo: 0,
                        u,
                    });
                    let frame =
                        armed_scene(0., &Default::default(), &Default::default(), &squad, cue);
                    frame[..480 * 48 * 4].to_vec()
                };
                let still = sky(preview_phase(0));
                assert_ne!(still, sky(0.26), "static role {id}");
                assert!(
                    skies.insert(still),
                    "duplicate signature {id} on team {team}"
                );
                assert_eq!(sky(0.), sky(1.));
            }
        }
    }

    #[test]
    fn signature_layers_animate_and_mirror_without_the_avatars_or_weapons() {
        for id in 0..ROLES.len() as u8 {
            let layer = |side, t| {
                let mut c = Image::blank(480, 132);
                c.location(480 * side as i32, 0, side, 5);
                draw(&mut c, id, t);
                c.rgba
            };
            let a = layer(0, preview_phase(0));
            assert!(
                a.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).count() > 150,
                "missing skill {id}"
            );
            assert_ne!(a, layer(0, 0.27), "no motion {id}");
            let b = layer(1, preview_phase(0));
            let left = a.as_chunks::<{ 480 * 4 }>().0;
            let right = b.as_chunks::<{ 480 * 4 }>().0;
            for (row, other) in left.iter().zip(right) {
                assert!(
                    row.as_chunks::<4>()
                        .0
                        .iter()
                        .eq(other.as_chunks::<4>().0.iter().rev()),
                    "wrong direction {id}"
                );
            }
        }
    }
}
