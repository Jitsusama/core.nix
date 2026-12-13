//! Senses a look left out after they were taken, each a case of
//! `super`: said by the look's line alone while they wait, and in one
//! line of their cell's once a look tells and they are taken again
//! ([`super::super::moved`]).

use super::*;

/// A node of skiff's whose cell AAAAAA senses tern's change 12, open
/// to every cell, and skiff's 3 and 4, open to the unfenced alone,
/// and what a gathering judges where the look tells AAAAAA's fence or
/// doesn't.
fn sensing_of_three() -> (Sensing, impl Fn(bool) -> BTreeMap<String, Cell>) {
    let said = [
        format!("{TERN}/12"),
        format!("{SKIFF}/3"),
        format!("{SKIFF}/4"),
    ];
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let sessions = [cell("AAAAAA", "skiff", "idle", &said)];
    let unfenced = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
    let judged = move |told: bool| {
        let shown = if told {
            unfenced.clone()
        } else {
            BTreeMap::new()
        };
        gathered(&sessions, "skiff", &open(), &shown, &unfenced)
    };
    (Sensing::at(None), judged)
}

// A session parked and resumed at home was left out of the look for
// four seconds. The log said eleven times that it no longer sensed
// what it did and, four seconds on, eleven times that it sensed it,
// though each sense's record had waited, set aside, and nothing was
// lowered or newly taken.
#[test]
fn senses_a_look_leaves_out_and_tells_again_are_said_as_waiting_and_taken_again() {
    let (sensing, judged) = sensing_of_three();
    assert_eq!(sensing.keep(judged(true), 1_000).len(), 3, "each is taken");
    assert_eq!(
        sensing.keep(judged(false), 2_000),
        [
            "mycelium: the look at this machine's processes didn't tell the fence of AAAAAA, \
             with 2 senses waiting on it, refused in 30 seconds unless a look tells it first"
        ],
        "left out by a look, the two it shuts wait, said by the look's line alone"
    );
    assert_eq!(
        sensing.keep(judged(true), 6_000),
        [
            "mycelium: a look told the fence of AAAAAA, so 2 senses that waited on it are taken \
          again"
        ],
        "told again, they are said taken again in one line, and none as newly sensed"
    );
    assert_eq!(
        sensing.keep(judged(false), 7_000).len(),
        1,
        "left out once more, the look's line alone is said again"
    );
}

// A session's process most often ends a moment before its presence
// goes, so a look leaves it out first. Its senses waited and, once
// it went, no line said them let go: the log's last word of them was
// that they waited.
#[test]
fn senses_that_wait_as_their_session_goes_are_said_let_go() {
    let (sensing, judged) = sensing_of_three();
    sensing.keep(judged(true), 1_000);
    sensing.keep(judged(false), 2_000);
    assert_eq!(
        sensing.keep(BTreeMap::new(), 3_000),
        [
            format!("mycelium: AAAAAA no longer senses {TERN}/12 (sense@0)"),
            "mycelium: 2 senses of AAAAAA that waited on a look are let go".to_owned(),
        ],
        "its session gone, the sense still taken is lowered, and those that waited are said \
         let go in one line"
    );
}

// A cell whose every sense waits is no cell of the gathering it waits
// through, so once its session went no gathering looked at it.
#[test]
fn senses_that_wait_as_their_session_goes_are_said_let_go_where_they_were_all_it_had() {
    let said = [format!("{SKIFF}/3")];
    let sessions = [cell("AAAAAA", "skiff", "idle", &[said[0].as_str()])];
    let unfenced = BTreeMap::from([("aaaaaa".to_owned(), Kind::None)]);
    let judged = |told: bool| {
        let shown = if told {
            unfenced.clone()
        } else {
            BTreeMap::new()
        };
        gathered(&sessions, "skiff", &open(), &shown, &unfenced)
    };
    let sensing = Sensing::at(None);
    sensing.keep(judged(true), 1_000);
    sensing.keep(judged(false), 2_000);
    assert_eq!(
        sensing.keep(BTreeMap::new(), 3_000),
        ["mycelium: 1 sense of AAAAAA that waited on a look is let go"],
        "its session gone, the one sense it had, which waited, is said let go"
    );
}

#[test]
fn senses_that_wait_are_said_newly_sensed_once_refused_and_told_after() {
    let (sensing, judged) = sensing_of_three();
    sensing.keep(judged(true), 1_000);
    let waiting = sensing.keep(judged(false), 2_000);
    assert!(
        matches!(&waiting[..], [look] if look.contains("with 2 senses waiting on it")),
        "the look's line alone says the two that wait: {waiting:?}"
    );
    let refused = sensing.keep(judged(false), 32_000);
    assert_eq!(
        refused.len(),
        2,
        "both are refused at the half minute: {refused:?}"
    );
    assert_eq!(
        sensing.keep(judged(true), 40_000),
        [
            format!("mycelium: AAAAAA senses {SKIFF}/3 (sense@1)"),
            format!("mycelium: AAAAAA senses {SKIFF}/4 (sense@2)"),
        ],
        "refused, they no longer wait, so a look that tells after takes each anew"
    );
}

#[test]
fn senses_whose_wait_the_log_never_said_are_taken_again_unsaid() {
    let (sensing, judged) = sensing_of_three();
    sensing.keep(judged(true), 1_000);
    let mut held = sensing.lock();
    let free = held.all.room(sensing.pace.all);
    held.all.count(1_500, free);
    drop(held);
    assert_eq!(
        sensing.keep(judged(false), 2_000),
        [""; 0],
        "with no room for the look's line, nothing is said of the wait"
    );
    assert_eq!(
        sensing.keep(judged(true), 3_000),
        [""; 0],
        "and so nothing of its end: no line says they waited"
    );
}
