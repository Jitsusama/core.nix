//! A quest's attachments: listed a line a file, each line a JSON
//! object; the list read whole or a piece an ask, as a text is; and
//! each file of it read by the name the list gives, on the terms a
//! document is sent on.

use std::path::Path;

use super::{HOVERS, KESTRL, asked, kept, write};
use crate::wire::{Document, Kept};

/// The name the list of a quest's attachments is asked by.
const LIST: &str = "attachments";

/// Writes `text` as kestrel's attachment `name` in `store`.
fn attach(store: &Path, name: &str, text: impl AsRef<[u8]>) {
    write(store, &format!("{KESTRL}/attachments/{name}"), text);
}

// A quest that keeps its documents home keeps its attachments home:
// their list and each file of it are answered by the record alone.
#[test]
fn a_quest_that_keeps_its_documents_home_keeps_its_attachments_home() {
    let (dir, documents) = kept("---\ndocuments: home\n---\n", HOVERS);
    attach(dir.path(), "NOTES.md", "a note\n");

    for name in [LIST, "attachments/NOTES.md"] {
        assert_eq!(
            asked(&documents, name),
            Ok(Document::Kept(Kept::Home)),
            "wanted {name} kept home with the quest's documents"
        );
    }
}
