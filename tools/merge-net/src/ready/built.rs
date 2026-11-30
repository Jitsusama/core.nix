//! `merge-net built`, on a branch: the record that a machine's system was
//! built with the change at its head, which `ready` asks for before a
//! change merges whose build takes a builder past half an hour.
//!
//! On 26 November #6748's kernel held every switch from 17:14 to about
//! 22:15, since each main after it compiled the kernel again before a
//! machine could take it. Velocity's ruling that day has such a change
//! merge, alone or by train, only once a machine's system with it has been
//! built on a builder, so the compile is paid before main holds it. Which
//! changes those are is `must-run.txt`'s `system` areas: the example
//! machines' kernel and Qt, by their derivations, so a kernel patch, a
//! nixpkgs bump and an overlay under every package each count.
//!
//! Core names no machine, so it builds none: the machine repository's own
//! command builds its system with core at the head, on a builder, and
//! `merge-net built DRV` records the derivation it built under the head, in
//! `built/` under the net's state folder, `{at, drv}`, once the system's
//! outputs are in this machine's store, so an evaluation alone proves
//! nothing. A record speaks for its own head alone, unlike a pass: a
//! rebase onto a main that moved nixpkgs keeps the change's patch but
//! changes the kernel it builds, which no one has built yet.
//!
//! The record is the caller's word that `DRV` is its machine's system
//! evaluated with core at the head: `built` checks the derivation is a
//! system and was built, not which commit it was evaluated from.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use crate::state::{self, short};
use crate::{gated, git, rules};

/// Record that the system `drv` was built with the change at the branch's
/// head.
pub fn built(drv: &str) -> Result<ExitCode, String> {
    // A tree with edits holds what the head doesn't, so a build of it
    // speaks for no commit.
    if !git(&["status", "--porcelain"])?.is_empty() {
        return Err(
            "the tree has changes the head doesn't hold, so a system built from it speaks \
             for no commit; commit them, build again, and record that"
                .to_owned(),
        );
    }
    let head = git(&["rev-parse", "HEAD"])?;
    let drv = said_drv(drv, &outputs_here)?;
    let root = state::State::from_env().root;
    keep(&root, &head, &drv, state::now())
        .map_err(|error| format!("{drv} wasn't recorded in {}: {error}", root.display()))?;
    println!(
        "built: {} has a machine's system built with it, {drv}",
        short(&head)
    );
    Ok(ExitCode::SUCCESS)
}

/// Whether every output of `drv` is in this machine's store, so the
/// system was built, or fetched once built, rather than only evaluated,
/// which leaves the derivation alone.
fn outputs_here(drv: &str) -> bool {
    let Ok(asked) = std::process::Command::new("nix-store")
        .args(["--query", "--outputs", drv])
        .output()
    else {
        return false;
    };
    let said = String::from_utf8_lossy(&asked.stdout);
    let outputs: Vec<&str> = said.lines().filter(|line| !line.is_empty()).collect();
    asked.status.success()
        && !outputs.is_empty()
        && std::process::Command::new("nix-store")
            .arg("--check-validity")
            .args(&outputs)
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
}

/// `drv` as a system's derivation, whose outputs `built` says are in the
/// store, or why it isn't one.
fn said_drv(drv: &str, built: &dyn Fn(&str) -> bool) -> Result<String, String> {
    let name = drv
        .strip_prefix("/nix/store/")
        .filter(|name| !name.contains('/'))
        .and_then(|name| name.strip_suffix(".drv"))
        .ok_or_else(|| format!("{drv} isn't a derivation in /nix/store"))?;
    // Named past its hash, so a system's parts, such as system-path or
    // system-units, aren't taken for the system.
    let named = name.split_once('-').map_or("", |(_, named)| named);
    if !named.starts_with("nixos-system-") && !named.starts_with("darwin-system-") {
        return Err(format!(
            "{drv} isn't a machine's system, whose derivation is named for it, as \
             nixos-system-NAME or darwin-system-NAME is"
        ));
    }
    if !built(drv) {
        return Err(format!(
            "{drv}'s system isn't in this machine's store, so it was evaluated but not built \
             here; fetch its outputs from the builder that built it, or build it, and record \
             it again"
        ));
    }
    Ok(drv.to_owned())
}

/// Keep, under `root`, that `drv` was built with `head` at `at`.
fn keep(root: &Path, head: &str, drv: &str, at: u64) -> std::io::Result<()> {
    let folder = root.join("built");
    fs::create_dir_all(&folder)?;
    let said = serde_json::json!({ "at": at, "drv": drv });
    fs::write(folder.join(head), format!("{said}\n"))
}

/// The derivation kept under `root` as built with `head`.
fn recorded(root: &Path, head: &str) -> Option<String> {
    // No record, or one that can't be read, only means the system is
    // built again, which costs a build and never passes a change unbuilt.
    let text = fs::read_to_string(root.join("built").join(head)).ok()?;
    let said: serde_json::Value = serde_json::from_str(&text).ok()?;
    said["drv"].as_str().map(str::to_owned)
}

/// The `system` areas a change moves, by what a pass speaking for it
/// named as moved, from each of `records`, nix-offload's records of its
/// passes, and the change's `files`.
pub fn needed(records: &[String], files: &[String]) -> Vec<String> {
    let areas = rules::areas();
    let mut needed: Vec<String> = records
        .iter()
        .filter_map(|record| gated::named(record, "", crate::SYSTEM, &|_| true))
        .flat_map(|said| rules::first(&areas, files, Some(&said), None).system)
        .collect();
    needed.sort();
    needed.dedup();
    needed
}

/// Why a change that moves `needed` may not merge onto `main` yet, when no
/// system was recorded built with it at `head`, or main moved `flake.lock`
/// since `head`'s base, or `None` when it may.
pub fn refused(needed: &[String], head: &str, main: &str) -> Option<String> {
    if needed.is_empty() {
        return None;
    }
    let moved = lock_moved(head, main);
    refused_in(&state::State::from_env().root, needed, head, moved)
}

/// Whether `main` moved `flake.lock` since its merge base with `head`. A
/// system built at a head behind such a main builds an older nixpkgs than
/// the merge holds, so the merge compiles a kernel nobody built, as the
/// round on #6990 found. Main's moves are asked, not the change's against
/// main, since a change may bump the lock itself. When git can't say, the
/// lock counts as moved, which only asks for the system to be built again.
fn lock_moved(head: &str, main: &str) -> bool {
    let Ok(base) = git(&["merge-base", main, head]) else {
        return true;
    };
    !git(&["diff", "--name-only", base.trim(), main, "--", "flake.lock"])
        .is_ok_and(|moved| moved.trim().is_empty())
}

fn refused_in(root: &Path, needed: &[String], head: &str, lock_moved: bool) -> Option<String> {
    if needed.is_empty() {
        return None;
    }
    if recorded(root, head).is_some() {
        return lock_moved.then(|| {
            format!(
                "main moved flake.lock since {}'s base, so the system recorded built with it \
                 holds an older nixpkgs than its merge would; rebase it onto main, build a \
                 machine's system with it again, run merge-net built DRV, and merge again",
                short(head)
            )
        });
    }
    Some(format!(
        "{} moves {}, which takes a builder past half an hour to build, and no machine's \
         system was recorded built with it; build one with the change on a builder, run \
         merge-net built DRV on the branch with the system's derivation, and merge again",
        short(head),
        needed.join(" and ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRV: &str = "/nix/store/0123abcd-nixos-system-skiff-26.05.drv";

    /// A state folder of the test's own, emptied first.
    fn root(name: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("merge-net-built-{name}-{}", std::process::id()));
        let _gone = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn only_a_machines_system_in_the_store_is_recorded() {
        let there = |_: &str| true;
        assert_eq!(said_drv(DRV, &there), Ok(DRV.to_owned()));
        assert!(
            said_drv("/nix/store/0123abcd-linux-7.3.4.drv", &there).is_err(),
            "a kernel's derivation was taken for a system's"
        );
        assert!(
            said_drv("/nix/store/0123abcd-system-path.drv", &there).is_err(),
            "a system's part was taken for a system"
        );
        assert!(
            said_drv("/nix/store/0123abcd-etc-darwin-system-x.drv", &there).is_err(),
            "a derivation naming a system past its own name was taken for one"
        );
        assert_eq!(
            said_drv("/nix/store/0123abcd-darwin-system-26.05.drv", &there),
            Ok("/nix/store/0123abcd-darwin-system-26.05.drv".to_owned()),
            "a Mac's system wasn't taken"
        );
        assert!(
            said_drv("/tmp/0123abcd-nixos-system-skiff.drv", &there).is_err(),
            "a derivation outside the store was taken"
        );
        assert!(
            said_drv("/nix/store/0123abcd-nixos-system-skiff", &there).is_err(),
            "an output was taken for a derivation"
        );
        assert!(
            said_drv(DRV, &|_| false).is_err(),
            "a system evaluated but never built was taken"
        );
    }

    #[test]
    fn a_change_moving_a_long_build_waits_for_a_system_built_with_it() {
        let root = root("waits");
        let needed = vec!["long builds".to_owned()];
        let refused = refused_in(&root, &needed, "c2", false);
        assert!(
            refused
                .as_deref()
                .is_some_and(|why| why.contains("long builds") && why.contains("merge-net built")),
            "a kernel change with no system built was let merge: {refused:?}"
        );
        keep(&root, "c1", DRV, 7).expect("the record is kept");
        assert!(
            refused_in(&root, &needed, "c2", false).is_some(),
            "a system built before a rebase spoke for the rebased head"
        );
        keep(&root, "c2", DRV, 8).expect("the record is kept");
        assert_eq!(
            refused_in(&root, &needed, "c2", false),
            None,
            "a system built at the head didn't speak for it"
        );
        assert!(
            refused_in(&root, &needed, "c2", true)
                .is_some_and(|why| why.contains("flake.lock") && why.contains("rebase")),
            "a system built behind a main that moved nixpkgs spoke for the merge"
        );
        assert_eq!(
            refused_in(&root, &needed, "c3", false),
            Some(
                "c3 moves long builds, which takes a builder past half an hour to build, and \
                 no machine's system was recorded built with it; build one with the change on \
                 a builder, run merge-net built DRV on the branch with the system's \
                 derivation, and merge again"
                    .to_owned()
            ),
            "a system built with another change spoke for this one"
        );
        assert_eq!(
            refused_in(&root, &[], "c3", true),
            None,
            "a change moving no long build was held"
        );
        let _gone = fs::remove_dir_all(&root);
    }

    #[test]
    fn what_a_pass_named_says_which_long_builds_a_change_moves() {
        let record = |printed: &str| {
            format!(
                "{}\n",
                serde_json::json!({"dir": null, "printed": printed, "run": ["--base", "m"]})
            )
        };
        let files = vec!["hardware/a/kernel/local.nix".to_owned()];
        assert_eq!(
            needed(
                &[record(
                    "changed  example-laptop\nchanged  example-laptop-kernel\n"
                )],
                &files
            ),
            vec!["long builds".to_owned()],
            "a pass that moved the kernel wasn't read as a long build"
        );
        assert!(
            needed(&[record("changed  example-laptop\n")], &files).is_empty(),
            "a pass that moved no kernel was read as a long build"
        );
        assert!(
            needed(&[], &files).is_empty(),
            "with no pass to read, a long build was guessed"
        );
    }
}
