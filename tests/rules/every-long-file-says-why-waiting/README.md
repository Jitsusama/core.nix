# Long Files Waiting to Say Why

The files past 800 lines and the folders of more than 40 entries that were
over before every-long-file-says-why, each waiting to be split by what changes
for one reason, or to say why it stays whole. The check fails on one that's
split, says why or is gone, so the list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
