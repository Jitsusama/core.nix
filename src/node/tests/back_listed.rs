//! Where a session its node still lists comes back after its carry
//! failed, by what its carry's line keeps of the folder it ran in.

use super::begins_again::booked_last;
use super::carry_failed::{carried_on_listed_keeping, carry_fails, given_and_held};
use super::stop_let_go::eases;
use super::*;

// Our council on the case of a paced carry's listed session
// (000304, 11 December 2026, `stop_let_go.rs`): its folder is said
// twice, by the presence and by the carry's line, so it can't tell
// which the node read. A line kept before 10 December 2026 keeps
// no folder: the start that brings the session back names none,
// the row skiff lists gives the one its presence says, and the
// resume begins there all the same.
#[tokio::test]
async fn a_listed_session_whose_carrys_line_keeps_no_folder_is_resumed_where_its_presence_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listed = carried_on_listed_keeping(dir.path(), "node@skiff", &json!({}));
    let (skiff, session, began) = eases(dir.path(), listed);
    assert_eq!(
        skiff.back_start("s-harbour").folder,
        None,
        "the start that brings it back names no folder, its carry's line keeping none"
    );
    let why = "pi-carry failed: the snapshot was refused";
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("push", why));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        given.ends_with(&["pi", "--session", "s-harbour"].map(str::to_owned)),
        "its holder is given pi's resume of the session: {given:?}"
    );
    let harbour = dir.path().join("harbour");
    assert_eq!(
        Path::new(given_after(&given, "--folder")),
        harbour,
        "in the folder its presence says it ran in: {given:?}"
    );
    let back = booked_last(dir.path());
    assert_eq!(
        (&back["resumes"], &back["reopens"]),
        (&json!("s-harbour"), &json!("s-harbour")),
        "booked as that session's resume, reopening the row skiff lists: {back}"
    );
}
