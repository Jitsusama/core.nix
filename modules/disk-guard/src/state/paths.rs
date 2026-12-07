//! Paths in the files the guard keeps and tells. JSON holds only text,
//! and serde refuses a path that isn't UTF-8, as a folder unpacked from
//! an old archive is named: one such path among a file's lost the whole
//! file, at every save, for as long as the folder stood.
//!
//! A file the guard reads again keeps each path exactly ([`text`] and
//! [`path`], through [`keys`], [`each`], [`one`] and [`maybe`]). One that
//! is UTF-8 is kept as it is, as every file before held it. One that isn't
//! is kept as a NUL, which no path holds, and then its bytes, each that
//! isn't text, and each `%`, as `%` and two hex digits: it reads back to
//! the byte, a person still reads most of it, and a guard from before
//! this reads it as a path that names nothing, so what it protected
//! there, a keep or a scratch folder's last open, protects nothing
//! under that guard. A file only told, as the status is of its disks,
//! shows text alone ([`shown`]). The status's holders are read back,
//! by the command line to mark them and by the desktop to act on
//! them, so each tells its bytes beside its text ([`told`]).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Cow;
use std::ffi::OsString;
use std::fmt::Write;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

/// What opens a path kept by its bytes: no path holds a NUL.
const ODD: char = '\0';

/// `path` as a file the guard reads again keeps it.
pub fn text(path: &Path) -> String {
    let bytes = path.as_os_str().as_bytes();
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    let mut kept = String::from(ODD);
    for chunk in bytes.utf8_chunks() {
        for letter in chunk.valid().chars() {
            match letter {
                '%' => kept.push_str("%25"),
                letter => kept.push(letter),
            }
        }
        for byte in chunk.invalid() {
            // Writing to a string never fails.
            let _ = write!(kept, "%{byte:02X}");
        }
    }
    kept
}

/// The path `kept` keeps, as [`text`] wrote it. A text opened by a NUL
/// that [`text`] never wrote, as only a hand could leave, is the path
/// it spells, NUL and all, which names nothing: read as bytes it would
/// be the path another text keeps, and of two keys of a map so read
/// the later took the earlier's place with no word.
pub fn path(kept: &str) -> PathBuf {
    let Some(odd) = kept.strip_prefix(ODD) else {
        return PathBuf::from(kept);
    };
    let mut bytes = Vec::with_capacity(odd.len());
    let mut left = odd.as_bytes();
    while let [first, rest @ ..] = left {
        let escaped = (*first == b'%')
            .then(|| rest.split_at_checked(2))
            .flatten()
            .and_then(|(digits, after)| {
                let digits = std::str::from_utf8(digits).ok()?;
                Some((u8::from_str_radix(digits, 16).ok()?, after))
            });
        let (byte, after) = escaped.unwrap_or((*first, rest));
        bytes.push(byte);
        left = after;
    }
    let read = PathBuf::from(OsString::from_vec(bytes));
    if text(&read) == kept {
        read
    } else {
        PathBuf::from(kept)
    }
}

/// A path as text alone, with U+FFFD where it isn't UTF-8, where a file
/// people and the desktop read names a path nothing reads back from it.
pub fn shown<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&path.to_string_lossy())
}

/// A path a file tells and is read back for, flattened into the record
/// naming it: `path` its text, as [`shown`] tells it, and, only where it
/// isn't UTF-8, `path_raw` its bytes beside it, as a journal's line
/// holds them. Read back by the text alone it is another folder's name,
/// a replacement character where the byte was.
pub mod told {
    use super::{Cow, Deserialize, Deserializer, OsStrExt, OsString, OsStringExt};
    use super::{Path, PathBuf, Serialize, Serializer};

    #[derive(Serialize)]
    struct Told<'a> {
        path: Cow<'a, str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        path_raw: Option<&'a [u8]>,
    }

    #[derive(Deserialize)]
    struct Read {
        path: String,
        #[serde(default)]
        path_raw: Option<Vec<u8>>,
    }

    pub fn serialize<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
        let told = Told {
            path: path.to_string_lossy(),
            path_raw: path.to_str().is_none().then(|| path.as_os_str().as_bytes()),
        };
        told.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PathBuf, D::Error> {
        let read = Read::deserialize(deserializer)?;
        Ok(match read.path_raw {
            Some(bytes) => PathBuf::from(OsString::from_vec(bytes)),
            None => PathBuf::from(read.path),
        })
    }
}

/// One path, kept exactly.
pub mod one {
    use super::{Deserialize, Deserializer, Path, PathBuf, Serializer};

    pub fn serialize<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&super::text(path))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PathBuf, D::Error> {
        Ok(super::path(&String::deserialize(deserializer)?))
    }
}

/// A path there may be none of, kept exactly.
pub mod maybe {
    use super::{Deserialize, Deserializer, PathBuf, Serializer};

    pub fn serialize<S: Serializer>(
        path: &Option<PathBuf>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match path {
            Some(path) => serializer.serialize_some(&super::text(path)),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<PathBuf>, D::Error> {
        let kept = Option::<String>::deserialize(deserializer)?;
        Ok(kept.as_deref().map(super::path))
    }
}

/// A list or a set of paths, each kept exactly.
pub mod each {
    use super::{Deserialize, Deserializer, PathBuf, Serializer};

    pub fn serialize<'a, P, S>(paths: &'a P, serializer: S) -> Result<S::Ok, S::Error>
    where
        &'a P: IntoIterator<Item = &'a PathBuf>,
        S: Serializer,
    {
        serializer.collect_seq(paths.into_iter().map(|path| super::text(path)))
    }

    pub fn deserialize<'de, P, D>(deserializer: D) -> Result<P, D::Error>
    where
        P: FromIterator<PathBuf>,
        D: Deserializer<'de>,
    {
        let kept = Vec::<String>::deserialize(deserializer)?;
        Ok(kept.iter().map(|text| super::path(text)).collect())
    }
}

/// A map by path, each key kept exactly.
pub mod keys {
    use super::{Deserialize, Deserializer, PathBuf, Serializer};
    use serde::Serialize;
    use std::collections::BTreeMap;

    pub fn serialize<'a, M, V, S>(map: &'a M, serializer: S) -> Result<S::Ok, S::Error>
    where
        &'a M: IntoIterator<Item = (&'a PathBuf, &'a V)>,
        V: Serialize + 'a,
        S: Serializer,
    {
        serializer.collect_map(
            map.into_iter()
                .map(|(path, value)| (super::text(path), value)),
        )
    }

    pub fn deserialize<'de, M, V, D>(deserializer: D) -> Result<M, D::Error>
    where
        M: FromIterator<(PathBuf, V)>,
        V: Deserialize<'de>,
        D: Deserializer<'de>,
    {
        let kept = BTreeMap::<String, V>::deserialize(deserializer)?;
        Ok(kept
            .into_iter()
            .map(|(text, value)| (super::path(&text), value))
            .collect())
    }
}
