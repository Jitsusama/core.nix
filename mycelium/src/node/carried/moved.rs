//! What a carry's line says of each session it carried, read from the
//! files `pi-carry` wrote, and the copy of that line a machine another
//! made lays for its maker.
//!
//! A carry's six steps say how long its push and its answer took and
//! nothing of what filled them. `pi-carry` says that under a `timed`
//! key of each file it writes: the handover's steps in a session's
//! done file, the arrival's in the file it sends home. The carry's
//! line takes each as its file says it, under `sessions`, with when
//! the carry was asked and how long after that the packing began. A
//! file without the key, or one an earlier carry left, says nothing,
//! and its part of the line is left out: never a zero.
//!
//! A session its node packed at rest was told nothing, so its entry
//! says who packed it in the place of how long it took to hear, and
//! whether its node asked the arrival that lands it parked. What the
//! carry first saw it as where it went, and when the presence it
//! read says it was written, are taken from the carry's own line.
//!
//! The arrival's file reaches only the machine that takes the landing
//! machine's outbox, so the line of a machine another made never
//! holds an arrival. That machine's line stays on it, too, and it may
//! be stopped once it is emptied. So it also lays the line in the
//! quest's outbox ([`CARRIED`]), the quest's last [`KEPT`] carries
//! from there, which its maker takes home as it takes an arrival's
//! file: once as the answer step begins, with the steps done by then,
//! and again as the carry ends, over that.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::carry::through;
use crate::record::Session;
use crate::share::exchange::Places;
use crate::timings::{CARRIED, CARRIED_KEPT as KEPT, Carry, Log, Moved, Record, Timed};

/// How far before a carry was asked the file an arrival sent home may
/// be stamped and still be this carry's: it is stamped by the clock
/// of the machine it arrived on, and two clocks differ.
const CLOCKS_APART: jiff::SignedDuration = jiff::SignedDuration::from_mins(1);

/// What a done file says, as a plain true, where a run its node laid
/// packed the session at rest, for the arrival that lands it parked.
const LANDS_PARKED: &str = "landsParked";

/// Who packed a session its node packed, as its line says it.
const BY_ITS_NODE: &str = "node";

/// The key of a line the carry says that holds what it first saw a
/// session as where it went: its `session`, `as` the word `parked`
/// or `running`, and `presence_at`, when the presence read says it
/// was written.
const SIGHTING: &str = "sighting";

/// What the file `session` names in `folder` holds, its name ending
/// `ending`, read as a carry reads a done file: none where the
/// session's id names no file of that folder, or the file isn't
/// there, is no file or holds no JSON.
fn read(folder: &Path, session: &str, ending: &str) -> Option<Value> {
    if Path::new(session).file_name() != Some(OsStr::new(session)) {
        return None;
    }
    let held = through::done_read(&folder.join(format!("{session}{ending}"))).ok()?;
    serde_json::from_str(&held).ok()
}

/// The time `file` says under `key`.
fn time(file: &Value, key: &str) -> Option<jiff::Timestamp> {
    file.get(key)?.as_str()?.parse().ok()
}

/// Whether `one` and `other` are one carry, laid twice: of one quest,
/// their first session the same and asked at one time.
fn same(one: &Carry, other: &Carry) -> bool {
    let first = |carry: &Carry| {
        let moved = carry.sessions.first()?;
        Some((moved.session.clone(), moved.asked.clone()))
    };
    one.record.subject == other.record.subject
        && first(one).is_some_and(|it| Some(it) == first(other))
}

/// One carry's sessions, as its line says them.
pub(in crate::node) struct Moves {
    /// The quest's scratch here.
    scratch: PathBuf,
    /// Where this machine's sessions of the quest hand over.
    handover: PathBuf,
    /// Where the files the machine carried to sent home land here.
    landed: Option<PathBuf>,
    /// Each session carried, by id.
    sessions: Vec<String>,
    /// When the carry was asked.
    asked: jiff::Timestamp,
    /// Who ordered it, by address.
    by: String,
    /// Whether another machine made this one.
    made: bool,
    /// Whether the answer step was heard begun.
    answering: bool,
    /// Whether the machine carried to lands a session parked, as the
    /// node read it for this carry.
    lands_parked: bool,
    /// What the carry said it first saw each session as where it
    /// went: its id, the word, and when its presence says.
    seen: Vec<(String, String, Option<String>)>,
}

impl Moves {
    /// The carry of `sessions`, of `quest`, to `to`, ordered by `by`
    /// and asked at `asked`, from the machine whose folders `places`
    /// names, which goes by `here` in the realm.
    pub(in crate::node) fn of(
        places: &Places,
        (quest, here, to): (&str, &str, &str),
        sessions: &[Session],
        (by, asked): (&str, jiff::Timestamp),
    ) -> Self {
        let scratch = places.scratch.join(quest);
        Self {
            handover: through::handover(&places.scratch, quest, here),
            landed: (crate::gate::outbox::landing(to).ok()).map(|folder| scratch.join(folder)),
            scratch,
            sessions: (sessions.iter())
                .filter_map(crate::carry::session_id)
                .map(str::to_owned)
                .collect(),
            asked,
            by: by.to_owned(),
            made: places.maker().ok().flatten().is_some(),
            answering: false,
            lands_parked: false,
            seen: Vec::new(),
        }
    }

    /// This carry, where the machine it goes to lands a session
    /// parked or not, as its node read it.
    pub(in crate::node) fn landing_parked(mut self, lands: bool) -> Self {
        self.lands_parked = lands;
        self
    }

    /// What the files of `session` on this machine say of its carry.
    fn moved(&self, session: &str) -> Moved {
        let asked = jiff::Timestamp::from_millisecond(self.asked.as_millisecond()).ok();
        // A done file dated before the carry was asked is one an
        // earlier carry left.
        let done = read(&self.handover, session, through::DONE)
            .and_then(|done| Some((time(&done, "at").filter(|at| *at >= self.asked)?, done)));
        let handover =
            (done.as_ref()).and_then(|(_, done)| Timed::said(&done["timed"]["handover"]));
        // Only a pack its node ran writes a done file that says so:
        // its session was told nothing, so no time is its hearing.
        let packed = (done.as_ref()).is_some_and(|(_, done)| done[LANDS_PARKED] == true);
        let seen = self.seen.iter().find(|(one, ..)| one == session);
        let told = done
            .as_ref()
            .filter(|_| !packed)
            .zip(handover.as_ref())
            .and_then(|((at, _), packed)| {
                let since = u64::try_from(at.duration_since(self.asked).as_millis()).ok()?;
                since.checked_sub(packed.ms)
            });
        let arrive = (self.landed.as_ref())
            .and_then(|landed| read(landed, session, ".arrival.json"))
            .filter(|arrival| {
                let since = self.asked.checked_sub(CLOCKS_APART).ok();
                time(arrival, "at")
                    .zip(since)
                    .is_some_and(|(at, since)| at >= since)
            })
            .and_then(|arrival| Timed::said(&arrival["timed"]["arrive"]));
        Moved {
            session: session.to_owned(),
            asked: asked.map(|asked| asked.to_string()),
            told,
            handover,
            arrive,
            packed: packed.then(|| BY_ITS_NODE.to_owned()),
            lands_parked: (packed && self.lands_parked).then_some(true),
            seen: seen.map(|(_, seen, _)| seen.clone()),
            presence_at: seen.and_then(|(.., at)| at.clone()),
        }
    }

    /// Keeps what `line`, one the carry says, says it first saw a
    /// session as where it went ([`SIGHTING`]): the first said of
    /// each session, since one that lands parked and is woken is
    /// seen running after. A word other than the two, or a time
    /// that reads as none, is left out.
    fn sighted(&mut self, line: &Value) {
        let sighting = &line[SIGHTING];
        let (Some(session), Some(seen)) = (sighting["session"].as_str(), sighting["as"].as_str())
        else {
            return;
        };
        let said_before = self.seen.iter().any(|(one, ..)| one == session);
        if said_before || !["parked", "running"].contains(&seen) {
            return;
        }
        let at = sighting["presence_at"].as_str();
        let at = at.filter(|at| at.parse::<jiff::Timestamp>().is_ok());
        self.seen
            .push((session.to_owned(), seen.to_owned(), at.map(str::to_owned)));
    }

    /// The carry `record` records, with what each session's files say
    /// now.
    fn carry(&self, record: Record) -> Carry {
        Carry {
            record,
            by: Some(self.by.clone()),
            sessions: (self.sessions.iter())
                .map(|session| self.moved(session))
                .collect(),
        }
    }

    /// Hears `line`, one the carry says: at the first that says its
    /// answer step begun, a machine another made lays the carry as
    /// `so_far` records it for its maker. Each session here has ended
    /// by then, so the machine may be stopped before the carry ends.
    pub(in crate::node) fn heard(&mut self, line: &Value, so_far: impl FnOnce() -> Record) {
        self.sighted(line);
        if !self.made || self.answering || line["step"] != "answer" || line["state"] != "doing" {
            return;
        }
        self.answering = true;
        self.laid(&self.carry(so_far()));
    }

    /// Lays the carry `record` records for the maker of a machine
    /// another made, with what it says of each session, then keeps it
    /// in `log`: laid first, so whoever reads the kept line finds the
    /// laid one there.
    pub(in crate::node) fn ended(&self, log: &Log, record: Record) {
        let carry = self.carry(record);
        if self.made {
            self.laid(&carry);
        }
        log.keep_carry_today(&carry);
    }

    /// Lays `carry` in the quest's outbox, saying in the log where it
    /// couldn't: a line not laid costs its maker a number, never the
    /// carry.
    fn laid(&self, carry: &Carry) {
        if let Err(why) = self.lay(carry) {
            said!(
                "the carry of {} wasn't laid for this machine's maker: {why}",
                carry.record.subject.escape_debug()
            );
        }
    }

    /// Writes [`CARRIED`] whole: the carries it held but this one as
    /// it was laid before, then this one, the last [`KEPT`] of them.
    fn lay(&self, carry: &Carry) -> Result<(), String> {
        let outbox = self.outbox()?;
        let held = through::done_read(&outbox.join(CARRIED)).unwrap_or_default();
        let mut kept: Vec<Carry> = (held.lines())
            .filter_map(|line| serde_json::from_str(line).ok())
            .filter(|one| !same(one, carry))
            .collect();
        kept.push(carry.clone());
        let mut said = Vec::new();
        for one in &kept[kept.len().saturating_sub(KEPT)..] {
            serde_json::to_writer(&mut said, one).map_err(|error| error.to_string())?;
            said.push(b'\n');
        }
        through::laid_whole(&outbox, CARRIED, &said)
    }

    /// The quest's outbox, each folder of it made where it isn't
    /// there: each from the quest's scratch down is a folder and no
    /// link, since a session may write there and a link would lead
    /// the node's write wherever it pointed.
    fn outbox(&self) -> Result<PathBuf, String> {
        let mut folder = self.scratch.clone();
        for below in [None, Some("handover"), Some("outbox")] {
            folder.extend(below);
            let cant = |why: &dyn std::fmt::Display| format!("{}: {why}", folder.display());
            match fs::symlink_metadata(&folder) {
                Ok(found) if found.is_dir() => {}
                Ok(_) => return Err(cant(&"a link or no folder")),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    fs::create_dir(&folder).map_err(|error| cant(&error))?;
                }
                Err(error) => return Err(cant(&error)),
            }
        }
        Ok(folder)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::{CARRIED, KEPT, Moves};
    use crate::timings::{Act, Log, Record, STEP_MOST as NAME_MOST, STEPS_MOST, Timed, Took};

    // A session its node packed at rest, and what the carry saw.
    mod packed;

    /// The quest carried.
    const QUEST: &str = "QEST-20261128-HARBOR";

    /// When its carry was asked.
    const ASKED: &str = "2026-11-28T20:00:00.25Z";

    /// The carry of `sessions` of [`QUEST`] from skiff to tern, asked
    /// at [`ASKED`] by skiff's own node, skiff keeping all it keeps in
    /// `dir` and `made` by another machine or by none.
    fn moves(dir: &Path, sessions: &[&str], made: bool) -> Moves {
        let scratch = dir.join("scratch").join(QUEST);
        fs::create_dir_all(dir.join("scratch")).expect("the quests' scratch");
        Moves {
            handover: scratch.join("handover").join("skiff"),
            landed: Some(scratch.join("outbox.from-tern")),
            scratch,
            sessions: sessions.iter().map(|one| (*one).to_owned()).collect(),
            asked: ASKED.parse().expect("a time"),
            by: "node@skiff".to_owned(),
            made,
            answering: false,
            lands_parked: false,
            seen: Vec::new(),
        }
    }

    /// That carry's record once `steps` finished.
    fn record(steps: &[(&str, u64)]) -> Record {
        Record {
            at: "2026-11-28T20:00:41Z".to_owned(),
            act: Act::Carry,
            subject: QUEST.to_owned(),
            from: "skiff".to_owned(),
            to: Some("tern".to_owned()),
            failed: None,
            ms: 40_750,
            steps: (steps.iter())
                .map(|&(step, ms)| Took {
                    step: step.to_owned(),
                    ms,
                })
                .collect(),
        }
    }

    /// The steps of a carry up to its answer, and all six.
    const BEFORE_ANSWER: [(&str, u64); 5] = [
        ("find", 40),
        ("push", 5_200),
        ("share", 900),
        ("start", 310),
        ("close", 2_300),
    ];

    /// Writes `said` as the file `named` in `folder`.
    fn put(folder: &Path, named: &str, said: &Value) {
        fs::create_dir_all(folder).expect("its folder");
        fs::write(folder.join(named), said.to_string()).expect("the file");
    }

    /// A done file of `session` written at `at` whose handover took
    /// 3,180 ms.
    fn done(session: &str, at: &str) -> Value {
        json!({"session": session, "at": at, "trees": ["since"], "timed": {"handover": {
            "ms": 3_180,
            "steps": [{"step": "session", "ms": 31}, {"step": "tree", "ms": 1_204},
                      {"step": "tree", "ms": 40}, {"step": "scratch", "ms": 1_900}],
        }}})
    }

    /// The file an arrival of `session` sent home at `at`, which
    /// failed at its tree after 21,912 ms.
    fn arrival(session: &str, at: &str) -> Value {
        json!({"session": session, "at": at, "why": "its tree wasn't laid", "timed": {"arrive": {
            "ms": 21_912,
            "steps": [{"step": "wait", "ms": 16}, {"step": "tree", "ms": 21_870}],
            "failed": "tree",
        }}})
    }

    /// Each line of the files in `folder`, as JSON.
    fn lines(folder: &Path) -> Vec<Value> {
        let mut files: Vec<PathBuf> = (fs::read_dir(folder).into_iter().flatten().flatten())
            .map(|file| file.path())
            .filter(|file| file.is_file())
            .collect();
        files.sort();
        (files.iter())
            .flat_map(|file| {
                let held = fs::read_to_string(file).expect("a file of lines");
                let read: Vec<Value> = (held.lines())
                    .map(|line| serde_json::from_str(line).expect("a JSON line"))
                    .collect();
                read
            })
            .collect()
    }

    /// What skiff laid for its maker of [`QUEST`], a carry a line.
    fn laid(moves: &Moves) -> Vec<Value> {
        lines(&moves.scratch.join("handover").join("outbox"))
    }

    #[test]
    fn a_carrys_line_says_what_each_sessions_files_say_took_how_long() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut moves = moves(dir.path(), &["s-one"], false);
        put(
            &moves.handover,
            "s-one.done.json",
            &done("s-one", "2026-11-28T20:00:05.25Z"),
        );
        let landed = moves.landed.clone().expect("where tern's files land");
        put(
            &landed,
            "s-one.arrival.json",
            &arrival("s-one", "2026-11-28T20:00:30Z"),
        );
        let answering = json!({"step": "answer", "state": "doing", "said": "waiting"});
        moves.heard(&answering, || {
            panic!("a machine nobody made lays nothing as its answer begins")
        });
        let record = record(&BEFORE_ANSWER);
        moves.ended(&Log::at(dir.path().join("timings")), record.clone());
        let kept = lines(&dir.path().join("timings"));
        let [line] = kept.as_slice() else {
            panic!("the carry is kept as one line: {kept:?}");
        };
        assert_eq!(
            line["sessions"],
            json!([{
                "session": "s-one",
                "asked": ASKED,
                "told": 1_820,
                "handover": {"ms": 3_180, "steps": [
                    {"step": "session", "ms": 31}, {"step": "tree", "ms": 1_204},
                    {"step": "tree", "ms": 40}, {"step": "scratch", "ms": 1_900},
                ]},
                "arrive": {"ms": 21_912, "failed": "tree", "steps": [
                    {"step": "wait", "ms": 16}, {"step": "tree", "ms": 21_870},
                ]},
            }]),
            "each act as its file says it, and the packing begun five seconds after the asking \
             less the handover's own"
        );
        assert_eq!(line["by"], "node@skiff", "and who ordered it: {line}");
        assert_eq!(
            serde_json::from_value::<Record>(line.clone()).expect("a record"),
            record,
            "a reader of records alone reads the line as it did"
        );
        assert_eq!(laid(&moves), [json!(null); 0], "and nothing is laid");
    }

    #[test]
    fn a_file_that_says_no_time_or_is_an_earlier_carrys_leaves_its_part_out() {
        let dir = tempfile::tempdir().expect("a folder");
        let sessions = ["s-plain", "s-older", "s-none", "../s-out", "s-ahead"];
        let moves = moves(dir.path(), &sessions, false);
        let landed = moves.landed.clone().expect("where tern's files land");
        // Files with no `timed` key, as an older harness writes them.
        let plain = json!({"session": "s-plain", "at": "2026-11-28T20:00:05Z"});
        put(&moves.handover, "s-plain.done.json", &plain);
        let arriving =
            json!({"session": "s-plain", "at": "2026-11-28T20:00:09Z", "arriving": true});
        put(&landed, "s-plain.arrival.json", &arriving);
        // Files an earlier carry left.
        put(
            &moves.handover,
            "s-older.done.json",
            &done("s-older", "2026-11-28T19:59:59Z"),
        );
        put(
            &landed,
            "s-older.arrival.json",
            &arrival("s-older", "2026-11-28T19:58:00Z"),
        );
        // Files a session named as no file of the folder would read.
        put(
            &moves.scratch.join("handover"),
            "s-out.done.json",
            &done("../s-out", "2026-11-28T20:00:05Z"),
        );
        // An arrival stamped by a clock half a minute behind.
        put(
            &landed,
            "s-ahead.arrival.json",
            &arrival("s-ahead", "2026-11-28T19:59:30Z"),
        );
        moves.ended(&Log::at(dir.path().join("timings")), record(&BEFORE_ANSWER));
        let kept = lines(&dir.path().join("timings"));
        let said = kept[0]["sessions"].as_array().expect("its sessions");
        for (one, session) in said.iter().zip(sessions).take(4) {
            assert_eq!(
                one,
                &json!({"session": session, "asked": ASKED}),
                "a part no file of this carry says is left out, never a zero"
            );
        }
        assert_eq!(
            (said[4].get("handover"), &said[4]["arrive"]["ms"]),
            (None, &json!(21_912)),
            "an arrival stamped inside a minute before the asking is this carry's"
        );
    }

    #[test]
    fn a_step_is_kept_only_under_a_plain_name_and_an_act_only_so_long() {
        let long = "x".repeat(NAME_MOST + 1);
        let said = json!({"ms": 7, "failed": "its tree at /home/reef", "steps": [
            {"step": "tree", "ms": 3},
            {"step": "Tree of /home/reef", "ms": 2},
            {"step": "notes"},
            {"step": "place", "ms": "2"},
            {"step": long, "ms": 1},
            {"step": "a-2nd-tree", "ms": 1},
        ]});
        assert_eq!(
            Timed::said(&said),
            Some(Timed {
                ms: 7,
                steps: vec![
                    Took {
                        step: "tree".to_owned(),
                        ms: 3
                    },
                    Took {
                        step: "a-2nd-tree".to_owned(),
                        ms: 1
                    },
                ],
                failed: None,
            }),
            "a session writes the file, so only a step's plain name and whole milliseconds \
             are kept"
        );
        let many: Vec<Value> = (0..150).map(|_| json!({"step": "tree", "ms": 1})).collect();
        let kept = Timed::said(&json!({"ms": 150, "steps": many})).expect("an act");
        assert_eq!(
            kept.steps.len(),
            STEPS_MOST,
            "no more steps than a file says"
        );
        assert_eq!(
            Timed::said(&json!({"steps": []})),
            None,
            "an act that says no time says nothing"
        );
    }

    #[test]
    fn a_machine_another_made_lays_its_carry_as_the_answer_begins_and_as_it_ends() {
        let dir = tempfile::tempdir().expect("a folder");
        let mut moves = moves(dir.path(), &["s-one"], true);
        put(
            &moves.handover,
            "s-one.done.json",
            &done("s-one", "2026-11-28T20:00:05.25Z"),
        );
        let pushing = json!({"step": "push", "state": "doing", "said": "waiting"});
        moves.heard(&pushing, || {
            panic!("nothing is laid before the answer step")
        });
        assert_eq!(laid(&moves), [json!(null); 0], "nothing yet");
        let answering = json!({"step": "answer", "state": "doing", "said": "waiting"});
        moves.heard(&answering, || record(&BEFORE_ANSWER));
        let first = laid(&moves);
        let [line] = first.as_slice() else {
            panic!("laid as its sessions here have ended: {first:?}");
        };
        assert_eq!(
            (
                line["steps"].as_array().map(Vec::len),
                &line["steps"][4]["step"],
                &line["sessions"][0]["handover"]["ms"],
                &line["from"]
            ),
            (Some(5), &json!("close"), &json!(3_180), &json!("skiff")),
            "with the steps done by then and each handover: {line}"
        );
        moves.heard(&answering, || {
            panic!("laid once as the answer begins, not at each wait it says")
        });
        let mut all = BEFORE_ANSWER.to_vec();
        all.push(("answer", 32_000));
        moves.ended(&Log::at(dir.path().join("timings")), record(&all));
        assert_eq!(
            laid(&moves),
            lines(&dir.path().join("timings")),
            "and laid over that as it ends: the one line its own log keeps"
        );
        assert_eq!(laid(&moves)[0]["steps"][5]["step"], "answer");
    }

    #[test]
    fn a_quests_last_carries_are_laid_the_newest_last() {
        let dir = tempfile::tempdir().expect("a folder");
        let log = Log::at(dir.path().join("timings"));
        let outbox = dir
            .path()
            .join("scratch")
            .join(QUEST)
            .join("handover/outbox");
        fs::create_dir_all(&outbox).expect("the outbox");
        fs::write(outbox.join(CARRIED), "no carry's line\n").expect("a file left there");
        for minute in 0..=KEPT {
            let mut moves = moves(dir.path(), &["s-one"], true);
            let asked: jiff::Timestamp = ASKED.parse().expect("a time");
            moves.asked = asked
                .checked_add(jiff::SignedDuration::from_mins(
                    i64::try_from(minute).expect("few"),
                ))
                .expect("a later time");
            moves.ended(&log, record(&BEFORE_ANSWER));
        }
        let laid = lines(&outbox);
        let asked: Vec<&str> = (laid.iter())
            .filter_map(|line| line["sessions"][0]["asked"].as_str())
            .collect();
        assert_eq!(
            asked.len(),
            KEPT,
            "the oldest is let go, and what was no line"
        );
        assert_eq!(
            (asked[0], asked[KEPT - 1]),
            ("2026-11-28T20:01:00.25Z", "2026-11-28T20:08:00.25Z"),
            "the second carry first, the ninth last"
        );
    }

    #[test]
    fn nothing_is_laid_through_a_link_and_the_line_is_still_kept() {
        let dir = tempfile::tempdir().expect("a folder");
        let moves = moves(dir.path(), &["s-one"], true);
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder a session chose");
        let handover = moves.scratch.join("handover");
        fs::create_dir_all(&handover).expect("the handover");
        std::os::unix::fs::symlink(&elsewhere, handover.join("outbox")).expect("a link");
        let before = crate::lines::said().len();
        moves.ended(&Log::at(dir.path().join("timings")), record(&BEFORE_ANSWER));
        assert_eq!(
            fs::read_dir(&elsewhere).expect("the folder").count(),
            0,
            "the node writes nothing where a session's link leads"
        );
        assert_eq!(
            lines(&dir.path().join("timings")).len(),
            1,
            "its own line is kept"
        );
        let said = &crate::lines::said()[before..];
        assert!(
            said.iter()
                .any(|line| line.contains("wasn't laid for this machine's maker")
                    && line.ends_with("a link or no folder")),
            "and its log says why nothing was laid: {said:?}"
        );
    }
}
