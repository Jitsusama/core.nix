//! The arrangements root's list declares for a node: the authors
//! whose requests in a repository are answered in the person's name
//! with no press of theirs, as the machine's own configuration lays
//! them.
//!
//! The list is a file root alone can change ([`file_of`]), read once
//! as the node starts and written by nothing a session runs: no ask
//! at the socket and no link makes an arrangement that says it was
//! declared ([`BY`]). No file declares nothing; so does one that
//! isn't root's to the last folder of its way, one past its bounds
//! and one that is no list, the log saying why. An entry that reads
//! as no arrangement is left out by itself, the log naming it by its
//! place.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::Deserialize;
use serde_json::json;
use serde_json::value::RawValue;

use super::PERSON;
use crate::record::arrangement::{Arrangement, Key, Mode};

/// What an arrangement the list declared says made it. No ask says
/// it, and one a link brought says it only from the machine that
/// made this one.
pub(in crate::node) const BY: &str = "declared";

/// The surface an arrangement the list declared names: no surface of
/// the person's was proved for it.
const SURFACE: &str = "list";

/// The one account whose list is taken: root.
pub(super) const ROOT: u32 = 0;

/// How many bytes of the list are read at the most.
const HOLDS: u64 = 1 << 16;

/// How many arrangements the list declares at the most.
const MOST: usize = 256;

/// Where root's list for `realm`'s node lies.
pub(super) fn file_of(realm: &str) -> PathBuf {
    PathBuf::from(format!("/etc/mycelium/arranged-{realm}.json"))
}

/// One entry of the list: what an ask to arrange says, less what the
/// node writes itself. One that says more than this is none.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    host: String,
    author: String,
    repository: String,
    paths: Vec<String>,
    mode: Mode,
}

/// What the list at `file` declares, each an arrangement of the
/// node's person that stands, made at `now`, in the order of its
/// key: none where there is no file, and none, the log saying why,
/// where an account other than `declarers` could change it or it
/// isn't a list within its bounds. Of two entries by one key the
/// first stands.
pub(super) fn read(file: &Path, declarers: &[u32], now: Timestamp) -> Vec<Arrangement> {
    let said = match text_of(file, declarers) {
        Ok(None) => return Vec::new(),
        Ok(Some(text)) => listed(&text),
        Err(why) => Err(why),
    };
    let said = match said {
        Ok(said) => said,
        Err(why) => {
            said!(
                "{} isn't taken as root's list of arrangements ({why}); it declares \
                 nothing, and each one an earlier list declared is ended",
                file.display()
            );
            return Vec::new();
        }
    };
    let mut declared: BTreeMap<Key, Arrangement> = BTreeMap::new();
    let mut left = Vec::new();
    for (place, entry) in (1_usize..).zip(&said) {
        match arrangement(entry.get(), now) {
            Some(one) if !declared.contains_key(&one.key()) => {
                declared.insert(one.key(), one);
            }
            _ => left.push(place.to_string()),
        }
    }
    if !left.is_empty() {
        said!(
            "{} holds {} entries that read as no arrangement of their own; each is left \
             out, and it covers nothing: counted from one, the list's {}",
            file.display(),
            left.len(),
            left.join(", ")
        );
    }
    if !declared.is_empty() {
        said!(
            "{}, root's list, declares {} arrangements, which this node keeps as the \
             person's with no press of theirs",
            file.display(),
            declared.len()
        );
    }
    declared.into_values().collect()
}

/// The text of `file` where no account but `declarers` can change
/// what its way names, none where there is no file; refused, saying
/// why, where another could or it holds more than [`HOLDS`] bytes.
fn text_of(file: &Path, declarers: &[u32]) -> Result<Option<Vec<u8>>, String> {
    match fs::symlink_metadata(file) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    }
    crate::declared::sealed(file, declarers)?;
    let opened = fs::File::open(file).map_err(|error| error.to_string())?;
    let mut text = Vec::new();
    (opened.take(HOLDS.saturating_add(1)))
        .read_to_end(&mut text)
        .map_err(|error| error.to_string())?;
    if text.len() as u64 > HOLDS {
        return Err(format!("it holds more than {HOLDS} bytes"));
    }
    Ok(Some(text))
}

/// The entries `text` lists, each as its own text; refused where it
/// is no list or lists more than [`MOST`].
fn listed(text: &[u8]) -> Result<Vec<Box<RawValue>>, String> {
    let said: Vec<Box<RawValue>> =
        serde_json::from_slice(text).map_err(|error| format!("it is no list: {error}"))?;
    if said.len() > MOST {
        return Err(format!("it lists more than {MOST} arrangements"));
    }
    Ok(said)
}

/// The arrangement the entry `said` declares at `now`, read as the
/// type reads any so nothing past a bound is kept, or none.
fn arrangement(said: &str, now: Timestamp) -> Option<Arrangement> {
    let entry: Entry = serde_json::from_str(said).ok()?;
    let whole = json!({
        "person": PERSON,
        "host": entry.host,
        "author": entry.author,
        "repository": entry.repository,
        "paths": entry.paths,
        "mode": entry.mode,
        "state": "stands",
        "by": BY,
        "surface": SURFACE,
        "at": now,
    });
    serde_json::from_value(whole).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::arrangement::State;

    /// The accounts a case's list is taken from: its own among them,
    /// since a case can lay nothing as root.
    fn declarers() -> Vec<u32> {
        vec![ROOT, 65534, rustix::process::getuid().as_raw()]
    }

    /// A folder said as it leads, past any link, and the list in it.
    fn a_list() -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let real = folder.path().canonicalize().expect("the folder");
        (folder, real.join("arranged-work.json"))
    }

    fn now() -> Timestamp {
        "2026-12-14T15:00:00Z".parse().expect("an instant")
    }

    /// What the list's entry for `author` says, to `mode`.
    fn entry(author: &str, mode: &str) -> serde_json::Value {
        json!({"host": "harbour.example", "author": author, "repository": "harbour/tide",
            "paths": [], "mode": mode})
    }

    // The list is the person's word laid by their machine's own
    // configuration, so each entry is kept as theirs, standing, and
    // says what made it: no press, and no surface proved.
    #[test]
    fn each_entry_of_roots_list_is_an_arrangement_of_the_person_that_stands() {
        let (_folder, file) = a_list();
        let said = json!([entry("wren", "post"), entry("tern", "show")]);
        fs::write(&file, said.to_string()).expect("a list");
        let declared = read(&file, &declarers(), now());
        let says: Vec<_> = declared
            .iter()
            .map(|one| (one.author.as_str(), one.mode, one.state, one.at))
            .collect();
        assert_eq!(
            says,
            [
                ("tern", Mode::Show, State::Stands, now()),
                ("wren", Mode::Post, State::Stands, now())
            ],
            "each entry is one that stands, made as the node read it"
        );
        for one in &declared {
            assert_eq!(
                (one.person.as_str(), one.by.as_str(), one.surface.as_str()),
                ("person", "declared", "list"),
                "it is the person's, and says the list declared it"
            );
            assert_eq!(one.from, None, "it is made at this node");
        }
    }

    // A list a session could write would post in the person's name
    // for any author, so one that another account can change is not
    // taken at all, and neither is one that is no list or past its
    // bounds: each declares nothing, and the log says why.
    #[test]
    fn a_list_another_account_could_change_or_that_is_no_list_declares_nothing() {
        let (_folder, file) = a_list();
        fs::write(&file, json!([entry("wren", "post")]).to_string()).expect("a list");
        assert_eq!(
            read(&file, &[ROOT, 65534], now()),
            Vec::new(),
            "a list the case's own account can write is taken"
        );
        let logged = crate::lines::said_holding("isn't taken as root's list of arrangements");
        assert!(
            logged
                .iter()
                .any(|line| line.contains("arranged-work.json")),
            "the log doesn't say the list isn't taken: {logged:?}"
        );
        for text in ["{}".to_owned(), "7".to_owned(), "[".to_owned()] {
            fs::write(&file, &text).expect("a file");
            assert_eq!(
                read(&file, &declarers(), now()),
                Vec::new(),
                "«{text}» is read as a list"
            );
        }
        let many: Vec<_> = (0..=MOST)
            .map(|place| entry(&format!("wren{place}"), "post"))
            .collect();
        fs::write(&file, json!(many).to_string()).expect("a list");
        assert_eq!(
            read(&file, &declarers(), now()),
            Vec::new(),
            "a list of more than the most is taken"
        );
        fs::remove_file(&file).expect("it goes");
        assert_eq!(
            read(&file, &declarers(), now()),
            Vec::new(),
            "no file declares one"
        );
    }

    // An entry that says more than the node reads may be one a newer
    // list narrowed, so it is none rather than one read in part; the
    // others stand, and the log names the one left out by its place.
    #[test]
    fn an_entry_that_reads_as_no_arrangement_is_left_out_by_itself_and_named_by_its_place() {
        let (_folder, file) = a_list();
        let mut more = entry("tern", "post");
        more["until"] = json!("2027-01-01T00:00:00Z");
        let mut said_how = entry("gull", "post");
        said_how["by"] = json!("press");
        let said = json!([
            more,
            entry("wren", "post"),
            entry("-wren", "post"),
            entry("Wren", "show"),
            said_how,
            entry("gull", "decline")
        ]);
        fs::write(&file, said.to_string()).expect("a list");
        let declared = read(&file, &declarers(), now());
        let says: Vec<_> = declared
            .iter()
            .map(|one| (one.author.as_str(), one.mode))
            .collect();
        assert_eq!(
            says,
            [("wren", Mode::Post)],
            "the one whole entry stands, the first of two by its key"
        );
        let logged = crate::lines::said_holding("read as no arrangement of their own");
        assert!(
            logged
                .iter()
                .any(|line| line.ends_with("counted from one, the list's 1, 3, 4, 5, 6")),
            "the log doesn't name the five left out by their places: {logged:?}"
        );
    }
}
