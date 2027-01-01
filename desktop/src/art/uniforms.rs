//! Profession-specific equipment. All layers use the same grip and chin,
//! from the avatar in a card through to the two mirrored ranks in battle.
use super::*;
use crate::armory::{Cut::*, Set, outfit};
#[path = "looks_culture.rs"]
mod culture;
#[path = "looks_frontiers.rs"]
mod frontiers;
#[path = "looks_life.rs"]
mod life;
const INK: Color = 0x1c122d;
const GOLD: Color = 0xffc447;
const STEEL: Color = 0x637da4;
const BRASS: Color = 0xab5729;
const LIGHT: Color = 0xfffee5;
const WHITE: Color = 0xffffff;
const ICE: Color = 0xadeaff;
type Pt = (i32, i32);

fn line(c: &mut Image, a: Pt, b: Pt, w: i32, col: Color) {
    c.line(a.0 - w / 2, a.1 - w / 2, b.0 - w / 2, b.1 - w / 2, w, col);
}
fn path(c: &mut Image, p: &[Pt], w: i32, col: Color) {
    for ab in p.windows(2) {
        line(c, ab[0], ab[1], w, col);
    }
}
fn poly(c: &mut Image, p: &[Pt], col: Color) {
    volley::signature::facet(c, p, col);
    path(c, p, 1, col);
    if let (Some(&a), Some(&b)) = (p.first(), p.last()) {
        line(c, a, b, 1, col);
    }
}
fn ring(c: &mut Image, (x, y): Pt, rx: i32, ry: i32, col: Color) {
    let mut last = (x + rx, y);
    for i in 1..=48 {
        let a = std::f32::consts::TAU * i as f32 / 48.;
        let p = (
            x + round(rx as f32 * a.cos()),
            y + round(ry as f32 * a.sin()),
        );
        line(c, last, p, 1, col);
        last = p;
    }
}
fn gem(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    for j in -r..=r {
        let w = r - j.abs();
        c.rect(x - w, y + j, w * 2 + 1, 1, INK);
        if w > 0 {
            c.rect(
                x - w + 1,
                y + j,
                w * 2 - 1,
                1,
                if j > 0 { mix(col, INK, 114) } else { col },
            );
        }
        if w > 1 {
            c.rect(x - w + 1, y + j, w - 1, 1, mix(col, WHITE, 94));
        }
    }
    c.rect(x, y - r / 2, 1, 1, WHITE);
}
fn star(c: &mut Image, (x, y): Pt, r: i32, col: Color) {
    c.rect(x - r, y, r * 2 + 1, 1, col);
    c.rect(x, y - r, 1, r * 2 + 1, col);
    if r >= 3 {
        c.rect(x - 1, y - 1, 3, 3, col);
    }
    c.rect(x, y, 1, 1, WHITE);
}

pub(super) fn weapon(c: &mut Image, id: u8) {
    let s = outfit(id);
    match id {
        0..=15 => frontiers::weapon(c, id, &s),
        16..=31 => life::weapon(c, id, &s),
        _ => culture::weapon(c, id, &s),
    }
}

/// Draw the legs below the moving waist. The support foot is planted
/// while its opposite steps forward with the fighter's lunge.
fn boots(c: &mut Image, s: &Set, rig: acting::Rig) {
    let [dark, base, lit, trim, shine] = s.colors;
    let heavy = matches!(s.cut, Armor | Suit);
    let slim = matches!(s.cut, Robe | Skirt);
    for (d, (x, y)) in [-1, 1].into_iter().zip(rig.feet) {
        let hip = rig.hip(d);
        let ankle = (x, y - 4);
        let bent = ((y - rig.bob).abs() + 1) / 2;
        let knee = acting::joint(hip, ankle, -1);
        let leg = [hip, knee, ankle];
        path(c, &leg, if heavy { 7 } else { 6 }, INK);
        path(c, &leg, if heavy { 5 } else { 4 }, dark);
        path(
            c,
            &leg.map(|(u, v)| (u + d, v)),
            if slim { 1 } else { 3 },
            base,
        );
        if heavy || bent > 1 {
            c.rect(knee.0 - 3, knee.1 - 2, 7, 4, INK);
            c.rect(knee.0 - 2, knee.1 - 1, 5, 2, base);
            c.rect(knee.0 - 1, knee.1 - 1, 4, 1, lit);
        }
        let w = if heavy { 4 } else { 3 };
        let toe = x + if d > 0 { 2 } else { 0 };
        let flex = if y < 0 && x > 5 { -1 } else { 0 };
        c.rect(x - w, y - 6, w * 2 + 1, 6, INK);
        c.rect(toe - w - 1, y - 4 + flex, w * 2 + 3, 4, INK);
        c.rect(x - w + 1, y - 5, 2 * w - 1, 4, dark);
        c.rect(toe - w, y - 3 + flex, w * 2 + 1, 2, base);
        c.rect(toe, y - 3 + flex, w, 1, lit);
        c.rect(x - w + 1, y - 6, w * 2 - 1, 2, trim);
        c.rect(x - 1, y - 6, 3, 1, shine);
    }
}

fn jacket(c: &mut Image, s: &Set, team: Color) {
    let [dark, base, lit, trim, shine] = s.colors;
    // Patterns are cut in halves so that piping follows the actual hem.
    let (shoulder, waist, flare, hem) = match s.cut {
        Armor => (9, 6, 9, -7),
        Coat => (7, 6, 12, -3),
        Robe => (7, 6, 13, -2),
        Jacket => (8, 6, 8, -9),
        Suit => (9, 7, 8, -9),
        Skirt => (6, 5, 13, -6),
        Tunic => (7, 5, 9, -6),
        Vest => (7, 6, 7, -9),
    };
    for d in [-1, 1] {
        let pt = |a, b| (a * d, b);
        let a = pt(shoulder, -20);
        let b = pt(waist, -12);
        let h = pt(flare, hem);
        let v = pt(if matches!(s.cut, Coat | Tunic) { 4 } else { 0 }, hem);
        poly(c, &[(0, -23), pt(4, -23), a, b, h, v, (0, -12)], dark);
        path(c, &[(0, -23), pt(4, -23), a, b, h, v], 2, INK);
        poly(
            c,
            &[
                (0, -22),
                pt(3, -22),
                pt(shoulder - 1, -20),
                pt(waist - 1, -13),
                (0, -11),
            ],
            base,
        );
        poly(
            c,
            &[
                pt(3, -21),
                pt(shoulder - 2, -20),
                pt(waist - 1, -16),
                pt(2, -16),
            ],
            if d > 0 { lit } else { mix(base, lit, 85) },
        );
        match s.cut {
            Coat | Tunic | Robe | Skirt => {
                let l = if matches!(s.cut, Coat | Tunic) { 4 } else { 1 };
                poly(
                    c,
                    &[
                        pt(3, -11),
                        pt(waist - 1, -11),
                        pt(flare - 2, hem - 1),
                        pt(l, hem - 1),
                    ],
                    base,
                );
                line(c, pt(4, -11), pt(l, hem - 1), 1, lit);
                line(c, pt(l, hem - 2), pt(flare - 2, hem - 2), 1, trim);
                if matches!(s.cut, Robe | Skirt) {
                    line(c, pt(3, -9), pt(8, hem - 1), 1, dark);
                }
                path(c, &[pt(4, -22), pt(3, -18), (0, -14)], 2, trim);
                path(c, &[pt(2, -22), (0, -16)], 1, shine);
            }
            Armor | Suit => {
                for y in [-18, -15] {
                    path(c, &[pt(6, y - 1), pt(3, y + 1), (0, y + 1)], 2, dark);
                    line(c, pt(6, y - 2), pt(3, y), 1, lit);
                }
                poly(c, &[pt(4, -12), pt(7, -12), pt(9, -8), pt(5, -8)], base);
                line(c, pt(6, -11), pt(8, -9), 1, lit);
            }
            _ => {
                line(c, pt(5, -19), pt(4, -14), 2, dark);
                line(c, pt(4, -18), pt(3, -14), 1, trim);
                c.rect(-1, -20, 2, 9, dark);
                c.rect(0, -18, 1, 6, shine);
            }
        }
        let bulk = match s.cut {
            Armor | Suit => 5,
            Vest | Skirt => 3,
            _ => 4,
        };
        let cap = pt(9, -19);
        if matches!(s.cut, Armor | Suit | Robe | Coat) {
            c.oval(cap.0, cap.1, bulk + 1, 4, INK);
            c.oval(cap.0, cap.1, bulk, 3, base);
            c.rect(cap.0 - bulk + 1, -21, 2 * bulk - 1, 2, lit);
            c.rect(cap.0 - bulk, -18, 2 * bulk, 1, trim);
            c.rect(cap.0, -22, 2, 1, shine);
        } else {
            c.rect(cap.0 - 2, -21, 5, 1, lit);
        }
    }
    c.rect(-7, -13, 15, 4, INK);
    c.rect(-6, -12, 13, 2, dark);
    c.rect(-6, -12, 13, 1, trim);
    c.rect(-2, -13, 5, 4, trim);
    c.rect(-1, -12, 3, 2, base);
    c.rect(-1, -13, 2, 1, shine);
    path(c, &[(-6, -22), (0, -20), (6, -22)], 3, dark);
    path(c, &[(-6, -22), (0, -20), (6, -22)], 2, team);
}

/// The shoulder sits behind the fitted coat. Only the forearm, cuff and
/// glove cross in front, leaving the shoulder ornament and chest readable.
fn sleeve(c: &mut Image, s: &Set, side: i32, hand: Pt, skin: Color, front: bool) {
    let [dark, base, lit, trim, shine] = s.colors;
    let shoulder = acting::shoulder(side);
    let elbow = acting::joint(shoulder, hand, side);
    let armored = matches!(s.cut, Armor | Suit | Robe | Coat);
    let w = if armored { 5 } else { 4 };
    if !front {
        let arm = [shoulder, elbow, hand];
        path(c, &arm, w + 2, INK);
        path(c, &arm, w, dark);
        line(c, shoulder, elbow, w - 2, base);
        return;
    }
    let (ex, ey) = elbow;
    let (hx, hy) = hand;
    let sleeve = if matches!(s.cut, Vest) { skin } else { base };
    line(c, elbow, hand, w + 2, INK);
    line(c, elbow, hand, w, dark);
    line(c, elbow, hand, w - 2, sleeve);
    line(c, (ex, ey - 1), (hx, hy - 1), 1, lit);
    let cuff = (hx + (ex - hx) / 2, hy + (ey - hy) / 2);
    c.oval(cuff.0, cuff.1, 2, 2, dark);
    c.rect(cuff.0 - 2, cuff.1 - 1, 5, 2, trim);
    c.rect(cuff.0 - 1, cuff.1 - 1, 2, 1, shine);
    c.oval(hx, hy, 3, 3, INK);
    c.oval(
        hx,
        hy,
        2,
        2,
        if matches!(s.cut, Skirt | Jacket | Vest | Robe) {
            skin
        } else {
            lit
        },
    );
}

pub(super) fn draw(c: &mut Image, id: u8, p: &[Color; 14], t: f32, rig: acting::Rig, flash: bool) {
    let mut suit = outfit(id);
    if flash {
        suit.colors = suit.colors.map(|col| mix(col, 0xfff2b6, 155));
    }
    let (x, y, side, k) = (c.x, c.y, usize::from(c.flip), c.fifths);
    let tx = |v: i32| x + if side == 1 { -1 } else { 1 } * ((v * k + 2).div_euclid(5));
    let ty = |v: i32| y + (v * k + 2).div_euclid(5);
    let (sx, sy) = (tx(rig.lean), ty(rig.bob));
    // Heavy packs trail the shoulder by a fraction of its lean.
    c.location(tx(rig.lean * 3 / 4), sy, side, k);
    match id {
        0..=15 => frontiers::back(c, id, &suit, t),
        16..=31 => life::back(c, id, &suit, t),
        _ => culture::back(c, id, &suit, t),
    }
    c.location(x, y, side, k);
    boots(c, &suit, rig);
    c.location(sx, sy, side, k);
    sleeve(c, &suit, -1, rig.off, p[13], false);
    sleeve(c, &suit, 1, rig.hand, p[13], false);
    jacket(c, &suit, p[4]);
    match id {
        0..=15 => frontiers::front(c, id, &suit, t),
        16..=31 => life::front(c, id, &suit, t),
        _ => culture::front(c, id, &suit, t),
    }
    sleeve(c, &suit, -1, rig.off, p[13], true);
    c.location(
        tx(rig.lean + rig.off.0 + 10),
        ty(rig.bob + rig.off.1 + 12),
        side,
        k,
    );
    match id {
        0..=15 => frontiers::offhand(c, id, &suit, t),
        16..=31 => life::offhand(c, id, &suit, t),
        _ => culture::offhand(c, id, &suit, t),
    }
    c.location(sx, sy, side, k);
    sleeve(c, &suit, 1, rig.hand, p[13], true);
    c.location(x, y, side, k);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory::{ROLES, signature_weapon, weapon as spec};
    use std::collections::HashSet;

    #[test]
    fn all_professions_have_distinct_clothes_without_heads_or_weapons() {
        let mut outfits = HashSet::new();
        let mut gear = HashSet::new();
        for scale in [4, 5] {
            let mut silhouettes = HashSet::new();
            for id in 0..ROLES.len() as u8 {
                let set = outfit(id);
                if scale == 5 {
                    assert!(outfits.insert(set.costume));
                    let item = signature_weapon(id);
                    assert!(gear.insert(item));
                    assert_eq!(spec(item).name, set.name);
                    assert!(Loadout::new(item, id).matching_set());
                    assert!(!Loadout::new(item, (id + 1) % ROLES.len() as u8).matching_set());
                }
                let mut layer = Image::blank(72, 64);
                layer.location(33, 60, 0, scale);
                draw(
                    &mut layer,
                    id,
                    &PALETTES[0],
                    0.5,
                    acting::rig(id, 0., Pose::default()),
                    false,
                );
                let shape: Vec<_> = layer.rgba.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
                assert!(
                    silhouettes.insert(shape),
                    "same outline for {id} at scale {scale}"
                );
                let card = role_figure(id);
                assert_eq!(card.len(), 72 * 64 * 4);
                for (i, px) in card.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 72, 0 | 71) || matches!(i / 72, 0 | 63) {
                        assert_eq!(px[3], 0, "role {id} clipped at {},{}", i % 72, i / 72);
                    }
                }
            }
        }
    }
}
