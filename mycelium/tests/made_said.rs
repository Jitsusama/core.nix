//! `mycelium made --by WORDS -- PLACE stopped|started|released`, as
//! the program that made a machine runs it once it has done one of
//! the three: the word reaches this machine's node as said, the line
//! the node answers is printed whether it kept the word or not, and
//! a refusal fails in the node's words.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;

/// How long the stand-in node has to be made and to hear a line,
/// and the command to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a maker's program says as who did it.
const BY: &str = "the person, by hand";

/// A stand-in for this machine's node under `home`, answering each
/// line it is asked by what `answers` makes of it, and each line it
/// was asked, in order.
fn node_answering(home: &Path, answers: fn(&str) -> String) -> mpsc::Receiver<String> {
    let runtime = home.join("r").join("mycelium");
    let mut its_own = std::fs::DirBuilder::new();
    its_own.recursive(true).mode(0o700);
    its_own.create(&runtime).expect("its runtime folder");
    let socket = runtime.join("work.sock");
    let node = UnixListener::bind(&socket).expect("a node's socket");
    let (heard, asked) = mpsc::channel();
    std::thread::spawn(move || {
        for mut stream in node.incoming().flatten() {
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            let answer = format!("{}\n", answers(&line));
            let told = read.is_ok() && heard.send(line).is_ok();
            if !told || stream.write_all(answer.as_bytes()).is_err() {
                return;
            }
        }
    });
    made(&home.join("r"), &socket, PATIENCE);
    asked
}

/// The call a refusal of the command's own ends on, as it is taught.
const TAUGHT: &str = "`mycelium made --by WORDS -- PLACE SAID`";

/// The call the refusal of `--by` given no words ends on.
const JOINED: &str = "`mycelium made --by=WORDS -- PLACE SAID`";

/// What `mycelium made` with `words` after it printed, what it said
/// on its error output, and the code it ended with.
fn made_run(home: &Path, words: &[&str]) -> (String, String, Option<i32>) {
    let said: Vec<&str> = ["made"].iter().chain(words).copied().collect();
    let mut command = mycelium(home, &said);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut running = command.spawn().expect("the command runs");
    let deadline = Instant::now() + PATIENCE;
    while running.try_wait().expect("it is looked at").is_none() {
        if Instant::now() >= deadline {
            running.kill().expect("it is ended");
            panic!("`mycelium made` bounds itself, and ran past {PATIENCE:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let ended = running.wait_with_output().expect("what it said is read");
    let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
    let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
    (printed, failed, ended.status.code())
}

/// The words a shell makes of the call `failed` names between
/// backticks, after `mycelium`, with `by` said for `WORDS`. The shell
/// runs in a folder of its own that holds one file, `tern`, with a
/// home and a path that stand nowhere: a place left bare reads back
/// as that file or that home, and acts on nothing the tests run in.
fn call_named(failed: &str, by: &str) -> Vec<String> {
    let call = failed.split('`').nth(1).expect("a call between backticks");
    let words = call
        .strip_prefix("mycelium ")
        .expect("a call of mycelium's")
        .replacen("WORDS", "\"$BY\"", 1);
    let folder = tempfile::tempdir().expect("a folder of the shell's own");
    std::fs::write(folder.path().join("tern"), "").expect("a file a bare star names");
    let split = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(format!("printf '%s\\0' {words}"))
        .current_dir(folder.path())
        .env_clear()
        .envs([("PATH", "/nowhere"), ("HOME", "/nowhere/home"), ("BY", by)])
        .output()
        .expect("/bin/sh runs");
    assert!(split.status.success(), "a shell reads the call: {call}");
    String::from_utf8(split.stdout)
        .expect("its words are text")
        .split_terminator('\0')
        .map(str::to_owned)
        .collect()
}

/// A node that keeps a stop and keeps nothing of a release, each
/// with a line saying so.
fn keeps_a_stop_alone(asked: &str) -> String {
    let (kept, words) = if asked.contains("\"stopped\"") {
        (true, "tern reads stopped on its maker's word")
    } else {
        (false, "a link to tern is kept, so nothing is kept now")
    };
    format!("{{\"Ok\":{{\"MadeSaid\":{{\"kept\":{kept},\"words\":\"{words}\"}}}}}}")
}

/// Runs `mycelium made` with `words` at a node that keeps a stop,
/// and holds that it ends 0 on the node's one line and that the
/// node, heard on `asked`, was asked that `place` stopped, by `BY`.
fn says_it_stopped(home: &Path, asked: &mpsc::Receiver<String>, words: &[&str], place: &str) {
    let (printed, failed, code) = made_run(home, words);
    assert_eq!(code, Some(0), "{words:?} says its word: {failed}");
    assert_eq!(
        printed, "tern reads stopped on its maker's word\n",
        "{words:?}: the node's one line is printed"
    );
    let quoted = |text: &str| serde_json::to_string(text).expect("text is written");
    let line = format!(
        "{{\"MadeSaid\":{{\"place\":{},\"said\":\"stopped\",\"by\":{}}}}}\n",
        quoted(place),
        quoted(BY)
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok(line.as_str()),
        "{words:?}: and the node is asked {place:?}, in those words"
    );
}

// A machine its maker stops reads out of reach until the node next
// dials it, so the maker's program says what it did, once.
#[test]
fn made_says_a_makers_word_to_this_machines_node_and_prints_what_it_kept() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for (said, kept) in [
        ("stopped", "tern reads stopped on its maker's word\n"),
        (
            "released",
            "a link to tern is kept, so nothing is kept now\n",
        ),
    ] {
        let (printed, failed, code) = made_run(home.path(), &["tern-place", said, "--by", BY]);
        assert_eq!(
            code,
            Some(0),
            "{said}: a word answered ends well, kept or not: {failed}"
        );
        assert_eq!(printed, kept, "{said}: the node's one line is printed");
        let line = format!(
            "{{\"MadeSaid\":{{\"place\":\"tern-place\",\"said\":\"{said}\",\"by\":\"{BY}\"}}}}\n"
        );
        assert_eq!(
            asked.recv_timeout(PATIENCE).as_deref(),
            Ok(line.as_str()),
            "{said}: the node is asked the place, the word and whose words they are"
        );
    }
    let (_, failed, code) = made_run(home.path(), &["-tern", "stopped", "--by", BY]);
    assert_eq!(
        code,
        Some(0),
        "a place that opens with a dash is said as any: {failed}"
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok(
            "{\"MadeSaid\":{\"place\":\"-tern\",\"said\":\"stopped\",\"by\":\"the person, by hand\"}}\n"
        ),
        "and the node is asked that place"
    );
}

/// A node that refuses a start, refuses a release in words that
/// quote what a node from before the word says, and is from before
/// the word for anything else.
fn refuses(asked: &str) -> String {
    if asked.contains("\"started\"") {
        "{\"Err\":\"skiff's book holds no make standing there\"}".to_owned()
    } else if asked.contains("\"released\"") {
        "{\"Err\":\"no make stands at not a request: unknown variant `MadeSaid`\"}".to_owned()
    } else {
        "{\"Err\":\"not a request: unknown variant `MadeSaid`, expected one of `Start`\"}"
            .to_owned()
    }
}

#[test]
fn made_fails_in_the_nodes_words_where_its_word_is_refused_and_prints_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let _asked = node_answering(home.path(), refuses);
    for (said, why) in [
        ("started", "skiff's book holds no make standing there"),
        (
            "released",
            "no make stands at not a request: unknown variant `MadeSaid`",
        ),
        (
            "stopped",
            "this machine's node runs a build from before it took a maker's word, so nothing \
             is kept: the machine's way in says what it did when this node next dials the \
             make, which is at this node's next start where it keeps no link to it",
        ),
    ] {
        let (printed, failed, code) = made_run(home.path(), &["tern-place", said, "--by", BY]);
        assert_eq!(
            code,
            Some(1),
            "{said}: a refusal fails, and not as a word to say once more: {failed}"
        );
        assert_eq!(printed, "", "{said}: and prints no answer");
        assert!(
            failed.contains(why),
            "{said}: saying why on its error output: {failed}"
        );
    }
}

#[test]
fn made_takes_one_of_three_words_and_asks_for_whose_words_they_are() {
    let home = tempfile::tempdir().expect("a home");
    for (words, told) in [
        (&["tern-place", "paused", "--by", BY][..], "released"),
        (&["tern-place", "stopped"][..], "--by"),
    ] {
        let (printed, failed, code) = made_run(home.path(), words);
        assert!(
            code.is_some_and(|code| code != 0 && code != 75),
            "{words:?} is refused before any node is asked, and not as a word to say again"
        );
        assert_eq!(printed, "", "{words:?} prints nothing");
        assert!(
            failed.contains(told),
            "{words:?} is told what the call takes: {failed}"
        );
    }
}

// A maker's program runs the command whether or not a node runs.
// Where no node answered, the command ends as not now, by which its
// program tells a word it may say once more from one refused, in a
// line that ends on what follows a word left unsaid.
#[test]
fn made_ends_as_not_now_where_no_node_took_its_word_or_answered_it() {
    let home = tempfile::tempdir().expect("a home");
    let words = ["tern's place", "stopped", "--by", BY];
    let again = "it may be said once more, `mycelium made --by WORDS -- 'tern'\\''s place' \
                 stopped`, which moves nothing twice; left unsaid, the machine's way in says \
                 what it did when this node next dials the make, which is at this node's next \
                 start where it keeps no link to it";
    let (printed, failed, code) = made_run(home.path(), &words);
    assert_eq!(code, Some(75), "no node to say it to: {failed}");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.starts_with("mycelium: this machine's node wasn't reached within 2 s ("),
        "saying no node was reached: {failed}"
    );
    assert!(
        failed
            .trim_end()
            .ends_with(&format!("), so it took no word: {again}")),
        "and that the word may be said once more: {failed}"
    );
    let runtime = home.path().join("r").join("mycelium");
    let mut its_own = std::fs::DirBuilder::new();
    its_own.recursive(true).mode(0o700);
    its_own.create(&runtime).expect("its runtime folder");
    let _unanswering = UnixListener::bind(runtime.join("work.sock")).expect("a node's socket");
    let (printed, failed, code) = made_run(home.path(), &words);
    assert_eq!(code, Some(75), "a node that never answers: {failed}");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.starts_with(
            "mycelium: this machine's node was said a maker's word and didn't answer it whole \
             in the time this command gives a word, 4 s at the most ("
        ),
        "saying the node answered nothing whole: {failed}"
    );
    assert!(
        failed
            .trim_end()
            .ends_with(&format!("), so it may have kept the word or not: {again}")),
        "and that the word may be said once more: {failed}"
    );
}

// Where no node answered, the call that says the word once more is
// one the command reads: a place that opens with a dash follows two
// dashes in it.
#[test]
fn made_names_a_call_that_follows_two_dashes_where_its_place_opens_with_a_dash() {
    let home = tempfile::tempdir().expect("a home");
    let words = ["--by", BY, "--", "-h", "released"];
    let (printed, failed, code) = made_run(home.path(), &words);
    assert_eq!(code, Some(75), "no node to say it to: {failed}");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.contains(
            "it may be said once more, `mycelium made --by WORDS -- -h released`, which \
             moves nothing twice"
        ),
        "the call it names says the word of that place: {failed}"
    );
}

// The call the command names where no node answered is the one a
// maker's program is taught, so it is run as a shell reads it: the
// shell makes of it the taught shape's words and no other, and the
// node is asked that place and that word, whatever the place opens
// with or holds, what a shell would act on among it. The shell is
// `sh`, which shows nothing of `=tern`: another shell reads that
// word as a program's path where it is written bare.
#[test]
fn made_names_a_call_that_says_its_word_of_that_place_as_a_shell_reads_it() {
    let home = tempfile::tempdir().expect("a home");
    let places = [
        "tern-place",
        "tern's place",
        "=tern",
        "-h",
        "--help",
        "--",
        "-tern's",
        "-a b",
        " -h",
        "$(tern);",
        "$HOME",
        "*",
        "~",
        "#tern",
        "a\"b",
        "a\\b",
        "a;b|c&d",
        "<tern>",
    ];
    let named: Vec<Vec<String>> = places
        .iter()
        .map(|place| {
            let (_, failed, code) = made_run(home.path(), &["--by", BY, "--", place, "stopped"]);
            assert_eq!(code, Some(75), "{place}: no node to say it to: {failed}");
            call_named(&failed, BY)
        })
        .collect();
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for (place, named) in places.iter().zip(&named) {
        assert_eq!(
            named,
            &["made", "--by", BY, "--", place, "stopped"],
            "{place}: a shell reads the call as the taught shape's words"
        );
        let words: Vec<&str> = named.iter().skip(1).map(String::as_str).collect();
        says_it_stopped(home.path(), &asked, &words, place);
    }
}

// A place may open with a dash, and be a flag of the command's own:
// after two dashes every word is a place or a word said, so the
// call a refusal names for such a place says its word.
#[test]
fn made_says_a_word_of_a_place_that_opens_with_a_dash_where_it_follows_two_dashes() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for place in [
        "-h", "--help", "-hh", "-o", "-oh", "--output", "--json", "--by", "--realm", "--socket",
        "--", "-tern",
    ] {
        let words = ["--by", BY, "--", place, "stopped"];
        says_it_stopped(home.path(), &asked, &words, place);
    }
}

// Written bare, a place that is a flag of the command's own, a
// cluster of its short letters or two dashes is read as that flag,
// no node is asked and it is refused as no call. One that asks for
// help prints none, which with an end of 0 a maker's program would
// read as its word said, and is told the call that says a word of
// any place.
#[test]
fn made_reads_a_bare_place_that_is_a_flag_of_its_own_as_that_flag() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for (place, helps) in [
        ("-h", true),
        ("--help", true),
        ("-hh", true),
        ("-ho", true),
        ("-o", false),
        ("-oh", false),
        ("--output", false),
        ("--json", false),
        ("--by", false),
        ("--realm", false),
        ("--socket", false),
        ("--socket=/tmp/x", false),
        ("--realm=x", false),
        ("--output=json", false),
        ("--by=x", false),
        ("--help=x", false),
        ("--", false),
    ] {
        let (printed, failed, code) = made_run(home.path(), &[place, "stopped", "--by", BY]);
        assert_eq!(
            code,
            Some(64),
            "{place} written bare is read as a flag and is no call: {failed}"
        );
        assert_eq!(
            printed, "",
            "{place}: nothing is printed, help least of all"
        );
        assert_eq!(
            failed.trim_end().ends_with(TAUGHT),
            helps,
            "{place}: a help flag beside a word is told the call that is taught: {failed}"
        );
        assert_eq!(
            asked.try_recv().ok(),
            None,
            "{place}: and no node is asked a word"
        );
    }
}

// A help flag beside any other word of the command's is no call,
// wherever it stands among them, and neither is a cluster of short
// letters that asks help as the command's one word: nothing is
// printed, no node is asked, and its one line ends on the call that
// is taught.
#[test]
fn made_refuses_a_help_flag_beside_a_word_naming_the_call_that_is_taught() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for words in [
        &["tern-place", "-h", "--by", BY][..],
        &["tern-place", "stopped", "--by", BY, "-h"][..],
        &["tern-place", "stopped", "--help", "--by", BY][..],
        &["--by", BY, "--help", "--", "tern-place", "stopped"][..],
        &["--by", BY, "-h"][..],
        &["-h", "--help"][..],
        &["-h", "--output", "json"][..],
        &["-hh"][..],
        &["-ho"][..],
    ] {
        let (printed, failed, code) = made_run(home.path(), words);
        assert_eq!(code, Some(64), "{words:?} is no call: {failed}");
        assert_eq!(printed, "", "{words:?} prints no help");
        assert_eq!(
            failed.trim_end().lines().count(),
            1,
            "{words:?} is refused in one line: {failed}"
        );
        assert!(
            failed.trim_end().ends_with(TAUGHT),
            "{words:?}: which ends on the call that is taught: {failed}"
        );
        assert_eq!(
            asked.try_recv().ok(),
            None,
            "{words:?}: and no node is asked a word"
        );
    }
}

// The command's own refusals are one line at a terminal as they are
// into a pipe: the call each ends on is written whole, and is not
// broken where the terminal's width falls.
#[test]
fn made_says_its_own_refusals_in_one_line_at_a_terminal() {
    let home = tempfile::tempdir().expect("a home");
    for (words, call) in [
        (&["made", "-h", "stopped", "--by", BY][..], TAUGHT),
        (&["made", "tern-place", "stopped", "--by"][..], JOINED),
    ] {
        let (mut terminal, its_end) = pty_process::blocking::open().expect("a terminal");
        let mut command = mycelium(home.path(), words);
        command.env("COLUMNS", "80");
        // All it says, read to its terminal's end on a thread of its
        // own that reads before it runs: one system keeps what a
        // program wrote for a reader that comes once it has gone, and
        // another may not, or may hold the program until it is read.
        let (tell, shown) = mpsc::channel();
        std::thread::spawn(move || {
            let (mut all, mut some) = (Vec::new(), [0; 4096]);
            while let Ok(read @ 1..) = terminal.read(&mut some) {
                all.extend_from_slice(&some[..read]);
            }
            let _ = tell.send(String::from_utf8_lossy(&all).replace('\r', ""));
        });
        let mut running = pty_process::blocking::Command::from(command)
            .spawn(its_end)
            .expect("the command runs at the terminal");
        let deadline = Instant::now() + PATIENCE;
        let code = loop {
            if let Some(ended) = running.try_wait().expect("it is looked at") {
                break ended.code();
            }
            if Instant::now() >= deadline {
                running.kill().expect("it is ended");
                panic!("{words:?} ran past {PATIENCE:?}");
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let said = shown
            .recv_timeout(PATIENCE)
            .expect("its terminal ends as it does");
        assert_eq!(code, Some(64), "{words:?} is no call: {said}");
        assert_eq!(
            said.trim_end().lines().count(),
            1,
            "{words:?} is refused in one line at 80 columns: {said}"
        );
        assert!(
            said.starts_with("mycelium: "),
            "{words:?}: which opens with the program's name: {said}"
        );
        assert!(
            said.trim_end().ends_with(call),
            "{words:?}: and ends on the call, whole: {said}"
        );
    }
}

// Where its error output is a journal's, as under the unit a maker's
// program runs in, each refusal of the command's own is one line
// the journal keeps as an error, and ends on its call.
#[test]
fn made_marks_its_own_refusals_errors_where_a_journal_reads_them() {
    use std::os::unix::fs::MetadataExt as _;
    let home = tempfile::tempdir().expect("a home");
    for (words, call) in [
        (&["made", "-h", "stopped", "--by", BY][..], TAUGHT),
        (&["made", "tern-place", "stopped", "--by"][..], JOINED),
    ] {
        let journal = home.path().join("journal");
        let stream = std::fs::File::create(&journal).expect("a journal");
        let facts = stream.metadata().expect("its facts");
        let ended = mycelium(home.path(), words)
            .env("JOURNAL_STREAM", format!("{}:{}", facts.dev(), facts.ino()))
            .stdout(Stdio::piped())
            .stderr(stream)
            .output()
            .expect("the command runs");
        let said = std::fs::read_to_string(&journal).expect("what it said");
        assert_eq!(
            ended.status.code(),
            Some(64),
            "{words:?} is no call: {said}"
        );
        assert_eq!(
            String::from_utf8_lossy(&ended.stdout),
            "",
            "{words:?} prints nothing"
        );
        assert_eq!(
            said.lines().count(),
            1,
            "{words:?} is refused in one line: {said}"
        );
        assert!(
            said.starts_with("<3>mycelium: "),
            "{words:?}: marked an error, as the journal reads one: {said}"
        );
        assert!(
            said.trim_end().ends_with(call),
            "{words:?}: and ends on the call, whole: {said}"
        );
    }
}

// Written bare, a dash before letters that are not all short flags
// of the command's is a place, and so is a long word the command
// has no flag of: the node is asked a word of it, with whose words
// they are before the place or after it.
#[test]
fn made_reads_a_bare_place_that_is_no_flag_of_its_own_as_a_place() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for place in ["-o=json", "-ojson", "-host", "-V", "--version", "--he"] {
        says_it_stopped(home.path(), &asked, &[place, "stopped", "--by", BY], place);
        says_it_stopped(home.path(), &asked, &["--by", BY, place, "stopped"], place);
    }
}

// Help is printed, and the command ends 0, where a help flag is the
// command's one word and where mycelium's own help is asked of it.
#[test]
fn made_prints_its_help_where_a_help_flag_is_its_one_word() {
    let home = tempfile::tempdir().expect("a home");
    for words in [
        &["made", "-h"][..],
        &["made", "--help"][..],
        &["help", "made"][..],
        &["--socket", "made", "made", "-h"][..],
        &["--realm", "made", "made", "-h"][..],
    ] {
        let ended = mycelium(home.path(), words)
            .output()
            .expect("the command runs");
        let printed = String::from_utf8_lossy(&ended.stdout);
        assert_eq!(
            ended.status.code(),
            Some(0),
            "{words:?} prints help: {}",
            String::from_utf8_lossy(&ended.stderr)
        );
        assert!(
            printed.contains("Usage: mycelium made"),
            "{words:?}: the command's own: {printed}"
        );
    }
}

// A flag of mycelium's before the command's name, its value the
// command's name or another word, leaves a help flag beside a word
// of the command's refused.
#[test]
fn made_refuses_a_help_flag_beside_a_word_behind_a_flag_of_myceliums() {
    let home = tempfile::tempdir().expect("a home");
    for words in [
        &[
            "--socket",
            "made",
            "made",
            "-h",
            "tern-place",
            "stopped",
            "--by",
            BY,
        ][..],
        &[
            "--realm",
            "x",
            "made",
            "-h",
            "tern-place",
            "stopped",
            "--by",
            BY,
        ][..],
    ] {
        let ended = mycelium(home.path(), words)
            .output()
            .expect("the command runs");
        let failed = String::from_utf8_lossy(&ended.stderr);
        assert_eq!(
            ended.status.code(),
            Some(64),
            "{words:?} is no call: {failed}"
        );
        assert!(ended.stdout.is_empty(), "{words:?} prints no help");
        assert!(
            failed.trim_end().ends_with(TAUGHT),
            "{words:?}: its line ends on the call that is taught: {failed}"
        );
    }
}

// The refusal is of this command's help alone: another command's
// help is printed as its own where its line holds the word `made`
// and more words after it.
#[test]
fn made_leaves_another_commands_help_as_it_is_where_its_line_holds_its_name() {
    let home = tempfile::tempdir().expect("a home");
    for words in [
        &["web", "made", "say", "--help"][..],
        &["web", "QEST-20261112-HARBOR", "say", "made", "tern", "-h"][..],
        &["messages", "made", "--limit", "5", "-h"][..],
    ] {
        let ended = mycelium(home.path(), words)
            .output()
            .expect("the command runs");
        let printed = String::from_utf8_lossy(&ended.stdout);
        assert_eq!(
            ended.status.code(),
            Some(0),
            "{words:?} prints help: {}",
            String::from_utf8_lossy(&ended.stderr)
        );
        assert!(
            printed.contains("Usage: mycelium") && !printed.contains("mycelium made"),
            "{words:?}: that command's own, and none of made's: {printed}"
        );
    }
}

// What the command says of `--by` given no words is its own: another
// command's `--by` given none is refused in other words.
#[test]
fn made_says_nothing_of_another_commands_by_given_no_words() {
    let home = tempfile::tempdir().expect("a home");
    let ended = mycelium(
        home.path(),
        &["web", "QEST-20261112-HARBOR", "say", "look", "--by"],
    )
    .output()
    .expect("the command runs");
    let failed = String::from_utf8_lossy(&ended.stderr);
    assert_eq!(ended.status.code(), Some(64), "it is no call: {failed}");
    assert!(
        !failed.contains("mycelium made"),
        "and is told nothing of a maker's word: {failed}"
    );
}

// Whose words they are is one word after `--by`: a flag of the
// command's or of mycelium's there, two dashes or no word at all
// is refused as no call, never read as the words, in one line that
// ends on the call that joins them; and that call, run with a flag
// for its words, says the word in them.
#[test]
fn made_refuses_whose_words_they_are_where_a_flag_of_its_own_follows_by() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    let mut named = Vec::new();
    for words in [
        &["--by", "-h", "--", "tern-place", "stopped"][..],
        &["--by", "--help", "--", "tern-place", "stopped"][..],
        &["tern-place", "stopped", "--by", "-h"][..],
        &["tern-place", "stopped", "--by", "--help"][..],
        &["tern-place", "stopped", "--by"][..],
        &["--by", "--", "tern-place", "stopped"][..],
        &["--by", "--json", "--", "tern-place", "stopped"][..],
        &["--by", "-o", "json", "--", "tern-place", "stopped"][..],
        &["--by", "--output=json", "--", "tern-place", "stopped"][..],
        &["--by", "--realm", "x", "--", "tern-place", "stopped"][..],
        &["--by", "--realm=x", "--", "tern-place", "stopped"][..],
        &["--by", "--socket", "x", "--", "tern-place", "stopped"][..],
    ] {
        let (printed, failed, code) = made_run(home.path(), words);
        assert_eq!(code, Some(64), "{words:?} is no call: {failed}");
        assert_eq!(printed, "", "{words:?} prints no help");
        assert_eq!(
            failed.trim_end().lines().count(),
            1,
            "{words:?} is refused in one line: {failed}"
        );
        assert!(
            failed
                .trim_end()
                .ends_with("`mycelium made --by=WORDS -- PLACE SAID`"),
            "{words:?} is told the call that says words opening with a dash: {failed}"
        );
        assert_eq!(
            asked.try_recv().ok(),
            None,
            "{words:?}: and no node is asked a word"
        );
        named = call_named(&failed, "-h");
    }
    let words: Vec<&str> = named
        .iter()
        .skip(1)
        .map(|word| match word.as_str() {
            "PLACE" => "tern-place",
            "SAID" => "stopped",
            other => other,
        })
        .collect();
    let (_, failed, code) = made_run(home.path(), &words);
    assert_eq!(
        code,
        Some(0),
        "the call named, {words:?}, says -h as the words: {failed}"
    );
    assert_eq!(
        asked.recv_timeout(PATIENCE).as_deref(),
        Ok("{\"MadeSaid\":{\"place\":\"tern-place\",\"said\":\"stopped\",\"by\":\"-h\"}}\n"),
        "and the node is asked in them"
    );
}

// The command's help leads with the call that is taught, the place
// after two dashes, in its usage line and in its example.
#[test]
fn made_leads_its_help_with_the_call_that_follows_two_dashes() {
    let home = tempfile::tempdir().expect("a home");
    let (printed, failed, code) = made_run(home.path(), &["--help"]);
    assert_eq!(code, Some(0), "its help is printed: {failed}");
    for taught in [
        "Usage: mycelium made [OPTIONS] --by <BY> -- <PLACE> <SAID>",
        "mycelium made --by its-provider -- wren-7 stopped",
    ] {
        assert!(
            printed.contains(taught),
            "its help says `{taught}`: {printed}"
        );
    }
}
