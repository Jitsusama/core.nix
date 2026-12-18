//! A secret's value the machine that made this one sends, with the
//! one command the person approved for it.
//!
//! On the person's own machine a session never reaches a secret: it
//! asks, he says yes at his login, and the command he was shown runs
//! with the value. A room's session asks the same way
//! ([`super::secret_asks`]), and until 10 December 2026 its command
//! ran at home, where none of the room's work is. So the value
//! crosses once, from the machine that made the room, over the link
//! its key proved, to this node ([`crate::wire::Request::Secret`]),
//! which is to run that command where no session of the room reads
//! the value, and answer what came of it.
//!
//! This node takes one only from the end of its link with the
//! machine that made it, and only where what it names is within its
//! bounds. It has no place yet to run such a command: until it is
//! told one, every value is refused so and let go, overwritten, and
//! nothing is kept or said of it but who sent it and for which want.

use super::Shared;
use crate::store::Store;
use crate::wire::{Reply, Request, Secret};

/// The request `line` says, as a client wrote it. One that names a
/// secret's value where a line says its kind
/// ([`crate::link::secret::named_in`]) is refused in fixed words
/// where it doesn't read, never in the parser's, which may quote it,
/// and its line is overwritten either way. What it gives: no refusal
/// and no log line that says a request's own words says a value.
pub(super) fn request_said(line: String) -> Result<Request, String> {
    if !crate::link::secret::named_in(&line) {
        return serde_json::from_str(&line).map_err(|error| format!("not a request: {error}"));
    }
    let request = serde_json::from_str(&line).map_err(|_| {
        "not a request: a line that named a secret's value didn't read as one, and is quoted \
         nowhere"
            .to_owned()
    });
    crate::hidden::scrub_text(line);
    request
}

/// Whether `handed` is what the end of a link hands a node for the
/// machine it links, each answered by [`Shared::of_an_end`].
pub(super) const fn is_an_ends(handed: &Request) -> bool {
    matches!(
        handed,
        Request::Unbegun(_)
            | Request::SettleAsked(_)
            | Request::LayAheadAsked(_)
            | Request::SettleLanded(_)
            | Request::Secret(_)
            | Request::Stops(_)
            | Request::StartsOf(_)
            | Request::RelayedEnded(_)
            | Request::EndedFrom(_)
            | Request::RegrowFor(_)
    )
}

impl<S: Store> Shared<S> {
    /// Answers what the end of a link hands this node for the machine
    /// it links: an ask after an arrival ([`Self::unbegun`]), an ask
    /// to settle a carry now ([`Self::settle_asked`]) or to lay a
    /// pass ahead ([`Self::lay_ahead_asked`]), an ask to take the
    /// scratch a carry left ([`Self::settle_landed`]), a
    /// secret's value ([`Self::secret`]), a stop's record to keep or
    /// drop ([`Self::stop_kept`]), its starts to stop, resume or
    /// list ([`Self::starts_of`]), the last two asked by the person
    /// of this node too, of another machine; or how the holds of
    /// relayed starts ended, asked ([`Self::relayed_ended`]) or told
    /// ([`Self::ended_from`]); or a regrow that machine's node asks
    /// of a session here ([`Self::regrow_for`]).
    pub(super) async fn of_an_end(&self, handed: Request) -> Reply {
        match handed {
            Request::Unbegun(asked) => self.unbegun(asked).await,
            Request::SettleAsked(asked) => self.settle_asked(asked).await,
            Request::LayAheadAsked(asked) => self.lay_ahead_asked(asked).await,
            Request::SettleLanded(asked) => self.settle_landed(asked).await,
            Request::Secret(given) => self.secret(given).await,
            Request::Stops(asked) => self.stop_kept(asked).await,
            Request::StartsOf(asked) => self.starts_of(asked).await,
            Request::RelayedEnded(asked) => self.relayed_ended(asked).await,
            Request::EndedFrom(told) => self.ended_from(told).await,
            Request::RegrowFor(asked) => self.regrow_for(asked).await,
            _ => Err(
                "only what the end of a link hands a node for its machine is answered so"
                    .to_owned(),
            ),
        }
    }

    /// Takes the value `given` holds, with the command the person
    /// approved for it, or says why it doesn't.
    ///
    /// It is taken only from the end of this node's link with the
    /// machine that sends it, proved as an asker that relays a start
    /// is ([`Self::relays_as_end_of`]), and only where that machine
    /// is the one this node's record says made this machine: a
    /// session's process can say a link's words at this socket, and
    /// a machine beside is no place a person releases a secret. A client
    /// that says no `from` is refused. Then what it names must be within
    /// its bounds ([`Secret::amiss`]). Each refusal is one fixed line that
    /// says nothing the asker chose, and until the asker is proved the log
    /// says nothing of it, since any process that reaches this socket
    /// chooses how often it asks.
    ///
    /// What it gives: a value reaches this node's hands only from
    /// the machine where the person said yes, and is run as that
    /// machine said it, never as a session here did. This node has
    /// no place to run a secret's command yet, so a value that
    /// passes each of these is refused so, and let go overwritten as
    /// this returns.
    pub(super) async fn secret(&self, given: Secret) -> Reply {
        let here = &self.machine;
        let Some(from) = given.from.as_deref() else {
            return Err(format!(
                "{here} takes a secret's value only from the end of its link with the machine \
                 that made it"
            ));
        };
        let (_, claims) = self.judged().await.map_err(|why| {
            format!("who hands it couldn't be judged, so no secret's value is taken: {why}")
        })?;
        if !self.relays_as_end_of(from, &claims).await {
            return Err(format!(
                "{here} takes a secret's value only from the end of its link with the machine \
                 that made it, and this asker isn't proved that end"
            ));
        }
        let maker = (self.shares.as_ref()).and_then(|shares| shares.maker().ok().flatten());
        if maker.as_deref() != Some(from) {
            return Err(format!(
                "{here} takes a secret's value only from the machine that made it, which the \
                 machine that sends this one isn't"
            ));
        }
        if let Some(amiss) = given.amiss() {
            return Err(format!("{here} takes no secret's value sent so: {amiss}"));
        }
        said!(
            "{} sent a secret's value for the session \"{}\" and its want \"{}\", and nothing \
             is run: this node has no place to run a secret's command",
            from.escape_debug(),
            given.session.escape_debug(),
            given.want.escape_debug()
        );
        Err(format!("{here} has no place to run a secret's command"))
    }
}
