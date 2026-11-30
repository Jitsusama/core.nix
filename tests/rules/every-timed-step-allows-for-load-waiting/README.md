# Timed Steps Waiting to Allow for Load

The test files holding bounds at idle on how long a step took before
every-timed-step-allows-for-load, each with how many, waiting while each comes
to allow for how busy the host is. The check fails on a file holding more, and
on one holding fewer until its count here is lowered, so the list only
shrinks.

Each entry is a file of its own, named for the path it waits on, each "/" as
"+", as `tests/rules/waiting.nix` reads them, so two changes adding or taking
off different entries never meet in one file. Many entries because each is a
file of its own, so a change touches only the entries it changes.
