//! Which hold here tends which session a pi host here holds, as each
//! session's tender says its own ([`crate::wire::Request::Tends`]): a
//! session a host runs with no screen of pi's is in no hold by its
//! own process, since its host is, so the light program left in the
//! hold the node started it in says which session it tends, on a
//! connection it keeps. While that connection stands and a presence
//! here names the session hosted, the hold holds the session, as a
//! hold that joins one does ([`crate::mesh::joined_by`]).
//!
//! The hold is never said: the node reads it of the process at the
//! connection's other end, as the kernel names it and its forebears.
//! The word is taken so at the node's own socket and at the worker
//! socket, into one table.
//! The word names and no more. It ends nothing, starts nothing and
//! grants nothing, and what a hold's end does to the session it
//! tends is its tender's to do.
//!
//! The node keeps what tenders said only while it runs, and only
//! while each connection stands, so a tender says its word again to
//! a node that started again.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::io::BufReader;

use super::{Shared, worker, write};
use crate::store::{Presence, Store};
use crate::wire::{Reply, Response, Tends};
use crate::{hold, mesh};

/// How much of a session's name a refusal says back, in bytes: a
/// session's id whole, and no more of a longer plain word, so no
/// refusal is as long as the name.
const SAID_MOST: usize = 36;

/// A tender as the kernel names it at the other end of a connection:
/// its process and, where the machine tells one, when it started.
type Client = (i32, Option<u64>);

/// One tender's word that stands, by the key its connection was given.
#[derive(Debug, Clone)]
struct Tend {
    key: u64,
    hold: String,
    session: String,
}

/// The words that stand, and the key the next is given.
#[derive(Debug, Default)]
struct Kept {
    tends: Vec<Tend>,
    next: u64,
}

/// Which hold tends which session now, one session a hold and one
/// hold a session, so no more stand than this machine has holds.
#[derive(Debug, Default)]
pub(super) struct Standing(Mutex<Kept>);

impl Standing {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        // A panic while it is held leaves the words as they stood
        // before the change that panicked.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps that `hold` tends `session`, answering the key its
    /// connection lets it go by. A later word of the same hold takes
    /// the place of its earlier one, whichever session that named.
    ///
    /// # Errors
    ///
    /// The other hold, where one tends `session` already.
    pub(super) fn tend(&self, hold: &str, session: &str) -> Result<u64, String> {
        let mut kept = self.kept();
        let others = |one: &&Tend| one.session == session && one.hold != hold;
        if let Some(other) = kept.tends.iter().find(others) {
            return Err(other.hold.clone());
        }
        kept.tends.retain(|one| one.hold != hold);
        let key = kept.next;
        kept.next += 1;
        kept.tends.push(Tend {
            key,
            hold: hold.to_owned(),
            session: session.to_owned(),
        });
        Ok(key)
    }

    /// Lets go of the word keyed `key`, whose connection closed. One
    /// a later word of its hold took the place of is gone already.
    pub(super) fn leaves(&self, key: u64) {
        self.kept().tends.retain(|one| one.key != key);
    }

    /// What of `held` tends `presence`'s session: the hold whose
    /// tender's word names it and stands, where the presence is this
    /// machine's and says a pi host holds its session. A word of a
    /// session no such presence names holds nothing.
    pub(super) fn tended_by<'held>(
        &self,
        presence: &Presence,
        held: &'held [hold::Held],
    ) -> Option<&'held hold::Held> {
        let hosted = presence.body.get("hosted").is_some_and(Value::is_object);
        if presence.elsewhere.is_some() || !hosted {
            return None;
        }
        let kept = self.kept();
        let tend = (kept.tends.iter()).find(|one| one.session == presence.session)?;
        held.iter().find(|one| one.id == tend.hold)
    }
}

/// Why `here` takes no word of a session named so.
fn unnamed(here: &str) -> String {
    let most = Tends::SESSION_MOST;
    format!(
        "{here} tends no session named so: a session is named in 1 to {most} bytes of letters, \
         digits, `.`, `_` and `-`. Say the id its presence names it by."
    )
}

/// Why `here` names no hold for `session`: `why` the node finds none
/// its tender runs in.
fn unheld(here: &str, session: &str, why: &str) -> String {
    let session = said(session);
    format!("{here} names no hold for {session}: {why}. Say it from a process a hold here runs.")
}

/// Why `here` names `hold` for no session it tends: `own`, a session
/// of its own, runs in it.
fn holds_its_own(here: &str, hold: &str, own: &str) -> String {
    let own = said(own);
    format!(
        "{here} names {hold} for no session but {own}, which runs in it: a hold that runs a \
         session tends no other. Say it from a hold that runs none."
    )
}

/// Why `here` names no second hold for `session`: `other` tends it.
fn tended_already(here: &str, session: &str, other: &str) -> String {
    let session = said(session);
    format!(
        "{here} keeps {session} tended from {other}, whose tender still stands. End that hold \
         first: `mycelium holds {other} end`."
    )
}

/// Why `here` takes no tender's word on a connection that said a
/// presence first, as a worker socket's may.
pub(super) fn after_a_presence(here: &str) -> String {
    format!(
        "{here} takes a tender's word only as a connection's first line, and this connection \
         said a presence first: say it on a connection of its own"
    )
}

/// `session` as a refusal says it back: its first [`SAID_MOST`] bytes.
fn said(session: &str) -> &str {
    let cut = (0..=session.len().min(SAID_MOST)).rev();
    let end = cut.into_iter().find(|at| session.is_char_boundary(*at));
    &session[..end.unwrap_or(0)]
}

/// What a tender is refused where the node reads no process at the
/// other end of its connection.
const UNTOLD: &str = "its node can't tell which process says it tends it";

impl<S: Store> Shared<S> {
    /// What of `held` holds `presence`'s session here: its own hold,
    /// one that joins it ([`super::held_here::hold_of`]), or one that
    /// tends it ([`Standing::tended_by`]).
    pub(super) fn hold_of<'held>(
        &self,
        presence: &Presence,
        held: &'held [hold::Held],
    ) -> Option<&'held hold::Held> {
        super::held_here::hold_of(presence, held).or_else(|| self.tends.tended_by(presence, held))
    }

    /// Keeps the word that `client`, the process at the other end of
    /// either socket, tends `session`, from the one hold here it runs
    /// in, answering the key its connection lets it go by.
    async fn tended(&self, client: Option<Client>, session: &str) -> Result<u64, String> {
        let here = self.machine.as_str();
        if !Tends::names_one(session) {
            return Err(unnamed(here));
        }
        let Some(client) = client else {
            return Err(unheld(here, session, UNTOLD));
        };
        let (held, processes) = (self.held.clone(), self.processes.clone());
        // Read off the node's serving thread, as a sprout's asker is.
        let read = move || worker::asker_record(&held, client, &processes);
        let record = match tokio::task::spawn_blocking(read).await {
            Ok(read) => read.map_err(|why| unheld(here, session, &why))?,
            Err(_) => return Err(unheld(here, session, UNTOLD)),
        };
        let its = std::slice::from_ref(&record);
        let presences = self.store.presences();
        let runs_there = |one: &&Presence| mesh::held_by(one, its).is_some();
        if let Some(own) = presences.iter().find(runs_there) {
            return Err(holds_its_own(here, &record.id, &own.session));
        }
        (self.tends.tend(&record.id, session))
            .map_err(|other| tended_already(here, session, &other))
    }
}

/// [`keep`] at the node's own socket, whose client the node
/// read as the connection came.
pub(super) async fn be_tending<S: Store>(
    shared: &Shared<S>,
    word: Tends,
    lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    writing: tokio::net::unix::OwnedWriteHalf,
) {
    let client = shared.client.map(|pid| (pid, shared.client_started));
    keep(shared, client, word, lines, writing).await;
}

/// Keeps a tender's word that it tends a session a pi host here
/// holds, until the tender hangs up, judging the sessions again as
/// it comes and as it goes. The hold is the one `client`, the
/// process at the other end, runs in, read once as the word comes: a
/// tender that left its hold since is found at no later read, and
/// its word goes with its connection. The node's own socket and the
/// worker socket both take the word so, into the one table, so a
/// session one tends is refused another whichever each speaks on.
pub(super) async fn keep<S: Store>(
    shared: &Shared<S>,
    client: Option<Client>,
    word: Tends,
    lines: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    mut writing: tokio::net::unix::OwnedWriteHalf,
) {
    let key = match shared.tended(client, &word.session).await {
        Ok(key) => key,
        Err(refused) => {
            // A tender that hung up already hears nothing either way.
            let _ = write(&mut writing, &Reply::Err(refused)).await;
            return;
        }
    };
    shared.judge_sessions_apart();
    if write(&mut writing, &Reply::Ok(Response::Tends))
        .await
        .is_ok()
    {
        // A tender says nothing more on it; its hanging up is its
        // word's end. What it says anyway is read as bytes and
        // dropped, as a join's is.
        let _ = tokio::io::copy(&mut lines.into_inner(), &mut tokio::io::sink()).await;
    }
    shared.tends.leaves(key);
    shared.judge_sessions_apart();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The longest a refusal may be, in characters.
    const LONGEST: usize = 240;

    // A refusal is read on one line of a log and in a tender's own,
    // so each stays under 240 characters whatever the machine, the
    // session and the holds are named, and ends on what to do.
    #[test]
    fn each_refusal_names_its_machine_first_and_stays_under_240_characters() {
        let here = "kestrel-of-a-name-as-long-as-any-is";
        let session = "k".repeat(Tends::SESSION_MOST);
        let hold = "sprout-1796972400000-0badcafe";
        let taken = "the process that asked can't be told from one that took its number since";
        for refusal in [
            unnamed(here),
            unheld(here, &session, UNTOLD),
            unheld(here, &session, taken),
            unheld(
                here,
                &session,
                "this process runs in more than one hold here",
            ),
            holds_its_own(here, hold, &session),
            tended_already(here, &session, hold),
        ] {
            assert!(refusal.starts_with(here), "{refusal}");
            assert!(
                refusal.chars().count() < LONGEST,
                "{} characters: {refusal}",
                refusal.chars().count()
            );
            assert!(
                !refusal.contains(&session),
                "the name isn't said back whole: {refusal}"
            );
        }
    }

    #[test]
    fn one_hold_tends_a_session_and_a_holds_later_word_takes_its_earliers_place() {
        let standing = Standing::default();
        let first = standing.tend("d1", "s-one").expect("the first is kept");
        assert_eq!(
            standing.tend("d2", "s-one"),
            Err("d1".to_owned()),
            "a second hold is refused by the first's name"
        );
        let again = standing.tend("d1", "s-two").expect("its later word");
        assert_ne!(first, again, "a key of its own");
        standing.leaves(first);
        assert_eq!(
            standing.tend("d2", "s-two"),
            Err("d1".to_owned()),
            "the earlier connection's end lets go of nothing the later said"
        );
        assert!(
            standing.tend("d2", "s-one").is_ok(),
            "and the session it named first is free"
        );
        standing.leaves(again);
        assert!(
            standing.tend("d3", "s-two").is_ok(),
            "as the later is, gone"
        );
    }
}
