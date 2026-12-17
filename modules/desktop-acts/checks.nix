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
onLinux {
  # On the account's real niri, nested in the sandbox
  # (tests/lib/nested-niri.sh), open-page has niri start xdg-open on its one
  # address, whole and unread by any shell; asked with no environment, as an
  # act asks, it finds only a niri a session started; and it refuses every
  # ask but one https address (tests/opens-a-page-on-niri.sh).
  an-act-opens-a-page-on-the-desktop =
    let
      files = lib.filterAttrs (name: _: lib.hasPrefix "niri/" name) (account graphical).xdg.configFile;
      niri = graphical.config.programs.niri.package;
      open = pkgs.callPackage ./open-page.nix { inherit niri; };
      opened = pkgs.writeShellScriptBin "xdg-open" (builtins.readFile ./tests/opened.sh);
      inherit (pkgs) mesa;
    in
    pkgs.runCommandLocal "an-act-opens-a-page-on-the-desktop"
      {
        nativeBuildInputs = [
          niri
          opened
          pkgs.dbus
          pkgs.sway-unwrapped
        ];
        # niri draws in software, as the desktop's machine does.
        __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
        LIBGL_DRIVERS_PATH = "${mesa}/lib/dri";
        GBM_BACKENDS_PATH = "${mesa}/lib/gbm";
        LIBGL_ALWAYS_SOFTWARE = 1;
      }
      ''
        export HOME=$PWD XDG_CONFIG_HOME=$PWD OPENED=$PWD/opened
        ${lib.concatLines (
          lib.mapAttrsToList (name: file: "install -D -m 644 ${file.source} ${lib.escapeShellArg name}") files
        )}
        ${lib.getExe pkgs.bash} ${../../tests/lib/nested-niri.sh} niri/config.kdl logs \
          ${lib.getExe pkgs.bash} ${./tests/opens-a-page-on-niri.sh} ${lib.getExe open} "$OPENED"
        touch $out
      '';
}
