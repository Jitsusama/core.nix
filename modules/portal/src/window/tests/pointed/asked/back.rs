//! A question he answered whose session never took the answer: his
//! again a minute on, it says he answered it and when, and the
//! journal is told once as its answers float for him again.

use super::*;

#[test]
fn a_question_back_a_minute_after_his_answer_says_so_and_the_journal_is_told_once() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let (heard, journal, folder) = journal::tests::listening("answer-back");
    opened.window.journal = journal;
    // What the journal was told of questions back since it was asked.
    let backs = || -> Vec<String> {
        let entries = std::iter::from_fn(|| journal::tests::next(&heard));
        let back = |entry: &String| entry.contains("\nPORTAL_ANSWER_BACK=untaken\n");
        entries.filter(back).collect()
    };
    let untaken = "its session has not taken it yet";
    let says = |opened: &Opened| opened.rows().iter().any(|row| row.contains(untaken));
    opened.window.clock = || NOW;
    answers(&mut opened, gate_asks(2));
    assert!(!says(&opened), "said of one he never answered");
    opened.type_in("j");
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    assert_eq!(opened.lowered.try_iter().count(), 1, "his pick was told");
    // Its session takes no answer, and the node lists the question
    // still a minute on: it is his again, and says what he did.
    opened.window.clock = || NOW + 75;
    answers(&mut opened, gate_asks(2));
    let rows = opened.rows();
    let answered = rows.iter().any(|row| row.contains("Answered"));
    assert!(answered, "back as never answered: {rows:#?}");
    assert!(says(&opened), "what became of it unsaid: {rows:#?}");
    let told = backs();
    assert_eq!(told.len(), 1, "the journal heard {told:#?}");
    let on = told[0].contains("\nPORTAL_ANSWER_SECONDS=75\n");
    assert!(on, "how long on: {told:#?}");
    // What the window says of it is no part of what he read: a
    // pick of it is of the question that stands, and is told.
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(2));
    assert_eq!(opened.lowered.try_iter().count(), 1, "a pick of one back");
    assert_eq!(backs(), [""; 0], "told of the one answer twice");
    journal::tests::gone(&folder);
}
