# The checks of the sessions kitty, reopening sessions where they were, and
# the connections to the node they are read from, which the folder's
# checks.nix gathers with every other place's; its opening comment says why
# each place keeps its own.
{
  account,
  copied,
  graphical,
  holds,
  lib,
  noFonts,
  pkgs,
  qs,
  ranJudged,
  shellFolderLint,
  singleton,
  verdict,
  ...
}:
let
  # Joel away, so what waits for him to go opens; a case sets it as it needs.
  away = singleton "Away.qml" "property bool now: true";
  # What the cases with niri stood in run beside Sessions.qml, shared by
  # each check here whose stand-ins are these; one with a niri of its own
  # takes the rest. niri has Joel's window on the screen's first workspace,
  # and the empty one it keeps last; a test makes more as windows open there.
  reopenStandIns = {
    niri = ../tests/stand-ins/hosted-reopen-niri.qml;
    options = singleton "Options.qml" ''
      readonly property var sounds: ({ wants: "", answered: "", player: "" })
    '';
    quiet = singleton "Quiet.qml" ''
      property bool on: false
    '';
    notices = singleton "Notices.qml" ''
      property var live: ({})
      function mark(id, read) {}
    '';
    waiting = singleton "WaitingOnYou.qml" ''
      readonly property var standing: ({})
    '';
    # Keeps each line the journal is told, for a case that reads one.
    report = singleton "Report.qml" ''
      property var said: []
      function say(text) {
          said = said.concat([text]);
      }
    '';
  };
  # A case of a monitor coming and going, run under Quickshell as `name` with
  # niri stood in, beside Sessions.qml, the stand-ins above and the screens
  # and walks such cases share (modules/quickshell/tests/screens-cases.js).
  # A walk looks for each session's folder with sh, as on Joel's desktop.
  screensCase =
    name: case:
    # Kept in Nix because each line copies a file Nix gives it beside the
    # case, or sets what Quickshell runs it with.
    pkgs.runCommandLocal name { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${reopenStandIns.waiting} WaitingOnYou.qml
      cp ${reopenStandIns.report} Report.qml
      cp ${case} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../tests/screens-cases.js} screens-cases.js
      cp ${reopenStandIns.niri} Niri.qml
      cp ${reopenStandIns.options} Options.qml
      cp ${reopenStandIns.quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${reopenStandIns.notices} Notices.qml
      export PATH=${lib.makeBinPath [ pkgs.bash ]}:$PATH
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/daemons
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';
  # A case of Go To, run under Quickshell as `name` beside Sessions.qml and
  # the stand-ins above, with the machine's node stood in
  # (modules/quickshell/tests/stand-ins/go-to-node.qml) holding the sessions
  # such cases share (modules/quickshell/tests/go-to-cases.js), and the one
  # address every ostiole answers at beside it for a case that stands it up
  # (modules/quickshell/tests/stand-ins/ostioles-at.qml). `laid` is
  # what the case needs under the runtime folder or in its environment
  # before it runs.
  # The lines a case's check wants the shell itself to have written, one
  # to a line of `file` as the case's own steps read them, its why with it.
  wroteIn = file: lib.filter (line: line != "") (lib.splitString "\n" (builtins.readFile file));
  # The same, with `wrote` the lines the shell itself must have written
  # by the time it has run, each whole but for the "sessions: " it opens
  # with (modules/quickshell/tests/sessions-wrote.sh, held to that by
  # sessions-wrote-wants-whole.sh before it is trusted).
  goToCaseHeard =
    name: case: laid: wrote:
    # Kept in Nix because each line copies a file Nix gives it beside the
    # case, or sets what Quickshell runs it with.
    pkgs.runCommandLocal name { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${reopenStandIns.waiting} WaitingOnYou.qml
      cp ${reopenStandIns.report} Report.qml
      cp ${case} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../tests/go-to-cases.js} go-to-cases.js
      cp ${../tests/stand-ins/go-to-node.qml} GoToNode.qml
      cp ${../tests/stand-ins/ostioles-at.qml} OstiolesAt.qml
      cp ${reopenStandIns.niri} Niri.qml
      cp ${reopenStandIns.options} Options.qml
      cp ${reopenStandIns.quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${reopenStandIns.notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/daemons
      ${laid}
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      # What the shell said is judged as well as how it ended, by the guard
      # the Wi-Fi cases run under (checks/judged.nix): a handler that throws
      # ends no case, and a timer of an answered ask did so unseen at every
      # Go To (2026-12-15).
      ${ranJudged qs}
      ${lib.getExe pkgs.bash} ${../tests/sessions-wrote-wants-whole.sh} \
        ${../tests/sessions-wrote.sh} || failed=1
      ${lib.getExe pkgs.bash} ${../tests/sessions-wrote.sh} said \
        ${lib.escapeShellArgs wrote} || failed=1
      ${verdict}
      touch $out
    '';
in
{
  # Every connection the shell holds to a realm's node says who reads it, or
  # the place it watches, beside its socket, so a stall hearing one of its
  # lines names which of them spoke (Hearing.notedAs): eleven go to the one
  # socket, and the first count was six, so five went on under the node's
  # bare name with no check to say so (#8948's round). A Daemon is read from
  # its opening line to the first line that only closes a brace, so its
  # reader is said before any handler of its own. No two say one reader,
  # and a node's socket is named in none but a connection, so none goes
  # uncounted under another name; planted shells see the reading refuse
  # each (#8991's round), a socket handed on beside where it's made up or
  # asked for among them (#9016's round).
  every-connection-to-a-node-says-who-reads-it =
    let
      qml = lib.fileset.fileFilter (file: file.hasExt "qml") ../.;
      shell = lib.fileset.toSource {
        root = ../.;
        fileset = lib.fileset.difference qml ../tests;
      };
    in
    pkgs.runCommandLocal "every-connection-to-a-node-says-who-reads-it" { } ''
      ${lib.getExe pkgs.bash} ${../tests/node-readers.sh} ${shell}
      ${lib.getExe pkgs.bash} ${../tests/node-readers-planted.sh} ${../tests/node-readers.sh}
      touch $out
    '';

  # A switch never restarts the kitty every session's window is in, so no
  # switch closes them.
  the-sessions-kitty-outlives-a-switch =
    holds "the-sessions-kitty-outlives-a-switch"
      "A switch would restart the sessions' kitty, closing every session's window."
      (
        ((account graphical).systemd.user.services.sessions-kitty.Unit.X-SwitchMethod or null) == "keep-old"
      );

  # The sessions' kitty draws only the frames niri asks for, so the windows
  # niri doesn't show stop being drawn.
  the-sessions-kitty-keeps-niris-pace =
    let
      service = (account graphical).systemd.user.services.sessions-kitty.Service;
    in
    holds "the-sessions-kitty-keeps-niris-pace"
      "The sessions' kitty draws as it pleases, so every hidden session's window is drawn too."
      (lib.any (lib.hasInfix "-o sync_to_monitor=yes") (lib.toList (service.ExecStart or [ ])));

  # The sessions' kitty is asked for windows only over its own socket, in a
  # runtime folder only Joel's login opens, never as a single instance whose
  # name any program could take first and be handed every session's window.
  the-sessions-kitty-answers-only-its-own-socket =
    let
      service = (account graphical).systemd.user.services.sessions-kitty.Service;
      started = lib.concatStringsSep " " (lib.toList (service.ExecStart or [ ]));
    in
    holds "the-sessions-kitty-answers-only-its-own-socket"
      "The sessions' kitty answers a single instance or a socket others can open, so another program could take its windows."
      (
        lib.hasInfix "--listen-on unix:%t/pi-sessions/kitty.sock" started
        && lib.hasInfix "-o allow_remote_control=socket-only" started
        && !(lib.hasInfix "--instance-group" started)
        && !(lib.hasInfix " -1 " started)
        && (service.RuntimeDirectory or null) == "pi-sessions"
        && (service.RuntimeDirectoryMode or null) == "0700"
      );

  # The sessions' kitty writes its pid beside its socket, which names none,
  # so the shell finds a session's window among those that kitty draws,
  # and then tells the shell it started, as a watch on the file misses one
  # written in a folder made anew, and a kitty started again draws nothing
  # till asked, so a viewer kept for one would wait on what never comes.
  # The write first, failing the start where it fails, as a kitty with no
  # pid beside it would have every window refused; then the call, bounded
  # and only journalled where it fails, as at login the shell may not
  # listen yet and a failed call would stop the kitty; and by the name the
  # shell's "sessions" IpcHandler answers.
  the-sessions-kitty-says-its-pid =
    let
      service = (account graphical).systemd.user.services.sessions-kitty.Service;
      written = lib.concatStringsSep " " (lib.toList (service.ExecStartPost or [ ]));
      inOrder =
        ".*%t/pi-sessions/kitty\\.pid \\|\\| exit 1;"
        + " [^;|]*/timeout [0-9]+ [^;|]* ipc call sessions kittyStarted [^;|]*"
        + "\\|\\| echo [^;|]*>&2'";
      # The "sessions" IpcHandler, from its target to its closing brace.
      handler = lib.splitString "target: \"sessions\"" (builtins.readFile ../Sessions.qml);
      answered =
        builtins.length handler == 2
        && lib.hasInfix "function kittyStarted(): void {\n            root.kittyStarted();" (
          lib.head (lib.splitString "\n    }\n" (lib.last handler))
        );
    in
    holds "the-sessions-kitty-says-its-pid"
      "The sessions' kitty writes no pid beside its socket, or never tells the shell it started, so the shell can't tell which windows it draws, or waits on a kitty come back."
      (lib.hasInfix "$$MAINPID" written && builtins.match inOrder written != null && answered);

  # A session's window is asked of the sessions kitty over its socket, or of
  # the unit's own kitty from before it listened, waiting for one starting
  # again and opening nothing with neither, as the script the shell links
  # and runs does, through each door (modules/quickshell/tests/
  # opens-in-sessions-doors.sh), and the packaged kitten says an unanswered
  # launch, and a socket nothing listens on, in the words the script reads.
  # Each door's run is cut at 20 s, and the whole at twenty minutes, past
  # every run's cut together (36 runs and the packaged kitten's half
  # minute, under twelve minutes), so a wait that runs on fails by name,
  # even in each run at once.
  the-sessions-kitty-is-asked-only-its-own-way =
    let
      linked = (account graphical).xdg.configFile."quickshell/opens-in-sessions.sh".source;
    in
    pkgs.runCommandLocal "the-sessions-kitty-is-asked-only-its-own-way" { } ''
      ${lib.getExe' pkgs.coreutils "timeout"} 1200 ${lib.getExe pkgs.bash} \
        ${../tests/opens-in-sessions-doors.sh} ${pkgs.bash}/bin/sh ${linked} \
        ${lib.getExe pkgs.python3} ${../Sessions.qml} \
        ${lib.getExe' pkgs.kitty "kitten"}
      touch $out
    '';

  # The words that join a session another machine holds run under the
  # script the shell links, which tells the shell how they ended only
  # where they ended badly by themselves, as ssh's do when its connection
  # drops, never where they ended well or the window was hung up under
  # them, as Joel closing it does, through each of those
  # (modules/quickshell/tests/join-ends-doors.sh), in the words the
  # shell's handler takes. The whole is cut at a minute, so a join that
  # never hangs up fails by name.
  a-join-cut-tells-the-shell =
    let
      linked = (account graphical).xdg.configFile."quickshell/join-ends.sh".source;
    in
    pkgs.runCommandLocal "a-join-cut-tells-the-shell" { } ''
      ${lib.getExe' pkgs.coreutils "timeout"} 60 ${lib.getExe pkgs.bash} \
        ${../tests/join-ends-doors.sh} ${pkgs.bash}/bin/sh ${linked} \
        ${../tests/stand-ins/shell-hears.sh} ${../tests/stand-ins/join-words.sh} \
        ${../Sessions.qml}
      touch $out
    '';

  # The sessions' kitty keeps what it swaps out compressed in memory, so a
  # session's window Joel comes back to never draws from disk.
  the-sessions-kitty-stays-off-the-disk =
    holds "the-sessions-kitty-stays-off-the-disk"
      "The sessions' kitty writes its swapped memory out to disk, so a window he comes back to reads it back."
      (
        ((account graphical).systemd.user.services.sessions-kitty.Service.MemoryZSwapWriteback or true)
        == false
      );

  # Reopen Them All puts each session back on its own screen, found by what
  # the screen is rather than its connector, a gone screen's workspaces
  # after the one in use's and to it once it's back, and each window that
  # reopens itself beside those kept with it, and begins the next session
  # only while the machine queue says there's room, as
  # modules/quickshell/tests/places.qml holds Places.js, Reopening.js and
  # Viewers.js to it in Qt's own engine, GivingBack.js to which window is
  # Joel's as sessions join a walk, HeldListing.js to a listing of what
  # is held that failed telling nothing, SessionLines.js to journal lines
  # that keep outside words in them, SessionReturns.js to who brings
  # back each session a boot ended, WantRaisings.js to which raising of
  # its want an ask is, WantMoves.js to what a start moved of one, and
  # WantTurns.js to the one bell of an ask whose answer was turned back
  # and to the line of a refused watch of the asks he answered.
  reopening-finds-each-screen =
    let
      qt = pkgs.qt6.qtdeclarative;
    in
    pkgs.runCommandLocal "reopening-finds-each-screen" { } ''
      cp ${../tests/places.qml} places.qml
      ${copied [
        "GivingBack.js"
        "HeldListing.js"
        "Places.js"
        "Reopening.js"
        "SessionLines.js"
        "SessionReturns.js"
        "SessionStarts.js"
        "StartHolder.js"
        "StartRealm.js"
        "Viewers.js"
        "WantMoves.js"
        "WantRaisings.js"
        "WantTurns.js"
      ]}
      export HOME=$TMPDIR LANG=C.UTF-8 QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      QML_IMPORT_PATH=${qt}/lib/qt-6/qml timeout 60 ${qt}/bin/qml places.qml
      touch $out
    '';

  # pi's sessions are known by their own records as the machine's node
  # holds them, never by a window's title, and each one's window by the app
  # id it opened with, or for one opened without, through the kitty it runs
  # in (modules/quickshell/tests/sessions.qml), with the node, the agents
  # daemon, niri and kitten stood in over what
  # modules/quickshell/tests/stand-ins/sessions-state.sh lays out. What the
  # journal alone tells is read from what that shell said
  # (modules/quickshell/tests/sessions-heard.sh). Then two
  # shells over the same state: one puts two asks off a moment apart, and
  # the next starts with both (modules/quickshell/tests/sessions-kept.qml).
  # The first may let go of no write, which Quickshell says as a dropped
  # operation: one let go ends unheard, and a later write could cross it.
  a-session-is-known-by-its-own-record =
    let
      # A program the kernel names `portal`, as the real one's is, for the
      # lines a case writes of a portal running.
      portalRunning = pkgs.writeShellScriptBin "portal" (
        builtins.readFile ../tests/stand-ins/portal-running.sh
      );
      # And one the kernel names by a longer word that begins and ends with
      # the portal's, as a wrapper round it or a desktop's own portal would
      # be: no portal, by its whole name.
      portalLike = pkgs.writeShellScriptBin "portal-portal" (
        builtins.readFile ../tests/stand-ins/portal-running.sh
      );
      # Three windows of the same title, one of kitty 500's and two of 600's,
      # the second opened as pi-session.7 and laid out in workspace 3's
      # second column, each with the app id it opened with kept, as Niri.qml
      # keeps it; the windows daemon tells of the same three
      # (modules/quickshell/tests/sessions.qml).
      niri = singleton "Niri.qml" ''
        property var windows: ({
          "10": { id: 10, pid: 500, title: "\u03c0 - Lighthouse", opened: "kitty" },
          "20": { id: 20, pid: 600, title: "\u03c0 - Lighthouse", opened: "kitty" },
          "21": { id: 21, pid: 600, title: "\u03c0 - Lighthouse", opened: "pi-session.7",
            workspace_id: 3, layout: { pos_in_scrolling_layout: [2, 1] } }
        })
        property int revision: 0
        // Whether niri's own stream stands in for a windows daemon that
        // isn't answering, as Niri.qml says it; a case sets it.
        property bool standIn: false
        property var current: null
        // The window Joel is in, none, which a press's goingTo keeps.
        property var focused: null
        // Workspace 5, where a sleeper's window was, and 8, named for the
        // orchestrator of a session elsewhere, Joel on another.
        property var workspaces: ({
          "5": { id: 5, is_focused: false },
          "8": { id: 8, name: "FARLED", is_focused: false }
        })
        property var acted: null
        property var spawned: []
        property var spawns: []
        // Said by a case as a viewer's window comes, as niri says it.
        signal windowOpenedOrChanged(var window)
        function act(request) { acted = request; }
        // Asked anything, as Sessions asks for the outputs, it never
        // answers, as niri doesn't a request it refused.
        function request(asked, answer) {}
        // No workspace is known, the focused one included.
        function workspace(id) { return null; }
        function spawn(command) {
          spawned = command;
          spawns = spawns.concat([command.join(" ")]);
        }
      '';
      # A want bell with a sound, and an answer's with its own, as on
      # Joel's desktop, so a case hears each rung or held; the stand-ins
      # the other checks share set none. A calls program is named as there
      # too, which the case stands in and never runs.
      options = singleton "Options.qml" ''
        readonly property var sounds: ({
          wants: "bell.oga", answered: "answer.oga", player: "ring", calls: "on-a-call"
        })
      '';
      # For You's holding (ForYouHolds.qml) is the shell's own here, so a case reads the
      # count it makes of the sessions (tests/sessions.qml's anAnsweredAskStaysGone):
      # beside them it reads the notices kept and what he can do now, none of either.
      # What he can do now is the case's to say anew, which makes again every list of
      # the sessions that ask.
      notices = singleton "Notices.qml" ''
        property var live: ({})
        property var resting: ({})
        property var history: []
        function mark(id, read) {}
      '';
      waiting = singleton "WaitingOnYou.qml" ''
        property var standing: ({})
        readonly property var now: []
      '';
      inherit (reopenStandIns)
        quiet
        report
        ;
    in
    pkgs.runCommandLocal "a-session-is-known-by-its-own-record" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-state.sh} $XDG_STATE_HOME
      export PATH=$XDG_STATE_HOME/bin:$PATH
      ${copied [
        "Daemon.qml"
        "ForYouHolds.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${waiting} WaitingOnYou.qml
      cp ${report} Report.qml
      cp ${../tests/sessions.qml} shell.qml
      # Laid out beside the first shell, before the lint, which reads the
      # folder once: copied over shell.qml after it, no linter read it (a
      # council, 2026-12-09).
      cp ${../tests/sessions-kept.qml} sessions-kept.qml
      cp ${niri} Niri.qml
      cp ${options} Options.qml
      cp ${quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/daemons \
        $XDG_RUNTIME_DIR/pi-sessions $XDG_RUNTIME_DIR/portal $XDG_RUNTIME_DIR/portal/shows
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      # It reads and writes nowhere, so the build's log isn't held open by it.
      ${portalRunning}/bin/portal < /dev/null > /dev/null 2>&1 &
      export PORTAL_PID=$!
      ${portalLike}/bin/portal-portal < /dev/null > /dev/null 2>&1 &
      export PORTAL_LIKE_PID=$!
      # Both are ended however the shell's run ends.
      ran=0
      timeout 60 ${qs} -p shell.qml 2>&1 | tee said.log || ran=$?
      kill "$PORTAL_PID" "$PORTAL_LIKE_PID"
      [ "$ran" = 0 ] || { echo "the shell's run ended $ran"; exit 1; }
      ${lib.getExe pkgs.bash} ${../tests/sessions-heard.sh} said.log
      KEPT=put timeout 30 ${qs} -p sessions-kept.qml 2>&1 | tee put.log
      [ "$(grep -c 'dropped operation' put.log)" = 0 ]
      KEPT=read timeout 30 ${qs} -p sessions-kept.qml
      touch $out
    '';

  # A session handed over while the screen is locked, beside its sender in
  # the sessions' kitty, waits once the lock is gone until the node has
  # said which window is the sender's, then goes to the sender's workspace,
  # and handed over again before its pi says it runs isn't begun twice
  # (modules/quickshell/tests/sessions-behind-the-lock.qml), with niri stood in.
  a-session-behind-the-lock-waits-for-its-kin =
    let
      # The sender's kitty's two windows, on the second workspace, the
      # second opened as pi-session.3, each with the app id it opened with
      # kept, as Niri.qml keeps it.
      niri = singleton "Niri.qml" ''
        property var windows: ({
          "20": { id: 20, pid: 600, workspace_id: 2, opened: "kitty" },
          "21": { id: 21, pid: 600, workspace_id: 2, opened: "pi-session.3" }
        })
        property int revision: 0
        property var current: null
        property var focused: null
        property var acts: []
        property var spawns: []
        signal windowOpenedOrChanged(var window)
        function act(request) { acts = acts.concat([request]); }
        function request(asked, answer) {}
        function workspace(id) {
          return ({ 1: { id: 1, idx: 1, output: "Virtual-1" },
            2: { id: 2, idx: 2, output: "Virtual-1" } })[id] ?? null;
        }
        function spawn(command) { spawns = spawns.concat([command.join(" ")]); }
      '';
      inherit (reopenStandIns)
        options
        quiet
        notices
        waiting
        report
        ;
    in
    pkgs.runCommandLocal "a-session-behind-the-lock-waits-for-its-kin" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${waiting} WaitingOnYou.qml
      cp ${report} Report.qml
      cp ${../tests/sessions-behind-the-lock.qml} shell.qml
      cp ${niri} Niri.qml
      cp ${options} Options.qml
      cp ${quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # Reopen Them All opens only the viewer of a session pi's host brought
  # back, quietly where the last boot kept it
  # (modules/quickshell/tests/sessions-hosted-reopen.qml), with the node and
  # niri stood in. Its last stages walk plain pis too, and begin them
  # through the node, since only this case has a realm, a node and a niri
  # that opens windows: what follows each answer of the node's, one that
  # never comes and one for another session among them, a hold a
  # viewer's command names, one of no plain id, one whose session comes
  # back with no window, and the order those with no kept place are
  # walked in. Its timers are fired by hand, their own spans out of reach.
  a-hosted-viewer-reopens-where-it-was =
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
    pkgs.runCommandLocal "a-hosted-viewer-reopens-where-it-was" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${waiting} WaitingOnYou.qml
      cp ${report} Report.qml
      cp ${../tests/sessions-hosted-reopen.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${../../../tests/lib/Watch.js} Watch.js
      cp ${niri} Niri.qml
      cp ${options} Options.qml
      cp ${quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium $XDG_RUNTIME_DIR/pi-sessions
      # The sessions' kitty's pid, as its unit writes it, so each viewer is
      # judged by the pid that drew it, as on Joel's desktop.
      echo 4242 > $XDG_RUNTIME_DIR/pi-sessions/kitty.pid
      # The session file of the one no holder keeps, which is begun only
      # where it left off, and so only by a file that names its folder.
      mkdir -p $HOME/.pi/agent/sessions/tmp
      echo '{"cwd":"/tmp"}' > $HOME/.pi/agent/sessions/tmp/1_s-unkept.jsonl
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      # Its walks go at the walk's pace, its named stages follow its led
      # ones, and its last looks a walk's few paces after it asks, so the
      # case runs for over a minute.
      timeout 180 ${qs} -p shell.qml
      touch $out
    '';

  # Reopen Them All passes the twin connectors its sessions were given on to
  # the windows it puts back, and those of a window put back before the walk
  # on through it unless a session took that connector, with two screens of
  # one model back on new connectors
  # (modules/quickshell/tests/sessions-twins-put-back.qml), with niri stood
  # in. Sessions handed over outside a walk give windows none, a walk
  # joined keeps the screen in use as it began, twin sessions take a
  # connector each by their own boot's places, a session kept on a screen
  # that's gone goes to
  # the screen in use as its walk began, and a window noted away from a
  # screen named for a prototype's key is noted as any other. A boot's own
  # walk puts windows back without the keys, and his press spends its once.
  # A look at the screens begun before his press puts no window back ahead
  # of the walk.
  twin-screens-each-take-their-own-windows-back =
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
    pkgs.runCommandLocal "twin-screens-each-take-their-own-windows-back" { } ''
      export HOME=$TMPDIR XDG_STATE_HOME=$PWD/state XDG_DATA_HOME=$PWD/data
      ${lib.getExe pkgs.bash} ${../tests/stand-ins/sessions-behind-the-lock-state.sh} \
        $XDG_STATE_HOME
      ${copied [
        "Daemon.qml"
        "PiSource.qml"
        "Sessions.qml"
      ]}
      cp ${waiting} WaitingOnYou.qml
      cp ${report} Report.qml
      cp ${../tests/sessions-twins-put-back.qml} shell.qml
      cp ${../../../tests/lib/Expect.js} Expect.js
      cp ${niri} Niri.qml
      cp ${options} Options.qml
      cp ${quiet} Quiet.qml
      cp ${away} Away.qml
      cp ${notices} Notices.qml
      export XDG_RUNTIME_DIR=$TMPDIR/runtime LANG=C.UTF-8 QT_QPA_PLATFORM=offscreen
      mkdir -m 700 $XDG_RUNTIME_DIR $XDG_RUNTIME_DIR/mycelium
      export FONTCONFIG_FILE=${noFonts}
      ${shellFolderLint}
      timeout 60 ${qs} -p shell.qml
      touch $out
    '';

  # Go To on a session with no window here brings the window it opens to the
  # front once niri lists it
  # (modules/quickshell/tests/sessions-go-to-focuses.qml), with the node and
  # niri stood in.
  go-to-brings-a-windowless-session-forward =
    goToCaseHeard "go-to-brings-a-windowless-session-forward" ../tests/sessions-go-to-focuses.qml
      ''
        # The talk line, read as text for where it tells the sessions it
        # took the keys and gave them back; the pacing case reads the
        # launcher's card for the same.
        cp ${../TalkLine.qml} talk-line-view.txt
        cp ${../../../tests/lib/Beside.js} Beside.js
        export QML_XHR_ALLOW_FILE_READ=1
      ''
      (import ./go-to-ends.nix).window;

  # Go To ends in the cell's own window, else in the ostiole Joel used last,
  # else in a new ostiole on the cell, one parked here as its wake is taken
  # (modules/quickshell/tests/sessions-go-to-ostiole.qml), with the
  # node, niri and the one address every ostiole answers at stood in. The
  # files ostioles also lay are laid as one killed outright would leave
  # them, saying it is on a cell the address lists nothing on, and beside
  # it a pipe, which read would never end: Go To reads none of them.
  go-to-ends-in-the-ostiole-used-last =
    goToCaseHeard "go-to-ends-in-the-ostiole-used-last" ../tests/sessions-go-to-ostiole.qml
      ''
        open=$XDG_RUNTIME_DIR/portal/open
        mkdir -p $open
        echo "700 HELDNONE" > $open/9008
        mkfifo $open/9005
      ''
      (import ./go-to-ends.nix).ostiole;

  # The ostiole his Reopen Them All ends in is one the one address lists,
  # asked as he presses (modules/quickshell/tests/sessions-reopen-asks-ostioles.qml),
  # with niri and that address stood in. The case reads what the press
  # said from Report's stand-in, which a machine with reports off has
  # none of, so each end is looked for in what the shell itself wrote.
  his-reopen-ends-in-an-ostiole-that-answers =
    goToCaseHeard "his-reopen-ends-in-an-ostiole-that-answers"
      ../tests/sessions-reopen-asks-ostioles.qml
      ''
        # The files two ostioles that run and a third killed outright would
        # have left, the third's terminal the one used last: read, they put
        # his press in a bare terminal.
        open=$XDG_RUNTIME_DIR/portal/open
        mkdir -p $open
        echo "500 LATELY" > $open/9001
        echo "600 -" > $open/9002
        echo "650 STALE" > $open/9008
      ''
      (wroteIn ../tests/sessions-reopen-ends.txt);

  # A row's own Reopen begins its session with no window and shows it in an
  # ostiole once it runs (modules/quickshell/tests/sessions-row-reopen-shows.qml),
  # with niri, the node and the one address stood in. Each end in an
  # ostiole is looked for in what the shell itself wrote, as his Reopen
  # Them All's are above.
  a-rows-reopen-is-shown-in-an-ostiole =
    goToCaseHeard "a-rows-reopen-is-shown-in-an-ostiole" ../tests/sessions-row-reopen-shows.qml ""
      (wroteIn ../tests/sessions-row-reopen-ends.txt);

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

  # A monitor plugged back in takes back the workspace niri kept on the laptop's
  # screen, even when niri is late to say the monitor is there
  # (modules/quickshell/tests/sessions-screen-comes-home.qml), with niri stood in.
  a-screen-niri-is-late-to-name-takes-its-workspaces-back = screensCase "a-screen-niri-is-late-to-name-takes-its-workspaces-back" ../tests/sessions-screen-comes-home.qml;

  # The sessions reopened while the monitor was gone go back to it, each move
  # waited for while niri hasn't carried it out
  # (modules/quickshell/tests/sessions-reopen-waits-for-niri.qml), with niri
  # stood in.
  a-reopened-session-waits-for-niri-to-move-it = screensCase "a-reopened-session-waits-for-niri-to-move-it" ../tests/sessions-reopen-waits-for-niri.qml;

  # While such a move is waited for, the focus the walk took is given back to
  # the window Joel is in, and only the focus it took
  # (modules/quickshell/tests/sessions-reopen-gives-back.qml), with niri stood
  # in.
  a-reopen-gives-back-only-the-focus-it-took = screensCase "a-reopen-gives-back-only-the-focus-it-took" ../tests/sessions-reopen-gives-back.qml;

  # As the shell first starts in a boot, the sessions the boot before ended
  # come back with no press, by Reopen Them All's own walk
  # (modules/quickshell/tests/sessions-boot-reopens.qml), with niri and the
  # agents daemon stood in.
  a-boot-brings-his-windows-back = screensCase "a-boot-brings-his-windows-back" ../tests/sessions-boot-reopens.qml;
}
