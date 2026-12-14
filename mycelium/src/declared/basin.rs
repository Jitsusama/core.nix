//! The basin a machine is lent from, as it declares it, read by
//! itself, so a name this build can't read spoils nothing else.

use serde::Deserialize;

/// The longest name a basin is read by, a DNS label's.
const BASIN_LONGEST: usize = 63;

/// A basin as declared, or none where it isn't a name as a DNS label is
/// one, lower-case letters, digits and hyphens, at most 63 of them,
/// starting and ending with no hyphen, which spoils only the basin, never
/// the rest of what's declared.
pub(super) fn basin_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<String>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|basin| basin.as_str().map(str::to_owned))
        .filter(|name| {
            (1..=BASIN_LONGEST).contains(&name.len())
                && !name.starts_with('-')
                && !name.ends_with('-')
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        }))
}
