pragma ComponentBehavior: Bound
// Drives Agents' places (modules/quickshell/launcher/MyceliumPlaces.qml)
// through Quickshell itself, over a stand-in for the agents daemon serving
// the seam's own rows (modules/agents/contract/places.json), each watch
// answered with its place's records, with the launcher and Agents'
// provider stood in. The top is its eight parts as served, a part of the
// launcher's own standing as the row Agents lends; a step is watched only
// once it's held and fills as its rows come, but where the selection rested
// on its row, which is watched ahead of it; a cell's Return is the act
// Agents makes of its first, its other acts in reach and sent as served;
// its page holds its parts, a cell, a network and a machine on it each a
// door, which lands under that thing's part of the top; the shell says he
// went; a search is the daemon's, a cell no watch serves among what it
// found; the shut launcher watches Home's one record, paced; and a lens
// takes :filter and :sort, the step held made again watching the lens so
// asked, last since a lens stepped into is one more place kept. It exits 0
// once every case holds, and otherwise 1, saying which didn't. Long because
// it is one walk through the places over one stand-in daemon, each case
// starting from the step the one before left held: split, each part would
// stand the daemon, the launcher and the provider in again.
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "launcher" as Launcher
import "launcher/Mycelium.js" as Mycelium
import "launcher/Showing.js" as Showing

ShellRoot {
    id: root

    property string waiting: "the top"

    // The seam's records, as the daemon made them.
    FileView {
        id: seam

        path: `${Quickshell.shellDir}/places.json`
        blockLoading: true
    }
    // Starts stopped, which the seam's records never are: the row that lifts the stop, as
    // the daemon serves it under Health's Starts only while they are (starts_stopped.rs).
    readonly property var stopped: ({ key: "row:health:starts:stopped", kind: "row", row: {
            key: "row:health:starts:stopped", place: "health", kind: "starts-stopped",
            name: "Starts Stopped", glyph: "pause", hue: "warning",
            parent: "row:health:starts", depth: 1, order: 6145,
            side: [{ said: "new sessions won't start", keep: 3 }],
            drawer: "drawer:health:starts-stopped",
            acts: [{ key: "verb:details", step: "drawer" },
                { key: "verb:agents:starts:let", ask: { ask: "let-them-start" } }] } })
    // A closed orchestrator at rest whose folder and quest's start folder are both gone, as
    // the daemon serves it under Networks: no act, since there is nowhere to reopen it,
    // and its drawer in the row, saying each folder that went (modules/agents/src's
    // closed_row.rs).
    readonly property var moorings: ({
            key: "row:networks/rest/orchestration:closed:MOOR01", kind: "row", row: {
                kind: "closed-orchestrator", name: "Moorings", acts: [],
                side: [{ said: "~/trees/moorings is gone" }],
                held: { address: "MOOR01", closed: { address: "MOOR01",
                        gone: { cwd: "/home/joel/trees/moorings", start: "" } } },
                drawer: { title: "Moorings", facts: [
                        { name: "Folder", said: "~/trees/moorings is gone" },
                        { name: "Starts In", said: "~/quests/moorings is gone" }] } } })
    // Starts' own row holds its step in only while that row stands under it, so here it
    // does, as the daemon serves it stopped; the seam's, with nothing under it, has no act.
    readonly property var records: JSON.parse(seam.text()).map(one =>
        one.key !== "row:health:starts" ? one : Object.assign({}, one, {
            row: Object.assign({}, one.row, { acts: [{ key: "verb:more", step: "rows" }] })
        })).concat([stopped])
    function record(key) {
        return records.find(one => one.key === key);
    }

    // A cell ended, which no watch serves: only a search finds it.
    readonly property var wreck: {
        const row = Object.assign({}, record("row:cells:cell:REEF02").row, {
            key: "row:cells:cell:WRCK01",
            thing: "cell:WRCK01",
            name: "Reef Wreck",
            drawer: "drawer:cell:WRCK01",
            acts: [{ key: "verb:details", step: "drawer" },
                { key: "verb:more", step: "rows", to: "cell/WRCK01" },
                { key: "verb:agent:wake", ask: { address: "WRCK01", ask: "wake" } }]
        });
        return { key: row.key, kind: "row", row: row };
    }
    // Its drawer, served apart as every cell's is, and only once it's asked for by its key.
    readonly property var wreckDrawer: ({ key: "drawer:cell:WRCK01", kind: "drawer",
        drawer: { title: "Reef Wreck", eyebrow: "WRCK01 \u00b7 harbour" } })
    // What each network asked for by name was said to be, in the order answered.
    readonly property var networksNamed: []

    // Whether the node doesn't answer, so each headline watched from then is served with
    // the side the daemon gives one: the realm gone silent, and since when. Away as the
    // top is first watched, so Agents' own headline has one.
    property bool away: true
    readonly property int awayFor: 720000
    // The instant a headline's side is served as lasting from where a case sets one, so a
    // watch asked again is answered with the headline held; 0 for as long ago as `awayFor`,
    // which moves it at every answer.
    property double awayAt: 0
    function headed(one) {
        if (!away || one.kind !== "head")
            return one;
        const side = [{ said: "tide not answering", hue: "warning", keep: 2 },
            { as: "lasted", at: awayAt > 0 ? awayAt : Date.now() - awayFor }];
        return Object.assign({}, one, { head: Object.assign({}, one.head, { side: side }) });
    }

    // What a row says at its side in a watch's whole answer where a case sets it, and in a
    // telling straight after that answer, "" for none: the unread mark and then its
    // count, as the daemon says a figure it reads only once the place is watched. By the
    // record's key, `[first, then]`. Spec is served without its step, so it's drawn as
    // served, until a case has the launcher's own row lent for it. A row saying the mark
    // is served as the daemon serves one unread: under another mark, muted, with no graph
    // and no note. One saying a count wears a note, and a graph where the seam serves it
    // none, so each row has every part to lose.
    readonly property var saidAt: ({})
    readonly property var wornUnread: ({ glyph: "agent", hue: "muted" })
    readonly property var wornRead: ({ graph: { shape: "bar", values: [0.5], warn: false },
            note: "as counted" })
    function readRow(key) {
        return Object.assign({}, wornRead, record(key).row);
    }
    function saying(key) {
        const one = record(key);
        const side = { side: [{ said: saidAt[key][0] }] };
        const stepped = one.row.place === "mycelium" || waits?.lent === true;
        const row = Object.assign(readRow(key), side, stepped ? {} : { acts: [] });
        if (saidAt[key][0] === "\u2026") {
            delete row.graph;
            delete row.note;
            Object.assign(row, wornUnread);
        }
        return Object.assign({}, one, { row: row });
    }
    // What a row wears beside its side, as one line: its mark, its hue, its graph's shape
    // and its note. `lookServed` is the waiting row's as the stand-in serves it read, and
    // `lookUnread` its look served unread.
    function lookOf(glyph, hue, graph, note) {
        return [glyph, hue, graph?.shape ?? "no graph", note || "no note"].join(" ");
    }
    readonly property string lookUnread: lookOf(Theme.glyph[wornUnread.glyph], wornUnread.hue,
        null, "")
    function lookServed() {
        const row = readRow(waits.key);
        return lookOf(Theme.glyph[row.glyph], row.hue, row.graph, row.note);
    }
    // What the daemon tells straight after its whole answer to the watch of `ask`.
    function toldAfter(ask) {
        return Object.keys(saidAt).filter(key => saidAt[key][1] !== "" && !ask.keys
            && ask.kind.includes("row") && record(key).row.place === ask.place)
            .map(key => {
                saidAt[key] = [saidAt[key][1], ""];
                return saying(key);
            });
    }

    // The rows whose unread side is watched waiting (launcher/FirstRead.js): Health at the
    // top, watched again as the launcher is shut and opened, which is the blink he saw at
    // each opening of Agents; and Spec in Health, watched again as Health is left for the
    // machine's page and stepped into, first drawn as served and then as the launcher's
    // own row lent in its stead, which says the side served where its own would stand
    // (MyceliumPlaces.qml's lentRow): Health's page is where he steps next, and its counts
    // come as late as the top's (B3QV1X, 2026-12-15). Each is read as Agents hears its
    // place: the top by a binding to its rows, and a place a step holds as `moved` moves,
    // never by a signal of the place's own that the launcher doesn't listen to.
    readonly property var waiters: [
        { key: "row:mycelium:health", name: "Health", as: "Health", top: true },
        { key: "row:health:spec", name: "Spec", as: "Spec", top: false },
        { key: "row:health:spec", name: "Spec", as: "Spec lent", top: false, lent: true }
    ]
    readonly property var watchOf: waits?.top ? "row+head of mycelium" : "row+head of health"
    property int waiter: -1
    readonly property var waits: waiters[waiter] ?? null
    readonly property var topRows: waits?.top ? places.rows() : []
    onTopRowsChanged: sideRead()
    Connections {
        target: places
        enabled: root.waits !== null && !root.waits.top
        function onMovedChanged() {
            root.sideRead();
        }
    }

    // These cases stand between the machine's page and the shut launcher, and are led to
    // from here alone, so they change no line of another case: whether one of them took
    // this turn.
    property bool waitsHeld: false
    function waitNext() {
        if (waiting === "the shut watch" && !waitsHeld)
            waitBegins(0);
        else if (waiting === "a figure at the side")
            figureFirst();
        else if (waiting === "the figure, soon after the mark")
            figureSoon();
        else if (waiting.startsWith("its watch ended"))
            watchedAgain();
        else if (waiting === "the mark, no figure come")
            markStands();
        else
            return false;
        return true;
    }

    // The row's place is watched afresh, its watch answering the row with a count.
    property int lentBefore: 0
    function waitBegins(at) {
        root.waiter = at;
        root.lentBefore = lends.length;
        saidAt[waits.key] = ["257", ""];
        again("a figure at the side");
    }

    // What the row drew at its side each time its place was heard, and when: `[side,
    // whether it waits, at]`, one said again left out. Whether it waits is read as a
    // terminal's show reads it (Showing.js's stillRead), so the row made here is the one
    // that rule is held to, and a waiting side it couldn't tell fails these cases. A row
    // made apart from the list while the list's own waits, as a door's page is, is read
    // once beside it.
    readonly property var drew: []
    property string apart: ""
    function sideRead() {
        if (waits === null)
            return;
        const row = named(waits.top ? places.rows() : places.rowsOf("health"), waits.name);
        const read = [row?.side ?? null, Showing.stillRead([], [row])];
        const look = lookOf(row?.glyph, row?.hue, row?.graph, row?.note);
        const last = drew[drew.length - 1];
        if (last === undefined || last[0] !== read[0] || last[1] !== read[1] || last[3] !== look)
            drew.push(read.concat([Date.now(), look]));
        const ready = places.watched.health;
        if (read[1] && !waits.top && apart === "")
            root.apart = String(ready.thing(ready.served(waits.key), waits.key, {})?.side);
    }
    // Each side it drew in turn, and whether any was one kept while its own waited.
    function sides() {
        return [drew.map(one => one[0]).filter((side, at, all) => side !== all[at - 1]),
            drew.some(one => one[1])];
    }
    // Each look it wore in turn, and each it wore while its side waited.
    function looks() {
        const turns = all => all.filter((look, at) => look !== all[at - 1]);
        return [turns(drew.map(one => one[3])),
            turns(drew.filter(one => one[1]).map(one => one[3]))];
    }
    // The row's place watched no more, the launcher shut for the top and Health left for
    // the machine's page, and watched again once its watch has ended, a case then waiting
    // on `next`.
    property string afterAgain: ""
    function stoodAt(steps) {
        return [{ row: { key: "collection:agents" } }].concat(waits.top ? [] : steps);
    }
    function again(next) {
        drew.splice(0);
        root.afterAgain = next;
        root.waiting = `its watch ended, for ${next}`;
        theLauncher.open = !waits.top;
        theLauncher.held = stoodAt([{ row: places.stepping("machine/heron") }]);
    }
    function watchedAgain() {
        if (watching().includes(watchOf))
            return;
        root.waiting = root.afterAgain;
        theLauncher.open = true;
        theLauncher.held = stoodAt([{ row: named(places.rows(), "Health") }]);
    }

    // The row has drawn a count. The next watch of its place says it unread in its whole
    // answer and its count in a telling straight after.
    function figureFirst() {
        if (drew[drew.length - 1]?.[0] !== "257")
            return;
        saidAt[waits.key] = ["\u2026", "19+"];
        again("the figure, soon after the mark");
    }

    // The count the row last drew stands through the mark, which is never drawn. The next
    // watch says the mark and no count after it.
    function figureSoon() {
        if (drew[drew.length - 1]?.[0] !== "19+")
            return;
        Expect.same(`${waits.as} keeps the side it last drew through an unread first answer,`
            + " and its figure is drawn as if first, the mark never",
            sides(), [["257", "19+"], true]);
        Expect.same(`and ${waits.as} wears its mark, hue, graph and note throughout, the unread`
            + " row's never drawn", looks(), [[lookServed()], [lookServed()]]);
        saidAt[waits.key] = ["\u2026", ""];
        again("the mark, no figure come");
    }

    // With no figure come the mark is drawn once the wait is over, and the figure of the
    // last watch stands no longer. The wait is 120 ms from the watch's first answer; what
    // is held here is short of it by what a slow turn could put between the two reads.
    // The row is then served as the seam has it, the next row's cases begun, and after
    // the last the launcher is shut as it was found.
    readonly property int waited: 100
    function markStands() {
        if (drew[drew.length - 1]?.[0] !== "\u2026")
            return;
        Expect.same(`with no figure the last of ${waits.as} stands for the wait, then the mark`
            + " does", sides(), [["19+", "\u2026"], true]);
        Expect.same(`and ${waits.as} wears what it wore for the wait, then the unread row's`
            + " whole", looks(), [[lookServed(), lookUnread], [lookServed()]]);
        const kept = drew.find(one => one[1])[2];
        const marked = drew[drew.length - 1][2];
        Expect.expect("and the mark is drawn no sooner than the wait",
            marked - kept >= root.waited, `${marked - kept} ms after the side kept`);
        if (waits.lent) {
            const read = named(places.rowsOf("health"), waits.name);
            const asked = lends.slice(root.lentBefore);
            Expect.expect("and the row read was the launcher's own, asked for in these cases",
                asked.includes("{\"own\":\"spec\"}") && read.key === root.spec.key,
                `${read.key}, lent ${asked}`);
        }
        delete saidAt[waits.key];
        if (waiter + 1 < waiters.length) {
            waitBegins(waiter + 1);
            return;
        }
        Expect.same("a row a place makes apart from the list while the list's own waits says"
            + " its side as served", root.apart, "\u2026");
        root.waiter = -1;
        root.waitsHeld = true;
        root.waiting = "the shut watch";
        theLauncher.open = false;
    }

    // What the shell watches now, each as its kinds and place, and each
    // other thing it asked.
    property var watches: []
    // Each watch of a place as it was asked, in turn, one asked again said again.
    readonly property var watchesAsked: []
    // And each as it was asked, whole.
    readonly property var watchAsks: []
    // The keys each place's line watches ahead now, by its place: its drawers served apart.
    readonly property var keyed: ({})
    property var said: []
    // A place whose watch is asked and never answered, as one whose answer is still being
    // made: the daemon answers one after another (D6X6P1, 82066097).
    property string keptBack: ""
    function watching() {
        return watches.slice().sort();
    }
    function asked(ask, address) {
        return said.some(one => one.ask === ask && one.address === address);
    }
    // Each `shown` asked, in turn: the place and the drawer it named, null for one left
    // out; and whether the last asked named this pair.
    function shownSaid() {
        return said.filter(one => one.ask === "shown")
            .map(one => [one.place ?? null, one.drawer ?? null]);
    }
    function shownIs(pair) {
        return JSON.stringify(shownSaid().slice(-1)[0] ?? []) === JSON.stringify(pair);
    }
    // The line each place's watch was asked on, and a change told on it as the daemon
    // tells one: the records of `keys` as they're now said.
    readonly property var linesBy: ({})
    function tellTo(place, keys) {
        linesBy[place].write(`${JSON.stringify({ changed: keys.map(key => saying(key)) })}\n`);
        linesBy[place].flush();
    }

    // A stand-in for the agents daemon, speaking the daemon interface:
    // hello, a watch of one place answered whole with the seam's records
    // of it, the drawers a row names by their keys, and Cells' search.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: line

            property string watched: ""
            // The place it last watched, kept once that watch is let go.
            property string place: ""

            function unwatched() {
                if (line.watched !== "")
                    root.watches = root.watches.filter(one => one !== line.watched);
                line.watched = "";
            }

            parser: SplitParser {
                onRead: read => {
                    const ask = JSON.parse(read);
                    let answer = { id: ask.id, ok: true };
                    if (ask.id === "ahead")
                        root.keyed[line.place] = ask.ask === "watch" ? ask.keys : [];
                    if (ask.ask === "hello") {
                        answer = { id: ask.id, version: 1, domain: "agents", state: "running" };
                    } else if (ask.ask === "watch" && ask.keys) {
                        answer = { id: ask.id, records: root.records.concat([root.wreckDrawer])
                                .filter(one => ask.keys.includes(one.key)) };
                    } else if (ask.ask === "watch") {
                        line.unwatched();
                        line.place = ask.place;
                        root.linesBy[ask.place] = line;
                        line.watched = `${ask.kind.join("+")} of ${ask.place}`
                            + (ask.every ? `, every ${ask.every}` : "");
                        root.watches = root.watches.concat([line.watched]);
                        root.watchesAsked.push(line.watched);
                        root.watchAsks.push(ask);
                        answer = { id: ask.id, records: root.records.filter(one => ask.kind
                                .includes(one.kind) && (one.kind === "row"
                                    ? one.row.place === ask.place
                                    : one.key === `${one.kind}:${ask.place}`))
                                .map(root.headed).map(one => one.key in root.saidAt
                                    ? root.saying(one.key) : one) };
                    } else if (ask.ask === "unwatch" && ask.id === "all") {
                        line.unwatched();
                    } else if (ask.ask === "named") {
                        // The seam's A Network by Its Name: one the node says, one it
                        // doesn't, and one asked before it has said any.
                        answer = ask.network === "ties.reef02"
                            ? { id: ask.id, network: ask.network, place: "network/ties.reef02" }
                            : ask.network === "too.soon"
                            ? { id: ask.id, network: ask.network, error: { code: "unread" } }
                            : { id: ask.id, network: null };
                    } else if (ask.ask === "search") {
                        const found = root.records.filter(one => one.kind === "row"
                            && one.row.place === ask.place && one.row.kind === "cell"
                            && one.row.name.toLowerCase().includes(ask.words))
                            .concat([root.wreck]);
                        const rows = {};
                        for (const one of found)
                            rows[one.key] = one.row;
                        answer = { id: ask.id, keys: found.map(one => one.key), rows: rows,
                            found: found.length, grade: 0, words: ask.words };
                    } else {
                        root.said = root.said.concat([ask]);
                    }
                    if (ask.ask === "let-them-start" && root.refusing !== "")
                        answer = { id: ask.id, error: Object.assign({ code: "unstarted",
                                message: "node: refused" },
                                root.refusing === "said" ? { said: root.nodeRefused } : {}) };
                    if (ask.ask === "watch" && !ask.keys && ask.place === root.keptBack)
                        return;
                    line.write(`${JSON.stringify(answer)}\n`);
                    const after = ask.ask === "watch" ? root.toldAfter(ask) : [];
                    if (after.length > 0)
                        line.write(`${JSON.stringify({ changed: after })}\n`);
                    line.flush();
                }
            }
        }
    }

    // The launcher as the places read it: open, holding the steps entered,
    // walking to where a door leads by the ids it's given.
    QtObject {
        id: theLauncher

        property bool open: true
        property string typed: ""
        property var answer: null
        property var held: []
        property var matches: []
        property var placed: []
        property var tagsBack: []
        property var walked: null
        property var selected: null
        // The row the selection has rested on, null while it moves (Launcher.qml).
        property var restsOn: null
        // Whether a listing only says again what's there, and in the place's own order.
        property bool steadying: false
        property bool ordering: false
        // Where a key was pressed, as the launcher keeps a place left.
        property var left: "where it was pressed"
        // His own Return, until a case walks it from outside (Sprouting.fromJoel).
        property bool cataloguing: false
        property bool walking: false
        // What he is told as he next opens it, of an act that wasn't sent.
        property var told: []

        function toldNot(name, act, why) {
            told = told.concat([[name, act]]);
        }

        // The rows held drawn as an act says they become, and each taken back, with why.
        property var became: []
        property var notBecome: []

        function becomesAll(from, holds, said) {
            became = became.concat([holds.map(one => one.key)]);
        }

        function becameNot(key, why, asked) {
            notBecome = notBecome.concat([[key, why]]);
        }

        function enter(row) {
            held = held.concat([{ row: row }]);
        }

        function back() {
            held = held.slice(0, -1);
        }

        // What the command line was given to say, and whether as a failure.
        property var commandSaid: []

        function commandSay(words, failed) {
            commandSaid = commandSaid.concat([[words, failed]]);
        }

        // Each source that said the place the step shows is asked for anew.
        property var placesAsked: []

        function placeAsked(source) {
            placesAsked = placesAsked.concat([source.settings.name]);
        }

        // No frame is drawn here, so what waits on one runs at once, but where a case draws
        // each frame itself (`framing`), as the one that paces a cell's acts made ahead.
        property bool framing: false
        readonly property var framed: []
        function afterFrame(then) {
            if (framing)
                framed.push(then);
            else
                then();
        }
        function frame() {
            for (const then of framed.splice(0))
                then();
        }

        function oneJump(walk) {
            walk();
        }

        // Where a walk stops: "short" on its trail's end, short of the row
        // it names as its end, as one whose page has gone does; "still"
        // on the steps he pressed it from; and nowhere, by default.
        property string stops: ""

        function walkTo(spot) {
            walked = spot;
            if (stops === "still")
                return;
            held = spot.trail.map(id => ({ row: { key: id } }));
            if (spot.onto && stops === "")
                enter(spot.onto);
        }

        function steadyId(row) {
            return row.key;
        }

        function placeLeft() {
            return left;
        }
    }

    // Agents' provider, stood in: it makes rows as every place's are, makes
    // Go To, Talk and an answer itself, and lends its own Landed.
    Launcher.Provider {
        id: theAgents

        launcher: theLauncher
        settings: ({ name: "agents" })
        onFoundMore: root.foundMore += 1
    }
    property int foundMore: 0
    property var made: []
    property var lends: []
    readonly property var landed: theAgents.member({
        key: "agents:landed",
        name: "Landed",
        glyph: Theme.glyph.agent,
        verbs: () => [theAgents.thing({ key: "landing", name: "A Landing" })]
    })

    // The launcher's own row for Spec, lent in the stead of Health's only while a case has
    // it so, so every other case reads that row as served.
    readonly property var spec: theAgents.member({
        key: "agents:spec",
        name: "Spec",
        glyph: Theme.glyph.agent,
        verbs: () => [theAgents.thing({ key: "breach", name: "A Breach" })]
    })

    // Code's row for a repository, made again as the repository moves.
    property var repository: theAgents.member({
        key: "code:kelp",
        name: "joel/kelp",
        verbs: () => [theAgents.thing({ key: "pull", name: "Pull" })]
    })

    // AI Spend's row for the plan's budget, which it holds none of until a case has it so:
    // while the screen is shared Spend reads its quiet place, which holds no budget.
    property var budget: null
    // AI Spend's own row, whole, which the launcher holds none of until Spend is known: none
    // until a case has it so.
    property var spend: null
    // The collection the places are given for AI Spend, none until the top is read: Agents
    // is made before the launcher holds its sources, so each comes after the asking.
    property var lender: null
    // The talks Agents lists under a closed orchestrator, which it holds none of until a
    // case has it so.
    property var talks: []

    // Reopen, which the daemon serves on no row: Agents leads an ended cell with it, and
    // the row that reopens them all with the act its `held` names.
    readonly property string reopens: "verb:agents:to-reopen:one"
    readonly property string reopensAll: "verb:agents:to-reopen:all"

    function own(key, one, row) {
        if (!["verb:agent:switch", "verb:agent:talk", "verb:agent:answer", root.reopens,
            root.reopensAll, "agents:pause-all", "verb:machines:start", "verb:machines:update"].includes(one.key))
            return null;
        root.made.push(`${one.key} ${one.ask?.address ?? row?.held?.address ?? ""}`);
        return theAgents.thing({ key: one.key, name: one.key, stays: true, run: () => {} });
    }

    // What Agents does of an act a newer daemon serves that the shell has no words for
    // (SessionRow.js's worded, held by tests/session-row.qml): the act left out, an act's
    // own row no row, and a row whose Return it was saying so.
    property string unsaid: ""
    function worded(row) {
        const acts = row.acts ?? [];
        if (root.unsaid === "" || !acts.some(one => one.key === root.unsaid))
            return row;
        if (row.kind === "act")
            return null;
        return Object.assign({}, row, {
            acts: acts.filter(one => one.key !== root.unsaid),
            unreturned: acts[0].key === root.unsaid
        });
    }

    Launcher.MyceliumPlaces {
        id: places

        maker: theAgents
        open: theLauncher.open
        actMade: (ready, key, one, row) => root.own(key, one, row)
        lent: ours => {
            root.lends.push(JSON.stringify(ours));
            return ours.own === "landed" ? root.landed
                : ours.own === "spec" && root.waits?.lent === true ? root.spec
                : ours.repository === "github:joel/kelp" ? root.repository
                : ours.budget === "plan" ? root.budget
                : ours.collection === "spend" && ours.budget === undefined ? root.spend : null;
        }
        lenderOf: name => name === "spend" ? root.lender : null
        under: row => row.held?.closed ? { rows: acts => acts.concat(root.talks),
                none: () => root.talks.length === 0 } : null
        leads: row => row.held?.act === root.reopensAll
            ? { key: root.reopensAll, ask: { ask: "reopen" } }
            : row.held?.standing !== "ended" ? null : { key: root.reopens, ask: { ask: "reopen", session: row.held.session } }
        worded: row => root.worded(row)
        stepSaid: line => root.steps.push(line)
    }
    // What the shell's report was told of steps, in order: each as it first showed a
    // place, and each place watched ahead as it answered.
    readonly property var steps: []
    function stepsTold() {
        return steps.filter(line => line.startsWith("launcher: a step into ")).length;
    }
    function stepsInto(place) {
        const told = "launcher: a step into ";
        return steps.filter(line => line.startsWith(`${told}${place} of agents: `))
            .map(line => line.slice(line.indexOf(" its rows were ") + 1));
    }

    // AI Spend, stood in: the collection that holds a budget's place, which says its things
    // changed as the launcher's does, and whose served rows say each change they hear
    // (ReadyRows.qml's heard).
    QtObject {
        id: theSpend

        signal changed
        readonly property QtObject served: spendRows
    }
    QtObject {
        id: spendRows

        signal heard(var changed, var gone)
    }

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
                root.next();
            } catch (error) {
                root.waiting = "a failure";
                Expect.fail(error.message);
            }
        }
    }
    function next() {
        if (waitNext())
            return;
        if (waiting === "the top")
            top();
        else if (waiting === "Cells rested on, holding nothing")
            cellsRested();
        else if (waiting === "Cells left, holding nothing")
            cellsLeft();
        else if (waiting === "a step never answered")
            steppedUnanswered();
        else if (waiting.startsWith("Cells' rows"))
            cells();
        else if (waiting === "the page's rows")
            page();
        else if (waiting === "the door's rows")
            door();
        else if (waiting === "the search's answer")
            search();
        else if (waiting === "the found cell's drawer")
            foundDrawer();
        else if (waiting === "the cell found apart")
            foundApart();
        else if (waiting === "the ended's rows")
            ended();
        else if (waiting === "Health's rows")
            health();
        else if (waiting === "the machine's page")
            machine();
        else if (waiting === "Networks, opened again")
            openedAgain();
        else if (waiting === "the shut watch")
            shut();
        else if (waiting === "a row only passed")
            passed();
        else if (waiting === "opened, nothing rested on")
            openedMoving();
        else if (waiting === "asked ahead, its answer kept back")
            aheadKept();
        else if (waiting === "a step past an answer kept back")
            steppedPast();
        else if (waiting === "rested on, then shut")
            restedThenShut();
        else if (waiting === "a second row rested on")
            restedNext();
        else if (waiting === "rows rested on in turn")
            restedInTurn();
        else if (waiting === "a place rested on")
            restedOn();
        else if (waiting === "the step, well after its answer")
            steppedLate();
        else if (waiting === "nothing told after the step")
            steppedQuiet();
        else if (waiting === "a count told to a place held")
            counted();
        else if (waiting === "a place left, its count kept")
            leftCounted();
        else if (waiting === "a watch answered as its rows were kept")
            sameAnswered();
        else if (waiting === "a row gone unread long after its answer")
            unreadLate();
        else if (waiting === "Health, its budget wanting")
            budgetWanting();
        else if (waiting === "a collection saying its things changed")
            budgetCame();
        else if (waiting === "a collection's rows heard")
            spendHeard();
        else if (waiting === "a closed orchestrator with nothing under it")
            mooredBare();
        else if (waiting === "a closed orchestrator served no more")
            mooredGone();
        else if (waiting === "a lift refused")
            liftRefused();
        else if (waiting === "shut on a row")
            shutOn();
        else if (waiting === "rested on at home")
            restedAtHome();
        else if (waiting === "opened on a row")
            openedOn();
        else
            nextShown();
    }
    function nextShown() {
        if (waiting === "the drawer rested on, said")
            shownRested();
        else if (waiting === "a selection moving")
            shownMoving();
        else if (waiting === "a rest there and back")
            shownThere();
        else if (waiting === "the next drawer rested on")
            shownNext();
        else if (waiting === "a step back, said")
            shownBack();
        else if (waiting === "a part rested on, said")
            shownPart();
        else if (waiting === "shut, said")
            shownShut();
        else if (waiting === "rested on while shut")
            shownHome();
        else if (waiting === "a drawer out at home")
            shownAlone();
        else if (waiting === "a new connection")
            shownAgain();
        else if (waiting === "a lens's rows")
            lensAsked();
        else if (waiting === "a lens filtered and ordered")
            lensFiltered();
        else if (waiting === "a lens filtered to nothing")
            lensEmptied();
    }

    function named(rows, name) {
        return rows.find(row => row.name === name) ?? null;
    }
    function names(rows) {
        return rows.map(row => row.name);
    }

    property var cellsRow: null
    property var tide: null
    property var network: null

    // The top as served: eight parts in the daemon's order, one of the
    // launcher's own standing as the row Agents lends, saying what the
    // daemon serves of it; and Home's record beside them.
    function top() {
        const rows = places.rows();
        if (!places.served || rows.length < 8 || places.summary === null)
            return;
        root.lender = theSpend;
        Expect.same("the top's eight parts, in the daemon's order", names(rows), ["Cells",
            "Networks", "Machines", "AI Spend", "Footprint", "Health", "Landed", "Start New Work"]);
        Expect.same("their names are read from the daemon's records, as Home lists them",
            places.names(), names(rows));
        Expect.same("only the top and Home's record are watched, unpaced while it's open",
            watching(), ["row+head of mycelium", "summary of mycelium"]);
        const cells = rows[0];
        Expect.same("a part says what the daemon serves of it", [cells.side, cells.graph?.shape],
            ["2 need you \u00b7 3 moving \u00b7 12", "strip"]);
        Expect.same("a part steps to its place, held as things, unread until its rows come",
            [cells.watches, cells.nested, cells.verbs().length, cells.empty],
            ["cells", true, 0, "\u2026"]);
        const landed = named(rows, "Landed");
        Expect.same("Landed is Agents' own row, saying what the daemon serves of it",
            [landed.key, landed.side, landed.graph?.shape, names(landed.verbs())],
            ["agents:landed", "3 today", "spark", ["A Landing"]]);
        Expect.same("wearing the mark its part is served with, not its own row's",
            [landed.glyph, landed.hue], [Theme.glyph.done, "program"]);
        Expect.expect("a place of the launcher's is asked of Agents by what holds it",
            lends.includes("{\"collection\":\"spend\"}") && lends.includes("{\"own\":\"start\"}"),
            lends.join(" "));
        const spend = named(rows, "AI Spend");
        Expect.same("one the launcher holds no row for stands as served and steps nowhere",
            [spend.side, spend.watches === undefined, !spend.verbs],
            ["$612 today \u00b7 as usual \u00b7 Week 84%", true, true]);
        // Start New Work is served its step alone and this launcher lends no row for it,
        // so it's left with no act: a line, as any served row with none is, where it alone
        // wore its hue and Return on it shut the launcher.
        const start = named(rows, "Start New Work");
        Expect.same("one it holds no row for, left with no act, is a line whose Return holds"
            + " still", [start.idle, start.still, start.stillWhy, typeof start.run, !start.verbs],
            [true, true, "nothing more here", "undefined", true]);
        // AI Spend is left with its drawer's step, which the launcher steps into from no
        // row, so it has no act either; its drawer still shows beside it.
        Expect.same("one left with its drawer's step alone is a line too, its drawer kept",
            [spend.idle, spend.still, typeof spend.drawer], [true, true, "function"]);
        Expect.same("a row with no act and rows under it is no line",
            [places.lineOf(null, { verbs: () => [] }), places.lineOf(null, {}).idle], [{}, true]);
        Expect.same("Home's record, as the daemon says it",
            [places.summary.said, places.summary.waits, places.summary.side.length],
            ["1 answer \u00b7 3 of 12 moving \u00b7 $214 today", true, 3]);
        const lays = places.homeLays("Agents");
        const drawer = lays.drawer();
        Expect.same("Home's row says its side as items, each giving way by what it keeps",
            places.homeItems().map(item => [item.said, item.keep]),
            [["1 answer", 3], ["3 of 12 moving", 1], ["$214 today", 2]]);
        Expect.same("and wears its strip and the waiting mark while a cell needs him",
            [lays.graph?.shape, lays.glyph === Theme.glyph.waitsOnJoel], ["strip", true]);
        Expect.same("its drawer is titled by its row, with the facts served and no eyebrow",
            [drawer.title, drawer.facts.length, drawer.eyebrow ?? ""], ["Agents", 8, ""]);
        Expect.same("it holds the act the daemon serves it, the map",
            lays.operands().map(row => row.wordsId ?? row.key), ["verb:agent:map"]);
        theLauncher.held = [{ row: { key: "collection:agents", from: theAgents,
            opens: "agents" } }];
        Expect.same("Agents itself says its own headline's side while the node is away",
            places.headSaid, "tide not answering \u00b7 12 min");
        root.away = false;
        root.cellsRow = cells;
        // Before any step into Cells or search, the selection rests on its row, its answer
        // still being made.
        root.keptBack = "cells";
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        theLauncher.selected = cells;
        theLauncher.restsOn = cells;
        root.restedAt = Date.now();
        root.waiting = "Cells rested on, holding nothing";
    }

    // Cells holds nothing until its first step or search, so a rest on its row watches it
    // ahead as it does any place. Then the rest moves to a row that steps nowhere.
    property var cellsKept: null
    function cellsRested() {
        const asked = watching().includes("row+head of cells");
        if (!asked && Date.now() - restedAt < restWait)
            return;
        root.cellsKept = places.watched.cells;
        Expect.same("Cells, holding nothing before its first step or search, is watched ahead"
            + " from its row", [asked, places.ahead, places.keeps("cells")],
            [true, "cells", false]);
        theLauncher.selected = named(places.rows(), "Landed");
        theLauncher.restsOn = theLauncher.selected;
        root.waiting = "Cells left, holding nothing";
    }

    // The watch moving off Cells lets its watch go at the daemon and keeps Cells itself,
    // though no step ever held it: a cell is found from home by Cells' search, asked on
    // its connection. Let go as any place only watched ahead is, home found no cell until
    // the shell started again. Then he steps into it.
    function cellsLeft() {
        if (watching().includes("row+head of cells"))
            return;
        Expect.same("a rest that moves off Cells, which no step has held and which holds"
            + " nothing, lets go its watch and keeps Cells",
            [places.ahead, places.watched.cells === root.cellsKept,
                places.cells === root.cellsKept, "cells" in places.steppedInto],
            ["", true, true, false]);
        root.keptBack = "";
        theLauncher.restsOn = null;
        theLauncher.selected = null;
        root.waiting = "Cells' rows";
        theLauncher.framing = true;
        theLauncher.enter(root.cellsRow);
    }

    // A cell's acts are made ahead a few cells a frame, so a step into a lens of fifty makes
    // none of their five hundred rows in the frame that follows it, and only for a place he
    // holds. Every cell here serves Talk, made by nothing but its acts, The Void's apart.
    function paced() {
        const talks = () => made.filter(one => one.startsWith("verb:agent:talk ")).length;
        const early = talks();
        const each = [];
        const drawn = () => {
            theLauncher.frame();
            each.push(talks() - early);
        };
        const held = theLauncher.held;
        places.actsEachFrame = 2;
        drawn();
        theLauncher.held = [held[0]];
        drawn();
        theLauncher.held = held;
        // Bounded, so acts that asked a frame for ever would fail here and not hang.
        const most = 12;
        while (theLauncher.framed.length > 0 && each.length < most)
            drawn();
        Expect.same("a frame makes two cells' acts, none while Cells isn't held, and the "
            + "seven take four frames", each, [2, 2, 4, 6, 7]);
        theLauncher.framing = false;
    }

    // Cells, watched once its step is held: its cells, then the counts.
    // A cell's Return is what Agents makes of its first act, its other
    // acts are in reach of its row, and one Agents doesn't make is sent
    // as served.
    function cells() {
        const rows = root.cellsRow.verbs();
        if (rows.length < 14)
            return;
        if (theLauncher.framing) {
            if (theLauncher.framed.length === 0) {
                root.waiting = "Cells' rows, a frame asked for to make their acts in";
                return;
            }
            paced();
        }
        // A cell's acts are made ahead of the arrow that would land on its row, a turn after
        // the rows of the place held: Talk is no cell's Return here but The Void's, so Tide
        // Tables' is made by nothing but its acts.
        if (!made.includes("verb:agent:talk TIDE01")) {
            root.waiting = "Cells' rows, each cell's acts made ahead of an arrow";
            return;
        }
        Expect.expect("acts made ahead are counted as a telling's, no key's",
            theAgents.tally.told >= 10, theAgents.tally.told);
        const ahead = theAgents.tally.rows;
        Expect.same("Cells is watched once its step is held", watching(),
            ["row+head of cells", "row+head of mycelium", "summary of mycelium"]);
        Expect.same("a headline with no side leaves the field its ask", places.headSaid, "");
        Expect.same("its cells, then the counts, in the daemon's order", names(rows),
            ["Chart the Reef", "Keep the Lamp Lit", "The Void", "Tide Tables", "Kelp Count",
                "Skiff Repairs", "Reef Survey", "Stuck", "Paused", "Moving", "Quiet", "Dormant",
                "Out of Reach", "Ended"]);
        const tide = named(rows, "Tide Tables");
        Expect.same("a cell's Return is Go To, made by Agents from the address served",
            [tide.returns?.key, made.includes("verb:agent:switch TIDE01")],
            ["verb:agent:switch", true]);
        Expect.same("a cell that asks is answered by Return",
            named(rows, "Chart the Reef").returns?.key, "verb:agent:answer");
        Expect.same("The Void's Return talks", named(rows, "The Void").returns?.key,
            "verb:agent:talk");
        Expect.same("a cell steps to its page under its row, and is no door",
            [tide.watches, tide.lands === true], ["cell/TIDE01", false]);
        // What its mark is inked by (Choice.qml's actsToo): muted as every row holding more
        // is, a live cell's read as a paused one's but for the word at its right.
        const stuck = named(rows, "Stuck");
        Expect.same("a cell's row acts by Return and holds its page, where a lens only holds",
            [tide.returnsFirst, tide.nested, stuck.returnsFirst, stuck.nested],
            [true, true, undefined, true]);
        Expect.same("a cell's acts, in reach of its row in the order served",
            tide.operands().map(row => row.wordsId ?? row.key),
            ["verb:agent:switch", "verb:agent:talk", "verb:more",
                "verb:agent:favourite", "verb:agent:map", "verb:agent:pause", "verb:agent:carry",
                "verb:agent:stop", "verb:copy"]);
        const said = keys => keys.map((key, at) => ({
            name: Words.name(key, key === "verb:agent:favourite" ? "favourite" : ""),
            key: at === 0 ? "\u21b5" : ""
        }));
        Expect.same("its drawer names them by their words, Return's first, and no step",
            tide.drawerActs(), said(["verb:agent:switch", "verb:agent:talk",
                "verb:agent:favourite", "verb:agent:map", "verb:agent:pause",
                "verb:agent:carry", "verb:agent:stop", "verb:copy"]));
        Expect.same("one asking leads its drawer's acts with the answer Return gives",
            named(rows, "Chart the Reef").drawerActs().slice(0, 2),
            said(["verb:agent:answer", "verb:agent:switch"]));
        Expect.same("which landing on its row makes none of, made ahead as they were",
            theAgents.tally.rows - ahead, 0);
        // A row is made again of the row served before as its drawer comes, which an arrow
        // beside it asks for: its acts made again were owed in the path of that arrow's
        // next key, which paid for them. Its row is made, and its Return with it.
        const servedBy = Object.keys(places.cells.made)
            .find(key => places.cells.made[key] === tide);
        const acts = tide.operands();
        places.cells.letGo([servedBy]);
        const again = named(root.cellsRow.verbs(), "Tide Tables");
        Expect.same("a row made again of the row served before keeps the acts it had",
            [again !== tide, again.operands().every((row, at) => row === acts[at]),
                theAgents.tally.rows - ahead], [true, true, 2]);
        Expect.same("a count steps to its lens", named(rows, "Moving").watches,
            "lens/standing/moving");
        Expect.same("the catalogue lists Cells whole and a lens only as a place",
            [root.cellsRow.whole, named(rows, "Moving").list, tide.whole ?? tide.list], [true, true,
                undefined]);
        tide.operands().find(row => row.wordsId === "verb:agent:pause").run();
        places.went("TIDE01");
        root.tide = tide;
        root.waiting = "the page's rows";
        theLauncher.enter(tide);
    }

    // A cell's page: its parts, names and acts. A cell, a network and a
    // machine on it are doors; a place of the launcher's is the row lent,
    // and one it holds none for copies and steps nowhere.
    function page() {
        const rows = root.tide.verbs();
        if (rows.length < 19 || !asked("pause", "TIDE01") || !asked("went", "TIDE01"))
            return;
        Expect.expect("an act Agents doesn't make is sent as served, and he went is said",
            asked("pause", "TIDE01") && asked("went", "TIDE01"), JSON.stringify(said));
        Expect.same("the page is watched while it's held", watching(), [
            "row+head of cell/TIDE01", "row+head of cells", "row+head of mycelium",
            "summary of mycelium"]);
        Expect.same("its parts, its names and its acts, in the daemon's order", names(rows),
            ["Standing", "Work", "Cells", "Networks", "Machine", "AI Spend", "Footprint",
                "Landed", "Address", "Hypha Id", "Session", "Folder", "Go To", "Talk", "Favourite",
                "Map", "Pause", "Carry Home", "Stop"]);
        const inside = named(named(rows, "Cells").verbs(), "Reef Survey");
        Expect.same("a cell on another's page is a door, its Return still Go To",
            [inside.lands, inside.watches, inside.returns?.key, inside.returnsFirst],
            [true, "cell/REEF02", "verb:agent:switch", true]);
        const network = named(named(rows, "Networks").verbs(), "Reef Survey");
        Expect.same("a network on it is a door, Return going through it",
            [network.lands, network.watches, network.returns?.verb, network.returnsFirst],
            [true, "network/ties.reef02", "more", undefined]);
        Expect.same("its machine is a door", named(rows, "Machine").lands, true);
        Expect.same("an act's row does what Agents makes of it",
            named(rows, "Go To").returns?.key, "verb:agent:switch");
        Expect.same("Landed on a page is Agents' own too", named(rows, "Landed").key,
            "agents:landed");
        // The spend watch says a cell's own spend, so the page serves no figure that
        // nothing reads: Its Own copies as any figure read does, and Return on it is
        // held by nothing. A row left with no act is a line at the top (Start New Work
        // and AI Spend there), by the one rule for a page's rows and the top's.
        const spend = named(rows, "AI Spend");
        const own = named(spend.verbs(), "Its Own");
        Expect.same("a figure the spend watch says is no line, nor is the part holding it",
            [own?.name, own?.idle, own?.still, own?.stillWhy, spend.idle, spend.still],
            ["Its Own", undefined, undefined, undefined, undefined, undefined]);
        const quest = named(named(rows, "Work").verbs(), "Hypha");
        Expect.same("a figure whose place the launcher holds none for copies, so it's no line",
            [quest.figure, quest.watches === undefined, quest.idle, quest.still],
            [true, true, undefined, undefined]);
        const repository = named(named(rows, "Work").verbs(), "Repository");
        Expect.same("one the launcher holds stands as served and steps into its own row's",
            [repository.key.startsWith("code:"), repository.side, names(repository.verbs())],
            [false, "kelp", ["Pull"]]);
        root.repository = theAgents.member({
            key: "code:kelp",
            name: "joel/kelp",
            verbs: () => [theAgents.thing({ key: "fetch", name: "Fetch" })]
        });
        Expect.same("read as it's asked for, so that row made again is the one stepped into",
            names(repository.verbs()), ["Fetch"]);
        // Pause on its page, and a Return more while the page still offers it: counted at
        // the end, once every ask sent has been heard.
        const pause = named(rows, "Pause");
        pause.run();
        pause.run();
        // Stop, as a walk from outside asks it: sent as served, saying no key of his.
        theLauncher.walking = true;
        named(rows, "Stop").run();
        theLauncher.walking = false;
        root.network = network;
        root.waiting = "the door's rows";
        root.went = network.run();
    }
    // What the door's own run answered: whether it went.
    property var went: null

    // Through a door: the walk is to that thing's part of the top, its
    // page entered there and offered by the part while it's held, and the
    // place left is watched no more though its rows are kept.
    function door() {
        const page = theLauncher.held[theLauncher.held.length - 1]?.row;
        if (page?.watches !== "network/ties.reef02" || page.verbs().length < 10)
            return;
        Expect.same("a door lands under its thing's part of the top", theLauncher.walked?.trail,
            ["collection:agents", "row:mycelium:networks"]);
        Expect.same("the walk ends in the page itself, so the launcher goes on from the steps "
            + "he stands on and lists no part on the way; and the door answers that it "
            + "went, where one whose row is served no more answers that it stayed",
            [theLauncher.walked?.onto === page, root.went,
                places.door({ served: () => null }, "row:gone", "network/gone", false)],
            [true, true, false]);
        Expect.same("its page is watched, and the place left is not", watching(),
            ["row+head of mycelium", "row+head of network/ties.reef02",
            "summary of mycelium"]);
        Expect.expect("the part offers the page while it's held, so its step is made again",
            places.rowsOf("networks").some(row => row.key === page.key),
            names(places.rowsOf("networks")));
        Expect.expect("the rows of the place left are kept", places.rowsOf("cell/TIDE01").length
            > 0, "none");
        Expect.same("Tab and Ctrl+] keep where they left themselves", theLauncher.tagsBack.length,
            0);
        // A walk from outside into this page's Cells, spelled as Agents spells it, gives
        // way to the part the daemon serves under the same key: a key spelled another
        // way would list Cells twice, the walk landing on the row it made.
        const cells = Mycelium.networkCells("ties.reef02");
        const walkedTo = places.partWalk(cells.page, cells.to, { key: cells.key, name: "Cells" });
        const listed = places.rowsOf(cells.page).filter(row => row.name === "Cells");
        Expect.same("a walk into a part its page serves lists it once, as the served row",
            [cells.page, listed.map(row => [row.key, row.watches]), listed[0] === walkedTo],
            ["network/ties.reef02", [[cells.key, cells.to]], false]);
        root.network.returns.run();
        Expect.same("Return through a door keeps where it was pressed",
            theLauncher.tagsBack.map(one => one.here), ["where it was pressed"]);
        theLauncher.held = [];
        Expect.same("left, the part offers its page no more", places.rowsOf("networks"), []);
        root.waiting = "the search's answer";
        Expect.same("a search is asked of the daemon and waited on",
            [places.search("reef").rows.length, places.awaits("reef")], [0, true]);
    }

    // A search is the daemon's: what it found in its order, a cell no
    // watch serves made from the row that came with it.
    function search() {
        if (foundMore < 1)
            return;
        // Home lists one row of what's found, so one is made for it: the best, which the
        // watch serves here and so is made already, or the one picked before for what's
        // typed, as the launcher's own gathering puts it first.
        const early = theAgents.tally.rows;
        const home = places.search("reef", {});
        Expect.same("at home the best found alone is listed, with how many more, no row made",
            [names(home.rows), home.more, home.grade, theAgents.tally.rows - early],
            [["Chart the Reef"], 2, 0, 0]);
        const picked = places.cells.foundMadeAs(places.cells.found, "row:cells:cell:WRCK01");
        Expect.same("with the keys of all it found, which its picks are counted among, no row made",
            [home.keys().length, home.keys().includes(picked), theAgents.tally.rows - early],
            [3, true, 0]);
        const learned = places.search("reef", { [picked]: { weight: 1 } });
        Expect.same("one picked before for what's typed takes its place, the one row made",
            [names(learned.rows), learned.more, learned.rows[0].key === picked,
                theAgents.tally.rows - early], [["Reef Wreck"], 2, true, 1]);
        Expect.same("and a step into it lists all that was found", names(home.whole()),
            ["Chart the Reef", "Reef Survey", "Reef Wreck"]);
        const found = places.search("reef");
        Expect.same("what the daemon found, in its order, a cell no watch serves among them",
            [names(found.rows), found.grade],
            [["Chart the Reef", "Reef Survey", "Reef Wreck"], 0]);
        const wreck = named(found.rows, "Reef Wreck");
        Expect.same("a cell found is a door to its page, its Return what its row's was",
            [wreck.lands, wreck.watches, wreck.returns === undefined,
                named(found.rows, "Reef Survey").returns?.key],
            [true, "cell/WRCK01", true, "verb:agent:switch"]);
        const survey = named(found.rows, "Reef Survey");
        Expect.same("found, it carries how it stands, which home leads a found row's right with",
            [survey.belongs, survey.belongs.startsWith("moving")], [survey.side, true]);
        Expect.expect("found again, it is the row it was",
            named(places.search("reef").rows, "Reef Wreck") === wreck, "another");
        // The next letters' answer is out: the last found that hold them all stand for it,
        // said so, which is what home gives the answer's place by (Awaited.js's stoodTakes).
        const stood = places.search("reef w");
        Expect.same("while more letters' answer is out, the last found that hold them stand for it",
            [names(stood.rows), stood.stands, stood.rows[0] === wreck, places.awaits("reef w")],
            [["Reef Wreck"], true, true, true]);
        const stoodHome = places.search("reef w", {});
        Expect.same("at home the first of them that holds the letters stands, the rest counted",
            [names(stoodHome.rows), stoodHome.stands, stoodHome.more, stoodHome.keys()],
            [["Reef Wreck"], true, 0, [wreck.key]]);
        const stoodIn = places.stoodIn;
        Expect.same("and the answer had, as it is again for the letters before, stands for none",
            places.search("reef").stands, undefined);
        // Only what stood for an answer gives it its place: an answer to words already
        // answered is said in place, where it was listed again in the daemon's order
        // under his cursor. A listing that only says again what's there puts the answer
        // under what stood for it, so that still stands until it's listed in its order.
        const answered = places.stoodIn;
        places.search("reef w");
        theLauncher.steadying = true;
        places.search("reef");
        const inPlace = places.stoodIn;
        theLauncher.ordering = true;
        places.search("reef");
        theLauncher.steadying = false;
        theLauncher.ordering = false;
        Expect.same("what's listed stands for an answer only until the answer is listed in "
            + "its own order, never by one said in place",
            [stoodIn, answered, inPlace, places.stoodIn], [true, false, true, false]);
        Expect.same("no watch serves its drawer, so it has none until it's drawn, which asks",
            [wreck.drawer(), wreck.drawerUnread()], [null, true]);
        theLauncher.selected = wreck;
        root.waiting = "the found cell's drawer";
    }

    // A cell found says its drawer a round trip after it's first drawn, its row made again
    // for it, and names the acts its row serves there, never its steps: its page is the
    // step in, and Return, which leads with its drawer, marks none.
    function foundDrawer() {
        const wreck = named(places.search("reef").rows, "Reef Wreck");
        const drawer = wreck?.drawer() ?? null;
        if (drawer === null)
            return;
        Expect.same("its drawer is the one served for it, naming its row's acts",
            [drawer.title, drawer.acts, wreck.drawerUnread()],
            ["Reef Wreck", [{ name: Words.name("verb:agent:wake"), key: "" }], false]);
        root.waiting = "the cell found apart";
    }

    // Its drawer kept under the selection reads nothing, so the place has nothing to tell
    // Agents of it, and the cell found is held as it stands.
    function foundApart() {
        // A cell found apart from the watch is held by its place though no watch serves
        // it, and named by its key it is let go as a row of the watch is, so it's made
        // again as it's next found: made of its answer alone, one found before its
        // session was heard kept the Return it was made with while its words stayed.
        const stood = named(places.search("reef").rows, "Reef Wreck");
        const apart = "row:cells:cell:WRCK01";
        Expect.same("a place holds a cell found apart from its watch, which serves none of it",
            [places.holds("cells", apart), places.serves("cells", apart),
                places.holds("cells", "row:cells:cell:REEF01"),
                places.holds("cells", "row:cells:cell:NONE01"),
                places.holds("cell/NONE01", apart)], [true, false, true, false, false]);
        Expect.same("named by its key it is let go, and made again as it's next found; a "
            + "place that watches nothing lets none go",
            [places.remadeAt("cell/NONE01", [apart]), places.remadeAt("cells", [apart]),
                named(places.search("reef").rows, "Reef Wreck") !== stood,
                places.remadeAt("cells", [apart])], [0, 1, true, 1]);
        const wreck = named(places.search("reef").rows, "Reef Wreck");
        theLauncher.walked = null;
        theLauncher.left = { typed: "reef" };
        // A walk that stops short of the page having moved him: it stands on a step
        // of the trail, which a walk that kept his steps shares with the way back.
        const offered = key => places.rowsOf("cells").some(row => row.key === key);
        theLauncher.stops = "short";
        theLauncher.tagsBack = [];
        const moved = places.through(wreck, "cells", true);
        const short = theLauncher.held[theLauncher.held.length - 1];
        Expect.same("a walk that stops short of its page having moved him answers that it "
            + "went and keeps where it was pressed, so a way back stands; it marks no step "
            + "with where he came from, and the part he stands in offers no page he never "
            + "reached", [moved, theLauncher.tagsBack.length, short?.row.key, short?.came,
                offered(wreck.key)], [true, 1, "row:mycelium:cells", undefined, false]);
        theLauncher.stops = "still";
        theLauncher.tagsBack = [];
        Expect.same("one that moves him nowhere answers that it stayed and keeps no way back",
            [places.through(wreck, "cells", true), theLauncher.tagsBack.length,
                offered(wreck.key)], [false, 0, false]);
        theLauncher.stops = "";
        Expect.same("and one that reaches it answers that it went", wreck.run(), true);
        // A press that stays under a part that held a door leaves that door standing.
        theLauncher.stops = "still";
        const stray = Object.assign({}, wreck, { key: "cell:STRAY1" });
        Expect.same("a press that stays under a part holding a door he stands on leaves that "
            + "door the part's", [places.through(stray, "cells", false), offered("cell:STRAY1"),
                offered(wreck.key)], [false, false, true]);
        theLauncher.stops = "";
        theLauncher.walked = null;
        wreck.run();
        const landed = theLauncher.held[theLauncher.held.length - 1];
        Expect.same("it lands under Cells, from home as from Agents, and Cells offers it",
            [theLauncher.walked?.trail, landed?.row.key,
                places.rowsOf("cells").some(row => row.key === wreck.key)],
            [["collection:agents", "row:mycelium:cells"], wreck.key, true]);
        Expect.same("a cell found lands too, by a walk that ends in its page",
            [wreck.lands, theLauncher.walked?.onto === landed?.row], [true, true]);
        Expect.same("found by what he typed, its step keeps where he came from for - to go back to",
            landed?.came?.here, { typed: "reef" });
        theLauncher.left = "where it was pressed";
        // The launcher makes a held step again only from a row the step above offers, so a
        // page whose row had left its list, or whose door another had taken the place of,
        // stood as last listed until he stepped out (a council, 2026-12-14).
        const page = Object.assign({ key: "cell:OLDC01" }, places.stepping("cell/OLDC01"));
        const above = [{ row: { key: "collection:agents" } }, { row: root.cellsRow }];
        theLauncher.held = above.concat([{ row: page }]);
        Expect.same("a page he holds is offered by the place he stepped to it from, which "
            + "lists no such row and holds no door to it, and by no other place",
            [places.rowsOf("cells").includes(page),
                places.rowsOf("cell/TIDE01").includes(page)], [true, false]);
        theLauncher.held = above;
        Expect.same("and no longer once he has stepped out of it",
            places.rowsOf("cells").includes(page), false);
        root.endedRow = named(root.cellsRow.verbs(), "Ended");
        root.waiting = "the ended's rows";
        theLauncher.held = [{ row: { key: "collection:agents" } }, { row: root.cellsRow }];
        theLauncher.enter(root.endedRow);
    }

    // The ended: each leads with the act Agents says it leads with, which
    // the daemon doesn't serve, before what the daemon does of it.
    property var endedRow: null
    function ended() {
        const rows = root.endedRow.verbs();
        if (rows.length < 3)
            return;
        Expect.same("the act that reopens them all, the sessions to reopen, then the ended",
            names(rows), ["Reopen Them All", "Winter Moorings", "Old Charts"]);
        const acts = row => row.operands().map(one => one.wordsId ?? one.key);
        Expect.same("the one that reopens them all is the act Agents leads it with, alone",
            [rows[0].returns?.key, rows[0].side, rows[0].watches === undefined],
            [root.reopensAll, "1 session", true]);
        Expect.same("one to reopen leads with Reopen, then what the daemon does of it",
            [rows[1].returns?.key, acts(rows[1])], [root.reopens, [root.reopens,
                "verb:agents:to-reopen:forget", "verb:agents:to-reopen:notNow"]]);
        Expect.same("an ended cell's Return reopens it, though it steps to its page",
            [rows[2].returns?.key, rows[2].watches, acts(rows[2])], [root.reopens, "cell/OLDC01",
                [root.reopens, "verb:more", "verb:copy"]]);
        // A daemon a release ahead of the shell serves a step to a place the shell knows
        // none of: kept, the row stepped into nothing, said nothing, and listed its other
        // acts no longer (a council, 2026-12-14).
        const ready = places.watched[root.endedRow.watches];
        const record = ready.madeOf[rows[2].key];
        const served = ready.served(record);
        const astray = places.made(ready, Object.assign({}, served, {
            acts: served.acts.map(one => one.step === "rows"
                ? Object.assign({}, one, { to: "cell/OLDC01/tides" }) : one)
        }), `${record}:astray`);
        Expect.same("a step to a place the shell knows none of is left off, the rest as served",
            [astray.watches === undefined, acts(astray)], [true, [root.reopens, "verb:copy"]]);
        Expect.expect("Agents makes Reopen of the row that holds it",
            made.includes(`${root.reopens} MOOR01`) && made.includes(`${root.reopens} OLDC01`)
                && made.includes(`${root.reopensAll} `), made.join(", "));
        walked();
        root.healthRow = named(places.rows(), "Health");
        root.waiting = "Health's rows";
        root.away = true;
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        theLauncher.enter(root.healthRow);
    }

    // The row of Cells that steps to the lens of the moving, as Cells offers it now, and
    // the steps holding it: the launcher makes a step it holds again of the row the step
    // above offers now under its key (Held.js's remade), which no launcher stood in does.
    function lensRow() {
        return named(root.cellsRow.verbs(), "Moving");
    }
    function lensHeld() {
        theLauncher.held = [{ row: { key: "collection:agents" } }, { row: root.cellsRow },
            { row: lensRow() }];
        return theLauncher.held[2].row;
    }
    // What a command is run with, as the line calls it.
    function called(arg, bang) {
        return { name: "", bang: bang === true, arg: arg, things: [], count: 0 };
    }
    // The cells a place lists as the seam serves them, by name in the order served.
    function cellsServed(place) {
        return records.filter(one => one.kind === "row" && one.row.place === place
            && one.row.kind === "cell").sort((one, other) => one.row.order - other.row.order)
            .map(one => one.row.name);
    }

    // A lens gives the line :filter and :sort while he stands in it. The daemon keeps,
    // orders and counts: the shell names the place it serves the lens filtered and
    // ordered at, which the row that steps to the lens then watches in its stead.
    readonly property string moving: "lens/standing/moving"
    property var lensTide: null
    function lensAsked() {
        const lens = theLauncher.held[2].row;
        const rows = lens.verbs();
        if (rows.length < 3)
            return;
        const [filter, sort] = lens.commands();
        Expect.same("a lens gives the line :filter and :sort while he stands in it, a ! "
            + "taken by :sort alone",
            lens.commands().map(one => [one.command, one.short, one.title, one.bang]),
            [["filter", "filt", "Show Only Some Cells", false],
                ["sort", "sor", "Order the Cells", true]]);
        Expect.same("Tab offers after :filter what the lens's headline says would narrow it, "
            + "each by its word, what it is, what it's called and how many cells it keeps",
            filter.args("").map(one => [one.value, one.field, one.note, one.side]),
            [["heron", "machine", "heron", "2"], ["osprey", "machine", "osprey", "1"],
                ["tides", "network", "Tide Tables", "2"],
                ["ties.reef02", "network", "Reef Survey", "2"],
                ["lamps", "network", "Lamps", "1"]]);
        Expect.same("but for a word typed already",
            filter.args("Heron ").map(one => one.value),
            ["osprey", "tides", "ties.reef02", "lamps"]);
        Expect.same("and after :sort the orders the headline says it takes, each saying "
            + "which way it goes", sort.args,
            [{ value: "spend", note: "costliest first" },
                { value: "context", note: "fullest first" },
                { value: "age", note: "newest first" },
                { value: "turn", note: "latest turn first" }]);
        theLauncher.commandSaid = [];
        theLauncher.placesAsked = [];
        sort.run(called("weight"));
        sort.run(called("", true));
        sort.run(called(""));
        Expect.same("an order the lens doesn't take, a ! with no order to turn round and "
            + "the order it has already are no ask: the first two are refused in Vim's "
            + "words, and none makes its row again or tells the launcher of a place",
            [theLauncher.commandSaid, lensRow() === lens, theLauncher.placesAsked],
            [[["E475: Invalid argument: weight", true], ["E471: Argument required", true]],
                true, []]);
        // A lens whose headline isn't held yet, stepped into and not yet answered, knows
        // no order to be wrong: the line says it's unread and blames no word.
        const unread = Object.assign({ key: "unread" }, places.lensStep("lens/machine/tern"));
        theLauncher.commandSaid = [];
        unread.commands()[1].run(called("age"));
        Expect.same("an order typed before the lens's headline is held is no ask and no "
            + "invalid argument: the line says the lens isn't read yet",
            [theLauncher.commandSaid, theLauncher.placesAsked],
            [[["the lens isn't read yet, so the orders it takes aren't known", true]], []]);
        const before = places.moved;
        sort.run(called("Age"));
        const ordered = lensRow();
        Expect.same(":sort has the row that steps to the lens made again under its key, "
            + "watching the lens ordered, and says its rows moved",
            [ordered !== lens, ordered.key === lens.key, ordered.watches,
                places.moved > before], [true, true, `${root.moving}/sort/age`, true]);
        Expect.same("and tells the launcher its place is asked for anew, so the rows are "
            + "drawn in the lens's order and not held still in the one before",
            theLauncher.placesAsked, ["agents"]);
        ordered.commands()[0].run(called(" Heron  heron"));
        Expect.same(":filter keeps the order asked, its words in lower case and each once",
            lensRow().watches, `${root.moving}/filter/heron/sort/age`);
        root.lensTide = named(rows, "Tide Tables");
        root.waiting = "a lens filtered and ordered";
        lensHeld();
    }

    // The lens asked for, drawn as served: the row saying what it is filtered and ordered
    // by and how many of how many it holds, then its cells, each as it is in the lens.
    function lensFiltered() {
        const lens = theLauncher.held[2].row;
        const rows = lens.verbs();
        if (rows.length < 3)
            return;
        const asked = `${root.moving}/filter/heron/sort/age`;
        Expect.same("the lens asked for is watched as any place a step holds, and leads "
            + "with what it is filtered and ordered by and how many of how many it holds, "
            + "a heading no selection rests on",
            [watching().includes(`row+head of ${asked}`), rows[0].name, rows[0].side,
                rows[0].heading], [true, "heron \u00b7 newest first", "2 of 3", true]);
        const tide = named(rows, "Tide Tables");
        Expect.same("then its cells in the order served, each doing by Return and holding "
            + "by its step what it does in the lens",
            [names(rows.slice(1)), tide.returns?.key, tide.watches,
                tide.operands().map(one => one.wordsId ?? one.key)],
            [cellsServed(asked), root.lensTide.returns?.key, root.lensTide.watches,
                root.lensTide.operands().map(one => one.wordsId ?? one.key)]);
        lens.commands()[1].run(called("", true));
        const turned = lensRow().watches;
        lensRow().commands()[1].run(called(""));
        const unordered = lensRow().watches;
        lensRow().commands()[0].run(called("harbour"));
        const narrowed = lensRow().watches;
        lensRow().commands()[0].run(called(""));
        Expect.same(":sort! alone turns the order asked round, :sort alone puts the lens's "
            + "own back, :filter narrows what is kept by one word more, and :filter alone "
            + "keeps every cell again", [turned, unordered, narrowed, lensRow().watches],
            [`${root.moving}/filter/heron/sort/age!`, `${root.moving}/filter/heron`,
                `${root.moving}/filter/heron harbour`, root.moving]);
        lensRow().commands()[0].run(called("harbour"));
        root.waiting = "a lens filtered to nothing";
        lensHeld();
    }

    // A filter that keeps no cell is the one row saying so; from a lens's fold the lens
    // itself is asked; and a lens left is asked nothing.
    function lensEmptied() {
        const lens = theLauncher.held[2].row;
        const rows = lens.verbs();
        if (rows.length < 1)
            return;
        const asked = `${root.moving}/filter/harbour`;
        Expect.same("a filter that keeps no cell lists the one row saying what it was "
            + "filtered by and that none of how many are, never an empty place",
            rows.map(row => [row.name, row.side, row.heading]),
            [["harbour", "none of 3", true]]);
        // Each ask named another place, and the step was made again on it: the lens as it
        // was asked before is let go, never kept among the places left of late.
        Expect.same("of the lens as asked, only the place a step holds is still watched",
            watching().filter(one => one.includes(`${root.moving}/`)),
            [`row+head of ${asked}`]);
        const fold = Object.assign({ key: "fold" }, places.lensStep(`${asked}/rest`));
        theLauncher.held = theLauncher.held.concat([{ row: fold }]);
        theLauncher.placesAsked = [];
        fold.commands()[1].run(called(""));
        fold.commands()[0].run(called("Harbour"));
        Expect.same("from a lens's fold a line that asks what the lens is asked already "
            + "does nothing, and leaves him in the fold",
            [theLauncher.held.length, theLauncher.placesAsked, lensRow().watches],
            [4, [], asked]);
        fold.commands()[1].run(called("spend"));
        Expect.same("from a lens's fold the lens itself is asked, by its own headline's "
            + "orders, and he is stepped back to it",
            [fold.watches, theLauncher.held.length, lensRow().watches],
            [`${asked}/rest`, 3, `${asked}/sort/spend`]);
        lensHeld();
        Expect.same("a lens is asked for as long as a step holds it",
            lensRow().watches, `${asked}/sort/spend`);
        // Shut, the launcher holds no step to read and keeps those he left: the lens is
        // asked still, so an opening onto them draws it as he left it.
        theLauncher.open = false;
        const shut = lensRow().watches;
        theLauncher.open = true;
        Expect.same("a lens asked stays asked while the launcher is shut on it",
            [shut, lensRow().watches], [`${asked}/sort/spend`, `${asked}/sort/spend`]);
        const left = theLauncher.held.slice();
        theLauncher.held = theLauncher.held.slice(0, 2);
        Expect.same("and left, it is the lens as served, stepped into anew",
            lensRow().watches, root.moving);
        // Ctrl+O, Ctrl+T and an opening onto steps kept put back the steps themselves, the
        // lens's as it was asked: what it watches is what is asked again.
        theLauncher.held = left;
        Expect.same("a step put back as it was left holds its lens as it was asked then",
            lensRow().watches, `${asked}/sort/spend`);
        left[2].row.commands()[0].run(called(""));
        Expect.same("so :filter alone still puts that half back",
            lensRow().watches, `${root.moving}/sort/spend`);
        theLauncher.held = theLauncher.held.slice(0, 2);
        Expect.same("and left again, it is the lens as served once more",
            lensRow().watches, root.moving);
        root.waiting = "the end";
        Qt.callLater(() => Qt.exit(0));
    }

    // A link's walk to a cell Cells doesn't list: Cells, then its page, which Cells offers
    // through the step into it and, the page left by -, for as long as Cells is held, so
    // the - lands on the row he came by; it goes once Cells is left.
    function walked() {
        const walk = places.cellWalk("WRCK01", "Reef Wreck");
        Expect.same("a link's walk to a cell is Cells, then its page, keyed as its rows are",
            [walk.map(row => row.key), walk[1].name, walk[1].watches],
            [["row:mycelium:cells", "cell:WRCK01"], "Reef Wreck", "cell/WRCK01"]);
        const offered = () => places.rowsOf("cells").some(row => row === walk[1]);
        const into = [{ row: { key: "collection:agents" } }, { row: root.cellsRow }];
        theLauncher.held = [into[0]];
        theLauncher.held = into;
        Expect.expect("Cells offers the page through the step into Cells", offered(),
            names(places.rowsOf("cells")));
        theLauncher.held = into.concat([{ row: walk[1] }]);
        theLauncher.held = into;
        Expect.expect("and still once the page was held and is left for Cells", offered(),
            names(places.rowsOf("cells")));
        theLauncher.held = [into[0]];
        Expect.expect("and no more once Cells is left", !offered(),
            names(places.rowsOf("cells")));
        // The walk's name is what the shell had to hand; the page's head is the daemon's.
        places.cellWalk("WRCK01", "Reef Wreck");
        const wreckHead = { place: "cell/WRCK01",
            held: { "head:cell/WRCK01": { head: { name: "The Wreck" } } } };
        const renamed = places.doorNamed(wreckHead);
        Expect.same("a page walked to takes the name its head serves once that's read",
            names(places.rowsOf("cells")).slice(-1), ["The Wreck"]);
        Expect.same("a door named anew says so, for the change to be told whoever watches"
            + " its page, and one named already says nothing",
            [renamed, places.doorNamed(wreckHead)], [true, false]);
        Expect.same("and one whose head was read already says it from the start",
            places.cellWalk("TIDE01", "A Name the Walk Had")[1].name, "Tide Tables");
        // A network is walked to the same way, under Networks, whether or not it's listed.
        const network = places.networkWalk("repo.kept-behind-a-fold");
        Expect.same("a link's walk to a network is Networks, then its page, keyed as its row is",
            [network.map(row => row.key), network[1].name, network[1].watches],
            [["row:mycelium:networks", "network:repo.kept-behind-a-fold"],
                "repo.kept-behind-a-fold", "network/repo.kept-behind-a-fold"]);
        Expect.expect("Networks offers the page, and Cells still offers the cell's",
            places.rowsOf("networks").some(row => row === network[1])
                && places.rowsOf("cells").some(row => row.key === "cell:TIDE01"),
            names(places.rowsOf("networks")));
        // A walk goes on into one part of a page, keyed as the daemon keys that part's
        // row, so the page offers it before its own rows are read and never twice.
        const part = places.partWalk("network/repo.kept-behind-a-fold",
            "lens/network/repo.kept-behind-a-fold",
            { key: "row:network/repo.kept-behind-a-fold:cells", name: "Cells" });
        Expect.same("a walk into a page's part is that part's row, stepping to its place",
            [part.key, part.name, part.watches, part.stays],
            ["row:network/repo.kept-behind-a-fold:cells", "Cells",
                "lens/network/repo.kept-behind-a-fold", true]);
        Expect.same("the page offers it while none of its rows is read",
            places.rowsOf("network/repo.kept-behind-a-fold").map(row => row.key), [part.key]);
        // A tree's network is named with a colon and a slash, which a place writes apart:
        // written raw, the page watched a place nothing serves and stood unread.
        Expect.same("a network's name is written as one part of its place, its thing as it is",
            [places.networkWalk("tree.kelp:jitsusama/tides")[1]]
                .map(row => [row.key, row.watches])[0],
            ["network:tree.kelp:jitsusama/tides", "network/tree.kelp%3Ajitsusama%2Ftides"]);
        // Whether a name is a network's is the daemon's to say, asked on the link to it.
        for (const name of ["ties.reef02", "repo.gone", "too.soon"])
            places.networkNamed(name, place => root.networksNamed.push([name, place]));
    }

    // Health: each check steps where its trouble is, to a place of the
    // daemon's or of the launcher's own, and its one act is Agents' to do.
    property var healthRow: null
    function health() {
        const rows = root.healthRow.verbs();
        if (rows.length < 11 || root.networksNamed.length < 3)
            return;
        Expect.same("a network asked for by name is its place, none, or not to be told yet",
            root.networksNamed, [["ties.reef02", "network/ties.reef02"], ["repo.gone", ""],
                ["too.soon", null]]);
        Expect.same("a place watched while the node is away says so in the field's ask",
            places.headSaid, "tide not answering \u00b7 12 min");
        Expect.same("Health's checks in the daemon's order, then its act", names(rows), ["Cells",
            "Machines", "Links", "Queue", "Receptors", "Starts", "Carried", "Budgets", "Spec",
            "Asked For", "Pause All Agents"]);
        Expect.same("a check steps to the lens or the part its trouble is in",
            [rows[0].watches, rows[0].list, rows[1].watches],
            ["lens/standing/stuck", true, "machines"]);
        Expect.expect("one of the launcher's own places is asked of Agents",
            ["jobs", "receptors", "spend", "asked"].every(name =>
                lends.includes(`{"collection":"${name}"}`))
            && lends.includes("{\"own\":\"spec\"}")
            && lends.includes("{\"collection\":\"spend\",\"budget\":\"plan\"}"),
            lends.join(" "));
        Expect.same("Carried steps to the day's carries, a place the daemon serves, lent by nobody",
            [named(rows, "Carried").watches, lends.includes("{\"own\":\"carried\"}")],
            ["carried", false]);
        Expect.same("a check not lent yet stands as served, without the step that leads nowhere",
            named(rows, "Spec").key, "row:health:spec");
        // Starts as the seam serves it, starting, with no act and nothing under it: every
        // case above draws it stopped, with its step in. It reads as a line and its Return
        // holds still with why, as any served row with no act does.
        const starting = JSON.parse(seam.text()).find(one => one.key === "row:health:starts").row;
        const still = places.made(places.watched[root.healthRow.watches], starting,
            "row:health:starts:starting");
        Expect.same("Starts served with no act is a line whose Return holds still",
            [still.name, typeof still.verbs === "function", still.watches, still.still,
                still.stillWhy, typeof still.run],
            ["Starts", false, undefined, true, "nothing more here", "undefined"]);
        // Its drawer is the row's own, read whether or not it has an act: read of its acts,
        // a row served none had no drawer, and he couldn't read why it can't be reopened.
        // With no talk under it, it is a line; Agents lists its talks under it.
        const moored = places.made(places.watched[root.healthRow.watches], moorings.row,
            moorings.key);
        const moor = typeof moored?.drawer === "function" ? moored.drawer() : null;
        Expect.same("a closed orchestrator served no act and its drawer in the row keeps the"
            + " drawer, and is a line whose Return holds still",
            [moored?.thing, moor?.title, (moor?.facts ?? []).map(fact => [fact.label, fact.value]),
                moored?.idle, moored?.still, moored?.stillWhy],
            [true, "Moorings", [["Folder", "~/trees/moorings is gone"],
                    ["Starts In", "~/quests/moorings is gone"]], true, true, "nothing more here"]);
        Expect.same("Pause All Agents is Agents' own to do, never sent as served",
            [named(rows, "Pause All Agents").returns?.key, made.includes("agents:pause-all ")],
            ["agents:pause-all", true]);
        // The launcher's own row for one changing makes again the rows lent and no other:
        // every row of every place held was let go for it, each landing of a busy fleet.
        const tide = named(places.rowsOf("cells"), "Tide Tables");
        const gone = places.lentMoved();
        const after = places.rowsOf("health");
        Expect.same("a lent row moving lets go the rows lent, and no row served whole",
            [gone > 0, named(after, "Spec") === named(rows, "Spec"),
                named(after, "Carried") === named(rows, "Carried"),
                named(places.rowsOf("cells"), "Tide Tables") === tide],
            [true, false, true, true]);
        // The launcher reads a place's rows again as they're let go, inside that call, and
        // each read lends anew: those are let go at the next change too, where forgetting
        // what was lent after the call lost them, and a row lent stood as first made.
        const read = () => places.rowsOf("health");
        places.watched.health.placingsChanged.connect(read);
        const again = places.lentMoved();
        places.watched.health.placingsChanged.disconnect(read);
        Expect.same("rows read again as they're let go are let go at the next change too",
            [again > 0, places.lentMoved() > 0], [true, true]);
        // A collection's own row coming after the row that stands on it was made: Budgets
        // was made a line while Spend held no budget and stood so, holding still and saying
        // there was nothing more, once Spend held it. It alone is made again as Spend says
        // its things changed, and a change with no row wanting lets go nothing.
        const wanting = named(places.rowsOf("health"), "Budgets");
        const beside = named(places.rowsOf("health"), "Spec");
        const early = places.lentCame();
        root.budget = theAgents.member({
            key: "spend:plan",
            name: "Your plan",
            verbs: () => [theAgents.thing({ key: "raise", name: "Raise" })]
        });
        const come = places.lentCame();
        const held = named(places.rowsOf("health"), "Budgets");
        Expect.same("a row made a line while its collection held none is made again as that"
            + " collection comes to hold it, it alone, and steps into that row's",
            [wanting.still, wanting.stillWhy, early, come, held.still,
                names(held.verbs?.() ?? []), named(places.rowsOf("health"), "Spec") === beside,
                places.lentCame()],
            [true, "nothing more here", 0, 1, undefined, ["Raise"], true, 0]);
        // Spend holds none again, as while a share runs: the step was into nothing, so the
        // row is a line again, as every case after this reads Budgets.
        root.budget = null;
        const went = places.lentCame();
        const back = named(places.rowsOf("health"), "Budgets");
        Expect.same("and is a line again once that collection holds its own no more",
            [went, back?.still, back?.stillWhy, places.lentCame()],
            [1, true, "nothing more here", 0]);
        const lifts = named(places.rowsOf("health"), "Starts").verbs();
        // Let Them Start stood on a row at the old top, a place nothing watches since the
        // places took it over, so a stop could be lifted from no row (D6X6P1, 2026-12-14).
        // Its look is left out, as by the launcher, which steps into no drawer.
        Expect.same("starts stopped, the row that lifts the stop stands under Health's Starts,"
            + " and Return on it lets them start",
            [names(lifts), names(lifts[0]?.verbs() ?? []), lifts[0]?.verb],
            [["Starts Stopped"], ["Let Them Start"], "start"]);
        // Agents makes the act and refuses a walk itself (Agents.qml's letThemStart). Here
        // it is made as served, as it would be were that road ever missed, so what holds
        // is the places' own refusal at the send (StartsStopped.sent).
        theLauncher.walking = true;
        lifts[0].run();
        theLauncher.walking = false;
        Expect.same("a walk from outside sends no lift of his stop, and he is told so",
            theLauncher.told, [["Starts Stopped", "start"]]);
        root.backBefore = theLauncher.notBecome.length;
        lifts[0].run();
        root.waiting = "a lift refused";
    }

    // A lift the daemon refuses says why in the daemon's own line, which tells him what
    // became of his stop, and in the launcher's where the daemon gives a code and no line
    // (D6X6P1, 2026-12-15): told only that it couldn't be done, he couldn't know whether
    // agents may start. Asked as Agents asks it, by the rows' own `asked` (Agents.qml's
    // letThemStart), its row is held as becoming and taken back, so it reads Starts
    // Stopped again.
    readonly property string nodeRefused: "the node refused, so the stop stands"
    property string refusing: ""
    // How many rows had been taken back as the case began, so its waits count its own
    // alone, as its reads take the last two: counted whole, a row an earlier case took
    // back had the second ask sent before the first was answered.
    property int backBefore: 0
    function liftRefused() {
        const sent = said.filter(one => one.ask === "let-them-start").length;
        const back = theLauncher.notBecome.length - root.backBefore;
        const next = refusing === "" ? "said" : refusing === "said" ? "bare" : "";
        if (sent < 1 || (refusing === "said" && back < 1) || (refusing === "bare" && back < 2))
            return;
        if (refusing === "") {
            Expect.same("his own Return on Starts Stopped sends it, once",
                [sent, theLauncher.told.length], [1, 1]);
        }
        root.refusing = next;
        if (next !== "") {
            places.watched.health.asked(stopped.key, stopped.row.acts[1]);
            return;
        }
        // The last two of each, since cases before this one held rows becoming too.
        const held = theLauncher.became.slice(-2).map(keys => keys.join());
        Expect.same("a lift refused is taken back on the row held for it, why in the daemon's"
            + " own line where it gives one and the launcher's where it gives none",
            [theLauncher.notBecome.slice(-2), held, sent],
            [[[stopped.key, nodeRefused], [stopped.key, Words.field.becoming.couldNot]],
                [stopped.key, stopped.key], 3]);
        root.waiting = "the machine's page";
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: places.stepping("machine/heron") }];
    }

    // A machine's page: starting a session there and updating it are
    // Agents' to do, and copying its name is done as served.
    function machine() {
        const rows = places.rowsOf("machine/heron");
        if (!rows.some(row => row.name === "Copy the Name")
            || !said.some(one => one.ask === "let-them-start"))
            return;
        Expect.same("a machine's acts end its page, the first two made by Agents",
            rows.slice(-3).map(row => [row.name, row.returns?.key]),
            [["Start a Session Here", "verb:machines:start"], ["Update It", "verb:machines:update"],
                ["Copy the Name", undefined]]);
        Expect.expect("each made from the machine its ask names",
            made.includes("verb:machines:start ") && made.includes("verb:machines:update "),
            made.join(", "));
        oneRemade();
        unsaidActs();
        root.waiting = "the shut watch";
        theLauncher.open = false;
    }

    // One row let go by its key is made again with its acts as it's next read, which is
    // how Agents has the Return of a cell whose session came late made anew, and the rows
    // beside it are kept as made.
    function oneRemade() {
        const answers = () => made.filter(one => one === "verb:agent:answer REEF01").length;
        const reef = named(places.rowsOf("cells"), "Chart the Reef");
        const tide = named(places.rowsOf("cells"), "Tide Tables");
        const before = answers();
        Expect.same("a row named by its key is let go, and one not made lets none go",
            [places.remadeAt("cells", ["row:cells:cell:REEF01"]),
                places.remadeAt("cells", ["row:cells:cell:NONE01"])], [1, 0]);
        const again = named(places.rowsOf("cells"), "Chart the Reef");
        Expect.same("it is made again with its Return's act, the row beside it kept",
            [again !== reef, again.returns?.key, answers() > before,
                named(places.rowsOf("cells"), "Tide Tables") === tide],
            [true, "verb:agent:answer", true, true]);
        Expect.same("a place says whether it serves a row by a key",
            [places.serves("cells", "row:cells:cell:REEF01"),
                places.serves("cells", "row:cells:cell:NONE01"),
                places.serves("cell/NONE01", "row:cells:cell:REEF01")], [true, false, false]);
    }

    // An act the shell has no words for is on no row, and where it was Return's, Return
    // steps to the page rather than doing the act after it.
    function unsaidActs() {
        root.unsaid = "verb:agent:switch";
        Expect.expect("every row made is let go, to be made again as it's next read",
            places.remade() > 0, "none was let go");
        const tide = named(places.rowsOf("cells"), "Tide Tables");
        Expect.same("a cell whose Return act can't be said steps to its page by Return",
            [tide.returns === undefined, tide.verb, tide.watches, tide.returnsFirst,
                tide.operands().some(row => (row.wordsId ?? row.key) === root.unsaid)],
            [true, "more", "cell/TIDE01", false, false]);
        const page = places.rowsOf("cell/TIDE01");
        Expect.same("the act's own row on its page is no row", named(page, "Go To"), null);
        const inside = named(named(page, "Cells").verbs(), "Reef Survey");
        Expect.same("and a door to such a cell is gone through by Return",
            [inside.lands, inside.returns === undefined], [true, true]);
        // Said again, and every row made while it wasn't is let go: kept, a cell's row read
        // by a later case still stepped by Return, as no row served here does.
        root.unsaid = "";
        places.remade();
    }

    // Shut, the launcher watches Home's one record, paced.
    function shut() {
        if (watching().join() !== "summary of mycelium, every 10000")
            return;
        root.waiting = "Networks, opened again";
        theLauncher.open = true;
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Networks") }];
    }

    // Shutting let the search go and the pages a link offered: opened again and stepped
    // into Networks, whose watch is asked after any the opening itself asks, Cells is not
    // watched for the cells typed for before, and Networks offers no page nobody reached.
    function openedAgain() {
        if (!watching().includes("row+head of networks")
                || places.rowsOf("networks").length === 0)
            return;
        Expect.same("opened again, only the top, Home's record and the place held are watched",
            watching(), ["row+head of mycelium", "row+head of networks", "summary of mycelium"]);
        Expect.same("and a page a link offered before it shut is offered no more",
            names(places.rowsOf("networks")).includes("repo.kept-behind-a-fold"), false);
        // Pause was asked from the cell's row in Cells and from its page, and the Return
        // more on the page, its row served as it was, sent no third.
        Expect.same("an act asked is asked once while its row stands as it was served",
            said.filter(one => one.ask === "pause" && one.address === "TIDE01").length, 2);
        Expect.same("a press his own Return sent says a key of his made it, and one a"
            + " walk asked says none",
            [said.filter(one => one.ask === "pause").map(one => one.keyed),
                said.filter(one => one.ask === "stop").map(one => "keyed" in one)],
            [[true, true], [false]]);
        // Out at the top, the selection lands on Footprint, which no step has held. One of
        // Machines' rows is unread in its place's whole answer, its figure never coming.
        saidAt["row:machines:machine:tern"] = ["\u2026", ""];
        root.waiting = "a row only passed";
        // The top is held as Agents opened straight into holds it, by a row with no key
        // (Launcher.qml's placeStep): read by home's key alone, Agents opened by its chord
        // watched nothing ahead (the nested case of Networks, 2026-12-15).
        theLauncher.held = [{ row: { key: "", name: "agents", from: theAgents } }];
        theLauncher.selected = named(places.rows(), "Footprint");
        root.restedAt = Date.now();
    }

    // A place is watched ahead of the step into it while the selection rests on its row
    // (MyceliumPlaces.qml's `ahead`): watched only once held, its rows came a round trip
    // after the step's own frame and were told as a second change for the key. When the
    // selection came to rest, and how long a case waits for what a rest begins and for
    // what should never come.
    property real restedAt: 0
    property int movedAtStep: 0
    readonly property int restWait: 2000
    readonly property int stepLate: 500
    readonly property int settled: 300
    function aheadAsked(place) {
        return watchesAsked.filter(one => one === `row+head of ${place}`).length;
    }

    // The selection stands on Footprint and the launcher says it rests on nothing, as it
    // does of a row an arrow tapped or held passes (its `restsOn`, null until the selection
    // has stood as long as Pacing.selectionRest): the rest is the launcher's to say, and
    // Agents keeps no time of its own. Then the launcher says it rests on Machines.
    function passed() {
        if (Date.now() - restedAt < settled)
            return;
        Expect.same("a row the selection stands on is watched ahead only once the launcher"
            + " says it rests there", [aheadAsked("footprint"), places.ahead], [0, ""]);
        theLauncher.selected = named(places.rows(), "Machines");
        theLauncher.restsOn = theLauncher.selected;
        root.restedAt = Date.now();
        root.movedAtStep = places.moved;
        root.waiting = "a place rested on";
    }

    // Machines is watched and answered with no step held, and Footprint never asked for.
    // Its records are held and no row is made of them.
    function restedOn() {
        const ready = places.watched.machines ?? null;
        const heard = (ready?.keys.length ?? 0) > 0;
        if (!heard && Date.now() - restedAt < restWait)
            return;
        Expect.same("the place the selection rests on is watched before a step holds it, one"
            + " it only passed is not, and no row is made of what's held",
            [watching().includes("row+head of machines"), heard, aheadAsked("footprint"),
                Object.keys(ready?.made ?? {}).length],
            [true, true, 0, 0]);
        Expect.same("what a place watched ahead hears is told as no change: nothing shows it",
            places.moved, root.movedAtStep);
        // The daemon keeps back under a shared screen what it's told to (Agents.qml's
        // `sharing` ask), for every watch alike, and the shell keeps back rows of its own.
        const blank = ask => JSON.stringify(Object.assign({}, ask, { place: "" }));
        Expect.same("a watch ahead is the ask a step's watch is, but for its place, so it"
            + " reads nothing a step's wouldn't",
            watchAsks.filter(ask => ask.place === "machines").map(blank),
            [blank(watchAsks.find(ask => ask.place === "networks"))]);
        Expect.same("only a part the daemon serves has a place to watch ahead, never one of"
            + " the launcher's own, lent or kept back",
            places.rows().filter(row => String(row.watches ?? "") !== "").map(row => row.name),
            ["Cells", "Networks", "Machines", "Footprint", "Health"]);
        root.restedAt = Date.now();
        root.waiting = "the step, well after its answer";
    }

    // Return, half a second after the answer, four times as long as an unread side waits for its
    // figure: the step finds the rows held, and the unread one says its mark at once, as
    // served, neither waiting on a figure nor wearing anything from before.
    function steppedLate() {
        if (Date.now() - restedAt < stepLate)
            return;
        root.movedAtStep = places.moved;
        // The step moves the selection, so nothing is rested on, before it holds its place:
        // the watch begun ahead stands through that, never let go and asked anew.
        const into = theLauncher.selected;
        theLauncher.restsOn = null;
        theLauncher.selected = null;
        theLauncher.held = [{ row: { key: "collection:agents" } }, { row: into }];
        const rows = places.rowsOf("machines");
        // tern's row is named as its node calls it, petrel; its key keeps the whole name.
        const tern = named(rows, "petrel");
        Expect.same("and it is still found by the whole name, which the row holds to be matched",
            tern?.keywords?.text, "tern");
        Expect.same("a step into a place watched ahead finds its rows held as it's taken, says"
            + " so, and leaves no place watched ahead",
            [rows.length, places.moved, stepsInto("machines"), places.ahead,
                steps.includes("launcher: machines of agents is held ahead of a step")],
            [7, root.movedAtStep, ["its rows were held ahead"], "", true]);
        Expect.same("a row unread in an answer long heard says its mark at once",
            [tern?.side, Showing.stillRead([], [tern]),
                lookOf(tern?.glyph, tern?.hue, tern?.graph, tern?.note)],
            ["\u2026", false, lookUnread]);
        root.restedAt = Date.now();
        root.waiting = "nothing told after the step";
    }

    // No change is told once the step is held, and its place was asked for once: the
    // watch begun ahead is the step's own.
    function steppedQuiet() {
        if (Date.now() - restedAt < settled)
            return;
        Expect.same("nothing is told after the step, whose place was watched once",
            [places.moved, aheadAsked("machines")], [root.movedAtStep, 1]);
        // Held by a step now, what it hears is told, as of any place a step holds.
        places.watched.machines.heard([], []);
        Expect.same("a place first watched ahead tells what it hears once a step holds it",
            places.moved, root.movedAtStep + 1);
        // tern's count comes, told as a change to the place held.
        saidAt[root.tern] = ["4", ""];
        tellTo("machines", [root.tern]);
        root.waiting = "a count told to a place held";
    }

    // A watch's whole answer that changes no row is still its first (ReadyRows.qml's Daemon):
    // heard only as a change, the wait for a first figure began at the first change after
    // it, so a row gone unread long after kept its count for the wait. Machines is left
    // with tern's count kept, the selection resting on a row that steps nowhere so that
    // its watch ends, and stepped into again: the answer says what is kept.
    readonly property string tern: "row:machines:machine:tern"
    property real steppedAt: 0
    property var heldBefore: ({})
    function counted() {
        if (named(places.rowsOf("machines"), "petrel")?.side !== "4")
            return;
        // Its headline is served as it's held, and each record held is kept to compare.
        const held = places.watched.machines.held;
        root.awayAt = held["head:machines"].head.side[1].at;
        root.heldBefore = Object.assign({}, held);
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        theLauncher.selected = named(places.rows(), "Landed");
        theLauncher.restsOn = theLauncher.selected;
        root.waiting = "a place left, its count kept";
    }
    function leftCounted() {
        if (watches.some(one => one.endsWith(" of machines")))
            return;
        Expect.same("a row that steps nowhere, rested on, has no place watched ahead",
            places.ahead, "");
        theLauncher.restsOn = null;
        theLauncher.selected = null;
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Machines") }];
        Expect.same("a step back into a place says its rows were kept from before",
            stepsInto("machines").slice(1), ["its rows were kept from before"]);
        root.steppedAt = Date.now();
        root.waiting = "a watch answered as its rows were kept";
    }
    // Well past the wait from that answer, tern is told unread. The wait runs from the
    // place hearing its answer, so that is what is waited on: counted from the stand-in
    // taking the watch, a stalled turn before the place heard left the telling inside the
    // wait, and the records were compared before any answer had come.
    function sameAnswered() {
        if (!watches.some(one => one.endsWith(" of machines"))
            || places.watched.machines?.link?.answeredThisWatch !== true)
            root.steppedAt = Date.now();
        if (Date.now() - steppedAt < settled)
            return;
        const held = places.watched.machines.held;
        Expect.same("a place stepped into again is answered with each record it held, so its"
            + " answer changes none",
            [Object.keys(held).length > 1, Object.keys(held)
                .filter(key => held[key] !== root.heldBefore[key])], [true, []]);
        root.awayAt = 0;
        root.movedAtStep = places.moved;
        saidAt[root.tern] = ["\u2026", ""];
        tellTo("machines", [root.tern]);
        root.waiting = "a row gone unread long after its answer";
    }
    // It says its mark as the change is told, keeping nothing of its count.
    function unreadLate() {
        if (places.moved === root.movedAtStep)
            return;
        const tern = named(places.rowsOf("machines"), "petrel");
        Expect.same("a row gone unread long after a watch's answer that changed no row says"
            + " its mark at once",
            [tern?.side, Showing.stillRead([], [tern]),
                lookOf(tern?.glyph, tern?.hue, tern?.graph, tern?.note)],
            ["\u2026", false, lookUnread]);
        theLauncher.held = [{ row: { key: "collection:agents" } }, { row: root.healthRow }];
        root.waiting = "Health, its budget wanting";
    }

    // The collection itself says its things changed, as Spend does when a share ends, and
    // the places hear it (MyceliumPlaces.qml's `lenderOf`): Budgets, made a line while
    // Spend held no budget, steps into the budget's row with nothing here asking for it.
    // Called by hand alone, as the case in Health calls it, the hearing could be taken out
    // and every case stay green (a council, 2026-12-15).
    function budgetWanting() {
        // Health's watch has answered, so no answer to come makes the row in the hearing's
        // place.
        const wanting = named(places.rowsOf("health"), "Budgets");
        if (!wanting || places.watched.health?.link?.answeredThisWatch !== true)
            return;
        root.budget = theAgents.member({
            key: "spend:plan",
            name: "Your plan",
            verbs: () => [theAgents.thing({ key: "raise", name: "Raise" })]
        });
        Expect.same("a row made a line stands so though its collection has come to hold one,"
            + " until that collection says its things changed",
            [wanting.still, named(places.rowsOf("health"), "Budgets") === wanting],
            [true, true]);
        theSpend.changed();
        Expect.same("a collection saying so is heard a turn on, never inside its own change",
            named(places.rowsOf("health"), "Budgets") === wanting, true);
        root.waiting = "a collection saying its things changed";
    }
    function budgetCame() {
        const held = named(places.rowsOf("health"), "Budgets");
        if (held?.still === true)
            return;
        Expect.same("a collection saying its things changed has the row left a line for want"
            + " of its own made again, stepping into that row's",
            names(held?.verbs?.() ?? []), ["Raise"]);
        // Spend's rows say a change, and it says nothing itself, as Code says of no
        // repository arriving: the budget is gone and Spend's own row has come. The top's
        // AI Spend is read first, so it stands made a line as the change is heard: unmade,
        // the next read would make it of the row come, with nothing heard.
        Expect.same("the top's AI Spend stands a line while the launcher holds no row for it",
            !named(places.rows(), "AI Spend")?.verbs, true);
        root.budget = null;
        root.spend = theAgents.member({
            key: "spend",
            name: "AI Spend",
            verbs: () => [theAgents.thing({ key: "by-model", name: "By Model" })]
        });
        spendRows.heard([], []);
        root.waiting = "a collection's rows heard";
    }
    // Both ways, and at the top as in a place stepped into: a step whose own went is a line
    // again, where it stepped into nothing, and the top's AI Spend, a line while the
    // launcher held no row for it, is that row.
    function spendHeard() {
        const budgets = named(places.rowsOf("health"), "Budgets");
        const spend = named(places.rows(), "AI Spend");
        if (budgets?.still !== true || !spend?.verbs)
            return;
        Expect.same("a collection's rows saying a change are heard as it is: a step whose own"
            + " went is a line again, and a line of the top whose own came steps into it",
            [budgets.stillWhy, names(spend.verbs()), spend.side],
            ["nothing more here", ["By Model"], "$612 today \u00b7 as usual \u00b7 Week 84%"]);
        // The closed orchestrator neither folder is left for, served on Health's watch as
        // the daemon tells any row that came, placed after every row the seam has there.
        const moored = Object.assign({}, moorings, { row: Object.assign({}, moorings.row,
                { key: moorings.key, place: "health", order: 99999, depth: 0 }) });
        linesBy.health.write(`${JSON.stringify({ changed: [moored] })}\n`);
        linesBy.health.flush();
        root.waiting = "a closed orchestrator with nothing under it";
    }

    // A closed orchestrator served no act, with no talk under it, holds nothing a step could
    // show: it stepped into an empty list. It is a line, as any row with no act is, made
    // again as a talk comes under it and as its last goes, it alone.
    function mooredBare() {
        const bare = named(places.rowsOf("health"), "Moorings");
        if (!bare)
            return;
        const beside = named(places.rowsOf("health"), "Budgets");
        const none = places.underMoved();
        // The launcher reads a place's rows again as they're let go, inside that call, and
        // the row made there is kept anew: forgotten after the call it was lost, and stood
        // a step into nothing once its last talk went.
        const read = () => places.rowsOf("health");
        places.watched.health.placingsChanged.connect(read);
        root.talks = [theAgents.thing({ key: "talk:MOOR01:1", name: "Haul the nets in" })];
        const came = places.underMoved();
        const held = named(places.rowsOf("health"), "Moorings");
        Expect.same("a closed orchestrator with no act and no talk is a line that keeps its"
            + " drawer, made again as a talk comes under it, it alone, and steps into its talks",
            [bare.idle, bare.still, bare.stillWhy, typeof bare.verbs === "function",
                typeof bare.drawer, none, came, held?.still, names(held?.verbs?.() ?? []),
                named(places.rowsOf("health"), "Budgets") === beside, places.underMoved()],
            [true, true, "nothing more here", false, "function", 0, 1, undefined,
                ["Haul the nets in"], true, 0]);
        root.talks = [];
        const went = places.underMoved();
        places.watched.health.placingsChanged.disconnect(read);
        const left = named(places.rowsOf("health"), "Moorings");
        Expect.same("and is a line again once its last talk is gone",
            [went, left?.still, typeof left?.verbs === "function", places.underMoved()],
            [1, true, false, 0]);
        linesBy.health.write(`${JSON.stringify({ changed: [], gone: [moorings.key] })}\n`);
        linesBy.health.flush();
        root.waiting = "a closed orchestrator served no more";
    }

    // One its place serves no more is forgotten as what is under rows next moves: kept, it
    // was asked after at every talk moved for as long as the shell ran.
    function mooredGone() {
        if (named(places.rowsOf("health"), "Moorings"))
            return;
        const kept = Object.keys(places.bare.health ?? {});
        Expect.same("a closed orchestrator its place serves no more is forgotten as what is"
            + " under rows next moves, and lets nothing go",
            [kept, places.underMoved(), Object.keys(places.bare.health ?? {})],
            [[moorings.key], 0, []]);
        // Resting on a cell's row in Cells, whose page nothing has asked for.
        const reef = named(places.rowsOf("cells"), "Reef Survey");
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Cells") }];
        theLauncher.selected = reef;
        theLauncher.restsOn = reef;
        root.restedAt = Date.now();
        root.waiting = "rested on, then shut";
    }

    // Its page is watched ahead, and the launcher is shut with it so.
    function restedThenShut() {
        const page = String(theLauncher.restsOn?.watches ?? "");
        const asked = watching().includes(`row+head of ${page}`);
        if (!asked && Date.now() - restedAt < restWait)
            return;
        Expect.same("a cell's page nothing has asked for is watched ahead from its row",
            [page.startsWith("cell/"), asked, places.ahead], [true, true, page]);
        // Shut with the selection on Footprint, where the launcher next opens, and a
        // launcher that went on saying it rested there.
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        theLauncher.selected = named(places.rows(), "Footprint");
        theLauncher.open = false;
        theLauncher.restsOn = theLauncher.selected;
        root.restedAt = Date.now();
        root.waiting = "shut on a row";
    }

    // Shut, nothing is watched ahead nor held to be, however long the selection stands:
    // the place watched ahead as it shut would be asked for again as it next opened, of a
    // row nothing rests on.
    function shutOn() {
        if (watching().join() !== "summary of mycelium, every 10000"
            || Date.now() - restedAt < settled)
            return;
        Expect.same("a shut launcher watches no place ahead, and holds none to watch",
            [aheadAsked("footprint"), places.ahead], [0, ""]);
        // Opened at home, no step held, and resting on a row that steps to a place, as a
        // row his typing found there does.
        theLauncher.restsOn = null;
        theLauncher.held = [];
        theLauncher.open = true;
        theLauncher.restsOn = theLauncher.selected;
        root.restedAt = Date.now();
        root.waiting = "rested on at home";
    }

    // At home a rest begins no watch. Typing there is his commonest path, each letter's
    // finds are answered between the daemon's servings, and a page no step asked for would
    // stand ahead of them (B3QV1X, 029167ce). Then he steps into Agents.
    function restedAtHome() {
        if (Date.now() - restedAt < settled)
            return;
        Expect.same("with no step holding Agents, a row rested on that steps to a place"
            + " begins no watch of it", [aheadAsked("footprint"), places.ahead], [0, ""]);
        theLauncher.restsOn = null;
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        root.restedAt = Date.now();
        root.waiting = "opened, nothing rested on";
    }

    // Opened on a row, an opening's selection rests anew (Launcher.qml): until it has, the
    // row's place is not watched, so a Return sooner than the rest fills late as it did.
    // The first Return after an opening is no case apart.
    function openedMoving() {
        if (Date.now() - restedAt < settled)
            return;
        Expect.same("the row an opening lands on is not watched ahead until rested on",
            [aheadAsked("footprint"), places.ahead], [0, ""]);
        // Then it rests on Cells, whose rows are kept from the steps into it.
        root.askedBefore = aheadAsked("cells");
        theLauncher.selected = named(places.rows(), "Cells");
        theLauncher.restsOn = theLauncher.selected;
        root.restedAt = Date.now();
        root.waiting = "opened on a row";
    }

    // A place whose rows are kept from a step before is watched ahead by no rest: the step
    // into it draws them as it's taken, and its own watch brings them up to now (B3QV1X,
    // c228b58e).
    property int askedBefore: 0
    function openedOn() {
        if (Date.now() - restedAt < settled)
            return;
        Expect.same("a place whose rows are kept from a step before is watched ahead by no"
            + " rest on its row",
            [places.ahead, aheadAsked("cells") - root.askedBefore,
                watching().includes("row+head of cells")], ["", 0, false]);
        // Then on a cell's row in Cells, whose Return is an act of its own and whose page
        // is the step l or Tab takes: watched ahead as any place a step leads to. The
        // daemon is still making that page, so its answer is out.
        const kelp = named(places.rowsOf("cells"), "Kelp Count");
        root.keptBack = String(kelp?.watches ?? "");
        Expect.same("a cell's row leads with an act of its own and steps to its page, which"
            + " nothing has asked for",
            [kelp?.returnsFirst, root.keptBack.startsWith("cell/"),
                aheadAsked(root.keptBack)], [true, true, 0]);
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Cells") }];
        theLauncher.selected = kelp;
        theLauncher.restsOn = kelp;
        root.restedAt = Date.now();
        root.waiting = "asked ahead, its answer kept back";
    }

    // The page is asked for ahead, by Return's step or l's alike. With its answer out, he
    // steps back and into Footprint, which nothing has watched.
    function aheadKept() {
        const asked = aheadAsked(root.keptBack) > 0;
        if (!asked && Date.now() - restedAt < restWait)
            return;
        Expect.same("a row whose Return is an act of its own has its page watched ahead",
            [asked, places.ahead], [true, root.keptBack]);
        theLauncher.restsOn = null;
        theLauncher.selected = null;
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Footprint") }];
        root.restedAt = Date.now();
        root.waiting = "a step past an answer kept back";
    }

    // The step's watch is asked as the step is taken and its rows come, whatever is asked
    // ahead and unanswered: each place is asked on a line of its own, so the shell waits
    // on nothing. What the daemon does with two asks at once is the daemon's to hold.
    function steppedPast() {
        const rows = places.rowsOf("footprint").length;
        if (rows === 0 && Date.now() - restedAt < restWait)
            return;
        Expect.same("a step's watch is asked at the step and its rows come, though a place"
            + " asked ahead has not answered, which is let go with the step past it, and"
            + " the step says its rows were asked then",
            [aheadAsked("footprint"), rows > 0, root.keptBack in places.watched,
                places.heldLately.includes(root.keptBack), stepsInto("footprint")],
            [1, true, false, false, ["its rows were asked at the step"]]);
        root.keptBack = "";
        // Back in Cells, resting on another cell's row, whose page nothing has asked for.
        const skiff = named(places.rowsOf("cells"), "Skiff Repairs");
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Cells") }];
        root.stepsBefore = stepsTold();
        theLauncher.selected = skiff;
        theLauncher.restsOn = skiff;
        root.restedAt = Date.now();
        root.waiting = "a second row rested on";
    }

    // One place is watched ahead at a time: the page asked ahead before is let go at the
    // daemon as the next rests, since the daemon makes every place watched again at each
    // of its turns and every step waits on that (B3QV1X, 2026-12-15). A rest follows the
    // steps again and they have not changed, so it tells no step. The shell lets it go
    // too, with what it holds: kept, a step into it later drew rows as old as that rest.
    // Then he steps out.
    property int stepsBefore: 0
    property string restedBefore: ""
    readonly property string restedLast: "Keep the Lamp Lit"
    function restedNext() {
        const page = String(theLauncher.restsOn?.watches ?? "");
        const pages = watching().filter(one => one.includes(" of cell/"));
        if (pages.join() !== `row+head of ${page}` && Date.now() - restedAt < restWait)
            return;
        Expect.same(`rested on ${theLauncher.restsOn?.name}, one place is watched ahead, its`
            + " page's rows and head, none rested on before it, nothing kept of that one,"
            + " and the rest tells no step",
            [page.startsWith("cell/"), pages, places.ahead, stepsTold() - root.stepsBefore,
                root.restedBefore in places.watched, places.heldLately.includes(restedBefore)],
            [true, [`row+head of ${page}`], page, 0, false, false]);
        if (theLauncher.restsOn?.name !== restedLast) {
            root.restedBefore = page;
            theLauncher.selected = named(places.rowsOf("cells"), restedLast);
            theLauncher.restsOn = theLauncher.selected;
            root.restedAt = Date.now();
            return;
        }
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        root.turn = -1;
        root.waiting = "rows rested on in turn";
    }

    // Rested on five rows in turn with only Agents held, each one's place kept from a step
    // before: none is watched ahead, the first rest letting go the page that was, so the
    // watches live at the daemon are the top's and Home's record alone.
    readonly property var turns: ["networks", "machines", "health", "footprint", "cells"]
    property int turn: -1
    function restedInTurn() {
        const place = turns[turn] ?? "";
        const live = ["row+head of mycelium", "summary of mycelium"];
        if (turn >= 0 && Date.now() - restedAt < settled)
            return;
        if (turn >= 0) {
            Expect.same(`rested on ${place}, row ${turn + 1} in turn, whose rows are kept, the`
                + " daemon is asked to watch the top alone and no place ahead",
                [watching(), places.ahead, (places.watched[place]?.keys.length ?? 0) > 0],
                [live, "", true]);
        }
        root.turn += 1;
        if (turn < turns.length) {
            theLauncher.selected = places.rows().find(row => row.watches === turns[turn]);
            theLauncher.restsOn = theLauncher.selected;
            root.restedAt = Date.now();
            return;
        }
        // However many rows he rests on in turn, the one place kept for it is the one
        // rested on last, each before it let go with what it holds as the next is watched.
        // None costs a place stepped into: the place watched ahead is kept one past the most.
        const pages = [];
        for (let n = 0; n <= places.keptMost; n += 1)
            pages.push(`cell/AHED0${n}`);
        // He leaves Agents for home with a place watched ahead, and no row rests there: the
        // steps hold no place before or after, so only his leaving lets it go.
        places.watchAhead(pages[0]);
        places.follow();
        const watchedAhead = pages[0] in places.watched;
        theLauncher.held = [];
        Expect.same("a place watched ahead is let go with what it holds as he leaves Agents"
            + " for home",
            [watchedAhead, pages[0] in places.watched, places.ahead], [true, false, ""]);
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        const stepped = Object.keys(places.steppedInto);
        for (const page of pages) {
            places.watchAhead(page);
            places.follow();
        }
        Expect.same("of the places only watched ahead the one rested on last is kept and no"
            + " other, one past the most where the places stepped into fill it, and no rest"
            + " lets go a place he stepped into",
            [places.heldLately.filter(place => !stepped.includes(place) && place !== "cells"),
                places.heldLately.length <= places.keptMost + 1, stepped.length > 1,
                stepped.filter(place => !(place in places.watched))],
            [[pages[pages.length - 1]], true, true, []]);
        // He steps into a cell's page whose answer the daemon is still making.
        const kelp = named(places.rowsOf("cells"), "Kelp Count");
        root.keptBack = String(kelp?.watches ?? "");
        theLauncher.restsOn = null;
        theLauncher.selected = null;
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Cells") }, { row: kelp }];
        root.restedAt = Date.now();
        root.waiting = "a step never answered";
    }

    // A place stepped into and left before its answer came holds nothing, so a rest on
    // its row watches it ahead, as one never stepped into. The rest moving on to another
    // row lets it not go: it is among the places he stepped into, kept by `keptMost`
    // alone. Let go there, a place he had stepped into was asked anew at each rest on
    // its row and never counted among those kept.
    function steppedUnanswered() {
        const page = root.keptBack;
        const asked = watching().includes(`row+head of ${page}`);
        if (!asked && Date.now() - restedAt < restWait)
            return;
        Expect.same("a place stepped into whose answer has not come is one he stepped into"
            + " and holds nothing",
            [page.startsWith("cell/"), asked, places.steppedInto[page], places.keeps(page)],
            [true, true, true, false]);
        theLauncher.held = [{ row: { key: "collection:agents" } },
            { row: named(places.rows(), "Cells") }];
        theLauncher.selected = named(places.rowsOf("cells"), "Kelp Count");
        theLauncher.restsOn = theLauncher.selected;
        const rested = places.ahead;
        const skiff = named(places.rowsOf("cells"), "Skiff Repairs");
        theLauncher.selected = skiff;
        theLauncher.restsOn = skiff;
        Expect.same("rested on while it holds nothing it is watched ahead, and the rest moving"
            + " to another row lets go no place he stepped into",
            [rested, places.ahead, page in places.watched, places.steppedInto[page],
                places.heldLately.includes(page)],
            [page, String(skiff?.watches ?? ""), true, true, true]);
        root.waiting = "the drawer rested on, said";
    }

    // What the launcher shows is said to the daemon whole, as the place or the drawer out
    // changes and never as the selection only moves (the seam's `shown`). Each case here
    // waits on the stand-in hearing what it is owed and on no clock, so one never said
    // fails by name, and one said too often is found in what came before the next.
    property int shownBefore: 0
    property var shownOn: null
    readonly property string skiffOut: "drawer:cell:SKIF01"
    readonly property string kelpOut: "drawer:cell:KELP01"
    function shownRested() {
        if (!shownIs(["cells", skiffOut]))
            return;
        Expect.same("a new connection is told what the launcher shows, no place while no step"
            + " holds Agents, then Agents' top and the drawer of the part rested on, and in"
            + " Cells its place and the drawer of the cell rested on",
            shownSaid().slice(0, 2).concat(shownSaid().slice(-1)),
            [[null, null], ["mycelium", "drawer:mycelium:cells"], ["cells", skiffOut]]);
        root.shownBefore = shownSaid().length;
        root.shownOn = theLauncher.restsOn;
        // The selection moves off the row, resting nowhere yet.
        theLauncher.selected = null;
        theLauncher.restsOn = null;
        root.waiting = "a selection moving";
    }
    // Then, in one turn of the shell, it rests on a row with no drawer and on the cell's
    // again, which comes to what was said last.
    function shownMoving() {
        theLauncher.restsOn = named(places.rowsOf("cells"), "Moving");
        theLauncher.selected = root.shownOn;
        theLauncher.restsOn = root.shownOn;
        root.waiting = "a rest there and back";
    }
    // And then on another cell's row.
    function shownThere() {
        theLauncher.selected = named(places.rowsOf("cells"), "Kelp Count");
        theLauncher.restsOn = theLauncher.selected;
        root.waiting = "the next drawer rested on";
    }
    // The drawer stands while the selection moves, as the place watched ahead does, so an
    // arrow held down a list says one pair, as it rests; and what a turn comes to is said
    // only where it differs from what was said last.
    function shownNext() {
        if (!shownIs(["cells", kelpOut]))
            return;
        Expect.same("a selection that moves says nothing, nor does a turn that comes to what"
            + " was said last, and the next rest says the drawer out there, once",
            shownSaid().slice(root.shownBefore), [["cells", kelpOut]]);
        root.shownBefore = shownSaid().length;
        // A step back to Agents' top, the selection moving as it's taken.
        theLauncher.selected = null;
        theLauncher.restsOn = null;
        theLauncher.held = [{ row: { key: "collection:agents" } }];
        root.waiting = "a step back, said";
    }
    // The row the drawer was out on is no longer under the selection once a step is taken
    // or left. Then it rests on Cells' row at the top, whose drawer is served apart too.
    function shownBack() {
        if (!shownIs(["mycelium", null]))
            return;
        Expect.same("a step back says its place and takes back the drawer that was out, once",
            shownSaid().slice(root.shownBefore), [["mycelium", null]]);
        theLauncher.selected = named(places.rows(), "Cells");
        theLauncher.restsOn = theLauncher.selected;
        root.waiting = "a part rested on, said";
    }
    // The launcher is shut with that drawer out.
    function shownPart() {
        if (!shownIs(["mycelium", "drawer:mycelium:cells"]))
            return;
        root.shownBefore = shownSaid().length;
        theLauncher.open = false;
        root.waiting = "shut, said";
    }
    // Shut, it shows nothing; and the launcher goes on saying it rests on a cell's row.
    function shownShut() {
        if (!shownIs([null, null]))
            return;
        theLauncher.restsOn = root.shownOn;
        root.waiting = "rested on while shut";
    }
    // Opened at home on that row, as on a cell his typing found there, no step holding
    // Agents.
    function shownHome() {
        theLauncher.held = [];
        theLauncher.open = true;
        root.waiting = "a drawer out at home";
    }
    // Its drawer is out beside no place. Then the link to the daemon is made anew, as it is
    // when the daemon starts again.
    function shownAlone() {
        if (!shownIs([null, skiffOut]))
            return;
        Expect.same("shut, it says it shows nothing whatever is said to rest; opened at home,"
            + " the drawer of a row rested on is said beside no place",
            shownSaid().slice(root.shownBefore), [[null, null], [null, skiffOut]]);
        root.shownBefore = shownSaid().length;
        places.home.connectAgain();
        root.waiting = "a new connection";
    }
    // A daemon that started again holds nothing of what was shown, so each new connection
    // is told it whole.
    function shownAgain() {
        if (shownSaid().length === root.shownBefore)
            return;
        Expect.same("a new connection is told again what the launcher shows, as it stands",
            shownSaid().slice(root.shownBefore), [[null, skiffOut]]);
        // The last cases, since a lens stepped into is one more place kept, and the cases
        // before read the places their own steps left kept.
        theLauncher.selected = null;
        theLauncher.restsOn = null;
        root.away = false;
        root.waiting = "a lens's rows";
        lensHeld();
    }
}
