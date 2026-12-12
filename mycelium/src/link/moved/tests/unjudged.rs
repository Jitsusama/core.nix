//! The tests of what a link left unjudged says and how often, and of
//! how long an ask never said written is waited on. Kept apart from
//! `../../moved.rs` so that file stays under eight hundred lines.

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

// A link left unjudged for one reason said nothing of another that
// came after, for as long as it stood unjudged.
#[tokio::test(start_paused = true)]
async fn a_link_left_unjudged_for_another_reason_says_that_one_too() {
    let unjudged = "the link to wren is not judged at this move of this machine's own \
                    addresses, and ends only as any link does: ";
    let link = minded(true);
    moved_to(&link, 5).await;
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    moved_to(&link, 7).await;
    let Ask { answer, .. } = asked.try_recv().expect("wren is asked for a word");
    let _ = answer.send(Err("wren is asked nothing over this link".to_owned()));
    tokio::time::sleep(Duration::from_secs(2)).await;
    moved_to(&link, 5).await;
    let Ask { answer, .. } = asked.try_recv().expect("wren is asked for a word");
    let _ = answer.send(Err("wren is asked nothing over this link".to_owned()));
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        said_unjudged(),
        [
            format!("{unjudged}no link reaches wren now"),
            format!("{unjudged}wren is asked nothing over this link")
        ],
        "each reason is said, and once"
    );
}

// A link kept by what it carried in the ten seconds was judged to
// stand, yet the line stayed held back as though it had not been.
#[tokio::test(start_paused = true)]
async fn a_link_kept_by_what_it_carried_says_so_anew_when_left_unjudged_after() {
    let unjudged = "the link to wren is not judged at this move of this machine's own \
                    addresses, and ends only as any link does: no link reaches wren now";
    let mut link = minded(true);
    moved_to(&link, 5).await;
    let (mut asked, reaching) = link.asks.reach("wren", there());
    moved_to(&link, 7).await;
    let _unanswered = link.frames(&mut asked).await;
    tokio::time::sleep(Duration::from_secs(3)).await;
    link.far
        .write_all(b"a word\n")
        .await
        .expect("wren says one");
    tokio::time::sleep(Duration::from_secs(10)).await;
    assert!(!link.ended().await, "what it carried keeps the link");
    drop(reaching);
    moved_to(&link, 5).await;
    assert_eq!(
        said_unjudged(),
        [unjudged, unjudged],
        "it was judged to stand since, so it is said once more"
    );
}

/// Has wren's link refuse the ask of this move as the end of a link
/// skiff keeps does: the refusal given, and then the signal let go.
fn refused(asked: &mut mpsc::UnboundedReceiver<Ask>, why: &str) {
    let Ask {
        answer, written, ..
    } = asked.try_recv().expect("wren is asked for a word");
    let _ = answer.send(Err(why.to_owned()));
    drop(written);
}

// Pins of what stands. The reasons a link says were held one at a
// time, so a single remembered reason passed every test; the reason
// of an ask let go twice was held by none; and the wait on an ask
// never said written could be any length from a second to thirty.
#[tokio::test(start_paused = true)]
async fn reasons_that_alternate_are_each_said_once() {
    let unjudged = "the link to wren is not judged at this move of this machine's own \
                    addresses, and ends only as any link does: ";
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    for (last, why) in [(5, "one"), (7, "another"), (5, "one"), (7, "another")] {
        moved_to(&link, last).await;
        refused(&mut asked, why);
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    assert_eq!(
        said_unjudged(),
        [format!("{unjudged}one"), format!("{unjudged}another")],
        "four moves and two reasons by turns: each is said once"
    );
}

#[tokio::test(start_paused = true)]
async fn an_ask_let_go_twice_says_that_its_link_let_it_go() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    moved_to(&link, 5).await;
    drop(asked.try_recv().expect("wren is asked for a word"));
    tokio::time::sleep(Duration::from_secs(1)).await;
    drop(asked.try_recv().expect("the ask is put once more"));
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        said_unjudged(),
        [
            "the link to wren is not judged at this move of this machine's own addresses, \
          and ends only as any link does: its link let the ask go twice"
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn an_ask_never_said_written_is_waited_on_ten_seconds_and_no_longer() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    moved_to(&link, 5).await;
    let Ask { answer: _held, .. } = asked.try_recv().expect("wren is asked for a word");
    tokio::time::sleep(Duration::from_millis(9_500)).await;
    assert!(
        said_unjudged().is_empty(),
        "nine and a half seconds after its signal was let go, it is still waited on"
    );
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert_eq!(
        said_unjudged(),
        [
            "the link to wren is not judged at this move of this machine's own addresses, \
          and ends only as any link does: its ask waits where nothing says when it is \
          written"
        ],
        "and half a second past the ten it is said to wait unwritten"
    );
}

#[tokio::test(start_paused = true)]
async fn an_answer_that_comes_after_the_signal_was_let_go_is_a_word() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    moved_to(&link, 5).await;
    let Ask { answer, .. } = asked.try_recv().expect("wren is asked for a word");
    tokio::time::sleep(Duration::from_secs(5)).await;
    let _ = answer.send(Ok(crate::wire::Response::Sessions(Vec::new())));
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(
        said_unjudged().is_empty() && !link.ended().await && asked.try_recv().is_err(),
        "wren answered in the ten seconds: the link stands, judged, and is asked no more"
    );
}

// Over a link the other machine dialled, this end's own refusal
// comes after the signal was let go: the ask is handed to that
// link's own process, which refuses it a moment on. Read as the
// far machine's word, it had the link taken as judged with nothing
// asked of wren, and what left it unjudged said at no move.
#[tokio::test(start_paused = true)]
async fn a_refusal_that_comes_after_the_signal_was_let_go_leaves_the_link_unjudged() {
    let why = "wren dialled skiff, and no key pinned to that name let its link in";
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    for last in [5, 7] {
        moved_to(&link, last).await;
        let Ask { answer, .. } = asked.try_recv().expect("wren is asked for a word");
        tokio::time::sleep(Duration::from_secs(5)).await;
        let _ = answer.send(Err(why.to_owned()));
        tokio::time::sleep(Duration::from_secs(10)).await;
    }
    assert_eq!(
        said_unjudged(),
        [format!(
            "the link to wren is not judged at this move of this machine's own addresses, \
             and ends only as any link does: {why}"
        )],
        "refused five seconds after its signal went, at each of two moves: the link is \
         left unjudged, which is said once"
    );
}

// The reasons said were kept without end: a link refused in other
// words at each move said a line at each, and held every one.
#[tokio::test(start_paused = true)]
async fn a_link_says_no_more_than_eight_reasons_until_it_is_judged_again() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    for reason in 0..10_u8 {
        moved_to(&link, 5 + reason % 2).await;
        refused(&mut asked, &format!("reason {reason}"));
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
    assert_eq!(
        said_unjudged().len(),
        8,
        "ten moves and ten reasons: the ninth and the tenth are not said"
    );
    moved_to(&link, 5).await;
    let Ask {
        answer, written, ..
    } = asked.try_recv().expect("wren is asked for a word");
    let _ = written.map(|written| written.send(()));
    let _ = answer.send(Ok(crate::wire::Response::Sessions(Vec::new())));
    tokio::time::sleep(Duration::from_secs(2)).await;
    moved_to(&link, 6).await;
    refused(&mut asked, "reason 10");
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(
        said_unjudged().len(),
        9,
        "wren answered, so the link was judged, and a reason after that is said again"
    );
}
