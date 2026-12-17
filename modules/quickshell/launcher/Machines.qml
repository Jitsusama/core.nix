// Machines, a collection: every machine of the realms this one links, as
// each realm's mycelium node serves them (kind `machine`, mycelium's
// PROTOCOL.md), told every change as it comes rather than read again as
// the launcher opens. This machine comes first and its Return opens the
// Machine place, one place per thing; each other one says what it is and
// how it stands, and its Return steps into its figures as a page, each
// copying its value, then its acts: Start a Session Here, Update It, which
// asks once on the command line, and Copy the Name. Every row, this
// machine's too, has the same drawer of its figures. One out of reach dims,
// says since when and offers no act (VKCF3Z's rulings of 2026-11-07, in
// KP0L6A's design-machines.md, and 2026-11-09).
// RealmMachines.js says each row and drawer, and how an update ended.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../When.js" as When
import "NameOrWords.js" as NameOrWords
import "RealmMachines.js" as Listed

Provider {
    id: provider

    what: Words.of("machines").what

    collection: Words.collection("machines")

    // The realms this machine's nodes run, as its mycelium configuration
    // names them (home.nix), each node's socket by its realm's name.
    readonly property var realms: settings.realms ?? []

    // Each realm's node, watched whole and then told each change as only
    // what differs. What was held stays held while a node isn't
    // answering, as while a switch restarts it.
    Instantiator {
        id: nodes
        model: Quickshell.env("XDG_RUNTIME_DIR") ? provider.realms : []

        Daemon {
            id: node
            required property string modelData
            readonly property string realm: modelData
            socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/${modelData}.sock`
            kind: "machine"
            readBy: "machines"
            changesDiffer: true
            answersWhole: true
            // Kept inside its telling and noted, so a stall hearing one of
            // its lines says the rows made of it apart from the hearing.
            onRevisionChanged: {
                const keeping = noting();
                telling(() => provider.hear(realm, held));
                noted("keeping", keeping);
            }
            Component.onDestruction: provider.hear(realm, null)

            // An update of one of its machines, asked on this node's own
            // connection, answered once its updater says how it ended.
            Connections {
                target: provider

                function onUpdateAsked(realm, machine) {
                    if (realm !== node.realm)
                        return;
                    node.find({ ask: "update", machine: machine }, answer => {
                        provider.updating = "";
                        Report.say(Listed.updateEnded(machine, answer,
                            Words.of("machines").said ?? {}));
                    });
                }
            }
        }
    }

    // What each realm's node holds, by realm, told by the node itself as
    // it changes, since an Instantiator's objects are only QObjects to the
    // linter, which can't see a Daemon's records on one.
    property var heldBy: ({})
    function hear(realm, held) {
        const next = Object.assign({}, heldBy);
        if (held)
            next[realm] = held;
        else
            delete next[realm];
        heldBy = next;
    }

    // Every record the nodes hold, each with the realm that said it. A
    // node too old to list this machine leaves it out, so it's said from
    // what the shell knows of itself, its name, until one does. Each is
    // kept as the same object while its node keeps its record, as a
    // Daemon keeps one a change didn't touch, so `all` can tell which
    // machines a change named. Kept in a plain object, so keeping
    // notifies nothing.
    readonly property var tagged: ({ held: {} })
    readonly property var records: {
        const all = [];
        const next = {};
        for (const realm of Object.keys(heldBy)) {
            for (const record of Object.values(heldBy[realm])) {
                const at = `${realm}\u0000${record.key ?? record.name}`;
                const before = provider.tagged.held[at];
                const copy = before !== undefined && before.record === record ? before.copy
                    : Object.assign({}, record, { realm });
                next[at] = { record: record, copy: copy };
                all.push(copy);
            }
        }
        provider.tagged.held = next;
        if (Sessions.machine !== "" && !all.some(record => record.here === true))
            all.push({ name: Sessions.machine, here: true, state: "ready",
                realm: Sessions.realm, measured_at: new Date().toISOString() });
        return all;
    }

    // The row a mycelium:machine/ link lands on, by its key, or none for a
    // name no node lists (RealmMachines.js's linked).
    function linked(said) {
        return Listed.linked(records, said);
    }

    // Whether a row is the one that link's key lands on (RealmMachines.js's lands).
    function lands(key) {
        return Listed.lands(key);
    }

    // What RealmMachines.js needs to say them: the words, the realms, now, this
    // machine's core, how the disk guard bands a disk, and a moment's day and
    // time as the launcher says them everywhere (When.js).
    function placeNow(listed) {
        const here = listed.find(record => record.here === true);
        const said = Words.of("machines").said ?? {};
        return {
            said: said,
            day: (at, now) => When.day(at, now, {
                yesterday: said.yesterday ?? "",
                date: (date, format) => Qt.formatDate(date, format)
            }),
            clock: at => Qt.formatDateTime(new Date(at), "HH:mm"),
            named: id => Words.name(`machines:${id}`),
            now: Date.now(),
            realms: realms.length,
            core: here?.updated?.followed?.core ?? "",
            band: band => (band === "" || band === "healthy" ? ""
                : (Words.of("machine:disk").said ?? {})[band] ?? band)
        };
    }

    // Each machine's row, made only while the launcher wants them, and
    // then again only for a machine whose row would say another thing, or
    // as the words move. Shut on Joel's shell, every node change made all
    // four rows again: 100 rows in four minutes, for nobody (2026-11-15).
    // A node tells a change at each measuring, which moves nothing a row
    // says, so made again whenever its record changed, every row was made
    // again at each waking, 3 ms for 50 machines on a cloud machine
    // (2026-12-08): what a row says is worked out, a tenth of that, and
    // its row stands while that's the same. Its drawer and what a step in
    // holds read the machine as it's listed then (`stands`).
    readonly property var rowsKept: keeper()
    readonly property var stands: ({ by: {}, place: null })
    readonly property var all: whileWanted("all", () => {
        const listed = Listed.ordered(provider.records);
        const place = provider.placeNow(listed);
        const by = {};
        for (const record of listed)
            by[record.name] = record;
        provider.stands.by = by;
        provider.stands.place = place;
        provider.keepingBegun(provider.rowsKept);
        const rows = listed.map(record => {
            const here = record.here === true;
            const said = here ? provider.hereSays(record, place) : provider.rowSays(record, place);
            return provider.keptAlike(provider.rowsKept, record.name,
                [place.said, here].concat(said.parts),
                () => (here ? provider.hereRow(record, place, said)
                    : provider.made(record, place, said)));
        });
        provider.keptOnly(provider.rowsKept);
        return rows;
    })
    onAllChanged: changedTo(all)

    // The record and place a row of the machine `name` reads as it's asked:
    // those it's listed with now, or, listed no more, those it was made of.
    function standsOf(name, record, place) {
        const now = stands.by[name];
        return now === undefined ? { record, place }
            : { record: now, place: stands.place };
    }

    // What this machine's row says, and another's: all its row is made of,
    // so the row stands while each of its `parts` reads the same. Whether
    // another is reached is no part of its own, since its side says it.
    function hereSays(record, place) {
        const items = Listed.hereItems(record, place);
        return { items, parts: [JSON.stringify(items)] };
    }
    function rowSays(record, place) {
        const note = Listed.note(record, place);
        const side = Listed.side(record, place);
        const gone = !Listed.reached(record);
        return { note, side, gone, parts: [note, side] };
    }

    // This machine: Return opens the Machine place, one place per thing,
    // and its drawer is every machine's, one component per thing, worked
    // out as it's asked for (RealmMachines.js's drawerLater). Its side
    // leads with what tells it apart, what it is giving way first.
    function hereRow(record, place, said) {
        const items = said.items;
        const name = record.name;
        const row = member({
            thing: true,
            key: Listed.rowKey(record.name),
            name: record.name,
            side: items.map(item => item.said).join(" \u00b7 "),
            sideItems: items,
            drawer: Listed.drawerLater(() => provider.standsOf(name, record, place)),
            glyph: Words.glyph("machines"),
            hue: "machine",
            verb: "go to",
            trail: ["category:computer"],
            spot: "",
            stays: true,
            changes: false,
            run: () => provider.launcher?.goTo(row)
        });
        return row;
    }

    // Another machine: its drawer, and Return stepping into its figures,
    // then Copy the Name. Out of reach, it dims and offers no act. Its
    // drawer is worked out as it's asked for, or as he steps in, of the
    // machine as it's listed then. It says it is a thing, as this
    // machine's row does, since the drawer goes by kind and never by what
    // a row holds (Launcher.qml's detailed): without that word another
    // machine's drawer was held and never shown, which no walk met, the
    // sandbox listing this machine alone (a council on #9232, 9 Dec).
    function made(record, place, said) {
        const name = record.name;
        const later = Listed.drawerLater(() => provider.standsOf(name, record, place));
        const row = thingRow({
            thing: true,
            key: Listed.rowKey(name),
            name: name,
            note: said.note,
            side: said.side,
            glyph: Words.glyph("machines"),
            gone: said.gone,
            drawer: later
        }, () => provider.inside(provider.standsOf(name, record, place).record, later()));
        let also = null;
        Object.defineProperty(row, "also", {
            enumerable: true,
            get: () => also ?? (also = Fuzzy.kept(`${row.note} ${row.side}`))
        });
        return row;
    }

    // Its figures as a page, each copying its value, then its acts, the
    // last Copy the Name.
    function inside(record, drawn) {
        const acts = Listed.reached(record) ? [startHere(record), updateIt(record)] : [];
        return drawn.facts.map(fact => copyRow(Object.assign({
            key: `machines:${record.name}:${fact.label}`,
            name: fact.label,
            side: fact.value,
            copy: fact.value
        }, fact.mark ? { glyph: Words.glyph(fact.mark) } : {}))).concat(acts, [copyRow({
            key: `verb:machines:copy-name:${record.name}`,
            name: Words.name("verb:machines:copy-name"),
            verb: Words.verb("verb:machines:copy-name"),
            glyph: Words.glyph("verb:machines:copy-name"),
            hue: "action",
            figure: false,
            plain: false,
            copy: record.name
        })]);
    }

    // Starts a session there with no folder named, which its node begins
    // at that machine's home, held by its node, its window opening here.
    // Only another machine's row holds it, this one's going to the Machine
    // place. It named this machine's home, which the node reads as the
    // home there on any machine, so nothing was said by naming it, and it
    // needed the record to say a room apart, where none is named either
    // (a council, 2026-12-10). Its note is the realm it starts in, while
    // two or more are linked, by which the start says he chose it
    // (Sessions.qml's realmDrawn): `press` is what the row showed.
    function startHere(record) {
        const id = "verb:machines:start";
        return thing({
            key: `${id}:${record.name}`,
            name: Words.name(id),
            verb: Words.verb(id),
            glyph: Words.glyph(id),
            hue: "action",
            note: Sessions.realmDrawn(record.realm),
            later: true,
            run: press => Sessions.startOn(record.name, "", "", { among: record.realm, press })
        });
    }

    // The machine whose update is going now, or "": one at a time, since
    // each takes minutes and says how it ended on its own.
    property string updating: ""

    // Updates it to its configuration's main, which can't be taken back,
    // so it asks once on the command line as every costly act does (its
    // :install), the act on its thing: "Update skiff?", a second Return
    // doing it (docs/design.md's Undo; VKCF3Z, 2026-11-09). While it goes,
    // its foot says so.
    function updateIt(record) {
        const id = "verb:machines:update";
        const said = Words.of("machines").said ?? {};
        const going = () => (provider.updating === record.name ? said.updating : "");
        return thing({
            key: `${id}:${record.name}`,
            name: Words.name(id),
            verb: Words.verb(id),
            glyph: Words.glyph(id),
            hue: "action",
            stays: true,
            state: going,
            gone: updating !== "",
            asked: String(Words.of(id).asked ?? "").replace("{name}", record.name),
            run: () => provider.update(record)
        });
    }

    // Asks its realm's node to update it over the node's held socket,
    // rather than starting a program to ask it, as the launcher starts
    // none to get or do anything. A realm no node answers for says so.
    signal updateAsked(string realm, string machine)
    function update(record) {
        if (updating !== "")
            return;
        if (!realms.includes(record.realm)) {
            Report.say(Listed.updateEnded(record.name, null, Words.of("machines").said ?? {}));
            return;
        }
        updating = record.name;
        updateAsked(record.realm, record.name);
    }

    // Found by its name, or by its note and side (NameOrWords.js).
    function search(typed) {
        return NameOrWords.found(all, typed);
    }

    function everything() {
        return standing("all", all).slice();
    }

    // "2 reached, 1 out of reach", this machine not among them.
    function counted() {
        const others = all.filter(row => !row.key.endsWith(`:${Sessions.machine}`));
        if (others.length === 0)
            return "empty";
        const said = Words.of("machines").said ?? {};
        const gone = others.filter(row => row.gone === true).length;
        const fill = (key, count) => String(said[key] ?? "").replace("{count}", count);
        return [fill("count", others.length - gone), gone > 0 ? fill("gone", gone) : ""]
            .filter(part => part !== "").join(", ");
    }
}
