//! How often a show refused for who asked it is journalled: what
//! is refused can ask without end, a pi session's command above
//! all, and each ask was a line.

use std::os::unix::net::UnixStream;
use std::time::Instant;

use super::super::pace::Pace;
use super::super::show;
use super::bounds::full_saying;
use super::whose::{a_session_s, show as gate, started_by_a_session_s, unnamed, unread, window};
use super::*;
use crate::journal::tests::{gone, listening, next};

#[test]
fn a_session_s_shows_asked_without_end_are_journalled_once_and_each_still_refused() {
    let (heard, journal, folder) = listening("pa");
    let state = State::of("pa");
    let (_served, asks) = window(&state, a_session_s, journal);
    let mut caller = caller(&state);
    for ask in 0..20 {
        let said = caller.ask(&gate());
        let (code, _) = refusal(&said);
        assert_eq!(code, "not-the-persons", "ask {ask} was answered {said}");
    }
    let first = next(&heard).unwrap_or_default();
    let said = " to show GATE01: refused, it carries PI_BASH_CALL\n";
    assert!(
        first.contains(said),
        "the first was journalled as {first:?}"
    );
    assert_eq!(next(&heard), None, "a second was journalled in its minute");
    let told = asks.try_iter().count();
    assert_eq!(told, 0, "the window was told of a session's show");
    gone(&folder);
}

#[test]
fn the_refusal_journalled_a_minute_on_says_how_many_went_unsaid_since() {
    let (heard, journal, folder) = listening("pb");
    let (near, _far) = UnixStream::pair().expect("two ends of a socket");
    let pace = Pace::default();
    let began = Instant::now();
    let refuse = |whose: whose::Whose, seconds: u64| {
        let by = whose(&near);
        let why = by.refused.as_ref().expect("an asker that is refused");
        let now = began + Duration::from_secs(seconds);
        show::refused(&journal, &pace, &gate(), &by, why, now)
    };
    let _ = refuse(a_session_s, 0);
    let first = next(&heard).unwrap_or_default();
    let said = "GATE01: refused, it carries PI_BASH_CALL\n";
    assert!(
        first.contains(said),
        "the first was journalled as {first:?}"
    );
    for second in 1..=7 {
        let answer = refuse(a_session_s, second);
        let code = &answer["error"]["code"];
        assert_eq!(*code, "not-the-persons", "one unsaid was answered {answer}");
    }
    assert_eq!(next(&heard), None, "one was journalled within the minute");
    // Another kind of refusal is held back by none of those.
    let _ = refuse(unread, 8);
    let other = next(&heard).unwrap_or_default();
    let said = "GATE01: refused, it ended or can't be read\n";
    assert!(
        other.contains(said),
        "another kind was journalled as {other:?}"
    );
    // Nor is what a session's command started, which is refused
    // for the same name and is another kind all the same.
    let _ = refuse(started_by_a_session_s, 9);
    let started = next(&heard).unwrap_or_default();
    let said = "GATE01: refused, process 900, which started it, carries PI_BASH_CALL\n";
    assert!(
        started.contains(said),
        "what one started was journalled as {started:?}"
    );
    // Nor is one the kernel names no process for, by one that
    // ended: each of the four reasons is a kind of its own.
    let _ = refuse(unnamed, 10);
    let nameless = next(&heard).unwrap_or_default();
    let said = "GATE01: refused, the kernel names no process that asked\n";
    assert!(
        nameless.contains(said),
        "one no process was named for was journalled as {nameless:?}"
    );
    let _ = refuse(a_session_s, 60);
    let next_said = next(&heard).unwrap_or_default();
    let said = "GATE01: refused, it carries PI_BASH_CALL; \
        7 more like it went unsaid since the last\n";
    assert!(next_said.contains(said), "a minute on: {next_said:?}");
    gone(&folder);
}

#[test]
fn a_show_a_full_window_refuses_is_journalled_with_who_asked_and_once_in_its_minute() {
    let (heard, journal, folder) = listening("pc");
    let state = State::of("pc");
    let (_served, kept, mut caller, _held) = full_saying(&state, whose::his, journal);
    for id in [90, 91] {
        let said = caller.ask(&json!({"id": id, "ask": "show", "address": "GATE01"}));
        let (code, _) = refusal(&said);
        assert_eq!(code, "busy", "show {id} of a full window: {said}");
    }
    let first = next(&heard).unwrap_or_default();
    let said = " to show GATE01: refused, this window holds eight shows unanswered already\n";
    assert!(
        first.contains(said),
        "the first was journalled as {first:?}"
    );
    // Which process asked is named only where the kernel names
    // one, which a Mac's doesn't: the field is empty there.
    let own = cfg!(target_os = "linux").then(std::process::id);
    let own = own.map_or_else(String::new, |own| own.to_string());
    let asker = format!("\nPORTAL_ASKED_BY={own}\n");
    assert!(first.contains(&asker), "who asked it: {first:?}");
    let came = first.contains("\nPORTAL_ASKED_CAME=refused\n");
    assert!(came, "what came of it: {first:?}");
    assert_eq!(next(&heard), None, "a second was journalled in its minute");
    let told = kept.try_iter().count();
    assert_eq!(told, 0, "the window was told of a show it had no room for");
    gone(&folder);
}

#[test]
fn a_full_window_s_line_is_paced_by_itself_and_its_next_says_how_many_went_unsaid() {
    let (heard, journal, folder) = listening("pd");
    let (near, _far) = UnixStream::pair().expect("two ends of a socket");
    let pace = Pace::default();
    let began = Instant::now();
    let after = |seconds: u64| began + Duration::from_secs(seconds);
    // A session's show, said this very second, holds back no line
    // of a full window's: his own press turned away is said still.
    let by = a_session_s(&near);
    let why = by.refused.as_ref().expect("an asker that is refused");
    let _ = show::refused(&journal, &pace, &gate(), &by, why, after(0));
    let session = next(&heard).unwrap_or_default();
    assert!(
        session.contains("refused, it carries PI_BASH_CALL\n"),
        "a session's show was journalled as {session:?}"
    );
    for second in 0..4 {
        show::turned_away(&journal, &pace, "GATE01", None, after(second));
    }
    let first = next(&heard).unwrap_or_default();
    let said = " to show GATE01: refused, this window holds eight shows unanswered already\n";
    assert!(
        first.contains(said),
        "the first was journalled as {first:?}"
    );
    assert_eq!(next(&heard), None, "a second was journalled in its minute");
    show::turned_away(&journal, &pace, "GATE01", None, after(60));
    let later = next(&heard).unwrap_or_default();
    let said = "unanswered already; 3 more like it went unsaid since the last\n";
    assert!(later.contains(said), "a minute on: {later:?}");
    gone(&folder);
}

#[test]
fn a_window_that_ends_with_lines_unsaid_says_how_many_and_one_with_none_says_nothing() {
    // One asked once has said all it had to: it ends in silence.
    let (heard, journal, folder) = listening("pe-a");
    let state = State::of("pe-a");
    let (served, _asks) = window(&state, a_session_s, journal);
    let _ = caller(&state).ask(&gate());
    let first = next(&heard).unwrap_or_default();
    let said = "refused, it carries PI_BASH_CALL\n";
    assert!(first.contains(said), "the first was journalled: {first:?}");
    drop(served);
    assert_eq!(next(&heard), None, "a window with none unsaid said more");
    gone(&folder);
    // One asked four times held three lines back, and the count of
    // them is said only by a next line that an ended window never
    // says: it says the count as it ends.
    let (heard, journal, folder) = listening("pe-b");
    let state = State::of("pe-b");
    let (served, _asks) = window(&state, a_session_s, journal);
    let mut caller = caller(&state);
    for _ in 0..4 {
        let _ = caller.ask(&gate());
    }
    let first = next(&heard).unwrap_or_default();
    assert!(first.contains(said), "the first was journalled: {first:?}");
    drop(served);
    let last = next(&heard).unwrap_or_default();
    let said = "MESSAGE=this window ended with 3 lines unsaid, of shows it refused or \
        callers it hung up on, each inside a minute of one like it that it said\n";
    assert!(last.starts_with(said), "as it ended it said {last:?}");
    let count = last.contains("\nPORTAL_ASKED_UNSAID=3\n");
    assert!(count, "how many it left unsaid: {last:?}");
    assert_eq!(next(&heard), None, "it said so more than once");
    gone(&folder);
}
