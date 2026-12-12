//! The tests of a start that says nobody attends its session, as
//! this node places it.

use super::*;
use crate::guarded::Guarded;
use crate::offer::{Costs, Offer, Shape};
use crate::placement::tests::{machine, pressed};

/// `name` as it says itself now: reaching basin, heard with room,
/// with `free` GiB of its 64 available and its processors pressed
/// `cpu` percent.
fn heard_now(name: &str, free: u64, cpu: f64) -> facts::Machine {
    let mut one = machine(name, "linux", free, &["basin"]);
    let room = one.room.as_mut().expect("a room");
    room.said_at = jiff::Timestamp::now().to_string();
    pressed(one, cpu)
}

/// A start of pi for work needing `needs`, which says nobody attends
/// its session where `unattended`.
fn asking(needs: Vec<Need>, unattended: bool) -> Start {
    Start {
        work: work(needs),
        command: vec!["pi".to_owned()],
        unattended: unattended.into(),
        ..bare_start()
    }
}

/// Work that needs a machine reaching basin, which skiff doesn't.
fn reaching() -> Vec<Need> {
    vec![Need::Reach("basin".to_owned())]
}

// The need a start nobody attends is placed by is this node's own:
// the work asked of the machine chosen says nothing of it, since a
// node from before the need reads no work that names it. It holds
// on a build from before the need, which adds none. By hand: with
// the need said to cross, this fails.
#[test]
fn the_need_a_start_nobody_attends_is_placed_by_goes_to_no_machine_with_it() {
    let asked = asking(reaching(), true);
    let there = placed_as(&asked).into_owned().asked_there();
    assert_eq!(
        serde_json::to_value(&there.needs).expect("needs are JSON"),
        json!([{"reach": "basin"}]),
        "the work asked of the machine chosen names more than its start did"
    );
}

// What a machine not yet made would run is unknown, and the link to
// one made refuses the start where its node proves too old, so an
// offer is read as meeting the need and a machine is still made for
// such a start. It holds on a build from before the need. By hand:
// with an offer read as not having said it, this fails.
#[test]
fn an_offer_is_read_as_a_machine_whose_node_will_keep_the_word() {
    let offers = [Offer {
        provider: "lender".to_owned(),
        shape: "small".to_owned(),
        facts: Shape {
            system: Some("linux".to_owned()),
            arch: Some("x86_64".to_owned()),
            declared: heard_now("small", 60, 0.0).declared,
            ..Shape::default()
        },
        costs: Costs {
            hourly: "0.50".to_owned(),
            currency: "USD".to_owned(),
        },
        lasts: None,
    }];
    let asked = asking(reaching(), true);
    let made = placement::to_make(&placed_as(&asked), false, &offers, &[], &Guarded::of(&[]));
    assert_eq!(
        made.map(|offer| offer.shape.as_str())
            .map_err(|misses| placement::said(&misses)),
        Ok("small"),
        "the one offer reaching basin isn't taken for a start nobody attends"
    );
}
