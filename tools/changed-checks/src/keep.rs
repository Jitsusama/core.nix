//! `changed-checks keep-main`: keeps each head of origin's main where runs
//! are sent, once it has stood a while, so a run on a branch cut from it
//! evaluates its own tree alone.
//!
//! The first run against a new base paid for the base: on 5 November, 42
//! of the lent builder's 105 runs evaluated theirs before their own tree,
//! a median of 444 s each. Merges land in bursts, and a head that moves on
//! within two minutes is seldom anyone's base, so a head is kept once it
//! has stood that long: replaying that day's 101 heads, waiting two
//! minutes kept 74 and spared 29 of those 42 evaluations, where keeping
//! every head spared 38 for 101. By 12 November merges came faster, and
//! a keep took 3 to 8 minutes, so the wait cost more than it saved: of 23
//! runs that paid for their base from 09:00 to noon, most came 50 to 335 s
//! after it landed, before a keep begun two minutes on could finish, and 4
//! were on heads that moved on within the two minutes. A head is now kept
//! by the second look that finds it, 30 s on, which still passes over a
//! burst's middle heads, since a keep holds the loop and the next look
//! after it reads only the newest. A head is kept only where nix-offload
//! sends it, never on this machine, whose own runs are sent too, and only
//! to a builder already lent, never one asked for: a store file left
//! naming a builder whose tunnel had gone asked for one at 00:11 on 6
//! November, before nix-offload took `--never-ask`. A kept
//! head is sent again when another builder is lent, since one lent afresh
//! starts with nothing kept, as one lent that evening did; never on a
//! timer, since a builder is given back after 15 idle minutes and sending
//! on one would keep it lent all day.
//!
//! A switch leaves the keeper be, and it ends between keeps once another
//! build is installed where `--follow` names, for the service to start
//! that one: on 14 November each of the 5 switches that restarted it did
//! so mid-keep, and the one at 14:47 threw away 9 minutes of a keep and
//! the record it would have left, so the next keep evaluated whole.
//!
//! Once a head's record stands, the Mac's checks of it are kept beside
//! the loop, as its own `--keep-base` run, so a run comparing the Mac's
//! checks finds its base kept too. It never holds the loop: it's stopped
//! with all it started before the next keep, which shares its clone, and
//! when the keeper ends, and one stopped, failed or never started leaves
//! the record standing and is tried again at the next keep.
//!
//! Each lender runs are sent to keeps its own, so the head is kept on
//! each, side by side. A run takes the first lent builder or the second in
//! turn, and a keep went to one of them alone, so about half the runs on
//! the other found nothing kept: on 30 November, five gates on a lane
//! whose own keep held their base evaluated in a median 192 s, and two on
//! a lender without one took 1,212 and 1,278 s. The two lent builders are
//! kept on, and each folder `CHANGED_CHECKS_KEEP_ALSO` names, a path list,
//! for a lane runs are sent to by hand. Each lender's keep runs as this
//! program's own `--keep-base` run, with both of nix-offload's folders
//! naming that lender, since nix-offload would otherwise take the two in
//! turn, and in a clone of its own, so no keep moves another's checkout.
//!
//! A keep nothing took, since no builder there stood or answered, is sent
//! again 2 minutes on rather than 20, since it held no builder lent: on 30
//! November a lane whose builder was replaced at a switch answered nothing
//! for its first minutes, then took the keep.

use std::env;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// How often main's head is read.
pub const LOOK_EVERY: Duration = Duration::from_secs(30);

/// How long a head stands before it's kept.
pub const STOOD: Duration = LOOK_EVERY;

/// How long a head that couldn't be kept waits before it's sent again:
/// longer than a lent builder's 15 idle minutes, so a keep that fails
/// every time never holds one lent. A head that moves on is sent once it
/// stands, and one that couldn't be kept once another builder is lent.
pub const FAILED_AGAIN: Duration = Duration::from_mins(20);

/// How long a head nothing took waits before it's sent again: no builder
/// stood or answered there, so it held none lent.
pub const UNANSWERED_AGAIN: Duration = Duration::from_mins(2);

/// What a keep ends with when nothing took it: changed-checks' own
/// try-again, when no standing builder took it, and nix-offload's, when no
/// builder for the system answered.
const UNTAKEN: [i32; 2] = [75, 69];

/// The system whose checks are kept beside each head's: the Mac's.
const BESIDE: &str = "aarch64-darwin";

/// The second lent builder's folder, as nix-offload reads it.
fn more_dir() -> PathBuf {
    env::var_os("NIX_OFFLOAD_MORE_DIR")
        .map_or_else(|| PathBuf::from("/run/nix-offload-more"), PathBuf::from)
}

/// Follow origin's main, keeping each head on each lender once it has
/// stood, until stopped, or until `follow`, the installed program, is
/// another than this one and every keep under way has ended.
pub fn main(follow: Option<&Path>) {
    let url =
        env::var("CHANGED_CHECKS_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let state = crate::state().join("changed-checks");
    let dirs = lenders(
        crate::offload_dir(),
        more_dir(),
        env::var_os("CHANGED_CHECKS_KEEP_ALSO"),
    );
    let first = clone_for(&state, None);
    let mut lanes: Vec<Lane> = dirs
        .into_iter()
        .enumerate()
        .map(|(index, dir)| {
            let clone = clone_for(&state, (index > 0).then_some(dir.as_path()));
            Lane::new(dir, clone, (index > 0).then(|| first.clone()))
        })
        .collect();
    let mut aside = None;
    let mut ending = false;
    let names: Vec<String> = lanes.iter().map(Lane::name).collect();
    eprintln!(
        "changed-checks: keeping each head of {url}'s main on {} once it has stood {} s",
        names.join(", "),
        STOOD.as_secs()
    );
    loop {
        if !ending
            && let Some(installed) = follow
            && replaced(std::fs::canonicalize(installed), env::current_exe())
        {
            eprintln!(
                "changed-checks: another changed-checks is installed, so this one ends once \
                 its keeps have, for the service to start that one"
            );
            ending = true;
        }
        if let Some(ended) = look_aside(&mut aside) {
            eprintln!("changed-checks: the keep of {BESIDE}'s checks ended: {ended}");
        }
        let read = (!ending).then(|| head(&url));
        if let Some(Err(why)) = &read {
            eprintln!("changed-checks: couldn't read main's head: {why}");
        }
        for (index, lane) in lanes.iter_mut().enumerate() {
            let kept = lane.ended(Instant::now());
            if index == 0 {
                start_beside(&mut aside, kept == Some(true), || beside(&lane.clone));
            }
            let Some(Ok(newest)) = &read else { continue };
            if let Some((head, builder)) = lane.due(newest, Instant::now()) {
                // The Mac's keep reads the first lender's clone, which
                // this keep is about to move.
                if index == 0 {
                    aside = None;
                }
                lane.start(&url, &head, &builder, Instant::now());
            }
        }
        if ending && lanes.iter().all(|lane| lane.keeping.is_none()) {
            return;
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

/// The folders of the lenders main's head is kept on: the two lent
/// builders, then each in `also`, a path list, each once.
pub fn lenders(dir: PathBuf, more: PathBuf, also: Option<std::ffi::OsString>) -> Vec<PathBuf> {
    let named = also.map(|also| env::split_paths(&also).collect::<Vec<_>>());
    let mut lenders: Vec<PathBuf> = Vec::new();
    for lender in [dir, more].into_iter().chain(named.unwrap_or_default()) {
        if !lender.as_os_str().is_empty() && !lenders.contains(&lender) {
            lenders.push(lender);
        }
    }
    lenders
}

/// The keeper's clone for the lender in `dir`, under `state`: the one
/// clone it always kept, for the first, given none, and one named for each
/// other lender's folder.
pub fn clone_for(state: &Path, dir: Option<&Path>) -> PathBuf {
    match dir.and_then(Path::file_name) {
        Some(name) => state.join(format!("main-{}", name.to_string_lossy())),
        None => state.join("main"),
    }
}

/// The run that keeps the head checked out in `clone` on the lender in
/// `dir` alone: this program's own `--keep-base` run, with both of
/// nix-offload's folders naming it.
pub fn keep_run(program: &Path, clone: &Path, dir: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .arg("--keep-base")
        .current_dir(clone)
        .env("NIX_OFFLOAD_DIR", dir)
        .env("NIX_OFFLOAD_MORE_DIR", dir);
    command
}

/// A lender main's head is kept on: its folder, the keeper's clone for it,
/// a clone to make that one from, what it has kept, and the keep under way
/// there, if one is.
pub struct Lane {
    dir: PathBuf,
    clone: PathBuf,
    seed: Option<PathBuf>,
    keeper: Keeper,
    keeping: Option<Keeping>,
}

/// A keep under way on a lender: its head, the builder it went to, when it
/// began, and its run, which is stopped with all it started if the keeper
/// ends first.
struct Keeping {
    head: String,
    builder: String,
    began: Instant,
    run: Aside,
}

impl Lane {
    /// The lender in `dir`, kept from `clone`, made from `seed` when
    /// it's first needed, if one is given, rather than fetched whole.
    pub fn new(dir: PathBuf, clone: PathBuf, seed: Option<PathBuf>) -> Self {
        Self {
            dir,
            clone,
            seed,
            keeper: Keeper::default(),
            keeping: None,
        }
    }

    /// The lender's name, its folder's.
    fn name(&self) -> String {
        self.dir.file_name().map_or_else(
            || self.dir.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        )
    }

    /// The head to keep here now, and the builder lent here, as its store
    /// line names it by its host key, which is new for each one lent, so it
    /// says when what's kept is gone.
    fn due(&mut self, head: &str, now: Instant) -> Option<(String, String)> {
        if self.keeping.is_some() {
            return None;
        }
        let line = std::fs::read_to_string(self.dir.join("store")).ok();
        let builder = line
            .as_deref()
            .map(str::trim)
            .filter(|line| !line.is_empty());
        let head = self.keeper.due(head, builder, now)?;
        Some((head, builder?.to_owned()))
    }

    /// Start keeping `head` on `builder`, here.
    fn start(&mut self, url: &str, head: &str, builder: &str, now: Instant) {
        let short = head.get(..12).unwrap_or(head);
        let name = self.name();
        let started = self
            .seeded(url)
            .and_then(|()| check_out(url, &self.clone, head))
            .and_then(|()| env::current_exe().map_err(|error| format!("finding itself: {error}")))
            .and_then(|program| {
                Aside::start(keep_run(&program, &self.clone, &self.dir))
                    .map_err(|error| format!("starting its keep: {error}"))
            });
        match started {
            Ok(run) => {
                eprintln!("changed-checks: keeping {short} on {name}");
                self.keeping = Some(Keeping {
                    head: head.to_owned(),
                    builder: builder.to_owned(),
                    began: now,
                    run,
                });
            }
            Err(why) => {
                eprintln!("changed-checks: couldn't keep {short} on {name}: {why}");
                self.keeper.failed(head, builder, now);
            }
        }
    }

    /// Make the clone from the seed, once, pointing it at `url`, so a
    /// lender's first keep fetches only what the seed lacks.
    fn seeded(&self, url: &str) -> Result<(), String> {
        let Some(seed) = &self.seed else {
            return Ok(());
        };
        if self.clone.join(".git").exists() || !seed.join(".git").exists() {
            return Ok(());
        }
        let (from, into) = (seed.to_string_lossy(), self.clone.to_string_lossy());
        git(None, &["clone", "-q", "--no-checkout", &from, &into])?;
        git(Some(&self.clone), &["remote", "set-url", "origin", url])?;
        Ok(())
    }

    /// Whether the keep under way here has ended kept, once it has ended,
    /// as `Keeper::settle` reads its end.
    fn ended(&mut self, now: Instant) -> Option<bool> {
        let status = self.keeping.as_mut()?.run.child.try_wait().ok().flatten()?;
        let Keeping {
            head,
            builder,
            began,
            ..
        } = self.keeping.take()?;
        let short = head.get(..12).unwrap_or(&head);
        let (name, took) = (self.name(), now.duration_since(began).as_secs());
        let kept = self.keeper.settle(&head, &builder, status.code(), now);
        match status.code() {
            Some(0) => eprintln!("changed-checks: kept {short} on {name} in {took} s"),
            Some(code) if UNTAKEN.contains(&code) => eprintln!(
                "changed-checks: nothing took {short} on {name}, so it's sent again in {} s",
                UNANSWERED_AGAIN.as_secs()
            ),
            _ => eprintln!(
                "changed-checks: couldn't keep {short} on {name} ({status}), so it waits \
                 {} minutes or another builder",
                FAILED_AGAIN.as_secs() / 60
            ),
        }
        Some(kept)
    }
}

/// The Mac's keep of the head checked out in `clone`, as this program's own
/// `--keep-base` run there, which sends it where the Mac's runs go.
fn beside(clone: &Path) -> io::Result<Aside> {
    let mut command = Command::new(env::current_exe()?);
    command
        .args(["--keep-base", "--system", BESIDE])
        .current_dir(clone);
    Aside::start(command)
}

/// What the keeper has seen of main, which says when a head is sent.
#[derive(Default)]
pub struct Keeper {
    /// The head last read, and when it was first read.
    seen: Option<(String, Instant)>,
    /// The head last kept, and the builder it was kept on.
    kept: Option<(String, String)>,
    /// The head last sent and not kept, the builder it was sent to, and
    /// when it may be sent there again.
    failed: Option<(String, String, Instant)>,
}

impl Keeper {
    /// The head to send now, given main's head and the lent builder as read
    /// at `now`: one that has stood `STOOD`, with a builder lent that
    /// hasn't kept it, and that didn't just fail there.
    pub fn due(&mut self, head: &str, builder: Option<&str>, now: Instant) -> Option<String> {
        if self.seen.as_ref().is_none_or(|(seen, _)| seen != head) {
            self.seen = Some((head.to_owned(), now));
        }
        let builder = builder?;
        let (seen, since) = self.seen.as_ref()?;
        let stood = now.duration_since(*since) >= STOOD;
        let kept = self
            .kept
            .as_ref()
            .is_some_and(|(kept, on)| kept == head && on == builder);
        let failing = self
            .failed
            .as_ref()
            .is_some_and(|(failed, on, again)| failed == head && on == builder && now < *again);
        (stood && !kept && !failing).then(|| seen.clone())
    }

    /// Note that `head` is kept on `builder`.
    pub fn kept(&mut self, head: &str, builder: &str) {
        self.kept = Some((head.to_owned(), builder.to_owned()));
        self.failed = None;
    }

    /// Note that `head` couldn't be kept on `builder` at `now`.
    pub fn failed(&mut self, head: &str, builder: &str, now: Instant) {
        self.failed = Some((head.to_owned(), builder.to_owned(), now + FAILED_AGAIN));
    }

    /// Note how the keep of `head` on `builder` ended at `now`, by its
    /// exit code, and whether it was kept: one nothing took is sent again
    /// after `UNANSWERED_AGAIN`, and one that failed after `FAILED_AGAIN`.
    pub fn settle(&mut self, head: &str, builder: &str, code: Option<i32>, now: Instant) -> bool {
        match code {
            Some(0) => {
                self.kept(head, builder);
                true
            }
            Some(code) if UNTAKEN.contains(&code) => {
                self.failed = Some((head.to_owned(), builder.to_owned(), now + UNANSWERED_AGAIN));
                false
            }
            _ => {
                self.failed(head, builder, now);
                false
            }
        }
    }
}

/// Main's head at `url`, as the remote says it now.
pub fn head(url: &str) -> Result<String, String> {
    let said = git(None, &["ls-remote", "--exit-code", url, "refs/heads/main"])?;
    said.split_whitespace()
        .next()
        .map(str::to_owned)
        .ok_or_else(|| format!("{url} said nothing of its main"))
}

/// Put the keeper's own clone of `url`, in `clone`, at `head` with nothing
/// changed, and origin's main where the remote has it, as a run reads them.
pub fn check_out(url: &str, clone: &Path, head: &str) -> Result<(), String> {
    if !clone.join(".git").exists() {
        if let Some(parent) = clone.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("making {}: {error}", parent.display()))?;
        }
        let into = clone.to_string_lossy();
        git(None, &["clone", "-q", "--no-checkout", url, &into])?;
    }
    git(
        Some(clone),
        &[
            "fetch",
            "-q",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        ],
    )?;
    git(
        Some(clone),
        &["checkout", "-q", "--force", "--detach", head],
    )?;
    Ok(())
}

/// Run git, in `folder` when one is named, and give what it printed.
fn git(folder: Option<&Path>, arguments: &[&str]) -> Result<String, String> {
    let mut command = Command::new("git");
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    let ran = command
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
    Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
}

/// How long a stopped aside is given to end before it's killed.
const GRACE: Duration = Duration::from_secs(10);

/// Another system's keep, run beside the loop rather than in it. Dropping
/// it stops it and all it started, so it never outlives the keeper.
pub struct Aside {
    child: Child,
}

impl Aside {
    /// Start `command` as an aside, in a process group of its own, so what
    /// it starts is stopped with it.
    pub fn start(mut command: Command) -> io::Result<Self> {
        command.process_group(0).stdin(Stdio::null());
        Ok(Self {
            child: command.spawn()?,
        })
    }
}

impl Drop for Aside {
    /// Ask the aside's group to end, kill it once the aside has or the
    /// grace is up, and reap the aside.
    fn drop(&mut self) {
        let group = format!("-{}", self.child.id());
        let signal = |name: &str| {
            Command::new("kill")
                .args(["-s", name, "--", &group])
                .stderr(Stdio::null())
                .status()
        };
        let _ = signal("TERM");
        let deadline = Instant::now() + GRACE;
        while matches!(self.child.try_wait(), Ok(None)) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = signal("KILL");
        let _ = self.child.wait();
    }
}

/// Start the keep beside a head with `beside` once the head is kept. The
/// aside never changes what the keep says: one that can't start, fails or
/// is stopped leaves the record standing, and is tried again at the next
/// keep.
pub fn start_beside(
    aside: &mut Option<Aside>,
    kept: bool,
    beside: impl FnOnce() -> io::Result<Aside>,
) {
    if !kept {
        return;
    }
    match beside() {
        Ok(started) => *aside = Some(started),
        Err(why) => eprintln!("changed-checks: couldn't start the keep beside it: {why}"),
    }
}

/// How the aside ended, once it has, letting it go.
pub fn look_aside(aside: &mut Option<Aside>) -> Option<ExitStatus> {
    let ended = aside.as_mut()?.child.try_wait().ok().flatten()?;
    *aside = None;
    Some(ended)
}

/// Whether the build installed is another than the one running, both as
/// their paths resolve. A running build no longer on disk has been
/// replaced; an installed one that can't be read says nothing.
pub fn replaced(installed: io::Result<PathBuf>, running: io::Result<PathBuf>) -> bool {
    let Ok(installed) = installed else {
        return false;
    };
    !running
        .and_then(std::fs::canonicalize)
        .is_ok_and(|running| running == installed)
}

/// Keep the base's checks, what its VM tests read, and what each check read
/// alone, as keep-main asks, one keep of a base at a time. Two trace into
/// the same files, each taking the other's away, as on 13 November, when a
/// keep cut off from its machine by a reboot ran on through its grace and
/// the next keep of that base began beside it; the one waiting then finds
/// what the first kept. A base holding a tree the train already evaluated
/// takes its derivations (`by_tree.rs`), and the ones this keep evaluated
/// whole itself replace what their tree kept, since what was carried there
/// would otherwise outlast the correction. Ones it found kept, by a gate or
/// that seed, may have been carried, so they leave the tree as it was.
pub fn keep_base(
    root: &str,
    base: &str,
    system: &str,
    noted: &mut crate::runs::Run,
) -> Result<(), String> {
    let short = base.get(..12).unwrap_or(base);
    let lock = crate::cache()
        .join("changed-checks")
        .join(format!("{base}-{system}.keeping.lock"));
    let _alone = crate::turn::taken(&lock, || {
        eprintln!("changed-checks: another keep of {short} runs here, so this waits for it");
    })?;
    crate::by_tree::seed(root, base, system);
    let kept = crate::carry::keep(root, base, system, noted, |noted| {
        crate::reads::keep_base(root, base, system, noted)
    })?;
    if kept.evaluated {
        crate::by_tree::index(root, base, system);
    }
    crate::alone::keep(root, base, system, kept.carried, noted);
    eprintln!("kept {system}'s checks at {short}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Option<&str> = Some("one");

    /// A shell running `script`, as an aside.
    fn shell(script: &str) -> io::Result<Aside> {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        Aside::start(command)
    }

    /// Whether `pid` runs: a zombie only waits to be reaped. Linux says
    /// so in /proc, which the build's sandbox always has.
    #[cfg(target_os = "linux")]
    fn runs(pid: &str) -> bool {
        std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
            !stat
                .rsplit(')')
                .next()
                .unwrap_or("")
                .trim_start()
                .starts_with('Z')
        })
    }

    /// Whether `pid` is still there, zombie or not. A Mac has no /proc,
    /// and its build may not run ps, which macOS installs setuid, so this
    /// asks kill for signal 0, which only says whether the pid exists.
    #[cfg(not(target_os = "linux"))]
    fn runs(pid: &str) -> bool {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|told| told.success())
    }

    /// Whether `pid` has ended. Linux tells a zombie apart at once.
    #[cfg(target_os = "linux")]
    fn ended(pid: &str) -> bool {
        !runs(pid)
    }

    /// Whether `pid` has ended. kill can't tell a zombie from a live
    /// process, so launchd is given 5 s to reap what the aside left.
    #[cfg(not(target_os = "linux"))]
    fn ended(pid: &str) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while runs(pid) {
            if Instant::now() > deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        true
    }

    /// What `file` holds once something has written it, within 10 s.
    fn written(file: &Path) -> String {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match std::fs::read_to_string(file) {
                Ok(held) if held.ends_with('\n') => return held,
                _ if Instant::now() > deadline => panic!("nothing wrote {}", file.display()),
                _ => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    #[test]
    fn the_aside_starts_only_once_a_head_is_kept() {
        let mut aside = None;
        let mut started = false;
        start_beside(&mut aside, false, || {
            started = true;
            shell("exit 0")
        });
        assert!(
            !started,
            "no record was written, so nothing starts beside it"
        );
        start_beside(&mut aside, true, || shell("exit 0"));
        assert!(aside.is_some(), "a kept head starts the aside");
    }

    #[test]
    fn the_aside_and_what_it_started_end_once_let_go() {
        let dir = std::env::temp_dir().join(format!("keep-aside-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pids = dir.join("pids");
        let script = format!("sleep 600 & echo $$ $! > {}; wait", pids.display());
        let mut aside = None;
        start_beside(&mut aside, true, || shell(&script));
        let held = written(&pids);
        let (leader, started) = held.trim().split_once(' ').unwrap();
        assert!(
            runs(leader) && runs(started),
            "the aside and what it started run until the next keep"
        );
        drop(aside.take());
        assert!(
            ended(leader) && ended(started),
            "the keep and the aside would share the one clone"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_keep_stands_when_its_aside_cannot_start() {
        let mut aside = None;
        start_beside(&mut aside, true, || Err(io::Error::other("gone")));
        assert!(aside.is_none(), "an aside that couldn't start isn't held");
    }

    #[test]
    fn an_asides_end_is_heard_and_it_is_let_go() {
        let mut aside = Some(shell("exit 3").unwrap());
        let deadline = Instant::now() + Duration::from_secs(10);
        let ended = loop {
            if let Some(ended) = look_aside(&mut aside) {
                break ended;
            }
            assert!(Instant::now() < deadline, "the aside's end went unheard");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(ended.code(), Some(3));
        assert!(aside.is_none(), "an aside that ended is let go");
    }

    #[test]
    fn the_keeper_ends_once_another_build_is_installed() {
        let dir = std::env::temp_dir().join(format!("keep-follow-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (old, new) = (dir.join("old"), dir.join("new"));
        std::fs::write(&old, "").unwrap();
        std::fs::write(&new, "").unwrap();
        let installed = || std::fs::canonicalize(&new);
        assert!(
            !replaced(installed(), Ok(new.clone())),
            "the build installed runs"
        );
        assert!(
            replaced(installed(), Ok(old.clone())),
            "an older build runs"
        );
        assert!(
            replaced(installed(), Ok(dir.join("collected"))),
            "the running build is gone from disk"
        );
        assert!(
            !replaced(std::fs::canonicalize(dir.join("unread")), Ok(old)),
            "nothing can be read of what's installed"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_new_head_waits_until_it_has_stood() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        assert_eq!(keeper.due("a", ONE, start), None);
        assert_eq!(keeper.due("a", ONE, start + STOOD / 2), None);
        assert_eq!(keeper.due("a", ONE, start + STOOD), Some("a".to_owned()));
    }

    #[test]
    fn a_head_is_kept_by_the_second_look_at_it() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        assert_eq!(
            keeper.due("a", ONE, start + LOOK_EVERY),
            Some("a".to_owned()),
            "a head still there a look later waited longer, though most runs that paid for \
             their base came within five minutes of it landing"
        );
    }

    #[test]
    fn a_head_that_moves_on_starts_its_wait_again() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        assert_eq!(
            keeper.due("b", ONE, start + STOOD),
            None,
            "b was only just seen"
        );
        assert_eq!(
            keeper.due("b", ONE, start + STOOD * 2),
            Some("b".to_owned())
        );
    }

    #[test]
    fn nothing_is_sent_with_no_builder_lent() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", None, start);
        assert_eq!(keeper.due("a", None, start + STOOD), None);
        assert_eq!(keeper.due("a", ONE, start + STOOD), Some("a".to_owned()));
    }

    #[test]
    fn a_kept_head_is_sent_again_only_to_another_builder() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        keeper.kept("a", "one");
        assert_eq!(keeper.due("a", ONE, start + STOOD * 30), None);
        assert_eq!(
            keeper.due("a", Some("two"), start + STOOD * 30),
            Some("a".to_owned())
        );
    }

    #[test]
    fn a_head_that_failed_waits_past_a_builders_idle_spell_unless_another_is_lent() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        let tried = start + STOOD;
        keeper.failed("a", "one", tried);
        assert!(
            FAILED_AGAIN > Duration::from_mins(15),
            "a failed head waits past a builder's idle spell"
        );
        assert_eq!(keeper.due("a", ONE, tried + LOOK_EVERY), None);
        assert_eq!(
            keeper.due("a", Some("two"), tried + LOOK_EVERY),
            Some("a".to_owned())
        );
        assert_eq!(
            keeper.due("a", ONE, tried + FAILED_AGAIN),
            Some("a".to_owned())
        );
    }

    #[test]
    fn a_head_that_moves_on_is_sent_once_it_stands_whatever_failed_before() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        keeper.failed("a", "one", start + STOOD);
        let moved = start + STOOD + LOOK_EVERY;
        keeper.due("b", ONE, moved);
        assert_eq!(keeper.due("b", ONE, moved + STOOD), Some("b".to_owned()));
    }

    #[test]
    fn both_lent_builders_are_kept_on_and_each_lender_named_beside_once() {
        let (dir, more) = (PathBuf::from("/run/one"), PathBuf::from("/run/two"));
        assert_eq!(
            lenders(dir.clone(), more.clone(), None),
            [dir.clone(), more.clone()]
        );
        let also = Some(std::ffi::OsString::from("/run/three::/run/one:/run/three"));
        assert_eq!(
            lenders(dir.clone(), more.clone(), also),
            [dir, more, PathBuf::from("/run/three")],
            "each lender once, in the order named, with nothing for an empty entry"
        );
    }

    #[test]
    fn each_lender_but_the_first_has_a_clone_of_its_own() {
        let state = Path::new("/state/changed-checks");
        assert_eq!(clone_for(state, None), state.join("main"));
        assert_eq!(
            clone_for(state, Some(Path::new("/run/nix-offload-vm-6"))),
            state.join("main-nix-offload-vm-6")
        );
    }

    #[test]
    fn a_keep_goes_to_its_lender_alone() {
        let (clone, dir) = (Path::new("/clone"), Path::new("/run/nix-offload-vm-6"));
        let command = keep_run(Path::new("/bin/changed-checks"), clone, dir);
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["--keep-base"]);
        assert_eq!(command.get_current_dir(), Some(clone));
        let envs: Vec<_> = command.get_envs().collect();
        for folder in ["NIX_OFFLOAD_DIR", "NIX_OFFLOAD_MORE_DIR"] {
            assert!(
                envs.contains(&(std::ffi::OsStr::new(folder), Some(dir.as_os_str()))),
                "{folder} names the lender, or nix-offload takes the two in turn"
            );
        }
    }

    #[test]
    fn a_keep_nothing_took_is_sent_again_soon() {
        assert!(UNANSWERED_AGAIN < FAILED_AGAIN);
        for code in UNTAKEN {
            let mut keeper = Keeper::default();
            let start = Instant::now();
            keeper.due("a", ONE, start);
            let ended = start + STOOD;
            assert!(!keeper.settle("a", "one", Some(code), ended));
            assert_eq!(keeper.due("a", ONE, ended + LOOK_EVERY), None);
            assert_eq!(
                keeper.due("a", ONE, ended + UNANSWERED_AGAIN),
                Some("a".to_owned()),
                "a keep ending {code} held no builder lent"
            );
        }
    }

    #[test]
    fn a_keep_that_failed_waits_and_one_kept_is_not_sent_again() {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        let ended = start + STOOD;
        assert!(!keeper.settle("a", "one", Some(1), ended));
        assert_eq!(keeper.due("a", ONE, ended + UNANSWERED_AGAIN), None);
        assert!(
            !keeper.settle("a", "one", None, ended),
            "a killed keep failed"
        );
        assert!(keeper.settle("a", "one", Some(0), ended));
        assert_eq!(keeper.due("a", ONE, ended + FAILED_AGAIN), None);
    }

    #[test]
    fn a_lanes_keep_is_heard_once_it_ends_and_sends_nothing_while_it_runs() {
        let dir = std::env::temp_dir().join(format!("keep-lane-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("store"), "one\n").unwrap();
        let mut lane = Lane::new(dir.clone(), dir.join("clone"), None);
        let start = Instant::now();
        lane.due("a", start);
        assert_eq!(
            lane.due("a", start + STOOD),
            Some(("a".to_owned(), "one".to_owned()))
        );
        lane.keeping = Some(Keeping {
            head: "a".to_owned(),
            builder: "one".to_owned(),
            began: start,
            run: shell("exit 0").unwrap(),
        });
        assert_eq!(lane.due("a", start + STOOD), None, "a keep is under way");
        let deadline = Instant::now() + Duration::from_secs(10);
        let kept = loop {
            if let Some(kept) = lane.ended(start + STOOD) {
                break kept;
            }
            assert!(Instant::now() < deadline, "the keep's end went unheard");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert!(kept);
        assert!(lane.keeping.is_none(), "an ended keep is let go");
        assert_eq!(lane.due("a", start + STOOD * 3), None, "a is kept on one");
        std::fs::write(dir.join("store"), "two\n").unwrap();
        assert_eq!(
            lane.due("a", start + STOOD * 3),
            Some(("a".to_owned(), "two".to_owned())),
            "a builder lent afresh there gets it again"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
