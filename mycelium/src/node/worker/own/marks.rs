//! The person's marks at a worker socket, as the protocol's The
//! Person's Marks says them.
//!
//! This door proves which connection holds a session's presence and
//! not that its process is the pi: a pi here and the commands it runs
//! are one account in one fence. So a line is said typed only on the
//! connection that holds its session's presence and of that session
//! alone, its mark says `fenced: false` always, and a steer's mark is
//! answered only on the connection that holds a presence going by
//! the address the steer was sent to, and a start's only on the
//! connection that holds the session asked for, which the mark is
//! then bound to. Whether a line was
//! typed is answered to any asker. A line's mark counts against the
//! hold its connection's process runs in, which is what the node
//! proves of an asker here, and against its session where it runs in
//! none.

use super::super::super::Shared;
use super::super::super::marks::{Share, named, within_the_clock};
use super::super::{Asked, Present, Reply, Said};
use super::asker_record;
use crate::store::Store;
use crate::wire::marked::{self, TypedLine, TypedMark, WasStarted, WasSteered};

/// Why a line is marked on no connection that holds no presence.
const NO_PRESENCE: &str = "a line is said typed on the connection that holds its session's \
                           presence, and this one holds none: say `Typed` after that session's \
                           `Presence`";

/// Why a steer's mark is answered on no connection but the one that
/// holds a presence going by `address`.
fn none_goes_by(address: &str) -> String {
    format!(
        "this connection holds no presence that goes by {}, so it is told nothing of a steer \
         sent there: ask on the connection that holds that session's presence",
        named(address)
    )
}

/// Why a start's mark is answered on no connection but the one that
/// holds the presence of `session`.
fn not_held(session: &str) -> String {
    format!(
        "{} isn't the session this connection holds, so it is told nothing of its start: ask \
         on the connection that holds its presence",
        named(session)
    )
}

/// Answers an ask of a mark on a connection that holds no presence:
/// whether a line was typed, to any asker, and each other refused
/// saying where it is asked, one of another shape for its shape
/// first.
pub(in crate::node::worker) fn alone<S: Store>(shared: &Shared<S>, asked: &Asked) -> Reply {
    match asked {
        Asked::Typed(said) => Err(said.0.as_ref().err().map_or(NO_PRESENCE, |why| *why).into()),
        Asked::WasTyped(said) => {
            let asked = said.0.as_ref().map_err(|why| (*why).to_owned())?;
            let mark = (shared.marks).was_typed(&asked.sha, asked.session.as_deref());
            Ok(Said::WasTyped(mark))
        }
        Asked::WasSteered(said) => {
            let asked = said.0.as_ref().map_err(|why| (*why).to_owned())?;
            Err(none_goes_by(&asked.address))
        }
        Asked::WasStarted(said) => {
            let asked = said.0.as_ref().map_err(|why| (*why).to_owned())?;
            Err(not_held(&asked.session))
        }
        _ => Err("only an ask to lay a mark or of one is answered so".to_owned()),
    }
}

impl<S: Store> Present<'_, S> {
    /// Answers an ask of a mark on the connection that holds a
    /// presence: a line of its session said typed, a steer sent to
    /// an address its session goes by asked of, its session's start
    /// asked of, and each other as a connection that holds none is
    /// answered ([`alone`]).
    pub(in crate::node::worker) async fn marks(&self, asked: Asked) -> Reply {
        match asked {
            Asked::Typed(said) => self.typed(said.0?).await,
            Asked::WasSteered(said) => self.was_steered(&said.0?).await,
            Asked::WasStarted(said) => self.was_started(&said.0?).await,
            other => alone(self.shared, &other),
        }
    }

    /// Marks `line` as typed in the session this connection holds,
    /// and in no other. Whether a terminal was joined is read of the
    /// hold the connection's process runs in, where it runs in one
    /// and is still the process that connected.
    async fn typed(&self, line: TypedLine) -> Reply {
        if !within_the_clock(line.at) {
            return Err(marked::AT.to_owned());
        }
        let holding = self.holdings.of(self.id).ok_or(NO_PRESENCE)?;
        if holding.session != line.session {
            return Err(format!(
                "{} isn't the session this connection holds, so no line is marked typed for \
                 it: say `Typed` on the connection that holds its presence",
                named(&line.session)
            ));
        }
        let shared = self.shared;
        let client = (self.pid, self.started);
        let held = asker_record(&shared.held, client, &shared.processes).ok();
        let joined = held.as_ref().and_then(|held| held.joined);
        let share = match held {
            Some(held) => Share::Hold(held.id),
            None => Share::Session(line.session.clone()),
        };
        let mark = TypedMark {
            at: line.at,
            session: line.session,
            machine: shared.machine.clone(),
            joined: joined.map(|joined| joined > 0),
            fenced: false,
        };
        shared.marks.typed(share, line.sha, mark).await;
        Ok(Said::Typed)
    }

    /// Answers the mark of the steer `asked` names, and drops it,
    /// where the presence this connection holds goes by the address
    /// the steer was sent to. A refusal drops no mark.
    async fn was_steered(&self, asked: &WasSteered) -> Reply {
        let goes = self.holdings.of(self.id).is_some_and(|holding| {
            (holding.names.iter()).any(|name| name.eq_ignore_ascii_case(&asked.address))
        });
        if !goes {
            return Err(none_goes_by(&asked.address));
        }
        let mark = (self.shared.marks).was_steered(&asked.address, &asked.name, &asked.sha);
        Ok(Said::WasSteered(mark.await))
    }

    /// Answers the mark of the start that handed its session the
    /// first words `asked` sums, and binds it to that session, where
    /// this connection holds the presence of the session `asked`
    /// names. A refusal binds no mark.
    async fn was_started(&self, asked: &WasStarted) -> Reply {
        let holds =
            (self.holdings.of(self.id)).is_some_and(|holding| holding.session == asked.session);
        if !holds {
            return Err(not_held(&asked.session));
        }
        let mark = (self.shared.marks).was_started(&asked.sha, &asked.session);
        Ok(Said::WasStarted(mark.await))
    }
}
