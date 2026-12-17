//! How calls-senses asks the daemon, held apart from a socket: what it
//! writes and in how many writes, which a stand-in daemon can't say
//! since it reads whatever has arrived by the time it looks.

use std::io::Write;

use serde_json::{Value, json};

use super::put;

/// A daemon's end that keeps each write it is handed, apart.
#[derive(Default)]
struct Writes(Vec<Vec<u8>>);

impl Write for Writes {
    fn write(&mut self, piece: &[u8]) -> std::io::Result<usize> {
        self.0.push(piece.to_vec());
        Ok(piece.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_ask_is_one_line_handed_over_in_one_write() {
    let mut daemon = Writes::default();

    put(&mut daemon).expect("the ask is written");

    assert_eq!(
        daemon.0.len(),
        1,
        "a daemon that answers at the brace could hang up between these: {:?}",
        daemon
            .0
            .iter()
            .map(|piece| String::from_utf8_lossy(piece).into_owned())
            .collect::<Vec<_>>()
    );
    let line = String::from_utf8(daemon.0.remove(0)).expect("the ask is text");
    assert!(line.ends_with('\n'), "the line has no end: {line:?}");
    let ask: Value = serde_json::from_str(&line).expect("the ask is JSON");
    assert_eq!(ask, json!({"id": "senses", "ask": "list", "kind": "call"}));
}
