//! The one unit whose asking carries a session off a machine, as
//! the machine declares it, read by itself, so a shape this build
//! can't read spoils nothing else declared.

/// The longest unit's name read, in bytes: the most a carry a
/// program asks says of the unit that asks.
const LONGEST: usize = 128;

/// The unit a machine's sessions leave by as declared
/// ([`super::Declared::leaves_by`]), or none where it is no unit's
/// own name ([`named`]), which spoils only it.
pub(super) fn unit_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<String>, D::Error> {
    let unit = crate::heard::word(said)?;
    let unit = unit.as_str().map(str::to_owned);
    Ok(unit.filter(|unit| named(unit)))
}

/// Whether `unit` is a unit's own name, the last part of its path
/// below a service manager, as a node compares it with the unit an
/// asker runs in: not empty, [`LONGEST`] bytes at most, no path, and
/// holding no space nor any character a log line writes as an
/// escape ([`super::escaped`]).
fn named(unit: &str) -> bool {
    let plain = |c: char| !(c == '/' || c.is_whitespace() || super::escaped(c));
    (1..=LONGEST).contains(&unit.len()) && unit.chars().all(plain)
}
