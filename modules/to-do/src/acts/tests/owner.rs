//! What acts/owner.rs holds: a to-do's owner is owed the word that he
//! cleared it, not done, once and again where the same is said anew;
//! the word that he took the clear back, only where the clear was
//! told, and then owed as the clear is; the session that has the
//! hypha loaded in an ended owner's place; what is still owed through
//! a start; the counts of those owed; and what is let go for room,
//! never one whose to-do is still told, and never uncounted.

use super::*;
use crate::tells::tests::Stood;

/// Nothing he said in his file.
fn none() -> Settled {
    Settled::default()
}

/// The acts over `folder`, told the three to-dos, keeping his word in
/// `settled.json` there and his clears on far to-dos in `cleared.json`,
/// with `stood` telling their owners.
fn owning(folder: &Path, stood: &Stood) -> Arc<Acts> {
    let (acts, _) = told_both(&folder.join("settled.json"));
    acts.clearing(folder.join("cleared.json"));
    acts.telling(Arc::clone(&stood.tells));
    acts
}

/// His act `act` on the far to-do as SKIFF's first saying shows it,
/// taken, and the to-dos told after it as `afar` says them.
fn acted(acts: &Arc<Acts>, act: &str, afar: &Afar) {
    let shown = shown();
    let named = Some((SKIFF, shown.as_str()));
    assert_eq!(
        asked(acts, act, "Q:far", named),
        (json!(true), Value::Null),
        "his {act} on the far to-do is taken"
    );
    told_of(acts, &both(), &none(), afar);
}

/// Which session each word the hand was given went to, on which to-do,
/// of which saying, and whether it said a clear taken back.
fn sent(stood: &Stood) -> Vec<(String, String, u64, bool)> {
    let given = stood.given().into_iter();
    let each = given.map(|(word, back)| (word.address, word.key, word.raised, back));
    each.collect()
}

/// A word on the far to-do's saying `raised`, sent to `address`.
fn word(address: &str, raised: u64, back: bool) -> (String, String, u64, bool) {
    (address.to_owned(), "Q:far".to_owned(), raised, back)
}

/// The hourly lines where `clears` clears and `backs` clears taken
/// back are owed their owner, and none was let go for room.
fn counted(clears: u32, backs: u32) -> Vec<String> {
    vec![
        format!("<6>todo: clears owed their owner: {clears}"),
        format!("<6>todo: clears taken back owed their owner: {backs}"),
        "<6>todo: clears owed their owner let go for room: 0".to_owned(),
    ]
}

#[test]
fn his_clear_on_a_far_to_do_is_owed_its_owner_as_cleared_and_told_once() {
    let folder = tempfile::tempdir().unwrap();
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    acted(&acts, "clear", &afar());
    assert_eq!(
        acts.owed_owners(),
        counted(1, 0),
        "owed from the telling after the act, and counted"
    );
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        [word("SKIFF1", 1, false)],
        "the session that says it is sent his clear on that saying, and no done"
    );
    told_of(&acts, &both(), &none(), &afar());
    let file = kept(&folder.path().join("cleared.json"));
    let owner = &file["owners"][0];
    assert_eq!(
        (&owner["key"], &owner["of"], &owner["told"]),
        (&json!("Q:far"), &json!(SKIFF), &json!(true)),
        "once handed over it is written as told beside his clear"
    );
    told_of(&acts, &both(), &none(), &afar());
    assert_eq!(
        (
            stood.turned_after(3600),
            sent(&stood).len(),
            acts.owed_owners()
        ),
        (Vec::new(), 1, counted(0, 0)),
        "and is told no more however often its to-do is told cleared"
    );
}

#[test]
fn the_same_said_anew_stays_cleared_and_its_owner_is_told_cleared_again() {
    let folder = tempfile::tempdir().unwrap();
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    acted(&acts, "clear", &afar());
    stood.turned_after(0);
    let anew = afar_as(saying(SKIFF, 2));
    let told = told_of(&acts, &both(), &none(), &anew);
    assert_eq!(
        told["to-do:Q:far"]["state"], "cleared",
        "said anew in the same words, it stays cleared"
    );
    assert_eq!(
        stood.turned_after(0),
        [
            "<6>todo: \"Q:far\" was said anew, the same, and stays cleared",
            "<6>todo: the session SKIFF1 was told he cleared \"Q:far\", not done"
        ],
        "the journal is told one line of it, and its owner is told again"
    );
    assert_eq!(
        sent(&stood),
        [word("SKIFF1", 1, false), word("SKIFF1", 2, false)],
        "as cleared, on the saying it says now"
    );
    told_of(&acts, &both(), &none(), &anew);
    assert_eq!(
        (stood.turned_after(3600), sent(&stood).len()),
        (Vec::new(), 2),
        "and once for each saying"
    );
}

#[test]
fn a_clear_taken_back_is_told_its_owner_only_where_the_clear_was_told() {
    let folder = tempfile::tempdir().unwrap();
    let stood = Stood::refusing();
    let acts = owning(folder.path(), &stood);
    acted(&acts, "clear", &afar());
    stood.turned_after(0);
    acted(&acts, "clearBack", &afar());
    assert_eq!(
        (
            stood.tells.owed(),
            stood.turned_after(3600),
            sent(&stood).len()
        ),
        (Vec::new(), Vec::new(), 1),
        "a clear its owner never heard of is owed no more once taken back, and its \
         taking back is told nobody"
    );

    let folder = tempfile::tempdir().unwrap();
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    acted(&acts, "clear", &afar());
    stood.turned_after(0);
    told_of(&acts, &both(), &none(), &afar());
    acted(&acts, "clearBack", &afar());
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        [word("SKIFF1", 1, false), word("SKIFF1", 1, true)],
        "one its owner was told of is told taken back"
    );
    told_of(&acts, &both(), &none(), &afar());
    let file = kept(&folder.path().join("cleared.json"));
    assert_eq!(
        (&file["owners"], acts.owed_owners()),
        (&json!([]), counted(0, 0)),
        "and once that is handed over nothing of it is kept or counted as owed"
    );
}

/// The acts over `folder` with `stood` telling owners, after a daemon
/// before them kept his clear on the far to-do there and told its
/// owner of it.
fn after_a_clear_told(folder: &Path, stood: &Stood) -> Arc<Acts> {
    let handing = Stood::handing();
    let before = owning(folder, &handing);
    acted(&before, "clear", &afar());
    handing.turned_after(0);
    told_of(&before, &both(), &none(), &afar());
    drop(before);
    let acts = owning(folder, stood);
    told_of(&acts, &both(), &none(), &afar());
    acts
}

#[test]
fn a_clear_taken_back_stays_owed_its_owner_until_told_and_through_a_start() {
    let folder = tempfile::tempdir().unwrap();
    let unreached = Stood::refusing();
    let acts = after_a_clear_told(folder.path(), &unreached);
    acted(&acts, "clearBack", &afar());
    for _ in 0..=crate::tells::SENDS {
        unreached.turned_after(600);
        told_of(&acts, &both(), &none(), &afar());
    }
    let owner = kept(&folder.path().join("cleared.json"))["owners"][0].clone();
    assert_eq!(
        (
            unreached.tells.owed().len(),
            (&owner["key"], &owner["back"], &owner["told"]),
            acts.owed_owners()
        ),
        (
            1,
            (&json!("Q:far"), &json!(true), &json!(false)),
            counted(0, 1)
        ),
        "past the sixth send it is owed still, kept as owed and counted"
    );
    drop(acts);

    let stood = Stood::handing();
    let after = owning(folder.path(), &stood);
    told_of(&after, &both(), &none(), &afar());
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        [word("SKIFF1", 1, true)],
        "a daemon started after sends it, from what the file holds"
    );
    told_of(&after, &both(), &none(), &afar());
    told_of(&after, &both(), &none(), &afar());
    let file = kept(&folder.path().join("cleared.json"));
    assert_eq!(
        (
            &file["owners"],
            after.owed_owners(),
            stood.turned_after(3600),
            sent(&stood).len()
        ),
        (&json!([]), counted(0, 0), Vec::new(), 1),
        "and once handed over it is kept, counted and sent no more"
    );
}

#[test]
fn one_cleared_again_while_its_taking_back_is_owed_is_owed_cleared_alone() {
    let folder = tempfile::tempdir().unwrap();
    let unreached = Stood::refusing();
    let acts = after_a_clear_told(folder.path(), &unreached);
    acted(&acts, "clearBack", &afar());
    unreached.turned_after(0);
    acted(&acts, "clear", &afar());
    let owed: Vec<bool> = (unreached.tells.owed().into_iter())
        .map(|(_, back)| back)
        .collect();
    assert_eq!(
        (owed, acts.owed_owners()),
        (vec![false], counted(1, 0)),
        "his last word is the clear, so its owner is owed that and no taking back"
    );
}

#[test]
fn one_whose_session_has_ended_is_owed_the_session_that_has_its_hypha_loaded() {
    let folder = tempfile::tempdir().unwrap();
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    told_of(&acts, &both(), &none(), &ended());
    acted(&acts, "clear", &ended());
    assert_eq!(
        (stood.turned_after(600), sent(&stood), acts.owed_owners()),
        (Vec::new(), Vec::new(), counted(1, 0)),
        "while no session has its hypha loaded it is sent nowhere, and stays owed"
    );
    let holds = Holds::from([("Q".to_owned(), "TERN22".to_owned())]);
    acts.pass_on(&ended(), &holds);
    told_of(&acts, &both(), &none(), &ended());
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        [word("TERN22", 1, false)],
        "the session that loads the hypha next is told his clear on it"
    );
}

#[test]
fn a_clear_still_owed_its_owner_is_owed_again_by_a_daemon_started_after() {
    let folder = tempfile::tempdir().unwrap();
    let unreached = Stood::refusing();
    let acts = owning(folder.path(), &unreached);
    acted(&acts, "clear", &afar());
    unreached.turned_after(0);
    drop(acts);

    let stood = Stood::handing();
    let after = owning(folder.path(), &stood);
    told_of(&after, &both(), &none(), &afar());
    stood.turned_after(0);
    assert_eq!(
        sent(&stood),
        [word("SKIFF1", 1, false)],
        "one not handed over before the daemon stopped is sent by the one started \
         after, from what the file beside his clear holds"
    );
    told_of(&after, &both(), &none(), &afar());
    drop(after);

    let stood = Stood::handing();
    let last = owning(folder.path(), &stood);
    told_of(&last, &both(), &none(), &afar());
    assert_eq!(
        (stood.turned_after(0), sent(&stood)),
        (Vec::new(), Vec::new()),
        "and one handed over is told no more by a daemon started after that"
    );
}

#[test]
fn what_an_owner_is_owed_is_let_go_for_room_last_and_counted_and_never_of_a_to_do_still_told() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("cleared.json");
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    acted(&acts, "clear", &afar());
    stood.turned_after(0);
    told_of(&acts, &both(), &none(), &afar());
    drop(acts);
    // After the far to-do's, the longest kept: 258 of to-dos told no
    // longer, the first told its clear, the second owed it, the third
    // owed its taking back, and the rest owed theirs.
    let mut file = kept(&path);
    let owners = file["owners"]
        .as_array_mut()
        .expect("the owners are listed");
    for count in 0..258_u64 {
        owners.push(
            json!({"key": format!("Q:old{count}"), "of": SKIFF, "saying": "1",
            "at": count + 2, "back": count == 2, "told": count == 0}),
        );
    }
    fs::write(&path, file.to_string()).unwrap();

    let stood = Stood::handing();
    let after = owning(folder.path(), &stood);
    told_of(&after, &both(), &none(), &afar());
    let file = kept(&path);
    let owners = file["owners"].as_array().expect("the owners are listed");
    let stands = |key: &str| owners.iter().any(|one| one["key"] == key);
    assert_eq!(
        (
            owners.len(),
            ["Q:far", "Q:old0", "Q:old1", "Q:old2", "Q:old3"].map(stands)
        ),
        (256, [true, false, false, false, true]),
        "past 256, one whose to-do is still told is never let go, one that owes \
         nothing goes first, and then the longest owed"
    );
    assert_eq!(
        stood.turned_after(0),
        [
            "<4>todo: his clear on \"Q:old1\" was let go for room before its owner, the \
             session SKIFF1, was told",
            "<4>todo: his taking back of his clear on \"Q:old2\" was let go for room \
             before its owner, the session SKIFF1, was told"
        ],
        "the journal is told one line of each word of his let go undelivered, and \
         none of the one that owed nothing"
    );
    let let_go = |lines: Vec<String>| lines.last().cloned();
    assert_eq!(
        [let_go(after.owed_owners()), let_go(after.owed_owners())],
        [
            Some("<4>todo: clears owed their owner let go for room: 2".to_owned()),
            Some("<6>todo: clears owed their owner let go for room: 0".to_owned())
        ],
        "and they are counted in the hour they were let go, and not in the next"
    );
}

#[test]
fn his_clear_on_the_folders_to_do_is_told_the_session_that_raised_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let stood = Stood::handing();
    let acts = owning(folder.path(), &stood);
    let raised = |at: &str| {
        in_file(&format!(
            r#"{{"quest":"Q","items":[
            {{"id":"own","title":"Raised here","ready":true,"raisedAt":"{at}",
             "owner":{{"address":"HOME01","session":"s-home"}}}},
            {{"id":"home","title":"The folder's","ready":true}}]}}"#
        ))
    };
    let first = raised("2026-12-01T00:00:00.000Z");
    told_of(&acts, &first, &none(), &Afar::new());
    for item in ["Q:own", "Q:home"] {
        let taken = asked(&acts, "clear", item, None);
        assert_eq!(taken, (json!(true), Value::Null), "his clear on {item}");
    }
    told_of(&acts, &first, &filed(&path), &Afar::new());
    stood.turned_after(0);
    let home = |raised: u64| ("HOME01".to_owned(), "Q:own".to_owned(), raised, false);
    assert_eq!(
        sent(&stood),
        [home(0)],
        "the session that raised it is told by the address it gives, and one that \
         names no session is told to nobody"
    );
    let anew = raised("2026-12-02T00:00:00.000Z");
    let told = told_of(&acts, &anew, &filed(&path), &Afar::new());
    assert_eq!(
        (
            &told["to-do:Q:own"]["state"],
            stood.turned_after(0).first().map(String::as_str),
            sent(&stood)
        ),
        (
            &json!("cleared"),
            Some("<6>todo: \"Q:own\" was said anew, the same, and stays cleared"),
            vec![home(0), home(0)]
        ),
        "raised anew asking the same, it stays cleared and its session is told again"
    );
}

#[test]
fn with_nothing_to_tell_owners_by_no_clear_is_counted_as_owed() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    acts.clearing(folder.path().join("cleared.json"));
    acted(&acts, "clear", &afar());
    assert_eq!(
        (
            acts.owed_owners(),
            kept(&folder.path().join("cleared.json")).get("owners")
        ),
        (Vec::new(), Some(&json!([]))),
        "a daemon that follows no node tells no owner, counts none and keeps none \
         as owed"
    );
}
