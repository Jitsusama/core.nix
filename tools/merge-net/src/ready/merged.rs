//! What `ready` weighs at the merge itself. A head behind main merges as
//! it stands where main moved none of its files, on the pass at its own
//! tree. A check that judges the whole tree is moved by every change,
//! though, and that pass doesn't speak for it: on 7 December two changes,
//! each under the held count of repeated lines, merged within minutes of
//! each other, and main counted 10753 against the 10750 it is held at.
//! So the checks `at-the-merge.txt` names are built at what the head
//! lands as: itself where it holds main, else the commit merging it into
//! main makes, written to the repository and named by no ref.
//!
//! They are built on the machine `ready` is asked on, by the checkout's
//! own flake at that commit: a builder elsewhere couldn't fetch a commit
//! nothing has pushed. The list holds only checks that read the tree's
//! text, the names of the flake's checks, or the text of a locked input,
//! so each builds in seconds once that input is in the store,
//! and one already built at the same
//! tree on this machine builds nothing. On 7 December the five took
//! under three seconds at a commit nix hadn't read, the evaluation
//! holding 270 MB, from a clone and from a linked tree alike; where the
//! store lacks code-health, which two of them run, it is built first.
//!
//! A machine that doesn't build for the checks' system weighs nothing
//! and says so: a Mac asked `ready` would otherwise refuse every head
//! for a builder it lacks. A check the merge doesn't have is said and
//! passed over, so a change that renames or drops one can land with the
//! program main builds. Every other way the build fails refuses the
//! head, and the refusal's last line says what to do on its own, since
//! lock-follows keeps only that line. A builder's failure has the same
//! checks built once more first, at the merge and at main alike, each
//! build under the limit anew (`ready/merged/again.rs`). Where the
//! build ended by itself main is then built too: a check that fails there as well is main's
//! own red, which holds no head (`ready/merged/red.rs`), and a head
//! that fails nothing else, and that the same way, merges, with main's
//! red named. A build
//! stopped at its limit, ended by a signal or never begun says nothing
//! of the checks: it isn't followed by one at main, which would end
//! the same way, and a main whose own build ends so is said as unknown,
//! not as failing them.
//!
//! Where an earlier pass speaks for the head and main has since moved
//! what it read, the checks that pass named are built in the same
//! build, in place of a run at a head that took main in (`overlap.rs`),
//! on a machine that builds its own checks alone: there the store
//! holds what the pass built, so a check main's moves left alone builds
//! nothing. One they reach is built, a package or a machine's
//! evaluation among them, which the list above never holds, and can
//! take minutes. The build's limit grows with what it is asked for:
//! on 7 December a change to a crate nearly every other reads had 387
//! checks named, the fifteen minutes a handful needs stopped it three
//! times in an hour, and each stop cost its writer a gate at a head
//! that took main in, while main moved again. The limit is the whole
//! build's, however many nix build it in parts (`merged/parts.rs`): a
//! part begun late has what is left of it. A build stopped at its
//! limit keeps each check it finished, and asking again goes on from
//! there while main stands; one check that alone outlasts the limit
//! never ends here, and its refusal says the other way: a head that
//! takes main in is gated where a gate builds.

use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::state::short;
use crate::{SYSTEM, git, git_at};

/// The checks built at the merge, as `at-the-merge.txt` lists them.
const AT_THE_MERGE: &str = include_str!("../../at-the-merge.txt");

/// Who and when the commit of a merge is said to be made by. Each is
/// fixed, so the same head merged into the same main is the same commit
/// however often it is asked of, and nix reads it once.
const MADE: [(&str, &str); 6] = [
    ("GIT_AUTHOR_NAME", "merge-net"),
    ("GIT_AUTHOR_EMAIL", "merge-net@localhost"),
    ("GIT_AUTHOR_DATE", "2000-01-01T00:00:00Z"),
    ("GIT_COMMITTER_NAME", "merge-net"),
    ("GIT_COMMITTER_EMAIL", "merge-net@localhost"),
    ("GIT_COMMITTER_DATE", "2000-01-01T00:00:00Z"),
];

/// How many of a failed build's last lines are said.
const SAID: usize = 15;

/// How long a build may take at the least, in seconds, before it is
/// stopped: the checks that judge the whole tree take seconds, and
/// code-health built first takes minutes, so one of those alone past
/// fifteen waits on something that isn't coming.
const AT_LEAST: u64 = 900;

/// The seconds a build is allowed for each check it is asked for. It
/// was nine: on 7 December a gate's builds of 27 checks took 185 and
/// 235 s, each with its crate compiled first. On 8 December a head's
/// 74 checks, a dozen sets of the launcher's cases on a compositor
/// among them, were stopped at their 900 s in two asks running, four
/// nix at once on a machine with load to spare, each stop saying
/// nothing of the checks still building. A
/// limit is there to end a nix that waits on what isn't coming, and
/// one that ends a build under way costs more than it saves.
const EACH: u64 = 30;

/// How long a build may take at the most, in seconds: past an hour a
/// gate at a head that took main in is done sooner.
const AT_MOST: u64 = 3600;

/// How long a build of `checks` checks may take, in seconds, before it
/// is stopped.
fn within(checks: usize) -> u64 {
    u64::try_from(checks)
        .unwrap_or(u64::MAX)
        .saturating_mul(EACH)
        .clamp(AT_LEAST, AT_MOST)
}

/// How `timeout` ends when it stopped what it ran, and when it had to
/// kill it ten seconds on.
pub(super) const STOPPED: [i32; 2] = [124, 137];

/// How `timeout` ends when nix never ran: it failed itself, or found
/// nix and couldn't run it, or found none.
pub(super) const UNRUN: [i32; 3] = [125, 126, 127];

/// The checks built at the merge.
fn checks() -> Vec<&'static str> {
    named_in(AT_THE_MERGE)
}

/// The checks `list` names: each line that isn't blank or a comment.
fn named_in(list: &str) -> Vec<&str> {
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

/// Whether this machine builds the checks' system, so weighs a merge.
pub fn builds_here() -> bool {
    use std::env::consts::{ARCH, OS};
    built_elsewhere(OS, ARCH).is_none()
}

/// The checks a refusal or a build's line speaks of: those that judge
/// the whole tree, and with them those an earlier pass named where
/// `also` holds any, which may hold checks main has added since
/// (`added.rs`): a writer told only of the pass looks for a failed one
/// in its record, and finds none.
fn which(also: &[String]) -> &'static str {
    if also.is_empty() {
        "the checks that judge the whole tree"
    } else {
        "the checks that judge the whole tree, and those this change's earlier pass named \
         or main has added since,"
    }
}

/// Refuses `commit` where a check judging the whole tree, or one of `also`, which an
/// earlier pass of its change named, doesn't pass at what it lands on `main` as, saying
/// what nix said: but for a held count its own rise fits, read by its `pass` (`held.rs`).
pub fn weighed(commit: &str, main: &str, also: &[String], pass: &str) -> Result<(), String> {
    use std::env::consts::{ARCH, OS};
    if let Some(unweighed) = built_elsewhere(OS, ARCH) {
        eprintln!(
            "merge-net: what {} lands as isn't weighed: {unweighed}",
            short(commit)
        );
        return Ok(());
    }
    let top = git(&["rev-parse", "--show-toplevel"])?;
    weighed_by(Path::new("."), commit, main, also, &|lands, checks| {
        match checks {
            [alone] => eprintln!(
                "merge-net: building {} alone at {}, here",
                super::plainly(alone),
                short(lands)
            ),
            _ => eprintln!(
                "merge-net: building {}, {} in all, at {}, here",
                which(also).trim_end_matches(','),
                checks.len(),
                short(lands)
            ),
        }
        built(&bounded, &top, lands, checks)
    })
    .map(|red| {
        if let Some(red) = red {
            eprintln!("merge-net: {red}");
        }
    })
    .or_else(|refused| held::fitted(refused, &top, [commit, main, pass], also))
}

/// Nix, stopped where it isn't done within `seconds` and killed ten
/// seconds on where it doesn't stop. In the foreground: left to itself
/// `timeout` takes what it runs into a group of its own, so a Ctrl-C at
/// ready's terminal never reached nix, and the build ran on unseen.
fn bounded(seconds: u64) -> Command {
    stopped_within(&seconds.to_string())
}

/// Nix, stopped where it isn't done within `seconds`, as `bounded` is.
pub(super) fn stopped_within(seconds: &str) -> Command {
    let mut nix = Command::new("timeout");
    nix.args(["--foreground", "-k", "10", seconds, "nix"]);
    nix
}

/// Why a machine of `os` and `arch` builds none of the checks, or none
/// where it builds for their system.
fn built_elsewhere(os: &str, arch: &str) -> Option<String> {
    let here = format!("{arch}-{os}");
    (here != SYSTEM).then(|| {
        format!(
            "the checks that judge the whole tree are built for {SYSTEM}, and this machine \
             is {here}, so the net is the first to build them, after the merge"
        )
    })
}

/// A build that failed.
#[derive(Clone, Debug, PartialEq)]
struct Unbuilt {
    /// How it ended, and the last of what it said.
    said: String,
    ended: Ended,
}

/// How a build that failed ended. Only one that ended by itself says
/// anything of the checks, and only after one is main worth building.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ended {
    /// By itself, naming no builder that failed: nix failed for a
    /// reason of its own, or said a failure in words `red.rs` doesn't
    /// know.
    Itself,
    /// By itself, nix saying a builder failed with a code of its own:
    /// a check, or what one is built from, with a mark of what the
    /// builder said last (`red::builder`).
    Builder(u64),
    /// Stopped at its limit.
    Stopped,
    /// Ended by a signal, as a kill of ready's own group ends it.
    Killed,
    /// Never begun: its program didn't run.
    Unrun,
}

/// Builds the checks it is given at the commit it is given.
type Build<'a> = &'a dyn Fn(&str, &[&str]) -> Result<(), Unbuilt>;

/// [`weighed`] in the repository at `repo`, by `build`, with the line
/// that names main's own red where that is all the merge failed.
fn weighed_by(
    repo: &Path,
    commit: &str,
    main: &str,
    also: &[String],
    build: Build,
) -> Result<Option<String>, String> {
    let lands = lands_as(repo, main, commit)?;
    let mut checks: Vec<&str> = checks();
    for check in also {
        if !checks.contains(&check.as_str()) {
            checks.push(check);
        }
    }
    let Err(mut unbuilt) = again::built(build, &lands, &checks) else {
        // Kept, so a main that moves apart from this weighing finds
        // its checks built (`weighed.rs`).
        super::weighed::passed(commit, main, also);
        return Ok(None);
    };
    // Main is asked only once the head is refused, a builder's
    // failure having come twice (`again.rs`), so a head that
    // passes pays nothing for it, and not after a build stopped at
    // its limit or never begun: one at main would wait as long
    // again or fail to begin as well, and then say main fails for
    // what was the machine's fault.
    let mut mains = match unbuilt.ended {
        Ended::Itself | Ended::Builder(_) => again::built(build, main, &checks).err(),
        Ended::Stopped | Ended::Killed | Ended::Unrun => None,
    };
    // A main where a builder fails too is asked which checks it
    // fails alone: its own red holds no head.
    let mut unknown = mains.as_ref().map(|mains| match mains.ended {
        Ended::Itself | Ended::Builder(_) => red::NIXS_OWN.to_owned(),
        Ended::Stopped | Ended::Killed | Ended::Unrun => {
            "its build there didn't end by itself".to_owned()
        }
    });
    let mut beside = String::new();
    if let Some(Ended::Builder(_)) = mains.as_ref().map(|mains| mains.ended) {
        match red::mains_own(main, &lands, &checks, build) {
            red::Found::MainsAlone(red) => return Ok(Some(red::said(&red, commit, main))),
            red::Found::Heads(held, by) => {
                (beside, unbuilt, mains, unknown) = (held, by, None, None);
            }
            red::Found::Unknown(why) => unknown = Some(why),
        }
    }
    let (what, mend) = if lands == commit {
        (short(commit).to_owned(), "mend it")
    } else {
        (
            format!(
                "{} merged into origin's main, {},",
                short(commit),
                short(main)
            ),
            "take origin/main in, mend it there",
        )
    };
    // What main's build said goes before the last line: without it
    // a check failing at main reads as nix failing on the machine.
    let at_main = mains.as_ref().map_or_else(String::new, |mains| {
        format!(
            "\nand they weren't built at origin's main, {}, either: {}",
            short(main),
            mains.said
        )
    });
    // The way round a named check that can't be built here: a
    // head with a pass of its own is weighed without them. One on
    // main has nothing to take in, and runs at the head it is.
    let or_gated = match (also.is_empty(), lands == commit) {
        (true, _) => "",
        (false, false) => {
            "; or take origin/main in and gate that head, which is weighed without what \
                 the earlier pass named"
        }
        (false, true) => {
            "; or run changed-checks at this head, which is then weighed without what \
                 the earlier pass named"
        }
    };
    if matches!(unbuilt.ended, Ended::Stopped | Ended::Killed | Ended::Unrun) {
        // Nothing is known of the checks, so nothing of the head.
        super::stands::unjudged(());
    }
    Err(format!(
        "{} weren't built at what {what} lands as: {}{at_main}\n{} can't merge as it \
             stands{}{beside}{or_gated}",
        which(also),
        unbuilt.said,
        short(commit),
        way_out(unbuilt.ended, unknown.as_deref(), mend, short(main))
    ))
}

/// The end of a refusal's last line, which is all some readers keep:
/// what to do about a build that `ended` so, where main's own, built
/// after one that failed by itself, says nothing of the checks, as
/// `unknown` says why. `mend` says where the head mends a check, and
/// `main` names main's head.
fn way_out(ended: Ended, unknown: Option<&str>, mend: &str, main: &str) -> String {
    let own = format!(
        ": where one of the checks failed, {mend} and ask again; where nix itself failed, \
         ask again once it builds"
    );
    match (ended, unknown) {
        // Nothing says whether the machine was slow or a check at
        // this head never ends, so the line sends its reader to both.
        (Ended::Stopped, _) => ": the build was stopped at its limit, so nothing is known of \
                                the checks; ask again, and where it is stopped again look in \
                                what it said for a check that doesn't end at this head"
            .to_owned(),
        (Ended::Killed, _) => ": the build was ended by a signal, so nothing is known of the \
                               checks; ask again"
            .to_owned(),
        (Ended::Unrun, _) => ": nix didn't run here, so nothing is known of the checks; ask \
                              again once it does"
            .to_owned(),
        (Ended::Itself | Ended::Builder(_), None) => own,
        // A main stopped or never begun says nothing of its checks,
        // nor one nix fails at, or that fails them together and none
        // alone.
        (Ended::Itself | Ended::Builder(_), Some(unknown)) => {
            format!("{own}. Whether origin's main, {main}, builds them isn't known: {unknown}")
        }
    }
}

/// How many of the files a merge conflicts in its refusal names where
/// more than one would go uncounted: one file more is named too, since
/// "and 1 more" costs its writer the merge the names spare him.
const CONFLICTING: usize = 3;

/// How much of a conflicting file's name the refusal says. The names
/// are the head's own, and the refusal is the one line a caller keeps.
const NAME_AT_MOST: usize = 100;

/// A file's name as a refusal says it: plainly, and cut where it runs
/// long.
pub(in crate::ready) fn named(path: &str) -> String {
    let plain = super::plainly(path);
    match plain.char_indices().nth(NAME_AT_MOST) {
        Some((cut, _)) => format!("{}...", &plain[..cut]),
        None => plain,
    }
}

/// The files a merge conflicts in, as its refusal names them, by what
/// `git merge-tree --name-only -z` `said` of it: after the tree's name
/// each path as it is, ended by a NUL, up to an empty one. The first
/// few are named and the rest counted, or nothing is said where git
/// named none. Until 8 December the refusal named none, and its writer
/// took main in to learn which they were.
///
/// The paths are git's: for a rename or a file one side deleted it is
/// the path the conflict is left at in the merge, which is where its
/// writer finds it once main is taken in.
pub(in crate::ready) fn conflicting(said: &str) -> String {
    let files: Vec<String> = said
        .split('\0')
        .skip(1)
        .take_while(|path| !path.is_empty())
        .map(named)
        .collect();
    if files.is_empty() {
        return String::new();
    }
    format!(" in {}", among(&files))
}

/// The first few of `files` as a refusal names them, and how many more
/// there are.
pub(in crate::ready) fn among(files: &[String]) -> String {
    let named = match files.len() {
        count if count <= CONFLICTING + 1 => count,
        _ => CONFLICTING,
    };
    let more = match files.len() - named {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("{}{more}", files[..named].join(", "))
}

/// The commit `commit` lands on `main` as in the repository at `repo`:
/// itself where it holds main, else the commit merging it into main
/// makes, which is written and named by no ref.
pub(super) fn lands_as(repo: &Path, main: &str, commit: &str) -> Result<String, String> {
    // Asked for as a commit the repository holds: a full name git
    // doesn't hold is otherwise given back as it was asked.
    let held = |rev: &str| {
        git_at(
            repo,
            &["rev-parse", "--verify", &format!("{rev}^{{commit}}")],
        )
    };
    let (main, commit) = (held(main)?, held(commit)?);
    if git_at(repo, &["merge-base", &main, &commit])? == main {
        return Ok(commit);
    }
    let ran = |command: &mut Command| {
        command
            .output()
            .map_err(|error| format!("git didn't run: {error}"))
    };
    // Asked at the top of the tree, with each name ended by a NUL: git
    // names a conflicting path from the folder it is asked in, and
    // quotes one with a byte it won't print, where a writer wants the
    // path as the repository holds it.
    let top = git_at(repo, &["rev-parse", "--show-toplevel"]).map_or_else(
        // A repository with no tree names every path from its top.
        |_| repo.to_path_buf(),
        std::path::PathBuf::from,
    );
    let merged = ran(crate::gits::git().arg("-C").arg(top).args([
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        &main,
        &commit,
    ]))?;
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.split('\0').next().unwrap_or_default();
    let between = format!("{} into origin's main, {}", short(&commit), short(&main));
    match merged.status.code() {
        Some(0) if !tree.is_empty() => {}
        // A conflict exits 1 and writes a tree with its markers in.
        Some(1) => {
            return Err(format!(
                "merging {between}, conflicts{}, so it can't merge as it stands: take \
                 origin/main in",
                conflicting(&said)
            ));
        }
        _ => {
            return Err(format!(
                "git couldn't merge {between}, to weigh what it lands as: {}",
                String::from_utf8_lossy(&merged.stderr).trim()
            ));
        }
    }
    // Never signed: nothing reads it but nix, and a key asked for here
    // would hold `ready` on a prompt.
    let made = ran(crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["commit-tree", "--no-gpg-sign", tree, "-p", &main, "-p"])
        .args([&commit, "-m", "What merge-net ready weighs"])
        .envs(MADE))?;
    let lands = String::from_utf8_lossy(&made.stdout).trim().to_owned();
    if !made.status.success() || lands.is_empty() {
        return Err(format!(
            "git couldn't write the commit merging {between}, to weigh what it lands as: {}",
            String::from_utf8_lossy(&made.stderr).trim()
        ));
    }
    Ok(lands)
}

/// What `nix` is given to build `checks` at `lands`, a commit of the
/// checkout at `top`.
fn build_args(top: &str, lands: &str, checks: &[&str]) -> Vec<String> {
    let mut arguments = vec!["build".to_owned(), "--no-link".to_owned()];
    arguments.extend(
        checks
            .iter()
            .map(|check| format!("git+file://{top}?rev={lands}#checks.{SYSTEM}.{check}")),
    );
    arguments
}

/// Makes the command that runs nix, before what nix is given.
pub(super) type Nix<'a> = &'a dyn Fn() -> Command;

/// Makes the command that runs nix for a build, told how many seconds
/// the build may take; by several threads where a build goes in parts.
type Bounded<'a> = &'a (dyn Fn(u64) -> Command + Sync);

/// How long a build has in all, however many nix build it, how much
/// of that is spent, and what each nix is told beside its checks.
/// Until 8 December each nix had a limit of its own, by its count of
/// checks; cut in parts, each would have had the fifteen minutes a
/// handful needs, eight at once behind one crate they all wait for.
struct Limit<'a> {
    /// The seconds the whole build may take.
    whole: u64,
    /// The seconds since it began.
    spent: &'a (dyn Fn() -> u64 + Sync),
    /// What each nix is given after its checks.
    also: Vec<String>,
    /// Whether the flake there lacked a check asked for.
    lacked: AtomicBool,
}

impl Limit<'_> {
    /// The seconds of it left.
    fn left(&self) -> u64 {
        self.whole.saturating_sub((self.spent)())
    }
}

/// Build `checks` at `lands` with `nix`, in parts built at once where
/// they are many (`parts.rs`), within what their count is allowed.
fn built(nix: Bounded, top: &str, lands: &str, checks: &[&str]) -> Result<(), Unbuilt> {
    let began = std::time::Instant::now();
    let spent = || began.elapsed().as_secs();
    let (at_once, by_cores) = parts::at_once();
    let parted = checks.len() > parts::EACH;
    if parted && at_once < by_cores {
        eprintln!(
            "merge-net: free memory holds the build to {at_once} nix at once, where this \
             machine's cores allow {by_cores}"
        );
    }
    // Asked only for a build in parts: one nix builds as it is set to.
    let set = if parted { set_to_build() } else { None };
    built_in(nix, (top, lands), checks, at_once, &spent, set)
}

/// How many builds at once, of how many cores each, nix is set to
/// make on this machine, as it says itself: none where it doesn't.
fn set_to_build() -> Option<(u64, u64)> {
    let said = bounded(30).args(["config", "show"]).output().ok()?;
    settings_in(&String::from_utf8_lossy(&said.stdout))
}

/// The builds at once and the cores to each that `said`, what `nix
/// config show` prints, holds: none where either is no number. No
/// cores set means as many as the machine has.
fn settings_in(said: &str) -> Option<(u64, u64)> {
    let set = |name: &str| {
        let value = said
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(" = "))?;
        value.trim().parse::<u64>().ok()
    };
    let cores = match set("cores")? {
        0 => {
            let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
            u64::try_from(cores).unwrap_or(1)
        }
        cores => cores,
    };
    Some((set("max-jobs")?, cores))
}

/// As [`built`], at the commit `at.1` of the checkout at `at.0`, by
/// `at_once` nix at the most, `spent` saying the seconds since the
/// build began and `set` what nix is set to build at once: what the
/// part that says most of the checks failed as (`most_said`).
fn built_in(
    nix: Bounded,
    at: (&str, &str),
    checks: &[&str],
    at_once: usize,
    spent: &(dyn Fn() -> u64 + Sync),
    set: Option<(u64, u64)>,
) -> Result<(), Unbuilt> {
    let count = parts::count(checks.len());
    let nixes = count.min(at_once).max(1);
    // Nix at once are each told their share of what one would build
    // at once (`parts::share`).
    let also = match set {
        Some((jobs, cores)) if nixes > 1 => {
            let nixes = u64::try_from(nixes).unwrap_or(u64::MAX);
            let (jobs, cores) = parts::share(jobs, cores, nixes);
            [
                "--max-jobs",
                &jobs.to_string(),
                "--cores",
                &cores.to_string(),
            ]
            .map(str::to_owned)
            .to_vec()
        }
        _ => Vec::new(),
    };
    let limit = Limit {
        whole: within(checks.len()),
        spent,
        also,
        lacked: AtomicBool::new(false),
    };
    // Said here, where the limit is set, so the line and a stop can't
    // name two limits.
    if count > 1 {
        eprintln!(
            "merge-net: nix builds the {} of them {} to a nix, {nixes} nix at once, and is \
             stopped if they aren't done within {} seconds",
            checks.len(),
            parts::EACH,
            limit.whole
        );
    } else {
        eprintln!(
            "merge-net: nix builds {} of them, and is stopped if it isn't done within {} \
             seconds",
            checks.len(),
            limit.whole
        );
    }
    let told = AtomicBool::new(false);
    let by_one = |part: &[&str]| {
        built_by_one(nix, at, part, &limit).inspect_err(|unbuilt| {
            // Said at once: the parts under way may run on for minutes.
            if count > 1 && !told.swap(true, Ordering::Relaxed) {
                eprintln!(
                    "merge-net: a nix of them failed, so no further part begins, and those \
                     under way run to their end; it {}",
                    unbuilt.said
                );
            }
        })
    };
    let passed = |done, of| eprintln!("merge-net: {}", parts::passed(done, of, spent()));
    let failed = parts::each(checks, at_once, &by_one, &passed);
    if limit.lacked.load(Ordering::Relaxed) {
        super::weighed::keeps_none();
    }
    most_said(failed).map_or(Ok(()), Err)
}

/// Which of a build's parts that `failed`, in the checks' order, the
/// build fails as: the first where a builder failed, else the first
/// that ended by itself, else the first. A part stopped while it
/// waited beside the others says nothing of the checks: a refusal
/// that named it would hide a check that failed in a part after it,
/// and keep main from being asked whether the check fails there too.
fn most_said(failed: Vec<Unbuilt>) -> Option<Unbuilt> {
    failed
        .into_iter()
        .min_by_key(|unbuilt| match unbuilt.ended {
            Ended::Builder(_) => 0,
            Ended::Itself => 1,
            Ended::Stopped | Ended::Killed | Ended::Unrun => 2,
        })
}

/// Build `checks` at the commit `at.1` of the checkout at `at.0` with
/// one `nix`, allowed what is left of `limit`, giving the last lines
/// of what it said where it fails. A check the flake there doesn't
/// have is said and left out, and the rest built again.
fn built_by_one(
    nix: Bounded,
    at: (&str, &str),
    checks: &[&str],
    limit: &Limit,
) -> Result<(), Unbuilt> {
    let (top, lands) = at;
    let mut checks = checks.to_vec();
    while !checks.is_empty() {
        let seconds = limit.left();
        // A `timeout` given nought stops nothing.
        if seconds == 0 {
            return Err(Unbuilt {
                said: format!(
                    "stopped, not begun within the {} seconds the build had",
                    limit.whole
                ),
                ended: Ended::Stopped,
            });
        }
        let mut nix = nix(seconds);
        let ran = nix
            .args(build_args(top, lands, &checks))
            .args(&limit.also)
            .output()
            .map_err(|error| Unbuilt {
                said: format!(
                    "{} didn't run: {error}",
                    nix.get_program().to_string_lossy()
                ),
                ended: Ended::Unrun,
            })?;
        if ran.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&ran.stderr);
        let had = checks.len();
        checks.retain(|check| {
            let lacked = lacks(&said, check);
            if lacked {
                limit.lacked.store(true, Ordering::Relaxed);
                eprintln!(
                    "merge-net: {} has no check named {check}, so it isn't built there",
                    short(lands)
                );
            }
            !lacked
        });
        if checks.len() == had {
            return Err(failed(&ran, &said, limit.whole));
        }
    }
    Ok(())
}

/// Whether nix, saying `said`, found no `check` in the flake it was
/// asked of. Read from its words, as it ends 1 for this as for a check
/// that fails; words it changes read as a failure, which refuses. Only
/// a line that opens as nix's own error is read: a check that fails
/// has its log echoed, indented, and the tree's text writes that log.
fn lacks(said: &str, check: &str) -> bool {
    let named = format!("'checks.{SYSTEM}.{check}'");
    said.lines().any(|line| {
        line.starts_with("error: flake ")
            && line.contains("does not provide attribute")
            && line.contains(&named)
    })
}

/// How a build that `ran` under a limit of `seconds` and said `said`
/// failed: how it ended, and its last lines, each mark a terminal obeys
/// a space: the tree's text writes a check's log, and the refusal goes
/// to whoever asked.
fn failed(ran: &Output, said: &str, seconds: u64) -> Unbuilt {
    let lines: Vec<String> = said.lines().map(super::plainly).collect();
    let last = lines[lines.len().saturating_sub(SAID)..].join("\n");
    let (ended, how) = match ran.status.code() {
        Some(code) if STOPPED.contains(&code) => (
            Ended::Stopped,
            format!("stopped, not done within {seconds} seconds"),
        ),
        Some(code) if UNRUN.contains(&code) => (Ended::Unrun, ran.status.to_string()),
        Some(_) => (
            red::builder(said).map_or(Ended::Itself, Ended::Builder),
            ran.status.to_string(),
        ),
        None => (Ended::Killed, ran.status.to_string()),
    };
    Unbuilt {
        said: format!("{how}, saying:\n{last}"),
        ended,
    }
}

mod again;
pub(crate) mod held;
#[cfg(test)]
mod kept;
pub(super) mod parts;
mod red;
#[cfg(test)]
pub(super) mod tests;
#[cfg(test)]
mod wide;
