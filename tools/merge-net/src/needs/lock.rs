//! What `needs` makes of a change to the flake's lock: whether it stands
//! among the change's files as the lock, whose area names every VM test,
//! or as the inputs that moved, where `lock-after.txt` lets each move
//! with its VM tests run after the merge.

use std::fs;
use std::path::Path;

use crate::rules::{self, lock};

/// `files` with the lock put back where it was let through but
/// changed-checks couldn't say what moved (`said`), since only that says
/// whether a let-through input reached a machine's initrd; so the lock's
/// area names every VM test, as it did before any lock was let through.
pub(super) fn kept_unsaid(mut files: Vec<String>, moved: bool, said: Option<&str>) -> Vec<String> {
    if moved && said.is_none() {
        println!(
            "({} runs its VM tests first after all: what its inputs moved couldn't be read)",
            lock::LOCK
        );
        files.push(lock::LOCK.to_owned());
        files.sort();
    }
    files
}

/// `files` as `decided` leaves them, reading each file as `merge_base`
/// holds it in the repo at `root`, or as its working copy does, and
/// printing what it says; with whether it let the lock through.
pub(super) fn left(files: Vec<String>, merge_base: &str, root: &Path) -> (Vec<String>, bool) {
    let had_lock = files.iter().any(|file| file == lock::LOCK);
    let (files, said) = decided(
        files,
        |path| crate::git_at(root, &["show", &format!("{merge_base}:{path}")]).ok(),
        // A lock or list that doesn't read lets nothing through: `decided`
        // keeps the lock and says which side couldn't be read.
        |path| fs::read_to_string(root.join(path)).ok(),
    );
    if let Some(said) = said {
        println!("{said}");
    }
    let moved = had_lock && !files.iter().any(|file| file == lock::LOCK);
    (files, moved)
}

/// `files` without the lock file where its change from the merge base,
/// read by `base`, to the working copy, read by `working`, moves only
/// inputs `lock-after.txt` names, since a broken one can't stop a machine
/// booting and the net runs its VM tests after the merge; with a line
/// saying so, or why the lock stays. Each input that moved stands in the
/// lock's place as `rules::lock_of` names it, so an area of must-run.txt
/// can still name the VM tests that input's lock runs first. The list is
/// read from the merge base alone, so a change can't widen the list it is
/// judged by, and a base without it lets nothing through. A lock either
/// side doesn't hold, or that doesn't read, stays.
fn decided(
    files: Vec<String>,
    base: impl Fn(&str) -> Option<String>,
    working: impl Fn(&str) -> Option<String>,
) -> (Vec<String>, Option<String>) {
    if !files.iter().any(|file| file == lock::LOCK) {
        return (files, None);
    }
    let judged = match (
        base(lock::LOCK_AFTER),
        base(lock::LOCK),
        working(lock::LOCK),
    ) {
        (None, _, _) => Err(format!("the merge base holds no {}", lock::LOCK_AFTER)),
        (_, None, _) => Err("it can't be read at the merge base".to_owned()),
        (_, _, None) => Err("it can't be read in the working copy".to_owned()),
        (Some(after), Some(before), Some(now)) => {
            lock::lock_judged(&before, &now, &lock::lock_after(&after))
        }
    };
    match judged {
        Ok(moved) => {
            let mut left: Vec<String> = files
                .into_iter()
                .filter(|file| file != lock::LOCK)
                .chain(moved.iter().map(|input| rules::lock_of(input)))
                .collect();
            left.sort();
            (
                left,
                Some(format!(
                    "({} moves only {}, which lock-after.txt lets move with its VM tests run \
                     after the merge, but for those must-run.txt names for it)",
                    lock::LOCK,
                    moved.join(" ")
                )),
            )
        }
        Err(why) => (
            files,
            Some(format!("({} runs its VM tests first: {why})", lock::LOCK)),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::super::nothing_asked;
    use super::*;

    /// A lock whose root names mycelium and nixpkgs, at the revs given.
    fn lock_at(mycelium: &str, nixpkgs: &str) -> String {
        serde_json::json!({
            "nodes": {
                "root": { "inputs": { "mycelium": "mycelium", "nixpkgs": "nixpkgs" } },
                "mycelium": { "locked": { "rev": mycelium } },
                "nixpkgs": { "locked": { "rev": nixpkgs } },
            },
            "root": "root",
            "version": 7,
        })
        .to_string()
    }

    /// A side of a change holding `lock` and, when given, `after` as its
    /// list.
    fn side(lock: String, after: Option<&str>) -> impl Fn(&str) -> Option<String> {
        let after = after.map(str::to_owned);
        move |path| match path {
            lock::LOCK => Some(lock.clone()),
            lock::LOCK_AFTER => after.clone(),
            _ => None,
        }
    }

    #[test]
    fn a_lock_moving_only_a_listed_input_leaves_the_files() {
        let files = vec![lock::LOCK.to_owned(), "flake.nix".to_owned()];
        let (left, said) = decided(
            files,
            side(lock_at("a", "n"), Some("mycelium\n")),
            side(lock_at("b", "n"), Some("mycelium\n")),
        );
        assert_eq!(
            left,
            vec!["flake.nix".to_owned(), rules::lock_of("mycelium")],
            "the lock isn't replaced by the input that moved"
        );
        assert!(
            said.as_deref()
                .is_some_and(|said| said.contains("moves only mycelium")),
            "it doesn't say the lock was let through: {said:?}"
        );
    }

    #[test]
    fn a_lock_let_through_stands_as_its_input_whatever_its_nodes_key() {
        // #8100's council, F27, F34, F42 and F48: Nix keys the root's
        // mycelium `mycelium_2` once another input locks a mycelium of its
        // own, and the lock then stood as `lock:mycelium_2`, an area no
        // line of must-run.txt names, so it merged with no VM test asked.
        let keyed_apart = |rev: &str| {
            serde_json::json!({
                "nodes": {
                    "root": { "inputs": { "mycelium": "mycelium_2", "tool": "tool" } },
                    "mycelium": { "locked": { "rev": "the tool's own" } },
                    "mycelium_2": { "locked": { "rev": rev } },
                    "tool": { "locked": { "rev": "t" }, "inputs": { "mycelium": "mycelium" } },
                },
                "root": "root",
                "version": 7,
            })
            .to_string()
        };
        let (left, said) = decided(
            vec![lock::LOCK.to_owned()],
            side(keyed_apart("a"), Some("mycelium\n")),
            side(keyed_apart("b"), Some("mycelium\n")),
        );
        assert_eq!(
            left,
            vec![rules::lock_of("mycelium")],
            "a lock let through didn't stand as the input the root names: {said:?}"
        );
        assert!(
            said.as_deref()
                .is_some_and(|said| !said.contains("mycelium_2")),
            "it names the node's key, which no list holds: {said:?}"
        );
    }

    #[test]
    fn a_lock_moving_only_mycelium_still_runs_the_window_test_first() {
        // On 4 December mycelium 966b4e1c merged with every VM test left
        // for the net, which then failed the test of a session moving
        // into its host six runs of six: the window a person types in
        // was redrawn. The lock was reverted an hour and a half on.
        // No input is let through now: the list built in, with its line.
        let line = "an input's lock: lock:mycelium => vm-desktop-moves-keep-their-window";
        let areas = rules::parse(&format!("{}\n{line}\n", rules::built_in())).unwrap();
        let (left, _) = decided(
            vec![lock::LOCK.to_owned()],
            side(lock_at("a", "n"), Some("mycelium\n")),
            side(lock_at("b", "n"), Some("mycelium\n")),
        );
        let window = "vm-desktop-moves-keep-their-window".to_owned();
        let moved = [window.clone(), "vm-desktop-lists-apps".to_owned()];
        let said = format!("changed {window}\nchanged vm-desktop-lists-apps\n");
        let found = rules::first(&areas, &left, Some(&said), Some(&moved));
        assert_eq!(
            found.tests,
            vec![window],
            "a mycelium lock doesn't run the window test alone before it merges"
        );
        // #8100's council, F29 and F33: with no gate's record the answer
        // was the same whatever the lock left. A gate that passed at the
        // head leaves one, and before 4 December `needs` then said no at
        // once, the lock's input touching no area.
        assert!(
            !nothing_asked(
                &[],
                &rules::first(&areas, &left, None, None),
                Some(""),
                true
            ),
            "a mycelium lock with a passed gate's record answered no, its input touching no area"
        );
        assert!(
            nothing_asked(&[], &rules::first(&areas, &[], None, None), Some(""), true),
            "a lock leaving nothing, with a passed gate's record, should still answer no at once"
        );
    }

    #[test]
    fn a_lock_is_judged_by_the_list_its_merge_base_holds() {
        // The change adds nixpkgs to its own list beside a nixpkgs move.
        let files = vec![lock::LOCK.to_owned()];
        let (left, said) = decided(
            files.clone(),
            side(lock_at("a", "n"), Some("mycelium\n")),
            side(lock_at("a", "m"), Some("mycelium\nnixpkgs\n")),
        );
        assert_eq!(
            left, files,
            "a list widened by the change let its lock through"
        );
        assert!(
            said.as_deref().is_some_and(|said| said.contains("nixpkgs")),
            "it doesn't name what kept the lock: {said:?}"
        );
    }

    #[test]
    fn a_merge_base_without_the_list_lets_no_lock_through() {
        let files = vec![lock::LOCK.to_owned()];
        let (left, said) = decided(
            files.clone(),
            side(lock_at("a", "n"), None),
            side(lock_at("b", "n"), Some("mycelium\n")),
        );
        assert_eq!(left, files, "a base with no list let the lock through");
        assert!(
            said.as_deref()
                .is_some_and(|said| said.contains("holds no tools/merge-net/lock-after.txt")),
            "it doesn't say the base lacks the list: {said:?}"
        );
    }

    #[test]
    fn the_list_is_read_from_the_merge_base_not_the_change() {
        // Round 2 of #6039: nothing reached the git read the safety claim
        // rests on, so reading the list from the working copy passed.
        let repo = std::env::temp_dir().join(format!("merge-net-lock-{}", std::process::id()));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(repo.join("tools/merge-net")).unwrap();
        let in_repo = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        in_repo(&["init", "-q", "-b", "main"]);
        fs::write(repo.join(lock::LOCK_AFTER), "mycelium\n").unwrap();
        fs::write(repo.join(lock::LOCK), lock_at("a", "n")).unwrap();
        in_repo(&["add", "."]);
        in_repo(&["commit", "-qm", "base"]);
        let base = in_repo(&["rev-parse", "HEAD"]);
        let files = vec![lock::LOCK.to_owned()];
        // The change commits its widened list, so reading HEAD's list, not
        // the merge base's, would let it through too.
        fs::write(repo.join(lock::LOCK_AFTER), "mycelium\nnixpkgs\n").unwrap();
        fs::write(repo.join(lock::LOCK), lock_at("a", "m")).unwrap();
        in_repo(&["commit", "-qam", "widen"]);
        assert_eq!(
            left(files.clone(), &base, &repo),
            (files.clone(), false),
            "a change widening its own list let its lock through"
        );
        fs::write(repo.join(lock::LOCK), lock_at("b", "n")).unwrap();
        assert_eq!(
            left(files, &base, &repo),
            (vec![rules::lock_of("mycelium")], true),
            "a lock moving only what the merge base lists was kept"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_lock_neither_side_can_read_stays() {
        let files = vec![lock::LOCK.to_owned()];
        let list_only = |path: &str| (path == lock::LOCK_AFTER).then(|| "mycelium\n".to_owned());
        for (base_has_lock, why) in [(false, "at the merge base"), (true, "in the working copy")] {
            let base = side(lock_at("a", "n"), Some("mycelium\n"));
            let working = side(lock_at("b", "n"), Some("mycelium\n"));
            let (left, said) = if base_has_lock {
                decided(files.clone(), base, list_only)
            } else {
                decided(files.clone(), list_only, working)
            };
            assert_eq!(left, files, "a lock missing {why} was let through");
            assert!(
                said.as_deref().is_some_and(|said| said.contains(why)),
                "it doesn't say the lock can't be read {why}: {said:?}"
            );
        }
    }

    #[test]
    fn a_lock_let_through_with_no_gate_record_still_asks_what_moved() {
        // Round 2 of #6039: a lock moving only mycelium, with no passed gate
        // to read, answered no before changed-checks could say whether the
        // example laptop's initrd moved.
        let found = rules::first(&rules::areas(), &[], None, None);
        assert!(
            !nothing_asked(&[], &found, None, true),
            "a let-through lock with no record answered no unasked"
        );
        assert!(
            nothing_asked(&[], &found, Some(""), true),
            "a let-through lock whose gate record named nothing was asked again"
        );
        assert!(
            nothing_asked(&[], &found, None, false),
            "a change touching nothing, with no lock, was asked of changed-checks"
        );
    }

    #[test]
    fn a_let_through_lock_changed_checks_cant_compare_runs_every_vm_test() {
        // Round 3 of #6039: with no record and changed-checks unable to
        // compare, the let-through lock's area was gone and needs answered
        // no, naming no test though it said every one named runs.
        let known = vec!["vm-boot".to_owned(), "vm-desktop".to_owned()];
        let files = kept_unsaid(Vec::new(), true, None);
        let found = rules::first(&rules::areas(), &files, None, Some(&known));
        assert_eq!(
            found.tests, known,
            "a let-through lock nobody could compare ran fewer than every VM test"
        );
        assert!(
            kept_unsaid(Vec::new(), true, Some("")).is_empty(),
            "a let-through lock changed-checks compared was kept"
        );
        assert!(
            kept_unsaid(Vec::new(), false, None).is_empty(),
            "a change with no let-through lock gained one"
        );
    }

    #[test]
    fn a_change_leaving_the_lock_says_nothing_of_it() {
        let files = vec!["flake.nix".to_owned()];
        let (left, said) = decided(files.clone(), |_| None, |_| None);
        assert_eq!((left, said), (files, None));
    }
}
