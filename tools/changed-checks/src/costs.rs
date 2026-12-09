//! What each check cost to evaluate, kept between runs, so that an
//! evaluation's chunks are cut by it and the costliest begin first.
//!
//! Chunks were cut by weight alone, forty checks or ten VM tests, and
//! begun with the VM tests'. On 7 December the whole tree was 46 chunks
//! and 3540 seconds of evaluating, which eight at once could do in 443 s
//! and did in 662: one chunk of forty, mycelium's checks, took 398 s and
//! began fourteenth. A narrowed gate was worse off: its 539 checks packed
//! into 19 chunks, 2300 seconds in all, yet one of them took 531 to 607 s
//! alone while seven places sat idle, so narrowing saved nothing. Cutting
//! every chunk to ten was no cure: each evaluation costs about seven
//! seconds of its own, and 191 of them took 585 s.
//!
//! So a run keeps what each chunk took, shared out among its checks, and
//! the next cuts where the cost is: a stretch of costly checks goes in
//! small chunks, the rest by weight as before, and the costliest chunk
//! begins first. A chunk that was cut smaller says more of its checks, so
//! what a larger one would say of them later is passed over, unless its
//! time is far from what its checks are kept as costing: a check grows
//! costly, or cheap, after a small chunk spoke for it, and the round over
//! this found such a figure would stand for good and hide the chunk it
//! made slow. A chunk so belied gives each of its checks its share afresh.
//! Nothing kept is nothing known, and the chunks are then those weight
//! alone makes.
//!
//! Each chunk's time is kept as the chunk ends. They were kept together
//! once a whole side had evaluated, so a run that was stopped, or that
//! one chunk failed, kept nothing, and the slow first runs of a machine
//! are the ones most often stopped: on 7 December a room's start ended
//! every gate that would have been its first to learn. A keep takes its
//! turn behind a lock beside the file, since a run's two sides end
//! chunks together and each keep reads what is kept before it writes.
//! It waits a second for the turn and no longer: a hint isn't worth a
//! gate standing still behind a run that was stopped mid-keep. And as a
//! stopped run keeps the chunks that ended, which are the quick ones,
//! a chunk holding a check of no known cost begins before any whose
//! checks are all known.
//!
//! The costs are a hint, kept by system and check name alone, so two
//! repositories on a machine share them for checks of one name. They
//! never change which checks are evaluated, only which go together, with
//! two things that follows from. Where the base itself reads a built
//! path, a change's own read is told from the base's chunk by chunk
//! (`refusing.rs`), so which reads share a chunk now moves with the
//! costs, as it did with the names. And a share is fair only where costs
//! add: checks that share a costly evaluation cost that much apiece once
//! apart, and nothing here puts them back together. On 7 December the
//! tree showed none: cut in tens it cost 7 s more for each evaluation
//! added and no more.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use crate::checks;

/// What one evaluation costs of its own, whatever it evaluates, in
/// milliseconds: the flake and what every check shares. Measured on 7
/// December as the 1070 s that 145 more evaluations of the same checks
/// added.
const OWN: u64 = 7_000;

/// The parts an evaluation's known cost is cut into at least, so that
/// no one chunk holds much more than a place's fair share of it: four
/// for each of the eight places a builder of 32 cores evaluates at once,
/// and still more parts than the twenty-four places a room of 96 takes.
const PARTS: u64 = 32;

/// The least cost a chunk is cut down to, in milliseconds. Below this
/// an evaluation's own cost is a tenth or more of what it does.
const LEAST: u64 = 60_000;

/// The most one check is kept as costing, in milliseconds: an hour, far
/// past any, so that no figure a file holds can make the sums run over.
const MOST_EACH: u64 = 3_600_000;

/// How far a chunk's time may be from what its checks are kept as
/// costing, past twice or half of it, before they are taken as wrong, in
/// milliseconds: a busy machine doubles a chunk's time, and no chunk
/// under half a minute is worth cutting otherwise.
const SLACK: u64 = 30_000;

/// Whether a chunk that took `measured` belies the `expected` its checks
/// are kept as costing: one is more than twice the other and [`SLACK`].
fn belies(measured: u64, expected: u64) -> bool {
    let (less, more) = (measured.min(expected), measured.max(expected));
    more > less.saturating_mul(2).saturating_add(SLACK)
}

/// What a check is taken to add to an evaluation, in milliseconds, and
/// how many checks shared the evaluation that said so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    pub each: u64,
    pub of: usize,
}

/// Each check's cost by its name, where one is known.
pub type Costs = BTreeMap<String, Cost>;

/// Where a system's checks' costs are kept, under the cache folder given.
pub fn keeping(cache: &Path, system: &str) -> PathBuf {
    cache
        .join("changed-checks")
        .join(format!("costs-{system}.json"))
}

/// How often a keep asks for its turn before it gives its chunk's cost
/// up, and how long it waits between: a second in all. A turn lasts one
/// read and one write, a few milliseconds, so a longer wait is for a
/// run stopped mid-keep.
const ASKS: u32 = 100;
const BETWEEN: Duration = Duration::from_millis(10);

/// The costs kept at `at`.
pub fn kept(at: &Path) -> Costs {
    // A file that can't be read is nothing known: the chunks are then
    // cut by weight alone, as they are on a machine's first run.
    read(at).unwrap_or_default()
}

/// The costs kept at `at`, none where no file is or it holds no costs,
/// text that isn't text included, so a keep mends such a file; or why
/// the file couldn't be read: a keep writes over what it read, so one
/// that couldn't read keeps nothing.
fn read(at: &Path) -> std::io::Result<Costs> {
    use std::io::ErrorKind::{InvalidData, NotFound};
    let text = match fs::read_to_string(at) {
        Ok(text) => text,
        Err(error) if matches!(error.kind(), NotFound | InvalidData) => String::new(),
        Err(error) => return Err(error),
    };
    let read: BTreeMap<String, Value> = serde_json::from_str(&text).unwrap_or_default();
    Ok(read
        .into_iter()
        .filter_map(|(name, cost)| {
            let each = cost.get(0)?.as_u64()?.min(MOST_EACH);
            // A count of none says no chunk measured it.
            let of = usize::try_from(cost.get(1)?.as_u64()?).ok()?;
            (of > 0).then_some((name, Cost { each, of }))
        })
        .collect())
}

/// The turn the lock at `lock` gives, asked for `asks` times.
fn turn(lock: &Path, asks: u32) -> Result<fs::File, String> {
    let unreadable = |error: &dyn std::fmt::Display| format!("{}: {error}", lock.display());
    if let Some(folder) = lock.parent() {
        fs::create_dir_all(folder).map_err(|error| unreadable(&error))?;
    }
    let file = fs::File::create(lock).map_err(|error| unreadable(&error))?;
    for ask in 1..=asks {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if ask < asks => {
                // Polls: the loop asks again each ten milliseconds.
                std::thread::sleep(BETWEEN);
            }
            Err(fs::TryLockError::WouldBlock) => {}
            Err(fs::TryLockError::Error(error)) => return Err(unreadable(&error)),
        }
    }
    Err(unreadable(
        &"another run held it for as long as a keep waits",
    ))
}

/// Take in what one chunk's evaluation `took`: its own cost apart, each
/// of its checks is taken to have added an equal share. A check a
/// smaller chunk has spoken for keeps what that said, unless this chunk's
/// time belies what its checks are kept as costing together.
pub fn learn(costs: &mut Costs, chunk: &[String], took: Duration) {
    let of = chunk.len();
    let Some(among) = u64::try_from(of).ok().filter(|among| *among > 0) else {
        return;
    };
    let took = u64::try_from(took.as_millis()).unwrap_or(u64::MAX);
    let measured = took.saturating_sub(OWN).min(MOST_EACH);
    let each = measured / among;
    let expected: Option<u64> = chunk
        .iter()
        .map(|name| costs.get(name).map(|known| known.each))
        .sum();
    let belied = expected.is_some_and(|expected| belies(measured, expected));
    for name in chunk {
        if belied || costs.get(name).is_none_or(|known| known.of >= of) {
            costs.insert(name.clone(), Cost { each, of });
        }
    }
}

/// Keep at `at` what one chunk's evaluation took, with what is kept
/// there already, behind the lock beside it: of two keeps at once, the
/// second reads what the first wrote. Costs only shape the next run's
/// chunks, so a cost that can't be kept is given up, the first said,
/// once a run, and the run goes on. `unkept` is the evaluation's own
/// word that one was: its keeps after that ask for their turn once
/// and don't wait, as whatever held the turn likely holds it still.
pub fn take_in(at: &Path, unkept: &AtomicBool, chunk: &[String], took: Duration) {
    // Said by `take_in_asking`, once a run.
    let _ = take_in_asking(at, unkept, chunk, took, ASKS);
}

/// [`take_in`], asking for the turn `asks` times where no keep of the
/// evaluation was given up, and giving why a keep was. The turn goes
/// to whoever asks first once it is let go, and a keep that just made
/// one asks at once while the rest sleep between asks: of eight
/// workers keeping twelve costs each, the last may wait for 84 keeps.
fn take_in_asking(
    at: &Path,
    unkept: &AtomicBool,
    chunk: &[String],
    took: Duration,
    asks: u32,
) -> Result<(), String> {
    static SAID: AtomicBool = AtomicBool::new(false);
    // One name serves every keep, as each has its turn: what a keep
    // killed before its rename left there, the next writes over.
    let writing = at.with_extension("writing");
    let asks = if unkept.load(Ordering::Relaxed) {
        1
    } else {
        asks
    };
    let written = turn(&at.with_extension("lock"), asks).and_then(|turn| {
        let written = read(at)
            .and_then(|mut costs| {
                learn(&mut costs, chunk, took);
                let text: BTreeMap<&String, Value> = costs
                    .iter()
                    .map(|(name, cost)| (name, json!([cost.each, cost.of])))
                    .collect();
                crate::whole::written(at, &writing, &(json!(text).to_string() + "\n"))
            })
            .map_err(|error| {
                let _ = fs::remove_file(&writing);
                format!("{}: {error}", at.display())
            });
        // Let go of before the file closes: a program another thread
        // starts holds a copy of the file until it runs, and the turn
        // with it, which closing leaves held (`gating.rs`).
        let _ = turn.unlock();
        written
    });
    let Err(error) = &written else {
        return written;
    };
    unkept.store(true, Ordering::Relaxed);
    if !SAID.swap(true, Ordering::Relaxed) {
        eprintln!(
            "changed-checks: what a chunk cost to evaluate couldn't be kept, so the next run \
             may cut its chunks as this one did; said once a run: {error}"
        );
    }
    written
}

/// The whole seconds these checks are taken to cost together, those
/// with no cost known adding nothing.
pub fn of(costs: &Costs, names: &[String]) -> u64 {
    let known: u64 = names
        .iter()
        .filter_map(|name| costs.get(name))
        .map(|cost| cost.each)
        .sum();
    known / 1000
}

/// Split the names, in order, into chunks weighing at most
/// [`checks::WEIGHT`] each, as [`checks::chunks`] does, and costing at
/// most a [`PARTS`]th of what the names are known to cost together, or
/// [`LEAST`] where that is more. One check alone may cost more.
pub fn cut<'a>(names: &'a [String], costs: &Costs) -> Vec<&'a [String]> {
    let known = |name: &String| costs.get(name).map_or(0, |cost| cost.each);
    let whole: u64 = names.iter().map(known).sum();
    let most = (whole / PARTS).max(LEAST);
    let mut chunks = Vec::new();
    let (mut start, mut weight, mut cost) = (0, 0, 0);
    for (at, name) in names.iter().enumerate() {
        let (heavy, adds) = (checks::weight(name), known(name));
        if at > start && (weight + heavy > checks::WEIGHT || cost + adds > most) {
            chunks.push(&names[start..at]);
            (start, weight, cost) = (at, 0, 0);
        }
        weight += heavy;
        cost += adds;
    }
    if start < names.len() {
        chunks.push(&names[start..]);
    }
    chunks
}

/// The order to begin these chunks in. First each that holds a check
/// of no known cost: a run stopped part-way keeps the chunks that
/// ended, so the ones it didn't reach are the slow ones as likely as
/// new ones, and one begun early that proves quick costs a place for
/// a moment. Then the costliest first, by whole seconds, so the
/// longest never begins late and ends the evaluation alone. Among
/// those alike in both, as all are where nothing is known, as
/// [`checks::begin_order`] has them.
pub fn order(chunks: &[&[String]], costs: &Costs) -> Vec<usize> {
    let all_known = |at: usize| chunks[at].iter().all(|name| costs.contains_key(name));
    let mut order = checks::begin_order(chunks);
    order.sort_by_key(|&at| (all_known(at), std::cmp::Reverse(of(costs, chunks[at]))));
    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    fn named(prefix: &str, count: usize) -> Vec<String> {
        (0..count).map(|at| format!("{prefix}-{at:03}")).collect()
    }

    fn costing(names: &[String], each: u64) -> Costs {
        names
            .iter()
            .map(|name| (name.clone(), Cost { each, of: 1 }))
            .collect()
    }

    fn sizes(chunks: &[&[String]]) -> Vec<usize> {
        chunks.iter().map(|chunk| chunk.len()).collect()
    }

    #[test]
    fn with_nothing_known_the_chunks_and_their_order_are_those_weight_makes() {
        let mut all = named("check", 45);
        all.extend(named("vm", 12));
        let none = Costs::new();
        let chunks = cut(&all, &none);
        assert_eq!(
            chunks,
            checks::chunks(&all),
            "with no cost known the chunks aren't those cut by weight alone"
        );
        assert_eq!(
            order(&chunks, &none),
            checks::begin_order(&chunks),
            "with no cost known the chunks begin otherwise than before"
        );
        // Costs under a second a chunk, as a stand-in nix gives, order
        // nothing either.
        let slight = costing(&all, 20);
        assert_eq!(
            (cut(&all, &slight), order(&chunks, &slight)),
            (checks::chunks(&all), checks::begin_order(&chunks)),
            "costs of milliseconds moved the chunks or their order"
        );
    }

    #[test]
    fn a_stretch_of_costly_checks_is_cut_small_and_every_name_stays_in_its_order() {
        // Forty light checks, forty that cost 30 s each, forty light:
        // 1200 s known, so a chunk holds at most 60 s of it, the least a
        // chunk is cut to.
        let all = named("check", 120);
        let costs = costing(&all[40..80], 30_000);
        let chunks = cut(&all, &costs);
        // The last costly pair is short of neither bound, so the light
        // checks after it join it up to its weight.
        let mut expected = vec![40];
        expected.extend([2; 19]);
        expected.extend([40, 2]);
        assert_eq!(
            sizes(&chunks),
            expected,
            "the costly stretch wasn't cut into chunks of 60 s, or the rest not by weight"
        );
        assert_eq!(chunks.concat(), all, "a name was dropped, doubled or moved");
        // With 4000 s known a chunk holds a thirty-second part, 125 s:
        // four checks of 30 s, and one of 200 s alone goes by itself.
        let mut costs = costing(&all[0..100], 30_000);
        costs.extend(costing(&all[100..105], 200_000));
        let chunks = cut(&all, &costs);
        assert_eq!(
            (sizes(&chunks[..3]), sizes(&chunks[25..])),
            (vec![4, 4, 4], vec![1, 1, 1, 1, 1, 15]),
            "a chunk's cost isn't held to a thirty-second part of the whole, or one \
             costly check didn't go alone"
        );
        assert_eq!(chunks.concat(), all, "a name was dropped, doubled or moved");
        // A first check that costs more than a chunk may opens no chunk
        // of nothing before it.
        let chunks = cut(&all, &costing(&all[0..1], 200_000));
        assert_eq!(
            sizes(&chunks),
            [1, 40, 40, 39],
            "a costly first check didn't go alone at the front"
        );
    }

    #[test]
    fn the_costliest_chunk_begins_first_and_vm_tests_before_others_that_cost_the_same() {
        let mut all = named("check", 80);
        all.extend(named("vm", 10));
        let chunks = checks::chunks(&all);
        let mut costs = costing(&all[40..80], 5_000);
        assert_eq!(
            order(&chunks, &costs),
            [2, 0, 1],
            "VM tests and checks of no known cost, which a run stopped part-way never \
             reached, didn't begin before 200 s of checks"
        );
        costs.extend(costing(&all[80..], 30_000));
        assert_eq!(
            order(&chunks, &costs),
            [0, 2, 1],
            "checks of no known cost didn't begin first, or 300 s of VM tests before 200 s \
             of checks"
        );
        costs.extend(costing(&all[1..40], 1_000));
        assert_eq!(
            order(&chunks, &costs),
            [0, 2, 1],
            "a chunk with one check of no known cost didn't begin first"
        );
        costs.extend(costing(&all[..1], 1_000));
        assert_eq!(
            order(&chunks, &costs),
            [2, 1, 0],
            "with every cost known the costliest didn't begin first"
        );
    }

    #[test]
    fn a_chunks_time_is_shared_among_its_checks_and_a_smaller_chunk_is_believed_over_a_larger() {
        let all = named("check", 4);
        let mut costs = Costs::new();
        learn(&mut costs, &all, Duration::from_secs(47));
        assert_eq!(
            costs,
            all.iter()
                .map(|name| (
                    name.clone(),
                    Cost {
                        each: 10_000,
                        of: 4
                    }
                ))
                .collect::<Costs>(),
            "47 s among four checks isn't 10 s each once the evaluation's own 7 s is apart"
        );
        learn(&mut costs, &all[..2], Duration::from_secs(67));
        learn(&mut costs, &all[2..3], Duration::from_secs(3));
        // A larger chunk says less of each check, and the same size
        // says it afresh. The four are kept as 70 s together, which 100 s
        // doesn't belie.
        learn(&mut costs, &all, Duration::from_secs(107));
        learn(&mut costs, &all[2..3], Duration::from_secs(9));
        let each = |costs: &Costs| -> Vec<(u64, usize)> {
            all.iter()
                .map(|name| (costs[name].each, costs[name].of))
                .collect()
        };
        assert_eq!(
            each(&costs),
            [(30_000, 2), (30_000, 2), (2_000, 1), (25_000, 4)],
            "a smaller chunk wasn't believed over a larger, a larger was over a smaller, \
             or one of the same size wasn't taken afresh"
        );
        learn(&mut costs, &[], Duration::from_secs(9));
        assert_eq!(costs.len(), 4, "no checks at all were given a cost");
    }

    #[test]
    fn a_chunk_far_from_what_its_checks_are_kept_as_costing_says_each_afresh() {
        let all = named("check", 4);
        let kept = |each: u64| -> Costs {
            all.iter()
                .map(|name| (name.clone(), Cost { each, of: 1 }))
                .collect()
        };
        let shared = |each: u64| -> Costs {
            all.iter()
                .map(|name| (name.clone(), Cost { each, of: 4 }))
                .collect()
        };
        // Kept as 40 s together by chunks of one. Twice that and half a
        // minute is 110 s, so 110 s leaves them and 111 s doesn't.
        let mut costs = kept(10_000);
        learn(&mut costs, &all, Duration::from_secs(117));
        assert_eq!(
            costs,
            kept(10_000),
            "a chunk within twice and half a minute was believed"
        );
        learn(&mut costs, &all, Duration::from_secs(118));
        assert_eq!(
            costs,
            shared(27_750),
            "a check grown costly since a chunk of one spoke for it stays hidden"
        );
        // And the other way: kept as 400 s, they take 184 s and less.
        let mut costs = kept(100_000);
        learn(&mut costs, &all, Duration::from_secs(192));
        assert_eq!(
            costs,
            kept(100_000),
            "a chunk within half and half a minute was believed"
        );
        learn(&mut costs, &all, Duration::from_secs(191));
        assert_eq!(
            costs,
            shared(46_000),
            "checks grown cheap since chunks of one spoke for them stay cut apart"
        );
        // One of them unknown, nothing says what the rest should cost.
        let mut costs = kept(10_000);
        costs.remove(&all[3]);
        learn(&mut costs, &all, Duration::from_secs(407));
        assert_eq!(
            (costs[&all[0]], costs[&all[3]]),
            (
                Cost {
                    each: 10_000,
                    of: 1
                },
                Cost {
                    each: 100_000,
                    of: 4
                }
            ),
            "a chunk holding an unknown check was taken to belie the others"
        );
    }

    // Each keep read the file, added its own and renamed a copy into
    // place, so of two at once the later rename dropped what the earlier
    // had learnt.
    #[test]
    fn keeps_made_at_once_each_stay() {
        // A minute of asks, where a run's keep waits a second: the case
        // is of what two keeps write, not of how long one waits. On
        // 8 December, built on a loaded machine, 23 of these 96 keeps
        // were given up and a change's merge check failed: the last
        // thread waits for up to 84 keeps, each of which syncs its
        // file, and at twelve milliseconds a keep that is a second.
        // Once one is given up the rest ask once each.
        const PATIENT: u32 = 6_000;
        let cache = Scratch::new("costs-at-once");
        let at = keeping(&cache, "x86_64-linux");
        let all = named("check", 96);
        let unkept = AtomicBool::new(false);
        let given_up = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for mine in all.chunks(12) {
                let (at, unkept, given_up) = (&at, &unkept, &given_up);
                scope.spawn(move || {
                    for one in mine.chunks(1) {
                        let took = Duration::from_secs(8);
                        if let Err(why) = take_in_asking(at, unkept, one, took, PATIENT) {
                            given_up.lock().expect("no thread died").push(why);
                        }
                    }
                });
            }
        });
        let given_up = given_up.into_inner().expect("no thread died");
        assert_eq!(
            (kept(&at).len(), given_up.first()),
            (all.len(), None),
            "a keep made beside another dropped what the other kept, or {} gave their own \
             up, the first for the reason shown",
            given_up.len()
        );
        assert!(
            !unkept.load(Ordering::Relaxed),
            "no keep was given up, yet the evaluation is told one was"
        );
    }

    // The turn was waited for with no bound and no word, by a worker
    // holding its evaluation's place: a run stopped mid-keep would have
    // stood every gate on the machine still, for a hint.
    #[test]
    fn a_keep_whose_turn_another_holds_gives_its_cost_up_and_the_run_goes_on() {
        let cache = Scratch::new("costs-held");
        let at = keeping(&cache, "x86_64-linux");
        let all = named("check", 3);
        let unkept = AtomicBool::new(false);
        take_in(&at, &unkept, &all[..1], Duration::from_secs(8));
        let held = fs::File::create(at.with_extension("lock")).expect("the lock opened");
        held.try_lock()
            .expect("the turn, let go once a keep is made");
        let began = std::time::Instant::now();
        take_in(&at, &unkept, &all[1..2], Duration::from_secs(8));
        // A sleep lasts at least what it is asked, so a keep that
        // asked a run's own times waited no less than this.
        assert!(
            began.elapsed() >= BETWEEN * (ASKS - 1),
            "a run's keep gave up before asking for its turn as often as it says"
        );
        assert_eq!(
            (kept(&at).len(), unkept.load(Ordering::Relaxed)),
            (1, true),
            "a keep wrote without its turn, or the evaluation isn't told one was given up"
        );
        assert!(
            turn(&at.with_extension("lock"), 1).is_err(),
            "a turn another holds was given"
        );
        held.unlock().expect("the turn let go");
        take_in(&at, &unkept, &all[2..], Duration::from_secs(8));
        assert_eq!(
            kept(&at).len(),
            2,
            "a keep after one given up, asking once for a turn now free, kept nothing"
        );
    }

    #[test]
    fn a_keep_that_cant_read_what_is_kept_writes_over_nothing() {
        let cache = Scratch::new("costs-unread");
        let at = keeping(&cache, "x86_64-linux");
        let all = named("check", 1);
        // A link to itself in the file's place fails to read, and not
        // as a file's absence does; a rename onto it would replace it.
        fs::create_dir_all(cache.join("changed-checks")).expect("the folder made");
        std::os::unix::fs::symlink("costs-x86_64-linux.json", &at).expect("a link to itself");
        let unkept = AtomicBool::new(false);
        take_in(&at, &unkept, &all, Duration::from_secs(8));
        // A link that is gone reads as none, which fails the case.
        let still = fs::symlink_metadata(&at).is_ok_and(|found| found.file_type().is_symlink());
        assert!(
            unkept.load(Ordering::Relaxed) && still && !at.with_extension("writing").exists(),
            "a keep that couldn't read what is kept went on to write, or isn't said as given up"
        );
        fs::write(at.with_extension("mended"), [0xff, 0xfe]).expect("written");
        fs::rename(at.with_extension("mended"), &at).expect("text that isn't text in its place");
        take_in(&at, &unkept, &all, Duration::from_secs(8));
        assert_eq!(
            kept(&at).len(),
            1,
            "a file that isn't text wasn't taken as nothing known and written over"
        );
    }

    #[test]
    fn costs_are_kept_beside_those_kept_before_and_a_file_that_doesnt_read_is_nothing_known() {
        let cache = Scratch::new("costs-kept");
        let at = keeping(&cache, "x86_64-linux");
        assert_eq!(
            at,
            cache.join("changed-checks/costs-x86_64-linux.json"),
            "where a system's costs are kept"
        );
        assert_eq!(kept(&at), Costs::new(), "no file held costs");
        let all = named("check", 3);
        // What a keep killed before its rename left behind.
        fs::create_dir_all(cache.join("changed-checks")).expect("the folder made");
        fs::write(at.with_extension("writing"), "{\"half\": [1").expect("written");
        let unkept = AtomicBool::new(false);
        take_in(&at, &unkept, &all[..2], Duration::from_secs(27));
        take_in(&at, &unkept, &all[2..], Duration::from_secs(8));
        let known = kept(&at);
        assert_eq!(
            (
                known.len(),
                known[&all[0]],
                known[&all[2]],
                of(&known, &all)
            ),
            (
                3,
                Cost {
                    each: 10_000,
                    of: 2
                },
                Cost { each: 1_000, of: 1 },
                21
            ),
            "what a second evaluation took wasn't kept beside the first's, or the whole \
             isn't 21 s"
        );
        let mut left: Vec<String> = fs::read_dir(cache.join("changed-checks"))
            .expect("the folder")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .collect();
        left.sort();
        assert_eq!(
            left,
            ["costs-x86_64-linux.json", "costs-x86_64-linux.lock"],
            "a keep left more beside the costs than its lock, or a killed keep's file stayed"
        );
        fs::write(
            &at,
            "{\"check-000\": [5000, 1], \"odd\": \"x\", \"short\": [1], \"none\": [5000, 0]}",
        )
        .expect("written");
        assert_eq!(
            kept(&at),
            costing(&all[..1], 5_000),
            "an entry that isn't a cost and a count of one or more wasn't passed over"
        );
        fs::write(&at, "{\"check-000\": [18446744073709551615, 1]}").expect("written");
        assert_eq!(
            kept(&at),
            costing(&all[..1], MOST_EACH),
            "a cost past an hour wasn't held to one, so sums of them could run over"
        );
        fs::write(&at, "not json").expect("written");
        assert_eq!(
            kept(&at),
            Costs::new(),
            "a file that doesn't read held costs"
        );
    }
}
