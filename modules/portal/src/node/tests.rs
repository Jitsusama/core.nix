//! The cases of `../node.rs`, kept apart from that file for its
//! length: where a realm's node listens and what is refused of one
//! named wrongly, a look said seen, a line of the machine's own,
//! and a refusal's reason.

use std::path::Path;

use super::*;

fn named(socket: Option<&str>, realm: Option<&str>) -> Named {
    Named {
        socket: socket.map(str::to_owned),
        realm: realm.map(str::to_owned),
        runtime: Some(PathBuf::from("/run/user/1000")),
        state: None,
    }
}

/// A steer of his for MIRROR as the node is asked it: the surface
/// that asks is said beside the steer, never among its words.
fn his(steer: &Value) -> Value {
    json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": steer, "surface": "portal"})
}

#[test]
fn an_answer_goes_with_a_talk_the_node_takes_the_name_of() {
    let ask = json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": {"act": "answer"}});
    let named = with_talk(ask, "portal-9-8-7");
    let whole = json!({"id": 2, "ask": "steer", "address": "MIRROR",
        "steer": {"act": "answer", "id": "portal-9-8-7"}});
    assert_eq!(named, whole, "the talk is the steer's own");
    // The longest name it can come to is one the node takes, and
    // each of its parts tells two apart.
    let longest = talk_named(i64::MIN, u32::MAX, u64::MAX);
    let fits = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
    assert!(longest.chars().all(fits), "the node refuses {longest}");
    assert!(
        longest.len() <= 64,
        "the node refuses one as long as {longest}"
    );
    let one = talk_named(5, 6, 7);
    assert_eq!(
        one, "portal-5-6-7",
        "named by the time, the process and the count"
    );
    for other in [
        talk_named(4, 6, 7),
        talk_named(5, 9, 7),
        talk_named(5, 6, 8),
    ] {
        assert_ne!(one, other, "two answers went with one talk");
    }
}

#[test]
fn having_seen_a_look_is_the_steer_his_launcher_s_answer_is() {
    let answer = Answer {
        address: "mirror".to_owned(),
        names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
        raised: Some(3),
        picked: None,
    };
    let asked = seeing(&answer, 1_796_731_200);
    let steer = json!({"act": "answer", "want": "look@2026-12-08T11:00:00.000Z",
        "from": "joel", "at": "2026-12-08T12:00:00.000Z", "value": "seen", "raised": 3});
    let whole = his(&steer);
    assert_eq!(asked, whole, "his window is said to ask it");
    // A want its session doesn't count names no raising.
    let uncounted = Answer {
        raised: None,
        ..answer
    };
    let steer = &seeing(&uncounted, 0)["steer"];
    assert_eq!(steer.get("raised"), None, "{steer}");
    // A look no want stands behind is named by its id, in the
    // want's place, with the raising its presence says.
    let stood = Answer {
        names: Names::Look("L7".to_owned()),
        raised: Some(0),
        ..uncounted.clone()
    };
    let steer = json!({"act": "answer", "look": "L7", "from": "joel",
        "at": "2026-12-08T12:00:00.000Z", "value": "seen", "raised": 0});
    let whole = his(&steer);
    assert_eq!(seeing(&stood, 1_796_731_200), whole);
    // A node that isn't there is said, never taken as told.
    let nowhere = Node {
        socket: PathBuf::from("/nonexistent/portal-test.sock"),
        realm: None,
    };
    let went = saw(&nowhere, &uncounted, 0);
    assert_eq!(went, Err("the node didn't answer".to_owned()));
}

#[test]
fn his_own_words_are_the_steer_s_other_and_never_its_value() {
    let words = crate::looks::answer::Pick::Words("wait for the tide".to_owned());
    let answer = Answer {
        address: "mirror".to_owned(),
        names: Names::Want("question@2026-12-08T11:00:00.000Z".to_owned()),
        raised: Some(3),
        picked: Some(Box::new(words)),
    };
    let steer = json!({"act": "answer", "want": "question@2026-12-08T11:00:00.000Z",
        "from": "joel", "at": "2026-12-08T12:00:00.000Z", "raised": 3,
        "other": "wait for the tide"});
    let whole = his(&steer);
    let asked = seeing(&answer, 1_796_731_200);
    assert_eq!(asked, whole, "as his launcher says them");
}

#[test]
fn an_approval_s_answer_the_node_is_left_to_take_names_its_want_as_any_does() {
    let (value, label) = ("yes-1f0c".to_owned(), "Push It".to_owned());
    let answer = Answer {
        address: "mirror".to_owned(),
        names: Names::Approval("approval@2026-12-08T11:00:00.000Z".to_owned()),
        raised: Some(4),
        picked: Some(Box::new(crate::looks::answer::Pick::Choice {
            value,
            label,
        })),
    };
    let steer = json!({"act": "answer", "want": "approval@2026-12-08T11:00:00.000Z",
        "from": "joel", "at": "2026-12-08T12:00:00.000Z", "raised": 4, "value": "yes-1f0c"});
    let whole = his(&steer);
    assert_eq!(seeing(&answer, 1_796_731_200), whole);
}

#[test]
fn a_line_of_the_machine_s_own_is_a_steer_from_the_machine_to_one_address() {
    let line = "His press opened nothing of \"The plan\".";
    let steer = json!({"at": "2026-12-08T12:00:00.000Z", "from": "machine", "text": line});
    let whole = json!({"id": 2, "ask": "steer", "address": "MIRROR", "steer": steer});
    // No surface of his asks it: the line is the machine's own.
    let asked = telling("mirror", line, 1_796_731_200);
    assert_eq!(asked, whole, "the ask, which names no surface");
    // A node that isn't there is said, never taken as told.
    let nowhere = Node {
        socket: PathBuf::from("/nonexistent/portal-test.sock"),
        realm: None,
    };
    let unanswered = Err("the node didn't answer".to_owned());
    assert_eq!(told(&nowhere, "MIRROR", line, 0), unanswered, "no node");
}

#[test]
fn a_refusal_is_said_by_its_message_its_words_or_its_code_and_never_its_json() {
    for (refused, said) in [
        (
            json!({"code": "refused", "message": "not yours to read"}),
            "not yours to read",
        ),
        (json!("the node is starting"), "the node is starting"),
        (json!({"code": "unknown-kind"}), "unknown-kind"),
        (json!({"detail": [1, 2]}), "no reason"),
        // Words that say nothing aren't the reason.
        (json!({"code": "refused", "message": ""}), "refused"),
        (json!({"code": " ", "message": " "}), "no reason"),
        (json!(""), "no reason"),
    ] {
        assert_eq!(reason(&refused), said, "the reason for {refused}");
    }
}

#[test]
fn a_realm_s_node_listens_under_the_runtime_folder() {
    let node = named(None, Some("work")).node().expect("a realm names it");
    assert_eq!(node.socket, Path::new("/run/user/1000/mycelium/work.sock"));
    assert_eq!(node.realm.as_deref(), Some("work"));
}

#[test]
fn no_runtime_folder_is_said_by_the_names_that_would_name_one() {
    let named = Named {
        realm: Some("work".to_owned()),
        ..Named::default()
    };
    let failure = named.node().expect_err("no folder holds its socket");
    assert_eq!(failure.code(), Exit::Config.code());
    let said = failure.json(false).to_string();
    assert!(
        said.contains("XDG_RUNTIME_DIR") && said.contains("portal --socket PATH CELL"),
        "the failure sends him to name a realm he has named: {said}"
    );
}

#[test]
fn a_line_to_type_names_the_program_as_it_was_started() {
    let then = |named: Named| {
        let refused = crate::called::started_by("ostiole", || named.node());
        refused.expect_err("nothing names its node").then
    };
    let folderless = Named {
        realm: Some("work".to_owned()),
        ..Named::default()
    };
    let socket = Some("ostiole --socket PATH CELL".to_owned());
    assert_eq!(then(folderless), socket, "with no runtime folder");
    let realm = Some("ostiole --realm REALM CELL".to_owned());
    assert_eq!(then(Named::default()), realm, "with no realm");
}

#[test]
fn a_socket_given_is_the_node_s_whatever_the_realm() {
    let node = named(Some("/tmp/node.sock"), None)
        .node()
        .expect("a socket names it");
    assert_eq!(node.socket, Path::new("/tmp/node.sock"));
    assert_eq!(node.realm, None);
}

#[test]
fn no_realm_and_a_realm_that_is_a_path_are_refused_as_configuration() {
    for realm in [None, Some("../elsewhere")] {
        let failure = named(None, realm).node().expect_err("nothing names a node");
        assert_eq!(failure.code(), Exit::Config.code());
    }
}

#[test]
fn a_node_that_isn_t_there_is_said_unavailable() {
    let node = Node {
        socket: PathBuf::from("/nowhere/at/all.sock"),
        realm: None,
    };
    let failure = cells(&node, |_| {}).expect_err("nothing listens there");
    assert_eq!(failure.code(), Exit::Unavailable.code());
}
