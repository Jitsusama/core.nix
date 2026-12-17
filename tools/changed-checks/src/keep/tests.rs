use super::*;
use crate::scratch::a_while;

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

/// Whether `pid`, killed, is gone within a while. The aside's group is
/// killed and only the aside itself waited for, so what it started may
/// still show as running for a moment after the next keep begins, and
/// for longer on a loaded machine: on 7 December a look made at once
/// failed a gate's whole run on a room building 470 checks and three
/// VM tests beside it. On a Mac kill can't tell a zombie from a live
/// process, so the while is also launchd's to reap what the aside left.
fn gone_soon(pid: &str) -> bool {
    crate::scratch::soon(|| !runs(pid))
}

/// What `file` holds once something has written it, within a while.
fn written(file: &Path) -> String {
    let deadline = Instant::now() + a_while();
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
    for said in [Ok(false), Err("the far side's run failed".to_owned())] {
        let mut aside = None;
        let mut started = false;
        let kept = keep_beside(
            &mut aside,
            || said.clone(),
            || {
                started = true;
                shell("exit 0")
            },
        );
        assert_eq!(kept, said, "the keep says what it said");
        assert!(
            !started,
            "no record was written, so nothing starts beside it"
        );
    }
    let mut aside = None;
    assert_eq!(
        keep_beside(&mut aside, || Ok(true), || shell("exit 0")),
        Ok(true)
    );
    assert!(aside.is_some(), "a kept head starts the aside");
}

#[test]
fn the_aside_ends_before_the_next_keep_and_what_it_started_is_killed() {
    let dir = std::env::temp_dir().join(format!("keep-aside-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pids = dir.join("pids");
    // What the aside starts is deaf to being asked, so only the kill
    // ends it, and it writes the pids itself once it is deaf: written
    // by the aside, they stood before the trap on a slow host. It holds
    // none of the test's output open, so a stop that fails to kill it
    // fails the case without holding its run for ten minutes.
    let script = format!(
        "(trap '' TERM; exec sh -c 'echo \"$1 $$\" > {}; exec sleep 600' sh $$) \
         > /dev/null 2>&1 & wait",
        pids.display()
    );
    let mut aside = None;
    keep_beside(&mut aside, || Ok(true), || shell(&script)).unwrap();
    let held = written(&pids);
    let (leader, started) = held.trim().split_once(' ').unwrap();
    assert!(
        runs(leader) && runs(started),
        "the aside and what it started run until the next keep"
    );
    let kept = keep_beside(
        &mut aside,
        || {
            assert!(
                !runs(leader),
                "the aside wasn't waited for, so it and the keep would share the one clone"
            );
            assert!(
                gone_soon(started),
                "what the aside started, deaf to being asked, wasn't killed with it: \
                 {started} still runs a while into the next keep"
            );
            Ok(false)
        },
        || panic!("nothing was kept"),
    );
    assert_eq!(kept, Ok(false));
    assert!(aside.is_none(), "nothing kept, so nothing beside it");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_keep_stands_when_its_aside_cannot_start() {
    let mut aside = None;
    let kept = keep_beside(&mut aside, || Ok(true), || Err(io::Error::other("gone")));
    assert_eq!(
        kept,
        Ok(true),
        "the record stands, and the aside is tried at the next keep"
    );
    assert!(aside.is_none(), "an aside that couldn't start isn't held");
}

#[test]
fn an_asides_end_is_heard_and_it_is_let_go() {
    let mut aside = Some(shell("exit 3").unwrap());
    let deadline = Instant::now() + a_while();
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
    keeper.again("a", "one", tried + FAILED_AGAIN);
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
    keeper.again("a", "one", start + STOOD + FAILED_AGAIN);
    let moved = start + STOOD + LOOK_EVERY;
    keeper.due("b", ONE, moved);
    assert_eq!(keeper.due("b", ONE, moved + STOOD), Some("b".to_owned()));
}

#[test]
fn only_a_keep_nothing_took_is_sent_again_soon() {
    assert_eq!(again_after(&Ok(true)), None, "a kept head waits for none");
    assert_eq!(again_after(&Ok(false)), Some(UNANSWERED_AGAIN));
    assert_eq!(
        again_after(&Err("it wasn't sent to a builder".to_owned())),
        Some(FAILED_AGAIN)
    );
}

#[test]
fn a_keep_some_builder_never_takes_waits_as_a_failure_after_its_soon_tries() {
    let mut keeper = Keeper::default();
    let now = Instant::now();
    for _ in 0..SOON_TRIES {
        assert_eq!(
            keeper.retry("a", "one", now, UNANSWERED_AGAIN),
            UNANSWERED_AGAIN,
            "a keep was held back before its soon tries ran out"
        );
    }
    assert_eq!(
        keeper.retry("a", "one", now, UNANSWERED_AGAIN),
        FAILED_AGAIN,
        "a keep no builder ever takes was sent again soon without end"
    );
    assert_eq!(
        keeper.retry("a", "one", now, UNANSWERED_AGAIN),
        UNANSWERED_AGAIN,
        "a keep waited out as a failure lost its soon tries"
    );
    assert_eq!(
        keeper.retry("b", "one", now, UNANSWERED_AGAIN),
        UNANSWERED_AGAIN,
        "another head inherited the last one's tries"
    );
}

#[test]
fn a_head_nothing_took_is_sent_again_within_a_switch() {
    let mut keeper = Keeper::default();
    let start = Instant::now();
    keeper.due("a", ONE, start);
    let tried = start + STOOD;
    keeper.again("a", "one", tried + UNANSWERED_AGAIN);
    assert_eq!(keeper.due("a", ONE, tried + LOOK_EVERY), None);
    assert_eq!(
        keeper.due("a", ONE, tried + UNANSWERED_AGAIN),
        Some("a".to_owned())
    );
}

/// A folder for each lender in a fresh scratch folder, holding the
/// store line given, or none.
fn lenders(name: &str, lines: &[Option<&str>]) -> (PathBuf, Vec<PathBuf>) {
    let root = std::env::temp_dir().join(format!(
        "changed-checks-builders-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let dir = root.join(index.to_string());
            std::fs::create_dir_all(&dir).expect("a lender's folder is made");
            if let Some(line) = line {
                std::fs::write(dir.join("store"), format!("{line}\n")).expect("its store");
            }
            dir
        })
        .collect();
    (root, dirs)
}

#[test]
fn the_builders_change_when_any_lender_lends_afresh() {
    let (root, dirs) = lenders("afresh", &[Some("a"), None, Some("c")]);
    let also = env::join_paths([&dirs[2]]).expect("a path list");
    let before = builders(&dirs[0], &dirs[1], Some(&also));
    assert_eq!(before.as_deref(), Some("a\n-\nc"));
    std::fs::write(dirs[2].join("store"), "d\n").expect("a new builder's store");
    let after = builders(&dirs[0], &dirs[1], Some(&also));
    assert_ne!(
        before, after,
        "a lender past the two lent afresh is kept again"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_empty_list_of_lenders_past_the_two_adds_none() {
    let (root, dirs) = lenders("empty", &[Some("a"), Some("b")]);
    let empty = std::ffi::OsString::new();
    assert_eq!(
        builders(&dirs[0], &dirs[1], Some(&empty)).as_deref(),
        Some("a\nb"),
        "an empty list read as a lender"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn no_builders_are_kept_on_while_neither_of_the_two_stands() {
    let (root, dirs) = lenders("none", &[None, Some(""), Some("c")]);
    let also = env::join_paths([&dirs[2]]).expect("a path list");
    assert_eq!(builders(&dirs[0], &dirs[1], Some(&also)), None);
    let _ = std::fs::remove_dir_all(root);
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn keep_main_takes_a_program_to_follow_and_here_in_either_order_and_nothing_else() {
    let installed = Path::new("/installed");
    assert_eq!(asked(&[]), Some((None, false)), "asked nothing");
    assert_eq!(
        asked(&words(&["--here"])),
        Some((None, true)),
        "asked to keep here"
    );
    for order in [
        ["--follow", "/installed", "--here"],
        ["--here", "--follow", "/installed"],
    ] {
        assert_eq!(
            asked(&words(&order)),
            Some((Some(installed), true)),
            "asked {order:?}"
        );
    }
    assert_eq!(
        asked(&words(&["--follow"])),
        None,
        "--follow named no program"
    );
    assert_eq!(asked(&words(&["--there"])), None, "a word it doesn't take");
    // #8185's second round, F27: `--follow --here` followed a program
    // called `--here` and kept nothing here, saying nothing.
    assert_eq!(
        asked(&words(&["--follow", "--here"])),
        None,
        "--follow took an option for its program"
    );
}

#[test]
fn asked_to_keep_here_a_head_is_kept_once_with_no_builder_lent() {
    // On 5 December a machine that builds for itself lent no builder, so
    // its keeper would have sent nothing, and each new main was evaluated
    // by the first gate to meet it.
    let mut keeper = Keeper::default();
    let start = Instant::now();
    let here = kept_on(true, None);
    assert_eq!(
        keeper.due("a", here.as_deref(), start),
        None,
        "a head only just seen was kept here"
    );
    assert_eq!(
        keeper.due("a", here.as_deref(), start + STOOD),
        Some("a".to_owned()),
        "a head that stood wasn't kept here, with no builder lent"
    );
    keeper.kept("a", here.as_deref().expect("this machine"));
    // A builder lent afterwards starts with nothing kept, and the head
    // kept here is none of its business.
    let lent = kept_on(true, Some("one".to_owned()));
    assert_eq!(
        keeper.due("a", lent.as_deref(), start + STOOD * 30),
        None,
        "a head kept here was kept again once a builder was lent"
    );
    assert_eq!(
        kept_on(false, None),
        None,
        "not asked to keep here, it kept with no builder lent"
    );
    assert_eq!(
        kept_on(false, Some("one".to_owned())).as_deref(),
        ONE,
        "not asked to keep here, it left the lent builder"
    );
}

#[test]
fn a_keep_here_is_sent_only_where_the_machine_builds_for_itself() {
    // #8185's round, F18: kept as this program's own `--here` run, a head
    // took none of nix-offload's four turns and evaluated beside them.
    let sent = std::cell::Cell::new(0);
    let keep = || {
        sent.set(sent.get() + 1);
        Ok(true)
    };
    let unsent =
        keep_here(Some(false), keep).expect_err("a machine that sends its keeps kept one here");
    assert!(
        unsent.contains("doesn't say this machine builds for itself"),
        "a keep left unsent doesn't say why: {unsent}"
    );
    let unasked = keep_here(None, keep).expect_err("a keep was sent with nix-offload unasked");
    assert!(
        unasked.contains("couldn't be asked"),
        "a keep left unsent with nix-offload unasked reads as one it answered: {unasked}"
    );
    assert_eq!(
        sent.get(),
        0,
        "a keep was sent from a machine whose keeps go to a builder, or unasked"
    );
    assert_eq!(
        keep_here(Some(true), keep),
        Ok(true),
        "a keep wasn't passed on where the machine builds for itself"
    );
    assert_eq!(sent.get(), 1, "a keep here wasn't sent once");
}

#[test]
fn a_keep_that_got_no_turn_here_names_no_builder() {
    // #8185's second round, F29: a keep turned away here after its wait
    // was logged as one a builder lacked, on a machine that asks none.
    let here = unkept(true, "88b33a3be8c2", UNANSWERED_AGAIN);
    assert!(
        here.contains("88b33a3be8c2 got no turn on this machine") && here.contains("120 s"),
        "a keep here doesn't say what it waited for, or when it's sent again: {here}"
    );
    assert!(
        !here.contains("builder"),
        "a keep here names a builder: {here}"
    );
    let sent = unkept(false, "88b33a3be8c2", UNANSWERED_AGAIN);
    assert!(
        sent.contains("nothing took 88b33a3be8c2, or a builder lacks it") && sent.contains("120 s"),
        "a keep sent to builders no longer says none took it: {sent}"
    );
}

/// What `git` printed, or how it failed.
fn said(mut git: Command) -> Result<String, String> {
    let ran = git
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .map_err(|error| error.to_string())?;
    if ran.status.success() {
        Ok(String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned())
    }
}

#[test]
fn a_commondir_planted_in_the_keepers_clone_sends_its_git_to_no_other_folder() {
    // A fence holds a clone's config and hooks, and can't hold a name not
    // yet there: a session's command could write `commondir` into the
    // keeper's clone, and the keeper's next fetch then read another
    // folder's config and ran its hooks as the account.
    use crate::scratch::{Scratch, git_in};
    let scratch = Scratch::new("keep-planted");
    let (origin, other, clone) = (
        scratch.join("origin"),
        scratch.join("other"),
        scratch.join("state/changed-checks/main"),
    );
    for repo in [&origin, &other] {
        std::fs::create_dir_all(repo).unwrap();
        git_in(repo, &["init", "-q", "-b", "main"]);
    }
    git_in(&origin, &["commit", "-q", "--allow-empty", "-m", "one"]);
    let first = git_in(&origin, &["rev-parse", "HEAD"]);
    git_in(&other, &["config", "planted.followed", "yes"]);
    let url = origin.to_string_lossy().into_owned();
    let made = check_out(&url, &clone, &first);
    std::fs::write(
        clone.join(".git/commondir"),
        format!("{}\n", other.join(".git").display()),
    )
    .unwrap();
    git_in(&origin, &["commit", "-q", "--allow-empty", "-m", "two"]);
    let second = git_in(&origin, &["rev-parse", "HEAD"]);
    // Git as the keeper starts it, in an environment that names the
    // clone's own git folder, which a case can't change its own to do.
    let told = |arguments: &[&str]| {
        let mut git = asking(Some(&clone), arguments);
        git.env(COMMON, own(&clone).expect("the clone's git folder, named"));
        said(git)
    };
    let planted = ["config", "--get", "planted.followed"];
    // Any other git run there follows it, so the plant is one.
    let followed = said(asking(Some(&clone), &planted));
    let read = told(&planted);
    let kept = [
        told(&[
            "fetch",
            "-q",
            "origin",
            "+refs/heads/main:refs/remotes/origin/main",
        ]),
        told(&["checkout", "-q", "--force", "--detach", &second]),
        told(&["rev-parse", "HEAD"]),
    ];
    assert_eq!(made, Ok(()), "the keeper made no clone to plant in");
    assert_eq!(
        followed.as_deref(),
        Ok("yes"),
        "the case plants nothing git follows, so it shows nothing"
    );
    assert!(
        read.is_err(),
        "the keeper's git read the config of the folder a planted commondir names: {read:?}"
    );
    assert_eq!(
        kept,
        [Ok(String::new()), Ok(String::new()), Ok(second)],
        "told its own git folder, the keeper's git no longer fetches main into its clone \
         and puts it at the head"
    );
}

#[test]
fn only_the_git_that_makes_the_clone_isnt_told_the_clones_git_folder() {
    let untold = |arguments: &[&str]| {
        asking(None, arguments)
            .get_envs()
            .any(|(name, value)| name == COMMON && value.is_none())
    };
    assert!(
        untold(&["clone", "-q", "--no-checkout", "url", "into"]),
        "the git that makes the clone is told a git folder not yet there, so it makes none"
    );
    assert!(
        !untold(&["ls-remote", "--exit-code", "url", "refs/heads/main"])
            && !untold(&["fetch", "-q", "origin"]),
        "a git that reads a remote or the clone isn't told the clone's own git folder"
    );
}

#[test]
fn the_clones_git_folder_is_named_from_the_root_or_no_head_is_kept_from_it() {
    // A name that isn't from the root is read from the folder the keeper
    // runs in, the clone, where a commit can make the folder it names.
    let whole = own(Path::new("state/changed-checks/main"));
    let unnamed = named(Path::new("state/changed-checks/main"), |_| {
        Err(io::Error::other("no folder to name it from"))
    });
    assert_eq!(
        own(Path::new("/state/changed-checks/main")).as_deref(),
        Ok(Path::new("/state/changed-checks/main/.git")),
        "the clone's own git folder isn't the one git makes in it"
    );
    assert!(
        whole
            .as_deref()
            .is_ok_and(|own| own.is_absolute() && own.ends_with("state/changed-checks/main/.git")),
        "a clone named from the folder the keeper starts in has its git folder named \
         from there too: {whole:?}"
    );
    assert_eq!(
        unnamed,
        Err(
            "state/changed-checks/main/.git can't be named from the root, so no head is \
             kept from it: no folder to name it from"
                .to_owned()
        ),
        "a git folder that can't be named from the root is named as it stands, which \
         git reads from inside the clone"
    );
}
