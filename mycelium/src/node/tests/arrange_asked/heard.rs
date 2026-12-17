//! What a node keeps of an arrangement a link's end hands it at its
//! socket: one from its own process or the end of its link with the
//! machine that made it, kept as told with the machine that told it
//! where it takes the place of the one held, and any other refused
//! saying why, the name it was handed in and what is shown of why
//! held to their bounds; and one that says root's list declared it
//! kept from this node's maker alone.

use super::super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::super::sprout_said::surface::hearing;
use super::super::starter_said::ends_link_with;
use super::*;

/// The person's arrangement with wren for `harbour/tide`, in `state`,
/// made at `at` at a launcher on another of their machines, as that
/// machine's node tells it.
fn told(state: &str, at: jiff::Timestamp) -> Value {
    json!({"person": "person", "host": "harbour.example", "author": "wren",
        "repository": "harbour/tide", "paths": ["docs"], "mode": "post", "state": state,
        "by": "press", "surface": "launcher", "at": at})
}

/// `told` as a node keeps it once a link brought it from `machine`.
fn brought(mut told: Value, machine: &str) -> Arrangement {
    told["from"] = json!(machine);
    let read = serde_json::from_value(told.clone());
    read.unwrap_or_else(|error| panic!("{told} is no arrangement a link brought: {error}"))
}

/// The ask a link's end hands its node with `arrangement` as one
/// `from` told, as the socket reads it.
fn arranged(from: &str, arrangement: &Value) -> Request {
    let asked = json!({"Arranged": {"from": from, "arrangement": arrangement}});
    let read = serde_json::from_value(asked.clone());
    read.unwrap_or_else(|error| panic!("{asked} is no ask of this node's socket: {error}"))
}

/// What `skiff` answers `arrangement` handed it at its socket as one
/// `from` told, as its socket's asks are answered, a line each.
async fn handed_as(skiff: &Shared<Memory>, from: &str, arrangement: &Value) -> Reply {
    let answer = answered(skiff, Ok(arranged(from, arrangement)));
    let answer = tokio::time::timeout(PATIENCE, answer).await;
    match answer.expect("answered within the case's patience") {
        Answer::Ok(answer) => Ok(answer),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// What a node answers an arrangement handed it by an asker that is
/// no link's end it takes one from.
const NO_END: &str = "no arrangement is kept: an arrangement a link heard is handed this node \
                      only by a link's end in its own process or the end of its link with the \
                      machine that made it, never by another client of its socket";

// Any client could else arrange posts in the person's name with any
// author by saying a link heard it. From the node's own process, as
// a link it keeps there, it is kept as told, with the machine that
// told it, in the answer, the record and the file.
#[tokio::test]
async fn an_arrangement_a_link_heard_is_taken_from_a_links_end_alone_and_kept_with_its_machine() {
    let (mut skiff, dir, _dir) = proving(By::Person);
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(2);
    let said = told("stands", before);
    for client in [None, Some(1)] {
        skiff.client = client;
        let why = refused(&skiff, handed_as(&skiff, "osprey", &said).await);
        assert_eq!(why, NO_END, "asked by {client:?}");
    }
    skiff.client = i32::try_from(std::process::id()).ok();
    let with = brought(said.clone(), "osprey");
    assert_eq!(
        kept(handed_as(&skiff, "osprey", &said).await),
        with,
        "the node's own process, as a link it keeps there, is taken, the instant as told"
    );
    assert_eq!(
        held(&skiff),
        std::slice::from_ref(&with),
        "it is held, its machine with it"
    );
    let file = fs::read(dir.join("arrangements-work.json")).expect("the file reads");
    let listed: Value = serde_json::from_slice(&file).expect("it lists arrangements");
    assert_eq!(
        listed[0]["from"],
        json!("osprey"),
        "the file says which machine told it"
    );
    let earlier = told("ended", before - jiff::SignedDuration::from_secs(1));
    assert_eq!(
        kept(handed_as(&skiff, "osprey", &earlier).await),
        with,
        "one made before the one held is answered the one held"
    );
    assert_eq!(held(&skiff), [with], "and the one held stays");
}

// One a link brought is the other machine's to write: it is read as
// an arrangement is, whole or none, and each refusal says why to its
// last word, opening as every refusal of an arrangement does, with no
// more of why than 140 letters, so the whole is under 240.
#[tokio::test]
async fn an_arrangement_a_link_heard_that_this_node_cant_keep_is_refused_saying_why() {
    let (skiff, _, _dir) = hearing(proving(By::Person));
    let now = jiff::Timestamp::now();
    let with = |name: &str, value: Value| {
        let mut said = told("stands", now);
        said[name] = value;
        said
    };
    let mut more = told("stands", now);
    more[format!("until\u{2028}{}", "l".repeat(400))] = json!(1);
    let cut = format!(
        "what \"osprey\" told reads as no arrangement (unknown field `until {})",
        "l".repeat(119)
    );
    let cases = [
        (more, cut.as_str()),
        (
            json!("post"),
            "what \"osprey\" told reads as no arrangement (invalid type: string \"post\", \
             expected struct Arrangement)",
        ),
        (
            with("until", json!("2027-01-01T00:00:00Z")),
            "what \"osprey\" told reads as no arrangement (unknown field `until`, expected one \
             of `person`, `host`, `author`, `repository`, `paths`, `mode`, `state`, `by`, \
             `surface`, `at`, `from`)",
        ),
        (
            with("person", json!("wren")),
            "what \"osprey\" told is \"wren\"'s, and this node keeps its one person's alone",
        ),
        (
            told("stands", now + jiff::SignedDuration::from_hours(1)),
            "it says it was made more than 300 seconds past this node's clock; set the clock \
             of the machine it was made at, or this one's, and it is kept when told again",
        ),
    ];
    for (said, wanted) in cases {
        let why = refused(&skiff, handed_as(&skiff, "osprey", &said).await);
        assert_eq!(
            why,
            format!("no arrangement is kept: {wanted}"),
            "the refusal is said whole, to its last word"
        );
        assert!(why.len() < 240, "a refusal of {} letters", why.len());
    }
}

/// What a node answers an arrangement handed it in a name that is no
/// machine's.
const NO_MACHINE: &str = "no arrangement is kept: `from` names no machine: a machine's name \
                          is 1 to 255 letters, digits, `-`, `_` and `@`";

// The name is said back in a refusal and in the log, at any length
// and with any letter, until it is held to a machine's.
#[tokio::test]
async fn an_arrangement_handed_in_a_name_that_is_no_machines_is_refused_and_the_name_not_said() {
    let (mut skiff, _, _dir) = hearing(proving(By::Person));
    let said = told("stands", jiff::Timestamp::now());
    let long = "o".repeat(256);
    for from in ["", long.as_str(), "../osprey", "osprey\u{202e}"] {
        let answer = handed_as(&skiff, from, &said).await;
        assert_eq!(refused(&skiff, answer), NO_MACHINE, "handed as {from:?}");
    }
    let own = skiff.client.replace(1);
    let answer = handed_as(&skiff, &long, &said).await;
    assert_eq!(
        refused(&skiff, answer),
        NO_MACHINE,
        "a machine's name is judged before who hands the arrangement"
    );
    assert_eq!(
        crate::lines::said_holding(&long),
        Vec::<String>::new(),
        "so the log holds no line with the name"
    );
    skiff.client = own;
    let longest = "o".repeat(255);
    let answer = handed_as(&skiff, &longest, &said).await;
    assert_eq!(
        kept(answer),
        brought(said, &longest),
        "a name of 255 letters is a machine's"
    );
}

// What a link's end hands the node is answered apart from the node's
// plain answers, a bidding and an arrangement by the one that takes
// either, and the plain answers say so of both and keep nothing.
#[tokio::test]
async fn what_a_link_heard_is_answered_by_what_takes_it_and_never_by_the_nodes_plain_answers() {
    let (skiff, _, _dir) = hearing(proving(By::Person));
    let heard = arranged("osprey", &json!("post"));
    let bidden = json!({"Bidden": {"from": "osprey", "bidding": "post"}});
    let bidden: Request = serde_json::from_value(bidden).expect("a bidding handed reads");
    for plain in [heard, bidden] {
        assert_eq!(
            skiff.answer(plain.clone()),
            Err("answered by `of_a_link`".to_owned()),
            "the node's plain answers reach {plain:?}"
        );
    }
    assert!(held(&skiff).is_empty(), "a plain answer kept one");
}

/// Skiff, a machine in `dir` keeping of its maker what `keeps` says,
/// its arrangements kept in that folder, asked by the end of its link
/// with `linked`.
fn a_made_machine(dir: &Path, keeps: Keeps, linked: &str) -> Shared<Memory> {
    let (mut skiff, _) = a_machine(dir, keeps, false);
    skiff.arrangements = Arc::new(Arrangements::beside(&dir.join("carries.jsonl"), "work"));
    ends_link_with(&mut skiff, dir, linked);
    skiff
}

// The person arranges at the machine their worker machines are made
// from, which dials each: a worker machine's end of that link runs
// apart from its node, and the node takes what that end hands it as
// it takes a bidding from it, kept as that machine's. A machine
// beside is no place the person arranges from yet, whatever name its
// end hands one in.
#[tokio::test]
async fn an_arrangement_is_taken_from_the_end_of_a_nodes_link_with_its_maker_and_no_others() {
    let said = told("stands", jiff::Timestamp::now());
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = a_made_machine(dir.path(), Keeps::AsAWorker, MAKER);
    assert_eq!(
        kept(handed_as(&skiff, MAKER, &said).await),
        brought(said.clone(), MAKER),
        "the end of its link with its maker is taken from, and it is kept as the maker's"
    );
    for from in [BESIDE, MAKER] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = a_made_machine(dir.path(), Keeps::AsAWorker, BESIDE);
        let why = refused(&skiff, handed_as(&skiff, from, &said).await);
        assert_eq!(why, NO_END, "a machine beside's end that names {from}");
    }
}

// The list is laid on the machine the person's worker machines are
// made from, and goes one way: out to them. A worker machine that
// could tell its maker one so declared would post in the person's
// name, on every machine, for an author no list of theirs names.
#[tokio::test]
async fn one_that_says_roots_list_declared_it_is_kept_from_this_nodes_maker_alone() {
    let mut said = told("stands", jiff::Timestamp::now());
    said["by"] = json!("declared");
    said["surface"] = json!("root");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = a_made_machine(dir.path(), Keeps::AsAWorker, MAKER);
    assert_eq!(
        kept(handed_as(&skiff, MAKER, &said).await),
        brought(said.clone(), MAKER),
        "a worker machine keeps what its maker's list declared, as the maker's"
    );
    let (mut skiff, _, _dir) = proving(By::Person);
    skiff.client = i32::try_from(std::process::id()).ok();
    let why = refused(&skiff, handed_as(&skiff, "osprey", &said).await);
    let here = &skiff.machine;
    assert_eq!(
        why,
        format!(
            "{here} keeps no arrangement: osprey says root's list declared it, and one so \
             declared is kept only from the machine that made {here}; declare it in root's \
             list there"
        ),
        "a node no machine made, handed one by a link it keeps itself"
    );
    assert!(why.chars().count() < 240, "a refusal runs long: {why}");
    let mut every = told("stands", jiff::Timestamp::now());
    every["repository"] = json!("*");
    every["paths"] = json!([]);
    let why = refused(&skiff, handed_as(&skiff, "osprey", &every).await);
    assert_eq!(
        why,
        format!(
            "{here} keeps no arrangement: osprey tells one for every repository that no \
             list of root's declared; arrange it there for one repository"
        ),
        "one for every repository that says a press made it"
    );
    assert!(why.chars().count() < 240, "a refusal runs long: {why}");
}
