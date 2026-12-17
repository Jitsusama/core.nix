//! A session's own carry to a worker machine beside the one it runs
//! on, asked at its node's own socket on a machine that keeps the
//! machine that made it.
//!
//! A made machine's session asks its carry of the worker socket,
//! which holds a carry the maker said nothing of to one realm and
//! asks the machine beside first ([`super::on_its_word`]). The
//! node's own socket takes the same carry from a session whose own
//! pi the node proves, and until this it read no maker's word and
//! judged nothing of the quest there: a quest whose README names
//! another realm went, and the machine beside was asked nothing.
//! Skiff here keeps kestrel as the machine that made it, with a
//! session a pi of its own owns, and heron stands beside as a
//! worker machine kestrel said nothing of. The cases hold skiff's
//! own socket to what its worker socket is held to, in that
//! socket's words.

use super::super::carries_itself::skiff_worker_machine;
use super::on_its_word::{OF_THE_REALM, quest_reads};
use super::*;

/// Why skiff's session carries itself.
const SHORT: &str = "skiff is short of memory";

/// Skiff as a made machine's node ([`skiff_worker_machine`]), all
/// it keeps in `dir`, as it answers its own socket to a session of
/// its own: 7WRKR1, in [`QUEST`] by its presence, which names a pi
/// of its own that holds the session's log open and runs it in
/// the agent fence, as a made machine's pi does: started in no
/// fence, with a fenced command below it. A strict session no
/// node carries to a worker machine at all. This process asks
/// from below that pi, as a command the session runs does, and
/// says nothing of itself beside.
fn skiff_asked_by_its_session(dir: &Path, store: &Memory) -> Shared<Memory> {
    let mut asked = skiff_worker_machine(dir, store);
    let socket = dir.join("work.sock");
    let says = json!({
        "session": "01b2", "addresses": ["7WRKR1"], "groups": [], "busy": false,
        "state": "listening", "at": jiff::Timestamp::now().to_string(), "quest": QUEST,
        "fence": "fence", "owner": {"pid": P7003, "startTicks": started_at(P7003)},
    });
    store.start_here("01b2", says, true);
    let own = dir.join("proc").join(std::process::id().to_string());
    fs::remove_file(own.join("stat")).expect("it is no pi itself");
    pi_runs(&socket, P7003, UNFENCED);
    fences_below(&socket, P7100, P7003);
    holds_log(&socket, P7003, "01b2");
    asks_below(&socket, P7003);
    asked.logs = socket.with_file_name("sessions");
    asked.client = Some(std::process::id().cast_signed());
    asked.read_sessions();
    asked
}

/// What skiff answers its session's carry of itself to `to`, asked
/// of its own socket as a session's command asks it.
async fn carries_itself_to(asked: &Shared<Memory>, to: &str) -> Answer {
    let itself = json!({"act": "self-carry", "to": to, "why": SHORT});
    answered(asked, Ok(Request::Steer(Tell::to("7wrkr1", itself)))).await
}

/// The one line of the carry skiff keeps, as it was kept first.
fn kept_first(dir: &Path) -> Value {
    let kept = fs::read_to_string(dir.join("carries.jsonl")).expect("its carry is kept");
    // The carry goes on by itself and may have kept how it went since.
    serde_json::from_str(kept.lines().next().expect("a line")).expect("a JSON line")
}

// One realm, whichever socket is asked: where kestrel said nothing
// of heron and the quest, a quest that names another realm, keeps
// its documents home, or has no README here to say either stays,
// in the line the worker socket refuses it with, and heron is
// asked nothing of it.
#[tokio::test]
async fn its_own_socket_carries_no_quest_unshown_to_a_machine_its_maker_gave_nothing() {
    let stays = "skiff doesn't carry 7WRKR1: its node finds it on no hypha its realm shares, so \
                 nothing shows its words may leave: start a new session on heron instead";
    let unshown = [
        None,
        Some("# A quest whose README names no realm\n"),
        Some("---\nrealm: personal\n---\n"),
        Some("---\nrealm: work\ndocuments: home\n---\n"),
    ];
    for readme in unshown {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let asked = skiff_asked_by_its_session(dir.path(), &Memory::default());
        if let Some(readme) = readme {
            quest_reads(dir.path(), readme);
        }
        let mut asks = weighs_beside(&asked, "heron", Some(WEIGHED)).await;
        let told = carries_itself_to(&asked, "heron").await;
        // A carry wrongly made goes no further than this.
        stopped(&asked);
        assert_eq!(
            refused(&told),
            stays,
            "wanted the worker socket's own refusal for {readme:?}: {told:?}"
        );
        let heron = asks.try_recv();
        assert!(heron.is_err(), "wanted heron unasked for {readme:?}");
        assert!(untold(dir.path()), "wanted nothing told or kept");
    }
}

// A quest shown to be the realm's goes on skiff's own word, and so
// only on heron's yes: heron is asked while the session still runs
// and has been told nothing, and once it says yes the session is
// told and its carry kept, as the worker socket keeps one.
#[tokio::test]
async fn its_own_socket_asks_the_machine_beside_first_and_tells_its_session_on_its_yes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = skiff_asked_by_its_session(dir.path(), &Memory::default());
    quest_reads(dir.path(), OF_THE_REALM);
    let (mut asks, says) = weighs_when_told(&asked, "heron").await;
    let waits = tokio::spawn({
        let asked = asked.clone();
        async move { carries_itself_to(&asked, "heron").await }
    });
    let weighed = handed(&mut asks).await;
    if weighed.is_none() {
        // A carry made with heron unasked goes no further than this.
        stopped(&asked);
    }
    let weighed = weighed.expect("wanted heron asked first");
    let start = weighed["asked"]["Weigh"]["start"]["command"].clone();
    let words: Vec<&str> = (start.as_array().into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        (words.get(3..7), words.get(8)),
        (
            Some(&["pi-carry", QUEST, "skiff", "01b2"][..]),
            Some(&"7WRKR1")
        ),
        "wanted the arrival its carry will ask weighed, as its own: {weighed}"
    );
    assert!(
        untold(dir.path()) && !waits.is_finished(),
        "wanted its session told nothing while heron holds its answer"
    );
    says.send(WEIGHED).expect("heron says yes");
    let told = waits.await.expect("its carry is answered");
    stopped(&asked);
    let steered = Response::Steered {
        machine: "skiff".to_owned(),
        by: Some("7WRKR1".to_owned()),
        carries_on: true,
        carries_with: false,
        surface: None,
    };
    assert!(
        matches!(&told, Answer::Ok(made) if *made == steered),
        "wanted its carry made on heron's yes: {told:?}"
    );
    let steers = told_its_session(dir.path());
    let [steer] = steers.as_slice() else {
        panic!("wanted its session told once, after heron's yes: {steers:?}");
    };
    assert_eq!(
        json!([steer["act"], steer["to"], steer["by"]]),
        json!(["ordered-carry", "heron", "7WRKR1"]),
        "wanted it told to carry itself to heron: {steer}"
    );
    let line = kept_first(dir.path());
    assert_eq!(
        json!([line["from"], line["to"], line["quest"], line["itself"]]),
        json!(["skiff", "heron", QUEST, true]),
        "wanted its carry kept as the worker socket keeps one: {line}"
    );
}

/// A README that names another realm than the one skiff's node is of.
const ANOTHERS: &str = "---\nrealm: personal\n---\n# Another realm's\n";

/// Whether skiff told its session one carry to `to`, as its own,
/// and kept that carry from skiff to `to` in [`QUEST`].
fn told_and_kept(dir: &Path, to: &str) -> bool {
    let says = |one: &Value, words: &Value| {
        let mut words = words.as_object().into_iter().flatten();
        words.all(|(word, said)| one[word] == *said)
    };
    let told = json!({"act": "ordered-carry", "to": to, "by": "7WRKR1"});
    let kept = json!({"from": "skiff", "to": to, "quest": QUEST, "itself": true});
    let steers = told_its_session(dir);
    matches!(steers.as_slice(), [steer] if says(steer, &told)) && says(&kept_first(dir), &kept)
}

/// Whether skiff answered `told` that it made the carry and
/// carries it on.
fn carried_on(told: &Answer) -> bool {
    let on = |made: &Response| matches!(made, Response::Steered { carries_on, .. } if *carries_on);
    matches!(told, Answer::Ok(made) if on(made))
}

// The word of the machine that made skiff stands over the judge on
// this socket as on the worker socket: kestrel said tern was given
// the quest, so its session goes there on that word, whatever the
// quest's README here says of its realm, with tern asked first as a
// machine beside is.
#[tokio::test]
async fn its_own_socket_still_carries_to_a_machine_its_maker_gave_the_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = skiff_asked_by_its_session(dir.path(), &Memory::default());
    quest_reads(dir.path(), ANOTHERS);
    let mut asks = weighs_beside(&asked, "tern", Some(WEIGHED)).await;
    let told = carries_itself_to(&asked, "tern").await;
    stopped(&asked);
    assert!(
        carried_on(&told),
        "wanted its carry to tern made on kestrel's word: {told:?}"
    );
    let weighed = handed(&mut asks).await;
    assert!(weighed.is_some(), "wanted tern asked first, as before");
    assert!(
        told_and_kept(dir.path(), "tern"),
        "wanted its session told once and its carry to tern kept"
    );
}

// This socket carries a session to the machine that made its own
// too, which is no machine beside it: that carry is held to no word
// of kestrel's of the quest and to no judge of it, and no machine
// is asked first. Kestrel declares the fences skiff does, the one
// its session runs in among them, and is no worker by any link.
#[tokio::test]
async fn its_own_socket_still_carries_to_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let asked = skiff_asked_by_its_session(dir.path(), &store);
    quest_reads(dir.path(), ANOTHERS);
    let kestrel = facts::Machine {
        declared: crate::declared::read(&dir.path().join("declared.json")),
        ..facts::measure("kestrel", &facts::Sources::nowhere())
    };
    store.put_machine(&kestrel).expect("what it said is kept");
    let mut tern = weighs_beside(&asked, "tern", Some(WEIGHED)).await;
    let mut heron = weighs_beside(&asked, "heron", Some(WEIGHED)).await;
    let told = carries_itself_to(&asked, "kestrel").await;
    stopped(&asked);
    assert!(
        carried_on(&told),
        "wanted its carry to kestrel made: {told:?}"
    );
    assert!(
        tern.try_recv().is_err() && heron.try_recv().is_err(),
        "wanted no machine beside asked of a carry to kestrel"
    );
    assert!(
        told_and_kept(dir.path(), "kestrel"),
        "wanted its session told once and its carry to kestrel kept"
    );
}
