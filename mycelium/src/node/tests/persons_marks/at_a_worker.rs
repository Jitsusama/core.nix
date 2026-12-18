//! The person's marks at a worker socket, where a pi and the
//! commands it runs are one account in one fence: a line is said
//! typed only on the connection that holds its session's presence,
//! and its mark says unfenced always; a steer that crossed the link
//! with the machine that made this one is marked for that link's
//! end alone, at the node's own socket; its mark is told once, on
//! the connection that holds a presence going by its address; a
//! start's mark is told on the connection that holds the session
//! asked for, as often as it asks; and all the marks together stop
//! at the node's whole bound.

use super::super::super::worker::Holdings;
use super::super::super::worker::tests::reads::client_with;
use super::super::super::worker::tests::{Client, presence};
use super::super::carried::ends_link;
use super::super::carries_itself::skiff_worker_machine;
use super::*;

/// The session a worker's pi presents, and the address it goes by.
pub(super) const SESSION: (&str, &str) = ("01b2", "7WRKR1");

/// The hold this process runs below on the worker machine.
const HOLD: &str = "5e551011";

/// What `machine`'s worker socket answers `ask`, the first ask of a
/// connection of its own that presents nothing.
pub(super) async fn asked_alone(machine: &Shared<Memory>, ask: Value) -> Value {
    let machine = machine.clone();
    let asking =
        tokio::task::spawn_blocking(move || client_with(&machine, &Holdings::default()).ask(&ask));
    asking.await.expect("a connection of its own is answered")
}

/// What `asking` makes of one connection to `machine`'s worker
/// socket that has presented [`SESSION`], as a worker's pi presents
/// it, and of `machine` itself.
pub(super) async fn present_then<Made, Asking>(machine: &Shared<Memory>, asking: Asking) -> Made
where
    Made: Send + 'static,
    Asking: FnOnce(&mut Client, &Shared<Memory>) -> Made + Send + 'static,
{
    let machine = machine.clone();
    let asked = tokio::task::spawn_blocking(move || {
        let mut held = client_with(&machine, &Holdings::default());
        let mut says = presence(SESSION.0, SESSION.1);
        says["fence"] = json!("none");
        let present = held.ask(&json!({"Presence": {"presence": says}}));
        assert_eq!(
            present,
            json!({"Ok": "Present"}),
            "wanted its presence kept"
        );
        asking(&mut held, &machine)
    });
    asked
        .await
        .expect("the connection that holds a presence is answered")
}

/// What `machine`'s worker socket answers each of `asks` in turn on
/// one connection that first presents [`SESSION`].
pub(super) async fn asked_present(machine: &Shared<Memory>, asks: Vec<Value>) -> Vec<Value> {
    present_then(machine, move |held, _| {
        asks.iter().map(|ask| held.ask(ask)).collect()
    })
    .await
}

/// Has the record `machine` keeps of [`HOLD`] say `joined` terminals
/// are joined to it.
fn joined_by(machine: &Shared<Memory>, joined: u32) {
    let record = machine.held.join(format!("{HOLD}.json"));
    let kept = fs::read(&record).expect("the hold's record is read");
    let mut kept: Value = serde_json::from_slice(&kept).expect("the record is JSON");
    kept["joined"] = json!(joined);
    fs::write(&record, kept.to_string()).expect("the record is written");
}

/// The word that a line of `words` was typed in `session` now.
pub(super) fn typed_now(session: &str, words: &str) -> Value {
    json!({"Typed": {"session": session, "sha": sum_of(words.as_bytes()), "at": now_ms()}})
}

/// What a mark answered as `answer` says but when: its session, its
/// machine, whether a terminal was joined and whether it was fenced.
fn mark_said(answer: &Value) -> Value {
    let mut mark = answer.pointer("/Ok/WasTyped").cloned().unwrap_or_default();
    if let Some(mark) = mark.as_object_mut() {
        let _ = mark.remove("at");
    }
    mark
}

/// The mark of a line typed in [`SESSION`] on skiff, saying whether
/// a terminal was `joined`, but for when.
fn marked(joined: Option<bool>) -> Value {
    json!({"session": SESSION.0, "machine": "skiff", "joined": joined, "fenced": false})
}

// A worker's door proves which connection holds a session, and not
// that its process is the pi: the pi and what it runs are one
// account there. So a line is said typed on that connection, of
// that session alone, and its mark never says fenced. Whether a
// terminal was joined is read of the hold the connection's process
// runs in: none where its holder counts none, then as it counts.
#[tokio::test]
async fn a_line_said_typed_on_the_connection_that_holds_its_session_is_marked_unfenced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let anothers = words::naming(words::NOT_HELD, 0, "s-quay");
    // One connection says it all, the line again as its hold's count
    // of terminals moves.
    let (answers, counted) = present_then(&machine, |held, machine| {
        let first = [
            typed_now(SESSION.0, "make tea"),
            was_typed("make tea"),
            typed_now("s-quay", "make coffee"),
            was_typed("make coffee"),
        ];
        let answers = first.map(|ask| held.ask(&ask));
        let counted = [2, 0].map(|joined| {
            joined_by(machine, joined);
            let taken = held.ask(&typed_now(SESSION.0, "make tea"));
            assert_eq!(taken, json!({"Ok": "Typed"}), "wanted the line taken again");
            mark_said(&held.ask(&was_typed("make tea")))
        });
        (answers, counted)
    })
    .await;
    let [taken, uncounted, refused, unmarked] = &answers;
    assert_eq!(taken, &json!({"Ok": "Typed"}), "wanted its own line taken");
    assert_eq!(
        mark_said(uncounted),
        marked(None),
        "wanted its mark unfenced, no join counted of a holder that counts none: {uncounted}"
    );
    refused_as(refused, &anothers, "a line of a session it doesn't hold");
    assert_eq!(unmarked, &none_of("WasTyped"), "wanted no mark of it");
    assert_eq!(
        counted,
        [marked(Some(true)), marked(Some(false))],
        "wanted two terminals joined read as joined, and none as not"
    );
    // And any asker of the socket is told, on a connection of its own.
    let answer = asked_alone(&machine, was_typed("make tea")).await;
    assert_eq!(
        mark_said(&answer),
        marked(Some(false)),
        "wanted the mark told to a connection that presents nothing: {answer}"
    );
}

// A connection that holds no presence proves no session, so each
// word that needs one is refused on it, saying where it is said.
#[tokio::test]
async fn a_connection_that_holds_no_presence_lays_no_mark_and_is_told_none_of_a_steer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let sha = sum_of(b"carry on");
    let none_goes_by = words::naming(words::NONE_GOES_BY, 0, SESSION.1);
    let steer = json!({"address": SESSION.1, "name": "1-a.json", "sha": sha});
    let mut crossed = steer.clone();
    crossed["from"] = json!("kestrel");
    crossed["typed"] = json!(true);
    let refused = [
        (typed_now(SESSION.0, "make tea"), words::NO_PRESENCE),
        (json!({ "WasSteered": steer }), none_goes_by.as_str()),
    ];
    for (ask, why) in refused {
        let answer = asked_alone(&machine, ask.clone()).await;
        refused_as(&answer, why, &ask.to_string());
    }
    // A steer that crossed is a word of the node's own socket alone,
    // which a link's end asks: here it is a word unknown.
    let answer = asked_alone(&machine, json!({ "SteerCrossed": crossed })).await;
    let why = answer["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("not an ask of the worker socket"),
        "wanted a steer that crossed read as no word of a worker socket: {answer}"
    );
    let answer = asked_alone(&machine, was_typed("make tea")).await;
    assert_eq!(answer, none_of("WasTyped"), "wanted no mark laid by it");
}

// That the person's keys went to a cell is a word of the node's own
// socket alone, which the portal says on the machine the person sits
// at: a session on a worker machine can't vouch for itself with it.
#[tokio::test]
async fn keys_said_handed_to_a_cell_are_no_word_of_a_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let ask = json!({"Keyed": {"address": SESSION.1, "machine": "skiff"}});
    let answer = asked_alone(&machine, ask).await;
    let why = answer["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("not an ask of the worker socket"),
        "wanted keys said handed on read as no word of a worker socket: {answer}"
    );
}

// The link's half is its end's: a steer the person asks at home
// crosses the link to the machine its session runs on, and that
// link's end writes it into the inbox, apart from the node. So the
// end asks its node to lay the mark first. The node takes that word
// only from the end of its own link with the machine that made it,
// since a session's process reaches its socket too; the mark bears
// no surface, as this node proved none; and the session is told it
// once, on the connection that holds its presence.
#[tokio::test]
async fn a_steer_that_crossed_is_marked_for_the_end_of_the_makers_link_and_told_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let sha = sum_of(b"carry on");
    let crossed = |from: &str| {
        json!({"SteerCrossed": {"from": from, "address": "7wrkr1", "name": "1-a.json",
                                "sha": sha, "typed": true}})
    };
    let unproved = words::naming(words::UNPROVED_END, 0, "skiff");
    let unproved = unproved.as_str();
    // A session's process says the maker's name, and holds no link.
    let own = i32::try_from(std::process::id()).expect("a pid");
    let session = asked_by(&machine, own, None);
    let answer = said(&session, &crossed("kestrel")).await;
    refused_as(&answer, unproved, "an asker that ends no link");
    // The end of its link with a machine beside it, which made nothing here.
    let mut beside = ends_link(&machine, "tern");
    (beside.client, beside.client_started) = (Some(own), Some(4242));
    let answer = said(&beside, &crossed("tern")).await;
    refused_as(&answer, unproved, "the end of a link with a machine beside");
    // And the end of its link with kestrel, which made it.
    let mut makers = ends_link(&machine, "kestrel");
    (makers.client, makers.client_started) = (Some(own), Some(4242));
    let before = now_ms();
    assert_eq!(
        said(&makers, &crossed("kestrel")).await,
        json!({"Ok": "SteerCrossed"}),
        "wanted the mark laid for the end of its maker's link"
    );
    let after = now_ms();
    let ask = json!({"WasSteered": {"address": SESSION.1, "name": "1-a.json", "sha": sha}});
    let answers = asked_present(&machine, vec![ask.clone(), ask]).await;
    let [first, second] = answers.as_slice() else {
        panic!("wanted two answers: {answers:?}");
    };
    let at = first.pointer("/Ok/WasSteered/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted the steer's mark, saying when: {first}"));
    assert!(
        (before..=after).contains(&at),
        "wanted it marked between {before} and {after}, on the node's clock: {at}"
    );
    assert_eq!(
        first,
        &json!({"Ok": {"WasSteered": {"surface": null, "at": at, "typed": true}}}),
        "wanted the mark whole, of no surface"
    );
    assert_eq!(second, &none_of("WasSteered"), "wanted it told once");
}

// Which of the person's surfaces asked a steer is proved by the
// node of the machine it was asked on, and crosses the link with
// it: the end says the word on, and the mark bears it, so a session
// on a machine the person's own made reads which surface steered
// it. Said as `null` it is none, as a mark says none. A word that
// is no surface is refused in the page's words and lays no mark,
// since an end says on only a word that is one.
#[tokio::test]
async fn a_steer_that_crossed_is_marked_by_the_surface_its_end_says_and_by_no_other_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let sha = sum_of(b"carry on");
    let crossed = |name: &str, surface: &Value| {
        json!({"SteerCrossed": {"from": "kestrel", "address": "7wrkr1", "name": name,
                                "sha": sha, "typed": false, "surface": surface}})
    };
    let was_steered =
        |name: &str| json!({"WasSteered": {"address": SESSION.1, "name": name, "sha": sha}});
    let own = i32::try_from(std::process::id()).expect("a pid");
    let mut makers = ends_link(&machine, "kestrel");
    (makers.client, makers.client_started) = (Some(own), Some(4242));
    let no_surface = [
        json!(7),
        json!(["launcher"]),
        json!(""),
        json!("Launcher"),
        json!("the launcher"),
        json!("a".repeat(33)),
    ];
    let surfaces = [json!("launcher"), json!(null)];
    let said_by = no_surface.iter().chain(&surfaces);
    let mut asks = Vec::new();
    for (nth, word) in said_by.clone().enumerate() {
        let name = format!("{nth}-a.json");
        let answer = said(&makers, &crossed(&name, word)).await;
        if surfaces.contains(word) {
            let marked = json!({"Ok": "SteerCrossed"});
            assert_eq!(answer, marked, "wanted a steer by {word} marked");
        } else {
            let refusal = words::naming(words::SURFACE, 0, "skiff");
            refused_as(&answer, &refusal, &format!("the surface {word}"));
        }
        asks.push(was_steered(&name));
    }
    let answers = asked_present(&machine, asks).await;
    assert_eq!(answers.len(), 8, "wanted each steer answered: {answers:?}");
    for (word, answer) in said_by.zip(&answers) {
        if surfaces.contains(word) {
            assert_eq!(
                answer.pointer("/Ok/WasSteered/surface"),
                Some(word),
                "wanted the mark to bear the surface {word}, as its end said it: {answer}"
            );
        } else {
            assert_eq!(
                answer,
                &none_of("WasSteered"),
                "wanted no mark laid of a steer said crossed by the surface {word}"
            );
        }
    }
}

/// How many marks a node keeps in all, as the page says.
const ALL_MOST: usize = 4096;

// HBZALA's bound (the head's security read): the marks are the
// node's memory, so all of them together stop at 4096 whatever
// their shares, and the oldest of all goes first, a steer's for a
// line as a line's for a steer. No share passes its own 256 here:
// sixteen addresses' steers fill the bound, then a hold says a line.
#[tokio::test]
async fn marks_past_the_whole_bound_lose_the_oldest_of_all_whichever_kind() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let own = i32::try_from(std::process::id()).expect("a pid");
    let mut makers = ends_link(&machine, "kestrel");
    (makers.client, makers.client_started) = (Some(own), Some(4242));
    let sha = sum_of(b"carry on");
    // The steer `nth` that crossed, 256 to an address, the first 256
    // to the session's own.
    let crossed = |nth: usize| {
        let address = match nth / 256 {
            0 => SESSION.1.to_owned(),
            beside => format!("QUAY{beside:02}"),
        };
        json!({"SteerCrossed": {"from": "kestrel", "address": address,
                                "name": format!("{nth}-a.json"), "sha": sha, "typed": false}})
    };
    for nth in 0..ALL_MOST {
        let laid = said(&makers, &crossed(nth)).await;
        assert_eq!(
            laid,
            json!({"Ok": "SteerCrossed"}),
            "wanted steer {nth} marked"
        );
    }
    let steer =
        |name: &str| json!({"WasSteered": {"address": SESSION.1, "name": name, "sha": sha}});
    let asks = vec![
        typed_now(SESSION.0, "make tea"),
        steer("0-a.json"),
        steer("1-a.json"),
        was_typed("make tea"),
    ];
    let answers = asked_present(&machine, asks).await;
    let [taken, oldest, next, line] = answers.as_slice() else {
        panic!("wanted four answers: {answers:?}");
    };
    assert_eq!(
        taken,
        &json!({"Ok": "Typed"}),
        "wanted the line taken, one mark past the bound"
    );
    assert_eq!(
        oldest,
        &none_of("WasSteered"),
        "wanted the oldest of all, a steer's, let go for the line"
    );
    assert_eq!(
        next.pointer("/Ok/WasSteered/typed"),
        Some(&json!(false)),
        "wanted the next oldest kept, one mark let go and no more: {next}"
    );
    assert_eq!(
        mark_said(line),
        marked(None),
        "wanted the line itself kept: {line}"
    );
}

// A worker's door proves which connection holds a session, so a
// start's mark is told there only on the connection that holds the
// session asked for, and to that session again. Any other is
// refused, saying where it is asked, and a refusal binds no mark.
#[tokio::test]
async fn a_starts_mark_is_told_on_the_connection_that_holds_the_session_asked_for_and_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = steered::skiff_listening(&dir);
    let (sha, _held) = started::begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    let ask = started::was_started(SESSION.0, &sha);
    let not_held = words::naming(words::NOT_HELD_STARTED, 0, SESSION.0);
    let answer = asked_alone(&skiff, ask.clone()).await;
    refused_as(&answer, &not_held, "a connection that holds no presence");
    let anothers = words::naming(words::NOT_HELD_STARTED, 0, "s-quay");
    let asks = vec![started::was_started("s-quay", &sha), ask.clone(), ask];
    let answers = asked_present(&skiff, asks).await;
    let [refused, first, second] = answers.as_slice() else {
        panic!("wanted three answers: {answers:?}");
    };
    refused_as(refused, &anothers, "a session the connection doesn't hold");
    let at = first.pointer("/Ok/WasStarted/at").and_then(Value::as_i64);
    assert_eq!(
        first,
        &json!({"Ok": {"WasStarted": {"surface": "launcher", "at": at, "typed": false}}}),
        "wanted the mark whole, after two refusals that bound nothing"
    );
    assert!(at.is_some(), "wanted the mark to say when: {first}");
    assert_eq!(second, first, "wanted its session told again");
}
