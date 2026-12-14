//! A line of the node's, waited on by a clock. What the node says
//! on its socket is lines, and whoever asks it waits only so long
//! for each. A socket's own bound on a read doesn't hold that wait:
//! a read a signal ends early is begun again with the whole bound
//! anew, as it is at each resize of his terminal, and each byte
//! that comes buys the whole bound again, so a node that says a
//! byte now and then and never a line was waited on for good. The
//! wait here is counted from when the line was asked for, by a
//! clock, and the socket's bound is only ever what is left of it.
//!
//! A record read from another machine (record/far.rs) and each ask
//! of the node that takes one answer (node.rs) wait by it.

use std::io::{self, BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

/// The node's next line, without its break, where it says one whole
/// `within` that long of being waited on, and of at most `most`
/// bytes. None once it has hung up, and for what it said last with
/// no break after it, which is no line.
///
/// # Errors
///
/// The node said no whole line in that time, as timed out; it
/// couldn't be read; or it said a line longer than any it says or
/// one that is no text.
pub(crate) fn line(
    node: &mut BufReader<UnixStream>,
    within: Duration,
    most: usize,
) -> io::Result<Option<String>> {
    let until = Instant::now() + within;
    let mut line = Vec::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        node.get_ref().set_read_timeout(Some(left))?;
        let said = match node.fill_buf() {
            Ok(said) => said,
            // A read a signal ended early, or one the socket ended a
            // moment before the clock would, reads on for what is
            // left of the wait: the clock alone says it has run out.
            Err(why) if waits_on(why.kind()) => continue,
            Err(why) => return Err(why),
        };
        if said.is_empty() {
            return Ok(None);
        }
        let end = said.iter().position(|byte| *byte == b'\n');
        let taken = end.map_or(said.len(), |end| end + 1);
        line.extend_from_slice(&said[..taken]);
        node.consume(taken);
        if end.is_some() {
            line.pop();
            let text = String::from_utf8(line);
            let unread = |_| io::Error::other("the node said a line that is no text");
            return text.map(Some).map_err(unread);
        }
        if line.len() > most {
            let endless = "the node said a line longer than any of its own";
            return Err(io::Error::other(endless));
        }
    }
}

/// Whether a read that ended as `kind` says only that nothing came
/// yet: it timed out, or a signal ended it.
pub(crate) fn waits_on(kind: io::ErrorKind) -> bool {
    use io::ErrorKind::{Interrupted, TimedOut, WouldBlock};
    matches!(kind, Interrupted | TimedOut | WouldBlock)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixListener;
    use std::thread::{self, JoinHandle};

    use serde_json::json;

    use super::super::{Node, asked_within};
    use super::*;
    use crate::wrote::Folder;

    /// A reader of one end of a pair of sockets, and the other end,
    /// which a case writes to as a node would.
    fn heard() -> (BufReader<UnixStream>, UnixStream) {
        let (ours, node) = UnixStream::pair().expect("a pair of sockets");
        (BufReader::new(ours), node)
    }

    /// Says `drip` on `node` every 20 ms, on a thread of its own,
    /// until nobody hears or twenty seconds are up: far past any
    /// wait a case gives, and no longer, so a wait that never ends
    /// fails its case and doesn't hang it.
    fn dripping(mut node: UnixStream, drip: &'static str) -> JoinHandle<()> {
        thread::spawn(move || {
            let heard = |_: &u16| {
                thread::sleep(Duration::from_millis(20));
                node.write_all(drip.as_bytes()).is_ok()
            };
            let _ = (0..1000).take_while(heard).count();
        })
    }

    #[test]
    fn each_whole_line_is_read_and_what_ends_with_no_break_is_none() {
        let (mut ours, mut node) = heard();
        node.write_all(b"one\ntwo\nhalf").expect("it writes");
        drop(node);
        let long = Duration::from_secs(60);
        let mut next = || line(&mut ours, long, 16).expect("it reads");
        assert_eq!(next().as_deref(), Some("one"));
        assert_eq!(next().as_deref(), Some("two"));
        assert_eq!(next(), None, "half a line was taken for one");
        assert_eq!(next(), None, "a node that hung up said more");
    }

    #[test]
    fn a_node_that_says_nothing_is_given_up_on_as_timed_out() {
        // The socket's own bound ends a read a moment before the
        // clock would, and says so otherwise than the clock does.
        let (mut ours, _node) = heard();
        let waited = Duration::from_millis(100);
        let began = Instant::now();
        let why = line(&mut ours, waited, 16).expect_err("nothing came");
        assert_eq!(why.kind(), io::ErrorKind::TimedOut, "how the wait ended");
        let took = began.elapsed();
        assert!(took >= waited, "it gave up early, after {took:?}");
    }

    #[test]
    fn bytes_that_end_no_line_buy_no_more_of_the_wait() {
        let (mut ours, node) = heard();
        // Each byte would begin a socket's own bound anew.
        let dripping = dripping(node, " ");
        let waited = Duration::from_millis(300);
        let began = Instant::now();
        let read = line(&mut ours, waited, 1024 * 1024);
        let took = began.elapsed();
        let why = read.expect_err("no line came").kind();
        assert_eq!(why, io::ErrorKind::TimedOut, "how the wait ended");
        assert!(took >= waited, "it gave up early, after {took:?}");
        let most = Duration::from_secs(10);
        assert!(took < most, "the drip was waited on for {took:?}");
        drop(ours);
        dripping.join().expect("the drip ends once nobody hears");
    }

    /// What an ask of the node comes to within `waited` where the
    /// node takes it and then says `drip` over and over, and how
    /// long that took.
    fn asked_of_a_drip(test: &str, drip: &'static str, waited: Duration) -> (String, Duration) {
        let folder = Folder::of(test);
        let socket = folder.0.join("node");
        let listener = UnixListener::bind(&socket).expect("a socket is bound");
        let asked = thread::spawn(move || {
            let (asker, _) = listener.accept().expect("it is asked");
            dripping(asker, drip).join().expect("the drip ends");
        });
        let node = Node {
            socket,
            realm: None,
        };
        let began = Instant::now();
        let answer = asked_within(&node, &json!({"id": 2, "ask": "list"}), waited);
        let took = began.elapsed();
        let why = answer.expect_err("no answer came").to_string();
        asked.join().expect("the drip ends once nobody hears");
        (why, took)
    }

    #[test]
    fn an_ask_is_given_up_on_by_the_clock_whatever_the_node_says_but_its_answer() {
        let waited = Duration::from_millis(300);
        let most = Duration::from_secs(10);
        let silent = "it took the ask and gave no answer in 0 seconds";
        // Bytes that end no line, and lines that answer another ask:
        // either began the whole wait anew each time it came.
        let hello = "{\"id\":1,\"hello\":{}}\n";
        for (test, drip) in [("node-waited-bytes", " "), ("node-waited-lines", hello)] {
            let (why, took) = asked_of_a_drip(test, drip, waited);
            assert_eq!(why, silent, "{test}");
            assert!(took >= waited, "{test}: it gave up early, after {took:?}");
            assert!(took < most, "{test}: the drip was waited on for {took:?}");
        }
    }

    #[test]
    fn a_line_past_the_most_and_one_that_is_no_text_are_refused_in_words() {
        let long = Duration::from_secs(60);
        let (mut ours, mut node) = heard();
        node.write_all(&[b'a'; 64]).expect("it writes");
        let endless = line(&mut ours, long, 8).expect_err("a line with no end");
        let said = "the node said a line longer than any of its own";
        assert_eq!(endless.to_string(), said);
        let (mut ours, mut node) = heard();
        node.write_all(b"\xff\xfe\n").expect("it writes");
        let unread = line(&mut ours, long, 8).expect_err("no text");
        assert_eq!(unread.to_string(), "the node said a line that is no text");
    }
}
