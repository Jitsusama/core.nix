//! The cases of what an ask hands in and tells where main's move met
//! a harness head's gate: the folder its pass lies in, read by the
//! gate's own word, a pass read at a join, a head something else has
//! weighed again all the same, and which weighing is its ask's last.

use std::fs;

use serde_json::json;

use super::tests::{JOINED, heard, met_as, moved};
use super::*;

#[test]
fn a_pass_read_at_a_join_stands_as_one_at_the_head_and_one_that_names_no_main_is_told() {
    let (repo, at, is, head) = moved("apart-join", &[], &["docs/b.md"], &["harness/b.ts"]);
    let folder = repo.join("gate-out");
    fs::create_dir_all(&folder).unwrap();
    // The folder comes in as an ask's does, by the gate's word.
    let named = |word: &str| (word == "HARNESS_GATE_OUT").then(|| folder.clone().into_os_string());
    let past = Past {
        repo: repo.clone(),
        ..Past::of_with(&head, &named)
    };
    let bare = heard(&past, &at, &is).0.is_some();
    // A join of this head with the main weighed, and then a file
    // that names no main.
    let whole = format!("main {at}\nhead {head}\ntree {}\n", "0".repeat(40));
    fs::write(folder.join("join.txt"), whole).unwrap();
    let stood = heard(&past, &at, &is).0.is_some();
    fs::write(folder.join("join.txt"), "").unwrap();
    let joined = heard(&past, &at, &is);
    // The ask's last weighing is told to ask again by the line
    // after this one, so this one says no more than how.
    begun(true);
    let ending = heard(&past, &at, &is).1;
    begun(false);
    let state = repo.join("state");
    let answer = past.kept_in(&state, ExitCode::FAILURE);
    let line = fs::read_to_string(state.join("through.jsonl")).unwrap_or_default();
    let line = serde_json::from_str::<serde_json::Value>(&line).unwrap_or_default();
    let _ = fs::remove_dir_all(&repo);
    assert_eq!(
        (bare, stood, joined),
        (true, true, (None, met_as(JOINED))),
        "a harness head whose folder holds no join's file, or a join of it with the \
         main weighed, was weighed again, or one whose join names no main stood or \
         wasn't told so"
    );
    assert_eq!(
        ending,
        [format!(
            "origin's main moved from AT to IS while this was weighed and met the \
             harness's gate: {JOINED}"
        )],
        "an ask's last weighing told a head it is weighed again, though the next \
         line tells it to ask again"
    );
    assert_eq!(
        (answer, &line["on"], &line["main"], &line["weighed_at"]),
        (
            ExitCode::FAILURE,
            &json!("met-join"),
            &json!(is),
            &json!(at)
        ),
        "a move that met the harness's gate isn't kept under the word of how it \
         did, with both mains, whatever the answer: {line}"
    );
}

#[test]
fn an_ask_reads_the_harnesss_pass_from_the_folder_its_gates_word_names_and_no_other() {
    let only = |word: &'static str, folder: &'static str| {
        move |asked: &str| (asked == word).then(|| OsString::from(folder))
    };
    let gate = |word, folder| Past::of_with("c", &only(word, folder)).gate;
    assert_eq!(
        [
            gate("HARNESS_GATE_OUT", "/a/folder"),
            gate("HARNESS_GATE_OUT", ""),
            gate("WRITERS_GATE_OUT", "/a/folder"),
        ],
        [Some(PathBuf::from("/a/folder")), None, None],
        "an ask didn't take the folder the harness's gate's word names, took one \
         from an empty word, or took another gate's"
    );
}

// Each has the head weighed again by itself: a gate that leant, a
// lock the crate is built from under a head of both, and a file
// both moved.
#[test]
fn a_harness_head_main_met_is_told_how_whatever_else_has_it_weighed_again() {
    let package = "harness/package.json";
    let how = format!("main moved {package}, which the harness is installed from");
    for (name, leans, on_main, on_head) in [
        (
            "apart-met-leant",
            true,
            &[package][..],
            &["harness/b.ts"][..],
        ),
        (
            "apart-met-crate",
            false,
            &[package, "mycelium/Cargo.lock"][..],
            &["harness/b.ts", "mycelium/src/b.rs"][..],
        ),
        (
            "apart-met-both",
            false,
            &[package, "both"][..],
            &["harness/b.ts", "both"][..],
        ),
    ] {
        let (repo, at, is, head) = moved(name, &[], on_main, on_head);
        if leans {
            leant("the counts");
        }
        let got = heard(&Past::of_in(&repo, &head), &at, &is);
        begun(false);
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            got,
            (None, met_as(&how)),
            "a harness head main met wasn't told how where {name} had it weighed \
             again all the same"
        );
    }
}

// Council 000054, F3, F11 and F22: the list is as it is at the next
// main, so the weighing made again asks nothing of the head, and
// what ends the meeting is a mend of main's list.
#[test]
fn a_head_met_by_a_list_that_cant_say_is_told_nothing_is_asked_of_it_and_what_cures_it() {
    // Main's list, laid again as lines that name no file it holds.
    let list = "harness/scripts/judged-by-main.txt";
    let case = moved(
        "apart-met-stale",
        &[list],
        &["harness/c.ts"],
        &["harness/b.ts"],
    );
    let (repo, at, is, head) = case;
    let past = Past::of_in(&repo, &head);
    let told = heard(&past, &at, &is).1.join(" ");
    begun(true);
    let ending = heard(&past, &at, &is).1.join(" ");
    begun(false);
    let _ = fs::remove_dir_all(&repo);
    let met = "origin's main moved from AT to IS while this was weighed and met the \
               harness's gate: main's harness/scripts/judged-by-main.txt holds the line ";
    let unread = "so a file its gate judges by may have moved unread";
    let cure = "Nothing is asked of this head: main's moves have a harness head weighed \
                again, each one under harness/ at the least, until a head that mends that \
                list lands on origin's main, and any session that reads this may put that \
                head up";
    assert!(
        told.starts_with(met)
            && told.ends_with(&format!(
                "{unread}; so the head is weighed again at IS. {cure}"
            )),
        "a head met by a list that can't say was told the weighing made again says what \
         is asked of it, or wasn't told what cures the meeting: {told}"
    );
    assert!(
        ending.starts_with(met) && ending.ends_with(&format!("{unread}. {cure}")),
        "an ask's last weighing told such a head it is weighed again, or left out what \
         cures the meeting: {ending}"
    );
}

// The ask's own count of its weighings, as `stands.rs` makes it.
#[test]
fn only_the_last_weighing_of_an_ask_is_begun_as_its_last() {
    let lasts = RefCell::new(Vec::new());
    let mains = ["aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff"];
    let _ = crate::ready::stands::tests::ask(&mains, &|_| {
        lasts.borrow_mut().push(LAST.get());
        true
    });
    assert_eq!(
        lasts.into_inner(),
        [false, false, false, false, true],
        "a weighing that isn't its ask's last was begun as the last, or the last \
         wasn't: a head main met would be told it is weighed again right before \
         it is told to ask again"
    );
}
