# What the Python Quest Backup Left Here

The quest backup was Python before it was Rust, and machines still carry
chains and dumps the Python version made. These two files are some of
those, kept so the tests can check that the Rust version still reads them.

- `python-dump.sql` is the dump Python 3.13's sqlite3 `iterdump` wrote of
  the store `memory.rs`'s tests build. Its facts need quoting and one runs
  over two lines, the store's counter runs ahead of its rows, and it has
  the index pi's store has. The Rust dump must match it byte for byte, and
  seeding a store from it must give that store back. A change to that
  store needs Python to write the dump again from the same statements.
- `python-chain.bundle` is a git bundle of the `age/mac` branch the Python
  version pushed for a Mac home holding one quest, two rules and two
  facts, backed up twice. The second time the README's title changed and
  the pieces were 256 bytes, so the chain holds one whole bundle and one
  in four pieces. It's sealed to the recipient of age's `tagtest` plugin,
  so it opens with `-j tagtest` and nothing secret is kept here.
  `src/restore/tests.rs`'s `a_chain_the_python_version_sealed_restores`
  opens it and restores it into a Linux home.
