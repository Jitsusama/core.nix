# What Each Check Proves

One file for each of core's checks, named for it, holding what it proves as a
sentence's predicate, wrapped however it reads best. `checks.nix` puts each in
its check's `meta.description`, and `every-check-says-what-it-proves` fails on
a check with none, a description naming no check, and a file here that isn't
one. A check added says what it proves in a file of its own here.

The folder is read whole, by `tests/repository/descriptions.nix`, since its
files are one list's entries rather than connections to follow. It was one
table once, which nearly every change adding a check edited, so changes
describing checks near each other conflicted; a file for each means two
changes meet only when they describe the same check.

Many entries because each check's description is a file of its own: the folder
grows with the checks rather than splitting by what each is for.
