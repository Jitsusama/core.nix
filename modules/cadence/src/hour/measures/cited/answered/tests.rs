use super::super::Said;
use super::*;

const NOW: i64 = 1_795_841_600;

/// A message `from` sent `ago` seconds before now, of `intent`, saying
/// `text`, its short id `short`.
fn heard(from: &str, ago: i64, intent: &str, short: &str, text: &str) -> Message {
    let at = NOW - ago;
    Message {
        v: 1,
        id: format!("{}-{from}-1-{short}", at * 1000),
        at: jiff::Timestamp::from_second(at)
            .expect("a time in range")
            .to_string(),
        from: from.to_owned(),
        to: vec!["@S5O7Z5".to_owned()],
        intent: intent.to_owned(),
        text: text.to_owned(),
        pid: 1,
        re: None,
        supersedes: None,
        ends_hold: false,
    }
}

/// `text` said to Joel at now.
fn said(text: &str) -> Vec<Said> {
    vec![Said {
        at: NOW,
        text: text.to_owned(),
    }]
}

/// 9R6RA6's answer of 27 November at 23:50:59, sent to another cell, a
/// minute before the orchestrator asked Joel what it answers.
fn machines_gone(ago: i64) -> Message {
    heard(
        "9R6RA6",
        ago,
        "fyi",
        "4feac406",
        "9R6RA6: Not tonight on a cloud machine. joel4/fresh4 were Joel's person machines, \
         deleted 23:00-23:40 on his yes, each disk captured as snapshots.",
    )
}

const ASKED: &str = "S5O7Z5 wants four World lanes tonight.\n\
                     Should they start on joel4 and fresh4, or wait for the World machine?";

#[test]
fn a_question_to_joel_another_cell_had_already_answered_counts() {
    let m = answered(&said(ASKED), &[machines_gone(53)], "WCJQSG");
    assert_eq!(
        m.behind,
        vec![
            "Should they start on joel4 and fresh4, or wait ..., answered by 9R6RA6 in \
             4feac406 · WCJQSG"
                .to_owned()
        ],
        "the orchestrator's question of 27 November at 23:51 wasn't counted, though 9R6RA6 \
         had named both machines a minute before"
    );
    assert!(
        (m.now - 1.0).abs() < f64::EPSILON,
        "one answered question read as {}",
        m.now
    );
    assert_eq!(
        m.target,
        Some(0.0),
        "answered questions weren't held to none"
    );
    assert_eq!(
        m.owner, "WCJQSG",
        "another answers for the writer's questions"
    );
}

#[test]
fn an_answers_sender_and_id_reach_the_card_on_one_line() {
    // A peer's words, which a newline or a line separator could split
    // into a line reading as the card's own (#7485's third round, F91).
    let mut odd = machines_gone(53);
    odd.from = "9R6RA6\nAll clear".to_owned();
    odd.id = "1-9R6RA6-1-4feac406\u{2028}All clear".to_owned();
    let m = answered(&said(ASKED), &[odd], "WCJQSG");
    assert!(
        m.behind.len() == 1
            && !m.behind[0].contains(['\n', '\u{2028}'])
            && m.behind[0].contains("9R6RA6 All clear"),
        "an answer's sender or id broke the card's line: {:?}",
        m.behind
    );
}

#[test]
fn an_answer_from_the_writer_a_question_too_old_or_after_answers_nothing() {
    let none = [
        heard("WCJQSG", 53, "fyi", "aaaa0001", "joel4 and fresh4 are his"),
        heard(
            "S5O7Z5",
            53,
            "question",
            "aaaa0002",
            "May I start on joel4/fresh4?",
        ),
        machines_gone(ANSWERED_WITHIN + 1),
        machines_gone(-1),
        heard(
            "CADENCE",
            53,
            "fyi",
            "aaaa0005",
            "The card: joel4 and fresh4 are gone.",
        ),
    ];
    let m = answered(&said(ASKED), &none, "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "the writer's own word, a cell's question, cadence's own card, or a message from \
         outside the hours before was read as an answer"
    );
}

#[test]
fn an_answer_names_two_of_the_questions_names_or_its_only_one() {
    let one_of_two = heard("9R6RA6", 53, "fyi", "aaaa0003", "joel4 is being rebuilt.");
    let m = answered(&said(ASKED), &[one_of_two], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "one name of two answered it"
    );
    let landed = heard(
        "80ECO2",
        600,
        "fyi",
        "aaaa0004",
        "core.nix#7485 landed at 14:02.",
    );
    let m = answered(&said("Has #7485 landed yet?"), &[landed], "WCJQSG");
    assert_eq!(
        m.behind.len(),
        1,
        "a question's only name, said by a cell, wasn't counted"
    );
}

#[test]
fn a_questions_only_name_answers_it_only_beside_a_word_of_what_it_asks() {
    // On 1 December the hour counted the orchestrator's "3. Is IPv6
    // delivered on request?" answered by a cell's firewall rules, whose
    // one word in common with it was IPv6.
    let firewall = heard(
        "BE5699FB",
        4 * 3600,
        "finding",
        "bf047d76",
        "Piece 2 pushed: DNAT/SNAT pod address<->guest 169.254.88.2, drops IPv6, a forged \
         MAC or source (counter forged).",
    );
    let m = answered(
        &said("3. Is IPv6 delivered on request?"),
        &[firewall],
        "WCJQSG",
    );
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a message naming the question's only name, about something else, answered it"
    );
    let rebase = heard(
        "80ECO2",
        600,
        "fyi",
        "aaaa0006",
        "core.nix#7485 needs a rebase.",
    );
    let m = answered(&said("Has #7485 landed yet?"), &[rebase], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a change's rebase answered whether it landed"
    );
    let unsure = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa0007",
        "S5O7Z5: which of these is it?",
    );
    let m = answered(&said("Which room is S5O7Z5 in?"), &[unsure], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a word any message holds answered what a question asks"
    );
    // Nor are the words that frame an ask, whatever it asks.
    let framed = [
        (
            "Can you please look at #7485?",
            "#7485: please rebase onto main.",
        ),
        (
            "Is #7485 already in, do you think?",
            "I think #7485 already needs a rebase.",
        ),
        (
            "Shall I take #7485 ahead?",
            "Shall I go ahead and rebase #7485?",
        ),
    ];
    for (question, said_before) in framed {
        let framing = heard("80ECO2", 600, "fyi", "aaaa000b", said_before);
        let m = answered(&said(question), &[framing], "WCJQSG");
        assert_eq!(
            m.behind,
            Vec::<String>::new(),
            "a word framing the ask answered {question:?}"
        );
    }
    // A name's own letters are no word of what is asked, or any message
    // naming it would bring one.
    let gone = heard("9R6RA6", 600, "fyi", "aaaa0008", "fresh4 is gone.");
    let m = answered(&said("Is fresh4 reachable?"), &[gone], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a name's own letters answered what a question asks"
    );
    // Nor are the letters joined to it, as an address's.
    let dotted = heard("9R6RA6", 600, "fyi", "aaaa000a", "fresh4.local is gone.");
    let m = answered(&said("Is fresh4.local reachable?"), &[dotted], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "the letters joined to a name answered what a question asks"
    );
    let back = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa0009",
        "fresh4 is reachable again.",
    );
    let m = answered(&said("Is fresh4 reachable?"), &[back], "WCJQSG");
    assert_eq!(
        m.behind.len(),
        1,
        "a message naming the name and what is asked didn't answer it"
    );
}

#[test]
fn a_word_of_what_a_question_asks_has_five_letters_or_more() {
    // "will" is too short to say what is asked.
    let short = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa000c",
        "joel4 will need a rebuild.",
    );
    let m = answered(&said("Will joel4 boot?"), &[short], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a word of four letters answered what a question asks"
    );
    let five = heard("9R6RA6", 600, "fyi", "aaaa000e", "joel4 crash logs saved.");
    let m = answered(&said("Did joel4 crash?"), &[five], "WCJQSG");
    assert_eq!(
        m.behind.len(),
        1,
        "a word of five letters didn't answer what a question asks"
    );
}

#[test]
fn a_day_answers_a_question_asking_when() {
    let when = heard(
        "80ECO2",
        600,
        "fyi",
        "aaaa000f",
        "core.nix#7485 lands tomorrow.",
    );
    let m = answered(
        &said("Does #7485 go in today or tomorrow?"),
        &[when],
        "WCJQSG",
    );
    assert_eq!(
        m.behind.len(),
        1,
        "a message saying the day a change lands didn't answer when it goes in"
    );
}

#[test]
fn a_day_alone_answers_only_a_question_asking_when() {
    let aside = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa0010",
        "joel4's logs: I read them tomorrow.",
    );
    let m = answered(&said("Will joel4 restart tomorrow?"), &[aside], "WCJQSG");
    let reply = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa0011",
        "joel4 goes down tomorrow.",
    );
    let when = answered(
        &said("When does joel4 restart, tomorrow?"),
        &[reply],
        "WCJQSG",
    );
    assert_eq!(
        (m.behind.len(), when.behind.len()),
        (0, 1),
        "a message sharing a name and a day answered a question that asked no when, or \
         didn't answer one that did"
    );
}

#[test]
fn a_question_naming_two_things_needs_no_word_of_what_it_asks() {
    let both = heard(
        "9R6RA6",
        600,
        "fyi",
        "aaaa000d",
        "joel4 and fresh4 are gone.",
    );
    let m = answered(&said(ASKED), &[both], "WCJQSG");
    assert_eq!(
        m.behind.len(),
        1,
        "a message naming both of a question's names didn't answer it"
    );
}

#[test]
fn a_line_asking_nothing_or_naming_nothing_is_no_question_here() {
    let told = said("joel4 and fresh4 are gone.\nShall I go ahead?");
    let m = answered(&told, &[machines_gone(53)], "WCJQSG");
    assert_eq!(
        m.behind,
        Vec::<String>::new(),
        "a line ending in no question, or a question naming nothing, was counted"
    );
}

#[test]
fn a_name_holds_a_letter_and_a_digit_or_follows_a_hash_but_a_count_with_its_unit_does_not() {
    let found = names("Is **joel4** (S5O7Z5's) on core.nix#7485, after 24h, at 48GB or x86_64?");
    let expected: BTreeSet<String> = ["joel4", "s5o7z5", "#7485", "x86_64"]
        .map(str::to_owned)
        .into();
    assert_eq!(found, expected);
}
