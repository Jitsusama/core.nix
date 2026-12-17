//! What a change did to each check's derivation, and how the checks are
//! evaluated and kept to find out.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

/// Each check's derivation path by its name, or nothing for a check that
/// doesn't evaluate.
pub type Derivations = BTreeMap<String, Option<String>>;

/// How much one nix eval takes, by its checks' weight. Nix's evaluator
/// never gives memory back, so one holds everything its checks share and
/// each machine they build. Measured on core's 277 checks, an evaluation
/// holds about 2 GiB of its own, an ordinary check about 75 MB more and a
/// VM test about 300 MB, so a VM test weighs four: forty VM tests in one
/// evaluation peaked at 13.8 GiB, ten at 5.6 GiB, forty ordinary checks at
/// 4.9 GiB. Smaller chunks than these only add evaluations' own cost.
pub const WEIGHT: usize = 40;

/// What a VM test weighs against an ordinary check.
const VM_TEST: usize = 4;

/// How many chunks are evaluated at once on a machine with little to
/// spare. Measured on core's 305 checks, a comparison's evaluations kept
/// about 1.6 of the machine's 16 cores busy and peaked at 5.8 GB one at a
/// time, so two at once take about half as long and hold about twice that,
/// well short of the 24 GB that evaluating every check in one held. Each
/// further one begins only while memory isn't stalling (see pressure.rs).
pub const AT_ONCE: usize = 2;

/// The most chunks one evaluation takes at once on a builder whatever
/// else runs there, where its cores and memory have room for them. The
/// lent builder, with 32 cores and 125 GB nearly all free, evaluated two
/// at a time for a median of 8 minutes a side on 5 November, four fifths
/// of a whole run, while its build took under 2; core's 21 chunks a side
/// go in three turns of eight.
const AT_ONCE_BESIDE_ANY: usize = 8;

/// The most chunks one evaluation takes at once on any machine; a keep's
/// two halves side by side take up to this each. Past
/// `AT_ONCE_BESIDE_ANY` a builder takes them only for cores nothing else
/// keeps busy. Each evaluation keeps about one core busy, so the time
/// falls with the places until the evaluations slow each other: on 13
/// December a builder of 96 cores with 354 GiB free evaluated one tree's
/// 1565 checks, 65 chunks, in 412.6 s at eight at once and in 206.9 s at
/// twenty-four, the chunks taking 3114 s between them at eight and 3738 s
/// at twenty-four. Past twenty-four nothing is measured.
const AT_ONCE_MOST: usize = 24;

/// The cores one evaluation is given room for. Each keeps about one busy,
/// and the other is left to the builds beside it. It was four until 17
/// December: a run told 32 cores then evaluated eight at once while its
/// room's load read 10 to 35 of 88 to 96 cores, and over the tree's side
/// road runs told 64 took 204 to 390 s where those told 32 took 371 to
/// 591 s. A run placed by a door sits in a scope held to the cores it
/// asked, so evaluating denser takes none of another run's.
const CORES_EACH: usize = 2;

/// The memory one evaluation is given room for: the heaviest chunk, ten VM
/// tests, peaked at 5.6 GiB.
const MEMORY_EACH: u64 = 6 << 30;

/// How many chunks to evaluate at once on a machine with these cores,
/// `busy` of them kept busy by other work, and this much memory
/// available. On a builder made for the run, as many as both have room
/// for, between `AT_ONCE` and `AT_ONCE_MOST`: an idle one of 32 cores
/// takes sixteen, one of 48 or more twenty-four. On the person's own machine,
/// `AT_ONCE` however much is free, since its cores are shared with
/// everything else there: on 7 November a run given room for four on a
/// 16-core machine with 35 GB free had three evaluating as its CPU
/// pressure reached 40%, nearly all of it theirs.
///
/// A builder is shared by the gates of every session on it, so the
/// places past `AT_ONCE_BESIDE_ANY` are counted from the cores left
/// idle: four gates on a builder of 96 cores would else take 96
/// evaluations between them and as many times `MEMORY_EACH`. A busy
/// builder still takes `AT_ONCE_BESIDE_ANY`, where its cores and memory
/// have room for them: fewer would only lengthen a gate the work beside
/// it already slows. What is busy is read once, as a run first asks, so
/// gates begun in the same seconds, before the evaluations of any are
/// under way, don't see each other and each take what an idle builder
/// gives.
pub fn at_once(cores: usize, busy: usize, available: u64, builder: bool) -> usize {
    if !builder {
        return AT_ONCE;
    }
    let by_memory = usize::try_from(available / MEMORY_EACH).unwrap_or(usize::MAX);
    let beside_any = (cores / CORES_EACH).min(AT_ONCE_BESIDE_ANY);
    let by_idle = (cores.saturating_sub(busy) / CORES_EACH).min(AT_ONCE_MOST);
    beside_any.max(by_idle).min(by_memory).max(AT_ONCE)
}

/// How many chunks this machine evaluates at once, by `at_once`, from its
/// cores, those of them `/proc/loadavg` says are busy and the memory
/// `/proc/meminfo` says is available, as a builder made for the run when
/// `builder` says so. A machine that says none of them gets `AT_ONCE`,
/// and the person's own is asked nothing of its load.
pub fn at_once_here(builder: bool) -> usize {
    let (cores, available) = room_here();
    let busy = if builder { busy_here() } else { 0 };
    at_once(cores, busy, available, builder)
}

/// How many chunks each of two evaluations side by side on a builder made
/// for the run takes at once: as many as half its cores, half of those
/// busy and half its memory available have room for, so together they
/// hold no more than the builder has room for. A run told 32 cores takes
/// eight each, and one told 64 sixteen each.
pub fn at_once_each_of_two_here() -> usize {
    let (cores, available) = room_here();
    at_once(cores / 2, busy_here() / 2, available / 2, true)
}

/// What names the file read in `/proc/meminfo`'s place.
const MEMINFO: &str = "CHANGED_CHECKS_MEMINFO";

/// What names the file read in `/proc/loadavg`'s place.
const LOADAVG: &str = "CHANGED_CHECKS_LOADAVG";

/// How many of this machine's cores other work keeps busy beside this
/// run, by `/proc/loadavg` as the run first asks: asked again it answers
/// the same, so a run's later evaluation doesn't count its earlier ones,
/// or the builds it began, as work beside it. `CHANGED_CHECKS_LOADAVG`
/// names the file read in its place, and is read for a run given its
/// cores too: what gave the cores then says the load of that share.
pub fn busy_here() -> usize {
    static BUSY: OnceLock<usize> = OnceLock::new();
    *BUSY.get_or_init(|| {
        let named = std::env::var_os(LOADAVG).map(PathBuf::from);
        let given = named.is_none() && cores_given(std::env::var(CORES).ok().as_deref()).is_some();
        let loadavg = named.unwrap_or_else(|| "/proc/loadavg".into());
        // A load that can't be read is none said, which `busy_beside`
        // counts as every core busy rather than none.
        let said = fs::read_to_string(loadavg).ok();
        busy_beside(given, said.as_deref())
    })
}

/// How many cores other work keeps busy beside a run, by `loadavg`, the
/// text of `/proc/loadavg` where it was read. None beside a run `given`
/// its cores by `CHANGED_CHECKS_CORES`: a door that places runs on a
/// machine gives each its share, so what the others keep busy is theirs
/// and no part of it. Every one where the load isn't said: a builder
/// that can't say what is busy takes no more than `AT_ONCE_BESIDE_ANY`,
/// as memory that can't be read gives the fewest.
fn busy_beside(given: bool, loadavg: Option<&str>) -> usize {
    if given {
        return 0;
    }
    loadavg.and_then(busy).unwrap_or(usize::MAX)
}

/// The cores `/proc/loadavg`'s text says are busy: the whole part of its
/// first figure, the last minute's mean, or what its fourth says runs
/// now, less the reader itself, where that is more, since a mean lags
/// work begun seconds ago; none where it opens with no figure.
fn busy(loadavg: &str) -> Option<usize> {
    let whole = loadavg.split(['.', ' ', '\n']).next()?;
    let mean: usize = whole.parse().ok()?;
    let now = loadavg
        .split_whitespace()
        .nth(3)
        .and_then(|running| running.split('/').next()?.parse::<usize>().ok())
        .map_or(0, |running| running.saturating_sub(1));
    Some(mean.max(now))
}

/// The cores `said`, what `CHANGED_CHECKS_CORES` holds, gives a run: a
/// whole number past none, and nothing where it is unset, empty or no
/// such number, which leaves the run this machine's cores and its load.
fn cores_given(said: Option<&str>) -> Option<usize> {
    said?.trim().parse().ok().filter(|cores| *cores > 0)
}

/// What gives the cores counted in this machine's place: those a run was
/// given of a machine it shares.
const CORES: &str = "CHANGED_CHECKS_CORES";

/// This machine's cores, and the bytes of memory `/proc/meminfo` says are
/// available, or none. `CHANGED_CHECKS_MEMINFO` names the file read in its
/// place and `CHANGED_CHECKS_CORES` gives the cores counted in the
/// machine's, so a run placed on a share of a machine takes that share's
/// room, and a test of what a machine has room for stands apart from the
/// machine it runs on.
pub fn room_here() -> (usize, u64) {
    let cores = cores_given(std::env::var(CORES).ok().as_deref())
        .unwrap_or_else(|| thread::available_parallelism().map_or(0, std::num::NonZero::get));
    let meminfo = std::env::var_os(MEMINFO).map_or_else(|| "/proc/meminfo".into(), PathBuf::from);
    let available = fs::read_to_string(meminfo)
        .ok()
        .and_then(|text| available(&text))
        .unwrap_or(0);
    (cores, available)
}

/// The bytes `/proc/meminfo`'s `MemAvailable` line says, or none.
fn available(meminfo: &str) -> Option<u64> {
    kib(meminfo, "MemAvailable:")
}

/// The bytes the line of `text` that begins with `field` gives in kB, as
/// `/proc`'s `meminfo` and a process's `status` say memory, or none.
pub fn kib(text: &str, field: &str) -> Option<u64> {
    let line = text.lines().find_map(|line| line.strip_prefix(field))?;
    let kib: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    kib.checked_mul(1024)
}

/// These bytes in GiB, to the tenth, as a run says memory.
pub fn gib(bytes: u64) -> String {
    let within = bytes & ((1 << 30) - 1);
    format!("{}.{}", bytes >> 30, (within * 10) >> 30)
}

/// How long a chunk that may not begin yet waits before asking again.
pub const WAIT_TO_BEGIN: std::time::Duration = std::time::Duration::from_secs(1);

/// What a check's name may hold beside letters and digits, so a name is
/// never read as Nix code.
const NAMED: [char; 4] = ['_', '.', '+', '-'];

/// How each check's derivation moved from the base to the working tree.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub broken: Vec<String>,
}

impl Comparison {
    /// Give each kind of move, named as a line of the report names it,
    /// with the checks that moved that way.
    pub fn kinds(&self) -> [(&'static str, &[String]); 4] {
        [
            ("added", &self.added),
            ("changed", &self.changed),
            ("removed", &self.removed),
            ("broken", &self.broken),
        ]
    }

    /// Give the checks worth building, added then changed, with or without
    /// the VM tests.
    pub fn to_build(&self, vm: bool) -> Vec<&str> {
        self.added
            .iter()
            .chain(&self.changed)
            .map(String::as_str)
            .filter(|name| vm || !is_vm_test(name))
            .collect()
    }
}

/// Compare each check's derivation at the base with the working tree's.
///
/// A check that stops evaluating is broken, not changed; one that starts
/// to evaluate again, or evaluates for the first time, has changed or been
/// added. One that never evaluated is named nowhere.
pub fn compare(before: &Derivations, after: &Derivations) -> Comparison {
    let mut comparison = Comparison::default();
    for (name, now) in after {
        match (before.get(name), now) {
            (None, Some(_)) => comparison.added.push(name.clone()),
            (Some(Some(_)), None) => comparison.broken.push(name.clone()),
            (Some(then), Some(_)) if then != now => comparison.changed.push(name.clone()),
            _ => {}
        }
    }
    comparison.removed = before
        .keys()
        .filter(|name| !after.contains_key(*name))
        .cloned()
        .collect();
    comparison
}

/// Whether the check named so is a VM test, as the flake names each one.
pub fn is_vm_test(name: &str) -> bool {
    name.starts_with("vm-")
}

/// What the check named so weighs in a chunk.
pub fn weight(name: &str) -> usize {
    if is_vm_test(name) { VM_TEST } else { 1 }
}

/// Split the names, in order, into chunks weighing at most `WEIGHT` each.
/// An evaluation cuts them by what its checks cost as well, where that
/// is known (`costs.rs`).
pub fn chunks(names: &[String]) -> Vec<&[String]> {
    let mut chunks = Vec::new();
    let (mut start, mut held) = (0, 0);
    for (at, name) in names.iter().enumerate() {
        if held + weight(name) > WEIGHT {
            chunks.push(&names[start..at]);
            (start, held) = (at, 0);
        }
        held += weight(name);
    }
    if start < names.len() {
        chunks.push(&names[start..]);
    }
    chunks
}

/// The order to begin these chunks in: those holding the most VM tests
/// first, the rest in their order. A chunk of ten VM tests took 105 to
/// 218 s to evaluate against 20 to 90 s for one of forty other checks
/// (13 November), yet the VM tests' names, and so their chunks, come last,
/// so each side waited on them after everything else. Begun first, a
/// side's median over that day's runs would have been 237 s, not 261.
/// Their weight can't tell them apart: ten VM tests weigh as forty checks.
pub fn begin_order(chunks: &[&[String]]) -> Vec<usize> {
    let vm_tests = |chunk: &[String]| chunk.iter().filter(|name| is_vm_test(name)).count();
    let mut order: Vec<usize> = (0..chunks.len()).collect();
    order.sort_by_key(|&at| std::cmp::Reverse(vm_tests(chunks[at])));
    order
}

/// Do `work` on each item, up to `at_once` at a time, answering in the
/// items' order, as [`each_at_once_in`] does beginning them in it.
pub fn each_at_once<T, R, E>(
    items: &[T],
    at_once: usize,
    may_begin: impl Fn() -> bool + Sync,
    work: impl Fn(&T) -> Result<R, E> + Sync,
) -> Result<Vec<R>, E>
where
    T: Sync,
    R: Send,
    E: Send,
{
    let begin: Vec<usize> = (0..items.len()).collect();
    each_at_once_in(items, &begin, at_once, may_begin, work)
}

/// Do `work` on each item, up to `at_once` at a time, beginning them in
/// `begin`'s order, which names each item's place once, and answering in
/// the items' order. Once one fails, no item not yet begun is begun, and
/// the first failure in the items' order among those begun is what the
/// run reports: an item earlier by order may never have begun.
///
/// Only one item at a time is sure to go: each further one begins only
/// while `may_begin` says so, and otherwise waits and asks again. So a run
/// always makes progress, one item at a time while memory stalls.
pub fn each_at_once_in<T, R, E>(
    items: &[T],
    begin: &[usize],
    at_once: usize,
    may_begin: impl Fn() -> bool + Sync,
    work: impl Fn(&T) -> Result<R, E> + Sync,
) -> Result<Vec<R>, E>
where
    T: Sync,
    R: Send,
    E: Send,
{
    debug_assert_eq!(begin.len(), items.len(), "begin names each item once");
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let done: Mutex<Vec<Option<Result<R, E>>>> = Mutex::new(items.iter().map(|_| None).collect());
    thread::scope(|scope| {
        for worker in 0..at_once.clamp(1, items.len().max(1)) {
            let (next, failed, done, work, may_begin) = (&next, &failed, &done, &work, &may_begin);
            scope.spawn(move || {
                while !failed.load(Ordering::Relaxed) {
                    // Every worker but the first waits for room to begin, and
                    // stops waiting once nothing is left for it.
                    if worker > 0 && !may_begin() {
                        if next.load(Ordering::Relaxed) >= items.len() {
                            break;
                        }
                        thread::sleep(WAIT_TO_BEGIN);
                        continue;
                    }
                    let Some(&at) = begin.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    let Some(item) = items.get(at) else {
                        break;
                    };
                    let answer = work(item);
                    failed.fetch_or(answer.is_err(), Ordering::Relaxed);
                    done.lock().unwrap_or_else(PoisonError::into_inner)[at] = Some(answer);
                }
            });
        }
    });
    // An item left unbegun after a failure has no answer, and the failure
    // before it is returned first.
    done.into_inner()
        .unwrap_or_else(PoisonError::into_inner)
        .into_iter()
        .flatten()
        .collect()
}

/// Give the Nix function taking a flake's checks to these ones'
/// derivations, or null for one that doesn't evaluate, so one broken check
/// is named rather than stopping the whole evaluation.
///
/// A name that could be read as Nix code rather than a name is refused.
pub fn selecting(names: &[String]) -> Result<String, String> {
    if let Some(name) = names.iter().find(|name| !is_name(name)) {
        return Err(format!("{name:?} isn't a check's name"));
    }
    let listed: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
    Ok(format!(
        "checks: builtins.mapAttrs (_: check: let tried = builtins.tryEval check.drvPath; \
         in if tried.success then tried.value else null) (builtins.intersectAttrs \
         (builtins.listToAttrs (map (name: {{ inherit name; value = null; }}) [{}])) checks)",
        listed.join(" ")
    ))
}

/// Whether the text could be a check's name and nothing more.
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || NAMED.contains(&letter))
}

/// Give the derivations kept at the path, or evaluate and keep them.
///
/// They're written beside the path and moved onto it, so a run stopped
/// halfway keeps nothing rather than half. Evaluating holds a lock beside
/// them, so a run that wants a commit another run is evaluating waits for
/// its result rather than evaluating it too: main moves between most
/// runs, and each new base cost every run that met it a whole evaluation.
pub fn kept(
    path: &Path,
    evaluate: impl FnOnce() -> Result<Derivations, String>,
) -> Result<Derivations, String> {
    let unreadable = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    if let Some(found) = read_kept(path)? {
        return Ok(found);
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| unreadable(&error))?;
    }
    let lock = fs::File::create(path.with_extension("lock")).map_err(|error| unreadable(&error))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => {
            // Said for as long as this run waits, so a keep that
            // evaluates the record doesn't give way to the gate it
            // keeps waiting (`gating::may_evaluate`).
            let _awaited = crate::gating::awaits(path);
            lock.lock().map_err(|error| unreadable(&error))?;
        }
        Err(fs::TryLockError::Error(error)) => return Err(unreadable(&error)),
    }
    if let Some(found) = read_kept(path)? {
        return Ok(found);
    }
    let _evaluating = crate::gating::evaluating(path);
    let found = evaluate()?;
    let writing = path.with_extension("writing");
    let text = serde_json::to_string(&found).map_err(|error| unreadable(&error))?;
    crate::whole::written(path, &writing, &text).map_err(|error| unreadable(&error))?;
    Ok(found)
}

/// What `kept` gives, and whether `evaluate` ran to give it, rather than
/// another run having kept it before its lock was taken.
pub fn kept_or_evaluated(
    path: &Path,
    evaluate: impl FnOnce() -> Result<Derivations, String>,
) -> Result<(Derivations, bool), String> {
    let mut ran = false;
    let found = kept(path, || {
        ran = true;
        evaluate()
    })?;
    Ok((found, ran))
}

/// The checks among `derivations` whose derivation takes `source`, the
/// flake's whole source, in, so its build may read any file though no trace
/// saw it read: `formatting`'s evaluation read 408 files on 12 November.
/// No record of reads may stand for one of these. The closure is transitive
/// on purpose: `formatting` takes the source in through treefmt's check, a
/// derivation it depends on, which `--referrers` alone wouldn't name.
/// A check naming the source's root by a path takes a copy of it in, as
/// [`copied`] says, which counts the same.
pub fn taking_whole<'a>(
    source: &str,
    derivations: &'a Derivations,
) -> Result<BTreeSet<&'a str>, String> {
    let copy = copied(source)?;
    let mut asked = vec!["--query", "--referrers-closure", source];
    // Nix refuses a path it doesn't hold, and none took a copy not made.
    if Path::new(&copy).exists() {
        asked.push(&copy);
    }
    let referring = crate::run("nix-store", &asked)?;
    let referring: BTreeSet<&str> = referring.lines().collect();
    Ok(derivations
        .iter()
        .filter(|(_, derivation)| {
            derivation
                .as_deref()
                .is_some_and(|it| referring.contains(it))
        })
        .map(|(name, _)| name.as_str())
        .collect())
}

/// The path Nix copies the source's root to when a file names it by a
/// path, as `src = ../..` in a folder's `checks.nix` does: one of its own,
/// named after the source's, made without reading a file a trace sees.
/// every-long-file-says-why took it so on 13 November, and its record said
/// it read no file, so a gate kept its base's derivation through a change.
fn copied(source: &str) -> Result<String, String> {
    let name = Path::new(source)
        .file_name()
        .map(|it| it.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{source} names no file"))?;
    let asked = ["store", "add", "--dry-run", "--name", &name, source];
    crate::run("nix", &crate::evaluating::pure(&asked))
}

/// Give the derivations kept at the path, or none when nothing is kept.
///
/// What can't be read as derivations is none kept, and goes: on 29
/// November a builder's copy cut short at 96 KiB failed every run based
/// on its commit in no time, and the train blamed the riders for it. It's
/// read as bytes, so a cut that splits a character is none kept too.
pub fn read_kept(path: &Path) -> Result<Option<Derivations>, String> {
    let unreadable = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
    match fs::read(path) {
        Ok(text) => Ok(serde_json::from_slice(&text)
            .inspect_err(|error| {
                eprintln!("{}, so it's evaluated again", unreadable(error));
                let _ = fs::remove_file(path);
            })
            .ok()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(unreadable(&error)),
    }
}

/// Give where a commit's derivations for a system are kept, under the
/// cache folder given.
pub fn keeping(cache: &Path, base: &str, system: &str) -> PathBuf {
    cache
        .join("changed-checks")
        .join(format!("{base}-{system}.json"))
}

/// The system to compare when none is named, from how many checks each
/// system has: the one with the most, since a repository may hold some on
/// one system alone, as core holds its checks about checks on Linux, and a
/// run on another machine compared only its own and passed over them.
/// This machine's own wins a tie, and stands when the flake names none.
pub fn busiest(counts: &BTreeMap<String, u64>, here: &str) -> String {
    let own = counts.get(here).copied().unwrap_or(0);
    counts
        .iter()
        .filter(|&(_, &count)| count > own)
        .max_by_key(|&(_, &count)| count)
        .map_or_else(|| here.to_owned(), |(system, _)| system.clone())
}

#[cfg(test)]
mod tests;
