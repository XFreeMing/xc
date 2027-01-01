//! Tiny WebAssembly interface for the teacher's offline guide.
//! The returned slice is borrowed only until the next call producing bytes.
use super::*;
use std::cell::RefCell;
use std::fmt::Write;

thread_local! {
    static DATA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SQUAD: RefCell<Squad> = RefCell::new(actors());
}

fn publish(data: Vec<u8>) -> *const u8 {
    let ptr = data.as_ptr();
    DATA.set(data);
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn size() -> usize {
    DATA.with_borrow(Vec::len)
}

#[unsafe(no_mangle)]
pub extern "C" fn catalog() -> *const u8 {
    use armory::*;
    let mut s = String::new();
    for (id, w) in WEAPONS.iter().enumerate() {
        writeln!(
            s,
            "w\t{id}\t{}\t{}\t{}\t#{:06x}\t{}\t{}",
            w.name,
            w.move_name,
            w.description,
            w.color,
            w.element,
            FAMILIES[w.pattern.family()]
        )
        .unwrap();
    }
    for (i, name) in ELEMENTS.iter().enumerate() {
        writeln!(s, "e\t{name}\t#{:06x}", TINT[i]).unwrap();
    }
    for group in INTERESTS {
        writeln!(s, "g\t{group}").unwrap();
    }
    for story in STORIES {
        write!(s, "s\t{}\t{}", story.title, story.scene).unwrap();
        for (id, action) in story.choices {
            write!(s, "\t{id}\t{action}").unwrap();
        }
        s.push('\n');
    }
    for i in 0..ROLES.len() {
        let e = role_element(i as u8);
        let c = career(i as u8);
        writeln!(
            s,
            "r\t{}\t{}\t#{:06x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            c.name,
            ELEMENTS[e],
            TINT[e],
            c.group,
            c.skill,
            c.effect,
            c.motto,
            c.job,
            c.majors,
            c.question,
            c.challenge,
            outfit(i as u8).costume,
            signature_weapon(i as u8),
            art::movement(i as u8).idle,
            art::movement(i as u8).attack,
            art::movement(i as u8).millis
        )
        .unwrap();
    }
    for (i, name) in TIERS.iter().enumerate() {
        writeln!(s, "t\t{name}\t{}\t#{:06x}", REQUIRED[i], COLORS[i]).unwrap();
    }
    for (id, name) in PARTNER_NAMES.iter().enumerate() {
        let element = if id == 0 {
            ""
        } else {
            ELEMENTS[PARTNER_ELEMENTS[id - 1]]
        };
        writeln!(s, "p\t{name}\t{element}").unwrap();
    }
    for &row in FIRE_WIND {
        let kits = example_kits(row);
        let cast = choreography(kits, armory::fusion(kits, [0; 4]), 5);
        write!(s, "a\t{}", cast.suffix()).unwrap();
        for &(id, role) in row {
            write!(s, "\t{id},{role}").unwrap();
        }
        s.push('\n');
    }
    for combo in COMBOS {
        writeln!(
            s,
            "c\t{}\t{}\t{}",
            combo.name,
            combo.label(),
            combo.elements[0]
        )
        .unwrap();
    }
    for level in std::iter::once(0).chain(MILESTONES) {
        writeln!(s, "l\t{level}\t{}", strike_name(level)).unwrap();
    }
    for name in art::FALL_NAMES {
        writeln!(s, "f\t{name}").unwrap();
    }
    publish(s.into_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn story_image(index: usize) -> *const u8 {
    let scene = armory::STORIES.get(index).unwrap_or(&armory::STORIES[0]);
    publish(art::story_scene(scene.illustration))
}

#[unsafe(no_mangle)]
pub extern "C" fn motion(role: u8, time: f32, phase: f32) -> *const u8 {
    publish(art::role_motion(role, time, phase))
}
#[unsafe(no_mangle)]
pub extern "C" fn figure(role: u8) -> *const u8 {
    publish(art::role_figure(role))
}

#[unsafe(no_mangle)]
pub extern "C" fn icon(id: u8, role: bool, effort: usize) -> *const u8 {
    publish(if role {
        art::role_icon(id)
    } else {
        art::mastery_icon(id, armory::mastery(effort))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn journey(weapon: u8, role: u8, effort: usize) -> *const u8 {
    let kit = Loadout::new(weapon, role).with_effort(effort);
    publish(art::journey_scene(actors().lineup[0][0].unwrap(), kit))
}

#[unsafe(no_mangle)]
pub extern "C" fn equip(slot: usize, id: u8, role: u8, partner: u8, effort: usize) {
    if slot >= 4 {
        return;
    }
    SQUAD.with_borrow_mut(|squad| {
        let has_kit =
            (id as usize) < armory::WEAPONS.len() && (role as usize) < armory::ROLES.len();
        if !has_kit && slot != 0 {
            squad.kits[0][slot] = Loadout::EMPTY;
            squad.lineup[0][slot] = None;
            squad.styles[0][slot] = [0; 3];
        } else {
            squad.kits[0][slot] = if has_kit {
                Loadout::new(id, role)
            } else {
                Loadout::default()
            }
            .with_effort(effort);
            squad.lineup[0][slot] = Some(art::role_face(squad.kits[0][slot].role));
            squad.styles[0][slot][2] = art::companion_form(partner, 1);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn fusion() -> usize {
    SQUAD.with_borrow(|s| s.fusion(0))
}

// The elemental gallery may override the affinities. All other choices still
// come from the active squad, exactly as in the classroom renderer.
fn selected_combo(recipe: usize) -> usize {
    if recipe < armory::COMBOS.len() {
        recipe
    } else {
        fusion()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn combo_info(level: u16, recipe: usize) -> *const u8 {
    let combo = selected_combo(recipe);
    let plan = SQUAD.with_borrow(|s| armory::choreography(s.kits[0], combo, level));
    publish(format!("{}\t{}", plan.title(), plan.description()).into_bytes())
}

#[unsafe(no_mangle)]
pub extern "C" fn votes(element: usize) -> u8 {
    SQUAD.with_borrow(|s| {
        armory::affinities(s.kits[0], s.styles[0].map(|style| style[2]))
            .get(element)
            .copied()
            .unwrap_or_default()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn preview_phase(level: u16) -> f32 {
    armory::preview_phase(level)
}

#[unsafe(no_mangle)]
pub extern "C" fn duration(level: u16, fall: i32) -> f64 {
    if fall >= 0 {
        art::FALL_AT - art::BEAT * 2. + art::FALL
    } else {
        armory::duration(level)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn draw(level: u16, recipe: usize, fall: i32, age: f64) -> *const u8 {
    let release = art::FALL_AT - art::BEAT * 2.;
    let cue = if fall >= 0 {
        if age < release {
            Cue::Battle(2, 0, (age / art::BEAT) as f32)
        } else {
            Cue::Fall {
                loser: 1,
                variant: fall as usize,
                u: ((age - release) / art::FALL).min(1.) as f32,
            }
        }
    } else {
        Cue::Volley {
            team: 0,
            level,
            combo: selected_combo(recipe),
            u: (age / armory::duration(level)).clamp(0., 1.) as f32,
        }
    };
    SQUAD.with_borrow(|s| {
        publish(art::armed_scene(
            age as f32,
            &Default::default(),
            &Default::default(),
            s,
            Some(cue),
        ))
    })
}
