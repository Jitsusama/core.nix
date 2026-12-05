//! Quests as `mycelium hyphae` reads them.

/// `text` as a terminal is shown it.
#[must_use]
pub fn for_a_terminal(text: &str) -> String {
    text.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    // A document is another's words, a worker's among them, read from
    // another machine's store: what a terminal would follow in it is
    // shown, never followed.
    #[test]
    fn a_document_shown_on_a_terminal_steers_nothing() {
        let shown = for_a_terminal("# Dives\n\tfast\u{1b}[2J\u{202e}\rand low\n");
        assert_eq!(
            shown, "# Dives\n\tfast\\u{1b}[2J\\u{202e}\\rand low\n",
            "each line and tab as written, each control and format character escaped"
        );
    }
}
