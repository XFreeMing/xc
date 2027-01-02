use crate::app::{Action, Action::*, Ask, PARTS, Screen, Show, State, TEAM, formation};
use crate::game::{Mode, Phase, TROOPS, WORDS, bank, pool, word_total};
use rune::{
    Color, Cursor, Cx, El, Family, ImageFilter, Pixels, SurfaceFit, TextStyle, Tx, el, text,
    text_input,
};

type Rect = [i32; 4];
#[path = "ui/armory.rs"]
mod arsenal;
#[path = "ui/board.rs"]
mod board;
#[path = "ui/correction.rs"]
mod correction;
#[path = "ui/duel.rs"]
mod duel;
#[path = "ui/journey.rs"]
mod journey;
#[path = "ui/practice.rs"]
mod practice;
#[path = "ui/shop.rs"]
mod shop;
use crate::armory;
const INK: u32 = 0x201d32;
const DIM: u32 = 0x634334;
const LIGHT: u32 = 0xfff8e9;
const PAPER: u32 = 0xfff0d4;
const BORDER: u32 = 0xc8a06d;
const GOLD: u32 = 0xffdc91;
const TEAM_BG: [u32; 2] = [0xc63c32, 0x2962b8];
const DEEP: [u32; 2] = [0x932933, 0x204577];
const GREEN: u32 = 0x107052;
const NAV: u32 = 0x262235;
const SEAL: u32 = 0x9c3422;
const SELECT: u32 = 0x4d4054;
const WHITE: u32 = 0xfff9ee;
const BOOK: &str = if cfg!(target_os = "macos") {
    "Kaiti SC, STKaiti, Songti SC, PingFang SC, Hiragino Sans GB"
} else {
    "KaiTi, STKaiti, SimSun, Microsoft YaHei"
};
pub const SANS: &str = if cfg!(target_os = "macos") {
    "PingFang SC, Hiragino Sans GB, Inter"
} else {
    "Microsoft YaHei, Microsoft YaHei UI, SimHei, SimSun, Inter"
};
pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "Consolas"
};

// A displayed 90% should never be a rounded-up near miss. With large
// question sets, 26/29 and 44/49 would otherwise appear to earn a bonus.
fn accuracy_text(correct: usize, attempts: usize) -> String {
    if attempts == 0 {
        return "—".into();
    }
    let rate = 100.0 * correct as f64 / attempts as f64;
    if (89.5..90.0).contains(&rate) {
        format!("{:.2}%", rate.min(89.99))
    } else {
        format!("{rate:.0}%")
    }
}

fn color(c: u32) -> Color {
    Color::srgb(c)
}
// Prefer clause boundaries and keep punctuation and the marked word intact.
fn clause_break(v: &str) -> usize {
    let chars: Vec<char> = v.chars().collect();
    let n = chars.len();
    (1..n)
        .filter(|&i| {
            !"，。；：？！、”’）】".contains(chars[i])
                && !"“‘（【".contains(chars[i - 1])
                && !(chars[i - 1] == chars[i] && matches!(chars[i], '—' | '…'))
        })
        .min_by_key(|&i| {
            let penalty = match chars[i - 1] {
                '。' | '；' | '！' | '？' | '”' => 0,
                '，' | '、' | '：' => 2,
                _ => 7,
            };
            (2 * i).abs_diff(n) + penalty
        })
        .unwrap_or(n / 2)
}

struct Layout {
    tree: El,
    x: f32,
    y: f32,
    k: f32,
    dpi: f32,
    origin: [f32; 2],
}
impl Layout {
    fn new(w: f32, h: f32, dpi: f32) -> Self {
        // Preserve the stage and touch geometry in tall and ultrawide windows.
        // Keep 1366 × 768 and 16:10 edge-to-edge, with extra room for the flags at 4:3.
        let inner_w = if w > h * 1.79 { h * 16. / 9. } else { w };
        let inner_h = h.min(inner_w * 132. / (480. * 351. / 900.));
        let x = inner_w / 1600.;
        let y = inner_h / 900.;
        let mut layout = Self {
            tree: el().size(w, h).fill(color(NAV)),
            x,
            y,
            k: x.min(y),
            dpi: dpi.max(0.25),
            origin: [(w - inner_w) / 2., (h - inner_h) / 2.],
        };
        layout.block([0, 0, 1600, 900], PAPER, 0);
        layout
    }
    fn snap(&self, value: f32) -> f32 {
        (value * self.dpi).round() / self.dpi
    }
    fn thickness(&self, width: f32) -> f32 {
        (width * self.k * self.dpi).round().max(1.) / self.dpi
    }
    // Snap *both* edges. Adjacent fills then share one device-pixel edge at any scale.
    fn bounds(&self, [x, y, w, h]: Rect) -> [f32; 4] {
        let left = self.snap(self.origin[0] + x as f32 * self.x);
        let top = self.snap(self.origin[1] + y as f32 * self.y);
        [
            left,
            top,
            self.snap(self.origin[0] + (x + w) as f32 * self.x) - left,
            self.snap(self.origin[1] + (y + h) as f32 * self.y) - top,
        ]
    }
    fn item(&self, r: Rect) -> El {
        let [x, y, w, h] = self.bounds(r);
        el().absolute(x, y).size(w, h)
    }
    fn put(&mut self, n: El) {
        self.tree.push_child(n);
    }
    fn block(&mut self, r: Rect, c: u32, radius: i32) {
        self.put(self.item(r).fill(color(c)).radius(radius as f32 * self.k))
    }
    fn panel(&mut self, r: Rect, c: u32, stroke: u32, rad: i32) {
        self.put(
            self.item(r)
                .fill(color(c))
                .border(self.thickness(1.7), color(stroke))
                .radius(rad as f32 * self.k),
        )
    }
    fn words(&self, v: &str, size: i32, weight: i32, c: u32, font: &'static str) -> El {
        let mut style = TextStyle::new(self.thickness(size as f32), weight as f32);
        style.family = Family::Named(font);
        text(v.to_owned()).font(style).color(color(c))
    }
    fn txt(&mut self, r: Rect, v: impl AsRef<str>, size: i32, c: u32) {
        self.label(r, v.as_ref(), size, c, 600, SANS)
    }
    fn book(&mut self, r: Rect, v: impl AsRef<str>, size: i32, c: u32) {
        self.label(
            r,
            v.as_ref(),
            size,
            c,
            700,
            if size as f32 * self.k * self.dpi < 32. {
                SANS
            } else {
                BOOK
            },
        )
    }
    fn label(&mut self, r: Rect, v: &str, size: i32, c: u32, weight: i32, font: &'static str) {
        let len = v
            .chars()
            .map(|ch| if ch.is_ascii() { 0.61 } else { 1.0 })
            .sum::<f32>();
        let sz = size.min(((r[2] - 5) as f32 / len.max(1.)) as i32).max(9);
        self.put(
            self.item(r)
                .center()
                .child(self.words(v, sz, weight, c, font)),
        )
    }
    fn lines(&mut self, [x, y, w, h]: Rect, v: &str, size: i32, c: u32) {
        let chars = v.chars().collect::<Vec<_>>();
        let n = chars
            .len()
            .div_ceil(((w - 10) / size).max(1) as usize)
            .max(1);
        let step = (size * 14 / 10).min(h / n as i32);
        let start = y + (h - step * n as i32) / 2;
        if n == 2 {
            let mid = clause_break(v);
            for (i, part) in [&chars[..mid], &chars[mid..]].iter().enumerate() {
                self.txt(
                    [x, start + step * i as i32, w, step],
                    part.iter().collect::<String>(),
                    size.min(step * 4 / 5),
                    c,
                );
            }
            return;
        }
        for (i, chunk) in chars.chunks(chars.len().div_ceil(n).max(1)).enumerate() {
            self.txt(
                [x, start + step * i as i32, w, step],
                chunk.iter().collect::<String>(),
                size.min(step * 4 / 5),
                c,
            );
        }
    }
    fn sprite_bounds(&self, r: Rect, source: (u32, u32)) -> [f32; 4] {
        let [x, y, w, h] = self.bounds(r);
        let (sw, sh) = (source.0 as f32, source.1 as f32);
        if sw == 0. || sh == 0. {
            return [x, y, w, h];
        }
        let ratio = (w / sw).min(h / sh) * self.dpi;
        // Use whole texel blocks whenever this stays close to the intended footprint.
        // At small or unusual sizes use nearest fit instead of dropping an entire multiple.
        // At 1440p a 16px icon fits 5.5 times. Use 5x when 6x would overflow.
        let multiple = ratio.round().min((ratio * 1.045).floor());
        let factor = if multiple >= 1. && multiple >= ratio * 0.86 {
            multiple
        } else {
            ratio
        };
        let width = (sw * factor).round() / self.dpi;
        let height = (sh * factor).round() / self.dpi;
        [
            self.snap(x + (w - width) * 0.5),
            self.snap(y + (h - height) * 0.5),
            width,
            height,
        ]
    }
    fn sprite(&mut self, r: Rect, img: &Pixels, corner: i32) {
        let [x, y, w, h] = self.sprite_bounds(r, img.size());
        self.put(
            el().absolute(x, y)
                .size(w, h)
                .pixels_fit(img, SurfaceFit::Fit)
                .image_filter(ImageFilter::Nearest)
                .radius(self.snap(corner as f32 * self.k)),
        )
    }
    fn hit(&mut self, r: Rect, title: &str, action: Action) {
        let mut n = self
            .item(r)
            .key(format!("action-{action:?}-{}-{}", r[0], r[1]))
            .role("button")
            .label(title.to_string())
            .cursor(Cursor::Pointer)
            .on_press(move |s: &mut State, tx: &mut Tx| s.act(action, tx));
        // Commit on first contact. Consume the remaining touch phases so a
        // lifted finger cannot advance the result screen.
        if matches!(action, Pick(..) | Next | StopFx | Confirm(Ask::Undo)) {
            n = n.press_on_down().on_touch(
                move |s: &mut State, e: rune::TouchEvent, tx: &mut Tx| {
                    if e.phase == rune::TouchPhase::Started {
                        s.act(action, tx)
                    }
                    true
                },
            )
        }
        self.put(n)
    }
    fn button(&mut self, r: Rect, title: impl AsRef<str>, size: i32, fill: u32, act: Action) {
        let [x, y, w, h] = r;
        let line = match fill {
            LIGHT | PAPER => BORDER,
            SELECT => 0x997451,
            _ => fill,
        };
        let shade = match fill {
            LIGHT | PAPER => 0xc9a677,
            0xc63c32 => 0x83252b,
            0x2962b8 => 0x193d79,
            _ => 0x201d2b,
        };
        let tc = match fill {
            LIGHT | PAPER => INK,
            INK | SELECT => GOLD,
            _ => WHITE,
        };
        self.block([x, y + 4, w, h], shade, 11);
        self.panel(r, fill, line, 11);
        self.txt([x + 6, y, w - 12, h], title.as_ref(), size, tc);
        self.hit(r, title.as_ref(), act);
    }
    fn entry(&self, field: &rune::TextEdit, r: Rect, key: &'static str, placeholder: &str) -> El {
        let mut style = TextStyle::new(self.thickness(31.), 500.);
        style.family = Family::Named(SANS);
        let [x, y, w, h] = self.bounds(r);
        text_input(field, style)
            .single_line()
            .label(placeholder.to_owned())
            .key(key)
            .placeholder(placeholder.to_owned(), color(DIM))
            .color(color(INK))
            .padding(13. * self.k)
            .absolute(x, y)
            .size(w, h)
            .fill(color(WHITE))
            .radius(self.k * 10.)
            .border(self.thickness(2.), color(BORDER))
    }
    fn title(&mut self, name: &str, sub: impl AsRef<str>) {
        self.book([45, 21, 330, 74], name, 50, INK);
        self.txt([390, 30, 770, 58], sub, 26, DIM);
        self.block([48, 114, 1504, 2], BORDER, 0);
    }
    fn footer(&mut self, s: &State, full: bool) {
        self.block([0, 804, 1600, 96], NAV, 0);
        self.block([0, 804, 1600, 3], 0xb5834c, 0);
        if s.screen == Screen::Play && s.g.pending.is_some() {
            self.button(
                [24, 820, 213, 62],
                "撤销本题",
                28,
                SELECT,
                Confirm(Ask::Undo),
            );
        } else if s.screen == Screen::Play && s.g.phase != Phase::End {
            self.button(
                [24, 820, 213, 62],
                "修改答案",
                28,
                SELECT,
                EditAnswer(s.g.idx),
            );
        } else {
            self.book([24, 810, 213, 85], "一字成军", 41, GOLD);
        }
        for (j, (page, name)) in [
            (Screen::Play, "对战"),
            (Screen::Players, "换选手"),
            (Screen::New, "新玩家"),
            (Screen::Board, "排行榜"),
            (Screen::Teacher, "教师台"),
            (Screen::Help, "玩法"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = [273 + 174 * j as i32, 819, 160, 66];
            let active = page == s.screen
                || page == Screen::Players && s.screen == Screen::Wardrobe
                || page == Screen::New && matches!(s.screen, Screen::Photo | Screen::Dress)
                || page == Screen::Teacher
                    && matches!(s.screen, Screen::Classes | Screen::Review | Screen::Setup);
            if active {
                self.panel(r, SELECT, 0xb68956, 10)
            }
            let available = s.available(page);
            self.txt(
                r,
                name,
                30,
                if !available {
                    0x998e92
                } else if active || page == Screen::New {
                    GOLD
                } else {
                    WHITE
                },
            );
            if available {
                self.hit(r, name, Page(page))
            }
        }
        self.block([1336, 830, 2, 44], SELECT, 0);
        self.txt(
            [1352, 815, 112, 72],
            if full { "窗口" } else { "全屏" },
            25,
            WHITE,
        );
        self.hit([1352, 815, 112, 72], "全屏切换", Full);
        self.txt([1465, 815, 115, 72], "退出", 25, 0xf8b196);
        self.hit([1465, 815, 115, 72], "退出", Confirm(Ask::Exit));
    }
    fn hud(&mut self, s: &State) {
        let beat = match s.show {
            Some((Show::Battle, start)) => Some(crate::app::battle_beat(s.now - start)),
            _ => None,
        };
        let skill = matches!(s.show, Some((Show::Skill, _)));
        let flags = s.visible_flags();
        let g = &s.g;
        // Keep the central sky open during high-tier summons. Their title
        // moves to the strip below the field, leaving both scores in place.
        let attack = g.attack();
        let high_strike = skill && attack.is_some_and(|(_, _, level)| level >= 8);
        let styles = s.styles();
        self.put(
            self.item([0, 0, 1600, 351])
                .pixels_fit(&s.scenery, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );
        for i in 0..2 {
            let flip = |x: i32, w: i32| if i == 0 { x } else { 1600 - x - w };
            let active = g.team == Some(i) && matches!(g.phase, Phase::Reveal | Phase::Battle);
            let fill = if active { TEAM_BG[i] } else { DEEP[i] };
            // Leave room at the sides for the dragons and the six hands.
            if skill && attack.is_some_and(|(_, _, level)| level >= 34) {
                self.panel([flip(0, 290), -4, 290, 70], fill, GOLD, 6);
                self.sprite([flip(6, 54), 4, 54, 54], &s.team_avatar(i), 0);
                if let Some(id) = g.players[i] {
                    self.hit([flip(0, 66), 0, 66, 66], "打开主将装扮阁", Outfit(id));
                }
                self.txt([flip(61, 64), 1, 64, 57], TEAM[i], 26, WHITE);
                self.txt(
                    [flip(125, 85), 1, 85, 57],
                    g.score[i].to_string(),
                    39,
                    WHITE,
                );
                self.panel([flip(213, 69), 12, 69, 36], NAV, GOLD, 4);
                self.txt(
                    [flip(213, 69), 12, 69, 36],
                    format!("旗 {}", flags[i]),
                    21,
                    GOLD,
                );
            } else {
                // Stepped ends keep the score banners on the same grid as the flags.
                for (offset, edge) in [(7, NAV), (4, GOLD), (0, fill)] {
                    for (width, height) in [(441, 104), (453, 92), (465, 80), (477, 68)] {
                        let w = width + offset;
                        self.block([flip(0, w), 0, w, height + offset], edge, 0);
                    }
                }
                self.panel([flip(15, 96), 4, 96, 96], NAV, GOLD, 5);
                self.sprite([flip(18, 90), 7, 90, 90], &s.team_avatar(i), 3);
                if let Some(id) = g.players[i] {
                    self.panel([flip(54, 59), 79, 59, 26], NAV, 0xdeaf60, 4);
                    self.txt([flip(54, 59), 79, 59, 26], "装扮", 18, GOLD);
                    self.hit([flip(13, 103), 2, 103, 104], "打开主将装扮阁", Outfit(id));
                }
                self.txt([flip(116, 140), 6, 140, 50], TEAM[i], 37, WHITE);
                self.txt([flip(113, 146), 54, 146, 42], s.player_name(i), 26, WHITE);
                self.block(
                    [flip(261, 2), 17, 2, 70],
                    if active {
                        GOLD
                    } else {
                        [0xd97965, 0x6894cc][i]
                    },
                    0,
                );
                self.label(
                    [flip(270, 92), 3, 92, 95],
                    &g.score[i].to_string(),
                    64,
                    WHITE,
                    800,
                    SANS,
                );
                self.panel([flip(370, 78), 28, 78, 46], NAV, 0xe5b06c, 5);
                self.txt(
                    [flip(370, 78), 27, 78, 46],
                    format!("旗 {}", flags[i]),
                    24,
                    GOLD,
                );
            }
            let position = |n: usize| 403 - 120 * n as i32;
            if !high_strike {
                let kit = s.captain(i);
                let weapon = armory::weapon(kit.weapon);
                let x = flip(487, 125);
                let panel = [x, 4, 125, 66];
                self.panel(panel, NAV, armory::COLORS[kit.tier], 7);
                self.sprite(
                    [x + 3, 11, 51, 51],
                    &s.coated_gear_icon(kit.weapon, kit.tier, styles[i][0][0]),
                    0,
                );
                self.txt(
                    [x + 51, 6, 71, 29],
                    armory::ROLES[kit.role as usize],
                    20,
                    WHITE,
                );
                self.txt(
                    [x + 51, 35, 71, 29],
                    if g.phase == Phase::Ready {
                        "武器库"
                    } else {
                        weapon.name
                    },
                    20,
                    GOLD,
                );
                if g.phase == Phase::Ready {
                    self.hit(
                        panel,
                        &format!("{}武器库，当前{}", TEAM[i], weapon.name),
                        CaptainArmory(i),
                    );
                }
                let streak = g.streak(i);
                // Hold a full meter for the move, then aim at the next reachable milestone.
                let target = if active && crate::game::stage(streak) != 0 {
                    streak
                } else {
                    armory::next_milestone(streak)
                };
                self.panel(
                    [x, 74, 125, 53],
                    NAV,
                    if streak > 0 { GOLD } else { SELECT },
                    6,
                );
                let ink = if streak > 0 { GOLD } else { WHITE };
                if target <= streak + g.deck.len() - g.turns.len() {
                    self.txt([x, 75, 125, 34], format!("连对 {streak}/{target}"), 23, ink);
                    self.block([x + 8, 110, 109, 9], SELECT, 2);
                    if streak > 0 {
                        self.block([x + 8, 110, (109 * streak / target) as i32, 9], GOLD, 2);
                    }
                } else {
                    self.txt([x, 74, 125, 53], format!("连对 {streak}"), 23, ink);
                }
                if s.public {
                    // Match the three home positions, nearest to the commander first.
                    for (n, member) in s.teammates(i).take(3).enumerate() {
                        let name = [flip(position(n) - 55, 110), 125, 110, 38];
                        self.panel(name, NAV, if i == 0 { 0xf78f73 } else { 0x82c2ff }, 5);
                        self.txt(name, &member.name, 23, if n == 0 { GOLD } else { WHITE });
                    }
                }
            }
            let v: Vec<_> = g.armies[i].iter().map(|a| a.kind).collect();
            for j in 0..3 {
                let x = flip(position(j) - 33, 67);
                let slot = [x, 364, 67, 65];
                let current = j == g.idx % 3 && j >= v.len();
                self.panel(
                    slot,
                    if current { 0x4c373e } else { 0x1c1928 },
                    if current { GOLD } else { 0x876e84 },
                    8,
                );
                if let Some(p) = g.armies[i].get(j) {
                    self.sprite([x + 6, 369, 55, 55], &s.arm(styles[i][j + 1][0], p.kind), 0);
                    if p.elite {
                        self.txt([x + 43, 354, 30, 32], "★", 24, GOLD)
                    }
                } else {
                    self.txt(
                        slot,
                        if current { "?" } else { "·" },
                        34,
                        if current { GOLD } else { 0x998897 },
                    )
                }
            }
            self.txt(
                [flip(6, 118), 359, 118, 74],
                formation(&v).1,
                28,
                if i == 0 { 0xffb49b } else { 0xa9d5ff },
            );
        }
        // Clear the sky for the assist. Move the formation cue down to the
        // existing status strip so the high arcs stay visible on short screens.
        let assist = beat.and_then(|(side, _)| {
            if side >= 2 {
                return None;
            }
            s.member(side)
                .filter(|p| p.style[2] != 0)
                .map(|p| (side, p))
        });
        if assist.is_none() && !high_strike {
            self.panel([620, -10, 360, 78], NAV, GOLD, 8);
            for x in [640, 960] {
                self.block([x - 7, 28, 14, 6], GOLD, 0);
                self.block([x - 3, 24, 6, 14], GOLD, 0);
            }
            self.txt(
                [653, 1, 294, 61],
                if let Some((_, variant, _)) = s.fall()
                    && beat.is_some()
                {
                    crate::art::FALL_NAMES[variant].to_owned()
                } else if let Some((i, u)) = beat {
                    if i < 2 {
                        format!(
                            "{} · {}",
                            TEAM[i],
                            formation(&g.armies[i].iter().map(|p| p.kind).collect::<Vec<_>>()).1
                        )
                    } else if u < crate::art::RELEASE {
                        "决胜一击".to_owned()
                    } else {
                        s.battle_win().map_or_else(
                            || "势均力敌".to_owned(),
                            |winner| format!("{}夺旗", TEAM[winner]),
                        )
                    }
                } else if skill && let Some((side, _, level)) = attack {
                    if level > 0 {
                        format!("{level} 连 · {}", armory::strike_name(level))
                    } else {
                        format!("{} · 连对 {}", TEAM[side], g.streak(side))
                    }
                } else {
                    match g.mode {
                        Mode::Campaign => {
                            format!("征战「{}」· 第 {} 战", g.question().target, g.idx / 3 + 1)
                        }
                        Mode::Word(i) => format!("「{}」专项 · 第 {} 战", WORDS[i], g.idx / 3 + 1),
                        _ => format!("{} · 第 {} 战", g.mode.title(), g.idx / 3 + 1),
                    }
                },
                27,
                GOLD,
            );
        }
        let title = match g.phase {
            Phase::End => "战局结束",
            Phase::Battle => "两军交锋",

            Phase::Ready => "两队各选一次",
            _ if g.idx % 3 == 2 => "三兵争旗",
            _ => "共享兵符",
        };
        if let Some((side, player)) = assist {
            let id = player.style[2];
            let name = crate::wardrobe::form_name(id, player.form);
            let skill = crate::wardrobe::move_name(id, player.form);
            self.txt(
                [500, 353, 600, 43],
                format!("{} · {name} · {skill}", TEAM[side]),
                28,
                crate::wardrobe::form_color(id, player.form),
            );
        } else if let Some((side, attack, level)) = attack
            && beat.is_none()
            && g.phase != Phase::End
        {
            let w = armory::weapon(attack.weapon);
            let mut name = if level >= 2 {
                // Replay the recorded weapon, just as the battle renderer does.
                let mut kits = s.squad().kits[side];
                kits[0].weapon = attack.weapon;
                let technique = armory::choreography(kits, attack.combo, level).title();
                if level == 2 {
                    format!("{} · {technique}", w.move_name)
                } else if high_strike || !skill {
                    format!("{level} 连 {} · {technique}", armory::strike_name(level))
                } else {
                    format!("{} · {technique}", armory::COMBOS[attack.combo].label())
                }
            } else {
                let hero = armory::career(s.captain(side).role);
                format!("{} · {} ＋ {}", hero.name, hero.skill, w.move_name)
            };
            let bonus = crate::game::streak_bonus(g.streak(side));
            if bonus > 0 {
                name.push_str(&format!("  战力 +{bonus}"));
            }
            self.txt(
                [476, 353, 648, 43],
                format!("{}  {name}", TEAM[side]),
                29,
                GOLD,
            );
        } else {
            self.txt([565, 353, 470, 43], title, 28, GOLD);
        }
        self.txt(
            [550, 395, 500, 35],
            format!(
                "{}   ·   第 {} / {} 题",
                if let Some((side, _)) = assist {
                    formation(&g.armies[side].iter().map(|p| p.kind).collect::<Vec<_>>()).1
                } else {
                    s.class_label()
                },
                g.idx + 1,
                g.deck.len()
            ),
            25,
            0xfff5e2,
        );
    }
    fn question_row(
        &mut self,
        q: &crate::game::Question,
        range: std::ops::Range<usize>,
        y: i32,
        h: i32,
        big: bool,
    ) {
        let n = range.len() as i32;
        let step = (1490 / n.max(1)).min(h - 2).min(if big { 94 } else { 85 });
        let left = (1600 - step * n) / 2;
        let size = (step - if big { 5 } else { 7 }).min(h - 6);
        let start = range.start;
        for (i, ch) in q.text.chars().enumerate().take(range.end).skip(start) {
            let x = left + step * (i - start) as i32;
            let lit = i == q.position;
            if lit {
                let top = y + (h - step) / 2;
                self.panel([x, top, step, step], 0xbb3528, 0x89251b, 6);
                self.panel([x + 4, top + 4, step - 8, step - 8], 0xbb3528, 0xffae6b, 3);
            }
            // Thin calligraphic strokes lose contrast on small classroom panels.
            let font = if big || self.thickness(size as f32) * self.dpi < 42. {
                SANS
            } else {
                BOOK
            };
            self.label(
                [x, y, step, h],
                &ch.to_string(),
                if lit { size - 5 } else { size },
                if lit { WHITE } else { INK },
                700,
                font,
            );
        }
    }
    fn quotation(&mut self, [x, y, w, h]: Rect, v: &str, size: i32) {
        let count = v.chars().count();
        if count as i32 * 33 <= w {
            self.book([x, y, w, h], v, size, INK);
        } else {
            let mid = clause_break(v);
            let (a, b) = v.split_at(v.char_indices().nth(mid).unwrap().0);
            for (i, line) in [a, b].iter().enumerate() {
                self.book(
                    [x, y + h / 2 * i as i32, w, h / 2],
                    line,
                    size.min(h * 2 / 5),
                    INK,
                );
            }
        }
    }
    fn answer_grid(&mut self, side: usize, options: &[&str; 4], keys: &str, big: bool) {
        let left = if side == 0 { 24 } else { 878 };
        let paint = TEAM_BG[side];
        let tint = [0xfff5e9, 0xf0f7ff][side];
        for (i, (&label, key)) in options.iter().zip(keys.chars()).enumerate() {
            let x = left + i as i32 % 2 * 356;
            let y = 614 + i as i32 / 2 * 92;
            let r = [x, y, 342, 78];
            self.block([x, y + 4, 342, 78], DEEP[side], 10);
            self.panel(r, tint, paint, 10);
            let badge = [x + 12, y + 13, 52, 52];
            self.block(badge, paint, 7);
            let letter = ["A", "B", "C", "D"][i];
            self.txt(badge, letter, 32, WHITE);
            self.txt([x + 67, y, 215, 78], label, if big { 43 } else { 38 }, INK);
            let cap = [x + 287, y + 16, 43, 42];
            self.block([cap[0], cap[1] + 4, 43, 42], paint, 7);
            self.panel(cap, WHITE, paint, 7);
            self.label(cap, &key.to_string(), 28, DEEP[side], 700, MONO);
            self.hit(
                r,
                &format!("{} {letter} {label}，按 {key} 键", TEAM[side]),
                Pick(side, i),
            );
        }
    }
    fn prompt(&mut self, s: &State) {
        let g = &s.g;
        let q = g.question();
        let n = q.text.chars().count();
        if n >= 25 {
            self.txt(
                [95, 443, 1410, 40],
                q.instruction(),
                if s.big { 31 } else { 29 },
                DIM,
            );
            let mid = clause_break(&q.text);
            self.question_row(q, 0..mid, 482, 61, s.big);
            self.question_row(q, mid..n, 544, 61, s.big);
        } else {
            self.txt(
                [95, 447, 1410, 48],
                q.instruction(),
                if s.big { 36 } else { 31 },
                DIM,
            );
            self.question_row(q, 0..n, 497, 100, s.big);
        }
        let options = g.options();
        for (side, keys) in s.answer_keys().into_iter().enumerate() {
            if g.pending.is_some_and(|p| p.team == side) {
                let left = if side == 0 { 24 } else { 878 };
                self.panel([left, 614, 698, 173], LIGHT, TEAM_BG[side], 10);
                self.txt(
                    [left, 637, 698, 67],
                    format!("{}已锁定答案", TEAM[side]),
                    41,
                    DEEP[side],
                );
                self.txt(
                    [left, 705, 698, 58],
                    format!("等待{}作答", TEAM[1 - side]),
                    29,
                    DIM,
                );
            } else {
                self.answer_grid(side, &options, keys, s.big);
            }
        }
        // The two 2×2 grids have identical order and equal hit areas.
        for (side, &paint) in TEAM_BG.iter().enumerate() {
            let x = if side == 0 { 734 } else { 866 };
            for j in -2i32..=2 {
                let offset = j.abs() * 6;
                self.block(
                    [
                        x + if side == 0 { offset } else { -offset } - 4,
                        696 + j * 6,
                        8,
                        6,
                    ],
                    paint,
                    0,
                );
            }
        }
        self.label([755, 663, 90, 69], "VS", 44, INK, 800, SANS);
    }
    fn resolution(&mut self, s: &State) {
        let g = &s.g;
        let q = g.question();
        let answer = g.options()[g.correct()];
        let go = if g.idx + 1 == g.deck.len() {
            "查看总成绩"
        } else if g.phase == Phase::Battle {
            "下一战"
        } else {
            "下一题"
        };
        let letters = ["A", "B", "C", "D"];
        let correct = letters[g.correct()];
        let turn = &g.turns[g.idx];
        let winner = turn.winning_answer().and_then(|a| a.team);
        let proper = if turn.second.is_some() {
            let choices = (0..2)
                .map(|i| {
                    let a = turn.answer_for(i).unwrap();
                    format!(
                        "{} {} {}",
                        TEAM[i],
                        letters[a.choice.unwrap()],
                        if a.delta > 0 { "对" } else { "错" }
                    )
                })
                .collect::<Vec<_>>();
            let verdict = winner.map_or_else(|| "平局".to_string(), |i| format!("{}胜", TEAM[i]));
            format!("{}　{verdict}　答案 {correct} {answer}", choices.join("　"))
        } else {
            match (g.team, g.choice) {
                (Some(i), Some(choice)) if choice == g.correct() => {
                    format!("{}答对 +10　{correct}  {answer}", TEAM[i])
                }
                (Some(i), Some(choice)) => format!(
                    "{}选 {}  −5　正确答案 {correct}  {answer}",
                    TEAM[i], letters[choice]
                ),
                // Only a result restored from an older version can lack a submission.
                _ => format!("旧局未作答 · 不计分　{correct}  {answer}"),
            }
        };
        let ok = winner.is_some();
        let side = winner.or(g.team).unwrap_or_default();
        let growth = s.growth_message(side);
        let tone = if ok {
            GREEN
        } else if g.team.is_some() {
            SEAL
        } else {
            INK
        };
        if g.phase == Phase::Reveal {
            self.txt([90, 455, 1420, 66], proper, 37, tone);
            self.book([60, 521, 1480, 78], q.marked(), 54, INK);
            self.lines(
                [95, 601, 1410, 83],
                g.explanation_at(g.idx),
                if s.big { 37 } else { 32 },
                INK,
            );
            let reward = if ok {
                format!(
                    "{}获得{}兵 · 精兵 +1",
                    TEAM[side],
                    TROOPS[g.armies[side][g.idx % 3].kind]
                )
            } else {
                format!("两队各获得一名{}兵", TROOPS[g.roll])
            };
            if let Some(growth) = growth.as_ref() {
                self.journey_link(
                    [65, 695, 608, 42],
                    growth,
                    s.promotion[side].is_some(),
                    side,
                );
                self.txt([65, 737, 608, 37], reward, 23, DIM);
            } else {
                self.txt([75, 695, 595, 79], reward, 26, DIM);
            }
            self.button([691, 701, 559, 75], go, 32, INK, Next);
            self.button([1290, 701, 233, 75], "撤销", 28, LIGHT, Confirm(Ask::Undo));
        } else {
            let active = s.show.is_some();
            let win = if active {
                "双方战力".into()
            } else {
                s.battle_win().map_or("平战 · 双方未得旗".to_owned(), |i| {
                    format!("{}夺得战旗", TEAM[i])
                })
            };
            let [red, blue] = g.power();
            let title = format!("{win}　{red} 比 {blue}");
            if let Some(growth) = growth {
                self.book([35, 446, 740, 49], title, 38, SEAL);
                self.journey_link(
                    [35, 495, 740, 39],
                    &growth,
                    s.promotion[side].is_some(),
                    side,
                );
            } else {
                self.book([35, 454, 740, 71], title, 43, SEAL);
            }
            for i in 0..2 {
                let troops = &g.armies[i];
                let elite = troops.iter().filter(|p| p.elite).count();
                let v = troops.iter().map(|p| p.kind).collect::<Vec<_>>();
                let (k, name) = formation(&v);
                let bonus = if k.is_none() {
                    0
                } else if v.iter().all(|&j| Some(j) == k) {
                    3
                } else {
                    1
                };
                let chain: usize = troops.iter().map(|p| p.bonus).sum();
                let adv = g.power()[i].saturating_sub(3 + elite + bonus + chain);
                let advantage = if adv == 0 {
                    String::new()
                } else {
                    format!(" + {adv}克制")
                };
                self.txt(
                    [35, 536 + 72 * i as i32, 740, 62],
                    format!(
                        "{}　3兵 + {elite}精兵 + {bonus}{name} + {chain}连击{advantage}",
                        TEAM[i]
                    ),
                    28,
                    DEEP[i],
                );
            }
            self.txt([800, 448, 756, 56], proper, 32, tone);
            self.quotation([798, 504, 760, 90], &q.marked(), 38);
            self.lines([798, 594, 760, 104], g.explanation_at(g.idx), 28, DIM);
            self.button(
                [76, 705, 309, 70],
                "撤销本题",
                26,
                LIGHT,
                Confirm(Ask::Undo),
            );
            self.button(
                [440, 705, 1090, 70],
                if active { "跳过交锋" } else { go },
                31,
                INK,
                if active { StopFx } else { Next },
            );
        }
    }
    fn play(&mut self, s: &State) {
        self.block([0, 350, 1600, 94], NAV, 0);
        self.block([0, 438, 1600, 5], 0xbf915e, 0);
        if s.g.hp_mode {
            self.duel_hud(s);
        } else {
            self.hud(s);
        }
        match s.g.phase {
            Phase::Ready => self.prompt(s),
            Phase::End => {
                if s.g.hp_mode {
                    self.duel_summary(s);
                } else {
                    self.book(
                        [50, 471, 1500, 84],
                        s.g.winner()
                            .map_or("平分秋色".to_owned(), |i| format!("{}获胜", TEAM[i])),
                        60,
                        SEAL,
                    );
                    self.txt(
                        [55, 560, 1490, 70],
                        format!(
                            "答题分  {} 比 {}　　　战旗  {} 比 {}　　　待复习  {} 题",
                            s.g.score[0],
                            s.g.score[1],
                            s.g.flags[0],
                            s.g.flags[1],
                            s.g.wrong.len()
                        ),
                        34,
                        INK,
                    );
                }
                self.button(
                    [65, 683, 452, 85],
                    if s.g.mode == Mode::Campaign {
                        if s.g.question().target == WORDS[17] {
                            "征战通关"
                        } else {
                            "前往下一关"
                        }
                    } else {
                        "再选模式"
                    },
                    33,
                    INK,
                    Configure(if s.g.mode == Mode::Review {
                        Mode::Classic
                    } else {
                        s.g.mode
                    }),
                );
                self.button(
                    [569, 683, 462, 85],
                    "查看解析",
                    33,
                    LIGHT,
                    Page(Screen::Review),
                );
                if !s.g.wrong.is_empty() {
                    self.button(
                        [1083, 683, 452, 85],
                        "重练错题",
                        33,
                        TEAM_BG[1],
                        Confirm(Ask::Restart(0)),
                    )
                } else {
                    self.button(
                        [1083, 683, 452, 85],
                        "挑战三十题",
                        33,
                        TEAM_BG[1],
                        Confirm(Ask::Restart(30)),
                    )
                }
            }
            _ if s.g.hp_mode => self.duel_answer(s),
            _ => self.resolution(s),
        }
    }
    fn pager(&mut self, page: usize, len: usize, step: usize) {
        let n = len.div_ceil(step).max(1);
        self.txt(
            [598, 700, 404, 75],
            format!("第 {} / {} 页", page + 1, n),
            27,
            DIM,
        );
        if page > 0 {
            self.button([337, 700, 246, 73], "上一页", 27, LIGHT, List(page - 1))
        }
        if page + 1 < n {
            self.button([1017, 700, 246, 73], "下一页", 27, LIGHT, List(page + 1))
        }
    }
    fn players(&mut self, s: &State) {
        self.title(
            "选手与编队",
            format!(
                "{}  ·  点头像当{}主将，下方按钮调整队员",
                s.class_label(),
                TEAM[s.side]
            ),
        );
        for i in 0..2 {
            self.button(
                [1162 + i as i32 * 201, 21, 182, 69],
                format!("{}选人", TEAM[i]),
                27,
                if s.side == i { TEAM_BG[i] } else { LIGHT },
                SelectSide(i),
            )
        }
        if s.members.is_empty() {
            for i in 0..5 {
                self.sprite(
                    [340 + 193 * i, 203, 149, 149],
                    &s.portrait([
                        i as u8 * 3,
                        i as u8 * 2,
                        i as u8,
                        i as u8,
                        (i as u8 + 1) % 5,
                        i as u8,
                        i as u8,
                        i as u8 % 4,
                    ]),
                    12,
                )
            }
            self.book([100, 378, 1400, 88], "全班第一位，谁先上场？", 58, INK);
            self.txt(
                [100, 482, 1400, 63],
                "新玩家可以随机入队，也可以拍照选头像。自由上场只记团队分。",
                31,
                DIM,
            );
        } else {
            for (i, p) in s.members.iter().skip(s.page * 12).take(12).enumerate() {
                let x = 45 + (i % 4) as i32 * 381;
                let y = 136 + (i / 4) as i32 * 174;
                let active = s.g.players.contains(&Some(p.id));
                let tint = p.team.map_or(BORDER, |team| TEAM_BG[team]);
                let bg = if active {
                    if p.team == Some(0) {
                        0xffe3cf
                    } else {
                        0xdeedff
                    }
                } else {
                    LIGHT
                };
                self.panel([x, y, 363, 161], bg, tint, 11);
                self.sprite([x + 12, y + 7, 90, 90], &s.portrait(p.avatar), 7);
                self.txt([x + 105, y + 5, 161, 48], &p.name, 30, INK);
                let mut label = s.role(p);
                if s.public
                    && let Some(entry) = s.ranks.iter().find(|r| r.player.id == p.id)
                {
                    label.push_str(&format!("   {}分", entry.score));
                }
                self.txt(
                    [x + 105, y + 52, 161, 40],
                    label,
                    22,
                    p.team.map_or(DIM, |t| DEEP[t]),
                );
                self.hit(
                    [x, y, 267, 99],
                    &format!("{}担任{}主将", p.name, TEAM[s.side]),
                    Seat(Some(p.id)),
                );
                let arsenal = [x + 270, y + 7, 83, 88];
                self.panel(arsenal, NAV, 0xcb9558, 7);
                self.sprite(
                    [x + 282, y + 7, 59, 59],
                    &s.coated_gear_icon(p.loadout.weapon, p.loadout.tier, p.style[0]),
                    0,
                );
                self.txt([x + 272, y + 63, 79, 30], "武器库", 21, GOLD);
                self.hit(arsenal, &format!("{}的武器库", p.name), PlayerArmory(p.id));
                let assign = [x + 10, y + 101, 112, 51];
                if active {
                    self.block(assign, tint, 7);
                    self.txt(assign, "主将上场中", 20, WHITE);
                } else {
                    let (to, label) = if p.team == Some(s.side) {
                        (None, format!("离开{}", TEAM[s.side]))
                    } else if p.team.is_some() {
                        (Some(s.side), format!("转入{}", TEAM[s.side]))
                    } else {
                        (Some(s.side), format!("加入{}", TEAM[s.side]))
                    };
                    let color = TEAM_BG[s.side];
                    self.panel(assign, if to.is_some() { color } else { LIGHT }, color, 7);
                    self.txt(
                        assign,
                        &label,
                        23,
                        if to.is_some() { WHITE } else { DEEP[s.side] },
                    );
                    self.hit(assign, &label, Assign(p.id, to));
                }
                let shop = [x + 128, y + 101, 68, 51];
                self.panel(shop, NAV, 0xcb9558, 7);
                self.txt(shop, "装扮", 23, GOLD);
                self.hit(shop, "打开装扮阁", Outfit(p.id));
                let sync = [x + 202, y + 101, 71, 51];
                self.panel(sync, GREEN, GREEN, 7);
                self.txt(sync, "微信", 23, WHITE);
                self.hit(sync, &format!("{}的微信练习", p.name), OpenPractice(p.id));
                let edit = [x + 279, y + 101, 74, 51];
                self.panel(edit, PAPER, BORDER, 7);
                self.txt(edit, "档案", 23, SEAL);
                self.hit(edit, "修改档案", Edit(p.id));
            }
        }
        self.pager(s.page, s.members.len(), 12);
        self.button([50, 700, 242, 73], "自由上场", 28, LIGHT, Seat(None));
        self.button(
            [1308, 700, 242, 73],
            "＋ 新玩家",
            28,
            INK,
            Page(Screen::New),
        );
    }
    fn new_player(&mut self, s: &State) {
        self.loadout_title(s, "新玩家入场", s.class_label());
        self.button(
            [1260, 20, 283, 74],
            "已有档案",
            29,
            LIGHT,
            Page(Screen::Players),
        );
        self.panel([53, 147, 710, 489], LIGHT, BORDER, 17);
        self.book([65, 173, 682, 73], "随机领一位小将", 48, INK);
        for i in 0..3 {
            let mut p = s.draft;
            for (j, (_, names)) in PARTS.iter().enumerate() {
                p[j] = (p[j] + i as u8) % names.len() as u8
            }
            self.sprite([113 + 205 * i, 275, 179, 179], &s.portrait(p), 12)
        }
        self.txt([90, 479, 632, 51], "自动取昵称，之后可以修改", 29, DIM);
        self.button([152, 543, 511, 68], "随机生成后微调", 29, INK, Roll);
        self.panel([798, 147, 748, 489], 0x332e46, 0x504057, 17);
        self.book([810, 173, 724, 73], "拍照匹配头像", 48, GOLD);
        let mut preset = s.draft;
        preset[4] = 1;
        self.sprite([1069, 252, 207, 207], &s.portrait(preset), 9);
        self.txt(
            [810, 475, 724, 49],
            "仅本机临时分析，照片不保存、不上传",
            28,
            WHITE,
        );
        self.button([900, 543, 546, 68], "自愿使用摄像头", 29, LIGHT, Camera);
        self.button(
            [53, 674, 710, 94],
            "随机加入红队",
            38,
            TEAM_BG[0],
            NewRandom(0),
        );
        self.button(
            [798, 674, 748, 94],
            "随机加入蓝队",
            38,
            TEAM_BG[1],
            NewRandom(1),
        );
    }
    fn photo(&mut self, s: &State) {
        self.title("拍照匹配", "仅保留选定的头像部件，不保存照片");
        self.button(
            [1260, 22, 283, 70],
            "关闭相机",
            29,
            LIGHT,
            Page(Screen::New),
        );
        self.panel([48, 142, 931, 622], INK, BORDER, 14);
        let ready = s.video.size().0 > 0;
        if ready {
            self.put(
                self.item([53, 147, 921, 612])
                    .pixels_fit(&s.video, SurfaceFit::Fit)
                    .radius(10. * self.k),
            )
        } else {
            self.txt([85, 401, 860, 95], "正在连接摄像头…", 35, GOLD)
        }
        self.book([1010, 224, 530, 82], "一人正对镜头", 48, INK);
        self.lines(
            [1030, 320, 490, 130],
            "让脸和发型完整入镜，保持光线均匀。拍照后可从三款像素形象中选择。",
            28,
            DIM,
        );
        if ready && !s.snapping {
            self.button([1024, 500, 497, 96], "拍照并匹配", 37, TEAM_BG[1], Snap)
        } else {
            self.txt(
                [1024, 500, 497, 96],
                if s.snapping {
                    "匹配中…"
                } else {
                    "等待取景"
                },
                31,
                DIM,
            )
        }
        self.button([1024, 639, 497, 81], "改用随机头像", 29, LIGHT, Roll);
    }
    fn dress(&mut self, s: &State) {
        self.loadout_title(
            s,
            if s.editing.is_some() {
                "修改档案"
            } else {
                "我的像素头像"
            },
            "点箭头换部件，昵称可用中文或数字",
        );
        if let Some(id) = s.editing {
            self.button(
                [1270, 22, 283, 70],
                "删除此玩家",
                27,
                LIGHT,
                Confirm(Ask::Remove(id)),
            )
        } else {
            self.button([1270, 22, 283, 70], "全部随机", 28, LIGHT, Roll)
        }
        self.sprite([173, 140, 327, 327], &s.portrait(s.draft), 17);
        if let Some(variants) = s.variants {
            for (i, p) in variants.into_iter().enumerate() {
                let x = 132 + i as i32 * 144;
                self.panel(
                    [x, 479, 121, 120],
                    LIGHT,
                    if p == s.draft { SEAL } else { BORDER },
                    10,
                );
                self.sprite([x + 5, 484, 111, 110], &s.portrait(p), 8);
                self.hit([x, 479, 121, 120], "选用匹配形象", Choose(i))
            }
        } else {
            self.book([70, 497, 525, 68], "取一个喜欢的昵称", 36, SEAL)
        }
        self.put(
            self.entry(&s.nickname, [68, 614, 332, 68], "nickname", "输入昵称")
                .on_edit(|s: &mut State| &mut s.nickname),
        );
        self.button([421, 613, 182, 66], "换昵称", 27, LIGHT, RandomName);
        for (i, (tag, names)) in PARTS.iter().enumerate() {
            let x = 665 + (i % 2) as i32 * 454;
            let y = 130 + (i / 2) as i32 * 140;
            self.txt(
                [x, y, 410, 49],
                format!("{tag}   {} / {}", s.draft[i] + 1, names.len()),
                25,
                DIM,
            );
            self.button([x, y + 54, 78, 68], "‹", 44, LIGHT, Part(i, -1));
            self.txt(
                [x + 83, y + 51, 246, 76],
                names[s.draft[i] as usize],
                33,
                INK,
            );
            self.button([x + 336, y + 54, 78, 68], "›", 44, LIGHT, Part(i, 1));
        }
        self.button([56, 711, 468, 71], "仅保存档案", 29, INK, Save(None));
        self.button(
            [556, 711, 470, 71],
            "加入红队",
            30,
            TEAM_BG[0],
            Save(Some(0)),
        );
        self.button(
            [1055, 711, 486, 71],
            "加入蓝队",
            30,
            TEAM_BG[1],
            Save(Some(1)),
        );
    }
    fn teacher(&mut self, s: &State) {
        self.title(
            "教师台",
            format!(
                "{}  ·  {}  ·  已答 {} / {} 题",
                s.class_label(),
                s.g.mode.title(),
                s.g.turns.len(),
                s.g.deck.len()
            ),
        );
        self.button([1260, 24, 283, 67], "返回对战", 29, INK, Page(Screen::Play));
        for (i, (head, sub)) in [
            ("出题模式", format!("18 个虚词  ·  {} 道题", pool().len())),
            ("课堂控制", "班级与讲解".into()),
            ("大屏设置", "本次运行有效".into()),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 52 + i as i32 * 504;
            self.panel([x, 135, 481, 554], LIGHT, BORDER, 16);
            self.book([x + 10, 146, 461, 63], head, 40, INK);
            self.txt([x + 15, 206, 451, 39], sub, 25, DIM);
        }
        let [red, blue] = s.answer_keys();
        let keyboard = format!("键盘模式 · {red} / {blue}");
        for (j, (label, cmd)) in [
            ("单字专项", Configure(Mode::Word(0))),
            ("混合挑战", Configure(Mode::Mixed)),
            ("经典对战", Configure(Mode::Classic)),
            ("错题强化", Configure(Mode::Mistakes)),
            ("全题库征战", Configure(Mode::Campaign)),
            ("选择或新建班级", Page(Screen::Classes)),
            ("撤销最近作答", Confirm(Ask::Undo)),
            ("查看已答题解析", Page(Screen::Review)),
            ("重练本局错题", Confirm(Ask::Restart(0))),
            (
                if s.public {
                    "排行榜 · 公开"
                } else {
                    "排行榜 · 隐藏"
                },
                Public,
            ),
            (
                if s.quiet {
                    "动效 · 关"
                } else {
                    "动效 · 开"
                },
                Quiet,
            ),
            (
                if s.big {
                    "大字 · 开"
                } else {
                    "大字 · 关"
                },
                Big,
            ),
            ("切换全屏", Full),
            (keyboard.as_str(), SwitchKeys),
        ]
        .into_iter()
        .enumerate()
        {
            let r = [
                81 + (j / 5) as i32 * 504,
                257 + 84 * (j % 5) as i32,
                422,
                70,
            ];
            if (j == 8 && s.g.wrong.is_empty()) || (matches!(j, 6 | 7) && s.g.turns.is_empty()) {
                self.txt(r, label, 28, 0x947a67);
            } else {
                self.button(
                    r,
                    label,
                    29,
                    match j {
                        4 => DEEP[0],
                        0..=3 | 5 | 10 => INK,
                        _ => PAPER,
                    },
                    cmd,
                );
            }
        }
        self.button(
            [1089, 593, 204, 70],
            "玩法说明",
            29,
            PAPER,
            Page(Screen::Help),
        );
        self.button(
            [1307, 593, 204, 70],
            "退出程序",
            29,
            PAPER,
            Confirm(Ask::Exit),
        );
        self.txt(
            [63, 706, 1116, 75],
            if s.volatile {
                "当前为临时演练，关闭后不保存"
            } else {
                "本机自动保存 · 可随时切换班级或继续征战"
            },
            27,
            DIM,
        );
        self.button(
            [1225, 708, 314, 66],
            "清空本班数据",
            25,
            LIGHT,
            Confirm(Ask::Clear),
        );
    }
    fn setup(&mut self, s: &State) {
        let mode = s.selected_mode;
        let available = s.available_count();
        let total = s.round_size();
        let stage = s.cleared % WORDS.len();
        self.title(
            "出题模式",
            format!(
                "{}　·　18 个虚词　·　{} 道题",
                s.class_label(),
                pool().len()
            ),
        );
        self.button(
            [1260, 24, 283, 67],
            "返回教师台",
            29,
            INK,
            Page(Screen::Teacher),
        );
        for (i, m) in [
            Mode::Word(0),
            Mode::Mixed,
            Mode::Classic,
            Mode::Mistakes,
            Mode::Campaign,
        ]
        .into_iter()
        .enumerate()
        {
            let selected = std::mem::discriminant(&mode) == std::mem::discriminant(&m);
            self.button(
                [53, 150 + i as i32 * 130, 328, 106],
                m.title(),
                34,
                if selected { INK } else { LIGHT },
                Configure(if selected { mode } else { m }),
            );
        }
        self.panel([414, 142, 1133, 631], LIGHT, BORDER, 17);
        let tip = match mode {
            Mode::Word(i) => format!("点选一个虚词　·　「{}」共 {} 题", WORDS[i], available),
            Mode::Classic => "从全库随机抽题，同一局内不重复考点".to_string(),
            Mode::Mixed => "每轮从不同虚词各抽一题，18 个字轮换出题".to_string(),
            Mode::Campaign => {
                if s.cleared == WORDS.len() {
                    "已完成全部 18 关，可从第一关重新征战".to_string()
                } else {
                    format!(
                        "第 {} 关「{}」　·　全班已完成 {} / 18 关",
                        stage + 1,
                        WORDS[stage],
                        s.cleared
                    )
                }
            }
            _ => format!(
                "{}　与　{}　·　待订正 {} 题",
                s.player_name(0),
                s.player_name(1),
                available
            ),
        };
        self.txt([451, 156, 1054, 68], tip, 32, INK);
        if mode == Mode::Mistakes {
            self.panel([460, 245, 1040, 202], PAPER, BORDER, 12);
            self.txt(
                [482, 267, 994, 68],
                if s.g.players == [None; 2] {
                    "请先让已建档的学生上场"
                } else if available == 0 {
                    "两位选手没有待订正的历史错题"
                } else {
                    "汇总当前选手最近一次仍答错的题目"
                },
                33,
                SEAL,
            );
            self.txt(
                [475, 339, 1010, 74],
                "谁答错，谁订正。本人下次答对后，该题移出个人错题。",
                26,
                DIM,
            );
        } else {
            for (i, &word) in WORDS.iter().enumerate() {
                let x = 451 + (i % 9) as i32 * 119;
                let y = 233 + (i / 9) as i32 * 115;
                let selected = mode == Mode::Word(i)
                    || (mode == Mode::Campaign && stage == i && s.cleared < WORDS.len());
                let done = mode == Mode::Campaign && i < s.cleared;
                let fill = if selected {
                    DEEP[0]
                } else if done {
                    GREEN
                } else {
                    PAPER
                };
                let r = [x, y, 103, 100];
                self.panel(r, fill, if done || selected { fill } else { BORDER }, 10);
                self.book(
                    [x, y + 3, 103, 56],
                    word.to_string(),
                    43,
                    if selected || done { WHITE } else { INK },
                );
                self.txt(
                    [x, y + 56, 103, 37],
                    if done {
                        "已通关".into()
                    } else if mode == Mode::Campaign && i > stage {
                        format!("第{}关", i + 1)
                    } else {
                        format!("{} 题", word_total(i))
                    },
                    24,
                    if done || selected { GOLD } else { DIM },
                );
                if matches!(mode, Mode::Word(_)) {
                    self.hit(r, &format!("{}专项", word), Configure(Mode::Word(i)));
                }
            }
        }
        if mode == Mode::Campaign {
            let progress = if let Some(n) = s.checkpoint {
                format!(
                    "已存至本关第 {} / {} 题，继续时保留本关分数。",
                    n, available
                )
            } else {
                format!("本关共 {} 题，答完后查看总成绩即可解锁下一关。", available)
            };
            self.txt([456, 466, 1051, 69], progress, 29, SEAL);
            self.txt(
                [456, 542, 1051, 62],
                "一字一关。切换到其他模式时，征战进度随班级保存。",
                26,
                DIM,
            );
        } else {
            self.txt([443, 479, 166, 78], "本局题量", 27, DIM);
            let all = matches!(mode, Mode::Word(_) | Mode::Mistakes);
            let stride = if all { 177 } else { 221 };
            for (j, n) in [9, 15, 30, 60, 0].into_iter().enumerate() {
                if n == 0 && !all {
                    continue;
                }
                self.button(
                    [621 + j as i32 * stride, 481, stride - 16, 70],
                    if n == 0 {
                        "全部".to_owned()
                    } else {
                        format!("{n} 题")
                    },
                    27,
                    if s.amount == n { INK } else { PAPER },
                    Amount(n),
                );
            }
            let hint = if total == 0 {
                "可以换选手，也可以回教师台重练本局错题。".into()
            } else if s.amount > available {
                format!("可用 {} 题，本局全部出完，不重复补题。", available)
            } else if mode == Mode::Mixed {
                format!("本局覆盖 {} 个不同虚词。", total.min(18))
            } else {
                "双方共用一套题。新局重置队伍积分，保留班级累计战绩。".into()
            };
            self.txt([448, 566, 1057, 63], hint, 25, DIM);
        }
        if total == 0 {
            if s.available(Screen::Players) {
                self.button(
                    [462, 647, 499, 90],
                    "换选手",
                    31,
                    INK,
                    Page(Screen::Players),
                );
                self.button(
                    [983, 647, 516, 90],
                    "新玩家",
                    31,
                    DEEP[1],
                    Page(Screen::New),
                );
            } else {
                self.button(
                    [462, 647, 1037, 90],
                    "返回对战，完成本题后换选手",
                    31,
                    INK,
                    Page(Screen::Play),
                );
            }
        } else {
            let label = match mode {
                Mode::Campaign if s.checkpoint.is_some() => {
                    format!("继续第 {} 关　·　{}", stage + 1, WORDS[stage])
                }
                Mode::Campaign => format!(
                    "开启第 {} 关　·　{}　·　{} 题",
                    stage + 1,
                    WORDS[stage],
                    total
                ),
                Mode::Word(i) => format!("开始「{}」专项　·　{} 题", WORDS[i], total),
                _ => format!("开始{}　·　{} 题", mode.title(), total),
            };
            self.button([462, 647, 1037, 90], label, 34, DEEP[0], Begin);
        }
    }
    fn classes(&mut self, s: &State) {
        self.title("班级管理", format!("当前班级　{}", s.class_label()));
        self.button(
            [1260, 24, 283, 67],
            "返回教师台",
            29,
            LIGHT,
            Page(Screen::Teacher),
        );
        for (i, (id, name)) in s.class_list.iter().skip(s.page * 6).take(6).enumerate() {
            self.button(
                [56, 146 + i as i32 * 88, 595, 69],
                name,
                29,
                if s.g.class_id == *id { INK } else { LIGHT },
                Classroom(*id),
            );
        }
        if s.page > 0 {
            self.button([55, 701, 210, 68], "上一页", 26, LIGHT, List(s.page - 1))
        }
        self.txt(
            [275, 700, 156, 69],
            format!("{} / {}", s.page + 1, s.class_list.len().div_ceil(6)),
            27,
            DIM,
        );
        if (s.page + 1) * 6 < s.class_list.len() {
            self.button([443, 701, 210, 68], "下一页", 26, LIGHT, List(s.page + 1))
        }
        self.panel([710, 146, 831, 622], LIGHT, BORDER, 16);
        self.book([759, 170, 740, 74], "新建班级", 43, INK);
        for (i, t) in ["高一", "高二", "高三"].iter().enumerate() {
            self.button(
                [766 + i as i32 * 244, 273, 224, 73],
                t,
                30,
                if s.grade == i + 1 { INK } else { PAPER },
                Grade(i + 1),
            )
        }
        self.button([766, 391, 137, 72], "−", 38, PAPER, ClassNo(-1));
        self.txt([917, 385, 413, 88], s.auto_class(), 37, INK);
        self.button([1345, 391, 135, 72], "＋", 38, PAPER, ClassNo(1));
        self.put(
            self.entry(
                &s.class_name,
                [766, 510, 714, 78],
                "class-name",
                "可选填自定义班级名，留空使用上方名称",
            )
            .on_edit(|s: &mut State| &mut s.class_name),
        );
        self.button([766, 640, 714, 80], "创建并开始九题对战", 31, INK, AddClass)
    }
    fn review(&mut self, s: &State) {
        self.title("课堂讲解", "只显示已揭晓的题目，未作答的题目不会提前公开");
        self.button([1260, 24, 283, 67], "返回对战", 29, INK, Page(Screen::Play));
        if s.g.turns.is_empty() {
            self.txt([60, 310, 1480, 150], "本局还没有已答题目", 35, DIM);
        }
        for (j, (idx, t)) in
            s.g.turns
                .iter()
                .enumerate()
                .skip(s.page * 4)
                .take(4)
                .enumerate()
        {
            let q = &bank()[s.g.deck[idx]];
            let y = 142 + j as i32 * 135;
            self.panel([46, y, 1508, 120], LIGHT, BORDER, 11);
            self.txt([51, y, 132, 120], format!("第 {} 题", idx + 1), 26, DIM);
            self.book([184, y + 4, 802, 58], q.marked(), 34, INK);
            self.lines([184, y + 60, 1135, 54], s.g.explanation_at(idx), 27, DIM);
            self.txt([995, y + 7, 207, 53], s.g.answer_at(idx), 28, SEAL);
            self.button(
                [1340, y + 62, 192, 47],
                "修改答案",
                25,
                INK,
                EditAnswer(idx),
            );
            if t.second.is_some() {
                for side in 0..2 {
                    let a = t.answer_for(side).unwrap();
                    let choice = ["A", "B", "C", "D"][a.choice.unwrap()];
                    let grade = if a.delta > 0 { "对" } else { "错" };
                    let name = t.players[side]
                        .filter(|_| s.public)
                        .and_then(|id| s.members.iter().find(|p| p.id == id))
                        .map_or("", |p| p.name.as_str());
                    let points = if s.public {
                        format!(" {:+}", a.delta + a.bonus.total())
                    } else {
                        String::new()
                    };
                    self.txt(
                        [1208, y + side as i32 * 30, 325, 31],
                        format!("{} {name} {choice} {grade}{points}", TEAM[side]),
                        22,
                        if a.delta > 0 { GREEN } else { SEAL },
                    );
                }
                continue;
            }
            let players = t.players;
            let t = &t.first;
            let mut earned = Vec::new();
            if s.public && t.bonus.streak() > 0 {
                earned.push(format!("连对 +{}", t.bonus.streak()));
            }
            if s.public && t.bonus.knockout > 0 {
                earned.push(format!("击破 +{}", t.bonus.knockout));
            }
            if s.public && t.bonus.accuracy > 0 {
                earned.push(format!("正确率 +{}", t.bonus.accuracy));
            }
            let who = t.team.map_or_else(
                || "旧局未答".to_string(),
                |side| {
                    let name = players[side]
                        .filter(|_| s.public && s.g.bonus_mode)
                        .and_then(|id| s.members.iter().find(|p| p.id == id))
                        .map_or("", |p| p.name.as_str());
                    format!("{} {name}  {:+}", TEAM[side], t.delta)
                },
            );
            if earned.is_empty() {
                self.txt(
                    [1208, y + 7, 325, 53],
                    who,
                    26,
                    if t.delta > 0 { GREEN } else { SEAL },
                );
            } else {
                self.txt(
                    [1208, y, 325, 34],
                    who,
                    24,
                    if t.delta > 0 { GREEN } else { SEAL },
                );
                self.txt([1208, y + 33, 325, 29], earned.join("  "), 21, DIM);
            }
        }
        self.pager(s.page, s.g.turns.len(), 4);
        if !s.g.wrong.is_empty() {
            self.button(
                [1268, 701, 273, 71],
                "重练错题",
                28,
                INK,
                Confirm(Ask::Restart(0)),
            )
        }
    }
    fn help(&mut self, s: &State) {
        self.title(
            "玩法说明",
            if s.g.hp_mode {
                "两队各选一次，双方都提交后一起判题"
            } else {
                "旧局 · 一题出一兵，三题争一旗"
            },
        );
        let rows = if s.g.hp_mode {
            [
                (
                    "选答",
                    "红队在左，蓝队在右。按键或点选后锁定答案。只有一队答对，该队进攻。",
                    "都答对时，用时短的一队进攻。用时相同或都答错则平局，双方不扣血。",
                ),
                (
                    "攻击力",
                    "攻击力 = 20 + 15 × 本队本局正确率，四舍五入。首次作答前为 20。",
                    "两队各自累计连击，答错才中断。答对比对手慢，也能保留连击。",
                ),
                (
                    "回合",
                    "双方各有 100 血。打空对方血条就赢一回合，下一回合回满血，正确率继续累计。",
                    "答完全部题先比胜场。胜场相同且末回合还没分胜负时，比剩余血量，再相同就平局。",
                ),
                if s.g.bonus_mode {
                    (
                        "积分奖励",
                        "答对 +10，答错 −5。个人连对第 3、5、10 题另加 5、10、20 分，击破对手再加 5 分。",
                        "全场答完，个人作答至少 5 题且正确率达到 90% 再加 20 分。奖励可叠加，不影响伤害。",
                    )
                } else {
                    (
                        "成长",
                        "作答成长 +1，答对再 +1。本局沿用旧积分规则，新开一局可获得额外积分。",
                        "连续答对触发合击，命中时随机出现火、风、冰特效。招式和特效不改变伤害。",
                    )
                },
            ]
        } else {
            [
                (
                    "上场",
                    "「换选手」里点头像当主将，点「加入」当队员。自由上场只记团队分。",
                    "所有武器任选。作答成长 +1，答对再 +1，换武器保留成长，每件都能成为神器。",
                ),
                (
                    "选答",
                    "双方都选完后判题。都答对比用时，快者胜。同速或都答错则本题平局。",
                    "每题必答。答对 +10，答错 −5。讲解完点「下一题」或「下一战」继续。",
                ),
                (
                    "连击",
                    "同队连对 2、3、5、8、13、21、34、55… 题时自动出招，连击越高特效越强。",
                    "战力加成每 5 连循环，第 2、3、5 题分别 +1、+2、+3。本队答错时中断。",
                ),
                (
                    "交锋",
                    "每题双方同兵 +1，本题胜方再 +1。两兵同类 +1，三兵同类 +3。三题一战。",
                    "战力高者得旗。总成绩先比答题分，同分比战旗，均相同为平局。",
                ),
            ]
        };
        for (i, (head, line1, line2)) in rows.into_iter().enumerate() {
            let y = 136 + i as i32 * 132;
            self.panel([53, y, 1492, 116], LIGHT, BORDER, 12);
            self.book([63, y, 218, 115], head, 39, SEAL);
            self.txt([279, y + 5, 1236, 54], line1, 28, INK);
            self.txt([279, y + 58, 1236, 50], line2, 26, DIM);
        }
        let [red, blue] = s.answer_keys();
        let full = if cfg!(target_os = "macos") {
            "Control + Command + F"
        } else {
            "F11"
        };
        self.txt(
            [60, 678, 986, 50],
            format!("共用键盘　红队 {red}　蓝队 {blue}　依次对应 A、B、C、D"),
            29,
            INK,
        );
        self.txt(
            [60, 730, 986, 44],
            format!("空格继续　{full} 全屏　在「教师台」切换键盘模式"),
            24,
            DIM,
        );
        self.button(
            [1085, 692, 445, 80],
            "回到战场",
            33,
            INK,
            Page(Screen::Play),
        );
    }
    fn dialog(&mut self, s: &State) {
        self.put(
            self.item([0, 0, 1600, 900])
                .fill(Color::BLACK.alpha(0.56))
                .on_press(|_: &mut State| {}),
        );
        self.panel([293, 231, 1014, 445], PAPER, BORDER, 24);
        if let Some(message) = &s.message {
            self.book([365, 282, 870, 71], "提示", 48, SEAL);
            self.lines([352, 365, 895, 125], message, 30, INK);
            self.button([538, 533, 524, 85], "知道了", 32, INK, Dismiss)
        } else if let Some(ask) = s.ask {
            let (title, detail) = match ask {
                Ask::RevealAnswer => (
                    "教师修改答案？".into(),
                    "本题还未作答。继续后会显示正确答案和解析，请教师确认。".into(),
                ),
                Ask::Evolve(_, id, _) => {
                    self.exchange(s, 2, id, true);
                    return;
                }
                Ask::Buy(_, slot, id) => {
                    self.exchange(s, slot, id, false);
                    return;
                }
                Ask::Clear => (
                    "清空本班全部数据？".into(),
                    format!(
                        "将删除「{}」的玩家、装扮、战绩、练习、勋章和微信绑定，无法撤销。",
                        s.class_label()
                    ),
                ),
                Ask::Remove(id) => (
                    "删除玩家档案？".into(),
                    format!(
                        "将删除「{}」的档案、装扮、个人榜记录、练习、勋章和微信绑定。队伍分数保留。",
                        s.members
                            .iter()
                            .find(|p| p.id == id)
                            .map_or("", |p| p.name.as_str())
                    ),
                ),
                Ask::Invite => (
                    "已关闭投屏并核对学生？".into(),
                    "确认后显示绑定码。请只交给本人，持码者可访问该学生的成长档案并使用积分。"
                        .into(),
                ),
                Ask::Revoke(false) => (
                    "作废绑定码？".into(),
                    "还没使用的绑定码将失效，之后需要重新生成。".into(),
                ),
                Ask::Revoke(true) => (
                    "解除微信绑定？".into(),
                    "该微信将无法继续访问本档案。已同步的装扮、成长、勋章和练习记录保留。".into(),
                ),
                Ask::Exit => (
                    "结束本次课堂？".into(),
                    if s.volatile {
                        "当前为临时演练，关闭后不保存。".into()
                    } else {
                        "进度已保存在这台电脑上，下次启动可继续。".into()
                    },
                ),
                Ask::Undo if s.g.pending.is_some() => (
                    "撤销本题的选择？".into(),
                    "两队重新选答并重新计时，前面已答的题目不受影响。".into(),
                ),
                Ask::Undo => (
                    "撤销本题？".into(),
                    if s.g.hp_mode {
                        "两队重新选答本题，回退血量、胜场、正确率和学习积分。"
                    } else {
                        "两队重新选答本题，积分、兵符和战旗一并恢复。"
                    }
                    .into(),
                ),
                Ask::Begin(mode, _) => {
                    let title = if mode == Mode::Campaign && s.checkpoint.is_some() {
                        "继续本班的征战进度？".to_string()
                    } else {
                        format!("开始{} · {} 题？", mode.title(), s.round_size())
                    };
                    let detail = if s.g.mode == Mode::Campaign && s.g.phase != Phase::End {
                        "本关已自动保存，随时可回到征战继续。".into()
                    } else if mode == Mode::Campaign && s.cleared == WORDS.len() {
                        "你已通关。再次征战将从第一关开始，班级累计战绩保留。".into()
                    } else {
                        "将结束当前对战，保留玩家档案和班级累计战绩。".into()
                    };
                    (title, detail)
                }
                Ask::Restart(n) => (
                    if n == 0 {
                        format!("重练本局的 {} 道题？", s.g.wrong.len())
                    } else {
                        format!("开启新的 {n} 题对战？")
                    },
                    "本局结束，班级累计战绩保留，队伍积分从零开始。".into(),
                ),
            };
            self.book([350, 278, 900, 85], title, 47, INK);
            self.lines([350, 372, 900, 110], &detail, 30, DIM);
            self.button([355, 534, 418, 85], "取消", 31, LIGHT, Cancel);
            self.button(
                [828, 534, 417, 85],
                "确认",
                31,
                if matches!(ask, Ask::Clear | Ask::Remove(_)) {
                    TEAM_BG[0]
                } else {
                    INK
                },
                Yes,
            )
        }
    }
}
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    let mut u = Layout::new(w.max(1.), h.max(1.), cx.env().scale);
    if let Some(editor) = &s.answer_editor {
        u.correction(s, editor);
        if s.message.is_some() {
            u.dialog(s);
        }
        return u.tree;
    }
    if let Some(card) = &s.journey {
        u.journey(s, card);
        return u.tree;
    }
    if let Some(card) = &s.practice {
        u.practice(s, card);
        if s.message.is_some() || s.ask.is_some() {
            u.dialog(s);
        }
        return u.tree;
    }
    match s.screen {
        Screen::Play => u.play(s),
        Screen::Players => u.players(s),
        Screen::New => u.new_player(s),
        Screen::Dress => u.dress(s),
        Screen::Wardrobe => u.shop(s),
        Screen::Armory => u.armory(s),
        Screen::Photo => u.photo(s),
        Screen::Board => u.board(s),
        Screen::Teacher => u.teacher(s),
        Screen::Setup => u.setup(s),
        Screen::Classes => u.classes(s),
        Screen::Review => u.review(s),
        Screen::Help => u.help(s),
    }
    if s.screen != Screen::Armory {
        u.footer(s, cx.is_full_screen());
    }
    if s.notice_until > s.now {
        u.panel([465, 140, 670, 76], NAV, GOLD, 15);
        u.txt([472, 140, 656, 76], &s.notice, 32, GOLD);
    }
    if s.message.is_some() || s.ask.is_some() {
        u.dialog(s)
    }
    u.tree
}

#[cfg(test)]
mod display_tests {
    use super::*;

    #[test]
    fn rounded_rates_do_not_promise_an_unearned_bonus() {
        assert_eq!(accuracy_text(0, 0), "—");
        assert_eq!(accuracy_text(26, 29), "89.66%");
        assert_eq!(accuracy_text(9, 10), "90%");
        assert_eq!(accuracy_text(5, 5), "100%");
    }

    #[test]
    fn framebuffer_edges_and_texels_stay_aligned() {
        for (w, h, dpi, avatar, weapon) in [
            (1366., 768., 1., 72, 48),
            (1920., 1080., 1.25, 108, 64),
            (1920., 1080., 1.5, 108, 64),
            (2560., 1440., 1.25, 144, 80),
            (3840., 2160., 2., 216, 128),
        ] {
            let u = Layout::new(w / dpi, h / dpi, dpi);
            let to_px = |v: f32| {
                let px = v * dpi;
                assert!((px.round() - px).abs() < 0.001, "{px} at {dpi}");
                px.round() as i32
            };
            let a = u.bounds([47, 609, 365, 79]).map(to_px);
            let b = u.bounds([412, 609, 381, 79]).map(to_px);
            assert_eq!(a[0] + a[2], b[0]);
            let hero = u.sprite_bounds([18, 7, 90, 90], (36, 36)).map(to_px);
            assert_eq!(hero[2..], [avatar; 2]);
            let icon = u.sprite_bounds([44, 369, 55, 55], (16, 16)).map(to_px);
            assert_eq!(icon[2..], [weapon; 2]);
        }
    }

    #[test]
    fn stage_keeps_the_lineup_in_view() {
        for (w, h) in [(1024., 768.), (1366., 768.), (1280., 800.), (2560., 1080.)] {
            let u = Layout::new(w, h, 1.);
            let [left, top, width, height] = u.bounds([0, 0, 1600, 351]);
            assert!(left >= 0. && top >= 0. && left + width <= w);
            let visible_rows = height * 480. / width;
            assert!((104.5..=132.5).contains(&visible_rows));
            assert_eq!(left * 2. + width, w);
        }
    }

    #[test]
    fn wrap_preserves_marked_characters_in_the_whole_bank() {
        for q in bank() {
            let raw = q.text.chars().collect::<Vec<_>>();
            let mark = q.marked();
            let chars = mark.chars().collect::<Vec<_>>();
            assert_eq!(raw[q.position], q.target);
            if raw.len() >= 25 {
                let mid = clause_break(&q.text);
                assert!(mid.max(raw.len() - mid) <= 21, "{}", q.text);
                assert!(!"。；，、？！".contains(raw[mid]));
            }
            if chars.len() > 22 {
                let mid = clause_break(&mark);
                assert!(mid <= q.position || mid >= q.position + 3, "{mark}");
                assert!(!"。；，、？！".contains(chars[mid]));
            }
        }
        let text = "浩浩乎如冯虚御风，而不知其所止；飘飘乎如遗世独立，羽化而登仙。";
        assert_eq!(text.chars().nth(clause_break(text) - 1), Some('；'));
    }
}
