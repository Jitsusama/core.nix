//! The secret scan: gitleaks over the records new or changed since the last
//! backup, and the versions a person read and cleared by hand. What a scan
//! said is kept, so no run scans the same thing twice (scanned.rs).
//!
//! gitleaks passes over files, saying nothing of them, and a record it
//! passed over holds whatever it holds. On 18 December 2026, 8.30.1 read
//! nothing of a file with the letters DICM 128 bytes in or ustar 257, or
//! one opening as a PDF, a ZIP or a program does, each of which it takes
//! for an archive or an image by its first bytes; of one named as its own
//! rules pass over, as a chart.svg, a paper.pdf, a yarn.lock, a shot.png
//! and anything under a `node_modules` are; nor of one whose name holds an
//! archive's ending anywhere in it, as notes.brief.md holds .br. So a
//! record counts as read only where the scan proves it:
//!
//! - Every file a scan is given ends in a line of the run's own that a
//!   rule of ours flags (gitleaks.toml). Found on the line the run wrote
//!   it on, it says gitleaks read the file to its end, since it reads a
//!   file from its start and stops for good where it passes over the
//!   rest, and that it counts lines as the run does.
//! - A record whose line isn't found is given to gitleaks once more,
//!   under a plain name, so nothing is told from its name, and behind a
//!   line of the run's own, so none of its bytes is where a file's kind
//!   is told from.
//! - A record whose line isn't found even then is said unread, and the
//!   run holds it back as it does one a scan flagged (backup).
//!
//! The second look costs a run of gitleaks and the unread records' bytes,
//! in the hour a record gitleaks passes over is new or changed and in no
//! other. An image is such a record, since the rules pass over its name:
//! one of 5 MB took gitleaks 2.1 s of processor, and a run that finds
//! nothing to read again starts no second gitleaks.
//!
//! A file read to its end isn't one whose every line a rule saw whole:
//! gitleaks cuts a long file where its count of bytes falls, and finds
//! nothing lying across the cut. So a record longer than a piece is laid
//! out as pieces that lie over each other, a file each with a proof of
//! its own, none long enough for gitleaks to cut (pieces.rs); what it
//! finds is said by the record's own lines, once, and a record is read
//! only where every piece of it is. A record of one piece, as nearly all
//! are, is the one file it was before there were pieces, and costs a
//! scan what it did.
//!
//! And nothing a record says of itself passes it: gitleaks passes any
//! line holding the words `gitleaks:allow`, which a record's own text
//! can hold, so it is told to read them as any other words.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{Doing, Error, Result};
use crate::records::Record;
use crate::run::Tools;
use crate::scratch::Scratch;
use crate::text;

mod pieces;

use pieces::pieces;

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

/// The rule of ours (gitleaks.toml) that flags the line every file a scan
/// is given ends in.
pub const PROOF_RULE: &str = "quest-backup-read-this-far";

/// The line a record is laid out behind when gitleaks is asked to read it
/// a second time. It reads as no kind of file, and puts every byte of the
/// record somewhere other than where the first look found it.
pub(crate) const OPENING: &[u8] = b"quest-backup: the record begins on the next line\n";

/// Something gitleaks found: the record it is in, by backup path, the rule
/// that found it, and the lines of the record the finding runs over, the
/// first of a record being 1.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub path: String,
    pub rule: String,
    pub first_line: u64,
    pub last_line: u64,
}

/// What a scan said of the records it was given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    /// What gitleaks found in them, the line that proves each read apart.
    pub found: Vec<Finding>,
    /// The records gitleaks isn't proven to have read, by backup path.
    pub unread: BTreeSet<String>,
}

/// A piece of a record laid out in a file for gitleaks to read.
struct Given {
    /// The record's backup path.
    path: String,
    file: PathBuf,
    /// How many of the file's bytes are the record's.
    length: usize,
    /// How many lines of the run's own lie ahead of the piece's first.
    ahead: u64,
    /// How many of the record's lines end ahead of the piece.
    before: u64,
    /// The line the proof is on, the file's last.
    proof: u64,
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

/// What gitleaks finds in the records, and the records it isn't proven to
/// have read.
///
/// They're laid out under their backup paths first, which the rules that
/// go by a file's name read, each piece of a record in a folder of its
/// number. The records gitleaks passed over a piece of there are laid
/// out again, each piece under a number and behind a line of the run's
/// own, as the bytes the first look was given.
pub fn find_secrets(tools: &Tools, records: &BTreeMap<&str, &Record>) -> Result<Scan> {
    if records.is_empty() {
        return Ok(Scan::default());
    }
    let scratch = Scratch::new()?;
    let root = fs::canonicalize(scratch.path())
        .doing(|| format!("reading {}", scratch.path().display()))?;
    let rules = root.join("gitleaks.toml");
    fs::write(&rules, SCAN_RULES).doing(|| format!("writing {}", rules.display()))?;
    let named = root.join("records");
    let mut given = BTreeMap::new();
    for (path, record) in records {
        let record = record.contents()?;
        let (mut before, mut counted) = (0, 0);
        for (number, piece) in pieces(&record).into_iter().enumerate() {
            before += lines(&record[counted..piece.start]);
            counted = piece.start;
            let name = format!("{number}/{path}");
            let laid = lay(&named.join(&name), b"", &record[piece], path, before)?;
            given.insert(name, laid);
        }
    }
    let mut scan = look(tools, &rules, &named, &given)?;
    if !scan.unread.is_empty() {
        let numbered = root.join("unread");
        let mut again = BTreeMap::new();
        let unread = given
            .values()
            .filter(|first| scan.unread.contains(&first.path));
        for (number, first) in unread.enumerate() {
            let mut piece =
                fs::read(&first.file).doing(|| format!("reading {}", first.file.display()))?;
            piece.truncate(first.length);
            let name = number.to_string();
            let laid = lay(
                &numbered.join(&name),
                OPENING,
                &piece,
                &first.path,
                first.before,
            )?;
            again.insert(name, laid);
        }
        let second = look(tools, &rules, &numbered, &again)?;
        scan.found.extend(second.found);
        scan.unread = second.unread;
    }
    // What two pieces hold is found in both, and what the first look
    // found the second finds again.
    scan.found.sort();
    scan.found.dedup();
    Ok(scan)
}

/// How many lines a text ends.
fn lines(text: &[u8]) -> u64 {
    text.iter().map(|byte| u64::from(*byte == b'\n')).sum()
}

/// Lay a piece of a record out in a file for gitleaks to read: what
/// opens it, the piece, and the line that proves it read. `before` is
/// how many of the record's lines end ahead of the piece.
///
/// A blank line comes before the proof, since gitleaks reads a file a
/// piece at a time and ends a piece at a blank line where one is near: a
/// proof straight after a record's last line was cut in two, and not
/// found, in 14 of 144 files whose length put a piece's end in it.
fn lay(file: &Path, opening: &[u8], record: &[u8], path: &str, before: u64) -> Result<Given> {
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
    }
    // The piece's length after the rule's name, for the rule to match:
    // the source holds no line that reads as a proof.
    let ending = format!("\n\n-- {PROOF_RULE} {:016x}\n", record.len());
    fs::File::create(file)
        .and_then(|mut laid| {
            laid.write_all(opening)?;
            laid.write_all(record)?;
            laid.write_all(ending.as_bytes())
        })
        .doing(|| format!("writing {}", file.display()))?;
    let ahead = lines(opening);
    Ok(Given {
        path: path.to_owned(),
        file: file.to_owned(),
        length: record.len(),
        ahead,
        before,
        proof: ahead
            .saturating_add(lines(record))
            .saturating_add(lines(ending.as_bytes())),
    })
}

/// What gitleaks finds in a folder of records' pieces laid out for it,
/// each by its name under the folder, and the records it isn't proven to
/// have read.
fn look(
    tools: &Tools,
    rules: &Path,
    folder: &Path,
    given: &BTreeMap<String, Given>,
) -> Result<Scan> {
    let report = folder.with_extension("json");
    let gitleaks = tools.tool("gitleaks");
    let gitleaks = if std::env::var_os(THREADS).is_some() {
        gitleaks
    } else {
        gitleaks.env(THREADS, SCAN_THREADS)
    };
    gitleaks
        .arg("dir")
        .arg(folder)
        .arg("--config")
        .arg(rules)
        .args([
            "--no-banner",
            // A record's own words pass none of its lines.
            "--ignore-gitleaks-allow",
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
    said_of(given, findings(&report, folder)?)
}

/// What gitleaks said of the records whose pieces were laid out for it,
/// given what it found in their files: its findings by the records' own
/// paths and lines, and unread, each record with a piece whose proof it
/// didn't find on the proof's line.
///
/// A line elsewhere that reads as a proof is a record quoting one, and no
/// secret: it is neither a finding nor a proof.
fn said_of(given: &BTreeMap<String, Given>, found: Vec<Finding>) -> Result<Scan> {
    let mut scan = Scan::default();
    let mut read = BTreeSet::new();
    for finding in found {
        let Some((name, given)) = given.get_key_value(&finding.path) else {
            let found = &finding.path;
            return Err(Error::Unexpected(format!(
                "gitleaks found {found}, which it wasn't given"
            )));
        };
        if finding.rule == PROOF_RULE {
            if finding.first_line == given.proof && finding.last_line == given.proof {
                read.insert(name.as_str());
            }
            continue;
        }
        let of_the_record = |line: u64| {
            line.saturating_sub(given.ahead)
                .saturating_add(given.before)
        };
        scan.found.push(Finding {
            path: given.path.clone(),
            first_line: of_the_record(finding.first_line),
            last_line: of_the_record(finding.last_line),
            ..finding
        });
    }
    scan.unread = given
        .iter()
        .filter(|(name, _)| !read.contains(name.as_str()))
        .map(|(_, given)| given.path.clone())
        .collect();
    Ok(scan)
}

/// What a gitleaks report names, each by its file's path under the
/// staged folder. A finding that names no line is taken to run over every
/// line of its file.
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
mod whole_tests;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::PathBuf;

    use super::{Finding, Given, PROOF_RULE, Scan, find_secrets, said_of};
    use crate::backup::{back_up, describe};
    use crate::records::{Problem, Record};
    use crate::testing::{
        PLAN, QUEST, Scene, TOKEN, files, hidden_at_both_looks, taken_for_an_image, write,
    };

    /// A record laid out under this name, a line of the run's own ahead
    /// of it, with its proof on line 9.
    fn given(name: &str) -> BTreeMap<String, Given> {
        BTreeMap::from([(name.to_owned(), piece(name, 0))])
    }

    /// A piece of the record of this name, this many of the record's
    /// lines ahead of it and a line of the run's own, with its proof on
    /// line 9 of its file.
    fn piece(record: &str, before: u64) -> Given {
        Given {
            path: format!("quests/{record}"),
            file: PathBuf::from(record),
            length: 0,
            ahead: 1,
            before,
            proof: 9,
        }
    }

    /// Something gitleaks found in the file of this name.
    fn finding(name: &str, rule: &str, first_line: u64, last_line: u64) -> Finding {
        Finding {
            path: name.to_owned(),
            rule: rule.to_owned(),
            first_line,
            last_line,
        }
    }

    #[test]
    fn test_a_record_is_read_only_where_its_proof_is_found_on_the_proofs_line() {
        let unread = BTreeSet::from(["quests/0".to_owned()]);
        let said = |found: Vec<Finding>| said_of(&given("0"), found).unwrap();

        assert_eq!(said(vec![]).unread, unread, "nothing found at all");
        assert_eq!(
            said(vec![finding("0", "a-rule", 9, 9)]).unread,
            unread,
            "another rule on the proof's line"
        );
        for (first, last) in [(8, 8), (10, 10), (8, 9), (2, 2)] {
            let astray = said(vec![finding("0", PROOF_RULE, first, last)]);
            assert_eq!(astray.unread, unread, "a proof at {first} to {last}");
            // A record quoting a proof holds no secret for it.
            assert_eq!(astray.found, [], "a proof at {first} to {last}");
        }
        assert_eq!(said(vec![finding("0", PROOF_RULE, 9, 9)]), Scan::default());
    }

    #[test]
    fn test_a_finding_is_said_by_its_records_own_path_and_lines() {
        let found = vec![
            finding("0", PROOF_RULE, 9, 9),
            finding("0", "a-rule", 4, 6),
            finding("0", "a-rule-of-names", 0, u64::MAX),
        ];

        let said = said_of(&given("0"), found).unwrap();

        // A line less each, for the line of the run's own ahead of it.
        assert_eq!(
            said.found,
            [
                finding("quests/0", "a-rule", 3, 5),
                finding("quests/0", "a-rule-of-names", 0, u64::MAX - 1)
            ]
        );
        assert!(
            said_of(&given("0"), vec![finding("1", "a-rule", 1, 1)]).is_err(),
            "a finding in a file the scan wasn't given"
        );
    }

    #[test]
    fn test_a_record_of_several_pieces_is_read_only_where_each_is_and_keeps_its_own_lines() {
        let pieces = BTreeMap::from([
            ("0".to_owned(), piece("a", 0)),
            ("1".to_owned(), piece("a", 40)),
        ]);
        let proof = |name: &str| finding(name, PROOF_RULE, 9, 9);

        let half = said_of(&pieces, vec![proof("1"), finding("1", "a-rule", 4, 6)]).unwrap();
        let whole = said_of(&pieces, vec![proof("0"), proof("1")]).unwrap();

        assert_eq!(half.unread, BTreeSet::from(["quests/a".to_owned()]));
        // A line less for the run's own, and forty more for the record's
        // lines ahead of the piece.
        assert_eq!(half.found, [finding("quests/a", "a-rule", 43, 45)]);
        assert_eq!(whole, Scan::default());
    }

    #[test]
    fn test_a_piece_laid_out_is_a_file_gitleaks_takes_in_one_read() {
        let scratch = crate::scratch::Scratch::new().unwrap();
        let file = scratch.path().join("piece");
        let longest = vec![b'x'; super::pieces::PIECE];

        super::lay(&file, super::OPENING, &longest, "a/record.md", 0).unwrap();

        // gitleaks 8.30.1 reads 100,000 bytes of a file at once.
        let laid = std::fs::metadata(&file).unwrap().len();
        assert!(laid <= 100_000, "{laid} bytes");
    }

    /// What a scan says of one record holding this text.
    fn scan_of(text: &str) -> Scan {
        let scene = Scene::new();
        let record = Record::Bytes(text.as_bytes().to_vec());
        find_secrets(&scene.tools, &BTreeMap::from([("a/record.md", &record)])).unwrap()
    }

    #[test]
    fn test_a_finding_of_the_second_look_names_the_records_own_line() {
        // No line break at its end, so the proof is laid past a line the
        // record never ended.
        let text = format!("{}\n\ntoken = \"{TOKEN}\"", taken_for_an_image(0));

        let scan = scan_of(&text);

        assert_eq!(scan.unread, BTreeSet::new());
        assert_eq!(scan.found, [finding("a/record.md", "github-pat", 3, 3)]);
    }

    #[test]
    fn test_a_record_quoting_a_proof_is_read_as_any_other() {
        let quoted = format!("-- {PROOF_RULE} 0000000000000001\n");

        assert_eq!(scan_of(&format!("words\n{quoted}")), Scan::default());
        let hidden = scan_of(&format!("{}\n{quoted}", hidden_at_both_looks(0)));
        assert_eq!(hidden.found, []);
        assert_eq!(hidden.unread, BTreeSet::from(["a/record.md".to_owned()]));
        assert_eq!(scan_of(""), Scan::default(), "a record holding nothing");
    }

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
    fn test_the_rules_flag_the_line_every_file_a_scan_is_given_ends_in() {
        let rules = std::str::from_utf8(super::SCAN_RULES).unwrap();

        let named = format!("id = \"{}\"", super::PROOF_RULE);
        assert!(rules.contains(&named), "no rule {named}");
    }

    #[test]
    fn test_backs_up_records_citing_quest_document_ids() {
        let scene = Scene::new();
        scene.home.quest(
            "QEST-1",
            // In pieces, here and below, so that the scan of a public push,
            // which reads this source with gitleaks' own rules, finds no run it
            // takes for a key where the test lays one down whole.
            files!["README.md" => concat!(
                "API lens: ", "RSCH-20260715-RDS8PI and the api, ", "RSCH-20260618-SBZEOL too\n"
            )],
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
                "README.md" => concat!(
                    "---\nsessions:\n  - process:\n      bootToken: ",
                    "3f9c1d2e-7b4a-4e8f-9a6b-1c2d3e4f5a6b",
                    "\n  - process:\n      bootToken: ",
                    "3F9C1D2E-7B4A-4E8F-9A6B-1C2D3E4F5A6B",
                    "\n---\n# One\n"
                ),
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
