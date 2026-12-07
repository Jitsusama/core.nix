//! That a feed's name is only ever moved onto. What reads a feed may
//! ask once whether its file is there and take that as whether the
//! node feeds at all (a room's taking of an account, 7 December 2026),
//! so the next token is never made, written or given its mode at the
//! name, and the one before is never taken or moved away first. A
//! watch of the folder says each change as it happens, which no look
//! once a write is done can. Linux alone, where a watch says the two
//! ends of a rename apart.

use std::os::unix::fs::PermissionsExt as _;
use std::sync::mpsc::channel;

use notify::event::{EventKind, ModifyKind, RenameMode};
use notify::{Config, Event, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _};

use super::*;
use crate::lend::lender::feeds::Hand;
use crate::lend::{Fed, Key};

/// When the first token comes, in seconds since the epoch.
const NOW: i64 = 1_900_000_000;

/// A token's whole life.
const DAY: i64 = 24 * 60 * 60;

/// What the watch is asked to say, each kind by name: all but a file's
/// opens and closes, so a mode given is heard as surely as a rename.
const HEARD: EventKindMask = EventKindMask::CREATE
    .union(EventKindMask::REMOVE)
    .union(EventKindMask::MODIFY_DATA)
    .union(EventKindMask::MODIFY_META)
    .union(EventKindMask::MODIFY_NAME);

/// Every change in `folder` a watch of it says while `acts` runs, in
/// the order each happened. A last file is made once `acts` is done,
/// and a watch says what it hears in order, so once that file is heard
/// all that `acts` did was.
fn heard_while(folder: &Path, acts: impl FnOnce()) -> Vec<Event> {
    let (tell, heard) = channel();
    let mut watch = RecommendedWatcher::new(
        move |event: notify::Result<Event>| {
            let _ = tell.send(event);
        },
        Config::default().with_event_kinds(HEARD),
    )
    .expect("a watcher");
    watch
        .watch(folder, RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    acts();
    let last = folder.join("heard-last");
    fs::write(&last, "").expect("a last file");
    let mut said = Vec::new();
    loop {
        let event = heard
            .recv_timeout(PATIENCE)
            .expect("the last file is heard")
            .expect("the watch says what it heard");
        if event.paths.contains(&last) {
            return said;
        }
        said.push(event);
    }
}

/// The changes among `said` that name `file`, at either end of a
/// rename.
fn naming<'a>(said: &'a [Event], file: &Path) -> Vec<&'a Event> {
    said.iter()
        .filter(|event| event.paths.iter().any(|path| path == file))
        .collect()
}

/// Whether `event` is a file arriving at `file` by a rename.
fn arrives_at(event: &Event, file: &Path) -> bool {
    event.kind == EventKind::Modify(ModifyKind::Name(RenameMode::To)) && event.paths == [file]
}

/// Whether `event` moves another file onto `file`: the arriving end of
/// a rename, or the whole of one that ends there and began elsewhere.
fn moves_onto(event: &Event, file: &Path) -> bool {
    let whole = EventKind::Modify(ModifyKind::Name(RenameMode::Both));
    arrives_at(event, file)
        || event.kind == whole
            && matches!(event.paths.as_slice(), [from, to] if to == file && from != file)
}

/// What `event` says happened to a file, in the words the cases here
/// hold a feed's name against.
fn word(event: &Event) -> &'static str {
    match event.kind {
        EventKind::Create(_) => "made",
        EventKind::Remove(_) => "taken away",
        EventKind::Modify(ModifyKind::Data(_)) => "written",
        EventKind::Modify(ModifyKind::Metadata(_)) => "given a mode",
        EventKind::Modify(ModifyKind::Name(RenameMode::From)) => "moved away",
        _ => "moved",
    }
}

// Each token comes as the one before it runs out, and the last once
// it has, as a token minted again does: the record of what is fed is
// written anew and what ran out is swept while the name is watched.
#[test]
fn a_feeds_name_is_only_ever_moved_onto_as_each_token_comes() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("delta");
    let said = heard_while(folder.path(), || {
        let comes = [
            ("first", NOW, NOW + DAY),
            ("second", NOW + DAY - 1, NOW + 2 * DAY),
            ("third", NOW + 2 * DAY + 1, NOW + 3 * DAY),
        ];
        for (token, now, until) in comes {
            let fed = [Fed {
                name: "delta".to_owned(),
                token: Key(token.to_owned()),
                until,
            }];
            let wrote = feeds::write(folder.path(), Hand::Feeds(&fed), now);
            assert!(wrote.failed.is_empty(), "written: {wrote:?}");
            assert_eq!(fs::read_to_string(&file).expect("read"), token);
        }
    });
    let of_the_feed = naming(&said, &file);
    assert!(
        of_the_feed.iter().all(|event| moves_onto(event, &file)),
        "never taken or moved away, made, written or given a mode there: {of_the_feed:?}"
    );
    let arrived = (of_the_feed.iter())
        .filter(|event| arrives_at(event, &file))
        .count();
    assert_eq!(arrived, 3, "one arrives for each token: {of_the_feed:?}");
}

// The case above holds by what the watch doesn't say, so this one has
// it say each thing a feed's name is never to meet, and holds that
// none of them reads as a move onto the name.
#[test]
fn a_feed_made_written_given_a_mode_moved_or_taken_away_is_heard_as_that() {
    let folder = tempfile::tempdir().expect("a folder");
    let file = folder.path().join("delta");
    let aside = folder.path().join(".delta.old");
    let said = heard_while(folder.path(), || {
        fs::write(&file, "made and written in place").expect("made");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).expect("a mode");
        fs::rename(&file, &aside).expect("moved away");
        fs::write(&file, "made again").expect("made again");
        fs::remove_file(&file).expect("taken away");
    });
    let of_the_feed = naming(&said, &file);
    let words: Vec<&str> = of_the_feed.iter().copied().map(word).collect();
    for met in [
        "made",
        "written",
        "given a mode",
        "moved away",
        "taken away",
    ] {
        assert!(words.contains(&met), "{met} is heard: {of_the_feed:?}");
    }
    assert!(
        !of_the_feed.iter().any(|event| moves_onto(event, &file)),
        "and none of them as a move onto it: {of_the_feed:?}"
    );
}
