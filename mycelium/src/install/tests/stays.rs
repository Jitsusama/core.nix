//! How long an end stands that was started as the build the end
//! before it ran as, which ended for the build this one hears
//! installed.

use super::*;

// An end that ended for another build than this one hears
// installed, or ran as another, was not started as the same build
// again: it ends at its first look and says nothing more.
#[tokio::test(start_paused = true)]
async fn an_end_whose_last_ended_otherwise_ends_at_its_first_look() {
    let keyed = PathBuf::from("/store/keyed/bin/mycelium");
    let path = PathBuf::from("/store/path/bin/mycelium");
    let other = PathBuf::from("/store/other/bin/mycelium");
    let says = || std::future::ready(Ok(path.clone()));
    for before in [
        Ended {
            ran: keyed.clone(),
            installed: other.clone(),
            times: 9,
        },
        Ended {
            ran: other.clone(),
            installed: path.clone(),
            times: 9,
        },
    ] {
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&keyed, || Some(path.clone()), says, Some(&before));
        let newer = tokio::time::timeout(LOOK_EVERY * 30, ended).await;
        assert_eq!(newer.ok(), Some(path.clone()), "the build installed");
        assert_eq!(started.elapsed(), LOOK_EVERY, "at its first look");
    }
    assert_eq!(crate::lines::said(), [""; 0], "and nothing is said of it");
}
