# What the Crate's Sources May Not Hold

One test program, `cargo test --test sources`, whose cases read the
crate's sources alone and call no code of it. `main.rs` holds the
helpers more than one module reads (the walk of `src`, a source read
as far as its tests, a line that is a comment alone struck) and the
cases of those helpers; each other file is a module of it by subject.

Each module is named for its subject and says what it holds in its
own opening comment. This note lists no file and no case, so a new
one adds no line here.
