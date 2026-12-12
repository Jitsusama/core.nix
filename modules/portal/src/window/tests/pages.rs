//! What a window hears of a page handed to its opener, made by hand
//! for the cases of more than one file, so what the opener says back
//! is named in one place.

use super::*;

/// What the window hears as the opener handed the page at
/// `target` ends: how it `went`, how the copier of its whole file
/// ended where that is why, and why no copy was made where the
/// words its look carried opened in a copy's place.
pub(super) fn page_ended(
    target: &str,
    went: Result<(), String>,
    code: Option<i32>,
    uncopied: Option<&str>,
) -> Told {
    let (target, uncopied) = (target.to_owned(), uncopied.map(str::to_owned));
    Told::Opened(Pointed::Page(opener::Opened {
        target,
        went,
        code,
        uncopied,
    }))
}
