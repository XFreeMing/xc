use super::*;
use crate::art;
use crate::wardrobe::{
    Fitting, NAMES, STAGES, TABS, evolution_cost, form_color, form_name, gem, mix, move_name, price,
};

const BACK: u32 = 0x131427;
const PANEL: u32 = 0x24263f;
const EDGE: u32 = 0x535373;
const MUTED: u32 = 0xc2c4df;
const AMBER: u32 = 0xffca69;
const MINT: u32 = 0x7ae7bb;

fn partner_status(f: &Fitting, id: u8) -> String {
    let carrying = f.items.style[2] == id;
    let form = f.items.forms[id as usize];
    format!(
        "{} · {}",
        STAGES[form as usize - 1],
        if carrying { "随行" } else { "拥有" }
    )
}

impl Layout {
    fn coin(&mut self, x: i32, y: i32, k: i32) {
        for (j, row) in [
            "..ggggg..",
            ".gyyyyyg.",
            "gywwwyyyo",
            "gyyoooyyo",
            "gyyoboyyo",
            "gyyoooyyo",
            "gxyyyyyxo",
            ".oxxxxxo.",
            "..ooooo..",
        ]
        .iter()
        .enumerate()
        {
            for (i, t) in row.bytes().enumerate() {
                let c = match t {
                    b'g' => 0xffc05a,
                    b'w' => 0xfffec2,
                    b'y' => 0xffda60,
                    b'x' => 0xf5a531,
                    b'o' => 0xbc6029,
                    b'b' => 0x662e26,
                    _ => continue,
                };
                self.block([x + k * i as i32, y + k * j as i32, k, k], c, 0);
            }
        }
    }
    fn twinkle(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for i in -2i32..=2 {
            let n = [2, 1, 0][i.unsigned_abs() as usize];
            self.block([x - r * n, y + r * i, r * (2 * n + 1), r], c, 0);
        }
        self.block([x, y, r, r], WHITE, 0);
    }
    fn shop_button(&mut self, r: Rect, label: &str, active: bool, action: Action) {
        let [x, y, w, h] = r;
        let (bg, edge, text) = if active {
            (AMBER, 0xffe5a1, 0x341933)
        } else {
            (PANEL, EDGE, WHITE)
        };
        self.block(
            [x, y + 4, w, h],
            if active { 0xb46b32 } else { 0x0e0f24 },
            9,
        );
        self.panel(r, bg, edge, 9);
        self.txt(
            [x + 7, y, w - 14, h],
            label,
            if h > 70 { 30 } else { 26 },
            text,
        );
        self.hit(r, label, action);
    }
    fn showcase(&mut self, s: &State, f: &Fitting) {
        let accent = f.accent();
        self.put(
            self.item([36, 117, 560, 656])
                .pixels_fit(&f.stage, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );
        // Bronze frame and four stepped corner ornaments.
        for (x, dx) in [(36, 1), (592, -1)] {
            self.block([x, 117, 4, 656], 0xa57950, 0);
            for (y, dy) in [(117, 1), (769, -1)] {
                self.block([36, y, 560, 4], 0xa57950, 0);
                for j in 0..12 {
                    self.block([x + j * 4 * dx, y + dy * 8, 4, 4], GOLD, 0);
                    self.block([x + dx * 8, y + j * 4 * dy, 4, 4], GOLD, 0);
                }
                self.block([x + dx * 16 - 4, y + dy * 16 - 4, 12, 12], accent, 0);
            }
        }
        self.twinkle(146, 170, 4, accent);
        self.twinkle(480, 170, 4, accent);
        self.book([167, 135, 298, 69], f.name(), 48, WHITE);
        let at = if s.quiet { 0. } else { s.now as f32 };
        for j in 0..28 {
            let x = 67 + ((j * 97) % 488);
            let offset = (j * 61) as f32 + at * (16. + (j % 4) as f32 * 6.);
            let y = 560 - offset.rem_euclid(304.) as i32;
            let b = if j % 4 == 0 { 6 } else { 4 };
            if j % 5 == 0 {
                self.twinkle(x, y, 2, accent)
            } else {
                self.block([x, y, b, b], accent, 0);
            }
        }
        if f.partner_selected() {
            // Orbiting diamonds distinguish evolved forms, even in a still frame.
            // Keep the two sides clear of the face in the central 380px.
            for side in [-1, 1] {
                for i in 1..f.form {
                    let phase = at * 1.45 + (i as f32) * 1.9;
                    let x = 316 + (201 + i as i32 * 13 + (phase.sin() * 9.) as i32) * side;
                    let y = 234 + i as i32 * 103 + (phase.cos() * 27.) as i32;
                    for j in -5i32..=5 {
                        let width = 3 * (6 - j.abs());
                        self.block(
                            [x - width, y + 5 * j, 2 * width, 5],
                            if j.abs() == 5 {
                                WHITE
                            } else if j < 0 {
                                accent
                            } else {
                                mix(accent, NAV, 87)
                            },
                            0,
                        );
                    }
                    self.twinkle(x - 1, y - 1, 3, WHITE);
                    self.twinkle(x, y - 42, 2, accent);
                    self.twinkle(x, y + 42, 2, accent);
                }
            }
        }
        if f.focus() {
            self.sprite([126, 203, 380, 380], &f.model, 0);
        } else {
            // Anchor the feet to the center of the dais, even when the display's
            // physical scale picks a slightly different integer sprite multiple.
            let [x, _, w, h] = self.sprite_bounds([48, 177, 536, 402], f.model.size());
            let base = self.bounds([36, 570, 560, 4])[1];
            self.put(
                el().absolute(x, self.snap(base - h * 66. / 72.))
                    .size(w, h)
                    .pixels_fit(&f.model, SurfaceFit::Fit)
                    .image_filter(ImageFilter::Nearest),
            );
        }
        if f.sparkle_until > s.now {
            let progress = 1. - ((f.sparkle_until - s.now) / 1.1) as f32;
            for i in 0..16 {
                let a = i as f32 * std::f32::consts::TAU / 16. + progress * 0.66;
                let r = 100. + (1. - (1. - progress).powi(3)) * 129.;
                self.twinkle(
                    314 + (a.cos() * r) as i32,
                    425 + (a.sin() * r * 0.71) as i32,
                    (5. - 4. * progress) as i32,
                    if i % 2 == 0 { GOLD } else { accent },
                );
            }
        }
        if f.partner_selected() {
            // A low-contrast backing separates the skill caption from the plinth.
            self.panel([63, 615, 506, 52], 0x17172d, mix(0x181a32, accent, 99), 8);
            let skill = move_name(f.id(), f.form);
            self.twinkle(91, 641, 4, accent);
            self.twinkle(535, 641, 4, accent);
            self.txt(
                [107, 611, 420, 59],
                format!("{}  ·  {skill}", STAGES[f.form as usize - 1]),
                31,
                accent,
            );
        } else {
            for (slot, &skin) in f.trial.iter().enumerate() {
                let trying = skin != f.items.style[slot]
                    || slot == 2 && f.form != f.items.forms[skin as usize];
                let tag = if trying { "试 · " } else { "" };
                let (name, color) = if slot == 2 {
                    (form_name(skin, f.form), form_color(skin, f.form))
                } else {
                    (NAMES[slot][skin as usize], gem(slot, skin))
                };
                self.txt(
                    [47 + slot as i32 * 179, 621, 178, 51],
                    format!("{tag}{name}"),
                    22,
                    color,
                );
            }
        }
        if f.slot == 2 {
            if f.id() == 0 {
                self.txt([63, 680, 509, 66], "当前预览不携带精灵或神兽", 24, MUTED);
            } else {
                self.shop_button([65, 680, 242, 63], "单独看", f.closeup, CloseUp(true));
                self.shop_button([324, 680, 242, 63], "随行效果", !f.closeup, CloseUp(false));
            }
            return;
        }
        let real = [63, 682, 121, 61];
        self.shop_button(real, "实装", f.sample.is_none(), Pose(4));
        for (i, name) in ["弓", "刀", "盾", "收起"].iter().enumerate() {
            let x = 192 + i as i32 * 96;
            let r = [x, 682, 88, 61];
            let on = f.sample == Some(i);
            self.panel(
                r,
                if on { mix(PANEL, accent, 58) } else { PANEL },
                if on { accent } else { EDGE },
                7,
            );
            if i < 3 {
                self.sprite([x + 4, 690, 45, 45], &s.icon(0, f.trial[0], i), 0);
            }
            let text = if i == 3 { r } else { [x + 47, 682, 38, 61] };
            self.txt(text, name, 25, if on { GOLD } else { WHITE });
            self.hit(r, &format!("预览{name}"), Pose(i));
        }
    }
    fn skin_card(&mut self, s: &State, f: &Fitting, id: u8) {
        let pos = id;
        let id = if f.tab == 2 && pos > 0 { pos + 8 } else { pos };
        let i = id as usize;
        let slot = f.slot;
        let gem = gem(slot, id);
        let name = NAMES[slot][i];
        let compact = slot == 2;
        let height = if compact { 102 } else { 136 };
        let picked = id == f.id();
        let worn = f.items.style[slot] == id;
        let owned = f.items.owned[slot][i];
        let x = 620 + 320 * (pos % 3) as i32;
        let y = 204 + (height + 13) * (pos / 3) as i32;
        let r = [x, y, 304, height];
        let light = f.tab == 2;
        let bg = if light {
            mix(0xfff8e8, gem, if picked { 78 } else { 27 })
        } else {
            mix(0x202036, gem, if picked { 44 } else { 13 })
        };
        let edge = if light { 0xc8947c } else { mix(PANEL, gem, 81) };
        let selected = if light { 0xc64a59 } else { GOLD };
        if picked {
            self.block([x - 3, y - 3, 310, height + 6], selected, 12);
        }
        self.panel(r, bg, if picked { selected } else { edge }, 10);
        let text_y = if compact { y - 17 } else { y };
        if compact && id == 0 {
            self.panel([x + 32, y + 14, 74, 74], NAV, EDGE, 37);
            self.txt([x + 32, y + 14, 74, 74], "无", 34, MUTED);
        } else if compact {
            self.sprite(
                [x + 18, y + 1, 100, 100],
                &s.icon(2, art::companion_form(id, f.items.forms[i]), 0),
                0,
            );
        } else {
            self.sprite(
                [x + 5, y + 4, 128, 128],
                &s.icon(slot, id, f.shown_weapon()),
                0,
            );
        }
        self.txt(
            [x + 122, text_y + 21, 171, 48],
            name,
            29,
            if light { 0x542f48 } else { WHITE },
        );
        if worn || owned {
            let c = match (light, worn) {
                (true, true) => GREEN,
                (true, false) => DIM,
                (false, true) => MINT,
                _ => MUTED,
            };
            self.txt(
                [x + 122, text_y + 71, 171, 44],
                if compact && id != 0 {
                    partner_status(f, id)
                } else if worn {
                    "已装备".into()
                } else if id == 0 {
                    "免费".into()
                } else {
                    "已拥有".into()
                },
                24,
                c,
            );
        } else {
            self.coin(x + 152, text_y + 80, 3);
            self.txt(
                [x + 180, text_y + 68, 94, 48],
                format!("{} 分", price(slot, id).unwrap()),
                24,
                if light { 0x963e29 } else { GOLD },
            );
        }
        if picked {
            self.twinkle(x + 284, y + 16, 3, selected);
        }
        self.hit(r, &format!("预览{name}"), TryOn(id));
    }
    fn beast_card(&mut self, s: &State, f: &Fitting, j: usize) {
        let id = (j + 9) as u8;
        let accent = gem(2, id);
        let x = 620 + 480 * (j % 2) as i32;
        let y = 204 + 173 * (j / 2) as i32;
        let r = [x, y, 464, 159];
        let selected = f.id() == id;
        let (dark, mid) = match id {
            9 => (0x0b2933, 0x16665e),
            10 => (0x182239, 0x415e87),
            11 => (0x34182d, 0x86342a),
            _ => (0x0f213c, 0x145571),
        };
        if selected {
            self.block([x - 3, y - 3, 470, 165], GOLD, 13);
        }
        self.panel(
            r,
            dark,
            if selected {
                GOLD
            } else {
                mix(dark, accent, 118)
            },
            10,
        );
        for (radius, c) in [
            (73, mix(dark, mid, 161)),
            (70, dark),
            (64, mid),
            (61, mix(dark, mid, 125)),
        ] {
            self.block(
                [x + 109 - radius, y + 80 - radius, 2 * radius, 2 * radius],
                c,
                radius,
            );
        }
        for (dx, dy, size) in [(42, 35, 3), (181, 118, 2), (32, 103, 2), (169, 29, 2)] {
            self.twinkle(x + dx, y + dy, size, accent);
        }
        let form = f.items.forms[id as usize];
        self.sprite(
            [x + 37, y + 8, 144, 144],
            &s.icon(2, art::companion_form(id, form), 0),
            0,
        );
        let name = NAMES[2][id as usize];
        self.book([x + 208, y + 5, 210, 56], name, 42, WHITE);
        self.txt(
            [x + 205, y + 61, 216, 39],
            move_name(id, form),
            26,
            form_color(id, form),
        );
        self.block([x + 230, y + 103, 165, 2], mid, 0);
        if f.items.owned[2][id as usize] {
            let carried = f.items.style[2] == id;
            self.txt(
                [x + 206, y + 105, 214, 49],
                partner_status(f, id),
                25,
                if carried { MINT } else { MUTED },
            );
        } else {
            self.coin(x + 261, y + 116, 3);
            self.txt(
                [x + 285, y + 105, 97, 49],
                format!("{} 分", price(2, id).unwrap()),
                26,
                GOLD,
            );
        }
        if selected {
            self.twinkle(x + 437, y + 24, 4, GOLD);
        }
        self.hit(r, &format!("查看{name}"), TryOn(id));
    }
    fn evolution_path(&mut self, s: &State, f: &Fitting) {
        let id = f.id();
        if id == 0 {
            self.panel([620, 554, 944, 98], NAV, EDGE, 10);
            self.txt(
                [620, 554, 944, 98],
                "选择一只伙伴，预览它的三阶形态和招式",
                28,
                MUTED,
            );
            return;
        }
        for stage in 1..=3u8 {
            let i = stage as usize - 1;
            let x = 620 + i as i32 * 324;
            let r = [x, 554, 296, 100];
            let active = stage == f.form;
            let unlocked = stage <= f.level();
            let tint = [0x88f3db, 0xcfacff, 0xffd375][i];
            let line = if active { tint } else { mix(EDGE, tint, 44) };
            if active {
                self.block([x - 3, 551, 302, 106], tint, 12);
            }
            self.panel(r, mix(BACK, tint, if active { 50 } else { 16 }), line, 10);
            self.sprite(
                [x + 6, 558, 92, 92],
                &s.icon(2, art::companion_form(id, stage), 0),
                0,
            );
            self.txt([x + 103, 562, 85, 41], STAGES[i], 29, tint);
            for j in 0..stage as i32 {
                self.twinkle(x + 205 + j * 24, 581, 3, tint);
            }
            let carried = f.items.style[2] == id && f.items.forms[id as usize] == stage;
            let desc = if carried {
                "随行中".to_string()
            } else if unlocked {
                "已解锁".to_string()
            } else if let Some(cost) = evolution_cost(stage) {
                format!("进化 {cost} 分")
            } else {
                format!("兑换 {} 分", price(2, id).unwrap())
            };
            self.txt(
                [x + 93, 604, 171, 40],
                desc,
                24,
                if unlocked { MINT } else { WHITE },
            );
            self.hit(
                r,
                &format!("预览{}形态 {}", STAGES[i], form_name(id, stage)),
                PreviewForm(stage),
            );
            if stage < 3 {
                for j in -2i32..=2 {
                    self.block(
                        [x + 313 - 4 * j.abs(), 602 + j * 5, 6, 5],
                        if unlocked { GOLD } else { EDGE },
                        0,
                    );
                }
            }
        }
    }
    fn sparring(&mut self, s: &State, f: &Fitting, start: f64) {
        self.block([0, 0, 1600, 810], BACK, 0);
        self.book([40, 18, 341, 86], "实战预览", 49, GOLD);
        let age = s.now - start;
        let hero = armory::career(f.kit().role);
        let stage = format!("{}　·　{}", hero.name, hero.skill);
        self.txt([424, 22, 752, 76], stage, 36, WHITE);
        self.txt([1180, 19, 369, 88], "仅供预览 · 不计分", 25, MUTED);
        self.block([0, 111, 1600, 4], GOLD, 0);
        self.put(
            self.item([0, 115, 1600, 440])
                .pixels_fit(&f.arena, SurfaceFit::Fill)
                .image_filter(ImageFilter::Nearest),
        );
        self.block([0, 555, 1600, 4], GOLD, 0);
        let portion = (age / Fitting::TRIAL_SECONDS).clamp(0., 1.);
        self.block([0, 559, (1600. * portion) as i32, 6], MINT, 0);
        for (slot, &id) in f.trial.iter().enumerate() {
            let x = 222 + 400 * slot as i32;
            if slot != 2 || id != 0 {
                self.sprite(
                    [x + 12, 579, 78, 78],
                    &s.icon(slot, f.display_style()[slot], f.shown_weapon()),
                    0,
                );
            }
            if slot == 2 && id != 0 {
                self.txt(
                    [x + 86, 580, 296, 74],
                    format!(
                        "{} · {}",
                        STAGES[f.form as usize - 1],
                        form_name(id, f.form)
                    ),
                    29,
                    form_color(id, f.form),
                );
            } else {
                self.txt(
                    [x + 96, 580, 246, 74],
                    NAMES[slot][id as usize],
                    30,
                    gem(slot, id),
                );
            }
        }
        self.shop_button([360, 686, 409, 76], "返回装扮", false, ShowDuel(false));
        self.shop_button([831, 686, 409, 76], "再看一次", true, ShowDuel(true));
    }
    pub(super) fn shop(&mut self, s: &State) {
        let Some(f) = &s.fitting else { return };
        let Some(p) = s.members.iter().find(|p| p.id == f.player) else {
            return;
        };
        if let Some(start) = f.duel {
            self.sparring(s, f, start);
            return;
        }
        let fairy = f.tab == 2;
        if fairy {
            for j in 0..30 {
                self.block(
                    [0, 92 + j * 24, 1600, 24],
                    mix(0xf7c9c9, 0xffebcf, j as u32 * 8),
                    0,
                );
            }
        } else {
            self.block([0, 0, 1600, 810], BACK, 0);
        }
        self.block([0, 0, 1600, 93], NAV, 0);
        self.block([0, 93, 1600, 3], 0x98734f, 0);
        self.book([21, 6, 184, 80], "装扮阁", 48, GOLD);
        self.block([217, 19, 2, 56], EDGE, 0);
        self.sprite([238, 12, 70, 70], &s.portrait(p.avatar), 8);
        self.txt([314, 12, 130, 69], &p.name, 30, WHITE);
        self.coin(466, 31, 4);
        self.txt([510, 9, 122, 31], "可用积分", 21, MUTED);
        self.txt(
            [509, 35, 127, 49],
            if s.public {
                f.items.balance.to_string()
            } else {
                "隐藏".to_owned()
            },
            32,
            GOLD,
        );
        // Both selectors edit this same student. No separate roster or currency.
        let kit = f.kit();
        for (x, title, detail, icon, action) in [
            (
                649,
                "职业",
                armory::career(kit.role).name,
                s.role_icon(kit.role),
                WardrobeRoles,
            ),
            (
                878,
                "武器",
                armory::weapon(kit.weapon).name,
                s.gear_icon(kit.weapon, kit.tier),
                OpenArmory,
            ),
        ] {
            let r = [x, 9, 216, 75];
            self.panel(r, SELECT, EDGE, 10);
            self.sprite([x + 6, 16, 59, 60], &icon, 0);
            self.txt([x + 64, 12, 144, 30], format!("{title}  ›"), 22, GOLD);
            self.txt([x + 65, 40, 143, 39], detail, 24, WHITE);
            self.hit(r, &format!("选择{title}，当前{detail}"), action);
        }
        self.shop_button(
            [1110, 15, 222, 60],
            if s.quiet {
                "动效已关"
            } else {
                "实战预览"
            },
            !s.quiet,
            ShowDuel(true),
        );
        self.shop_button(
            [1355, 15, 209, 60],
            if f.origin.0 == Screen::Play {
                "返回战场"
            } else {
                "返回编队"
            },
            false,
            LeaveShop,
        );
        self.showcase(s, f);
        for (tab, &(title, slot, first, last)) in TABS.iter().enumerate() {
            let n = (first..=last)
                .filter(|&i| f.items.owned[slot][i as usize])
                .count();
            let r = [620 + 192 * tab as i32, 117, 176, 67];
            self.shop_button(
                r,
                &format!("{title}  {n}/{}", last - first + 1),
                f.tab == tab,
                Category(tab),
            );
        }
        if f.tab == 4 {
            for j in 0..4 {
                self.beast_card(s, f, j);
            }
        } else {
            for i in 0..9 {
                self.skin_card(s, f, i);
            }
        }
        if f.slot == 2 {
            self.evolution_path(s, f);
        }
        self.block([620, 667, 944, 2], if fairy { 0xbd7a6e } else { EDGE }, 0);
        let category = f.category();
        let desc = match f.slot {
            0 => "涂装为当前武器染色",
            1 if f.id() > 8 => "仙衣与配套头饰",
            1 if f.id() == 0 => "恢复职业原装",
            1 => "战袍、头饰和披风",
            _ if f.id() == 0 => "精灵和神兽共用一个位置",
            _ if f.prerequisite() == Some(1) => "请先兑换初遇形态",
            _ if f.prerequisite() == Some(2) => "请先解锁觉醒形态",
            _ if f.level() == 3 => "已满阶 · 免费切换形态",
            _ if f.form > 1 && !f.owned() => "进化后可免费换回",
            _ => "点上方形态预览进化",
        };
        self.txt(
            [620, 683, 348, 40],
            desc,
            25,
            if fairy { 0x652c4e } else { WHITE },
        );
        self.txt(
            [620, 727, 348, 36],
            if s.public {
                format!("累计 {} 分　已用 {} 分", f.items.points, f.items.spent)
            } else {
                "只改变外观，不影响伤害".into()
            },
            22,
            if fairy { DIM } else { MUTED },
        );
        if f.slot == 2 {
            self.shop_button([982, 688, 193, 76], "不携带", false, TryOn(0));
        } else {
            self.shop_button(
                [982, 688, 193, 76],
                if f.can_restore() {
                    "还原搭配"
                } else {
                    "整套试穿"
                },
                false,
                WholeSet,
            );
        }
        let buy = [1198, 686, 366, 80];
        if let Some(required) = f.prerequisite() {
            self.shop_button(
                buy,
                &format!("查看{}形态", STAGES[required as usize - 1]),
                false,
                PreviewForm(required),
            );
        } else if f.partner_selected() && f.wearing() && f.level() < 3 {
            let next = f.level() + 1;
            self.shop_button(
                buy,
                &format!("预览进化 · {}", STAGES[next as usize - 1]),
                true,
                PreviewForm(next),
            );
        } else if f.wearing() || (!f.owned() && f.items.balance < f.cost()) {
            let label = if f.wearing() {
                match (f.slot, f.id()) {
                    (2, 0) => "未携带".into(),
                    (2, _) => format!("{}随行中", f.name()),
                    _ => format!("{category}已装备"),
                }
            } else if s.public {
                format!("还差 {} 分", f.cost() - f.items.balance)
            } else {
                "积分不足".to_owned()
            };
            self.panel(buy, PANEL, EDGE, 10);
            self.txt(buy, label, 29, if f.wearing() { MINT } else { MUTED });
        } else {
            self.shop_button(
                buy,
                &if f.slot == 2 {
                    if f.id() == 0 {
                        "确认收回".to_string()
                    } else if f.owned() {
                        format!("携带{}", f.name())
                    } else if f.form > 1 {
                        format!("进化至{}  ·  {} 分", STAGES[f.form as usize - 1], f.cost())
                    } else {
                        format!("兑换{}  ·  {} 分", f.name(), f.cost())
                    }
                } else if f.owned() {
                    format!("装备{category}")
                } else {
                    format!("兑换{category}  ·  {} 分", f.cost())
                },
                true,
                Wear,
            );
        }
    }
    pub(super) fn exchange(&mut self, s: &State, slot: usize, id: u8, evolving: bool) {
        let Some(f) = s.fitting.as_ref() else { return };
        let Some(p) = s.members.iter().find(|p| p.id == f.player) else {
            return;
        };
        self.panel([293, 231, 1014, 445], NAV, GOLD, 22);
        self.twinkle(427, 298, 6, GOLD);
        self.twinkle(1165, 298, 6, GOLD);
        self.book(
            [456, 251, 688, 88],
            if evolving {
                format!("为「{}」进化{}？", p.name, NAMES[2][id as usize])
            } else {
                format!("为「{}」兑换{}？", p.name, f.category())
            },
            44,
            WHITE,
        );
        self.sprite(
            [414, 346, 161, 161],
            &s.icon(slot, f.display_style()[slot], f.shown_weapon()),
            0,
        );
        self.txt(
            [580, 335, 603, 68],
            if evolving {
                format!(
                    "{} · {}  /  {} 分",
                    STAGES[f.form as usize - 1],
                    f.name(),
                    f.cost()
                )
            } else {
                format!("{}  ·  {} 分", f.name(), f.cost())
            },
            34,
            GOLD,
        );
        self.txt(
            [580, 403, 603, 50],
            if s.public {
                format!(
                    "可用积分   {}   →   {}",
                    f.items.balance,
                    f.items.balance - f.cost()
                )
            } else {
                "兑换不影响排行榜积分".to_owned()
            },
            28,
            WHITE,
        );
        self.txt(
            [580, 458, 603, 46],
            if evolving {
                "进化后立即随行，可免费换回已解锁形态"
            } else if slot == 2 {
                "兑换后立即随行，原有伙伴可免费换回"
            } else {
                "仅兑换这一件，自动装备，以后可免费换穿"
            },
            24,
            MUTED,
        );
        self.shop_button([355, 534, 418, 85], "取消", false, Cancel);
        self.shop_button(
            [828, 534, 417, 85],
            if evolving {
                "确认进化"
            } else {
                "确认兑换"
            },
            true,
            Yes,
        );
    }
}
