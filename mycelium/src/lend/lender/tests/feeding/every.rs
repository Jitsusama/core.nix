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

// A feed's `every_s` is read from the file at each ask and counted
// from the mint held, so one raised later holds the token for the
// longer while it says now: the token isn't minted at the while the
// file said when it was.
#[tokio::test]
async fn an_every_s_raised_later_counts_from_the_mint_by_what_the_file_says_now() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.names(&every(&feeding.command, 600));
    feeding.feeds.fed(NOW).await;
    feeding.names(&every(&feeding.command, SIX_HOURS));
    feeding.feeds.fed(NOW + 600).await;
    assert_eq!(
        feeding.mints(),
        1,
        "the while the file said at its mint has passed, and it says a longer one now"
    );
    feeding.feeds.fed(NOW + SIX_HOURS - 1).await;
    assert_eq!(
        feeding.mints(),
        1,
        "the control: not sooner than the every_s the file says now"
    );
    feeding.feeds.fed(NOW + SIX_HOURS).await;
    assert_eq!(
        feeding.mints(),
        2,
        "it is minted again that long after its mint"
    );
}

// A machine's clock may be set back. A token minted before then was
// minted in what is now the time to come: no `every_s` has passed
// since, and its end is further off than it was, so nothing is
// minted, it is fed on, and health finds nothing wrong with it.
#[tokio::test]
async fn a_clock_set_back_mints_nothing_and_health_says_answering() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.names(&every(&feeding.command, SIX_HOURS));
    feeding.feeds.fed(NOW).await;
    let fed = feeding.feeds.fed(NOW - DAY).await;
    assert_eq!(
        feeding.mints(),
        1,
        "a mint a day ahead of the clock isn't one its every_s has passed since"
    );
    assert_eq!(fed, a_days(), "and the token held is fed on");
    assert_eq!(
        feeding.health(NOW - DAY),
        ("answering".to_owned(), String::new()),
        "health says nothing of a clock set back"
    );
}

// A feed that says no `every_s` mints its token again only as its
// end runs short, with two hours of it left, and health warns only
// within the last hour. A mint that fails between the two is tried
// again every five minutes with the token standing, and health says
// nothing of it till that last hour.
#[tokio::test]
async fn a_mint_failed_for_a_feed_saying_no_every_s_isnt_said_while_its_token_stands_long() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&json!({"delta": {"command": failing(&feeding)}}));
    let short = NOW + DAY - feeds::MINTED_AGAIN_WITHIN + 1;
    let fed = feeding.feeds.fed(short).await;
    assert_eq!(feeding.mints(), 2, "a mint is tried as its end runs short");
    assert_eq!(fed, a_days(), "it failed, and the token held is fed on");
    assert_eq!(
        feeding.health(short),
        ("answering".to_owned(), String::new()),
        "more than an hour of it is left, so health says nothing yet"
    );
}

// A feed says `every_s` because its token's maker may drop the token
// long before the `exp` it says. A mint that fails once that while
// has passed leaves a token that may be dead already, fed on for as
// long as its `exp` says, and health said nothing of it till that
// end's last hour. So health says it from the first mint that
// fails, with how long the token held says it stands and why the
// mint failed, and says nothing more of it once a mint stands.
#[tokio::test]
async fn a_mint_that_fails_at_its_every_s_is_said_by_health_while_the_token_stands() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.names(&every(&feeding.command, 600));
    feeding.feeds.fed(NOW).await;
    feeding.names(&every(&failing(&feeding), 600));
    assert_eq!(
        feeding.health(NOW + 600),
        ("answering".to_owned(), String::new()),
        "the control: no mint has failed yet"
    );
    feeding.feeds.fed(NOW + 600).await;
    assert_eq!(
        feeding.health(NOW + 600),
        (
            "refused".to_owned(),
            "delta stands 85800 s more, and its mint failed: its command ended exit status: 1"
                .to_owned()
        ),
        "the first mint that fails is said, with how long the token says it stands"
    );
    feeding.names(&every(&feeding.command, 600));
    feeding.feeds.fed(NOW + 900).await;
    assert_eq!(feeding.mints(), 3, "five minutes on a mint stands");
    assert_eq!(
        feeding.health(NOW + 900),
        ("answering".to_owned(), String::new()),
        "and health says nothing more of the one that failed"
    );
}
