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
//!   that begins nothing by itself where the word decides a fence.
//! - A row that says `returning` in a shape that can't be read lays an
//!   empty one, so the shell tells a return said badly from none said.
//! - `hold` is kept only where it is a plain word, as a window joins
//!   no other (unjoined.rs), and `why` to the 160 bytes the node keeps
//!   it to, cut on a letter's edge.
//! - `by` is this daemon's own word beside the node's: who brings the
//!   session back, so the shell weighs no fence itself (KP0L6A,
//!   2026-12-11). `node`: its node begins it, so the shell begins none
//!   and joins the hold its row comes to say. `shell`: its node leaves
//!   it to another and it ran in no fence, so the shell begins it, by
//!   itself after a boot and at his press. `press`: it ran in a fence
//!   and the harness's list names that same fence for it, so only his
//!   press begins it, under that fence. `none`: its node leaves it to
//!   another and either says no fence it ran in, or says one the list
//!   doesn't name for it, so nothing here begins it: begun under the
//!   list's word it could come back less fenced than it ran. No `by`
//!   where the node says nobody begins it, as one let go or a node
//!   from before the word: the shell does then as it did before.
//! - Its row's note says what brings it back where that isn't the
//!   shell by itself, in the launcher's words, so one that waits for
//!   his press or that nothing here begins says so where he reads it.

use std::collections::HashMap;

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

/// The name of the harness's word for a session's fence, in its entry's
/// `env` as restore.json keeps it.
const FENCE: &str = "PI_SANDBOX";

/// Lays on each of `offered` the last boot ended here what `rows`, the
/// node's session records, say of its return, under `returning`; none
/// where no row of this machine's says one. Where a row made already
/// stands on the record, its note says what brings it back, in
/// `place`'s words, Sessions to Reopen's.
pub fn laid<'a>(offered: &mut [Value], rows: impl Iterator<Item = &'a Value>, place: &Said) {
    let said: HashMap<&str, &Value> = rows
        .filter(|one| one["here"] == true)
        .filter_map(|one| {
            let id = one["key"].as_str()?.strip_prefix("session:")?;
            Some((id, one.get("returning").filter(|said| !said.is_null())?))
        })
        .collect();
    for record in offered {
        if record["way"] != "boot" || record["session"].get("machine").is_some() {
            continue;
        }
        let read = record["session"]["id"]
            .as_str()
            .and_then(|id| said.get(id))
            .map(|said| read(said));
        let Some(mut read) = read else {
            continue;
        };
        if let Some((by, words)) = by(&read, &record["session"]) {
            read["by"] = json!(by);
            let note = place.word(words);
            if let Some(row) = record.get_mut("row").filter(|_| !note.is_empty()) {
                row["note"] = json!(note);
            }
        }
        record["returning"] = read;
    }
}

/// Who brings back the session `read` is of, and the key of the words
/// its row says of that, by what its node says and the fence `entry`,
/// the harness's list's of it, names; none where its node says nobody
/// begins it.
fn by(read: &Value, entry: &Value) -> Option<(&'static str, &'static str)> {
    let ran = read["ran"].as_str();
    Some(match (read["begins"].as_str()?, ran) {
        ("node", _) => ("node", "byNode"),
        (_, Some("none")) => ("shell", ""),
        (_, None) => ("none", "fenceUnsaid"),
        (_, ran) if entry["env"][FENCE].as_str().map(trimmed) == ran => ("press", "byPress"),
        _ => ("none", "fenceDiffers"),
    })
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

/// `said` with only the words this daemon knows.
fn read(said: &Value) -> Value {
    let mut read = Map::new();
    let known = |name: &str, words: &[&str]| {
        said[name]
            .as_str()
            .filter(|word| words.contains(word))
            .map(|word| json!(word))
    };
    let Some(state) = known("state", &STATES) else {
        return Value::Object(read);
    };
    read.insert("state".to_owned(), state);
    for (name, words) in [
        ("begins", &BEGINS[..]),
        ("cause", &CAUSES[..]),
        ("ran", &RAN[..]),
    ] {
        if let Some(word) = known(name, words) {
            read.insert(name.to_owned(), word);
        }
    }
    if let Some(hold) = said["hold"]
        .as_str()
        .filter(|hold| crate::unjoined::plain(hold))
    {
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
        laid(&mut records, rows.iter(), &place());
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
        laid(&mut records, rows.iter(), &place());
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
        let differs = "can't be reopened here: its node and its record disagree on its fence";
        let unsaid = "can't be reopened here: its node doesn't say the fence it ran in";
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
        laid(&mut records, rows.iter(), &place());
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
        laid(&mut records, rows.iter(), &place());
        for record in &records {
            assert!(
                record.get("returning").is_none() && record["row"]["note"] == "from the last boot",
                "one that came apart from the boot, or is held elsewhere, takes none: {record}"
            );
        }
    }

    #[test]
    fn a_word_of_a_return_this_daemon_does_not_know_is_left_out() {
        let mut records = vec![
            offered("s-new", "boot"),
            offered("s-odd", "boot"),
            offered("s-long", "boot"),
        ];
        let long = format!("{}\u{e9}tail", "a".repeat(159));
        let rows = [
            row(
                "s-new",
                true,
                &json!({"state": "waits", "begins": "both", "cause": 7, "ran": "loose",
                    "hold": "no plain word"}),
            ),
            row(
                "s-odd",
                true,
                &json!({"state": "resting", "begins": "hand", "ran": "none"}),
            ),
            row("s-long", true, &json!({"state": "let-go", "why": long})),
        ];
        laid(&mut records, rows.iter(), &place());
        assert_eq!(
            records[0]["returning"],
            json!({"state": "waits"}),
            "each word it doesn't know, and a hold no window joins, is left out, and one \
             whose node says nobody it knows begins it says nobody brings it back"
        );
        assert_eq!(
            records[1]["returning"],
            json!({}),
            "a state it can't read lays an empty return, so one said badly isn't read as none"
        );
        assert_eq!(
            records[2]["returning"],
            json!({"state": "let-go", "why": "a".repeat(159)}),
            "the node's line is kept to 160 bytes, cut before a letter it would split"
        );
    }
}
