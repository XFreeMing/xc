//! The gallery and both ranks share the same headgear layer.
use super::*;
use crate::armory::{Formation, TINT, role_element, role_formation};

#[path = "roles/crests.rs"]
mod crests;

/// Gallery models in save-file order. In battle the student keeps their face.
/// Hair, eyes, nose, mouth, accessory, robe, hair colour, skin.
#[rustfmt::skip]
// Bespoke faces are optional. Additional catalog rows inherit their element's face.
const ROLE_LOOKS: &[[u8; 8]] = &[
    [8, 2, 1, 7, 0, 0, 0, 0],
    [7, 0, 4, 1, 0, 4, 3, 2],
    [9, 5, 1, 5, 0, 1, 4, 1],
    [2, 1, 3, 0, 0, 2, 0, 0],
    [1, 8, 0, 5, 3, 3, 1, 1],
    [4, 1, 1, 2, 2, 5, 2, 0],
    // Flight and the sciences
    [5, 4, 2, 3, 0, 0, 2, 2],
    [12, 2, 4, 7, 0, 2, 0, 1],
    [11, 0, 2, 0, 1, 3, 4, 3],
    [13, 1, 1, 2, 0, 5, 1, 0],
    [6, 7, 0, 1, 0, 1, 3, 1],
    // Engineering
    [8, 1, 4, 1, 0, 4, 3, 1],
    [9, 8, 3, 2, 0, 5, 2, 2],
    [0, 2, 2, 0, 0, 2, 4, 0],
    [5, 4, 0, 7, 0, 1, 0, 1],
    [7, 3, 2, 1, 0, 0, 1, 3],
    // Ocean and land
    [10, 8, 0, 1, 0, 1, 2, 0],
    [4, 2, 2, 7, 0, 4, 3, 2],
    [5, 3, 1, 0, 0, 0, 1, 3],
    [14, 5, 0, 0, 0, 2, 0, 1],
    [8, 2, 4, 1, 0, 3, 4, 2],
    // Care
    [12, 0, 1, 0, 0, 0, 0, 0],
    [1, 5, 4, 0, 0, 3, 2, 1],
    [2, 7, 0, 3, 0, 2, 3, 2],
    [7, 4, 2, 7, 0, 3, 1, 3],
    [13, 1, 3, 1, 1, 5, 4, 0],
    // Humanities
    [0, 4, 1, 2, 0, 4, 2, 2],
    [9, 1, 0, 0, 0, 1, 0, 1],
    [15, 5, 0, 3, 0, 2, 3, 0],
    [5, 2, 2, 0, 0, 3, 1, 1],
    [3, 7, 3, 1, 2, 0, 0, 2],
    // Arts
    [8, 9, 1, 7, 0, 0, 2, 0],
    [13, 6, 3, 0, 0, 3, 4, 3],
    [11, 4, 0, 1, 0, 5, 3, 1],
    [6, 8, 2, 3, 0, 3, 1, 2],
    [14, 1, 0, 7, 0, 1, 2, 1],
    [9, 7, 3, 0, 0, 2, 0, 0],
    // Public life and enterprise
    [12, 2, 2, 2, 2, 1, 4, 2],
    [1, 0, 3, 1, 0, 2, 1, 1],
    [15, 1, 1, 7, 0, 5, 2, 3],
    [4, 4, 3, 1, 0, 3, 3, 2],
    [10, 3, 0, 7, 0, 4, 0, 1],
    [7, 8, 4, 3, 0, 0, 3, 0],
    // Sport and action
    [5, 2, 2, 1, 0, 3, 1, 0],
    [8, 4, 4, 3, 0, 2, 0, 3],
    [13, 1, 3, 1, 0, 1, 3, 1],
    [15, 3, 1, 0, 0, 4, 2, 2],
    [12, 2, 1, 7, 0, 5, 0, 1],
];

const INK: Color = 0x1a162e;
const GOLD: Color = 0xffc354;
const IVORY: Color = 0xffefbc;

// Shadow to reflected light. The same ramps tint both the hair ornaments and the collar.
const SILKS: [[Color; 5]; 6] = [
    [0x5a2036, 0xa72438, 0xe73437, TINT[0], 0xffac62],
    [0x302258, 0x533699, 0x8658d7, TINT[1], 0xe9caff],
    [0x233b7a, 0x416fc8, 0x29b9ec, TINT[2], 0xd0faff],
    [0x143854, 0x127677, 0x1abe87, TINT[3], 0xd4ffbd],
    [0x322055, 0x55409a, 0x8657c2, 0xca8af6, 0xf7d4ff],
    [0x1c2a48, 0x33517d, 0x219da3, 0x78e2ce, 0xd9fff2],
];

/// Keep the outline a single native pixel even on the curved edges of the jewelry.
fn motif(c: &mut Image, x: i32, y: i32, silk: [Color; 5], rows: &[&str]) {
    for (j, row) in rows.iter().enumerate() {
        for (i, b) in row.bytes().enumerate() {
            let color = match b {
                b'#' => INK,
                b'1'..=b'5' => silk[(b - b'1') as usize],
                b'b' => 0x9f5031,
                b'g' => GOLD,
                b'y' => IVORY,
                b'w' => 0xfffdf6,
                b'x' => 0xcfecf9,
                b's' => 0x7886ac,
                b'z' => 0x393952,
                b'r' => 0xf34c55,
                b'p' => 0xff98bc,
                b'o' => 0xff8c2c,
                b'n' => 0x37ce79,
                b't' => 0x57f0f1,
                b'a' => 0x3e8dda,
                b'v' => 0xbb80f0,
                _ => continue,
            };
            c.rect(x + i as i32, y + j as i32, 1, 1, color);
        }
    }
}

/// Portrait and offline demonstration share the same canonical face.
/// Actual classroom actors always use their personal avatar.
pub fn role_face(role: u8) -> [u8; 8] {
    ROLE_LOOKS
        .get(role as usize)
        .copied()
        .unwrap_or_else(|| ROLE_LOOKS[role_element(role)])
}

pub fn role_icon(role: u8) -> Vec<u8> {
    let mut c = Image::blank(40, 40);
    let element = role_element(role);
    let parts = role_face(role);
    let silk = SILKS[element];
    c.rect(16, 29, 8, 5, portraits::skin(parts));
    // Pressure suit, work jacket, white coat, performance costume, or crossed lapels.
    let collar = match role {
        6 | 13 | 16 | 20 | 43 | 47 => [
            "....#########......#########....",
            "...#wxxsssss#......#sssssxxw#...",
            "..#wxsz1111zz######zz1111zsxw#..",
            "..#wxz43zzzzzzzzzzzzzzzz34zxw#..",
            ".#wxsz23455555555555555432zsxw#.",
            ".#wxszz111111111111111111zzsxw#.",
            "#43zsxxxssssszzzzzzsssssxxxsz34#",
            "#342zzzzzzzzzswwwwszzzzzzzzz243#",
            "#23342221111zs3333sz11112224332#",
            "#2ws33221111zs1111sz11112233sw2#",
        ],
        7 | 11 | 14 | 17 | 18 | 23 | 29 | 40 | 44 | 45 => [
            "....#########......#########....",
            "....#xww55432#....#23455wwx#....",
            ".....#s344321#....#123443s#.....",
            "....##z234432######234432z##....",
            "..##54z1344321zxxz1234431z45##..",
            ".#54yxz1134432zssz2344311zxy45#.",
            "#54yxz34411321zxxz12311443zxy45#",
            "#4yxz234544211zssz112445432zxy4#",
            "#yxz1233333321zxxz1233333321zxy#",
            "#xz123332ggb11zssz11111123321zx#",
        ],
        8 | 12 | 15 | 21 | 24 | 25 | 27 | 38 | 46 => [
            "........#####......#####........",
            ".......#wwwxx#....#xxwww#.......",
            "......#wwwxxs######sxxwww#......",
            "...###wwwxxs14555441sxxwww###...",
            "..#wxwwwxxs1234443211sxwwwwxw#..",
            ".#wxxwwxxs11223332111sxxwwxxw#.",
            "#wwwsxxwwxs111232111sxwwxxswww#",
            "#wwwwsxwwwxs1111111sxwwwxswwww#",
            "#xwwwwsxwwwxs11111sxwwwxswwwwx#",
            "#xxwwwzsxwwwxs111sxwwwxszwwwxx#",
        ],
        10 | 19 | 22 | 32 | 33 | 35 | 36 => [
            "......##................##......",
            "....##54#..............#45##....",
            "...#54321#..#......#..#12345#...",
            "...#53211###y#....#y###11235#...",
            ".##4233321#ygy####ygy#1233324##.",
            ".#43344543gbbgywwygbbg34544334#.",
            "#4432111134#23gyyg32#4311112344#",
            "#331123344#12g#gg#g21#443321133#",
            "#21134545#13g#5ww5#g31#54543112#",
            "#1123443#13g#45ww54#g31#3443211#",
        ],
        _ => [
            "......#######......#######......",
            "......#544321#....#123345#......",
            "....###2433221....1223332###....",
            "...#542#1343yy2..2yy3411#245#...",
            "..#53321#12335wyyw53321#12335#..",
            ".#4321134g112243342211g4311234#.",
            ".#3yyb#233yg111gg111gy332#byy3#.",
            "#2g3111#2322bgbyygbg2232#1113g2#",
            "#g21111#12321#ywwg#12321#11112g#",
            "#2111221#1211#bgwb#1121#1221112#",
        ],
    };
    motif(&mut c, 4, 30, silk, &collar);
    c.location(20, 32, 0, 5);
    portraits::head(&mut c, parts, true, false);
    c.location(20, 7, 0, 5);
    headgear(&mut c, role);
    c.rgba
}

pub(super) fn headgear(c: &mut Image, role: u8) {
    let element = role_element(role);
    let silk = SILKS[element];
    if role >= 6 {
        crests::draw(c, role, silk);
        return;
    }
    match role_formation(role) {
        Formation::Vanguard => {
            // A flame-shaped knot with split ends trails behind the swordsman.
            for x in -10i32..=9 {
                let y = 2 + (7 - x) / 7 + i32::from(x >= 8);
                c.rect(x, y, 1, 5, INK);
                c.rect(x, y + 1, 1, 1, if x.abs() < 7 { silk[3] } else { silk[2] });
                c.rect(x, y + 2, 1, 1, silk[2]);
                c.rect(x, y + 3, 1, 1, silk[1]);
            }
            motif(
                c,
                -18,
                -6,
                silk,
                &[
                    "....##",
                    "....#4#",
                    ".....#4#",
                    "#....#54#",
                    "#4#..#543#",
                    ".#54##y432#",
                    ".#y544yg432#",
                    "..#yg5yg321#",
                    "...#3gg321##",
                    ".##23#yg#2",
                    "#443#gwyg53",
                    ".#3#gy33gb32",
                    "..##2gggb21",
                    ".#31##bb#",
                    "#2##..##",
                ],
            );
            motif(
                c,
                -2,
                1,
                silk,
                &["....g", "...yg", "g.gyg..g", ".gywggb", "..bgb", "...b"],
            );
        }
        Formation::Circuit => {
            // Copper housings, reflected arcs and a lightning-shaped contact.
            c.rect(-13, 1, 26, 5, INK);
            c.rect(-12, 2, 24, 3, 0x995035);
            c.rect(-12, 2, 24, 1, GOLD);
            motif(
                c,
                -15,
                -6,
                silk,
                &[
                    "....####", "...#yyg#", "..#ywg#", ".#ywg###", "#yyygyg#", ".##byg#", "..#yg#",
                    ".#yg#", ".#g#", ".##",
                ],
            );
            for x in [-10, 1] {
                motif(
                    c,
                    x,
                    -2,
                    silk,
                    &[
                        "..######..",
                        ".#yygggg#.",
                        "#yg1111gb#",
                        "#y1ww432b#",
                        "#g1w4321g#",
                        "#g234125g#",
                        "#b134451b#",
                        ".#b1111b#.",
                        "..#gggb#..",
                        "...####...",
                    ],
                );
            }
        }
        Formation::Bastion => {
            // Faceted, winglike ice crystals frame a single hanging drop.
            motif(
                c,
                -15,
                -6,
                silk,
                &[
                    "#.............................#",
                    "#w#.........................#w#",
                    ".#w5#.....................#5w#.",
                    ".#5w4#..#.............#..#4w5#.",
                    "..#5w43##5#....#....#5##34w5#..",
                    "...#54w3#54#..#5#..#45#3w45#...",
                    ".###234w4354##5w4##4534w432###.",
                    "..#w5544w445#5w432#544w4455w#..",
                    "...##35445ww#5w432#ww54453##...",
                    ".....#2345554#542#4555432#.....",
                    "......###22445#3#54422###......",
                    ".........###2354532###.........",
                    "............##454##............",
                    "..............#4#..............",
                    "...............#...............",
                ],
            );
        }
        Formation::Cyclone => {
            // The long vane, short barbs and loose tassel share a jade clasp.
            motif(
                c,
                -18,
                -6,
                silk,
                &[
                    "##",
                    "#54##",
                    ".#w54##...#",
                    ".#4w543#..#4#",
                    "..#4w432#.#43#",
                    "...#3w432##43#",
                    ".###23y434#432#",
                    "..#5433y434321#",
                    "...#5432g3421##",
                    "....##332ggg#",
                    "..##22#2gywyg#",
                    "..#4533#yg3gb#",
                    "...##32#bg4b#",
                    "....#3#21bb#",
                    "...#4##2#",
                    "..#3#4#",
                    ".#3##3#",
                    ".#2##2#",
                    ".##.#2#",
                    "....##",
                ],
            );
            c.line(-6, 4, 1, 1, 1, GOLD);
            c.line(-5, 5, 5, 1, 1, silk[2]);
            c.rect(1, 1, 2, 1, IVORY);
        }
        Formation::Zenith => {
            // A gold crescent and a little chain across the parting.
            c.line(-9, 2, -2, 4, 1, GOLD);
            c.line(-2, 4, 7, 2, 1, IVORY);
            gear::star(c, -8, 2, 2, TINT[4]);
            gear::star(c, -1, 4, 3, TINT[4]);
            motif(
                c,
                3,
                -6,
                silk,
                &[
                    "....####",
                    "...#yyg#...#",
                    "..#ywg#...#y#",
                    ".#ywg#...#gwg#",
                    ".#ywg#..#gywyg#",
                    ".#yyg#...#gwg#",
                    ".#gyyb#...#y#.#",
                    "..#gyyb#...#.#g#",
                    "..#4gyyggbbggyg#",
                    ".#545bggyyyygg#",
                    ".#w434##bgggb#",
                    "#34454#..###",
                    ".##45#....g",
                    "..#3#.....y",
                    "...#.....#4#",
                    ".........#5#",
                    ".........#4#",
                    "..........#",
                ],
            );
        }
        Formation::Mirror => {
            // Jade hairpin through a wrapped topknot, with a silk pendant.
            motif(
                c,
                -16,
                -6,
                silk,
                &[
                    "...........#######",
                    "..........#1221221#",
                    ".........#125211121#",
                    ".........#221121111#",
                    "..........#1112111#......##",
                    ".........##wwwwww5##.###45w#",
                    ".......##5#5544433#5wwww5##",
                    "...##45yggyy5ww55yygb###",
                    "..#5w43ybb##43334###",
                    ".#4332#12#ww54545w#21#",
                    "..#b##..#211#454#1121#",
                    "...g.....###.#3#.###",
                    "...y",
                    "..#4#",
                    ".#543#",
                    ".#432#",
                    ".#32#",
                    ".#3#",
                    "..#",
                ],
            );
        }
    }
}

#[test]
fn role_art_fits_the_card_and_keeps_both_ranks_eyes_clear() {
    let mut silhouettes = std::collections::HashSet::new();
    for role in 0..crate::armory::ROLES.len() as u8 {
        let icon = role_icon(role);
        assert_eq!(icon.len(), 40 * 40 * 4);
        let pixels = icon.as_chunks::<4>().0;
        for (i, pixel) in pixels.iter().enumerate() {
            if i < 40 || i % 40 == 0 || i % 40 == 39 {
                assert_eq!(pixel[3], 0, "role {role} cropped at {i}");
            }
        }
        for (scale, brow) in [(5, 11), (4, 8)] {
            let mut layer = Image::blank(40, 40);
            layer.location(20, 7, 0, scale);
            headgear(&mut layer, role);
            let pixels = layer.rgba.as_chunks::<4>().0;
            // Changing the preview face or merely tinting a shared item
            // must not be enough to distinguish two equipped roles.
            let mask: Vec<_> = pixels.iter().map(|p| p[3]).collect();
            assert!(mask.contains(&255), "empty crest for role {role}");
            assert!(
                silhouettes.insert((scale, mask)),
                "duplicate crest for role {role}, scale {scale}"
            );
            for y in 7 + brow..7 + brow + 8 {
                let eyes = &pixels[y * 40 + 11..y * 40 + 29];
                assert!(eyes.iter().all(|p| p[3] == 0), "role {role}, scale {scale}");
            }
        }
    }
}
