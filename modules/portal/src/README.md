# The Portal's Source

One module for each thing the window reads, holds or draws: the node and
what it is asked (`node.rs`, `reach.rs`, `far.rs`), the cells it names and
what is found across them (`cells.rs`, `quests.rs`, `lines.rs`, `wrote.rs`,
`talks.rs`, `receptors.rs`), the cells he opened, as his editor's buffers
(`buffers.rs`), the cell joined and its screen (`cell.rs`,
`pty.rs`, `watched.rs`, `view.rs`), its session's record as a page
(`record.rs`), what Vim's keys do on that screen
(`words.rs`, `seek.rs`, `select.rs`, `folds.rs`, `outline.rs`), where a key
goes (`modes.rs`, `keys.rs`, `chords.rs`, `language.rs`, `mouse.rs`), and
what is drawn (`frame.rs`, `line.rs`, `finder.rs`, `verbs.rs`, `help.rs`,
`theme.rs`). `lib.rs` names each in a line.

Many entries because each module is one part of the one window, and
`window.rs` joins nearly every one of them: grouping them into folders by
kind would split the loop from the parts it reads at each turn, and a key's
meaning from the screen it acts on. A part that grows parts of its own takes
a folder, as `modes/` and `window/` have. The cases that open a whole
window sit in `window/tests/`, a file for each thing they hold it to, and
what more than one of those files reads a window by is in `window/tests.rs`.
