//! The machine a carry goes to, asked before the session is told anything.
//!
//! On 10 December 2026 a seat on one room was carried to a room
//! beside it whose launcher took no arrival. The seat was told, wrote
//! its handover and ended where it ran; the start that was to bring
//! it back ran as any fenced command there and started no session.
//! Every step before the telling had judged the carry by what the
//! leaving room knew of the other, and nothing had asked that room.
//!
//! So an agents' machine's node carrying a session to a machine beside asks
//! two things first, with the session still running and nothing kept:
//!
//! - what the machine it goes to declares of itself: that its launcher
//!   makes an arrival a session there (`arrives_fenced`). An agents'
//!   machine that doesn't say so is no machine to carry a session to. Only
//!   the machine knows it, and no ask of its node could find it out.
//! - the machine's own end of the link between them, once
//!   ([`crate::link::starts::Asks::weigh`]): whether it would let
//!   the arrival this carry will ask, judged there by the steps the
//!   arrival itself is judged by, with nothing marked, handed on or
//!   started.
//!
//! Anything but a yes refuses the carry here, saying why: a no in
//! the other machine's words, a silence past the ask's bound, a link that
//! is down or too old to carry the ask. It is asked once and never again of
//! itself: a carry asked anew asks anew.
//!
//! The ask waits on another machine, so it is made with nothing
//! held: the lock every carry here is judged and kept under
//! (`carrying`) is let go for it. A carry is judged once under that
//! lock, and where it would be made and its room must be asked
//! first it comes back owing the ask ([`Owing`]), having written
//! nothing. The room is asked, [`ASKED_WITHIN`] at most from the
//! first of it to its answer, the dial of a link let rest among
//! that; and with its yes the carry is judged again from its
//! beginning under the lock, so one told a carry in between is seen
//! as it would be by any carry asked then. A yes is a yes to one
//! carry, of one session to one room in one quest by one asker for
//! one reason ([`Ask`]): where the carry judged again is another,
//! it is refused, and asked anew asks anew. Until 10 December 2026
//! the ask was awaited under the lock, for as long as thirty-five
//! seconds, and every other carry on the machine waited behind it.
//!
//! What it can't foresee: a launcher that starts the arrival and
//! dies, a node that refuses to place the start when it comes, or a
//! mark that can't be made then. Those leave the session ended with its
//! arrival failed, which the node of the machine it left mends by what the
//! other machine's node answers after ([`super::unbegun`]).
//!
//! The person's own carry of a session between two machines is held to the
//! first of these alone ([`Shared::arrives_beside`]): the machine that made
//! both tells the machine it goes to of that carry as it asks it here, over
//! another link than the one this machine would ask on, so an ask made here
//! could come before that word and be refused for want of it.
//!
//! A session's own carry to a worker machine the maker of both named
//! no machine beside this one is asked the same two things
//! ([`Shared::carries_on_its_word`]): it goes on this machine's own
//! word, and only that machine's yes says it takes it so. One judge
//! says on whose word such a carry goes ([`Shared::on_whose_word`]),
//! asked of it at the worker socket and at the node's own
//! ([`Shared::own_socket_judged`]).

use super::Shared;
use crate::carry::ordered::lands;
use crate::carry::{Done, Ordered, easing, kept};
use crate::record::Session;
use crate::share::exchange::Places;
use crate::store::Store;
use crate::wire::Response;
use std::time::Duration;

/// The longest a machine beside is waited on for its yes, from the first of
/// the ask to its answer, the dial of a link let rest among it: a session's
/// carry is asked by a command that waits, and every step before this one
/// answers at once.
pub(super) const ASKED_WITHIN: Duration = Duration::from_secs(10);

/// What refuses a carry at its first judging where the machine it goes to
/// must be asked first: never shown, since whoever judged it asks and
/// judges it again ([`Shared::asks_first`]).
const OWED: &str = "the room it goes to is asked first, with no carry's lock held";

/// One carry as the machine it goes to is asked of it: the session, the
/// address it stands by here, its quest, the machine, who ordered it and
/// why. A yes is to these and no others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ask {
    session: String,
    address: String,
    quest: String,
    to: String,
    by: String,
    why: String,
}

impl Ask {
    /// The ask of the carry of `target`, standing here by `address`,
    /// to `to` in `quest`, as ordered by `by` for `why`.
    pub(super) fn of(
        target: &Session,
        address: &str,
        (quest, to): (&str, &str),
        (by, why): (&str, &str),
    ) -> Self {
        Self {
            session: easing::id(target).to_owned(),
            address: address.to_owned(),
            quest: quest.to_owned(),
            to: to.to_owned(),
            by: by.to_owned(),
            why: why.to_owned(),
        }
    }
}

/// What one carry carries between its two judgings: each ask its
/// first judging found it owes the machine it goes to, one a
/// session it carries, and each ask that machine said yes to.
#[derive(Debug, Default)]
pub(super) struct Owing {
    owed: Vec<Ask>,
    let_by: Vec<Ask>,
    /// The machine its carry goes to on this machine's own word,
    /// where it does: asked first as a machine beside is.
    on_its_word: Option<String>,
}

impl Owing {
    /// Says the carry this is of goes to `to` on this machine's own
    /// word ([`Shared::carries_on_its_word`]), so `to` is asked first
    /// though the machine that made this one named it no machine
    /// beside.
    pub(super) fn goes_on_its_word(&mut self, to: &str) {
        self.on_its_word = Some(to.to_owned());
    }
}

impl<S: Store> Shared<S> {
    /// Whether `to` is a machine beside this one, itself an agents'
    /// machine: this machine keeps the machine that made it, and that
    /// machine named `to` a machine beside, which is neither this machine
    /// nor that one. A machine nothing is kept as having made is no agents'
    /// machine, and has none beside it.
    ///
    /// # Errors
    ///
    /// What couldn't be read, where the record of which machine made
    /// this one or of the machines it named can't be: a machine this one
    /// can't tell from a machine beside is never taken for none, since that
    /// let a carry to it go unasked. Where the record of its maker is what
    /// can't be read, that is every machine, the one that made it among
    /// them, since it can't tell which that is. A record of its maker that
    /// is there and names no machine is one it can't read, as the machines'
    /// record reads it ([`crate::share::exchange::Places::sibling_named`]);
    /// an empty one is none kept.
    pub(super) fn is_a_machine_beside(&self, to: &str) -> Result<bool, String> {
        let Some(shares) = &self.shares else {
            return Ok(false);
        };
        let maker = shares
            .maker()
            .map_err(|error| format!("made-by: {error}"))?;
        if to == self.machine || maker.as_deref() == Some(to) {
            return Ok(false);
        }
        // With no maker kept this names no machine, having said
        // first where the maker's record is one it can't read.
        (shares.sibling_named(to)).map_err(|error| error.to_string())
    }

    /// Whether the session's own carry of the session standing here
    /// by `address`, `held` by its id and the quest it is carried
    /// in, may go to `to` on this machine's own word, the machine
    /// that made this one having said nothing of `to` and that
    /// quest: `to` is a worker machine this node hears beside it,
    /// neither this machine nor the one that made it, and the quest
    /// is shown to be of this node's realm, with its documents sent
    /// ([`Self::carried_on_its_word`]), and this machine's record of
    /// carries says it sent `to` fewer hyphae on its own word than a
    /// machine takes on one machine's, or that one among them
    /// ([`Self::sends_one_more`]). Whether `to` takes it so is
    /// its own to answer, asked first ([`Self::let_first`]).
    ///
    /// # Errors
    ///
    /// Why the carry isn't made, before `to` is asked anything.
    pub(super) fn carries_on_its_word(
        &self,
        to: &str,
        address: &str,
        held: (&str, &str),
    ) -> Result<(), String> {
        let here = &self.machine;
        let maker = (self.shares.as_ref()).and_then(|shares| shares.maker().ok().flatten());
        if !self.hears_a_worker(to, maker.as_deref()) {
            let to = crate::sprout::said_back(to);
            return Err(format!(
                "{here} hears no worker machine {to} beside it, so {address} isn't carried \
                 there: ask the same carry to one beside {here}"
            ));
        }
        self.carried_on_its_word(address, held, to)?;
        self.sends_one_more(to, address, held.1)
    }

    /// Whether a carry of the session by `address` in `quest` may
    /// ride this machine's own word to `to` by what this machine
    /// sent it so already ([`lands::lands_on`], asked of `to`
    /// alone). A machine takes so many hyphae on one machine's word
    /// and refuses the arrival of one more, which it is asked once
    /// the session has ended here; so one more is refused here,
    /// with the session still running, by this node's own count and
    /// no word of that machine's. Nothing is kept of a carry refused
    /// so, so asked again it is refused again.
    ///
    /// A record of carries that can't be read holds nothing back
    /// here: each judging of a carry refuses it for that, as which
    /// of its carries are on their way can't be told
    /// ([`Self::none_on_way`]).
    ///
    /// # Errors
    ///
    /// Where `to` takes no hypha more on this machine's word.
    fn sends_one_more(&self, to: &str, address: &str, quest: &str) -> Result<(), String> {
        let Some(mut sent) = self.sent_on_its_word() else {
            return Ok(());
        };
        let here = &self.machine;
        match lands::lands_on(quest, [to], &mut sent) {
            Ok(_) => Ok(()),
            Err(lands::Full(_)) => Err(format!(
                "{here} has sent {to} {} hyphae on its own word, its most to one machine, \
                 and {address}'s is none of them, so it isn't carried: ask for another \
                 machine",
                sent.to(to)
            )),
        }
    }

    /// The hyphae this machine's record of carries says it sent
    /// each machine on its own word ([`lands::Sent`]): every carry
    /// it keeps from here, but one to a machine that the machine
    /// that made this one said was given that hypha, which rides
    /// that word. What that machine said of a pair that can't be
    /// read is read as nothing said, so the carry counts. None
    /// where the record can't be read.
    pub(super) fn sent_on_its_word(&self) -> Option<lands::Sent> {
        let kept = kept::read(&self.carries, jiff::Timestamp::MIN).ok()?;
        let given = |to: &str, quest: &str| {
            let places = self.shares.as_ref();
            places.is_some_and(|places| places.sibling_given(to, quest).unwrap_or(false))
        };
        Some(lands::Sent::of(&kept, &self.machine, given))
    }

    /// Whether `to` is a worker machine this node hears beside it:
    /// one that declares itself a worker, and neither this machine
    /// nor `maker`, the machine that made it.
    fn hears_a_worker(&self, to: &str, maker: Option<&str>) -> bool {
        let works = |one: &crate::facts::Machine| {
            let said = one.declared.as_ref();
            one.name == to && said.is_some_and(|said| said.is_worker(&self.guarded))
        };
        to != self.machine && maker != Some(to) && self.as_carried(self.others()).iter().any(works)
    }

    /// Whether the carry of the session standing here by `address`,
    /// `session` by its id, to `to` in `quest` goes on this machine's
    /// own word: not where the machine that made this one said `to`
    /// was given `quest` ([`Places::sibling_given`]), the word the
    /// machine asked starts a session's own arrival by first; and
    /// where it said no such thing, only where this machine may
    /// carry it there on its own ([`Self::carries_on_its_word`]).
    /// Read before `address` is told anything, so it isn't told to
    /// end for a start that machine would refuse.
    ///
    /// # Errors
    ///
    /// Where that machine said no such thing and the carry goes on
    /// no word of this machine's own; and where that word can't be
    /// read, which only the log says why, as it names this node's
    /// files, at a pace no session chooses ([`Self::given_unread`]).
    pub(super) fn on_whose_word(
        &self,
        places: &Places,
        (to, quest): (&str, &str),
        (address, session): (&str, &str),
    ) -> Result<bool, String> {
        match places.sibling_given(to, quest) {
            Ok(true) => Ok(false),
            Ok(false) => self
                .carries_on_its_word(to, address, (session, quest))
                .map(|()| true),
            Err(error) => Err(self.given_unread((address, to), &error)),
        }
    }

    /// Holds a session's own carry asked at this node's own socket
    /// to what its worker socket holds one to
    /// ([`Self::on_whose_word`]), where this machine keeps a machine
    /// as having made it and `to` is a worker machine it hears
    /// beside, neither itself nor that machine: the carry of the
    /// session `held` names, by the address it stands here by and
    /// its id, to `to` in `quest`, shared from `places`. Where it
    /// goes on this machine's own word `first` is told so, and `to`
    /// is asked first ([`Self::let_first`]). A carry to any other
    /// machine is held to nothing here, the machine that made this
    /// one among them, since this socket carries a session home
    /// too. Nor is one from a machine that keeps no maker, which
    /// has no machine beside it, or can't read which it keeps,
    /// which the ask of the machine it goes to refuses.
    ///
    /// # Errors
    ///
    /// As [`Self::on_whose_word`] says.
    pub(super) fn own_socket_judged(
        &self,
        places: &Places,
        (to, quest): (&str, &str),
        held: (&str, &str),
        first: &mut Owing,
    ) -> Result<(), String> {
        let Ok(Some(maker)) = places.maker() else {
            return Ok(());
        };
        let beside = self.hears_a_worker(to, Some(maker.as_str()));
        if beside && self.on_whose_word(places, (to, quest), held)? {
            first.goes_on_its_word(to);
        }
        Ok(())
    }

    /// What refuses a carry of the session by `address` to `to`
    /// where whether `to` is a machine beside this one can't be told,
    /// `unread` being what couldn't be read
    /// ([`Self::is_a_machine_beside`]), after `opening`, which says the
    /// carry isn't made. The log says it too, once in a while for a session
    /// and this cause, as it says why a carry isn't carried on
    /// ([`Self::beside_left_said`]): whoever may ask a carry chooses how
    /// often, and a look asks each minute, so a line an ask would fill the
    /// log, and none would leave its readers nothing to count an agents'
    /// machine by that can't read its own records.
    pub(super) fn beside_unread(&self, opening: &str, going: (&str, &str), unread: &str) -> String {
        let (address, to) = going;
        let to = to.escape_debug();
        // An error's words, laid on one line.
        let unread = crate::forage::one_line(unread);
        let refusal = format!(
            "{opening}whether {to} is a room beside this one couldn't be read, so {to} \
             couldn't be asked first whether it would let its arrival: {unread}"
        );
        if let Some(unsaid) = self.beside_left_said(address, "unread") {
            said!(
                "{refusal}; said once in ten minutes for a seat and a cause, {unsaid} more \
                 unsaid since the last"
            );
        }
        refusal
    }

    /// What refuses a carry of the session by `address` to `to`
    /// where what the machine that made this one said `to` was
    /// given couldn't be read, `unread` being why: a session's own carry
    /// and a program's alike. Only the log says why, as it names this
    /// node's files, and it says so once in a while for a session and this
    /// cause ([`Self::beside_left_said`]): a session chooses how often it
    /// asks its own carry, and a program how often it asks a session's, so
    /// a line an ask would fill the log.
    pub(super) fn given_unread(
        &self,
        (address, to): (&str, &str),
        unread: &dyn std::fmt::Display,
    ) -> String {
        let here = &self.machine;
        if let Some(unsaid) = self.beside_left_said(address, "given") {
            said!(
                "what the machine that made {here} said {to:?} was given can't be read, so \
                 {address} isn't carried there: {unread}; said once in ten minutes for a \
                 seat and a cause, {unsaid} more unsaid since the last"
            );
        }
        format!(
            "what the machine that made {here} said of the rooms beside it can't be read now, \
             as this node's log says why, so {address} isn't carried: asking again reads it \
             again"
        )
    }

    /// Why a look carries no session by `address` to `to`, by what its
    /// carry would be refused for before `to` is asked anything: whether
    /// `to` is a machine beside this one couldn't be read (`beside`, as
    /// [`Self::is_a_machine_beside`] answered), or it is one that doesn't
    /// declare that its launcher makes an arrival a session (`arrives`,
    /// [`Self::arrives_beside`]). None where the carry would go on to its
    /// ask, or to no ask.
    pub(super) fn unasked_beside(
        &self,
        (to, arrives): (&str, bool),
        address: &str,
        beside: &Result<bool, String>,
    ) -> Option<String> {
        match beside {
            Err(unread) => {
                let (who, to_said) = (address.escape_debug(), to.escape_debug());
                let opening = format!("{who} isn't carried to {to_said}: ");
                Some(self.beside_unread(&opening, (address, to), unread))
            }
            Ok(true) if !arrives => self.arrives_beside(to, address).err(),
            Ok(_) => None,
        }
    }

    /// Refuses a carry of the session by `address` to `to`, a machine
    /// beside this one ([`Self::is_a_machine_beside`]), where `to`
    /// doesn't declare that its launcher makes an arrival a session:
    /// what it declares was never heard here, or says no such thing.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made, for whoever asked it.
    pub(super) fn arrives_beside(&self, to: &str, address: &str) -> Result<(), String> {
        let there = self
            .as_carried(self.others())
            .into_iter()
            .find(|machine| machine.name == to);
        let declares = there
            .as_ref()
            .and_then(|machine| machine.declared.as_ref())
            .is_some_and(|declared| !declared.arrives_fenced.is_none());
        if declares {
            return Ok(());
        }
        let (address, to) = (address.escape_debug(), to.escape_debug());
        Err(format!(
            "{address} isn't carried to {to}: {to}, a room beside this one, doesn't say that \
             its launcher makes an arrival a session (`arrives_fenced` in what it declares), \
             so a seat carried there would end here and start nowhere"
        ))
    }

    /// Whether the carry `ask` says, judged and found one this node
    /// would make, may go on to be kept and told: at once where the
    /// machine it goes to is no machine beside this one, and else once that
    /// machine declares what it must ([`Self::arrives_beside`]) and said
    /// yes to this same carry (`first`). Nothing is asked here, since
    /// whoever judges a carry holds the lock carries are made under: where
    /// the machine hasn't been asked, `first` is left owing the ask. A
    /// carry that goes on this machine's own word (`first`) is asked as one
    /// to a machine beside is.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made now: whether its machine is a machine
    /// beside couldn't be read; that machine doesn't declare it; its yes
    /// was to another carry than this; or it is yet to be asked, which
    /// `first` says and [`Self::asks_first`] mends.
    pub(super) fn let_first(&self, ask: Ask, first: &mut Owing) -> Result<(), String> {
        let (address, to) = (ask.address.escape_debug(), ask.to.escape_debug());
        let here = &self.machine;
        let beside = self.is_a_machine_beside(&ask.to).map_err(|unread| {
            let opening = format!("{address} isn't carried to {to}, and still runs on {here}: ");
            self.beside_unread(&opening, (&ask.address, &ask.to), &unread)
        })?;
        if !beside && first.on_its_word.as_deref() != Some(ask.to.as_str()) {
            return Ok(());
        }
        self.arrives_beside(&ask.to, &ask.address)?;
        match first.let_by.as_slice() {
            let_by if let_by.contains(&ask) => Ok(()),
            [_, ..] => Err(format!(
                "{address} isn't carried to {to}, and still runs on {here}: {to} was asked \
                 first whether it would let its arrival, and by its answer the carry that \
                 would be made was another than the one it was asked of, so its yes isn't \
                 taken for this one; a carry asked anew asks it anew"
            )),
            [] => {
                first.owed.push(ask);
                Err(OWED.to_owned())
            }
        }
    }

    /// [`Self::let_first`] of each of `asks`, the sessions one carry
    /// takes together: all may go on, or none. Each that is owed is
    /// left owing in `first`, so one asking of the machine they go to
    /// covers them all; where any is refused for another cause,
    /// nothing is left owing.
    ///
    /// # Errors
    ///
    /// As [`Self::let_first`] says, of the first of them refused for
    /// a cause of its own, or else that the machine is asked first.
    pub(super) fn let_each_first(&self, asks: Vec<Ask>, first: &mut Owing) -> Result<(), String> {
        let mut owing = false;
        for ask in asks {
            match self.let_first(ask, first) {
                Ok(()) => {}
                Err(why) if why == OWED => owing = true,
                Err(why) => {
                    first.owed.clear();
                    return Err(why);
                }
            }
        }
        if owing {
            return Err(OWED.to_owned());
        }
        Ok(())
    }

    /// Asks the machine a carry goes to what its first judging left owing
    /// (`first`), with no lock held, and keeps its yes there for the
    /// judging that follows; answers whether anything was owed, so whether
    /// the carry is judged again.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made, in place of what its first judging
    /// answered: the machine would not let the arrival, or didn't answer
    /// ([`Self::asks_its_machine`]).
    pub(super) async fn asks_first(&self, first: &mut Owing) -> Result<bool, String> {
        if first.owed.is_empty() {
            return Ok(false);
        }
        // One after another: each answers at once but a machine that
        // is silent, and the first silence ends the asking.
        for ask in std::mem::take(&mut first.owed) {
            self.asks_its_machine(&ask).await?;
            first.let_by.push(ask);
        }
        Ok(true)
    }

    /// The whole of what the carry of `target`, standing here by
    /// `address`, to `to` in `quest` owes the machine it goes to, as a
    /// caller that holds no lock comes to it: judged, asked where it
    /// is owed, and judged again ([`Self::let_first`]). The tests
    /// hold the judgement itself by it, where every carry a node
    /// makes is refused by a read ahead of it.
    ///
    /// # Errors
    ///
    /// As [`Self::let_first`] and [`Self::asks_first`] say.
    #[cfg(test)]
    pub(super) async fn weighed_there(
        &self,
        target: &Session,
        address: &str,
        going: (&str, &str),
        ordered: (&str, &str),
    ) -> Result<(), String> {
        let mut first = Owing::default();
        let ask = Ask::of(target, address, going, ordered);
        let judged = self.let_first(ask.clone(), &mut first);
        if !self.asks_first(&mut first).await? {
            return judged;
        }
        self.let_first(ask, &mut first)
    }

    /// Asks the machine `ask` goes to, a machine beside this one, whether
    /// it would take that carry, before anything is kept or told: its end
    /// of the link, once, with the start the carry would ask once the
    /// session has left, waiting [`ASKED_WITHIN`] at most for the whole of
    /// it.
    ///
    /// # Errors
    ///
    /// Why the carry isn't made: the machine would not let the arrival, or
    /// didn't answer by then.
    async fn asks_its_machine(&self, ask: &Ask) -> Result<(), String> {
        let one = Done {
            session: ask.session.clone(),
            started_before: None,
        };
        let ordered = Ordered {
            by: ask.by.clone(),
            why: ask.why.clone(),
        };
        let to = ask.to.as_str();
        let start = crate::carry::arriving(&ask.quest, &self.machine, to, &one, Some(&ordered));
        // One bound over the dial and the answer both: an ask let go
        // here wrote nothing there, and its answer, should one come,
        // is read by nobody.
        let asked = tokio::time::timeout(ASKED_WITHIN, self.asks.weigh(to, start)).await;
        let unlet = match asked {
            Ok(Ok(Ok(Response::Weighed))) => return Ok(()),
            Ok(Ok(Ok(other))) => format!("it answered {other:?}, which is no yes"),
            Ok(Ok(Err(why))) => why,
            Ok(Err(unsent)) => unsent.why,
            // The link's own words of an answer that didn't come
            // in its time, which is the same time: whichever of the
            // two ends first, a silence reads one way.
            Err(_) => format!("{to} didn't answer within {ASKED_WITHIN:?}"),
        };
        // Another machine's words, or the link's of it: laid on one
        // line, with nothing in them that turns it backwards.
        let unlet = crate::forage::one_line(&unlet);
        let (address, to) = (ask.address.escape_debug(), to.escape_debug());
        let here = &self.machine;
        Err(format!(
            "{address} isn't carried to {to}, and still runs on {here}: {to} was asked first \
             whether it would let its arrival, and didn't say it would: {unlet}"
        ))
    }
}
