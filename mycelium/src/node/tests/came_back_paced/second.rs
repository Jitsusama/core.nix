//! The second session of one failed carry.
//!
//! The node says the word of every session a failed carry left
//! before it turns to the first of them, and each it turns to may
//! keep it its whole wait. So each is noted before any word is
//! said, never as its own turn comes: the second's holder may run
//! it on its word while the node still waits on the first.

use super::*;

/// Has JETTYS's session stand on skiff and leave for the carry of
/// HARBOR's that began at `began`: its carry kept on skiff's record,
/// its done file written, and its session closed. The session as
/// the carry held it.
pub(super) fn jetty_leaves_too(skiff: &Shared<Memory>, began: jiff::Timestamp) -> Session {
    present(skiff, "s-jetty", "JETTYS");
    let session = (skiff.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-jetty")
        .expect("its session stands here");
    let carry = json!({"at": began.to_string(), "by": "KESTRL", "session": "s-jetty",
                       "address": "JETTYS", "quest": QUEST, "from": "skiff", "to": "tern",
                       "why": "skiff is short of memory", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let left = began.max(jiff::Timestamp::now());
    let done = json!({"session": "s-jetty", "at": left.to_string()});
    let file = handover_of(skiff).join("s-jetty.done.json");
    fs::write(&file, done.to_string()).expect("it left");
    (fs::File::options().write(true).open(&file))
        .and_then(|file| file.set_modified(left.into()))
        .expect("it is dated");
    let ended = json!({"session": "s-jetty", "addresses": ["JETTYS"], "fence": "none"});
    skiff.store.start_here("s-jetty", ended, false);
    skiff.read_sessions();
    session
}

// HARBOR's session and JETTYS's leave for one carry, which fails.
// A hold still names HARBOR's, so the node waits on it, JETTYS's
// word standing all the while. Two returns of JETTYS's are laid as
// the node keeps them: as its word is first seen, with the node
// still on HARBOR's, its third is counted already.
#[tokio::test]
async fn the_second_session_of_a_carry_is_noted_before_its_node_turns_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, harbor) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let began = leaves_for_a_carry(&skiff, 30);
    let both = [harbor, jetty_leaves_too(&skiff, began)];
    for minutes in [20, 10] {
        let earlier = began - jiff::SignedDuration::from_mins(minutes);
        skiff.carry_returns.note("s-jetty", earlier);
    }
    let now = jiff::Timestamp::now();
    assert_eq!(
        skiff.carry_returns.again("s-jetty", now),
        None,
        "two are counted before the carry fails"
    );
    let failed = ("push".to_owned(), WHY.to_owned());
    let orderer = ("KESTRL", None);
    let ended = Err(Some(&failed));
    let failing = skiff.carried_on_ended(&skiff, &both, (QUEST, "tern"), orderer, began, ended);
    tokio::pin!(failing);
    tokio::time::timeout(PATIENCE, async {
        loop {
            // The pause is taken first where both are ready, so a
            // stall as long as the node's wait on HARBOR's still
            // has the word looked for before the node turns to
            // JETTYS's.
            tokio::select! {
                biased;
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
                () = &mut failing => panic!("it ended before the word was seen"),
            }
            if word_left(&skiff, "s-jetty").is_some() {
                break;
            }
        }
    })
    .await
    .expect("the second's word is left as the node waits on the first");
    assert!(
        skiff.carry_returns.again("s-jetty", now).is_some(),
        "its third return is counted as its word stands, the node still on the first"
    );
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once both were turned to");
}
