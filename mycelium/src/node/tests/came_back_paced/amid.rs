//! A return its holder made while the node still said its words.
//!
//! The node says the word of each done file a failed carry left one
//! by one, and waits before each for the hold on it. So the word of
//! the first stands while the node waits on the next, and its
//! session's own holder may run it on that word then: the harness
//! sets its done file aside as its log opens, and the word, read
//! once the words are all said, answers no done file. So whether
//! the node said a word of a session is judged by what it answered
//! as it said it, and by no read of the handover after.

use super::second::jetty_leaves_too;
use super::*;

// HARBOR's session and JETTYS's leave for one carry, which fails,
// and a carry holds JETTYS's done file, so the node waits for that
// hold once HARBOR's word stands. A thread sets HARBOR's done file
// aside as soon as it sees the word, as its holder's harness does,
// and lets JETTYS's go. The join's hold still names HARBOR's, so
// the node starts nothing: the note laid ahead of its word, its
// third, stays. Where the thread is too late for the node's wait
// the note stays all the same, so load can't fail this: such a run
// holds nothing of the rule, leaves JETTYS's no word, and says so.
#[tokio::test]
async fn a_return_made_as_the_node_says_a_later_word_is_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, harbor) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    let _join = joined(dir.path(), "5e551011");
    vouches(&mut skiff, AGENT);
    let began = leaves_for_a_carry(&skiff, 30);
    let both = [harbor, jetty_leaves_too(&skiff, began)];
    for minutes in [20, 10] {
        let earlier = began - jiff::SignedDuration::from_mins(minutes);
        skiff.carry_returns.note("s-harbour", earlier);
    }
    let handover = handover_of(&skiff);
    let held = through::held(&handover, "s-jetty", Duration::ZERO)
        .expect("its hold is asked for")
        .expect("nothing else holds it");
    let aside = std::thread::spawn({
        let handover = handover.clone();
        move || {
            let until = std::time::Instant::now() + PATIENCE;
            while std::time::Instant::now() < until {
                if through::failed_stands(&handover, "s-harbour") {
                    let gone = fs::remove_file(handover.join("s-harbour.done.json"));
                    drop(held);
                    return gone.is_ok();
                }
                std::thread::sleep(Duration::from_millis(1));
            }
            false
        }
    });
    let failed = ("push".to_owned(), WHY.to_owned());
    let orderer = ("KESTRL", None);
    let ended = Err(Some(&failed));
    let failing = skiff.carried_on_ended(&skiff, &both, (QUEST, "tern"), orderer, began, ended);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its wait on the hold that names HARBOR's is over");
    assert!(
        aside.join().expect("the thread ends"),
        "HARBOR's done file is set aside once its word stands"
    );
    if !through::failed_stands(&handover, "s-jetty") {
        eprintln!(
            "the thread let JETTYS's hold go after the node's wait for it, so this run \
             held nothing of whether a word said is judged by its saying's answer"
        );
    }
    assert!(
        (skiff.carry_returns)
            .again("s-harbour", jiff::Timestamp::now())
            .is_some(),
        "the return made as the node said JETTYS's word is counted, its third"
    );
}
