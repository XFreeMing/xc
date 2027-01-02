//! Interest groups have their own order; the quick picker and saved profiles use stable IDs.
use super::*;
use crate::app::Motion;

impl Layout {
    // The preview and the cards share a fixed floor. Only the transparent
    // margins of the motion canvas may run outside the preview panel.
    fn career_actor(&mut self, r: Rect, frame: &Pixels, tint: u32) {
        let [x, y, w, h] = self.bounds(r);
        // The 112 × 88 camera's boots are at (46, 80). Leave room for
        // raised weapons, flying fabric and the full jump.
        let fit = (w / 112.).min(h / 88.) * self.dpi;
        let whole = ((w / 96.).min(h / 76.) * self.dpi).floor();
        let scale = if whole >= fit * 0.9 { whole } else { fit } / self.dpi;
        let left = self.snap(w * 0.5 - 56. * scale);
        let top = self.snap(h * 0.5 - 46. * scale);
        let floor = self.snap(top + 80. * scale);
        self.put(
            el().absolute(x, y)
                .size(w, h)
                .clip_rounded(self.snap(10. * self.k))
                .fill(color(mix(BACK, tint, 26)))
                .child(
                    el().absolute(self.snap(left + 23. * scale), floor)
                        .size(self.snap(50. * scale), self.thickness(5.))
                        .fill(color(mix(BACK, tint, 108)))
                        .radius(self.thickness(2.)),
                )
                .child(
                    el().absolute(left, top)
                        .size(self.snap(112. * scale), self.snap(88. * scale))
                        .pixels_fit(frame, SurfaceFit::Fit)
                        .image_filter(ImageFilter::Nearest),
                ),
        );
    }

    fn career_card(&mut self, x: i32, y: i32, figure: &Pixels, tint: u32) {
        let [left, _, w, h] = self.sprite_bounds([x + 16, y, 189, 168], figure.size());
        let [_, floor, _, _] = self.bounds([x, y + 158, 0, 0]);
        self.block([x + 61, y + 157, 99, 5], mix(BACK, tint, 92), 3);
        self.put(
            el().absolute(left, self.snap(floor - h * 62. / 64.))
                .size(w, h)
                .pixels_fit(figure, SurfaceFit::Fit)
                .image_filter(ImageFilter::Nearest),
        );
    }

    pub(super) fn gallery_entry(&mut self, s: &State, a: &Armory) {
        let r = [263, 12, 363, 75];
        let hero = gear::career(a.selected.role);
        let tint = TINT[hero.element];
        self.block([263, 16, 363, 75], 0x916334, 10);
        self.panel(r, SELECT, AMBER, 10);
        self.sprite([274, 16, 66, 66], &s.role_icon(a.selected.role), 0);
        self.book([345, 12, 162, 74], "角色图鉴", 36, GOLD);
        self.txt(
            [508, 13, 107, 73],
            format!("{} 位 ›", ROLES.len()),
            25,
            mix(tint, WHITE, 135),
        );
        self.hit(r, "打开角色图鉴，按兴趣选主将", OpenRoles);
    }

    pub(super) fn careers(&mut self, s: &State, a: &Armory) {
        if let Some(i) = a.story {
            self.story_picker(s, i);
            return;
        }
        let hero = gear::career(a.selected.role);
        let accent = TINT[hero.element];
        self.block([0, 0, 1600, 94], NAV, 0);
        self.block([0, 94, 1600, 2], 0x936a42, 0);
        self.book([31, 5, 238, 81], "角色图鉴", 49, GOLD);
        self.block([288, 23, 2, 49], EDGE, 0);
        if a.motion.is_some() {
            self.button([311, 15, 202, 61], "返回战场", 26, SELECT, ViewMotion(None));
        } else {
            self.button(
                [311, 15, 202, 61],
                "动作预览",
                26,
                SELECT,
                ViewMotion(Some(Motion::Idle)),
            );
        }
        let line = a.story_choice.map_or_else(
            || format!("「{}」", hero.motto),
            |choice| format!("你选择了「{choice}」"),
        );
        self.txt([524, 5, 478, 82], line, 23, WHITE);
        let story = [1021, 15, 269, 61];
        self.panel(story, 0x393254, 0xbc9bff, 10);
        self.txt(story, "故事选角  ›", 28, 0xe2cdff);
        self.hit(
            story,
            "先选故事里的行动，再揭晓角色",
            ReadStory(Some(a.last_story)),
        );
        self.button(
            [1314, 15, 250, 61],
            "取消选角",
            26,
            SELECT,
            CloseRoles(false),
        );

        // Keep the selected role visible if a group grows past one page.
        let group = || gear::group_roles(hero.group);
        let page = group().position(|id| id == a.selected.role).unwrap_or(0) / 6;
        let pages = group().count().div_ceil(6);
        for (i, &name) in gear::INTERESTS.iter().enumerate() {
            let x = 36 + i as i32 * 193;
            let r = [x, 115, 177, 60];
            let on = hero.group == i;
            self.panel(
                r,
                if on { AMBER } else { PANEL },
                if on { GOLD } else { EDGE },
                9,
            );
            if on && pages > 1 {
                self.txt(r, format!("{name}  {}/{} ›", page + 1, pages), 21, INK);
            } else {
                self.txt(r, name, 26, if on { INK } else { WHITE });
            }
            let first = if on && pages > 1 {
                group().nth(((page + 1) % pages) * 6).unwrap()
            } else if on {
                a.selected.role
            } else {
                gear::group_roles(i).next().unwrap()
            };
            self.hit(r, name, ChooseRole(first));
        }

        for (i, id) in group().skip(page * 6).take(6).enumerate() {
            let person = gear::career(id);
            let x = 36 + (i % 3) as i32 * 237;
            let y = 199 + (i / 3) as i32 * 303;
            let r = [x, y, 221, 284];
            let selected = a.selected.role == id;
            let tint = TINT[person.element];
            let light = mix(tint, WHITE, 112);
            let edge = if selected { GOLD } else { mix(EDGE, tint, 86) };
            if selected {
                self.block([x - 4, y - 4, 229, 292], AMBER, 13);
            }
            self.panel(r, mix(BACK, tint, if selected { 64 } else { 26 }), edge, 10);
            self.txt(
                [x + 6, y + 6, 52, 32],
                format!("{}系", ELEMENTS[person.element]),
                19,
                light,
            );
            if id == s.loadout.role {
                self.block([x + 151, y + 9, 60, 27], GREEN, 5);
                self.txt([x + 151, y + 8, 60, 29], "当前", 17, WHITE);
            }
            self.career_card(x, y, &s.figure(id), tint);
            self.book(
                [x + 3, y + 157, 215, 45],
                person.name,
                32,
                if selected { GOLD } else { WHITE },
            );
            self.txt([x + 5, y + 200, 211, 32], person.job, 20, MUTED);
            self.block([x + 16, y + 237, 189, 1], edge, 0);
            self.txt([x + 5, y + 240, 211, 39], person.skill, 22, light);
            self.hit(
                r,
                &format!("{}，{}，试放{}", person.name, person.job, person.skill),
                ChooseRole(id),
            );
        }

        let light = mix(accent, WHITE, 125);
        self.panel(
            [756, 196, 808, 353],
            mix(PANEL, accent, 20),
            mix(EDGE, accent, 140),
            11,
        );
        if let Some(mode) = a.motion {
            let script = crate::art::movement(a.selected.role);
            self.career_actor([762, 203, 428, 339], &a.arena, accent);
            self.book([1196, 215, 350, 60], hero.name, 39, WHITE);
            for (i, (kind, title, name)) in [
                (
                    Motion::Stance,
                    "站姿",
                    gear::outfit(a.selected.role).costume,
                ),
                (Motion::Idle, "待机", script.idle),
                (Motion::Strike, "出招", script.attack),
            ]
            .into_iter()
            .enumerate()
            {
                let r = [1202, 286 + i as i32 * 73, 339, 62];
                let active = mode == kind;
                self.panel(
                    r,
                    if active { AMBER } else { PANEL },
                    if active { GOLD } else { EDGE },
                    9,
                );
                self.txt(
                    [1205, r[1], 96, 62],
                    title,
                    23,
                    if active { INK } else { light },
                );
                self.txt(
                    [1300, r[1], 224, 62],
                    name,
                    26,
                    if active { INK } else { WHITE },
                );
                self.hit(r, title, ViewMotion(Some(kind)));
            }
            self.txt(
                [1198, 501, 348, 38],
                if s.quiet {
                    "动效已关 · 关键姿势"
                } else {
                    "切换角色可对比同一动作"
                },
                19,
                MUTED,
            );
        } else {
            self.book([764, 203, 239, 56], hero.name, 37, WHITE);
            let set = gear::outfit(a.selected.role);
            self.block([1016, 211, 2, 38], mix(EDGE, accent, 96), 0);
            self.txt([1030, 199, 195, 60], set.costume, 24, light);
            self.sprite(
                [1235, 201, 57, 57],
                &s.coated_gear_icon(a.trial_weapon(), a.trial_tier, a.finish),
                0,
            );
            self.txt([1295, 199, 240, 60], set.name, 25, GOLD);
            self.trial_scene([759, 265, 802, 221], &a.arena);
            self.panel([1467, 275, 82, 39], NAV, accent, 6);
            self.txt([1467, 275, 82, 39], "放大", 22, WHITE);
            self.hit([759, 265, 802, 221], "放大试招场", ExpandTrial(true));
            self.book([767, 488, 203, 57], hero.skill, 33, GOLD);
            self.block([977, 501, 2, 31], EDGE, 0);
            self.txt([988, 489, 565, 56], hero.effect, 24, WHITE);
        }
        self.panel([756, 565, 808, 221], PANEL, EDGE, 10);
        self.block([781, 586, 6, 29], accent, 2);
        self.txt([796, 576, 264, 47], hero.job, 28, light);
        self.txt(
            [1062, 576, 482, 47],
            format!("专业线索　{}", hero.majors),
            22,
            MUTED,
        );
        self.block([780, 631, 760, 1], EDGE, 0);
        self.txt([773, 639, 774, 56], hero.question, 27, WHITE);
        self.txt([779, 710, 117, 51], "小挑战", 23, light);
        self.block([896, 719, 2, 33], EDGE, 0);
        self.lines([907, 693, 637, 82], hero.challenge, 23, WHITE);

        self.button([36, 810, 221, 65], "上一位", 27, SELECT, PrevSample);
        self.button([273, 810, 221, 65], "随机角色", 27, SELECT, RandomSample);
        self.button([510, 810, 221, 65], "下一位", 27, SELECT, NextSample);
        if a.motion.is_some() {
            self.button(
                [756, 810, 298, 65],
                "实战试招",
                27,
                SELECT,
                ViewMotion(None),
            );
        } else if s.quiet {
            self.button(
                [756, 810, 298, 65],
                "放大专属技",
                27,
                SELECT,
                ExpandTrial(true),
            );
        } else {
            self.button([756, 810, 298, 65], "重播专属技", 27, SELECT, TestStrike(0));
        }
        self.button(
            [1073, 810, 224, 65],
            "只换角色",
            26,
            SELECT,
            CloseRoles(true),
        );
        let choose = [1314, 810, 250, 65];
        self.block([1314, 815, 250, 65], 0xa56532, 10);
        self.panel(choose, AMBER, GOLD, 10);
        self.txt(choose, "选择整套", 29, INK);
        self.hit(choose, "选择角色和专属武器，返回武器库确认", TakeSet);
    }

    fn story_picker(&mut self, s: &State, index: usize) {
        let scene = &gear::STORIES[index];
        self.block([0, 0, 1600, 94], NAV, 0);
        self.block([0, 94, 1600, 2], 0x936a42, 0);
        self.book([31, 5, 238, 81], "故事选角", 49, GOLD);
        self.block([288, 23, 2, 49], EDGE, 0);
        self.txt(
            [305, 6, 732, 81],
            "挑一件你最想做的事，看看哪位主将会出场。",
            29,
            WHITE,
        );
        self.button([1314, 15, 250, 61], "返回图鉴", 26, SELECT, ReadStory(None));
        for (i, other) in gear::STORIES.iter().enumerate() {
            let r = [36 + i as i32 * 193, 115, 177, 60];
            let on = i == index;
            self.panel(
                r,
                if on { AMBER } else { PANEL },
                if on { GOLD } else { EDGE },
                9,
            );
            self.txt(r, other.title, 23, if on { INK } else { WHITE });
            self.hit(r, other.title, ReadStory(Some(i)));
        }
        self.panel([36, 197, 1528, 269], 0x201e38, 0x665783, 12);
        self.sprite([46, 200, 720, 264], &s.story_scene(scene.illustration), 8);
        self.book([790, 219, 743, 90], scene.title, 57, GOLD);
        self.lines([803, 317, 717, 116], scene.scene, 32, WHITE);
        for (i, &(role, task)) in scene.choices.iter().enumerate() {
            let x = 36 + i as i32 % 2 * 776;
            let y = 488 + i as i32 / 2 * 108;
            let r = [x, y, 752, 92];
            self.block([x, y + 4, 752, 92], 0x0a0a1a, 11);
            self.panel(r, PANEL, EDGE, 11);
            self.block([x + 18, y + 18, 57, 56], 0x403755, 8);
            self.txt(
                [x + 18, y + 18, 57, 56],
                format!("{:02}", i + 1),
                25,
                0xe5ceff,
            );
            self.txt([x + 83, y + 2, 613, 88], task, 29, WHITE);
            self.txt([x + 697, y, 45, 91], "›", 38, GOLD);
            self.hit(r, task, ChooseRole(role));
        }
        self.button([36, 814, 236, 61], "上个故事", 26, SELECT, PrevSample);
        self.txt(
            [296, 814, 1008, 61],
            "每条路都能走。随时回来试试另一个选择。",
            24,
            MUTED,
        );
        self.button([1328, 814, 236, 61], "下个故事", 26, SELECT, NextSample);
    }
}
