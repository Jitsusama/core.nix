//! What this machine's node says of bringing back each session the last
//! boot ended, laid on that session's record to reopen (reopen.rs), so
//! the shell begins by itself only what its node leaves to it. Until
//! 2026-12-11 the shell decided alone: it walked every session the boot
//! ended and asked each one's start, and where the node began them too
//! the two met only by the node holding each start against the next. A
//! node's row of a session now says who begins it again (mycelium's
//! `returning`: `begins`, `cause` and `ran` beside its `state`), and the
//! daemons are the data layer (Joel, 2026-11-10), so the row's word is
//! read here and the shell reads none of the node's rows for it.
//!
//! - Only a row of this machine's is read (`here`), keyed by pi's id
//!   for the session: the words are the session's own machine's node's
//!   alone, no link carries them, and a far row that said them would be
//!   another's word (KP0L6A, 2026-12-11).
//! - Only a record the last boot ended here takes it: one that came
//!   apart from the boot, or is held on another machine, is begun by
//!   no node here.
//! - Each word is kept only where it is one this daemon knows; one it
//!   doesn't is left out, which the shell reads as not said, and by
//!   that begins nothing by itself where the word decides a fence. A
//!   `state` or `begins` it doesn't know is kept apart as `unread`,
//!   the word itself where it is letters, digits and dashes, 32 at the
//!   most, and else empty, so the row's note can name what its node
//!   said (KP0L6A, 2026-12-11); a `cause` it doesn't know is dropped
//!   and the row weighed without it.
//! - A row that says `returning` in a shape that can't be read lays
//!   one with an empty `unread`, so a return said badly is begun by
//!   nothing by itself, where none said is begun as before the word.
//! - One its node let go that names no hold is offered no more: its
//!   node lets a line go only where the session runs already, was
//!   carried to another machine or another stands by its address, so
//!   a press that began it would make a second of it, and a row that
//!   does nothing and never leaves is what Joel named on 2026-12-11
//!   ("i visit this, 20 times, and it doesn't go away"). The journal
//!   says which were passed over, once for each set of them, so a
//!   wrong `let-go` can be found (KP0L6A, the same day).
//! - `hold` is kept only where it is a plain word, as a window joins
//!   no other (unjoined.rs), and `why` to the 160 bytes the node keeps
//!   it to, cut on a letter's edge.
//! - `by` is this daemon's own word beside the node's: who brings the
//!   session back, so the shell weighs no fence itself (KP0L6A,
//!   2026-12-11). `node`: its node begins it, so the shell begins none
//!   and joins the hold its row comes to say. `hold`: its row names
//!   a hold that resumes it, whoever began that, so the shell joins it
//!   and begins nothing, whatever else the row says. `shell`: its node
//!   says a hand begins it and that it ran in no fence, so the shell
//!   begins it, by itself after a boot and at his press: the one row
//!   the shell begins unasked. `press`: only his press begins it,
//!   under the list's fence: it ran in a fence and the harness's list
//!   names that same fence for it, or its node says no word this
//!   daemon knows of who begins it and it ran in none, or in the
//!   list's. `none`: its node says no fence it ran in, or one the list
//!   doesn't name for it, so nothing here begins it: begun under the
//!   list's word it could come back less fenced than it ran. Every
//!   return laid says a `by`; a record with no `returning` is one
//!   whose node says none, as a node from before the word, and the
//!   shell does then as it did before. Until this was so (#9897's
//!   round) a row whose `state` or `begins` this daemon didn't know
//!   laid no verdict, and the shell began it by itself.
//! - Its row's note says what brings it back where that isn't the
//!   shell by itself, in the launcher's words, so one that waits for
//!   his press or that nothing here begins says so where he reads it.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use serde_json::{Map, Value, json};

use crate::said::Said;

/// How bringing one back stands, as the node says it.
const STATES: [&str; 4] = ["waits", "asked", "failed", "let-go"];
/// Who begins it again.
const BEGINS: [&str; 2] = ["node", "hand"];
/// Why its node leaves it to another.
const CAUSES: [&str; 3] = ["fence", "refused", "begins-none"];
/// The fence it ran in as its kept line says.
const RAN: [&str; 3] = ["none", "fence", "strict"];
/// The most bytes of the node's one line that are kept.
const WHY_MOST: usize = 160;
/// The most letters of a word this daemon doesn't know that a note says.
const WORD_MOST: usize = 32;

/// The name of the harness's word for a session's fence, in its entry's
/// `env` as restore.json keeps it.
const FENCE: &str = "PI_SANDBOX";

/// What this machine's node says of each session's return, by pi's id
/// for the session.
pub struct Returns<'a>(HashMap<&'a str, &'a Value>);

/// What `rows`, the node's session records, say of each session's
/// return: only a row of this machine's that says one.
pub fn said<'a>(rows: impl Iterator<Item = &'a Value>) -> Returns<'a> {
    Returns(
        rows.filter(|one| one["here"] == true)
            .filter_map(|one| {
                let id = one["key"].as_str()?.strip_prefix("session:")?;
                Some((id, one.get("returning").filter(|said| !said.is_null())?))
            })
            .collect(),
    )
}

impl Returns<'_> {
    /// What the node says of `record`'s return, where the last boot
    /// ended its session here.
    fn of(&self, record: &Value) -> Option<&Value> {
        if record["way"] != "boot" || record["session"].get("machine").is_some() {
            return None;
        }
        let id = record["session"]["id"].as_str()?;
        self.0.get(id).copied()
    }

    /// Takes out of `offered` each its node let go that names no hold,
    /// before any is counted or worded, and answers their sessions' ids.
    /// One offered by the hold this daemon finds it in here stays: its
    /// row is the one road its window comes back by (#9926's round).
    pub fn let_go(&self, offered: &mut Vec<Value>) -> Vec<String> {
        let mut passed = Vec::new();
        offered.retain(|record| {
            let gone = !held_here(&record["session"])
                && self
                    .of(record)
                    .is_some_and(|said| said["state"] == "let-go" && hold(said).is_none());
            if gone {
                passed.extend(record["session"]["id"].as_str().map(str::to_owned));
            }
            !gone
        });
        passed
    }

    /// Lays on each of `offered` the last boot ended here what its
    /// node says of its return, under `returning`; none where no row
    /// of this machine's says one. Where a row made already stands on
    /// the record, its note says what brings it back, in `place`'s
    /// words, Sessions to Reopen's.
    pub fn laid(&self, offered: &mut [Value], place: &Said) {
        for record in offered {
            let Some(mut read) = self.of(record).map(read) else {
                continue;
            };
            let (by, words) = by(&read, &record["session"]);
            read["by"] = json!(by);
            let word = match read["unread"].as_str() {
                Some("") | None => place.word("wordUnnamed").to_owned(),
                Some(word) => place.fill("wordNamed", &[("word", word)]),
            };
            let note = place.fill(words, &[("word", &word)]);
            if let Some(row) = record.get_mut("row").filter(|_| !note.is_empty()) {
                row["note"] = json!(note);
            }
            record["returning"] = read;
        }
    }
}

/// Says in the journal which sessions were `passed` over as let go,
/// once for each set of them and not at every making of the rows.
pub fn passed_said(passed: &[String]) {
    static SAID: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
    let mut said = SAID
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(line) = passed_line(&mut said, passed) {
        eprintln!("{line}");
    }
}

/// The journal's line of those `passed` over, where they aren't the
/// ones `said` last, which it then keeps; none passed says nothing.
fn passed_line(said: &mut Vec<String>, passed: &[String]) -> Option<String> {
    let mut now = passed.to_vec();
    now.sort();
    if now.is_empty() || *said == now {
        return None;
    }
    let line = format!(
        "agents: {} of the sessions the last boot ended offered no more, since its node let \
         each go and names no hold of it: {}",
        now.len(),
        now.join(", ")
    );
    *said = now;
    Some(line)
}

/// The hold `said` names, where it is a plain word a window can join.
fn hold(said: &Value) -> Option<&str> {
    said["hold"]
        .as_str()
        .filter(|hold| crate::unjoined::plain(hold))
}

/// Who brings back the session `read` is of, and the key of the words
/// its row says of that, by what its node says and the fence `entry`,
/// the harness's list's of it, names. By itself the shell begins only
/// one a hand begins that ran in no fence; one whose node says no word
/// this daemon knows of who begins it is weighed as a hand's is, for
/// his press alone (KP0L6A, 2026-12-11).
fn by(read: &Value, entry: &Value) -> (&'static str, &'static str) {
    if read["begins"] == "node" {
        return ("node", "byNode");
    }
    if read.get("hold").is_some() || held_here(entry) {
        return ("hold", "byHold");
    }
    let unknown = read.get("unread").is_some();
    let hand = read["begins"] == "hand" && !unknown;
    let pressed = match (hand, unknown) {
        (true, _) => "byPress",
        (_, true) => "byUnknown",
        _ => "byUnsaid",
    };
    match read["ran"].as_str() {
        Some("none") if hand => ("shell", ""),
        Some("none") => ("press", pressed),
        None if unknown => ("none", "unknownUnsaid"),
        None => ("none", "fenceUnsaid"),
        ran if entry["env"][FENCE].as_str().map(trimmed) == ran => ("press", pressed),
        _ if unknown => ("none", "unknownDiffers"),
        _ => ("none", "fenceDiffers"),
    }
}

/// Whether `entry` is offered by the hold this daemon finds its session
/// in here, in no window (unjoined.rs): it runs already, whatever its
/// node's row says or leaves unsaid, so a window joins that hold.
fn held_here(entry: &Value) -> bool {
    entry[crate::unjoined::HELD].is_string()
}

/// A fence's word as the harness reads it, with only the white space
/// its own trim takes off each end (the shell's SessionLines.fenceAgain
/// keeps to the same), so a word the shell would start under another
/// fence is never read here as this one: Rust's trim takes U+0085 too.
fn trimmed(word: &str) -> &str {
    word.trim_matches(|unit: char| {
        matches!(
            unit,
            '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}

/// `said` with only the words this daemon knows, and beside them, as
/// `unread`, a `state` or `begins` it doesn't: the word itself where a
/// note can say it, else empty.
fn read(said: &Value) -> Value {
    let mut read = Map::new();
    let mut unread = None;
    for (name, words) in [
        ("state", &STATES[..]),
        ("begins", &BEGINS[..]),
        ("cause", &CAUSES[..]),
        ("ran", &RAN[..]),
    ] {
        let decides = matches!(name, "state" | "begins");
        match said[name].as_str() {
            Some(word) if words.contains(&word) => {
                read.insert(name.to_owned(), json!(word));
            }
            Some(word) if decides => {
                unread.get_or_insert_with(|| shown(word));
            }
            None if name == "state" || (decides && !said[name].is_null()) => {
                unread.get_or_insert_with(String::new);
            }
            _ => {}
        }
    }
    if let Some(word) = unread {
        read.insert("unread".to_owned(), json!(word));
    }
    if let Some(hold) = hold(said) {
        read.insert("hold".to_owned(), json!(hold));
    }
    if let Some(why) = said["why"].as_str() {
        let most = (0..=why.len().min(WHY_MOST))
            .rev()
            .find(|at| why.is_char_boundary(*at))
            .unwrap_or(0);
        read.insert("why".to_owned(), json!(why[..most]));
    }
    Value::Object(read)
}

/// A word this daemon doesn't know as a note may say it: itself where
/// it is letters, digits and dashes, `WORD_MOST` at the most, and else
/// nothing, so no node's word puts other marks in a row.
fn shown(word: &str) -> String {
    let plain = !word.is_empty()
        && word.len() <= WORD_MOST
        && word
            .chars()
            .all(|unit| unit.is_ascii_alphanumeric() || unit == '-');
    if plain {
        word.to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Said {
        Said::of_thing(crate::said::LAUNCHERS, "agents:to-reopen").expect("the launcher's words")
    }

    fn offered(id: &str, way: &str) -> Value {
        json!({"key": format!("reopen:agents:{id}"), "way": way,
            "session": {"id": id, "cwd": "/tmp"}, "row": {"note": "from the last boot"}})
    }

    fn fenced(id: &str, fence: &Value) -> Value {
        let mut record = offered(id, "boot");
        record["session"]["env"] = json!({"PI_SANDBOX": fence, "PI_SPAWNER": "launcher"});
        record
    }

    fn row(id: &str, here: bool, returning: &Value) -> Value {
        json!({"key": format!("session:{id}"), "here": here, "presence": {"kept": "h-old"},
            "returning": returning})
    }

    /// Lays what `rows` say on `records` as the daemon does, those let
    /// go taken out first, and answers the ids passed over.
    fn laid(records: &mut Vec<Value>, rows: &[Value]) -> Vec<String> {
        let returns = said(rows.iter());
        let passed = returns.let_go(records);
        returns.laid(records, &place());
        passed
    }

    /// Who brings each of `records` back and what its row says of it.
    fn verdicts(records: &[Value]) -> Vec<(&str, &str)> {
        records
            .iter()
            .map(|one| {
                (
                    one["returning"]["by"].as_str().unwrap_or("unsaid"),
                    one["row"]["note"].as_str().unwrap_or(""),
                )
            })
            .collect()
    }

    fn hand(id: &str, ran: &Value) -> Value {
        let mut said = json!({"state": "waits", "begins": "hand", "cause": "fence"});
        if !ran.is_null() {
            said["ran"] = ran.clone();
        }
        row(id, true, &said)
    }

    #[test]
    fn a_row_of_this_machines_lays_who_begins_its_session_again() {
        let mut records = vec![offered("s-1", "boot"), offered("s-2", "boot")];
        let rows = [
            row(
                "s-1",
                true,
                &json!({"state": "waits", "was": "h-old", "begins": "hand",
                    "cause": "begins-none", "ran": "none", "why": "its node begins none",
                    "said": "the node's own sentence"}),
            ),
            row(
                "s-2",
                true,
                &json!({"state": "asked", "hold": "h-new", "begins": "node", "ran": "strict"}),
            ),
        ];
        laid(&mut records, &rows);
        assert_eq!(
            records[0]["returning"],
            json!({"state": "waits", "begins": "hand", "cause": "begins-none", "ran": "none",
                "why": "its node begins none", "by": "shell"}),
            "the words the shell acts on, without the node's own sentence or the old hold"
        );
        assert_eq!(
            records[0]["row"]["note"], "from the last boot",
            "one the shell begins by itself keeps its row's note"
        );
        assert_eq!(
            records[1]["returning"],
            json!({"state": "asked", "begins": "node", "ran": "strict", "hold": "h-new",
                "by": "node"}),
            "one its node asked says the hold a window joins, whatever fence it ran in"
        );
        assert_eq!(
            records[1]["row"]["note"], "its node brings it back",
            "and its row says who brings it back"
        );
    }

    // KP0L6A's ruling of 2026-12-11: by itself the shell begins only one
    // that ran in no fence; his press also one whose fence the list names
    // as the node does; where they disagree, the list names none, or the
    // node says none it can read, nothing here begins it.
    #[test]
    fn a_fenced_session_comes_back_by_his_press_only_where_list_and_node_agree() {
        let mut records = vec![
            fenced("s-agree", &json!("strict")),
            fenced("s-spaced", &json!(" fence ")),
            fenced("s-looser", &json!("fence")),
            fenced("s-stricter", &json!("strict")),
            offered("s-unlisted", "boot"),
            fenced("s-unsaid", &json!("fence")),
            fenced("s-unread", &json!("fence")),
            fenced("s-plain", &json!("fence")),
            fenced("s-padded", &json!("\u{85}strict")),
        ];
        let mut unread = hand("s-unread", &Value::Null);
        unread["returning"]["ran"] = json!("loose");
        let rows = [
            hand("s-agree", &json!("strict")),
            hand("s-spaced", &json!("fence")),
            hand("s-looser", &json!("strict")),
            hand("s-stricter", &json!("fence")),
            hand("s-unlisted", &json!("fence")),
            hand("s-unsaid", &Value::Null),
            unread,
            hand("s-plain", &json!("none")),
            hand("s-padded", &json!("strict")),
        ];
        laid(&mut records, &rows);
        let said: Vec<(&str, &str)> = records
            .iter()
            .map(|one| {
                (
                    one["returning"]["by"].as_str().unwrap_or("unsaid"),
                    one["row"]["note"].as_str().unwrap_or(""),
                )
            })
            .collect();
        let press = "ran in a fence, so only your Reopen brings it back";
        let differs = "can't be reopened here: its node and its record disagree on its fence \
                       \u{b7} Forget It clears its row";
        let unsaid = "can't be reopened here: its node doesn't say the fence it ran in \
                      \u{b7} Forget It clears its row";
        assert_eq!(
            said,
            [
                ("press", press),
                ("press", press),
                ("none", differs),
                ("none", differs),
                ("none", differs),
                ("none", unsaid),
                ("none", unsaid),
                ("shell", "from the last boot"),
                ("none", differs),
            ],
            "who brings each back, and what its row says of it"
        );
    }

    #[test]
    fn a_far_row_or_none_lays_no_return_on_a_record() {
        let mut records = vec![
            offered("s-far", "boot"),
            offered("s-none", "boot"),
            offered("s-bare", "boot"),
        ];
        let rows = [
            row(
                "s-far",
                false,
                &json!({"state": "waits", "begins": "hand", "ran": "none"}),
            ),
            json!({"key": "session:s-bare", "here": true, "presence": {"session": "s-bare"}}),
            json!({"key": "session:s-null", "here": true, "returning": null}),
        ];
        laid(&mut records, &rows);
        for record in &records {
            assert!(
                record.get("returning").is_none(),
                "only this machine's row that says a return lays one: {record}"
            );
        }
    }

    #[test]
    fn a_record_the_boot_did_not_end_here_takes_no_return() {
        let mut held_far = offered("s-far", "boot");
        held_far["session"]["machine"] = json!("skiff");
        let mut records = vec![offered("s-given", "given"), held_far];
        let rows = [
            row(
                "s-given",
                true,
                &json!({"state": "waits", "begins": "node"}),
            ),
            row("s-far", true, &json!({"state": "waits", "begins": "node"})),
        ];
        laid(&mut records, &rows);
        for record in &records {
            assert!(
                record.get("returning").is_none() && record["row"]["note"] == "from the last boot",
                "one that came apart from the boot, or is held elsewhere, takes none: {record}"
            );
        }
    }

    // KP0L6A's ruling of 2026-12-11 on a row that says no word this
    // daemon knows of who begins it: nothing by itself; at his press it
    // is weighed by the fence it ran in as a hand's row is, and its
    // note names the word its node said.
    #[test]
    fn a_word_of_who_begins_it_this_daemon_does_not_know_waits_for_his_press() {
        let mut records = vec![
            offered("s-new", "boot"),
            fenced("s-odd", &json!("fence")),
            fenced("s-loud", &json!("strict")),
            offered("s-shape", "boot"),
            offered("s-old", "boot"),
            fenced("s-twice", &json!("fence")),
            offered("s-bare", "boot"),
        ];
        let rows = [
            row(
                "s-new",
                true,
                &json!({"state": "waits", "begins": "both", "cause": 7, "ran": "none",
                    "hold": "no plain word"}),
            ),
            row(
                "s-odd",
                true,
                &json!({"state": "resting", "begins": "hand", "ran": "fence"}),
            ),
            row(
                "s-loud",
                true,
                &json!({"state": "waits", "begins": "A WORD \u{b7} with marks", "ran": "fence"}),
            ),
            row("s-shape", true, &json!("soon")),
            row("s-old", true, &json!({"state": "waits", "ran": "none"})),
            row(
                "s-twice",
                true,
                &json!({"state": "waits", "begins": "hand", "cause": "kept-twice",
                    "ran": "fence"}),
            ),
            // The row #9897's round found begun unasked: a state unknown
            // beside a hand's unfenced session.
            row(
                "s-bare",
                true,
                &json!({"state": "resting", "begins": "hand", "ran": "none"}),
            ),
        ];
        let passed = laid(&mut records, &rows);
        assert!(passed.is_empty(), "none of them was let go: {passed:?}");
        assert_eq!(
            records[0]["returning"],
            json!({"state": "waits", "ran": "none", "unread": "both", "by": "press"}),
            "each word it doesn't know, and a hold no window joins, is left out, and the \
             word of who begins it is kept apart for the row to name"
        );
        assert_eq!(
            records[5]["returning"],
            json!({"state": "waits", "begins": "hand", "ran": "fence", "by": "press"}),
            "a cause it doesn't know is dropped and the row weighed as any a hand begins"
        );
        let unknown = "a word this launcher doesn't know";
        let press = "so only your Reopen brings it back";
        assert_eq!(
            verdicts(&records),
            [
                ("press", &*format!("its node says both, {unknown}, {press}")),
                (
                    "press",
                    &*format!("its node says resting, {unknown}, {press}")
                ),
                (
                    "none",
                    &*format!(
                        "can't be reopened here: its node says {unknown}, and its record \
                         names another fence \u{b7} Forget It clears its row"
                    )
                ),
                (
                    "none",
                    &*format!(
                        "can't be reopened here: its node says {unknown}, and no fence it \
                         ran in \u{b7} Forget It clears its row"
                    )
                ),
                (
                    "press",
                    &*format!("its node doesn't say who begins it, {press}")
                ),
                ("press", &*format!("ran in a fence, {press}")),
                (
                    "press",
                    &*format!("its node says resting, {unknown}, {press}")
                ),
            ],
            "none of them is the shell's to begin by itself, and each row says why"
        );
    }

    // KP0L6A, 2026-12-11: its node lets a line go only where the session
    // runs already, was carried away or another stands by its address,
    // so one let go is offered no row and no press; with a hold named it
    // is joined as any.
    #[test]
    fn one_its_node_let_go_is_offered_no_more_unless_its_row_names_a_hold() {
        let mut far = offered("s-far", "boot");
        far["session"]["machine"] = json!("skiff");
        let mut records = vec![
            offered("s-gone", "boot"),
            offered("s-held", "boot"),
            offered("s-stays", "boot"),
            offered("s-given", "given"),
            far,
            offered("s-runs", "boot"),
        ];
        records[5]["session"][crate::unjoined::HELD] = json!("h-own");
        let let_go = json!({"state": "let-go", "why": "it runs already"});
        let rows = [
            row("s-gone", true, &let_go),
            row("s-held", true, &json!({"state": "let-go", "hold": "h-new"})),
            row(
                "s-stays",
                true,
                &json!({"state": "waits", "begins": "hand", "ran": "none"}),
            ),
            row("s-given", true, &let_go),
            row("s-far", true, &let_go),
            row("s-runs", true, &let_go),
        ];
        let passed = laid(&mut records, &rows);
        assert_eq!(
            passed,
            ["s-gone"],
            "only one the boot ended here, let go with no hold, is passed over"
        );
        let left: Vec<&str> = records
            .iter()
            .filter_map(|one| one["session"]["id"].as_str())
            .collect();
        assert_eq!(
            left,
            ["s-held", "s-stays", "s-given", "s-far", "s-runs"],
            "and it alone is offered no more"
        );
        assert_eq!(
            (&records[4]["returning"]["by"], &records[4]["row"]["note"]),
            (
                &json!("hold"),
                &json!("runs already, so Reopen only opens its window")
            ),
            "one let go that this daemon finds held here in no window keeps its row, whose \
             Reopen opens its window"
        );
        assert_eq!(
            records[0]["returning"],
            json!({"state": "let-go", "hold": "h-new", "by": "hold"}),
            "one let go whose row names a hold is joined there"
        );
        assert_eq!(
            records[0]["row"]["note"], "runs already, so Reopen only opens its window",
            "and its row says so"
        );
    }

    // Q6MSGA and KP0L6A, 2026-12-11: a row names a hold whatever its
    // state and whoever begins it, and a reader that would begin the
    // session joins that hold and begins nothing.
    #[test]
    fn a_hold_its_row_names_is_joined_whatever_else_the_row_says() {
        let mut records = vec![
            fenced("s-hand", &json!("fence")),
            offered("s-failed", "boot"),
            offered("s-odd", "boot"),
        ];
        let mut differs = hand("s-hand", &json!("strict"));
        differs["returning"]["hold"] = json!("h-1");
        let rows = [
            differs,
            row(
                "s-failed",
                true,
                &json!({"state": "failed", "begins": "hand", "cause": "refused", "hold": "h-2"}),
            ),
            row("s-odd", true, &json!({"state": "resting", "hold": "h-3"})),
        ];
        laid(&mut records, &rows);
        let joins = "runs already, so Reopen only opens its window";
        assert_eq!(
            verdicts(&records),
            [("hold", joins), ("hold", joins), ("hold", joins)],
            "a fence its record names otherwise, none said, or a state unknown: each is joined"
        );
    }

    #[test]
    fn those_passed_over_are_said_once_for_each_set_of_them() {
        let mut said = Vec::new();
        assert_eq!(
            passed_line(&mut said, &["s-b".to_owned(), "s-a".to_owned()]).as_deref(),
            Some(
                "agents: 2 of the sessions the last boot ended offered no more, since its \
                 node let each go and names no hold of it: s-a, s-b"
            ),
            "how many, and which by their sessions' ids"
        );
        assert_eq!(
            passed_line(&mut said, &["s-a".to_owned(), "s-b".to_owned()]),
            None,
            "the same ones in another order are said no second time"
        );
        assert_eq!(
            passed_line(&mut said, &[]),
            None,
            "none passed says nothing"
        );
        assert!(
            passed_line(&mut said, &["s-a".to_owned()]).is_some(),
            "another set of them is said"
        );
    }

    #[test]
    fn the_nodes_line_is_kept_to_its_most_bytes() {
        let mut records = vec![offered("s-long", "boot")];
        let long = format!("{}\u{e9}tail", "a".repeat(159));
        let rows = [row(
            "s-long",
            true,
            &json!({"state": "waits", "begins": "node", "why": long}),
        )];
        laid(&mut records, &rows);
        assert_eq!(
            records[0]["returning"],
            json!({"state": "waits", "begins": "node", "why": "a".repeat(159), "by": "node"}),
            "the node's line is kept to 160 bytes, cut before a letter it would split"
        );
    }
}
