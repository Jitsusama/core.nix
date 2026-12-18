//! Cases of an answer to what a rehearsal asks, on the daemon's own
//! socket: refused each surface of the person's, taken from a hand on
//! the road his own answer takes, and handed its session later as a
//! rehearsal's (wants/rehearsed.rs). In a file of their own since
//! `main_pressed_tests.rs` is near its length.

use std::collections::HashMap;
use std::io::ErrorKind;

use agents::session::Session;
use agents::wants::rehearsed::{self, Rehearsals};

use super::*;

/// Noon on 18 December, as a want says its start and in milliseconds.
const AT: &str = "2026-12-18T12:00:00.000Z";
const NOON: i64 = 1_797_595_200_000;

/// A proof that says its connection is none of its surface's, each as
/// the daemon's own proofs say it.
const NO_SHELL: Proof = |_| Err(agents::asker::REFUSED.to_string());
const NO_SITES: Proof = |_| Err(agents::asker::NOT_THE_SITES.to_string());
const NO_PORTAL: Proof = |_| Err(agents::asker::UNPROVED.to_string());

/// SKIFF's ask as a rehearsal's record, as the making makes it; said
/// of an unheard session where `unheard`.
fn skiffs(unheard: bool) -> Value {
    let row = json!({"key": "session:a", "standing": "running", "rehearsal": true,
        "presence": {"addresses": ["SKIFF"], "wants": {"kind": "question",
            "said": "Which tide?", "since": AT, "rehearsal": true,
            "ask": {"choices": [{"value": "ebb", "label": "Ebb"}]}}}});
    let mut made = rehearsed::records(&[Session(&row)], 0);
    let mut record = made.pop().expect("a rehearsal's record");
    if unheard {
        record["unheard"] = json!(true);
    }
    record
}

/// The daemon's socket stood up under `name`, each proof as `by`
/// gives it, holding SKIFF's ask as a rehearsal's.
fn stood_asked(name: &str, by: (Proof, Proof, Proof), unheard: bool) -> Stood {
    let (shell, sites, portal) = by;
    let stood = stood_by(name, (Some(shell), sites, portal), Wants::default());
    let record = skiffs(unheard);
    let _ = stood
        .rehearsals
        .hold_rehearsed([&record].into_iter(), &[], NOON);
    stood
}

/// What the loop was told of a rehearsal, by the name of each thing
/// told, and whether it was told to keep or take an answer as his.
fn told_of(heard: &mpsc::Receiver<Heard>) -> (Vec<&'static str>, bool) {
    let told: Vec<Heard> = heard.try_iter().collect();
    let his = |one: &Heard| matches!(one, Heard::KeptAnswer(..) | Heard::WantTaken(..));
    let rehearsed = told.iter().filter_map(|one| match one {
        Heard::Rehearsed(inner) => Some(inner.name()),
        _ => None,
    });
    (rehearsed.collect(), told.iter().any(his))
}

/// The answer a hand, or a key, gives SKIFF's ask.
fn answer() -> Value {
    json!({"id": 1, "ask": "answer", "address": "SKIFF", "value": "ebb", "keyed": true})
}

/// An answer to what a rehearsal asks from the shell, the sites'
/// server or a portal is refused on the daemon's socket, whichever
/// says it and whether its session is heard: nothing is kept, the node
/// is asked nothing, and the loop is told nothing. A key of the
/// person's answers what he is asked, and a rehearsal's ask is none
/// of it.
#[test]
fn the_daemons_socket_refuses_a_surfaces_answer_to_what_a_rehearsal_asks() {
    let yes: Proof = |_| Ok(());
    let surfaces = [
        ("shell", (yes, NO_SITES, NO_PORTAL), "the launcher"),
        ("sites", (NO_SHELL, yes, NO_PORTAL), "a page"),
        ("portal", (NO_SHELL, NO_SITES, yes), "a portal"),
    ];
    for (name, by, surface) in surfaces {
        for unheard in [true, false] {
            let Stood {
                folder,
                node,
                socket,
                heard,
                ..
            } = stood_asked(&format!("rehearsed-{name}-{unheard}"), by, unheard);
            let answered = asked_alone(&socket, &answer());
            node.set_nonblocking(true)
                .expect("a node that doesn't wait");
            let asked = node.accept().map(|_| ()).map_err(|why| why.kind());
            let _ = std::fs::remove_dir_all(&folder);
            assert_eq!(
                answered["error"],
                json!({"code": "refused", "message": format!(
                    "a rehearsal's want is answered by a hand alone, and this came from \
                     {surface}, so it wasn't sent: answer it from a program that is no \
                     launcher, page or portal of the person's")}),
                "{name}, unheard {unheard}: {answered}"
            );
            assert_eq!(
                (asked, told_of(&heard), heard.try_iter().count()),
                (Err(ErrorKind::WouldBlock), (Vec::new(), false), 0),
                "{name}, unheard {unheard}: as (the node asked, what the loop was told of a \
                 rehearsal and of an answer of his, what else it was told)"
            );
        }
    }
}

/// A hand's answer to a rehearsal's ask whose session is unheard is
/// kept, and the loop is told to keep it as a rehearsal's and never as
/// his: the keep of his asks would else take it for an answer of his.
#[test]
fn the_daemons_socket_keeps_a_hands_answer_to_an_unheard_rehearsal() {
    let by = (NO_SHELL, NO_SITES, NO_PORTAL);
    let Stood {
        folder,
        socket,
        heard,
        ..
    } = stood_asked("rehearsed-kept", by, true);
    let answered = asked_alone(&socket, &answer());
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(answered["kept"], "SKIFF", "{answered}");
    assert_eq!(
        told_of(&heard),
        (vec!["kept-answer"], false),
        "as (what the loop was told of a rehearsal, whether it was told of his)"
    );
}

/// A hand's answer to a rehearsal's ask whose session is heard is
/// steered through the node as his own is, naming no surface, and the
/// loop is told which want the node took as a rehearsal's.
#[test]
fn the_daemons_socket_steers_a_hands_answer_to_a_heard_rehearsal() {
    let by = (NO_SHELL, NO_SITES, NO_PORTAL);
    let Stood {
        folder,
        node,
        socket,
        heard,
        ..
    } = stood_asked("rehearsed-steered", by, false);
    let standing_in = thread::spawn(move || either_asked(&node));
    let answered = asked_alone(&socket, &answer());
    let (first, ask) = standing_in.join().expect("the node stood in");
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains(r#""hello""#),
        "a hand's answer didn't go through the node's interface, naming no surface: {first}"
    );
    assert_eq!(
        (
            &ask["address"],
            &ask["steer"]["want"],
            &ask["steer"]["value"]
        ),
        (
            &json!("SKIFF"),
            &json!(format!("question@{AT}")),
            &json!("ebb")
        ),
        "the steer isn't the answer to its ask: {ask}"
    );
    assert_eq!(
        answered["steered"],
        json!({"machine": "here"}),
        "{answered}"
    );
    assert_eq!(
        told_of(&heard),
        (vec!["want-taken"], false),
        "as (what the loop was told of a rehearsal, whether it was told of his)"
    );
}

/// An answer to an ask of his own from a program that is no surface
/// goes on as it ever did, though the daemon holds a rehearsal's ask
/// beside it: only an answer to what a rehearsal asks is the hand's.
#[test]
fn an_answer_to_an_ask_of_his_own_is_never_taken_as_a_rehearsals() {
    let by = (Some(NO_SHELL), NO_SITES, NO_PORTAL);
    let his = Wants::default();
    let want = json!({"kind": wants::KIND, "address": "DORY", "unheard": true,
        "answers": {"want": "which", "choices": [{"value": "ebb"}]}});
    let _ = his.hold([&want].into_iter(), 0);
    let Stood {
        folder,
        socket,
        heard,
        rehearsals,
        ..
    } = stood_by("rehearsed-his", by, his);
    let _ = rehearsals.hold_rehearsed([&skiffs(true)].into_iter(), &[], NOON);
    let mut to_dory = answer();
    to_dory["address"] = json!("DORY");
    let answered = asked_alone(&socket, &to_dory);
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(answered["kept"], "DORY", "{answered}");
    let told: Vec<Heard> = heard.try_iter().collect();
    assert!(
        told.iter().any(|one| matches!(one, Heard::KeptAnswer(..)))
            && !told.iter().any(|one| matches!(one, Heard::Rehearsed(_))),
        "his answer wasn't told the loop as his"
    );
}

/// A hand's answer kept for a rehearsal's ask is handed the node once
/// its session says the ask again, as his own is, and the loop hears
/// how that went as a rehearsal's: heard as his, the keep of his asks
/// would be told an answer was handed for an ask it never held.
#[test]
fn a_hands_answer_kept_is_handed_its_session_as_a_rehearsals() {
    let asked = skiffs(false);
    let unheard = |_: &str| wants::kept::Heard::Unheard;
    let mut kept = wants::kept::Kept::default();
    let _ = kept.heard(std::slice::from_ref(&asked), unheard, NOON);
    let _ = kept.heard(&[], unheard, NOON + 1);
    let hands = json!({"want": format!("question@{AT}"), "value": "ebb"});
    assert!(
        kept.answered("SKIFF", &hands, NOON + 2),
        "a hand's answer wasn't kept"
    );
    let _ = kept.heard(&[], unheard, NOON + 4);
    let _ = kept.heard(std::slice::from_ref(&asked), unheard, NOON + 5);
    let mut rehearsals = Rehearsals::default();
    rehearsals.stand_in(&mut kept, &mut HashMap::new());
    let inputs = Inputs {
        rehearsals,
        ..Inputs::default()
    };
    let folder =
        std::env::temp_dir().join(format!("agents-rehearsed-given-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
    let at_node = folder.join("node.sock");
    let node = UnixListener::bind(&at_node).expect("a node's socket");
    let standing_in = thread::spawn(move || either_asked(&node));
    let (to, gave) = mpsc::channel();
    give_kept(&inputs, Some(&at_node), &to, NOON + 5);
    let (first, steer) = standing_in.join().expect("the node stood in");
    let went = gave.recv_timeout(std::time::Duration::from_secs(10));
    let _ = std::fs::remove_dir_all(&folder);
    assert!(
        first.contains("SKIFF") || steer.to_string().contains("SKIFF"),
        "the node wasn't handed the answer for its session: {first} {steer}"
    );
    assert!(
        matches!(&went, Ok(Heard::Rehearsed(inner)) if matches!(**inner, Heard::WantGiven(..))),
        "the loop wasn't told how handing it went as a rehearsal's"
    );
}

/// A want of his, served of an unheard session at SKIFF's address,
/// the one a rehearsal's ask is held under: sessions of one hypha
/// share an address.
fn his_at_skiffs() -> Wants {
    let his = Wants::default();
    let want = json!({"kind": wants::KIND, "address": "SKIFF", "unheard": true,
        "answers": {"want": "which", "choices": [{"value": "ebb"}]}});
    let _ = his.hold([&want].into_iter(), 0);
    his
}

/// His pick on a row of his own is taken as it ever was though a
/// rehearsal's ask stands under the same address, whether the pick
/// names his want or none: told apart by the address alone, it was
/// refused him as a rehearsal's, neither kept nor sent, for as long
/// as both stood.
#[test]
fn his_pick_reaches_his_want_though_a_rehearsal_asks_under_its_address() {
    let shell: Proof = |_| Ok(());
    let picks = [
        ("rehearsed-beside-named", Some("which")),
        ("rehearsed-beside-unnamed", None),
    ];
    for (name, named) in picks {
        let by = (Some(shell), NO_SITES, NO_PORTAL);
        let stood = stood_by(name, by, his_at_skiffs());
        let held = [skiffs(true)];
        let _ = stood.rehearsals.hold_rehearsed(held.iter(), &[], NOON);
        let mut pick = answer();
        if let Some(named) = named {
            pick["want"] = json!(named);
        }
        let answered = asked_alone(&stood.socket, &pick);
        let _ = std::fs::remove_dir_all(&stood.folder);
        assert_eq!(answered["kept"], "SKIFF", "naming {named:?}: {answered}");
        assert_eq!(
            told_of(&stood.heard),
            (vec![], true),
            "naming {named:?}, as (what the loop was told of a rehearsal, whether of his)"
        );
    }
}

/// With both standing under one address, an answer from a program
/// that is no surface goes by the want it names: the rehearsal's
/// takes the hand's road, and his own is his as it ever was, so a
/// rehearsal swallows no program's answer to what he is asked.
#[test]
fn a_programs_answer_beside_a_rehearsal_goes_by_the_want_it_names() {
    let theirs = format!("question@{AT}");
    let named = [
        (
            "rehearsed-by-want-theirs",
            theirs.as_str(),
            (vec!["kept-answer"], false),
        ),
        ("rehearsed-by-want-his", "which", (vec![], true)),
    ];
    for (name, want, told) in named {
        let by = (Some(NO_SHELL), NO_SITES, NO_PORTAL);
        let stood = stood_by(name, by, his_at_skiffs());
        let held = [skiffs(true)];
        let _ = stood.rehearsals.hold_rehearsed(held.iter(), &[], NOON);
        let mut hands = answer();
        hands["want"] = json!(want);
        let answered = asked_alone(&stood.socket, &hands);
        let _ = std::fs::remove_dir_all(&stood.folder);
        assert_eq!(answered["kept"], "SKIFF", "naming {want}: {answered}");
        assert_eq!(
            told_of(&stood.heard),
            told,
            "naming {want}, as (what the loop was told of a rehearsal, whether of his)"
        );
    }
}

/// With both standing under one address, an answer that names no
/// want, from a program that is no surface, is refused on the
/// daemon's socket and the loop told nothing: passed to his road, a
/// driver's words reached a real session as his answer.
#[test]
fn a_programs_answer_naming_no_want_beside_both_is_sent_to_neither() {
    let by = (Some(NO_SHELL), NO_SITES, NO_PORTAL);
    let stood = stood_by("rehearsed-beside-nameless", by, his_at_skiffs());
    let held = [skiffs(true)];
    let _ = stood.rehearsals.hold_rehearsed(held.iter(), &[], NOON);
    let answered = asked_alone(&stood.socket, &answer());
    let _ = std::fs::remove_dir_all(&stood.folder);
    assert_eq!(answered["error"]["code"], "refused", "{answered}");
    assert_eq!(
        told_of(&stood.heard),
        (vec![], false),
        "as (what the loop was told of a rehearsal, whether of his)"
    );
}
