//! What the secret scan has said already, kept in a file beside the
//! backup's own history, so a run scans only what no run has.
//!
//! A record held back for a secret is never committed, so by the commit
//! alone it is new at every run and was scanned again each hour: 60 of
//! them on a laptop on 18 December 2026, the memory dump among them, about
//! 10 MB that took gitleaks 6 s of processor a run on a like dump. Two
//! things are kept, for the gitleaks and the rules that said them
//! (`secrets::scanner`); under another gitleaks or other rules nothing
//! kept counts, and everything new is scanned as it was.
//!
//! - The records found flagged, each by its blob and backup path. One
//!   still at that blob is flagged without being scanned, until a person
//!   clears that version by hand.
//! - The memory dump by statement. A dump is a statement a fact, in the
//!   order of their ids, and differs each hour by the facts the hour
//!   added, so each statement is kept by its hash with whether it was
//!   flagged. A new dump has only the statements no scan has read
//!   scanned, laid out under the dump's own path, and is held back while
//!   any flagged statement is still in it.
//!
//! That reads a dump the way a scan of the whole of it does as long as
//! what gitleaks finds lies within one statement, which every rule it has
//! does of a row's own text: a finding would have to begin in one fact
//! and end in the next to be missed. A statement, not a line, since a
//! fact's text holds line breaks and a key runs over several.
//!
//! Losing the file costs one run that scans every held record and the
//! whole dump.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::{Doing, Result};
use crate::repository::Repository;

/// The file, in the repository's own folder.
const SCANNED: &str = "scanned";

/// What the file is, so one written in another shape is read as none.
const SCHEMA: &str = "quest-backup.scanned/1";

/// What scans by one gitleaks and one set of rules have said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scanned {
    /// The records found flagged, as blob and backup path.
    flagged: BTreeSet<(String, String)>,
    /// Whether each statement of the memory dump was flagged, by its hash.
    statements: BTreeMap<String, bool>,
}

/// A memory dump as a scan takes it: the statements no scan has read, as
/// the text gitleaks is given, and every statement's hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dump {
    /// The statements no scan has read, a line break after each as the
    /// dump has them; empty when every one has been read.
    pub unscanned: Vec<u8>,
    /// Each of those statements' first and last line in that text, the
    /// first line being 1, and its hash.
    lines: Vec<(u64, u64, String)>,
    /// Every statement of the dump, by its hash.
    statements: Vec<String>,
}

impl Scanned {
    /// What the repository's file says was scanned by the scanner given:
    /// nothing when there is no file, it can't be read, or another
    /// scanner said it.
    pub fn kept_in(repository: &Repository, scanner: Option<&str>) -> Scanned {
        // A file gone or unreadable is nothing scanned before: all of it
        // is scanned again, which costs the run its time and passes nothing.
        fs::read(file(repository))
            .ok()
            .and_then(|written| serde_json::from_slice::<Value>(&written).ok())
            .and_then(|kept| read_back(&kept, scanner?))
            .unwrap_or_default()
    }

    /// Whether a scan flagged the record at this blob.
    pub fn flagged(&self, blob: &str, path: &str) -> bool {
        self.flagged.contains(&(blob.to_owned(), path.to_owned()))
    }

    /// Take these for the records found flagged, as blob and backup path:
    /// every one a run holds back, and no other, so one that changed or
    /// was cleared is forgotten.
    pub fn flag(&mut self, flagged: BTreeSet<(String, String)>) {
        self.flagged = flagged;
    }

    /// A dump of these statements as a scan takes it.
    pub fn dump(&self, statements: &[String]) -> Dump {
        let mut dump = Dump {
            unscanned: Vec::new(),
            lines: Vec::new(),
            statements: Vec::with_capacity(statements.len()),
        };
        let mut taken = BTreeSet::new();
        let mut line = 1;
        for statement in statements {
            let hash = hash_of(statement);
            dump.statements.push(hash.clone());
            if self.statements.contains_key(&hash) || !taken.insert(hash.clone()) {
                continue;
            }
            dump.unscanned.extend_from_slice(statement.as_bytes());
            dump.unscanned.push(b'\n');
            let breaks = statement.bytes().filter(|byte| *byte == b'\n').count();
            let last = line + u64::try_from(breaks).unwrap_or(u64::MAX - line);
            dump.lines.push((line, last, hash));
            line = last + 1;
        }
        dump
    }

    /// Take a dump as scanned, given the lines gitleaks' findings run over
    /// in its unscanned statements, and say whether the dump is flagged:
    /// whether a statement of it was, by this scan or one before.
    ///
    /// A finding that lies over none of the statements scanned can't be
    /// laid to one, so every statement scanned is taken as flagged, and
    /// the dump is held back as a scan of the whole of it would hold it.
    pub fn judge(&mut self, dump: &Dump, findings: &[(u64, u64)]) -> bool {
        let over = |first: u64, last: u64| {
            dump.lines
                .iter()
                .filter(move |(begins, ends, _)| *begins <= last && first <= *ends)
                .map(|(_, _, hash)| hash)
        };
        let astray = findings
            .iter()
            .any(|(first, last)| over(*first, *last).next().is_none());
        let found: BTreeSet<&String> = if astray {
            dump.lines.iter().map(|(_, _, hash)| hash).collect()
        } else {
            findings
                .iter()
                .flat_map(|(first, last)| over(*first, *last))
                .collect()
        };
        self.statements = dump
            .statements
            .iter()
            .map(|hash| {
                let flagged = found.contains(hash) || self.statements.get(hash) == Some(&true);
                (hash.clone(), flagged)
            })
            .collect();
        self.statements.values().any(|flagged| *flagged)
    }

    /// Keep it in the repository's file, as said by the scanner given,
    /// whole or not at all: written beside the file and moved over it.
    /// With no scanner to say whose it is, nothing is kept.
    pub fn keep(&self, repository: &Repository, scanner: Option<&str>) -> Result<()> {
        let Some(scanner) = scanner else {
            return Ok(());
        };
        let flagged: Vec<Value> = self
            .flagged
            .iter()
            .map(|(blob, path)| json!([blob, path]))
            .collect();
        let written = json!({
            "schema": SCHEMA,
            "by": scanner,
            "flagged": flagged,
            "statements": self.statements,
        })
        .to_string();
        let file = file(repository);
        let beside = file.with_extension("new");
        fs::write(&beside, written).doing(|| format!("writing {}", beside.display()))?;
        fs::rename(&beside, &file).doing(|| format!("moving {} into place", beside.display()))
    }
}

fn file(repository: &Repository) -> PathBuf {
    repository.git_dir().join(SCANNED)
}

/// A statement's hash: half of SHA-256's, which tells apart more
/// statements than a store will ever hold.
fn hash_of(statement: &str) -> String {
    let digest = Sha256::digest(statement.as_bytes());
    digest[..16].iter().fold(String::new(), |mut hash, byte| {
        let _ = write!(hash, "{byte:02x}");
        hash
    })
}

/// What a kept file says, where the scanner given said it and every part
/// reads as it was written.
fn read_back(kept: &Value, scanner: &str) -> Option<Scanned> {
    let said = |key: &str| kept.get(key).and_then(Value::as_str);
    if said("schema") != Some(SCHEMA) || said("by") != Some(scanner) {
        return None;
    }
    let flagged = kept
        .get("flagged")?
        .as_array()?
        .iter()
        .map(|record| {
            let [blob, path] = record.as_array()?.as_slice() else {
                return None;
            };
            Some((blob.as_str()?.to_owned(), path.as_str()?.to_owned()))
        })
        .collect::<Option<_>>()?;
    let statements = kept
        .get("statements")?
        .as_object()?
        .iter()
        .map(|(hash, flagged)| Some((hash.clone(), flagged.as_bool()?)))
        .collect::<Option<_>>()?;
    Some(Scanned {
        flagged,
        statements,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Tools;
    use crate::scratch::Scratch;

    fn statements(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| (*text).to_owned()).collect()
    }

    #[test]
    fn test_a_dump_is_given_to_a_scan_less_the_statements_one_has_read() {
        let mut scanned = Scanned::default();
        let first = statements(&["one;", "two;"]);
        let dump = scanned.dump(&first);
        assert_eq!(dump.unscanned, b"one;\ntwo;\n");
        assert!(!scanned.judge(&dump, &[]), "held with nothing found");

        let dump = scanned.dump(&statements(&["one;", "two;", "three;", "three;"]));

        assert_eq!(dump.unscanned, b"three;\n");
    }

    #[test]
    fn test_a_finding_is_laid_to_the_statement_its_lines_run_over() {
        let mut scanned = Scanned::default();
        let all = statements(&["one;", "two\nlines;", "three;", "four;"]);
        let dump = scanned.dump(&all);

        // Line 4 is the third statement, the second being two lines long.
        assert!(scanned.judge(&dump, &[(4, 4)]), "a finding held nothing");

        let less = |gone: &str| -> Vec<String> {
            all.iter().filter(|kept| *kept != gone).cloned().collect()
        };
        for gone in ["one;", "two\nlines;", "four;"] {
            let mut held = scanned.clone();
            let dump = held.dump(&less(gone));
            assert_eq!(dump.unscanned, b"");
            assert!(held.judge(&dump, &[]), "held no more with {gone:?} gone");
        }
        let dump = scanned.dump(&less("three;"));
        assert!(!scanned.judge(&dump, &[]), "held with the flagged one gone");
    }

    #[test]
    fn test_a_finding_over_several_statements_flags_each() {
        let mut scanned = Scanned::default();
        let all = statements(&["one;", "two;", "three;"]);
        let dump = scanned.dump(&all);

        assert!(scanned.judge(&dump, &[(1, 2)]), "a finding held nothing");

        let dump = scanned.dump(&all[1..]);
        assert!(scanned.judge(&dump, &[]), "the second was not flagged");
        let dump = scanned.dump(&all[2..]);
        assert!(!scanned.judge(&dump, &[]), "the third was flagged");
    }

    #[test]
    fn test_a_finding_that_lies_over_no_statement_flags_every_one_scanned() {
        let mut scanned = Scanned::default();
        let dump = scanned.dump(&statements(&["one;"]));
        assert!(!scanned.judge(&dump, &[]), "held with nothing found");
        let all = statements(&["one;", "two;", "three;"]);
        let dump = scanned.dump(&all);

        assert!(scanned.judge(&dump, &[(9, 9)]), "a finding held nothing");

        let mut passed = scanned.clone();
        let dump = passed.dump(&all[..1]);
        assert!(
            !passed.judge(&dump, &[]),
            "a statement an earlier scan passed"
        );
        for scanned_then in [&all[1..2], &all[2..]] {
            let mut held = scanned.clone();
            let dump = held.dump(scanned_then);
            assert!(held.judge(&dump, &[]), "{scanned_then:?}");
        }
    }

    #[test]
    fn test_what_was_scanned_is_kept_for_the_scanner_that_said_it_alone() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let mut scanned = Scanned::default();
        scanned.flag([("1".repeat(40), "quests/a".to_owned())].into());
        let dump = scanned.dump(&statements(&["one;", "two;"]));
        scanned.judge(&dump, &[(2, 2)]);

        scanned.keep(&repository, Some("one gitleaks")).unwrap();

        let kept = Scanned::kept_in(&repository, Some("one gitleaks"));
        assert_eq!(kept, scanned);
        let blob = "1".repeat(40);
        assert!(kept.flagged(&blob, "quests/a"), "the flagged record");
        assert!(!kept.flagged(&blob, "quests/b"), "the blob at another path");
        assert_eq!(
            Scanned::kept_in(&repository, Some("another")),
            Scanned::default()
        );
        assert_eq!(Scanned::kept_in(&repository, None), Scanned::default());
    }

    #[test]
    fn test_with_no_scanner_to_say_whose_it_is_nothing_is_kept() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let mut scanned = Scanned::default();
        scanned.flag([("1".repeat(40), "quests/a".to_owned())].into());

        scanned.keep(&repository, None).unwrap();

        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn test_a_file_that_cannot_be_read_back_whole_is_read_as_nothing_scanned() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let mut scanned = Scanned::default();
        scanned.flag([("1".repeat(40), "quests/a".to_owned())].into());
        scanned.keep(&repository, Some("one gitleaks")).unwrap();
        let kept = fs::read_to_string(folder.join(SCANNED)).unwrap();

        fs::write(folder.join(SCANNED), &kept[..kept.len() / 2]).unwrap();

        assert_eq!(
            Scanned::kept_in(&repository, Some("one gitleaks")),
            Scanned::default()
        );
    }
}
