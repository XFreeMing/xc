//! The two evolved forms share their pigments with the attack renderer.
//! Keep the eyes, species silhouette and wing joints stable across upgrades.
use super::*;

const AWAKEN: [Coat; 12] = [
    [0x531245, 0xc33376, 0xff6f9c, 0xffdee6, 0x48efbd],
    [0x25175b, 0x8b55da, 0xe0cfff, 0xfff5ff, 0x46fafa],
    [0x211454, 0x394bee, 0x46deff, 0xecfffa, 0xffce35],
    [0x0b2946, 0x0965ac, 0x28e6dc, 0xcfffd4, 0xeaff63],
    [0x4c1c68, 0xb957b8, 0xffbada, 0xfff6d7, 0xffbf26],
    [0x3b1e55, 0x6a38af, 0xd99dff, 0xffdbfd, 0x77ffd4],
    [0x1e1b63, 0x4453e3, 0x9f89ff, 0xe3f5ff, 0xff95ea],
    [0x27175b, 0x7541c5, 0xab9aff, 0xdafff6, 0x78fbc4],
    [0x140f43, 0x1637a5, 0x0076d9, 0x36faff, 0xe2d4ff],
    [0x0d194e, 0x2454b2, 0x40bef2, 0x90ffff, 0x41ffdb],
    [0x4a0f38, 0x941059, 0xff2062, 0xff9e32, 0xffb0d4],
    [0x0e1342, 0x094090, 0x1185c8, 0x83eeff, 0x98ffdc],
];
const MYTH: [Coat; 12] = [
    [0x682644, 0xf27037, 0xffce2f, 0xfff9d5, 0xff457c],
    [0x701942, 0xe94b70, 0xffecd5, 0xffffff, 0xffbe25],
    [0x401352, 0xca3db3, 0xffcb32, 0xfffcdf, 0x63faff],
    [0x092945, 0x067068, 0x61ff77, 0xfff9af, 0xffb624],
    [0x492360, 0x91a2db, 0xfffedd, 0xffffff, 0xf69f20],
    [0x241945, 0x3f3489, 0x8174d8, 0xffecd4, 0xffce33],
    [0x001857, 0x0066b9, 0x1eeed5, 0xedffff, 0xffd757],
    [0x450d55, 0xb51bb9, 0xff77df, 0xffefd6, 0x56ffff],
    [0x291336, 0xa14023, 0xfda91a, 0xfff886, 0x48ffff],
    [0x2b0e46, 0x632c96, 0xbd76eb, 0xfff6fb, 0xffcc4c],
    [0x620729, 0xb12d18, 0xf8870d, 0xffdc36, 0xfffc98],
    [0x140838, 0x302282, 0x8431ca, 0x42fcff, 0xffcf50],
];

pub(super) fn livery(id: u8, stage: u8) -> Coat {
    let i = usize::from(id - 1);
    match stage {
        2 => AWAKEN[i],
        3 => MYTH[i],
        _ => COATS[i],
    }
}

// A tapered plume with a separate rim and spine.
fn plume(c: &mut Image, at: (i32, i32), tip: (i32, i32), p: Coat) {
    let [ink, shade, coat, lit, _] = p;
    let (x, y) = at;
    let (u, v) = tip;
    let n = (u - x).abs().max((v - y).abs()).max(1);
    for pass in 0..2 {
        for i in 0..=n {
            let a = x + (u - x) * i / n;
            let b = y + (v - y) * i / n;
            let w = (n - i).min(2).min(i + 1);
            if pass == 0 {
                c.oval(a, b, w, w, ink)
            } else {
                c.oval(
                    a,
                    b,
                    (w - 1).max(0),
                    (w - 1).max(0),
                    if i * 2 > n { coat } else { shade },
                );
                c.rect(a, b, 1, 1, if 2 * i < n { coat } else { lit });
            }
        }
    }
}

fn jewel(c: &mut Image, x: i32, y: i32, ink: Color, gem: Color) {
    c.oval(x, y, 2, 2, ink);
    c.oval(x, y, 1, 1, gem);
    c.rect(x, y - 1, 1, 1, WHITE);
}

pub(super) fn fairy(c: &mut Image, id: u8, stage: u8, t: f32) {
    let p = livery(id, stage);
    if stage == 1 {
        return sprite(c, id, p, t);
    }
    let [ink, shade, coat, lit, gift] = p;
    let myth = stage == 3;
    let q = t * 4.8;
    let pulse = round(q.sin());
    let gold = if myth { 0xffce45 } else { gift };
    for s in [-1, 1] {
        let sway = round((q + s as f32).cos());
        match id {
            1 => {
                // Lotus petals unfurl behind the old corolla.
                for (x, y) in [(8, -7), (10, -3), (8, 6)] {
                    plume(c, (s * 3, 1), (s * x, y + sway), p);
                }
                if myth {
                    plume(
                        c,
                        (s * 2, 0),
                        (s * 4, -10 + pulse),
                        [ink, gift, coat, lit, shade],
                    );
                    plume(
                        c,
                        (s * 2, 3),
                        (s * 5, 9 + sway),
                        [ink, 0x009286, 0x4fffb7, WHITE, shade],
                    );
                }
            }
            2 => {
                // A fan of independently swaying fox tails.
                let tails: &[(i32, i32)] = if myth {
                    &[(7, -9), (10, -4), (10, 2), (7, 8)]
                } else {
                    &[(10, -5)]
                };
                for (j, &(x, y)) in tails.iter().enumerate() {
                    let lift = round((q - 0.8 * j as f32 + s as f32).sin());
                    plume(
                        c,
                        (s * 2, 3),
                        (s * x, y + lift),
                        [ink, shade, coat, gift, lit],
                    );
                    c.oval(x * s, y + lift, 1, 1, gift);
                    c.rect(x * s, y + lift, 1, 1, WHITE);
                }
            }
            3 => {
                // Elliptic orbital ring, diamonds and meteor streamers.
                for x in -10i32..=10 {
                    let y = round((1. - (x as f32 / 10.).powi(2)).sqrt() * 3.) * s - x / 3;
                    c.rect(x, y, 1, 1, gift);
                }
                jewel(c, 9 * s, -3 * s + sway, ink, lit);
                if myth {
                    for i in 0..3 {
                        plume(
                            c,
                            (4 * s, -1),
                            (s * (9 - i * 2), -6 - 2 * i + pulse),
                            [ink, shade, gift, lit, coat],
                        );
                    }
                }
            }
            4 => {
                // Forked pinions and a peacock's eye at the tip.
                for j in 0..3 {
                    let x = s * (10 - j);
                    let y = -7 + 4 * j + pulse;
                    plume(c, (2 * s, 0), (x, y), p);
                }
                if myth {
                    for j in 0..3 {
                        let (x, y) = (s * (9 - 3 * j), 6 + j + sway);
                        plume(c, (0, 3), (x, y), [ink, 0x03569e, 0x14d4f4, lit, coat]);
                        jewel(c, x, y, ink, gift);
                    }
                }
            }
            5 => {
                // A solid, stepped crescent cradling the rabbit.
                let r = if myth { 10 } else { 8 };
                for x in 0..=r {
                    let lower = round(((r * r - x * x) as f32).sqrt());
                    let y = lower + 1;
                    let edge = if x == r { y - 4 } else { y - 2 };
                    c.rect(s * x, edge - 1, 1, y - edge + 2, ink);
                    c.rect(s * x, edge, 1, y - edge, gold);
                    c.rect(s * x, edge, 1, 1, lit);
                }
                if myth {
                    for i in 0..3 {
                        plume(
                            c,
                            (4 * s, 0),
                            ((10 - i) * s, -7 + 3 * i + sway),
                            [ink, shade, lit, gold, coat],
                        );
                    }
                }
            }
            6 => {
                // Two curling tails and a knotted neck ribbon.
                for i in 0..13 {
                    let a = i as f32 * 0.34 + 0.82;
                    let x = (8 + round(a.cos() * 2.)) * s;
                    let y = round(a.sin() * 4.) + sway;
                    c.oval(x, y, 1, 1, ink);
                    c.rect(x, y, 1, 1, if i % 4 < 2 { lit } else { coat });
                }
                jewel(c, s * 9, -4 + sway, ink, gold);
                if myth {
                    plume(
                        c,
                        (0, 4),
                        (s * 8, 8 + sway),
                        [ink, 0xc03d53, 0xff547a, gold, gift],
                    );
                }
            }
            7 => {
                // Fin sails, breaching foam and luminous whalesong.
                if s == 1 {
                    for j in 0..3 {
                        plume(
                            c,
                            (-5, 0),
                            (-10, -6 + j * 5 + sway),
                            [ink, shade, coat, if myth { gold } else { lit }, gift],
                        );
                    }
                }
                if myth {
                    plume(c, (s * 2, 2), (s * 9, 6 + sway), p);
                    for i in 0..3 {
                        let x = s * (5 + 2 * i);
                        let y = -8 + sway + i;
                        c.oval(x, y, 2, 2, shade);
                        c.oval(x, y, 1, 1, if i == 0 { gift } else { coat });
                        c.rect(x, y - 1, 1, 1, WHITE);
                    }
                }
            }
            8 => {
                // Swallowtail streamers move opposite to the upper wings.
                let dx = s * (9 + round((t * 8.5).sin()));
                plume(c, (0, -1), (dx, -9 + sway), p);
                plume(c, (0, 1), (dx, 6 - sway), p);
                if myth {
                    for i in 0..8 {
                        c.rect(dx - s * i / 2, 3 + i, 1, 1, gold);
                    }
                    jewel(c, dx - s * 3, 9, shade, gift);
                    jewel(c, dx - s, -8 + sway, shade, gift);
                }
            }
            _ => {}
        }
    }
    sprite(c, id, p, t);
    // Eye aperture remains untouched. The upper plume and collar animate
    // with separate phases, without moving the face itself.
    if myth {
        let y = match id {
            1 | 3 => -8,
            5 => -5,
            _ => -6,
        };
        for s in [-1, 1] {
            c.line(s, y + 1, 3 * s, y - 1, 1, gold);
            c.rect(s * 3, y - 2, 1, 1, WHITE);
        }
        jewel(c, 0, y - 1, ink, if gift == gold { lit } else { gift });
        if matches!(id, 1 | 2 | 6 | 8) {
            jewel(c, 0, 6, ink, gold);
        }
    } else if matches!(id, 2 | 4 | 6 | 7) {
        jewel(c, 0, 6, ink, gift);
    }
}
