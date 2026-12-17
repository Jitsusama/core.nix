//! Which machine a strict session is eased to, by the system each
//! machine says.
//!
//! Each system's strict fence reads and writes its own way, a Mac's
//! more of the home folder than Linux's. The look carries a strict
//! session to a machine of another system all the same where both
//! say theirs, and to none where either can't. Each case eases
//! skiff, a Linux machine, with tern beside it: a Mac that holds its
//! fences and has the most room.

use super::*;

/// The fences each machine of these cases declares.
const KINDS: [Kind; 3] = [Kind::None, Kind::Fence, Kind::Strict];

/// Skiff over, tern beside it with the most room and osprey with
/// less, each declaring every fence and saying its system: Linux,
/// but tern, a Mac that holds its fences.
fn with_a_mac() -> Vec<Machine> {
    let mut realm = vec![
        machine("skiff", 86.0),
        machine("tern", 0.0),
        machine("osprey", 20.0),
    ];
    for one in &mut realm {
        one.declared = Some(declaring(&KINDS));
        one.system = Some("linux".to_owned());
    }
    realm[1].system = Some("macos".to_owned());
    realm[1].fences_held = true;
    realm
}

/// A session of skiff's, as [`cell`] makes one, strictly fenced.
fn strict() -> Cell {
    let mut cell = cell("s1");
    cell.fence = Some(Kind::Strict);
    cell
}

/// What skiff's look chooses of `cell` among `machines`, eleven
/// minutes over, none of them a worker.
fn chosen(machines: &[Machine], cell: &Cell) -> Choice {
    let declared = declaring(&KINDS);
    let here = Here {
        name: "skiff",
        declared: Some(&declared),
        machines,
        loads: &Loads::new(),
        workers: &BTreeSet::new(),
        guarded: &Guarded::of(&[]),
    };
    let history = hot_for(machines, 11);
    choose(
        &here,
        std::slice::from_ref(cell),
        &reading(machines, now()),
        &history,
        now(),
    )
}

// The look left every machine of another system out for a strict
// session, so one on Linux went to the next Linux machine though a
// Mac had more room, and nowhere with a Mac alone beside it.
#[test]
fn a_strict_session_is_eased_to_a_machine_of_another_system_that_says_it() {
    let mut realm = with_a_mac();
    assert_eq!(
        carries(&chosen(&realm, &strict())),
        Some(("s1", "tern")),
        "wanted the Mac, which has the most room and says its system, to take it"
    );
    realm.pop();
    assert_eq!(
        carries(&chosen(&realm, &strict())),
        Some(("s1", "tern")),
        "wanted the Mac to take it where it alone is beside"
    );
}

// A node that can't say its system is a node from before this, and
// what can't be told can't be judged: the look leaves such a
// machine out, and where the machine it eases can't say its own it
// says so once, of that machine, whatever another says.
#[test]
fn a_strict_session_is_eased_nowhere_a_system_cant_be_told() {
    let mut realm = with_a_mac();
    realm.pop();
    realm[1].system = None;
    assert_eq!(
        why_not(&chosen(&realm, &strict())),
        "S1: \"tern doesn't say its system, so only the person carries a strict session \
         there\"",
        "a machine that holds the fence and can't say its system takes none"
    );
    let unsaid = "S1: \"skiff can't say its own system, so only the person carries a \
                  strict session from it\"";
    realm[0].system = None;
    assert_eq!(
        why_not(&chosen(&realm, &strict())),
        unsaid,
        "where neither can say, it is said of the machine eased"
    );
    realm[1].system = Some("linux".to_owned());
    assert_eq!(
        why_not(&chosen(&realm, &strict())),
        unsaid,
        "where this machine can't say its system, none is judged"
    );
}

// Only a strict session is held to what each machine says of its
// system, and one goes within one system as it did.
#[test]
fn a_fenced_session_is_eased_to_a_mac_and_a_strict_one_within_its_system() {
    let mut realm = with_a_mac();
    assert_eq!(
        carries(&chosen(&realm, &cell("s2"))),
        Some(("s2", "tern")),
        "a fenced session goes to the Mac that holds its fence"
    );
    realm.remove(1);
    assert_eq!(
        carries(&chosen(&realm, &strict())),
        Some(("s1", "osprey")),
        "a strict session goes to the Linux machine beside"
    );
}
