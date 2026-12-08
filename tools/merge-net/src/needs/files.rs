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
//! quotes. They are now read whole, a moved file at both ends, and
//! said as `ready` says a path: a name is the tree's own text, and read
//! whole a line break in one would forge a line of what `needs` says.

use std::path::{Path, PathBuf};

use crate::comments;

/// The files the tree `asked_in` sits in holds changed against
/// `merge_base`, those git doesn't yet track among them, less each Rust
/// file whose change is comments alone, sorted, each once.
pub fn changed(asked_in: &Path, merge_base: &str) -> Result<Vec<String>, String> {
    let top = PathBuf::from(crate::git_at(asked_in, &["rev-parse", "--show-toplevel"])?);
    let git = |arguments: &[&str]| said_at(&top, arguments);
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
    let reaching = comments::reaching(files, |file| {
        git(&["--literal-pathspecs", "diff", merge_base, "--", file]).ok()
    });
    // Asked of git by its own name, said without what a terminal obeys:
    // an area's pattern takes the name in either way, and a name no
    // rule could spell stays one none names.
    let mut said: Vec<String> = reaching
        .iter()
        .map(|name| crate::ready::plainly(name))
        .collect();
    said.sort();
    said.dedup();
    Ok(said)
}

/// What git says at `top`, as it says it: no end trimmed, as
/// `crate::git_at` trims, since a name may begin with a space; and
/// without the asker's pathspec switches, beside any of which git ends
/// at a name asked for literally, which would weigh every Rust file
/// changed in comments alone as code and say nothing. A name that isn't
/// UTF-8 is read with a mark for each byte that isn't: its diff comes
/// back empty, so it stays in.
fn said_at(top: &Path, arguments: &[&str]) -> Result<String, String> {
    let ran = crate::gits::git()
        .arg("-C")
        .arg(top)
        .args(arguments)
        .env_remove("GIT_GLOB_PATHSPECS")
        .env_remove("GIT_NOGLOB_PATHSPECS")
        .env_remove("GIT_ICASE_PATHSPECS")
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    if !ran.status.success() {
        return Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&ran.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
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
        // Council 000048: a Rust file moved, whose two ends each reach
        // the diff asked for by name, and a tracked name git quotes.
        std::fs::write(repo.join("tools/old.rs"), "fn e() {}\n").unwrap();
        std::fs::write(repo.join("tools/caf\u{e9}"), "old\n").unwrap();
        in_repo(&["add", "w", "tools"]);
        in_repo(&["commit", "-qm", "w"]);
        let base = in_repo(&["rev-parse", "HEAD"]);
        std::fs::write(repo.join("tools/kept.rs"), "fn a() { let _ = 1; }\n").unwrap();
        std::fs::write(repo.join("tools/noted.rs"), "// A note.\nfn b() {}\n").unwrap();
        std::fs::write(repo.join("tools/n*.rs"), "// A note.\nfn c() {}\n").unwrap();
        std::fs::write(repo.join("tools/next.rs"), "fn d() { let _ = 1; }\n").unwrap();
        std::fs::write(repo.join("tools/caf\u{e9}"), "new\n").unwrap();
        in_repo(&["mv", "tools/moved", "gone"]);
        in_repo(&["mv", "tools/old.rs", "tools/new.rs"]);
        in_repo(&["commit", "-qam", "changed"]);
        std::fs::write(repo.join("beside"), "new\n").unwrap();
        std::fs::write(repo.join("tools/under"), "new\n").unwrap();
        // The first name git lists, which a read trimmed at its ends
        // would name `lead`, and one whose line break would forge a
        // line of the answer, said as a space.
        std::fs::write(repo.join(" lead"), "new\n").unwrap();
        std::fs::write(repo.join("tools/x\ny"), "new\n").unwrap();
        let at_the_top = changed(&repo, &base).expect("git answers at the top");
        assert_eq!(
            at_the_top,
            [
                " lead",
                "beside",
                "gone",
                "tools/caf\u{e9}",
                "tools/kept.rs",
                "tools/moved",
                "tools/new.rs",
                "tools/next.rs",
                "tools/old.rs",
                "tools/under",
                "tools/x y"
            ],
            "asked at the top, the files aren't the changed and the new, a moved one at \
             both ends, each by its own name with no line break in it, less two changed \
             in comments alone"
        );
        assert_eq!(
            changed(&repo.join("tools"), &base).expect("git answers in a folder under the top"),
            at_the_top,
            "asked in tools/, the files aren't those asked at the top"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }
}
