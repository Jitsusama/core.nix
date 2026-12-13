//! A session's end, said in a hold that starts that session again:
//! held by the node, and not written.
//!
//! A held program that quits unasked is started again at once by
//! its holder ([`crate::hold::holder`]), with the command its hold
//! keeps, and comes up as the session that command names. As it
//! quits, its harness says a presence of the session that says it
//! ended, and hangs up. Written, that end was read by this
//! machine's link as any end is, so every peer read the session as
//! ended, and then as back once the program presented again: for as
//! long as the start took, what was said to it was refused as said
//! to one that ended.
//!
//! So a presence that says its session ended is held on its
//! connection ([`Ended`]), and the presence stands as it was last
//! said, where the session is the one that connection holds already
//! and the hold its process runs in starts that session again
//! ([`starts`]). Its asker is answered as one whose presence was
//! kept. What a hold starts again is what it starts with next: a
//! command named for it where one stands, by its own program or
//! from outside, and only else the one it keeps
//! ([`crate::hold::named::starts_with`]). A session that begins
//! again in place names itself so and quits, and the command a
//! sprout's hold keeps names no session: read by that command
//! alone, such an end was written, and the session read as ended
//! to every machine until what was named presented. A record whose
//! holder has gone vouches for nothing, since
//! [`crate::hold::held`] passes it over. And the end of a session
//! that left for a carry is held nowhere: a session told to carry
//! writes its done file and ends, whoever told it and from which
//! machine, and that end is the carry's own close, which whoever
//! carries it waits on. So an end is written as it is said where
//! its session's done file says it left within [`LEFT_WITHIN`]
//! ([`left_for_a_carry`]).
//!
//! The end is written as it was said ([`Present::ends_as_said`])
//! once nothing vouches for a start:
//!
//! - as a look finds that the hold ended, parked or was asked to
//!   end, or that its holder is gone;
//! - as its connection closes and the presence stands for no hold
//!   ([`Present::leave`]);
//! - as a look finds the hold starts with a command that names that
//!   session no more: its holder keeps a command named in its record
//!   before it takes the naming away, and the look reads the naming
//!   before the record, so none finds neither;
//! - as a look finds that [`UNSAID_AFTER`] has passed since the end
//!   was first said, the wait after which whoever leads a session
//!   that hung up is told so;
//! - as another session presents in the hold where it stands.
//!
//! It is dropped, written nowhere, where the same session presents
//! again in the hold, which takes over what stood
//! ([`Present::take_over`]), or says on the same connection a
//! presence that says no end, or where a presence of another
//! session is kept on that connection in its place, its own let go
//! ([`Present::lets_go_of`]): one the node doesn't keep leaves the
//! end held. The looks are the ones the node
//! already makes ([`Holdings::let_go_ended`]): as what is held here
//! changes, which a holder's start of its program does, and each
//! minute. No clock is added.

use std::fs;
use std::path::Path;

use serde_json::Value;
use tokio::time::Instant;

use super::super::Shared;
use super::stands::wakes;
use super::unsaid::UNSAID_AFTER;
use super::{Holdings, Present, reads};
use crate::carry::through;
use crate::hold::named::starts_with;
use crate::store::Store;

/// How long since a session's done file says it left that its end
/// is taken for its carry's: as long as a carry waits, all told,
/// for its sessions to carry and then to end. A done file older
/// is of a carry that gave the session up or brought it back
/// since, or of one whose close came later than any carry waits,
/// and vouches for no end it says now.
const LEFT_WITHIN: std::time::Duration = through::PATIENCE;

/// The end a connection's session said, held and not written.
pub(super) struct Ended {
    /// The presence that said it, as the node would have written it.
    body: Value,
    /// Since when one is held, by the node's own count of time:
    /// since the first, where the session said it again.
    since: Instant,
}

/// Whether the hold `wake` wakes, kept in `held`, lives: neither
/// parked nor asked to end, its holder running ([`wakes`]).
fn lives(held: &Path, wake: &str) -> bool {
    wakes(held).0.contains(wake)
}

/// Whether the hold `wake` wakes, kept in `held`, starts `session`
/// again: it lives ([`lives`]), and the command it starts with next
/// ([`crate::hold::named::starts_with`]), read once the hold is
/// found among those held, names that session by its whole id
/// ([`crate::hold::turn::names`]).
fn starts(held: &Path, wake: &str, session: &str) -> bool {
    lives(held, wake)
        && crate::hold::held(held)
            .iter()
            .find(|one| crate::hold::wake(held, &one.id).to_str() == Some(wake))
            .and_then(|one| starts_with(held, &one.id))
            .is_some_and(|command| crate::hold::turn::names(&command, session))
}

/// Whether `session` says, by its done file, that it left for a
/// carry within [`LEFT_WITHIN`]: the one in this machine's
/// handover of the quest `body`, its presence, names, under the
/// scratch `shared` keeps, as every reader of one reads it
/// ([`through::left`]). Where that presence names no quest, the
/// one the store keeps of the session names it, since an end may
/// say less than the presence before it. None is read where this
/// node keeps no scratch, or neither names a quest, or the quest
/// or the session is no plain word, since both name the file read.
fn left_for_a_carry<S: Store>(shared: &Shared<S>, session: &str, body: &Value) -> bool {
    let plain = |word: &str| {
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
        !word.is_empty() && word.bytes().all(fits)
    };
    let names = |body: &Value| body.get("quest").and_then(Value::as_str).map(str::to_owned);
    let quest = names(body).or_else(|| {
        let kept = shared.store.presences();
        (kept.iter().find(|kept| kept.session == session)).and_then(|kept| names(&kept.body))
    });
    let (Some(quest), Some(scratch)) = (quest, shared.scratch.as_deref()) else {
        return false;
    };
    if !plain(quest.as_str()) || !plain(session) {
        return false;
    }
    let now = jiff::Timestamp::now();
    let since = now.checked_sub(LEFT_WITHIN).unwrap_or(now);
    let handover = through::handover(scratch, &quest, &shared.hostname);
    through::left(&handover, session, since)
}

impl Holdings {
    /// Settles each end held here ([`Present::settles_end`]), as a
    /// look is made. A held folder that can't be read settles none,
    /// since every hold would read as gone.
    pub(super) fn settle_ends<S: Store>(&self, shared: &Shared<S>) {
        let held: Vec<(u64, i32)> = (self.lock().connections.iter())
            .filter(|(_, connection)| connection.ended.is_some())
            .map(|(id, connection)| (*id, connection.pid))
            .collect();
        if held.is_empty() || fs::read_dir(&shared.held).is_err() {
            return;
        }
        for (id, pid) in held {
            let holds = Present {
                shared,
                holdings: self,
                id,
                pid,
                started: None,
            };
            holds.settles_end();
        }
    }
}

impl<S: Store> Present<'_, S> {
    /// Whether `body`, a presence of `session` as the node would
    /// write it, is held on this connection and not written: it
    /// says the session ended, this connection holds that session
    /// already, and the hold `wake` wakes starts it again
    /// ([`starts`]), and the session left for no carry of late
    /// ([`left_for_a_carry`]), which the log says where it did. Any
    /// other presence of that session drops an end held here, as
    /// does any said while this connection holds none; an end said
    /// again is held since the first, so a program that keeps
    /// saying it is waited on no longer. A presence of another
    /// session than the one this connection holds leaves the end
    /// held, since the node may yet not keep that presence: the end
    /// goes once it is kept ([`Self::lets_go_of`]).
    pub(super) fn holds_end(&self, wake: Option<&str>, session: &str, body: &Value) -> bool {
        let says = body.get("ended").is_some_and(|ended| !ended.is_null());
        let before = self.holdings.of(self.id);
        let ours = before.as_ref().is_some_and(|its| its.session == session);
        let anothers = before.is_some() && !ours;
        let again =
            says && ours && wake.is_some_and(|wake| starts(&self.shared.held, wake, session));
        let carried = again && left_for_a_carry(self.shared, session, body);
        let held = again && !carried;
        if carried {
            // A session may say it as often as it likes while its
            // done file stands, so it is said once a minute.
            let minutes = LEFT_WITHIN.as_secs() / 60;
            reads::told(format!(
                "a worker's presence of {session} said it ended, and that end is not held, \
                 though the hold it ran in lives and starts that session again: its done \
                 file says it left for a carry within the last {minutes} min"
            ));
        }
        if !anothers && let Some(connection) = self.holdings.lock().connections.get_mut(&self.id) {
            let since = (connection.ended.take()).map_or_else(Instant::now, |was| was.since);
            connection.ended = held.then(|| Ended {
                body: body.clone(),
                since,
            });
        }
        if held {
            // A program says it as often as it likes, each time in
            // these words, so it is said once a minute.
            reads::told(format!(
                "a worker's presence of {session} said it ended, and that end is held \
                 and not written: the hold it ran in lives, and starts that session again"
            ));
        }
        held
    }

    /// Lets go of `was`, the session this connection held until a
    /// presence of another was kept in its place: the end held of
    /// it, if any, which is written nowhere, then its lease and its
    /// presence.
    pub(super) fn lets_go_of(&self, was: &str) {
        if let Some(connection) = self.holdings.lock().connections.get_mut(&self.id) {
            connection.ended = None;
        }
        self.unlease(was);
        if let Err(error) = self.shared.store.remove_own_presence(was) {
            said!("a worker's presence of {was} couldn't be let go: {error}");
        }
    }

    /// Writes the end this connection's session said, where one is
    /// held ([`Self::holds_end`]), since nothing vouches for a
    /// start of it now, as `why` says. One held of a session this
    /// connection holds no more, as where the node ended its hold
    /// of it since, is dropped and written nowhere.
    pub(super) fn ends_as_said(&self, why: &str) {
        let held = {
            let mut held = self.holdings.lock();
            (held.connections.get_mut(&self.id)).and_then(|connection| {
                let body = connection.ended.take()?.body;
                let session = connection.holding.as_ref()?.session.clone();
                let its = body.get("session").and_then(Value::as_str) == Some(session.as_str());
                its.then_some((session, body))
            })
        };
        let Some((session, body)) = held else {
            return;
        };
        // One a program brings about as often as it has another
        // session present in its hold, so it is said once a minute.
        let of = format!(
            "the end a worker's presence of {session} said, held while its hold was to \
             start that session again,"
        );
        match self.shared.store.put_own_presence(&session, &body) {
            Ok(()) => reads::told(format!("{of} is written now: {why}")),
            Err(error) => reads::told(format!("{of} couldn't be written: {error}")),
        }
    }

    /// Settles the end held on this connection, if any, as a look
    /// is made: it is written where its hold lives no more, where
    /// that hold starts the session no more ([`starts`]), and where
    /// [`UNSAID_AFTER`] has passed since the end was first said;
    /// and stays held otherwise.
    fn settles_end(&self) {
        let held = {
            let held = self.holdings.lock();
            (held.connections.get(&self.id)).and_then(|connection| {
                let waited = connection.ended.as_ref()?.since.elapsed() >= UNSAID_AFTER;
                let session = connection.holding.as_ref()?.session.clone();
                Some((session, connection.wake.clone(), waited))
            })
        };
        let Some((session, wake, waited)) = held else {
            return;
        };
        let dir = &self.shared.held;
        if !wake.as_ref().is_some_and(|wake| lives(dir, wake)) {
            self.ends_as_said("the hold it ran in has ended, parked or been asked to end");
        } else if !wake.is_some_and(|wake| starts(dir, &wake, &session)) {
            self.ends_as_said("the hold it ran in starts that session no more");
        } else if waited {
            let minutes = UNSAID_AFTER.as_secs() / 60;
            self.ends_as_said(&format!(
                "{minutes} min have passed since it was first said"
            ));
        }
    }
}
