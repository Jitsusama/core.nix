//! An answer of the person's let go where no ask is left to bear it,
//! kept as a record of its own until they clear it.
//!
//! An answer kept is owed its session (`kept.rs`). Where it is let go
//! and its ask stands again, the ask says so (`let_go.rs`). Where its
//! session asks that no more, or its ask goes with it, nothing at
//! their side said it: they had answered, and it reached nobody, and
//! only the journal knew (`unborne.rs`). Each such let-go now makes a
//! record here, served in the listing the wants ride in, of a kind of
//! its own: it is no want, bears no row and rings nothing, and says
//! who asked, what, when they answered, why that reached nobody and
//! what they chose or typed (the person, 2026-12-17: "i just don't
//! like undelivered things being closed without me having a say").
//!
//! Each record made is a pain of the daemon's own, whatever its why:
//! the journal says one line of it as it is made, which the
//! machine's count of its own pains hears (the crate's `pained.rs`).
//!
//! Only they clear one, by the launcher (`READ`); nothing else lets
//! one go but the count (`STAND_AT_MOST`), which the journal says. A
//! record rings no bell, tells no session and leaves their machine
//! by nothing here.
//!
//! What it doesn't do, each known:
//! - Past a log-out the record says who asked, what, when and why,
//!   and no more what they answered: the file names no answer, and
//!   the sealed hand-over that does lasts a restart, not a log-out.
//! - A shell older than the kind shows none of them; they stand on.
//! - Records that bear words they typed are let go for no count, so
//!   more than `STAND_AT_MOST` can stand, in memory, until cleared.
//! - How many were served is counted in memory, so a daemon started
//!   again counts each one standing as served anew.
//! - A record of an answer that found no ask (`made_unasked`) has
//!   only the address, the want and its time as its `ask`, and says
//!   the value they chose where a label would stand.
//! - Where the record of an ended session's answer can't be written
//!   its ask stands as it did before, and one already taken back is
//!   said in the journal alone.
//! - An answer let go while the node held it says it may have gone
//!   (`MAY_HAVE_GONE`) and stays so: the node's later word of that
//!   handing settles no record, and the journal's line of the
//!   let-go says as it did, «never given» of a yes among them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{AT_MOST, Kept, Stood, WORDS_AT_MOST, capitals, id, let_by, let_go, quoted, unwritten};
use crate::asker;
use crate::clock;
use crate::pained::{self, Pain};
use crate::served::PLACE;

mod hour;
mod turned;

use hour::Hour;

/// The record kind each such answer is served as: never a want, and
/// with no row of its own.
pub const KIND: &str = "answer-ungiven";

/// The ask that clears records, as the launcher sends it once he has
/// read them: `{"ask": "answer-ungiven-read", "keys": [..]}`.
pub const READ: &str = "answer-ungiven-read";

/// The file beside the keep's own that the records are kept in.
pub const FILE: &str = "answers-ungiven.json";

/// The most records that stand.
const STAND_AT_MOST: usize = 200;

/// Why a yes to a gate reached nobody once it is `YES_STANDS_MS` old
/// and its session raises that gate no more, as its row says it.
pub(super) const OLD_YES: &str =
    "your yes was more than twelve hours old and its session no longer asks that";

/// Why a yes kept for reach reached nobody where its session is
/// heard again and raises that gate no more. Each why here is what
/// his row says after a colon, in his words and never the journal's:
/// he has never said «gate» or «heard» of a session, and the row
/// shows what was asked, so a why names it as «that» (VV0WMB,
/// 2026-12-17).
pub(super) const BACK_WITHOUT: &str = "its session is back and no longer asks that";

/// As `BACK_WITHOUT`, its session asking him something else.
pub(super) const BACK_ASKING_ELSE: &str = "its session is back and asks something else now";

/// As `BACK_WITHOUT`, where another session began under its
/// address: its own is not back, so the why says a new one took its
/// place (`Stood::back_why`; VV0WMB, 2026-12-17).
pub(super) const NEW_WITHOUT: &str = "a new session took its place and no longer asks that";

/// As `NEW_WITHOUT`, that session asking him something else.
pub(super) const NEW_ASKING_ELSE: &str = "a new session took its place and asks something else now";

/// Why an answer is let go where it may have gone
/// (`Stood::may_have_gone`), in place of every other why here: only
/// what is known, so never that its session began again or that it
/// reached nobody (VV0WMB, 2026-12-17).
pub(super) const MAY_HAVE_GONE: &str = "it was on its way, and nothing says it arrived";

/// Why his answer to a question reached nobody where the node was
/// handed it as words `WORDS_AT_MOST` times and took it none.
pub(super) const NEVER_TAKEN: &str = "it was handed on five times and never taken";

/// Why his answer reached nobody where its ask was let go as the
/// oldest past the `AT_MOST` kept.
pub(super) const PAST_THE_MOST: &str =
    "more than 64 answers were being kept and this was the oldest";

// Two whys say a figure in words he reads, so each holds to its own.
const _: () = assert!(
    WORDS_AT_MOST == 5 && AT_MOST == 64,
    "NEVER_TAKEN says five and PAST_THE_MOST says 64: change the words with the figure"
);

/// How long what moved is counted before the journal says it, and
/// how often it says what stands unread while anything does.
const SAID_EVERY_MS: i64 = 3_600_000;

/// Why a file of the records can't be read where it is whole and
/// names no list of them.
const NO_LIST: &str = "it names no list of answers";

/// Why nothing is written to a file that couldn't be read and
/// couldn't be moved aside: what became of answers of his is in it.
const UNMOVED: &str = "it couldn't be read and couldn't be moved aside, so nothing is \
     written over it";

/// Moves the file at `path` aside, whole, under a name of its own
/// beside it that no file has, and gives where it lies.
fn aside(path: &Path) -> io::Result<PathBuf> {
    let mut named = path.as_os_str().to_owned();
    named.push(format!(".unread-{}", clock::now_ms()));
    let aside = PathBuf::from(named);
    if aside.exists() {
        let held = format!("{} is there already", aside.display());
        return Err(io::Error::other(held));
    }
    fs::rename(path, &aside)?;
    Ok(aside)
}

/// The most of a record's key the journal's line of a clearing
/// refused says, and the most of why its asker couldn't be told or
/// its file not written: so no line grows with what was sent.
const KEY_MOST: usize = 120;
const WHY_MOST: usize = 70;

/// What he answered, as a record says it: what he chose, by its
/// label, or what he typed, whole. His own words are dropped for no
/// count (`let_words.rs`; VV0WMB, 2026-12-17), and no ask is left
/// to bear these, so the record is the one place that says them.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Label(String),
    Words(String),
}

impl Said {
    /// What his `answer` says: what he typed, or the label of what he
    /// chose among `choices`, else its value. None where it says
    /// neither.
    fn of(answer: &Value, choices: Option<&Vec<Value>>) -> Option<Self> {
        if let Some(typed) = answer["other"].as_str() {
            return Some(Self::Words(typed.to_owned()));
        }
        let value = answer["value"].as_str()?;
        let label = choices
            .into_iter()
            .flatten()
            .find_map(|choice| (choice["value"] == value).then(|| choice["label"].as_str())?);
        Some(Self::Label(label.unwrap_or(value).to_owned()))
    }
}

/// One such answer.
#[derive(Clone, Debug, PartialEq)]
struct One {
    /// Its session's address, in capitals.
    address: String,
    /// The want record as last made of its session, with nothing
    /// that rings.
    ask: Value,
    /// When he answered.
    answered_at: i64,
    /// Why that reached nobody, on one line and never empty.
    why: String,
    /// When it was let go.
    let_go_at: i64,
    /// What he answered, held in memory alone.
    said: Option<Said>,
    /// Whether a making served it yet, since this daemon started.
    served: bool,
}

impl One {
    /// The key it is served under, in Agents' place, which a watch
    /// reads from a key's second part: no reader takes more from it,
    /// its want's id holding colons of its own.
    fn key(&self) -> String {
        let (address, want) = (&self.address, id(&self.ask));
        format!("{KIND}:{PLACE}:{address}:{want}:{}", self.answered_at)
    }

    /// What the file keeps of it: who asked, what, when he answered,
    /// why that reached nobody and when it was let go. Never what he
    /// answered, which is written to no file (`kept.rs`).
    fn entry(&self) -> Value {
        json!({
            "address": self.address,
            "ask": self.ask,
            "answeredAt": self.answered_at,
            "answerRefused": self.why,
            "letGoAt": self.let_go_at,
        })
    }

    /// One entry of the file, or none where it says no address, no
    /// ask or no time: its why is read on one line, and it holds
    /// nothing he answered, whatever the entry says of that.
    fn of_entry(said: &Value) -> Option<Self> {
        let address = said["address"].as_str().filter(|one| !one.is_empty())?;
        Some(Self {
            address: capitals(address),
            ask: Value::Object(said["ask"].as_object()?.clone()),
            answered_at: said["answeredAt"].as_i64()?,
            why: let_go::said_why(said["answerRefused"].as_str().unwrap_or("")),
            let_go_at: said["letGoAt"].as_i64()?,
            said: None,
            served: false,
        })
    }

    /// The journal's line of it as its record is made: whose ask
    /// it was to, that ask's kind and start, when he answered and
    /// why that reached nobody, each another's text on the one
    /// line. Nothing of what it asked or of what he answered. It
    /// is a pain (`pained.rs`), whatever its why: he answered, and
    /// no session has it.
    fn reached_nobody(&self) -> String {
        format!(
            "agents: an answer of the person's reached no session: what {} asked ({}) at \
             {}, answered at {}: \"{}\"",
            self.address,
            quoted(super::left::kind(&self.ask)),
            quoted(self.ask["since"].as_str().unwrap_or("")),
            clock::text_of(self.answered_at),
            self.why
        )
    }

    /// Whether it bears words he typed, which are let go for no
    /// count: this record is the one place left that says them.
    fn typed(&self) -> bool {
        matches!(self.said, Some(Said::Words(_)))
    }

    /// The whole record served of it.
    fn record(&self) -> Value {
        let mut record = self.entry();
        record["kind"] = json!(KIND);
        record["key"] = json!(self.key());
        // Read from the why, which the file keeps, so the mark
        // stands past a start with no field of its own there. Of the
        // set's words (`let_by.rs`) a record says this one alone.
        if self.why == MAY_HAVE_GONE {
            record["answerRefusedBy"] = json!(let_by::SENT);
        }
        match &self.said {
            Some(Said::Label(label)) => record["answerLabel"] = json!(label),
            // As an ask says of words it bears back: a reader takes
            // words with no word of their cut as not known whole.
            Some(Said::Words(words)) => {
                record["answerWords"] = json!(words);
                record["answerWordsCut"] = json!(false);
            }
            None => {}
        }
        record
    }
}

impl Stood {
    /// His answer to it as one that reached nobody for `why`, let go
    /// at `now_ms`: answered when the answer says, else then, and
    /// saying what he typed or the label of what he chose, else its
    /// value. Where it may have gone (`Stood::may_have_gone`) the
    /// record says that in place of `why`, whichever let-go asks:
    /// every record of a kept answer is made here, so none can say
    /// of one the node was handed that it reached nobody.
    fn ungiven(&self, why: &str, now_ms: i64) -> One {
        let why = if self.may_have_gone() {
            MAY_HAVE_GONE
        } else {
            why
        };
        let answer = self.answer.as_ref();
        let choices = self.record["answers"]["choices"].as_array();
        let mut ask = self.record.clone();
        unwritten(&mut ask);
        if let Some(fields) = ask.as_object_mut() {
            let _ = fields.remove("rings");
        }
        One {
            address: self.address.clone(),
            ask,
            answered_at: answer
                .and_then(|answer| answer["at"].as_i64())
                .unwrap_or(now_ms),
            why: let_go::said_why(why),
            let_go_at: now_ms,
            said: answer.and_then(|answer| Said::of(answer, choices)),
            served: false,
        }
    }
}

/// Every such answer standing, oldest first.
#[derive(Debug, Default)]
struct Records {
    all: Vec<One>,
    /// What moved since the journal last said it.
    hour: Hour,
    /// The file they are kept in; none for a keep read from no file,
    /// as a case's is.
    path: Option<PathBuf>,
    /// Whether the file lacks what stands, a write having failed.
    unwritten: bool,
    /// Why nothing is written to the file: it holds what couldn't be
    /// read and couldn't be moved aside (`aside`).
    unwritable: Option<String>,
}

impl Records {
    /// Keeps `made`, in place of one under its key, and gives the
    /// journal's lines of what that lets go for the count
    /// (`bounded`).
    fn made(&mut self, made: One) -> Vec<String> {
        self.hour.counted(&made.why);
        self.all.retain(|kept| kept.key() != made.key());
        self.all.push(made);
        self.bounded()
    }

    /// Lets go unread, the oldest first, what stands past
    /// `STAND_AT_MOST`, which nothing else does, so each line says
    /// whose it was, what it asked and why it had reached nobody,
    /// for him to be told by hand. Never one that bears words he
    /// typed, his own words being dropped for no count: where every
    /// one bears them none goes, and the hour's line says more stand
    /// than are held to (DM2UB0, 2026-12-17).
    fn bounded(&mut self) -> Vec<String> {
        let mut lines = Vec::new();
        while self.all.len() > STAND_AT_MOST {
            let Some(oldest) = self.all.iter().position(|one| !one.typed()) else {
                break;
            };
            let gone = self.all.remove(oldest);
            self.hour.dropped += 1;
            let said = |field: &str| gone.ask[field].as_str().map_or("", str::trim);
            let asked = Some(said("said")).filter(|said| !said.is_empty());
            lines.push(format!(
                "agents: an answer of the person's that reached nobody is let go unread, \
                 the oldest of more than {STAND_AT_MOST} standing: what {} asked ({}) at {}: \
                 \"{}\", answered at {}: \"{}\"",
                gone.address,
                said("wants"),
                quoted(said("since")),
                quoted(asked.unwrap_or_else(|| said("asked"))),
                clock::text_of(gone.answered_at),
                gone.why
            ));
        }
        lines
    }

    /// Writes the records to their file whole, renamed into place, so
    /// a daemon stopped mid-write finds the last whole one: each as
    /// `One::entry` has it, with nothing he answered.
    fn write(&mut self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(why) = &self.unwritable {
            return Err(io::Error::other(why.clone()));
        }
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let answers: Vec<Value> = self.all.iter().map(One::entry).collect();
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"v": 1, "answers": answers}).to_string())?;
        fs::rename(&writing, path)?;
        self.unwritten = false;
        Ok(())
    }

    /// Writes them (`write`), and says where that can't be done: they
    /// stand in memory all the same, and are written again at the
    /// next change.
    fn keep(&mut self) {
        if let Err(why) = self.write() {
            self.unwritten = true;
            eprintln!("{}", self.unkept(&why.to_string()));
        }
    }

    /// The journal's line where they can't be written, for `why`.
    fn unkept(&self, why: &str) -> String {
        let file = self.path.as_deref().unwrap_or(Path::new(FILE)).display();
        format!("agents: can't keep {file}: {why}")
    }
}

/// The answers that reached nobody, shared by the keep that makes
/// them and the ask that clears them. No part of whether two keeps
/// are alike, as nothing held beside the asks is.
#[derive(Clone, Debug, Default)]
pub struct Ungiven {
    records: Arc<Mutex<Records>>,
}

impl PartialEq for Ungiven {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Ungiven {
    /// The records, held for this call: one that panicked holding
    /// them left them whole, each change being made in one step.
    fn held(&self) -> MutexGuard<'_, Records> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps that the answer `one` held reached nobody, for `why`, as
    /// it is let go at `now_ms`: every let-go that leaves no ask to
    /// say so comes through here.
    pub(super) fn made(&self, one: &Stood, why: &str, now_ms: i64) {
        self.laid(one.ungiven(why, now_ms));
    }

    /// Keeps that his `answer` to the session at `address` reached
    /// nobody, the node having refused it for `why` at `now_ms`,
    /// where no ask is kept that it answers (`Kept::laid`): the
    /// record is made of what the answer itself holds, its want's
    /// kind and start by its id, with no words of the ask and, no
    /// choices being at hand, the value he chose for its label.
    pub(super) fn made_unasked(&self, address: &str, answer: &Value, why: &str, now_ms: i64) {
        // A seen answered nothing, so none is made of one (seen.rs).
        if super::seen::is_seen(answer) {
            return;
        }
        let want = answer["want"].as_str().unwrap_or("");
        let (kind, since) = want.split_once('@').unwrap_or((want, ""));
        self.laid(One {
            address: address.to_owned(),
            ask: json!({"address": address, "wants": kind, "since": since}),
            answered_at: now_ms,
            why: let_go::said_why(why),
            let_go_at: now_ms,
            said: Said::of(answer, None),
            served: false,
        });
    }

    /// Keeps `made`, saying the journal's line of each let go unread
    /// for the count, and writes the records.
    fn laid(&self, made: One) {
        let mut records = self.held();
        pained::say_pain(&made.reached_nobody(), Pain::Ungiven);
        for line in records.made(made) {
            eprintln!("{line}");
        }
        records.keep();
    }

    /// As `made`, for a let-go that takes the ask away with the
    /// answer: the record is on disk before this says true, so the
    /// ask may go. One that can't be written is not made at all,
    /// the journal saying why, and false says the ask must stay to
    /// say what the record would have.
    pub(super) fn written(&self, one: &Stood, why: &str, now_ms: i64) -> bool {
        let made = one.ungiven(why, now_ms);
        let reached_nobody = made.reached_nobody();
        let mut records = self.held();
        let stood = (records.all.clone(), records.hour.clone());
        let dropped = records.made(made);
        if let Err(why) = records.write() {
            eprintln!("{}", records.unkept(&why.to_string()));
            (records.all, records.hour) = stood;
            return false;
        }
        // Said only of a record that stands: one unwritten is not
        // made, and its ask stays to say what it would have.
        pained::say_pain(&reached_nobody, Pain::Ungiven);
        for line in dropped {
            eprintln!("{line}");
        }
        true
    }

    /// The records `path` keeps, or none where it isn't there, with
    /// the journal's line where a file that is there can't be read,
    /// or holds entries that are no record as this daemon writes
    /// one. A file that can't be read is what became of answers of
    /// his, so it is moved aside whole and its line ends on where it
    /// lies (`aside`); one that can't be moved lies where it was,
    /// and nothing is written over it. All of them are read, the
    /// count being held to once it is known which bear his words
    /// (`given_back`). None says what he answered, whatever the
    /// file says: a program he runs may write there, and the record
    /// would show it as his.
    #[must_use = "its lines are the journal's"]
    pub fn kept_at(path: &Path) -> (Self, Vec<String>) {
        let file = path.display();
        let said = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
                .map_err(|why| why.to_string())
                .and_then(|said| {
                    let listed = said["answers"].is_array();
                    listed.then_some(said).ok_or(NO_LIST.to_owned())
                }),
            Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(json!({"answers": []})),
            Err(why) => Err(why.to_string()),
        };
        let mut unwritable = None;
        let (said, mut lines) = match said {
            Ok(said) => (said, Vec::new()),
            Err(why) => {
                let lies = match aside(path) {
                    Ok(aside) => format!("it lies unchanged at {}", aside.display()),
                    Err(unmoved) => {
                        unwritable = Some(UNMOVED.to_owned());
                        format!(
                            "it couldn't be moved aside ({unmoved}), so it lies where it was \
                             and nothing is written over it"
                        )
                    }
                };
                let line = format!(
                    "agents: can't read the answers of the person's that reached nobody, \
                     {file}, so none stands: {why}: {lies}"
                );
                (Value::Null, vec![line])
            }
        };
        let entries = said["answers"].as_array().map_or(&[][..], Vec::as_slice);
        let all: Vec<One> = entries.iter().filter_map(One::of_entry).collect();
        let left = entries.len() - all.len();
        if left > 0 {
            lines.push(format!(
                "agents: left out {left} of the {} entries in the answers of the person's \
                 that reached nobody, {file}, each with no address, no ask or no time as \
                 this daemon writes one",
                entries.len()
            ));
        }
        let records = Records {
            all,
            hour: Hour::default(),
            path: Some(path.to_owned()),
            unwritten: false,
            unwritable,
        };
        let kept = Self {
            records: Arc::new(Mutex::new(records)),
        };
        (kept, lines)
    }

    /// Clears each of `keys` that stands, he having read it, and
    /// gives how many did: a key unknown, or cleared before, is none.
    /// The file is written before this returns, so a daemon stopped
    /// just after serves none of them again.
    ///
    /// # Errors
    ///
    /// Why the file couldn't be written, and then nothing is cleared:
    /// the asker is told, and clears again.
    pub fn cleared(&self, keys: &[String]) -> io::Result<usize> {
        let mut records = self.held();
        let stood = records.all.clone();
        records.all.retain(|one| !keys.contains(&one.key()));
        let cleared = stood.len() - records.all.len();
        if cleared == 0 {
            return Ok(0);
        }
        if let Err(why) = records.write() {
            records.all = stood;
            return Err(why);
        }
        records.hour.cleared += u32::try_from(cleared).unwrap_or(u32::MAX);
        Ok(cleared)
    }

    /// What a clearing `said` is answered, by the connection it came
    /// on: how many of its `keys` it took away (`cleared`), as
    /// `{"read": N}`, the loop `told` where it took any, so the
    /// records are made again without them. Only he clears a record,
    /// so `shell` says whether the launcher asked, as asker.rs proves
    /// it and a read of a landing is held to (read.rs; DM2UB0,
    /// 2026-12-17). Refused, with nothing cleared and nothing told:
    /// an ask naming no key, as `not-an-ask`; one from any other
    /// program, as `refused`; one whose asker couldn't be told, as
    /// `unproved`, which may be his own and so is handed to `journal`
    /// with why, to say in one line; and one whose file can't be
    /// written, as `unkept`, said the same way, since a record
    /// cleared in memory alone would be served again by the next
    /// start of the daemon.
    pub fn answer(
        &self,
        said: &Value,
        shell: impl FnOnce() -> Result<(), String>,
        told: impl FnOnce(),
        journal: impl FnOnce(String, &str),
    ) -> Value {
        let refused =
            |code: &str, message: &str| json!({"error": {"code": code, "message": message}});
        let keys = said["keys"].as_array().map_or(&[][..], Vec::as_slice);
        let keys: Vec<String> = keys
            .iter()
            .filter_map(|key| key.as_str().map(str::to_owned))
            .collect();
        let Some(first) = keys.first() else {
            return refused("not-an-ask", "a clearing names no `keys`");
        };
        let cut = |said: &str, most: usize| said.chars().take(most).collect::<String>();
        if let Err(why) = shell() {
            if why == asker::REFUSED {
                return refused(
                    "refused",
                    "only the launcher says what the person read, and what asked isn't it, \
                     so nothing was cleared",
                );
            }
            let others = match keys.len() - 1 {
                0 => String::new(),
                more => format!(" and {more} more"),
            };
            let line = format!(
                "agents: a clearing of an answer of the person's that reached nobody is \
                 refused, its caller not proved the launcher ({}): {:?}{others}",
                cut(&why, WHY_MOST),
                cut(first, KEY_MOST)
            );
            journal(line, &why);
            return refused(
                "unproved",
                &format!(
                    "{}, so nothing was cleared: clearing it again asks anew",
                    cut(&why, WHY_MOST)
                ),
            );
        }
        match self.cleared(&keys) {
            Ok(cleared) => {
                if cleared > 0 {
                    told();
                }
                json!({"read": cleared})
            }
            Err(why) => {
                let why = why.to_string();
                journal(self.held().unkept(&why), &why);
                refused(
                    "unkept",
                    &format!(
                        "the answers that reached nobody can't be written ({}), so nothing \
                         was cleared: clearing it again asks anew",
                        cut(&why, WHY_MOST)
                    ),
                )
            }
        }
    }

    /// What he answered of each record that says it, by its key, for
    /// the sealed hand-over his answers owed go by (owed.rs): the one
    /// road it takes past a start of the daemon, and it ends with his
    /// login.
    pub(super) fn answers(&self) -> Value {
        let records = self.held();
        let said = records.all.iter().filter_map(|one| {
            Some(match one.said.as_ref()? {
                Said::Label(label) => json!({"key": one.key(), "label": label}),
                Said::Words(words) => json!({"key": one.key(), "words": words}),
            })
        });
        said.collect()
    }

    /// Gives each record read from the file what he answered of it,
    /// where `handed`, what the manager hands back, says it under
    /// that record's key. One it says for a key that stands no more,
    /// he having cleared it, is served by nothing.
    pub(super) fn given_back(&self, handed: Option<&Value>) {
        let answers = handed.and_then(|handed| handed["ungiven"].as_array());
        let mut records = self.held();
        for answer in answers.into_iter().flatten() {
            let its = |one: &&mut One| one.said.is_none() && answer["key"] == one.key().as_str();
            let said = |field: &str| answer[field].as_str().map(str::to_owned);
            let label = said("label").map(Said::Label);
            let words = said("words").map(Said::Words);
            if let Some(one) = records.all.iter_mut().find(its) {
                one.said = words.or(label);
            }
        }
        // Only now is it known which bear his words, so only now is
        // what was read held to the count.
        let gone = records.bounded();
        for line in &gone {
            eprintln!("{line}");
        }
        if !gone.is_empty() {
            records.keep();
        }
    }

    /// The journal's line of what moved, once `SAID_EVERY_MS` have
    /// passed at `now_ms` since the counting began, which it does as
    /// this is first asked with something counted or any record
    /// standing: so the line is said each hour an answer reached
    /// nobody, he cleared one or one was let go for the count, and
    /// each hour on while any stands unread, since an answer of his
    /// that stands is never in no line (DM2UB0, 2026-12-17). With
    /// none standing and nothing counted it says nothing.
    pub(super) fn said(&self, now_ms: i64) -> Option<String> {
        let mut records = self.held();
        let stand = records.all.len();
        let Some(since) = records.hour.since else {
            if stand > 0 || records.hour.moved() {
                records.hour.since = Some(now_ms);
            }
            return None;
        };
        let over = now_ms - since;
        if over < SAID_EVERY_MS {
            return None;
        }
        let was = std::mem::take(&mut records.hour);
        records.hour.since = (stand > 0).then_some(now_ms);
        Some(was.line(over / 60_000, stand))
    }

    /// Writes the records again where a write of them failed.
    pub(super) fn keep(&self) {
        let mut records = self.held();
        if records.unwritten {
            records.keep();
        }
    }

    /// Each answer standing, a whole record, the oldest first, as a
    /// making serves it: one served for the first time is counted.
    #[must_use]
    pub fn records(&self) -> Vec<Value> {
        let mut records = self.held();
        let Records { all, hour, .. } = &mut *records;
        for one in all.iter_mut().filter(|one| !one.served) {
            one.served = true;
            hour.served += 1;
        }
        all.iter().map(One::record).collect()
    }
}

impl Kept {
    /// The answers of the person's that reached nobody.
    #[must_use]
    pub fn ungiven(&self) -> Ungiven {
        self.ungiven.clone()
    }

    /// Takes that he cleared answers that reached nobody: what he
    /// answered of them goes with them, so the service manager is
    /// handed his answers anew at the next write (`Kept::write`).
    pub fn ungiven_cleared(&mut self) {
        self.unwritten = true;
    }

    /// What is served of what the sessions ask: the want records
    /// (`standing`), then each answer that reached nobody, standing
    /// until he clears it, and each ask he answered (held.rs): no asks.
    #[must_use]
    pub fn served(&self, made: Vec<Value>) -> Vec<Value> {
        let mut served = self.standing(made);
        served.extend(self.ungiven.records());
        served.extend(self.held());
        served
    }
}

#[cfg(test)]
mod tests;
