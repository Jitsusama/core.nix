//! How many streams a machine lands at once, and what it answers a
//! stream that says no line of one.

use std::os::fd::AsFd as _;

use tokio::io::AsyncWriteExt as _;

use super::super::ground::locked;
use super::super::lines::Answered;
use super::{End, QUEST, SESSION, Tern, bytes, refused, stream};

/// The words a stream is refused in before it says a line.
async fn first_words(mut end: End) -> String {
    refused(end.heard().await)
}

// One stream a pair, so two carries to one machine cross a part at a
// time, and two a machine, so three leaving machines can't fill one
// disk's writes together.
#[tokio::test]
async fn a_machine_lands_one_stream_from_a_machine_and_two_in_all() {
    let tern = Tern::new();
    let held = bytes(1000);
    let kestrels = tern.done("kestrel", &[&held]).remove(0);
    let ospreys = tern.done("osprey", &[&held]).remove(0);

    let (again, third, after) = stream(&tern, "kestrel", async |mut first| {
        assert_eq!(first.part(&kestrels).await, Answered::Staged(0));
        // While kestrel's stream stands, another from kestrel.
        let again = stream(&tern, "kestrel", first_words).await;
        // And one from osprey, which is served, with skiff's beside.
        let third = stream(&tern, "osprey", async |mut second| {
            assert_eq!(second.part(&ospreys).await, Answered::Staged(0));
            stream(&tern, "skiff", first_words).await
        })
        .await;
        // Osprey's has ended, so its place is free again.
        let after = stream(&tern, "osprey", async |mut second| {
            second.part(&ospreys).await
        })
        .await;
        (again, third, after)
    })
    .await;

    assert_eq!(
        again,
        "tern already takes a bulk stream from kestrel; send again once that one ends"
    );
    assert_eq!(
        third,
        "tern serves 2 bulk streams at once and all are taken; dial again in a minute"
    );
    assert_eq!(after, Answered::Staged(0), "a stream that ended holds none");
}

// A stream's place is a lock on a file, and a lock is its open
// file's: a process this one starts holds a copy of that file until
// it runs its program, as a node starts programs and as the cases
// beside these do. A place given up only by closing the file would
// stay taken while such a copy lives, and the next stream from the
// same machine be refused.
#[test]
fn a_place_is_free_as_it_is_dropped_though_a_copy_of_its_file_is_still_open() {
    let tern = Tern::new();
    let folder = tern.state.join("places");
    let place = "from.kestrel.lock";
    let taken = || locked(&folder, place).expect("its file is opened");

    let first = taken().expect("a place nothing holds is given");
    let copy = first
        .as_fd()
        .try_clone_to_owned()
        .expect("a copy of its file, as a started process holds one");
    assert!(taken().is_none(), "held, it is given to no other");

    drop(first);
    let next = taken();
    assert!(next.is_some(), "dropped, it is free, its copy still open");
    drop(copy);
    assert!(taken().is_none(), "and the next holds it as the first did");
}

#[tokio::test]
async fn what_is_no_line_of_a_bulk_stream_is_refused_in_words() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let no_line = "tern reads no line of a bulk stream in that: a part or a chunk, one line of \
                   JSON under 1024 bytes; send a part's line first";
    // A line longer than a line may be, read no further than its
    // bound; words that are no JSON; a line of JSON that is neither;
    // a part with a word no part holds; a fetch with a word beside
    // its hypha and its session, as a machine to send to; and a part
    // given up, which only an end that a fetch reached says.
    let mut wordy = serde_json::json!({ "part": part });
    wordy["part"]["path"] = "/etc/passwd".into();
    let fetch = serde_json::json!({ "fetch": { "quest": QUEST, "session": SESSION } });
    let mut elsewhere = fetch.clone();
    elsewhere["fetch"]["to"] = "osprey".into();
    let said: [Vec<u8>; 6] = [
        vec![b'a'; 4096],
        b"mycelium link --realm work\n".to_vec(),
        b"{\"hello\":{}}\n".to_vec(),
        format!("{wordy}\n").into_bytes(),
        format!("{elsewhere}\n").into_bytes(),
        b"{\"refused\":\"kestrel couldn't read it\"}\n".to_vec(),
    ];

    for line in said {
        let why = stream(&tern, "kestrel", async |mut end| {
            end.writing.write_all(&line).await.expect("it is sent");
            let answered = end.heard().await;
            assert!(end.ended().await, "and its stream is ended");
            refused(answered)
        })
        .await;
        assert_eq!(
            why,
            no_line,
            "{}",
            String::from_utf8_lossy(&line[..line.len().min(20)])
        );
    }
    // A chunk before any part is a chunk of nothing.
    let why = stream(&tern, "kestrel", async |mut end| {
        end.says_chunk(0, 10, &part.sha256).await;
        refused(end.heard().await)
    })
    .await;
    assert_eq!(why, no_line);
    // A fetch is a stream's first line: after a part's it is none.
    let why = stream(&tern, "kestrel", async |mut end| {
        assert_eq!(end.part(&part).await, Answered::Staged(0));
        let line = format!("{fetch}\n");
        end.writing
            .write_all(line.as_bytes())
            .await
            .expect("it is sent");
        refused(end.heard().await)
    })
    .await;
    assert_eq!(why, no_line, "a fetch after a part's line");
}
