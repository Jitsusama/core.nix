//! A line the window says on its row because a caller at its
//! socket asked it to: his launcher, of a press that raised the
//! window and brought it no cell.

use super::super::*;
use crate::door::{self, Code, Refusal};

/// Where a window says whether it said a line asked from outside.
type Said = mpsc::Receiver<Result<(), Refusal>>;

/// What the row says before a line a caller chose.
const MARK: &str = "said from outside";

/// A line a launcher might say.
const WORDS: &str = "the session you reopened ended at once";

/// Asks the window from outside to say `words` on its row, as a
/// socket that heard its caller at `at` does.
fn says_outside_at(opened: &mut Opened, words: &str, at: Instant) -> Said {
    let (answer, answered) = mpsc::channel();
    let line = door::Line {
        words: words.to_owned(),
        by: None,
        at,
        answer,
    };
    let line = Told::Outside(door::Outside::Say(line));
    let ended = opened.window.hear(line).expect("it hears");
    assert_eq!(ended, None, "a line said from outside ended the window");
    answered
}

/// A window on the gate at `size`, its journal heard where the
/// case reads it.
fn on_the_gate(size: (u16, u16)) -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", size);
    opened.until("ready");
    opened
}

#[test]
fn a_line_said_from_outside_stands_on_the_row_after_its_mark_and_moves_nothing() {
    let mut opened = on_the_gate((80, 15));
    // He is typing into the gate as the line comes.
    opened.gives();
    opened.asked();
    let answered = says_outside_at(&mut opened, WORDS, Instant::now());
    assert_eq!(answered.try_recv(), Ok(Ok(())), "what its caller is told");
    notes(&opened, &[MARK, WORDS]);
    assert_eq!(opened.asked(), [""; 0], "the node was asked something");
    let window = &opened.window;
    assert_eq!(window.modes.mode, Mode::Cell, "whose the keys are");
    assert_eq!(window.cell.address, "GATE01", "the cell shown");
    assert_eq!(window.opening, None, "a cell it opens");
    // `:messages` reads it back with its mark, so it is read
    // later as no word of the window's own.
    opened.window.draw().expect("it draws");
    let kept: Vec<_> = opened.window.recorded.told.words(None).collect();
    let marked = |note: &String| note.contains(MARK) && note.contains(WORDS);
    assert!(kept.iter().any(marked), "`:messages` holds: {kept:?}");
}

#[test]
fn a_row_too_narrow_for_a_line_said_from_outside_keeps_its_mark() {
    let mut opened = on_the_gate((30, 15));
    let answered = says_outside_at(&mut opened, WORDS, Instant::now());
    assert_eq!(answered.try_recv(), Ok(Ok(())), "what its caller is told");
    opened.window.draw().expect("it draws");
    let rows = opened.rows();
    let row = rows.last().map(|row| row.trim()).unwrap_or_default();
    assert!(row.starts_with(MARK), "the row under the line: {row:?}");
}

#[test]
fn a_line_heard_too_late_is_said_nowhere_and_its_caller_is_told_so() {
    let mut opened = on_the_gate((80, 15));
    let long = door::PATIENCE + Duration::from_secs(1);
    // A machine up less long than that has no instant so far back.
    let Some(since) = Instant::now().checked_sub(long) else {
        return;
    };
    let answered = says_outside_at(&mut opened, WORDS, since);
    let words = "its window heard too late to answer".to_owned();
    let code = Code::TooLate;
    let late = Ok(Err(Refusal { code, words }));
    assert_eq!(answered.try_recv(), late, "what its caller is told");
    assert_eq!(opened.window.modes.note, None, "what the row says");
}

#[test]
fn a_line_said_from_outside_outlives_a_change_in_the_counts_the_note_before_it_said() {
    let mut opened = on_the_gate((80, 15));
    // The note it follows said how many need him, and is old once
    // that changes. The caller's line says nothing of them.
    node_says(&mut opened, &[says("MIRROR", "Trains Move", "quiet")]);
    opened.leads('n');
    notes(&opened, &["no other cell needs you"]);
    let answered = says_outside_at(&mut opened, WORDS, Instant::now());
    assert_eq!(answered.try_recv(), Ok(Ok(())), "what its caller is told");
    node_says(&mut opened, &[says("NEARBY", "Trains Move", "needs-you")]);
    notes(&opened, &[MARK, WORDS]);
}

#[test]
fn a_line_said_from_outside_is_journalled_with_who_asked_and_what_came_of_it() {
    let mut opened = on_the_gate((80, 15));
    let (heard, journal, folder) = journal::tests::listening("said-outside");
    opened.window.journal = journal;
    says_outside_at(&mut opened, WORDS, Instant::now());
    let long = door::PATIENCE + Duration::from_secs(1);
    let late = Instant::now().checked_sub(long);
    if let Some(since) = late {
        says_outside_at(&mut opened, "a line heard late", since);
    }
    let entries: Vec<_> = std::iter::from_fn(|| journal::tests::next(&heard)).collect();
    let asked = "MESSAGE=asked from outside by a process the door didn't name to say a line";
    let came = |came: &str| {
        let field = format!("\nPORTAL_SAY_CAME={came}\n");
        let of_it = |entry: &&String| entry.starts_with(asked) && entry.contains(&field);
        entries.iter().find(of_it).cloned()
    };
    let said = came("said").unwrap_or_else(|| panic!("none said: {entries:?}"));
    let whole = format!("{asked}\n");
    assert!(said.starts_with(&whole), "what it says of one said: {said}");
    if late.is_some() {
        let unanswered = came("unanswered");
        let unanswered = unanswered.unwrap_or_else(|| panic!("none late: {entries:?}"));
        let why = format!("{asked}: unanswered, its window heard too late to answer\n");
        assert!(unanswered.starts_with(&why), "one heard late: {unanswered}");
    }
    // The words are the caller's to choose, and one heard late was
    // never before him: no entry of an ask holds them.
    let worded = |entry: &&String| entry.starts_with(asked) && entry.contains("a line heard");
    let worded = entries.iter().find(worded);
    assert_eq!(worded, None, "an ask's entry says its words");
    journal::tests::gone(&folder);
}
