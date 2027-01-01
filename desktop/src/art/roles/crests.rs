//! Field insignia. The brow starts ten pixels below the origin. Wider
//! ornaments may hang beside the cheek, outside the reduced face mask.
use super::*;

type Silk = [Color; 5];

fn band(c: &mut Image, silk: Silk) {
    for x in -12i32..12 {
        let y = 2 + (12 - x.abs()) / 5;
        c.rect(x, y, 1, 5, INK);
        for (i, tint) in [silk[4], silk[2], silk[1]].into_iter().enumerate() {
            c.rect(x, y + i as i32 + 1, 1, 1, tint);
        }
    }
}

fn headphones(c: &mut Image, silk: Silk) {
    for x in [-17, 11] {
        motif(
            c,
            x,
            5,
            silk,
            &[
                "..###", ".#xxs#", "#wszs#", "#s45t#", "#z54a#", "#z42z#", "#s321#", "#sz1z#",
                ".#ss#", "..##",
            ],
        );
    }
}

fn gem(c: &mut Image, x: i32, y: i32, silk: Silk) {
    motif(
        c,
        x - 2,
        y - 2,
        silk,
        &["..g", ".ywg", "y54gb", ".g3b", "..b"],
    );
}

pub(super) fn draw(c: &mut Image, role: u8, silk: Silk) {
    match role {
        6..=10 => cosmos(c, role, silk),
        11..=15 => engineering(c, role, silk),
        16..=20 => earth(c, role, silk),
        21..=25 => care(c, role, silk),
        26..=30 => humanities(c, role, silk),
        31..=36 => stage(c, role, silk),
        37..=42 => society(c, role, silk),
        43..=47 => action(c, role, silk),
        // Appended roles have a complete crest before custom art is supplied.
        // Four plumes encode four stable heights without touching the eyes.
        _ => {
            band(c, silk);
            for (j, x) in [-9, -3, 3, 9].into_iter().enumerate() {
                let y = 1 - 2 * i32::from((role >> (j * 2)) & 3);
                c.rect(x - 2, y, 5, 5 - y, INK);
                c.rect(x - 1, y, 3, 4 - y, silk[3]);
                gem(c, x, y + 1, silk);
            }
        }
    }
}

fn cosmos(c: &mut Image, role: u8, p: Silk) {
    match role {
        // Sealed helmet with a gold sun visor, raised to show the pilot.
        6 => {
            motif(
                c,
                -15,
                -6,
                p,
                &[
                    "..........##########",
                    ".......###wwwwwwwwxx###",
                    ".....##wwwxx444444xxsxx##",
                    "....#wwwxxx43222234xxssxx#",
                    "...#wwwxxx43ssssss34xxxxss#",
                    "..#wwxxszzzzzzzzzzzzzzsxxss#",
                    "..#wxszgywwwwyyyyyggggbzsxs#",
                    ".#wxzgywwyyyyggooooooggbzxxs#",
                    ".#wxzgggbbzzzzzzzzzzzbbgzxxs#",
                    "#wxszzzz##############zzzsxxs#",
                    "#wxszz##..............##zzsxs#",
                    "#wxs##..................##sxs#",
                    "#wxs#....................#sxs#",
                    "#wxs#....................#sxs#",
                ],
            );
            headphones(c, p);
            motif(
                c,
                -18,
                -3,
                p,
                &[
                    ".##", "#tt#", "#tw#", ".##", ".s#", ".s#", ".s#", ".s#", ".s#",
                ],
            );
        }
        // Winged cap. An ivory swallow spans both panels.
        7 => {
            motif(
                c,
                -14,
                -5,
                p,
                &[
                    ".........###########",
                    ".....####wwwwwwwwxxx###",
                    "..###wwwwwwwwwwwwwwwwxx##",
                    ".#wwwwwwwwwwwwwwwwwwwxxxx#",
                    "#wwwxxxxxxxxxxxxxxxxxxsss#",
                    "#xxszzzzzzzzzzzzzzzzzzzzs#",
                    ".#z1ygbbzggggggggzbbggb1#",
                    "..#1gyyggyyggggyyggyyg1#",
                    "...#1111111111111111111##",
                    "....#gbygyyyyyyyygggggby##",
                    ".....#zssxxxsssssssssssss##",
                    "......##zzzzzzzzzzzzzzzzzz#",
                    "........##################",
                ],
            );
            motif(
                c,
                -8,
                -1,
                p,
                &[
                    ".......##",
                    "wwyx..#gg#..xyww",
                    ".xyyg#ywwg#gyyx",
                    "..sggggwyggggs",
                    ".....#bygb#",
                    "......#bb#",
                ],
            );
        }
        // Three tilted electron shells, each with its own bright particle.
        8 => {
            let (x0, y0) = (-4, 1);
            for a in [-0.45f32, 0.45, 0.] {
                let (sin, cos) = a.sin_cos();
                let mut last = (0, 0);
                for i in 0..=46 {
                    let (s, t) = (i as f32 * std::f32::consts::TAU / 46.).sin_cos();
                    let (x, y) = (t * 12., s * if a == 0. { 6. } else { 3. });
                    let pt = (x0 + round(x * cos - y * sin), y0 + round(x * sin + y * cos));
                    if i > 0 {
                        c.line(
                            last.0,
                            last.1,
                            pt.0,
                            pt.1,
                            1,
                            if a == 0. { GOLD } else { p[3] },
                        );
                    }
                    last = pt;
                }
            }
            for (x, y) in [(-15, -3), (7, -3), (-11, 6)] {
                c.oval(x, y, 2, 2, p[1]);
                c.oval(x, y, 1, 1, IVORY);
                c.rect(x, y, 1, 1, 0xffffff);
            }
            motif(
                c,
                -8,
                -2,
                p,
                &[
                    "..###",
                    ".#55w43#",
                    "#5w55432#",
                    "#55w4432#",
                    "#3443321#",
                    ".#22211#",
                    "..#####",
                ],
            );
        }
        // A small triangle is set into each corner of the diadem.
        9 => {
            c.line(-12, 2, 5, 6, 1, GOLD);
            c.line(-12, 4, 5, 8, 1, p[3]);
            for (x, y) in [(4, -6), (-2, 0), (10, 0)] {
                motif(
                    c,
                    x - 5,
                    y,
                    p,
                    &[
                        ".....#",
                        "....#y#",
                        "...#gyg#",
                        "..#g#2#g#",
                        ".#g#232#g#",
                        "#wyyyyyyyg#",
                        ".#bbbbbbb#",
                    ],
                );
            }
            c.rect(14, 6, 1, 9, GOLD);
            gem(c, 14, 13, p);
        }
        // Stratocumulus and a fork of lightning.
        10 => {
            motif(
                c,
                -16,
                -6,
                p,
                &[
                    ".........#####",
                    ".......##wwwww##",
                    "......#wwwxxxxxw#",
                    "...####wwxxxxxx55#..###",
                    "..#wwwwxxxxx55555###www###",
                    ".#wwwxxxx5555555xwwwwxxxxw#",
                    ".#wxxx55555555555xxxxx5555#",
                    "#wxx55555554445555555555444#",
                    "#x5555544444444455544444333#",
                    ".#54444333gwwyyg4433333322#",
                    "..########yyyg############",
                    ".........#yyg#",
                    "........#yygggg#",
                    "........###gyg#",
                    "..........#gg#",
                    ".........#gb#",
                ],
            );
            for (x, y) in [(-14, 6), (-17, 10), (12, 6), (15, 10)] {
                motif(c, x, y, p, &["..4", ".45", "45", "4"]);
            }
        }
        _ => unreachable!(),
    }
}

fn engineering(c: &mut Image, role: u8, p: Silk) {
    match role {
        // A fortified miniature city, complete with slit windows.
        11 => {
            band(c, p);
            for (x, y) in [(-14, -3), (6, -3), (-4, -6)] {
                motif(
                    c,
                    x,
                    y,
                    p,
                    &[
                        "##.##.##", "#w#wy#y#", "#yygggg#", ".#xxss#", ".#wszs#", ".#wszs#",
                        ".#xxss#", ".#ssss#", "#ggyygg#", "#bbbbbb#",
                    ],
                );
            }
            gem(c, 0, 5, p);
        }
        // A linked lattice of synthetic neurons.
        12 => {
            headphones(c, p);
            let nodes = [
                (-14, 4),
                (-9, -2),
                (-6, 5),
                (0, 1),
                (5, -4),
                (8, 5),
                (14, 1),
            ];
            for (i, j) in [
                (0, 1),
                (0, 2),
                (1, 2),
                (1, 3),
                (2, 3),
                (3, 4),
                (3, 5),
                (4, 5),
                (4, 6),
                (5, 6),
            ] {
                let ((x, y), (a, b)) = (nodes[i], nodes[j]);
                c.line(x, y, a, b, 2, p[0]);
                c.line(x, y, a, b, 1, p[3]);
            }
            for (x, y) in nodes {
                c.oval(x, y, 2, 2, p[1]);
                c.oval(x, y, 1, 1, 0x57f0f1);
                c.rect(x, y, 1, 1, IVORY);
            }
            gem(c, 0, 1, p);
        }
        // Processor pins and a mirrored, raised HUD.
        13 => {
            motif(
                c,
                -14,
                0,
                p,
                &[
                    "..#########################",
                    ".#sxxxxssssssssssssssxxxxss#",
                    "#sz1111111111111111111111zz#",
                    "#s#35wwt4433333333tw44433z1#",
                    "#s#3wwt4433333333tw443322z1#",
                    "#z#3wt4433333333tw4333221zz#",
                    "#z#24433333322222222221111#",
                    ".#zzzzz111111111111zzzzzz#",
                    "..#######################",
                ],
            );
            motif(
                c,
                -15,
                -5,
                p,
                &[
                    "...g.g.g.g",
                    "...g.g.g.g",
                    "..#########",
                    "gg#5444444#gg",
                    "..#41yyy14#",
                    "gg#41gbg14#gg",
                    "..#41ggg14#",
                    "gg#4111114#gg",
                    "..#3333333#",
                    "..#########",
                    "...g.g.g.g",
                    "...g.g.g.g",
                ],
            );
        }
        // Suspension bridge and its vertical hangers.
        14 => {
            for x in -16i32..=16 {
                let gap = (x.abs() - 9).abs();
                let y = 2 - (8 - gap) * (8 - gap) / 8;
                c.rect(x, y, 1, 2, INK);
                c.rect(x, y, 1, 1, GOLD);
                if x % 2 == 0 {
                    c.rect(x, y + 1, 1, 4 - y, p[4]);
                }
            }
            for x in [-11, 7] {
                motif(
                    c,
                    x,
                    -6,
                    p,
                    &[
                        ".##", "#54#", "#43#", "#43#", "#52#", "#42#", "#52#", "#42#", "#52#",
                        "#42#", "#43#",
                    ],
                );
            }
            motif(
                c,
                -15,
                4,
                p,
                &[
                    "##############################",
                    "#xx5555555555555555555555555s#",
                    ".#22333223333333333332233322#",
                    "..##11################11##",
                ],
            );
        }
        // Sun disk, with angled arrays of photovoltaic cells.
        15 => {
            for side in [-1, 1] {
                let x = side * 10 - 6;
                motif(
                    c,
                    x,
                    -1,
                    p,
                    &[
                        ".##########",
                        "##aaxaaxaax#",
                        "#aaxaaxaaxz#",
                        "#xxxxxxxssz#",
                        "#aaxaaxaaxz#",
                        "#zszsszsszz#",
                        ".##########",
                    ],
                );
            }
            motif(
                c,
                -7,
                -6,
                p,
                &[
                    ".......g",
                    "..g....y....g",
                    "...y..ggg..y",
                    "....gyyyygb",
                    "...gywwwyygb",
                    "..gywwyyygggb",
                    "gggywyygggobggg",
                    "..gyyygggoob",
                    "...gyggooob",
                    "....bboobb",
                    "..g....g....g",
                    ".......y",
                ],
            );
        }
        _ => unreachable!(),
    }
}

fn earth(c: &mut Image, role: u8, p: Silk) {
    match role {
        // Young whale riding a foamy wave.
        16 => motif(
            c,
            -16,
            -6,
            p,
            &[
                "......xx...5",
                "........5.4...............###",
                ".........4.............###45#",
                "......##########...####5443#",
                "....##5555544444##.#4554443#",
                "...#55w55544433443###43433#",
                "..#55w5444433333343333332#",
                "..#55444#433333333333322#",
                "..#5444343333333333322##",
                "...#4443333###333322##....x5",
                "....#wwwwwxx#4422###...5.54",
                ".5...#xxxxsss#32#....554445",
                ".4555#########2#..x5544443",
                "..34555555555555554443322",
                ".....33344444444333222",
            ],
        ),
        // Mineral facets behind the miner's lamp.
        17 => {
            band(c, p);
            motif(
                c,
                -18,
                -6,
                p,
                &[
                    "...#....#",
                    "..#w#..#5#",
                    "..#w4##w43#",
                    "..#543#543#.#",
                    "#.#543#543##w#",
                    "#5#543#532#54#",
                    ".#w543432#543#",
                    "..#544331543#",
                    "...#3433343#",
                    "....#23222#",
                    ".....#####",
                ],
            );
            motif(
                c,
                -6,
                -3,
                p,
                &[
                    "...######",
                    "..#gyyyyg#",
                    ".#yywwwwyg#",
                    "#gywwyywwgb#",
                    "#gywyyggwgb#",
                    "#gywygggwgb#",
                    "#bywwyywwgb#",
                    ".#gywwwwyb#",
                    "..#bggggb#",
                    "...######",
                ],
            );
        }
        // Braided straw sun hat with two ears of wheat.
        18 => {
            motif(
                c,
                -17,
                -5,
                p,
                &[
                    "............##########",
                    "..........##yyygyyyygg##",
                    ".........#ygyyygyyygyggg#",
                    "........#gyyygyyygyyygygb#",
                    "........#ygoygygyoygygoyo#",
                    ".......#gyyyyyygyyyygggggb#",
                    ".......#334333433333322221#",
                    ".....##21111111111111111111##",
                    "...##yggyyyyygygyyyyyyggggggg##",
                    ".##yggyygyyyygyyyygyyygygyggggb##",
                    "#ygggyygggggggyyyyyggggggggoggoog#",
                    ".###bbbbbbbbbbbbbbbbbbbbbbbbbb###",
                    "....##########################",
                ],
            );
            for (x, y) in [(-18, -5), (-13, -6)] {
                motif(
                    c,
                    x,
                    y,
                    p,
                    &[
                        ".y", ".gg", "..g..y", "y.b.gg", "gg.gb", "..gg..g", ".y.b.gg", ".gg.gb",
                        "...gg", "....gb", ".....g",
                    ],
                );
            }
        }
        // Forked antlers and new leaves.
        19 => {
            for s in [-1, 1] {
                for (x, y, a, b) in [
                    (5, 5, 13, -1),
                    (13, -1, 12, -5),
                    (13, -1, 17, -3),
                    (9, 2, 8, -3),
                ] {
                    c.line(s * x - 1, y - 1, s * a - 1, b - 1, 3, INK);
                    c.line(s * x, y, s * a, b, 1, GOLD);
                }
            }
            motif(
                c,
                -15,
                -1,
                p,
                &[
                    "#.............#.............#",
                    "#5##.........#5#.........##5#",
                    ".#5xn##.....#5n3#.....##nx5#",
                    "..#5nn3##...#5n3#...##3nn5#",
                    "...##3nn3###5nnn3###3nn3##",
                    ".....##333n##nn3##n333##",
                    ".......###3nn###nn3###",
                    "..........###ggg###",
                ],
            );
            gem(c, 0, 6, p);
        }
        // Black glass and lava.
        20 => motif(
            c,
            -15,
            -6,
            p,
            &[
                "...........o....r....g",
                "..#.....r...gy..y.......o...#",
                "..#z#........oygo.........#z#",
                "...#sz#....#roggygo#....#sz#",
                "...#zszz#.#zro###orz#.#zzsz#",
                "....#szr##szro###zgrz##rzs#",
                ".#..#zzor#sroz#z#zrro#rozz#..#",
                ".#z##zzzo#rrz#zszz#rg#ozzz##z#",
                "..#zzzszrrz#z#zsz#z#rrzzszzz#",
                "...##zzzz#zzzz#z#zzzz#zzzz##",
                ".....####4432zz#zz2344####",
                ".........###433#334###",
                "............##gog##",
                "..............#g#",
            ],
        ),
        _ => unreachable!(),
    }
}

fn care(c: &mut Image, role: u8, p: Silk) {
    match role {
        // A pulse trace wraps round a surgical cap.
        21 => {
            motif(
                c,
                -13,
                -4,
                p,
                &[
                    ".........########",
                    ".....####wwwwwwww####",
                    "....#wwwwwwwwxxxxxxxs#",
                    "...#wwxxxxwwwwwwwwxxss#",
                    "..#wwxxxxxttttttttxxxss#",
                    "..#wxxttttttttttttttaas#",
                    "..#taaaaaaaaaaaaaaaaaaa#",
                    ".#1111111111131111111111#",
                    ".#2333333111343111111112#",
                    ".#wwwwwwww1w1w1w11wwwwww#",
                    ".#33333333w11w11ww111112#",
                    "..###########w##########",
                ],
            );
            motif(
                c,
                -15,
                0,
                p,
                &[
                    ".###.###",
                    "#pwr#prr#",
                    "#prrrrr2#",
                    "#rrrrr22#",
                    ".#rrr22#",
                    "..#r22#",
                    "...#2#",
                    "....#",
                ],
            );
        }
        // Soft butterfly wings and two delicate antennae.
        22 => {
            c.line(-7, 3, 9, 5, 1, GOLD);
            c.line(4, 6, 12, 4, 1, p[3]);
            motif(
                c,
                -18,
                -6,
                p,
                &[
                    ".##............##",
                    ".#p##.g....g.##w#",
                    ".#wpv#.g..g.#ww5#",
                    "..#wpv#gbbg#w544#",
                    "..#pp44#yy#5544#",
                    "...#pv43gg5443#",
                    "....#331bgg13#",
                    "...#5543ggb344#",
                    "..#5w533gb33455#",
                    "..#55v#gbb#4pw5#",
                    "...#4#....#4pp#",
                    "....#......###",
                ],
            );
            for (x, y) in [(-16, 14), (-14, 9)] {
                c.rect(x, 4, 1, y - 4, GOLD);
                gem(c, x, y, p);
            }
        }
        // Winged running shoe and split scarf.
        23 => {
            band(c, p);
            motif(
                c,
                -18,
                -6,
                p,
                &[
                    "####",
                    "#www##",
                    ".#xwww##",
                    "##xx5ww##",
                    "#wwwxxx55#..####",
                    ".#xxxx555###yyyg#",
                    "..#sss55#333gggg#",
                    "...###s#4ww3443g##",
                    ".....##4ww34xxx43##",
                    ".....#44333xx334443#",
                    ".....#2233xx33333444##",
                    ".....#wwwwwwwwwwwwwww#",
                    "......#xxxxxxxxxxxxxx#",
                    ".......##############",
                ],
            );
            motif(
                c,
                -18,
                6,
                p,
                &[
                    "....###", "...#54#", "..#443#", ".#43#2#", "#43#.2#", "#2#.##", ".#",
                ],
            );
        }
        // Cat ears, a little brass bell on each earring.
        24 => {
            motif(
                c,
                -15,
                -6,
                p,
                &[
                    ".##",
                    ".#5##",
                    ".#w54##",
                    "#544444##",
                    "#54ppr444##",
                    "#54ppprr443#",
                    "#54ppprr321#",
                    "#54prr321##",
                    "#533321##",
                    "#4311##",
                    ".####",
                ],
            );
            motif(
                c,
                4,
                -6,
                p,
                &[
                    "........##",
                    "......##5#",
                    "....##45w#",
                    "..##444445#",
                    ".##444rpp45#",
                    "#344rrppp45#",
                    "#123rrppp45#",
                    ".##123rrp45#",
                    "...##123335#",
                    ".....##1134#",
                    ".......####",
                ],
            );
            for x in [-14, 13] {
                c.rect(x, 4, 1, 5, GOLD);
                motif(c, x - 2, 8, p, &["..y", ".yyg", "#yggb", "#g#gb", ".bbb"]);
            }
            motif(
                c,
                -4,
                1,
                p,
                &[
                    "..w..w", "w......w", "w..55..w", "..5ww5", ".5wwww5", ".w5..5w",
                ],
            );
        }
        // Corked flask with luminous, bubbling liquid.
        25 => {
            c.line(-10, 4, 12, 2, 1, p[3]);
            c.line(-10, 5, 8, 6, 1, GOLD);
            motif(
                c,
                -16,
                -6,
                p,
                &[
                    "....#####",
                    "....#ygy#",
                    "...#wwxxs#",
                    "....#t.t#",
                    "....#t.t#",
                    "...#wx..t#",
                    "..#wx....t#",
                    ".#wx...t..t#",
                    ".#wxttttttt#",
                    "#wx55554443#",
                    "#w554w44433#",
                    "#x544443332#",
                    ".#x4433332#",
                    "..#xssssz#",
                    "...######",
                ],
            );
            for (x, y) in [(-15, -3), (-3, -2), (2, 1), (-16, 9)] {
                c.oval(x, y, 2, 2, p[2]);
                c.oval(x, y, 1, 1, p[3]);
                c.rect(x - 1, y - 1, 1, 1, 0xffffff);
            }
        }
        _ => unreachable!(),
    }
}

fn humanities(c: &mut Image, role: u8, p: Silk) {
    match role {
        // A bronze ding with handles, patina and a beast-face relief.
        26 => {
            band(c, p);
            motif(
                c,
                -10,
                -6,
                p,
                &[
                    "..#####......#####",
                    "..#ygg#......#ygg#",
                    "..#g.b#......#g.b#",
                    "##gyyyyggggggyyggg##",
                    "#yg33tn333nt333n33b#",
                    ".#gbgbggggggggbgbb#",
                    ".#3tn333gbbg33nt33#",
                    "..#gygbngyygnbgyg#",
                    "..#nbbng3tt3gnbbn#",
                    "...#g333gyyg333g#",
                    "...#bbbbbbbbbbbb#",
                    "...#gb#..##..#gb#",
                    "..#gbb#......#gbb#",
                    "..####........####",
                ],
            );
        }
        // Rejoined porcelain with a fine gilt seam.
        27 => {
            c.line(-13, 3, 15, -3, 3, INK);
            c.line(-13, 4, 15, -2, 1, IVORY);
            motif(
                c,
                -17,
                -6,
                p,
                &[
                    "......###",
                    "...###wxw###",
                    ".##www2wxwww##",
                    "#w3ww23wxw223w#",
                    "#w322wwxw3ww2w#",
                    ".#3wwwxgwwww3#",
                    "..#w23wg3xx2#",
                    "...#xwgwwxx#",
                    "...#32g2332#",
                    "..#wwwwgwww#",
                    ".#x33333g33x#",
                    "#xxxxxxgxxxxx#",
                    ".############",
                ],
            );
            for (x, y) in [(-16, 12), (-13, 9)] {
                c.rect(x, 5, 1, y - 5, p[4]);
                gem(c, x, y, p);
            }
            gem(c, 13, 0, p);
        }
        // Overlapping speech balloons and an interpreter headset.
        28 => {
            headphones(c, p);
            motif(
                c,
                -13,
                -6,
                p,
                &[
                    "..###########",
                    ".#wwwwwwwwwww#",
                    "#wwwwwwwwwwwww#",
                    "#ww33ww33ww33w#",
                    "#ww33ww33ww33w#",
                    "#xwwwwwwwwwwwx#",
                    ".#xxxxxxxxxxx#",
                    "..###xx######",
                    "....#x#",
                    "....##",
                ],
            );
            motif(
                c,
                -1,
                -2,
                p,
                &[
                    "..###########",
                    ".#55555555544#",
                    "#544444444443#",
                    "#441141141143#",
                    "#441141141143#",
                    "#433333333332#",
                    ".#3322222222#",
                    "..#######22#",
                    ".........#2#",
                    "..........##",
                ],
            );
        }
        // A camera mounted on a reporter's field cap.
        29 => {
            motif(
                c,
                -13,
                -4,
                p,
                &[
                    "........########",
                    "....####55544322###",
                    "..##544444433322221##",
                    ".#5444344433322222111#",
                    "#444433433332222211111#",
                    "#433333433322221111111#",
                    "#333332322221111111111#",
                    "#2222222222111111111111###",
                    "#2111111111222333344444455####",
                    ".#111111###111222223333333334#",
                    "..#######..##################",
                ],
            );
            motif(
                c,
                -16,
                -5,
                p,
                &[
                    "....######",
                    "...#xxxxss#",
                    ".##zzzzzzzz##",
                    "#xxxssxxssrzz#",
                    "#szz####zzzzz#",
                    "#zz#xtta#zzsz#",
                    "#zz#wta1#zzzz#",
                    "#zz#ta11#zzzz#",
                    "#zzs####szzzz#",
                    ".############",
                ],
            );
        }
        // A mortarboard, a tassel and an open gold-edged book.
        30 => {
            motif(
                c,
                -17,
                -6,
                p,
                &[
                    "...............####",
                    "...........####ssss####",
                    ".......####sssszzzzssss####",
                    "...####sssszzzzzzzzzzzzssss####",
                    "###sssszzzzzzzzgyygzzzzzzzzssss###",
                    ".##zzzzzzzzzzzzzzzzzzzzzzzzzzzz##",
                    "....####zzzzzzzzzzzzzzzzzz####",
                    "........##################",
                    "........#2222222222222222#",
                    "........#2111111111111112#",
                    "........##################",
                ],
            );
            c.line(-1, -2, -14, 1, 1, GOLD);
            c.rect(-14, 1, 1, 9, GOLD);
            motif(
                c,
                -16,
                7,
                p,
                &["..g", ".ygg", "..b", ".433", ".423", ".422", ".3.2"],
            );
            motif(
                c,
                -6,
                0,
                p,
                &[
                    ".###....###",
                    "#yyy####yyy#",
                    "#ywwyggywwy#",
                    "#ywwyggywwy#",
                    "#yxxg22gxxy#",
                    "#gggyggyggg#",
                    ".###byyb###",
                    "....####",
                ],
            );
        }
        _ => unreachable!(),
    }
}
fn stage(c: &mut Image, role: u8, p: Silk) {
    match role {
        // The film leader pokes out from under a striped clapperboard.
        31 => {
            motif(
                c,
                -13,
                2,
                p,
                &[
                    "##########################",
                    "#zxszzxszzxszzxszzxszzxsz#",
                    "#zzzzzzzzzzzzzzzzzzzzzzzz#",
                    "#133321333213332133321333#",
                    "#122221222212222122221222#",
                    "#zzzzzzzzzzzzzzzzzzzzzzzz#",
                    "#zxszzxszzxszzxszzxszzxsz#",
                    "##########################",
                ],
            );
            motif(
                c,
                -16,
                -6,
                p,
                &[
                    ".............####",
                    "..........###xxzz#",
                    ".......###xxzz###",
                    "....###xxzz###",
                    ".###xxzz###",
                    "#wxzz################",
                    "#gxzzwwzzwwzzwwzzwwz#",
                    "#yzxwwzzwwzzwwzzwwzz#",
                    "#zzzzzzzzzzzzzzzzzzz#",
                    "#zwwwwwwwwwwwwwwwwwz#",
                    "#zzzzzzzzzzzzzzzzzzz#",
                    "#zssssssssssssszrrrz#",
                    "#zzzzzzzzzzzzzzzzzzz#",
                    ".###################",
                ],
            );
        }
        // Pair of notes suspended over large padded headphones.
        32 => {
            for x in -14i32..=14 {
                let y = -3 + x * x / 24;
                c.rect(x, y, 1, 4, INK);
                c.rect(x, y + 1, 1, 2, p[3]);
                c.rect(x, y + 1, 1, 1, p[4]);
            }
            headphones(c, p);
            motif(
                c,
                0,
                -6,
                p,
                &[
                    "........####",
                    "....####gyyg#",
                    "...#yygggggg#",
                    "...#gggbbbyg#",
                    "...#yg#...#g#",
                    "...#yg#...#g#",
                    "...#yg#..##g#",
                    "...#yg#.#yyg#",
                    "..##gg#.#ggb#",
                    ".#yggg#..###",
                    "#ywggb#",
                    "#gggb#",
                    ".####",
                ],
            );
            gem(c, -14, 9, p);
            gem(c, 14, 9, p);
        }
        // Paint-spattered beret with a loaded brush.
        33 => {
            motif(
                c,
                -15,
                -6,
                p,
                &[
                    ".........###",
                    "......###454#####",
                    "...###55555554443###",
                    "..#55445444444443322###",
                    ".#544444444443333322222##",
                    "#544444443333333333222222#",
                    "#444rr43333333322222211222#",
                    "#433orr33ggg32222211111112#",
                    ".#33o3333gg222aa2111111111#",
                    "..#32222222222aa111111111#",
                    "...#21111111111111111111#",
                    "....####################",
                ],
            );
            c.line(-14, 8, 0, 0, 3, INK);
            c.line(-14, 9, 0, 1, 1, GOLD);
            motif(
                c,
                -18,
                4,
                p,
                &[
                    "......xx", ".....xxs", "....xsx", "...#ws", "..#xw#", ".#wwx#", ".#wro#",
                    "#rro#", "#rr#", "###",
                ],
            );
        }
        // Heart pickup with a cross pad and two action buttons.
        34 => {
            motif(
                c,
                -14,
                -2,
                p,
                &[
                    "..########.........########",
                    ".#xxswwxxs#########xxwwwxxs#",
                    "#wwzzwwwwxssssssssswwwwrwwxs#",
                    "#wzzzzwwwwxxxxxxxxxxxwrrwwxs#",
                    "#wzzzzwwwwwwwwwwwwwwwnwwwwxs#",
                    "#wwzzwwwwxxsssssssxwnnwxxxs#",
                    "#wwwwwwxxszzzzzzzzsxxxxxxxs#",
                    "#xxxxxssz##########zssssssz#",
                    "#ssssszz#..........#zzzzzz#",
                    ".######.............######",
                ],
            );
            motif(
                c,
                -6,
                -6,
                p,
                &[
                    ".####..####",
                    "#prrr##rrrr#",
                    "#pwrrrrrrr2#",
                    "#rrrrrrrr22#",
                    ".#rrrrrr22#",
                    "..#rrrr22#",
                    "...#rr22#",
                    "....#22#",
                    ".....##",
                ],
            );
        }
        // Tailor's shears close on a folded ribbon.
        35 => {
            motif(
                c,
                -15,
                -5,
                p,
                &[
                    "..###.......###",
                    ".#yyg#.....#gyy#",
                    "#gy..g#...#g..yg#",
                    "#g...b#...#b...g#",
                    ".#gbbg#...#gbbg#",
                    "..####s#.#s####",
                    "......#wxw#",
                    ".......#g#",
                    ".....#xwsws#",
                    "...#xws#.#sws#",
                    "..#ws#.....#sws#",
                    ".###.........###",
                ],
            );
            motif(
                c,
                0,
                -5,
                p,
                &[
                    "..##......##",
                    ".#54##..##45#",
                    "#5w434##434w5#",
                    "#544324432344#",
                    "#44333gg33343#",
                    ".#343gyyg343#",
                    ".#4333gg3334#",
                    ".#3322##2233#",
                    "..##32##23##",
                    "....##..##44#",
                    "..........#43#",
                    "...........#43#",
                    "...........#43#",
                    "............#3#",
                    "............#3#",
                    "............#3#",
                ],
            );
        }
        // A pleated fan with two ribbons streaming to the side.
        36 => {
            motif(
                c,
                -19,
                -6,
                p,
                &[
                    ".......########",
                    "....###yygyyygy###",
                    "..##yyg54g555g54yg##",
                    ".#yy54434g444g43445y#",
                    "#g544g434g333g34g445g#",
                    ".#g543g33g232g3g345g#",
                    "..#g443g32g3g2g344g#",
                    "...##433g3g3g3g33##",
                    ".....##33gyyyg3##",
                    ".......#gywpwyg#",
                    "......#434gyg34#",
                    "....#434######43#",
                    "....#434#.....###",
                    "...#434#",
                    "..#444#",
                    "..#43#",
                    "...#43#",
                    "...#43#",
                    "...#34#",
                    "...#54#",
                    "..#5#",
                    "...#",
                ],
            );
            c.line(-4, 4, 13, 1, 1, GOLD);
            c.line(1, 4, 14, 3, 1, p[3]);
            gem(c, 12, 2, p);
        }
        _ => unreachable!(),
    }
}

fn society(c: &mut Image, role: u8, p: Silk) {
    match role {
        // Twin suspended pans of a scale.
        37 => {
            band(c, p);
            c.rect(-1, -4, 3, 10, INK);
            c.rect(0, -4, 1, 10, IVORY);
            c.rect(-12, -2, 25, 3, INK);
            c.rect(-12, -1, 25, 1, GOLD);
            gem(c, 0, -3, p);
            for x in [-11, 11] {
                c.line(x, -1, x - 4, 6, 1, IVORY);
                c.line(x, -1, x + 4, 6, 1, IVORY);
                motif(
                    c,
                    x - 6,
                    5,
                    p,
                    &[
                        "#############",
                        "#yyyyyyyyyyg#",
                        ".#ggggggggb#",
                        "..##bbbbbb#",
                        "....#####",
                    ],
                );
            }
            gem(c, 0, 6, p);
        }
        // Dove with olive sprig.
        38 => {
            c.line(-9, 5, 10, 3, 1, GOLD);
            motif(
                c,
                -17,
                -6,
                p,
                &[
                    ".###......#",
                    "..#ww##..#x#",
                    ".##wwwx##wx#",
                    ".#xxxwwwwxx#...####",
                    "..##wwwxxxwx###wwww#",
                    "...#xxwwwwwxxxww#wwgg",
                    "....##xxwwwwwwwwwxs#..nn",
                    ".......#xxwwwwwwwxs#.n33",
                    "......##xwwwwwwwxs#..3n..nn",
                    "....##xxwwwwwwxxs#....333n",
                    "..##xxwwwwwxxss##......33",
                    ".#xxxwxxxs#####........n33",
                    ".#xxxs###................3",
                    ".####",
                ],
            );
        }
        // An illuminated, stepped skyline with an observation tower.
        39 => {
            for (x, h) in [(-13, 8), (-8, 11), (-3, 13), (2, 8), (7, 10)] {
                c.rect(x, 8 - h, 6, h, INK);
                c.rect(x + 1, 9 - h, 4, h - 2, p[1]);
                c.rect(x + 1, 9 - h, 1, h - 2, p[3]);
                for y in (10 - h..7).step_by(3) {
                    c.rect(x + 2, y, 2, 1, if (x + y) % 2 == 0 { IVORY } else { p[4] });
                }
            }
            c.rect(-1, -6, 2, 4, GOLD);
            c.rect(-14, 6, 28, 2, INK);
            c.rect(-14, 6, 28, 1, GOLD);
        }
        // An express-courier cap with a winged parcel.
        40 => {
            motif(
                c,
                -13,
                -4,
                p,
                &[
                    "........########",
                    "....####55544433###",
                    "...#554444443332222##",
                    "..#454443223333322222#",
                    ".#44443333233322222222#",
                    "#4444333332332222211111#",
                    "#44434443323322221111###",
                    "#333433433233222211##yyg##",
                    "#22222222222111111gyyyyggb##",
                    ".#1111111111###bbggggggggbb###",
                    "..##########...###############",
                ],
            );
            motif(
                c,
                -18,
                -4,
                p,
                &[
                    "...........###",
                    "##.......##yyg##",
                    "#ww##..##yyyggyb##",
                    ".#wwx##yygoyyggbbb#",
                    ".##xxx#gggyygobbob#",
                    "..#wwx#ygyggobbbob#",
                    "...##x#ggyggoobbbb#",
                    "....#x#ggyggoobbbb#",
                    ".....##gggggoobbbb#",
                    ".......##gggoobb##",
                    ".........##gob##",
                    "...........###",
                ],
            );
        }
        // A crown of linked coins.
        41 => {
            band(c, p);
            for (x, y) in [(-12, -1), (5, -1), (-4, -5)] {
                motif(
                    c,
                    x,
                    y,
                    p,
                    &[
                        "..#####",
                        ".#yygggb#",
                        "#ywgyyygb#",
                        "#ygggbggb#",
                        "#yggbbbgb#",
                        "#ggbbybgb#",
                        "#gggbbbgb#",
                        ".#gggggb#",
                        "..#bbbb#",
                        "...####",
                    ],
                );
            }
        }
        // A bright filament and its screw base.
        42 => {
            band(c, p);
            motif(
                c,
                -13,
                -6,
                p,
                &[
                    ".g...#####...g",
                    "..g.#wwyyg#..g",
                    "...#wwyyggg#",
                    "..#wwyyggggb#",
                    "gg#wygyyyggb#gg",
                    "..#yygygyggb#",
                    "..#yggygogob#",
                    "...#ggygogb#",
                    "..g.#gygob#.g",
                    ".g...#gyg#...g",
                    ".....#xxs#",
                    ".....#zsz#",
                    ".....#xxs#",
                    "......###",
                ],
            );
        }
        _ => unreachable!(),
    }
}

fn action(c: &mut Image, role: u8, p: Silk) {
    match role {
        // A racing helmet with a checkered stripe and lifted visor.
        43 => {
            motif(
                c,
                -15,
                -6,
                p,
                &[
                    "..........##########",
                    ".......###5555544333###",
                    ".....##5444444444333322##",
                    "....#54444444333333333222#",
                    "...#wwzzwwzzwwzzwwzzwwzzww#",
                    "..#zwwzzwwzzwwzzwwzzwwzzwwz#",
                    "..#wzzwwzzwwzzwwzzwwzzwwzzw#",
                    ".#4wzzwwzzwwzzwwzzwwzzwwzzw3#",
                    ".#44333333333334444444444332#",
                    "#3432zzzzzzzzzzzzzzzzzzzzz232#",
                    "#332zssxxxttttaaaaaaaaasz2222#",
                    "#32zssxxxxttttaaaaaasszzz2222#",
                    "#32zzzzzzzzzzzzzzzzzzzzzzz212#",
                    "#22##....................##11#",
                    "#21#......................#11#",
                    "#21#......................#11#",
                ],
            );
            for x in [-16, 11] {
                motif(
                    c,
                    x,
                    7,
                    p,
                    &[
                        ".###", "#sss#", "#wxsz#", "#xzs#", "#zzz#", "#43z#", "#42z#", "#422#",
                        ".###",
                    ],
                );
            }
        }
        // Split tails and a white sprint stripe. The ball stays at the boot.
        44 => {
            band(c, p);
            motif(
                c,
                -19,
                -2,
                p,
                &[
                    "###",
                    "#ww###",
                    ".#w544##",
                    "..#54333###",
                    "...##432#54#",
                    ".....###543#",
                    "...##ww#432#",
                    "..#w5433###",
                    ".#543###",
                    ".####",
                ],
            );
            for dx in [1, 5] {
                c.line(dx, 7, dx + 2, 4, 1, IVORY);
                c.line(dx + 1, 7, dx + 3, 4, 1, IVORY);
            }
        }
        // Alpine ridge and summit marker.
        45 => {
            band(c, p);
            motif(
                c,
                -14,
                -6,
                p,
                &[
                    "...............#rrrrrr",
                    "...............#rrrro",
                    "...............#rrro",
                    "...............#",
                    ".......#......#w#",
                    "......#w#....#www#",
                    ".....#www#..#wwxwx#...#",
                    "....#wwxwx##wwx5xxx#.#w#",
                    "...#wxw5xwxwxx55555x#wwx#",
                    "..#xx55355xx55443555xx55x#",
                    ".#55334335554433345555544x#",
                    "#33332433233322332453333343#",
                    ".##########################",
                ],
            );
        }
        // Chef's toque with a double fold.
        46 => motif(
            c,
            -14,
            -6,
            p,
            &[
                "..........########",
                ".....#####wwwwwwww####",
                "...##wwwwwwwwwwwwwwwww##",
                "..#wwwwwwwwwwwwwwwwxxxxw#",
                ".#wwwwwwwwwwwwwxxwwwxxxxw#",
                ".#wwwwxxxxwwwwwxxwwwwxxxw#",
                ".#wwwwxxwwwwxxwwwwwwxxxxs#",
                "..#wwwxxwwwwxxwwwwxxxsss#",
                "...#wxxxwwwwxxwwwwxxxss#",
                "....#xxxwwwwxxwwwwxxxss#",
                "....#xsssssssssssssssxs#",
                "....#wwwwwwwwwwwwwwwxxs#",
                "....#wxxxxxxxxxxxxxxsss#",
                "....###################",
            ],
        ),
        // Fire helmet with a reflective brim and a tall shield badge.
        47 => {
            motif(
                c,
                -16,
                -6,
                p,
                &[
                    ".............######",
                    ".........####oooooo####",
                    ".......##yyoggggggggooobb#",
                    "......#yyoorrrrrrrrrrroobb#",
                    ".....#yyorrrrrrrrrrrrrrrobb#",
                    "....#gyorrrrrrrrrrrrrrrrrobb#",
                    "....#ggorrrbbbbbbbbbbbbbbrbb#",
                    "...#gyyyyyyyyyyyyyyyyyyyyyyyb#",
                    "...#ggggggggggggggggggggggggb#",
                    "...#bbbbbbbbbbbbbbbbbbbbbbbbb#",
                    ".##rrrrrrrrrrrrrrrrrrrrrrrrrr##",
                    "#oggggggggggggggggggggggggggggo#",
                    ".#bbbbbbbbbbbbbbbbbbbbbbbbbbbb#",
                    "..############################",
                ],
            );
            motif(
                c,
                -5,
                -5,
                p,
                &[
                    "....##",
                    "..##yy##",
                    "##yg33gy##",
                    "#ygz4y4zgy#",
                    "#gg3yy43gg#",
                    "#gb3yy43bg#",
                    "#gbywyygbg#",
                    ".#gbggbbg#",
                    "..#gyyyg#",
                    "...#gbg#",
                    "....###",
                ],
            );
        }
        _ => unreachable!(),
    }
}
