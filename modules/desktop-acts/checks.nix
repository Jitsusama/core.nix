# The checks of the acts on the desktop, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  bareDarwin,
  exampleLaptop,
  graphical,
  holds,
  lib,
  onLinux,
  pkgs,
  self,
  ...
}:
let
  niri = graphical.config.programs.niri.package;
  # A check that runs a case of tests/ on the account's real niri, nested
  # in the sandbox (tests/lib/nested-niri.sh), with these programs beside
  # niri on its PATH and these words after the case's own name.
  onNiri = onNiriWith { };
  # The same, with these set beside niri's own, for what niri starts there.
  onNiriWith =
    set: name: beside: words:
    let
      files = lib.filterAttrs (file: _: lib.hasPrefix "niri/" file) (account graphical).xdg.configFile;
      inherit (pkgs) mesa;
    in
    pkgs.runCommandLocal name
      (
        set
        // {
          nativeBuildInputs = [
            niri
            pkgs.dbus
            pkgs.sway-unwrapped
          ]
          ++ beside;
          # niri draws in software, as the desktop's machine does.
          __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
          LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
          GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
          LIBGL_ALWAYS_SOFTWARE = 1;
        }
      )
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD OPENED=$PWD/opened
        ${lib.concatLines (
          lib.mapAttrsToList (file: held: "install -D -m 644 ${held.source} ${lib.escapeShellArg file}") files
        )}
        ${lib.getExe pkgs.bash} ${../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          ${lib.getExe pkgs.bash} ${words}
        touch $out
      '';
in
onLinux {
  # A machine with a desktop and a node, as the example laptop is with an
  # account named for its node, declares open-page once it names
  # the hosts whose pages may be asked for, and not before: an act its
  # account does itself, on those hosts and in the shapes of path it
  # names alone, for a session the person wrote to within the
  # half hour unless the machine says other seconds, behind no fence,
  # which would hide the session's niri, run by this folder's program
  # with the machine's own niri, said to the node with both, and refused
  # by none of the acts' own rules. It declares copy-text the same way
  # once it names the most bytes of text its clipboard may be handed,
  # fed its asker's input to that count, and raise-window once it names
  # the seconds for it: that one takes no word of its asker, whose own
  # address its node hands it, for a session written to within its own
  # seconds or the machine's, whichever are fewer, a few seconds after
  # its last run or as many as the machine says of the act. It declares the three acts that show what a session
  # sent, as text, a diff or markdown, once it names the most bytes one
  # may be fed, and open-file once it names the folders a file may be
  # opened under: that one takes a path under them, which its node is
  # told and its program is handed, held apart as raise-window is. No
  # act is declared for what another names. A desktop
  # with no node takes what is named and declares nothing.
  a-desktop-declares-the-acts-it-sets-bounds-for =
    let
      hosts = [ "pages.example" ];
      shapes = [
        "/notes/[0-9]+"
        "/(pull|issues)/[^/]+"
      ];
      folders = [
        "/home/someone/notes"
        "/srv/shown"
      ];
      every = {
        open-page = {
          https = hosts;
          paths = shapes;
        };
        copy-text.bytes = 65536;
        raise-window.typedWithin = 120;
        open-sent.bytes = 262144;
        open-file.roots = folders;
      };
      desk =
        limits:
        (exampleLaptop.extendModules {
          modules = [
            {
              jitsusama.mycelium.account = "someone";
              jitsusama.desktop-acts = limits;
            }
          ];
        }).config;
      naming = desk every;
      inherit (naming.jitsusama.mycelium) acts actsDeclared;
      declared = limits: (desk limits).jitsusama.mycelium.acts;
      pages = declared { open-page.https = hosts; };
      own = naming.programs.niri.package;
      runs = file: [ (lib.getExe (pkgs.callPackage file { niri = own; })) ];
      raises = [
        (lib.getExe (
          pkgs.callPackage ./raise-window.nix {
            niri = own;
            mycelium = self.lib.mycelium.packages.${pkgs.stdenv.hostPlatform.system}.default;
          }
        ))
      ];
      unfenced =
        act:
        act.as == "account"
        && !act.reads
        && act.reaches == [ ]
        && act.sees == [ ]
        && act.writes == [ ]
        && act.told == { };
      alone = graphical.extendModules { modules = [ { jitsusama.desktop-acts = every; } ]; };
      rarer =
        (exampleLaptop.extendModules {
          modules = [
            {
              jitsusama.mycelium.account = "someone";
              jitsusama.desktop-acts = every;
              jitsusama.mycelium.acts.raise-window.apart = 60;
              jitsusama.mycelium.acts.open-file.apart = 90;
            }
          ];
        }).config.jitsusama.mycelium.acts;
    in
    holds "a-desktop-declares-the-acts-it-sets-bounds-for"
      "A desktop naming hosts, paths, bytes, seconds and folders didn't declare open-page as its account's act on those pages alone, copy-text and the three that show what was sent as ones fed that many bytes, raise-window as one told its asker and open-file as one that takes a path under those folders, each of the two held apart as the machine says, or declared one for what another names."
      (
        unfenced acts.open-page
        && acts.open-page.typedWithin == 1800
        && !acts.open-page.asker
        && acts.open-page.takes.https == hosts
        &&
          acts.open-page.command == runs ./open-page.nix
          ++ [
            "--path"
            "/notes/[0-9]+"
            "--path"
            "/(pull|issues)/[^/]+"
          ]
        && pages.open-page.command == runs ./open-page.nix
        && !(pages ? copy-text)
        && !(pages ? raise-window)
        && unfenced acts.copy-text
        && acts.copy-text.typedWithin == 1800
        && !acts.copy-text.asker
        && acts.copy-text.command == runs ./copy-text.nix
        && acts.copy-text.takes.input == 65536
        && actsDeclared.copy-text.takes == { input = 65536; }
        && actsDeclared.copy-text.typed_within_s == 1800
        # What the node is told holds the word's hosts and the line's
        # seconds together, the two keys it judges an ask by.
        && actsDeclared.open-page.takes == { https = hosts; }
        && actsDeclared.open-page.typed_within_s == 1800
        && lib.all (
          refusal: refusal.assertion || !lib.hasInfix "jitsusama.mycelium.acts" refusal.message
        ) naming.assertions
        && (declared (every // { typedWithin = 600; })).open-page.typedWithin == 600
        && !(declared { } ? open-page)
        && !(declared { } ? copy-text)
        && unfenced acts.raise-window
        && acts.raise-window.asker
        && acts.raise-window.takes.https == [ ]
        && acts.raise-window.takes.input == null
        && acts.raise-window.typedWithin == 120
        && acts.raise-window.apart == 5
        && rarer.raise-window.apart == 60
        && acts.raise-window.command == raises
        && actsDeclared.raise-window.asker
        && actsDeclared.raise-window.typed_within_s == 120
        && (declared (every // { typedWithin = 60; })).raise-window.typedWithin == 60
        && !(declared { } ? raise-window)
        &&
          lib.all
            (
              kind:
              let
                name = "open-sent-${kind}";
              in
              unfenced acts.${name}
              && acts.${name}.typedWithin == 1800
              && !acts.${name}.asker
              && acts.${name}.command == runs ./open-sent.nix ++ [ kind ]
              && actsDeclared.${name}.takes == { input = 262144; }
              && !(pages ? ${name})
            )
            [
              "text"
              "diff"
              "markdown"
            ]
        && unfenced acts.open-file
        && acts.open-file.typedWithin == 1800
        && !acts.open-file.asker
        && acts.open-file.takes.path == folders
        && acts.open-file.takes.https == [ ]
        && acts.open-file.takes.input == null
        # The program is handed each folder the node is told, since only
        # it follows a link out from under one.
        &&
          acts.open-file.command == runs ./open-file.nix
          ++ [
            "--under"
            "/home/someone/notes"
            "--under"
            "/srv/shown"
          ]
        && acts.open-file.apart == 5
        && rarer.open-file.apart == 90
        && actsDeclared.open-file.takes == { path = folders; }
        && actsDeclared.open-file.apart_s == 5
        && actsDeclared.open-file.typed_within_s == 1800
        && !(pages ? open-file)
        && !(declared { } ? open-file)
        && !(declared { open-file.roots = folders; } ? open-sent-text)
        && !(declared { raise-window.typedWithin = 120; } ? open-page)
        && !(alone.options.jitsusama ? mycelium)
        && alone.config.jitsusama.desktop-acts.open-page.https == hosts
      );

  # A Mac with a screen and a node declares open-page as a NixOS desktop
  # does, from the same file, once it names the hosts whose pages may be
  # asked for: its account's own act, on those hosts and in the shapes
  # of path it names, for a session the person wrote to within the half
  # hour, said to the node with both, and refused by none of the acts'
  # own rules, and copy-text once it names the most bytes of text its
  # clipboard may be handed. What differs is each program, the Mac's
  # build, which asks no niri.
  a-mac-declares-the-acts-it-sets-bounds-for =
    let
      hosts = [ "pages.example" ];
      mac = bareDarwin [
        self.darwinModules.workstation
        self.darwinModules.graphical
        {
          jitsusama.mycelium.account = "someone";
          jitsusama.desktop-acts = {
            open-page = {
              https = hosts;
              paths = [ "/notes/[0-9]+" ];
            };
            copy-text.bytes = 65536;
          };
        }
      ];
      inherit (mac.config.jitsusama.mycelium) acts actsDeclared;
    in
    holds "a-mac-declares-the-acts-it-sets-bounds-for"
      "A Mac naming hosts, paths and bytes didn't declare open-page as its account's act on those pages alone and copy-text as one fed that many bytes, each run by its own build of the program."
      (
        acts.open-page.as == "account"
        && acts.open-page.typedWithin == 1800
        && acts.open-page.takes.https == hosts
        &&
          acts.open-page.command == [
            (lib.getExe (mac.pkgs.callPackage ./open-page-mac.nix { }))
            "--path"
            "/notes/[0-9]+"
          ]
        && actsDeclared.open-page.takes == { https = hosts; }
        && actsDeclared.open-page.typed_within_s == 1800
        && acts.copy-text.as == "account"
        && acts.copy-text.command == [ (lib.getExe (mac.pkgs.callPackage ./copy-text-mac.nix { })) ]
        && actsDeclared.copy-text.takes == { input = 65536; }
        && actsDeclared.copy-text.typed_within_s == 1800
        && lib.all (
          refusal: refusal.assertion || !lib.hasInfix "jitsusama.mycelium.acts" refusal.message
        ) mac.config.assertions
      );

  # copy-text puts the text on its standard input on the session's
  # clipboard byte for byte, as plain text, running nothing in it and
  # keeping it in no file; it refuses a word or no text; asked with no
  # environment, as an act asks, it copies nothing through a niri no
  # session started; and it takes away a file an earlier ask left behind
  # (tests/copies-text-on-niri.sh).
  an-act-copies-text-to-the-desktop =
    let
      copy = pkgs.callPackage ./copy-text.nix { inherit niri; };
    in
    onNiri "an-act-copies-text-to-the-desktop" [
      pkgs.wl-clipboard
    ] "${./tests/copies-text-on-niri.sh} ${lib.getExe copy}";

  # A Mac's build of copy-text feeds the clipboard tool it names the text
  # on its standard input byte for byte, as UTF-8, with no niri to find
  # and no environment, keeping it in no file; it refuses a word, no
  # text and text holding a NUL byte before the tool starts; and it says
  # so where the tool fails (tests/copies-text-on-a-mac.sh). The tool is
  # a stand-in, since only a Mac has macOS' own, so the build checked is
  # this machine's, of the same text.
  an-act-copies-text-on-a-mac =
    let
      clipboard = lib.getExe (
        pkgs.writeShellApplication {
          name = "pbcopy";
          runtimeInputs = [ pkgs.coreutils ];
          text = builtins.readFile ./tests/held.sh;
        }
      );
      copy = pkgs.callPackage ./copy-text-mac.nix { inherit clipboard; };
    in
    pkgs.runCommandLocal "an-act-copies-text-on-a-mac" { } ''
      ${lib.getExe pkgs.bash} ${./tests/copies-text-on-a-mac.sh} ${lib.getExe copy} "$PWD/held"
      touch $out
    '';

  # open-file has niri start a kitty window holding Neovim on the file its
  # one path leads to, only where that is a file under a folder its act
  # names, and open-sent one on the bytes it is fed, as the kind its act
  # names; the real Neovim obeys nothing the file or its folder brings,
  # runs no command a key asks for, changes nothing and keeps no file of
  # what was sent; and asked with no
  # environment, as an act asks, neither opens anything through a niri no
  # session started (tests/opens-a-file-on-niri.sh). kitty draws in a
  # font of the sandbox's own, which has none.
  an-act-opens-a-file-on-the-desktop =
    let
      open = pkgs.callPackage ./open-file.nix { inherit niri; };
      sent = pkgs.callPackage ./open-sent.nix { inherit niri; };
    in
    onNiriWith
      {
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; };
        # The shell a session's niri hands what it starts, which a key
        # typed into Neovim would run a command in.
        SHELL = lib.getExe pkgs.bash;
      }
      "an-act-opens-a-file-on-the-desktop"
      [
        pkgs.jq
        pkgs.kitty
      ]
      "${./tests/opens-a-file-on-niri.sh} ${lib.getExe open} ${lib.getExe sent}";

  # open-page has niri start xdg-open on its one address, whole and unread
  # by any shell; asked with no environment, as an act asks, it finds only
  # a niri a session started; and it refuses every ask but one https
  # address (tests/opens-a-page-on-niri.sh). xdg-open is a stand-in that
  # writes what it was given where OPENED names (tests/opened.sh).
  an-act-opens-a-page-on-the-desktop =
    let
      open = pkgs.callPackage ./open-page.nix { inherit niri; };
      opened = pkgs.writeShellScriptBin "xdg-open" (builtins.readFile ./tests/opened.sh);
    in
    onNiri "an-act-opens-a-page-on-the-desktop" [
      opened
    ] "${./tests/opens-a-page-on-niri.sh} ${lib.getExe open} \"$OPENED\"";

  # A Mac's build of open-page starts the opener it names on its one
  # address, whole and unread by any shell, with no niri to find and no
  # environment; it refuses what a NixOS desktop's build refuses; and it
  # says so where the opener fails (tests/opens-a-page-on-a-mac.sh). The
  # opener is a stand-in, since only a Mac has macOS' own, so the build
  # checked is this machine's, of the same text.
  an-act-opens-a-page-on-a-mac =
    let
      opener = pkgs.writeShellScript "open" (builtins.readFile ./tests/opened.sh);
      open = pkgs.callPackage ./open-page-mac.nix { inherit opener; };
    in
    pkgs.runCommandLocal "an-act-opens-a-page-on-a-mac" { } ''
      ${lib.getExe pkgs.bash} ${./tests/opens-a-page-on-a-mac.sh} ${lib.getExe open} "$PWD/opened"
      touch $out
    '';

  # raise-window has niri give the keys to the one window opened with the
  # app id a node of the machine says the session at its one address is
  # in; it moves nothing for a session with no window it can tell from
  # the others, and names no window in saying so; it refuses any word but
  # one address, of the six capitals and digits to thirty-two a node hands
  # an act; and asked with no environment, as an act asks, it asks
  # only a niri a session started (tests/raises-a-window-on-niri.sh).
  # mycelium is a stand-in that says each node's sessions from a file
  # beside its socket (tests/sessions-said.sh), and the windows are
  # foot's, which draws without a GPU, given one font to draw with.
  an-act-raises-a-sessions-window =
    let
      node = pkgs.writeShellScriptBin "mycelium" (builtins.readFile ./tests/sessions-said.sh);
      raise = pkgs.callPackage ./raise-window.nix {
        inherit niri;
        mycelium = node;
      };
      fonts = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; };
    in
    onNiri "an-act-raises-a-sessions-window" [
      pkgs.foot
      pkgs.jq
    ] "${./tests/raises-a-window-on-niri.sh} ${lib.getExe raise} ${fonts}";
}
