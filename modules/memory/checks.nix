# The checks of memory, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  onLinux,
  pkgs,
  ...
}:
let
  # The command's script with the counting's program beside it, where the
  # script looks for it when nothing has built the two into one command.
  kswapdWakes = pkgs.lib.fileset.toSource {
    root = ./.;
    fileset = pkgs.lib.fileset.unions [
      ./kswapd-wakes.sh
      ./kswapd-wakes.awk
      ./kswapd-wakes-test.sh
    ];
  };
in
onLinux {
  # kswapd-wakes, on a file of events and on a stand-in instance whose pipe
  # the test feeds, says each size's wakes and the most frequent wakers,
  # shows a name by its escapes and a waker the kernel has no name for by
  # its pid or the name a later line gives it, lets no name forge an
  # event, counts the
  # lines it can't read, says a spell's wakes when the spell ends and a
  # line cut by its time limit as one event, refuses a second holder, says
  # the spell a stop or its pipe's end cut short, ends when its counting
  # does, and watches a kernel without the newest event. The gawk is the
  # one the command is wrapped with; its pipe's cat is coreutils', which
  # the builder has.
  kswapd-wakes-says-what-it-read =
    pkgs.runCommandLocal "kswapd-wakes-says-what-it-read" { nativeBuildInputs = [ pkgs.gawk ]; }
      ''
        mkdir work && cd work
        ${pkgs.bash}/bin/bash ${kswapdWakes}/kswapd-wakes-test.sh ${kswapdWakes}/kswapd-wakes.sh
        touch $out
      '';
}
