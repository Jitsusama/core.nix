//! A kit's newness orders machines only where they have space: one
//! short of spare processors or memory, or carrying as many starts
//! its record doesn't yet show as a machine to fill may, is weighed as
//! a machine whose kit is unheard.

use super::{
    KEEPS_ONE, Kits, Limit, Load, Loads, Machine, Need, PACKS_AT_ONCE, Weights, Work, carrying,
    decide_at, first, heard_in_turn, machine, made_carrying, needing, now, over,
};

/// The kit heard first, and the one heard two days on.
const OLDER: &str = "/nix/store/aaaa-kit-1";
const NEWER: &str = "/nix/store/bbbb-kit-2";

/// `one` with `share` of its processors busy, as its node says it.
fn busy(mut one: Machine, share: f64) -> Machine {
    one.cpu.busy = Some(share);
    one
}

/// Which of `realm` may take `work` as `weights` weigh it, each with
/// a chance of it, where the kit of its first machine was heard two
/// days before the others' and each machine carries its `loads`.
fn drawn(work: &Work, realm: &[Machine], loads: &Loads, weights: &Weights) -> Vec<String> {
    let (older, _) = realm.split_first().expect("a realm of machines");
    let kits: Kits = heard_in_turn(std::slice::from_ref(older), realm);
    let heard = (&[][..], &kits);
    let decision = decide_at(work, realm, loads, heard, now(), &mut first, weights);
    (decision.judged.into_iter())
        .filter(|one| one.chance > 0.0)
        .map(|one| one.machine)
        .collect()
}

// A machine without space is weighed as one naming no kit, so beside
// a machine that names none neither goes first by a kit and the two
// go by headroom.
#[test]
fn a_kit_with_no_space_counts_for_nothing_beside_a_machine_naming_no_kit() {
    let mut bare = busy(carrying("osprey", 17, OLDER), 0.5);
    bare.kit = None;
    let realm = [bare, busy(carrying("tern", 60, NEWER), 0.8)];
    assert_eq!(
        drawn(
            &needing(vec![Need::Cloud]),
            &realm,
            &Loads::new(),
            &Weights::STARTING
        ),
        ["tern"],
        "the machine with the more headroom, though its processors are short of a quarter \
         spare and the other names no kit"
    );
}

// A kit refused goes last still where its machine has no space: it
// is weighed as refused, after a kit unheard, whatever its headroom.
#[test]
fn a_refused_kit_with_no_space_goes_after_another_with_none() {
    let mut refused = busy(carrying("kestrel", 60, "/srv/kit"), 0.8);
    refused.kit.as_mut().expect("a kit").refused = Some("it isn't in the store".to_owned());
    let realm = [busy(carrying("osprey", 17, OLDER), 0.8), refused];
    assert_eq!(
        drawn(
            &needing(vec![Need::Cloud]),
            &realm,
            &Loads::new(),
            &Weights::STARTING
        ),
        ["osprey"],
        "the machine whose kit is not refused, though the refused one has the more headroom"
    );
}

/// An older kit's machine to fill, idle with 40 GiB free, and a
/// newest kit's beside it with `share` of its processors busy.
fn older_beside_newest(share: f64) -> [Machine; 2] {
    [
        made_carrying("osprey", 40, OLDER),
        busy(made_carrying("tern", 40, NEWER), share),
    ]
}

// The newest kit goes first only among machines with space, so a
// start lands on an older kit's machine that has it before a newest
// one whose processors are all but spent, neither refused nor left
// waiting; with a quarter of them spare the newest goes first still.
#[test]
fn a_start_passes_a_newest_kit_short_of_processors_for_an_older_with_space() {
    let plain = needing(Vec::new());
    assert_eq!(
        drawn(
            &plain,
            &older_beside_newest(0.99),
            &Loads::new(),
            &KEEPS_ONE
        ),
        ["osprey"],
        "the older kit's machine, idle, before the newest with a hundredth of its \
         processors spare"
    );
    assert_eq!(
        drawn(
            &plain,
            &older_beside_newest(0.75),
            &Loads::new(),
            &KEEPS_ONE
        ),
        ["tern"],
        "the newest kit's machine while a quarter of its processors are spare"
    );
}

// Memory counts as processors do: under a quarter of it available,
// the newest kit's machine is passed for an older one with space.
#[test]
fn a_start_passes_a_newest_kit_short_of_memory_for_an_older_with_space() {
    let plain = needing(Vec::new());
    let short = [
        made_carrying("osprey", 40, OLDER),
        made_carrying("tern", 8, NEWER),
    ];
    assert_eq!(
        drawn(&plain, &short, &Loads::new(), &KEEPS_ONE),
        ["osprey"],
        "the older kit's machine before the newest with an eighth of its memory available"
    );
    let spare = [short[0].clone(), made_carrying("tern", 16, NEWER)];
    assert_eq!(
        drawn(&plain, &spare, &Loads::new(), &KEEPS_ONE),
        ["tern"],
        "the newest kit's machine while a quarter of its memory is available"
    );
}

// A burst moves on from the newest kit before its measure shows the
// starts: once it carries as many unshown as a machine to fill may,
// the next goes to an older kit's machine with space.
#[test]
fn a_start_passes_a_newest_kit_carrying_its_most_unshown_starts_for_an_older_with_space() {
    let plain = needing(Vec::new());
    let realm = older_beside_newest(0.0);
    let carrying = |placed: u32| {
        let load = Load {
            placed,
            ..Load::default()
        };
        Loads::from([("tern".to_owned(), load)])
    };
    assert_eq!(
        drawn(&plain, &realm, &carrying(PACKS_AT_ONCE), &KEEPS_ONE),
        ["osprey"],
        "the older kit's machine once the newest carries its most starts unshown"
    );
    assert_eq!(
        drawn(&plain, &realm, &carrying(PACKS_AT_ONCE - 1), &KEEPS_ONE),
        ["tern"],
        "the newest kit's machine while it carries one fewer"
    );
}

// Work needing a cloud machine weighs every machine's own kit, and
// by the same measure: a newest kit with no space yields to an older
// one that has it.
#[test]
fn cloud_work_passes_a_newest_kit_with_no_space_for_an_older_with_space() {
    let cloud = needing(vec![Need::Cloud]);
    assert_eq!(
        drawn(
            &cloud,
            &older_beside_newest(0.99),
            &Loads::new(),
            &Weights::STARTING
        ),
        ["osprey"],
        "the older kit's machine, idle, before the newest with its processors spent"
    );
}

// Where no machine has space no kit goes first, so the start goes
// where the most headroom is.
#[test]
fn no_kit_decides_a_start_where_no_kits_machine_has_space() {
    let realm = [
        busy(made_carrying("osprey", 40, OLDER), 0.8),
        busy(made_carrying("tern", 40, NEWER), 0.99),
    ];
    assert_eq!(
        drawn(&needing(Vec::new()), &realm, &Loads::new(), &KEEPS_ONE),
        ["osprey"],
        "the machine with a fifth of its processors spare, though its kit is the older"
    );
}

// A machine that is none to fill is weighed as the newest of the kits
// that count beside it, so it stands among the machines with space as
// it would among all: a newest kit with no space lends it nothing,
// and it goes by its headroom against an older kit's machine.
#[test]
fn a_machine_none_to_fill_is_weighed_by_the_kits_of_machines_with_space_alone() {
    let realm = [
        made_carrying("osprey", 40, OLDER),
        busy(made_carrying("tern", 40, NEWER), 0.99),
        machine("skiff", "linux", 20, &["work"]),
    ];
    assert_eq!(
        drawn(&needing(Vec::new()), &realm, &Loads::new(), &KEEPS_ONE),
        ["osprey"],
        "the older kit's machine, which has the more headroom, before the person's own"
    );
}

// A machine that is none to fill and has no space is weighed as one
// whose kit is unheard, whatever headroom its memory gives it.
#[test]
fn a_machine_none_to_fill_with_no_space_is_weighed_as_a_kit_unheard() {
    let realm = [
        busy(made_carrying("osprey", 17, OLDER), 0.5),
        busy(made_carrying("tern", 40, NEWER), 0.99),
        busy(machine("skiff", "linux", 60, &["work"]), 0.8),
    ];
    assert_eq!(
        drawn(&needing(Vec::new()), &realm, &Loads::new(), &KEEPS_ONE),
        ["osprey"],
        "the older kit's machine with space, before the person's own with a fifth of its \
         processors spare and the more headroom"
    );
}

// Space is asked of the first tier alone: a machine past a limit of
// its queue's has none, whatever stands idle there, so of two such
// neither kit goes first and the work goes where the most headroom
// is.
#[test]
fn no_kit_decides_between_machines_past_a_limit_though_each_has_spare() {
    let realm = [
        over(busy(carrying("osprey", 60, OLDER), 0.3), &[Limit::Cpu]),
        over(busy(carrying("tern", 20, NEWER), 0.7), &[Limit::Cpu]),
    ];
    assert_eq!(
        drawn(
            &needing(vec![Need::Cloud]),
            &realm,
            &Loads::new(),
            &Weights::STARTING
        ),
        ["osprey"],
        "osprey, where the most headroom is, since neither machine past a limit has space"
    );
}
