pragma ComponentBehavior: Bound
pragma Singleton
import Quickshell
import Quickshell.Io
import QtQuick
import "PiSource.js" as Pi

// pi, the first agent source (KP0L6A's agent-source-contract.md): every
// pi session, run and talk the realm's mycelium node holds, over the
// daemon interface it speaks (mycelium's PROTOCOL.md, The Daemon
// Interface), and the acts pi alone does on them. Agents is one place with
// sources, pi one implementation of them (Joel, 2026-11-07: "password
// management should be a universal concern with 1password being a
// particular implementation. same with agents."), so another agent's
// source is a file beside this one, and AgentSources lists them both.
// Sessions keeps what the shell does with pi's sessions here: their
// windows, their reopening and their notices. While the node isn't
// answering, as while a switch restarts it, what it last said stays held,
// and nothing is guessed in its place: no folder read, no process looked
// at (Joel, 2026-11-06: "treated way more like our hardware
// integrations").
Singleton {
    id: root

    // The source's own name, as `gen_ai.agent.name` says it.
    readonly property string name: "pi"
    // The acts pi does (the contract's Acts), each offered only on its
    // rows; start, wake and carry are pi's own.
    readonly property var acts: ["goTo", "talk", "pause", "resume", "stop", "close", "reopen",
        "start", "wake", "carry"]
    // Whether it answers: answering, quiet or lost.
    readonly property string state: Pi.state(node)

    readonly property string home: Quickshell.env("HOME")

    FileView {
        id: realmFile
        path: `${Quickshell.env("XDG_STATE_HOME") || `${root.home}/.local/state`}/mycelium/realm`
        blockLoading: true
        printErrors: false
        // A node's first run writes it after the shell has started.
        watchChanges: true
        onFileChanged: reload()
    }
    // The realm this machine's home node runs, and this machine's name.
    readonly property string realm: realmFile.text().trim()
    FileView {
        id: hostname
        path: "/proc/sys/kernel/hostname"
        blockLoading: true
        printErrors: false
    }
    readonly property string machine: hostname.text().trim()
    // This machine as the node names it, read as it's asked
    // (Pi.machineByNode): where a carry home goes.
    function machineByNode() {
        return Pi.machineByNode(node?.held ?? {});
    }

    // This boot, which a record's owner names the boot it began in.
    FileView {
        id: boot
        path: "/proc/sys/kernel/random/boot_id"
        blockLoading: true
        printErrors: false
    }
    readonly property string bootId: boot.text().trim()

    // The home realm's node, by its socket, and its links for each kind of
    // record pi's sessions leave: watched whole, then told each change as
    // only what differs.
    readonly property string nodePath: realm !== "" && Quickshell.env("XDG_RUNTIME_DIR")
        ? `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/${realm}.sock` : ""
    readonly property var node: nodeLink.item
    LazyLoader {
        id: nodeLink
        active: root.nodePath !== ""

        Daemon {
            socket: root.nodePath
            kind: "session"
            readBy: "sessions"
            // Only a change moving a session's `told`, or bringing or
            // taking one: of Joel's 103 sessions' 56 changes in a minute
            // on 2026-11-11, none moved it, and each change had woken the
            // shut shell to read about 4 KB of steps and times it never
            // shows, its largest waker (RO9YDD). Open or shut alike: what
            // `told` leaves out is a session's step, what it used and its
            // times, which only Agents' rows show, and those are the
            // agents daemon's, which hears the node itself. The shell
            // asked for them while the launcher showed a session, and at
            // each opening the node sent all it had held back, which made
            // every running session's record again just after the first
            // frame: the longest stall of 8 of Joel's 82 openings on
            // 2026-12-07, 15 to 53 ms each. A presence that changed says
            // only what moved inside it, as the node offers.
            watching: ({ when: ["told"], deep: ["presence"] })
            changesDiffer: true
            onHeard: (changed, gone) => root.hear(changed, gone)
            onTold: answer => root.resort(answer)
        }
    }
    // A new node holds nothing yet, so what was placed from the last is
    // let go, and its first answer places every session it holds.
    onNodeChanged: {
        for (const key of Object.keys(placedBy))
            delete placedBy[key];
        for (const key of Object.keys(unplaced))
            delete unplaced[key];
    }
    readonly property var runKind: runLink.item
    LazyLoader {
        id: runLink
        active: root.nodePath !== ""

        Daemon {
            socket: root.nodePath
            kind: "run"
            readBy: "runs"
            changesDiffer: true
            answersWhole: true
        }
    }
    readonly property var talkKind: talkLink.item
    LazyLoader {
        id: talkLink
        active: root.nodePath !== ""

        Daemon {
            socket: root.nodePath
            kind: "talk"
            readBy: "talks"
            changesDiffer: true
            answersWhole: true
        }
    }
    // The realm's machines, for the mark this one's record bears of
    // whether Joel is at his desktop (`here_mark`): told only as a mark
    // moves or a machine comes or goes, never at each measure of a
    // machine, so every other field held here is as old as that. The
    // mark stays held while the node isn't answering, so a switch that
    // restarts the node while he's gone reads him no nearer. This machine's
    // record says too whether its node's first look of the boot at what the
    // boot before ended is over (`first_look_over`), which a boot's own
    // reopening waits on (Sessions.qml's firstLookOver), so that is told as
    // it moves as well.
    readonly property var markKind: markLink.item
    LazyLoader {
        id: markLink
        active: root.nodePath !== ""

        Daemon {
            socket: root.nodePath
            kind: "machine"
            readBy: "the here mark"
            watching: ({ when: ["here_mark", "first_look_over"] })
            changesDiffer: true
            answersWhole: true
        }
    }

    // The runs its sessions started (fleets, councils, a judge's rounds)
    // and what each session answered Joel, each record as the node serves
    // it, by its key.
    readonly property var runs: {
        void runKind?.revision;
        return Object.values(runKind?.held ?? {});
    }
    readonly property var talks: {
        void talkKind?.revision;
        return Object.values(talkKind?.held ?? {});
    }

    // The node's sessions sorted (PiSource.js): `live`, `resting` and
    // `ending`, each `{ file, presence, window, held }` and more, made
    // again when the node tells of a change, by how it says each stands.
    // `sorted` is said once they change. All three are set at once, so
    // what reads more than one is told once.
    property var sorting: ({ live: [], resting: [], ending: [] })
    readonly property var live: sorting.live
    readonly property var resting: sorting.resting
    readonly property var ending: sorting.ending
    signal sorted()
    // Sorts what the node holds again for `answer`, one of its answers as
    // Daemon.qml tells it. An answer that holds no records moved nothing,
    // and neither did a change moving no session's `told`, which a node
    // that holds none back still sends (Pi.movesRead): its sessions stay
    // as they were sorted, their keys placed anew at the next that does.
    // The sorting is noted under the line, and the lists are set inside
    // the node's telling, so a reader that setting them runs says what it
    // did under the line too (Hearing.js's telling), as Sessions' reliving
    // and For You's holding do: a stall hearing a session's line named
    // nothing of what it ran.
    function resort(answer) {
        if (answer.records === undefined && answer.changed === undefined
            && answer.gone === undefined)
            return;
        sorts.heard += 1;
        if (sorts.taken > 0 && !Pi.movesRead(answer))
            return;
        sorts.taken += 1;
        const heard = Object.keys(unplaced);
        for (const key of heard)
            delete unplaced[key];
        const from = node?.noting() ?? -1;
        const next = Pi.resorted(node?.held ?? {}, placedBy, heard);
        node?.noted("sorting", from);
        const tell = () => {
            sorting = next;
            sorted();
        };
        if (node)
            node.telling(tell);
        else
            tell();
    }
    // The keys the node's changes named or let go since it last sorted,
    // heard before each change is told (Daemon.qml), and each key's place
    // as it last sorted, so a sorting places anew only those (Pi.resorted).
    // Those of a change that moved nothing read wait here for the next
    // sorting. Plain objects, so hearing notifies nothing, with no
    // prototype, so a session keyed "__proto__" is placed as any other
    // rather than setting what the object inherits.
    readonly property var unplaced: Object.create(null)
    readonly property var placedBy: Object.create(null)
    function hear(changed, gone) {
        for (let at = 0; at < changed.length; at += 1)
            unplaced[changed[at]] = true;
        for (let at = 0; at < gone.length; at += 1)
            unplaced[gone[at]] = true;
    }
    // How many sortings it has made and how many it took, in a plain
    // object, so counting notifies nothing.
    readonly property var sorts: ({ heard: 0, taken: 0 })

    // For the check that the shell takes no change moving only a session's
    // step (vm-desktop-launcher-keeps-up).
    IpcHandler {
        target: "pi"

        function sorts(): string {
            return JSON.stringify(root.sorts);
        }

        // Since when the session at `address` has wanted him, as its
        // record here says it, or null: for a check that lays sessions
        // wanting him and opens the launcher only once the shell holds
        // each. The count of sortings moves on any telling, another
        // session's alone among them.
        function wanting(address: string): string {
            const one = root.sessions.find(record => record.address === address);
            return JSON.stringify(one?.wants?.since ?? null);
        }
    }
    // Every session it tells of, as the contract's records.
    // Each record is made again only where its session was placed anew,
    // kept by session with no prototype, as `placedBy` is.
    readonly property var sessions: Pi.sessions(sorting, machine, made)
    readonly property var made: Object.create(null)

    // Whether an ask made now would reach the node: with no connection it's
    // answered none at once and never sent (Daemon.qml's sent).
    function reaches() {
        return node !== null && node.wire !== null;
    }

    // Puts a steer in a session's inbox by its address: `{ text, id }`
    // talks to it, `{ act }` pauses, resumes, stops or closes it, and
    // `{ act: "wake" }` only wakes one parked, putting nothing in. The
    // realm's node is asked on the connection kept to it, here or
    // elsewhere alike: it writes the inbox of the machine running the
    // session, one parked included, carrying it over the link when that's
    // another machine's. `told` is given the node's answer, or null where
    // there's no node to ask, or no address of an address's shape to ask
    // it by: nothing is sent for one out of it.
    function steer(address, fields, told) {
        const said = Object.assign({ at: new Date().toISOString(), from: "joel" }, fields);
        const to = capitals(address);
        if (!node || to === "") {
            if (to === "")
                console.warn("pi: no steer is sent by an address out of an address's shape");
            told(null);
            return;
        }
        // Its answer is for this steer alone, so nothing of it is held.
        node.find({ ask: "steer", address: to, steer: said }, told);
    }
    // An address in the capitals the node knows it by, or "" for one out
    // of an address's shape (PiSource.js's shaped): held to it before its
    // capitals are taken, since the long s reads as S once in them, and a
    // steer by it would go to the session at the S.
    function capitals(address) {
        return Pi.shaped(address) ? address.toUpperCase() : "";
    }
}
