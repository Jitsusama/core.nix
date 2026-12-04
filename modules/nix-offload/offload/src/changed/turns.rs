//! Turns at sending a `there --changed` run to a builder: so many from
//! this machine at once, and fewer to any one builder, the rest waiting
//! here for one. A machine that builds for itself takes its runs' turns
//! here too ([`here`]), as a builder would have, and turns away the run
//! past them rather than have it wait, unless the run asks to wait, as
//! the merge train's does, which nobody can take elsewhere: it waits
//! first in line, says who holds the turns, and gives up in the end.
//!
//! On 14 November, from 20:00, sessions started runs faster than the lent
//! builders ran them: 24 at once at most, against 9 to 17 earlier in the
//! day. No more finished in the hour, about 52 either way, so each run
//! only took longer, a median of 1,016 s against 470 to 700, and timing
//! subtests broke under the load. Nothing waited for a lent builder, so
//! the queue read empty and the overload showed only as load.

use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// How many runs go from this machine to builders at once.
pub const AT_ONCE: u32 = 8;

/// How many of them go to any one builder.
pub const EACH: u32 = 4;

/// A turn: had, held while its files are, or not had because `host` was
/// full and the run may go to another builder instead.
#[derive(Debug)]
pub enum Turn {
    Had(Vec<fs::File>),
    Full,
}

/// A turn at sending a run to `host`, its files under `turns`: one of
/// [`AT_ONCE`] for this machine where the run is `counted`, as one to a
/// lent builder is, then one of [`EACH`] for `host`. Each is waited for
/// unless the run `moves`, when either being full gives [`Turn::Full`]
/// at once, so it goes to the next builder, a warm VM builder among them,
/// which keeps its own four and isn't counted. The machine's turn is
/// taken first and the builder's only while it's held, so no two runs
/// each wait on the other's. A turn whose file can't be used is said and
/// left out, as the uplink's are, so the run waits on the rest; one that
/// can't be had at all, its folder unwritable or none of its files usable,
/// is said, and the run goes on without it, keeping whichever of the two
/// can be had, so neither limit lifts the other.
pub fn sending(turns: &Path, host: &str, moves: bool, counted: bool) -> Turn {
    taken(turns, host, moves, counted).unwrap_or_else(|error| {
        eprintln!("nix-offload: couldn't wait for a turn at sending this: {error}");
        Turn::Had(Vec::new())
    })
}

/// What the turns of runs on a machine that builds for itself are named
/// by: no builder's, each of which is named `changed-` and its host.
const HERE: &str = "changed_here";

/// What the marks of runs waiting for one of those turns are named by.
const WAITING: &str = "changed_here-waits";

/// What a run here is given: its turn, held while its files are, none of
/// them where it couldn't be had and the run goes on without; or why it
/// isn't run here, for its asker to take it to a machine with room.
#[derive(Debug)]
pub enum Here {
    Had(Vec<fs::File>),
    Away(String),
}

/// How a run that waits for a turn here waits: no longer than `longest`,
/// saying who holds the turns every `says`.
#[derive(Clone, Copy, Debug)]
pub struct Waits {
    pub longest: Duration,
    pub says: Duration,
}

impl Waits {
    /// An hour, said each minute. A gate here took 33 minutes at most
    /// beside three more, and any one of the four ending frees a turn, so
    /// an hour with none let go is four runs that hang, which the asker
    /// should hear of rather than wait out. `seconds`, a knob's, is the
    /// longest instead.
    pub fn within(seconds: Option<u64>) -> Self {
        Self {
            longest: Duration::from_secs(seconds.unwrap_or(3600)),
            says: Duration::from_secs(60),
        }
    }
}

/// A turn at running a run here, on a machine that builds for itself,
/// its files under `turns`: one of [`EACH`], as a lent builder takes of
/// one machine's. Until 4 December it took none, so as many evaluated
/// at once as were asked: a gate that took nine minutes alone took 14
/// to 33 beside three more. A session's isn't waited for: with all held
/// it's [`Here::Away`] at once, for its asker to take the run to a
/// machine with room, since a gate queued behind four is a queue, and
/// the load is to be spread. One that `waits` does, as merge-net's
/// train, its run again and main's keeper ask: no session reads their
/// words to take the run elsewhere, so turned away, a candidate fell
/// after half an hour and a run again was written down as a gate that
/// failed. While it waits it holds a mark, and a session's run that
/// finds one is turned away though a turn is free, so the turn let go
/// is the waiting run's and not whichever looked first; it says who
/// holds the turns as it starts to wait and every [`Waits::says`]
/// after, and past [`Waits::longest`] it's turned away too, saying who
/// held them, so four runs that hang don't stall the train unheard. A
/// turn that can't be had for another reason is said, and the run goes
/// on without it.
pub fn here(turns: &Path, waits: Option<Waits>) -> Here {
    here_saying(turns, waits, &mut |line| eprintln!("nix-offload: {line}"))
}

/// [`here`], with `say` given each line it says.
fn here_saying(turns: &Path, waits: Option<Waits>, say: &mut dyn FnMut(&str)) -> Here {
    let had = fs::create_dir_all(turns).and_then(|()| match waits {
        None => moved(turns),
        Some(waits) => kept(turns, waits, say),
    });
    match had {
        Ok(Ok(turn)) => {
            holding(&turn);
            Here::Had(vec![turn])
        }
        Ok(Err(why)) => Here::Away(why),
        Err(error) => {
            say(&format!(
                "couldn't take a turn at running this here: {error}"
            ));
            Here::Had(Vec::new())
        }
    }
}

/// A session's turn here, or why it has none: a run waits for the next,
/// or all are held.
fn moved(turns: &Path) -> io::Result<Result<fs::File, String>> {
    if someone_waits(turns) {
        return Ok(Err(
            "a run kept to this machine waits for the next changed-checks turn here, so this \
             one isn't run here and doesn't wait"
                .to_owned(),
        ));
    }
    Ok(free(turns, HERE, EACH)?.0.ok_or_else(|| {
        format!(
            "this machine already runs {EACH} changed-checks runs of its own, so this one \
             isn't run here and doesn't wait"
        )
    }))
}

/// A waiting run's turn here, or why it gave up: none was let go within
/// [`Waits::longest`].
fn kept(
    turns: &Path,
    waits: Waits,
    say: &mut dyn FnMut(&str),
) -> io::Result<Result<fs::File, String>> {
    let (turn, unusable) = free(turns, HERE, EACH)?;
    if let Some(turn) = turn {
        return Ok(Ok(turn));
    }
    if !unusable.is_empty() {
        say(&format!(
            "not every turn named {HERE} can be used ({}), so this waits on the rest",
            unusable.join("; ")
        ));
    }
    say(&format!(
        "this machine already runs {EACH} changed-checks runs of its own, and this one is kept \
         to it, so this waits its turn"
    ));
    // Held until the turn is, so no session's run takes the one let go
    // between two looks of this one's; and from before the holders are
    // looked for, since that look holds each turn's file for an instant,
    // which a session's run would otherwise take for a turn held.
    let _mark = mark(turns);
    say(&format!("the turns are held by {}", holders(turns)));
    let (began, mut said) = (Instant::now(), Instant::now());
    loop {
        if let (Some(turn), _) = free(turns, HERE, EACH)? {
            return Ok(Ok(turn));
        }
        let waited = began.elapsed();
        if waited >= waits.longest {
            return Ok(Err(format!(
                "this run waited {} s for a changed-checks turn here and none was let go \
                 (held by {}), so it isn't run here",
                waited.as_secs(),
                holders(turns)
            )));
        }
        if said.elapsed() >= waits.says {
            said = Instant::now();
            say(&format!(
                "still waiting its turn after {} s; the turns are held by {}",
                waited.as_secs(),
                holders(turns)
            ));
        }
        // A run holds its turn for minutes, so half a second's lag in
        // taking a freed one costs nothing and keeps the wait cheap.
        thread::sleep(Duration::from_millis(500));
    }
}

/// Writes into `turn`, held, who holds it: this run's pid and the second
/// it took the turn, for a waiting run to say. Where it can't be written
/// the turn is held all the same, its holder unnamed.
fn holding(turn: &fs::File) {
    use std::os::unix::fs::FileExt;
    let from = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let words = format!(
        "pid {}, a changed-checks run here from {from}\n",
        std::process::id()
    );
    let _ = turn
        .set_len(0)
        .and_then(|()| turn.write_all_at(words.as_bytes(), 0));
}

/// Who holds the turns here, as each holder wrote it ([`holding`]): its
/// pid and how long it has held the turn. Only a turn held now is named,
/// since one let go keeps its last holder's words, and only by a holder
/// still running, as the uplink's turns are (`there::holders`).
fn holders(turns: &Path) -> String {
    use std::io::Read;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let named: Vec<String> = (1..=EACH)
        .filter_map(|turn| {
            let at = turns.join(format!("{HERE}-{turn}"));
            let mut file = crate::there::open_turn(&at, false).ok()?;
            if !matches!(file.try_lock_shared(), Err(fs::TryLockError::WouldBlock)) {
                return None;
            }
            let mut holder = String::new();
            file.read_to_string(&mut holder).ok()?;
            let holder = holder.trim();
            if !crate::there::still_running(holder) {
                return None;
            }
            let (who, from) = holder.split_once(", a changed-checks run here from ")?;
            let held = now.saturating_sub(from.parse().ok()?);
            Some(format!("{who} for {held} s"))
        })
        .collect();
    if named.is_empty() {
        "none of them named".to_owned()
    } else {
        named.join("; ")
    }
}

/// A waiting run's mark, held while its file is: one of [`EACH`], so a
/// fifth waiting at once waits unmarked behind those four, as does one
/// whose mark can't be made, which costs it only its place in line.
fn mark(turns: &Path) -> Option<fs::File> {
    free(turns, WAITING, EACH).ok()?.0
}

/// Whether a run waits for a turn here, by a mark one holds.
fn someone_waits(turns: &Path) -> bool {
    (1..=EACH).any(|mark| {
        let at = turns.join(format!("{WAITING}-{mark}"));
        crate::there::open_turn(&at, false)
            .is_ok_and(|file| matches!(file.try_lock_shared(), Err(fs::TryLockError::WouldBlock)))
    })
}

/// [`sending`]'s turn, or why it couldn't be had.
fn taken(turns: &Path, host: &str, moves: bool, counted: bool) -> io::Result<Turn> {
    fs::create_dir_all(turns)?;
    let mut held = Vec::new();
    let mut machines = None;
    if counted {
        let full = format!("{AT_ONCE} changed-checks runs already go out from this machine");
        match turn_of(turns, ("changed", AT_ONCE), moves, &full) {
            Ok(Some(turn)) => held.push(turn),
            Ok(None) => return Ok(Turn::Full),
            // The builder's turn is still taken, so its four still hold
            // where only the machine's eight can't.
            Err(error) => machines = Some(error),
        }
    }
    let name = format!("changed-{host}");
    let full = format!("{host} already runs {EACH} of this machine's changed-checks runs");
    let builders = match turn_of(turns, (&name, EACH), moves, &full) {
        Ok(Some(turn)) => {
            held.push(turn);
            None
        }
        Ok(None) => {
            if let Some(line) = unhad(host, counted, machines.as_ref(), None) {
                eprintln!("nix-offload: {line}");
            }
            return Ok(Turn::Full);
        }
        Err(error) => Some(error),
    };
    if let Some(line) = unhad(host, counted, machines.as_ref(), builders.as_ref()) {
        eprintln!("nix-offload: {line}");
    }
    Ok(Turn::Had(held))
}

/// What a run to `host`, `counted` among the machine's or not, says when
/// the machine's turns or the builder's can't be had, why each couldn't
/// given; said once, after both are known, so it never says one counts a
/// run that the next line says nothing counts. Nothing when both could.
fn unhad(
    host: &str,
    counted: bool,
    machines: Option<&io::Error>,
    builders: Option<&io::Error>,
) -> Option<String> {
    Some(match (machines, builders) {
        (None, None) => return None,
        (Some(machines), None) => format!(
            "this machine's turns can't be had ({machines}), so this run is counted only by \
             its builder's"
        ),
        (None, Some(builders)) if counted => format!(
            "{host}'s turns can't be had ({builders}), so this run holds only the machine's"
        ),
        (None, Some(builders)) => {
            format!("{host}'s turns can't be had ({builders}), so this run goes on without one")
        }
        (Some(machines), Some(builders)) => format!(
            "neither this machine's turns ({machines}) nor {host}'s ({builders}) can be had, \
             so this run goes on without one"
        ),
    })
}

/// One of the `count` turns named `name`, waited for while all are held,
/// saying so as `full` says it, unless the run `moves`, when none is
/// given; turns whose files can't be used are said once and left out.
fn turn_of(
    turns: &Path,
    (name, count): (&str, u32),
    moves: bool,
    full: &str,
) -> io::Result<Option<fs::File>> {
    let (turn, unusable) = free(turns, name, count)?;
    match turn {
        Some(turn) => Ok(Some(turn)),
        None if moves => Ok(None),
        None => {
            // Said only as it waits, as the uplink's are, so a run that
            // takes a free turn or moves on says nothing of a wait.
            if !unusable.is_empty() {
                eprintln!(
                    "nix-offload: not every turn named {name} can be used ({}), so this waits \
                     on the rest",
                    unusable.join("; ")
                );
            }
            eprintln!("nix-offload: {full}, so this waits its turn");
            waited(turns, name, count).map(Some)
        }
    }
}

/// One of `count` turns named `name` once one is free, looking again
/// every half second, so whichever waiter looks first after a run ends
/// takes its turn.
fn waited(turns: &Path, name: &str, count: u32) -> io::Result<fs::File> {
    loop {
        if let (Some(turn), _) = free(turns, name, count)? {
            return Ok(turn);
        }
        // A run holds its turn for minutes, so half a second's lag in
        // taking a freed one costs nothing and keeps the wait cheap.
        thread::sleep(Duration::from_millis(500));
    }
}

/// One of `count` turns named `name`, locked, if any is free, and why each
/// turn whose file couldn't be used couldn't: a turn is a file's lock, so
/// a run that dies gives its turn back with it. A turn's file is opened as
/// the uplink's are (`there::open_turn`), so none that's a link, a FIFO or
/// another file's second name is used. One bad file is left out rather
/// than ending the look, so the turns after it are still tried; only when
/// none can be used is it an error: ended at the first, one link among
/// them lifted the whole limit for every run while it stayed.
fn free(turns: &Path, name: &str, count: u32) -> io::Result<(Option<fs::File>, Vec<String>)> {
    let mut unusable = Vec::new();
    for turn in 1..=count {
        let at = turns.join(format!("{name}-{turn}"));
        let file = match crate::there::open_turn(&at, true) {
            Ok(file) => file,
            Err(why) => {
                unusable.push(why);
                continue;
            }
        };
        match file.try_lock() {
            Ok(()) => return Ok((Some(file), unusable)),
            Err(fs::TryLockError::WouldBlock) => {}
            Err(fs::TryLockError::Error(error)) => {
                unusable.push(format!("{}: {error}", at.display()));
            }
        }
    }
    if unusable.len() == count as usize {
        return Err(io::Error::other(unusable.join("; ")));
    }
    Ok((None, unusable))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::Duration;

    /// Starts `runs` runs at once, each to the host `host_of` gives it,
    /// holding its turn a while, and gives the most that held one at once,
    /// overall and to the busiest host, and how many ran.
    fn started(runs: usize, host_of: fn(usize) -> String) -> (u32, u32, usize) {
        let turns = tempfile::tempdir().unwrap();
        let running = Arc::new(AtomicU32::new(0));
        let most = Arc::new(AtomicU32::new(0));
        let per_host = Arc::new(std::sync::Mutex::new(std::collections::BTreeMap::<
            String,
            (u32, u32),
        >::new()));
        let ready = Arc::new(Barrier::new(runs));
        let handles: Vec<_> = (0..runs)
            .map(|run| {
                let turns = turns.path().to_owned();
                let (running, most, per_host, ready) = (
                    running.clone(),
                    most.clone(),
                    per_host.clone(),
                    ready.clone(),
                );
                thread::spawn(move || {
                    let host = host_of(run);
                    ready.wait();
                    let turn = sending(&turns, &host, false, true);
                    assert!(
                        matches!(turn, Turn::Had(_)),
                        "a run that waits had {turn:?}"
                    );
                    let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    {
                        let mut hosts = per_host.lock().unwrap();
                        let (now, most) = hosts.entry(host.clone()).or_default();
                        *now += 1;
                        *most = (*most).max(*now);
                    }
                    // Long enough that every run started meanwhile finds
                    // the turns held, as a real run's minutes do.
                    thread::sleep(Duration::from_millis(300));
                    per_host.lock().unwrap().get_mut(&host).unwrap().0 -= 1;
                    running.fetch_sub(1, Ordering::SeqCst);
                    drop(turn);
                })
            })
            .collect();
        let ran = handles
            .into_iter()
            .flat_map(thread::JoinHandle::join)
            .count();
        let busiest = per_host
            .lock()
            .unwrap()
            .values()
            .map(|(_, most)| *most)
            .max()
            .unwrap_or(0);
        (most.load(Ordering::SeqCst), busiest, ran)
    }

    #[test]
    fn twelve_runs_at_once_send_eight_and_the_rest_wait_their_turn() {
        let (most, busiest, ran) = started(12, |run| format!("builder-{}", run % 3));
        assert_eq!(most, AT_ONCE, "runs sent at once");
        assert!(busiest <= EACH, "{busiest} went to one builder at once");
        assert_eq!(ran, 12, "every run had its turn in the end");
    }

    #[test]
    fn runs_to_one_builder_go_four_at_a_time() {
        let (most, busiest, ran) = started(6, |_| "builder".to_owned());
        assert_eq!(busiest, EACH, "runs sent to one builder at once");
        assert_eq!(most, EACH, "runs sent at once");
        assert_eq!(ran, 6, "every run had its turn in the end");
    }

    #[test]
    fn runs_here_go_four_at_a_time_beside_whatever_goes_to_builders() {
        let turns = tempfile::tempdir().unwrap();
        let mut held = four_here(turns.path());
        assert!(
            matches!(sending(turns.path(), "here", true, true), Turn::Had(_)),
            "a builder's turns were taken by this machine's own"
        );
        // Told at once, never after a wait: a wait looks again each half
        // second, so one that's told has looked once.
        let fifth = here(turns.path(), None);
        assert!(
            matches!(&fifth, Here::Away(why) if why.contains(
                "already runs 4 changed-checks runs of its own, so this one isn't run here"
            )),
            "a fifth run here wasn't told the machine is full: {fifth:?}"
        );
        // One that asks to wait does, and has the turn one lets go.
        thread::scope(|scope| {
            let kept = scope.spawn(|| here(turns.path(), Some(LONG)));
            thread::sleep(Duration::from_millis(1200));
            assert!(
                !kept.is_finished(),
                "a run that waits here didn't wait for a turn here"
            );
            held.pop();
            let kept = kept.join().unwrap();
            assert!(
                held_one(&kept),
                "a run that waits here wasn't given the turn one let go: {kept:?}"
            );
        });
        held.pop();
        assert!(
            given_back(|| matches!(here(turns.path(), None), Here::Had(_))),
            "a run here wasn't given the turn one let go"
        );
    }

    /// A wait no test here outlasts, said again too seldom to be heard.
    const LONG: Waits = Waits {
        longest: Duration::from_secs(120),
        says: Duration::from_secs(120),
    };

    /// Whether a run here was given `turn` and holds it.
    fn held_one(turn: &Here) -> bool {
        matches!(turn, Here::Had(files) if files.len() == 1)
    }

    /// Every turn here, held, their files under `turns`.
    fn four_here(turns: &Path) -> Vec<Here> {
        let held: Vec<_> = (0..EACH).map(|_| here(turns, None)).collect();
        assert!(
            held.iter().all(held_one),
            "a run here among four held no turn: {held:?}"
        );
        held
    }

    /// What a run waiting here for `waits` was given and said, with every
    /// turn held until `lets_go` has passed, when one is let go, or to
    /// its end with none. It fails rather than hang when the run hasn't
    /// ended 10 s on.
    fn waited_here(waits: Waits, lets_go: Option<Duration>) -> (Here, Vec<String>) {
        let turns = tempfile::tempdir().unwrap();
        let mut held = four_here(turns.path());
        let at = turns.path().to_owned();
        let waiter = thread::spawn(move || {
            let mut said = Vec::new();
            let had = here_saying(&at, Some(waits), &mut |line| said.push(line.to_owned()));
            (had, said)
        });
        if let Some(lets_go) = lets_go {
            thread::sleep(lets_go);
            held.pop();
        }
        let until = std::time::Instant::now() + Duration::from_secs(10);
        while !waiter.is_finished() {
            assert!(
                std::time::Instant::now() < until,
                "a run waiting {waits:?} for a turn here hadn't ended 10 s on"
            );
            // Short beside the half second between a waiter's looks.
            thread::sleep(Duration::from_millis(50));
        }
        waiter.join().unwrap()
    }

    #[test]
    fn a_run_waiting_here_names_who_holds_the_turns_and_says_so_again() {
        let waits = Waits {
            longest: Duration::from_secs(120),
            says: Duration::from_millis(600),
        };
        let (had, said) = waited_here(waits, Some(Duration::from_millis(2000)));
        assert!(held_one(&had), "the waiting run had no turn: {had:?}");
        let us = format!("pid {} for ", std::process::id());
        assert!(
            said.iter()
                .any(|line| line.ends_with("so this waits its turn")),
            "it didn't say that it waits: {said:?}"
        );
        assert!(
            said.iter()
                .any(|line| line.starts_with("the turns are held by ") && line.contains(&us)),
            "it didn't name the runs holding the turns as it began to wait: {said:?}"
        );
        assert!(
            said.iter().any(|line| {
                line.starts_with("still waiting its turn after ") && line.contains(&us)
            }),
            "it didn't say again who holds the turns while it waited: {said:?}"
        );
    }

    #[test]
    fn a_run_that_waited_its_longest_here_is_turned_away_naming_who_held_the_turns() {
        let waits = Waits {
            longest: Duration::from_millis(700),
            says: Duration::from_secs(120),
        };
        let (had, said) = waited_here(waits, None);
        let us = format!("pid {} for ", std::process::id());
        assert!(
            matches!(&had, Here::Away(why) if why.contains("waited")
                && why.contains("none was let go")
                && why.contains(&us)),
            "a run past its longest wait wasn't turned away naming the holders: {had:?}, \
             having said {said:?}"
        );
    }

    #[test]
    fn a_run_waiting_here_is_ahead_of_a_sessions_for_the_turn_let_go() {
        let turns = tempfile::tempdir().unwrap();
        // A waiting run's mark, held as one holds it, with every turn free:
        // what a session's run finds in the instant between a turn let go
        // and the waiting run's next look.
        let mark = mark(turns.path()).expect("a waiting run's mark couldn't be made");
        let behind = here(turns.path(), None);
        assert!(
            matches!(&behind, Here::Away(why) if why.contains("waits for the next")),
            "a session's run took a turn a waiting run was first in line for: {behind:?}"
        );
        let waiting = here(turns.path(), Some(LONG));
        assert!(
            held_one(&waiting),
            "a run that waits was kept from a free turn by another's mark: {waiting:?}"
        );
        drop(mark);
        assert!(
            given_back(|| matches!(here(turns.path(), None), Here::Had(_))),
            "a session's run was still turned away with nobody waiting"
        );
    }

    #[test]
    fn a_run_holds_its_mark_only_while_it_waits_here() {
        let turns = tempfile::tempdir().unwrap();
        let mut held = four_here(turns.path());
        assert!(
            !someone_waits(turns.path()),
            "a run was said to wait with none waiting"
        );
        thread::scope(|scope| {
            let kept = scope.spawn(|| here(turns.path(), Some(LONG)));
            let marked = given_back(|| someone_waits(turns.path()));
            held.pop();
            let kept = kept.join().unwrap();
            assert!(marked, "a run waiting for a turn here held no mark");
            assert!(held_one(&kept), "the waiting run had no turn: {kept:?}");
        });
        assert!(
            given_back(|| !someone_waits(turns.path())),
            "a run that has its turn still held a waiting run's mark"
        );
    }

    #[test]
    fn a_run_here_writes_into_its_turn_who_holds_it() {
        let turns = tempfile::tempdir().unwrap();
        let held = here(turns.path(), None);
        assert!(held_one(&held), "a run here had no turn: {held:?}");
        let words = fs::read_to_string(turns.path().join(format!("{HERE}-1"))).unwrap();
        let ours = format!(
            "pid {}, a changed-checks run here from ",
            std::process::id()
        );
        assert!(
            words.starts_with(&ours) && words.trim_end()[ours.len()..].parse::<u64>().is_ok(),
            "a held turn's file names its holder as {words:?}"
        );
        let named = holders(turns.path());
        assert!(
            named.starts_with(&format!("pid {} for ", std::process::id())),
            "the holder of the one held turn was named as {named:?}"
        );
        drop(held);
        assert!(
            given_back(|| holders(turns.path()) == "none of them named"),
            "a turn let go still named a holder: {}",
            holders(turns.path())
        );
    }

    #[test]
    fn a_run_that_may_move_is_told_a_full_builder_is_full() {
        let turns = tempfile::tempdir().unwrap();
        let held: Vec<_> = (0..EACH)
            .map(|_| sending(turns.path(), "builder", false, true))
            .collect();
        assert!(
            matches!(sending(turns.path(), "builder", true, true), Turn::Full),
            "a fifth run to a builder running four wasn't told it's full"
        );
        assert!(
            matches!(sending(turns.path(), "other", true, true), Turn::Had(_)),
            "a run to another builder wasn't given its turn"
        );
        drop(held);
        assert!(
            given_back(|| matches!(sending(turns.path(), "builder", true, true), Turn::Had(_))),
            "a builder's turns weren't given back"
        );
    }

    /// Whether `ask` is so within 5 s, as that a turn was had: a child
    /// another test forks holds copies of the turns' files, and their
    /// locks, until it execs, so one given back may stay taken for that
    /// instant.
    fn given_back(ask: impl Fn() -> bool) -> bool {
        let until = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if ask() {
                return true;
            }
            if std::time::Instant::now() > until {
                return false;
            }
            // Long enough for a forked child to reach its exec.
            thread::sleep(Duration::from_millis(50));
        }
    }

    #[test]
    fn a_run_that_may_move_goes_on_while_the_machines_eight_are_out() {
        let turns = tempfile::tempdir().unwrap();
        let held: Vec<_> = (0..AT_ONCE)
            .map(|run| sending(turns.path(), &format!("builder-{}", run % 2), false, true))
            .collect();
        assert!(
            matches!(sending(turns.path(), "builder-2", true, true), Turn::Full),
            "a ninth run that may move wasn't told the machine's turns are out"
        );
        drop(held);
    }

    // A link among the turns is left out, never followed, and the run
    // waits on the rest, rather than going out counted by nothing; a
    // builder whose every turn is unusable leaves the run the machine's.
    #[test]
    fn a_turn_that_cant_be_used_is_left_out_and_the_rest_still_count() {
        let turns = tempfile::tempdir().unwrap();
        let elsewhere = turns.path().join("elsewhere");
        std::os::unix::fs::symlink(&elsewhere, turns.path().join("changed-builder-1")).unwrap();
        let held: Vec<_> = (1..EACH)
            .map(|_| sending(turns.path(), "builder", false, true))
            .collect();
        assert!(
            held.iter()
                .all(|turn| matches!(turn, Turn::Had(files) if files.len() == 2)),
            "a run lost its turns to one link among them: {held:?}"
        );
        assert!(
            matches!(sending(turns.path(), "builder", true, true), Turn::Full),
            "a run went beside the three turns held, past the link"
        );
        assert!(!elsewhere.exists(), "the link was followed");
        drop(held);
        for turn in 1..=EACH {
            let at = turns.path().join(format!("changed-gone-{turn}"));
            std::os::unix::fs::symlink(&elsewhere, at).unwrap();
        }
        assert!(
            matches!(
                sending(turns.path(), "gone", false, true),
                Turn::Had(files) if files.len() == 1
            ),
            "a run to a builder whose turns are all unusable lost the machine's"
        );
        assert!(
            matches!(
                sending(turns.path(), "gone", false, false),
                Turn::Had(files) if files.is_empty()
            ),
            "an uncounted run to a builder whose turns are all unusable held a turn"
        );
    }

    // With a link among a builder's turns and the rest held, a run waits,
    // rather than going out or giving up, and takes the turn given back.
    #[test]
    fn a_run_waits_past_a_link_for_a_turn_given_back() {
        let turns = tempfile::tempdir().unwrap();
        let elsewhere = turns.path().join("elsewhere");
        std::os::unix::fs::symlink(&elsewhere, turns.path().join("changed-builder-1")).unwrap();
        let mut held: Vec<_> = (1..EACH)
            .map(|_| sending(turns.path(), "builder", false, true))
            .collect();
        let (told, heard) = std::sync::mpsc::channel();
        let path = turns.path().to_owned();
        let waiting = thread::spawn(move || {
            let turn = sending(&path, "builder", false, true);
            let _ = told.send(matches!(&turn, Turn::Had(files) if files.len() == 2));
            turn
        });
        assert!(
            heard.recv_timeout(Duration::from_secs(1)).is_err(),
            "a run past a link went out beside three held turns"
        );
        held.pop();
        assert_eq!(
            heard.recv_timeout(Duration::from_secs(10)),
            Ok(true),
            "a waiting run didn't take the turn given back, with the machine's"
        );
        drop(waiting.join());
        assert!(!elsewhere.exists(), "the link was followed");
    }

    // Where none of the machine's eight can be used, a run is still
    // counted by its builder's four, which still hold.
    #[test]
    fn a_machine_whose_turns_are_all_unusable_still_counts_each_builders_four() {
        let turns = tempfile::tempdir().unwrap();
        let elsewhere = turns.path().join("elsewhere");
        for turn in 1..=AT_ONCE {
            let at = turns.path().join(format!("changed-{turn}"));
            std::os::unix::fs::symlink(&elsewhere, at).unwrap();
        }
        let held: Vec<_> = (0..EACH)
            .map(|_| sending(turns.path(), "builder", false, true))
            .collect();
        assert!(
            held.iter()
                .all(|turn| matches!(turn, Turn::Had(files) if files.len() == 1)),
            "a run lost its builder's turn to the machine's links: {held:?}"
        );
        assert!(
            matches!(sending(turns.path(), "builder", true, true), Turn::Full),
            "a fifth run went to a builder running four"
        );
        drop(held);
    }

    // Where neither side's turns can be had, a counted run goes on with
    // none, rather than waiting for ever or giving up.
    #[test]
    fn a_counted_run_whose_every_turn_is_unusable_goes_on_without_one() {
        let turns = tempfile::tempdir().unwrap();
        let elsewhere = turns.path().join("elsewhere");
        let names = (1..=AT_ONCE)
            .map(|turn| format!("changed-{turn}"))
            .chain((1..=EACH).map(|turn| format!("changed-builder-{turn}")));
        for name in names {
            std::os::unix::fs::symlink(&elsewhere, turns.path().join(name)).unwrap();
        }
        assert!(
            matches!(
                sending(turns.path(), "builder", false, true),
                Turn::Had(files) if files.is_empty()
            ),
            "a counted run whose every turn is unusable held one, or none was given"
        );
        assert!(!elsewhere.exists(), "a link was followed");
    }

    // Each side that can't be had is said once, in one line that holds
    // with the other side's, so no line says a run is counted by what the
    // next says can't be had.
    #[test]
    fn a_turn_that_cant_be_had_is_said_once_with_what_still_counts() {
        let (machines, builders) = (io::Error::other("m"), io::Error::other("b"));
        let said = |counted, machines, builders| unhad("builder", counted, machines, builders);
        assert_eq!(
            said(true, None, None),
            None,
            "a run with both turns said one"
        );
        assert_eq!(
            said(true, Some(&machines), None).as_deref(),
            Some(
                "this machine's turns can't be had (m), so this run is counted only by its \
                 builder's"
            ),
            "a run without the machine's turn didn't say its builder's still counts"
        );
        assert_eq!(
            said(true, None, Some(&builders)).as_deref(),
            Some("builder's turns can't be had (b), so this run holds only the machine's"),
            "a counted run without its builder's turn didn't say the machine's holds"
        );
        assert_eq!(
            said(false, None, Some(&builders)).as_deref(),
            Some("builder's turns can't be had (b), so this run goes on without one"),
            "an uncounted run without its builder's turn said something holds it"
        );
        assert_eq!(
            said(true, Some(&machines), Some(&builders)).as_deref(),
            Some(
                "neither this machine's turns (m) nor builder's (b) can be had, so this run \
                 goes on without one"
            ),
            "a run with neither turn didn't say so in one line"
        );
    }

    #[test]
    fn a_warm_vm_builder_takes_none_of_the_machines_eight() {
        let turns = tempfile::tempdir().unwrap();
        let held: Vec<_> = (0..AT_ONCE)
            .map(|run| sending(turns.path(), &format!("builder-{}", run % 2), false, true))
            .collect();
        assert!(
            matches!(sending(turns.path(), "vm", true, false), Turn::Had(_)),
            "a warm VM builder waited on the lent builders' turns"
        );
        drop(held);
    }
}
