//! The tests of what a machine says it holds unplaced: the runs its
//! placer has sent to no door yet, as the file the placer keeps
//! beside the queue's record says them, when that file says nothing,
//! and how such a word is read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::unplaced::{AHEAD_MOST, FILE, SAID_WITHIN};
use super::super::{Machine, Sources, measure};
use super::says_what_it_was_built_from::{heard_from_text, held_first, said_with};

/// What is measured of a machine whose data home, under `home`, has
/// mycelium's folder, where a door would keep its queue's record.
fn a_data_home(home: &Path) -> Sources {
    let folder = home.join("mycelium");
    std::fs::create_dir_all(&folder).expect("mycelium's folder");
    Sources {
        found_queue: Some(folder.join("queue.json")),
        ..Sources::nowhere()
    }
}

/// Lays `said` as the file a placer keeps in that folder.
fn laid(sources: &Sources, said: &str) {
    let queue = sources.found_queue.as_deref().expect("a record looked for");
    let file = queue.parent().expect("its folder").join(FILE);
    std::fs::write(file, said).expect("the placer's file");
}

/// What a machine measured from `sources` says it holds unplaced, as
/// its record holds it; null where it says nothing.
fn unplaced(sources: &Sources) -> Value {
    let machine = serde_json::to_value(measure("tern", sources)).expect("a machine's record");
    machine["unplaced"].clone()
}

/// This moment less `behind` seconds, in whole epoch seconds and as
/// a record says a time.
fn ago(behind: i64) -> (i64, String) {
    let at = jiff::Timestamp::now().as_second() - behind;
    let said = jiff::Timestamp::from_second(at).expect("a time");
    (at, said.to_string())
}

/// A placer's file laid `behind` seconds ago that says three runs of
/// forty cores, the longest waiting 950 seconds, with `more` after.
fn three_runs(behind: i64, more: &str) -> (String, Value) {
    let (at, said_at) = ago(behind);
    let file =
        format!("{{\"v\":1,\"at\":{at},\"runs\":3,\"cores\":40,\"longestSeconds\":950{more}}}");
    let says = json!({"said_at": said_at, "runs": 3, "cores": 40, "longest_seconds": 950});
    (file, says)
}

// A machine whose placer keeps the file says the runs it holds
// unplaced, their cores and the longest wait, with when the placer
// said it; whatever else the placer keeps there is passed over.
#[test]
fn a_machine_says_the_runs_its_placer_holds_unplaced_and_passes_over_the_rest() {
    let home = tempfile::tempdir().expect("a folder");
    let sources = a_data_home(home.path());
    let (file, says) = three_runs(30, "");
    laid(&sources, &file);
    assert_eq!(
        unplaced(&sources),
        says,
        "the three counts, and the pass's end as a time"
    );
    let beside = ",\"unasked\":4,\"byCause\":{\"gates\":3},\"wouldNot\":{\"named\":1}";
    let (file, says) = three_runs(30, beside);
    laid(&sources, &file);
    assert_eq!(
        unplaced(&sources),
        says,
        "a key this node doesn't read costs the word nothing"
    );
}

// A machine whose file says both how many machines its own count
// says its runs need and how many it lists to place on says how many
// it is short by, nought where it lists enough, so a reader can hold
// what it says of machines more to that count. A file that says
// only one of the two, or either as no whole number, says the runs
// all the same and nothing of machines short.
#[test]
fn a_machine_says_how_many_machines_its_own_count_is_short_by() {
    let home = tempfile::tempdir().expect("a folder");
    let sources = a_data_home(home.path());
    for (counted, short) in [
        (",\"listed\":19,\"need\":22", Some(3)),
        (",\"need\":22,\"unasked\":0,\"listed\":19", Some(3)),
        (",\"listed\":19,\"need\":19", Some(0)),
        (",\"listed\":19,\"need\":17", Some(0)),
        (",\"listed\":0,\"need\":4000000000", Some(4_000_000_000_u32)),
        (",\"need\":22", None),
        (",\"listed\":19", None),
        (",\"listed\":\"19\",\"need\":22", None),
        (",\"listed\":19,\"need\":22.5", None),
        (",\"listed\":-1,\"need\":22", None),
        (",\"listed\":19,\"need\":null", None),
        (",\"listed\":19,\"need\":{\"machines\":22}", None),
    ] {
        let (file, mut says) = three_runs(30, counted);
        if let Some(short) = short {
            says["machines_short"] = json!(short);
        }
        laid(&sources, &file);
        assert_eq!(
            unplaced(&sources),
            says,
            "a file that says{counted} beside its runs"
        );
    }
}

// A placer that holds nothing says so, which is another word than
// none: a machine with no such file, or measured where no queue's
// record is looked for, says nothing of runs unplaced at all.
#[test]
fn a_placer_holding_nothing_says_none_waiting_and_a_machine_with_no_file_says_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    let sources = a_data_home(home.path());
    assert_eq!(unplaced(&sources), Value::Null, "no file is laid there");
    let (at, said_at) = ago(5);
    laid(
        &sources,
        &format!("{{\"v\":1,\"at\":{at},\"runs\":0,\"cores\":0,\"longestSeconds\":0}}"),
    );
    assert_eq!(
        unplaced(&sources),
        json!({"said_at": said_at, "runs": 0, "cores": 0, "longest_seconds": 0}),
        "nothing waits, said, so a quiet placer is told from a silent one"
    );
    assert_eq!(
        unplaced(&Sources::nowhere()),
        Value::Null,
        "no queue's record is looked for, so no file beside one"
    );
}

// A file that can't be read as one of this shape says nothing: the
// machine is measured all the same, and never on a guess.
#[test]
fn a_file_past_reading_says_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    let sources = a_data_home(home.path());
    let (at, _) = ago(5);
    let whole = format!("\"at\":{at},\"runs\":3,\"cores\":40,\"longestSeconds\":950");
    let long = format!("{{\"v\":1,{whole},\"more\":\"{}\"}}", "x".repeat(70_000));
    for said in [
        "not a record".to_owned(),
        format!("[1,{at},3,40,950]"),
        format!("{{{whole}}}"),
        format!("{{\"v\":2,{whole}}}"),
        format!("{{\"v\":1,\"at\":{at},\"runs\":3,\"cores\":40}}"),
        format!("{{\"v\":1,\"at\":{at},\"runs\":\"3\",\"cores\":40,\"longestSeconds\":950}}"),
        format!("{{\"v\":1,\"at\":{at},\"runs\":-3,\"cores\":40,\"longestSeconds\":950}}"),
        format!("{{\"v\":1,\"at\":{at},\"runs\":3,\"cores\":40.5,\"longestSeconds\":950}}"),
        format!("{{\"v\":1,\"at\":\"{at}\",\"runs\":3,\"cores\":40,\"longestSeconds\":950}}"),
        format!("{{\"v\":1,{whole},\"runs\":0}}"),
        long,
    ] {
        laid(&sources, &said);
        assert_eq!(
            unplaced(&sources),
            Value::Null,
            "{said:.70} is no word of runs unplaced"
        );
    }
    let file = home.path().join("mycelium").join(FILE);
    std::fs::remove_file(&file).expect("the file goes");
    std::fs::create_dir(&file).expect("a folder in its place");
    assert_eq!(unplaced(&sources), Value::Null, "a folder is no file");
}

// A file its placer stopped keeping says nothing once it is an hour
// old, so a placer that stopped holds no machine up for as long as
// its last word lies there; nor does one dated further ahead than
// two clocks drift, which would read as fresh for as long.
#[test]
fn a_file_its_placer_left_behind_or_dated_ahead_says_nothing() {
    let home = tempfile::tempdir().expect("a folder");
    let sources = a_data_home(home.path());
    for (behind, said) in [
        (SAID_WITHIN - 60, true),
        (SAID_WITHIN + 60, false),
        (86_400, false),
        (-(AHEAD_MOST - 60), true),
        (-(AHEAD_MOST + 60), false),
    ] {
        let (file, says) = three_runs(behind, "");
        laid(&sources, &file);
        assert_eq!(
            unplaced(&sources),
            if said { says } else { Value::Null },
            "a file laid {behind} seconds ago"
        );
    }
}

// What another node says its machine holds unplaced is kept and said
// again as it was heard, however old: a reader weighs its time. A
// word in no shape known here, one whose time is no instant among
// them, is read as none said and costs the record nothing else.
#[test]
fn runs_unplaced_heard_are_said_again_and_a_word_in_no_shape_known_costs_only_itself() {
    let heard = |word: Value| {
        let mut said =
            serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a machine's record");
        said["unplaced"] = word;
        let machine: Machine = serde_json::from_value(said).expect("a record that is read");
        let again = serde_json::to_value(&machine).expect("the record said again");
        (machine.name, again["unplaced"].clone())
    };
    let whole = json!({
        "said_at": "2026-12-16T15:40:00Z", "runs": 3, "cores": 40, "longest_seconds": 950
    });
    assert_eq!(
        heard(whole.clone()),
        ("tern".to_owned(), whole.clone()),
        "a word in the shape known here is kept as it was said"
    );
    let mut newer = whole.clone();
    newer["unasked"] = json!(4);
    assert_eq!(
        heard(newer),
        ("tern".to_owned(), whole.clone()),
        "a key a newer node says beside them is passed over"
    );
    let mut short = whole.clone();
    short["machines_short"] = json!(3);
    assert_eq!(
        heard(short.clone()),
        ("tern".to_owned(), short.clone()),
        "how many machines its count is short by is kept with the rest"
    );
    short["machines_short"] = json!(null);
    assert_eq!(
        heard(short.clone()),
        ("tern".to_owned(), whole),
        "said as null it is none said, and left out when said again"
    );
    for unknown in [json!("3"), json!(-1), json!(2.5), json!([3])] {
        short["machines_short"] = unknown.clone();
        assert_eq!(
            heard(short.clone()),
            ("tern".to_owned(), Value::Null),
            "machines short said as {unknown} makes the word one in no shape known"
        );
    }
    for unknown in [
        json!(3),
        json!(["2026-12-16T15:40:00Z", 3, 40, 950]),
        json!({"runs": 3, "cores": 40, "longest_seconds": 950}),
        json!({"said_at": "2026-12-16T15:40:00Z", "runs": 3, "cores": 40}),
        json!({"said_at": "lately", "runs": 3, "cores": 40, "longest_seconds": 950}),
        json!({"said_at": 1_797_435_600, "runs": 3, "cores": 40, "longest_seconds": 950}),
        json!({"said_at": "2026-12-16T15:40:00Z", "runs": -1, "cores": 40, "longest_seconds": 9}),
        json!({"said_at": "2026-12-16T15:40:00Z", "runs": 3, "cores": "40", "longest_seconds": 9}),
    ] {
        assert_eq!(
            heard(unknown.clone()),
            ("tern".to_owned(), Value::Null),
            "{unknown} is no word known here, and the machine is read all the same"
        );
    }
}

// A record read from the text a node sends, and one under each
// reader that holds the record whole before it reads it, keeps the
// word where it is whole and the rest of the machine where it can't
// be read at all.
#[test]
fn runs_unplaced_are_kept_from_text_and_through_each_reader_that_holds_the_record_first() {
    let whole = json!({
        "said_at": "2026-12-16T15:40:00Z", "runs": 3, "cores": 40, "longest_seconds": 950
    });
    assert_eq!(
        heard_from_text("unplaced", &whole.to_string()),
        whole,
        "runs unplaced said whole are kept from text"
    );
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for word in ["1e999".to_owned(), deep] {
        assert_eq!(
            heard_from_text("unplaced", &word),
            Value::Null,
            "{word:.60} is none said"
        );
    }
    for (word, kept) in [(whole.clone(), whole), (json!(7), Value::Null)] {
        let said = said_with("unplaced", &word.to_string());
        for (reader, read) in held_first(&said) {
            let machine =
                read.unwrap_or_else(|why| panic!("{word} under {reader} costs the record: {why}"));
            assert_eq!(machine.name, "tern", "the rest of it under {reader}");
            assert_eq!(
                serde_json::to_value(machine).expect("a record")["unplaced"],
                kept,
                "{word} under {reader}"
            );
        }
    }
}
