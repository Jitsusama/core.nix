pragma ComponentBehavior: Bound
// Brings the last boot's sessions back as the shell first starts in a boot
// under Sessions (modules/quickshell/Sessions.qml's bootBrings), with niri
// stood in (modules/quickshell/tests/stand-ins/hosted-reopen-niri.qml) and
// the agents daemon and the realm's node stood in here. The boot the shell
// last started in is written as an earlier one before Sessions is made, so
// it finds another boot noted than this; the daemon then offers six the
// boot before ended, one of them with its folder gone and one another
// machine holds, and one carried here, with the earlier boot's places kept.
// Nothing is decided, and the boot noted is left as found, until the node
// has listed its sessions; nor while the node says its first look of the
// boot isn't over and one the boot ended says no return yet
// (SessionReturns.js), even once the others say theirs: one the shell
// brings, one that ran in a fence and one nothing here may begin. Once
// the node says that look is over, with no press, Reopen Them All's walk is
// begun over the two held here that the shell may bring by itself, never
// the fenced one nor the one nothing may begin: the one that had a
// window is opened classed as spawned, with no activation token, on its
// kept screen, niri asked for no focus as it opens, and told nothing;
// the boot's other windows wait to be put back without the keys; the rest
// are left, and the shell notes this boot as the one it started in. Then
// the once itself, put back by hand each time, as a shell that hasn't
// decided has it: with none of the boot's left it is spent all the same;
// and with the daemon's list short of its count it is spent once the
// shell's patience, set short here, runs out, so one the daemon lists as
// the boot's afterwards is brought by nothing. The portal the boot
// before ended, kept with the places, waits while the walk goes and is
// opened where no walk begins, on its cell, unfocused. Which sessions come, and
// when nothing is decided, is settled as rows in places.qml
// (SessionStarts.bootsOwn). Last, his press with an Ostiole installed puts
// the boot's off as its walk ends, once, since none it reached has a window
// to end its offer by. It exits 0 once that holds, and otherwise 1, saying
// what didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "Expect.js" as Expect
import "screens-cases.js" as ScreensCases

ShellRoot {
    id: root

    property string stage: "noting"
    // The boot the shell is found to have last started in: shaped as the
    // kernel's id for one, and the boot the daemon restores.
    readonly property string before: "0b0b0b0b-0000-4000-8000-00000000000a"
    readonly property var laptop: ({ make: "Lark", model: "Book", serial: "1", logical: {} })
    readonly property var monitor: ({ make: "Gull", model: "Wide", serial: "2", logical: {} })
    // The line the shell watches the agents daemon on, to tell it changes.
    property var watched: null
    // Each ask the shell has made of the agents daemon, by its word.
    property var asked: []
    // Each hello the node hasn't answered yet, and whether it answers now.
    property var unanswered: []
    property bool nodeUp: false
    // Whether it says its machines yet, which it does after its sessions.
    property bool machinesUp: false
    // The boot's entry of the one its walk holds queued, as Agents' row
    // would hand it to his press, and the walk's own entry of it.
    property var hisEntry: null
    // The boot's entry of the one its walk began, telling it nothing.
    property var begunEntry: null
    // The boot's entry of the one another machine holds, and how often
    // the daemon had been told one is joined as he pressed.
    property var farEntry: null
    property int joinedBefore: 0
    function joinedSaid() {
        return root.asked.filter(ask => ask === "joined").length;
    }
    function queued() {
        return (Sessions.reopening?.queue ?? []).find(entry => entry.one.id === "s-held");
    }

    // The file the shell notes its boot in, written here before Sessions
    // is made, and read afresh at each look at it after (notedNow).
    FileView {
        id: noted
        path: Quickshell.statePath("started-in-boot")
        preload: false
        blockLoading: true
        blockWrites: true
        printErrors: false
    }

    function notedNow() {
        return Sessions.readNow(Quickshell.statePath("started-in-boot")).trim();
    }
    // What the node says of each one's return, as the daemon lays it on
    // its record (the agents daemon's returning.rs): none at first.
    property var returns: ({})
    // The line the shell watches the node's machines on, and this
    // machine's record as the node says it, its first look over or not.
    property var machineLine: null
    function machineSays(over) {
        return { key: "machine:dory", name: "dory", here: true, first_look_over: over };
    }
    // The boot's entries of the one that ran in a fence and the one
    // nothing here may begin, as Agents' rows would hand them to his press.
    property var fencedEntry: null
    property var oddEntry: null
    function offer(way, id, fields, row, at) {
        const one = Object.assign({ id, address: id.slice(2).toUpperCase(), title: id,
            cwd: Quickshell.env("HOME"), lostAt: 1 }, fields);
        return { key: `reopen:agents:${id}`, kind: "reopen", order: at * 1024, way,
            session: one, row, returning: root.returns[id] };
    }
    // The boot's own that are held here with their folders, each as the
    // daemon offers it now.
    function heldHere() {
        return [offer("boot", "s-sat", {}, {}, 1), offer("boot", "s-held", {}, {}, 2),
            offer("boot", "s-fenced", {}, {}, 6), offer("boot", "s-odd", {}, {}, 7)];
    }
    function counted(lastBoot, note) {
        return { key: "to-reopen:agents", kind: "to-reopen", toReopen: { side: "",
            note: note ?? "",
            there: lastBoot, gone: 0, lastBoot, allSide: "", allItems: [] } };
    }
    // What the agents daemon serves: the last boot's four, the one
    // carried, the boot they're of, its places and how many it ended.
    function records() {
        const far = { machine: "lighthouse",
            attach: ["ssh", "-t", "lighthouse", "mycelium", "attach", "s-far"] };
        return root.heldHere().concat([
            offer("boot", "s-adrift", {}, { gone: true }, 3), offer("boot", "s-far", far, {}, 4),
            offer("carried", "s-ferry", {}, {}, 5),
            { key: "restoring:agents", kind: "restoring", restoring: { boot: root.before } },
            { key: "arrangement:agents", kind: "arrangement", arrangement: { v: 1,
                boots: { [root.before]: { "s-sat": { output: "Virtual-2", workspace: 1,
                    column: 1, tile: 1 } } },
                others: { [root.before]: [{ app: "slack", title: "Slack" }] },
                portals: { [root.before]: [{ cell: "OUTRCH", output: "Virtual-2",
                    workspace: 1, column: 2, tile: 1 }, { cell: "no cell", output: "Virtual-2",
                    workspace: 1, column: 3, tile: 1 }] } } },
            root.counted(6)]);
    }
    // A change the daemon tells of what it serves.
    function tells(changed, gone) {
        root.watched.write(`${JSON.stringify({ id: "all", changed, gone })}\n`);
        root.watched.flush();
    }

    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        handler: Socket {
            id: asking
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    root.asked = root.asked.concat([String(ask.ask)]);
                    // The asks he answered are watched on a line apart (Sessions.qml's
                    // answersHeld): none is held here, and what the daemon serves is
                    // told on the other, whichever of the two asks last.
                    const held = JSON.stringify(ask.kind) === '["answer-held"]';
                    if (ask.ask === "watch" && !held)
                        root.watched = asking;
                    const answer = ask.ask === "hello"
                        ? { id: ask.id, version: 1, domain: "agents", state: "answering" }
                        : ask.ask === "watch"
                            ? { id: ask.id, records: held ? [] : root.records() }
                        : { id: ask.id };
                    asking.write(`${JSON.stringify(answer)}\n`);
                    asking.flush();
                }
            }
        }
    }

    // The realm's node, which greets at once, lists its sessions only once
    // the case lets it, and holds none, so the shell then knows none
    // running or parked here. Its machines are this one alone, its first
    // look of the boot not over until the case says so.
    function lists(line, ask) {
        const machines = ask.kind === "machine";
        if (machines)
            root.machineLine = line;
        line.write(`${JSON.stringify({ id: ask.id,
            records: machines ? [root.machineSays(false)] : [] })}\n`);
        line.flush();
    }
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/harbour.sock`
        handler: Socket {
            id: nodeAsking
            parser: SplitParser {
                onRead: line => {
                    const ask = JSON.parse(line);
                    if (ask.ask === "watch" && root.nodeUp
                        && (ask.kind !== "machine" || root.machinesUp)) {
                        root.lists(nodeAsking, ask);
                        return;
                    }
                    if (ask.ask === "watch") {
                        root.unanswered = root.unanswered.concat([{ line: nodeAsking, ask }]);
                        return;
                    }
                    const answer = ask.ask === "hello" ? { id: ask.id, version: 1,
                        domain: "node", state: "answering" } : { id: ask.id };
                    nodeAsking.write(`${JSON.stringify(answer)}\n`);
                    nodeAsking.flush();
                }
            }
        }
    }

    function check() {
        try {
            if (stage === "noting") {
                noted.setText(`${root.before}\n`);
                stage = "docked";
            } else if (stage === "docked") {
                ScreensCases.docked(Sessions, Niri);
                stage = "unheard";
            } else {
                root[stage]();
            }
        } catch (error) {
            Expect.fail(error.message);
        }
    }

    // The daemon's list is whole, the boot it restores named and the node
    // has greeted, but hasn't listed its sessions: a look later nothing is
    // decided, and then the node lists them.
    function unheard() {
        if (Sessions.lastBoot.length === 6 && Sessions.restoring.boot !== ""
            && Sessions.node?.state === "answering" && root.unanswered.length > 0)
            stage = "silent";
    }
    function silent() {
        Expect.same("nothing is decided or begun before the node has listed its sessions, "
            + "and the boot noted is left as it was found",
            [Sessions.bootOnce.brought, Niri.spawns, root.notedNow()],
            [null, [], root.before]);
        root.nodeUp = true;
        root.unanswered.filter(one => one.ask.kind !== "machine")
            .forEach(one => root.lists(one.line, one.ask));
        stage = "machineless";
    }
    // The node has listed its sessions and not yet its machines, so
    // whether it says its first look at all isn't known: a look later
    // nothing is decided, and then it says its machines.
    function machineless() {
        if (Sessions.heard)
            stage = "unlooked";
    }
    function unlooked() {
        Expect.same("nothing is decided or begun before the node has said its machines, so "
            + "one that says its first look isn't taken for one from before that word",
            [Sessions.firstLookOver, Sessions.bootOnce.brought, Niri.spawns, root.notedNow()],
            [null, null, [], root.before]);
        root.machinesUp = true;
        root.unanswered.filter(one => one.ask.kind === "machine")
            .forEach(one => root.lists(one.line, one.ask));
        stage = "looking";
    }

    // The node has listed its sessions and says its first look of the boot
    // isn't over, and none the boot ended says its return: a look later
    // nothing is decided. Then three of the four held here say theirs.
    function looking() {
        if (Sessions.heard && Sessions.firstLookOver === false)
            stage = "unsaid";
    }
    function unsaid() {
        Expect.same("nothing is decided or begun while the node's first look isn't over and "
            + "none the boot ended says its return",
            [Sessions.bootOnce.brought, Niri.spawns, root.notedNow()],
            [null, [], root.before]);
        root.returns = { "s-sat": { state: "waits", begins: "hand", ran: "none", by: "shell" },
            "s-fenced": { state: "waits", begins: "hand", ran: "fence", by: "press" },
            "s-odd": { state: "waits", begins: "hand", by: "none" } };
        root.tells(root.heldHere().concat([root.counted(6, "said")]), []);
        stage = "partly";
    }
    // Heard by the place's own words, told in the same line, so the case
    // waits on nothing the shell makes of a return.
    function partly() {
        if (Sessions.reopenPlace.note === "said")
            stage = "said";
    }
    // A look later than the one that heard them: one held here still says
    // no return, so nothing is decided yet; then the node's look is over.
    function said() {
        Expect.same("nor while one held here still says no return, the look not over",
            [Sessions.bootOnce.brought, Niri.spawns], [null, []]);
        root.machineLine.write(`${JSON.stringify({ id: "all",
            changed: [{ key: "machine:dory", first_look_over: true }] })}\n`);
        root.machineLine.flush();
        stage = "looked";
    }

    // niri answers each look at its screens; the walk is begun by none of
    // this file's doing, once the daemon and the node are heard, and is
    // looked at once it has begun the one that had a window.
    function looked() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        if (Sessions.bootOnce.brought === null || Niri.spawns.length === 0)
            return;
        Expect.same("the shell found the boot it last started in", Sessions.bootBefore,
            root.before);
        Expect.same("and notes this boot as the one it started in, once it has decided",
            [root.notedNow() === Sessions.bootId, Sessions.bootId !== ""], [true, true]);
        Expect.same("the last boot's two held here that the shell may bring come back with "
            + "no press, one its node leaves to the shell and one that says no return once "
            + "the look is over: not the one that ran in a fence, the one nothing here may "
            + "begin, the one whose folder is gone, the one another machine holds, nor the "
            + "one carried here", Sessions.bootOnce.brought, ["s-sat", "s-held"]);
        Expect.same("the look's end is read as the node said it", Sessions.firstLookOver, true);
        root.fencedEntry = Sessions.lastBoot.find(one => one.id === "s-fenced");
        root.oddEntry = Sessions.lastBoot.find(one => one.id === "s-odd");
        const spawned = Niri.spawns;
        Expect.expect("the one that had a window is opened classed as spawned, with no "
            + "activation token, which is how niri gives it no focus, and none other is",
            spawned.length === 1 && spawned[0].startsWith("env -u XDG_ACTIVATION_TOKEN ")
                && spawned[0].includes(" pi-spawned.") && !spawned[0].includes("pi-session.")
                && spawned[0].includes(" pi --session s-sat"), JSON.stringify(spawned));
        Expect.expect("it is told nothing, since nobody pressed",
            !spawned[0].includes("Automated message") && !spawned[0].includes("Carry on"),
            spawned[0]);
        const opens = Niri.acts.filter(act => act.OpenNextWindowOn !== undefined);
        const asked = JSON.stringify(Niri.acts);
        Expect.expect("niri is asked to open it on its kept screen, and for no focus as it opens",
            opens.length === 1
                && Niri.workspace(opens[0].OpenNextWindowOn.reference?.Id)?.output === "Virtual-2"
                && !asked.includes("\"Focus") && !asked.includes("\"focus\":true"), asked);
        Expect.same("the boot's other windows wait to be put back without the keys",
            [Sessions.puttingBack?.boot, Sessions.puttingBack?.quiet], [root.before, true]);
        Expect.same("once brought, the shell decides nothing more, so none comes twice",
            Sessions.bootsOwn, null);
        Expect.same("the boot's portals are kept for his press on the Portal, the walk "
            + "opening none", Sessions.portalsDue.map(one => one.cell), ["OUTRCH", "no cell"]);
        root.hisEntry = Sessions.lastBoot.find(one => one.id === "s-held");
        root.begunEntry = Sessions.lastBoot.find(one => one.id === "s-sat");
        root.farEntry = Sessions.lastBoot.find(one => one.id === "s-far");
        // None of the boot's is left, as the daemon says once each is back.
        root.tells([], ["s-sat", "s-held", "s-adrift", "s-far", "s-fenced", "s-odd"]
            .map(id => `reopen:agents:${id}`).concat(["to-reopen:agents"]));
        stage = "emptied";
    }

    // The once is put back by hand, which stands this shell where a first
    // look that finds none of the boot's left stands.
    function emptied() {
        if (Sessions.lastBoot.length !== 0)
            return;
        Sessions.portalWords = ["portal", "--hold", "--wait"];
        Sessions.bootOnce.brought = null;
        Sessions.bootOnceRevision += 1;
        stage = "decided";
    }

    function decided() {
        if (Sessions.bootOnce.brought === null)
            return;
        Expect.same("with none of the boot's left to bring, the once is spent all the same",
            Sessions.bootOnce.brought, []);
        // Walk or none, the shell's start opens no portal by its own hand: those the
        // boot before ended are kept for his press on the Portal.
        const opens = () => Niri.spawns.filter(one => one.includes(" portal --hold --wait"));
        Expect.same("the shell opens no portal by itself", opens(), []);
        Expect.same("both kept wait for his press",
            Sessions.portalsDue.map(one => one.cell), ["OUTRCH", "no cell"]);
        root.keptPortals = Sessions.portalsDue;
        Expect.same("a press on another program's row is none of theirs",
            `${Sessions.portalPressed("kitty")} ${Sessions.portalsDue.length}`, "false 2");
        // His press opens the one kept in shape: on the cell it showed, under the class
        // a press on that cell's Portal finds, in the sessions' kitty, on its kept
        // screen, with the keys his press gives a window it opens; one whose kept cell
        // is no address is left.
        Expect.same("his press on the Portal is taken, so its row starts no bare one",
            Sessions.portalPressed("portal"), true);
        const portals = opens();
        Expect.expect("the portal the boot before ended is opened again on its cell, "
            + "focused as his press opens one, and only the one kept in shape",
            portals.length === 1 && portals[0].startsWith("sh ")
                && portals[0].includes(` ${Sessions.portalNamed("OUTRCH")} `)
                && portals[0].endsWith(" portal --hold --wait -- OUTRCH"),
            JSON.stringify(Niri.spawns));
        const placed = Niri.acts.filter(act => act.OpenNextWindowOn?.app_id
            === Sessions.portalNamed("OUTRCH"));
        Expect.expect("niri is asked to open it on its kept screen", placed.length === 1
            && Niri.workspace(placed[0].OpenNextWindowOn.reference?.Id)?.output === "Virtual-2",
            JSON.stringify(Niri.acts));
        Expect.same("and none waits to be opened a second time", Sessions.portalsDue, []);
        Expect.same("so his next press starts a bare one, as ever",
            `${Sessions.portalPressed("portal")} ${opens().length}`, "false 1");
        // One the daemon lists as the boot's afterwards, as one he stops
        // hours on is, its list short of its count.
        root.tells([root.offer("boot", "s-later", { untold: true }, {}, 1),
            root.counted(2)], []);
        stage = "listed";
    }

    // The once is put back by hand again, which stands this shell where
    // one the daemon never gave a whole list stands.
    function listed() {
        if (Sessions.lastBoot.length !== 1 || Sessions.reopenPlace.lastBoot !== 2)
            return;
        Sessions.bootOnce.brought = null;
        Sessions.bootOnceRevision += 1;
        stage = "undecided";
    }

    function undecided() {
        Expect.same("with the list short of its count nothing is decided",
            Sessions.bootOnce.brought, null);
        Sessions.bootPatience = 1;
        stage = "overdue";
    }

    function overdue() {
        if (Sessions.bootOnce.brought === null)
            return;
        Expect.same("past its patience the once is spent with none brought",
            Sessions.bootOnce.brought, []);
        root.tells([root.counted(1)], []);
        stage = "later";
    }

    function later() {
        if (Sessions.reopenPlace.lastBoot === 1)
            stage = "last";
    }

    // A look later than the one that heard it, so what it set going ran.
    function last() {
        Expect.same("one listed as the boot's after the once is spent is brought by nothing",
            [Sessions.bootsOwn, Sessions.bootOnce.brought,
                Niri.spawns.filter(one => one.includes("s-later"))], [null, [], []]);
        Expect.same("the boot's walk still holds one queued, which it would tell nothing, "
            + "and an entry's own word to tell it nothing is no word of his press's",
            [Sessions.toTell(root.queued()), Sessions.lastBoot.map(one => one.untold)],
            ["", [false]]);
        // A list handed over, which nobody pressed, joins the walk: the
        // one the walk holds queued, the one it began and one it doesn't.
        const home = Quickshell.env("HOME");
        Sessions.reopenAll([{ id: "s-held", cwd: home, way: "carried" },
            { id: "s-sat", cwd: home, way: "carried" },
            { id: "s-handed", cwd: home, way: "carried" }],
            (one, cwd) => Expect.fail(`${one.id}'s ${cwd} gone`), undefined, "");
        stage = "handed";
    }

    // A hand-over's list as the boot's walk still goes takes over none
    // that walk holds: it stays the walk's, unfocused and told nothing.
    // On 2026-12-11 a council found the hand-over's entry put in its
    // place, its window then opened focused in a boot nobody pressed.
    function handed() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        const queue = Sessions.reopening?.queue ?? [];
        if (!queue.some(entry => entry.one.id === "s-handed"))
            return;
        const held = root.queued();
        Expect.same("a hand-over's list joining the boot's walk leaves the one that walk "
            + "holds queued as the walk has it, and none it began is told",
            [held?.one.untold, held?.one.quiet, Sessions.carryingOn.pending.length],
            [true, true, 0]);
        // The boot's portals are put back by hand, which stands this shell
        // where his Reopen Them All comes before any press on the Portal.
        Sessions.portalsDue = root.keptPortals;
        root.pressedFrom = Niri.spawns.length;
        root.joinedBefore = root.joinedSaid();
        Sessions.reopenThemAll([root.hisEntry, root.begunEntry, root.fencedEntry,
            root.oddEntry, root.farEntry]);
        stage = "taken";
    }

    // His press as the boot's walk still goes, over one that walk holds
    // queued and one it began: the walk's entry of the first is his
    // press's from then, and the second is told to carry on once it runs.
    // His press brings the one that ran in a fence too, which no boot's
    // walk did, and still not the one nothing here may begin.
    function taken() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        const held = root.queued();
        if (held === undefined || Sessions.toTell(held) === "")
            return;
        Expect.same("his press tells the one the boot's walk held queued to carry on, and "
            + "opens it as his press opens one", [Sessions.toTell(held), held.one.quiet === true],
            [Sessions.carryOn, false]);
        Expect.same("and the one that walk began telling it nothing waits to be told to carry "
            + "on once it runs, and no other does",
            Sessions.carryingOn.pending.map(one => one.id), ["s-sat"]);
        const walked = (Sessions.reopening?.queue ?? []).map(entry => entry.one.id);
        Expect.same("his press brings the one that ran in a fence, and never the one "
            + "nothing here may begin",
            [walked.includes("s-fenced"), walked.includes("s-odd")], [true, false]);
        Expect.same("while his press's walk still goes the boot's aren't put off",
            root.putOffs(), 0);
        // The one ostiole his press ends in: with an Ostiole installed the
        // portal the boot before kept comes back on its cell, as his press
        // on the Portal brings it, and no bare one is opened beside it.
        const portals = Niri.spawns.slice(root.pressedFrom)
            .filter(one => one.includes(" portal --hold --wait"));
        Expect.expect("his press with an Ostiole installed brings back the portal the boot "
            + "before kept, on its cell, in place of a bare one for those it reopens",
            portals.length === 1 && portals[0].endsWith(" portal --hold --wait -- OUTRCH")
                && Sessions.portalsDue.length === 0, JSON.stringify(portals));
        stage = "ended";
    }
    // The portals the boot before kept, as they waited for his press, and
    // how much niri had been asked to spawn as he pressed Reopen Them All.
    property var keptPortals: []
    property int pressedFrom: 0

    function putOffs() {
        return root.asked.filter(ask => ask === "put-off").length;
    }
    // His press's walk ends, each window it still waits on given up as its
    // patience would give it up. An Ostiole is installed, so his press
    // opened no window on any it reached, and the daemon offers each the
    // boot ended until a window joins it (its unjoined.rs): left so, the
    // boot's rows would stay for good, and each further press would tell
    // them all to carry on again. So the walk's end puts the boot's off,
    // the once, as his Not Now does.
    function ended() {
        ScreensCases.answerOutputs(Niri, { "Virtual-1": root.laptop,
            "Virtual-2": root.monitor });
        const walk = Sessions.reopening;
        if (walk !== null && walk.idle !== true) {
            if (walk.waiting !== null)
                Sessions.patienceTimer.triggered();
            return;
        }
        Expect.same("his press with an Ostiole installed puts the boot's off as its walk "
            + "ends, once, since none it reached has a window to end its offer by",
            root.putOffs(), 1);
        // The one another machine holds runs there already: his press joins
        // it in no window, and the daemon is told it's joined all the same,
        // so its row isn't offered again for a window it never had.
        Expect.same("his press with an Ostiole installed joins the one another machine "
            + "holds in no window, and says it joined, once",
            [root.joinedSaid() - root.joinedBefore, Niri.spawns.slice(root.pressedFrom)
                .filter(one => one.includes("lighthouse")).length], [1, 0]);
        console.log("the shell's first start in a boot reopens what the boot before ended");
        Qt.exit(0);
    }

    // The daemon is heard and the screens learned on Sessions' own time, so
    // each step is looked at often rather than heard.
    Timer {
        interval: 100
        repeat: true
        running: true
        onTriggered: root.check()
    }

    // Past the paces of the last walk, which begins each of his press's two
    // seconds after the one before, and short of the check's own minute.
    Timer {
        interval: 45000
        running: true
        onTriggered: Expect.fail(`still at ${root.stage}: brought `
            + `${JSON.stringify(Sessions.bootOnce.brought)}, before ${Sessions.bootBefore}, `
            + `${Sessions.lastBoot.length} of ${Sessions.reopenPlace.lastBoot}, restoring `
            + `${Sessions.restoring.boot}, heard ${Sessions.node?.state}, spawns `
            + `${JSON.stringify(Niri.spawns)}, acts ${JSON.stringify(Niri.acts)}`)
    }
}
