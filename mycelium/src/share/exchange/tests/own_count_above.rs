//! A file another machine holds under a count of this machine's own
//! above the one this machine holds: this machine's ledger went
//! back, and what it wrote since stands at a version the other's
//! copy reads newer than. A file of entries that are only ever added
//! is joined, so no entry goes; any other is taken as it was.

use super::*;

/// The journal skiff's sessions keep of [`QUEST`] on one day.
const DAY: &str = "attachments/journey/2026-12-18-from-skiff.md";

/// A day's journal holding `entries`, newest first.
fn journal(entries: &[&str]) -> String {
    let entry = |entry: &&str| format!("- **2026-12-18 {entry}\n");
    format!(
        "# 🌄 Journey\n\n{}",
        entries.iter().map(entry).collect::<String>()
    )
}

/// Skiff and kestrel, two machines that share [`QUEST`]. Skiff wrote
/// `path` as each of `texts` in turn, the last of them after its
/// ledger went back to the first: kestrel holds the last but one,
/// under a count of skiff's that skiff holds no longer.
fn written_past_a_count_gone_back(path: &str, texts: [&str; 4]) -> (Machine, Machine) {
    let key = format!("record/{path}");
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", "# Shared\n");
    skiff.write(path, texts[0]);
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    talk(&mut near, &mut far);
    let ledger = skiff.places.ledgers().read(QUEST).expect("skiff's ledger");
    let first = ledger.files.get(&key).cloned().expect("the file entered");
    for text in &texts[1..3] {
        skiff.write(path, text);
        talk(&mut near, &mut far);
    }
    assert_eq!(
        kestrel.read(path).as_deref(),
        Some(texts[2]),
        "kestrel took it"
    );
    drop((near, far));

    let mut held = skiff
        .places
        .ledgers()
        .hold(QUEST)
        .expect("skiff's ledger held");
    held.ledger.enter(
        key.clone(),
        Entry {
            seen: None,
            ..first
        },
    );
    // Gone back whole, it holds no count the file was weighed at
    // since, which its next change would count from above.
    held.ledger.weighed.clear();
    held.keep().expect("its count put back");
    drop(held);
    skiff.write(path, texts[3]);
    let mut looks = skiff.exchange(&kestrel);
    looks.watch.hear_anything();
    looks.look().expect("skiff looks");
    drop(looks);
    let ours = skiff.places.ledgers().read(QUEST).expect("skiff's ledger");
    let theirs = kestrel
        .places
        .ledgers()
        .read(QUEST)
        .expect("kestrel's ledger");
    let (ours, theirs) = (ours.state_of(&key), theirs.state_of(&key));
    assert_eq!(
        (
            ours.version.count_of("skiff"),
            theirs.version.count_of("skiff")
        ),
        (2, 3),
        "skiff counts its last write below the count kestrel holds of it"
    );
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    (skiff, kestrel)
}

/// What skiff and kestrel each hold of `path`.
fn held_of(skiff: &Machine, kestrel: &Machine, path: &str) -> (Option<String>, Option<String>) {
    (skiff.read(path), kestrel.read(path))
}

// A day's journal at home holds three entries where another
// machine's copy of it holds four. Home's ledger went back: an
// older build wrote it whole from a state hours old. The entry home
// writes next stands under a count below the one the other machine
// holds of an earlier text, which reads as the newer and is taken
// over it.
#[test]
fn a_days_journal_under_a_count_gone_back_keeps_the_entry_written_since() {
    let (one, two) = ("05:10 -05:00**: one", "05:40 -05:00**: two");
    let (three, four) = ("06:25 -05:00**: three", "08:06 -05:00**: four");
    let texts = [
        journal(&[one]),
        journal(&[two, one]),
        journal(&[three, two, one]),
        journal(&[four, three, one]),
    ];
    let texts = texts.each_ref().map(String::as_str);
    let before = crate::lines::said().len();
    let (skiff, kestrel) = written_past_a_count_gone_back(DAY, texts);
    let joined = journal(&[four, three, two, one]);
    assert_eq!(
        held_of(&skiff, &kestrel, DAY),
        (Some(joined.clone()), Some(joined)),
        "every entry either machine held stands on both, newest first"
    );
    let said = said_since(before, DAY);
    assert!(
        said.iter().any(|line| line.ends_with(SAID_JOINED)),
        "and skiff's log says its count went back and the two were joined: {said:?}"
    );
}

/// How skiff's log ends its line of a file joined so, past the file,
/// the hypha and the machine it came from.
/// The second part of the journal skiff's sessions keep of [`QUEST`]
/// on that day, begun once the day's first file was full.
const PART: &str = "attachments/journey/2026-12-18.2-from-skiff.md";

// A later part of a day is entries as the day's first file is: an
// entry standing in two copies of one part under two hashes is held
// once, and the entry only one copy holds is not lost.
#[test]
fn a_later_part_of_a_day_under_a_count_gone_back_keeps_the_entry_written_since() {
    let (one, two) = ("05:10 -05:00**: one", "05:40 -05:00**: two");
    let (three, four) = ("06:25 -05:00**: three", "08:06 -05:00**: four");
    let texts = [
        journal(&[one]),
        journal(&[two, one]),
        journal(&[three, two, one]),
        journal(&[four, three, one]),
    ];
    let texts = texts.each_ref().map(String::as_str);
    let before = crate::lines::said().len();
    let (skiff, kestrel) = written_past_a_count_gone_back(PART, texts);
    let joined = journal(&[four, three, two, one]);
    assert_eq!(
        held_of(&skiff, &kestrel, PART),
        (Some(joined.clone()), Some(joined)),
        "every entry either machine held of the part stands on both, once, newest first"
    );
    let said = said_since(before, PART);
    assert!(
        said.iter().any(|line| line.ends_with(SAID_JOINED)),
        "and the log says the part's copies were joined: {said:?}"
    );
}

const SAID_JOINED: &str = "names this machine's own count of it above the one held here, so \
                           this machine lost count of it: the entries of both copies are \
                           joined and held as newer than both";

// A hypha's journey in one file is entries too, a day to each.
#[test]
fn a_journey_under_a_count_gone_back_keeps_the_entry_written_since() {
    let journey = |entries: &[&str]| {
        let entry = |entry: &&str| format!("- **2026-12-{entry}\n");
        format!(
            "# Journey\n\n{}",
            entries.iter().map(entry).collect::<String>()
        )
    };
    let (one, two, three, four) = ("15**: one", "16**: two", "17**: three", "18**: four");
    let texts = [
        journey(&[one]),
        journey(&[two, one]),
        journey(&[three, two, one]),
        journey(&[four, three, one]),
    ];
    let texts = texts.each_ref().map(String::as_str);
    let (skiff, kestrel) = written_past_a_count_gone_back("JOURNEY.md", texts);
    let joined = journey(&[four, three, two, one]);
    assert_eq!(
        held_of(&skiff, &kestrel, "JOURNEY.md"),
        (Some(joined.clone()), Some(joined)),
        "every entry either machine held stands on both, newest first"
    );
}

// And so is the harness log, a line to each.
#[test]
fn a_harness_log_under_a_count_gone_back_keeps_the_line_written_since() {
    let line = |second: u8| format!("2026-12-18T10:00:0{second}Z line {second}\n");
    let texts = [
        line(1),
        line(1) + &line(2),
        line(1) + &line(2) + &line(3),
        line(1) + &line(3) + &line(4),
    ];
    let texts = texts.each_ref().map(String::as_str);
    let (skiff, kestrel) = written_past_a_count_gone_back("harness.log", texts);
    let joined = line(1) + &line(2) + &line(3) + &line(4);
    assert_eq!(
        held_of(&skiff, &kestrel, "harness.log"),
        (Some(joined.clone()), Some(joined)),
        "every line either machine held stands on both, in the order of their times"
    );
}

// A file of no such shape is taken as it was: what skiff wrote under
// the count gone back gives way to the copy held above it. Nothing
// says which of two texts of a plan or of notes is the newer but
// their versions, and a join by line could bring back what the newer
// took out.
#[test]
fn any_other_file_under_a_count_gone_back_is_taken_as_the_other_holds_it() {
    const NOTES: &str = "attachments/notes.md";
    let texts = [
        "one\n",
        "one\ntwo\n",
        "one\ntwo\nthree\n",
        "one\nthree\nfour\n",
    ];
    let (skiff, kestrel) = written_past_a_count_gone_back(NOTES, texts);
    assert_eq!(
        held_of(&skiff, &kestrel, NOTES),
        (Some(texts[2].to_owned()), Some(texts[2].to_owned())),
        "both hold the copy kestrel held, under the higher count"
    );
    assert!(
        none_beside(&skiff, NOTES, "kestrel") && none_beside(&kestrel, NOTES, "skiff"),
        "with no copy put beside on either"
    );
}

// Nor is a day's journal joined where skiff's holds no entry that
// kestrel's lacks: kestrel's is the join, and is taken as it is, at
// the version kestrel holds it, with nothing said of a join.
#[test]
fn a_days_journal_that_holds_nothing_more_is_taken_as_the_other_holds_it() {
    let (one, two, three) = (
        "05:10 -05:00**: one",
        "05:40 -05:00**: two",
        "06:25 -05:00**: three",
    );
    let texts = [
        journal(&[one]),
        journal(&[two, one]),
        journal(&[three, two, one]),
        journal(&[three, one]),
    ];
    let texts = texts.each_ref().map(String::as_str);
    let before = crate::lines::said().len();
    let (skiff, kestrel) = written_past_a_count_gone_back(DAY, texts);
    assert_eq!(
        held_of(&skiff, &kestrel, DAY),
        (Some(texts[2].to_owned()), Some(texts[2].to_owned())),
        "both hold the copy kestrel held, which holds every entry of skiff's"
    );
    let said = said_since(before, DAY);
    assert!(
        !said.iter().any(|line| line.ends_with(SAID_JOINED)),
        "and no log says a join was made: {said:?}"
    );
}

// Nor is a day's journal joined where the two can't be with nothing
// lost: text above the first entry that only one holds is no entry,
// and would be dropped.
#[test]
fn a_days_journal_that_cant_be_joined_whole_is_taken_as_the_other_holds_it() {
    let texts = [
        "one\n",
        "one\ntwo\n",
        "one\ntwo\nthree\n",
        "one\nthree\nfour\n",
    ];
    let (skiff, kestrel) = written_past_a_count_gone_back(DAY, texts);
    assert_eq!(
        held_of(&skiff, &kestrel, DAY),
        (Some(texts[2].to_owned()), Some(texts[2].to_owned())),
        "both hold the copy kestrel held, under the higher count"
    );
}
