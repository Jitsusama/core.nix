//! A machine made for a start no machine of the realm takes, from an
//! offer that would take it, and that start begun there once the
//! machine links.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use tokio::sync::Notify;

use super::super::{
    Admits, Asker, Awaited, Away, Counts, LINKED_WITHIN, MADE, MADE_ANSWERED_WITHIN, PassOver,
    Screen, Shared, StartedAgain, asked_of_the_cloud, began_nowhere, declaring_at_least,
    held_screen, held_there_already, lasting, let_go_unstarted, made_as_copies, name_made_machine,
    nothing_offered, passed_over_for, passes_over, past_room_within, rather_a_cutter, starts_in,
};
use crate::carry::ground;
use crate::facts::Readiness;
use crate::link::starts::Unsent;
use crate::made::Made;
use crate::offer::Offer;
use crate::placement::{Miss, Need, Placement, Work};
use crate::store::Store;
use crate::wire::{By, Reply, Start};
use crate::{facts, hold, link, made, placement};

impl<S: Store> Shared<S> {
    /// Makes a machine for `asked`, which `misses` say no machine of the
    /// realm takes, from the cheapest offer that would, and starts it there
    /// once it links.
    pub(in crate::node) async fn start_on_made(
        &self,
        asked: Start,
        misses: &[Miss],
        fence: Option<crate::declared::Kind>,
        who: Option<&Asker>,
    ) -> Reply {
        if let Some(why) = self.demand.makes_nothing() {
            return Err(format!(
                "nowhere: {}, and {why}",
                placement::reasons_to(&asked.work, misses)
            ));
        }
        let who = self.asker_held_or_read(who).await;
        let offer = self
            .offer_to_make(&asked.work, rather_a_cutter(&asked), misses, fence)
            .await?;
        self.start_made_of(asked, &offer, &who, fence).await
    }

    /// The cheapest offer a machine may be made of for `work`, asked in
    /// the fence `fence`, which `misses` say no machine of the realm
    /// takes, one cutting trees where `rather_cuts` and at no greater
    /// price.
    ///
    /// # Errors
    ///
    /// Where none would do, saying why, the machines' `misses` first; a
    /// sprout asked at this node's own socket is marked as refused so,
    /// for its answer to bear the code.
    async fn offer_to_make(
        &self,
        work: &Work,
        rather_cuts: bool,
        misses: &[Miss],
        fence: Option<crate::declared::Kind>,
    ) -> Result<Offer, String> {
        let mut offers = self.offers().await;
        // Why the realm's machines refused it comes first, so the asker
        // doesn't read a provider's lack as the whole reason.
        offers.offers = self
            .offered_on_ground(offers.offers, fence)
            .map_err(|why| {
                format!(
                    "nowhere: {}, and {why}",
                    placement::reasons_to(work, misses)
                )
            })?;
        placement::to_make(
            work,
            rather_cuts,
            &offers.offers,
            &self.machines(),
            self.guarded.word(),
        )
        .map_err(|offered| {
            if let Some(asking) = &self.sprout_asking {
                asking.no_machine.store(true, Ordering::Relaxed);
            }
            nothing_offered(
                &placement::reasons_to(work, misses),
                &offered,
                &offers.unanswered,
            )
        })
        .cloned()
    }

    /// `asked`, which may cost, started in the cloud, as every machine of
    /// the realm heard lately is past its room or kept lively
    /// ([`placement::placed_past_room`]), so new work goes where there is
    /// room rather than onto a machine already past it: on a cloud machine
    /// linked, heard lately within its room ([`placement::placed_with_room`])
    /// and not leaving within [`PAST_ROOM_LASTS_LEAST`], counted there as
    /// any start is. None where no such machine is linked, where the one
    /// chosen refused a start past room lately and it stood
    /// ([`passes_over`]), where too little of the start's wait is left to
    /// ask it and still place it as before ([`past_room_within`]), or where
    /// it began nothing there ([`began_nowhere`]), this machine's own
    /// answer judged the same: no link reached it, or it refused the start
    /// before beginning it, so it goes to the machine placement chose, as
    /// before; else its answer, so a start whose answer was lost is never
    /// asked again. It is asked as [`asked_of_the_cloud`] says.
    ///
    /// No machine is made for it: one made has none of the person's
    /// checkouts, and making one outlasts the asker's wait, so a machine
    /// made by naming the cloud serves the starts after it.
    pub(in crate::node) async fn in_the_cloud_past_room(
        &self,
        asked: &Start,
        (at, fence, screen, admits): (i64, Option<crate::declared::Kind>, Screen, &Admits),
    ) -> Option<Reply> {
        let (mut cloud, judged) = asked_of_the_cloud(asked);
        let (decision, weighed) = self.decided(&judged, Counts::Always, fence, screen, admits);
        let Placement::Placed { machine, .. } = &decision.placement else {
            return None;
        };
        let now = jiff::Timestamp::now().as_millisecond();
        let over = (machine.clone(), fence.is_none());
        let passing = (self.lock().passed_over.get(&over).cloned())
            .filter(|(refused, _)| passes_over(Some(*refused), now));
        if let Some((_, why)) = &passing {
            // Quoted, since a refusal may carry the asker's words.
            let said = why.escape_debug();
            said!("a start past every machine's room passes {machine} over, as {said}");
        }
        let Some(within) = past_room_within(at, now)
            .filter(|_| placement::placed_with_room(&decision) && passing.is_none())
        else {
            self.lock().starts.unplaced(machine, weighed);
            return None;
        };
        // Its asker hung up: asked of no machine, it weighs there no
        // longer, and its refusal stands wherever else it would go.
        if let Err(gone) = self.asker_stands(&cloud, machine) {
            self.lock().starts.unplaced(machine, weighed);
            return Some(Err(gone));
        }
        said!("a start past every machine's room goes to {machine}, in the cloud");
        let fenced = starts_in(fence, screen);
        let there = cloud.once.clone();
        let answered = if *machine == self.machine {
            Ok(self
                .start_on(machine.clone(), cloud, (fenced, within))
                .await)
        } else {
            // Asked of the link itself, so an ask that never left here is
            // told from one whose answer was lost.
            cloud.work.fence = declaring_at_least(cloud.work.fence, fenced);
            let answered = self.asks.ask_within(machine, cloud, within).await;
            self.start_went(&answered, machine, asked.folder.as_deref());
            answered
        };
        if began_nowhere(&answered, machine, asked.folder.as_deref()) {
            self.lock().starts.unplaced(machine, weighed);
            let why = match &answered {
                Ok(Err(why)) | Err(Unsent { why, .. }) => why.as_str(),
                Ok(Ok(_)) => "",
            };
            let said = why.escape_debug();
            said!("a start past every machine's room is placed as before, as {said}");
            return None;
        }
        // Its asker hung up as it was begun here: it weighs here no
        // longer, and this machine is passed over for nothing.
        if let Ok(Err(why)) = &answered
            && self.asker_hung_up(why)
        {
            self.lock().starts.unplaced(machine, weighed);
            return Some(Err(why.clone()));
        }
        // Refused by that machine's own hold, it stands, as a second log
        // of the session would follow elsewhere, but began nothing there,
        // so it weighs there no longer (followup 494).
        let named = hold::turn::sessions_named(&asked.command);
        if let Ok(Err(why)) = &answered
            && held_there_already(why, machine, &named)
        {
            self.lock().starts.unplaced(machine, weighed);
        }
        let answered_at = jiff::Timestamp::now().as_millisecond();
        match passed_over_for(&answered, within, (machine, &named)) {
            PassOver::Left(why) => {
                let said = why.escape_debug();
                said!(
                    "{machine}'s pass-over past room is left as it is, as it refused one \
                     session: {said}"
                );
            }
            PassOver::For(why) => {
                let said = why.escape_debug();
                said!("{machine} is passed over past room a while, as it answered {said}");
                let kept = (answered_at, why.to_owned());
                self.lock().passed_over.insert(over, kept);
            }
            PassOver::Ended => {
                self.lock().passed_over.remove(&over);
            }
        }
        Some(answered.unwrap_or_else(|unsent| {
            if let Some(there) = there {
                self.onces.unanswered(&there, machine, unsent.sent, false);
            }
            Err(unsent.why)
        }))
    }

    /// The `offers` a machine may be made of for a start asked in the
    /// fence `fence`: every one for the person's, and for an agent's only
    /// those whose machine would declare ground as firm as here, and a
    /// fence that runs a command ([`held_screen`]), judged by what
    /// each says it would declare, so no machine is made, and paid for,
    /// only to be refused once it links.
    ///
    /// # Errors
    ///
    /// When an agent asks and every offer is looser or would run nothing,
    /// each named with why.
    pub(in crate::node) fn offered_on_ground(
        &self,
        offers: Vec<Offer>,
        fence: Option<crate::declared::Kind>,
    ) -> Result<Vec<Offer>, String> {
        let Some(kind) = fence else {
            return Ok(offers);
        };
        let here = crate::declared::kept(&self.declared);
        let here = (self.machine.as_str(), here.as_ref());
        let mut firm = Vec::new();
        let mut why = Vec::new();
        for offer in offers {
            let said = offer.facts.declared.as_ref();
            let refused = ground::looser_offered(kind, here, &offer.shape, said)
                .or_else(|| ground::runs_nothing_offered(kind, &offer.shape, said))
                .or_else(|| {
                    ground::lifts_fence_offered(kind, &offer.shape, offer.facts.system.as_deref())
                });
            match refused {
                None => firm.push(offer),
                Some(looser) => why.push(looser),
            }
        }
        if !firm.is_empty() || why.is_empty() {
            return Ok(firm);
        }
        Err(format!(
            "this asks as {}, so no machine is made for it where it would land looser or run \
             nothing: {}",
            By::Agent(kind),
            why.join("; ")
        ))
    }

    /// Makes a machine for `asked`, which never said it may cost, from an
    /// offer that costs nothing, as any machine of the realm would take it.
    /// Where none would, answers `nowhere`, saying so where one that costs
    /// would have done, so the asker knows to say it may cost.
    pub(in crate::node) async fn start_on_free(
        &self,
        asked: Start,
        nowhere: String,
        fence: Option<crate::declared::Kind>,
        who: Option<&Asker>,
    ) -> Reply {
        if let Some(why) = self.demand.makes_nothing() {
            return Err(format!("{nowhere}, and {why}"));
        }
        let who = self.asker_held_or_read(who).await;
        let offers = self
            .offered_on_ground(self.offers().await.offers, fence)
            .map_err(|why| format!("{nowhere}, and {why}"))?;
        let free: Vec<Offer> = offers
            .iter()
            .filter(|offer| offer.costs.free())
            .cloned()
            .collect();
        let machines = self.machines();
        let rather_cuts = rather_a_cutter(&asked);
        let guarded = self.guarded.word();
        if let Ok(offer) = placement::to_make(&asked.work, rather_cuts, &free, &machines, guarded) {
            let offer = offer.clone();
            return self.start_made_of(asked, &offer, &who, fence).await;
        }
        match placement::to_make(&asked.work, rather_cuts, &offers, &machines, guarded) {
            Ok(costs) => Err(format!(
                "{nowhere}; and {} from {} would, but costs {} {} an hour, so say it may cost",
                costs.shape, costs.provider, costs.costs.hourly, costs.costs.currency
            )),
            Err(_) => Err(nowhere),
        }
    }

    /// Makes a machine of `offer` for `asked`, telling its provider `who`
    /// asks, and starts it there once it links, held to the fence `fence`
    /// as any machine is. A machine made that nothing starts on is let go.
    async fn start_made_of(
        &self,
        asked: Start,
        offer: &Offer,
        who: &Asker,
        fence: Option<crate::declared::Kind>,
    ) -> Reply {
        let lasting = lasting(&asked.work, offer)?;
        if let Some(why) = &who.unknown_because {
            said!(
                "{} from {} is told its asker is {}: {why}",
                offer.shape,
                offer.provider,
                made::UNKNOWN
            );
        }
        // Counted against the budget till the book keeps its line, or its
        // make ends where the book can't keep it, so two makes at once
        // can't both pass it.
        let reserved = self
            .demand
            .makes
            .room_for(&self.book, &offer.costs, jiff::Timestamp::now())
            .await?;
        let made = made::make(offer, lasting, &who.told)
            .await
            .map_err(|refused| match &who.unknown_because {
                Some(why) => format!(
                    "{refused}; it was told its asker is {}: {why}",
                    made::UNKNOWN
                ),
                None => refused,
            })?;
        reserved.booked(&self.book, &made, jiff::Timestamp::now());
        if link::copies::says_its_name(&self.store, &made.machine) {
            return Err(made_as_copies(&self.book, made));
        }
        let unwanted = Arc::new(Notify::new());
        // The loop runs for as long as the node answers anything.
        self.dial_made(made.clone(), unwanted.clone());
        let started = self.start_once_linked(asked, &made, fence, &MADE).await;
        let used = || {
            let inner = self.lock();
            inner
                .state
                .sessions()
                .iter()
                .any(|one| one.machine == made.machine)
        };
        if started.is_ok() {
            self.name_made_machine_once_started(&made).await;
        } else if !used() {
            if let_go_unstarted(&made) {
                unwanted.notify_one();
            } else {
                said!(
                    "nothing started on {}, but it is kept for the person, so it stands \
                     until they release it or its time is up",
                    made.machine
                );
            }
        }
        started
    }

    /// Names `made` every agents' machine, as [`name_made_machine`] judges,
    /// once the start it was made for has landed on it: named sooner,
    /// another agent's work could take the places its asker's start was
    /// made for, and a start that failed would let go a machine others sat
    /// on. The machines file is rewritten under a lock that waits, so off
    /// the node's own threads.
    async fn name_made_machine_once_started(&self, made: &Made) {
        let (book, made) = (self.book.clone(), made.clone());
        let naming = tokio::task::spawn_blocking(move || name_made_machine(&book, &made));
        if let Err(error) = naming.await {
            said!("naming a machine made a room ended early: {error}");
        }
    }

    /// [`Self::start_once_ridden`] for a machine that waited on no
    /// asking: one just made, of which the refusal says what `awaited`
    /// does.
    pub(in crate::node) async fn start_once_linked(
        &self,
        asked: Start,
        made: &Made,
        fence: Option<crate::declared::Kind>,
        awaited: &Awaited,
    ) -> Reply {
        // Boxed, so what awaits a start holds a pointer and not the whole
        // of the wait within it: starts are few, and the wait is long.
        Box::pin(self.start_once_ridden(asked, made, fence, (awaited, None))).await
    }

    /// Starts `asked` on `made` once it has linked and its own facts, not
    /// the offer's, say it takes the work, on ground as firm as here where
    /// an agent in the fence `fence` asks. Where it doesn't, the refusal
    /// says of the machine what `awaited` does. Linked, it is given
    /// [`FED_WITHIN`] to be handed what its own record says a session there
    /// would lack and the work doesn't tolerate ([`Self::once_fed`]),
    /// and the refusal says so where that ran out or the machine went
    /// away. Not waited for: a machine whose node links before its harness
    /// has said anything of what it lacks. The time is this start's:
    /// one asked meanwhile that the lack alone keeps off the machine
    /// waits beside it for what is left ([`Self::waits_beside`]), and
    /// any other is judged on what the machine says then. `rode` says what
    /// the refusal says of the machine and, where it was started again,
    /// the asking this start waited on, which is spent once the machine
    /// links ([`Self::spent`]).
    pub(in crate::node) async fn start_once_ridden(
        &self,
        asked: Start,
        made: &Made,
        fence: Option<crate::declared::Kind>,
        rode: (&Awaited, Option<&StartedAgain>),
    ) -> Reply {
        let (awaited, rode) = rode;
        let mut changed = self.said.machines.subscribe();
        let ready = |all: &[facts::Machine]| {
            all.iter()
                .any(|one| one.name == made.machine && one.state == Readiness::Ready)
        };
        let linked = async {
            while !ready(&self.machines()) {
                // The node holds the sender for as long as it answers.
                let _ = changed.changed().await;
            }
        };
        tokio::time::timeout(LINKED_WITHIN, linked)
            .await
            .map_err(|_| {
                format!(
                    "{} {}, but didn't link within {}s, {}",
                    made.machine,
                    awaited.was,
                    LINKED_WITHIN.as_secs(),
                    awaited.then
                )
            })?;
        if let Some(rode) = rode {
            self.spent(&made.machine, rode);
        }
        let mut there = asked.work.clone();
        there.needs.push(Need::Machine(made.machine.clone()));
        let given = self.once_fed(&there, made, fence, &mut changed).await;
        // Pinned to the machine made for it, which is booked for its asker.
        match self.place(
            &there,
            Counts::Always,
            fence,
            held_screen(fence),
            &Admits::All,
        ) {
            Placement::Placed { machine, .. } => {
                self.start_on(machine, asked, (fence, MADE_ANSWERED_WITHIN))
                    .await
            }
            Placement::Pending { misses } | Placement::Refused { misses } => {
                let (was, then) = (awaited.was, awaited.then);
                let why = match given {
                    Ok(waited) => {
                        let its: Vec<Miss> = misses
                            .into_iter()
                            .filter(|miss| miss.machine == made.machine)
                            .collect();
                        // One waited for that nothing is said of has
                        // no record to judge, which is not that the
                        // realm knows no machine.
                        let said = if its.is_empty() && !waited.is_empty() {
                            "its record can't be read".to_owned()
                        } else {
                            placement::said(&its)
                        };
                        format!("{}, {then}: {said}{waited}", awaited.isnt)
                    }
                    // What happened is the whole of why: the misses of
                    // a machine still stopped say that it is, or of one
                    // gone that the realm knows no machine.
                    Err(Away::Stopped) => format!(
                        "{} as it waited to be handed what it lacks, {then}",
                        Away::Stopped.said()
                    ),
                    // Nothing becomes of a machine that left.
                    Err(Away::Left) => format!(
                        "{} as it waited to be handed what it lacks",
                        Away::Left.said()
                    ),
                };
                Err(format!("{} {was}, but {why}", made.machine))
            }
        }
    }
}
