//! A token held that runs out with none minted in its place: what
//! the lender's log says of its end, once, and why nothing stands
//! where it stood. Time is the number each call is given, so nothing
//! waits on the clock.

use super::*;

/// Why a mint by [`failing`]'s command fails, as the log says it.
const FAILED: &str = "its mint failed: its command ended exit status: 1";

/// What the log says of `delta`'s token, which ended at `until`, run
/// out for `why`.
fn ran_out(until: i64, why: &str) -> String {
    format!(
        "mycelium: the delta feed ran out at {} with none minted in its place: {why}",
        feeds::stamp(until)
    )
}

/// The feeds file's word for `delta` minted by a command that fails.
fn failing() -> serde_json::Value {
    json!({"delta": {"command": ["/bin/sh", "-c", "exit 1"]}})
}

/// The feeds file's word for `delta` minted as a token that ends at
/// `until`.
fn ending(until: i64) -> serde_json::Value {
    let prints = format!("printf '%s\\n' '{}'", lasting(until));
    json!({"delta": {"command": ["/bin/sh", "-c", prints]}})
}

/// Each line the log holds of a feed's end, in order.
fn ends_said() -> Vec<String> {
    crate::lines::said_holding("feed ran out")
}

// A mint that fails is said once while its reason stays the same,
// which may be a day before the token held runs out, so a log read
// at the hour a worker lost its feed says nothing of it. The end
// itself is said, once, with why nothing stands in the token's place.
#[tokio::test]
async fn a_token_that_runs_out_with_its_mint_failing_is_said_once_with_why() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&failing());
    feeding.feeds.fed(NOW + DAY - 1).await;
    assert_eq!(
        ends_said(),
        Vec::<String>::new(),
        "a token that stands a second more hasn't run out"
    );
    feeding.feeds.fed(NOW + DAY).await;
    feeding.feeds.fed(NOW + DAY + 300).await;
    assert_eq!(
        ends_said(),
        [ran_out(NOW + DAY, FAILED)],
        "its end is said once, with why none was minted, however often it is asked for"
    );
}

// A file that isn't taken mints nothing, so the token held runs out
// with no mint tried: its end says the file is why, as health does,
// never a mint's failing.
#[tokio::test]
async fn a_token_that_runs_out_with_its_file_not_taken_says_the_file_is_why() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    fs::set_permissions(feeding.feeds.file(), fs::Permissions::from_mode(0o666))
        .expect("opened to all");
    feeding.feeds.fed(NOW + DAY).await;
    feeding.feeds.fed(NOW + DAY + 1).await;
    let (state, why) = feeding.health(NOW + DAY);
    assert_eq!(state, "refused", "health says the file isn't taken: {why}");
    assert_eq!(
        ends_said(),
        [ran_out(NOW + DAY, &why)],
        "its end is said once, with why its file isn't taken"
    );
}

// What was said of one token's end says nothing of the next: a token
// minted after it that runs out in its turn is said in its turn.
#[tokio::test]
async fn a_token_minted_after_one_ran_out_is_said_in_its_turn_when_it_runs_out() {
    let feeding = Feeding::printing(&lasting(NOW + DAY));
    feeding.feeds.fed(NOW).await;
    feeding.names(&failing());
    feeding.feeds.fed(NOW + DAY).await;
    feeding.names(&ending(NOW + 3 * DAY));
    let fed = feeding.feeds.fed(NOW + DAY + 300).await;
    assert_eq!(
        fed.len(),
        1,
        "a token is minted once the failed mint rested"
    );
    feeding.names(&failing());
    feeding.feeds.fed(NOW + 3 * DAY).await;
    assert_eq!(
        ends_said(),
        [ran_out(NOW + DAY, FAILED), ran_out(NOW + 3 * DAY, FAILED)],
        "each token's end is said, the second as the first was"
    );
}
