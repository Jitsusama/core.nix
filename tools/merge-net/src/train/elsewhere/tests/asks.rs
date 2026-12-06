//! The asks a train owes the riders aboard as it yields: which rider
//! is asked, by what, and what the train keeps of it.

use std::process::ExitCode;

use serde_json::json;

use super::*;
use crate::earlier::critical::tests::{finding, keep, rounds_of, state as rounds_in};
use crate::train::owed::held_aboard;
use crate::train::{Cut, Merging};

/// A second change the checkout of the train under `state` holds,
/// aboard it.
pub(super) fn second_aboard(remote: &Path, state: &Path) -> String {
    let main = git_in(remote, &["rev-parse", "main"]).unwrap();
    let second = change(remote, &main, "second", "the second's\n");
    git_in(remote, &["branch", "second", &second]).unwrap();
    let checkout = checkout_in(state);
    git_in(&checkout, &["fetch", "--quiet", "origin", "second"]).unwrap();
    aboard(state, &second);
    second
}

/// Put up on `remote` the ref of a run another train began two
/// minutes before `NOW`: its name.
pub(super) fn another_runs(remote: &Path) -> String {
    let main = git_in(remote, &["rev-parse", "main"]).unwrap();
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(remote, &["update-ref", &other, &main]).unwrap();
    other
}

/// Where the train under `state` keeps the heads it owes an ask.
pub(super) fn owed_file(state: &Path) -> PathBuf {
    folder(state).join("asks-owed")
}

/// The heads the train under `state` keeps as owed an ask.
pub(super) fn owed_kept(state: &Path) -> Vec<String> {
    let kept = fs::read_to_string(owed_file(state)).unwrap_or_default();
    kept.lines().map(str::to_owned).collect()
}

/// The riders the candidate `cut` gave merged.
pub(super) fn merged_by(cut: &Result<Option<(String, Cut)>, String>) -> Vec<String> {
    match cut {
        Ok(Some((_, done))) => done.merged.clone(),
        _ => Vec::new(),
    }
}

// The train's unit runs in its state folder, which is no checkout.
// The ask it made of a rider went to git there, for the remote and
// the head, and then to GitHub: git answered that it stood in no
// repository, which read as a pull request that couldn't be learnt,
// and at the first cut after a yield every rider aboard fell with a
// record that bars its head. A turn already holds each rider's pull
// request, and this machine's rounds are kept by it, so the ask
// reads them and asks nobody.
#[test]
fn a_rider_asked_of_again_is_judged_by_the_pull_request_its_turn_holds() {
    let (remote, state, [first, _]) = cloned_with_riders("elsewhere-asks-rounds");
    let second = second_aboard(&remote, &state);
    let other = another_runs(&remote);
    // A critical finding nobody decided stands for the second's pull
    // request, and none for the first's.
    let kept = rounds_in("asks-rounds");
    let round = json!([{"id": "council-1", "witness": "0".repeat(40)}]);
    keep(&kept, "runs", "pr-2", &rounds_of("2", &round));
    let found = json!({"findings": [finding(1, "critical")], "issued": 1});
    keep(&kept, "findings", "pr-2", &found);
    let rounds = kept.join("runs");
    let again = |rider: &Merging| held_aboard("owner/name", &rounds, rider);
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let (mut turn, mut splitting) = (turn_of(&[&first, &second]), Splitting::default());
    for rider in [&mut turn.known[1], &mut turn.takes[1]] {
        rider.number = 2;
    }
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(yielded, Ok(None))
            && merged_by(&cut).iter().eq([&first])
            && fell(&state, &first).is_none(),
        "a rider nothing holds wasn't cut once its train asked of it again: {cut:?}, \
         fell as {:?}",
        fell(&state, &first)
    );
    let why = fell(&state, &second).unwrap_or_default();
    assert!(
        why.contains("1 finding a review round marked critical stands undecided")
            && why.contains("F1 of council-1 on owner/name#2"),
        "a rider a critical finding of its pull request holds didn't fall for it: {why:?}"
    );
    for folder in [&remote, &state, &kept] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// GitHub can't always say which pull request a rider is, and a turn
// knows nothing of such a rider: it waits aboard for an answer and
// is in no cut (`pulls::aboard`). Asked of again by an ask that went
// to GitHub itself, it fell for an outage, barred at its head. So
// only a rider the turn knows is asked, and one it doesn't stays
// owed its ask until a turn does, by a train started again too.
#[test]
fn a_rider_its_turn_doesnt_know_stays_aboard_owed_its_ask_until_a_turn_knows_it() {
    let (remote, state, [first, unknown]) = cloned_with_riders("elsewhere-asks-unknown");
    let second = second_aboard(&remote, &state);
    let other = another_runs(&remote);
    let asks = RefCell::new(Vec::new());
    let again = |rider: &Merging| {
        asks.borrow_mut().push(rider.head.clone());
        Ok((rider.head == second).then(|| "a finding stands".to_owned()))
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let mut splitting = Splitting::default();
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    // GitHub answers for the first alone.
    let turn = turn_of(&[&first]);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    let mut waiting = [&second, &unknown];
    waiting.sort();
    let aboard_unfallen =
        |head: &String| rider_at(&state, head).is_some() && fell(&state, head).is_none();
    assert!(
        matches!(yielded, Ok(None))
            && merged_by(&cut).iter().eq([&first])
            && asks.borrow().iter().eq([&first])
            && waiting.iter().all(|head| aboard_unfallen(head))
            && owed_kept(&state).iter().eq(waiting),
        "a rider its turn knew nothing of was asked of or fell, or is no longer owed its \
         ask: asked {:?}, cut {cut:?}, owed {:?}",
        asks.borrow(),
        owed_kept(&state)
    );
    // GitHub answers for the second too.
    let turn = turn_of(&[&first, &second]);
    let mut started_again = Unsaid::by(&now, &pause, &again);
    let cut = cut_for_a_run(&state, &git, &turn, &mut started_again, &mut splitting);
    assert!(
        asks.borrow().iter().eq([&first, &second])
            && merged_by(&cut).iter().eq([&first])
            && fell(&state, &second).is_some_and(|why| why.contains("a finding stands"))
            && owed_kept(&state).iter().eq([&unknown]),
        "a rider owed its ask wasn't asked once a turn knew it, or one asked already \
         was asked twice: asked {:?}, cut {cut:?}, owed {:?}",
        asks.borrow(),
        owed_kept(&state)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A train that knew only that it had yielded asked of every rider
// aboard at its next cut, one that boarded after the other's run was
// over too, and one held was told its train had waited with it
// aboard. Only those aboard as the train yields are owed an ask, and
// one that left since is owed nothing.
#[test]
fn a_rider_that_boards_after_its_train_yielded_is_asked_nothing() {
    let (remote, state, [first, left]) = cloned_with_riders("elsewhere-asks-later");
    let other = another_runs(&remote);
    let asks = RefCell::new(Vec::new());
    let again = |rider: &Merging| {
        asks.borrow_mut().push(rider.head.clone());
        Ok(None)
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let mut splitting = Splitting::default();
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let turn = turn_of(&[&first]);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    let mut owed = [&first, &left];
    owed.sort();
    assert!(
        matches!(yielded, Ok(None)) && owed_kept(&state).iter().eq(owed),
        "a train that yielded didn't keep each rider aboard as owed an ask: {yielded:?}, \
         {:?}",
        owed_kept(&state)
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let riders = folder(&state).join("riders");
    fs::remove_file(riders.join(format!("{left}.json"))).unwrap();
    let second = second_aboard(&remote, &state);
    let turn = turn_of(&[&first, &second]);
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        merged_by(&cut).len() == 2 && asks.borrow().iter().eq([&first]),
        "a rider that boarded after its train yielded was asked of again, or the one \
         that waited wasn't: asked {:?}, cut {cut:?}",
        asks.borrow()
    );
    assert!(
        !owed_file(&state).exists(),
        "a train that asked each rider it owed, the other having left, still keeps one \
         as owed: {:?}",
        owed_kept(&state)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// What a train kept of a yield outlived it: a ride that ended with
// nobody aboard left the file, and the next change to board was
// told its train waited on a run it never yielded to. A ride that
// ends so forgets the yield, and that it owed anyone an ask. One
// that rides on, as a rider is aboard, forgets neither.
#[test]
fn a_ride_that_ends_with_nobody_aboard_forgets_what_its_train_yielded_to() {
    let (remote, state, riders) = cloned_with_riders("elsewhere-asks-ended");
    another_runs(&remote);
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let (turn, mut splitting) = (turn_of(&[&riders[0]]), Splitting::default());
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    let kept = [yields_file(&state), owed_file(&state)];
    assert!(
        matches!(yielded, Ok(None)) && kept.iter().all(|file| file.exists()),
        "the case's train kept nothing of its yield: {yielded:?}"
    );
    // The first ride ends with both aboard, so the train rides on, and
    // as the second begins each leaves, as one its asker takes off does.
    let (begun, stood) = (Cell::new(0), Cell::new(false));
    let ride = || {
        if begun.replace(begun.get() + 1) == 1 {
            stood.set(kept.iter().all(|file| file.exists()));
            for rider in &riders {
                let file = folder(&state).join("riders").join(format!("{rider}.json"));
                fs::remove_file(file).unwrap();
            }
        }
        Ok(ExitCode::SUCCESS)
    };
    let ridden = ride_out_by(&state, ride, &git, unpaced());
    assert!(
        ridden.is_ok() && begun.get() == 2 && stood.get(),
        "a ride that ended with riders aboard forgot what its train kept of a yield, or \
         the case's train didn't ride on: {ridden:?}, {} rides",
        begun.get()
    );
    assert!(
        !kept.iter().any(|file| file.exists()),
        "a ride that ended with nobody aboard left what its train had kept of a yield: \
         {:?}",
        kept.iter().filter(|file| file.exists()).collect::<Vec<_>>()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A listing that fails says nothing of the run the train yielded
// to, so its riders stay told of it. Once that has lasted as long
// as candidates may go untaken the riders the turn knows fall, told
// why, and the train waits on that run no more: one left aboard is
// told of it no longer.
#[test]
fn a_fall_for_a_remote_that_cant_be_read_forgets_the_run_the_train_yielded_to() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-asks-fall");
    let other = another_runs(&remote);
    let clock = Cell::new(NOW);
    let (now, pause) = (|| clock.get(), |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let unread = asking(&state, &asked, |arguments| arguments[0] == "ls-remote");
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let yielded = cut_for_a_run(&state, &takes, &turn, &mut unsaid, &mut splitting);
    let first = cut_for_a_run(&state, &unread, &turn, &mut unsaid, &mut splitting);
    let told = waits_on(&state, NOW).unwrap_or_default();
    assert!(
        matches!(yielded, Ok(None)) && matches!(first, Ok(None)) && told.contains(&other),
        "a listing that failed once ended what a rider is told of the run its train \
         yielded to: {yielded:?}, {first:?}, {told:?}"
    );
    clock.set(NOW + UNTAKEN_FOR);
    let last = cut_for_a_run(&state, &unread, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(last, Ok(None))
            && fell(&state, &head).is_some()
            && waits_on(&state, NOW).is_none()
            && !yields_file(&state).exists(),
        "riders that fell as their train couldn't read the remote left it telling of \
         the run it had yielded to: {last:?}, fell as {:?}, told {:?}",
        fell(&state, &head),
        waits_on(&state, NOW)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A train that can't write in its folder as it yields keeps neither
// file, and reads no rider as owed an ask. It knows itself which it
// owes, so it still asks of each before its cut.
#[test]
fn a_train_that_cant_keep_which_riders_it_owes_an_ask_still_asks_of_them_itself() {
    use std::os::unix::fs::PermissionsExt;
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-asks-unkept");
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    let (asks, asked) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let git = asking(&state, &asked, |_| false);
    let again = |rider: &Merging| {
        asks.borrow_mut().push(rider.head.clone());
        Ok(None)
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let other = another_runs(&remote);
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let train = folder(&state);
    fs::set_permissions(&train, fs::Permissions::from_mode(0o555)).unwrap();
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    fs::set_permissions(&train, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        matches!(yielded, Ok(None)) && !owed_file(&state).exists() && asks.borrow().is_empty(),
        "the case's train kept which riders it owes an ask in a folder it can't write \
         in, or didn't yield: {yielded:?}, {:?}",
        owed_kept(&state)
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        merged_by(&cut).iter().eq([&head]) && asks.borrow().iter().eq([&head]),
        "a train that couldn't keep which riders it owes an ask cut one unasked: asked \
         {:?}, cut {cut:?}",
        asks.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// What a train tells its riders of a yield went only as it cut, so
// one whose own ref the remote then refused kept telling them of a
// run whose ref was gone, for as long as it couldn't say its own. It
// goes once a listing answers with no run of another's, and each
// rider stays owed its ask, as no cut took it.
#[test]
fn a_rider_isnt_told_of_a_run_whose_ref_is_gone_though_its_train_cant_say_its_own() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-asks-gone");
    let other = another_runs(&remote);
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", DENIED);
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let yielded = cut_for_a_run(&state, &takes, &turn, &mut unsaid, &mut splitting);
    let told = waits_on(&state, NOW).unwrap_or_default();
    assert!(
        matches!(yielded, Ok(None)) && told.contains(&other),
        "the case's train told its riders nothing of the run it yields to: {yielded:?}, \
         {told:?}"
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let unsaid_yet = cut_for_a_run(&state, &refuses, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(unsaid_yet, Ok(None))
            && waits_on(&state, NOW).is_none()
            && owed_kept(&state).contains(&head),
        "a train that couldn't say its own run still told its riders of one whose ref \
         is gone, or forgot the ask it owes them: {unsaid_yet:?}, {:?}, owed {:?}",
        waits_on(&state, NOW),
        owed_kept(&state)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
