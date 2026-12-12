//! How the hold a sprout is asked from stood as this node counted
//! the sprout, for the lane it starts to weigh: how many terminals
//! were joined to it and since when none was, as the hold's own
//! record says, and what the asking session said the person typed,
//! kept only of a process that session's pi started itself. A
//! session's sprout at its worker socket says it
//! ([`super::worker`]), and so does one at the node's own socket,
//! where a machine's sessions run as the node's own account and
//! ask there.
//!
//! At the node's own socket the cell a start counts toward and the
//! hold its asker runs in are two readings: the cell is the nearest
//! session that claims a process on the asker's line, the hold the
//! one whose program that line runs below. A hold's terminals are
//! the one session's it was started for, so the two are taken
//! together only where that hold is one session's alone
//! ([`sessions_within`]): a pi that session started runs in its
//! hold, and so does each session of a pi that hosts several, and
//! neither is told by that hold's terminals.

use std::collections::BTreeSet;
use std::path::Path;

use super::Processes;
use super::asker::Claim;
use super::worker::{asker_record, still_the_asker};
use crate::hold::Held;
use crate::wire::{Asker, Typed};

/// What a node read of the hold a sprout was asked from: how it
/// stood, where its record says, and the line its log is owed where
/// something of it was dropped, which whoever asked for the reading
/// says once the reading is back, on the thread that serves the
/// ask.
pub(super) type Read = (Option<Asker>, Option<String>);

/// How `own`, the hold the process `client` asks a sprout from,
/// stood, as its record says, and what its session says was `typed`
/// ([`Asker`]), kept only where that process is its harness's own
/// ([`its_harness`]). None where the record counts no terminals, as
/// one whose holder is from before the count and left no mark of a
/// join beside it. Whatever is dropped is said in the line beside
/// it, naming the asker as `who` says it, and stops no sprout.
pub(super) fn stood(
    own: &Held,
    who: &str,
    client: (i32, Option<u64>),
    processes: &Processes,
    typed: Option<Typed>,
) -> Read {
    let Some(joined) = own.joined else {
        let too = match typed {
            Some(_) => ", nor of what it said was typed",
            None => "",
        };
        let uncounted = format!(
            "{who} asked a sprout from a hold that counts no terminals joined to it, as one \
             whose holder is from before the count, so nothing is kept of how that hold \
             stood{too}"
        );
        return (None, Some(uncounted));
    };
    let kept = typed.is_none() || its_harness(processes, client);
    let dropped = (!kept).then(|| {
        format!(
            "{who} said what was typed, and none of it is kept: the node can't tell the \
             asking process is one its pi started itself that may still gain privileges, \
             which it can tell of no fenced command, and of no process where the kernel \
             doesn't say; its sprout goes on as one that said nothing typed"
        )
    });
    let asker = Asker {
        joined,
        unjoined_since: own.unjoined_since.clone(),
        typed: typed.filter(|_| kept),
    };
    (Some(asker), dropped)
}

/// How the hold kept in `held` that the process `client` runs in
/// stood ([`stood`]), for a sprout that process asks at the node's
/// own socket, saying what it says was `typed`. None where the node
/// took no process for its asker, as of its own asks, or that
/// process runs in no one hold here or is the one that connected no
/// longer ([`asker_record`]): a sprout from no hold says nothing of
/// one, and what it said was typed is dropped and said so. None
/// too where that hold isn't one session's alone, as `claims`, what
/// the presences standing here say owns each session, tell it
/// ([`sessions_within`]): nothing is kept of how it stood or of
/// what was said typed, and the line beside says so. Where they
/// tell of no session on the asker's line at all it is read as
/// it ever was, since the start then counts toward no cell.
pub(super) fn of_client(
    held: &Path,
    client: Option<(i32, Option<u64>)>,
    (processes, claims): (&Processes, &[Claim]),
    typed: Option<Typed>,
) -> Read {
    let found = client
        .ok_or_else(|| "the node took no process for its asker".to_owned())
        .and_then(|client| Ok((asker_record(held, client, processes)?, client)));
    match found {
        Ok((own, client)) => {
            let who = format!("the asker in {}, at the node's own socket,", own.id);
            match sessions_within(&own, client.0, processes, claims) {
                None | Some(1) => stood(&own, &who, client, processes, typed),
                Some(sessions) => (None, Some(not_its_alone(&who, sessions, typed.is_some()))),
            }
        }
        Err(why) => {
            let dropped = typed.map(|_| {
                format!(
                    "a sprout at the node's own socket said what was typed, and none of it \
                     is kept: {why}; it goes on as one that said nothing typed"
                )
            });
            (None, dropped)
        }
    }
}

/// How many sessions `claims` say are owned by a process on the
/// line of `asker`, itself or a forebear of it, that is the program
/// of the hold `own` or runs below it: one where that hold is one
/// session's alone, which is then the cell the asker's start counts
/// toward ([`super::asker::charged`]), the nearest claimed on that
/// line. More where a pi that session started asks, or a session
/// of a pi that hosts several; nought where the sessions owned on
/// the asker's line are all owned above that hold, as of a hold a
/// session's command started, whose terminals aren't that
/// session's. None where no session here is owned on the asker's
/// line at all: the start then counts toward no cell, of which the
/// node keeps nothing whatever the hold, and says nothing of that.
/// This node's own process is no session's, as everywhere a claim
/// is read. A claim proves nothing, so a session that says no
/// owner is counted by none: this bounds a mistake, and no session
/// set on being taken for another.
fn sessions_within(
    own: &Held,
    asker: i32,
    processes: &Processes,
    claims: &[Claim],
) -> Option<usize> {
    let on_its_line = |owner: i32| {
        u32::try_from(owner) != Ok(std::process::id()) && processes.runs_below(asker, owner)
    };
    let owned: Vec<(&str, i32)> = claims
        .iter()
        .filter_map(|claim| Some((claim.session.as_str(), claim.pid?)))
        .filter(|(_, owner)| on_its_line(*owner))
        .collect();
    if owned.is_empty() {
        return None;
    }
    let below_its_program = |owner: i32| {
        i32::try_from(own.pid).is_ok_and(|program| processes.runs_below(owner, program))
    };
    let within: BTreeSet<&str> = owned
        .into_iter()
        .filter(|(_, owner)| below_its_program(*owner))
        .map(|(session, _)| session)
        .collect();
    Some(within.len())
}

/// The line a node's log is owed of a sprout `who` asked from a
/// hold that `sessions` sessions, more than one or none, are
/// owned in on the asker's line ([`sessions_within`]), which
/// `typed` says whether it said what was typed.
fn not_its_alone(who: &str, sessions: usize, typed: bool) -> String {
    let too = if typed {
        ", nor of what it said was typed"
    } else {
        ""
    };
    format!(
        "{who} asked a sprout from a hold that isn't one session's alone: {sessions} sessions \
         here are owned, as their presences say, by a process on the asker's line in that \
         hold, so whose terminals its count tells of can't be said, and nothing is kept of \
         how that hold stood{too}"
    )
}

/// Whether the process `client`, which asks a sprout, is one its
/// session's pi started by itself and fenced in nothing, as the
/// kernel tells it ([`Processes::started_by_pi_unfenced`]), and is
/// still the process that connected, read after
/// ([`still_the_asker`]). What was typed is kept from such a one
/// alone: a command a session fenced reaches a socket as its
/// harness does, and a model writes its commands, so a claim from
/// one could be of a line no person typed. The name `pi` is any
/// process's to take, so what bounds this is the kernel's word that
/// the asker may still gain privileges, which no fenced command
/// may: where a session's commands run unfenced, a command of its
/// model's passes as its harness does.
fn its_harness(processes: &Processes, client: (i32, Option<u64>)) -> bool {
    processes.started_by_pi_unfenced(client.0) && still_the_asker(client, processes).is_ok()
}
