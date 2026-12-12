//! A feed's `every_s` beside a token that says its own `exp`: what
//! each of the two says of when the token is minted again. Time is the
//! number each call is given, so nothing waits on the clock.

use super::*;

/// How often the feed of these cases says its token is minted again,
/// in seconds: six hours.
const SIX_HOURS: i64 = 6 * 60 * 60;

/// The feeds file's word for `delta` minted by `command` every `every`
/// seconds.
fn every(command: &serde_json::Value, every: i64) -> serde_json::Value {
    json!({"delta": {"command": command, "every_s": every}})
}

/// A command that counts as `feeding`'s own does, then fails.
fn failing(feeding: &Feeding) -> serde_json::Value {
    let counted = format!("printf . >> '{}'; exit 1", feeding.mints_file().display());
    json!(["/bin/sh", "-c", counted])
}

/// What is fed of `delta` while its token says it ends a day on.
fn a_days() -> [Fed; 1] {
    [handed("delta", &lasting(NOW + DAY), NOW + DAY)]
}

// A token's maker may stop honouring it long before the `exp` it
// says, and its lender can't tell: it would feed a dead token till
// two hours short of that `exp`. So a feed's `every_s` bounds a
// token that says an `exp` too: it is minted again once that long
// has passed since its mint, and the next is counted from there.
#[tokio::test]
async fn a_dated_token_is_minted_again_once_its_feeds_every_s_has_passed() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.names(&every(&feeding.command, SIX_HOURS));
    feeding.feeds.fed(NOW).await;
    feeding.feeds.fed(NOW + SIX_HOURS - 1).await;
    assert_eq!(
        feeding.mints(),
        1,
        "the control: not sooner than its every_s"
    );
    let fed = feeding.feeds.fed(NOW + SIX_HOURS).await;
    assert_eq!(
        feeding.mints(),
        2,
        "its every_s gone, it is minted again with eighteen hours of its exp left"
    );
    assert_eq!(fed, a_days(), "and the one minted is fed to its own exp");
    feeding.feeds.fed(NOW + 2 * SIX_HOURS - 1).await;
    assert_eq!(
        feeding.mints(),
        2,
        "the next every_s is counted from that mint, not from the first"
    );
}

// The feeds file is read afresh at each ask, so an `every_s` a feed
// says only later bounds the token already held: a lender needn't
// start again to be rid of one its maker dropped. Till the file
// says one, the token is minted by its `exp` alone.
#[tokio::test]
async fn an_every_s_a_feed_says_later_bounds_the_dated_token_it_holds() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.feeds.fed(NOW + SIX_HOURS).await;
    assert_eq!(
        feeding.mints(),
        1,
        "the control: a feed saying no every_s mints by its token's exp alone"
    );
    feeding.names(&every(&feeding.command, SIX_HOURS));
    feeding.feeds.fed(NOW + SIX_HOURS).await;
    assert_eq!(
        feeding.mints(),
        2,
        "the file says every_s now, and that long has passed since the mint"
    );
}

// A mint tried because its feed's `every_s` passed may fail, as any
// may. The token held says it stands, so it is fed on, and the mint
// waits its five minutes before it is tried again, as one that
// failed with the token running short does.
#[tokio::test]
async fn a_mint_that_fails_at_its_every_s_keeps_the_dated_token_and_waits() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.names(&every(&feeding.command, 600));
    feeding.feeds.fed(NOW).await;
    feeding.names(&every(&failing(&feeding), 600));
    let fed = feeding.feeds.fed(NOW + 600).await;
    assert_eq!(
        feeding.mints(),
        2,
        "a mint is tried once its every_s is gone"
    );
    assert_eq!(fed, a_days(), "it failed, and the token held is fed on");
    feeding.feeds.fed(NOW + 600 + 299).await;
    assert_eq!(
        feeding.mints(),
        2,
        "a failed mint isn't tried again at once"
    );
    feeding.feeds.fed(NOW + 600 + 300).await;
    assert_eq!(feeding.mints(), 3, "it is tried again five minutes on");
}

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
