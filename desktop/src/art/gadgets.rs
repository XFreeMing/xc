//! Modular toy launchers, optical tools and school supplies. Origin and
//! dimensions match the hand-drawn blades so every prop can be rotated freely.
use super::*;
use crate::armory::Pattern::*;

fn crystal(c: &mut Image, x: i32, y: i32, r: i32, col: Color) {
    for i in -r..=r {
        let w = r - i.abs();
        c.rect(x - w, y + i, w * 2 + 1, 1, mix(col, INK, 125));
        c.rect(x - w + 1, y + i, w * 2, 1, col);
        c.rect(x, y + i, w, 1, mix(col, LIGHT, 116));
    }
    c.rect(x - 1, y - r + 2, 2, r - 1, LIGHT);
}

fn fin(c: &mut Image, x: i32, y: i32, s: i32, col: Color) {
    for i in 0..6 {
        c.line(
            x + s * i,
            y + i,
            x + s * i,
            y + 8,
            2,
            if i == 0 {
                INK
            } else if i == 1 {
                LIGHT
            } else {
                col
            },
        );
    }
}

fn bow(c: &mut Image, id: u8, col: Color) {
    let pattern = spec(id).pattern;
    let cross = !matches!(pattern, Bow(_));
    let r = if cross { 12 } else { 15 };
    let y = if cross { -14 } else { -11 };
    for d in [-1, 1] {
        c.line(0, 0, d * r, y + 6, 1, ICE);
        c.line(-1, y, d * 9 - 1, y + 1, 4, BRASS);
        c.line(d * 9 - 1, y + 1, d * r - 1, y + 6, 4, BRASS);
        c.line(0, y - 1, d * 9, y, 2, col);
        c.line(d * 9, y, d * r, y + 5, 2, col);
        c.rect(d * r - 1, y + 5, 3, 3, GOLD);
        if matches!(pattern, FanBolt(_) | Bow(5..) | Bolt(6..)) {
            c.line(d * 9, y + 1, d * 12, y - 4, 2, col);
            c.line(d * 10, y + 1, d * 15, y - 1, 1, LIGHT);
            bead(c, d * 8, y + 1, 3, col);
        }
    }
    if cross {
        c.rect(-3, -21, 7, 27, BRASS);
        c.rect(-2, -21, 5, 24, GOLD);
        c.rect(-1, -21, 2, 26, INK);
        c.rect(-4, 3, 9, 3, STEEL);
        if matches!(pattern, FanBolt(_)) {
            for s in [-1, 1] {
                c.line(s * 8, -22, 0, -7, 2, ICE);
                point(c, s * 8, -24, 6, 2, col);
            }
        }
    }
    c.rect(0, -21, 1, 22, LIGHT);
    point(c, 0, -26, 9, 4, col);
    crystal(c, 0, y + 1, 4, col);
    if !cross {
        for s in [-1, 1] {
            c.line(s * 3, 2, 0, -1, 2, col);
        }
    }
}

fn launcher(c: &mut Image, id: u8, col: Color) {
    let pattern = spec(id).pattern;
    let shade = mix(col, INK, 132);
    let trim = iridescent(id, mix(col, LIGHT, 150));
    let pistol = matches!(pattern, Shot(_));
    let tip = if pistol { -17 } else { -23 };
    let half = match pattern {
        Snipe => 1,
        Scatter(_) | Split(_) | Rocket(_) | Homing(_) => 6,
        Helix(_) | Rail(_) => 5,
        _ => 3,
    };
    // Stock, trigger and magazine are readable even on the small troopers.
    c.rect(-5, -6, 6, 10, INK);
    c.line(-2, 0, -8, 3, 4, BRASS);
    c.line(-2, 0, -8, 3, 2, trim);
    c.rect(-4, -2, 2, 2, ICE);
    if !pistol {
        c.rect(-1, 0, 6, 6, STEEL);
        c.rect(-2, 4, 8, 3, shade);
        c.rect(3, 0, 2, 5, trim);
    }
    c.rect(-half, tip, 2 * half + 1, 17, INK);
    c.rect(1 - half, tip, 2 * half - 1, 16, STEEL);
    c.rect(half - 1, tip, 1, 15, ICE);
    c.rect(-half - 1, tip, 2 * half + 3, 3, shade);
    c.rect(-half - 1, tip, 2 * half + 3, 1, trim);
    c.rect(-4, -12, 10, 12, shade);
    c.rect(-3, -11, 9, 9, col);
    c.rect(3, -11, 2, 11, LIGHT);
    match pattern {
        Shot(n) => {
            c.rect(3, -16, 3, 15, col);
            c.rect(5, -16, 1, 13, LIGHT);
            c.rect(5, -14, 2, 2, trim);
            bead(c, 0, -6, 5, shade);
            for i in 0..n {
                let a = i as f32 * TAU / n as f32;
                c.rect(
                    round(a.cos() * 3.) - 1,
                    -7 + round(a.sin() * 3.),
                    2,
                    2,
                    GOLD,
                );
            }
            bead(c, 0, -6, 2, col);
        }
        Burst(_) | Helix(_) | Ricochet(_) => {
            c.line(-4, -10, -10, -7, 5, shade);
            c.line(-4, -10, -10, -7, 2, trim);
            for i in 0..3 {
                c.rect(-4, -17 + i * 3, 8, 2, if i % 2 == 0 { col } else { trim });
            }
            if matches!(pattern, Helix(_)) {
                for i in 0..2 {
                    let x = i * 8 - 4;
                    c.rect(x - 2, -25, 5, 7, STEEL);
                    c.rect(x - 1, -25, 2, 7, if i == 0 { col } else { LIGHT });
                }
            } else if matches!(pattern, Ricochet(_)) {
                for i in 0..3 {
                    bead(c, 7, -16 + i * 6, 3, col);
                }
            } else {
                c.rect(4, -9, 4, 7, trim);
                c.rect(5, -8, 2, 4, INK);
            }
            c.rect(-2, -7, 3, 6, shade);
            c.rect(-1, -6, 2, 4, GOLD);
        }
        Snipe => {
            c.rect(-1, -27, 3, 12, ICE);
            c.rect(-2, -27, 5, 5, STEEL);
            c.rect(-2, -25, 5, 1, col);
            c.rect(-2, -17, 5, 7, col);
            c.rect(5, -12, 3, 6, BRASS);
            c.rect(7, -18, 4, 14, STEEL);
            c.rect(6, -19, 6, 5, shade);
            c.rect(6, -19, 6, 2, trim);
            c.rect(6, -6, 6, 4, INK);
            c.rect(6, -6, 5, 1, col);
            c.rect(-4, -11, 3, 8, BRASS);
            star(c, 1, -7, 4, trim);
        }
        Scatter(n) | Split(n) => {
            let r = if n > 7 { 9 } else { 7 };
            for j in 0..9 {
                let w = r - j / 2;
                c.rect(-w, tip + j, 2 * w + 1, 1, if j < 2 { trim } else { shade });
                c.rect(0, tip + j, w - 1, 1, col);
                c.rect(w - 2, tip + j, 1, 1, LIGHT);
            }
            if matches!(pattern, Split(_)) {
                bead(c, 0, -11, 7, col);
                for k in 0..3 {
                    c.rect(-4 + k * 3, -14 + k % 2 * 3, 2, 3, shade);
                }
            } else {
                for i in -1..=1 {
                    c.rect(i * 4 - 1, tip + 3, 3, 5, INK);
                    c.rect(i * 4, tip + 3, 1, 5, GOLD);
                }
                c.rect(-5, -11, 11, 2, trim);
            }
        }
        Rocket(_) | Homing(_) => {
            for s in [-1, 1] {
                fin(c, s * 5, -10, s, col);
            }
            c.rect(-5, -23, 11, 15, col);
            c.rect(-5, -21, 11, 3, trim);
            c.rect(-5, -10, 11, 2, trim);
            c.rect(2, -22, 2, 13, LIGHT);
            if matches!(pattern, Homing(_)) {
                point(c, 0, -28, 10, 5, trim);
                c.line(-6, -14, -12, -20, 3, col);
                c.line(5, -14, 10, -20, 3, col);
                c.rect(-2, -7, 5, 5, INK);
                c.rect(-1, -6, 3, 2, LIGHT);
            } else {
                bead(c, 0, -15, 5, shade);
                star(c, 0, -15, 3, trim);
            }
        }
        Laser(n) | Rail(n) => {
            for s in [-1, 1] {
                c.rect(6 * s - 1, -23, 3, 13, col);
                c.rect(6 * s, -24, 1, 13, LIGHT);
                c.rect(6 * s - 2, -19, 5, 2, trim);
            }
            if matches!(pattern, Laser(_)) {
                crystal(c, 0, -18, 7, col);
                for j in 0..n as i32 {
                    c.rect(-1, -10 + j * 2, 4, 1, trim);
                }
            } else {
                c.rect(-3, -24, 7, 16, INK);
                for j in 0..n as i32 + 2 {
                    c.rect(-4, -22 + j * 2, 9, 1, if j % 2 == 0 { col } else { LIGHT });
                }
                bead(c, 0, -7, 5, trim);
            }
        }
        Beam => {
            c.oval(0, -16, 10, 10, shade);
            c.oval(0, -16, 9, 9, trim);
            bead(c, 0, -16, 8, col);
            star(c, 1, -16, 5, LIGHT);
            for i in 0..3 {
                c.rect(-5, -6 + i * 2, 12, 1, shade);
            }
        }
        _ => unreachable!(),
    }
    // Themed reservoirs, sights, snacks and paper labels.
    match id {
        48 => {
            bead(c, 0, -19, 4, BRASS);
            c.rect(-3, -21, 7, 2, 0xf9cc96);
        }
        49 => {
            for j in 0..3 {
                bead(c, -4, -14 + j * 5, 3, 0x94e633);
            }
        }
        51 => {
            for i in -2i32..=2 {
                bead(c, i * 3, -22 + i.abs(), 4, 0xfff7c6);
            }
        }
        52 => {
            point(c, 0, -27, 11, 5, RED);
            c.rect(-4, -16, 9, 5, LIGHT);
        }
        53 => {
            c.rect(-2, -24, 5, 16, RED);
            c.rect(-2, -22, 5, 2, LIGHT);
            point(c, 0, -27, 7, 2, GOLD);
        }
        60 => {
            c.line(0, -14, -4, -21, 4, RED);
            c.line(-3, -19, 1, -22, 2, JADE);
        }
        61 => {
            for j in 0..3 {
                bead(
                    c,
                    (j % 2) * 4 - 2,
                    -14 - j * 4,
                    4,
                    [LIGHT, 0xff8a9e, ICE][j as usize],
                );
            }
        }
        62 => {
            c.rect(-8, -10, 5, 10, GOLD);
            c.rect(-8, -9, 5, 4, INK);
            c.rect(-7, -8, 3, 1, LIGHT);
        }
        66 => {
            for i in -2..=2 {
                c.line(0, -14, i * 5, -23, 1, LIGHT);
                bead(c, i * 5, -23, 2, 0xfbffe1);
            }
        }
        79 => {
            c.rect(-5, -12, 11, 10, LIGHT);
            c.rect(-3, -10, 7, 1, INK);
            star(c, 0, -5, 3, RED);
        }
        83 => {
            for j in 0..4 {
                point(c, j * 4 - 6, -25, 9, 2, 0xc8d82d);
            }
        }
        85 => {
            c.oval(0, -18, 7, 9, 0x8055bc);
            for s in [-1, 1] {
                bead(c, s * 3, -18, 2, ICE);
            }
        }
        86 => {
            c.rect(-1, -25, 3, 17, 0xffcc4a);
            c.rect(-4, -13, 9, 2, LIGHT);
        }
        101 => {
            for s in [-1, 1] {
                c.line(s * 6, -12, s * 8, -24, 2, col);
                star(c, s * 8, -24, 3, LIGHT);
            }
        }
        103 => {
            for s in [-1, 1] {
                c.rect(s * 7 - 1, -19, 4, 18, RED);
                c.rect(s * 7 - 1, -16, 4, 3, GOLD);
            }
        }
        119 => {
            c.oval(0, -21, 10, 6, 0xed483c);
            c.oval(-3, -23, 3, 2, LIGHT);
            c.rect(3, -21, 3, 3, LIGHT);
        }
        120 => {
            fin(c, -6, -19, -1, ICE);
            c.oval(1, -16, 3, 2, INK);
            c.rect(1, -16, 1, 1, LIGHT);
        }
        139 => {
            c.rect(-5, -24, 11, 13, 0x6055b5);
            c.rect(-4, -23, 9, 5, ICE);
            c.rect(-4, -17, 9, 2, GOLD);
            bead(c, 0, -12, 2, LIGHT);
        }
        141 => {
            for i in -2..=2 {
                point(
                    c,
                    i * 4,
                    -25 + i * i,
                    10,
                    2,
                    if i % 2 == 0 { GOLD } else { RED },
                );
            }
        }
        _ => {}
    }
}

fn trinket(c: &mut Image, id: u8, col: Color) {
    match id {
        57 | 74 => {
            for i in 0..20 {
                let r = i / 2;
                c.rect(-r, -21 + i, 2 * r + 1, 1, LIGHT);
                c.rect(-r, -21 + i, r, 1, if id == 57 { ICE } else { 0xe36271 });
            }
            c.line(0, -21, 2, -1, 1, STEEL);
            if id == 74 {
                c.rect(0, -6, 2, 9, GOLD);
                star(c, 1, -12, 4, col);
            }
        }
        58 => {
            c.oval(0, -10, 12, 12, 0xbf4a21);
            c.oval(1, -12, 10, 9, 0xff8a31);
            for s in [-1, 1] {
                c.line(s * 4, -20, s * 8, -10, 2, INK);
                c.line(s * 8, -10, s * 4, 0, 2, INK);
            }
            c.rect(-11, -11, 23, 2, INK);
            c.rect(0, -21, 2, 22, INK);
            c.rect(2, -16, 3, 2, LIGHT);
        }
        73 => {
            for y in 0..=14 {
                for x in -14..=14 {
                    let d = x * x + y * y;
                    if d <= 196 {
                        c.rect(
                            x,
                            y - 16,
                            1,
                            1,
                            if d > 144 {
                                0x22955b
                            } else if d > 110 {
                                LIGHT
                            } else {
                                RED
                            },
                        );
                    }
                }
            }
            for i in -2..=2 {
                c.rect(i * 4, -11 + i % 2, 1, 3, INK);
            }
        }
        75 => {
            c.oval(0, -10, 10, 12, 0x192440);
            c.oval(0, -8, 8, 9, LIGHT);
            for d in [-1, 1] {
                c.rect(d * 4 - 1, -14, 2, 3, INK);
                c.rect(d * 5 - 2, 1, 6, 2, GOLD);
                c.rect(d * 10, -11, 3, 8, STEEL);
            }
            c.rect(-2, -10, 5, 2, GOLD);
            c.rect(-8, -21, 17, 3, col);
        }
        91 | 93 | 110 => {
            bead(c, 0, -10, 10, if id == 93 { 0x922944 } else { col });
            for i in 0..4 {
                let a = PI * 0.5 * i as f32;
                if id == 91 {
                    c.line(
                        0,
                        -10,
                        round(14. * a.cos()),
                        -10 + round(14. * a.sin()),
                        3,
                        ICE,
                    );
                } else if id == 93 {
                    c.line(i * 3 - 5, -17, i * 3 - 3, -7, 2, 0xea9740);
                }
            }
            if id == 110 {
                c.rect(-2, -12, 5, 5, BRASS);
                c.rect(-1, -11, 3, 3, INK);
                star(c, 6, -17, 3, LIGHT);
            }
        }
        92 => {
            rod(c, -17, GOLD);
            for i in 0..4 {
                let a = i as f32 * PI / 2.;
                c.line(
                    0,
                    -17,
                    round(9. * a.cos()),
                    -17 + round(a.sin() * 9.),
                    4,
                    col,
                );
                c.line(
                    round(a.cos() * 9.),
                    -17 + round(a.sin() * 9.),
                    round((a + 0.5).cos() * 10.),
                    -17 + round((a + 0.5).sin() * 10.),
                    2,
                    LIGHT,
                );
            }
            bead(c, 0, -16, 3, GOLD);
        }
        111 => {
            c.rect(-11, -18, 23, 17, 0xb96e34);
            c.rect(-10, -17, 21, 7, GOLD);
            c.rect(-11, -10, 23, 8, STEEL);
            c.rect(-11, -10, 23, 2, ICE);
            c.rect(-8, -2, 4, 2, LIGHT);
        }
        128 => {
            rod(c, -16, RED);
            c.rect(-7, -23, 15, 11, STEEL);
            c.rect(-6, -23, 11, 9, ICE);
            c.rect(-7, -23, 15, 2, LIGHT);
            for i in -1..=1 {
                c.rect(i * 3, -20, 1, 4, STEEL);
            }
        }
        131 => {
            bead(c, 0, -20, 4, BRASS);
            c.oval(0, -11, 9, 9, GOLD);
            c.rect(-8, -12, 17, 9, GOLD);
            c.rect(-5, -16, 2, 10, LIGHT);
            c.rect(-11, -5, 23, 4, BRASS);
            c.rect(-11, -5, 23, 1, LIGHT);
            bead(c, 0, 1, 3, GOLD);
        }
        134 => {
            rod(c, -14, RED);
            bead(c, 0, -15, 11, STEEL);
            c.oval(0, -15, 8, 8, INK);
            c.oval(1, -14, 7, 5, LIGHT);
            c.oval(-2, -16, 5, 4, LIGHT);
            bead(c, 0, -15, 4, GOLD);
        }
        135 => {
            rod(c, -11, GOLD);
            for j in -6..=6 {
                c.line(
                    0,
                    -7,
                    2 * j,
                    -23 + j * j / 4,
                    3,
                    if j % 2 == 0 { JADE } else { 0x168967 },
                );
            }
            c.rect(-2, -9, 5, 3, GOLD);
        }
        137 => {
            rod(c, -17, BRASS);
            point(c, 0, -28, 14, 5, ICE);
            c.rect(-4, -17, 9, 3, INK);
            c.rect(-4, -14, 9, 3, GOLD);
            c.line(1, -20, 3, -25, 1, LIGHT);
        }
        143 => {
            c.rect(-11, -23, 22, 27, STEEL);
            c.rect(-10, -22, 20, 24, LIGHT);
            c.rect(-10, -22, 4, 25, 0x4b348e);
            for j in 0..5 {
                c.rect(-4, -18 + j * 4, 11, 1, STEEL);
            }
            star(c, 5, -7, 6, RED);
        }
        _ => unreachable!("missing trinket {id}"),
    }
}

fn focus(c: &mut Image, id: u8, col: Color) {
    match id {
        56 | 72 | 90 | 109 | 127 | 142 => {
            rod(c, -14, col);
            for s in [-1, 1] {
                c.line(s * 2, -12, s * 8, -16, 2, GOLD);
                if id == 142 {
                    c.oval(s * 6, -15, 5, 3, 0x209159);
                    c.line(s * 2, -14, s * 10, -17, 1, JADE);
                }
            }
            match id {
                56 => {
                    bead(c, 0, -18, 5, col);
                    star(c, 0, -19, 6, LIGHT);
                }
                72 => {
                    for j in -1..=1 {
                        c.oval(j * 4, -18, 5, 6, if j == 0 { 0xffbb30 } else { 0xff6b16 });
                    }
                    c.rect(-2, -26, 4, 3, JADE);
                    for x in [-5, 3] {
                        c.rect(x, -21, 3, 3, INK);
                    }
                    c.rect(-3, -16, 7, 1, INK);
                }
                90 => {
                    for j in -1i32..=1 {
                        c.oval(j * 6, -21 + j.abs() * 2, 5, 4, STEEL);
                        c.rect(j * 6 - 2, -24 + j.abs() * 2, 5, 1, ICE);
                        c.rect(j * 6, -13, 2, 3, col);
                    }
                }
                109 => {
                    for x in [-7, 7] {
                        bead(c, x, -19, 4, col);
                    }
                    c.line(1, -27, -3, -17, 3, GOLD);
                    c.rect(-2, -18, 7, 2, GOLD);
                    c.line(3, -17, -1, -10, 2, GOLD);
                }
                127 => {
                    for i in 0..6 {
                        let a = i as f32 * TAU / 6.;
                        c.line(
                            0,
                            -18,
                            round(a.cos() * 8.),
                            -18 + round(a.sin() * 8.),
                            2,
                            ICE,
                        );
                    }
                    crystal(c, 0, -18, 5, col);
                }
                _ => {
                    bead(c, 0, -20, 6, col);
                    c.oval(0, -21, 4, 5, GOLD);
                    star(c, 0, -22, 3, LIGHT);
                }
            }
        }
        77 => {
            for s in [-1, 1] {
                for i in 0..13 {
                    c.rect(
                        s * i,
                        -10 - i,
                        2,
                        14 - i,
                        if i % 3 == 0 { ICE } else { LIGHT },
                    );
                }
            }
            c.line(-3, -9, -5, -20, 3, LIGHT);
            c.rect(-8, -20, 4, 2, RED);
            crystal(c, 0, -5, 5, col);
        }
        95 => {
            bead(c, 0, -11, 8, STEEL);
            crystal(c, 0, -11, 6, col);
            for s in [-1, 1] {
                c.rect(s * 12 - 3, -20, 7, 17, 0x3c57ac);
                for j in 0..5 {
                    c.rect(s * 12 - 3, -19 + j * 3, 7, 1, ICE);
                }
            }
            star(c, 0, -23, 4, LIGHT);
        }
        113 => {
            c.rect(-13, -16, 24, 13, RED);
            c.rect(-12, -22, 10, 13, BRASS);
            c.rect(-13, -23, 13, 2, GOLD);
            c.rect(-10, -20, 5, 5, ICE);
            c.rect(5, -21, 4, 7, STEEL);
            c.rect(-12, -8, 24, 3, GOLD);
            for x in [-9, 0, 9] {
                bead(c, x, -3, 4, STEEL);
            }
        }
        130 => {
            c.oval(0, -12, 11, 11, 0x504081);
            c.rect(-11, -11, 23, 12, 0x504081);
            for x in [-5, 5] {
                c.rect(x - 1, -14, 3, 5, LIGHT);
                c.line(x, 0, x * 2, 4, 3, STEEL);
            }
            c.rect(-3, -21, 7, 2, col);
            c.rect(-6, -23, 13, 2, INK);
        }
        132 => {
            for s in [-1, 1] {
                c.line(6 * s, 4, 13 * s, -21, 2, GOLD);
                bead(c, s * 13, -20, 3, col);
            }
            bead(c, 0, -10, 12, RED);
            bead(c, 0, -10, 10, 0xffe6a4);
            crystal(c, 0, -10, 7, col);
        }
        133 | 140 => {
            c.oval(-2, -10, 12, 9, if id == 133 { 0x3458ae } else { col });
            c.oval(-4, -7, 10, 5, ICE);
            c.rect(-12, -15, 4, 4, INK);
            c.rect(-12, -15, 2, 2, LIGHT);
            c.rect(-14, -8, 8, 1, STEEL);
            c.oval(7, -7, 5, 3, STEEL);
            for s in [-1, 1] {
                c.line(8, -11, 14, -11 + s * 6, 4, col);
                c.line(-2, -20, -3 + 5 * s, -24, 2, ICE);
            }
            if id == 140 {
                c.rect(-13, -10, 10, 3, 0x9559fa);
                star(c, -14, -10, 4, LIGHT);
            }
        }
        136 => {
            for x in [-8, 8] {
                c.rect(x - 2, -20, 5, 20, GOLD);
                c.rect(x, -19, 1, 18, LIGHT);
            }
            bead(c, 0, -12, 9, 0x564291);
            for (x, y, t) in [(-6, -17, JADE), (5, -8, RED), (0, -3, ICE)] {
                bead(c, x, y, 4, t);
            }
            star(c, 1, -15, 6, GOLD);
        }
        _ => unreachable!("missing focus {id}"),
    }
}

pub(super) fn draw(c: &mut Image, id: u8, col: Color) {
    let item = spec(id);
    match item.pattern {
        Blade => iron(c, 45, col),
        Thrust => iron(c, 14, col),
        Smash => iron(c, 10, col),
        Bow(_) | Bolt(_) | FanBolt(_) => bow(c, id, col),
        Ring => {
            for i in 0..64 {
                let a = TAU * i as f32 / 64.;
                let x = round(a.cos() * 10.);
                let y = round(-6. + a.sin() * 8.);
                c.oval(x, y, 3, 3, BRASS);
                c.oval(x, y, 2, 2, GOLD);
                if i % 3 == 0 {
                    c.rect(x, y, 2, 2, LIGHT);
                }
            }
            for s in [-1, 1] {
                c.line(s * 4, -14, s * 12, -18, 2, GOLD);
                bead(c, s * 11, -19, 3, col);
            }
            crystal(c, 0, -17, 8, col);
            star(c, 0, -18, 4, LIGHT);
        }
        // Reuse the windmill, throwing star, penguin, wand, satellite
        // and drum as the basic shapes for later catalog entries.
        Throw(_) if id >= GENERATED => trinket(c, 92, col),
        Disc(_) if id >= GENERATED => trinket(c, 91, col),
        Toy if id >= GENERATED => trinket(c, 75, col),
        Magic(_) if id >= GENERATED => focus(c, 56, col),
        Drone if id >= GENERATED => focus(c, 95, col),
        Legend if id >= GENERATED => focus(c, 132, col),
        Throw(_) | Disc(_) | Toy => trinket(c, id, col),
        Magic(_) | Drone => focus(c, id, col),
        Legend if matches!(id, 134 | 135 | 137) => trinket(c, id, col),
        Legend => focus(c, id, col),
        _ if id == 140 => focus(c, id, col),
        Shot(_) | Burst(_) | Helix(_) | Ricochet(_) | Snipe | Scatter(_) | Split(_) | Rocket(_)
        | Homing(_) | Laser(_) | Beam | Rail(_) => launcher(c, id, col),
    }
    if id >= GENERATED {
        let mount = match item.pattern {
            Smash | Throw(_) | Ring | Magic(_) => -17,
            Thrust | Bow(_) | Bolt(_) | FanBolt(_) => -12,
            Disc(_) | Drone | Legend => -10,
            Toy => -4,
            _ => -6,
        };
        crystal(c, 0, mount, 4, LIGHT);
        crystal(c, 0, mount, 3, trail_color(id));
    }
}
