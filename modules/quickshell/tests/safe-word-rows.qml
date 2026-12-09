pragma ComponentBehavior: Bound
// Holds the safe word's rows in For You (modules/pineapple/SafeWord.qml)
// to what Return does on each, through Quickshell itself, over the real
// `pineapple serve` serving the stops and sayings its check writes, with
// the launcher and niri stood in. Only a stop with a web link names Return
// in the foot: one whose where is words, a stranger's quest stop or Joel's
// own Pause All, opens nothing on Return, so its foot names no Return and
// keeps its other keys, while another kind's foot is as the launcher made
// it (launcher/FootReturn.js). Each stop is a thing with a drawer, and
// only the linked one's offers Open by Return, as its body says, Return
// opening its link through xdg-open. Each of the five alerts, a saying
// that stopped nothing, draws a drawer too. Every row holds an act d
// clears it by, where For You shows it: a stop its Resume, asked once
// first, and an alert its Leave It, at once (Joel, 29 Nov: "no way for
// me to remove it"). A refusal's code, handed to the safe word as the
// daemon would answer it and with no press made, is told to the launcher
// by the words of its code, under the name its act is shown by: a stop
// whose record couldn't be read is said to stand still, perhaps,
// whichever act it was, and never to have moved on.
// Every case runs, each said PASS or FAIL by name, and it exits 0 only
// once every one holds, so a case broken on purpose shows alone.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "Operators.js" as Operators
import "launcher" as Launcher
import "launcher/FootReturn.js" as FootReturn
import "launcher/Showing.js" as Showing

ShellRoot {
    id: root

    // The stops the check writes, by their rows' keys.
    readonly property string linked: "on:waiting:pineapple:slack:C1:1.0"
    readonly property string unlinked: "on:waiting:pineapple:quest-stop"
    // Joel's own Pause All, as pineapple's pause::record writes it.
    readonly property string pauseAll: "on:waiting:pineapple:stop-all-1700000000000"
    // The alerts, one of each verdict, by what each says, the thread its
    // row is keyed by being that same word.
    readonly property var alerts: ["asked", "joke", "no-tag", "unopened", "resume"]
    // How many rows the check's stops and sayings make.
    readonly property int rowsServed: 8

    // Normal's foot for a row Return opens that holds parts, as
    // Launcher.qml's normalKeys says it: Return's verb, Tab in, then : and
    // Space ?. Tab is there so dropping only Return shows it kept, as a still
    // row would not keep it.
    readonly property var foot: [["\u21b5", "open"], ["Tab", "in"], [":", "commands"],
        ["Space ?", "keys"]]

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

    // A row's drawer as the launcher draws it (Launcher.qml's detailed and
    // drawerOf): a thing opening nothing and in no category, whose plate
    // says more than its row, with the acts the plate gives kept.
    function drawn(row) {
        Expect.expect(`${row.key} is a thing the launcher draws a drawer for`,
            row.thing === true && !row.opens && !row.category,
            JSON.stringify({ thing: row.thing, opens: row.opens, category: row.category }));
        const plate = row.drawer();
        Expect.expect(`${row.key}'s drawer says more than its row`, Showing.adds(plate, row),
            JSON.stringify(plate));
        return Showing.acted(plate, row);
    }

    // What the drawer's acts are named and keyed, as Drawer.qml lists them.
    function actsSaid(plate) {
        return (plate.acts ?? []).map(act => [act.name, act.key]);
    }

    // A fact of a drawer, by its label's id, or undefined.
    function factOf(plate, id) {
        return ((plate.facts ?? []).find(one => one.label === Words.name(id)) ?? {}).value;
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
        ["a linked stop's drawer opens and offers Open by Return", () => {
            const row = root.served(root.linked);
            const plate = root.drawn(row);
            Expect.same("a linked stop's drawer says what was said",
                root.factOf(plate, "pineapple:fact:said"), "pineapple override");
            Expect.same("a linked stop's drawer says where, its link",
                root.factOf(plate, "pineapple:fact:where"),
                "https://example.slack.com/archives/C1/p1");
            Expect.same("a linked stop's drawer says Return opens where it was said",
                plate.body, Words.of("for-you:source:pineapple").tells.stop);
            Expect.same("a linked stop's drawer offers Open by Return, then its verbs",
                root.actsSaid(plate), [[Words.name("pineapple:act:open"), "\u21b5"],
                    [Words.name("verb:pineapple:resume"), ""],
                    [Words.name("verb:pineapple:widen"), ""]]);
        }],
        ["a linked stop's Return opens its link, as its drawer says", () => {
            const row = root.served(root.linked);
            const body = root.drawn(row).body;
            Expect.expect("a linked stop's drawer says Return opens where it was said",
                body.includes("Return opens where it was said"), body);
            // Return on a row that stays runs it (Launcher.qml's run), and
            // niri's stand-in keeps what that asks it to spawn.
            const before = Niri.spawned.length;
            row.run();
            Expect.same("Return on a linked stop opens its link through xdg-open",
                Niri.spawned.slice(before),
                [["xdg-open", "https://example.slack.com/archives/C1/p1"]]);
        }],
        ["an unlinked stop's drawer offers no Open, its Return opening nothing", () => {
            const row = root.served(root.unlinked);
            const plate = root.drawn(row);
            Expect.same("an unlinked stop's drawer says where in words",
                root.factOf(plate, "pineapple:fact:where"), "a quest stop in SAFEQB");
            Expect.same("an unlinked stop's drawer says nothing of Return opening",
                plate.body, Words.of("for-you:source:pineapple").tells["stop:unlinked"]);
            Expect.same("an unlinked stop's drawer offers only its verbs, Resume first",
                root.actsSaid(plate), [[Words.name("verb:pineapple:resume"), ""],
                    [Words.name("verb:pineapple:widen"), ""]]);
            // Return on a row that stays only runs it (Launcher.qml's run),
            // and this one's run opens nothing, so the foot names no Return.
            const before = Niri.spawned.length;
            row.run();
            Expect.same("Return on an unlinked stop opens nothing",
                Niri.spawned.slice(before), []);
        }],
        ["Joel's own Pause All names no Return and offers only Resume", () => {
            const row = root.served(root.pauseAll);
            Expect.expect("Joel's own stop says he stopped them",
                String(row.name).startsWith("You stopped"), row.name);
            Expect.expect("Joel's own stop says its Return does nothing",
                row.returnsNothing === true, String(row.returnsNothing));
            Expect.same("Joel's own stop's foot drops only Return",
                FootReturn.keysOf(row, root.foot), root.foot.slice(1));
            const plate = root.drawn(row);
            Expect.same("Joel's own stop's drawer says what he said",
                root.factOf(plate, "pineapple:fact:said"), "pineapple stop all");
            Expect.same("Joel's own stop's drawer says where in words",
                root.factOf(plate, "pineapple:fact:where"), "pineapple stop all on vm");
            Expect.same("Joel's own stop's drawer says nothing of Return opening",
                plate.body, Words.of("for-you:source:pineapple").tells["stop:unlinked"]);
            // A stop on everything has nothing wider to stop.
            Expect.same("Joel's own stop's drawer offers only Resume",
                root.actsSaid(plate), [[Words.name("verb:pineapple:resume"), ""]]);
            const before = Niri.spawned.length;
            row.run();
            Expect.same("Return on Joel's own stop opens nothing",
                Niri.spawned.slice(before), []);
        }],
        ["each of the five alerts draws a drawer", () => {
            const tells = Words.of("for-you:source:pineapple").tells;
            for (const what of root.alerts) {
                const row = root.served(`on:waiting:pineapple:${what}:C3:${what}`);
                const plate = root.drawn(row);
                Expect.same(`the ${what} alert's drawer says what it tells`,
                    plate.body, tells[what]);
                Expect.same(`the ${what} alert's drawer says where, its link`,
                    root.factOf(plate, "pineapple:fact:where"),
                    `https://example.slack.com/archives/C3/p${what}`);
                const verbs = what === "resume" ? ["approve", "dismiss"] : ["stop", "dismiss"];
                Expect.same(`the ${what} alert's drawer offers Open by Return, then its verbs`,
                    root.actsSaid(plate), [[Words.name("pineapple:act:open"), "\u21b5"]]
                        .concat(verbs.map(verb => [Words.name(`verb:pineapple:${verb}`), ""])));
            }
        }],
        ["the launcher's foot drops Return only where it names the row's keys", () => {
            // Launcher.qml's keysFor gives FootReturn.keysFor the keys of each
            // way, read from its state, so each stands in here by what it is,
            // and what shows is which way goes and where Return is dropped.
            const ways = {
                drawerKeys: mode => [["h", mode]],
                visualKeys: () => root.foot,
                rowKeys: () => root.foot
            };
            const unlinked = root.served(root.unlinked);
            Expect.same("an unlinked stop's row keys drop only Return",
                FootReturn.keysFor(unlinked, "", false, ways), root.foot.slice(1));
            Expect.same("a linked stop's row keys keep Return",
                FootReturn.keysFor(root.served(root.linked), "", false, ways), root.foot);
            Expect.same("visual names Return for the selection, whatever the row says",
                FootReturn.keysFor(unlinked, "", true, ways), root.foot);
            Expect.same("a paged drawer says its own keys",
                FootReturn.keysFor(unlinked, "drawer", false, ways), [["h", "drawer"]]);
            Expect.same("a row whose thing has gone says no key",
                FootReturn.keysFor({ gone: true, returnsNothing: true }, "", false, ways), []);
        }],
        ["each of the five alerts' foot names Return", () => {
            // An alert has its link, so Return on it opens where it was said.
            for (const what of root.alerts) {
                const row = root.served(`on:waiting:pineapple:${what}:C3:${what}`);
                Expect.expect(`the ${what} alert says its Return does something`,
                    row.returnsNothing === false, String(row.returnsNothing));
                Expect.same(`the ${what} alert's foot keeps Return`,
                    FootReturn.keysOf(row, root.foot), root.foot);
            }
        }],
        ["every row is cleared by d where For You shows it", () => {
            // The act d takes on each row, as the launcher finds it
            // (Launcher.qml's ended), and whether it asks first.
            const cleared = [root.linked, root.unlinked, root.pauseAll]
                .map(key => [key, "verb:pineapple:resume", true])
                .concat(root.alerts.map(what =>
                    [`on:waiting:pineapple:${what}:C3:${what}`, "verb:pineapple:dismiss", false]));
            Expect.same("every row served is one d is asked of", cleared.length,
                root.rowsServed);
            for (const [key, act, asks] of cleared) {
                const row = root.served(key);
                const ending = Operators.endingOf(row, row.verbs());
                Expect.same(`d on ${key} does its clearing act`, ending?.key ?? null, act);
                Expect.same(`d on ${key} asks first only where it costs`,
                    Operators.asks([ending], Options.commands ?? {}), asks);
            }
        }],
        ["a press refused says why by its code, under the act's own name", () => {
            // What the launcher is told of a refusal handed over with
            // `code`, its message a path that must never be said.
            const told = (verb, code) => {
                theLauncher.told = [];
                safeWord.refused({ key: `verb:pineapple:${verb}` },
                    { code, message: "/state/stops/s1.json: Is a directory" });
                return theLauncher.told.map(line => line.slice(0, 2));
            };
            const unread = "the stop's record couldn't be read, so that stop may still "
                + "stand as it was";
            Expect.same("a Resume refused as unread says the stop may still stand",
                told("resume", "unread"), [["Safe Word", `Resume didn't take: ${unread}`]]);
            // Widen is shown as Stop Everything, which nothing here did.
            Expect.same("a widening refused as unread says the same of that stop",
                told("widen", "unread"),
                [["Safe Word", `Stop Everything didn't take: ${unread}`]]);
            Expect.same("a Resume refused as gone says it moved on",
                told("resume", "gone"),
                [["Safe Word", "Resume didn't take: it had already moved on"]]);
            Expect.same("a code with no words of its own is said as a failure",
                told("resume", "no-such-code"),
                [["Safe Word", "Resume didn't take: its record couldn't be written"]]);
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
