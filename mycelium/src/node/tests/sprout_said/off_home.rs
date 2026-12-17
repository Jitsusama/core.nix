//! A sprout that says where it may go, asked on one of the person's
//! own machines outside the cloud, and one that says nothing of it
//! on a machine with no cloud machine in its reach: each stands as
//! asked. The first is judged on osprey from a checkout that fetches
//! from nowhere, which osprey alone has; the second begins on skiff,
//! at its socket.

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

// A machine with no cloud machine in its reach has nowhere else to
// begin work nobody named a machine for. Skiff asks no provider, and
// holds the record of no machine or of tern alone, which declares no
// cost and which no link reaches now: either way its sprout that
// names no machine and no need begins on skiff, as its start's line
// says. No session of it is ever present, which its asker hears of
// skiff by name.
#[tokio::test]
async fn a_sprout_nothing_names_a_machine_for_begins_here_with_no_cloud_in_reach() {
    let mut tern = placement::tests::machine("tern", "linux", 60, &[]);
    tern.state = Readiness::Unreachable;
    for (beside, holding) in [
        (None, "skiff holds no machine's record"),
        (Some(tern), "skiff holds tern's record"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut skiff = forking_skiff(dir.path(), &[], By::Person);
        if let Some(one) = &beside {
            skiff.store.put_machine(one).expect("its record is kept");
        }
        let logged = logged_by(&mut skiff);
        let unnamed = Sprout {
            on: None,
            ..sprout_on_skiff(dir.path())
        };
        let (held, _started, answered) = never_present_of(&skiff, dir.path(), unnamed).await;
        let said = logged();
        let began = said.lines().next().unwrap_or_default();
        assert!(
            began.starts_with("sprout sprout-")
                && began.ends_with(&format!(" on skiff, held as {held}")),
            "{holding}: its start's line says it began on skiff: {said}"
        );
        let Answer::Err(why) = answered else {
            panic!("{holding}: it is refused nothing, and none of it was present: {answered:?}");
        };
        assert!(
            why.starts_with(&format!("it started on skiff as {held}, ")),
            "{holding}: its asker hears that it started on skiff: {why}"
        );
    }
}
