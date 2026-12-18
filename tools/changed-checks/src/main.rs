//! Names the checks a change touches, and builds only those.
//!
//! A check whose derivation is the same as at the base proves nothing new,
//! since its result is already what it was. This evaluates every check's
//! derivation at the base, the merge base with origin's main unless told
//! otherwise, and in the working tree, and names each check added, changed
//! or removed, and each that no longer evaluates, then builds those added
//! and changed, from the derivations it evaluated: all but the VM tests,
//! and with `--build` those too unless `--no-vm` says not. A named check
//! proves nothing until it's built, and core's main once broke on a change
//! that named checks without building them. `--name-only` builds nothing.
//! With no `--system` it compares the system with the most checks, this
//! machine's on a tie, since a repository may hold some on one system
//! alone, and a run on a Mac passed over core's Linux-only checks.
//! With `--keep-base` it only evaluates the base
//! and keeps its derivations, comparing nothing, so a run after each merge
//! leaves every later comparison against that commit one evaluation to pay.
//! It goes only to a builder already standing.
//! `changed-checks keep-main` does that for each head of origin's main, once
//! it has stood 30 s, where runs are sent, or with `--here` on this
//! machine where it builds for itself (`keep.rs` says why). A keep
//! also keeps what the base's VM tests read, for gates to pass over those
//! a change doesn't reach (`reads.rs`), and then what each other check
//! read alone, for the same (`alone.rs`).
//!
//! Usage: `changed-checks [--base REF] [--system SYSTEM] [--build] [--no-vm] [--name-only]
//! [--keep-base] [--here]`, or `changed-checks keep-main [--follow PATH] [--here]`
//!
//! The working tree is read as Nix reads a git checkout, so a new file
//! counts only once git knows it (`git add -N`). A change that only some
//! checks read, such as a module's, touches only those; one every check
//! reads, such as `flake.lock`, touches them all.
//!
//! The checks are evaluated a few dozen at a time, in a nix eval each, a VM
//! test counting four, two evaluations at once, or up to twenty-four on a
//! builder with idle cores and memory for them (`checks.rs` says why, `costs.rs`
//! cuts them smaller where this machine's last runs found them costly, and
//! `evaluating.rs` evaluates them), rather than all in one, which held
//! every check at once and reached 24 GB on a machine many sessions
//! share; each evaluation's memory goes when it
//! ends. A run that builds no VM test evaluates the tree's ordinary checks
//! first and builds what they moved while it evaluates its VM tests, which
//! are half the evaluating, so the build waits on none of them. On a
//! builder made for the run a base not kept yet is got beside the tree's
//! ordinary checks, which ask nothing of it (`beside.rs`). A commit's
//! derivations never change, so the base's are
//! kept under `~/.cache/changed-checks`, and only the working tree is
//! evaluated again. They're kept by their tree too, so a commit holding a
//! tree evaluated at another, as main does once the train lands its
//! candidate, evaluates nothing (`by_tree.rs`). A run that wants a commit another run is evaluating
//! waits for it rather than evaluating it too, and a working tree git
//! calls clean is kept by its commit the same way. git and nix are the person's own, with their settings,
//! so they're found on the path rather than pinned.
//!
//! The whole run goes to another machine where nix-offload can send it
//! (`nix-offload there --changed`): the lent builder, or a machine that
//! evaluates with its builds sent on. Each evaluation here held about
//! 4.8 GB and several cores of the person's machine. The far side runs
//! the commit's own changed-checks with the same arguments and marked so
//! it never sends itself on, a `--base` given as its merge base's commit.
//! A base whose merge base origin's main doesn't hold, which the far side
//! wouldn't have, edits not yet committed, which it would pass over, or
//! nowhere to send it leaves the run unrun, exiting 75 to be asked again;
//! it runs here only with `--here`. nix-offload keeps
//! what passed at each commit, since each builder it lends starts with an
//! empty store, and tells the far side, as `CHANGED_CHECKS_PASSED`, which
//! checks passed at its commit, so it builds none of them again
//! (`building.rs` builds the rest); the same
//! run again at a commit where it passed is answered by nix-offload
//! alone. While nix-offload lends a builder, a build here is sent
//! to it as a command naming a commit origin has, and the builder fetches
//! that commit, evaluates the checks and builds them itself (`there.rs`
//! says why).
//!
//! A check main quarantines (`quarantine.rs`) is built alone, after the
//! rest, and its failure is said and blocks nothing, unless its entry names
//! subtests and its log names a failure outside them, or none; so is one
//! judged at the merge, where the tree doesn't hold main (`lands.rs`).
//!
//! Each run that reaches its base adds a line to `changed-checks/runs.jsonl`
//! under XDG's state folder, saying what each evaluation and the build took
//! (`runs.rs` says what it holds). A build whose builders ended red only
//! in derivations the base's checks rest on too is built once more, and
//! adds a line to `changed-checks/once-more.jsonl` there
//! (`building/beneath.rs`).

mod ahead;
mod alone;
mod beside;
mod building;
mod by_tree;
mod carry;
mod checks;
mod command;
mod costs;
mod evaluating;
mod first;
mod gathered;
mod gating;
mod keep;
mod lands;
mod left;
mod outcome;
mod pressure;
mod quarantine;
mod reads;
mod refusing;
mod runs;
#[cfg(test)]
mod scratch;
mod sent;
mod shared;
mod there;
mod turn;
mod whole;

use std::env;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use building::{built, clean_commit, passed_at, unpassed};
use checks::Derivations;
use evaluating::{Ahead, derivations, evaluated_tree, names, pure};
use outcome::Compared;
use quarantine::Held;
use runs::Run;
use sent::Went;
use terminal_kit::layout::{self, Align, Room};
use terminal_kit::{Exit, Failure, Pen, flags};

/// Where `keep-main` follows main unless `CHANGED_CHECKS_REPOSITORY` names
/// another.
const REPOSITORY: &str = "https://github.com/Jitsusama/core.nix";

/// The base a run compares with unless told otherwise.
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

/// What nix-offload ends a run with when no builder answered while a
/// lender runs, so nothing was evaluated anywhere.
const UNANSWERED: u8 = 69;

/// Set on the far side's run, which runs there and never sends itself on.
const HERE: &str = "CHANGED_CHECKS_HERE";

/// What a run was asked for.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a flag of its own on the command line, set apart from the rest"
)]
struct Options {
    /// What the change is compared with, from its merge base.
    base: String,
    /// The checks' system, or this machine's when none is named.
    system: Option<String>,
    /// Whether to build the checks added and changed.
    build: bool,
    /// Whether the VM tests are among those built.
    vm: bool,
    /// Whether to keep the base's derivations and compare nothing.
    keep_base: bool,
    /// Whether to run here even where another machine could.
    here: bool,
    /// Whether a run sent elsewhere goes ahead of those waiting for a
    /// builder's turn, which only the net may ask (`first.rs`).
    first: bool,
    /// The arguments as given, for a run sent elsewhere.
    given: Vec<String>,
}

impl Options {
    /// Read the command line's arguments, or say what's wrong with them.
    fn parse(arguments: impl Iterator<Item = String>) -> Result<Self, Failure> {
        let given: Vec<String> = arguments.collect();
        let mut arguments = given.clone().into_iter();
        let mut options = Self {
            base: ORIGIN_MAIN.to_owned(),
            system: None,
            build: true,
            vm: false,
            keep_base: false,
            here: false,
            first: false,
            given: Vec::new(),
        };
        let (mut whole, mut no_vm, mut name_only) = (false, false, false);
        while let Some(argument) = arguments.next() {
            let mut value = || {
                arguments
                    .next()
                    .ok_or_else(|| Failure::new(Exit::Usage, format!("{argument} needs a value")))
            };
            match argument.as_str() {
                "--base" => options.base = value()?,
                "--system" => options.system = Some(value()?),
                "--build" => whole = true,
                "--no-vm" => no_vm = true,
                "--name-only" => name_only = true,
                "--keep-base" => options.keep_base = true,
                "--here" => options.here = true,
                "--first" => options.first = true,
                _ => {
                    return Err(flags::unknown(
                        "option",
                        &argument,
                        &command::option_names(),
                    ));
                }
            }
        }
        if whole && name_only {
            return Err(Failure::new(
                Exit::Usage,
                "--build and --name-only ask for opposite things",
            ));
        }
        options.build = !name_only;
        options.vm = whole && !no_vm;
        options.given = given;
        Ok(options)
    }
}

/// Says how many VM tests a run builds, before it builds them. On 6
/// November one `--build` for a change of the shell's alone sent 27 of
/// them, which held every VM builder for 66 minutes while other changes'
/// runs waited up to 53; the gate before merging needed none of them.
fn say_vm_tests(targets: &[String]) {
    let vm = targets
        .iter()
        .filter(|name| checks::is_vm_test(name))
        .count();
    if vm > 0 {
        let tests = if vm == 1 { "test" } else { "tests" };
        eprintln!(
            "changed-checks: building {vm} VM {tests} whole, as --build asks. Before merging, \
             a change needs only those `merge-net needs` names and `run-subtests --there` \
             on the subtests its files reach; the net runs the rest after the merge."
        );
    }
}

fn main() -> ExitCode {
    terminal_kit::main(&command::help(), env!("CARGO_PKG_VERSION"), |context| {
        let arguments = &context.args;
        if let Some(("keep-main", rest)) = arguments
            .split_first()
            .map(|(first, rest)| (first.as_str(), rest))
        {
            let Some((follow, here)) = keep::asked(rest) else {
                return Err(Failure::new(
                    Exit::Usage,
                    "keep-main takes only --follow PATH and --here",
                )
                .try_this("changed-checks keep-main --help"));
            };
            keep::main(follow, here);
            return Ok(());
        }
        let options = Options::parse(arguments.iter().cloned())
            .map_err(|failure| failure.try_this("changed-checks --help"))?;
        // Its readers match each row's first word, so into a pipe the rows
        // go uninked whatever colour was asked; a terminal's inks as asked.
        let plain = Pen::plain();
        let out = if io::stdout().is_terminal() {
            &context.out
        } else {
            &plain
        };
        changed(&options, out)
    })
}

/// A run that couldn't go on, as it said why.
fn broke(why: String) -> Failure {
    Failure::new(Exit::Failed, why)
}

/// Name the checks the working tree's change touches, and build them if asked.
fn changed(options: &Options, out: &Pen) -> Result<(), Failure> {
    let root = run("git", &["rev-parse", "--show-toplevel"]).map_err(broke)?;
    let Ok(base) = run("git", &["-C", &root, "merge-base", "HEAD", &options.base]) else {
        return Err(Failure::new(
            Exit::Usage,
            format!("{} shares no history with HEAD", options.base),
        ));
    };
    let flake = format!("git+file://{root}");
    let system = match &options.system {
        Some(system) => system.clone(),
        None => busiest_system(&flake).map_err(broke)?,
    };
    let untracked = run(
        "git",
        &["-C", &root, "ls-files", "--others", "--exclude-standard"],
    )
    .map_err(broke)?;
    if !untracked.is_empty() {
        eprintln!("changed-checks: Nix doesn't read files git doesn't know:\n{untracked}");
    }
    match sent::elsewhere(options, &root, &base, &system).map_err(broke)? {
        Went::Ended(0) => return Ok(()),
        Went::Ended(code) => return Err(Failure::passed(code, "the run sent elsewhere failed")),
        Went::TurnedAway => {
            return Err(Failure::new(
                Exit::TryAgain,
                "this machine builds for itself and turned the run away, so nothing was run \
                 here",
            )
            .because("take it where nix-offload said, above"));
        }
        Went::Nowhere => {}
    }
    // Asked to, or the far side's run, which runs where it was sent.
    let here = options.here || env::var_os(HERE).is_some();
    // A base kept ahead of time is never worth evaluating beside the
    // person's work, at about 20 GB, unless asked to.
    if options.keep_base && !here {
        return Err(Failure::new(
            Exit::TryAgain,
            "no standing builder took the base to keep, so it's left unkept",
        )
        .because("--here keeps it on this machine"));
    }
    // A run that went nowhere else evaluates at several gigabytes and
    // builds what its builders didn't take, beside the person's work. It
    // did so while the machine looked idle, and an idle machine at the
    // start was no promise for the hours after: on 8 November one built
    // openvino here for three hours with Joel at it. So it runs here only
    // when asked, and is otherwise run again later, as nix-offload's 75
    // asks.
    if !here {
        return Err(Failure::new(
            Exit::TryAgain,
            "the run went nowhere else, so nothing was run here",
        )
        .because("--here runs it on this machine"));
    }
    // The far side's runs share a builder made for them; this machine's
    // take turns (`turn.rs` says why).
    let _turn =
        if env::var_os(HERE).is_none() {
            let lock = cache().join("changed-checks/evaluating-here.lock");
            Some(turn::taken(&lock, || {
            eprintln!(
                "changed-checks: another run evaluates on this machine, so this waits its turn"
            );
        })
        .map_err(broke)?)
        } else {
            None
        };
    let held = lands::beside(quarantine::on_main(&root, ORIGIN_MAIN), &root, ORIGIN_MAIN);
    let mut noted = Run::new(&base, &system);
    noted.aged(runs::committed(&root));
    let compared = compare(options, &root, &base, &system, &held, &mut noted, out);
    eprintln!("changed-checks: {}", noted.said());
    let log = state().join("changed-checks/runs.jsonl");
    if let Err(why) = noted.record(&log) {
        eprintln!("changed-checks: couldn't log the run: {why}");
    }
    compared.map_err(refusing::stopped)?.ended()
}

/// What is said of a build beside the evaluation that panicked.
const BESIDE_PANICKED: &str = "the build beside the evaluation panicked";

/// Keep `head`'s checks where runs are sent, from the keeper's own clone,
/// as a run on a branch cut from it would send them. Nothing that took it
/// says false: it's kept on this machine only where nix-offload runs
/// what it's sent here, as on one that builds for itself.
fn keep_head(url: &str, clone: &Path, head: &str) -> Result<bool, String> {
    keep::check_out(url, clone, head)?;
    env::set_current_dir(clone)
        .map_err(|error| format!("going to {}: {error}", clone.display()))?;
    let root = clone.to_string_lossy().into_owned();
    let system = busiest_system(&format!("git+file://{root}"))?;
    let options = Options::parse(std::iter::once("--keep-base".to_owned()))
        .map_err(|failure| failure.what)?;
    Ok(match sent::elsewhere(&options, &root, head, &system)? {
        Went::Ended(0) => true,
        // No builder answered while a lender runs, as when a switch
        // replaces one, or a builder the keep is counted on lacks its
        // record: either is sent again in minutes. So is a machine that
        // builds for itself, having waited its longest for a turn and
        // given up.
        Went::Ended(UNANSWERED) | Went::TurnedAway => false,
        Went::Ended(_) => return Err("the far side's run failed".to_owned()),
        // Not sent at all, for a reason that holds as long as the head
        // does, so it waits as long as a failure.
        Went::Nowhere => return Err("it wasn't sent to a builder".to_owned()),
    })
}

/// The system whose checks are the most, `checks::busiest` says why. Only
/// the names are counted, which took 1.1 s and 158 MB for core's 580 checks
/// on 30 October, against 4.8 GB for evaluating them. They're counted
/// through the flake's own `checks`, as the rest is evaluated, since
/// `builtins.getFlake` on a flake not yet locked needs `--impure`.
fn busiest_system(flake: &str) -> Result<String, String> {
    let here = this_system();
    let checks = format!("{flake}#checks");
    let counting = "builtins.mapAttrs (_: checks: builtins.length (builtins.attrNames checks))";
    let counted = run(
        "nix",
        &pure(&["eval", "--json", &checks, "--apply", counting]),
    )?;
    let counts = serde_json::from_str(&counted)
        .map_err(|error| format!("reading how many checks each system has: {error}"))?;
    Ok(checks::busiest(&counts, &here))
}

/// The Nix system this program was built for, which is this machine's:
/// read without asking Nix, whose evaluation of `builtins.currentSystem`
/// waited 30 minutes at the jobs door on 10 November before a run it began
/// could be sent anywhere.
fn this_system() -> String {
    let os = match std::env::consts::OS {
        "macos" => "darwin",
        os => os,
    };
    format!("{}-{os}", std::env::consts::ARCH)
}

/// What the build beside the evaluation came to, waited for to its end;
/// one that panicked failed.
fn beside_ended<T, E: From<String>>(
    build: thread::ScopedJoinHandle<'_, Result<T, E>>,
) -> Result<T, E> {
    build
        .join()
        .unwrap_or_else(|_| Err(BESIDE_PANICKED.to_owned().into()))
}

/// Compare the working tree's checks with the base's, noting in the run
/// what each step took, and build what changed if asked.
fn compare(
    options: &Options,
    root: &str,
    base: &str,
    system: &str,
    held: &[Held],
    noted: &mut Run,
    out: &Pen,
) -> Result<Compared, String> {
    let flake = &format!("git+file://{root}");
    let short = base.get(..12).unwrap_or(base);
    if options.keep_base {
        return keep::keep_base(root, base, system, noted).map(|()| Compared::Passed);
    }
    let _gating = gating::held(&gating::lock());
    command::say_begun(system, short, options.build && !options.vm);
    // A working tree git calls clean is its commit, whose derivations never
    // change, so they're kept by it as a base's are, and a run again on the
    // same commit, or one whose commit is a base kept already, evaluates
    // nothing.
    let commit = clean_commit()?;
    let compared = commit.as_deref();
    // Only a run that builds refuses a check's read of a built path, and
    // asks the base of one it meets (`refusing.rs`).
    let refusing = options.build.then(|| format!("{flake}?rev={base}"));
    let tree = &Working::of(flake, root, compared, refusing);
    // What each check read at the nearest head of main recorded, the base or
    // one it came after, spares evaluating at the base and in the tree each
    // check neither change reaches (`alone.rs`).
    let recorded = alone::recorded(root, base, system);
    alone::note(root, (base, compared), recorded.as_ref(), noted);
    // The base is got first, or on a builder made for the run beside the
    // tree's ordinary checks, which ask nothing of it.
    let in_turn = beside::in_turn(root, base, system, compared);
    // Said by a tree that failed, to a base that waits on another machine.
    let failed = &AtomicBool::new(false);
    let based = |noted: &mut Run| {
        let coming = shared::awaited((root, base, system), (!in_turn, failed), noted);
        by_tree::kept(root, base, system, || {
            coming.unkept(base);
            match alone::past(root, base, system, recorded.as_ref(), noted) {
                Some(found) => Ok(found),
                None => derivations(&format!("{flake}?rev={base}"), system, "base", noted),
            }
        })
    };
    let passed = passed_at(compared);
    // What the change's writers' gate speaks for is built by no run
    // (`left.rs`).
    let gate = left::Left::read(root, base, compared, system, recorded.as_ref());
    let unbuilt = |moved: &[&str]| gate.apart(unpassed(moved, &passed, compared, options.build));
    // A run that builds no VM test, as the gate before a merge, builds what
    // the ordinary checks moved while it evaluates the VM tests, rather than
    // after: on 11 November the 90 VM tests were 11% of core's checks but
    // half of each run's evaluating, which every build waited on.
    let beside = options.build && !options.vm;
    let (before, after, building, took) = thread::scope(|scope| {
        let before = beside::begun(scope, in_turn, based, noted);
        let began = std::time::Instant::now();
        // The builds the ordinary checks began, if they moved any, and none
        // for a tree kept already: one as soon as the checks the tree lists
        // as long to build are evaluated, one once all are (`ahead.rs`).
        let mut building = None;
        let begins = |targets: Vec<String>, base: &Derivations, tree: &Derivations| {
            let (base, tree) = (base.clone(), tree.clone());
            scope.spawn(move || built(flake, compared, system, held, &targets, (&base, &tree)))
        };
        // Every run judges the tree by what each check read, a run only
        // naming them too: on 14 November the merge net's, which name what
        // moved, evaluated all 930 checks in 275 to 390 s before a round's
        // first VM test, while gates beside them evaluated 100 to 600.
        let mut evaluate = || -> Result<Derivations, String> {
            let mut evaluation = Run::evaluating("tree");
            let had = before.had_first().filter(|_| beside);
            let builds = ahead::Beside::of(had, &unbuilt, &begins);
            let (mut after, vm) = before
                .beside(|| ordinarily(tree, system, recorded.as_ref(), &mut evaluation, &builds))?;
            let before = evaluation.waiting(|| before.had())?;
            if beside {
                building = Some(builds.rest(&checks::compare(before, &after), (before, &after)));
            }
            let (judged, of) = ((before, recorded.as_ref()), (base, system));
            after.extend(vm_tests(tree, of, judged, vm, &mut evaluation)?);
            noted.evaluated(evaluation);
            Ok(after)
        };
        // A run that builds evaluates again a commit kept by one that
        // refused no read of a built path (`refusing::kept`).
        let after = match &commit {
            Some(commit) => refusing::kept(root, (commit, base), system, options.build, evaluate),
            None => evaluate(),
        };
        // The tree's phase ends here, before the build beside it is waited
        // for, which the run says as the build's own.
        let took = began.elapsed();
        failed.store(after.is_err(), Ordering::Relaxed);
        // The tree and its base are evaluated once the base is had, which
        // a tree that failed early didn't wait for, and those are what a
        // turn bounds. The build beside goes on, and evaluates only what
        // the store has lost since: one evaluator over those checks, and
        // one for each built alone, six at once (`building::build`).
        let _ = before.had();
        turn::evaluated();
        let building = building.map(|begun: ahead::Begun| begun.ended(beside_ended));
        (before.ended(noted), after, building, took)
    });
    let (before, after) = (before?, after?);
    noted.phase("tree", took);
    let comparison = checks::compare(&before, &after);
    let left = if options.build {
        gate.of(&comparison.to_build(options.vm))
    } else {
        Vec::new()
    };
    noted.named(named(&comparison, &left, out));
    noted.left(left);
    let whole = comparison.broken.is_empty();
    let build = match building {
        Some(began) => began.transpose(),
        None if whole && options.build => {
            let targets = unbuilt(&comparison.to_build(options.vm));
            if targets.is_empty() {
                Ok(None)
            } else {
                say_vm_tests(&targets);
                built(flake, compared, system, held, &targets, (&before, &after)).map(Some)
            }
        }
        None => Ok(None),
    };
    Compared::by(build, whole, noted)
}

/// The working side of a comparison: the tree at `root`, the commit it
/// was when the run began, where git called it clean, and the flake Nix
/// evaluates it as.
///
/// A tree that is its commit is evaluated at that commit, as the base
/// is at its own. The commit was read once and the tree then evaluated
/// as it stood, a chunk at a time over minutes: a file saved or a
/// commit made meanwhile gave later chunks another tree's derivations,
/// which were kept by the commit, built beside flake words of the
/// commit and sent to a lent builder under its name. Read at the
/// commit, what is evaluated, what each flake word builds, what is
/// kept and what a builder is sent all name one tree, whatever the
/// checkout does while the run goes, and what the change reaches is
/// asked of git to that commit too. A tree with changes no commit
/// holds can only be read as it stands.
struct Working<'a> {
    root: &'a str,
    commit: Option<&'a str>,
    flake: String,
    /// The base's flake, where the tree's checks are evaluated with each
    /// read of a built path refused (`refusing.rs`).
    refusing: Option<String>,
}

impl<'a> Working<'a> {
    /// The tree at `root`, which `flake` names as it stands, at `commit`,
    /// its checks' reads of built paths refused where `refusing` names
    /// the base's flake.
    fn of(flake: &str, root: &'a str, commit: Option<&'a str>, refusing: Option<String>) -> Self {
        let flake = commit.map_or_else(
            || flake.to_owned(),
            |commit| {
                let short = commit.get(..12).unwrap_or(commit);
                eprintln!(
                    "changed-checks: the working tree is its commit, {short}, and is read at \
                     it: what is saved or committed in the checkout while this run goes is no \
                     part of it"
                );
                format!("{flake}?rev={commit}")
            },
        );
        Self {
            root,
            commit,
            flake,
            refusing,
        }
    }

    /// Evaluate these of the tree's checks, those `ahead` counts first.
    fn evaluated(
        &self,
        system: &str,
        names: &[String],
        evaluation: &mut runs::Evaluation,
        ahead: Option<&Ahead>,
    ) -> Result<Derivations, String> {
        let flakes = (self.flake.as_str(), self.refusing.as_deref());
        evaluated_tree(flakes, system, names, evaluation, ahead)
    }
}

/// Evaluate the tree's ordinary checks, giving the base's derivation to
/// each its change reaches nothing of (`alone.rs`), and give them with the
/// tree's VM tests by name. Those the tree lists as long to build are
/// evaluated first and handed to `builds` as they are (`ahead.rs`).
fn ordinarily(
    tree: &Working,
    system: &str,
    recorded: Option<&(String, Derivations)>,
    evaluation: &mut runs::Evaluation,
    builds: &ahead::Beside,
) -> Result<(Derivations, Vec<String>), String> {
    let (flake, root) = (tree.flake.as_str(), tree.root);
    let named = names(flake, system)?;
    let (vm, ordinary): (Vec<String>, Vec<String>) = named
        .iter()
        .cloned()
        .partition(|name| checks::is_vm_test(name));
    let (unreached, ordinary) = alone::unreached(
        root,
        recorded,
        tree.commit,
        system,
        (ordinary, "other checks"),
    );
    let (ordinary, count) = builds.leading(root, ordinary);
    let had = |first: Derivations| builds.first(first);
    let mut after = if ordinary.is_empty() {
        Derivations::new()
    } else {
        let ahead = Ahead { count, had: &had };
        tree.evaluated(system, &ordinary, evaluation, Some(&ahead))?
    };
    let asked: std::collections::BTreeSet<&String> = ordinary.iter().collect();
    after.retain(|name, _| asked.contains(name));
    after.extend(unreached);
    Ok((after, vm))
}

/// The tree's VM tests' derivations: for each the change reaches nothing
/// of, as they read together (`reads.rs`) or as it read alone
/// (`alone.rs`), the base's or the recorded head's, and the rest evaluated.
fn vm_tests(
    tree: &Working,
    (base, system): (&str, &str),
    judged: (&Derivations, Option<&(String, Derivations)>),
    vm: Vec<String>,
    evaluation: &mut runs::Evaluation,
) -> Result<Derivations, String> {
    let root = tree.root;
    if let Some(unread) = unread(tree, base, system, judged, &vm) {
        return Ok(unread);
    }
    let (mut after, left) = alone::unreached(root, judged.1, tree.commit, system, (vm, "VM tests"));
    if !left.is_empty() {
        let mut tree = tree.evaluated(system, &left, evaluation, None)?;
        let asked: std::collections::BTreeSet<&String> = left.iter().collect();
        tree.retain(|name, _| asked.contains(name));
        after.extend(tree);
    }
    Ok(after)
}

/// The VM tests' derivations, `vm`, when the change reaches nothing they
/// read at the base, or else at the head of main recorded before it.
fn unread(
    tree: &Working,
    base: &str,
    system: &str,
    (before, recorded): (&Derivations, Option<&(String, Derivations)>),
    vm: &[String],
) -> Option<Derivations> {
    let (root, to) = (tree.root, tree.commit);
    reads::unread(root, (base, to), system, before, vm).or_else(|| {
        let (head, known) = recorded.filter(|(head, _)| head != base)?;
        reads::unread(root, (head, to), system, known, vm)
    })
}

/// The columns checks are named in: what befell each, and its name.
const NAMED: [(&str, Align); 2] = [("kind", Align::Left), ("check", Align::Left)];

/// Name each check a comparison moved, a row each of the kit's table, and
/// say how many; naming none prints nothing. Its readers (nix-offload's
/// `--changed`, merge-net) take the lines whose first word is a kind, so
/// the label line is passed over. The room is never fitted, even on a
/// terminal: a check's name is read whole, by those readers and by people
/// copying it to build, and a long VM test's name cut to fit names none.
/// One of `left`, which this run leaves unbuilt to the writers' gate
/// (`left.rs`), is named as left and not as added or changed: those
/// readers take an added or changed check of a run that passed as
/// built and passed, which this one wasn't.
fn named(comparison: &checks::Comparison, left: &[String], pen: &Pen) -> usize {
    let rows: Vec<Vec<String>> = comparison
        .kinds()
        .into_iter()
        .flat_map(|(kind, names)| {
            names.iter().map(move |name| {
                let kind = if left.contains(name) { "left" } else { kind };
                vec![kind.to_owned(), name.clone()]
            })
        })
        .collect();
    if !rows.is_empty() {
        for line in layout::table_in(&NAMED, &rows, pen, Room::Unbounded, &[]) {
            println!("{line}");
        }
    }
    rows.len()
}

/// Where nix-offload says the machine's builders: `NIX_OFFLOAD_DIR`, or
/// /run/nix-offload. In it, machines-with-standing names the standing
/// builders beside any lent one, for a build that asks for them, and store
/// the lent builder's store, while one stands.
fn offload_dir() -> PathBuf {
    env::var_os("NIX_OFFLOAD_DIR").map_or_else(|| PathBuf::from("/run/nix-offload"), PathBuf::from)
}

/// Where nix-offload says its second lent builder: `NIX_OFFLOAD_MORE_DIR`,
/// or /run/nix-offload-more, as nix-offload reads it.
fn more_dir() -> PathBuf {
    env::var_os("NIX_OFFLOAD_MORE_DIR")
        .map_or_else(|| PathBuf::from("/run/nix-offload-more"), PathBuf::from)
}

/// Run a program on the path, and give what it printed, trimmed; what it
/// says of itself goes to this one's standard error.
fn run(program: &str, arguments: &[&str]) -> Result<String, String> {
    let ran = Command::new(program)
        .args(arguments)
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|error| format!("running {program}: {error}"))?;
    if !ran.status.success() {
        return Err(format!(
            "{program} {} failed: {}",
            arguments.join(" "),
            ran.status
        ));
    }
    String::from_utf8(ran.stdout)
        .map(|said| said.trim().to_owned())
        .map_err(|_| format!("{program} {} printed what isn't text", arguments.join(" ")))
}

/// Give the cache folder: XDG's, or `~/.cache` without one.
fn cache() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache")
}

/// Give the state folder: XDG's, or `~/.local/state` without one.
fn state() -> PathBuf {
    xdg("XDG_STATE_HOME", ".local/state")
}

/// Give the folder XDG's variable names, or the one under home without it.
fn xdg(variable: &str, under_home: &str) -> PathBuf {
    env::var_os(variable)
        .filter(|folder| !folder.is_empty())
        .map_or_else(
            || PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(under_home),
            PathBuf::from,
        )
}
