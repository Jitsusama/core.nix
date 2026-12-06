//! The names a train keeps of the refs it put up, held true.

use super::*;

// The names kept are the only word of which refs are this train's
// to take back. A file the system won't give back as text, as one
// whose bytes are none or whose folder lost its leave, was taken as
// empty and then written over with the new name alone: every ref
// it named stood on the remote from then on with nothing to take it
// back. So a file that is there and can't be read is left as it is
// for someone to mend, nothing is put up while it can't be, and
// the train's log is told which file. The train's own writes can't
// tear it, as each is whole or not at all, and a line that reads
// and is no name stays nobody's, as before.
#[test]
fn a_file_of_kept_names_that_cant_be_read_is_left_as_it_is_and_nothing_is_put_up() {
    let (remote, state, main) = cloned("elsewhere-unread-kept");
    let file = folder(&state).join("runs-up");
    let torn: &[u8] = b"refs/merge-net/runs/100-0000beef\n\xff\xfe torn\n";
    fs::write(&file, torn).unwrap();
    let asked = RefCell::new(Vec::new());
    let git = asking(&state, &asked, |_| false);
    let put = put_up(&state, &git, &main, 200);
    let said = follow(&state, &Ended::Otherwise, &git).unwrap_or_default();
    let told = |why: &str| why.contains("runs-up") && why.contains("couldn't be read");
    assert!(
        matches!(&put, Err(why) if told(why)) && told(&said),
        "a file of kept names that can't be read wasn't said, by a put and by a take-back: \
         {put:?}, {said:?}"
    );
    assert!(
        fs::read(&file).unwrap() == torn
            && asked.borrow().is_empty()
            && names_up(&remote).is_empty(),
        "a file of kept names that can't be read was written over, or git was asked beside \
         it: {:?}, up {:?}",
        asked.borrow(),
        names_up(&remote)
    );
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// A push that fails leaves the question of its name. One stopped at
// its bound may have reached the remote, and may be taken after the
// listing that follows it answers: forgotten, its ref is one no
// file names and no ride takes back, so its name is kept. One git
// itself failed is let go once that listing lacks it. With the
// listing unread nothing says the ref is absent, so the name stays
// kept whatever failed the push: a name a try, until a listing
// answers and sheds them. And a remote that lists its refs while
// git fails the push is no link that stalls, which its line says:
// where that repeats it is the one a train can never cut beside,
// and said so only of where it repeats, as a remote whose writes
// fail for a while reads the same on one try.
#[test]
fn a_name_is_kept_where_its_push_may_have_been_taken_and_let_go_where_it_wasnt() {
    for (stopped, lists) in [(true, true), (false, true), (true, false), (false, false)] {
        let (remote, state, main) = cloned(&format!("elsewhere-may-{stopped}-{lists}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let before = put_up(&state, &takes, &main, 100).unwrap();
        let fails =
            |arguments: &[&str]| arguments[0] == "push" || (!lists && arguments[0] == "ls-remote");
        let words = if stopped { STOPPED } else { DENIED };
        let failing = asking_as(&state, &asked, fails, words);
        let first = put_up(&state, &failing, &main, 200).unwrap_err();
        let second = put_up(&state, &failing, &main, 300).unwrap_err();
        let names = names_kept(&state);
        let whens: Vec<_> = names.iter().filter_map(|name| began(name)).collect();
        // Stopped, a name stays until a listing shows it never went
        // up, so with no listing each try adds one.
        let wanted: &[u64] = match (stopped, lists) {
            (true, true) => &[100, 300],
            (_, false) => &[100, 200, 300],
            (false, true) => &[100],
        };
        assert!(
            whens == wanted && names_up(&remote) == [before.clone()],
            "after two pushes that were {}, the remote {}, the names kept are of the runs \
             begun at {whens:?}, not {wanted:?}: up {:?}",
            if stopped {
                "stopped at their bound"
            } else {
                "failed by git"
            },
            if lists {
                "listing its refs"
            } else {
                "listing nothing"
            },
            names_up(&remote)
        );
        let never = !stopped && lists;
        assert!(
            [&first, &second].iter().all(|why| why.contains(words)
                && why.contains("where that repeats") == never
                && why.contains("can never cut") == never),
            "a push {} wasn't said with git's words, or was{} said as one the train can \
             never cut beside where it repeats: {first:?}, {second:?}",
            if never {
                "the remote refused while it listed its refs"
            } else {
                "that was stopped or lost"
            },
            if never { "n't" } else { "" }
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A remote where the train's git may not write, after someone took
// a kept ref away by hand, as the log's own command does: the push
// is refused, the listing lacks the kept name, so one more push is
// sent without it, and that is refused too. The train then cuts
// nothing, and keeps no name, as neither push was stopped and the
// listing read after the second lacks it: kept, a name that never
// went up would send two pushes a try from then on, where a plain
// refusal sends one.
#[test]
fn a_second_push_the_remote_refuses_cuts_nothing_and_keeps_no_name() {
    let (remote, state, main) = cloned("elsewhere-refused-twice");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let gone = put_up(&state, &takes, &main, 100).unwrap();
    git_in(&remote, &["update-ref", "-d", &gone]).unwrap();
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", DENIED);
    for (try_, pushes) in [("first", 2), ("second", 1)] {
        // The train reads the runs said before it pushes, and
        // each push that fails is followed by a listing.
        let reached = ["ls-remote"].repeat(pushes + 1).join(" push ");
        asked.borrow_mut().clear();
        let cut = cut_on_main(&state, &refuses, &[], NOW, &mut yielded::unasked);
        let asks = asked.borrow();
        let verbs: Vec<&str> = asks
            .iter()
            .filter_map(|ask| ask.split(' ').next())
            .collect();
        let said = |why: &str| why.contains(DENIED) && why.contains("can never cut");
        assert!(
            matches!(&cut, Ok(OnMain::Unsaid(why)) if said(why))
                && verbs.join(" ") == format!("fetch rev-parse {reached}"),
            "on its {try_} try, a train whose pushes the remote refused, a kept name gone, \
             cut a candidate, or didn't say the refusal, or didn't ask {pushes} pushes, a \
             listing before the first and after each: {cut:?}, {asks:?}"
        );
        assert!(
            names_kept(&state).is_empty() && names_up(&remote).is_empty(),
            "after its {try_} try a name is kept, or a ref is up, where every push was \
             refused: kept {:?}, up {:?}",
            names_kept(&state),
            names_up(&remote)
        );
    }
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// Where either push of a put was stopped at its bound, its name may
// yet go up, whatever the other came to: it stays kept.
#[test]
fn a_stopped_push_keeps_its_name_though_the_other_push_of_its_put_is_refused() {
    for (first, second) in [(STOPPED, DENIED), (DENIED, STOPPED)] {
        let (remote, state, main) = cloned(&format!("elsewhere-one-stopped-{}", first.len()));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let gone = put_up(&state, &takes, &main, 100).unwrap();
        git_in(&remote, &["update-ref", "-d", &gone]).unwrap();
        let (pushes, checkout) = (Cell::new(0), checkout_in(&state));
        let git = |arguments: &[&str]| {
            if arguments[0] != "push" {
                return git_in(&checkout, arguments);
            }
            pushes.set(pushes.get() + 1);
            let why = if pushes.get() == 1 { first } else { second };
            Err(format!("git push: {why}"))
        };
        let put = put_up(&state, &git, &main, 200);
        let whens: Vec<_> = names_kept(&state)
            .iter()
            .filter_map(|name| began(name))
            .collect();
        assert!(
            matches!(&put, Err(why) if why.contains(second)) && pushes.get() == 2 && whens == [200],
            "a put whose first push ended {first:?} and whose second ended {second:?} didn't \
             give the second's words, or wasn't two pushes, or its name isn't the one kept: \
             {put:?}, {} pushes, kept the runs begun at {whens:?}",
            pushes.get()
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

/// What git says where the link drops before the remote's answer.
const HUNG_UP: &str = "fatal: the remote end hung up unexpectedly";

// A push git itself failed isn't thereby one the remote never took:
// a link that drops once the remote has the push loses its answer,
// and git fails with words of its own, not the bound's. The listing
// that follows fails on the same link as likely as not. Let go
// there, the name left a ref up that no file named and no ride took
// back. So only a listing that lacks it lets a name go: unread, it
// stays kept, and after a second push fails what is up is read once
// more, where a ref found up is this run's, said and kept. Here a
// train keeps two names, one up and one gone, so the first push is
// followed by a second wherever the first listing answers; the
// names kept after are those no listing lacked.
#[test]
fn a_push_taken_whose_answer_was_lost_keeps_its_name_until_a_listing_lacks_it() {
    for (taken, unread) in [(1, 1), (2, 0), (2, 2)] {
        let (remote, state, main) = cloned(&format!("elsewhere-lost-{taken}-{unread}"));
        let asked = RefCell::new(Vec::new());
        let takes = asking(&state, &asked, |_| false);
        let first = put_up(&state, &takes, &main, 100).unwrap();
        let gone = format!("{RUNS}50-0000beef");
        fs::write(folder(&state).join("runs-up"), format!("{first}\n{gone}\n")).unwrap();
        let (pushes, lists, checkout) = (Cell::new(0), Cell::new(0), checkout_in(&state));
        let git = |arguments: &[&str]| {
            let (count, awry) = match arguments[0] {
                "push" => (&pushes, taken),
                "ls-remote" => (&lists, unread),
                _ => return git_in(&checkout, arguments),
            };
            count.set(count.get() + 1);
            match (arguments[0], count.get() == awry) {
                ("ls-remote", false) => return git_in(&checkout, arguments),
                ("push", true) => drop(git_in(&checkout, arguments).unwrap()),
                _ => {}
            }
            Err(format!("git {}: {HUNG_UP}", arguments[0]))
        };
        let put = put_up(&state, &git, &main, 200);
        let (up, names) = (names_up(&remote), names_kept(&state));
        let whens: Vec<_> = up.iter().filter_map(|name| began(name)).collect();
        // Unread, the first listing lets no name go; answered, it
        // lacks the one gone, and the second lacks the first, which
        // the push that put this run's up took away.
        let wanted = match (taken, unread) {
            (1, _) => vec![first, gone],
            (_, 0) => Vec::new(),
            _ => vec![first],
        };
        let wanted: Vec<_> = wanted.into_iter().chain(up.clone()).collect();
        assert!(
            whens == [200] && names == wanted,
            "a push the remote took, number {taken} of its put, its answer lost and listing \
             {unread} unread, left a ref up that no kept name tells of, or kept other names \
             than those no listing lacked: up {up:?}, kept {names:?}, {put:?}"
        );
        assert!(
            put.is_ok() == (unread == 0),
            "a ref a listing showed up after its push failed wasn't said as up, or one no \
             listing showed was: {put:?}"
        );
        let said = follow(&state, &Ended::Otherwise, &takes);
        assert!(
            said.is_none() && names_up(&remote).is_empty() && names_kept(&state).is_empty(),
            "the next way out of a run didn't take that ref back: {said:?}, up {:?}, kept {:?}",
            names_up(&remote),
            names_kept(&state)
        );
        for folder in [&remote, &state] {
            fs::remove_dir_all(folder).unwrap();
        }
    }
}

// A ride begins by taking back what a killed train left, reading
// what is up where its push fails. Where that can't be read either,
// or the push of what the listing showed fails too, nothing says a
// ref is gone: every name that may be up stays kept, said. A ride
// begun while the remote can't be reached would otherwise forget a
// ref that stands there, and no ride after it would take it back.
// What is up is asked for after a push stopped at its bound too,
// which only a ride's beginning does.
#[test]
fn a_rides_beginning_that_cant_take_a_ref_back_keeps_its_name() {
    let (remote, state, main) = cloned("elsewhere-begin-unreached");
    let asked = RefCell::new(Vec::new());
    let takes = asking(&state, &asked, |_| false);
    let up = put_up(&state, &takes, &main, 100).unwrap();
    let never = format!("{RUNS}200-0000beef");
    fs::write(folder(&state).join("runs-up"), format!("{up}\n{never}\n")).unwrap();
    let unreached = asking(&state, &asked, reaches);
    let refuses = asking_as(&state, &asked, |arguments| arguments[0] == "push", DENIED);
    let rows: [(&str, Git, &[&String], &[&str]); 2] = [
        (
            "can't be reached",
            &unreached,
            &[&up, &never],
            &["push", "ls-remote"],
        ),
        (
            "lists its refs and refuses each push",
            &refuses,
            &[&up],
            &["push", "ls-remote", "push"],
        ),
    ];
    for (which, git, wanted, asks) in rows {
        asked.borrow_mut().clear();
        let said = sweep(&state, git).unwrap_or_default();
        let asked = asked.borrow();
        let verbs: Vec<&str> = asked
            .iter()
            .filter_map(|ask| ask.split(' ').next())
            .collect();
        assert!(
            verbs == asks,
            "a ride begun against a remote that {which} didn't ask it {asks:?}: {asked:?}"
        );
        let names = names_kept(&state);
        assert!(
            names.iter().eq(wanted.iter().copied()) && names_up(&remote) == [up.clone()],
            "a ride begun against a remote that {which} kept other names than those that \
             may be up, or took the ref away: kept {names:?}, up {:?}",
            names_up(&remote)
        );
        assert!(
            said.contains(&up),
            "a ride begun against a remote that {which} didn't say the ref it left: {said:?}"
        );
    }
    for folder in [&remote, &state] {
        fs::remove_dir_all(folder).unwrap();
    }
}
