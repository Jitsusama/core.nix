# What a node's act runs to put text on the clipboard of the desktop here
# (copy-text.sh), with what niri starts to hold it (copy-held.sh). It takes
# niri as the machine's own, since it asks that niri's socket.
{
  callPackage,
  coreutils,
  findutils,
  niri,
  wl-clipboard,
  writeShellApplication,
}:
let
  held = writeShellApplication {
    name = "copy-held";
    runtimeInputs = [
      coreutils
      wl-clipboard
    ];
    # niri starts it with the session's PATH, which it has no use of.
    inheritPath = false;
    text = builtins.readFile ./copy-held.sh;
  };
in
writeShellApplication {
  name = "copy-text";
  runtimeInputs = [
    coreutils
    findutils
    held
    niri
    (callPackage ./desktop-session.nix { })
  ];
  # An act hands its command no environment, so nothing is inherited to
  # add to.
  inheritPath = false;
  # No clipboard tool is named, so the program asks niri whatever the
  # environment of whoever starts it says. A Mac's build of it is
  # copy-text-mac.nix.
  text = ''
    clipboard=
  ''
  + builtins.readFile ./copy-text.sh;
}
