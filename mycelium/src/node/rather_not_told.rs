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
//! changed, and written whole only as a taint changes or a made
//! machine is let go, so a minute's look that finds nothing changed
//! opens no file. A machine made again under a name is told of as its
//! own. The cordon's key is passed over: the node that empties a
//! machine lays it, and whoever asked for that knows. So is a record
//! that says nothing of what its machine declares, which is no word
//! that a taint went, and so is a machine let go, which is said to
//! have stopped declaring nothing.
//!
//! A make booked for the person, or for no session the node proved,
//! names nobody a finding reaches: the log says each such taint as it
//! changes, once, and why nobody was told.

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

/// A taint that changed since it was last told of.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Changed {
    /// The taint, as it is kept once told.
    told: Told,
    /// Why its machine declares it, where it came to declare it; none
    /// where it has stopped declaring it.
    why: Option<String>,
}

impl Changed {
    /// The change as a finding's line and the log say it. The key and
    /// the why are the machine's own words, so each is said on one line
    /// and between quotes ([`one_line`]).
    fn said(&self) -> String {
        let machine = self.told.machine.escape_debug();
        let key = one_line(&self.told.key);
        match self.why.as_deref() {
            None => format!(
                "{machine} has stopped declaring that it would rather not take work by its \
                 taint {key}"
            ),
            Some(why) if crate::forage::one_line(why).trim().is_empty() => format!(
                "{machine} declares that it would rather not take work, by its taint {key}, \
                 and says no reason"
            ),
            Some(why) => format!(
                "{machine} declares that it would rather not take work, by its taint {key}: {}",
                one_line(why)
            ),
        }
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

/// The most of the file of what was told that is read, in bytes: far
/// past a line for each taint of each machine a node makes, so one
/// grown or put there can't fill the node.
const KEPT_MOST: u64 = 1 << 20;

/// What a node told of the taints its made machines declare: held in
/// memory for as long as it runs, and kept in a file of its realm's
/// own past that, since two realms' nodes keep their state in one
/// folder.
#[derive(Debug)]
pub(super) struct Kept {
    /// Where it is kept, a line a taint.
    file: PathBuf,
    /// Each taint told of as declared.
    told: Mutex<BTreeSet<Told>>,
    /// What the log was last told went wrong with a telling or its
    /// keeping: each look meets the same trouble, and the log says it
    /// once, and once more where it is another.
    trouble: Mutex<String>,
}

impl Kept {
    /// What `realm`'s node, whose runs are kept in `runs`, told, as
    /// its file beside them keeps it (`rather-not-told-<realm>.jsonl`),
    /// read here and at no look after. One that can't be read is said,
    /// and none is taken as told, so each asker is told once more of
    /// what its machines declare.
    pub(super) fn beside(runs: &Path, realm: &str) -> Self {
        let file = runs.with_file_name(format!("rather-not-told-{realm}.jsonl"));
        let told = read(&file).unwrap_or_else(|why| {
            said!(
                "what this node told of the taints its made machines declare can't be read \
                 from {} ({why}), so each is told once more",
                shown(&file)
            );
            BTreeSet::new()
        });
        Self {
            file,
            told: Mutex::new(told),
            trouble: Mutex::default(),
        }
    }

    /// Says `why` in the log where it is not what was last said.
    fn say_once(&self, why: String) {
        let mut said = self.trouble.lock().unwrap_or_else(PoisonError::into_inner);
        if *said != why {
            said!("{why}");
            *said = why;
        }
    }
}

/// `file` as a line of the log names it, within quotes and escaped.
fn shown(file: &Path) -> String {
    format!("\"{}\"", file.display().to_string().escape_debug())
}

/// The keys `machine` declares that would rather not take work, each
/// with its why, the cordon's aside; none where its record says
/// nothing of what it declares.
fn rather_not(machine: &Machine) -> Option<BTreeMap<&str, &str>> {
    let taints = machine.declared.as_ref()?.taints.iter();
    let other = taints.filter(|taint| taint.effect == Effect::PreferNot && taint.key != CORDONED);
    Some(
        other
            .map(|taint| (taint.key.as_str(), taint.why.as_str()))
            .collect(),
    )
}

/// What of `told` still stands, and what changed since: `told` less
/// each line of a machine no longer booked at its place, as `booked`
/// gives each machine's place, and then each key a booked machine of
/// `machines` declares that isn't told ([`rather_not`]), and each told
/// that it has stopped declaring. A booked machine with no record, or
/// whose record says nothing of what it declares, changes nothing.
fn changed(
    told: &BTreeSet<Told>,
    booked: &BTreeMap<&str, &str>,
    machines: &[Machine],
) -> (BTreeSet<Told>, Vec<Changed>) {
    let stands = |one: &&Told| booked.get(one.machine.as_str()) == Some(&one.place.as_str());
    let standing: BTreeSet<Told> = told.iter().filter(stands).cloned().collect();
    let mut changes = Vec::new();
    for machine in machines {
        let (Some(place), Some(declared)) =
            (booked.get(machine.name.as_str()), rather_not(machine))
        else {
            continue;
        };
        let of = |key: &str| Told {
            machine: machine.name.clone(),
            place: (*place).to_owned(),
            key: key.to_owned(),
        };
        for (key, why) in &declared {
            let told = of(key);
            if !standing.contains(&told) {
                let why = Some((*why).to_owned());
                changes.push(Changed { told, why });
            }
        }
        let gone = (standing.iter())
            .filter(|one| one.machine == machine.name && !declared.contains_key(one.key.as_str()));
        changes.extend(gone.map(|one| Changed {
            told: one.clone(),
            why: None,
        }));
    }
    (standing, changes)
}

/// What `file` keeps as told, a line each: none where it isn't there,
/// and a line that doesn't read as one passed over, so its taint is
/// told of once more. It is read where it is a plain file of
/// [`KEPT_MOST`] bytes at most.
///
/// # Errors
///
/// Where it is there and can't be read so, saying why.
fn read(file: &Path) -> Result<BTreeSet<Told>, String> {
    let bytes = match crate::plain_file::read_within(file, KEPT_MOST) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err("it holds over a mebibyte".to_owned()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => return Err(error.to_string()),
    };
    let lines = bytes.split(|byte| *byte == b'\n');
    Ok(lines
        .filter_map(|line| serde_json::from_slice(line).ok())
        .collect())
}

/// Keeps `told` in `file`, whole, so a reader finds what was told
/// before or what is told now ([`put_whole`]).
fn keep(file: &Path, told: &BTreeSet<Told>) -> io::Result<()> {
    let mut lines = String::new();
    for one in told {
        lines.push_str(&serde_json::to_string(one).map_err(io::Error::other)?);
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
    /// comes and goes ([`changed`]): one finding an asker a look, of
    /// [`LISTED_MOST`] changes at most, and for a make that names no
    /// session a line of the log a change. One whose finding can't be
    /// sent stays untold, and is told at a later look. What is told is
    /// read from memory and written whole only where it changed
    /// ([`Kept`]); where it can't be written the log says so once, and
    /// a node started again tells of it once more.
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
        let mut told = kept.told.lock().unwrap_or_else(PoisonError::into_inner);
        if booked.is_empty() && told.is_empty() {
            return;
        }
        let places = booked
            .iter()
            .map(|(machine, place, _)| (&**machine, &**place));
        let (mut standing, changes) = changed(&told, &places.collect(), &self.store.machines());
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
        let mut untroubled = true;
        for (asker, changes) in by_asker {
            let said: Vec<String> = changes.iter().map(Changed::said).collect();
            match session(asker.as_deref()) {
                Ok(address) => {
                    let found = format!("{}\n{}", opening(said.len()), said.join("\n"));
                    if let Err(error) = self.tell_found(address, found) {
                        let why = format!(
                            "{} can't be told of the taints that changed on the machines \
                             made for it, and is told at a later look: {error}",
                            address.escape_debug()
                        );
                        kept.say_once(why);
                        untroubled = false;
                        continue;
                    }
                    said!(
                        "told {} of {} taints that changed on the machines made for it",
                        address.escape_debug(),
                        said.len()
                    );
                }
                Err(nobody) => {
                    for line in said {
                        said!("nobody is told that {line}: {nobody}");
                    }
                }
            }
            for one in changes {
                if one.why.is_some() {
                    standing.insert(one.told);
                } else {
                    standing.remove(&one.told);
                }
            }
        }
        if *told != standing {
            if let Err(error) = keep(&kept.file, &standing) {
                let why = format!(
                    "what this node told of the taints its made machines declare can't be \
                     kept in {}, so started again it tells of them once more: {error}",
                    shown(&kept.file)
                );
                kept.say_once(why);
                untroubled = false;
            }
            *told = standing;
        }
        if untroubled {
            kept.trouble
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
        }
    }
}
