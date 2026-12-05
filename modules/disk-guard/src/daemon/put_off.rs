//! Putting off a frozen writer's ask while the service manager is away:
//! two asks gone unanswered in a step speak for the manager, so the
//! writers after them aren't each made to wait it out, yet none is put
//! off for good, and a step waits out no more than four asks.

use super::runaways::REFREEZE_AFTER;
use crate::clock::Tick;
use crate::state::{Memory, PutOff};
use crate::writers::Frozen;

/// What a frozen writer's turn in a step comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// Asked, as nothing puts it off.
    Asked,
    /// Asked though two asks before it went unanswered, as it was put off
    /// at its last turn.
    Owed,
    /// Put off, and said in the log if `told`.
    PutOff { told: bool },
}

/// The asks of a step gone unanswered: the units they were of, in order,
/// and how many of them were owed.
#[derive(Debug, Default)]
pub(super) struct Silences {
    units: Vec<String>,
    owed: usize,
}

impl Silences {
    /// Notes that the ask of `unit`, at `turn`, went unanswered.
    pub(super) fn missed(&mut self, unit: &str, turn: Turn) {
        self.units.push(unit.to_owned());
        if turn == Turn::Owed {
            self.owed += 1;
        }
    }
}

/// When `unit` was put off, half a minute early, while its ask is still
/// owed: it's asked half a minute on, apart from the two that put it off.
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
/// A writer put off at its last turn is owed an ask whatever else went
/// unanswered, so no count of units that never answer, nor a step come
/// late, holds it for good. Once two owed asks in the step go unanswered
/// too, the rest owed are put off half a minute again, so a step waits out
/// four asks at most however many writers are frozen; the two are asked
/// again only a minute on, so the owed drain two at each turn.
///
/// A writer is told of the first time it's put off while the manager is
/// away, by the two whose silence put it off.
pub(super) fn turn_for(memory: &mut Memory, unit: &str, silences: &Silences, tick: &Tick) -> Turn {
    let last = memory.put_off.get(unit).copied();
    let owed = matches!(last, Some(PutOff::Owed(_)));
    if silences.units.len() < 2 || (owed && silences.owed < 2) {
        if !owed {
            return Turn::Asked;
        }
        memory.put_off.insert(unit.to_owned(), PutOff::Told);
        return Turn::Owed;
    }
    let at = tick.monotonic - REFREEZE_AFTER / 2.0;
    memory.put_off.insert(unit.to_owned(), PutOff::Owed(at));
    let told = last.is_none();
    if told {
        let (first, second) = (&silences.units[0], &silences.units[1]);
        say!(
            "disk-guard: {unit} is put off, as {first} and {second} went unanswered; \
             asked half a minute on"
        );
    }
    Turn::PutOff { told }
}

/// Forgets the put-off of each writer let go, as its unit is named by its
/// pid and may be another writer's next; and, once no frozen writer's ask
/// is left unanswered, each writer told of, as the manager answers again,
/// so one put off when it next goes away is told of afresh. One frozen
/// and still owed its ask is kept, answered or not, as it's asked at its
/// next turn.
pub(super) fn forget(memory: &mut Memory, still: &[Frozen]) {
    let away = !memory.unanswered.is_empty();
    let frozen = |unit: &String| still.iter().any(|writer| &writer.unit == unit);
    let kept = |unit: &String, state: &mut PutOff| {
        frozen(unit) && (away || matches!(state, PutOff::Owed(_)))
    };
    memory.put_off.retain(kept);
}

#[cfg(test)]
mod tests {
    use super::super::Watched;
    use super::super::runaways::thaw;
    use super::{Silences, Turn, forget, turn_for};
    use crate::clock::Tick;
    use crate::journal::Journal;
    use crate::state::{Memory, PutOff};
    use crate::writers::Frozen;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    const UNIT: &str = "disk-guard-freeze-900.scope";

    fn at(monotonic: f64) -> Tick {
        Tick {
            wall: 0.0,
            monotonic,
            suspended: 0.0,
            boot: String::new(),
        }
    }

    /// The asks of a step gone unanswered: `count` of two units', `owed`
    /// of them owed.
    fn silences(count: usize, owed: usize) -> Silences {
        let units = ["disk-guard-freeze-700.scope", "disk-guard-freeze-800.scope"];
        let units = units[..count].iter().copied().map(str::to_owned).collect();
        Silences { units, owed }
    }

    fn writer(pid: u32) -> Frozen {
        Frozen {
            unit: format!("disk-guard-freeze-{pid}.scope"),
            pid,
            start: 1,
            name: "writer".to_owned(),
            path: PathBuf::from("/home"),
            at: 0.0,
        }
    }

    #[test]
    fn a_writer_put_off_is_owed_its_next_turn_and_told_of_once_while_the_manager_is_away() {
        // Put off at every turn, it would stay frozen for good behind any
        // four units that never answer; told of at each, it would fill
        // the log for as long as the manager stays away.
        let mut memory = Memory::default();
        let mut turn = |count, owed, seconds| {
            turn_for(&mut memory, UNIT, &silences(count, owed), &at(seconds))
        };
        assert_eq!(turn(1, 0, 40.0), Turn::Asked, "put off after one silence");
        let first = Turn::PutOff { told: true };
        assert_eq!(turn(2, 0, 40.0), first, "not put off, or untold");
        assert_eq!(turn(2, 0, 70.0), Turn::Owed, "put off at its next turn");
        let again = Turn::PutOff { told: false };
        assert_eq!(turn(2, 0, 100.0), again, "told of again");
        let next = memory.put_off[UNIT];
        assert_eq!(next, PutOff::Owed(70.0), "not asked half a minute on");
    }

    #[test]
    fn a_writer_owed_an_ask_is_put_off_again_once_two_owed_go_unanswered() {
        // Every writer put off in a step is owed its ask at the same later
        // step; asked all at once, a manager that's away would hold that
        // step for each of them.
        let mut memory = Memory::default();
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(10.0));
        let capped = turn_for(&mut memory, UNIT, &silences(2, 2), &at(70.0));
        let untold = Turn::PutOff { told: false };
        assert_eq!(capped, untold, "asked past two owed asks unanswered");
        let restamped = memory.put_off[UNIT];
        assert_eq!(restamped, PutOff::Owed(40.0), "not owed half a minute on");
        let next = turn_for(&mut memory, UNIT, &silences(2, 1), &at(100.0));
        assert_eq!(next, Turn::Owed, "put off past one owed ask unanswered");
    }

    #[test]
    fn a_writer_told_of_is_told_of_again_once_the_manager_answers_again() {
        let mut memory = Memory::default();
        let still = [writer(900)];
        memory.put_off.insert(UNIT.to_owned(), PutOff::Told);
        let silent = "disk-guard-freeze-700.scope".to_owned();
        memory.unanswered.insert(silent, (40.0, "gone".to_owned()));
        forget(&mut memory, &still);
        let away = memory.put_off.get(UNIT);
        assert_eq!(away, Some(&PutOff::Told), "forgotten while away");
        memory.unanswered.clear();
        forget(&mut memory, &still);
        let back = memory.put_off.get(UNIT);
        assert_eq!(back, None, "told of once answered again");
        memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(40.0));
        forget(&mut memory, &still);
        let owed = memory.put_off.get(UNIT);
        assert_eq!(owed, Some(&PutOff::Owed(40.0)), "an owed ask forgotten");
        let asked = turn_for(&mut memory, UNIT, &silences(2, 0), &at(70.0));
        assert_eq!(asked, Turn::Owed, "an owed ask not asked");
        memory.put_off.clear();
        let fresh = turn_for(&mut memory, UNIT, &silences(2, 0), &at(100.0));
        let told = Turn::PutOff { told: true };
        assert_eq!(fresh, told, "untold once answered again");
    }

    /// A service manager that thaws the writer 900 and never answers for
    /// the writer 1000.
    struct HalfAway;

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
            Err("Connection reset by peer".to_owned())
        }

        fn ours(&mut self) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn a_writer_let_go_takes_its_put_off_with_it() {
        // Its unit is named by its pid, so a later writer of the same pid
        // would be put off untold, and the record would grow for good.
        let mut memory = Memory {
            frozen: vec![writer(900), writer(1000)],
            ..Memory::default()
        };
        memory.put_off.insert(UNIT.to_owned(), PutOff::Told);
        // A journal that refuses its lines, which a thaw tells of and goes
        // on past.
        let mut journal = Journal::new(Path::new("/nonexistent/disk-guard/journal"), 0);
        let watched: BTreeMap<u64, Watched> = BTreeMap::new();
        let tick = at(3600.0);
        thaw(&mut HalfAway, &watched, &mut memory, &mut journal, &tick);
        let units: Vec<&String> = memory.frozen.iter().map(|writer| &writer.unit).collect();
        let other = ["disk-guard-freeze-1000.scope"];
        assert_eq!(units, other, "not thawed as asked");
        let away = !memory.unanswered.is_empty();
        assert!(away, "the manager answered for the other");
        assert_eq!(memory.put_off.get(UNIT), None, "kept once let go");
    }
}
