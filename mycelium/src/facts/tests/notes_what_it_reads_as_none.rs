//! The tests of which keys of a machine's record are noted as said
//! and read as none said, how a record carries them and says them
//! to no reader, and the one line in ten minutes the end of the
//! machine's link tells its log of them, which names the keys that
//! fit it and counts the rest.

use std::time::{Duration, Instant};

use super::hears_a_word_of_any_shape::{named, said_alone};
use super::hears_each_key_in_any_shape::KEYS;
use crate::facts::Machine;
use crate::facts::misread::{Told, told};
use crate::node::demand::MOST_NAME_BYTES;

/// A commit as a build says one.
const COMMIT: &str = "{\"commit\":\"0123456789abcdef0123456789abcdef01234567\"}";

/// The keys the one reader reads that [`KEYS`] leaves out, each with
/// a word this build knows.
const MORE: [(&str, &str); 8] = [
    ("booted", "{\"at\":\"2026-12-15T15:00:00Z\"}"),
    (
        "unplaced",
        "{\"said_at\":\"2026-12-16T15:40:00Z\",\"runs\":3,\"cores\":40,\"longest_seconds\":950}",
    ),
    (
        "runs_listed",
        "{\"at\":1797564243,\"machines\":[\"osprey\"]}",
    ),
    ("waited", "{\"runs\":2,\"cores\":16,\"since\":1797454000}"),
    ("unlike", "{\"day\":\"2026-12-16\",\"bar\":3}"),
    ("built_from", COMMIT),
    ("starts_under", COMMIT),
    ("node", "{\"since\":1,\"seconds\":1}"),
];

/// A record read without each key these tests list, in the order
/// they list them, and those keys.
fn read_without_each() -> (Machine, Vec<&'static str>) {
    let mut machine: Machine = serde_json::from_str(&said_alone("reached", "7")).expect("kept");
    machine.misread = KEYS.into_iter().chain(MORE).map(|(key, _)| key).collect();
    let keys = machine.misread.clone();
    (machine, keys)
}

/// What `line` says before ` in a way`: its machine and the keys.
fn told_of(line: &str) -> &str {
    let cut = line.split_once(" in a way ");
    let (told_of, _) = cut.unwrap_or_else(|| panic!("no line of keys: {line}"));
    told_of
}

/// `keys`, each as a line names it.
fn as_named(keys: &[&str]) -> String {
    let named: Vec<String> = keys.iter().map(|key| format!("`{key}`")).collect();
    named.join(", ")
}

/// The keys a record of a machine named `tern` is read without,
/// where it says `word` under `key` and no other word under it.
pub(super) fn noted(key: &str, word: &str) -> Vec<&'static str> {
    let machine: Machine = serde_json::from_str(&said_alone(key, word))
        .unwrap_or_else(|why| panic!("{word} as {key} costs the record: {why}"));
    machine.misread
}

/// Words no reader of `key` takes: the private name's map under the
/// keys that keep or read any shape else, and a count and a list of
/// one under the rest.
fn unread(key: &str) -> Vec<String> {
    if ["declared", "updated", "taken"].contains(&key) {
        vec![named("7")]
    } else {
        vec!["7".to_owned(), "[7]".to_owned()]
    }
}

// Each key the one reader reads is noted where its word is one no
// reader of it takes, or is past reading, and under no word this
// build knows, nor under null, which says nothing.
#[test]
fn a_key_said_in_a_way_not_read_is_noted_and_one_this_build_knows_is_not() {
    for (key, known) in KEYS.into_iter().chain(MORE) {
        for said in [known, "null"] {
            let read = noted(key, said);
            assert!(
                read.is_empty(),
                "{key} said as {said} is read whole, and was noted: {read:?}"
            );
        }
        let past = "1e999".to_owned();
        for said in unread(key).iter().chain([&past]) {
            assert_eq!(
                noted(key, said),
                [key],
                "{key} said as {said} reads as none said, so it alone is noted"
            );
        }
    }
    let untrue = ["attended", "keeps_unattended", "takes_hyph"];
    for (key, said) in untrue.map(|key| (key, "false")) {
        let read = noted(key, said);
        assert!(
            read.is_empty(),
            "{key} said as {said} is a word this build reads, and was noted: {read:?}"
        );
    }
}

// A key whose word has named parts is noted where a map is said
// that isn't one of its shape, and where its parts are said as a
// list, each by its place: no node says one so, and it is none
// said.
#[test]
fn a_word_of_named_parts_said_in_another_map_or_as_a_list_is_noted() {
    for (key, said) in [
        ("here_mark", "{\"mark\":7}"),
        ("here_mark", "[\"here\",5]"),
        ("booted", "{\"at\":7}"),
        ("booted", "[\"2026-12-15T15:00:00Z\"]"),
        ("beside", "{\"ran\":\"many\"}"),
        ("beside", "[{},3]"),
        ("health", "{\"health\":7}"),
        ("health", "[\"good\"]"),
    ] {
        assert_eq!(
            noted(key, said),
            [key],
            "{key} said as {said} reads as none said, so it is noted"
        );
        let kept = super::hears_a_word_of_any_shape::kept_alone(key, said);
        assert!(kept.is_null(), "{key} said as {said} is kept as {kept}");
    }
}

// What a machine reaches and its accelerators are read without the
// part this build can't read, and each is noted where one was left
// out. So is what it declares where a rule is left out of it, and
// its talk where no count of it is read.
#[test]
fn a_key_read_without_a_part_of_it_is_noted_too() {
    let reached = "{\"home\":true,\"cove\":7}";
    assert_eq!(
        noted("reached", reached),
        ["reached"],
        "a network with no yes or no is left out, and the key noted"
    );
    let accelerators =
        "[{\"kind\":\"gpu\",\"driver\":\"xe\"},{\"kind\":\"later\",\"driver\":\"xe\"}]";
    assert_eq!(
        noted("accelerators", accelerators),
        ["accelerators"],
        "an accelerator of a kind unknown here is left out, and the key noted"
    );
    let declared = "{\"reach\":[],\"outlives\":[],\"costs_money\":false,\"taints\":[],\
                    \"needs_in\":[7]}";
    assert_eq!(
        noted("declared", declared),
        ["declared"],
        "a rule in no shape read here is left out of what is declared, and the key noted"
    );
    let no_list = declared.replace("[7]", "\"gannet\"");
    assert_eq!(
        noted("declared", &no_list),
        ["declared"],
        "rules said as text are left out of what is declared, and the key noted"
    );
    assert_eq!(
        noted("talked", "{\"TERN01\":\"many\"}"),
        ["talked"],
        "talk whose one count is text reads as none said, and the key is noted"
    );
    let none = noted("talked", "{}");
    assert!(none.is_empty(), "talk of no cell was noted: {none:?}");
}

// A record's keys are its own: what a reader of no record noted
// before it, and what a record that couldn't be read noted, are in
// no record read after.
#[test]
fn what_was_noted_before_a_record_is_none_of_its_keys() {
    crate::heard::misread::note("reached");
    let read = noted("made_by", "\"osprey\"");
    assert!(
        read.is_empty(),
        "a key noted by a reader of no record is in the next record: {read:?}"
    );

    let unnamed = said_alone("reached", "7").replacen("\"name\":\"tern\"", "\"name\":7", 1);
    let refused = serde_json::from_str::<Machine>(&unnamed);
    assert!(
        refused.is_err(),
        "a record whose name is a count is read: {refused:?}"
    );
    let left = crate::heard::misread::taken();
    assert!(
        left.is_empty(),
        "a record that can't be read leaves its keys noted: {left:?}"
    );
}

// The keys a record was read without ride it in memory alone: it
// says them to no reader, so no record, share or frame carries
// them on.
#[test]
fn the_keys_a_record_was_read_without_are_said_to_no_reader() {
    let machine: Machine =
        serde_json::from_str(&said_alone("reached", "7")).expect("the record is kept");
    assert_eq!(
        machine.misread,
        ["reached"],
        "the key is with the record once read"
    );
    let said = serde_json::to_string(&machine).expect("a record");
    assert!(
        !said.contains("misread") && !said.contains("\"reached\""),
        "the record says what it was read without, or the word again: {said}"
    );
    let again: Machine = serde_json::from_str(&said).expect("the record said again");
    assert!(
        again.misread.is_empty(),
        "a record said again is read without keys it didn't say: {:?}",
        again.misread
    );
}

// The end of a machine's link takes the keys out of the record,
// so nothing that keeps or sends the record on holds them, and
// tells one line that names the machine, the machine that reads
// and each key.
#[test]
fn the_keys_are_taken_out_of_the_record_and_told_in_one_line_of_its_machine() {
    let mut machine: Machine =
        serde_json::from_str(&said_alone("reached", "7")).expect("the record is kept");
    machine.misread.push("declared");
    told("tern", "skiff", &mut machine);
    assert!(
        machine.misread.is_empty(),
        "the record still holds the keys: {:?}",
        machine.misread
    );
    let line = "tern said `reached`, `declared` in a way skiff's build doesn't read, so each is \
                read as none said, or without what isn't read; where the two builds differ, \
                update the older";
    let lines = crate::lines::said_holding("build doesn't read");
    assert_eq!(lines, [line], "one line, of the two machines and each key");

    machine.misread.push("health");
    told("tern", "skiff", &mut machine);
    assert!(
        machine.misread.is_empty(),
        "the record still holds a key told too soon to be said: {:?}",
        machine.misread
    );
    let lines = crate::lines::said_holding("build doesn't read");
    assert_eq!(lines, [line], "no second line of it at once");
}

// The line names each of the two machines once and is 384 bytes at
// the most: of more keys than fit it, it names the first noted for
// as long as they do and counts the rest. Held for the keys these
// tests list, a reading machine named in the 64 bytes a machine's
// name may hold and a far one named in 24 to 64, one of which
// fills a line to the byte, so it is the bound that cuts each.
#[test]
fn a_line_names_each_machine_once_and_the_keys_that_fit_it_and_counts_the_rest() {
    let near = "n".repeat(MOST_NAME_BYTES);
    let mut longest = 0;
    for bytes in 24..=MOST_NAME_BYTES {
        let far = "m".repeat(bytes);
        let (mut machine, keys) = read_without_each();
        told(&far, &near, &mut machine);
        let line = crate::lines::said().pop().expect("a line of the machine");
        for name in [&far, &near] {
            assert_eq!(
                line.matches(name.as_str()).count(),
                1,
                "each machine is named once: {line}"
            );
        }
        let fit = line.matches('`').count() / 2;
        let (first, rest) = keys.split_at(fit.min(keys.len()));
        assert_eq!(
            told_of(&line),
            format!("{far} said {} and {} more", as_named(first), rest.len()),
            "the first keys noted are named in their order and the rest counted"
        );
        assert!(
            line.len() <= 384,
            "{} bytes, where a line is 384 at the most: {line}",
            line.len()
        );
        longest = longest.max(line.len());
    }
    assert_eq!(
        longest, 384,
        "no line of these names fills the 384 bytes, so they bound none"
    );
}

// The first key is named whatever it takes, so a line of two names
// longer than a machine's may be still says which key to look at
// first: such a line is held to no length.
#[test]
fn a_line_of_names_longer_than_a_machines_names_its_first_key_and_counts_the_rest() {
    let (far, near) = ("m".repeat(200), "n".repeat(200));
    let (mut machine, keys) = read_without_each();
    told(&far, &near, &mut machine);
    let line = crate::lines::said().pop().expect("a line of the machine");
    let (first, rest) = keys.split_at(1);
    assert_eq!(
        told_of(&line),
        format!("{far} said {} and {} more", as_named(first), rest.len()),
        "the first key noted is named and the rest counted"
    );
}

// What a dialling node says again of a line of an end that came
// in, behind `link to`, the place it dialled and a colon, is one
// write of the 512 bytes a pipe keeps whole on every system or
// fewer, where that place is named in 117 bytes or fewer. Held for
// the keys these tests list, a reading machine named in 64 bytes
// and, of far ones named in 24 to 64, the one whose line is longest.
#[tokio::test]
async fn a_dialling_node_says_a_line_of_keys_again_in_a_write_a_pipe_keeps_whole() {
    let near = "n".repeat(MOST_NAME_BYTES);
    let mut line: Vec<u8> = Vec::new();
    for bytes in 24..=MOST_NAME_BYTES {
        let far = "m".repeat(bytes);
        let (mut machine, _) = read_without_each();
        told(&far, &near, &mut machine);
        let written = crate::lines::written().pop().expect("the line is written");
        if written.len() > line.len() {
            line = written;
        }
    }
    let from = format!("link to {}", "p".repeat(117));
    let heard = crate::link::refused::turned_away(line.as_slice(), from.clone()).await;
    assert!(
        heard.is_none(),
        "a line of keys is heard as the far machine turning this one away"
    );
    let again = crate::lines::written().pop().expect("said again");
    let said = String::from_utf8_lossy(&again);
    assert!(
        again.starts_with(from.as_bytes()) && again.ends_with(&line),
        "the line is said again behind its source, whole: {said}"
    );
    assert!(
        again.len() <= 512,
        "{} bytes in the one write, where a pipe keeps 512 whole: {said}",
        again.len()
    );
}

// One line of a machine in ten minutes: the first key is told at
// once, each noted meanwhile waits and is named once in the next,
// which a record that notes none brings as well as one that does,
// and a machine with nothing waiting has no line.
#[test]
fn a_machine_has_one_line_in_ten_minutes_that_names_each_key_since_its_last() {
    let (mut list, start) = (Told::none(), Instant::now());
    let at = |seconds: u64| start + Duration::from_secs(seconds);
    let nothing: [&str; 0] = [];
    assert_eq!(
        list.tells("tern", vec!["reached"], at(0)),
        ["reached"],
        "the first key of a machine is told at once"
    );
    assert_eq!(
        list.tells("tern", vec!["health"], at(1)),
        nothing,
        "a second line a second on"
    );
    assert_eq!(
        list.tells("tern", vec!["health", "taken"], at(300)),
        nothing,
        "a second line five minutes on"
    );
    assert_eq!(
        list.tells("tern", Vec::new(), at(599)),
        nothing,
        "a second line a second short of ten minutes"
    );
    assert_eq!(
        list.tells("osprey", vec!["taken"], at(599)),
        ["taken"],
        "another machine's first key waits on none of tern's"
    );
    assert_eq!(
        list.tells("tern", Vec::new(), at(600)),
        ["health", "taken"],
        "each key since the last line, once, at ten minutes, on a record that notes none"
    );
    assert_eq!(
        list.tells("tern", Vec::new(), at(1200)),
        nothing,
        "a line of a machine with no key waiting"
    );
    assert_eq!(
        list.tells("tern", vec!["reached"], at(1200)),
        ["reached"],
        "a key noted ten minutes after the last line is told at once"
    );
}

// The list is bounded over all machines: with 64 held, one more is
// told nothing of, whatever it says, until one of those has had no
// line for ten minutes and nothing waiting, or has kept keys
// waiting that long on a word it never said.
#[test]
fn no_more_machines_are_told_of_at_once_than_the_list_holds() {
    let (mut list, start) = (Told::none(), Instant::now());
    let at = |seconds: u64| start + Duration::from_secs(seconds);
    let nothing: [&str; 0] = [];
    for machine in 0..64 {
        let told = list.tells(&format!("first{machine}"), vec!["reached"], at(0));
        assert_eq!(told, ["reached"], "machine {machine} of 64 is told of");
    }
    assert_eq!(
        list.tells("late", vec!["reached"], at(599)),
        nothing,
        "a 65th machine is told of while 64 are held"
    );
    assert_eq!(
        list.tells("late", vec!["reached"], at(600)),
        ["reached"],
        "once the 64 have had no line for ten minutes, the next is told of"
    );

    for machine in 0..63 {
        let name = format!("second{machine}");
        let told = list.tells(&name, vec!["reached"], at(600));
        assert_eq!(told, ["reached"], "machine {machine} of the next 63");
        let told = list.tells(&name, vec!["health"], at(601));
        assert_eq!(told, nothing, "its second key waits");
    }
    assert_eq!(
        list.tells("late", vec!["health"], at(601)),
        nothing,
        "the second key of the machine told first of these waits"
    );
    assert_eq!(
        list.tells("last", vec!["taken"], at(1199)),
        nothing,
        "a 65th is told of while each of 64 was told within ten minutes"
    );
    assert_eq!(
        list.tells("last", vec!["taken"], at(1200)),
        ["taken"],
        "a machine silent ten minutes with keys waiting makes way for the next"
    );
}
