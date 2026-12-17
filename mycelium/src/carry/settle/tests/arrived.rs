//! What a node keeps of an arrival it saw, so one started afresh
//! settles a carry whose session was carried on before its day was up.

use super::*;

/// A node over `dir`, as one started afresh over the lines the last
/// kept: it has seen no session anywhere.
fn afresh(dir: &Path) -> Arc<Settler> {
    settler(dir, dir.join("pi-carry"), PATIENCE)
}

/// The line `node` keeps of `carry`, where it keeps one.
fn line_of(node: &Settler, carry: &Kept) -> Option<Value> {
    node.settled().expect("it reads").remove(&carry.id)
}

// A session carried from skiff to tern and on from tern to a third
// machine inside its day ran nowhere skiff's node, started since,
// ever saw it: its carry stood carrying for good, and its trees
// stayed on skiff. The node that saw it on tern keeps that it did.
#[test]
fn a_carry_seen_arrived_stands_arrived_to_a_node_started_since_though_carried_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let carry = carried(5);
    let saw = afresh(dir.path());
    assert_eq!(saw.stands(&carry, State::Arrived, None), State::Arrived);
    drop(saw);

    let since = afresh(dir.path());
    let said = line_of(&since, &carry);
    assert_eq!(
        since.stands(&carry, State::Carrying, said.as_ref()),
        State::Arrived,
        "its session runs on a third machine now, and the node before saw it on tern: {said:?}"
    );
    let said = said.expect("wanted a line of the arrival");
    assert_eq!(
        (&said["did"], &said["again"], said["at"].is_string()),
        (&json!("arrived"), &json!(true), true),
        "the line says the arrival was seen, when, and that pi-carry is asked yet: {said}"
    );
    assert_eq!(
        to_look_at(vec![carry], &since.settled().expect("it reads"), "skiff").len(),
        1,
        "and its carry is looked at still"
    );
}

// The line says only that the session was seen where it went: it is
// no answer of a settling, so it stands in no settling's way, and the
// day runs from the carry's order as it always did.
#[test]
fn a_carry_kept_as_arrived_is_settled_once_its_day_is_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (program, given) = stand_in(
        dir.path(),
        "echo '{\"kind\":\"settled\",\"session\":\"s-harbour\",\"let\":2}'",
    );
    let carry = carried(25);
    let saw = settler(dir.path(), program.clone(), PATIENCE);
    saw.stands(&carry, State::Arrived, None);
    drop(saw);

    let since = settler(dir.path(), program, PATIENCE);
    let said = line_of(&since, &carry).expect("wanted a line of the arrival");
    assert!(
        !stands_at(&said, jiff::Timestamp::now()),
        "a line of an arrival keeps no settling waiting: {said}"
    );
    let state = since.stands(&carry, State::Carrying, Some(&said));
    assert!(
        due(&carry, &state, "skiff", jiff::Timestamp::now()),
        "ordered over a day ago and seen arrived, it is due though it runs elsewhere: {state:?}"
    );
    let (told, kept) = mpsc::channel();
    assert!(
        since.settle(&carry, move |telling| told
            .send(telling)
            .expect("the test waits")),
        "so pi-carry is asked"
    );
    let telling = kept
        .recv_timeout(PATIENCE * 10)
        .expect("it is kept in time");
    assert_eq!(
        telling, None,
        "trees let go at the first ask are told to nobody"
    );
    assert_eq!(
        fs::read_to_string(given).expect("pi-carry was asked"),
        "settle QEST-20261115-HARBOR --session s-harbour\n"
    );
    let said = line_of(&since, &carry).expect("wanted its answer kept");
    assert_eq!(
        (&said["did"], &said["let"], &said["again"]),
        (&json!("settled"), &json!(2), &Value::Null),
        "what pi-carry answered stands in the arrival's place: {said}"
    );
    assert_eq!(
        crate::lines::said_holding("asking"),
        Vec::<String>::new(),
        "and the log says of no first ask that pi-carry is asked again"
    );
}

// Its session seen back on skiff, the trees are its own again: the
// line is kept for good, as one pi-carry held is, so a node started
// after that settles nothing of it either.
#[test]
fn a_carry_kept_as_arrived_is_kept_for_good_once_its_session_is_seen_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let carry = carried(5);
    let saw = afresh(dir.path());
    saw.stands(&carry, State::Arrived, None);
    let said = line_of(&saw, &carry);
    assert_eq!(saw.stands(&carry, State::Back, said.as_ref()), State::Back);
    drop(saw);

    let since = afresh(dir.path());
    let said = line_of(&since, &carry).expect("wanted a line of the carry seen back");
    assert_eq!(
        (&said["did"], &said["why"], &said["again"]),
        (
            &json!("kept"),
            &json!("its session came back to skiff"),
            &Value::Null
        ),
        "seen back, it is kept for good: {said}"
    );
    assert!(
        to_look_at(vec![carry], &since.settled().expect("it reads"), "skiff").is_empty(),
        "and looks at no more, so its trees stay"
    );
}

/// How many lines the file of `dir` holds.
fn lines_in(dir: &Path) -> usize {
    let kept = fs::read_to_string(dir.join("settles.jsonl"));
    kept.map_or(0, |kept| kept.lines().count())
}

// An arrival is kept once, at the first look that sees it with no
// line standing, and never over what a settling answered.
#[test]
fn an_arrival_is_kept_once_and_never_over_an_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = afresh(dir.path());
    let carry = carried(5);
    for look in 1..=3 {
        let said = line_of(&node, &carry);
        node.stands(&carry, State::Arrived, said.as_ref());
        assert_eq!(
            lines_in(dir.path()),
            1,
            "one line of the arrival after look {look}"
        );
    }

    let mut held = carried(30);
    held.line["session"] = json!("s-reef");
    held.id = format!("s-reef:{}", held.at);
    node.keep(&held.id, &Outcome::Held("a tree holds work".into()))
        .expect("its held line is kept");
    let said = line_of(&node, &held);
    node.stands(&held, State::Arrived, said.as_ref());
    let said = line_of(&node, &held).expect("wanted its answer kept");
    assert_eq!(
        (&said["did"], &said["why"], lines_in(dir.path())),
        (&json!("kept"), &json!("a tree holds work"), 2),
        "a carry pi-carry answered of keeps that answer: {said}"
    );

    // A look reads the lines before it judges each carry, and a
    // settling keeps its answer off the node's loop: the answer may be
    // kept between the two, so the look holds no line of that carry.
    let mut settled = carried(30);
    settled.line["session"] = json!("s-shoal");
    settled.id = format!("s-shoal:{}", settled.at);
    node.keep(&settled.id, &Outcome::Settled { let_go: 2 })
        .expect("its answer is kept");
    node.stands(&settled, State::Arrived, None);
    let said = line_of(&node, &settled).expect("wanted its answer kept");
    assert_eq!(
        (&said["did"], lines_in(dir.path())),
        (&json!("settled"), 3),
        "a look that read the lines before the answer keeps no arrival over it: {said}"
    );
}

// The arrival is kept on the node's loop, so a file that can't be
// written costs a look one try: the log says which carry and why,
// and the next look that sees the session there keeps it.
#[test]
fn an_arrival_that_cant_be_kept_is_said_and_kept_at_a_later_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = afresh(dir.path());
    let mut carry = carried(5);
    carry.line["address"] = json!("HARBOR");
    let file = dir.path().join("settles.jsonl");
    fs::create_dir(&file).expect("a folder stands where the lines go");
    assert_eq!(
        node.stands(&carry, State::Arrived, None),
        State::Arrived,
        "it stands arrived to this run all the same"
    );
    let said = crate::lines::said_holding("HARBOR");
    assert_eq!(said.len(), 1, "the log says it once a look: {said:?}");
    assert!(
        said[0].starts_with("HARBOR's carry, its session seen on tern, can't be kept as arrived (")
            && said[0].ends_with("); it is tried again at the next look"),
        "naming the carry, where it was seen and that it is tried again: {}",
        said[0]
    );

    fs::remove_dir(&file).expect("the folder goes");
    node.stands(&carry, State::Carrying, None);
    let said = line_of(&node, &carry).expect("wanted the arrival kept at the next look");
    assert_eq!(
        said["did"],
        json!("arrived"),
        "seen arrived by this run, it is kept though it runs elsewhere now: {said}"
    );
}

// A node from before `arrived` was a word finds it in a line it
// reads, where another build kept the lines, and in a carry's record
// told it by another machine's node. It reads neither for that word:
// a line of a carry is one judged arrived when it was kept, and a
// record's `settle` is kept as told. So it takes the carry as arrived
// though its session runs on a third machine, looks at it still, and
// shows and tells on the record whole. Held as what that build does
// by the reads it shares with this one.
#[test]
fn a_line_of_an_arrival_reads_as_any_line_where_arrived_is_no_word() {
    use crate::carry::kept::{self, Seen};
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut carry = carried(5);
    let at = jiff::Timestamp::now();
    let line = json!({"carry": carry.id, "did": "arrived", "again": true, "at": at.to_string()});
    fs::write(dir.path().join("settles.jsonl"), format!("{line}\n")).expect("the line is kept");

    let node = afresh(dir.path());
    let said = line_of(&node, &carry).expect("wanted the line read as one of the carry");
    assert_eq!(
        node.stands(&carry, State::Carrying, Some(&said)),
        State::Arrived,
        "a carry with a line was judged arrived when it was kept: {said}"
    );
    assert_eq!(
        to_look_at(
            vec![carry.clone()],
            &node.settled().expect("it reads"),
            "skiff"
        )
        .len(),
        1,
        "and a line with `again` leaves its carry looked at"
    );

    carry.line["settle"] = said.clone();
    let on_wren = Seen {
        runs_on: Some("wren".to_owned()),
        ..Seen::default()
    };
    assert_eq!(
        kept::judged(&carry, &on_wren, at),
        State::Arrived,
        "its record stands arrived though its session runs on a third machine"
    );
    assert_eq!(
        kept::fields(&carry, &State::Arrived)["settle"],
        said,
        "the record shows the line as it is"
    );
    let (heard, _) = kept::heard(&kept::told(&carry, None, true)).expect("wanted it heard");
    assert_eq!(
        heard.line["settle"], said,
        "and so does the record another machine's node hears of it"
    );
}
