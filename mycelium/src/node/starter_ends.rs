//! A starter's end asked by another machine's node, and the hold it
//! ends here.
//!
//! A cell that starts a lane on another machine keeps the id of the
//! hold its start landed as, and its machine's node asks that id's
//! end of the machine holding the lane ([`Shared::end_start`]). This
//! node takes the ask only for a hold its own book kept as a start
//! relayed from the asking machine, or as the arrival of a lane a
//! carry brought here whose starter stands on that machine
//! ([`Shared::arrived_started_by`]), and reads nothing further of
//! an ask that fails there.
//!
//! The hold a lane began in doesn't last as long as the lane may.
//! Once this node begins the lane's session again, as a regrow asks
//! or after a boot, the session stands in another hold and nothing
//! is held as the id its starter keeps. So an end asked by a hold
//! nothing is held as is followed, one step, to the hold its
//! session stands in now ([`Shared::stands_since`]), by what this
//! node alone keeps:
//!
//! - that the hold asked held a session, as the node wrote before it
//!   took that hold's line away
//!   ([`super::comes_back::Kept::held_last`]), which names the
//!   session the hold held last;
//! - one line, the node's account's alone to write, that names that
//!   session in a hold lying here: none ends nothing, and neither
//!   does a second;
//! - that the line names no other cell the hold's starter;
//! - and that the book keeps that hold as this node's own bringing
//!   back of the session, a start relayed from nowhere and no
//!   carry's arrival, whose line says the session it brought back
//!   ([`starts::Kept::left_with_no_starter`]), or names the asking
//!   cell its starter by its own reading ([`Shared::started_here`]).
//!
//! A hold the node kept no session of is followed nowhere: it is
//! ended as itself, and refused, where nothing is held as it, in the
//! words that say how it ended.
//!
//! Who started the first hold stays the relaying node's word, as it
//! is of every such end, and is believed no further than that hold:
//! a hold a hand began on the lane's session is the person's, one a
//! carry's arrival began is that carry's, and one another cell's
//! start began is that cell's, so each is refused in words that say
//! which it is and name the session to ask, which ends itself. A
//! follow ends the one hold it leads to, as every end a cell asks
//! ends one hold: nothing that hold sprouted and nothing the hold
//! asked sprouted, and answers of the hold asked, which is the one
//! its asker knows.

use super::comes_back::Line;
use super::{Shared, asker, end_asked, since_unlisted, starts};
use crate::hold;
use crate::store::Store;
use crate::wire::{Reply, Response};

// A starter's end of a lane a carry brought here.
mod arrived;
// A starter's end asks the lane's session for its own words first.
mod words_first;

/// The hold a session stands in since the one a starter's end named
/// ([`Shared::stands_since`]).
struct Since {
    /// The hold it stands in now.
    held: String,
    /// The session's address, as that hold's line says it.
    address: String,
}

impl<S: Store> Shared<S> {
    /// Ends the session held here as `held` for good, as the node of the
    /// linked machine `from` asks for `cell`, whose start that node's book
    /// says it is: only from this node's own process or the person's, as
    /// a link's end is, and only where this node's book let the start go
    /// ahead as relayed from `from` and landed here: an agent's, or the
    /// person's over a link its key proved, as [`Self::relayed_start`]
    /// books it, so no machine ends a start asked here, another
    /// machine's, or one relayed over a link no key proved. A hold
    /// a carry's arrival began is ended too, for the cell its line
    /// says the lane left started by, asked from the machine that
    /// cell stands on ([`Self::arrived_started_by`]). Where
    /// nothing is held as `held`, the hold its session stands in
    /// since is ended in its place, as [`Self::stands_since`] finds
    /// it, and the answer still names `held`. It ends that one hold,
    /// who asked kept beside it ([`end_asked`]), a cell's end as any
    /// other, so what it sprouted lives, and each is said, with its hold,
    /// cell and relaying machine. Its session is asked for its own
    /// words first ([`Self::words_first`]).
    pub(super) async fn end_start(&self, held: &str, from: &str, cell: &str) -> Reply {
        let ((by, ..), unlisted) = self.judged_noting().await?;
        // Taken from the asker a start is booked relayed from
        // ([`Self::relayed_start`]): on a machine no person works on that
        // is any asker, since its sessions ask on the worker socket and
        // only the node's own account reaches this one, as the link's
        // end does; where they run as that account they may signal any
        // hold themselves, so taking their ask gains them nothing. Where a
        // person works, the node's own process and the person's login are
        // taken, as a link's end is, and a start one of them relayed is
        // found below only where a link's key proved the machine it was
        // booked from.
        if !(self.processes.is_unattended() || asker::relays(self.client, by)) {
            said!("{from:?} asked to end {held:?} for {cell:?}, refused: asked by {by}");
            return Err(format!(
                "{} takes a starter's end only where no person works, as from a link's end, \
                 and a person works here, so this asker, judged {by}, isn't taken{}",
                self.machine,
                since_unlisted(unlisted.as_ref())
            ));
        }
        let relayed = self.starts.relayed_from(held, &self.machine);
        let arrived = relayed.as_deref() != Some(from);
        if arrived && !self.arrived_started_by(held, from, cell) {
            said!("{from:?} asked to end {held:?} for {cell:?}, refused: not its start");
            return Err(format!(
                "{} ends {held} for its starter only where it took it as a start \
                 relayed from {from} or as an arrival that starter began, and its book \
                 says neither landed as it",
                self.machine
            ));
        }
        let since = self.stands_since(held, cell).inspect_err(|why| {
            let why = why.escape_debug();
            said!("{from:?} asked to end {held:?} for {cell:?}, refused: {why}");
        })?;
        let ends = since.as_ref().map_or(held, |since| since.held.as_str());
        self.words_first(ends, cell).await;
        let (folder, id) = (self.held.clone(), ends.to_owned());
        let by = hold::end::Asker::Starter(cell.to_owned());
        let ending = tokio::task::spawn_blocking(move || end_asked(&folder, &id, &by, false))
            .await
            .map_err(|error| format!("its end stopped: {error}"))?
            .map_err(|error| {
                said!("{from:?} asked to end {ends:?} for {cell:?}, failed: {error}");
                format!("{ends} didn't end: {error}")
            })?;
        let stood = since.as_ref().map_or_else(String::new, |since| {
            format!(", which {:?} stands in since {held:?}", since.address)
        });
        let whose = if arrived {
            format!("which started it before it arrived here, asked from {from:?}")
        } else {
            format!("whose start {from:?} relayed")
        };
        said!("ended {ends:?}, held here{stood}, for {cell:?}, {whose}");
        Ok(Response::Ended {
            machine: self.machine.clone(),
            held: held.to_owned(),
            ending,
        })
    }

    /// The hold the session of `old`, which this node's book kept as
    /// a start relayed here, stands in since, for its starter `cell`
    /// to end: none where a hold lies here as `old`, and none where
    /// this node kept no session `old` held, so that `old` is ended
    /// or refused as itself, in the words that say how it ended.
    /// It is one step and reads only what this node keeps, by the
    /// terms this file opens with.
    ///
    /// # Errors
    ///
    /// When the session `old` held is kept in no one hold lying
    /// here, or when that hold is another cell's, a hand's or a
    /// carry's arrival's: the refusal, which names this machine
    /// first and ends on who ends it, or on how its session is
    /// asked to end itself.
    fn stands_since(&self, old: &str, cell: &str) -> Result<Option<Since>, String> {
        let lying = hold::held(&self.held);
        if lying.iter().any(|one| one.id == old) {
            return Ok(None);
        }
        let (machine, asks) = (&self.machine[..], cell.escape_debug());
        let kept = self.kept_holds();
        let Some(session) = kept.held_last(old) else {
            return Ok(None);
        };
        let lines = kept.lines().map_err(|error| {
            format!(
                "{machine} can't list the lines it keeps of its holds, so it follows {old} \
                 to no hold and ends nothing for {asks}: {error}. Ask again"
            )
        })?;
        let stands = |line: &&Line| {
            line.session == session
                && lying.iter().any(|one| one.id == line.id)
                && kept.own(&line.id)
        };
        // By their holds' ids, so two are said the same way each time.
        let mut its: Vec<&Line> = lines.iter().filter(stands).collect();
        its.sort_by(|one, other| one.id.cmp(&other.id));
        let Some(line) = its.first() else {
            return Err(format!(
                "{machine} kept that {old} held {}, which it keeps in no hold lying there \
                 now: nothing is left to end for {asks}. `mycelium sessions` says how it \
                 stands",
                session.escape_debug()
            ));
        };
        let (address, now) = (line.address.escape_debug(), &line.id);
        if let Some(other) = its.get(1) {
            return Err(format!(
                "{machine} kept that {old} held {address}, which it keeps in {now} and in \
                 {} now, so it ends neither for {asks}. Ask {address} by a question to end \
                 itself",
                other.id
            ));
        }
        let named = line.starter.as_deref();
        if let Some(other) = named.filter(|starter| !starter.eq_ignore_ascii_case(cell)) {
            let other = other.escape_debug();
            return Err(format!(
                "{machine} kept that {old} held {address}, now in {now}, whose starter its \
                 book names {other}, so it isn't ended for {asks}. {other} ends it, or ask \
                 {address} to end itself"
            ));
        }
        if !self.brought_back_as(now, &session, cell) {
            return Err(format!(
                "{machine} kept that {old} held {address}, now in {now}, which its book \
                 keeps as no bringing back of its own, so no starter of {old} ends it. Ask \
                 {address} by a question to end itself"
            ));
        }
        Ok(Some(Since {
            held: now.clone(),
            address: line.address.clone(),
        }))
    }

    /// Whether this node's book keeps the hold `now` as its own
    /// bringing back of `session`, a start relayed from nowhere and
    /// no carry's arrival whose line says the session it brought
    /// back with no starter, or names `cell` the starter of `now` by
    /// its own reading ([`Self::started_here`]).
    fn brought_back_as(&self, now: &str, session: &str, cell: &str) -> bool {
        let own = |start: starts::Kept| {
            start.relayed_from.is_none()
                && !start.arrives
                && start.left_with_no_starter.as_deref() == Some(session)
        };
        if self.starts.started(now, &self.machine).is_some_and(own) {
            return true;
        }
        let sessions = self.lock().state.sessions();
        self.started_here(now, cell, &sessions)
    }
}
