//! Which lines of its own links file a node follows: a way only
//! to a place root's arming file names a machine at, under the
//! note that names that machine, or under the note of a machine
//! that file doesn't name while it names a mark ([`read_borne`]).
//!
//! The file of the ways to the machines a node started
//! ([`super::dials`]) lies in the node's state folder, which a
//! session of the node's own user can write, and a line of it
//! names a program the node runs. The node lays a line for a
//! machine root's file names beside its book, at the place that
//! file says, so discovery takes no other such: each time it reads
//! the file it reads root's too, and a way root's file doesn't bear
//! out is no line of the file as discovery follows it. No arming
//! file, or one not taken, bears out none, and the links those
//! lines held end as a line taken out ends its link.
//!
//! A machine the node started by a mark is one root's file doesn't
//! name ([`super::marked`]), at a place its provider said, and its
//! line stays for as long as root's file names a mark
//! ([`super::dials`]). So while that file names a mark, a way under
//! the note of a machine it names on no line is followed to
//! whatever place it leads: root's file says nothing to hold such
//! a way to. A way under no note, and one under the note of a
//! machine that file does name, is held as above whatever the
//! mark.
//!
//! The program before the place is not judged: a node asks one
//! provider for such machines and discovery isn't told which. What
//! is held is the place and the name, both root's.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use super::super::demand::names_a_machine;
use super::armed::{self, Armed};
use super::dials::STARTED;
use crate::link::discovery;

/// How many places the log was told of are kept, so each is told
/// once: past it they are let go, and one may be told again.
const SAID_MOST: usize = 128;

/// The places the node's log was told a line led to that root's
/// file names no machine at, so each is told once while it stands.
static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// What the links file at `file` says as discovery follows it: as
/// it reads, held to what every links file is
/// ([`discovery::read`]), and, where it is the node's own file of
/// the machines it started, with no way root's arming file doesn't
/// bear out ([`borne_by`]). The log is told once of each place a
/// line so left out led to.
///
/// # Errors
///
/// When the file isn't taken or can't be read, in words.
pub fn read_borne(file: &Path) -> Result<String, String> {
    let said = discovery::read(file)?;
    let folder = file.parent().and_then(Path::file_name);
    let own = file.file_name().is_some_and(|name| name == STARTED)
        && folder.is_some_and(|name| name == "stops-and-starts");
    if !own {
        return Ok(said);
    }
    let (armed, lets) = armed::said_as(Path::new(armed::ARMED_AT), armed::ROOT);
    let (borne, unborne) = borne_by(&said, &armed, lets.mark.is_some());
    let mut told = SAID.lock().unwrap_or_else(PoisonError::into_inner);
    told.retain(|place| unborne.contains(place));
    for place in unborne {
        if told.len() < SAID_MOST && told.insert(place.clone()) {
            said!(
                "follows no line of its own links file to {place}: root's file names no \
                 machine there"
            );
        }
    }
    Ok(borne)
}

/// `said`, the text of a node's own links file, with each way left
/// out that `armed`, root's arming file as it reads now, doesn't
/// bear out, and the places those led to: a way stays where the
/// note above it names a machine that file names beside the book,
/// at the place the way leads to, or, where the file names a mark,
/// `marked`, a machine no line of it names. A note, and a line
/// that is no way to discovery, blank or a comment once trimmed,
/// stays as it is, and each line that stays ends as it ended.
pub(super) fn borne_by(said: &str, armed: &Armed, marked: bool) -> (String, BTreeSet<String>) {
    let names = |machine: &str, place: &str| {
        let Armed::On(may) = armed else {
            return false;
        };
        match may.get(machine) {
            Some(named) => (named.as_ref()).is_some_and(|outside| outside.place == place),
            None => marked && names_a_machine(machine),
        }
    };
    let (mut borne, mut unborne) = (String::new(), BTreeSet::new());
    let mut noted: Option<&str> = None;
    for line in said.split_inclusive('\n') {
        let way = line.trim();
        if let Some(note) = line.strip_prefix("# ") {
            noted = note.split_once(' ').map(|(machine, _)| machine);
        } else if !way.is_empty() && !way.starts_with('#') {
            let place = way.split_once(':').map_or(way, |(_, place)| place);
            if !noted.take().is_some_and(|machine| names(machine, place)) {
                unborne.insert(place.to_owned());
                continue;
            }
        }
        borne.push_str(line);
    }
    (borne, unborne)
}
