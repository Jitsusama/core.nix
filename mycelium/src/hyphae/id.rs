//! How a hypha's id begins, for the readers that know one among other
//! names by its opening letters alone: a presence from before presences
//! said their hypha names it among what it owns.

/// Whether `text` begins as a hypha's id does: `QEST-`, as each was
/// minted while the tool was named quest, or `HYPH-`.
#[must_use]
pub fn begins_id(text: &str) -> bool {
    text.starts_with("QEST-") || text.starts_with("HYPH-")
}
