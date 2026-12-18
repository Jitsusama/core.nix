//! A message that bears a line its person typed, sent on as a
//! need: the cases of the one judge of what leaves a machine, asked
//! of such a message as the node reads it, whose answer the node
//! marks in its store for its links.

use super::*;
use crate::store::leaves::Marked as _;

/// Lays in `store` a message from `from` that says `also` beside
/// its words, as a session's harness lays one, and answers its id.
fn laid_by(store: &Memory, from: &str, also: &Value) -> String {
    static LAID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let tail = LAID.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let now = jiff::Timestamp::now();
    let id = format!("{}-{from}-1-{tail:08x}", now.as_millisecond());
    let mut body = json!({"v": 1, "id": id, "at": format!("{now:.3}"), "from": from,
                          "to": ["@WCJQSG"], "text": "a line he typed", "pid": 1});
    for (key, said) in also.as_object().into_iter().flatten() {
        body[key] = said.clone();
    }
    store.send_here(&id, body);
    id
}

/// What `shared`'s node marks of a message from `from` that says
/// `also`, once it has read it as one that landed, and its id.
pub(super) fn read_from(
    shared: &Shared<Memory>,
    from: &str,
    also: &Value,
) -> (Option<bool>, String) {
    let id = laid_by(&shared.store, from, also);
    shared.read_message(&id);
    (shared.store.marked_leaves(&id), id)
}

/// What a message says that bears a line its person typed.
pub(super) fn typed() -> Value {
    json!({"bears": "typed-line"})
}

/// The words of each thing the node told the sender of `id`.
fn told_of(store: &Memory, id: &str) -> Vec<String> {
    (store.message_ids(0).iter())
        .filter_map(|one| store.message(one))
        .filter(|body| {
            body["re"] == id
                && (body["from"].as_str()).is_some_and(|from| from.starts_with("mycelium@"))
        })
        .filter_map(|body| body["text"].as_str().map(str::to_owned))
        .collect()
}

/// What the day's record in `leaves` keeps of each line a message
/// bore: its road, session, answer and message.
fn lines_judged(leaves: &Path) -> Vec<Value> {
    kept_in(leaves, &["road", "session", "answer", "message"])
}

// The term of 16 December 2026 (the steward's f6b8ce88), on the
// road FTKJBV's gather and GVLPL9's need opened: a line a person
// typed in one session is sent on to cells elsewhere as a need, and
// the harness that sends it took «the node lists the session» for
// «the session is the realm's work». The node marks the message to
// leave only where its sender's session is shown to be so, keeps
// each answer by the message's id, and tells the sender of one that
// stays, in one line that names no quest, once a day.
#[tokio::test]
async fn a_typed_line_leaves_a_machine_only_from_a_session_shown_to_be_its_realms_work() {
    for (readme, answer) in UNSHOWN {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        harbours_readme(&socket, readme);
        let shared = easing_skiff(&socket, &["remote"]).await;
        let _stops = Stops(shared.stopped.clone());
        let (first, again) = (
            read_from(&shared, "HARBOR", &typed()),
            read_from(&shared, "HARBOR", &typed()),
        );
        assert_eq!(
            (first.0, again.0),
            (Some(false), Some(false)),
            "a quest that says {readme:?} shows no work, so each line stays"
        );
        let leaves = socket.with_file_name("leaves");
        let kept = |id: &str| json!(["typed-line", "s-harbour", answer, id]);
        assert_eq!(
            lines_judged(&leaves),
            [kept(&first.1), kept(&again.1)],
            "each message is a line of the day's record, by its id"
        );
        let told = format!(
            "skiff sends your line {} to no other machine: its node finds your session on \
             no hypha its realm shares, so nothing shows its words may leave: say it to a \
             cell here instead",
            first.1
        );
        assert_eq!(
            (
                told_of(&shared.store, &first.1),
                told_of(&shared.store, &again.1)
            ),
            (vec![told.clone()], Vec::new()),
            "its sender is told so once a day, in one line"
        );
        // The line at its longest: a machine's name of 34 characters
        // and a message's id of 36.
        let longest = told.len() + 34 - "skiff".len() + 36 - first.1.len();
        assert!(
            longest < 240,
            "the line is {longest} characters at its longest"
        );
        let day = fs::read_dir(&leaves).expect("the folder").flatten().next();
        let mode = day
            .expect("a day's file")
            .metadata()
            .expect("read")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o777,
            0o600,
            "the day's file is its account's alone to read"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff(&socket, &["remote"]).await;
    let _stops = Stops(shared.stopped.clone());
    let (marked, id) = read_from(&shared, "HARBOR", &typed());
    assert_eq!(
        (marked, lines_judged(&socket.with_file_name("leaves"))),
        (
            Some(true),
            vec![json!(["typed-line", "s-harbour", "may-leave", id])]
        ),
        "one from a session shown to be the realm's work is marked to leave, and counted"
    );
    assert_eq!(
        told_of(&shared.store, &id),
        Vec::<String>::new(),
        "and nothing is told"
    );
    // An end of a link another machine dialled runs apart from the
    // node and keeps its marks by a watch of this kind: a record a
    // message, its id and the answer, and no word of it.
    let records = shared.leaves_records();
    let held = records.get(&format!("leaves:{id}")).map(|record| {
        let mut said: Vec<&String> = record.as_object().expect("a record").keys().collect();
        said.sort();
        (said, record["message"].clone(), record["leaves"].clone())
    });
    let keys = ["heard", "key", "kind", "leaves", "message"].map(str::to_owned);
    assert_eq!(
        held,
        Some((keys.iter().collect(), json!(id), json!(true))),
        "the node holds its answer as a record of its `leaves`: {records:?}"
    );
    assert!(
        kinds::HOLDS.contains(&"leaves"),
        "and no served file may take the kind"
    );
    // That end sends the line only once this watch says it may leave,
    // so the kind is built each second however many marks it holds.
    assert!(
        daemon::Holds::built(&shared).is_some_and(|built| !built.rests(kinds::LEAVES)),
        "and its builds never rest the kind longer than a window, however costly"
    );
}

// Who a line is judged by is the name it was said under. One only
// another machine's session holds was said there, and a machine
// nothing made marks nothing it hears from another, so it is
// passed on unasked rather than stopped at every machine it
// passes; one nobody holds stays; one heard over a link, and one
// that bears nothing, are the links' to send as ever and marked
// as nothing; and one that bears a word this build doesn't know
// stays whoever said it, its sender told. A line the node says for
// a program goes under the node's own name, which no session
// holds, so one laid under it that says it bears the word stays.
#[tokio::test]
async fn a_typed_line_is_judged_by_who_holds_the_name_it_was_said_under() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff(&socket, &["remote"]).await;
    let _stops = Stops(shared.stopped.clone());
    let lane = json!({"session": "lane-9", "addresses": ["WREN09"]});
    (shared.store.put_presence("lane-9", "wren", &lane)).expect("a memory store puts");
    let marked = |from: &str, also: Value| read_from(&shared, from, &also);
    let nobodys = marked("GU11ED", typed());
    let unknown = marked("HARBOR", json!({"bears": "voice-note"}));
    let programs = json!({"bears": "typed-line", "program": "gathers"});
    let programs = marked("mycelium@skiff", programs);
    assert_eq!(
        (programs.0, lines_judged(&socket.with_file_name("leaves"))),
        (
            Some(false),
            vec![
                json!(["typed-line", "", "no-quest", nobodys.1]),
                json!(["typed-line", "", "no-quest", programs.1]),
            ]
        ),
        "a line under the node's own name that says it bears the word left, or went uncounted"
    );
    assert_eq!(
        [
            marked("WREN09", typed()).0,
            nobodys.0,
            marked("GU11ED", json!({"bears": "typed-line", "worker": "gull"})).0,
            marked("HARBOR", json!({})).0,
            unknown.0,
        ],
        [Some(true), Some(false), None, None, Some(false)],
        "one another machine's session said, one nobody holds, one heard over a link, one \
         that bears nothing and one of a word unknown"
    );
    assert_eq!(
        lines_judged(&socket.with_file_name("leaves")).len(),
        2,
        "only those judged of this machine's own are lines of the day's record"
    );
    let told = format!(
        "skiff sends your line {} to no other machine: it bears a word this node's build \
         doesn't know: say it again once this machine's node is of a later build",
        unknown.1
    );
    assert_eq!(told_of(&shared.store, &unknown.1), [told]);
}

// On a machine made to work nothing is asked, as of a carry: what
// runs there the realm's own nodes started or the judge let leave
// another machine, and its store holds a quest's README only once
// its share has crossed. One that declares no worker, and one that
// keeps no record of its maker, is judged as any machine is. An
// end of a link holds the same test, by its own case
// (`only_the_end_of_a_machine_made_to_work_sends_a_typed_line_no_mark_was_kept_of`).
#[tokio::test]
async fn a_machine_made_to_work_marks_a_typed_line_to_leave_and_asks_its_judge_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = carries_itself::skiff_worker_machine(dir.path(), &store);
    store.start_here("01b2", presence("01b2", "7WRKR1"), true);
    machine.read_sessions();
    let leaves = machine.carries.with_file_name("leaves");
    assert_eq!(
        (
            read_from(&machine, "7WRKR1", &typed()).0,
            lines_judged(&leaves)
        ),
        (Some(true), Vec::new()),
        "a worker that keeps which machine made it sends the line on, its judge asked nothing"
    );
    let declared = dir.path().join("declared.json");
    let worker = fs::read(&declared).expect("what it declares");
    let mut lasting: Value = serde_json::from_slice(&worker).expect("it is JSON");
    lasting["costs_money"] = json!(false);
    fs::write(&declared, lasting.to_string()).expect("it declares no worker");
    let (marked, first) = read_from(&machine, "7WRKR1", &typed());
    assert_eq!(
        (marked, lines_judged(&leaves)),
        (
            Some(false),
            vec![json!(["typed-line", "01b2", "not-shown", first])]
        ),
        "one that declares no worker is judged, whatever made it"
    );
    fs::write(&declared, worker).expect("it declares a worker again");
    let made_by = dir.path().join("places").join("state").join("made-by");
    fs::remove_file(&made_by).expect("its record of a maker goes");
    let (marked, id) = read_from(&machine, "7WRKR1", &typed());
    assert_eq!(
        (marked, lines_judged(&leaves)),
        (
            Some(false),
            vec![
                json!(["typed-line", "01b2", "not-shown", first]),
                json!(["typed-line", "01b2", "not-shown", id]),
            ]
        ),
        "one that keeps no record of a maker is judged"
    );
}
