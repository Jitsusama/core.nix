//! One round: ask each realm's node what its cells sense of the source,
//! read each host that holds some of it, and hand each node what was
//! found of what it wanted.
//!
//! A realm's node that doesn't answer says nothing of what is wanted, so
//! its realm is left out of the round rather than read as wanting
//! nothing; the others are still served. The hosts are read once for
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
//! once the rest is done.
//!
//! Last, where it was told what keeps its rounds coming, the reader says
//! to every realm how it stands as the source's receptor (stand.rs): a
//! realm whose node can't be told is said so, and the round is no
//! shorter for it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::fs::DirBuilder;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::hosts::{Host, Told};
use crate::line::{Line, Read};
use crate::marks::{self, Marks};
use crate::run::{Ran, run};
use crate::stand::{self, Kept, State, Unsaid};
use crate::unit::Unit;

/// The most of what mycelium said that is said on, in bytes.
const MOST_SAID_ON: usize = 200;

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
}

/// How a round went.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// The realms whose nodes said what their cells sense.
    pub answered: Vec<String>,
    /// The realms whose nodes didn't.
    pub unanswered: Vec<String>,
    /// The hosts a program read some of.
    pub read: Vec<String>,
    /// The hosts whose every program read none.
    pub unread: Vec<String>,
    /// The realms whose nodes didn't take all that was found for them.
    pub untaken: Vec<String>,
    /// The realms that weren't told how the reader stands, which leaves
    /// a round no shorter.
    pub unsaid: Vec<String>,
}

impl Outcome {
    /// What fell short, in a line, or none where nothing did.
    pub fn short(&self) -> Option<String> {
        let parts: Vec<String> = [
            ("no answer from the realm", &self.unanswered),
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
}

impl Round<'_> {
    /// Makes the round, saying what it met on the way to `notes`.
    pub fn make(&self, notes: &mut dyn Write) -> Outcome {
        let mut notes = Notes(notes);
        let mut outcome = Outcome::default();
        let mut wants: BTreeMap<&str, Vec<Unit>> = BTreeMap::new();
        for realm in self.realms {
            match self.wants(realm) {
                Ok(units) => {
                    outcome.answered.push(realm.clone());
                    wants.insert(realm, units);
                }
                Err(why) => {
                    notes.say(format_args!(
                        "the {realm} realm's node didn't say what its cells sense: {why}"
                    ));
                    outcome.unanswered.push(realm.clone());
                }
            }
        }
        let found = self.read(&wants, &mut outcome, &mut notes);
        for (realm, wanted) in &wants {
            let lines = found.found(wanted);
            if lines.is_empty() {
                continue;
            }
            let taken = self
                .mycelium(
                    realm,
                    "found",
                    &[],
                    lines.into_bytes(),
                    self.patience.saying,
                )
                .and_then(|ran| {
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
            self.stand(kept, &wants, &mut outcome, &mut notes);
        }
        outcome
    }

    /// Says to every realm how the reader stands as the source's
    /// receptor after this round, a refusal noted only where it is news.
    fn stand(
        &self,
        kept: Kept,
        wants: &BTreeMap<&str, Vec<Unit>>,
        outcome: &mut Outcome,
        notes: &mut Notes,
    ) {
        let file = stand::file(self.state);
        let mut unsaid = Unsaid::read(&file);
        let before = unsaid.clone();
        let (every, keeper) = (kept.every.max(1).to_string(), kept.keeper.to_string());
        for realm in self.realms {
            let state = Self::state(realm, wants, outcome).word();
            let words = ["--state", state, "--every", &every, "--pid", &keeper];
            let told = self
                .mycelium(realm, "say", &words, Vec::new(), self.patience.saying)
                .and_then(|ran| {
                    if ended_well(&ran) {
                        Ok(())
                    } else {
                        Err(said_on(&ran))
                    }
                });
            match told {
                Ok(()) => unsaid.told(realm),
                Err(why) => {
                    if unsaid.refused(realm, &why) {
                        notes.say(format_args!(
                            "the {realm} realm's node wasn't told how the reader stands, and \
                             this is said once: {why}"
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
    /// something it wants is of a host that was read none of; quiet
    /// where it wants nothing. A host not due this round counts as
    /// read, its last failure having been said the round it was tried,
    /// and so does one nothing reads, which the switch warns of.
    fn state(realm: &str, wants: &BTreeMap<&str, Vec<Unit>>, outcome: &Outcome) -> State {
        let Some(wanted) = wants.get(realm) else {
            return State::Failing;
        };
        if wanted.is_empty() {
            return State::Quiet;
        }
        let unread = |host: &str| outcome.unread.iter().any(|unread| unread == host);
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
                continue;
            }
            marks.mark(name, self.now);
            match self.read_host(name, host, &units, notes) {
                Some(read) => {
                    outcome.read.push(name.to_owned());
                    found.extend(read);
                }
                None => outcome.unread.push(name.to_owned()),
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
    fn wants(&self, realm: &str) -> Result<Vec<Unit>, String> {
        let ran = self.mycelium(realm, "wants", &[], Vec::new(), self.patience.asking)?;
        if !ended_well(&ran) {
            return Err(said_on(&ran));
        }
        String::from_utf8_lossy(&ran.said)
            .lines()
            .map(|line| {
                Unit::parse(line)
                    .filter(|unit| unit.source() == self.source)
                    .ok_or_else(|| format!("it named what is no unit of {}", self.source))
            })
            .collect()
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
    /// the ones before it said; none where every one read none.
    fn read_host(
        &self,
        name: &str,
        host: &Host,
        wanted: &[Unit],
        notes: &mut Notes,
    ) -> Option<Read> {
        let credential = match self.credential(host) {
            Ok(credential) => credential,
            Err(named) => {
                notes.say(format_args!(
                    "{name} isn't read: its credential {named} wasn't loaded"
                ));
                return None;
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
            return None;
        }
        let mut read = Read::default();
        let mut any = false;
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
            match run(&mut command, asks, self.patience.reading, false) {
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
        any.then_some(read)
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

/// Whether a run of mycelium did all it was asked.
fn ended_well(ran: &Ran) -> bool {
    ran.code == Some(0) && !ran.stopped
}

/// How a run of mycelium that fell short ended, and what it said, as one
/// plain line: its count of what it took, where it gave one, and its
/// reason, each cut short.
fn said_on(ran: &Ran) -> String {
    let ended = match ran.code {
        _ if ran.stopped => "it was stopped at its time".to_owned(),
        Some(code) => format!("it ended {code}"),
        None => "a signal ended it".to_owned(),
    };
    [&ran.said, &ran.erred]
        .into_iter()
        .filter_map(|said| first_line(said))
        .fold(ended, |all, line| format!("{all}: {line}"))
}

/// The first line of `said` that holds anything, without its control
/// characters and cut short.
fn first_line(said: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(said);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let plain: String = line.chars().filter(|each| !each.is_control()).collect();
    let cut = plain
        .char_indices()
        .map(|(at, each)| at + each.len_utf8())
        .take_while(|&end| end <= MOST_SAID_ON)
        .last()
        .unwrap_or_default();
    Some(plain[..cut].to_owned())
}
