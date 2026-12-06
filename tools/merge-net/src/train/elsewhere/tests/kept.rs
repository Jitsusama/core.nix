//! The names a train keeps of the refs it put up, held true.

use super::*;

// The names kept are the only word of which refs are this train's
// to take back. A file that can't be read, as one torn by a full
// disk, was taken as empty and then written over with the new name
// alone: every ref it named stood on the remote from then on with
// nothing to take it back. So a file that is there and can't be
// read is left as it is for someone to mend, nothing is put up
// while it can't be, and the train's log is told which file.
#[test]
fn a_file_of_kept_names_that_cant_be_read_is_left_as_it_is_and_nothing_is_put_up() {
    let (remote, state, main) = room("elsewhere-unread-kept");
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
// itself failed never went up, so its name is let go, or each try
// would add a name for a ref that was never there. And a remote
// that lists its refs and refuses the push by its own words is the
// one a train can never cut beside, which its line says, so one
// reading of the log tells that apart from a link that stalls.
#[test]
fn a_name_is_kept_where_its_push_may_have_been_taken_and_let_go_where_it_wasnt() {
    for (stopped, lists) in [(true, true), (false, true), (true, false), (false, false)] {
        let (remote, state, main) = room(&format!("elsewhere-may-{stopped}-{lists}"));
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
            (true, false) => &[100, 200, 300],
            (false, _) => &[100],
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
            [&first, &second]
                .iter()
                .all(|why| why.contains(words) && why.contains("can never cut") == never),
            "a push {} wasn't said with git's words, or was{} said as one the train can \
             never cut beside: {first:?}, {second:?}",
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
