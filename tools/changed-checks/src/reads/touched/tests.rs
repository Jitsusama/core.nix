use super::*;

use Touched::{Added, Changed, Input, Removed};

#[test]
fn only_what_git_diff_says_of_a_file_is_read_as_its_change() {
    assert_eq!(
        touched("A\tnew.nix\nM\tsome/old.nix\nD\tgone.nix\nT\tlink\n"),
        Some(vec![
            ("new.nix".to_owned(), Added),
            ("some/old.nix".to_owned(), Changed),
            ("gone.nix".to_owned(), Removed),
            ("link".to_owned(), Removed),
        ]),
        "a change of kind takes away the entry a listing gave"
    );
    assert_eq!(touched(""), Some(Vec::new()), "no change touches nothing");
    assert_eq!(touched("R100\ta\tb\n"), None, "a rename went unsaid");
    assert_eq!(
        touched("U\tboth.nix\n"),
        None,
        "an unmerged file went unsaid"
    );
}

#[test]
fn a_lock_that_moved_inputs_is_touched_as_them_and_one_that_cant_say_whole() {
    let input = format!("/nix/store/{}-source", "a".repeat(32));
    let lock = || (LOCK.to_owned(), Changed);
    let other = ("a.nix".to_owned(), Changed);
    assert_eq!(
        inputs_apart(vec![other.clone(), lock()], || {
            Ok(BTreeSet::from([input.clone()]))
        }),
        Ok(vec![other.clone(), (input, Input)]),
        "the lock wasn't given as the input it moved"
    );
    assert_eq!(
        inputs_apart(vec![lock()], || Err("why".to_owned())),
        Err((vec![lock()], "why".to_owned())),
        "a lock change that reaches every check was dropped, or its cause"
    );
    assert_eq!(
        inputs_apart(vec![other.clone()], || panic!("the lock was read")),
        Ok(vec![other]),
        "an untouched lock was read"
    );
}
