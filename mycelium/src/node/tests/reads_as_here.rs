//! Whether a session on another machine reads a quest here as it would
//! here, as a link's end asks the node of the hold it runs in and the
//! session that hold holds: by the node's own book of starts and never
//! by a word of that machine's.

use serde_json::{Value, json};

use super::agent_machines::answers;
use super::*;

/// The worker machine the holds asked of are on.
pub(super) const TERN: &str = "tern";

/// What it says of a hold a start of its book began strict.
const STRICT: &str = "that hold was started strict";

/// A start asked now by `by`, as the book keeps one, with `more` of
/// its keys.
pub(super) fn asked_now(by: &Value, more: &Value) -> Value {
    asked_at(jiff::Timestamp::now().as_millisecond(), by, more)
}

/// A start asked at `at` by `by`, as the book keeps one, with
/// `more` of its keys.
fn asked_at(at: i64, by: &Value, more: &Value) -> Value {
    let mut line = json!({"at": at, "by": by, "started_by": null});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    line
}

/// The book's own reading of `line`, let go ahead.
fn let_go(node: &Shared<Memory>, line: Value) -> starts::Admitted {
    let kept: starts::Kept = serde_json::from_value(line).expect("a start as the book keeps it");
    node.starts.admit(kept).expect("the book lets it go ahead")
}

/// Keeps `line` in `node`'s book as a start that began, held as
/// `held` on `machine`.
pub(super) fn began(node: &Shared<Memory>, line: Value, (machine, held): (&str, &str)) {
    let landed = Ok((machine.to_owned(), held.to_owned()));
    node.starts.keep(let_go(node, line), landed, 0);
}

/// What skiff's node answers of the hold `held` on tern, and of the
/// session said to run in it where one is said.
pub(super) async fn reads(node: &Shared<Memory>, held: &str, session: Option<&str>) -> Value {
    let mut asked = json!({"machine": TERN, "held": held});
    if let Some(session) = session {
        asked["session"] = json!(session);
    }
    answers(node, json!({"ReadsAsHere": asked})).await
}

/// Whether skiff's book finds a start for the hold `held` on tern,
/// or for the session said to run in it where one is said.
pub(super) fn found(node: &Shared<Memory>, held: &str, session: Option<&str>) -> bool {
    node.starts.strictest(TERN, held, session).is_some()
}

/// The answer that says it reads as here.
pub(super) fn yes() -> Value {
    json!({"Ok": {"ReadsAsHere": "Yes"}})
}

/// The answer that says it doesn't, for `why`.
pub(super) fn no(why: &str) -> Value {
    json!({"Ok": {"ReadsAsHere": {"No": why}}})
}

/// The person, and the fence a spawn of theirs declares.
pub(super) fn the_persons() -> Value {
    asked_now(
        &json!("Person"),
        &json!({"declared": {"kind": "fence", "from": "spawn"}}),
    )
}

// A session the person starts from the portal on a worker machine has
// a line in home's book for its hold: by the person, the agent fence
// declared by the spawn. By that line it reads here as it would here.
#[tokio::test]
async fn a_hold_the_person_started_on_a_worker_machine_reads_as_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    began(&skiff, the_persons(), (TERN, "2c456223"));

    assert_eq!(
        reads(&skiff, "2c456223", None).await,
        yes(),
        "the book started that hold on tern for the person, in the agent fence"
    );
}

// A cell's sprout on a worker machine is an agent's start: home
// booked it in the agent fence, where every quest at home is read.
#[tokio::test]
async fn a_hold_an_agent_started_in_the_agent_fence_reads_as_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let agents = asked_now(&json!({"Agent": "fence"}), &json!({"started_by": "KESTRL"}));
    began(&skiff, agents, (TERN, "a82ce025"));

    assert_eq!(
        reads(&skiff, "a82ce025", None).await,
        yes(),
        "a cell's session in the agent fence reads every quest at home"
    );
}

// A hold begun by hand on the worker machine, by its own node, or by
// a carry between two other machines is one home's book holds no
// start of. Its machine is the person's all the same, so a read of
// a quest's documents is answered to it whichever book began it.
#[tokio::test]
async fn a_hold_the_book_started_nothing_as_reads_as_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);

    assert_eq!(
        reads(&skiff, "2c456223", None).await,
        yes(),
        "a book that holds no start at all"
    );
    began(&skiff, the_persons(), (TERN, "7e60a735"));
    assert_eq!(
        reads(&skiff, "2c456223", None).await,
        yes(),
        "a book that started another hold on that machine"
    );
}

// A hold's id is the machine's that holds it to choose, so one machine
// may say the id another's hold bears: a strict start of wren's hold
// makes tern's hold of that id no stricter.
#[tokio::test]
async fn a_hold_started_strict_on_another_machine_is_no_start_of_one_of_that_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let strict = asked_now(
        &json!({"Agent": "strict"}),
        &json!({"started_by": "KESTRL"}),
    );
    began(&skiff, strict, ("wren", "2c456223"));

    assert!(
        !found(&skiff, "2c456223", None),
        "the book started that id on wren, and tern is asked of"
    );
    assert_eq!(
        reads(&skiff, "2c456223", None).await,
        yes(),
        "tern's hold reads as one the book holds no start of"
    );
}

// A strict cell's start is strict: the session it began reads its
// own machine's cells alone, here as there.
#[tokio::test]
async fn a_hold_an_agent_in_the_strict_fence_started_is_refused_as_started_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let strict = asked_now(
        &json!({"Agent": "strict"}),
        &json!({"started_by": "KESTRL"}),
    );
    began(&skiff, strict, (TERN, "c86e370b"));

    assert_eq!(
        reads(&skiff, "c86e370b", None).await,
        no(STRICT),
        "what a strict session reads, a stranger's text may ask it to say"
    );
}

// A start may declare a looser fence than the one its asker runs
// in. What it begins is no looser than its asker: the fence it
// declares raises the asker's own and never stands in its place.
#[tokio::test]
async fn a_hold_a_strict_agent_started_declaring_the_looser_fence_is_refused_as_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let looser = json!({"started_by": "KESTRL", "declared": {"kind": "fence", "from": "spawn"}});
    began(
        &skiff,
        asked_now(&json!({"Agent": "strict"}), &looser),
        (TERN, "c86e370b"),
    );

    assert_eq!(
        reads(&skiff, "c86e370b", None).await,
        no(STRICT),
        "the asker ran strict, whatever looser fence its start declared"
    );
}

// The asker's own fence is not all a start says: the person's spawn
// may declare the strict fence for the session it starts.
#[tokio::test]
async fn a_hold_the_person_started_declaring_strict_is_refused_as_started_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let declared = json!({"declared": {"kind": "strict", "from": "spawn"}});
    began(
        &skiff,
        asked_now(&json!("Person"), &declared),
        (TERN, "c86e370b"),
    );

    assert_eq!(
        reads(&skiff, "c86e370b", None).await,
        no(STRICT),
        "the fence the start declared is the one its machine was told"
    );
}

// A session a carry moved runs in a hold the book never started, on a
// machine the book may never have started it on. The book names the
// session where a start of its own brought it in or back.
#[tokio::test]
async fn a_session_the_book_brought_in_or_back_reads_by_that_start_wherever_it_landed() {
    for key in ["carried", "resumes", "reopens"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = made_for(dir.path(), &[]);
        let brought = asked_now(&json!("Person"), &json!({key: "s-oar1"}));
        began(&skiff, brought, ("wren", "0a1b2c3d"));

        assert!(
            found(&skiff, "5e551011", Some("s-oar1")),
            "a start that says `{key}` of the session, landed on wren"
        );
        assert_eq!(
            reads(&skiff, "5e551011", Some("s-oar1")).await,
            yes(),
            "and the session reads by that start, which the person asked"
        );
        assert!(
            !found(&skiff, "5e551011", Some("s-oar2")),
            "another session, which no start says `{key}` of"
        );
        assert!(
            !found(&skiff, "5e551011", None),
            "the same hold with no session said, after a start that says `{key}`"
        );
    }
}

// The start that brought a session in may have begun strict: the
// session stays so in a hold the book holds no start of, and what
// else is asked of that hold is none of that start's.
#[tokio::test]
async fn a_session_a_strict_start_brought_in_is_refused_where_another_in_its_hold_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let brought = asked_now(&json!({"Agent": "strict"}), &json!({"carried": "s-oar1"}));
    began(&skiff, brought, ("wren", "0a1b2c3d"));

    assert_eq!(
        reads(&skiff, "5e551011", Some("s-oar1")).await,
        no(STRICT),
        "the session a strict start carried, in a hold the book holds no start of"
    );
    assert_eq!(
        reads(&skiff, "5e551011", Some("s-oar2")).await,
        yes(),
        "another session in that hold, which no start names"
    );
    assert_eq!(
        reads(&skiff, "5e551011", None).await,
        yes(),
        "and the hold with no session said"
    );
}

// A conversation a pi host runs is in no hold, so the link's end
// asks of its session alone, on a line that bears no hold: the
// starts that brought that session in or back judge it, and one
// the book holds no start of reads as here, as a hold does.
#[tokio::test]
async fn a_session_said_with_no_hold_reads_by_the_starts_that_brought_it_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let of = |session: &str| json!({"ReadsAsHere": {"machine": TERN, "session": session}});
    let brought = asked_now(&json!({"Agent": "strict"}), &json!({"carried": "s-oar1"}));
    began(&skiff, brought, ("wren", "0a1b2c3d"));

    assert_eq!(
        answers(&skiff, of("s-oar2")).await,
        yes(),
        "a session no start of the book names, said with no hold"
    );
    assert_eq!(
        answers(&skiff, of("s-oar1")).await,
        no(STRICT),
        "the session a strict start carried, said with no hold"
    );
}

// One line may say the agent fence and another strict of the same
// session: it reads by the strictest, whichever is the newer. The
// two are stamped a second apart, so neither order is a tie.
#[tokio::test]
async fn a_session_reads_by_the_strictest_of_the_starts_found_whichever_is_newer() {
    let now = jiff::Timestamp::now().as_millisecond();
    let (older, newer) = (now - 2_000, now - 1_000);
    let (strict, person) = (json!({"Agent": "strict"}), json!("Person"));
    let carries = json!({"carried": "s-oar1"});
    let (far, near) = (("wren", "0a1b2c3d"), (TERN, "5e551011"));
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    began(&skiff, asked_at(older, &strict, &carries), far);
    began(&skiff, asked_at(newer, &person, &json!({})), near);

    assert_eq!(
        reads(&skiff, "5e551011", Some("s-oar1")).await,
        no(STRICT),
        "the hold's own start is the newer and the looser"
    );
    assert_eq!(
        reads(&skiff, "5e551011", None).await,
        yes(),
        "with no session said, the hold's own start alone is found"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    began(&skiff, asked_at(older, &person, &carries), far);
    let started = json!({"started_by": "KESTRL"});
    began(&skiff, asked_at(newer, &strict, &started), near);

    assert_eq!(
        reads(&skiff, "5e551011", Some("s-oar1")).await,
        no(STRICT),
        "the hold's own start is the newer and the stricter"
    );
}

// A start that failed, or was refused once let go ahead, began no
// hold, so the session it names was brought nowhere by it: one a
// strict agent asked makes that session no stricter.
#[tokio::test]
async fn a_start_that_began_nothing_is_no_start_of_the_session_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    let carried = || asked_now(&json!({"Agent": "strict"}), &json!({"carried": "s-oar1"}));
    let failed = Err("wren couldn't begin it".to_owned());
    skiff.starts.keep(let_go(&skiff, carried()), failed, 0);

    assert!(
        !found(&skiff, "5e551011", Some("s-oar1")),
        "the one start that names the session failed"
    );
    skiff
        .starts
        .keep_unbegun(let_go(&skiff, carried()), "its asker hung up", 0);
    assert!(
        !found(&skiff, "5e551011", Some("s-oar1")),
        "and the other was refused before anything began"
    );
    assert_eq!(
        reads(&skiff, "5e551011", Some("s-oar1")).await,
        yes(),
        "so the session reads as one no start names, strict by neither"
    );
}

// A later link may say a word this node can't weigh, as the hold a
// hold grew below. It is refused whole, never judged without it.
#[tokio::test]
async fn an_ask_that_says_a_word_this_node_does_not_know_is_refused_naming_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = made_for(dir.path(), &[]);
    began(&skiff, the_persons(), (TERN, "2c456223"));
    let asked = json!({"machine": TERN, "held": "2c456223", "below": "7e60a735"});

    let answered = answers(&skiff, json!({"ReadsAsHere": asked})).await;

    let refused = "unknown field `below`, expected one of `machine`, `held`, `session`";
    assert_eq!(
        answered,
        json!({"Err": refused}),
        "the refusal names the word it doesn't know and those it does"
    );
}
