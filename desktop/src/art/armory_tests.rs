use super::*;
use crate::armory::{COMBOS, ROLES, WEAPONS};
use std::collections::HashSet;

fn actors() -> Squad {
    Squad {
        lineup: [[Some([0, 1, 2, 0, 0, 0, 0, 0]); 4]; 2],
        styles: [[[0; 3]; 4]; 2],
        kits: [[
            Loadout::new(0, 0),
            Loadout::new(9, 3),
            Loadout::new(27, 4),
            Loadout::new(77, 1),
        ]; 2],
    }
}

fn frame(squad: &Squad, cue: Option<Cue>) -> Vec<u8> {
    armed_scene(
        0.74,
        &[vec![1, 0, 2], vec![0, 1, 2]],
        &[vec![true, false, true], vec![false, false, true]],
        squad,
        cue,
    )
}

#[test]
fn every_weapon_releases_a_distinct_visible_attack_from_both_sides() {
    // Compare only the pixels beyond the hand. Changing the equipped icon
    // alone should not be enough to pass this test.
    let mut squad = actors();
    for team in 0..2 {
        let mut seen = HashSet::new();
        for (id, w) in WEAPONS.iter().enumerate() {
            squad.kits[team][0].weapon = id as u8;
            let mut montage = Vec::new();
            for u in [0.27, 0.34, 0.392, 0.462, 0.5, 0.58, 0.685, 0.74, 0.87] {
                let raw = frame(
                    &squad,
                    Some(Cue::Volley {
                        team,
                        level: 0,
                        combo: 0,
                        u,
                    }),
                );
                assert_eq!(raw.len(), 480 * 132 * 4);
                assert!(raw.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
                let x = if team == 0 { 222 } else { 160 };
                for y in (30..118).step_by(4) {
                    let start = (y * 480 + x) * 4;
                    montage.extend_from_slice(&raw[start..start + 98 * 4]);
                }
            }
            assert!(
                seen.insert(montage),
                "duplicate attack for {id} {} on team {team}",
                w.name
            );
        }
    }
}

#[test]
fn every_role_changes_the_sprite_and_three_and_five_are_distinct() {
    let mut squad = actors();
    let mut icons = HashSet::new();
    let mut soldiers = HashSet::new();
    for role in 0..ROLES.len() as u8 {
        squad.kits[0][0].role = role;
        assert!(icons.insert(role_icon(role)));
        assert!(soldiers.insert(frame(&squad, None)));
    }
    for team in 0..2 {
        let mut unique = HashSet::new();
        for combo in 0..COMBOS.len() {
            for level in [3, 5] {
                let cue = |u| {
                    Some(Cue::Volley {
                        team,
                        level,
                        combo,
                        u,
                    })
                };
                assert_eq!(frame(&squad, None), frame(&squad, cue(1.)));
                assert!(
                    unique.insert(frame(&squad, cue(0.694))),
                    "team {team}, combo {combo}, level {level}"
                );
            }
        }
        let mut unique = HashSet::new();
        for variant in 0..FALL_NAMES.len() {
            let cue = |u| {
                Some(Cue::Fall {
                    loser: team,
                    variant,
                    u,
                })
            };
            let raw = frame(&squad, cue(0.86));
            assert!(unique.insert(raw));
            for t in [0., 0.24, 0.48, 1.] {
                assert_eq!(frame(&squad, cue(t)), frame(&squad, cue(t)));
            }
        }
    }
}

#[test]
fn high_streaks_have_distinct_skies_and_replay_cleanly_on_both_sides() {
    let squad = actors();
    let idle = frame(&squad, None);
    for team in 0..2 {
        let mut skies = HashSet::new();
        for level in crate::armory::MILESTONES.into_iter().filter(|&n| n >= 8) {
            let render = |u, combo| {
                frame(
                    &squad,
                    Some(Cue::Volley {
                        team,
                        level,
                        combo,
                        u,
                    }),
                )
            };
            // Same time, same loadout. Compare only the area above the fighters.
            let sky = render(0.4, 0);
            assert!(skies.insert(sky[..480 * 52 * 4].to_vec()), "{level}");
            let preview = render(crate::armory::preview_phase(level), 0);
            assert_ne!(preview, idle);
            let mut techniques = HashSet::new();
            for combo in 0..COMBOS.len() {
                assert!(
                    techniques.insert(render(0.694, combo)),
                    "{team} {level} {combo}"
                );
            }
            assert_eq!(render(1., 0), idle);
            assert_eq!(render(0.4, 0), sky);
        }
    }
}

#[test]
fn echoes_use_the_actual_teammate_and_do_not_require_a_full_row() {
    let mut squad = actors();
    let cue = Some(Cue::Volley {
        team: 0,
        level: 2,
        combo: 3,
        u: 0.27,
    });
    let region = |squad: &Squad| {
        let data = frame(squad, cue);
        data[38 * 480 * 4..59 * 480 * 4].to_vec()
    };
    let a = region(&squad);
    squad.kits[0][1].weapon = 37;
    assert_ne!(a, region(&squad));
    squad.kits[0][1..].fill(Loadout::EMPTY);
    squad.lineup[0][1..].fill(None);
    assert_ne!(region(&squad), a);
}

#[test]
fn formation_changes_reach_the_air_and_the_defenders_back_line() {
    let mut squad = actors();
    for team in 0..2 {
        let region = |squad: &Squad, level, u, x: usize, end: usize, y: usize, bottom: usize| {
            let rgba = frame(
                squad,
                Some(Cue::Volley {
                    team,
                    level,
                    combo: 0,
                    u,
                }),
            );
            let (a, b) = if team == 0 {
                (x, end)
            } else {
                (480 - end, 480 - x)
            };
            rgba.chunks_exact(480 * 4)
                .take(bottom)
                .skip(y)
                .flat_map(|line| line[a * 4..b * 4].iter().copied())
                .collect::<Vec<_>>()
        };
        // Keep the fire/wind elemental attack and every defender fixed.
        // Ignore held weapons, faces and the foreground attacker completely.
        let mut hits = HashSet::new();
        for id in [0, 36, 41, 86, 107, 97] {
            squad.kits[team] = [
                Loadout::new(id, 0),
                Loadout::new(18, 3),
                Loadout::EMPTY,
                Loadout::EMPTY,
            ];
            assert_eq!(squad.fusion(team), 0);
            assert!(
                hits.insert(region(&squad, 5, 0.668, 355, 462, 8, 110)),
                "weapon {id}"
            );
        }
        let mut shapes = HashSet::new();
        for role in 0..6 {
            squad.kits[team][0].role = role;
            assert!(shapes.insert(region(&squad, 5, 0.263, 105, 300, 5, 54)));
        }
        let mut supports = HashSet::new();
        for kit in [
            Loadout::EMPTY,
            Loadout::new(0, 0),
            Loadout::new(41, 0),
            Loadout::new(41, 2),
        ] {
            squad.kits[team][3] = kit;
            assert!(supports.insert(region(&squad, 377, 0.44, 385, 475, 25, 54)));
        }
    }
}

#[test]
fn mastery_follows_the_owner_in_hand_and_through_their_attack() {
    use crate::armory::REQUIRED;
    let mut squad = actors();
    for team in 0..2 {
        let idle = frame(&squad, None);
        let mut held = HashSet::new();
        let mut wings = HashSet::new();
        let mut sky = HashSet::new();
        for effort in REQUIRED {
            let captain = Loadout::new(0, 0).with_effort(effort);
            squad.kits[team][0] = captain;
            let pose = frame(&squad, None);
            let opposite = if team == 0 { 240 * 4 } else { 0 };
            for (a, b) in idle.chunks_exact(480 * 4).zip(pose.chunks_exact(480 * 4)) {
                let range = opposite..opposite + 240 * 4;
                assert_eq!(a[range.clone()], b[range]);
            }
            let cast = |level, u| {
                Some(Cue::Volley {
                    team,
                    level,
                    combo: 0,
                    u,
                })
            };
            assert_eq!(frame(&squad, cast(0, 1.)), pose);
            assert!(held.insert(pose));
            // The wing behind the moving captain is outside the grip and blade.
            let shot = frame(&squad, cast(0, 0.43));
            let x = if team == 0 { 131 } else { 480 - 212 };
            let feathers: Vec<_> = shot
                .chunks_exact(480 * 4)
                .skip(33)
                .take(61)
                .flat_map(|row| &row[x * 4..(x + 81) * 4])
                .copied()
                .collect();
            assert!(wings.insert(feathers), "team {team} effort {effort}");
            // Only change the last teammate. Their sky projection must reflect
            // their effort even when their captain is still on the first stage.
            squad.kits[team][0] = Loadout::new(0, 0);
            squad.kits[team][3] = squad.kits[team][3].with_effort(effort);
            let combo = frame(&squad, cast(377, 0.44));
            assert!(sky.insert(combo[..480 * 54 * 4].to_vec()));
            squad.kits[team][3] = squad.kits[team][3].with_effort(0);
        }
    }
}

#[test]
fn equipped_preview_preserves_the_battle_uniform_and_all_worn_layers() {
    let mut squad = actors();
    let face = squad.lineup[0][0].unwrap();
    let draw = |kit, style, sample| equipped_model(face, 0, style, kit, sample, 0.74);
    let mut silhouettes = HashSet::new();
    for role in 0..ROLES.len() as u8 {
        let kit = Loadout::new(crate::armory::signature_weapon(role), role);
        squad.kits[0][0] = kit;
        squad.styles[0][0] = [0; 3];
        let default = draw(kit, [0; 3], None);
        let battle = frame(&squad, None);
        assert!(silhouettes.insert(default.clone()));
        for cloth in [5, 9] {
            let style = [0, cloth, 0];
            squad.styles[0][0] = style;
            let worn = draw(kit, style, None);
            assert!(
                worn != default && frame(&squad, None) != battle,
                "role {role}, cloth {cloth}"
            );
            assert!(draw(kit, [0, cloth, 33], None) != worn);
        }
        squad.styles[0][0] = [0; 3];
        assert!(draw(kit, [0; 3], None) == default && frame(&squad, None) == battle);
        let mut views = HashSet::new();
        for sample in [None, Some(0), Some(1), Some(2), Some(3)] {
            let dyed = draw(kit, [5, 0, 0], sample);
            assert_eq!(dyed.len(), 96 * 72 * 4);
            assert_eq!(dyed == draw(kit, [0; 3], sample), sample == Some(3));
            assert!(views.insert(dyed));
        }
    }
}

#[test]
fn each_weapon_shows_the_selected_finish_on_the_equipped_model() {
    for id in 0..WEAPONS.len() as u8 {
        let role = id % ROLES.len() as u8;
        let kit = Loadout::new(id, role);
        let mut seen = HashSet::new();
        for finish in 0..=8 {
            let image = equipped_model([0; 8], 0, [finish, 0, 0], kit, None, 0.);
            assert!(seen.insert(image), "weapon {id}, finish {finish}");
        }
    }
}

#[test]
fn profession_fittings_leave_space_for_feet_headdresses_and_companions() {
    for role in 0..ROLES.len() as u8 {
        let kit = Loadout::new(crate::armory::signature_weapon(role), role);
        for frame in 0..36 {
            let cloth = if frame < 18 { 0 } else { frame % 17 };
            let style = [5, cloth, frame + 1];
            for sample in [None, Some(0), Some(2)] {
                let rgba = equipped_model([0; 8], 0, style, kit, sample, frame as f32 * 0.17);
                for (i, px) in rgba.as_chunks::<4>().0.iter().enumerate() {
                    if matches!(i % 96, 0 | 95) || matches!(i / 96, 0 | 71) {
                        assert_eq!(
                            px[3],
                            0,
                            "role {role}, style {style:?}, sample {sample:?}, pixel {},{}",
                            i % 96,
                            i / 96
                        );
                    }
                }
            }
        }
    }
}
