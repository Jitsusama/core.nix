//! The taints a machine this node made declares of itself that would
//! rather not take work, told to whoever its make was for.
//!
//! A made machine says what is wrong with it only in its facts: its
//! configuration declares a taint that would rather not take work,
//! with why, and that rides whole to every node a link reaches. Facts
//! are read by whoever asks for them, and nobody asked: fourteen made
//! machines ran two days with no credential for the nix cache, each
//! declaring so, and no session heard. No road carries a line from a
//! made machine to its maker, so its maker's node says it. At each
//! minute's look it reads what each machine it booked declares, and
//! tells the session the make was booked for, as a finding, each key
//! that came and each that went since it last told.
//!
//! It tells once. What it told is held in memory, a taint by the
//! machine, the place its make gave it and the key, and kept beside
//! its record of runs, a line each ([`Kept`]): read once as the node
//! starts, so a node started again tells of nothing that hasn't
//! changed, and written whole only as what it holds changes, so a
//! minute's look that finds nothing changed opens no file.
//!
//! A taint told of stands until its machine is let go, not until its
//! machine is no longer booked: a node booking the makes its book
//! holds, one by one as it starts, and a provider that stops a machine
//! and starts it, each leave a made machine unbooked for a while, and
//! neither is told of again. So a machine told of that isn't booked is
//! asked of the book, and only one the book no longer holds is let go,
//! which is said to have stopped declaring nothing.
//!
//! A machine made again under a name is told of as its own, by what
//! it says itself: the record the machine before it left stands in
//! the store until the new one says its own, so that record is known
//! by when it was measured, kept as a line too, and passed over. The
//! cordon's key is passed over: the node that empties a machine lays
//! it, and whoever asked for that knows. So is a record that says
//! nothing of what its machine declares, which is no word that a
//! taint went.
//!
//! A make booked for the person, or for no session the node proved,
//! names nobody a finding reaches: the log says each such taint as it
//! changes, once, and why nobody was told. A finding is laid for the
//! address its make names whether or not a session lives there now:
//! one started again at that address reads it then.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use super::Shared;
use crate::carry::refusal::one_line;
use crate::carry::settle::put_whole;
use crate::declared::Effect;
use crate::facts::Machine;
use crate::made;
use crate::placement::CORDONED;
use crate::store::Store;

/// A taint told of as declared: the machine, the place its make gave
/// it, which tells two makes of one name apart as the book does, and
/// the taint's key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Told {
    machine: String,
    place: String,
    key: String,
}

/// A line of the file as it is read: a taint told of, or when the
/// record a machine before left under a name was measured.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Line {
    /// A taint told of as declared.
    Told(Told),
    /// The record a make before left under `machine`'s name, by when
    /// it was measured.
    Left {
        /// The name.
        machine: String,
        /// When that record was measured, as it says it.
        measured_at: String,
    },
}

/// What a taint that changed is now.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Now {
    /// Declared as one that would rather not take work, with why.
    Declares(String),
    /// Declared as one that refuses work, with why, where it was told
    /// of as one that would rather not.
    Refuses(String),
    /// Declared no longer.
    Stopped,
}

/// A taint that changed since it was last told of.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Changed {
    /// The taint, as it is kept once told.
    told: Told,
    /// What it is now.
    now: Now,
}

impl Changed {
    /// The change as a finding's line and the log say it. The key and
    /// the why are the machine's own words, so each is said on one line
    /// and between quotes ([`one_line`]).
    fn said(&self) -> String {
        let machine = self.told.machine.escape_debug();
        let key = one_line(&self.told.key);
        match &self.now {
            Now::Stopped => format!(
                "{machine} has stopped declaring that it would rather not take work by its \
                 taint {key}"
            ),
            Now::Declares(why) => format!(
                "{machine} declares that it would rather not take work, by its taint {key}{}",
                reason(why)
            ),
            Now::Refuses(why) => format!(
                "{machine} now declares that it refuses work by its taint {key}, where it \
                 declared that it would rather not take work{}",
                reason(why)
            ),
        }
    }
}

/// `why` as a line that names a taint ends on it: after a colon, on
/// one line and between quotes, or that the machine says none.
fn reason(why: &str) -> String {
    if crate::forage::one_line(why).trim().is_empty() {
        ", and says no reason".to_owned()
    } else {
        format!(": {}", one_line(why))
    }
}

/// How a finding of `count` taints that changed opens, each a line
/// after it.
fn opening(count: usize) -> String {
    if count == 1 {
        "A taint changed on a machine this node made for you:".to_owned()
    } else {
        format!("{count} taints changed on machines this node made for you:")
    }
}

/// The most changes one finding lists; the rest are told at the next
/// look, which finds them changed still.
const LISTED_MOST: usize = 20;

/// The most taints one machine is told of as declaring at once, so a
/// machine that declares keys without end fills neither its asker's
/// findings nor what this node keeps.
const KEYS_MOST: usize = 16;

/// The most of the file of what was told that is read, in bytes: far
/// past a line for each taint of each machine a node makes, so one
/// grown or put there can't fill the node.
const KEPT_MOST: u64 = 1 << 20;

/// What went wrong at a look: what the log says of it, and after a
/// colon why, where a why came with it. The same trouble at the next
/// look is known by what it says alone, since a why may name what
/// differs each time, as a message's id does.
type Trouble = (String, String);

/// Each machine booked, by its name, with the place its make gave it.
type Booked<'a> = BTreeMap<&'a str, &'a str>;

/// Each machine the store holds a record of, by its name.
type Records<'a> = BTreeMap<&'a str, &'a Machine>;

/// What a node holds of the taints it told of.
#[derive(Debug, Default)]
struct Held {
    /// Each taint told of as declared.
    told: BTreeSet<Told>,
    /// The record a machine before left under a name, by when it was
    /// measured: passed over until the machine made again under the
    /// name says its own.
    left: BTreeMap<String, String>,
    /// The place each machine was last seen booked at, held for as
    /// long as its make stands and kept in no file.
    places: BTreeMap<String, String>,
    /// What went wrong at the last look, as the log was told it, its
    /// why aside ([`Trouble`]): each look meets the same troubles, and
    /// the log says each once, and once more where one went and came
    /// back.
    troubles: BTreeSet<String>,
    /// Whether the file is behind what is held, its last write having
    /// failed, so it is written again at each look until it isn't.
    unwritten: bool,
}

impl Held {
    /// Whether a look has nothing to do where nothing is booked.
    fn rests(&self) -> bool {
        self.told.is_empty() && self.places.is_empty() && self.left.is_empty() && !self.unwritten
    }

    /// Each machine told of or seen booked, some named more than once.
    fn names(&self) -> impl Iterator<Item = &str> {
        let told = self.told.iter().map(|one| one.machine.as_str());
        told.chain(self.places.keys().map(String::as_str))
    }

    /// Forgets each machine told of or seen that isn't `booked` and
    /// that `made` says the book no longer holds: it was let go. What
    /// it left in `records` is known as left, so a machine made again
    /// under its name isn't judged by it.
    fn lets_go(
        &mut self,
        booked: &Booked<'_>,
        records: &Records<'_>,
        made: &impl Fn(&str) -> bool,
    ) {
        let names = self.names();
        let gone: BTreeSet<String> = names
            .filter(|name| !booked.contains_key(*name) && !made(name))
            .map(str::to_owned)
            .collect();
        for machine in gone {
            self.told.retain(|one| one.machine != machine);
            self.places.remove(&machine);
            if let Some(record) = records.get(machine.as_str()) {
                self.left.insert(machine, record.measured_at.clone());
            }
        }
    }

    /// Notes the place each of `booked` stands at, and forgets what
    /// was told of a machine of its name at another place: that was
    /// the machine before it, whose record in `records` is known as
    /// left.
    fn makes_again(&mut self, booked: &Booked<'_>, records: &Records<'_>) {
        for (&machine, &place) in booked {
            let was = self.places.get(machine);
            let moved = was.is_some_and(|was| was != place);
            if was.is_none_or(|was| was != place) {
                self.places.insert(machine.to_owned(), place.to_owned());
            }
            let before = self.told.len();
            self.told
                .retain(|one| one.machine != machine || one.place == place);
            if (moved || self.told.len() != before)
                && let Some(record) = records.get(machine)
            {
                self.left
                    .insert(machine.to_owned(), record.measured_at.clone());
            }
        }
    }

    /// What changed on the machines `booked`, as `records` has each
    /// say it: each key one declares that would rather not and isn't
    /// told, the cordon's aside and [`KEYS_MOST`] a machine at most,
    /// and each told that it has stopped declaring so. A machine with
    /// no record, one whose record a machine before it left, and one
    /// whose record says nothing of what it declares change nothing.
    /// A machine past the most is said in `troubles`.
    fn changes(
        &mut self,
        booked: &Booked<'_>,
        records: &Records<'_>,
        troubles: &mut Vec<Trouble>,
    ) -> Vec<Changed> {
        let mut changes = Vec::new();
        for (&machine, &place) in booked {
            let Some(record) = records.get(machine) else {
                continue;
            };
            if self.left.get(machine) == Some(&record.measured_at) {
                continue;
            }
            self.left.remove(machine);
            let Some(declared) = &record.declared else {
                continue;
            };
            let rather_not: BTreeMap<&str, &str> = (declared.taints.iter())
                .filter(|taint| taint.effect == Effect::PreferNot && taint.key != CORDONED)
                .map(|taint| (taint.key.as_str(), taint.why.as_str()))
                .collect();
            let refuses = |key: &str| {
                let taints = declared.taints.iter();
                let mut refusing = taints.filter(|taint| taint.effect == Effect::Never);
                refusing.find(|taint| taint.key == key)
            };
            let mut stand = 0;
            for one in self.told.iter().filter(|one| one.machine == machine) {
                if rather_not.contains_key(one.key.as_str()) {
                    stand += 1;
                    continue;
                }
                let now =
                    refuses(&one.key).map_or(Now::Stopped, |taint| Now::Refuses(taint.why.clone()));
                let told = one.clone();
                changes.push(Changed { told, now });
            }
            let of = |key: &str| Told {
                machine: machine.to_owned(),
                place: place.to_owned(),
                key: key.to_owned(),
            };
            let came = rather_not.iter().map(|(key, why)| (of(key), *why));
            let mut came = came.filter(|(told, _)| !self.told.contains(told));
            let spare = KEYS_MOST.saturating_sub(stand);
            changes.extend(came.by_ref().take(spare).map(|(told, why)| Changed {
                told,
                now: Now::Declares(why.to_owned()),
            }));
            if came.next().is_some() {
                let over = format!(
                    "{} declares over {KEYS_MOST} taints by which it would rather not take \
                     work, so no more of them are told of until some go",
                    machine.escape_debug()
                );
                troubles.push((over, String::new()));
            }
        }
        // One left stands only while the record it names does.
        self.left.retain(|machine, left| {
            let record = records.get(machine.as_str());
            record.is_some_and(|record| record.measured_at == *left)
        });
        changes
    }

    /// Takes `change` as told.
    fn tells(&mut self, change: Changed) {
        match change.now {
            Now::Declares(_) => self.told.insert(change.told),
            Now::Refuses(_) | Now::Stopped => self.told.remove(&change.told),
        };
    }
}

/// What a node told of the taints its made machines declare: held in
/// memory for as long as it runs, and kept in a file of its realm's
/// own past that, since two realms' nodes keep their state in one
/// folder.
#[derive(Debug)]
pub(super) struct Kept {
    /// Where it is kept, a line a taint.
    file: PathBuf,
    /// What is held of it.
    held: Mutex<Held>,
}

impl Kept {
    /// What `realm`'s node, whose runs are kept in `runs`, told, as
    /// its file beside them keeps it (`rather-not-told-<realm>.jsonl`),
    /// read here and at no look after. One that can't be read is said,
    /// and none is taken as told, so each asker is told once more of
    /// what its machines declare, and the file is written anew.
    pub(super) fn beside(runs: &Path, realm: &str) -> Self {
        let file = runs.with_file_name(format!("rather-not-told-{realm}.jsonl"));
        let held = match read(&file) {
            Ok((told, left)) => Held {
                told,
                left,
                ..Held::default()
            },
            Err(why) => {
                said!(
                    "what this node told of the taints its made machines declare can't be \
                     read from {} ({why}), so each is told once more",
                    shown(&file)
                );
                Held {
                    unwritten: true,
                    ..Held::default()
                }
            }
        };
        let held = Mutex::new(held);
        Self { file, held }
    }
}

/// `file` as a line of the log names it, within quotes and escaped.
fn shown(file: &Path) -> String {
    format!("\"{}\"", file.display().to_string().escape_debug())
}

/// What `file` keeps, a line each: the taints told of, and when the
/// record each machine before left was measured. None where it isn't
/// there, and a line that doesn't read as one passed over, so its
/// taint is told of once more. It is read where it is a plain file of
/// [`KEPT_MOST`] bytes at most.
///
/// # Errors
///
/// Where it is there and can't be read so, saying why.
fn read(file: &Path) -> Result<(BTreeSet<Told>, BTreeMap<String, String>), String> {
    let bytes = match crate::plain_file::read_within(file, KEPT_MOST) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err("it holds over a mebibyte".to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(error) => return Err(error.to_string()),
    };
    let (mut told, mut before) = (BTreeSet::new(), BTreeMap::new());
    let lines = bytes.split(|byte| *byte == b'\n');
    for line in lines.filter_map(|line| serde_json::from_slice::<Line>(line).ok()) {
        match line {
            Line::Told(one) => {
                told.insert(one);
            }
            Line::Left {
                machine,
                measured_at,
            } => {
                before.insert(machine, measured_at);
            }
        }
    }
    Ok((told, before))
}

/// Keeps `held` in `file`, whole, so a reader finds what was kept
/// before or what is kept now ([`put_whole`]).
fn keep(file: &Path, held: &Held) -> io::Result<()> {
    let mut lines = String::new();
    for one in &held.told {
        lines.push_str(&serde_json::to_string(one).map_err(io::Error::other)?);
        lines.push('\n');
    }
    for (machine, left) in &held.left {
        let line = serde_json::json!({ "machine": machine, "measured_at": left });
        lines.push_str(&line.to_string());
        lines.push('\n');
    }
    put_whole(file, lines.as_bytes())
}

/// The session a make booked for `asker` names, or why it names none.
fn session(asker: Option<&str>) -> Result<&str, &'static str> {
    match asker {
        Some(made::PERSON) => Err("its make was booked for the person, whom no finding reaches"),
        Some(made::UNKNOWN) | None => Err("its make names no session that asked for it"),
        Some(address) => Ok(address),
    }
}

impl<S: Store> Shared<S> {
    /// Tells whoever each machine this node made was booked for of the
    /// taints it declares that would rather not take work, as each
    /// comes and goes ([`Held::changes`]): one finding an asker a
    /// look, of [`LISTED_MOST`] changes at most, and for a make that
    /// names no session a line of the log a change. One whose finding
    /// can't be sent stays untold, and is told at a later look. What
    /// is told is read from memory and written whole only where it
    /// changed ([`Kept`]); where it can't be written it is written at
    /// each look until it can. The book is asked only while a machine
    /// told of isn't booked, and each trouble is said in the log once.
    ///
    /// What it gives: a made machine that comes to say it lacks
    /// something is heard of by the session that had it made, once,
    /// and once more when it lacks it no longer, whatever asks for its
    /// facts and however often its maker's node is started again.
    pub(super) fn tell_rather_not(&self) {
        let booked: Vec<(String, String, Option<String>)> = {
            let inner = self.lock();
            let booked = inner.booked.iter();
            booked
                .map(|(machine, (place, asker))| (machine.clone(), place.clone(), asker.clone()))
                .collect()
        };
        let kept = &self.rather_not_told;
        let mut held = kept.held.lock().unwrap_or_else(PoisonError::into_inner);
        if booked.is_empty() && held.rests() {
            return;
        }
        let places: Booked<'_> = booked
            .iter()
            .map(|(machine, place, _)| (&**machine, &**place))
            .collect();
        let before = (held.told.clone(), held.left.clone());
        let unbooked = held.names().any(|name| !places.contains_key(name));
        let ends = unbooked.then(|| self.book.ends());
        let made = |machine: &str| {
            let ends = ends.as_ref();
            ends.is_some_and(|ends| ends.until.contains_key(machine) || ends.doubt.of(machine))
        };
        let machines = self.store.machines();
        let records: Records<'_> = machines
            .iter()
            .map(|machine| (machine.name.as_str(), machine))
            .collect();
        let mut troubles = Vec::new();
        held.lets_go(&places, &records, &made);
        held.makes_again(&places, &records);
        let changes = held.changes(&places, &records, &mut troubles);
        let asker = |one: &Changed| {
            let made = booked
                .iter()
                .find(|(machine, ..)| *machine == one.told.machine);
            made.and_then(|(.., asker)| asker.clone())
        };
        let mut by_asker: BTreeMap<Option<String>, Vec<Changed>> = BTreeMap::new();
        for one in changes {
            let listed = by_asker.entry(asker(&one)).or_default();
            if listed.len() < LISTED_MOST {
                listed.push(one);
            }
        }
        for (asker, changes) in by_asker {
            let said = changes.iter().map(Changed::said).collect();
            if let Err(trouble) = self.tell_changed(asker.as_deref(), said) {
                troubles.push(trouble);
                continue;
            }
            for one in changes {
                held.tells(one);
            }
        }
        if held.unwritten || (&held.told, &held.left) != (&before.0, &before.1) {
            held.unwritten = false;
            if let Err(error) = keep(&kept.file, &held) {
                held.unwritten = true;
                let unkept = format!(
                    "what this node told of the taints its made machines declare can't be \
                     kept in {}, so started again it tells of them once more",
                    shown(&kept.file)
                );
                troubles.push((unkept, error.to_string()));
            }
        }
        for (what, why) in &troubles {
            if held.troubles.contains(what) {
                continue;
            }
            if why.is_empty() {
                said!("{what}");
            } else {
                said!("{what}: {why}");
            }
        }
        held.troubles = troubles.into_iter().map(|(what, _)| what).collect();
    }

    /// Tells the session a make booked for `asker` names of `said`, a
    /// line a taint that changed, in one finding, or says each in the
    /// log where it names none ([`session`]).
    ///
    /// # Errors
    ///
    /// Where the finding can't be sent, saying so as the log says it.
    fn tell_changed(&self, asker: Option<&str>, said: Vec<String>) -> Result<(), Trouble> {
        let address = match session(asker) {
            Ok(address) => address,
            Err(nobody) => {
                for line in said {
                    said!("nobody is told that {line}: {nobody}");
                }
                return Ok(());
            }
        };
        let found = format!("{}\n{}", opening(said.len()), said.join("\n"));
        self.tell_found(address, found).map_err(|error| {
            let untold = format!(
                "{} can't be told of the taints that changed on the machines made for it, \
                 and is told at a later look",
                address.escape_debug()
            );
            (untold, error)
        })?;
        said!(
            "told {} of {} taints that changed on the machines made for it",
            address.escape_debug(),
            said.len()
        );
        Ok(())
    }
}
