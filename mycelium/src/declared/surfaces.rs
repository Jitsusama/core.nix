//! What proves a surface on a machine, as it declares it: the one
//! program whose word of which of the person's surfaces asks is
//! taken, and the unit it runs in, read by itself, so a shape this
//! build can't read spoils nothing else declared. And what its node
//! takes the person's keys as handed to a cell by: the one program
//! whose word of that is taken, read by itself the same way.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// What a node proves a surface by ([`super::Declared::proves_surfaces`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvesSurfaces {
    /// The unit that program runs in, as the path below the person's
    /// service manager, whole, such as `background.slice/agents.service`.
    pub unit: String,
    /// The program, a whole path, which may be a link only the system
    /// writes: a node reads where it leads at each proof, so a switch
    /// that moves the program moves nothing declared.
    pub program: PathBuf,
}

/// What a node takes the person's keys as handed to a cell by
/// ([`super::Declared::proves_keys`]): the program that hands them
/// on, which runs in whatever window the person opened it in and so
/// in no unit a machine could declare for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvesKeys {
    /// The program, a whole path, which may be a link only the system
    /// writes: a node reads where it leads at each proof, so a switch
    /// that moves the program moves nothing declared.
    pub program: PathBuf,
}

/// The longest unit or program read, in bytes.
const LONGEST: usize = 255;

/// What proves a surface as declared, or none where it isn't in the
/// shape this build reads, its unit is no path below a manager, its
/// program is no whole path, or either is no name a log line says
/// whole ([`said_whole`]), which spoils only it.
pub(super) fn proves_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<ProvesSurfaces>, D::Error> {
    let proves = Option::<serde_json::Value>::deserialize(said)?
        .and_then(|proves| serde_json::from_value::<ProvesSurfaces>(proves).ok());
    Ok(proves.filter(|proves| {
        !proves.unit.starts_with('/')
            && proves.program.is_absolute()
            && said_whole(&proves.unit)
            && proves.program.to_str().is_some_and(said_whole)
    }))
}

/// What a node takes the person's keys as handed on by as declared,
/// or none where it isn't in the shape this build reads, or its
/// program is no whole path or no name a log line says whole
/// ([`said_whole`]), which spoils only it.
pub(super) fn keys_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<ProvesKeys>, D::Error> {
    let proves = serde_json::from_value::<ProvesKeys>(crate::heard::word(said)?).ok();
    Ok(proves.filter(|proves| {
        proves.program.is_absolute() && proves.program.to_str().is_some_and(said_whole)
    }))
}

/// Whether a node's log says `name` whole and as it is written: not
/// empty, 255 bytes at most, and holding no character a log line
/// writes as an escape ([`super::escaped`]). What a machine declares
/// rides in what it tells its realm, so a far end's word is kept at
/// no greater length than that and breaks no line of a log that says
/// it.
fn said_whole(name: &str) -> bool {
    (1..=LONGEST).contains(&name.len()) && !name.chars().any(super::escaped)
}
