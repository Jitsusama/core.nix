//! The carries a node counted as left unwhole, written down so that
//! each stays counted however old it grows: a stand-in that holds
//! none and writes nothing, for the tests of what one is to do.

use std::path::PathBuf;

use crate::carry::kept::Kept;

/// The file of the carries counted as left unwhole, beside the one
/// of what each settling said of its carry.
const LEFT_UNWHOLE: &str = "left-unwhole.jsonl";

/// The most carries the file keeps.
pub const KEPT_MOST: usize = 256;

/// The carries a node counted as left unwhole.
#[derive(Debug)]
pub struct LeftUnwhole;

impl LeftUnwhole {
    /// The carries `file` keeps.
    fn read(_file: PathBuf) -> Self {
        Self
    }

    /// Whether `carry`, by its id, is held.
    #[must_use]
    pub fn holds(&self, _carry: &str) -> bool {
        false
    }

    /// The session of each carry held.
    pub fn sessions(&self) -> impl Iterator<Item = &str> {
        std::iter::empty()
    }

    /// Holds `carry` as first counted at `now` and writes it down.
    pub fn add(&mut self, _carry: &Kept, _now: jiff::Timestamp) -> bool {
        false
    }

    /// Lets go each carry held that `gone` says has left.
    pub fn leave(&mut self, _gone: impl FnMut(&str, &str) -> bool) {}
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Value, json};

    use super::super::super::tests::carried;
    use super::*;

    /// The lines `file` holds, each read as JSON.
    fn lines(file: &std::path::Path) -> Vec<Value> {
        let text = fs::read_to_string(file).expect("the file reads");
        (text.lines())
            .map(|line| serde_json::from_str(line).expect("a line is JSON"))
            .collect()
    }

    /// A carry of `session`, ordered `hours` ago.
    fn carry_of(session: &str, hours: i64) -> Kept {
        let mut carry = carried(hours);
        carry.id = format!("{session}:{}", carry.at);
        carry.line["session"] = Value::from(session);
        carry
    }

    // A carry first counted is one line more in the file, a node
    // started afresh reads it back, and one counted twice is
    // written once.
    #[test]
    fn a_carry_counted_is_written_down_once_and_read_back() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("state").join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(!left.holds(&harbour.id), "no file holds none");
        assert!(left.add(&harbour, now), "the first is held");
        assert!(left.add(&quay, now), "and the second");
        assert!(left.add(&harbour, now), "one held already is held still");
        assert_eq!(
            lines(&file),
            vec![
                json!({"carry": harbour.id, "session": "s-harbour", "at": now.to_string()}),
                json!({"carry": quay.id, "session": "s-quay", "at": now.to_string()}),
            ],
            "each is written as it is first counted, and once"
        );
        let afresh = LeftUnwhole::read(file);
        assert!(
            afresh.holds(&harbour.id) && afresh.holds(&quay.id),
            "a node started afresh holds both"
        );
        assert_eq!(
            afresh.sessions().collect::<Vec<_>>(),
            ["s-harbour", "s-quay"],
            "with the session of each"
        );
    }

    // A carry that leaves is gone from the file, which is made anew
    // and whole; the others stand as they were written.
    #[test]
    fn a_carry_that_leaves_is_taken_out_of_the_file() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(left.add(&harbour, now) && left.add(&quay, now), "both held");
        left.leave(|carry, session| carry == harbour.id && session == "s-harbour");
        assert!(!left.holds(&harbour.id), "the one that left isn't held");
        assert_eq!(
            lines(&file),
            vec![json!({"carry": quay.id, "session": "s-quay", "at": now.to_string()})],
            "and the file keeps the other alone"
        );
        assert!(
            !file.with_extension("jsonl.new").exists(),
            "the file made aside was moved into place"
        );
        left.leave(|_, _| false);
        assert!(left.holds(&quay.id), "a leaving that names none takes none");
    }

    // The file keeps so many carries and no more: one past them is
    // refused, held and written nowhere, until one leaves.
    #[test]
    fn a_carry_past_the_most_kept_is_refused_until_one_leaves() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        let carries: Vec<Kept> = (0..=KEPT_MOST)
            .map(|one| carry_of(&format!("s-{one}"), 1))
            .collect();
        let (past, kept) = carries.split_last().expect("one past the most");
        for carry in kept {
            assert!(left.add(carry, now), "{} is within the most kept", carry.id);
        }
        assert!(!left.add(past, now), "one past the most kept is refused");
        assert!(!left.holds(&past.id), "and isn't held");
        assert_eq!(lines(&file).len(), KEPT_MOST, "nor written");
        let first = kept.first().expect("a first carry");
        left.leave(|carry, _| carry == first.id);
        assert!(left.add(past, now), "once one leaves it is held in its place");
        assert_eq!(lines(&file).len(), KEPT_MOST, "and it is written");
    }

    // A line that reads as no carry is passed over and the rest
    // stand, and a file holding more than the most kept is read
    // only so far.
    #[test]
    fn a_line_that_reads_as_no_carry_is_passed_over() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join(LEFT_UNWHOLE);
        let at = jiff::Timestamp::now().to_string();
        let kept = json!({"carry": "s-quay:then", "session": "s-quay", "at": at});
        let torn = r#"{"carry": "s-torn:then", "sess"#;
        let nameless = json!({"session": "s-nameless", "at": at});
        fs::write(&file, format!("{torn}\n{nameless}\n\n{kept}\n")).expect("the file");
        let left = LeftUnwhole::read(file.clone());
        assert_eq!(
            left.sessions().collect::<Vec<_>>(),
            ["s-quay"],
            "the one line that reads is held, and the three that don't are not"
        );
        let many: Vec<String> = (0..KEPT_MOST + 3)
            .map(|one| json!({"carry": format!("s-{one}:then"), "session": "s", "at": at}))
            .map(|line| line.to_string())
            .collect();
        fs::write(&file, many.join("\n") + "\n").expect("a file past the most kept");
        let left = LeftUnwhole::read(file);
        assert_eq!(
            left.sessions().count(),
            KEPT_MOST,
            "a file past the most kept is held only so far"
        );
    }

    // A write that fails leaves what is held standing for this run,
    // and the next write that can be made makes the whole file, so
    // the carry the failed write lost is kept after all.
    #[test]
    fn a_carry_a_failed_write_lost_is_written_by_the_next() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("state");
        fs::write(&folder, "no folder").expect("a file where the folder would be");
        let file = folder.join(LEFT_UNWHOLE);
        let (harbour, quay) = (carry_of("s-harbour", 2), carry_of("s-quay", 1));
        let now = jiff::Timestamp::now();
        let mut left = LeftUnwhole::read(file.clone());
        assert!(
            left.add(&harbour, now),
            "it is held though it can't be kept"
        );
        assert!(left.holds(&harbour.id), "and stands for this run");
        fs::remove_file(&folder).expect("the file in the folder's way goes");
        fs::create_dir(&folder).expect("the folder");
        assert!(left.add(&quay, now), "the next is held");
        let written: Vec<Value> = (lines(&file).into_iter())
            .map(|line| line["session"].clone())
            .collect();
        assert_eq!(
            written,
            [json!("s-harbour"), json!("s-quay")],
            "and its write keeps the one the failed write lost too"
        );
    }
}
