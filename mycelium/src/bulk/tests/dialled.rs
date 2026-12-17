//! A stream dialled: that its program's input and output are the
//! stream, and that a far machine whose node refuses the ask as one
//! it doesn't know is told from one that only ended. A shell stands
//! in for SSH, run with a script as the words of the ask.

use std::fs;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

use super::super::dialled::Stream;
use crate::link::dial::bulk::Asked;

/// The stream a shell carries as it runs `script`, in SSH's place.
fn through(script: &str) -> (tempfile::TempDir, Stream) {
    let folder = tempfile::tempdir().expect("a folder for the script");
    let file = folder.path().join("far-end");
    fs::write(&file, script).expect("the script is written");
    let asked = Asked {
        words: vec![file.display().to_string()],
        destination: "worker@tern.example".to_owned(),
    };
    let stream = Stream::through("sh", &asked).expect("the shell starts");
    (folder, stream)
}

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
    assert!(!ended.unasked().await, "a stream that ended refused no ask");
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

    for (script, unasked) in [(refuses, true), (fails, false)] {
        let (_folder, stream) = through(script);
        let Stream {
            reading,
            writing,
            ended,
        } = stream;
        drop((reading, writing));

        assert_eq!(ended.unasked().await, unasked, "{script}");
    }
}
