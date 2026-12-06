//! Building the checks on the builder nix-offload lends, by sending it a
//! command rather than paths.
//!
//! The build hook builds a check's inputs here and copies each up, and a
//! VM test took 1025 s that way against 60 s here, nearly all of it the
//! upload. So the builder is given a command naming a commit origin has,
//! and it fetches the commit and every input, evaluates and builds there.
//! Only the command goes up, and the log comes down; evaluation, the
//! heaviest part of a check here, leaves this machine too.
//!
//! `nix-offload there` sends it, since nix-offload owns how its builder is
//! reached; a machine that lends a builder has it, since the module that
//! writes the store file installs it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::quarantine;

/// How a build there ended, and what it sent the builder.
pub struct Sent {
    pub passed: bool,
    /// Whether it ran on the builder, rather than here when none answered.
    pub there: bool,
    /// What ssh sent, as nix-offload journalled it.
    pub bytes: Option<u64>,
    /// The subtests its log said failed.
    pub failed: BTreeSet<String>,
    /// Whether it is taken as failed in a build that can't be held to
    /// what the run compared, which one of a published commit never
    /// is: no test of such a log is a known failure of its check.
    pub uncompared: bool,
}

/// Whether a builder is lent: the first line of `store` in nix-offload's
/// folder names an ssh store while one stands.
pub fn lent(offload: &Path) -> bool {
    fs::read_to_string(offload.join("store")).is_ok_and(|named| {
        named
            .lines()
            .next()
            .is_some_and(|line| line.starts_with("ssh-ng://") || line.starts_with("ssh://"))
    })
}

/// The flake a builder fetches a commit from origin's URL by: GitHub's
/// archive where origin is there, since it needs no git and no API, and
/// otherwise git over the URL.
pub fn fetched(url: &str, commit: &str) -> String {
    let on_github = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("git@github.com:"))
        .or_else(|| url.strip_prefix("ssh://git@github.com/"));
    if let Some(path) = on_github {
        let path = path.trim_end_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        return format!("github:{path}/{commit}");
    }
    if url.contains("://") {
        format!("git+{url}?rev={commit}")
    } else {
        // git's short form, `user@host:path`, is ssh.
        let (host, path) = url.split_once(':').unwrap_or((url, ""));
        format!("git+ssh://{host}/{path}?rev={commit}")
    }
}

/// Build `checks` of `flake` for `system` with `nix-offload there`, its
/// log coming here as it goes, and read what it journalled in `journal`.
pub fn build(flake: &str, system: &str, checks: &[&str], journal: &Path) -> Result<Sent, String> {
    eprintln!("changed-checks: building on the lent builder, {flake}");
    let attributes: Vec<String> = checks
        .iter()
        .map(|check| format!("checks.{system}.{check}"))
        .collect();
    let (status, failed) = quarantine::heard(
        Command::new("nix-offload")
            .args(["there", "-L", "--keep-going", flake])
            .args(&attributes),
    )
    .map_err(|error| format!("running nix-offload: {error}"))?;
    // It refuses what it can't read as 64, its usage's status, which no
    // build gives; one older than `there` refuses it so. One whose builder
    // went before it took the build builds nothing, as 75.
    match status.code() {
        Some(USAGE) => return Err("nix-offload couldn't take the build there".to_owned()),
        Some(UNSENT) => return Err("no builder took the build there".to_owned()),
        _ => {}
    }
    let noted = fs::read_to_string(journal)
        .ok()
        .and_then(|journal| last_of(&journal, flake, &attributes));
    Ok(Sent {
        passed: status.success(),
        there: noted.as_ref().is_some_and(|line| line["on"].is_string()),
        bytes: noted.and_then(|line| line["sent"].as_u64()),
        failed,
        uncompared: false,
    })
}

/// The status nix-offload refuses its arguments with.
const USAGE: i32 = 64;

/// The status nix-offload builds nothing with when no builder took it.
const UNSENT: i32 = 75;

/// The journal's last line for a build of `attributes` of `flake`. The
/// checks main quarantines are built beside each other from one flake, so
/// a line is known for its build by what it built too: some of its
/// attributes and none other, since nix-offload journals a build it splits
/// a line a part, and those already passed a line of their own, while
/// builds beside each other name none in common. One from a nix-offload
/// that doesn't journal attributes is known by its flake alone.
fn last_of(journal: &str, flake: &str, attributes: &[String]) -> Option<serde_json::Value> {
    journal.lines().rev().find_map(|line| {
        serde_json::from_str::<serde_json::Value>(line)
            .ok()
            .filter(|line| line["flake"] == flake)
            .filter(|line| {
                line.get("attributes").is_none_or(|said| {
                    said.as_array().is_some_and(|said| {
                        !said.is_empty()
                            && said.iter().all(|one| {
                                one.as_str()
                                    .is_some_and(|one| attributes.iter().any(|a| a == one))
                            })
                    })
                })
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_builder_is_lent_while_the_store_names_an_ssh_store() {
        let folder = crate::scratch::Scratch::new("there-lent");
        fs::create_dir_all(&folder).expect("a folder");
        assert!(!lent(&folder), "a builder was lent with no store named");
        fs::write(folder.join("store"), "").expect("written");
        assert!(!lent(&folder), "a builder was lent with an empty store");
        fs::write(folder.join("store"), "ssh-ng://far?ssh-key=/k\n").expect("written");
        assert!(lent(&folder), "an ssh store didn't lend the builder");
    }

    #[test]
    fn a_commit_is_fetched_from_githubs_archive_or_else_by_git() {
        let commit = "fedcba98";
        for url in [
            "https://github.com/someone/thing.git",
            "https://github.com/someone/thing",
            "git@github.com:someone/thing.git",
            "ssh://git@github.com/someone/thing.git",
        ] {
            assert_eq!(
                fetched(url, commit),
                "github:someone/thing/fedcba98",
                "{url}"
            );
        }
        assert_eq!(
            fetched("https://git.example/thing.git", commit),
            "git+https://git.example/thing.git?rev=fedcba98"
        );
        assert_eq!(
            fetched("me@git.example:thing.git", commit),
            "git+ssh://me@git.example/thing.git?rev=fedcba98"
        );
    }

    #[test]
    fn what_was_sent_is_read_from_the_last_build_of_the_flake() {
        let journal = [
            r#"{"flake":"github:o/r/a","on":"far","sent":1}"#,
            r#"{"flake":"github:o/r/b","on":"far","sent":2}"#,
            r#"{"flake":"github:o/r/a","on":"far","sent":3}"#,
        ]
        .join("\n");
        assert_eq!(
            last_of(&journal, "github:o/r/a", &[]).expect("found")["sent"],
            3
        );
        assert_eq!(
            last_of(&journal, "github:o/r/c", &[]),
            None,
            "a flake never built was found in the journal"
        );
    }

    #[test]
    fn of_builds_of_one_flake_beside_each_other_each_reads_its_own_line() {
        let journal = [
            r#"{"flake":"github:o/r/a","attributes":["checks.x.p"],"on":"far","sent":1}"#,
            r#"{"flake":"github:o/r/a","attributes":["checks.x.q"],"on":"far","sent":2}"#,
        ]
        .join("\n");
        let read = |check: &str| last_of(&journal, "github:o/r/a", &[check.to_owned()]);
        assert_eq!(
            read("checks.x.p").expect("found")["sent"],
            1,
            "p's build read the line of q's, journalled after it"
        );
        assert_eq!(read("checks.x.q").expect("found")["sent"], 2);
        assert_eq!(
            read("checks.x.r"),
            None,
            "a build that journalled nothing read another's line"
        );
    }

    #[test]
    fn a_build_journalled_a_part_a_line_reads_its_last_part() {
        let journal = [
            r#"{"flake":"github:o/r/a","attributes":["checks.x.p"],"on":"far","sent":1}"#,
            r#"{"flake":"github:o/r/a","attributes":["checks.x.q"],"on":"far","sent":2}"#,
            r#"{"flake":"github:o/r/a","attributes":["checks.x.r"],"on":"far","sent":3}"#,
        ]
        .join("\n");
        let asked = ["checks.x.p".to_owned(), "checks.x.q".to_owned()];
        assert_eq!(
            last_of(&journal, "github:o/r/a", &asked).expect("found")["sent"],
            2,
            "a split build lost its parts' lines, or read a line of another's"
        );
    }
}
