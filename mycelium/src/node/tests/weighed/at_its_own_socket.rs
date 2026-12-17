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
