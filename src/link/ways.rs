//! The ways a node holds to machines like its own: for each, the
//! address it is dialled at, the key its links are let in by and the
//! key its host answers with. Machines made beside each other link by
//! what their maker's machine tells each of them, so one made while
//! that machine is out of reach links none of its siblings. A node
//! told its machine's own way keeps it with the ways it holds of
//! others, a file a machine under its own folder, and writes them all
//! to one file, where whatever keeps the machine's links and its
//! let-in keys reads them. Nothing here dials or lets anything in: a
//! way is words until what reads the file acts on it.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use jiff::{SignedDuration, Timestamp};

use super::discovery::read_within;
use crate::store::folders::safe;

/// How often a node reads the ways it holds again, as often as it
/// reads the machines it is to link with.
pub const READ_EVERY: Duration = Duration::from_secs(30);

/// How long a way stands unsaid by its own machine: a day, so a machine
/// gone since is dialled and let in no longer than that.
const LAPSES_AFTER: SignedDuration = SignedDuration::from_hours(24);

/// How far ahead of this node's clock a way may be said from. One said
/// from later would outlast its day by as much as its machine's clock
/// ran ahead, or by as much as whoever passed it on chose.
const AHEAD_AT_MOST: SignedDuration = SignedDuration::from_hours(1);

/// How many ways a node holds, its own among them, so what reads its
/// file lets in no more keys than that however many are said.
pub const MOST_HELD: usize = 256;

/// How many bytes a way's file may hold: a way with its line of who
/// said it is under a thousand.
const MOST_SAID: u64 = 4096;

/// How long a key's words may be, which bounds the longest key in use.
const KEY_AT_MOST: usize = 1024;

/// What the line above a way opens with.
const HEARD_FROM: &str = "# heard from ";

/// A way to a machine, as one line says it: `NAME ADDRESS KIND KEY KIND
/// KEY`, the first key the one its links are let in by and the second
/// its host's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// The machine it is a way to.
    machine: String,
    /// The line whole, its address as its numbers are written plainest.
    line: String,
}

impl Way {
    /// The machine this is a way to.
    #[must_use]
    pub fn machine(&self) -> &str {
        &self.machine
    }
}

impl fmt::Display for Way {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.line)
    }
}

impl FromStr for Way {
    type Err = String;

    /// The way `line` says, where it is six words with one space between
    /// each and every word is of its shape, so nothing it says reads as
    /// a line or a word of its own where it is written out.
    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let words: Vec<&str> = line.split(' ').collect();
        let [machine, address, lets_in_kind, lets_in, host_kind, host] = words[..] else {
            return Err("it isn't six words with one space between each".to_owned());
        };
        let machine = safe(machine).map_err(|error| error.to_string())?;
        let address: IpAddr = address
            .parse()
            .map_err(|_| format!("{address:?} is no address in numbers"))?;
        let lets_in = key(lets_in_kind, lets_in)?;
        let host = key(host_kind, host)?;
        Ok(Self {
            machine: machine.to_owned(),
            line: format!("{machine} {address} {lets_in} {host}"),
        })
    }
}

/// The key of the kind `kind` that `words` holds, as its two words,
/// where the kind is a word as SSH names its kinds and the key is in
/// the letters a key is written in.
fn key(kind: &str, words: &str) -> Result<String, String> {
    let named = kind.starts_with(|first: char| first.is_ascii_lowercase())
        && kind.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.' | b'@')
        });
    if !named || kind.len() > KEY_AT_MOST {
        return Err(format!("{kind:?} is no kind of key"));
    }
    let written = !words.is_empty()
        && words.len() <= KEY_AT_MOST
        && words
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='));
    if !written {
        return Err(format!("its {kind} key isn't written as a key is"));
    }
    Ok(format!("{kind} {words}"))
}

/// A way a node holds, with the machine it heard it from and when that
/// way's own machine said it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    /// The way.
    pub way: Way,
    /// The machine this node heard it from: the way's own, or one that
    /// passed it on.
    pub from: String,
    /// When the way's own machine said it, to the second.
    pub at: Timestamp,
}

impl fmt::Display for Heard {
    /// As its file keeps it and the file of every way says it: who it
    /// was heard from and when on one line, the way on the next.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{HEARD_FROM}{} at {}", self.from, self.at)?;
        writeln!(f, "{}", self.way)
    }
}

impl FromStr for Heard {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.strip_suffix('\n').unwrap_or(text);
        let (heard, way) = text
            .split_once('\n')
            .ok_or("it isn't a line of who said it over a line of the way")?;
        let (from, at) = heard
            .strip_prefix(HEARD_FROM)
            .and_then(|heard| heard.split_once(" at "))
            .ok_or("its first line doesn't say who it was heard from and when")?;
        let from = safe(from).map_err(|error| error.to_string())?;
        let at: Timestamp = at
            .parse()
            .map_err(|error| format!("{at:?} is no time: {error}"))?;
        Ok(Self {
            way: way.parse()?,
            from: from.to_owned(),
            at,
        })
    }
}

/// What a node is told of the ways it keeps.
#[derive(Debug)]
pub struct Given {
    /// This machine's name.
    pub machine: String,
    /// The file holding this machine's own way, if it is told one.
    pub own: Option<PathBuf>,
    /// The folder the ways it holds of other machines are kept in, a
    /// file a machine under the machine's name.
    pub folder: PathBuf,
    /// The file it writes every way it holds to, if it is told one.
    pub told: Option<PathBuf>,
}

/// A node's keeping of its ways from one read to the next.
#[derive(Debug)]
struct Keeper {
    /// What it was told.
    given: Given,
    /// What it last said of each file it passed over or couldn't write,
    /// so each is said once for as long as it stands.
    refused: BTreeMap<PathBuf, String>,
    /// The ways it last wrote, each with who it was heard from: the
    /// file is written again only where these differ.
    wrote: Option<Vec<(Way, String)>>,
}

impl Keeper {
    /// Reads this machine's own way and the ways it holds as of `now`,
    /// and writes them where it is told to if they differ from what it
    /// wrote last.
    fn round(&mut self, now: Timestamp) {
        let mut refused = BTreeMap::new();
        let mut held = held_in(&self.given.folder, &self.given.machine, now, &mut refused);
        if let Some(file) = &self.given.own {
            match own(file, &self.given.machine) {
                Ok(way) => held.push(Heard {
                    way,
                    from: self.given.machine.clone(),
                    at: now,
                }),
                Err(why) => {
                    let said = format!(
                        "this machine's own way in {} is passed over: {why}",
                        file.display()
                    );
                    refused.insert(file.clone(), said);
                }
            }
        }
        held.sort_by(|one, other| one.way.machine.cmp(&other.way.machine));
        if let Some(told) = &self.given.told {
            let ways: Vec<_> = held
                .iter()
                .map(|heard| (heard.way.clone(), heard.from.clone()))
                .collect();
            if self.wrote.as_ref() != Some(&ways) {
                match write(told, &held) {
                    Ok(()) => self.wrote = Some(ways),
                    Err(error) => {
                        let said = format!(
                            "the ways this machine holds can't be written to {}: {error}",
                            told.display()
                        );
                        refused.insert(told.clone(), said);
                    }
                }
            }
        }
        for (file, said) in &refused {
            if self.refused.get(file) != Some(said) {
                said!("{said}");
            }
        }
        self.refused = refused;
    }
}

/// This machine's own way, as the file at `file` says it in one line:
/// refused as a links file is where another account could have written
/// it, and where it names another machine than `machine`, since a node
/// says no way but its own as its own.
fn own(file: &Path, machine: &str) -> Result<Way, String> {
    let text = read_within(file, MOST_SAID).map_err(|why| why.to_string())?;
    let way: Way = text.strip_suffix('\n').unwrap_or(&text).parse()?;
    if way.machine != machine {
        return Err(format!(
            "it names {}, and this machine is {machine}",
            way.machine
        ));
    }
    Ok(way)
}

/// The ways of other machines than `machine` kept in `folder` that
/// stand as of `now`, one fewer than a node may hold, the first by
/// name where more are kept, so its own always has a place. A way a
/// day unsaid has its file removed; what the log is to say of any
/// other that isn't held is put in `refused` under its file. A file whose name is no machine's is
/// passed over unsaid, as is one named for this machine, whose way is
/// the one it is told and none it heard.
fn held_in(
    folder: &Path,
    machine: &str,
    now: Timestamp,
    refused: &mut BTreeMap<PathBuf, String>,
) -> Vec<Heard> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| safe(name).is_ok() && name != machine)
        .collect();
    names.sort_unstable();
    let mut held = Vec::new();
    for name in names {
        if held.len() == MOST_HELD - 1 {
            break;
        }
        let file = folder.join(&name);
        match kept(&file, &name, now) {
            Ok(Some(heard)) => held.push(heard),
            Ok(None) => {
                // Gone already, it is as well; kept still, it lapses
                // again at the next read.
                let _ = fs::remove_file(&file);
            }
            Err(why) => {
                let said = format!("the way kept in {} is passed over: {why}", file.display());
                refused.insert(file, said);
            }
        }
    }
    held
}

/// The way the file at `file` keeps for the machine `name` as of `now`,
/// or none where a day has passed since its machine said it.
fn kept(file: &Path, name: &str, now: Timestamp) -> Result<Option<Heard>, String> {
    let heard: Heard = read_within(file, MOST_SAID)
        .map_err(|why| why.to_string())?
        .parse()?;
    if heard.way.machine != name {
        return Err(format!("it names {}", heard.way.machine));
    }
    if heard.at.duration_since(now) > AHEAD_AT_MOST {
        return Err("it is said from more than an hour to come".to_owned());
    }
    Ok((now.duration_since(heard.at) <= LAPSES_AFTER).then_some(heard))
}

/// Writes `held` to `file` whole, beside it and then in its place, so
/// a reader never sees half of them.
fn write(file: &Path, held: &[Heard]) -> io::Result<()> {
    let mut staged = file.as_os_str().to_owned();
    staged.push(".new");
    let text: String = held.iter().map(Heard::to_string).collect();
    fs::write(&staged, text)?;
    fs::rename(&staged, file)
}

/// Keeps the ways the node of `given`'s machine holds: every thirty
/// seconds its own is read again, those a day unsaid lapse, and the
/// file of them all is written again where they changed. It ends only
/// with the node.
pub async fn keep(given: Given) {
    let mut keeper = Keeper {
        given,
        refused: BTreeMap::new(),
        wrote: None,
    };
    loop {
        // To the second, as a way's time is written.
        let now = Timestamp::now();
        let now = Timestamp::from_second(now.as_second()).unwrap_or(now);
        let round = tokio::task::spawn_blocking(move || {
            keeper.round(now);
            keeper
        });
        match round.await {
            Ok(kept) => keeper = kept,
            Err(error) => {
                said!("the ways this machine holds are kept no longer: {error}");
                return;
            }
        }
        tokio::time::sleep(READ_EVERY).await;
    }
}
