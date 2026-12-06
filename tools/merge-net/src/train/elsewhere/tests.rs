//! A run said on the remote, case by case, each against a stand-in
//! remote of its own: a repository on this disk the train's checkout
//! was cloned from.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};

use super::super::right_of_way::LONGEST_RUN;
use super::super::tests::{based, git_in, root};
use super::super::{FETCH_WITHIN, begin, checkout_in, cut_on_main, folder, way, within};
use super::*;

/// A stand-in remote holding main, the state folder of a train whose
/// checkout is a clone of it, and main's head.
fn room(name: &str) -> (PathBuf, PathBuf, String) {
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

/// Git in the checkout of the train under `state`, each ask kept in
/// `asked`, and each ask `fails` picks failing unasked.
fn asking<'a>(
    state: &Path,
    asked: &'a RefCell<Vec<String>>,
    fails: impl Fn(&[&str]) -> bool + 'a,
) -> impl Fn(&[&str]) -> Result<String, String> + 'a {
    let checkout = checkout_in(state);
    move |arguments: &[&str]| {
        asked.borrow_mut().push(arguments.join(" "));
        if fails(arguments) {
            return Err(format!(
                "git {}: gave no answer in time and was stopped",
                arguments[0]
            ));
        }
        git_in(&checkout, arguments)
    }
}

/// Whether `arguments` reach the remote to write or list its refs.
fn reaches(arguments: &[&str]) -> bool {
    matches!(arguments[0], "push" | "ls-remote")
}

// The train's run and right of way are marks in its own state
// folder, so a `ready` asked in another room finds no train and
// merges alone beside a run it never heard of. The run is said on
// the remote instead, and said before the candidate is cut: a ref
// that went up after would leave the cut's minutes open. A train
// that can't say so cuts nothing, as a run no other room can hear
// of is the run this was written against.
#[test]
fn a_runs_ref_is_up_on_the_remote_before_its_candidate_is_cut() {
    let (remote, state, main) = room("elsewhere-before-the-cut");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let cut = cut_on_main(&state, &git, &[]);
    let up = refs_up(&remote);
    assert!(
        matches!(&cut, Ok(Some((base, _))) if base == &main)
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
            && kept(&state) == names_up(&remote),
        "the run's ref wasn't put up before the cut, in a push that forces nothing and \
         names that ref alone, and kept to take back: {said:?}, {:?}",
        kept(&state)
    );
    assert!(
        within(&["push", "origin"]) == FETCH_WITHIN && within(&["ls-remote"]) == FETCH_WITHIN,
        "a push or a listing of the remote's refs isn't bound as a fetch is"
    );
    // A remote that takes no push and lists nothing: nothing is cut.
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, reaches);
    let cut = cut_on_main(&state, &git, &[]);
    let said = asked.borrow().clone();
    assert!(
        matches!(cut, Ok(None)) && !said.iter().any(|ask| ask.starts_with("checkout")),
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
    let (remote, state, main) = room("elsewhere-ways-out");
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
        let asks: Vec<String> = asked.borrow_mut().drain(..).collect();
        let pushes: Vec<&String> = asks.iter().filter(|ask| ask.starts_with("push")).collect();
        let one = before.iter().fold(
            format!("push --quiet --atomic origin {main}:{}", up[0]),
            |push, old| format!("{push} :{old}"),
        );
        assert_eq!(
            pushes,
            [&one],
            "the ref before wasn't taken away in the one push that put the next up, which \
             leaves a gap between two runs, or more was asked of the remote than that push"
        );
        way(&state, &ended);
        before = names_up(&remote);
        assert!(
            before.len() == usize::from(stays) && kept(&state) == before,
            "after a run that ended as {ended:?} its ref on the remote {}: {before:?}, kept \
             {:?}",
            if stays { "was taken back" } else { "stayed up" },
            kept(&state)
        );
    }
    for folder in [remote, state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A train that was killed takes nothing back. Its ref would stand
// on the remote, holding every room's lone merges, until its age
// let it go, so the name is kept in the state folder before the
// push and the next ride there takes it back. A ride handed over
// from one still holds what that one held.
#[test]
fn a_killed_trains_ref_is_taken_back_by_the_next_ride_there() {
    let (remote, state, main) = room("elsewhere-killed");
    let (asked, kept_as_pushed) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
    let git = asking(&state, &asked, |arguments| {
        if arguments[0] == "push" {
            *kept_as_pushed.borrow_mut() = kept(&state);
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
    begin(&state, true);
    assert!(
        names_up(&remote).len() == 1 && kept(&state) == names_up(&remote),
        "a ride handed over from another took back the ref that one put up: {:?}",
        names_up(&remote)
    );
    begin(&state, false);
    assert!(
        names_up(&remote).is_empty() && kept(&state).is_empty(),
        "a ride begun afresh left a killed train's ref up, or kept its name: {:?}, {:?}",
        names_up(&remote),
        kept(&state)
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
        let (remote, state, main) = room(&format!("elsewhere-gone-{refuses}"));
        let asked = RefCell::new(Vec::new());
        // A remote that refuses a push taking away a ref it lacks.
        let lacked = |arguments: &[&str]| {
            let takes = arguments.iter().filter_map(|word| word.strip_prefix(':'));
            let up = names_up(&remote);
            takes
                .into_iter()
                .any(|name| !up.iter().any(|held| held == name))
        };
        let git = asking(&state, &asked, |arguments| refuses && lacked(arguments));
        let first = put_up(&state, &git, &main, 100).unwrap_or_default();
        let second = put_up(&state, &git, &main, 200).unwrap_or_default();
        fs::write(
            folder(&state).join("runs-up"),
            format!("{first}\n{second}\n"),
        )
        .unwrap();
        let third = put_up(&state, &git, &main, 300);
        assert!(
            third.is_ok() && names_up(&remote) == kept(&state) && kept(&state).len() == 1,
            "with a remote that {} the removal of a ref it lacks, a kept name already gone \
             kept the next run's ref from going up alone: {third:?}, up {:?}, kept {:?}",
            if refuses { "refuses" } else { "takes" },
            names_up(&remote),
            kept(&state)
        );
        git_in(&remote, &["update-ref", "-d", &third.unwrap_or_default()]).unwrap();
        asked.borrow_mut().clear();
        let said = follow(&state, &Ended::Otherwise, &git);
        let asks = asked.borrow();
        let pushes: Vec<&String> = asks.iter().filter(|ask| ask.starts_with("push")).collect();
        assert!(
            said.is_none()
                && kept(&state).is_empty()
                && pushes.len() == 1
                && pushes[0].contains(RUNS),
            "a name already gone wasn't forgotten quietly, or git was asked for a push that \
             names no ref: {said:?}, kept {:?}, {pushes:?}",
            kept(&state)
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
    let (remote, state, main) = room("elsewhere-unanswered");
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
            && kept(&state) == names_up(&remote),
        "a ref that went up in a push whose answer never came wasn't read as up, or wasn't \
         kept: {put:?}, up {:?}, kept {:?}",
        names_up(&remote),
        kept(&state)
    );
    let name = put.unwrap_or_default();
    let unreached = asking(&state, &asked, reaches);
    let again = put_up(&state, &unreached, &main, 200);
    assert!(
        again.is_err() && names_up(&remote) == [name.clone()] && kept(&state).contains(&name),
        "a remote that couldn't be reached was read as taking the next run's ref, or the \
         name before it was let go: {again:?}, up {:?}, kept {:?}",
        names_up(&remote),
        kept(&state)
    );
    let said = follow(&state, &Ended::Otherwise, &unreached).unwrap_or_default();
    assert!(
        said.contains(&name)
            && said.contains(&format!("`git push origin :{name}`"))
            && said.contains("gave no answer in time")
            && kept(&state).contains(&name),
        "a ref the train couldn't take back wasn't said with the command that takes it \
         away, or its name wasn't kept for the next ride: {said:?}, kept {:?}",
        kept(&state)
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
    let (remote, state, main) = room("elsewhere-names");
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

/// When the cases of two trains are asked.
const NOW: u64 = 1_700_000_000;

// Two trains in two rooms each cut on a main the other is about to
// move, and each landing then costs the other a cut again or a run.
// So a train reads the runs said on the remote before it cuts, and
// while another room's says it runs it cuts nothing, takes its own
// ref back and tries again at its pace. A ref is held to its age,
// read from its name, so one a train never took back lets go: three
// hours, the longest a run is taken to last, on either side of now
// as two rooms' clocks may stand apart. A name no train gives has
// no age and holds nothing.
#[test]
fn a_train_cuts_nothing_while_another_rooms_train_says_it_runs() {
    let rows = [
        (format!("{}-0000beef", NOW - 120), true),
        (format!("{}-0000beef", NOW + 60), true),
        (format!("{}-0000beef", NOW - LONGEST_RUN - 1), false),
        (format!("{}-0000beef", NOW + LONGEST_RUN + 1), false),
        ("by-hand".to_owned(), false),
    ];
    for (row, (other, holds)) in rows.into_iter().enumerate() {
        let (remote, state, main) = room(&format!("elsewhere-another-{row}"));
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        // This room's ref stands from its last run, as after a miss.
        let own = put_up(&state, &git, &main, NOW - 600).unwrap_or_default();
        let other = format!("{RUNS}{other}");
        git_in(&remote, &["update-ref", &other, &main]).unwrap();
        asked.borrow_mut().clear();
        let put = put_up(&state, &git, &main, NOW);
        let (up, asks) = (names_up(&remote), asked.borrow().clone());
        if !holds {
            assert!(
                put.is_ok() && up.len() == 2 && up.contains(&other) && !up.contains(&own),
                "a train was held by {other}, which says no run now, or took that ref away: \
                 {put:?}, up {up:?}"
            );
            continue;
        }
        let why = put.clone().err().unwrap_or_default();
        assert!(
            why.contains(&other) && up == [other.clone()] && kept(&state).is_empty(),
            "a train didn't hold for {other}, the run another room's train says, or held \
             with a ref of its own left up: {put:?}, up {up:?}, kept {:?}",
            kept(&state)
        );
        assert!(
            (row > 0 || why.contains("2 minutes")) && !asks.iter().any(|ask| ask.contains(&main)),
            "a train held for another's run didn't say how long ago it was said, or pushed \
             a ref of its own first: {why:?}, {asks:?}"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// Two trains may read at once, each find no run said, and each put
// its ref up. So a train reads again after its push, and of the two
// the one whose name is the lesser runs: the other takes its ref
// back and tries again. By the name alone, when and then the hex
// digits, since each must reach the same answer with no word from
// the other.
#[test]
fn of_two_trains_that_say_they_run_at_once_the_lesser_name_runs() {
    let rows = [
        (format!("{}-0000beef", NOW - 1), false),
        (format!("{NOW}-00000000"), false),
        (format!("{NOW}-ffffffff"), true),
        (format!("{}-0000beef", NOW + 1), true),
    ];
    for (row, (other, runs)) in rows.into_iter().enumerate() {
        let (remote, state, main) = room(&format!("elsewhere-at-once-{row}"));
        let asked = RefCell::new(Vec::new());
        let other = format!("{RUNS}{other}");
        // The other room's ref lands after this train's first
        // reading, as its own push is asked.
        let git = asking(&state, &asked, |arguments| {
            if arguments[0] == "push" && !names_up(&remote).contains(&other) {
                git_in(&remote, &["update-ref", &other, &main]).unwrap();
            }
            false
        });
        let put = put_up(&state, &git, &main, NOW);
        let up = names_up(&remote);
        let ran = put.is_ok() && up.len() == 2 && put.as_ref().ok() == kept(&state).first();
        let held = matches!(&put, Err(why) if why.contains(&other))
            && up == [other.clone()]
            && kept(&state).is_empty();
        assert!(
            if runs { ran } else { held },
            "beside {other}, put up as it put up its own, a train {}: {put:?}, up {up:?}, \
             kept {:?}",
            if runs {
                "didn't run, though its name is the lesser"
            } else {
                "ran, or left its ref up, though its name is the greater"
            },
            kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A remote whose runs can't be listed says nothing of another
// room's train, least of all that none runs: the train cuts
// nothing, as a change that would merge alone is held by an unheard
// manager. Where the listing fails after its own push, its ref
// comes back down, since it says a run that isn't cut.
#[test]
fn a_train_that_cant_read_the_runs_said_cuts_nothing_and_leaves_no_ref_up() {
    for fails_at in [1, 2] {
        let (remote, state, main) = room(&format!("elsewhere-unlisted-{fails_at}"));
        let (asked, listed) = (RefCell::new(Vec::new()), Cell::new(0));
        let git = asking(&state, &asked, |arguments| {
            if arguments[0] == "ls-remote" {
                listed.set(listed.get() + 1);
            }
            arguments[0] == "ls-remote" && listed.get() == fails_at
        });
        let put = put_up(&state, &git, &main, NOW);
        let asks = asked.borrow();
        let pushed = asks.iter().filter(|ask| ask.contains(&main)).count();
        assert!(
            matches!(&put, Err(why) if why.contains("couldn't read"))
                && names_up(&remote).is_empty()
                && pushed == fails_at - 1,
            "a train whose listing of the runs said failed at its ask {fails_at} went on \
             to cut, left a ref up, or pushed where it hadn't read: {put:?}, up {:?}, \
             {asks:?}",
            names_up(&remote)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}
