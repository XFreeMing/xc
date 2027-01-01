//! A read-only keepsake. Opening it from the armory never commits the draft.
use super::{Loadout, Phase, Pixels, Player, Screen, State, armory, art};
use crate::store::Journey;

pub struct JourneyCard {
    pub owner: Player,
    pub history: Journey,
    pub scene: Pixels,
    weapons: Vec<u8>,
    index: usize,
}

impl JourneyCard {
    pub fn weapon(&self) -> u8 {
        self.weapons[self.index]
    }

    pub fn position(&self) -> (usize, usize) {
        (self.index + 1, self.weapons.len())
    }

    fn draw(&self) {
        let kit = Loadout {
            weapon: self.weapon(),
            ..self.owner.loadout
        };
        self.scene
            .set(400, 160, art::journey_scene(self.owner.avatar, kit));
    }

    pub(super) fn step(&mut self, forward: bool) {
        let n = self.weapons.len();
        self.index = (self.index + if forward { 1 } else { n - 1 }) % n;
        self.draw();
    }
}

impl State {
    pub fn open_journey(&mut self) -> Result<(), String> {
        if self.screen != Screen::Armory {
            return Ok(());
        }
        self.show_journey(self.editing)
    }

    pub(super) fn open_answer_journey(&mut self, side: usize) -> Result<(), String> {
        if self.screen != Screen::Play || !matches!(self.g.phase, Phase::Reveal | Phase::Battle) {
            return Ok(());
        }
        // A substitute may have taken this seat since the question was answered.
        let id = self.g.turns.last().and_then(|t| {
            t.answer_for(side)?;
            t.players[side]
        });
        self.show_journey(id)
    }

    fn show_journey(&mut self, id: Option<i64>) -> Result<(), String> {
        let Some(owner) = self.members.iter().find(|p| Some(p.id) == id).cloned() else {
            return Ok(());
        };
        let history = self.db.journey(self.g.class_id, owner.id)?;
        // Lead with the weapon held at the milestone, then the companions
        // with the most actual attempts. Never turn preview data into history.
        let mut weapons = (0..armory::WEAPONS.len() as u8)
            .filter(|&id| history.weapons[id as usize] > 0)
            .collect::<Vec<_>>();
        weapons.sort_by_key(|&id| {
            (
                history.first_artifact != Some(id),
                std::cmp::Reverse(history.weapons[id as usize]),
                id != owner.loadout.weapon,
            )
        });
        if weapons.is_empty() {
            weapons.push(owner.loadout.weapon);
        }
        let card = JourneyCard {
            owner,
            history,
            weapons,
            index: 0,
            scene: Pixels::new(),
        };
        card.draw();
        self.journey = Some(card);
        Ok(())
    }
}
