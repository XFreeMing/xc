//! The order here is part of the save format. Append new skins, never renumber them.
use crate::app::Screen;
use crate::armory::Loadout;
use crate::art;
use crate::store::{Closet, Player};
use rune::Pixels;

pub const CATEGORIES: [&str; 3] = ["涂装", "服装", "精灵"];
pub const NAMES: [&[&str]; 3] = [
    &[
        "武器原色",
        "青竹破风",
        "寒霜凝刃",
        "赤焰流火",
        "惊雷裂空",
        "流樱飞雪",
        "沧海潮生",
        "星河逐月",
        "金龙破晓",
    ],
    &[
        "职业原装",
        "青竹侠衣",
        "寒霜银甲",
        "赤焰羽衣",
        "惊雷战铠",
        "流樱花裳",
        "沧海鳞甲",
        "星河天衣",
        "金龙御甲",
        "花影藤萝",
        "桃雪灵狐",
        "晴空织星",
        "碧玉清音",
        "月宫玉兔",
        "樱桃铃兰",
        "琉璃人鱼",
        "蝶梦流萤",
    ],
    &crate::armory::PARTNER_NAMES,
];
pub const GEMS: [u32; 17] = [
    0xbccae4, 0x6cf1bf, 0x8ceaff, 0xff885b, 0xce91ff, 0xffa4cb, 0x5cbaff, 0x9c9aff, 0xffcd60,
    0xdaafff, 0xffb3cd, 0xffdc81, 0x83edcc, 0xffe3ba, 0xff98af, 0x70e7ff, 0xc795ff,
];
pub const COMPANIONS: [u32; 13] = [
    0xbccae4, 0xd79bff, 0xffacca, 0xffda57, 0x67edc2, 0xefe5ff, 0xff86bb, 0x66dfff, 0xc596ff,
    0x50edbf, 0xd0efff, 0xff8a5d, 0x5edbff,
];
pub const TABS: [(&str, usize, u8, u8); 5] = [
    ("涂装", 0, 1, 8),
    ("战甲", 1, 1, 8),
    ("仙衣", 1, 9, 16),
    ("精灵", 2, 1, 8),
    ("神兽", 2, 9, 12),
];
pub fn gem(slot: usize, id: u8) -> u32 {
    if slot == 2 {
        COMPANIONS[id as usize]
    } else {
        GEMS[id as usize]
    }
}
const COSTS: [i64; 9] = [0, 10, 20, 30, 40, 50, 60, 80, 100];
pub fn price(slot: usize, id: u8) -> Option<i64> {
    NAMES.get(slot)?.get(id as usize)?;
    if slot == 2 && id >= 9 {
        return Some(60);
    }
    COSTS
        .get(if id > 8 { id - 8 } else { id } as usize)
        .copied()
}

pub const STAGES: [&str; 3] = ["初遇", "觉醒", "神话"];
pub fn evolution_cost(stage: u8) -> Option<i64> {
    match stage {
        2 => Some(30),
        3 => Some(60),
        _ => None,
    }
}

// The first form shares its name with the species. Further forms have their
// own display names, but never become independent items in the inventory.
const FORMS: [[&str; 2]; 12] = [
    ["绯蕾花灵", "金莲花神"],
    ["焰尾灵狐", "九尾天狐"],
    ["星环使者", "银河星君"],
    ["逐风灵雀", "霓羽神鸟"],
    ["弦月灵兔", "桂宫金兔"],
    ["铃音灵猫", "星印天猫"],
    ["泡泡灵鲸", "沧海云鲸"],
    ["幻影灵蝶", "流光蝶后"],
    ["霆光青龙", "金霄苍龙"],
    ["霜锋白虎", "星芒圣虎"],
    ["红莲朱雀", "鎏金神凰"],
    ["冰魄玄武", "玄冥帝君"],
];
const MOVES: [[&str; 3]; 12] = [
    ["藤花飞舞", "绯花绽放", "金莲万华"],
    ["桃雪飞星", "灵焰追影", "九尾流火"],
    ["星芒闪烁", "星环回旋", "流星天雨"],
    ["翠羽轻旋", "破空风刃", "七彩翎阵"],
    ["玉兔捣药", "弯月飞轮", "金月当空"],
    ["粉爪突袭", "铃音回响", "星印神爪"],
    ["水花跃击", "泡影之歌", "鲸落千浪"],
    ["蝶舞花间", "紫蝶幻影", "流光蝶阵"],
    ["苍龙引雷", "碧霄雷动", "金龙天罚"],
    ["裂空三爪", "霜刃破空", "星辉十字斩"],
    ["焚天火羽", "红莲业火", "凤舞九天"],
    ["玄甲镇潮", "冰晶裂阵", "玄冥星潮"],
];
pub fn form_name(id: u8, form: u8) -> &'static str {
    if id == 0 || form == 1 {
        NAMES[2][id as usize]
    } else {
        FORMS[id as usize - 1][form as usize - 2]
    }
}
pub fn move_name(id: u8, form: u8) -> &'static str {
    MOVES[id as usize - 1][form as usize - 1]
}
pub fn form_color(id: u8, form: u8) -> u32 {
    let base = COMPANIONS[id as usize];
    match form {
        2 => mix(base, 0xccacff, 110),
        3 => 0xffdc83,
        _ => base,
    }
}

pub struct Fitting {
    pub player: i64,
    pub origin: (Screen, usize),
    pub items: Closet,
    pub slot: usize,
    pub tab: usize,
    pub trial: [u8; 3],
    pub form: u8,
    pub closeup: bool,
    pub duel: Option<f64>,
    pub arena: Pixels,
    // The three old paint samples and the unarmed pose are optional.
    // None always shows the student's actual role, weapon and mastery.
    pub sample: Option<usize>,
    squad: art::Squad,
    pub stage: Pixels,
    pub model: Pixels,
    pub sparkle_until: f64,
    avatar: [u8; 8],
    team: usize,
    tint: Option<(u32, u8)>,
}

impl Fitting {
    pub fn new(
        p: &Player,
        origin: (Screen, usize),
        items: Closet,
        squad: art::Squad,
        team: usize,
    ) -> Self {
        Self {
            player: p.id,
            origin,
            trial: items.style,
            form: items.forms[items.style[2] as usize],
            closeup: false,
            duel: None,
            arena: Pixels::new(),
            items,
            avatar: p.avatar,
            team,
            squad,
            slot: 0,
            tab: 0,
            sample: None,
            stage: Pixels::new(),
            model: Pixels::new(),
            tint: None,
            sparkle_until: 0.,
        }
    }
    pub fn id(&self) -> u8 {
        self.trial[self.slot]
    }
    pub fn select_item(&mut self, id: u8) {
        self.trial[self.slot] = id;
        if self.slot == 2 {
            self.form = self.items.forms[id as usize];
        }
    }
    pub fn partner_selected(&self) -> bool {
        self.slot == 2 && self.id() != 0
    }
    pub fn level(&self) -> u8 {
        self.items.levels[self.trial[2] as usize]
    }
    pub fn prerequisite(&self) -> Option<u8> {
        (self.partner_selected() && self.form > self.level() + 1).then(|| self.level() + 1)
    }
    pub fn display_style(&self) -> [u8; 3] {
        let [weapon, clothes, companion] = self.trial;
        [weapon, clothes, art::companion_form(companion, self.form)]
    }
    pub fn accent(&self) -> u32 {
        if self.partner_selected() {
            form_color(self.id(), self.form)
        } else {
            gem(self.slot, self.id())
        }
    }
    pub fn name(&self) -> &'static str {
        if self.partner_selected() {
            form_name(self.id(), self.form)
        } else {
            NAMES[self.slot][self.id() as usize]
        }
    }
    pub fn cost(&self) -> i64 {
        if self.partner_selected() && self.form > 1 {
            evolution_cost(self.form).unwrap()
        } else {
            price(self.slot, self.id()).unwrap()
        }
    }
    pub fn category(&self) -> &'static str {
        if self.slot == 2 && self.id() >= 9 {
            "神兽"
        } else {
            CATEGORIES[self.slot]
        }
    }
    pub fn focus(&self) -> bool {
        self.slot == 2 && self.id() != 0 && self.closeup
    }
    pub fn select_tab(&mut self, tab: usize) {
        self.sample = None;
        self.tab = tab;
        let (_, slot, first, last) = TABS[tab];
        self.slot = slot;
        self.closeup = slot == 2;
        if slot == 2 && !(first..=last).contains(&self.trial[2]) {
            let active = self.items.style[2];
            self.select_item(if (first..=last).contains(&active) {
                active
            } else {
                first
            });
        }
        if tab == 2 && self.trial[1] < 9 {
            self.trial[1] = if self.items.style[1] >= 9 {
                self.items.style[1]
            } else {
                9
            };
        } else if tab == 1 && self.trial[1] >= 9 {
            self.trial[1] = if (1..9).contains(&self.items.style[1]) {
                self.items.style[1]
            } else {
                1
            };
        }
    }
    pub fn shown_weapon(&self) -> usize {
        self.sample.filter(|&i| i < 3).unwrap_or(1)
    }
    fn matching_set(&self) -> [u8; 3] {
        let id = self.id();
        let pair = if id > 8 {
            [4, 5, 7, 1, 2, 5, 6, 4][(id - 9) as usize]
        } else {
            id
        };
        [pair, id, self.trial[2]]
    }
    pub fn can_restore(&self) -> bool {
        self.slot != 2
            && self.trial[..2] != self.items.style[..2]
            && self.trial == self.matching_set()
    }
    pub fn try_set(&mut self) {
        if self.slot == 2 {
            return;
        }
        if self.can_restore() {
            self.trial[..2].copy_from_slice(&self.items.style[..2]);
            if self.slot == 1 {
                self.tab = if self.trial[1] >= 9 { 2 } else { 1 };
            }
        } else {
            self.trial = self.matching_set();
        }
        self.sample = None;
    }
    pub fn owned(&self) -> bool {
        if self.partner_selected() {
            self.form <= self.level()
        } else {
            self.items.owned[self.slot][self.id() as usize]
        }
    }
    pub fn wearing(&self) -> bool {
        self.items.style[self.slot] == self.id()
            && (!self.partner_selected() || self.items.forms[self.id() as usize] == self.form)
    }
    pub fn kit(&self) -> Loadout {
        self.squad.kits[self.team][0]
    }
    pub fn set_kit(&mut self, kit: Loadout) {
        self.squad.kits[self.team][0] = kit;
        self.sample = None;
        self.closeup = false;
    }

    // Show the same single attack as a correct answer. The staged squad
    // includes unsaved cosmetics, without changing the player's equipment.
    pub const TRIAL_SECONDS: f64 = 2.1;
    pub fn demonstration(&mut self, age: f64) {
        let mut squad = self.squad;
        let team = self.team;
        squad.styles[team][0] = self.display_style();
        let u = ((age - 0.25) / (Self::TRIAL_SECONDS - 0.25)).clamp(0., 1.) as f32;
        let cue = (u > 0. && u < 1.).then(|| art::Cue::Volley {
            team,
            level: 0,
            combo: squad.fusion(team),
            u,
        });
        self.arena.set(
            480,
            132,
            art::armed_scene(
                age as f32,
                &[vec![], vec![]],
                &[vec![], vec![]],
                &squad,
                cue,
            ),
        );
    }
    pub fn draw(&mut self, now: f32) {
        let accent = self.accent();
        let (shade, back) = if self.slot == 2 && self.id() > 0 {
            (accent, 2)
        } else if self.trial[1] >= 9 {
            (GEMS[self.trial[1] as usize], 1)
        } else {
            (accent, 0)
        };
        if self.tint != Some((shade, back)) {
            self.tint = Some((shade, back));
            self.stage.set(
                140,
                164,
                match back {
                    1 => garden(shade),
                    2 => sanctuary(shade),
                    _ => stage(shade),
                },
            );
        }
        if self.focus() {
            self.model
                .set(40, 40, art::companion(self.display_style()[2], now));
        } else {
            self.model.set(
                96,
                72,
                art::equipped_model(
                    self.avatar,
                    self.team,
                    self.display_style(),
                    self.kit(),
                    self.sample,
                    now,
                ),
            );
        }
    }
}

pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let mut out = 0;
    for shift in [0, 8, 16] {
        let v = (((a >> shift) & 255) * (255 - t) + ((b >> shift) & 255) * t) / 255;
        out |= v << shift;
    }
    out
}

// A hand-pixelled mountain shrine at dusk. Only regenerated on palette changes.
fn stage(accent: u32) -> Vec<u8> {
    let mut buf = vec![0; 140 * 164 * 4];
    let mut pixel = |x: i32, y: i32, c: u32| {
        if (0..140).contains(&x) && (0..164).contains(&y) {
            let i = ((140 * y + x) * 4) as usize;
            buf[i..i + 4].copy_from_slice(&(c << 8 | 255).to_be_bytes());
        }
    };
    let deep = 0x11132b;
    let mid = mix(0x29245a, accent, 80);
    let sun = mix(accent, 0xfff5cc, 151);
    let dusk = mix(0xa86176, accent, 138);
    for y in 0i32..164 {
        let sky = if y < 63 {
            mix(deep, mid, ((y / 3) * 10) as u32)
        } else if y < 106 {
            mix(mid, dusk, ((y - 63) / 2 * 12) as u32)
        } else {
            deep
        };
        for x in 0i32..140 {
            let d = (x - 70).pow(2) + (y - 73).pow(2);
            let mut c = match d {
                0..=1444 => mix(sun, accent, ((y - 35) * 2).clamp(0, 180) as u32),
                1445..=1521 => sun,
                1522..=1936 => mix(sky, accent, 97),
                1937..=2025 => mix(sky, sun, 116),
                2026..=2500 => mix(sky, accent, 39),
                _ => sky,
            };
            if y >= 129 {
                c = mix(0x222442, deep, ((y - 129).min(26) * 9) as u32)
            }
            pixel(x, y, c);
        }
    }
    for i in 0i32..85 {
        let x = (i * 37 + i * i * 11 + 3) % 138 + 1;
        let y = (i * 53 + i * i * 7 + 11) % 77 + 6;
        if (x - 70).pow(2) + (y - 73).pow(2) < 2200 || (y < 23 && (19..121).contains(&x)) {
            continue;
        }
        pixel(x, y, mix(accent, 0xffffff, 157));
        if i % 6 == 0 {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -2), (0, -1), (0, 1), (0, 2)] {
                pixel(x + dx, y + dy, accent);
            }
        }
    }
    for side in [false, true] {
        let at = |x| if side { 139 - x } else { x };
        let offset = if side { 7 } else { 0 };
        for (x, y, w) in [
            (2, 49, 19),
            (9, 51, 25),
            (30, 49, 10),
            (0, 70, 34),
            (17, 69, 24),
            (3, 67, 20),
            (24, 73, 23),
            (1, 87, 42),
        ] {
            for dx in 0..w {
                pixel(at(x + dx), y - offset, mix(mid, sun, 102));
            }
        }
        for (l, c) in [(0, mix(mid, dusk, 95)), (1, mid), (2, mix(mid, deep, 137))] {
            for x in 0..81 {
                let dx = (x * 3 + offset + l * 12) % 49;
                let ridge = 78 + l * 12 + x / 3 + (dx - 24i32).abs() / 3 + (x * 7 + 1) % 3;
                for y in ridge..119 {
                    pixel(at(x), y, if y == ridge { mix(c, sun, 50) } else { c });
                }
            }
        }
        for x in 0..27 {
            let y = 101 + (x / 4) * 2 + offset / 2;
            for j in y..123 {
                pixel(at(x), j, deep)
            }
            if x % 4 == 0 {
                for j in 0..6 {
                    pixel(at(x), y - j, deep)
                }
                pixel(at(x), y - 6, sun);
            }
            pixel(at(x), y - 4, deep);
        }
        for (x, top) in [(6, 73), (19, 87), (12, 79), (1, 88)] {
            let y = top + offset;
            for j in 0..30 {
                let half = if j < 24 { (j / 7) + (j % 7) / 2 } else { 0 };
                for dx in -half..=half {
                    pixel(at(x + dx), y + j, deep);
                }
            }
        }
    }
    for layer in (0..=11).rev() {
        for y in -9i32..=9 {
            let reach = if y.abs() <= 5 {
                59 - y.abs()
            } else {
                53 - (y.abs() - 5) * 7
            };
            for x in -reach..=reach {
                let edge = x.abs() == reach || y.abs() == 9;
                let c = match layer {
                    0 if edge => sun,
                    0 if y.abs() == 7 || x.abs() == reach - 4 => mix(mid, accent, 150),
                    0 if y.abs() <= 4 && x.abs() < 33 => mix(mid, deep, 193),
                    0 => mid,
                    1 | 7 => mix(accent, 0x75223a, 38),
                    4 if x % 11 == 0 => sun,
                    2..=6 if x % 11 == 0 => mid,
                    _ => deep,
                };
                pixel(70 + x, 113 + layer + y, c);
            }
        }
    }
    buf
}
// Constellations over a double ring of bronze, on the same stone platform.
fn sanctuary(gem: u32) -> Vec<u8> {
    let mut sky = stage(mix(0x201c36, gem, 68));
    let mut dot = |x: i32, y: i32, c: u32| {
        let i = ((140 * y + x) * 4) as usize;
        sky[i..i + 4].copy_from_slice(&(c << 8 | 255).to_be_bytes());
    };
    for x in 1..139i32 {
        for y in 20..103i32 {
            let dx = x - 70;
            let dy = y - 68;
            let d = dx * dx + dy * dy;
            if d > 2500 {
                continue;
            }
            let color = match d {
                1871..=1985 | 1593..=1640 => mix(0x221b3c, gem, 120),
                1230..=1280 => mix(0x221b3c, gem, 88),
                _ => mix(0x11142c, gem, ((2500 - d) / 22) as u32),
            };
            dot(x, y, color);
        }
    }
    for i in 0..24 {
        let a = std::f32::consts::TAU * i as f32 / 24.;
        let (x, y) = (
            70 + (a.cos() * 43.8).round() as i32,
            68 + (a.sin() * 43.8).round() as i32,
        );
        let r = if i % 3 == 0 { 2 } else { 1 };
        for j in -r..=r {
            dot(x + j, y, gem);
            dot(x, y + j, gem);
        }
        dot(x, y, 0xffedbc);
    }
    sky
}
// A separate spring garden for the fairy dresses, with a circular garden gate,
// hanging silk, flowering branches and a wooden deck reflected in the pool.
fn garden(gem: u32) -> Vec<u8> {
    let mut buf = vec![0u8; 140 * 164 * 4];
    let mut put = |x: i32, y: i32, c: u32| {
        if (0..140).contains(&x) && (0..164).contains(&y) {
            let i = ((140 * y + x) * 4) as usize;
            buf[i..i + 4].copy_from_slice(&(c << 8 | 255).to_be_bytes());
        }
    };
    let silk = mix(0xffadc2, gem, 54);
    let petal = mix(0xffbcce, gem, 46);
    let wood = 0x583452;
    for y in 0i32..164 {
        for x in 0i32..140 {
            let d = (x - 70).pow(2) + (y - 80).pow(2);
            let margin = x.min(139 - x);
            let sky = mix(0x89cce3, 0xfff0c3, (y * 3).clamp(0, 255) as u32);
            let hill = 56 + (x % 47 - 22).abs() / 2 + (x * 7 % 5) / 2;
            let wall = 70 + (x % 41 - 20).abs() / 4;
            let mut c = if y >= 128 {
                mix(0x352443, 0x21182e, ((y - 128) * 6) as u32)
            } else if y >= 109 {
                if matches!(y, 109 | 112 | 118 | 127) {
                    0x704451
                } else if (x + 13 * (y / 5)) % 32 == 0 {
                    0xba755a
                } else {
                    mix(0xecaa76, wood, ((y - 109) * 6 + x % 16) as u32)
                }
            } else if d > 63 * 63 {
                if x % 9 < 2 || y % 10 == 0 {
                    0x97595a
                } else {
                    0xffcf9b
                }
            } else if d > 56 * 56 {
                match d {
                    3600.. => 0x8a4e56,
                    3364.. => 0xffcb77,
                    _ => wood,
                }
            } else if y >= 88 {
                if (y * 7 + x / 3) % 12 == 0 {
                    0xaff4de
                } else {
                    mix(0x53b4bc, 0x2a677e, ((y - 88) * 7) as u32)
                }
            } else if y >= wall {
                if y <= wall + 2 {
                    0x48657c
                } else if y >= 85 {
                    0x438880
                } else {
                    0xfff1d4
                }
            } else if y >= hill {
                mix(0x6cb0ac, 0xc7e4bc, ((y - hill) * 7) as u32)
            } else {
                sky
            };
            if y <= 34 && d > 3969 {
                c = if y == 33 {
                    0xf7b773
                } else if y == 34 {
                    wood
                } else {
                    mix(0x36203d, 0x714258, (y * 5) as u32)
                };
            }
            if (10..111).contains(&y) {
                let w = if y < 72 {
                    30 - y * 3 / 8
                } else {
                    4 + (y - 72) / 5
                };
                if margin < w {
                    let fold = margin * 22 / w.max(1);
                    c = if y == 71 || y == 73 || margin == w - 1 {
                        0xffd684
                    } else if y == 72 {
                        0xbe653e
                    } else if fold % 7 < 2 {
                        mix(silk, wood, 82)
                    } else if fold % 7 == 3 {
                        mix(silk, 0xfff4d4, 155)
                    } else {
                        silk
                    };
                }
            }
            put(x, y, c);
        }
    }
    for rev in [false, true] {
        let at = |x| if rev { 139 - x } else { x };
        let d = i32::from(rev) * 3;
        for i in 0..50i32 {
            let x = 14 + i;
            let y = 53 + d - i / 3;
            for j in 0..4 {
                put(at(x), y + j, if j < 2 { wood } else { 0x975464 });
            }
            if i < 32 {
                put(at(x), y + 10 - i / 2, wood);
            }
        }
        for i in 0..62i32 {
            let x = 17 + i * 29 % 44;
            let y = 41 + d - (x - 17) / 6 + i * 11 % 14;
            let r = 2 + i % 5;
            let blossom = [0xd37398, 0xfa9ab0, petal, 0xffd6dc, 0xfff1ce][i as usize % 5];
            for dx in -r..=r {
                for dy in -r..=r {
                    if dx * dx + dy * dy <= r * r {
                        put(
                            at(x + dx),
                            y + dy,
                            if dy < -1 {
                                mix(blossom, 0xfff9ed, 80)
                            } else {
                                blossom
                            },
                        );
                    }
                }
            }
        }
        for i in 0..58 {
            let x = 17 + (i * 19) % 47;
            let y = 50 + (i * 23 + d) % 78;
            let c = if i % 3 == 0 { 0xfff3ce } else { petal };
            put(at(x), y, c);
            put(at(x + 1), y, c);
            put(at(x), y + 1, c);
        }
        for x in 0..25 {
            let top = 96 + (x / 5);
            for y in top..109 {
                put(at(7 + x), y, wood);
            }
            for y in top + 2..109 {
                if x % 8 > 1 {
                    put(at(7 + x), y, 0xb76855);
                }
            }
            if x % 8 == 0 {
                for y in top - 6..top {
                    put(at(7 + x), y, 0xffdc95);
                    put(at(8 + x), y, wood);
                }
                put(at(7 + x), top - 7, 0xffe7bc);
            }
        }
    }
    for y in -6i32..=6 {
        for x in -47i32..=47 {
            if x * x + 58 * y * y <= 2260 {
                put(
                    70 + x,
                    114 + y,
                    if x * x + 58 * y * y > 1860 {
                        0xffdf9d
                    } else if x * x + 95 * y * y < 750 {
                        0x724155
                    } else {
                        0xab5463
                    },
                );
            }
        }
    }
    buf
}
