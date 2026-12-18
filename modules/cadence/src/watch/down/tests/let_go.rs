//! A realm asked no more: a machine it listed beside a realm still asked
//! is read again by that one, and a machine only it listed is let go at
//! once, where one a realm asked stops listing is remembered.

use super::*;

#[test]
fn a_realm_not_answering_leaves_its_machines_unread_and_one_let_go_doesnt() {
    let mut told = Told::default();
    let personal = Seen {
        realm: "personal".into(),
        ..one("yonder", Reading::Ready, true)
    };
    let both = ["work".to_owned(), "personal".to_owned()];
    due(
        &[one("yonder", Reading::Down, false), personal],
        &both,
        &both,
        &mut told,
        NOW,
    );
    let read = [one("yonder", Reading::Down, false)];
    for minutes in (5..=30).step_by(5) {
        assert!(
            due(&read, &both, &work(), &mut told, NOW + minutes * 60).is_empty(),
            "a machine the realm reaching it didn't read was told at {minutes} min"
        );
    }
    // A realm no longer asked is let go, and the machine read again.
    let mut told = Told::default();
    due(
        &[one("yonder", Reading::Down, false), personal_ready()],
        &both,
        &both,
        &mut told,
        NOW,
    );
    due(&read, &work(), &work(), &mut told, NOW + 5 * 60);
    assert_eq!(
        due(&read, &work(), &work(), &mut told, NOW + 15 * 60).len(),
        1,
        "a realm no longer asked left its machine unread"
    );
    due(&[], &work(), &work(), &mut told, NOW + FORGET + 45 * 60);
    assert!(
        told.machines.is_empty(),
        "a machine no realm lists was kept"
    );
}

/// `machine` as the personal realm reads it, with a session busy.
fn far(machine: &str, reading: Reading) -> Seen {
    Seen {
        realm: "personal".into(),
        ..one(machine, reading, true)
    }
}

/// What's due at `now` with each realm `asked` answering, told to
/// everyone without a fault, as a tick does.
fn tick(told: &mut Told, now: i64, seen: &[Seen], asked: &[String]) -> Vec<Tell> {
    let tells = due(seen, asked, asked, told, now);
    let sent: Result<(), ()> = tell(&tells, told, "ORCH", |_| None, |_| Some(7), |_, _| Ok(()));
    assert_eq!(sent, Ok(()), "a send that couldn't fail failed");
    tells
}

/// Until 18 December a machine was handed each realm it was in, and kept
/// a spell for every machine of a realm it only also joined. Handed its
/// home realm alone, it lets each go on its first tick, the one told down
/// too, and says nothing of it: its coming back is the other realm's to
/// tell. A machine both realms listed is kept by the one still asked.
#[test]
fn a_machine_only_a_realm_asked_no_more_listed_is_let_go_at_once_and_unsaid() {
    let both = ["work".to_owned(), "personal".to_owned()];
    let ready = [
        one("skiff", Reading::Ready, false),
        far("skiff", Reading::Ready),
        one("yonder", Reading::Ready, false),
    ];
    let seen = |dory: Reading| [&ready[..], &[far("dory", dory)]].concat();
    let mut told = Told::default();
    tick(&mut told, NOW, &seen(Reading::Ready), &both);
    tick(&mut told, NOW + 5 * 60, &seen(Reading::Down), &both);
    let down = tick(&mut told, NOW + 15 * 60, &seen(Reading::Down), &both);
    assert_eq!(
        down.iter().map(Tell::machine).collect::<Vec<_>>(),
        ["dory"],
        "the other realm's machine wasn't told down while its realm was asked"
    );
    assert!(
        told.machines["dory"].told && told.machines["dory"].notice == Some(7),
        "its going down wasn't kept as told"
    );
    // Handed the home realm alone, where one of its machines isn't listed.
    let home = [one("skiff", Reading::Ready, false)];
    let after = tick(&mut told, NOW + 20 * 60, &home, &work());
    assert!(
        after.is_empty(),
        "something was told of a realm asked no more: {after:?}"
    );
    assert_eq!(
        told.machines.keys().collect::<Vec<_>>(),
        ["skiff", "yonder"],
        "a machine only the realm asked no more listed was kept, or one the realm still \
         asked lists or listed until now wasn't"
    );
    assert_eq!(
        told.machines["skiff"].realms,
        BTreeSet::from(["work".to_owned()]),
        "a machine both listed was still kept as the other realm's"
    );
    let later = tick(&mut told, NOW + 25 * 60, &home, &work());
    assert!(
        later.is_empty(),
        "something was told on the tick after: {later:?}"
    );
}
