//! The wait for a machine to be handed what a session there
//! would lack, where that alone keeps a start off it, what a refusal
//! says of that wait, and a start had wait beside the one a machine
//! linked for, placed on another machine where one would take it.

use std::time::Duration;

use tokio::sync::watch;

use super::super::{
    Admits, Asker, Away, Counts, FED_WITHIN, Screen, Shared, UNFED_BESIDE, UNFED_STANDS, Unfed,
    WAITED_BESIDE, Waited, WaitedBeside, WeighedBy, held_screen, lacks_the_same, placed_as,
    waited_until,
};
use crate::facts::Readiness;
use crate::made::Made;
use crate::placement::{Placement, Work};
use crate::store::Store;
use crate::wire::Start;
use crate::{facts, placement};

impl<S: Store> Shared<S> {
    /// What a refusal says of the wait where `machine`, linked with
    /// its own record saying a session there would lack `lacks`, was given
    /// its time within [`UNFED_STANDS`] and handed nothing of what it
    /// lacked then ([`Inner::unfed`]): it says each name kept still,
    /// whatever it lacks beside, and `there` minds one of them, which
    /// it was given its time for already. The log is told. Nothing
    /// where the start is to wait: for one past its hour, whether or
    /// not what watches it has had its turn to take it out; for one
    /// that no longer says a name kept, which what watches it takes
    /// out on its own turn, so the two judge alike whichever is
    /// first; and for one `there` minds only by what it lacks beside,
    /// which it was never given a time for.
    fn unfed_still(&self, there: &Work, machine: &str, lacks: &[String]) -> Option<String> {
        let minds = |name: &String| !there.tolerating(&format!("{}{name}", placement::LACKS));
        let (given, kept) = (self.lock().unfed.get(machine))
            .filter(|unfed| unfed.at.elapsed() < UNFED_STANDS)
            .filter(|unfed| unfed.lacks.iter().all(|name| lacks.contains(name)))
            .filter(|unfed| unfed.lacks.iter().any(minds))
            .map(|unfed| (unfed.given.as_secs(), unfed.lacks.clone()))?;
        let lacked = lacks.join(" and ");
        if lacks_the_same(lacks, &kept) {
            said!(
                "{machine} linked, its own record saying a session there would lack {lacked} \
                 still, as when it was given {given}s to be handed that, so the start it \
                 linked for waits for nothing"
            );
            return Some(format!(
                "; {machine} was given {given}s before to be handed what it lacks, and \
                 lacks the same still"
            ));
        }
        let kept = kept.join(" and ");
        said!(
            "{machine} linked, its own record saying a session there would lack {lacked}, \
             {kept} of it still as when it was given {given}s to be handed that, so the \
             start it linked for waits for nothing"
        );
        Some(format!(
            "; {machine} was given {given}s before to be handed what it lacks, and lacks \
             {kept} still"
        ))
    }

    /// Waits for `made`, linked, to be handed what its own record says a
    /// session there would lack, where that alone keeps `there`, the
    /// start's work pinned to it, off it
    /// ([`placement::kept_off_by_its_lacks_alone`]): a start something
    /// else refuses too waits for nothing, since no feed mends that. It
    /// waits [`FED_WITHIN`] at most, through a link that drops or a
    /// look that finds no record of the machine, neither of which says
    /// whether it was fed; no longer once the machine is stopped or has
    /// left the realm by what it declares, which no feed reaches, and it
    /// wakes for a leaving as the time it declares comes due; and
    /// not at all for a machine given its time within [`UNFED_STANDS`] that
    /// was handed nothing of what it lacked ([`Self::unfed_still`]).
    /// The log is told as the wait begins and as it ends, and once
    /// where it goes on with no record of the machine, since the
    /// start's asker has left long before a quarter of an hour is up.
    /// Answers what a refusal
    /// says of the wait, nothing where there was none or the machine no
    /// longer says it lacks the thing; or where the machine went, the
    /// wait ended by that.
    pub(in crate::node) async fn once_fed(
        &self,
        there: &Work,
        made: &Made,
        fence: Option<crate::declared::Kind>,
        changed: &mut watch::Receiver<u64>,
    ) -> Result<String, Away> {
        let machine = &made.machine;
        let Some(lacks) = self.lacks_alone_keep_off(there, machine, fence) else {
            return Ok(String::new());
        };
        let lacked = lacks.join(" and ");
        let within = self.lock().fed_within.unwrap_or(FED_WITHIN);
        if let Some(before) = self.unfed_still(there, machine, &lacks) {
            return Ok(before);
        }
        said!(
            "{machine} linked, its own record saying a session there would lack {lacked}, so \
             the start it linked for waits {}s at most for it to be handed that",
            within.as_secs()
        );
        let began = tokio::time::Instant::now();
        // Said for a start asked meanwhile to wait beside this one,
        // and taken back as this wait ends, answered or dropped.
        let fed = self.feeds(machine, within, began + within);
        let who = "the start it linked for";
        let waited = (self.until_fed(there, machine, (&lacked, who), within, changed)).await;
        drop(fed);
        let after = began.elapsed().as_secs_f64();
        match waited {
            // What the machine says now, not that it was handed a thing:
            // one that stops saying what it lacks reads the same, and
            // takes the start as a machine that says none of it does.
            Some(Waited::Fed) => {
                said!(
                    "{machine}'s own record no longer says a session there would lack \
                     {lacked}, {after:.0}s on, so the start it linked for goes on"
                );
                Ok(String::new())
            }
            Some(Waited::Away(away)) => {
                said!(
                    "{machine} {} {after:.0}s into the wait for it to be handed \
                     {lacked}, where no feed reaches it, so the start it linked for \
                     waits no longer",
                    away.said()
                );
                Err(away)
            }
            None => Ok(self.unfed_after(machine, within)),
        }
    }

    /// Waits `within` at most for `machine`'s own record to say no longer a
    /// thing a session there would lack that `there` minds, through a
    /// link that drops or a look that finds no record of the machine,
    /// neither of which says whether it was fed. Answers how the wait
    /// ended: fed, or the machine stopped or left, where no feed
    /// reaches it; nothing where the time ran out with the machine
    /// lacking it still, out of reach or with no record found. It wakes
    /// as the node's machines move (`changed`) and as a leaving the
    /// machine declares comes due, and looks once more as the time runs
    /// out. The log is told once where it goes on with no record of the
    /// machine, naming what waits by `said`, the names lacked and who
    /// waits.
    async fn until_fed(
        &self,
        there: &Work,
        machine: &str,
        said: (&str, &str),
        within: Duration,
        changed: &mut watch::Receiver<u64>,
    ) -> Option<Waited> {
        let (lacked, who) = said;
        let began = tokio::time::Instant::now();
        // Read of the realm's other machines alone, which this one is
        // never among: each wake would else measure this machine too.
        let seen = || (self.others().into_iter()).find(|one| one.name == *machine);
        // One out of reach says nothing of whether it was fed,
        // and neither does one with no record, which a read that failed
        // leaves as one that left does, so the wait goes on; one
        // stopped, or whose record says it left, is fed by nothing.
        let stands = |one: &Option<facts::Machine>| match one {
            None => (self.has_left(machine)).then_some(Waited::Away(Away::Left)),
            Some(one) if one.state == Readiness::Stopped => Some(Waited::Away(Away::Stopped)),
            Some(one) if one.state != Readiness::Ready => None,
            Some(one) if placement::kept_off_by_a_lack(there, one) => None,
            Some(_) => Some(Waited::Fed),
        };
        let ended = async {
            let mut unread = false;
            loop {
                let one = seen();
                if let Some(ended) = stands(&one) {
                    break ended;
                }
                // Said once, however often it wakes to none: nothing
                // else tells that the node reads the machine no longer.
                if one.is_none() && !unread {
                    unread = true;
                    said!(
                        "{machine}'s record can't be read {:.0}s into the wait for \
                         {machine} to be handed {lacked}, which says nothing of whether \
                         it was, so {who} waits on",
                        began.elapsed().as_secs_f64()
                    );
                }
                // A leaving comes due by the clock and moves no record,
                // so the wait wakes a moment past the time its record
                // names too, which the look above then finds.
                let leaves = one.and_then(|one| one.declared?.leaves_at);
                let due = async {
                    let Some(leaves) = leaves else {
                        return std::future::pending().await;
                    };
                    let left = leaves.duration_since(jiff::Timestamp::now());
                    let left = Duration::try_from(left).unwrap_or_default();
                    tokio::time::sleep(left + Duration::from_millis(1)).await;
                };
                tokio::select! {
                    // The node holds the sender for as long as it answers.
                    _ = changed.changed() => {}
                    () = due => {}
                }
            }
        };
        match tokio::time::timeout(within, ended).await {
            Ok(waited) => Some(waited),
            // Nothing woke the wait for what moved since its last wake
            // with the node told nothing, as a record kept just as the
            // time ran out: looked at once more, so a machine stopped
            // or gone by then, or a machine fed, ends the wait as it would
            // have, and none is said to have been out of reach, or to
            // have a record that couldn't be read.
            Err(_) => stands(&seen()),
        }
    }

    /// The place another machine gives `work` as the realm's machines
    /// move, for a start that waits beside the one a machine linked for
    /// ([`Self::waits_beside`]); it ends on nothing else. A look that
    /// counts nothing finds the place, so a wait is written to no log
    /// as the realm moves, and the place is counted in the turn that
    /// finds it, so one place takes one of the starts beside and the
    /// rest wait on. Counted only once the wait was over, every
    /// start beside left for the one place, and all but one went on
    /// to a make with the time of the machine they waited on still
    /// running. That weighing is kept in the placements' log only
    /// where it places: one that ends no wait is no start refused,
    /// since the start waits on.
    /// Both looks hold the start to the machines booked for `who`,
    /// its asker as read before the wait and as the start's own
    /// weighing after holds it, among those booked as each look is
    /// made: read anew, an asker that had ended was nobody known, and
    /// a place the start's asker may have ended no wait. The look that
    /// counts nothing tells the log nothing of this machine's launcher
    /// ([`Self::weigh_saying`]), which the start's weighing before the
    /// wait said.
    pub(in crate::node) async fn taken_elsewhere(
        &self,
        work: &Work,
        (fence, screen, who): (Option<crate::declared::Kind>, Screen, &Asker),
        mut moved: watch::Receiver<u64>,
    ) -> (String, (placement::Decision, jiff::Timestamp)) {
        loop {
            if moved.changed().await.is_err() {
                // The node answers no longer: nothing moves.
                return std::future::pending().await;
            }
            let admits = self.admits_as(who);
            let ground = (fence, screen, &admits);
            let (record, _) = self.weigh_saying(work, Counts::Never, ground, &[], false);
            if !matches!(record.decision.placement, Placement::Placed { .. }) {
                continue;
            }
            let (record, weighed) = self.weigh(work, Counts::Always, (fence, screen, &admits), &[]);
            if let Placement::Placed { machine, .. } = &record.decision.placement {
                let on = machine.clone();
                self.kept_in_log(&record, Counts::Always, weighed);
                break (on, (record.decision, weighed));
            }
        }
    }

    /// Has `asked` wait beside the start a machine linked for, where that
    /// machine is in the time it was given to be fed ([`Inner::feeding`])
    /// and what it says a session there would lack is all that keeps
    /// `asked` off it, placed nowhere else, as an agent in the fence
    /// `fence` asks through `screen`. Such a start went on to a make
    /// at once: one machine for each, beside a machine minutes from
    /// being fed. It waits no longer than is left of the machine's time,
    /// and not at all where the start would be placed, or where
    /// anything else keeps it off the machine too, which no feed mends.
    /// It holds nothing back for good: once the machine is fed, is
    /// stopped or has left, another machine would take the start,
    /// weighed again each time the realm's machines move, or the time
    /// is out, the start goes on as any does, to a make where it may
    /// cost. A start that may not cost waits the same, since the machine
    /// is the one place it has. Answers what the start goes on with:
    /// the place another machine gave it, counted as the wait ended;
    /// what a refusal after says of the wait, whatever ended it; and
    /// nothing where it didn't wait. With it, who asks, where that was
    /// read: before any
    /// wait, and held for all the start does after it
    /// ([`Self::placed_as_it_stands`]), as a make's asker is told as
    /// it was though it ends meanwhile. A grant read then holds the
    /// same, for a wait as for a make begun under it. The log is
    /// told as the wait begins and ends. The look that finds the
    /// machine weighs the start as its placing will (`by`: its count,
    /// by [`Counts::ahead`], and the bookings a carry's line lends
    /// it, by [`Self::admits_ahead`]); the one that finds another
    /// machine weighs and counts it as any start still, by its
    /// asker's bookings alone, which the arrival of a
    /// quest's own trees, naming one machine, is never taken by
    /// while that machine holds all it may.
    pub(in crate::node) async fn waits_beside(
        &self,
        (asked, by): (&Start, &WeighedBy),
        fence: Option<crate::declared::Kind>,
        screen: Screen,
    ) -> (WaitedBeside, Option<Asker>) {
        let now = tokio::time::Instant::now();
        if !(self.lock().feeding.values()).any(|one| one.until > now) {
            return (WaitedBeside::AsItStands, None);
        }
        let whoever = self.asker_of_a_make().await;
        let admits = self.admits_ahead(asked, by, self.admits_as(&whoever));
        let work = placed_as(asked);
        // Heard from before the machine is judged, so no move is missed.
        let mut changed = self.said.machines.subscribe();
        let moved = self.said.machines.subscribe();
        let (record, _) = self.weigh(&work, by.counts.ahead(), (fence, screen, &admits), &[]);
        let (Placement::Pending { misses } | Placement::Refused { misses }) =
            &record.decision.placement
        else {
            return (WaitedBeside::AsItStands, Some(whoever));
        };
        let now = tokio::time::Instant::now();
        let room = {
            let inner = self.lock();
            record.machines.iter().find_map(|one| {
                let fed = inner.feeding.get(&one.name)?;
                let left = fed.until.checked_duration_since(now)?;
                let lacks = one.room.as_ref()?.lacks.as_ref()?;
                placement::kept_off_by_its_lacks_alone(&work, one, misses).then(|| {
                    let given = fed.given.as_secs();
                    (one.name.clone(), lacks.join(" and "), given, left)
                })
            })
        };
        let Some((machine, lacked, given, left)) = room else {
            return (WaitedBeside::AsItStands, Some(whoever));
        };
        let program = (asked.command.first())
            .map_or("", String::as_str)
            .escape_debug()
            .to_string();
        said!(
            "a start of {program} is kept off {machine} by what its own record says a session \
             there would lack alone, {lacked}, with {:.0}s left of the {given}s the machine \
             was given to be handed that, so it waits beside the start that machine linked for",
            left.as_secs_f64()
        );
        let began = tokio::time::Instant::now();
        let who = "the start that waits beside the one it linked for";
        // Weighed again as the realm's machines move, so a machine
        // that comes to take the start ends the wait: the machine it
        // waits on is one place among those it may go.
        let elsewhere = self.taken_elsewhere(&work, (fence, screen, &whoever), moved);
        // The machine it waits on first: fed, the start is placed there
        // by the same move that would say so of the weighing.
        let waited = tokio::select! {
            biased;
            waited = self.until_fed(&work, &machine, (&lacked, who), left, &mut changed) => {
                Ok(waited)
            }
            taken = elsewhere => Err(taken),
        };
        let after = began.elapsed().as_secs_f64();
        let ended = match waited {
            Ok(Some(Waited::Fed)) => {
                said!(
                    "{machine}'s own record no longer says a session there would lack \
                     {lacked}, {after:.0}s on, so the start of {program} that waited \
                     beside the one it linked for is placed"
                );
                let fed = format!(
                    "{machine}'s own record no longer said a session there would lack {lacked}"
                );
                WaitedBeside::Over(waited_until(&machine, &fed, after))
            }
            Ok(Some(Waited::Away(away))) => {
                said!(
                    "{machine} {} {after:.0}s into the wait for it to be handed \
                     {lacked}, where no feed reaches it, so the start of {program} that \
                     waited beside the one it linked for is placed as it stands",
                    away.said()
                );
                let went = format!("{machine} {}", away.said());
                WaitedBeside::Over(waited_until(&machine, &went, after))
            }
            Err((on, taken)) => {
                said!(
                    "{on} would take the start of {program} {after:.0}s into its wait \
                     beside the start {machine} linked for, so it waits no longer for \
                     {machine} to be handed {lacked}"
                );
                let took = format!("{on} would take it");
                WaitedBeside::Taken(taken, waited_until(&machine, &took, after))
            }
            Ok(None) => {
                said!(
                    "{machine} wasn't seen to be handed {lacked} in what was left \
                     of its {given}s, so the start of {program} that waited beside the \
                     one it linked for goes on as it stands"
                );
                WaitedBeside::Over(format!(
                    "{WAITED_BESIDE}{machine} linked for, and {machine} was given {given}s \
                     to be handed {lacked}{UNFED_BESIDE}"
                ))
            }
        };
        (ended, Some(whoever))
    }

    /// Whether `machine` has left the realm by what it declares, which
    /// tells one that left from one no record is found of now:
    /// neither is among the realm's other machines ([`Self::others`]).
    fn has_left(&self, machine: &str) -> bool {
        let now = jiff::Timestamp::now();
        (self.store.machines().into_iter())
            .filter(|one| one.name == machine)
            .any(|one| one.declared.is_some_and(|said| said.has_left(now)))
    }

    /// What a refusal says of `machine`, which was given `within`
    /// to be handed what it lacks and wasn't seen to be: kept as unfed
    /// ([`Inner::unfed`]) where its own record says so still, and watched
    /// ([`Self::watch_unfed`]) by one task, however many starts waited
    /// on it: what watches one kept already takes up what is kept in
    /// its place. Nothing is kept of one out of reach as the time ran
    /// out, nor of one this node found no record of then, either of
    /// which may have been fed since. The log is told which.
    fn unfed_after(&self, machine: &str, within: Duration) -> String {
        let given = within.as_secs();
        let Some(one) = (self.others().into_iter()).find(|one| one.name == machine) else {
            said!(
                "{machine}'s record couldn't be read as the {given}s {machine} was given \
                 to be handed what it lacks ran out, so nothing is kept of whether it \
                 was, and the start it linked for is refused"
            );
            return format!(
                "; {machine} was given {given}s to be handed what it lacks, and nothing \
                 says whether it was"
            );
        };
        let still = Some(one)
            .filter(|one| one.state == Readiness::Ready)
            .and_then(|one| one.room.and_then(|room| room.lacks));
        let Some(still) = still else {
            said!(
                "{machine} was out of reach as the {given}s it was given to be \
                 handed what it lacks ran out, so nothing is kept of whether it was, \
                 and the start it linked for is judged on what it says now"
            );
            return format!(
                "; {machine} was given {given}s to be handed what it lacks, and it was \
                 out of reach as they ran out"
            );
        };
        let unfed = Unfed {
            lacks: still,
            given: within,
            at: tokio::time::Instant::now(),
        };
        let watched = self.lock().unfed.insert(machine.to_owned(), unfed);
        if watched.is_none() {
            self.watch_unfed(machine.to_owned());
        }
        said!(
            "{machine} wasn't handed what it lacks within {given}s, so the start \
             it linked for is judged on what it says now"
        );
        format!("; {machine} was given {given}s to be handed what it lacks")
    }

    /// Watches `machine`, kept as unfed ([`Inner::unfed`]), until it
    /// is seen to say no longer a thing it lacked as its time ran
    /// out, and takes it out then: handed any of it, its feed works and
    /// was late, so the next start it links for is given its time
    /// again. A machine's first word at a link is always that it lacks
    /// what it has not yet been handed, so only what is seen between
    /// links tells a late feed from an account that will never hold
    /// the thing. One that lacks more beside, says the same in another
    /// order, says nothing of what it lacks, or is away, shows neither.
    /// It alone takes a mark out, and only the one it read, so one
    /// task watches a name however often it is kept anew; it ends as
    /// it takes the mark out, at [`UNFED_STANDS`] at the latest or on
    /// its first turn once the node stopped, holding the node until
    /// then. The log is told of one taken out early.
    fn watch_unfed(&self, machine: String) {
        let node = self.clone();
        tokio::spawn(async move {
            let mut changed = node.said.machines.subscribe();
            loop {
                let kept =
                    (node.lock().unfed.get(&machine)).map(|unfed| (unfed.lacks.clone(), unfed.at));
                let Some((lacked, at)) = kept else {
                    return;
                };
                let left = UNFED_STANDS.saturating_sub(at.elapsed());
                let says = (node.others().into_iter())
                    .find(|one| one.name == machine && one.state == Readiness::Ready)
                    .and_then(|one| one.room.and_then(|room| room.lacks))
                    .filter(|says| lacked.iter().any(|name| !says.contains(name)));
                let stopped = node.stopped.load(std::sync::atomic::Ordering::Relaxed);
                if !left.is_zero() && says.is_none() && !stopped {
                    // The node holds the sender for as long as this runs.
                    let _ = tokio::time::timeout(left, changed.changed()).await;
                    continue;
                }
                // One kept anew since this turn read it is judged on
                // the next, by its own time and names.
                let taken = {
                    let mut inner = node.lock();
                    let read = (inner.unfed.get(&machine)).is_some_and(|unfed| unfed.at == at);
                    if read {
                        inner.unfed.remove(&machine);
                    }
                    read
                };
                if !taken {
                    continue;
                }
                if let Some(says) = says {
                    let says = match says.join(" and ") {
                        names if names.is_empty() => "nothing".to_owned(),
                        names => names,
                    };
                    said!(
                        "{machine}'s own record says a session there would lack {says}, where \
                         it lacked {} as the time it was given to be handed that ran \
                         out, so it was handed something since and the next start it \
                         links for waits for it again",
                        lacked.join(" and ")
                    );
                }
                return;
            }
        });
    }

    /// What `machine`'s own record says a session there would lack, where
    /// that alone keeps `there` off it, in the fence `fence`: judged
    /// once, as the start will be placed, and keeping nothing. None
    /// where it would be placed, where anything else refuses it too,
    /// or where the machine isn't among those judged.
    fn lacks_alone_keep_off(
        &self,
        there: &Work,
        machine: &str,
        fence: Option<crate::declared::Kind>,
    ) -> Option<Vec<String>> {
        let ground = (fence, held_screen(fence), &Admits::All);
        let (record, _) = self.weigh(there, Counts::Never, ground, &[]);
        let (Placement::Pending { misses } | Placement::Refused { misses }) =
            &record.decision.placement
        else {
            return None;
        };
        let one = record.machines.iter().find(|one| one.name == machine)?;
        placement::kept_off_by_its_lacks_alone(there, one, misses)
            .then(|| one.room.as_ref().and_then(|room| room.lacks.clone()))
            .flatten()
    }
}
