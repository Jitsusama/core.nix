// The doors into Agents from the launcher's other places, and no place of
// its own (Joel, 2026-12-14: the agents' places are "not well enough
// integrated with what i am doing in the launcher", he wants "drilling
// in/out and cross linking"). Three kinds, each named for the place it
// opens and saying that place's own line, so it's worth reading unpressed:
//
// - Machine holds Cells, saying this machine's row as Agents' Machines
//   says it, which opens that machine's page.
// - A repository in Code holds Cells, saying its network's row as Agents'
//   Networks says it, or as its fold of repositories at rest does, which
//   opens the cells of that network.
// - A row elsewhere that is one cell's, as a landing, a run, a job, a
//   quest's session or an agent's window, holds the act Its Cell, which
//   opens that cell's page.
//
// A door is followed as Ctrl+] is, by Return and Ctrl+] alike, so Ctrl+O
// and Ctrl+T come back to the row it was pressed on and no place is lost.
// Tab, which goes into a row's own parts, finds none in a door. One with
// nothing behind it isn't drawn: no row says "0 cells".
//
// Each reads a place the agents daemon already serves, over a watch of its
// own held only while its host shows: Machines while he's in Machine, and
// Networks with its fold of repositories at rest while he's in Code. The
// daemon makes a place only while something watches it, so in a host
// these three are made for the doors alone, as the realm moves, and each
// is a connection more to the daemon for the shell's life; a host draws
// its own rows at once all the same, and a door is made again, and its
// host told, only as what it says changes. A repository's door is last
// inside it, so it joins when the answer comes and moves nothing, and
// one known from an earlier answer stands there unread until this one's,
// so a way back finds the row it left. Machine's stands among Machine's rows,
// and the launcher makes a step's rows before the step is held, so a row
// offered only in Machine would join last at every opening: it's offered
// wherever the launcher is, unread, once an opening found cells here, is
// found by its place alone (`placedOnly`), and joins last only the first
// time. Shut, nothing is watched. Which network is a repository's is the daemon's to say (its
// row's `held.repository`, a key its cells' trees say, matched to the
// key Code keys the repository by); nothing here spells a network's
// name, and whether this machine holds a cell is the daemon's number.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import "Doors.js" as Doors
import "ReadyRows.js" as Ready

Provider {
    id: provider

    // The agents daemon's socket, which Agents' own places are watched on.
    readonly property string socket: `${Quickshell.env("XDG_RUNTIME_DIR")
        ?? ""}/daemons/agents.sock`

    function source(name) {
        return (provider.launcher?.sources ?? []).find(one => one.settings.name === name) ?? null;
    }
    // Agents, whose places the doors open and whose walks reach them.
    readonly property var agents: source("agents")

    // Whether he's in Machine, at its own rows or deeper, and so whether
    // Machines is watched; and whether he's in Code, and so Networks.
    readonly property bool inMachine: provider.launcher !== null && provider.openHere()
        && (provider.launcher.held ?? []).some(step => step.row?.category?.id === "computer")
    // In Code is at its own rows or inside a row it serves, since a
    // repository found from home is stepped into with Code never held.
    readonly property bool inCode: provider.launcher !== null && provider.openHere()
        && (provider.launcher.held ?? []).some(step => step.row?.from?.settings?.name === "code"
            || String(step.row?.servedKey ?? "").startsWith("row:code:"))

    ReadyRows {
        id: machines

        socket: provider.socket
        place: "machines"
        live: provider.inMachine
        paced: provider.launcher
        maker: provider
        drawn: provider.launcherOpen
    }
    ReadyRows {
        id: networks

        socket: provider.socket
        place: "networks"
        live: provider.inCode
        paced: provider.launcher
        maker: provider
        drawn: provider.launcherOpen
        onHeard: provider.repositoriesMoved()
    }
    // The repositories whose cells all rest: quiet cells are work he wants
    // to find again, so their repository keeps its door (B3QV1X, 674d4e5e).
    ReadyRows {
        id: rested

        socket: provider.socket
        place: "networks/rest/repository"
        live: provider.inCode
        paced: provider.launcher
        maker: provider
        drawn: provider.launcherOpen
        onHeard: provider.repositoriesMoved()
    }

    // The rows a place serves, in its order, but only those read whole in
    // the watch now running: a row held from an earlier opening may be of
    // cells that have since moved on, and a door says no old figure.
    function fresh(ready) {
        void ready.placings;
        return ready.link?.answeredThisWatch !== true ? []
            : ready.keys.map(key => ready.served(key)).filter(row => row !== null);
    }

    // Told as the rows a repository's door is made of move, so Code asks
    // the repository he's in for its rows again: as a watch's rows change,
    // and as its whole answer is in, which the connection says only after
    // it has told the rows of that answer.
    signal repositoriesMoved
    Connections {
        target: networks.link

        function onAnsweredThisWatchChanged() {
            provider.repositoriesMoved();
        }
    }
    Connections {
        target: rested.link

        function onAnsweredThisWatchChanged() {
            provider.repositoriesMoved();
        }
    }

    // Goes through a door: into Agents by the rows `walk` gives, made as
    // it's pressed since a walk offers its page to Agents, as one jump, so
    // Ctrl+O comes back in one. `tagged` keeps where it was pressed for
    // Ctrl+T, which the launcher does itself for Ctrl+]. Where the
    // daemon serves no such part now, it lands in Agents itself rather
    // than nowhere, since a press must never do nothing.
    function through(walk, tagged) {
        const launcher = provider.launcher;
        if (!launcher)
            return;
        const rows = provider.agents ? walk(provider.agents) : [];
        const came = { held: launcher.held, here: launcher.placeLeft() };
        launcher.goTo({ trail: ["collection:agents"].concat(rows.map(row =>
            launcher.steadyId(row))), spot: "" });
        if (tagged)
            launcher.tagsBack = launcher.tagsBack.concat([came]);
    }

    // A door's row: named and marked by the words of `id`, saying `items`
    // at its side as the place it opens says them, and going through by
    // `walk`. Its Return is a row of its own that keeps where it was
    // pressed, as a door on one of Agents' pages has. It changes nothing,
    // which it says, since a row that keeps the launcher and runs is
    // otherwise taken to (Catalogue.js).
    function door(key, id, items, walk) {
        const fields = {
            key: key,
            wordsId: id,
            name: Words.name(id),
            glyph: Words.glyph(id),
            verb: Words.verb(id) ?? "more",
            hue: "program",
            side: Ready.sideJoined(items),
            sideItems: items,
            stays: true,
            changes: false
        };
        return provider.thing(Object.assign({}, fields, {
            lands: true,
            gap: true,
            run: () => provider.through(walk, false),
            returns: provider.thing(Object.assign({}, fields, {
                key: `${key}:door`,
                run: () => provider.through(walk, true)
            }))
        }));
    }

    // The name the node last called this machine while it held a cell,
    // kept for the shell's life: a row that joins a place a moment after
    // the rest is listed last there (Steady.js), so Machine's Cells
    // stands in its place from an opening's first frame only where it's
    // known to be there before Machine is stepped into. Its figures aren't
    // kept, and it's forgotten once an answer says the machine holds none.
    property string hereName: ""
    function hereKept() {
        if (machines.link?.answeredThisWatch === true)
            provider.hereName = String(Doors.hereOf(provider.fresh(machines))?.held.name ?? "");
    }
    Connections {
        target: machines

        function onHeard() {
            provider.hereKept();
        }
    }
    Connections {
        target: machines.link

        function onAnsweredThisWatchChanged() {
            provider.hereKept();
        }
    }

    // Machine's Cells: this machine's row as Machines says it, its rate
    // too, opening its page by the name the node calls it. Unread until
    // the watch of the opening he's in Machine in answers, and so unread
    // wherever else the launcher is, where only Machine's holding it finds
    // it: typed at home, "cells" is Agents' Cells alone. None while the
    // node hasn't said this machine holds a cell.
    readonly property string machineKey: "cells:here"
    readonly property string unread: String(Words.of("agents").said?.unread ?? "")
    // What it says, written out: Machines tells every machine's row as its
    // rate moves, and a door made anew each time would have the launcher
    // join all its choices again for a row that says the same (it hears a
    // source's rows change, not what they say). Empty where there's none.
    readonly property string machineSays: {
        const name = provider.hereName;
        if (name === "")
            return "";
        const row = Doors.hereOf(provider.fresh(machines));
        return JSON.stringify({
            name: name,
            items: row === null ? [{ said: provider.unread }] : machines.itemsOf(row)
        });
    }
    readonly property var machineDoor: {
        if (provider.machineSays === "")
            return null;
        const says = JSON.parse(provider.machineSays);
        return Object.assign(provider.door(provider.machineKey, provider.machineKey,
            says.items, agents => agents.machineWalk(says.name)), { placedOnly: true });
    }
    things: machineDoor === null ? [] : [machineDoor]
    onThingsChanged: changed()

    // A repository's Cells, for the repository Code keys `key`: its
    // network's row as Networks says it, or for one whose cells all rest
    // how many they are and when it was last heard from, as its fold
    // says it. It opens that network's cells. Null for a repository no
    // cell works in. Until both watches of this opening have answered, one
    // an earlier answer found stands unread, as Machine's does, so Ctrl+O
    // back to it finds its row still there; any other is null till then.
    readonly property string repositoryVerb: "verb:code:cells"
    // The network each repository's door last opened, by the repository's
    // key, kept for the shell's life and written in place, so keeping one
    // tells nothing; forgotten once an answer holds no network of it.
    readonly property var networkKept: ({})
    // What a repository's door says now: the network it opens and its
    // side's items, or null where it has none.
    function repositorySays(key) {
        if (!provider.inCode)
            return null;
        const moving = Doors.networkOf(provider.fresh(networks), key);
        const row = moving ?? Doors.networkOf(provider.fresh(rested), key);
        if (row === null) {
            if ([networks, rested].every(ready => ready.link?.answeredThisWatch === true))
                delete provider.networkKept[key];
            const kept = provider.networkKept[key];
            return kept === undefined ? null
                : { name: kept, items: [{ said: provider.unread }] };
        }
        const counted = moving ? [] : rested.itemsOf({ side: (row.note ?? []).slice(0, 1) });
        provider.networkKept[key] = String(row.held.name);
        return {
            name: provider.networkKept[key],
            items: counted.concat((moving ? networks : rested).itemsOf(row))
        };
    }
    function repositoryDoor(key) {
        const says = provider.repositorySays(key);
        return says === null ? null
            : provider.door(`${provider.repositoryVerb}:${key}`, provider.repositoryVerb,
                says.items, agents => agents.networkCellsWalk(says.name));
    }

    // A repository's own `rows` with its door after them (Doors.js).
    function withRepositoryDoor(rows, key) {
        return Doors.withDoor(rows, provider.repositoryDoor(key));
    }

    // Its Cell: the act a row elsewhere that is one cell's holds, which
    // opens the page of the cell at `address`, called `name` until its
    // page says what it's called. Null where no address is known, since a
    // door with nothing behind it isn't drawn. It does nothing to the
    // cell, and is listed after what Return does on its row (`withCell`).
    readonly property string cellVerb: "verb:agent:cell"
    function cellAct(address, name) {
        const cell = String(address ?? "").toUpperCase();
        if (cell === "" || provider.agents === null)
            return null;
        return provider.thing({
            key: `${provider.cellVerb}:${cell}`,
            wordsId: provider.cellVerb,
            name: Words.name(provider.cellVerb),
            glyph: Words.glyph(provider.cellVerb),
            verb: Words.verb(provider.cellVerb),
            hue: "action",
            stays: true,
            changes: false,
            run: () => provider.through(agents => agents.cellWalk(cell, String(name || cell)), true)
        });
    }

    // A row's `acts` with Its Cell where it's second in the row's step
    // (Doors.js), `verb` the verb the row says where its first act may
    // not be what Return does.
    function withCell(acts, address, name, verb) {
        return Doors.withAct(acts, provider.cellAct(address, name), verb);
    }
}
