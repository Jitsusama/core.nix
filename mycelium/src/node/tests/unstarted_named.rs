//! Why no word is left for a session whose carry failed: said by the
//! name of the machine it was carried from.
//!
//! A node leaves the word that a carry failed with nothing started
//! only where its own record says so, and says why where it leaves
//! none. That why is told to whoever answers for the session, on
//! whichever machine they stand, so it names the machine. Each case
//! asks osprey's node of HARBOR's session, carried to tern, and holds
//! the why whole.

use std::collections::HashMap;

use super::carry_failed::{QUEST, carried_on};
use super::*;

mod brought;

/// Osprey's node holding HARBOR's session, which carried to tern and
/// closed, with the handover its done file lies in and when the
/// carry began. Its record keeps the carry as skiff's.
fn osprey_keeping_skiffs(dir: &Path) -> (Shared<Memory>, PathBuf, jiff::Timestamp) {
    let (mut osprey, _session, began) = carried_on(dir, "KESTRL");
    let handover = named_osprey(&mut osprey);
    (osprey, handover, began)
}

/// Has the node `skiff` go by osprey from here on, the handover its
/// sessions left HARBOR's quest named for it as they name one, and
/// answers that handover.
fn named_osprey(skiff: &mut Shared<Memory>) -> PathBuf {
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let was = through::handover(&scratch, QUEST, &skiff.machine);
    skiff.machine = "osprey".to_owned();
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::rename(was, &handover).expect("its handover goes by its name");
    handover
}

/// As [`osprey_keeping_skiffs`], its record keeping the carry as
/// osprey's own, and as failed at `step` where one is given.
fn osprey_carried_on(dir: &Path, step: Option<&str>) -> (Shared<Memory>, PathBuf) {
    let (osprey, handover, began) = osprey_keeping_skiffs(dir);
    kept_as_its_own(&osprey);
    if let Some(step) = step {
        let failure = json!({"failed": format!("s-harbour:{began}"), "step": step,
                             "said": jiff::Timestamp::now().to_string()});
        ordered::keep(&osprey.carries, &failure).expect("its failure is kept");
    }
    (osprey, handover)
}

/// Has `osprey`'s record keep HARBOR's carry as osprey's own, where
/// it kept it as skiff's.
fn kept_as_its_own(osprey: &Shared<Memory>) {
    let kept = fs::read_to_string(&osprey.carries).expect("its record reads");
    let own = kept.replace(r#""from":"skiff""#, r#""from":"osprey""#);
    assert_ne!(
        own, kept,
        "wanted the carry's line to say where it was from"
    );
    fs::write(&osprey.carries, own).expect("its record is kept as osprey's");
}

/// Why `osprey` leaves no word in `handover` that the carry of
/// HARBOR's session failed with nothing started, its sessions seen
/// `elsewhere`.
fn unsaid(osprey: &Shared<Memory>, handover: &Path, elsewhere: &[(&str, &str)]) -> String {
    let carries = kept::read(&osprey.carries, jiff::Timestamp::MIN).expect("they read");
    let elsewhere: HashMap<String, String> = elsewhere
        .iter()
        .map(|(id, on)| ((*id).to_owned(), (*on).to_owned()))
        .collect();
    osprey
        .failed_unstarted(handover, "s-harbour", (&carries, &elsewhere))
        .map(|_| ())
        .expect_err("wanted no word left for it")
}

#[test]
fn a_session_seen_on_another_machine_is_started_nowhere_on_the_one_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover) = osprey_carried_on(dir.path(), Some("push"));
    assert_eq!(
        unsaid(&osprey, &handover, &[("s-harbour", "tern")]),
        "it is seen on tern, so nothing is started on osprey",
        "wanted the machine nothing is started on said by its name"
    );
}

#[test]
fn a_record_that_keeps_no_carry_from_its_machine_says_so_by_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover, _) = osprey_keeping_skiffs(dir.path());
    assert_eq!(
        unsaid(&osprey, &handover, &[]),
        "no carry of it from osprey is kept, so whether one is on its way can't be told",
        "wanted the machine no carry is kept from said by its name"
    );
}

#[test]
fn a_newest_carry_not_kept_as_failed_is_said_from_its_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover) = osprey_carried_on(dir.path(), None);
    assert_eq!(
        unsaid(&osprey, &handover, &[]),
        "its newest carry from osprey isn't kept as failed, so it may be on its way yet",
        "wanted the machine its newest carry is from said by its name"
    );
}

#[test]
fn a_newest_carry_that_failed_at_its_start_is_said_from_its_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover) = osprey_carried_on(dir.path(), Some("start"));
    assert_eq!(
        unsaid(&osprey, &handover, &[]),
        "its newest carry from osprey failed at its start step, by which a start may have \
         been asked where it went",
        "wanted the machine its newest carry is from said by its name"
    );
}

#[test]
fn a_done_file_left_before_its_newest_carry_is_said_from_its_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover) = osprey_carried_on(dir.path(), Some("push"));
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    let done = json!({"session": "s-harbour", "at": before.to_string()});
    fs::write(handover.join("s-harbour.done.json"), done.to_string()).expect("it left earlier");
    assert_eq!(
        unsaid(&osprey, &handover, &[]),
        "its done file was left before its newest carry from osprey was ordered, so it is no \
         word of that carry",
        "wanted the machine its newest carry is from said by its name"
    );
}

#[test]
fn a_done_file_started_from_is_started_nowhere_on_the_machine_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, handover) = osprey_carried_on(dir.path(), Some("push"));
    fs::write(handover.join("s-harbour.started"), "s-harbour\n").expect("its start is marked");
    assert_eq!(
        unsaid(&osprey, &handover, &[]),
        "its done file has been started from, or is gone, so it may run where that start \
         went, and nothing is started on osprey",
        "wanted the machine nothing is started on said by its name"
    );
}
