# The check of the program that empties a machine, which checks.nix gathers
# with every other folder's; its opening comment says what each kind of
# check proves. It runs the program as it is kept, against a stand-in
# mycelium: no node, no machine and no carry is in it. The command built
# from the same file (package.nix) is asked for its help, so what a
# person runs is built and starts.
{
  onLinux,
  pkgs,
  ...
}:
let
  command = pkgs.callPackage ./package.nix { };
  # What each file of cases is handed: the program, in the folder the
  # command keeps it in with its parts, the stand-in mycelium and the kit.
  held = builtins.concatStringsSep " " [
    "${command.kept}/a-machine.sh"
    "${../tests/a-node-an-emptying-asks.sh}"
    "${../tests/empties-a-machine-kit.sh}"
  ];
in
onLinux {
  # A session is carried only once its quest is given to the landing
  # machine, four carries are out at once at the most and one more is
  # asked only once one came in, a carry not read back stops the run, a
  # session at work is passed over and never asked, one the person spoke
  # to is asked after the others, and a machine that isn't fit is refused
  # before anything is asked (a-machine.sh). The script is
  # held to each case in ../tests/empties-a-machine.sh (how a session is
  # moved), ../tests/empties-a-machine-asks.sh (whom it asks and where
  # it lands them), ../tests/empties-a-machine-arrives.sh (what it makes
  # of an arrival under way), ../tests/empties-a-machine-brings.sh (what
  # it says a carry brought of a session's scratch),
  # ../tests/empties-a-machine-keeps.sh (what it keeps of what stayed
  # and says of letting the machine go),
  # ../tests/empties-a-machine-again.sh (how it goes round its sessions
  # again), ../tests/empties-a-machine-at-once.sh (how many carries
  # it has out at once), ../tests/empties-a-machine-together.sh (how it
  # moves the sessions of one quest together) and
  # ../tests/empties-a-machine-refused.sh (what it says of a carry
  # that failed at a step), whose stand-in mycelium
  # (../tests/a-node-an-emptying-asks.sh) and sleep, laid by their kit
  # (../tests/empties-a-machine-kit.sh), go ahead of any other on its
  # path, which the built command's own tools would not let them.
  mycelium-empties-a-machine-each-carry-read-back =
    pkgs.runCommandLocal "mycelium-empties-a-machine-each-carry-read-back"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${../tests/empties-a-machine.sh} ${held}
        bash ${../tests/empties-a-machine-asks.sh} ${held}
        bash ${../tests/empties-a-machine-arrives.sh} ${held}
        bash ${../tests/empties-a-machine-brings.sh} ${held}
        bash ${../tests/empties-a-machine-keeps.sh} ${held}
        bash ${../tests/empties-a-machine-again.sh} ${held}
        bash ${../tests/empties-a-machine-at-once.sh} ${held}
        bash ${../tests/empties-a-machine-together.sh} ${held}
        bash ${../tests/empties-a-machine-refused.sh} ${held}
        ${pkgs.lib.getExe command} --help | grep -qx USAGE
        touch "$out"
      '';
}
