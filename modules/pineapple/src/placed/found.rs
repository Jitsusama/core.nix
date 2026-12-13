//! What one read finds at a record's place, for whoever weighs it and
//! then writes there.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

/// What one read of a record's place found.
#[derive(Debug, PartialEq)]
pub(crate) enum There {
    /// No file, or a link that leads to none: no record is kept
    /// under this name yet, and a write there takes the link's
    /// place.
    Nothing,
    /// A file that is no record: no JSON (no bytes, a torn record
    /// or bytes that are no text, each of which a power loss may
    /// leave of a record unsynced), or JSON that is no object.
    NoRecord,
    /// The record that reads there, a JSON object.
    Record(Value),
}

impl There {
    /// What is at `path`, by one read of it, so whoever says what
    /// was there says what was read.
    ///
    /// # Errors
    ///
    /// Why what is there couldn't be read, naming it. It may be
    /// whole, a stop since resumed or widened, so it is never taken
    /// for one to write over.
    pub(crate) fn at(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(read) => Ok(serde_json::from_slice(&read)
                .ok()
                .filter(Value::is_object)
                .map_or(Self::NoRecord, Self::Record)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::Nothing),
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!(
                    "what is kept at {} can't be read, so it is left as it is: {error}",
                    path.display()
                ),
            )),
        }
    }

    /// The record found, where one was.
    fn record(self) -> Option<Value> {
        match self {
            Self::Record(record) => Some(record),
            Self::Nothing | Self::NoRecord => None,
        }
    }
}

/// The record that reads at `path`, which is a JSON object. Nothing
/// there answers none, as does what is no record
/// ([`There::NoRecord`]): no stop, so whoever reads a place by this
/// weighs and marks records.
///
/// # Errors
///
/// As [`There::at`] fails.
pub(crate) fn there(path: &Path) -> io::Result<Option<Value>> {
    There::at(path).map(There::record)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn one_read_says_whether_a_record_no_record_or_nothing_is_at_a_place() {
        let folder = std::env::temp_dir().join(format!("pineapple-there-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("folder.json")).expect("a folder in a record's place");
        std::os::unix::fs::symlink(folder.join("nowhere"), folder.join("link.json"))
            .expect("a link to nothing");
        let whole = json!({"id": "s1", "shadow": false});
        let written = whole.to_string();
        let rows: [(&str, &[u8], There); 10] = [
            ("whole", written.as_bytes(), There::Record(whole.clone())),
            ("torn", b"{\"id\": \"s", There::NoRecord),
            ("cut", b"{\"words\": \"caf\xc3", There::NoRecord),
            ("shut", b"{\"words\": \"caf\xc3\"}", There::NoRecord),
            ("empty", b"", There::NoRecord),
            ("list", b"[]", There::NoRecord),
            ("null", b"null", There::NoRecord),
            ("number", b"7", There::NoRecord),
            ("text", b"\"a\"", There::NoRecord),
            ("truth", b"true", There::NoRecord),
        ];
        for (name, kept, want) in rows {
            let path = folder.join(format!("{name}.json"));
            fs::write(&path, kept).expect("what is kept there");
            let read = There::at(&path).expect("it reads");
            let record = there(&path).expect("it reads");
            let weighed = match &want {
                There::Record(record) => Some(record),
                There::Nothing | There::NoRecord => None,
            };
            assert!(
                read == want && record.as_ref() == weighed,
                "{name}, {:?}: only a JSON object is a record, and any other \
                 file, bytes that are no text among them, is no record, which \
                 is none to whoever weighs records: {read:?} {record:?}",
                String::from_utf8_lossy(kept)
            );
        }
        for name in ["absent", "link"] {
            let path = folder.join(format!("{name}.json"));
            let read = There::at(&path).expect("it reads as nothing");
            assert!(
                read == There::Nothing && there(&path).expect("as none").is_none(),
                "{name}: no file, or a link to none, is nothing there, apart from \
                 a file that is no record: {read:?}"
            );
        }
        let path = folder.join("folder.json");
        let (read, record) = (There::at(&path), there(&path));
        let names = |why: &io::Error| {
            let why = why.to_string();
            why.contains("folder.json") && why.contains("can't be read, so it is left as it is")
        };
        assert!(
            read.as_ref().is_err_and(names) && record.as_ref().is_err_and(names),
            "what can't be read is neither: it fails, naming the place, so it is \
             never written over as holding nothing: {read:?} {record:?}"
        );
        fs::remove_dir_all(&folder).expect("the case's folder goes");
    }
}
