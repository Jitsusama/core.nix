pragma ComponentBehavior: Bound
// Drives the launcher's Receptors (modules/quickshell/launcher/Receptors.qml)
// through Quickshell itself, over a stand-in for a realm's mycelium node
// serving its receptors (kind `receptor`, changes saying only what
// differs), with the launcher stood in (tests/lib/PlaceCase.qml).
// Receptors lists the one failing first in the alert's colour, then the
// one off in the muted one, a row like the rest that steps into its
// figures, then those reading and quiet, and counts them so; each is
// listed under the realm whose socket said it, whatever its record names;
// a row's drawer waits to be asked for and a step in reads its figures
// from it; a row is found by its name or by how it stands; a receptor
// reading again in the same minute makes no row; one whose count moves
// has its row alone made again; one that starts failing joins those
// listed first; with the node gone every row is held as it last stood and
// says the node isn't answering, until it answers again; and a realm
// whose node was never there says so rather than that it holds none, at
// home's right by the rule home's row is said with (launcher/PlaceRow.js)
// and inside in place of its sentence for holding none, and beside what
// another realm lists, by its name. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher
import "launcher/PlaceRow.js" as PlaceRow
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
    // Mail's record names no realm and GitHub's names another's: each is
    // the realm's whose socket said it.
    readonly property var served: [
        receptor("slack", "reading", { counts: { hour: 11, today: 47, addressed: 9 } }),
        receptor("mail", "quiet", { realm: undefined }),
        receptor("github", "failing", { realm: "personal" }),
        receptor("calendar", "off", {})
    ]

    // The shell's watch, so the node can tell it more.
    property var watch: null
    // Whether the node is there at all: its socket goes with it.
    property bool serving: true

    SocketServer {
        active: root.serving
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

    // A realm whose node was never there.
    Launcher.Receptors {
        id: unserved

        launcher: root.launcher
        settings: ({ name: "receptors", realms: ["absent"] })
    }

    // A second realm's node, serving one receptor and telling no more.
    SocketServer {
        active: true
        path: `${root.runtime}/mycelium/beside.sock`
        handler: Socket {
            id: besideAsked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const answer = Object.assign({ id: ask.id }, ask.ask === "hello"
                        ? { version: 1, domain: "mycelium", state: "running" }
                        : ask.ask === "watch" && ask.kind === "receptor"
                            ? { records: [root.receptor("slack", "reading", {})] }
                            : { ok: true });
                    besideAsked.write(`${JSON.stringify(answer)}\n`);
                    besideAsked.flush();
                }
            }
        }
    }

    // Two realms, one's node serving a receptor and the other's never there.
    Launcher.Receptors {
        id: beside

        launcher: root.launcher
        settings: ({ name: "receptors", realms: ["beside", "absent"] })
    }

    // A third realm's node, answering with nothing that names its source, so
    // no receptor at all.
    SocketServer {
        active: true
        path: `${root.runtime}/mycelium/quiet.sock`
        handler: Socket {
            id: quietAsked

            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    const answer = Object.assign({ id: ask.id }, ask.ask === "hello"
                        ? { version: 1, domain: "mycelium", state: "running" }
                        : ask.ask === "watch" && ask.kind === "receptor"
                            ? { records: [{ key: "receptor:", kind: "receptor" }] }
                            : { ok: true });
                    quietAsked.write(`${JSON.stringify(answer)}\n`);
                    quietAsked.flush();
                }
            }
        }
    }

    // One realm, its node answering and listing none.
    Launcher.Receptors {
        id: listless

        launcher: root.launcher
        settings: ({ name: "receptors", realms: ["quiet"] })
    }

    // Two realms, one's node answering with none listed and the other's never
    // there.
    Launcher.Receptors {
        id: partly

        launcher: root.launcher
        settings: ({ name: "receptors", realms: ["quiet", "absent"] })
    }

    // How often the unserved place said it changed, as home's row is said
    // again by.
    property int unservedChanged: 0
    Connections {
        target: unserved
        function onChanged() {
            root.unservedChanged += 1;
        }
    }

    // What home's row says of a place at its right, by the rule
    // Launcher.qml's `whole` says it with: what the place says itself, else
    // its word for holding none while it holds nothing, else its count.
    function atHome(place) {
        return PlaceRow.side(place.homeSays(), place.counted(),
            place.all.length === 0 ? place.collection.none ?? "" : "");
    }

    Until {
        id: waits

        saw: () => `${theReceptors.all.length} rows of ${theReceptors.records.length} records,`
            + ` the watch ${root.watch === null ? "unasked" : "asked"}; unheard`
            + ` ${JSON.stringify([unserved, beside, listless, partly].map(one => one.unheard))}`
            + ` of ${[beside, listless, partly].map(one => one.records.length)} records`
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
        same("the one failing wears the alert's colour and the one off the muted one, a row"
            + " like the rest and never one gone",
            theReceptors.all.map(row => [row.hue, row.gone === true]),
            [["alert", false], ["muted", false], ["machine", false], ["machine", false]]);
        const off = named("Calendar");
        same("the one off steps into its figures as the rest do",
            [off.verb, off.verbs().map(row => row.name)], ["more", ["State", "Last Read",
                "Reads", "This Hour", "Today", "For You", "Machine"]]);
        same("each is listed under the realm whose socket said it, whatever its record names",
            theReceptors.all.map(row => row.key), ["receptors:work/github@anchor",
                "receptors:work/calendar@anchor", "receptors:work/slack@anchor",
                "receptors:work/mail@anchor"]);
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
        // The words a search looks through are made ready while the launcher's shut,
        // so a row made again for a figure that moved is found by the same ones, kept:
        // found by its counts and its minute, they were made ready on his first key.
        expect("a row made again as its figures move is found by the words it was",
            slack.also === root.before[2].also && slack.also !== undefined,
            JSON.stringify([slack.note, slack.side]));
        same("a row isn't found by what it took in, nor by when it read",
            ["48", "today", "hour"].map(typed => theReceptors.search(typed).rows.length),
            [0, 0, 0]);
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
        // The node goes, its socket with it.
        root.serving = false;
        root.watch.socket.connected = false;
        waits.until("the node gone", () => theReceptors.all.length === 4
            && theReceptors.all.every(row => row.hue === "muted")
            && beside.records.length === 1 && beside.unheard !== "" && unserved.unheard !== ""
            && listless.records.length === 1 && partly.records.length === 1
            && partly.unheard !== "", () => root.nodeGone());
    }

    // With the node gone its rows are held as they last stood, each saying
    // the node isn't answering and when it last read, in the muted colour
    // and ahead of any other; then the node comes back.
    function nodeGone() {
        same("with the node gone every row is held, by name", names(),
            ["Calendar", "GitHub", "Mail", "Slack"]);
        expect("each says the node isn't answering, and when it last read as its last",
            theReceptors.all.every(row => row.side.startsWith(
                "not answering \u00b7 last read ")),
            JSON.stringify(theReceptors.all.map(row => row.side)));
        same("the count says so of each", theReceptors.counted(), "4 not answering");
        same("and they're found by it",
            theReceptors.search("not answering").rows.length, 4);
        same("a realm whose node was never there says so, not that it holds none",
            [unserved.all.length, unserved.counted()], [0, "not answering"]);
        same("home's row says so at its right, where one whose node answers with none says none",
            [atHome(unserved), atHome(listless), listless.homeSays(), listless.all.length],
            ["not answering", "none", null, 0]);
        same("and is said again once, as the node is found gone", root.unservedChanged, 1);
        same("stepped into, it says so in place of that no receptor is listed",
            [unserved.collection.empty, theReceptors.collection.empty, listless.collection.empty],
            ["Not answering.", "No receptor is listed.", "No receptor is listed."]);
        same("a node never there beside a realm that lists one is said after its count, by"
            + " its realm", [beside.counted(), atHome(beside), beside.homeSays()],
            ["1 reading, absent not answering", "1 reading, absent not answering", null]);
        same("a node gone with its rows held says it on them, never beside the count too",
            [theReceptors.unheard, theReceptors.homeSays()], ["", null]);
        root.someUnheard();
        root.watch = null;
        root.serving = true;
        waits.until("the node answering again", () => root.watch !== null
            && theReceptors.counted() === "1 failing, 1 off, 1 reading, 1 quiet",
            () => root.answersAgain());
    }

    // Beside a realm whose node answers, one never there is still said: at
    // home's right though the other holds a record that names no source, which
    // makes no row; inside, as the sentence for none listed by those answering;
    // and in the head while the place is entered, whatever the other lists and
    // though it was walked to through Machine: pressing where no realm is
    // heard, and in part, a find's count ahead of it, beside one that is.
    function someUnheard() {
        same("a node never there beside one answering with none is said at home's right",
            [partly.all.length, partly.homeSays(), atHome(partly)],
            [0, "absent not answering", "absent not answering"]);
        same("stepped into, it says none is listed by the nodes answering",
            [partly.collection.empty, partly.emptyState, beside.emptyState, unserved.emptyState,
                listless.emptyState],
            ["No receptor is listed by the nodes answering.", "partial", "partial", "silent", ""]);
        const head = place => {
            const from = PlaceRow.entered([{ row: { category: "computer" } },
                { row: { from: place } }]);
            return [from.pressing, from.inPart];
        };
        same("the head says the realms no row speaks for while the place is entered",
            [head(partly), head(beside), head(unserved), head(listless), head(theReceptors)],
            [["", "absent not answering"], ["", "absent not answering"], ["not answering", ""],
                ["", ""], ["", ""]]);
    }

    // Answering again, the node's own words are said again, as it serves
    // them anew.
    function answersAgain() {
        same("once the node answers again its rows say its own words",
            theReceptors.all.map(row => [row.name, row.hue]), [["GitHub", "alert"],
                ["Calendar", "muted"], ["Slack", "machine"], ["Mail", "machine"]]);
        Qt.exit(0);
    }
}
