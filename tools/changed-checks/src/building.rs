//! Building the checks a run named: which still need building, and
//! building them on the lent builder while one stands, or here.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use crate::checks::Derivations;
use crate::quarantine::{self, Held};
use crate::there::{self, Sent};
use crate::{offload_dir, run, state};

mod beneath;
mod compared;
mod nix;
mod once_more;

use compared::Outcome;
pub use nix::Unbuilt;

/// The seconds a check built here may print nothing before Nix fails it,
/// as nix-offload's `there` gives every build it sends. A build here goes
/// to the standing builders too, which a hung one would otherwise hold,
/// with every run waiting on it, for good. An hour is chosen wide, so a
/// check that's only slow isn't failed.
const SILENT_LONGEST: &str = "3600";

/// How long nix-store is given to say which paths the store holds. On
/// 6 December it answered of 152 derivations in 0.19 s and then 0.08 s
/// on an idle machine; a gate asks beside its VM tests' evaluation,
/// where nobody has timed it, so the limit is a hundred times that.
/// Past it the store isn't answering. The build after it may then wait
/// on the same store with nothing said, as `nix path-info` did that day
/// on a socket that listened and never answered, so the line saying
/// the store couldn't be asked is the one word its reader gets.
const ANSWERS_WITHIN: Duration = Duration::from_secs(20);

/// How long a nix-store ended for not answering is given to be gone.
const REAPED_WITHIN: Duration = Duration::from_secs(1);

/// The most checks named in one line of those built from the flake for
/// how their derivations are written.
const NAMED_AT_MOST: usize = 8;

/// Set on the far side's run to the checks that passed at its commit
/// already, which it builds none of again (`passed_at` says how).
const PASSED: &str = "CHANGED_CHECKS_PASSED";

/// Those of the checks a comparison moved that `passed` doesn't say passed
/// at the commit already, saying of each it leaves out, when building, that
/// it isn't built again.
pub fn unpassed(
    moved: &[&str],
    passed: &[String],
    commit: Option<&str>,
    building: bool,
) -> Vec<String> {
    moved
        .iter()
        .copied()
        .filter(|name| {
            let already = passed.iter().any(|check| check == name);
            if already && building {
                let short = commit.and_then(|commit| commit.get(..12));
                eprintln!(
                    "changed-checks: {name} passed at {} already, so it isn't built again",
                    short.unwrap_or_default()
                );
            }
            !already
        })
        .map(str::to_owned)
        .collect()
}

/// A build of the checks a run named: how many, how long it took, and how
/// it ended.
pub struct Built {
    pub checks: usize,
    pub took: Duration,
    pub sent: Sent,
}

/// How many checks main quarantines are built at once, each alone. On 30
/// November one gate built five of them one after another, for 27 of its
/// 39 minutes, while the builder had room for all five.
const ALONE_AT_ONCE: usize = 6;

/// Build `targets`, each that main quarantines alone after the rest, from
/// the derivations `after` evaluated for them in a tree that was `commit`,
/// if it was a commit, the base's being `before`. They're built beside each
/// other, `ALONE_AT_ONCE` at a time, after the rest, so what they share is
/// built once by then. A quarantined check's failure blocks nothing unless
/// its entry names subtests and its log names a failure outside them, or
/// none at all.
pub fn built(
    flake: &str,
    commit: Option<&str>,
    system: &str,
    held: &[Held],
    targets: &[String],
    (before, after): (&Derivations, &Derivations),
) -> Result<Built, Unbuilt> {
    let began = Instant::now();
    let (quarantined, blocking): (Vec<&str>, Vec<&str>) = targets
        .iter()
        .map(String::as_str)
        .partition(|name| quarantine::find(held, name).is_some());
    let mut sent = Sent {
        passed: true,
        there: false,
        bytes: None,
        failed: BTreeSet::new(),
        uncompared: false,
    };
    let kept = Kept {
        targets: targets.iter().map(String::as_str).collect(),
        after,
        before,
        commit,
        asked: OnceLock::new(),
        rested: OnceLock::new(),
    };
    if !blocking.is_empty() {
        sent = build(flake, system, &blocking, &kept)?;
    }
    // The first build alone that never began (`nix.rs`) of a check main
    // excuses only some failures of: what it comes to isn't known.
    let mut unbegun = None;
    for (name, alone) in each_alone(flake, system, &quarantined, &kept)? {
        let entry = quarantine::find(held, name);
        let alone = match alone {
            Ok(alone) => alone,
            Err(never) => {
                let nothing = BTreeSet::new();
                // Main excuses whatever such a check comes to.
                if let Some(entry) = entry.filter(|entry| entry.excuses(&nothing)) {
                    let why = entry.said(&nothing);
                    eprintln!(
                        "changed-checks: {name}'s build never began, but {why}, so it blocks \
                         nothing"
                    );
                } else {
                    unbegun.get_or_insert(never);
                }
                continue;
            }
        };
        if let Some(entry) = entry.filter(|_| !alone.passed) {
            if entry.excuses(&alone.failed) {
                let why = entry.said(&alone.failed);
                eprintln!("changed-checks: {name} failed, but {why}, so it blocks nothing");
            } else {
                let unlisted = entry.unlisted(&alone.failed);
                let which = if alone.uncompared {
                    "a build this run can't hold to what it compared".to_owned()
                } else if unlisted.is_empty() {
                    "no test its log names".to_owned()
                } else {
                    unlisted.join(", ")
                };
                eprintln!(
                    "changed-checks: {name} failed in {which}, which main's quarantine doesn't \
                     excuse, so it blocks"
                );
                sent.passed = false;
            }
        }
        sent.there |= alone.there;
        // Each build there sent its own, so the run sent them all.
        sent.bytes = match (sent.bytes, alone.bytes) {
            (Some(before), Some(now)) => Some(before + now),
            (before, now) => before.or(now),
        };
    }
    // A run that failed is failed whatever a check never begun comes to;
    // one that didn't is asked again, for that check.
    if let Some(never) = unbegun.filter(|_| sent.passed) {
        return Err(never);
    }
    Ok(Built {
        checks: targets.len(),
        took: began.elapsed(),
        sent,
    })
}

/// Build each of `names` alone, so a failure is known for the check it
/// was, `ALONE_AT_ONCE` beside each other, and say how each ended in the
/// order named. A build that can't be run ends it once those beside it
/// have, so no later one is sent for a run that has already failed, and
/// none is sent after one that never began.
fn each_alone<'a>(
    flake: &str,
    system: &str,
    names: &[&'a str],
    kept: &Kept,
) -> Result<Vec<Alone<'a>>, String> {
    let mut ended: Vec<Alone<'a>> = Vec::new();
    let never = |(_, one): &Alone| matches!(one, Err(Unbuilt::Unbegun { .. }));
    for some in names.chunks(ALONE_AT_ONCE) {
        // Nowhere had room for one of the last, so none of these is
        // sent to wait as long for the same word.
        if ended.iter().any(never) {
            let unsent = |name: &&'a str| (*name, Err(Unbuilt::unsent()));
            ended.extend(some.iter().map(unsent));
            continue;
        }
        let these = std::thread::scope(|scope| {
            let started: Vec<_> = some
                .iter()
                .map(|name| scope.spawn(move || build(flake, system, &[name], kept)))
                .collect();
            // Every one is joined, so none outlives the scope, before the
            // first that couldn't be run ends the rest. One that never
            // began says nothing of the rest, and ends none.
            let joined: Vec<_> = started
                .into_iter()
                .map(|one| {
                    one.join()
                        .unwrap_or_else(|_| Err(Unbuilt::Broke(PANICKED.to_owned())))
                })
                .collect();
            let run = |one| match one {
                Err(Unbuilt::Broke(why)) => Err(why),
                ended => Ok(ended),
            };
            joined.into_iter().map(run).collect::<Result<Vec<_>, _>>()
        })?;
        ended.extend(some.iter().copied().zip(these));
    }
    Ok(ended)
}

/// A run's targets and the derivations evaluated for them, and which of
/// those the store holds: asked of it by the first build made here and
/// only then, once a run however many builds it makes. Each check main
/// quarantines is built by a build of its own, six beside each other,
/// and a store refuses connections just when many runs are live.
struct Kept<'a> {
    targets: Vec<&'a str>,
    after: &'a Derivations,
    /// The base's derivations, and what the store says they rest on,
    /// asked once a run by the first build to want it (`beneath`).
    before: &'a Derivations,
    rested: OnceLock<beneath::Rested>,
    /// The commit the tree was when the run compared it, if it was one.
    commit: Option<&'a str>,
    asked: OnceLock<Asked<'a>>,
}

/// What asking the store of a run's derivations came to (`asked`), by
/// the check each is of.
#[derive(Debug, Default, PartialEq)]
struct Asked<'a> {
    /// Those to build from their derivations, each with it.
    held: BTreeMap<&'a str, &'a str>,
    /// Those whose derivation is a file the store says it doesn't hold.
    lacked: BTreeMap<&'a str, &'a str>,
    /// Those whose derivation isn't written as a path in the store's
    /// folder.
    elsewhere: BTreeSet<&'a str>,
    /// Those whose derivation is written there where no file is.
    gone: BTreeSet<&'a str>,
}

impl<'a> Kept<'a> {
    /// What the store said of the run's derivations, asked by the
    /// first build here to want it.
    fn asked(&self) -> &Asked<'a> {
        self.asked
            .get_or_init(|| asked(&self.targets, self.after, &stores_folder()))
    }

    /// The derivation the run compared for each of `targets`, which a
    /// build asked what it built is held to (`compared`), letter for
    /// letter: Nix names a derivation as its evaluation wrote it,
    /// wherever the store's folder is.
    fn compared<'t>(&self, targets: &[&'t str]) -> Vec<(&'t str, &'a str)> {
        let compared = |name: &&'t str| Some((*name, self.after.get(*name)?.as_deref()?));
        targets.iter().filter_map(compared).collect()
    }

    /// The word Nix is given to build each of `targets` from: its
    /// derivation where the store was found to hold it, and otherwise
    /// the flake, why being said here, by the build that builds it, so
    /// nothing is said of a check the lent builder built.
    ///
    /// The store was asked when the first build here began, and a check
    /// built alone is built once that build has ended, minutes on. A
    /// derivation only evaluated has no root, so a store that collects
    /// beside a build removes it, file and all: the file is looked for
    /// again here, which waits on no daemon. The look is a moment
    /// before Nix reads the file, and tells nothing of what the store
    /// holds by then: what gets by it is `once_more`'s to read.
    fn words(&self, flake: &str, system: &str, targets: &[&str]) -> Vec<String> {
        let asked = self.asked();
        let elsewhere: Vec<&str> = targets
            .iter()
            .copied()
            .filter(|name| asked.elsewhere.contains(name))
            .collect();
        if !elsewhere.is_empty() {
            eprintln!("changed-checks: {}", named(ELSEWHERE, &elsewhere));
        }
        let there = |name: &&str| asked.held.get(name).copied().filter(|file| is_a_file(file));
        // One that was no file when the store was asked, as a tree
        // evaluated by an earlier run may hold after a collection, and
        // one gone since, are said alike.
        let gone: Vec<&str> = targets
            .iter()
            .copied()
            .filter(|name| match asked.held.get(name) {
                Some(_) => there(name).is_none(),
                None => asked.gone.contains(name),
            })
            .collect();
        if !gone.is_empty() {
            eprintln!("changed-checks: {}", named(NO_FILE, &gone));
        }
        let word = |name: &&str| {
            if let Some(derivation) = asked.lacked.get(name) {
                eprintln!(
                    "changed-checks: {name}'s derivation {derivation} is a file the store says \
                     it doesn't hold, so {name} is built from the flake"
                );
            }
            match there(name) {
                Some(derivation) => format!("{derivation}^*"),
                None => from_the_flake(flake, self.commit, system, name),
            }
        };
        targets.iter().map(word).collect()
    }
}

/// What is said of checks built from the flake for how their
/// derivations are written.
const ELSEWHERE: &str =
    "built from the flake, as their derivations aren't written as paths in the store's folder";

/// What is said of checks built from the flake for their derivations
/// being no files, whether when the store was asked or since.
const NO_FILE: &str = "built from the flake, as no file is where their derivations are written";

/// Whether `path` is a file of its own: a link is none, since the
/// store follows one and answers of what it points at, under a name
/// nobody asked of.
fn is_a_file(path: &str) -> bool {
    fs::symlink_metadata(path).is_ok_and(|found| found.is_file())
}

/// The word that builds the check `name` of `flake` for `system` from
/// the flake: at `commit`, where the tree was that commit when the run
/// compared it. A flake's word reads the tree as it stands when Nix
/// evaluates it, and a check built alone, or once more, is evaluated
/// minutes to an hour after the comparison: pinned, what is built is
/// what was compared, and every flake word of one build names one
/// tree. A tree with changes no commit holds can only be built as it
/// stands.
fn from_the_flake(flake: &str, commit: Option<&str>, system: &str, name: &str) -> String {
    match commit {
        Some(commit) => format!("{flake}?rev={commit}#checks.{system}.{name}"),
        None => format!("{flake}#checks.{system}.{name}"),
    }
}

/// The line saying `what` of `checks`, `NAMED_AT_MOST` of them named
/// and how many more. Their names are held to a name's letters; a
/// derivation is said by `compared`, cleaned and cut short, and whole
/// of one the store lacks (`Kept::words`), which is written as a path
/// (`written_as_a_path`) and so holds no control character.
fn named(what: &str, checks: &[&str]) -> String {
    let named = &checks[..checks.len().min(NAMED_AT_MOST)];
    let and_more = match checks.len() - named.len() {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("{what}: {}{and_more}", named.join(", "))
}

/// The line saying the store couldn't be asked of `count` derivations,
/// and `why`. It is said of those asked of, some of which the lent
/// builder may build, so it promises a build of none.
fn unasked(count: usize, why: &str) -> String {
    let of = match count {
        1 => "whether it holds the one derivation kept as a file, so that is built from its \
              file if it is built here"
            .to_owned(),
        many => format!(
            "which of the {many} derivations kept as files it holds, so each built here is \
             built from its file"
        ),
    };
    format!("the store couldn't be asked {of}: {why}")
}

/// A check built alone and how its build ended, or that it never began.
type Alone<'a> = (&'a str, Result<Sent, Unbuilt>);

/// What is said of a check built alone whose build panicked.
const PANICKED: &str = "a quarantined check's build panicked";

/// Build `targets` on the lent builder while one stands, and otherwise
/// here, each from the derivation `kept` has for it.
fn build(flake: &str, system: &str, targets: &[&str], kept: &Kept) -> Result<Sent, Unbuilt> {
    if there::lent(&offload_dir()) {
        let journal = state().join("nix-offload/there.jsonl");
        let published = published(kept.commit);
        match published.and_then(|fetched| there::build(&fetched, system, targets, &journal)) {
            Ok(sent) => return Ok(sent),
            Err(why) => eprintln!("changed-checks: building here, since {why}"),
        }
    }
    // Each check is built from the derivation just evaluated, so no
    // evaluator runs beside the builds: one holds its whole heap until its
    // last build ends, 1.4 to 4 GiB through a VM test. A derivation the
    // store says it doesn't hold, collected since or never registered,
    // is built from the flake, as before.
    let words = kept.words(flake, system, targets);
    // A flake's word no commit pins reads the tree as it stands by
    // now, so a build that carries one is asked which derivations it
    // built, and held to those the run compared (`compared`).
    let read = compared::as_it_stands(kept.commit, targets, &words);
    let first = nix::build(&words, !read.is_empty())?;
    beneath::counted(&first.said, kept);
    let mut failed = first.failed;
    let ended = if first.passed {
        compared::passed(&read, kept.compared(targets), &first.named)
    } else {
        // What Nix couldn't obtain from a file handed it, or what ended
        // red where the base's checks rest on it, is built once more,
        // and no more than once (`once_more`).
        let failing = once_more::Failed {
            flake,
            system,
            commit: kept.commit,
            targets,
            words: &words,
            compared: kept.compared(targets),
            read: &read,
        };
        failing.ended(&first.errors, &first.said, kept, &mut failed)?
    };
    // The log of a build that isn't met, or that failed reading a
    // tree no commit pins, may be of a derivation the run never
    // compared: a test it names as failed is no known failure of the
    // check compared, so none is left for a quarantine entry to excuse.
    if ended == Outcome::Unknown {
        failed.clear();
    }
    Ok(Sent {
        passed: ended == Outcome::Passed,
        there: false,
        bytes: None,
        failed,
        uncompared: ended == Outcome::Unknown,
    })
}

/// What the store says of the derivations `after` has for `targets`.
/// One is built from its derivation where that is written as a path in
/// `store`, the store's folder, its file is there, and the store
/// doesn't say it lacks it. On 6 December a gate ended red
/// with no build failed: Nix was asked to build a derivation by its
/// path, said it didn't know how to build that path, built the other 151
/// of 152, and ended "failed to obtain derivation of" it. A file in the
/// store's folder isn't a path the store holds, so the store is asked,
/// once, which of the files that are there it doesn't hold, and each it
/// names is built from the flake, which the build that builds it says.
///
/// A derivation not written as a path in the store's folder is asked
/// of nowhere and built from the flake, its check named: one outside
/// the store fails nix-store's whole ask, one within a path the store
/// holds is answered of as that path, and one spelled otherwise is
/// answered of under the store's spelling, which matches no word asked.
///
/// A store that couldn't be asked has said nothing of any of them, so
/// each file is taken at its word, as before the store was asked at
/// all, and why is said once. Building them from the flake would put
/// every check of a gate in one evaluator, past the chunks and the
/// memory guard an evaluation is held to, and a store refuses
/// connections just when many runs are live.
fn asked<'a>(targets: &[&'a str], after: &'a Derivations, store: &Path) -> Asked<'a> {
    let mut asked = Asked::default();
    for name in targets {
        let Some(derivation) = after.get(*name).and_then(Option::as_deref) else {
            continue;
        };
        if !written_as_a_path(derivation) || Path::new(derivation).parent() != Some(store) {
            asked.elsewhere.insert(*name);
        } else if is_a_file(derivation) {
            asked.held.insert(*name, derivation);
        } else {
            asked.gone.insert(*name);
        }
    }
    if asked.held.is_empty() {
        return asked;
    }
    let all: Vec<&str> = asked.held.values().copied().collect();
    match unheld(&all) {
        Ok(unheld) => {
            let (lacked, held) = std::mem::take(&mut asked.held)
                .into_iter()
                .partition(|(_, derivation)| unheld.contains(*derivation));
            (asked.lacked, asked.held) = (lacked, held);
        }
        Err(why) => eprintln!("changed-checks: {}", unasked(all.len(), &why)),
    }
    asked
}

/// The folder Nix takes for its store: the one `NIX_STORE_DIR` names,
/// which Nix reads, and otherwise `/nix/store`. It isn't read off the
/// derivations' words, which the flake a run evaluates chooses: one
/// that wrote most of them in a folder of its own would have its files
/// there asked of and built by their paths. Where Nix is told of
/// another store some other way, each derivation is taken for one
/// outside it and its check built from the flake, named.
fn stores_folder() -> PathBuf {
    folder_named(env::var_os("NIX_STORE_DIR"))
}

/// The store's folder where `NIX_STORE_DIR` holds `named`: that
/// folder, and `/nix/store` where it holds none or nothing.
fn folder_named(named: Option<OsString>) -> PathBuf {
    named
        .filter(|folder| !folder.is_empty())
        .map_or_else(|| PathBuf::from("/nix/store"), PathBuf::from)
}

/// Whether `derivation` is written as a derivation's path in a store
/// is: from the root, ending `.drv`, in the letters a store path is
/// made of, each folder on the way named and none `.` or `..`. The
/// flake a run evaluates chooses the word, so one written otherwise is
/// never looked for under the folder the run is in, given to nix-store,
/// which reads one beginning `-` as an option and answers of one
/// spelled with `//` or `..` under another spelling, or said in the
/// log, where an escape in one would reach its reader's terminal. Its
/// check is built from the flake.
fn written_as_a_path(derivation: &str) -> bool {
    let letters = derivation
        .bytes()
        .all(|letter| letter.is_ascii_alphanumeric() || b"+-._?=/".contains(&letter));
    let named = Path::new(derivation).extension() == Some(OsStr::new("drv"));
    let spelled = derivation
        .split('/')
        .skip(1)
        .all(|part| !["", ".", ".."].contains(&part));
    derivation.starts_with('/') && named && letters && spelled
}

/// Those of `paths` the store says it doesn't hold, or why it couldn't
/// be asked. Told to print them, nix-store names them and ends well, so
/// a run that ends otherwise never answered: without that word nix
/// 2.35.6 fails alike for a path it doesn't hold and a store it can't
/// reach. It takes an option that sets one of Nix's settings anywhere
/// among its words until a `--`, which ends them.
fn unheld(paths: &[&str]) -> Result<BTreeSet<String>, String> {
    let mut asking = Command::new("nix-store");
    asking
        .args(["--check-validity", "--print-invalid", "--"])
        .args(paths)
        .stdin(Stdio::null());
    asked_only(answered(within(asking, ANSWERS_WITHIN))?, paths)
}

/// What `command` says and how it ends, if it ends within `limit`: past
/// that it is ended, and the error says it didn't answer. A store that
/// takes a connection and never answers would otherwise hold the run
/// before any build, with nothing said; the file test the ask took the
/// place of could never wait on a daemon. What it says isn't bounded:
/// nix-store names only paths it was asked of.
fn within(mut command: Command, limit: Duration) -> io::Result<Output> {
    let child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    heard_within(child, limit)
}

/// What `child`, started with both it says piped, says and how it ends
/// within `limit` of now. Apart from its start, so a case can begin the
/// limit once its child is where the case wants it: a machine running a
/// gate takes its own time to start one.
fn heard_within(mut child: Child, limit: Duration) -> io::Result<Output> {
    // Each is read as it's written, so a child that says much never
    // waits on a full pipe while this waits on the child.
    let (stdout, stderr) = (whole(child.stdout.take()), whole(child.stderr.take()));
    let by = Instant::now() + limit;
    let mut ended = None;
    let status = loop {
        if ended.is_none() {
            ended = match child.try_wait() {
                Ok(ended) => ended,
                Err(error) => {
                    end(&mut child);
                    return Err(error);
                }
            };
        }
        // A child of its own can hold its pipes open past its end, so
        // the limit is on all it says as well as on how long it runs.
        if let Some(ended) = ended.filter(|_| stdout.is_finished() && stderr.is_finished()) {
            break ended;
        }
        if Instant::now() >= by {
            let seconds = limit.as_secs_f64();
            // One that ended has nothing left to end: what it started
            // isn't this run's to end, and it is said as it is.
            let why = if ended.is_some() {
                format!(
                    "nix-store ended, but what it started held what it said open past {seconds} s"
                )
            } else {
                end(&mut child);
                format!("nix-store didn't answer within {seconds} s")
            };
            return Err(io::Error::new(io::ErrorKind::TimedOut, why));
        }
        thread::sleep(Duration::from_millis(10));
    };
    Ok(Output {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// Ends `child` and reaps it, given `REAPED_WITHIN` to go: a process in
/// a read the kernel won't break off, as of a store on a stalled disk,
/// takes no signal until the read ends, and a wait on it with no limit
/// would hold the run past the limit it was ended for.
fn end(child: &mut Child) {
    let _ = child.kill();
    let by = Instant::now() + REAPED_WITHIN;
    while Instant::now() < by && matches!(child.try_wait(), Ok(None)) {
        thread::sleep(Duration::from_millis(10));
    }
}

/// All `pipe` is written, read beside whoever waits on its writer.
fn whole<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut said = Vec::new();
        if let Some(mut pipe) = pipe {
            // What was read before a pipe failed is what was said.
            let _ = pipe.read_to_end(&mut said);
        }
        said
    })
}

/// What nix-store's run came to: the paths it named, where it ended
/// well, and otherwise why the store was never asked, in the line it
/// said so in or by how it ended. Its own line begins "error:", as a
/// failed build's last line does, so it is given without that, to be
/// said within a line of changed-checks' own: a reader of a red takes
/// each line beginning so for Nix's word on the build. An error with a
/// trace begins with an "error:" of no words and gives its reason on a
/// later one, set in from the margin, so the first with words is read.
fn answered(ran: io::Result<Output>) -> Result<BTreeSet<String>, String> {
    let ran = ran.map_err(|error| match error.kind() {
        io::ErrorKind::TimedOut => error.to_string(),
        _ => format!("nix-store couldn't be run: {error}"),
    })?;
    if ran.status.success() {
        let named = String::from_utf8_lossy(&ran.stdout);
        return Ok(named.lines().map(str::to_owned).collect());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    let why = said
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("error:"))
        .map(str::trim)
        .find(|why| !why.is_empty());
    Err(why.map_or_else(
        || format!("nix-store ended with {}", ran.status),
        |why| format!("nix-store said: {why}"),
    ))
}

/// `named`, the paths nix-store said the store doesn't hold, if each
/// was asked of. It names a path as the store spells it, so a name that
/// wasn't asked of is of a path asked under another spelling, and what
/// the store said of the paths that were asked isn't known.
fn asked_only(named: BTreeSet<String>, asked: &[&str]) -> Result<BTreeSet<String>, String> {
    if named.iter().all(|path| asked.contains(&path.as_str())) {
        Ok(named)
    } else {
        Err("nix-store named a path it wasn't asked of".to_owned())
    }
}

/// What a build here asks for: the standing builders, where the machine
/// has them. Those are never offered to every build, since they may be
/// machines only public code may reach; core.nix's checks are public code
/// with public inputs alone, which `stands-alone` holds, so they may go
/// there.
///
/// Where the machine has a door to them, the build goes through it, and
/// root's daemon behind it names root's own list of them: an account Nix
/// doesn't trust can't name builders, and one it does could name any. Only
/// without one does the build name the list itself, which Nix heeds only
/// from a trusted account.
pub fn standing() -> Vec<String> {
    let door = standing_door();
    if door.exists() {
        return vec!["--store".to_owned(), format!("unix://{}", door.display())];
    }
    let with_standing = offload_dir().join("machines-with-standing");
    if with_standing.exists() {
        vec![
            "--builders".to_owned(),
            format!("@{}", with_standing.display()),
        ]
    } else {
        Vec::new()
    }
}

/// The door nix-offload's NixOS module opens to the standing builders:
/// `NIX_OFFLOAD_STANDING_DOOR`, or /run/nix-offload-standing.sock.
fn standing_door() -> PathBuf {
    env::var_os("NIX_OFFLOAD_STANDING_DOOR").map_or_else(
        || PathBuf::from("/run/nix-offload-standing.sock"),
        PathBuf::from,
    )
}

/// The flake a builder can fetch what the run compared from by itself:
/// `compared`, the commit the tree was when the run compared it, from
/// origin, where origin has it. Otherwise why not, since then only
/// this machine has what's built.
///
/// The commit sent is the run's own and never the tree's of the
/// moment: a check built alone is built minutes to an hour after the
/// comparison, and a checkout that moved meanwhile once sent the
/// builder a commit the run never compared, under the names the
/// comparison chose. The run evaluated at that commit and the builder
/// fetches it from origin, so where the checkout has gone since bears
/// on neither, and a checkout worked in while a run goes still spares
/// this machine the build. Only a tree that had changes when compared,
/// which no commit holds, is built here.
pub fn published(compared: Option<&str>) -> Result<String, String> {
    let Some(commit) = compared else {
        return Err(
            "the working tree differed from its commit when this run compared it".to_owned(),
        );
    };
    let short = commit.get(..12).unwrap_or(commit);
    let on = run(
        "git",
        &["branch", "-r", "--contains", commit, "--list", "origin/*"],
    )?;
    if on.is_empty() {
        return Err(format!(
            "origin doesn't have {short}; push it to build there"
        ));
    }
    let url = run("git", &["remote", "get-url", "origin"])?;
    Ok(there::fetched(&url, commit))
}

/// Which checks, by name, `CHANGED_CHECKS_PASSED` says passed at `commit`,
/// the working tree's when it's clean: its commit, then each name. A
/// check that passed at a commit passes there again, so nix-offload, which
/// keeps what passed wherever it was built, says so when it sends a run;
/// told of another commit, or of a tree with changes, it names none.
pub fn passed_at(commit: Option<&str>) -> Vec<String> {
    let told = env::var(PASSED).unwrap_or_default();
    let mut words = told.split_whitespace();
    match (words.next(), commit) {
        (Some(told), Some(commit)) if told == commit => words.map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

/// The working tree's commit, when nothing in it differs from the commit
/// in what Nix reads: no file git tracks, or has been told of, changed.
pub fn clean_commit() -> Result<Option<String>, String> {
    let changed = run("git", &["status", "--porcelain", "--untracked-files=no"])?;
    if !changed.is_empty() {
        return Ok(None);
    }
    run("git", &["rev-parse", "HEAD"]).map(Some)
}

#[cfg(test)]
mod tests;
