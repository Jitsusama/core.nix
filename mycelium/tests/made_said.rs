//! `mycelium made PLACE stopped|started|released --by WORDS`, as the
//! program that made a machine runs it once it has done one of the
//! three: the word reaches this machine's node as said, the line
//! the node answers is printed whether it kept the word or not, and
//! a refusal fails in the node's words.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use process::{made, mycelium};

mod process;

/// How long the command has to ask and to end.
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
/// on its error output, and whether it ended well.
fn made_run(home: &Path, words: &[&str]) -> (String, String, bool) {
    let said: Vec<&str> = ["made"].iter().chain(words).copied().collect();
    let ended = mycelium(home, &said).output().expect("the command runs");
    let printed = String::from_utf8_lossy(&ended.stdout).into_owned();
    let failed = String::from_utf8_lossy(&ended.stderr).into_owned();
    (printed, failed, ended.status.success())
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
        let (printed, failed, well) = made_run(home.path(), &["tern-place", said, "--by", BY]);
        assert!(
            well,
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
}

/// A node that refuses a start and is from before the word for
/// anything else.
fn refuses(asked: &str) -> String {
    if asked.contains("\"started\"") {
        "{\"Err\":\"skiff's book holds no make standing there\"}".to_owned()
    } else {
        "{\"Err\":\"unknown variant `MadeSaid`, expected one of `Start`, `Takes`\"}".to_owned()
    }
}

#[test]
fn made_fails_in_the_nodes_words_where_its_word_is_refused_and_prints_nothing() {
    let home = tempfile::tempdir().expect("a home");
    let _asked = node_answering(home.path(), refuses);
    for (said, why) in [
        ("started", "skiff's book holds no make standing there"),
        (
            "stopped",
            "this machine's node runs a build from before it took a maker's word, so nothing \
             is kept and nothing is lost: the machine's way in says what it did at its \
             node's next dial",
        ),
    ] {
        let (printed, failed, well) = made_run(home.path(), &["tern-place", said, "--by", BY]);
        assert!(!well, "{said}: a refusal fails");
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
        let (printed, failed, well) = made_run(home.path(), words);
        assert!(!well, "{words:?} is refused before any node is asked");
        assert_eq!(printed, "", "{words:?} prints nothing");
        assert!(
            failed.contains(told),
            "{words:?} is told what the call takes: {failed}"
        );
    }
}

// A maker's program runs the command whether or not a node runs, and
// reads its one line: where no node took the word the line says that
// nothing more is owed.
#[test]
fn made_says_that_no_node_took_its_word_or_answered_it_and_that_nothing_is_owed() {
    let home = tempfile::tempdir().expect("a home");
    let words = ["tern-place", "stopped", "--by", BY];
    let owed = "the machine's way in says what it did at its node's next dial";
    let (printed, failed, well) = made_run(home.path(), &words);
    assert!(!well, "no node to say it to fails");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.contains("this machine's node wasn't reached within 2 s (")
            && failed.contains("so it took no word and nothing is lost")
            && failed.trim_end().ends_with(owed),
        "saying no node took the word: {failed}"
    );
    let runtime = home.path().join("r").join("mycelium");
    let mut its_own = std::fs::DirBuilder::new();
    its_own.recursive(true).mode(0o700);
    its_own.create(&runtime).expect("its runtime folder");
    let _unanswering = UnixListener::bind(runtime.join("work.sock")).expect("a node's socket");
    let (printed, failed, well) = made_run(home.path(), &words);
    assert!(!well, "a node that never answers fails");
    assert_eq!(printed, "", "and prints nothing");
    assert!(
        failed.contains("didn't answer it whole within 2 s (")
            && failed.contains("so it may have kept the word or not")
            && failed.trim_end().ends_with(owed),
        "saying the word may be kept or not: {failed}"
    );
}
