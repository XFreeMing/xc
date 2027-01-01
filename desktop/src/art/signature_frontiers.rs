//! The six founding captains, space, science and engineering.
use super::*;

#[path = "signature_heroes.rs"]
mod heroes;

pub(super) fn draw(c: &mut Image, role: u8, t: f32) {
    match role {
        0..=7 => heroes::draw(c, role, t),
        8 => science::collision(c, t),
        9 => science::fractal(c, t),
        10 => science::storm(c, t),
        11 => science::citadel(c, t),
        12 => science::network(c, t),
        13 => science::chip(c, t),
        14 => science::bridge(c, t),
        15 => science::heliostat(c, t),
        _ => unreachable!(),
    }
}

#[path = "signature_science.rs"]
mod science;
