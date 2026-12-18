//! A carry's trees settled before the scratch it left is taken,
//! where its landing's word holds a sum.
//!
//! The day's settling waits a day from a carry's order, so a
//! session carried back inside it lands on trees whole. The record
//! a machine keeps of a session it carried says that session whole
//! elsewhere only once a settling of its whole carry is known, so
//! with the day alone no record says whole sooner, and a machine
//! emptied of its sessions can't be stopped by its records while
//! the stop is waited for.
//!
//! The node of the machine a session landed on asks this one to
//! take the scratch the carry left, handing the session's arrival
//! file. Where that file names the archive of the scratch it laid
//! by a sum, which this node reads for its shape alone, the day
//! adds no safety: what keeps a tree safe is the judgement
//! `pi-carry settle` makes of each, which lets go only of a tree
//! holding nothing the carry didn't take and keeps every other. So the carry is settled then, whole, by the run that
//! asks, as a settling its session asks is
//! ([`Settler::settle_asked`]), which keeps the line the day's
//! settling would; and the scratch is taken only once an answer of
//! that settling is kept, whatever it answered, trees kept among
//! them, which the day's settling asks for again.
//!
//! An arrival that names no sum hurries nothing: its carry waits
//! its day and its scratch is judged as the ask alone judges it.
//! One that says what it laid in any other shape is read as naming
//! none, and the log says so once in a run of the node.
//! Nothing here judges whether the carry is its session's newest
//! from this machine or whether its session stands here: whoever
//! asks has, before it asks.

use std::fmt::Display;

use serde_json::Value;

use super::super::{Settler, seen};
use crate::carry::kept::Kept;

/// How many characters a SHA-256 is said in.
const SUM_LONG: usize = 64;

/// How many characters of an error a refusal here quotes, so each
/// stays one line of a frame whatever the error says.
const WHY_MOST: usize = 80;

/// Whether `arrival`, the file a landing wrote of a session it
/// took in, names the archive of the scratch it laid by its sum: a
/// SHA-256 said in small hexadecimal, as `pi-carry` reads one.
#[must_use]
pub fn holds_sum(arrival: &Value) -> bool {
    let sum = arrival["scratchTaken"]["sha256"].as_str();
    let hex = |sum: &str| {
        sum.bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
    };
    sum.is_some_and(|sum| sum.len() == SUM_LONG && hex(sum))
}

/// Whether `arrival` says what scratch its landing laid, in a
/// shape that names no sum ([`holds_sum`]).
fn says_amiss(arrival: &Value) -> bool {
    !arrival["scratchTaken"].is_null() && !holds_sum(arrival)
}

/// Whether the log is to be told of an arrival said amiss: the
/// first time in a run of the node.
#[cfg(not(test))]
fn tells_amiss() -> bool {
    use std::sync::atomic::{AtomicBool, Ordering};
    static TOLD: AtomicBool = AtomicBool::new(false);
    !TOLD.swap(true, Ordering::Relaxed)
}

/// As a process's, of this thread's own.
#[cfg(test)]
fn tells_amiss() -> bool {
    thread_local! {
        static TOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    !TOLD.replace(true)
}

/// The opening of `error` as a refusal quotes it.
fn quoted(error: &impl Display) -> String {
    error.to_string().chars().take(WHY_MOST).collect()
}

impl Settler {
    /// Settles `carry`, which this machine ordered from itself,
    /// whole and now, where `arrival`, what its landing hands,
    /// holds a sum and no answer of a settling of it is kept; and
    /// says whether the scratch it left may be judged. It waits on
    /// `pi-carry` to its end, so it is for a thread apart from the
    /// node's loop.
    ///
    /// # Errors
    ///
    /// In words for the asker that open with this machine, where
    /// the arrival holds a sum and no answer of a settling of the
    /// carry is kept once this ends: what settling came to can't
    /// be read, a settling of the carry is under way, its session
    /// came back, or `pi-carry` didn't run to an answer that could
    /// be kept. The log says what the settling said.
    pub fn settles_first(&self, carry: &Kept, arrival: &Value) -> Result<(), String> {
        let address = carry.said("address").escape_debug();
        if says_amiss(arrival) && tells_amiss() {
            said!(
                "{address}'s landing names the scratch it laid by no sum this node reads, so \
                 its carry is settled in its day as one whose landing names none; this is \
                 said once in a run of this node"
            );
        }
        if !holds_sum(arrival) || self.answer_kept(carry)? {
            return Ok(());
        }
        let asked = self.settle_asked(carry, None);
        if let Some(left_out) = asked.left_out(carry.said("address")) {
            said!("{left_out}");
        }
        if let Err(why) = &asked.answer {
            said!("{address}'s carry, settled before its scratch is taken, let nothing go: {why}");
        }
        if self.answer_kept(carry)? {
            return Ok(());
        }
        let here = carry.said("from");
        Err(format!(
            "{here} settles a carry's trees before it takes the scratch it left, and no \
             answer of that settling could be kept, so the scratch stays; it is asked again"
        ))
    }

    /// What the asker is refused with where the thread that settles
    /// a carry first, on `here`, stopped by `error`.
    #[must_use]
    pub fn first_stopped(here: &str, error: &impl Display) -> String {
        let error = quoted(error);
        format!(
            "{here}'s settling of that carry's trees stopped ({error}), so the scratch it \
             left stays; it is asked again"
        )
    }

    /// Whether an answer of a settling of `carry` is kept: any line
    /// of it but one of its arrival seen, which is no answer.
    ///
    /// # Errors
    ///
    /// In words for the asker, where what settling came to can't be
    /// read.
    fn answer_kept(&self, carry: &Kept) -> Result<bool, String> {
        let here = carry.said("from");
        let settled = self.settled().map_err(|error| {
            let error = quoted(&error);
            format!(
                "{here} can't read what settling its carries came to ({error}), so the \
                 scratch that carry left stays; it is asked again"
            )
        })?;
        let answer = |said: &Value| said["did"] != seen::ARRIVED;
        Ok(settled.get(&carry.id).is_some_and(answer))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::sync::Arc;

    use serde_json::json;

    use super::super::super::ANSWERS_WITHIN;
    use super::super::super::tests::{carried, settler, stand_in};
    use super::*;

    /// What a stand-in says that settles a carry, letting two trees
    /// go.
    const SETTLES: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":2}'"#;

    /// A sum as a landing says one.
    const SUM: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    /// How many characters a refusal on the wire holds.
    const REFUSAL_MOST: usize = 240;

    /// A machine's name as long as one is.
    const LONGEST: &str = "v2s-kestrel-provider-osprey-179662";

    /// An arrival that names the archive it laid by `sum`.
    fn laid_by(sum: &Value) -> Value {
        json!({"whole": true, "scratchTaken": {"file": "s-harbour.tar", "sha256": sum}})
    }

    /// A settler keeping its lines in `dir` and asking a `pi-carry`
    /// there that runs `body`.
    fn asking(dir: &Path, body: &str) -> Arc<Settler> {
        let (program, _given) = stand_in(dir, body);
        settler(dir, program, ANSWERS_WITHIN)
    }

    /// The words the stand-in in `dir` was asked in, a line each
    /// time it ran.
    fn asked(dir: &Path) -> Vec<String> {
        // One that never ran wrote nothing, which reads as no line.
        let asked = fs::read_to_string(dir.join("given")).unwrap_or_default();
        asked.lines().map(str::to_owned).collect()
    }

    /// What `settler` keeps of the settling of `carry`: `did` and
    /// `again`, or nulls where it keeps no line.
    fn kept(settler: &Settler, carry: &Kept) -> (Value, Value) {
        let settled = settler.settled().expect("its lines read");
        let line = settled.get(&carry.id).cloned().unwrap_or_default();
        (line["did"].clone(), line["again"].clone())
    }

    // Only a sum makes a landing's word more than its word: a
    // SHA-256 in small hexadecimal, where `pi-carry` reads one.
    #[test]
    fn an_arrival_holds_a_sum_only_where_it_names_its_archive_by_one() {
        assert!(holds_sum(&laid_by(&json!(SUM))), "a sum said whole");
        let none = [
            json!({"whole": true}),
            json!({"whole": true, "scratchTaken": {"file": "s-harbour.tar"}}),
            laid_by(&json!(&SUM[1..])),
            laid_by(&json!(SUM.to_uppercase())),
            laid_by(&json!(format!("{}g", &SUM[1..]))),
            laid_by(&json!(7)),
            json!({"whole": true, "sha256": SUM}),
            json!("laid"),
        ];
        for arrival in none {
            assert!(!holds_sum(&arrival), "{arrival} names no sum");
        }
    }

    // A landing that says nothing of a sum, or a word that is none,
    // hurries nothing: the carry waits its day. One that hands a
    // sum has its carry settled whole at once, the line the day's
    // settling would keep kept, so the scratch is judged with the
    // trees settled; and one settled is not asked again.
    #[test]
    fn only_a_carry_whose_landing_hands_a_sum_is_settled_whole_before_its_scratch() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = asking(dir.path(), SETTLES);
        let carry = carried(1);
        for arrival in [json!({"whole": true}), laid_by(&json!("laid"))] {
            assert_eq!(
                settler.settles_first(&carry, &arrival),
                Ok(()),
                "{arrival} names no sum, and its scratch may be taken"
            );
        }
        assert!(
            asked(dir.path()).is_empty(),
            "no sum, so no settling is asked"
        );
        assert_eq!(
            kept(&settler, &carry),
            (Value::Null, Value::Null),
            "and no line of a settling is kept"
        );
        let arrival = laid_by(&json!(SUM));
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Ok(()),
            "one that hands a sum is settled, and its scratch may be taken"
        );
        assert_eq!(
            asked(dir.path()),
            ["settle QEST-20261115-HARBOR --session s-harbour"],
            "the whole carry is settled, inside its day"
        );
        assert_eq!(
            kept(&settler, &carry),
            (json!("settled"), Value::Null),
            "and its line is kept as the day's settling keeps it"
        );
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Ok(()),
            "asked again, its scratch may be taken on the answer kept"
        );
        assert_eq!(asked(dir.path()).len(), 1, "one settled is not asked again");
    }

    // Trees `pi-carry` keeps are an answer too, as is any end of it
    // the day's settling keeps a line of: the line says they are
    // asked for again, the day's settling does that, and the
    // scratch is judged meanwhile.
    #[test]
    fn trees_kept_count_as_an_answer_and_are_left_to_the_days_asking_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let keeps = r#"echo '{"kind":"tree","path":"/trees/a","did":"kept","why":"a shell stands in it"}'
echo '{"kind":"failed","why":"a shell stands in one"}'
exit 1"#;
        let settler = asking(dir.path(), keeps);
        let carry = carried(1);
        let arrival = laid_by(&json!(SUM));
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Ok(()),
            "a settling that kept its trees answered, so the scratch may be taken"
        );
        assert_eq!(
            kept(&settler, &carry),
            (json!("kept"), json!(true)),
            "its trees are kept, to be asked for again"
        );
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Ok(()),
            "and asked again, the scratch may be taken on that answer"
        );
        assert_eq!(asked(dir.path()).len(), 1, "which this asks no second time");
    }

    // A landing that says what it laid in a shape that names no sum
    // is read as naming none, and the log says so once however
    // many such arrivals are handed.
    #[test]
    fn an_arrival_said_amiss_is_read_as_naming_no_sum_and_said_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = asking(dir.path(), SETTLES);
        let carry = carried(1);
        let amiss = [
            laid_by(&json!(SUM.to_uppercase())),
            laid_by(&json!(7)),
            json!({"whole": true, "scratchTaken": "laid"}),
            json!({"whole": true, "scratchTaken": {"file": "s-harbour.tar"}}),
        ];
        let told = || crate::lines::said_holding("by no sum this node reads");
        assert_eq!(
            settler.settles_first(&carry, &json!({"whole": true})),
            Ok(()),
            "an arrival that says nothing of what it laid hurries nothing"
        );
        assert_eq!(
            settler.settles_first(&carry, &Value::Null),
            Ok(()),
            "nor does one that is nothing at all"
        );
        assert!(
            told().is_empty(),
            "one that says nothing of it is not amiss"
        );
        for arrival in amiss {
            assert_eq!(settler.settles_first(&carry, &arrival), Ok(()), "{arrival}");
        }
        assert!(asked(dir.path()).is_empty(), "no settling is asked");
        assert_eq!(told().len(), 1, "said once: {:?}", told());
    }

    // Each refusal is one line of a frame at the longest name a
    // machine has, whatever the error it quotes says.
    #[test]
    fn each_refusal_is_under_a_frames_line_at_the_longest_machine_name() {
        assert_eq!(LONGEST.len(), 34, "the longest name a machine has");
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = asking(dir.path(), "exit 64");
        let mut carry = carried(1);
        carry.line["from"] = json!(LONGEST);
        let arrival = laid_by(&json!(SUM));
        let unkept = settler
            .settles_first(&carry, &arrival)
            .expect_err("no answer is kept");
        // No line was kept, so there may be no file to take away.
        fs::remove_file(dir.path().join("settles.jsonl")).ok();
        fs::create_dir(dir.path().join("settles.jsonl")).expect("a folder in the file's place");
        let unread = settler
            .settles_first(&carry, &arrival)
            .expect_err("it can't be read");
        assert!(unread.contains("can't read what settling"), "{unread}");
        let stopped = Settler::first_stopped(LONGEST, &"x".repeat(400));
        for refusal in [unkept, unread, stopped] {
            assert!(refusal.starts_with(LONGEST), "{refusal}");
            assert!(refusal.ends_with("; it is asked again"), "{refusal}");
            let long = refusal.chars().count();
            assert!(long < REFUSAL_MOST, "{long} characters: {refusal}");
        }
    }

    // A settling that keeps no answer leaves the scratch: one whose
    // `pi-carry` refused the ask as put, and one under way, the
    // day's or another ask's. Each is asked again.
    #[test]
    fn a_settling_that_keeps_no_answer_leaves_the_scratch_to_be_asked_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = asking(dir.path(), "exit 64");
        let carry = carried(1);
        let arrival = laid_by(&json!(SUM));
        let stays = "skiff settles a carry's trees before it takes the scratch it left, and no \
                     answer of that settling could be kept, so the scratch stays; it is asked \
                     again";
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Err(stays.to_owned()),
            "a pi-carry that refuses the ask as put"
        );
        assert_eq!(
            kept(&settler, &carry),
            (Value::Null, Value::Null),
            "a refusal keeps no line of a settling"
        );
        assert!(
            settler.settling().insert(carry.id.clone()),
            "the carry is let go as the settling ends"
        );
        assert_eq!(
            settler.settles_first(&carry, &arrival),
            Err(stays.to_owned()),
            "a settling of the carry under way"
        );
        assert_eq!(asked(dir.path()).len(), 1, "which runs no second beside it");
    }
}
