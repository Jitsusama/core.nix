//! A session's own question: its answers floated by `:Answer` over
//! the cell that asks, and one of them picked there.

use super::super::*;

/// What the node lists of the gate's session: `wants` is what it
/// wants of him.
fn gate_wants(wants: &Value) -> Told {
    let session = json!({"key": "session:s1", "wants": wants});
    Told::Reach(Answered::Lines(Some(vec![session])))
}

/// The gate's session asking whether to run it, as it is raised
/// the `raised`th time: two answers, the second recommended.
fn gate_asks(raised: u64) -> Told {
    let choices = json!([
        {"value": "yes", "label": "Yes", "description": "It runs at once."},
        {"value": "no", "label": "No"},
    ]);
    let ask = json!({"choices": choices, "raised": raised, "recommended": "no"});
    gate_wants(
        &json!({"kind": "question", "since": "2026-12-08T11:00:00.250Z",
        "said": "Run it now?", "asked": "Run it now?\n\nThe build is green.", "ask": ask}),
    )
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
            picked: Some(Box::new(answer::Pick {
                value: "no".to_owned(),
                label: "No".to_owned(),
            })),
        },
        by: "Gate on a Room".to_owned(),
    };
    assert_eq!(told(&opened), [pick]);
    assert!(in_normal(&opened), "the list stayed after a pick");
    notes(&opened, &["telling Gate on a Room you picked \"No\""]);
    // A question raised again while he reads its answers, or one
    // that has gone, is another: nothing is sent, and it says so.
    answers(&mut opened, gate_asks(2));
    opened.window.hear(gate_asks(3)).expect("it hears");
    opened.type_in("j");
    opened.returns(went + Duration::from_secs(4));
    notes(
        &opened,
        &["Gate on a Room asks something else now: nothing was sent"],
    );
    answers(&mut opened, gate_asks(3));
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
