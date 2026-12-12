# This Machine's Own Addresses: A Minded Link

`minding.rs` holds the asking of a link's machine for a word as this
machine's addresses move, and `path.rs` what such a link reads and
writes through. Both are kept apart from `../moved.rs` so the file
that watches the addresses stays under eight hundred lines, as are
the tests in `tests/` for the same reason.
