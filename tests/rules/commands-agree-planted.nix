# The wrappers commands-agree-refuses-an-unlisted-unit-option plants at the
# root of a tree for commands-agree to read, and builds the programs it
# gives the check from: one whose programs' names Nix works out in part,
# one for each of a list, each running the text given here, which the check
# can only read as built; another such, whose programs the check is given
# none of; and two that spell no name at all.
{
  lib,
  writeShellApplication,
  writeShellScriptBin,
  # What each act runs.
  text,
}:
{
  acts = lib.listToAttrs (
    map
      (
        act:
        lib.nameValuePair "planted-act-${act}" (writeShellApplication {
          name = "planted-act-${act}";
          inherit text;
        })
      )
      [
        "one"
        "two"
      ]
  );
  door = act: writeShellScriptBin "planted-door-${act}" "exec true";
  passed = name: writeShellApplication { inherit name text; };
  handed = name: writeShellScriptBin name text;
}
