# The checks of the acts on the desktop, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  bareNixos,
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
  onNiri =
    name: beside: words:
    let
      files = lib.filterAttrs (file: _: lib.hasPrefix "niri/" file) (account graphical).xdg.configFile;
      inherit (pkgs) mesa;
    in
    pkgs.runCommandLocal name
      {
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
  # A machine with a desktop and a node declares each act it sets a limit
  # for, and no other: open-page for the hosts it names, and raise-window
  # for the seconds it names. Each is an act its account does itself,
  # within that limit alone, for a session the person wrote to within the
  # half hour unless the machine says other seconds, behind no fence,
  # which would hide the session's niri, run by this folder's program
  # with the machine's own niri, and refused by none of the acts' own
  # rules. raise-window takes no word of its asker: its node hands it the
  # asker's own address, for a session written to within its own seconds
  # or the machine's, whichever are fewer, a few seconds after its last
  # run. A desktop with no node takes the limits and declares nothing.
  a-desktop-declares-the-acts-it-sets-limits-for =
    let
      hosts = [ "pages.example" ];
      every = {
        open-page = { inherit hosts; };
        raise-window.typedWithin = 120;
      };
      desk =
        limits:
        (bareNixos [
          self.nixosModules.graphical
          self.nixosModules.workstation
          {
            jitsusama.mycelium.account = "someone";
            jitsusama.desktop-acts = limits;
          }
        ]).config;
      naming = desk every;
      inherit (naming.jitsusama.mycelium) acts;
      declared = limits: (desk limits).jitsusama.mycelium.acts;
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
      unfenced = act: act.as == "account" && !act.reads && act.reaches == [ ] && act.sees == [ ];
      alone = bareNixos [
        self.nixosModules.graphical
        { jitsusama.desktop-acts = every; }
      ];
    in
    holds "a-desktop-declares-the-acts-it-sets-limits-for"
      "A desktop setting limits for its acts didn't declare each as its account's own within them."
      (
        unfenced acts.open-page
        && acts.open-page.typedWithin == 1800
        && !acts.open-page.asker
        && acts.open-page.takes.https == hosts
        && acts.open-page.command == runs ./open-page.nix
        && lib.all (
          refusal: refusal.assertion || !lib.hasInfix "jitsusama.mycelium.acts" refusal.message
        ) naming.assertions
        && (declared (every // { typedWithin = 600; })).open-page.typedWithin == 600
        && unfenced acts.raise-window
        && acts.raise-window.asker
        && acts.raise-window.takes.https == [ ]
        && acts.raise-window.typedWithin == 120
        && acts.raise-window.apart == 5
        && acts.raise-window.command == raises
        && (declared (every // { typedWithin = 60; })).raise-window.typedWithin == 60
        && !(declared { } ? open-page)
        && !(declared { } ? raise-window)
        && !(declared { open-page = { inherit hosts; }; } ? raise-window)
        && !(declared { raise-window.typedWithin = 120; } ? open-page)
        && !(alone.options.jitsusama ? mycelium)
        && alone.config.jitsusama.desktop-acts.open-page.hosts == hosts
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
