//! The files a change touches, as `needs` weighs them, each named from
//! the repository's top wherever `needs` was asked.
//!
//! Until 8 December two of the three reads were cut to the folder asked
//! in. `git ls-files --others` lists only what sits under that folder,
//! named from it, so asked in `tools/` a new file elsewhere went unseen
//! and one under it was weighed by a path no rule or owner knows. And
//! each file's diff was asked for by its name from the top, read as a
//! path from that folder: it came back empty, which
//! `comments::reaching` keeps, so a Rust file whose change was comments
//! alone was weighed as code. Asked at the top, as the gates ask, all
//! three agreed. So every read here runs at the top, rather than by a
//! pathspec anchored there, which the asker's environment can switch
//! off.
//!
//! The names were read as git prints them for a person, too: a file
//! moved was named only where it went, so one moved out of an area left
//! that area's tests unasked, and a name git quotes was weighed in its
//! quotes. They are now read whole, a moved file at both ends.

use std::path::{Path, PathBuf};

use crate::comments;

/// The files the tree `asked_in` sits in holds changed against
/// `merge_base`, those git doesn't yet track among them, less each Rust
/// file whose change is comments alone, sorted, each once.
pub fn changed(asked_in: &Path, merge_base: &str) -> Result<Vec<String>, String> {
    let top = PathBuf::from(crate::git_at(asked_in, &["rev-parse", "--show-toplevel"])?);
    let git = |arguments: &[&str]| crate::git_at(&top, arguments);
    let moved = git(&["diff", "--name-only", "--no-renames", "-z", merge_base])?;
    let untracked = git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let mut files: Vec<String> = moved
        .split('\0')
        .chain(untracked.split('\0'))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    // A diff git can't give leaves its file in, as `reaching` has it.
    Ok(comments::reaching(files, |file| {
        git(&["--literal-pathspecs", "diff", merge_base, "--", file]).ok()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asked_in_a_folder_under_the_top_the_files_are_those_asked_at_the_top() {
        // 4DSSED's finding of 8 December: in `tools/` a new file beside
        // the top went unseen, one under it was named from `tools/`, and
        // a Rust file changed in its comments alone was weighed as code.
        let repo = std::env::temp_dir().join(format!("merge-net-files-{}", std::process::id()));
        // Left by a run that ended before removing it, or never there.
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(repo.join("tools")).unwrap();
        let in_repo = |arguments: &[&str]| crate::tests::git_in(&repo, arguments);
        in_repo(&["init", "-q", "-b", "main"]);
        std::fs::write(repo.join("w"), "a\n").unwrap();
        std::fs::write(repo.join("tools/kept.rs"), "fn a() {}\n").unwrap();
        std::fs::write(repo.join("tools/noted.rs"), "fn b() {}\n").unwrap();
        // A name that as a pattern takes in `noted.rs` and `next.rs`.
        std::fs::write(repo.join("tools/n*.rs"), "fn c() {}\n").unwrap();
        std::fs::write(repo.join("tools/next.rs"), "fn d() {}\n").unwrap();
        std::fs::write(repo.join("tools/moved"), "moved\n").unwrap();
        in_repo(&["add", "w", "tools"]);
        in_repo(&["commit", "-qm", "w"]);
        let base = in_repo(&["rev-parse", "HEAD"]);
        std::fs::write(repo.join("tools/kept.rs"), "fn a() { let _ = 1; }\n").unwrap();
        std::fs::write(repo.join("tools/noted.rs"), "// A note.\nfn b() {}\n").unwrap();
        std::fs::write(repo.join("tools/n*.rs"), "// A note.\nfn c() {}\n").unwrap();
        std::fs::write(repo.join("tools/next.rs"), "fn d() { let _ = 1; }\n").unwrap();
        in_repo(&["mv", "tools/moved", "gone"]);
        in_repo(&["commit", "-qam", "changed"]);
        std::fs::write(repo.join("beside"), "new\n").unwrap();
        std::fs::write(repo.join("tools/under"), "new\n").unwrap();
        std::fs::write(repo.join("tools/caf\u{e9}"), "new\n").unwrap();
        let at_the_top = changed(&repo, &base).expect("git answers at the top");
        assert_eq!(
            at_the_top,
            [
                "beside",
                "gone",
                "tools/caf\u{e9}",
                "tools/kept.rs",
                "tools/moved",
                "tools/next.rs",
                "tools/under"
            ],
            "asked at the top, the files aren't the changed and the new, a moved one at \
             both ends, each by its own name, less two changed in comments alone"
        );
        assert_eq!(
            changed(&repo.join("tools"), &base).expect("git answers in a folder under the top"),
            at_the_top,
            "asked in tools/, the files aren't those asked at the top"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
