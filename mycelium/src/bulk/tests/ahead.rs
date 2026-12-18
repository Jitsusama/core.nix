//! A pass ahead at the landing end: the parts of a session's scratch
//! sent before any carry of it is ordered, taken on the word of the
//! session's ahead file where a carry's are taken on its done file's,
//! weighed against the disk a pass at a time, and taken away, as a
//! carry's are, where nothing wrote to them for a day.

use std::fs;
use std::time::{Duration, SystemTime};

use super::super::LEFT_FOR;
use super::super::lines::{Answered, Part, names_a_part, sum_of};
use super::super::refusals::MOST;
use super::{QUEST, SESSION, Tern, bytes, refused, stream};

/// Lays the ahead file of the cases' session as `from` shared it,
/// standing at `pass` and naming `parts` as that pass's parts, and
/// gives each as its sender says it.
fn ahead(tern: &Tern, from: &str, pass: u64, parts: &[&[u8]]) -> Vec<Part> {
    let sum = parts.iter().map(|part| part.len() as u64).sum();
    let said: Vec<Part> = (1..)
        .zip(parts)
        .map(|(n, part)| Part {
            quest: QUEST.to_owned(),
            session: SESSION.to_owned(),
            file: format!("{SESSION}.ahead.{pass}.{n}.tar"),
            bytes: part.len() as u64,
            sha256: sum_of(part),
            sum,
        })
        .collect();
    let named: Vec<_> = said
        .iter()
        .map(|part| {
            serde_json::json!({
                "file": part.file, "bytes": part.bytes, "sha256": part.sha256,
            })
        })
        .collect();
    let file = serde_json::json!({
        "session": SESSION,
        "quest": QUEST,
        "scratch": { "parts": named },
        "ahead": { "pass": pass, "after": 0, "to": "tern", "gone": [] },
    });
    let handover = tern.scratch.join(QUEST).join("handover").join(from);
    fs::create_dir_all(&handover).expect("the handover is made");
    fs::write(
        handover.join(format!("{SESSION}.ahead.json")),
        file.to_string(),
    )
    .expect("the ahead file is laid");
    said
}

/// The cases' session's part `n` of the pass `pass`, of `bytes`
/// bytes that are all its pass holds.
fn part_named(pass: &str, n: &str, bytes: u64) -> Part {
    Part {
        quest: QUEST.to_owned(),
        session: SESSION.to_owned(),
        file: format!("{SESSION}.ahead.{pass}.{n}.tar"),
        bytes,
        sha256: sum_of(b"a part"),
        sum: bytes,
    }
}

#[tokio::test]
async fn a_part_of_a_pass_ahead_lands_where_an_ahead_file_held_names_it() {
    let tern = Tern::new();
    let (first, second) = (bytes(300), bytes(200));
    let parts = ahead(&tern, "skiff", 1, &[&first, &second]);

    let landed = stream(&tern, "skiff", async |mut end| {
        let first = end.whole(&parts[0], &first, 128).await;
        (first, end.whole(&parts[1], &second, 128).await)
    })
    .await;

    assert!(
        matches!(landed, (Answered::Landed(_), Answered::Landed(_))),
        "a pass's parts an ahead file names weren't taken: {landed:?}"
    );
    let folder = tern.bulk("skiff");
    assert_eq!(
        fs::read(folder.join(format!("{SESSION}.ahead.1.1.tar"))).ok(),
        Some(first),
        "the first part lies otherwise than beside a carry's, whole"
    );
    assert_eq!(
        fs::read(folder.join(format!("{SESSION}.ahead.1.2.tar"))).ok(),
        Some(second),
        "the second part lies otherwise than beside it, whole"
    );
}

#[tokio::test]
async fn a_part_of_a_pass_no_ahead_file_names_so_is_refused_in_one_sentence() {
    let words = |file: &str| {
        format!(
            "tern holds no ahead file from skiff naming {file} with those bytes and sums; send \
             that pass again once its ahead file has crossed"
        )
    };
    let held = bytes(300);

    // No ahead file is held at all.
    let tern = Tern::new();
    let unsaid = part_named("1", "1", 300);
    let none = stream(&tern, "skiff", async |mut end| {
        refused(end.part(&unsaid).await)
    })
    .await;
    assert_eq!(none, words(&unsaid.file), "with no ahead file held");

    // A done file that names the part is no ahead file's word.
    let named = serde_json::json!({
        "session": SESSION,
        "scratch": { "parts": [{
            "file": unsaid.file, "bytes": 300, "sha256": sum_of(&held),
        }]},
    });
    let handover = tern.scratch.join(QUEST).join("handover").join("skiff");
    fs::create_dir_all(&handover).expect("the handover is made");
    fs::write(
        handover.join(format!("{SESSION}.done.json")),
        named.to_string(),
    )
    .expect("the done file is laid");
    let mut by_done = unsaid.clone();
    by_done.sha256 = sum_of(&held);
    let done = stream(&tern, "skiff", async |mut end| {
        refused(end.part(&by_done).await)
    })
    .await;
    assert_eq!(done, words(&by_done.file), "named by a done file alone");

    // The ahead file stands at another pass, of other bytes, or came
    // from another machine.
    let said = ahead(&tern, "skiff", 2, &[&held]).remove(0);
    let mut earlier = said.clone();
    earlier.file = format!("{SESSION}.ahead.1.1.tar");
    let mut longer = said.clone();
    longer.bytes += 1;
    longer.sum += 1;
    let mut summed = said.clone();
    summed.sha256 = sum_of(b"another");
    for unlike in [earlier, longer, summed] {
        let why = stream(&tern, "skiff", async |mut end| {
            refused(end.part(&unlike).await)
        })
        .await;
        assert_eq!(why, words(&unlike.file), "unlike what its ahead file says");
    }
    let elsewhere = stream(&tern, "osprey", async |mut end| {
        refused(end.part(&said).await)
    })
    .await;
    assert_eq!(
        elsewhere,
        format!(
            "tern holds no ahead file from osprey naming {} with those bytes and sums; send \
             that pass again once its ahead file has crossed",
            said.file
        ),
        "an ahead file skiff shared speaks for a part osprey sends"
    );
    assert!(
        !tern.bulk("skiff").join(&said.file).exists() && !tern.bulk("osprey").exists(),
        "a byte of a part refused was laid"
    );
}

#[test]
fn a_part_is_a_pass_aheads_by_a_pass_and_a_number_each_from_1_to_9999() {
    for (pass, n) in [("1", "1"), ("9999", "9999"), ("12", "3")] {
        let part = part_named(pass, n, 10);
        assert!(part.shaped(), "{} is shaped as no part", part.file);
        assert!(names_a_part(&part.file), "{} names no part", part.file);
        let staged = format!("{}.partial", part.file);
        assert!(names_a_part(&staged), "{staged} names no part staged");
    }
    let unshaped = [
        ("0", "1"),
        ("1", "0"),
        ("01", "1"),
        ("1", "01"),
        ("10000", "1"),
    ];
    for (pass, n) in unshaped {
        let part = part_named(pass, n, 10);
        assert!(!part.shaped(), "{} is shaped as a part", part.file);
        assert!(!names_a_part(&part.file), "{} names a part", part.file);
    }
    for file in [
        format!("{SESSION}.ahead.1.tar"),
        format!("{SESSION}.ahead.1.1.1.tar"),
        format!("{SESSION}.ahead.json"),
        format!("{SESSION}.ahead"),
        "..ahead.1.1.tar".to_owned(),
    ] {
        assert!(!names_a_part(&file), "{file} names a part");
    }
    let mut more = part_named("1", "1", 10);
    more.sum = 9;
    assert!(!more.shaped(), "a part of more bytes than its pass holds");
    let mut anothers = part_named("1", "1", 10);
    anothers.file = "0190-zz.ahead.1.1.tar".to_owned();
    assert!(!anothers.shaped(), "a part named for another session");
}

// Each pass is new bytes on the landing's disk, so its first part is
// weighed for the pass whole and one part more, whatever lies there
// of the pass before it.
#[tokio::test]
async fn the_disk_is_read_before_each_passes_first_part_for_that_pass_whole() {
    let tern = Tern::new();
    let before = bytes(10);
    let earlier = ahead(&tern, "skiff", 1, &[&before]).remove(0);
    let laid = stream(&tern, "skiff", async |mut end| {
        end.whole(&earlier, &before, 10).await
    })
    .await;
    assert!(matches!(laid, Answered::Landed(_)), "{laid:?}");
    let (first, second) = (bytes(10), bytes(15));
    let parts = ahead(&tern, "skiff", 2, &[&first, &second]);
    // 600 used and 25 of parts and 15 more: 640 of 1000, past 63%.
    tern.disk_says(600, 1000);

    let why = stream(&tern, "skiff", async |mut end| {
        refused(end.part(&parts[0]).await)
    })
    .await;

    assert_eq!(
        why,
        "tern's disk is 60% used, and 25 bytes of parts and one part more would take it past \
         63%; free 10 bytes there or carry to another machine",
        "the pass before it, lying there, let a new pass past the line for a whole one"
    );
    // Its second part, once its first lies there, is weighed alone.
    tern.disk_says(590, 1000);
    let landed = stream(&tern, "skiff", async |mut end| {
        end.whole(&parts[0], &first, 10).await
    })
    .await;
    assert!(matches!(landed, Answered::Landed(_)), "{landed:?}");
    tern.disk_says(640, 1000);
    let landed = stream(&tern, "skiff", async |mut end| {
        end.whole(&parts[1], &second, 15).await
    })
    .await;
    assert!(
        matches!(landed, Answered::Landed(_)),
        "a pass's later part is weighed as its first is: {landed:?}"
    );
}

#[tokio::test]
async fn a_part_of_a_pass_nothing_wrote_to_for_a_day_is_taken_away_as_a_stream_opens() {
    let tern = Tern::new();
    let held = bytes(100);
    let part = ahead(&tern, "skiff", 4, &[&held]).remove(0);
    let folder = tern.bulk("skiff");
    fs::create_dir_all(&folder).expect("its folder is made");
    let old = SystemTime::now() - LEFT_FOR - Duration::from_secs(60);
    let lies = |name: &str, written: SystemTime| {
        let path = folder.join(name);
        fs::write(&path, b"left").expect("it is laid");
        fs::File::options()
            .write(true)
            .open(&path)
            .and_then(|file| file.set_modified(written))
            .expect("its time is set");
        path
    };
    let staged_long_ago = lies("0190-zz.ahead.3.1.tar.partial", old);
    let laid_long_ago = lies("0190-zz.ahead.3.2.tar", old);
    let laid_today = lies(
        "0191-yy.ahead.1.1.tar",
        SystemTime::now() - LEFT_FOR + Duration::from_secs(3600),
    );
    // What is named as no part is its session's own, however old:
    // the folder a pass is unpacked into among them.
    let unpacked = folder.join("0190-zz.ahead");
    fs::create_dir_all(&unpacked).expect("the folder a pass is unpacked into");
    let a_sessions_own = [
        lies("0190-zz.ahead.03.1.tar", old),
        lies("0190-zz.ahead.3.tar", old),
        lies("0190-zz.ahead.json", old),
        unpacked,
    ];

    let answered = stream(&tern, "skiff", async |mut end| end.part(&part).await).await;

    assert_eq!(answered, Answered::Staged(0), "the stream goes on");
    assert!(
        !staged_long_ago.exists() && !laid_long_ago.exists(),
        "a pass's part a day unwritten lies there still"
    );
    assert!(laid_today.exists(), "one written within the day is gone");
    for kept in a_sessions_own {
        assert!(kept.exists(), "{} is no part, and is gone", kept.display());
    }
}

// The longest names a stream's line holds: a machine's and a
// session's of 64 bytes, and a pass and a number of four digits.
#[tokio::test]
async fn a_part_of_a_pass_is_refused_under_the_bound_with_the_longest_names() {
    let tern = Tern::new();
    let session = format!("0193-{}", "b".repeat(59));
    let from = format!("skiff-{}", "f".repeat(58));
    let part = Part {
        quest: QUEST.to_owned(),
        file: format!("{session}.ahead.9999.9999.tar"),
        session,
        bytes: 10,
        sha256: sum_of(b"a part"),
        sum: 10,
    };

    let why = stream(&tern, &from, async |mut end| refused(end.part(&part).await)).await;

    assert!(
        why.starts_with("tern holds no ahead file from skiff-"),
        "it is refused otherwise than as a pass's part: {why}"
    );
    let many = why.chars().count();
    assert!(many < MOST, "{many} characters: {why}");
    assert!(!why.contains('\n'), "one line: {why}");
}
