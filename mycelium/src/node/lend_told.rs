//! What pi is told of a lend this machine's lender refused and no
//! machine beside it lent either.

/// What pi is told of a lend refused for `why` that no machine beside this
/// one lent either: what each said, as `unlent` holds it, or that no link
/// reaches one.
pub(super) fn none_beside(why: &str, unlent: &[String]) -> String {
    if unlent.is_empty() {
        format!("{why}; and no link reaches a room beside it")
    } else {
        format!("{why}; and no room beside it lent: {}", unlent.join("; "))
    }
}
