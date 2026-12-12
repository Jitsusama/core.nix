//! The tests of what a run that names more than one machine is told
//! where no machine takes it: every machine's reasons, since no
//! machine is two.

use super::*;

/// A node on tern, asked by the person, its runs kept in `home`,
/// that knows each of `others` as its room says it now.
fn tern_knowing(home: &Path, others: &[facts::Machine]) -> Shared<Memory> {
    let tern = tern_asked_by_the_person(home);
    for one in others {
        tern.store.put_machine(one).expect("its word is kept");
    }
    tern
}

// A run that names two machines asks for one that is both, which no
// machine is: no one machine's reasons are its answer, so it is told
// every machine's, as a run that names none is.
#[tokio::test]
async fn a_run_that_names_two_machines_is_told_every_machines_reasons() {
    let home = tempfile::tempdir().expect("a temporary folder");
    let others = ["osprey", "wren"].map(saying_two_of_eight);
    let tern = tern_knowing(home.path(), &others);
    let mut run = run_of("osprey", "true");
    run.work.needs.push(Need::Machine("wren".to_owned()));
    assert_eq!(
        refused_by(&tern, run).await,
        "nowhere: tern isn't osprey, isn't wren; osprey isn't wren; wren isn't osprey",
        "a run naming osprey and wren is told why each machine of the realm isn't both"
    );
}
