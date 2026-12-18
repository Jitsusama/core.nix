//! What acts/home.rs holds of which session has a hypha loaded, of
//! kinds and of the sender's book: a done on the folder's is sent only
//! to a session the node says has its to-do's hypha loaded, and kept
//! in the file, its row done, while its session runs without; one
//! turned back by a session that left the hypha stays his word; the
//! to-dos are told again as a folder's hypha changes hands; a session
//! that says one key from both sides has no done cross kinds; a done
//! owed stands through a raising under the count he answered; dones
//! owed elsewhere leave an ended session's its rest; and one borne on
//! with the book full lets no far done go.

use super::home::{
    KEY, NINE, TEN, done_among, done_held, done_on, elsewhere, folder, held_by, home, item,
    keeping, many, near, round, round_among, round_as, sent, stands,
};
use super::*;
use crate::acts::turned::Receipt;
use crate::owed::MOST;
use crate::sends::tests::Stood;

#[test]
fn a_done_for_a_session_that_runs_without_the_hypha_stays_in_the_file_until_it_has_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("unused");
    *stood.hands.lock().expect("the answer") = Ok(());
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    let other = held_by("ELSE01");
    let told = done_held(&acts, Some(&stood), (&path, &other), &first);
    let marks = ["owed", "resting", "awaiting"].map(|mark| told.get(mark).is_some());
    let away = {
        let journal = acts.journal.lock().unwrap_or_else(PoisonError::into_inner);
        journal.get("away").cloned().unwrap_or_default()
    };
    assert_eq!(
        (&told["state"], marks, sent(&stood)),
        (&json!("done"), [false; 3], vec![]),
        "its session runs with another hypha loaded, so it would turn his done back: \
         the done is sent nowhere, the file keeps it and its row stays done"
    );
    assert!(
        away.contains("the node says no session of that address with the hypha \"Q\" loaded"),
        "and the journal is told why it is not sent: {away:?}"
    );
    round(&acts, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        vec![home(3)],
        "once the node says that session has the hypha loaded, the done is owed it"
    );
    // It leaves the hypha, and turns back the done handed to it before
    // the to-dos are told again.
    acts.pass_on(&Afar::new(), &other);
    let id = stood.named.lock().expect("the ids").last().cloned();
    let why = "nothing here waits for it any more, so nothing took it";
    let turned = Receipt::TurnedBack(why.to_owned());
    acts.receipt("HOME01", &id.unwrap_or_default(), &turned);
    let lines = stood.turned_after(0);
    let told = round_as(&acts, &path, &first, &other);
    assert_eq!(
        (
            kept(&path)["done"].get("Q:near").is_some(),
            &told["state"],
            told.get("turnedBack"),
            lines.iter().any(|line| line.contains("loaded no longer"))
        ),
        (true, &json!("done"), None, true),
        "turned back by a session that has the hypha loaded no longer, his done is no \
         word of that session's on it: the file keeps it, the row stays done and \
         the journal is told: {lines:?}"
    );
    round(&acts, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        vec![home(3), home(3)],
        "and it is owed anew once that session has the hypha loaded again"
    );
}

#[test]
fn a_session_loading_or_leaving_the_hypha_of_a_folders_to_do_has_the_to_dos_told_again() {
    let todos = near(3, NINE, &json!({}));
    let another = Holds::from([("R".to_owned(), "HOME01".to_owned())]);
    for (before, now, moved) in [
        (Holds::new(), held_by("HOME01"), true),
        (held_by("HOME01"), held_by("ELSE01"), true),
        (held_by("HOME01"), Holds::new(), true),
        (held_by("HOME01"), held_by("HOME01"), false),
        (Holds::new(), another, false),
    ] {
        assert_eq!(
            reheld(&before, &now, &todos),
            moved,
            "from {before:?} to {now:?}. His done on the folder's is owed by which \
             session has its to-do's hypha loaded, so that one moving is told, and a \
             hypha no to-do of the folder's is of moving is not"
        );
    }
}

#[test]
fn a_session_that_says_a_key_from_both_sides_has_no_done_cross_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("harbour is out of reach");
    let acts = keeping(&path, Some(&stood));
    // The session HOME01 says the to-do from another machine, under the
    // address, name and count it says the folder's by.
    let far = item("near", 3, NINE, &json!({}));
    let afar = Afar::from([("Q:near".to_owned(), sayer(&far))]);
    let (afield, holds) = (folder(&[far]), held_by("HOME01"));
    round_among(&acts, &path, &afield, &afar, &holds);
    let says = &afar["Q:near"];
    assert_eq!(
        asked(&acts, "done", "Q:near", Some((&says.of, &says.shown()))),
        (json!(true), Value::Null),
        "his done on the far to-do"
    );
    stood.turned_after(61);
    let late = round_among(&acts, &path, &afield, &afar, &holds);
    let told = round(&acts, &path, &near(3, NINE, &json!({})));
    stood.turned_after(0);
    assert_eq!(
        (
            late[KEY]["owed"].is_object(),
            stands(&told),
            told.get("owed"),
            stood.sends.owed().len(),
            path.exists()
        ),
        (true, (&json!("now"), None, None), None, 0, false),
        "his done on a far to-do, owed and late as its session comes to say the key in \
         this machine's folder, is no done on the folder's: that row waits and says \
         nothing owed, the done is owed no longer and no file is written"
    );
    let path = dir.path().join("folders.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let told = round_among(&acts, &path, &afield, &afar, &holds);
    stood.turned_after(0);
    assert_eq!(
        (&told[KEY]["state"], sent(&stood)),
        (&json!("now"), vec![home(3)]),
        "and his done on the folder's, as its session comes to say the key from another \
         machine, is no done on that to-do: its row waits, and nothing more is sent"
    );
}

#[test]
fn a_done_owed_stands_through_a_raising_said_under_the_count_he_answered() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let told = round(&acts, &path, &near(3, TEN, &json!({})));
    stood.turned_after(0);
    assert_eq!(
        (
            stands(&told),
            &kept(&path)["doneOn"]["Q:near"]["raised"],
            sent(&stood)
        ),
        (
            (&json!("done"), None, None),
            &json!(TEN),
            vec![home(3), home(3)]
        ),
        "a session that numbers no saying raises its to-do anew under one count: the \
         folder's row goes by when it was raised, so a done still owed is moved to \
         that raising and sent again, and the row stays done"
    );
}

#[test]
fn dones_owed_sessions_elsewhere_leave_a_folders_ended_session_its_rest() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("harbour is out of reach");
    let acts = keeping(&path, Some(&stood));
    let afield = |at: usize| {
        let mut far = item(&format!("f{at:02}"), 3, NINE, &json!({}));
        far["owner"]["address"] = json!("SKIFF1");
        far["owner"]["session"] = json!("s-skiff");
        far
    };
    let items: Vec<Value> = (0..MOST / 2).map(afield).collect();
    let says = |far: &Value| {
        (
            format!("Q:{}", far["id"].as_str().unwrap_or_default()),
            sayer(far),
        )
    };
    let afar: Afar = items.iter().map(says).collect();
    let gone = json!({"owner": {"address": "HOME01", "session": "s-home", "state": "ended"}});
    let mut todos = folder(&items);
    todos.extend(near(3, NINE, &gone));
    let nobody = Holds::new();
    round_among(&acts, &path, &todos, &afar, &nobody);
    for (key, says) in &afar {
        assert_eq!(
            asked(&acts, "done", key, Some((&says.of, &says.shown()))),
            (json!(true), Value::Null),
            "his done on the far to-do {key}"
        );
    }
    assert_eq!(
        asked(&acts, "done", "Q:near", None),
        (json!(true), Value::Null),
        "his done on the folder's"
    );
    let told = round_among(&acts, &path, &todos, &afar, &nobody);
    assert_eq!(
        (
            stood.sends.owed().len(),
            told[KEY]["resting"]["since"].is_string()
        ),
        (MOST / 2 + 1, true),
        "half the book owed sessions that run elsewhere, none of the folder's resting, \
         a done on the folder's for a session that ended is owed and rests: only \
         the folder's that rest count against its half"
    );
}

#[test]
fn a_done_borne_on_while_the_book_is_full_lets_no_far_done_go() {
    for far_one in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("unused");
        *stood.hands.lock().expect("the answer") = Ok(());
        let acts = keeping(&path, Some(&stood));
        let holds = held_by("HOME01");
        let said = |count: u64| {
            let (one, afar) = if far_one {
                elsewhere(count, &json!({}))
            } else {
                (near(count, NINE, &json!({})), Afar::new())
            };
            let mut todos = many(&json!({}));
            todos.extend(one);
            (todos, afar)
        };
        let (todos, afar) = said(3);
        round_among(&acts, &path, &todos, &afar, &holds);
        let named = afar
            .get("Q:near")
            .map(|says| (says.of.clone(), says.shown()));
        let named = named
            .as_ref()
            .map(|(of, shown)| (of.as_str(), shown.as_str()));
        let done = |key: &str, named| {
            assert_eq!(
                asked(&acts, "done", key, named),
                (json!(true), Value::Null),
                "his done on {key}"
            );
        };
        done("Q:near", named);
        round_among(&acts, &path, &todos, &afar, &holds);
        stood.turned_after(0);
        // Handed over and awaiting its session's word, it is owed no
        // longer; every send after is refused, so the book fills.
        *stood.hands.lock().expect("the answer") = Err("out of reach".to_owned());
        for todo in todos.iter().filter(|todo| todo.key != "Q:near") {
            done(&todo.key, None);
        }
        round_among(&acts, &path, &todos, &afar, &holds);
        stood.turned_after(0);
        let (todos, afar) = said(4);
        let told = round_among(&acts, &path, &todos, &afar, &holds);
        let lines = stood.turned_after(0);
        let owed = stood.sends.owed();
        assert_eq!(
            (
                owed.len(),
                owed.iter().any(|(done, _)| done.key == "Q:near"),
                done_among(&told),
                lines.iter().any(|line| line.contains("was let go")),
            ),
            (MOST, far_one, todos.len(), false),
            "a far one: {far_one}. Said again with the book full, a done handed over is \
             borne on with no far done let go: a far one takes the place of a \
             folder's, and the folder's own is owed once fewer wait, the file keeping \
             it; every row stays done: {lines:?}"
        );
    }
}
