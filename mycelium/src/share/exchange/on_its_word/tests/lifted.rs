//! A quest held on the word of a worker machine beside this one is
//! held so no more once the machine that made both says that
//! machine was given it, or once none of the quest has been held
//! here for long: what skiff keeps of tern's own word, a worker
//! machine beside it, with kestrel, which made both, speaking or
//! silent.
//!
//! Until this a mark of such a word stood, and counted among the
//! quests skiff holds so, until a person took the quest back from
//! tern on skiff: with sessions carrying themselves between worker
//! machines the count filled and took no new quest until a person
//! typed a command.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use tempfile::TempDir;

use crate::share::exchange::{HELD_ON_ONE_WORD, Places, TAKEN_HOME_FOR};
use crate::share::ledger::clock;

/// A quest tern carries a session of to skiff.
const CARRIED: &str = "QEST-20261124-SKIFF1";

/// A quest skiff holds on tern's own word before any case asks.
const HELD: &str = "QEST-20261124-HELD00";

/// Skiff's places in a folder of their own, holding nothing.
fn skiff() -> (TempDir, Places) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let places = Places {
        quests: dir.path().join("quests"),
        scratch: dir.path().join("scratch"),
        home: dir.path().join("home"),
        state: dir.path().join("state"),
    };
    fs::create_dir_all(&places.state).expect("its state");
    (dir, places)
}

/// Where skiff keeps what stands between it and `machine` of
/// `quest`.
fn pair(skiff: &Places, machine: &str, quest: &str) -> PathBuf {
    skiff.state.join("siblings").join(machine).join(quest)
}

/// Has skiff hold `quest` on `machine`'s own word, as an arrival
/// let on it leaves it: its mark saying `made`, with the mark of the
/// handover as taken beside it.
fn held_on_word(skiff: &Places, machine: &str, quest: &str, made: &str) {
    let pair = pair(skiff, machine, quest);
    fs::create_dir_all(&pair).expect("the pair's folder");
    fs::write(pair.join("on-its-word"), made).expect("its mark");
    fs::write(pair.join("carry"), "").expect("the handover's mark");
}

/// Has skiff hold [`HELD_ON_ONE_WORD`] quests on tern's own word,
/// [`HELD`] the first of them, each marked as a build that kept no
/// time marked it.
fn full_of_terns_words(skiff: &Places) {
    for nth in 0..HELD_ON_ONE_WORD {
        held_on_word(skiff, "tern", &format!("QEST-20261124-HELD{nth:02}"), "");
    }
}

/// What a mark made `ago` before now says.
fn made(ago: Duration) -> String {
    format!("{}\n", clock().saturating_sub(ago.as_nanos()))
}

/// Longer than a word stands for a quest none of which is held.
const LONG_AGO: Duration = Duration::from_secs(7 * 60 * 60);

/// Kestrel's word, kept on skiff, that tern was given `quest`.
fn kestrel_gives_tern(skiff: &Places, quest: &str) {
    let given = BTreeSet::from([("tern".to_owned(), quest.to_owned())]);
    let none = BTreeSet::new();
    skiff
        .keep_siblings_given(&given, &none, &none)
        .expect("its word is kept");
}

#[test]
fn a_quest_its_maker_then_says_was_given_is_held_on_the_machines_own_word_no_more() {
    let (_dir, skiff) = skiff();
    held_on_word(&skiff, "tern", HELD, &made(Duration::ZERO));

    kestrel_gives_tern(&skiff, HELD);

    let pair = pair(&skiff, "tern", HELD);
    assert!(
        !skiff.held_on_its_word("tern", HELD).expect("read"),
        "the quest goes by kestrel's word from here, so tern's own is kept no more"
    );
    assert!(
        pair.join("given").exists() && pair.join("carry").exists(),
        "kestrel's word and the handover's mark stand: only the mark of tern's word went"
    );
}

#[test]
fn a_quest_its_maker_gives_leaves_its_place_among_those_held_on_a_word_to_the_next() {
    let (_dir, skiff) = skiff();
    full_of_terns_words(&skiff);
    assert!(
        skiff.takes_on_its_word("tern", CARRIED).is_err(),
        "with as many held on tern's word as skiff holds on one machine's, no more is taken"
    );

    kestrel_gives_tern(&skiff, HELD);

    skiff
        .takes_on_its_word("tern", CARRIED)
        .expect("one fewer is held on tern's word, so the next is taken");
}

#[test]
fn a_word_made_long_ago_for_a_quest_no_more_held_counts_no_more_and_goes_as_the_next_is_made() {
    let (_dir, skiff) = skiff();
    full_of_terns_words(&skiff);
    held_on_word(&skiff, "tern", HELD, &made(LONG_AGO));

    skiff
        .takes_on_its_word("tern", CARRIED)
        .expect("a word that old, of a quest skiff holds nothing of, counts no more");
    skiff
        .hold_on_its_word("tern", CARRIED)
        .expect("so the next quest is marked");

    assert!(
        !pair(&skiff, "tern", HELD).exists(),
        "and as it is marked, the old word and its handover's mark are taken away"
    );
    let mark = pair(&skiff, "tern", CARRIED).join("on-its-word");
    let said = fs::read_to_string(mark).expect("the new mark");
    assert!(
        said.trim().parse::<u128>().is_ok(),
        "the new mark says when it was made: {said:?}"
    );
}

#[test]
fn a_word_stands_unheld_for_the_six_hours_a_carry_asked_back_opens_and_no_longer() {
    let (_dir, skiff) = skiff();
    full_of_terns_words(&skiff);
    let six_hours = Duration::from_secs(6 * 60 * 60);
    let a_minute_past = Duration::from_secs(6 * 60 * 60 + 60);
    let a_minute_short = Duration::from_secs(6 * 60 * 60 - 60);
    assert_eq!(
        TAKEN_HOME_FOR, six_hours,
        "how long the mark of a carry asked back opens anything"
    );

    held_on_word(&skiff, "tern", HELD, &made(a_minute_past));
    skiff
        .takes_on_its_word("tern", CARRIED)
        .expect("a word a minute past six hours old, of a quest unheld, counts no more");

    held_on_word(&skiff, "tern", HELD, &made(a_minute_short));
    assert!(
        skiff.takes_on_its_word("tern", CARRIED).is_err(),
        "a word a minute short of six hours old counts still"
    );
}

#[test]
fn a_quest_whose_word_was_made_long_ago_and_is_no_more_held_is_taken_on_another_machines_word() {
    let (_dir, skiff) = skiff();
    held_on_word(&skiff, "tern", CARRIED, &made(LONG_AGO));

    skiff
        .takes_on_its_word("heron", CARRIED)
        .expect("skiff holds nothing of the quest any more, so heron's word is taken");
    skiff
        .hold_on_its_word("heron", CARRIED)
        .expect("and marked");

    assert!(
        skiff.held_on_its_word("heron", CARRIED).expect("read")
            && !pair(&skiff, "tern", CARRIED).exists(),
        "the quest is held on heron's word, and what stood of tern's is gone"
    );
}

#[test]
fn a_word_counts_while_its_quest_is_held_while_newly_made_and_where_it_says_no_time() {
    let (_dir, skiff) = skiff();
    full_of_terns_words(&skiff);
    assert!(
        skiff.takes_on_its_word("tern", CARRIED).is_err(),
        "a mark that says no time counts however long it stands"
    );

    held_on_word(&skiff, "tern", HELD, &made(Duration::ZERO));
    assert!(
        skiff.takes_on_its_word("tern", CARRIED).is_err(),
        "a word newly made counts though none of its quest is held yet"
    );

    held_on_word(&skiff, "tern", HELD, &made(LONG_AGO));
    fs::create_dir_all(skiff.scratch.join(HELD)).expect("its scratch");
    assert!(
        skiff.takes_on_its_word("tern", CARRIED).is_err(),
        "a word made long ago counts while skiff holds the quest's scratch"
    );
    assert!(
        skiff.takes_on_its_word("heron", HELD).is_err(),
        "and no other machine's word is taken for a quest skiff still holds"
    );
}
