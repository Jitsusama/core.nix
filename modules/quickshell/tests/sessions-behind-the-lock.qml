pragma ComponentBehavior: Bound
// Drives a session handed over while the screen is locked, beside its
// sender in the sessions' kitty (modules/quickshell/Sessions.qml), with
// the machine's node and niri stood in, and the windows daemon told as its
// watch is, the node telling of the sender's
// session, held in kitty 600, which draws two windows, before it has said
// which of them the sender is in. The handed-over session's window opens
// with the app id the shell gave it, and the lock is let go while the
// sender's window isn't known yet. It's held until the node says the
// sender's window, by the app id it opened with, then goes to the
// sender's workspace without the focus, rather than staying where it
// opened. Its walk done, and handed over again before its own pi says it
// runs, it isn't begun a second time on its log; once the node tells of
// it, the shell lets go of the mark that held it back. It exits 0 once
// that holds, and otherwise 1, saying what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick

ShellRoot {
    id: root

    property string stage: "listed"

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    function sender() {
        return Sessions.running.find(session => session.address === "SENDER");
    }

    // A move of the handed-over window, as niri was asked for it.
    function moves() {
        return Niri.acts.filter(act => act.MoveWindowToWorkspace?.window_id === 22);
    }

    Connections {
        target: Sessions
        function onRunningChanged() {
            Qt.callLater(root.check);
        }
        function onLockLetGoChanged() {
            Qt.callLater(root.check);
        }
        function onReopeningChanged() {
            if (root.stage === "again" && Sessions.reopening !== null)
                root.walkedAgain = true;
            Qt.callLater(root.check);
        }
        function onBegunAtChanged() {
            Qt.callLater(root.check);
        }
    }
    Connections {
        target: Niri
        function onSpawnsChanged() {
            Qt.callLater(root.check);
        }
        function onActsChanged() {
            Qt.callLater(root.check);
        }
    }

    // The windows as the windows daemon serves them (modules/windows), told
    // to Sessions' watch as the daemon tells it: the two niri's stand-in
    // lists (checks.nix), and later the one handed over.
    function windowRecord(id, opened, workspace) {
        return { key: `window:${id}`, id, pid: 600, opened, workspace, column: null, down: null,
            order: 0 };
    }
    function windowsTell(said) {
        Sessions.windowsFrom.said(JSON.stringify(Object.assign({ id: "all" }, said)));
    }
    Component.onCompleted: {
        windowsTell({ records: [windowRecord(20, "kitty", 2),
            windowRecord(21, "pi-session.3", 2)] });
        Qt.callLater(check);
    }

    function check() {
        try {
            if (stage === "listed")
                listed();
            else if (stage === "opening")
                opening();
            else if (stage === "letGo")
                letGo();
            else if (stage === "told")
                told();
            else if (stage === "placed")
                placed();
            else if (stage === "again")
                again();
            else if (stage === "seen")
                seen();
        } catch (error) {
            fail(error.message);
        }
    }

    // The sender is listed, in a kitty of two windows and none named, so
    // its window isn't known; the lock is taken, and a session is handed
    // over beside the sender, as a quest's spawn hands one over.
    function listed() {
        const listed = sender();
        if (!listed)
            return;
        expect("of a kitty's two windows, neither named, the sender's isn't known",
            listed.window === null, JSON.stringify(listed.window));
        Sessions.behindTheLock = true;
        // One named for what every object has, or led by a dash, is no
        // session's to a hand-over, which words it for a shell: the first
        // is refused by that rule alone, the second by its leading alone.
        const unnamed = Sessions.handedOver(JSON.stringify({ sessions: [
            { id: "constructor", cwd: "/tmp" }, { id: "-c", cwd: "/tmp" }] }));
        expect("ones named constructor and -c are refused",
            unnamed === "refused: no session with an id and a folder", unnamed);
        // Handed over fenced, as the harness hands over what a session was
        // started with (its #1345).
        const handed = { sessions: [{ id: "s-handed", cwd: "/tmp", from: "s-sender",
            env: { PI_SANDBOX: "fence", PI_SPAWNER: "on" } }] };
        const answer = Sessions.handedOver(JSON.stringify(handed));
        expect("handed over", answer === "taken", answer);
        stage = "opening";
    }

    // Its window opens in the sessions' kitty, on the workspace Joel was
    // on, with the app id the shell gave it; the lock is let go.
    function opening() {
        const spawn = Niri.spawns.find(command => command.includes("pi --session s-handed"));
        if (!spawn)
            return;
        // The shell hands its opening script the class after the sessions
        // kitty's socket, and the script tells the window and its process
        // it (the-sessions-kitty-is-asked-only-its-own-way).
        const classed = (/\/opens-in-sessions\.sh \S+\/pi-sessions\/kitty\.sock (\S+) /
            .exec(spawn) ?? [])[1];
        expect("its window opens with an app id of its own, which its process is told",
            /^pi-(session|spawned)\.\d+$/.test(classed ?? ""), spawn);
        expect("started again fenced, as it was handed over",
            spawn.includes(" /tmp env PI_SANDBOX=fence PI_SPAWNER=on zsh -lic "), spawn);
        const window = { id: 22, pid: 600, workspace_id: 1, session: true, opened: classed };
        Niri.windows = Object.assign({}, Niri.windows, { "22": window });
        Niri.revision += 1;
        windowsTell({ changed: [windowRecord(22, classed, 1)] });
        Niri.windowOpenedOrChanged(window);
        stage = "letGo";
        Sessions.behindTheLock = false;
    }

    // Once the lock is gone, with its sender's window not known yet, it
    // waits where it opened; then the node says the sender's window.
    function letGo() {
        if (!Sessions.lockLetGo)
            return;
        expect("the sender's window not known until the node says it",
            sender().window === null, JSON.stringify(sender().window));
        expect("not moved before its sender's window is known", moves().length === 0,
            JSON.stringify(moves()));
        stage = "told";
        // Its window is read shut, so the node tells a new digest.
        tell({ changed: [{ key: "session:s-sender", held: "h-sender", told: "0000000000000001",
            window: { terminal: "kitty", id: "4", within: "unix:@kitty-600",
                app_id: "pi-session.3" } }] });
    }

    // Then it goes to its sender's workspace, without the focus.
    function told() {
        if (moves().length === 0)
            return;
        expect("the sender's window is the one opened with its app id",
            sender().window?.id === 21, JSON.stringify(sender().window));
        expect("moved to its sender's workspace, without the focus",
            JSON.stringify(moves()) === JSON.stringify([{ MoveWindowToWorkspace: {
                window_id: 22, reference: { Id: 2 }, focus: false } }]),
            JSON.stringify(moves()));
        expect("nothing focused", !Niri.acts.some(act => act.FocusWindow
            || act.FocusWorkspace || act.FocusMonitor), JSON.stringify(Niri.acts));
        stage = "placed";
        Qt.callLater(check);
    }

    // The starts of the handed-over session's pi, as niri was asked them.
    function handedStarts() {
        return Niri.spawns.filter(command => command.includes("pi --session s-handed"));
    }

    // Its walk done once it's placed, the harness hands it over again, as a
    // quest restore or spawn arriving before the node has told of its pi
    // does (KP0L6A on #8037's round).
    function placed() {
        if (Sessions.reopening !== null)
            return;
        expect("begun once as its walk ends", handedStarts().length === 1,
            handedStarts().join("\n"));
        stage = "again";
        const answer = Sessions.handedOver(JSON.stringify({ sessions: [{ id: "s-handed",
            cwd: "/tmp", from: "s-sender" }] }));
        expect("handed over again", answer === "taken", answer);
        Qt.callLater(check);
    }

    // Whether the second hand-over's walk has begun, since it begins only
    // once niri has said its screens, so a walk not yet begun isn't taken
    // for one ended.
    property bool walkedAgain: false

    // That walk ends without beginning it again; then the node tells of its
    // pi, held in the window it opened in, its told moved as a new
    // session's is, so a shut launcher takes it.
    // A second start is judged as niri is asked it, since the walk then
    // waits on a window that never comes.
    function again() {
        expect("handed over again before its pi says it runs, it isn't begun a second time",
            handedStarts().length === 1, handedStarts().join("\n"));
        if (!walkedAgain || Sessions.reopening !== null)
            return;
        stage = "seen";
        tell({ changed: [Object.assign(root.session("s-handed", "HANDED", "5"),
            { told: "0000000000000002" })] });
    }

    // Once its pi says it runs, its own presence keeps it from being begun
    // again, and the mark is let go, so once that pi ends it may be.
    function seen() {
        if ("s-handed" in Sessions.begunAt)
            return;
        expect("its mark goes as the node tells of its pi",
            Sessions.running.some(session => session.presence?.session === "s-handed"),
            JSON.stringify(Sessions.running.map(session => session.presence?.session)));
        Qt.exit(0);
    }

    // A session's record as the node tells it, its pi held in the kitty
    // window `value` of kitty 600.
    function session(id, address, value) {
        const terminal = { driverId: "kitty", kind: "kitty-window", hostId: "here", value,
            scope: "unix:@kitty-600" };
        return { key: `session:${id}`, kind: "session", heard: Date.now(), id, state: "idle",
            standing: "running", here: true, machine: Sessions.machine,
            at: new Date().toISOString(), window: null, held: null,
            presence: { session: id, addresses: [address], terminal } };
    }

    // The node's end of the shell's watch of sessions, so it can tell more.
    property var answering: null
    property var watchId: null

    // Tells the shell's watch a change, saying only what differs, as the
    // node does.
    function tell(change) {
        answering.write(`${JSON.stringify(Object.assign({ id: root.watchId }, change))}\n`);
        answering.flush();
    }

    // A stand-in for the machine's node, over the daemon interface, holding
    // the sender's session.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: asked
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const sender = root.session("s-sender", "SENDER", "4");
                    let answer = { id: ask.id, version: 1, domain: "node", state: "running" };
                    if (ask.ask === "watch" && ask.kind === "session") {
                        root.answering = asked;
                        root.watchId = ask.id;
                        answer = { id: ask.id, records: [sender] };
                    } else if (ask.ask === "watch") {
                        answer = { id: ask.id, records: [] };
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    Timer {
        running: true
        interval: 50000
        onTriggered: root.fail(`still at ${root.stage}: ${JSON.stringify(Niri.acts)}`)
    }
}
