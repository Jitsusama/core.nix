pragma ComponentBehavior: Bound
// Holds the safe word's rows in For You (modules/pineapple/SafeWord.qml)
// to what Return does on each, through Quickshell itself, over the real
// `pineapple serve` serving the stops and sayings its check writes, with
// the launcher and niri stood in. Only a stop with a web link names Return
// in the foot: one whose where is words opens nothing on Return, so its
// foot names no Return and keeps its other keys, while another kind's
// foot is as the launcher made it (launcher/FootReturn.js). Every case
// runs, each said PASS or FAIL by name, and it exits 0 only once every one
// holds, so a case broken on purpose shows alone.
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "launcher" as Launcher
import "launcher/FootReturn.js" as FootReturn

ShellRoot {
    id: root

    // The stops the check writes, by their rows' keys.
    readonly property string linked: "on:waiting:pineapple:slack:C1:1.0"
    readonly property string unlinked: "on:waiting:pineapple:quest-stop"
    // How many rows the check's stops and sayings make.
    readonly property int rowsServed: 2

    // Normal's foot for a row Return opens, as Launcher.qml's normalKeys
    // says it: Return's verb, then : and Space ?.
    readonly property var foot: [["\u21b5", "open"], [":", "commands"], ["Space ?", "keys"]]

    property bool ran: false

    // The launcher as the safe word's rows read it, open.
    QtObject {
        id: theLauncher

        property bool open: true
        property var told: []

        function tellOnOpen(lines) {
            told = lines;
        }
    }

    Launcher.SafeWord {
        id: safeWord

        launcher: theLauncher
        settings: ({ name: "pineapple" })
        onForYouChanged: {
            if (!root.ran && forYou.length >= root.rowsServed) {
                root.ran = true;
                Qt.callLater(root.runCases);
            }
        }
    }

    // Nothing here waits forever: rows that never come fail, saying so.
    Timer {
        running: true
        interval: 30000
        onTriggered: {
            if (!root.ran)
                Expect.fail(`never served ${root.rowsServed} rows: ${safeWord.forYou.length}`);
        }
    }

    // The row served under `key`, or null.
    function rowAt(key) {
        return (safeWord.forYou.find(one => one.row.key === key) ?? {}).row ?? null;
    }

    // A served row, failing the case that asks when it isn't there.
    function served(key) {
        const row = root.rowAt(key);
        Expect.expect(`the row ${key} served`, row !== null,
            JSON.stringify(safeWord.forYou.map(one => one.row.key)));
        return row;
    }

    // The cases, by what each holds.
    readonly property var cases: [
        ["a linked stop's foot names Return", () => {
            const row = root.served(root.linked);
            Expect.expect("a linked stop says its Return does something",
                row.returnsNothing === false, String(row.returnsNothing));
            Expect.same("a linked stop's foot keeps Return's open",
                FootReturn.keysOf(row, root.foot), root.foot);
        }],
        ["an unlinked stop's foot names no Return", () => {
            const row = root.served(root.unlinked);
            Expect.expect("a stop whose where is words says its Return does nothing",
                row.returnsNothing === true, String(row.returnsNothing));
            Expect.same("an unlinked stop's foot drops only Return",
                FootReturn.keysOf(row, root.foot), root.foot.slice(1));
        }],
        ["another kind's foot is unchanged", () => {
            // A row Return opens, as a program's, and a still one, as the
            // file chooser's Open the Marked before anything is marked,
            // whose foot names Tab and no Return: neither says anything of
            // Return doing nothing, so each foot is as given.
            const program = { key: "program:firefox", verb: "open" };
            const still = { key: "files:open-marked", still: true };
            const stillFoot = [["Tab", "in"], ["Space ?", "keys"]];
            Expect.same("a program's foot keeps Return",
                FootReturn.keysOf(program, root.foot), root.foot);
            Expect.same("a still row's foot keeps its Tab",
                FootReturn.keysOf(still, stillFoot), stillFoot);
        }]
    ]

    // Runs every case, says each, and exits 1 if any didn't hold.
    function runCases() {
        const failed = [];
        for (const [name, holds] of root.cases) {
            try {
                holds();
                console.info(`PASS ${name}`);
            } catch (error) {
                failed.push(name);
                console.warn(`FAIL ${name}: ${Expect.thrown(error)}`);
            }
        }
        if (failed.length > 0) {
            Expect.fail(`${failed.length} of ${root.cases.length} cases: ${failed.join("; ")}`);
            return;
        }
        Qt.callLater(Qt.exit, 0);
    }
}
