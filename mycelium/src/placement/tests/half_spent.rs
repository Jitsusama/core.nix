//! A worker machine is one to fill only while it spends under half
//! its processors, the share from which the balance says a machine
//! takes no more, and keeps what the weights say it is to keep.

use super::{
    Decision, KEEPS_ONE, Kits, Loads, Machine, Weights, decide_at, first, needing, now, pressed,
    rented,
};

/// How work that needs nothing is decided among `machines`, none of
/// them carrying a start, as `weights` weigh it.
fn decided(machines: &[Machine], weights: &Weights) -> Decision {
    let work = needing(Vec::new());
    let unheard = (&[][..], &Kits::default());
    decide_at(
        &work,
        machines,
        &Loads::new(),
        unheard,
        now(),
        &mut first,
        weights,
    )
}

/// Each of `decision`'s machines by its name, with whether it could
/// take the work, its chance of it and whether it was filled.
fn judged(decision: &Decision) -> Vec<(&str, bool, f64, bool)> {
    (decision.judged.iter())
        .map(|one| (one.machine.as_str(), one.qualifies, one.chance, one.filled))
        .collect()
}

// What a machine keeps is held to what it is to keep from that figure
// on, so one that keeps it to the last hundredth is still one to fill.
#[test]
fn a_worker_machine_that_keeps_just_what_it_is_to_keep_is_filled() {
    let keeps = Weights {
        keeps: Some(1.5),
        ..KEEPS_ONE
    };
    let tern = pressed(rented("tern", 16), 25.0);
    let decision = decided(&[rented("wren", 48), tern], &keeps);
    assert_eq!(
        judged(&decision),
        [("wren", true, 0.0, false), ("tern", true, 1.0, true)],
        "tern keeps 1.5, its headroom of 1.25 with its disk counted as empty, which is \
         what it is to keep, so it is filled and wren, which keeps 2.25, is passed"
    );
}

// The balance says a machine takes no more from a half of its
// processors spent, so the fill holds to the same share: a machine
// past it draws no new session by being the tightest.
#[test]
fn a_worker_machine_that_spends_half_its_processors_is_none_to_fill() {
    let tern = pressed(rented("tern", 40), 63.0);
    let decision = decided(&[rented("wren", 48), tern.clone()], &KEEPS_ONE);
    assert_eq!(
        judged(&decision),
        [("wren", true, 1.0, false), ("tern", true, 0.0, false)],
        "tern keeps 1.495 and is the tighter, but spends past a half, so wren takes \
         the work; tern is refused nothing and filled no further"
    );
    let decision = decided(&[pressed(rented("wren", 48), 60.0), tern], &KEEPS_ONE);
    assert_eq!(
        judged(&decision),
        [("wren", true, 1.0, false), ("tern", true, 0.0, false)],
        "where each spends past a half none is filled, and the one with the most \
         headroom takes the work, as among machines that are none to fill"
    );
}
