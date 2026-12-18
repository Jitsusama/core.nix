//! Skiff's node asks tern, the machine a carried session left, to
//! take the scratch that carry left there, by itself and once the
//! session's arrival file on skiff says it was laid whole: no
//! session and no client asks it.
//!
//! Skiff holds each arrival as its node does, a hold whose command
//! is the arrival's and a line of its own book that says tern
//! relayed it with the carry kept. Tern's link is a connection the
//! test holds that says by its words what it carries, so what a
//! case holds is what a link of any build would hear and say. That
//! an arrival is asked of nobody is told by the ask the link hears
//! in its place: asks go one at a time in the order of their
//! sessions' ids, so the first one heard is the first one made.

use tokio::io::Lines;
use tokio::net::unix::OwnedReadHalf;

use super::super::carried::heard;
use super::super::said_held::holds;
use super::*;

/// The hypha the sessions carried to skiff work on.
pub(super) const QUEST: &str = "QEST-20261115-HARBOR";

/// The session whose arrival the cases ask of.
pub(super) const HARBOUR: &str = "s-harbour";

/// A session whose arrival is asked of last, after every other a
/// case holds: what the link hears next is its ask where no other
/// was made.
pub(super) const LAST: &str = "s-zulu";

/// What the end of tern's link with skiff says as it opens its
/// `Carry` connection, of a build that carries the ask.
pub(super) fn terns_end() -> Value {
    json!({"Carry": {"machine": "tern", "settles": true, "settles_landed": true}})
}

/// What the end of a link from before the ask says as it opens.
fn terns_older_end() -> Value {
    json!({"Carry": {"machine": "tern", "settles": true}})
}

/// The hold skiff keeps the arrival of `session` in.
fn hold_of(session: &str) -> String {
    format!("h-{session}")
}

/// The line skiff's book keeps of the arrival of `session`: tern
/// relayed it over a link its key proved, and said it kept the
/// carry.
fn booked(session: &str) -> Value {
    let at = jiff::Timestamp::now().as_millisecond();
    json!({"at": at, "by": {"Agent": "fence"}, "started_by": "HARBOR", "machine": "skiff",
           "held": hold_of(session), "relayed_from": "tern", "relay_proven": true,
           "arrival_kept": true})
}

/// Skiff's node in `dir`, its book holding `lines`, with no socket
/// served. It reads tern as one of the person's own machines where
/// `own`, so that what a session wrote may be handed to it.
fn skiff_booking(dir: &Path, lines: &[Value], own: bool) -> Shared<Memory> {
    let socket = socket_in(dir);
    // Made as the node makes it, open to nobody else.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(socket.parent().expect("its folder"))
        .expect("the node's folder is made");
    let mut book = String::new();
    for line in lines {
        writeln!(book, "{line}").expect("a string takes a line");
    }
    fs::write(socket.with_file_name("starts.jsonl"), book).expect("a book");
    let mut node = skiff_unserved(dir);
    node.held = dir.join("held");
    // A machine that shares hyphae keeps their scratch folders.
    node.scratch = Some(socket.with_file_name("scratch"));
    if own {
        terns_the_persons_own(&node);
    }
    node
}

/// Has `node` read tern as one of the person's own machines: one a
/// link spoke of this run, that is no worker.
fn terns_the_persons_own(node: &Shared<Memory>) {
    (node.store.put_machine(&fenced("tern", &["remote"]))).expect("tern is kept");
    let now = jiff::Timestamp::now().as_millisecond();
    (node.store.mark_linked("tern", now)).expect("tern is heard this run");
}

/// Has skiff, in `dir`, hold the arrival of `session`, carried
/// there from `from`.
fn arrived_from(dir: &Path, session: &str, from: &str) {
    let done = crate::carry::Done {
        started_before: None,
        session: session.to_owned(),
    };
    let arrives = crate::carry::arriving(QUEST, from, "skiff", &done, None);
    let command: Vec<&str> = arrives.command.iter().map(String::as_str).collect();
    holds(dir, &hold_of(session), std::process::id(), &command);
}

/// Skiff's node in `dir`, holding the arrival of each of
/// `sessions` from tern as its own book says tern relayed it.
pub(super) fn skiff_landed_on(dir: &Path, sessions: &[&str]) -> Shared<Memory> {
    let lines: Vec<Value> = sessions.iter().map(|session| booked(session)).collect();
    let node = skiff_booking(dir, &lines, true);
    for session in sessions {
        arrived_from(dir, session, "tern");
    }
    node
}

/// Where the harness on skiff, in `dir`, writes the arrival file of
/// `session`, its folder made.
fn arrival_file(dir: &Path, session: &str) -> PathBuf {
    let scratch = socket_in(dir).with_file_name("scratch");
    let outbox = scratch.join(QUEST).join("handover").join("outbox");
    fs::create_dir_all(&outbox).expect("the outbox is made");
    outbox.join(format!("{session}.arrival.json"))
}

/// Writes `arrival` as the arrival file of `session` on skiff.
pub(super) fn arrival_says(dir: &Path, session: &str, arrival: &Value) {
    let file = arrival_file(dir, session);
    fs::write(file, arrival.to_string()).expect("the arrival is written");
}

/// An arrival that says it was laid whole, its `pass` telling one
/// writing of it from another.
pub(super) fn whole(pass: u64) -> Value {
    json!({"whole": true, "from": "tern", "files": 12, "pass": pass})
}

/// What tern answers that took the one entry of a scratch.
fn taken() -> Value {
    json!({"Ok": {"Settled": {
        "trees": [],
        "scratch_left": [{"path": "runs", "did": "let go", "bytes": 4096}],
        "let": 0,
    }}})
}

/// The ask tern's link hears next, which must be of `session` with
/// `arrival`: its number.
pub(super) async fn asked_of(
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
    session: &str,
    arrival: &Value,
) -> Value {
    let handed = heard(lines).await;
    assert_eq!(
        handed["asked"],
        json!({"SettleLanded": {"session": session, "arrival": arrival}}),
        "the next ask tern's link hears is of {session}'s scratch, with its arrival file"
    );
    handed["ask"].clone()
}

/// Waits until skiff's log says `line`.
pub(super) async fn logged(line: &str) {
    let said = || crate::lines::said().iter().any(|one| one == line);
    eventually(&format!("the log never said: {line}"), said).await;
}

/// Moves the clock this test's node reads on by `by`, which no
/// wait in it does.
pub(super) async fn later(by: Duration) {
    tokio::time::pause();
    tokio::time::advance(by).await;
    tokio::time::resume();
}

// A carried session's scratch stood on the machine it left until
// its hypha ended: that machine was never told what it sent was
// laid where the session landed. The landing's node reads the
// session's arrival file at its minute's look and, once it says
// whole, asks the machine left over their link, handing the file as
// it stands. A scratch taken is asked of no more, and a new writing
// of the file is handed as the first was.
#[tokio::test]
async fn a_landing_asks_the_machine_left_to_take_its_scratch_once_its_arrival_says_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_landed_on(dir.path(), &[HARBOUR, LAST]);
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    let first = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    says(&mut writing, &json!({"ask": first, "reply": taken()})).await;
    logged(
        "the scratch s-harbour's carry left on tern is taken, at ask 1: 1 entry let go \
         holding 4096 bytes, none kept",
    )
    .await;

    // Taken, so the next look asks of it no more: what the link
    // hears next is the ask of another arrival.
    arrival_says(dir.path(), LAST, &whole(1));
    node.settle_carries();
    let second = asked_of(&mut lines, LAST, &whole(1)).await;
    assert_eq!(
        (first, &second),
        (json!(0), &json!(1)),
        "two asks in all, one of each arrival"
    );
    says(&mut writing, &json!({"ask": second, "reply": taken()})).await;
    logged(
        "the scratch s-zulu's carry left on tern is taken, at ask 1: 1 entry let go holding \
         4096 bytes, none kept",
    )
    .await;

    // The session is carried there again and lands again: its file
    // is written anew, and that writing is handed.
    arrival_says(dir.path(), HARBOUR, &whole(2));
    node.settle_carries();
    let third = asked_of(&mut lines, HARBOUR, &whole(2)).await;
    assert_eq!(third, json!(2), "one more ask, of the new writing");
}

// The file is a session's to write, in a scratch a session writes:
// the node hands on only one that says `whole` as a truth, read as
// a plain file of its own reached through no link, an object of no
// more than an ask hands. Any other is asked of nobody.
#[tokio::test]
async fn an_arrival_that_says_no_whole_or_is_no_file_to_hand_is_asked_of_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unfit = ["s-a", "s-b", "s-c", "s-d", "s-e", "s-f", "s-g"];
    let mut sessions = unfit.to_vec();
    sessions.push(LAST);
    let node = skiff_landed_on(dir.path(), &sessions);
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    // Not whole yet, whole by a word that is no truth, no object,
    // no JSON, and one past what an ask hands.
    arrival_says(dir.path(), "s-a", &json!({"whole": false, "files": 3}));
    arrival_says(dir.path(), "s-b", &json!({"whole": "true"}));
    arrival_says(dir.path(), "s-c", &json!([{"whole": true}]));
    fs::write(arrival_file(dir.path(), "s-d"), "{\"whole\": true").expect("it is written");
    let mut heavy = whole(1);
    heavy["pad"] = json!("p".repeat(256 * 1024));
    arrival_says(dir.path(), "s-e", &heavy);
    // A link a session left where its file would be, to a file that
    // says whole: the node reads through none. And no file at all.
    let elsewhere = dir.path().join("elsewhere.json");
    fs::write(&elsewhere, whole(1).to_string()).expect("it is written");
    std::os::unix::fs::symlink(&elsewhere, arrival_file(dir.path(), "s-f"))
        .expect("the link is left");
    arrival_says(dir.path(), LAST, &whole(1));
    node.settle_carries();
    let first = asked_of(&mut lines, LAST, &whole(1)).await;
    assert_eq!(
        first,
        json!(0),
        "the first ask of all is of the one arrival fit to hand"
    );
}

// The machine asked is the one this node itself heard the session
// came from: an arrival is asked of only where its own book says
// that machine relayed it here and said it kept the carry. A hold
// whose command names a machine proves nothing, since whoever asks
// a start chooses its words.
#[tokio::test]
async fn a_landing_asks_only_of_an_arrival_its_own_book_says_the_machine_left_relayed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // One relayed from another machine than its hold's words name,
    // one whose relay said nothing of a carry kept, and one the book
    // holds no line of.
    let mut from_heron = booked("s-a");
    from_heron["relayed_from"] = json!("heron");
    let mut unkept = booked("s-b");
    unkept
        .as_object_mut()
        .expect("a line")
        .remove("arrival_kept");
    let node = skiff_booking(dir.path(), &[from_heron, unkept, booked(LAST)], true);
    for session in ["s-a", "s-b", "s-c", LAST] {
        arrived_from(dir.path(), session, "tern");
        arrival_says(dir.path(), session, &whole(1));
    }
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    node.settle_carries();
    let first = asked_of(&mut lines, LAST, &whole(1)).await;
    assert_eq!(
        first,
        json!(0),
        "the first ask of all is of the one arrival the book says tern relayed"
    );
}

// An ask that took no scratch is made again, since a harness's
// first run on a machine only lists what it would take: a minute
// on, then at twice the wait each time, and never at the next look
// alone. What the machine left said is in the log, cut to what a
// line holds.
#[tokio::test]
async fn an_ask_that_took_no_scratch_is_made_again_a_minute_on_then_at_twice_the_wait() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_landed_on(dir.path(), &[HARBOUR, LAST]);
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    let first = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    let lists = json!({"Ok": {"Settled": {
        "trees": [],
        "scratch_left": [
            {"path": "runs", "did": "listed", "bytes": 4096},
            {"path": "logs", "did": "let go", "bytes": 512},
        ],
        "let": 0,
    }}});
    says(&mut writing, &json!({"ask": first, "reply": lists})).await;
    logged(
        "the scratch s-harbour's carry left on tern isn't taken, at ask 1 of 16 at the most: \
         1 entry let go holding 512 bytes, 1 kept; the first kept: it said not why",
    )
    .await;

    // A minute on it is asked again, and refused.
    later(Duration::from_secs(61)).await;
    node.settle_carries();
    let second = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    let why = "tern doesn't see that session running on skiff now, so it takes none of its \
               scratch as skiff asks; it is asked again";
    says(&mut writing, &json!({"ask": second, "reply": {"Err": why}})).await;
    logged(&format!(
        "the scratch s-harbour's carry left on tern isn't taken, at ask 2 of 16 at the most: \
         {why}"
    ))
    .await;

    // Another minute on is half its wait: the look asks of another
    // arrival and not of it.
    later(Duration::from_secs(61)).await;
    arrival_says(dir.path(), LAST, &whole(1));
    node.settle_carries();
    let third = asked_of(&mut lines, LAST, &whole(1)).await;
    says(&mut writing, &json!({"ask": third, "reply": taken()})).await;
    logged(
        "the scratch s-zulu's carry left on tern is taken, at ask 1: 1 entry let go holding \
         4096 bytes, none kept",
    )
    .await;

    // And two minutes after its second ask, its third.
    later(Duration::from_secs(60)).await;
    node.settle_carries();
    let fourth = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    assert_eq!(
        (first, second, third, fourth),
        (json!(0), json!(1), json!(2), json!(3)),
        "four asks in all: three of the scratch not taken, at its waits, and one of another"
    );
}

// Sixteen asks are the most made of one writing of an arrival in a
// run of the node: a machine that never takes the scratch is asked
// no more, and the log says the scratch stays.
#[tokio::test]
async fn a_scratch_never_taken_is_asked_of_sixteen_times_and_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_landed_on(dir.path(), &[HARBOUR, LAST]);
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    let why = "tern's pi-carry took nothing of that scratch: its done file names another pass";
    for ask in 0..16 {
        node.settle_carries();
        let asked = asked_of(&mut lines, HARBOUR, &whole(1)).await;
        assert_eq!(asked, json!(ask), "each ask is one more of its scratch");
        says(&mut writing, &json!({"ask": asked, "reply": {"Err": why}})).await;
        let said = if ask == 15 {
            format!(
                "the scratch s-harbour's carry left on tern isn't taken at ask 16, the last \
                 this node makes of it, so it stays until its hypha ends: {why}"
            )
        } else {
            format!(
                "the scratch s-harbour's carry left on tern isn't taken, at ask {} of 16 at \
                 the most: {why}",
                ask + 1
            )
        };
        logged(&said).await;
        // Past the longest wait between two asks.
        later(Duration::from_secs(60 * 60 + 1)).await;
    }
    arrival_says(dir.path(), LAST, &whole(1));
    node.settle_carries();
    let last = asked_of(&mut lines, LAST, &whole(1)).await;
    assert_eq!(last, json!(16), "the seventeenth ask is of another arrival");
}

// A link begun before the ask never said it carries it, and a node
// or an end from before it does nothing of it: asking again over the
// same link would be refused the same, so such a scratch is asked of
// again only once another link reaches the machine left, however
// long that takes. The link from before is handed nothing.
#[tokio::test]
async fn a_link_or_a_machine_from_before_the_ask_is_asked_again_only_over_another_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_landed_on(dir.path(), &[HARBOUR, LAST]);
    let (_older, _its_writing) = carried(&node, &terns_older_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    logged(
        "the scratch s-harbour's carry left on tern isn't taken, at ask 1 of 16 at the most: \
         tern's link here is from before this ask, so tern was asked nothing and took no \
         scratch; it is asked again once that link is made afresh",
    )
    .await;

    // Another link, of a build that carries the ask, is handed it as
    // its first; the machine it reaches runs a node from before it.
    let (mut lines, mut writing) = carried(&node, &terns_end()).await;
    node.settle_carries();
    let first = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    assert_eq!(first, json!(0), "the first ask the new link hears");
    let before = "tern's node is from before this ask, so it took no scratch; it is asked \
                  again once that node starts on a build that holds the ask";
    says(
        &mut writing,
        &json!({"ask": first, "reply": {"Err": before}}),
    )
    .await;
    logged(&format!(
        "the scratch s-harbour's carry left on tern isn't taken, at ask 2 of 16 at the most: \
         {before}"
    ))
    .await;

    // Hours on, over the same link, it is asked of no more: the
    // look asks of another arrival.
    later(Duration::from_secs(3 * 60 * 60)).await;
    arrival_says(dir.path(), LAST, &whole(1));
    node.settle_carries();
    let second = asked_of(&mut lines, LAST, &whole(1)).await;
    assert_eq!(second, json!(1), "the next ask is of another arrival");
    says(&mut writing, &json!({"ask": second, "reply": taken()})).await;
    logged(
        "the scratch s-zulu's carry left on tern is taken, at ask 1: 1 entry let go holding \
         4096 bytes, none kept",
    )
    .await;

    // The link is made anew, and it is asked of at once.
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    node.settle_carries();
    let again = asked_of(&mut lines, HARBOUR, &whole(1)).await;
    assert_eq!(again, json!(0), "the first ask the link made anew hears");
}

// The arrival file is a session's words. From a machine nothing
// made, to one that is none of the person's own, it goes only where
// the judge of what a carry takes there passes that session, and
// this one is shown on no hypha: nothing is asked, and the log says
// so. Once the machine left is read as the person's own, a new
// writing of the file is the first ask its link hears.
#[tokio::test]
async fn an_arrival_that_may_not_leave_this_machine_is_asked_taken_of_no_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = skiff_booking(dir.path(), &[booked(HARBOUR)], false);
    arrived_from(dir.path(), HARBOUR, "tern");
    let (mut lines, _writing) = carried(&node, &terns_end()).await;
    arrival_says(dir.path(), HARBOUR, &whole(1));
    node.settle_carries();
    logged(
        "the scratch s-harbour's carry left on tern is asked taken of no one: its arrival \
         file may not leave this machine, so that scratch stays until its hypha ends",
    )
    .await;
    terns_the_persons_own(&node);
    arrival_says(dir.path(), HARBOUR, &whole(2));
    node.settle_carries();
    let first = asked_of(&mut lines, HARBOUR, &whole(2)).await;
    assert_eq!(
        first,
        json!(0),
        "the first ask of all, so the writing that stayed was handed to no link"
    );
}
