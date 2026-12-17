//! Where a run that names cores is sent first among machines that
//! lend only a share of their cores while they hold sessions.

use serde_json::json;

use super::{
    Kits, Load, Loads, Machine, Placement, Weights, Work, cores, cores_counted, decide_at, first,
    machine, needing, now, with_runs,
};

/// `machine` declaring that it lends `share` of its cores to runs
/// while it holds sessions, as its node says it to its realm.
fn lending(machine: &Machine, share: f64) -> Machine {
    let mut said = serde_json::to_value(machine).expect("a machine says itself");
    said["declared"]["lends_with_sessions"] = json!(share);
    serde_json::from_value(said).expect("and reads as it was said")
}

/// A load of `sessions` running sessions and nothing placed.
fn holding(sessions: u32) -> Load {
    Load {
        sessions,
        ..Load::default()
    }
}

/// Work that prefers `asked` cores free and needs nothing.
fn preferring(asked: u32) -> Work {
    Work {
        prefers: vec![cores(asked)],
        ..needing(Vec::new())
    }
}

/// Where `work` goes among `realm`, whose first machine carries
/// `load`, and whether that first machine met what `work` prefers.
/// Each case here lays a realm that takes its work, so work placed
/// nowhere fails its case aloud with what was decided instead, and
/// is never read as a machine of another name.
fn sent(work: &Work, realm: &[Machine], load: Load) -> (String, usize) {
    let carries = realm.first().expect("a realm here holds a machine");
    let loads = Loads::from([(carries.name.clone(), load)]);
    let unheard = (&[][..], &Kits::default());
    let run = Weights::for_a_run();
    let decided = decide_at(work, realm, &loads, unheard, now(), &mut first, &run);
    let met = decided
        .judged
        .iter()
        .find(|judged| judged.machine == carries.name)
        .expect("each machine of the realm is judged, the one that carries the load too")
        .preferred;
    let Placement::Placed { machine, .. } = decided.placement else {
        panic!("the work was placed nowhere: {:?}", decided.placement);
    };
    (machine, met)
}

/// Kestrel, with the most memory free, lending half of its eight
/// cores while it holds sessions, and osprey, each with two cores
/// said by its runs.
fn realm() -> [Machine; 2] {
    let kestrel = with_runs(machine("kestrel", "linux", 60, &[]), 2, None, None);
    let osprey = with_runs(machine("osprey", "linux", 8, &[]), 2, None, None);
    [lending(&kestrel, 0.5), osprey]
}

#[test]
fn a_machine_holding_a_session_is_ranked_by_the_share_of_its_cores_it_lends() {
    let realm = realm();
    assert_eq!(
        (
            sent(&preferring(3), &realm, holding(0)),
            sent(&preferring(3), &realm, holding(1)),
        ),
        (("kestrel".to_owned(), 1), ("osprey".to_owned(), 0)),
        "two said and four kept for its sessions of eight leave two, so a run that prefers \
         three goes first where they are free"
    );
    assert_eq!(
        sent(&preferring(2), &realm, holding(1)),
        ("kestrel".to_owned(), 1),
        "and one that prefers the two it lends yet goes there, where the most memory is free"
    );
    assert_eq!(
        sent(&needing(vec![cores(3)]), &realm[..1], holding(1)),
        ("kestrel".to_owned(), 0),
        "a run that needs three is never refused for the cores kept: its own queue judges that"
    );
}

#[test]
fn only_a_machine_that_says_a_share_and_holds_a_session_keeps_cores_back() {
    let [lends, osprey] = realm();
    let silent = with_runs(machine("kestrel", "linux", 60, &[]), 2, None, None);
    let went = |kestrel: &Machine, load: Load| {
        let realm = [kestrel.clone(), osprey.clone()];
        sent(&preferring(3), &realm, load).0
    };
    assert_eq!(
        [
            went(&lends, holding(2)),
            went(&silent, holding(2)),
            went(&lends, holding(0)),
            went(&lending(&silent, 1.0), holding(2)),
        ],
        ["osprey", "kestrel", "kestrel", "kestrel"],
        "one that says no share, one that holds no session and one that lends all its cores \
         each lend all"
    );
}

#[test]
fn the_share_of_its_cores_a_machine_lends_is_rounded_down() {
    let idle = with_runs(machine("kestrel", "linux", 60, &[]), 0, None, None);
    let met = |share: f64, asked: u32| {
        let realm = [lending(&idle, share)];
        sent(&preferring(asked), &realm, holding(1)).1
    };
    assert_eq!(
        [met(0.3, 2), met(0.3, 3), met(0.0, 1), met(1.0, 8)],
        [1, 0, 0, 1],
        "three tenths of eight cores lends two, none of them lends none, and all lends eight"
    );
    let given = |asked: u32| {
        let mut said = serde_json::to_value(lending(&idle, 0.5)).expect("a machine says itself");
        said["declared"]["cores"] = json!(4);
        let realm = [serde_json::from_value(said).expect("and reads as it was said")];
        sent(&preferring(asked), &realm, holding(1)).1
    };
    assert_eq!(
        [given(2), given(3)],
        [1, 0],
        "and of a machine given four of the eight cores it shows, half of the four"
    );
}

#[test]
fn a_run_is_counted_the_most_cores_it_prefers_free_of_those_kept_for_sessions() {
    let [kestrel, _] = realm();
    let work = Work {
        prefers: vec![cores(2), cores(3)],
        ..needing(Vec::new())
    };
    assert_eq!(
        (
            cores_counted(&work, &kestrel, holding(0), now()),
            cores_counted(&work, &kestrel, holding(1), now()),
        ),
        (Some(3), Some(2)),
        "counted by the rule it was sent by: three where no session is held, two beside one"
    );
}
