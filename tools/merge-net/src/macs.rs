//! A Mac's comparisons a gate passed without, read from nix-offload's record
//! of the commit, so `needs` names each with the command that runs it.
//!
//! Since #4824 a gate that passes on Linux also compares a Mac's checks,
//! when the change touches a file they read. A Mac that's away, stops
//! answering, runs past its limit or is kept out by `--lent-only` doesn't
//! hold the merge: the record keeps the comparison as skipped, one line
//! `{dir, skipped, because, at}` whose `skipped` is the run's arguments for
//! the Mac's system. At 13:07 on 15 November one gate kept a skipped line
//! when the Mac ran past 20 minutes, and nothing said so to its owner.
//!
//! A comparison run later at the same commit, by hand or by a gate again,
//! keeps a `run` line with those same arguments beside it, which clears it.
//!
//! The net runs each one itself once a Mac answers. Most skipped lines
//! aren't kept under the head a PR merged at: of 17 in a day on 15
//! November, 4 were, since a gate replayed onto a newer main keeps its
//! record under a commit of its own tree. So `ready`, which reads every
//! record that speaks for the head, marks the head in the net's state,
//! and the net compares the merge of a marked head on a Mac, against its
//! first parent, as a check of its own name. One no Mac compares for a
//! day, or that a Mac took twice and neither run finished, is kept as a
//! `mac-unrun` finding naming its PR, and tried no more.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// The system a Mac's checks are built for.
pub const SYSTEM: &str = "aarch64-darwin";

/// What the check comparing a Mac's checks at a merge is named, before
/// the merge's first parent, which it compares against.
pub const CHECK: &str = "a-macs-checks-since-";

/// The check that compares a Mac's checks at a merge against `base`.
pub fn check(base: &str) -> String {
    format!("{CHECK}{base}")
}

/// The base a Mac's comparison `check` compares against, if it is one.
pub fn base_of(check: &str) -> Option<&str> {
    check.strip_prefix(CHECK).filter(|base| !base.is_empty())
}

/// Mark `head` in `root` as merging with a Mac's comparison skipped,
/// when any of `records`, those that speak for it, keeps one.
///
/// Mac comparisons are held by putting a note in place of the folder, so
/// a head held that way isn't marked and the note's words are the error.
/// On 29 November a hold stood from 17:47, and every ready said only
/// 'File exists (os error 17)'.
pub fn keep(root: &Path, head: &str, records: &[String]) -> std::io::Result<()> {
    if records.iter().all(|record| skipped(record).is_empty()) {
        return Ok(());
    }
    let marks = root.join("macs");
    if marks.is_file() {
        let note = match fs::read_to_string(&marks) {
            Ok(note) => note.trim().to_owned(),
            Err(error) => format!("its note couldn't be read: {error}"),
        };
        return Err(std::io::Error::other(format!(
            "Mac comparisons are held: {note}"
        )));
    }
    fs::create_dir_all(marks)?;
    fs::write(root.join("macs").join(head), "")
}

/// Whether `head` was marked in `root` as merging with a comparison skipped.
pub fn skipped_at(root: &Path, head: &str) -> bool {
    !head.is_empty() && root.join("macs").join(head).is_file()
}

/// Whether a Mac's checks read the file at `path`, from the top of the
/// repository, going by its name alone: what a module gives a Mac or
/// both systems, the checks themselves, what builds a package, a
/// module's own `default.nix`, and the flake, the lists of modules and
/// the `lib` outputs it reads from beside it and its lock. It is the
/// half by name of nix-offload's rule for which changes a gate
/// compares on a Mac (`reads` in
/// `modules/nix-offload/offload/src/changed/mac.rs`), kept in step
/// here by hand, since neither crate builds with the other. A gate
/// whose builder keeps a Mac's checks also counts a file under a
/// folder with a `package.nix` (`read_among` there), which asks the
/// tree at the head and isn't asked here: a round that moved only a
/// package's sources says nothing.
pub fn reads(path: &str) -> bool {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    match name {
        "flake.nix" | "flake.lock" => folder.is_empty(),
        beside if crate::apart::BESIDE_THE_FLAKE.contains(&beside) => folder.is_empty(),
        "darwin.nix" | "system.nix" | "checks.nix" | "home.nix" | "package.nix" => true,
        "default.nix" => folder
            .strip_prefix("modules/")
            .is_some_and(|module| !module.contains('/')),
        _ => false,
    }
}

/// Where the net keeps, under its state, that main moved files a Mac's
/// checks read and the net asked no Mac to compare them: `since`, the
/// base of the first round that found it so; `head` and `files`, the
/// newest such round's head and how many of those files it moved; and
/// `at`. It is there for cadence's card, which doesn't read it yet.
/// Nothing clears it: once a Mac has built its checks at a head, or
/// switched to one, removing the file starts `since` again from the
/// next such round.
pub const UNWEIGHED: &str = "mac-unweighed.json";

/// Keep under `root` that the round from `base` to `head` moved `files`
/// files a Mac's checks read in merges the net asked no Mac to
/// compare, and give where
/// they have stood unweighed since: the first such round's base. None
/// where `head` is kept already, as by a round cut short and taken up
/// again, which says no more of it.
pub fn keep_unweighed(
    root: &Path,
    base: &str,
    head: &str,
    files: usize,
) -> Result<Option<String>, String> {
    let kept = root.join(UNWEIGHED);
    // One never written, or that doesn't read, starts from this round.
    let before = fs::read_to_string(&kept).ok();
    let before: serde_json::Value = before
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    if before["head"] == head {
        return Ok(None);
    }
    let since = before["since"].as_str().unwrap_or(base).to_owned();
    let now = serde_json::json!({
        "since": since, "head": head, "files": files, "at": crate::state::now(),
    });
    crate::whole::write(&kept, &format!("{now}\n"))?;
    Ok(Some(since))
}

/// A Mac's comparison a gate skipped: its arguments, and why.
#[derive(Debug, PartialEq, Eq)]
pub struct Skipped {
    pub arguments: Vec<String>,
    pub because: String,
}

/// Each comparison `record` keeps as skipped that no run with its
/// arguments has passed since, the newest reason for each, oldest first.
pub fn skipped(record: &str) -> Vec<Skipped> {
    let words = |line: &serde_json::Value, key: &str| -> Option<Vec<String>> {
        let words = line[key].as_array()?;
        Some(
            words
                .iter()
                .filter_map(|word| word.as_str().map(str::to_owned))
                .collect(),
        )
    };
    let lines: Vec<serde_json::Value> = record
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter(|line: &serde_json::Value| line["dir"].is_null())
        .collect();
    let ran: Vec<Vec<String>> = lines.iter().filter_map(|line| words(line, "run")).collect();
    let mut skipped: Vec<Skipped> = Vec::new();
    for line in &lines {
        let Some(arguments) = words(line, "skipped") else {
            continue;
        };
        if ran.contains(&arguments) {
            continue;
        }
        let because = line["because"]
            .as_str()
            .unwrap_or("nothing said why")
            .to_owned();
        match skipped.iter_mut().find(|kept| kept.arguments == arguments) {
            Some(kept) => kept.because = because,
            None => skipped.push(Skipped { arguments, because }),
        }
    }
    skipped
}

/// Whether a failed comparison's log, `words`, says no Mac built it: nix
/// refused a check for its platform on a builder that isn't a Mac, and
/// every other failure followed from those refusals. On 26 and 27 November
/// the net's lent-only setting sent its comparisons to Linux lenders, whose
/// 26 to 118 refusals a run failed at least nine main commits' comparisons,
/// and one was blamed on #6763, which changed nothing they build.
pub fn built_off_a_mac(words: &str) -> bool {
    let mut refused = false;
    for line in words.lines().map(str::trim_start) {
        if let Some(error) = line.strip_prefix("error:") {
            let error = error.trim_start();
            if !(error.starts_with("Cannot build ")
                || error.starts_with("Build failed due to failed dependency"))
            {
                return false;
            }
        } else if let Some(reason) = line.strip_prefix("Reason:") {
            let reason = reason.trim();
            if reason == "platform mismatch" {
                refused = true;
            } else if !(reason.ends_with(" dependencies failed.")
                || reason.ends_with(" dependency failed."))
            {
                return false;
            }
        } else if line.starts_with("Current system:") && line.contains(SYSTEM) {
            return false;
        }
    }
    refused
}

/// What `needs` says of the comparisons skipped at `head`, or nothing.
pub fn said(record: &str, head: &str) -> String {
    let mut said = String::new();
    for skipped in skipped(record) {
        let _ = writeln!(
            said,
            "a Mac's checks weren't compared at {head}, since {}: once a Mac answers, run \
             this in a tree at {head}\n  nix-offload there --changed {}",
            skipped.because,
            skipped.arguments.join(" ")
        );
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAC: &str = r#""--build","--no-vm","--base","bbbb","--system","aarch64-darwin""#;
    const LINUX: &str = r#""--build","--no-vm","--base","bbbb","--system","x86_64-linux""#;

    fn skip(arguments: &str, because: &str, at: u64) -> String {
        format!(
            "{{\"at\":{at},\"because\":\"{because}\",\"dir\":null,\"skipped\":[{arguments}]}}\n"
        )
    }

    fn run(arguments: &str) -> String {
        format!("{{\"dir\":null,\"printed\":\"\",\"run\":[{arguments}],\"started\":1}}\n")
    }

    #[test]
    fn what_is_kept_unweighed_keeps_its_first_base_and_starts_again_where_it_doesnt_read() {
        let root = std::env::temp_dir().join(format!("merge-net-unweighed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let kept = || -> serde_json::Value {
            serde_json::from_str(&fs::read_to_string(root.join(UNWEIGHED)).unwrap()).unwrap()
        };
        let first = keep_unweighed(&root, "b1", "h1", 2);
        let again = keep_unweighed(&root, "b1", "h1", 2);
        let later = keep_unweighed(&root, "h1", "h2", 3);
        let (since, head, files) = (
            kept()["since"].clone(),
            kept()["head"].clone(),
            kept()["files"].clone(),
        );
        // Half written, hand edited, or JSON that is no record of it.
        let mut afresh = Vec::new();
        for unread in ["not js", "[]", r#"{"head":"h2"}"#] {
            fs::write(root.join(UNWEIGHED), unread).unwrap();
            afresh.push(keep_unweighed(&root, "b9", "h9", 1));
        }
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            (first, again, later, since, head, files),
            (
                Ok(Some("b1".to_owned())),
                Ok(None),
                Ok(Some("b1".to_owned())),
                serde_json::json!("b1"),
                serde_json::json!("h2"),
                serde_json::json!(3)
            ),
            "what is kept of a Mac's checks standing unweighed lost its first base, or was \
             written again at a head it held"
        );
        assert_eq!(
            afresh,
            vec![Ok(Some("b9".to_owned())); 3],
            "a file that doesn't read as what was kept didn't start again from its round"
        );
    }

    #[test]
    fn a_macs_checks_read_a_file_by_its_name_and_place() {
        let read = [
            "flake.nix",
            "flake.lock",
            "darwin-modules.nix",
            "home-modules.nix",
            "lib-outputs.nix",
            "nixos-modules.nix",
            "modules/zsh/home.nix",
            "modules/zsh/darwin.nix",
            "hosts/a/system.nix",
            "tools/merge-net/checks.nix",
            "tools/merge-net/package.nix",
            "modules/zsh/default.nix",
        ];
        let unread = [
            "modules/zsh/zshrc",
            "modules/zsh/sub/default.nix",
            "modules/default.nix",
            "tools/merge-net/default.nix",
            "docs/flake.nix",
            "templates/flake.lock",
            "docs/home-modules.nix",
            "tests/lib-outputs.nix",
            "modules/zsh/home.nix.md",
            "README.md",
        ];
        assert_eq!(
            (
                read.iter().filter(|path| !reads(path)).collect::<Vec<_>>(),
                unread.iter().filter(|path| reads(path)).collect::<Vec<_>>()
            ),
            (Vec::<&&str>::new(), Vec::<&&str>::new()),
            "a file a Mac's checks read wasn't told as read, or one they don't was"
        );
    }

    #[test]
    fn a_skipped_comparison_is_named_with_why_and_how_to_run_it() {
        let record = [run(LINUX), skip(MAC, "orchard nearby doesn't answer", 2)].concat();
        assert_eq!(
            said(&record, "abcd1234"),
            "a Mac's checks weren't compared at abcd1234, since orchard nearby doesn't \
             answer: once a Mac answers, run this in a tree at abcd1234\n  \
             nix-offload there --changed --build --no-vm --base bbbb --system aarch64-darwin\n",
            "a skipped comparison wasn't named with its reason and the command that runs it"
        );
    }

    #[test]
    fn a_comparison_run_since_at_the_commit_clears_it() {
        let record = [skip(MAC, "away", 2), run(LINUX), run(MAC)].concat();
        assert_eq!(
            skipped(&record),
            Vec::new(),
            "a comparison that passed later at the commit was still named as skipped"
        );
    }

    #[test]
    fn a_skipped_comparison_is_named_once_with_its_newest_reason() {
        let record = [
            skip(MAC, "away", 2),
            skip(MAC, "ran past 20 minutes", 3),
            skip(MAC, "in a tree", 4).replace("\"dir\":null", "\"dir\":\"tools\""),
        ]
        .concat();
        let words: Vec<String> = ["--build", "--no-vm", "--base", "bbbb"]
            .into_iter()
            .chain(["--system", "aarch64-darwin"])
            .map(str::to_owned)
            .collect();
        assert_eq!(
            skipped(&record),
            vec![Skipped {
                arguments: words,
                because: "ran past 20 minutes".to_owned(),
            }],
            "a comparison skipped twice wasn't named once, with its newest reason"
        );
    }

    #[test]
    fn a_comparison_check_gives_back_its_base() {
        assert_eq!(
            base_of(&check("bbbb")),
            Some("bbbb"),
            "a Mac's comparison check didn't give back the base it was named for"
        );
        assert_eq!(
            base_of("vm-boots"),
            None,
            "a VM test was read as a comparison"
        );
    }

    #[test]
    fn a_head_is_marked_only_when_a_record_for_it_skipped() {
        let root = std::env::temp_dir().join(format!("merge-net-macs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        keep(&root, "aaaa", &[run(LINUX), String::new()]).expect("the mark wasn't written");
        keep(&root, "cccc", &[run(LINUX), skip(MAC, "away", 2)]).expect("the mark wasn't written");
        let marked = (skipped_at(&root, "aaaa"), skipped_at(&root, "cccc"));
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            marked,
            (false, true),
            "a head was marked when no record skipped, or unmarked when one did"
        );
    }

    #[test]
    fn a_held_mark_says_the_holds_words() {
        // Not merge-net-held-{pid}, which turn's tests use, since tests run
        // beside each other in the one binary.
        let root = std::env::temp_dir().join(format!("merge-net-held-macs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("the state wasn't made");
        fs::write(root.join("macs"), "held for a reboot\n").expect("the note wasn't written");
        let said = keep(&root, "cccc", &[skip(MAC, "away", 2)]).map_err(|error| error.to_string());
        let kept = fs::read_to_string(root.join("macs")).ok();
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            (said, kept),
            (
                Err("Mac comparisons are held: held for a reboot".to_owned()),
                Some("held for a reboot\n".to_owned())
            ),
            "a held mark didn't say the hold's words, or didn't leave the hold as it was"
        );
    }

    /// A check nix refused on a Linux lender, as 84ec9529's second run
    /// printed it, `current` being the builder's system.
    fn refused_on(current: &str) -> String {
        format!(
            "error: Cannot build '/nix/store/j7qs-checks.drv'.\n       Reason: platform \
             mismatch\n       Required system: 'aarch64-darwin'\n       Current system: \
             '{current}'\nerror: Build failed due to failed dependency\n       Reason: 1 \
             dependency failed.\n"
        )
    }

    #[test]
    fn a_comparison_refused_for_its_platform_was_built_off_a_mac() {
        let linux = refused_on("x86_64-linux");
        assert!(
            built_off_a_mac(&linux),
            "a comparison nix refused on a Linux lender read as one a Mac built"
        );
        let failed = format!("{linux}error: builder for '/nix/store/a-x.drv' failed\n");
        assert!(
            !built_off_a_mac(&failed),
            "a check that failed beside the refusals was read as built off a Mac"
        );
        assert!(
            !built_off_a_mac(&refused_on(SYSTEM)),
            "a refusal on a Mac was read as built off one"
        );
        let other = linux.replace("1 dependency failed.", "out of memory");
        assert!(
            !built_off_a_mac(&other),
            "a failure for another reason beside the refusals was read as built off a Mac"
        );
        let many = format!(
            "{linux}{}",
            linux.replace("1 dependency failed.", "3 dependencies failed.")
        );
        assert!(
            built_off_a_mac(&many),
            "many refusals, some failing several dependencies, weren't read as built off a Mac"
        );
        assert!(
            !built_off_a_mac("error: Build failed due to failed dependency\n"),
            "a failure with no refusal was read as built off a Mac"
        );
    }

    #[test]
    fn a_record_with_nothing_skipped_says_nothing() {
        assert_eq!(
            said(&run(LINUX), "abcd1234"),
            "",
            "a record with nothing skipped named a Mac's comparison"
        );
    }
}
