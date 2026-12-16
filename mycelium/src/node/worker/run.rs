//! A run a room's session asks of a room beside its own, or of the
//! machine that made its own ([`maker`]), on the worker socket,
//! since a room's session has no node socket to ask one through. The node places it as it places any run and hands it to
//! the link reaching that room, whose end there judges for itself
//! whether the machine that made it said this room was given the
//! run's quest, or made this room too, and runs it strictly fenced
//! or refuses it in its own words.
//!
//! Only a room's seat asks one: a hold the node itself says it
//! started looser than strict, on a machine whose sessions run as an
//! account of their own and that keeps which machine made it, as a
//! sprout beside is asked ([`sprout::said_looser`]). Anywhere else
//! the far end would take the run as its maker's, or what says the
//! hold's fence and the session's quest would be the asker's to
//! write, so it is refused before any machine is named.
//!
//! Who asks is never what the ask says, as for a sprout
//! ([`super::sprout`]): the kernel names the asking process, the
//! node's own record of the holds names the one it runs below, and
//! the node's own listing names the one session in that hold. The
//! quest is that session's own word, as its presence says, as a
//! lend's is ([`super::lend`]), and never the ask's, so a session
//! asks a run under the quest it says it works on, which the room
//! asked runs it for only where both rooms were given it, and else
//! for no quest, in a scratch it keeps for the asking room alone;
//! one that says none asks no run. The ask carries a room
//! and a command, so nothing a session adds names a folder, a fence,
//! a quest or a need, and it runs nothing on this machine: only a
//! room beside this one, as a sprout may name one
//! ([`sprout::lacking`]), or the machine that made this one, is
//! asked.

use std::sync::Arc;

use serde::Deserialize;
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};

use super::super::{Shared, Vouched, hand_on_run, write};
use super::{Reply, own, sprout};
use crate::declared::Kind;
use crate::placement::{Need, Work};
use crate::share::exchange::Places;
use crate::share::ledger::is_quest;
use crate::store::Store;
use crate::wire::{By, Run};

/// The most bytes of a command a run takes, its words joined by
/// spaces, as a sprout's are measured: what to run, not a file sent
/// as one, nor words without end.
const COMMAND_MOST: usize = 8192;

/// A run as the worker socket takes it: the room beside this one it
/// runs on and its command, nothing else. Any other field refuses the
/// ask, so nothing a session adds can name a folder, a quest, a fence
/// or what else a machine must be.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Running {
    /// The room beside this one it runs on.
    on: String,
    /// The command and its arguments.
    command: Vec<String>,
}

/// Answers a connection whose first ask is the run `asked`, for the
/// process `client`: why it isn't asked, in one line ([`asking`]); or
/// where it runs and then what it says as it goes, each as the node's
/// own socket writes it, until it ends ([`hand_on_run`]). An asker
/// that hangs up, or says anything more on `lines`, stops it.
pub(super) async fn run<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Running,
    lines: Lines<BufReader<OwnedReadHalf>>,
    mut writing: OwnedWriteHalf,
) {
    match asking(shared, client, asked) {
        Ok((node, run)) => hand_on_run(&node, run, lines, writing).await,
        Err(why) => {
            // An asker that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(why)).await;
        }
    }
}

/// The run `asked` of the room beside this one it names, or of the
/// machine that made this one ([`maker::names_it`]), as the node
/// is asked it, and the node as it asks it of itself: for the session
/// in the hold the process `client` runs in, while it is still the
/// one that connected ([`own::asker_hold`]), and for the quest the
/// node's listing of that session says, which goes with the run so
/// the room asked may judge it. It needs that room and nothing else
/// of a machine, names no folder, and is asked as an agent in the
/// agent fence, which is as loose as a hold that may ask one was
/// started, and the room asked runs it strictly fenced whatever this
/// says; one asked of the machine that made this one is asked as a
/// strictly fenced agent's. The hold is held to no count of its runs here: the room
/// asked counts what it runs for this one, and for all the rooms
/// beside it ([`super::super::run_beside`]), and refuses past that
/// in its own words, so a count here would only refuse a run on a
/// room with none of this hold's going.
///
/// # Errors
///
/// In one line, with nothing placed, counted, logged or asked of any
/// machine: where the command is empty or longer than
/// [`COMMAND_MOST`]; where the process runs in no hold here; where
/// that hold is none a room's node itself says it started looser than
/// strict ([`sprout::said_looser`]), which is told nothing of the
/// machines here; where this machine keeps none as having made it,
/// so is no room; where the node lists no one session in the hold;
/// where that session says no quest, or one that is no quest's id;
/// where the room named is none beside this one that a run may name
/// ([`sprout::lacking`]), this machine among them, and isn't the
/// machine that made this one; where it is, and no link here reaches
/// it now.
fn asking<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: Running,
) -> Result<(Shared<S>, Run), String> {
    let Running { on: named, command } = asked;
    if command.is_empty() {
        return Err("nothing to run: name a command".to_owned());
    }
    // Each word and the space before the next, so words of nothing
    // count too.
    if command.iter().map(|word| word.len() + 1).sum::<usize>() > COMMAND_MOST + 1 {
        return Err(format!(
            "a run's command may be {COMMAND_MOST} bytes at most, its words joined by \
             spaces, so nothing was asked"
        ));
    }
    let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
    // Judged before any machine is named, so a hold that asks none is
    // told nothing of the machines here.
    sprout::said_looser(shared, &hold).map_err(|why| {
        format!(
            "{why}, so {hold} asks no run on a room beside {}: only a hold its node says \
             it started looser than strict asks one",
            shared.machine
        )
    })?;
    // A machine keeping none as having made it is no room: one it
    // made would take its run as its maker's, unjudged.
    if matches!(
        shared.shares.as_deref().map(Places::maker),
        None | Some(Ok(None))
    ) {
        return Err(format!(
            "{} keeps no machine as having made it, so it is no room and none stands \
             beside it: {hold} asks no run",
            shared.machine
        ));
    }
    let session = sprout::listed_in(shared, &hold).map_err(|several| {
        if several {
            format!("more than one session is listed in {hold}, so whose run it is can't be told")
        } else {
            format!("no session is listed in {hold}, so no cell is there to ask a run")
        }
    })?;
    let Some(quest) = session.quest.clone() else {
        return Err(format!(
            "{} in {hold} says no quest it works on, and a run asked of a room beside {} \
             names the quest its session works on, so it asks no run",
            session.address, shared.machine
        ));
    };
    if !is_quest(&quest) {
        return Err(format!(
            "{} in {hold} says it works on what is no quest's id, so it asks no run",
            session.address
        ));
    }
    let its_maker = maker::names_it(shared, &hold, &named)?;
    let lacks = if its_maker {
        None
    } else {
        sprout::lacking(shared, &named, sprout::Asks::Run)?
    };
    if let Some((lacks, could_be)) = lacks {
        return Err(format!(
            "{named:?} is no room beside {} that a run here may name, since {lacks}, so \
             {hold} runs nothing there: {could_be}",
            shared.machine
        ));
    }
    // Who asked, where and for which quest: the record of runs keeps
    // the command, as it keeps any run's.
    let which = if its_maker {
        format!(", which made {},", shared.machine)
    } else {
        String::new()
    };
    said!(
        "{} in {hold} asks a run on {named}{which} for {quest}",
        session.address
    );
    let work = Work {
        needs: vec![Need::Machine(named)],
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    };
    let run = Run {
        quest: Some(quest),
        ..crate::run::asked(work, None, command)
    };
    // Asked as the node, vouched for as the session the kernel named,
    // as a sprout is, since no client of the node's own socket asks.
    // Strict where a person's things may be, so placement sends it
    // to no looser ground than it asks as.
    let fence = if its_maker { Kind::Strict } else { Kind::Fence };
    let mut node = shared.clone();
    node.client = None;
    node.client_started = None;
    node.vouched = Some(Arc::new(Vouched {
        by: By::Agent(fence),
        charged: Some(session.id),
        unfenced: None,
        sprouted_from: None,
    }));
    Ok((node, run))
}

mod maker;

#[cfg(test)]
mod tests;
