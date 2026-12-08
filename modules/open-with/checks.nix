# The checks of open-with, which checks.nix gathers with every other folder's;
# its opening comment says what each kind of check proves.
{
  graphical,
  holds,
  lib,
  onLinux,
  passesClippy,
  pkgs,
  ...
}:
onLinux {
  # clippy finds nothing in the portal's chooser of what to open something
  # with, its tests included.
  open-with-passes-clippy = passesClippy "open-with-passes-clippy" (
    pkgs.callPackage ./package.nix { }
  );

  # open-with chooses a file in the shell when the shell answers, and none
  # when it can't be asked, as while it restarts, never asking GTK's
  # portal, each stood in for on a session bus of its own (files-chosen.py).
  files-are-chosen-in-the-launcher-alone =
    let
      python = pkgs.python3.withPackages (python: [ python.jeepney ]);
      picked = "/home/someone/picked.md";
      answers = pkgs.writeShellScript "qs-answers" ''
        [ "$3 $4" = "file-chooser ask" ] || exit 1
        echo '{"paths": ["${picked}"]}' | ${lib.getExe pkgs.socat} - UNIX-CONNECT:"$5"
      '';
    in
    pkgs.runCommandLocal "files-are-chosen-in-the-launcher-alone" { } ''
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime
      mkdir -m 700 "$XDG_RUNTIME_DIR"
      ${lib.getExe' pkgs.coreutils "timeout"} 120 ${lib.getExe' pkgs.dbus "dbus-run-session"} \
        --dbus-daemon=${lib.getExe' pkgs.dbus "dbus-daemon"} \
        --config-file=${pkgs.dbus}/share/dbus-1/session.conf -- \
        ${lib.getExe python} ${./files-chosen.py} \
        ${lib.getExe (pkgs.callPackage ./package.nix { })} ${lib.getExe' pkgs.coreutils "false"} \
        ${answers} ${picked}
      touch $out
    '';

  # A GTK 3 program's own dialog for choosing a file never shows: the
  # module (dialogs-ask-the-portal.c) asks the portal in its place, and the
  # dialog answers with what the portal chose, or as closed when it's
  # cancelled. The program (dialog-of-its-own.c) runs in a headless cage,
  # with a stand-in for the portal on a session bus of its own
  # (dialogs-asked.py).
  gtk-3-dialogs-ask-the-portal =
    let
      python = pkgs.python3.withPackages (python: [ python.jeepney ]);
      gtk = "${pkgs.gtk3}/share/gsettings-schemas/${pkgs.gtk3.name}";
      dialog =
        pkgs.runCommandCC "dialog-of-its-own"
          {
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [ pkgs.gtk3 ];
          }
          ''
            mkdir -p "$out/bin"
            # shellcheck disable=SC2046 # pkg-config's flags are words.
            $CC -O2 -Wall -Wextra -Werror $(pkg-config --cflags gtk+-3.0) ${./dialog-of-its-own.c} \
              -o "$out/bin/dialog-of-its-own" $(pkg-config --libs gtk+-3.0)
          '';
      module = pkgs.callPackage ./dialogs-ask-the-portal.nix { };
    in
    pkgs.runCommandLocal "gtk-3-dialogs-ask-the-portal" { nativeBuildInputs = [ pkgs.cage ]; } ''
      export HOME=$TMPDIR XDG_RUNTIME_DIR=$TMPDIR/runtime XDG_DATA_DIRS=${gtk}
      export GDK_BACKEND=wayland GSETTINGS_BACKEND=memory
      export WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1
      export FONTCONFIG_FILE=${pkgs.makeFontsConf { fontDirectories = [ ]; }}
      export GTK_USE_PORTAL=1 GTK3_MODULES=${module}/lib/libdialogs-ask-the-portal.so
      mkdir -m 700 "$XDG_RUNTIME_DIR"
      mkdir drafts
      # cage ends when the script does, so only a script that got to its end
      # leaves its mark.
      ${lib.getExe' pkgs.coreutils "timeout"} 180 ${lib.getExe' pkgs.dbus "dbus-run-session"} \
        --dbus-daemon=${lib.getExe' pkgs.dbus "dbus-daemon"} \
        --config-file=${pkgs.dbus}/share/dbus-1/session.conf -- \
        cage -- ${lib.getExe pkgs.bash} -c \
        '${lib.getExe python} ${./dialogs-asked.py} ${dialog}/bin/dialog-of-its-own "$PWD/drafts" && touch passed'
      [ -e passed ]
      touch $out
    '';

  # A graphical machine's portal asks the launcher for a file to open or
  # save, and never GTK's dialog (src/files.rs), open-with's description
  # says it answers that, and GTK
  # 3's native chooser is told to ask the portal, its own dialogs asking
  # through the native one (dialogs-ask-the-portal.c). The description is
  # read as the check builds and never as it's evaluated: a built package
  # read at evaluation is built there, and open-with with Quickshell under
  # it, inside every evaluation of the tree's checks after either moved.
  the-launcher-chooses-files =
    let
      niri = graphical.config.xdg.portal.config.niri;
      portal = lib.findFirst (
        portal: portal.pname or "" == "open-with"
      ) null graphical.config.xdg.portal.extraPortals;
      message = "A graphical machine's file chooser isn't the launcher's, or open-with doesn't say it answers it.";
      asked =
        niri."org.freedesktop.impl.portal.FileChooser" or null == "launcher"
        && graphical.config.environment.sessionVariables.GTK_USE_PORTAL or null == "1"
        && lib.hasInfix "/lib/libdialogs-ask-the-portal.so" (
          graphical.config.environment.sessionVariables.GTK3_MODULES or ""
        );
    in
    if asked && portal != null then
      pkgs.runCommandLocal "the-launcher-chooses-files" { } ''
        grep -qF 'org.freedesktop.impl.portal.FileChooser;' \
          ${portal}/share/xdg-desktop-portal/portals/launcher.portal || {
          echo ${lib.escapeShellArg message}
          exit 1
        }
        touch $out
      ''
    else
      holds "the-launcher-chooses-files" message false;

  # A graphical machine's document portal starts again a second after it
  # fails, as when another portal took its mount (nixos.nix), and its unit
  # sets no PATH of NixOS's, which would hide fusermount3 in the wrappers.
  the-document-portal-comes-back =
    let
      unit = graphical.config.systemd.user.units."xdg-document-portal.service".text;
    in
    holds "the-document-portal-comes-back"
      "A graphical machine's document portal doesn't start again a second after it fails, or its unit hides the fusermount3 it mounts with."
      (
        lib.hasInfix "Restart=on-failure" unit
        && lib.hasInfix "RestartSec=1s" unit
        && !lib.hasInfix "PATH=" unit
      );

  # xdg-open opens a kind by the kinds it's a case of, in its declared
  # program, and a program that runs in a terminal in the terminal named for
  # it: markdown in the editor declared for text, in the terminal, and a
  # picture in its viewer. The programs and the terminal are stand-ins that
  # say what they were given; gio and xdg-terminal-exec are the real ones
  # (tests/xdg-open-opens-each-kind.sh).
  xdg-open-opens-each-kind-in-its-program =
    pkgs.runCommandLocal "xdg-open-opens-each-kind-in-its-program"
      {
        nativeBuildInputs = [
          (pkgs.callPackage ./xdg-open.nix { })
          pkgs.xdg-terminal-exec
        ];
      }
      ''
        ${lib.getExe pkgs.bash} ${./tests/xdg-open-opens-each-kind.sh} ${pkgs.shared-mime-info}
        touch $out
      '';

  # A program gio or the portal starts from its desktop entry, as Chrome for
  # a link from Slack, gets a scope of its own in app.slice, named for the
  # entry, and starts as it is where the account's systemd can't be reached;
  # a graphical machine names the wrapper doing it for GLib. systemd-run is
  # a stand-in saying what it was asked; gio is the real one
  # (tests/opened-in-a-scope-of-its-own.sh).
  opened-programs-get-scopes-of-their-own =
    let
      standIn = pkgs.writeShellScriptBin "systemd-run" ''
        echo "systemd-run $*" >> "$LAUNCHED_LOG"
        while [ "$1" != -- ]; do shift; done
        shift
        exec "$@"
      '';
      launched = pkgs.callPackage ./launched.nix { systemd = standIn; };
      named = graphical.config.environment.sessionVariables.GIO_LAUNCH_DESKTOP or "";
    in
    assert lib.assertMsg (
      named == lib.getExe (pkgs.callPackage ./launched.nix { })
    ) "A graphical machine's GIO_LAUNCH_DESKTOP isn't the launched wrapper: ${named}";
    pkgs.runCommandLocal "opened-programs-get-scopes-of-their-own"
      { nativeBuildInputs = [ pkgs.glib.bin ]; }
      ''
        export GIO_LAUNCH_DESKTOP=${lib.getExe launched}
        ${lib.getExe pkgs.bash} ${./tests/opened-in-a-scope-of-its-own.sh} \
          ${pkgs.shared-mime-info} ${lib.getExe pkgs.python3}
        touch $out
      '';
}
