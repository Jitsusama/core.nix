//! Whether what a session of this machine wrote may leave it: the
//! one judge for a road that sends a session's words to another
//! machine. A node keeps sessions that are no work of the realm it
//! serves, since a session presents to its machine's first realm
//! unless it is told another, and what one wrote can't be taken
//! back once it is sent. So a session's words leave only where the
//! session is shown to be the realm's work by its quest: this
//! node's own record lists the session on a quest, that quest's
//! README names this node's own realm as its realm
//! ([`realm_named`]), and the quest is one whose documents this
//! node sends by name ([`super::kept_home`]). The realm is asked
//! as well as the mark because a store holds quests that say no
//! realm, a person's own among them, and few of those are marked
//! to stay: what isn't said to be this realm's is not shown to be.
//! Everything else stays, and what can't be read is read as
//! staying: a session on no quest, one the record doesn't list, a
//! quest that names no realm or another's, one that keeps its
//! documents home, and one whose README or store can't be read.
//! Nothing is asked of which machine would be sent them.
//!
//! The judge is asked by the road the words would leave by
//! ([`Road`]) and answers why they stay ([`Stays`]), and each
//! answer is kept by its day ([`super::judged`]) and said in the
//! log, once a day for each road, session and answer. A refusal
//! alone can't be counted to any use: a person's own session kept
//! back is the judge working, and the realm's work kept back for
//! want of a line in its quest is a fault to mend, and only the
//! reason tells the two apart. The reason is for this machine's
//! record and log; what a road says to the one it refuses is the
//! road's own, and should tell no asker which quest a session is
//! on or what to write in one.
//!
//! A session carried to another machine leaves whole, so a carry
//! is a road too ([`Shared::session_may_be_carried`]): each carry
//! a node keeps and tells, and the person's own that it only
//! tells, asked on a machine nothing made.

use std::fs;
use std::io::Read as _;

use super::{README_READ, judged, opened};
use crate::facts;
use crate::node::Shared;
use crate::record::Session;
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::By;

/// The key of an ask for a carry by which the person says a session
/// goes though nothing shows it to be the realm's work: `true`, said
/// beside the carry on this node's own socket. It is no word of a
/// steer, so it is written to no session and crosses no link.
const THOUGH: &str = "though_unshown";

/// A road a session's words leave this machine by, as the judge
/// is asked and its record names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Road {
    /// A session of another machine reading what one here wrote,
    /// over a link ([`crate::node::entries`]).
    Entries,
    /// The session itself carried to another machine, by the node
    /// or at the person's word ([`Shared::session_may_be_carried`]).
    Carry,
}

impl Road {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::Entries => "entries",
            Self::Carry => "carry",
        }
    }

    /// How the log says it.
    const fn said(self) -> &'static str {
        match self {
            Self::Entries => "a read across a link",
            Self::Carry => "a carry",
        }
    }
}

/// Why what a session wrote stays on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::node) enum Stays {
    /// This node's record shows the session on no quest, or lists
    /// no such session.
    NoQuest,
    /// This node keeps no store of quests to read one in.
    NoStore,
    /// The quest's README doesn't name this node's realm as its
    /// own, or can't be read to say so.
    NotShown,
    /// The quest names this node's realm and is marked to keep its
    /// documents home.
    KeptHome,
}

impl Stays {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::NoQuest => "no-quest",
            Self::NoStore => "no-store",
            Self::NotShown => "not-shown",
            Self::KeptHome => "kept-home",
        }
    }

    /// How the log says it.
    const fn why(self) -> &'static str {
        match self {
            Self::NoQuest => "this node's record shows it on no quest",
            Self::NoStore => "this node keeps no store of quests to show it by",
            Self::NotShown => "its quest's README doesn't name this node's realm",
            Self::KeptHome => "its quest keeps its documents home",
        }
    }
}

impl<S: Store> Shared<S> {
    /// A stand-in: the node says no record yet of what its judge
    /// answered of a message.
    pub(in crate::node) fn leaves_records(
        &self,
    ) -> std::collections::BTreeMap<String, serde_json::Value> {
        std::collections::BTreeMap::new()
    }

    /// Whether what `session` wrote may be sent to another machine
    /// by `road`: this node's record lists it on a quest whose
    /// README names this node's realm and whose documents this
    /// node sends by name. Why not, where that can't be shown. The
    /// answer is kept by its day and said in the log
    /// ([`Self::judged_once`]).
    ///
    /// # Errors
    ///
    /// Why the session's words stay on this machine.
    pub(in crate::node) fn words_may_leave(&self, road: Road, session: &str) -> Result<(), Stays> {
        let answered = self.shown_to_leave(session);
        self.judged_once(road, session, answered.err());
        answered
    }

    /// Whether the session `address` names, `session` by its id,
    /// may be carried off this machine to `to`, and the carry's
    /// refusal where not: one line for every reason, as a read's
    /// is. It is asked only of a carry that takes a session from a
    /// machine nothing made to one something made, since only that
    /// one takes what a person keeps off their own machines.
    ///
    /// A machine nothing made is the one kind that keeps sessions
    /// that are none of its realm's work, a person's own among
    /// them, since a session presents to the first realm unless it
    /// is told another. What runs on a machine made to work was
    /// started there by the realm's own nodes or was judged as it
    /// left another, and that machine's store holds a quest's
    /// README only once its share has crossed, so a judge there
    /// would refuse the carries that empty it for a file that is
    /// seconds late. This machine is one made only where its store
    /// names the machine that made it and it declares itself a
    /// worker: where either can't be read, the carry is judged.
    /// And a carry to another of the person's own machines
    /// ([`Self::is_the_persons_own`]) takes nothing off them,
    /// whoever asks it.
    ///
    /// # Errors
    ///
    /// What the carry is refused with.
    pub(in crate::node) fn session_may_be_carried(
        &self,
        address: &str,
        session: &str,
        to: &str,
    ) -> Result<(), String> {
        if self.carry_takes_nothing_unshown(session, to) {
            return Ok(());
        }
        let there = match to {
            "" => "elsewhere".to_owned(),
            to => format!("on {}", to.escape_debug()),
        };
        Err(self.not_carried(address, &format!("start a new session {there} instead")))
    }

    /// Whether a carry of `session` to `to` takes off a person's
    /// own machines nothing that isn't shown to be the realm's
    /// work, as [`Self::session_may_be_carried`] says it: the judge
    /// is asked, and its answer kept, only where this machine is
    /// none made and `to` is none of the person's own.
    fn carry_takes_nothing_unshown(&self, session: &str, to: &str) -> bool {
        let made = (self.shares.as_deref())
            .is_some_and(|places| matches!(places.maker(), Ok(Some(_))))
            && crate::declared::kept(&self.declared)
                .is_some_and(|said| said.is_worker(&self.guarded));
        made || self.is_the_persons_own(to) || self.words_may_leave(Road::Carry, session).is_ok()
    }

    /// What a carry of the session at `address` is refused with
    /// where nothing shows it to be the realm's work, ending on
    /// `way`, what its asker may do.
    fn not_carried(&self, address: &str, way: &str) -> String {
        format!(
            "{} doesn't carry {address}: its node finds it on no quest its realm shares, so \
             nothing shows its words may leave: {way}",
            self.machine
        )
    }

    /// Whether `to` is one of the person's own lasting machines, by
    /// what this node itself holds of it and never by a record
    /// alone: a link spoke of it since this node began, so the node
    /// holds how it was reached; that was not as a worker, one a
    /// provider made; the node holds it for no agents to share;
    /// and it declares nothing a worker is held by (a cost, an end,
    /// a network this node guards). One this node keeps nothing of,
    /// one unheard this run and one that declares nothing is none.
    pub(in crate::node) fn is_the_persons_own(&self, to: &str) -> bool {
        let guarded = self.guarded.word();
        let own = |one: &facts::Machine| {
            one.heard.is_this_run()
                && !one.worker
                && one.held_for != facts::HeldFor::Agents
                && (one.declared.as_ref()).is_some_and(|said| !said.held_as_worker(guarded))
        };
        let known = self.as_heard(self.others());
        known.iter().any(|one| one.name == to && own(one))
    }

    /// [`Self::session_may_be_carried`] of each of `sessions` that
    /// stands on this machine, where `steer` tells it a carry: the
    /// person's own, which this node only tells and the session's
    /// own steps make, so it is judged as it is told, before
    /// anything is kept. One that ended here is told nothing, so
    /// it is asked of none.
    ///
    /// The person alone has a door past the judge, so that its
    /// refusal is no dead end for work whose quest never said its
    /// realm (the steward's ruling of 16 December 2026): `asked`,
    /// the ask as it came, saying [`THOUGH`] `true`. It is their
    /// word only where this node itself judged the asking process
    /// their own login, so the key in an agent's ask, a unit's, or
    /// one a link's end vouches for is passed over, and each
    /// session so carried is a line of the day's record
    /// ([`judged::PERSONS_WORD`]), every use of it.
    ///
    /// # Errors
    ///
    /// What the carry is refused with: to the person's own login,
    /// in words that end on that door.
    pub(in crate::node) async fn told_carry_may_go(
        &self,
        steer: &Steer,
        asked: &serde_json::Value,
        sessions: &[Session],
    ) -> Result<(), String> {
        let said = |word: &str| steer.body.get(word).and_then(serde_json::Value::as_str);
        let (carries, to) = (said("act") == Some("carry"), said("to").unwrap_or_default());
        let unshown: Vec<&Session> = (sessions.iter())
            .filter(|one| carries && one.machine == self.machine && crate::node::stands(one))
            .filter(|one| !self.carry_takes_nothing_unshown(&one.id, to))
            .collect();
        let Some(first) = unshown.first() else {
            return Ok(());
        };
        let persons = steer.checked && matches!(self.judged_charging().await, Ok((By::Person, ..)));
        if !persons {
            return self.session_may_be_carried(&steer.address, &first.id, to);
        }
        if asked.get(THOUGH) != Some(&serde_json::Value::Bool(true)) {
            let way = "ask again with --though-unshown to carry it all the same";
            return Err(self.not_carried(&steer.address, way));
        }
        for one in unshown {
            said!(
                "leaves: session {} is carried off this machine to {} though nothing shows it \
                 to be its realm's work: the person's own login asked it so",
                one.id,
                to.escape_debug()
            );
            self.keep_answer((Road::Carry, &one.id, judged::PERSONS_WORD));
        }
        Ok(())
    }

    /// [`Self::words_may_leave`], keeping nothing of its answer. A
    /// quest's realm is asked before its mark, so one that can't be
    /// read is not shown rather than kept home.
    fn shown_to_leave(&self, session: &str) -> Result<(), Stays> {
        let quest = (self.lock().state.each_session())
            .find(|one| one.id == session)
            .and_then(|one| one.quest.clone())
            .ok_or(Stays::NoQuest)?;
        let places = self.shares.as_deref().ok_or(Stays::NoStore)?;
        let named = opened(&places.quests, &quest)
            .ok()
            .and_then(|(_, readme)| realm_named(readme));
        if named.as_deref() != Some(self.realm.as_str()) {
            return Err(Stays::NotShown);
        }
        if super::kept_home(&places.quests, &quest) {
            return Err(Stays::KeptHome);
        }
        Ok(())
    }

    /// Keeps what the judge answered of `session` on `road` as a
    /// line of its day's record and says it in the log, once a day
    /// for each road, session and answer, so a session that asks
    /// every few seconds grows neither. Once goes by what this run
    /// of the node has said ([`crate::run::Untold`]), so a node
    /// started again, or one that has said many things since, keeps
    /// a second line of the same: a reader counts the sessions, not
    /// the lines. A record that can't be kept changes no answer.
    fn judged_once(&self, road: Road, session: &str, stays: Option<Stays>) {
        let now = jiff::Timestamp::now();
        let day = judged::day_of(now);
        let by = road.said();
        let line = match stays {
            None => format!(
                "leaves: what session {session} wrote may leave this machine by {by}: its \
                 quest names this node's realm and sends its documents"
            ),
            Some(stays) => format!(
                "leaves: what session {session} wrote stays on this machine, asked for by \
                 {by}: {}",
                stays.why()
            ),
        };
        if !self.untold.first(&format!("{day} {line}")) {
            return;
        }
        said!("{line}; said once a day");
        let answer = stays.map_or(judged::MAY_LEAVE, Stays::name);
        self.keep_answer((road, session, answer));
    }

    /// Keeps `answer`, given of `session` on `road`, as a line of
    /// this day's record, saying once where the day's file is full
    /// and each time where it can't be written.
    fn keep_answer(&self, (road, session, answer): (Road, &str, &str)) {
        let now = jiff::Timestamp::now();
        let day = judged::day_of(now);
        let folder = self.carries.with_file_name(judged::FOLDER);
        match judged::keep(&folder, now, (road.name(), session, answer)) {
            Ok(true) => {}
            Ok(false) => {
                let full = format!(
                    "leaves: the record of what was judged on {day} holds {} bytes, the most \
                     a day's does, so no more of that day is kept",
                    judged::DAY_MOST
                );
                if self.untold.first(&full) {
                    said!("{full}; said once");
                }
            }
            Err(error) => {
                said!("leaves: that wasn't kept in {}: {error}", folder.display());
            }
        }
    }
}

/// The realm `readme`, a quest's as [`opened`], names as the
/// quest's: what follows `realm:` on the one line of its front
/// matter that begins so, read to the letter. None where that
/// can't be told for sure: a README that isn't text, one with no
/// front matter on its first line or whose front matter doesn't
/// close within what is read, and one that says the key on no
/// line, on more than one, or with nothing after it. A word quoted
/// or followed by a note is no realm's name, so it names none this
/// node is.
fn realm_named(readme: fs::File) -> Option<String> {
    const KEY: &str = "realm:";
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front).ok()?;
    let text = std::str::from_utf8(&front).ok()?;
    let mut lines = text.split('\n');
    if text.contains('\0') || lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut said = Vec::new();
    let closed = lines.any(|line| {
        let closes = line.trim_end() == "---";
        said.extend(line.strip_prefix(KEY).filter(|_| !closes));
        closes
    });
    match said[..] {
        [one] if closed && !one.trim().is_empty() => Some(one.trim().to_owned()),
        _ => None,
    }
}
