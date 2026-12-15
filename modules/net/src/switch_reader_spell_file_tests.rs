//! The tests of the spell's file itself: that every write of it takes the
//! durable way, and that one a power cut left spoilt is said once and the
//! silence counted anew from the round that finds it.

use std::path::PathBuf;

use super::tests::{HOUR, file, restarted, taken, written};
use super::*;

#[test]
fn every_write_of_the_spell_takes_the_durable_way() {
    use SourceState::{Answering, Unreachable};
    let kept = file("durably");
    let path: PathBuf = kept.file().to_path_buf();
    let mut spelled = Spelled::read(Some(kept));
    let mut last = None;
    // Each round writes for one reason alone: the last moves only the
    // count's half-gap mark, from 3660 to 3780.
    for (case, state, at) in [
        ("a first answer", Answering, 0),
        ("an answer an hour on", Answering, HOUR),
        ("a silence begun", Unreachable, HOUR + 60),
        ("the count leaving nothing", Unreachable, HOUR + 120),
        ("the count's half-gap mark", Unreachable, HOUR + 180),
    ] {
        taken(&mut spelled, state, at);
        let now = written(&path).0;
        assert_ne!(Some(now), last, "{case} wasn't written");
        last = Some(now);
        assert_eq!(
            spelled.file.as_ref().and_then(Record::durably),
            Some(true),
            "{case} took the plain write, which a power cut can leave empty"
        );
    }
}

#[test]
fn a_spoilt_spell_file_is_said_once_and_the_silence_counted_anew_from_the_round() {
    use SourceState::Unreachable;
    // Each file, and how the line begins saying what's wrong with it:
    // serde's kind of failure and where, or the read's own.
    let left: [(&str, &[u8], &str); 6] = [
        ("empty", b"", "(it ends short at line 1, column 0)"),
        (
            "cut short",
            br#"{"answered_at":1"#,
            "(it ends short at line 1, column ",
        ),
        ("not text", b"\xff\xfe", "(invalid data)"),
        ("of noughts", b"\0\0\0", "(it isn't JSON at line 1, column "),
        (
            "of a state unknown",
            br#"{"state":"forged"}"#,
            "(it isn't a spell's shape at line 1, column ",
        ),
        (
            "of a line of its own",
            br#"{"since":"x\nforged line"}"#,
            "(it isn't a spell's shape at line 1, column ",
        ),
    ];
    for (case, left, why) in left {
        let kept = file(&format!("cut-{}", left.len()));
        let path: PathBuf = kept.file().to_path_buf();
        fs::write(&path, left).expect("a spell as a power cut leaves it");
        let mut spelled = restarted(&path);
        let (said, told) = taken(&mut spelled, Unreachable, HOUR);
        assert_eq!(
            (said.since, said.silent_for, said.answered_at),
            (Some(HOUR), Some(0), None),
            "a spell file {case} wasn't taken as no silence"
        );
        assert!(
            told.iter()
                .any(|line| line.contains(&format!("as a spell {why}"))),
            "a spell file {case} wasn't said by what's wrong with it, {why}: {told:?}"
        );
        assert!(
            told.iter().all(|line| !line.contains("forged")),
            "a spell file {case} was echoed into the journal: {told:?}"
        );
        let (_, later) = taken(&mut spelled, Unreachable, HOUR + 60);
        assert!(
            later.iter().all(|line| !line.contains("as a spell")),
            "a spell file {case} was said again: {later:?}"
        );
        let again: Spell =
            serde_json::from_str(&fs::read_to_string(&path).expect("the file is there"))
                .expect("the file is a spell again");
        assert_eq!(
            again.since,
            Some(HOUR),
            "the round after a spell file {case} didn't write it whole"
        );
    }
}
