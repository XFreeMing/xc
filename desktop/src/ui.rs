use crate::app::{Action, Action::*, Ask, MOVES, PARTS, Screen, Show, State, TEAM, formation};
use crate::game::{Mode, Phase, WEAPONS, WORDS, bank, pool, word_total};
use rune::{
    Color, Cursor, Cx, El, Family, ImageFilter, Pixels, SurfaceFit, TextStyle, Tx, el, text,
    text_input,
};

type Rect = [i32; 4];
#[path = "ui/shop.rs"]
mod shop;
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
const BOOK: &str = "KaiTi, STKaiti, SimSun, Microsoft YaHei";
const SANS: &str = "Microsoft YaHei, Microsoft YaHei UI, SimHei, SimSun, Inter";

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
    // Snap *both* edges. Adjacent fills then share one device-pixel edge at any Windows scale.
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
        // lifted finger cannot choose equipment or advance the result screen.
        if matches!(
            action,
            Pick(..) | Forge(_) | Next | StopFx | Confirm(Ask::Undo)
        ) {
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
    fn entry(&mut self, s: &State, r: Rect, student: bool, placeholder: &str) {
        let field = if student { &s.nickname } else { &s.class_name };
        let style = TextStyle::new(self.thickness(31.), 500.);
        let [x, y, w, h] = self.bounds(r);
        self.put(
            text_input(field, style)
                .single_line()
                .label(placeholder.to_owned())
                .key(if student { "nickname" } else { "class-name" })
                .placeholder(placeholder.to_owned(), color(DIM))
                .color(color(INK))
                .padding(13. * self.k)
                .absolute(x, y)
                .size(w, h)
                .fill(color(WHITE))
                .radius(self.k * 10.)
                .border(self.thickness(2.), color(BORDER))
                .on_edit(move |s: &mut State| {
                    if student {
                        &mut s.nickname
                    } else {
                        &mut s.class_name
                    }
                }),
        );
    }
    fn title(&mut self, name: &str, sub: impl AsRef<str>) {
        self.book([45, 21, 330, 74], name, 50, INK);
        self.txt([390, 30, 770, 58], sub, 26, DIM);
        self.block([48, 114, 1504, 2], BORDER, 0);
    }
    fn footer(&mut self, s: &State, full: bool) {
        self.block([0, 804, 1600, 96], NAV, 0);
        self.block([0, 804, 1600, 3], 0xb5834c, 0);
        self.book([24, 810, 213, 85], "一字成军", 41, GOLD);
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
        let deciding = beat.is_some_and(|(i, u)| i < 2 || u < crate::art::RELEASE);
        let g = &s.g;
        let styles = s.styles();
        self.put(
            self.item([0, 0, 1600, 351])
                .pixels_fit(&s.scenery, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );
        for i in 0..2 {
            let flip = |x: i32, w: i32| if i == 0 { x } else { 1600 - x - w };
            let active = g.team == Some(i)
                && matches!(g.phase, Phase::Forge | Phase::Reveal | Phase::Battle);
            let fill = if active { TEAM_BG[i] } else { DEEP[i] };
            // Stepped ends keep the score banners on the same grid as the flags.
            for (offset, edge) in [(7, NAV), (4, GOLD), (0, fill)] {
                for (width, height) in [(441, 104), (453, 92), (465, 80), (477, 68)] {
                    let w = width + offset;
                    self.block([flip(0, w), 0, w, height + offset], edge, 0);
                }
            }
            self.panel([flip(15, 96), 4, 96, 96], NAV, GOLD, 5);
            self.sprite([flip(18, 90), 7, 90, 90], &s.team_avatar(i), 3);
            if let Some(id) = g.players[i]
                && g.phase != Phase::Forge
            {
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
                [flip(265, 102), 3, 102, 95],
                &g.score[i].to_string(),
                64,
                WHITE,
                800,
                SANS,
            );
            self.panel([flip(370, 78), 28, 78, 46], NAV, 0xe5b06c, 5);
            self.txt(
                [flip(370, 78), 27, 78, 46],
                format!(
                    "旗 {}",
                    g.flags[i].saturating_sub(usize::from(deciding && s.battle_win() == Some(i)))
                ),
                24,
                GOLD,
            );
            let position = |n: usize| 403 - 120 * n as i32;
            if s.public {
                // Match the three home positions, nearest to the commander first.
                for (n, member) in s.teammates(i).take(3).enumerate() {
                    let name = [flip(position(n) - 55, 110), 125, 110, 38];
                    self.panel(name, NAV, if i == 0 { 0xf78f73 } else { 0x82c2ff }, 5);
                    self.txt(name, &member.name, 23, if n == 0 { GOLD } else { WHITE });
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
                } else if current && g.phase == Phase::Forge {
                    self.sprite([x + 6, 369, 55, 55], &s.arm(styles[i][j + 1][0], g.roll), 0);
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
        if assist.is_none() {
            self.panel([620, -10, 360, 78], NAV, GOLD, 8);
            for x in [640, 960] {
                self.block([x - 7, 28, 14, 6], GOLD, 0);
                self.block([x - 3, 24, 6, 14], GOLD, 0);
            }
            self.txt(
                [653, 1, 294, 61],
                if let Some((i, u)) = beat {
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
            Phase::Forge => "锻造精兵",
            Phase::Ready => "先点先答",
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
        if let Some((Show::Skill(_, c), _)) = s.show {
            let label = format!("{} · {}", g.question().label(g.question().key()), MOVES[c]);
            self.panel([628, 109, 344, 61], INK, 0xeeb465, 9);
            self.txt([632, 109, 336, 61], label, 30, GOLD)
        }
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
    fn answer_grid(&mut self, side: usize, options: &[&str; 4], big: bool) {
        let left = if side == 0 { 24 } else { 878 };
        let paint = TEAM_BG[side];
        let tint = [0xfff5e9, 0xf0f7ff][side];
        for (i, &label) in options.iter().enumerate() {
            let x = left + i as i32 % 2 * 356;
            let y = 614 + i as i32 / 2 * 92;
            let r = [x, y, 342, 78];
            self.block([x, y + 4, 342, 78], DEEP[side], 10);
            self.panel(r, tint, paint, 10);
            let badge = [x + 12, y + 13, 52, 52];
            self.block(badge, paint, 7);
            let letter = ["A", "B", "C", "D"][i];
            self.txt(badge, letter, 32, WHITE);
            self.txt([x + 68, y, 265, 78], label, if big { 43 } else { 38 }, INK);
            self.hit(
                r,
                &format!("{} {letter} {label}", TEAM[side]),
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
        for side in 0..2 {
            self.answer_grid(side, &options, s.big);
        }
        // The two 2×2 grids have identical order and equal hit areas.
        for (side, &paint) in TEAM_BG.iter().enumerate() {
            let x = if side == 0 { 734 } else { 866 };
            for j in -2i32..=2 {
                let offset = j.abs() * 6;
                self.block(
                    [
                        x + if side == 0 { offset } else { -offset } - 4,
                        650 + j * 6,
                        8,
                        6,
                    ],
                    paint,
                    0,
                );
            }
        }
        self.label([755, 617, 90, 69], "VS", 44, INK, 800, SANS);
        self.button([747, 712, 106, 65], "跳过", 26, LIGHT, Skip);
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
        let proper = match (g.team, g.choice) {
            (Some(i), Some(choice)) if choice == g.correct() => {
                format!("{}答对 +10　{correct}  {answer}", TEAM[i])
            }
            (Some(i), Some(choice)) => format!(
                "{}选 {}  −5　正确答案 {correct}  {answer}",
                TEAM[i], letters[choice]
            ),
            _ => format!("本题跳过 · 不计分　{correct}  {answer}"),
        };
        let ok = g.choice == Some(g.correct());
        let side = g.team.unwrap_or_default();
        let tone = if ok {
            GREEN
        } else if g.team.is_some() {
            SEAL
        } else {
            INK
        };
        if g.phase == Phase::Forge {
            let weapon_style = s.styles()[side][1 + g.idx % 3][0];
            let (x, other) = if side == 0 { (35, 815) } else { (815, 35) };
            self.txt(
                [x, 465, 751, 56],
                format!("{}选择装备  ·  共享{}兵", TEAM[side], WEAPONS[g.roll]),
                30,
                DEEP[side],
            );
            for k in 0..3 {
                let a = x + k as i32 * 253;
                let power = g.preview(k);
                let r = [a, 538, 238, 234];
                self.panel(r, LIGHT, BORDER, 14);
                self.sprite([a + 63, 543, 112, 105], &s.arm(weapon_style, k), 0);
                self.txt(
                    [a, 643, 238, 53],
                    ["穿云弓", "破军刀", "玄铁盾"][k],
                    33,
                    INK,
                );
                let status = if g.idx % 3 == 2 || g.idx + 1 == g.deck.len() {
                    match power[side].cmp(&power[1 - side]) {
                        std::cmp::Ordering::Equal => "平战",
                        std::cmp::Ordering::Greater => "夺旗",
                        _ => "落败",
                    }
                } else if g.roll == k {
                    "保留"
                } else {
                    "转兵"
                };
                self.txt(
                    [a, 701, 238, 51],
                    format!("{} 战力 · {}", power[side], status),
                    26,
                    if status == "夺旗" { GREEN } else { DIM },
                );
                self.hit(r, "锻造装备", Forge(k))
            }
            self.txt([other, 458, 749, 60], proper, 34, tone);
            self.quotation([other, 521, 749, 100], &q.marked(), 44);
            self.lines(
                [other + 10, 627, 725, 156],
                &q.explain,
                if s.big { 35 } else { 30 },
                DIM,
            );
        } else if g.phase == Phase::Reveal {
            self.txt([90, 455, 1420, 66], proper, 37, tone);
            self.book([60, 521, 1480, 78], q.marked(), 54, INK);
            self.lines(
                [95, 601, 1410, 83],
                &q.explain,
                if s.big { 37 } else { 32 },
                INK,
            );
            self.txt(
                [75, 695, 595, 79],
                if ok {
                    format!(
                        "{}锻造了{}兵 · 精兵 +1",
                        TEAM[side],
                        WEAPONS[g.armies[side][g.idx % 3].kind]
                    )
                } else {
                    format!("两队各获得一名{}兵", WEAPONS[g.roll])
                },
                26,
                DIM,
            );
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
            self.book(
                [35, 454, 740, 71],
                format!("{win}　{red} 比 {blue}"),
                43,
                SEAL,
            );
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
                let adv = g.power()[i].saturating_sub(3 + elite + bonus);
                self.txt(
                    [35, 536 + 72 * i as i32, 740, 62],
                    format!("{}　3兵 + {elite}精兵 + {bonus}{name} + {adv}克制", TEAM[i]),
                    28,
                    DEEP[i],
                );
            }
            self.txt([800, 448, 756, 56], proper, 32, tone);
            self.quotation([798, 504, 760, 90], &q.marked(), 38);
            self.lines([798, 594, 760, 104], &q.explain, 28, DIM);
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
        self.hud(s);
        match s.g.phase {
            Phase::Ready => self.prompt(s),
            Phase::End => {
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
                self.txt([x + 107, y + 5, 243, 48], &p.name, 30, INK);
                let mut label = s.role(p);
                if s.public
                    && let Some(entry) = s.ranks.iter().find(|r| r.player.id == p.id)
                {
                    label.push_str(&format!("   {}分", entry.score));
                }
                self.txt(
                    [x + 107, y + 52, 243, 40],
                    label,
                    22,
                    p.team.map_or(DIM, |t| DEEP[t]),
                );
                self.hit(
                    [x, y, 363, 99],
                    &format!("{}担任{}主将", p.name, TEAM[s.side]),
                    Seat(Some(p.id)),
                );
                let assign = [x + 10, y + 101, 123, 51];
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
                let shop = [x + 140, y + 101, 99, 51];
                self.panel(shop, NAV, 0xcb9558, 7);
                self.txt(shop, "装扮", 23, GOLD);
                self.hit(shop, "打开装扮阁", Outfit(p.id));
                let edit = [x + 246, y + 101, 107, 51];
                self.panel(edit, PAPER, BORDER, 7);
                self.txt(edit, "修改档案", 22, SEAL);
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
        self.title(
            "新玩家入场",
            format!("{}   ·   随机加入即可上场，无需相机", s.class_label()),
        );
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
        self.title(
            if s.editing.is_some() {
                "修改档案"
            } else {
                "我的像素头像"
            },
            "点击左右箭头换部件，昵称可用中文或数字",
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
        self.entry(s, [68, 614, 332, 68], true, "输入昵称");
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
    fn board(&mut self, s: &State) {
        self.title(
            "答题榜",
            format!("{}  ·  同分并列，队内前 3 位跟随主将出战", s.class_label()),
        );
        for i in 0..2 {
            self.button(
                [1160 + i * 195, 24, 178, 67],
                if i == 0 { "班级累计" } else { "本局" },
                27,
                if (i == 0) == s.cumulative { INK } else { LIGHT },
                RankMode(i == 0),
            );
        }
        let pos = [
            (50, 164),
            (324, 270),
            (606, 247),
            (869, 161),
            (1042, 231),
            (1290, 219),
        ];
        for ((x, w), name) in
            pos.into_iter()
                .zip(["名次", "玩家", "队内位置", "答对", "正确率", "积分"])
        {
            self.txt([x, 128, w, 48], name, 26, DIM)
        }
        self.block([54, 187, 1492, 2], BORDER, 0);
        if s.ranks.is_empty() {
            self.book([50, 301, 1500, 95], "等你拿下第一分", 58, INK);
            self.txt(
                [80, 415, 1440, 70],
                "新玩家入队后，完成一次作答即可上榜。",
                31,
                DIM,
            );
            if s.available(Screen::New) {
                self.button([570, 514, 460, 79], "创建玩家", 32, INK, Page(Screen::New))
            }
        }
        for (i, entry) in s.ranks.iter().skip(s.page * 6).take(6).enumerate() {
            let y = 190 + i as i32 * 78;
            if entry.rank <= 3 {
                self.block(
                    [100, y + 8, 64, 59],
                    [0xeebb58, 0xbdc9da, 0xe0a477][entry.rank - 1],
                    15,
                )
            }
            self.txt([50, y, 164, 75], entry.rank.to_string(), 33, INK);
            self.sprite([244, y + 6, 65, 65], &s.portrait(entry.player.avatar), 8);
            self.txt([324, y, 270, 75], &entry.player.name, 32, INK);
            let badge = [618, y + 10, 223, 54];
            if let Some(team) = entry.player.team {
                let active = s.g.players[team] == Some(entry.player.id);
                self.panel(
                    badge,
                    if active { DEEP[team] } else { LIGHT },
                    TEAM_BG[team],
                    9,
                );
                self.txt(
                    badge,
                    s.role(&entry.player),
                    26,
                    if active { WHITE } else { DEEP[team] },
                );
            } else {
                self.txt(badge, "未分队", 25, DIM);
            }
            self.txt([869, y, 161, 75], entry.correct.to_string(), 32, INK);
            self.txt(
                [1042, y, 231, 75],
                format!(
                    "{:.0}%",
                    100. * entry.correct as f32 / entry.total.max(1) as f32
                ),
                32,
                INK,
            );
            self.txt([1290, y, 219, 75], entry.score.to_string(), 37, SEAL);
            self.block([54, y + 76, 1492, 2], BORDER, 0);
        }
        let pages = s.ranks.len().div_ceil(6);
        if pages > 1 {
            if s.page > 0 {
                self.button([565, 695, 138, 70], "上一页", 25, LIGHT, List(s.page - 1));
            }
            self.txt(
                [708, 695, 184, 70],
                format!("{} / {}", s.page + 1, pages),
                27,
                DIM,
            );
            if s.page + 1 < pages {
                self.button([897, 695, 138, 70], "下一页", 25, LIGHT, List(s.page + 1));
            }
        }
        for i in 0..2 {
            let label = if let Some(p) = s.member(i) {
                s.ranks.iter().find(|r| r.player.id == p.id).map_or_else(
                    || format!("{} · 待作答", p.name),
                    |r| format!("{} · 第 {} 名 · {} 分", p.name, r.rank, r.score),
                )
            } else {
                format!("{} · 自由上场不记个人分", TEAM[i])
            };
            self.button(
                if pages > 1 {
                    [52 + i as i32 * 1008, 690, 488, 80]
                } else {
                    [52 + i as i32 * 764, 690, 727, 80]
                },
                label,
                29,
                TEAM_BG[i],
                Page(Screen::Play),
            )
        }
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
            ("玩法说明", Page(Screen::Help)),
            ("退出程序", Confirm(Ask::Exit)),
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
        self.entry(
            s,
            [766, 510, 714, 78],
            false,
            "可选填自定义班级名，留空使用上方名称",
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
            self.book([184, y + 4, 946, 58], q.marked(), 34, INK);
            self.lines([184, y + 60, 1352, 54], &q.explain, 27, DIM);
            self.txt([1138, y + 7, 224, 53], q.label(q.key()), 28, SEAL);
            self.txt(
                [1365, y + 7, 175, 53],
                t.team.map_or_else(
                    || "已跳过".to_owned(),
                    |i| format!("{} {:+}", TEAM[i], t.delta),
                ),
                27,
                if t.delta == 10 { GREEN } else { SEAL },
            );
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
    fn help(&mut self) {
        self.title("玩法说明", "一题出一兵，三题争一旗");
        for (i, (head, line1, line2)) in [
            (
                "上场",
                "「换选手」里点头像当主将，点「加入」当队员。自由上场只记团队分。",
                "后排按榜单站位。点主将头像进入装扮阁，可兑换皮肤、进化伙伴，不加战力。",
            ),
            (
                "选答",
                "红队点左边，蓝队点右边。直接点 A、B、C、D，先点的一队作答。",
                "答对 +10，答错 −5。另一队不计分。点中间的「跳过」可直接看解析。",
            ),
            (
                "锻造",
                "每题两队获得相同的随机兵。答对的一方可换装备，精兵额外 +1。",
                "每兵 1 点，两件同类装备再加 1 点，三件同类再加 3 点。",
            ),
            (
                "交锋",
                "三题一战。双方成阵后，盾克弓、弓克刀、刀克盾，克制方再加 1。",
                "战力高者得旗。总成绩先比答题分，同分比战旗，均相同为平局。",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 136 + i as i32 * 132;
            self.panel([53, y, 1492, 116], LIGHT, BORDER, 12);
            self.book([63, y, 218, 115], head, 39, SEAL);
            self.txt([279, y + 5, 1236, 54], line1, 28, INK);
            self.txt([279, y + 58, 1236, 50], line2, 26, DIM);
        }
        self.txt(
            [60, 687, 986, 82],
            "键盘　红队 A–D　蓝队 1–4　锻造 1–3　空格继续　F11 全屏",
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
                        "将删除「{}」的玩家、装扮、战绩与进度，无法撤销。",
                        s.class_label()
                    ),
                ),
                Ask::Remove(id) => (
                    "删除玩家档案？".into(),
                    format!(
                        "将删除「{}」的档案、装扮和个人榜记录。队伍分数保留。",
                        s.members
                            .iter()
                            .find(|p| p.id == id)
                            .map_or("", |p| p.name.as_str())
                    ),
                ),
                Ask::Exit => (
                    "结束本次课堂？".into(),
                    if s.volatile {
                        "当前为临时演练，关闭后不保存。".into()
                    } else {
                        "进度已保存在这台电脑上，下次启动可继续。".into()
                    },
                ),
                Ask::Undo => (
                    "撤销最近一次作答？".into(),
                    "两队重新选答本题，积分、兵符和战旗一并恢复。".into(),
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
                        format!("重练 {} 道错题和未答题？", s.g.wrong.len())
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
    match s.screen {
        Screen::Play => u.play(s),
        Screen::Players => u.players(s),
        Screen::New => u.new_player(s),
        Screen::Dress => u.dress(s),
        Screen::Wardrobe => u.shop(s),
        Screen::Photo => u.photo(s),
        Screen::Board => u.board(s),
        Screen::Teacher => u.teacher(s),
        Screen::Setup => u.setup(s),
        Screen::Classes => u.classes(s),
        Screen::Review => u.review(s),
        Screen::Help => u.help(),
    }
    u.footer(s, cx.is_full_screen());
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
