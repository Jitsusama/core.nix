//! A start begun where placement chooses as the realm stands now, or
//! on this machine alone, what is kept of one as it ended, and where
//! each of some starts would be taken, starting and counting nothing.

use std::path::PathBuf;

use super::super::{
    Asker, Counts, DECLINED_NOW, Judged, RELAYED_ELSEWHERE, START_WAITS_MOST, Screen, Shared,
    TAKES_MOST, WaitedBeside, WeighedBy, Whither, asks_in, began_nothing_here,
    carried_starts_nowhere, carried_words, fence_of, fenced_out, held_here_already, held_screen,
    laying, left_to_its_holder, marks_a_carry, may_cost_unasked, nowhere_now, placed_as,
    relayed_within, start_names_a_runs_need, start_unfit, starts, told_unfenced_held,
    weighed_strict_alone,
};
use super::screened::held_or_run;
use super::word_alone;
use crate::carry::ground;
use crate::placement::{Need, Placement};
use crate::store::Store;
use crate::wire::{By, Reply, Response, Start, Started, Taking};
use crate::{facts, hold, placement};

impl<S: Store> Shared<S> {
    /// Starts `asked` on this machine alone, as placed in `fence`, where
    /// its facts as they are now take it, and otherwise says why not,
    /// asking no provider for a machine to make. `agents` says an agent
    /// asked it, and not the person or a relay taken as theirs, whatever
    /// fence that declares ([`Self::start_here`]). Where the machine
    /// that relayed it, `relayed`, says the arrival of a quest's own
    /// trees it left ([`Self::lays_trees_from`]), it takes no
    /// session's room here ([`Counts::Lays`]), unless that quest's
    /// trees, or the most of any quests', run or begin here so
    /// already ([`Self::begins_laying`]): it is then weighed as any
    /// start is.
    pub(in crate::node) async fn here(
        &self,
        asked: Start,
        fence: Option<crate::declared::Kind>,
        agents: bool,
        relayed: Option<(&str, bool)>,
    ) -> Reply {
        let admits = self.admits().await;
        // Counted as beginning until its start answered: its hold's
        // record says it runs from then.
        let begins = relayed
            .filter(|relay| Self::lays_trees_from(*relay, &asked))
            .and_then(|(from, _)| self.begins_laying(from, &asked));
        let counts = if begins.is_some() {
            Counts::Lays
        } else {
            Counts::Always
        };
        let screen = held_screen(fence).for_program(&asked.command, &self.agent());
        let started = match self.place(&asked.work, counts, fence, screen, &admits) {
            // [`Self::relayed`] holds what it names already.
            Placement::Placed { machine, .. } if machine == self.machine => {
                self.start_here(machine, asked, fence, agents).await
            }
            Placement::Placed { machine, .. } => Err(format!("{RELAYED_ELSEWHERE}{machine}")),
            Placement::Pending { misses } | Placement::Refused { misses } => Err(format!(
                "{}{DECLINED_NOW}{}",
                self.machine,
                placement::said_to(&asked.work, &misses)
            )),
        };
        drop(begins);
        started
    }

    /// Counts the arrival of a quest's own trees `asked` starts as
    /// beginning here outside the count, until what it answers is
    /// dropped; or none, where that quest's trees' arrival, or the
    /// most of any quests', runs or begins here so already
    /// ([`laying::Laying::begins`]), and it is weighed as any start
    /// is. Those running are read off this machine's holds, each by
    /// the words its record keeps, whoever relayed it and however it
    /// was weighed. The log says an arrival, relayed by `from`,
    /// that is weighed so, with the hold that runs its quest's trees
    /// or how many run: its asker is told only what any start
    /// refused is, so nothing else tells a carry that failed for the
    /// bound from one that met a full machine. It says so once an
    /// hour for each quest and cause ([`laying::says`]), since the
    /// machine relaying chooses how often it asks.
    fn begins_laying(&self, from: &str, asked: &Start) -> Option<laying::Begins> {
        let quest = crate::carry::lays(&asked.command)?.quest;
        let held = hold::held(&self.held);
        let running: Vec<(&str, &str)> = held
            .iter()
            .filter_map(|one| Some((one.id.as_str(), crate::carry::lays(&one.command)?.quest)))
            .collect();
        let quests: Vec<String> = running.iter().map(|(_, one)| (*one).to_owned()).collect();
        let kept = match self.laying.begins(quest, &quests) {
            Ok(begins) => return Some(begins),
            Err(kept) => kept,
        };
        // Nothing begins either way: an arrival kept inside the
        // count within the hour of the last said so is not said.
        let unsaid = laying::says(&self.held, quest, kept)?;
        let why = match kept {
            laying::Kept::Running => {
                let holds = running.iter().find(|(_, one)| *one == quest);
                format!(
                    "hold {:?} runs an arrival of its trees already",
                    holds.map_or("", |(id, _)| *id)
                )
            }
            laying::Kept::Beginning => "an arrival of its trees is beginning here".to_owned(),
            laying::Kept::Most => format!(
                "{} trees' arrivals run here, and with those this machine is beginning \
                 outside its count that makes {most} or more, from which on it starts none so",
                running.len(),
                most = laying::AT_ONCE
            ),
        };
        said!(
            "the trees of {quest} that {} relayed are weighed as any start: {why}; said once \
             an hour for each hypha and cause, {unsaid} more unsaid since the last",
            from.escape_debug()
        );
        None
    }

    /// Keeps `admitted`, joined `joined` times, as `started` ended: as
    /// refused where it was to start here (`here`, naming `folder`) and
    /// was refused before anything began
    /// ([`began_nothing_here`]), or wherever it was placed, where another
    /// start here held a session it names ([`held_here_already`]) or its
    /// asker hung up before anything began it ([`Self::asker_stands`]),
    /// so it spends none of the limits; else as it started or failed.
    pub(in crate::node) fn kept_ended(
        &self,
        admitted: starts::Admitted,
        started: &Result<Started, String>,
        (here, folder, named): (bool, Option<PathBuf>, Vec<String>),
        joined: u32,
    ) {
        match started {
            Err(why)
                if (here && began_nothing_here(why, &self.machine, folder.as_deref()))
                    || held_here_already(why, &self.machine, &named)
                    || self.asker_hung_up(why) =>
            {
                self.starts.keep_unbegun(admitted, why, joined);
            }
            _ => self.starts.keep(
                admitted,
                started
                    .as_ref()
                    .map(|started| (started.machine.clone(), started.held.clone()))
                    .map_err(Clone::clone),
                joined,
            ),
        }
    }

    /// Starts a held program `by` asks, placed as [`Self::placed`] places
    /// it: off every Mac for an agent, but where the agent is shown
    /// unfenced ([`Self::unfenced_asking`]), where a Mac may take it, as
    /// it did before agents' fences were weighed there. Each start let so
    /// is told in the log, so the fence's next step on a Mac knows which
    /// to move. A reopening let through unfenced (`reopens`) is placed
    /// as a start with no fence is, as [`Self::here`] places one, and
    /// only on the machine it names ([`Self::placed`]). It was asked at
    /// `at`, in milliseconds of the wall clock. A carried session placed
    /// on a worker is told in the log ([`Self::says_carried_to_a_worker`]).
    pub(in crate::node) async fn placed_held(
        &self,
        mut asked: Start,
        by: By,
        reopens: bool,
        at: i64,
    ) -> Reply {
        // The person pays for what they name; a worker still takes only
        // work that names it.
        asked.may_cost |= may_cost_unasked(by, &asked.work);
        if reopens {
            return self
                .placed((asked, at), None, held_screen(None), true)
                .await;
        }
        let unfenced = self.unfenced_asking(by, asked.work.fence).await;
        if let Some(above) = &unfenced {
            said!("{}", told_unfenced_held(above, &asked));
        }
        let screen = held_or_run(unfenced.is_some(), by);
        let screen = screen.for_program(&asked.command, &self.agent());
        let arriving = carried_words(&asked.command);
        let placed = self.placed((asked, at), fence_of(by), screen, false).await;
        if let Ok(Response::Started(started)) = &placed {
            self.says_carried_to_a_worker(arriving.as_deref(), started);
        }
        placed
    }

    /// Where each of `asked`'s starts would be placed as
    /// [`Self::started`] places it, one after another, starting and
    /// counting nothing: the last one's machine, or the refusal the first
    /// refused would answer. Each is judged as its start is, by its own
    /// declared fence, then, where it is a carried session's arrival, by
    /// whether the machine it names would refuse it for that fence once
    /// relayed there ([`Self::refused_once_there`]), which this node's
    /// placement doesn't ask; then by the book of starts, waiting for
    /// room up to [`START_WAITS_MOST`] from when the one before it would
    /// have gone, then by placement. An agent's arrival in a carry said to be
    /// ordered is weighed as the carry line kept as the order is taken
    /// would free it, since that line is kept only after the ask. It
    /// judges the realm's machines alone, so work none of them takes is
    /// refused here even where a start of it would make a machine from an
    /// offer; and this node alone, so a machine it relays a start to may
    /// still refuse it. At most [`TAKES_MOST`] starts are asked at once.
    /// One said ordered that an agent asks is refused, before any
    /// start is weighed, where a session it would bring is at its
    /// count of failed carries
    /// ([`Self::none_came_back_its_most`]), unless it is said `told`.
    pub(in crate::node) async fn would_take(&self, asked: &Taking) -> Reply {
        if asked.starts.is_empty() {
            return Err("nothing to start: name a start".to_owned());
        }
        if asked.starts.len() > TAKES_MOST {
            return Err(format!(
                "{} starts asked at once, past the {TAKES_MOST} an ask weighs",
                asked.starts.len()
            ));
        }
        if asked.starts.iter().any(|one| one.command.is_empty()) {
            return Err("nothing to start: name a program".to_owned());
        }
        let mut works = asked.starts.iter().map(|one| &one.work);
        if let Some(why) = works.find_map(start_names_a_runs_need) {
            return Err(why);
        }
        if let Some(why) = self.arrives_where_lent(&asked.starts) {
            return Err(why);
        }
        self.none_came_back_its_most(asked).await?;
        // Each start's fence and line in the book first, up to the first
        // either refuses, then the book weighed once over all of them, so
        // an ask costs one pass however many it holds; then each placed
        // up to the first refused, which answers the same refusal as
        // starting them one after another would.
        let mut weighed = Vec::with_capacity(asked.starts.len());
        let mut book = Vec::with_capacity(asked.starts.len());
        let mut unweighed = None;
        // Read once, so each arrival is judged by one reading of the
        // realm's machines.
        let there = self.as_carried(self.others());
        for one in &asked.starts {
            let mut one = self.declaring_back(one.clone(), true);
            let marked = asked.proven && !asked.ordered;
            let judged = self.judged_arriving(&mut one, Some(marked)).await;
            let one = &one;
            let judged = match judged {
                Ok((by, asks, charged)) => {
                    // An ordered carry, or a session's of itself, is told
                    // next by this node, whose own look judges it then,
                    // raised where it raises: only the person's has none.
                    let arrives = !asked.ordered && crate::carry::arrives(&one.command).is_some();
                    let unfenced = arrives && self.unfenced_asking(asks, None).await.is_some();
                    let refused = (!asked.ordered)
                        .then(|| self.refused_once_there(one, &there, (asks, unfenced)))
                        .flatten();
                    match refused {
                        Some(why) => Err(why),
                        None => self
                            .booked_as((by, charged), one, asked.ordered)
                            .map(|(one, kept)| (by, one, kept)),
                    }
                }
                Err(why) => Err(why),
            };
            match judged {
                Ok((by, one, kept)) => {
                    weighed.push((by, one));
                    book.push(kept);
                }
                Err(why) => {
                    unweighed = Some(why);
                    break;
                }
            }
        }
        let unbooked = self.starts.would_refuse(&book, START_WAITS_MOST);
        let booked = unbooked.as_ref().map_or(weighed.len(), |(first, _)| *first);
        let admits = self.admits().await;
        let mut answer = Err("nothing to start: name a start".to_owned());
        for (by, one) in &weighed[..booked] {
            let fence = fence_of(*by);
            let unfenced = self.unfenced_asking(*by, one.work.fence).await;
            let screen = held_or_run(unfenced.is_some(), *by);
            let screen = screen.for_program(&one.command, &self.agent());
            answer = match self.place(&placed_as(one), Counts::Never, fence, screen, &admits) {
                placed @ Placement::Placed { .. } => Ok(Response::Placement(placed)),
                Placement::Pending { misses } => {
                    return Err(nowhere_now(&placement::said_to(&one.work, &misses)));
                }
                Placement::Refused { misses } => {
                    return Err(fenced_out(&one.work, &misses, fence).unwrap_or_else(|| {
                        format!("nowhere: {}", placement::said_to(&one.work, &misses))
                    }));
                }
            };
        }
        match (unbooked, unweighed) {
            (Some((_, why)), _) | (None, Some(why)) => Err(why),
            (None, None) => answer,
        }
    }

    /// Why `one`, a carried session's arrival from here on the one
    /// machine it names, would be refused once relayed there, if it
    /// would, as the look before a carry this node makes judges it
    /// ([`Self::carry_from_here`]), so the person's own carry, which asks
    /// only this, tells no session to carry and end that then starts
    /// nowhere: by the fence it declares, as raised to the one its
    /// session ran in here, where that fence there holds no session of
    /// the agent's ([`ground::holds_none`]), or its node may raise it to
    /// a strict one that holds none ([`ground::turns_strict`]). One
    /// declaring the agent or the strict fence is asked that look's Mac
    /// and launcher rules too ([`ground::brought_back`]), which the node
    /// there judges by the fence declared whoever asks. Where an agent
    /// not shown unfenced asks, as `by` and `unfenced` say, it is judged
    /// in the stricter of its fence and the arrival's besides, as that
    /// look judges it, since the start asked next starts no looser than
    /// its asker. One declaring none, bound for a machine whose node
    /// says no person works there, is asked what that node weighs the
    /// strict start it makes of it by too ([`weighed_strict_alone`]).
    /// The fence `one` declares is the one its start will:
    /// the carry told next keeps or remembers the fence a session still
    /// running here runs in ([`Self::arrives_in`]), which its arrival
    /// declares in place of one a carry before it kept. A machine
    /// `there` doesn't hold is left to placement, as this one is, which
    /// judges each as it measures it: a carry reads the realm's
    /// machines less those whose make can't be told from one kept for
    /// good, which the person may still carry to. The arrival of a
    /// quest's own trees starts no agent, so it is refused for none of
    /// these.
    pub(in crate::node) fn refused_once_there(
        &self,
        one: &Start,
        there: &[facts::Machine],
        (by, unfenced): (By, bool),
    ) -> Option<String> {
        use crate::declared::Kind;
        let arrives =
            crate::carry::arrives(&one.command).filter(|arrives| arrives.from == self.machine)?;
        let [Need::Machine(to)] = one.work.needs.as_slice() else {
            return None;
        };
        if *to == self.machine {
            return None;
        }
        let refused = |why: String| {
            format!(
                "the start that brings {} back there would be refused: {why}",
                arrives.session
            )
        };
        let there = there.iter().find(|machine| machine.name == *to)?;
        let declared = there.declared.as_ref();
        // It declares the fence its session ran in, strict where that
        // can't be read ([`Self::declaring_back`]), so one declaring
        // none is unfenced: the far node then reads who works there.
        let kind = one.work.fence.map_or(Kind::None, |said| said.kind.into());
        let look = |kind: Kind| {
            let lands = match kind {
                Kind::Fence | Kind::Strict => {
                    let system = there.system.as_deref();
                    ground::brought_back(to, declared, system, there.fences_held, Some(kind))
                }
                Kind::None => ground::holds_none(to, declared, Some(kind)),
            };
            lands
                .or_else(|| ground::turns_strict(to, Some(there), Some(kind)))
                .or_else(|| weighed_strict_alone(kind, there, &self.machine))
        };
        let raised = asks_in(by, unfenced).map(|asks| kind.max(asks));
        look(kind)
            .or_else(|| {
                let raised = raised.filter(|raised| *raised != kind)?;
                look(raised)
                    .map(|why| format!("{why}: its asker runs {raised}, and starts nothing looser"))
            })
            .map(refused)
    }

    /// Why none of `starts` is taken, where one of them is a carry's
    /// arrival, a session's or its quest's own trees', on a machine a
    /// provider's link lent ([`carried_starts_nowhere`]); none where each
    /// goes to a machine of the person's own, or is no carry's.
    fn arrives_where_lent(&self, starts: &[Start]) -> Option<String> {
        let arriving: Vec<&str> = starts
            .iter()
            .filter(|one| {
                crate::carry::arrives(&one.command).is_some()
                    || crate::carry::unordered_arrival(&one.command).is_some()
            })
            .filter_map(|one| match one.work.needs.as_slice() {
                [Need::Machine(to)] => Some(to.as_str()),
                _ => None,
            })
            .collect();
        if arriving.is_empty() {
            return None;
        }
        self.as_carried(self.others())
            .iter()
            .find(|one| {
                arriving.contains(&one.name.as_str())
                    && ground::starts_no_carried(one, self.guarded.word())
            })
            .map(|one| carried_starts_nowhere(&one.name))
    }

    /// `asked`, as [`Self::would_take`] weighs one of its starts, from
    /// the asker judged `by` whose starts count toward `charged`'s cell:
    /// pinned as it would start, as [`Self::counted`] pins a session it
    /// brings back, with the line the book would keep of it; or why it
    /// is left to its holder. Nothing is kept, counted or held as going.
    fn booked_as(
        &self,
        (by, charged): (By, Option<String>),
        asked: &Start,
        ordered: bool,
    ) -> Result<(Start, starts::Kept), String> {
        let mut asked = asked.clone();
        asked.carries = marks_a_carry(by, &asked.command);
        let Judged {
            started_by,
            quest,
            reopened,
            reopens,
            on,
            parked,
            turning,
        } = self.weighed((by, charged), &asked, Whither::Placed);
        if let Some(why) = left_to_its_holder(parked, turning).or_else(|| start_unfit(&asked)) {
            return Err(why);
        }
        let started_by = started_by.filter(|_| by != By::Person);
        let quest = quest.filter(|_| started_by.is_some());
        let resumes = self.brought(reopened, on, &mut asked, Whither::Placed);
        // An arrival of an ordered carry from here to the one machine it
        // names, as Start frees it, but for the carry line, which is kept
        // only after the ask, and the orchestrator who ordered it, which
        // is proved only then.
        let carried = match crate::carry::unordered_arrival(&asked.command) {
            Some(arrives)
                if ordered
                    && matches!(by, By::Agent(_))
                    && arrives.from == self.machine
                    && matches!(asked.work.needs.as_slice(), [Need::Machine(_)]) =>
            {
                Some(arrives.session.to_owned())
            }
            _ => self.carried_by_order(by, started_by.as_deref(), &asked, Whither::Placed),
        };
        let kept = starts::Kept {
            started_by,
            resumes,
            reopens,
            carried,
            quest,
            ..starts::Kept::asked(jiff::Timestamp::now().as_millisecond(), by, &asked)
        };
        Ok((asked, kept))
    }

    /// Starts a program held on the machine placement chooses, answering
    /// where and how to join it, or why it didn't start. Where none of the
    /// realm's machines takes it, on a machine made for it: one that costs
    /// nothing for any start, and one that costs only for a start that
    /// says it may. An agent's, asked in `fence`, is held to that ground,
    /// as a run of its is: the asker as judged with the fence its start
    /// declared, which only ever raises it ([`asker::declaring`]), so a
    /// session it starts never lands looser than the one asking, nor
    /// where that fence runs no command, nor on a Mac ([`held_screen`]),
    /// unless `screen` lets a Mac take it, for an agent shown unfenced
    /// ([`Self::placed_held`]).
    ///
    /// A reopening let through unfenced (`reopens`) is asked only of a
    /// node that judges it, since one older takes it as any start, and
    /// goes nowhere but the machine it names, never one made for it.
    pub(in crate::node) async fn placed(
        &self,
        (asked, at): (Start, i64),
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        reopens: bool,
    ) -> Reply {
        // Read once, ahead of every wait, so each look ahead weighs
        // the start as its placing will. A carry's arrival is the
        // person's only where the person asks it as no reopening,
        // which no fence marks.
        let persons = fence.is_none() && !reopens;
        let by = WeighedBy {
            counts: self.counts_arriving(persons, &asked),
            carried: self.carried_as(persons, &asked),
        };
        self.awaits_redial((&asked, at, &by), fence, screen).await;
        let (beside, who) = if reopens {
            (WaitedBeside::AsItStands, None)
        } else {
            self.waits_beside((&asked, &by), fence, screen).await
        };
        let (taken, waited) = match beside {
            WaitedBeside::AsItStands => (None, None),
            WaitedBeside::Taken(taken, waited) => (Some(taken), Some(waited)),
            WaitedBeside::Over(waited) => (None, Some(waited)),
        };
        let answered = self
            .placed_as_it_stands(
                (asked, at, by),
                fence,
                screen,
                (reopens, taken),
                who.as_ref(),
            )
            .await;
        match waited {
            Some(waited) => answered.map_err(|why| format!("{why}{waited}")),
            None => answered,
        }
    }

    /// [`Self::placed`] once what it waits for first is over: `asked`
    /// started where placement chooses as the realm stands now, or on
    /// a machine started again or made for it. Where its wait beside
    /// ended on a place another machine gave it, `taken` is that
    /// placement, counted already, and it is weighed no more. Where
    /// who asks was read before a wait beside, `who` is that reading,
    /// and the start is placed, started again for and made for as
    /// that asker's, since its asker has most often ended by the time
    /// such a wait is over: read again then, the person's own start
    /// was told as one nobody known asks and refused the room it had
    /// waited for. It is counted, and lent a carry's bookings, as
    /// `by` says, read before those waits
    /// ([`Self::counts_arriving`], [`Self::carried_as`]). A start by
    /// which this node brings a session back is started here or
    /// answered `nowhere`: no stopped machine is started again for
    /// it, none is made, and no provider is asked what it offers.
    async fn placed_as_it_stands(
        &self,
        (asked, at, by): (Start, i64, WeighedBy),
        fence: Option<crate::declared::Kind>,
        screen: Screen,
        (reopens, taken): (bool, Option<(placement::Decision, jiff::Timestamp)>),
        who: Option<&Asker>,
    ) -> Reply {
        let admits = match who {
            Some(who) => self.admits_as(who),
            None => self.admits().await,
        };
        let admits = self.admits_arriving(&asked, &by, admits);
        let within = relayed_within(at, jiff::Timestamp::now().as_millisecond());
        let (decision, weighed) = if let Some(taken) = taken {
            taken
        } else {
            self.decided(&placed_as(&asked), by.counts, fence, screen, &admits)
        };
        // A start naming its machine is pinned there, past room or not.
        let names = |need: &Need| matches!(need, Need::Machine(_));
        let past_room = !reopens
            && asked.may_cost
            && !asked.work.needs.iter().any(names)
            && placement::placed_past_room(&decision);
        let (misses, nowhere) = match decision.placement {
            Placement::Placed { machine, .. } if reopens && machine != self.machine => {
                return self.asked_there(&machine, asked, true, within).await;
            }
            Placement::Placed { machine, .. } => {
                let ground = (at, fence, screen, &admits);
                if past_room && let Some(cloud) = self.in_the_cloud_past_room(&asked, ground).await
                {
                    // Asked of the cloud instead, so it weighs here no longer.
                    self.lock().starts.unplaced(&machine, weighed);
                    return cloud;
                }
                return self
                    .started_where_placed((machine, weighed), asked, ground)
                    .await;
            }
            Placement::Pending { misses } => {
                let nowhere = nowhere_now(&placement::reasons_to(&asked.work, &misses));
                (misses, nowhere)
            }
            Placement::Refused { misses } => {
                if let Some(why) = fenced_out(&asked.work, &misses, fence) {
                    return Err(why);
                }
                let nowhere = format!("nowhere: {}", placement::reasons_to(&asked.work, &misses));
                (misses, nowhere)
            }
        };
        // Said last, where a road after this one refuses it for want
        // of a machine; a machine started again that then fails to
        // start it answers in its own words.
        let ending = placement::ending_to(&asked.work, &misses);
        // Placement here gave it no machine: unless what follows
        // sends it on, nothing of it left this one.
        if let Some(starts) = &self.carry_starts {
            starts.placed_nowhere();
        }
        // A session this node brings back names this machine alone,
        // as a reopening names its own: no machine a provider offers
        // would take it, so none is asked what it offers. Until 10
        // December 2026 each ask of a return this machine didn't
        // take ran every provider's program for its offers.
        if reopens || self.brings_back.is_some() {
            return Err(nowhere + &ending);
        }
        // A machine kept stopped is started again before another is made.
        let stopped = match self.start_on_stopped(&asked, &misses, fence, who).await {
            Ok(answered) => return answered,
            Err(stopped) => stopped,
        };
        // A start that never said it may cost is told to say so of
        // a machine kept stopped, which is a flag, so nothing after
        // it says that no flag asks past its machine's reasons.
        let ending = match &stopped {
            Some(_) if !asked.may_cost => String::new(),
            _ => ending,
        };
        // No offer is of a machine by its name, one not yet made
        // having none, so a start that names its machine asks no
        // provider what it offers and is told no provider's words.
        let made = if asked.work.needs.iter().any(names) {
            Err(nowhere)
        } else if asked.may_cost {
            self.start_on_made(asked, &misses, fence, who).await
        } else {
            self.start_on_free(asked, nowhere, fence, who).await
        };
        let made = match stopped {
            Some(stopped) => made.map_err(|why| format!("{why}; and {stopped}")),
            None => made,
        };
        // Whatever road refused it, the machines only the word kept
        // it from are named last, with what mends that.
        made.map_err(|why| word_alone::ended(why + &ending, &misses, &self.machine))
    }
}
