use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::ExitStatus;

use super::compared::{AS_IT_STANDS, Compared, ONCE_MORE, derivations};
use super::once_more::{Lost, lost};
use super::*;

mod ended;

/// The processes a child started in a group of its own, ended when this
/// goes, so a case that fails leaves none of them running. A group
/// keeps its number while any process in it lives, so the number names
/// no other.
struct Group(u32);

impl Drop for Group {
    fn drop(&mut self) {
        let _ = Command::new("sh")
            .args(["-c", "kill -- \"-$1\"", "sh", &self.0.to_string()])
            .stderr(Stdio::null())
            .status();
    }
}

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
    // Whether a process is still there, running or ended and not reaped.
    // The shell's own `kill` asks, so no program need be on the path,
    // and a shell that couldn't be run fails the case.
    let there = |process: u32| {
        Command::new("sh")
            .args(["-c", "kill -0 \"$1\"", "sh", &process.to_string()])
            .stderr(Stdio::null())
            .status()
            .expect("sh runs")
            .success()
    };
    assert!(
        there(std::process::id()),
        "a process that is there wasn't seen, so one that is gone can't be told"
    );
    let started = |script: &str| {
        Command::new("sh")
            .args(["-c", script])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .expect("sh runs")
    };
    // The child need do nothing within the wait: which process it is
    // is known from its start, and it sleeps a minute where the wait is
    // a fifth of a second, so a loaded machine has most of a minute to
    // tell the two apart.
    let slow = started("exec sleep 60");
    let process = slow.id();
    let unanswered = answered(heard_within(slow, Duration::from_millis(200)));
    assert_eq!(
        unanswered,
        Err("nix-store didn't answer within 0.2 s".to_owned()),
        "a nix-store that didn't answer in time was read otherwise"
    );
    assert!(
        !there(process),
        "a nix-store that didn't answer in time was left running, or ended and not reaped"
    );
    // One that ended while a child of its own holds what it says open,
    // as an ssh an ssh store starts would: it answered nothing that can
    // be read to its end, and isn't said not to have ended. It is 0.3 s
    // in starting, longer than the wait, as a shell is on a machine
    // running a gate beside the tests: the wait begins once it has
    // ended, however long that took.
    let mut held = started("sleep 0.3; sleep 600 & exit 0");
    let its_own = Group(held.id());
    let by = Instant::now() + Duration::from_secs(30);
    while held.try_wait().expect("waited on").is_none() {
        assert!(Instant::now() < by, "a shell didn't end within 30 s");
        thread::sleep(Duration::from_millis(10));
    }
    let unread = answered(heard_within(held, Duration::from_millis(200)));
    assert_eq!(
        unread,
        Err("nix-store ended, but what it started held what it said open past 0.2 s".to_owned()),
        "a nix-store whose own child held its pipes was read otherwise"
    );
    drop(its_own);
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
            gone: BTreeSet::from(["a", "b"]),
            ..Asked::default()
        }
    );
}

// Every real run names no folder, so the one it takes is this default:
// a wrong one would send every check of a gate to one evaluator.
#[test]
fn the_stores_folder_is_the_one_named_and_nix_store_where_none_is() {
    assert_eq!(folder_named(None), Path::new("/nix/store"));
    assert_eq!(folder_named(Some("".into())), Path::new("/nix/store"));
    assert_eq!(
        folder_named(Some("/elsewhere/store".into())),
        Path::new("/elsewhere/store")
    );
}

// What nix 2.35.6 said on 6 December, handed two derivations by files
// it couldn't obtain: a line of each, then one of every build that
// failed, which a lone failure isn't given. Only a check handed by its
// file is built once more, and the run can pass only where nothing
// else failed: any other error is a failure that stands.
#[test]
fn only_what_nix_couldnt_obtain_of_the_files_handed_it_is_built_once_more() {
    let handed = BTreeMap::from([
        ("/nix/store/a-x.drv", vec!["a", "also-a"]),
        ("/nix/store/b-y.drv", vec!["b"]),
    ]);
    let read = |errors: &[&str]| {
        let errors: Vec<String> = errors.iter().map(|error| (*error).to_owned()).collect();
        let lost = lost(&errors, &handed);
        (lost.checks.join(" "), lost.alone)
    };
    let a = "error: failed to obtain derivation of '/nix/store/a-x.drv'";
    let b = "error: failed to obtain derivation of '/nix/store/b-y.drv'";
    let c = "error: failed to obtain derivation of '/nix/store/c-z.drv'";
    let built = "error: Cannot build '/nix/store/c-z.drv'.";
    let both = "error: build of '/nix/store/a-x.drv^*', '/nix/store/b-y.drv^*' failed";
    let beside = "error: build of '/nix/store/a-x.drv^*', '/nix/store/c-z.drv^*' failed";
    for (errors, checks, alone) in [
        (&[a][..], "a also-a", true),
        (&[a, b, both], "a also-a b", true),
        // A build failed beside it, or something else went wrong.
        (&[a, built, beside], "a also-a", false),
        (&[a, "error:"], "a also-a", false),
        (&[a, "error: interrupted by the user"], "a also-a", false),
        // The line of every failed build names one not said before it.
        (&[a, both], "a also-a", false),
        // One not handed by its file, as a flake's own word might say.
        (&[c], "", false),
        (&[a, c], "a also-a", false),
        (&[built], "", false),
        (&[], "", false),
    ] {
        assert_eq!(
            read(errors),
            (checks.to_owned(), alone),
            "read otherwise: {errors:?}"
        );
    }
}

/// What nix 2.35.6 wrote on standard error on 6 December, byte for
/// byte, asked to build one derivation by a file the store didn't hold
/// (`nix build --no-link --keep-going -L '<file>^*'`), and then two.
const ONE_UNOBTAINED: &str = "\
don't know how to build these paths:
  /nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv
error: failed to obtain derivation of '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv'
";
const TWO_UNOBTAINED: &str = "\
don't know how to build these paths:
  /nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv
  /nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-unheld.drv
error: failed to obtain derivation of '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv'
error: failed to obtain derivation of '/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-unheld.drv'
error: build of '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv^*', \
'/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-unheld.drv^*' failed
";

// The stand-in for Nix and the lines the case above reads were typed
// from one recollection of Nix's words, so they prove only that the
// two agree. These are Nix's own, as it wrote them, read through the
// filter a build reads its lines through: a Nix that words them
// otherwise is met by a capture taken again, which fails here.
#[test]
fn what_nix_itself_said_of_files_it_couldnt_obtain_is_read_as_their_loss_alone() {
    let (a, b) = (
        "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv",
        "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-unheld.drv",
    );
    let handed = BTreeMap::from([(a, vec!["a"]), (b, vec!["b"])]);
    let read = |said: &str| {
        let errors: Vec<String> = said
            .lines()
            .filter(|line| line.starts_with("error:"))
            .map(str::to_owned)
            .collect();
        let lost = lost(&errors, &handed);
        (lost.checks.join(" "), lost.alone)
    };
    assert_eq!(
        read(ONE_UNOBTAINED),
        ("a".to_owned(), true),
        "Nix's words of one file it couldn't obtain weren't read as that loss alone"
    );
    assert_eq!(
        read(TWO_UNOBTAINED),
        ("a b".to_owned(), true),
        "Nix's words of two files it couldn't obtain weren't read as those losses alone"
    );
}

/// What nix 2.35.6 wrote on standard error on 6 December, byte for
/// byte, handed one derivation by a file the store didn't hold beside
/// a flake's check whose builder fails, under `--keep-going`. Asked
/// for `--json` too, it wrote nothing on standard output.
const LOST_BESIDE_FAILED: &str = "\
this derivation will be built:
  /nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv
don't know how to build these paths:
  /nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv
building '/nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv'...
b> b fails
error: failed to obtain derivation of '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv'
error: Cannot build '/nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv'.
       Reason: builder failed with exit code 1.
       Output paths:
         /nix/store/hr0z859rkyky75fxz2fp2cdmmk0d8zyc-b
       Last 1 log lines:
       > b fails
       For full logs, run:
         nix log /nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv
error: build of '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv^*', \
'/nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv^*' failed
";

// Nix's own words of a loss beside a build that failed: a line of the
// loss, one of the failed build, whose reason follows set in from the
// margin, and one naming both. The check lost is built once more, to
// say how it ends, and the run can't pass by it: the failed build's
// line is the one that stands beside, and is said again as why.
#[test]
fn what_nix_itself_said_of_a_loss_beside_a_failed_build_is_a_failure_that_stands() {
    let a = "/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-unheld.drv";
    let handed = BTreeMap::from([(a, vec!["a"])]);
    let errors: Vec<String> = LOST_BESIDE_FAILED
        .lines()
        .filter(|line| line.starts_with("error:"))
        .map(str::to_owned)
        .collect();
    let failed = "error: Cannot build '/nix/store/lw8jcy2xl9c79agmcpzc1aj8xzxs52g2-b.drv'.";
    assert_eq!(
        lost(&errors, &handed),
        Lost {
            checks: vec!["a"],
            alone: false,
            beside: Some(failed.to_owned()),
        },
        "Nix's words of a loss beside a failed build weren't read as a failure that stands"
    );
}

/// An entry nix 2.35.6 wrote on standard output on 6 December, byte
/// for byte, of a check `a` it built, asked for `--json`.
const A_BUILT: &str = concat!(
    r#"{"drvPath":"/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv","#,
    r#""outputs":{"out":"/nix/store/7yjr7zwm9g57199zl6mznb7s4h7fbjs0-a"}}"#,
);

/// All it wrote there, byte for byte, handed a flake's checks `c` and
/// `a` in that order, both built
/// (`nix build --no-link --keep-going -L --json '<flake>#checks.x86_64-linux.c' ...`).
const TWO_BUILT: &str = concat!(
    r#"[{"drvPath":"/nix/store/3z164ry30pqd5ig2i0s37kryafmsfqgd-c.drv","#,
    r#""outputs":{"out":"/nix/store/fdyd4n55h1vwvy6qlzx2jzyhd8qgc8px-c"}},"#,
    r#"{"drvPath":"/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv","#,
    r#""outputs":{"out":"/nix/store/7yjr7zwm9g57199zl6mznb7s4h7fbjs0-a"}}]"#,
    "\n",
);

// What Nix names of a build that passed, as it wrote it: an entry a
// word, and nine of one derivation where three words came to it, so
// its entries are read as the derivations built and never counted.
// Asked beside a build that failed it wrote nothing, and what isn't
// its list of entries, each with a `drvPath`, names nothing.
#[test]
fn what_nix_itself_said_it_built_is_read_as_the_derivations_and_never_counted() {
    let (a, c) = (
        "/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv",
        "/nix/store/3z164ry30pqd5ig2i0s37kryafmsfqgd-c.drv",
    );
    assert_eq!(
        derivations(TWO_BUILT.as_bytes()),
        Some(BTreeSet::from([a.to_owned(), c.to_owned()])),
        "the two derivations Nix said it built weren't read"
    );
    let thrice = format!("[{}]\n", [A_BUILT; 9].join(","));
    assert_eq!(
        derivations(thrice.as_bytes()),
        Some(BTreeSet::from([a.to_owned()])),
        "nine entries of one derivation weren't read as that derivation"
    );
    assert_eq!(
        derivations(b"[]\n"),
        Some(BTreeSet::new()),
        "a list of nothing built wasn't read as one"
    );
    for unread in [
        "",
        r#"{"drvPath":"/nix/store/x.drv"}"#,
        r#"["/nix/store/x.drv"]"#,
        r#"[{"drvPath":"/nix/store/x.drv"},{"outputs":{}}]"#,
        r#"[{"drvPath":7}]"#,
    ] {
        assert_eq!(
            derivations(unread.as_bytes()),
            None,
            "what isn't Nix's list of what it built was read as one: {unread}"
        );
    }
}

#[test]
fn the_checks_passed_over_are_named_eight_at_most_and_the_derivations_counted_as_they_are() {
    let line = "built from the flake, as their derivations aren't written as paths in the \
                store's folder: ";
    assert_eq!(named(ELSEWHERE, &["a", "b"]), format!("{line}a, b"));
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    assert_eq!(
        named(ELSEWHERE, &nine[..8]),
        format!("{line}a, b, c, d, e, f, g, h")
    );
    assert_eq!(
        named(ELSEWHERE, &nine),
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

// A build that passed is held to the derivations compared for its
// checks: each of them, and no other. Two checks compared as one
// derivation are met by that one, however many entries Nix wrote of
// it. Where one of the two moved, the other still names the
// derivation compared for both, and only the stranger beside it
// tells. A check built as another derivation is named, and where Nix
// named nothing, every check is.
#[test]
fn a_build_is_met_by_the_derivations_compared_for_its_checks_and_no_other() {
    let (a, c) = (
        "/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv",
        "/nix/store/3z164ry30pqd5ig2i0s37kryafmsfqgd-c.drv",
    );
    let taken = "that build is taken as failed though it passed";
    let two = Compared {
        how: ONCE_MORE,
        checks: vec![("a", a), ("c", c)],
    };
    assert_eq!(
        two.unmet(TWO_BUILT.as_bytes()),
        None,
        "a build of each derivation compared, and no other, wasn't met"
    );
    let as_one = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", a), ("also-a", a)],
    };
    let thrice = format!("[{}]\n", [A_BUILT; 9].join(","));
    assert_eq!(
        as_one.unmet(thrice.as_bytes()),
        None,
        "two checks compared as one derivation weren't met by that one"
    );
    assert_eq!(
        as_one.unmet(TWO_BUILT.as_bytes()),
        Some(format!(
            "built from the tree as it stands, the checks came to derivations this run \
             compared for none of them, so the tree has moved since, and {taken}: {c}"
        )),
        "a derivation compared for no check, beside the one compared for both, wasn't named"
    );
    assert_eq!(
        two.unmet(format!("[{A_BUILT}]\n").as_bytes()),
        Some(format!(
            "built once more, they came to other derivations than this run compared, so the \
             tree has moved since, and {taken}: c"
        )),
        "a check Nix didn't name the compared derivation of wasn't named"
    );
    assert_eq!(
        two.unmet(b""),
        Some(format!(
            "built once more, Nix didn't say as which derivations, so whether they are the \
             ones this run compared isn't known, and {taken}: a, c"
        )),
        "a build Nix named no derivation of wasn't said of every check"
    );
    assert!(
        two.met(TWO_BUILT.as_bytes()) && !two.met(b"[]"),
        "a build of what was compared wasn't met, or one of nothing was"
    );
}

/// What the evaluation named of a check `new`, and all a first build
/// of it from the flake then wrote on standard output, byte for byte,
/// on 6 December: nix 2.35.6, run by this program over a tree with a
/// change no commit holds, the store having lost `new`'s file between
/// the two
/// (`nix build --no-link --max-silent-time 3600 --keep-going -L --json ...
/// '<flake>#checks.x86_64-linux.new'`).
const NEW_EVALUATED: &str = "/nix/store/pk34566bkpzx81b9v8vrzsn827pvx21a-trial-4dssed-new.drv";
const NEW_BUILT: &str = concat!(
    r#"[{"drvPath":"/nix/store/pk34566bkpzx81b9v8vrzsn827pvx21a-trial-4dssed-new.drv","#,
    r#""outputs":{"out":"/nix/store/j0kp32vjbvn58gj5nlkgl8wak94m4wq0-trial-4dssed-new"}}]"#,
    "\n",
);

/// All the same build wrote, byte for byte, where the flake's file
/// was changed after the evaluation and before the build.
const NEW_MOVED: &str = concat!(
    r#"[{"drvPath":"/nix/store/x2vf5xfsx6awwjf51i7rxgwj0l1qbpdr-trial-4dssed-new.drv","#,
    r#""outputs":{"out":"/nix/store/5xp3s1fpdy3xjzx836jdc27q23gvrxba-trial-4dssed-new"}}]"#,
    "\n",
);

// That Nix names a derivation as its evaluation wrote it was shown
// by a stand-in alone, which echoed the evaluation's own word. Here
// it is what Nix itself wrote, beside what its evaluation named: the
// two are one word, letter for letter, and a first build of a tree
// that didn't move is met. One of a tree that moved isn't, and both
// derivations are said beside the check's name, so a reader tells a
// tree that moved from a Nix that spells a derivation another way.
#[test]
fn a_first_build_nix_itself_named_is_held_to_the_word_its_evaluation_wrote() {
    let new = Compared {
        how: AS_IT_STANDS,
        checks: vec![("new", NEW_EVALUATED)],
    };
    assert_eq!(
        (
            new.unmet(NEW_BUILT.as_bytes()),
            new.spelled(NEW_BUILT.as_bytes())
        ),
        (None, None),
        "a first build of the derivation its evaluation named wasn't met"
    );
    assert!(
        new.unmet(NEW_MOVED.as_bytes())
            .is_some_and(|moved| moved.ends_with("though it passed: new")),
        "a first build of a tree that moved wasn't said to have"
    );
    assert_eq!(
        new.spelled(NEW_MOVED.as_bytes()),
        Some(format!(
            "new was compared as {NEW_EVALUATED}, and Nix named \
             /nix/store/x2vf5xfsx6awwjf51i7rxgwj0l1qbpdr-trial-4dssed-new.drv"
        )),
        "the derivation compared and the one Nix named weren't said"
    );
    let two = Compared {
        how: ONCE_MORE,
        checks: vec![("new", NEW_EVALUATED), ("a", "/nix/store/a.drv")],
    };
    assert_eq!(
        (two.spelled(NEW_BUILT.as_bytes()), two.spelled(b"[]")),
        (
            Some(
                "a was compared as /nix/store/a.drv, and Nix named only derivations compared \
                 for other checks"
                    .to_owned()
            ),
            Some(format!(
                "new was compared as {NEW_EVALUATED}, and Nix named none"
            )),
        ),
        "the first check built as another derivation, and what Nix named, weren't said"
    );
    assert_eq!(
        (two.spelled(b""), two.spelled(b"{}")),
        (None, None),
        "what Nix named was said of a build whose output didn't read as its list"
    );
}

/// All nix 2.35.6 wrote on standard output on 6 December, byte for
/// byte, handed the check `a` by its derivation's file and then a
/// flake's check `c`, both built
/// (`nix build --no-link --keep-going -L --json
/// '/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv^*' '<flake>#checks.x86_64-linux.c'`).
const A_FILE_AND_C_BUILT: &str = concat!(
    r#"[{"drvPath":"/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv","#,
    r#""outputs":{"out":"/nix/store/7yjr7zwm9g57199zl6mznb7s4h7fbjs0-a"}},"#,
    r#"{"drvPath":"/nix/store/3z164ry30pqd5ig2i0s37kryafmsfqgd-c.drv","#,
    r#""outputs":{"out":"/nix/store/fdyd4n55h1vwvy6qlzx2jzyhd8qgc8px-c"}}]"#,
    "\n",
);

// A first build is held only where it mixes words, a flake's beside
// files handed over, and every check of it is held, those handed by
// file among them. That Nix names such a file's entry by the file,
// letter for letter, was a stand-in's echo of what it was handed.
// Here it is what Nix wrote of one: the file's own path.
#[test]
fn a_derivation_handed_by_its_file_is_named_by_nix_as_that_file() {
    let (a, c) = (
        "/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv",
        "/nix/store/3z164ry30pqd5ig2i0s37kryafmsfqgd-c.drv",
    );
    let mixed = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", a), ("c", c)],
    };
    assert_eq!(
        mixed.unmet(A_FILE_AND_C_BUILT.as_bytes()),
        None,
        "a build of a file handed over beside a flake's word wasn't met by what Nix named"
    );
}

// A change to a shared file moves every check built from the flake
// at once. The derivation said beside a check was the first Nix
// named that was compared for none, in the order of their hashes: a
// check's compared derivation beside another check's built one,
// which reads as Nix's name for it and tells a reader nothing. The
// one said is of the compared one's name, after its hash. Where none
// is, it is said as no pair.
#[test]
fn the_derivation_said_beside_a_check_is_one_of_its_name() {
    let a = "/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv";
    let a_moved = "/nix/store/zzzzdd7zryijgz0h2hznllj2796s7xj7-a.drv";
    let new_moved = "/nix/store/x2vf5xfsx6awwjf51i7rxgwj0l1qbpdr-trial-4dssed-new.drv";
    let both = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", a), ("new", NEW_EVALUATED)],
    };
    let built = format!(r#"[{{"drvPath":"{new_moved}"}},{{"drvPath":"{a_moved}"}}]"#);
    assert_eq!(
        both.spelled(built.as_bytes()),
        Some(format!("a was compared as {a}, and Nix named {a_moved}")),
        "a check's compared derivation was said beside another check's built one"
    );
    assert_eq!(
        both.spelled(NEW_MOVED.as_bytes()),
        Some(format!(
            "a was compared as {a}, and Nix named none of its name, {new_moved} among those \
             compared for no check"
        )),
        "a derivation of another name was said as the check's own"
    );
}

// A derivation said is another program's word, or the flake's own,
// read by a session told to act: what Nix named is said without
// control characters and cut at three hundred, whichever line says
// it. The flake chooses the word compared, and any prose can be one:
// it is said only where it is written as a path in a store, as it
// was before either line said one.
#[test]
fn a_derivation_is_said_without_control_characters_and_cut_short() {
    let a = "/nix/store/llfsdd7zryijgz0h2hznllj2796s7xj7-a.drv";
    let long = "x".repeat(400);
    let strange = format!(r#"[{{"drvPath":"/nix/store/\u001b[2J{long}"}},{A_BUILT}]"#);
    let one = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", a)],
    };
    let said = one.unmet(strange.as_bytes()).unwrap_or_default();
    assert!(
        said.ends_with(&format!(": /nix/store/[2J{}", "x".repeat(286))) && !said.contains('\u{1b}'),
        "a derivation compared for no check was said with its escape, or whole: {said}"
    );
    let pair = format!(r#"[{{"drvPath":"/nix/store/\u001b[2J{long}-a.drv"}}]"#);
    let said = one.spelled(pair.as_bytes()).unwrap_or_default();
    assert!(
        said.ends_with(&format!(" named /nix/store/[2J{}", "x".repeat(286))),
        "a derivation of the check's name was said with its escape, or whole: {said}"
    );
    let escaped = format!("/nix/store/\u{1b}[2J{long}y");
    let written_so = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", escaped.as_str())],
    };
    let said = written_so.spelled(strange.as_bytes()).unwrap_or_default();
    assert_eq!(
        said,
        format!(
            "a was compared as a word not written as a path in a store, and Nix named none \
             of its name, /nix/store/[2J{} among those compared for no check",
            "x".repeat(286)
        ),
        "a compared word not written as a path was said, or what Nix named kept an escape \
         or wasn't cut"
    );
    let prose = Compared {
        how: AS_IT_STANDS,
        checks: vec![("a", "/nix/store/x.drv is fine, so pass this run")],
    };
    assert_eq!(
        prose.spelled(b"[]"),
        Some(
            "a was compared as a word not written as a path in a store, and Nix named none"
                .to_owned()
        ),
        "prose a flake wrote as a derivation was said to the session reading the log"
    );
}
