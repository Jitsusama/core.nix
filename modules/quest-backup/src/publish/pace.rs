//! The pace a machine's pushes keep, so no minute of them carries more
//! than Joel's home line is asked to give (chain's `Pace`).

use std::collections::VecDeque;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::chain::Pace;
use crate::repository::Repository;

/// The file, in the repository's own folder, of what went up within the
/// pace's span: a line a push, the millisecond it ended and its weight,
/// and `going` in place of the millisecond for one still going up.
pub(super) const PACED: &str = "paced";

/// What a kept line opens with for a push that hasn't ended.
const GOING: &str = "going";

/// What tells a pace the time and waits for it: the machine's clocks, or
/// ones a test moves by hand.
pub(super) trait Clock {
    /// The calendar's time, which dates what is kept for the next run.
    fn now(&self) -> SystemTime;
    /// How long the machine has been awake since a moment of the clock's
    /// own, which setting the calendar doesn't move.
    fn awake(&self) -> Duration;
    fn sleep(&self, wait: Duration);
}

/// The machine's own clocks.
pub(super) struct Machine {
    began: Instant,
}

impl Clock for Machine {
    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn awake(&self) -> Duration {
        self.began.elapsed()
    }

    fn sleep(&self, wait: Duration) {
        std::thread::sleep(wait);
    }
}

/// A push this pace counts.
#[derive(Debug)]
struct Sent {
    /// When it ended, on the run's own line of time (`Paced::at`).
    at: Duration,
    /// When it ended by the calendar, as the next run reads it.
    ended: SystemTime,
    weight: u64,
}

/// What this machine has pushed and when each push ended, by which the
/// next one waits its turn.
///
/// Pushes go one at a time, and a push's bytes leave between its start and
/// its end. So a push begins only once it and every push that ended within
/// the pace's span before it weigh no more than the pace allows. Any span
/// of that length then carries no more: the pushes that touch it all ended
/// within the span before the last of them began. A push heavier than the
/// pace on its own goes once every push before it is a span old, since
/// nothing lighter could go in its place.
///
/// What went up is kept beside the backup's history as well, so a run
/// that begins within the span of another's pushes, as one asked for by
/// hand behind the hour's does, waits for them as the other would have.
/// A push is kept as going before it starts, so a run stopped in the
/// middle of one leaves it for the next, which counts it as ended when
/// its own first push asks. One run at a time has the repository (the
/// lock every run takes in `cli`), so the file is read once, at a run's
/// first push, and written whole.
///
/// A run's own pushes age by the time the machine was awake, which
/// setting the calendar can't move: a machine that slept in the middle
/// of a run wakes to wait a span at most that it needn't have. Only what
/// the run before left is aged by the calendar, once, as it is read. A
/// push dated ahead of the clock counts as ended at the reading, so a
/// clock set back holds a run no longer than a span. A clock set ahead
/// between two runs can't be told from the time passing, and is the one
/// way a minute can carry both runs' pushes.
///
/// The file is kept as it can be, and read strictly: one that can't be
/// written fails no push, and one that is there and can't be read, or
/// holds a line that says no push, counts as a whole pace sent this
/// moment, which costs a run one span's wait.
///
/// A push that failed counts as one that landed, since how much of it left
/// before it failed isn't known. What a push weighs is its bundles, as a
/// run's line says it: git's framing around them is not counted, and is
/// small beside a bundle. The push that takes a landing branch away
/// carries nothing and isn't counted either.
pub(super) struct Paced<C: Clock = Machine> {
    pace: Pace,
    clock: C,
    /// Where pushes are kept, and whether what the run before left there
    /// is still to be read.
    kept: Option<(PathBuf, bool)>,
    /// The pushes that may still be within the span.
    ended: VecDeque<Sent>,
    waited: Duration,
}

impl Paced {
    /// The pace of a run on this repository, carrying on from what the
    /// runs before it sent.
    pub(super) fn of(repository: &Repository, pace: Pace) -> Paced {
        let clock = Machine {
            began: Instant::now(),
        };
        Paced::kept_in(repository.git_dir().join(PACED), pace, clock)
    }
}

impl<C: Clock> Paced<C> {
    /// A pace that carries on from what this file says went up, and keeps
    /// what goes up there.
    fn kept_in(file: PathBuf, pace: Pace, clock: C) -> Paced<C> {
        Paced {
            pace,
            clock,
            kept: Some((file, true)),
            ended: VecDeque::new(),
            waited: Duration::ZERO,
        }
    }

    /// Wait until the pace allows a push of this weight, and give its turn.
    /// Whatever a caller does between taking the turn and pushing, as
    /// asking whether Joel is at the machine, it does after the wait, so
    /// its answer is not as old as the wait was long. A turn not taken
    /// counts nothing.
    #[must_use = "a turn waits for a push to take it"]
    pub(super) fn turn(&mut self, weight: u64) -> Turn<'_, C> {
        let at = self.at();
        self.carry_on(at);
        let wait = self.wait(at, weight);
        if !wait.is_zero() {
            self.clock.sleep(wait);
            self.waited += wait;
        }
        Turn {
            paced: self,
            weight,
        }
    }

    /// Push something of this weight once the pace allows it.
    pub(super) fn push<T>(&mut self, weight: u64, push: impl FnOnce() -> T) -> T {
        self.turn(weight).push(push)
    }

    /// How long this run's pushes have waited for their pace.
    pub(super) fn waited(&self) -> Duration {
        self.waited
    }

    /// This moment on the run's own line of time: how long the machine
    /// has been awake, begun a span in, so a push the run before left
    /// has a place on it.
    fn at(&self) -> Duration {
        self.clock.awake() + self.pace.within
    }

    /// Take up what the run before left, once, as ended this moment or
    /// as long ago as the calendar says.
    fn carry_on(&mut self, at: Duration) {
        let Some((file, unread)) = &mut self.kept else {
            return;
        };
        if !*unread {
            return;
        }
        *unread = false;
        let now = self.clock.now();
        // A file never written holds no push; one that can't be read is
        // None, which the line below takes as a whole pace just sent.
        let left = match fs::read_to_string(file) {
            Ok(kept) => pushes(&kept),
            Err(error) if error.kind() == ErrorKind::NotFound => Some(Vec::new()),
            Err(_) => None,
        };
        // Unread, it counts as a whole pace sent this moment.
        let left = left.unwrap_or_else(|| vec![(None, self.pace.bytes)]);
        for (ended, weight) in left {
            let ended = ended.map_or(now, |ended| ended.min(now));
            let age = now.duration_since(ended).unwrap_or_default();
            if age < self.pace.within {
                self.ended.push_back(Sent {
                    at: at.saturating_sub(age),
                    ended,
                    weight,
                });
            }
        }
    }

    /// How long a push of this weight beginning at this moment would wait.
    fn wait(&self, at: Duration, weight: u64) -> Duration {
        // How long each push still within the span has left in it, the
        // soonest out first.
        let mut recent: Vec<(Duration, u64)> = self
            .ended
            .iter()
            .filter_map(|sent| {
                let age = at.saturating_sub(sent.at);
                let left = self.pace.within.checked_sub(age)?;
                (!left.is_zero()).then_some((left, sent.weight))
            })
            .collect();
        recent.sort_unstable_by_key(|(left, _)| *left);
        let mut carried: u128 = recent.iter().map(|(_, earlier)| u128::from(*earlier)).sum();
        let mut wait = Duration::ZERO;
        for (left, earlier) in recent {
            if carried + u128::from(weight) <= u128::from(self.pace.bytes) {
                break;
            }
            carried -= u128::from(earlier);
            wait = left;
        }
        wait
    }

    /// Count a push of this weight that ended this moment, and keep it.
    fn sent(&mut self, weight: u64) {
        let at = self.at();
        let within = self.pace.within;
        self.ended
            .retain(|sent| at.saturating_sub(sent.at) < within);
        self.ended.push_back(Sent {
            at,
            ended: self.clock.now(),
            weight,
        });
        self.keep(None);
    }

    /// Keep what went up, and what is going up now, for the next run.
    fn keep(&self, going: Option<u64>) {
        let Some((file, _)) = &self.kept else {
            return;
        };
        let going = going.map(|weight| format!("{GOING} {weight}\n"));
        let lines: String = self.ended.iter().filter_map(written).chain(going).collect();
        // Swapped in whole, so a run stopped as it writes leaves the file
        // as it was. Kept as it can be: see the type's own words.
        let new = file.with_extension("new");
        let _ = fs::write(&new, lines).and_then(|()| fs::rename(&new, file));
    }
}

/// A push's turn at the pace, taken by pushing.
pub(super) struct Turn<'a, C: Clock> {
    paced: &'a mut Paced<C>,
    weight: u64,
}

impl<C: Clock> Turn<'_, C> {
    /// Push, and count the push as sent when it ends, however it ends.
    pub(super) fn push<T>(self, push: impl FnOnce() -> T) -> T {
        self.paced.keep(Some(self.weight));
        let ended = push();
        self.paced.sent(self.weight);
        ended
    }
}

/// The pushes a kept file holds, each with when it ended, or None for
/// one still going; None for a file that holds anything else, a last
/// line cut short among it.
fn pushes(kept: &str) -> Option<Vec<(Option<SystemTime>, u64)>> {
    if !kept.is_empty() && !kept.ends_with('\n') {
        return None;
    }
    kept.split_terminator('\n').map(read).collect()
}

/// A kept line's push. None for a line that says no push.
fn read(line: &str) -> Option<(Option<SystemTime>, u64)> {
    let (ended, weight) = line.split_once(' ')?;
    let ended = if ended == GOING {
        None
    } else {
        Some(UNIX_EPOCH.checked_add(Duration::from_millis(number(ended)?))?)
    };
    Some((ended, number(weight)?))
}

/// A number written in digits and nothing else, as `written` writes one.
fn number(said: &str) -> Option<u64> {
    let digits = !said.is_empty() && said.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| said.parse().ok()).flatten()
}

/// A push as its kept line. None for one that ended before 1970 or too
/// late to count in milliseconds, which no clock this runs by says.
fn written(sent: &Sent) -> Option<String> {
    let ended = sent.ended.duration_since(UNIX_EPOCH).ok()?.as_millis();
    Some(format!("{} {}\n", u64::try_from(ended).ok()?, sent.weight))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;
    use crate::scratch::Scratch;

    const MINUTE: Duration = Duration::from_mins(1);

    fn seconds(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    /// Clocks a test moves by hand, which a wait moves on by itself.
    #[derive(Clone)]
    struct Hands {
        calendar: Rc<Cell<SystemTime>>,
        awake: Rc<Cell<Duration>>,
    }

    impl Hands {
        /// Clocks whose calendar reads a moment well past 1970.
        fn new() -> Hands {
            Hands {
                calendar: Rc::new(Cell::new(UNIX_EPOCH + seconds(1_000_000))),
                awake: Rc::new(Cell::new(Duration::ZERO)),
            }
        }

        /// Time passes, on both.
        fn pass(&self, time: Duration) {
            self.calendar.set(self.calendar.get() + time);
            self.awake.set(self.awake.get() + time);
        }

        /// The calendar is set back.
        fn back(&self, time: Duration) {
            self.calendar.set(self.calendar.get() - time);
        }

        /// The calendar is set ahead, or the machine sleeps: no clock
        /// tells the two apart.
        fn ahead(&self, time: Duration) {
            self.calendar.set(self.calendar.get() + time);
        }

        /// The calendar's time as a kept line dates a push.
        fn dated(&self) -> u128 {
            self.now().duration_since(UNIX_EPOCH).unwrap().as_millis()
        }
    }

    impl Clock for Hands {
        fn now(&self) -> SystemTime {
            self.calendar.get()
        }

        fn awake(&self) -> Duration {
            self.awake.get()
        }

        fn sleep(&self, wait: Duration) {
            self.pass(wait);
        }
    }

    /// A run held to 60 bytes in any minute that keeps nothing, and its
    /// clock.
    fn paced() -> (Paced<Hands>, Hands) {
        let clock = Hands::new();
        let paced = Paced {
            pace: sixty_a_minute(),
            clock: clock.clone(),
            kept: None,
            ended: VecDeque::new(),
            waited: Duration::ZERO,
        };
        (paced, clock)
    }

    fn sixty_a_minute() -> Pace {
        Pace {
            bytes: 60,
            within: MINUTE,
        }
    }

    /// Push something of this weight that takes this long.
    fn push(paced: &mut Paced<Hands>, clock: &Hands, weight: u64, takes: Duration) {
        paced.push(weight, || clock.pass(takes));
    }

    #[test]
    fn test_a_runs_first_push_waits_for_nothing() {
        let (mut paced, clock) = paced();

        push(&mut paced, &clock, 16, seconds(10));

        assert_eq!(paced.waited(), Duration::ZERO);
    }

    #[test]
    fn test_pushes_that_fit_the_minute_together_go_back_to_back() {
        let (mut paced, clock) = paced();

        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));

        assert_eq!(paced.waited(), Duration::ZERO);
    }

    #[test]
    fn test_a_push_the_minute_has_no_room_for_waits_until_the_oldest_is_a_minute_old() {
        let (mut paced, clock) = paced();
        let began = clock.now();
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));

        push(&mut paced, &clock, 16, seconds(10));

        // The first ended ten seconds in, so the fourth began at seventy.
        assert_eq!(paced.waited(), seconds(40));
        assert_eq!(clock.now(), began + seconds(80));
    }

    #[test]
    fn test_a_push_waits_past_as_many_of_the_oldest_as_it_needs_the_room_of() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(10));

        push(&mut paced, &clock, 40, seconds(10));

        // Room for 40 needs the first two gone: the second ended at twenty.
        assert_eq!(paced.waited(), seconds(50));
    }

    #[test]
    fn test_a_push_is_counted_from_when_it_ended_not_when_it_began() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 60, seconds(50));

        push(&mut paced, &clock, 60, seconds(50));

        // Counted from its start, the second would have waited only ten.
        assert_eq!(paced.waited(), MINUTE);
    }

    #[test]
    fn test_a_push_a_minute_after_the_last_waits_for_nothing() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 60, seconds(10));
        clock.pass(seconds(59));
        push(&mut paced, &clock, 60, seconds(10));
        assert_eq!(paced.waited(), seconds(1));
        clock.pass(MINUTE);

        push(&mut paced, &clock, 60, seconds(10));

        assert_eq!(paced.waited(), seconds(1));
    }

    #[test]
    fn test_a_push_heavier_than_the_pace_goes_once_every_push_before_it_is_a_minute_old() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 16, seconds(10));
        push(&mut paced, &clock, 16, seconds(15));
        clock.pass(seconds(5));

        push(&mut paced, &clock, 100, seconds(10));

        // The second ended at twenty-five, and it is thirty.
        assert_eq!(paced.waited(), seconds(55));
    }

    #[test]
    fn test_a_long_run_counts_only_its_last_minute() {
        let (mut paced, clock) = paced();

        for _ in 0..20 {
            push(&mut paced, &clock, 16, seconds(20));
        }

        // Three fit a minute, so every third push after them waits twenty
        // seconds for the push three before it to be a minute old: six of
        // the twenty.
        assert_eq!(paced.waited(), seconds(120));
        assert!(paced.ended.len() <= 4, "{:?}", paced.ended);
    }

    #[test]
    fn test_what_comes_between_a_turn_and_its_push_comes_after_the_wait() {
        let (mut paced, clock) = paced();
        let began = clock.now();
        push(&mut paced, &clock, 60, seconds(10));

        let turn = paced.turn(60);
        let asked = clock.now();
        turn.push(|| ());

        assert_eq!(asked, began + seconds(70));
    }

    #[test]
    fn test_a_turn_not_taken_counts_nothing() {
        let (mut paced, clock) = paced();

        drop(paced.turn(60));
        push(&mut paced, &clock, 60, seconds(10));

        assert_eq!(paced.waited(), Duration::ZERO);
    }

    #[test]
    fn test_a_calendar_set_back_mid_run_holds_a_push_no_longer_than_a_minute() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 60, seconds(10));
        clock.back(Duration::from_hours(1));

        push(&mut paced, &clock, 60, seconds(10));
        assert_eq!(paced.waited(), MINUTE);
        clock.pass(MINUTE);
        push(&mut paced, &clock, 60, seconds(10));

        assert_eq!(paced.waited(), MINUTE);
    }

    #[test]
    fn test_a_calendar_set_ahead_mid_run_makes_no_push_of_the_run_older() {
        let (mut paced, clock) = paced();
        push(&mut paced, &clock, 60, seconds(10));
        clock.ahead(Duration::from_hours(1));

        push(&mut paced, &clock, 60, seconds(10));

        assert_eq!(paced.waited(), MINUTE);
    }

    #[test]
    fn test_a_calendar_set_back_between_runs_holds_the_next_no_longer_than_a_minute() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 60, seconds(10));
        clock.back(Duration::from_hours(1));

        let mut second = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 16, seconds(10));

        assert_eq!(second.waited(), MINUTE);
    }

    #[test]
    fn test_a_push_dated_ahead_of_the_clock_is_kept_as_ended_when_it_was_read() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 60, seconds(10));
        clock.back(Duration::from_hours(1));
        // A run that reads it, and whose one push carries nothing, so it
        // waits for nothing and keeps what it read.
        let mut second = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 0, seconds(10));
        assert_eq!(second.waited(), Duration::ZERO);
        clock.pass(seconds(50));

        let mut third = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut third, &clock, 60, seconds(10));

        // A minute after the second read it, and not an hour ahead still.
        assert_eq!(third.waited(), Duration::ZERO);
    }

    #[test]
    fn test_a_run_stopped_in_the_middle_of_a_push_leaves_it_for_the_next_to_wait_out() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let stopped = folder.path().join("as-the-run-was-stopped");
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 16, seconds(10));
        first.push(40, || fs::copy(&file, &stopped).unwrap());
        clock.pass(seconds(30));

        let mut second = Paced::kept_in(stopped, sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 40, seconds(10));

        // The push it was stopped in counts as ended as the second asks:
        // by the one that ended before it, the wait would be thirty.
        assert_eq!(second.waited(), MINUTE);
    }

    #[test]
    fn test_a_push_that_ends_is_kept_as_ended_and_no_longer_as_going() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut paced = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());

        push(&mut paced, &clock, 16, seconds(10));

        let ended = clock.dated();
        assert_eq!(fs::read_to_string(&file).unwrap(), format!("{ended} 16\n"));
        let beside: Vec<_> = fs::read_dir(folder.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(beside, [PACED], "what it was written through is left");
    }

    #[test]
    fn test_a_run_begun_within_a_minute_of_anothers_pushes_waits_for_them() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 60, seconds(10));
        clock.pass(seconds(20));

        let mut second = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 16, seconds(10));

        assert_eq!(first.waited(), Duration::ZERO);
        assert_eq!(second.waited(), seconds(40));
    }

    #[test]
    fn test_a_run_begun_a_minute_after_anothers_pushes_waits_for_nothing() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 60, seconds(10));
        clock.pass(MINUTE);

        let mut second = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 60, seconds(10));

        assert_eq!(second.waited(), Duration::ZERO);
    }

    #[test]
    fn test_a_run_keeps_every_push_of_its_last_minute_for_the_next() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut first = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut first, &clock, 16, seconds(10));
        push(&mut first, &clock, 16, seconds(10));
        push(&mut first, &clock, 16, seconds(10));

        let mut second = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut second, &clock, 40, seconds(10));

        // As the one run's fourth push would have: until the second is
        // a minute old.
        assert_eq!(second.waited(), seconds(50));
    }

    #[test]
    fn test_what_is_kept_is_swapped_in_whole_and_never_written_over() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        let clock = Hands::new();
        let mut paced = Paced::kept_in(file.clone(), sixty_a_minute(), clock.clone());
        push(&mut paced, &clock, 16, seconds(10));
        let before = fs::read_to_string(&file).unwrap();
        // The file as it stands under another name, as whatever is
        // reading it holds it: written over, it would change there too.
        let held = folder.path().join("held");
        fs::hard_link(&file, &held).unwrap();

        push(&mut paced, &clock, 16, seconds(10));

        assert_eq!(fs::read_to_string(&held).unwrap(), before);
        assert_ne!(fs::read_to_string(&file).unwrap(), before);
    }

    /// How long a push of one byte waits behind this kept file, at a
    /// pace of 60 a minute.
    fn waits_behind(kept: &str, clock: &Hands) -> Duration {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        fs::write(&file, kept).unwrap();
        let mut paced = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut paced, clock, 1, seconds(10));
        paced.waited()
    }

    #[test]
    fn test_a_kept_file_with_a_line_that_says_no_push_counts_as_a_whole_pace_just_sent() {
        let clock = Hands::new();
        let now = clock.dated();
        // Each beside a push that ended this moment and leaves room, so
        // the wait is the line's doing.
        let good = format!("{now} 1\n");
        assert_eq!(waits_behind(&good, &clock), Duration::ZERO);

        for junk in [
            "not a push\n".to_owned(),
            format!("{now}\n"),
            format!("{now} \n"),
            " 1\n".to_owned(),
            format!("-{now} 1\n"),
            format!("+{now} 1\n"),
            "1e3 1\n".to_owned(),
            format!("{now} 1 more\n"),
            format!("{now}  1\n"),
            format!("{now} 1.5\n"),
            format!("{now} 18446744073709551616\n"),
            "going\n".to_owned(),
            "going some\n".to_owned(),
            "\n".to_owned(),
            // A last line cut short reads as a lighter push.
            format!("{now} 1"),
        ] {
            let kept = format!("{good}{junk}");
            assert_eq!(waits_behind(&kept, &clock), MINUTE, "{kept:?}");
        }
    }

    #[test]
    fn test_a_kept_file_that_is_there_and_cannot_be_read_counts_as_a_whole_pace_just_sent() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join(PACED);
        fs::create_dir(&file).unwrap();
        let clock = Hands::new();

        let mut paced = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut paced, &clock, 1, seconds(10));

        assert_eq!(paced.waited(), MINUTE);
    }

    #[test]
    fn test_an_empty_kept_file_counts_nothing() {
        let clock = Hands::new();

        assert_eq!(waits_behind("", &clock), Duration::ZERO);
    }

    #[test]
    fn test_kept_weights_past_any_sum_hold_a_push_a_minute_and_no_longer() {
        let clock = Hands::new();
        let now = clock.dated();
        let most = u64::MAX;

        let kept = format!("{now} {most}\n{now} {most}\ngoing {most}\n");

        assert_eq!(waits_behind(&kept, &clock), MINUTE);
    }

    #[test]
    fn test_no_kept_file_counts_nothing_and_one_that_cannot_be_written_fails_no_push() {
        let folder = Scratch::new().unwrap();
        let file = folder.path().join("no-such-folder").join(PACED);
        let clock = Hands::new();

        let mut paced = Paced::kept_in(file, sixty_a_minute(), clock.clone());
        push(&mut paced, &clock, 60, seconds(10));
        push(&mut paced, &clock, 60, seconds(10));

        assert_eq!(paced.waited(), MINUTE);
    }
}
