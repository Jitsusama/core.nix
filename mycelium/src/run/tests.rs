use super::*;

/// How long a test waits on a run before failing.
const PATIENCE: Duration = Duration::from_secs(10);

// #711's round (C2): a run's line in the log is JSON a reader parses,
// and the log's own escapes, such as `\u{2028}`, aren't JSON's, so a
// command holding one broke the line.
#[test]
fn a_run_line_said_stays_json() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let line = serde_json::json!({"command": ["echo", "a\u{2028}b\u{7f}c\u{202e}d"]});
    journal(&dir.path().join("runs.jsonl"), &line);
    let said = crate::lines::said();
    let read: Value = serde_json::from_str(
        said[0]
            .strip_prefix("run: ")
            .unwrap_or_else(|| panic!("a run's line: {said:?}")),
    )
    .unwrap_or_else(|error| panic!("JSON: {error}: {said:?}"));
    assert_eq!(read, line, "it reads back as it was");
}

/// The most a record of runs holds before a line sets it aside, as
/// the socket's page says it: 64 MiB.
const BOUND: u64 = 64 * 1024 * 1024;

/// A record of runs in `dir` that is `long` bytes long already, and
/// where it is set aside.
fn a_record_of(dir: &Path, long: u64) -> (PathBuf, PathBuf) {
    let record = dir.join("runs.jsonl");
    let kept = std::fs::File::create(&record).expect("a record of runs");
    kept.set_len(long).expect("its length");
    (record, dir.join("runs.jsonl.1"))
}

/// How long the file at `path` is, where one is.
fn long(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok().map(|kept| kept.len())
}

// K205V7, 16 December 2026 (aa8d59d9): the person's machine kept 27
// days of runs in one file nothing cut, 940,542,583 bytes in 57,816
// lines, and the day's count of runs, which read it whole, failed on
// it. KP0L6A (b75d6d72): an append that finds the file past 64 MiB
// renames it whole in place of any older one and begins a new file.
#[test]
fn a_record_past_its_bound_is_set_aside_whole_and_the_line_begins_a_new_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, aside) = a_record_of(dir.path(), BOUND + 1);
    let line = serde_json::json!({"run": "skiff.1", "at": "2026-12-16T10:00:00Z"});

    journal(&record, &line);

    assert_eq!(
        long(&aside),
        Some(BOUND + 1),
        "the whole of it is set aside under its name with .1 after"
    );
    assert_eq!(
        std::fs::read_to_string(&record).expect("a record begun anew"),
        format!("{line}\n"),
        "and the line begins a new record"
    );
}

#[test]
fn a_record_set_aside_takes_the_place_of_the_one_set_aside_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, aside) = a_record_of(dir.path(), BOUND + 2);
    std::fs::write(&aside, "set aside before\n").expect("an older one");

    journal(&record, &serde_json::json!({"run": "skiff.2"}));

    assert_eq!(long(&aside), Some(BOUND + 2), "the newer one lies there");
    let mut kept: Vec<_> = std::fs::read_dir(dir.path())
        .expect("the folder")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    kept.sort();
    assert_eq!(
        kept,
        ["runs.jsonl", "runs.jsonl.1"],
        "and no third file: a machine keeps the record and one set aside"
    );
}

#[test]
fn a_record_of_just_its_bound_takes_one_line_more_before_it_is_set_aside() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, aside) = a_record_of(dir.path(), BOUND);
    let line = serde_json::json!({"run": "skiff.3"});
    let said = u64::try_from(format!("{line}\n").len()).expect("a line's length");

    journal(&record, &line);
    assert_eq!(
        (long(&record), long(&aside)),
        (Some(BOUND + said), None),
        "a record of just its bound keeps the line after what it held"
    );

    journal(&record, &line);
    assert_eq!(
        (long(&record), long(&aside)),
        (Some(said), Some(BOUND + said)),
        "and the next line, finding it past its bound, sets it aside"
    );
}

/// Says the file at `path` was last written `ago` before now.
fn written(path: &Path, ago: Duration) {
    let at = std::time::SystemTime::now() - ago;
    let kept = std::fs::File::options().write(true).open(path);
    (kept.and_then(|kept| kept.set_modified(at))).expect("its last write is set");
}

// LS2S9R, 16 December 2026 (f4d9223e): the person's machine holds
// 940,699,976 bytes set aside that go only once a slow writer fills
// 64 MiB again, some weeks on. One set aside is let go by its age
// too: the day's count reads the day before and no further back.
#[test]
fn a_record_set_aside_is_let_go_fourteen_days_after_its_last_line() {
    let day = Duration::from_secs(24 * 60 * 60);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (record, aside) = a_record_of(dir.path(), 1);
    std::fs::write(&aside, "set aside before\n").expect("one set aside");
    let line = serde_json::json!({"run": "skiff.4"});

    written(&aside, 13 * day);
    journal(&record, &line);
    assert_eq!(
        long(&aside),
        Some(17),
        "one last written thirteen days ago stays"
    );

    written(&aside, 14 * day + Duration::from_secs(60));
    journal(&record, &line);
    assert_eq!(
        long(&aside),
        None,
        "and is gone once a line is kept past fourteen days after"
    );
    let said = crate::lines::said_holding("is let go");
    assert_eq!(
        said,
        [format!(
            "the record of runs set aside at {} was last written 14 days ago, as long as one \
             is kept, so it is let go",
            aside.display()
        )],
        "said once in the log, with its age"
    );
    assert!(long(&record).is_some(), "the record itself stays");
}

#[test]
fn a_long_word_is_kept_by_its_start_length_and_hash() {
    // Two bytes a character after the first, so the bound falls
    // inside one.
    let script = format!("a{}", "é".repeat(WORD_KEPT));
    let command = vec!["sh".to_owned(), "-c".to_owned(), script.clone()];
    let kept = kept_command(&command);

    assert_eq!(kept[..2], command[..2], "short words are kept whole");
    let hash = blake3::hash(script.as_bytes()).to_hex();
    assert_eq!(
        kept[2],
        format!(
            "a{}... ({} bytes, blake3 {hash})",
            "é".repeat(WORD_KEPT / 2 - 1),
            WORD_KEPT * 2 + 1
        ),
        "a long one is cut on a character's edge, its length and hash said"
    );
    let at_most = "a".repeat(WORD_KEPT);
    assert_eq!(
        kept_command(std::slice::from_ref(&at_most)),
        [at_most],
        "a word of just the bound is kept whole"
    );
}

#[test]
fn why_a_run_is_told_no_session_is_said_once_for_each_reason() {
    let untold = Untold::default();
    let why = "this asks from a process 2 sessions share";

    assert!(untold.first(why), "its first run");
    assert!(
        !untold.first(why),
        "nor the next run's, though each run asks as its own process"
    );
    assert!(untold.first("no session here claims it"), "another reason");
}

#[test]
fn reasons_said_are_kept_only_up_to_a_bound() {
    let untold = Untold::default();
    for each in 0..UNTOLD_KEPT {
        assert!(untold.first(&format!("reason {each}")), "each new reason");
    }
    assert!(
        untold.first("one more"),
        "one past the bound, said once the rest are forgotten"
    );
    assert!(
        untold.first("reason 0"),
        "so an old reason is said again rather than kept for ever"
    );
}

#[test]
fn an_ask_never_says_the_fences_words() {
    let launcher: Vec<String> = ["/nix/store/pi-fence/bin/pi-fence", "--kind", "strict", "--"]
        .map(str::to_owned)
        .to_vec();
    let asked: Vec<String> = [
        "--shared-tree",
        "--folder",
        "/home/kestrel/trees/another-quests",
        "--",
        "sh",
        "-c",
        "true",
    ]
    .map(str::to_owned)
    .to_vec();
    let words = words(launcher.clone(), "work", None, asked.clone(), Shell::Login);
    let options = words
        .iter()
        .position(|word| word == "--")
        .map(|at| &words[..=at]);
    assert_eq!(
        options,
        Some(&launcher[..]),
        "the fence's options are its own: {words:?}"
    );
    assert!(
        words.ends_with(&asked),
        "the ask runs as it was said, after the fence and the shell: {words:?}"
    );
    assert_eq!(
        words[launcher.len()..words.len() - asked.len()],
        crate::hold::start::login_run("work", None),
        "the login shell stands between them"
    );
    let home = Path::new("/home/kestrel");
    let plain = super::words(
        launcher.clone(),
        "work",
        None,
        asked.clone(),
        Shell::Plain { home },
    );
    assert_eq!(
        plain[launcher.len()..plain.len() - asked.len()],
        crate::hold::start::plain_run("work", None, home),
        "or, with no profile, a shell reading none"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn an_agents_run_is_told_the_agents_proxy_and_a_persons_keeps_its_own() {
    let told = |session, by| {
        let run = command(
            &sh("true"),
            std::env::temp_dir().into(),
            (session, None),
            by,
            &[],
        )
        .expect("the run is made");
        run.as_std()
            .get_envs()
            .map(|(name, value)| {
                let shown = |said: &std::ffi::OsStr| said.to_string_lossy().into_owned();
                (shown(name), value.map(shown))
            })
            .filter(|(name, _)| name.contains("AGENT") || name.contains("AUTH_SOCK"))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    // Worked out here, apart from the lookup under test: the proxy's
    // socket in the node's own runtime folder, at its old place only
    // where that alone is there, none where the node has no folder.
    let proxy = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|runtime| !runtime.is_empty())
        .map(|runtime| {
            let (own, old) = (
                Path::new(&runtime).join("pi-agent/agent.sock"),
                Path::new(&runtime).join("pi-agent.sock"),
            );
            let alone = own.symlink_metadata().is_err() && old.symlink_metadata().is_ok();
            if alone { old } else { own }.display().to_string()
        });
    let agents = std::collections::BTreeMap::from([
        (
            "MYCELIUM_AGENT".to_owned(),
            Some(proxy.clone().unwrap_or_default()),
        ),
        ("SSH_AUTH_SOCK".to_owned(), proxy),
        ("SSH_TPM_AUTH_SOCK".to_owned(), None),
    ]);
    let agent = By::Agent(crate::declared::Kind::Fence);
    assert_eq!(
        told(Some("s-harbour"), agent),
        agents,
        "a session's run is told the proxy, again for after the profile, and no other"
    );
    assert_eq!(
        told(None, agent),
        agents,
        "so is an agent's run with no session proved, or one asked from elsewhere"
    );
    assert_eq!(
        told(None, By::Person),
        std::collections::BTreeMap::new(),
        "a person's run is left as the person's session has it"
    );
}

fn sh(script: &str) -> Vec<String> {
    vec!["/bin/sh".to_owned(), "-c".to_owned(), script.to_owned()]
}

/// Everything a run says, its output and errors joined, and its end.
async fn all_of(words: Vec<String>) -> (Vec<u8>, Vec<u8>, Ran) {
    let (ran, mut said) = mpsc::channel(BACKLOG);
    let folder = std::env::temp_dir();
    tokio::spawn(here(words, folder, None, By::Person, ran));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    loop {
        let next = tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says more")
            .expect("the run ends with its end");
        match next {
            Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
            Ran::Err(piece) => err.extend(bytes(&piece).expect("base64")),
            ended => return (out, err, ended),
        }
    }
}

#[tokio::test]
async fn a_run_hands_on_its_output_and_errors_apart_then_its_own_exit_code() {
    let (out, err, ended) = all_of(sh("echo said; echo wrong >&2; exit 3")).await;
    assert_eq!(out, b"said\n");
    assert_eq!(err, b"wrong\n");
    assert_eq!(ended, Ran::Exited(3), "its exit code is its own");
}

#[tokio::test]
async fn a_run_reads_nothing_and_a_signal_that_ends_it_says_so_as_a_shell_would() {
    let (out, _, ended) = all_of(sh("cat; echo read")).await;
    assert_eq!(out, b"read\n", "its input is empty, so it reads nothing");
    assert_eq!(ended, Ran::Exited(0));
    let (_, _, killed) = all_of(sh("kill -KILL $$")).await;
    assert_eq!(killed, Ran::Exited(128 + 9));
}

/// What a run's own environment says `PI_SESSION_ID` is, as `session`
/// asks it, "none" where it's unset.
async fn its_session(session: Option<&str>) -> Vec<u8> {
    let (ran, mut said) = mpsc::channel(BACKLOG);
    tokio::spawn(here(
        sh("printf %s \"${PI_SESSION_ID-none}\""),
        std::env::temp_dir(),
        session.map(str::to_owned),
        By::Person,
        ran,
    ));
    let mut out = Vec::new();
    loop {
        match tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says more")
            .expect("the run ends with its end")
        {
            Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
            Ran::Exited(0) => return out,
            other => panic!("it says its session and ends: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_run_is_told_the_session_proved_to_ask_and_no_other() {
    assert_eq!(
        its_session(Some("s-proved")).await,
        b"s-proved",
        "the session proved to ask is the run's own"
    );
    assert_eq!(
        its_session(None).await,
        b"none",
        "where none was proved, the run names none"
    );
}

#[test]
fn a_run_never_inherits_the_nodes_own_session() {
    let words = sh("true");
    let envs = |session| {
        let run = command(
            &words,
            Folder::At(std::env::temp_dir()),
            (session, None),
            By::Person,
            &[],
        )
        .expect("words to run");
        run.as_std()
            .get_envs()
            .filter(|(key, _)| *key == "PI_SESSION_ID")
            .map(|(_, value)| value.map(ToOwned::to_owned))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        envs(None),
        [None],
        "whatever session the node was started in, a run unproved is told none"
    );
    assert_eq!(
        envs(Some("s-proved")),
        [Some("s-proved".into())],
        "and one proved is told only its own"
    );
}

#[test]
fn a_run_is_told_its_temporary_folder_where_it_has_one_and_else_keeps_the_nodes() {
    let told = |temporary: Option<&Path>| {
        let run = command(
            &sh("true"),
            Folder::At(std::env::temp_dir()),
            (None, temporary),
            By::Agent(crate::declared::Kind::Strict),
            &[],
        )
        .expect("words to run");
        run.as_std()
            .get_envs()
            .filter(|(key, _)| *key == "TMPDIR")
            .map(|(_, value)| value.map(ToOwned::to_owned))
            .collect::<Vec<_>>()
    };
    let scratch = Path::new("/scratch/QEST-20261201-HARBOR/tmp");
    assert_eq!(
        told(Some(scratch)),
        [Some(scratch.into())],
        "a run is told the temporary folder of its quest's scratch"
    );
    assert_eq!(
        told(None),
        Vec::<Option<std::ffi::OsString>>::new(),
        "and with none, keeps the node's own"
    );
}

#[test]
fn a_plain_run_starts_without_the_variables_that_load_code() {
    // What the run starts without, which the node takes away itself,
    // so neither a launcher nor the shell is ever started with one.
    let taken = |shell: Shell<'_>| {
        let run = command(
            &sh("true"),
            Folder::At(std::env::temp_dir()),
            (Some("s-harbour"), None),
            By::Person,
            shell.unsets(),
        )
        .expect("words to run");
        run.as_std()
            .get_envs()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        taken(Shell::Plain {
            home: Path::new("/home/kestrel")
        }),
        LOADS_CODE
            .map(str::to_owned)
            .into_iter()
            .collect::<BTreeSet<_>>(),
        "a plain run starts without each variable that loads code"
    );
    assert_eq!(
        taken(Shell::Login),
        BTreeSet::new(),
        "a login run keeps them, since its profile says its own"
    );
}

#[tokio::test]
async fn a_program_that_isnt_there_says_it_didnt_start() {
    let (_, _, ended) = all_of(vec!["/nowhere/at/all".to_owned()]).await;
    assert!(
        matches!(&ended, Ran::Failed(why) if why.starts_with("it didn't start")),
        "{ended:?}"
    );
}

#[tokio::test]
async fn a_run_in_an_opened_folder_starts_there_wherever_its_path_now_leads() {
    use rustix::fs::{Mode, OFlags};
    use std::fs;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let judged = dir.path().join("judged");
    fs::create_dir(&judged).expect("made");
    let opened = rustix::fs::open(
        &judged,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .expect("opened");
    // Its path now leads elsewhere, as a swapped link would leave it.
    let moved = dir.path().join("moved");
    fs::rename(&judged, &moved).expect("moved");
    fs::create_dir(&judged).expect("made again");
    let (ran, mut said) = mpsc::channel(BACKLOG);
    tokio::spawn(here(
        sh("pwd -P"),
        Folder::Opened(opened),
        None,
        By::Person,
        ran,
    ));
    let mut out = Vec::new();
    loop {
        match tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says more")
            .expect("the run ends with its end")
        {
            Ran::Out(piece) => out.extend(bytes(&piece).expect("base64")),
            Ran::Exited(0) => break,
            other => panic!("it ran amiss: {other:?}"),
        }
    }
    assert_eq!(
        String::from_utf8_lossy(&out),
        format!("{}\n", moved.canonicalize().expect("it resolves").display()),
        "it started in the folder opened, not the one its path now names"
    );
}

#[tokio::test]
async fn a_flood_of_output_comes_whole_in_bounded_pieces() {
    let (ran, mut said) = mpsc::channel(BACKLOG);
    tokio::spawn(here(
        sh("head -c 8388608 /dev/zero"),
        std::env::temp_dir(),
        None,
        By::Person,
        ran,
    ));
    let mut got = 0;
    loop {
        match tokio::time::timeout(PATIENCE, said.recv())
            .await
            .expect("the run says more")
            .expect("the run ends with its end")
        {
            Ran::Out(piece) => {
                let piece = bytes(&piece).expect("base64");
                assert!(piece.len() <= PIECE, "no piece is larger than {PIECE}");
                got += piece.len();
            }
            Ran::Exited(code) => {
                assert_eq!(code, 0);
                break;
            }
            other => panic!("nothing else is said: {other:?}"),
        }
    }
    assert_eq!(got, 8 * 1024 * 1024, "all of it comes");
}

#[tokio::test]
async fn a_reader_that_lets_go_stops_the_run_and_all_it_started() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let mark = folder.path().join("pid");
    let (ran, mut said) = mpsc::channel(BACKLOG);
    // A child of the shell, in its group, says its pid, then sleeps.
    let script = format!(
        "sleep 600 & echo $! > {}; echo started; wait",
        mark.display()
    );
    let run = tokio::spawn(here(
        sh(&script),
        folder.path().to_owned(),
        None,
        By::Person,
        ran,
    ));
    let first = tokio::time::timeout(PATIENCE, said.recv())
        .await
        .expect("the run says something");
    assert!(matches!(first, Some(Ran::Out(_))), "{first:?}");
    let pid: i32 = std::fs::read_to_string(&mark)
        .expect("its child said its pid")
        .trim()
        .parse()
        .expect("a pid");
    drop(said);
    tokio::time::timeout(PATIENCE, run)
        .await
        .expect("the run stops once its reader lets go")
        .expect("the run ends cleanly");
    let pid = Pid::from_raw(pid).expect("a real pid");
    tokio::time::timeout(PATIENCE, async {
        while rustix::process::test_kill_process(pid).is_ok() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its child is stopped too");
}

/// Starts `script` in `folder`, whose child writes its pid to `mark`,
/// and waits for it to say it started: its reader, its task and the
/// child's pid.
async fn started(
    script: &str,
    folder: &Path,
) -> (mpsc::Receiver<Ran>, tokio::task::JoinHandle<()>, Pid) {
    let mark = folder.join("pid");
    let script = script.replace("MARK", &mark.display().to_string());
    let (ran, mut said) = mpsc::channel(BACKLOG);
    let run = tokio::spawn(here(sh(&script), folder.to_owned(), None, By::Person, ran));
    let first = tokio::time::timeout(PATIENCE, said.recv())
        .await
        .expect("the run says something");
    assert!(matches!(first, Some(Ran::Out(_))), "{first:?}");
    let pid: i32 = std::fs::read_to_string(&mark)
        .expect("its child said its pid")
        .trim()
        .parse()
        .expect("a pid");
    (said, run, Pid::from_raw(pid).expect("a real pid"))
}

/// Waits up to `within` for `pid` to end.
async fn ends(pid: Pid, within: Duration) {
    tokio::time::timeout(within, async {
        while rustix::process::test_kill_process(pid).is_ok() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("it ends in time");
}

#[tokio::test]
async fn what_a_stop_doesnt_end_is_killed_once_its_grace_is_up() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    // Its child ignores the terminate signal, as the shell does.
    let (said, run, pid) = started(
        "trap '' TERM; sleep 600 & echo $! > MARK; echo started; wait",
        folder.path(),
    )
    .await;
    let asked = tokio::time::Instant::now();
    drop(said);
    ends(pid, GRACE + PATIENCE).await;
    assert!(
        asked.elapsed() >= GRACE.saturating_sub(Duration::from_secs(1)),
        "the terminate signal alone didn't end it"
    );
    tokio::time::timeout(PATIENCE, run)
        .await
        .expect("the run stops")
        .expect("the run ends cleanly");
}

#[tokio::test]
async fn a_run_cut_short_stops_all_it_started() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let (_said, run, pid) = started(
        "sleep 600 & echo $! > MARK; echo started; wait",
        folder.path(),
    )
    .await;
    run.abort();
    ends(pid, PATIENCE).await;
}
