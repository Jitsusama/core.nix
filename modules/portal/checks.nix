# The checks of the portal, which checks.nix gathers with every other
# folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
  compilesForMacos,
  graphical,
  holds,
  lib,
  macWorkstation,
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
  # name the first that needs Joel, where none does the one he was in
  # last and the finder where that is gone or unkept, sends
  # what's typed to the cell in the keyboard modes the cell asked for,
  # says on the line how many cells need Joel, where this one stands
  # among them and the chord to the next, as the node says each, holds
  # an end he didn't ask for until Return where asked to, stops the
  # typing by Escape, which the line names at rest, and sends the cell
  # Escape for Shift+Escape, closes by :q leaving the cell running, and ends as
  # the join does; the window, given a shell that draws for a cell,
  # stands Normal's block on its screen and moves it by Vim's keys and
  # a count; the line gives
  # way in one order as the window narrows; each window answers the
  # daemon interface at a socket of its own with one record of how it
  # stands, and shows a cell asked for there by a process that runs for
  # no pi session, refusing one a session's command asks and staying
  # where it was, and hands its window a line to say asked for there the
  # same way, refusing words that are no one line; and a name no cell or
  # several
  # answer to, a node that isn't answering and a line with no terminal
  # are each refused in the terminal kit's three parts.
  portal-opens-a-held-cell = pkgs.callPackage ./package.nix { };
  # The account's entry for the portal is all this reads: that it's a
  # program shown, asking for a terminal, and runs the portal with no
  # cell named, its end held and what isn't there yet waited for, which
  # is what opens the cell that needs Joel, keeps a failure in the window
  # and has a row pressed just after a boot open. That the launcher lists
  # such an entry and gives it a terminal is the launcher's to prove.
  portal-is-listed-as-a-terminal-program =
    let
      entry = home.xdg.desktopEntries.portal or { };
      runs = entry.exec or "";
    in
    holds "portal-is-listed-as-a-terminal-program"
      (
        "An account with the portal should list it as a program, Ostiole, found by portal "
        + "too, that runs in a terminal as `portal --hold --wait` with no cell named, and "
        + "its entry runs: ${runs}"
      )
      (
        entry.name or "" == "Ostiole"
        && entry.settings.Keywords or "" == "portal;"
        && entry.terminal or false
        && entry.noDisplay or null != true
        && lib.hasPrefix "${builtins.storeDir}/" runs
        && lib.hasSuffix "/bin/portal --hold --wait" runs
      );
  # The machine's node takes the portal's word that Joel's keys went to a
  # cell by the link only root writes to the portal among the account's
  # packages (home.nix), which leads to the portal only where those
  # packages hold it, on a Mac as on Linux, since nix-darwin keeps the
  # same link. A home that no system holds knows no such link and names
  # none. What a machine then declares of it is mycelium's to prove
  # (mycelium-declares-what-says-where-keys-go).
  portal-is-named-as-saying-where-his-keys-go =
    let
      working = modules: account (bareNixos ([ self.nixosModules.workstation ] ++ modules));
      told = working [ ];
      named = told.jitsusama.mycelium.provesKeys;
      holdsIt = home: lib.any (one: (one.meta.mainProgram or null) == "portal") home.home.packages;
      # The same account on a Mac.
      onAMac = account macWorkstation;
      # The link a system keeps to the portal for that account.
      link = "/etc/profiles/per-user/someone/bin/portal";
      # An account told nothing of how its system links packages.
      untold = working [
        (
          { config, ... }:
          {
            home-manager.extraSpecialArgs.osConfig = removeAttrs config [ "home-manager" ];
          }
        )
      ];
    in
    holds "portal-is-named-as-saying-where-his-keys-go"
      (
        "A workstation's account should name the portal to mycelium as the program that says "
        + "where his keys go, by the per-user profile's link, on Linux and on a Mac, hold "
        + "the portal among its packages on both, and name none where no system holds the "
        + "home."
      )
      (
        named.program or null == link
        && holdsIt told
        && onAMac.jitsusama.mycelium.provesKeys.program or null == link
        && holdsIt onAMac
        && untold.jitsusama.mycelium.provesKeys == null
      );
  # The completion an account installs for the portal is the terminal
  # kit's script under the portal's name, and the portal built beside it
  # answers it: asked as the script asks, it offers its own options
  # (completion.nix). The cells it offers where one is named are held by
  # its tests, run as the command against a node standing in
  # (tests/tab.rs), and the script's own work in zsh by the kit's check.
  portal-answers-the-completion-it-installs = pkgs.callPackage ./completion.nix { };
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
  # The portal's own tests type at it through a pseudo-terminal, which
  # says nothing of the terminal Joel opens it in. Here it runs in the
  # account's kitty, with the account's own configuration, on the
  # account's niri nested in the sandbox (tests/lib/nested-niri.sh),
  # against a node, a cell and the desktop's shell standing in, the last
  # as the `qs` the portal runs to bring a closed cell back, and wtype types at it,
  # Shift+Escape with Shift held as his keyboard sends it, and wlrctl
  # turns the pointer's wheel over it: the window is titled by the cell
  # that needs him, the wheel scrolls its lines, Escape gives Normal, a
  # search, V and y put the line searched for on the desktop's clipboard,
  # and w, v, $ and y the rest of it from its second word with its end,
  # a finder's row says how long ago its cell took a turn, Page Up
  # `:Looks` lists the page that cell points him at, Return hands it to
  # the desktop's opener, standing in too, and tells the cell he saw it,
  # reaches a cell as kitty spells it, [ and b open the cell over the
  # one shown in that list, and :q closes the window; then, opened again with no cell named and
  # none needing him, it is on the cell he left, no finder over it;
  # a third so opened is on the work `:Sprout` started in the second,
  # and `:restart` starts the portal again in that kitty on that cell,
  # and a fourth, asked for a cell, reads its session's record by
  # `:Record` and leaves it by `:q`, and a fifth, asked for a cell on
  # another machine, pastes a picture copied there by Ctrl+V, the
  # node's command standing in as the `mycelium` that runs on this
  # machine what the portal asks run on that one
  # (tests/portal-in-kitty-on-niri.py). The
  # screen after each step is its output, a picture each at the scale of
  # his laptop's screen, for a person to look at: the check holds no step
  # to what one shows. It's no local build as the desktop's other checks on niri are,
  # since their output is empty and this one's is worth fetching.
  portal-takes-keys-in-kitty-on-niri =
    let
      home = account graphical;
      # The theme, which is all of the account's own the portal reads, and
      # what kitty and niri are set up by. A loaded builder can hold a
      # key's release back past niri's repeat delay, and kitty then repeats
      # the key: one s of a search was typed twice. Nothing here holds a
      # key, so none repeats.
      files =
        lib.filterAttrs (
          name: _:
          name == "jitsusama/theme.json"
          || lib.any (folder: lib.hasPrefix folder name) [
            "kitty/"
            "niri/"
          ]
        ) home.xdg.configFile
        // {
          "niri/keyboard.kdl".source = pkgs.writeText "keyboard.kdl" ''
            input {
                keyboard {
                    repeat-delay 60000
                }
            }
          '';
        };
      inherit (pkgs) mesa;
    in
    pkgs.runCommand "portal-takes-keys-in-kitty-on-niri"
      {
        nativeBuildInputs = [
          graphical.config.programs.niri.package
          (pkgs.callPackage ./package.nix { })
          # What copies a look's whole file out of its quest's folder,
          # the one his launcher runs: the walk has the portal run it.
          (pkgs.callPackage ../looks/package.nix { })
          pkgs.dbus
          pkgs.grim
          pkgs.kitty
          pkgs.python3
          (pkgs.writeShellScriptBin "qs" ''
            exec ${lib.getExe pkgs.python3} ${./tests/shell-standing-in.py} "$@"
          '')
          (pkgs.writeShellScriptBin "mycelium" ''
            exec ${lib.getExe pkgs.python3} ${./tests/mycelium-standing-in.py} "$@"
          '')
          # The desktop's opener, standing in: it keeps each address it
          # is handed, for the walk to read, and opens none.
          (pkgs.writeShellScriptBin "xdg-open" ''
            printf '%s\n' "$1" >> "$HOME/pages-opened"
          '')
          pkgs.sway-unwrapped
          pkgs.wl-clipboard
          pkgs.wtype
          pkgs.wlrctl
        ];
        # Everything draws in software, as the desktop's test machines do.
        __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
        LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
        GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
        LIBGL_ALWAYS_SOFTWARE = 1;
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = graphical.config.fonts.packages; };
        # His laptop's screen, which the pictures are taken at.
        NESTED_SIZE = "2880x1800";
      }
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD XDG_STATE_HOME=$PWD/state SHELL=${lib.getExe pkgs.bash}
        ${lib.concatLines (
          lib.mapAttrsToList (name: file: "install -D -m 644 ${file.source} ${lib.escapeShellArg name}") files
        )}
        mkdir $out
        ${lib.getExe pkgs.bash} ${../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          python3 ${./tests/portal-in-kitty-on-niri.py} ${./tests/node-standing-in.py} $out \
            ${lib.escapeShellArg home.jitsusama.theme.marks.portal.glyph} \
            ${lib.getExe pkgs.bash} ${./tests/cell-standing-in.sh}
      '';
}
