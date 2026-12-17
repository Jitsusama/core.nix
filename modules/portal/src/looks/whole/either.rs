//! A look that has both a copy and its whole words. A session's
//! own look names where its file lies in a quest's folder even
//! where its want carries every word of it, so the portal knew two
//! ways to the file and took only the copy: one written again
//! since the look was raised, or not shared to his machine yet,
//! opened nothing while its words lay in hand (Joel pressed a
//! look of a file of 6,610 bytes and was told its bytes weren't
//! the look's, 2026-12-12). His launcher opens such a look by its
//! words, so the two differed. Here the copy still goes first,
//! since it is the file as it stands, and the words open where no
//! copy is made. Those are the file as its look was raised, and
//! one written again since reads otherwise now: why no copy was
//! made goes with them, so the line can say which he is reading.

use super::{Carried, Folders, Short, written};

/// What was made of a look's whole file for the opener: where it
/// lies, and why no copy was made where it is the words the look
/// carried that lie there in a copy's place.
#[derive(Debug, PartialEq, Eq)]
pub struct Made {
    pub at: String,
    pub uncopied: Option<String>,
}

impl From<String> for Made {
    fn from(at: String) -> Self {
        let uncopied = None;
        Self { at, uncopied }
    }
}

/// The copy where one was made, or else the words the look's want
/// carried whole, written out: they are the file as its session
/// raised it, which is what it pointed him at. Where those can't
/// be written either, why the copy wasn't made is what is said,
/// since that is what its session is told of.
pub(super) fn or_words(
    copied: Result<String, Short>,
    folders: &Folders,
    carried: &Carried,
) -> Result<Made, Short> {
    let short = match copied {
        Ok(at) => return Ok(at.into()),
        Err(short) => short,
    };
    match written(folders, carried) {
        Ok(at) => Ok(Made {
            at,
            uncopied: Some(short.why),
        }),
        Err(_) => Err(short),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::wrote::Folder;

    #[test]
    fn a_look_with_both_opens_by_its_words_where_no_copy_is_made() {
        let folder = Folder::of("looks-whole-either");
        let at = Folders {
            quests: folder.0.join("quests"),
            copies: folder.0.join("portal/looks"),
        };
        let carried = |words: &str| Carried {
            ending: "md".to_owned(),
            words: words.to_owned(),
        };
        let short = || Short {
            why: "it isn't in the hypha's folder here yet".to_owned(),
            ended: Some(66),
        };
        // A copy that was made is what opens, and nothing is written.
        let made = or_words(Ok("/copies/plan.md".to_owned()), &at, &carried("hello"));
        assert_eq!(made, Ok("/copies/plan.md".to_owned().into()), "the copy");
        assert!(!at.copies.exists(), "words were written beside a copy");
        // One that wasn't gives way to the words, under their sum,
        // and why it wasn't goes with them.
        let sum = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        let words = at.copies.join(format!("{sum}.md"));
        let wrote = or_words(Err(short()), &at, &carried("hello"));
        let stood_in = Made {
            at: words.to_string_lossy().into_owned(),
            uncopied: Some(short().why),
        };
        assert_eq!(wrote, Ok(stood_in), "the words in the copy's place");
        assert_eq!(fs::read_to_string(&words).ok().as_deref(), Some("hello"));
        // Words that open nowhere leave why the copy wasn't made,
        // with how the copier ended, for its session to be told.
        let neither = or_words(Err(short()), &at, &carried("#!/bin/sh\n"));
        assert_eq!(neither, Err(short()), "the copy's own why");
    }
}
