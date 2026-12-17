//! The net under main: merges land on their own checks, VM tests aside,
//! and the net runs every check each one changed after it lands.
//!
//! `merge-net watch` follows origin's main from its own checkout. For each
//! new head it asks changed-checks which checks moved since the last head
//! whose checks all passed, and runs each of them, the VM tests last,
//! through `nix-offload there`, which sends it to the builders, twelve at
//! once or the count `MERGE_NET_AT_ONCE` says in its environment, as bulk
//! where nix-offload takes it, so sessions' runs go first. A
//! test that fails twice at a commit fails for real: the net finds which
//! merge broke it, holds switching on it (`hold.json`) and writes a
//! finding for its owner, naming every pull request merged since the last
//! green head: whoever merged it fixes it forward or reverts it, and the
//! net reverts nothing. A held test runs first at each new head, and its
//! pass lifts the hold and writes that it is mended. One that fails and
//! then passes goes on the quarantine list (a file for each test,
//! `quarantine.rs`) instead, and no merge is held for it. It starts
//! nothing while the machine is held or paused (`holds.rs`, `state.rs`).
//! `watch.rs` says what a round does and what the quick look beside it runs
//! every five minutes, `watch/settling.rs` how what they found settles
//! beside the next, and `state.rs` what it keeps, and where.
//!
//! `merge-net needs`, on a branch, says whether its change runs VM tests
//! before it merges, rather than after on the net, and which: a change to
//! what can leave a machine unable to boot, unlock or sign in, which a
//! revert after the fact comes too late for (`must-run.txt`). It names
//! too each VM test that owns a file the change touches, whose subtests
//! that reach it run first with `run-subtests --there` (`owners/`).
//! Which moved it reads from a run that passed at a clean head, and asks
//! changed-checks only where none did (`gated.rs`, `needs.rs`).
//!
//! `merge-net ready COMMIT`, asked before a branch's head merges, exits 0
//! only when the head sits on origin's main as it is now and changed-checks
//! built what it named there (`ready/`), and otherwise says what to run,
//! or that main already holds the head.
//! It is a command its writer runs alone: nothing queues a head, nothing
//! holds it for another's gate, and nothing merges it but its writer.
//! Until 7 December it held a head while a gate that started before its
//! own, and shared one of its files, still ran, so changes merged in the
//! order their gates started: a queue of heads, which went with the
//! train. A change that passed, and that main then moved beside, takes
//! main in, and `ready` starts its run again itself, in the asking tree,
//! where nothing else goes there (`rerun.rs`). Until 7 December such a
//! change boarded a merge train, which merged every change aboard on one
//! run: a queue that held each change behind every other's, where two
//! that break each other on main are mended by whoever landed second.
//!
//! `merge-net status` says where the net is.
//!
//! `watch --branch` follows another branch than main, and lands what it
//! lists as quarantined there, to prove the net on a throwaway branch; `MERGE_NET_STATE` then
//! names a state folder of its own, so its hold stops no switch.
//!
//! `watch --follow PATH` names the installed merge-net: once that is
//! another build than the one running, the watch finishes its round and
//! ends, for its unit to start the new one, which takes up what the searches
//! left from what was recorded, rather than a switch stopping it and losing
//! every run in flight.
//!
//! `merge-net --help` says how each is asked (`command.rs`).

mod answers;
mod apart;
mod candidates;
mod command;
mod comments;
mod earlier;
mod elsewhere;
mod gated;
mod gits;
mod going;
mod green;
mod holds;
mod lists;
mod macs;
mod manager;
mod movers;
mod needs;
mod owners;
mod pulls;
mod quarantine;
mod ready;
mod rerun;
mod rules;
mod running;
mod stall;
mod state;
mod status;
mod subtests;
mod watch;
mod whole;
mod world;

use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use command::Asked;
use state::{State, short};
use watch::Round;
use world::Real;

/// Where the net watches unless `MERGE_NET_REPOSITORY` names another.
const REPOSITORY: &str = "https://github.com/Jitsusama/core.nix";

/// The system whose checks the net runs.
const SYSTEM: &str = "x86_64-linux";

fn main() -> ExitCode {
    // The kit reads the words, answering help and refusing what's asked
    // wrongly. What was asked then runs outside it, since each subcommand
    // says its own lines and ends 0 or 1, which the merge gate and every
    // session's gate read as they are.
    let mut asked = None;
    let read = terminal_kit::main(&command::help(), env!("CARGO_PKG_VERSION"), |context| {
        asked = Some(command::asked(&context.args)?);
        Ok(())
    });
    let Some(asked) = asked else {
        return read;
    };
    let done = match asked {
        Asked::Watch {
            from,
            branch,
            once,
            follow,
        } => watching(from, branch, once, follow),
        Asked::Needs { base, touched } => needs::needs(&base, touched),
        Asked::Ready { commit } => ready::stands::asked(&commit, &ready),
        Asked::Status => Ok(status::say()),
        Asked::RunAgain { commit } => rerun::again(&commit),
        Asked::Read { commit, id } => ready::pull::his_side::write(&commit, &id),
    };
    done.unwrap_or_else(|why| {
        // Written: printed to a full log it panicked, ending 101, not failed.
        let _ = writeln!(std::io::stderr(), "merge-net: {why}");
        ExitCode::FAILURE
    })
}

/// Follow `branch`, a round at a time, until stopped, or once with `once`.
fn watching(
    from: Option<String>,
    branch: String,
    once: bool,
    follow: Option<PathBuf>,
) -> Result<ExitCode, String> {
    let mut state = State::from_env();
    state.make()?;
    // Taken before anything runs, and said in the net's own log.
    watch::take_count(&mut state);
    let state = state;
    let world = Real {
        state: state.root.clone(),
        checkout: state.root.join("core"),
        url: env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| REPOSITORY.to_owned()),
        system: SYSTEM.to_owned(),
        booted: holds::booted().unwrap_or(0),
        branch,
        moving: std::sync::Mutex::new(()),
        dropped: std::sync::Mutex::default(),
        lasted: std::sync::Mutex::default(),
        follow,
    };
    // With nothing passed yet, the first round starts where it's told, or
    // at main's head as it is now, which it takes as passing. It's written
    // down at once, so a first round cut short, by a hold or a restart,
    // starts from the same place when it runs again.
    let start = match (state.heads().0, from) {
        (Some(passed), _) => passed,
        (None, Some(from)) => from,
        (None, None) => watch::World::head(&world)?,
    };
    if state.heads().0.is_none() {
        state.set_heads(&start, &start)?;
    }
    state.say(&format!(
        "watching {}'s {} from {}",
        world.url,
        world.branch,
        short(&start)
    ));
    // What a round found settles beside the rounds after it, so a merge
    // waits behind the round's tests alone. The net ends only once the
    // settler has finished what it was handed.
    let settler = watch::Settler::new(&world, &state).trailing(!once);
    let done = AtomicBool::new(false);
    let ended = std::thread::scope(|scope| {
        settler.start(scope);
        if !once {
            scope.spawn(|| watch::quick(&world, &state, &settler, &done));
            // Beside the rounds, which never wait on it (`elsewhere/again.rs`).
            scope.spawn(|| {
                world.makes_again(&|| !done.load(Ordering::Relaxed) && !settler.leaving());
            });
            // Never joined: it ends with the net, which it aborts if hung.
            let guarded = State::at(state.root.clone());
            std::thread::spawn(move || stall::guard(&guarded));
        }
        let ended = rounds(&world, &state, &start, &settler, once);
        done.store(true, Ordering::Relaxed);
        settler.close();
        ended
    });
    if once && settler.error().is_some() {
        return Ok(ExitCode::FAILURE);
    }
    ended
}

/// Run round after round, or one with `once`, until another merge-net is
/// installed where the watch follows.
fn rounds(
    world: &Real,
    state: &State,
    start: &str,
    settler: &watch::Settler,
    once: bool,
) -> Result<ExitCode, String> {
    loop {
        let began = state::now();
        let round = watch::round_beside(world, state, start, settler);
        // A round another build replaced runs to its end, and what it
        // settles is the new build's, taken up from what was recorded.
        if !once && watch::World::superseded(world) {
            state.say(
                "another merge-net is installed, so this one ends with its round, leaving \
                 what it settles to that one",
            );
            // An end at once, since the scope would wait for the searches
            // under way, which the new build takes up from disk. It's the
            // kit's, so the code is the table's 0 as any other end is.
            return Ok(settler.leave(|| terminal_kit::Exit::Done.end_now()));
        }
        // A round that didn't end is said, and rounds that go on not
        // ending are told as main unwatched (`watch/unwatched.rs`).
        let rest = watch::unended(state, &round, (began, state::now()));
        if once {
            return Ok(if matches!(round, Ok(Round::Passed(_) | Round::Idle)) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        std::thread::sleep(std::time::Duration::from_secs(rest));
    }
}

/// The recent passed runs that could be `commit`'s change, as
/// `candidates::could_be` chooses them from what git says of each in
/// the repo at `repo`.
fn candidates_at(
    repo: &Path,
    commit: &str,
    main: &str,
    files: &[String],
    records: &[String],
) -> Result<Vec<String>, String> {
    let subjects = lines(&git_at(
        repo,
        &["log", "--format=%s", &format!("{main}..{commit}")],
    )?);
    let said = logged(repo, records, &["--format=%H%x01%s"]);
    let touched = |records: &[String]| logged(repo, records, &["--format=%x01%H", "--name-only"]);
    Ok(candidates::could_be(
        records,
        said.as_deref(),
        &subjects,
        touched,
        files,
    ))
}

/// Say whether `commit`, by its whole name, may merge: on origin's main as
/// `main` has it, with what changed-checks named there built
/// (`ready/stands.rs` names the commit and reads main).
fn ready(commit: &str, main: &str) -> Result<ExitCode, String> {
    let holds = |older: &str, newer: &str| {
        crate::gits::git()
            .args(["merge-base", "--is-ancestor", older, newer])
            .status()
            .is_ok_and(|status| status.success())
    };
    if holds(commit, main) {
        // Asked of a head main already held, `ready` said no run had
        // passed there, and how to bring one from another machine. Git
        // says this and no rule of main's, so an older merge-net says
        // it too, with nothing built.
        let (main, commit) = (short(main), short(commit));
        eprintln!(
            "merge-net: origin's main ({main}) already holds {commit}, so nothing of it is \
             left to merge"
        );
        return Ok(ExitCode::FAILURE);
    }
    if let Some(said) = ready::built::older_than(main) {
        return Ok(ready::handed::on(commit, main, &said));
    }
    ready::stands::forewarn(commit);
    if let Some(crosses) = ready::pull::crosses::crossing(Path::new("."), commit, main)? {
        eprintln!("merge-net: {crosses}");
        return Ok(ExitCode::FAILURE);
    }
    if let Some(held) = ready::pull::held::told(commit, main)? {
        eprintln!("merge-net: {held}");
        return Ok(ExitCode::FAILURE);
    }
    if let Some(unread) = ready::pull::his_side::told(Path::new("."), commit, main)? {
        eprintln!("merge-net: {unread}");
        return Ok(ExitCode::FAILURE);
    }
    let on_main = |base: &str| holds(base, main);
    if !holds(main, commit) {
        // On 15 November #4791 rebased four times in 20 minutes as main
        // moved eight times, none of them in its files, and no rebase ran
        // anything again. A head behind main is judged as a rebased one
        // is, by its own run first. Main's rules for which VM tests run
        // may have moved past its base: whether what needs said of it
        // still speaks for them is judged where needs is heard
        // (`rules/heard.rs`), by the list that answered, not by the base. On 4
        // December a head whose base lacked the newest change to the
        // rules was refused here outright, and five open changes whose
        // files the new area didn't name each took main in and ran their
        // gate again.
        return by_change(commit, main, &on_main);
    }
    if !ready::built_there(&ready::record(commit), &on_main) {
        return by_change(commit, main, &on_main);
    }
    let files = touched_in(Path::new("."), main, commit)?;
    Ok(may_merge(
        commit,
        main,
        &[commit],
        &files,
        &format!(
            "ready: {} sits on origin's main and changed-checks built what it named there",
            short(commit)
        ),
    ))
}

/// Says when no review round of ours read `commit`, and lets it merge
/// anyway. Joel ruled on 2 December that our changes merge once their gate
/// is green, with the round running beside them and its findings landing as
/// the next change, so an unread head is told, not held. A head moving
/// flake.lock to pins not vouched for as ours is held, since what it
/// brings in nobody of ours wrote, and the `Err` says why. So is one a
/// round left a critical finding for, which its owner decides before the
/// merge (`earlier/critical.rs`): asked first, on each way to a merge.
fn round_beside(commit: &str, main: &str, files: &[String]) -> Result<(), String> {
    if let Some(said) = earlier::critical::held(commit) {
        return Err(said);
    }
    let judged = earlier::same::read_by_a_round(commit, main, files);
    if let Some(told) = earlier::same::beside(judged)? {
        eprintln!("merge-net: {told}");
    }
    Ok(())
}

/// Say `ready` of `commit`, whose checks passed at `passes`, once each
/// step of its own is done (`ready/own.rs`), no round holds it and the
/// checks that judge the whole tree pass at what it lands as
/// (`ready/merged.rs`).
fn may_merge(commit: &str, main: &str, passes: &[&str], files: &[String], said: &str) -> ExitCode {
    may_merge_with(commit, main, passes, files, &[], said)
}

/// [`may_merge`], with the checks of `also` built at what `commit`
/// lands as too: those an earlier pass named, where main has since
/// moved what it read (`ready/overlap.rs`).
fn may_merge_with(
    commit: &str,
    main: &str,
    passes: &[&str],
    files: &[String],
    also: &[String],
    said: &str,
) -> ExitCode {
    let own = ready::own::At {
        commit,
        main,
        passes,
        files,
    };
    let Some(draft) = ready::own::done(&own) else {
        return ExitCode::FAILURE;
    };
    if let Err(said) = round_beside(commit, main, files).and_then(|()| {
        // Last, as the one step that builds: a head refused above is
        // refused without it. A pass lent across pages has them read.
        let of = ready::merged::held::Head::by(commit, main, passes);
        ready::merged::weighed(&of, &ready::writers::lent::with(passes, also))
    }) {
        eprintln!("merge-net: {said}");
        return ExitCode::FAILURE;
    }
    let said = &ready::writers::lent::beside(said);
    let merges = |marked| ready::stands::merges(commit, files, said, marked);
    let yes = |marked| ready::pull::host::then(commit, || merges(marked));
    ready::stands::yes(commit, &|| draft.then(&own, &yes))
}

/// Whether `needs` was asked of `commit`'s change, at it, at one of
/// `passes` or at an earlier commit of the same change, with an answer
/// that speaks for main's rules as they are now (`rules/heard.rs`). On 15
/// November #4653 merged at a rebase onto #4770, which added the rule
/// that its initrd moved, after needs had been asked only at commits
/// whose base lacked it.
fn needs_heard(
    commit: &str,
    main: &str,
    passes: &[&str],
    files: &[String],
) -> Option<gated::Heard> {
    let judge = rules::heard::Judge::at(main, files);
    let speaks = |head: &str, list: Option<&str>| judge.speaks(head, list);
    let mut asked: Vec<&str> = passes.to_vec();
    asked.push(commit);
    gated::heard(&asked, &speaks).or_else(|| {
        let (at, records) = (Path::new("."), ready::recent_records());
        let found = earlier::same::same_change(at, commit, main, files, &records, gits::patch_id);
        let earlier = carried_of(at, main, commit, found);
        gated::heard(
            &earlier.iter().map(String::as_str).collect::<Vec<_>>(),
            &speaks,
        )
    })
}

/// Those of `found`, the earlier commits the id of `commit`'s change
/// found, whose `needs` answer is carried to it: as a pass is, only to
/// the head's own tree (`gits::carried`).
fn carried_of(repo: &Path, main: &str, commit: &str, mut found: Vec<String>) -> Vec<String> {
    // One with only mycelium's pages apart is carried to as well.
    let recut = |passed: &str| ready::writers::lent::recut(repo, main, passed, commit);
    found.retain(|passed| gits::carried(repo, main, passed, commit) || recut(passed));
    found
}

/// What to do about `commit`, which must run again: wait for the run
/// `ready` started for it in this tree, or run it, where it was left to
/// its author (`rerun.rs`). With it, whether this ask sent the change
/// to run again, as one left to its author is.
fn run_again(commit: &str) -> (bool, String) {
    let gates = going::folder()
        .map(|folder| going::gates(&folder))
        .unwrap_or_default();
    let offered = env::current_dir()
        .ok()
        .map(|here| rerun::offer(&here, commit, &gates));
    let sent = offered.as_ref().is_none_or(|offered| offered.sent);
    let said = offered.and_then(|offered| offered.said).unwrap_or_else(|| {
        format!(
            "run changed-checks at {}, committed so it's sent, which builds only what \
                 the rebase moved, and merge again",
            short(commit)
        )
    });
    (sent, said)
}

/// A head whose pass at `checked` main's moves in `shared` left stale,
/// as `ready/stale.rs` settles it, and the name of the cause those
/// moves weren't weighed at the merge for in place of that.
struct Stale<'a> {
    commit: &'a str,
    main: &'a str,
    checked: &'a str,
    shared: &'a [String],
    files: &'a [String],
    unweighed: &'static str,
}

impl ready::stale::Asks for Stale<'_> {
    fn round(&self) -> Result<(), String> {
        round_beside(self.commit, self.main, self.files)
    }

    fn bring_up(&self) -> ready::brought::Brought {
        ready::brought::here(self.commit, self.main).after(&format!(
            "the same change passed at {}, but origin's main has since moved {}, which \
             its run didn't see",
            short(self.checked),
            ready::plainly(&self.shared.join(", "))
        ))
    }

    fn take_main_in(&self) -> String {
        ready::passes::behind(self.commit, self.main, self.checked, self.shared)
    }

    fn own_steps(&self) -> ready::own::Stands {
        ready::own::standing(&ready::own::At {
            commit: self.commit,
            main: self.main,
            passes: &[self.commit, self.checked],
            files: self.files,
        })
    }

    fn run_again(&self) -> (bool, String) {
        let (sent, said) = run_again(self.commit);
        let said = format!(
            "the same change passed at {}, but main has since moved {}; {said}",
            short(self.checked),
            ready::plainly(&self.shared.join(", "))
        );
        (sent, said)
    }

    fn keep(&self) {
        self.keep_at(self.commit);
    }

    fn keep_at(&self, head: &str) {
        answers::keep_unweighed(head, self.shared, self.unweighed);
    }

    fn tell(&self, said: &str) {
        eprintln!("merge-net: {said}");
    }
}

/// Where `commit` stands against origin's main at `main`, as `ready` says
/// it: on it, or behind it and merging as it stands.
fn stands(commit: &str, main: &str, behind: bool) -> String {
    if behind {
        format!(
            "{} is behind origin's main, {}, and merges as it stands,",
            short(commit),
            short(main)
        )
    } else {
        format!("{} sits on origin's main,", short(commit))
    }
}

/// Whether `commit`, a head on `main` with no run of its own, is ready by
/// an earlier commit of the same change, saying what to do when it isn't.
fn by_change(commit: &str, main: &str, on_main: &dyn Fn(&str) -> bool) -> Result<ExitCode, String> {
    let earlier::Judged {
        stands,
        behind,
        files,
        before,
    } = earlier::judged(commit, main, on_main)?;
    match before {
        ready::Before::Clean(checked) => {
            let said = format!(
                "ready: {stands} and changed-checks built what it named at {}, the same \
                 change, whose files main hasn't moved since",
                short(&checked)
            );
            return Ok(may_merge(commit, main, &[&checked], &files, &said));
        }
        ready::Before::Shares(checked, shared) => {
            let passes = |said: &str| may_merge(commit, main, &[commit, &checked], &files, said);
            let quarantine = quarantine::at(&git, commit);
            if let Some(said) = lists::say(commit, &shared, &quarantine, &passes) {
                return Ok(said);
            }
            // A pass stands at a merge git makes with no conflict, and
            // the net judges the two together (`ready/once.rs`).
            let at = (commit, main, checked.as_str());
            if let Some(said) = ready::once::says(at, &shared, &stands, &passes) {
                return Ok(said);
            }
            // What main moved is weighed here, at the merge, where that
            // weighs what a run at a head that took main in would
            // (`ready/overlap.rs`); else the head takes main in, as it
            // did, and is told why where that is the change's
            // (`Uncarried::said`). Said or not, a run again this ask
            // sends keeps the cause's name, so each can be counted.
            let passes = [commit, checked.as_str()];
            let heard = || ready::own::heard_at(commit, main, &passes, &files);
            let here = ready::overlap::Here {
                commit,
                checked: &checked,
                main,
                shared: &shared,
                files: &files,
                heard: &heard,
                behind,
                on_main,
            };
            let unweighed = match ready::overlap::weighs_here(&here) {
                Ok(built) => return Ok(ready::weighed::merges(&here, &stands, &files, built)),
                Err(why) if why.ends_the_ask() => return Ok(ready::stands::unlearnt()),
                Err(why) => why.cause.name(),
            };
            ready::stale::settle(
                behind,
                &Stale {
                    commit,
                    main,
                    checked: &checked,
                    shared: &shared,
                    files: &files,
                    unweighed,
                },
            );
        }
        ready::Before::Unchecked => {
            let passes = |said: &str| may_merge(commit, main, &[commit], &files, said);
            return Ok(ready::unchanged::or_ungated(
                commit, main, &stands, &files, on_main, &passes,
            ));
        }
    }
    Ok(ExitCode::FAILURE)
}

/// The files `to` changes from `from` in the repo at `repo`, renames
/// apart, so a file moved away is named on both sides and a lock renamed
/// out of the way is still seen as touched. They're read as git writes
/// them with `-z`, unquoted, so a path with a tab or a quote in it is named
/// as the tree has it rather than in git's quoting, which matches no file.
/// No space is cut from either end, which a path may begin or end with.
fn touched_in(repo: &Path, from: &str, to: &str) -> Result<Vec<String>, String> {
    Ok(said_at(
        repo,
        &["diff", "--name-only", "--no-renames", "-z", from, to],
    )?
    .split('\0')
    .filter(|path| !path.is_empty())
    .map(str::to_owned)
    .collect())
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

/// What `git log` says of each of `commits`, in `format`, from one git for
/// them all, in the repo at `repo`: its subject, or what it changed in its
/// own commit, for `candidates::could_be`. A commit this clone lacks is
/// left out, and asked of no remote: a partial clone fetches each one
/// it is named and lacks, a fetch a commit, which no remote has where
/// another clone made it (`ready/partial.rs` has the day's figures).
fn logged(repo: &Path, commits: &[String], format: &[&str]) -> Option<String> {
    let mut log = crate::gits::git()
        .current_dir(repo)
        .env("GIT_NO_LAZY_FETCH", "1")
        .args(["log", "--no-walk=unsorted", "--ignore-missing", "--stdin"])
        .args(format)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    {
        use std::io::Write;
        // git reads every name before it prints, so this can't fill the
        // pipe it writes to.
        log.stdin
            .take()?
            .write_all(commits.join("\n").as_bytes())
            .ok()?;
    }
    let said = log.wait_with_output().ok()?;
    said.status
        .success()
        .then(|| String::from_utf8_lossy(&said.stdout).into_owned())
}

fn git(arguments: &[&str]) -> Result<String, String> {
    git_at(Path::new("."), arguments)
}

/// What git says, run in the repo at `repo`, cut at both ends.
fn git_at(repo: &Path, arguments: &[&str]) -> Result<String, String> {
    said_at(repo, arguments).map(|said| said.trim().to_owned())
}

/// What git says, run in the repo at `repo`, whole.
fn said_at(repo: &Path, arguments: &[&str]) -> Result<String, String> {
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(arguments)
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    if !ran.status.success() {
        return Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&ran.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// Runs git in `repo` with no user's or system's config, so the test
    /// reads the same wherever it runs, and gives what it printed. The
    /// other modules' tests run their git through it too. A word that
    /// holds `HEAD` in other letters is refused (`gits::folds_to_head`),
    /// whatever git would take it as: a disk that folds case reads a
    /// branch named so as `HEAD` itself.
    pub(crate) fn git_in(repo: &Path, arguments: &[&str]) -> String {
        assert!(
            !arguments.iter().any(|word| gits::folds_to_head(word)),
            "git {arguments:?} holds HEAD in other letters: where a disk folds case a \
             branch named so is read as HEAD itself, so name it another way, as `topic`"
        );
        let ran = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(arguments)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            // Run under a hook, git names its own repository in these,
            // and the cases would make their commits there.
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        assert!(ran.status.success(), "git {arguments:?}: {ran:?}");
        String::from_utf8_lossy(&ran.stdout).trim().to_owned()
    }

    /// An empty repository in a folder of the temporary one named for
    /// `name`, on main.
    pub(crate) fn scratch(name: &str) -> PathBuf {
        let repo = env::temp_dir().join(format!("merge-net-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q", "-b", "main"]);
        repo
    }

    #[test]
    #[should_panic(expected = "holds HEAD in other letters")]
    fn a_case_that_names_a_branch_a_folding_disk_reads_as_head_is_refused() {
        git_in(Path::new("."), &["rev-parse", "refs/heads/head"]);
    }

    #[test]
    fn a_needs_answer_is_carried_to_the_same_change_made_again_and_not_to_another() {
        let (repo, [base, passed, other, main, head]) = made_again("needs-carried");
        let kept = carried_of(&repo, &main, &head, vec![other.clone(), passed.clone()]);
        // Told the base as main, the head is read as cut from there,
        // moving main's file itself, and is no one's change made again.
        let older = carried_of(&repo, &base, &head, vec![other, passed.clone()]);
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            [kept, older],
            [vec![passed], Vec::new()],
            "a needs answer wasn't carried to the same change made again on a main that \
             moved, was carried to a commit that makes another tree, or each commit's \
             base wasn't read against the main handed on"
        );
    }

    /// A change made twice and another beside it, in a repository named
    /// for `name`: the base each is cut from, the change, another
    /// change, a main that has moved another file since, and the change
    /// made again on that main.
    pub(crate) fn made_again(name: &str) -> (PathBuf, [String; 5]) {
        let repo = scratch(name);
        fs::write(repo.join("w"), "a\n").unwrap();
        git_in(&repo, &["add", "w"]);
        let base = commit(&repo, "a\n");
        let passed = commit(&repo, "a\nb\n");
        git_in(&repo, &["checkout", "-q", &base]);
        let other = commit(&repo, "a\nc\n");
        // Main moves another file, and the change is made again on it.
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("moved"), "since\n").unwrap();
        git_in(&repo, &["add", "moved"]);
        let main = commit(&repo, "a\n");
        let head = commit(&repo, "a\nb\n");
        (repo, [base, passed, other, main, head])
    }

    /// Commits `words` as the file `w` and gives the commit.
    pub(crate) fn commit(repo: &Path, words: &str) -> String {
        fs::write(repo.join("w"), words).unwrap();
        git_in(repo, &["commit", "-qam", "w"]);
        git_in(repo, &["rev-parse", "HEAD"])
    }
}
