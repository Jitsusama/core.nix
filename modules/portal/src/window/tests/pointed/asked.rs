//! A session's own question: its answers floated by `:Answer` over
//! the cell that asks, or gone in to by Return on that cell among
//! those that need him, and one of them picked there.

use super::super::*;

mod back;
mod picked;

/// What the node lists of the session `session`: `wants` is what
/// it wants of him.
fn wants_of(session: &str, wants: &Value) -> Told {
    let session = json!({"key": format!("session:{session}"), "wants": wants});
    Told::Reach(Answered::Lines(Some(vec![session])))
}

/// What the node lists of the gate's session.
fn gate_wants(wants: &Value) -> Told {
    wants_of("s1", wants)
}

/// A session's want that asks whether to run it, as it is raised
/// the `raised`th time: two answers, the second recommended.
fn asks(raised: u64) -> Value {
    let choices = json!([
        {"value": "yes", "label": "Yes", "description": "It runs at once."},
        {"value": "no", "label": "No"},
    ]);
    let ask = json!({"choices": choices, "raised": raised, "recommended": "no"});
    json!({"kind": "question", "since": "2026-12-08T11:00:00.250Z",
        "said": "Run it now?", "asked": "Run it now?\n\nThe build is green.", "ask": ask})
}

/// The gate's session asking that.
fn gate_asks(raised: u64) -> Told {
    gate_wants(&asks(raised))
}

/// The gate's session asking that as one that takes words of his
/// own too.
fn gate_asks_words(raised: u64) -> Told {
    let mut wants = asks(raised);
    wants["ask"]["allowOther"] = json!(true);
    gate_wants(&wants)
}

/// Runs `:Answer` over the gate and hears the node say `asks`.
fn answers(opened: &mut Opened, asks: Told) {
    runs(opened, "Answer");
    opened.window.hear(asks).expect("it hears");
}

#[test]
fn answer_floats_the_answers_to_what_the_cell_shown_asks_and_a_pick_tells_its_session() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let said = |opened: &Opened, words: &str| opened.rows().iter().any(|row| row.contains(words));
    // The node is asked what the cell's session asks, and nothing
    // floats until it has said: no list that is empty, or old.
    runs(&mut opened, "Answer");
    assert_eq!(opened.gathers(), 1, ":Answer asked the node for nothing");
    assert!(in_normal(&opened), "a list floated before the node said");
    opened.window.hear(gate_asks(2)).expect("it hears");
    // The float is titled by the question; its first row goes to
    // the cell that asks and each answer stands under that, so a
    // Return pressed on from the command's own tells nobody a thing.
    let titled = opened.starting("Run it now?");
    assert!(titled.ends_with("  3 of 3"), "titled by it: {titled}");
    assert_eq!(opened.rested_on(), "Go to its cell");
    assert_eq!(opened.recalls(), [""; 0], "a question had logs read");
    for words in ["The build is green.", "It runs at once.", "Recommended."] {
        assert!(
            said(&opened, words),
            "{words:?} unsaid: {:#?}",
            opened.rows()
        );
    }
    // The cell that asks is the one shown: the list goes.
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    assert!(in_normal(&opened), "the list stayed over its own cell");
    assert_eq!(told(&opened), [], "going to its cell answered it");
    // An answer is told to its session by the want's name and the
    // raising he read, the value as its session said it, and the
    // list is put away: the cell he stands on is the one he told.
    answers(&mut opened, gate_asks(2));
    opened.type_in("jj");
    assert_eq!(opened.rested_on(), "No");
    opened.returns(went + Duration::from_secs(2));
    let pick = Tell {
        answer: answer::Answer {
            address: "GATE01".to_owned(),
            names: answer::Names::Want("question@2026-12-08T11:00:00.250Z".to_owned()),
            raised: Some(2),
            picked: Some(Box::new(answer::Pick::Choice {
                value: "no".to_owned(),
                label: "No".to_owned(),
            })),
        },
        by: "Gate on a Room".to_owned(),
    };
    assert_eq!(told(&opened), [pick]);
    assert!(in_normal(&opened), "the list stayed after a pick");
    notes(&opened, &["telling Gate on a Room you picked \"No\""]);
    // The question he answered is his no more, though the node
    // list it until its session has taken the answer.
    answers(&mut opened, gate_asks(2));
    assert!(in_normal(&opened), "an answered question floated again");
    notes(&opened, &["Gate on a Room asks nothing to pick from here"]);
    // A question raised again while he reads its answers, or one
    // that has gone, is another: nothing is sent, and it says so.
    answers(&mut opened, gate_asks(3));
    opened.window.hear(gate_asks(4)).expect("it hears");
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(4));
    notes(
        &opened,
        &["Gate on a Room asks something else now: nothing was sent"],
    );
    answers(&mut opened, gate_asks(4));
    opened
        .window
        .hear(gate_wants(&Value::Null))
        .expect("it hears");
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(6));
    notes(&opened, &["that question is gone: nothing was sent"]);
    assert_eq!(told(&opened), [], "a question he didn't read was answered");
}

#[test]
fn an_approval_s_answers_float_as_a_question_s_do_and_a_pick_is_named_an_approval_s() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // A guard's gate, as a session whose harness draws nothing
    // says one: an approval that carries its panel whole.
    let mut gate = asks(4);
    gate["kind"] = json!("approval");
    gate["panel"] = json!({"title": "Allow bash?", "body": ["git push --force"]});
    answers(&mut opened, gate_wants(&gate));
    let titled = opened.starting("Allow bash?");
    assert!(
        titled.ends_with("  3 of 3"),
        "titled by its panel: {titled}"
    );
    let said = opened
        .rows()
        .iter()
        .any(|row| row.contains("git push --force"));
    assert!(said, "its panel's body unsaid: {:#?}", opened.rows());
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "Yes");
    opened.returns(Instant::now() + Duration::from_secs(2));
    // Named apart from a question's, which is what has it asked
    // of the agents daemon and vouched as keyed in this window.
    let approval = "approval@2026-12-08T11:00:00.250Z".to_owned();
    let pick = Tell {
        answer: answer::Answer {
            address: "GATE01".to_owned(),
            names: answer::Names::Approval(approval),
            raised: Some(4),
            picked: Some(Box::new(answer::Pick::Choice {
                value: "yes".to_owned(),
                label: "Yes".to_owned(),
            })),
        },
        by: "Gate on a Room".to_owned(),
    };
    let told = opened.lowered.try_iter().collect::<Vec<Tell>>();
    assert_eq!(told, [pick]);
    notes(&opened, &["telling Gate on a Room you picked \"Yes\""]);
}

#[test]
fn answer_and_his_words_over_a_question_he_reads_tell_its_session_those_words() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let floats = |opened: &Opened| !opened.starting("Run it now?").is_empty();
    let says = "Answer wait for the tide";
    // With no question before him his words go nowhere: it floats,
    // as `:Answer` alone floats it, for him to read first.
    runs(&mut opened, says);
    opened.window.hear(gate_asks_words(2)).expect("it hears");
    assert!(floats(&opened), "the question he hadn't read didn't float");
    assert_eq!(told(&opened), [], "words went to one he hadn't read");
    // Over its answers they are told its session as his own, by
    // the want's name and the raising he read, and the list goes.
    runs(&mut opened, says);
    let words = answer::Pick::Words("wait for the tide".to_owned());
    let his = Tell {
        answer: answer::Answer {
            address: "GATE01".to_owned(),
            names: answer::Names::Want("question@2026-12-08T11:00:00.250Z".to_owned()),
            raised: Some(2),
            picked: Some(Box::new(words)),
        },
        by: "Gate on a Room".to_owned(),
    };
    assert_eq!(told(&opened), [his], "his words went untold");
    assert!(in_normal(&opened), "the list stayed after his words");
    notes(
        &opened,
        &["telling Gate on a Room you said \"wait for the tide\""],
    );
    // Once the node has handed them on the line says them still
    // as words he said, and never as a choice he picked.
    let handed = answer::Lowered {
        by: "Gate on a Room".to_owned(),
        went: Ok("t-7".to_owned()),
        picked: Some("wait for the tide".to_owned()),
    };
    let heard = Told::Opened(Pointed::Said(handed));
    opened.window.hear(heard).expect("it hears");
    notes(
        &opened,
        &["telling Gate on a Room you said \"wait for the tide\""],
    );
    // The question he answered is his no more.
    answers(&mut opened, gate_asks_words(2));
    assert!(!floats(&opened), "an answered question floated again");
    // One that takes no words of his is told none.
    answers(&mut opened, gate_asks(3));
    runs(&mut opened, says);
    notes(
        &opened,
        &["Gate on a Room takes no words of yours: nothing was sent"],
    );
    // One raised again while he reads it is another.
    answers(&mut opened, gate_asks_words(4));
    opened.window.hear(gate_asks_words(5)).expect("it hears");
    runs(&mut opened, says);
    notes(
        &opened,
        &["Gate on a Room asks something else now: nothing was sent"],
    );
    assert_eq!(told(&opened), [], "words went to one he didn't read");
}

#[test]
fn answers_that_come_once_he_has_gone_on_float_under_nothing_he_does() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let floats = |opened: &Opened| !opened.starting("Run it now?").is_empty();
    let noted = |opened: &Opened| opened.window.modes.note.clone().unwrap_or_default();
    // Typing to the cell by the time the node says: the line says
    // they came, and no list comes up under his hands.
    runs(&mut opened, "Answer");
    opened.type_in("i");
    opened.window.hear(gate_asks(1)).expect("it hears");
    assert!(!floats(&opened), "a list floated under his typing");
    assert_eq!(opened.window.modes.mode, Mode::Cell, "whose the keys are");
    notes(
        &opened,
        &["what it asks came as you typed: :Answer floats it"],
    );
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // Typing a command by then: nothing comes up over it.
    runs(&mut opened, "Answer");
    opened.type_in(":An");
    opened.window.hear(gate_asks(1)).expect("it hears");
    assert!(!floats(&opened), "a list floated over a command");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    // In a list by then, the list is his: a node that didn't say
    // is said over none.
    runs(&mut opened, "Answer");
    opened.finds();
    let unsaid = Told::Reach(Answered::Lines(None));
    opened.window.hear(unsaid).expect("it hears");
    let said = noted(&opened).join(" ");
    assert!(!said.contains("didn't say what"), "over a list: {said}");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "q");
    // What another cell's session asks is not this one's.
    answers(&mut opened, wants_of("s2", &asks(1)));
    assert!(!floats(&opened), "another cell's question floated");
    notes(&opened, &["Gate on a Room asks nothing to pick from here"]);
    // On another cell by then: what the gate asks isn't floated
    // over the mirror, nor said of it.
    runs(&mut opened, "Answer");
    // What the list before looked at is no part of this.
    opened.asked();
    runs(&mut opened, "e MIRROR");
    asked_for_and_shown(&mut opened, "MIRROR");
    opened.window.hear(gate_asks(1)).expect("it hears");
    assert!(!floats(&opened), "it floated over another cell");
    let said = noted(&opened).join(" ");
    assert!(!said.contains("asks"), "said of another cell: {said}");
}

#[test]
fn answer_over_a_cell_that_asks_nothing_to_pick_from_floats_nothing_and_says_so() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let none = ["Gate on a Room asks nothing to pick from here"];
    // A reply that ended on a question carries no answers, and a
    // session that wants nothing asks none.
    let worded = json!({"kind": "question", "since": "2026-12-08T11:00:00Z",
        "said": "Which rooms?", "asked": "Which rooms?"});
    for wants in [worded, Value::Null] {
        answers(&mut opened, gate_wants(&wants));
        assert!(in_normal(&opened), "a list floated on {wants}");
        notes(&opened, &none);
    }
    // A node that didn't say is not one whose session asks nothing.
    answers(&mut opened, Told::Reach(Answered::Lines(None)));
    assert!(in_normal(&opened), "a list floated on no answer");
    notes(&opened, &["the node didn't say what Gate on a Room asks"]);
    // Over a list the command puts the list away first.
    runs(&mut opened, "Looks");
    answers(&mut opened, gate_asks(1));
    assert_eq!(opened.rested_on(), "Go to its cell");
    // `-` goes out to the cells that need him, and tells nobody.
    opened.type_in("-");
    let titled = opened.starting("Needs you");
    assert!(!titled.is_empty(), "no list of those: {:#?}", opened.rows());
    assert_eq!(
        opened.lowered.try_iter().count(),
        0,
        "going out answered it"
    );
}

/// Floats the finder, goes out a level and down to the cells that
/// need him, and in at `at`: the mirror alone is listed.
fn lists_who_needs_him(opened: &mut Opened, at: Instant) {
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-j");
    opened.returns(at);
    let titled = opened.starting("Needs you  ");
    assert!(titled.ends_with("  1 of 1"), "one needs him: {titled}");
}

#[test]
fn return_on_a_cell_that_needs_him_goes_in_to_the_answers_to_what_it_asks() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    let joined = |opened: &Opened| opened.asked().iter().any(|asked| asked.starts_with("join"));
    let went = Instant::now();
    let after = |seconds: u64| went + Duration::from_secs(seconds);
    // Coming to the cells that need him asks the node what their
    // sessions ask, which is where a question's answers are.
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-j");
    opened.gathers();
    opened.returns(went);
    assert_eq!(opened.gathers(), 1, "who needs him asked the node nothing");
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    // Return on the mirror, which asks a question with answers,
    // goes in to them as it does to a look's: titled by the
    // question, the first row the way to its cell, nothing opened
    // and nobody told.
    opened.returns(after(2));
    let titled = opened.starting("Run it now?");
    assert!(titled.ends_with("  3 of 3"), "titled by it: {titled}");
    assert_eq!(opened.rested_on(), "Go to its cell");
    assert!(!joined(&opened), "going in to its answers opened its cell");
    assert_eq!(told(&opened), [], "going in to its answers answered it");
    // `-` comes out to the cells that need him, on the one that asks.
    opened.type_in("-");
    let chosen = opened.rested_on();
    assert!(chosen.starts_with("W The Mirror Builds"), "on it: {chosen}");
    // An answer picked tells the mirror's session, by the want's
    // name and the raising he read, and he is back among the cells
    // that need him for the next.
    opened.returns(after(4));
    opened.type_in("j");
    let chosen = opened.rested_on();
    assert!(chosen.starts_with("Yes"), "its first answer: {chosen}");
    opened.returns(after(6));
    let pick = Tell {
        answer: answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Want("question@2026-12-08T11:00:00.250Z".to_owned()),
            raised: Some(2),
            picked: Some(Box::new(answer::Pick::Choice {
                value: "yes".to_owned(),
                label: "Yes".to_owned(),
            })),
        },
        by: "The Mirror Builds".to_owned(),
    };
    assert_eq!(told(&opened), [pick]);
    let titled = opened.starting("Needs you  ");
    assert!(!titled.is_empty(), "no list of those: {:#?}", opened.rows());
    notes(&opened, &["telling The Mirror Builds you picked \"Yes\""]);
    assert!(!joined(&opened), "an answer picked opened its cell");
    // The cell he answered stays listed until the node says it
    // needs him no more, and its question is answered: Return on
    // it is the way to its cell again, and tells nobody twice.
    opened.returns(after(8));
    assert!(joined(&opened), "the cell he answered wasn't opened");
    assert_eq!(told(&opened), [], "a question he answered was his again");
}

/// Lists who needs him, hears the mirror ask, goes in to its
/// answers and picks the first, so he is back among those that
/// need him, on the mirror, its session told; and says when the
/// last of those keys was struck.
fn answers_the_mirror(opened: &mut Opened) -> Instant {
    let went = Instant::now();
    lists_who_needs_him(opened, went);
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    opened.returns(went + Duration::from_secs(2));
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(4));
    let told = opened.lowered.try_iter().count();
    assert_eq!(told, 1, "the pick told its session");
    opened.asked();
    went + Duration::from_secs(4)
}

#[test]
fn a_question_he_answered_is_his_again_only_as_another_or_where_telling_it_failed() {
    let ready = || {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        opened
    };
    let later = Duration::from_secs(2);
    // The node may list a question a moment after he answered
    // it, its session not having taken the answer yet: listed as
    // he read it, it is answered still, and Return on its cell is
    // the way to that cell.
    let mut opened = ready();
    let at = answers_the_mirror(&mut opened);
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    opened.asked();
    opened.returns(at + later);
    let asked = opened.asked();
    assert_eq!(asked, ["look away", "join MIRROR"], "it went in again");
    // The keys that would pick its first answer, had Return gone
    // in to them, tell nobody.
    opened.type_in("j");
    opened.returns(at + later * 2);
    let told = opened.lowered.try_iter().count();
    assert_eq!(told, 0, "a question he answered was answered twice");
    // Another question of the same session is his to answer.
    let mut opened = ready();
    let at = answers_the_mirror(&mut opened);
    let mut another = asks(1);
    another["since"] = json!("2026-12-08T11:05:00.000Z");
    another["said"] = json!("Ship it?");
    opened
        .window
        .hear(wants_of("s2", &another))
        .expect("it hears");
    opened.returns(at + later);
    let titled = opened.starting("Ship it?");
    assert!(!titled.is_empty(), "another unlisted: {:#?}", opened.rows());
    // And one whose session the node couldn't tell is asked still.
    let mut opened = ready();
    let at = answers_the_mirror(&mut opened);
    let failed = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Err("the node is gone".to_owned()),
        picked: Some("Yes".to_owned()),
    };
    let heard = Told::Opened(Pointed::Seen(failed));
    opened.window.hear(heard).expect("it hears");
    opened.returns(at + later);
    let titled = opened.starting("Run it now?");
    assert!(!titled.is_empty(), "untold, unlisted: {:#?}", opened.rows());
}

#[test]
fn return_goes_in_only_on_what_the_node_said_since_he_came_to_those_that_need_him() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let went = Instant::now();
    // What the mirror asks is said to the list of every cell,
    // which the node isn't asked it for, so it may be minutes old
    // by the time he comes to the cells that need him; and the
    // node says nothing more as he goes out and in to those.
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    opened.type_in("-j");
    opened.returns(went);
    let titled = opened.starting("Needs you  ");
    assert!(!titled.is_empty(), "no list of those: {:#?}", opened.rows());
    // Before the node has said anew, Return opens the cell: a
    // question it listed before he came may be asked no more.
    // A node that answers that it has none to give says nothing
    // anew either.
    let unsaid = Told::Reach(Answered::Lines(None));
    opened.window.hear(unsaid).expect("it hears");
    opened.asked();
    opened.returns(went + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked, ["look away", "join MIRROR"], "in on old lines");
}

#[test]
fn a_question_he_answered_is_answered_still_a_second_short_of_a_minute() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.window.clock = || NOW;
    let at = answers_the_mirror(&mut opened);
    // Its session may be that long in taking his answer, the node
    // listing the question as he read it all the while.
    opened.window.clock = || NOW + 59;
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    opened.asked();
    opened.returns(at + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked, ["look away", "join MIRROR"], "his again too soon");
}

#[test]
fn a_question_he_answered_is_his_again_a_minute_on_where_the_node_lists_it_still() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.window.clock = || NOW;
    let at = answers_the_mirror(&mut opened);
    // An answer the node handed on may reach no session, with no
    // record to say so: listed still a minute on, the question
    // is his to answer from here again.
    opened.window.clock = || NOW + 60;
    opened
        .window
        .hear(wants_of("s2", &asks(2)))
        .expect("it hears");
    opened.returns(at + Duration::from_secs(2));
    let titled = opened.starting("Run it now?");
    assert!(!titled.is_empty(), "a minute on: {:#?}", opened.rows());
}

/// How telling the session called `by` went, as the thread that
/// tells says it: that he saw its look, or picked `picked` of it.
fn lowered(by: &str, went: Result<&str, &str>, picked: Option<&str>) -> Told {
    Told::Opened(Pointed::Seen(answer::Lowered {
        by: by.to_owned(),
        went: went.map(str::to_owned).map_err(str::to_owned),
        picked: picked.map(str::to_owned),
    }))
}

#[test]
fn a_tell_that_failed_gives_back_no_question_but_the_one_it_answered() {
    let gone = Err("the node is gone");
    // Another session's look he only saw, the mirror's own look
    // he only saw, and a pick of another session's: none of them
    // is the answer to what the mirror asks.
    let others = [
        ("Gate on a Room", None),
        ("The Mirror Builds", None),
        ("Gate on a Room", Some("Yes")),
    ];
    for (by, picked) in others {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let at = answers_the_mirror(&mut opened);
        let failed = lowered(by, gone, picked);
        opened.window.hear(failed).expect("it hears");
        opened.asked();
        opened.returns(at + Duration::from_secs(2));
        // Return is the way to its cell, whatever else it asks.
        let joins = opened.asked().iter().any(|asked| asked == "join MIRROR");
        assert!(joins, "his again, {by} untold of {picked:?}");
    }
}

#[test]
fn an_answer_refused_gives_back_no_question_but_the_one_it_answered() {
    // Handed on by the node and then refused by its session:
    // another session's pick, and that the mirror's own look was
    // seen.
    let others = [
        ("Gate on a Room", Some("Yes"), "picked \"Yes\""),
        ("The Mirror Builds", None, "saw it"),
    ];
    for (by, picked, did) in others {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let at = answers_the_mirror(&mut opened);
        let handed = lowered(by, Ok("t-9"), picked);
        opened.window.hear(handed).expect("it hears");
        let failed = json!({"at": "2026-12-08T11:00:01Z", "why": "it is gone"});
        let refused = json!({"key": "said:t-9", "kind": "said", "id": "t-9",
            "address": "GATE01", "act": "answer", "at": "2026-12-08T11:00:00Z",
            "failed": failed});
        let heard = Told::Node(Heard::Said(json!({"changed": [refused]})));
        opened.window.hear(heard).expect("it hears");
        let said = format!("{by} didn't take that you {did}: it is gone");
        notes(&opened, &[&said]);
        opened.asked();
        opened.returns(at + Duration::from_secs(2));
        let asked = opened.asked();
        let joins = ["look away", "join MIRROR"];
        assert_eq!(asked, joins, "his again, {by} refusing");
    }
}

#[test]
fn return_on_a_cell_that_asks_nothing_to_pick_from_opens_it_as_it_did() {
    // A reply that ended on a question carries no answers; another
    // cell's question is not this one's; and a node that hasn't
    // said yet is waited on by nothing.
    let worded = json!({"kind": "question", "since": "2026-12-08T11:00:00Z",
        "said": "Which machines?", "asked": "Which machines?"});
    let said = [
        Some(wants_of("s2", &worded)),
        Some(wants_of("s1", &asks(1))),
        Some(Told::Reach(Answered::Lines(None))),
        None,
    ];
    for (which, said) in said.into_iter().enumerate() {
        let mut opened = opened_in("echo ready; sleep 30", (80, 31));
        opened.until("ready");
        opened.press(KeyCode::Esc, KeyModifiers::NONE);
        let went = Instant::now();
        lists_who_needs_him(&mut opened, went);
        if let Some(said) = said {
            opened.window.hear(said).expect("it hears");
        }
        opened.asked();
        opened.returns(went + Duration::from_secs(2));
        let asked = opened.asked();
        assert_eq!(asked, ["look away", "join MIRROR"], "said {which}");
    }
}

#[test]
fn return_on_a_cell_that_asks_opens_it_from_a_list_of_every_cell() {
    // Only the list of those that need him has a cell's answers a
    // level in: in the list he floats first Return on a cell is
    // the way to that cell, whatever its session asks.
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let said = wants_of("s2", &asks(2));
    opened.window.hear(said).expect("it hears");
    let chosen = opened.rested_on();
    assert!(chosen.contains("The Mirror Builds"), "on it: {chosen}");
    opened.asked();
    opened.returns(Instant::now() + Duration::from_secs(2));
    let asked = opened.asked();
    assert_eq!(asked, ["look away", "join MIRROR"], "it went in");
}

#[test]
fn with_two_that_need_him_each_question_is_answered_to_the_cell_that_asks_it() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let told = |opened: &Opened| opened.lowered.try_iter().collect::<Vec<Tell>>();
    // Rests the choice on the row of the cell called `name`, of
    // the two that need him.
    let rests_on = |opened: &mut Opened, name: &str| {
        if !opened.rested_on().contains(name) {
            opened.type_in("j");
        }
        if !opened.rested_on().contains(name) {
            opened.type_in("k");
        }
        let chosen = opened.rested_on();
        assert!(chosen.contains(name), "not on {name}: {chosen}");
    };
    // A second cell needs him, and each asks a question of its own.
    let kelp = says("KELP01", "Kelp Is Cut", "needs-you");
    let heard = Told::Node(Heard::Answer(json!({"changed": [kelp]})));
    opened.window.hear(heard).expect("it hears");
    let cuts = json!({"kind": "question", "since": "2026-12-08T11:02:00.000Z",
        "said": "Cut the kelp?", "asked": "Cut the kelp?",
        "ask": {"choices": [{"value": "cut", "label": "Cut"},
            {"value": "leave", "label": "Leave"}], "raised": 1}});
    let both = |raised: u64| {
        let mirror = json!({"key": "session:s2", "wants": asks(raised)});
        let kelp = json!({"key": "session:KELP01", "wants": cuts});
        Told::Reach(Answered::Lines(Some(vec![mirror, kelp])))
    };
    let went = Instant::now();
    let after = |seconds: u64| went + Duration::from_secs(seconds);
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened.type_in("-j");
    opened.returns(went);
    let titled = opened.starting("Needs you  ");
    assert!(titled.ends_with("  2 of 2"), "two need him: {titled}");
    opened.window.hear(both(2)).expect("it hears");
    // Return on the mirror goes in to the mirror's question, and
    // `-` comes out on the mirror.
    rests_on(&mut opened, "The Mirror Builds");
    opened.returns(after(2));
    let titled = opened.starting("Run it now?");
    assert!(titled.ends_with("  3 of 3"), "the mirror's: {titled}");
    opened.type_in("-");
    let chosen = opened.rested_on();
    assert!(chosen.contains("The Mirror Builds"), "out on it: {chosen}");
    // Raised again between his going in and his pick, it is
    // another: nothing is sent, the line says so, and he is back
    // among those that need him.
    opened.returns(after(4));
    opened.type_in("j");
    opened.window.hear(both(3)).expect("it hears");
    opened.returns(after(6));
    let another = "The Mirror Builds asks something else now: nothing was sent";
    notes(&opened, &[another]);
    assert_eq!(told(&opened), [], "a question he didn't read was answered");
    let titled = opened.starting("Needs you  ");
    assert!(!titled.is_empty(), "no list of those: {:#?}", opened.rows());
    // A pick of the one that stands tells the mirror's session
    // and no other.
    rests_on(&mut opened, "The Mirror Builds");
    opened.returns(after(8));
    opened.type_in("j");
    opened.returns(after(10));
    let picked = told(&opened);
    let whose: Vec<_> = picked.iter().map(|tell| &tell.answer.address).collect();
    assert_eq!(whose, ["MIRROR"], "told another: {picked:#?}");
    assert_eq!(picked[0].answer.raised, Some(3), "by the raising he read");
    // The other cell's question is its own, and the first row of
    // its answers is still the way to its cell, telling nobody.
    rests_on(&mut opened, "Kelp Is Cut");
    opened.returns(after(12));
    let titled = opened.starting("Cut the kelp?");
    assert!(titled.ends_with("  3 of 3"), "the kelp's: {titled}");
    assert_eq!(opened.rested_on(), "Go to its cell");
    opened.asked();
    opened.returns(after(14));
    let asked = opened.asked();
    assert_eq!(asked, ["join KELP01"], "not to its cell");
    assert_eq!(told(&opened), [], "going to its cell answered it");
}

#[test]
fn a_question_whose_answer_its_session_refused_is_gone_in_to_again() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let at = answers_the_mirror(&mut opened);
    // The node hands his answer on, and then its session refuses
    // it: the question stands as it did, and is his again.
    let handed = answer::Lowered {
        by: "The Mirror Builds".to_owned(),
        went: Ok("t-1".to_owned()),
        picked: Some("Yes".to_owned()),
    };
    let heard = Told::Opened(Pointed::Seen(handed));
    opened.window.hear(heard).expect("it hears");
    let failed = json!({"at": "2026-12-08T11:00:01Z", "why": "it still waits"});
    let refused = json!({"key": "said:t-1", "kind": "said", "id": "t-1",
        "address": "MIRROR", "act": "answer", "at": "2026-12-08T11:00:00Z",
        "failed": failed});
    let heard = Told::Node(Heard::Said(json!({"changed": [refused]})));
    opened.window.hear(heard).expect("it hears");
    let said = "The Mirror Builds didn't take that you picked \"Yes\": it still waits";
    notes(&opened, &[said]);
    opened.returns(at + Duration::from_secs(2));
    let titled = opened.starting("Run it now?");
    assert!(
        !titled.is_empty(),
        "refused, unlisted: {:#?}",
        opened.rows()
    );
}
