//! What a session on a worker machine asks of a lane its cell
//! sprouted, by the id its sprout was answered: its end
//! (`holds ID end`) and its carry to another machine
//! (`holds ID carry --to MACHINE --why WHY`).
//!
//! Such a session has no node socket, so each goes to the worker
//! socket its node named to it. That node does either only where
//! its own book names the asking cell the lane's starter, and asks
//! it of whichever machine the lane stands on now.

use std::io;

use mycelium::hold;
use mycelium::wire::NO_SUCH_ASK;

use super::{Tree, asked_of_own, asked_wrongly_by, from_before};

/// Where a lane goes and why, as `holds ID carry` says them.
#[derive(clap::Args)]
pub(super) struct Carrying {
    /// For `carry`: the machine the lane goes to.
    #[arg(long, value_name = "MACHINE")]
    to: Option<String>,
    /// For `carry`: why it goes, in a line.
    #[arg(long, value_name = "WHY")]
    why: Option<String>,
}

/// The carry of the lane held as `id` to `to`, for `why`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Carry {
    id: String,
    to: String,
    why: String,
}

impl Carrying {
    /// Refuses these words where they are said and the act isn't a
    /// carry (`carries`).
    pub(super) fn fits(&self, carries: bool) -> Result<(), String> {
        if carries || (self.to.is_none() && self.why.is_none()) {
            return Ok(());
        }
        Err("--to and --why are for holds ID carry".to_owned())
    }

    /// The carry of the lane held as `id` these words ask, or why
    /// they don't fit: it names a lane, never the hold it is asked
    /// from, a machine and a reason.
    pub(super) fn of(&self, id: &str) -> Result<Carry, String> {
        if id == "self" {
            return Err(
                "holds ID carry carries a lane this session sprouted, by the id its sprout \
                 was answered: a session asks its own carry with `mycelium carry HYPHA --to \
                 MACHINE --itself --why WHY`"
                    .to_owned(),
            );
        }
        let (Some(to), Some(why)) = (&self.to, &self.why) else {
            return Err(format!(
                "{id} carry where, and why? `mycelium holds {id} carry --to MACHINE --why WHY`"
            ));
        };
        Ok(Carry {
            id: id.to_owned(),
            to: to.clone(),
            why: why.clone(),
        })
    }
}

/// Asks the worker socket named to this process what `asked` asks
/// of a lane this session's cell sprouted, where it asks that: its
/// end or its carry. None for anything else.
pub(super) fn asked(asked: &Tree) -> Option<io::Result<()>> {
    match asked {
        Tree::End(id, tree) => Some(end_started(id, *tree)),
        Tree::Carry(carry) => Some(carry_started(carry)),
        _ => None,
    }
}

/// What `holds ID carry` is told where no worker socket takes it:
/// only a cell on a worker machine asks one.
pub(super) fn no_worker() -> io::Error {
    asked_wrongly_by(
        "holds ID carry is asked by the cell that sprouted the lane, from the hold it runs in \
         on a worker machine: the person carries a hypha's sessions with `mycelium carry HYPHA \
         --to MACHINE`",
    )
}

/// Ends the lane held as `id` that this session's cell sprouted on a
/// machine beside its own, by asking the worker socket its node named to
/// it, which ends it only where its own book names that cell the
/// start's starter. What `tree` says of the tree is a word of a node's
/// own socket alone, which the worker socket's ask has no place for,
/// so it is refused here and nothing is asked.
fn end_started(id: &str, tree: Option<hold::end::Tree>) -> io::Result<()> {
    if tree.is_some() {
        return Err(asked_wrongly_by(
            "--tree is a word of a node's own socket alone, and a session on a worker machine \
             ends only the lane its own cell sprouted beside: holds ID end, with no --tree",
        ));
    }
    let ask = serde_json::json!({"EndStarted": {"held": id}});
    asked_of_own(&ask, "no lane sprouted beside is ended")
}

/// Has the node ask the machine the lane `carry` names stands on to
/// carry it, by asking the worker socket it named to this process:
/// that machine's node tells the lane's session to carry its work
/// and end, and carries it on. It prints what the node answered, and
/// fails with the node's why where nothing is carried: a node
/// started before it took one says so in words of its own, which
/// this reads as that and says what to do.
fn carry_started(carry: &Carry) -> io::Result<()> {
    let Carry { id, to, why } = carry;
    let ask = serde_json::json!({"CarryStarted": {"held": id, "to": to, "why": why}});
    asked_of_own(&ask, "no lane sprouted beside is carried").map_err(|error| {
        let why = error.to_string();
        if why.starts_with(NO_SUCH_ASK) {
            io::Error::other(from_before::told(
                "took the carry of a lane its starter asks",
                Some(&why),
            ))
        } else {
            error
        }
    })
}
