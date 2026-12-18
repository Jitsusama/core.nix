//! A carry of every session of a quest on a worker machine to a
//! worker machine beside it, asked by a program on the machine that
//! made both ([`crate::wire::Request::CarryAsked`]). A quest's
//! sessions go together or not at all ([`super::carried::together`]).
//!
//! The person's own login could have an agents' machine carry its session
//! to the machine beside, and a session could ask it of itself. A program
//! on the machine that made the machines could not, so no session moved
//! between two machines without the person's hand or its own asking. This
//! is the machine's half of that: its own end of its maker's link hands the
//! node the ask, and the node tells its session, keeps the carry and
//! carries it on, as it carries on a session's own carry
//! ([`super::worker::carry`]).
//!
//! The carry is ordered by this node, `node@<machine>`, the name a
//! machine beside takes of the machine that asks it a session's arrival,
//! and never by the person. The unit that asked is no cell's address, so it
//! orders nothing: the reason opens by naming it, and the kept line says it
//! in a word of its own, `askedBy`. The mover's counts take such a line as
//! one of the node's own, which it is.
//!
//! Who asks is believed as a mark asked laid or lifted is
//! ([`super::braked`]): only an asker that hands on the word of the
//! machine this node reads for itself as the one that made it, or
//! of the machine whose node this machine names as its emptier
//! ([`Shared::emptied_by`]), which it takes only as root's file here
//! lets it. Such an emptier gives no machine a hypha, so its carry
//! lands only where the maker said the hypha was given. What
//! the node would not carry it refuses before the session is told: the
//! machine named must be another that machine made, which its word
//! or this asking of its own says was given the quest, or, of a
//! quest that ended here, one this node carries to on its own word
//! ([`given`]),
//! each session of the quest here must stand in a hold this node
//! itself says it started looser than strict, and the whole reason
//! must be one the machine beside takes.
//!
//! The cell that started a lane here asks its carry from the machine
//! it stands on, in a request of its own, judged by this node's book
//! of who began each hold and never as a program's ([`started`]).

// Who asked a carry, as its kept line says it.
mod asked_by;
// The carry a lane's starter asks.
mod started;

pub(super) use asked_by::AskedBy;

use std::sync::Arc;

use super::carried::together::{Going, Partly, carries, named, parted, told_as};
use super::carried::{order_stands, paced};
use super::weighed::Owing;
use super::worker::carry::holds_fence;
use super::{Shared, Vouched, asks_in, carries_whole, full_for_a_carry};
use crate::carry::{ease, easing, kept, ordered};
use crate::declared::Kind;
use crate::record::Session;
use crate::share::exchange::{AskedGiven, Places};
use crate::store::Store;
use crate::wire::{By, ByAProgram, CarryAsked, Reply, Request, Response};

/// The most bytes of a unit's name a carry asked by a program says.
const UNIT_MOST: usize = 128;

/// How the refusal of a carry asked with no reason, or by a unit
/// that names none, opens ([`reason`]): what a taking back, which
/// says no reason, is answered by a node from before one, so the
/// node that asked it tells that answer by these words.
pub(super) const SAYS_NO_WHY: &str = "a carry a program asks names the unit that asks, in ";

/// Whether `asked` is a carry of this machine's sessions that another
/// machine's program or cell asks ([`Shared::carry_said`]).
pub(super) const fn is_one(asked: &Request) -> bool {
    matches!(asked, Request::CarryAsked(_) | Request::CarryStart(_))
}

impl<S: Store> Shared<S> {
    /// Carries every session of the quest `asked` names that stands
    /// here to the machine beside it names, for the program it says
    /// asks: told, kept and carried on by this node under its own
    /// name, or refused with no session told. Answers each session
    /// as handed to this node. The log says each ask of an asker it
    /// believed whose unit and reason it took, and how that ended.
    /// Of an asker it doesn't believe it says at most what this node
    /// read of the machine that asker named
    /// ([`Self::hands_on_a_word_it_takes`]), and nothing else.
    ///
    /// Where the asking says how long its order stands, each session
    /// is told until when, the answer says it too, and this node
    /// waits a refusal out so long ([`order_stands`]). One that says
    /// the order is taken back carries nothing: it is believed as a
    /// carry is, and then each session here is told so
    /// ([`Self::order_taken_back`]). While this machine names a
    /// node as its emptier, a carry is taken from that node's
    /// machine alone ([`Self::takes_its_emptiers`]); an order is
    /// taken back whoever empties, since that moves nothing.
    ///
    /// One that names a lane's starter is refused whole, before
    /// anything is read of its asker ([`ByAProgram::no_programs`]).
    pub(super) async fn carry_asked(&self, asked: CarryAsked) -> Reply {
        let CarryAsked {
            quest,
            to,
            from,
            asked: by,
        } = asked;
        by.no_programs(&self.machine).map_or(Ok(()), Err)?;
        let ByAProgram {
            unit,
            why,
            standing,
            ..
        } = by;
        self.hands_on_a_word_it_takes(&from).await?;
        standing.refused(&self.machine).map_or(Ok(()), Err)?;
        if standing.withdrawn {
            return self.order_taken_back((&quest, &to), (&from, &unit)).await;
        }
        self.takes_its_emptiers(&from)?;
        let why = reason(&unit, &from, &why)?;
        let until = order_stands::until(standing, jiff::Timestamp::now());
        let told = self
            .carry_session_asked((&quest, &to), (&from, &unit), (&why, until))
            .await;
        let asks = format!(
            "the carry of {} to {} that {} on {} asks",
            quest.escape_debug(),
            to.escape_debug(),
            unit.escape_debug(),
            from.escape_debug()
        );
        match told {
            Ok(addresses) => {
                said!(
                    "{} {asks}, and this node {}",
                    told_as(&addresses),
                    carries(&addresses)
                );
                let mut answer = serde_json::json!({
                    "step": "handed", "state": "done", "machine": to,
                    "sessions": [], "handed": addresses,
                });
                if let Some(until) = until {
                    answer[order_stands::UNTIL] = order_stands::said(until).into();
                }
                Ok(Response::Carried(answer))
            }
            Err(why) => {
                said!("{asks} isn't made: {why}");
                Err(why)
            }
        }
    }

    /// Answers `asked`, a carry of sessions here that a program
    /// ([`Self::carry_asked`]) or a lane's starter
    /// ([`Self::carry_start`]) asks from another machine, each by
    /// its own terms; any other ask comes here by no road.
    pub(super) async fn carry_said(&self, asked: Request) -> Reply {
        match asked {
            Request::CarryAsked(asked) => self.carry_asked(asked).await,
            Request::CarryStart(asked) => self.carry_start(asked).await,
            _ => Err(format!("{} read no carry asked of it", self.machine)),
        }
    }

    /// Refuses a carry while the person's stop of agents' starts
    /// stands or can't be told, since the start that carries a
    /// session on is this node's as an agent.
    fn agents_may_start(&self) -> Result<(), String> {
        if !self.starts.stopped() {
            return Ok(());
        }
        Err(format!(
            "the person stopped agents starting sessions, or whether they did can't be \
             told, and the start that carries a seat on is {}'s as an agent, so its \
             seat isn't carried",
            self.machine
        ))
    }

    /// Refuses an asker that doesn't hand on the word of `from` as
    /// the machine that made this one, as [`Self::is_its_makers`]
    /// believes an asker that says a start is its maker's, or as
    /// the machine whose node this machine names as its emptier now
    /// ([`Self::emptied_by`]). Where a person works that asker is
    /// believed whichever machine it names, so the node reads for
    /// itself that the one named made this one, as it does where
    /// none works; the log says what it read where it didn't, once
    /// for each reason while the node runs. An emptier that isn't
    /// its maker is believed of the same asker, the end of a link,
    /// and only where this node reads its maker for itself: the
    /// name is taken by that reading. The refusal names nothing the
    /// asker chose.
    async fn hands_on_a_word_it_takes(&self, from: &str) -> Result<(), String> {
        let judged = self.judged().await;
        let maker = self.reads_its_maker().ok();
        let emptiers = maker.as_deref().filter(|maker| *maker != from);
        let emptiers = emptiers.filter(|_| self.emptied_by().as_deref() == Some(from));
        let whose = emptiers.unwrap_or(from);
        if judged.is_ok_and(|(by, claims)| self.is_its_makers((true, whose), by, &claims)) {
            if emptiers.is_some() {
                return Ok(());
            }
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
        Err(self.takes_no_word_of_it())
    }

    /// The refusal of an asker that hands on no word this machine
    /// takes a program's carry on, which names nothing it chose.
    fn takes_no_word_of_it(&self) -> String {
        format!(
            "{} carries a session for a program only on the word of its maker or of an \
             emptier its record names, and this asker isn't believed to hand on either's \
             word: ask on one of those machines",
            self.machine
        )
    }

    /// Whether `from`, whose program's carry is judged now, asks as
    /// the emptier this machine names and not as its maker: read
    /// again under the lock carries are made under, since the name
    /// the asker was believed by may have gone while the carry
    /// waited its turn.
    ///
    /// # Errors
    ///
    /// Where this machine names another node now
    /// ([`Self::takes_its_emptiers`]), and where `from` is neither
    /// its maker nor the emptier it names.
    fn asks_as_its_emptier(&self, from: &str) -> Result<bool, String> {
        self.takes_its_emptiers(from)?;
        if self.reads_its_maker().is_ok_and(|maker| maker == from) {
            return Ok(false);
        }
        if self.emptied_by().as_deref() == Some(from) {
            return Ok(true);
        }
        Err(self.takes_no_word_of_it())
    }

    /// Tells every session of `quest` standing here the carry to
    /// `to` that `unit` on `from` asks for `why`, the reason whole,
    /// and carries them on together; answers the address each goes
    /// by. Each thing this refuses it refuses for them all, before
    /// any is told: while the person's stop of agents' starts stands
    /// or can't be told, since the start that carries a session on
    /// is this node's as an agent; a quest with no session here; a
    /// session held here in another quest; a hold that isn't this
    /// node's own word, or that it says runs strict
    /// ([`Self::fence_of_hold`]); a machine its maker didn't say was
    /// given the quest ([`given`]); an asker whose word it takes no
    /// more ([`Self::asks_as_its_emptier`]); a quest a person took back from
    /// that machine here ([`held_back`]); a machine that holds too
    /// many sessions to take them ([`Self::takes_them_all`]); a
    /// session that ran here again after its most failed carries
    /// this hour ([`Self::came_back_its_most`]), since this carry is
    /// an agent's and closes it once more; and ground a session
    /// couldn't land on ([`Self::carry_each_from_here`]). What each
    /// gives: no session is told to end for a start that check shows
    /// would be refused, a program's word gives nothing again that a
    /// person took back, no program closes one session without end,
    /// and no quest is left running on two machines.
    async fn carry_session_asked(
        &self,
        quest_to: (&str, &str),
        from_unit: (&str, &str),
        why: order_stands::Why<'_>,
    ) -> Result<Vec<String>, String> {
        let mut first = Owing::default();
        let asked = (quest_to, from_unit, why);
        let came = self.carry_session_judged(asked, &mut first).await;
        if !self.asks_first(&mut first).await? {
            return came.map_err(|unmade| unmade.why);
        }
        let came = self.carry_session_judged(asked, &mut first).await;
        came.map_err(|unmade| unmade.why)
    }

    /// [`Self::carry_session_asked`], judged once from its beginning
    /// under the lock carries are made under, and made where nothing
    /// is owed the machine it goes to: `first` says what is, and what
    /// that machine said yes to ([`Self::let_each_first`]).
    async fn carry_session_judged(
        &self,
        ((quest, to), (from, unit), why): ((&str, &str), (&str, &str), order_stands::Why<'_>),
        first: &mut Owing,
    ) -> Result<Vec<String>, Partly> {
        let none = |why: String| Partly { told: 0, why };
        self.agents_may_start().map_err(none)?;
        // Its sessions are read once the lock is held, so one told a
        // carry since is seen.
        let _carrying = self.carrying.lock().await;
        let emptiers = self.asks_as_its_emptier(from).map_err(none)?;
        let sessions = self.lock().state.sessions();
        let (all, shares, recorded) = self.quests_all_here(&sessions, quest).map_err(none)?;
        let word =
            |address: &str, id: &str| given(self, &shares, (to, quest, emptiers), (address, id));
        let going = self
            .each_going(all, &shares, (quest, to), first, word)
            .map_err(none)?;
        let ids: Vec<&str> = going.iter().map(|one| easing::id(one.target)).collect();
        let whole = carries_whole(recorded, (quest, &ids, &self.machine), &sessions);
        self.told_and_carried_on(
            &going,
            (quest, to),
            (shares, whole),
            (
                AskedBy::Unit {
                    machine: from,
                    unit,
                },
                why,
            ),
            first,
        )
        .await?;
        Ok(going.into_iter().map(|one| one.address).collect())
    }

    /// The sessions of `all`, one hypha's standing here, as a carry
    /// to `to` takes them, each with the fence its hold began in;
    /// one refused refuses them all. Each is judged in one order:
    /// its hold's fence ([`Self::fence_of_hold`]), none of it on its
    /// way ([`Self::none_on_way`]), `on_its_word`, which is asked
    /// its address and id and says whether it goes on this
    /// machine's own word, and that it lands and isn't paced
    /// ([`Self::lands_and_is_paced`]). `first` is told `to` for one
    /// that goes on that word.
    fn each_going<'a>(
        &self,
        all: Vec<(&'a Session, String)>,
        shares: &Places,
        (quest, to): (&str, &str),
        first: &mut Owing,
        on_its_word: impl Fn(&str, &str) -> Result<bool, String>,
    ) -> Result<Vec<Going<'a>>, String> {
        let mut going = Vec::new();
        for (target, address) in all {
            let started = self.fence_of_hold(target, &address)?;
            let id = easing::id(target);
            self.none_on_way(id, &address).map_err(OnWay::said)?;
            let its_own = on_its_word(&address, id)?;
            self.lands_and_is_paced(shares, (quest, to), (id, &address))?;
            if its_own {
                first.goes_on_its_word(to);
            }
            let started = Some(started);
            going.push(Going {
                target,
                address,
                started,
            });
        }
        Ok(going)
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
        held_back(shares, &self.machine, (quest, to), address)?;
        self.has_room(to, address)?;
        self.came_back_its_most(paced::Asks::Program, (id, address))
    }

    /// Tells each of `going`, the sessions of `quest` standing here,
    /// the carry to `to` that `asked_by` asks for `why`,
    /// the reason whole, under this node's own name, keeps each
    /// naming who asked and carries them on together, from `shares`
    /// and with the quest's own trees where `whole`. The start that
    /// carries each on is asked as the node, an agent in the agent
    /// fence, and charged to the first of them. Each is judged in
    /// the fence this node said it started its hold in
    /// ([`ForWhom::AHold`]), or, where none is given, in the fence
    /// the session claims and its process shows
    /// ([`ForWhom::AnAgent`]). Its caller holds the lock carries are
    /// made under, and where the machine they go to is asked first
    /// this refuses and `first` says so ([`Self::let_each_first`]).
    /// Where `until` says a time, each is told its order stands
    /// until then, each line kept says it, and this node holds the
    /// order as one whose refusal it waits out
    /// ([`order_stands::Orders`]).
    ///
    /// # Errors
    ///
    /// Why none was told; or, where a later one could not be kept or
    /// told, how many were told before it, which are carried on
    /// without the quest's own trees, which were not, and that the
    /// asking made again takes those.
    pub(super) async fn told_and_carried_on(
        &self,
        going: &[Going<'_>],
        (quest, to): (&str, &str),
        (shares, whole): (Arc<Places>, bool),
        (asked_by, (why, until)): (AskedBy<'_>, order_stands::Why<'_>),
        first: &mut Owing,
    ) -> Result<(), Partly> {
        self.takes_them_all(to, (going.len(), &named(going)))
            .map_err(|why| Partly { told: 0, why })?;
        let charged = going.first().map(|one| easing::id(one.target).to_owned());
        let by = ease::by(&self.machine);
        let said = serde_json::json!({ "act": ordered::ACT, "to": to, "why": why });
        let mut extra = serde_json::json!({ "asker": by, "quest": quest });
        let (word, who) = asked_by.kept();
        extra[word] = who;
        if let Some(until) = until {
            extra[order_stands::UNTIL] = order_stands::said(until).into();
        }
        // Asked as the node, in the agent fence, which is as loose as
        // a hold it carries so was started, and charged to the
        // session.
        let vouched = Vouched {
            by: By::Agent(Kind::Fence),
            charged,
            unfenced: None,
            sprouted_from: None,
        };
        let asks = asks_in(vouched.by, false);
        // Before any is told, so a refusal a session writes at once
        // is read as this carry's.
        let began = jiff::Timestamp::now();
        let came = self
            .carry_each_from_here(going, (&said, &by, began), asks, &extra, first)
            .await;
        let told = match &came {
            Ok(()) => going.len(),
            Err(Partly { told: 0, .. }) => return came,
            Err(partly) => partly.told,
        };
        if let Some(until) = until {
            self.run.orders.told((quest, to), began, until);
        }
        let ordered = crate::carry::Ordered {
            by,
            why: why.to_owned(),
        };
        let (told, untold, whole) = parted(going, told, whole);
        let sessions = told.iter().map(|one| one.target.clone()).collect();
        self.carry_on(
            (sessions, whole, began),
            (quest.to_owned(), to.to_owned(), shares),
            ordered,
            vouched,
            None,
        );
        came.map_err(|partly| Partly {
            told: partly.told,
            why: format!(
                "{}; told by then, and carried on to {to}: {}; told nothing, and still on \
                 {}: {}; ask the carry again once those told have left, and it takes the rest",
                partly.why,
                named(told),
                self.machine,
                named(untold)
            ),
        })
    }

    /// The fence this node itself said it started the hold of
    /// `target` in, where `target`, standing here by `address`, is a
    /// session this node launched: its sessions run as an account of their
    /// own, so what says a hold's fence is this node's word alone, and the
    /// hold is the one this node's own word of the presence names
    /// ([`Self::hold_by_wake`]) and its listing holds the session in. No
    /// process is read for it: an agents' machine's node writes itself as
    /// the owner of each presence it keeps for a session.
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
    /// One its session refused is on its way too while its order
    /// stands and this node waits the refusal out
    /// ([`order_stands::Orders::waits`]): its session goes yet, and
    /// told again it would be carried on twice.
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
                kept::State::Refused(_) => self.run.orders.waits(one.said("quest"), one.said("to")),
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

    /// Refuses a carry of `address` to `to` where that machine holds the
    /// most sessions it holds, as this node counts it now
    /// ([`Self::full_now`]). Nobody asks that machine whether it takes the
    /// session before the session is told, and the start that carries it on
    /// is placed only once the session has left, so one this node can tell
    /// would be refused as full is refused here, as of a carry this node
    /// makes to ease itself. An agents' machine this node keeps no facts of
    /// is refused nothing here.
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
/// held to [`UNIT_MOST`] bytes and the whole to what a machine beside takes
/// of a session's own arrival ([`crate::carry::sessions_why_holds`]), so a
/// reason that machine would refuse is refused here, before the session is
/// told; a blank reason or unit says nothing, and is refused too.
pub(super) fn reason(unit: &str, from: &str, why: &str) -> Result<String, String> {
    let named = !unit.trim().is_empty() && unit.len() <= UNIT_MOST;
    let whole = format!("asked by {unit} on {from}: {why}");
    if named && !why.trim().is_empty() && crate::carry::sessions_why_holds(&whole) {
        return Ok(whole);
    }
    Err(format!(
        "{SAYS_NO_WHY}{UNIT_MOST} bytes at most, and says why, both with the machine that \
         asks in a line of 1024 bytes at most that holds no control or format character, so \
         nothing was asked"
    ))
}

/// Why a carry of a session is refused for one of it on its way
/// ([`Shared::none_on_way`]).
pub(super) enum OnWay {
    /// One of it is on its way, as these words say to whoever asked.
    Told(String),
    /// Which are can't be told, the carries kept here being unread,
    /// as these words say, which name this node's files: the log has
    /// said them, and a session is answered without them.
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
/// a person took `quest` back from `to` on this machine, `here`
/// (`mycelium unshare`) and gave it there by hand no more since, or
/// stopped sharing the whole quest here with nobody sharing it here
/// by name since, or whether they took it back can't be told. A
/// carry's share step shares its quest by name and gives the machine it
/// goes to the quest to write, so this carry, which no person asked, would
/// give again what a person took back. What it gives: what a person took
/// back from a machine stays back until a person gives it, as of a carry
/// this node makes to ease itself. It is read as the carry is asked: a
/// quest taken back once its carry is kept is still given by it.
fn held_back(
    places: &Places,
    here: &str,
    (quest, to): (&str, &str),
    address: &str,
) -> Result<(), String> {
    if places.ledgers().unshared(quest) {
        return Err(format!(
            "a person stopped sharing {quest} on {here} and nobody shared it by name since, \
             so {address} isn't carried at a program's asking"
        ));
    }
    match places.taken_back(to, quest) {
        Ok(None) => Ok(()),
        Ok(Some(_)) if places.given_by_hand_since(to, quest) => Ok(()),
        Ok(Some(at)) => Err(format!(
            "{quest} was taken back from {to} on {here} at {at}, and no person gave it back \
             by hand since, so {address} isn't carried to {to} at a program's asking"
        )),
        Err(error) => {
            said!(
                "whether {quest} was taken back from {to} here can't be told, so {address} \
                 isn't carried there: {error}"
            );
            Err(format!(
                "whether {quest} was taken back from {to} on {here} can't be read now, as \
                 this node's log says why, so {address} isn't carried to {to} at a program's \
                 asking"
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
/// A quest that ended here is given to no machine by the machine
/// that made this one, so of such a quest the asking is no word of
/// a gift and nothing is kept by it: where that machine hasn't said
/// `to` was given `quest`, the session standing here by `address`,
/// `session` by its id, goes on this machine's own word, as its own
/// carry would ([`Shared::carries_on_its_word`]), and the log says
/// so. Answers whether it goes so.
///
/// An emptier that isn't the maker (`emptiers`) gives no machine a
/// hypha, so its asking is no word of a gift either: nothing is
/// kept by it, and a session of a hypha that goes on lands only
/// where the maker said `to` was given it.
///
/// # Errors
///
/// Where `to` is none the record keeps: `node`'s machine, the one
/// that made it, or no machine's name; where the record keeps as
/// many machines as given `quest` as it keeps of one quest; where
/// an emptier asks and the maker hasn't said `to` was given it; where
/// the quest ended here and the carry goes on no word of this
/// machine's own; and where that word can't be read or kept, which
/// only the log says why, as it names this node's files, at a pace
/// no asker chooses ([`Shared::given_unread`]).
fn given<S: Store>(
    node: &Shared<S>,
    places: &Places,
    (to, quest, emptiers): (&str, &str, bool),
    (address, session): (&str, &str),
) -> Result<bool, String> {
    let here = &node.machine;
    if places.ended(quest) {
        return match places.sibling_given(to, quest) {
            Ok(true) => Ok(false),
            Ok(false) => {
                node.carries_on_its_word(to, address, (session, quest))?;
                said!(
                    "{here} carries {address} to {to} on its own word at a program's \
                     asking: {quest} ended here, and the machine that made {here} gives a \
                     hypha that ended to no machine"
                );
                Ok(true)
            }
            Err(error) => Err(node.given_unread((address, to), &error)),
        };
    }
    if emptiers {
        return match places.sibling_given(to, quest) {
            Ok(true) => Ok(false),
            Ok(false) => Err(format!(
                "{here} carries {address} at its emptier's asking only to a machine its \
                 maker said was given {quest}, and {to:?} isn't one: carry it to one \
                 that is, or ask on its maker"
            )),
            Err(error) => Err(node.given_unread((address, to), &error)),
        };
    }
    match places.given_as_asked(here, to, quest) {
        Ok(AskedGiven::Said) => Ok(false),
        Ok(AskedGiven::Kept) => {
            said!(
                "{here} keeps {to} as given {quest} on the asking of the machine that made \
                 it, which asks a carry there and hadn't said so here"
            );
            Ok(false)
        }
        Ok(AskedGiven::NoneBeside) => Err(format!(
            "{address} isn't carried: {here} carries its session at a program's asking \
             only to another machine made by the machine that made it, and {to:?} is \
             {here} itself, that machine, or no machine's name"
        )),
        Ok(AskedGiven::Past(most)) => Err(format!(
            "{address} isn't carried: {here} keeps {most} machines as given {quest}, the \
             most it keeps of one hypha, and {to:?} is none of them, so its session is \
             carried to one of those or not at all"
        )),
        Err(error) => Err(node.given_unread((address, to), &error)),
    }
}
