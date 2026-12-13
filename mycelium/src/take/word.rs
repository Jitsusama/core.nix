//! A take's word to go onward: which machines it names, how it is
//! written where it crosses a socket or a link, why one is refused, and
//! how it is kept beside the link across the restart a take ends in.
//!
//! A word of one bit would send a build from the machine asked to
//! every machine in its reach, and from each of those to every one in
//! theirs, so a take meant for three could restart every machine that
//! sessions work in. So the word names its machines ([`Onward::To`]),
//! and a machine passes a build on only to those it names. Every
//! machine in reach is asked only in so many words ([`Onward::All`]).
//! The bare word ([`Onward::Bare`]) is what a client or a node from
//! before this still says: asked at a socket it is refused, and heard
//! over a link it goes to no machine. A link's end handed it by its
//! own node answers it there and frames nothing.
//!
//! A take that names machines is never written with the bare word
//! beside them, so an end from before this, which drops the names
//! unread, reads a take of the one machine, and never one to pass to
//! every machine. Each machine such a take reaches is one it named.

use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Kind, Take, told};
use crate::node::demand::{MOST_NAME_BYTES, names_a_machine};

/// The name beside a node's link of the file that keeps the take
/// whose build is on trial, where that take's word names its machines
/// or says every one. A file of its own, and not the link an older
/// node lays ([`super::pointed`]): the build taken may be from before a
/// take named its machines, and reads that link as a word to pass to
/// every machine.
pub(super) const NAMED: &str = "mycelium.onward-to";

/// The sibling that file is written as before it is moved into place.
pub(super) const NAMED_NEXT: &str = ".mycelium.onward-to.new";

/// How many machines a take may name.
pub const MACHINES_MOST: usize = 64;

/// How many bytes a machine's name may be ([`names_a_machine`]).
pub const NAME_MOST: usize = MOST_NAME_BYTES;

/// The most bytes the file that keeps a take's word holds: the most
/// machines at their longest and a build's path, twice over.
const KEPT_MOST: u64 = 16 * 1024;

/// How the stray of that file ends ([`kept`]). It says nothing of a
/// node from before the word, as a link's stray does: no such node
/// writes this file.
const KEPT_TAIL: &str =
    "so its take is read as asking for no passing, and each machine is asked by name";

/// How many of its machines a line of the log names.
const SAID_MOST: usize = 8;

/// Whether a take asks for its build to go onward, and to which machines.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Worded", into = "Worded")]
pub enum Onward {
    /// It doesn't: the take is of the one machine.
    #[default]
    No,
    /// It says so and names no machines, as a client or a node from
    /// before a take named its machines says it. It is read, and never
    /// written by anything here; its build goes to no machine.
    Bare,
    /// To these machines and no others: each that takes the build
    /// and proves it asks those of them beside it, in its reach.
    To(BTreeSet<String>),
    /// To every machine in reach of each machine that takes it, said in
    /// so many words.
    All,
}

/// The fields a take's word is written as.
#[derive(Default, Serialize, Deserialize)]
struct Worded {
    /// The bare word, written only with `to_all`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    onward: bool,
    /// The machines named, written alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    to: Vec<String>,
    /// That every machine is meant.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    to_all: bool,
}

impl From<Worded> for Onward {
    /// Machines named are the word, whatever else stands beside them:
    /// the fewer machines of two readings.
    fn from(said: Worded) -> Self {
        if !said.to.is_empty() {
            Self::To(said.to.into_iter().collect())
        } else if said.to_all {
            Self::All
        } else if said.onward {
            Self::Bare
        } else {
            Self::No
        }
    }
}

impl From<Onward> for Worded {
    fn from(word: Onward) -> Self {
        match word {
            Onward::No => Self::default(),
            Onward::Bare => Self {
                onward: true,
                ..Self::default()
            },
            Onward::To(machines) => Self {
                to: machines.into_iter().collect(),
                ..Self::default()
            },
            // The bare word with it is what a node from before a take
            // named its machines reads, and it reads it as this means.
            Onward::All => Self {
                onward: true,
                to_all: true,
                ..Self::default()
            },
        }
    }
}

impl fmt::Display for Onward {
    /// As a line of the log says it after the build a take names: at
    /// most [`SAID_MOST`] of its machines, and how many more. A line is
    /// written before its take is judged, and on every machine the take
    /// goes on to, so it names only those named as a machine is
    /// ([`names_a_machine`]), and counts the rest: nothing else a
    /// take's asker put there is ever said.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::No => Ok(()),
            Self::Bare => f.write_str(", to go onward, naming no machines"),
            Self::All => f.write_str(", to go onward to every worker machine"),
            Self::To(machines) => {
                let (named, others): (Vec<&str>, Vec<&str>) = machines
                    .iter()
                    .map(String::as_str)
                    .partition(|machine| names_a_machine(machine));
                let said = &named[..named.len().min(SAID_MOST)];
                write!(f, ", to go onward to {}", said.join(", "))?;
                if named.len() > said.len() {
                    write!(f, " and {} more", named.len() - said.len())?;
                }
                match (named.is_empty(), others.len()) {
                    (_, 0) => Ok(()),
                    (true, others) => write!(f, "{others} named as no machine is"),
                    (false, others) => write!(f, ", and {others} named as no machine is"),
                }
            }
        }
    }
}

impl Onward {
    /// Whether a proof passes its build on by this word at all.
    #[must_use]
    pub fn passes(&self) -> bool {
        matches!(self, Self::To(_) | Self::All)
    }

    /// Whether this word names `machine` among those its build goes
    /// onward to, which only a word that names its machines does
    /// ([`Self::To`]): every machine named is one whoever asked chose.
    #[must_use]
    pub fn names(&self, machine: &str) -> bool {
        matches!(self, Self::To(machines) if machines.contains(machine))
    }

    /// Whether a build may be passed on to `machine` by this word.
    #[must_use]
    pub fn reaches(&self, machine: &str) -> bool {
        match self {
            Self::To(machines) => machines.contains(machine),
            Self::All => true,
            Self::No | Self::Bare => false,
        }
    }

    /// Says in the log, of the build at `path` a take with this word
    /// pointed the link at, that the word was bare, where it was: the
    /// build is taken and nothing is laid to pass it on by.
    pub(super) fn said_as_taken(&self, path: &Path) {
        if *self == Self::Bare {
            said!(
                "mycelium: the take of {} asked for it to go onward and named no machines, as \
                 one said to a node from before a take named its machines; it is taken, and \
                 goes to no machine from here",
                path.display()
            );
        }
    }
}

/// Why a build proved goes to no machine where its take's word was bare.
pub(super) const BARE: &str = "its take asked for it to go onward and named no machines, as one \
     said to a node from before a take named its machines, so it goes to none: ask each \
     further machine to take it by name";

/// Why a take asked with the bare word is refused, at a node's socket
/// and by the client that would ask it.
pub const UNNAMED: &str = "a take that goes onward names the machines it may reach, and this \
     names none: say `--onward MACHINE,MACHINE`, each a machine's name, or `--onward-to-all` to \
     have every worker machine in reach of each machine that takes it asked";

/// Why `take` is refused for the word it says, if it is; `linked` is
/// whether it is a take of this machine that says which machine it is
/// asked for, as one a link's end hands on does, and not a client
/// asking for itself or of another machine.
///
/// A harness is proved by nothing a node can tell, nor is pi, so no
/// machine passes either on, and a take of the one machine isn't what
/// was asked. The bare word a client says is refused, since it names no
/// machines, so it never crosses a link from this node; one a link
/// carries is an older node's, which can say no other, and is taken to
/// go nowhere ([`Onward::Bare`]). And machines named past
/// [`MACHINES_MOST`], or as no machine is named, are refused whoever
/// says them, in words that say how many are and none of them.
#[must_use]
pub fn refused(take: &Take, linked: bool) -> Option<String> {
    match &take.onward {
        Onward::No => None,
        Onward::Bare if !linked => Some(UNNAMED.to_owned()),
        _ if take.kind != Kind::Mycelium => Some(format!(
            "{} goes onward to no machine: a worker machine passes on only a build of \
             mycelium, which its own health proves, so ask each machine to take this one",
            if take.kind == Kind::Pi {
                "pi"
            } else {
                "a harness"
            }
        )),
        Onward::Bare | Onward::All => None,
        Onward::To(machines) if machines.len() > MACHINES_MOST => Some(format!(
            "a take names at most {MACHINES_MOST} machines to go onward to, and this names {}",
            machines.len()
        )),
        Onward::To(machines) => {
            let others = machines
                .iter()
                .filter(|machine| !names_a_machine(machine))
                .count();
            (others > 0).then(|| {
                format!(
                    "a take names each machine it goes onward to as a machine is named, in at \
                     most {NAME_MOST} bytes of letters, digits, dashes, dots and underscores; \
                     named otherwise: {others} of the {} this names",
                    machines.len()
                )
            })
        }
    }
}

/// What the file in `links` says of the build at `path` on trial
/// there: the word of its take, where the file holds a take of that
/// build whose word passes it on and that a socket would take
/// ([`refused`]); or what stood there instead, to be said; or none
/// where nothing stands there.
///
/// The file's content says which machines restart, so it is held to
/// what a take asked at a socket is: a word laid there by another hand
/// that names more machines than a take may, or what is no machine's
/// name, is no take's word.
pub(super) fn kept(links: &Path, path: &Path) -> Option<Result<Onward, String>> {
    let word = links.join(NAMED);
    let stood = match read(&word) {
        Ok(read) => judged(&read, path),
        Err(Unread::Absent) => return None,
        Err(Unread::Stood(what)) => Err(what),
    };
    Some(stood.map_err(|what| format!("{} stood as {what}, {KEPT_TAIL}", word.display())))
}

/// The word that what the kept file holds, `read`, says of the build
/// at `path`, or what it is instead, in words that follow `stood as`.
fn judged(read: &[u8], path: &Path) -> Result<Onward, String> {
    match serde_json::from_slice::<Take>(read) {
        Ok(take) if !take.onward.passes() => Err("no take's word".to_owned()),
        Ok(take) if take.path != path => Err(format!(
            "the word of a take of {}, which isn't it",
            told::plain(&take.path.display().to_string())
        )),
        Ok(take) => match refused(&take, false) {
            Some(why) => Err(format!("a word no take is asked with ({why})")),
            None => Ok(take.onward),
        },
        Err(_) => Err("no take's word".to_owned()),
    }
}

/// Why the file a take's word is kept in gives no word.
enum Unread {
    /// Nothing stands there.
    Absent,
    /// What stands there instead, in words that follow `stood as`.
    Stood(String),
}

/// What the file `word` holds, read only where it is a plain file of
/// at most [`KEPT_MOST`] bytes.
///
/// The word was a link, which is read without being followed or
/// opened. A file is opened, so what stands at its name is looked at
/// first and never followed: a link there leads the node nowhere, a
/// pipe there is never waited on, and a file larger than a take's
/// word could be is never read whole. It is opened so too, should
/// something have taken its place between the look and the opening.
fn read(word: &Path) -> Result<Vec<u8>, Unread> {
    use std::io::Read as _;

    use rustix::fs::{Mode, OFlags};

    let unread = |error: &io::Error| match error.kind() {
        io::ErrorKind::NotFound => Unread::Absent,
        _ => Unread::Stood(format!("a file that can't be read ({error})")),
    };
    let plain = |found: &std::fs::Metadata| {
        if !found.is_file() {
            return Err(Unread::Stood("no plain file".to_owned()));
        }
        if found.len() > KEPT_MOST {
            return Err(Unread::Stood(format!(
                "{} bytes, more than the {KEPT_MOST} a take's word is kept in",
                found.len()
            )));
        }
        Ok(())
    };
    plain(&std::fs::symlink_metadata(word).map_err(|error| unread(&error))?)?;
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let opened = rustix::fs::open(word, flags, Mode::empty())
        .map_err(|error| unread(&io::Error::from(error)))?;
    let file = std::fs::File::from(opened);
    plain(&file.metadata().map_err(|error| unread(&error))?)?;
    let mut read = Vec::new();
    // One byte past the most, so a file that grew since says so.
    file.take(KEPT_MOST + 1)
        .read_to_end(&mut read)
        .map_err(|error| unread(&error))?;
    if u64::try_from(read.len()).unwrap_or(u64::MAX) > KEPT_MOST {
        return Err(Unread::Stood(format!(
            "more than the {KEPT_MOST} bytes a take's word is kept in"
        )));
    }
    Ok(read)
}

/// The build the file `word` names as a take's, or none where it
/// reads as no take, or is no file a take's word is read from
/// ([`read`]).
///
/// # Errors
///
/// When nothing stands there.
pub(super) fn names(word: &Path) -> io::Result<Option<PathBuf>> {
    match read(word) {
        Ok(read) => Ok(serde_json::from_slice::<Take>(&read)
            .ok()
            .map(|take| take.path)),
        Err(Unread::Absent) => Err(io::ErrorKind::NotFound.into()),
        Err(Unread::Stood(_)) => Ok(None),
    }
}

/// Keeps in `links` the take of the build of mycelium at `path` whose
/// word is `onward`, where that word passes the build on: written
/// whole beside its place and moved into it, so a node that starts
/// reads all of it or none. What stands at the name it is written as
/// first is taken away and the file made new, so it is written
/// through no link left there.
///
/// # Errors
///
/// When the file can't be written or moved.
pub(super) fn keep(links: &Path, path: &Path, onward: &Onward) -> io::Result<()> {
    if !onward.passes() {
        return Ok(());
    }
    let take = Take {
        kind: Kind::Mycelium,
        path: path.to_owned(),
        onward: onward.clone(),
        named: false,
    };
    let next = links.join(NAMED_NEXT);
    super::pointed::gone(&next)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&next)?;
    file.write_all(&serde_json::to_vec(&take)?)?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    std::fs::rename(&next, links.join(NAMED))
}
