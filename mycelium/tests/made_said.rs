//! `mycelium made --by WORDS -- PLACE stopped|started|released`, as
//! the program that made a machine runs it once it has done one of
//! the three: the word reaches this machine's node as said, the line
//! the node answers is printed whether it kept the word or not, and
//! a refusal fails in the node's words.

use std::io::{BufRead, BufReader, Write};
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
        let (printed, failed, code) = made_run(home.path(), &words);
        assert_eq!(
            code,
            Some(0),
            "{place} after two dashes is a place: {failed}"
        );
        assert_eq!(
            printed, "tern reads stopped on its maker's word\n",
            "{place}: the node's one line is printed"
        );
        let line = format!(
            "{{\"MadeSaid\":{{\"place\":\"{place}\",\"said\":\"stopped\",\"by\":\"{BY}\"}}}}\n"
        );
        assert_eq!(
            asked.recv_timeout(PATIENCE).as_deref(),
            Ok(line.as_str()),
            "{place}: and the node is asked that place"
        );
    }
}

// Written bare, a place that is a flag of the command's own, a
// cluster of its short letters or two dashes is read as that flag
// and no node is asked: the ones that ask for help print it and
// end well, which a maker's program would read as its word said,
// and any other is refused as no call.
#[test]
fn made_reads_a_bare_place_that_is_a_flag_of_its_own_as_that_flag() {
    let home = tempfile::tempdir().expect("a home");
    let asked = node_answering(home.path(), keeps_a_stop_alone);
    for (place, ends) in [
        ("-h", 0),
        ("--help", 0),
        ("-hh", 0),
        ("-o", 64),
        ("-oh", 64),
        ("--output", 64),
        ("--json", 64),
        ("--by", 64),
        ("--realm", 64),
        ("--socket", 64),
        ("--", 64),
    ] {
        let (printed, failed, code) = made_run(home.path(), &[place, "stopped", "--by", BY]);
        assert_eq!(
            code,
            Some(ends),
            "{place} written bare is read as a flag: {failed}"
        );
        assert_eq!(
            printed.is_empty(),
            ends != 0,
            "{place}: its help alone is printed: {printed}"
        );
    }
    assert!(asked.try_recv().is_err(), "and no node is asked a word");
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
