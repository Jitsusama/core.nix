//! A train beside the runs other trains say on the remote.

use super::*;

// Two trains in two checkouts each cut on a main the other is about to
// move, and each landing then costs the other a cut again or a run.
// So a train reads the runs said on the remote before it cuts, and
// while another checkout's says it runs it cuts nothing, takes its own
// ref back and tries again at its pace. A ref is held to its age,
// read from its name, so one a train never took back lets go: three
// hours, the longest a run is taken to last, on either side of now
// as two machines' clocks may stand apart. A name no train gives has
// no age and holds nothing.
#[test]
fn a_train_cuts_nothing_while_another_checkouts_train_says_it_runs() {
    let rows = [
        (format!("{}-0000beef", NOW - 120), true),
        (format!("{}-0000beef", NOW + 60), true),
        (format!("{}-0000beef", NOW - LONGEST_RUN - 1), false),
        (format!("{}-0000beef", NOW + LONGEST_RUN + 1), false),
        ("by-hand".to_owned(), false),
    ];
    for (row, (other, holds)) in rows.into_iter().enumerate() {
        let (remote, state, main) = cloned(&format!("elsewhere-another-{row}"));
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        // This train's ref stands from its last run, as after a miss.
        let own = put_up(&state, &git, &main, NOW - 600).unwrap_or_default();
        let other = format!("{RUNS}{other}");
        git_in(&remote, &["update-ref", &other, &main]).unwrap();
        asked.borrow_mut().clear();
        let put = say(&state, &git, &main, NOW);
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
            why.contains(&other) && up == [other.clone()] && names_kept(&state).is_empty(),
            "a train didn't hold for {other}, the run another checkout's train says, or held \
             with a ref of its own left up: {put:?}, up {up:?}, kept {:?}",
            names_kept(&state)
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
        let (remote, state, main) = cloned(&format!("elsewhere-at-once-{row}"));
        let asked = RefCell::new(Vec::new());
        let other = format!("{RUNS}{other}");
        // The other train's ref lands after this train's first
        // reading, as its own push is asked.
        let git = asking(&state, &asked, |arguments| {
            if arguments[0] == "push" && !names_up(&remote).contains(&other) {
                git_in(&remote, &["update-ref", &other, &main]).unwrap();
            }
            false
        });
        let put = say(&state, &git, &main, NOW);
        let up = names_up(&remote);
        let ran = put.is_ok() && up.len() == 2 && put.as_ref().ok() == names_kept(&state).first();
        let held = matches!(&put, Err(why) if why.contains(&other))
            && up == [other.clone()]
            && names_kept(&state).is_empty();
        assert!(
            if runs { ran } else { held },
            "beside {other}, put up as it put up its own, a train {}: {put:?}, up {up:?}, \
             kept {:?}",
            if runs {
                "didn't run, though its name is the lesser"
            } else {
                "ran, or left its ref up, though its name is the greater"
            },
            names_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A remote whose runs can't be listed says nothing of another
// train, least of all that none runs: the train cuts
// nothing, as a change that would merge alone is held by an unheard
// manager. Where the listing fails after its own push, its ref
// comes back down, since it says a run that isn't cut.
#[test]
fn a_train_that_cant_read_the_runs_said_cuts_nothing_and_leaves_no_ref_up() {
    for fails_at in [1, 2] {
        let (remote, state, main) = cloned(&format!("elsewhere-unlisted-{fails_at}"));
        let (asked, listed) = (RefCell::new(Vec::new()), Cell::new(0));
        let git = asking(&state, &asked, |arguments| {
            if arguments[0] == "ls-remote" {
                listed.set(listed.get() + 1);
            }
            arguments[0] == "ls-remote" && listed.get() == fails_at
        });
        let put = say(&state, &git, &main, NOW);
        let asks = asked.borrow();
        let pushed = asks.iter().filter(|ask| ask.contains(&main)).count();
        assert!(
            matches!(&put, Err(why) if why.contains("couldn't be read"))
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
