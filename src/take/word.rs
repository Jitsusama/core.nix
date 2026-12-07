//! A take's word to go onward: which rooms it names, how it is written
//! where it crosses a socket or a link, why one is refused, and how it
//! is kept beside the link across the restart a take ends in.
//!
//! The word was one bit, and a build said to go onward went from the
//! room asked to every room in its reach, and from each of those to
//! every room in theirs: on 7 December 2026 one take meant for three
//! proof rooms restarted six rooms that seats work in. So the word
//! names its rooms ([`Onward::To`]), and a room passes a build on only
//! to rooms it names. Every room in reach is asked only in so many
//! words ([`Onward::All`]). The bare word ([`Onward::Bare`]) is what a
//! client or a node from before this still says: asked at a socket it
//! is refused, and heard over a link it goes to no room.
//!
//! A take that names rooms is never written with the bare word beside
//! them, so an end from before this, which drops the names unread,
//! reads a take of the one machine, and never one to pass to every
//! room. Each room such a take reaches is one it named.

use std::collections::BTreeSet;
use std::fmt;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Kind, Take, told};

/// The name beside a node's link of the file that keeps the take
/// whose build is on trial, where that take's word names its rooms or
/// says every room. A file of its own, and not the link an older node
/// lays ([`super::pointed`]): the build taken may be from before a
/// take named its rooms, and reads that link as a word to pass to
/// every room.
pub(super) const NAMED: &str = "mycelium.onward-to";

/// The sibling that file is written as before it is moved into place.
pub(super) const NAMED_NEXT: &str = ".mycelium.onward-to.new";

/// How many rooms a take may name.
pub const ROOMS_MOST: usize = 64;

/// How many bytes a room's name may be.
pub const NAME_MOST: usize = 255;

/// How many of its rooms a line of the log names.
const SAID_MOST: usize = 8;

/// Whether a take asks for its build to go onward, and to which rooms.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Worded", into = "Worded")]
pub enum Onward {
    /// It doesn't: the take is of the one machine.
    #[default]
    No,
    /// It says so and names no rooms, as a client or a node from
    /// before a take named its rooms says it. It is read, and never
    /// written by anything here; its build goes to no room.
    Bare,
    /// To these rooms and no others: each room that takes the build
    /// and proves it asks those of them beside it, in its reach.
    To(BTreeSet<String>),
    /// To every room in reach of each room that takes it, said in so
    /// many words.
    All,
}

/// The fields a take's word is written as.
#[derive(Default, Serialize, Deserialize)]
struct Worded {
    /// The bare word, written only with `to_all`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    onward: bool,
    /// The rooms named, written alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    to: Vec<String>,
    /// That every room is meant.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    to_all: bool,
}

impl From<Worded> for Onward {
    /// Rooms named are the word, whatever else stands beside them:
    /// the fewer rooms of two readings.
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
            Onward::To(rooms) => Self {
                to: rooms.into_iter().collect(),
                ..Self::default()
            },
            // The bare word with it is what a room from before a take
            // named its rooms reads, and it reads it as this means.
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
    /// most [`SAID_MOST`] of its rooms, and how many more.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::No => Ok(()),
            Self::Bare => f.write_str(", to go onward, naming no rooms"),
            Self::All => f.write_str(", to go onward to every room"),
            Self::To(rooms) => {
                let named: Vec<String> = rooms
                    .iter()
                    .take(SAID_MOST)
                    .map(|room| told::plain(room).chars().take(NAME_MOST).collect())
                    .collect();
                write!(f, ", to go onward to {}", named.join(", "))?;
                match rooms.len().saturating_sub(SAID_MOST) {
                    0 => Ok(()),
                    more => write!(f, " and {more} more"),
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

    /// Whether a build may be passed on to `room` by this word.
    #[must_use]
    pub fn reaches(&self, room: &str) -> bool {
        match self {
            Self::To(rooms) => rooms.contains(room),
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
                "mycelium: the take of {} asked for it to go onward and named no rooms, as one \
                 said to a node from before a take named its rooms; it is taken, and goes to \
                 no room from here",
                path.display()
            );
        }
    }
}

/// Why a build proved goes to no room where its take's word was bare.
pub(super) const BARE: &str = "its take asked for it to go onward and named no rooms, as one said \
     to a node from before a take named its rooms, so it goes to none: ask the take again with \
     its rooms named";

/// Why a take asked with the bare word is refused, at a node's socket
/// and by the client that would ask it.
pub const UNNAMED: &str = "a take that goes onward names the rooms it may reach, and this names \
     none: say `--onward ROOM,ROOM`, each a machine's name, or `--onward-to-all` to have every \
     room in reach of each room that takes it asked";

/// Why `take` is refused for the word it says, if it is; `linked` is
/// whether it is a take of this machine that says which machine it is
/// asked for, as one a link's end hands on does, and not a client
/// asking for itself or of another machine.
///
/// A harness is proved by nothing a node can tell, so no room passes
/// one on, and a take of the one machine isn't what was asked. The
/// bare word a client says is refused, since it names no rooms, so
/// it never crosses a link from this node; one a link carries is an
/// older node's, which can say no other, and is taken to go nowhere
/// ([`Onward::Bare`]). And rooms named past
/// [`ROOMS_MOST`], or by what is no name, are refused whoever says
/// them.
#[must_use]
pub fn refused(take: &Take, linked: bool) -> Option<String> {
    match &take.onward {
        Onward::No => None,
        Onward::Bare if !linked => Some(UNNAMED.to_owned()),
        _ if take.kind == Kind::Harness => Some(
            "a harness goes onward to no machine: a room passes on only a build of mycelium, \
             which its own health proves, so ask each machine to take this one"
                .to_owned(),
        ),
        Onward::Bare | Onward::All => None,
        Onward::To(rooms) if rooms.len() > ROOMS_MOST => Some(format!(
            "a take names at most {ROOMS_MOST} rooms to go onward to, and this names {}",
            rooms.len()
        )),
        Onward::To(rooms) => rooms.iter().find(|room| !is_name(room)).map(|room| {
            format!(
                "a take names each room it goes onward to as a machine is named, in at most \
                 {NAME_MOST} bytes with no space or control character, and {:?} isn't one",
                told::plain(room)
            )
        }),
    }
}

/// Whether `room` is spelled as a machine's name may be.
fn is_name(room: &str) -> bool {
    !room.is_empty()
        && room.len() <= NAME_MOST
        && !room
            .chars()
            .any(|letter| letter.is_control() || letter.is_whitespace())
}

/// What the file in `links` says of the build at `path` on trial
/// there: the word of its take, where the file holds a take of that
/// build whose word passes it on; or what stood there instead, to be
/// said; or none where no file stands.
pub(super) fn kept(links: &Path, path: &Path) -> Option<Result<Onward, String>> {
    let word = links.join(NAMED);
    let read = match std::fs::read(&word) {
        Ok(read) => read,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(_) => Vec::new(),
    };
    let take = serde_json::from_slice::<Take>(&read);
    Some(match take {
        Ok(take) if take.path == path && take.onward.passes() => Ok(take.onward),
        Ok(take) if take.onward.passes() => Err(format!(
            "{} stood as the word of a take of {}, which isn't it",
            word.display(),
            take.path.display()
        )),
        _ => Err(format!("{} stood as no take's word", word.display())),
    })
}

/// The build the file `word` names as a take's, or none where it
/// reads as no take.
///
/// # Errors
///
/// When the file can't be read, as where none stands.
pub(super) fn names(word: &Path) -> io::Result<Option<PathBuf>> {
    let read = std::fs::read(word)?;
    Ok(serde_json::from_slice::<Take>(&read)
        .ok()
        .map(|take| take.path))
}

/// Keeps in `links` the take of the build of mycelium at `path` whose
/// word is `onward`, where that word passes the build on: written
/// whole beside its place and moved into it, so a node that starts
/// reads all of it or none.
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
    };
    let next = links.join(NAMED_NEXT);
    let mut file = std::fs::File::create(&next)?;
    file.write_all(&serde_json::to_vec(&take)?)?;
    file.write_all(b"\n")?;
    file.sync_all()?;
    std::fs::rename(&next, links.join(NAMED))
}
