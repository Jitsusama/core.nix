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
  # by none of the acts' own rules. A desktop with no node takes what
  # is named and declares nothing.
  a-desktop-declares-the-acts-it-names-pages-for =
    let
      hosts = [ "pages.example" ];
      shapes = [
        "/notes/[0-9]+"
        "/(pull|issues)/[^/]+"
      ];
      every = {
        open-page = {
          https = hosts;
          paths = shapes;
        };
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
      own = naming.programs.niri.package;
      runs = file: [ (lib.getExe (pkgs.callPackage file { niri = own; })) ];
      unfenced =
        act:
        act.as == "account"
        && act.typedWithin == 1800
        && !act.reads
        && act.reaches == [ ]
        && act.sees == [ ];
      alone = graphical.extendModules { modules = [ { jitsusama.desktop-acts = every; } ]; };
    in
    holds "a-desktop-declares-the-acts-it-names-pages-for"
      "A desktop naming hosts and paths didn't declare open-page as its account's act on them alone."
      (
        unfenced acts.open-page
        && acts.open-page.takes.https == hosts
        &&
          acts.open-page.command == runs ./open-page.nix
          ++ [
            "--path"
            "/notes/[0-9]+"
            "--path"
            "/(pull|issues)/[^/]+"
          ]
        && (declared { open-page.https = hosts; }).open-page.command == runs ./open-page.nix
        # What the node is told holds the word's hosts and the line's
        # seconds together, the two keys it judges an ask by.
        && actsDeclared.open-page.takes == { https = hosts; }
        && actsDeclared.open-page.typed_within_s == 1800
        && lib.all (
          refusal: refusal.assertion || !lib.hasInfix "jitsusama.mycelium.acts" refusal.message
        ) naming.assertions
        && (declared (every // { typedWithin = 600; })).open-page.typedWithin == 600
        && !(declared { } ? open-page)
        && !(alone.options.jitsusama ? mycelium)
        && alone.config.jitsusama.desktop-acts.open-page.https == hosts
      );

  # A Mac with a screen and a node declares open-page as a NixOS desktop
  # does, from the same file, once it names the hosts whose pages may be
  # asked for: its account's own act, on those hosts and in the shapes
  # of path it names, for a session the person wrote to within the half
  # hour, said to the node with both, and refused by none of the acts'
  # own rules. What differs is the program, the Mac's build, which asks
  # no niri.
  a-mac-declares-the-act-it-names-pages-for =
    let
      hosts = [ "pages.example" ];
      mac = bareDarwin [
        self.darwinModules.workstation
        self.darwinModules.graphical
        {
          jitsusama.mycelium.account = "someone";
          jitsusama.desktop-acts.open-page = {
            https = hosts;
            paths = [ "/notes/[0-9]+" ];
          };
        }
      ];
      inherit (mac.config.jitsusama.mycelium) acts actsDeclared;
    in
    holds "a-mac-declares-the-act-it-names-pages-for"
      "A Mac naming hosts and paths didn't declare open-page as its account's act on them alone, run by its own build of the program."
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
  # one address; and asked with no environment, as an act asks, it asks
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
