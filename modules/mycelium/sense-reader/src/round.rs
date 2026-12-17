//! One round: ask each realm's node what its cells sense of the source,
//! read each host that holds some of it, and hand each node what was
//! found of what it wanted.
//!
//! A realm's node that doesn't answer says nothing of what is wanted, so
//! its realm is left out of the round rather than read as wanting
//! nothing; the others are still served. One that gave no answer and
//! may be starting leaves the round no shorter (silent.rs); one that
//! doesn't take what was found for it always leaves it short, since
//! its host is marked read and what it didn't take isn't handed it
//! again until that host is next due. The hosts are read once for
//! every realm together, so two realms sensing one change cost its host
//! one read, and each node is handed only what its own cells want. A
//! host's programs are handed every unit any realm wants of it, each
//! once and none left out for a wider one beside it: only a program
//! knows whether what it reads of a repository answers for a change in
//! it, as a listing of the open ones doesn't for one that has ended.
//!
//! A program's output counts only where it ended 0, having read every
//! unit, or 1, having read some: a program that ended otherwise, or was
//! stopped at its time, read none, whatever it printed. A host whose
//! every program read none is said unread, and so ends the round failed,
//! once the rest is done, unless each said what it asks isn't answering
//! and its daemon may be starting (away.rs).
//!
//! Last, where it was told what keeps its rounds coming, the reader says
//! to every realm how it stands as the source's receptor (stand.rs): a
//! realm whose node can't be told is said so, and the round is no
//! shorter for it. A host that isn't due stands as its last read left
//! it, so one that read none keeps the reader failing until it is read.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs::DirBuilder;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::away::{AWAY, Away};
use crate::hosts::{Host, Told};
use crate::line::{Line, Read};
use crate::marks::{self, Marks};
use crate::run::{Ran, ended_well, run, said_on};
use crate::silent::{self, STARTS_WITHIN, Silent, starts};
use crate::stand::{self, Kept, State, Unsaid};
use crate::unit::{self, Unit};

/// How mycelium opens every failure it ends on, before why.
const MYCELIUM_SAYS: &str = "mycelium: ";

/// How its why opens where nothing answers at the node's socket, as
/// `Client::connect` says it in mycelium's src/client.rs.
const NO_NODE: &str = "no node answers at ";

/// How its why opens where a node was reached, before that node's
/// socket and one of [`GAVE_NONE`], as `wanted` and `wanted_on_worker`
/// say them in mycelium's src/sense/wanted.rs.
const THE_NODE: &str = "the node at ";

/// What a node that was reached gave in place of an answer, straight
/// after its socket and a space: none within mycelium's patience,
/// or, at a worker socket, a hang-up before its answer ended.
const GAVE_NONE: [&str; 2] = ["didn't answer within ", "hung up "];

/// How its why opens where a node reached at its own socket hung up
/// before it answered, which names no socket, as `asked` says it in
/// mycelium's src/swarm/asks.rs.
const HUNG_UP: &str = "the node hung up ";

/// How its why opens where the node closed its socket as it was
/// asked, as one stopping to be taken new does: the system's words
/// and not mycelium's, so no check holds them, and a system that
/// words it otherwise gives that start no time.
const RESET: &str = "Connection reset by peer";

/// The code mycelium ends with where it tried and failed, as it does
/// where its node gave no answer: the shared table's `failed`. The
/// check that holds its words of a node at its own socket holds each
/// to this code as well ([`gave_no_answer`]).
const FAILED: i32 = 1;

/// Whether `erred`, mycelium's error output, is its word that the
/// node it asked gave no answer. Only its first line is read, the one
/// a round says ([`said_on`]), and only as mycelium opens a failure
/// with those words: said further on, of something else or on a
/// later line, they are somebody else's and say nothing of the node.
/// A socket is read up to its first space, so one whose path holds a
/// space gives a start no time, where its why names the socket
/// before what the node gave, unless what follows that space opens
/// with those very words. The check
/// `mycelium-takes-the-changes-reader-s-words` holds to the mycelium
/// core locks what it says of a node at its own socket: that none
/// answers there, that one didn't in time, and that one hung up. Of
/// a worker socket its words were read in its source at that
/// revision. A mycelium that words any otherwise gives a start no
/// time, which ends a round short as before.
fn gave_no_answer(erred: &[u8]) -> bool {
    let erred = String::from_utf8_lossy(erred);
    let first = erred.lines().map(str::trim).find(|line| !line.is_empty());
    let Some(why) = first.and_then(|line| line.strip_prefix(MYCELIUM_SAYS)) else {
        return false;
    };
    why.starts_with(NO_NODE)
        || why.starts_with(HUNG_UP)
        || why.starts_with(RESET)
        || why
            .strip_prefix(THE_NODE)
            .and_then(|after| after.split_once(' '))
            .is_some_and(|(_socket, gave)| GAVE_NONE.iter().any(|none| gave.starts_with(none)))
}

/// Why a node didn't say what its cells sense.
enum Unanswered {
    /// By mycelium's own word it gave no answer, as a node that is
    /// starting gives none.
    Silent(String),
    /// Anything else: mycelium couldn't be run, was stopped at its
    /// time or ended badly for another reason, or the node answered
    /// what can't be read. None of them is a node starting.
    Failed(String),
}

/// `ran`, where mycelium ran and did what it was asked, or why the
/// node didn't: silent only where mycelium itself ended, in its own
/// time and as it ends a plain failure, saying the node gave no
/// answer ([`gave_no_answer`]).
fn done(ran: Result<Ran, String>) -> Result<Ran, Unanswered> {
    let ran = ran.map_err(Unanswered::Failed)?;
    if ended_well(&ran) {
        return Ok(ran);
    }
    let silent = !ran.stopped && ran.code == Some(FAILED) && gave_no_answer(&ran.erred);
    let why = said_on(&ran);
    Err(if silent {
        Unanswered::Silent(why)
    } else {
        Unanswered::Failed(why)
    })
}

/// How long each step of a round may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patience {
    /// A node saying what its cells sense: it answers within four
    /// seconds or not at all.
    pub asking: Duration,
    /// One program reading its host.
    pub reading: Duration,
    /// A node taking what was found, or how the reader stands.
    pub saying: Duration,
}

impl Default for Patience {
    fn default() -> Self {
        Self {
            asking: Duration::from_secs(15),
            reading: Duration::from_secs(60),
            saying: Duration::from_secs(30),
        }
    }
}

/// What a round is made with.
#[derive(Debug, Clone, Copy)]
pub struct Round<'a> {
    /// The source read, as its units open: `changes`.
    pub source: &'a str,
    /// The mycelium asked and told, by its path.
    pub mycelium: &'a Path,
    /// Each realm whose node is asked.
    pub realms: &'a [String],
    /// What reads each host.
    pub told: &'a Told,
    /// The reader's state folder, holding its marks and a folder a host.
    pub state: &'a Path,
    /// The folder systemd loaded the unit's credentials into, if any.
    pub credentials: Option<&'a Path>,
    /// The time, in seconds since the epoch.
    pub now: u64,
    pub patience: Patience,
    /// What keeps its rounds coming, where it says itself as the
    /// source's receptor; none says nothing of itself.
    pub kept: Option<Kept>,
    /// How far apart its rounds come, where it says nothing of itself
    /// and was told so: what a start's time is counted by.
    pub apart: Option<u64>,
    /// The clock the round reads as it starts and again as it says how
    /// it stands, the time between being how long it ran: the
    /// machine's own ([`Instant::now`]), or a case's, so what is said
    /// of how often doesn't turn with the builder's load.
    pub clock: fn() -> Instant,
}

/// How a round went.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The realms whose nodes said what their cells sense.
    pub answered: Vec<String>,
    /// The realms whose nodes didn't.
    pub unanswered: Vec<String>,
    /// Those of them whose nodes gave no answer and may be starting
    /// ([`starts`]): they leave a round no shorter.
    pub starting: Vec<String>,
    /// The hosts a program read some of.
    pub read: Vec<String>,
    /// The hosts whose every program read none.
    pub unread: Vec<String>,
    /// The hosts read none of whose daemons may be starting
    /// (away.rs): they leave a round no shorter.
    pub waking: Vec<String>,
    /// The hosts not due this round whose last read read none: said
    /// the round they were tried, so they leave this one no shorter.
    pub still_unread: Vec<String>,
    /// The realms whose nodes didn't take all that was found for them.
    pub untaken: Vec<String>,
    /// The realms that weren't told how the reader stands, which leaves
    /// a round no shorter.
    pub unsaid: Vec<String>,
}

impl Outcome {
    /// What fell short, in a line, or none where nothing did.
    pub fn short(&self) -> Option<String> {
        let past_a_start = |realm: &&String| !self.starting.contains(realm);
        let silent: Vec<String> = self
            .unanswered
            .iter()
            .filter(past_a_start)
            .cloned()
            .collect();
        let parts: Vec<String> = [
            ("no answer from the realm", &silent),
            ("nothing read of", &self.unread),
            ("not all taken by the realm", &self.untaken),
        ]
        .into_iter()
        .filter(|(_, names)| !names.is_empty())
        .map(|(what, names)| format!("{what} {}", names.join(", ")))
        .collect();
        (!parts.is_empty()).then(|| parts.join("; "))
    }
}

/// Where a round says what it met on the way, a line each.
struct Notes<'a>(&'a mut dyn Write);

impl Notes<'_> {
    fn say(&mut self, words: impl Display) {
        // A journal that can't be written loses the line, not the round.
        let _ = writeln!(self.0, "sense-reader: {words}");
    }

    /// Says `words` as a warning, by the mark the journal reads a
    /// line's weight from: for what a round ends well in spite of, so
    /// a journal read by weight still shows it.
    fn warn(&mut self, words: impl Display) {
        let _ = writeln!(self.0, "<4>sense-reader: {words}");
    }
}

impl Round<'_> {
    /// Makes the round, saying what it met on the way to `notes`.
    pub fn make(&self, notes: &mut dyn Write) -> Outcome {
        let started = (self.clock)();
        let mut notes = Notes(notes);
        let mut outcome = Outcome::default();
        let mut wants: BTreeMap<&str, Vec<Unit>> = BTreeMap::new();
        let mut unanswered = Vec::new();
        for realm in self.realms {
            match self.wants(realm) {
                Ok(units) => {
                    outcome.answered.push(realm.clone());
                    wants.insert(realm, units);
                }
                Err(why) => {
                    outcome.unanswered.push(realm.clone());
                    unanswered.push((realm.as_str(), why));
                }
            }
        }
        let met = self.silences(&unanswered, &mut outcome, &mut notes);
        let found = self.read(&wants, &mut outcome, &mut notes);
        for (realm, wanted) in &wants {
            let lines = found.found(wanted);
            if lines.is_empty() {
                continue;
            }
            // A node gone since it was asked is given no start's time
            // here, whatever mycelium says of it: what it didn't take
            // is lost to it until its host is next due, which only a
            // round that ends short says.
            let input = lines.into_bytes();
            let taken = self.mycelium(realm, "found", &[], input, self.patience.saying);
            let taken = taken.and_then(|ran| {
                if ended_well(&ran) {
                    Ok(())
                } else {
                    Err(said_on(&ran))
                }
            });
            if let Err(why) = taken {
                notes.say(format_args!(
                    "the {realm} realm's node didn't take all that was found: {why}"
                ));
                outcome.untaken.push((*realm).to_owned());
            }
        }
        if let Some(kept) = self.kept {
            // The round's own length is part of how far apart its
            // sayings come, so it is taken as late as it can be.
            let ran = (self.clock)().saturating_duration_since(started);
            let every = stand::said_every(kept.every, ran);
            self.stand(every, kept.keeper, &wants, &mut outcome, &mut notes);
        }
        if let Some(met) = met {
            let ran = (self.clock)().saturating_duration_since(started);
            self.silences_end(met, ran, &mut outcome, &mut notes);
        }
        outcome
    }

    /// Says the reader `off` to every realm, by `keeper`, as one that
    /// makes no more rounds: the realms whose nodes weren't told, each
    /// noted. Nothing is asked or read.
    pub fn leave(&self, kept: Kept, notes: &mut dyn Write) -> Vec<String> {
        let mut notes = Notes(notes);
        let (every, keeper) = (kept.every.max(1).to_string(), kept.keeper.to_string());
        let mut untold = Vec::new();
        for realm in self.realms {
            if let Err(why) = self.say(realm, stand::OFF, &every, &keeper) {
                notes.say(format_args!(
                    "the {realm} realm's node wasn't told the reader is off: {why}"
                ));
                untold.push(realm.clone());
            }
        }
        untold
    }

    /// Tells `realm`'s node the reader's `state`, that its sayings come
    /// `every` seconds and what keeps them, or why it wasn't told.
    fn say(&self, realm: &str, state: &str, every: &str, keeper: &str) -> Result<(), String> {
        let words = ["--state", state, "--every", every, "--pid", keeper];
        let ran = self.mycelium(realm, "say", &words, Vec::new(), self.patience.saying)?;
        if ended_well(&ran) {
            Ok(())
        } else {
            Err(said_on(&ran))
        }
    }

    /// Says to every realm how the reader stands as the source's
    /// receptor after this round, its sayings `every` seconds apart and
    /// kept by `keeper`, a refusal noted only where it is news.
    fn stand(
        &self,
        every: u64,
        keeper: u32,
        wants: &BTreeMap<&str, Vec<Unit>>,
        outcome: &mut Outcome,
        notes: &mut Notes,
    ) {
        let file = stand::file(self.state);
        let mut unsaid = Unsaid::read(&file).unwrap_or_else(|why| {
            notes.say(format_args!(
                "{} couldn't be read, so a refusal already said is said again: {why}",
                file.display()
            ));
            Unsaid::default()
        });
        let before = unsaid.clone();
        let (every, keeper) = (every.to_string(), keeper.to_string());
        for realm in self.realms {
            let state = Self::state(realm, wants, outcome).word();
            match self.say(realm, state, &every, &keeper) {
                Ok(()) => unsaid.told(realm),
                Err(why) => {
                    if unsaid.refused(realm, &why, self.now) {
                        notes.say(format_args!(
                            "the {realm} realm's node wasn't told how the reader stands, and \
                             this is said once a day: {why}"
                        ));
                    }
                    outcome.unsaid.push(realm.clone());
                }
            }
        }
        unsaid.keep_only(|realm| self.realms.iter().any(|named| named == realm));
        if unsaid != before
            && let Err(why) = unsaid.keep(&file)
        {
            notes.say(format_args!("{} couldn't be kept: {why}", file.display()));
        }
    }

    /// How `realm`'s part of the round went, by what ends a round short:
    /// failing where its node didn't answer or take what was found, or
    /// something it wants is of a host that was read none of, this
    /// round or the last it was tried; quiet where it wants nothing. A
    /// host nothing reads counts as read, which the switch warns of. A
    /// node that may be starting is said failing too, though its round
    /// is no shorter: nothing was read for it, and the next round says
    /// how that one went.
    fn state(realm: &str, wants: &BTreeMap<&str, Vec<Unit>>, outcome: &Outcome) -> State {
        let Some(wanted) = wants.get(realm) else {
            return State::Failing;
        };
        if wanted.is_empty() {
            return State::Quiet;
        }
        let unread = |host: &str| {
            [&outcome.unread, &outcome.still_unread, &outcome.waking]
                .into_iter()
                .flatten()
                .any(|unread| unread == host)
        };
        let short = outcome.untaken.iter().any(|untaken| untaken == realm)
            || wanted.iter().any(|unit| unread(unit.host()));
        if short {
            State::Failing
        } else {
            State::Reading
        }
    }

    /// What each host due a read says of what every realm wants, each
    /// unit once, the hosts read and unread said in `outcome`.
    fn read(
        &self,
        wants: &BTreeMap<&str, Vec<Unit>>,
        outcome: &mut Outcome,
        notes: &mut Notes,
    ) -> Read {
        let wanted: BTreeSet<&Unit> = wants.values().flatten().collect();
        let mut by_host: BTreeMap<&str, Vec<Unit>> = BTreeMap::new();
        for unit in wanted {
            by_host.entry(unit.host()).or_default().push(unit.clone());
        }
        let kept = marks::file(self.state);
        let mut marks = Marks::read(&kept).unwrap_or_else(|why| {
            notes.say(format_args!(
                "{} couldn't be read, so every host reads as due: {why}",
                kept.display()
            ));
            Marks::default()
        });
        let apart = self.kept.map(|kept| kept.every).or(self.apart);
        let widest = self.told.hosts.values().map(|host| host.every).max();
        let (mut away, unread) = Away::read(self.state, self.now, apart, widest.unwrap_or(0));
        if let Some(why) = unread {
            notes.say(format_args!("the hosts' count couldn't be read: {why}"));
        }
        let mut found = Read::default();
        for (name, units) in by_host {
            let reads = self
                .told
                .hosts
                .get(name)
                .filter(|host| !host.programs.is_empty());
            let Some(host) = reads else {
                notes.say(format_args!(
                    "nothing reads {name}, which {} wanted units are of",
                    units.len()
                ));
                continue;
            };
            if !marks.due(name, host.every, self.now) {
                if marks.read_none(name) {
                    outcome.still_unread.push(name.to_owned());
                }
                continue;
            }
            let read = self.read_host(name, host, &units, notes);
            marks.mark(name, self.now, read.is_ok());
            // Whether its daemon may be starting, and for how long so.
            let waking = match &read {
                Ok(_) => away.heard(name).map(|()| None),
                Err(true) => away.met(name, host.every, self.now),
                Err(false) => Ok(None),
            };
            let waking = waking.unwrap_or_else(|why| {
                notes.say(format_args!("the hosts' count couldn't be kept: {why}"));
                None
            });
            match (read, waking) {
                (Ok(read), _) => {
                    outcome.read.push(name.to_owned());
                    found.extend(read);
                }
                (Err(_), Some(lasted)) => {
                    notes.warn(Away::said(name, units.len(), lasted));
                    outcome.waking.push(name.to_owned());
                }
                (Err(_), None) => outcome.unread.push(name.to_owned()),
            }
        }
        marks.keep_only(|host| self.told.hosts.contains_key(host));
        if let Err(why) = marks.keep(&kept) {
            notes.say(format_args!("{} couldn't be kept: {why}", kept.display()));
        }
        found
    }

    /// What `realm`'s node says its cells want of the source, or why it
    /// said nothing.
    fn wants(&self, realm: &str) -> Result<Vec<Unit>, Unanswered> {
        let ran = done(self.mycelium(realm, "wants", &[], Vec::new(), self.patience.asking))?;
        unit::wanted(&ran.said, self.source).map_err(Unanswered::Failed)
    }

    /// Says each of `unanswered`, a realm and why its node didn't say
    /// what its cells sense, and counts how long each silence has
    /// lasted (silent.rs): a node that gave no answer and may be
    /// starting, by how far apart the reader was told its rounds come
    /// ([`starts`]), is said in `outcome` as starting, which leaves
    /// the round no shorter. Where the count can't be read or kept, or
    /// the reader wasn't told how far apart its rounds come, none may.
    /// A count that couldn't be read is kept anew, so the next round
    /// reads it. The count as it stands kept, one kept anew among
    /// them, for the round's end to hold ([`Self::silences_end`]):
    /// none where it couldn't be kept.
    fn silences(
        &self,
        unanswered: &[(&str, Unanswered)],
        outcome: &mut Outcome,
        notes: &mut Notes,
    ) -> Option<Silent> {
        let file = silent::file(self.state);
        let uncounted = "so no node's silence is taken as a start";
        let every = self.kept.map(|kept| kept.every).or(self.apart);
        let (mut silent, read) = match Silent::read(&file) {
            Ok(silent) => (silent, true),
            Err(why) => {
                notes.say(format_args!(
                    "{} couldn't be read, {uncounted}: {why}",
                    file.display()
                ));
                (Silent::default(), false)
            }
        };
        let before = silent.clone();
        silent.turn(self.now, every.unwrap_or(0));
        let lasted: Vec<Option<u64>> = unanswered
            .iter()
            .map(|(realm, why)| match why {
                Unanswered::Silent(_) => Some(silent.met(realm, self.now)),
                Unanswered::Failed(_) => None,
            })
            .collect();
        silent.keep_only(|realm| self.realms.iter().any(|named| named == realm));
        let mut written = true;
        if (!read || silent != before)
            && let Err(why) = silent.keep(&file)
        {
            notes.say(format_args!(
                "{} couldn't be kept, {uncounted}: {why}",
                file.display()
            ));
            written = false;
        }
        // A count kept anew says nothing of when a silence began.
        let counted = read && written;
        for ((realm, why), lasted) in unanswered.iter().zip(lasted) {
            let (Unanswered::Silent(why) | Unanswered::Failed(why)) = why;
            let lasted = lasted.filter(|_| counted);
            if lasted
                .zip(every)
                .is_some_and(|(lasted, every)| starts(lasted, every))
            {
                outcome.starting.push((*realm).to_owned());
                notes.warn(format_args!(
                    "the {realm} realm's node didn't say what its cells sense, as one starting \
                     doesn't, so the round is no shorter for it while the next comes within \
                     {STARTS_WITHIN} s of its first silence: {why}"
                ));
                continue;
            }
            let long = lasted.filter(|lasted| *lasted > 0);
            let how = long.map_or_else(String::new, |lasted| {
                format!(", and first gave no answer {lasted} s ago")
            });
            notes.say(format_args!(
                "the {realm} realm's node didn't say what its cells sense{how}: {why}"
            ));
        }
        written.then_some(silent)
    }

    /// Holds each silence this round met, of `met`, as met until the
    /// round's end, `ran` after its start: the next round comes a wait
    /// after that end, so a round that ran long lets no silence go by
    /// its own length. Where that can't be kept no silence is taken as
    /// a start, as where the count couldn't be kept at all: said as
    /// taken back only where this round had taken one so.
    fn silences_end(
        &self,
        mut met: Silent,
        ran: Duration,
        outcome: &mut Outcome,
        notes: &mut Notes,
    ) {
        if !met.until(self.now, self.now.saturating_add(ran.as_secs())) {
            return;
        }
        let file = silent::file(self.state);
        if let Err(why) = met.keep(&file) {
            let after_all = if outcome.starting.is_empty() {
                ""
            } else {
                " after all"
            };
            notes.say(format_args!(
                "{} couldn't be kept as the round ended, so no node's silence is taken as a \
                 start{after_all}: {why}",
                file.display()
            ));
            outcome.starting.clear();
        }
    }

    /// mycelium run for `realm`'s node to do `act` over the source,
    /// `words` after it and `input` on its input. It holds no
    /// credential, so it is handed none of the reader's, nor the folder
    /// they are in.
    fn mycelium(
        &self,
        realm: &str,
        act: &str,
        words: &[&str],
        input: Vec<u8>,
        within: Duration,
    ) -> Result<Ran, String> {
        let mut command = Command::new(self.mycelium);
        command
            .args(["--realm", realm, "receptors", act, self.source])
            .args(words)
            .env_remove("CREDENTIALS_DIRECTORY")
            .env_remove("CREDENTIAL_FILE");
        run(&mut command, input, within, true)
            .map_err(|why| format!("{} couldn't be run: {why}", self.mycelium.display()))
    }

    /// What `host`'s programs say of `wanted`, each run in turn with what
    /// the ones before it said; where every one read none, whether each
    /// ended saying what it asks isn't answering ([`AWAY`]).
    fn read_host(
        &self,
        name: &str,
        host: &Host,
        wanted: &[Unit],
        notes: &mut Notes,
    ) -> Result<Read, bool> {
        let credential = match self.credential(host) {
            Ok(credential) => credential,
            Err(named) => {
                notes.say(format_args!(
                    "{name} isn't read: its credential {named} wasn't loaded"
                ));
                return Err(false);
            }
        };
        let folder = self.state.join("hosts").join(name);
        let made = DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&folder);
        if let Err(why) = made {
            notes.say(format_args!(
                "{name} isn't read: {} couldn't be made: {why}",
                folder.display()
            ));
            return Err(false);
        }
        let mut read = Read::default();
        let (mut any, mut away) = (false, true);
        for program in &host.programs {
            let mut command = Command::new(program);
            command
                .arg("read")
                .env("STATE_DIRECTORY", &folder)
                .env_remove("CREDENTIALS_DIRECTORY")
                .env_remove("CREDENTIAL_FILE");
            if let Some(file) = &credential {
                command.env("CREDENTIAL_FILE", file);
            }
            let asks = read.asks(wanted).into_bytes();
            let program = program.display();
            let ran = run(&mut command, asks, self.patience.reading, false);
            away &= matches!(&ran, Ok(ran) if !ran.stopped && ran.code.is_some_and(|code| AWAY.contains(&code)));
            match ran {
                Ok(ran) if ran.stopped => notes.say(format_args!(
                    "{program} read nothing of {name}: it was stopped after {} s",
                    self.patience.reading.as_secs()
                )),
                Ok(ran) if matches!(ran.code, Some(0 | 1)) => {
                    any = true;
                    take(&ran.said, wanted, &mut read, &program, notes);
                }
                Ok(ran) => notes.say(format_args!(
                    "{program} read nothing of {name}: it ended {}",
                    ran.code
                        .map_or_else(|| "by a signal".to_owned(), |code| code.to_string())
                )),
                Err(why) => notes.say(format_args!(
                    "{program} read nothing of {name}: it couldn't be run: {why}"
                )),
            }
        }
        if any { Ok(read) } else { Err(away) }
    }

    /// The file holding `host`'s credential, none where it names none,
    /// or the name of the one that wasn't loaded.
    fn credential<'a>(&self, host: &'a Host) -> Result<Option<PathBuf>, &'a str> {
        let Some(named) = &host.credential else {
            return Ok(None);
        };
        self.credentials
            .map(|folder| folder.join(named))
            .filter(|file| file.is_file())
            .map(Some)
            .ok_or(named)
    }
}

/// Keeps in `read` what a program `said` of `wanted` or beneath it, and
/// says how many of its lines were none of that.
fn take(said: &[u8], wanted: &[Unit], read: &mut Read, program: &dyn Display, notes: &mut Notes) {
    let asked = |unit: &Unit| wanted.iter().any(|wanted| wanted.holds(unit));
    let (mut unread, mut unasked) = (0, 0);
    for line in String::from_utf8_lossy(said)
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        match Line::parse(line) {
            Some(Line::Holds { unit, fields, ends }) if asked(&unit) => {
                read.take(unit, fields, ends);
            }
            Some(Line::Refused { unit, why }) if asked(&unit) => {
                notes.say(format_args!("{program} refused {}: {why}", unit.as_str()));
            }
            Some(_) => unasked += 1,
            None => unread += 1,
        }
    }
    if unread > 0 {
        notes.say(format_args!(
            "{unread} lines of {program} weren't a change's line"
        ));
    }
    if unasked > 0 {
        notes.say(format_args!(
            "{unasked} lines of {program} named units nobody asked"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a mycelium that ended with `code`, `stopped` at its
    /// time or not, having written that nothing answers at its
    /// node's socket, is taken as a node that gave no answer.
    fn silent(code: Option<i32>, stopped: bool) -> bool {
        let ran = Ran {
            code,
            stopped,
            said: Vec::new(),
            erred: b"mycelium: no node answers at /run/work.sock: refused\n".to_vec(),
        };
        matches!(done(Ok(ran)), Err(Unanswered::Silent(_)))
    }

    #[test]
    fn only_a_mycelium_that_ended_as_a_plain_failure_says_its_node_gave_no_answer() {
        assert!(
            silent(Some(1), false),
            "mycelium ending 1 in its own time, saying so, is its word of the node"
        );
        for (code, stopped, how) in [
            (Some(1), true, "stopped at its time, though it ended 1"),
            (None, false, "ended by a signal nobody here sent"),
            (Some(64), false, "ended as one asked wrongly"),
            (Some(70), false, "ended as one that broke"),
        ] {
            assert!(
                !silent(code, stopped),
                "a mycelium {how} says nothing of its node, whatever it had written"
            );
        }
    }
}
