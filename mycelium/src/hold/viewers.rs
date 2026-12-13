//! What a hold's record says its viewers draw, as one that isn't its
//! holder reads it. A terminal about to join reads it to know whether
//! its holder takes such names at all, since a holder that doesn't
//! know their frame stops reading the terminal that sent it.

use std::ffi::OsStr;
use std::path::Path;

use serde::Deserialize;

use super::Held;
use crate::hosted_attach::viewer;

/// What a hold's record says of what its viewers draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// Nothing, its record bearing no such key: its holder reads no
    /// such names, and takes their frame as one it doesn't know.
    Unsaid,
    /// The names every terminal joined to it now said its viewer
    /// draws; none where no terminal is joined or one of them said
    /// none.
    Names(Vec<String>),
}

/// What the record at `record` says its hold's viewers draw, read as
/// [`super::recorded`] reads it. None where that reads no hold there,
/// or where the names break the shape a viewer's list has
/// ([`viewer::named`]): only a holder's own word is taken, and a
/// holder writes no other.
#[must_use]
pub fn kept(record: &Path) -> Option<Kept> {
    #[derive(Deserialize)]
    struct Said {
        #[serde(flatten)]
        _held: Held,
        viewers_say: Option<Vec<String>>,
    }
    let (said, _) = super::read_whole(record)?;
    let Said { viewers_say, .. } = serde_json::from_slice(&said).ok()?;
    let Some(names) = viewers_say else {
        return Some(Kept::Unsaid);
    };
    // Read as the list a terminal says them in, so a name that holds
    // a comma, or none at all, is no list a holder wrote.
    viewer::named(Some(OsStr::new(&names.join(","))))
        .ok()
        .filter(|shaped| *shaped == names)
        .map(Kept::Names)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    /// A hold's record as a holder writes one, `more` its last keys.
    fn record(more: &str) -> String {
        format!(
            concat!(
                r#"{{"id":"ab12","command":["pi"],"folder":"/","holder":1,"pid":2,"#,
                r#""since":"2026-12-13T22:00:00Z"{more}}}"#
            ),
            more = more
        )
    }

    /// What [`kept`] reads of a record that says `said`.
    fn read(said: &str) -> Option<Kept> {
        let dir = tempfile::tempdir().expect("a folder");
        let at = dir.path().join("ab12.json");
        fs::write(&at, said).expect("the record is written");
        kept(&at)
    }

    // A holder of a build that reads no names writes no such key, and
    // one joining must tell it from a holder nobody says names to: the
    // first stops reading a terminal that says them.
    #[test]
    fn a_record_with_no_such_key_says_its_holder_reads_no_names() {
        assert_eq!(
            read(&record("")),
            Some(Kept::Unsaid),
            "wanted: a record that bears no `viewers_say` read as Unsaid"
        );
    }

    // The key is always written, `[]` where no terminal says a name,
    // so the key itself is the holder's word that it reads them.
    #[test]
    fn a_record_says_the_names_its_holder_wrote_and_none_as_none() {
        assert_eq!(
            read(&record(r#","viewers_say":[]"#)),
            Some(Kept::Names(Vec::new())),
            "wanted: `[]` read as the key with no names"
        );
        assert_eq!(
            read(&record(r#","viewers_say":["status","wide-2"]"#)),
            Some(Kept::Names(vec!["status".to_owned(), "wide-2".to_owned()])),
            "wanted: the names as written, in the order written"
        );
    }

    // Whoever asks is answered a holder's word or nothing: a record
    // that reads as no hold, or whose names no holder would write,
    // says neither that its holder reads names nor that it doesn't.
    #[test]
    fn a_record_no_holder_wrote_says_nothing_of_its_viewers() {
        for (said, why) in [
            ("no json".to_owned(), "what is no JSON"),
            (json!({"viewers_say": []}).to_string(), "no hold beside it"),
            (json!([["status"]]).to_string(), "a list for a record"),
            (record(r#","viewers_say":"status""#), "a word for a list"),
            (record(r#","viewers_say":[""]"#), "a name of no bytes"),
            (record(r#","viewers_say":["a,b"]"#), "a comma in a name"),
            (record(r#","viewers_say":["Status"]"#), "an upper case"),
            (record(r#","viewers_say":["edit"]"#), "attach's own"),
            (record(r#","viewers_say":["a","a"]"#), "one said twice"),
            (
                record(r#","viewers_say":["a","b","c","d","e","f","g","h","i"]"#),
                "a ninth",
            ),
        ] {
            assert_eq!(read(&said), None, "wanted: {why} read as nothing");
        }
        let dir = tempfile::tempdir().expect("a folder");
        let at = dir.path().join("ab12.json");
        assert_eq!(kept(&at), None, "wanted: no record there read as nothing");
        let elsewhere = dir.path().join("cd34.json");
        fs::write(&elsewhere, record(r#","viewers_say":[]"#)).expect("a record is written");
        std::os::unix::fs::symlink(&elsewhere, &at).expect("a link is made");
        assert_eq!(
            kept(&elsewhere),
            Some(Kept::Names(Vec::new())),
            "wanted: the record itself read"
        );
        assert_eq!(kept(&at), None, "wanted: a link to it read as nothing");
    }
}
