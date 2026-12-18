//! A to-do a session waits on him for: a row among the looks, with
//! the cell it waits for and that it is done a level in.

use super::super::*;

#[test]
fn a_to_do_is_listed_among_the_looks_and_done_a_level_in_tells_its_session() {
    let mut opened = opened_in("echo ready; sleep 30", (80, 31));
    opened.until("ready");
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    runs(&mut opened, "Looks");
    // The mirror's session says one to-do of the quest it has
    // loaded, at its third saying, and still holds it.
    let item = json!({"quest": "QEST-1", "id": "sign-in", "said": 3, "done": "person",
        "title": "Sign in to the registry", "why": "The push waits on your key.",
        "ready": true, "raisedAt": "2026-12-08T11:30:00.000Z"});
    let presence = json!({"quest": "QEST-1", "toDos": [item],
        "toDosHeld": ["QEST-1:sign-in"]});
    let session = json!({"key": "session:s2", "state": "working", "presence": presence});
    let listed = Told::Reach(Answered::Lines(Some(vec![session])));
    opened.window.hear(listed).expect("it hears");
    let row = opened.rested_on();
    assert!(
        row.contains("To do: Sign in to the registry"),
        "its row: {row}"
    );
    // Return goes a level in: the cell it waits for first, so a
    // Return pressed twice settles nothing, and Done under it.
    let went = Instant::now() + Duration::from_secs(2);
    opened.returns(went);
    let titled = opened.starting("To do: Sign in to the registry");
    assert!(
        titled.ends_with("  2 of 2"),
        "titled by the to-do: {titled}"
    );
    assert_eq!(opened.rested_on(), "Go to its cell");
    opened.type_in("j");
    assert_eq!(opened.rested_on(), "Done");
    opened.returns(went + Duration::from_secs(2));
    // Its session is told as his launcher tells one: the to-do by
    // its quest and its id, at the saying he read.
    let done = Tell {
        answer: answer::Answer {
            address: "MIRROR".to_owned(),
            names: answer::Names::Want("to-do:QEST-1:sign-in".to_owned()),
            raised: Some(3),
            picked: Some(Box::new(answer::Pick::Choice {
                value: "done".to_owned(),
                label: "Done".to_owned(),
            })),
        },
        by: "The Mirror Builds".to_owned(),
    };
    let told: Vec<Tell> = opened.lowered.try_iter().collect();
    assert_eq!(told, [done]);
    let telling = "telling The Mirror Builds you picked \"Done\"";
    assert_eq!(under(&opened), telling);
}
