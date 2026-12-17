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
//! sends it, never on this machine unless asked with `--here` (below),
//! since its own runs are sent too, and only to a builder already lent, never one asked for: a store file left
//! naming a builder whose tunnel had gone asked for one at 00:11 on 6
//! November, before nix-offload took `--never-ask`. A kept
//! head is sent again when another builder is lent, since one lent afresh
//! starts with nothing kept, as one lent that evening did; never on a
//! timer, since a builder is given back after 15 idle minutes and sending
//! on one would keep it lent all day.
//!
//! nix-offload copies a keep's record from the builder that made it to
//! the other lent builder and to each lender `NIX_OFFLOAD_KEEP_ALSO`
//! names, so a head is kept on every builder gates go to. On 29 November
//! about half the gates went to a builder the keep never reached, vm-6's
//! among them, and their median evaluation took 1,212 s against 192 s on
//! one it had. Any of those builders lent afresh has the head sent again.
//! A keep nothing took is sent again in two minutes rather than twenty,
//! since a builder replaced by a switch turns keeps away for about that,
//! five times in a row, then waits the twenty, so a builder that never
//! takes it holds none lent.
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
//! With `--here` the keeper keeps each head on this machine instead, for
//! one that builds for itself and has no builder lent to it. On 5
//! December such a machine kept nothing, since no store line named a
//! builder, so the first gate to meet each new main evaluated it: 965 s
//! of one gate's 2,142 s for 521dca69d148, and 479 s of another's
//! 1,010 s. The keep is sent as any is, and nix-offload runs it on such a
//! machine in one of the four turns its gates take, waited for
//! (`sent.rs`), and one that waits its longest is sent again soon. It
//! counts those turns among the runs of one account that share a runtime
//! folder, so the keeper is started as the gates are, or it is a run
//! beside theirs. A first cut ran the keep as this
//! program's own `--keep-base --here` run, which takes none of those
//! turns: its round on 5 December (#8185, F18) found it would evaluate
//! main whole beside the four. A run started with `--here` by hand takes
//! none of them either, so a keep can evaluate beside one, as two gates
//! do. A machine that doesn't build for itself keeps nothing here, and
//! says so: its keep would go to a builder. The Mac's checks aren't kept
//! beside it: a machine with no Mac near it compares none, and sent as
//! the head's are they would be a second whole evaluation in a turn.
//!
//! A set of machines that take gates and lend each other nothing keeps a
//! head on one of them and shares it (`shared.rs`): the keep there, a
//! keeper's with `--here` or a `--keep-base --here` run sent it, is told a
//! folder by `CHANGED_CHECKS_SHARE_TO`, and lays in it a mark as it begins
//! and each record as it stands, for whatever reaches those machines to
//! carry to each one's record folder. A gate on any of them reads a record
//! carried in as one kept there, waits for one whose mark says it is being
//! kept, and with neither evaluates its base as before, saying which. On
//! 16 December nineteen such machines took gates, no builder was lent, so
//! this keeper sent nothing, and 37 of 48 gates evaluated their base.
//!
//! The keeper's clone stands under the account's state, where a fence
//! holds a clone's config and hooks and can't hold a name not yet there.
//! A file named `commondir` in a git folder sends git to another folder
//! for its config, hooks, refs and objects, as a linked worktree's does
//! by design, so one a session's command planted in the clone would have
//! the keeper's next fetch read that folder's config and run its hooks as
//! the account, outside any fence. The keeper therefore names the clone's
//! own git folder in `GIT_COMMON_DIR` as it starts, which outranks the
//! file, for itself and all it starts: each of those runs git in the
//! clone or in none, the keep sent from it and the Mac's beside it
//! among them, and nix fetches each input of core's as an archive, with
//! no git. Of the keep it sends, nix-offload heeds the name in the gits
//! that find the base and main's quarantine list, and takes it off those
//! that read the clone to send it. Only the git that makes the clone
//! isn't told it, since told of a folder not yet there it makes none
//! ([`asking`]). A clone whose git folder can't be named from the root
//! is kept from nothing: the keeper says so and ends ([`own`]).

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

/// How long a head no builder took waits before it's sent again: a
/// builder replaced at a switch turns keeps away for a minute or two,
/// and a keep sent on to no builder holds none lent.
pub const UNANSWERED_AGAIN: Duration = Duration::from_mins(2);

/// How many times in a row a head is sent again soon before it waits as a
/// failure does: about ten minutes outlasts a builder replaced at a
/// switch, and a builder that never takes the record, as one root never
/// vouches for, then holds the lent builders lent no longer than a keep
/// that fails.
pub const SOON_TRIES: u32 = 5;

/// How long a head whose keep ended `kept` waits before it's sent again,
/// or none once it's kept: a keep nothing took, or that some builder
/// lacks, is sent again soon, and one that failed or wasn't sent at all
/// waits as long as a failure.
pub fn again_after(kept: &Result<bool, String>) -> Option<Duration> {
    match kept {
        Ok(true) => None,
        Ok(false) => Some(UNANSWERED_AGAIN),
        Err(_) => Some(FAILED_AGAIN),
    }
}

/// The system whose checks are kept beside each head's: the Mac's.
const BESIDE: &str = "aarch64-darwin";

/// What `keep-main` was asked, from the words after it: the program to
/// follow, when one is named, and whether heads are kept on this machine.
/// Nothing when a word is neither, or `--follow` names no program, as
/// when an option follows it.
pub fn asked(words: &[String]) -> Option<(Option<&Path>, bool)> {
    let (mut follow, mut here) = (None, false);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            // `--follow --here` named a program called `--here` and kept
            // nothing here, saying nothing (#8185's second round, F27).
            "--follow" => {
                follow = Some(Path::new(
                    words.next().filter(|program| !program.starts_with("--"))?,
                ));
            }
            "--here" => here = true,
            _ => return None,
        }
    }
    Some((follow, here))
}

/// What a keeper that keeps heads here counts as its builder: this
/// machine, which is never lent afresh, so a head kept here is kept once.
const THIS_MACHINE: &str = "this machine";

/// Where a head is kept: on this machine when `here`, whatever is lent,
/// and otherwise on the builders `lent`, or nowhere while none stands.
pub fn kept_on(here: bool, lent: Option<String>) -> Option<String> {
    if here {
        Some(THIS_MACHINE.to_owned())
    } else {
        lent
    }
}

/// Keep a head on this machine with `keep`, which sends it as any keep
/// is sent: only where the machine `builds_itself`, as nix-offload said
/// when it could be asked, does nix-offload run what it's sent here, in
/// its turn. Anywhere else the keep would go to a lent builder, or
/// nowhere, so it isn't sent and says which it was.
pub fn keep_here(
    builds_itself: Option<bool>,
    keep: impl FnOnce() -> Result<bool, String>,
) -> Result<bool, String> {
    match builds_itself {
        Some(true) => keep(),
        Some(false) => Err(
            "nix-offload doesn't say this machine builds for itself, so nothing it's sent \
             runs here"
                .to_owned(),
        ),
        None => Err(
            "nix-offload couldn't be asked whether this machine builds for itself, so \
             nothing was sent"
                .to_owned(),
        ),
    }
}

/// What the keeper says of the head `short`, sent and not kept, that is
/// sent again `after`: with `here` no builder was asked, so it names the
/// turn it waited for and none of them.
pub fn unkept(here: bool, short: &str, after: Duration) -> String {
    let after = after.as_secs();
    if here {
        format!(
            "changed-checks: {short} got no turn on this machine, so it's sent again in \
             {after} s"
        )
    } else {
        format!(
            "changed-checks: nothing took {short}, or a builder lacks it, so it's sent \
             again in {after} s"
        )
    }
}

/// Follow origin's main, keeping each head once it has stood, until stopped,
/// or until `follow`, the installed program, is another than this one. A
/// head is kept where runs are sent, or on this machine when `here`.
pub fn main(follow: Option<&Path>, here: bool) {
    let url =
        env::var("CHANGED_CHECKS_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let clone = crate::state().join("changed-checks/main");
    let own = match own(&clone) {
        Ok(own) => own,
        Err(why) => {
            eprintln!("changed-checks: {why}");
            return;
        }
    };
    // SAFETY: the keeper is this program's whole run and this is its
    // first act, before it starts a thread or a program, so nothing
    // reads the environment while it changes.
    unsafe { env::set_var(COMMON, own) };
    let mut keeper = Keeper::default();
    let mut aside = None;
    eprintln!(
        "changed-checks: keeping each head of {url}'s main{} once it has stood {} s",
        if here { " on this machine" } else { "" },
        STOOD.as_secs()
    );
    loop {
        if let Some(installed) = follow
            && replaced(std::fs::canonicalize(installed), env::current_exe())
        {
            eprintln!(
                "changed-checks: another changed-checks is installed, so this one ends \
                 between keeps, for the service to start that one"
            );
            return;
        }
        if let Some(ended) = look_aside(&mut aside) {
            eprintln!("changed-checks: the keep of {BESIDE}'s checks ended: {ended}");
        }
        let builders = kept_on(
            here,
            builders(
                &crate::offload_dir(),
                &crate::more_dir(),
                env::var_os(KEEP_ALSO).as_deref(),
            ),
        );
        let builder = builders.as_deref();
        match head(&url) {
            Ok(head) => {
                if let (Some(head), Some(builder)) =
                    (keeper.due(&head, builder, Instant::now()), builder)
                {
                    let short = head.get(..12).unwrap_or(&head);
                    let kept = if here {
                        keep_here(crate::sent::builds_itself(), || {
                            crate::keep_head(&url, &clone, &head)
                        })
                    } else {
                        keep_beside(
                            &mut aside,
                            || crate::keep_head(&url, &clone, &head),
                            || beside(&clone),
                        )
                    };
                    match (&kept, again_after(&kept)) {
                        (_, None) => keeper.kept(&head, builder),
                        (Ok(_), Some(after)) => {
                            let after = keeper.retry(&head, builder, Instant::now(), after);
                            eprintln!("{}", unkept(here, short, after));
                        }
                        (Err(why), Some(after)) => {
                            eprintln!("changed-checks: couldn't keep {short}: {why}");
                            keeper.retry(&head, builder, Instant::now(), after);
                        }
                    }
                }
            }
            Err(why) => eprintln!("changed-checks: couldn't read main's head: {why}"),
        }
        std::thread::sleep(LOOK_EVERY);
    }
}

/// The folders, beside nix-offload's two, its keeps copy their record to,
/// as a path list.
pub const KEEP_ALSO: &str = "NIX_OFFLOAD_KEEP_ALSO";

/// The builders a keep reaches, as their lenders' store lines say, a line
/// each: the two lent builders nix-offload sends runs to, in `first` and
/// `more`, then each folder `also` names. A store line names its builder
/// by host key, new for each one lent, so the lines change whenever one
/// that holds a record is lent afresh. None while neither of the first two
/// stands, since the keep runs there and is never asked for a builder.
pub fn builders(first: &Path, more: &Path, also: Option<&std::ffi::OsStr>) -> Option<String> {
    let line = |dir: &Path| {
        // A folder with no store line has no builder lent, which is what
        // one that can't be read says too: nothing of it is kept.
        std::fs::read_to_string(dir.join("store"))
            .ok()
            .and_then(|store| store.lines().next().map(|line| line.trim().to_owned()))
            .filter(|line| !line.is_empty())
    };
    let sent = [line(first), line(more)];
    if sent.iter().all(Option::is_none) {
        return None;
    }
    // An empty list splits into one empty path, which names no lender.
    let rest = also
        .map(env::split_paths)
        .into_iter()
        .flatten()
        .filter(|dir| !dir.as_os_str().is_empty());
    let lines: Vec<String> = sent
        .into_iter()
        .chain(rest.map(|dir| line(&dir)))
        .map(|line| line.unwrap_or_else(|| "-".to_owned()))
        .collect();
    Some(lines.join("\n"))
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
    /// The head last sent and not kept, the builders it was sent to, and
    /// when it's sent to them again.
    failed: Option<(String, String, Instant)>,
    /// How many times in a row the failed head was sent again soon.
    soon: u32,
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

    /// Note that `head` couldn't be kept on `builder`, so it's sent there
    /// again at `again`.
    pub fn again(&mut self, head: &str, builder: &str, again: Instant) {
        self.failed = Some((head.to_owned(), builder.to_owned(), again));
    }

    /// Note that `head`'s keep on `builder` ended at `now`, to be sent
    /// again `after`, and how long it waits: one sent again soon
    /// `SOON_TRIES` times in a row waits as a failure does, then may be
    /// sent soon again.
    pub fn retry(&mut self, head: &str, builder: &str, now: Instant, after: Duration) -> Duration {
        let same = self
            .failed
            .as_ref()
            .is_some_and(|(failed, on, _)| failed == head && on == builder);
        let soon = if same { self.soon } else { 0 };
        let (after, soon) = if after >= FAILED_AGAIN {
            (after, 0)
        } else if soon >= SOON_TRIES {
            (FAILED_AGAIN, 0)
        } else {
            (after, soon + 1)
        };
        self.soon = soon;
        self.again(head, builder, now + after);
        after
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

/// What names the folder a repository's config, hooks, refs and objects
/// are in, over a `commondir` file in its git folder.
pub const COMMON: &str = "GIT_COMMON_DIR";

/// The git folder of the keeper's `clone`, named from the root, or why it
/// can't be: git reads a name that isn't as one from the folder it runs
/// in, which the keeper changes to the clone, where it would name a
/// folder inside the tree, which a commit can make.
pub fn own(clone: &Path) -> Result<PathBuf, String> {
    named(clone, |own| std::path::absolute(own))
}

/// [`own`], its name made whole by `absolute`.
fn named(
    clone: &Path,
    absolute: impl FnOnce(&Path) -> io::Result<PathBuf>,
) -> Result<PathBuf, String> {
    let own = clone.join(".git");
    absolute(&own).map_err(|error| {
        format!(
            "{} can't be named from the root, so no head is kept from it: {error}",
            own.display()
        )
    })
}

/// Git asked `arguments`, in `folder` when one is named. Asked to make
/// the clone, it isn't told where the clone's own git folder is, as the
/// keeper's environment tells every other ([`COMMON`]): told so of a
/// folder not yet there, git makes no clone.
fn asking(folder: Option<&Path>, arguments: &[&str]) -> Command {
    let mut command = Command::new("git");
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    if arguments.first() == Some(&"clone") {
        command.env_remove(COMMON);
    }
    command.args(arguments);
    command
}

/// Run git, in `folder` when one is named, and give what it printed.
fn git(folder: Option<&Path>, arguments: &[&str]) -> Result<String, String> {
    let ran = asking(folder, arguments)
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
    /// grace is up, and reap the aside. What the aside started in its
    /// group is killed and not waited for: it runs none of its own code
    /// again, and is gone once the kernel has ended it. What left the
    /// group isn't reached.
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

/// Keep a head with `keep`, first stopping the aside left from the last,
/// since both read the keeper's one clone, and once it's kept start the
/// next with `beside`. The aside never changes what the keep says: one
/// that can't start, fails or is stopped leaves the record standing, and
/// is tried again at the next keep.
pub fn keep_beside(
    aside: &mut Option<Aside>,
    keep: impl FnOnce() -> Result<bool, String>,
    beside: impl FnOnce() -> io::Result<Aside>,
) -> Result<bool, String> {
    *aside = None;
    let kept = keep()?;
    if kept {
        match beside() {
            Ok(started) => *aside = Some(started),
            Err(why) => eprintln!("changed-checks: couldn't start the keep beside it: {why}"),
        }
    }
    Ok(kept)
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
    // Before anything is waited for or evaluated, so a gate elsewhere
    // learns of the keep as early as it can (`shared.rs`), and unsaid by
    // a keep that fails, which no gate should wait for.
    crate::shared::coming(base, system);
    let kept = keep_marked(root, base, system, noted);
    if kept.is_err() {
        crate::shared::gone(base, system);
    }
    kept
}

/// [`keep_base`], its mark laid.
fn keep_marked(
    root: &str,
    base: &str,
    system: &str,
    noted: &mut crate::runs::Run,
) -> Result<(), String> {
    let short = base.get(..12).unwrap_or(base);
    // From here this run gives way to the gates on its machine.
    crate::gating::keeping();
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
    // The derivations are shared as they stand, minutes before the reads
    // are recorded: they are what a gate elsewhere waits for.
    crate::shared::kept(base, system);
    if kept.evaluated {
        crate::by_tree::index(root, base, system);
    }
    if crate::carry::short_keep() {
        // A gate reads no more of a base than this (`carry.rs`).
        eprintln!(
            "kept {system}'s derivations at {short} and none of what each check read alone, \
             as a short keep does"
        );
        return Ok(());
    }
    crate::alone::keep(root, base, system, kept.carried, noted);
    crate::shared::kept(base, system);
    eprintln!("kept {system}'s checks at {short}");
    Ok(())
}

#[cfg(test)]
mod tests;
