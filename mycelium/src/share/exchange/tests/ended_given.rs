//! A quest that ends on a machine while a worker is given it. The
//! worker's link walks the quest, and so says the README that ended
//! it, while the worker names it live, and stops only once the worker
//! says it ended there too or names it no more, and no file asked of
//! the worker is unanswered. A stop made by another link leaves the
//! worker its gift for the end alone: its own link then shares the
//! quest again, as ended, takes what the worker still writes of it,
//! and takes the gift back once the end has reached the worker, the
//! quest is live here again, or the worker is one beside this
//! machine. One a person stopped sharing is shared again for no
//! worker's end, and a gift that is no person's, as a carry's own
//! session, goes with the stop.

use super::*;

const MADE: &str = "attachments/made.md";

/// The README that ends the quest at skiff.
fn ended() -> String {
    shared_readme("concluded")
}

/// skiff and tern, given the quest to write, each end of their link,
/// tern having said that it shares the quest, live.
fn named_live_by_tern() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, tern, mut near, mut far) = lent("tern", &shared_readme("active"), &journey_of(&[]));
    talk(&mut near, &mut far);
    (skiff, tern, near, far)
}

/// Ends the quest at skiff and stops its share there as the look of
/// a link to kestrel does, a machine that names the quest no more:
/// answers kestrel and skiff's end of that link.
fn stopped_for_kestrel(skiff: &Machine) -> (Machine, Exchange) {
    skiff.write("README.md", &ended());
    let kestrel = Machine::new("kestrel");
    let mut peer = skiff.exchange(&kestrel);
    let done = peer.stops_ended(&skiff.places.ledgers(), QUEST);
    assert!(
        done.expect("stopped"),
        "wanted the link to kestrel done with the quest"
    );
    (kestrel, peer)
}

/// Whether skiff shares the quest, and whether tern is given it.
fn shared_and_given(skiff: &Machine) -> (bool, bool) {
    let places = &skiff.places;
    (places.ledgers().shares(QUEST), places.given("tern", QUEST))
}

/// What a worker says it shares when it shares nothing.
pub(super) fn shares_nothing() -> Say {
    handovers_named(Vec::new(), BTreeMap::new())
}

/// What tern says it shares when it shares the quest and says that
/// it ended there.
pub(super) fn ended_at_tern() -> Say {
    let mut says = handovers_named(vec![QUEST.to_owned()], BTreeMap::new());
    if let Say::Shares { ended, .. } = &mut says {
        ended.insert(QUEST.to_owned());
    }
    says
}

/// The lines skiff's log said of a gift kept for an end taken back.
fn said_taken_back() -> Vec<String> {
    crate::lines::said_holding("a worker that kept it for its end alone")
}

/// The line skiff's log says as tern's gift kept for an end goes.
fn taken_back_as(why: &str) -> String {
    format!("{QUEST} is taken back from tern, a worker that kept it for its end alone: {why}")
}

/// Holds that the README that ended the quest at skiff reached
/// tern, and that skiff then stopped sharing the quest and took it
/// back from tern.
fn reached_tern(skiff: &Machine, tern: &Machine) {
    assert_eq!(
        tern.read("README.md"),
        Some(ended()),
        "the README that ended the quest at skiff reaches tern"
    );
    assert_eq!(
        shared_and_given(skiff),
        (false, false),
        "and skiff then shares it no longer and has taken it back from tern"
    );
}

/// Holds that skiff's log said once that the gift tern kept for an
/// end went, as `why` says, that tern is given the quest no longer,
/// and that skiff shares it or not as `shared` says.
fn went_as(skiff: &Machine, why: &str, shared: bool) {
    assert_eq!(
        said_taken_back(),
        [taken_back_as(why)],
        "skiff's log says the gift goes, and why"
    );
    assert_eq!(
        shared_and_given(skiff),
        (shared, false),
        "and tern is given the quest no longer, which is shared here or not as it was"
    );
}

#[test]
fn an_end_reaches_a_worker_given_the_quest_before_its_gift_goes() {
    let (skiff, tern, mut near, mut far) = named_live_by_tern();
    skiff.write("README.md", &ended());
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    reached_tern(&skiff, &tern);
}

#[test]
fn a_quest_another_link_stops_stays_with_its_worker_for_its_end_alone() {
    let (skiff, _tern, _near, _far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    let writes = skiff.places.given_to_write("tern", QUEST);
    assert_eq!(
        (shared_and_given(&skiff), writes),
        ((false, true), false),
        "shared no longer, tern keeps the quest, though not as one given to write"
    );
    let said = format!(
        "{QUEST} has ended, and each worker given it keeps it for its end alone until its \
         own link finds that it ended there too, that the worker names it no more, or that \
         it is live here again: tern"
    );
    assert_eq!(
        crate::lines::said_holding("keeps it for its end alone until"),
        [said],
        "and skiff's log says once who keeps it, and until when"
    );
}

#[test]
fn a_carrys_own_session_goes_as_another_link_stops_the_quest() {
    let (skiff, _tern, _near, _far) = named_live_by_tern();
    let places = &skiff.places;
    let asked = places.session_for_a_carry("osprey", QUEST);
    asked.expect("a carry asks a session for osprey");
    let _stopped = stopped_for_kestrel(&skiff);
    assert_eq!(
        (places.given("tern", QUEST), places.given("osprey", QUEST)),
        (true, false),
        "tern, given the quest by a person, keeps it, and osprey's session, no person's, goes"
    );
}

#[test]
fn a_worker_kept_a_quest_for_its_end_takes_the_readme_that_ended_it() {
    let (skiff, tern, mut near, mut far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    for _ in 0..5 {
        talk(&mut near, &mut far);
    }
    reached_tern(&skiff, &tern);
    let said = format!(
        "{QUEST} has ended here, and tern, a worker that keeps it for its end alone, names \
         it live, so it is shared again from here, as ended, until tern says it ended there \
         too or names it no more: no other machine's word stops the share meanwhile, and 1 \
         of the 8 this link shares so at once is shared so now"
    );
    assert_eq!(
        crate::lines::said_holding("a worker that keeps it for its end alone, names it live"),
        [said],
        "skiff's log says once that it shares the quest again, for whom and how many so"
    );
}

#[test]
fn no_other_machines_word_stops_a_quest_shared_again_for_a_workers_end() {
    let (skiff, _tern, mut near, _far) = named_live_by_tern();
    let (kestrel, mut peer) = stopped_for_kestrel(&skiff);
    near.look().expect("skiff looks on its link to tern");
    let mut there = kestrel.exchange(&skiff);
    for _ in 0..2 {
        talk(&mut peer, &mut there);
    }
    assert_eq!(
        shared_and_given(&skiff),
        (true, true),
        "shared again for tern, which keeps it, whatever kestrel names"
    );
}

#[test]
fn what_a_worker_wrote_of_a_quest_kept_for_its_end_comes_home_first() {
    let (skiff, tern, mut near, mut far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    tern.write(MADE, "a draft tern wrote\n");
    for _ in 0..5 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some("a draft tern wrote\n"),
        "what tern, once given the quest to write, wrote of it reaches skiff"
    );
    reached_tern(&skiff, &tern);
}

#[test]
fn a_stop_waits_for_a_file_asked_of_the_worker() {
    let (skiff, tern, mut near, mut far) = named_live_by_tern();
    tern.write(MADE, "a draft tern wrote\n");
    far.watch.hear_anything();
    let mut asked = Vec::new();
    for say in far.look().expect("tern looks") {
        asked.extend(near.hear(say).expect("skiff hears"));
    }
    let wants = |say: &Say| matches!(say, Say::Want { file, .. } if file.ends_with("made.md"));
    assert!(
        asked.iter().any(wants),
        "wanted skiff asking tern for the file: {asked:?}"
    );
    // The end is written, and tern says the quest ended there too,
    // before any of what skiff asked is answered.
    skiff.write("README.md", &ended());
    near.hear(ended_at_tern()).expect("skiff hears");
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    assert_eq!(
        shared_and_given(&skiff),
        (true, true),
        "shared still, and tern's still, while the file asked of tern is unanswered"
    );
}

#[test]
fn a_quest_live_again_is_taken_back_from_a_worker_kept_it_for_its_end() {
    let (skiff, _tern, mut near, _far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    went_as(&skiff, "it is live here again", true);
}

#[test]
fn a_worker_that_names_a_quest_kept_for_its_end_no_more_is_given_it_no_longer() {
    let (skiff, _tern, mut near, _far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    near.hear(shares_nothing()).expect("skiff hears");
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    went_as(&skiff, "tern names it live no more", false);
}

#[test]
fn a_worker_beside_this_one_keeps_no_quest_for_its_end() {
    let (skiff, tern, _near, _far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    let (mut near, _far) = beside(&skiff, &tern);
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    let why = "tern is a worker beside this machine, and no hypha is shared again for one";
    went_as(&skiff, why, false);
}

#[test]
fn a_quest_a_person_stopped_sharing_is_shared_again_for_no_workers_end() {
    let (skiff, _tern, mut near, _far) = named_live_by_tern();
    let _stopped = stopped_for_kestrel(&skiff);
    share(&skiff, QUEST);
    let stopped = skiff.places.ledgers().stop(QUEST);
    stopped.expect("a person stops skiff's share of the quest");
    for _ in 0..2 {
        near.watch.hear_anything();
        near.look().expect("skiff looks");
    }
    assert_eq!(
        shared_and_given(&skiff),
        (false, true),
        "shared again for no end, the gift standing as it was kept"
    );
}
