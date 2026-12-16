//! What a count says in words: why the guard stands one down, and the
//! notes an account carries for a class cut short and a root declared
//! twice. That the guard says them, and when, is held by night
//! (`counting_by_night.rs`).

use disk_guard::counting::said::{cut_short, stands_down_for, twice};
use std::path::Path;

/// What the four say, each made here by hand: that a real root is
/// refused with one of them is held where the refusal is made, for a
/// link and a root that isn't there in `pool.rs`, and a pipe and a
/// file mounted from another disk need Btrfs to be met at all.
#[test]
fn what_refuses_a_path_as_none_to_count_through_answers_no_root_and_another_failure_doesnt() {
    use disk_guard::counting::said::{Answer, answer, apart, linked, neither, unfound};
    use std::io::{Error, ErrorKind};
    let path = Path::new("/data/root");
    let gone = unfound(path, Error::from(ErrorKind::NotFound));
    assert_eq!(gone.kind(), ErrorKind::NotFound, "as asked by hand: {gone}");
    for refused in [linked(path), neither(path), apart(path), gone] {
        // What has a night leave the disk to its next root.
        assert_eq!(answer(&refused), Some(Answer::NoRoot), "{refused}");
        let said = refused.to_string();
        assert!(said.starts_with("/data/root "), "it names the path: {said}");
    }
    // Any other failure to take hold of a root is the count's own.
    let denied = unfound(path, Error::from(ErrorKind::PermissionDenied));
    assert_eq!(answer(&denied), None, "{denied}");
    assert_eq!(denied.kind(), ErrorKind::PermissionDenied, "{denied}");
}

#[test]
fn a_count_stands_down_for_the_first_of_a_hold_its_hours_no_spare_power_and_a_full_disk() {
    // Whether a writers' hold stands, whether the count may go on by
    // its hours and that hold, and whether the machine is powered. A
    // hold makes `may` false too, so it is said before the hours are.
    let rows = [
        ((true, false, true), "a writers' hold"),
        ((true, false, false), "a writers' hold"),
        ((true, true, true), "a writers' hold"),
        ((false, false, true), "the end of its hours"),
        ((false, false, false), "the end of its hours"),
        ((false, true, false), "no power to spare"),
        ((false, true, true), "a nearly full disk"),
    ];
    for ((held, may, powered), why) in rows {
        assert_eq!(
            stands_down_for(held, may, powered),
            why,
            "held {held}, may {may}, powered {powered}"
        );
    }
}

#[test]
fn a_class_cut_short_is_noted_once_by_the_name_its_number_has() {
    let names = ["", "home", "trees", "scratch"].map(str::to_owned);
    let said = cut_short(&names, &[3, 1, 3]);
    let opens: Vec<&str> = said
        .iter()
        .map(|note| note.split(" is counted").next().unwrap())
        .collect();
    assert_eq!(
        opens,
        ["some of what home holds", "some of what scratch holds"],
        "each once, by its number"
    );
    let places = disk_guard::places::PLACES.to_string();
    assert!(said[0].contains(&places), "with how many a count names");
    assert_eq!(cut_short(&names, &[]), [""; 0], "none cut short, none said");
}

#[test]
fn a_root_declared_twice_is_noted_as_a_swap_file_or_as_two_classes_root() {
    let root = Path::new("/home/u/swapfile");
    let swap = twice(root, true);
    assert!(
        swap.starts_with("/home/u/swapfile is a swap file"),
        "{swap}"
    );
    assert!(swap.ends_with("declare it in none"), "{swap}");
    let both = twice(root, false);
    let later = "/home/u/swapfile is the root of more than one class, so it is counted \
                 as the later of them by name alone";
    assert!(both.starts_with(later), "{both}");
    assert!(both.ends_with("declare it in one"), "{both}");
}
