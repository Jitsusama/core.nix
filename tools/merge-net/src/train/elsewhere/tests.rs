//! A run said on the remote, case by case, each against a stand-in
//! remote of its own: a repository on this disk the train's checkout
//! was cloned from.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::super::tests::{aboard, based, change, git_in, merging, root};
use super::super::{
    FETCH_WITHIN, Fell, Next, OnMain, Ride, STOPPED, Splitting, Turn, UNTAKEN_FOR, UNTAKEN_PAUSE,
    Unsaid, after_unsent, begin, begin_by, checkout_in, cut_for_a_run, cut_on_main, fall, fell,
    fell_folder, folder, next_turn, pulls, ride_out, rider_at, run_git_within, unsent,
    waits_unsaid, waits_while_held, way, way_by, within,
};
use super::*;

mod alone;
mod asks;
mod boards;
mod fall;
mod kept;
mod others;
mod out;
mod owing;
mod untaken;
mod waits;
mod yielded;

/// A stand-in remote holding main, the state folder of a train whose
/// checkout is a clone of it, and main's head.
fn cloned(name: &str) -> (PathBuf, PathBuf, String) {
    let remote = root(&format!("{name}-remote"));
    let main = based(&remote);
    let state = root(name);
    fs::create_dir_all(folder(&state)).unwrap();
    let (from, to) = (remote.display().to_string(), checkout_in(&state));
    git_in(
        &remote,
        &["clone", "--quiet", &from, &to.display().to_string()],
    )
    .unwrap();
    (remote, state, main)
}

/// The runs' refs up on `remote`, each with the commit it names.
fn refs_up(remote: &Path) -> Vec<(String, String)> {
    let listed = git_in(
        remote,
        &["for-each-ref", "--format=%(refname) %(objectname)", RUNS],
    );
    let pair = |line: &str| {
        line.split_once(' ')
            .map(|(name, at)| (name.to_owned(), at.to_owned()))
    };
    listed.unwrap().lines().filter_map(pair).collect()
}

/// The names of `refs_up`.
fn names_up(remote: &Path) -> Vec<String> {
    refs_up(remote).into_iter().map(|(name, _)| name).collect()
}

/// The names kept for the train under `state`.
fn names_kept(state: &Path) -> Vec<String> {
    kept(state).unwrap()
}

/// Git in the checkout of the train under `state`, each ask kept in
/// `asked`, and each ask `fails` picks stopped at its bound unasked.
fn asking<'a>(
    state: &Path,
    asked: &'a RefCell<Vec<String>>,
    fails: impl Fn(&[&str]) -> bool + 'a,
) -> impl Fn(&[&str]) -> Result<String, String> + 'a {
    asking_as(state, asked, fails, STOPPED)
}

/// What a remote says that takes no push from this train.
const DENIED: &str = "remote: Permission to write there denied";

/// As `asking`, each ask `fails` picks failing as `why` says, in the
/// shape the train's own git fails in: the whole command it asked,
/// then the words.
fn asking_as<'a>(
    state: &Path,
    asked: &'a RefCell<Vec<String>>,
    fails: impl Fn(&[&str]) -> bool + 'a,
    why: &'a str,
) -> impl Fn(&[&str]) -> Result<String, String> + 'a {
    let checkout = checkout_in(state);
    move |arguments: &[&str]| {
        asked.borrow_mut().push(arguments.join(" "));
        if fails(arguments) {
            return Err(format!("git {}: {why}", arguments.join(" ")));
        }
        git_in(&checkout, arguments)
    }
}

/// Whether `arguments` push the removal of a ref `remote` lacks,
/// which a remote may refuse, as git's own only warns.
fn lacked(remote: &Path, arguments: &[&str]) -> bool {
    let takes = arguments.iter().filter_map(|word| word.strip_prefix(':'));
    let up = names_up(remote);
    takes
        .into_iter()
        .any(|name| !up.iter().any(|held| held == name))
}

/// As `cloned`, with two riders aboard its train: one whose change
/// its checkout holds, and one no turn knows of.
fn cloned_with_riders(name: &str) -> (PathBuf, PathBuf, [String; 2]) {
    let (remote, state, main) = cloned(name);
    let head = change(&remote, &main, "rider", "the rider's\n");
    git_in(&remote, &["branch", "rider", &head]).unwrap();
    git_in(
        &checkout_in(&state),
        &["fetch", "--quiet", "origin", "rider"],
    )
    .unwrap();
    let riders = [head, "f".repeat(40)];
    for rider in &riders {
        aboard(&state, rider);
    }
    (remote, state, riders)
}

/// A turn that knows and takes the riders at `heads`.
fn turn_of(heads: &[&str]) -> Turn {
    let known: Vec<_> = heads.iter().map(|head| merging(head, 1)).collect();
    let (takes, ahead) = (known.clone(), None);
    Turn {
        known,
        takes,
        ahead,
    }
}

/// Whether `arguments` reach the remote to write or list its refs.
fn reaches(arguments: &[&str]) -> bool {
    matches!(arguments[0], "push" | "ls-remote")
}

// The train's run and right of way are marks in its own state
// folder, so a `ready` asked in another checkout finds no train and
// merges alone beside a run it never heard of. The run is said on
// the remote instead, and said before the candidate is cut: a ref
// that went up after would leave the cut's minutes open. A train
// that can't say so cuts nothing, as a run no other checkout hears
// of is the run this was written against.
#[test]
fn a_runs_ref_is_up_on_the_remote_before_its_candidate_is_cut() {
    let (remote, state, main) = cloned("elsewhere-before-the-cut");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let cut = cut_on_main(&state, &git, &[], NOW, &mut yielded::unasked);
    let up = refs_up(&remote);
    assert!(
        matches!(&cut, Ok(OnMain::Cut(base, _)) if base == &main)
            && matches!(&up[..], [(name, at)] if began(name).is_some() && at == &main),
        "a candidate was cut on main with no ref of its run up on the remote, naming the \
         main it was cut from: {cut:?}, {up:?}"
    );
    let said = asked.borrow().clone();
    let at = |word: &str| said.iter().position(|ask| ask.starts_with(word));
    let pushed = at("push")
        .map(|pushed| said[pushed].clone())
        .unwrap_or_default();
    assert!(
        at("push") < at("checkout")
            && pushed == format!("push --quiet --atomic origin {main}:{}", up[0].0)
            && names_kept(&state) == names_up(&remote),
        "the run's ref wasn't put up before the cut, in a push that forces nothing and \
         names that ref alone, and kept to take back: {said:?}, {:?}",
        names_kept(&state)
    );
    assert!(
        within(&["push", "origin"]) == FETCH_WITHIN && within(&["ls-remote"]) == FETCH_WITHIN,
        "a push or a listing of the remote's refs isn't bound as a fetch is"
    );
    // A remote that takes no push and lists nothing: nothing is cut.
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, reaches);
    let cut = cut_on_main(&state, &git, &[], NOW, &mut yielded::unasked);
    let said = asked.borrow().clone();
    assert!(
        matches!(cut, Ok(OnMain::Unsaid(_))) && !said.iter().any(|ask| ask.starts_with("checkout")),
        "a train that couldn't put its run's ref up cut a candidate all the same: {cut:?}, \
         {said:?}"
    );
    for folder in [remote, state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The ref follows the right of way out of a run. Where changes merge
// alone again it is taken back, or it would hold them for hours
// after the train stopped. After a miss, and while riders are still
// aboard, the train runs again at once: its ref stays up, and the
// next run's replaces it in one push, so no gap opens between the
// two for a change elsewhere to merge in.
#[test]
fn a_runs_ref_follows_the_right_of_way_out_of_its_run() {
    let (remote, state, main) = cloned("elsewhere-ways-out");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let mut before = Vec::new();
    let ways = [
        (Ended::Moved, true),
        (Ended::Landed { left: true }, true),
        (Ended::Otherwise, false),
        (Ended::Landed { left: false }, false),
    ];
    for (now, (ended, stays)) in (100..).zip(ways) {
        let put = put_up(&state, &git, &main, now);
        let up = names_up(&remote);
        assert!(
            began(up.first().map_or("", String::as_str)) == Some(now)
                && put.as_ref() == Ok(&up[0])
                && up.len() == 1,
            "the run begun at {now} didn't put up its ref, alone among the runs' refs, the \
             one before it taken away: {put:?}, {up:?}, before it {before:?}"
        );
        let pushes: Vec<String> = asked.borrow_mut().drain(..).collect();
        let one = before.iter().fold(
            format!("push --quiet --atomic origin {main}:{}", up[0]),
            |push, old| format!("{push} :{old}"),
        );
        assert_eq!(
            pushes,
            [one],
            "the ref before wasn't taken away in the one push that put the next up, which \
             leaves a gap between two runs, or more was asked of the remote than that push"
        );
        way_by(&state, &ended, &git);
        before = names_up(&remote);
        assert!(
            before.len() == usize::from(stays) && names_kept(&state) == before,
            "after a run that ended as {ended:?} its ref on the remote {}: {before:?}, kept \
             {:?}",
            if stays { "was taken back" } else { "stayed up" },
            names_kept(&state)
        );
        let asks: Vec<String> = asked.borrow_mut().drain(..).collect();
        let taken = (!stays).then(|| format!("push --quiet --atomic origin :{}", up[0]));
        let taken: Vec<String> = taken.into_iter().collect();
        assert_eq!(
            asks, taken,
            "a way out of a run as {ended:?} asked more of the remote than the one push that \
             takes its ref back, or asked where the ref stays"
        );
    }
    for folder in [remote, state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A train that was killed takes nothing back. Its ref would stand
// on the remote, holding every checkout's lone merges, until its age
// let it go, so the name is kept in the state folder before the
// push and the next ride there takes it back. A ride handed over
// from one still holds what that one held.
#[test]
fn a_killed_trains_ref_is_taken_back_by_the_next_ride_there() {
    let (remote, state, main) = cloned("elsewhere-killed");
    let (asked, kept_as_pushed) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let git = asking(&state, &asked, |arguments| {
        if arguments[0] == "push" {
            *kept_as_pushed.borrow_mut() = names_kept(&state);
        }
        false
    });
    let put = put_up(&state, &git, &main, 100);
    assert!(
        put.is_ok() && put.as_ref().ok() == kept_as_pushed.borrow().first(),
        "the name of a run's ref wasn't kept by the time it was pushed, so a train killed \
         between the two leaves a ref nothing takes back: {put:?}, kept then {:?}",
        kept_as_pushed.borrow()
    );
    begin_by(&state, true, &git);
    assert!(
        names_up(&remote).len() == 1 && names_kept(&state) == names_up(&remote),
        "a ride handed over from another took back the ref that one put up: {:?}",
        names_up(&remote)
    );
    begin_by(&state, false, &git);
    assert!(
        names_up(&remote).is_empty() && names_kept(&state).is_empty(),
        "a ride begun afresh left a killed train's ref up, or kept its name: {:?}, {:?}",
        names_up(&remote),
        names_kept(&state)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A kept name whose ref is already gone, as after the command a
// held change is told. Git's own remote takes its removal with a
// warning; one that refuses it refuses the whole push, and the
// train would then put no ref up again, and cut nothing, for good.
// So what is up is read once a push is refused, and a name gone is
// forgotten. With nothing left to take away git is asked for no
// push at all: one that names no ref pushes the branch checked out.
#[test]
fn a_kept_name_already_gone_refuses_no_push_and_asks_for_none_that_names_nothing() {
    for refuses in [false, true] {
        let (remote, state, main) = cloned(&format!("elsewhere-gone-{refuses}"));
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |arguments| {
            refuses && lacked(&remote, arguments)
        });
        let first = put_up(&state, &git, &main, 100).unwrap();
        let second = put_up(&state, &git, &main, 200).unwrap();
        assert_eq!(
            names_up(&remote),
            [second.as_str()],
            "the case's premise: the first run's ref is gone and the second's is up"
        );
        fs::write(
            folder(&state).join("runs-up"),
            format!("{first}\n{second}\n"),
        )
        .unwrap();
        let third = put_up(&state, &git, &main, 300);
        assert!(
            third.is_ok()
                && names_up(&remote) == names_kept(&state)
                && names_kept(&state).len() == 1,
            "with a remote that {} the removal of a ref it lacks, a kept name already gone \
             kept the next run's ref from going up alone: {third:?}, up {:?}, kept {:?}",
            if refuses { "refuses" } else { "takes" },
            names_up(&remote),
            names_kept(&state)
        );
        git_in(&remote, &["update-ref", "-d", &third.unwrap_or_default()]).unwrap();
        asked.borrow_mut().clear();
        let said = sweep(&state, &git);
        let asks = asked.borrow();
        let pushes: Vec<&String> = asks.iter().filter(|ask| ask.starts_with("push")).collect();
        assert!(
            said.is_none()
                && names_kept(&state).is_empty()
                && pushes.len() == 1
                && pushes[0].contains(RUNS),
            "a name already gone wasn't forgotten quietly, or git was asked for a push that \
             names no ref: {said:?}, kept {:?}, {pushes:?}",
            names_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A push stopped at its bound may have been taken all the same, and
// a remote that can't be reached takes nothing back. The first is
// read as what is up says, so a ref that went up is kept and counts.
// The second is said in the train's log with the ref and the one
// command that takes it away, and the name stays kept for the next
// ride.
#[test]
fn a_push_with_no_answer_is_read_from_what_is_up_and_a_ref_left_up_is_said() {
    let (remote, state, main) = cloned("elsewhere-unanswered");
    let asked = RefCell::new(Vec::new());
    let checkout = checkout_in(&state);
    // The push is taken, and its answer never comes.
    let unanswered = |arguments: &[&str]| {
        let answer = git_in(&checkout, arguments);
        if arguments[0] == "push" {
            return Err("git push: gave no answer in time and was stopped".to_owned());
        }
        answer
    };
    let put = put_up(&state, &unanswered, &main, 100);
    assert!(
        put.is_ok()
            && put.as_ref().ok() == names_up(&remote).first()
            && names_kept(&state) == names_up(&remote),
        "a ref that went up in a push whose answer never came wasn't read as up, or wasn't \
         kept: {put:?}, up {:?}, kept {:?}",
        names_up(&remote),
        names_kept(&state)
    );
    let name = put.unwrap_or_default();
    let unreached = asking(&state, &asked, reaches);
    let again = put_up(&state, &unreached, &main, 200);
    assert!(
        again.is_err() && names_up(&remote) == [name.clone()] && names_kept(&state).contains(&name),
        "a remote that couldn't be reached was read as taking the next run's ref, or the \
         name before it was let go: {again:?}, up {:?}, kept {:?}",
        names_up(&remote),
        names_kept(&state)
    );
    let said = follow(&state, &Ended::Otherwise, &unreached).unwrap_or_default();
    assert!(
        said.contains(&name)
            && said.contains(&format!("`git push origin :{name}`"))
            && said.contains("gave no answer in time")
            && names_kept(&state).contains(&name),
        "a ref the train couldn't take back wasn't said with the command that takes it \
         away, or its name wasn't kept for the next ride: {said:?}, kept {:?}",
        names_kept(&state)
    );
    for folder in [remote, state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A name is read from a file anyone may have written and from a
// remote's listing, and is given to git as a ref to take away. One
// naming a branch there would take the branch away. So only a name
// a train gives is read as a run's: when it began in digits, a
// dash, eight hex digits, under the runs' folder.
#[test]
fn only_a_name_a_train_gives_is_read_as_a_runs_ref() {
    for (name, read) in [
        (
            "refs/merge-net/runs/1700000000-0a1b2c3d",
            Some(1_700_000_000),
        ),
        ("refs/merge-net/runs/0-00000000", Some(0)),
        ("refs/merge-net/runs/1700000000", None),
        ("refs/merge-net/runs/1700000000-0a1b2c3", None),
        ("refs/merge-net/runs/1700000000-0a1b2c3d4", None),
        ("refs/merge-net/runs/1700000000-0A1B2C3D", None),
        ("refs/merge-net/runs/+1700000000-0a1b2c3d", None),
        ("refs/merge-net/runs/-0a1b2c3d", None),
        ("refs/merge-net/runs/99999999999999999999999-0a1b2c3d", None),
        ("refs/merge-net/runs/17/00-0a1b2c3d", None),
        ("refs/heads/1700000000-0a1b2c3d", None),
        (" refs/merge-net/runs/1700000000-0a1b2c3d", None),
        ("", None),
    ] {
        assert_eq!(
            began(name),
            read,
            "{name:?} was read as a run's ref begun otherwise"
        );
    }
    let (remote, state, main) = cloned("elsewhere-names");
    git_in(&remote, &["branch", "other", &main]).unwrap();
    let lines = "refs/heads/other\nrefs/merge-net/runs/5-0000000g\n+refs/heads/main\n";
    fs::write(folder(&state).join("runs-up"), lines).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let said = follow(&state, &Ended::Otherwise, &git);
    let branches = git_in(&remote, &["branch", "--list", "other"]).unwrap_or_default();
    assert!(
        said.is_none() && branches.contains("other") && asked.borrow().is_empty(),
        "a line among the kept names that no train gives was given to git: {said:?}, {:?}, \
         the remote's branch {branches:?}",
        asked.borrow()
    );
    for folder in [remote, state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

/// When the cases of a train that can't say it runs begin.
const NOW: u64 = 1_700_000_000;

// A remote that refuses the ref for good, as one where the train's
// git has no leave to write, or one that holds a ref the new name
// can't stand under, had the train try each minute without end. Its
// riders stayed aboard, each told at boarding to push nothing until
// it lands, with no word but the train's log, and a right of way it
// held stayed held. The train's other waits are bounded: candidates
// no builder takes, and a GitHub that can't be asked. So this one
// is: after as long, the riders the turn could cut fall with the
// reason, which tells each asker, and the right of way is given
// back. A rider the turn knew nothing of stays, as after a candidate
// nobody took. Until then the train pauses between tries, or it
// would ask the remote as fast as it refuses.
#[test]
fn a_train_that_cant_say_it_runs_pauses_and_lets_its_riders_fall_once_that_lasts() {
    let (remote, state, [head, unknown]) = cloned_with_riders("elsewhere-unsaid");
    way(&state, &Ended::Moved);
    let way_held = || right_of_way::holds(&state, crate::state::now()).is_some();
    let (clock, asked) = (Cell::new(NOW), RefCell::default());
    let pauses = RefCell::new(Vec::<Duration>::new());
    let (now, pause) = (|| clock.get(), |long| pauses.borrow_mut().push(long));
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let refuses = asking(&state, &asked, |arguments| arguments[0] == "push");
    let aboard_now = || [&head, &unknown].map(|rider| rider_at(&state, rider).is_some());
    for (after, paused) in [(0, 1), (UNTAKEN_FOR - 1, 2)] {
        clock.set(NOW + after);
        let cut = cut_for_a_run(
            &state,
            &refuses,
            &turn_of(&[&head]),
            &mut unsaid,
            &mut Splitting::default(),
        );
        assert!(
            matches!(cut, Ok(None))
                && *pauses.borrow() == vec![UNTAKEN_PAUSE; paused]
                && aboard_now() == [true, true]
                && way_held(),
            "a train that couldn't say it runs, {after} s after the first time, didn't pause \
             once and try again with its riders aboard and its right of way held: {cut:?}, \
             pauses {:?}, aboard {:?}",
            pauses.borrow(),
            aboard_now()
        );
    }
    clock.set(NOW + UNTAKEN_FOR);
    let cut = cut_for_a_run(
        &state,
        &refuses,
        &turn_of(&[&head]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    let why = fell(&state, &head).unwrap_or_default();
    assert!(
        matches!(cut, Ok(None))
            && why.contains("30 minutes")
            && why.contains("gave no answer in time")
            && aboard_now() == [false, true]
            && !way_held(),
        "a train that couldn't say it runs for as long as its other waits last didn't let \
         the riders it could cut fall with the reason, the rest staying, and give back the \
         right of way: {cut:?}, fell as {why:?}, aboard {:?}, held {}",
        aboard_now(),
        way_held()
    );
    assert_eq!(
        pauses.borrow().len(),
        2,
        "a train paused after its riders fell"
    );
    // The wait is counted afresh after a fall.
    aboard(&state, &head);
    clock.set(NOW + UNTAKEN_FOR + 1);
    let again = cut_for_a_run(
        &state,
        &refuses,
        &turn_of(&[&head]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    assert!(
        matches!(again, Ok(None)) && pauses.borrow().len() == 3 && aboard_now() == [true, true],
        "a train whose riders fell didn't count its wait afresh for the next: {again:?}, \
         pauses {:?}, aboard {:?}",
        pauses.borrow(),
        aboard_now()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A cut that the train could say counts no wait: one refusal an
// hour is no half hour of them, so the wait is counted afresh after
// each cut. And a cut that merges no rider gives the train no run
// and no pause, as before the run was said on the remote.
#[test]
fn a_cut_the_train_could_say_gives_it_a_run_and_ends_its_wait() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-said");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let (clock, asked) = (Cell::new(NOW), RefCell::default());
    let pauses = RefCell::new(Vec::<Duration>::new());
    let (now, pause) = (
        || clock.get(),
        |long: Duration| pauses.borrow_mut().push(long),
    );
    let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
    let refuses = asking(&state, &asked, |arguments| arguments[0] == "push");
    let takes = asking(&state, &asked, |_| false);
    let first = cut_for_a_run(
        &state,
        &refuses,
        &turn_of(&[&head]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    clock.set(NOW + 1);
    let cut = cut_for_a_run(
        &state,
        &takes,
        &turn_of(&[&head]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    let merged = [head.clone()];
    assert!(
        matches!(first, Ok(None))
            && matches!(&cut, Ok(Some((base, done))) if base == &main && done.merged == merged)
            && pauses.borrow().len() == 1,
        "a train that could say it runs didn't cut its rider on main, or paused: {first:?}, \
         {cut:?}, pauses {:?}",
        pauses.borrow()
    );
    // The time in the name is what a reader holds the ref to its
    // age by, so it is the given clock's as the cut was asked.
    let whens: Vec<_> = names_up(&remote).iter().map(|name| began(name)).collect();
    assert_eq!(
        whens,
        [Some(NOW + 1)],
        "the ref of a run cut a second after {NOW} isn't named for when it was cut"
    );
    clock.set(NOW + UNTAKEN_FOR);
    let later = cut_for_a_run(
        &state,
        &refuses,
        &turn_of(&[&head]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    let none = cut_for_a_run(
        &state,
        &takes,
        &turn_of(&[]),
        &mut unsaid,
        &mut Splitting::default(),
    );
    assert!(
        matches!(later, Ok(None))
            && matches!(none, Ok(None))
            && pauses.borrow().len() == 2
            && rider_at(&state, &head).is_some(),
        "a wait wasn't counted afresh after a cut, so a rider fell at the first failure \
         after it, or a cut that merged no rider gave the train a run or a pause: \
         {later:?}, {none:?}, pauses {:?}",
        pauses.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The plain refusal: the remote lists its refs and takes no push,
// and no kept name is gone, as where the train's git has no leave
// to write there. Nothing is cut, the push's own words are the
// reason, and the name that never went up isn't kept, or each try
// would add one. One push is asked, a second would be refused the
// same, and a listing on each side of it: the train's reading of
// the runs other trains say, and what is up after the refusal.
#[test]
fn a_push_the_remote_refuses_while_it_lists_its_refs_cuts_nothing_and_keeps_no_name() {
    let (remote, state, main) = cloned("elsewhere-refused");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let before = put_up(&state, &takes, &main, 100).unwrap();
    asked.borrow_mut().clear();
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", DENIED);
    let cut = cut_on_main(&state, &refuses, &[], NOW, &mut yielded::unasked);
    let asks = asked.borrow();
    let verbs: Vec<&str> = asks
        .iter()
        .filter_map(|ask| ask.split(' ').next())
        .collect();
    assert!(
        matches!(&cut, Ok(OnMain::Unsaid(why)) if why.contains(DENIED))
            && verbs == ["fetch", "rev-parse", "ls-remote", "push", "ls-remote"],
        "a train whose push the remote refused, its listing answering, cut a candidate, or \
         didn't give the push's words, or asked other than one push between two listings: \
         {cut:?}, {asks:?}"
    );
    assert!(
        names_kept(&state) == [before.clone()] && names_up(&remote) == [before],
        "a refused push changed what was kept or what is up: kept {:?}, up {:?}",
        names_kept(&state),
        names_up(&remote)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The names kept are often one that is up and one that never went
// up, as after a put whose push and listing both failed. A remote
// that refuses the removal of a ref it lacks refuses that whole
// push, and the same each time it is asked: left at one ask, a ride
// ended with the first ref up and neither a train nor the right of
// way behind it. A push git itself failed has had its answer, so
// reading what is up after it costs a round trip and no bound: the
// way out reads, and takes the one still there away alone. A push
// stopped at its bound is all a way out asks, as the next run waits
// on it and so does a change that boards as the ride ends: the
// names stay kept for a ride's beginning, which reads what is up
// after a stop too.
#[test]
fn a_way_out_reads_what_is_up_where_git_failed_its_push_and_asks_once_where_it_was_stopped() {
    for stops in [false, true] {
        let (remote, state, main) = cloned(&format!("elsewhere-one-gone-{stops}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let up = put_up(&state, &takes, &main, 100).unwrap();
        let never = format!("{RUNS}200-0000beef");
        fs::write(folder(&state).join("runs-up"), format!("{up}\n{never}\n")).unwrap();
        // The first push asked fails, stopped or by git's word, and
        // so does any that takes away a ref the remote lacks.
        let pushes = Cell::new(0);
        let fails = |arguments: &[&str]| {
            pushes.set(pushes.get() + usize::from(arguments[0] == "push"));
            arguments[0] == "push" && (pushes.get() == 1 || lacked(&remote, arguments))
        };
        let failed = if stops { STOPPED } else { DENIED };
        let git = asking_as(&state, &asked, fails, failed);
        let last = format!("push --quiet --atomic origin :{up}");
        let words = |asks: &[String]| -> Vec<String> {
            let first = asks.iter().filter_map(|ask| ask.split(' ').next());
            first.map(str::to_owned).collect()
        };
        asked.borrow_mut().clear();
        way_by(&state, &Ended::Otherwise, &git);
        if stops {
            assert!(
                words(&asked.borrow()) == ["push"]
                    && names_up(&remote) == [up.clone()]
                    && names_kept(&state) == [up, never],
                "a way out of a run whose push was stopped at its bound asked more than \
                 that one push, or let a kept name go: {:?}, up {:?}, kept {:?}",
                asked.borrow(),
                names_up(&remote),
                names_kept(&state)
            );
            asked.borrow_mut().clear();
            pushes.set(0);
            begin_by(&state, false, &git);
        }
        assert!(
            words(&asked.borrow()) == ["push", "ls-remote", "push"]
                && asked.borrow().last() == Some(&last)
                && names_up(&remote).is_empty()
                && names_kept(&state).is_empty(),
            "with one kept name gone and one up, {} left a ref up or a name kept, or \
             didn't read what is up and then take away that one alone: {:?}, up {:?}, kept {:?}",
            if stops {
                "a ride's beginning whose push was stopped"
            } else {
                "a way out whose push git failed"
            },
            asked.borrow(),
            names_up(&remote),
            names_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// The ref goes up before the cut, so it is up before anything says
// a run follows. Where the cut merges no rider none does: the ref
// then said a run to every other checkout that this one's own state
// folder knew nothing of, until a later run replaced it or the ride
// ended. So it is taken back there. Not where the train holds the
// right of way, which it was given after a miss to keep main still
// for its next run: the ref stays up with it, as after the miss.
// And a search for a red stands as it stood: no run ended.
#[test]
fn a_ref_no_run_follows_is_taken_back_unless_the_train_holds_the_right_of_way() {
    for held in [false, true] {
        let (remote, state, _) = cloned_with_riders(&format!("elsewhere-no-run-{held}"));
        if held {
            way(&state, &Ended::Moved);
        }
        let (clock, asked) = (Cell::new(NOW), RefCell::default());
        let (now, pause) = (|| clock.get(), |_: Duration| ());
        let mut unsaid = Unsaid::by(&now, &pause, &yielded::CLEAR);
        let takes = asking(&state, &asked, |_| false);
        let searching = || {
            let mut splitting = Splitting::default();
            let _ = splitting.red(&["a".repeat(40), "b".repeat(40)]);
            splitting
        };
        let mut splitting = searching();
        let cut = cut_for_a_run(&state, &takes, &turn_of(&[]), &mut unsaid, &mut splitting);
        let (up, stands) = (names_up(&remote), usize::from(held));
        assert!(
            matches!(cut, Ok(None)) && up.len() == stands && names_kept(&state) == up,
            "after a cut that merged no rider, the right of way {}, the ref put up for it \
             {}: {cut:?}, up {up:?}, kept {:?}",
            if held { "held" } else { "not held" },
            if held { "was taken back" } else { "stayed up" },
            names_kept(&state)
        );
        assert!(
            splitting == searching(),
            "a cut that merged no rider changed the search it was given: {splitting:?}"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}
