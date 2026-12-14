//! The tests of a sprout asked at the node's own socket under its
//! asker's own name for it. An asker that hears no answer in time
//! can't tell a sprout that never came from one still landing, so it
//! asks again; under the name it gave the first, the session that
//! began is answered and no second is begun, as a start's name does
//! for a start and a worker socket's sprout does there. A name that
//! is none is refused, and a named sprout no session of which showed
//! is told its name begins nothing more.

use super::*;

/// The name each sprout here is asked under.
const NAME: &str = "01J-tea";

/// A person's sprout of new work on skiff, begun in `dir`'s harbour
/// under the name `name`, read off its line as the socket reads one.
fn named(dir: &Path, name: &str) -> Sprout {
    let folder = dir.join("harbour");
    fs::create_dir_all(&folder).expect("a folder to work in");
    let line = json!({"words": ["make", "tea"], "folder": folder, "on": "skiff", "once": name});
    serde_json::from_value(line).expect("a sprout may name its start")
}

/// The hold the holder in `dir` was asked to begin once `sprouting`
/// started it. What it was given is taken away, so what a second
/// holder would be given is looked for afresh.
async fn asked_to_hold<T: std::fmt::Debug>(
    dir: &Path,
    sprouting: &mut (impl Future<Output = T> + Unpin),
) -> String {
    let given = holder_given(dir, sprouting).await;
    fs::remove_file(dir.join("given")).expect("what the holder was given");
    given_after(&given, "--id").to_owned()
}

/// Holds `held` in `dir` for real: its program, and what lets the
/// hold go as the test ends.
fn holds(dir: &Path, held: &str) -> (u32, LetGo) {
    let (holder, program) = holds_for_real(&dir.join("held"), held);
    (program, LetGo(vec![holder, program]))
}

/// The hold and the address `answer` says started, within the tests'
/// patience.
async fn started_as(answer: impl Future<Output = Answer>) -> (String, Option<String>) {
    let answer = tokio::time::timeout(PATIENCE, answer)
        .await
        .expect("it answers once a session of it is present");
    let Answer::Ok(Response::Started(started)) = answer else {
        panic!("the person's sprout starts here: {answer:?}");
    };
    (started.held, started.address)
}

// The first ask landed and was answered, or its answer was lost: the
// ask after it under the same name is answered that session, by its
// hold and its address, and no second holder is started.
#[tokio::test]
async fn a_sprout_asked_again_under_its_name_is_answered_the_session_that_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let first = skiff.sprouted_within(named(dir.path(), NAME), PATIENCE);
    tokio::pin!(first);
    let held = asked_to_hold(dir.path(), &mut first).await;
    let (program, _let_go) = holds(dir.path(), &held);
    present_running(&skiff, ("s-tea", "TEA001"), program);
    let first = started_as(first).await;

    let again = started_as(skiff.sprouted_within(named(dir.path(), NAME), PATIENCE)).await;

    let tea = Some("TEA001".to_owned());
    assert_eq!(first, (held.clone(), tea.clone()), "the first is answered");
    assert_eq!(again, (held, tea), "asked again, the same session");
    assert!(
        !dir.path().join("given").exists(),
        "one holder is started for the two asks"
    );
}

// The ask again comes while the first is still landing, as it does
// where a start takes longer than its asker waits: it waits on that
// start, and both are answered the one session.
#[tokio::test]
async fn a_sprout_asked_again_while_the_first_lands_waits_on_it_and_begins_no_second() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let first = skiff.sprouted_within(named(dir.path(), NAME), PATIENCE);
    tokio::pin!(first);
    let held = asked_to_hold(dir.path(), &mut first).await;
    let again = skiff.sprouted_within(named(dir.path(), NAME), PATIENCE);
    tokio::pin!(again);
    // Nothing has landed to answer it by, so its wait is given a bound.
    let early = tokio::time::timeout(Duration::from_millis(300), &mut again).await;
    assert!(
        early.is_err(),
        "the ask again is answered only once the first lands: {early:?}"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the ask again starts no holder of its own"
    );
    let (program, _let_go) = holds(dir.path(), &held);
    present_running(&skiff, ("s-tea", "TEA001"), program);

    let (first, again) = tokio::join!(started_as(first), started_as(again));

    let tea = Some("TEA001".to_owned());
    assert_eq!(first, (held.clone(), tea.clone()), "the first is answered");
    assert_eq!(again, (held, tea), "and the ask again the same session");
}

// A name of no bytes names nothing an ask again could join, so the
// sprout is refused in a start's words for it and no holder starts.
#[tokio::test]
async fn a_sprout_named_in_no_bytes_is_refused_and_begins_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let refused = skiff.sprouted_within(named(dir.path(), ""), PATIENCE);
    let refused = tokio::time::timeout(PATIENCE, refused)
        .await
        .expect("it is refused at once");
    let Answer::Err(why) = refused else {
        panic!("a name of no bytes is refused: {refused:?}");
    };
    assert_eq!(
        why, "a start's name is 1 to 64 bytes, and this one is 0",
        "a name of no bytes is refused in a start's words for it"
    );
    assert!(
        !dir.path().join("given").exists(),
        "a sprout refused for its name starts no holder"
    );
}

// A named sprout no session of which showed stays held to its name
// for the hour its start counts, so its asker is told, after why,
// that asking again under it begins nothing and what does.
#[tokio::test]
async fn a_named_sprout_never_present_is_told_its_name_begins_nothing_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    let sprouting = skiff.sprouted_within(named(dir.path(), NAME), Duration::from_secs(1));
    tokio::pin!(sprouting);
    let held = asked_to_hold(dir.path(), &mut sprouting).await;
    let _held = holds(dir.path(), &held);
    let sprouted = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once its patience is spent");
    let Answer::Err(why) = sprouted else {
        panic!("no session of it was present: {sprouted:?}");
    };
    let stays = "; its name stays held to that start for the hour it counts, so asking again \
                 under it begins nothing more, and a sprout under another name begins anew";
    let unseen =
        format!("it started on skiff as {held}, but no session of it was present within 1 seconds");
    assert_eq!(
        why,
        format!("{unseen}, so it was ended{stays}"),
        "its refusal ends by saying its name stays"
    );
    // Asked again, it is answered the start it ended: it waits as
    // long again for a session of it, and finds nothing left to end.
    let again = skiff.sprouted_within(named(dir.path(), NAME), Duration::from_secs(1));
    let again = tokio::time::timeout(PATIENCE, again)
        .await
        .expect("it answers once its patience is spent again");
    let gone = format!("nothing is held as {held}; `mycelium holds` lists what is");
    assert_eq!(
        again,
        Answer::Err(format!("{unseen}, so ending it failed: {gone}{stays}")),
        "it is answered the start it ended"
    );
    assert!(
        !dir.path().join("given").exists(),
        "an ask again under a name that stays begins no holder"
    );
}
