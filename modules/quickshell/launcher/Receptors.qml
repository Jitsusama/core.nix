// Receptors, a collection: every receptor of the realms this machine's
// nodes run, as each realm's mycelium node serves them (kind `receptor`,
// mycelium's PROTOCOL.md), told every change as it comes rather than read
// again as the launcher opens. A receptor takes in one outside source for
// the cells, and until now only a session could say whether one was
// reading (Joel, 4 December 2026: "where are we on this?"; 5 December:
// "being live is not enough, we need to integrate them into how i do
// work"). Each row names its source, says what it took in this hour and
// today and how much of that was addressed to him, and how it stands with
// when it last read: those failing first, then those off, in the muted
// colour. Its Return steps into its figures as a page, each copying its
// value, and its drawer says the same, off or not: an off one's figures are
// how he sees since when. A realm whose node isn't answering has its rows
// held as they last stood and said so, first of all, rather than left
// saying "reading" for as long as it is down; one with none held, as a
// node that was never there, is said at home's right and inside, where a
// place holding none would say none. The node says counts and
// times alone, never what was read, so no row here can show a message.
// ReceptorRows.js says each row and drawer.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../When.js" as When
import "NameOrWords.js" as NameOrWords
import "ReceptorRows.js" as Listed

Provider {
    id: provider

    what: Words.of("receptors").what

    // With nothing listed because no node answers, the place stepped into
    // says that, rather than that no receptor is listed; and with some not
    // answering, that none is listed by those that do, so its drawer at
    // home never says there are none flat beside a side naming a node gone.
    collection: Words.collection("receptors",
        emptyState === "" ? {} : { empty: Words.of("receptors", emptyState).empty })

    // The realms this machine's nodes run, as its mycelium configuration
    // names them (home.nix), each node's socket by its realm's name.
    readonly property var realms: settings.realms ?? []

    // Each realm's node, watched whole and then told each change as only
    // what differs. What was held stays held while a node isn't
    // answering, as while a switch restarts it, and how the node stands is
    // kept beside it, so what's held then is said as its last.
    Instantiator {
        model: Quickshell.env("XDG_RUNTIME_DIR") ? provider.realms : []

        Daemon {
            required property string modelData
            readonly property string realm: modelData
            socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/${modelData}.sock`
            kind: "receptor"
            readBy: "receptors"
            changesDiffer: true
            answersWhole: true
            // Its rows are made inside its telling and noted apart from
            // the hearing, as Machines' node does, which says why.
            onRevisionChanged: {
                const keeping = noting();
                telling(() => provider.hear(realm, held));
                noted("keeping", keeping);
            }
            onStateChanged: provider.nodeStood(realm, state)
            Component.onCompleted: provider.nodeStood(realm, state)
            Component.onDestruction: {
                provider.hear(realm, null);
                provider.nodeStood(realm, "");
            }
        }
    }

    // What each realm's node holds, by realm, as the node tells it: none,
    // for a realm whose node is gone.
    property var heldBy: ({})
    function hear(realm, held) {
        heldBy = Object.assign({}, heldBy, { [realm]: held });
    }

    // How each realm's node stands, by realm, in Daemon.qml's words.
    property var nodeStands: ({})
    function nodeStood(realm, state) {
        nodeStands = Object.assign({}, nodeStands, { [realm]: state });
    }
    // The realms whose node isn't answering.
    readonly property var silentRealms: Object.keys(nodeStands)
        .filter(realm => nodeStands[realm] === "not answering")

    // Every record the nodes hold, each under the realm whose socket said
    // it, whatever realm the record names itself, so one realm's node
    // never speaks as another's, and marked silent where that node isn't
    // answering.
    readonly property var records: {
        const all = [];
        for (const realm of Object.keys(heldBy)) {
            const silent = silentRealms.includes(realm);
            for (const record of Object.values(heldBy[realm] ?? {}))
                all.push(Object.assign({}, record, { realm, silent }));
        }
        return all;
    }

    // A figure's or a source's name as the vocabulary says it, and its id
    // for one it doesn't know.
    function figureNamed(id) {
        return Words.name(`receptors:${id}`);
    }

    // What ReceptorRows.js needs to say them: the words, how many realms
    // are listed, now, a part's name, and a moment's day and time as the
    // launcher says them everywhere (When.js).
    function placeNow(listed) {
        const said = Words.of("receptors").said ?? {};
        const realms = {};
        for (const record of listed)
            realms[record.realm] = true;
        return {
            said: said,
            day: (at, now) => When.day(at, now, {
                yesterday: said.yesterday ?? "",
                date: (date, format) => Qt.formatDate(date, format)
            }),
            clock: at => Qt.formatDateTime(new Date(at), "HH:mm"),
            named: provider.figureNamed,
            now: Date.now(),
            realms: Object.keys(realms).length
        };
    }

    // Each receptor's row, made only while the launcher wants them, and
    // then again only for one whose row or drawer would say another
    // thing: a receptor says it read again every round, a minute or so
    // apart, which moves its row only as the minute it names does.
    readonly property var rowsKept: keeper()
    readonly property var all: whileWanted("all", () => {
        const said = Words.of("receptors").said ?? {};
        const listed = Listed.ordered(provider.records, provider.figureNamed);
        const place = provider.placeNow(listed);
        provider.keepingBegun(provider.rowsKept);
        const rows = listed.map(record => {
            const name = Listed.named(record, provider.figureNamed);
            const note = Listed.note(record, place);
            const side = Listed.side(record, place);
            return provider.keptAlike(provider.rowsKept, Listed.rowKey(record),
                [said, name, note, side, record.state, record.since, record.every,
                    record.pid, record.machine, record.wanted, record.silent,
                    record.counts?.addressed],
                () => provider.made(record, place, { name, note, side,
                    sought: Listed.soughtBy(record, place) }));
        });
        provider.keptOnly(provider.rowsKept);
        return rows;
    })
    onAllChanged: changedTo(all)

    // A receptor's row: its drawer, and Return stepping into its figures.
    // One failing wears the alert's colour, and one off, or held from a
    // node that isn't answering, the muted one: never as a row gone, which
    // Return does nothing on and a terminal's show leaves out (#9219's
    // round). Its drawer is worked out as it's asked for, or as he steps
    // in, once a day: a row is kept while what it says stands, which for
    // one off may be days, and the drawer says its moments by their day. It
    // says it is a thing, since the drawer goes by kind and never by what
    // a row holds (Launcher.qml's detailed): without that word its drawer
    // was never shown, and the walk of every row named it as holding one
    // for nothing.
    function made(record, place, said) {
        let drawn = null;
        let drawnOn = "";
        const later = () => {
            const today = new Date().toDateString();
            if (drawn === null || drawnOn !== today) {
                drawnOn = today;
                drawn = Listed.drawer(record, Object.assign({}, place, { now: Date.now() }));
            }
            return drawn;
        };
        const way = Listed.way(record);
        const row = thingRow({
            thing: true,
            key: Listed.rowKey(record),
            name: said.name,
            note: said.note,
            side: said.side,
            glyph: Words.glyph("receptors"),
            hue: way === "failing" ? "alert"
                : way === "off" || way === "silent" ? "muted" : "machine",
            drawer: later
        }, () => provider.inside(record, later()));
        let also = null;
        Object.defineProperty(row, "also", {
            enumerable: true,
            get: () => also ?? (also = Fuzzy.kept(said.sought))
        });
        return row;
    }

    // Its figures as a page, each copying its value.
    function inside(record, drawn) {
        return drawn.facts.map(fact => copyRow({
            key: `${Listed.rowKey(record)}:${fact.label}`,
            name: fact.label,
            side: fact.value,
            copy: fact.value
        }));
    }

    // Found by its name, or by how it stands (NameOrWords.js, ReceptorRows.js's
    // soughtBy).
    function search(typed) {
        return NameOrWords.found(all, typed);
    }

    function everything() {
        return standing("all", all).slice();
    }

    // The realms whose node isn't answering with no receptor held to say
    // so on (ReceptorRows.js's unheard), a line each: a string, which says
    // it changed only as the realms do, where a list would at every record.
    readonly property string unheard: Listed.unheard(silentRealms, records).join("\n")
    // Those realms as a list, made again only as that string changes.
    readonly property var unheardRealms: unheard === "" ? [] : unheard.split("\n")
    // Which sentence for holding none that leaves the place saying
    // (ReceptorRows.js's emptyState).
    readonly property string emptyState: Listed.emptyState(unheardRealms.length, realms.length)
    // Home's row says it again as a node goes or answers with none listed.
    onUnheardChanged: changed()
    // What the head says of Receptors while it's entered (Launcher.qml
    // reads both): the realms no row speaks for. Where no realm is heard
    // it presses, in a find's count's stead, as Windows says its daemon
    // isn't answering. Beside a realm that is heard it's said in part,
    // after the place's ask and giving way to a find's count: pressing
    // there, it hid the count and the ask over rows that were whole for as
    // long as that node stayed away, which on a machine joined to a realm
    // with no node here is for good (a council, 2026-12-09).
    readonly property string unheardTold: Listed.unheardSaid(
        { unheard: unheardRealms, realms: realms.length }, Words.of("receptors").said ?? {})
    readonly property string pressing: emptyState === "silent" ? unheardTold : ""
    readonly property string inPart: emptyState === "partial" ? unheardTold : ""

    // "1 failing, 5 reading, 1 quiet", those that want a look first, then
    // each realm whose node isn't answering with no row to say so on.
    function counted() {
        const said = Words.of("receptors").said ?? {};
        // Read from `unheard` itself, whose change is what says this again:
        // the list made of it may not be made anew yet as that's told.
        const told = Listed.counted(provider.records, said, {
            unheard: unheard === "" ? [] : unheard.split("\n"), realms: realms.length });
        return told !== "" ? told : "empty";
    }

    // With none listed and a node not answering, home's row says so at its
    // right: a place's count gives way to its word for holding none while
    // it holds nothing (PlaceRow.js's side), so said only where it's asked
    // how many it holds, a realm whose node was never there still read
    // "none" on the screen (a council, 2026-12-09). None listed is no row
    // made, so a record naming no source, which makes none, doesn't count.
    function homeSays() {
        return !records.some(Listed.sourced) && unheard !== "" ? counted() : null;
    }
}
