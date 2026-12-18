# run-subtests, for the dev shell: some of a VM test's subtests, run on its
# driver in seconds. run-subtests.py says how it's used, and its tests are
# run-subtests-test.py, run-subtests-quarantine-test.py and
# run-subtests-folder-test.py, which pytest runs as checks.nix says. ruff and mypy read the program and its tests through
# `nix fmt`, at their strictest, so the writers' own flake8 pass is left off.
# It reads the net's quarantine list with quarantine-list's program quarantine-at, put
# in place of the word the program names it by.
{ callPackage, writers }:
let
  list = callPackage ../../modules/quarantine-list/programs/package.nix { };
  program = builtins.replaceStrings [ "@quarantineAt@" ] [ "${list}/bin/quarantine-at" ] (
    builtins.readFile ./run-subtests.py
  );
in
writers.writePython3Bin "run-subtests" { doCheck = false; } program
