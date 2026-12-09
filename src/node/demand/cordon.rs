//! The cordon file `--cordon` names: the one machine a packer would
//! empty, which new work goes to only where no other machine takes it.
//! It is the packer's own file and never the person's taints file
//! (`taints.rs`), which it doesn't read, write or change.
//!
//! Every bound on what the file gives is kept here, whatever wrote it,
//! and the node only holds the file's name and hands this the machines
//! it heard and its own machine's name ([`Cordon::over`]). Its taint
//! only prefers not, so work that only the machine
//! fits still goes there, and none is made in its place; a look easing
//! a machine alone carries no session to it. The node's
//! own machine is never given it. A file naming
//! more than one machine gives nothing, as does one naming what could
//! be no machine's name. One that says it was written
//! more than [`STANDS_FOR`] ago, or more than [`AHEAD_BY_MOST`] past
//! now, gives nothing, so a packer that stopped leaves no machine
//! cordoned. One of another `v`, longer than [`MOST_BYTES`], no plain
//! file, another user's, or one its group or anyone may write gives
//! nothing. And a machine that said nothing of itself is passed over,
//! never held out of reach as the taints file holds it. A file
//! refused, gone or unread fails toward work going on as before:
//! nothing is held between reads but what the journal was last told,
//! since a cordon lost for one placement costs one start on a machine
//! that still takes work, or one session eased onto it. Why a file
//! gives nothing is said in this
//! module's own words, with none of the file's, and where the machine
//! it names is given nothing, the journal says that too.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;

use crate::declared::{Effect, Taint};
use crate::facts;
use crate::link::discovery;
use crate::placement::CORDONED;

/// How long ago a cordon file may say it was written and still stand.
pub const STANDS_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// How far past now a cordon file may say it was written and still
/// stand: its writer and the node read one clock, so only a clock set
/// back between the writing and the read puts it ahead, or a node
/// that stalled between taking its moment and reading the file.
pub const AHEAD_BY_MOST: jiff::SignedDuration = jiff::SignedDuration::from_secs(30);

/// The most bytes a machine's name holds in a cordon file.
pub const MOST_NAME_BYTES: usize = 64;

/// Whether `name` could be a machine's: letters, digits, dashes, dots
/// and underscores, up to [`MOST_NAME_BYTES`] of them. The name is
/// the one word of the file's the journal says, so nothing else a
/// file's writer might put there is ever said. A packer's pass asks
/// it too, so it writes no file this would turn away.
#[must_use]
pub fn names_a_machine(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_NAME_BYTES
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// The most bytes a cordon file holds: one naming a machine is a line.
const MOST_BYTES: u64 = 4096;

/// The version a cordon file says its shape is of, read before the
/// rest so one of another shape is told from one that is broken.
#[derive(Deserialize)]
struct Shape {
    v: u32,
}

/// What a cordon file of `v` 1 says: the moment it was written, and
/// the machines it names. What else it holds is passed over.
#[derive(Deserialize)]
struct Said {
    at: jiff::Timestamp,
    cordoned: Vec<String>,
}

/// The machine the cordon file names now, if it names one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cordoned(Option<String>);

impl Cordoned {
    /// Gives `machine` the cordon's taint beside its own where the file
    /// names it, unless it carries one by that key already, which is
    /// its own word and stands. One that said nothing of itself is
    /// passed over, as a taint rides on what a machine says and a
    /// cordon keeps no machine from work.
    pub fn give(&self, machine: &mut facts::Machine) {
        if self.0.as_deref() != Some(machine.name.as_str()) {
            return;
        }
        let Some(declared) = machine.declared.as_mut() else {
            return;
        };
        if !declared.taints.iter().any(|taint| taint.key == CORDONED) {
            declared.taints.push(Taint {
                key: CORDONED.to_owned(),
                effect: Effect::PreferNot,
                why: "the cordon file names it".to_owned(),
            });
        }
    }
}

/// What `said`, a cordon file's text, names as of `now`.
///
/// # Errors
///
/// Why it names nothing, in words that hold none of the file's, each
/// one of a closed few so a file changing only in what it holds is one
/// reason said once: it doesn't read as a cordon, is of another `v`,
/// says it was written more than [`STANDS_FOR`] before `now` or more
/// than [`AHEAD_BY_MOST`] past it, names more than one machine, or
/// names what could be no machine's name.
fn cordon_said(said: &str, now: jiff::Timestamp) -> Result<Cordoned, String> {
    // Neither what stood there nor where: both are the file's.
    let unread = |_: serde_json::Error| "doesn't read as a cordon".to_owned();
    let shape: Shape = serde_json::from_str(said).map_err(unread)?;
    if shape.v != 1 {
        return Err("is of a `v` this node doesn't read".to_owned());
    }
    let said: Said = serde_json::from_str(said).map_err(unread)?;
    let age = now.duration_since(said.at);
    if age > STANDS_FOR {
        return Err("says it was written more than five minutes ago".to_owned());
    }
    if age < -AHEAD_BY_MOST {
        return Err("says it was written more than 30 seconds past now".to_owned());
    }
    match said.cordoned.as_slice() {
        [] => Ok(Cordoned(None)),
        [one] if names_a_machine(one) => Ok(Cordoned(Some(one.clone()))),
        [_] => Err("names what is no machine's name".to_owned()),
        _ => Err("names more than one machine, where a cordon holds one".to_owned()),
    }
}

/// What the cordon file at `file` names as of `now`, read as the user
/// `me`: refused as the taints file is, where it isn't a plain file, a
/// user other than `me` or root owns it, or its group or anyone may
/// write it, and unread where it holds more than [`MOST_BYTES`].
///
/// # Errors
///
/// Why it names nothing: it isn't there, is refused or can't be read,
/// or says nothing a cordon may ([`cordon_said`]).
fn taken(file: &Path, now: jiff::Timestamp, me: u32) -> Result<Cordoned, String> {
    // A link pointing nowhere is no file gone, so it is read, and
    // refused as one that can't be.
    let gone = matches!(
        std::fs::symlink_metadata(file),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    );
    if gone {
        return Err("isn't there".to_owned());
    }
    let said =
        discovery::read_as(file, MOST_BYTES, me).map_err(|why| format!("can't be read: {why}"))?;
    cordon_said(&said, now)
}

/// Where the machine a cordon file names stands among those the node
/// weighs.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Landing {
    /// Heard saying something of itself, so it is given the taint.
    #[default]
    Lands,
    /// The node's own machine, which it never cordons.
    Own,
    /// No machine heard goes by the name.
    Unheard,
    /// Heard, but it said nothing of itself for a taint to ride on.
    Silent,
}

/// What the journal was last told of the cordon file.
#[derive(Default, PartialEq, Eq)]
struct Told {
    /// Why its last read gave nothing, where one did.
    unread: Option<String>,
    /// The machine its last read named, where it named one.
    named: Option<String>,
    /// Where that machine last stood among those weighed: as given the
    /// taint, till a weighing finds otherwise.
    landing: Landing,
}

impl Told {
    /// Says in the node's journal what a read of `file` found, where
    /// `before` was what it was last told: why it cordons none, the
    /// machine it names, or that it names none now. A file read from
    /// the first that names none is nothing to say, so this is called
    /// only where the two differ.
    fn say(&self, file: &Path, before: &Self) {
        let file = file.display();
        let again = if before.unread.is_some() {
            "is read again and "
        } else {
            ""
        };
        match (&self.unread, &self.named) {
            (Some(why), _) => said!("the cordon file {file} {why}, so it cordons no machine"),
            (None, Some(named)) => said!(
                "the cordon file {file} {again}names {named}, to be given new work only \
                 where no other machine takes it"
            ),
            (None, None) if before.unread.is_some() => {
                said!("the cordon file {file} is read again and names no machine");
            }
            (None, None) => {
                said!("the cordon file {file} names no machine now, so none is cordoned");
            }
        }
    }
}

/// The file `--cordon` names, if any, and what the journal was last
/// told of it.
pub(super) struct Cordon {
    file: Option<PathBuf>,
    told: Mutex<Told>,
}

impl Cordon {
    /// What is held of `file`, before any read of it.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self {
            file,
            told: Mutex::default(),
        }
    }

    /// The machine the file names as of `now` ([`taken`]), read at each
    /// ask as this process's user; none where no file is given. One
    /// refused, gone, unread or naming nothing by its bounds cordons no
    /// machine, and nothing a read before gave is held. Each change in
    /// why it gives nothing, and in the machine it names, is said in
    /// the node's journal once.
    pub(super) fn read(&self, now: jiff::Timestamp) -> Cordoned {
        self.read_as(now, rustix::process::getuid().as_raw())
    }

    /// As [`Self::read`], read as the user `me`.
    fn read_as(&self, now: jiff::Timestamp, me: u32) -> Cordoned {
        let Some(file) = &self.file else {
            return Cordoned::default();
        };
        // Read under the lock, so what the journal is told follows the
        // reads in the order they were made. A panic while holding it
        // leaves what was last told, so carrying on with it is sound.
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let (cordoned, unread) = match taken(file, now, me) {
            Ok(cordoned) => (cordoned, None),
            Err(why) => (Cordoned::default(), Some(why)),
        };
        // Where the machine stood is kept while the file names the same
        // one, so a read changes nothing a weighing said.
        let landing = if told.named == cordoned.0 {
            told.landing
        } else {
            Landing::Lands
        };
        let found = Told {
            unread,
            named: cordoned.0.clone(),
            landing,
        };
        if *told != found {
            found.say(file, &told);
            *told = found;
        }
        cordoned
    }

    /// Gives the machine the file names as of `now` ([`Self::read`]) the
    /// cordon's taint among `machines`, those the node weighs, where
    /// `own` is the node's own machine's name. That one is never given
    /// it, in `machines` or not: a start asked of a cordoned machine's
    /// own node is that node's to place, and still lands there. Where
    /// the machine named is given nothing, as the node's own, as one no
    /// machine heard goes by, or as one that said nothing of itself,
    /// the journal says so once, and once more if it is cordoned after
    /// all, so a line naming a machine never stands for a cordon that
    /// didn't take.
    pub(super) fn over(&self, now: jiff::Timestamp, own: &str, machines: &mut [facts::Machine]) {
        let cordoned = self.read(now);
        let Some(named) = cordoned.0.as_deref() else {
            return;
        };
        let landing = if named == own {
            Landing::Own
        } else {
            let mut landing = Landing::Unheard;
            for one in machines.iter_mut().filter(|one| one.name == named) {
                if one.declared.is_some() {
                    cordoned.give(one);
                    landing = Landing::Lands;
                } else if landing == Landing::Unheard {
                    landing = Landing::Silent;
                }
            }
            landing
        };
        self.landed(named, landing);
    }

    /// Says in the node's journal where the machine `named` stands now,
    /// if that changed since it was last said and the file still names
    /// it.
    fn landed(&self, named: &str, landing: Landing) {
        let Some(file) = &self.file else {
            return;
        };
        let mut told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        if told.named.as_deref() != Some(named) || told.landing == landing {
            return;
        }
        told.landing = landing;
        let file = file.display();
        match landing {
            Landing::Lands => said!("the cordon file {file} names {named}, which is cordoned now"),
            Landing::Own => said!(
                "the cordon file {file} names {named}, this node's own machine, which it \
                 never cordons, so work asked here still lands here"
            ),
            Landing::Unheard => said!(
                "the cordon file {file} names {named}, and no machine heard here goes by \
                 that name, so none is cordoned"
            ),
            Landing::Silent => said!(
                "the cordon file {file} names {named}, which has said nothing of itself \
                 here, so it isn't cordoned"
            ),
        }
    }
}

#[cfg(test)]
mod tests;
