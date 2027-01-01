//! Combine all occupied slots. No wall clock, local random state or names
//! enter the plan, so seeking and replay produce the same attack.
use super::{COMBOS, Loadout, Pattern, ROLES, WEAPONS, role_element, role_formation, weapon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formation {
    Vanguard,
    Circuit,
    Bastion,
    Cyclone,
    Zenith,
    Mirror,
}

impl Formation {
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Vanguard => ("破军", "列阵突进"),
            Self::Circuit => ("霹雳", "电弧串联"),
            Self::Bastion => ("晶壁", "冰棱合围"),
            Self::Cyclone => ("回风", "旋流卷起"),
            Self::Zenith => ("天星", "星阵俯冲"),
            Self::Mirror => ("幻墨", "双翼夹击"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaction {
    Exchange,
    Prism,
    Orbit,
    Relay,
    Fireworks,
    Unison,
    Focus,
    Cross,
}

impl Reaction {
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Exchange => ("双生", "属性互换，双轮对撞"),
            Self::Prism => ("分光", "晶体折射光束"),
            Self::Orbit => ("追月", "借势回旋追击"),
            Self::Relay => ("连锁", "接力引爆电网"),
            Self::Fireworks => ("千花", "连爆绽放焰火"),
            Self::Unison => ("齐鸣", "同门共振扩散"),
            Self::Focus => ("聚气", "同属性聚能贯穿"),
            Self::Cross => ("交错", "斜向交叉合击"),
        }
    }
}

/// Each member keeps a separate trajectory, even if their element loses the
/// vote. The payload is capped at draw time so a full team stays legible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voice {
    pub kit: Loadout,
    pub formation: Formation,
    pub element: usize,
    pub pattern: Pattern,
    pub payload: u8,
}

impl Voice {
    fn from_kit(kit: Loadout) -> Option<Self> {
        use Pattern::*;
        let pattern = WEAPONS.get(kit.weapon as usize)?.pattern;
        let payload = match pattern {
            Shot(n) | Burst(n) | Helix(n) | Ricochet(n) | Scatter(n) | Split(n) | Rocket(n)
            | Homing(n) | Laser(n) | Rail(n) | Bow(n) | Bolt(n) | FanBolt(n) | Magic(n)
            | Throw(n) | Disc(n) => n.max(1),
            Blade | Thrust | Smash | Snipe | Beam | Drone | Toy | Ring | Legend => 1,
        };
        Some(Self {
            kit,
            formation: role_formation(kit.role),
            element: role_element(kit.role),
            pattern,
            payload,
        })
    }

    fn move_word(self) -> &'static str {
        use Pattern::*;
        match self.pattern {
            Blade => "斩",
            Thrust => "刺",
            Smash => "破",
            Shot(_) => "弹",
            Burst(_) => "弹雨",
            Helix(_) => "螺旋",
            Ricochet(_) => "跳弹",
            Snipe => "狙击",
            Scatter(_) => "散射",
            Split(_) => "裂弹",
            Rocket(_) => "炮",
            Homing(_) => "飞弹",
            Laser(_) => "刃",
            Beam => "束",
            Rail(_) => "磁炮",
            Bow(_) => "箭",
            Bolt(_) => "弩",
            FanBolt(_) => "箭扇",
            Magic(_) => "咒",
            Drone => "浮炮",
            Throw(_) => "飞镖",
            Disc(_) => "轮",
            Toy => "奇袭",
            Ring => "环",
            Legend => "神印",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choreography {
    pub combo: usize,
    pub level: u16,
    pub formation: Formation,
    pub reaction: Reaction,
    pub voices: [Option<Voice>; 4],
    pub count: u8,
    exchange: Option<[usize; 2]>,
}

impl Choreography {
    pub fn exchange(self) -> Option<[usize; 2]> {
        self.exchange
    }
    pub fn lead(self) -> Voice {
        self.voices[0].expect("the captain always has a weapon")
    }
    pub fn suffix(self) -> String {
        format!(
            "{}{}{}",
            self.formation.label().0,
            self.reaction.label().0,
            self.lead().move_word()
        )
    }
    pub fn title(self) -> String {
        let name = if self.level == 2 {
            super::strike_name(2)
        } else {
            COMBOS[self.combo].name
        };
        format!("{name}·{}", self.suffix())
    }
    pub fn description(self) -> String {
        let lead = self.lead();
        let role = ROLES.get(lead.kit.role as usize).unwrap_or(&ROLES[0]);
        format!(
            "{}{} · {} · {}",
            role,
            self.formation.label().1,
            weapon(lead.kit.weapon).name,
            self.reaction.label().1
        )
    }
}

/// Interactions are properties of the equipped set, not explicit item pairs.
/// The first matching rule wins. A reciprocal role/weapon swap takes priority
/// over a generic effect like equipping two swords.
pub fn choreography(mut kits: [Loadout; 4], combo: usize, level: u16) -> Choreography {
    use Formation::*;
    use Pattern::*;
    if (kits[0].weapon as usize) >= WEAPONS.len() {
        kits[0] = Loadout::default();
    }
    let voices = kits.map(Voice::from_kit);
    let lead = voices[0].unwrap();
    let members = || voices.into_iter().flatten();
    let stance = |form| members().any(|m| m.formation == form);
    let has = |test: fn(Pattern) -> bool| members().any(|m| test(m.pattern));
    let element = |v: Voice| weapon(v.kit.weapon).element;
    let exchange = members().find_map(|a| {
        members()
            .find(|&b| a.element != b.element && element(a) == b.element && element(b) == a.element)
            .map(|b| [a.element, b.element])
    });
    let unison = voices.iter().enumerate().any(|(i, m)| {
        m.is_some_and(|a| {
            voices[..i]
                .iter()
                .flatten()
                .any(|b| a.kit.role == b.kit.role || a.pattern.family() == b.pattern.family())
        })
    });
    let reaction = if exchange.is_some() {
        Reaction::Exchange
    } else if has(|p| matches!(p, Laser(_) | Beam | Rail(_)))
        && (stance(Bastion) || has(|p| matches!(p, Bow(_) | FanBolt(_) | Scatter(_))))
    {
        Reaction::Prism
    } else if has(|p| matches!(p, Disc(_) | Throw(_) | Homing(_) | Ricochet(_)))
        && (stance(Cyclone) || stance(Zenith))
    {
        Reaction::Orbit
    } else if has(|p| matches!(p, Ring))
        || (stance(Circuit) && has(|p| matches!(p, Drone | Helix(_) | Burst(_))))
    {
        Reaction::Relay
    } else if (stance(Vanguard) && has(|p| matches!(p, Rocket(_) | Split(_) | Magic(_))))
        || (stance(Mirror) && has(|p| matches!(p, Toy)))
    {
        Reaction::Fireworks
    } else if unison {
        Reaction::Unison
    } else if members().any(|m| m.element == element(m)) {
        Reaction::Focus
    } else {
        Reaction::Cross
    };
    Choreography {
        combo: combo % COMBOS.len(),
        level,
        formation: lead.formation,
        reaction,
        voices,
        exchange,
        count: members().count() as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::armory::{MILESTONES, fusion};

    #[test]
    fn eight_different_reactions_with_the_same_two_elements() {
        use Reaction::*;
        // Leave a hole in the lineup. No empty slot should provide a role,
        // a weapon or a companion vote.
        for (first, other, expected) in [
            ((0, 0), Some((18, 3)), Focus),
            ((41, 0), Some((18, 3)), Fireworks),
            ((86, 0), Some((18, 3)), Prism),
            ((18, 0), Some((0, 3)), Exchange),
            ((40, 3), Some((0, 0)), Orbit),
            ((59, 0), Some((18, 3)), Relay),
            ((107, 0), Some((18, 3)), Unison),
            ((2, 0), None, Cross),
        ] {
            let mut kits = [Loadout::EMPTY; 4];
            kits[0] = Loadout::new(first.0, first.1);
            if let Some((w, r)) = other {
                kits[3] = Loadout::new(w, r);
            }
            let combo = fusion(kits, [0, 9, 9, 0]);
            assert_eq!(combo, 0);
            for level in MILESTONES {
                let plan = choreography(kits, combo, level);
                assert_eq!(plan.reaction, expected);
                assert_eq!(plan.count, 1 + u8::from(other.is_some()));
                assert_eq!(plan.exchange(), (expected == Exchange).then_some([0, 3]));
                assert_eq!(plan, choreography(kits, combo, level));
            }
        }
    }

    #[test]
    fn support_roles_and_weapons_can_change_a_strike_without_changing_the_vote_winners() {
        let mut kits = [
            Loadout::new(86, 0),
            Loadout::new(2, 3),
            Loadout::new(0, 3),
            Loadout::new(17, 4),
        ];
        let cast = |kits| {
            let combo = fusion(kits, [0; 4]);
            assert_eq!(combo, 0);
            choreography(kits, combo, 5)
        };
        let base = cast(kits);
        kits[3].role = 2;
        let refraction = cast(kits);
        assert_eq!(base.lead(), refraction.lead());
        assert_ne!(base.reaction, refraction.reaction);
        assert_eq!(refraction.reaction, Reaction::Prism);
        kits[3] = Loadout::new(40, 4);
        assert_eq!(cast(kits).reaction, Reaction::Orbit);
        kits[3] = Loadout::new(94, 4);
        assert_eq!(cast(kits).reaction, Reaction::Relay);
    }

    #[test]
    fn every_registered_role_and_weapon_can_lead_or_support() {
        let mut names = std::collections::HashSet::new();
        for (i, name) in ROLES.iter().enumerate() {
            assert!(names.insert(name));
            let r = i as u8;
            assert!(role_element(r) < super::super::ELEMENTS.len());
            for (j, w) in WEAPONS.iter().enumerate() {
                let kit = Loadout::new(j as u8, r);
                let kits = [kit, Loadout::EMPTY, kit, Loadout::EMPTY];
                let plan = choreography(kits, fusion(kits, [0; 4]), 5);
                assert_eq!(plan.lead().pattern, w.pattern);
                assert_eq!(plan.voices[2], Some(plan.lead()));
                assert!(plan.description().contains(w.name));
                assert!(plan.title().contains(COMBOS[plan.combo].name));
            }
        }
    }
}
