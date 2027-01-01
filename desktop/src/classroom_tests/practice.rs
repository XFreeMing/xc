use super::*;

#[test]
fn practice_card_does_not_offer_binding_in_a_preview() {
    let mut rt = classroom(1600., 900.);
    demo_ranked(&mut rt.state);
    tap(&mut rt, 520., 850.);
    tap(&mut rt, 280., 262.);
    let id = rt.state.members[0].id;
    assert_eq!(rt.state.practice.as_ref().unwrap().history.id, id);
    tap(&mut rt, 310., 752.);
    assert!(rt.state.ask.is_none());
    assert!(rt.state.practice.as_ref().unwrap().code.is_none());
    rt.key(rune::KeyEvent::from(rune::Key::Escape));
    wait(&mut rt);
    assert!(rt.state.practice.is_none());
    assert_eq!(rt.state.screen, Screen::Players);
}

#[test]
fn practice_invitation_and_phone_changes_refresh_without_harming_play() {
    let path = std::env::temp_dir().join(format!("word-army-solo-{}.db", rand::random::<u64>()));
    {
        let mut rt = classroom_at(path.clone(), 1600., 900.);
        let class = rt.state.g.class_id;
        let p = rt.state.db.add_player(class, "小满", [0; 8]).unwrap();
        tap(&mut rt, 520., 850.);
        tap(&mut rt, 280., 262.);
        tap(&mut rt, 310., 752.);
        assert_eq!(rt.state.ask, Some(app::Ask::Invite));
        assert!(!rt.state.db.practice(class, p.id).unwrap().pending);
        tap(&mut rt, 1045., 580.);
        assert!(rt.state.practice.as_ref().unwrap().code.is_some());
        tap(&mut rt, 1440., 60.);
        tap(&mut rt, 280., 262.);
        assert!(rt.state.practice.as_ref().unwrap().code.is_none());
        assert!(rt.state.practice.as_ref().unwrap().history.pending);
        tap(&mut rt, 170., 752.);
        tap(&mut rt, 1045., 580.);
        assert!(rt.state.practice.as_ref().unwrap().code.is_some());

        let phone = rusqlite::Connection::open(&path).unwrap();
        phone
            .execute_batch(include_str!("../../practice.sql"))
            .unwrap();
        phone
            .execute("DELETE FROM practice_codes WHERE player_id=?", [p.id])
            .unwrap();
        phone
            .execute("INSERT INTO practice_bindings VALUES(?,'test')", [p.id])
            .unwrap();
        phone
            .execute("INSERT INTO practice_auto_medals VALUES(?,1)", [p.id])
            .unwrap();
        phone
            .execute(
                "INSERT INTO practice_answers(player_id,question,choice,delta,weapon,played)
             VALUES(?,1,0,10,0,(SELECT played FROM next_answer_order))",
                [p.id],
            )
            .unwrap();
        phone
            .execute(
                "INSERT INTO outfits(player_id,slot,skin,paid,equipped) VALUES(?,0,1,10,1)",
                [p.id],
            )
            .unwrap();
        for _ in 0..5 {
            wait(&mut rt);
        }
        let card = rt.state.practice.as_ref().unwrap();
        assert!(card.code.is_none() && card.history.bound);
        assert_eq!(card.history.attempts, 1);
        assert_eq!(card.history.medals, [1]);
        assert_eq!(rt.state.members[0].style, [1, 0, 0]);
        assert_eq!(rt.state.members[0].effort, 2);
        assert!(rt.state.ranks.is_empty());

        tap(&mut rt, 310., 752.);
        assert_eq!(rt.state.ask, Some(app::Ask::Revoke(true)));
        tap(&mut rt, 1045., 580.);
        assert!(!rt.state.practice.as_ref().unwrap().history.bound);
        tap(&mut rt, 1440., 60.);
        tap(&mut rt, 100., 178.);
        tap(&mut rt, 355., 852.);
        assert_eq!(rt.state.screen, Screen::Play);
        assert!(rt.state.g.turns.is_empty());
        phone
            .execute("UPDATE players SET weapon=37 WHERE id=?", [p.id])
            .unwrap();
        for _ in 0..10 {
            wait(&mut rt);
        }
        assert_eq!(rt.state.captain(0).weapon, 37);
        tap_answer(&mut rt, 0, true);
        phone
            .execute("UPDATE players SET weapon=8 WHERE id=?", [p.id])
            .unwrap();
        for _ in 0..10 {
            wait(&mut rt);
        }
        assert_eq!(rt.state.captain(0).weapon, 37);
        tap_answer(&mut rt, 1, false);
        assert_eq!(rt.state.captain(0).weapon, 8);
        assert_eq!(rt.state.db.journey(class, p.id).unwrap().weapons[37], 1);
    }
    std::fs::remove_file(path).unwrap();
}
