//! What a node goes on answering as it stands, however its session
//! is carried or sent ahead next: a send still in hand, and a pass
//! ahead that landed once its session's ahead file stands at a pass
//! after it. And what the cases of a session carried again share
//! with these: a pass ahead laid on kestrel, and how a send's parts
//! stand.

use super::super::super::lines::sum_of;
use super::*;

/// Each part of `fared` by its bytes and whether it landed.
pub(super) fn stands(fared: Result<Vec<Fared>, String>) -> Result<Vec<(u64, bool)>, String> {
    let each = |part: &Fared| (part.bytes, part.landed.is_some());
    fared.map(|parts| parts.iter().map(each).collect())
}

/// The cases' session's pass ahead 1 to tern.
pub(super) fn pass_one() -> Of {
    Of {
        pass: Some(1),
        ..of(SESSION, "tern")
    }
}

/// The one part of the cases' session's pass ahead `pass`, by its
/// file.
pub(super) fn part_ahead(pass: u64) -> String {
    format!("{SESSION}.ahead.{pass}.1.tar")
}

/// Has kestrel hold `part` as the one part of a pass ahead of the
/// cases' session and the ahead file that stands at `pass` and names
/// the part as of the pass `named`, which tern holds too, and binds
/// that file as it stands to tern by a mark written `later` than
/// now.
pub(super) fn sent_ahead(
    kestrel: &Kestrel,
    (pass, named): (u64, u64),
    part: &[u8],
    later: Duration,
) {
    let file = part_ahead(named);
    let ahead = serde_json::json!({
        "session": SESSION,
        "quest": QUEST,
        "scratch": {"parts": [{
            "file": file, "bytes": part.len(), "sha256": sum_of(part),
        }]},
        "ahead": {"pass": pass, "after": 0, "to": "tern", "gone": []},
    })
    .to_string();
    for disk in [&kestrel.disk, &kestrel.tern.disk] {
        let handover = disk.scratch.join(QUEST).join("handover/kestrel");
        fs::create_dir_all(&handover).expect("the handover is made");
        fs::write(handover.join(format!("{SESSION}.ahead.json")), &ahead).expect("the ahead file");
    }
    let folder = kestrel.disk.bulk("kestrel");
    fs::create_dir_all(&folder).expect("its parts' folder is made");
    fs::write(folder.join(&file), part).expect("the pass's part");
    let mark = kestrel.handover().join(format!("{SESSION}.ahead.bound"));
    let hash = content(ahead.as_bytes()).hash;
    fs::write(&mark, format!("{SESSION}\ntern\n{hash}\n")).expect("the mark");
    let mark = fs::File::options().write(true).open(&mark);
    (mark.expect("the mark is opened"))
        .set_modified(SystemTime::now() + later)
        .expect("the mark's time is set");
}

/// Whether each part of the cases' pass ahead 1 landed on tern, as
/// kestrel's node says it.
pub(super) fn pass_landed(kestrel: &Kestrel) -> bool {
    let fared = kestrel.sends.fared(&pass_one());
    fared.is_some_and(|parts| parts.iter().all(|part| part.landed.is_some()))
}

/// Kestrel with the cases' session's pass ahead 1, of `held`, sent
/// to tern, landed whole and its send over.
pub(super) async fn passed_once(held: &[u8]) -> Kestrel {
    let kestrel = Kestrel::new();
    sent_ahead(&kestrel, (1, 1), held, Duration::ZERO);
    let first = kestrel.takes(pass_one(), true).await;
    assert!(first.is_ok(), "wanted the first pass 1 taken: {first:?}");
    kestrel.leave.add_permits(8);
    until("the first pass 1 never landed", || pass_landed(&kestrel)).await;
    until("the first pass 1 stayed in hand", || {
        kestrel.sends.in_hand() == 0
    })
    .await;
    kestrel
}

// A carry ordered while the send of the one before it is still in
// hand starts no second send of the session beside it.
#[tokio::test]
async fn a_carry_asked_while_the_one_before_its_send_is_in_hand_is_answered_as_that_one() {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[&bytes(900)]);
    kestrel.going(SESSION, "tern");
    let first = kestrel.sends(SESSION, "tern").await;
    until("no stream was dialled for the first carry's send", || {
        !kestrel.dialled().is_empty()
    })
    .await;
    kestrel.holds(SESSION, &[&bytes(1_200)]);
    kestrel.going(SESSION, "tern");

    let again = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        (stands(again), stands(first)),
        (Ok(vec![(900, false)]), Ok(vec![(900, false)])),
        "wanted the carry asked meanwhile answered as the send in hand"
    );
    assert_eq!(
        (kestrel.sends.in_hand(), kestrel.dialled()),
        (1, vec![SESSION.to_owned()]),
        "wanted one send in hand and one stream dialled, no second beside it"
    );
}

// A session is sent ahead pass after pass, each pass writing its
// ahead file again and laying its mark anew. A pass that landed,
// asked again once the file stands at the pass after it, was sent.
#[tokio::test]
async fn a_pass_asked_again_once_its_ahead_file_stands_at_the_next_is_answered_as_it_landed() {
    let kestrel = passed_once(&bytes(700)).await;
    sent_ahead(&kestrel, (2, 2), &bytes(300), Duration::from_secs(2));

    let again = kestrel.takes(pass_one(), true).await;

    assert_eq!(
        stands(again),
        Ok(vec![(700, true)]),
        "wanted pass 1, asked again with the ahead file at pass 2, answered as it landed"
    );
    assert_eq!(
        (kestrel.sends.in_hand(), kestrel.dialled().len()),
        (0, 1),
        "wanted nothing begun and no stream dialled for a pass that was sent"
    );
}
