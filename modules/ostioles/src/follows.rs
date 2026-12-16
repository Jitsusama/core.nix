//! One window's own socket followed: a watch of its `window` record, held
//! open on a thread of its own for as long as the window lives, each
//! answer handed to the daemon's loop as it comes.
//!
//! A socket is on the disk a moment before its window answers on it, and
//! a window that starts again answers a moment after it hung up, so a
//! watch that can't be opened, or ends, is opened again, a while apart
//! and for no longer than half a minute with no answer (tries.rs). It is
//! given up at once where the socket has gone, which is a window that
//! ended, or where no process of its name is left, which is one that was
//! killed and left its socket behind. Nothing is tried on a clock while
//! a window answers.
//!
//! A watch that ends tells the loop, which then holds what the window
//! said of itself no longer. One kind of end is told apart: a watch
//! that had answered and was hung up on. A window that runs does that
//! to a watch that reads too slowly (../daemon-serve), and with its
//! record let go a list would lack a window that is open until the
//! watch opened again answers, which is long enough for whoever reads
//! the list to open a second. So that end is told the loop by no word,
//! which leaves its record held across the one try after it, and the
//! next watch says the rest: answered, the window runs; unanswered or
//! refused, it ends like any other. That try is as far off as the tries
//! before it left it, two seconds at the most (tries.rs), and a window
//! that ended is listed for as long; a show passed to it meanwhile
//! finds no socket and goes on to the next.
//!
//! What a socket says is a window's only where the process that listens
//! on it is the one it is named for (socket.rs), so a socket another
//! process listens on is followed no further and the journal says which.
//! A watch is waited on for its first answer one second and no longer,
//! from before its socket is connected to until that answer's last
//! letter, so a socket that takes no connection, takes one and says
//! nothing, or says an answer that never ends, ends its watch like one
//! that hung up; after that first answer a window says more
//! only as its record moves, and is waited on for as long as it runs. A
//! line past the longest a window says ends the watch too, said to the
//! journal once. And a following whose socket went is ended there and
//! then, its connection shut under it, where it would wait on a window
//! that says no more.
//!
//! A following that ends tells the loop so, last of all it says, so the
//! loop counts the followings that still run and no name it follows no
//! longer keeps a window out. What one tells the journal is paced by
//! its kind (journal.rs), since a name is any program's to lay again.
//! And one whose window says more than the loop has taken waits on the
//! loop before it reads on (lib.rs), so nothing a window says is kept
//! past a few answers of it.
//!
//! Long because its cases follow windows standing in over real sockets,
//! one stand-in for each way a watch ends, and each is read beside the
//! arm of `watched` it holds.

use std::io::{self, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::spoken;
use serde_json::json;

use crate::Heard;
use crate::interface::WINDOW;
use crate::journal::Journal;
use crate::socket::{self, Line};
use crate::tries::{PATIENCE, Tries};

/// How long a watch is waited on for its first answer, its connection
/// taken and that answer said whole: a window answers as its socket
/// takes the connection, so one that hasn't in a second isn't
/// answering, and is tried again like one that hung up.
const ANSWERS: Duration = Duration::from_secs(1);

/// Where the kernel keeps a folder for each process that lives, by its
/// number.
const PROCESSES: &str = "/proc";

/// The priority of what a following tells the journal: a warning, as
/// systemd reads it off a line's start.
const WARNING: u8 = 4;

/// The kinds of line a following tells the journal, each paced apart.
const ANOTHERS: &str = "another's socket";
const SAID_TOO_MUCH: &str = "a line too long";
const GIVEN_UP: &str = "given up";

/// What ends a following from outside it, once its window's socket went.
#[derive(Debug, Default)]
pub struct Stop {
    stopped: AtomicBool,
    /// Its watch's connection while one is open, shut as it's stopped so
    /// a read waiting on the window ends.
    open: Mutex<Option<UnixStream>>,
}

impl Stop {
    /// Ends the following: nothing more is tried, and a watch that is
    /// open is hung up on.
    pub fn now(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        if let Some(open) = self.open().take() {
            // One that can't be shut has ended by itself.
            let _ = open.shutdown(Shutdown::Both);
        }
    }

    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    /// Keeps `watch` to hang up on, answering whether the following
    /// goes on: it is kept before that is read, so a stop that came
    /// first is seen here and one that comes after finds the watch.
    fn holds(&self, watch: &UnixStream) -> bool {
        let Ok(kept) = watch.try_clone() else {
            return false;
        };
        *self.open() = Some(kept);
        !self.stopped()
    }

    /// Lets the watch that ended go.
    fn lets_go(&self) {
        self.open().take();
    }

    fn open(&self) -> std::sync::MutexGuard<'_, Option<UnixStream>> {
        self.open.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One window to follow.
#[derive(Debug)]
pub struct Window {
    /// Its socket, named for its process.
    pub socket: PathBuf,
    pub process: u32,
    /// Which following of it this is, said with all it hears.
    pub turn: u64,
    /// Ends it once its socket went.
    pub stop: Arc<Stop>,
}

/// Follows `window` on a thread of its own, handing each answer of its
/// watch, and each end of it, to `to`, until the window is gone, given up
/// or the loop it hands to has ended; then tells `to` it follows no more.
/// What a person reading the journal would want to know goes to
/// `journal`.
///
/// # Errors
///
/// The thread couldn't be started.
pub fn follow(window: Window, to: SyncSender<Heard>, journal: Arc<Journal>) -> io::Result<()> {
    let followed = move || {
        let (process, turn) = (window.process, window.turn);
        followed(&window, &to, &mut |kind, line| {
            journal.say(WARNING, kind, line);
        });
        // A loop that ended has no place to free.
        let _ = to.send(Heard::Left { process, turn });
    };
    thread::Builder::new().spawn(followed).map(drop)
}

/// How one watch of a window ended.
enum Ended {
    /// It couldn't be opened, hung up before it answered, didn't answer
    /// in time, was refused or said something outside the interface:
    /// tried again.
    Dropped,
    /// It answered and was then hung up on: where it's tried again the
    /// loop is told nothing, so what its window said is held meanwhile.
    HungUp,
    /// It said a line past the longest a window says.
    SaidTooMuch,
    /// Another process listens on its socket than the one it's named
    /// for, this one where the kernel names it.
    AnotherS(Option<u32>),
    /// The daemon's loop has ended, so there is nobody to tell.
    Untold,
}

/// Holds one watch of `window` open, handing each answer to `to` and
/// telling `tries` of it, until it ends, and says how it ended.
fn watched(window: &Window, to: &SyncSender<Heard>, tries: &mut Tries) -> Ended {
    let first_by = Instant::now() + ANSWERS;
    let Ok(stream) = socket::reached(&window.socket, ANSWERS) else {
        return Ended::Dropped;
    };
    if !window.stop.holds(&stream) {
        return Ended::Dropped;
    }
    let listens = socket::other_end(&stream);
    if listens != Some(window.process) {
        return Ended::AnotherS(listens);
    }
    let hello = json!({"id": 1, "ask": "hello"});
    let watch = json!({"id": 2, "ask": "watch", "kind": WINDOW});
    if writeln!(&stream, "{hello}\n{watch}").is_err() {
        return Ended::Dropped;
    }
    let mut lines = BufReader::new(&stream);
    let mut answered = false;
    loop {
        // Only its first answer is waited on by a clock.
        let by = (!answered).then_some(first_by);
        let line = match socket::line(&mut lines, by) {
            Line::Said(line) => line,
            Line::TooLong => return Ended::SaidTooMuch,
            Line::Ended if answered => return Ended::HungUp,
            // A line that can't be read as words is no window's.
            Line::Ended | Line::Silent | Line::Unread => return Ended::Dropped,
        };
        let answer = match spoken(&line) {
            Ok(Some(answer)) => answer,
            Ok(None) => continue,
            // A line outside the interface is no window's.
            Err(_) => return Ended::Dropped,
        };
        if answer.get("id") != Some(&json!(2)) {
            continue;
        }
        if answer.get("error").is_some() {
            return Ended::Dropped;
        }
        answered = true;
        let said = Heard::Said {
            process: window.process,
            turn: window.turn,
            answer,
        };
        if to.send(said).is_err() {
            return Ended::Untold;
        }
        tries.answered();
    }
}

/// Follows `window` until it's gone or given up, telling `journal` why,
/// and which kind of line that is, where a person reading it would want
/// to know.
fn followed(
    window: &Window,
    to: &SyncSender<Heard>,
    journal: &mut dyn FnMut(&'static str, String),
) {
    let (process, turn) = (window.process, window.turn);
    let mut tries = Tries::begun(Instant::now());
    let mut said_too_much = false;
    loop {
        let opened = Instant::now();
        let ended = watched(window, to, &mut tries);
        window.stop.lets_go();
        if matches!(ended, Ended::Untold) {
            return;
        }
        let lives = Path::new(PROCESSES).join(process.to_string()).exists();
        let over = matches!(ended, Ended::AnotherS(_))
            || window.stop.stopped()
            || !window.socket.exists()
            || !lives;
        let wait = (!over)
            .then(|| tries.ended(opened, Instant::now()))
            .flatten();
        // Held only for a window still to be tried: one that is over
        // has no watch after this to say its record goes.
        let held = matches!(ended, Ended::HungUp) && wait.is_some();
        if !held && to.send(Heard::Ended { process, turn }).is_err() {
            return;
        }
        match ended {
            Ended::AnotherS(listens) => {
                let listens = listens.map_or_else(
                    || "no process the kernel names".to_owned(),
                    |listens| format!("process {listens}"),
                );
                journal(
                    ANOTHERS,
                    format!(
                        "the socket named for process {process} is listened on by {listens}, \
                         so what it says is no window's and it's followed no longer"
                    ),
                );
                return;
            }
            Ended::SaidTooMuch if !said_too_much => {
                said_too_much = true;
                journal(
                    SAID_TOO_MUCH,
                    format!(
                        "the window of process {process} said a line past {} KiB, which is \
                         no window's record, so it isn't held",
                        socket::LONGEST / 1024
                    ),
                );
            }
            _ => {}
        }
        // Stopped is read again: the loop may have been waited on to
        // take what was sent, and stopped this following meanwhile.
        if over || window.stop.stopped() {
            return;
        }
        let Some(wait) = wait else {
            journal(
                GIVEN_UP,
                format!(
                    "the window of process {process} left its socket and hasn't answered on \
                     it for {} s, so it's followed no longer",
                    PATIENCE.as_secs()
                ),
            );
            return;
        };
        thread::sleep(wait);
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, Write};
    use std::os::unix::net::UnixListener;
    use std::sync::atomic::AtomicU64;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError};

    use serde_json::{Value, json};

    use super::*;
    use crate::UNTAKEN;

    /// How long a case waits on a following, which is well past the
    /// second a following itself waits on a window, however busy the
    /// host is; only a case that fails waits it out.
    const WAITS: Duration = Duration::from_secs(10);

    /// A process's number no process has: past the most the kernel gives.
    const NO_PROCESS: u32 = 4_000_000_000;

    /// A folder of windows' sockets, a case's own.
    fn sockets(case: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("ostioles-f-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the windows' folder is made");
        folder
    }

    /// A window standing in at the socket named for `named` in
    /// `sockets`, which says `lines` to each watch of it and then no
    /// more, its connection kept.
    fn window(sockets: &Path, named: u32, lines: &[String]) {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        let lines = lines.to_vec();
        thread::spawn(move || {
            // Kept so a window that says no more doesn't hang up either.
            let mut kept = Vec::new();
            for stream in listener.incoming() {
                let mut stream = stream.expect("a connection is taken");
                // A following that hung up mid-line is written no more.
                let _ = lines.iter().try_for_each(|line| writeln!(stream, "{line}"));
                kept.push(stream);
            }
        });
    }

    /// A window standing in at the socket named for `named` in
    /// `sockets`, which hangs up on its first watch and says `lines` to
    /// each after, as one whose socket is there before it answers.
    fn late(sockets: &Path, named: u32, lines: &[String]) {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        let lines = lines.to_vec();
        thread::spawn(move || {
            let mut kept = Vec::new();
            for (nth, stream) in listener.incoming().enumerate() {
                let mut stream = stream.expect("a connection is taken");
                if nth == 0 {
                    continue;
                }
                // A following that hung up mid-line is written no more.
                let _ = lines.iter().try_for_each(|line| writeln!(stream, "{line}"));
                kept.push(stream);
            }
        });
    }

    /// Reads the two asks a watch opens with, so a connection dropped
    /// after has nothing unread, and what was said on it is read
    /// before its end is.
    fn asked(stream: &UnixStream) {
        let mut asks = BufReader::new(stream);
        for _ in 0..2 {
            let _ = asks.read_line(&mut String::new());
        }
    }

    /// A window standing in at the socket named for `named` in
    /// `sockets`, which says `lines` to each watch of it and hangs up on
    /// the first that heard them whole, as one that runs does on a watch
    /// that fell too far behind it; each watch after is kept. A watch
    /// the host kept it from answering in time was let go by the
    /// following itself, and isn't the one it hangs up on.
    fn hanging_up_once(sockets: &Path, named: u32, lines: &[String]) {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        let lines = lines.to_vec();
        thread::spawn(move || {
            let mut kept = Vec::new();
            let mut hung_up = false;
            for stream in listener.incoming() {
                let mut stream = stream.expect("a connection is taken");
                asked(&stream);
                // A following that hung up first is written no more.
                let heard = lines
                    .iter()
                    .try_for_each(|line| writeln!(stream, "{line}"))
                    .is_ok();
                if heard && !hung_up {
                    hung_up = true;
                } else {
                    kept.push(stream);
                }
            }
        });
    }

    /// A window standing in at the socket named for `named` in
    /// `sockets`, which says `lines` to the first watch that hears them
    /// whole and then ends: what it listened with goes first and the
    /// watch after it, so the watch tried again is refused. The name it
    /// was bound at is left. A watch the host kept it from answering in
    /// time was let go by the following itself, and it ends on none such.
    fn ending_once_heard(sockets: &Path, named: u32, lines: &[String]) {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        let lines = lines.to_vec();
        thread::spawn(move || {
            loop {
                let (mut stream, _) = listener.accept().expect("a connection is taken");
                asked(&stream);
                let heard = lines
                    .iter()
                    .try_for_each(|line| writeln!(stream, "{line}"))
                    .is_ok();
                if heard {
                    drop(listener);
                    drop(stream);
                    return;
                }
            }
        });
    }

    /// A program standing in at the socket named for `named` in
    /// `sockets`, which answers each watch's hello and then says a line
    /// with no end, a letter at a time and a tenth of a second apart,
    /// for as long as it's listened to.
    fn dripping(sockets: &Path, named: u32) {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.expect("a connection is taken");
                thread::spawn(move || {
                    // A following that hung up is written no more.
                    let mut said = writeln!(stream, "{}", hello());
                    while said.is_ok() {
                        // The pace of the drip, which is the case's own.
                        thread::sleep(Duration::from_millis(100));
                        said = stream.write_all(b"x");
                    }
                });
            }
        });
    }

    /// A window standing in at the socket named for `named` in
    /// `sockets`, which answers each watch and then says its record
    /// again and again for as long as it's read, counting each said: a
    /// watch the host kept it from answering in time is opened again,
    /// and flooded as the first would have been.
    fn flooding(sockets: &Path, named: u32) -> Arc<AtomicU64> {
        let listener =
            UnixListener::bind(sockets.join(named.to_string())).expect("its socket is made");
        let said = Arc::new(AtomicU64::new(0));
        let count = Arc::clone(&said);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.expect("a connection is taken");
                let count = Arc::clone(&count);
                thread::spawn(move || {
                    let record = records(named, 1);
                    // A following that hung up is written no more.
                    let mut written = writeln!(stream, "{}", hello());
                    while written.is_ok() {
                        written = writeln!(stream, "{record}");
                        count.fetch_add(1, Ordering::SeqCst);
                    }
                });
            }
        });
        said
    }

    /// A socket named for `named` in `sockets` that takes no connection:
    /// its queue holds one, and the one answered with is in it.
    fn full(sockets: &Path, named: u32) -> (UnixListener, UnixStream) {
        use std::os::fd::AsRawFd;

        let socket = sockets.join(named.to_string());
        let listener = UnixListener::bind(&socket).expect("its socket is made");
        // SAFETY: listen takes a socket that is open, which the listener
        // holds, and a count; it keeps neither.
        let shrunk = unsafe { libc::listen(listener.as_raw_fd(), 0) };
        assert_eq!(shrunk, 0, "its queue is cut to one connection");
        let waiting = UnixStream::connect(&socket).expect("the one place in its queue is taken");
        (listener, waiting)
    }

    /// The first answer of a watch that `heard` is handed within a
    /// case's patience, passing over a watch that ended first: a window
    /// standing in that the host kept from answering for the second a
    /// following waits is tried again, and answers then.
    fn said(heard: &Receiver<Heard>) -> Option<Heard> {
        let by = Instant::now() + WAITS;
        loop {
            match heard.recv_timeout(by.saturating_duration_since(Instant::now())) {
                Ok(said @ Heard::Said { .. }) => return Some(said),
                Ok(_) => {}
                Err(_) => return None,
            }
        }
    }

    /// What a window answers a hello.
    fn hello() -> String {
        json!({"id": 1, "version": 1, "domain": "ostiole-window"}).to_string()
    }

    /// What the window of `process` answers a watch, a record of
    /// `letters` letters more than its key, kind and process.
    fn records(process: u32, letters: usize) -> String {
        let record = json!({"key": format!("window:{process}"), "kind": "window",
            "process": process, "name": "x".repeat(letters)});
        json!({"id": 2, "records": [record]}).to_string()
    }

    /// The window to follow at the socket named for `process`.
    fn at(sockets: &Path, process: u32) -> Window {
        Window {
            socket: sockets.join(process.to_string()),
            process,
            turn: 1,
            stop: Arc::default(),
        }
    }

    /// A following of `window` on a thread of its own: what it hands on,
    /// and what it tells the journal.
    fn following(window: Window) -> (Receiver<Heard>, Receiver<String>) {
        let (to, heard) = mpsc::sync_channel(UNTAKEN);
        let (tells, journal) = mpsc::channel();
        thread::spawn(move || {
            followed(&window, &to, &mut |_, line| {
                let _ = tells.send(line);
            });
        });
        (heard, journal)
    }

    /// Whether the following that hands to `heard` ends within a case's
    /// patience, whatever it hands on first.
    fn ends(heard: &Receiver<Heard>) -> bool {
        let by = Instant::now() + WAITS;
        loop {
            match heard.recv_timeout(by.saturating_duration_since(Instant::now())) {
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => return true,
                Err(RecvTimeoutError::Timeout) => return false,
            }
        }
    }

    /// The key of the first record an answer handed on holds.
    fn key_of(heard: &Heard) -> Option<&Value> {
        match heard {
            Heard::Said { answer, .. } => answer["records"].get(0)?.get("key"),
            _ => None,
        }
    }

    #[test]
    fn what_a_window_says_of_itself_is_handed_on() {
        let own = std::process::id();
        let sockets = sockets("says");
        window(&sockets, own, &[hello(), records(own, 1)]);

        let (heard, _journal) = following(at(&sockets, own));

        let first = said(&heard).expect("its watch answers");
        assert_eq!(
            key_of(&first),
            Some(&json!(format!("window:{own}"))),
            "what was handed on first: {first:?}"
        );
    }

    #[test]
    fn a_window_that_hung_up_on_its_first_watch_is_tried_again_and_heard() {
        let own = std::process::id();
        let sockets = sockets("late");
        late(&sockets, own, &[hello(), records(own, 1)]);

        let (heard, _journal) = following(at(&sockets, own));

        let first = heard.recv_timeout(WAITS);
        assert!(
            matches!(first, Ok(Heard::Ended { .. })),
            "a watch hung up on wasn't said to have ended: {first:?}"
        );
        let next = said(&heard).expect("the watch opened again answers");
        assert_eq!(
            key_of(&next),
            Some(&json!(format!("window:{own}"))),
            "what the watch opened again handed on: {next:?}"
        );
    }

    #[test]
    fn a_window_that_hung_up_on_a_watch_it_had_answered_isnt_said_to_have_ended() {
        let own = std::process::id();
        let sockets = sockets("hung-up-heard");
        hanging_up_once(&sockets, own, &[hello(), records(own, 1)]);

        let (heard, _journal) = following(at(&sockets, own));
        said(&heard).expect("its first watch answers");

        // A window that runs hangs up on a watch that reads too slowly,
        // and what it said of itself is true until it says otherwise.
        let by = Instant::now() + WAITS;
        loop {
            let next = heard.recv_timeout(by.saturating_duration_since(Instant::now()));
            assert!(
                !matches!(next, Ok(Heard::Ended { .. })),
                "a window that runs was said to have ended as it hung up on a watch, so its \
                 record goes until the watch opened again answers: {next:?}"
            );
            if matches!(next, Ok(Heard::Said { .. })) {
                break;
            }
            assert!(next.is_ok(), "the watch opened again never answered");
        }
    }

    #[test]
    fn a_window_whose_socket_refuses_the_watch_tried_again_is_said_to_have_ended() {
        let own = std::process::id();
        let sockets = sockets("refuses-again");
        ending_once_heard(&sockets, own, &[hello(), records(own, 1)]);

        let (heard, _journal) = following(at(&sockets, own));
        said(&heard).expect("its first watch answers");

        // Its process is this one, which lives, and its name is left,
        // so only its socket says that nothing listens there.
        let by = Instant::now() + WAITS;
        loop {
            let next = heard.recv_timeout(by.saturating_duration_since(Instant::now()));
            if matches!(next, Ok(Heard::Ended { .. })) {
                break;
            }
            assert!(
                next.is_ok(),
                "a window whose socket refuses a watch was never said to have ended"
            );
        }
    }

    #[test]
    fn a_window_that_answered_is_waited_on_past_the_second_its_first_answer_had() {
        let own = std::process::id();
        let sockets = sockets("waited-on");
        window(&sockets, own, &[hello(), records(own, 1)]);
        let (heard, _journal) = following(at(&sockets, own));
        said(&heard).expect("its watch answers");

        // Half as long again as a first answer is waited on: a watch cut
        // off at the second would have said so by then, and a busy host
        // only has it said later.
        let next = heard.recv_timeout(ANSWERS + ANSWERS / 2);

        assert!(
            matches!(next, Err(RecvTimeoutError::Timeout)),
            "a window that answered and had no more to say was not waited on: {next:?}"
        );
    }

    #[test]
    fn a_first_answer_said_a_letter_at_a_time_is_waited_on_no_longer_than_any() {
        let own = std::process::id();
        let sockets = sockets("dripping");
        dripping(&sockets, own);

        let (heard, _journal) = following(at(&sockets, own));

        let first = heard.recv_timeout(WAITS);
        assert!(
            matches!(first, Ok(Heard::Ended { .. })),
            "a watch whose answer never ends was waited on past its second: {first:?}"
        );
    }

    #[test]
    fn a_socket_that_takes_no_connection_ends_the_watch() {
        let own = std::process::id();
        let sockets = sockets("full");
        let _full = full(&sockets, own);

        let (heard, _journal) = following(at(&sockets, own));

        let first = heard.recv_timeout(WAITS);
        assert!(
            matches!(first, Ok(Heard::Ended { .. })),
            "a socket whose queue is full was waited on to take the watch: {first:?}"
        );
    }

    #[test]
    fn a_window_that_says_more_than_is_taken_is_read_no_further() {
        let own = std::process::id();
        let sockets = sockets("flooding");
        let said = flooding(&sockets, own);

        // Nothing it hands on is taken.
        let (_heard, _journal) = following(at(&sockets, own));

        // It says no more once what it said fills the connection, which
        // is a few thousand records: the same count half a second apart
        // is a window written to a stop, and a busy host only has it
        // seen later. A following that kept far more than its bound
        // would stop as surely, only far past what a connection holds.
        let by = Instant::now() + WAITS;
        let mut before = said.load(Ordering::SeqCst);
        let stopped = loop {
            thread::sleep(Duration::from_millis(500));
            let now = said.load(Ordering::SeqCst);
            if now == before && now > 0 {
                break true;
            }
            if Instant::now() >= by {
                break false;
            }
            before = now;
        };
        assert!(
            stopped && before < 100_000,
            "a window nobody took the answers of was read on, {before} records of it kept"
        );
    }

    #[test]
    fn a_socket_another_process_listens_on_is_no_windows() {
        let sockets = sockets("anothers");
        // The machine's first process lives, and isn't what listens here.
        window(&sockets, 1, &[hello(), records(1, 1)]);

        let (heard, journal) = following(at(&sockets, 1));

        let first = heard
            .recv_timeout(WAITS)
            .expect("the following says how it went");
        assert!(
            matches!(first, Heard::Ended { process: 1, .. }),
            "what it said was handed on, though another process listens there: {first:?}"
        );
        assert!(ends(&heard), "it was followed on");
        let told: Vec<String> = journal.try_iter().collect();
        let own = std::process::id();
        assert!(
            told.len() == 1 && told[0].contains("process 1 ") && told[0].contains(&own.to_string()),
            "the journal names the socket's process and the one that listens, once: {told:?}"
        );
    }

    #[test]
    fn a_line_longer_than_a_window_says_is_not_handed_on() {
        let own = std::process::id();
        let sockets = sockets("too-long");
        window(&sockets, own, &[hello(), records(own, 70_000)]);

        let (heard, journal) = following(at(&sockets, own));

        let first = heard
            .recv_timeout(WAITS)
            .expect("the following says how it went");
        assert!(
            matches!(first, Heard::Ended { .. }),
            "a record of 70,000 letters was handed on: {}",
            key_of(&first).map_or_else(|| format!("{first:?}"), Value::to_string)
        );
        let told = journal.recv_timeout(WAITS).expect("the journal is told");
        assert!(told.contains("64 KiB"), "the bound it passed: {told}");
    }

    #[test]
    fn a_window_that_answers_no_watch_ends_it() {
        let own = std::process::id();
        let sockets = sockets("silent");
        window(&sockets, own, &[]);

        let (heard, _journal) = following(at(&sockets, own));

        let first = heard.recv_timeout(WAITS);
        assert!(
            matches!(first, Ok(Heard::Ended { .. })),
            "a window that took its watch and said nothing was waited on: {first:?}"
        );
    }

    #[test]
    fn a_following_stopped_ends_though_its_window_says_no_more() {
        let own = std::process::id();
        let sockets = sockets("stopped");
        window(&sockets, own, &[hello(), records(own, 1)]);
        let window = at(&sockets, own);
        let stop = Arc::clone(&window.stop);
        let (heard, _journal) = following(window);
        said(&heard).expect("its watch answers");

        stop.now();

        // Its watch had answered and is hung up on as it's stopped. A
        // watch so ended is held only for a window still to be tried,
        // which one stopped isn't: left held, nothing comes to end it.
        let by = Instant::now() + WAITS;
        let mut ended = false;
        let over = loop {
            match heard.recv_timeout(by.saturating_duration_since(Instant::now())) {
                Ok(Heard::Ended { .. }) => ended = true,
                Ok(_) => {}
                Err(RecvTimeoutError::Disconnected) => break true,
                Err(RecvTimeoutError::Timeout) => break false,
            }
        };
        assert!(
            over,
            "it waits on a window whose socket went, for as long as that window runs"
        );
        assert!(
            ended,
            "a following stopped as its answered watch was hung up on never said that watch \
             ended, so what its window said stays held with no watch left to end it"
        );
    }

    #[test]
    fn a_socket_no_process_is_left_for_is_given_up_at_once() {
        let sockets = sockets("killed");
        std::fs::write(sockets.join(NO_PROCESS.to_string()), "").expect("a name is left");

        let (heard, journal) = following(at(&sockets, NO_PROCESS));

        assert!(ends(&heard), "it was tried on with no process left");
        let told: Vec<String> = journal.try_iter().collect();
        assert_eq!(told, Vec::<String>::new(), "nothing is the journal's");
    }

    #[test]
    fn a_socket_that_went_is_followed_no_longer() {
        let sockets = sockets("went");

        let (heard, journal) = following(at(&sockets, std::process::id()));

        let first = heard
            .recv_timeout(WAITS)
            .expect("the following says how it went");
        assert!(matches!(first, Heard::Ended { .. }), "{first:?}");
        assert!(ends(&heard), "it was tried on with its socket gone");
        let told: Vec<String> = journal.try_iter().collect();
        assert_eq!(told, Vec::<String>::new(), "nothing is the journal's");
    }
}
