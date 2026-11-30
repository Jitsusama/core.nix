# Scripts Waiting to Meet Shellcheck at Its Strictest

The scripts breaking shellcheck's four optional checks that find faults before
every-script-meets-shellcheck-at-its-strictest, each with how many findings,
waiting while each is fixed. The check fails on a file holding more, and on
one holding fewer until its count here is lowered, so the list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
