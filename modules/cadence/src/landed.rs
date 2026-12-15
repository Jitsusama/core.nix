//! `cadence landed`: what landed in the last day, what each change gave
//! Joel to see, and each session's run of pieces that gave him nothing,
//! so he can see for himself whether plumbing comes mixed with things he
//! can work with, as he asked on 6 December. A piece is one landing, or
//! a session's quiet landings in a row whose merges moved a file in
//! common, so a chain of changes to one place is one. A landing no line
//! says anything of is
//! counted apart, as it is in no run. A look: it keeps nothing.
//! The hour holds the longest run to his rule (`hour/measures/to_see.rs`),
//! and this reads the same landings by the same rule, with what this
//! machine knows of them as the hour reads it, but that the hour reads
//! it only of sessions with no work named for them: this look isn't
//! told the file that names work, so it reads every session alike and
//! says so under its rows wherever it lists a run or a landing read as
//! seen, and in its JSON's `named_work_read`. What of the machine it
//! couldn't read, and the looks it read and passed over, it says above
//! its rows, and each landing a session's
//! run is counted from by his having seen it under them, or in its
//! JSON's `unread`, `passed_over` and `seen`. All are answer and not a note on the
//! way: with a source unread the rows count more than they would with
//! it read, and the landings a look cut from a run are in no row, so
//! whoever reads the answer, a pipe too, needs them to read it right.
//! Journalctl's own complaints it drops: its stderr holds only its own
//! words.

use jiff::Timestamp;
use serde_json::{Value, json};
use terminal_kit::ink::Pen;
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Context, Exit, Failure};

use crate::axes::landings::reach;
use crate::hour::measures::to_see::known::{self, Passed, Read};
use crate::hour::measures::to_see::pieces::{self, Row, SEEN_SAID, Seen};
use crate::hour::measures::to_see::{self, IN_A_ROW, Landing, Run};
use crate::mesh::Mesh;
use crate::{failed, folders, now_ms, wrongly};

/// `cadence landed`: prints the last day's landings as text, or as JSON
/// where the kit's `--format` asks.
pub fn run(context: &Context, mut args: impl Iterator<Item = String>) -> Result<(), Failure> {
    if let Some(word) = args.next() {
        return Err(wrongly(
            "landed",
            format!("{word} isn't something it takes"),
        ));
    }
    let (_, state_home, folder) = folders().map_err(failed)?;
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let now = now_ms() / 1000;
    // The mesh holds tens of thousands of messages a day and each is
    // opened, and what the machine knows of them is read from two
    // journals that may each take a minute where one is held, so the
    // wait is said over both, but for the JSON form, whose stderr
    // carries only an error.
    let reading = (!context.format().is_json())
        .then(|| context.wait("reading two days of landings and what this machine knows of them"))
        .and_then(Result::ok);
    let landed = match to_see::read(&mesh, now) {
        Ok(landed) => landed,
        Err(why) => {
            if let Some(reading) = reading {
                let _ = reading.failed("the mesh's messages weren't read");
            }
            return Err(
                Failure::new(Exit::Failed, "the mesh's messages couldn't be read").because(why),
            );
        }
    };
    // journalctl's own complaints are dropped, and what didn't read is
    // said in the answer instead, with each landing that ended a run by
    // his having seen it: a run a look cut short would else be missing
    // from the one command that lists runs, with no reason given.
    let read = known::read(&folder, &state_home, now, &landed, reach::quietly);
    if let Some(reading) = reading {
        let _ = reading.done(&format!("read {}", changes(landed.len())));
    }
    let answer = Answer::of(&landed, &read, now);
    if context.format().is_json() {
        context.answer(&answer.json())
    } else {
        context.say(&answer.said(&context.out, context.room))
    }
    .map_err(|error| {
        Failure::new(Exit::Failed, "the answer couldn't be said").because(error.to_string())
    })
}

/// What the look answers with: the landings, oldest first, each
/// session's run of one or more pieces, longest first, each session's
/// that didn't say what they gave him, the most first, why each source
/// of what the machine knows of them didn't read, the looks that read
/// and were passed over, both as a person is told them, each landing that
/// ended a run by his having seen it, and when it was read, in seconds.
struct Answer<'a> {
    landed: &'a [Landing],
    runs: Vec<Row>,
    unsaid: Vec<Run>,
    unread: &'a [String],
    passed: &'a [Passed],
    short_of: Vec<String>,
    seen: &'a [Seen],
    now: i64,
}

/// What is said under the rows wherever there is a run or a landing
/// read as seen, since this look can't tell a session with work named
/// for it, whose run the hour counts apart, by landings, and cuts by
/// words alone: its row here is one the card's line doesn't hold.
const NAMED_APART: &str = "every session is read alike here; on the card one with work named \
    for it is counted apart, by its landings, whatever look was opened";

/// How long so many seconds are, as a person reads it. Neither span
/// this is given runs backwards: a look sees a landing only where it
/// was opened once the landing had reached him (`Known::seen_by`), and
/// none dated ahead of the read is kept, so the nought is for the
/// number's kind alone.
fn lasting(seconds: i64) -> String {
    terminal_kit::time::span(u64::try_from(seconds).unwrap_or(0))
}

/// Each of `words` as lines for a person: held to one line, wrapped to
/// the room with its further lines hung, so where one entry ends and
/// the next begins reads at a glance, and inked by `ink`.
fn lines(words: &[String], room: Room, ink: impl Fn(&str) -> String) -> Vec<String> {
    words
        .iter()
        .flat_map(|words| layout::hanging(words, 0, room))
        .map(|line| ink(&line))
        .collect()
}

/// A moment at so many milliseconds, as RFC 3339 says it, in UTC.
fn stamp(at_ms: i64) -> String {
    Timestamp::from_millisecond(at_ms).map_or_else(|_| String::new(), |at| at.to_string())
}

/// So many changes, as a person counts them.
fn changes(count: usize) -> String {
    if count == 1 {
        "1 change".to_owned()
    } else {
        format!("{count} changes")
    }
}

impl<'a> Answer<'a> {
    /// The answer over `landed` at `now`, in seconds, by what the
    /// machine's `read` gave: its rows by what is known, and its words
    /// of what didn't read and what was read as seen.
    fn of(landed: &'a [Landing], read: &'a Read, now: i64) -> Self {
        Answer {
            runs: pieces::rows(landed, &read.known),
            unsaid: to_see::unsaid_by(landed),
            unread: &read.unread,
            passed: &read.passed,
            short_of: read.short_of(),
            seen: &read.seen,
            landed,
            now,
        }
    }

    /// The landings and runs for a script, as they were read: when, each
    /// landing with when the note that landed it was sent, each run, and
    /// each session's landings that didn't say, which are in no run.
    /// A run's `pieces` are what the rule counts, and its `changes` are
    /// every landing of them, newest first. The schema is its fourth:
    /// under the first a run was landings in a row, each counted, and
    /// a script that counted a run's `changes` now counts its `pieces`;
    /// under the second `seen` held sentences, not records; under the
    /// third a record of `seen` held `pressed`, which claimed a key of
    /// his for a time the launcher writes for a walk too, and `unread`
    /// held a sentence of the looks passed over.
    /// A landing's `gave` is null both where it gave him nothing and
    /// where no line says, which `said` tells apart. `unread` says why
    /// each source of the machine's own knowledge didn't read, where
    /// one didn't: with core's merges unread every landing is a piece
    /// of its own, which a script couldn't else tell from real pieces.
    /// `passed_over` holds each look that read but was passed over for
    /// naming an opener cadence doesn't know, which leaves landings
    /// unseen as a folder unread would: its id, whole, whose it was,
    /// and as `opener` what its file holds where the opener is named,
    /// whole, be it a name or what is none: whatever JSON the file
    /// held, of any type and as large as a look's file may be, one
    /// record a look however many there are, so a script asks its type
    /// before it reads it as a name. They are in the order of their
    /// ids, as the line for a person counts its first.
    /// With either not empty the rows may count more.
    /// `seen` holds each landing a session's run is counted from by his
    /// having seen it (`pieces::ended_seen`), which is in no run: its
    /// change, whose it was, when it reached this machine, the look
    /// opened after by its id, whole, as its file is named, the state
    /// that file says, as `opened` the time the look is read by, the
    /// field of the file that gives it, and as `in_launcher` whether
    /// that time is the
    /// launcher's (`Opened::in_launcher`), which it writes at his press
    /// and at an Open walked to from outside alike; any other is a
    /// session's, which can run late, and where the state is resolved
    /// and the field `resolvedAt` it is when a session resolved the
    /// look as seen and no time of its opening, which it follows
    /// (`Opened::opened_said`). Neither is proof of a key
    /// of his, nor the first that the launcher wrote it: the folder is
    /// any session's to write, and the daemon that dates a look for
    /// the launcher does for whatever asks it. `opened` is the time of
    /// the look given and not of the first that showed the landing:
    /// where one the launcher dated shows it, that one is given though
    /// a clock stamped another earlier (`Known::seen_by`), and a look
    /// is launcher-dated only until a clock resolves it or he answers
    /// it, so the look, its time and the span from `reached` can each
    /// differ between two reads of one landing. It is this
    /// look's read of every session: the hour reads none of a session
    /// with work named for it, so `named_work_read` is false, always,
    /// and a run here may be of a session the card counts apart.
    fn json(&self) -> Value {
        let landings: Vec<Value> = self
            .landed
            .iter()
            .map(|one| {
                json!({"change": one.change, "by": one.by, "at": stamp(one.at),
                    "gave": one.gave.words(), "said": one.gave.said()})
            })
            .collect();
        let runs: Vec<Value> = self
            .runs
            .iter()
            .map(|run| {
                let changes: Vec<&str> = run
                    .pieces
                    .iter()
                    .flat_map(|piece| piece.changes.iter().map(String::as_str))
                    .collect();
                let pieces: Vec<Value> = run
                    .pieces
                    .iter()
                    .map(|piece| {
                        json!({"changes": piece.changes, "newest": stamp(piece.newest),
                            "oldest": stamp(piece.oldest)})
                    })
                    .collect();
                json!({"by": run.by, "changes": changes, "pieces": pieces})
            })
            .collect();
        let unsaid: Vec<Value> = self
            .unsaid
            .iter()
            .map(|run| json!({"by": run.by, "changes": run.changes}))
            .collect();
        let seen: Vec<Value> = self
            .seen
            .iter()
            .map(|one| {
                json!({"change": one.change, "by": one.by,
                    "reached": stamp(one.reached * 1000), "look": one.look.look,
                    "state": one.look.state, "opened": stamp(one.look.at * 1000),
                    "opened_from": one.look.field, "in_launcher": one.look.in_launcher()})
            })
            .collect();
        let passed: Vec<Value> = self
            .passed
            .iter()
            .map(|one| json!({"look": one.look, "by": one.by, "opener": one.opener}))
            .collect();
        json!({
            "schema": "cadence.landed/4",
            "at": stamp(self.now * 1000),
            "since_s": to_see::SINCE,
            "in_a_row_at_most": IN_A_ROW,
            "landings": landings,
            "runs": runs,
            "unsaid": unsaid,
            "unread": self.unread,
            "passed_over": passed,
            "seen": seen,
            "named_work_read": false,
        })
    }

    /// How long ago the note that landed a change was sent, at so many
    /// milliseconds, or nothing for one stamped after the read, as by a
    /// clock a little ahead.
    fn ago(&self, at: i64) -> String {
        u64::try_from(self.now - at / 1000)
            .map(terminal_kit::time::span)
            .unwrap_or_default()
    }

    /// What is said under the rows: each landing read as seen as a
    /// person is told it, whose run is counted from after it, how long
    /// ago it reached this machine, and the look opened how long
    /// after; then, where there is such a landing or a run, that the
    /// card reads a session with work named for it another way. The
    /// session may have a row still, of what it landed after. A look
    /// is said as marked opened in the launcher where its file is
    /// dated as the launcher dates one, and never as opened by him,
    /// since the launcher dates a walk's Open as it does his press and
    /// the mark is a file's, which a session can write; one a
    /// session dated is said as stamped by its clock, or as resolved
    /// as seen by a session where the time is that, each a time that
    /// can run late, so he doesn't take the span for when it was
    /// opened (`Opened::opened_said`). The hour's journal says the
    /// look's dating in those words too, and the landing in the words
    /// said here (`SEEN_SAID`).
    fn under(&self) -> Vec<String> {
        let said = self.seen.iter().map(|one| {
            let after = format!("{} after", lasting(one.look.at - one.reached));
            let (named, opened) = (one.look.named(), one.look.opened_said(&after));
            format!(
                "{} by {} {SEEN_SAID}: it reached this machine {} ago and the look named \
                 {named} {opened}",
                one.change,
                one.by,
                lasting(self.now - one.reached),
            )
        });
        let alike = !(self.runs.is_empty() && self.seen.is_empty());
        said.chain(alike.then(|| NAMED_APART.to_owned())).collect()
    }

    /// The answer for a person: how many landed and how many gave him
    /// something; what of the machine's own records didn't read, and
    /// the looks passed over, which the rows under it are to be read
    /// by; those that gave him
    /// something, newest first, each with what it gave; then each run
    /// of one or more pieces that gave him nothing; then each session's
    /// that didn't say, which are in no run; then each landing a run is
    /// counted from by his having seen it, which is in none either, and
    /// that named work is read no other way here ([`Answer::under`]).
    /// A line of either kind is held to one line and wrapped to the
    /// room, as the rows are, since what didn't read is said with
    /// another program's words.
    fn said(&self, pen: &Pen, room: Room) -> String {
        let title = pen.title("Landed in the last day");
        if self.landed.is_empty() {
            let none = pen.voice("nothing landed in the last day");
            return layout::joined(vec![vec![title, none]]);
        }
        let gave: Vec<Vec<String>> = self
            .landed
            .iter()
            .rev()
            .filter_map(|one| {
                let words = one.gave.words()?;
                Some(vec![
                    one.change.clone(),
                    self.ago(one.at),
                    one.by.clone(),
                    words.to_owned(),
                ])
            })
            .collect();
        // One merged with no word of what it gave him is in no run, so
        // it is counted here, where he reads how the day's changes
        // split, and named last, under whose it was.
        let quiet: usize = self.unsaid.iter().map(|run| run.changes.len()).sum();
        let unsaid = match quiet {
            0 => String::new(),
            unsaid => format!(", {unsaid} that didn't say"),
        };
        let head = vec![
            title,
            format!(
                "{}, {} with something for you to see{unsaid}; at most {IN_A_ROW} pieces in \
                 a row may give you none",
                changes(self.landed.len()),
                gave.len()
            ),
        ];
        let seen = if quiet == self.landed.len() {
            vec![pen.voice("none of them said what it gave you")]
        } else if gave.is_empty() && quiet > 0 {
            vec![pen.voice("none of those that said gave you something to see")]
        } else if gave.is_empty() {
            vec![pen.voice("none of them gave you something to see")]
        } else {
            let columns = [
                ("Change", Align::Left),
                ("Ago", Align::Right),
                ("By", Align::Left),
                ("For you", Align::Left),
            ];
            layout::table_in(&columns, &gave, pen, room, &[2, 1])
        };
        let unread = lines(&self.short_of, room, |line| pen.role("warning", line));
        let under = lines(&self.under(), room, |line| pen.voice(line));
        let by_session = |rows: Vec<Vec<String>>, counted: &'static str, of: &'static str| {
            if rows.is_empty() {
                return Vec::new();
            }
            let columns = [
                ("Session", Align::Left),
                (counted, Align::Right),
                (of, Align::Left),
            ];
            layout::table_in(&columns, &rows, pen, room, &[])
        };
        let runs = self
            .runs
            .iter()
            .map(|run| {
                vec![
                    run.by.clone(),
                    run.pieces.len().to_string(),
                    run.named(self.now),
                ]
            })
            .collect();
        let unsaid = self
            .unsaid
            .iter()
            .map(|run| vec![run.by.clone(), run.changes.len().to_string(), run.named()])
            .collect();
        layout::joined(vec![
            head,
            unread,
            seen,
            by_session(runs, "In a row", "Pieces"),
            by_session(unsaid, "Didn't say", "Changes"),
            under,
        ])
    }
}

#[cfg(test)]
mod tests;
