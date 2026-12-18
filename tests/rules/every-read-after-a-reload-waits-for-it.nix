# The check that a file read right after its reload waits for the load that
# reload began, in a repository's QML and the JavaScript beside it, for core
# and for any repository built on it, as
# `core.lib.everyReadAfterAReloadWaitsForIt pkgs`:
# every-read-after-a-reload-waits-for-it.py, beside this, says what counts. It
# first sees the rule judge a planted shell file,
# every-read-after-a-reload-waits-for-it-planted.qml.in, and name just its twelve
# reads from before a reload: by a view that waits for its first load alone,
# one handed in, one that doesn't preload however it's waited for, one waited
# for too soon, one whose waiting is bound, and one with no name in its own
# handler; past a view that waits on every read, a load waited for, a read
# whose answer is dropped, one in another function and the words of a comment,
# a string, a pattern and a template.
{
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
let
  # The planted file's reads from before a reload, each marked NAMED there.
  said = writeText "said" ''
    shell/Reads.qml:44
    shell/Reads.qml:51
    shell/Reads.qml:52
    shell/Reads.qml:57
    shell/Reads.qml:63
    shell/Reads.qml:69
    shell/Reads.qml:75
    shell/Reads.qml:82
    shell/Reads.qml:83
    shell/Reads.qml:88
    shell/Reads.qml:95
    shell/Reads.qml:103
  '';
in
{
  # The repository's tree, as its flake sees it.
  src,
  # How many reads from before a reload each file held before the rule, while
  # its view comes to wait. The check fails on a file holding more, and on
  # one holding fewer until its count is lowered.
  waiting ? { },
  name ? "every-read-after-a-reload-waits-for-it",
}:
# Kept in Nix because its lines only lay out store paths Nix names (the
# planted file, the rule and the tree) and run the rule twice; the rule
# itself lives in every-read-after-a-reload-waits-for-it.py.
runCommandLocal name { } ''
  mkdir -p planted/shell
  cp ${./every-read-after-a-reload-waits-for-it-planted.qml.in} planted/shell/Reads.qml
  echo '{}' > none.json
  if ${lib.getExe python3} ${./every-read-after-a-reload-waits-for-it.py} planted none.json 2> heard; then
    echo "every-read-after-a-reload-waits-for-it passed a planted file holding reads from before a reload" >&2
    exit 1
  fi
  # A run naming nothing still reaches the diff, which then shows what the
  # rule said instead.
  grep -o 'shell/Reads.qml:[0-9][0-9]*' heard > named || true
  if ! diff ${said} named; then
    echo "every-read-after-a-reload-waits-for-it named other reads of the planted file than those from before a reload; it said:" >&2
    cat heard >&2
    exit 1
  fi
  ${lib.getExe python3} ${./every-read-after-a-reload-waits-for-it.py} ${import ./as-stored.nix src} ${writeText "waiting.json" (builtins.toJSON waiting)}
  touch $out
''
