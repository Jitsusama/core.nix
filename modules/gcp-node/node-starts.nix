# The node as a made machine's mycelium account runs it, of the realm and
# lending from the maker root kept of the metadata (node-starts.sh). A
# file of its own so a machine's unit and the checks running its cases
# build the very same program (checks.nix); only the mycelium it starts
# can be another, for a test's stand-in. What differs by who makes the
# machine is given here and written into the program: the network its
# node guards by name, or none, and where each feed its lender sends is
# written, a word for each as the feed's name, `=` and its folder, in
# the order they are given to the node. The kit comes from the unit's
# environment, since only the machine builds that kit.
{
  pkgs,
  mycelium,
  guards ? null,
  feeds ? [ ],
}:
pkgs.writeShellApplication {
  name = "mycelium-node";
  runtimeInputs = [ pkgs.coreutils ];
  text = ''
    mycelium=${pkgs.lib.getExe mycelium}
    maker=${pkgs.lib.getExe (import ./node-maker.nix { inherit pkgs; })}
    nix=${pkgs.lib.getExe pkgs.nix}
    guards=${pkgs.lib.escapeShellArg (if guards == null then "" else guards)}
    feeds=${pkgs.lib.escapeShellArg (pkgs.lib.concatStringsSep " " feeds)}
    ${builtins.readFile ./node-starts.sh}
  '';
}
