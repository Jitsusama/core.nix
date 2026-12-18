//! What this machine's node says of the return after a boot of each of
//! its held sessions, and of the holds each stood in before, which an
//! end of a link says beside their presences so the other machine's rows
//! say them too. A session no hold keeps has neither word: a boot
//! brings back what a hold's line kept, into a hold.
//!
//! An end asks the node over its socket, as it asks who started its held
//! sessions ([`super::started`]) and for the same cause: an end SSH
//! started runs apart from the node, and reads no row. The ask runs in a
//! task of its own, so a node slow to answer holds back none of the
//! link's frames: presences go out with what is known so far, and again
//! once an answer moves a word. One presence does wait: the first of a
//! held session, while the first ask that could name it is out
//! ([`Returns::awaited`]). What the node says of it may be that it is
//! a rehearsal, which goes in the presence ([`crate::mesh::REHEARSAL_AS`])
//! and hides what the session asks of the person, so a want sent
//! ahead of it would show. The wait ends with the answer or with the
//! ask given up on, and either makes a pass.
//!
//! Unlike a starter, either word moves while its session lives: another
//! hold comes to keep it, and its return is asked, refused or let go. So
//! a held session is asked about again, but no oftener than
//! [`ASKED_AGAIN_AFTER`], with the next presence or the next minute's
//! keep, whichever comes first, and at once where the hold that keeps it
//! is no longer the one it was asked about under. The pace is a floor
//! under passes other things wake, never a clock of its own. Where the
//! node can't say, what it last said of a session stands until it says
//! again, since a node away for a breath has taken no word back.
//!
//! A node newer than its end may say a word in a shape the end can't
//! read. The answer is read past it ([`Returned`]): the word is told
//! on as none said, beside what the end could read, and the end says
//! so once while its link stands, by the word's key and its session
//! and never by what it said ([`Returns::unread`]). A session left
//! with neither word is kept as one the node said nothing of.
//!
//! The end keeps each answer as it comes out of the ask's task, says
//! what the log is owed of it and sends the presences it moved a
//! word of ([`End::learned_returns`]).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::time::Duration;

use tokio::io::AsyncWrite;
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::started::{self, Told, Unasked};
use super::started_on;
use crate::link::tally::Counted;
use crate::link::{End, id_said};
use crate::store::Store;
use crate::wire::{Request, Response, Returned, Unread};

/// How long a held session waits before its node is asked about it
/// again. Its row's two words move seldom, at a boot and as a hold
/// changes hands, and a hold that changed is asked about at once, so
/// this bounds only how late a return's own steps cross.
const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(30);

/// A held session of this machine as an ask names it: its id, and the
/// id its holder keeps it by.
type Held = (String, String);

/// What one ask of the node found: the sessions it asked about, each
/// with the hold that kept it then, and what the node said of each it
/// said anything of, or why it said nothing.
#[derive(Debug)]
pub(in crate::link) struct Learned {
    due: Vec<Held>,
    answer: Result<BTreeMap<String, Returned>, Unasked>,
    /// What an ask of the holds its sessions' cells started on other
    /// machines found, where this is the answer to one
    /// ([`started_on`]), and no answer of returns.
    started_on: Option<started_on::Learned>,
}

impl Learned {
    /// `found`, what an ask of the holds this machine's cells started
    /// on other machines found, as it comes out where an ask of
    /// returns does.
    pub(in crate::link) const fn started_on(found: started_on::Learned) -> Self {
        Self {
            due: Vec::new(),
            answer: Ok(BTreeMap::new()),
            started_on: Some(found),
        }
    }
}

/// What an end knows its node to say of its machine's held sessions.
#[derive(Debug)]
pub(in crate::link) struct Returns {
    /// What the node last said of each session it said anything of.
    said: BTreeMap<String, Returned>,
    /// When each held session was last asked about, answered or not,
    /// and the hold that kept it then.
    asked: BTreeMap<String, (Instant, String)>,
    /// Whether an ask is out, so no second one goes while it is.
    asking: bool,
    /// Why asks found nothing since the node last answered, each kind
    /// told once.
    told: BTreeSet<Unasked>,
    /// Where each ask's answer goes, for the link's loop.
    learning: mpsc::UnboundedSender<Learned>,
    /// The first word the node said of a session that this end
    /// couldn't read, with that session, until the link has said it
    /// ([`Self::unread`]).
    unread: Option<(String, Unread)>,
    /// Whether the link has said one, so it is handed no second.
    unread_said: bool,
    /// Whether a session's first presence was held back for an ask
    /// that is out ([`Self::awaited`]), so the ask's end owes a pass.
    held_back: bool,
    /// What the node says its sessions' cells started on other
    /// machines, asked beside the returns and answered where they are.
    pub(in crate::link) started_on: started_on::Asked,
}

impl Returns {
    /// Nothing known yet, and where the answers to asks come out.
    pub(in crate::link) fn new() -> (Self, mpsc::UnboundedReceiver<Learned>) {
        let (learning, learned) = mpsc::unbounded_channel();
        let returns = Self {
            said: BTreeMap::new(),
            asked: BTreeMap::new(),
            asking: false,
            told: BTreeSet::new(),
            learning,
            unread: None,
            unread_said: false,
            held_back: false,
            started_on: started_on::Asked::default(),
        };
        (returns, learned)
    }

    /// Forgets every session not among `held`, each there with the
    /// hold that keeps it, and says which of them are due an ask at
    /// `now`, as many as one ask names ([`Returned::MOST`]): those never
    /// asked about, those whose hold has changed since they were, and
    /// those asked about at least [`ASKED_AGAIN_AFTER`] before. Past
    /// that many, those never asked about go first and then those
    /// asked about longest ago, so none waits behind the same ones at
    /// every ask; one left out for the count is due still at the next.
    fn due(&mut self, held: &BTreeMap<&str, &str>, now: Instant) -> Vec<Held> {
        self.said
            .retain(|session, _| held.contains_key(session.as_str()));
        self.asked
            .retain(|session, _| held.contains_key(session.as_str()));
        let mut due: Vec<(Option<Instant>, &str, &str)> = held
            .iter()
            .filter_map(|(session, by)| match self.asked.get(*session) {
                None => Some((None, *session, *by)),
                Some((at, under)) => (under.as_str() != *by
                    || now.duration_since(*at) >= ASKED_AGAIN_AFTER)
                    .then_some((Some(*at), *session, *by)),
            })
            .collect();
        due.sort_unstable();
        due.truncate(Returned::MOST);
        due.into_iter()
            .map(|(_, session, by)| (session.to_owned(), by.to_owned()))
            .collect()
    }

    /// Whether [`Self::ask`] would ask at `now` of any of `held`,
    /// each a session with the hold that keeps it: none is out, and
    /// one of them was never asked about, was asked about in
    /// another hold, or was asked about at least
    /// [`ASKED_AGAIN_AFTER`] before.
    pub(in crate::link) fn due_of(&self, held: &[(String, String)], now: Instant) -> bool {
        let again = |(at, under): &(Instant, String), by: &String| {
            under != by || now.duration_since(*at) >= ASKED_AGAIN_AFTER
        };
        let due = |(session, by): &(String, String)| {
            (self.asked.get(session)).is_none_or(|asked| again(asked, by))
        };
        !self.asking && held.iter().any(due)
    }

    /// Whether the node's first word of the held session `session` may
    /// still come: an ask is out, and none before it was answered or
    /// given up on with the session among those it named. Its first
    /// presence is held back for as long, and that one was is kept, so
    /// the end of the ask makes a pass ([`Self::learned`]). An ask is
    /// given up on within [`started::ANSWERED_WITHIN`].
    pub(in crate::link) fn awaited(&mut self, session: &str) -> bool {
        let awaited = self.asking && !self.asked.contains_key(session);
        self.held_back |= awaited;
        awaited
    }

    /// Asks the node on `node` which holds on other machines its book
    /// names each of `addresses` as starting, those this machine's
    /// sessions go by ([`started_on::Asked::ask`]); its answer comes
    /// out where [`Self::new`] said.
    pub(in crate::link) fn ask_started_on(&mut self, node: &Path, addresses: &BTreeSet<String>) {
        (self.started_on).ask(node, addresses, self.learning.clone());
    }

    /// Asks the node on `node` what it says of those of the `held`
    /// sessions that are due an ask, each there with the hold that keeps
    /// it, in a task of its own, unless an ask is out already; its
    /// answer comes out where [`Self::new`] said.
    pub(in crate::link) fn ask(&mut self, node: &Path, held: &BTreeMap<&str, &str>) {
        if self.asking {
            return;
        }
        let due = self.due(held, Instant::now());
        if due.is_empty() {
            return;
        }
        self.asking = true;
        let node = node.to_owned();
        let learning = self.learning.clone();
        tokio::spawn(async move {
            let sessions = due.iter().map(|(session, _)| session.clone()).collect();
            let said = |answer: Response| match answer {
                Response::Returns(said) => Some(said),
                _ => None,
            };
            let answer = started::answered(&node, &Request::Returns(sessions), said).await;
            // The link has ended once nothing hears this.
            let _ = learning.send(Learned {
                due,
                answer,
                started_on: None,
            });
        });
    }

    /// Keeps what one ask found, at `now`: what the end tells of it, as
    /// of an ask of who started what ([`Told`]), and whether it moved
    /// what the node says of any session, so its presence is owed again,
    /// as it is where a first presence waited on this ask
    /// ([`Self::awaited`]).
    /// An ask the node didn't answer moves nothing: what it last said
    /// stands. A session the node names with neither word this end
    /// reads is one it said nothing of ([`Self::kept`]). An answer of
    /// the holds its cells started on other machines is kept apart
    /// ([`started_on::Asked::learned`]): it tells nothing, and says
    /// only whether it moved.
    pub(in crate::link) fn learned(
        &mut self,
        learned: Learned,
        now: Instant,
    ) -> (Option<Told>, bool) {
        let Learned {
            due,
            answer,
            started_on,
        } = learned;
        if let Some(found) = started_on {
            return (None, self.started_on.learned(found, now));
        }
        self.asking = false;
        let (mut said, told) = match answer {
            Ok(said) => {
                let again = !self.told.is_empty();
                self.told.clear();
                (Some(said), again.then_some(Told::Again))
            }
            Err(why) => (None, self.told.insert(why).then_some(Told::Unasked(why))),
        };
        let mut moved = std::mem::take(&mut self.held_back);
        for (session, by) in due {
            if let Some(said) = &mut said {
                let heard = said.remove(&session);
                let kept = heard.and_then(|heard| self.kept(&session, heard));
                let before = match &kept {
                    Some(kept) => self.said.insert(session.clone(), kept.clone()),
                    None => self.said.remove(&session),
                };
                moved |= before != kept;
            }
            self.asked.insert(session, (now, by));
        }
        (told, moved)
    }

    /// `heard`, what the node said of `session`, as it is kept:
    /// without its note of what this end couldn't read of it, the
    /// first such of the link set by for the link to say
    /// ([`Self::unread`]), and none where that leaves neither word,
    /// as a node says nothing of a session by leaving it out.
    fn kept(&mut self, session: &str, mut heard: Returned) -> Option<Returned> {
        let unread = std::mem::take(&mut heard.unread);
        if !self.unread_said && self.unread.is_none() {
            self.unread = unread.first().map(|word| (session.to_owned(), *word));
        }
        (heard != Returned::default()).then_some(heard)
    }

    /// The first word the node said of a session that this end
    /// couldn't read, with that session: handed over once, the first
    /// time this is asked after such a word came, and never again
    /// while the link stands.
    pub(in crate::link) fn unread(&mut self) -> Option<(String, Unread)> {
        let unread = self.unread.take()?;
        self.unread_said = true;
        Some(unread)
    }

    /// What the node last said of `session`, where it said anything.
    pub(in crate::link) fn of(&self, session: &str) -> Option<&Returned> {
        self.said.get(session)
    }
}

impl<S: Store> End<S> {
    /// Keeps what an ask of this machine's node found of the return of
    /// its held sessions and of the holds each stood in before, telling
    /// once of each way it couldn't say until it says again, and sends
    /// the presences of those it moved a word of. What the node last
    /// said of a session stands while it can't say, and the line says
    /// so: on a link its node has yet to answer that is nothing. A
    /// word the node said that this end couldn't read, as a newer
    /// node may say one, is said once while the link stands, by its
    /// key and its session and never by what it said.
    pub(in crate::link) async fn learned_returns(
        &mut self,
        found: Learned,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let (told, moved) = (self.returns).learned(found, Instant::now());
        match told {
            Some(Told::Unasked(why)) => said!(
                "{}'s node can't say how its held sessions return or the holds they stood in \
                 before, so {} is told what it last said of each, where it said anything: {why}",
                self.here,
                self.other
            ),
            Some(Told::Again) => said!(
                "{}'s node says again how its held sessions return and the holds they stood \
                 in before, so {} is told what it says now",
                self.here,
                self.other
            ),
            None => {}
        }
        if let Some((session, word)) = self.returns.unread() {
            said!(
                "{}'s node says {word} of its held session {} in a shape this end can't \
                 read, so {} is told what this end could read of it and no more: a node \
                 newer than this end may say it so; said once while this link stands",
                self.here,
                id_said(&session),
                self.other
            );
        }
        if moved {
            self.send_presence(writing).await?;
        }
        Ok(())
    }
}
