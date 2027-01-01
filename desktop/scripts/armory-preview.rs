//! Render the same pixels used for classroom attacks without a window or a database.
//! rustc --edition=2024 -O scripts/armory-preview.rs -o target/armory-preview
//! target/armory-preview reel | ffmpeg -f rawvideo -s 480x132 -pix_fmt rgba -r 30 -i - -vf scale=1440:396:flags=neighbor -pix_fmt yuv420p qa/armory.mp4
//! The reel also writes a tab-separated cue sheet to stderr (start frame,
//! end frame, team, attack level, weapon, combination, landing).
//! Use `formations [phase]` for eight actual fire/wind lineups at level 5.
//! Use `milestones [weapon=0] [combo=0] [max=377]` to compare streak effects.
#![allow(unused_imports, dead_code)]
#[path = "../src/armory.rs"]
mod armory;
#[path = "../src/art.rs"]
mod art;
use armory::Loadout;
use art::{Cue, Squad};
use std::io::{self, Write};

// Inputs shared by the comparison reel and the guide's editable examples.
// Each pair is (weapon, role). The regular algorithm decides all outputs.
const FIRE_WIND: &[&[(u8, u8)]] = &[
    &[(0, 0), (18, 3)],
    &[(41, 0), (18, 3)],
    &[(86, 0), (18, 3)],
    &[(18, 0), (0, 3)],
    &[(40, 3), (0, 0)],
    &[(97, 1), (18, 3), (0, 0)],
    &[(107, 4), (18, 3), (0, 0)],
    &[(2, 0)],
];

fn example_kits(row: &[(u8, u8)]) -> [Loadout; 4] {
    std::array::from_fn(|i| {
        row.get(i)
            .map_or(Loadout::EMPTY, |&(w, r)| Loadout::new(w, r))
    })
}

fn actors() -> Squad {
    let lineup = [
        [
            [0, 0, 0, 0, 1, 0, 0, 0],
            [3, 4, 1, 1, 0, 4, 3, 1],
            [1, 3, 2, 3, 3, 0, 2, 0],
            [8, 1, 3, 0, 4, 0, 1, 2],
        ],
        [
            [2, 1, 2, 1, 3, 1, 3, 1],
            [5, 0, 0, 4, 2, 1, 2, 0],
            [7, 8, 4, 0, 0, 5, 4, 2],
            [6, 3, 3, 3, 0, 1, 1, 1],
        ],
    ]
    .map(|team| team.map(Some));
    let kits = [
        [(0, 0), (17, 3), (49, 1), (53, 4)],
        [(3, 2), (55, 5), (10, 1), (4, 0)],
    ]
    .map(|t| t.map(|(id, role)| Loadout::new(id, role)));
    Squad {
        lineup,
        styles: [[[0; 3]; 4]; 2],
        kits,
    }
}

struct Video<W: Write> {
    output: W,
    squad: Squad,
    frames: u32,
}
const FPS: f64 = 30.;
impl<W: Write> Video<W> {
    fn frame(&mut self, cue: Option<Cue>) -> io::Result<()> {
        let data = art::armed_scene(
            self.frames as f32 / FPS as f32,
            &[
                [0, 1, 1][..self.squad.kits[0][1..]
                    .iter()
                    .filter(|k| k.weapon != u8::MAX)
                    .count()]
                    .to_vec(),
                vec![1, 0, 2],
            ],
            &[vec![false, true, false], vec![false; 3]],
            &self.squad,
            cue,
        );
        self.output.write_all(&data)?;
        self.frames += 1;
        Ok(())
    }
    fn play(&mut self, seconds: f64, cue: impl Fn(f32) -> Option<Cue>) -> io::Result<()> {
        let count = (seconds * FPS).round() as u32;
        for j in 0..count {
            self.frame(cue((j as f32 + 0.5) / count as f32))?;
        }
        Ok(())
    }
    fn volley(&mut self, team: usize, id: u8, level: u16, combo: usize) -> io::Result<()> {
        self.squad.kits[team][0].weapon = id;
        self.play(0.18, |_| None)?;
        self.play(armory::duration(level), |u| {
            Some(Cue::Volley {
                team,
                level,
                combo,
                u,
            })
        })
    }
    fn fall(&mut self, loser: usize, variant: usize) -> io::Result<()> {
        self.play(art::FALL_AT - 2. * art::BEAT, |u| {
            Some(Cue::Battle(2, 1 - loser, u * 0.66))
        })?;
        self.play(art::FALL, |u| Some(Cue::Fall { loser, variant, u }))
    }
    fn sample(&mut self, team: usize, weapon: u8, level: u16, combo: usize) -> io::Result<()> {
        let begin = self.frames;
        self.squad.kits[team][0].weapon = weapon;
        self.play(0.2, |_| None)?;
        self.volley(team, weapon, level, combo)?;
        self.play(0.14, |_| None)?;
        eprintln!(
            "{begin}\t{}\t{team}\t{level}\t{weapon}\t{combo}\t-",
            self.frames
        );
        Ok(())
    }
    fn reel(&mut self) -> io::Result<()> {
        // At least one example of each of the fourteen families, then team
        // attacks from the recipe book, and all six landings.
        for (i, id) in [
            36, 51, 63, 78, 117, 37, 86, 77, 57, 125, 126, 129, 139, 39, 134, 143,
        ]
        .into_iter()
        .enumerate()
        {
            self.squad.kits[i % 2][0].role = (i % armory::ROLES.len()) as u8;
            self.sample(i % 2, id, 0, 0)?;
        }
        self.sample(0, 33, 2, 0)?;
        for (i, (weapon, level, combo)) in [
            (0, 3, 0),
            (1, 5, 1),
            (3, 8, 2),
            (2, 13, 3),
            (5, 21, 12),
            (6, 34, 5),
            (13, 55, 20),
            (0, 89, 0),
        ]
        .into_iter()
        .enumerate()
        {
            let [first, second] = armory::COMBOS[combo].elements;
            let starters = [0, 1, 3, 2, 5, 6];
            self.squad.kits[i % 2] = [
                Loadout::new(weapon, first as u8),
                Loadout::new(starters[second], second as u8),
                Loadout::new(starters[first], second as u8),
                Loadout::new(starters[second], first as u8),
            ];
            let finisher = self.squad.fusion(i % 2);
            assert_eq!(finisher, combo);
            self.sample(i % 2, weapon, level, finisher)?;
        }
        for i in 0..art::FALL_NAMES.len() {
            let begin = self.frames;
            self.fall(i % 2, i)?;
            eprintln!("{begin}\t{}\t{}\t-\t-\t-\t{i}", self.frames, i % 2);
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let mut v = Video {
        output: io::BufWriter::new(io::stdout().lock()),
        squad: actors(),
        frames: 0,
    };
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str).unwrap_or("reel") {
        "icons" => {
            for i in 0..armory::WEAPONS.len() {
                v.output.write_all(&art::mastery_icon(i as u8, 0))?;
            }
        }
        "roles" => {
            for i in 0..armory::ROLES.len() {
                v.squad.kits[0][0] = Loadout::new(51, i as u8);
                for u in [0.15, 0.24, 0.29, 0.36] {
                    v.frame(Some(Cue::Volley {
                        team: 0,
                        level: 0,
                        combo: 0,
                        u,
                    }))?;
                }
            }
        }
        "attacks" => {
            for i in 0..armory::WEAPONS.len() {
                v.squad.kits[0][0].weapon = i as u8;
                let u = args.get(1).map_or(0.433, |x| x.parse().unwrap());
                v.frame(Some(Cue::Volley {
                    team: 0,
                    level: 0,
                    combo: 0,
                    u,
                }))?;
            }
        }
        "falls" => {
            for variant in 0..art::FALL_NAMES.len() {
                for u in [0.09, 0.33, 0.53, 0.84, 0.98] {
                    v.frame(Some(Cue::Fall {
                        loser: 0,
                        variant,
                        u,
                    }))?;
                }
            }
        }
        "combos" => {
            let level = args.get(1).map_or(5, |x| x.parse().unwrap());
            for combo in 0..armory::COMBOS.len() {
                for u in [0.34, 0.55, 0.63, 0.713, 0.845] {
                    v.frame(Some(Cue::Volley {
                        team: 0,
                        level,
                        combo,
                        u,
                    }))?;
                }
            }
        }
        "formations" => {
            for &row in FIRE_WIND {
                let level = 5;
                v.squad.kits[0] = example_kits(row);
                v.squad.lineup[0] = actors().lineup[0];
                v.squad.lineup[0][row.len()..].fill(None);
                let combo = v.squad.fusion(0);
                assert_eq!(combo, 0);
                let plan = armory::choreography(v.squad.kits[0], combo, level);
                let begin = v.frames;
                if args.len() > 1 {
                    for t in &args[1..] {
                        v.frame(Some(Cue::Volley {
                            team: 0,
                            level,
                            combo,
                            u: t.parse().unwrap(),
                        }))?;
                    }
                } else {
                    v.play(0.25, |_| None)?;
                    v.volley(0, row[0].0, level, combo)?;
                    v.play(0.24, |_| None)?;
                }
                let team = row
                    .iter()
                    .map(|&(w, r)| {
                        format!("{}·{}", armory::ROLES[r as usize], armory::weapon(w).name)
                    })
                    .collect::<Vec<_>>()
                    .join("    ");
                eprintln!(
                    "{begin}\t{}\t{}\t{}\t{}",
                    v.frames,
                    plan.title(),
                    plan.description(),
                    team
                );
            }
        }
        "milestones" => {
            let weapon = args.get(1).map_or(0, |x| x.parse().unwrap());
            let combo = args.get(2).map_or(0, |x| x.parse().unwrap());
            let max = args.get(3).map_or(u16::MAX, |x| x.parse().unwrap());
            for level in armory::MILESTONES {
                if level <= max {
                    v.sample(0, weapon, level, combo)?;
                }
            }
        }
        "strike" => v.volley(
            0,
            args[1].parse().unwrap(),
            args[2].parse().unwrap(),
            args[3].parse().unwrap(),
        )?,
        "tumble" => v.fall(args[1].parse().unwrap(), args[2].parse().unwrap())?,
        "reel" => v.reel()?,
        _ => panic!("unknown scene"),
    }
    v.output.flush()
}

// The optional offline guide renders these same scenes without a server.
#[cfg(target_arch = "wasm32")]
#[path = "armory-web.rs"]
mod web;
