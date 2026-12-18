//! A session held for a test ([`holds_for_real`]) in a folder whose
//! path is longer than a socket's may be. A run's temporary folder is
//! as long as whoever starts the run makes it, and a case that holds
//! a session beneath it is judged by what it asks, never by where it
//! was run: the hold lies there as any does, its socket at the path a
//! holder's is read by.

use super::*;

/// More bytes than a socket's path may hold on any system the crate
/// is built for, so a folder so named is past it wherever it lies.
const PAST_A_SOCKETS_PATH: usize = 120;

#[test]
fn a_session_is_held_for_real_in_a_folder_longer_than_a_sockets_path() {
    use std::os::unix::fs::FileTypeExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("h".repeat(PAST_A_SOCKETS_PATH));
    let (holder, program) = holds_for_real(&held, "e0r1");
    let _let_go = LetGo(vec![holder, program]);
    let lies = fs::symlink_metadata(hold::socket(&held, "e0r1")).map(|it| it.file_type());
    assert!(
        lies.as_ref().is_ok_and(FileTypeExt::is_socket),
        "a socket lies at the path a holder's is read by: {lies:?}"
    );
    let listed: Vec<String> = hold::held(&held).into_iter().map(|one| one.id).collect();
    assert_eq!(
        listed,
        ["e0r1"],
        "it is listed as held by a holder that runs"
    );
}
