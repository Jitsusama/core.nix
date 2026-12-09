pragma ComponentBehavior: Bound
// Drives the launcher's Receptors (modules/quickshell/launcher/Receptors.qml)
// through Quickshell itself, over a stand-in for a realm's mycelium node
// serving its receptors (kind `receptor`, changes saying only what
// differs), with the launcher stood in (tests/lib/PlaceCase.qml).
// Receptors lists the one failing first in the alert's colour, then the
// one off, dimmed, then those reading and quiet, and counts them so; a
// row's drawer waits to be asked for and a step in reads its figures from
// it; a row is found by its name or by how it stands; a receptor reading
// again in the same minute makes no row; one whose count moves has its
// row alone made again; and one that starts failing joins those listed
// first. It exits 0 once every case holds, and otherwise 1, saying which
// didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "Watch.js" as Watch

PlaceCase {
    id: root

    // Two moments of the minute the case began in, so the two readings a
    // row says alike never straddle a minute, however long the case takes.
    function fiveSecondsIn() {
        const moment = new Date();
        moment.setSeconds(5, 0);
        return moment.toISOString();
    }
    readonly property string readFirst: fiveSecondsIn()
    readonly property string readNext: new Date(Date.parse(readFirst) + 40000).toISOString()

    // A receptor as the node serves it, by its source.
    function receptor(source, state, fields) {
        return Object.assign({ key: `receptor:${source}`, kind: "receptor", source: source,
            realm: "work", machine: "anchor", state: state, every: 120,
            read_at: root.readFirst, counts: { hour: 1, today: 4, addressed: 2 } }, fields);
    }
    readonly property var served: [
        receptor("slack", "reading", { counts: { hour: 11, today: 47, addressed: 9 } }),
        receptor("mail", "quiet", {}),
        receptor("github", "failing", {}),
        receptor("calendar", "off", {})
    ]

    // The shell's watch, so the node can tell it more.
    property var watch: null

    SocketServer {
        active: true
        path: `${root.runtime}/mycelium/work.sock`
        handler: Socket {
            id: asked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const answer = { id: ask.id };
                    if (ask.ask === "hello") {
                        Object.assign(answer, { version: 1, domain: "mycelium",
                            state: "running" });
                    } else if (ask.ask === "watch" && ask.kind === "receptor") {
                        root.watch = { socket: asked, id: ask.id };
                        answer.records = root.served;
                    } else {
                        answer.ok = true;
                    }
                    asked.write(`${JSON.stringify(answer)}\n`);
                    asked.flush();
                }
            }
        }
    }

    Launcher.Receptors {
        id: theReceptors

        launcher: root.launcher
        settings: ({ name: "receptors", realms: ["work"] })
    }

    Until {
        id: waits

        saw: () => `${theReceptors.all.length} rows of ${theReceptors.records.length} records,`
            + ` the watch ${root.watch === null ? "unasked" : "asked"}`
    }

    property var before: []
    property int counted: 0

    function named(name) {
        return theReceptors.all.find(row => row.name === name);
    }
    function made() {
        return theReceptors.tally.rows - root.counted;
    }
    function names() {
        return theReceptors.all.map(row => row.name);
    }
    // The rows as they stand now, to tell which a change makes again.
    function marked() {
        root.before = theReceptors.all.slice();
        root.counted = theReceptors.tally.rows;
    }
    function keptBut(changed) {
        return root.before.filter(row => row.name !== changed)
            .every(row => named(row.name) === row);
    }
    function tell(source, fields) {
        Watch.tell(root.watch, { changed: [Object.assign({ key: `receptor:${source}`,
                    kind: "receptor" }, fields)] });
    }

    Component.onCompleted: waits.until("every receptor's row",
        () => root.watch !== null && theReceptors.all.length === 4, () => root.first())

    // Every receptor: the one failing first, then the one off, then the
    // one reading and the one quiet.
    function first() {
        same("the one failing first, then off, reading and quiet", names(),
            ["GitHub", "Calendar", "Slack", "Mail"]);
        same("the one failing wears the alert's colour and the one off dims",
            theReceptors.all.map(row => [row.hue, row.gone === true]),
            [["alert", false], ["machine", true], ["machine", false], ["machine", false]]);
        // The drawer goes by kind, so a row with a drawer and no word that
        // it's a thing never shows it (main's walk of every row, 9 Dec).
        same("each row says it's a thing, so the drawer it holds is shown",
            theReceptors.all.map(row => row.thing === true && typeof row.drawer === "function"),
            [true, true, true, true]);
        const slack = named("Slack");
        expect("a row says what it took in and how it stands",
            slack.note === "11 this hour \u00b7 47 today \u00b7 9 for you"
            && slack.side.startsWith("reading \u00b7 as of "),
            JSON.stringify([slack.note, slack.side]));
        same("the count says how many stand each way", theReceptors.counted(),
            "1 failing, 1 off, 1 reading, 1 quiet");
        same("a row is found by its name, or by how it stands",
            ["sla", "failing", "zzz"].map(typed => theReceptors.search(typed).rows
                .map(row => row.name)), [["Slack"], ["GitHub"], []]);
        // Its drawer waits to be asked for, the same one asked again, and
        // stepping in reads its figures from it, each copying its value.
        const drawn = slack.drawer();
        expect("a drawer is worked out as it's asked for, once",
            typeof slack.drawer === "function" && drawn.title === "Slack"
            && slack.drawer() === drawn, JSON.stringify(drawn));
        same("a step in holds its figures, each copying what it says",
            slack.verbs().map(row => [row.name, row.copies()]),
            drawn.facts.map(fact => [fact.label, fact.value]));
        // Slack reads again, forty seconds on in the same minute, which
        // nothing its row or drawer says tells of.
        marked();
        tell("slack", { read_at: root.readNext });
        waits.until("Slack read again", () => theReceptors.records.some(record =>
            record.source === "slack" && record.read_at === root.readNext), () => root.readAgain());
    }

    // Read again in the minute its row names, Slack's row stands; then the
    // node tells its counts anew.
    function readAgain() {
        expect("read again in the same minute, no row is made",
            named("Slack") === root.before[2] && made() === 0, `${made()} rows`);
        tell("slack", { counts: { hour: 12, today: 48, addressed: 9 } });
        waits.until("Slack's count", () => named("Slack")?.note.startsWith("12 "),
            () => root.countMoved());
    }

    // Its row alone is made again, saying them, and every other row is
    // kept as it was; then Mail starts failing.
    function countMoved() {
        const slack = named("Slack");
        expect("Slack's row alone is made again as its count moves",
            slack !== root.before[2] && keptBut("Slack") && made() === 1, `${made()} rows`);
        same("the row made again draws the receptor as it changed",
            slack.drawer().facts.find(fact => fact.label === "Today")?.value, "48");
        marked();
        tell("mail", { state: "failing" });
        waits.until("Mail failing", () => named("Mail")?.hue === "alert",
            () => root.failing());
    }

    // Mail, failing now, is listed among those that want a look first,
    // its row alone made again.
    function failing() {
        same("Mail, failing now, is listed with the one failing", names(),
            ["GitHub", "Mail", "Calendar", "Slack"]);
        expect("Mail's row alone is made again as it starts failing",
            keptBut("Mail") && made() === 1, `${made()} rows`);
        same("the count follows", theReceptors.counted(), "2 failing, 1 off, 1 reading");
        Qt.exit(0);
    }
}
