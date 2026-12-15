//! A window that hangs up on a show it took: one that runs on may yet
//! show the cell, so no other is tried, and one that ended is passed
//! over, though its socket took a connection for a moment more. Which
//! it is, a hello says: answered or met with silence it runs on, and
//! hung up on it has ended.

use std::sync::atomic::AtomicUsize;

use super::*;

#[test]
fn a_window_that_ended_as_it_took_the_show_is_passed_over() {
    let sockets = sockets("ends");
    let _first = window(&sockets, 11, Does::Ends);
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
    let sockets = sockets("every-gone");
    let _first = window(&sockets, 11, Does::Ends);

    let said = shown(
        &sockets,
        &[on(11, "B3QV1X")],
        &json!({"ask": "show", "address": "K7QF2M"}),
        WAITS,
    );

    assert_eq!(code_of(&said), "no-window", "{said}");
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
        words_of(&said).contains("window:11 took the show of K7QF2M and hung up"),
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
    let _first = window(&sockets, 11, Does::HangsUp);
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
}

#[test]
fn a_window_that_hung_up_and_says_nothing_to_a_hello_is_taken_to_run_on() {
    let sockets = sockets("hung-up-silent");
    let listener = UnixListener::bind(sockets.join("11")).expect("its socket is made");
    // It hangs up on the show it took, then takes the connection it is
    // asked a hello on and says nothing, as a window too busy to
    // answer would.
    thread::spawn(move || {
        let (took, _) = listener.accept().expect("the show's connection is taken");
        let mut line = String::new();
        let _ = BufReader::new(&took).read_line(&mut line);
        drop(took);
        let kept = listener.accept().expect("the hello's connection is taken");
        thread::park();
        drop(kept);
    });
    let second = window(&sockets, 12, took(12));
    let windows = [on(11, "B3QV1X"), on(12, "R8ZT4C")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});

    let (said, of) = asked_of(&sockets, &windows, &asked, Duration::from_millis(300));

    assert_eq!(code_of(&said), "too-slow", "{said}");
    assert_eq!(of, Some(11), "the window asked is the one that took it");
    assert!(
        second.try_recv().is_err(),
        "another window was asked, though the first may run on and yet show the cell"
    );
}
