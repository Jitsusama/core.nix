//! What far.rs holds at its edges: whose word this machine's name is
//! before the node gives one, which item names nothing or draws no
//! title, where a line is cut, the place a key said twice is cut by,
//! which sessions an answer says were heard over a link, and which
//! machine a to-do of the folder's names is this one's to hear for.

use super::*;

#[test]
fn until_the_node_names_it_only_a_session_here_names_this_machine() {
    // One item waits on a boot of its session's machine, one on a
    // sign-in here: by key, the boot's first.
    let mut theirs = sign_in();
    (theirs["id"], theirs["machine"]) = (json!("boot-there"), json!("harbour"));
    let session = far("SKIFF1", &json!([theirs, sign_in()]));
    let mut nameless = home();
    (nameless["key"], nameless["machine"]) = (json!("session:s-AAAA01"), json!(""));
    let mut later = home();
    (later["key"], later["machine"]) = (json!("session:s-ZZZZ01"), json!("desk"));
    let mut said = Said::default();
    let mut judged = |sessions: &[&Value]| {
        let _ = said.heard(&json!({"id": 2, "records": sessions}));
        said.todos().iter().map(ToDo::judged).collect::<Vec<_>>()
    };
    assert_eq!(
        judged(&[&session]),
        [false, false],
        "a session on another machine names no machine as this one, its own least of all"
    );
    assert_eq!(
        judged(&[&session, &nameless]),
        [false, false],
        "nor does a session here that names none"
    );
    assert_eq!(
        judged(&[&session, &nameless, &home()]),
        [false, true],
        "the first here that names one does"
    );
    assert_eq!(
        judged(&[&session]),
        [false, true],
        "and its name is kept as the sessions here go"
    );
    assert_eq!(
        judged(&[&session, &later]),
        [false, true],
        "whatever one here says later"
    );
}

#[test]
fn the_journal_is_told_of_an_id_that_is_no_name_and_not_of_a_number_or_none() {
    let told = |id: Value| {
        let mut item = sign_in();
        item["id"] = id;
        let mut said = Said::default();
        let _ = said.heard(&whole(&far("SKIFF1", &json!([item]))));
        (said.todos().len(), said.told())
    };
    assert_eq!(
        [json!(5), Value::Null].map(told),
        [(1, Vec::new()), (1, Vec::new())],
        "a number is an id and one that says none is known by its title: nothing is told"
    );
    for id in [
        json!({"an": "object"}),
        json!("sign-in\u{200b}"),
        json!(true),
    ] {
        assert_eq!(
            told(id.clone()),
            (0, vec![ODD.to_owned()]),
            "an id that is no name lists nothing and the journal is told: {id}"
        );
    }
}

#[test]
fn an_item_that_says_no_title_or_one_that_draws_nothing_is_passed_over() {
    let mut absent = sign_in();
    absent.as_object_mut().unwrap().remove("title");
    let titled = |title: Value| {
        let mut item = sign_in();
        item["title"] = title;
        item
    };
    let items = [
        absent,
        titled(json!(7)),
        titled(json!("\u{ad}")),
        titled(json!("\u{200d}\u{fe0f}")),
        titled(json!("\u{2800} \u{115f}")),
    ];
    for item in items {
        assert_eq!(
            listed(&[far("SKIFF1", &json!([item.clone()]))]).len(),
            0,
            "an id it says stands in for no title: {item}"
        );
    }
}

#[test]
fn a_line_cut_through_a_flags_tags_leaves_none_of_them() {
    // The flag of England: a black flag, five tags and their end, which
    // the kit lets by only whole.
    let flag = "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}";
    let mut item = sign_in();
    item["title"] = json!(format!("{}{flag}", "t".repeat(NAME_MOST - 6)));
    let todos = listed(&[far("SKIFF1", &json!([item]))]);
    let title = todos[0].item["title"].as_str().unwrap_or_default();
    assert_eq!(
        (title.chars().count(), blanked(title)),
        (NAME_MOST, Cow::Borrowed(title)),
        "cut at its bound, and the tags the cut left without their end each a space"
    );
}

#[test]
fn a_key_two_sessions_say_is_cut_by_the_lower_of_its_places() {
    // The first session by its record's key says as its sixteenth what
    // the last says first, a key that sorts after every other.
    let mut sessions = seventeen();
    sessions[0]["presence"]["toDos"][15]["id"] = json!("shared");
    sessions[0]["presence"]["toDos"][15]["title"] = json!("Theirs");
    sessions[16]["presence"]["toDos"][0]["id"] = json!("shared");
    let heard: Vec<&Value> = sessions.iter().collect();
    let read = todos(&heard, Some("laptop"));
    let shared = (read.todos.iter()).find(|todo| todo.key == "QEST-1-REEF:shared");
    assert_eq!(
        (read.more, shared.map(|todo| &todo.item["title"])),
        (true, Some(&json!("Theirs"))),
        "one session's first, said by another as its sixteenth, is listed with more than \
         256 said, in the words of whichever is heard"
    );
}

#[test]
fn only_a_change_of_a_session_elsewhere_says_its_machine_is_reached() {
    let skiff = far("SKIFF1", &json!([sign_in()]));
    let mut unshaped = far("REEF02", &json!([]));
    unshaped["address"] = json!("a-session-id-and-no-address");
    let records = json!({"id": 2, "records": [skiff, unshaped, home()]});
    let mut said = Said::default();
    let _ = said.heard(&records);
    let spoke = |said: &Said, answer: Value| said.spoke(&Heard::Sessions(answer));
    assert_eq!(
        spoke(&said, records),
        Vec::<String>::new(),
        "records said whole are what the node holds, heard lately or not"
    );
    let again = |session: &Value| change(session, &json!({"heard": 2}));
    assert_eq!(
        [&skiff, &unshaped, &home()].map(|session| spoke(&said, again(session))),
        [vec!["SKIFF1".to_owned()], Vec::new(), Vec::new()],
        "a change of one elsewhere says its address, and one of a session whose \
         address is none, or of one here, says nothing"
    );
    let stood = |said: &mut Said, state: &str| {
        let moved = change(&skiff, &json!({"state": state}));
        let _ = said.heard(&moved);
        said.spoke(&Heard::Sessions(moved))
    };
    assert_eq!(
        ["unreachable", "ended", "running"].map(|state| stood(&mut said, state)),
        [Vec::new(), Vec::new(), vec!["SKIFF1".to_owned()]],
        "nor does the change that says its machine is out of reach, or that it has \
         ended, and the one that says it runs again does"
    );
    let unheld = change(&far("OTHER1", &json!([])), &json!({"heard": 2}));
    assert_eq!(
        (
            spoke(&said, unheld),
            said.spoke(&Heard::Machines(again(&skiff)))
        ),
        (Vec::new(), Vec::new()),
        "nor does a change of a session not held, or an answer of the machines' watch"
    );
}

#[test]
fn a_machine_the_folders_to_do_names_is_this_ones_unless_it_is_anothers() {
    let mut said = Said::default();
    assert!(
        !said.judges("laptop"),
        "a name was taken as this machine's before the node said the realm's machines"
    );
    let machines = json!({"id": 2, "records": [
        {"key": "machine:a-twin", "name": "Skiff", "here": false},
        {"key": "machine:harbour", "name": "harbour", "here": false},
        {"key": "machine:laptop", "name": "laptop", "here": true},
        {"key": "machine:skiff", "name": "skiff", "here": true},
    ]});
    assert!(
        said.took(&Heard::Machines(machines.clone())),
        "the realm's machines first said woke no judging of the folder's to-dos"
    );
    assert_eq!(
        ["Laptop", "harbour", "HARBOUR", "the desk", "skiff"].map(|name| said.judges(name)),
        [true, false, false, true, true],
        "this machine's name in any case, a name that is no machine's and one this machine \
         shares were not all this machine's to hear, or another machine's name was"
    );
    assert!(
        !said.took(&Heard::Machines(machines)),
        "machines said again as they were woke a judging"
    );
}
