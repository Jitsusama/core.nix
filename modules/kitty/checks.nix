# The checks of kitty, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  account,
  graphical,
  lib,
  onLinux,
  pkgs,
  shellFolderLint,
  ...
}:
let
  home = account graphical;
  inherit (home.xdg) configFile;

  # The account's kitty files, in a folder as kitty reads them.
  configuration = pkgs.linkFarm "kitty-configuration" {
    "kitty.conf" = configFile."kitty/kitty.conf".source;
    "theme.conf" = configFile."kitty/theme.conf".source;
    "keys.conf" = configFile."kitty/keys.conf".source;
  };

  # A fontconfig that finds only the monospaced face, with what's given
  # besides, such as the account's features.
  fonts =
    extra:
    pkgs.writeText "fonts.conf" ''
      <?xml version="1.0"?>
      <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
      <fontconfig>
        <dir>${pkgs.nerd-fonts.monaspace}/share/fonts</dir>
        <cachedir>cache</cachedir>
        ${extra}
      </fontconfig>
    '';
  plain = fonts "";
  featured = fonts "<include>${configFile."fontconfig/conf.d/90-hm-features.conf".source}</include>";

  # What the page check is run with: the page with white let through it as
  # far as the theme says, the page whole, its text, and the terminal's red
  # for a cell a program coloured.
  behind = (import ../theme/behind.nix).lightest.colour;
  page =
    let
      inherit (home.jitsusama) theme;
      mix = import ../theme/mix.nix { inherit lib; };
    in
    lib.escapeShellArgs [
      (mix (1 - builtins.fromJSON theme.window.opacity) behind theme.terminal.background)
      theme.terminal.background
      theme.terminal.foreground
      theme.terminal.red
    ];

  # shape FONTS STYLE TEXT...: each text's glyphs, a line each, as the
  # account's kitty shapes them in that style with that fontconfig.
  shape = ''
    shape() {
      FONTCONFIG_FILE=$1 kitty +launch ${./shape.py} ${configuration}/kitty.conf "''${@:2}"
    }
  '';
in
onLinux {
  # What Programs › kitty lists of kitty's own and what it opens is
  # Kitty.js's and KittyOpens.js's, run in Qt's own engine over kitty's
  # `ls` as open-now gives it, niri's windows, a ~/.ssh/config, a
  # ~/.ssh/known_hosts, zsh's history, the repositories under ~/src and
  # zoxide's list (tests/kitty-tabs.qml).
  kitty-lists-its-tabs =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "kitty-lists-its-tabs" { } ''
      cp ${./tests/kitty-tabs.qml} kitty-tabs.qml
      cp ${./Kitty.js} Kitty.js
      cp ${./KittyOpens.js} KittyOpens.js
      cp ${../quickshell/launcher/Ago.js} Ago.js
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml kitty-tabs.qml
      touch $out
    '';

  # kitty's watcher, run in kitty's own Python as kitty loads it, tells the
  # programs daemon what changed, a line each, and holds nothing up with no
  # daemon there (tells-test.py).
  kitty-tells-what-it-has-open =
    pkgs.runCommandLocal "kitty-tells-what-it-has-open" { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        kitty +launch ${./tells-test.py} ${./tells.py}
        touch $out
      '';

  # kitty reads back its files the same way. It warns about a setting it
  # doesn't know and refuses a value it can't parse; it doesn't check that a
  # mapped action exists.
  kitty-accepts-its-configuration =
    pkgs.runCommandLocal "kitty-accepts-its-configuration" { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        kitty +runpy 'from kitty.config import load_config; import sys; load_config(sys.argv[-1])' \
          ${configuration}/kitty.conf > complaints 2>&1
        if [ -s complaints ]; then cat complaints; exit 1; fi
        touch $out
      '';

  # A window that's on another machine is drawn in the theme's colours: the
  # ssh kitten gives every colour its scheme leaves out kitty's own, so the
  # scheme's file, read back by kitty, holds the page and the words the
  # theme keeps read there and, for the selection, the cursor and every
  # numbered colour, what theme.conf holds
  # (tests/keeps-the-theme-on-another-machine-test.py). And the kitten is
  # told to draw with that file, by ssh.conf.
  kitty-keeps-the-theme-on-another-machine =
    pkgs.runCommandLocal "kitty-keeps-the-theme-on-another-machine"
      { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        kitty +launch ${./tests/keeps-the-theme-on-another-machine-test.py} \
          ${configFile."kitty/theme.conf".source} ${configFile."kitty/elsewhere.conf".source} \
          ${lib.escapeShellArgs [
            home.jitsusama.theme.elsewhere.background
            home.jitsusama.theme.elsewhere.foreground
          ]}
        if ! grep -qx 'color_scheme elsewhere.conf' ${configFile."kitty/ssh.conf".source}; then
          echo "ssh.conf doesn't tell the ssh kitten to draw in elsewhere.conf:"
          cat ${configFile."kitty/ssh.conf".source}
          exit 1
        fi
        touch $out
      '';

  # kitty draws the monospaced face with the features the account's
  # fontconfig gives it: shaped through kitty's own font code, an equals
  # sign, a comparison and an arrow change their glyphs beside the face
  # alone, and the pipe and the range, whose sets are left off, don't.
  kitty-draws-the-ligatures =
    pkgs.runCommandLocal "kitty-draws-the-ligatures" { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        ${shape}
        for text in '!=' '>=' '->'; do
          if [ "$(shape ${plain} regular "$text")" = "$(shape ${featured} regular "$text")" ]; then
            echo "$text is drawn without its ligature"
            exit 1
          fi
        done
        for text in '|>' '1..=2'; do
          if [ "$(shape ${plain} regular "$text")" != "$(shape ${featured} regular "$text")" ]; then
            echo "$text is drawn as a ligature, whose set is meant to be off"
            exit 1
          fi
        done
        touch $out
      '';

  # kitty draws the robot pi's footer marks a budget with in its own cell,
  # leaving the space after it blank, though the face inks it wider than a
  # cell: without narrow_symbols holding it to one, the space is inked.
  kitty-draws-the-budget-mark-in-one-cell =
    pkgs.runCommandLocal "kitty-draws-the-budget-mark-in-one-cell"
      { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        # U+F06A9 in UTF-8's bytes, since bash writes a \U escape only in a
        # locale the build doesn't have.
        cells=$(FONTCONFIG_FILE=${featured} kitty +launch ${./ink.py} \
          ${configuration}/kitty.conf $'\xf3\xb0\x9a\xa9 d')
        if [ "$cells" != "inked blank inked" ]; then
          echo "the budget mark, a space and a letter are drawn as: $cells"
          exit 1
        fi
        touch $out
      '';

  # The padding kitty's files tell the portal to ask for its own window
  # is the padding under every window less one row, to the pixel, on the
  # laptop's own screen, which is scaled by two (192 dots to the inch):
  # the portal's window gains exactly a row there, whatever its height.
  # The row is measured by kitty's own font code, so another face or size
  # that the row's 1.25 of an em no longer fits fails here.
  kitty-leaves-the-portal-a-row =
    pkgs.runCommandLocal "kitty-leaves-the-portal-a-row" { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        FONTCONFIG_FILE=${featured} kitty +launch ${./row.py} \
          ${configuration}/kitty.conf ${configFile."kitty/portal-band".source} 192
        touch $out
      '';

  # kitty draws every letter of a word as the letter alone, in each of its
  # four styles: texture healing, which gives the m of "limit" the room of
  # the narrow i on either side, would draw it in a glyph wider than its
  # cell, which kitty shrinks to fit.
  kitty-draws-every-letter-whole =
    pkgs.runCommandLocal "kitty-draws-every-letter-whole" { nativeBuildInputs = [ pkgs.kitty ]; }
      ''
        export HOME=$PWD
        ${shape}
        for style in regular bold italic bold-italic; do
          for word in limit will; do
            letters=$(shape ${featured} $style $(echo $word | grep -o .) | paste -sd ' ')
            if [ "$(shape ${featured} $style $word)" != "$letters" ]; then
              echo "$word in $style is drawn with a letter other than its own"
              exit 1
            fi
          done
        done
        touch $out
      '';

  # The account's kitty on the account's niri lets what's behind the
  # desktop through its page as far as the theme says and no further, with
  # its text and a cell a program coloured drawn whole. Two programs make
  # it so and either can undo it: kitty clears its page alone, and niri
  # draws a border round a window rather than as a slab behind it, which
  # it does behind any window that keeps its own decorations, as kitty says
  # it does. The backdrop is white where the picture would be, the
  # brightest a screen shows, so a page cleared too far or not at all reads
  # furthest from the one the theme says. The cell is the terminal's red,
  # far enough from white that a window niri cleared whole would draw it a
  # dozen levels off, and a colour niri draws nothing in itself, where its
  # border is the accent.
  kitty-page-lets-the-picture-through =
    let
      files =
        lib.filterAttrs (
          name: _:
          lib.any (folder: lib.hasPrefix folder name) [
            "kitty/"
            "niri/"
          ]
        ) configFile
        // {
          # The last file niri's configuration includes, so what it says of
          # the backdrop stands over the theme's.
          "niri/keyboard.kdl".source = pkgs.writeText "keyboard.kdl" ''
            overview {
                backdrop-color "${behind}"
            }
          '';
        };
      inherit (pkgs) mesa;
    in
    pkgs.runCommand "kitty-page-lets-the-picture-through"
      {
        nativeBuildInputs = [
          graphical.config.programs.niri.package
          pkgs.dbus
          pkgs.grim
          pkgs.kitty
          pkgs.python3
          pkgs.sway-unwrapped
        ];
        # Everything draws in software, as the desktop's test machines do.
        __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
        LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
        GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
        LIBGL_ALWAYS_SOFTWARE = 1;
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = graphical.config.fonts.packages; };
      }
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD SHELL=${lib.getExe pkgs.bash}
        ${lib.concatLines (
          lib.mapAttrsToList (name: file: "install -D -m 644 ${file.source} ${lib.escapeShellArg name}") files
        )}
        mkdir $out
        ${lib.getExe pkgs.bash} ${../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          python3 ${./tests/page-lets-the-picture-through.py} ${page} $out/page.png
      '';

  # That check pictures the screen while niri fades the window in, and a
  # kitty that cleared nothing shows its page, partway through the fade, as
  # the very colour a clear page settles on. Its reading of the screen is
  # asked at every hundredth of the fade, replayed by arithmetic over the
  # same four colours with no niri and no clock, so however slowly a
  # builder draws the fade no step of it passes for the settled page: the
  # text and the coloured cell are let through then too, and are refused
  # (tests/page-passes-at-no-step-of-a-fade-test.py).
  kitty-page-passes-at-no-step-of-a-fade =
    pkgs.runCommandLocal "kitty-page-passes-at-no-step-of-a-fade"
      { nativeBuildInputs = [ pkgs.python3 ]; }
      ''
        python3 ${./tests/page-passes-at-no-step-of-a-fade-test.py} \
          ${./tests/page-lets-the-picture-through.py} ${page}
        touch $out
      '';
}
