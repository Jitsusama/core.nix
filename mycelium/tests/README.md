# Tests

Tests of the `mycelium` command as its own process, for what only shows
across one: what it reads from its environment, what it leaves on disk,
and how much memory it holds.
The rest of the tests sit beside the code they prove, in `src/`.

Many entries because cargo builds a test of its own only from an entry
right in this folder, and each is one thing the command does across a
process, named for it, so two sharing a file would hide one from a
reader.

Each file is named for what the command does in it and says what it
holds in its own opening comment, as a folder's entry file does for
the folder. A list a case reads opens by saying what it is and which
case holds it to the sources. This note lists no file and no case,
so a new one adds no line here.
