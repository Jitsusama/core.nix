# What the Book Owes a Hold That Lives: Tests Kept Apart

Two modules of `../tests.rs`, kept apart so that file stays short.

`bounded.rs` holds the tests of the most the book holds past its
bound: the bound bites only once the node has settled, the holds
started or named longest ago go first, a start with an older one of
its hold within the bound is spared, a start dated far ahead ranks by
when its hold was named, and what the bound lets go leaves the file
at the next start kept. With them are the books read back from a long
file that only they use.

`slept.rs` holds the tests of a node that judged nothing for a day,
as a machine asleep does: it lets nothing go for an hour again, and a
file written whole in that hour is written again once the hour has
let its dead go.
