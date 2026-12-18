//! What the secret scan has said already, kept in a file beside the
//! backup's own history, so a run scans only what no run has.
//!
//! A record held back for a secret is never committed, so by the commit
//! alone it is new at every run and was scanned again each hour: 60 of
//! them on a laptop on 18 December 2026, the memory dump among them, about
//! 10 MB that took gitleaks 6 s of processor a run on a like dump. Three
//! things are kept, for the gitleaks and the rules that said them
//! (`secrets::scanner`); under another gitleaks or other rules nothing
//! kept counts, and everything new is scanned as it was.
//!
//! - The records found flagged, each by its blob and backup path. One
//!   still at that blob is flagged without being scanned, until a person
//!   clears that version by hand.
//! - The records no scan is proven to have read (secrets.rs), kept the
//!   same way: held back as a flagged one is, and for as long, they would
//!   be given to a scan that can't read them every hour.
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
//! A statement is kept as passed only where a scan proved it read it and
//! found nothing in it, since a pass kept is never looked at again. A
//! scan proves it read a text as it does any record's (secrets.rs), where
//! gitleaks passes over, saying nothing, a file whose first bytes read as
//! an archive, which a fact's own text can make them; and it proves
//! nothing where something it found lies over no statement
//! (`Laid::said`). And where a scan finds something, the statements it
//! left unflagged are scanned once more without the flagged ones and
//! must be read and come back with nothing found, so a finding laid to
//! the wrong statement passes nothing. A scan that proves less keeps
//! nothing, and the dump is scanned whole as it was before any of this
//! (backup).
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
const SCHEMA: &str = "quest-backup.scanned/2";

/// What scans by one gitleaks and one set of rules have said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scanned {
    /// The records found flagged.
    flagged: Versions,
    /// The records no scan is proven to have read.
    unread: Versions,
    /// Whether each statement of the memory dump was flagged, by its hash.
    statements: BTreeMap<String, bool>,
}

/// A memory dump as a scan takes it: the statements no scan has read and
/// every statement's hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dump {
    /// The statements no scan has read, in the dump's order, each by its
    /// hash; none when every one has been read.
    unscanned: Vec<(String, String)>,
    /// Every statement of the dump, by its hash.
    statements: Vec<String>,
}

/// Statements of a dump laid out as the text a scan is given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Laid {
    /// The statements, a line break after each as the dump has them.
    pub text: Vec<u8>,
    /// Each statement's first and last line in that text, the first line
    /// being 1, and its hash.
    lines: Vec<(u64, u64, String)>,
}

/// Something a scan found in a laid text: the rule that found it, and the
/// first and last line it runs over.
pub type Found<'a> = (&'a str, u64, u64);

/// Versions of records, each as blob and backup path.
pub type Versions = BTreeSet<(String, String)>;

impl Dump {
    /// The statements no scan has read, less those named by hash, as the
    /// text a scan is given; None when none is left to scan.
    pub fn laid(&self, less: &BTreeSet<String>) -> Option<Laid> {
        let mut laid = Laid {
            text: Vec::new(),
            lines: Vec::new(),
        };
        let mut first = 1;
        for (hash, statement) in &self.unscanned {
            if less.contains(hash) {
                continue;
            }
            laid.text.extend_from_slice(statement.as_bytes());
            laid.text.push(b'\n');
            let breaks = statement.bytes().filter(|byte| *byte == b'\n').count();
            let last = first + u64::try_from(breaks).unwrap_or(u64::MAX - first);
            laid.lines.push((first, last, hash.clone()));
            first = last + 1;
        }
        (!laid.lines.is_empty()).then_some(laid)
    }
}

impl Laid {
    /// How many statements the text holds.
    pub fn statements(&self) -> usize {
        self.lines.len()
    }

    /// The statements a scan that read the text flagged, by hash, given
    /// what it found; None where the scan proves nothing of them, as it
    /// does where something it found lies over no statement.
    pub fn said(&self, found: &[Found]) -> Option<BTreeSet<String>> {
        let mut flagged = BTreeSet::new();
        for (_, first, last) in found {
            let over: Vec<&String> = self
                .lines
                .iter()
                .filter(|(begins, ends, _)| begins <= last && first <= ends)
                .map(|(_, _, hash)| hash)
                .collect();
            if over.is_empty() {
                return None;
            }
            flagged.extend(over.into_iter().cloned());
        }
        Some(flagged)
    }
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

    /// Whether no scan was proven to have read the record at this blob.
    pub fn unread(&self, blob: &str, path: &str) -> bool {
        self.unread.contains(&(blob.to_owned(), path.to_owned()))
    }

    /// Take these for the records found flagged and those no scan read:
    /// every one a run holds back for the scan, and no other, so one that
    /// changed or was cleared is forgotten.
    pub fn hold(&mut self, flagged: Versions, unread: Versions) {
        self.flagged = flagged;
        self.unread = unread;
    }

    /// A dump of these statements as a scan takes it.
    pub fn dump(&self, statements: &[String]) -> Dump {
        let mut dump = Dump {
            unscanned: Vec::new(),
            statements: Vec::with_capacity(statements.len()),
        };
        let mut taken = BTreeSet::new();
        for statement in statements {
            let hash = hash_of(statement);
            dump.statements.push(hash.clone());
            if self.statements.contains_key(&hash) || !taken.insert(hash.clone()) {
                continue;
            }
            dump.unscanned.push((hash, statement.clone()));
        }
        dump
    }

    /// Take a dump as scanned, given the statements a scan proved flagged
    /// among those it hadn't read, the rest of them proved to hold
    /// nothing, and say whether the dump is flagged: whether a statement
    /// of it was, by this scan or one before.
    pub fn judge(&mut self, dump: &Dump, flagged: &BTreeSet<String>) -> bool {
        self.statements = dump
            .statements
            .iter()
            .map(|hash| {
                let flagged = flagged.contains(hash) || self.statements.get(hash) == Some(&true);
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
        let versions = |versions: &Versions| -> Vec<Value> {
            versions
                .iter()
                .map(|(blob, path)| json!([blob, path]))
                .collect()
        };
        let written = json!({
            "schema": SCHEMA,
            "by": scanner,
            "flagged": versions(&self.flagged),
            "unread": versions(&self.unread),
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
    let versions = |key: &str| {
        kept.get(key)?
            .as_array()?
            .iter()
            .map(|record| {
                let [blob, path] = record.as_array()?.as_slice() else {
                    return None;
                };
                Some((blob.as_str()?.to_owned(), path.as_str()?.to_owned()))
            })
            .collect::<Option<Versions>>()
    };
    let statements = kept
        .get("statements")?
        .as_object()?
        .iter()
        .map(|(hash, flagged)| Some((hash.clone(), flagged.as_bool()?)))
        .collect::<Option<_>>()?;
    Some(Scanned {
        flagged: versions("flagged")?,
        unread: versions("unread")?,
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

    /// No statement left out of a laid text, or flagged by a scan.
    fn none() -> BTreeSet<String> {
        BTreeSet::new()
    }

    /// The text a scan would be given of a dump's unread statements.
    fn unread(dump: &Dump) -> String {
        dump.laid(&none())
            .map(|laid| String::from_utf8(laid.text).unwrap())
            .unwrap_or_default()
    }

    #[test]
    fn test_a_dump_is_given_to_a_scan_less_the_statements_one_has_read() {
        let mut scanned = Scanned::default();
        let first = statements(&["one;", "two;"]);
        let dump = scanned.dump(&first);
        assert_eq!(unread(&dump), "one;\ntwo;\n");
        assert!(!scanned.judge(&dump, &none()), "held with nothing found");

        let dump = scanned.dump(&statements(&["one;", "two;", "three;", "three;"]));

        assert_eq!(unread(&dump), "three;\n");
        let dump = scanned.dump(&first);
        assert_eq!(dump.laid(&none()), None, "a dump wholly read was laid out");
    }

    #[test]
    fn test_a_finding_is_laid_to_the_statement_its_lines_run_over() {
        let mut scanned = Scanned::default();
        let all = statements(&["one;", "two\nlines;", "three;", "four;"]);
        let dump = scanned.dump(&all);
        let laid = dump.laid(&none()).unwrap();

        // Line 4 is the third statement, the second being two lines long.
        let flagged = laid
            .said(&[("a-rule", 4, 4)])
            .expect("a finding over a statement proved nothing");
        assert_eq!(flagged, BTreeSet::from([hash_of("three;")]));
        assert!(scanned.judge(&dump, &flagged), "a finding held nothing");

        let less = |gone: &str| -> Vec<String> {
            all.iter().filter(|kept| *kept != gone).cloned().collect()
        };
        for gone in ["one;", "two\nlines;", "four;"] {
            let mut held = scanned.clone();
            let dump = held.dump(&less(gone));
            assert_eq!(unread(&dump), "");
            assert!(held.judge(&dump, &none()), "held no more, {gone:?} gone");
        }
        let dump = scanned.dump(&less("three;"));
        assert!(
            !scanned.judge(&dump, &none()),
            "held with the flagged one gone"
        );
    }

    #[test]
    fn test_a_finding_over_several_statements_flags_each() {
        let scanned = Scanned::default();
        let laid = scanned
            .dump(&statements(&["one;", "two;", "three;"]))
            .laid(&none())
            .unwrap();

        let flagged = laid.said(&[("a-rule", 1, 2)]);

        assert_eq!(
            flagged,
            Some(BTreeSet::from([hash_of("one;"), hash_of("two;")]))
        );
    }

    #[test]
    fn test_a_finding_that_lies_over_no_statement_proves_nothing() {
        let scanned = Scanned::default();
        let laid = scanned
            .dump(&statements(&["one;", "two\nlines;"]))
            .laid(&none())
            .unwrap();

        assert_eq!(laid.said(&[]), Some(none()), "a scan that found nothing");
        // The statements end on line 3: line 0 is a finding that names no
        // line, or one in what the scan laid ahead of the text.
        for astray in [("a-rule", 9, 9), ("a-rule", 4, 4), ("a-rule", 0, 0)] {
            let said = laid.said(&[("a-rule", 1, 1), astray]);
            assert_eq!(said, None, "{astray:?}");
        }
        assert_eq!(
            laid.said(&[("a-rule", 3, 9)]),
            Some(BTreeSet::from([hash_of("two\nlines;")]))
        );
    }

    #[test]
    fn test_a_dump_is_laid_out_again_less_the_statements_a_scan_flagged() {
        let scanned = Scanned::default();
        let dump = scanned.dump(&statements(&["one;", "two\nlines;", "three;"]));

        let rest = dump
            .laid(&BTreeSet::from([hash_of("two\nlines;")]))
            .unwrap();

        assert_eq!(rest.statements(), 2);
        assert_eq!(
            String::from_utf8(rest.text.clone()).unwrap(),
            "one;\nthree;\n"
        );
        // The third statement is now on the second line.
        assert_eq!(
            rest.said(&[("a-rule", 2, 2)]),
            Some(BTreeSet::from([hash_of("three;")]))
        );
        let every = ["one;", "two\nlines;", "three;"].map(hash_of);
        assert_eq!(dump.laid(&BTreeSet::from(every)), None);
    }

    #[test]
    fn test_what_was_scanned_is_kept_for_the_scanner_that_said_it_alone() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let mut scanned = Scanned::default();
        let blob = "1".repeat(40);
        scanned.hold(
            [(blob.clone(), "quests/a".to_owned())].into(),
            [(blob.clone(), "quests/c".to_owned())].into(),
        );
        let dump = scanned.dump(&statements(&["one;", "two;"]));
        scanned.judge(&dump, &BTreeSet::from([hash_of("two;")]));

        scanned.keep(&repository, Some("one gitleaks")).unwrap();

        let kept = Scanned::kept_in(&repository, Some("one gitleaks"));
        assert_eq!(kept, scanned);
        assert!(kept.flagged(&blob, "quests/a"), "the flagged record");
        assert!(!kept.flagged(&blob, "quests/b"), "the blob at another path");
        assert!(kept.unread(&blob, "quests/c"), "the unread record");
        assert!(
            !kept.unread(&blob, "quests/a"),
            "a flagged record as unread"
        );
        assert!(!kept.flagged(&blob, "quests/c"), "an unread one as flagged");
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
        scanned.hold(
            [("1".repeat(40), "quests/a".to_owned())].into(),
            Versions::new(),
        );

        scanned.keep(&repository, None).unwrap();

        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn test_a_file_that_cannot_be_read_back_whole_is_read_as_nothing_scanned() {
        let folder = Scratch::new().unwrap();
        let repository = Repository::new(folder.path(), &Tools::default());
        let mut scanned = Scanned::default();
        scanned.hold(
            [("1".repeat(40), "quests/a".to_owned())].into(),
            Versions::new(),
        );
        scanned.keep(&repository, Some("one gitleaks")).unwrap();
        let kept = fs::read_to_string(folder.join(SCANNED)).unwrap();

        fs::write(folder.join(SCANNED), &kept[..kept.len() / 2]).unwrap();

        assert_eq!(
            Scanned::kept_in(&repository, Some("one gitleaks")),
            Scanned::default()
        );
    }
}
