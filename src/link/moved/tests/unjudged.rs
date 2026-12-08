//! The tests of how often a link left unjudged says so. Kept apart
//! from `../../moved.rs` so that file stays under eight hundred
//! lines.

use super::*;

/// What skiff's log says of wren's link left unjudged.
pub(super) fn said_unjudged() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("the link to wren is not judged "))
        .collect()
}

/// Moves what skiff sends from, and gives its links the two seconds
/// to see it and ask.
async fn moved_to(link: &Minded, last: u8) {
    *link.sends.lock().expect("what it sends from") = at([192, 0, 2, last]);
    tokio::time::sleep(Duration::from_secs(2)).await;
}

// The line was said at every move for a link that can't be judged,
// so under an address that flapped a node said one for each such
// link at each look.
#[tokio::test(start_paused = true)]
async fn a_link_left_unjudged_says_so_once_until_it_is_judged_again() {
    let unjudged = "the link to wren is not judged at this move of this machine's own \
                    addresses, and ends only as any link does: no link reaches wren now";
    let mut link = minded(true);
    for last in [5, 7, 5] {
        moved_to(&link, last).await;
    }
    assert_eq!(
        said_unjudged(),
        [unjudged],
        "three moves, and it is said at the first alone"
    );
    let (mut asked, reaching) = link.asks.reach("wren", there());
    moved_to(&link, 7).await;
    let ask = link.frames(&mut asked).await;
    let _ = ask
        .answer
        .send(Err("wren keeps no word of a take".to_owned()));
    tokio::time::sleep(Duration::from_secs(2)).await;
    drop(reaching);
    moved_to(&link, 5).await;
    assert_eq!(
        said_unjudged(),
        [unjudged, unjudged],
        "it was judged since, so it is said once more as it is left unjudged anew"
    );
}
