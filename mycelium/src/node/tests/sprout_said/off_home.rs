//! A sprout nothing names a machine for, asked on one of the person's
//! own machines outside the cloud: it is judged as one needing the
//! cloud, whoever asks and whether or not what the machine declares
//! is known, says so in the log once it starts, and where no cloud
//! machine takes it ends its refusal on the way to begin it on that
//! machine, its own words giving way where the whole would run long.
//! One that names the machine or a need, and any on a machine that
//! costs money, stands as asked. Each is judged on osprey from a
//! checkout that fetches from nowhere, which osprey alone has; the
//! refusal is skiff's own, at its socket.

use super::*;
use crate::declared::{Declared, NotKnown};

/// What a sprout by `by` is judged as on osprey, where what osprey
/// declares is `known`: asked from a checkout under its home by a
/// process that sees the whole disk, naming no machine and no need
/// but what `says` lays on it.
fn judged_as(
    by: By,
    known: &Result<Option<Declared>, NotKnown>,
    says: impl FnOnce(&mut Sprout),
) -> sprout::Sprouted {
    let (_place, home) = a_home();
    let (rows, procs) = (home.join("src/rows"), home.join("proc"));
    fs::create_dir_all(rows.join(".git")).expect("a checkout");
    let connected = Some(an_asker_in(&procs, &rows));
    let mut asked = sprout_here(Some(&rows));
    says(&mut asked);
    let processes = Processes::Folder(procs);
    let known = (known, &Guarded::of(&[]));
    sprouted::sprouted_known(&asked, by, connected, &processes, &home, "osprey", known)
        .expect("it is judged one that starts")
        .0
}

// A sprout that says where it may go is left to that word, and a
// machine that costs money is no machine of the person's own to keep
// work off: naming osprey begins it there, a need places it by that
// need alone, and on an osprey that costs money one saying neither
// is kept there for its folder's sake, as it was.
#[test]
fn a_sprout_that_says_where_it_goes_or_is_asked_on_a_machine_that_costs_money_stands_as_asked() {
    let on_osprey = [Need::Machine("osprey".to_owned())];
    let declares_nothing = Ok(None);
    let named = judged_as(By::Person, &declares_nothing, |asked| {
        asked.on = Some("osprey".to_owned());
    });
    assert_eq!(
        named.start.work.needs, on_osprey,
        "one naming osprey begins on osprey and needs nothing more"
    );
    let linux = || vec![Need::System("linux".to_owned())];
    let needing = judged_as(By::Person, &declares_nothing, |asked| asked.needs = linux());
    assert_eq!(
        needing.start.work.needs,
        linux(),
        "one saying a need is placed by that need alone"
    );
    let costs_money = Ok(Some(Declared {
        costs_money: true,
        ..Declared::default()
    }));
    let kept = judged_as(By::Person, &costs_money, |_| ());
    assert_eq!(
        kept.start.work.needs, on_osprey,
        "on a machine that costs money one saying neither is kept where its folder is"
    );
}
