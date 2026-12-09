//! Which lock main moved feeds the build of one crate alone, so that
//! a kept weighing stands through it where that crate is far from the
//! change.
//!
//! Every lock main moved ended a kept weighing's say until 9 December,
//! so after #9070 moved modules/cadence/Cargo.lock each ask of `ready`
//! built a stale head's named checks again, for changes to QML files
//! no crate reads.
//!
//! A crate's check is built from the lock beside its manifest. That
//! lock is the crate's own file, and the crate's reach already says
//! whether the crate is beside the change's (`weighed.rs`). A
//! workspace's lock is in no crate and feeds each crate under it, so
//! it counts whichever of them is beside the change's; so does a lock
//! with no manifest beside it, one whose manifest git couldn't show,
//! and one named otherwise. A check that reads a far crate through
//! nix alone was never seen by a crate's reach, for the crate's source
//! as for its lock.

/// Whether `file`, a lock main moved, is one crate's own: it is named
/// `Cargo.lock` and the manifest beside it, read with `manifest`, is a
/// package's and no workspace's.
pub fn one_crates(file: &str, manifest: &dyn Fn(&str) -> Option<String>) -> bool {
    let Some(folder) = file.strip_suffix("Cargo.lock") else {
        return false;
    };
    if !(folder.is_empty() || folder.ends_with('/')) {
        return false;
    }
    manifest(&format!("{folder}Cargo.toml")).is_some_and(|text| {
        let heads = |head: &str| text.lines().any(|line| line.trim_start().starts_with(head));
        heads("[package]") && !heads("[workspace")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn a_lock_is_one_crates_own_only_beside_a_packages_manifest_that_is_no_workspaces() {
        let beside = |text: &'static str| move |_: &str| Some(text.to_owned());
        let own = [
            one_crates("c/Cargo.lock", &beside("[package]\nname = \"c\"\n")),
            one_crates("Cargo.lock", &beside("  [package]\n")),
            one_crates("c/Cargo.lock", &beside("[workspace]\nmembers = [\"m\"]\n")),
            one_crates(
                "c/Cargo.lock",
                &beside("[package]\n[workspace.dependencies]\n"),
            ),
            one_crates("c/Cargo.lock", &beside("")),
            one_crates("c/Cargo.lock", &|_| None),
            one_crates("c/Cargo.LOCK", &beside("[package]\n")),
            one_crates("c/flake.lock", &beside("[package]\n")),
            one_crates("c/myCargo.lock", &beside("[package]\n")),
        ];
        assert_eq!(
            own,
            [true, true, false, false, false, false, false, false, false],
            "a workspace's lock, one with no package's manifest beside it, one git \
             couldn't show the manifest of, or one named otherwise was taken for one \
             crate's own, or a crate's own lock wasn't"
        );
        let asked = RefCell::new(Vec::new());
        let names = |file: &str| {
            asked.borrow_mut().push(file.to_owned());
            None
        };
        let _ = [
            one_crates("c/Cargo.lock", &names),
            one_crates("Cargo.lock", &names),
        ];
        assert_eq!(
            asked.into_inner(),
            ["c/Cargo.toml", "Cargo.toml"],
            "the manifest read for a lock wasn't the one beside it"
        );
    }
}
