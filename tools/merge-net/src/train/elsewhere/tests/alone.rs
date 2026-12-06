//! A change that would merge alone, beside the runs trains say on
//! the remote.

use super::*;

/// What a `ready` is told of a change that would merge alone, asked
/// at `NOW` of the state folder `state` through `git`, its train's
/// unit heard as `goes` and that train unable to take the change:
/// what it says, and what it told besides.
fn alone(state: &Path, git: Git, goes: Option<bool>) -> (Option<String>, Vec<String>) {
    let mut told = Vec::new();
    let mut tell = |line: String| told.push(line);
    let off = || Some(Offered::Off);
    let head = "a".repeat(40);
    let said = held_alone(state, &head, NOW, git, || goes, &mut tell, off);
    (said, told)
}

// A `ready` asked in another checkout reads its own state folder,
// finds no train there and merges alone: main moves beside a run it
// never heard of, which costs that run a cut again or the whole run.
// So a change that would merge alone is held while another train's
// ref says a run, whatever it touches, and told which ref, how old,
// and how it lets go: nothing here knows that train's riders. A ref
// holds only to the age its name gives, as a train's own reading
// has it, and one listing is all that is asked. The push that takes
// a ref away is said last, behind what tells its train is gone:
// whoever is held reads these words to act on them, and against a
// running train's ref that push opens main beside its run.
#[test]
fn a_run_said_in_another_checkout_holds_a_lone_merge_to_the_age_its_name_gives() {
    let rows = [
        (
            format!("{}-0000beef", NOW - 120),
            Some(("put up 2 minutes ago", "for at most 178 more minutes")),
        ),
        (
            format!("{}-0000beef", NOW + 60),
            Some(("dated 1 minutes ahead", "for at most 181 more minutes")),
        ),
        (format!("{}-0000beef", NOW - LONGEST_RUN), None),
        (format!("{}-0000beef", NOW + AHEAD + 1), None),
        ("by-hand".to_owned(), None),
    ];
    for (row, (name, holds)) in rows.into_iter().enumerate() {
        let (remote, state, main) = cloned(&format!("elsewhere-alone-{row}"));
        let other = format!("{RUNS}{name}");
        git_in(&remote, &["update-ref", &other, &main]).unwrap();
        let asked = RefCell::new(Vec::new());
        let git = asking(&state, &asked, |_| false);
        let (said, told) = alone(&state, &git, None);
        assert_eq!(
            *asked.borrow(),
            [format!("ls-remote origin {RUNS}*")],
            "a change that would merge alone asked the remote more than one listing"
        );
        let said = said.unwrap_or_default();
        let (age, left) = holds.unwrap_or_default();
        let wanted = [
            other.as_str(),
            age,
            "aaaaaaaaaaaa doesn't merge alone",
            "ask merge-net ready again once that ref is gone",
            left,
            "a train still running puts up a younger one",
            "Only whoever knows that train was killed, or lost its state folder",
            "a merge-net ready asked in that train's checkout, its state folder still there",
            "takes it back where its unit no longer goes",
            "where its unit reads stopped and that checkout or its state folder is gone",
            &format!("`git push origin :{other}` takes it away"),
        ];
        // Each is said after the one before it, the push last.
        let mut after = 0;
        let in_order = wanted.iter().all(|words| {
            let at = said[after..].find(words).map(|at| after + at);
            after = at.unwrap_or(after);
            at.is_some()
        });
        assert!(
            match holds {
                Some(_) => in_order,
                None => said.is_empty(),
            },
            "beside {other} on the remote a change that would merge alone was {}: {said:?}",
            if holds.is_some() {
                "not held, or not told in turn the ref, its age, how it lets go and, \
                 last, what takes it away once its train is known gone"
            } else {
                "held, by a ref that says no run"
            }
        );
        assert!(
            told.is_empty() && names_up(&remote) == [other],
            "another train's ref was touched, or something told of it: {told:?}, up {:?}",
            names_up(&remote)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// Of several runs said the youngest is named, as it lets go last,
// and a name this train keeps that isn't up is no ref to take back.
// And a listing that fails says nothing of another train, least of
// all that none runs: the change is held, as by a manager that gave
// no answer, and told to ask again.
#[test]
fn the_youngest_run_said_is_named_and_a_listing_that_fails_holds_the_change() {
    let (remote, state, main) = cloned("elsewhere-alone-several");
    let names = [NOW - 600, NOW - 120, NOW - 900].map(|began| format!("{RUNS}{began}-0000beef"));
    for name in &names {
        git_in(&remote, &["update-ref", name, &main]).unwrap();
    }
    let gone = format!("{RUNS}{}-0000dead\n", NOW - 30);
    fs::write(folder(&state).join("runs-up"), gone).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let (said, told) = alone(&state, &git, Some(false));
    let said = said.unwrap_or_default();
    assert!(
        said.contains(&names[1]) && said.contains("put up 2 minutes ago"),
        "of three runs said, the youngest wasn't the one named: {said:?}"
    );
    assert!(
        asked.borrow().len() == 1 && told.is_empty(),
        "a kept name that isn't up was taken back, or told of: {:?}, {told:?}",
        asked.borrow()
    );
    let silent = asking(&state, &asked, reaches);
    asked.borrow_mut().clear();
    let said = alone(&state, &silent, Some(false)).0.unwrap_or_default();
    let wanted = ["couldn't be read", STOPPED, "ask merge-net ready again"];
    assert!(
        wanted.iter().all(|words| said.contains(words)) && asked.borrow().len() == 1,
        "a listing that failed didn't hold the change, didn't say why or to ask again, or \
         the remote was asked more than once: {said:?}, {:?}",
        asked.borrow()
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A ref of this checkout's own train holds none of its changes: the
// train's marks here say what its run holds. One it left up with no
// train behind it, as a killed train does, says a run to every other
// checkout until its age lets go, so a `ready` here takes it back,
// in one push that names it alone. Only where the train's unit is
// heard not to go and no mark of a run stands: a train that goes,
// or holds the right of way, means its ref. The file of names is
// the train's to write, so the name stays kept for its next ride.
#[test]
fn a_trains_own_ref_is_taken_back_by_a_ready_only_where_no_train_goes_here() {
    // Whether the unit goes, which mark of the train stands and
    // whether the remote takes the push; then whether the ref is
    // taken back, and how many lines tell of it.
    let rows = [
        (Some(true), "", true, false, 0),
        (None, "", true, false, 0),
        (Some(false), "way", true, false, 0),
        (Some(false), "run", true, false, 0),
        (Some(false), "", true, true, 1),
        (Some(false), "", false, false, 1),
    ];
    for (row, (goes, marked, takes, taken, tells)) in rows.into_iter().enumerate() {
        let (remote, state, main) = cloned(&format!("elsewhere-alone-own-{row}"));
        let asked = RefCell::new(Vec::new());
        let puts = asking(&state, &asked, |_| false);
        let up = put_up(&state, &puts, &main, NOW - 60).unwrap();
        match marked {
            "way" => right_of_way::give(&state, NOW),
            "run" => right_of_way::run_begins(&state, NOW, &state.join("run.log")),
            _ => {}
        }
        let git = asking_as(&state, &asked, |words| !takes && words[0] == "push", DENIED);
        asked.borrow_mut().clear();
        let (said, told) = alone(&state, &git, goes);
        assert!(
            said.is_none(),
            "a train's own ref held a change of its own checkout: {said:?}"
        );
        let pushes: Vec<String> = asked.borrow().iter().skip(1).cloned().collect();
        let tried = goes == Some(false) && marked.is_empty();
        let wanted = tried.then(|| format!("push --quiet --atomic origin :{up}"));
        assert!(
            pushes.iter().eq(wanted.iter()) && names_up(&remote).is_empty() == taken,
            "with the unit heard as {goes:?} and the mark {marked:?} standing, the train's \
             own ref was {}, or more was asked than the one push that names it: {pushes:?}",
            if taken { "left up" } else { "taken back" }
        );
        assert!(
            told.len() == tells && told.iter().all(|line| line.contains(&up)),
            "what was told of the train's own ref wasn't {tells} lines that name it: {told:?}"
        );
        assert_eq!(
            names_kept(&state),
            [up],
            "a `ready` wrote the train's file of names"
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// Which refs are this train's is read from its file of names. Where
// that can't be read no ref is known to be its own, so each holds
// as another's would, and none is taken back: a ref that may be
// another train's is never the reader's to remove.
#[test]
fn where_the_file_of_names_cant_be_read_every_ref_holds_as_anothers() {
    let (remote, state, main) = cloned("elsewhere-alone-unnamed");
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let up = put_up(&state, &git, &main, NOW - 60).unwrap();
    fs::write(folder(&state).join("runs-up"), [0xff, 0xfe]).unwrap();
    let (said, told) = alone(&state, &git, Some(false));
    assert!(
        said.as_ref().is_some_and(|said| said.contains(&up)) && told.is_empty(),
        "a ref no readable file names as this train's didn't hold the change, or \
         something was told of it: {said:?}, {told:?}"
    );
    assert_eq!(
        names_up(&remote),
        [up],
        "a ref no readable file names was taken back"
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
