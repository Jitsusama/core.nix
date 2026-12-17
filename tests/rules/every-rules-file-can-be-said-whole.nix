# The check that every folder's rules, its AGENTS.md, are short enough for
# the harness to say to a session whole: every-rules-file-can-be-said-whole.py,
# beside this, says what counts. It's core's alone, unlike the rules beside
# it, since the limit it holds is its own harness's. It first sees the rule
# judge a planted tree and name just the file past the limit that doesn't
# wait, the one grown past its figure, the one shrunk under it and the two
# that wait for nothing, past a file at the limit, one held at its figure,
# a long file that isn't rules and one under .git.
{
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
let
  # The planted tree's waiting list: one grown, one shrunk, one held, one
  # that fits now and one that's gone.
  planted = writeText "planted.json" (
    builtins.toJSON {
      "fits/AGENTS.md" = 17;
      "gone/AGENTS.md" = 17;
      "grown/AGENTS.md" = 20;
      "held/AGENTS.md" = 20;
      "shrunk/CLAUDE.md" = 20;
    }
  );
  # What to do about a file that's too long, as the rule says it.
  way =
    "eep what a session must hold to, move what explains how it works to the folder's "
    + "README.md or docs/, and take out each rule whose reason has gone.";
  # What the rule says of the planted tree.
  said = writeText "said" ''
    grown/AGENTS.md is 21 KB and waits at 20 KB, which only falls: to add to it, take as much out. K${way}
    new/AGENTS.md is 17 KB, past the 16 KB a session is told whole: k${way}
    shrunk/CLAUDE.md waits at 20 KB but is 18 KB: lower its figure on the waiting list to that.
    fits/AGENTS.md waits at 17 KB but can be said whole now: take it off the waiting list.
    gone/AGENTS.md waits at 17 KB but is gone: take it off the waiting list.
  '';
in
{
  # The repository's tree, as its flake sees it.
  src,
  # Each rules file past the limit before the rule, with its size in whole
  # kilobytes while it's shortened. The check fails on a file grown past its
  # figure, and on one a kilobyte under it until the figure is lowered.
  waiting ? { },
  name ? "every-rules-file-can-be-said-whole",
}:
# Kept in Nix because its lines only lay out the planted tree, a size a
# file, and run the rule twice; the rule itself lives in
# every-rules-file-can-be-said-whole.py.
runCommandLocal name { } ''
  mkdir -p planted/{at,fits,grown,held,new,shrunk,.git}
  truncate -s 16384 planted/at/AGENTS.md
  truncate -s 100 planted/fits/AGENTS.md
  truncate -s 20481 planted/grown/AGENTS.md
  truncate -s 20480 planted/held/AGENTS.md
  truncate -s 16385 planted/new/AGENTS.md
  truncate -s 18000 planted/shrunk/CLAUDE.md
  truncate -s 30000 planted/at/README.md planted/.git/AGENTS.md
  if ${lib.getExe python3} ${./every-rules-file-can-be-said-whole.py} planted ${planted} 2> heard; then
    echo "every-rules-file-can-be-said-whole passed a planted tree holding rules too long" >&2
    exit 1
  fi
  diff ${said} heard
  ${lib.getExe python3} ${./every-rules-file-can-be-said-whole.py} ${import ../lib/as-stored.nix src} ${writeText "waiting.json" (builtins.toJSON waiting)}
  touch $out
''
