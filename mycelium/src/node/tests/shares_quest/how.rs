//! The word a node's answer to a session's share says beside its
//! sentence: how the quest stands, for a program to read.

use super::*;

// A program could read how the quest stood only out of the answer's
// sentence, by its letters. The answer says it as one word of three
// beside the sentence, which stays as it was. Both are read here at
// `Ok.Shared`, off a node's own answer: programs already out read
// the sentence at that path (tests/share_read.rs names them).
#[tokio::test]
async fn a_sessions_share_is_answered_how_the_quest_stands_in_a_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_given_a_session_alone(dir.path(), &store).await;
    let top = "QEST-20261212-TOP001";
    let child = "QEST-20261212-CHLD01";
    made_here(dir.path(), MADE);
    made_here(dir.path(), top);
    let under = places(dir.path()).join("quests").join(child);
    fs::create_dir_all(&under).expect("the folder of the one under it");
    let readme = format!("---\nparent: {top}\n---\n# Under it\n");
    fs::write(under.join("README.md"), readme).expect("its README");
    let shares = skiff.shares.as_ref().expect("skiff shares");
    shares
        .offer(child, &[])
        .expect("the one under it is shared");

    for (id, how) in [(MADE, "now"), (MADE, "already"), (top, "above")] {
        let answer = asks(&skiff, share_of(id)).await;
        let told = &answer["Ok"]["Shared"];
        assert_eq!(told["how"], json!(how), "how {id} stands: {answer}");
        let said = told["said"].as_str().unwrap_or_default();
        assert!(
            said.starts_with(&format!("{id} is shared here")),
            "beside the sentence, which stands: {answer}"
        );
    }
    skiff
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}
