//! A session carried to one machine a second time within one run of
//! the node that sends: the parts of its first carry landed there,
//! the session came back, and a carry after it names parts in a done
//! file of its own, which that carry's mark binds. And the same of a
//! pass ahead whose numbering began again, bound by a mark laid anew.

use super::kept_answers::{part_ahead, pass_landed, pass_one, passed_once, sent_ahead, stands};
use super::*;

/// The one part's file, as the cases' session names it.
const PART: &str = "0193-ab.scratch.1.tar";

/// Kestrel with the first carry of the cases' session to tern sent,
/// its one part of `held` landed whole and its send over.
async fn carried_once(held: &[u8]) -> Kestrel {
    let kestrel = Kestrel::new();
    kestrel.holds(SESSION, &[held]);
    kestrel.going(SESSION, "tern");
    let first = kestrel.sends(SESSION, "tern").await;
    assert!(
        first.is_ok(),
        "wanted the first carry's send taken: {first:?}"
    );
    kestrel.leave.add_permits(8);
    until("the first carry's part never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;
    until("the first carry's send stayed in hand", || {
        kestrel.sends.in_hand() == 0
    })
    .await;
    kestrel
}

// A session moved from one cloud machine to another, back, and to
// the second again while the first's node ran on. The node answered
// the third move's ask with the parts of the first, landed, and sent
// nothing, so the session waited for a scratch that never came.
#[tokio::test]
async fn a_second_carry_to_one_machine_sends_the_parts_its_own_done_file_names() {
    let kestrel = carried_once(&bytes(900)).await;
    // The scratch grew where the session went, and came back with it.
    let grown = bytes(1_200);
    kestrel.holds(SESSION, &[&grown]);
    kestrel.going(SESSION, "tern");

    let again = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        stands(again),
        Ok(vec![(1_200, false)]),
        "wanted the second carry's send taken with the part its done file names now, \
         unsent, not answered as the first carry's landed"
    );
    until("the second carry's part never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;
    assert_eq!(
        fs::read(kestrel.tern.disk.bulk("kestrel").join(PART)).ok(),
        Some(grown),
        "wanted the second carry's part lying whole on tern"
    );
    assert_eq!(
        kestrel.dialled(),
        [SESSION, SESSION],
        "wanted one stream dialled for each carry"
    );
}

// The same with a scratch nothing changed: the landing laid the part
// and took it away, and the next carry packs the same bytes under the
// same name, in a done file of its own.
#[tokio::test]
async fn a_second_carry_of_an_unchanged_scratch_is_sent_where_its_part_was_taken_away() {
    let held = bytes(900);
    let kestrel = carried_once(&held).await;
    let laid = kestrel.tern.disk.bulk("kestrel").join(PART);
    fs::remove_file(&laid).expect("tern's harness takes the laid part away");
    // The second carry's done file, naming the same part, is its own.
    for disk in [&kestrel.disk, &kestrel.tern.disk] {
        let done = disk
            .scratch
            .join(QUEST)
            .join("handover/kestrel")
            .join(format!("{SESSION}.done.json"));
        let said = fs::read_to_string(&done).expect("the first carry's done file");
        let mut said: serde_json::Value = serde_json::from_str(&said).expect("its JSON");
        said["at"] = serde_json::json!("2026-12-18T13:58:44.465Z");
        fs::write(&done, said.to_string()).expect("the second carry's done file");
    }
    kestrel.going(SESSION, "tern");

    let again = kestrel.sends(SESSION, "tern").await;

    assert_eq!(
        stands(again),
        Ok(vec![(900, false)]),
        "wanted the second carry's send taken with its part unsent, not answered as the \
         first carry's landed"
    );
    until("the second carry's part never landed", || {
        kestrel.landed(SESSION, "tern")
    })
    .await;
    assert_eq!(
        fs::read(&laid).ok(),
        Some(held),
        "wanted the part lying whole on tern again"
    );
}

// A session's passes are numbered from 1 again once its landing
// dropped what it held of them, and a scratch nothing changed packs
// that pass 1 as the same bytes under the same names, in an ahead
// file the same byte for byte: only its mark, laid anew, says it is
// another pass 1 than the one that landed.
#[tokio::test]
async fn a_pass_numbered_again_is_sent_where_its_ahead_file_is_bound_anew() {
    let held = bytes(700);
    let kestrel = passed_once(&held).await;
    let laid = kestrel.tern.disk.bulk("kestrel").join(part_ahead(1));
    fs::remove_file(&laid).expect("tern dropped what it held of the pass");
    sent_ahead(&kestrel, (1, 1), &held, Duration::from_secs(2));

    let again = kestrel.takes(pass_one(), true).await;

    assert_eq!(
        stands(again),
        Ok(vec![(700, false)]),
        "wanted the pass 1 bound anew taken with its part unsent, not answered as the \
         pass 1 that landed before it"
    );
    until("the pass 1 bound anew never landed", || {
        pass_landed(&kestrel)
    })
    .await;
    assert_eq!(
        fs::read(&laid).ok(),
        Some(held),
        "wanted the pass's part lying whole on tern again"
    );
}

// A pass 1 bound anew whose ahead file names a part of another pass
// is one no pass is sent on. It is no pass that was sent, so the
// answer is that file's refusal and never the first pass 1's parts
// as landed, which would have the landing lay a scratch it lacks.
#[tokio::test]
async fn a_pass_bound_anew_by_an_ahead_file_that_names_none_of_it_is_refused_in_its_own_words() {
    let kestrel = passed_once(&bytes(700)).await;
    sent_ahead(&kestrel, (1, 2), &bytes(700), Duration::from_secs(2));

    let again = kestrel.takes(pass_one(), true).await;

    assert_eq!(
        again,
        Err(unsent::not_bound("kestrel", SESSION, "tern")),
        "wanted a pass 1 bound anew by an ahead file naming a part of pass 2 refused \
         as any such file is, not answered as the pass 1 that landed"
    );
    assert_eq!(
        kestrel.dialled().len(),
        1,
        "wanted no stream dialled for a pass that is refused"
    );
}
