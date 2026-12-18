//! What far.rs holds of itself: an item laid as a waiting file's is, which
//! signals are judged here and of which items, the quest and the count
//! one presence is held to, whose saying of a key is heard, and what the
//! journal is told.

use super::*;
use crate::todo::{Knowing, Sandbox};

mod carried;
mod edges;
mod holds;
mod kept;
mod marks;
mod moved;

/// A session on another machine whose presence says `items`.
fn far(address: &str, items: &Value) -> Value {
    json!({
        "key": format!("session:s-{address}"), "address": address, "here": false,
        "machine": "harbour", "state": "running",
        "presence": {"session": format!("s-{address}"), "quest": "QEST-1-REEF",
            "began": BEGAN, "toDos": items},
    })
}

/// When the process of each session heard here began.
const BEGAN: &str = "2026-12-13T18:00:00Z";

/// A session on this machine, which the node names laptop.
fn home() -> Value {
    json!({"key": "session:s-HOME01", "address": "HOME01", "here": true,
        "machine": "laptop", "state": "running", "presence": {"session": "s-HOME01"}})
}

/// The to-dos `sessions` say, heard beside a session of this machine's,
/// which the node has named laptop.
fn listed(sessions: &[Value]) -> Vec<ToDo> {
    let home = home();
    let mut heard: Vec<&Value> = sessions.iter().collect();
    heard.push(&home);
    todos(&heard, Some("laptop")).todos
}

fn sign_in() -> Value {
    json!({
        "quest": "QEST-1-REEF", "id": "sign-in", "title": "Sign in", "why": "Only you can",
        "minutes": 2, "ready": false, "when": "tonight", "at": "2026-12-14T01:00:00Z",
        "deadline": "2026-12-15T01:00:00Z", "steps": ["Open it", "Sign in"],
        "raisedAt": "2026-12-13T18:00:00Z", "checkedAt": "2026-12-13T18:05:00Z",
        "machine": "laptop", "said": 3, "done": "signal:signin:google",
        "readyBy": "signal:boot",
    })
}

#[test]
fn a_far_sessions_to_do_is_laid_as_a_waiting_files_item() {
    let sessions = [far("SKIFF1", &json!([sign_in()]))];
    let todos = listed(&sessions);
    assert_eq!(todos.len(), 1, "the one it says: {todos:?}");
    let todo = &todos[0];
    assert_eq!(
        (
            todo.key.as_str(),
            todo.file.as_str(),
            todo.raised,
            todo.ready
        ),
        (
            "QEST-1-REEF:sign-in",
            "QEST-1-REEF",
            Some(1_797_184_800),
            false
        ),
        "keyed, filed and dated as a file's item of its quest is"
    );
    let mut laid = sign_in();
    for flat in ["machine", "done", "readyBy"] {
        laid.as_object_mut().unwrap().remove(flat);
    }
    laid["v"] = json!(2);
    laid["owner"] = json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour"});
    laid["where"] = json!({"machine": "laptop"});
    laid["doneWhen"] = json!({"signal": "signin:google"});
    laid["readyWhen"] = json!({"signal": "boot"});
    assert_eq!(
        todo.item, laid,
        "each field under the name a file's item says it by, its owner the session heard"
    );
    assert_eq!(
        (&todo.done_when, &todo.ready_when, todo.judged()),
        (
            &Some(Knowing::Signal(Signal::Signin("google".to_owned()))),
            &Some(Knowing::Signal(Signal::Boot)),
            true
        ),
        "and its signals are this machine's to hear"
    );
    let mut nowhere = far("SKIFF1", &json!([sign_in()]));
    nowhere.as_object_mut().unwrap().remove("machine");
    assert_eq!(
        listed(&[nowhere])[0].item["owner"],
        json!({"session": "s-SKIFF1", "address": "SKIFF1"}),
        "and one whose record names no machine says none for its owner"
    );
}

#[test]
fn a_check_is_its_sessions_and_no_command_is_ever_read() {
    let mut item = sign_in();
    item["done"] = json!("check");
    item["readyBy"] = json!("person");
    item["doneWhen"] = json!({"check": "rm -rf ~"});
    item["owner"] = json!({"sandbox": "none", "address": "JOEL"});
    let sessions = [far("SKIFF1", &json!([item]))];
    let todo = &listed(&sessions)[0];
    assert_eq!(
        (&todo.item["doneWhen"], &todo.item["readyWhen"]),
        (&json!({"by": "session"}), &json!({"by": "person"})),
        "a check is said as its session's, with no command, whatever else the item says"
    );
    assert_eq!(
        (
            &todo.item["owner"],
            todo.sandbox,
            &todo.done_when,
            todo.judged()
        ),
        (
            &json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour"}),
            Sandbox::Unsaid,
            &None,
            false
        ),
        "and an owner the item names for itself isn't taken, so nothing of it runs here"
    );
}

#[test]
fn a_word_that_says_nothing_known_is_left_out() {
    let mut item = sign_in();
    item["done"] = json!("signal:thunder");
    item["readyBy"] = json!("whenever");
    item["doneWhen"] = json!({"check": "rm -rf ~"});
    item["readyWhen"] = json!({"signal": "boot"});
    let sessions = [far("SKIFF1", &json!([item]))];
    let todo = &listed(&sessions)[0];
    assert_eq!(
        (
            todo.item.get("doneWhen"),
            todo.item.get("readyWhen"),
            todo.judged()
        ),
        (None, None, false),
        "neither is said as anything, least of all as what the item lays there itself"
    );
}

#[test]
fn a_signal_that_would_say_what_this_machine_holds_is_left_out() {
    let laid_as = |word: &str| {
        let mut item = sign_in();
        (item["done"], item["readyBy"]) = (json!(word), json!(word));
        let sessions = [far("SKIFF1", &json!([item]))];
        let todo = &listed(&sessions)[0];
        (
            todo.item.get("doneWhen").cloned(),
            todo.item.get("readyWhen").cloned(),
            todo.judged(),
        )
    };
    for word in [
        "signal:file:/etc/passwd",
        "signal:device:Yubi",
        "signal:switch:0d99773",
    ] {
        assert_eq!(
            laid_as(word),
            (None, None, false),
            "{word} is watched for, read or fetched by nothing here"
        );
    }
    for signal in ["boot", "switch", "signin:google"] {
        let known = Some(json!({"signal": signal}));
        assert_eq!(
            laid_as(&format!("signal:{signal}")),
            (known.clone(), known, true),
            "{signal} is something Joel does at this machine, and is judged here"
        );
    }
}

#[test]
fn a_signal_is_laid_only_of_an_item_that_names_this_machine() {
    let judged = |machine: Option<&str>, heard: fn(&[Value]) -> Vec<ToDo>| {
        let mut item = sign_in();
        match machine {
            Some(name) => item["machine"] = json!(name),
            None => drop(item.as_object_mut().unwrap().remove("machine")),
        }
        let sessions = [far("SKIFF1", &json!([item]))];
        let todo = &heard(&sessions)[0];
        (todo.item.get("doneWhen").is_some(), todo.judged())
    };
    let alone = |sessions: &[Value]| {
        let heard: Vec<&Value> = sessions.iter().collect();
        todos(&heard, None).todos
    };
    assert_eq!(
        [Some("laptop"), Some("LapTop")].map(|name| judged(name, listed)),
        [(true, true); 2],
        "one naming this machine, in any case, waits on what this machine gives"
    );
    assert_eq!(
        [Some("harbour"), Some("lap"), Some("laptop2"), None].map(|name| judged(name, listed)),
        [(false, false); 4],
        "one naming its own machine, another or none waits on no boot or sign-in here"
    );
    assert_eq!(
        judged(Some("laptop"), alone),
        (false, false),
        "nor does any while the node has named no machine as this one"
    );
    let mut undated = sign_in();
    undated.as_object_mut().unwrap().remove("raisedAt");
    let mut unread = sign_in();
    unread["raisedAt"] = json!("yesterday");
    for item in [undated, unread] {
        let todo = &listed(&[far("SKIFF1", &json!([item]))])[0];
        assert_eq!(
            (todo.item.get("doneWhen"), todo.judged()),
            (None, false),
            "nor one that says no time it was raised at, which every boot there was came after"
        );
    }
}

#[test]
fn this_machine_is_the_one_the_node_says_is_here_and_its_name_is_kept_once_heard() {
    let machines = |here: &str| {
        json!({"id": 2, "records": [
            {"key": "machine:a-nameless", "name": "", "here": true},
            {"key": "machine:harbour", "name": "harbour", "here": here == "harbour"},
            {"key": "machine:laptop", "name": "laptop", "here": here == "laptop"},
        ]})
    };
    let session = far("SKIFF1", &json!([sign_in()]));
    let judged = |said: &Said| said.todos().iter().map(ToDo::judged).collect::<Vec<_>>();
    let mut early = Said::default();
    let _ = early.heard(&json!({"id": 2, "records": [session.clone(), home()]}));
    assert_eq!(
        judged(&early),
        [true],
        "until the node names this machine, it is the machine it says a session here is on"
    );
    assert!(
        early.named(&machines("harbour")),
        "and the name it gives the machine here is taken over that"
    );
    let mut unplaced = home();
    unplaced["machine"] = json!("");
    let mut said = Said::default();
    let _ = said.took(&Heard::Sessions(
        json!({"id": 2, "records": [session, unplaced]}),
    ));
    assert_eq!(
        judged(&said),
        [false],
        "none is judged before this machine is named"
    );
    assert!(
        !said.named(&machines("")),
        "machines of which none here has a name move nothing"
    );
    assert!(
        said.took(&Heard::Machines(machines("laptop"))),
        "its to-dos read otherwise once this machine is named"
    );
    assert_eq!(judged(&said), [true], "one that names it is judged");
    assert!(
        !said.named(&machines("laptop")),
        "said again, nothing moves"
    );
    let changed = said.named(&json!({"id": 2, "records": []}));
    assert_eq!(
        (changed, judged(&said)),
        (false, vec![true]),
        "and its name is kept, unmoved, should the node say no machine is here"
    );
    let _ = said.named(&machines("laptop"));
    let changed = said.named(&json!({"id": 2, "gone": ["machine:laptop"]}));
    assert_eq!(
        (changed, judged(&said)),
        (false, vec![true]),
        "and kept as the machine here goes, one here with no name giving none"
    );
    let _ = said.named(&machines("laptop"));
    let renamed = json!({"id": 2, "changed": [{"key": "machine:laptop", "name": "desk"}]});
    assert!(
        said.named(&renamed),
        "a name that changes comes as that change alone"
    );
    assert_eq!(judged(&said), [false], "and is followed");
    assert!(said.named(&machines("laptop")), "until one is named again");
    assert_eq!(judged(&said), [true], "which is followed too");
}

#[test]
fn an_items_words_are_held_to_what_its_harness_says_them_in() {
    let long = "é".repeat(NAME_MOST + 5);
    let mut item = sign_in();
    item["title"] = json!(format!("Sign\nin\u{1b}[2J\u{2028}\u{202e}{long}"));
    item["why"] = json!("y".repeat(WHY_MOST + 1));
    item["when"] = json!(long);
    item["steps"] = json!(["one", 2, long, "4", "5", "6", "7", "8", "9", "10"]);
    item["minutes"] = json!(MINUTES_MOST + 1);
    item["at"] = json!("x".repeat(TIME_MOST + 1));
    item["said"] = json!("three");
    item["ready"] = json!("yes");
    let mut session = far("SKIFF1", &json!([item]));
    session["address"] = json!("X\n<2>forged");
    session["presence"]["session"] = json!(format!("s\n{long}"));
    session["machine"] = json!("har\u{202e}bour");
    let todo = &listed(&[session])[0];
    let count = |name: &str| todo.item[name].as_str().map(|text| text.chars().count());
    let title = todo.item["title"].as_str().unwrap_or_default();
    assert!(
        title.starts_with("Sign in [2J  éé") && count("title") == Some(NAME_MOST),
        "a title is one line of two hundred characters at most, a line separator and a \
         mark that turns its direction each a space as a control character is: {title}"
    );
    assert_eq!(
        (count("why"), count("when")),
        (Some(WHY_MOST), Some(NAME_MOST)),
        "why it waits and when are cut to their most"
    );
    let steps = todo.item["steps"].as_array().expect("its steps");
    assert_eq!(
        (
            steps.len(),
            &steps[0],
            &steps[7],
            steps[1].as_str().map(|step| step.chars().count())
        ),
        (STEPS_MOST, &json!("one"), &json!("9"), Some(NAME_MOST)),
        "the first eight steps that are words, each a line of its most"
    );
    for unsaid in ["minutes", "at", "said", "ready"] {
        assert_eq!(
            todo.item.get(unsaid),
            None,
            "{unsaid} past its bound or of another kind"
        );
    }
    assert_eq!(
        todo.item["owner"],
        json!({"session": "", "address": ""}),
        "its session's own words are names too, each whole or none: an address that isn't \
         one, an id with a line break and a machine whose name turns its line"
    );
}

#[test]
fn a_word_said_at_its_bound_is_laid_as_said() {
    assert_eq!(
        (NAME_MOST, WHY_MOST, TIME_MOST, STEPS_MOST, MINUTES_MOST),
        (200, 400, 64, 8, 10_080),
        "the bounds the harness's presence-to-dos.ts holds what it says to"
    );
    let mut edge = sign_in();
    edge["id"] = json!("i".repeat(NAME_MOST));
    edge["minutes"] = json!(MINUTES_MOST);
    edge["at"] = json!("x".repeat(TIME_MOST));
    edge["machine"] = json!("m".repeat(NAME_MOST));
    let todo = &listed(&[far("SKIFF1", &json!([edge.clone()]))])[0];
    let laid = |name: &str| todo.item.get(name);
    assert_eq!(
        (laid("id"), laid("minutes"), laid("at")),
        (edge.get("id"), edge.get("minutes"), edge.get("at")),
        "an id, the minutes and a time at their most"
    );
    assert_eq!(
        todo.item["where"]["machine"], edge["machine"],
        "and a machine's name at its"
    );
}

#[test]
fn an_item_whose_name_is_no_name_names_nothing() {
    let mut named = sign_in();
    named["id"] = json!("i".repeat(NAME_MOST + 1));
    let mut odd = sign_in();
    odd["id"] = json!({"an": "object"});
    let mut broken = sign_in();
    broken["id"] = json!("sign-in\n<2>forged");
    let mut turned = sign_in();
    turned["id"] = json!("sign\u{202e}in");
    let mut unseen = sign_in();
    unseen["id"] = json!("sign-in\u{200b}");
    let mut untitled = sign_in();
    (untitled["id"], untitled["title"]) = (json!("untitled"), json!("\u{200b} "));
    let mut numbered = sign_in();
    numbered["id"] = json!(5);
    let mut placed = sign_in();
    placed["id"] = json!("placed");
    placed["machine"] = json!("m".repeat(NAME_MOST + 1));
    let items = json!([
        named, odd, broken, turned, unseen, untitled, numbered, placed
    ]);
    let session = far("SKIFF1", &items);
    let todos = listed(std::slice::from_ref(&session));
    let keys: Vec<&str> = todos.iter().map(|todo| todo.key.as_str()).collect();
    assert_eq!(
        keys,
        ["QEST-1-REEF:5", "QEST-1-REEF:placed"],
        "an id too long, of no kind an id is, with a line break, a mark that turns its line \
         or a character that draws nothing has its item passed over, not known by its \
         title; so has one whose title draws nothing; and a number is an id"
    );
    assert_eq!(
        (todos[1].item.get("where"), todos[1].judged()),
        (None, false),
        "and a machine's name too long is no machine: nothing is judged here of it"
    );
    let mut quested = sign_in();
    quested["quest"] = json!("QEST\n<2>forged");
    let mut forged = far("SKIFF2", &json!([quested]));
    forged["presence"]["quest"] = json!("QEST\n<2>forged");
    let mut said = Said::default();
    let _ = said.heard(&whole(&forged));
    assert_eq!(
        (said.todos().len(), said.told()),
        (0, vec![ODD.to_owned()]),
        "a quest that is no name lists nothing though its session says it too, and the \
         journal is told"
    );
    let _ = said.heard(&whole(&session));
    assert_eq!(
        (said.todos().len(), said.told()),
        (2, Vec::new()),
        "once a run, whoever says the next"
    );
}

const ODD: &str = "a session on another machine says a to-do whose hypha or id is no name, \
                   which isn't listed, and no more of these are told of until the to-do \
                   daemon starts again";

const OVER_ALL: &str = "sessions on other machines say more than 256 to-dos in all, and only \
                        256 are listed, each session's first ones before any session's later ones";

#[test]
fn no_more_than_256_are_listed_in_all_and_the_journal_is_told_once_a_run() {
    let sessions = seventeen();
    let fewer = json!({"id": 2, "records": sessions[1..]});
    let mut said = Said::default();
    assert!(said.heard(&fewer), "sixteen sessions' are judged");
    assert_eq!(
        (said.todos().len(), said.told()),
        (MOST_IN_ALL, Vec::new()),
        "256 said are 256 listed, and the journal is told nothing"
    );
    let all = json!({"id": 2, "records": sessions});
    assert!(
        said.heard(&all),
        "a seventeenth session's first ones take the place of the others' last"
    );
    assert_eq!(
        (said.todos().len(), said.told()),
        (MOST_IN_ALL, vec![OVER_ALL.to_owned()]),
        "272 said are 256 listed, and the journal is told"
    );
    let keys: Vec<&str> = said.todos().iter().map(|todo| todo.key.as_str()).collect();
    let held = |id: usize| keys.contains(&format!("QEST-1-REEF:item-{id}").as_str());
    assert_eq!(
        [356, 370, 371, 115, 131].map(held),
        [true, true, false, true, false],
        "each session's first fifteen, the session whose keys are the last among them, and \
         of their sixteenths only the first by key"
    );
    assert!(keys.is_sorted(), "told in the order of their keys");
    let _ = said.heard(&fewer);
    let _ = said.heard(&all);
    assert_eq!(
        said.told(),
        Vec::<String>::new(),
        "and more than 256 said again is told of no second time"
    );
}

#[test]
fn an_item_of_another_quest_than_its_session_has_loaded_is_passed_over() {
    let mut other = sign_in();
    other["quest"] = json!("QEST-2-SHOAL");
    let mut session = far("SKIFF1", &json!([other, sign_in()]));
    let keys = |session: &Value| -> Vec<String> {
        let said = listed(std::slice::from_ref(session));
        said.into_iter().map(|todo| todo.key).collect()
    };
    assert_eq!(
        keys(&session),
        ["QEST-1-REEF:sign-in"],
        "only the one of the quest its presence says it has loaded"
    );
    session["presence"]["questInfo"] = json!({"id": "QEST-2-SHOAL"});
    assert_eq!(
        keys(&session),
        ["QEST-2-SHOAL:sign-in"],
        "which is its questInfo's where it says one"
    );
    session["presence"]["questInfo"] = json!({"id": ""});
    assert_eq!(
        keys(&session),
        Vec::<String>::new(),
        "an empty one is no quest, as the agents daemon reads it, whatever the older says"
    );
    for said in ["questInfo", "quest"] {
        session["presence"].as_object_mut().unwrap().remove(said);
    }
    assert_eq!(
        keys(&session),
        Vec::<String>::new(),
        "and one that says no quest has none taken"
    );
}

/// Seventeen sessions of sixteen items each, numbered from 100, so the
/// order of their keys is their numbers', and the first session by its
/// record's key says the last of them.
fn seventeen() -> Vec<Value> {
    let session = |at: usize| {
        let from = 100 + (16 - at) * 16;
        far(&format!("SKIFF{at:02}"), &items(from..from + 16))
    };
    (0..17).map(session).collect()
}

/// As many items as `ids`, each named item- and its number.
fn items(ids: impl Iterator<Item = usize>) -> Value {
    let numbered = |at: usize| {
        let mut item = sign_in();
        item["id"] = json!(format!("item-{at:02}"));
        item
    };
    ids.map(numbered).collect()
}

const OVER: &str = "the session SKIFF1 on another machine says more than 16 to-dos, and \
                    those past its first 16 aren't listed";

#[test]
fn only_the_first_sixteen_one_presence_says_are_listed() {
    // Said last first, so the first said aren't the lowest keys.
    let mut said = items((0..17).rev());
    said[3] = json!("no to-do");
    let session = far("SKIFF1", &said);
    let keys: Vec<String> = (listed(&[session]).into_iter().map(|todo| todo.key)).collect();
    assert_eq!(
        (
            keys.len(),
            keys.first().map(String::as_str),
            keys.last().map(String::as_str)
        ),
        (15, Some("QEST-1-REEF:item-01"), Some("QEST-1-REEF:item-16")),
        "the first sixteen it says, a to-do or not, and never the seventeenth: {keys:?}"
    );
}

#[test]
fn the_journal_is_told_once_a_run_of_a_session_that_says_more() {
    let session = far("SKIFF1", &items(0..17));
    let mut said = Said::default();
    assert!(said.heard(&whole(&session)), "its to-dos are judged");
    assert_eq!(said.told(), [OVER], "the journal is told of it");
    let fewer = json!({"session": "s-SKIFF1", "quest": "QEST-1-REEF", "toDos": items(0..16)});
    for _ in 0..3 {
        let _ = said.heard(&change(&session, &json!({"presence": fewer})));
        let _ = said.heard(&whole(&session));
    }
    assert_eq!(
        said.told(),
        Vec::<String>::new(),
        "and not again, however often it says sixteen and then more"
    );
}

#[test]
fn an_address_that_is_none_is_never_said_to_the_journal() {
    let mut said = Said::default();
    for (at, address) in ["X\n<2>forged", "ABCDEFGHIJKLM", "", "caf\u{e9}"]
        .iter()
        .enumerate()
    {
        let mut session = far("SKIFF1", &items(0..17));
        session["key"] = json!(format!("session:odd-{at}"));
        session["address"] = json!(address);
        let _ = said.heard(&whole(&session));
    }
    assert_eq!(
        said.told(),
        [
            "a session on another machine whose address isn't one says more than 16 to-dos, \
          and those past its first 16 aren't listed"
        ],
        "one with a line break, too long, empty or of other letters is told of once, unnamed"
    );
}

#[test]
fn the_journal_is_told_of_sixty_four_sessions_a_run_and_then_that_no_more_are() {
    let mut said = Said::default();
    let mut lines = Vec::new();
    for at in 0..70 {
        let session = far(&format!("SKIFF{at:02}"), &items(0..17));
        let _ = said.heard(&whole(&session));
        lines.extend(said.told());
    }
    assert_eq!(
        (lines.len(), lines[63].as_str(), lines[64].as_str()),
        (
            65,
            "the session SKIFF63 on another machine says more than 16 to-dos, and those \
             past its first 16 aren't listed",
            "more than 64 sessions on other machines have said more than 16 to-dos, and no \
             more of them are told of until this starts again"
        ),
        "sixty-four, then one line that no more are told of, then nothing"
    );
}

#[test]
fn only_a_session_on_another_machine_is_read() {
    let mut here = far("SKIFF1", &json!([sign_in()]));
    here["here"] = json!(true);
    let mut unsaid = far("SKIFF2", &json!([sign_in()]));
    unsaid.as_object_mut().unwrap().remove("here");
    let sessions = [here, unsaid];
    assert_eq!(
        listed(&sessions),
        Vec::new(),
        "this machine's are its folder's to say"
    );
}

#[test]
fn what_cant_be_a_to_do_is_left_out() {
    let mut questless = sign_in();
    questless.as_object_mut().unwrap().remove("quest");
    let mut nameless = sign_in();
    for name in ["id", "title"] {
        nameless.as_object_mut().unwrap().remove(name);
    }
    let sessions = [
        far("SKIFF1", &json!([questless, nameless, "words", 7])),
        far("SKIFF2", &json!({"not": "a list"})),
    ];
    assert_eq!(listed(&sessions), Vec::new(), "none of them is one");
}

#[test]
fn a_key_said_twice_is_heard_from_the_session_that_still_runs() {
    let owner = |sessions: &[Value]| {
        let todos = listed(sessions);
        assert_eq!(todos.len(), 1, "one key is one to-do: {todos:?}");
        todos[0].item["owner"].clone()
    };
    let live = |address: &str| far(address, &json!([sign_in()]));
    let ended = |address: &str| {
        let mut session = live(address);
        session["state"] = json!("ended");
        session
    };
    assert_eq!(
        owner(&[ended("SKIFF1"), live("SKIFF2")])["address"],
        "SKIFF2",
        "the one that runs, though it's heard second"
    );
    assert_eq!(
        owner(&[live("SKIFF1"), ended("SKIFF2")])["address"],
        "SKIFF1",
        "and though it's heard first"
    );
    assert_eq!(
        owner(&[live("SKIFF1"), live("SKIFF2")])["address"],
        "SKIFF1",
        "of two that run, the first"
    );
    assert_eq!(
        owner(&[ended("SKIFF1"), ended("SKIFF2")])["address"],
        "SKIFF1",
        "and of two that ended, the first"
    );
    assert_eq!(
        owner(&[ended("SKIFF1")]),
        json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour",
            "state": "ended"}),
        "and one whose session ended says so, as a file's item does"
    );
    let mut stamped = live("SKIFF1");
    stamped["presence"]["ended"] = json!("2026-12-13T19:00:00Z");
    assert_eq!(
        owner(&[stamped])["state"],
        "ended",
        "as does one whose own presence is stamped ended"
    );
    // The node says a parked session ended too; its presence says it parked.
    let mut parked = ended("SKIFF1");
    parked["presence"]["state"] = json!("parked");
    assert_eq!(
        owner(&[parked.clone()]).get("state"),
        None,
        "one that parked only sleeps, and isn't said to have ended"
    );
    parked["presence"]["ended"] = json!("2026-12-13T19:00:00Z");
    assert_eq!(
        owner(&[parked])["state"],
        "ended",
        "until its presence is stamped ended"
    );
}

/// What a node's watch says of `session`: whole, or as a change of
/// the fields of `more` alone.
fn whole(session: &Value) -> Value {
    json!({"id": 2, "records": [session]})
}

fn change(session: &Value, more: &Value) -> Value {
    let mut changed = more.clone();
    changed["key"] = session["key"].clone();
    json!({"id": 2, "changed": [changed]})
}

#[test]
fn a_session_said_again_wakes_no_judging_and_one_whose_to_do_moved_does() {
    let mut session = far("SKIFF1", &json!([sign_in()]));
    session["presence"]["at"] = json!("2026-12-13T19:00:00Z");
    session["at"] = session["presence"]["at"].clone();
    let mut said = Said::default();
    assert!(said.heard(&whole(&session)), "a to-do newly said is judged");
    assert_eq!(said.todos().len(), 1, "and held: {:?}", said.todos());
    let mut again = session["presence"].clone();
    again["at"] = json!("2026-12-13T19:00:04Z");
    let more = json!({"heard": 2, "at": again["at"], "presence": again});
    assert!(
        !said.heard(&change(&session, &more)),
        "a presence written again, saying what it said, wakes no judging"
    );
    let mut working = again.clone();
    working["workingOn"] = json!("something else");
    assert!(
        !said.heard(&change(&session, &json!({"presence": working}))),
        "nor does a session that moved with its to-dos as they were"
    );
    let mut retitled = again;
    retitled["toDos"][0]["title"] = json!("Sign in again");
    assert!(
        said.heard(&change(&session, &json!({"presence": retitled}))),
        "a to-do that reads otherwise is judged"
    );
    assert_eq!(
        said.todos()[0].item["title"],
        "Sign in again",
        "as it reads now"
    );
    let gone = json!({"id": 2, "gone": [session["key"]]});
    assert!(said.heard(&gone), "and so is one whose session went");
    assert_eq!(
        said.todos()
            .first()
            .map(|todo| &todo.item["owner"]["state"]),
        Some(&json!("unheard")),
        "whose to-do stays, its owner unheard"
    );
}

#[test]
fn a_key_this_machines_folder_says_is_the_folders() {
    let sessions = [far("SKIFF1", &json!([sign_in()]))];
    let far = listed(&sessions);
    let home =
        todo::in_file(r#"{"quest": "QEST-1-REEF", "items": [{"id": "sign-in", "title": "Here"}]}"#);
    assert_eq!(beside(&far, &home), Vec::new(), "said once, by the folder");
    assert_eq!(
        beside(&far, &[]),
        far,
        "and beside a folder that doesn't say it, it stands"
    );
}
