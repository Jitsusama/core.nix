# Skips Waiting to Run or Fail

The test files holding skips that pass a test that didn't run before
every-test-runs-or-fails, each with how many, waiting while each test runs
where it can and fails where it can't. The check fails on a file holding more,
and on one holding fewer until its count here is lowered, so the list only
shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file.
