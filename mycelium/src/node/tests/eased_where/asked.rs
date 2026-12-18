//! Who may ask a strict session's carry to a machine of another
//! system: nobody.
//!
//! Each case judges the carry of skiff's one session, strictly
//! fenced, to tern, another of the person's own machines, which
//! holds its fences, as an asker a node hears would have it made.

use super::super::*;
use crate::declared::Kind;

/// How the refusal of HARBOR's carry to a Mac opens, whoever asked.
const ACROSS: &str = "HARBOR isn't carried to tern: tern runs macos, whose strict fence reads \
                      and writes other than linux's";

/// Each asker a node hears a carry of HARBOR from, by the name it is
/// judged under and for whom: the session on the node's own socket,
/// the session proved by the hold its presence came from, and a
/// program, whose asking the node makes under its own name, of a
/// session on that socket and of one proved by its hold.
fn askers() -> [(&'static str, ForWhom, &'static str); 4] {
    let (agent, node) = (ForWhom::AnAgent(Some(Kind::Strict)), "node@skiff");
    let program = ForWhom::AnAgent(Some(Kind::Fence));
    let held = ForWhom::AHold(Some(Kind::Fence), Kind::Fence);
    [
        ("HARBOR", agent, "itself"),
        ("HARBOR", held, "itself, proved by its hold"),
        (node, program, "a program"),
        (node, held, "a program, of one proved by its hold"),
    ]
}

/// Has tern say it runs `system`, holding its fences.
fn tern_runs(shared: &Shared<Memory>, system: &str) {
    let tern = facts::Machine {
        system: Some(system.to_owned()),
        fences_held: true,
        ..fenced("tern", &["remote"])
    };
    shared
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
}

/// How skiff's node judges the carry of HARBOR to tern that `by`
/// asks, for `for_whom`, with nothing kept and nobody told.
async fn judged(shared: &Shared<Memory>, by: &str, for_whom: ForWhom) -> Result<(), String> {
    let target = {
        let mut sessions = shared.lock().state.sessions().into_iter();
        sessions
            .find(|one| one.id == "s-harbour")
            .expect("its node lists it")
    };
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "skiff is short of memory"});
    shared
        .carry_judged_from_here(&target, "HARBOR", &said, (by, for_whom), json!({}))
        .await
        .map(|_| ())
}

// A session that read a stranger's text may choose itself no fence
// that reads more, and a carry asked for it is held to the same, so
// a way of asking the judge knows nothing of is shut too: no carry
// anyone asks takes a strict session to another system, and each
// goes within its own as it did.
#[tokio::test]
async fn no_carry_anyone_asks_takes_a_strict_session_to_another_system() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff(&socket, &["remote"]).await;
    let _stops = Stops(shared.stopped.clone());
    let now = jiff::Timestamp::now().as_millisecond();
    shared.store.mark_linked("tern", now).expect("standing");
    for (by, for_whom, asker) in askers() {
        tern_runs(&shared, "macos");
        let refused = judged(&shared, by, for_whom).await;
        assert!(
            refused.as_ref().is_err_and(|why| why.starts_with(ACROSS)),
            "asked by {asker}, it goes to no Mac: {refused:?}"
        );
        tern_runs(&shared, "linux");
        assert_eq!(
            judged(&shared, by, for_whom).await,
            Ok(()),
            "asked by {asker}, it goes to a machine of its own system"
        );
    }
}
