//! A machine's own sessions, read of its own node. A node is told
//! another machine's sessions cut to what routing reads, so what
//! says whether one may be moved off its machine is whole there
//! alone: whoever would move one asks the node whose socket it
//! reaches for that machine's own sessions. The node says its own
//! cut to who each is, how it stands, kinds and instants, and asks
//! another machine for its own over the link that reaches it, once.
//! It is answered what that machine said, whole or not at all, or
//! why not in words that open with the machine's name.

use super::super::super::told_lost::lane_on;
use super::*;

/// The line that asks for the own sessions of `machine`.
fn of(machine: &str) -> Value {
    json!({"SessionsOn": {"machine": machine}})
}

/// What a node answers that says its own sessions are `sessions`.
fn saying(sessions: &Value) -> Value {
    json!({"Ok": {"SessionsOn": sessions}})
}

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries an ask of a
/// machine's own sessions.
fn terns_newer_end() -> Value {
    json!({"Carry": {"machine": "tern", "reopens": true, "sessions": true}})
}

/// Stands the session `id`, addressed `address`, as one of skiff's
/// own that runs, its presence saying `more` besides.
fn runs_here(store: &Memory, id: &str, address: &str, more: &Value) {
    let mut says = json!({"session": id, "addresses": [address], "groups": [],
                          "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()}});
    for (key, said) in more.as_object().into_iter().flatten() {
        says[key] = said.clone();
    }
    store.start_here(id, says, true);
}

// A session holding a question of the person's was to be moved by a
// program whose node read it cut: nothing there said the question
// stood, that a terminal was joined to it, or when the person last
// spoke to it. Its own machine's node says those, and none of what
// the session wrote: not its title, what it works on, what it asked
// or why it refused a carry.
#[tokio::test]
async fn a_node_says_its_own_sessions_by_kinds_and_instants_and_none_of_their_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let whole = json!({
        "quest": "QEST-20261101-HARBOR", "driven": true, "busy": true,
        "title": "mending the harbour wall", "worksOn": "the tide tables",
        "terminal": {"driverId": "reed", "value": "7"},
        "spoken_at": "2026-12-16T07:00:00.250Z",
        "wanting": [
            {"kind": "question", "forPerson": true, "said": "which pier first?"},
            {"kind": "note", "said": "low water at six"},
        ],
        "wants": {"kind": "question", "since": "2026-12-16T06:59:00Z",
                  "said": "which pier first?", "asked": "Which pier first?\nThe east one leaks."},
        "toDos": [{"quest": "QEST-20261101-HARBOR", "id": "t-01", "done": "person",
                   "title": "say which pier first", "why": "the east one leaks",
                   "minutes": 5, "ready": true, "said": 2, "steps": ["walk the pier"]},
                  {"quest": "QEST-20261101-HARBOR", "id": "t-02", "done": "check"}],
        "carry": {"to": "tern", "at": "2026-12-16T06:00:00.000Z", "state": "refused",
                  "since": "2026-12-16T06:00:01.000Z",
                  "why": "a command of its own is out: the survey of the shoals"},
    });
    runs_here(&store, "0a01", "OAR001", &whole);
    runs_here(&store, "0a03", "OAR003", &json!({}));
    lane_on(&store, ("0b01", "REEF01"), ("tern", "5e5f0b01"), 1);
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let ask = of(&skiff.machine);
    let (answer, handed) = asked(&skiff, &mut link, &ask, &saying(&json!([]))).await;

    let wants = json!({"kind": "question", "since": "2026-12-16T06:59:00Z"});
    let said = json!([
        {"id": "0a01", "address": "OAR001", "machine": "skiff",
         "quest": "QEST-20261101-HARBOR", "state": "busy", "window": true, "wants": wants,
         "presence": {
             "addresses": ["OAR001"], "state": "listening", "busy": true, "driven": true,
             "spoken_at": "2026-12-16T07:00:00.25Z",
             "wanting": [{"kind": "question", "forPerson": true}, {"kind": "note"}],
             "wants": wants,
             "toDos": [{"quest": "QEST-20261101-HARBOR", "id": "t-01", "done": "person"},
                       {"quest": "QEST-20261101-HARBOR", "id": "t-02", "done": "check"}],
             "carry": {"to": "tern", "at": "2026-12-16T06:00:00Z", "state": "refused",
                       "since": "2026-12-16T06:00:01Z"},
         }},
        {"id": "0a03", "address": "OAR003", "machine": "skiff", "state": "idle",
         "presence": {"addresses": ["OAR003"], "state": "listening", "busy": false}},
    ]);
    assert_eq!(
        answer,
        saying(&said),
        "its own two, each by who it is, how it stands, kinds and instants; tern's lane not \
         among them, and a key its presence doesn't say left out"
    );
    let written = answer.to_string();
    for words in ["harbour", "tide", "pier", "leaks", "low water", "shoals"] {
        assert!(
            !written.contains(words),
            "nothing a session wrote is said, and {words:?} is: {written}"
        );
    }
    assert_eq!(handed, None, "no link is asked of this machine's own");
}

// Whoever judges a session by what its presence says reads one that
// says nothing of when the person spoke, or of what stands to them,
// apart from one that says it in a shape nobody takes: the first is
// nobody and nothing, the second may be anybody and anything. So
// the node says the second as `unread`, and never leaves it out.
#[tokio::test]
async fn what_a_presence_says_in_no_shape_a_reader_takes_is_said_unread_and_never_left_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let odd = json!({"spoken_at": "yesterday at noon", "wanting": "everything it has",
                     "toDos": {"quest": "QEST-20261101-HARBOR"},
                     "carry": {"to": "tern", "state": "pondering",
                               "at": "2026-12-16T06:00:00Z", "since": "2026-12-16T06:00:00Z"}});
    runs_here(&store, "0a02", "OAR002", &odd);
    let entry = json!({"wanting": [{"kind": "question", "forPerson": true}, "and a note"],
                       "toDos": [{"quest": "QEST-20261101-HARBOR", "id": "t-01",
                                  "done": "its person\nor a check"}]});
    runs_here(&store, "0a04", "OAR004", &entry);
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let ask = of(&skiff.machine);
    let (answer, _) = asked(&skiff, &mut link, &ask, &saying(&json!([]))).await;

    let said = &answer["Ok"]["SessionsOn"];
    assert_eq!(
        said[0]["presence"],
        json!({"addresses": ["OAR002"], "state": "listening", "busy": false,
               "spoken_at": "unread", "wanting": "unread", "toDos": "unread"}),
        "a time that names no instant and a list that is none are each said unread, and a \
         carry in a state no reader knows is no carry said: {answer}"
    );
    assert_eq!(
        said[1]["presence"]["toDos"],
        json!("unread"),
        "to-dos one of which says how it is done in no word are unread whole: {answer}"
    );
    assert_eq!(
        said[1]["presence"]["wanting"],
        json!("unread"),
        "a list holding what is no entry is unread whole: {answer}"
    );
}

// The program that empties a machine runs where its node is, and
// the sessions it would move are on another machine. The node asks
// that machine over the link reaching it and passes on what it
// said, each session under the name the machine was asked by.
#[tokio::test]
async fn another_machines_own_sessions_are_asked_over_its_link_and_passed_on_under_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let one = |machine: &str| {
        json!({"id": "0b01", "address": "REEF01", "machine": machine, "state": "idle",
               "window": true, "quest": "QEST-20261101-HARBOR",
               "presence": {"addresses": ["REEF01"], "driven": false,
                            "wanting": [{"kind": "approval", "forPerson": true}],
                            "wants": "unread", "spoken_at": "2026-12-16T07:00:00Z"}})
    };
    let there = saying(&json!([one("tern.as-it-calls-itself")]));
    let (answer, handed) = asked(&skiff, &mut link, &of("tern"), &there).await;

    assert_eq!(
        answer,
        saying(&json!([one("tern")])),
        "what tern said of its own, each word of it, as tern's by the name it was asked by"
    );
    assert_eq!(
        handed,
        Some(json!("Sessions")),
        "tern is asked over its link"
    );
    assert!(handed_nothing(&mut link.0).await, "and it is asked once");
}

// An emptying that can't read a machine's sessions moves none of
// them, so each way the node can't read them is said by the
// machine's name: a machine no link reaches, one at rest among
// them, is not dialled, and a link from before the ask is handed
// nothing it can't read.
#[tokio::test]
async fn a_machine_that_cant_be_asked_of_its_sessions_is_refused_by_name_and_not_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_end()).await;
    rests(&skiff, "heron");

    for machine in ["wren", "heron"] {
        let (answer, handed) = asked(&skiff, &mut link, &of(machine), &saying(&json!([]))).await;
        assert_eq!(
            refused(&answer),
            format!(
                "{machine} is reached by no link here now and none is dialled for this, so \
                 its sessions are unread and an emptying leaves it as it is; ask again once \
                 `mycelium machines` says a link reaches it"
            ),
            "refused by its name, saying what to do: {answer}"
        );
        assert_eq!(handed, None, "tern's link is asked nothing");
    }
    assert!(
        skiff.at_rest.of_machine("heron").is_some(),
        "heron rests yet: the ask dialled nothing"
    );

    let (answer, handed) = asked(&skiff, &mut link, &of("tern"), &saying(&json!([]))).await;
    assert_eq!(
        answer,
        saying(&json!("older")),
        "a link that never said it carries the ask is said in the list's place: {answer}"
    );
    assert_eq!(handed, None, "and is handed nothing it can't read");
}

// A machine whose node is from before the ask was asked nothing
// and said nothing of a session. What empties machines judges such
// a machine by another list, and one that refused by none, so it
// tells the two by the answer's shape and never by a refusal's
// words: the node says `older` in the list's place, whether the
// machine's end of the link says so in the same shape or this
// machine's end says that end never said it hands the ask on.
#[tokio::test]
async fn a_machine_whose_node_is_from_before_the_ask_is_said_older_in_the_lists_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let said = [
        saying(&json!("older")),
        json!({"Err": "tern's mycelium is too old to answer of its own sessions"}),
    ];
    for older in said {
        let (answer, handed) = asked(&skiff, &mut link, &of("tern"), &older).await;
        assert_eq!(
            answer,
            saying(&json!("older")),
            "said in the list's place, as no refusal, where its link answers {older}"
        );
        assert!(handed.is_some(), "its link was asked");
    }
}

// What comes back was chosen word by word on the other machine,
// and whoever asked moves sessions by it. Words shaped as no node
// says them, more sessions than an answer says, an answer to
// something else and that machine's own refusal each pass on
// nothing it said of a session.
#[tokio::test]
async fn what_another_machine_answers_out_of_shape_passes_on_nothing_of_its_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let one = |id: &str, more: Value| {
        let mut one = json!({"id": id, "address": "REEF01", "machine": "tern", "state": "idle"});
        for (key, said) in more.as_object().into_iter().flatten() {
            one[key] = said.clone();
        }
        one
    };
    let steers = one("0b\u{1b}[2J", json!({}));
    let long = one("0b02", json!({"quest": "Q".repeat(129)}));
    let untimed = one("0b03", json!({"presence": {"spoken_at": "at noon"}}));
    let worded = one(
        "0b04",
        json!({"presence": {"wanting": [{"kind": "a question\nof many words"}]}}),
    );
    let many: Vec<Value> = (0..513)
        .map(|n| one(&format!("0c{n:04}"), json!({})))
        .collect();
    let shaped = "tern answered of its own sessions in words shaped as no node says them";
    let answers = [
        (saying(&json!([steers])), shaped),
        (saying(&json!([long])), shaped),
        (saying(&json!([untimed])), shaped),
        (saying(&json!([worded])), shaped),
        (saying(&json!(many)), shaped),
        (
            json!({"Ok": "Carrying"}),
            "tern answered an ask of its own sessions with an answer to something else",
        ),
        (
            json!({"Err": "nothing proved who\u{1b}[2J asks"}),
            "tern answered nothing of its own sessions: nothing proved who [2J asks",
        ),
    ];
    for (reply, opens) in answers {
        let (answer, handed) = asked(&skiff, &mut link, &of("tern"), &reply).await;
        let why = refused(&answer);
        assert!(
            why.starts_with(opens) && why.contains("ask again"),
            "refused by its name, and what it said steers no terminal: {answer}"
        );
        assert!(handed.is_some(), "tern was asked");
    }
}

// A refusal is one line a person takes in, under 240 characters,
// and the machines here go by names of 34 letters at the longest.
// What a machine or its link said is passed on whole where it
// fits, as each of the words an end of this build answers does
// under names of 16 letters, and cut where it doesn't, as under
// the longest names, with the way to go on kept after it.
#[tokio::test]
async fn what_a_machine_said_is_passed_on_in_a_refusal_under_240_characters() {
    for letters in [16, 34] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let asked_as = format!("heron-{}", "a".repeat(letters - 6));
        let there = format!("wren-{}", "b".repeat(letters - 5));
        assert_eq!(
            (asked_as.len(), there.len()),
            (letters, letters),
            "two names of {letters} letters"
        );
        let end = json!({"Carry": {"machine": asked_as, "reopens": true, "sessions": true}});
        let (skiff, mut link) = skiff_linked(dir.path(), &store, &end).await;
        let opens = format!("{asked_as} answered nothing of its own sessions: ");
        let way = format!("; ask again, or ask on {asked_as} itself");

        let answered = [
            format!(
                "{there} says of its own sessions only over a link something proved the \
                 other end of, which this one isn't"
            ),
            format!(
                "{there} says of its own sessions to a worker only where it declares \
                 itself one; ask on {there} itself"
            ),
            format!(
                "{there} answers one ask of its own sessions at a time over a link, and \
                 one is with its node; ask again"
            ),
            format!("{there} runs beside no node to ask of its own sessions"),
            format!(
                "{there}'s answer of its own sessions is past what a link answers in one \
                 line, so none of it is said"
            ),
            format!(
                "{there}'s node answered an ask of its own sessions with an answer to \
                 something else, so none of it is said"
            ),
            format!("{there} went on {}", "and on ".repeat(200)),
        ];
        for said in answered {
            let reply = json!({"Err": said});
            let (answer, _) = asked(&skiff, &mut link, &of(&asked_as), &reply).await;
            let why = refused(&answer);
            assert!(
                why.chars().count() < 240,
                "under 240 with names of {letters} letters: {}",
                why.chars().count()
            );
            let whole = format!("{opens}{said}{way}");
            if whole.chars().count() < 240 {
                assert_eq!(
                    why, whole,
                    "what fits is passed on whole, after the name it was asked by"
                );
                continue;
            }
            assert!(
                letters == 34 || said.contains(" went on "),
                "names of 16 letters cut none an end of this build answers: {said}"
            );
            assert!(
                why.starts_with(&format!("{opens}{there}"))
                    && why.ends_with(&format!(" (cut short){way}")),
                "words past what fits are cut, said so, and the way to go on kept: {why}"
            );
        }
    }
}

// A program that reads a machine's sessions each second would keep
// its asks waiting on the link at once. One ask of a machine's
// sessions is out at a time: a second is refused while it is, and
// asked once it is answered.
#[tokio::test]
async fn a_second_ask_of_a_machines_sessions_is_refused_while_one_is_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, mut link) = skiff_linked(dir.path(), &store, &terns_newer_end()).await;

    let mut one = at_socket(&skiff);
    said(&mut one.1, &of("tern")).await;
    let came = first(&mut one, &mut link).await;
    let none = saying(&json!([]));
    let (second, handed) = asked(&skiff, &mut link, &of("tern"), &none).await;
    assert_eq!(
        refused(&second),
        "tern is already asked of its sessions by this node, and one ask is out to a \
         machine at a time; ask again once that one is answered",
        "the second is refused by the machine's name while the first is out: {second}"
    );
    assert_eq!(handed, None, "and the link is handed no second ask");

    let Came::Handed(out) = came else {
        panic!("the first was handed to tern's link: {came:?}");
    };
    said(&mut link.1, &replied(&out, &none)).await;
    assert_eq!(heard(&mut one.0).await, none, "the first is answered");
    let (answer, handed) = asked(&skiff, &mut link, &of("tern"), &none).await;
    assert_eq!(answer, none, "and the next is asked and answered");
    assert!(handed.is_some(), "over the link");
}
