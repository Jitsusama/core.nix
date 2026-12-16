//! Which machine made one, as another machine's node said it: how
//! the word is read, and what reads as a machine's name.

/// The longest name a machine is kept as having been made by, as
/// another machine's node says it.
const LONGEST: usize = 255;

/// Which machine made one, as another machine's node said it
/// ([`super::Machine::made_by`]), or none where the word isn't a machine's
/// name, as a hostname is: letters, digits, dots and dashes, starting
/// with neither, and no longer than [`LONGEST`]. So a newer
/// node's word costs its record only this, never the whole machine,
/// and what can't be read is never taken as a name. The rule is the
/// one a node's own record of its maker is read by, less its bar on
/// a dot (`may_be_machine` and `sibling_name` in
/// [`crate::share::exchange`]), kept here as a second copy: a change
/// to either wants the other read. A name only this lets through
/// buys nothing, since the word is held to the very name a node
/// read by the stricter rule.
pub(super) fn heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    let named = |name: &str| {
        name.len() <= LONGEST
            && name
                .bytes()
                .next()
                .is_some_and(|first| first.is_ascii_alphanumeric())
            && (name.bytes())
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    };
    Ok(match crate::heard::misread::word("made_by", said)? {
        serde_json::Value::String(name) if named(&name) => Some(name),
        other => {
            crate::heard::misread::lost("made_by", &other);
            None
        }
    })
}
