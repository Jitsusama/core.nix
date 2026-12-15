//! A session's entries asked at this node's own socket by a
//! session ([`Entries`] from an asker that is not the person's own
//! login). The node proves which session asks, by the process
//! that asks ([`asker::session_reading`]), and answers it the
//! entries of a session it started, and of no other: one here is
//! judged as an ask made as a session over a link is
//! ([`Shared::asked_the_start_of`]), and one the record shows on
//! another machine is asked of that machine as the session that
//! asks, whose node judges it by its own record and book. An
//! asker the node proves no session for is refused, saying who is
//! read what.
//!
//! Agents ask in numbers no person does, so these asks take none
//! of the person's turns: each session has a few answered at once
//! ([`super::turns::Ones`]), here and over links together, and
//! those this machine's reader answers take turns of the sessions'
//! own beside ([`super::turns::SESSIONS_HERE_AT_ONCE`]). An ask
//! past any of them is refused at once and never waits.

use std::sync::Arc;

use tokio::net::unix::OwnedWriteHalf;

use super::turns::{follows_sessions_here_busy, sessions_here_busy};
use super::{Asking, Begun, Shared, say_on, unasked};
use crate::node::asker;
use crate::store::Store;
use crate::wire::{By, Entries};

impl<S: Store> Shared<S> {
    /// Begins saying the entries `asked` names to the session that
    /// asks them at this node's socket, where an asker `refused`
    /// as the person's own login is proved a session, as
    /// [`Shared::entries_of`] says them to a session proved.
    ///
    /// # Errors
    ///
    /// `refused`, where nothing names the process that asks or it
    /// is judged the person; what [`Shared::held_to_its_asker`]
    /// refuses with; that no session is proved to ask here,
    /// saying who is read what and why none is; and what
    /// [`Shared::entries_of`] refuses the session proved with.
    pub(super) async fn entries_by(
        &self,
        asked: Entries,
        refused: String,
    ) -> Result<Begun, String> {
        let Some(pid) = self.client else {
            return Err(refused);
        };
        let ((by, ..), unlisted) = self.judged_noting().await?;
        if by == By::Person {
            return Err(refused);
        }
        self.held_to_its_asker(pid).await?;
        let proved = self.session_asking().await.map_err(|why| {
            format!(
                "this asker, judged {by}, can't read a session's entries: the person's own \
                 login reads any session's, a session reads those of a session it started, \
                 and no session is proved to ask here: {}",
                asker::Unlisted::beside(why, unlisted.as_ref())
            )
        })?;
        self.entries_of(proved, asked).await
    }

    /// Begins saying the entries `asked` names to the session
    /// `proved` to ask them at one of this node's own sockets. A
    /// session here is judged first
    /// ([`Shared::asked_the_start_of`], asked from no machine), so
    /// an ask the judge refuses takes no turn and is never told to
    /// ask again; a session on another machine is that machine's
    /// to judge, and is asked of it over the link that reaches it
    /// saying which session asks, never as the person's ask, which
    /// that node answers whole. Either holds a turn of its
    /// session's own until its answer is let go, and one read here
    /// a turn of the sessions' at this machine's reader beside. A
    /// follow asked so never stands.
    ///
    /// # Errors
    ///
    /// Where the ask names what is no id ([`unasked`]); what the
    /// judge refuses with; in the words of
    /// [`super::turns::Ones::turn`] while the session has as many
    /// answered as they say; of a session here, in
    /// [`sessions_here_busy`]'s words while as many are being
    /// answered as it says, or [`follows_sessions_here_busy`]'s of
    /// an ask that follows, and where this node was given no
    /// reader; and of one on another machine, naming that machine
    /// and why its link wasn't asked or what its node refused with.
    async fn entries_of(&self, proved: String, asked: Entries) -> Result<Begun, String> {
        unasked(&asked, &self.realm)?;
        let follow = asked.follow;
        if let Some(machine) = self.runs_elsewhere(&asked.session) {
            let turn = self.entering.ones.turn(&proved, follow)?;
            let said = (self.asks.entries(&machine, asked, Some(proved)).await)
                .map_err(|why| format!("that session runs on {machine}: {why}"))?;
            return Ok(Begun {
                machine,
                said,
                turn: Some(turn),
                stands: None,
            });
        }
        self.asked_the_start_of((None, &proved), &asked.session)?;
        let turn = self.entering.ones.turn(&proved, follow)?;
        let (turns, busy): (_, fn() -> String) = if follow {
            (
                &self.entering.follows_sessions_here,
                follows_sessions_here_busy,
            )
        } else {
            (&self.entering.sessions_here, sessions_here_busy)
        };
        let said = self.read_by(asked, turns, busy, false)?;
        Ok(Begun {
            machine: self.machine.clone(),
            said,
            turn: Some(turn),
            stands: None,
        })
    }

    /// The session that asks here, as [`asker::session_reading`]
    /// proves it from the presences here: by its own process, by
    /// the spawner its host said for it, or, as its host's own
    /// child where this node takes the host's word, by the session
    /// it names among those the host proves, which a harness's
    /// tools are told by.
    async fn session_asking(&self) -> Result<String, String> {
        let (claims, processes, hosts) =
            (self.claims(), self.processes.clone(), self.hosts.clone());
        let (logs, spawners) = (self.logs.clone(), Arc::clone(&self.spawners));
        let client = (self.client, self.client_started);
        let look = move || {
            let owners = asker::proved(&claims, &processes, &hosts, &logs)?;
            asker::session_reading(client, &processes, &owners, &claims, &hosts, &spawners)
                .map(|(session, _)| session)
        };
        self.looks.answered("who asks", look).await
    }
}

/// Answers `asked` on the connection it came by at a worker
/// socket, as an ask for entries is answered at the node's own
/// ([`say_on`]): the refusal `asking` holds where no session was
/// proved to ask there, and else what [`Shared::entries_of`] says
/// the session it holds. `begun` is called once, before anything
/// is answered, where the ask is begun, and never of one refused.
pub(in crate::node) async fn hand_on_as<S: Store>(
    shared: &Shared<S>,
    asking: Result<String, String>,
    asked: Entries,
    (lines, writing): (Asking, OwnedWriteHalf),
    begun: impl FnOnce(),
) {
    let said = match asking {
        Ok(session) => shared.entries_of(session, asked).await,
        Err(why) => Err(why),
    };
    if said.is_ok() {
        begun();
    }
    say_on(said, lines, writing).await;
}
