pragma ComponentBehavior: Bound
// Drives the doors into Agents from the launcher's other places
// (modules/quickshell/launcher/Doors.qml) through Quickshell itself, over
// a stand-in for the agents daemon serving the seam's own rows
// (modules/agents/contract/places.json) and one for the programs daemon
// serving two repositories, with the launcher and Agents stood in and
// Code itself. Nothing is watched until a host is held; in Machine only
// Machines is watched, and Cells says this machine's row and opens its
// page; in Code Networks and its fold of repositories at rest are, and a
// repository's Cells says its network's line, one at rest how many cells
// and when, and one no cell works in has none, each last inside its
// repository as Code lists it, joining by Agents' answer alone; Return
// through a door keeps where it was pressed, and a press that reaches no
// row of Agents stays, says so and answers that it went nowhere; a
// moving network the fold serves says its tally with no count before it;
// Its Cell is second among a row's acts and opens the cell's page; a
// launcher shut watches nothing and no door says a row it held; Machine's
// Cells, once known, stands unread wherever the launcher is, found by its
// place alone, and says its row in Machine as one row whose side is told,
// never a list made anew, handed again as Machine is stepped back into;
// with nobody
// answering it stands unread; once an answer says this machine holds
// no cell, it is gone; and inside AI Spend's Budgets each budget's cells
// are watched, a budget live cells draw on holding Cells last, which says
// their line and opens them, and one none draws on holding none; in AI
// Spend the daemon is asked once where the things its cuts' rows are of
// lead, a row of a session, a machine or a repository it names a place
// for holding Its Cell, Its Machine or Its Network after its copy, which
// opens that page, and one it names none for holding its copy alone; an
// answer that can't be told is asked again, as often as its tries and no
// more, and an opening's ask stands for that opening alone, so the next,
// typed at home, asks anew; and By Cell is last among AI
// Spend's own rows, says the line of the cells by what each spent and
// opens them, AI Spend's binding of its rows worked out again at no cell
// told; and a
// repository told of since Code's answer, stepped into, has its files
// asked ahead and its branches only once Switch Branch is selected or
// stepped into, which lists the branches served and no row of its own
// step, the one a tree has out holding Its Cell; and a look's place is
// gone to by the rows Agents gives for it, or onto a row of the
// launcher's own, where it was pressed kept, saying whether it went,
// stopped short or is nowhere here.
// Long because its cases run in order over one stand-in launcher and two
// stand-in daemons, each standing on what the one before it left held.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "launcher" as Launcher
import "launcher/Doors.js" as Doors

ShellRoot {
    id: root

    property string waiting: "nothing watched"
    // How many moments have passed in the case waited on.
    property int moments: 0

    // The seam's records, as the daemon made them.
    FileView {
        id: seam

        path: `${Quickshell.shellDir}/places.json`
        blockLoading: true
    }
    readonly property var records: JSON.parse(seam.text())
    // What the agents daemon's stand-in serves: the seam's records, until
    // a case has this machine's last cell end.
    property var served: records
    // The seam's records with this machine's row saying it is busier.
    readonly property string busier: "23% of 16 cores"
    function busied() {
        return records.map(one => one.key !== "row:machines:machine:harbour" ? one
            : Object.assign({}, one, { row: Object.assign({}, one.row,
                { side: one.row.side.slice(0, -1).concat([{ said: root.busier }]) }) }));
    }
    // The seam's records with the moving network of `kelp` served by the
    // fold of those at rest, as one Networks' fifty rows had no room for.
    readonly property string fold: "networks/rest/repository"
    function folded() {
        return records.map(one => one.key !== "row:networks:network:repo.kelp" ? one
            : Object.assign({}, one, { key: `row:${root.fold}:network:repo.kelp`,
                row: Object.assign({}, one.row, { key: `row:${root.fold}:network:repo.kelp`,
                    place: root.fold }) }));
    }
    // The seam's records with this machine's row holding no cell.
    function idled() {
        return records.map(one => one.key !== "row:machines:machine:harbour" ? one
            : Object.assign({}, one, { row: Object.assign({}, one.row,
                { held: Object.assign({}, one.row.held, { cells: 0 }) }) }));
    }

    // What the shell watches now, each as its kinds and place.
    property var watches: []
    function watching() {
        return watches.slice().sort();
    }

    // A stand-in for a daemon, speaking the daemon interface: hello, and a
    // watch of one place answered whole with its `records` of it. The
    // agents daemon's watches are told, since the doors' are what's held
    // to its hosts; Code's own of the programs daemon aren't.
    component Stood: SocketServer {
        id: stood

        required property string domain
        required property var records
        property bool told: false
        property bool answering: true
        // The records it serves only to a watch of their parent's key ahead, as the
        // programs daemon lists a checkout's branches; the keys last asked ahead; and
        // the line and id of the watch of its place, to tell a change on.
        property var inside: []
        property var ahead: []
        property var line: null
        property var watch: null

        // Tell the watch of its place that `records` changed, as a daemon does.
        function tell(records) {
            stood.line.write(`${JSON.stringify({ id: stood.watch, changed: records })}\n`);
            stood.line.flush();
        }

        active: stood.answering
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/${stood.domain}.sock`
        handler: Socket {
            id: line

            property string watched: ""

            // This line's watch is now `place`, or none: the one before it
            // leaves the shell's watches as the new one joins them.
            function watchedNow(place) {
                root.watches = root.watches.filter(one => one !== line.watched)
                    .concat(place === "" ? [] : [place]);
                line.watched = place;
            }

            parser: SplitParser {
                onRead: read => {
                    const ask = JSON.parse(read);
                    let answer = { id: ask.id, ok: true };
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: stood.domain,
                            state: "running" };
                    } else if (ask.ask === "watch" && !ask.keys) {
                        line.watchedNow(stood.told
                            ? `${ask.kind.join("+")} of ${ask.place}` : "");
                        stood.line = line;
                        stood.watch = ask.id;
                        answer = { id: ask.id, records: stood.records.filter(one => ask.kind
                                .includes(one.kind) && (one.kind === "row"
                                    ? one.row.place === ask.place
                                    : one.key === `${one.kind}:${ask.place}`)) };
                    } else if (ask.ask === "watch") {
                        stood.ahead = ask.keys;
                        if (stood.inside.length > 0)
                            answer = { id: ask.id, records: stood.inside
                                    .filter(one => ask.keys.includes(one.row.parent)) };
                    } else if (ask.ask === "unwatch" && ask.id === "all") {
                        line.watchedNow("");
                    } else if (ask.ask === "unwatch") {
                        stood.ahead = [];
                    }
                    line.write(`${JSON.stringify(answer)}\n`);
                    line.flush();
                }
            }
        }
    }
    Stood {
        domain: "agents"
        records: root.served
        told: true
        answering: root.answering
    }
    // Whether the agents daemon's stand-in is there to answer.
    property bool answering: true
    // The programs daemon's Code, of two repositories: one whose cells
    // the seam's Networks lists, and one no cell works in. Each holds one
    // act, as a repository with no checkout holds its page alone.
    readonly property string nets: "github:joel/nets"
    // A repository cloned since Code's watch was answered, as the daemon
    // tells it: its row, and inside it Open a File by Name and Switch
    // Branch, each holding the step into its rows alone.
    readonly property string tide: "github:joel/tide"
    readonly property string tideRow: `row:code:${root.tide}`
    function tided() {
        const row = (key, kind, name, more) => ({ key: key, kind: "row", row: Object.assign({
                    key: key, place: "code", kind: kind, name: name, glyph: "branch",
                    hue: "program" }, more) });
        const steps = [{ key: "verb:more", step: "rows" }];
        return [row(root.tideRow, "repository", "tide", { thing: `repository:${root.tide}`,
                held: { key: root.tide, path: "/src/tide" }, order: 2,
                acts: [{ key: "verb:code:page", open: `https://github.com/${root.tide}` }] })]
            .concat([[":files", "Open a File by Name"], [":branches", "Switch Branch"]]
                .map(([end, name], at) => row(`${root.tideRow}${end}`, "act", name, {
                        thing: `repository:${root.tide}${end}`, parent: root.tideRow,
                        depth: 1, order: at, held: { path: "/src/tide" }, acts: steps })));
    }
    // Its branches, which the daemon lists only while Switch Branch is
    // asked ahead: the one it's on, which holds no act, and one a tree
    // has out, which holds its switch.
    function branched() {
        const inside = `${root.tideRow}:branches`;
        const held = { main: { path: "/src/tide", branch: "main" },
            fix: { path: "/src/tide", branch: "fix", tree: `${Sessions.home}/trees/fix` } };
        return Object.keys(held).map((name, at) => ({ key: `${inside}:${name}`, kind: "row",
                row: { key: `${inside}:${name}`, thing: `branch:${root.tide}:${name}`,
                    place: "code", kind: "branch", parent: inside, depth: 2, order: at,
                    name: name, glyph: "branch", hue: "program", held: held[name],
                    acts: name === "main" ? [] : [{ key: "verb:code:switch", streams: true,
                            ask: { ask: "code:switch", path: "/src/tide", branch: name } }] } }));
    }
    Stood {
        id: thePrograms

        domain: "programs"
        inside: root.branched()
        records: [root.kelp, root.nets].map((key, at) => ({
                    key: `row:code:${key}`,
                    kind: "row",
                    row: {
                        key: `row:code:${key}`,
                        thing: `repository:${key}`,
                        place: "code",
                        kind: "repository",
                        name: key.split("/")[1],
                        order: at,
                        glyph: "branch",
                        hue: "program",
                        held: { key: key, path: null },
                        acts: [{ key: "verb:code:page", open: `https://github.com/${key}` }]
                    }
                }))
    }

    // The launcher as the doors read it: open, holding the steps entered,
    // and walked to where a door leads by the ids it's given.
    QtObject {
        id: theLauncher

        property bool open: true
        property var held: []
        property var tagsBack: []
        property var walked: null
        // The steps a walk leaves held, where a case says them: all of its
        // trail, or short of it. Left as they were where none is said.
        property var lands: null
        // The collection it was last led into, and the test of the row to
        // rest on there.
        property var led: null
        // The row the cursor rests on, where a case says one.
        property var selected: null
        // Whether anything is typed, where a case says so.
        property bool typing: false
        // What the foot was last told to say.
        property var said: null
        property var sources: [theAgents, theCode, doors, theSpend]

        // No frame is drawn here, so what waits on one runs at once.
        function afterFrame(then) {
            then();
        }

        function goTo(spot) {
            walked = spot;
            if (lands !== null)
                held = lands;
        }

        function intoOn(name, wanted) {
            led = { collection: name, wanted: wanted };
        }

        function say(keys) {
            said = keys;
        }

        function steadyId(row) {
            return row.key;
        }

        function placeLeft() {
            return "where it was pressed";
        }
    }

    // Agents, stood in: the walks a door asks of it, each the rows from
    // its part of the top down to the place the door opens.
    Launcher.Provider {
        id: theAgents

        launcher: theLauncher
        settings: ({ name: "agents" })

        // Whether its top has been read, so a walk has a part to stand
        // under; none is walked to until it has.
        property bool read: true
        // The walk it gives for the place a look names, as a case sets it,
        // and each place it was asked for.
        property var placed: null
        property var placesAsked: []

        function placeWalk(said) {
            placesAsked = placesAsked.concat([said]);
            return placed;
        }

        function stepped(keys) {
            return theAgents.read ? keys.map(key => theAgents.thing({ key: key, name: key }))
                : [];
        }
        function machineWalk(name) {
            return stepped(["row:mycelium:machines", `machine:${name}`]);
        }
        function machinesWalk() {
            return stepped(["row:mycelium:machines"]);
        }
        function networkCellsWalk(name) {
            return stepped(["row:mycelium:networks", `network:${name}`,
                `row:network/${name}:cells`]);
        }
        function cellWalk(address, name) {
            return stepped(["row:mycelium:cells", `cell:${address}`, name]);
        }
        function budgetLens(name) {
            return `lens/budget/${name}`;
        }
        function budgetCellsWalk(name, label) {
            return stepped(["row:mycelium:cells", `lens:budget:${name}`, label]);
        }
        function networkWalk(name, known) {
            return stepped(["row:mycelium:networks"].concat(known ? [`network:${name}`] : []));
        }
        function costliestLens() {
            return "lens/costliest";
        }
        function costliestWalk(name) {
            return stepped(["row:mycelium:cells", "lens:costliest", name]);
        }
        // The daemon's ask of where a cut's things lead, answered a turn
        // on with what a case has it say, each ask kept as it was asked.
        function doorsAsked(asked, then) {
            root.leadsAsked = root.leadsAsked.concat([asked]);
            const answer = root.leads;
            Qt.callLater(() => then(answer));
        }
    }
    // What the daemon's stand-in answers of where a cut's things lead,
    // and each ask it was asked. The seam's realm holds the session of
    // the cell TIDE01, the machine heron and the network of kelp; it
    // holds nothing of a session long gone.
    readonly property var led: ({ doors: {
                sessions: [{ session: "s-tide01", address: "TIDE01", place: "cell/TIDE01" }],
                machines: [{ machine: "heron", place: "machine/heron" }],
                repositories: [{ repository: "github.com/joel/kelp", network: "repo.kelp",
                        place: "network/repo.kelp" }] } })
    readonly property var unread: ({ doors: null, error: { code: "unread" } })
    property var leads: led
    property var leadsAsked: []

    // AI Spend, stood in by the rows it serves of the seam's two budgets:
    // Budgets, and behind it the whole, the budget the seam's two live
    // cells draw on, with a window behind it, and the one none draws on.
    // And a row of each cut: of a session Agents holds a cell of and of
    // one it holds none of, of a machine and of a repository. And its
    // Machines, rent's row, which says Agents' Machines in what it holds,
    // beside a row that says a place the shell has no walk to.
    property var spent: ({
            "row:spend:budgets": {},
            "row:spend:budgets/all": { parent: "row:spend:budgets" },
            "row:spend:budget:proxy": { parent: "row:spend:budgets" },
            "row:spend:budget:proxy:month": { parent: "row:spend:budget:proxy" },
            "row:spend:budget:plan": { parent: "row:spend:budgets" },
            "row:spend:today/session/0": { held: { session: "s-tide01" } },
            "row:spend:today/session/1": { held: { session: "s-gone" } },
            "row:spend:today/machine/0": { held: { machine: "heron" } },
            "row:spend:today/repo/0": { held: { repository: "github.com/joel/kelp" } },
            "row:spend:rent": { held: { marked: true, place: "agents:machines" } },
            "row:spend:all-told": { held: { marked: true, place: "agents:nowhere" } }
        })
    QtObject {
        id: theSpend

        readonly property var settings: ({ name: "spend" })
        // Whether its rows are wanted, as they are once he's in it.
        property bool wanted: false
        readonly property QtObject served: QtObject {
            readonly property var keys: Object.keys(root.spent)
            readonly property int placings: 0

            function served(key) {
                return root.spent[key] ?? null;
            }
        }
    }
    // A row of AI Spend as it's made, holding its copy alone and named
    // as its budget is labelled, and as the doors hand it back.
    function budgetRow(key) {
        const own = () => [{ key: "copy" }];
        return doors.budgetDoored({ name: `The ${key.split(":").pop()}`, actsOnly: true,
            verbs: own, targets: own }, root.spent[key], key);
    }
    // A row of a cut as it's made, holding its copy alone, which its
    // Return makes, and as the doors hand it back.
    function cutRow(key) {
        const own = () => [{ key: "copy", verb: "copy" }];
        return doors.cutDoored({ name: key.split(":").pop(), verb: "copy", actsOnly: true,
            verbs: own, targets: own }, root.spent[key]);
    }
    // The row of the session Agents holds a cell of, as made before the
    // daemon was asked, and whether it holds its acts alone, bound as the
    // launcher binds it of the row he rests on.
    property var sessionRow: null
    readonly property bool sessionAlone: root.sessionRow?.actsOnly ?? true
    // How often AI Spend was told one of its own doors may have moved.
    property int spendMoved: 0
    // AI Spend's own rows with By Cell after them, bound as AI Spend
    // binds the rows it lists, how often that was worked out again, and
    // how often it had been as he went into AI Spend.
    readonly property var spendListed: doors.withCostDoor([{ key: "own" }])
    property int spendListings: 0
    property int spendListingsThen: 0
    onSpendListedChanged: root.spendListings += 1
    // What the seam's head says of the cells by what each spent.
    readonly property string costSays: "2 need you \u00b7 1 stuck \u00b7 3 of 12 moving"
    // The two budgets' rows as made before he was inside Budgets.
    property var proxyRow: null
    property var planRow: null
    // Whether the first holds its acts alone, bound as the launcher binds
    // it of the row he rests on.
    readonly property bool proxyAlone: root.proxyRow?.actsOnly ?? true
    // What the seam's head says of the cells that draw on `proxy`.
    readonly property string proxySays: "1 needs you \u00b7 1 of 2 moving"
    // How often AI Spend was told a budget's door may have moved.
    property int budgetsMoved: 0

    // Code itself, whose row at home is what says he's in it, and whose
    // repositories each ask the doors for their own.
    Launcher.Code {
        id: theCode

        launcher: theLauncher
        settings: ({ name: "code" })
    }
    // What Code lists inside the repository keyed `key`: its rows, and
    // each by its key.
    function listed(key) {
        const row = theCode.everything().find(one => one.servedKey === `row:code:${key}`);
        return row?.verbs() ?? [];
    }
    function inside(key) {
        return root.keys(root.listed(key));
    }

    Launcher.Doors {
        id: doors

        launcher: theLauncher
        settings: ({ name: "doors" })
        // A tenth of the second a kept door stands for, so no case waits
        // the shipped one out.
        leaving: 100
        // And a twentieth of the second an ask is asked again after.
        cutAgain: 50
        onRepositoriesMoved: root.moved += 1
        onBudgetMoved: root.budgetsMoved += 1
        onSpendMoved: root.spendMoved += 1
        onThingsChanged: root.listsMade += 1
        // What each row handed over said, read as it's handed: whole
        // enough to run. Qt hands a signal's object over as a copy whoever
        // makes it, so whether it is the list's own can't be told here.
        onSided: row => {
            root.sided = root.sided.concat([[row.key, row.side, typeof row.run,
                row.returns?.side, row.lands, row.placedOnly]]);
        }
    }
    // How often the doors' own list of things was made anew, which the
    // launcher joins all its choices for, and each row they handed it to
    // draw in place of one held, which joins nothing.
    property int listsMade: 0
    property var sided: []
    // Machine's door as it first stood, and how often the list had been
    // made by then.
    property var firstDoor: null
    property int listsThen: 0
    // How many rows had been handed over as Machine was stepped back into.
    property int sidedThen: 0
    // How often Code had told its rows changed as the repository he's in
    // was first listed, with no door.
    property int relistedThen: 0
    // How often Code was told a repository's door may have moved, and how
    // often Code told the launcher its rows changed.
    property int moved: 0
    property int relisted: 0
    Connections {
        target: theCode

        function onChanged() {
            root.relisted += 1;
        }
    }
    // A repository no answer has ever named.
    readonly property string gone: "github:joel/gone"
    // One whose network is found in neither place later than `gone`'s.
    readonly property string late: "github:joel/late"

    // This machine's row in Machines, as its side says it.
    readonly property string harbour: "1 needs you \u00b7 5 cells \u00b7 19% of 16 cores"
    readonly property string kelp: "github:joel/kelp"
    readonly property string charts: "github:joel/charts"

    // Nothing here waits forever: a case that never comes fails, by name.
    Timer {
        running: true
        interval: 30000
        onTriggered: Expect.fail(`never came: ${root.waiting}, watching ${root.watching()}`)
    }

    // Each case waits for what it needs to have been heard, asked again
    // each moment until it has.
    Timer {
        running: true
        repeat: true
        interval: 20
        onTriggered: {
            try {
                root.moments += 1;
                root.next();
            } catch (error) {
                root.waiting = "a failure";
                Expect.fail(error.message);
            }
        }
    }
    function next() {
        if (waiting === "nothing watched")
            unheld();
        else if (waiting === "Machine's door")
            machine();
        else if (waiting === "Code's doors")
            code();
        else if (waiting === "the shut launcher")
            shut();
        else if (waiting === "the doors again")
            again();
        else if (waiting === "a moving network in the fold")
            inFold();
        else if (waiting === "Machine's door read again")
            machineAgain();
        else if (waiting === "a door left behind")
            leftBehind();
        else if (waiting === "a firing that lets nothing go")
            keptOn();
        else if (waiting === "a later door left behind")
            leftLater();
        else if (waiting === "a stamp dropped out of Code")
            leftCode();
        else if (waiting === "Machine's door with nobody answering")
            machineUnanswered();
        else if (waiting === "Machine's door gone")
            machineIdle();
        else if (waiting === "the budgets' doors")
            budgets();
        else if (waiting === "Budgets left")
            budgetsLeft();
        else if (waiting === "the cuts' acts")
            cuts();
        else if (waiting === "an ask unanswered")
            cutsUnanswered();
        else if (waiting === "an ask asked again")
            cutsAgain();
        else if (waiting === "AI Spend left")
            spendLeft();
        else if (waiting === "a report typed at home")
            typedAtHome();
        else if (waiting === "a repository cloned since")
            cloned();
        else if (waiting === "its files alone")
            filesAlone();
        else if (waiting === "its branches passed")
            branchesPassed();
        else if (waiting === "its branches")
            branches();
        else if (waiting === "its branches let go")
            branchesLetGo();
    }
    function wait(what) {
        waiting = what;
        moments = 0;
    }

    function keys(rows) {
        return rows.map(row => row.key);
    }
    function said(items) {
        return items.map(item => item.said);
    }

    // What the doors read of served rows, with no daemon: which row a
    // host's leads to, and where the door stands among the host's own.
    function read() {
        const rows = [{ held: { name: "repo.kelp", shape: "repository", repository: kelp } },
            { held: { name: "ties.reef02", shape: "ties", repository: charts } },
            { held: { name: "", shape: "repository", repository: nets } },
            { held: { name: "heron", cells: 3 } },
            { held: { name: "harbour", here: true, cells: 5 } }];
        const idle = [{ held: { name: "harbour", here: true, cells: 0 } },
            { held: { name: "harbour", here: true } }];
        Expect.same("a repository's network is the row that says its key",
            Doors.networkOf(rows, kelp)?.held.name, "repo.kelp");
        Expect.same("only a repository's network is one, and none unnamed, unkeyed or unsaid",
            [Doors.networkOf(rows, charts), Doors.networkOf(rows, nets),
                Doors.networkOf(rows, ""), Doors.networkOf(rows, "github:joel/reef")],
            [null, null, null, null]);
        Expect.same("this machine is the row the node says is here, where it holds a cell",
            [Doors.hereOf(rows)?.held.name, Doors.hereOf(rows.slice(0, 4)), Doors.hereOf(idle),
                Doors.hereOf(idle.slice(1))], ["harbour", null, null, null]);
        Expect.same("a door comes after its host's rows, which stand as they are with none",
            [Doors.withDoor(["pull", "files"], "cells"), Doors.withDoor(["pull"], null)],
            [["pull", "files", "cells"], ["pull"]]);
        Expect.same("Its Cell is second among a row's acts, and first where it had none",
            [Doors.withAct(["go", "talk"], "cell"), Doors.withAct([], "cell"),
                Doors.withAct(["go"], null)], [["go", "cell", "talk"], ["cell"], ["go"]]);
        const fix = { address: "FIX01", here: true, presence: { cwd: "/home/joel/trees/fix/" } };
        const far = { address: "FAR01", here: false, presence: { cwd: "/home/joel/trees/fix" } };
        const reef = { address: "REEF01", presence: { cwd: "/srv/reef" } };
        const homed = { address: "HOME01", presence: { cwd: "/home/joel" } };
        Expect.same("the cell at work in a tree is the one session here whose folder it is, "
            + "as git names it, whatever slashes end either; none where none or two are "
            + "there, where the one there is on another machine, in a folder under the tree "
            + "or over it, as one begun in home is, or of no tree or one named from home",
            [Doors.inTree([reef, far, fix, homed], "/home/joel/trees/fix")?.address,
                Doors.inTree([reef, fix], "/srv/reef//")?.address,
                Doors.inTree([reef, far], "/home/joel/trees/fix"),
                Doors.inTree([fix, fix], "/home/joel/trees/fix"),
                Doors.inTree([fix], "/home/joel/trees"),
                Doors.inTree([homed], "/home/joel/trees/fix"),
                Doors.inTree([{ address: "NONE01", presence: {} }], ""),
                Doors.inTree([fix], "~/trees/fix")],
            ["FIX01", "REEF01", null, null, null, null, null, null]);
        const stands = keyed => keyed.map(key => ({ key: key }));
        const trail = ["collection:agents", "row:mycelium:cells"];
        const all = () => true;
        Expect.same("a walk goes on from the steps of its trail he stands on, counted from "
            + "home: both in the part or under it, Agents alone from another part, and none "
            + "from elsewhere, from home or from a step that only shares the part",
            [stands(trail), stands(trail.concat(["cell:TIDE01"])),
                stands([trail[0], "row:mycelium:networks", "network:repo.kelp"]),
                stands([trail[0]]), stands(["collection:machine", trail[1]]), []]
                .map(held => Doors.along(held, trail, all))
                .concat([Doors.along(stands(trail), [], all)]), [2, 2, 1, 1, 0, 0, 0]);
        const deep = trail.concat(["cell:TIDE01"]);
        const asked = [];
        const offers = (step, id) => asked.push([step.key, id]) > 0 && step.key !== trail[1];
        Expect.same("a step kept must offer the trail's next as it stands, or the walk goes on "
            + "from the one above it; the trail's last kept is asked of nothing, and nor is "
            + "home", [Doors.along(stands(trail), deep, offers), Doors.along(stands(deep), deep,
                offers), Doors.along(stands(trail), deep, () => false), asked],
            [1, 3, 0, [[trail[1], deep[2]], [trail[0], trail[1]]]]);
        const chord = { key: "application:firefox", rows: [],
            row: { key: "", from: { settings: { name: "agents" } } } };
        Expect.same("a place opened straight into, as Agents is by its chord, holds its "
            + "collection with no key, keyed by what was selected where it opened, and "
            + "stands on its collection all the same; a step with neither stands on nothing",
            [Doors.along([chord, { key: "row:mycelium:landed" }], trail, all),
                Doors.stoodOn(chord), Doors.stoodOn({ row: { key: "" } }),
                Doors.stoodOn(undefined)], [1, "collection:agents", "", ""]);
        const said = verb => Doors.withAct([{ verb: "open" }, { verb: "go to" }], "cell", verb)
            .map(one => one.verb ?? one);
        Expect.same("and first where the launcher leads the step with what Return does",
            [said("open"), said("go to"), said("mark")], [["open", "cell", "go to"],
                ["cell", "open", "go to"], ["cell", "open", "go to"]]);
        Expect.same("a network rests where its row says no tally of its cells, whichever "
            + "place served it", [Doors.rests({ side: [{ as: "came", at: 5 }] }),
                Doors.rests({ side: [] }), Doors.rests({}),
                Doors.rests({ side: [{ said: "3 of 7 moving" }] })], [true, true, true, false]);
    }

    // Open at home, no host held: nothing is watched and no door is drawn.
    // Read once Code's own watch of the programs daemon has answered, so
    // a watch wrongly begun at home has had a socket's round trip to be
    // told in, however loaded the machine.
    function unheld() {
        if (theCode.everything().length < 2)
            return;
        read();
        Expect.same("nothing is watched until a host is held", watching(), []);
        Expect.same("and no door is drawn", [doors.things.length, doors.repositoryDoor(kelp)],
            [0, null]);
        theLauncher.held = [{ row: { key: "category:computer", category: { id: "computer" } } }];
        wait("Machine's door");
    }

    // In Machine: Machines alone is watched, and Cells says this machine's
    // row as Machines does and opens its page.
    function machine() {
        if (doors.things.length < 1)
            return;
        Expect.same("in Machine, Machines alone is watched", watching(), ["row of machines"]);
        const door = doors.things[0];
        Expect.same("Cells is found by the key Machine holds it by, named for what it opens",
            [door.key, door.name, door.verb, door.hue], ["cells:here", "Cells", "more", "program"]);
        Expect.same("it says this machine's row as Machines says it, its rate too, and what "
            + "needs him in the ink Machines says it in",
            [door.side, door.sideItems.map(item => item.hue ?? "")],
            [root.harbour, ["alert", "", ""]]);
        Expect.same("it is a door that changes nothing, followed as one, among Machine's rows "
            + "with no gap", [door.lands, door.stays, door.changes, door.gap],
            [true, true, false, undefined]);
        Expect.same("what it says came as a row handed to draw, saying the same, and the "
            + "list holds the one door it held unread",
            root.sided.slice(-1).map(told => told.slice(0, 2)),
            [["cells:here", root.harbour]]);
        root.firstDoor = door;
        root.listsThen = root.listsMade;
        const went = door.run();
        Expect.same("it opens this machine's page by the name the node calls it, and says "
            + "it went, by a walk that ends in the page", [theLauncher.walked?.trail,
                theLauncher.walked?.onto?.key, theLauncher.walked?.spot, went],
            [["collection:agents", "row:mycelium:machines"], "machine:harbour", "", true]);
        Expect.same("followed by Ctrl+], the launcher keeps where it left by itself",
            theLauncher.tagsBack, []);
        door.returns.run();
        Expect.same("Return through it keeps where it was pressed, as a row of its own that "
            + "says it is the door going through",
            [door.returns.key, door.returns.through, theLauncher.tagsBack.map(one => one.here)],
            ["cells:here:door", true, ["where it was pressed"]]);
        Expect.same("no repository has a door while Code isn't held", doors.repositoryDoor(kelp),
            null);
        theLauncher.tagsBack = [];
        theLauncher.held = [{ row: { key: "collection:code", from: theCode } },
            { row: { key: `row:code:${kelp}`, servedKey: `row:code:${kelp}` } }];
        // Listed as he steps in, before Agents has answered: no door yet.
        Expect.same("stepped into before Agents answers, a repository lists its own act alone",
            inside(kelp).length, 1);
        root.relistedThen = root.relisted;
        wait("Code's doors");
    }

    // In Code: Networks and its fold of repositories at rest are watched,
    // and a repository's Cells says its network's line.
    function code() {
        const moving = doors.repositoryDoor(kelp);
        const resting = doors.repositoryDoor(charts);
        if (moving === null || resting === null || theCode.everything().length < 2
            || root.relisted === root.relistedThen)
            return;
        Expect.same("Code lists the repository he's in again by Agents' answer alone, nothing "
            + "else telling it, and the door has joined", inside(kelp).slice(-1),
            [`verb:code:cells:${kelp}`]);
        Expect.same("in Code, Networks and its repositories at rest are watched, Machines no more",
            watching(), ["row of networks", "row of networks/rest/repository"]);
        Expect.same("out of Machine its door stands unread, found by its place alone",
            doors.things.map(door => [door.side, door.placedOnly]), [["\u2026", true]]);
        Expect.expect("Code is told as a door may have moved", moved > 0, `${moved} times`);
        Expect.same("a repository's Cells is keyed by its repository and worded as its verb",
            [moving.key, moving.wordsId, moving.name, moving.lands, moving.gap],
            [`verb:code:cells:${kelp}`, "verb:code:cells", "Cells", true, true]);
        Expect.same("it says its network's row as Networks says it, each item in its ink",
            [moving.side, moving.sideItems.map(item => item.hue ?? "")],
            ["1 needs you \u00b7 1 stuck \u00b7 3 of 7 moving", ["alert", "warning", ""]]);
        Expect.same("and the door Code lists is that row, made once for what it says however "
            + "often its repository is asked for its rows",
            [listed(kelp).slice(-1)[0] === moving, listed(kelp).slice(-1)[0] === moving,
                doors.repositoryDoor(kelp) === moving], [true, true, true]);
        Expect.same("one whose cells all rest says how many, then when it was last heard",
            [resting.sideItems.length, resting.sideItems[0].said], [2, "3 cells"]);
        Expect.same("a repository no cell works in has no door", [doors.repositoryDoor(nets),
            keys(doors.withRepositoryDoor([{ key: "pull" }], nets))], [null, ["pull"]]);
        Expect.same("Code lists a repository's Cells last inside it, after its own act",
            [inside(kelp).length, inside(kelp).slice(-1)], [2, [`verb:code:cells:${kelp}`]]);
        Expect.same("and inside one no cell works in, its own act alone", inside(nets).length, 1);
        Expect.same("the door comes after the repository's own rows",
            keys(doors.withRepositoryDoor([{ key: "pull" }, { key: "files" }], kelp)),
            ["pull", "files", `verb:code:cells:${kelp}`]);
        const before = root.relisted;
        listed(kelp);
        doors.repositoriesMoved();
        Expect.same("told a network moved with its door saying the same, Code lists nothing again",
            root.relisted, before);
        doors.networkKept[gone] = "repo.gone";
        Expect.same("a door kept from an earlier answer, in neither place now, stands unread "
            + "for a moment: its network may be passing from one place to the other",
            [doors.repositoryDoor(gone)?.side, gone in doors.networkKept], ["\u2026", true]);
        // A stamp left from an earlier passing would have the next one
        // forgotten at its first asking: found again, it is dropped.
        doors.networkLeft[kelp] = 1;
        Expect.same("a network found again is stamped as left no longer",
            [doors.repositoryDoor(kelp) === moving, kelp in doors.networkLeft], [true, false]);
        Expect.same("a key every object has is no network kept",
            [doors.repositoryDoor("constructor"), doors.repositoryDoor("__proto__")],
            [null, null]);
        moving.returns.run();
        Expect.same("it opens the cells of its network, under the network's page",
            [theLauncher.walked?.trail, theLauncher.walked?.onto?.key,
                theLauncher.tagsBack.length], [["collection:agents", "row:mycelium:networks",
                "network:repo.kelp"], "row:network/repo.kelp:cells", 1]);
        cell();
        // A second door kept, stamped ahead of the clock: its while is
        // over at no firing until the case says so.
        doors.networkKept[late] = "repo.late";
        doors.networkLeft[late] = Number.MAX_SAFE_INTEGER;
        root.moved = 0;
        wait("a door left behind");
    }

    // Still in neither place a while on, the door kept is forgotten, and
    // Code is told so by the doors themselves, no answer coming to say it.
    function leftBehind() {
        if (root.moved === 0)
            return;
        Expect.same("a door kept is forgotten once its network is still in neither place a "
            + "while after, by the doors' own asking with nobody asking for that "
            + "repository again, and Code was told", [gone in doors.networkKept,
                gone in doors.networkLeft, doors.repositoryDoor(gone)], [false, false, null]);
        Expect.same("one stamped later is kept at that firing, its while not over",
            [late in doors.networkKept, late in doors.networkLeft], [true, true]);
        root.moved = 0;
        wait("a firing that lets nothing go");
    }

    // The timer goes on firing while a stamp is inside its while, and a
    // firing that lets none go tells Code nothing.
    function keptOn() {
        // Three of the timer's whiles, by this case's own moments.
        if (root.moments < 20)
            return;
        Expect.same("a firing that lets no stamp go tells Code nothing, which listed its rows "
            + "again at each", [root.moved, late in doors.networkLeft], [0, true]);
        // Its while over now, and nobody asks for it: only a timer set
        // going again at the firing before forgets it.
        doors.networkLeft[late] = 1;
        wait("a later door left behind");
    }

    // The firing that kept a later stamp set the timer going again.
    function leftLater() {
        if (root.moved === 0)
            return;
        Expect.same("a door stamped later is forgotten at a firing of its own, the timer "
            + "having been set again for it, and Code was told",
            [late in doors.networkKept, late in doors.networkLeft], [false, false]);
        // Stamped in Code, which he then leaves: nobody asks for the
        // repository out of Code, and its stamp would stand past its while.
        doors.networkKept[gone] = "repo.gone";
        doors.repositoryDoor(gone);
        root.stepsInCode = theLauncher.held;
        theLauncher.held = [];
        wait("a stamp dropped out of Code");
    }
    // The steps he held in Code, to step back into.
    property var stepsInCode: []

    // Out of Code the timer drops a stamp and keeps its door.
    function leftCode() {
        if (gone in doors.networkLeft)
            return;
        Expect.same("out of Code a stamp is dropped with nobody asking, and its door is kept: "
            + "left standing, it had the door forgotten at its first asking back in Code",
            gone in doors.networkKept, true);
        delete doors.networkKept[gone];
        theLauncher.held = root.stepsInCode;
        theLauncher.open = false;
        wait("the shut launcher");
    }

    // Its Cell: second among a row's acts, opening the cell's page, and
    // none where no address is known or Agents isn't there to open.
    function cell() {
        const act = doors.cellAct("tide01", "Tide Tables");
        Expect.same("Its Cell is keyed by its cell and does nothing to it",
            [act.key, act.wordsId, act.name, act.verb, act.hue, act.stays, act.changes],
            ["verb:agent:cell:TIDE01", "verb:agent:cell", "Its Cell", "more", "action", true,
                false]);
        const door = doors.things[0];
        Expect.same("Its Cell, a door and a door's Return each only go somewhere, so the "
            + "launcher shows nothing again for them; an act that stays and may have changed "
            + "a row doesn't", [act, door, door.returns, { stays: true, run: () => true },
                { stays: true, changes: false }, null].map(row => Doors.goesOnly(row)),
            [true, true, true, false, false, false]);
        theLauncher.tagsBack = [];
        act.run();
        Expect.same("it opens that cell's page and keeps where it was pressed",
            [theLauncher.walked?.trail, theLauncher.walked?.onto?.key,
                theLauncher.tagsBack.length], [["collection:agents", "row:mycelium:cells",
                "cell:TIDE01"], "Tide Tables", 1]);
        Expect.same("it is listed second, after what Return does",
            keys(doors.withCell([{ key: "go" }, { key: "talk" }], "TIDE01", "Tide Tables")),
            ["go", "verb:agent:cell:TIDE01", "talk"]);
        Expect.same("and first where the row's verb isn't its first act's",
            keys(doors.withCell([{ key: "say", verb: "say" }], "TIDE01", "", "mark")),
            ["verb:agent:cell:TIDE01", "say"]);
        Expect.same("a row with no address known has none, nor one whose address is out of "
            + "an address's shape", [doors.cellAct("", "Tide Tables"),
                doors.cellAct("tide\u017f1", ""), doors.cellAct("tide/01", ""),
                doors.cellAct("abcdefghijklm", ""), doors.cellAct(12, ""),
                keys(doors.withCell([{ key: "go" }], undefined, ""))],
            [null, null, null, null, null, ["go"]]);
        // A branch in Code that another tree has out: Its Cell where one
        // cell works in that tree, after the switch its Return asks.
        const switches = () => [{ key: "verb:code:switch", verb: "switch" }];
        // Read as the launcher lists a row inside Switch Branch, by its
        // targets, which must be what Tab's step into it lists too.
        const branch = held => {
            const made = theCode.doored({ verb: "switch", verbs: switches, targets: switches },
                { kind: "branch", held: held });
            return made.targets === made.verbs ? keys(made.targets()) : "two lists";
        };
        const fixing = { address: "fix01", title: "Fix the Nets", here: true,
            presence: { cwd: `${Sessions.home}/trees/fix` } };
        Sessions.running = [fixing];
        Expect.same("a branch a tree has out holds Its Cell for the one cell at work in that "
            + "tree, after its switch; one in a tree no cell works in, and one no tree has "
            + "out, hold their own acts alone", [branch({ tree: `${Sessions.home}/trees/fix` }),
                branch({ tree: `${Sessions.home}/trees/old` }), branch({ path: "/c" })],
            [["verb:code:switch", "verb:agent:cell:FIX01"], ["verb:code:switch"],
                ["verb:code:switch"]]);
        Sessions.parked = [Object.assign({}, fixing, { address: "fix02" })];
        Expect.same("nor does one in a tree that two cells work in, one of them parked",
            branch({ tree: `${Sessions.home}/trees/fix` }), ["verb:code:switch"]);
        Sessions.running = [];
        Expect.same("and a parked cell alone in its tree is its cell",
            branch({ tree: `${Sessions.home}/trees/fix` }),
            ["verb:code:switch", "verb:agent:cell:FIX02"]);
        Sessions.parked = [];
        // Agents' top not read yet in this shell's life: the walk has no
        // part to stand under, so the press stays and the foot says so.
        theAgents.read = false;
        theLauncher.walked = null;
        theLauncher.tagsBack = [];
        const stayed = [act.run(), doors.things[0].run(), doors.things[0].returns.run()];
        Expect.same("a press that reaches no row of Agents goes nowhere, keeps no way back and "
            + "says Agents is unread", [theLauncher.walked, theLauncher.tagsBack.length,
                theLauncher.said], [null, 0, [["\u21b5", "Agents \u2026"]]]);
        Expect.same("and each says it went nowhere, Its Cell, a door followed and a door's "
            + "Return, so the launcher keeps no way back for Ctrl+] either", stayed,
            [false, false, false]);
        theAgents.read = true;
        theLauncher.sources = [theCode, doors];
        Expect.same("nor is there one with no Agents to open", doors.cellAct("TIDE01", ""),
            null);
        theLauncher.sources = [theAgents, theCode, doors, theSpend];
        const under = { parent: "row:spend:budgets" };
        Expect.same("a row of AI Spend is a budget by the name it's keyed with under the row "
            + "that holds the budgets, which is itself none of them; the whole's row beside "
            + "them, a window behind a budget, one keyed with no name and a row elsewhere "
            + "are no budget",
            [Doors.budgetOf(under, "row:spend:budget:proxy"),
                Doors.budgetOf({}, "row:spend:budgets"),
                Doors.budgetOf(under, "row:spend:budgets/all"),
                Doors.budgetOf({ parent: "row:spend:budget:proxy" },
                    "row:spend:budget:proxy:month"),
                Doors.budgetOf(under, "row:spend:budget:"),
                Doors.budgetOf({}, "row:spend:today"),
                Doors.budgetOf({ parent: "row:spend:today" }, "row:spend:budget:proxy")],
            ["proxy", "", null, null, null, null, null]);
        const cuts = [{ held: { session: "s-tide01" } }, { held: { machine: "heron" } },
            { held: { repository: "github.com/joel/kelp" } }, { held: { session: "" } },
            { held: { session: 7, budget: "proxy" } }, { held: {} }, {}, null];
        Expect.same("a row of AI Spend is a row of the one session, machine or repository "
            + "it says it holds, and of none where it says none or says what isn't text",
            cuts.map(row => Doors.cutOf(row)),
            [{ kind: "session", of: "s-tide01" }, { kind: "machine", of: "heron" },
                { kind: "repository", of: "github.com/joel/kelp" }, null, null, null, null,
                null]);
        const twice = cuts.concat([{ held: { session: "s-gone" } }, cuts[0], cuts[1]]);
        Expect.same("the daemon is asked of each thing once, in its names' order, so the "
            + "same things in other rows ask the same; and of nothing where no row is of any",
            [JSON.parse(Doors.cutsAsked(twice)), Doors.cutsAsked(twice.slice().reverse())
                === Doors.cutsAsked(twice), Doors.cutsAsked(cuts.slice(3))],
            [{ sessions: ["s-gone", "s-tide01"], machines: ["heron"],
                    repositories: ["github.com/joel/kelp"] }, true, ""]);
        const led = Doors.cutDoors({ doors: {
                sessions: [{ session: "s-tide01", address: "TIDE01" }, { session: "s-odd" },
                    { session: "constructor", address: "" }, null],
                machines: [{ machine: "heron" }],
                repositories: [{ repository: "github.com/joel/kelp", network: "repo.kelp" }] } });
        Expect.same("its answer says where each thing leads, a session to its cell's "
            + "address, a machine to its name and a repository to its network; one it "
            + "leaves out, or names no place for, leads nowhere, a name of Object's own too",
            [led.session["s-tide01"], led.session["s-odd"], led.session.constructor,
                led.session["s-gone"], led.machine.heron, led.machine.toString,
                led.repository["github.com/joel/kelp"]],
            ["TIDE01", undefined, undefined, undefined, "heron", undefined, "repo.kelp"]);
        Expect.same("and where it can't be told, with nobody answering, the node unread "
            + "or no word of doors at all, it says so and never that they lead nowhere",
            [Doors.cutDoors(null), Doors.cutDoors(root.unread), Doors.cutDoors({})],
            [null, null, null]);
        Expect.same("an answer that names nothing is one: each thing asked leads nowhere",
            Object.keys(Doors.cutDoors({ doors: {} }).session), []);
    }

    // Shut: nothing is watched, and no door is drawn of what was held.
    function shut() {
        if (watches.length > 0)
            return;
        // True of a repository by the launcher being shut alone; the case
        // that an earlier answer isn't said again is the one after it opens.
        Expect.same("shut, no door says anything of the rows it held",
            [doors.repositoryDoor(kelp), doors.things.map(door => door.side)],
            [null, ["\u2026"]]);
        theLauncher.open = true;
        const kept = doors.repositoryDoor(kelp);
        Expect.same("opened again, a door an earlier answer found stands unread, so a way back "
            + "finds its row, and opens the network it did", [kept?.key, kept?.side],
            [`verb:code:cells:${kelp}`, "\u2026"]);
        Expect.same("and one no answer found isn't drawn", doors.repositoryDoor(nets), null);
        // Asked before this opening's watches answer, a stamp from the
        // opening before is dropped: its while is counted from an answer.
        doors.networkLeft[kelp] = 1;
        Expect.same("and a kept door asked for before the answers is stamped as left no longer",
            [doors.repositoryDoor(kelp)?.side, kelp in doors.networkLeft, kelp in
                doors.networkKept], ["\u2026", false, true]);
        wait("the doors again");
    }

    // Opened again in Code, the door says its line once the watch answers.
    function again() {
        const door = doors.repositoryDoor(kelp);
        if ((door?.side ?? "\u2026") === "\u2026")
            return;
        Expect.same("its figures come with this opening's own answer", door.side,
            "1 needs you \u00b7 1 stuck \u00b7 3 of 7 moving");
        Expect.same("the watches are held again", watching(),
            ["row of networks", "row of networks/rest/repository"]);
        // Code left and stepped into again, so its watches are asked
        // anew, of a daemon that now serves the moving network in the fold.
        root.served = folded();
        const inCode = theLauncher.held;
        theLauncher.held = [];
        theLauncher.held = inCode;
        wait("a moving network in the fold");
    }

    // A moving network Networks' fifty rows had no room for is served by
    // the fold of those at rest, whose rows lead with how many cells: its
    // own tally counts them, so its door says the tally alone.
    function inFold() {
        const door = doors.repositoryDoor(kelp);
        if ((door?.side ?? "\u2026") === "\u2026")
            return;
        Expect.same("a moving network the fold serves says its tally, and no count before it",
            [door.side, door.sideItems.length],
            ["1 needs you \u00b7 1 stuck \u00b7 3 of 7 moving", 3]);
        root.served = busied();
        root.sidedThen = root.sided.length;
        // A step kept for the way back: it lists the row it was last handed,
        // which says the figure of the watch before.
        theLauncher.held = [{ row: { key: "category:computer", category: { id: "computer" } },
            rows: [{ key: "cells:here", side: root.harbour,
                    sideItems: [{ said: root.harbour }] }] }];
        Expect.same("back in Machine, Cells stands at once where it was known, unread",
            doors.things.map(door => [door.key, door.side]), [["cells:here", "\u2026"]]);
        wait("Machine's door read again");
    }

    // Its figures come with this opening's own answer, never from the last.
    function machineAgain() {
        if (doors.things[0]?.side === "\u2026")
            return;
        const busy = root.harbour.replace("19% of 16 cores", root.busier);
        Expect.same("read again, it says this machine's row as it stands now",
            doors.things.map(door => door.side), [busy]);
        Expect.same("through unread and a busier share its list was never made anew, which "
            + "the launcher joins all its choices for: the one door says each in place",
            [root.listsMade, doors.things[0] === root.firstDoor, doors.things[0].returns.side],
            [root.listsThen, true, busy]);
        Expect.same("stepped back into Machine the door was handed as it stood, unread, so a "
            + "step kept for the way back draws no figure of the watch before; and its "
            + "new side was handed after, each a row whole enough to run",
            root.sided.slice(root.sidedThen),
            [["cells:here", "\u2026", "function", "\u2026", true, true],
                ["cells:here", busy, "function", busy, true, true]]);
        Expect.same("Code left with the launcher open, its watches ended and Machines' alone "
            + "is held", watching(), ["row of machines"]);
        root.answering = false;
        root.sidedThen = root.sided.length;
        theLauncher.held = [];
        // Stepped into afresh: the step made lists the door as it stands, here a row
        // made anew that says the same, so what it says is weighed and not which row it is.
        theLauncher.held = [{ row: { key: "category:computer", category: { id: "computer" } },
            rows: [Object.assign({}, doors.things[0])] }];
        wait("Machine's door with nobody answering");
    }

    // The agents daemon gone: the door kept stands unread, the one mark
    // for a figure that stands there and can't be said, for as long as
    // nobody answers (B3QV1X, 927138b3), and is never taken for gone.
    function machineUnanswered() {
        if (moments < 25)
            return;
        Expect.same("with nobody answering, Cells stands unread, the one door still",
            [doors.things.map(door => [door.key, door.side]), doors.things[0] === root.firstDoor],
            [[["cells:here", "\u2026"]], true]);
        Expect.same("left, its side went unread and was told the once; stepped into afresh, "
            + "the step lists the door as it stands, and it is handed no second time",
            root.sided.slice(root.sidedThen).map(told => told.slice(0, 2)),
            [["cells:here", "\u2026"]]);
        root.served = idled();
        root.answering = true;
        wait("Machine's door gone");
    }

    // This machine's last cell ended: once an answer says it holds none,
    // the name kept for the door is forgotten and no door is drawn, where
    // one kept would stand unread for good with nothing behind it.
    function machineIdle() {
        if (doors.things.length > 0)
            return;
        Expect.same("a machine the node says holds no cell has no door, and its name is "
            + "kept no longer", [doors.hereName, doors.machineDoor], ["", null]);
        const lenses = () => watching().filter(watch => watch.includes("lens/budget"));
        Expect.same("no budget's cells are watched, nor has any budget a door, until he is "
            + "inside Budgets", [lenses(), keys(budgetRow("row:spend:budget:proxy").targets()),
                budgetRow("row:spend:budget:proxy").actsOnly], [[], ["copy"], true]);
        root.proxyRow = budgetRow("row:spend:budget:proxy");
        // A door an earlier answer found for a budget no cell draws on now.
        doors.budgetKept.plan = true;
        root.planRow = budgetRow("row:spend:budget:plan");
        Expect.same("a budget an earlier answer found cells on is stepped into for its "
            + "door, which stands unread", [root.planRow.actsOnly,
                root.planRow.targets()[1]?.side], [false, "\u2026"]);
        // Budgets as Agents lists it: a row of its own that says it is.
        theLauncher.held = [{ row: { key: "agents:budgets", doorBudget: "" } }];
        wait("the budgets' doors");
    }

    // Inside Budgets: each budget's cells are watched, and a budget's row
    // holds Cells where live cells draw on it.
    function budgets() {
        const proxy = root.proxyRow;
        const plan = root.planRow;
        if ("plan" in doors.budgetKept || proxy.actsOnly)
            return;
        Expect.same("inside Budgets the cells of each budget it lists are watched, and of "
            + "nothing else behind it",
            watching().filter(watch => watch.includes("lens/budget")),
            ["row+head of lens/budget/plan", "row+head of lens/budget/proxy"]);
        const door = proxy.targets()[1];
        Expect.same("a budget live cells draw on holds Cells last under a gap, for Return's "
            + "list and Tab's alike, saying their line, and is stepped into for it though "
            + "its own acts lie on its row",
            [keys(proxy.targets()), proxy.targets === proxy.verbs, door?.name, door?.side,
                door?.gap, proxy.actsOnly, proxy.doorBudget],
            [["copy", "spend:cells:proxy"], true, "Cells", root.proxySays, true, false,
                "proxy"]);
        Expect.same("one no live cell draws on holds its own alone, a door an earlier "
            + "answer found for it forgotten, and is stepped into no longer, each row "
            + "made before the answers told as they came",
            [keys(plan.targets()), plan.actsOnly], [["copy"], true]);
        const whole = { name: "All", verbs: () => [] };
        Expect.same("the whole's row and a budget's window are as made",
            [doors.budgetDoored(whole, root.spent["row:spend:budgets/all"],
                "row:spend:budgets/all") === whole, "doorBudget" in whole,
                "doorBudget" in budgetRow("row:spend:budget:proxy:month")],
            [true, false, false]);
        const told = root.budgetsMoved;
        doors.budgetHeard();
        Expect.same("AI Spend was told as the doors joined, and is told nothing more by a "
            + "budget listed or by its cells heard saying the same",
            [told > 0, root.budgetsMoved - told], [true, 0]);
        Expect.same("and a binding that asked a budget's row whether it holds its acts "
            + "alone, as the launcher's of the row he rests on, was told as its door came",
            root.proxyAlone, false);
        theLauncher.walked = null;
        const went = door.run();
        Expect.same("it opens the cells that draw on the budget, under Cells, called as "
            + "the budget's row is until their head is read",
            [went, theLauncher.walked?.trail, theLauncher.walked?.onto?.key],
            [true, ["collection:agents", "row:mycelium:cells", "lens:budget:proxy"],
                "The proxy"]);
        // Inside the budget, under AI Spend's own Budgets.
        theLauncher.held = [{ row: budgetRow("row:spend:budgets") }, { row: proxy }];
        Expect.same("inside a budget, what AI Spend is told of holds what that budget's "
            + "door says, so its line moving tells it",
            [doors.inBudget, JSON.parse(doors.budgetsSay())],
            ["proxy", [["proxy"], [{ said: root.proxySays }]]]);
        doors.budgetTold.said = "";
        const before = root.budgetsMoved;
        doors.budgetHeard();
        doors.budgetHeard();
        Expect.same("heard saying something else than it was last told, AI Spend is told "
            + "the once", root.budgetsMoved - before, 1);
        theLauncher.open = false;
        wait("Budgets left");
    }

    // Shut inside a budget, nothing of them is watched, and a door found
    // stands unread, so a way back finds its row.
    function budgetsLeft() {
        if (watching().some(watch => watch.includes("lens/budget")))
            return;
        const proxy = root.proxyRow;
        Expect.same("shut inside a budget, no budget's cells are watched, and a door an "
            + "answer found stands unread, its budget stepped into still",
            [keys(proxy.targets()), proxy.targets()[1]?.side, proxy.actsOnly],
            [["copy", "spend:cells:proxy"], "\u2026", false]);
        root.sessionRow = cutRow("row:spend:today/session/0");
        Expect.same("through every host before it the daemon was asked nothing of where "
            + "a cut's things lead, a cut's row holds its copy alone and isn't stepped "
            + "into, and AI Spend's own rows end with no door",
            [root.leadsAsked, keys(root.sessionRow.targets()), root.sessionRow.actsOnly,
                keys(doors.withCostDoor([{ key: "own" }]))], [[], ["copy"], true, ["own"]]);
        root.spendListingsThen = root.spendListings;
        theLauncher.open = true;
        theSpend.wanted = true;
        theLauncher.held = [{ row: { key: "collection:spend", from: theSpend } }];
        wait("the cuts' acts");
    }

    // In AI Spend: the daemon is asked where the things its cuts' rows
    // are of lead, and each row it names a place for holds the act that
    // opens it; and the cells by what each spent are watched, By Cell
    // last among AI Spend's own rows.
    function cuts() {
        const session = root.sessionRow;
        if (session.actsOnly || keys(doors.withCostDoor([])).length === 0)
            return;
        Expect.same("in AI Spend the daemon is asked once, of every session, machine and "
            + "repository its cuts' rows are of", root.leadsAsked,
            [{ sessions: ["s-gone", "s-tide01"], machines: ["heron"],
                    repositories: ["github.com/joel/kelp"] }]);
        const acts = session.targets();
        Expect.same("a row of a session Agents holds a cell of holds Its Cell second, after "
            + "the copy its Return makes, for Return's list and Tab's alike, and is "
            + "stepped into for it though its own acts lie on its row",
            [keys(acts), session.targets === session.verbs, acts[1]?.name, acts[1]?.through,
                acts[1]?.changes, session.actsOnly],
            [["copy", "verb:agent:cell:TIDE01"], true, "Its Cell", true, false, false]);
        Expect.same("and a binding that asked the row whether it holds its acts alone was "
            + "told as the answer came, AI Spend told to list again the once",
            [root.sessionAlone, root.spendMoved > 0], [false, true]);
        const gone = cutRow("row:spend:today/session/1");
        Expect.same("a row of a session Agents holds nothing of stays a figure: its copy "
            + "alone, not stepped into, and no way that leads nowhere",
            [keys(gone.targets()), gone.actsOnly], [["copy"], true]);
        const machine = cutRow("row:spend:today/machine/0").targets();
        const repository = cutRow("row:spend:today/repo/0").targets();
        Expect.same("a row of a machine holds Its Machine and one of a repository Its "
            + "Network, each second and by the name Agents has it under",
            [keys(machine), machine[1]?.name, keys(repository), repository[1]?.name],
            [["copy", "verb:agent:machine:heron"], "Its Machine",
                ["copy", "verb:agent:network:repo.kelp"], "Its Network"]);
        const went = [acts[1], machine[1], repository[1]].map(act => {
            theLauncher.walked = null;
            theLauncher.tagsBack = [];
            return [act.run(), theLauncher.walked?.trail, theLauncher.walked?.onto?.key,
                theLauncher.tagsBack.map(came => came.here)];
        });
        const kept = ["where it was pressed"];
        Expect.same("each opens the page of the thing its row is of, the cell's under "
            + "Cells, the machine's under Machines and the network's under Networks, and "
            + "keeps where it was pressed to come back to", went,
            [[true, ["collection:agents", "row:mycelium:cells", "cell:TIDE01"],
                    "today/session/0", kept],
                [true, ["collection:agents", "row:mycelium:machines"], "machine:heron", kept],
                [true, ["collection:agents", "row:mycelium:networks"], "network:repo.kelp",
                    kept]]);
        const rent = cutRow("row:spend:rent");
        const rented = rent.targets();
        theLauncher.walked = null;
        theLauncher.tagsBack = [];
        Expect.same("AI Spend's Machines, which says Agents' Machines in what it holds, "
            + "holds the act that opens it second, named as the place is, and is stepped "
            + "into for it; it opens Machines itself, the daemon asked nothing of it, and "
            + "keeps where it was pressed",
            [keys(rented), rented[1]?.name, rented[1]?.through, rented[1]?.changes,
                rent.actsOnly, rented[1]?.run(), theLauncher.walked?.trail,
                theLauncher.walked?.onto?.key, theLauncher.tagsBack.map(came => came.here),
                root.leadsAsked.length],
            [["copy", "agents:machines:place"], "Machines", true, false, false, true,
                ["collection:agents"], "row:mycelium:machines", kept, 1]);
        const nowhere = cutRow("row:spend:all-told");
        Expect.same("a row that says a place the shell has no walk to stays as made: its "
            + "copy alone, not stepped into",
            [keys(nowhere.targets()), nowhere.actsOnly], [["copy"], true]);
        Expect.same("in AI Spend the cells by what each spent are watched",
            watching().filter(watch => watch.includes("lens/costliest")),
            ["row+head of lens/costliest"]);
        const listed = doors.withCostDoor([{ key: "own" }]);
        const door = listed[1];
        Expect.same("By Cell is last among AI Spend's own rows under a gap, saying the "
            + "line of the cells by what each spent, found by its place alone, and the "
            + "one door however often the rows are listed",
            [keys(listed), door?.name, door?.side, door?.gap, door?.placedOnly,
                doors.withCostDoor([])[0] === door],
            [["own", "spend:by-cell"], "By Cell", root.costSays, true, true, true]);
        theLauncher.walked = null;
        Expect.same("it opens them, under Cells, called as the door is",
            [door.run(), theLauncher.walked?.trail, theLauncher.walked?.onto?.key],
            [true, ["collection:agents", "row:mycelium:cells", "lens:costliest"], "By Cell"]);
        const told = root.spendMoved;
        doors.costHeard();
        doors.cutAnswered(doors.cutAsked.said, root.led);
        Expect.same("AI Spend is told nothing more by the cells heard saying the same, "
            + "nor by an answer that leads where the last did", root.spendMoved - told, 0);
        Expect.same("and its binding of the rows it lists read nothing of the cells' "
            + "watch: every cell told since he went in worked it out again not once",
            root.spendListings - root.spendListingsThen, 0);
        // An answer that leads somewhere else is told, the once each.
        doors.cutAnswered(doors.cutAsked.said,
            { doors: Object.assign({}, root.led.doors, { machines: [] }) });
        const unled = cutRow("row:spend:today/machine/0");
        const without = [keys(unled.targets()), unled.actsOnly, root.spendMoved - told];
        doors.cutAnswered(doors.cutAsked.said, root.led);
        Expect.same("an answer that names no place for a thing it named one for takes "
            + "its row's act off, AI Spend told to list again by that answer alone, and "
            + "again by the one that names it once more",
            [without, root.spendMoved - told], [[["copy"], true, 1], 2]);
        // The daemon hasn't read the node, a row of another machine joins,
        // and an ask it can't answer is asked again twice and no more.
        root.leads = root.unread;
        root.leadsAsked = [];
        doors.cutTries = 2;
        root.spent = Object.assign({}, root.spent,
            { "row:spend:today/machine/1": { held: { machine: "osprey" } } });
        wait("an ask unanswered");
    }

    // The things changed, so the daemon is asked again; an answer that
    // can't be told changes nothing, and past its tries is asked no more.
    function cutsUnanswered() {
        // Its two tries take twice the while an ask is asked again after;
        // this is eight times it, so a third would have come.
        if (root.leadsAsked.length < 3 || root.moments < 20)
            return;
        const osprey = cutRow("row:spend:today/machine/1");
        Expect.same("as the things its rows are of change the daemon is asked again, of "
            + "them all; while it can't tell, what it last answered stands, the thing "
            + "that joined holds no act, and it is asked again as often as its tries "
            + "and no more",
            [root.leadsAsked.map(asked => asked.machines),
                keys(root.sessionRow.targets()), keys(osprey.targets()), osprey.actsOnly],
            [[["heron", "osprey"], ["heron", "osprey"], ["heron", "osprey"]],
                ["copy", "verb:agent:cell:TIDE01"], ["copy"], true]);
        // With tries left, and another machine's row joined.
        doors.cutTries = 1000;
        root.leadsAsked = [];
        root.spent = Object.assign({}, root.spent,
            { "row:spend:today/machine/2": { held: { machine: "dory" } } });
        wait("an ask asked again");
    }

    // An ask the daemon couldn't answer is asked again a while on, until
    // it can.
    function cutsAgain() {
        const osprey = cutRow("row:spend:today/machine/1");
        if (root.leadsAsked.length < 2)
            return;
        if (root.leads === root.unread) {
            root.leads = { doors: Object.assign({}, root.led.doors, { machines: [
                        { machine: "heron" }, { machine: "osprey" }] }) };
            return;
        }
        if (osprey.actsOnly)
            return;
        const asked = root.leadsAsked[root.leadsAsked.length - 1];
        Expect.same("with tries left, an ask it couldn't answer is asked again as it was "
            + "until it can, and the rows it then names a place for hold their acts, one "
            + "it names none for still its copy alone",
            [asked.machines, root.leadsAsked.every(one => JSON.stringify(one)
                === JSON.stringify(asked)), keys(osprey.targets()),
                keys(cutRow("row:spend:today/machine/2").targets())],
            [["dory", "heron", "osprey"], true, ["copy", "verb:agent:machine:osprey"],
                ["copy"]]);
        root.leadsAsked = [];
        theLauncher.open = false;
        wait("AI Spend left");
    }

    // Shut inside AI Spend, nothing of it is watched or asked, what was
    // answered stands and By Cell stands unread, so a way back finds the
    // rows it left.
    function spendLeft() {
        if (watching().some(watch => watch.includes("lens/costliest")))
            return;
        Expect.same("shut inside AI Spend, the cells by what each spent aren't watched, "
            + "the daemon is asked nothing, a cut's row holds the act it was answered and "
            + "By Cell stands unread",
            [root.leadsAsked, keys(root.sessionRow.targets()),
                doors.withCostDoor([]).map(door => door.side)],
            [[], ["copy", "verb:agent:cell:TIDE01"], ["\u2026"]]);
        theLauncher.held = [];
        theLauncher.typing = true;
        theLauncher.open = true;
        wait("a report typed at home");
    }

    // Opened again at home with something typed, which may list a cut's
    // rows as a report's words do: the daemon is asked anew, of the very
    // things it answered the opening before, and nothing of AI Spend's
    // own rows is watched, which home doesn't list.
    function typedAtHome() {
        // Twice the while an ask is asked again after.
        if (root.leadsAsked.length < 1 || root.moments < 5)
            return;
        Expect.same("opened again and typed at home, the daemon is asked once more where "
            + "the same things lead, an opening's ask standing for that opening alone, "
            + "and the cells by what each spent aren't watched",
            [root.leadsAsked.map(asked => asked.machines),
                watching().some(watch => watch.includes("lens/costliest"))],
            [[["dory", "heron", "osprey"]], false]);
        theLauncher.open = false;
        theLauncher.typing = false;
        theSpend.wanted = false;
        theLauncher.held = [{ row: { key: "collection:code", from: theCode } }];
        theLauncher.open = true;
        thePrograms.tell(root.tided());
        wait("a repository cloned since");
    }

    // A repository the daemon tells of after its answer joins Code's rows,
    // and stepped into, its files are asked ahead and its branches not yet.
    function cloned() {
        const row = theCode.everything().find(one => one.servedKey === root.tideRow);
        if (!row)
            return;
        Expect.same("in Code and in no repository, nothing is asked ahead", thePrograms.ahead, []);
        Expect.same("and with nothing typed Code's search lists it among the rest",
            theCode.search("").rows.map(one => one.servedKey),
            [root.kelp, root.nets, root.tide].map(key => `row:code:${key}`));
        theLauncher.held = [{ row: { key: "collection:code", from: theCode } },
            { row: { key: row.key, servedKey: root.tideRow } }];
        wait("its files alone");
    }

    // The rows inside the repository told of since, by how their keys end.
    function tideInside(end) {
        return root.listed(root.tide).find(one => one.servedKey === `${root.tideRow}${end}`);
    }

    // Inside a repository only its files are asked ahead: its branches
    // wait for Switch Branch to be the row selected, which until then
    // lists nothing and says so, and so is stepped into all the same.
    function filesAlone() {
        if (thePrograms.ahead.length === 0)
            return;
        const into = root.tideInside(":branches");
        const files = root.tideInside(":files");
        Expect.same("stepped into a repository, only its files are asked ahead",
            thePrograms.ahead, [`${root.tideRow}:files`]);
        Expect.same("its rows stand under a gap after its own acts, each listing nothing "
            + "of its step and saying what it holds with none",
            [keys(root.listed(root.tide)), files.gap, into.gap === true,
                keys(files.verbs()), keys(into.verbs()), files.empty, into.empty],
            [["verb:code:page", files.key, into.key], true, false, [], [],
                "No files here yet.", "No branches here yet."]);
        theLauncher.selected = into;
        wait("its branches");
    }

    // Switch Branch lists the branches the daemon serves once it's the
    // row selected, and no row of its own step; a branch a tree has out
    // holds Its Cell.
    function branches() {
        const inside = `${root.tideRow}:branches`;
        const into = root.tideInside(":branches");
        const rows = into?.verbs() ?? [];
        if (rows.length < 2)
            return;
        Expect.same("with Switch Branch selected, its branches are asked ahead too",
            thePrograms.ahead, [`${root.tideRow}:files`, inside]);
        Expect.same("Switch Branch lists its branches alone, with no row of the step that "
            + "lists them and no gap over the first",
            [rows.map(one => one.servedKey), rows[0].gap],
            [[`${inside}:main`, `${inside}:fix`], false]);
        Sessions.running = [{ address: "fix01", title: "Fix the Nets", here: true,
                presence: { cwd: `${Sessions.home}/trees/fix` } }];
        Expect.same("the branch it's on holds nothing, and the one a tree has out holds its "
            + "switch and then Its Cell for the cell at work in that tree",
            rows.map(one => keys(one.verbs?.() ?? [])),
            [[], ["verb:code:switch", "verb:agent:cell:FIX01"]]);
        Sessions.running = [];
        theLauncher.selected = root.tideInside(":files");
        wait("its branches passed");
    }

    // The cursor gone on to another row, the branches are asked no more;
    // a step into Switch Branch asks them whatever is selected there.
    function branchesPassed() {
        if (thePrograms.ahead.length > 1)
            return;
        const inside = `${root.tideRow}:branches`;
        Expect.same("with another row selected, only the files are asked ahead",
            thePrograms.ahead, [`${root.tideRow}:files`]);
        theLauncher.selected = null;
        theLauncher.held = [{ row: { key: "collection:code", from: theCode } },
            { row: { key: `row:code:${root.tide}`, servedKey: root.tideRow } },
            { row: { key: root.tideInside(":branches").key, servedKey: inside } }];
        Expect.same("a step into Switch Branch asks them ahead, whatever is selected",
            [theCode.filesAhead, theCode.branchesAhead], [`${root.tideRow}:files`, inside]);
        theLauncher.held = theLauncher.held.concat([
            { row: { key: "a branch", servedKey: `${inside}:files` } }]);
        Expect.same("and a step into a branch named as the files' row ends moves neither",
            [theCode.filesAhead, theCode.branchesAhead], [`${root.tideRow}:files`, inside]);
        theLauncher.open = false;
        wait("its branches let go");
    }

    // Shut, nothing is asked ahead.
    function branchesLetGo() {
        if (thePrograms.ahead.length > 0)
            return;
        Expect.same("with the launcher shut, no branch is asked ahead",
            [theCode.filesAhead, theCode.branchesAhead], ["", ""]);
        // A look's place (toPlace), as its row in For You asks for it: walked to by
        // the rows Agents gives for what follows its link's scheme, with where it
        // was pressed kept. The launcher holds after what the case says its walk
        // left held; a set of doors that goes to no place answers nothing.
        const steps = keys => keys.map(key => ({ row: { key: key } }));
        const placed = (walk, lands) => {
            theAgents.placed = walk;
            theAgents.placesAsked = [];
            theLauncher.lands = lands;
            theLauncher.held = [];
            theLauncher.walked = null;
            theLauncher.led = null;
            theLauncher.tagsBack = [];
            const how = doors.toPlace?.("footprint/node") ?? null;
            return [how, theAgents.placesAsked, theLauncher.walked?.trail ?? null,
                theLauncher.walked?.spot ?? null, theLauncher.tagsBack.map(one => one.here)];
        };
        const node = ["row:mycelium:footprint", "row:footprint:node"];
        const trail = ["collection:agents"].concat(node);
        const walk = () => ({ collection: "agents", rows: theAgents.stepped(node), lands: null });
        Expect.same("a look's place Agents has none of now is unlisted: nothing is walked and "
            + "no way back is kept", placed(null, null),
            ["unlisted", ["footprint/node"], null, null, []]);
        Expect.same("one Agents gives the rows for is walked to from Agents' top down, every "
            + "step named, resting on no row, and where it was pressed is kept",
            placed(walk(), steps(trail)),
            ["went", ["footprint/node"], trail, "", ["where it was pressed"]]);
        Expect.same("a walk that stopped before the place is short of it, and where it was "
            + "pressed is kept all the same", placed(walk(), steps(trail.slice(0, 2))),
            ["short", ["footprint/node"], trail, "", ["where it was pressed"]]);
        const onto = placed({ collection: "quests", rows: [],
            lands: theAgents.thing({ key: "quest:QEST-1", name: "One" }) }, null);
        Expect.same("a row of the launcher's own, as a hypha's, is gone onto in its own "
            + "collection, resting on that row alone, with no walk into Agents",
            [onto, theLauncher.led?.collection, ["quest:QEST-1", "quest:QEST-2"].map(key =>
                theLauncher.led?.wanted({ key: key }) ?? null)],
            [["went", ["footprint/node"], null, null, ["where it was pressed"]], "quests",
                [true, false]]);
        theLauncher.sources = [theCode, doors];
        Expect.same("and a launcher with no Agents has no place to go to",
            placed(walk(), steps(trail)), ["unlisted", [], null, null, []]);
        Qt.exit(0);
    }
}
