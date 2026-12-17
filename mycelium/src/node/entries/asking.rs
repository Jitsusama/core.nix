//! A session's entries asked at this node's own socket by a
//! session ([`Entries`] from an asker that is not the person's own
//! login). The node proves which session asks, by the process
//! that asks ([`asker::session_reading`]), and answers it by the
//! fence it runs in ([`Reads`]). A session that runs looser than
//! strictly fenced is read the entries of any session this node's
//! record keeps: the person's sessions of this realm are one
//! network's, and a cell that can't read another's talk can judge
//! none of its work. A strictly fenced session, which
//! may have read a stranger's words, is read those of a session
//! it started, and of no other: one here is judged as an ask made
//! as a session over a link is ([`Shared::asked_the_start_of`]).
//! A session the record shows on another machine is asked of that
//! machine as the session that asks, said looser than strictly
//! fenced where this node judged it so, and that machine's node
//! judges it: read a session it keeps and may send where it is
//! said looser over a link its key proved, and else by its own
//! record and book. An asker the node proves no session for is
//! refused, saying who is read what.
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
use crate::declared::Kind;
use crate::node::asker;
use crate::store::Store;
use crate::wire::{By, Entries};

/// Which sessions' entries a session proved to ask is read here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Reads {
    /// Those of any session this node's record keeps: what a
    /// session that runs looser than strictly fenced is read.
    Any,
    /// Those of a session it started, and of no other
    /// ([`Shared::asked_the_start_of`]): what a strictly fenced
    /// session is read, and one whose fence can't be told.
    ItsStarts,
}

impl Reads {
    /// What an agent judged `by` is read: any session's where it
    /// is judged to run unfenced or in the agent fence, and its
    /// own starts' where it is judged strictly fenced, as an asker
    /// whose fence the node couldn't tell is.
    const fn of(by: By) -> Self {
        match by {
            By::Agent(Kind::None | Kind::Fence) => Self::Any,
            By::Agent(Kind::Strict) | By::Person => Self::ItsStarts,
        }
    }
}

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
                 login reads any session's, a session reads any this node keeps, or only \
                 those it started where it is strictly fenced, and no session is proved to \
                 ask here: {}",
                asker::Unlisted::beside(why, unlisted.as_ref())
            )
        })?;
        self.entries_of((proved, Reads::of(by)), asked).await
    }

    /// Begins saying the entries `asked` names to the session
    /// `proved` to ask them at one of this node's own sockets,
    /// which is read what `reads` says. A session here is judged
    /// first: where the asker is read any session's, that this
    /// node's record keeps the one asked for ([`Self::kept_here`]),
    /// and else that the asker started it
    /// ([`Shared::asked_the_start_of`], asked from no machine). So
    /// an ask the judge refuses takes no turn and is never told to
    /// ask again; a session on another machine is that machine's
    /// to judge, and is asked of it over the link that reaches it
    /// saying which session asks and whether it is read any
    /// session's, never as the person's ask, which that node
    /// answers whole. Either holds a turn of its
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
    async fn entries_of(
        &self,
        (proved, reads): (String, Reads),
        asked: Entries,
    ) -> Result<Begun, String> {
        unasked(&asked, &self.realm)?;
        let follow = asked.follow;
        if let Some(machine) = self.runs_elsewhere(&asked.session) {
            let turn = self.entering.ones.turn(&proved, follow)?;
            let by = crate::link::entries::Asker {
                session: proved,
                looser: reads == Reads::Any,
            };
            let said = (self.asks.entries(&machine, asked, Some(by)).await)
                .map_err(|why| format!("that session runs on {machine}: {why}"))?;
            return Ok(Begun {
                machine,
                said,
                turn: Some(turn),
                stands: None,
            });
        }
        match reads {
            Reads::Any => self.kept_here(&proved, &asked.session)?,
            Reads::ItsStarts => self.asked_the_start_of((None, &proved), &asked.session)?,
        }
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

    /// Whether this node keeps the session `session`: its record
    /// lists one of that id, running or ended, or its record of
    /// holds saw one begin here. A reader reads a log by its id
    /// alone, whatever realm wrote it, and a machine may run a
    /// node of more than one realm over the one account's logs: so
    /// a session read any session's entries is read those of the
    /// sessions this realm's node keeps, and no other id's.
    ///
    /// # Errors
    ///
    /// That this node keeps no session of that id, naming `asker`,
    /// the session asked for and this machine, and ending on whose
    /// quest to ask, as [`Shared::asked_the_start_of`] refuses.
    pub(super) fn kept_here(&self, asker: &str, session: &str) -> Result<(), String> {
        let listed = (self.lock().state.each_session()).any(|one| one.id == session);
        if listed || self.in_holds.hold_of(session).is_some() {
            return Ok(());
        }
        let here = self.machine.as_str();
        Err(format!(
            "session {asker} reads none of session {session}'s entries: {here}'s node keeps \
             no session of that id; ask its hypha for them"
        ))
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
/// the session it holds, read what the [`Reads`] beside it says.
/// `ended` is called once, before anything
/// is answered, and told whether the ask is begun or refused.
pub(in crate::node) async fn hand_on_as<S: Store>(
    shared: &Shared<S>,
    asking: Result<(String, Reads), String>,
    asked: Entries,
    (lines, writing): (Asking, OwnedWriteHalf),
    ended: impl FnOnce(bool),
) {
    let said = match asking {
        Ok(proved) => shared.entries_of(proved, asked).await,
        Err(why) => Err(why),
    };
    ended(said.is_ok());
    say_on(said, lines, writing).await;
}
