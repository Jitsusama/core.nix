//! What a reading whose verdict is one fewer says beside it: each
//! machine that could go alone, the emptiest first, and how many
//! from the front of those could go together.

use serde_json::{Value, json};

use super::{Kept, Machine, Reading, machine, now, pack, pressed, read};

/// What `machines` say of those that could go, and of how many.
fn said(machines: &[Machine]) -> (Value, Value) {
    let pack = pack(machines);
    (pack["emptiest_first"].clone(), pack["fewer"].clone())
}

/// Sixty cores are taken between three machines of ninety-six, so
/// any one of them could go and no two together.
#[test]
fn each_that_could_go_alone_is_named_the_emptiest_first() {
    let machines = [
        machine("osprey", 12, 0.125, 100, 3),
        machine("tern", 30, 0.5, 120, 5),
        machine("skiff", 0, 0.0, 40, 1),
    ];
    assert_eq!(
        said(&machines),
        (json!(["skiff", "osprey", "tern"]), json!(1)),
        "by the sessions each holds, and one alone: with two gone, sixty taken and \
         ninety-six kept free don't fit in the ninety-six left"
    );
    let line = serde_json::to_value(read(&machines, &[], now())).expect("a reading");
    let kept: Reading = serde_json::from_value(line.clone()).expect("a line kept with them");
    assert_eq!(
        serde_json::to_value(kept).expect("a reading"),
        line,
        "a line kept with them said reads back saying the same"
    );
}

/// Five machines hold twelve cores of work between them, so three
/// could go together; with far more memory in use, only two.
#[test]
fn as_many_go_together_as_the_rest_would_carry_with_the_overhead_kept() {
    let names = ["heron", "osprey", "skiff", "tern", "wren"];
    let five = |used: u64| {
        let one = |(holds, name): (usize, &&str)| {
            let holds = u32::try_from(holds).expect("a few sessions");
            machine(name, if holds == 0 { 12 } else { 0 }, 0.0, used, holds)
        };
        names.iter().enumerate().map(one).collect::<Vec<Machine>>()
    };
    assert_eq!(
        said(&five(40)),
        (json!(names), json!(3)),
        "twelve taken and ninety-six kept free fit in the two left, and not in one"
    );
    assert_eq!(
        said(&five(150)),
        (json!(names), json!(2)),
        "750 GiB in use fit in four fifths of the three left, and not of two"
    );
}

/// Tern alone has space, so it is never the one to go, and a machine
/// kept by its own word is passed over as the emptiest is chosen.
#[test]
fn one_the_rest_wouldnt_carry_without_and_one_kept_are_passed_over() {
    let machines = [
        pressed(machine("osprey", 0, 0.0, 40, 2)),
        pressed(machine("skiff", 0, 0.0, 40, 0)),
        machine("tern", 0, 0.0, 40, 5),
    ];
    assert_eq!(
        said(&machines),
        (json!(["skiff", "osprey"]), json!(2)),
        "with tern gone none left has space, so it isn't named, and both others may go"
    );
    let mut keeps = machines.clone();
    keeps[1].declared.as_mut().expect("declared").kept = Kept::Yes;
    assert_eq!(
        said(&keeps),
        (json!(["osprey"]), json!(1)),
        "skiff is kept, so osprey is the emptiest and the one that could go"
    );
    let stay = [
        pressed(machine("osprey", 20, 0.0, 40, 3)),
        machine("skiff", 0, 0.0, 40, 0),
        pressed(machine("tern", 20, 0.0, 40, 3)),
    ];
    let pack = pack(&stay);
    assert_eq!(
        (
            pack["verdict"].clone(),
            pack.get("emptiest_first"),
            pack.get("fewer")
        ),
        (json!("as_is"), None, None),
        "where the emptiest alone has space they stay as they are, and a reading \
         names none that could go, though the rest would carry either other"
    );
}
