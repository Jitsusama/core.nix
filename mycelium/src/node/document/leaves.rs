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
//! One session is shown to be the realm's work without its quest
//! saying so: one whose presence says the person chose its realm
//! as it started ([`chosen::by_the_person`]). It may be on no quest,
//! or on one whose README says no realm; a quest that says another
//! realm, one that can't be read and one kept home hold it back as
//! they hold any other.
//!
//! That is of what a node sends. A read is another road: a session
//! of another machine, of this node's realm by the link it asks
//! over, asks for what one here wrote ([`Road::Entries`]). The
//! person's sessions of a realm have the information each other
//! has, and the realm a session is of is the realm of the node
//! that keeps it. So a session this node keeps is read whatever
//! quest it is on, and on none, but where its quest says it is
//! none of this realm's: the README says a realm that is not this
//! node's ([`names_another`]), or the quest keeps its documents
//! home. A session begun with no realm named presents to the
//! machine's first realm, a person's own among them, and is read
//! across that realm until its quest says otherwise.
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
//!
//! And a message that bears words none of its sender's own, as a
//! line a person typed that is sent on as a need
//! ([`crate::mesh::bears`]), is a road as well
//! ([`Shared::judge_line`]): its session's harness lays it where
//! the links read it, so the node marks its answer in the store
//! and a link sends the message only once it is marked to leave.
//!
//! And a run a session asks that its node sends on to another
//! machine carries its command, and what it is fed, off this one
//! ([`Shared::run_may_leave`]). And a worker machine is told that
//! the person typed to a session here ([`sensed`]).

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::Path;

use serde_json::{Value, json};

use super::judged::Shown;
use super::{README_READ, chosen, judged, opened};
use crate::group::Group;
use crate::link::messages::sent::leaves::asked_of;
use crate::link::messages::sent::theirs::{Holder, answering_here, holder};
use crate::mesh::Bears;
use crate::node::Shared;
use crate::record::{Intent, Message, Session};
use crate::steer::Steer;
use crate::store::Store;
use crate::store::leaves::KIND;
use crate::wire::{By, Draft};
use crate::{daemon, facts};

mod sensed;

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
    /// A message that bears a line its person typed, sent on as a
    /// need ([`Shared::judge_line`]).
    TypedLine,
    /// A run it asked, sent on to another machine with its command
    /// and what it is fed ([`Shared::run_may_leave`]).
    Run,
    /// A line of a unit that stays here, told a worker machine that
    /// senses it ([`Shared::staying_judged`]).
    Sense,
}

impl Road {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::Entries => "entries",
            Self::Carry => "carry",
            Self::TypedLine => crate::mesh::TYPED_LINE,
            Self::Run => "run",
            Self::Sense => "sense",
        }
    }

    /// How the log says it.
    const fn said(self) -> &'static str {
        match self {
            Self::Entries => "a read across a link",
            Self::Carry => "a carry",
            Self::TypedLine => "a typed line sent on as a need",
            Self::Run => "a run sent on to another machine",
            Self::Sense => "a sense a worker machine holds",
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
    /// The quest's README says a realm that is not this node's:
    /// asked of a read alone ([`Road::Entries`]).
    Anothers,
}

impl Stays {
    /// Its name in the day's record.
    const fn name(self) -> &'static str {
        match self {
            Self::NoQuest => "no-quest",
            Self::NoStore => "no-store",
            Self::NotShown => "not-shown",
            Self::KeptHome => "kept-home",
            Self::Anothers => "another-realm",
        }
    }

    /// How the log says it.
    const fn why(self) -> &'static str {
        match self {
            Self::NoQuest => "this node's record shows it on no hypha",
            Self::NoStore => "this node keeps no store of hyphae to show it by",
            Self::NotShown => "its hypha's README doesn't name this node's realm",
            Self::KeptHome => "its hypha keeps its documents home",
            Self::Anothers => "its hypha's README names another realm",
        }
    }
}

impl<S: Store> Shared<S> {
    /// Whether what `session` wrote may be sent to another machine
    /// by `road`: this node's record lists it on a quest whose
    /// README names this node's realm and whose documents this
    /// node sends by name, or its presence says the person chose
    /// its realm and no quest of it says otherwise
    /// ([`Self::shown_to_leave`]). Why not, where that can't be shown. Of
    /// a read ([`Road::Entries`]) it is asked the other way: the
    /// words leave unless the session's quest says it is none of
    /// this realm's ([`Self::said_anothers`]). The answer is kept
    /// by its day and said in the log ([`Self::judged_once`]).
    ///
    /// # Errors
    ///
    /// Why the session's words stay on this machine.
    pub(in crate::node) fn words_may_leave(&self, road: Road, session: &str) -> Result<(), Stays> {
        let answered = match road {
            Road::Entries => self.said_anothers(session).map(|()| Shown::OfTheRealm),
            Road::Carry | Road::TypedLine | Road::Run | Road::Sense => self.shown_to_leave(session),
        };
        self.judged_once(road, session, answered);
        answered.map(|_| ())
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

    /// Whether the session `address` names, `held` by its id and the
    /// quest it is carried in, may be carried to `to`, a worker
    /// machine beside this one, on this machine's own word, and the
    /// carry's refusal where not, as [`Self::session_may_be_carried`]
    /// words it. The judge is asked on a machine made to work too,
    /// and of the quest the carry is made in: the machine that made
    /// both said nothing of `to` and that quest, so nothing else
    /// holds what goes to this node's realm, and a quest that names
    /// another, or keeps its documents home, stays.
    ///
    /// # Errors
    ///
    /// What the carry is refused with.
    pub(in crate::node) fn carried_on_its_word(
        &self,
        address: &str,
        (session, quest): (&str, &str),
        to: &str,
    ) -> Result<(), String> {
        let answered = self.quest_shown(quest, false);
        self.judged_once(Road::Carry, session, answered);
        if answered.is_ok() {
            return Ok(());
        }
        let there = to.escape_debug();
        Err(self.not_carried(address, &format!("start a new session on {there} instead")))
    }

    /// Whether a carry of `session` to `to` takes off a person's
    /// own machines nothing that isn't shown to be the realm's
    /// work, as [`Self::session_may_be_carried`] says it: the judge
    /// is asked, and its answer kept, only where this machine is
    /// none made and `to` is none of the person's own.
    pub(in crate::node) fn carry_takes_nothing_unshown(&self, session: &str, to: &str) -> bool {
        self.is_made()
            || self.is_the_persons_own(to)
            || self.words_may_leave(Road::Carry, session).is_ok()
    }

    /// Whether a run asked `by` whoever the node judged, of this
    /// node where `from` is none, may be sent on to the machine
    /// `to` with its command and what it is fed, and the run's
    /// refusal where not: one line for every reason, as a carry's
    /// is. The judge is asked of the `session` this node proved
    /// asks the run, and only where a session's own words would
    /// leave a person's machines by it: of a run an agent asked
    /// here, on a machine nothing made ([`Self::is_made`]), for a
    /// machine that is none of the person's own
    /// ([`Self::is_the_persons_own`]). The person's own run is no
    /// session's words, and one another machine asked left that
    /// machine before it came here. An agent no session is proved
    /// of is shown on no quest, so its run stays.
    ///
    /// # Errors
    ///
    /// What the run is refused with.
    pub(in crate::node) fn run_may_leave(
        &self,
        (by, from): (By, Option<&str>),
        session: Option<&str>,
        to: &str,
    ) -> Result<(), String> {
        if by == By::Person || from.is_some() || self.is_made() || self.is_the_persons_own(to) {
            return Ok(());
        }
        let shown = if let Some(session) = session {
            self.words_may_leave(Road::Run, session).is_ok()
        } else {
            self.judged_once(Road::Run, "", Err(Stays::NoQuest));
            false
        };
        if shown {
            return Ok(());
        }
        Err(format!(
            "{here} sends {to} no run of this session: its node finds it on no hypha its realm \
             shares, so its words stay: run it on {here} instead",
            here = self.machine,
            to = to.escape_debug()
        ))
    }

    /// Whether this machine is one made to work: its store names
    /// the machine that made it and it declares itself a worker.
    /// None where either can't be read.
    pub(in crate::node) fn is_made(&self) -> bool {
        (self.shares.as_deref()).is_some_and(|places| matches!(places.maker(), Ok(Some(_))))
            && crate::declared::kept(&self.declared)
                .is_some_and(|said| said.is_worker(&self.guarded))
    }

    /// Marks in the store, for this node's links, whether `message`
    /// may leave this machine, where it bears words the judge is
    /// asked of and this machine didn't hear it over a link
    /// ([`asked_of`]): asked once of each message a run of the
    /// node reads, as it lands and as the store is read whole, so
    /// one from before the node began is judged again. A link
    /// sends such a message only once it is marked to leave, so
    /// one this never reads, or can't judge, stays.
    ///
    /// One that bears a line its person typed leaves where every
    /// session of this machine that answers to its sender's name
    /// is shown to be the realm's work ([`Self::words_may_leave`]).
    /// Its sender is known by that name alone, which is what the
    /// message was signed with and no proof of who laid the file.
    /// One under a name only sessions of other machines hold was
    /// said there and left there by that machine's judge, where it
    /// has one: a machine nothing made marks nothing it hears from
    /// another, so the name is all that tells such a line here,
    /// and it is passed on. One under a name no session holds
    /// stays. On a machine made to work nothing is asked, as of a
    /// carry ([`Self::session_may_be_carried`]). One that bears a
    /// word this node doesn't know stays whoever said it.
    ///
    /// Each answer is a line of the day's record that names the
    /// message and the session judged, every message its own, and
    /// the sender of one that stays is told so by the node, once a
    /// day for each reason.
    pub(in crate::node) fn judge_line(&self, message: &Message) {
        let Some(bears) = asked_of(|name| message.rest.get(name)) else {
            return;
        };
        if self.store.marked_leaves(&message.id).is_some() {
            return;
        }
        let leaves = if bears == Bears::TypedLine {
            self.line_may_leave(message)
        } else {
            let way = "say it again once this machine's node is of a later build";
            self.line_stays(
                message,
                "it bears a word this node's build doesn't know",
                way,
            );
            Some(false)
        };
        if let Some(leaves) = leaves {
            self.store.mark_leaves(&message.id, leaves);
            // An end apart from this node keeps the mark by its
            // watch, which is told here: a message the node didn't
            // take tells its watches nothing else.
            self.said.messages.send_modify(|said| *said += 1);
        }
    }

    /// What this node's judge answered of each message it marked
    /// ([`Self::judge_line`]), as the daemon interface holds them:
    /// a record a message, saying its id and whether it may leave,
    /// and no word of it. An end of a link that runs apart from
    /// the node keeps its own store's marks by a watch of these.
    pub(in crate::node) fn leaves_records(&self) -> BTreeMap<String, Value> {
        let marked = self.store.marked().into_iter();
        marked
            .map(|(message, leaves, at)| {
                let fields = json!({"message": message, "leaves": leaves});
                let record = daemon::record(KIND, &message, at, fields);
                (daemon::key(KIND, &message), record)
            })
            .collect()
    }

    /// Whether `message`, which bears a line its person typed, may
    /// leave this machine ([`Self::judge_line`]); nothing where the
    /// presences held can't be read whole to say who holds its
    /// sender's name, so it is marked neither way and stays until
    /// the store is read whole again.
    fn line_may_leave(&self, message: &Message) -> Option<bool> {
        if self.is_made() {
            return Some(true);
        }
        let reading = self.store.reading();
        let each: Vec<(&str, Result<Shown, Stays>)> = match holder(&reading, &message.from) {
            None => {
                let unread = format!(
                    "leaves: who holds the name the message {} was said under can't be read \
                     for now, so the line it bears stays on this machine unjudged",
                    message.id
                );
                if self.untold.first(&unread) {
                    said!("{unread}");
                }
                return None;
            }
            Some(Holder::Elsewhere) => return Some(true),
            Some(Holder::Nobody) => vec![("", Err(Stays::NoQuest))],
            Some(Holder::Here) => (answering_here(&reading, &message.from).into_iter())
                .map(|session| (session, self.shown_to_leave(session)))
                .collect(),
        };
        let Some((session, stays)) = each.iter().find(|(_, answered)| answered.is_err()) else {
            for &(session, shown) in &each {
                self.line_judged(message, session, shown);
            }
            return Some(true);
        };
        self.line_judged(message, session, *stays);
        let why = "its node finds your session on no hypha its realm shares, so nothing shows \
                   its words may leave";
        self.line_stays(message, why, "say it to a cell here instead");
        Some(false)
    }

    /// Keeps what the judge answered of `session` for the line
    /// `message` bears as a line of the day's record, and says it
    /// in the log: each message, none folded into a day's one.
    fn line_judged(&self, message: &Message, session: &str, answered: Result<Shown, Stays>) {
        let (id, by) = (&message.id, Road::TypedLine.said());
        let whose = match session {
            "" => "no session here".to_owned(),
            session => format!("session {session}"),
        };
        match answered {
            Ok(shown) => said!(
                "leaves: the message {id} of {whose} may leave this machine as {by}: {}",
                shown.why()
            ),
            Err(stays) => said!(
                "leaves: the message {id} of {whose} stays on this machine, {by}: {}",
                stays.why()
            ),
        }
        let answer = answered.err().map_or(judged::MAY_LEAVE, Stays::name);
        self.keep_answer((Road::TypedLine, session, answer), Some(id));
    }

    /// Tells the sender of `message` that it goes to no other
    /// machine, in one line that says `why` and ends on `way`,
    /// what its sender may do: a finding under the node's own
    /// name, answering the message, once a day for each sender and
    /// reason. The line names no quest and nothing to write in
    /// one.
    fn line_stays(&self, message: &Message, why: &str, way: &str) {
        let day = judged::day_of(jiff::Timestamp::now());
        let from = message.from.to_ascii_lowercase();
        if !self
            .untold
            .first(&format!("{day} line of {from} stays: {why}"))
        {
            return;
        }
        let Ok(group) = Group::new(format!("peer.{from}")) else {
            return;
        };
        let draft = Draft {
            from: self.speaker(),
            groups: vec![group],
            intent: Some(Intent::Finding),
            text: kept_here(&self.machine, &message.id, why, way),
            re: Some(message.id.clone()),
            realm: None,
            proposes: false,
        };
        if let Err(error) = self.say(&draft) {
            said!(
                "leaves: {} couldn't be told that its line {} stays: {error}",
                message.from,
                message.id
            );
        }
    }

    /// What a carry of the session at `address` is refused with
    /// where nothing shows it to be the realm's work, ending on
    /// `way`, what its asker may do.
    fn not_carried(&self, address: &str, way: &str) -> String {
        format!(
            "{} doesn't carry {address}: its node finds it on no hypha its realm shares, so \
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
        asked: &Value,
        sessions: &[Session],
    ) -> Result<(), String> {
        let said = |word: &str| steer.body.get(word).and_then(Value::as_str);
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
        if asked.get(THOUGH) != Some(&Value::Bool(true)) {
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
            self.keep_answer((Road::Carry, &one.id, judged::PERSONS_WORD), None);
        }
        Ok(())
    }

    /// [`Self::words_may_leave`] of what a node sends, keeping
    /// nothing of its answer. A quest's realm is asked before its
    /// mark, so one that can't be read is not shown rather than
    /// kept home. A session this node's record lists whose presence
    /// says the person chose its realm ([`chosen::by_the_person`])
    /// is shown on no quest, and on one whose README opens and says
    /// no realm but this node's ([`names_another`]); a README that
    /// can't be opened, a store this node doesn't keep and a quest
    /// kept home hold it back as they hold any other.
    fn shown_to_leave(&self, session: &str) -> Result<Shown, Stays> {
        let listed = (self.lock().state.each_session())
            .find(|one| one.id == session)
            .map(|one| one.quest.clone());
        let chosen = listed.is_some() && chosen::by_the_person(&self.store.reading(), session);
        let Some(quest) = listed.flatten() else {
            return if chosen {
                Ok(Shown::Chosen)
            } else {
                Err(Stays::NoQuest)
            };
        };
        self.quest_shown(&quest, chosen)
    }

    /// Whether `quest` is shown to be this node's realm's work whose
    /// documents it sends, as [`Self::shown_to_leave`] asks of the
    /// quest a session is on, `chosen` where the session's presence
    /// says the person chose its realm.
    fn quest_shown(&self, quest: &str, chosen: bool) -> Result<Shown, Stays> {
        let places = self.shares.as_deref().ok_or(Stays::NoStore)?;
        let shown = opened(&places.quests, quest).ok().and_then(|(_, readme)| {
            if chosen {
                (!names_another(readme, &self.realm)).then_some(Shown::Chosen)
            } else {
                let named = realm_named(readme);
                (named.as_deref() == Some(self.realm.as_str())).then_some(Shown::ByQuest)
            }
        });
        let shown = shown.ok_or(Stays::NotShown)?;
        if super::kept_home(&places.quests, quest) {
            return Err(Stays::KeptHome);
        }
        Ok(shown)
    }

    /// Why what `session` wrote is read to no session of another
    /// machine, where its quest says it is none of this realm's:
    /// the quest's README says a realm that is not this node's, or
    /// the quest's README marks it to keep its documents home, by
    /// what is on the disk ([`super::readme_says_home`]) and not by
    /// the reading that keeps what can't be read. A session on no
    /// quest, one this node keeps no store to read a quest in, and
    /// one whose quest's README isn't there, is cut short before
    /// any mark or says no realm is of the realm of the node that
    /// keeps it, and is read. A store that is there and can't be
    /// read now says neither, and the session stays until it can.
    fn said_anothers(&self, session: &str) -> Result<(), Stays> {
        let quest = (self.lock().state.each_session())
            .find(|one| one.id == session)
            .and_then(|one| one.quest.clone());
        let (Some(quest), Some(places)) = (quest, self.shares.as_deref()) else {
            return Ok(());
        };
        none_of(&places.quests, &quest, &self.realm).map_or(Ok(()), Err)
    }

    /// Keeps what the judge answered of `session` on `road` as a
    /// line of its day's record and says it in the log, once a day
    /// for each road, session and answer, so a session that asks
    /// every few seconds grows neither. Once goes by what this run
    /// of the node has said ([`crate::run::Untold`]), so a node
    /// started again, or one that has said many things since, keeps
    /// a second line of the same: a reader counts the sessions, not
    /// the lines. A record that can't be kept changes no answer.
    fn judged_once(&self, road: Road, session: &str, answered: Result<Shown, Stays>) {
        let now = jiff::Timestamp::now();
        let day = judged::day_of(now);
        let by = road.said();
        let line = match answered {
            Ok(shown) => format!(
                "leaves: what session {session} wrote may leave this machine by {by}: {}",
                shown.why()
            ),
            Err(stays) => format!(
                "leaves: what session {session} wrote stays on this machine, asked for by \
                 {by}: {}",
                stays.why()
            ),
        };
        if !self.untold.first(&format!("{day} {line}")) {
            return;
        }
        said!("{line}; said once a day");
        let answer = answered.err().map_or(judged::MAY_LEAVE, Stays::name);
        self.keep_answer((road, session, answer), None);
    }

    /// Keeps `answer`, given of `session` on `road`, and of the
    /// `message` that bore its words where one did, as a line of
    /// this day's record, saying once where the day's file is full
    /// and each time where it can't be written.
    fn keep_answer(&self, (road, session, answer): (Road, &str, &str), message: Option<&str>) {
        let now = jiff::Timestamp::now();
        let day = judged::day_of(now);
        let folder = self.carries.with_file_name(judged::FOLDER);
        match judged::keep(&folder, now, (road.name(), session, answer), message) {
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

/// Why the quest `quest` in `store` is none of `realm`'s by what
/// its README says on the disk, where it says so: a realm that is
/// not `realm` ([`names_another`]), or the mark that keeps its
/// documents home ([`super::readme_says_home`]). A store that
/// can't be read now reads as the mark.
fn none_of(store: &Path, quest: &str, realm: &str) -> Option<Stays> {
    let readme = opened(store, quest).ok();
    if readme.is_some_and(|(_, readme)| names_another(readme, realm)) {
        return Some(Stays::Anothers);
    }
    match super::readme_says_home(store, quest) {
        Ok(super::OnDisk::Marked) | Err(_) => Some(Stays::KeptHome),
        Ok(super::OnDisk::Unmarked | super::OnDisk::Unsure) => None,
    }
}

/// Whether the quest `quest` in `store` says it is `realm`'s: its
/// README on the disk names `realm` and no other ([`realm_named`])
/// and surely bears no mark that keeps its documents home
/// ([`super::readme_says_home`]). One that names no realm says it
/// of none, so nothing says it where `realm` is none, nor does a
/// README that can't be opened or read to the end of its front
/// matter. For the share, which serves a worker the README of a
/// quest above one it writes only while that quest says so: a
/// worker names what stands above, and a quest that names no realm
/// may be the person's own. And for a link, which reads a quest to
/// a machine it gave nothing only where the quest says so.
pub(crate) fn says_it_is_of(store: &Path, quest: &str, realm: &str) -> bool {
    let named = opened(store, quest).ok();
    let named = named.and_then(|(_, readme)| realm_named(readme));
    let home = || super::readme_says_home(store, quest);
    named.as_deref() == Some(realm) && matches!(home(), Ok(super::OnDisk::Unmarked))
}

/// What `machine`'s node tells the sender of the message `id` that
/// it sends to no other machine: the machine first, `why`, and
/// `way` last, what the sender may do.
fn kept_here(machine: &str, id: &str, why: &str, way: &str) -> String {
    format!("{machine} sends your line {id} to no other machine: {why}: {way}")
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
    match realms_said(readme)? {
        (said, true) => match &said[..] {
            [one] if !one.is_empty() => Some(one.clone()),
            _ => None,
        },
        (_, false) => None,
    }
}

/// Whether `readme`, a quest's as [`opened`], says a realm that is
/// not `realm`, read as every answer of the store reads it
/// ([`super::front::names_another`]).
fn names_another(readme: fs::File, realm: &str) -> bool {
    realms_said(readme).is_some_and(|(said, _)| said.iter().any(|one| one != realm))
}

/// What follows `realm:` on each line of the front matter of
/// `readme` that begins so, and whether that front matter closes
/// within what is read ([`super::front::realms_in`]).
fn realms_said(readme: fs::File) -> Option<(Vec<String>, bool)> {
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front).ok()?;
    super::front::realms_in(&front)
}
