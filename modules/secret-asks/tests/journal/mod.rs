//! What the engine says to the journal in lines of its own, read here
//! as its standard error would carry each. The journal takes a field
//! to end at its line's end, reads a unit's standard error a line at
//! a time, and takes each such line's level from the mark it begins
//! with, and an asker writes its ask's file: whatever of that a line
//! says could begin a line of its own, at any level, in the daemon's
//! name. A releaser's words for
//! a value it didn't read may be its manager's, which the manager keeps
//! out of every log, so no line says them either.

use std::sync::atomic::Ordering;

use secret_asks::told;
use serde_json::{Value, json};

use super::{Fault, MANAGERS, Stood};

/// What an asker writes to begin a line of its own, at error.
const FORGED: &str = "\n<3>secret-asks: forged";
/// The same, as a line may say it: on the line it was written in.
const HELD: &str = " <3>secret-asks: forged";
/// A fault of the machine's own, as a releaser words one.
const STOPPED: &str = "its manager stopped before it answered";

/// Whether a character ends a line for some reader of the journal or
/// turns its reading round: a control, a line or paragraph separator,
/// or a mark of direction.
fn ends_or_turns(one: char) -> bool {
    one.is_control()
        || matches!(
            one,
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}'
        )
        || ('\u{202a}'..='\u{202e}').contains(&one)
        || ('\u{2066}'..='\u{2069}').contains(&one)
}

impl Stood {
    /// Puts another ask up under `id`, the first as `changed` leaves
    /// it, and has the engine look at it. Answers what its file said.
    fn put_saying(&self, id: &str, changed: impl FnOnce(&mut Value)) -> Value {
        let first = std::fs::read_to_string(self.file()).expect("the ask reads");
        let mut ask: Value = serde_json::from_str(&first).expect("the ask is JSON");
        ask["id"] = json!(id);
        changed(&mut ask);
        let file = self.folder.join("asks").join(format!("{id}.ask.json"));
        std::fs::write(file, ask.to_string()).expect("another ask is written");
        self.engine.look();
        ask
    }

    /// Each line the engine said to the journal that names `id`, every
    /// line it said held to be one line first: nothing in it begins
    /// another, ends it early or turns its reading round.
    fn told_of(&self, id: &str) -> Vec<String> {
        let told = self
            .told
            .lock()
            .expect("the lines told are held by a thread that failed")
            .clone();
        for line in &told {
            assert!(
                !line.chars().any(ends_or_turns),
                "a line said to the journal holds what isn't one line's: {line:?}"
            );
            assert!(
                !line.contains(MANAGERS),
                "a line said to the journal holds a releaser's words for a value unread: {line}"
            );
        }
        told.into_iter()
            .filter(|line| line.contains(&format!("secret-asks: {id} ")))
            .collect()
    }

    /// The lines the journal was told of what a release of the ask
    /// drawn failed for.
    fn told_it_failed(&self) -> Vec<String> {
        self.told_of(&self.id)
            .into_iter()
            .filter(|line| line.contains(" failed after "))
            .collect()
    }

    /// Says yes to the ask drawn with its releaser set to read no
    /// value, for `fault`, and answers what the journal was told the
    /// release failed for, once its answer is written.
    fn told_of_a_value_unread(&self, fault: Fault) -> Vec<String> {
        *self
            .unread
            .lock()
            .expect("how a value goes unread is held by a thread that failed") = Some(fault);
        let answer = self.engine.release(&self.yes());
        assert_eq!(answer["releasing"], true, "the yes: {answer}");
        let written = self.released();
        assert_eq!(
            (written["state"].as_str(), written["why"].as_str()),
            (Some("failed"), Some(MANAGERS)),
            "the asker isn't told its value wasn't read, in its releaser's words: {written}"
        );
        assert_eq!(
            self.read.load(Ordering::SeqCst),
            1,
            "the value wasn't asked for once"
        );
        self.told_it_failed()
    }
}

#[test]
fn an_asks_session_and_item_begin_no_journal_line_of_their_own() {
    // The line saying who asked for what was written with the ask's
    // session and item as its file gave them, so a line break and a
    // mark in either began a line of the daemon's own at any level (a
    // council, 2026-12-13).
    let stood = Stood::with_an_ask("forged-asked");
    let id = "a".repeat(32);
    let ask = stood.put_saying(&id, |ask| {
        ask["session"] = json!(format!("s{FORGED}"));
        ask["item"] = json!(format!("an item{FORGED}"));
    });
    let argv: Vec<&str> = ask["argv"]
        .as_array()
        .expect("the ask names a command")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let tree = ask["tree"].as_str().expect("the ask names a tree");
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} asked by s{HELD} for an item{HELD} to run {argv:?} in {tree}"
        )],
        "the journal's line for an ask whose session and item each hold a line break and a mark"
    );
}

#[test]
fn a_file_that_is_no_ask_begins_no_journal_line_with_what_it_says() {
    // Why a file is no ask may quote the file, as the name it would
    // give its value is quoted, and the line saying it was refused
    // said that why as it came.
    let stood = Stood::with_an_ask("forged-refused");
    let id = "b".repeat(32);
    stood.put_saying(&id, |ask| ask["given"] = json!(format!("X{FORGED}")));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} refused: not an ask: X{HELD} can't carry a value"
        )],
        "the journal's line for a file refused as no ask, whose why quotes a line break and a mark"
    );
}

#[test]
fn a_line_holds_nothing_that_ends_it_early_or_turns_its_reading_round() {
    // A line feed isn't all that ends a line for whoever reads the
    // journal: a carriage return, a control of the second set and the
    // line and paragraph separators do in a terminal or a reader, and
    // a mark of direction has what follows read as though it came
    // first. Each such mark is laid, the ends of each run of them
    // among them, so none is let through by a list a mark short.
    let marks: Vec<char> = "\r\u{85}\u{7f}\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}"
        .chars()
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}')
        .collect();
    let session: String = marks.iter().flat_map(|mark| ['x', *mark]).collect();
    let stood = Stood::with_an_ask("forged-marks");
    let id = "c".repeat(32);
    stood.put_saying(&id, |ask| ask["session"] = json!(session.as_str()));
    let told = stood.told_of(&id);
    let spaced = "x ".repeat(marks.len());
    assert!(
        told.len() == 1 && told[0].contains(&format!(" asked by {spaced} for ")),
        "the journal's line for an ask whose session holds marks that end or turn a line: {told:?}"
    );
}

#[test]
fn a_value_unread_for_no_fault_of_the_machines_is_a_notice_with_no_why() {
    // A releaser's why for a value it didn't read may be its manager's
    // own words, and an everyday end, as a prompt left alone is, is no
    // warning. The line sent its reader to the ask's answer and its
    // row for the why, which are gone in minutes and aren't his to
    // read (a council, 2026-12-13).
    let stood = Stood::with_an_ask("unread-everyday");
    assert_eq!(
        stood.told_of_a_value_unread(None),
        [format!(
            "<5>secret-asks: {} failed after its yes: its value wasn't read, by no fault of \
             the machine's that its releaser names; why is kept from the journal",
            stood.id
        )],
        "the journal's line for a yes whose value went unread for no fault of the machine's"
    );
}

#[test]
fn a_value_unread_for_a_fault_of_the_machines_is_a_warning_in_fixed_words() {
    // Every value unread was a notice with no why, a manager that
    // stopped or couldn't be run among them, so a fault of the
    // machine's own was said nowhere its keeper reads (a council,
    // 2026-12-13). A releaser names such a fault in words fixed as it
    // was built, which can hold no word of a manager's.
    let stood = Stood::with_an_ask("unread-fault");
    assert_eq!(
        stood.told_of_a_value_unread(Some(STOPPED)),
        [format!(
            "<4>secret-asks: {} failed after its yes: its value wasn't read: {STOPPED}",
            stood.id
        )],
        "the journal's line for a yes whose value went unread for a fault of the machine's"
    );
}

#[test]
fn a_command_not_made_is_said_with_why_on_one_line_at_warning() {
    // A command that couldn't be made or run is a fault of the
    // machine's own, and its why is the releaser's to word without the
    // value. It may name a path an asker chose, so it's held to one
    // line as every line is.
    let stood = Stood::with_an_ask("unmade-told");
    stood.unmade.store(true, Ordering::SeqCst);
    let answer = stood.engine.release(&stood.yes());
    assert_eq!(answer["releasing"], true, "the yes: {answer}");
    let written = stood.released();
    assert_eq!(written["state"], "failed", "the answer: {written}");
    assert_eq!(
        stood.told_it_failed(),
        [format!(
            "<4>secret-asks: {} failed after its yes: its place was led elsewhere <0>as its \
             command was made; tell your orchestrator",
            stood.id
        )],
        "the journal's line for a yes whose command couldn't be made"
    );
}

#[test]
fn an_ask_a_yes_takes_in_is_said_in_words_as_one_looked_at_is() {
    // A yes for another line than its ask's file draws takes that ask
    // in and has it drawn again. The journal was told who asked for
    // what only of an ask a look took in, so it named the first ask
    // alone while the one written over it ran at the next yes (a
    // council, 2026-12-13).
    let stood = Stood::with_an_ask("taken-in-told");
    let yes = stood.yes();
    let first = std::fs::read_to_string(stood.file()).expect("the ask reads");
    let mut ask: Value = serde_json::from_str(&first).expect("the ask is JSON");
    ask["item"] = json!("another item");
    std::fs::write(stood.file(), ask.to_string()).expect("the ask is written over");
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes for the line of an ask written over where it stood: {answer}"
    );
    let asked: Vec<String> = stood
        .told_of(&stood.id)
        .into_iter()
        .filter(|line| line.contains(" asked by "))
        .collect();
    assert!(
        asked.len() == 2 && asked[1].contains(" for another item to run "),
        "the journal isn't told once of each ask held, the one a yes took in last: {asked:?}"
    );
}

#[test]
fn a_yes_for_another_line_of_the_ask_held_is_said_as_no_ask_taken_in() {
    // A yes for a line drawn before its tree moved, or one carrying
    // no digest, finds the ask it holds and takes none in. The journal
    // was told who asked for what again at each, so one ask read there
    // as several (a council, 2026-12-13).
    let stood = Stood::with_an_ask("stale-line-told");
    let mut yes = stood.yes();
    yes["digest"] = json!("0".repeat(64));
    let answer = stood.engine.release(&yes);
    assert_eq!(
        answer["error"]["code"], "changed",
        "a yes for another line than its ask draws: {answer}"
    );
    let asked: Vec<String> = stood
        .told_of(&stood.id)
        .into_iter()
        .filter(|line| line.contains(" asked by "))
        .collect();
    assert_eq!(
        asked.len(),
        1,
        "the journal is told of an ask held and unchanged other than once: {asked:?}"
    );
}

/// The most bytes of one line the journal is told on standard error:
/// its mark and the daemon's name, then what it says.
const MOST_LINE: usize = "<6>secret-asks: ".len() + 2048;

#[test]
fn a_field_past_the_most_a_line_says_is_cut_and_begins_no_line_of_its_own() {
    // The journal cuts a line it reads at 48 KiB and takes what
    // follows as a line of its own, mark and all, and an ask's file
    // may hold 64 KiB with no field bounded: a session or a name
    // padded to the cut began a line of the asker's words with no
    // line break in it (a council, 2026-12-13).
    let stood = Stood::with_an_ask("long-line");
    let forged = HELD.trim_start();
    let id = "d".repeat(32);
    let padded = format!("{}{forged}", "S".repeat(49_200));
    stood.put_saying(&id, |ask| ask["given"] = json!(padded));
    let told = stood.told_of(&id);
    assert!(
        !told.is_empty(),
        "the journal is told nothing of an ask whose given name is past a line's most"
    );
    for line in told {
        assert!(
            line.len() <= MOST_LINE && !line.contains(forged),
            "a line saying an ask's given name past a line's most is {} bytes, or holds its end",
            line.len()
        );
        assert!(
            line.ends_with(" (cut)"),
            "a line cut short doesn't say it was cut: {:?}",
            &line[line.len().saturating_sub(40)..]
        );
    }
}

/// The most bytes of one field of an ask where a line names several,
/// as the engine has it.
const MOST_PART: usize = 384;

#[test]
fn a_session_past_a_fields_most_is_cut_and_its_line_still_names_the_rest() {
    // The cut was of the whole line alone, which falls wherever its
    // bytes run out: an asker that padded its session, said first,
    // had the item, the command and the tree left out of the journal,
    // and a grant's release says them in words nowhere else (a
    // council, 2026-12-13). The session's characters are of two bytes
    // after its first, so the cut falls inside one and is made at the
    // end of the one before.
    let stood = Stood::with_an_ask("long-field");
    let id = "c".repeat(32);
    let forged = HELD.trim_start();
    let padded = format!("x{}{forged}", "\u{e9}".repeat(30_000));
    let ask = stood.put_saying(&id, |ask| ask["session"] = json!(padded));
    let argv: Vec<&str> = ask["argv"]
        .as_array()
        .expect("the ask names a command")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let (item, tree) = (
        ask["item"].as_str().expect("the ask names an item"),
        ask["tree"].as_str().expect("the ask names a tree"),
    );
    let kept = format!("x{}", "\u{e9}".repeat((MOST_PART - " (cut)".len() - 1) / 2));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} asked by {kept} (cut) for {item} to run {argv:?} in {tree}"
        )],
        "the journal's line for an ask whose session is past a field's most"
    );
}

#[test]
fn an_item_a_command_and_a_tree_past_a_fields_most_are_each_cut_on_their_own() {
    // The session is one of four an ask's line names, and each is
    // its asker's to write at any length: one left whole pushes what
    // follows it past the line's own cut as the session did.
    let stood = Stood::with_an_ask("long-fields");
    let first: Value =
        serde_json::from_str(&std::fs::read_to_string(stood.file()).expect("the ask reads"))
            .expect("the ask is JSON");
    let text = |field: &str| first[field].as_str().unwrap_or_default().to_owned();
    let (session, item, tree) = (text("session"), text("item"), text("tree"));
    let words: Vec<&str> = first["argv"]
        .as_array()
        .expect("the ask names a command")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let argv = format!("{words:?}");
    let padded = "S".repeat(3000);
    let kept = |ahead: usize| "S".repeat(MOST_PART - " (cut)".len() - ahead);
    for (id, field, said) in [
        (
            "e".repeat(32),
            "item",
            format!("{session} for {} (cut) to run {argv} in {tree}", kept(0)),
        ),
        (
            "f".repeat(32),
            "argv",
            format!("{session} for {item} to run [\"{} (cut) in {tree}", kept(2)),
        ),
        (
            "9".repeat(32),
            "tree",
            format!("{session} for {item} to run {argv} in {} (cut)", kept(3)),
        ),
    ] {
        stood.put_saying(&id, |ask| {
            ask[field] = if field == "argv" {
                json!([padded])
            } else {
                json!(padded)
            };
        });
        assert_eq!(
            stood.told_of(&id),
            [format!("<6>secret-asks: {id} asked by {said}")],
            "the journal's line for an ask whose {field} is past a field's most"
        );
    }
}

#[test]
fn the_fields_the_journal_is_sent_hold_an_askers_words_on_their_own_line() {
    // The cases above read each line as standard error carries it,
    // which is how a line goes only where the journal can't be told.
    // The journal is sent fields, one a line, where a line break in
    // what an asker wrote would begin a field of its own: a level,
    // or other words in the daemon's name (a council, 2026-12-13).
    assert_eq!(
        told::fields(4, "x\nPRIORITY=2\nMESSAGE=forged"),
        "PRIORITY=4\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE=x PRIORITY=2 MESSAGE=forged\n",
        "the fields sent for a line whose words hold line breaks and fields of their own"
    );
    for level in 3..=6 {
        let sent = told::fields(level, "said");
        assert!(
            sent.starts_with(&format!("PRIORITY={level}\n")),
            "the fields sent for a line at level {level} say another: {sent:?}"
        );
    }
    let sent = told::fields(6, &"\u{e9}".repeat(2000));
    let message = sent
        .lines()
        .find_map(|field| field.strip_prefix("MESSAGE="))
        .unwrap_or_default();
    assert!(
        sent.lines().count() == 3 && message.len() <= 2048 && message.ends_with(" (cut)"),
        "the fields sent for words past a line's most aren't three, or their message is {} \
         bytes and isn't said to be cut",
        message.len()
    );
}
