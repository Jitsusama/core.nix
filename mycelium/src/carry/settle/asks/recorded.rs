//! What a settling said of its carry, whole or not, kept a line a
//! carry.
//!
//! `pi-carry settle` of a whole carry ends on one line more than what
//! it settled: the record its machine keeps of the session it
//! carried, saying `whole` where nothing that session needs is only
//! on this machine, and what it `lacks` where something is. A
//! machine whose sessions were all carried off may be stopped only
//! where each is whole elsewhere, and what became of each tree a
//! settling looked at says nothing of that.
//!
//! So the node keeps the word as the program ends, a line of
//! `carried-whole.jsonl` beside what each settling answered, and
//! counts from those lines alone, so a node started afresh forgets
//! none. It keeps the program's own line and reads no file of the
//! record, which lies where a session's fenced command can write. A
//! settling of one tree says nothing of the carry, so it keeps no
//! line, and neither does a program that refused the ask as put,
//! which settled nothing. A program that ran to its end and said no
//! record is kept as a line with no `whole`, which is not said
//! whole. The taking of a scratch a carry left settles no carry and
//! need say no record, so it keeps a line only where it says one:
//! what a settling said of the carry stands under a taking that says
//! nothing of it.
//!
//! A carry is unwhole ([`Settler::unwhole`]) where its newest line
//! here says other than whole, and where neither such a line nor an
//! answer of its settling is kept: it is not settled yet. One that
//! was answered and has no line here was settled before this node
//! kept any, and is passed over, judged as it was before the word;
//! but one answered since the oldest line held was kept lost its
//! own, and is unwhole.
//!
//! A line fades as a settling's does, a fortnight after it was kept,
//! twice the week a carry is looked at for.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::{LOCK_WAITED_APART, Settler, fade, locked, put_whole, read_lines, seen};
use crate::carry::kept::Kept;
use crate::carry::{PI_CARRY, shown};

/// The kind of the line `pi-carry settle` says of its session's record.
const RECORD: &str = "record";

/// The file of what each settling said of its carry, whole or not,
/// beside the one of what each settling answered.
const CARRIED_WHOLE: &str = "carried-whole.jsonl";

/// What a settling said of the record its machine keeps of a session
/// it carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::carry::settle) enum Recorded {
    /// Nothing the session needs is only on the machine it left.
    Whole,
    /// Something is, with how many things the record names.
    Unwhole(u64),
    /// The program said no record of the session.
    NoRecord,
}

impl Recorded {
    /// What `output`, all that `pi-carry settle` wrote, says of
    /// `session`'s record: its last line of the kind that names the
    /// session and says `whole` as true or false. One that says whole
    /// and names something it lacks isn't whole. A line of another
    /// session, or one that says `whole` in another shape, is no word
    /// of this one.
    pub(in crate::carry::settle) fn read(output: &[u8], session: &str) -> Self {
        let output = String::from_utf8_lossy(output);
        let said = output.lines().rev().find_map(|line| {
            let line: Value = serde_json::from_str(line).ok()?;
            let names = line["kind"] == RECORD && line["session"] == session;
            (names && line["whole"].is_boolean()).then_some(line)
        });
        let Some(said) = said else {
            return Self::NoRecord;
        };
        let lacks = said["lacks"].as_array().map_or(0, Vec::len);
        if said["whole"] == true && lacks == 0 {
            Self::Whole
        } else {
            Self::Unwhole(u64::try_from(lacks).unwrap_or(u64::MAX))
        }
    }

    /// What a kept line says of it: no `whole` where the program
    /// said no record.
    fn said(self) -> Value {
        match self {
            Self::Whole => json!({"whole": true}),
            Self::Unwhole(lacks) => json!({"whole": false, "lacks": lacks}),
            Self::NoRecord => json!({}),
        }
    }
}

/// When `line`, one kept of a settling's answer or of a carry said
/// whole or not, was kept; none where it says no time that reads.
fn kept_at(line: &Value) -> Option<jiff::Timestamp> {
    line["at"].as_str().and_then(|at| at.parse().ok())
}

/// Whether a carry is unwhole, no settling saying its session whole
/// elsewhere: by `settled`, the line kept of what settling it came
/// to, and `said`, the line kept of what that settling said of the
/// carry, where the oldest such line held of any carry was kept at
/// `since`.
fn unwhole(settled: Option<&Value>, said: Option<&Value>, since: Option<jiff::Timestamp>) -> bool {
    // A line of an arrival seen is no answer of a settling.
    let answered = settled.filter(|line| line["did"] != seen::ARRIVED);
    match (said, answered) {
        (Some(said), _) => said["whole"] != true,
        (None, None) => true,
        // One whose time can't be read is taken as answered since.
        (None, Some(line)) => since.is_some_and(|since| kept_at(line).is_none_or(|at| at >= since)),
    }
}

impl Settler {
    /// The file of what each settling said of its carry, whole or not.
    pub(super) fn carried_whole(&self) -> PathBuf {
        self.settles.kept.with_file_name(CARRIED_WHOLE)
    }

    /// Keeps what `output`, all that `pi-carry settle` wrote of the
    /// whole of `carry`, says of it, whole or not, or says in the log
    /// that it can't. It waits on the file's lock as a settling's own
    /// keeping does, so it is for a thread apart from the node's
    /// loop.
    pub(in crate::carry::settle) fn keep_recorded(&self, carry: &Kept, output: &[u8]) {
        let recorded = Recorded::read(output, carry.said("session"));
        if let Err(error) = self.keep_said(carry, recorded) {
            said!(
                "what {PI_CARRY} said of {}'s carry, whole or not, couldn't be kept, so it \
                 reads as unwhole until a later settling of it is kept: {error}",
                shown(carry.said("address"))
            );
        }
    }

    /// Keeps what `output`, all that `pi-carry settle` wrote as it
    /// took the scratch `carry` left, says of the carry, where it
    /// says a record of its session at all: a run that says none
    /// keeps no line, so the carry's newest line stands. It waits as
    /// [`Self::keep_recorded`] does.
    pub(in crate::carry::settle) fn keep_where_recorded(&self, carry: &Kept, output: &[u8]) {
        if Recorded::read(output, carry.said("session")) != Recorded::NoRecord {
            self.keep_recorded(carry, output);
        }
    }

    /// Keeps `recorded` as the newest line of `carry`, letting each
    /// line past its fading go.
    fn keep_said(&self, carry: &Kept, recorded: Recorded) -> io::Result<()> {
        let now = jiff::Timestamp::now();
        let mut line = recorded.said();
        line["carry"] = Value::from(carry.id.as_str());
        line["session"] = Value::from(carry.said("session"));
        line["at"] = Value::from(now.to_string());
        let file = self.carried_whole();
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let keeping = locked(&file.with_extension("jsonl.lock"), LOCK_WAITED_APART)?;
        let before = match read_lines(&file) {
            Ok(lines) => lines,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        // A line whose time can't be read stays, as a settling's does.
        let (mut lines, _) = fade(&before, now);
        lines.push_str(&line.to_string());
        lines.push('\n');
        put_whole(&file, lines.as_bytes())?;
        drop(keeping);
        Ok(())
    }

    /// What the newest settling of each carry said of it, whole or
    /// not, by the carry's id, and when the oldest line held was
    /// kept: none where no line is held.
    ///
    /// # Errors
    ///
    /// When the file is there but can't be read.
    pub fn said_whole(&self) -> io::Result<(HashMap<String, Value>, Option<jiff::Timestamp>)> {
        let lines = match read_lines(&self.carried_whole()) {
            Ok(lines) => lines,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        // A line torn by a write cut short is passed over.
        let lines: Vec<Value> = (lines.lines())
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        let since = lines.iter().filter_map(kept_at).min();
        let said = (lines.into_iter())
            .filter_map(|line| Some((line["carry"].as_str()?.to_owned(), line)))
            .collect();
        Ok((said, since))
    }

    /// Those of `carries` that are unwhole, no settling saying their
    /// session whole elsewhere, by the lines kept alone. Whoever asks
    /// says which carries are of a session that left.
    ///
    /// # Errors
    ///
    /// When what settling came to, or what it said of a carry, is
    /// there but can't be read.
    pub fn unwhole(&self, carries: Vec<Kept>) -> io::Result<Vec<Kept>> {
        let settled = self.settled()?;
        let (said, since) = self.said_whole()?;
        let unwhole = |carry: &Kept| unwhole(settled.get(&carry.id), said.get(&carry.id), since);
        Ok(carries.into_iter().filter(unwhole).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::{Arc, mpsc};
    use std::time::Duration;

    use super::super::super::tests::{carried, stand_in};
    use super::super::super::{ANSWERS_WITHIN, Settles};
    use super::*;

    /// How long a case waits on a settling before it fails.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// What a stand-in says of a carry it settled whole.
    const WHOLE: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":1}'
echo '{"kind":"record","session":"s-harbour","to":"tern","whole":true}'"#;

    /// What a stand-in says of a carry it settled whose session lacks
    /// two things elsewhere.
    const LACKS_TWO: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":0}'
echo '{"kind":"record","session":"s-harbour","whole":false,"lacks":["a","b"]}'"#;

    /// What a stand-in from before the record says of a carry it
    /// settled.
    const NO_RECORD: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":1}'"#;

    /// A time `hours` before now.
    fn ago(hours: i64) -> jiff::Timestamp {
        jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours)
    }

    /// A settler keeping its lines in `dir` and asking a `pi-carry`
    /// there that runs `body`.
    fn settler(dir: &Path, body: &str) -> Arc<Settler> {
        let (program, _given) = stand_in(dir, body);
        Arc::new(Settler::new(Settles {
            kept: dir.join("settles.jsonl"),
            program,
            realm: "lighthouse".to_owned(),
            answers_within: ANSWERS_WITHIN,
        }))
    }

    /// The line `settler` keeps of what a settling said of `carry`,
    /// without when it was kept; null where it keeps none.
    fn said_of(settler: &Settler, carry: &Kept) -> Value {
        let (mut said, _) = settler.said_whole().expect("the lines read");
        let Some(mut line) = said.remove(&carry.id) else {
            return Value::Null;
        };
        let fields = line.as_object_mut().expect("a line is an object");
        assert!(fields.remove("at").is_some(), "it says when it was kept");
        line
    }

    /// The ids of those of `carries` that `settler` says are unwhole.
    fn unwhole_of(settler: &Settler, carries: &[&Kept]) -> Vec<String> {
        let carries = carries.iter().map(|carry| (*carry).clone()).collect();
        let unwhole = settler.unwhole(carries).expect("the lines read");
        unwhole.into_iter().map(|carry| carry.id).collect()
    }

    // A settling's output holds a line a tree, what it settled, and
    // last the record of the session it carried. Only that session's
    // record, saying whole as true or false, is its word.
    #[test]
    fn the_last_record_a_settling_says_of_its_session_is_its_word_of_the_carry() {
        let read = |output: &str| Recorded::read(output.as_bytes(), "s-harbour");
        let record = |more: &str| format!(r#"{{"kind":"record","session":"s-harbour",{more}}}"#);
        assert_eq!(
            read(&format!(
                "{{\"kind\":\"settled\",\"session\":\"s-harbour\",\"let\":1}}\n{}\n",
                record(r#""to":"tern","whole":true"#)
            )),
            Recorded::Whole,
            "a record that says whole is whole"
        );
        assert_eq!(
            read(&record(r#""whole":false,"lacks":["a","b"]"#)),
            Recorded::Unwhole(2),
            "one that isn't says how many things it names"
        );
        assert_eq!(
            read(&record(r#""whole":true,"lacks":["a"]"#)),
            Recorded::Unwhole(1),
            "one that says whole and names something it lacks isn't whole"
        );
        assert_eq!(
            read(&format!(
                "{}\n{}\n",
                record(r#""whole":true"#),
                record(r#""whole":false"#)
            )),
            Recorded::Unwhole(0),
            "the last of two is the word"
        );
        assert_eq!(
            read(r#"{"kind":"record","session":"s-quay","whole":true}"#),
            Recorded::NoRecord,
            "another session's record is no word of this one"
        );
        assert_eq!(
            read(&record(r#""whole":"yes""#)),
            Recorded::NoRecord,
            "whole in another shape is no word"
        );
        assert_eq!(
            read(r#"{"kind":"settled","session":"s-harbour","let":1}"#),
            Recorded::NoRecord,
            "a settling that says no record says none"
        );
    }

    // A session asks the machine it left to settle its carry now, and
    // the program's last line says whether it is whole elsewhere:
    // kept, a line a carry. One tree settled says nothing of the
    // carry's other trees or of its scratch, so it is no word of the
    // carry.
    #[test]
    fn a_carry_settled_whole_as_asked_keeps_what_the_settling_said_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), WHOLE);
        let carry = carried(1);
        let _ = settler.settle_asked(&carry, Some("/trees/harbour"));
        assert_eq!(
            said_of(&settler, &carry),
            Value::Null,
            "no line is kept of a settling of one tree"
        );
        assert!(
            settler.settle_asked(&carry, None).answer.is_ok(),
            "it settles"
        );
        assert_eq!(
            said_of(&settler, &carry),
            json!({"carry": carry.id, "session": "s-harbour", "whole": true}),
            "a session whole elsewhere is kept as whole"
        );
        assert_eq!(
            unwhole_of(&settler, &[&carry]),
            Vec::<String>::new(),
            "and its carry isn't unwhole"
        );
        assert!(
            dir.path().join("carried-whole.jsonl").is_file(),
            "the line lies beside what each settling answered"
        );
    }

    // The day's settling runs the same program, and keeps the same word.
    #[test]
    fn the_days_settling_keeps_what_it_said_of_its_carry() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), LACKS_TWO);
        let carry = carried(30);
        let (told, kept) = mpsc::channel();
        assert!(
            settler.settle(&carry, move |_| told.send(()).expect("the case waits")),
            "it begins"
        );
        kept.recv_timeout(PATIENCE).expect("it is kept in time");
        assert_eq!(
            said_of(&settler, &carry),
            json!({"carry": carry.id, "session": "s-harbour", "whole": false, "lacks": 2}),
            "a session that lacks two things is kept as not whole, with how many"
        );
        assert_eq!(
            unwhole_of(&settler, &[&carry]),
            [carry.id.as_str()],
            "and its carry is unwhole"
        );
    }

    // A program from before the record settles and says none: kept as
    // a line that says nothing of whole, which is not said whole.
    #[test]
    fn a_program_that_settles_and_says_no_record_is_kept_as_saying_nothing_of_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), NO_RECORD);
        let carry = carried(1);
        assert!(
            settler.settle_asked(&carry, None).answer.is_ok(),
            "it settles"
        );
        assert_eq!(
            said_of(&settler, &carry),
            json!({"carry": carry.id, "session": "s-harbour"}),
            "a settling that said no record is kept with no word of whole"
        );
        assert_eq!(
            unwhole_of(&settler, &[&carry]),
            [carry.id.as_str()],
            "and its carry is unwhole, never taken as whole"
        );
    }

    // A program that refuses the ask as put settled nothing, so it
    // said nothing of the carry either, and a carry with no settling
    // kept is unwhole.
    #[test]
    fn a_carry_no_settling_is_kept_of_is_unwhole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), "exit 64");
        let carry = carried(1);
        assert!(
            settler.settle_asked(&carry, None).answer.is_err(),
            "it is refused"
        );
        assert_eq!(said_of(&settler, &carry), Value::Null, "no line is kept");
        assert!(
            !dir.path().join("carried-whole.jsonl").exists(),
            "and no file is made where nothing settled"
        );
        assert_eq!(
            unwhole_of(&settler, &[&carry]),
            [carry.id.as_str()],
            "and a carry no settling is kept of is unwhole"
        );
    }

    // A carry settled before the node kept any such word has a line
    // of what settling came to and none of whether it is whole: it is
    // judged as it was. One settled since, with no line of its own,
    // lost its line and is unwhole.
    #[test]
    fn a_carry_settled_before_the_word_was_kept_is_passed_over_and_one_since_is_unwhole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), WHOLE);
        let (before, whole, since) = (carried(50), carried(2), carried(1));
        let settled = [
            json!({"did": "settled", "let": 1, "carry": before.id, "at": ago(26).to_string()}),
            json!({"did": "settled", "let": 1, "carry": since.id, "at": ago(0).to_string()}),
        ];
        let [first, second] = settled;
        fs::write(
            dir.path().join("settles.jsonl"),
            format!("{first}\n{second}\n"),
        )
        .expect("lines kept before");
        assert_eq!(
            unwhole_of(&settler, &[&before, &since]),
            Vec::<String>::new(),
            "a node that has kept no such word judges each settled carry as it did"
        );
        let kept = json!({"carry": whole.id, "session": "s-quay", "whole": true,
                          "at": ago(2).to_string()});
        fs::write(dir.path().join("carried-whole.jsonl"), format!("{kept}\n"))
            .expect("a line kept two hours ago");
        assert_eq!(
            unwhole_of(&settler, &[&before, &whole, &since]),
            [since.id.as_str()],
            "once it keeps the word, a carry settled since with no line of its own is unwhole"
        );
    }

    // A later settling of the same carry stands over an earlier one.
    #[test]
    fn the_newest_word_of_a_carry_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let carry = carried(1);
        let _ = settler(dir.path(), LACKS_TWO).settle_asked(&carry, None);
        let settler = settler(dir.path(), WHOLE);
        let _ = settler.settle_asked(&carry, None);
        assert_eq!(
            said_of(&settler, &carry)["whole"],
            json!(true),
            "the later settling's word is the one read"
        );
        let kept = fs::read_to_string(dir.path().join("carried-whole.jsonl")).expect("the lines");
        assert_eq!(
            kept.lines().count(),
            2,
            "and the earlier line stays until it fades"
        );
    }
}
