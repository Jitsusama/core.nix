//! How many looks a link made, counted in memory by what each was:
//! one at rest, one at the hyphae named alone, and a whole one by
//! the road that made it whole, under the machine at the link's
//! other end. A node with 47 links made 4.8 whole looks a link
//! each minute, at rest, and nothing it kept said which road made
//! each one whole.

use std::sync::Mutex;

use super::super::super::moved::Moved;
use super::super::quest_looked::shares_said;
use super::super::rests::{WHOLE_EVERY, ahead_here};
use super::given_read_once::rests_given;
use super::rests::{linked_to, rested};
use super::*;

/// Another quest shared on skiff, which no worker here is given.
const BESIDE: &str = "QEST-20261218-COUNT2";

/// The names one more look of `near`, a link of skiff's, is
/// counted under, in their order: each name whose count rose.
fn counted_as(skiff: &Machine, near: &mut Exchange) -> Vec<String> {
    let before = skiff.places.looks_counted(&near.other);
    near.look().expect("it looks");
    let after = skiff.places.looks_counted(&near.other);
    let rose = after
        .into_iter()
        .filter(|(name, looks)| before.get(name).copied().unwrap_or(0) + 1 == *looks);
    rose.map(|(name, _)| name).collect()
}

/// Where skiff keeps the mark that gives `worker` quest `id`.
fn gift_to(skiff: &Machine, worker: &str, id: &str) -> PathBuf {
    skiff.places.state.join("given").join(worker).join(id)
}

#[test]
fn a_links_first_look_is_counted_whole_since_none_had_stood() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let none = skiff.places.looks_counted("kestrel");
    assert_eq!(none, BTreeMap::new(), "no look is counted before one");
    let mut near = skiff.exchange(&kestrel);
    let first = counted_as(&skiff, &mut near);
    assert_eq!(first, ["by_unstood", "whole"], "its first look");
}

#[test]
fn a_look_at_rest_and_one_at_a_hypha_named_are_each_counted_as_that() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    assert_eq!(counted_as(&skiff, &mut near), ["rested"], "nothing moved");
    let ledger = skiff
        .places
        .state
        .join("shared")
        .join(format!("{QUEST}.json"));
    near.rest.moved.hear(&ledger);
    let named = counted_as(&skiff, &mut near);
    assert_eq!(named, ["narrow"], "the ledger of a hypha it says moved");
}

#[test]
fn a_whole_look_a_minute_after_the_last_is_counted_by_the_floor() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    ahead_here(WHOLE_EVERY);
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_floor", "whole"], "nothing but the minute");
}

// A gift to another machine and any other mark are counted apart:
// every link of a node looks whole at each, and how many whole
// looks were for gifts to other machines alone says what a look
// that passed those over would save.
#[test]
fn a_whole_look_for_gifts_to_other_machines_alone_is_counted_apart() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    near.rest.moved.hear(&gift_to(&skiff, "heron", BESIDE));
    near.rest.moved.hear(&gift_to(&skiff, "osprey", QUEST));
    let elsewhere = counted_as(&skiff, &mut near);
    assert_eq!(
        elsewhere,
        ["by_gifts_elsewhere", "whole"],
        "two gifts moved, neither to tern"
    );
    assert!(rested(&mut near), "it rests again");
    near.rest.moved.hear(&gift_to(&skiff, "tern", BESIDE));
    let own = counted_as(&skiff, &mut near);
    assert_eq!(own, ["by_mark", "whole"], "a gift to its own other end");
}

#[test]
fn a_whole_look_for_a_gift_elsewhere_and_another_mark_is_counted_by_the_mark() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    let begun = skiff.places.state.join("begun").join("heron").join(BESIDE);
    near.rest.moved.hear(&gift_to(&skiff, "heron", BESIDE));
    near.rest.moved.hear(&begun);
    let after = counted_as(&skiff, &mut near);
    assert_eq!(after, ["by_mark", "whole"], "a mark after the gift");
    assert!(rested(&mut near), "it rests again");
    near.rest.moved.hear(&begun);
    near.rest.moved.hear(&gift_to(&skiff, "heron", BESIDE));
    let before = counted_as(&skiff, &mut near);
    assert_eq!(before, ["by_mark", "whole"], "a mark before the gift");
}

// The floor is counted only where nothing else made the look
// whole, so a count by the floor is of looks a rest would have
// been but for the minute.
#[test]
fn a_whole_look_a_road_made_whole_is_counted_by_it_though_a_minute_passed() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let mut near = rests_given(&skiff, &tern);
    ahead_here(WHOLE_EVERY);
    near.rest.moved.hear(&gift_to(&skiff, "heron", BESIDE));
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(
        whole,
        ["by_gifts_elsewhere", "whole"],
        "the gift, not the minute"
    );
}

#[test]
fn a_whole_look_is_counted_by_a_word_that_names_no_hypha() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let shares = shares_said(&BTreeMap::new(), &BTreeMap::new(), BTreeSet::new());
    near.hear(shares).expect("it hears");
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_word", "whole"], "a word that names no hypha");
}

#[test]
fn a_whole_look_is_counted_by_a_wait_that_is_no_one_hyphas() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    near.take_up_again = Some(Instant::now());
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_waits", "whole"], "a wait that is over");
}

#[test]
fn a_whole_look_is_counted_by_the_machines_reached_having_changed() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let reached = Arc::new(Mutex::new(BTreeSet::new()));
    let read = Arc::clone(&reached);
    let linked: Linked = Box::new(move || read.lock().expect("unpoisoned").clone());
    let mut near = linked_to(&skiff, &kestrel).linked_by(linked);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let mut now = reached.lock().expect("unpoisoned");
    now.insert("osprey".to_owned());
    drop(now);
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_reach", "whole"], "a link came");
}

#[test]
fn a_whole_look_is_counted_by_a_watch_that_cant_say_what_moved() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    near.rest.moved = Moved::of(&skiff.places.state);
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_watch", "whole"], "a table that watches nothing");
}

#[test]
fn a_whole_look_is_counted_by_a_hypha_named_that_the_link_says_no_longer() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let mut near = linked_to(&skiff, &kestrel);
    assert!(rested(&mut near), "a look rests once nothing moves");
    let ledger = skiff
        .places
        .state
        .join("shared")
        .join(format!("{BESIDE}.json"));
    near.rest.moved.hear(&ledger);
    let whole = counted_as(&skiff, &mut near);
    assert_eq!(whole, ["by_unsaid", "whole"], "a hypha it never said");
}

// The marks of who was given what are read by the first look, by
// one after a gift moved and by every tenth, so how many whole
// looks read them says how many paid for the naming.
#[test]
fn a_whole_look_that_reads_who_was_given_what_is_counted_as_reading_the_marks() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let given = skiff.places.give_to_write("tern", QUEST);
    given.expect("tern is given the one quest");
    skiff.write("README.md", "# Shared\n");
    share(&skiff, QUEST);
    let mut near = skiff.exchange(&tern).for_worker();
    near.made = Made::ByThisEnd;
    near.rest.moved = Moved::by_hand(&skiff.places.state);
    let first = counted_as(&skiff, &mut near);
    assert_eq!(
        first,
        ["by_unstood", "read_marks", "whole"],
        "the look that first says a hypha reads them"
    );
    near.rest.moved.hear(&gift_to(&skiff, "heron", BESIDE));
    let next = counted_as(&skiff, &mut near);
    let rose = |name: &str| next.iter().any(|risen| risen == name);
    assert!(
        rose("whole") && !rose("read_marks"),
        "the whole look after reads none, no gift made and ten looks not passed: {next:?}"
    );
}

#[test]
fn the_looks_of_two_links_are_counted_apart_and_a_link_made_anew_counts_on() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let tern = Machine::new("tern");
    skiff.exchange(&kestrel).look().expect("it looks");
    skiff.exchange(&tern).look().expect("it looks");
    skiff.exchange(&kestrel).look().expect("it looks");
    let whole = |machine: &str| skiff.places.looks_counted(machine).get("whole").copied();
    assert_eq!(whole("kestrel"), Some(2), "both links with kestrel");
    assert_eq!(whole("tern"), Some(1), "and tern's own");
    let other = Machine::new("skiff");
    assert_eq!(other.places.looks_counted("kestrel"), BTreeMap::new());
}

// A node at home links new cloud machines by the hour, so what is
// counted of a machine no link holds is forgotten when the counts
// are asked for: they never grow by every machine once linked.
#[test]
fn the_looks_of_a_machine_no_link_holds_are_forgotten_when_the_linked_are_asked() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    let tern = Machine::new("tern");
    skiff.exchange(&kestrel).look().expect("it looks");
    skiff.exchange(&tern).look().expect("it looks");
    let linked = skiff.places.looks_linked(["kestrel", "wren"]);
    let named: Vec<&str> = linked.keys().map(String::as_str).collect();
    assert_eq!(named, ["kestrel"], "the one linked whose link looked");
    assert_eq!(
        linked["kestrel"].get("whole"),
        Some(&1),
        "as it was counted"
    );
    let whole = |machine: &str| skiff.places.looks_counted(machine).get("whole").copied();
    assert_eq!(whole("kestrel"), Some(1), "a linked machine's are kept");
    assert_eq!(whole("tern"), None, "tern's, which no link holds, are gone");
    skiff.exchange(&tern).look().expect("it looks");
    assert_eq!(
        whole("tern"),
        Some(1),
        "and counted from nothing once it links"
    );
}
