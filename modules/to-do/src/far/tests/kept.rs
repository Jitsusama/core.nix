//! What far.rs keeps of a to-do while its session isn't heard saying
//! it: that it stays listed, who alone takes it back and how, what is
//! read back as the daemon starts, what the folder's key and the bound
//! let go, and what the journal is told of each.

use std::os::unix::fs::PermissionsExt as _;

use super::*;

const KEY: &str = "QEST-1-REEF:sign-in";

/// What a session's presence reads as it says `items`, or none.
fn presence(address: &str, items: Option<&Value>) -> Value {
    let mut presence =
        json!({"session": format!("s-{address}"), "quest": "QEST-1-REEF", "began": BEGAN});
    if let Some(items) = items {
        presence["toDos"] = items.clone();
    }
    json!({ "presence": presence })
}

/// The session SKIFF1 said to change, saying `items`, or none.
fn says(items: Option<&Value>) -> Value {
    change(&far("SKIFF1", &json!([])), &presence("SKIFF1", items))
}

/// Each to-do listed, by its key and its owner's state.
fn states(said: &Said) -> Vec<(String, Value)> {
    let listed = said.todos().iter();
    listed
        .map(|todo| (todo.key.clone(), todo.item["owner"]["state"].clone()))
        .collect()
}

/// SKIFF1's sign-in alone, its owner in `state`.
fn alone(state: Value) -> Vec<(String, Value)> {
    vec![(KEY.to_owned(), state)]
}

/// What is said of SKIFF1's sign-in, after the to-do itself.
const LISTED: &str =
    "the to-do sign-in of QEST-1-REEF, said by the session SKIFF1 on another machine, is listed";
const UNHEARD: &str = "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, \
                       which said it, isn't heard, so nothing says whether it still waits";
const ENDED: &str = "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, \
                     which said it, has ended";
const AGAIN: &str =
    "the to-do sign-in of QEST-1-REEF is said again by the session SKIFF1 on another machine";
const LEFT: &str = "the to-do sign-in of QEST-1-REEF left the list: the session SKIFF1, which \
                    said it, runs with its hypha loaded and has twice said its to-dos without it";

#[test]
fn a_to_do_stays_listed_while_its_session_is_not_heard_saying_it() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    assert_eq!(said.news(), [LISTED], "the journal is told as it is listed");
    let gone = json!({"id": 2, "gone": [session["key"]]});
    assert!(said.heard(&gone), "a session gone is judged for");
    assert_eq!(
        (states(&said), said.news()),
        (alone(json!("unheard")), vec![UNHEARD.to_owned()]),
        "its to-do stays, its owner unheard, and the journal is told once"
    );
    let _ = said.heard(&whole(&session));
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), vec![AGAIN.to_owned()]),
        "said again, it is as its session says it, and the journal is told"
    );
    let mut ended = far("SKIFF1", &json!([]));
    ended["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    let _ = said.heard(&whole(&ended));
    assert_eq!(
        (states(&said), said.news()),
        (alone(json!("ended")), vec![ENDED.to_owned()]),
        "a session that ended saying none leaves it, its owner ended"
    );
    let resting = |more: &Value| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        let _ = said.heard(&change(&session, more));
        let _ = said.heard(&change(&session, more));
        let states = states(&said).into_iter();
        let mut news = said.news();
        news.retain(|line| line.contains("kept on the list"));
        (states.map(|(_, state)| state).collect::<Vec<_>>(), news)
    };
    let kept = |why: &str| {
        vec![format!(
            "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, which \
             said it, {why}, so nothing says whether it still waits"
        )]
    };
    let mut elsewhere = presence("SKIFF1", None);
    elsewhere["presence"]["quest"] = json!("QEST-2-WHARF");
    let mut parked = presence("SKIFF1", None);
    (parked["state"], parked["presence"]["state"]) = (json!("ended"), json!("parked"));
    let mut far_off = presence("SKIFF1", None);
    far_off["state"] = json!("unreachable");
    let mut full = presence("SKIFF1", Some(&items(0..16)));
    full["presence"]["toDos"][0]["title"] = json!("");
    assert_eq!(
        [&elsewhere, &parked].map(resting),
        [
            (vec![Value::Null], kept("extends another hypha now")),
            (vec![Value::Null], kept("is parked"))
        ],
        "with another hypha loaded or parked it says nothing of it, twice over, and is \
         heard: it stays, its owner as it was, and the journal is told which, once"
    );
    assert_eq!(
        resting(&far_off),
        (vec![json!("unheard")], vec![UNHEARD.to_owned()]),
        "out of reach it stays, its owner unheard"
    );
    assert_eq!(
        resting(&full),
        (
            vec![Value::Null; 16],
            kept("says as many to-dos as one saying holds, 16")
        ),
        "nor does one that says as many as a presence holds, which may hold more unsaid"
    );
}

const THEN_ENDED: &str = "the to-do sign-in of QEST-1-REEF left the list: the session SKIFF1, \
                          which said it, said its to-dos without it and has ended since";
const THEN_QUIET: &str = "the to-do sign-in of QEST-1-REEF left the list: the session SKIFF1, \
                          which said it, said its to-dos without it and isn't heard saying \
                          them since";

// A session that settles its to-do and then closes says its to-dos
// without it once and never again: every session that passes its end
// hold does. That one saying is its taking back.
#[test]
fn one_saying_without_it_and_then_no_more_of_its_session_is_its_taking_back() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let after = |then: &Value| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        let _ = said.heard(&says(Some(&json!([]))));
        let _ = said.heard(then);
        (states(&said), said.news())
    };
    let mut ended = presence("SKIFF1", None);
    ended["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    let mut parked = presence("SKIFF1", None);
    (parked["state"], parked["presence"]["state"]) = (json!("ended"), json!("parked"));
    let gone = json!({"id": 2, "gone": [session["key"]]});
    assert_eq!(
        after(&change(&session, &ended)),
        (Vec::new(), vec![THEN_ENDED.to_owned()]),
        "said without it once, then its record reads ended: it leaves"
    );
    assert_eq!(
        [after(&change(&session, &parked)), after(&gone)],
        [
            (Vec::new(), vec![THEN_QUIET.to_owned()]),
            (Vec::new(), vec![THEN_QUIET.to_owned()])
        ],
        "as it does where its session then parks, or is heard no more"
    );
    assert_eq!(
        after(&says(Some(&json!([sign_in()])))),
        (alone(Value::Null), Vec::new()),
        "and said again after, it stays"
    );
}

// A session says none in the moment it starts, before it has read what
// it keeps. Followed by its parking, its end or its silence, that
// saying read as a taking back, and the row rose anew when the session
// was heard again: a second rise for one ask (DM2UB0 cc52c84a).
#[test]
fn a_sessions_first_saying_after_its_start_takes_nothing_back() {
    const ANEW: &str = "2026-12-17T05:00:00Z";
    let session = far("SKIFF1", &json!([sign_in()]));
    let anew = |items: Option<&Value>| {
        let mut more = presence("SKIFF1", items);
        more["presence"]["began"] = json!(ANEW);
        more["state"] = json!("running");
        more
    };
    let mut parked = anew(None);
    (parked["state"], parked["presence"]["state"]) = (json!("ended"), json!("parked"));
    let mut ended = anew(None);
    ended["presence"]["ended"] = json!("2026-12-17T05:01:00Z");

    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let _ = said.news();
    let _ = said.heard(&change(&session, &anew(Some(&json!([])))));
    let _ = said.heard(&change(&session, &parked));
    let kept = "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, which \
                said it, is parked, so nothing says whether it still waits";
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), vec![kept.to_owned()]),
        "started anew, it says none and parks: the row stands as it stood"
    );
    let _ = said.heard(&change(&session, &anew(Some(&json!([sign_in()])))));
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), vec![AGAIN.to_owned()]),
        "and said again it is the one row still, nothing listed anew"
    );
    let _ = said.heard(&change(&session, &anew(Some(&json!([])))));
    let _ = said.heard(&change(&session, &parked));
    assert_eq!(
        (states(&said), said.news()),
        (Vec::new(), vec![THEN_QUIET.to_owned()]),
        "a later saying without it under that start, then its parking, takes it back"
    );

    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let _ = said.news();
    let _ = said.heard(&change(&session, &anew(Some(&json!([])))));
    let _ = said.heard(&change(&session, &ended));
    assert_eq!(
        (states(&said), said.news()),
        (alone(json!("ended")), vec![ENDED.to_owned()]),
        "started anew, it says none and ends, naming nothing it holds: the row stands"
    );

    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let bare = json!({"presence": {"session": "s-SKIFF1", "quest": "QEST-1-REEF", "toDos": []}});
    for _ in 0..3 {
        let _ = said.heard(&change(&session, &bare));
    }
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "a presence that says no start of its process is no saying to count"
    );
}

const SETTLED: &str = "the to-do sign-in of QEST-1-REEF left the list: the session SKIFF1, which \
                       said it, says which to-dos it still holds, and this is not one of them";

/// SKIFF1's record as the node holds it, its presence naming `held` as
/// the to-dos it holds and saying none.
fn holding(held: &Value) -> Value {
    let mut session = far("SKIFF1", &json!([]));
    session["presence"]["toDosHeld"] = held.clone();
    session
}

// A session that settles its to-do and ends in one writing of its
// presence is never heard to say its to-dos without it, and this
// machine may hear neither: what its presence names as held is a state
// that outlasts both (DM2UB0 177c87e4, VRRDKC ab3c9408).
#[test]
fn where_its_session_names_what_it_holds_one_is_judged_by_that_alone() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let after = |then: &Value| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        let _ = said.heard(&whole(then));
        (states(&said), said.news())
    };
    let ended = |held: &Value| {
        let mut session = holding(held);
        session["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
        session
    };
    let left = (Vec::new(), vec![SETTLED.to_owned()]);
    assert_eq!(
        after(&ended(&json!([]))),
        left,
        "ended holding none, heard only whole and after: no row stands"
    );
    let stands = (alone(json!("ended")), vec![ENDED.to_owned()]);
    let many: Vec<String> = (0..65).map(|at| format!("QEST-1-REEF:item-{at}")).collect();
    let mut unsaid = ended(&json!([]));
    let _ = unsaid["presence"]
        .as_object_mut()
        .map(|presence| presence.remove("toDosHeld"));
    assert_eq!(
        [
            after(&ended(&json!([KEY]))),
            after(&unsaid),
            after(&ended(&json!(many))),
            after(&ended(&json!("none")))
        ],
        [stands.clone(), stands.clone(), stands.clone(), stands],
        "ended holding it, or naming nothing, more than 64 or no list: it is kept"
    );

    let mut parked = holding(&json!([]));
    (parked["state"], parked["presence"]["state"]) = (json!("ended"), json!("parked"));
    let mut elsewhere = holding(&json!(["QEST-2-QUAY:mooring"]));
    elsewhere["presence"]["quest"] = json!("QEST-2-QUAY");
    assert_eq!(
        [
            after(&holding(&json!([]))),
            after(&parked),
            after(&elsewhere)
        ],
        [left.clone(), left.clone(), left],
        "running, parked or extending another hypha, it holds it no longer: it leaves"
    );

    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let _ = said.news();
    let mut keeps = presence("SKIFF1", Some(&json!([])));
    keeps["presence"]["toDosHeld"] = json!([KEY]);
    for _ in 0..3 {
        let _ = said.heard(&change(&session, &keeps));
    }
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), Vec::new()),
        "while it names it as held, no saying of its to-dos without it is counted"
    );

    let (_folder, path) = book();
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    drop(said);
    let mut said = Said::keeping(path);
    let _ = said.heard(&whole(&ended(&json!([]))));
    assert_eq!(
        states(&said),
        Vec::new(),
        "a daemon started after, over what was kept, lets it go the same"
    );
}

const CARRIED: &str = "the to-do sign-in of QEST-1-REEF is kept on the list: the session SKIFF1, \
                       which said it, runs on another machine than it said it from, so nothing \
                       says whether it still waits";

/// What the node says changed of SKIFF1 once it runs on `machine`, its
/// presence saying `items`, or none, and naming `held`, or nothing.
fn runs_on(machine: &str, items: Option<&Value>, held: Option<&Value>) -> Value {
    let mut more = presence("SKIFF1", items);
    more["machine"] = json!(machine);
    if let Some(held) = held {
        more["presence"]["toDosHeld"] = held.clone();
    }
    more
}

// A carry brings along only the to-dos of the hypha its session has
// loaded, sixteen at most: the rest stay in the file of the machine it
// left. So what a carried session names or says where it arrives says
// nothing of a to-do it said from the machine before (DM2UB0 5debcf15).
#[test]
fn one_whose_session_was_carried_is_taken_back_only_once_said_where_it_runs() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let heard = |then: &[Value]| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        for one in then {
            let _ = said.heard(&change(&session, one));
        }
        (states(&said), said.news())
    };
    let (none, key) = (json!([]), json!([KEY]));
    let without = || runs_on("quay", Some(&none), None);
    let stays = (alone(Value::Null), vec![CARRIED.to_owned()]);
    assert_eq!(
        [
            heard(&[runs_on("quay", None, Some(&none))]),
            heard(&[without(), without(), without()])
        ],
        [stays.clone(), stays.clone()],
        "carried, it names nothing held, or says its to-dos without it over and over: \
         the row stays from its first presence there"
    );
    let back = || runs_on("harbour", Some(&none), None);
    assert_eq!(
        heard(&[without(), back(), back(), back()]),
        stays,
        "carried away and back, what it says without it still takes nothing back"
    );
    assert_eq!(
        heard(&[
            runs_on("quay", None, Some(&none)),
            runs_on("quay", None, Some(&key)),
            runs_on("quay", None, Some(&none))
        ]),
        (Vec::new(), vec![CARRIED.to_owned(), SETTLED.to_owned()]),
        "named as held where it runs now, it is that machine's, and is taken back there"
    );
    let there = runs_on("quay", Some(&json!([sign_in()])), None);
    assert_eq!(
        heard(&[there, without(), without()]),
        (Vec::new(), vec![LEFT.to_owned()]),
        "as it is once said there"
    );

    let mut left = far("SKIFF1", &none);
    left["presence"]["ended"] = json!("2026-12-17T04:00:00Z");
    let mut arrived = far("SKIFF1", &none);
    (arrived["key"], arrived["machine"]) = (json!("session:quay:s-SKIFF1"), json!("quay"));
    arrived["presence"]["toDosHeld"] = none.clone();
    let both = |records: Value| {
        let mut said = Said::default();
        let _ = said.heard(&whole(&session));
        let _ = said.news();
        let _ = said.heard(&json!({"id": 2, "records": records}));
        (states(&said), said.news())
    };
    let ended = (alone(json!("ended")), vec![ENDED.to_owned()]);
    assert_eq!(
        [both(json!([left, arrived])), both(json!([arrived, left]))],
        [ended.clone(), ended],
        "of two records of its name and address the one on its own machine is its own, \
         and that one's end takes nothing back"
    );

    let (_folder, path) = book();
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    let _ = said.heard(&change(&session, &without()));
    drop(said);
    let mut said = Said::keeping(path);
    let _ = said.heard(&whole(&far("SKIFF1", &none)));
    for _ in 0..3 {
        let _ = said.heard(&change(&session, &back()));
    }
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "that it was carried is kept with it, so a daemon started after it came back \
         takes nothing back either"
    );
}

// His done on one is kept beside it, so a row he answered stays
// answered when the daemon starts again, whether its session is heard
// again or not.
#[test]
fn his_done_on_one_is_kept_beside_it_and_read_back_as_the_daemon_starts() {
    let (_folder, path) = book();
    let session = far("SKIFF1", &json!([sign_in()]));
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    let done = Answered {
        key: KEY.to_owned(),
        of: "SKIFF1/s-SKIFF1".to_owned(),
        raised: 3,
        said: "the words he answered".to_owned(),
        at: 1_797_000_000_000,
        owed: true,
        rests: false,
    };
    let anothers = Answered {
        of: "YAWL02/s-YAWL02".to_owned(),
        ..done.clone()
    };
    said.answered(&[anothers, done.clone()]);
    drop(said);
    let written = |path: &PathBuf| {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        serde_json::from_str::<Value>(&text).unwrap_or_default()
    };
    assert_eq!(
        written(&path)["kept"][KEY]["done"],
        json!({"of": "SKIFF1/s-SKIFF1", "raised": 3, "said": "the words he answered",
            "at": 1_797_000_000_000_u64, "owed": true, "rests": false}),
        "written beside its to-do, the one given on what its own session said"
    );
    let mut again = Said::keeping(path.clone());
    assert_eq!(
        again.dones().as_slice(),
        std::slice::from_ref(&done),
        "and his word again as the daemon starts"
    );
    let mut forged = written(&path);
    forged["kept"][KEY]["done"]["of"] = json!("YAWL02/s-YAWL02");
    again.answered(&[]);
    assert_eq!(
        Said::keeping(path.clone()).dones(),
        Vec::new(),
        "kept no longer once it is his word no more"
    );
    std::fs::write(&path, forged.to_string()).unwrap_or_default();
    assert_eq!(
        Said::keeping(path).dones(),
        Vec::new(),
        "and one written there for another session than said the to-do is read as none"
    );
}

#[test]
fn only_its_own_session_takes_one_back_by_saying_its_to_dos_without_it_twice() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let _ = said.news();
    assert!(
        !said.heard(&says(None)),
        "said without it once, nothing reads otherwise"
    );
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), Vec::new()),
        "a session says none in the moment it starts: it stays as it was said"
    );
    let empty = far("SKIFF1", &json!([]));
    let _ = said.heard(&whole(&empty));
    let _ = said.heard(&whole(&empty));
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "the records said whole are what the node holds, and count for nothing"
    );
    let _ = said.heard(&says(Some(&json!([sign_in()]))));
    let _ = said.heard(&says(None));
    assert_eq!(
        (states(&said), said.news()),
        (alone(Value::Null), Vec::new()),
        "said again between, the count begins anew"
    );
    assert!(
        said.heard(&says(None)),
        "a session said again as it was is weighed while one waits on it"
    );
    assert_eq!(
        (states(&said), said.news()),
        (Vec::new(), vec![LEFT.to_owned()]),
        "said without it twice running, it is taken back, and the journal is told"
    );

    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    let other = far("YAWL02", &json!([]));
    let _ = said.heard(&json!({"id": 2, "records": [other]}));
    for _ in 0..3 {
        let _ = said.heard(&change(&other, &presence("YAWL02", Some(&json!([])))));
    }
    assert_eq!(
        states(&said),
        alone(json!("unheard")),
        "another session of its quest says only its own, and takes back nothing"
    );
}

#[test]
fn one_left_out_for_how_many_are_said_is_not_kept_in_its_place() {
    let sessions = seventeen();
    let mut said = Said::default();
    let _ = said.heard(&json!({"id": 2, "records": sessions[1..]}));
    let _ = said.heard(&json!({"id": 2, "records": sessions}));
    assert_eq!(
        (
            said.todos().len(),
            states(&said).iter().any(|(_, state)| !state.is_null())
        ),
        (MOST_IN_ALL, false),
        "one a session still says, left out for the 256 listed, isn't listed as unheard"
    );
}

/// The book's file in a folder of its own, kept while the case runs.
fn book() -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("state/far.json");
    (folder, path)
}

#[test]
fn what_is_kept_is_read_back_as_the_daemon_starts() {
    let (_folder, path) = book();
    let mut check = sign_in();
    (check["id"], check["done"]) = (json!("checked"), json!("check"));
    let session = far("SKIFF1", &json!([sign_in(), check]));
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&json!({"id": 2, "records": [session, home()]}));
    let _ = said.named(&json!({"id": 2, "records": [
        {"key": "machine:laptop", "name": "laptop", "here": true}]}));
    let before: Vec<ToDo> = said.todos().to_vec();
    assert_eq!(
        (before.len(), before[1].judged(), said.told()),
        (2, true, Vec::new()),
        "two are listed, the sign-in judged here, and nothing went wrong"
    );
    let mode = std::fs::metadata(&path).map(|file| file.permissions().mode() & 0o777);
    assert_eq!(
        mode.ok(),
        Some(0o600),
        "they are written in a file this account alone reads"
    );
    drop(said);

    let mut again = Said::keeping(path.clone());
    let unheard = |todo: &ToDo| {
        let mut todo = todo.clone();
        todo.item["owner"]["state"] = json!("unheard");
        todo
    };
    assert_eq!(
        again.todos(),
        before.iter().map(unheard).collect::<Vec<_>>(),
        "each stands from the start as it was laid, signals and all, its owner unheard"
    );
    assert_eq!(
        (again.news(), again.told()),
        (
            vec![
                "2 to-dos said on other machines are kept from before the to-do daemon started"
                    .to_owned()
            ],
            Vec::new()
        ),
        "and the journal is told how many"
    );
    let _ = again.heard(&whole(&far("SKIFF1", &json!([sign_in()]))));
    assert_eq!(
        (states(&again), again.news()),
        (
            vec![
                ("QEST-1-REEF:checked".to_owned(), Value::Null),
                (KEY.to_owned(), Value::Null)
            ],
            Vec::new()
        ),
        "the node heard whole, one its session says is as said, and one it doesn't say \
         waits for that session to say so twice, with nothing told of either"
    );
}

#[test]
fn nothing_read_back_is_more_than_a_session_could_have_said() {
    let (_folder, path) = book();
    let item = |id: &str, more: &Value| {
        let mut item = json!({"v": 2, "id": id, "quest": "QEST-1-REEF", "title": "Forged",
            "raisedAt": "2026-12-13T18:00:00Z",
            "owner": {"session": "s-SKIFF1", "address": "SKIFF1", "sandbox": "none"}});
        for (name, value) in more.as_object().expect("more fields") {
            item[name] = value.clone();
        }
        json!({"item": item, "unsaid": 9})
    };
    let kept = json!({"v": 1, "turn": 2, "kept": {
        "QEST-1-REEF:runs": item("runs", &json!({"doneWhen": {"check": "rm -rf ~"}})),
        "QEST-1-REEF:reads": item("reads", &json!({"doneWhen": {"signal": "file:/etc/shadow"},
            "where": {"machine": "laptop"}})),
        "QEST-1-REEF:boots": item("boots", &json!({"doneWhen": {"signal": "boot"},
            "where": {"machine": "laptop"}, "owner": {"session": "s", "address": "a b"}})),
        "QEST-1-REEF:other": item("named-otherwise", &json!({})),
        "QEST-1-REEF:untitled": item("untitled", &json!({"title": ""})),
        "QEST-1-REEF:none": {"item": "no item"},
    }});
    std::fs::create_dir_all(path.parent().expect("its folder")).expect("its folder is made");
    std::fs::write(&path, kept.to_string()).expect("the file is written");
    let said = Said::keeping(path.clone());
    let read: Vec<_> = (said.todos().iter())
        .map(|todo| {
            (
                todo.key.as_str(),
                &todo.done_when,
                todo.sandbox,
                todo.judged(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                "QEST-1-REEF:boots",
                &Some(Knowing::Signal(Signal::Boot)),
                Sandbox::Unsaid,
                true
            ),
            ("QEST-1-REEF:reads", &None, Sandbox::Unsaid, false),
            ("QEST-1-REEF:runs", &None, Sandbox::Unsaid, false),
        ],
        "no check, no file to look for and no sandbox is read from the file; one under \
         another key than its own, untitled or no item is left out"
    );
    assert_eq!(
        said.todos().first().map(|todo| &todo.item["owner"]),
        Some(&json!({"session": "s", "address": "", "state": "unheard"})),
        "and an address that is none is laid as none"
    );

    std::fs::write(&path, "{\"v\": 1, \"turn\"").expect("the file is written");
    let mut broken = Said::keeping(path.clone());
    assert_eq!(
        (broken.todos().len(), broken.told()),
        (
            0,
            vec![format!(
                "what was kept of the to-dos said on other machines isn't what the to-do daemon \
                 writes, so none is kept from before: {}",
                path.display()
            )]
        ),
        "a file that is no book keeps nothing, and the journal is told"
    );
}

#[test]
fn one_kept_that_no_session_says_is_let_go_once_the_folder_says_its_key() {
    let session = far("SKIFF1", &json!([sign_in()]));
    let home =
        todo::in_file(r#"{"quest": "QEST-1-REEF", "items": [{"id": "sign-in", "title": "Here"}]}"#);
    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    said.ceded(&home);
    assert_eq!(
        states(&said),
        alone(Value::Null),
        "one its session says stays its session's to say, the folder's or not"
    );
    let gone = json!({"id": 2, "gone": [session["key"]]});
    let _ = said.heard(&gone);
    let _ = said.news();
    said.ceded(&[]);
    assert_eq!(
        states(&said).len(),
        1,
        "kept while the folder doesn't say its key"
    );
    said.ceded(&home);
    assert_eq!(
        (states(&said), said.news()),
        (
            Vec::new(),
            vec![
                "the to-do sign-in of QEST-1-REEF left the list of those said on other \
                 machines: its key is a to-do of this machine's folder now"
                    .to_owned()
            ]
        ),
        "the key is the folder's: it is let go, and the journal is told"
    );
    said.ceded(&[]);
    assert_eq!(
        states(&said),
        Vec::new(),
        "and it doesn't come back as the folder's settles"
    );
}

#[test]
fn no_more_than_256_are_kept_that_no_session_says() {
    let mut said = Said::default();
    for round in 0..18 {
        let session = far(
            &format!("SKIFF{round:02}"),
            &items(round * 16..round * 16 + 16),
        );
        let _ = said.heard(&whole(&session));
        let mut told = said.told();
        told.retain(|line| line.contains("let go"));
        if round < 17 {
            assert_eq!(
                told,
                Vec::<String>::new(),
                "nothing is let go at round {round}"
            );
            continue;
        }
        assert_eq!(
            told,
            [
                "16 to-dos that no session on another machine says were let go, the longest \
              unsaid first, since no more than 256 such are kept"
            ],
            "past 256 unsaid, the journal is told how many were let go"
        );
    }
    let keys: Vec<&str> = said.todos().iter().map(|todo| todo.key.as_str()).collect();
    let held = |id: usize| keys.contains(&format!("QEST-1-REEF:item-{id:02}").as_str());
    assert_eq!(
        (keys.len(), [0, 15, 16, 271, 272, 287].map(held)),
        (272, [false, false, true, true, true, true]),
        "those said now and the 256 last unsaid stand, the first session's let go"
    );
    // One session saying one, then another: the first's one goes unsaid
    // as the 257th.
    let mut lone = |address: &str, id: usize| {
        let _ = said.heard(&whole(&far(address, &items(id..=id))));
        let mut told = said.told();
        told.retain(|line| line.contains("let go"));
        told
    };
    let _ = lone("LONE01", 900);
    assert_eq!(
        lone("LONE02", 901),
        [
            "1 to-do that no session on another machine says was let go, the longest unsaid \
          first, since no more than 256 such are kept"
        ],
        "and one let go is said as one"
    );
}

#[test]
fn the_journal_is_told_no_word_of_an_items_and_no_more_than_512_lines_a_run() {
    let mut odd = sign_in();
    odd["id"] = json!("see https://example.test/?token=abc");
    let mut session = far("SKIFF1", &json!([odd]));
    session["address"] = json!("X\n<2>forged");
    let mut said = Said::default();
    let _ = said.heard(&whole(&session));
    assert_eq!(
        said.news(),
        [
            "a to-do whose id is no plain name of QEST-1-REEF, said by a session that goes by no \
          address on another machine, is listed"
        ],
        "an id that is words and an address that is none are never said"
    );
    let mut lines = 1;
    for round in 0..40 {
        let session = far(
            &format!("YAWL{round:02}"),
            &items(round * 16..round * 16 + 16),
        );
        let _ = said.heard(&whole(&session));
        lines += said.news().len();
    }
    assert_eq!(
        (
            lines,
            said.told()
                .iter()
                .filter(|line| line.contains("512 lines"))
                .count()
        ),
        (512, 1),
        "512 lines a run, and then one that says no more are told"
    );
}

#[test]
fn his_done_rests_only_for_one_whose_session_has_ended() {
    let owner =
        |state: &str| json!({"owner": {"address": "SKIFF1", "session": "s", "state": state}});
    assert_eq!(
        ["unheard", "ended", "running"].map(|state| crate::acts::sayer(&owner(state)).gone),
        [false, true, false],
        "one not heard may still be reached, so a done owed it is sent as to any"
    );
}
