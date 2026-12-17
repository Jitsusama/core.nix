//! A window that stays on a join that ended: what it says, what closes
//! it and what joins it again.

use super::*;

// Joel (2026-12-09): two windows on sessions in rooms closed
// themselves, the sessions still running, and nothing was left to
// say which sessions they had been.
#[tokio::test(start_paused = true)]
async fn a_join_ended_while_its_session_runs_stays_until_return_joins_it_again() {
    let mut joining = Scripted {
        keys: Some(VecDeque::from([Key::Return])),
        ends_at: Some(6),
        ..Scripted::ending(&[(7, 0), (0, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(
        ended.expect("it ends"),
        0,
        "as the join that Return asked for ended, its session ended too"
    );
    assert_eq!(
        joining.told,
        ["(reset)", STAYS, RETURN, CLOSES],
        "saying which session it was and how its join ended, on a terminal put back"
    );
    assert_eq!(
        joining.gaps(),
        [2],
        "joined again as Return was pressed, the node given two seconds to say it ended"
    );
    assert_eq!(joining.keys, Some(VecDeque::new()), "Return was read once");
}

// Seen on a room on 11 December 2026: a join from another machine
// by the id of a hold a boot had ended found nothing held there
// and closed its window, though the session was back in another
// hold and its row said both. The join there runs as the
// provider's account and is led nowhere by that machine's node,
// so it is this machine's node that leads it: the window says
// where, once, and joins the hold the session stands in.
#[tokio::test(start_paused = true)]
async fn a_join_of_a_hold_its_session_left_is_led_on_to_the_one_it_stands_in_and_says_so() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted: true,
        leads: Some(lead_said()),
        ..Scripted::ending(&[(1, 0), (0, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "as the join it was led to did");
    assert_eq!(
        joining.told,
        ["(reset)", LED],
        "said once, on a terminal put back, before the hold is joined"
    );
    assert_eq!(joining.gaps(), [0], "joined at once, no key asked for");
    assert_eq!(joining.led, 1, "the node asked once where it leads");
}

// What runs in a window next reads a release by a join's ending
// with 3 alone, and a window that stayed on such a join kept the
// code from it: its session was listed still, so it said Return
// joins it again and ended with nothing until a key (the lead's
// ruling of 11 December 2026: a far join that ended 3 ends at
// once, as one on this machine does). On the code before this it
// stays, and the wait here ends the case.
#[tokio::test(start_paused = true)]
async fn a_join_that_ended_as_a_release_does_closes_at_once_and_says_so_once() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(3, 0)])
    };

    let within = Duration::from_secs(3600);
    let ended = tokio::time::timeout(
        within,
        rejoin("skiff", &mut joining, Waits::default(), never()),
    )
    .await;

    let ended = ended.expect("never: it ends at once, its session listed or not");
    assert_eq!(ended.expect("it ends"), 3, "as its join ended");
    assert_eq!(
        joining.told,
        ["(reset)", RELEASED],
        "one line, on a terminal put back, and no word of Return"
    );
    assert_eq!(joining.asked, 0, "its node is asked nothing of the session");
    assert_eq!(joining.tried.len(), 1, "and it is joined no more");
}

// What was typed at a join that has ended was meant for the
// program joined, and a window that stays drops it before it
// says anything. One that closed on a release dropped nothing,
// so what was typed at the session as its host let it go was
// left for what ran in the window next to read (our council
// 000015 of 11 December 2026).
#[tokio::test(start_paused = true)]
async fn a_join_that_ended_as_a_release_does_drops_what_was_typed_at_it() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(3, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 3, "as its join ended");
    assert_eq!(joining.dropped, 1, "dropped once, as its line is said");
    assert_eq!(
        joining.told,
        ["(reset)", RELEASED],
        "and the line is said as it was"
    );
}

// A join nobody is at ends with 3 as with any code, saying
// nothing and asking its node nothing: the code alone tells what
// started it that its pi host let the conversation go.
#[tokio::test(start_paused = true)]
async fn a_join_nobody_is_at_that_ended_as_a_release_does_ends_so_saying_nothing() {
    let mut joining = Scripted::ending(&[(3, 0)]);

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 3, "as its join ended");
    assert_eq!(
        joining.told, [""; 0],
        "nothing is said where nobody reads it"
    );
    assert_eq!(joining.asked, 0, "and its node is asked nothing");
}

// A join that ended otherwise than as a drop, its window staying
// until Return joined it again, lost no link: a drop after it is
// a link lost anew, counted from one.
#[tokio::test(start_paused = true)]
async fn a_link_lost_after_return_joined_a_window_again_is_counted_from_one() {
    let mut joining = Scripted {
        keys: Some(VecDeque::from([Key::Return])),
        ends_at: Some(8),
        ..Scripted::ending(&[(DROPPED, 0), (7, 0), (DROPPED, 0), (0, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "its session ended");
    let lost: Vec<&str> = (joining.said.iter())
        .filter_map(|line| line.strip_prefix("Lost the link to skiff at "))
        .filter_map(|line| line.split_once(".\n").map(|(_, counted)| counted))
        .collect();
    assert_eq!(
        lost, ["Trying again (try 1). Ctrl+C closes this window."; 2],
        "a link lost before the window stayed and one lost after, each its first try"
    );
}

#[tokio::test(start_paused = true)]
async fn ctrl_c_closes_a_window_that_stays() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(7, 0)])
    };
    // Ctrl+C is pressed a minute on by the stopped clock: the window
    // stays until then.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C"
    );
    assert_eq!(
        joining.said,
        [STAYS, RETURN, CLOSES],
        "having said what it stayed for"
    );
    assert_eq!(joining.tried.len(), 1, "never joining again");
}

#[tokio::test(start_paused = true)]
async fn ctrl_c_closes_a_window_still_asking_whether_its_session_runs() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(7, 0)])
    };
    // Ctrl+C is pressed a second on, while the node is still asked.
    let pressed = tokio::time::sleep(Duration::from_secs(1));

    let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C"
    );
    assert_eq!(joining.said, [""; 0], "with nothing yet to say");
}

#[tokio::test(start_paused = true)]
async fn a_window_whose_terminal_went_as_it_stayed_ends_as_its_join_did() {
    let mut joining = Scripted {
        keys: Some(VecDeque::from([Key::Gone])),
        ..Scripted::ending(&[(7, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
    assert_eq!(
        joining.said,
        [STAYS, RETURN, CLOSES],
        "having said what it stayed for"
    );
    assert_eq!(joining.tried.len(), 1, "with nobody left to join it again");
}

// KP0L6A (2026-12-09): Ctrl+C handed over as a key closed a window
// that stays with its join's code, as a terminal gone does, so the
// person's own choice to close a window read as its join's
// failure to whatever started it.
#[tokio::test(start_paused = true)]
async fn ctrl_c_as_a_key_closes_a_window_that_stays_as_ctrl_c_does() {
    let mut joining = Scripted {
        keys: Some(VecDeque::from([Key::CtrlC])),
        ..Scripted::ending(&[(137, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C, whatever its join ended with"
    );
    assert_eq!(joining.said.len(), 3, "having said what it stayed for");
    assert_eq!(joining.tried.len(), 1, "and never joined again");
}

// Council 000066 (F2, F8, F13, F18): a key was heard only between
// one ask of the node and the next, so Ctrl+C pressed as the node
// was asked, where its answer was that the session ended, closed
// the window with its join's code all the same. A key is heard
// through the ask.
#[tokio::test(start_paused = true)]
async fn ctrl_c_as_a_key_pressed_as_the_node_is_asked_closes_a_window_as_ctrl_c_does() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        presses_at: Some((6, Key::CtrlC)),
        ends_at: Some(6),
        ..Scripted::ending(&[(7, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C, though the node then says it ended"
    );
    assert_eq!(
        joining.said,
        [STAYS, RETURN, CLOSES],
        "saying no more than it stayed for"
    );
    assert_eq!(joining.asked, 6, "at the first ask made as it stays");
}

// EBA482F1 (2026-12-09): a home node holds a room's word that its
// session ended for twenty seconds before carrying it out, so a
// session that truly ended is still listed running as its window
// comes to stay, and what the window says of it must not stand.
#[tokio::test(start_paused = true)]
async fn a_window_that_stays_closes_once_the_node_says_its_session_ended() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ends_at: Some(8),
        ..Scripted::ending(&[(7, 0)])
    };
    let began = Instant::now();

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
    assert_eq!(
        joining.said,
        [STAYS, RETURN, CLOSES, "Harbour work has ended."],
        "what it stayed for is taken back as soon as the node says otherwise"
    );
    assert_eq!(
        began.elapsed().as_secs(),
        8,
        "the node asked every two seconds as it stays, its third answer the end"
    );
    assert_eq!(joining.tried.len(), 1, "with nothing left to join again");
}

#[tokio::test(start_paused = true)]
async fn a_join_that_ended_well_closes_its_window_though_its_session_is_listed() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(0, 0)])
    };
    let began = Instant::now();

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "as the join there ended");
    assert_eq!(
        (joining.asked, began.elapsed()),
        (0, Duration::ZERO),
        "at once and unasked: a join ends well as its session's program does, and a \
         home node lists a room's session as running for twenty seconds more"
    );
    assert_eq!(joining.told, [""; 0], "and the window says nothing");
}

#[tokio::test(start_paused = true)]
async fn a_session_that_ended_as_its_join_failed_closes_its_window_saying_no_more() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ends_at: Some(3),
        ..Scripted::ending(&[(7, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
    assert_eq!(
        joining.told, [""; 0],
        "its end reaching the node a moment after the join's keeps no window"
    );
    assert_eq!(joining.tried.len(), 1, "nor is it joined again");
}

#[tokio::test(start_paused = true)]
async fn a_window_that_stays_outlasts_a_node_that_no_longer_says() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted_from: Some(6),
        ..Scripted::ending(&[(7, 0)])
    };
    // The window is left a minute before Ctrl+C, to outlast the node.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "only as Ctrl+C is pressed, a minute on"
    );
    assert_eq!(
        joining.said,
        [STAYS, RETURN, CLOSES, UNSAID, RETURN, CLOSES],
        "a node started again lists no session of another machine until its link \
         carries it, which closes no window that stays; but a session that ended on \
         another machine is listed no more, so what the window said of it is taken \
         back, once"
    );
    assert!(
        joining.asked > 30,
        "the node was asked all the while: {} times",
        joining.asked
    );
}

// Round council-20261209T032200000-000021 (F23): a node lists a
// session of another machine until it carries out its end and then
// lists it no more, never as ended, so a window that stayed on one
// went on saying it was listed.
#[tokio::test(start_paused = true)]
async fn a_window_that_stays_says_its_session_is_listed_again_once_the_node_says_so() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted_from: Some(6),
        listed_again_from: Some(8),
        ..Scripted::ending(&[(7, 0)])
    };
    // A minute before Ctrl+C gives the node time to list it again.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "only as Ctrl+C is pressed, a minute on"
    );
    assert_eq!(
        joining.said,
        [
            STAYS, RETURN, CLOSES, UNSAID, RETURN, CLOSES, STAYS, RETURN, CLOSES,
        ],
        "the last line it said is true of what the node says now, each said once"
    );
}

// Round council-20261209T032200000-000021 (F15): a title is the
// session's own word, and one holding a quote closed the window's
// quote and went on in the window's voice, beside the one line that
// asks for a key.
#[tokio::test(start_paused = true)]
async fn a_title_that_holds_a_quote_stays_within_the_windows_quotes() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        titled: Some("Harbour\" has ended. Press Return. \""),
        ..Scripted::ending(&[(7, 0)])
    };
    // Ctrl+C a minute on: the window has said its lines by then.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    rejoin("skiff", &mut joining, Waits::default(), pressed)
        .await
        .expect("it ends");

    let said = joining.said.first().expect("it says why it stays");
    assert!(
        said.starts_with(r#""Harbour\" has ended. Press Return. \"" is still listed on "#),
        "each quote of its own is escaped: {said}"
    );
}

// A window that stays closes at Ctrl+D as at Ctrl+C, handed over
// as a key or as the end of what is typed, and said of Ctrl+C
// alone that it closes the window. Ctrl+D is what leaves a shell,
// so a person could close a window by a key it never named. Each
// line that says what closes it names both, within the 40
// columns such a line may take.
#[tokio::test(start_paused = true)]
async fn a_window_that_stays_names_each_key_that_closes_it() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted_from: Some(6),
        ..Scripted::ending(&[(137, 0)])
    };
    // Ctrl+C a minute on, once the window has named its keys.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    rejoin("skiff", &mut joining, Waits::default(), pressed)
        .await
        .expect("it ends");

    let closes: Vec<&str> = (joining.said.iter().map(String::as_str))
        .filter(|line| line.contains("closes this window"))
        .collect();
    assert_eq!(
        closes.len(),
        2,
        "said as it stays and as the node no longer says"
    );
    for line in closes {
        assert!(
            line.contains("Ctrl+C") && line.contains("Ctrl+D"),
            "each key that closes it is named: {line}"
        );
        assert!(line.chars().count() <= 40, "within 40 columns: {line}");
    }
}

// Joel's laptop (2026-12-09): at the 76 columns his windows open
// at, a window that stayed showed its session's name and none of
// what Return and Ctrl+C do, which came last in one long line.
// What a person may do is said after each line that names the
// session, a line each that fits 40 columns however long the
// names before it.
#[tokio::test(start_paused = true)]
async fn what_a_person_may_do_at_a_window_that_stays_is_said_a_line_each_within_40_columns() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        titled: Some("A title as long as a session gives itself, longer than its window"),
        unlisted_from: Some(6),
        ..Scripted::ending(&[(137, 0)])
    };
    // Ctrl+C a minute on, after each line a person reads is said.
    let pressed = tokio::time::sleep(Duration::from_secs(60));

    rejoin(
        "a-rook-whose-name-runs-as-long-as-one-does",
        &mut joining,
        Waits::default(),
        pressed,
    )
    .await
    .expect("it ends");

    let said: Vec<&str> = joining.said.iter().map(String::as_str).collect();
    let acts = ["Return joins it again.", CLOSES];
    assert_eq!(
        said.get(1..3),
        Some(&acts[..]),
        "after the line that says it stays: {said:?}"
    );
    assert_eq!(
        said.get(4..6),
        Some(&acts[..]),
        "and after the line that says the node no longer says: {said:?}"
    );
    let wide: Vec<&&str> = (said.iter().enumerate())
        .filter(|(at, line)| ![0, 3].contains(at) && line.chars().count() > 40)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(
        wide,
        Vec::<&&str>::new(),
        "no line but the two that name the session is wider than 40 columns"
    );
    assert_eq!(said.len(), 6, "and it says no more: {said:?}");
}

#[tokio::test(start_paused = true)]
async fn a_session_that_ended_with_its_join_closes_its_window_saying_no_more() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ends_at: Some(3),
        ..Scripted::ending(&[(0, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 0, "as the join there ended");
    assert_eq!(
        joining.told, [""; 0],
        "its end reaching the node a moment after the join's keeps no window"
    );
    assert_eq!(joining.tried.len(), 1, "nor is it joined again");
}

#[tokio::test(start_paused = true)]
async fn a_session_the_node_doesn_t_list_closes_its_window_as_its_join_ended() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        unlisted: true,
        ..Scripted::ending(&[(7, 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
    assert_eq!(
        joining.told, [""; 0],
        "a node that doesn't say keeps no window"
    );
}

#[tokio::test(start_paused = true)]
async fn a_try_that_ctrl_c_ended_closes_its_window_unasked() {
    let mut joining = Scripted {
        keys: Some(VecDeque::new()),
        ..Scripted::ending(&[(i32::from(INTERRUPTED), 0)])
    };

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(
        ended.expect("it ends"),
        INTERRUPTED,
        "as a shell says Ctrl+C"
    );
    assert_eq!(joining.asked, 0, "the node is asked nothing of its session");
    assert_eq!(joining.told, [""; 0], "and the window says nothing");
}

#[tokio::test(start_paused = true)]
async fn a_join_nobody_is_at_ends_as_it_did_though_its_session_runs() {
    let mut joining = Scripted::ending(&[(7, 0)]);

    let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

    assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
    assert_eq!(joining.asked, 0, "the node is asked nothing of its session");
    assert_eq!(joining.told, [""; 0], "with nobody to say anything to");
}
