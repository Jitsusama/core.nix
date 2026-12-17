//! The chain's tests of when a long one starts again: once Joel has been
//! away an hour the machine watched, at its longest whoever is there, and
//! at once for a new recipient.

use std::time::Duration;

use super::*;
use crate::backup::describe;
use crate::presence::{Presence, Sign};
use crate::testing::{ChainScene, age_key, seen_last};

#[test]
fn test_a_long_chain_keeps_growing_with_someone_at_the_machine_and_starts_again_once_away() {
    let (scene, mark, remote, _) = ChainScene::long_at_two_bundles_with_someone_at_the_machine();
    scene.change("Three");

    let grown = scene.back_up(&remote).unwrap();

    assert_eq!(grown.sealed.as_deref(), Some("bundles/000003.bundle.age"));
    assert_eq!(
        grown.checkpoint_waits,
        Some(Waiting {
            bundles: 3,
            sign: Sign::Mark
        })
    );
    assert!(grown.pushed, "{}", describe(&grown));
    assert_eq!(scene.published().len(), 3);

    // Gone, and the machine awake to watch an hour of it.
    std::fs::remove_file(mark).unwrap();
    scene.watched_away(Duration::from_hours(1));
    scene.change("Four");
    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(again.checkpoint_waits, None);
    assert_eq!(again.chain_at_longest, None);
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(scene.opened().head().unwrap(), again.commit);
}

#[test]
fn test_a_long_chain_keeps_growing_until_he_has_been_away_an_hour() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut remote = scene.remote_with(|limits| limits.checkpoint_after = 1);
    remote.presence = Presence {
        seen: Some(seen_last(scene.root(), Duration::from_mins(30))),
        within: Duration::from_mins(10),
        ..Presence::unknown()
    };
    scene.back_up(&remote).unwrap();
    scene.change("Two");

    let grown = scene.back_up(&remote).unwrap();

    assert_eq!(grown.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        grown.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Seen
        })
    );

    // The run half an hour in found him away and began the watch, which
    // the next, half an hour on, has kept for long enough.
    seen_last(scene.root(), Duration::from_mins(62));
    scene.watched_away(Duration::from_mins(52));
    scene.change("Three");
    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
}

#[test]
fn test_a_long_chain_keeps_growing_through_a_night_the_machine_slept() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut remote = scene.remote_with(|limits| limits.checkpoint_after = 1);
    remote.presence = Presence {
        seen: Some(seen_last(scene.root(), Duration::from_hours(9))),
        within: Duration::from_mins(10),
        ..Presence::unknown()
    };
    scene.back_up(&remote).unwrap();
    // The evening's runs watched him away most of an hour before the
    // machine slept.
    scene.found_away(Duration::from_hours(9), Duration::from_mins(55));
    scene.change("Two, as he sits down");

    // The run at waking, were it not told the machine woke: rhythm last
    // saw him nine hours ago, and the note is from before the sleep.
    let woken = scene.back_up(&remote).unwrap();

    assert_eq!(woken.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        woken.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Unwatched
        })
    );

    // Still nobody an hour of the machine awake later: it woke by itself.
    scene.watched_away(Duration::from_hours(1));
    scene.change("Three");
    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
}

#[test]
fn test_the_run_at_waking_keeps_a_long_chain_growing_whatever_was_watched_before() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut remote = scene.remote_with(|limits| limits.checkpoint_after = 1);
    remote.presence = Presence {
        seen: Some(seen_last(scene.root(), Duration::from_hours(9))),
        within: Duration::from_mins(10),
        woke: true,
        ..Presence::unknown()
    };
    scene.back_up(&remote).unwrap();
    // The evening's runs watched him away an hour before the machine
    // slept.
    scene.watched_away(Duration::from_hours(1));
    scene.change("Two, as he sits down");

    let woken = scene.back_up(&remote).unwrap();

    assert_eq!(woken.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        woken.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Woke
        })
    );
}

#[test]
fn test_a_watch_kept_before_the_chain_was_long_does_not_count_for_it() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let mut remote = scene.remote_with(|limits| limits.checkpoint_after = 2);
    // Away by every sign kept, and no minutes to say he was seen since.
    remote.presence = Presence {
        mark: Some(scene.root().join("no-mark")),
        ..Presence::unknown()
    };
    scene.back_up(&remote).unwrap();
    scene.watched_away(Duration::from_hours(1));
    scene.change("Two");
    scene.back_up(&remote).unwrap();
    scene.change("Three");

    let long = scene.back_up(&remote).unwrap();

    assert_eq!(long.sealed.as_deref(), Some("bundles/000003.bundle.age"));
    assert_eq!(
        long.checkpoint_waits,
        Some(Waiting {
            bundles: 3,
            sign: Sign::Unwatched
        })
    );
}

#[test]
fn test_a_long_chain_starts_again_once_he_is_away_though_nothing_is_new() {
    let (scene, mark, remote, last) = ChainScene::long_at_two_bundles_with_someone_at_the_machine();

    let quiet = scene.back_up(&remote).unwrap();

    assert_eq!(quiet.sealed, None);
    // A quiet run says what keeps the chain growing too.
    assert_eq!(
        quiet.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Mark
        })
    );
    assert_eq!(scene.published().len(), 2);

    std::fs::remove_file(mark).unwrap();
    let first_away = scene.back_up(&remote).unwrap();

    assert_eq!(first_away.sealed, None);
    assert_eq!(
        first_away.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Unwatched
        })
    );

    scene.watched_away(Duration::from_hours(1));
    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(again.pushed, "{}", describe(&again));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(scene.opened().head().unwrap(), last.commit);

    // Once, not every quiet hour of the night after it.
    let next = scene.back_up(&remote).unwrap();

    assert_eq!(next.sealed, None);
    assert_eq!(next.checkpoint_waits, None);
    assert_eq!(scene.chain_tips().len(), 1);
}

#[test]
fn test_a_long_chain_on_a_machine_that_keeps_no_sign_of_him_waits_for_something_new() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let remote = scene.remote_with(|limits| limits.checkpoint_after = 2);
    scene.back_up(&remote).unwrap();
    scene.change("Two");
    scene.back_up(&remote).unwrap();

    let quiet = scene.back_up(&remote).unwrap();

    assert_eq!(quiet.sealed, None);
    assert_eq!(scene.published().len(), 2);

    scene.change("Three");
    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
}

#[test]
fn test_a_chain_at_its_longest_starts_again_with_someone_at_the_machine() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let (_mark, presence) = scene.someone_at_the_machine();
    let mut remote = scene.remote_with(|limits| {
        limits.checkpoint_after = 1;
        limits.checkpoint_by = 2;
    });
    remote.presence = presence;
    scene.back_up(&remote).unwrap();
    scene.change("Two");
    let grown = scene.back_up(&remote).unwrap();
    // With nothing new there is only the checkpoint to seal, which waits.
    let quiet = scene.back_up(&remote).unwrap();
    scene.change("Three");

    let again = scene.back_up(&remote).unwrap();

    assert_eq!(grown.sealed.as_deref(), Some("bundles/000002.bundle.age"));
    assert_eq!(
        grown.checkpoint_waits,
        Some(Waiting {
            bundles: 2,
            sign: Sign::Mark
        })
    );
    assert_eq!(quiet.sealed, None);
    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(again.chain_at_longest, Some(2));
    assert_eq!(scene.opened().head().unwrap(), again.commit);
}

#[test]
fn test_a_new_recipient_seals_everything_again_with_someone_at_the_machine() {
    let scene = ChainScene::new();
    scene.bare_remote();
    let (_mark, presence) = scene.someone_at_the_machine();
    let mut remote = scene.remote.clone();
    remote.presence = presence;
    scene.back_up(&remote).unwrap();
    scene.change("Two");
    scene.back_up(&remote).unwrap();
    let (_spare, spare_recipient) = age_key(&scene.tools, scene.root(), "spare");
    remote.recipients.push(spare_recipient);

    let outcome = scene.back_up(&remote).unwrap();

    assert_eq!(outcome.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert_eq!(outcome.checkpoint_waits, None);
    assert_eq!(outcome.chain_at_longest, None);
    assert!(outcome.pushed, "{}", describe(&outcome));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
}
