# Files Waiting to Stand Alone

The files that still name what builds on core.nix in one of the spellings
`tests/repository/stands-alone-waits.nix` lists, each with how many of its
lines do. Each is an example in a test or a comment, and a made-up name in
its place takes the file off. The check fails on a file holding more, on
one not here, and on one holding fewer until its count here is lowered.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes lowering or
taking off different entries never meet in one file. Lower a count when a
file says fewer, delete the entry at none, and never raise one.
