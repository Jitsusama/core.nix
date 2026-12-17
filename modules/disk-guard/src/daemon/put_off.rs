//! Putting off a frozen writer's ask while the service manager is away:
//! two asks gone unanswered in a step speak for the manager, so the
//! writers after them aren't each made to wait it out, yet none is put
//! off for good. Past those two, a step makes at most two more owed
//! asks that go unanswered or whose thaw fails short of a reply on the
//! bus, as such a thaw may have waited out its patience too; owed
//! asks spent so before the two silences count toward those two.

use super::runaways::REFREEZE_AFTER;
use crate::clock::Tick;
use crate::state::{Memory, PutOff};
use crate::writers::Frozen;

/// What a frozen writer's turn in a step comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// Asked, as nothing puts it off.
    Asked,
    /// Asked as owed, being put off at its last turn: one of the two owed
    /// longest, reached before two asks went unanswered, or reached while
    /// the owed asks spent and the two owed longest still to be asked
    /// come to fewer than two.
    Owed,
    /// Put off, and told of in the log, by the two units whose silence
    /// put it off, when `named`.
    PutOff { named: Option<(String, String)> },
}

/// The asks of a step gone unanswered, by the units they were of, in
/// order; those of the two writers owed their asks longest, who are
/// asked whatever goes unanswered, still to be asked; the writers asked
/// as owed whose asks are yet to be spent; and how many were spent,
/// going unanswered or with a thaw that failed short of a reply.
#[derive(Debug)]
pub(super) struct Silences {
    units: Vec<String>,
    served: Vec<String>,
    asked_owed: Vec<String>,
    owed_spent: usize,
}

impl Silences {
    /// Before a step's asks: none gone unanswered yet, and served the two
    /// of `memory`'s frozen writers owed longest whose half minute is
    /// out, ties in the order they're walked.
    pub(super) fn new(memory: &Memory, tick: &Tick) -> Self {
        let owed = |writer: &Frozen| {
            let at = owed_since(memory, &writer.unit)?;
            let due = tick.monotonic - at >= REFREEZE_AFTER;
            due.then_some((at, writer.unit.clone()))
        };
        let mut longest: Vec<(f64, String)> = memory.frozen.iter().filter_map(owed).collect();
        longest.sort_by(|(left, _), (right, _)| left.total_cmp(right));
        let served = longest.into_iter().take(2).map(|(_, unit)| unit).collect();
        Self {
            units: Vec::new(),
            served,
            asked_owed: Vec::new(),
            owed_spent: 0,
        }
    }

    /// Notes that the ask of `unit` went unanswered.
    pub(super) fn missed(&mut self, unit: &str) {
        self.spent(unit);
        self.units.push(unit.to_owned());
    }

    /// Notes that the ask of `unit` cost a wait: it went unanswered, or
    /// its thaw failed short of a reply on the bus and so may have run
    /// out its patience though its question was answered after. An ask
    /// as owed is spent once, whichever comes first.
    pub(super) fn spent(&mut self, unit: &str) {
        if let Some(index) = self.asked_owed.iter().position(|asked| asked == unit) {
            self.asked_owed.remove(index);
            self.owed_spent += 1;
        }
    }

    /// Notes that `unit` isn't asked this step, so one of the two owed
    /// longest holds no wait for it from the writers walked after it.
    pub(super) fn passed(&mut self, unit: &str) {
        self.served.retain(|longest| longest != unit);
    }
}

/// When `unit` was first put off, half a minute early, while its ask is
/// still owed: it's owed its ask half a minute on.
pub(super) fn owed_since(memory: &Memory, unit: &str) -> Option<f64> {
    match memory.put_off.get(unit) {
        Some(&PutOff::Owed(at)) => Some(at),
        _ => None,
    }
}

/// Decides `unit`'s turn, given the asks of this step gone unanswered so
/// far. Once two have gone unanswered they speak for the manager, which
/// isn't waited out again, and the writer is put off half a minute. One
/// alone may be a connection gone stale, which the next call makes
/// afresh, or an error of its own unit's, so it holds back no other.
///
/// The two owed their asks longest are asked whatever else went
/// unanswered, and the rest owed are asked too while the owed asks
/// spent, unanswered or with a thaw that failed short of a reply, and
/// those two still to be asked come to fewer than two. So past the
/// first two silences a step makes two such asks at most however many
/// writers are frozen, yet an owed writer walked after those two waits
/// no step behind owed asks answered, thawed or refused by a reply,
/// which cost no wait. The rest owed are put off again, each keeping
/// when it was first put off, so no count of units that never answer,
/// nor a step come late, holds one for good: each put off since, or
/// asked and put off once more, is served after it.
///
/// A writer is told of the first time it's put off while the manager is
/// away, by the two whose silence put it off.
pub(super) fn turn_for(
    memory: &mut Memory,
    unit: &str,
    silences: &mut Silences,
    tick: &Tick,
) -> Turn {
    let last = memory.put_off.get(unit).copied();
    let owed = matches!(last, Some(PutOff::Owed(_)));
    let serving = silences.served.iter().position(|longest| longest == unit);
    let spare = silences.owed_spent + silences.served.len() < 2;
    if silences.units.len() < 2 || (owed && (serving.is_some() || spare)) {
        if !owed {
            return Turn::Asked;
        }
        if let Some(index) = serving {
            silences.served.remove(index);
        }
        silences.asked_owed.push(unit.to_owned());
        memory.put_off.insert(unit.to_owned(), PutOff::Told);
        return Turn::Owed;
    }
    let fresh = tick.monotonic - REFREEZE_AFTER / 2.0;
    let at = owed_since(memory, unit).unwrap_or(fresh);
    memory.put_off.insert(unit.to_owned(), PutOff::Owed(at));
    let pair = || (silences.units[0].clone(), silences.units[1].clone());
    let named = last.is_none().then(pair);
    if let Some((first, second)) = &named {
        say!(
            "disk-guard: {unit} is put off, as {first} and {second} went unanswered; \
             asked in turn, those put off longest first"
        );
    }
    Turn::PutOff { named }
}

/// Forgets the put-off of each writer let go, as its unit is named by its
/// pid and may be another writer's next; and, once at most one frozen
/// writer's ask is left unanswered, each writer told of, as the manager
/// answers again, so one put off when it next goes away is told of
/// afresh. One unit left unanswered alone is taken as its own error, as
/// `turn_for` takes it. One frozen and still owed its ask is kept,
/// answered or not, as it's asked in its turn.
pub(super) fn forget(memory: &mut Memory, still: &[Frozen]) {
    let away = memory.unanswered.len() >= 2;
    let frozen = |unit: &String| still.iter().any(|writer| &writer.unit == unit);
    let kept = |unit: &String, state: &mut PutOff| {
        frozen(unit) && (away || matches!(state, PutOff::Owed(_)))
    };
    memory.put_off.retain(kept);
    memory.files_unread.retain(|unit, _| frozen(unit));
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::Watched;
    use super::super::runaways::thaw;
    use super::super::tests::running;
    use super::{Silences, Turn, forget, turn_for};
    use crate::clock::Tick;
    use crate::journal::Journal;
    use crate::state::{Memory, PutOff};
    use crate::writers::Frozen;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    pub(in crate::daemon) const UNIT: &str = "disk-guard-freeze-900.scope";

    /// Two writers owed longer than `UNIT`, still to be asked.
    const LONGER: [&str; 2] = [
        "disk-guard-freeze-1000.scope",
        "disk-guard-freeze-1100.scope",
    ];

    pub(in crate::daemon) fn at(monotonic: f64) -> Tick {
        Tick {
            wall: 0.0,
            monotonic,
            suspended: 0.0,
            boot: String::new(),
        }
    }

    fn unit(pid: u32) -> String {
        format!("disk-guard-freeze-{pid}.scope")
    }

    /// The asks of a step gone unanswered, `count` of them, of the writers
    /// 700, 800 and 1100 in turn, none asked as owed, with `served` those
    /// of the two owed longest still to be asked.
    fn silences(count: usize, served: &[&str]) -> Silences {
        let units = [700, 800, 1100][..count].iter().copied().map(unit);
        let served = served.iter().copied().map(str::to_owned).collect();
        Silences {
            units: units.collect(),
            served,
            asked_owed: Vec::new(),
            owed_spent: 0,
        }
    }

    pub(in crate::daemon) fn writer(pid: u32) -> Frozen {
        Frozen {
            unit: unit(pid),
            pid,
            start: 1,
            name: "writer".to_owned(),
            path: PathBuf::from("/home"),
            at: 0.0,
            unrecorded: false,
        }
    }

    #[test]
    fn a_writer_put_off_is_owed_its_turn_and_told_of_once_while_the_manager_is_away() {
        // Put off at every turn, it would stay frozen for good behind any
        // four units that never answer; told of at each, it would fill
        // the log for as long as the manager stays away.
        let mut memory = Memory::default();
        let mut turn = |count, served: &[&str], seconds| {
            let mut silent = silences(count, served);
            turn_for(&mut memory, UNIT, &mut silent, &at(seconds))
        };
        assert_eq!(turn(1, &[], 40.0), Turn::Asked, "put off after one silence");
        let named = Some((unit(700), unit(800)));
        let first = Turn::PutOff { named };
        let by_the_first_two = turn(3, &[], 40.0);
        assert_eq!(by_the_first_two, first, "not put off, or by others");
        assert_eq!(turn(2, &[UNIT], 70.0), Turn::Owed, "put off at its turn");
        let again = Turn::PutOff { named: None };
        assert_eq!(turn(2, &[], 100.0), again, "told of again");
        let next = memory.put_off[UNIT];
        assert_eq!(next, PutOff::Owed(70.0), "not owed half a minute on");
    }

    #[test]
    fn a_writer_owed_an_ask_waits_for_those_owed_longer_and_keeps_its_place() {
        // Asked in the order writers are walked, the first owed would take
        // every turn behind enough units that never answer; restamped as
        // it's passed over, it would never come to be owed longest.
        let mut memory = Memory::default();
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(10.0));
        let mut longer = silences(2, &LONGER);
        let passed_over = turn_for(&mut memory, UNIT, &mut longer, &at(70.0));
        let untold = Turn::PutOff { named: None };
        assert_eq!(passed_over, untold, "asked though not owed longest");
        let kept = memory.put_off[UNIT];
        assert_eq!(kept, PutOff::Owed(10.0), "served behind those since");
        let mut longest = silences(2, &[UNIT]);
        let served = turn_for(&mut memory, UNIT, &mut longest, &at(100.0));
        assert_eq!(served, Turn::Owed, "not asked once owed longest");
        assert!(longest.served.is_empty(), "still to be asked once asked");
    }

    #[test]
    fn a_writer_owed_waits_behind_no_owed_ask_answered() {
        // An answered ask costs no wait, so a writer put off behind two
        // owed asks answered would stay frozen a step for nothing; one
        // put off before two asks go unanswered, for less than the
        // manager's silence; and an owed ask spent twice, as one whose
        // thaw erred and whose question then went unanswered, would put
        // off a writer a wait was left for.
        let mut memory = Memory::default();
        for pid in [900, 1000, 1100, 1200, 1300] {
            memory.put_off.insert(unit(pid), PutOff::Owed(10.0));
        }
        let mut one = silences(1, &LONGER);
        let alone = turn_for(&mut memory, UNIT, &mut one, &at(70.0));
        assert_eq!(alone, Turn::Owed, "put off behind one silence");
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(10.0));
        let mut step = silences(2, &LONGER);
        let mut turn = |pid| turn_for(&mut memory, &unit(pid), &mut step, &at(70.0));
        let untold = Turn::PutOff { named: None };
        assert_eq!(turn(900), untold, "asked ahead of the two owed longest");
        assert_eq!(turn(1000), Turn::Owed, "one owed longest not asked");
        step.missed(&unit(1000));
        assert_eq!(step.owed_spent, 1, "an owed ask's silence uncounted");
        let mut turn = |pid| turn_for(&mut memory, &unit(pid), &mut step, &at(70.0));
        let past = turn(1200);
        assert_eq!(past, untold, "asked past one spent and one to serve");
        step.spent(&unit(1000));
        step.spent(&unit(700));
        assert_eq!(step.owed_spent, 1, "an owed ask spent twice, or another's");
        let mut turn = |pid| turn_for(&mut memory, &unit(pid), &mut step, &at(70.0));
        assert_eq!(turn(1100), Turn::Owed, "the other owed longest not asked");
        assert_eq!(turn(1200), Turn::Owed, "put off behind owed asks answered");
        step.spent(&unit(1200));
        let mut turn = |pid| turn_for(&mut memory, &unit(pid), &mut step, &at(70.0));
        assert_eq!(turn(1300), untold, "asked past two spent past the silences");
        // One of the two owed longest still to be asked holds one wait.
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(10.0));
        let mut held = silences(2, &LONGER[..1]);
        let spare = turn_for(&mut memory, UNIT, &mut held, &at(70.0));
        assert_eq!(spare, Turn::Owed, "put off with a wait to spare");
    }

    #[test]
    fn an_owed_ask_whose_thaw_and_question_both_fail_is_spent_once() {
        // In the order a step meets them: the thaw fails short of a
        // reply, then the question after it goes unanswered. Spent at
        // each, one ask would use both waits of the step.
        let mut memory = Memory::default();
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(10.0));
        let mut step = silences(2, &[UNIT]);
        let asked = turn_for(&mut memory, UNIT, &mut step, &at(70.0));
        assert_eq!(asked, Turn::Owed, "the owed longest not asked");
        step.spent(UNIT);
        step.missed(UNIT);
        assert_eq!(step.owed_spent, 1, "an owed ask spent twice over");
        assert_eq!(step.units.len(), 3, "its silence uncounted");
    }

    #[test]
    fn the_two_owed_longest_whose_half_minute_is_out_are_served() {
        let mut memory = Memory {
            frozen: Vec::from([900, 1000, 1100, 1200, 1300].map(writer)),
            ..Memory::default()
        };
        let owed = [(900, 50.0), (1000, 20.0), (1100, 10.0), (1200, 20.0)];
        for (pid, since) in owed {
            memory.put_off.insert(unit(pid), PutOff::Owed(since));
        }
        memory.put_off.insert(unit(1300), PutOff::Told);
        let served = Silences::new(&memory, &at(100.0)).served;
        let longest = [unit(1100), unit(1000)];
        assert_eq!(served, longest, "not the two owed longest, ties as walked");
        let early = Silences::new(&memory, &at(75.0)).served;
        assert_eq!(early, [unit(1100)], "served before its half minute is out");
    }

    #[test]
    fn a_writer_told_of_is_told_of_again_once_the_manager_answers_again() {
        // One unit left unanswered may be its own error, which isn't the
        // manager's, so it keeps no writer from being told of afresh.
        let mut memory = Memory::default();
        let still = [writer(900)];
        memory.put_off.insert(UNIT.to_owned(), PutOff::Told);
        let gone = |pid| (unit(pid), (40.0, "gone".to_owned()));
        memory.unanswered.extend([gone(700), gone(800)]);
        forget(&mut memory, &still);
        let away = memory.put_off.get(UNIT);
        assert_eq!(away, Some(&PutOff::Told), "forgotten while away");
        memory.unanswered.remove(&unit(800));
        forget(&mut memory, &still);
        let back = memory.put_off.get(UNIT);
        assert_eq!(back, None, "kept with one unit alone unanswered");
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(40.0));
        forget(&mut memory, &still);
        let owed = memory.put_off.get(UNIT);
        assert_eq!(owed, Some(&PutOff::Owed(40.0)), "an owed ask forgotten");
        let mut longest = silences(2, &[UNIT]);
        let asked = turn_for(&mut memory, UNIT, &mut longest, &at(70.0));
        assert_eq!(asked, Turn::Owed, "an owed ask not asked");
        forget(&mut memory, &still);
        let fresh = turn_for(&mut memory, UNIT, &mut silences(2, &[]), &at(100.0));
        let named = Some((unit(700), unit(800)));
        assert_eq!(fresh, Turn::PutOff { named }, "untold once answered again");
    }

    /// Why each stand-in stops a case asking it whether a unit is frozen,
    /// since a thaw asks only whether one may be. Answered with an error
    /// instead, the narrower question read as one more silence, and the
    /// case of a thaw that times out passed asking it.
    const NOT_ASKED: &str = "not asked whether frozen, only whether it may be";

    /// A service manager that thaws the writer 900 and never answers for
    /// any other.
    pub(in crate::daemon) struct HalfAway;

    impl crate::freeze::Freeze for HalfAway {
        fn freeze(&mut self, _: &str, _: &[u32], _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn freeze_in_place(&mut self, _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn thaw(&mut self, unit: &str) -> Result<(), String> {
            if unit == UNIT {
                return Ok(());
            }
            Err("Connection reset by peer".to_owned())
        }

        fn frozen(&mut self, _: &str) -> Result<bool, String> {
            panic!("{NOT_ASKED}")
        }

        fn may_be_frozen(&mut self, _: &str) -> Result<bool, String> {
            Err("Connection reset by peer".to_owned())
        }

        fn ours(&mut self) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
    }

    /// A service manager that refuses every thaw, and says each writer is
    /// frozen unless it's `away`.
    pub(in crate::daemon) struct Refusing {
        pub(in crate::daemon) away: bool,
    }

    impl crate::freeze::Freeze for Refusing {
        fn freeze(&mut self, _: &str, _: &[u32], _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn freeze_in_place(&mut self, _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn thaw(&mut self, _: &str) -> Result<(), String> {
            Err("Unit busy".to_owned())
        }

        fn frozen(&mut self, _: &str) -> Result<bool, String> {
            panic!("{NOT_ASKED}")
        }

        fn may_be_frozen(&mut self, _: &str) -> Result<bool, String> {
            if self.away {
                return Err("Connection reset by peer".to_owned());
            }
            Ok(true)
        }

        fn ours(&mut self) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
    }

    /// A service manager whose every thaw fails, by its own reply when it
    /// `replies` and else by running out its patience, which answers
    /// after for each writer but those `silent`, saying it's frozen; and,
    /// as a session does, whether its last call failed by a reply.
    struct Slow {
        replies: bool,
        silent: &'static [u32],
        replied: bool,
    }

    impl Slow {
        fn new(replies: bool, silent: &'static [u32]) -> Self {
            Self {
                replies,
                silent,
                replied: false,
            }
        }
    }

    impl crate::freeze::Freeze for Slow {
        fn freeze(&mut self, _: &str, _: &[u32], _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn freeze_in_place(&mut self, _: &str) -> Result<(), String> {
            Err("not asked to freeze".to_owned())
        }

        fn thaw(&mut self, _: &str) -> Result<(), String> {
            self.replied = self.replies;
            let why = if self.replies {
                "Unit busy"
            } else {
                "Timeout was reached"
            };
            Err(why.to_owned())
        }

        fn replied(&self) -> bool {
            self.replied
        }

        fn frozen(&mut self, _: &str) -> Result<bool, String> {
            panic!("{NOT_ASKED}")
        }

        fn may_be_frozen(&mut self, scope: &str) -> Result<bool, String> {
            // An answer, or a connection lost, is no reply refused.
            self.replied = false;
            if self.silent.iter().any(|&pid| unit(pid) == scope) {
                return Err("Connection reset by peer".to_owned());
            }
            Ok(true)
        }

        fn ours(&mut self) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
    }

    /// A thaw by `freeze` of `memory`'s writers, at `seconds`, each disk
    /// with room, and a journal that refuses its lines, which a thaw tells
    /// of and goes on past.
    fn thawed(freeze: &mut dyn crate::freeze::Freeze, memory: &mut Memory, seconds: f64) {
        let mut journal = Journal::new(Path::new("/nonexistent/disk-guard/journal"), 0);
        let watched: BTreeMap<u64, Watched> = BTreeMap::new();
        let tick = at(seconds);
        let running = running(Path::new("/nonexistent/proc"));
        thaw(freeze, (&running, &watched), memory, &mut journal, &tick);
    }

    #[test]
    fn a_writer_let_go_takes_its_put_off_with_it() {
        // Its unit is named by its pid, so a later writer of the same pid
        // would be put off untold, and the record would grow for good.
        let mut memory = Memory {
            frozen: vec![writer(900), writer(1000), writer(1100)],
            ..Memory::default()
        };
        memory.put_off.insert(UNIT.to_owned(), PutOff::Told);
        thawed(&mut HalfAway, &mut memory, 3600.0);
        let units: Vec<&String> = memory.frozen.iter().map(|writer| &writer.unit).collect();
        let others = [unit(1000), unit(1100)];
        assert_eq!(units, others.each_ref(), "not thawed as asked");
        let away = memory.unanswered.len();
        assert_eq!(away, 2, "the manager answered for the others");
        assert_eq!(memory.put_off.get(UNIT), None, "kept once let go");
    }

    #[test]
    fn a_writer_put_off_as_the_manager_goes_away_again_is_told_of_afresh() {
        // Told of once for as long as it stays frozen, a writer put off in
        // a second outage would go unnamed.
        let mut memory = Memory {
            frozen: Vec::from([700, 800, 900].map(writer)),
            ..Memory::default()
        };
        let mut manager = Refusing { away: true };
        thawed(&mut manager, &mut memory, 100.0);
        let first = memory.put_off.get(UNIT);
        assert_eq!(first, Some(&PutOff::Owed(70.0)), "not put off");
        thawed(&mut manager, &mut memory, 130.0);
        let asked = memory.put_off.get(UNIT);
        assert_eq!(asked, Some(&PutOff::Told), "forgotten while away");
        manager.away = false;
        thawed(&mut manager, &mut memory, 160.0);
        assert!(memory.put_off.is_empty(), "kept once the manager answered");
        manager.away = true;
        thawed(&mut manager, &mut memory, 220.0);
        let again = memory.put_off.get(UNIT);
        assert_eq!(again, Some(&PutOff::Owed(190.0)), "not put off again");
    }

    #[test]
    fn an_owed_thaw_that_times_out_spends_a_wait_as_a_silence_does() {
        // A thaw that fails short of a reply on the bus may have waited
        // out its patience though its question is answered after, so
        // counted as answered, every owed writer would be asked past the
        // first two silences, each waiting it out.
        let memory = four_owed_thawed(false);
        let told = Some(&PutOff::Told);
        assert_eq!(memory.put_off.get(UNIT), told, "an owed longest not asked");
        let next = memory.put_off.get(&unit(1000));
        assert_eq!(next, told, "the other owed longest not asked");
        let owed = Some(&PutOff::Owed(10.0));
        let third = memory.put_off.get(&unit(1100));
        assert_eq!(third, owed, "asked past two thaws timed out");
        let fourth = memory.put_off.get(&unit(1200));
        assert_eq!(fourth, owed, "asked past two thaws timed out");
    }

    #[test]
    fn an_owed_thaw_the_manager_refuses_spends_no_wait() {
        // A refusal is a reply, as for a unit the manager no longer has,
        // which comes within the patience; counted as a wait, two such
        // would put off every other owed writer though neither waited it
        // out.
        let memory = four_owed_thawed(true);
        let told = Some(&PutOff::Told);
        let third = memory.put_off.get(&unit(1100));
        assert_eq!(third, told, "put off behind two refusals");
        let fourth = memory.put_off.get(&unit(1200));
        assert_eq!(fourth, told, "put off behind two refusals");
    }

    /// Six writers, of whom 900 to 1200 are owed since 10 s, thawed with
    /// room at 100 s by a manager whose every thaw fails, by its reply
    /// when it `replies`, and which never answers for 700 and 800.
    fn four_owed_thawed(replies: bool) -> Memory {
        let mut memory = Memory {
            frozen: Vec::from([700, 800, 900, 1000, 1100, 1200].map(writer)),
            ..Memory::default()
        };
        for pid in [900, 1000, 1100, 1200] {
            memory.put_off.insert(unit(pid), PutOff::Owed(10.0));
        }
        let silent = &[700, 800];
        thawed(&mut Slow::new(replies, silent), &mut memory, 100.0);
        memory
    }

    #[test]
    fn an_owed_writer_paced_holds_no_wait_from_the_rest() {
        // One of the two owed longest that isn't asked this step, as its
        // thaw was refused again within the minute, costs it no wait, so
        // held for it, the step would put off a writer it could ask. A
        // writer is owed and due within its refusal's minute only when
        // the disk lost its room at the step it was put off and found it
        // again within half a minute, as this memory stands for.
        let mut memory = Memory {
            frozen: Vec::from([700, 800, 900, 1000, 1100].map(writer)),
            ..Memory::default()
        };
        let owed = [(900, 10.0), (1000, 20.0), (1100, 30.0)];
        for (pid, since) in owed {
            memory.put_off.insert(unit(pid), PutOff::Owed(since));
        }
        memory.thaws_refused.insert(unit(900), (90.0, 2));
        thawed(&mut Slow::new(false, &[700, 800, 1000]), &mut memory, 100.0);
        let paced = memory.put_off.get(UNIT);
        assert_eq!(paced, Some(&PutOff::Owed(10.0)), "asked within its minute");
        let last = memory.put_off.get(&unit(1100));
        assert_eq!(last, Some(&PutOff::Told), "put off behind a writer passed");
    }
}
