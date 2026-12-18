// Reads the launcher's picks and latches (modules/quickshell/Picks.qml)
// through Quickshell itself, offscreen, as the
// `the-launcher-sets-aside-picks-it-cant-read` check runs it: `qs -p
// shell.qml` beside Picks.qml, launcher/Fading.js, launcher/Rank.js and
// Expect.js.
// A first start says nothing and keeps a pick for a word every object has a
// member by in its file alone. Each file is read into its own table by its
// own rows, a row no pick or latch reads left out, and what the file held
// kept beside it before a pick writes it. A torn picks file and a latches
// file holding a list start afresh, each set aside the same way. A picks
// file that is there and can't be loaded, laid as one that may be written
// and not read, is never written.
// What the journal says of each is read by tests/picks-kept-heard.sh.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    property string stage: "laying"
    // The stage a laying makes once its files are down.
    property string laid: ""
    // What the stage's files were laid holding.
    property string picksLaid: ""
    property string latchesLaid: ""
    // The Picks the loader made, as itself.
    readonly property Picks made: picks.item as Picks
    readonly property string folder: Quickshell.statePath("launcher-picks.json")
        .replace(/^file:\/\//, "").replace(/\/launcher-picks\.json$/, "")

    // What a view's file holds now: its reload's load is waited for, where
    // a read alone would say what the load before held.
    function held(view) {
        view.reload();
        view.waitForJob();
        return view.text();
    }

    // The queries a table or a file's text keeps, in a line.
    function queries(table) {
        return Object.keys(table).join(" ");
    }
    function queriesKept(view) {
        const text = held(view);
        return text === "" ? "nothing" : queries(JSON.parse(text));
    }

    // Starts a stage: the shell's Picks let go, its files as they were
    // removed and these laid, "-" laying none, the picks' with `mode`: 200
    // is a file a pick could write and no start can read, since one that
    // can't be written either is safe whatever the shell does.
    function lay(next, files) {
        picks.active = false;
        root.laid = next;
        root.picksLaid = files.picks === "-" ? "" : files.picks;
        root.latchesLaid = files.latches === "-" ? "" : files.latches;
        root.stage = "laying";
        laying.command = ["sh", "-c", 'mkdir -p "$1" && cd "$1" '
            + "&& rm -rf launcher-picks.json* launcher-latches.json* "
            + '&& { [ "$2" = - ] || printf %s "$2" > launcher-picks.json; } '
            + '&& { [ "$3" = - ] || printf %s "$3" > launcher-latches.json; } '
            + '&& { [ "$2" = - ] || chmod "$4" launcher-picks.json; }',
            "sh", folder, files.picks, files.latches, files.mode ?? "644"];
        laying.running = true;
    }

    function pick(typed, thing) {
        root.made.picked(typed, thing, null);
    }

    // Whether a word every object has a member by reached Object itself.
    function onObject() {
        const there = Object["program:members"] !== undefined || "program:members" in ({});
        delete Object["program:members"];
        delete Object.prototype["program:members"];
        return there;
    }

    FileView {
        id: picksFile
        path: Quickshell.statePath("launcher-picks.json")
        blockLoading: true
        printErrors: false
    }

    FileView {
        id: latchesFile
        path: Quickshell.statePath("launcher-latches.json")
        blockLoading: true
        printErrors: false
    }

    FileView {
        id: picksAside
        path: Quickshell.statePath("launcher-picks.json.unread")
        blockLoading: true
        printErrors: false
    }

    FileView {
        id: latchesAside
        path: Quickshell.statePath("launcher-latches.json.unread")
        blockLoading: true
        printErrors: false
    }

    Process {
        id: laying
        onExited: code => {
            if (code !== 0)
                return Expect.fail(`the files for "${root.laid}" weren't laid: ${code}`);
            picks.active = true;
            root.stage = root.laid;
        }
    }

    // Lets the picks' file be read again, to say what it holds.
    Process {
        id: unlocking
        command: ["chmod", "644", `${root.folder}/launcher-picks.json`]
        onExited: root.stage = "unlocked"
    }

    Loader {
        id: picks
        active: false
        sourceComponent: Component {
            Picks {}
        }
    }

    // What the files hold is read until it says what the stage waits for:
    // each is written on its own time.
    Timer {
        interval: 50
        repeat: true
        running: root.stage !== "laying" && root.stage !== "done"
        onTriggered: {
            const read = `${root.queries(root.made.picks)}|${root.queries(root.made.latches)}`;
            const aside = root.held(picksAside) === root.picksLaid
                && root.held(latchesAside) === root.latchesLaid;
            if (root.stage === "a first start") {
                if (read !== "|")
                    return Expect.fail(`a first start read ${read}`);
                root.pick("constructor", "program:members");
                root.stage = "a first pick";
            } else if (root.stage === "a first pick"
                && root.queriesKept(picksFile) === "constructor") {
                if (root.onObject() || root.held(picksAside) !== "")
                    return Expect.fail("a first pick went past its file");
                root.lay("rows left out", {
                    picks: JSON.stringify({ sl: null,
                        s: { "program:slack": { n: 1, c: 1, t: 5 } } }),
                    latches: JSON.stringify({ sl: "program:slack",
                        s: { on: "program:slack" }, gone: 7 })
                });
            } else if (root.stage === "rows left out" && aside) {
                // Each file by its own rows: the picks' read as the latches'
                // keeps no query here, and the latches' as the picks' only "s".
                if (read !== "s|sl s")
                    return Expect.fail(`files with a row to leave out read as ${read}`);
                root.pick("s", "program:slack");
                root.stage = "a pick over rows left out";
            } else if (root.stage === "a pick over rows left out"
                && root.held(picksFile).includes('"c":2')) {
                if (root.queriesKept(picksFile) !== "s" || !aside)
                    return Expect.fail(`a pick over rows left out kept ${root.held(picksFile)}`);
                root.lay("torn", { picks: "{ torn", latches: "[7]" });
            } else if (root.stage === "torn" && aside) {
                if (read !== "|")
                    return Expect.fail(`a torn file and a list read as ${read}`);
                root.pick("constructor", "program:members");
                root.stage = "a pick over the torn";
            } else if (root.stage === "a pick over the torn"
                && root.queriesKept(picksFile) === "constructor") {
                if (root.onObject() || !aside)
                    return Expect.fail("a pick over a torn file went past its file");
                root.lay("locked", { picks: '{"kept":{"program:kept":{"n":1,"c":1,"t":5}}}',
                    latches: "-", mode: "200" });
            } else if (root.stage === "locked") {
                if (read !== "|")
                    return Expect.fail(`a file that can't be loaded read as ${read}`);
                root.pick("sl", "program:slack");
                root.stage = "a pick over the locked";
            } else if (root.stage === "a pick over the locked"
                && root.queriesKept(latchesFile) !== "nothing") {
                // The latches are written after the picks would be.
                root.stage = "unlocking";
                unlocking.running = true;
            } else if (root.stage === "unlocked" && root.held(picksFile) !== "") {
                // Read till it gives what it holds, as every read here is.
                if (root.held(picksFile).includes('"sl"'))
                    return Expect.fail("a file that couldn't be loaded was written: "
                        + root.held(picksFile));
                if (root.held(picksFile) !== root.picksLaid)
                    return;
                if (root.held(picksAside) !== "")
                    return Expect.fail("a file that couldn't be loaded was set aside");
                root.stage = "done";
                console.info("every case holds");
                Qt.callLater(() => Qt.exit(0));
            }
        }
    }

    Timer {
        interval: 20000
        running: true
        onTriggered: Expect.fail(`stuck at ${root.stage}, the picks' file holding `
            + `${root.held(picksFile)} and the latches' ${root.held(latchesFile)}, with `
            + `${root.held(picksAside)} and ${root.held(latchesAside)} set aside`)
    }

    Component.onCompleted: lay("a first start", { picks: "-", latches: "-" })
}
