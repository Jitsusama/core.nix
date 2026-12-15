//! How many shows are passed on at once: one past as many is refused
//! with no window asked, a show lets its place go however it ends,
//! and one no window is tried for holds none.

use super::*;

/// Every place among the shows passed on at once, taken of `waiting`.
fn every_place(waiting: &Waiting) -> Vec<Place<'_>> {
    let place = |_| waiting.place().expect("a place is there to take");
    (0..AT_ONCE).map(place).collect()
}

#[test]
fn a_show_past_as_many_as_are_passed_on_at_once_is_refused_and_no_window_asked() {
    let sockets = sockets("past-at-once");
    let open = window(&sockets, 11, took(11));
    let windows = [on(11, "B3QV1X")];
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let waiting = Waiting::default();
    let mut held = every_place(&waiting);

    let (said, of) = passing(&sockets, &windows, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(code_of(&said), "busy", "{said}");
    let words = words_of(&said);
    assert!(
        words.contains("K7QF2M") && words.ends_with("ask again in a moment"),
        "its refusal names the cell and the way to take: {words}"
    );
    assert_eq!(
        of, None,
        "no window was asked, and one is said to have been"
    );
    assert!(
        open.try_recv().is_err(),
        "a window was asked a show past as many as are passed on at once"
    );

    // A place is asked for before any window is tried, so one whose
    // only window listed has gone is told the same, and not that none
    // is open.
    let gone = [on(12, "B3QV1X")];
    let (said, _) = passing(&sockets, &gone, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(
        code_of(&said),
        "busy",
        "a show past as many was tried on a window before it was refused: {said}"
    );

    // One of those passed on is answered, and its place is let go.
    held.pop();
    let (said, _) = passing(&sockets, &gone, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(
        code_of(&said),
        "no-window",
        "with a place to hold, a show whose only window has gone is told so: {said}"
    );
    let (said, _) = passing(&sockets, &windows, &asked, WAITS, &waiting, &|_, _| true);

    assert_eq!(
        window_of(&said),
        "window:11",
        "a place let go took no show: {said}"
    );
}

#[test]
fn a_show_answered_lets_its_place_go() {
    let sockets = sockets("lets-its-place-go");
    let _open = window(&sockets, 11, took(11));
    let _let_go = window(&sockets, 12, Does::Says(let_go()));
    let _silent = window(&sockets, 13, Does::SaysNothing);
    let asked = json!({"ask": "show", "address": "K7QF2M"});
    let waiting = Waiting::default();
    // However a show ends: taken, let go by every window, waited out.
    let ends = [
        (vec![on(11, "B3QV1X")], WAITS),
        (vec![on(12, "B3QV1X")], WAITS),
        (vec![on(13, "B3QV1X")], Duration::from_millis(20)),
    ];

    for (windows, waits) in &ends {
        for _ in 0..AT_ONCE {
            let _ = passing(&sockets, windows, &asked, *waits, &waiting, &|_, _| true);
        }
    }

    assert_eq!(
        every_place(&waiting).len(),
        AT_ONCE,
        "a show that ended kept its place"
    );
}

#[test]
fn a_show_no_window_is_tried_for_holds_no_place() {
    let sockets = sockets("holds-no-place");
    let waiting = Waiting::default();
    let _held = every_place(&waiting);
    let none_open = json!({"ask": "show", "address": "K7QF2M"});
    let none_named = json!({"ask": "show", "address": "K7QF2M", "window": "window:12"});
    let no_address = json!({"ask": "show"});

    for (asked, windows, code) in [
        (&none_open, vec![], "no-window"),
        (&none_named, vec![on(11, "B3QV1X")], "no-window"),
        (&no_address, vec![on(11, "B3QV1X")], "bad-address"),
    ] {
        let (said, _) = passing(&sockets, &windows, asked, WAITS, &waiting, &|_, _| true);

        assert_eq!(
            code_of(&said),
            code,
            "what is refused before a window is tried is refused so however many are \
             passed on: {said}"
        );
    }
}
