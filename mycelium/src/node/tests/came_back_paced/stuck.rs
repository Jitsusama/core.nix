//! A word the node couldn't take back.
//!
//! Where the node means to take a word back and can't, the word
//! still stands in the handover, and the session's own holder may
//! run the session on it: the note laid ahead of it stays.

use super::unsaid::{ends_unbrought, is_seen_on_tern, third_is_given_its_word, told_seen_on_tern};
use super::*;

/// A folder closed to writes, opened to its own account again as
/// this goes, so that what holds it can be cleared away.
struct Closed(PathBuf);

impl Closed {
    fn to_writes(folder: PathBuf) -> Self {
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o500)).expect("it is closed");
        Self(folder)
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

// The session is seen where its carry went as the node's wait ends,
// so the node means to take its word back, and its handover is
// closed to writes by then: the word can't be taken away and still
// stands. The note stays, the third, and an agent's next carry
// waits.
#[tokio::test]
async fn a_failed_carry_whose_word_couldnt_be_taken_back_is_counted() {
    if rustix::process::geteuid().is_root() {
        // Root writes whatever a folder's mode says, so the word is
        // taken away all the same and nothing here is held.
        eprintln!(
            "run as root, which writes whatever a folder's mode says, so this run held \
             nothing of whether a word that couldn't be taken back is counted"
        );
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session) = keeping_no_carry(carried_on(dir.path(), "KESTRL"));
    vouches(&mut skiff, AGENT);
    let (first, failing, join) = third_is_given_its_word(dir.path(), &skiff, &session).await;
    is_seen_on_tern(&skiff).await;
    let closed = Closed::to_writes(handover_of(&skiff));
    ends_unbrought(dir.path(), &skiff, failing, join).await;
    drop(closed);
    assert!(
        told_seen_on_tern(&skiff),
        "the node starts nothing since it is seen on tern"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "its word couldn't be taken back, so it still stands"
    );
    (skiff.store.remove_presence("s-harbour", "tern")).expect("tern's word of it goes");
    present(&skiff, "s-harbour", "HARBOR");
    assert_eq!(
        harbor_asks(&skiff, AGENT).await,
        waits_from(first),
        "the carry whose word still stands is counted"
    );
}
