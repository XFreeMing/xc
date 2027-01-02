use super::*;
use crate::app::{Armory, Filter, GRID};
use crate::armory::{
    self as gear, COLORS, COMBOS, ELEMENTS, FAMILIES, REQUIRED, ROLES, TIERS, TINT, weapon,
};
use crate::wardrobe::mix;

#[path = "careers.rs"]
mod careers;

const BACK: u32 = 0x121326;
const PANEL: u32 = 0x24263f;
const EDGE: u32 = 0x535373;
const MUTED: u32 = 0xc2c4df;
const AMBER: u32 = 0xffca69;

fn collection(filter: Filter) -> &'static str {
    match filter {
        Filter::Family(i) => FAMILIES[i],
        Filter::All | Filter::Types => "全部",
    }
}

impl Layout {
    // Show the same complete battlefield in the gallery, armory and large trial.
    // The application can be taller than 16:9, so the slot can have extra height.
    fn trial_scene(&mut self, r: Rect, scene: &Pixels) {
        let [x, y, w, h] = self.bounds(r);
        let fit = (w / 480.).min(h / 132.) * self.dpi;
        let scale = if fit.floor() >= fit * 0.95 {
            fit.floor()
        } else {
            fit
        };
        let (width, height) = (
            self.snap(480. * scale / self.dpi),
            self.snap(132. * scale / self.dpi),
        );
        self.block(r, BACK, 0);
        self.put(
            el().absolute(
                self.snap(x + (w - width) * 0.5),
                self.snap(y + (h - height) * 0.5),
            )
            .size(width, height)
            .pixels_fit(scene, SurfaceFit::Fit)
            .image_filter(if scale < 1. {
                ImageFilter::Linear
            } else {
                ImageFilter::Nearest
            }),
        );
    }

    pub(super) fn loadout_title(&mut self, s: &State, title: &str, subtitle: &str) {
        self.book([44, 5, 394, 62], title, 46, INK);
        self.txt([44, 67, 394, 35], subtitle, 22, DIM);
        self.block([48, 114, 1504, 2], BORDER, 0);

        let w = weapon(s.loadout.weapon);
        let r = [520, 12, 665, 86];
        self.block([520, 17, 665, 86], 0x976036, 11);
        self.panel(r, NAV, BORDER, 11);
        self.sprite(
            [540, 15, 80, 80],
            &s.gear_icon(s.loadout.weapon, s.loadout.tier),
            0,
        );
        self.txt([627, 14, 263, 34], ROLES[s.loadout.role as usize], 22, GOLD);
        self.txt([627, 48, 263, 44], w.name, 30, COLORS[s.loadout.tier]);
        self.block([908, 26, 2, 58], BORDER, 0);
        self.book([927, 12, 225, 86], "角色与武器", 34, GOLD);
        for i in -2i32..=2 {
            self.block([1160 - i.abs() * 5, 53 + i * 6, 7, 6], GOLD, 0);
        }
        self.hit(r, &format!("进入武器库，当前武器为{}", w.name), OpenArmory);
    }

    fn arsenal_progress(&mut self, s: &State, a: &Armory) {
        self.block([0, 0, 1600, 101], NAV, 0);
        self.block([0, 99, 1600, 3], 0xa67746, 0);
        self.book([36, 6, 180, 83], "武器库", 52, GOLD);
        self.block([241, 21, 2, 57], EDGE, 0);
        if a.recipe.is_some() {
            self.txt([263, 10, 363, 76], "合体图鉴 · 试招中", 28, MUTED);
        } else {
            self.gallery_entry(s, a);
        }
        let owner = s.members.iter().find(|p| Some(p.id) == s.editing);
        let tier = a.selected.tier;
        self.block([946, 18, 2, 64], EDGE, 0);
        if let Some(p) = owner {
            let r = [646, 12, 280, 75];
            self.panel(r, SELECT, AMBER, 10);
            self.txt([649, 14, 274, 39], "我的成神之路  ›", 27, GOLD);
            let detail = if s.public {
                format!("{}  ·  {}  ·  {} 点", p.name, TIERS[tier], p.effort)
            } else {
                format!("{}的成长纪念", p.name)
            };
            self.txt([649, 51, 274, 32], detail, 20, WHITE);
            self.hit(r, "查看我的成神之路", OpenJourney);
        } else {
            self.txt(
                [647, 8, 280, 80],
                format!("{} 件武器任选", gear::WEAPONS.len()),
                27,
                WHITE,
            );
        }
        if let Some(p) = owner.filter(|_| s.public) {
            let (target, hint) = match REQUIRED.get(tier + 1) {
                Some(&target) => (
                    target,
                    format!(
                        "再积累 {} 点，武器进阶「{}」",
                        target - p.effort,
                        TIERS[tier + 1]
                    ),
                ),
                None => (REQUIRED[tier], "这件神器，是你亲手创造的".to_owned()),
            };
            self.txt([971, 4, 580, 40], hint, 25, GOLD);
            self.block([988, 50, 546, 8], BACK, 3);
            let filled = 546 * p.effort.min(target) / target;
            if filled > 0 {
                self.block([988, 50, filled as i32, 8], AMBER, 3);
            }
            let attempts = p.effort - p.correct;
            self.txt(
                [969, 61, 586, 35],
                if attempts == 0 {
                    "作答 +1　答对再 +1　换武器保留成长".to_owned()
                } else {
                    format!(
                        "作答 {attempts} 次 + 答对 {} 次　·　换武器保留成长",
                        p.correct
                    )
                },
                21,
                MUTED,
            );
        } else {
            self.txt(
                [968, 5, 595, 50],
                "每一件武器都能在你手中成为神器",
                27,
                GOLD,
            );
            self.txt(
                [968, 51, 595, 39],
                if owner.is_none() {
                    "建档后记录成长　作答 +1　答对再 +1"
                } else {
                    "作答 +1　答对再 +1　换武器保留成长"
                },
                21,
                MUTED,
            );
        }
    }

    fn weapon_grid(&mut self, s: &State, a: &Armory) {
        let role = a.selected.role as usize;
        let first = role / 6 * 6;
        let (left, step) = {
            let prev = (first + ROLES.len() - 1) % ROLES.len();
            let next = if first + 6 < ROLES.len() {
                first + 6
            } else {
                0
            };
            self.button([38, 118, 48, 94], "‹", 37, SELECT, ChooseRole(prev as u8));
            self.button([878, 118, 48, 94], "›", 37, SELECT, ChooseRole(next as u8));
            (96, 130)
        };
        for (i, &name) in ROLES.iter().enumerate().skip(first).take(6) {
            let x = left + (i - first) as i32 * step;
            let on = i == role;
            let w = step - 6;
            let r = [x, 118, w, 98];
            let element = gear::role_element(i as u8);
            let tint = TINT[element];
            self.panel(
                r,
                if on { mix(tint, WHITE, 78) } else { PANEL },
                if on { WHITE } else { EDGE },
                9,
            );
            self.sprite([x + w / 2 - 53, 121, 60, 60], &s.role_icon(i as u8), 0);
            self.txt(
                [x + w / 2 + 5, 122, 54, 52],
                format!("{}系", ELEMENTS[element]),
                22,
                if on { INK } else { tint },
            );
            self.txt([x, 177, w, 34], name, 24, if on { INK } else { WHITE });
            self.hit(r, name, ChooseRole(i as u8));
        }
        self.txt([38, 226, 136, 40], "成长预览", 25, GOLD);
        self.txt([38, 264, 136, 32], "点选试招", 19, MUTED);
        for (i, &name) in TIERS.iter().enumerate() {
            let x = 182 + i as i32 * 126;
            let r = [x, 228, 114, 69];
            let active = a.trial_tier == i;
            let ink = if active { INK } else { COLORS[i] };
            self.panel(r, if active { COLORS[i] } else { PANEL }, COLORS[i], 8);
            self.txt([x, 228, 114, 37], name, 26, ink);
            self.txt(
                [x, 263, 114, 29],
                format!("{} 点", REQUIRED[i]),
                19,
                if active { INK } else { MUTED },
            );
            self.hit(r, &format!("预览{name}阶段"), TryMastery(i));
        }

        let types = [38, 311, 205, 56];
        self.panel(types, SELECT, AMBER, 7);
        self.txt(types, "按类型查找", 25, GOLD);
        self.hit(types, "查看全部武器类型", Browse(Filter::Types));
        if a.filter == Filter::Types {
            self.txt(
                [254, 311, 672, 56],
                "点选喜欢的类型，右下角可看全部武器",
                25,
                MUTED,
            );
            for (i, &name) in FAMILIES.iter().enumerate() {
                let filter = Filter::Family(i);
                let items = filter.items();
                let x = 38 + (i % 5) as i32 * 180;
                let y = 383 + (i / 5) as i32 * 166;
                let r = [x, y, 168, 154];
                self.panel(r, PANEL, EDGE, 9);
                self.sprite(
                    [x + 32, y + 2, 104, 104],
                    &s.coated_gear_icon(items[0], a.trial_tier, a.finish),
                    0,
                );
                self.txt(
                    [x, y + 104, 168, 44],
                    format!("{name} · {}", items.len()),
                    25,
                    WHITE,
                );
                self.hit(r, name, Browse(filter));
            }
            let (x, y) = (758, 715);
            let r = [x, y, 168, 154];
            self.panel(r, SELECT, AMBER, 9);
            for (offset, id) in [(4, 106), (88, 143), (45, 36)] {
                self.sprite(
                    [x + offset, y + 11, 77, 87],
                    &s.coated_gear_icon(id, a.trial_tier, a.finish),
                    0,
                );
            }
            self.txt(
                [x, y + 104, 168, 44],
                format!("全部 · {}", gear::WEAPONS.len()),
                25,
                GOLD,
            );
            self.hit(r, "浏览全部武器", Browse(Filter::All));
            return;
        }
        let items = a.filter.items();
        let pages = items.len().div_ceil(GRID);
        let label = collection(a.filter);
        self.txt(
            [247, 311, 300, 56],
            format!("{label}图鉴 · {} 件", items.len()),
            26,
            WHITE,
        );
        if pages > 1 {
            self.txt(
                [677, 311, 116, 56],
                format!("{} / {pages}", a.page + 1),
                25,
                GOLD,
            );
            for (x, name, n) in [
                (544, "上一页", (a.page + pages - 1) % pages),
                (796, "下一页", (a.page + 1) % pages),
            ] {
                self.button([x, 311, 130, 56], name, 24, SELECT, ArmPage(n));
            }
        } else {
            self.txt([562, 311, 364, 56], "点武器可预览攻击", 24, MUTED);
        }
        let slice = &items[a.page * GRID..items.len().min((a.page + 1) * GRID)];
        let (cols, step, rows) = match slice.len() {
            0..=6 => (3, 300, 2),
            7..=8 => (4, 225, 2),
            9..=10 => (5, 180, 2),
            11..=12 => (6, 150, 2),
            _ => (6, 150, 3),
        };
        let (w, h) = (step - 12, 498 / rows - 12);
        let icon = if rows == 3 { 92 } else { (w - 10).min(141) };
        for (slot, &id) in slice.iter().enumerate() {
            let item = weapon(id);
            let tint = item.color;
            let x = 38 + slot as i32 % cols * step;
            let y = 383 + slot as i32 / cols * (h + 12);
            let r = [x, y, w, h];
            let active = id == a.selected.weapon;
            if active {
                self.block([x - 4, y - 4, w + 8, h + 8], AMBER, 10);
            }
            let bg = mix(BACK, tint, if active { 58 } else { 21 });
            self.panel(r, bg, if active { GOLD } else { mix(PANEL, tint, 110) }, 8);
            self.sprite(
                [x + (w - icon) / 2, y + 2, icon, icon],
                &s.coated_gear_icon(id, a.trial_tier, a.finish),
                0,
            );
            self.txt(
                [x + 3, y + icon - 3, w - 6, 34],
                item.name,
                if w > 170 { 29 } else { 24 },
                WHITE,
            );
            if rows == 2 {
                self.txt([x + 3, y + h - 63, w - 6, 31], item.move_name, 22, tint);
            }
            self.txt(
                [x + 3, y + h - 34, w - 6, 29],
                format!(
                    "{} · {}",
                    FAMILIES[item.pattern.family()],
                    ELEMENTS[item.element]
                ),
                19,
                mix(item.color, WHITE, 68),
            );
            if id == s.loadout.weapon {
                self.block([x + 3, y + 4, 48, 25], GREEN, 4);
                self.txt([x + 3, y + 4, 48, 25], "当前", 17, WHITE);
            }
            self.hit(r, &format!("预览{}", item.name), TryWeapon(id));
        }
    }

    fn recipes(&mut self, a: &Armory) {
        self.book([35, 114, 260, 68], "合体图鉴", 43, GOLD);
        self.txt(
            [300, 121, 620, 56],
            "试换基础元素技 · 金框为当前阵容",
            26,
            MUTED,
        );
        let current = a.current_combo();
        for (i, &combo) in COMBOS.iter().enumerate() {
            let x = 38 + (i % 3) as i32 * 300;
            let y = 194 + (i / 3) as i32 * 87;
            let r = [x, y, 287, 76];
            let [first, second] = combo.elements;
            let active = i == a.combo;
            let primary = TINT[first];
            let secondary = TINT[second];
            if i == current {
                self.block([x - 4, y - 4, 295, 84], GOLD, 10);
            }
            self.panel(
                r,
                if active {
                    mix(primary, WHITE, 85)
                } else {
                    PANEL
                },
                if active { WHITE } else { EDGE },
                7,
            );
            self.block([x + 13, y + 16, 9, 22], primary, 1);
            self.block([x + 13, y + 38, 9, 22], secondary, 1);
            self.txt(
                [x + 30, y + 3, 246, 38],
                combo.name,
                27,
                if active { INK } else { WHITE },
            );
            self.txt(
                [x + 30, y + 42, 246, 30],
                combo.label(),
                21,
                if active {
                    INK
                } else {
                    mix(secondary, WHITE, 98)
                },
            );
            self.hit(r, combo.name, Recipe(Some(i)));
        }
        for (i, n) in a.elements().into_iter().enumerate() {
            let x = 38 + 150 * i as i32;
            self.txt(
                [x, 802, 138, 37],
                format!("{} × {n}", ELEMENTS[i]),
                23,
                if n > 0 { TINT[i] } else { MUTED },
            );
        }
        self.txt(
            [38, 843, 886, 39],
            "角色、武器与伙伴中最多的两系决定基础招式，角色搭配与武器决定变化",
            23,
            MUTED,
        );
    }

    fn strike_buttons(&mut self, a: &Armory, [x, y, w, h]: Rect, levels: &[u16]) {
        let tint = COLORS[a.trial_tier];
        let step = (w + 8) / levels.len() as i32;
        for (i, &level) in levels.iter().enumerate() {
            let r = [x + step * i as i32, y, step - 8, h];
            let name = match level {
                0 if a.large => "角色专属技 ＋ 武器普攻".to_owned(),
                0 => "专属".to_owned(),
                2 if a.large => "二连追击".to_owned(),
                3 if a.large => "三连合体".to_owned(),
                5 if a.large => "五连终极".to_owned(),
                _ => format!("{level} 连"),
            };
            let size = if a.large { 27 } else { 22 };
            if a.recipe.is_some() && level < 3 {
                self.panel(r, BACK, EDGE, 8);
                self.txt(r, name, size, EDGE);
                continue;
            }
            let active = a.fall.is_none() && a.preview == level;
            self.panel(
                r,
                if active { tint } else { PANEL },
                if active { WHITE } else { EDGE },
                8,
            );
            self.txt(r, &name, size, if active { INK } else { WHITE });
            self.hit(r, &format!("试招{name}"), TestStrike(level));
        }
    }

    fn trial(&mut self, s: &State, a: &Armory) {
        let item = weapon(a.trial_weapon());
        let tint = COLORS[a.trial_tier];
        let role = a.selected.role as usize;
        let (title, detail) = if let Some(i) = a.fall {
            (crate::art::FALL_NAMES[i].to_owned(), "倒地演示".to_owned())
        } else if a.preview >= 2 {
            let move_set = a.choreography();
            let title = if a.preview == 2 {
                format!("2 连 · {}", move_set.title())
            } else {
                format!(
                    "{} 连 {} · {}",
                    a.preview,
                    gear::strike_name(a.preview),
                    move_set.title()
                )
            };
            (title, move_set.description())
        } else {
            let hero = gear::career(a.selected.role);
            (
                format!("{} · {} ＋ {}", hero.name, hero.skill, item.move_name),
                hero.effect.to_owned(),
            )
        };
        self.book([45, 15, 243, 84], "试招场", 48, GOLD);
        self.sprite(
            [297, 10, 94, 94],
            &s.coated_gear_icon(a.trial_weapon(), a.trial_tier, a.finish),
            0,
        );
        self.txt(
            [400, 7, 810, 55],
            format!("{} · {} · {title}", mastery_label(a), item.name),
            34,
            tint,
        );
        self.txt([400, 62, 810, 44], detail, 24, MUTED);
        self.button(
            [1240, 24, 314, 68],
            "收起试招场",
            29,
            SELECT,
            ExpandTrial(false),
        );
        self.block([48, 119, 1504, 419], tint, 0);
        self.trial_scene([51, 122, 1498, 413], &a.arena);
        self.txt([47, 548, 188, 60], "基础试招", 28, GOLD);
        self.strike_buttons(a, [243, 548, 1306, 60], &[0, 2, 3, 5]);
        self.txt([47, 618, 188, 60], "高阶大招", 28, GOLD);
        self.strike_buttons(a, [243, 618, 1306, 60], &gear::MILESTONES[3..]);
        self.txt([47, 688, 188, 60], "倒地演示", 28, GOLD);
        for (i, &name) in crate::art::FALL_NAMES.iter().enumerate() {
            let r = [243 + i as i32 * 219, 688, 211, 60];
            let active = a.fall == Some(i);
            self.panel(
                r,
                if active { AMBER } else { PANEL },
                if active { GOLD } else { EDGE },
                8,
            );
            self.txt(r, name, 27, if active { INK } else { WHITE });
            self.hit(r, name, TryFall(i));
        }
        let (index, total) = a.sample_position();
        let book = a.recipe.is_some();
        let position = if book {
            self.txt(
                [47, 754, 494, 85],
                format!("{} · 元素技图鉴", ROLES[role]),
                30,
                GOLD,
            );
            format!("基础招式　{} / {total}", index + 1)
        } else if a.exploring() {
            let hero = gear::career(a.selected.role);
            self.sprite([46, 757, 76, 76], &s.role_icon(a.selected.role), 0);
            self.txt(
                [132, 758, 419, 72],
                format!("{} · {}", hero.name, hero.job),
                26,
                WHITE,
            );
            format!("角色图鉴　{} / {total}", index + 1)
        } else {
            let prev = (role + ROLES.len() - 1) % ROLES.len();
            let next = (role + 1) % ROLES.len();
            self.button(
                [47, 758, 121, 72],
                "上个角色",
                24,
                SELECT,
                ChooseRole(prev as u8),
            );
            self.sprite([180, 761, 66, 66], &s.role_icon(a.selected.role), 0);
            self.txt([246, 758, 162, 72], ROLES[role], 30, GOLD);
            self.button(
                [420, 758, 121, 72],
                "下个角色",
                24,
                SELECT,
                ChooseRole(next as u8),
            );
            format!("{}武器　{} / {total}", collection(a.filter), index + 1)
        };
        self.button(
            [573, 758, 306, 72],
            if book {
                "上一招"
            } else if a.exploring() {
                "上一位"
            } else {
                "上一件"
            },
            29,
            SELECT,
            PrevSample,
        );
        self.button([903, 758, 306, 72], "随机试招", 29, SELECT, RandomSample);
        self.button(
            [1233, 758, 316, 72],
            if book {
                "下一招"
            } else if a.exploring() {
                "下一位"
            } else {
                "下一件"
            },
            29,
            SELECT,
            NextSample,
        );
        let hint = if s.quiet {
            "教师台已关闭动效，试招场显示静态画面"
        } else {
            "点招式可重播 · 试招不计分，收起后确认才会换装"
        };
        self.txt(
            [50, 843, 1500, 48],
            format!("{position}　　{hint}"),
            24,
            MUTED,
        );
    }

    pub(super) fn armory(&mut self, s: &State) {
        let Some(a) = &s.armory else { return };
        self.block([0, 0, 1600, 900], BACK, 0);
        if a.large {
            self.trial(s, a);
            return;
        }
        if a.exploring() {
            self.careers(s, a);
            return;
        }
        self.arsenal_progress(s, a);
        if a.recipe.is_some() {
            self.recipes(a);
        } else {
            self.weapon_grid(s, a);
        }

        let w = weapon(a.selected.weapon);
        let tint = COLORS[a.trial_tier];
        let accent = mix(w.color, WHITE, 55);
        self.panel([949, 112, 621, 214], PANEL, tint, 9);
        self.block([966, 123, 132, 132], mix(BACK, tint, 35), 8);
        self.sprite(
            [964, 121, 136, 136],
            &s.coated_gear_icon(a.selected.weapon, a.trial_tier, a.finish),
            0,
        );
        self.txt(
            [1114, 118, 440, 38],
            format!(
                "{}  ·  {}  ·  {}系",
                mastery_label(a),
                FAMILIES[w.pattern.family()],
                ELEMENTS[w.element]
            ),
            24,
            tint,
        );
        self.book([1114, 152, 440, 58], w.name, 44, WHITE);
        self.txt(
            [1114, 210, 440, 38],
            format!("招式   {}", w.move_name),
            25,
            accent,
        );
        let move_set = a.choreography();
        if a.preview >= 2 {
            self.lines([966, 260, 586, 56], &move_set.description(), 22, WHITE);
        } else {
            self.lines([966, 260, 586, 56], w.description, 22, WHITE);
        }

        let finish_owned = a.owned_finishes[a.finish as usize];
        self.txt(
            [949, 333, 128, 25],
            if finish_owned { "涂装" } else { "试穿涂装" },
            19,
            GOLD,
        );
        self.txt(
            [949, 357, 128, 25],
            crate::wardrobe::NAMES[0][a.finish as usize],
            19,
            crate::wardrobe::gem(0, a.finish),
        );
        for id in 0..=8u8 {
            let x = 1082 + id as i32 * 54;
            let r = [x, 334, 50, 48];
            let active = a.finish == id;
            let owned = a.owned_finishes[id as usize];
            let gem = crate::wardrobe::gem(0, id);
            if active {
                self.block([x - 2, 332, 54, 52], GOLD, 8);
            }
            self.panel(
                r,
                mix(BACK, gem, if active { 56 } else { 18 }),
                if active {
                    WHITE
                } else if owned {
                    mix(EDGE, gem, 110)
                } else {
                    EDGE
                },
                7,
            );
            self.sprite(
                [x + 4, 337, 42, 42],
                &s.coated_gear_icon(a.selected.weapon, a.trial_tier, id),
                0,
            );
            if owned && id > 0 {
                self.block([x + 41, 337, 6, 6], 0x7ae7bb, 3);
            }
            self.hit(
                r,
                &format!("预览涂装{}", crate::wardrobe::NAMES[0][id as usize]),
                TryFinish(id),
            );
        }

        self.block([949, 393, 621, 178], tint, 0);
        self.trial_scene([952, 396, 615, 172], &a.arena);
        self.panel([1480, 397, 86, 35], NAV, tint, 6);
        self.txt([1480, 397, 86, 35], "放大", 22, WHITE);
        self.hit([949, 393, 621, 178], "放大试招场", ExpandTrial(true));
        self.txt(
            [950, 577, 618, 47],
            if a.preview == 0 {
                let hero = gear::career(a.selected.role);
                format!("{}  ·  专属技  {}", hero.name, hero.skill)
            } else {
                format!(
                    "{}  ·  {}  ·  {}",
                    if a.recipe.is_some() {
                        "图鉴试招"
                    } else {
                        ROLES[a.selected.role as usize]
                    },
                    COMBOS[a.combo].label(),
                    move_set.title()
                )
            },
            27,
            GOLD,
        );
        // Keep a higher milestone selected when collapsing the full trial.
        let levels = [0, 2, 3, 5, 8, 13, 21, a.preview.max(34)];
        let start = if a.recipe.is_some() { 2 } else { 0 };
        self.strike_buttons(a, [950, 631, 620, 64], &levels[start..]);
        if a.recipe.is_some() {
            self.txt(
                [949, 704, 621, 53],
                format!(
                    "试招阵容 · {}　试招不会改变装备",
                    COMBOS[a.current_combo()].name
                ),
                24,
                GOLD,
            );
            self.button([949, 776, 621, 86], "返回武器库", 31, SELECT, Recipe(None));
            return;
        }
        self.button(
            [950, 709, 618, 54],
            format!("合体图鉴　·　{} 种基础元素技", COMBOS.len()),
            25,
            SELECT,
            Recipe(Some(a.combo)),
        );

        self.button(
            [949, 776, 212, 86],
            if a.origin == Screen::Wardrobe {
                "返回装扮"
            } else {
                "取消"
            },
            31,
            SELECT,
            LeaveArmory(false),
        );
        let confirm = [1180, 776, 390, 86];
        let action = if a.trial_tier != a.selected.tier {
            format!("按「{}」装备", TIERS[a.selected.tier])
        } else if matches!(a.origin, Screen::Players | Screen::Play | Screen::Wardrobe) {
            "确认装备".to_owned()
        } else {
            "确认选择".to_owned()
        };
        self.block([1180, 781, 390, 86], 0xa76532, 10);
        self.panel(confirm, AMBER, GOLD, 10);
        self.txt(confirm, &action, 33, INK);
        self.hit(confirm, &action, LeaveArmory(true));
    }
}

fn mastery_label(a: &Armory) -> String {
    let name = TIERS[a.trial_tier];
    if a.trial_tier == a.selected.tier {
        name.to_owned()
    } else {
        format!("预览{name}")
    }
}
