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
//! this reads it as a path that names nothing. A file only told, as the
//! status is, shows text alone ([`shown`]).

use serde::{Deserialize, Deserializer, Serializer};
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

/// The path `text` keeps, as [`text`] wrote it. A `%` no two hex digits
/// follow, as only a hand could leave, stands for itself.
pub fn path(text: &str) -> PathBuf {
    let Some(kept) = text.strip_prefix(ODD) else {
        return PathBuf::from(text);
    };
    let mut bytes = Vec::with_capacity(kept.len());
    let mut left = kept.as_bytes();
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
    PathBuf::from(OsString::from_vec(bytes))
}

/// A path as text alone, with U+FFFD where it isn't UTF-8, for a file
/// people and the desktop read and the guard never reads a path back from.
pub fn shown<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&path.to_string_lossy())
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
