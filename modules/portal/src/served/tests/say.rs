//! A line asked for at the window's own socket: whose it may be,
//! what its words may be, how many a window takes and what its
//! caller is told where the window says nothing of it. The window
//! is told a line only where it is his own program's, its words
//! are a row's and the window has taken fewer than six in the
//! minute; everything else is refused by a code of its own, and
//! the journal never holds the words of one that was refused.

use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use super::super::pace::Pace;
use super::super::say::{self, Turned};
use super::super::show::{self, MOST};
use super::bounds::{SHORT, SOON};
use super::*;
use crate::door::{Came, Code, Line, Refusal};
use crate::journal::tests::{gone, listening, next};

/// A line of `words` asked for under `id`.
fn line(id: usize, words: &str) -> Value {
    json!({"id": id, "ask": "say", "words": words})
}

/// The code and the words `said`, a line's answer, refuses by.
fn refused(said: &Value) -> (&str, &str) {
    assert_eq!(said["said"], Value::Null, "it was said: {said}");
    let of = |part: &str| said["error"][part].as_str().unwrap_or_default();
    (of("code"), of("message"))
}

/// A window served under `state`, who asked read by `whose`, that
/// journals to `journal` and is given `patience` to answer: each
/// line it is told is `does`'s to answer, and each show is shown.
fn window(
    state: &State,
    whose: whose::Whose,
    journal: Journal,
    patience: Duration,
    does: impl Fn(Line) + Send + Sync + 'static,
) -> Served {
    let tell = move |asked| match asked {
        Outside::Say(line) => does(line),
        Outside::Show(asked) => drop(asked.answer.send(Ok(Came::Shown))),
    };
    let served = Served::journalled(Some(&state.0), None, journal);
    served.taking_by(tell, whose, patience)
}

/// A window as [`window`] gives one, his own programs asking, that
/// says every line it is told and gives each with who asked it.
fn saying(state: &State, journal: Journal) -> (Served, Receiver<(String, Option<u32>)>) {
    let (hear, heard) = mpsc::channel();
    let does = move |line: Line| {
        let _ = hear.send((line.words, line.by));
        let _ = line.answer.send(Ok(()));
    };
    let served = window(state, whose::his, journal, door::PATIENCE, does);
    (served, heard)
}

#[test]
fn his_own_line_is_said_whole_and_the_window_told_who_asked_it() {
    let state = State::of("sy-a");
    let (_served, heard) = saying(&state, Journal::default());
    let mut caller = caller(&state);
    let words = "Reopen brought no cell: its pi ended at once \u{b7} try `pi -r`";
    let said = caller.ask(&line(1, words));
    assert_eq!(said["error"], Value::Null, "it was refused: {said}");
    assert_eq!(said["said"]["window"], key(), "which window: {said}");
    let (told, by) = heard.recv_timeout(SOON).expect("the window is told");
    assert_eq!(told, words, "the words the window was told");
    // The process the kernel names, which a Mac's doesn't.
    let own = cfg!(target_os = "linux").then(std::process::id);
    assert_eq!(by, own, "who the window was told asked");
}

#[test]
fn words_a_row_can_t_take_are_refused_whole_and_the_window_told_nothing_of_them() {
    let state = State::of("sy-b");
    let (_served, heard) = saying(&state, Journal::default());
    let mut caller = caller(&state);
    let long = "a".repeat(81);
    let each = [
        json!({"id": 1, "ask": "say"}),
        json!({"id": 2, "ask": "say", "words": 7}),
        line(3, ""),
        line(4, &long),
        line(5, " begun with a space"),
        line(6, "a\u{1b}[2Jb"),
        line(7, "a\u{202e}b"),
    ];
    for asked in each {
        let said = caller.ask(&asked);
        let (code, words) = refused(&said);
        assert_eq!(code, "bad-words", "{asked} was answered {said}");
        let how = words.contains("one line of 1 to 80 characters");
        assert!(how, "it wasn't told what a line is: {said}");
        let back = words.contains('\u{1b}') || words.contains('\u{202e}');
        assert!(!back, "its words say the line back: {said:?}");
    }
    // The first thing the window hears is the first line it takes.
    let said = caller.ask(&line(8, "a line a row takes"));
    assert_eq!(said["error"], Value::Null, "it was refused: {said}");
    let (told, _) = heard.recv_timeout(SOON).expect("the window is told");
    assert_eq!(told, "a line a row takes", "what the window heard first");
}

#[test]
fn a_session_s_line_is_refused_before_its_words_are_read_and_journalled_without_them() {
    let (journalled, journal, folder) = listening("sy-c");
    let state = State::of("sy-c");
    let (hear, heard) = mpsc::channel();
    let does = move |line: Line| drop(hear.send(line.words));
    let _served = window(&state, whose::a_session_s, journal, door::PATIENCE, does);
    let mut caller = caller(&state);
    // Words no row takes: who asked is judged first all the same.
    let said = caller.ask(&line(1, "SECRET\u{1b}[2J"));
    let (code, _) = refused(&said);
    assert_eq!(code, "not-the-persons", "a session's line: {said}");
    let said = caller.ask(&line(2, "SECRET words a row takes"));
    let (code, _) = refused(&said);
    assert_eq!(code, "not-the-persons", "a session's line: {said}");
    let told = heard.try_iter().count();
    assert_eq!(told, 0, "the window was told a session's line");
    let entry = next(&journalled).unwrap_or_default();
    let came = entry.contains(" to say a line: refused, it carries PI_BASH_CALL\n");
    assert!(came, "it was journalled as {entry:?}");
    let fields = entry.contains("\nPORTAL_SAY_CAME=refused\n");
    assert!(fields, "what came of it isn't a field: {entry:?}");
    assert!(entry.contains(&asked_by()), "who asked it: {entry:?}");
    assert!(!entry.contains("SECRET"), "its words are kept: {entry:?}");
    let second = next(&journalled);
    assert_eq!(second, None, "a second was journalled in its minute");
    gone(&folder);
}

/// The field that names this process as the one that asked, as
/// an asker standing in reads it: by the kernel's word, which a
/// Mac's doesn't give.
fn asked_by() -> String {
    let own = cfg!(target_os = "linux").then(std::process::id);
    let own = own.map_or_else(String::new, |process| process.to_string());
    format!("\nPORTAL_SAY_BY={own}\n")
}

#[test]
fn words_a_row_can_t_take_are_journalled_once_a_minute_with_who_asked_and_never_the_words() {
    let (journalled, journal, folder) = listening("sy-j");
    let state = State::of("sy-j");
    let (_served, heard) = saying(&state, journal);
    let mut caller = caller(&state);
    for id in 1..=2 {
        let said = caller.ask(&line(id, "SECRET\u{1b}[2J"));
        let (code, _) = refused(&said);
        assert_eq!(code, "bad-words", "words no row takes: {said}");
    }
    let told = heard.try_iter().count();
    assert_eq!(told, 0, "the window was told words no row takes");
    let entry = next(&journalled).unwrap_or_default();
    let came = " to say a line: refused, its words are no one line a row takes\n";
    assert!(entry.contains(came), "it was journalled as {entry:?}");
    assert!(entry.contains(&asked_by()), "who asked it: {entry:?}");
    assert!(!entry.contains("SECRET"), "its words are kept: {entry:?}");
    let second = next(&journalled);
    assert_eq!(second, None, "a second was journalled in its minute");
    gone(&folder);
}

#[test]
fn a_line_the_window_lets_go_still_counts_against_the_six_it_takes_in_a_minute() {
    let state = State::of("sy-k");
    let _served = window(&state, whose::his, Journal::default(), HELD, drop);
    let mut caller = caller(&state);
    for nth in 1..=6 {
        let said = caller.ask(&line(nth, "a line"));
        let (code, _) = refused(&said);
        assert_eq!(code, "no-answer", "line {nth}, let go: {said}");
    }
    let said = caller.ask(&line(7, "a line"));
    let (code, _) = refused(&said);
    assert_eq!(
        code, "busy",
        "a seventh, to a window that said none: {said}"
    );
}

#[test]
fn a_window_takes_six_lines_and_the_seventh_is_told_it_is_busy_and_said_nowhere() {
    let (journalled, journal, folder) = listening("sy-d");
    let state = State::of("sy-d");
    let (_served, heard) = saying(&state, journal);
    let mut caller = caller(&state);
    for nth in 1..=6 {
        let said = caller.ask(&line(nth, "a line"));
        assert_eq!(said["error"], Value::Null, "line {nth}: {said}");
    }
    let said = caller.ask(&line(7, "one line more"));
    let (code, words) = refused(&said);
    assert_eq!(code, "busy", "the seventh: {said}");
    let why = words.contains("six lines in the last minute");
    assert!(why, "it wasn't told why: {said}");
    let told = heard.try_iter().count();
    assert_eq!(told, 6, "how many lines the window was told");
    let entry = next(&journalled).unwrap_or_default();
    let came = " to say a line: refused, this window took six lines in the last minute\n";
    assert!(entry.contains(came), "it was journalled as {entry:?}");
    assert!(!entry.contains("one line more"), "its words: {entry:?}");
    gone(&folder);
}

#[test]
fn shows_a_window_holds_take_no_room_from_a_line_and_lines_none_from_a_show() {
    let state = State::of("sy-e");
    let (keep, kept) = mpsc::channel();
    let tell = move |asked| match asked {
        Outside::Say(line) => drop(line.answer.send(Ok(()))),
        Outside::Show(asked) => drop(keep.send(asked)),
    };
    let served = silent(Some(&state.0), None);
    let _served = served.taking_by(tell, whose::his, HELD);
    let mut asker = caller(&state);
    let mut held = Vec::new();
    for id in 1..=MOST {
        asker.send(&json!({"id": id, "ask": "show", "address": "MIRROR"}));
        held.push(kept.recv_timeout(SOON).expect("the window is told"));
    }
    // A window that holds every show it takes still says a line.
    let mut other = caller(&state);
    for nth in 1..=6 {
        let said = other.ask(&line(nth, "a line"));
        assert_eq!(said["error"], Value::Null, "line {nth}: {said}");
    }
    // And one that took every line it takes is full of shows by
    // its shows alone: one let go makes room for one more.
    let one = held.pop().expect("a show it holds");
    drop(one.answer.send(Ok(Came::Shown)));
    let _ = asker.heard();
    other.send(&json!({"id": 9, "ask": "show", "address": "GATE01"}));
    let told = kept.recv_timeout(SOON).expect("the window is told");
    assert_eq!(told.address, "GATE01", "the show it was told");
}

#[test]
fn a_line_the_window_lets_go_is_told_so_at_once_and_one_it_is_silent_on_as_too_slow() {
    let state = State::of("sy-f");
    // Let go: what it was told is dropped unanswered.
    let served = window(&state, whose::his, Journal::default(), HELD, drop);
    let said = caller(&state).ask(&line(1, "a line"));
    let (code, words) = refused(&said);
    assert_eq!(code, "no-answer", "a line let go: {said}");
    assert!(words.contains("say it again"), "no way on: {said}");
    drop(served);
    // Silent: what it was told is kept, and nothing said of it.
    let state = State::of("sy-g");
    let (keep, kept) = mpsc::channel();
    let does = move |line: Line| drop(keep.send(line));
    let _served = window(&state, whose::his, Journal::default(), SHORT, does);
    let mut caller = caller(&state);
    let said = caller.ask(&line(1, "a line"));
    let (code, words) = refused(&said);
    assert_eq!(code, "too-slow", "a line it said nothing of: {said}");
    let may = words.contains("may yet");
    assert!(may, "it isn't told the line may yet be said: {said}");
    assert_eq!(kept.try_iter().count(), 1, "the lines it was told");
}

#[test]
fn a_line_the_window_refuses_is_told_by_the_window_s_code_and_the_socket_s_words() {
    let state = State::of("sy-h");
    let does = |line: Line| {
        let words = "WORDS OF THE WINDOW'S".to_owned();
        let code = Code::TooLate;
        drop(line.answer.send(Err(Refusal { code, words })));
    };
    let _served = window(&state, whose::his, Journal::default(), HELD, does);
    let mut caller = caller(&state);
    let said = caller.ask(&line(1, "a line"));
    let (code, words) = refused(&said);
    assert_eq!(code, "too-slow", "a line refused as heard late: {said}");
    assert!(!words.contains("WORDS OF"), "the window's words: {said}");
    assert!(words.contains("say it again"), "no way on: {said}");
}

#[test]
fn a_refused_line_s_entry_is_paced_by_its_kind_and_the_next_says_how_many_went_unsaid() {
    let (journalled, journal, folder) = listening("sy-i");
    let (near, _far) = UnixStream::pair().expect("two ends of a socket");
    let pace = Pace::default();
    let began = Instant::now();
    let after = |seconds: u64| began + Duration::from_secs(seconds);
    let by = whose::a_session_s(&near);
    let why = by.refused.as_ref().expect("an asker that is refused");
    for second in 0..3 {
        let _ = say::refused(&journal, &pace, &by, why, after(second));
    }
    let first = next(&journalled).unwrap_or_default();
    let said = " to say a line: refused, it carries PI_BASH_CALL\n";
    assert!(first.contains(said), "the first: {first:?}");
    let second = next(&journalled);
    assert_eq!(second, None, "a second was journalled in its minute");
    // A show refused for the same reason is said beside it: a
    // line's kinds hold back none of a show's.
    let asked = json!({"address": "GATE01"});
    let _ = show::refused(&journal, &pace, &asked, &by, why, after(2));
    let shown = next(&journalled).unwrap_or_default();
    let said = " GATE01: refused, it carries PI_BASH_CALL\n";
    assert!(shown.contains(said), "a show refused beside it: {shown:?}");
    // His own program turned away is said while a session's flood
    // is held back: the two are paced apart.
    for second in 3..5 {
        say::turned_away(&journal, &pace, Some(7), Turned::Often, after(second));
    }
    let often = next(&journalled).unwrap_or_default();
    let said = " to say a line: refused, this window took six lines in the last minute\n";
    assert!(often.contains(said), "a line turned away: {often:?}");
    let second = next(&journalled);
    assert_eq!(second, None, "a second was journalled in its minute");
    let _ = say::refused(&journal, &pace, &by, why, after(60));
    let later = next(&journalled).unwrap_or_default();
    let said = "PI_BASH_CALL; 2 more like it went unsaid since the last\n";
    assert!(later.contains(said), "a minute on: {later:?}");
    say::turned_away(&journal, &pace, Some(7), Turned::Often, after(63));
    let later = next(&journalled).unwrap_or_default();
    let said = "last minute; 1 more like it went unsaid since the last\n";
    assert!(later.contains(said), "a minute on: {later:?}");
    gone(&folder);
}
