use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use super::*;

/// What a run of nix-store's that ended with `code`, having said these,
/// is read as.
fn read(code: i32, stdout: &str, stderr: &str) -> Result<BTreeSet<String>, String> {
    answered(Ok(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }))
}

#[test]
fn a_store_that_answered_names_the_paths_it_doesnt_hold() {
    assert_eq!(
        read(
            0,
            "/nix/store/a-x.drv\n/nix/store/b-y.drv\n",
            "warning: said beside\n"
        ),
        Ok(BTreeSet::from([
            "/nix/store/a-x.drv".to_owned(),
            "/nix/store/b-y.drv".to_owned()
        ])),
        "the paths the store said it doesn't hold weren't read"
    );
    assert_eq!(
        read(0, "", ""),
        Ok(BTreeSet::new()),
        "a store that holds every path asked of was read otherwise"
    );
}

// What nix-store 2.35.6 said on 6 December of a store it couldn't
// reach, and of a word it took for a flag. Neither is an answer about
// any path, and neither may begin a line of the log with "error:".
#[test]
fn a_nix_store_that_ended_badly_is_a_store_that_couldnt_be_asked_and_says_why() {
    assert_eq!(
        read(
            1,
            "",
            "error: cannot connect to socket at '/nonexistent/sock': No such file or directory\n"
        ),
        Err(
            "nix-store said: cannot connect to socket at '/nonexistent/sock': No such file or \
             directory"
                .to_owned()
        )
    );
    assert_eq!(
        read(
            1,
            "",
            "error: unknown flag '--foo'\nTry 'nix-store --help' for more information.\n"
        ),
        Err("nix-store said: unknown flag '--foo'".to_owned()),
        "the line that says why wasn't the one given"
    );
    // What it printed before it failed is no list of paths it doesn't hold.
    let silent = read(1, "/nix/store/a-x.drv\n", "");
    assert!(
        matches!(&silent, Err(why) if why.starts_with("nix-store ended")),
        "a nix-store that failed saying nothing was read as {silent:?}"
    );
    // Its reason is found past what it says first, and past an "error:"
    // that only heads a trace, as Nix lays out an error that has one.
    assert_eq!(
        read(1, "", "warning: said first\nerror: cannot connect\n"),
        Err("nix-store said: cannot connect".to_owned())
    );
    assert_eq!(
        read(
            1,
            "",
            "error:\n       ... while asking\n\n       error: cannot connect\n"
        ),
        Err("nix-store said: cannot connect".to_owned()),
        "an error laid out with a trace gave no reason"
    );
    let bare = read(1, "", "error:\n");
    assert!(
        matches!(&bare, Err(why) if why.starts_with("nix-store ended")),
        "an error with no words was said as a reason: {bare:?}"
    );
}

// A store that takes the connection and never answers would hold the
// run before any build, with nothing said: the file test this ask took
// the place of could never wait on a daemon.
#[test]
fn a_nix_store_that_doesnt_answer_in_time_is_ended_and_wasnt_asked() {
    let folder = env::temp_dir().join(format!("changed-checks-within-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a folder");
    let said_in = |file: &str| {
        std::fs::read_to_string(folder.join(file))
            .expect("the child said which process")
            .trim()
            .to_owned()
    };
    // Whether a process is still there, running or ended and not reaped.
    let there = |process: &str| {
        Command::new("kill")
            .args(["-0", process])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|ended| ended.success())
    };
    // The child sleeps a minute where the wait is a fifth of a second,
    // so a loaded machine has most of a minute to tell the two apart.
    // Each child is 0.3 s in starting, as one is on a machine running a
    // gate beside the tests: what the case shows can't hang on a child
    // doing anything inside the wait.
    let mut slow = Command::new("sh");
    slow.args(["-c", "sleep 0.3; echo $$ > slow; exec sleep 60"])
        .current_dir(&folder);
    let began = Instant::now();
    let unanswered = answered(within(slow, Duration::from_millis(200)));
    assert_eq!(
        unanswered,
        Err("nix-store didn't answer within 0.2 s".to_owned()),
        "a nix-store that didn't answer in time was read otherwise"
    );
    assert!(
        !there(&said_in("slow")),
        "a nix-store that didn't answer in time was left running, or ended and not reaped"
    );
    // One that ended while a child of its own holds what it says open,
    // as an ssh an ssh store starts would: it answered nothing that can
    // be read to its end, and isn't said not to have ended.
    let mut held = Command::new("sh");
    held.args(["-c", "sleep 0.3; sleep 60 & echo $! > held; exit 0"])
        .current_dir(&folder);
    let unread = answered(within(held, Duration::from_millis(200)));
    assert_eq!(
        unread,
        Err("nix-store ended, but what it started held what it said open past 0.2 s".to_owned()),
        "a nix-store whose own child held its pipes was read otherwise"
    );
    assert!(
        began.elapsed() < Duration::from_secs(20),
        "a nix-store that didn't answer was waited on past its time"
    );
    let _ = Command::new("kill").arg(said_in("held")).status();
    std::fs::remove_dir_all(&folder).expect("removed");
    // One that answers in time is heard whole, however much it says.
    let mut wordy = Command::new("sh");
    wordy.args([
        "-c",
        "head -c 300000 /dev/zero | tr '\\0' x; echo; echo said >&2",
    ]);
    let whole = within(wordy, Duration::from_secs(20)).expect("it ran");
    assert!(
        whole.status.success() && whole.stdout.len() == 300_001 && whole.stderr == b"said\n",
        "a nix-store that answered in time wasn't heard whole"
    );
}

// nix-store 2.35.6 names a path as the store spells it, whatever was
// asked: asked of `/nix/store//x.drv` it named `/nix/store/x.drv`. A
// name that wasn't asked of answers for none of those that were.
#[test]
fn an_answer_naming_a_path_that_wasnt_asked_of_is_no_answer() {
    let asked = ["/nix/store/a-x.drv", "/nix/store/b-y.drv"];
    let named = BTreeSet::from(["/nix/store/b-y.drv".to_owned()]);
    assert_eq!(asked_only(named.clone(), &asked), Ok(named));
    assert_eq!(asked_only(BTreeSet::new(), &asked), Ok(BTreeSet::new()));
    let other = BTreeSet::from(["/nix/store/c-z.drv".to_owned()]);
    assert_eq!(
        asked_only(other, &asked),
        Err("nix-store named a path it wasn't asked of".to_owned())
    );
}

// Where nix-store isn't on the path, or can't be run, nothing was asked.
#[test]
fn a_nix_store_that_never_ran_is_a_store_that_couldnt_be_asked() {
    let unrun = answered(Err(io::Error::new(
        io::ErrorKind::NotFound,
        "No such file or directory",
    )));
    assert_eq!(
        unrun,
        Err("nix-store couldn't be run: No such file or directory".to_owned())
    );
}

#[test]
fn only_a_word_written_as_a_stores_path_is_taken_for_a_derivations_file() {
    for path in [
        "/nix/store/xmqccj2ym364a8pqgdx8wxc6w2nmicc9-treefmt-check.drv",
        "/a/store_of/another+name/a?b=c-1.0.drv",
    ] {
        assert!(
            written_as_a_path(path),
            "{path} wasn't taken for a derivation's path"
        );
    }
    for word in [
        "--option",
        "-x.drv",
        "relative.drv",
        "./relative.drv",
        "/nix/store/xmqccj2ym364a8pqgdx8wxc6w2nmicc9-source",
        "/nix/store/a\nerror: planted.drv",
        "/nix/store/a b.drv",
        "/nix/store/a\u{1b}[2J.drv",
        // Letters that end a derivation's path where it is built from.
        "/nix/store/a^out.drv",
        "/nix/store/a#b.drv",
        "/nix/store/a'b.drv",
        // Spellings the store answers of under another.
        "/nix/store/../store/x.drv",
        "/nix/store//x.drv",
        "/nix/store/./x.drv",
        "",
    ] {
        assert!(
            !written_as_a_path(word),
            "{word:?} was taken for a derivation's path"
        );
    }
}

// nix-store fails a whole ask for one path outside its store, and
// asked of a file within a path the store holds it answers for that
// path. The store's folder is the one given, however many of a flake's
// words name another: here most do, and one as many as the store's.
#[test]
fn a_derivation_in_another_folder_than_the_stores_is_one_written_elsewhere() {
    let after: Derivations = [
        ("a", Some("/nix/store/a-x.drv")),
        ("b", Some("/nix/store/b-y.drv")),
        ("c", Some("/nix/store/c-source/within/c.drv")),
        ("d", Some("/proc/self/cwd/d.drv")),
        ("e", Some("/proc/self/cwd/e.drv")),
        ("f", Some("/zzz/f.drv")),
        ("g", Some("/zzz/g.drv")),
        ("h", Some("/zzz/h.drv")),
        ("i", Some("relative/i.drv")),
        ("j", None),
    ]
    .into_iter()
    .map(|(name, derivation)| (name.to_owned(), derivation.map(str::to_owned)))
    .collect();
    let targets: Vec<&str> = after.keys().map(String::as_str).collect();
    // None of these is a file, so nothing is asked of a store here.
    let asked = asked(&targets, &after, Path::new("/nix/store"));
    assert_eq!(
        asked,
        Asked {
            elsewhere: BTreeSet::from(["c", "d", "e", "f", "g", "h", "i"]),
            ..Asked::default()
        }
    );
}

#[test]
fn the_checks_passed_over_are_named_eight_at_most_and_the_derivations_counted_as_they_are() {
    let line = "built from the flake, as their derivations aren't written as paths in the \
                store's folder: ";
    assert_eq!(passed_over(&["a", "b"]), format!("{line}a, b"));
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    assert_eq!(
        passed_over(&nine[..8]),
        format!("{line}a, b, c, d, e, f, g, h")
    );
    assert_eq!(
        passed_over(&nine),
        format!("{line}a, b, c, d, e, f, g, h and 1 more")
    );
    assert_eq!(
        unasked(1, "why"),
        "the store couldn't be asked whether it holds the one derivation kept as a file, so \
         that is built from its file if it is built here: why"
    );
    assert_eq!(
        unasked(2, "why"),
        "the store couldn't be asked which of the 2 derivations kept as files it holds, so \
         each built here is built from its file: why"
    );
}
