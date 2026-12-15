# The check of the program that empties a machine, which checks.nix gathers
# with every other folder's; its opening comment says what each kind of
# check proves. It runs the program as it is kept, against a stand-in
# mycelium: no node, no machine and no carry is in it.
{
  onLinux,
  pkgs,
  ...
}:
onLinux {
  # A session is carried only once its quest is given to the landing
  # machine, the next is asked only once the one before is read back whole,
  # a carry not read back stops the run, a session at work or one the
  # person is at is passed over and never asked, and a machine that isn't
  # fit is refused before anything is asked (a-machine.sh). The script is
  # held to each case in ../tests/empties-a-machine.sh, whose stand-in
  # mycelium and sleep go ahead of any other on its path.
  mycelium-empties-a-machine-one-session-at-a-time =
    pkgs.runCommandLocal "mycelium-empties-a-machine-one-session-at-a-time"
      { nativeBuildInputs = [ pkgs.jq ]; }
      ''
        bash ${../tests/empties-a-machine.sh} ${./a-machine.sh}
        touch "$out"
      '';
}
