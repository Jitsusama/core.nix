//! What a node's log says of a room past a bound on what rooms ask
//! of, and what such an ask leaves standing, on the helpers of
//! `rooms.rs` and `refusals.rs`.

use std::path::Path;
use std::time::Duration;

use super::refusals::{SHARE, said_of, terns};
use super::rooms::{asked_by_its_link, asked_under, asks_as, told_to};
use super::*;

/// A unit of the source `threads` that [`of_two_sources`] opens.
const THREAD: &str = "threads/harbour/rooms/C0123ABCD";

/// A node under `dir` asked by its own process, whose table opens
/// tern, of changes, and the threads of harbour to every cell.
fn of_two_sources(dir: &Path) -> Shared<Memory> {
    let table = json!({"open": ["threads/harbour", TERN], "sources": {"threads": {
        "units": [[["harbour"], ["rooms"], "id"], [["harbour"], ["rooms"], "id", "stamp"]],
        "fields": {"latest": "stamp", "replies": "count"},
    }}});
    asked_under(dir, &table)
}

/// `count` rooms a link in `shared`'s process reaches, by name.
fn reached(shared: &Shared<Memory>, count: u32) -> Vec<String> {
    let rooms: Vec<String> = (1..=count).map(|room| format!("room{room:02}")).collect();
    for room in &rooms {
        drop(shared.asks.taking_a_run(room));
    }
    rooms
}

#[tokio::test(start_paused = true)]
async fn each_room_past_its_share_is_said_once_an_hour_whatever_another_asks() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // `room` asks of 1,024 changes, then of a thread, past its share.
    let refused = |room: &str| {
        told_to(&shared, room, &many, 0);
        let why = asks_as(&shared, room, "threads", &[THREAD], 0);
        assert_eq!(why.expect_err("one too many"), SHARE);
    };
    let before = crate::lines::said().len();
    let said = |room: &str| said_of(before, &format!("{room} asked what a room senses")).len();

    refused("wren");
    refused("wren");
    tokio::time::advance(Duration::from_secs(10 * 60)).await;
    refused("heron");

    assert_eq!(
        said("wren"),
        1,
        "a room past its own share is said once, not each ask"
    );
    assert_eq!(
        said("heron"),
        1,
        "and another past its own within that hour is said too, so one room's asks \
         leave no other's unsaid"
    );
    for room in ["wren", "dipper", "plover"] {
        told_to(&shared, room, &many, 0);
    }
    asks_as(&shared, "siskin", "changes", &many[..1], 0).expect_err("one too many");
    assert_eq!(
        said("siskin"),
        1,
        "the rooms' bound is said apart from a room's own, within the hour of it"
    );
    tokio::time::advance(Duration::from_secs(49 * 60)).await;
    refused("wren");
    assert_eq!(
        said("wren"),
        1,
        "within an hour of its being said, a room past its share is not said again"
    );
    tokio::time::advance(Duration::from_secs(60)).await;
    refused("wren");
    assert_eq!(said("wren"), 2, "and an hour after it was, it is");
}

#[tokio::test]
async fn the_sixteenth_room_past_its_share_in_an_hour_is_said_as_the_last() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let rooms = reached(&shared, 17);
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let before = crate::lines::said().len();

    for room in &rooms {
        asks_as(&shared, room, "threads", &[THREAD], 0).expect("it asks of one thread");
        let why = asks_as(&shared, room, "changes", &many, 0);
        assert_eq!(why.expect_err("one too many"), SHARE);
    }

    let said = said_of(before, "asked what a room senses");
    assert_eq!(
        said.len(),
        16,
        "sixteen rooms past their share are said in an hour at most, so the rooms a \
         node reaches don't set how much its log says: {said:?}"
    );
    assert!(
        said[15].contains("room16") && said[15].contains("the last of them"),
        "and the sixteenth is said as the last, so a log naming no later one isn't \
         read as none being past its share: {said:?}"
    );
    assert!(
        !said[14].contains("the last of them"),
        "which no line before it says: {said:?}"
    );
}

#[tokio::test]
async fn the_rooms_bound_names_the_sixteen_rooms_that_ask_of_most_and_counts_the_rest() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let rooms = reached(&shared, 18);
    let many = terns(241);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // Sixteen rooms ask of 240 each and the seventeenth of 241:
    // 4,081 between them.
    for room in &rooms[..16] {
        told_to(&shared, room, &many[..240], 0);
    }
    told_to(&shared, &rooms[16], &many, 0);
    let before = crate::lines::said().len();

    asks_as(&shared, &rooms[17], "changes", &many[..16], 0).expect_err("one too many");

    let said = said_of(before, "room18 asked");
    let most = rooms[..15].iter().map(|room| format!("{room} 240"));
    let named: Vec<String> = std::iter::once("room17 241".to_owned())
        .chain(most)
        .collect();
    let named = format!("ask of: {}, and 1 more;", named.join(", "));
    assert!(
        said.len() == 1 && said[0].contains(&named),
        "the line names the sixteen rooms that ask of most, the most first, and counts \
         the rest, so the rooms a node reaches don't set its length: {said:?}"
    );
}

#[tokio::test]
async fn the_rooms_bound_says_what_the_ask_named_and_whose_place_it_would_take() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for room in ["wren", "heron", "dipper"] {
        told_to(&shared, room, &many, 0);
    }
    told_to(&shared, "plover", &many[..1018], 0);
    told_to(&shared, "siskin", &many[..2], 0);
    let before = crate::lines::said().len();

    asks_as(&shared, "siskin", "changes", &many[..10], 0).expect_err("six too many");

    let said = said_of(before, "siskin asked");
    assert!(
        said.len() == 1
            && said[0].contains(
                "they would ask of 4100 with the 10 of this ask in place of 2, and ask \
                 of: dipper 1024, heron 1024, wren 1024, plover 1018, siskin 2;"
            ),
        "the line says how many the ask named and how many of its room's it would \
         take the place of, so its total and its list can be held against each \
         other: {said:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn an_ask_refused_leaves_its_rooms_last_of_that_source_standing_until_it_lapses() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    asks_as(&shared, "wren", "threads", &[THREAD], 0).expect("it asks of one thread");
    told_to(&shared, "wren", &many[..1023], 0);
    tokio::time::advance(Duration::from_secs(299)).await;

    let why = asks_as(&shared, "wren", "changes", &many, 0).expect_err("one too many");

    assert_eq!(
        why, SHARE,
        "a room's ask of a source it asks of already is past its share by what it asks \
         of its others"
    );
    let asked = [
        line(5, json!({"draft": "no"})),
        line(1023, json!({"draft": "no"})),
    ];
    let fed = found(&shared.sensing.tray, &asked, 2);
    assert_eq!(
        (fed.moved, fed.unwanted),
        (1, 1),
        "what it asked of that source before stands as it did, and no unit more"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        found(&shared.sensing.tray, &[line(6, json!({"draft": "no"}))], 3).unwanted,
        1,
        "and lapses five minutes from when it was asked: an ask refused renews nothing"
    );
}
