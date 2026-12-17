# The Sources' Cases Kept Apart

Each file here is a module of the tests in `../tests.rs` and shares
their helpers.

`stays.rs` holds what a source's `stays` says and what a table that
says it wrongly is refused for: a unit stays by the word its first
part is, and beneath it, and neither the word beside it nor another
source's stays; and a table is refused where `stays` is an empty
list, no list, a word twice, a word in capitals, a list within a
list, `null`, or a word no unit of the source may open with after
its source.
