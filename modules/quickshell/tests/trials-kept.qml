// Keeps the launcher's openings (modules/quickshell/Trials.qml) through
// Quickshell itself, offscreen, as the `the-launcher-keeps-its-trials-one-by-one`
// check runs it: `qs -p shell.qml` beside Trials.qml, launcher/Trials.js and
// Expect.js.
// The list the shell kept before lines is carried into them as it starts,
// the oldest past `remember` let go; a close adds its own opening's line
// and touches none before it, so what it writes is the same however many
// are kept; a close after the pipe was killed is kept once it starts
// again; and a start with too many lines cuts them, the next close
// adding to the file cut rather than the one it replaced. Last, a slow key
// and a slow step are timed, whose lines the check reads with reports off,
// the opening keeping how late each felt key was heard; and a key and a
// drawer are said past the bar the account names, never past another.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    property string stage: "listing"
    // The file's lines as last read, and those it held before a close.
    property var lines: []
    property var before: []
    // Whether the pipe's `cat` has been killed.
    property bool killed: false
    // The Trials the loader made, as itself.
    readonly property Trials made: trials.item as Trials

    function read() {
        kept.reload();
        return kept.text().split("\n").filter(line => line !== "");
    }

    // An opening with a letter typed and nothing picked, closed.
    function openAndClose() {
        before = read();
        root.made.opened();
        root.made.pressed("letters");
        root.made.closed();
    }

    // Five openings in the list the shell kept before lines, of which the
    // newest three are kept.
    FileView {
        id: listed
        path: Quickshell.statePath("launcher-trials.json")
        blockLoading: true
        printErrors: false
        onSaved: {
            root.stage = "carrying";
            trials.active = true;
        }
    }

    FileView {
        id: kept
        path: Quickshell.statePath("launcher-trials.jsonl")
        // Every read waits, so one after a reload says what's written now.
        blockAllReads: true
        printErrors: false
    }

    // Ends the pipe as a full disk or a stray kill would: the shell's own
    // child `cat`, as this shell runs both.
    Process {
        id: killing
        command: ["sh", "-c", 'pkill -P "$PPID" -x cat']
        onExited: root.killed = true
    }

    Loader {
        id: trials
        active: false
        sourceComponent: Component {
            Trials {
                remember: 3
            }
        }
    }

    // What the file holds is read until it says what the stage waits for:
    // the pipe writes on its own time.
    Timer {
        interval: 50
        repeat: true
        running: root.stage !== "listing" && root.stage !== "done"
        onTriggered: {
            root.lines = root.read();
            // The openings listed before are 1 to 5; one closed here is new.
            const ats = root.lines.map(line => JSON.parse(line).at)
                .map(at => at <= 5 ? at : "new").join(" ");
            if (root.stage === "carrying" && ats === "3 4 5") {
                // Asked with `in`, since Trials has no such list for the lint to
                // find, while its own members are seen.
                if (!("remember" in root.made) || "trials" in root.made)
                    return Expect.fail("the shell holds the openings");
                root.stage = "closing";
                root.openAndClose();
            } else if (root.stage === "closing" && root.lines.length === 4) {
                if (root.lines.slice(0, 3).join("\n") !== root.before.join("\n"))
                    return Expect.fail(`a close rewrote what came before it: ${root.lines}`);
                if (JSON.parse(root.lines[3]).keys.letters !== 1)
                    return Expect.fail(`the close's line isn't its opening: ${root.lines[3]}`);
                root.stage = "closing again";
                root.openAndClose();
            } else if (root.stage === "closing again" && root.lines.length === 5) {
                // With one more kept, the second close still adds its line
                // alone.
                if (root.lines.slice(0, 4).join("\n") !== root.before.join("\n"))
                    return Expect.fail(`a second close rewrote what came before it: ${root.lines}`);
                if (Array.isArray(JSON.parse(root.lines[4])))
                    return Expect.fail(`a close wrote a list: ${root.lines[4]}`);
                // The pipe killed, a close while it's down is still kept.
                root.stage = "killing";
                killing.running = true;
            } else if (root.stage === "killing" && root.killed && !root.made.piped) {
                root.before = root.lines;
                root.stage = "closing while down";
                root.made.opened();
                root.made.pressed("letters");
                root.made.closed();
            } else if (root.stage === "closing while down" && root.lines.length === 6) {
                if (root.lines.slice(0, 5).join("\n") !== root.before.join("\n"))
                    return Expect.fail(`a close after the pipe ended rewrote: ${root.lines}`);
                if (JSON.parse(root.lines[5]).keys.letters !== 1)
                    return Expect.fail(`the close's line isn't its opening: ${root.lines[5]}`);
                // Started again with six lines, the shell keeps three, the
                // list from before left unread now there are lines.
                root.stage = "starting again";
                trials.active = false;
                trials.active = true;
            } else if (root.stage === "starting again" && root.lines.length === 3
                && ats === "new new new") {
                root.stage = "closing after the cut";
                root.openAndClose();
            } else if (root.stage === "closing after the cut" && root.lines.length === 4) {
                // A slow key, a slow step and a slow page down, said with
                // reports off, which the check reads: by how many letters, the
                // step keeping its arrow, and the launcher's own key whole;
                // and a down arrow heard 37 ms after its press, timed from
                // the press, which says how late it was heard.
                // A stamped key is timed from its press, how late it was
                // heard said apart; one with no press time, or heard before
                // it, from its handler alone (Trials.qml's fromPress). A
                // stamped key says when it was pressed from the opening's
                // start, and one with no press time, or timed while no
                // opening is felt, says -1.
                const pressed = (stamped, heard, from) => root.made.fromPress(1000,
                    { began: 960, stamped: stamped, heard: heard, pressed: 463 }, from);
                const felt = [pressed(true, 500.4, 400), pressed(false, 500.4, 400),
                    pressed(true, 450, 400), pressed(true, 500.4, -1)];
                const meant = [{ took: 77, late: 37, pressed: 63 },
                    { took: 40, late: 0, pressed: -1 }, { took: 40, late: 0, pressed: 63 },
                    { took: 77, late: 37, pressed: -1 }];
                if (JSON.stringify(felt) !== JSON.stringify(meant))
                    return Expect.fail(`a key's press timed as ${JSON.stringify(felt)}`);
                root.made.opened();
                // What its move spent comes where a search's parts would
                // (launcher/Arrowed.js).
                root.made.timed(2, 45, null, "down", { heardLate: 37, pressed: 63,
                    moved: " (1 placing its ground, 120 showing its row, 4 following it, 28 in"
                        + " what reads the selection; 12 rows built, 0 made)" }, "", true);
                root.made.timed(2, 900, null, "Harbour House", null, "");
                root.made.timed(2, 900, null, "\u2192 Harbour House", null,
                    "\u2192 Harbour House");
                root.made.timed(2, 900, null, "page down", null, "", true);
                // Each felt key keeps how late it was heard, 0 for one with
                // no press time, so pain-points charges that wait to hearing
                // rather than to drawing.
                const heard = root.made.trial.timed.felt.map(key => key.heard);
                if (JSON.stringify(heard) !== "[37,0,0,0]")
                    return Expect.fail(`felt keys kept as heard ${JSON.stringify(heard)} ms late`);
                // Each keeps when it was pressed too, -1 for one with no
                // press time, so pain-points charges keys queued behind one
                // wait, or waiting on the opening, once.
                const presses = root.made.trial.timed.felt.map(key => key.pressed);
                if (JSON.stringify(presses) !== "[63,-1,-1,-1]")
                    return Expect.fail(`felt keys kept as pressed at ${JSON.stringify(presses)}`);
                // A letter drawn in a stalled arrow's frame keeps its own
                // line, its search's parts first, then the arrow's move as
                // launcher/Arrowed.js's framed words an earlier key's.
                root.made.timed(3, 170, { lists: 1, rows: 0, answers: 2 }, "Harbour", {
                    moved: " (a key before it in its frame moved in 153 ms: 0 placing its"
                        + " ground, 150 showing its row, 0 following it, 3 in what reads the"
                        + " selection; 0 rows built, 0 made; its frame drew 2 keys)" }, "");
                // The bar a key is said past is the account's to name, 40 ms
                // in this check (Options.feltPast): a key and a drawer under
                // it write no line, each past it writes one, and the check
                // reads which were written.
                root.made.timed(2, 30, null, "end", null, "", true);
                root.made.timed(2, 41, null, "home", null, "", true);
                const drawer = { making: 1, waiting: 2, drawing: 3, came: "new" };
                root.made.drawerTimed("under", 30, drawer);
                root.made.drawerTimed("past", 41, drawer);
                const barred = [root.made.felt(40), root.made.felt(41)];
                if (JSON.stringify(barred) !== "[false,true]")
                    return Expect.fail("a key at the account's bar and one past it are felt as "
                        + JSON.stringify(barred));
                root.stage = "done";
                console.info("every case holds");
                Qt.callLater(() => Qt.exit(0));
            }
        }
    }

    Timer {
        interval: 20000
        running: true
        onTriggered: Expect.fail(`stuck at ${root.stage}, the file holding ${root.lines}`)
    }

    Component.onCompleted: listed.setText(JSON.stringify([1, 2, 3, 4, 5].map(at => ({
        at, home: "today", keys: { letters: 0 }
    }))))
}
