//! A run a worker this node dialled asked of it. A worker was asked
//! and asked nothing back, so a session there could run a command on
//! the machines beside its own and on none else: not on the machine
//! that made it, and so on none that only that machine reaches. Its
//! link's end now hands such a run to this node as a strictly fenced
//! agent's ([`crate::link`]), and this node says so again of every
//! run that comes from a machine it keeps as its worker, so nothing
//! that end left out makes one looser. It is placed as a run asked
//! here is, on this machine or on another this node reaches, but on
//! none that doesn't say it runs Linux, for the reason said where
//! that system is named ([`LINUX`]), and counted with
//! the runs taken for machines beside ([`run_beside::Going`]), so
//! the workers a machine made fill nothing its own sessions ask for.
//! An act such a worker asks ([`super::acted`]) is counted with
//! them and held to no system: it runs its machine's own words and
//! none of its asker's.
//!
//! What such a worker asks may be handed on to another machine,
//! whose link proves this machine and no more, so its record would
//! keep the run as this machine's. This node says which worker as it
//! hands one on ([`where_asked`]), and the machine that hears it
//! keeps that beside the machine its link proved.

use super::demand::names_a_machine;
use super::{GoingBeside, Shared, run_beside};
use crate::declared::Kind;
use crate::placement::{Need, Work};
use crate::run::A_WORKERS_SYSTEM as LINUX;
use crate::store::Store;
use crate::wire::{By, Run};

/// Keeps in `started`, this node's record of the run or act `asked`,
/// where the machine it came from says it was asked
/// ([`Run::asked_on`]), and leaves in `asked` what this node says of
/// that as it hands it on. What it heard is another machine's word,
/// which its link proved nothing of: kept only of one that came from
/// another machine, and only in a machine's name's shape, so no
/// machine puts a sentence of its own in this one's record. What it
/// says is its own: the worker the run came from, as this node's link
/// proved it, where a worker this node `dialled` asked it, and
/// nothing of any other, whatever it heard.
pub(super) fn where_asked(asked: &mut Run, dialled: bool, started: &mut serde_json::Value) {
    let heard = asked.asked_on.take().filter(|_| asked.from.is_some());
    if let Some(heard) = heard.filter(|said| names_a_machine(said)) {
        started["asked_on"] = serde_json::Value::from(&**heard);
    }
    let from = asked.from.clone().filter(|_| dialled);
    asked.asked_on = from.map(|from| Box::new(from.into()));
}

/// Keeps in `started`, this node's record of the run `asked`, who
/// asked it and where: the person, where their node sent it to an agents'
/// machine as an agent's, so the record tells the person's run sent to a
/// machine from an agent's own, here and on the machine alike; and where
/// the machine it came from says it was asked ([`where_asked`]).
pub(super) fn who_asked(asked: &mut Run, dialled: bool, started: &mut serde_json::Value) {
    if let Some(person) = asked.asked_by {
        started["asked_by"] = serde_json::json!(person);
    }
    where_asked(asked, dialled, started);
}

impl<S: Store> Shared<S> {
    /// Takes `asked` as one a worker this node dialled asked, counting
    /// it among that worker's for as long as what this answers is
    /// held; nothing where it came from no machine, from one the
    /// store doesn't keep as a worker, was taken as a machine
    /// `beside`'s, or its asker wasn't `judged` the person's, as a
    /// link's end is where a person works: where none does, a node
    /// runs nothing asked from another machine but its maker's and a
    /// machine beside's, and says so itself. One taken is an agent's,
    /// strictly fenced, asked by no person, whatever it said.
    ///
    /// # Errors
    ///
    /// When as many already go for that worker, or for all such
    /// machines, as are run at once, saying the count and that it is
    /// asked again once one ends.
    /// When it would run on a machine that says another system than
    /// Linux ([`Self::kept_to_linux`]). And when an asker judged an
    /// agent's says its run came from another machine and it was
    /// taken as no machine `beside`'s, on a machine that keeps which
    /// one made it or not, as `kept` says: only this node's link to
    /// another machine says a run came from there, and it asks as no
    /// agent, and a run from elsewhere may stand in a tree shared
    /// with that machine.
    pub(super) fn takes_its_workers(
        &self,
        asked: &mut Run,
        (judged, kept): (By, bool),
        beside: bool,
    ) -> Result<Option<GoingBeside>, String> {
        let dialled = |from: &String| judged == By::Person && self.store.is_worker(from);
        let Some(from) = asked.from.clone().filter(|from| !beside && dialled(from)) else {
            if !beside && asked.from.is_some() && matches!(judged, By::Agent(_)) {
                return Err(self.runs_nothing_from_elsewhere(judged, kept));
            }
            return Ok(None);
        };
        asked.by = Some(By::Agent(Kind::Strict));
        asked.asked_by = None;
        self.kept_to_linux(&mut asked.work, &from)?;
        self.counted_for(from).map(Some)
    }

    /// Takes the act `asked` is as one a worker this node dialled
    /// asked, where its asker was `judged` the person's, as a link's
    /// end is where a person works, and it came from a machine the
    /// store keeps as a worker: counted among that worker's runs for
    /// as long as what this answers is held, and a strictly fenced
    /// agent's, asked by no person, whatever it said. Nothing where
    /// it came from no such machine. It is held to no system
    /// ([`Self::kept_to_linux`]), since an act runs what its machine
    /// declares and no word of its asker's.
    ///
    /// # Errors
    ///
    /// When as many already go for that worker, or for all such
    /// machines, as are run at once ([`Self::counted_for`]).
    pub(super) fn takes_its_workers_act(
        &self,
        asked: &mut Run,
        judged: By,
    ) -> Result<Option<GoingBeside>, String> {
        let dialled = |from: &String| judged == By::Person && self.store.is_worker(from);
        let Some(from) = asked.from.clone().filter(dialled) else {
            return Ok(None);
        };
        asked.by = Some(By::Agent(Kind::Strict));
        asked.asked_by = None;
        self.counted_for(from).map(Some)
    }

    /// Counts one more run going for `from`, a worker this node
    /// dialled, for as long as what this answers is held.
    ///
    /// # Errors
    ///
    /// When as many already go for that worker, or for all such
    /// machines, as are run at once, saying the count and that it is
    /// asked again once one ends.
    fn counted_for(&self, from: String) -> Result<GoingBeside, String> {
        let here = &self.machine;
        (self.lock().beside.counts(&from)).map_err(|full| {
            let most = match full {
                run_beside::Full::Its(its) => format!(
                    "{here} runs {its} for it already, the most it runs at once for one \
                     machine it dialled"
                ),
                run_beside::Full::All(all) => format!(
                    "{here} runs {all} already for other machines, the most it runs at once \
                     for them all"
                ),
            };
            format!(
                "a run {from:?} asked of {here}, which dialled it, isn't taken: {most}: ask it \
                 again once one of them ends"
            )
        })?;
        Ok(GoingBeside {
            inner: self.inner.clone(),
            from,
        })
    }

    /// Holds `work`, which a worker `from` this node dialled asked,
    /// to machines that say they run Linux ([`LINUX`]), by a need of
    /// that system it is placed with here and carries wherever it is
    /// sent on, added here where its link's end added none, so one
    /// taken as a worker's by this node's record alone is held too.
    /// A machine that hasn't said its system is placed on no more
    /// than one that says another.
    ///
    /// # Errors
    ///
    /// When it names a machine this node knows to say another
    /// system, this one among them, saying which and what works.
    fn kept_to_linux(&self, work: &mut Work, from: &str) -> Result<(), String> {
        let names = |name: &String| work.needs.contains(&Need::Machine(name.clone()));
        let other = self.machines().into_iter().find_map(|one| {
            let system = one.system.filter(|system| system != LINUX)?;
            names(&one.name).then_some((one.name, system))
        });
        if let Some((name, system)) = other {
            let here = &self.machine;
            return Err(format!(
                "a run {from:?} asked of {here}, which dialled it, isn't taken: it would run \
                 on {name}, which runs {system}, and {here} runs what a machine it dialled \
                 asks on linux machines alone: ask it of a machine that runs linux"
            ));
        }
        let linux = Need::System(LINUX.to_owned());
        if !work.needs.contains(&linux) {
            work.needs.push(linux);
        }
        Ok(())
    }
}
