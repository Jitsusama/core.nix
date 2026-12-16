//! A window that hangs up on a show it took: one that runs on may yet
//! show the cell, so no other is tried, and one that ended is passed
//! over, though its socket took a connection for a moment more. Which
//! it is, a hello says: answered or met with silence it runs on, and
//! hung up on it has ended. One the hello couldn't be asked of is
//! taken to run on too, since only what a window's socket says reads
//! as its end.

use std::os::fd::AsRawFd;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::AtomicUsize;

use super::*;

#[test]
fn a_window_that_ended_as_it_took_the_show_is_passed_over() {
    let sockets = sockets("ends");
    let _first = window(&sockets, 11, Does::Lingers);
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let said = shown(
        &sockets,
        &windows,
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(
        window_of(&said),
        "window:12",
        "a window that ended was taken to run on while its socket took a connection: {said}"
    );
}

#[test]
fn with_every_window_gone_a_show_is_refused() {
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    // Whichever goes first as it ends, its socket or its connection.
    for (case, ends) in [("every-gone", Does::Ends), ("every-lingers", Does::Lingers)] {
        let sockets = sockets(case);
        let first = window(&sockets, 11, ends);

        let said = shown(&sockets, &[on(11, "B3QV1X")], &asked, WAITS);

        assert_eq!(code_of(&said), "no-window", "{case}: {said}");
        assert!(
            first.try_recv().is_ok(),
            "{case}: the window was never asked the show it ended on"
        );
    }
}

#[test]
fn a_window_that_took_a_show_and_ended_is_told_with_how_its_end_was_read() {
    let anothers = AtomicUsize::new(0);
    // The third window's socket is its own as the show is passed to
    // it, and another process's by the time it is asked a hello.
    let its = |_: &UnixStream, process: u32| {
        process != 13 || anothers.fetch_add(1, Ordering::SeqCst) == 0
    };
    let sockets = sockets("ended-told");
    let _refuses = window(&sockets, 11, Does::Ends);
    let _lingers = window(&sockets, 12, Does::Lingers);
    let _anothers = window(&sockets, 13, Does::HangsUp);
    let _leaves = window(&sockets, 16, Does::Leaves);
    let _takes = window(&sockets, 15, took(15));
    // The fourth has no socket, so it took no show to end on.
    let windows = [11, 12, 13, 14, 16, 15].map(|process| on(process, "B3QV1X"));

    let (said, told) = ended_in(&sockets, &windows, &its);

    assert_eq!(window_of(&said), "window:15", "{said}");
    assert_eq!(
        told,
        [
            (11, Ended::Refused),
            (12, Ended::HungUp),
            (13, Ended::Anothers),
            (16, Ended::Refused)
        ],
        "each window that took the show and ended is told, and how, and no other"
    );
}

#[test]
fn a_window_that_takes_a_hello_and_hangs_up_on_it_has_ended() {
    let sockets = sockets("hello-read");
    let listener = UnixListener::bind(sockets.join("11")).expect("its socket is made");
    // Held until the case ends, so its socket takes each connection.
    let (_runs, until_it_ends) = mpsc::channel::<()>();
    // It reads the show and hangs up, then reads the hello and hangs
    // up: the hello was written whole, so only its answer's end says
    // the window is over.
    thread::spawn(move || {
        for asked in ["the show's", "the hello's"] {
            let (took, _) = listener.accept().expect("a connection is taken");
            let mut line = String::new();
            let read = BufReader::new(&took).read_line(&mut line);
            assert!(read.is_ok_and(|read| read > 0), "{asked} line is read");
        }
        let _ = until_it_ends.recv();
        drop(listener);
    });
    let _takes = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];

    let (said, told) = ended_in(&sockets, &windows, &|_, _| true);

    assert_eq!(window_of(&said), "window:12", "{said}");
    assert_eq!(
        told,
        [(11, Ended::HungUp)],
        "a hello read and hung up on is its window's end"
    );
}

#[test]
fn a_hello_that_cant_be_written_to_a_window_that_ended_is_its_end() {
    let sockets = sockets("hello-unwritten");
    let socket = sockets.join("11");
    let _lingers = window(&sockets, 11, Does::Lingers);
    let _takes = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    // Whose the first window's socket is gets asked between the
    // hello's connection and its line: by then the connection is made,
    // so what it listened with goes, and the line is written only once
    // nothing listens there.
    let asked_the_first = AtomicUsize::new(0);
    let its = |_: &UnixStream, process: u32| {
        if process == 11 && asked_the_first.fetch_add(1, Ordering::SeqCst) == 1 {
            let by = Instant::now() + PATIENCE;
            while UnixStream::connect(&socket).is_ok() {
                assert!(Instant::now() < by, "what it listened with never went");
                thread::yield_now();
            }
        }
        true
    };

    let (said, told) = ended_in(&sockets, &windows, &its);

    assert_eq!(window_of(&said), "window:12", "{said}");
    assert_eq!(
        told,
        [(11, Ended::HungUp)],
        "a hello that can't be written to a window that ended is its end"
    );
}

#[test]
fn a_window_that_took_the_show_and_hung_up_may_yet_show_it_so_no_other_is_tried() {
    let sockets = sockets("hangs-up");
    let _first = window(&sockets, 11, Does::HangsUp);
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, WAITS);

    // The one code under which a window may yet move.
    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        words_of(&said).contains("window:11 was passed the show of K7QF2M and hung up"),
        "{said}"
    );
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first runs on and may yet show the cell"
    );
}

#[test]
fn a_socket_that_is_another_process_s_once_its_window_hung_up_is_passed_over() {
    let sockets = sockets("hung-up-anothers");
    let first = window(&sockets, 11, Does::HangsUp);
    let _second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    // The first window's socket is its own as the show is passed to
    // it, and another process's by the time it is asked again.
    let asked_the_first = AtomicUsize::new(0);
    let its = |_: &UnixStream, process: u32| {
        process != 11 || asked_the_first.fetch_add(1, Ordering::SeqCst) == 0
    };
    let alone = Waiting::default();

    let (said, _) = passing(&sockets, &windows, &asked, WAITS, &alone, &its);

    assert_eq!(
        window_of(&said),
        "window:12",
        "a socket another process listens on was taken as the window that hung up: {said}"
    );
    assert!(
        first.try_recv().is_ok(),
        "the first window was never asked the show, so it hung up on none"
    );
    assert_eq!(
        asked_the_first.load(Ordering::SeqCst),
        2,
        "whose its socket is was asked as it was passed the show and once more"
    );
}

#[test]
fn a_window_that_hung_up_and_says_nothing_to_a_hello_is_taken_to_run_on() {
    let sockets = sockets("hung-up-silent");
    let listener = UnixListener::bind(sockets.join("11")).expect("its socket is made");
    // Held until the case ends, which is as long as the window runs.
    let (_runs, until_it_ends) = mpsc::channel::<()>();
    // It hangs up on the show it took, then takes the connection it is
    // asked a hello on and says nothing, as a window too busy to
    // answer would.
    thread::spawn(move || {
        let (took, _) = listener.accept().expect("the show's connection is taken");
        let mut line = String::new();
        let _ = BufReader::new(&took).read_line(&mut line);
        drop(took);
        let kept = listener.accept().expect("the hello's connection is taken");
        let _ = until_it_ends.recv();
        drop(kept);
    });
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, SITS_OUT);

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        words_of(&said).contains("and hung up with no answer"),
        "the show's wait ran out before the window hung up, so no hello was asked: {said}"
    );
    // A window that hangs up may have read none of what it was sent.
    assert!(
        words_of(&said).contains("was passed the show of")
            && !words_of(&said).contains("took the show"),
        "a window that hung up is said to have taken a show it may never have read: {said}"
    );
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first may run on and yet show the cell"
    );
}

/// How long a show is given where the case sits its wait out: the
/// window standing in has read the show and hung up well inside it,
/// however busy the host is, so the wait runs out on the hello.
const SITS_OUT: Duration = Duration::from_millis(1500);

/// A window standing in at the socket of process 11 in `sockets` that
/// takes a show, does `then` to its own socket and hangs up, and runs
/// on until what this answers is dropped.
fn hangs_up_once_it(
    sockets: &Path,
    then: impl FnOnce(&UnixListener) + Send + 'static,
) -> mpsc::Sender<()> {
    let listener = UnixListener::bind(sockets.join("11")).expect("its socket is made");
    let (runs, until_it_ends) = mpsc::channel::<()>();
    thread::spawn(move || {
        let (took, _) = listener.accept().expect("the show's connection is taken");
        let mut line = String::new();
        let _ = BufReader::new(&took).read_line(&mut line);
        then(&listener);
        drop(took);
        let _ = until_it_ends.recv();
        drop(listener);
    });
    runs
}

#[test]
fn a_window_that_hung_up_and_takes_no_connection_for_a_hello_is_taken_to_run_on() {
    let sockets = sockets("hung-up-full");
    let socket = sockets.join("11");
    // Its queue is cut to one connection, which it makes itself and
    // never takes, so a hello's is waited on until the show's wait is
    // out.
    let (fills, filled) = mpsc::channel();
    let _runs = hangs_up_once_it(&sockets, move |listener| {
        // SAFETY: listen takes a socket that is open, which the
        // listener holds, and a count; it keeps neither.
        let shrunk = unsafe { libc::listen(listener.as_raw_fd(), 0) };
        let filling = UnixStream::connect(&socket);
        let _ = fills.send((shrunk, filling));
    });
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let unasked = std::cell::RefCell::new(Vec::new());
    let reads = Reads {
        its: &|_, _| true,
        over: &|_, _| {},
        unasked: &|process, why: &io::Error| unasked.borrow_mut().push((process, why.kind())),
    };
    let alone = Waiting::default();

    let (said, of) = super::super::passing(&sockets, &windows, &asked, SITS_OUT, &alone, &reads);

    let (shrunk, filling) = filled.recv().expect("the window took the show");
    assert_eq!(shrunk, 0, "its queue is cut to one connection");
    assert!(filling.is_ok(), "the one place in its queue is taken");
    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert!(
        words_of(&said).contains("and hung up with no answer"),
        "the show's wait ran out before the window hung up, so no hello was asked: {said}"
    );
    assert_eq!(
        unasked.into_inner(),
        Vec::new(),
        "a hello waited on until the show's wait ran out was said as one that couldn't be \
         asked, which is a warning for each window that is only busy"
    );
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first may run on and yet show the cell"
    );
}

#[test]
fn a_hello_that_couldnt_be_asked_is_no_word_that_its_window_ended() {
    let sockets = sockets("hello-unasked");
    let socket = sockets.join("11");
    // Its socket is shut to whoever connects next, which says nothing
    // of whether the window runs: it does.
    let (shuts, shut) = mpsc::channel();
    let shut_socket = socket.clone();
    let _runs = hangs_up_once_it(&sockets, move |_| {
        let to_all = std::fs::Permissions::from_mode(0o000);
        let _ = shuts.send(std::fs::set_permissions(&shut_socket, to_all));
    });
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let unasked = std::cell::RefCell::new(Vec::new());
    let reads = Reads {
        its: &|_, _| true,
        over: &|_, _| {},
        unasked: &|process, why: &io::Error| unasked.borrow_mut().push((process, why.kind())),
    };
    let alone = Waiting::default();

    // The refusal is the kernel's at once, so the whole wait is left
    // when it comes: no wait run out stands in for it.
    let (said, of) = super::super::passing(&sockets, &windows, &asked, WAITS, &alone, &reads);

    let shut = shut.recv().expect("the window took the show");
    assert!(shut.is_ok(), "its socket is shut: {shut:?}");
    let kept_out = UnixStream::connect(&socket).map_err(|why| why.kind());
    assert_eq!(
        kept_out.err(),
        Some(ErrorKind::PermissionDenied),
        "this case's account is kept out by no mode, so its hello was asked: run as another"
    );
    assert_eq!(
        code_of(&said),
        "too-slow",
        "a hello the daemon couldn't ask was taken as the window's end: {said}"
    );
    assert!(
        words_of(&said).contains("and hung up with no answer"),
        "the window hung up on the show it took, and was read otherwise: {said}"
    );
    assert_eq!(
        unasked.into_inner(),
        [(11, ErrorKind::PermissionDenied)],
        "a hello that couldn't be asked is told, with the window and why"
    );
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first runs on and may yet show the cell"
    );
}
