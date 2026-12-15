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
//   quest's session, an agent's window or a branch in Code that a tree
//   with one cell at work in it has out, holds the act Its Cell, which
//   opens that cell's page.
//
// A door is followed as Ctrl+] is, by Return and Ctrl+] alike, so Ctrl+O
// and Ctrl+T come back to the row it was pressed on and no place is lost.
// Tab, which goes into a row's own parts, finds none in a door. One with
// nothing behind it isn't drawn: no row says "0 cells". One pressed
// before Agents has anything for it to stand under stays where it is and
// the foot says Agents is unread.
//
// Each reads a place the agents daemon already serves, over a watch of its
// own held only while its host shows: Machines while he's in Machine, and
// Networks with its fold of repositories at rest while he's in Code. The
// daemon makes a place only while something watches it, so in a host
// these three are made for the doors alone, as the realm moves, and each
// is a connection more to the daemon for the shell's life; a host draws
// its own rows at once all the same, and a repository's door is made
// again, and its host told, only as what it says changes. A repository's
// door is last inside it, under a gap, so it joins when the answer comes
// and moves nothing, and one known from an earlier answer stands there
// unread until this one's, so a way back finds the row it left; with
// nobody answering it stands unread still, the mark for a figure that
// stands there and can't be said. Machine's stands among Machine's rows
// with no gap, one row for as long as its name stands, whose side is
// told as it moves and joins nothing (Provider.qml's sided),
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
import KeyTimes
import "Doors.js" as Doors
import "MeshAddress.js" as MeshAddress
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
    // Ctrl+T, which the launcher does itself for Ctrl+]. Where the walk
    // reaches no row, as before Agents' top has been read once in this
    // shell's life, it stays where it was pressed and the foot says that
    // Agents is unread, with no way back kept: it landed in Agents' top,
    // itself unread, and said nothing, which read as a door that opened
    // the wrong place (B3QV1X, 927138b3). It answers whether it went, so
    // Ctrl+], whose way back the launcher keeps, keeps none of a press
    // that stayed either (Held.js's ofLanding).
    readonly property string unreached: `${Words.name("agents")} ${provider.unread}`
    function through(walk, tagged) {
        const launcher = provider.launcher;
        if (!launcher)
            return false;
        const rows = provider.agents ? walk(provider.agents) : [];
        if (rows.length === 0) {
            console.info("launcher: a door reached no row of Agents");
            launcher.say([["\u21b5", provider.unreached]]);
            return false;
        }
        const came = { held: launcher.held, here: launcher.placeLeft() };
        // The walk ends in the last of them (`onto`), so one pressed inside
        // Agents, as Its Cell on a landing is, goes on from the steps he
        // stands on, where it walked from home (B3QV1X, 2026-12-15).
        launcher.goTo({ trail: ["collection:agents"].concat(rows.slice(0, -1).map(row =>
            launcher.steadyId(row))), onto: rows[rows.length - 1], spot: "" });
        if (tagged)
            launcher.tagsBack = launcher.tagsBack.concat([came]);
        return true;
    }

    // A door's row: named and marked by the words of `id`, saying `items`
    // at its side as the place it opens says them, and going through by
    // `walk`. Its Return is a row of its own that keeps where it was
    // pressed, as a door on one of Agents' pages has, and which says it
    // is the door going through (`through`), not an act its step holds:
    // Tab finds nothing in a door, so the launcher's walk of every row
    // asks none of it inside (Launcher.qml's actless). It changes nothing,
    // which it says, since a row that keeps the launcher and runs is
    // otherwise taken to (Catalogue.js). `more` is what one door has that
    // another hasn't, as the gap a repository's stands under.
    function door(key, id, items, walk, more) {
        const fields = {
            key: key,
            wordsId: id,
            name: Words.name(id),
            glyph: Words.glyph(id),
            verb: Words.verb(id) ?? "more",
            hue: "program",
            stays: true,
            changes: false
        };
        Object.assign(fields, provider.saying(items));
        return provider.thing(Object.assign({}, fields, more, {
            lands: true,
            run: () => provider.through(walk, false),
            returns: provider.thing(Object.assign({}, fields, {
                key: `${key}:door`,
                through: true,
                run: () => provider.through(walk, true)
            }))
        }));
    }
    // What a row says at its side, as the fields of a row that says it.
    function saying(items) {
        return { side: Ready.sideJoined(items), sideItems: items };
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
    // The door is one row for as long as its name stands, and takes no gap:
    // it sits among Machine's rows, and a card whose height moved as it
    // came and went is what the launcher never does (B3QV1X, 927138b3).
    readonly property var machineDoor: {
        const name = provider.hereName;
        if (name === "")
            return null;
        return Object.assign(provider.door(provider.machineKey, provider.machineKey,
            [{ said: provider.unread }], agents => agents.machineWalk(name)), { placedOnly: true });
    }
    things: machineDoor === null ? [] : [machineDoor]
    onThingsChanged: changed()
    // What it says at its side, written out, or "" where there's no door.
    readonly property string machineSays: {
        if (provider.hereName === "")
            return "";
        const row = Doors.hereOf(provider.fresh(machines));
        return JSON.stringify(row === null ? [{ said: provider.unread }] : machines.itemsOf(row));
    }
    onMachineSaysChanged: machineSaid()
    onMachineDoorChanged: machineSaid()
    // Machines tells this machine's row each second it is on screen, its
    // busy share never resting, and the door made anew each time had the
    // launcher join all its choices again for as long as he stood in
    // Machine (a council, 2026-12-15). So the row its `things` hold says
    // its new side in place, which is the row the launcher's own index
    // reads, and the launcher is handed a row made anew to draw where one
    // is held (`sided`), which joins nothing.
    function machineSaid() {
        const door = provider.machineDoor;
        if (door === null || provider.machineSays === "")
            return;
        const says = provider.saying(JSON.parse(provider.machineSays));
        if (door.side === says.side
            && JSON.stringify(door.sideItems) === provider.machineSays)
            return;
        Object.assign(door.returns, says);
        provider.sided(Object.assign({}, Object.assign(door, says)));
    }
    // A step the launcher kept for a way back lists the row it was last
    // handed, and a side told while he was elsewhere reached no step: so
    // back in Machine the door is handed as it stands now, unread until
    // this watch answers, and no figure of the watch before stands there.
    // Once the launcher has set its steps, which this follows. Only where
    // a step held lists it saying something else: a step made as he steps
    // in lists the door itself, as it stands, and handing it then showed
    // Machine a second time for nothing at every step into it (a council,
    // 2026-12-15).
    onInMachineChanged: {
        if (provider.inMachine)
            Qt.callLater(provider.machineHanded);
    }
    function machineHanded() {
        const door = provider.machineDoor;
        if (door === null || !provider.inMachine)
            return;
        // By its side's items alone, which its side is worded from.
        const said = JSON.stringify(door.sideItems);
        const stale = one => one.key === door.key && JSON.stringify(one.sideItems) !== said;
        if ((provider.launcher.held ?? []).some(step => (step.rows ?? []).some(stale)))
            provider.sided(Object.assign({}, door));
    }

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
    // tells nothing; forgotten once an answer holds no network of it. It
    // inherits nothing, as each map here read by another program's words:
    // a repository keyed "constructor" is held as any other, where a plain
    // object read Object's own member as a network kept (Daemon.qml's
    // rows; a council, 2026-12-15).
    readonly property var networkKept: Object.create(null)
    // When each kept network was first found in neither place with both
    // answered, by the repository's key. A network whose last moving cell
    // stops leaves Networks and joins its fold of those at rest, and the
    // two are told on two connections: heard between the two, its door
    // was forgotten and listed away for a moment, under the cursor, just
    // as its cells came to rest. So it is kept unread for `leaving`, and
    // forgotten only where it is still in neither after.
    readonly property var networkLeft: Object.create(null)
    // Set shorter by the cases alone, so none waits a second out.
    property int leaving: 1000
    Timer {
        id: left

        interval: provider.leaving + provider.leaving / 4
        // Each repository still stamped is asked for itself: Code asks
        // only for the one he is in, and a stamp nobody asked about again
        // stood past its while, so a later passing of that network was
        // forgotten at its first asking. Code is told only where a stamp
        // was let go, its door forgotten or found again: a firing that
        // found each still inside its while had Code list its rows again
        // for nothing.
        onTriggered: {
            let letGo = false;
            for (const key of Object.keys(provider.networkLeft)) {
                if (provider.inCode)
                    provider.repositorySays(key);
                else
                    delete provider.networkLeft[key];
                letGo = letGo || !(key in provider.networkLeft);
            }
            if (letGo)
                provider.repositoriesMoved();
        }
    }
    // Whether the network kept for `key`, in neither place now, is one to
    // forget: both watches have answered, and it was in neither a while
    // ago too. `now` is the launcher's own clock's reading (KeyTimes),
    // which no setting of the clock on the wall stretches or skips.
    function networkGone(key, now) {
        if (![networks, rested].every(ready => ready.link?.answeredThisWatch === true)) {
            delete provider.networkLeft[key];
            return false;
        }
        const since = provider.networkLeft[key] ?? now;
        provider.networkLeft[key] = since;
        // Asked again once the while is over, however early a timer fires.
        if (now - since < provider.leaving && !left.running)
            left.restart();
        return now - since >= provider.leaving;
    }
    // What a repository's door says now: the network it opens and its
    // side's items, or null where it has none.
    function repositorySays(key) {
        if (!provider.inCode)
            return null;
        const moving = Doors.networkOf(provider.fresh(networks), key);
        const row = moving ?? Doors.networkOf(provider.fresh(rested), key);
        if (row === null) {
            const kept = provider.networkKept[key];
            if (kept !== undefined && provider.networkGone(key, KeyTimes.now())) {
                delete provider.networkKept[key];
                delete provider.networkLeft[key];
                return null;
            }
            return kept === undefined ? null
                : { name: kept, items: [{ said: provider.unread }] };
        }
        delete provider.networkLeft[key];
        // How many cells leads only a row that says none of them moving:
        // the fold of those at rest also holds a moving network that
        // Networks' fifty rows had no room for, whose tally counts them
        // itself (Doors.js's rests).
        const from = moving ? networks : rested;
        const counted = Doors.rests(row) ? from.itemsOf({ side: (row.note ?? []).slice(0, 1) })
            : [];
        provider.networkKept[key] = String(row.held.name);
        return {
            name: provider.networkKept[key],
            items: counted.concat(from.itemsOf(row))
        };
    }
    // The door each repository last had made, by its key, with what it
    // was made saying: a repository's rows are asked for again and again
    // while he's in it, and a door made at each asking was two rows made
    // anew for one that said the same (ReadyRows' rowActs keeps a row's
    // acts for the same reason).
    readonly property var doorMade: Object.create(null)
    function repositoryDoor(key) {
        return provider.repositoryDoorSaying(key, provider.repositorySays(key));
    }
    // The door of the repository keyed `key` where it says `says`, as
    // repositorySays gave it, so one that has just asked what it says
    // makes it of that.
    function repositoryDoorSaying(key, says) {
        if (says === null) {
            delete provider.doorMade[key];
            return null;
        }
        const said = JSON.stringify(says);
        if (provider.doorMade[key]?.said !== said)
            provider.doorMade[key] = {
                said: said,
                door: provider.door(`${provider.repositoryVerb}:${key}`, provider.repositoryVerb,
                    says.items, agents => agents.networkCellsWalk(says.name), { gap: true })
            };
        return provider.doorMade[key].door;
    }

    // A repository's own `rows` with its door after them (Doors.js),
    // `says` what the door says where the asker has just asked that.
    function withRepositoryDoor(rows, key, says) {
        return Doors.withDoor(rows, says === undefined ? provider.repositoryDoor(key)
            : provider.repositoryDoorSaying(key, says));
    }

    // Its Cell: the act a row elsewhere that is one cell's holds, which
    // opens the page of the cell at `address`, called `name` until its
    // page says what it's called. Null where no address is known, since a
    // door with nothing behind it isn't drawn. It does nothing to the
    // cell, and is listed after what Return does on its row (`withCell`).
    readonly property string cellVerb: "verb:agent:cell"
    function cellAct(address, name) {
        const cell = MeshAddress.capitals(address);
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
            through: true,
            run: () => provider.through(agents => agents.cellWalk(cell, String(name || cell)), true)
        });
    }

    // A row's `acts` with Its Cell where it's second in the row's step
    // (Doors.js), `verb` the verb the row says where its first act may
    // not be what Return does.
    function withCell(acts, address, name, verb) {
        return Doors.withAct(acts, provider.cellAct(address, name), verb);
    }

    // A row's `acts` with Its Cell for the cell at work in the tree at
    // `tree`, its folder as git names it, as a branch in Code that
    // another tree has out holds it: the one session here, running or
    // parked, whose folder is that tree (Doors.js's inTree). Read as the
    // row's step is listed, so a session begun there since joins at the
    // next listing.
    function withTreeCell(acts, tree, verb) {
        const cell = Doors.inTree(Sessions.running.concat(Sessions.parked), tree);
        return cell === null ? acts : provider.withCell(acts, cell.address, cell.title, verb);
    }
}
