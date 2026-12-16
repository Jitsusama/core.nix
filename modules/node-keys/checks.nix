# The checks of node-keys, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
# It keeps sshd's keys on a NixOS machine, and builds only on Linux.
onLinux {
  # Its tests run as it builds, against a stand-in for the metadata's
  # asker: sshd lets in only the two keys the provider made for the
  # machine, kept on the first boot that keeps them, where only root may
  # write, synced, the folder holding them synced again by each later run
  # and a sync that fails said apart; the metadata isn't asked again once
  # kept, and nothing is kept from an answer cut off partway; each way an
  # ask failed is said once as it fails; mycelium's key is held to its end
  # of the link, running the system's own mycelium after a switch in place
  # while every other line stays byte for byte, and worker's to a
  # terminal; and nobody is let in once the metadata holds more than plain
  # words, a key of more than one line or with a carriage return, or a key
  # said after boot. The two cases that make a sync fail, and the one
  # whose line can't be written again, pass untried for a builder running
  # as root or ignoring modes, each saying so in the build's log.
  node-keys-lets-in-the-providers-keys-alone = pkgs.callPackage ./package.nix { };

  # clippy finds nothing in node-keys, its tests included.
  node-keys-passes-clippy = passesClippy "node-keys-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );
}
