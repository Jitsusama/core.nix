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

`names.rs` holds a level a table says as `name`, one part of a
unit's path spelt by whoever senses it, as a branch's name is. A line
of such a shape is taken with each part a unit's part may be, at its
longest too, and refused where its unit is above every named shape,
deeper than any, or names where the table lists words. A `name` is a
level's kind and never a field's, and the refusal of a level of no
kind names it beside `id` and `stamp`. A sense of a named unit whole
is taken, one above a shape that holds no name past it too, and one
above nothing but names is refused, saying a named unit is told only
to a sense of that very unit. A named unit that rested is kept under
a table that still names it.
