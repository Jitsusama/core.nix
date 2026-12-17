//! What becomes of a line the journal didn't take. It is said on
//! standard error, and a line is sent with the asks held, so what is
//! held here is that neither is waited on: a journal that takes no
//! more refuses the line, a standard error that takes no more has it
//! counted and the count said later, there or to the journal,
//! whichever takes a line first, and what is written is a whole
//! line or nothing. A line is written by a description of the
//! engine's own that can't wait, so no other writer's room or lock
//! is waited on either (a council, 2026-12-13). And what such a
//! line says: the journal's reason,
//! then the line's own message in quotes, with every field of a
//! reading that the machine's health counts from (two councils,
//! 2026-12-13). Long because each kind of thing standard error may
//! be has its own case, laid as a daemon meets it: a pipe full,
//! unread, filled by another or not to be opened again, a stream,
//! a file, a device and a folder.

use std::fs::{File, Permissions};
use std::io::{ErrorKind, Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use secret_asks::aside::Aside;
use secret_asks::ask::Ask;
use secret_asks::reading::{self, Outcome};
use secret_asks::told;
use sha2::{Digest, Sha256};

use super::folder;
use super::pipes::{drained, fill};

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
        sealed_to: None,
    };
    reading::line(&ask, Outcome::Released, Some(300))
}

/// The kernel's words for a far end gone: a pipe with no reader is
/// said in error, a Unix stream whose far end went with nothing
/// left unread is said hung up, and one that went with a line
/// unread is said both.
const GONE: i16 = libc::POLLERR | libc::POLLHUP;

/// What the kernel says of `to` within `wait_ms`, which at 0 is as it
/// stands now, asked for nothing: the words it says whatever is asked
/// for, and none where the wait ran out. Linux says a pipe with no
/// reader and a stream whose far end is gone so; a kernel that says
/// only what is asked for, as Darwin's does, would never answer here.
/// Nothing that may sleep comes before the ask: a case holds a wait to
/// waiting by a thread that lets a reader go at this one's first
/// sleep, so a lock, a write that waits or a line logged ahead of it
/// would be taken for the wait (a council, 2026-12-14). A failure is
/// said of the case that asked, not of this line, which every ask in
/// the file shares.
#[track_caller]
fn said_unasked(to: &impl AsFd, wait_ms: i32) -> i16 {
    let mut asked = libc::pollfd {
        fd: to.as_fd().as_raw_fd(),
        events: 0,
        revents: 0,
    };
    loop {
        // SAFETY: `asked` is one entry that lives through the call,
        // given with a count of one, and its descriptor is held open
        // by `to`. The call keeps nothing past its return.
        let found = unsafe { libc::poll(&raw mut asked, 1, wait_ms) };
        if found < 0 {
            // Read only where the call failed: read after one that
            // didn't, it is what some earlier call left, and was said
            // as the reason of a failure it had no part in.
            let failed = std::io::Error::last_os_error();
            assert!(
                failed.kind() == ErrorKind::Interrupted,
                "asking the kernel what it says of a description failed: {failed}"
            );
            // Asked again with the whole wait, so a bound runs from
            // the last interruption. Nothing in this program handles
            // a signal, so none comes.
            continue;
        }
        assert!(
            asked.revents & libc::POLLNVAL == 0,
            "the kernel says what it was asked of is no open description, in {:#x}",
            asked.revents
        );
        return asked.revents;
    }
}

/// Whether nothing reads what `to` writes to any longer: whether the
/// last description of a pipe's reading end, or of a Unix stream's
/// far end, is closed, as the kernel says within `wait_ms`. It is for
/// a writing end alone, a pipe's or a stream's near one: the kernel
/// says the same words of a pipe's reading end with no writer left
/// and of a socket with an error pending, so asked of those it would
/// say nobody reads where that isn't what it was told.
#[track_caller]
fn nobody_reads(to: &impl AsFd, wait_ms: i32) -> bool {
    gone(said_unasked(to, wait_ms))
}

/// Whether the kernel's word `said` of a writing end is that nothing
/// reads it any longer. The ask with no wait and the wait both read
/// the word here: each read it for itself, so a case that held the
/// first to its answer said nothing of the second (a council,
/// 2026-12-14).
fn gone(said: i16) -> bool {
    said & GONE != 0
}

/// The kernel's word of what `to` writes to once nothing reads it any
/// longer, or its word after a minute where something still does: the
/// wait itself, apart from what a case makes of its answer.
#[track_caller]
fn waited_out(to: &impl AsFd) -> i16 {
    // A minute's bound only so a reader that never goes fails the
    // case rather than never ending it: it takes no part in a pass.
    said_unasked(to, 60_000)
}

/// Waits until nothing reads what `to` writes to any longer
/// ([`waited_out`], read by [`gone`]). A case that drops its own reader is not there
/// yet: a program another case starts holds a copy of every
/// description in this process from its fork until its exec, and a
/// line said in between is taken, so on a machine under load a case
/// counted no line unsaid where it wanted one (seen 2026-12-13). No
/// time is waited out: the kernel says when the last is closed.
/// A failure is said of the case that waited, with the kernel's last
/// word: this line was named for every wait in the file, and its
/// words said a reader was held where the ask may have read the
/// wrong word (a council, 2026-12-14).
#[track_caller]
fn read_by_nobody(to: &impl AsFd) {
    let said = waited_out(to);
    assert!(
        gone(said),
        "the kernel didn't say what a case writes to was read by nobody within a minute of \
         the case letting go of its own reader, its last word of it {said:#x}: a reader is \
         still held, or the ask reads the wrong word of the kernel's"
    );
}

/// The state the kernel's page on the thread `id` of this process
/// says it is in: the letter after its name, `S` for one that waits
/// on something. A page that can't be read, or one of another shape,
/// fails here with its path or its words: read as a thread awake,
/// either left a case asking for its whole minute and then saying a
/// reader was held (a council, 2026-12-14). A page of another
/// numbering than this process's own, as a sandbox that binds its
/// host's gives, names no thread here or another one: nothing here
/// tells that apart.
fn state_of(id: libc::pid_t) -> char {
    let path = format!("/proc/self/task/{id}/stat");
    let page = std::fs::read_to_string(&path).unwrap_or_else(|why| {
        panic!("the kernel's page on a thread of this process, {path}, wasn't read: {why}")
    });
    page.rsplit_once(')')
        .and_then(|(_, after)| after.trim_start().chars().next())
        .unwrap_or_else(|| {
            panic!("the kernel's page {path} names no state after its thread's name: {page:?}")
        })
}

/// Says a case's wait is over as it goes, however the case ends, so a
/// thread that watches for the wait ends with a case that failed.
struct Over<'a>(&'a AtomicBool);

impl Drop for Over<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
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
    let lines = if count == 1 { "line" } else { "lines" };
    format!(
        "<4>secret-asks: {count} {lines} the journal didn't take went unsaid on standard error\n"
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

/// All that `from` holds now, where it is read without waiting.
fn read_now(from: &mut impl Read) -> String {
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
fn say<W: AsFd>(aside: &Aside<W>, said: &mut Said, line: &str) -> bool {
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
/// answers what was read, what the lines taken come to, and how many
/// of the lines said once it was read were taken.
fn filled_then_read<W, R>(to: W, mut from: R) -> (String, String, usize)
where
    W: AsFd,
    R: Read,
{
    // The longest line the engine says, so a line that was taken
    // where only a shorter one fits would wait and be seen to.
    let line = told::line(6, &"x".repeat(told::MOST));
    let aside = Aside::new("secret-asks", to);
    let mut said = Said::default();
    let taken = (0..1 << 16)
        .take_while(|_| say(&aside, &mut said, &line))
        .count();
    assert!(
        taken > 0 && taken < 1 << 16,
        "what nobody reads took {taken} lines, where it takes some and not every one of 65536"
    );
    assert!(
        !say(&aside, &mut said, &line) && !say(&aside, &mut said, &line),
        "what took no more took a line with nothing read"
    );
    assert_eq!(
        (aside.unsaid(), said.refused),
        (3, 3),
        "the lines counted as unsaid, and those refused"
    );
    // Read a line's length at a time, a line said after each: one is
    // taken once there is room for all of it, and never in part. No
    // more is read so than was taken before anything was read, so
    // each read finds its bytes there whatever this machine's pipe
    // or stream holds, and waits on none.
    let mut read = Vec::new();
    let mut after = 0;
    for _ in 0..taken.min(16) {
        let mut some = vec![0; line.len() + 1];
        from.read_exact(&mut some)
            .expect("what was written is read");
        read.extend_from_slice(&some);
        if say(&aside, &mut said, &format!("after {after}")) {
            after += 1;
        }
    }
    // The rest is read to its end, which comes once nothing writes
    // there: a line said short or long is then seen by its bytes,
    // not by a read that waits for what was never written.
    drop(aside);
    from.read_to_end(&mut read).expect("the rest is read");
    (
        String::from_utf8_lossy(&read).into_owned(),
        said.written,
        after,
    )
}

/// Holds that what was read is the lines taken, whole and in their
/// order, with the count of those unsaid before the first taken
/// after them.
fn holds_whole_lines(what: &str, read: &str, written: &str, said_after: usize) {
    assert!(
        read == written,
        "what {what} was written isn't the lines it took, whole and in order: {} bytes read, \
         {} taken",
        read.len(),
        written.len()
    );
    let counted = read
        .lines()
        .filter(|line| line.ends_with(" went unsaid on standard error"));
    assert!(
        counted.count() > 0,
        "{what} was never told that lines went unsaid"
    );
    let after = read.lines().filter(|line| line.starts_with("after "));
    assert!(
        said_after > 0 && after.count() == said_after,
        "the {said_after} lines {what} took once it was read aren't each there once, or are none"
    );
}

#[test]
fn a_pipe_that_takes_no_more_holds_no_line_up_and_is_told_how_many_went_unsaid() {
    // A daemon the shell runs has a pipe for its standard error.
    let (read, written, after) = unwaited("a line said to a pipe that takes no more", || {
        let (from, to) = std::io::pipe().expect("a pipe is made");
        filled_then_read(to, from)
    });
    holds_whole_lines("a pipe", &read, &written, after);
}

#[test]
fn a_stream_that_takes_no_more_holds_no_line_up_and_is_told_how_many_went_unsaid() {
    // A daemon a unit runs has the journal's own stream for its
    // standard error, which is full when the journal reads nothing.
    let (read, written, after) = unwaited("a line said to a stream that takes no more", || {
        let (to, from) = UnixStream::pair().expect("a pair of sockets is made");
        filled_then_read(to, from)
    });
    holds_whole_lines("a stream", &read, &written, after);
}

#[test]
fn a_journal_that_takes_no_more_holds_no_line_up_and_each_is_said_aside() {
    // A line is sent with the asks held. Sent as any datagram is,
    // one to a journal whose socket was full waited there until the
    // journal read, and every ask with it. Sent without waiting it
    // is refused, and what it comes to is said aside: by each door a
    // line goes by, a reading's and the engine's own, and many times
    // by each, so a door that waited each time runs the minute out.
    // One that waited a moment each time isn't seen here: no bound
    // shorter than the minute holds on a builder of any speed (two
    // councils, 2026-12-13).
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
        let aside = Aside::new("secret-asks", to);
        let mut heard = String::new();
        for _ in 0..200 {
            reading::send_by(&path, &sent, &aside);
            told::say_by(&path, 6, "a line of the engine's own", &aside);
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
    // long; one that were is left unsaid whole, and counted. What
    // is measured is the line with the count said before it: a line
    // that fits alone and not behind its count is left unsaid too.
    // The count of one line is said as one, in the name it was made
    // with, and of no one cause: this line was never offered.
    let (to, mut from) = a_stream();
    let aside = Aside::new("passwords", to);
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
            "<4>passwords: 1 line the journal didn't take went unsaid on standard error\nafter\n"
        ),
        "the lines counted unsaid, and what was written, once a line was taken"
    );
    aside.say(&"x".repeat(libc::PIPE_BUF));
    aside.say(&"x".repeat(libc::PIPE_BUF - 2));
    assert_eq!(
        (aside.unsaid(), read_now(&mut from).len()),
        (2, 0),
        "the lines counted unsaid, and the bytes written, of a line that fits one piece alone \
         and not with the count before it"
    );
    aside.say("after");
    assert_eq!(
        (aside.unsaid(), read_now(&mut from).as_str()),
        (
            0,
            "<4>passwords: 2 lines the journal didn't take went unsaid on standard error\nafter\n"
        ),
        "the lines counted unsaid, and what was written, once a line was taken after two"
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
    read_by_nobody(&to);
    let pipe = Aside::new("secret-asks", to);
    let (to, from) = UnixStream::pair().expect("a pair of sockets is made");
    drop(from);
    read_by_nobody(&to);
    let stream = Aside::new("secret-asks", to);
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
fn a_pipe_whose_reader_goes_once_its_door_is_made_counts_each_later_line() {
    // A running daemon's shell ends after the door was made, where
    // the case above lays a reader gone before it. The door then
    // writes by its own description to a pipe nobody reads, and
    // what keeps that from ending the daemon is the write's signal
    // being ignored: no case wrote to such a pipe (a council,
    // 2026-12-13).
    let (from, to) = std::io::pipe().expect("a pipe is made");
    let ours = to.try_clone().expect("the writing end is held twice");
    let aside = Aside::new("secret-asks", to);
    aside.say("while read");
    let read = drained(&from);
    drop(from);
    read_by_nobody(&ours);
    for said in 1..=2 {
        aside.say("a line");
        assert_eq!(
            (aside.unsaid(), read.as_str()),
            (said, "while read\n"),
            "the lines counted unsaid to a pipe whose reader went once a line was read, and \
             what was read"
        );
    }
}

#[test]
fn a_pipe_is_read_by_nobody_only_once_each_copy_of_its_reader_is_closed() {
    // The cases here that drop their reader took the pipe for unread
    // at once, and a copy of the reader held elsewhere for a moment,
    // as a program started by another case holds one from its fork to
    // its exec, had a line taken that was wanted counted. Here another
    // thread holds the copy until the kernel says this one asleep,
    // which once this one has said it is about to wait is the wait
    // itself: a line said under the copy is taken, and one said after
    // the wait is counted. A wait that doesn't wait never sleeps, so
    // the copy is never let go and the wait comes back with a reader
    // still held, each time. Told to let go before the wait began,
    // the other thread often had, and a wait that didn't wait passed
    // (a council, 2026-12-14). No time is in it: the other thread
    // asks again until the kernel says so, or the wait is over.
    // What went wrong is said from both threads: the wait's word and
    // whether the other ever read this one asleep, with each state
    // it read of it: the last alone was the one after the wait, so
    // a thread the kernel said waited by another letter read as one
    // that ran. Left to the wait's own assert, a wait that
    // didn't wait and a thread never read asleep were both said as a
    // reader held or a wrong word asked (the council on that).
    let (from, to) = std::io::pipe().expect("a pipe is made");
    let copy = from.try_clone().expect("the reading end is held twice");
    let ours = to.try_clone().expect("the writing end is held twice");
    let aside = Aside::new("secret-asks", to);
    drop(from);
    aside.say("while a copy is held");
    let held = aside.unsaid();
    // SAFETY: the call takes nothing and answers this thread's id.
    let asker = unsafe { libc::gettid() };
    let flags = [(); 3].map(|()| AtomicBool::new(false));
    let [waiting, over, let_go] = &flags;
    let (said, parked, states) = std::thread::scope(|scope| {
        let holder = scope.spawn(move || {
            // Said however this thread ends, so the one that waits
            // never waits on a holder that failed.
            let _went = Over(let_go);
            let (mut parked, mut states) = (false, String::new());
            while !parked && !over.load(Ordering::SeqCst) {
                if waiting.load(Ordering::SeqCst) {
                    let state = state_of(asker);
                    if !states.contains(state) {
                        states.push(state);
                    }
                    parked = state == 'S';
                }
                std::thread::yield_now();
            }
            drop(copy);
            (parked, states)
        });
        let ended = Over(over);
        // From here to the ask inside the wait nothing may sleep: the
        // other thread takes this one's first sleep for the wait.
        waiting.store(true, Ordering::SeqCst);
        let said = waited_out(&ours);
        drop(ended);
        // Not slept through, as joining would: a holder that read
        // this thread asleep there said a wait that never waited had.
        while !let_go.load(Ordering::SeqCst) {
            std::thread::yield_now();
        }
        match holder.join() {
            Ok((parked, states)) => (said, parked, states),
            Err(why) => std::panic::resume_unwind(why),
        }
    });
    let seen = if parked {
        "let its copy go once it read this thread asleep".to_owned()
    } else if states.is_empty() {
        "read no state of this thread before the wait was over".to_owned()
    } else {
        format!("never read this thread asleep, the states it read of it {states:?}")
    };
    assert!(
        gone(said) && parked,
        "the wait for a pipe's last reader came back with the kernel's word {said:#x} of \
         it, and the thread that held a copy of the reader {seen}: a wait back while the \
         copy was held didn't wait or was never seen to, and one back with the copy let \
         go and a reader still said is another reader held or the wrong word asked"
    );
    aside.say("a line");
    assert_eq!(
        (held, aside.unsaid()),
        (0, 1),
        "the lines counted unsaid while a copy of the pipe's reader was held elsewhere, and \
         once the wait for it to close was over and one more was said"
    );
}

#[test]
fn a_pipe_and_a_stream_are_read_for_as_long_as_this_case_holds_a_copy_of_the_far_end() {
    // What the wait asks, asked with no wait while this thread holds
    // a copy of each far end: no other thread's turn changes the
    // answer, so an ask that says gone at once, or reads the wrong
    // word of the kernel's, fails here every time, where the case
    // above passed it whenever its other thread let go first (a
    // council, 2026-12-13). Asked with a wait under the copies it
    // says the same once the wait runs out, which no other ask here
    // ran. Once the copies go the wait is the bounded one: a program
    // another case starts may still hold each for a moment. A stream
    // is laid beside the pipe, the kernel's word for a far end gone
    // being another, and its line is read off the far end first: gone
    // with a line unread, a stream is said in error as a pipe is,
    // and an ask that read that word alone passed here (a council,
    // 2026-12-14); it failed only the case of a line said where
    // nobody reads any longer, whose stream nothing was written to.
    // That each then goes by a word of its own, the pipe in error and
    // the stream hung up alone, is asked of the kernel once the waits
    // are over: taken on trust, a stream that went in error too left
    // the wait's reading of the other word unrun (the council on
    // that).
    let (from, to) = std::io::pipe().expect("a pipe is made");
    let (near, far) = UnixStream::pair().expect("a pair of sockets is made");
    let mut copies = (
        from.try_clone().expect("the reading end is held twice"),
        far.try_clone().expect("the far end is held twice"),
    );
    let ours = (
        to.try_clone().expect("the writing end is held twice"),
        near.try_clone().expect("the near end is held twice"),
    );
    let (pipe, stream) = (
        Aside::new("secret-asks", to),
        Aside::new("secret-asks", near),
    );
    drop((from, far));
    let unread = (nobody_reads(&ours.0, 0), nobody_reads(&ours.1, 0));
    let waited = (nobody_reads(&ours.0, 1), nobody_reads(&ours.1, 1));
    pipe.say("while a copy is held");
    stream.say("while a copy is held");
    let held = (pipe.unsaid(), stream.unsaid());
    copies
        .1
        .set_nonblocking(true)
        .expect("the stream's far end is read without waiting");
    let taken = read_now(&mut copies.1);
    drop(copies);
    read_by_nobody(&ours.0);
    read_by_nobody(&ours.1);
    let words = (
        said_unasked(&ours.0, 0) & GONE,
        said_unasked(&ours.1, 0) & GONE,
    );
    pipe.say("a line");
    stream.say("a line");
    assert_eq!(
        (
            (unread, waited),
            held,
            taken.as_str(),
            words,
            (pipe.unsaid(), stream.unsaid())
        ),
        (
            ((false, false), (false, false)),
            (0, 0),
            "while a copy is held\n",
            (libc::POLLERR, libc::POLLHUP),
            (1, 1)
        ),
        "whether a pipe and a stream were said to be read by nobody while a copy of each \
         far end was held, asked with no wait and with one that ran out, the lines counted \
         unsaid to each under that copy, what the stream's far end had taken, which of \
         the kernel's words for a far end gone it said of each once the copies had gone \
         (in error for the pipe, hung up alone for the stream), and the lines counted \
         unsaid to each then, one more having been said"
    );
}

/// A pipe with a name, in a folder of the case's own: its reading
/// end, read without waiting, its writing end, which waits as a
/// shell's does, and the name.
fn a_named_pipe(name: &str) -> (File, File, std::path::PathBuf) {
    let path = folder(name).join("pipe");
    let made = Command::new("mkfifo")
        .arg(&path)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "no pipe was made at {}", path.display());
    let from = File::options()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(&path)
        .expect("the pipe opens to read");
    let to = File::options()
        .write(true)
        .open(&path)
        .expect("the pipe opens to write");
    (from, to, path)
}

/// Gives the pipe named `path` the rights `mode`: none, as another
/// user's pipe gives this one none, so it can't be opened again
/// though an end held writes to it, or its owner's, as a shortage
/// passes. It takes a user that rights hold back, as the one a
/// check is built by is.
fn rights(path: &std::path::Path, mode: u32) {
    std::fs::set_permissions(path, Permissions::from_mode(mode))
        .expect("the pipe's rights are set");
}

/// Fills the pipe `other` writes to, says a line it has no room
/// for, reads the pipe and says another: what filled the pipe with
/// each `.` taken off, the lines counted unsaid, and what the pipe
/// then holds.
fn refused_while_full(
    aside: &Aside<File>,
    other: &File,
    from: &mut File,
) -> (String, usize, String) {
    fill(other);
    aside.say("while full");
    let filled = read_now(from);
    aside.say("after");
    (
        filled.trim_matches('.').to_owned(),
        aside.unsaid(),
        read_now(from),
    )
}

#[test]
fn a_pipe_that_cant_be_opened_again_is_tried_at_each_line_and_its_count_says_why() {
    // The door opens a pipe again as a description of its own. It
    // did so once, and one failure shut it for the daemon's life:
    // each later line counted and none written, with a count that
    // read as a full pipe's (a council, 2026-12-13).
    let (mut from, to, path) = a_named_pipe("aside-shut");
    let other = to.try_clone().expect("a pipe's end is held twice");
    rights(&path, 0);
    let aside = Aside::new("secret-asks", to);
    aside.say("while shut");
    aside.say("still shut");
    assert_eq!(
        (aside.unsaid(), read_now(&mut from)),
        (2, String::new()),
        "the lines counted unsaid, and what a pipe holds, where it couldn't be opened again"
    );
    rights(&path, 0o600);
    aside.say("once it opens");
    let why = std::io::Error::from_raw_os_error(libc::EACCES);
    assert_eq!(
        (aside.unsaid(), read_now(&mut from)),
        (
            0,
            format!(
                "<4>secret-asks: 2 lines the journal didn't take went unsaid on standard error, \
                 which takes none without a wait: it can't be opened again: {why}\nonce it \
                 opens\n"
            )
        ),
        "the lines counted unsaid, and what the pipe holds, once it could be opened again"
    );
    // The count said, its reason has passed: a line a full pipe
    // refuses later is counted with none.
    assert_eq!(
        refused_while_full(&aside, &other, &mut from),
        (String::new(), 0, format!("{}after\n", unsaid(1))),
        "what a full pipe held beside what filled it, the lines counted unsaid, and what the \
         pipe holds once it was read and a line said, after a count that said why"
    );
}

#[test]
fn a_reason_the_journal_was_told_is_not_said_of_a_later_count() {
    // The journal takes a count as standard error does, and the
    // reason goes with it: kept past that, it was said of lines a
    // full pipe refused once the pipe could be opened again.
    let (mut from, to, path) = a_named_pipe("aside-shut-told");
    let other = to.try_clone().expect("a pipe's end is held twice");
    let journal_at = path.with_file_name("journal.sock");
    let journal = UnixDatagram::bind(&journal_at).expect("the journal stand-in binds");
    journal
        .set_nonblocking(true)
        .expect("the journal stand-in is read without waiting");
    rights(&path, 0);
    let aside = Aside::new("secret-asks", to);
    aside.say("while shut");
    aside.owed(&journal_at);
    let why = std::io::Error::from_raw_os_error(libc::EACCES);
    assert_eq!(
        (aside.unsaid(), told_now(&journal)),
        (
            0,
            vec![format!(
                "PRIORITY=4\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE=1 line the journal didn't \
                 take went unsaid on standard error, which takes none without a wait: it can't \
                 be opened again: {why}\n"
            )]
        ),
        "the lines still counted unsaid, and what the journal was told, of a pipe that \
         couldn't be opened again"
    );
    rights(&path, 0o600);
    assert_eq!(
        refused_while_full(&aside, &other, &mut from),
        (String::new(), 0, format!("{}after\n", unsaid(1))),
        "what a full pipe held beside what filled it, the lines counted unsaid, and what the \
         pipe holds once it was read and a line said, after the journal was told why"
    );
}

#[test]
fn lines_said_by_many_threads_at_once_are_each_counted() {
    // A daemon says lines from a thread for each ask and from the
    // engine's beside them. The count is read and kept with the
    // door held: read before the door was taken, two threads
    // refused at once kept one count between them, and no case
    // said lines from two threads (a council, 2026-12-13).
    let (from, to) = std::io::pipe().expect("a pipe is made");
    drop(from);
    read_by_nobody(&to);
    let aside = Aside::new("secret-asks", to);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..500 {
                    aside.say("a line");
                }
            });
        }
    });
    assert_eq!(
        aside.unsaid(),
        4000,
        "the lines counted unsaid once eight threads each said 500 to a pipe nobody reads"
    );
}

/// Whether a write by `to` waits where what it writes to takes no
/// more, as the kernel says of its description.
fn waits(to: &impl AsFd) -> bool {
    let said = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", to.as_fd().as_raw_fd()))
        .expect("the kernel says what a descriptor is");
    let flags = said
        .lines()
        .find_map(|line| line.strip_prefix("flags:"))
        .and_then(|flags| u32::from_str_radix(flags.trim(), 8).ok())
        .expect("what the kernel says of a descriptor holds its flags");
    flags & u32::try_from(libc::O_NONBLOCK).expect("a flag is a positive number") == 0
}

#[test]
fn a_pipe_another_writer_filled_holds_no_line_up_and_that_writer_waits_as_it_did() {
    // A daemon's standard error is written to by its password
    // managers and by each plain print of its own. Asked first
    // whether it had room and then written to as any print does, it
    // could be filled by one of them between the two, and the line
    // waited. Nothing is asked now: the line is written by a
    // description of the engine's own that can't wait. The one the
    // others share is left to wait as it did, where the same flag
    // set on it would have failed their writes (a council,
    // 2026-12-13). What is held here is that flag: an engine that
    // set it on the description it was given fails. The room taken
    // between a question and a write is not laid, and an engine
    // that asked first and then wrote by a description of its own
    // would pass, as it should.
    let (from, to) = std::io::pipe().expect("a pipe is made");
    let other = to.try_clone().expect("a pipe's end is held twice");
    let (filled, unsaid, still_waits, read) =
        unwaited("a line said to a pipe another writer filled", move || {
            let aside = Aside::new("secret-asks", to);
            aside.say("before");
            let filled = fill(&other);
            aside.say("while full");
            let unsaid = aside.unsaid();
            let read = drained(&from);
            aside.say("after");
            (filled, unsaid, waits(&other), read + &drained(&from))
        });
    assert!(
        filled > 0 && unsaid == 1,
        "the bytes another writer filled the pipe with, {filled}, and the lines counted unsaid \
         while it was full, {unsaid}, where one line was said"
    );
    assert!(
        still_waits,
        "the description the pipe's other writers share was set not to wait"
    );
    assert!(
        read == format!(
            "before\n{}{}after\n",
            ".".repeat(filled),
            super::aside::unsaid(1)
        ),
        "what the pipe held isn't the line before, the other writer's {filled} bytes, the \
         count of one and the line after: {} bytes, ending {:?}",
        read.len(),
        read.lines().last()
    );
}

#[test]
fn a_line_said_aside_on_standard_error_waits_on_no_print_held_up_there() {
    // A print keeps the standard library's lock on standard error
    // until all of it is written, so a thread held up part-way
    // through one, on a pipe that takes no more, keeps the lock for
    // as long. The engine's doors wrote by that lock, and waited
    // behind such a thread with the asks held. The lock is held
    // here as that thread holds it, and a line and a reading are
    // said to a journal that isn't there (a council, 2026-12-13).
    //
    // What fails the case is the bound alone: what this program's
    // standard error took of the two lines can't be read back. The
    // door is one made here as the engine's own is made, not that
    // one, which every case of this program shares: a line it
    // counted here was told to the next case's journal (a council,
    // 2026-12-13).
    let held = std::io::stderr().lock();
    unwaited(
        "a line said aside while a print held standard error",
        || {
            let nowhere = folder("held-print").join("journal.sock");
            let aside = Aside::new("secret-asks", std::io::stderr());
            told::say_by(
                &nowhere,
                6,
                "a line said while a print held standard error",
                &aside,
            );
            reading::send_by(&nowhere, &a_reading(), &aside);
        },
    );
    drop(held);
}

#[test]
fn a_count_told_to_the_journal_says_why_where_standard_error_takes_none_without_a_wait() {
    // A door that was never opened left a count that read as a full
    // pipe's, and the journal is the one place it can be told (a
    // council, 2026-12-13). Standard error is a folder here, which
    // nothing writes a line to.
    let inside = folder("aside-why");
    let path = inside.join("journal.sock");
    let aside = Aside::new(
        "passwords",
        File::open(&inside).expect("a folder is opened"),
    );
    told::say_by(&path, 6, "one the journal wasn't there for", &aside);
    let journal = UnixDatagram::bind(&path).expect("the journal stand-in binds");
    journal
        .set_nonblocking(true)
        .expect("the journal stand-in is read without waiting");
    told::say_by(&path, 6, "the journal is back", &aside);
    assert_eq!(
        (aside.unsaid(), told_now(&journal)),
        (
            0,
            vec![
                told::fields(6, "the journal is back"),
                "PRIORITY=4\nSYSLOG_IDENTIFIER=passwords\nMESSAGE=1 line the journal didn't take \
                 went unsaid on standard error, which takes none without a wait: it is no \
                 socket, file, pipe or terminal\n"
                    .to_owned(),
            ]
        ),
        "the lines still counted unsaid, and what the journal was told once it was back, of a \
         standard error that is a folder"
    );
}

/// Every line the journal's stand-in holds now.
fn told_now(journal: &UnixDatagram) -> Vec<String> {
    let mut told = Vec::new();
    let mut line = vec![0; 4096];
    while let Ok(length) = journal.recv(&mut line) {
        told.push(String::from_utf8_lossy(&line[..length]).into_owned());
    }
    told
}

#[test]
fn a_count_of_lines_unsaid_is_told_to_the_journal_once_it_takes_a_line_again() {
    // The count was said only before a later line that the journal
    // refused too. A journal that stalled for a moment and came
    // back took every later line, so the count was never said, and
    // a day's readings ran short with nothing to say they had (a
    // council, 2026-12-13). Here standard error has no reader, as a
    // stalled journal's own stream has none, and the journal comes
    // back.
    let path = folder("journal-back").join("journal.sock");
    let (from, to) = std::io::pipe().expect("a pipe is made");
    drop(from);
    read_by_nobody(&to);
    let aside = Aside::new("passwords", to);
    told::say_by(&path, 6, "one the journal wasn't there for", &aside);
    reading::send_by(&path, &a_reading(), &aside);
    aside.owed(&path);
    assert_eq!(
        aside.unsaid(),
        2,
        "the lines counted unsaid with no journal and nobody reading standard error, once the \
         count was offered to the journal that isn't there"
    );
    let journal = UnixDatagram::bind(&path).expect("the journal stand-in binds");
    journal
        .set_nonblocking(true)
        .expect("the journal stand-in is read without waiting");
    told::say_by(&path, 6, "the journal is back", &aside);
    told::say_by(&path, 6, "and takes another", &aside);
    let counted = |count: &str| {
        format!(
            "PRIORITY=4\nSYSLOG_IDENTIFIER=passwords\nMESSAGE={count} the journal didn't take \
             went unsaid on standard error\n"
        )
    };
    assert_eq!(
        (aside.unsaid(), told_now(&journal)),
        (
            0,
            vec![
                told::fields(6, "the journal is back"),
                counted("2 lines"),
                told::fields(6, "and takes another"),
            ]
        ),
        "the lines still counted unsaid, and what the journal was told once it was back: the \
         count once, after the first line it took"
    );
    // A reading the journal takes says the count as an engine's
    // line does.
    drop(journal);
    std::fs::remove_file(&path).expect("the journal stand-in goes");
    told::say_by(&path, 6, "one more the journal wasn't there for", &aside);
    let journal = UnixDatagram::bind(&path).expect("the journal stand-in binds again");
    journal
        .set_nonblocking(true)
        .expect("the journal stand-in is read without waiting");
    reading::send_by(&path, &a_reading(), &aside);
    assert_eq!(
        (aside.unsaid(), told_now(&journal)),
        (0, vec![a_reading(), counted("1 line")]),
        "the lines still counted unsaid, and what the journal was told by a reading it took"
    );
}

#[test]
fn a_file_is_written_on_from_where_it_stood_and_what_has_no_reader_takes_each_line() {
    // Standard error may be a file a unit names, which waits on no
    // reader and is written as it is: opened again by its name it
    // would be written from its start, over what it held. It may be
    // a device, as a terminal is, which is written by a description
    // of the engine's own: the engine's own cases read which way
    // it chose, since the device here takes a line by any. A thing
    // that is neither, nor a pipe nor a socket, can't be written
    // without a wait, and each line to it is counted.
    let inside = folder("aside-kinds");
    let path = inside.join("said");
    let mut file = File::create(&path).expect("a file is made");
    file.write_all(b"before\n").expect("a file is written");
    let to_file = Aside::new(
        "secret-asks",
        file.try_clone().expect("a file is held twice"),
    );
    to_file.say("a line");
    assert_eq!(
        (
            to_file.unsaid(),
            std::fs::read_to_string(&path).expect("the file is read")
        ),
        (0, "before\na line\n".to_owned()),
        "the lines counted unsaid to a file, and what the file holds after"
    );
    let device = File::options()
        .write(true)
        .open("/dev/null")
        .expect("the device that takes anything opens");
    let to_device = Aside::new("secret-asks", device);
    let to_folder = Aside::new(
        "secret-asks",
        File::open(&inside).expect("a folder is opened"),
    );
    to_device.say("a line");
    to_folder.say("a line");
    assert_eq!(
        (to_device.unsaid(), to_folder.unsaid()),
        (0, 1),
        "the lines counted unsaid to a device that takes anything, and to a folder"
    );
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
