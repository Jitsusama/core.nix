# The checks of the launcher's row for the record of open work, which the
# folder's checks.nix gathers with every other place's; its opening comment
# says why each place keeps its own.
{
  account,
  copied,
  graphical,
  noFonts,
  pkgs,
  qs,
  shellFolderLint,
  singleton,
  ...
}:
{
  # The row that opens the record of open work's page
  # (../../open-quests/OpenWork.qml), with the launcher shut and niri stood
  # in: told the page, one row typing finds by its name and by the words for
  # what it shows, whose Return shuts the launcher and opens that page alone;
  # told none, no row (modules/quickshell/tests/open-work-row.qml).
  open-work-is-a-row-return-opens =
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "open-work-is-a-row-return-opens" { } ''
      mkdir -p launcher runtime && chmod -R 700 runtime
      cp ${../../../tests/lib/Expect.js} Expect.js
      ${copied [
        "Words.qml"
        "launcher/Provider.qml"
        "launcher/words.json"
      ]}
      cp ${../../open-quests/OpenWork.qml} launcher/OpenWork.qml
      cp ${(account graphical).xdg.configFile."quickshell/Theme.qml".source} Theme.qml
      cp ${singleton "Niri.qml" ''
        property var spawned: []
        function spawn(command) { spawned = spawned.concat([command]); }
      ''} Niri.qml
      cp ${../tests/open-work-row.qml} shell.qml
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
