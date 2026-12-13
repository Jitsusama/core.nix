//! What becomes of a line the journal didn't take. It is said on
//! standard error, and a line is sent with the asks held, so what is
//! held here is that neither is waited on: a journal that takes no
//! more refuses the line, a standard error that takes no more has it
//! counted and the count said later, and what is written is a whole
//! line or nothing. And what such a line says: the journal's reason,
//! then the line's own message in quotes, with every field of a
//! reading that the machine's health counts from (two councils,
//! 2026-12-13).

use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use secret_asks::aside::Aside;
use secret_asks::ask::Ask;
use secret_asks::reading::{self, Outcome};
use secret_asks::told;
use sha2::{Digest, Sha256};

use super::folder;

/// The id of the ask each reading here is of.
const ID: &str = "3f0c9e2a7b5d41e8a6c2f9d01b7e4a35";

/// A reading of an ask his yes came to after 300 ms.
fn a_reading() -> String {
    let ask = Ask {
        id: ID.to_owned(),
        asked_ms: 1,
        session: "s".to_owned(),
        quest: None,
        item: "op://Private/Release Test/password".to_owned(),
        why: "a why that must not be written".to_owned(),
        argv: vec!["secret-asks".to_owned(), "received".to_owned()],
        tree: "/tree".to_owned(),
        given: "TOKEN".to_owned(),
        minutes: 1,
        from: None,
    };
    reading::line(&ask, Outcome::Released, Some(300))
}

/// What `then` answers, on a thread of its own.
fn unwaited<T: Send + 'static>(what: &str, then: impl FnOnce() -> T + Send + 'static) -> T {
    let (done, ended) = mpsc::channel();
    let ran = std::thread::spawn(move || {
        let _ = done.send(then());
    });
    // A minute's bound only so a write that waits fails the case
    // rather than never ending it: it takes no part in a pass.
    match ended.recv_timeout(Duration::from_secs(60)) {
        Ok(answer) => answer,
        Err(RecvTimeoutError::Timeout) => panic!("{what} waited"),
        Err(RecvTimeoutError::Disconnected) => match ran.join() {
            Err(why) => std::panic::resume_unwind(why),
            Ok(()) => panic!("{what} ended with no answer"),
        },
    }
}

/// What is said of `count` lines that went unsaid.
fn unsaid(count: usize) -> String {
    format!(
        "<4>secret-asks: {count} lines the journal didn't take went unsaid: standard error \
         didn't take them either\n"
    )
}

/// A stream to say lines to, and its other end, read without
/// waiting.
fn a_stream() -> (UnixStream, UnixStream) {
    let (to, from) = UnixStream::pair().expect("a pair of sockets is made");
    from.set_nonblocking(true)
        .expect("what is said aside is read without waiting");
    (to, from)
}

/// All that `from` holds now.
fn read_now(from: &mut UnixStream) -> String {
    let mut heard = Vec::new();
    let mut some = [0; 4096];
    while let Ok(length) = from.read(&mut some) {
        if length == 0 {
            break;
        }
        heard.extend_from_slice(&some[..length]);
    }
    String::from_utf8_lossy(&heard).into_owned()
}

/// What was said to something that takes lines aside, as the case
/// itself counts it: the lines taken, as they come to there, and
/// how many were refused since one was.
#[derive(Default)]
struct Said {
    written: String,
    refused: usize,
}

/// Says `line` to `aside`, and answers whether it was taken, adding
/// to `said` what a taken line comes to there.
fn say<W: Write + AsFd>(aside: &mut Aside<W>, said: &mut Said, line: &str) -> bool {
    aside.say(line);
    let taken = aside.unsaid() == 0;
    if taken {
        if said.refused > 0 {
            said.written.push_str(&unsaid(said.refused));
        }
        said.written.push_str(line);
        said.written.push('\n');
        said.refused = 0;
    } else {
        said.refused += 1;
    }
    taken
}

/// Fills `to` until it takes no more, says more to it than it takes,
/// then reads `from` a line's length at a time as more is said. It
/// answers what was read and what the lines taken come to.
fn filled_then_read<W, R>(to: W, mut from: R) -> (String, String)
where
    W: Write + AsFd,
    R: Read,
{
    // The longest line the engine says, so a line that was taken
    // where only a shorter one fits would wait and be seen to.
    let line = told::line(6, &"x".repeat(told::MOST));
    let mut aside = Aside::new(to);
    let mut said = Said::default();
    let taken = (0..1 << 16)
        .take_while(|_| say(&mut aside, &mut said, &line))
        .count();
    assert!(
        taken < 1 << 16,
        "what nobody reads took every one of {taken} lines"
    );
    assert!(
        !say(&mut aside, &mut said, &line) && !say(&mut aside, &mut said, &line),
        "what took no more took a line with nothing read"
    );
    assert_eq!(
        (aside.unsaid(), said.refused),
        (3, 3),
        "the lines counted as unsaid, and those refused"
    );
    // Read a line's length at a time, a line said after each: one is
    // taken once there is room for all of it, and never in part.
    let mut read = Vec::new();
    let mut after = 0;
    while after < 8 {
        let mut some = vec![0; line.len() + 1];
        from.read_exact(&mut some)
            .expect("what was written is read");
        read.extend_from_slice(&some);
        if say(&mut aside, &mut said, &format!("after {after}")) {
            after += 1;
        }
    }
    let mut rest = vec![0; said.written.len() - read.len()];
    from.read_exact(&mut rest).expect("the rest is read");
    read.extend_from_slice(&rest);
    (String::from_utf8_lossy(&read).into_owned(), said.written)
}

/// Holds that what was read is the lines taken, whole and in their
/// order, with the count of those unsaid before the first taken
/// after them.
fn holds_whole_lines(what: &str, read: &str, written: &str) {
    assert!(
        read == written,
        "what {what} was written isn't the lines it took, whole and in order: {} bytes read, \
         {} taken",
        read.len(),
        written.len()
    );
    let counted = read.lines().filter(|line| line.contains(" went unsaid: "));
    assert!(
        counted.count() > 0,
        "{what} was never told that lines went unsaid"
    );
    let after = read.lines().filter(|line| line.starts_with("after "));
    assert_eq!(
        after.count(),
        8,
        "the lines said to {what} once it was read aren't each there once"
    );
}

#[test]
fn a_pipe_that_takes_no_more_holds_no_line_up_and_is_told_how_many_went_unsaid() {
    // A daemon the shell runs has a pipe for its standard error.
    let (read, written) = unwaited("a line said to a pipe that takes no more", || {
        let (from, to) = std::io::pipe().expect("a pipe is made");
        filled_then_read(to, from)
    });
    holds_whole_lines("a pipe", &read, &written);
}

#[test]
fn a_stream_that_takes_no_more_holds_no_line_up_and_is_told_how_many_went_unsaid() {
    // A daemon a unit runs has the journal's own stream for its
    // standard error, which is full when the journal reads nothing.
    let (read, written) = unwaited("a line said to a stream that takes no more", || {
        let (to, from) = UnixStream::pair().expect("a pair of sockets is made");
        filled_then_read(to, from)
    });
    holds_whole_lines("a stream", &read, &written);
}

#[test]
fn a_journal_that_takes_no_more_holds_no_line_up_and_each_is_said_aside() {
    // A line is sent with the asks held. Sent as any datagram is,
    // one to a journal whose socket was full waited there until the
    // journal read, and every ask with it. Sent without waiting it
    // is refused, and what it comes to is said aside: by each door a
    // line goes by, a reading's and the engine's own, and many times
    // by each, so a door that waited a little each time is seen to
    // (two councils, 2026-12-13).
    let path = folder("full-journal").join("journal.sock");
    let unread = UnixDatagram::bind(&path).expect("the journal stand-in binds");
    let reading = a_reading();
    let sent = reading.clone();
    let (refused, unsaid, heard) = unwaited("a line sent to a full journal", move || {
        // Until the journal refuses one, however long a queue this
        // machine gives a socket nobody reads.
        let refused = (0..1 << 16).any(|_| {
            told::send(&path, "MESSAGE=one more\n")
                .is_err_and(|why| why.kind() == std::io::ErrorKind::WouldBlock)
        });
        let (to, mut from) = a_stream();
        let mut aside = Aside::new(to);
        let mut heard = String::new();
        for _ in 0..200 {
            reading::send_by(&path, &sent, &mut aside);
            told::say_by(&path, 6, "a line of the engine's own", &mut aside);
            // Read as it goes, so what is said aside is never full.
            heard.push_str(&read_now(&mut from));
        }
        (refused, aside.unsaid(), heard)
    });
    drop(unread);
    assert!(
        refused,
        "a journal nobody reads refused none of the 65536 lines sent it"
    );
    assert_eq!(unsaid, 0, "lines went unsaid though each was read");
    let full = std::io::Error::from_raw_os_error(libc::EAGAIN).to_string();
    let each = format!(
        "{}\n<6>secret-asks: a line of the engine's own\n",
        reading::lost(&reading, &full)
    );
    assert!(
        heard == each.repeat(200),
        "what was said aside of 200 readings and 200 lines a full journal refused: {} bytes, \
         beginning {:?}",
        heard.len(),
        heard.lines().take(3).collect::<Vec<_>>()
    );
}

#[test]
fn a_line_longer_than_is_written_in_one_piece_is_counted_and_none_of_it_written() {
    // A write of more than a pipe takes in one piece may be taken in
    // part and wait for the rest. No line the engine makes is so
    // long; one that were is left unsaid whole, and counted. The
    // count of one line is said as one.
    let (to, mut from) = a_stream();
    let mut aside = Aside::new(to);
    aside.say(&"x".repeat(libc::PIPE_BUF));
    assert_eq!(
        (aside.unsaid(), read_now(&mut from).len()),
        (1, 0),
        "the lines counted unsaid, and the bytes written, of a line longer than one piece"
    );
    aside.say("after");
    assert_eq!(
        (aside.unsaid(), read_now(&mut from).as_str()),
        (
            0,
            "<4>secret-asks: 1 line the journal didn't take went unsaid: standard error didn't \
             take it either\nafter\n"
        ),
        "the lines counted unsaid, and what was written, once a line was taken"
    );
}

#[test]
fn a_line_said_where_nobody_reads_any_longer_is_counted_and_ends_nothing() {
    // A shell that ended leaves its daemon a pipe with no reader, and
    // a journal that ended a stream with none. A print to either
    // fails, and a failed print ended the thread that made it; here
    // the line is counted and the one who said it carries on.
    let (from, to) = std::io::pipe().expect("a pipe is made");
    drop(from);
    let mut pipe = Aside::new(to);
    let (to, from) = UnixStream::pair().expect("a pair of sockets is made");
    drop(from);
    let mut stream = Aside::new(to);
    for said in 1..=2 {
        pipe.say("a line");
        stream.say("a line");
        assert_eq!(
            (pipe.unsaid(), stream.unsaid()),
            (said, said),
            "the lines counted unsaid to a pipe and to a stream nobody reads any longer"
        );
    }
}

#[test]
fn what_is_said_of_a_reading_the_journal_didnt_take_holds_all_its_counted_from() {
    // The journal's reason is said first, and the reading's message
    // in quotes, so its word for how the ask ended reads as the
    // reading's and not as what became of the value. Beside it is
    // every field the machine's health counts from: how long the
    // line showed, and the two hashes that tell an ask asked again.
    let hex = |text: &str| format!("{:x}", Sha256::digest(text.as_bytes()));
    assert_eq!(
        reading::lost(&a_reading(), "no room"),
        format!(
            "<4>secret-asks: the journal didn't take a line: no room; the line said \
             \"{ID} released\" ASK_ITEM_HASH={} ASK_ARGV_HASH={} ASK_QUEST=unknown \
             ASK_AVOIDABLE=unknown ASK_SHOWN_MS=300",
            hex("op://Private/Release Test/password"),
            hex("[\"secret-asks\",\"received\"]")
        ),
        "what is said of a reading the journal didn't take"
    );
    assert_eq!(
        reading::lost("PRIORITY=6\n", "no room\n<3>secret-asks: forged"),
        "<4>secret-asks: the journal didn't take a line: no room <3>secret-asks: forged; the \
         line said \"a line with no message\"",
        "what is said of a line with no message, for a reason with a line break in it"
    );
}

#[test]
fn what_is_said_of_a_long_line_the_journal_didnt_take_keeps_its_reason_and_both_its_ends() {
    // Another daemon's line goes by this door, and its message is
    // worded by what that daemon serves: any length, any marks. The
    // reason is said before it, and the message is cut as a field
    // is, so neither a long message nor one with a reason of its
    // own leaves the journal's reason unsaid or reads as it.
    let message = format!(
        "typed {}\u{202e}\u{2028} into kitty: a reason of its own",
        "\u{e9}".repeat(3000)
    );
    let said = told::lost("passwords", &message, "", "no room");
    assert!(
        said.starts_with(
            "<4>passwords: the journal didn't take a line: no room; the line said \"typed \\u{e9}"
        ) && said.ends_with(" into kitty: a reason of its own\"")
            && said.contains("\" (cut ")
            && said.len() <= told::MOST,
        "what is said of a message of {} bytes: {} bytes, {said:?}",
        message.len(),
        said.len()
    );
    assert!(
        !said
            .chars()
            .any(|one| one.is_control() || ('\u{2028}'..='\u{202e}').contains(&one)),
        "what is said of a message with marks in it holds one: {said:?}"
    );
}
