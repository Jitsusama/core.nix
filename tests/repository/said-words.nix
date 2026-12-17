# Each program that shows a hypha's record keeps its own copy of the
# words the record's kind, priority, status and stage are said in, since
# its build reads no other program's folder. The copies are held to the
# node's (tests/repository/said-words.py), each difference printed. The
# launcher's copy says no stage, as its rows show none, so it is held to
# the three groups it says. It reads those files alone, so no other
# change reruns it. A copy that lands later joins the list here in the
# change that lands it.
{ lib, pkgs }:
pkgs.runCommandLocal "the-said-words-are-equal-in-every-copy" { } ''
  ${lib.getExe pkgs.python3} ${./said-words.py} \
    ${../../mycelium/src/hyphae/said.json} \
    json:${../../modules/cadence/src/said.json} \
    json:${../../harness/data/hypha-said.json} \
    python:${../../modules/open-quests/record_list.py}:SAID:priority \
    keyed:${../../modules/quickshell/launcher/words/launcher.json}:kind,priority,status
  touch $out
''
