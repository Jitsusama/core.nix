# The check that every module of a machine repository says in its opening
# what of its owner's it holds, so one any machine could use is seen to
# belong in core, for any repository built on core, as
# `core.lib.everyModuleSaysWhoseItIs pkgs`: every-module-says-whose-it-is.py,
# beside this, says what counts. Core runs it on no tree of its own, holding
# nothing of an owner's. It first sees the rule judge a planted repository,
# as every-module-says-whose-it-is.sh says.
{
  bash,
  lib,
  python3,
  runCommandLocal,
  writeText,
}:
{
  # The repository's tree, as its flake sees it.
  src,
  # What the owner's things are called, each a regular expression as Python
  # reads one, since core names nothing that builds on it.
  names,
  # The owner, as a failure says it.
  whose,
  # The folders whose folders are each a module, from the tree's top.
  under ? [ "modules" ],
  # The files of a module whose opening is read, by name: the comment one
  # begins with, or a note's front matter, else its title and first
  # paragraph.
  openings ? [
    "home.nix"
    "nixos.nix"
    "darwin.nix"
    "system.nix"
    "package.nix"
    "README.md"
    "SKILL.md"
  ],
  # The modules that wait, each with the points it waits on: `says`, its
  # opening naming nothing of its owner's, and `holds`, a reader having
  # found it to hold what any machine could use whatever it names. The check
  # fails on a module waiting on `says` that says, and on one that's gone.
  waiting ? { },
  name ? "every-module-says-whose-it-is",
}:
runCommandLocal name { } ''
  ${lib.getExe bash} ${./every-module-says-whose-it-is.sh} ${lib.getExe python3} \
    ${./every-module-says-whose-it-is.py} ${import ../lib/as-stored.nix src} \
    ${writeText "settings.json" (
      builtins.toJSON {
        inherit
          names
          openings
          under
          waiting
          whose
          ;
      }
    )}
  touch $out
''
