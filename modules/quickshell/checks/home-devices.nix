# The checks of the launcher's Home, the house's devices with their controls,
# which the folder's checks.nix gathers with every other place's; its opening
# comment says why each place keeps its own.
{
  account,
  copied,
  graphical,
  noFonts,
  pkgs,
  qs,
  ranJudged,
  shellFolderLint,
  singleton,
  verdict,
  ...
}:
{
  # The launcher's Home lists each device as net's daemon serves it ready, steps
  # from the thermostat into its controls and from Mode into its values, finds a
  # value by its control's name, and runs a value's act as its Return would, no
  # Return pressed: drawn at once, put back with the daemon's words when refused,
  # and drawn before the change is told (modules/quickshell/tests/home-devices.qml),
  # over a stand-in for the daemon, with niri stood in. It runs under the throw
  # guard, so a handler that throws fails it.
  home-lists-the-house-and-sets-it =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "home-lists-the-house-and-sets-it" { } ''
      mkdir -p launcher runtime/daemons && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      ${copied [
        "Daemon.qml"
        "Options.qml"
        "Words.qml"
        "launcher/Home.qml"
        "launcher/Provider.qml"
        "launcher/ReadyRows.qml"
        "launcher/words.json"
      ]}
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        function spawn(command) { }
      ''} Niri.qml
      cp ${../tests/home-devices.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      ${ranJudged qs}
      ${verdict}
      touch $out
    '';
}
