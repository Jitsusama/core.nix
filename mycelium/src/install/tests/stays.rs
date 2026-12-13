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

// What starts an end may name a build by a path of its own,
// whatever the search path names. An end that ends for the path's
// build is then started as the old one again, so ending at its
// first look changes nothing: it stays, longer after each such end.
#[tokio::test(start_paused = true)]
async fn an_end_started_as_the_same_build_again_stays_longer_each_time() {
    let keyed = PathBuf::from("/store/keyed/bin/mycelium");
    let path = PathBuf::from("/store/path/bin/mycelium");
    let next = PathBuf::from("/store/next/bin/mycelium");
    let says = || std::future::ready(Ok(path.clone()));
    for (times, looks) in [(1, 2), (2, 4), (3, 8), (5, 32), (6, 60), (40, 60)] {
        let before = Ended {
            ran: keyed.clone(),
            installed: path.clone(),
            times,
        };
        let started = tokio::time::Instant::now();
        let ended = replaced_as(&keyed, || Some(path.clone()), says, Some(&before));
        let newer = tokio::time::timeout(LOOK_EVERY * 90, ended).await;
        assert_eq!(newer.ok(), Some(path.clone()), "it ends for it at last");
        assert_eq!(
            started.elapsed(),
            LOOK_EVERY * looks,
            "after {times} such ends in a row"
        );
    }
    assert_eq!(
        crate::lines::said().first().map(String::as_str),
        Some(
            "mycelium: this end runs /store/keyed/bin/mycelium, as the end before it \
             did that ended for /store/path/bin/mycelium, so what starts an end of \
             this link names that build itself, whatever the search path names, and \
             ending for it again changes nothing: this end stays 2 min from its \
             start before it does. Have the link key's command, or the program that \
             starts this end, name /store/path/bin/mycelium"
        ),
        "said with how long it stays and what mends it"
    );
    assert_eq!(
        crate::lines::said().len(),
        6,
        "once an end, at its first look"
    );

    // Another build installed while it stays ends it at once.
    let before = Ended {
        ran: keyed.clone(),
        installed: path.clone(),
        times: 6,
    };
    let mut asked = 0;
    let says = || {
        asked += 1;
        std::future::ready(Ok(if asked < 3 {
            path.clone()
        } else {
            next.clone()
        }))
    };
    let started = tokio::time::Instant::now();
    let ended = replaced_as(&keyed, || Some(path.clone()), says, Some(&before));
    let newer = tokio::time::timeout(LOOK_EVERY * 90, ended).await;
    assert_eq!(newer.ok(), Some(next.clone()), "the build installed since");
    assert_eq!(
        started.elapsed(),
        LOOK_EVERY * 3,
        "at the look that heard it"
    );
}
