//! A carry of a room's one seat to a room beside it, asked by a
//! program on the machine that made the room
//! ([`crate::wire::Request::CarryAsked`]).
//!
//! The person's own login could have a room carry its seat to the
//! room beside, and a seat could ask it of itself. A program on the
//! machine that made the rooms could not, so no seat moved between
//! two rooms without the person's hand or its own asking. This is
//! the room's half of that: its own end of its maker's link hands
//! the node the ask, and the node tells its seat, keeps the carry
//! and carries it on, as it carries on a seat's own carry
//! ([`super::worker::carry`]).
//!
//! The carry is ordered by this node, `node@<machine>`, the name a
//! room beside takes of the room that asks it a seat's arrival, and
//! never by the person. The unit that asked is no cell's address, so
//! it orders nothing: the reason opens by naming it, and the kept
//! line says it in a word of its own, `askedBy`. The mover's counts
//! take such a line as one of the node's own, which it is.
//!
//! Who asks is believed as a mark asked laid or lifted is
//! ([`super::braked`]): only an asker that hands on the word of the
//! machine this node reads for itself as the one that made it. What
//! the node would not carry it refuses before the seat is told: the
//! machine named must be another that machine made, which its word
//! or this asking of its own says was given the quest ([`given`]), the
//! quest's one seat must stand here alone, in a hold this node
//! itself says it started looser than strict, and the whole reason
//! must be one the room beside takes.

use std::sync::Arc;

use super::carried::paced;
use super::weighed::Owing;
use super::worker::carry::holds_fence;
use super::{ForWhom, Shared, Vouched, asks_in, carries_whole, full_for_a_carry, stands};
use crate::carry::{ease, easing, kept, ordered};
use crate::declared::Kind;
use crate::record::Session;
use crate::share::exchange::{AskedGiven, Places};
use crate::store::Store;
use crate::wire::{By, CarryAsked, Reply, Response};

/// The most bytes of a unit's name a carry asked by a program says.
const UNIT_MOST: usize = 128;

impl<S: Store> Shared<S> {
    /// Carries the one seat of the quest `asked` names that stands
    /// here to the room beside it names, for the program it says
    /// asks: told, kept and carried on by this node under its own
    /// name, or refused with the seat told nothing. Answers the seat
    /// as handed to this node. The log says each ask of an asker it
    /// believed whose unit and reason it took, and how that ended.
    /// Of an asker it doesn't believe it says at most what this node
    /// read of the machine that asker named
    /// ([`Self::hands_on_its_makers_word`]), and nothing else.
    pub(super) async fn carry_asked(&self, asked: CarryAsked) -> Reply {
        let CarryAsked {
            quest,
            to,
            from,
            unit,
            why,
        } = asked;
        self.hands_on_its_makers_word(&from).await?;
        let why = reason(&unit, &from, &why)?;
        let told = self
            .carry_session_asked((&quest, &to), (&from, &unit), &why)
            .await;
        let asks = format!(
            "the carry of {} to {} that {} on {} asks",
            quest.escape_debug(),
            to.escape_debug(),
            unit.escape_debug(),
            from.escape_debug()
        );
        match told {
            Ok(address) => {
                said!("{address} is told {asks}, and this node carries it on");
                Ok(Response::Carried(serde_json::json!({
                    "step": "handed", "state": "done", "machine": to,
                    "sessions": [], "handed": [address],
                })))
            }
            Err(why) => {
                said!("{asks} isn't made: {why}");
                Err(why)
            }
        }
    }

    /// Refuses an asker that doesn't hand on the word of `from` as
    /// the machine that made this one, as [`Self::is_its_makers`]
    /// believes an asker that says a start is its maker's. Where a
    /// person works that asker is believed whichever machine it
    /// names, so the node reads for itself that the one named made
    /// this one, as it does where none works; the log says what it
    /// read where it didn't, once for each reason while the node
    /// runs. The refusal names nothing the asker chose.
    async fn hands_on_its_makers_word(&self, from: &str) -> Result<(), String> {
        let judged = self.judged().await;
        if judged.is_ok_and(|(by, claims)| self.is_its_makers((true, from), by, &claims)) {
            let Some(why) = self.unread_as_its_maker(from) else {
                return Ok(());
            };
            // Quoted, since its asker names it.
            let line = format!(
                "a carry a program on {from:?} asks isn't taken: {from:?} isn't read as the \
                 machine that made this one: {why}"
            );
            if self.untold.first(&line) {
                said!("{line}");
            }
        }
        Err(format!(
            "{} carries its seat at a program's asking only on the word of the machine that \
             made it, handed on by the end of its link with that machine, and this asker \
             isn't believed to hand on that machine's word",
            self.machine
        ))
    }

    /// Tells the one seat of `quest` standing here the carry to `to`
    /// that `unit` on `from` asks for `why`, the reason whole, and
    /// carries it on; answers the address the seat goes by. Each
    /// thing this refuses it refuses before the seat is told: while
    /// the person's stop of agents' starts stands or can't be told,
    /// since the start that carries the seat on is this node's as an
    /// agent; a quest with no seat here, or more than one; a seat
    /// held here in another quest; a hold that isn't this node's own
    /// word, or that it says runs strict ([`Self::fence_of_hold`]); a
    /// room its maker didn't say was given the quest ([`given`]); a
    /// quest a person took back from that room here
    /// ([`held_back`]); a room that holds the most sessions it holds
    /// ([`Self::has_room`]); a seat that ran here again after its
    /// most failed carries this hour
    /// ([`Self::came_back_its_most`]), since this carry is an
    /// agent's and closes it once more; and ground the seat couldn't
    /// land on ([`Self::carry_from_here`]). What each gives: no seat
    /// is told to end for a start that check shows would be refused,
    /// a program's word gives nothing again that a person took back,
    /// and no program closes one seat without end.
    async fn carry_session_asked(
        &self,
        quest_to: (&str, &str),
        from_unit: (&str, &str),
        why: &str,
    ) -> Result<String, String> {
        let mut first = Owing::default();
        let asked = (quest_to, from_unit, why);
        let came = self.carry_session_judged(asked, &mut first).await;
        if !self.asks_first(&mut first).await? {
            return came;
        }
        self.carry_session_judged(asked, &mut first).await
    }

    /// [`Self::carry_session_asked`], judged once from its beginning
    /// under the lock carries are made under, and made where nothing
    /// is owed the room it goes to: `first` says what is, and what
    /// that room said yes to ([`Self::let_first`]).
    async fn carry_session_judged(
        &self,
        ((quest, to), (from, unit), why): ((&str, &str), (&str, &str), &str),
        first: &mut Owing,
    ) -> Result<String, String> {
        if self.starts.stopped() {
            return Err(format!(
                "the person stopped agents starting sessions, or whether they did can't be \
                 told, and the start that carries a seat on is {}'s as an agent, so its \
                 seat isn't carried",
                self.machine
            ));
        }
        // Its sessions are read once the lock is held, so one told a
        // carry since is seen.
        let _carrying = self.carrying.lock().await;
        let sessions = self.lock().state.sessions();
        let (target, address, shares, recorded) = self.quests_one_here(&sessions, quest)?;
        let started = self.fence_of_hold(target, &address)?;
        self.none_on_way(easing::id(target), &address)
            .map_err(OnWay::said)?;
        given(self, &shares, (to, quest), &address)?;
        let id = easing::id(target);
        self.lands_and_is_paced(&shares, (quest, to), (id, &address))?;
        let whole = carries_whole(recorded, (quest, &[id], &self.machine), &sessions);
        self.told_and_carried_on(
            (target, &address),
            (quest, to),
            (shares, whole),
            ((from, unit), why),
            Some(started),
            first,
        )
        .await?;
        Ok(address)
    }

    /// The one session of `quest` standing here, as
    /// [`Self::one_session_of`] finds it, for a carry a program
    /// asks: the session, the address it goes by, in capitals,
    /// where its carry shares from and whether the quests' record
    /// holds it in that quest ([`Self::own_carrys_quest`]). Refused
    /// where it runs twice or elsewhere ([`Self::alone_here`]), and
    /// where it is held here in another quest than the one asked.
    pub(super) fn quests_one_here<'a>(
        &self,
        sessions: &'a [Session],
        quest: &str,
    ) -> Result<(&'a Session, String, Arc<Places>, bool), String> {
        let session = self.one_session_of(sessions, quest)?;
        let address = session.address.to_ascii_uppercase();
        let target = self.alone_here(sessions, &address)?;
        let (shares, held_in, recorded) = self.own_carrys_quest(target, &address)?;
        if held_in != quest {
            return Err(format!(
                "{address} is held here in another quest than the one asked, {held_in}, so \
                 it isn't carried"
            ));
        }
        Ok((target, address, shares, recorded))
    }

    /// Refuses the carry a program asks of the session `id`,
    /// standing here by `address`, to `to` in `quest`, once the
    /// session is found and before it is told: a quest a person
    /// took back from `to` here ([`held_back`]); a machine that
    /// holds the most sessions it holds ([`Self::has_room`]); and a
    /// session that ran here again after its most failed carries
    /// this hour ([`Self::came_back_its_most`]), since this carry
    /// is an agent's and closes it once more.
    pub(super) fn lands_and_is_paced(
        &self,
        shares: &Places,
        (quest, to): (&str, &str),
        (id, address): (&str, &str),
    ) -> Result<(), String> {
        held_back(shares, (quest, to), address)?;
        self.has_room(to, address)?;
        self.came_back_its_most(paced::Asks::Program, (id, address))
    }

    /// Tells `target`, standing here by `address`, the carry of
    /// `quest` to `to` that `unit` on `machine` asks for `why`, the
    /// reason whole, under this node's own name, keeps it naming
    /// who asked and carries it on, from `shares` and with the
    /// quest's own trees where `whole`. The start that carries it on
    /// is asked as the node, an agent in the agent fence, and
    /// charged to the session. It is judged in the fence `started`,
    /// the one this node said it started the session's hold in
    /// ([`ForWhom::AHold`]), or, where none is given, in the fence
    /// the session claims and its process shows
    /// ([`ForWhom::AnAgent`]). Its caller holds the lock carries are
    /// made under, and where the machine it goes to is asked first
    /// this refuses and `first` says so ([`Self::let_first`]).
    pub(super) async fn told_and_carried_on(
        &self,
        (target, address): (&Session, &str),
        (quest, to): (&str, &str),
        (shares, whole): (Arc<Places>, bool),
        ((machine, unit), why): ((&str, &str), &str),
        started: Option<Kind>,
        first: &mut Owing,
    ) -> Result<(), String> {
        let id = easing::id(target);
        let by = ease::by(&self.machine);
        let said = serde_json::json!({ "act": ordered::ACT, "to": to, "why": why });
        let extra = serde_json::json!({
            "asker": by,
            "quest": quest,
            "askedBy": { "machine": machine, "unit": unit },
        });
        // Asked as the node, in the agent fence, which is as loose as
        // a hold it carries so was started, and charged to the
        // session.
        let vouched = Vouched {
            by: By::Agent(Kind::Fence),
            charged: Some(id.to_owned()),
            unfenced: None,
            sprouted_from: None,
        };
        let asks = asks_in(vouched.by, false);
        let for_whom = match started {
            Some(started) => ForWhom::AHold(asks, started),
            None => ForWhom::AnAgent(asks),
        };
        // Before it is told, so a refusal its session writes at once
        // is read as this carry's.
        let began = jiff::Timestamp::now();
        self.carry_from_here(target, (address, &said), (&by, for_whom), extra, first)
            .await?;
        let ordered = crate::carry::Ordered {
            by,
            why: why.to_owned(),
        };
        self.carry_on(
            (vec![target.clone()], whole, began),
            (quest.to_owned(), to.to_owned(), shares),
            (ordered, None),
            vouched,
            None,
        );
        Ok(())
    }

    /// The one of `sessions` that stands on this machine saying it
    /// runs `quest`, as its presence says it: the quest's seat here.
    fn one_session_of<'a>(
        &self,
        sessions: &'a [Session],
        quest: &str,
    ) -> Result<&'a Session, String> {
        let mut present = sessions.iter().filter(|one| {
            one.machine == self.machine && stands(one) && one.quest.as_deref() == Some(quest)
        });
        let (quest, here) = (quest.escape_debug(), &self.machine);
        match (present.next(), present.next()) {
            (Some(one), None) => Ok(one),
            (None, _) => Err(format!(
                "no session of {quest} stands on {here}, so none is carried"
            )),
            (Some(_), Some(_)) => Err(format!(
                "more than one session of {quest} stands on {here}, and a program's asking \
                 carries a quest's one seat alone, so none is carried"
            )),
        }
    }

    /// The fence this node itself said it started the hold of
    /// `target` in, where `target`, standing here by `address`, is a
    /// seat this node launched: its sessions run as an account of
    /// their own, so what says a hold's fence is this node's word
    /// alone, and the hold is the one this node's own word of the
    /// presence names ([`Self::hold_by_wake`]) and its listing holds the
    /// session in. No process is read for it: a room's node writes
    /// itself as the owner of each presence it keeps for a seat.
    pub(super) fn fence_of_hold(&self, target: &Session, address: &str) -> Result<Kind, String> {
        if !self.starts_apart {
            return Err(format!(
                "{}'s sessions run as its node's own account, which may write what says a \
                 hold's fence, so {address} is carried at no program's asking",
                self.machine
            ));
        }
        let hold = Self::hold_by_wake(target).filter(|hold| target.held.as_deref() == Some(*hold));
        let Some(hold) = hold else {
            return Err(format!(
                "this node names no hold of its own that {address} runs in, so the fence it \
                 runs in can't be told and it isn't carried"
            ));
        };
        holds_fence(self, hold)
    }

    /// Refuses a carry of the session `id`, standing here by
    /// `address`, while any carry of it from here is on its way,
    /// whoever asked it: still told to its session, or gone from
    /// here and not yet running where it went, as the person reads
    /// each ([`kept::judged`]). A seat's own asking and a program's
    /// are both held to it, at each judging: either asked again
    /// before a carry of the seat has landed, failed or stood stuck
    /// would otherwise have the seat told twice and two carries
    /// kept. Until 10 December 2026 a program's asking read only the
    /// carries made for a program or to ease the machine, and a
    /// seat's own read none. One still told to its session that
    /// another run of the node told holds nothing back: a carry
    /// is carried on from the memory of the node that told it, so
    /// nothing waits on that session now, and an asking let here
    /// tells it again with this node to carry it on. Which run
    /// told it is what its line says ([`Self::told_by_this_run`]),
    /// not what the clock reads since. One whose
    /// session has gone counts whenever it was kept, as before:
    /// whether anything carries that one on after a restart is
    /// not read here. Where the carries kept here can't be read,
    /// which are on their way can't be told, and the seat is told
    /// nothing ([`OnWay::Unread`]). Nothing is asked of what
    /// was seen of any session where no carry kept is of this one.
    pub(super) fn none_on_way(&self, id: &str, address: &str) -> Result<(), OnWay> {
        let now = jiff::Timestamp::now();
        let carries = self.carries_lately(now).map_err(OnWay::Unread)?;
        let of_it =
            |one: &&kept::Kept| one.said("session") == id && one.said("from") == self.machine;
        let of_it: Vec<&kept::Kept> = carries.iter().filter(of_it).collect();
        if of_it.is_empty() {
            return Ok(());
        }
        let sightings = self.sightings();
        let on_way = |one: &&&kept::Kept| {
            let seen = sightings.seen(one, self.handed(one));
            match kept::judged(one, &seen, now) {
                kept::State::Carrying => true,
                kept::State::Ordered => self.told_by_this_run(one),
                _ => false,
            }
        };
        match of_it.iter().find(on_way) {
            Some(one) => Err(OnWay::Told(format!(
                "{address} was told a carry to {} at {} that this node made and hasn't seen \
                 land, fail or stand stuck, so it is told no other yet",
                one.said("to"),
                one.at
            ))),
            None => Ok(()),
        }
    }

    /// Keeps `line`, a carry of a session here that this node
    /// tells, in its record of carries, saying as `run` the run of
    /// the node that told it: when this run began, which is what
    /// [`Self::told_by_this_run`] reads. A line that is no object
    /// is kept as it is.
    ///
    /// # Errors
    ///
    /// When the record can't be written.
    pub(super) fn keep_as_this_runs(&self, mut line: serde_json::Value) -> std::io::Result<()> {
        if let Some(line) = line.as_object_mut() {
            line.insert("run".to_owned(), self.run.began.into());
        }
        ordered::keep(&self.carries, &line)
    }

    /// Whether this run of the node told the carry `one`, kept
    /// here: its line's `run` is when this run began, as each
    /// carry this node keeps of a session here says
    /// ([`Self::keep_as_this_runs`]). A line that
    /// says no run, as one kept by a build from before a line said
    /// its run does, or says one that is no whole number, is read
    /// by its time, as every line was until then: told by this run
    /// where it was ordered no earlier than this run began, which
    /// a clock set back between the two reads wrongly. Two runs
    /// that began in one millisecond read as one run.
    fn told_by_this_run(&self, one: &kept::Kept) -> bool {
        let run = one.line.get("run").and_then(serde_json::Value::as_i64);
        let began = jiff::Timestamp::from_millisecond(self.run.began).ok();
        match run {
            Some(run) => run == self.run.began,
            None => began.is_none_or(|began| one.at >= began),
        }
    }

    /// Refuses a carry of `address` to `to` where that room holds
    /// the most sessions it holds, as this node counts it now
    /// ([`Self::full_now`]). Nobody asks that room whether it takes
    /// the seat before the seat is told, and the start that carries
    /// it on is placed only once the seat has left, so one this node
    /// can tell would be refused as full is refused here, as of a
    /// carry this node makes to ease itself. A room this node keeps
    /// no facts of is refused nothing here.
    pub(super) fn has_room(&self, to: &str, address: &str) -> Result<(), String> {
        let there = self
            .as_carried(self.others())
            .into_iter()
            .find(|one| one.name == to);
        match there.as_ref().and_then(|there| self.full_now(there)) {
            Some(most) => Err(full_for_a_carry(to, most, address)),
            None => Ok(()),
        }
    }
}

/// The reason a carry that `unit` on `from` asks for `why` is told
/// and kept by: who asked, then its own words. The unit's name is
/// held to [`UNIT_MOST`] bytes and the whole to what a room beside
/// takes of a seat's own arrival ([`crate::carry::sessions_why_holds`]),
/// so a reason that room would refuse is refused here, before the
/// seat is told; a blank reason or unit says nothing, and is
/// refused too.
pub(super) fn reason(unit: &str, from: &str, why: &str) -> Result<String, String> {
    let named = !unit.trim().is_empty() && unit.len() <= UNIT_MOST;
    let whole = format!("asked by {unit} on {from}: {why}");
    if named && !why.trim().is_empty() && crate::carry::sessions_why_holds(&whole) {
        return Ok(whole);
    }
    Err(format!(
        "a carry a program asks names the unit that asks, in {UNIT_MOST} bytes at most, and \
         says why, both with the machine that asks in a line of 1024 bytes at most that \
         holds no control or format character, so nothing was asked"
    ))
}

/// Why a carry of a session is refused for one of it on its way
/// ([`Shared::none_on_way`]).
pub(super) enum OnWay {
    /// One of it is on its way, as these words say to whoever asked.
    Told(String),
    /// Which are can't be told, the carries kept here being unread,
    /// as these words say, which name this node's files: the log has
    /// said them, and a seat is answered without them.
    Unread(String),
}

impl OnWay {
    /// Its words whole, as a program's asking on the machine that
    /// made this one is answered them.
    pub(super) fn said(self) -> String {
        match self {
            Self::Told(why) | Self::Unread(why) => why,
        }
    }
}

/// Refuses a carry of `address` to `to` at a program's asking where
/// a person took `quest` back from `to` on this machine
/// (`mycelium unshare`) and gave it there by hand no more since, or
/// stopped sharing the whole quest here with nobody sharing it here
/// by name since, or whether they took it back can't be told. A
/// carry's share step shares its quest by name and gives the room
/// it goes to the quest to write, so this carry, which no person
/// asked, would give again what a person took back. What it gives:
/// what a person took back from a machine stays back until a person
/// gives it, as of a carry this node makes to ease itself. It is
/// read as the carry is asked: a quest taken back once its carry is
/// kept is still given by it.
fn held_back(places: &Places, (quest, to): (&str, &str), address: &str) -> Result<(), String> {
    if places.ledgers().unshared(quest) {
        return Err(format!(
            "a person stopped sharing {quest} here and nobody shared it here by name since, \
             so {address} isn't carried at a program's asking"
        ));
    }
    match places.taken_back(to, quest) {
        Ok(None) => Ok(()),
        Ok(Some(_)) if places.given_by_hand_since(to, quest) => Ok(()),
        Ok(Some(at)) => Err(format!(
            "{quest} was taken back from {to} here at {at}, and no person gave it there by \
             hand since, so {address} isn't carried there at a program's asking"
        )),
        Err(error) => {
            said!(
                "whether {quest} was taken back from {to} here can't be told, so {address} \
                 isn't carried there: {error}"
            );
            Err(format!(
                "whether {quest} was taken back from {to} here can't be read now, as this \
                 node's log says why, so {address} isn't carried there at a program's asking"
            ))
        }
    }
}

/// Whether the machine that made `node`'s said `to` was given
/// `quest` ([`Places::sibling_given`]), the word the machine asked
/// starts a session's arrival by, and the word this node tells a
/// machine beside it from any other by, so `address` isn't told to
/// end for a start that machine would refuse, or was never asked
/// of. Where it hasn't said so, this asking is its word: it asks a
/// carry only to a machine it gave the quest, and what it says of
/// every machine it gave its quests may come a moment after, so the
/// node keeps `to` as given `quest`
/// ([`Places::given_as_asked`]) and its log says it did. What
/// that machine says next stands over it, as over all it said.
///
/// # Errors
///
/// Where `to` is none the record keeps: `node`'s machine, the one
/// that made it, or no machine's name; where the record keeps as
/// many machines as given `quest` as it keeps of one quest; and
/// where that word can't be read or kept, which only the log says
/// why, as it names this node's files, at a pace no asker chooses
/// ([`Shared::given_unread`]).
fn given<S: Store>(
    node: &Shared<S>,
    places: &Places,
    (to, quest): (&str, &str),
    address: &str,
) -> Result<(), String> {
    let here = &node.machine;
    match places.given_as_asked(here, to, quest) {
        Ok(AskedGiven::Said) => Ok(()),
        Ok(AskedGiven::Kept) => {
            said!(
                "{here} keeps {to} as given {quest} on the asking of the machine that made \
                 it, which asks a carry there and hadn't said so here"
            );
            Ok(())
        }
        Ok(AskedGiven::NoneBeside) => Err(format!(
            "{address} isn't carried: {here} carries its session at a program's asking \
             only to another machine made by the machine that made it, and {to:?} is \
             {here} itself, that machine, or no machine's name"
        )),
        Ok(AskedGiven::Past(most)) => Err(format!(
            "{address} isn't carried: {here} keeps {most} machines as given {quest}, the \
             most it keeps of one quest, and {to:?} is none of them, so its session is \
             carried to one of those or not at all"
        )),
        Err(error) => Err(node.given_unread((address, to), &error)),
    }
}
