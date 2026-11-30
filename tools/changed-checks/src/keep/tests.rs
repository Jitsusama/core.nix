//! keep-main's tests: when a head is sent, to which lender, and how its
//! keep and the Mac's beside it end.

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
    assert!(
        UNANSWERED_AGAIN < FAILED_AGAIN,
        "a keep nothing took waits less than one that failed"
    );
    for code in UNTAKEN {
        let mut keeper = Keeper::default();
        let start = Instant::now();
        keeper.due("a", ONE, start);
        let ended = start + STOOD;
        assert!(
            !keeper.settle("a", "one", Some(code), ended),
            "a keep ending {code} kept nothing"
        );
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
    assert!(
        !keeper.settle("a", "one", Some(1), ended),
        "a keep that failed kept nothing"
    );
    assert_eq!(keeper.due("a", ONE, ended + UNANSWERED_AGAIN), None);
    assert!(
        !keeper.settle("a", "one", None, ended),
        "a killed keep failed"
    );
    assert!(
        keeper.settle("a", "one", Some(0), ended),
        "a keep ending 0 kept its head"
    );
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
    assert!(kept, "the keep ended 0, so its head is kept");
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
