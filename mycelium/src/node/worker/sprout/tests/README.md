# A Sprout's Tests, by Area

The tests of `../../sprout.rs` past those in `../tests.rs`, one file
to an area, each a module of `tests.rs` that shares its helpers.

Many entries because each area is kept out of `../tests.rs`, so that
file's tests grow no further, and has a file of its own, so two
areas sharing one would hide one from a reader.

Each file is named for what its cases share and says what it holds
in its own opening comment. This note lists no file and no case,
so a new one adds no line here.
