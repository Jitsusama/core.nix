# Failed Reads Waiting to Say Why

The files holding reads whose failure is taken as nothing before
every-failed-read-says-why, each with how many, waiting while each says it
couldn't read or says why a file not there holds nothing. The check fails on a
file holding more, and on one holding fewer until its count here is lowered,
so the list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
