//! The secret scan: gitleaks over the records new or changed since the last
//! backup, and the versions a person read and cleared by hand. What a scan
//! said is kept, so no run scans the same thing twice (scanned.rs).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{Doing, Error, Result};
use crate::records::Record;
use crate::run::Tools;
use crate::scratch::Scratch;
use crate::text;

/// gitleaks' own rules, less the false positives quest records carry.
const SCAN_RULES: &[u8] = include_bytes!("../gitleaks.toml");

/// How many threads gitleaks is given, where the environment names no
/// count. It takes one for every core otherwise, and the threads it has
/// no work for cost processor all the same: over 22 MB of records on a
/// machine of 48 cores a scan took 15.9 s of it with all of them and 10.8
/// with one, two or four, finding the same. One rather than four, since
/// the hourly unit lets a run take one core's worth, and held to one core
/// a scan of 19 MB took 3.8 and 4.0 s with one thread and 4.3 and 4.8
/// with four: more threads only shorten a run nobody waits for.
const SCAN_THREADS: &str = "1";

/// The variable gitleaks, a Go program, reads its count of threads from.
const THREADS: &str = "GOMAXPROCS";

/// Something gitleaks found: the record it is in, by backup path, the rule
/// that found it, and the lines of the record the finding runs over, the
/// first of a record being 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub path: String,
    pub rule: String,
    pub first_line: u64,
    pub last_line: u64,
}

/// Which gitleaks, which rules and which build of this program a scan is
/// made by, or None where gitleaks can't be asked or the program can't
/// tell which build it is: what one scan said holds for another only
/// where all three are the same. The build, since it is the build that
/// lays a scan out, tells gitleaks how to make it and reads what it
/// found: a fault in any of those, once mended, has everything the fault
/// passed scanned again.
pub fn scanner(tools: &Tools, build: Option<&str>) -> Option<String> {
    let version = tools.tool("gitleaks").arg("version").text().ok()?;
    Some(format!(
        "gitleaks {} with rules {:x}, as build {} makes a scan",
        text::strip(&version),
        Sha256::digest(SCAN_RULES),
        build?
    ))
}

/// What gitleaks finds in the records. They're laid out under their backup
/// paths so a finding names the record it came from.
pub fn find_secrets(tools: &Tools, records: &BTreeMap<&str, &Record>) -> Result<Vec<Finding>> {
    if records.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = Scratch::new()?;
    let root = fs::canonicalize(scratch.path())
        .doing(|| format!("reading {}", scratch.path().display()))?;
    let staged = root.join("records");
    for (path, record) in records {
        let target = staged.join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
        }
        fs::write(&target, record.contents()?).doing(|| format!("writing {}", target.display()))?;
    }
    let rules = root.join("gitleaks.toml");
    fs::write(&rules, SCAN_RULES).doing(|| format!("writing {}", rules.display()))?;
    let report = root.join("report.json");
    let gitleaks = tools.tool("gitleaks");
    let gitleaks = if std::env::var_os(THREADS).is_some() {
        gitleaks
    } else {
        gitleaks.env(THREADS, SCAN_THREADS)
    };
    gitleaks
        .arg("dir")
        .arg(&staged)
        .arg("--config")
        .arg(&rules)
        .args([
            "--no-banner",
            "--redact",
            "--log-level",
            "error",
            "--report-format",
            "json",
        ])
        .arg("--report-path")
        .arg(&report)
        .args(["--exit-code", "0"])
        .output()?;
    findings(&report, &staged)
}

/// What a gitleaks report names, each by its record's path under the
/// staged folder. A finding that names no line is taken to run over every
/// line of its record.
fn findings(report: &Path, staged: &Path) -> Result<Vec<Finding>> {
    let written = fs::read_to_string(report).doing(|| format!("reading {}", report.display()))?;
    let written = if written.is_empty() { "[]" } else { &written };
    let findings: Vec<serde_json::Value> =
        serde_json::from_str(written).map_err(|source| Error::Json {
            reading: "gitleaks' report".to_owned(),
            source,
        })?;
    let mut named = Vec::new();
    for finding in findings {
        let line = |key: &str| finding.get(key).and_then(serde_json::Value::as_u64);
        let file = finding
            .get("File")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| Error::Unexpected("a gitleaks finding names no file".to_owned()))?;
        let found = fs::canonicalize(file).unwrap_or_else(|_| PathBuf::from(file));
        let within = found.strip_prefix(staged).map_err(|_| {
            Error::Unexpected(format!("gitleaks found {file}, which it wasn't given"))
        })?;
        let rule = finding.get("RuleID").and_then(serde_json::Value::as_str);
        named.push(Finding {
            path: within.to_string_lossy().into_owned(),
            rule: rule.unwrap_or_default().to_owned(),
            first_line: line("StartLine").unwrap_or(0),
            last_line: line("EndLine").unwrap_or(u64::MAX),
        });
    }
    Ok(named)
}

/// The record versions a person read and judged safe, as blob and backup
/// path. They're written as `<blob> <backup path>` lines, and keyed by
/// blob, so a later edit is scanned like any other.
pub fn read_cleared(path: Option<&Path>) -> Result<HashSet<(String, String)>> {
    let Some(path) = path.filter(|path| path.is_file()) else {
        return Ok(HashSet::new());
    };
    let written = fs::read_to_string(path).doing(|| format!("reading {}", path.display()))?;
    let mut cleared = HashSet::new();
    for line in text::lines(&written) {
        let kept = text::strip(line.split('#').next().unwrap_or(""));
        let (blob, record) = kept.split_once(' ').unwrap_or((kept, ""));
        if !blob.is_empty() && !record.is_empty() {
            cleared.insert((blob.to_owned(), text::strip(record).to_owned()));
        }
    }
    Ok(cleared)
}

#[cfg(test)]
mod tests {
    use crate::backup::{back_up, describe};
    use crate::records::Problem;
    use crate::testing::{PLAN, QUEST, Scene, TOKEN, files, write};

    #[test]
    fn test_commits_a_flagged_document_and_names_it() {
        let scene = Scene::new();
        scene.home.quest(
            QUEST,
            files!["README.md" => "# One\n", &format!("plans/{PLAN}.md") => format!("token = \"{TOKEN}\"\n")],
        );

        let outcome = scene.back_up().unwrap();

        assert_eq!(outcome.flagged, [format!("quests/{QUEST}/plans/{PLAN}.md")]);
        assert_eq!(
            scene.backed_up("main", false),
            [
                format!("quests/{QUEST}/README.md"),
                format!("quests/{QUEST}/plans/{PLAN}.md")
            ]
        );
        assert!(
            describe(&outcome).contains(&format!(
                "flagged in documents: quests/{QUEST}/plans/{PLAN}.md"
            )),
            "{}",
            describe(&outcome)
        );
    }

    #[test]
    fn test_commits_a_flagged_day_of_the_journey_and_names_it() {
        let scene = Scene::new();
        let day = "attachments/journey/2026-12-04-from-laptop.md";
        // The README's pointer cites the folder, which is what once made a
        // day's file an attachment, held at its last clean version when the
        // scan flagged an entry added to it.
        let quest = scene.home.quest(
            QUEST,
            files![
                "README.md" => "Kept in `attachments/journey/`, a file for each day and machine.\n",
                day => "- **2026-12-04 18:12 -05:00**: a clean entry.\n",
            ],
        );
        scene.back_up().unwrap();
        let flagged = format!(
            "- **2026-12-04 18:12 -05:00**: a clean entry.\n\
             - **2026-12-04 19:40 -05:00**: token = \"{TOKEN}\"\n"
        );
        write(&quest.join(day), &flagged);

        let outcome = scene.back_up().unwrap();

        assert!(outcome.held.is_empty(), "{:?}", outcome.held);
        assert_eq!(outcome.flagged, [format!("quests/{QUEST}/{day}")]);
        assert_eq!(
            scene.backed_up("main", false),
            [
                format!("quests/{QUEST}/README.md"),
                format!("quests/{QUEST}/{day}")
            ]
        );
        assert_eq!(
            scene.git(&["show", &format!("main:quests/{QUEST}/{day}")]),
            flagged
        );
        assert!(
            describe(&outcome).contains(&format!("flagged in documents: quests/{QUEST}/{day}")),
            "{}",
            describe(&outcome)
        );
    }

    #[test]
    fn test_holds_an_attachment_with_a_secret_at_its_last_clean_version() {
        let scene = Scene::new();
        let quest = scene.home.quest(
            QUEST,
            files![
                "README.md" => "`attachments/a.md` and `attachments/b.md`\n",
                "attachments/a.md" => "clean\n",
            ],
        );
        scene.back_up().unwrap();
        write(
            &quest.join("attachments/a.md"),
            format!("token = \"{TOKEN}\"\n"),
        );
        write(
            &quest.join("attachments/b.md"),
            format!("token = \"{TOKEN}\"\n"),
        );

        let outcome = scene.back_up().unwrap();

        assert_eq!(
            outcome.held,
            [
                (format!("quests/{QUEST}/attachments/a.md"), Problem::Secret),
                (format!("quests/{QUEST}/attachments/b.md"), Problem::Secret),
            ]
        );
        assert_eq!(
            scene.backed_up("main", false),
            [
                format!("quests/{QUEST}/README.md"),
                format!("quests/{QUEST}/attachments/a.md")
            ]
        );
        assert_eq!(
            scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
            "clean\n"
        );
    }

    #[test]
    fn test_commits_a_version_cleared_by_hand_and_holds_the_next() {
        let scene = Scene::new();
        let flagged = format!("token = \"{TOKEN}\"\n");
        let quest = scene.home.quest(
            QUEST,
            files!["README.md" => "`attachments/a.md`\n", "attachments/a.md" => flagged],
        );
        let blob = scene
            .tools
            .tool("git")
            .args(["hash-object", "--stdin"])
            .input(flagged.clone())
            .text()
            .unwrap();
        let cleared = write(
            &scene.home.root.join("cleared"),
            format!(
                "# read by hand\n{} quests/{QUEST}/attachments/a.md\n",
                blob.trim()
            ),
        );
        let mut sources = scene.home.sources.clone();
        sources.cleared = Some(cleared);

        let outcome = back_up(
            &scene.tools,
            &sources,
            &scene.repo,
            None,
            &crate::chain::Plugins::none(),
        )
        .unwrap();

        assert!(outcome.held.is_empty(), "{:?}", outcome.held);
        assert_eq!(
            scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
            flagged
        );

        write(&quest.join("attachments/a.md"), format!("{flagged}more\n"));
        let outcome = back_up(
            &scene.tools,
            &sources,
            &scene.repo,
            None,
            &crate::chain::Plugins::none(),
        )
        .unwrap();

        assert_eq!(
            outcome.held,
            [(format!("quests/{QUEST}/attachments/a.md"), Problem::Secret)]
        );
        assert_eq!(
            scene.git(&["show", &format!("main:quests/{QUEST}/attachments/a.md")]),
            flagged
        );
    }

    #[test]
    fn test_a_scan_is_one_gitleaks_one_set_of_rules_and_one_build_of_this() {
        let scene = Scene::new();

        let one = super::scanner(&scene.tools, Some("one build"));

        let said = one.clone().expect("a gitleaks to ask");
        assert!(said.starts_with("gitleaks "), "{said}");
        assert_eq!(super::scanner(&scene.tools, Some("one build")), one);
        assert_ne!(super::scanner(&scene.tools, Some("another")), one);
        assert_eq!(super::scanner(&scene.tools, None), None);
    }

    #[test]
    fn test_the_rules_flag_the_line_a_scan_of_the_dump_ends_in() {
        let rules = std::str::from_utf8(super::SCAN_RULES).unwrap();

        let named = format!("id = \"{}\"", crate::scanned::PROOF_RULE);
        assert!(rules.contains(&named), "no rule {named}");
    }

    #[test]
    fn test_backs_up_records_citing_quest_document_ids() {
        let scene = Scene::new();
        scene.home.quest(
            "QEST-1",
            files!["README.md" => "API lens: RSCH-20260715-RDS8PI and the api, RSCH-20260618-SBZEOL too\n"],
        );

        let outcome = scene.back_up().unwrap();

        assert!(outcome.flagged.is_empty(), "{:?}", outcome.flagged);
        assert_eq!(scene.backed_up("main", false), ["quests/QEST-1/README.md"]);
    }

    #[test]
    fn test_backs_up_the_boot_ids_quest_sessions_record_on_either_system() {
        let scene = Scene::new();
        scene.home.quest(
            "QEST-1",
            files![
                "README.md" => "---\nsessions:\n  - process:\n      bootToken: 3f9c1d2e-7b4a-4e8f-9a6b-1c2d3e4f5a6b\n  - process:\n      bootToken: 3F9C1D2E-7B4A-4E8F-9A6B-1C2D3E4F5A6B\n---\n# One\n",
            ],
        );

        let outcome = scene.back_up().unwrap();

        assert!(outcome.flagged.is_empty(), "{:?}", outcome.flagged);
    }

    #[test]
    fn test_holds_memory_facts_holding_a_secret() {
        let scene = Scene::new();
        scene.home.quest("QEST-1", files!["README.md" => "# One\n"]);
        scene
            .home
            .facts(&[&format!("the token is {TOKEN}")], "quest:QEST-1");

        let outcome = scene.back_up().unwrap();

        assert_eq!(
            outcome.held,
            [("memory/facts.sql".to_owned(), Problem::Secret)]
        );
        assert_eq!(
            scene.backed_up("main", true),
            ["governance/rules.json", "quests/QEST-1/README.md"]
        );
    }
}
