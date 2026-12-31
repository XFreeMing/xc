//! The four celestial guardians, drawn on a 40-pixel square around (0,0).
use super::*;

// Ink, shade, base, crest, highlight, gold, mouth and iris.
type Palette = [Color; 8];
const DRAGON: Palette = [
    0x092337, 0x005369, 0x009b84, 0x20ebb3, 0xdffff3, 0xffcc4c, 0xf74c4a, 0xfff260,
];
const TIGER: Palette = [
    0x161733, 0x394269, 0x82a7ce, 0xd4f5ff, 0xffffff, 0xffcb3e, 0xef536b, 0x00ccff,
];
const FIRE: Palette = [
    0x580f31, 0x9b1424, 0xeb2422, 0xff690b, 0xffffb4, 0xffc021, 0xff4051, 0x51fdff,
];
const SHELL: Palette = [
    0x0a1533, 0x133875, 0x06615e, 0x0fc69e, 0xacffff, 0xffc94d, 0xf84355, 0x49ffff,
];

fn stamp(c: &mut Image, x: i32, y: i32, p: Palette, rows: &[&str]) {
    for (j, row) in rows.iter().enumerate() {
        for (i, b) in row.bytes().enumerate() {
            let n = match b {
                b'k' => 0,
                b's' => 1,
                b'b' => 2,
                b'l' => 3,
                b'h' => 4,
                b'g' => 5,
                b'r' => 6,
                b'a' => 7,
                _ => continue,
            };
            c.rect(x + i as i32, y + j as i32, 1, 1, p[n]);
        }
    }
}

fn glint(c: &mut Image, x: i32, y: i32, col: Color) {
    c.rect(x - 1, y, 3, 1, col);
    c.rect(x, y - 1, 1, 3, col);
    c.rect(x, y, 1, 1, WHITE);
}

fn dragon(c: &mut Image, t: f32, p: Palette) {
    let [ink, shade, base, crest, light, gold, _, _] = p;
    let bob = round((3. * t).sin());
    // A wave runs from the long neck to the tip of the tail. Paint tail first,
    // making the near scales overlap the far half of each coil.
    let knots: [(i32, i32); 13] = [
        (-15, -8),
        (-15, -2),
        (-14, 6),
        (-11, 11),
        (-3, 12),
        (6, 9),
        (7, 5),
        (2, 2),
        (-8, 2),
        (-11, -1),
        (-10, -6),
        (-5, -8),
        (2, -5),
    ];
    for layer in 0..3 {
        for (n, line) in knots.windows(2).enumerate() {
            let [(x, y), (u, v)] = [line[0], line[1]];
            let len = (x - u).abs().max((y - v).abs()).max(1);
            for i in 0..len {
                let f = i as f32 / len as f32;
                let d = n as f32 + f;
                let bend = 3.8 * t + d * 0.9;
                let x = x + round((u - x) as f32 * f) + round(bend.cos() * 0.85);
                let y = y + round((v - y) as f32 * f) + round(bend.sin() * 1.5);
                let r = 1 + (n / 2).min(2) as i32;
                if layer == 0 {
                    c.oval(x, y, r + 1, r + 1, ink);
                    if i % 4 == 0 && n >= 3 {
                        c.line(x, y - r - 2, x - 2, y - r - 4, 2, ink);
                        c.line(x, y - r - 1, x - 1, y - r - 3, 1, gold);
                    }
                } else if layer == 1 {
                    c.oval(x, y, r, r, shade);
                    c.oval(x, y - 1, r, r - 1, base);
                    c.rect(x, y + r - 1, 1, 1, if x % 3 == 0 { gold } else { light });
                } else if i % 3 == 0 {
                    c.rect(x - 1, y - r, 2, 1, crest);
                    c.rect(x, y - r + 1, 1, 1, light);
                    c.rect(x - 1, y, 1, 1, crest);
                }
            }
        }
    }
    // Flame-like tail fins and hooked foreclaws.
    for j in 0..3 {
        let x = -16 + 2 * j;
        c.line(-16, -6, x, -10 - j + bob, 2, base);
        c.line(-16, -6, x, -11 - j + bob, 1, crest);
    }
    for (x, y) in [(-9, 9), (2, 4)] {
        c.line(x - 1, y - 1, x + 3, y + 2, 4, ink);
        c.line(x, y, x + 4, y + 3, 2, crest);
        for j in 0..3 {
            c.line(x + 4, y + 2 + j, x + 7 - j, y + 1 + 2 * j, 1, gold);
        }
    }
    // Antler branches attached to the bouncing brow.
    for (x, y) in [(-2, -10), (4, -11)] {
        c.line(x, y + bob, x - 6, y - 4 + bob, 2, ink);
        c.line(x, y + bob, x - 6, y - 4 + bob, 1, gold);
        c.line(x - 4, y - 3 + bob, x - 4, y - 6 + bob, 1, light);
        c.line(x - 5, y - 4 + bob, x - 9, y - 4 + bob, 1, gold);
        c.rect(x - 8, y - 5 + bob, 1, 2, light);
    }
    stamp(
        c,
        -6,
        -12 + bob,
        p,
        &[
            ".kkk...kkkgggkk",
            "..klkkkkllhhlllkk",
            "kkklllbbgggllllbkk",
            ".klhhllbbbllkhhkbk",
            "..ksbbllbbbkkaakbkkkk",
            "kllhhlsbblllhhllbbhhkk",
            ".ksbbblhhlbbbbllhlkkbk",
            "..klhbbbblllhhhhhhllkk",
            ".kllblhglkkhkkkkkhk",
            "..kbsbhgkskrkrrrkk",
            ".kllhkglkkhhhhhhbbk",
            "klhbkhlkksbbllllkk",
            "khkkhbk..kkkkkkk",
            "...khk",
        ],
    );
    c.line(1, -10 + bob, 6, -7 + bob, 2, ink);
    c.line(1, -11 + bob, 6, -8 + bob, 1, gold);
    c.rect(4, -8 + bob, 4, 2, ink);
    c.rect(4, -8 + bob, 2, 1, light);
    c.rect(6, -8 + bob, 1, 1, 0xf93817);
    for s in [-1, 1] {
        for j in 0..10 {
            let x = 9 + j;
            let y = -4 + bob + s * (2 + round((j as f32 * 0.56 - t * 4.).sin() * 1.8) + j / 3);
            c.rect(x, y, 1, 2, if j < 6 { gold } else { light });
        }
    }
    glint(c, 14, 7 - bob, crest);
}

fn tiger(c: &mut Image, t: f32, palette: Palette) {
    let [ink, shade, base, edge, light, _, _, a] = palette;
    let p = t * 4.8;
    let step = round(p.sin() * 2.);
    // Ringed tail sweeps upward in a hook, with a delayed tip.
    for layer in 0..2 {
        for j in 0..21 {
            let q = j as f32;
            let x = -10 - round((q * 0.19).sin() * 5.) + round((p * 0.71 - q * 0.2).cos());
            let y = 2 - round(0.77 * q) + round((p * 0.66 - q * 0.17).sin() * 1.4);
            let col = if j % 5 < 2 || j > 18 { ink } else { edge };
            if layer == 0 {
                c.oval(x, y, 2, 2, ink);
            } else {
                c.oval(x, y, 1, 1, col);
            }
        }
    }
    c.oval(-4, 2, 10, 7, ink);
    c.oval(-4, 2, 9, 6, base);
    c.oval(-4, 0, 8, 4, light);
    for x in [-10, -6, -2] {
        c.line(x, -3, x + 1, 1, 2, ink);
        c.rect(x + 2, 1, 1, 2, ink);
    }
    for (x, y) in [(-13, 6 - step), (-8, 9 + step)] {
        c.line(-7, 3, x, y, 4, ink);
        c.line(-6, 4, x + 1, y + 1, 2, base);
        c.rect(x + 1, y + 2, 3, 1, edge);
    }
    // Separate the front paws to show the reach of a running pounce.
    for (x, y) in [(0, 9 + step), (12, 8 - step)] {
        c.line(x - 4, 1, x - 3, y, 6, ink);
        c.line(x - 3, 2, x - 2, y + 1, 4, light);
        c.rect(x - 3, y - 2, 3, 2, ink);
        stamp(
            c,
            x - 3,
            y,
            palette,
            &[
                "..kkk..", ".khlhhk", "khhlhlhk", "klbklblk", "kbakakak", ".kakakak",
            ],
        );
    }
    let rise = round((p - 0.6).sin());
    stamp(
        c,
        -4,
        -11 + rise,
        palette,
        &[
            ".kkkk.........kkkk.",
            "khhhkk..kkk..kkhhhk",
            "khbsskkhhkhhkkssbhk",
            ".klkklhhkkkhhlkklk.",
            ".kkblhkkkkkkkhlbkk.",
            "..khlhlhhkhhlhlhk..",
            ".khkkhlkkkkklhkkhk.",
            "khlbkklhhkhhlkkblhk",
            ".khhbkkhhkhhkkbhhk.",
            "kkhklhakkkkkahlkhkk",
            "kbhhkkaahhhaakkhhbk",
            ".kkhlhhhlblhhhlhkk.",
            "khhbhhlhkkkhlhhbhhk",
            ".kkhhhlhhkhhlhhhkk.",
            "..khhkkhkkkhkkhhk..",
            "...kkkhrrrrrhkkk...",
            ".....khkkkkkhk.....",
            "......khhlhhk......",
            ".......kkkkk.......",
        ],
    );
    glint(c, -14, -8 - step, a);
    // Slanted brows, ice-blue irises and forward-facing fangs.
    for side in [-1, 1] {
        for j in 0..4 {
            let x = 5 + side * (2 + j);
            let y = rise - 1 - j / 2;
            c.rect(x, y - 1, 1, 4, ink);
            c.rect(x, y, 1, 2, if j == 1 { 0x1474c5 } else { a });
            if j == 2 {
                c.rect(x, y, 1, 1, light);
            }
        }
        c.rect(5 + side * 3, 3 + rise, 1, 3, light);
    }
    c.line(-1, 1 + rise, -6, 2 + rise, 1, edge);
    c.line(11, 1 + rise, 16, 2 + rise, 1, edge);
    c.rect(5, -7 + rise, 1, 2, shade);
}

fn phoenix(c: &mut Image, t: f32, palette: Palette) {
    let [ink, shade, base, flare, light, gold, _, _] = palette;
    let p = t * 5.3;
    let rise = round(1.3 * p.sin());
    // Three independently curling tail ribbons, edged in gold.
    for k in [-1, 1, 0] {
        let len = if k == 0 { 16 } else { 13 };
        for n in 0..=len {
            let y = n + 2;
            let u = n as f32 / len as f32;
            let sway = (p * 0.65 - u * 4. + k as f32).sin();
            let x = round(u * (k as f32 * 10. + sway * 3.5));
            let w = (len - n).min(2);
            c.rect(x - w - 1, y, 2 * w + 3, 1, ink);
            c.rect(x - w, y, 2 * w + 1, 1, base);
            c.rect(x - 1, y, 2, 1, if n + 2 >= len { light } else { flare });
            c.rect(x + w, y, 1, 1, gold);
        }
    }
    for side in [-1, 1] {
        // Six overlapping primaries. Feather roots barely move while the
        // farther tips accelerate through the downstroke.
        for j in 0..6 {
            let end = 17 - j;
            let wave = round((p - j as f32 * 0.23).sin() * 4.);
            let tip = -13 + j * 4 + wave;
            for x in 1..=end {
                let f = x as f32 / end as f32;
                let y = round(
                    (j - 2) as f32 * (1. - f) + tip as f32 * f * f
                        - 2. * (f * std::f32::consts::PI).sin(),
                );
                let w = if x == end {
                    0
                } else if x > end - 3 {
                    1
                } else {
                    2
                };
                c.rect(x * side, y - w - 1, 1, 2 * w + 3, ink);
                c.rect(
                    x * side,
                    y - w,
                    1,
                    2 * w + 1,
                    if j % 2 == 0 { base } else { shade },
                );
                c.rect(x * side, y - w, 1, 1, flare);
                c.rect(x * side, y, 1, 1, if x >= end - 1 { light } else { gold });
            }
        }
        for i in 0..5 {
            c.line(3 * side, -2 + i, side * (9 - i), i - 5 + rise, 2, flare);
            c.line(
                3 * side,
                -2 + i,
                side * (9 - i),
                i - 5 + rise,
                1,
                if i % 2 == 0 { gold } else { light },
            );
        }
        glint(c, 14 * side, 9 + rise, gold);
    }
    stamp(
        c,
        -6,
        -14 + rise,
        palette,
        &[
            "..g.....g....",
            "..hg..gg.....",
            "...gggg..gg..",
            ".ggblblggg...",
            "..klglglkk...",
            "...khlgllk...",
            "..krlbkahgkk.",
            ".klglblhggghk",
            "klglbhgggkk..",
            "..kblhgbk....",
            ".kblhgglk....",
            ".klhggllbk...",
            "kllhgglblbk..",
            "kbhgglllblk..",
            ".khggglbbk...",
            ".klhhglbbk...",
            "..klgglbk....",
            "..kbllbk.....",
            "...kbbk......",
            "....kk.......",
        ],
    );
}

fn tortoise(c: &mut Image, t: f32, palette: Palette) {
    let [ink, shade, base, edge, light, gold, _, a] = palette;
    let p = 3.7 * t;
    let bob = round(1.2 * p.sin());
    // A serpent rises behind the shell, with its tail crossing the near rim.
    for layer in 0..2 {
        for i in 0..30 {
            let h = i as f32 / 29.;
            let x = -9 - round(5.8 * (h * 5.2).sin()) + round(h * (p - h * 3.).sin());
            let y = 3 - round(17. * h) + round(h * (p * 0.7).sin());
            if layer == 0 {
                c.oval(x, y, 3, 3, ink);
            } else {
                c.oval(x, y, 2, 2, base);
                c.rect(x - 1, y - 2, 2, 1, if i % 4 == 0 { gold } else { edge });
                c.rect(x + 1, y, 1, 1, edge);
            }
        }
    }
    let neck = round((p * 0.7).sin());
    stamp(
        c,
        -6,
        -16 + neck,
        palette,
        &[
            "..kkkkkk....",
            ".klllbbkkk..",
            "klblkkgbllk.",
            "ksbbkgkbbbkk",
            ".kbblhhhhlbk",
            "..kkkggggkk.",
        ],
    );
    c.line(5, -12 + neck, 9, -12 + neck - bob, 1, 0xff4655);
    c.rect(9, -13 + neck - bob, 1, 3, 0xff4655);
    for (x, y) in [(-11, 8 + bob), (4, 9 - bob)] {
        c.line(x, 5, x - 2, y, 5, ink);
        c.line(x + 1, 6, x - 1, y + 1, 3, base);
        for j in 0..3 {
            c.rect(x - 2 + 2 * j, y + 3, 1, 2, light);
        }
    }
    c.oval(-2, 2, 13, 11, ink);
    c.oval(-2, 2, 12, 10, shade);
    c.oval(-2, 1, 11, 9, base);
    // Six faceted scales surround the bright central scute.
    for (dx, dy) in [
        (-6, -4),
        (1, -5),
        (7, -2),
        (-9, 2),
        (-5, 6),
        (2, 6),
        (7, 4),
        (-1, 1),
    ] {
        let x = dx - 2;
        let pulse = (p + dx as f32 * 0.38).cos() > 0.42;
        for y in -4_i32..=4 {
            let w = 4 - (y.abs() - 2).max(0);
            c.rect(x - w, dy + y, 2 * w + 1, 1, ink);
            if y.abs() < 4 {
                c.rect(
                    x - w + 1,
                    dy + y,
                    2 * w - 1,
                    1,
                    if pulse { a } else { edge },
                );
            }
            if y.abs() < 3 {
                c.rect(
                    x - w + 2,
                    dy + y,
                    2 * w - 3,
                    1,
                    if y >= 0 { shade } else { base },
                );
            }
        }
        c.rect(x - 1, dy - 2, 3, 1, if pulse { light } else { edge });
    }
    stamp(
        c,
        6,
        -2 + bob,
        palette,
        &[
            "....kkkkk...",
            "..kklllhhkk.",
            ".klbbblllbkk",
            "kbbgkkkhbbbk",
            "kbbkhgkbbbkk",
            "ksbbkkllhbkk",
            "kssblgggggk.",
            "kssbhhllhk..",
            ".kkhgggkk...",
            "...kkkk.....",
        ],
    );
    for x in -14..=9 {
        let y = 7 + round(3. * (x as f32 * 0.22 + p * 0.55).cos());
        c.rect(x, y - 1, 1, 5, ink);
        c.rect(x, y, 1, 3, base);
        c.rect(x, y, 1, 1, if x % 4 == 0 { gold } else { edge });
    }
    glint(c, -3, 1, a);
}

pub(super) fn paint(c: &mut Image, id: u8, stage: u8, t: f32) {
    let mut p = [DRAGON, TIGER, FIRE, SHELL][usize::from(id - 9)];
    let myth = stage == 3;
    if stage > 1 {
        let [ink, shade, body, lit, gem] = livery(id, stage);
        p = [ink, shade, body, lit, WHITE, gem, 0xfa4066, gem];
        let lift = round((t * 4.8).sin());
        // Backlit silhouettes use the same joints as the crest, paw or wing.
        match id {
            9 => {
                for j in 0..if myth { 5 } else { 3 } {
                    let x = -14 + 3 * j;
                    let y = -14 - lift - j % 3;
                    c.line(-5, -6, x - 1, y, 3, ink);
                    c.line(-5, -6, x, y, 2, if j % 2 == 0 { lit } else { gem });
                    c.line(-6, -7, x, y, 1, WHITE);
                }
                if myth {
                    // Halo surrounding the dragon pearl.
                    for i in 0..30 {
                        let a = t * 2.3 + i as f32 * std::f32::consts::TAU / 30.;
                        if i % 10 >= 8 {
                            continue;
                        }
                        let x = 11 + round(6. * a.cos());
                        let y = 9 + round(6. * a.sin());
                        c.rect(x, y, 1, 1, lit);
                    }
                }
            }
            10 => {
                for s in [-1, 1] {
                    for j in 0..if myth { 4 } else { 2 } {
                        let x = 3 + s * (13 - j);
                        let y = -13 + j * 3 + lift;
                        c.line(1, 0, x - 1, y - 1, 4, ink);
                        c.line(1, 0, x, y, 2, if j % 2 == 0 { lit } else { gem });
                        c.line(0, 0, x, y, 1, WHITE);
                    }
                }
            }
            11 => {
                for s in [-1, 1] {
                    for j in 0..if myth { 3 } else { 1 } {
                        let tip = s * (17 - j * 2);
                        let y = 13 + j + lift;
                        c.line(0, 0, tip - 1, y - 1, 3, ink);
                        c.line(0, 0, tip, y, 2, if j == 0 { body } else { lit });
                        c.line(0, 0, tip, y, 1, gem);
                    }
                }
            }
            _ => {
                for j in 0..if myth { 5 } else { 3 } {
                    // Ice crystals rise in sequence along the shell's ridge.
                    let x = 2 + j * 3;
                    let y = -14 + j + round((t * 4. + j as f32).sin() * 2.);
                    for k in 0..12 {
                        let r = (k / 2).min(2);
                        c.rect(x - r, y + k, 2 * r + 1, 1, ink);
                        c.rect(x - r + 1, y + k, r, 1, lit);
                        c.rect(x, y + k, 1, 1, if k > 6 { body } else { WHITE });
                    }
                }
            }
        }
    }
    match id {
        9 => dragon(c, t, p),
        10 => tiger(c, t, p),
        11 => phoenix(c, t, p),
        12 => tortoise(c, t, p),
        _ => {}
    }
    if stage == 1 {
        return;
    }
    let [ink, shade, body, lit, light, gem, _, _] = p;
    let accent = if myth { 0xffc531 } else { gem };
    match id {
        9 => {
            let bob = round((3. * t).sin());
            let x = 12;
            let y = 9 - bob;
            c.oval(x, y, 4, 4, ink);
            c.oval(x, y, 3, 3, body);
            c.oval(x, y - 1, 2, 2, gem);
            glint(c, x - 1, y - 1, light);
            if myth {
                stamp(
                    c,
                    -4,
                    -16 + bob,
                    p,
                    &[
                        "....h....",
                        "h..glg..h",
                        ".gggagg..",
                        ".llghgll.",
                        "..lllll..",
                    ],
                );
                for i in 0..6 {
                    let x = -12 + i * 3;
                    let y = 3 + round((3. * t + i as f32).sin());
                    c.rect(x, y, 2, 1, gem);
                    c.rect(x + 1, y + 1, 1, 1, light);
                }
            }
        }
        10 => {
            let rise = round((t * 4.8 - 0.6).sin());
            stamp(
                c,
                1,
                -12 + rise,
                p,
                &[
                    "....a....",
                    "a..aha..a",
                    "kaaakaakk",
                    ".kahhhak.",
                    "..kkakk..",
                    "...khk...",
                ],
            );
            if myth {
                for s in [-1, 1] {
                    c.line(5 + s, -9 + rise, 5 + s * 6, -15 + rise, 2, accent);
                    c.line(5 + s, -9 + rise, 5 + s * 6, -15 + rise, 1, WHITE);
                    let x = 5 + s * 8;
                    c.rect(x, 2 + rise, 1, 5, accent);
                    glint(c, x, 6 + rise, lit);
                }
                glint(c, 5, -13 + rise, accent);
            }
        }
        11 => {
            let rise = round(1.3 * (t * 5.3).sin());
            for s in [-1, 1] {
                let spread = if myth { 3 } else { 2 };
                for i in 0..spread {
                    let x = (9 + i * 3) * s;
                    let y = rise - 6 + 3 * i;
                    c.oval(x, y, 2, 2, shade);
                    glint(c, x, y, if myth { 0x50f4f9 } else { gem });
                }
                if myth {
                    c.line(0, -12 + rise, 6 * s, -16 + rise, 2, accent);
                    c.line(0, -12 + rise, 6 * s, -16 + rise, 1, light);
                    glint(c, 6 * s, -16 + rise, light);
                }
            }
        }
        _ => {
            // Concentric hexagonal bands rotate around the central scute.
            for ring in 0..if myth { 2 } else { 1 } {
                let a = t * (if ring == 0 { 1. } else { -1. });
                let point = |i: i32| {
                    let phi = a + i as f32 * std::f32::consts::TAU / 6.;
                    let r = 5. + ring as f32 * 3.;
                    (-3 + round(r * phi.cos()), 1 + round(r * phi.sin()))
                };
                for j in 0..6 {
                    let (x, y) = point(j);
                    let (u, v) = point(j + 1);
                    c.line(x, y, u, v, 1, if ring == 1 { accent } else { lit });
                    c.rect(x, y, 1, 1, light);
                }
            }
            c.oval(-3, 1, 3, 3, ink);
            glint(c, -3, 1, gem);
        }
    }
}
