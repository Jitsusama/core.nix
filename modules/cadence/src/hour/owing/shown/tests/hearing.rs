//! How a reply's words are heard: who may say them, when a word stamped
//! ahead of the hour counts, what of a stranger's words reaches the
//! terminal, and the quoting and numbering an owner's answer may carry.

use super::*;

/// A stranger's answer is said in the hour it came, its id rid of control
/// characters, since a stranger wrote it and it reaches the terminal; each
/// hour after hears it again, and says nothing of it.
#[test]
fn a_stranger_s_answer_is_said_once_rid_of_control_characters() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    let mut reply = message(
        NOW + 600,
        "STRANGER",
        "CADENCE",
        Some(&questions[0].id),
        "None: it fixed itself.",
    );
    reply.id.push_str("\u{1b}[2J");
    let replies = std::slice::from_ref(&reply);
    let said = hear(&mut ledger, &questions, replies, NOW + 3600);
    assert!(
        said.len() == 1 && !said[0].contains(char::is_control),
        "a stranger's answer wasn't said once, rid of control characters: {said:?}"
    );
    let said = hear(&mut ledger, &questions, replies, NOW + 2 * 3600);
    assert!(
        said.is_empty(),
        "a stranger's answer from an hour before was said again: {said:?}"
    );
}

/// A word stamped ahead of the hour, as by a sender's clock running fast,
/// is heard only once an hour reaches its stamp, so the owner's word after
/// it still stands through every hour that hears both again.
#[test]
fn a_word_stamped_ahead_of_the_hour_gives_way_to_the_word_after() {
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    let ahead = message(
        NOW + 10 * DAY,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "None: a holiday.",
    );
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&ahead),
        NOW + 3600,
    );
    let after = message(
        NOW + 7200,
        "OWNER",
        "CADENCE",
        Some(&questions[0].id),
        "Fixed: core #7196.",
    );
    let replies = [ahead, after];
    for hour in [NOW + 7200, NOW + 3 * 3600, NOW + DAY] {
        let _ = hear(&mut ledger, &questions, &replies, hour);
        assert_eq!(
            ledger[0]
                .shown
                .word
                .as_ref()
                .map(|w| (w.said.clone(), w.at)),
            Some((
                Said::Change {
                    text: "Fixed: core #7196.".to_owned(),
                    live: Live::No
                },
                NOW + 7200
            )),
            "a word stamped ahead of the hour outstood the owner's word after it at {hour}"
        );
    }
}

/// An owner often quotes a change as code, and may number the one answer
/// to a question of one line; neither hides the word it says.
#[test]
fn a_quoted_or_numbered_answer_still_names_its_fix() {
    let change = |text: &str| {
        Some(Said::Change {
            text: text.to_owned(),
            live: Live::No,
        })
    };
    for (fix, said) in [
        ("`core #7196` stops it.", "core #7196 stops it."),
        ("Fixed: `core #7196`.", "Fixed: core #7196."),
    ] {
        assert_eq!(word_of(fix), change(said), "{fix:?} wasn't read as its fix");
    }
    assert_eq!(
        word_of("`None:` a holiday."),
        Some(Said::Unneeded("a holiday.".to_owned())),
        "a quoted None: wasn't read as needing no fix"
    );
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
    for (n, numbered) in [
        "1. None: a holiday.",
        "1) None: a holiday.",
        "1: None: a holiday.",
    ]
    .into_iter()
    .enumerate()
    {
        let at = NOW + 600 * (i64::try_from(n).expect("a few") + 1);
        let reply = message(at, "OWNER", "CADENCE", Some(&questions[0].id), numbered);
        let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
        assert_eq!(
            ledger[0]
                .shown
                .word
                .as_ref()
                .map(|w| (w.said.clone(), w.at)),
            Some((Said::Unneeded("a holiday.".to_owned()), at)),
            "{numbered:?}, the answer to a question of one line, wasn't heard"
        );
    }
}

/// Whoever a line was put to may name its fix, and so may whoever its
/// question went to beside its owner; a stranger to both may not.
#[test]
fn a_word_counts_from_whoever_the_line_was_put_to_or_its_question_went_to() {
    for (sender, put, went) in [
        ("HELPER", true, false),
        ("DELEGATE", false, true),
        ("STRANGER", false, false),
    ] {
        let mut ledger = Vec::new();
        let mut questions = file_and_ask(&mut ledger, &[red("slips")], "2026-11-14", NOW);
        ledger[0].put_to.push("HELPER".to_owned());
        questions[0].to.push("@DELEGATE".to_owned());
        let reply = message(
            NOW + 600,
            sender,
            "CADENCE",
            Some(&questions[0].id),
            "None: a holiday.",
        );
        let _ = hear(&mut ledger, &questions, &[reply], NOW + 3600);
        assert_eq!(
            ledger[0].shown.word.is_some(),
            put || went,
            "{sender}'s word counted where it shouldn't, or not where it should (put to it: \
             {put}, its question went to it: {went})"
        );
    }
}

/// A line kept open after a fall the hour didn't file again keeps its
/// question, so its owner can still name the real fix; the reply before
/// the fall, which each hour hears again, never brings back the fix the
/// fall disproved, and the line closes on the one named after.
#[test]
fn after_a_fall_only_a_reply_sent_since_names_the_fix() {
    let pains = |past: f64| measure("pains-open", Class::Pains, past, Some(0.0));
    let mut ledger = Vec::new();
    let questions = file_and_ask(&mut ledger, &[pains(2.0)], "2026-11-14", NOW);
    let owner = ledger[0].owner.clone().expect("the pain's owner");
    let reply = |at: i64, fix: &str| {
        let text = format!("Fixed: {fix}.");
        message(at, &owner, "CADENCE", Some(&questions[0].id), &text)
    };
    let (before, since) = (
        reply(NOW + 600, "core #7196"),
        reply(NOW + 8000, "core #7577"),
    );
    file(&mut ledger, &[pains(0.0)], "2026-11-14", NOW + 3600);
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&before),
        NOW + 3600,
    );
    file(
        &mut ledger,
        &[pains(2.0), red("slips")],
        "2026-11-14",
        NOW + 7200,
    );
    let _ = hear(
        &mut ledger,
        &questions,
        std::slice::from_ref(&before),
        NOW + 7200,
    );
    assert_eq!(
        (ledger[0].open, ledger[0].shown.word.as_ref()),
        (true, None),
        "a reply before the fall brought back the fix the fall disproved"
    );
    let _ = hear(&mut ledger, &questions, &[before, since], NOW + 10_800);
    let Some(Word {
        said: Said::Change { text, live },
        ..
    }) = ledger[0].shown.word.as_mut()
    else {
        panic!("the fix named after the fall wasn't heard");
    };
    assert!(
        text.contains("#7577"),
        "the word heard isn't the fix named after the fall: {text}"
    );
    // The hour judges a named change against the switches before it files.
    *live = Live::Runs;
    file(
        &mut ledger,
        &[pains(0.0), back("slips")],
        "2026-11-14",
        NOW + 10_800,
    );
    assert_eq!(
        (ledger[0].open, ledger[0].shown.ended.map(|ended| ended.how)),
        (false, Some(How::Fixed)),
        "a pain back in didn't close on the fix named after its fall"
    );
}
