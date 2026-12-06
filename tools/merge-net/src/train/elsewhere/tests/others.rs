//! A train beside the runs other trains say on the remote.

use super::*;

// Two trains in two checkouts each cut on a main the other is about to
// move, and each landing then costs the other a cut again or a run.
// So a train reads the runs said on the remote before it cuts, and
// while another checkout's says it runs it cuts nothing, takes its own
// ref back and tries again at its pace. A ref is held to its age,
// read from its name, so one a train never took back lets go: three
// hours, the longest a run is taken to last. A name dated ahead of
// this machine's clock says a run only within the few minutes two
// clocks may stand apart: believed for three hours ahead it would
// hold for six, and one dated far ahead, by a clock gone wrong or
// by hand, for good. What is said of one tells that it is ahead. A
// name no train gives has no age and holds nothing.
#[test]
fn a_train_cuts_nothing_while_another_checkouts_train_says_it_runs() {
    let rows = [
        (format!("{}-0000beef", NOW - 120), true),
        (format!("{}-0000beef", NOW + 60), true),
        (format!("{}-0000beef", NOW - LONGEST_RUN + 1), true),
        (format!("{}-0000beef", NOW + AHEAD), true),
        (format!("{}-0000beef", NOW - LONGEST_RUN), false),
        (format!("{}-0000beef", NOW + AHEAD + 1), false),
        (format!("{}-0000beef", u64::MAX), false),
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
                matches!(put, Ok(Said::Up(_)))
                    && up.len() == 2
                    && up.contains(&other)
                    && !up.contains(&own),
                "a train was held by {other}, which says no run now, or took that ref away: \
                 {put:?}, up {up:?}"
            );
            continue;
        }
        let why = match &put {
            Ok(Said::Yields(why)) => why.clone(),
            _ => String::new(),
        };
        assert!(
            why.contains(&other) && up == [other.clone()] && names_kept(&state).is_empty(),
            "a train didn't hold for {other}, the run another checkout's train says, or held \
             with a ref of its own left up: {put:?}, up {up:?}, kept {:?}",
            names_kept(&state)
        );
        assert!(
            (row > 0 || why.contains("put up 2 minutes ago"))
                && (row != 1 || why.contains("dated 1 minutes ahead"))
                && !asks.iter().any(|ask| ask.contains(&main)),
            "a train held for another's run didn't say how long ago it was said, or that \
             it is dated ahead, or pushed a ref of its own first: {why:?}, {asks:?}"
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
        let ran = up.len() == 2
            && matches!(&put, Ok(Said::Up(name)) if names_kept(&state) == [name.as_str()]);
        let held = matches!(&put, Ok(Said::Yields(why)) if why.contains(&other))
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
// comes back down, since it says a run that isn't cut. What git
// said of the listing reaches the log as its words of a push do: no
// character among them steers a terminal.
#[test]
fn a_train_that_cant_read_the_runs_said_cuts_nothing_and_leaves_no_ref_up() {
    for fails_at in [1, 2] {
        let (remote, state, main) = cloned(&format!("elsewhere-unlisted-{fails_at}"));
        let (asked, listed) = (RefCell::new(Vec::new()), Cell::new(0));
        let fails = |arguments: &[&str]| {
            if arguments[0] == "ls-remote" {
                listed.set(listed.get() + 1);
            }
            arguments[0] == "ls-remote" && listed.get() == fails_at
        };
        let git = asking_as(&state, &asked, fails, "fatal: no route\u{1b}[2K\nthere");
        let put = say(&state, &git, &main, NOW);
        assert!(
            matches!(&put, Err(why) if why.contains("no route") && !why.contains('\u{1b}')),
            "what git said of a listing that failed was lost, or said on with a character \
             that steers a terminal: {put:?}"
        );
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

// A train that yields to another's run didn't fail to say its own:
// the remote answered, and what holds it is a run. Read as a
// failure, a run elsewhere that outlasted the wait for a remote
// that takes no ref fell every rider here, as though the remote
// were down. So a yield pauses and reads again for as long as the
// other ref says a run, and that wait starts afresh after it: the
// remote answered, so what was counted before it is no outage.
#[test]
fn a_train_that_yields_to_anothers_run_keeps_its_riders_however_long_that_lasts() {
    let (remote, state, [head, _]) = cloned_with_riders("elsewhere-yields-long");
    let main = git_in(&remote, &["rev-parse", "main"]).unwrap();
    let other = format!("{RUNS}{NOW}-0000beef");
    let (clock, pauses, asked) = (Cell::new(NOW), RefCell::new(Vec::new()), RefCell::default());
    let (now, pause) = (|| clock.get(), |paused| pauses.borrow_mut().push(paused));
    let mut unsaid = Unsaid::by(&now, &pause);
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", DENIED);
    let (turn, mut splitting) = (turn_of(&[&head]), Splitting::default());
    // A push the remote refuses, then another's run for longer than
    // the wait, then a push refused again once that run is over.
    let tries = [
        (0, false),
        (600, true),
        (600 + UNTAKEN_FOR, true),
        (1200 + UNTAKEN_FOR, false),
    ];
    for (after, runs) in tries {
        clock.set(NOW + after);
        let word: &[&str] = if runs { &[&main] } else { &["-d"] };
        let _ = git_in(&remote, &[&["update-ref", &other], word].concat());
        let cut = cut_for_a_run(&state, &refuses, &turn, &mut unsaid, &mut splitting);
        assert!(
            matches!(cut, Ok(None)) && rider_at(&state, &head).is_some(),
            "{after} s after its first try, another train's run {}, a train that had cut \
             nothing let its rider fall, or cut: {cut:?}, fell as {:?}",
            if runs { "said" } else { "not said" },
            fell(&state, &head)
        );
    }
    assert!(
        *pauses.borrow() == [UNTAKEN_PAUSE; 4] && names_up(&remote).is_empty(),
        "a train that cut nothing didn't pause once a try, each the pause of a train whose \
         ref can't go up, or left a ref up: {:?}, up {:?}",
        pauses.borrow(),
        names_up(&remote)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// Of several runs said, a train that yields names the youngest, as
// it lets go last: the wait it says ends no later than that one's
// age does. Before its push that is the youngest of every run
// another train says. After it, the youngest of those whose names
// are the lesser, which are the ones it yields to.
#[test]
fn of_several_runs_said_a_train_that_yields_names_the_youngest() {
    let (remote, state, main) = cloned("elsewhere-several");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let named = |began: u64| format!("{RUNS}{began}-0000beef");
    let early = [NOW - 600, NOW - 120, NOW - 900].map(named);
    for name in &early {
        git_in(&remote, &["update-ref", name, &main]).unwrap();
    }
    let before = say(&state, &git, &main, NOW);
    assert!(
        matches!(&before, Ok(Said::Yields(why))
            if why.contains(&early[1]) && why.contains("put up 2 minutes ago")),
        "of three runs said before its push, a train didn't name the youngest: {before:?}"
    );
    for name in &early {
        git_in(&remote, &["update-ref", "-d", name]).unwrap();
    }
    // These land after this train's first reading, as its own push
    // is asked: two names the lesser, and one the greater.
    let (late, landed) = ([NOW - 2, NOW - 1, NOW + 1].map(named), Cell::new(false));
    let at_once = asking(&state, &asked, |arguments| {
        if arguments[0] == "push" && !landed.replace(true) {
            for name in &late {
                git_in(&remote, &["update-ref", name, &main]).unwrap();
            }
        }
        false
    });
    let after = say(&state, &at_once, &main, NOW);
    assert!(
        matches!(&after, Ok(Said::Yields(why))
            if why.contains(&late[1]) && why.contains("put up 0 minutes ago")),
        "of the runs said as it put up its own, a train didn't name the youngest of the \
         lesser names: {after:?}"
    );
    assert_eq!(
        names_up(&remote),
        late,
        "a train that yielded left its ref up, or took another's away"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A ref no file names is one no ride takes back: its train was
// killed and its state folder lost, or the folder was made anew.
// Nothing tells such a ref from a run, least of all to the train
// that put it up, so it holds every train, that one too, and only
// to the age its name gives: once a run could no longer be going
// it says none, and stays up as nobody's.
#[test]
fn a_ref_no_file_names_holds_a_train_only_to_the_age_its_name_gives() {
    let (remote, state, main) = cloned("elsewhere-orphan");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let orphan = put_up(&state, &git, &main, NOW).unwrap();
    fs::remove_file(folder(&state).join("runs-up")).unwrap();
    let young = say(&state, &git, &main, NOW + LONGEST_RUN - 1);
    assert!(
        matches!(&young, Ok(Said::Yields(why)) if why.contains(&orphan))
            && names_up(&remote) == [orphan.clone()],
        "a ref no file names, a second short of the longest a run lasts, didn't hold the \
         train, or was taken away: {young:?}, up {:?}",
        names_up(&remote)
    );
    let aged = say(&state, &git, &main, NOW + LONGEST_RUN);
    let up = names_up(&remote);
    assert!(
        matches!(&aged, Ok(Said::Up(name)) if up.contains(name)) && up.contains(&orphan),
        "a ref no file names still held the train once it was as old as the longest a run \
         lasts, or was taken away as though it were the train's: {aged:?}, up {up:?}"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
