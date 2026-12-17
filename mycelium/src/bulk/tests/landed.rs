//! That a part a done file names lands whole where its machine keeps
//! it, and that no part lands which no done file held there names.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::MetadataExt as _;

use super::super::lines::{Answered, Landed, Part};
use super::{QUEST, SESSION, Tern, bytes, refused, stream};
use crate::stand_in::folder_set_to;

// A machine's scratch of a quest passes its group on to what is made
// in it, so a session of that group reads what the node's account
// laid. The folders a part lies in are made to pass it on as the
// scratch does, and no further: a system that refuses the bit, as a
// build's sandbox does, has no such scratch to judge by.
#[tokio::test]
async fn the_folders_a_part_lies_in_pass_their_group_on_where_the_scratch_does() {
    let tern = Tern::new();
    if let Err(why) = folder_set_to(&tern.scratch.join(QUEST), 0o2770) {
        // Past what a run holds back of a case that passes, so the
        // log of a run in such a system shows it.
        let case = "the_folders_a_part_lies_in_pass_their_group_on_where_the_scratch_does";
        let said = format!("{case} judged nothing: {why}\n");
        io::stderr().write_all(said.as_bytes()).expect("said aloud");
        return;
    }
    let part = bytes(1000);
    let parts = tern.done("kestrel", &[&part]);

    stream(&tern, "kestrel", async |mut end| {
        end.whole(&parts[0], &part, 1000).await
    })
    .await;

    let mode = |path: &std::path::Path| path.metadata().expect("it is there").mode() & 0o7777;
    let folder = tern.bulk("kestrel");
    assert_eq!(mode(&folder), 0o2770, "the folder of the machine it left");
    assert_eq!(
        mode(folder.parent().expect("the folder above it")),
        0o2770,
        "and the folder of every machine's parts"
    );
}

#[tokio::test]
async fn each_part_a_done_file_names_lands_whole_where_its_machine_keeps_it() {
    let tern = Tern::new();
    let (first, second) = (bytes(100_000), bytes(70_001));
    let parts = tern.done("kestrel", &[&first, &second]);

    let landed = stream(&tern, "kestrel", async |mut end| {
        let first = end.whole(&parts[0], &first, 30_000).await;
        let second = end.whole(&parts[1], &second, 70_001).await;
        (first, second)
    })
    .await;

    let as_landed = |part: &Part| {
        Answered::Landed(Landed {
            file: part.file.clone(),
            bytes: part.bytes,
            sha256: part.sha256.clone(),
        })
    };
    assert_eq!(
        landed,
        (as_landed(&parts[0]), as_landed(&parts[1])),
        "each answered as landed, with the sum hashed from the disk"
    );
    let folder = tern.bulk("kestrel");
    assert_eq!(
        fs::read(folder.join(&parts[0].file)).expect("the first part lies there"),
        first,
        "under the scratch of its quest, by the machine it left"
    );
    assert_eq!(
        fs::read(folder.join(&parts[1].file)).expect("the second part lies there"),
        second
    );
    let mode = |path: &std::path::Path| path.metadata().expect("it is there").mode() & 0o7777;
    assert_eq!(
        mode(&folder.join(&parts[0].file)),
        0o640,
        "its group's to read"
    );
    let passed_on = mode(&tern.scratch.join(QUEST)) & 0o2000;
    assert_eq!(
        mode(&folder),
        0o770 | passed_on,
        "in a folder its group works in, as the scratch above it passes its group on"
    );
    let names: Vec<_> = fs::read_dir(&folder)
        .expect("the folder is listed")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(names.len(), 2, "and nothing staged is left: {names:?}");
    assert_eq!(
        crate::lines::said_holding("landed from kestrel"),
        [
            format!(
                "{SESSION}.scratch.1.tar of {QUEST} landed from kestrel over a bulk stream: \
                 100000 bytes, sha256 {}",
                parts[0].sha256
            ),
            format!(
                "{SESSION}.scratch.2.tar of {QUEST} landed from kestrel over a bulk stream: \
                 70001 bytes, sha256 {}",
                parts[1].sha256
            ),
        ],
        "each said in the log with its bytes and its sum"
    );
}

// The one thing that keeps a machine from dropping a file here: a
// part is taken only as a done file names it, which this machine
// holds already, from the machine the key proved, by the share.
#[tokio::test]
async fn a_part_no_done_file_held_names_so_is_refused_and_lies_nowhere() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let others = tern
        .done_of("kestrel", "0194-cd", &[&bytes(1000)])
        .remove(0);
    let unlike = |change: fn(&mut Part)| {
        let mut part = part.clone();
        change(&mut part);
        part
    };
    let unnamed = [
        ("kestrel", unlike(|part| part.bytes -= 1)),
        ("kestrel", unlike(|part| part.sum += 1)),
        ("kestrel", unlike(|part| part.sha256 = "0".repeat(64))),
        (
            "kestrel",
            unlike(|part| part.file = "0193-ab.scratch.2.tar".to_owned()),
        ),
        (
            "kestrel",
            unlike(|part| part.file = "../0193-ab.scratch.1.tar".to_owned()),
        ),
        ("kestrel", unlike(|part| part.quest = "..".to_owned())),
        (
            "kestrel",
            unlike(|part| part.quest = "QEST-20261216-BBBBBB".to_owned()),
        ),
        // Another session's done file names another session's part.
        (
            "kestrel",
            unlike(|part| part.session = "0194-cd".to_owned()),
        ),
        (
            "kestrel",
            Part {
                file: part.file.clone(),
                ..others
            },
        ),
        // What kestrel shared is no word of osprey's.
        ("osprey", part.clone()),
    ];

    for (from, part) in unnamed {
        let why = stream(&tern, from, async |mut end| {
            let answered = end.part(&part).await;
            assert!(end.ended().await, "and its stream is ended");
            refused(answered)
        })
        .await;
        let named = super::super::refusals::short(&part.file, 52);
        let said = super::super::refusals::short(from, 36);
        assert_eq!(
            why,
            format!(
                "tern holds no done file from {said} naming {named} with those bytes and sums; \
                 carry again once its handover has crossed"
            ),
            "{from}'s {part:?} is refused, in the same words whatever is unlike"
        );
    }
    assert!(
        !tern.scratch.join(QUEST).join("bulk").exists(),
        "and nothing is made where parts lie"
    );
    assert!(
        !tern.scratch.join("QEST-20261216-BBBBBB").exists(),
        "nor a quest's scratch this machine holds none of"
    );
}

// A done file is read through no link, as the folders above it are:
// a session that can write the scratch can't point one elsewhere.
#[tokio::test]
async fn a_done_file_that_is_a_link_names_no_part() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let handover = tern.scratch.join(QUEST).join("handover").join("kestrel");
    let done = handover.join(format!("{SESSION}.done.json"));
    let elsewhere = tern.scratch.join("elsewhere.json");
    fs::rename(&done, &elsewhere).expect("the done file is moved aside");
    std::os::unix::fs::symlink(&elsewhere, &done).expect("a link stands in its place");

    let why = stream(&tern, "kestrel", async |mut end| {
        refused(end.part(&part).await)
    })
    .await;

    assert!(
        why.starts_with("tern holds no done file from kestrel naming"),
        "{why}"
    );
}

// A carry asked again after its parts landed sends none of them
// twice: the part is hashed where it lies and answered as landed.
#[tokio::test]
async fn a_part_that_lies_whole_already_is_answered_landed_and_sent_no_more() {
    let tern = Tern::new();
    let held = bytes(50_000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    stream(&tern, "kestrel", async |mut end| {
        end.whole(&part, &held, 50_000).await
    })
    .await;

    let again = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;

    assert_eq!(
        again,
        Answered::Landed(Landed {
            file: part.file.clone(),
            bytes: part.bytes,
            sha256: part.sha256.clone(),
        }),
        "with no chunk asked"
    );
    // And one that lies there with other bytes is no part of it.
    let laid = tern.bulk("kestrel").join(&part.file);
    let mut other = held.clone();
    other[7] ^= 1;
    fs::write(&laid, &other).expect("other bytes are laid in its place");
    let anew = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;
    assert_eq!(anew, Answered::Staged(0), "it is asked from its start");
    assert!(!laid.exists(), "and what lay there is taken away");
}
