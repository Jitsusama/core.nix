//! What a train that yielded to another's run keeps of it: for the
//! `ready` of each rider, and for the cut that follows.

use super::asks::second_aboard;
use super::*;
use crate::earlier::critical::Aboard;
use crate::train::Merging;
use crate::train::going::riding_with;
use crate::train::manager::stand_ins::{StandIns, nothing};

/// A rider nothing holds, asked of again.
pub(super) static CLEAR: fn(&Merging) -> Aboard = |_| Ok(None);

/// A cut that owes no rider an ask: it cuts each one its turn takes.
pub(super) fn unasked(takes: &[Merging]) -> Vec<Merging> {
    takes.to_vec()
}

// A change held by a run said elsewhere boards its own train and is
// told the ref, its age and how it lets go, once. Told to push
// nothing, all it can do while its train waits is ask `ready` again,
// and each later ask said only that it waits on the train: the one
// line that ends its wait stayed in the train's log. So the train
// keeps which run it yields to, and a rider asked of again is told
// it, until the train cuts.
#[test]
fn a_rider_asked_of_again_is_told_the_run_its_train_waits_on_until_the_train_cuts() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-yielded-told");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    // A rider's `ready` reads the clock itself, so the ref is dated
    // by it, and its minutes are held by the case below.
    let began = crate::state::now() - 150;
    let other = format!("{RUNS}{began}-0000beef");
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let (now, pause) = (|| began + 150, |_: Duration| ());
    let mut unsaid = Unsaid::by(&now, &pause, &CLEAR);
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    let stand_ins = StandIns::new("elsewhere-yielded-told", "plain");
    let ask = || {
        stand_ins
            .with(nothing, |manager| riding_with(&state, &head, manager))
            .unwrap_or_default()
    };
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    let said = ask();
    let wanted = [
        "push nothing to this branch",
        "Its train cuts nothing yet",
        other.as_str(),
        "says a merge train in another checkout runs",
        "more minutes",
        "takes it away",
    ];
    assert!(
        matches!(yielded, Ok(None)) && wanted.iter().all(|words| said.contains(words)),
        "a rider asked of again while its train yields wasn't told which ref the train \
         waits on, its age and how it lets go: {yielded:?}, {said:?}"
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    let said = ask();
    assert!(
        matches!(cut, Ok(Some(_))) && said.contains("push nothing") && !said.contains(RUNS),
        "once its train cut, a rider asked of again was still told of a run the train \
         waits on, or the train didn't cut: {cut:?}, {said:?}"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// What is kept names the ref alone, so its age and the minutes its
// name still says a run are read as the rider asks. A train that was
// killed while it yielded leaves the file: it tells of a run only
// while that name would hold a train, and of none once the train
// cuts. And only a name a train gives is read from it.
#[test]
fn what_a_train_yields_to_is_told_only_while_its_name_says_a_run_and_until_the_cut() {
    let (remote, state, main) = cloned("elsewhere-yielded-age");
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    assert_eq!(
        waits_on(&state, NOW),
        None,
        "a train that yielded to no run told its riders of one"
    );
    let put = say(&state, &git, &main, NOW);
    let told = waits_on(&state, NOW).unwrap_or_default();
    let wanted = [
        other.as_str(),
        "put up 2 minutes ago",
        "for at most 178 more minutes",
        "takes it away",
    ];
    assert!(
        matches!(put, Ok(Said::Yields(_)))
            && yields_file(&state).exists()
            && wanted.iter().all(|words| told.contains(words)),
        "a train that yielded kept nothing of it, or its riders aren't told the ref, its \
         age and how it lets go: {put:?}, {told:?}"
    );
    assert_eq!(
        waits_on(&state, NOW - 120 + LONGEST_RUN),
        None,
        "a ref as old as a run lasts, which holds no train, was still told as a run"
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_on_main(&state, &git, &[], NOW, &mut unasked);
    let kept = yields_file(&state).exists();
    assert!(
        matches!(cut, Ok(OnMain::Cut(..))) && !kept && waits_on(&state, NOW).is_none(),
        "a train that cut still kept the run it had yielded to: {cut:?}"
    );
    fs::write(folder(&state).join("yields-to"), "refs/heads/main\n").unwrap();
    assert_eq!(
        waits_on(&state, NOW),
        None,
        "a name no train gives was told as a run the train waits on"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// Told to ask again once the ref was gone, a held change went
// through all of `ready` then, and a critical finding filed
// meanwhile held it. Boarded at its first ask, it waits hours of
// another train's run aboard, and the train read only its head and
// its draft before it landed it. So before the first cut after a
// yield the train asks of each rider again, and one held falls, told
// why, while the rest are cut: off the train it asks `ready` again.
// Each rider its turn knows is asked, one this cut leaves out too:
// it waited as long. Which riders are owed an ask is kept in the
// train's folder, so a train started again between the yield and
// the cut still asks. And each is asked once: a cut with no yield
// before it asks of nobody.
#[test]
fn a_train_that_yielded_asks_of_each_rider_again_before_its_next_cut_and_once() {
    let (remote, state, [first, _]) = cloned_with_riders("elsewhere-yielded-again");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let second = second_aboard(&remote, &state);
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    let finding = "1 finding a review round marked critical stands undecided";
    let asks = RefCell::new(Vec::new());
    let again = |rider: &Merging| {
        asks.borrow_mut().push(rider.head.clone());
        Ok((rider.head == first).then(|| finding.to_owned()))
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    // The turn knows both, and its run takes the second alone.
    let (mut turn, mut splitting) = (turn_of(&[&first, &second]), Splitting::default());
    turn.takes.remove(0);
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(yielded, Ok(None))
            && asks.borrow().is_empty()
            && [&first, &second].map(|head| rider_at(&state, head).is_some()) == [true; 2],
        "a train that yields asked of its riders, or lost one: {yielded:?}, {:?}",
        asks.borrow()
    );
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let mut started_again = Unsaid::by(&now, &pause, &again);
    let cut = cut_for_a_run(&state, &git, &turn, &mut started_again, &mut splitting);
    let merged = match &cut {
        Ok(Some((_, done))) => done.merged.clone(),
        _ => Vec::new(),
    };
    let why = fell(&state, &first).unwrap_or_default();
    assert!(
        asks.borrow().iter().eq([&first, &second])
            && merged.iter().eq([&second])
            && rider_at(&state, &first).is_none()
            && rider_at(&state, &second).is_some(),
        "at its first cut after a yield a train didn't ask of each rider its turn knew \
         again, kept one held that its cut left out, or let one fall that nothing held: \
         asked {:?}, cut {cut:?}",
        asks.borrow()
    );
    let record = fs::read_to_string(folder(&state).join("landed.jsonl")).unwrap_or_default();
    assert!(
        why.contains(finding)
            && why.contains("waited on a run said in another checkout")
            && record.contains("\"pulls\":[1]"),
        "a rider held as its train asked again didn't fall told why, its pull request \
         kept though its cut left it out: {why:?}, kept {record}"
    );
    let turn = turn_of(&[&second]);
    let cut = cut_for_a_run(&state, &git, &turn, &mut started_again, &mut splitting);
    assert!(
        matches!(cut, Ok(Some(_))) && asks.borrow().len() == 2,
        "a cut with no yield before it asked of its riders again, or cut nothing: \
         {cut:?}, asked {:?}",
        asks.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// Two files are how a rider's `ready` and a train started again
// hear of a yield, and either may fail to be written. The train
// that yielded says its riders aren't told, and still asks of each
// again before its cut: it knows itself which it owes an ask. And
// where which are owed can't be read, each rider aboard is: a cut
// asks again rather than take a rider a finding holds.
#[test]
fn a_yield_that_cant_be_kept_is_said_and_still_has_each_rider_asked_of_again() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-yielded-unkept");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let other = format!("{RUNS}{}-0000beef", NOW - 120);
    git_in(&remote, &["update-ref", &other, &main]).unwrap();
    // A folder that isn't empty stands where the file goes, so no
    // write takes its place, and it reads as no yield kept.
    for file in ["yields-to", "asks-owed"] {
        fs::create_dir_all(folder(&state).join(file).join("in-the-way")).unwrap();
    }
    let asks = RefCell::new(Vec::new());
    let again = |rider: &Merging| {
        asks.borrow_mut().push(rider.head.clone());
        Ok(None)
    };
    let (now, pause) = (|| NOW, |_: Duration| ());
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let put = say(&state, &git, &main, NOW);
    assert!(
        matches!(&put, Ok(Said::Yields(why)) if why.contains("its riders aren't told so"))
            && waits_on(&state, NOW).is_none(),
        "a yield that couldn't be kept for the riders didn't say so, or the case's \
         stand-in kept one: {put:?}"
    );
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    let mut unsaid = Unsaid::by(&now, &pause, &again);
    let yielded = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    git_in(&remote, &["update-ref", "-d", &other]).unwrap();
    let cut = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(yielded, Ok(None))
            && matches!(cut, Ok(Some(_)))
            && asks.borrow().iter().eq([&head]),
        "a train whose yield couldn't be kept cut its rider unasked, or didn't yield and \
         then cut: {yielded:?}, {cut:?}, asked {:?}",
        asks.borrow()
    );
    let next = cut_for_a_run(&state, &git, &turn, &mut unsaid, &mut splitting);
    assert!(
        matches!(next, Ok(Some(_))) && asks.borrow().iter().eq([&head, &head]),
        "a train that can't read which riders it owes an ask cut one unasked, or cut \
         nothing: {next:?}, asked {:?}",
        asks.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
