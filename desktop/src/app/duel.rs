//! A settled question drives at most one swing, contact and optional knockout.
//! The result is already in the saved game, even if no frames are displayed.
use super::*;
use std::time::Instant;

const CONTACT: f32 = art::volley_hit_time(0);
const LANDING: f64 = 0.48;

/// Keep the two inputs on the same clock, even when animation is disabled.
/// Native event times do not depend on redraws or time spent saving a pick.
/// Direct Runtime input (including headless scripts) uses Rune's virtual clock.
pub(super) struct QuestionClock {
    start: Instant,
    frame: f64,
    resumed_ms: u64,
}

impl QuestionClock {
    pub(super) fn new(frame: f64, resumed_ms: u64) -> Self {
        Self {
            start: Instant::now(),
            frame,
            resumed_ms,
        }
    }

    pub(super) fn elapsed_ms(&self, event: Option<Instant>, frame: f64) -> u64 {
        let seconds = event.map_or_else(
            || (frame - self.frame).max(0.),
            |stamp| stamp.saturating_duration_since(self.start).as_secs_f64(),
        );
        self.resumed_ms
            .saturating_add((seconds * 1000.).round() as u64)
    }
}

impl State {
    pub fn duel_seconds(&self) -> f64 {
        match self.g.attack().map(|a| a.2) {
            Some(3..) => 1.40,
            Some(2) => 1.18,
            _ => 1.0,
        }
    }

    pub(super) fn duel_duration(&self) -> f64 {
        self.duel_seconds()
            + if self.g.duel.last.is_some_and(|h| h.knocked_out) {
                LANDING
            } else {
                0.
            }
    }

    /// The reading screen stays still. Live play uses one shared clock for
    /// the reaction, colored contact pulse and health loss.
    pub fn duel_progress(&self) -> f32 {
        match self.show {
            Some((Show::Skill, start)) => {
                ((self.now - start) / self.duel_seconds()).clamp(0., 1.) as f32
            }
            _ => 1.,
        }
    }

    pub fn duel_landed(&self) -> bool {
        self.duel_progress() >= CONTACT
    }

    pub fn displayed_hp(&self, side: usize) -> usize {
        let d = self.g.duel;
        if let Some(hit) = d.last
            && hit.attacker != side
        {
            let t = ((self.duel_progress() - CONTACT) / 0.16).clamp(0., 1.);
            return hit.before - (hit.damage as f32 * t).round() as usize;
        }
        d.hp[side]
    }

    pub(super) fn duel_fall(&self) -> Option<(usize, usize, f32)> {
        let hit = self.g.duel.last?;
        if !hit.knocked_out || self.g.phase != Phase::Battle {
            return None;
        }
        let u = match self.show {
            Some((Show::Skill, start)) => {
                let age = self.now - start - self.duel_seconds();
                if age < 0. {
                    return None;
                }
                (age / LANDING).min(1.) as f32
            }
            _ => 1.,
        };
        Some((
            1 - hit.attacker,
            (self.g.match_id.unsigned_abs() as usize + self.g.idx) % art::FALL_NAMES.len(),
            u,
        ))
    }

    pub(super) fn draw_duel(&self) {
        let mut squad = self.squad();
        let u = self.duel_progress();
        let hit = self.g.duel.last;
        let cue = if let Some((loser, variant, u)) = self.duel_fall() {
            Some(art::Cue::Fall { loser, variant, u })
        } else if let Some(hit) = hit
            && u < 1.
        {
            let team = hit.attacker;
            // A historical counter may lack a recorded attack.
            let (_, attack, level) = self
                .g
                .attack()
                .unwrap_or_else(|| (team, self.attack(team), 0));
            squad.kits[team][0].weapon = attack.weapon;
            // Skill cinematics wind up longer. Align every type to one hit.
            let beat = art::volley_hit_time(level);
            let phase = if u < CONTACT {
                u * beat / CONTACT
            } else {
                beat + (u - CONTACT) * (1. - beat) / (1. - CONTACT)
            };
            Some(art::Cue::Volley {
                team,
                level,
                combo: attack.combo,
                u: phase,
            })
        } else {
            None
        };
        let t = if self.quiet {
            0.
        } else {
            self.now as f32 * 0.55
        };
        let mut pixels = art::armed_scene(t, &[vec![], vec![]], &[vec![], vec![]], &squad, cue);
        if let Some(hit) = hit
            && u < 1.
        {
            art::quiz_impact(
                &mut pixels,
                [hit.attacker == 1, hit.attacker == 0],
                self.g.roll,
                u,
            );
        }
        self.scenery.set(480, 132, pixels);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_timestamps_compare_to_the_millisecond_even_between_frames() {
        let clock = QuestionClock::new(50., 750);
        let event = |micros| Some(clock.start + Duration::from_micros(micros));
        assert_eq!(clock.elapsed_ms(event(250_000), 50.), 1000);
        assert_eq!(clock.elapsed_ms(event(250_400), 50.), 1000);
        assert_eq!(clock.elapsed_ms(event(251_000), 50.), 1001);
        assert_eq!(clock.elapsed_ms(None, 50.250), 1000);
    }
}
