//! The ways out of a ride, and git as the train hears it there.

use std::process::ExitCode;

use super::*;

// The ref is taken back as a ride ends, which asks the remote and
// may take as long as a push's bound. The unit still goes then and
// reads no riders, so a change that boards meanwhile hears a train
// that goes, starts none, and was left aboard a train that ended:
// told to push nothing, with nothing to ride. So a ride that finds
// a rider aboard once its ref is back rides on.
#[test]
fn a_change_that_boards_as_a_rides_ref_is_taken_back_is_ridden_for() {
    for boards in [false, true] {
        let (remote, state, main) = cloned(&format!("elsewhere-rides-on-{boards}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        put_up(&state, &takes, &main, NOW).unwrap();
        let (rides, boarder) = (Cell::new(0), "a".repeat(40));
        let once = Cell::new(false);
        let boarding = asking(&state, &asked, |arguments| {
            if boards && arguments[0] == "push" && !once.replace(true) {
                aboard(&state, &boarder);
            }
            false
        });
        let ride = || {
            rides.set(rides.get() + 1);
            assert!(rides.get() < 4, "the train rode on with nobody aboard");
            if rides.get() == 2 {
                // The boarder's ride, as one that cut and landed it: a
                // run marked, the right of way held and its ref up.
                let now = crate::state::now();
                right_of_way::give(&state, now);
                right_of_way::run_begins(&state, now, &state.join("run.log"));
                put_up(&state, &takes, &main, NOW).unwrap();
                let place = folder(&state)
                    .join("riders")
                    .join(format!("{boarder}.json"));
                fs::remove_file(place).unwrap();
            }
            Ok(ExitCode::SUCCESS)
        };
        let ridden = ride_out_by(&state, ride, &boarding, unpaced());
        let now = crate::state::now();
        let held = right_of_way::holds(&state, now).or(right_of_way::runs(&state, now));
        assert!(
            rides.get() == 1 + usize::from(boards) && ridden.is_ok() && riders(&state).is_empty(),
            "a train whose ride ended, a change {} as its ref was taken back, rode {} \
             times and ended as {ridden:?} with {} aboard",
            if boards { "boarding" } else { "not boarding" },
            rides.get(),
            riders(&state).len()
        );
        assert!(
            held.is_none() && names_up(&remote).is_empty() && names_kept(&state).is_empty(),
            "the ride a train rode on for left its run marked or the right of way held \
             since {held:?}, or its ref up {:?}, kept {:?}",
            names_up(&remote),
            names_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// `timeout` kills what outlasts its second bound, and by the same
// signal itself, so it then leaves no exit code: read as git's own
// failure, that was a refusal with no words, and a push it may well
// have sent was let go. And a bound that can't be run is named, as
// "running git" sent its reader to look at git.
#[test]
fn a_git_its_bound_had_to_kill_was_stopped_and_a_bound_that_cant_be_run_is_named() {
    let folder = root("elsewhere-killed-bound");
    fs::create_dir_all(&folder).unwrap();
    // A bound that dies of its own kill, and one that outlives it.
    for ends in ["kill -9 $$", "exit 137"] {
        let killed = run_git_within(&["sh", "-c", ends, "sh"], &folder, &["push"]);
        assert!(
            matches!(&killed, Err(why) if why.ends_with(STOPPED)),
            "a git whose bound ended by `{ends}` wasn't read as stopped: {killed:?}"
        );
    }
    // The bound itself, over a stand-in that outlasts its first
    // signal. Under load the stand-in may be stopped before it
    // ignores that signal, which ends as a stop too.
    let outlasts = ["sh", "-c", "trap '' TERM; sleep 5", "sh"];
    let bound = [&["timeout", "-k", "0.2", "0.3"], &outlasts[..]].concat();
    let bounded = run_git_within(&bound, &folder, &["push"]);
    assert!(
        matches!(&bounded, Err(why) if why.ends_with(STOPPED)),
        "a git that `timeout` had to kill wasn't said to have been stopped: {bounded:?}"
    );
    let unrun = run_git_within(&["no-such-bound"], &folder, &["push"]);
    assert!(
        matches!(&unrun, Err(why) if why.contains("running no-such-bound")),
        "a bound that couldn't be run wasn't named: {unrun:?}"
    );
    fs::remove_dir_all(&folder).unwrap();
}

// What git says as a push fails isn't the train's to word: a remote
// words its refusal as it likes, over as many lines, and it reaches
// the train's log, each fallen rider's reason and its asker's
// session. So it is said on as one line, bounded, with no character
// that steers a terminal, the train's own words after it kept
// whole. The bound is on what git said and not on the command the
// train asked, which names every kept ref: laid over both, it was
// spent on the train's own echo once a few names were kept, and
// what git said, or that it was stopped, fell off the end.
#[test]
fn what_git_said_of_a_failed_push_is_said_on_as_one_bounded_line() {
    let wordy = format!("remote: denied\u{1b}[2K\nremote: {}", "x ".repeat(400));
    let rows = [
        (wordy.as_str(), "remote: denied"),
        (DENIED, DENIED),
        (STOPPED, STOPPED),
    ];
    for (row, (words, heard)) in rows.into_iter().enumerate() {
        let (remote, state, main) = cloned(&format!("elsewhere-wordy-{row}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let up = put_up(&state, &takes, &main, 100).unwrap();
        // Eight more names kept, as after a link down for as many
        // tries: the command that names them outruns the bound.
        let more: Vec<String> = (50..58).map(|at| format!("{RUNS}{at}-0000beef")).collect();
        let names = format!("{up}\n{}\n", more.join("\n"));
        let keeps = || fs::write(folder(&state).join("runs-up"), &names).unwrap();
        let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", words);
        let unlisted = asking_as(&state, &asked, reaches, words);
        keeps();
        let put = put_up(&state, &refuses, &main, 200).unwrap_err();
        keeps();
        let unread = put_up(&state, &unlisted, &main, 300).unwrap_err();
        keeps();
        let said = follow(&state, &Ended::Otherwise, &refuses).unwrap_or_default();
        let put_ends = if words == STOPPED {
            STOPPED
        } else {
            "its leave to write there"
        };
        for (what, line, ends) in [
            ("put", &put, put_ends),
            ("unread put", &unread, "nor could what is up be read"),
            ("take-back", &said, "takes it away"),
        ] {
            let bounded = line.len() < 900 && !line.contains(&"x ".repeat(160));
            assert!(
                bounded && !line.chars().any(char::is_control),
                "what git said of a failed {what} reached the log unbounded, or over \
                 several lines, or with a character that steers a terminal: {} bytes, \
                 {line:?}",
                line.len()
            );
            assert!(
                line.contains(heard) && line.contains(ends),
                "what was said of a failed {what} lost {heard:?}, which git said, or the \
                 train's own words {ends:?}: {line:?}"
            );
        }
        assert!(
            said.contains(&up) && said.contains("until its name is 3 hours old"),
            "the take-back didn't name its ref, or the age that bounds one left up: {said:?}"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A ride that fails ends as any other does: the mark of its run and
// the right of way go, and the ref it put up comes down. Skipped, a
// ride that failed after its cut left a ref up and the right of way
// held with no train. And it isn't ridden again for whoever is
// aboard, which would spin on what failed it: they stay aboard for
// the next `ready` of one of them, which starts the train. Each was
// told at boarding to push nothing until it lands, and the one word
// that the train had ended was a line in its log: each is told.
#[test]
fn a_ride_that_fails_gives_back_what_it_held_and_isnt_ridden_again() {
    let (remote, state, main) = cloned("elsewhere-ride-fails");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let heads = ["a".repeat(40), "b".repeat(40)];
    for (head, tell) in heads.iter().zip(["abcd", "efgh"]) {
        let tell = Some(tell.to_owned());
        board(
            &state,
            &Rider {
                tell,
                ..rider(head, 1)
            },
        )
        .unwrap();
    }
    let rides = Cell::new(0);
    let ride = || {
        rides.set(rides.get() + 1);
        assert!(
            rides.get() < 3,
            "the train rode on after a ride that failed"
        );
        // As a ride that failed after its cut, the right of way
        // held since a miss: a run marked and its ref up.
        let now = crate::state::now();
        right_of_way::give(&state, now);
        right_of_way::run_begins(&state, now, &state.join("run.log"));
        put_up(&state, &takes, &main, NOW).unwrap();
        // As git fails, over lines and with a word for a terminal.
        // It names a stop and doesn't end as one a bound stopped does.
        Err("the \u{1b}ride stopped\nshort".to_owned())
    };
    let ridden = ride_out_by(&state, ride, &takes, unpaced());
    let words = heads.iter().zip(["abcd", "efgh"]).map(|(head, tell)| {
        let branch = format!("jitsusama/{head}");
        let word = stopped_word(head, &branch, "the ride stopped short");
        (tell.to_owned(), word)
    });
    let heard = told_of(&state);
    assert!(
        heard == words.collect::<Vec<_>>() && riders(&state).len() == 2,
        "a ride that failed left {} aboard and told them {heard:?}, not each that its \
         train stopped",
        riders(&state).len()
    );
    let word = heard
        .first()
        .map(|(_, word)| word.as_str())
        .unwrap_or_default();
    // The branch holds the head whole, so its short form is read
    // between the words about it.
    let named = [
        "with jitsusama/aaaa",
        &format!(" at {} still aboard", &heads[0][..12]),
        "the ride stopped short",
        "merge-net ready",
    ];
    assert!(
        named.iter().all(|part| word.contains(part)),
        "a rider whose train stopped wasn't told its branch, its head in short, why and \
         what to ask: {word}"
    );
    let now = crate::state::now();
    let held = right_of_way::holds(&state, now).or(right_of_way::runs(&state, now));
    assert!(
        ridden.is_err() && rides.get() == 1 && held.is_none(),
        "a ride that failed was ridden {} times, or left its run marked or the right of \
         way held since {held:?}: {ridden:?}",
        rides.get()
    );
    assert!(
        names_up(&remote).is_empty() && names_kept(&state).is_empty(),
        "a ride that failed left its ref up: up {:?}, kept {:?}",
        names_up(&remote),
        names_kept(&state)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A fetch of main stopped at its bound fails the ride, and the
// train ended there, its riders aboard and told to push nothing: for
// a link that stalled two minutes, which a pause mends, as the cut's
// own push is tried again for it. Such a ride is ridden again after
// a pause, and where the remote stays silent as long as a candidate
// no builder takes is tried, the train stops and its rider is told.
#[test]
fn a_ride_a_bound_stopped_is_ridden_again_after_a_pause_until_its_wait_is_spent() {
    for mends in [true, false] {
        let (remote, state, _) = cloned(&format!("elsewhere-ride-stopped-{mends}"));
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        let head = "a".repeat(40);
        let tell = Some("abcd".to_owned());
        board(
            &state,
            &Rider {
                tell,
                ..rider(&head, 1)
            },
        )
        .unwrap();
        let (rides, clock) = (Cell::new(0), Cell::new(NOW));
        let pauses = RefCell::new(Vec::new());
        let ride = || {
            rides.set(rides.get() + 1);
            assert!(
                rides.get() < 100,
                "the train rode on past its wait for a remote that stops every ride"
            );
            if mends && rides.get() == 3 {
                let place = folder(&state).join("riders").join(format!("{head}.json"));
                fs::remove_file(place).unwrap();
                return Ok(ExitCode::SUCCESS);
            }
            Err(format!("git fetch --quiet origin main: {STOPPED}"))
        };
        let pause = |long: Duration| {
            pauses.borrow_mut().push(long);
            clock.set(clock.get() + long.as_secs());
        };
        let ridden = ride_out_by(&state, ride, &git, (&pause, &|| clock.get()));
        let (word_of, pauses) = (told_of(&state), pauses.borrow());
        let tries = usize::try_from(UNTAKEN_FOR / UNTAKEN_PAUSE.as_secs()).unwrap();
        let (times, waits) = if mends { (3, 2) } else { (tries + 1, tries) };
        assert!(
            rides.get() == times && pauses.len() == waits && ridden.is_ok() == mends,
            "a train whose rides a bound stopped, the remote {}, rode {} times with {} \
             pauses and ended as {ridden:?}",
            if mends {
                "answering the third"
            } else {
                "never answering"
            },
            rides.get(),
            pauses.len()
        );
        assert!(
            pauses.iter().all(|long| *long == UNTAKEN_PAUSE),
            "a ride a bound stopped was ridden again after another pause than the one \
             between two candidates no builder took: {pauses:?}"
        );
        let told_it_stopped = matches!(word_of.as_slice(), [(to, word)]
            if to == "abcd" && word.contains(STOPPED) && word.contains("merge-net ready"));
        assert!(
            if mends {
                word_of.is_empty()
            } else {
                told_it_stopped
            },
            "a rider whose train {} was told {word_of:?}",
            if mends {
                "rode again and ended well"
            } else {
                "stopped for a silent remote"
            }
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// The stops are counted from the first in a row. Counted from the
// first a train ever met, a ride that ended well hours on, a change
// boarding as it ended, left the next stalled fetch no pause at all.
#[test]
fn a_ride_that_ended_well_begins_the_count_of_stops_afresh() {
    let (remote, state, _) = cloned("elsewhere-ride-stops-afresh");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let head = "a".repeat(40);
    aboard(&state, &head);
    let (rides, clock, pauses) = (Cell::new(0), Cell::new(NOW), Cell::new(0));
    let ride = || {
        rides.set(rides.get() + 1);
        assert!(rides.get() < 5, "the train rode on with nobody aboard");
        match rides.get() {
            // A ride that ended well, long after the first stop, a
            // change still aboard.
            2 => clock.set(clock.get() + UNTAKEN_FOR),
            4 => {
                let place = folder(&state).join("riders").join(format!("{head}.json"));
                fs::remove_file(place).unwrap();
            }
            _ => return Err(format!("git fetch --quiet origin main: {STOPPED}")),
        }
        Ok(ExitCode::SUCCESS)
    };
    let pause = |long: Duration| {
        pauses.set(pauses.get() + 1);
        clock.set(clock.get() + long.as_secs());
    };
    let ridden = ride_out_by(&state, ride, &git, (&pause, &|| clock.get()));
    assert!(
        ridden.is_ok() && rides.get() == 4 && pauses.get() == 2,
        "a train stopped once, ridden on for a boarder and stopped again rode {} times \
         with {} pauses and ended as {ridden:?}: the second stop was counted from the \
         first",
        rides.get(),
        pauses.get()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A ride's end read who was aboard by a listing that dropped what it
// couldn't read. A riders' folder that can't be listed read as
// nobody aboard: the train forgot what it yielded to and the asks
// it owed, and ended, while `ready` boards each change beside such
// a folder since a rider may be in it. So a ride that ended well
// rides on, for its next turn to wait the folder out, and one that
// failed forgets nothing of riders it couldn't read.
#[test]
fn a_ride_that_ends_as_its_riders_cant_be_listed_forgets_nothing() {
    for fails in [false, true] {
        let (remote, state, _) = cloned(&format!("elsewhere-ride-unlisted-{fails}"));
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        // A file where the riders' folder goes can't be listed.
        let riders_in = folder(&state).join("riders");
        let kept = [yields_file(&state), asks::owed_file(&state)];
        for file in kept.iter().chain([&riders_in]) {
            fs::write(file, "").unwrap();
        }
        let (rides, stood) = (Cell::new(0), Cell::new(false));
        let ride = || {
            assert!(rides.get() < 3, "the train rode on with nobody aboard");
            if rides.replace(rides.get() + 1) == 1 {
                // The folder lists again as the second ride begins,
                // and nobody is in it.
                stood.set(kept.iter().all(|file| file.exists()));
                fs::remove_file(&riders_in).unwrap();
            }
            if fails {
                return Err("the ride failed".to_owned());
            }
            Ok(ExitCode::SUCCESS)
        };
        let ridden = ride_out_by(&state, ride, &git, unpaced());
        let left = kept.iter().filter(|file| file.exists()).count();
        assert!(
            if fails {
                ridden.is_err() && rides.get() == 1 && left == 2
            } else {
                ridden.is_ok() && rides.get() == 2 && stood.get() && left == 0
            },
            "a ride that {} as its riders couldn't be listed was ridden {} times and \
             ended as {ridden:?}, {left} of the two files its train kept left, each \
             there as the second began: {}",
            if fails { "failed" } else { "ended well" },
            rides.get(),
            stood.get()
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// The cases here give a way out a git that keeps each ask. Every
// landing's way out, each ride's beginning and each ride's end go
// through the train's own: bounded, in its checkout. Given another
// folder, or one that answers unasked, a ref stayed up after every
// run, or its name was let go with the ref still up, and no case
// here failed.
#[test]
fn the_trains_own_git_takes_a_ref_back_on_a_way_out_and_as_a_ride_begins() {
    let (remote, state, main) = cloned("elsewhere-own-git");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let ways: [(&str, &dyn Fn()); 3] = [
        ("a way out of a run", &|| {
            way(&state, &Ended::Landed { left: false });
        }),
        ("a ride's beginning", &|| begin(&state, false)),
        ("a ride's end", &|| {
            let ridden = ride_out(&state, || Ok(ExitCode::SUCCESS));
            assert!(ridden.is_ok(), "a ride that ended well failed: {ridden:?}");
        }),
    ];
    for (which, goes) in ways {
        let up = put_up(&state, &takes, &main, 100).unwrap();
        assert_eq!(names_up(&remote), [up], "the run's ref didn't go up");
        goes();
        assert!(
            names_up(&remote).is_empty() && names_kept(&state).is_empty(),
            "{which} through the train's own git left the ref up, or its name kept: up \
             {:?}, kept {:?}",
            names_up(&remote),
            names_kept(&state)
        );
    }
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
