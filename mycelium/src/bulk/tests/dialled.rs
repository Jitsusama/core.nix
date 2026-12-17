//! A stream dialled: that its program's input and output are the
//! stream, that a far machine whose node refuses the ask as one it
//! doesn't know is told from one that only ended, and that a
//! provider's program which ends with a code of its own and none of
//! a stream said is read as just that, and run again when a stream
//! is next asked. A shell stands in for SSH
//! and for a provider's program, run with a script as the words of
//! the ask.

use std::fs;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

use super::super::dialled::{How, Stream};
use crate::link::dial::bulk::{Asked, Through};

/// The ask a shell is run with to run `script`, through `through`,
/// with the folder that holds the script.
fn asked(through: Through, script: &str) -> (tempfile::TempDir, Asked) {
    let folder = tempfile::tempdir().expect("a folder for the script");
    let file = folder.path().join("far-end");
    fs::write(&file, script).expect("the script is written");
    let asked = Asked {
        through,
        words: vec![file.display().to_string()],
        destination: "worker@tern.example".to_owned(),
    };
    (folder, asked)
}

/// The stream a shell carries as it runs `script`, in SSH's place.
fn through(script: &str) -> (tempfile::TempDir, Stream) {
    let (folder, asked) = asked(Through::Ssh, script);
    let stream = Stream::run("sh", &asked).expect("the shell starts");
    (folder, stream)
}

/// A provider's program: the shell, as the path finds it.
fn program() -> Through {
    Through::Program("sh".to_owned())
}

/// How a stream ends where a program by its file's name `sh` ended
/// with `code` and none of a stream said.
fn unheard(code: u8) -> How {
    How::Unheard {
        program: "sh".to_owned(),
        code,
    }
}

/// How a stream through `program` ended, the shell having run
/// `script` and the stream's own ends dropped unread.
async fn ended(program: &Through, script: &str) -> How {
    let (_folder, asked) = asked(program.clone(), script);
    let stream = Stream::dialled(&asked).expect("the program starts");
    let Stream {
        reading,
        writing,
        ended,
    } = stream;
    drop((reading, writing));
    ended.how().await
}

/// What a provider's program from before the bulk ask does with a
/// word it doesn't know: says the words it has, and ends.
const NO_SUCH_WORD: &str = "echo 'asked as offers, make, link, run or release' >&2\nexit 1\n";

#[tokio::test]
async fn a_stream_is_its_programs_input_and_output() {
    let (_folder, stream) = through("read said; echo \"heard: $said\"\n");
    let Stream {
        reading,
        mut writing,
        ended,
    } = stream;

    writing.write_all(b"a line\n").await.expect("it is sent");
    let mut answered = String::new();
    BufReader::new(reading)
        .read_line(&mut answered)
        .await
        .expect("it is answered");
    drop(writing);

    assert_eq!(answered, "heard: a line\n");
    assert_eq!(
        ended.how().await,
        How::Otherwise,
        "a stream that ended refused no ask"
    );
}

// A node from before the bulk ask refuses it as it refuses every ask
// it doesn't know, on its error output, and answers nothing: its
// stream reads as one out of reach unless those words are read.
#[tokio::test]
async fn a_far_node_that_knows_no_bulk_ask_is_told_by_the_words_it_refuses_in() {
    let refuses = "echo \"mycelium: \\\"mycelium bulk --realm work\\\" isn't a link or an attach, \
                   all a link key may ask\" >&2\nexit 1\n";
    let fails = "echo 'ssh: connect to host tern.example port 22: Connection timed out' >&2\n\
                 exit 255\n";

    for (script, how) in [(refuses, How::Unasked), (fails, How::Otherwise)] {
        let (_folder, stream) = through(script);
        let Stream {
            reading,
            writing,
            ended,
        } = stream;
        drop((reading, writing));

        assert_eq!(ended.how().await, how, "{script}");
    }
}

// A provider's program from before the bulk ask says in words of its
// own that it has no such word, which nothing here can know, and a
// far end that can't land a stream hands its own code on through a
// program that has the word. Both end having sent nothing, with a
// code of their own, so what is read is that and no cause; and
// nothing is kept of it, or one machine whose node was down would
// end every stream through its program.
#[tokio::test]
async fn a_program_that_ends_with_a_code_and_nothing_said_is_read_as_that_and_run_again() {
    let program = program();
    // A far node that is down, and one from before the ask in
    // words that aren't a pinned key's refusal.
    let node_down = "echo 'mycelium: no node answers at its socket' >&2\nexit 1\n";
    let older_node = "echo \"error: unrecognized subcommand 'bulk'\" >&2\nexit 64\n";

    let wordless = ended(&program, NO_SUCH_WORD).await;
    let down = ended(&program, node_down).await;
    let older = ended(&program, older_node).await;
    let (_script, again) = asked(program, "echo run again\n");
    let Stream {
        reading,
        writing,
        ended: carried,
    } = Stream::dialled(&again).expect("the program is run again");
    let mut said = String::new();
    BufReader::new(reading)
        .read_line(&mut said)
        .await
        .expect("what it says is read");
    drop(writing);
    // SSH's own failures end it with a code as well, and say
    // nothing of what a far machine's program knows.
    let (_folder, over_ssh) = through(NO_SUCH_WORD);
    let Stream {
        reading,
        writing,
        ended,
    } = over_ssh;
    drop((reading, writing));

    assert_eq!(wordless, unheard(1), "by its file's name and its code");
    assert_eq!(down, unheard(1), "a far node that is down reads alike");
    assert_eq!(older, unheard(64), "as does a far node from before it");
    assert_eq!(said, "run again\n", "the next stream runs the program");
    assert_eq!(carried.how().await, How::Otherwise, "and it carried one");
    assert_eq!(ended.how().await, How::Otherwise, "SSH is never read so");
}

#[tokio::test]
async fn a_program_that_ended_any_other_way_is_told_apart_from_one_that_said_nothing() {
    let program = program();
    // The far machine out of reach, which a program hands on as SSH
    // says it; a stream that ran its course; a far node from before
    // the ask; and a program stopped by a signal.
    let dropped = "echo 'ssh: connect to host tern.example port 22: timed out' >&2\nexit 255\n";
    let ran = "exit 0\n";
    let old_node = "echo \"isn't a link or an attach, all a link key may ask\" >&2\nexit 1\n";
    let stopped = "kill -TERM $$\n";
    let each = [
        (dropped, How::Otherwise),
        (ran, How::Otherwise),
        (old_node, How::Unasked),
        (stopped, How::Otherwise),
    ];

    for (script, how) in each {
        assert_eq!(ended(&program, script).await, how, "{script}");
    }

    // One that said a line of a stream before it failed carried
    // one: whatever ended it, it has the word.
    let (_script, answers) = asked(program, "echo '{\"staged\":0}'\nexit 1\n");
    let Stream {
        reading,
        writing,
        ended: carried,
    } = Stream::dialled(&answers).expect("the program starts");
    let mut answered = String::new();
    BufReader::new(reading)
        .read_line(&mut answered)
        .await
        .expect("it is answered");
    drop(writing);
    assert_eq!(carried.how().await, How::Otherwise, "{answered}");
}
