# The checks of a session started from the launcher: what each end of a
# start says, where a start on a held hypha goes, and what the harness's
# spawn decider is asked. Read by sessions.nix alone, which gives it the
# harness and stand-ins its own Go To checks run under, and kept apart from
# it because a start changes for other reasons than a reopen or a screen
# does, and so that file stays under its length.
{
  away,
  copied,
  goToCaseHeard,
  lib,
  noFonts,
  pkgs,
  qs,
  reopenStandIns,
  shellFolderLint,
  wroteIn,
}:
{
  # A start begun with no window shows nothing until its pi runs, so each
  # end of the press is told the launcher's foot, and the same start
  # pressed while the first is due begins nothing
  # (modules/quickshell/tests/sessions-start-says-its-end.qml), with niri,
  # the node and the one address stood in.
  a-start-with-no-window-says-how-it-ends =
    goToCaseHeard "a-start-with-no-window-says-how-it-ends" ../tests/sessions-start-says-its-end.qml ""
      (wroteIn ../tests/sessions-start-ends.txt);

  # A session begun with no window whose hold ends before its pi says it
  # runs is said ended, at the launcher's foot where a press of his began
  # it, and let go, so it may be begun again at once
  # (modules/quickshell/tests/sessions-begun-ends-unseen.qml), with niri,
  # the node and the one address stood in.
  a-session-begun-that-ends-unseen-says-so =
    goToCaseHeard "a-session-begun-that-ends-unseen-says-so" ../tests/sessions-begun-ends-unseen.qml ""
      (wroteIn ../tests/sessions-begun-ends.txt);

  # A start on a quest a session holds already goes to that session, woken
  # first where it is parked, and starts none, here or on another machine
  # (modules/quickshell/tests/sessions-start-goes-to-holder.qml), with niri,
  # the node, the harness's decider and the realm's mycelium stood in
  # (checks/held-start-laid.nix).
  a-start-on-a-held-hypha-goes-to-its-session =
    goToCaseHeard "a-start-on-a-held-hypha-goes-to-its-session"
      ../tests/sessions-start-goes-to-holder.qml
      (import ./held-start-laid.nix { inherit lib pkgs; })
      (wroteIn ../tests/sessions-start-holder-ends.txt);

  # A fresh session the harness hands over is asked of its spawn decider before
  # a window opens (modules/quickshell/tests/sessions-spawn-decides.qml), with
  # niri and the decider stood in.
  a-spawn-kept-in-the-background-opens-no-window =
    let
      inherit (reopenStandIns)
        niri
        options
        quiet
        notices
        waiting
        report
        ;
    in
    # Kept in Nix because each line copies a file Nix gives it beside the
    # cases, or sets what Quickshell runs them with.
    pkgs.runCommandLocal "a-spawn-kept-in-the-background-opens-no-window" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${waiting} WaitingOnYou.qml
      cp ${report} Report.qml
      cp ${../tests/sessions-spawn-decides.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      cp ${niri} Niri.qml
      cp ${options} Options.qml
      cp ${quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${notices} Notices.qml
      export SPAWN_DECIDE=${../tests/stand-ins/spawn-decide.sh} DECIDED=$PWD/decided
      touch $DECIDED
      # The pi the machine names, as the shell's unit tells it, with a
      # quote and a space in it for the shell's quoting to carry.
      export MACHINES_PI="/a/machine's own/pi"
      mkdir -p $HOME/.config/pi/agentic-harness.pi
      # The harness keeps each extension's settings under sections
      # (lib/internal/config/loader.ts), as Joel's own file does.
      echo '{"version": 1, "sections": {"quest-workflow": {"startHost": "attended"}}}' \
        > $HOME/.config/pi/agentic-harness.pi/config.json
      export PATH=${lib.makeBinPath [ pkgs.bash ]}:$PATH
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/pi-sessions
      # The sessions' kitty's pid, as its unit writes it, so each viewer is
      # judged by the pid that drew it, as on Joel's desktop.
      echo 4242 > $XDG_RUNTIME_DIR/pi-sessions/kitty.pid
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
}
