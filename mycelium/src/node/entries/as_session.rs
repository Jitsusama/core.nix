//! A session's entries asked as a session ([`EntriesAs`]): what a
//! node answers the end of a link that asks them for a session on
//! the machine at the link's other end. A session is read the
//! entries of a session it started, and of no other: the session
//! asked for must have begun in a hold by this node's own record
//! ([`crate::node::ended::sessions_held`]), and this node's book
//! of starts must say the session that asks asked the start that
//! began that hold. Neither step reads what a presence says of
//! which hold a session names: the asker is on another machine,
//! so this judge is all that stands between it and the entries.
//! A session this node carried to the machine that asks is the one
//! that asked at this node's own sockets, by this node's own record
//! of carries and no word of the asker's ([`Shared::carried_to`]).
//!
//! That is of a session the asking machine's node didn't say runs
//! looser than strictly fenced. One it did say so of (`looser`) is
//! read the entries of a session this node keeps, as such a
//! session of this machine is ([`Shared::kept_here`]): the person's
//! sessions of a realm are one network's on whichever of his
//! machines they run, and a cell that reads no other's talk can
//! judge none of its work. The word is another node's, so it is
//! weighed only where the link's key proved that machine and the
//! process that says so here is a link's end
//! ([`Shared::links_end_alone`]): a session that opens this socket
//! can't say it of itself. The realm is the bound: a session this
//! node keeps is of this node's realm, on a quest or on none, and
//! is read by any session of that realm. Only one whose quest says
//! it is none of this realm's stays, the quest naming another
//! realm or keeping its documents home
//! ([`Shared::words_may_leave`]), and a session of another machine
//! is read that one on its own machine alone. The judge keeps why
//! by its day; the refusal says one line for both reasons, so an
//! asker learns nothing of which.

use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::mpsc;

use super::turns::{as_sessions_busy, follows_as_sessions_busy};
use super::{Asking, Begun, Shared, say_on, unasked};
use crate::carry::kept;
use crate::node::document::Road;
use crate::node::starts::Began;
use crate::node::{asker, link_end};
use crate::record::State;
use crate::store::Store;
use crate::wire::{Entered, EntriesAs};

impl<S: Store> Shared<S> {
    /// The entries `asked` asks for as the session it names, as
    /// this machine's reader says them, where the session that
    /// asks started the one asked for
    /// ([`Self::asked_the_start_of`]) and the ask is its maker's to
    /// be answered, judged as an ask made for the person over a
    /// link is ([`Shared::makers_alone`]): a start's line keeps a
    /// machine that relayed it beside the session that asked it
    /// only of a relay taken as its maker's, so no other machine's
    /// ask can name a pair the book keeps. It takes a turn of the
    /// asks made as sessions, which are their own
    /// ([`super::turns::AS_SESSIONS_AT_ONCE`], and
    /// [`super::turns::FOLLOWS_AS_SESSIONS_AT_ONCE`] of those that
    /// follow), so agents' asks take none from the person's, and
    /// a follow asked so never stands. A session its own node said
    /// runs looser than strictly fenced is judged by neither: it
    /// is read a session this node keeps ([`Self::kept_here`])
    /// that no quest says is another realm's or keeps home
    /// ([`Self::words_may_leave`]), over a link whose key proved
    /// its machine ([`Self::links_end_alone`]).
    ///
    /// # Errors
    ///
    /// Where the entries asked are in no ask's shape ([`unasked`]),
    /// in that shape's words; what [`Self::asked_the_start_of`]
    /// refuses with; [`super::recall::ONLY_ITS_MAKER`] of an asker
    /// that named a pair the book keeps and isn't read as its maker's;
    /// of a session said looser, what [`Self::links_end_alone`] and
    /// [`Self::kept_here`] refuse with;
    /// that the session runs on another machine, naming it; of a
    /// session said looser, that what the one asked for wrote
    /// stays on this machine ([`stays_here`]); where
    /// this node was given no reader; and in
    /// [`as_sessions_busy`]'s words while as many are being
    /// answered as it says, or [`follows_as_sessions_busy`]'s of
    /// an ask that follows.
    async fn entries_as(&self, asked: &EntriesAs) -> Result<mpsc::Receiver<Entered>, String> {
        let EntriesAs {
            from,
            asker,
            asked,
            proven,
            made,
            looser,
        } = asked;
        unasked(asked, &self.realm)?;
        if *looser {
            self.links_end_alone(from, *proven).await?;
            self.kept_here(asker, &asked.session)?;
        } else {
            self.asked_the_start_of((Some(from), asker), &asked.session)?;
            self.makers_alone("entries", (from, *proven && *made))
                .await?;
        }
        if let Some(machine) = self.runs_elsewhere(&asked.session) {
            return Err(format!(
                "that session runs on {machine}: a node asked over a link says the entries \
                 of its own machine's sessions alone"
            ));
        }
        if *looser && self.words_may_leave(Road::Entries, &asked.session).is_err() {
            return Err(stays_here(&self.machine, asker, &asked.session));
        }
        let (turns, busy): (_, fn() -> String) = if asked.follow {
            (&self.entering.follows_as_sessions, follows_as_sessions_busy)
        } else {
            (&self.entering.as_sessions, as_sessions_busy)
        };
        let heard = self.read_by(asked.clone(), turns, busy, false)?;
        if *looser {
            // Quoted, since its asker names it.
            let answered = format!(
                "entries: a session of {from:?} that its node says runs looser than \
                 strictly fenced is answered what this machine's sessions wrote; said once"
            );
            if self.untold.first(&answered) {
                said!("{answered}");
            }
        } else {
            self.makers_answered("entries", from);
        }
        Ok(heard)
    }

    /// Whether what says a session of `from` runs looser than
    /// strictly fenced is a link's word to weigh: `proven`, the
    /// link's end saying its key proved `from`, said by a process
    /// that may speak as a link's end and is still the one that
    /// connected ([`Shared::held_to_its_asker`]). Where a person
    /// works that is the node's own process or one judged the
    /// person's, as a link's end is ([`asker::relays`]); where none
    /// does every asker is judged an agent's, so it is one that
    /// speaks for a link ([`link_end::speaks_for_a_link`]), which
    /// no session or fenced process is, and only where sessions
    /// run as an account of their own, so none of them opens this
    /// socket to say the word. It asks nothing of which machine
    /// made which: any machine a link's key proved is one of the
    /// person's in this realm.
    ///
    /// # Errors
    ///
    /// [`ONLY_A_LINK`] from any other asker, and of a link no key
    /// proved, the log saying once that one was refused; what
    /// [`Shared::held_to_its_asker`] refuses with; or that who
    /// asks couldn't be told.
    async fn links_end_alone(&self, from: &str, proven: bool) -> Result<(), String> {
        let ((by, claims, _), _) = self.judged_noting().await?;
        let speaks = if self.processes.is_unattended() {
            let (client, began) = (self.client, self.client_started);
            self.starts_apart
                && link_end::speaks_for_a_link(client, began, &claims, &self.processes)
        } else {
            asker::relays(self.client, by)
        };
        let Some(asker) = self.client.filter(|_| proven && speaks) else {
            // Quoted, since its asker names it.
            let refused = format!(
                "entries: refused an asker that said a session of {from:?} runs looser \
                 than strictly fenced: {ONLY_A_LINK}; said once"
            );
            if self.untold.first(&refused) {
                said!("{refused}");
            }
            return Err(ONLY_A_LINK.to_owned());
        };
        self.held_to_its_asker(asker).await
    }

    /// Whether the session `asker` started `session` here, asking
    /// from the machine `from` or, where that is none, at this
    /// node's own sockets. The hold `session` began in is the one
    /// this node's own record says is for it
    /// ([`crate::node::ended::sessions_held::SessionsHeld::hold_of`]):
    /// the node saw it begin there, or the hold's command names
    /// it, and a presence written under an older id moves nothing.
    /// Who asked the start that began that hold is the book's word
    /// ([`crate::node::starts::Starts::began_as_by`]), held as a
    /// pair: an id alone is another machine's word, and the book
    /// keeps the machine that relayed a start beside the session
    /// that machine's node proved asked it. The book says who
    /// started a hold, never which session in it that start began,
    /// so a hold the record gives more than one session, and a
    /// conversation a host runs, which no start began, are read to
    /// no session. That record is kept only where sessions run as
    /// another account than this node, so on any other machine no
    /// session is read to another. A session this node carried to
    /// the machine it asks from is judged as the one that asked
    /// here ([`Self::began_for`]).
    ///
    /// # Errors
    ///
    /// That this node saw `session` begin in no hold; that it
    /// reads it as a host's conversation; that it keeps more than
    /// one session in that hold; that its book of starts says
    /// another asked the start of that hold ([`Began::ByAnother`]);
    /// or that the book keeps no word of who did
    /// ([`Began::NotKnown`]). Each names the session that asks,
    /// the session asked for and this machine, and ends on whose
    /// quest to ask.
    pub(super) fn asked_the_start_of(
        &self,
        asking: (Option<&str>, &str),
        session: &str,
    ) -> Result<(), String> {
        let (from, asker) = asking;
        let here = self.machine.as_str();
        let why = match self.in_holds.hold_of(session) {
            None => "node saw it begin in no hold",
            Some((_, true)) => "node reads it as a host's conversation, which no start began",
            Some((held, _)) if !self.in_holds.sits_alone(session, &held) => {
                "node keeps more than one session in its hold, begun by one start"
            }
            Some((held, _)) => match self.began_for((from, asker), (here, &held)) {
                Began::ByIt => return Ok(()),
                Began::ByAnother => "book of starts says another asked its start",
                Began::NotKnown => "book of starts keeps no word of who started it",
            },
        };
        Err(format!(
            "session {asker} reads none of session {session}'s entries: {here}'s {why}; ask \
             its quest for them"
        ))
    }

    /// What the book says of whether `asker`, asking from `from`,
    /// asked the start that began `hold`
    /// ([`crate::node::starts::Starts::began_as_by`]), a session
    /// this node carried to `from` judged as the one that asked at
    /// this node's own sockets ([`Self::carried_to`]). A cell that
    /// started a session here and is carried to the machine that
    /// made this one asks from there, and the book keeps that it
    /// asked here: the carry is this node's own word that the two
    /// are one session. Only where the book says another asked is
    /// the record of carries read, once, and the answer is still
    /// the book's: a start another session asked stays another's.
    fn began_for(&self, (from, asker): (Option<&str>, &str), hold: (&str, &str)) -> Began {
        let said = self.starts.began_as_by((from, asker), hold);
        match from {
            Some(from) if said == Began::ByAnother && self.carried_to(asker, from) => {
                self.starts.began_as_by((None, asker), hold)
            }
            _ => said,
        }
    }

    /// Whether this node carried `session` to the machine `to` and
    /// reads it as there still, by its own record alone: the newest
    /// carry it keeps of that session went from this machine to
    /// `to`, named in any case, is kept as failed at no step
    /// ([`kept::failed_at`]), and no session of that id runs here.
    /// A carry's line is kept as its session is told to leave, so
    /// one whose session runs here yet, or came back, speaks for no
    /// far session. A record that can't be read keeps none.
    fn carried_to(&self, session: &str, to: &str) -> bool {
        let carries = kept::read(&self.carries, jiff::Timestamp::MIN).unwrap_or_default();
        let newest = (carries.into_iter()).find(|carry| carry.said("session") == session);
        let went = newest.is_some_and(|carry| {
            carry.said("from") == self.machine
                && carry.said("to").eq_ignore_ascii_case(to)
                && kept::failed_at(&carry).is_none()
        });
        let here = |one: &crate::record::Session| {
            one.id == session
                && one.machine == self.machine
                && matches!(one.state, State::Busy | State::Idle)
        };
        went && !self.lock().state.each_session().any(here)
    }
}

/// What an ask that says its session runs looser than strictly
/// fenced is refused with where no link's key proved the machine
/// it names, or what says so is no link's end.
pub(in crate::node) const ONLY_A_LINK: &str = "a session of another machine is read what this \
                                              machine's sessions wrote only as a link whose \
                                              key proved that machine says it asks: ask \
                                              through your own machine's node";

/// What the session `asker`, of another machine, is refused with
/// where the quest of `session`, which the node of the machine
/// `here` keeps, says it is none of that node's realm's: this
/// machine first, and last what the session may do.
fn stays_here(here: &str, asker: &str, session: &str) -> String {
    format!(
        "{here}'s node gives {asker} none of {session}'s entries: its quest names another \
         realm or keeps its documents home; ask a session of that quest"
    )
}

/// Answers `asked` on the connection it came by, as an ask for
/// entries made for the person is answered ([`say_on`]): its
/// refusal, or which machine's reader reads them and then what that
/// reader says.
pub(super) async fn hand_on<S: Store>(
    shared: &Shared<S>,
    asked: &EntriesAs,
    lines: Asking,
    writing: OwnedWriteHalf,
) {
    let begun = shared.entries_as(asked).await.map(|said| Begun {
        machine: shared.machine.clone(),
        said,
        turn: None,
        stands: None,
    });
    say_on(begun, lines, writing).await;
}
