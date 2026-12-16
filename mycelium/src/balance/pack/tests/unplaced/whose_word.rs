//! Whose words made what a reading says is held unplaced, and what
//! a word that names no list may ask: the machines are named beside
//! the sum, and cores held on no list raise no number.

use serde_json::json;

use super::{Machine, four, hub, listing, machine, pack, sentence};
use crate::facts::{self, Readiness, Sources};

// A file any command of a machine's account can write moved a
// verdict, and a reading didn't say which machine's it was.
#[test]
fn a_reading_names_the_machines_whose_words_made_what_is_held() {
    let mut weighed = machine("osprey", 0, 0.0, 40, 2);
    weighed.unplaced = hub(1, 8, 120, 0).unplaced;
    let mut gone = hub(4, 50, 700, 0);
    gone.name = "egret".to_owned();
    gone.state = Readiness::Unreachable;
    let mut machines = four(0, vec![hub(2, 16, 30, 0), gone]);
    machines[0] = weighed;
    assert_eq!(
        pack(&machines)["unplaced"]["said_by"],
        json!(["osprey", "heron"]),
        "each ready machine that said it is named in the order read, and one out of \
         reach, whose word counts as none, isn't"
    );
}

/// A machine that says nothing of itself but that it is ready and
/// holds `runs` of `cores` cores unplaced.
fn saying_only(runs: u32, cores: u32) -> Machine {
    let mut bare = facts::measure("gull", &Sources::nowhere());
    bare.state = Readiness::Ready;
    bare.unplaced = hub(runs, cores, 30, 0).unplaced;
    bare
}

#[test]
fn a_machine_that_says_only_what_it_holds_is_summed_and_named() {
    let said = pack(&four(21, vec![saying_only(2, 16)]));
    assert_eq!(
        (said["unplaced"].clone(), said["verdict"].clone()),
        (
            json!({"runs": 2, "cores": 16, "longest_seconds": 30, "said_by": ["gull"]}),
            json!("one_fewer")
        ),
        "a word of what is held needs no figure beside it: its runs count, its machine \
         is named, and the four weighed are judged as they were"
    );
}

// One command writing five numbers into that file had a reading say
// up to sixty-four machines more.
#[test]
fn cores_held_on_no_list_ask_for_one_more_and_raise_the_number_by_none() {
    let queue = || hub(44, 552, 1444, 0);
    let over = |beside: Vec<Machine>| {
        let mut over = four(96, beside);
        over[1] = machine("skiff", 60, 0.0, 40, 1);
        let pack = pack(&over);
        (pack["verdict"].clone(), pack["more"].clone())
    };
    let one_more = |more: u32| (json!("one_more"), json!(more));
    assert_eq!(
        (
            pack(&four(21, vec![queue()]))["more"].clone(),
            over(Vec::new()),
            over(vec![queue()]),
            over(vec![listing(queue(), "heron", 5)])
        ),
        (json!(1), one_more(2), one_more(2), one_more(5)),
        "held cores that name no list ask for one more and say one; where the weighed \
         machines' own cores are sixty short they say two with or without them; and \
         a list five short lets the held cores count, up to its five"
    );
}

#[test]
fn the_sentence_says_what_the_placers_lists_are_short_of() {
    let short = |by: u32| sentence(&four(21, vec![listing(hub(44, 552, 1444, 0), "heron", by)]));
    let (none, one, three) = (short(0), short(1), short(3));
    assert!(
        none.contains("want one more")
            && none.contains("the longest for 1444 s, their lists short of no machine"),
        "a list short of none is said beside the verdict the cores gave: {none}"
    );
    assert!(
        one.ends_with("their lists short of 1 machine")
            && three.contains("want 3 more")
            && three.contains("their lists short of 3 machines"),
        "and one short of some says how many: {one} / {three}"
    );
    let unlisted = sentence(&four(21, vec![hub(44, 552, 1444, 0)]));
    assert!(
        !unlisted.contains("lists short"),
        "a word that names no list says nothing of one: {unlisted}"
    );
}
