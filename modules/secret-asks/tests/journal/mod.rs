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

use super::fields::hash_of;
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
    // Each is said in quotes, its line break written as an escape.
    let (session, item) = (format!("s{FORGED}"), format!("an item{FORGED}"));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} asked by {session:?} for {item:?} to run {argv:?} in {tree:?}"
        )],
        "the journal's line for an ask whose session and item each hold a line break and a mark"
    );
}

#[test]
fn a_file_that_is_no_ask_begins_no_journal_line_with_what_it_says() {
    // Why a file is no ask may quote the file, as the name it would
    // give its value is quoted, and the line saying it was refused
    // said that why as it came. The name is said in quotes, as each
    // field an asker writes is: bare on its one line, it could still
    // hold the engine's own words for a release, which whoever
    // searches the journal for releases then found (a council,
    // 2026-12-13).
    let stood = Stood::with_an_ask("forged-refused");
    let id = "b".repeat(32);
    let given = format!("X{FORGED} released by grant to \"you\" for \"an item\"");
    stood.put_saying(&id, |ask| ask["given"] = json!(given));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} refused: not an ask: {given:?} can't carry a value"
        )],
        "the journal's line for a file refused as no ask, whose why quotes a line break, a \
         mark and the engine's words for a release"
    );
    // The asker reads the same words in its ask's answer.
    let answer = stood.folder.join("asks").join(format!("{id}.answer.json"));
    let answered: Value = serde_json::from_str(
        &std::fs::read_to_string(answer).expect("the refused file is answered"),
    )
    .expect("an answer is JSON");
    assert_eq!(
        answered["why"],
        json!(format!("not an ask: {given:?} can't carry a value")),
        "the why of the answer to a file refused for the name it gives its value"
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
    // They are laid at the door every line goes through, since each
    // field an asker writes is said in quotes, with each written as
    // an escape before the line is held, and shows nothing of what
    // holds a line.
    let marks: Vec<char> = "\r\u{85}\u{7f}\u{61c}\u{200e}\u{200f}\u{2028}\u{2029}"
        .chars()
        .chain('\u{202a}'..='\u{202e}')
        .chain('\u{2066}'..='\u{2069}')
        .collect();
    let given: String = marks.iter().flat_map(|mark| ['x', *mark]).collect();
    assert_eq!(
        told::line(6, &format!("refused: {given} can't carry a value")),
        format!(
            "<6>secret-asks: refused: {} can't carry a value",
            "x ".repeat(marks.len())
        ),
        "a line whose words hold marks that end or turn a line"
    );
    // The same in the name an ask gives its value, which a refusal
    // says: no mark reaches the line, and none of its escapes is cut
    // through. In quotes the name comes to 144 bytes, past its 128,
    // so it is cut: of the 108 its mark leaves, each end has 54,
    // and the next escape at either end is eight bytes where under
    // eight are left.
    let stood = Stood::with_an_ask("forged-marks");
    let id = "c".repeat(32);
    stood.put_saying(&id, |ask| ask["given"] = json!(given.as_str()));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} refused: not an ask: \
             \"x\\rx\\u{{85}}x\\u{{7f}}x\\u{{61c}}x\\u{{200e}}x\\u{{200f}}x\\u{{2028}}x\" (cut 15 \
             bytes) \"x\\u{{202d}}x\\u{{202e}}x\\u{{2066}}x\\u{{2067}}x\\u{{2068}}x\\u{{2069}}\" \
             can't carry a value"
        )],
        "the journal's line for an ask whose value's name holds marks that end or turn a line"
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
        asked.len() == 2 && asked[1].contains(" for \"another item\" to run "),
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
    // line break in it (a council, 2026-12-13). Each field is now
    // held to a share before its line is, so the line's own cut is
    // laid at the door every line goes through, in letters of one
    // byte and of two. The letters of two stand after one of one,
    // so the cut falls inside a letter and is made at its start, a
    // byte short of the most: made at its end, the line passed its
    // most by one.
    let forged = HELD.trim_start();
    for (words, length) in [
        ("S".repeat(49_200), MOST_LINE),
        (format!("x{}", "\u{e9}".repeat(49_200)), MOST_LINE - 1),
    ] {
        let line = told::line(6, &format!("{words}{forged}"));
        assert!(
            line.len() == length && !line.contains(forged),
            "a line of words past a line's most is {} bytes for {length}, or holds their end",
            line.len()
        );
        assert!(
            line.ends_with(" (cut)"),
            "a line cut short doesn't say it was cut: {:?}",
            &line[line.len().saturating_sub(40)..]
        );
    }
    // The name an ask gives its value is such a field: of 128 bytes
    // its mark takes 23, and each end has half of the 105 left.
    let stood = Stood::with_an_ask("long-line");
    let id = "d".repeat(32);
    let padded = format!("{}{forged}", "S".repeat(49_200));
    stood.put_saying(&id, |ask| ask["given"] = json!(padded));
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} refused: not an ask: {:?} (cut {} bytes) {:?} can't carry \
             a value",
            "S".repeat(53),
            padded.len() - 53 - 52,
            format!("{}{forged}", "S".repeat(52 - forged.len()))
        )],
        "the journal's line for an ask whose value's name is past its share"
    );
}

/// The most bytes of an ask's session, item, command and place where
/// a line names the four, as the engine has them. Held here by their
/// numbers, so a share that moves is a case that fails.
const SHARES: [usize; 4] = [128, 256, 1024, 384];

/// What a line says of `said`, a field past `most` bytes whose
/// characters are each one byte written as itself: its start and
/// its end, each in quotes, about the count of the bytes left out.
/// The two ends share what the mark between them leaves: its four
/// quotes and the count, which is no longer than a count of all of
/// the field's bytes.
fn cut_to(said: &str, most: usize) -> String {
    let room = most - 4 - format!(" (cut {} bytes) ", said.len()).len();
    let (head, tail) = (room - room / 2, room / 2);
    format!(
        "{:?} (cut {} bytes) {:?}",
        &said[..head],
        said.len() - head - tail,
        &said[said.len() - tail..]
    )
}

/// A field of 3000 bytes whose start and end differ, so what is
/// kept of each end is told from what is kept of the other.
fn long() -> String {
    format!("{}{}", "A".repeat(1500), "Z".repeat(1500))
}

#[test]
fn a_session_past_its_share_is_cut_and_its_line_still_names_the_rest() {
    // The cut was of the whole line alone, which falls wherever its
    // bytes run out: an asker that padded its session, said first,
    // had the item, the command and the tree left out of the journal,
    // and a grant's release says them in words nowhere else (a
    // council, 2026-12-13). The session's characters between its
    // first and its last are each written as an escape of six bytes,
    // so the cut at each end falls inside one and is made at the
    // edge of the one beside it.
    let stood = Stood::with_an_ask("long-field");
    let id = "c".repeat(32);
    let padded = format!("x{}y", "\u{e9}".repeat(30_000));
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
    // Each end is given half of what the share leaves once its mark
    // of 23 bytes is taken, 53 and 52: a character of one byte and
    // eight escapes, with four bytes and three over.
    let kept = "\\u{e9}".repeat(8);
    let left = padded.len() - 2 * (1 + 2 * 8);
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} asked by \"x{kept}\" (cut {left} bytes) \"{kept}y\" for \
             {item:?} to run {argv:?} in {tree:?}"
        )],
        "the journal's line for an ask whose session is past its share"
    );
}

#[test]
fn an_item_a_command_and_a_tree_past_their_shares_are_each_cut_on_their_own() {
    // The session is one of four an ask's line names, and each is
    // its asker's to write at any length: one left whole pushes what
    // follows it past the line's own cut as the session did. Each
    // keeps its end as well as its start: cut to its start alone, a
    // command was told by whatever its asker put first, and a tree
    // by the folders above it and never its own name (a council,
    // 2026-12-13).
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
    let padded = long();
    // A command that is cut spends two bytes on its brackets and 65
    // on the start of its hash, and its one word has the rest.
    let word = SHARES[2] - 2 - 65;
    let hash = hash_of(std::slice::from_ref(&padded));
    for (id, field, said) in [
        (
            "e".repeat(32),
            "item",
            format!(
                "{session:?} for {} to run {argv} in {tree:?}",
                cut_to(&padded, SHARES[1])
            ),
        ),
        (
            "f".repeat(32),
            "argv",
            format!(
                "{session:?} for {item:?} to run [{}]{hash} in {tree:?}",
                cut_to(&padded, word)
            ),
        ),
        (
            "9".repeat(32),
            "tree",
            format!(
                "{session:?} for {item:?} to run {argv} in {}",
                cut_to(&padded, SHARES[3])
            ),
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
            "the journal's line for an ask whose {field} is past its share"
        );
    }
}

/// What of `line` stands outside every pair of quotes: the engine's
/// own words, since each word of an asker's is said inside one.
fn outside_quotes(line: &str) -> String {
    let mut outside = String::new();
    let (mut quoted, mut escaped) = (false, false);
    for one in line.chars() {
        match (quoted, escaped, one) {
            (true, true, _) => escaped = false,
            (true, false, '\\') => escaped = true,
            (_, false, '"') => quoted = !quoted,
            (false, ..) => outside.push(one),
            (true, ..) => {}
        }
    }
    outside
}

#[test]
fn all_four_past_their_shares_are_each_still_said_and_the_line_is_cut_nowhere_else() {
    // The shares hold only while the four and the engine's own words
    // come to less than a line's most. Each case above pads one, so
    // a share raised until the four no longer fit had the line's own
    // cut fall inside the last again, with every case passing (a
    // council, 2026-12-13).
    let stood = Stood::with_an_ask("long-four");
    let id = "d".repeat(32);
    let padded = long();
    stood.put_saying(&id, |ask| {
        ask["session"] = json!(padded);
        ask["item"] = json!(padded);
        ask["argv"] = json!([padded]);
        ask["tree"] = json!(padded);
    });
    let told = stood.told_of(&id);
    assert_eq!(
        told,
        [format!(
            "<6>secret-asks: {id} asked by {} for {} to run [{}]{} in {}",
            cut_to(&padded, SHARES[0]),
            cut_to(&padded, SHARES[1]),
            cut_to(&padded, SHARES[2] - 2 - 65),
            hash_of(std::slice::from_ref(&padded)),
            cut_to(&padded, SHARES[3])
        )],
        "the journal's line for an ask whose session, item, command and tree are each past \
         their share"
    );
}

#[test]
fn all_four_at_their_shares_are_each_said_whole_and_the_line_is_cut_nowhere() {
    // A field past its share is said in a little less than it, so
    // the longest line the four make is of each exactly at its
    // share, whole. What this holds is that a field at its share is
    // said whole through the engine, each share wired to its own
    // field. It doesn't show the engine's own words outgrowing what
    // the shares leave them: this line's are the shorter of the two
    // shapes, and a line's most leaves them more than they are
    // held to, so that is the compiler's to refuse, by the bound
    // beside the words (two councils, 2026-12-13). In quotes a
    // field is two bytes more than its letters, and a command of
    // one word four.
    let stood = Stood::with_an_ask("whole-four");
    let id = "a".repeat(32);
    let [session, item, word, tree] = [
        "s".repeat(SHARES[0] - 2),
        "i".repeat(SHARES[1] - 2),
        "w".repeat(SHARES[2] - 4),
        "t".repeat(SHARES[3] - 2),
    ];
    stood.put_saying(&id, |ask| {
        ask["session"] = json!(session);
        ask["item"] = json!(item);
        ask["argv"] = json!([word]);
        ask["tree"] = json!(tree);
    });
    assert_eq!(
        stood.told_of(&id),
        [format!(
            "<6>secret-asks: {id} asked by {session:?} for {item:?} to run [{word:?}] in \
             {tree:?}"
        )],
        "the journal's line for an ask whose session, item, command and tree are each \
         exactly at their share"
    );
}

#[test]
fn a_field_of_quotes_from_another_set_reads_by_eye_as_no_field_but_itself() {
    // A quote of the first set is escaped, so a parser that counts
    // them is never fooled. A prime, which a terminal draws nearly
    // as one, was written as itself, with no backslash before it:
    // read by eye, such a session named a harmless item, command
    // and tree before the real ones (a council, 2026-12-13).
    let stood = Stood::with_an_ask("forged-primes");
    let id = "2".repeat(32);
    let session = "you\u{2033} for \u{2033}op://Private/Harmless/password\u{2033} to run \
                   [\u{2033}true\u{2033}] in \u{2033}/home/x";
    stood.put_saying(&id, |ask| ask["session"] = json!(session));
    let told = stood.told_of(&id);
    assert!(
        told.len() == 1
            && told[0].is_ascii()
            && told[0].contains(&format!(
                " asked by \"{}\" for ",
                session.replace('\u{2033}', "\\u{2033}")
            )),
        "the line doesn't say a session of primes whole, each prime as its escape: {told:?}"
    );
}

#[test]
fn a_field_holding_the_engines_own_words_reads_as_no_field_but_itself() {
    // Said bare, a session that held the words the engine lays
    // between the four read as the engine's own item, command and
    // tree, with the real ones after it, and one ending in the mark
    // of a cut read as cut (a council, 2026-12-13). In quotes, what
    // stands outside them is the engine's alone.
    let stood = Stood::with_an_ask("forged-fields");
    let id = "1".repeat(32);
    let session = "you for \"op://Private/Harmless/password\" to run [\"true\"] in \
                   \"/home/x\" (cut 9 bytes) \"\"";
    let tree = "/real for \"an item\" to run [\"y\"] in \"/z\"";
    let ask = stood.put_saying(&id, |ask| {
        ask["session"] = json!(session);
        ask["tree"] = json!(tree);
    });
    let item = ask["item"].as_str().expect("the ask names an item");
    let words = ask["argv"]
        .as_array()
        .expect("the ask names a command")
        .len();
    let told = stood.told_of(&id);
    assert_eq!(told.len(), 1, "the lines naming the ask: {told:?}");
    assert!(
        told[0].contains(&format!(" asked by {session:?} for {item:?} to run ["))
            && told[0].ends_with(&format!("] in {tree:?}")),
        "the line doesn't say the session and the tree whole, each in quotes: {told:?}"
    );
    assert_eq!(
        outside_quotes(&told[0]),
        format!(
            "<6>secret-asks: {id} asked by  for  to run [{}] in ",
            vec![""; words].join(", ")
        ),
        "what stands outside quotes on a line whose session and tree hold the engine's words"
    );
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
