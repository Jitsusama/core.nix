//! A quest that ended on a machine, which stopped sharing it, and is
//! live there again before another machine, which still names it live
//! with a README that holds no change the ended one lacks, has taken
//! its end. Taken up from that machine it waits for no copy: it is
//! shared again from what its README stood at as its sharing stopped,
//! and so is one found waiting, each said once. What was kept of the
//! README outlasts a stop or an end of a ledger that names none. Any
//! other record set to wait is said once, and a share of one that
//! waits is refused with the finding to tell. A record found waiting
//! whose README says the quest ended waits still; one shared for the
//! quests under it starts its README alone; and the link that lifts a
//! wait says the quest anew and whole.

use super::*;

/// A quest kestrel comes to share, so it says what it shares anew.
const LATER: &str = "QEST-20261013-4UHC5R";

/// Has kestrel share another quest, so it says what it shares anew.
pub(super) fn shares_another(kestrel: &Machine) {
    let other = kestrel.places.record(LATER).join("README.md");
    fs::create_dir_all(other.parent().expect("a file has a folder")).expect("made");
    fs::write(other, "# Later\n").expect("written");
    share(kestrel, LATER);
}

/// What skiff's README holds under its head once reopened.
const REOPENED: &str = "changed on kestrel\nended at skiff\nreopened at skiff\n";

/// The shared README saying `status`, with `lines` under its head.
pub(super) fn readme(status: &str, lines: &str) -> String {
    format!("{}{lines}", shared_readme(status))
}

/// Skiff and kestrel, the quest ended at skiff alone, with links made
/// anew over which neither has said anything yet: kestrel changed its
/// README, then skiff concluded it and stopped sharing it while
/// kestrel was away, so kestrel names it live with a README that
/// holds no change skiff's lacks, and has yet to be sent its end.
fn ended_at_skiff_alone() -> (Machine, Machine, Exchange, Exchange) {
    ended_at_skiff_after(|_, _, _, _| {})
}

/// Skiff and kestrel as [`ended_at_skiff_alone`] leaves them, the
/// two having done `before`, linked, while both shared the quest.
/// Over the links answered nothing is said yet: once the two talk,
/// the end skiff holds is kestrel's to take, where skiff's README
/// still says the quest ended.
pub(super) fn ended_at_skiff_after(
    before: impl Fn(&Machine, &Machine, &mut Exchange, &mut Exchange),
) -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared_with_a_map(&skiff);
    {
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        kestrel.write("README.md", &readme("active", "changed on kestrel\n"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        before(&skiff, &kestrel, &mut near, &mut far);
        let ended = readme("concluded", "changed on kestrel\nended at skiff\n");
        skiff.write("README.md", &ended);
        for _ in 0..2 {
            near.watch.hear_anything();
            near.look().expect("skiff looks");
        }
    }
    let ended = skiff.places.ledgers().end(QUEST);
    ended.expect("skiff stops sharing it");
    let (near, far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    (skiff, kestrel, near, far)
}

/// Reopens the quest at skiff, lays a file of it there and changes
/// one both machines hold.
fn reopens(skiff: &Machine) {
    skiff.write("README.md", &readme("active", REOPENED));
    skiff.write("attachments/note.md", "laid at skiff since\n");
    skiff.write("attachments/map.md", "the map, drawn again at skiff\n");
}

/// Sets skiff's record to wait for kestrel's copy, as a take-up
/// that weighed nothing left it: a ledger that waits and names no
/// file.
fn waits_by_hand(skiff: &Machine) {
    let mut held = skiff.places.ledgers().hold(QUEST).expect("held");
    held.ledger.aside = true;
    held.ledger.waits_for = Some("kestrel".to_owned());
    held.keep().expect("kept");
}

/// The line skiff's log says as it shares the reopened quest again.
fn said_again() -> String {
    format!(
        "{QUEST} ended here, where its sharing stopped, and is live here again, so this \
         machine shares it again from what its README stood at as it stopped: its record \
         stays where it is and waits for no copy of kestrel's"
    )
}

/// Skiff and kestrel linked anew, having said all each has to say.
pub(super) fn linked_anew(skiff: &Machine, kestrel: &Machine) -> (Exchange, Exchange) {
    let (mut near, mut far) = (skiff.exchange(kestrel), kestrel.exchange(skiff));
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    (near, far)
}

/// Holds skiff to sharing the reopened quest as its own, said once,
/// and kestrel to having taken it.
fn shared_again(skiff: &Machine, kestrel: &Machine) {
    let ledger = skiff.places.ledgers().read(QUEST);
    let ledger = ledger.expect("skiff shares the quest");
    assert_eq!(
        (ledger.aside, ledger.waits_for.as_deref()),
        (false, None),
        "skiff's record waits for no copy"
    );
    assert!(
        ledger.files.contains_key(README),
        "skiff's ledger names its README: {:?}",
        ledger.files.keys().collect::<Vec<_>>()
    );
    let reopened = Some(readme("active", REOPENED));
    assert_eq!(
        skiff.read("README.md"),
        reopened,
        "the reopened README stands at skiff"
    );
    assert_eq!(kestrel.read("README.md"), reopened, "and kestrel takes it");
    assert_eq!(
        kestrel.read("attachments/note.md").as_deref(),
        Some("laid at skiff since\n"),
        "a file laid at skiff since crosses"
    );
    let drawn = Some("the map, drawn again at skiff\n".to_owned());
    assert_eq!(
        skiff.read("attachments/map.md"),
        drawn,
        "a file both held, changed at skiff since, stands at skiff"
    );
    assert_eq!(
        kestrel.read("attachments/map.md"),
        drawn,
        "and kestrel takes it"
    );
    assert!(
        !skiff.places.state.join("before-share").exists(),
        "nothing of skiff's record moved aside"
    );
    assert_eq!(
        crate::lines::said_holding("is live here again"),
        [said_again()],
        "skiff's log says once that it shares the quest again"
    );
}

#[test]
fn a_quest_reopened_where_it_ended_waits_for_no_copy_and_is_shared_again() {
    let (skiff, kestrel, mut near, mut far) = ended_at_skiff_alone();
    reopens(&skiff);
    shares_another(&kestrel);
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    shared_again(&skiff, &kestrel);
    let shareable = skiff.places.shareable(QUEST);
    shareable.expect("a share of it from skiff is refused nothing");
    drop((near, far));
    let _linked = linked_anew(&skiff, &kestrel);
    shared_again(&skiff, &kestrel);
}

#[test]
fn a_reopened_quests_record_found_waiting_is_shared_again_at_the_next_look() {
    let (skiff, kestrel, mut near, mut far) = ended_at_skiff_alone();
    reopens(&skiff);
    waits_by_hand(&skiff);
    for _ in 0..4 {
        talk(&mut near, &mut far);
    }
    shared_again(&skiff, &kestrel);
}

/// Holds what was kept of skiff's README as its sharing stopped to
/// outlasting `stops`, run on a ledger of it that waits and names no
/// file.
fn what_was_kept_outlasts(stops: impl Fn(&Ledgers) -> io::Result<()>) {
    let (skiff, _kestrel, near, far) = ended_at_skiff_alone();
    drop((near, far));
    let ledgers = skiff.places.ledgers();
    let kept = ledgers.stopped_at(QUEST).map(|kept| kept.readme);
    assert!(
        kept.as_ref().is_some_and(|kept| kept.hash.is_some()),
        "what its README stood at is kept as its sharing stops: {kept:?}"
    );
    waits_by_hand(&skiff);
    stops(&ledgers).expect("the waiting ledger's share stops");
    assert_eq!(
        ledgers.stopped_at(QUEST).map(|kept| kept.readme),
        kept,
        "what was kept stands as it was"
    );
}

#[test]
fn what_was_kept_of_a_readme_outlasts_a_persons_stop_of_a_ledger_that_names_none() {
    what_was_kept_outlasts(|ledgers| ledgers.stop(QUEST));
}

#[test]
fn what_was_kept_of_a_readme_outlasts_the_end_of_a_ledger_that_names_none() {
    what_was_kept_outlasts(|ledgers| ledgers.end(QUEST));
}

#[test]
fn a_record_set_to_wait_for_another_machines_copy_is_said_once() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    skiff.write("README.md", "# Skiff's own\n");
    kestrel.write("README.md", &shared_readme("active"));
    share(&kestrel, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    let said = format!(
        "{QUEST} is shared by kestrel, and this machine holds a record of it that it \
         doesn't share, so that record waits, neither read nor sent from here, and moves \
         aside as the first file of kestrel's copy is written here"
    );
    assert_eq!(
        crate::lines::said_holding("so that record waits"),
        [said],
        "skiff's log says once that its record waits"
    );
    assert_eq!(
        crate::lines::said_holding("is live here again"),
        Vec::<String>::new(),
        "and nothing of a quest shared again"
    );
}

#[test]
fn a_share_of_a_record_that_waits_is_refused_with_the_finding_to_tell() {
    let skiff = Machine::new("skiff");
    skiff.write("README.md", "# Skiff's own\n");
    waits_by_hand(&skiff);
    let refusal = format!(
        "{QUEST} is shared from kestrel, so the copy here moves aside as kestrel's comes, \
         and nothing shares or carries it from here until then: ask the same again once \
         the first file of kestrel's copy of its record is written here. Where none comes \
         while kestrel is linked, tell your orchestrator, as a finding, that {QUEST} here \
         waits for kestrel's copy"
    );
    let shared = skiff.places.offer(QUEST, &[]);
    let refused = shared.expect_err("a record that waits is shared by no name");
    assert_eq!(refused.to_string(), refusal, "a share by name says so");
    let carried = skiff.places.shareable(QUEST);
    let refused = carried.expect_err("nor is it carried");
    assert_eq!(refused.to_string(), refusal, "and what asks before a carry");
}

/// Skiff's ledger of the quest as a look of `near` reads it, its wait
/// lifted where that link finds the quest reopened at skiff.
fn looked_past_a_wait(
    skiff: &Machine,
    near: &mut Exchange,
) -> impl std::ops::Deref<Target = Ledger> {
    let ledgers = skiff.places.ledgers();
    let looked = ledgers.look(QUEST).expect("skiff's ledger is looked at");
    let after = near.waits_no_longer(&ledgers, QUEST, looked);
    after.expect("the look goes on")
}

#[test]
fn an_ended_quests_record_found_waiting_waits_still() {
    let (skiff, _kestrel, mut near, _far) = ended_at_skiff_alone();
    let noted = "changed on kestrel\nended at skiff\nnoted since\n";
    skiff.write("README.md", &readme("concluded", noted));
    waits_by_hand(&skiff);
    let ledger = looked_past_a_wait(&skiff, &mut near);
    assert_eq!(
        (ledger.aside, ledger.waits_for.as_deref()),
        (true, Some("kestrel")),
        "a quest whose README here says it ended is none reopened, so its record waits"
    );
    assert_eq!(
        crate::lines::said_holding("is live here again"),
        Vec::<String>::new(),
        "and the log says nothing of a quest shared again"
    );
}

#[test]
fn a_reopened_quest_shared_for_those_under_it_starts_its_readme_alone() {
    let (skiff, _kestrel, mut near, _far) = ended_at_skiff_alone();
    reopens(&skiff);
    waits_by_hand(&skiff);
    let mut held = skiff.places.ledgers().hold(QUEST).expect("held");
    held.ledger.above = true;
    held.keep().expect("kept, shared for the quests under it");
    drop(held);
    let ledger = looked_past_a_wait(&skiff, &mut near);
    assert_eq!(
        (ledger.aside, ledger.above),
        (false, true),
        "the wait is lifted, and the quest is shared for those under it still"
    );
    assert_eq!(
        ledger.files.keys().map(String::as_str).collect::<Vec<_>>(),
        [README],
        "a ledger shared for the quests under it names its README alone"
    );
}

#[test]
fn a_link_that_lifts_a_wait_at_a_look_walks_the_quest_and_says_it_whole() {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared_with_a_map(&skiff);
    let mut near = skiff.exchange(&kestrel);
    near.watch.hear_anything();
    near.look().expect("skiff looks");
    let ended = skiff.places.ledgers().end(QUEST);
    ended.expect("skiff stops sharing it, its README live");
    waits_by_hand(&skiff);
    near.watch.hear_anything();
    near.look().expect("skiff looks at the record that waits");
    skiff.write("README.md", &readme("active", "changed at skiff since\n"));
    skiff.write("attachments/map.md", "the map, drawn again at skiff\n");
    let says = near.look().expect("skiff looks, told of no change");
    let drawn = content(b"the map, drawn again at skiff\n").hash;
    let anew = |say: &Say| match say {
        Say::Shares { quests, .. } => quests.iter().any(|quest| quest == QUEST),
        _ => false,
    };
    let whole = |say: &Say| match say {
        Say::Holds { quest, files } => {
            let map = files.get("record/attachments/map.md");
            quest == QUEST && map.is_some_and(|map| map.hash.as_ref() == Some(&drawn))
        }
        _ => false,
    };
    assert!(
        says.iter().any(anew),
        "the link says the quest anew: {says:?}"
    );
    assert!(
        says.iter().any(whole),
        "and walks it and says it whole, its map as it stands now: {says:?}"
    );
}
