//! What proves a surface on a machine, as it declares it: the one
//! program whose word of which of the person's surfaces asks is
//! taken, and the unit it runs in, read by itself, so a shape this
//! build can't read spoils nothing else declared.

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

/// What proves a surface as declared, or none where it isn't in the
/// shape this build reads, its unit is no path below a manager, or
/// its program is no whole path, which spoils only it.
pub(super) fn proves_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<ProvesSurfaces>, D::Error> {
    let proves = Option::<serde_json::Value>::deserialize(said)?
        .and_then(|proves| serde_json::from_value::<ProvesSurfaces>(proves).ok());
    Ok(proves.filter(|proves| {
        !proves.unit.is_empty() && !proves.unit.starts_with('/') && proves.program.is_absolute()
    }))
}
