# kswapd-wakes, which says what kswapd was woken for when it is more than
# a page (kswapd-wakes.sh says how, and nixos.nix why).
{
  coreutils,
  gawk,
  writeShellApplication,
}:
writeShellApplication {
  name = "kswapd-wakes";
  # coreutils for mkdir, rmdir and cat; gawk counts the events.
  runtimeInputs = [
    coreutils
    gawk
  ];
  # The counting's program is a file of its own, which the script finds
  # beside itself where nothing names it.
  text = ''
    counting=${./kswapd-wakes.awk}
  ''
  + builtins.readFile ./kswapd-wakes.sh;
}
