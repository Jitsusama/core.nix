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
//! what waits on the person signed in, by their id, with `waiting`, how
//! many messages wait on them now, `latest`, the stamp of the newest
//! that has waited since the daemon started, which only ever rises, and
//! `where`, the id of the conversation that one is in. WORKSPACE is the
//! one word the machine gives the workspace signed in to
//! (`SLACK_SENSE_WORKSPACE`, home.nix); a unit of any other, of any
//! other shape, of what waits on somebody else or of a direct message,
//! whose id opens with `D`, is read by nothing here. Every reading is
//! made with the person's own sign-in, which no cell holds, so a unit a
//! machine opens is a reading it grants; a direct message's is never
//! granted.
//!
//! Only stamps, counts and ids leave: each is read from Slack's answer
//! by its own letters and dropped where it isn't of them, so no text, no
//! name and no title of anything in Slack is ever an argument, a line
//! handed to mycelium or a word in the journal, whose lines here hold
//! counts and mycelium's own words alone. A check plants a message and
//! fails where any of its words shows in what the daemon writes or says
//! (`tests/stand_in/sensing.rs`).
//!
//! Slack is asked once a unit read, and for no more than [`MOST_A_ROUND`]
//! of them a round, each round taking up where the last left off, so
//! however many units cells want, they cost Slack a dozen reads a minute.
//! A unit Slack won't read with the sign-in rests [`RESTS_UNREAD`] rounds
//! before it is asked again, so one that never will be costs a read
//! every ten minutes and takes no turn from the rest; and once Slack
//! stops a round, by refusing the sign-in, asking to be left alone or
//! not answering, nothing is asked for cells for [`RESTS_STOPPED`]
//! rounds. What waits on the person is counted from what the round
//! already read and costs none. With nothing wanted, Slack is asked
//! nothing. It only ever reads: `conversations.history` and
//! `conversations.replies`.
//!
//! The journal says how the rounds go, each change once: how many units
//! cells sense, how many of them nothing here reads and how many Slack
//! won't read with the sign-in; that Slack stopped a round, and that it
//! answers again; and the node's own reason where it didn't say what is
//! wanted or take what was found.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use sense_reader::run::{Ran, ended_well, run, said_on};
use sense_reader::unit::{self, Unit};
use serde_json::{Map, Value, json};

use crate::unreads::Said;
use crate::unreads::State;
use crate::{Account, Slack, refuses_the_sign_in};

/// The source, as its units open.
pub const SOURCE: &str = "slack";

/// The most units Slack is asked of in one round.
pub const MOST_A_ROUND: usize = 6;

/// The rounds a unit Slack wouldn't read is left unasked: ten minutes of
/// them, since what Slack refuses a sign-in it seldom grants a round on.
pub const RESTS_UNREAD: u32 = 20;

/// The rounds nothing is asked of Slack for cells once it stopped one:
/// five minutes of them, so a limit met reading for cells is met no
/// more often than that, and the daemon's own reads have Slack to
/// themselves meanwhile.
pub const RESTS_STOPPED: u32 = 10;

/// The rounds what waits on the person is held back while Slack has
/// been read only in part, just after a start, so its newest isn't told
/// message by message as they are loaded.
pub const HELD_ROUNDS: u32 = 6;

/// The rounds the node must take in a row before what it last refused
/// is forgotten, so a refusal that comes and goes with which units a
/// round held is said once and not at each turn.
const FORGETS_AFTER: u32 = 20;

/// How long the node has to say what its cells want, or to take what
/// was found: either is a word to its socket, answered in milliseconds,
/// so one that takes this long is hung, and the daemon's round goes on.
const PATIENCE: Duration = Duration::from_secs(10);

/// The longest id Slack gives, as mycelium takes one.
const LONGEST_ID: usize = 32;

/// The longest stamp mycelium takes.
const LONGEST_STAMP: usize = 30;

/// The longest word mycelium takes as a part a table of senses lists,
/// which the workspace's is.
const LONGEST_WORD: usize = 32;

/// What one unit asks to be read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wanted {
    /// A channel's newest message.
    Channel { channel: String },
    /// A thread's replies, by the stamp of the message that opened it.
    Thread { channel: String, thread: String },
    /// What waits on the person signed in.
    Mentions,
}

/// What `unit` asks to be read in `workspace` by the person signed in as
/// `me`, or none where it is of another workspace, of no shape read
/// here, of a direct message or of what waits on anybody else.
pub fn wanted(unit: &Unit, workspace: &str, me: &str) -> Option<Wanted> {
    let mut parts = unit.as_str().split('/');
    if parts.next()? != SOURCE || parts.next()? != workspace {
        return None;
    }
    let (kind, first) = (parts.next()?, parts.next()?);
    let rest: Vec<&str> = parts.collect();
    match (kind, rest.as_slice()) {
        ("channels", []) if is_channel(first) => Some(Wanted::Channel {
            channel: first.to_owned(),
        }),
        ("channels", [thread]) if is_channel(first) && is_stamp(thread) => Some(Wanted::Thread {
            channel: first.to_owned(),
            thread: (*thread).to_owned(),
        }),
        ("mentions", []) if is_id(first) && first == me => Some(Wanted::Mentions),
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

/// Whether `word` is the id of a conversation read for a cell: an id
/// that is no direct message's, which Slack opens with `D`.
pub fn is_channel(word: &str) -> bool {
    is_id(word) && !word.starts_with('D')
}

/// Whether `word` is a stamp, as Slack numbers a message by when it was
/// said: digits, a dot and digits, no longer than mycelium takes one.
pub fn is_stamp(word: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|each| each.is_ascii_digit());
    word.len() <= LONGEST_STAMP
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
/// of the newest, the opening message's own while it has none. A stamp
/// that names a reply is answered with that reply alone, which says it
/// is of a thread another message opened: that is no thread, and holds
/// nothing, rather than one nobody answered.
pub fn thread(said: &Value) -> Option<Map<String, Value>> {
    let opened = said.pointer("/messages/0")?;
    let stamp = opened.get("ts").and_then(Value::as_str)?;
    if opened
        .get("thread_ts")
        .is_some_and(|of| of.as_str() != Some(stamp))
    {
        return None;
    }
    let replies = opened
        .get("reply_count")
        .map_or(Some(0), Value::as_u64)
        .filter(|&replies| replies < 1_000_000_000)?;
    let latest = opened
        .get("latest_reply")
        .map_or(Some(stamp), Value::as_str)?;
    is_stamp(latest).then(|| fields([("latest", json!(latest)), ("replies", json!(replies))]))
}

/// What has waited on the person since the daemon started, as far as a
/// cell is told of it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Waits {
    /// The newest message seen waiting: when it was said, its stamp and
    /// its conversation's id. Never an older one than was held before.
    newest: Option<(u64, String, String)>,
    /// The rounds held back so far for Slack being read only in part.
    held: u32,
    /// Whether a round has been handed on, after which none is held.
    handed: bool,
}

impl Waits {
    /// What waits on the person in what a round read: how many messages
    /// wait now, and the newest that has waited, by its stamp and its
    /// conversation's id. A message whose stamp or conversation isn't of
    /// its letters is passed over, never hiding a sound one beneath it.
    /// None while Slack has been read only in part since the start, for
    /// [`HELD_ROUNDS`] at most.
    ///
    /// `latest` and `where` only move to a newer message: reading the
    /// newest in Slack lowers `waiting` and leaves them, so a cell told
    /// they moved is told of something said, not of something read. A
    /// round that reads none waiting says `waiting` 0, so the wait
    /// ending is told too.
    pub fn fields(&mut self, said: &Said) -> Option<Map<String, Value>> {
        if !said.whole && !self.handed && self.held < HELD_ROUNDS {
            self.held += 1;
            return None;
        }
        self.handed = true;
        let waiting = || {
            said.messages.iter().filter(|message| {
                message.done.is_none() && is_stamp(&message.ts) && is_id(&message.channel)
            })
        };
        if let Some(newest) = waiting().max_by_key(|message| message.at)
            && self
                .newest
                .as_ref()
                .is_none_or(|(at, _, _)| *at < newest.at)
        {
            self.newest = Some((newest.at, newest.ts.clone(), newest.channel.clone()));
        }
        let mut held = fields([("waiting", json!(waiting().count()))]);
        if let Some((_, stamp, channel)) = &self.newest {
            held.insert("latest".to_owned(), json!(stamp));
            held.insert("where".to_owned(), json!(channel));
        }
        Some(held)
    }
}

/// Fields by their names.
fn fields<const N: usize>(named: [(&str, Value); N]) -> Map<String, Value> {
    named
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// Why a unit's read gave nothing to hand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Short {
    /// Slack answered that this unit can't be read with the sign-in, as
    /// a channel the person isn't in, or holds nothing: the next is read.
    Unread,
    /// Slack refused the sign-in, or asked to be left alone, or couldn't
    /// be reached: nothing more is asked this round.
    Stop,
}

impl Slack {
    /// What `wanted` holds now, asked of Slack. Why Slack gave nothing
    /// is kept as one of two kinds and its own word for it dropped, so
    /// no word of Slack's reaches a journal from here.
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
            Wanted::Mentions => return Err(Short::Unread),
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
            Wanted::Mentions => None,
        };
        held.ok_or(Short::Unread)
    }
}

/// How the rounds of sensing stand, in counts that hold from one round
/// to the next whichever units a round asked of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The units the node's cells want of Slack.
    pub wanted: usize,
    /// Those of them nothing here reads: of another workspace, of no
    /// shape a unit of Slack has, of a direct message, or of what waits
    /// on somebody else.
    pub unread: usize,
    /// Those of them Slack wouldn't read with the sign-in when last
    /// asked, or that held nothing.
    pub refused: usize,
}

impl Round {
    /// The rounds in a line for the journal: counts alone.
    pub fn line(&self) -> String {
        if self.wanted == 0 {
            return "<5>cells sense no unit of Slack, so it is asked nothing for them".to_owned();
        }
        let short: Vec<String> = [
            (self.unread, "of no unit read here"),
            (self.refused, "Slack wouldn't read with this sign-in"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{count} {what}"))
        .collect();
        let wanted = match self.wanted {
            1 => "1 unit".to_owned(),
            wanted => format!("{wanted} units"),
        };
        if short.is_empty() {
            format!("<5>cells sense {wanted} of Slack, read for the node as they change")
        } else {
            format!(
                "<5>cells sense {wanted} of Slack: {}, the rest read for the node as they change",
                short.join(", ")
            )
        }
    }
}

/// What was last said of the node, the round's counts and Slack's
/// stops, each in a slot of its own, so a change in one is said once
/// and never unsays another.
#[derive(Debug, Default)]
struct Told {
    /// The node's last refusal, and the rounds it has taken in a row
    /// since.
    node: Option<(String, u32)>,
    /// The last line of counts.
    round: Option<String>,
    /// Whether Slack stopped a round with none answered since.
    stopped: bool,
    /// Whether the sign-in was last of another workspace than named.
    foreign: bool,
}

/// Where cells' senses of Slack are asked and handed: mycelium, the
/// realm, and the word the machine gives the workspace signed in to.
#[derive(Debug)]
pub struct Sense {
    mycelium: PathBuf,
    realm: String,
    workspace: String,
    /// The workspace's own id in Slack, where the machine names it: a
    /// sign-in of any other reads nothing for cells.
    team: Option<String>,
    /// The unit Slack last answered of, after which the next round
    /// takes up.
    after: Option<Unit>,
    /// Each unit Slack wouldn't read, and the rounds it rests yet.
    refused: BTreeMap<Unit, u32>,
    /// The rounds yet in which Slack is asked nothing, after a stop.
    resting: u32,
    /// What waits on the person, as cells are told of it.
    waits: Waits,
    told: Told,
}

impl Sense {
    /// The sense the machine declares, if it declares one whole: an
    /// absolute mycelium, a realm of its letters, a workspace that can
    /// be a unit's part and a word of a table of senses and, where it
    /// names the workspace's id, an id.
    pub fn named(
        program: Option<OsString>,
        realm: Option<OsString>,
        workspace: Option<OsString>,
        team: Option<OsString>,
    ) -> Option<Self> {
        let mycelium = PathBuf::from(program?);
        let realm = realm?.into_string().ok()?;
        let workspace = workspace?.into_string().ok()?;
        let team = match team {
            Some(team) => Some(team.into_string().ok().filter(|team| is_id(team))?),
            None => None,
        };
        let lettered = |word: &str, first: fn(&u8) -> bool| {
            word.as_bytes().first().is_some_and(first)
                && word
                    .bytes()
                    .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == b'-')
        };
        let sound = mycelium.is_absolute()
            && lettered(&realm, |first| *first != b'-')
            && lettered(&workspace, u8::is_ascii_lowercase)
            && workspace.len() <= LONGEST_WORD;
        sound.then_some(Self {
            mycelium,
            realm,
            workspace,
            team,
            after: None,
            refused: BTreeMap::new(),
            resting: 0,
            waits: Waits::default(),
            told: Told::default(),
        })
    }

    /// The sense the service's environment declares, in `MYCELIUM`,
    /// `MYCELIUM_REALM`, `SLACK_SENSE_WORKSPACE` and, where the machine
    /// names the workspace's id, `SLACK_SENSE_TEAM`.
    pub fn from_env() -> Option<Self> {
        Self::named(
            std::env::var_os("MYCELIUM"),
            std::env::var_os("MYCELIUM_REALM"),
            std::env::var_os("SLACK_SENSE_WORKSPACE"),
            std::env::var_os("SLACK_SENSE_TEAM"),
        )
    }

    /// One round, after slack-unreads read `said`: asks the node what
    /// its cells want, reads it, and hands the node what was found.
    /// How it went is said to `notes` only as that changes. A node that
    /// can't be asked or won't take what was found costs the daemon's
    /// own round nothing but the wait.
    pub fn round(&mut self, slack: &Slack, account: &Account, said: &Said, notes: &mut dyn Write) {
        if !self.signed_in_here(account, notes) {
            return;
        }
        let units = match self.wants() {
            Ok(units) => units,
            Err(why) => {
                let line = format!("<4>the node didn't say what its cells sense of Slack: {why}");
                self.refused_by_the_node(notes, line);
                return;
            }
        };
        let read: Vec<(Unit, Wanted)> = units
            .iter()
            .filter_map(|unit| {
                wanted(unit, &self.workspace, &account.user).map(|wanted| (unit.clone(), wanted))
            })
            .collect();
        let mut lines = String::new();
        let mut hand = |unit: &Unit, fields: Map<String, Value>| {
            lines.push_str(&json!({"unit": unit.as_str(), "fields": fields}).to_string());
            lines.push('\n');
        };
        if let Some((unit, _)) = read.iter().find(|(_, wanted)| *wanted == Wanted::Mentions)
            && let Some(fields) = self.waits.fields(said)
        {
            hand(unit, fields);
        }
        for (unit, wanted) in self.due(&read) {
            let answer = slack.sensed(account, &wanted);
            let goes_on = self.answered(&unit, answer.as_ref().err().copied(), notes);
            if let Ok(fields) = answer {
                hand(&unit, fields);
            }
            if !goes_on {
                break;
            }
        }
        if !lines.is_empty()
            && let Err(why) = self.found(lines)
        {
            let line = format!("<4>the node didn't take what its cells sense of Slack: {why}");
            self.refused_by_the_node(notes, line);
            return;
        }
        self.taken_by_the_node(notes);
        let round = Round {
            wanted: units.len(),
            unread: units.len() - read.len(),
            refused: self.refused.len(),
        };
        let line = round.line();
        if self.told.round.as_ref() != Some(&line) {
            say(notes, &line);
            self.told.round = Some(line);
        }
    }

    /// Whether the sign-in is of the workspace the machine names, where
    /// it names one by its id, said once each way it turns. A sign-in of
    /// another reads nothing for cells: its ids would be read as this
    /// workspace's units.
    fn signed_in_here(&mut self, account: &Account, notes: &mut dyn Write) -> bool {
        let foreign = self.team.as_ref().is_some_and(|team| *team != account.team);
        if foreign != self.told.foreign {
            say(
                notes,
                if foreign {
                    "<4>the sign-in is of another workspace than the one the machine names, so \
                     nothing of Slack is read for cells"
                } else {
                    "<5>the sign-in is of the workspace the machine names again"
                },
            );
            self.told.foreign = foreign;
        }
        !foreign
    }

    /// The units Slack is asked of this round: none while it rests after
    /// a stop; otherwise those after the one answered last, by their
    /// order, then round again from the first, at most [`MOST_A_ROUND`],
    /// so each gets its turn however many there are. What waits on the
    /// person costs Slack nothing and isn't one, and a unit Slack
    /// wouldn't read rests its rounds out first. Each round that asks
    /// counts one off every such rest, and a unit no longer wanted is
    /// forgotten.
    fn due(&mut self, read: &[(Unit, Wanted)]) -> Vec<(Unit, Wanted)> {
        self.refused
            .retain(|unit, _| read.iter().any(|(wanted, _)| wanted == unit));
        if self.resting > 0 {
            self.resting -= 1;
            return Vec::new();
        }
        let mut asked: Vec<(Unit, Wanted)> = read
            .iter()
            .filter(|(unit, wanted)| {
                *wanted != Wanted::Mentions
                    && self.refused.get(unit).is_none_or(|rests| *rests == 0)
            })
            .cloned()
            .collect();
        for rests in self.refused.values_mut() {
            *rests = rests.saturating_sub(1);
        }
        asked.sort();
        asked.dedup();
        let from = self
            .after
            .as_ref()
            .map_or(0, |after| asked.partition_point(|(unit, _)| unit <= after));
        asked.rotate_left(from);
        asked.truncate(MOST_A_ROUND);
        asked
    }

    /// Takes how Slack answered of `unit`, `short` saying why it gave
    /// nothing, and answers whether the round goes on. A unit answered,
    /// read or not, has had its turn; one Slack wouldn't read rests; and
    /// a stop leaves the unit its turn, first in the round that next
    /// asks, and rests the asking, said once until Slack answers again.
    fn answered(&mut self, unit: &Unit, short: Option<Short>, notes: &mut dyn Write) -> bool {
        if short == Some(Short::Stop) {
            self.resting = RESTS_STOPPED;
            if !self.told.stopped {
                say(
                    notes,
                    &format!(
                        "<4>Slack stopped a round of reading for cells: it refused the \
                         sign-in, asked to be left alone or didn't answer. It is asked \
                         nothing for them for {RESTS_STOPPED} rounds, and this is said once \
                         until it answers"
                    ),
                );
                self.told.stopped = true;
            }
            return false;
        }
        self.after = Some(unit.clone());
        if short == Some(Short::Unread) {
            self.refused.insert(unit.clone(), RESTS_UNREAD);
        } else {
            self.refused.remove(unit);
        }
        if self.told.stopped {
            say(notes, "<5>Slack answers for cells again");
            self.told.stopped = false;
        }
        true
    }

    /// Says the node's refusal, `line`, unless it is the one said last.
    fn refused_by_the_node(&mut self, notes: &mut dyn Write, line: String) {
        if self.told.node.as_ref().map(|(said, _)| said) != Some(&line) {
            say(notes, &line);
        }
        self.told.node = Some((line, 0));
    }

    /// Takes that the node did all a round asked of it: once it has for
    /// [`FORGETS_AFTER`] rounds in a row, what it last refused is said
    /// over and forgotten, so the next refusal is news.
    fn taken_by_the_node(&mut self, notes: &mut dyn Write) {
        let Some((_, taken)) = &mut self.told.node else {
            return;
        };
        *taken += 1;
        if *taken >= FORGETS_AFTER {
            say(
                notes,
                "<5>the node says what its cells sense of Slack and takes what is found again",
            );
            self.told.node = None;
        }
    }

    /// What the node's cells want of Slack, or why it said nothing.
    fn wants(&self) -> Result<Vec<Unit>, String> {
        let ran = self.mycelium("wants", Vec::new())?;
        if !ended_well(&ran) {
            return Err(said_on(&ran));
        }
        unit::wanted(&ran.said, SOURCE)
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
    /// path and never through a shell, `input` on its input. What it
    /// says back is of units, stamps, counts and ids, which is all it
    /// was ever handed.
    fn mycelium(&self, act: &str, input: Vec<u8>) -> Result<Ran, String> {
        let mut command = Command::new(&self.mycelium);
        command.args(["--realm", &self.realm, "receptors", act, SOURCE]);
        run(&mut command, input, PATIENCE, true)
            .map_err(|why| format!("{} couldn't be run: {why}", self.mycelium.display()))
    }
}

/// Says `line` to `notes`.
fn say(notes: &mut dyn Write, line: &str) {
    // A journal that can't be written loses the line, not the round.
    let _ = writeln!(notes, "{line}");
}

/// Whether Slack can be asked for cells this round: only while it took
/// the sign-in and isn't asking to be left alone.
pub fn may_ask(slack: &Slack, said: &Said) -> bool {
    said.state == State::Ok && slack.quiet().is_none()
}

#[cfg(test)]
mod tests;
