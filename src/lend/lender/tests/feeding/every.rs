//! A feed's `every_s` beside a token that says its own `exp`: what
//! each of the two says of when the token is minted again. Time is the
//! number each call is given, so nothing waits on the clock.

use super::*;

// A token that says when it ends is minted again as that end runs
// short, whatever its feed's `every_s`: one lasting an hour whose
// feed says a day is minted again past halfway through its life,
// never left to run out for the day its feed says.
#[tokio::test]
async fn a_dated_token_is_minted_again_as_its_end_runs_short_though_its_feed_says_longer() {
    let hour = 60 * 60;
    let feeding = Feeding::printing(&lasting(NOW + hour));
    feeding.names(&json!({"delta": {"command": feeding.command, "every_s": DAY}}));
    feeding.feeds.fed(NOW).await;
    feeding.feeds.fed(NOW + hour / 2).await;
    assert_eq!(
        feeding.mints(),
        1,
        "the control: not before it is halfway through its life"
    );
    feeding.feeds.fed(NOW + hour / 2 + 1).await;
    assert_eq!(
        feeding.mints(),
        2,
        "past halfway it is minted again, the day its feed says not yet gone"
    );
}
