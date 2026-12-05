//! What cells sense of Slack: each round slack-unreads asks the realm's
//! mycelium node which units of `slack` its cells want (`mycelium
//! receptors wants slack`), reads only those, and hands the node what
//! each holds now (`mycelium receptors found slack`), which tells each
//! cell what changed. So a session waiting on a thread is told when it
//! moves, and asks Slack nothing itself.
//!
//! A unit is `slack/WORKSPACE/channels/CHANNEL`, a channel by its id,
//! whose `latest` is the stamp of its newest message;
//! `slack/WORKSPACE/channels/CHANNEL/THREAD`, a thread by the stamp of
//! the message that opened it, with `latest`, its newest reply's stamp,
//! and `replies`, how many it has; or `slack/WORKSPACE/mentions/USER`,
//! what waits on the person signed in, by their id, with `latest`, the
//! newest waiting message's stamp, and `where`, the id of the
//! conversation it is in. WORKSPACE is the one word the machine gives
//! the workspace signed in to (`SLACK_SENSE_WORKSPACE`, home.nix); a
//! unit of any other, or of any other shape, is read by nothing here.
//!
//! Only a stamp, a count and ids leave: each is read from Slack's answer
//! by its own letters and dropped where it isn't of them, so no text, no
//! name and no title of anything in Slack is ever an argument, a line
//! handed to mycelium or a word in the journal, whose lines here hold
//! counts and mycelium's own reasons alone. A check plants a message and
//! fails where any of its words shows in what the daemon writes or says
//! (`tests/stand_in/sensing.rs`).
//!
//! Slack is asked once a unit read, and for no more than [`MOST_A_ROUND`]
//! of them a round, each round taking up where the last left off, so
//! however many units cells want, they cost Slack a dozen reads a minute.
//! What waits on the person is counted from what the round already read
//! and costs none. With nothing wanted, Slack is asked nothing. It only
//! ever reads: `conversations.history` and `conversations.replies`.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use sense_reader::run::{Ran, run};
use sense_reader::unit::Unit;
use serde_json::{Map, Value, json};

use crate::unreads::Said;
use crate::unreads::State;
use crate::{Account, Slack, refuses_the_sign_in};

/// The source, as its units open.
pub const SOURCE: &str = "slack";

/// The most units Slack is asked of in one round.
pub const MOST_A_ROUND: usize = 6;

/// How long the node has to say what its cells want, or to take what
/// was found: either is a word to its socket, answered in milliseconds,
/// so one that takes this long is hung, and the daemon's round goes on.
const PATIENCE: Duration = Duration::from_secs(10);

/// The most of mycelium's own reason that is said on, in bytes.
const MOST_SAID_ON: usize = 200;

/// The longest id Slack gives, as mycelium takes one.
const LONGEST_ID: usize = 32;

/// What one unit asks to be read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wanted {
    /// A channel's newest message.
    Channel { channel: String },
    /// A thread's replies, by the stamp of the message that opened it.
    Thread { channel: String, thread: String },
    /// What waits on the person signed in.
    Mentions { user: String },
}

/// What `unit` asks to be read in `workspace`, or none where it is of
/// another workspace or of no shape read here.
pub fn wanted(unit: &Unit, workspace: &str) -> Option<Wanted> {
    let mut parts = unit.as_str().split('/');
    if parts.next()? != SOURCE || parts.next()? != workspace {
        return None;
    }
    let (kind, first) = (parts.next()?, parts.next()?);
    let rest: Vec<&str> = parts.collect();
    match (kind, rest.as_slice()) {
        ("channels", []) if is_id(first) => Some(Wanted::Channel {
            channel: first.to_owned(),
        }),
        ("channels", [thread]) if is_id(first) && is_stamp(thread) => Some(Wanted::Thread {
            channel: first.to_owned(),
            thread: (*thread).to_owned(),
        }),
        ("mentions", []) if is_id(first) => Some(Wanted::Mentions {
            user: first.to_owned(),
        }),
        _ => None,
    }
}

/// Whether `word` is an id as Slack gives one and mycelium takes it: 1
/// to 32 capitals and digits.
pub fn is_id(word: &str) -> bool {
    (1..=LONGEST_ID).contains(&word.len())
        && word
            .bytes()
            .all(|each| each.is_ascii_uppercase() || each.is_ascii_digit())
}

/// Whether `word` is a stamp, as Slack numbers a message by when it was
/// said: digits, a dot and digits, no longer than an id.
pub fn is_stamp(word: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|each| each.is_ascii_digit());
    word.len() <= LONGEST_ID
        && word
            .split_once('.')
            .is_some_and(|(seconds, rest)| digits(seconds) && digits(rest))
}

/// What a channel's newest message holds, from Slack's answer to its
/// history, newest first: its stamp, or none where the channel holds
/// nothing or what Slack gave is no stamp.
pub fn newest(said: &Value) -> Option<Map<String, Value>> {
    let latest = said.pointer("/messages/0/ts")?.as_str()?;
    is_stamp(latest).then(|| fields([("latest", json!(latest))]))
}

/// What a thread holds, from Slack's answer to its replies, whose first
/// message is the one that opened it: how many replies, and the stamp
/// of the newest, the opening message's own while it has none.
pub fn thread(said: &Value) -> Option<Map<String, Value>> {
    let opened = said.pointer("/messages/0")?;
    let replies = opened
        .get("reply_count")
        .map_or(Some(0), Value::as_u64)
        .filter(|&replies| replies < 1_000_000_000)?;
    let latest = opened
        .get("latest_reply")
        .or_else(|| opened.get("ts"))?
        .as_str()?;
    is_stamp(latest).then(|| fields([("latest", json!(latest)), ("replies", json!(replies))]))
}

/// What waits on `user` in what a round read, the person signed in as
/// `me`: the newest waiting message's stamp and its conversation's id,
/// or none where nothing waits, the unit is somebody else's, or either
/// isn't of its letters.
pub fn waiting(said: &Said, user: &str, me: &str) -> Option<Map<String, Value>> {
    if user != me {
        return None;
    }
    let newest = said
        .messages
        .iter()
        .filter(|message| message.done.is_none())
        .max_by_key(|message| message.at)?;
    (is_stamp(&newest.ts) && is_id(&newest.channel)).then(|| {
        fields([
            ("latest", json!(newest.ts)),
            ("where", json!(newest.channel)),
        ])
    })
}

/// Fields by their names.
fn fields<const N: usize>(named: [(&str, Value); N]) -> Map<String, Value> {
    named
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// Why a unit's read gave nothing to hand on.
#[derive(Debug, PartialEq, Eq)]
enum Short {
    /// Slack answered that this unit can't be read with the sign-in, as
    /// a channel the person isn't in, or holds nothing: the next is read.
    Unread,
    /// Slack refused the sign-in, or asked to be left alone, or couldn't
    /// be reached: nothing more is asked this round.
    Stop,
}

impl Slack {
    /// What `wanted` holds now, asked of Slack.
    fn sensed(&self, account: &Account, wanted: &Wanted) -> Result<Map<String, Value>, Short> {
        let asked = match wanted {
            Wanted::Channel { channel } => self.ask(
                account,
                "conversations.history",
                &[("channel", channel), ("limit", "1")],
            ),
            Wanted::Thread { channel, thread } => self.ask(
                account,
                "conversations.replies",
                &[("channel", channel), ("ts", thread), ("limit", "1")],
            ),
            // What waits is counted from what the round already read.
            Wanted::Mentions { .. } => return Err(Short::Unread),
        };
        let said = asked.map_err(|_| Short::Stop)?;
        if said.get("ok").and_then(Value::as_bool) != Some(true) {
            let error = said.get("error").and_then(Value::as_str).unwrap_or("");
            return Err(if refuses_the_sign_in(error) || error == "ratelimited" {
                Short::Stop
            } else {
                Short::Unread
            });
        }
        let held = match wanted {
            Wanted::Channel { .. } => newest(&said),
            Wanted::Thread { .. } => thread(&said),
            Wanted::Mentions { .. } => None,
        };
        held.ok_or(Short::Unread)
    }
}

/// How a round of sensing went, in counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The units the node's cells want of Slack.
    pub wanted: usize,
    /// Those of them nothing here reads: of another workspace, or of no
    /// shape a unit of Slack has.
    pub unread: usize,
    /// The units Slack was asked of.
    pub asked: usize,
    /// The units handed to the node with what they hold.
    pub handed: usize,
}

/// Where cells' senses of Slack are asked and handed: mycelium, the
/// realm, and the word the machine gives the workspace signed in to.
#[derive(Debug)]
pub struct Sense {
    mycelium: PathBuf,
    realm: String,
    workspace: String,
    /// The unit Slack was asked of last, after which the next round
    /// takes up.
    after: Option<Unit>,
    /// What was last said of how the rounds go, so each change is said
    /// once and not every round it lasts.
    told: Option<String>,
}

impl Sense {
    /// The sense the machine declares, if it declares one whole: an
    /// absolute mycelium, a realm of its letters, and a workspace that
    /// can be a unit's part.
    pub fn named(
        program: Option<OsString>,
        realm: Option<OsString>,
        workspace: Option<OsString>,
    ) -> Option<Self> {
        let mycelium = PathBuf::from(program?);
        let realm = realm?.into_string().ok()?;
        let workspace = workspace?.into_string().ok()?;
        let lettered = |word: &str| {
            !word.is_empty()
                && !word.starts_with('-')
                && word
                    .bytes()
                    .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == b'-')
        };
        (mycelium.is_absolute() && lettered(&realm) && lettered(&workspace)).then_some(Self {
            mycelium,
            realm,
            workspace,
            after: None,
            told: None,
        })
    }

    /// The sense the service's environment declares, in `MYCELIUM`,
    /// `MYCELIUM_REALM` and `SLACK_SENSE_WORKSPACE`.
    pub fn from_env() -> Option<Self> {
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("SLACK_SENSE_WORKSPACE"),
        )
    }

    /// One round, after slack-unreads read `said`: asks the node what
    /// its cells want, reads it, and hands the node what was found.
    /// How it went is said to `notes` only as that changes. A node that
    /// can't be asked or won't take what was found costs the daemon's
    /// own round nothing but the wait.
    pub fn round(
        &mut self,
        slack: &Slack,
        account: &Account,
        said: &Said,
        notes: &mut dyn Write,
    ) -> Round {
        let mut round = Round::default();
        let units = match self.wants() {
            Ok(units) => units,
            Err(why) => {
                self.tell(
                    notes,
                    format!("<4>the node didn't say what its cells sense of Slack: {why}"),
                );
                return round;
            }
        };
        round.wanted = units.len();
        let read: Vec<(Unit, Wanted)> = units
            .into_iter()
            .filter_map(|unit| wanted(&unit, &self.workspace).map(|wanted| (unit, wanted)))
            .collect();
        round.unread = round.wanted - read.len();
        let mut lines = String::new();
        let mut hand = |unit: &Unit, fields: Map<String, Value>| {
            lines.push_str(&json!({"unit": unit.as_str(), "fields": fields}).to_string());
            lines.push('\n');
        };
        for (unit, wanted) in &read {
            if let Wanted::Mentions { user } = wanted
                && let Some(fields) = waiting(said, user, &account.user)
            {
                hand(unit, fields);
                round.handed += 1;
            }
        }
        for (unit, wanted) in self.due(&read) {
            round.asked += 1;
            self.after = Some(unit.clone());
            match slack.sensed(account, wanted) {
                Ok(fields) => {
                    hand(unit, fields);
                    round.handed += 1;
                }
                Err(Short::Unread) => {}
                Err(Short::Stop) => break,
            }
        }
        if !lines.is_empty()
            && let Err(why) = self.found(lines)
        {
            self.tell(
                notes,
                format!("<4>the node didn't take what its cells sense of Slack: {why}"),
            );
            return round;
        }
        let unread = match round.unread {
            0 => String::new(),
            unread => format!(", {unread} of them of no unit read here"),
        };
        self.tell(
            notes,
            format!(
                "<5>cells sense {} of Slack{unread}, read for the node as they change",
                counted(round.wanted)
            ),
        );
        round
    }

    /// The units Slack is asked of this round: those after the one
    /// asked last, by their order, then round again from the first, at
    /// most [`MOST_A_ROUND`], so each gets its turn however many there
    /// are. What waits on the person costs Slack nothing and isn't one.
    fn due<'a>(&self, read: &'a [(Unit, Wanted)]) -> Vec<(&'a Unit, &'a Wanted)> {
        let mut asked: Vec<(&Unit, &Wanted)> = read
            .iter()
            .filter(|(_, wanted)| !matches!(wanted, Wanted::Mentions { .. }))
            .map(|(unit, wanted)| (unit, wanted))
            .collect();
        asked.sort();
        asked.dedup();
        let from = self
            .after
            .as_ref()
            .map_or(0, |after| asked.partition_point(|(unit, _)| *unit <= after));
        asked.rotate_left(from);
        asked.truncate(MOST_A_ROUND);
        asked
    }

    /// What the node's cells want of Slack, or why it said nothing.
    fn wants(&self) -> Result<Vec<Unit>, String> {
        let ran = self.mycelium("wants", Vec::new())?;
        if !ended_well(&ran) {
            return Err(said_on(&ran));
        }
        String::from_utf8_lossy(&ran.said)
            .lines()
            .map(|line| {
                Unit::parse(line)
                    .filter(|unit| unit.source() == SOURCE)
                    .ok_or_else(|| "it named what is no unit of slack".to_owned())
            })
            .collect()
    }

    /// Hands the node `lines`, a unit each with what it holds.
    fn found(&self, lines: String) -> Result<(), String> {
        let ran = self.mycelium("found", lines.into_bytes())?;
        if ended_well(&ran) {
            Ok(())
        } else {
            Err(said_on(&ran))
        }
    }

    /// mycelium run for the realm's node to do `act` over Slack, by its
    /// path and never through a shell, `input` on its input.
    fn mycelium(&self, act: &str, input: Vec<u8>) -> Result<Ran, String> {
        let mut command = Command::new(&self.mycelium);
        command.args(["--realm", &self.realm, "receptors", act, SOURCE]);
        run(&mut command, input, PATIENCE, true)
            .map_err(|why| format!("{} couldn't be run: {why}", self.mycelium.display()))
    }

    /// Says `line` to `notes` unless it is what was said last.
    fn tell(&mut self, notes: &mut dyn Write, line: String) {
        if self.told.as_ref() == Some(&line) {
            return;
        }
        // A journal that can't be written loses the line, not the round.
        let _ = writeln!(notes, "{line}");
        self.told = Some(line);
    }
}

/// `count` units, in words.
fn counted(count: usize) -> String {
    match count {
        0 => "no unit".to_owned(),
        1 => "1 unit".to_owned(),
        count => format!("{count} units"),
    }
}

/// Whether a run of mycelium did all it was asked.
fn ended_well(ran: &Ran) -> bool {
    ran.code == Some(0) && !ran.stopped
}

/// How a run of mycelium that fell short ended and the first line of
/// its own reason, without its control characters and cut short. It is
/// mycelium's word of a unit, a stamp, a count or an id, which is all it
/// was ever handed.
fn said_on(ran: &Ran) -> String {
    let ended = match ran.code {
        _ if ran.stopped => "it was stopped at its time".to_owned(),
        Some(code) => format!("it ended {code}"),
        None => "a signal ended it".to_owned(),
    };
    let text = String::from_utf8_lossy(&ran.erred);
    let Some(line) = text.lines().map(str::trim).find(|line| !line.is_empty()) else {
        return ended;
    };
    let plain: String = line.chars().filter(|each| !each.is_control()).collect();
    let cut = plain
        .char_indices()
        .map(|(at, each)| at + each.len_utf8())
        .take_while(|&end| end <= MOST_SAID_ON)
        .last()
        .unwrap_or_default();
    format!("{ended}: {}", &plain[..cut])
}

/// Whether Slack can be asked for cells this round: only while it took
/// the sign-in and isn't asking to be left alone.
pub fn may_ask(slack: &Slack, said: &Said) -> bool {
    said.state == State::Ok && slack.quiet().is_none()
}

#[cfg(test)]
mod tests;
