//! His line to a session, said from the window and not typed in the
//! session's own: the steer his words go by, and the thread that
//! asks the node to hand each on, so nothing he types waits on a
//! node that is slow to answer.
//!
//! The steer says `typed`, which the node lays on a line only where
//! it saw his own login say it (mycelium's `src/steer/asked.rs`),
//! and refuses whole where it didn't: told without the word, his
//! line would be read by its session as a stranger's. A session's
//! harness reads a line the node vouches so as one typed in its
//! window. Each goes with a talk of its own name, so the node's
//! record of what he said tells what its session made of it, and
//! says this window asks it, as every steer of his does (`his`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::{Value, json};

use super::{Node, his, steered, talk_named, with_talk};
use crate::cells;
use crate::looks::answer::Lowered;

/// The most letters of his said from the window: a line past it is
/// never said cut, as an answer in his own words isn't.
pub const MOST: usize = 2_000;

/// One line of his for a session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Say {
    /// The cell the node holds for the session.
    pub address: String,
    /// What that cell is called.
    pub by: String,
    pub words: String,
}

/// The node's ask that hands the session at `address` his `words`
/// as a line he typed, at `now` in seconds since 1970.
fn typing(address: &str, words: &str, now: i64) -> Value {
    let at = cells::stamp(now);
    let steer = json!({"at": at, "from": "joel", "text": words, "typed": true});
    his(address, &steer)
}

/// A name for the talk a line goes with, unlike any an answer goes
/// with (`talk_named`) and any other line's, and one the node takes.
fn line_named(now: i64, process: u32, made: u64) -> String {
    format!("{}-line", talk_named(now, process, made))
}

/// Hands a session his `words` as a line he typed, and gives the
/// name of the talk they went with: the node says only that it
/// handed them on.
///
/// # Errors
///
/// Why they weren't handed on, as `saw` says it.
pub fn typed(node: &Node, address: &str, words: &str, now: i64) -> Result<String, String> {
    static MADE: AtomicU64 = AtomicU64::new(0);
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    let talk = line_named(now, std::process::id(), made);
    steered(node, &with_talk(typing(address, words, now), &talk)).map(|()| talk)
}

/// Starts the thread that hands each session sent it his line, in
/// the order sent, and says how each went.
pub fn saying(node: Node, heard: impl Fn(Lowered) + Send + 'static) -> Sender<Say> {
    let (said, all) = mpsc::channel::<Say>();
    thread::spawn(move || {
        for Say { address, by, words } in all {
            let went = typed(&node, &address, &words, cells::now());
            let picked = Some(words);
            heard(Lowered { by, went, picked });
        }
    });
    said
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    #[test]
    fn his_line_is_a_steer_of_his_bare_words_that_says_he_typed_them() {
        let asked = typing("mirror", "mend the tide's flake", 1_796_731_200);
        let steer = json!({"at": "2026-12-08T12:00:00.000Z", "from": "joel",
            "text": "mend the tide's flake", "typed": true});
        let whole = json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": steer,
            "surface": "portal"});
        assert_eq!(
            asked, whole,
            "as the node takes a line he typed at his window"
        );
    }

    #[test]
    fn a_line_s_talk_is_named_as_no_answer_s_is_and_as_the_node_takes_one() {
        assert_eq!(line_named(5, 6, 7), "portal-5-6-7-line");
        assert_ne!(line_named(5, 6, 7), talk_named(5, 6, 7), "an answer's");
        let longest = line_named(i64::MIN, u32::MAX, u64::MAX);
        let fits = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        assert!(longest.chars().all(fits), "the node refuses {longest}");
        assert!(longest.len() <= 64, "the node refuses {longest}");
    }

    #[test]
    fn a_line_no_node_took_comes_back_saying_so_with_his_words_and_whose_it_was() {
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let (tell, told) = mpsc::channel();
        let says = saying(nowhere, move |went| {
            let _ = tell.send(went);
        });
        for words in ["first", "second"] {
            let say = Say {
                address: "MIRROR".to_owned(),
                by: "Mirror".to_owned(),
                words: words.to_owned(),
            };
            says.send(say).expect("the thread stands");
        }
        for words in ["first", "second"] {
            let went = told.recv_timeout(Duration::from_secs(30));
            let unanswered = Lowered {
                by: "Mirror".to_owned(),
                went: Err("the node didn't answer".to_owned()),
                picked: Some(words.to_owned()),
            };
            assert_eq!(went, Ok(unanswered), "in the order he said them");
        }
    }
}
