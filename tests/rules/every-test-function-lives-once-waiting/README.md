# Test Functions Waiting to Live Once

The test files holding functions copied from another before
every-test-function-lives-once, each with how many, waiting while each copy
moves to the test library. Rust files' #[cfg(test)] modules are read from
2026-11-11, so the copies in them wait here too. The check fails on a file
holding more, and on one holding fewer until its count here is lowered, so the
list only shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
