# What the check of a start on a hypha a session holds lays before its case
# runs (checks/sessions.nix, a-start-on-a-held-hypha-goes-to-its-session):
# the harness's decider and the realm's mycelium stood in, and the files
# each notes its asks in. The mycelium is laid on the PATH by its name,
# through bash, since the sandbox has no env at the path its first line
# names. Kept apart so that file stays under its length.
{ lib, pkgs }:
''
  export SPAWN_DECIDE=${../tests/stand-ins/spawn-decide.sh} DECIDED=$PWD/decided
  export STARTED=$PWD/started-there
  touch $DECIDED $STARTED
  mkdir stood-in
  printf '#!%s\nexec %s %s "$@"\n' ${lib.getExe pkgs.bash} ${lib.getExe pkgs.bash} \
    ${../tests/stand-ins/mycelium-notes.sh} > stood-in/mycelium
  chmod +x stood-in/mycelium
  export PATH=$PWD/stood-in:${lib.makeBinPath [ pkgs.bash ]}:$PATH
''
