# What niri starts to show a file on the desktop here, for open-file and
# open-sent (show-file.sh): kitty holding Neovim as view.lua sets it.
# Neovim is the bare program, never the account's wrapped one, so no plugin
# of the account's comes with it.
{
  coreutils,
  kitty,
  neovim-unwrapped,
  wl-clipboard,
  writeShellApplication,
}:
writeShellApplication {
  name = "show-file";
  runtimeInputs = [
    coreutils
    kitty
    neovim-unwrapped
    # What Neovim copies a selection to the session's clipboard with.
    wl-clipboard
  ];
  runtimeEnv.SHOW_FILE_VIEW = "${./view.lua}";
  # niri starts it with the session's PATH, which it has no use of, and
  # Neovim then finds no program there to run.
  inheritPath = false;
  text = builtins.readFile ./show-file.sh;
}
