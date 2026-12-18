# The checks of the acts on the desktop, which checks.nix gathers with every
# other folder's; its opening comment says what each kind of check proves.
{
  account,
  graphical,
  lib,
  onLinux,
  pkgs,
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
  # copy-text puts the text on its standard input on the session's
  # clipboard byte for byte, as plain text, running nothing in it and
  # keeping it in no file; it refuses a word or no text; and asked with no
  # environment, as an act asks, it copies nothing through a niri no
  # session started (tests/copies-text-on-niri.sh).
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
