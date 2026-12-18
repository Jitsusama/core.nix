// The doors into Agents from the launcher's other places, and no place of
// its own (Joel, 2026-12-14: the agents' places are "not well enough
// integrated with what i am doing in the launcher", he wants "drilling
// in/out and cross linking"). Six kinds, a door named for the place it
// opens and saying that place's own line, so it's worth reading unpressed,
// and an act for the one thing its row is of:
//
// - Machine holds Cells, saying this machine's row as Agents' Machines
//   says it, which opens that machine's page.
// - A repository in Code holds Cells, saying its network's row as Agents'
//   Networks says it, or as its fold of repositories at rest does, which
//   opens the cells of that network.
// - A budget in AI Spend holds Cells, saying the line of the place that
//   lists the cells drawing on it, which it opens.
// - A row elsewhere that is one cell's, as a landing, a run, a job, a
//   quest's session, an agent's window or a branch in Code that a tree
//   with one cell at work in it has out, holds the act Its Cell, which
//   opens that cell's page.
// - AI Spend holds By Cell last among its own rows, saying the line of
//   the place that lists every cell by what it spent today, which it
//   opens.
// - A row of a cut in AI Spend, which is one session's, one machine's or
//   one repository's, holds Its Cell, Its Machine or Its Network, which
//   opens that cell's page, that machine's or that repository's
//   network's. Where each leads is the agents daemon's to say, asked of
//   every such thing AI Spend lists at once (its ask `doors`), and a
//   thing it names no place for holds no act: its row stays a figure.
//   Its Machines row, rent's, says Agents' Machines itself, where what
//   idles is said, and holds the act Machines, which opens it.
//
// A look in For You that names a place of the launcher's goes there as a
// door does (toPlace), though it is no door's row: its row is the look's.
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
// Long because every door is made and gone through the one way (`door`,
// `leading`, `through`) over the one Agents, and each host finds them as
// the one source `doors`: split by host, each part would be handed the
// others' maker and walk, and a host would look for its doors in two.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import QtQuick
import KeyTimes
import "Doors.js" as Doors
import "MeshAddress.js" as MeshAddress
import "Reached.js" as Reached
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

    // Goes to the place of the launcher's that a look names (`said`, what
    // follows its link's scheme), from its row in For You, and says how it
    // went. Walked as a link from outside is (Launcher.qml's showPlace),
    // by the rows Agents gives for it (its placeWalk), made as it's
    // pressed, or onto a hypha's or a budget's own row where it is the
    // launcher's; but with the launcher up and his, which a link asked
    // over is refused. Where it was pressed is kept for Ctrl+T, as a
    // door's Return keeps it. "unlisted" where Agents has no such place
    // now, a cell no session here goes by, a hypha or a budget not listed
    // or a part not read yet, and nothing moved; "short" where the walk
    // stopped before the place, a row gone between the ask and the walk,
    // which Ctrl+T comes back from all the same; else "went".
    function toPlace(said) {
        const launcher = provider.launcher;
        const walk = launcher ? provider.agents?.placeWalk(said) ?? null : null;
        if (walk === null)
            return "unlisted";
        const came = { held: launcher.held, here: launcher.placeLeft() };
        const id = row => launcher.steadyId(row);
        const trail = ["collection:agents"].concat(walk.rows.map(id));
        if (walk.lands === null) {
            launcher.goTo({ trail: trail, spot: "" });
        } else {
            const spot = id(walk.lands);
            launcher.intoOn(walk.collection, row => id(row) === spot);
        }
        launcher.tagsBack = launcher.tagsBack.concat([came]);
        return walk.lands !== null || Reached.reached(launcher.held.map(step => id(step.row)),
            trail) ? "went" : "short";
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
        return provider.leading(provider.cellVerb, cell,
            agents => agents.cellWalk(cell, String(name || cell)));
    }
    // An act a row holds that only goes to the page in Agents of the one
    // thing the row is of, `to`, by `walk`: named and marked by the words
    // of `id`, keeping where it was pressed, and changing nothing.
    function leading(id, to, walk) {
        return provider.thing({
            key: `${id}:${to}`,
            wordsId: id,
            name: Words.name(id),
            glyph: Words.glyph(id),
            verb: Words.verb(id) ?? "more",
            hue: "action",
            stays: true,
            changes: false,
            through: true,
            run: () => provider.through(walk, true)
        });
    }

    // A row's `acts` with Its Cell where it's second in the row's step
    // (Doors.js), `verb` the verb the row says where its first act may
    // not be what Return does.
    function withCell(acts, address, name, verb) {
        return Doors.withAct(acts, provider.cellAct(address, name), verb);
    }

    // A budget in AI Spend holds Cells, the door to the cells that draw on
    // it (the daemon's `lens/budget/<name>`), saying that place's own
    // line. Each budget's place is watched only while he's inside
    // Budgets, AI Spend's row or Agents' own of it, the first eight of
    // them by name, so a budget's row knows
    // whether it holds a door before he steps into it: one whose acts lie
    // all on its row is stepped into only where a door stands inside. The
    // door is last under a gap, as a repository's is, and one an earlier
    // answer found stands unread until this one's, so a way back finds
    // the row it left. A budget no live cell draws on has none.
    readonly property string budgetVerb: "spend:cells"
    readonly property int budgetsMost: 8
    // The steps he holds that are AI Spend's Budgets, said as "", or a
    // budget inside it, by its name, as the rows made there say
    // (budgetDoored).
    readonly property var budgetSteps: provider.launcher === null || !provider.openHere() ? []
        : (provider.launcher.held ?? []).map(step => step.row?.doorBudget)
            .filter(name => typeof name === "string")
    // The budget whose row he's inside, by its name, or "" in none.
    readonly property string inBudget: provider.budgetSteps.find(name => name !== "") ?? ""
    // The budgets AI Spend lists, by name and in the names' own order, a
    // line each, read while he's inside Budgets and kept as last read
    // there: written out, so the watches are made again only as the names
    // change, never at each thing AI Spend hears, nor as budgets trade
    // places by what they have spent, nor as he comes and goes, when each
    // is only begun or let go.
    readonly property var spend: source("spend")
    property string budgetsListed: ""
    onBudgetsNowChanged: {
        if (provider.budgetsNow !== "")
            provider.budgetsListed = provider.budgetsNow;
    }
    readonly property string budgetsNow: {
        const served = provider.spend?.served ?? null;
        if (served === null || provider.budgetSteps.length === 0)
            return "";
        void served.placings;
        return served.keys.map(key => Doors.budgetOf(served.served(key), key) ?? "")
            .filter(name => name !== "").sort().slice(0, provider.budgetsMost).join("\n");
    }
    function budgetNames() {
        return provider.budgetsListed === "" ? [] : provider.budgetsListed.split("\n");
    }
    // Told as the budgets that hold a door come to be others, or the door
    // of the budget he's in comes to say something else, than AI Spend
    // was last told or listed, so it lists again, and for nothing else
    // the cells do. What it was last told is written in place, so that
    // writing it tells nothing.
    signal budgetMoved
    readonly property var budgetTold: ({ said: "" })
    function budgetsSay() {
        const inside = provider.inBudget;
        return JSON.stringify([
            provider.budgetNames().filter(name => provider.budgetSays(name) !== null),
            inside === "" ? null : provider.budgetSays(inside)]);
    }
    function budgetHeard() {
        const say = provider.budgetsSay();
        if (say === provider.budgetTold.said)
            return;
        provider.budgetTold.said = say;
        provider.budgetTurns += 1;
        provider.budgetMoved();
    }
    // A step into Budgets or out of a budget is listed by the launcher
    // itself, so what stands then is what was told.
    onBudgetStepsChanged: {
        provider.budgetTold.said = provider.budgetsSay();
        provider.budgetTurns += 1;
    }
    Instantiator {
        id: budgets

        model: provider.agents === null ? [] : provider.budgetNames()
        delegate: ReadyRows {
            id: lens

            required property string modelData
            readonly property bool answered: link?.answeredThisWatch === true

            // What this budget's place says now, kept by the doors, since
            // an Instantiator's objects are only QObjects to the linter.
            function told() {
                provider.budgetRead[modelData] = {
                    by: lens,
                    answered: answered,
                    cells: keys.length,
                    said: String(held[`head:${place}`]?.head?.said ?? "")
                };
                provider.budgetHeard();
            }

            socket: provider.socket
            place: provider.agents.budgetLens(modelData)
            beside: ["head"]
            live: provider.budgetSteps.length > 0
            paced: provider.launcher
            maker: provider
            drawn: provider.launcherOpen
            onHeard: told()
            onAnsweredChanged: told()
            // Only its own word is taken back: the watches are made anew
            // as the budgets listed change, one of the same budget among
            // them, which may have said its own by then.
            Component.onDestruction: {
                if (provider.budgetRead[modelData]?.by === lens)
                    delete provider.budgetRead[modelData];
            }
        }
    }
    // What each budget's place watched now last said, by name: whether
    // this watch has answered, how many cells it lists and its head's
    // line. It inherits nothing, being read by a name another program
    // chose, as the next is.
    readonly property var budgetRead: Object.create(null)
    // The budgets an answer of this shell's life found cells drawing on,
    // by name.
    readonly property var budgetKept: Object.create(null)
    // What the door of the budget named `name` says now: its side's items,
    // or null where it has none.
    function budgetSays(name) {
        const lens = provider.budgetRead[name];
        if (lens?.answered !== true)
            return name in provider.budgetKept ? [{ said: provider.unread }] : null;
        if (lens.cells === 0) {
            delete provider.budgetKept[name];
            return null;
        }
        provider.budgetKept[name] = true;
        return [{ said: lens.said === "" ? provider.unread : lens.said }];
    }
    // A budget's own `rows` with its door after them, where it has one,
    // which opens a page called `label` until its head is read.
    function withBudgetDoor(rows, name, label) {
        const items = provider.budgetSays(name);
        const door = items === null ? null
            : provider.door(`${provider.budgetVerb}:${name}`, provider.budgetVerb, items,
                agents => agents.budgetCellsWalk(name, label), { gap: true });
        provider.budgetTold.said = provider.budgetsSay();
        return Doors.withDoor(rows, door);
    }
    // A row of AI Spend as made, `made`, of the row served under `key`.
    // Budgets and a budget each say which they are, so a step into either
    // is known; a budget lists its door after what it holds, and holds
    // its acts alone only where it has no door, read as it's asked: made
    // again with that field a getter (Provider.qml's gotten), which reads
    // the doors' turns, so a binding that asked it, as the launcher's of
    // the row he rests on, is told when a door comes or goes. Any other
    // is as made.
    function budgetDoored(made, row, key) {
        const name = Doors.budgetOf(row, key);
        const own = made?.verbs;
        if (name === null || made === null)
            return made;
        if (name === "" || typeof own !== "function")
            return Object.assign(made, { doorBudget: name });
        const label = made.name;
        const alone = made.actsOnly === true;
        const inside = () => provider.withBudgetDoor(own(), name, label);
        return provider.gotten(Object.assign(made, {
            doorBudget: name,
            verbs: inside,
            targets: inside
        }), {
            actsOnly: () => {
                void provider.budgetTurns;
                return alone && provider.budgetSays(name) === null;
            }
        });
    }
    // Counts each time what the budgets' doors say may have turned, for
    // whoever bound what a budget's row answers of its acts.
    property int budgetTurns: 0

    // Whether he's in AI Spend, at its own rows or deeper, and so whether
    // the cells by what each spent are watched; and whether a row of one
    // of its cuts may be listed, there or as what's typed at home asks a
    // report, and so whether the daemon is asked where their things lead.
    readonly property bool inSpend: provider.launcher !== null && provider.openHere()
        && provider.spend?.wanted === true && (provider.launcher.held ?? []).length > 0
    readonly property bool cutsListed: provider.inSpend || (provider.launcher !== null
        && provider.openHere() && provider.spend?.wanted === true
        && provider.launcher.typing === true)

    // Told as a door of AI Spend's own rows comes to lead somewhere else,
    // or to say something else, than AI Spend last listed, so it lists
    // again, and for nothing else the cells do.
    signal spendMoved

    // A row of a cut in AI Spend holds the act that opens the one thing
    // it's a row of in Agents: Its Cell for a session's, Its Machine for
    // a machine's and Its Network for a repository's, second in its step
    // after the copy its Return makes (Doors.js's withAct). Spend-watch
    // names each in its own words, pi's id for a session, the name a
    // machine's logs are read under and a repository as a folder names
    // it, none of them a place of Agents', so the agents daemon is asked
    // where each leads (its ask `doors`): once for every thing AI Spend's
    // rows are of, as they come to be listed in an opening and again as
    // the things change, never at each figure that moves. What it last
    // answered stands for the shell's life, so a way back finds the act
    // it left; a thing it answered no place for holds no act, and its
    // row, whose acts then lie all on it, is stepped into no more.
    readonly property string machineVerb: "verb:agent:machine"
    readonly property string networkVerb: "verb:agent:network"
    // Where each thing leads, by its kind and then as spend-watch names
    // it (Doors.js's cutDoors), written in place.
    readonly property var cutLed: ({
            session: Object.create(null),
            machine: Object.create(null),
            repository: Object.create(null)
        })
    // Counts each time where the things lead may have turned, for whoever
    // bound what a cut's row answers of its acts.
    property int cutTurns: 0
    // The things AI Spend's rows are of now, written out as the daemon
    // is asked of them, or "" while no cut's row may be listed.
    readonly property string cutsNow: {
        const served = provider.spend?.served ?? null;
        if (served === null || provider.agents === null || !provider.cutsListed)
            return "";
        void served.placings;
        return Doors.cutsAsked(served.keys.map(key => served.served(key)));
    }
    // What was last asked in this opening, and how often an ask of it
    // has gone unanswered, written in place.
    readonly property var cutAsked: ({ said: "", tries: 0 })
    // How often an ask the daemon couldn't answer is asked again, a while
    // apart (`cutAgain`): it can't while it hasn't read the node, moments
    // after it starts. Past that the acts wait for the things to change
    // or the next opening.
    property int cutTries: 5
    property int cutAgain: 1000
    onCutsNowChanged: provider.cutAsk()
    onLauncherOpenChanged: {
        if (!provider.launcherOpen) {
            provider.cutAsked.said = "";
            provider.cutAsked.tries = 0;
        }
    }
    Timer {
        id: asksAgain

        interval: provider.cutAgain
        onTriggered: provider.cutAsk()
    }
    function cutAsk() {
        const said = provider.cutsNow;
        if (said === "" || said === provider.cutAsked.said)
            return;
        provider.cutAsked.said = said;
        provider.agents.doorsAsked(JSON.parse(said), answer => provider.cutAnswered(said, answer));
    }
    // The daemon's `answer` to what was asked as `said`: where the things
    // lead now, AI Spend told where that is somewhere else than before.
    // One that can't be told changes nothing and is asked again; one to
    // an ask since overtaken is let go.
    function cutAnswered(said, answer) {
        if (said !== provider.cutAsked.said)
            return;
        const led = Doors.cutDoors(answer);
        if (led === null) {
            provider.cutAsked.said = "";
            if (provider.cutAsked.tries < provider.cutTries) {
                provider.cutAsked.tries += 1;
                asksAgain.restart();
            }
            return;
        }
        provider.cutAsked.tries = 0;
        const before = JSON.stringify(provider.cutLed);
        Object.assign(provider.cutLed, led);
        if (JSON.stringify(provider.cutLed) === before)
            return;
        provider.cutTurns += 1;
        provider.spendMoved();
    }
    // The act the row of `cut` (Doors.js's cutOf) holds, its page called
    // `name` until it says what it's called, or null where the daemon
    // named no place for the thing.
    function cutAct(cut, name) {
        const to = provider.agents === null ? undefined : provider.cutLed[cut.kind][cut.of];
        if (to === undefined)
            return null;
        if (cut.kind === "session")
            return provider.cellAct(to, name);
        return cut.kind === "machine"
            ? provider.leading(provider.machineVerb, to, agents => agents.machineWalk(to))
            : provider.leading(provider.networkVerb, to, agents => agents.networkWalk(to, true));
    }
    // The act a row of AI Spend's holds that says a place of Agents'
    // itself (Doors.js's placeOf), as its Machines says Agents' Machines,
    // where what idles is said: named and marked as that place is, it
    // opens it by the first step of the walk Its Machine takes. The
    // place is a part of Agents' top, so no daemon is asked where it
    // leads. Null with no Agents to open.
    function placeAct(place) {
        return provider.agents === null ? null
            : provider.leading(place, "place", agents => agents.machinesWalk());
    }
    // A row of AI Spend as made, `made`, of the row served as `row`. A
    // row of a cut lists the act to its thing's page second in its step,
    // where the daemon named one, and holds its acts alone only where it
    // didn't, read as it's asked as a budget's is (budgetDoored). A row
    // that says a place of Agents' lists the act that opens it there the
    // same. Any other is as made.
    function cutDoored(made, row) {
        const cut = Doors.cutOf(row);
        const place = cut === null ? Doors.placeOf(row) : null;
        const own = made?.verbs;
        if ((cut === null && place === null) || made === null || typeof own !== "function")
            return made;
        const alone = made.actsOnly === true;
        const act = () => cut === null ? provider.placeAct(place)
            : provider.cutAct(cut, made.name);
        const inside = () => Doors.withAct(own(), act(), made.verb);
        return provider.gotten(Object.assign(made, { verbs: inside, targets: inside }), {
            actsOnly: () => {
                void provider.cutTurns;
                return alone && act() === null;
            }
        });
    }

    // AI Spend holds By Cell, the door to every cell by what it spent
    // today (the daemon's `lens/costliest`), saying that place's own
    // line: the one cut of spend that is a place of Agents'. Watched only
    // while he's in AI Spend. It is last among AI Spend's own rows under
    // a gap, as a repository's is, so it joins when the answer comes and
    // moves nothing, is found by its place alone, and one an earlier
    // answer found stands unread until this one's. With no cell listed
    // there is none.
    readonly property string costVerb: "spend:by-cell"
    ReadyRows {
        id: costly

        socket: provider.socket
        place: provider.agents?.costliestLens() ?? ""
        beside: ["head"]
        live: provider.inSpend && place !== ""
        paced: provider.launcher
        maker: provider
        drawn: provider.launcherOpen
        onHeard: provider.costHeard()
        onLinkChanged: provider.costHeard()
    }
    Connections {
        target: costly.link

        function onAnsweredThisWatchChanged() {
            provider.costHeard();
        }
    }
    // Whether an answer of this shell's life found a cell there, the
    // door as last made with what it was made saying, and what AI Spend
    // was last told or listed, each written in place.
    readonly property var costKept: ({ found: false, said: "", door: null, told: "" })
    // What the place watched last said: whether this watch has answered,
    // how many cells it lists and its head's line. Written in place as
    // it's heard, as each budget's is (budgetRead), so AI Spend's binding
    // of its rows, which reads the door through this, reads nothing of
    // the watch itself and isn't worked out again at each cell told.
    readonly property var costRead: ({ answered: false, cells: 0, said: "" })
    function costReads() {
        Object.assign(provider.costRead, {
            answered: costly.link?.answeredThisWatch === true,
            cells: costly.keys.length,
            said: String(costly.held[`head:${costly.place}`]?.head?.said ?? "")
        });
    }
    // What the door says now: its side's items, or null where it has none.
    function costSays() {
        const read = provider.costRead;
        if (!read.answered)
            return provider.costKept.found ? [{ said: provider.unread }] : null;
        provider.costKept.found = read.cells > 0;
        if (!provider.costKept.found)
            return null;
        return [{ said: read.said === "" ? provider.unread : read.said }];
    }
    function costHeard() {
        provider.costReads();
        const say = JSON.stringify(provider.costSays());
        if (say === provider.costKept.told)
            return;
        provider.costKept.told = say;
        provider.spendMoved();
    }
    onInSpendChanged: {
        provider.costReads();
        provider.costKept.told = JSON.stringify(provider.costSays());
    }
    // AI Spend's own `rows` with the door after them, where it has one:
    // the one door for as long as it says the same, since AI Spend lists
    // its rows at every figure that moves.
    function withCostDoor(rows) {
        const items = provider.costSays();
        const said = JSON.stringify(items);
        provider.costKept.told = said;
        if (items === null) {
            provider.costKept.door = null;
        } else if (provider.costKept.door === null || provider.costKept.said !== said) {
            const name = Words.name(provider.costVerb);
            provider.costKept.door = provider.door(provider.costVerb, provider.costVerb, items,
                agents => agents.costliestWalk(name), { gap: true, placedOnly: true });
        }
        provider.costKept.said = said;
        return Doors.withDoor(rows, provider.costKept.door);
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
