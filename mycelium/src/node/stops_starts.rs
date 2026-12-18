//! A node's look at what it would stop or start among the machines
//! that cost money, by demand, and nothing more: it asks no machine
//! and no provider anything. It is a dry run of the node that will
//! stop and start them, so a day of its kept lines says which node
//! would have acted and on what, before any does.
//!
//! A node looks only while the folder it is given holds the word
//! `dry`, read whole at each look ([`word`]): no folder, no word or
//! any other word is off, and taking the word away ends its looks at
//! the next one with no restart. The word is taken only from a file
//! this node's user or root owns and no other may write, in a folder
//! held to the same, each opened past no link, which keeps out
//! another account and not a session of this one: nothing in this
//! build acts on the word, and the word that arms a node is not to
//! be one more word of this file.
//!
//! While it looks it says in its machine's record when it last did
//! and whether root armed it
//! ([`facts::StopsAndStarts`], through [`Slot`]), judges whether it
//! is the node to act among those that say the same
//! ([`facts::acts`]), reads the realm's balance as a follower does,
//! or once armed past the machines it may never stop ([`passes`]),
//! and holds the pack's verdict over its own looks
//! ([`Watch`]), and keeps a line in that folder of what it
//! would do ([`Line`]). It judges one record of each name, and only
//! one a link spoke of since this node began ([`judged`]): a record
//! outlives its node, and a session may write one. And it is the
//! one to act on nothing until it has looked for [`HEARD_WITHIN`]
//! ([`Line::listening`]): a node just started has met no machine a
//! link hasn't spoken of yet, and would else judge itself alone at
//! every restart.
//!
//! It stands back, the one to act on nothing, at each look where
//! another machine that says the word is unknown still. Each such
//! look is said in the node's log with the machines that were
//! unknown at it, at most one line each [`STOOD_BACK_SAID_EVERY`]
//! whatever the machines, so a machine whose record comes and goes
//! writes no line a look.
//!
//! A node that looks acts only where root armed it, by a file that
//! lies outside its state folder and names the machines it may stop
//! ([`armed`]): then a look whose line says to stop one of those
//! begins an asking of it ([`acts`]), whose end is a line of its
//! own beside the looks'. One that says to empty one of those has
//! the node cordon it, and empty it once it says no heavy run in
//! hand ([`cordons`]); the machines it cordons are said in its
//! machine's record beside when it looked, for every node that
//! hears it to turn new work from them too. Emptyings are judged
//! apart from stops and starts ([`ToEmpty`]), and a machine
//! takes one emptier's word ([`emptied_by`]). How long a start or a
//! stop it asked took is a line of the node's timings ([`timed`]).
//! A machine whose link is let in is filled, by a program a third
//! file of root's names ([`fills`]): the machines the node may
//! stop, the makes of its book, and those a fourth file names to
//! be filled and nothing else ([`fills_too`]).
//! Each look's line of such a node says, for every machine the
//! file names, the one thing that kept the look from stopping it
//! ([`whys`]), and of one that reads stopped, or that the node
//! keeps as having left its records, the one thing that holds its
//! start ([`unstarted`], [`left_unstarted`]). A machine it starts
//! beside its book it has dialled at once ([`dials`]).
//!
//! A node that looks asks for its own machine to be stopped where
//! root armed it for that by another file, its look would stop its
//! own machine and nothing is on it ([`stops_itself`]): it lays one
//! request for root to read and powers nothing off, and says of
//! itself still that it only looks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use jiff::Timestamp;
use rustix::fs::{Mode, OFlags};
use serde::Serialize;
use tokio::time::Instant;

use super::Shared;
use super::demand::names_a_machine;
use crate::balance::{Reading, Verdict, Watch, Would};
use crate::facts::{self, HEARD_WITHIN, Looks, StopsAndStarts};
use crate::link::discovery::{self, Untaken};
use crate::store::Store;

mod acts;
mod armed;
mod believes;
mod borne;
pub use borne::read_borne;
mod carried_unwhole;
mod cordons;
mod dials;
pub use dials::followed;
mod emptied_by;
mod empties;
mod fills;
mod fills_too;
mod left;
mod left_unstarted;
mod listed_by;
mod listing;
mod needs;
mod passes;
mod starts;
mod stops_itself;
mod timed;
mod unstarted;
mod whys;

/// How often a node that looks does: as often as a follower reads
/// the realm, so the verdict it holds counts the minutes a
/// follower's does.
pub(super) const LOOKS_EVERY: Duration = Duration::from_secs(60);

/// The least time between two lines of the log that say the node
/// stood back, whatever machines were unknown.
const STOOD_BACK_SAID_EVERY: Duration = Duration::from_secs(600);

/// How many machines a kept line, and a line of the log that says
/// the node stood back, name at most; the rest are counted.
const NAMED_AT_MOST: usize = 8;

/// The file of the folder that holds the word.
const WORD_FILE: &str = "word";

/// The word that has a node look and act on nothing.
const DRY: &str = "dry";

/// How many bytes of the word's file are read at most.
const WORD_HOLDS: u64 = 16;

/// How many bytes a day's file of kept lines holds at most: a line a
/// minute of a node armed for forty machines, an entry for each on
/// it at its longest, is under two thirds of it, and a line past
/// it is let go.
const DAY_HOLDS: u64 = 16 << 20;

/// When this node last looked, where it looks, whether root armed
/// it and the machines it cordons, for its measure to say in its
/// machine's record: none while the word is off.
#[derive(Debug, Default, Clone)]
pub(super) struct Slot(Arc<Mutex<Laid>>);

/// What a [`Slot`] holds of its node.
#[derive(Debug, Default)]
struct Laid {
    /// When it last looked: none while the word is off.
    looked: Option<Timestamp>,
    /// Whether root armed it.
    armed: bool,
    /// The machines it cordons.
    cordons: Vec<String>,
    /// The machines it asks to empty or is emptying, where a file
    /// of root's has it empty machines.
    empties: Option<Vec<String>>,
    /// The node its own machine takes as the one that empties it.
    taken: emptied_by::Taken,
    /// How many sessions its machine carried it last counted unwhole.
    unwhole: carried_unwhole::Counted,
}

impl Slot {
    /// What the machine's record says of it now.
    pub(super) fn said(&self) -> Option<StopsAndStarts> {
        let laid = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (laid.looked).map(|looked| {
            let said = StopsAndStarts::cordoning(looked, laid.cordons.clone());
            StopsAndStarts {
                armed: Some(laid.armed),
                ..said.emptying(laid.empties.clone())
            }
        })
    }

    /// Lays when it `looked`, or that it looks no more.
    fn lay(&self, looked: Option<Timestamp>) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).looked = looked;
    }

    /// Lays whether root `armed` it, as a look acts by root's file
    /// or acts no more: until a look does either, it only looks.
    fn arm(&self, armed: bool) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).armed = armed;
    }

    /// Lays the machines it cordons now, `cordons`, which its record
    /// says only while it looks.
    fn cordon(&self, cordons: Vec<String>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .cordons = cordons;
    }

    /// Lays the machines it asks to empty or is emptying now, none
    /// said where no file of root's has it empty machines.
    fn empty(&self, empties: Option<Vec<String>>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .empties = empties;
    }
}

/// What a folder's word says at a look.
#[derive(Debug, PartialEq, Eq)]
enum Word {
    /// [`DRY`], whole: the node looks.
    Dry,
    /// No file: off.
    None,
    /// A file that isn't taken as the word, and why: off.
    Untaken(String),
    /// A file that couldn't be read at this look, and why, which may
    /// be this process's own fault and none of the file's: the look
    /// is missed, and nothing the node holds over its looks is let
    /// go.
    Unread(String),
}

/// What `folder`'s word says: [`DRY`] alone, or followed by one
/// line's end, has a node look. A file another user owns, or that
/// its group or anyone may write, is not taken, nor is one in a
/// folder so owned or so written, nor one a link stands for.
fn word(folder: &Path) -> Word {
    match word_of(folder, rustix::process::getuid().as_raw()) {
        Ok(word) if word.strip_suffix('\n').unwrap_or(&word) == DRY => Word::Dry,
        Ok(_) => Word::Untaken(format!("it reads another word than {DRY}")),
        Err(Untaken::Unread(error)) => match error.kind() {
            io::ErrorKind::NotFound => Word::None,
            io::ErrorKind::InvalidData | io::ErrorKind::PermissionDenied => {
                Word::Untaken(error.to_string())
            }
            _ => Word::Unread(error.to_string()),
        },
        Err(refused) => Word::Untaken(refused.to_string()),
    }
}

/// The text of `folder`'s word as the user `me` takes it: the
/// folder opened as a folder and its file opened within it, each
/// past no link, and each judged as it was opened, so neither can
/// be put in the other's place between the judging and the read. A
/// folder is held to what its file is: this user's or root's, and
/// written by no other.
fn word_of(folder: &Path, me: u32) -> Result<String, Untaken> {
    use std::io::Read as _;
    use std::os::unix::fs::MetadataExt as _;
    let refused = |why| Untaken::Unread(io::Error::new(io::ErrorKind::PermissionDenied, why));
    let unread = |error: rustix::io::Errno| match error {
        rustix::io::Errno::LOOP | rustix::io::Errno::NOTDIR => {
            refused("a link, or what is no folder, stands where it or its folder goes")
        }
        error => Untaken::Unread(error.into()),
    };
    let past_no_link = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let within = rustix::fs::open(folder, past_no_link | OFlags::DIRECTORY, Mode::empty())
        .map_err(unread)?;
    let held = rustix::fs::fstat(&within).map_err(unread)?;
    if ![0, me].contains(&held.st_uid) {
        return Err(refused("another user owns its folder"));
    }
    if held.st_mode & 0o022 != 0 {
        return Err(refused("its group or anyone may write its folder"));
    }
    let flags = past_no_link | OFlags::NONBLOCK | OFlags::NOCTTY;
    let opened = rustix::fs::openat(&within, WORD_FILE, flags, Mode::empty()).map_err(unread)?;
    let opened = fs::File::from(opened);
    let about = opened.metadata().map_err(Untaken::Unread)?;
    discovery::judged(about.is_file(), about.uid(), about.mode(), me)?;
    let mut said = Vec::new();
    (opened.take(WORD_HOLDS.saturating_add(1)))
        .read_to_end(&mut said)
        .map_err(Untaken::Unread)?;
    if said.len() as u64 > WORD_HOLDS {
        return Err(Untaken::TooLong(WORD_HOLDS));
    }
    String::from_utf8(said)
        .map_err(|error| Untaken::Unread(io::Error::new(io::ErrorKind::InvalidData, error)))
}

/// What one look found, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Line {
    /// When it looked.
    at: String,
    /// The machine whose node looked, so the lines of several read
    /// together still say whose each is.
    machine: String,
    /// The word it looked by: [`DRY`], so nothing was asked, or
    /// [`armed::ARMED`] where root armed the node.
    word: &'static str,
    /// Whether this node was the one to act ([`facts::acts`]), which
    /// it never is while [`Line::listening`].
    acts: bool,
    /// Whether it began to look less than [`HEARD_WITHIN`] ago, and
    /// so is the one to act on nothing whatever it has seen: a link
    /// may not have spoken yet of a machine that looks.
    #[serde(skip_serializing_if = "is_none")]
    listening: bool,
    /// The machine it stood down to: the first by name that it
    /// hears looking and that is before its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    yields_to: Option<String>,
    /// What it read of who empties machines.
    #[serde(flatten)]
    to_empty: ToEmpty,
    /// The machines that kept it from acting, unknown still:
    /// [`NAMED_AT_MOST`] of them at the most.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unknown: Vec<String>,
    /// How many more were unknown than `unknown` names.
    #[serde(skip_serializing_if = "is_none")]
    unknown_more: usize,
    /// What its watch would do by the pack's verdict it holds, were
    /// it the one to act and were the word more than [`DRY`].
    #[serde(skip_serializing_if = "Option::is_none")]
    would: Option<Would>,
    /// Whether its watch holds one more, or that the machines stay
    /// as they are: the verdict has turned from one fewer, and a
    /// machine cordoned takes work as any again ([`cordons`]). Read
    /// by the node's own acts and kept in no line.
    #[serde(skip)]
    turned: bool,
    /// The machines its reading says are kept by their own word:
    /// none of them is one to empty or to stop, so a cordon on one
    /// comes off ([`cordons`]). Read by the node's own acts and
    /// kept in no line.
    #[serde(skip)]
    stays: Vec<String>,
}

/// What one look read of who empties machines, which is judged
/// apart from who stops and starts them
/// ([`facts::JudgedToEmpty`]), as its kept line says it.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub(super) struct ToEmpty {
    /// Whether this node was the one to empty machines.
    #[serde(skip_serializing_if = "is_none")]
    empties: bool,
    /// The machine it stood down to for emptyings.
    #[serde(rename = "yields_emptying_to", skip_serializing_if = "Option::is_none")]
    yields_to: Option<String>,
}

/// Whether `count` is none of its kind, which a kept line leaves
/// out.
fn is_none<Count: Default + PartialEq>(count: &Count) -> bool {
    *count == Count::default()
}

/// The records of `machines` a look judges: one of each name that
/// could be a machine's, the first as they are given, and only one
/// a link spoke of since this node began. Two records under one
/// name would be met anew at each look, and one unheard is whatever
/// was last written under its name. The node's own is never heard,
/// so a look takes it in beside these for what it says of arming
/// alone: its own name is read past in who acts.
fn judged(machines: &[facts::Machine]) -> Vec<facts::Machine> {
    let mut names = BTreeSet::new();
    (machines.iter())
        .filter(|one| names_a_machine(&one.name) && names.insert(one.name.as_str()))
        .filter(|one| one.heard.is_this_run())
        .cloned()
        .collect()
}

/// What a node that looks keeps from look to look, in memory alone:
/// a node that starts again, or whose word was off, begins anew.
#[derive(Debug, Default)]
pub(super) struct Looking {
    looks: Looks,
    watch: Watch,
    stood: StoodBack,
    went: stops_itself::Went,
}

impl Looking {
    /// One look by the node on `own`, at `now`: takes in `machines`
    /// as its store holds them, each said heard this run or not, and
    /// `reading`, the realm's balance read of them, answering the
    /// line to keep and what its log is told of standing back, if
    /// anything.
    pub(super) fn look(
        &mut self,
        own: &str,
        machines: &[facts::Machine],
        mut reading: Reading,
        now: Instant,
    ) -> (Line, Option<String>) {
        let mut judged = judged(machines);
        // Its own record is one no link speaks of, and says whether
        // this node is armed itself.
        if !judged.iter().any(|one| one.name == own) {
            judged.extend(machines.iter().find(|one| one.name == own).cloned());
        }
        self.looks.see(&judged, now);
        self.went.see(own, &judged, now);
        let read = self.looks.judged(own, now);
        let to_empty = self.looks.judged_to_empty(own, now);
        let mut unknown = read.unknown;
        let said = self.stood.say(&unknown, now);
        let unknown_more = unknown.len().saturating_sub(NAMED_AT_MOST);
        unknown.truncate(NAMED_AT_MOST);
        self.watch.hold(&mut reading);
        let held = reading.pack.as_ref().and_then(|pack| pack.held.as_ref());
        let turned = matches!(
            held.and_then(|held| held.verdict),
            Some(Verdict::OneMore | Verdict::AsIs)
        );
        let stays = reading.pack.as_deref().map(|pack| pack.kept.clone());
        let stays = stays.unwrap_or_default();
        let line = Line {
            at: reading.at,
            machine: own.to_owned(),
            word: DRY,
            acts: read.acts,
            listening: read.listens,
            yields_to: read.yields_to,
            to_empty: ToEmpty {
                empties: to_empty.empties,
                yields_to: to_empty.yields_to,
            },
            unknown,
            unknown_more,
            would: reading.pack.and_then(|pack| pack.would),
            turned,
            stays,
        };
        (line, said)
    }
}

/// The looks a node stood back at that its log hasn't been told of
/// yet, and when it was last told.
#[derive(Debug, Default)]
struct StoodBack {
    /// How many looks each machine was unknown at since the last
    /// line, by its name.
    unsaid: BTreeMap<String, u32>,
    /// How many looks it stood back at since the last line.
    looks: u32,
    /// When the last line was said.
    said: Option<Instant>,
}

impl StoodBack {
    /// Counts a look at `now` where `unknown` kept the node from
    /// acting, if any did, answering the line to say where there
    /// are looks unsaid and the last line is
    /// [`STOOD_BACK_SAID_EVERY`] old or none was said.
    fn say(&mut self, unknown: &[String], now: Instant) -> Option<String> {
        if !unknown.is_empty() {
            self.looks = self.looks.saturating_add(1);
        }
        for name in unknown {
            let looks = self.unsaid.entry(name.clone()).or_default();
            *looks = looks.saturating_add(1);
        }
        let lately = |said: Instant| now.saturating_duration_since(said) < STOOD_BACK_SAID_EVERY;
        if self.looks == 0 || self.said.is_some_and(lately) {
            return None;
        }
        self.said = Some(now);
        let looks = std::mem::take(&mut self.looks);
        let unsaid = std::mem::take(&mut self.unsaid);
        let more = unsaid.len().saturating_sub(NAMED_AT_MOST);
        let mut named: Vec<String> = (unsaid.iter().take(NAMED_AT_MOST))
            .map(|(name, looks)| format!("{name} at {looks}"))
            .collect();
        if more > 0 {
            named.push(format!("{more} more"));
        }
        Some(format!(
            "stood back from stopping and starting machines at {looks} of its looks since \
             it last said so: it had met, and not yet seen change, the word of {}, and is \
             the one to act on nothing while any is so, {} s from meeting it at the most",
            named.join(", "),
            HEARD_WITHIN.as_secs()
        ))
    }
}

/// Keeps `line` in `folder` as a line of its day's file,
/// `<day>.jsonl`, appended in one write, answering false where the
/// day's file would hold more than [`DAY_HOLDS`] with it and the
/// line is let go. A line after one a write cut short begins a line
/// of its own. A day's file as it is made lets go of the days a
/// fortnight before it, so a day that can't be made lets go of
/// nothing at each look. The file is opened past no link and is a
/// plain file or an error; the folder isn't made: whoever lays the
/// word lays it.
fn keep(folder: &Path, line: &Line) -> io::Result<bool> {
    keep_as(folder, &line.at, line)
}

/// Keeps `line`, said `at`, in `folder` as [`keep`] keeps a look's.
fn keep_as(folder: &Path, at: &str, line: &impl Serialize) -> io::Result<bool> {
    let day = (at.parse::<Timestamp>())
        .map_err(io::Error::other)?
        .to_zoned(jiff::tz::TimeZone::UTC)
        .date();
    let file = folder.join(format!("{day}.jsonl"));
    let flags =
        OFlags::RDWR | OFlags::APPEND | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let mut kept = match rustix::fs::open(&file, flags, Mode::empty()) {
        Ok(kept) => fs::File::from(kept),
        Err(rustix::io::Errno::NOENT) => {
            let made = flags | OFlags::CREATE | OFlags::EXCL;
            let kept = rustix::fs::open(&file, made, Mode::from_raw_mode(0o600))?;
            crate::placements::let_go_before(folder, day);
            fs::File::from(kept)
        }
        Err(error) => return Err(error.into()),
    };
    let about = kept.metadata()?;
    if !about.is_file() {
        return Err(io::Error::other("its day's file isn't a plain file"));
    }
    let mut text = serde_json::to_string(line)?;
    text.push('\n');
    if crate::carry::kept::cut_short(&mut kept)? {
        text.insert(0, '\n');
    }
    if about.len().saturating_add(text.len() as u64) > DAY_HOLDS {
        return Ok(false);
    }
    kept.write_all(text.as_bytes())?;
    Ok(true)
}

/// What a node's looks keep from one to the next, and what its log
/// is told as that changes: once as it begins to look, once as it
/// looks no more, once as its word isn't taken or can't be read, and
/// once as keeping a line fails or mends.
#[derive(Debug, Default)]
struct Looped {
    /// Where it lays when it looked, for its machine's record.
    slot: Slot,
    /// What it holds from look to look, while it looks.
    looking: Option<Looking>,
    /// Why its word wasn't taken or wasn't read at the last look, as
    /// its log was told.
    told: Option<String>,
    /// Why the last look's line wasn't kept, if it wasn't.
    unkept: Option<String>,
}

impl Looped {
    /// What a node's looks keep, laying when it looked in `slot`.
    fn laying(slot: Slot) -> Self {
        Self {
            slot,
            ..Self::default()
        }
    }

    /// Takes what `folder`'s `word` says at a look made at `now`,
    /// answering what the node holds from look to look where it
    /// looks at this one, and what its log is told.
    fn take(
        &mut self,
        folder: &Path,
        word: Word,
        now: Timestamp,
    ) -> (Option<&mut Looking>, Option<String>) {
        match word {
            Word::Dry => {
                let (looking, begun) = self.dry(folder, now);
                (Some(looking), begun)
            }
            Word::None => (None, self.off(folder, None)),
            Word::Untaken(why) => (None, self.off(folder, Some(why))),
            Word::Unread(why) => (None, self.unread(folder, why)),
        }
    }

    /// The word in `folder` reads [`DRY`] at a look made at `now`:
    /// lays that it looked then, before anything measures this
    /// machine for the look, answering what it holds from look to
    /// look, begun anew where it didn't look at the look before, and
    /// what its log is told where it begins.
    fn dry(&mut self, folder: &Path, now: Timestamp) -> (&mut Looking, Option<String>) {
        let missed = self.told.take().is_some();
        self.slot.lay(Some(now));
        let said = match (&self.looking, missed) {
            (None, _) => Some(format!(
                "looks each {} s at what it would stop or start among the machines that cost \
                 money, by the word in {}, and asks no machine and no provider anything",
                LOOKS_EVERY.as_secs(),
                folder.display()
            )),
            (Some(_), true) => Some(format!(
                "looks again at what it would stop or start: the word in {} is read again",
                folder.display()
            )),
            (Some(_), false) => None,
        };
        (self.looking.get_or_insert_with(Looking::default), said)
    }

    /// The word in `folder` is off at a look, there being none or
    /// one not taken for `why`: its machine's record says no more
    /// that it looks, what it held is let go, and its log is told
    /// where it looked at the look before, or where there is a why
    /// it wasn't told at the look before.
    fn off(&mut self, folder: &Path, why: Option<String>) -> Option<String> {
        self.slot.lay(None);
        let ended = self.looking.take().is_some();
        let folder = folder.display();
        let told = std::mem::replace(&mut self.told, why.clone()) == why;
        match (ended, why) {
            (true, None) => Some(format!(
                "looks no more at what it would stop or start: the word in {folder} reads \
                 {DRY} no longer"
            )),
            (true, Some(why)) => Some(format!(
                "looks no more at what it would stop or start: the word in {folder} reads \
                 {DRY} no longer: {why}"
            )),
            (false, Some(why)) if !told => Some(format!(
                "looks at nothing it would stop or start: the word in {folder} isn't taken: \
                 {why}"
            )),
            (false, _) => None,
        }
    }

    /// The word in `folder` couldn't be read at a look, for `why`:
    /// the look is missed and nothing is let go, so one read that
    /// fails costs no count of the watch's and no machine met; its
    /// machine's record says the look before until one is made, and
    /// its log is told where the why differs from the look before.
    fn unread(&mut self, folder: &Path, why: String) -> Option<String> {
        let why = Some(why);
        if self.told == why {
            return None;
        }
        self.told = why;
        (self.told.as_ref()).map(|why| {
            format!(
                "missed a look at what it would stop or start: the word in {} couldn't be \
                 read: {why}",
                folder.display()
            )
        })
    }

    /// A look's line was `kept`, let go as its day's file is full
    /// (false), or failed: what its log is told, where that differs
    /// from the look before.
    fn kept(&mut self, kept: Result<bool, String>) -> Option<String> {
        let why = match kept {
            Ok(true) => None,
            Ok(false) => Some("its day's file is full".to_owned()),
            Err(error) => Some(error),
        };
        if why == self.unkept {
            return None;
        }
        self.unkept = why;
        Some(match &self.unkept {
            Some(why) => format!("what it would stop or start isn't kept: {why}"),
            None => "what it would stop or start is kept again".to_owned(),
        })
    }
}

impl<S: Store> Shared<S> {
    /// Looks each [`LOOKS_EVERY`], while `folder` holds the word, at
    /// what this node would stop or start, keeping each look's line
    /// there and saying in its machine's record when it looked. Its
    /// log is told as it begins to look and as it looks no more, of
    /// a word not taken or not read, of the looks it stood back at,
    /// and once of lines it can't keep until one is kept again.
    /// Where root armed it ([`armed::ARMED_AT`]), a look that says to
    /// stop a machine the file names begins an asking of it
    /// ([`Self::asks_stop`]), one that says to empty such a machine
    /// cordons it, to be emptied once it says no heavy run in hand
    /// ([`Self::cordons_by`], [`Self::asks_empty`]), one that says to
    /// start a machine begins the start of one that is stopped
    /// ([`Self::starts_by`]), and its log is told as the arming
    /// changes ([`Self::acts_by`]). Between two looks, where the last
    /// was armed and the one to act, it reads the realm's balance
    /// each [`needs::READ_EVERY`] and starts what that says is
    /// wanted now ([`Self::reads_need`]), and at each look and each
    /// such reading it fills the machines whose link was let in
    /// ([`Self::fills_named`], [`Self::fills_let_in`]). An armed
    /// node reads the balance past the machines it may never stop,
    /// so none of them holds back a stop of another ([`passes`]).
    /// Where root
    /// armed it to ask for its own machine's stop, a look that would
    /// stop that machine judges it and may lay the request
    /// ([`Self::stops_itself_by`]): never a look of a node armed to
    /// stop others too, which reads past its own machine.
    pub(super) async fn looks_to_stop_and_start(self, folder: PathBuf) {
        let (mut arming, mut hands) = (armed::Arming::default(), empties::Hands::default());
        let mut asking = stops_itself::Asking::default();
        let mut looped = Looped::laying(self.stops_starts.clone());
        let mut every = super::ticking(LOOKS_EVERY);
        let mut between = super::ticking(needs::READ_EVERY);
        let mut acting: Option<armed::May> = None;
        loop {
            tokio::select! {
                _ = every.tick() => {}
                _ = between.tick() => {
                    if let Some(may) = &acting {
                        let held = (&hands.stopping, &mut hands.starting);
                        self.reads_need(may, held, &folder).await;
                        self.fills_let_in(&hands, &folder);
                    }
                    continue;
                }
            }
            let read = folder.clone();
            let word = tokio::task::spawn_blocking(move || word(&read))
                .await
                .unwrap_or_else(|error| Word::Unread(error.to_string()));
            let now = Timestamp::now();
            let (looking, said) = looped.take(&folder, word, now);
            if let Some(said) = said {
                said!("{said}");
            }
            let Some(looking) = looking else {
                arming = armed::Arming::default();
                asking = stops_itself::Asking::default();
                acting = None;
                self.acts_no_more(&hands);
                hands.starting.leaving.none();
                self.fills_named(None, &hands, &folder).await;
                continue;
            };
            let (read, lists) = armed::read().await;
            let (may, said) = arming.take(read);
            let of_lists = may.as_ref().and_then(|_| arming.lists(lists));
            for said in said.into_iter().chain(of_lists) {
                said!("{said}");
            }
            hands.starting.lists = lists;
            self.reads_how_it_empties(&mut hands).await;
            let machines = self.as_heard(self.machines());
            let sessions = self.lock().state.sessions();
            let past = may
                .as_ref()
                .map(|may| passes::of(&self.machine, &machines, may, now));
            let past = past.unwrap_or_default();
            let machines = armed::read_by(machines, lists);
            let (reading, passed, more) = passes::read(&machines, &sessions, now, &past);
            let lands = empties::landings(&reading);
            let weighing = whys::Weighing::of(&reading);
            let held = unstarted::Held::of(&reading, &hands, &self.others(), Instant::now());
            hands.starting.at_once = held.spare.is_some();
            let (mut line, stood) = looking.look(&self.machine, &machines, reading, Instant::now());
            let went = looking.went.lately(Instant::now()).map(str::to_owned);
            if let Some(stood) = stood {
                said!("{stood}");
            }
            let mut machines = Vec::new();
            if let Some(may) = may {
                line.word = armed::ARMED;
                machines = looking.whys(&line, &may, &weighing);
                let leaving = &mut hands.starting.leaving;
                self.keeps_left(&may, leaving, &folder).await;
                self.unstarted(&line, &may, &held, &folder, &mut machines)
                    .await;
                let left = (&held, &hands.starting.leaving, Instant::now());
                self.left_unstarted(&line, &may, left, &folder, &mut machines)
                    .await;
                self.acts_by(&line, &may, &lands, &mut hands, &folder).await;
                let held = (&hands.stopping, &mut hands.starting);
                self.starts_by(&line, &may, held, &folder).await;
                self.says_it_empties(&line, Some(&may), &hands, &folder)
                    .await;
                acting = line.acts.then_some(may);
            } else {
                acting = None;
                self.acts_no_more(&hands);
                hands.starting.leaving.none();
                self.says_it_empties(&line, None, &hands, &folder).await;
            }
            self.fills_named(acting.as_ref(), &hands, &folder).await;
            self.stops_itself_by(&line, went, &mut asking, &folder)
                .await;
            let line = whys::Said::of(line, machines).past(passed, more);
            let into = folder.clone();
            let kept = tokio::task::spawn_blocking(move || line.keep(&into))
                .await
                .map_err(|error| error.to_string())
                .and_then(|kept| kept.map_err(|error| error.to_string()));
            if let Some(kept) = looped.kept(kept) {
                said!("{kept}");
            }
        }
    }
}

#[cfg(test)]
mod tests;
