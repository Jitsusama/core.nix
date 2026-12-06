# The checks of the portal, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  compilesForMacos,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  self,
  ...
}:
let
  # An account with the portal on a Linux machine.
  home = account (bareNixos [
    { home-manager.sharedModules = [ self.homeModules.portal ]; }
  ]);
in
# Its tests join a cell on a pseudo-terminal, which the checks' builders,
# all Linux, have.
onLinux {
  # The portal's tests run as it builds: the command itself, run on a
  # pseudo-terminal against a node standing in, opens the one cell a name
  # means the full width of the window over its one line, and with no
  # name the first that needs Joel or the finder where none does, sends
  # what's typed to the cell in the keyboard modes the cell asked for, says on
  # the line each cell that comes to need Joel as the node says it, keeps
  # Escape the cell's and stops the typing by Shift+Escape, closes by :q
  # leaving the cell running, and ends as the join does; the line gives
  # way in one order as the window narrows; and a name no cell or several
  # answer to, a node that isn't answering and a line with no terminal
  # are each refused in the terminal kit's three parts.
  portal-opens-a-held-cell = pkgs.callPackage ./package.nix { };
  # The launcher lists a desktop entry as a program and gives one that
  # asks for a terminal a terminal, so the portal's is what puts it a row
  # away, and it names no cell, which is what opens the one that needs
  # Joel.
  portal-is-a-program-the-launcher-opens =
    let
      entry = home.xdg.desktopEntries.portal or { };
    in
    holds "portal-is-a-program-the-launcher-opens"
      (
        "An account with the portal should list it as a program, Portal, that runs in a "
        + "terminal with no cell named, and its entry runs: ${entry.exec or "no entry"}"
      )
      (
        entry.name or "" == "Portal"
        && entry.terminal or false
        && entry.noDisplay or null != true
        && lib.hasSuffix "-portal-opens" (entry.exec or "")
      );
  # A portal the launcher opened that failed keeps its window until
  # Return, with a stand-in for the portal (tests/portal-opens.sh).
  portal-keeps-a-failure-in-its-window =
    pkgs.runCommandLocal "portal-keeps-a-failure-in-its-window" { }
      ''
        ${lib.getExe pkgs.bash} ${./tests/portal-opens.sh} ${./opens.sh}
        touch $out
      '';
  # The portal builds again for a change to the language's waits, and for
  # no other: the key language changes most often for the launcher's lists,
  # and each rebuild of the portal runs its tests on a pseudo-terminal and
  # moves its clippy and macOS checks with it.
  portal-builds-again-only-for-its-waits =
    let
      built = language: (pkgs.callPackage ./package.nix { inherit language; }).drvPath;
      said = builtins.readFile ../keys/language.toml;
      given = built ../keys/language.toml;
      wait = (builtins.fromTOML said).timing.wait;
      waiting =
        builtins.replaceStrings
          [ "\nwait = ${toString wait}\n" ]
          [
            "\nwait = ${toString (wait + 1)}\n"
          ]
          said;
      acting = said + ''

        [acts.an-act-for-the-check]
        command = "an-act-for-the-check"
        kinds = ["list"]
      '';
      moved = words: built (builtins.toFile "language.toml" words) != given;
      says = words: lib.boolToString (moved words);
    in
    holds "portal-builds-again-only-for-its-waits" (
      "The portal's derivation should move with the language's waits and only with them: "
      + "for a new act it moved (${says acting}), for a longer wait it moved (${says waiting})."
    ) (!moved acting && moved waiting);
  # clippy finds nothing in the portal, its tests included.
  portal-passes-clippy = passesClippy "portal-passes-clippy" (pkgs.callPackage ./package.nix { });
  # A Mac opens cells too, and no check runs on a Mac, so clippy reads the
  # portal as macOS would compile it.
  portal-compiles-for-macos = compilesForMacos "portal-compiles-for-macos" (
    pkgs.callPackage ./package.nix { }
  );
}
