//! Flying companions. All coordinates below are relative to the eyes,
//! so ears, tails and wing tips can move independently of the flight path.
use super::*;
#[path = "beasts.rs"]
mod beasts;
#[path = "evolution.rs"]
mod evolution;

const WHITE: Color = 0xfffef7;
const PUPIL: Color = 0x211738;
const BLUSH: Color = 0xff7995;
const GOLD: Color = 0xffcf35;

// Contour, shadow, coat, reflected light and the signature accent.
type Coat = [Color; 5];
const COATS: [Coat; 8] = [
    [0x492968, 0x8d4bcd, 0xd797ff, 0xffd4f8, 0x58efbf],
    [0x54234a, 0xe592bd, 0xffecf5, 0xffffff, 0xff5080],
    [0x743024, 0xef831d, 0xffd834, 0xfffda9, 0x4fc6ff],
    [0x11374a, 0x089677, 0x47efa3, 0xe4ffad, 0xffbe28],
    [0x47306a, 0xaaa4ed, 0xf7f4ff, 0xffffff, 0xff8bb9],
    [0x672345, 0xe34783, 0xff92aa, 0xffddda, 0xffcd37],
    [0x152e6c, 0x197cdb, 0x50dbff, 0xbdfffc, 0x62fff4],
    [0x302061, 0x6846d9, 0xbd87ff, 0xffcfff, 0xff5dfa],
];

fn wings(c: &mut Image, id: u8, p: Coat, phase: f32) {
    let [ink, shade, coat, lit, gift] = p;
    let lift = round(phase.sin() * 2.);
    for side in [-1, 1] {
        if id == 8 {
            // Butterfly wings fold horizontally. The lower eyespots lag one beat.
            let dx = side * (6 + lift);
            let dy = round((phase - 0.84).sin());
            c.oval(dx, -3, 3, 4, ink);
            c.oval(dx, -3, 2, 3, shade);
            c.oval(dx + side, -4, 1, 2, gift);
            c.rect(dx + side, -5, 1, 1, WHITE);
            c.oval(dx, 2 + dy, 3, 3, ink);
            c.oval(dx, 2 + dy, 2, 2, coat);
            c.rect(dx, 1 + dy, 2, 2, gift);
            c.rect(dx, 1 + dy, 1, 1, WHITE);
            c.line(0, -2, 3 * side, -7, 1, ink);
            c.rect(3 * side, -7, 1, 2, GOLD);
        } else {
            let f = if id == 4 { coat } else { WHITE };
            for j in 0..=5 {
                let x = side * (4 + j);
                let y = 2 - (j * (3 + lift) + 2) / 5;
                let h = [4, 4, 4, 3, 2, 1][j as usize];
                c.rect(x, y - 1, 1, h + 2, ink);
                c.rect(x, y, 1, h, if j == 2 || j == 4 { lit } else { f });
                if h > 2 {
                    c.rect(x, y + h - 1, 1, 1, shade);
                }
            }
        }
    }
}

fn tail(c: &mut Image, id: u8, p: Coat, t: f32) {
    let [ink, shade, coat, lit, _] = p;
    let swish = round(t.sin() * 1.4);
    match id {
        2 => {
            c.oval(-6, 3 + swish, 4, 3, ink);
            c.oval(-6, 3 + swish, 3, 2, coat);
            for j in 0..4 {
                c.rect(-10 + j, swish - 1 + j, 1, 4, ink);
                c.rect(-10 + j, swish + j, 1, 3, if j < 2 { shade } else { lit });
            }
        }
        6 => {
            for (dx, w, color) in [(-1, 3, ink), (0, 1, coat)] {
                c.line(-4 + dx, 4 + dx, -8 + dx, 4 + dx, w, color);
                c.line(-8 + dx, 4 + dx, -9 + dx, swish + dx, w, color);
                c.line(-9 + dx, swish + dx, -8 + dx, swish - 1 + dx, w, color);
            }
            c.rect(-8, swish - 1, 1, 1, WHITE);
        }
        7 => {
            for s in [-1, 1] {
                c.line(-5, 1, -9, swish + 3 * s, 3, ink);
                c.line(-5, 1, -9, swish + 3 * s, 2, shade);
                c.rect(-9, swish + 3 * s, 2, 1, lit);
            }
            c.rect(-6, 1, 3, 3, coat);
            // A pair of droplets rise and separate above the blowhole.
            let rise = (t * 0.68).rem_euclid(1.);
            for s in [-1, 1] {
                let x = s * round(rise * 3.);
                let y = -5 - round(3. * (rise * 2.3).sin());
                c.rect(x, y, 1, 2, lit);
                c.rect(x, y, 1, 1, WHITE);
            }
        }
        _ => {}
    }
}

fn ears(c: &mut Image, id: u8, p: Coat, t: f32) {
    let [ink, shade, coat, lit, gift] = p;
    for s in [-1, 1] {
        let twitch = round(0.65 * (t + s as f32).sin());
        if id == 5 {
            for i in 0..6 {
                let x = 2 * s + (s + twitch) * i / 4;
                let y = -4 - i;
                c.rect(x - 2, y, 5, 1, ink);
                c.rect(x - 1, y, 3, 1, coat);
                if i < 4 {
                    c.rect(x, y, 1, 1, gift);
                }
            }
            c.rect(2 * s + (s + twitch) * 5 / 4 - 1, -10, 3, 1, ink);
        } else {
            let h = if id == 2 { 5 } else { 4 };
            for i in 0..h {
                let x = (4 - i / 2) * s + twitch * (h - i) / h;
                let y = -h - 2 + i;
                c.rect(x - 1 - i / 2, y, 3 + 2 * (i / 2), 1, ink);
                c.rect(
                    x - i / 2,
                    y,
                    1 + 2 * (i / 2),
                    1,
                    if i == 0 { shade } else { coat },
                );
                if i >= 2 {
                    c.rect(x, y, 1, 1, if id == 2 { gift } else { lit });
                }
            }
        }
    }
}

fn star(c: &mut Image, p: Coat) {
    let [ink, shade, coat, lit, _] = p;
    for (j, r) in [0, 1, 1, 2, 2, 3, 7, 7, 6, 5, 4, 4, 4, 5, 5]
        .into_iter()
        .enumerate()
    {
        let y = j as i32 - 8;
        c.rect(-r - 1, y, 2 * r + 3, 1, ink);
        c.rect(-r, y, 2 * r + 1, 1, if y > 4 { shade } else { coat });
        if y < 0 {
            c.rect(-r, y, 1, 1, lit);
        }
    }
    for j in 0..3 {
        c.rect(-j, 4 + j, j * 2 + 1, 1, ink);
    }
    for s in [-1, 1] {
        c.rect(4 * s - 1, 7, 3, 1, ink);
    }
    c.rect(-1, -4, 2, 2, WHITE);
}

fn sprite(c: &mut Image, id: u8, p: Coat, t: f32) {
    let [ink, shade, coat, lit, gift] = p;
    let phase = 8.5 * t;
    let lift = round(phase.sin());
    if matches!(id, 1 | 4 | 5 | 8) {
        wings(c, id, p, phase);
    }
    if matches!(id, 2 | 6 | 7) {
        tail(c, id, p, 4.8 * t);
    }
    if matches!(id, 2 | 5 | 6) {
        ears(c, id, p, 4.9 * t);
    }

    if id == 3 {
        star(c, p);
    } else {
        if id == 1 {
            for (x, y) in [(0, -5), (-4, -3), (4, -3), (-4, 1), (4, 1)] {
                c.oval(x, y, 3, 3, ink);
                c.oval(x, y, 2, 2, shade);
                c.rect(x - 1, y - 1, 3, 2, coat);
                c.rect(x - 1, y - 1, 2, 1, lit);
            }
        } else if id == 4 {
            for s in [-1, 1] {
                c.line(0, -3, 3 * s, -6 - lift, 2, ink);
                c.line(0, -3, 3 * s, -6 - lift, 1, coat);
            }
        }
        // Tiny feet, a bell or a flipper, always behind the face.
        if id != 7 {
            for s in [-1, 1] {
                c.oval(2 * s, 4, 1, 2, ink);
                c.rect(2 * s, 4, 1, 2, if id == 4 { gift } else { lit });
            }
        }
        let w = match id {
            7 => 6,
            1 | 8 => 4,
            _ => 5,
        };
        c.oval(0, 0, w + 1, 5, ink);
        c.oval(0, 0, w, 4, if id == 1 { lit } else { coat });
        c.rect(-2, -4, 5, 1, lit);
        if matches!(id, 2 | 4 | 5 | 6 | 7) {
            c.rect(-3, 2, 7, 2, WHITE);
            c.rect(-2, 4, 5, 1, lit);
        }
        match id {
            1 => {
                c.line(0, -6, -2, -8, 2, gift);
                c.rect(0, -6, 3, 1, gift);
                c.rect(-1, -5, 3, 2, GOLD);
                c.rect(0, -5, 1, 1, WHITE);
            }
            2 => {
                c.rect(-1, -3, 3, 1, gift);
                c.rect(0, -2, 1, 1, gift);
                c.rect(-1, 4, 3, 1, BLUSH);
                c.rect(0, 5, 1, 1, GOLD);
            }
            4 => {
                c.rect(-1, -4, 3, 1, gift);
            }
            5 => {
                c.rect(-1, -4, 2, 2, GOLD);
                c.rect(0, -4, 1, 1, WHITE);
            }
            6 => {
                c.rect(2, -4, 5, 2, shade);
                c.rect(4, -4, 1, 2, gift);
                for s in [-1, 1] {
                    c.line(4 * s, 2, 6 * s, 3, 1, ink);
                }
            }
            7 => {
                c.line(-4, 2, -6, 4 + lift, 2, ink);
                c.line(-4, 2, -6, 4 + lift, 1, shade);
                c.rect(-3, -3, 2, 1, WHITE);
            }
            8 => {
                c.rect(-2, -4, 5, 2, shade);
                c.rect(0, -4, 1, 2, GOLD);
            }
            _ => {}
        }
    }
    // Bright catchlights and blushing cheeks read at a one-pixel scale.
    let blink = t.rem_euclid(3.25) > 3.10;
    for s in [-1, 1] {
        let x = if s < 0 { -3 } else { 2 };
        if blink {
            c.rect(x, 0, 2, 1, PUPIL);
        } else {
            c.rect(x, -1, 2, 3, PUPIL);
            c.rect(x, -1, 1, 1, WHITE);
            c.rect(x + 1, 1, 1, 1, 0x594575);
        }
        c.rect(if s < 0 { -4 } else { 3 }, 2, 2, 1, BLUSH);
    }
    if id == 4 {
        c.rect(-1, 1, 3, 1, gift);
        c.rect(0, 2, 1, 1, 0xe66b2f);
    } else {
        c.rect(0, 1, 1, 1, PUPIL);
        if matches!(id, 2 | 6) {
            c.rect(-1, 2, 1, 1, ink);
            c.rect(1, 2, 1, 1, ink);
        }
    }
}

pub(super) fn icon(id: u8) -> Vec<u8> {
    portrait(id, 0.42)
}

pub(super) fn livery(id: u8, stage: u8) -> [Color; 5] {
    evolution::livery(id, stage)
}

pub(super) fn portrait(form: u8, t: f32) -> Vec<u8> {
    let mut c = Image::blank(40, 40);
    let Some((id, stage)) = species(form) else {
        return c.rgba;
    };
    if id <= 8 {
        if stage == 1 {
            c.location(19, 21 + round(1.7 * (3.1 * t).sin()), 0, 8);
        } else {
            c.location(19, 19 + i32::from((3.1 * t).sin() > 0.), 0, 8);
        }
        evolution::fairy(&mut c, id, stage, t);
    } else {
        c.location(20, 20, 0, 5);
        beasts::paint(&mut c, id, stage, t);
    }
    c.rgba
}

/// Draw exactly once, on the far or near half of the orbit. The far path runs
/// behind the crown. The near path stays outside the portrait's lower corners.
pub(super) fn draw(
    c: &mut Image,
    form: u8,
    (x, y): (i32, i32),
    team: usize,
    t: f32,
    display: bool,
    front: bool,
) {
    let Some((id, stage)) = species(form) else {
        return;
    };
    if id >= 9 {
        if display {
            if !front {
                return;
            }
            let drift = round(0.5 + 0.5 * (1.5 * t).sin());
            c.location(x + 26 + drift, y - 42 + round(2. * (t * 2.5).sin()), 1, 4);
        } else {
            if front {
                return;
            }
            let side = if team == 0 { -1 } else { 1 };
            c.location(
                x + side * (32 + round((t * 1.8).cos())),
                y - 51 + round(3. * (t * 2.6).sin()),
                team,
                4,
            );
        }
        beasts::paint(c, id, stage, t);
        c.reset();
        return;
    }
    let p = livery(id, stage);
    let angle = t * 1.18 - 0.93;
    let t = t + 0.17 * (id - 1) as f32;
    let (dx, dy, side) = if display {
        let (s, h) = angle.sin_cos();
        // Spend most of each orbit to either side of the wide headpieces.
        let lateral = if s < 0. {
            h.signum() * (1. - (1. - h.abs()).powi(3))
        } else {
            h
        };
        if front != (s >= 0. || lateral.abs() > 0.86) {
            return;
        }
        // Widen the lower arc below the chin, including room for rabbit ears.
        let arc = if s >= 0. { 20. * s * (2. - s) } else { 18. * s };
        (
            round(26. * lateral) + 1,
            -28 + round(arc + 0.8 * (t * 4.).sin()),
            usize::from(h > 0.),
        )
    } else {
        if front {
            return;
        }
        let side = if team == 0 { -1 } else { 1 };
        (
            side * (29 + round(1.8 * (t * 1.8).cos())),
            -46 + round(3. * (t * 2.4).sin()),
            team,
        )
    };
    // Evolved plumes use two extra pixels above and below. Round their orbit
    // off under the chin rather than resampling the small eye highlights.
    let dy = if display && stage > 1 && front && dy >= -23 {
        let k = (((dx.abs() - 18) as f32) / 7.).clamp(0., 1.);
        round(-9. + (dy + 9) as f32 * k)
    } else {
        dy
    };
    c.location(x + dx, y + dy, side, 5);
    if display {
        let a = (t * 1.3).rem_euclid(1.);
        let x = -8 + round(a * 4.);
        let y = 5 + round(4. * a);
        c.rect(x - 1, y, 3, 1, p[4]);
        c.rect(x, y - 1, 1, 3, p[4]);
        c.rect(x, y, 1, 1, WHITE);
    }
    evolution::fairy(c, id, stage, t);
    c.reset();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_companions_have_animated_transparent_portraits() {
        let mut icons = std::collections::HashSet::new();
        for id in 1..=36 {
            assert!(icons.insert(icon(id)));
            assert_ne!(portrait(id, 0.), portrait(id, 0.45));
            for frame in 0..96 {
                let pix = portrait(id, frame as f32 / 16.);
                assert_eq!(pix.len(), 40 * 40 * 4);
                assert!(pix.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
                for (i, p) in pix.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 40, 0 | 39) || matches!(i / 40, 0 | 39) {
                        assert_eq!(p[3], 0, "companion {id}, frame {frame}, edge pixel {i}");
                    }
                }
            }
        }
        for id in [0, 37, 255] {
            assert!(icon(id).iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn companion_orbits_leave_the_face_and_outer_border_clear() {
        for id in 1..=36 {
            for step in 0..96 {
                let t = step as f32 / 16.;
                let mut c = Image::blank(80, 64);
                draw(&mut c, id, (38, 60), 0, t, true, true);
                for y in 22..40 {
                    for x in 28..49 {
                        assert_eq!(
                            c.sample(x, y),
                            0,
                            "pet {id} at {t}, covering face at {x},{y}"
                        );
                    }
                }
                let near = c.rgba.iter().any(|&v| v != 0);
                if !near {
                    draw(&mut c, id, (38, 60), 0, t, true, false);
                    assert!(c.rgba.iter().any(|&v| v != 0));
                }
                for y in 0..64 {
                    for x in [0, 79] {
                        assert_eq!(c.sample(x, y), 0, "pet {id} hit edge");
                    }
                }
                for x in 0..80 {
                    for y in [0, 63] {
                        assert_eq!(c.sample(x, y), 0, "pet {id} hit edge");
                    }
                }
            }
        }
    }

    #[test]
    fn battle_companions_stay_behind_their_own_captain() {
        for team in 0..2 {
            for id in 0..=37 {
                for step in 0..48 {
                    let t = step as f32 / 8.;
                    let mut c = Image::blank(120, 80);
                    draw(&mut c, id, (60, 70), team, t, false, true);
                    assert!(c.rgba.iter().all(|&v| v == 0));
                    draw(&mut c, id, (60, 70), team, t, false, false);
                    assert_eq!(c.rgba.iter().any(|&v| v != 0), (1..=36).contains(&id));
                    for (i, p) in c.rgba.as_chunks::<4>().0.iter().enumerate() {
                        if p[3] != 0 {
                            assert!(
                                if team == 0 {
                                    i % 120 < 46
                                } else {
                                    i % 120 > 73
                                },
                                "pet {id} at {t} x={} team {team}",
                                i % 120
                            );
                        }
                    }
                }
            }
        }
    }
}
