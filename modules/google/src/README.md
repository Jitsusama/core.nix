# Google's Source

One module for each thing the daemon reads of the account or holds of it:
the account and its token (`account.rs`, `token.rs`, `watch.rs`), asking
Google (`api/`), the calendar and the rows the shell draws of it
(`calendar.rs` and the `calendar_*` files), the mail (`mail.rs`,
`compose.rs`, `files.rs`), Drive and its documents (`drive.rs`,
`document_rows.rs`, `saves.rs`), Meet (`meet.rs`), the people they name
(`people.rs`), what the shell is told and asks (`state.rs`, `daemon.rs`,
`ask.rs`, `rows.rs`, `ready.rs`), and what the mycelium is told: its counts
(`receptor.rs`) and what its cells sense (`sense.rs`, `sense/`). `lib.rs`
names each in a line, and `bin/` holds the crate's other programs.

Many entries because each module is one part of the one account, its tests
in a file beside it, and the daemon (`main.rs`) joins nearly every one:
grouping them into folders by kind would split a part from the tests that
hold it and the calendar's rows from the meetings they draw. A part that
grows parts of its own takes a folder, as `api/`, `watch/` and `sense/`
have.
