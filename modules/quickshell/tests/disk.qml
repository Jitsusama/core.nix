// Drives the disk piece (modules/quickshell/pieces/Disk.qml) through
// Quickshell itself, over status files written where the guards write
// theirs on a machine of the check's own (MACHINE_ROOT), which the machine
// daemon tells the piece, with niri stood in for, and systemd stood in for
// on a session bus and a system bus of the check's own, each answering how
// a guard's unit stands from what the case wrote: healthy disks are
// shown but not true, a filling disk says how much is free and the pass
// that left it short but asks for nothing, a nearly full one is a warning
// that still asks for nothing, a critically full one wants Joel with
// nothing slow to run, the worse of the two guards' words wins for a disk
// both watch, a disk only the machine's guard watches counts, a disk
// no guard can measure is a warning that says so beside the room it
// last had, the guard that measures a disk speaks for it where the
// other can't, which the row says of that one guard, a disk the row
// doesn't speak for is named, the worst of several unmeasured leads,
// one no guard measures leads over one a guard of two can't, a
// critically full one wants Joel still, its path is said in plain
// characters wherever the piece says it unmeasured, a quiet guard's
// last word neither hides it nor counts as a measure of it, and
// whatever a status puts there but nothing says so, a disk full
// within a few days says when and how fast whatever its band, and is a
// warning within a day, with one forecast when it's the worst disk too, a
// writer frozen wants Joel with a way to let it go on, its name said
// quoted on the piece's line whatever it holds, two counted, with words
// that read whole where the guard names no disk, a pass that gave way to a
// call says so in the piece's own words, a guard gone quiet
// whose unit says it's starting again shows nothing, one whose heartbeat
// ages past silence with nothing written after it and whose unit failed is
// a warning of its own saying why, with a way to start it, and the
// machine's guard stopped says a restart starts it, with no way of its
// own, what holds the disks is one list from both guards, biggest first,
// an unmeasured disk is said once a minute has gone and not before, by
// a time the check gives the piece for those last cases alone, so the
// rest read the time as a shell does, and a guard that never wrote
// leaves no piece. How a writer's name and a
// pass's giving way are worded, mark by mark and kind by kind, is held
// with no guard behind it (tests/disk-words.qml). It exits 0 once every
// case holds, and otherwise 1, saying which case didn't.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "pieces"

ShellRoot {
    id: root

    readonly property string runtime: Quickshell.env("XDG_RUNTIME_DIR")
    readonly property string machineRoot: Quickshell.env("MACHINE_ROOT")
    readonly property real gib: 2 ** 30
    readonly property real now: Date.now() / 1000

    function disk(path, band, free, forecast) {
        return { path: path, band: band, free: free * gib, total: 950 * gib,
            forecast: forecast ?? null };
    }

    // A disk no step of its guard could measure for `days` days.
    function unmeasured(said, days) {
        return Object.assign(said, { unmeasured: { since: root.now - days * 24 * 3600,
            why: "Input/output error (os error 5)" } });
    }

    // A disk filling at `perHour` GiB an hour, full in `fullIn` seconds.
    function filling(said, fullIn, perHour) {
        return Object.assign(said, { full_at: root.now + fullIn,
            fill_per_hour: perHour * gib });
    }

    function status(disks, last, heartbeat, frozen) {
        return JSON.stringify({ version: 1, heartbeat: heartbeat ?? root.now,
            filesystems: disks, last: last ?? null, frozen: frozen ?? [] });
    }

    // A status with what holds the disks, measured at `at`.
    function held(said, holders, at) {
        return JSON.stringify(Object.assign(JSON.parse(said), { holders: holders,
            holders_at: at }));
    }

    function holder(path, size, kind, name) {
        return { path: path, bytes: size * gib, owner: { kind: kind, name: name },
            clearable: kind === "worktree", why: kind === "worktree" ? null : "not now",
            says: `${name} holds it.` };
    }

    // Each case: what each guard says (null: nothing written), and what
    // the piece makes of it.
    readonly property var cases: [{
        what: "a guard that never wrote",
        account: null,
        machine: null,
        holds: piece => !piece.present && !piece.active
    }, {
        what: "healthy disks",
        account: status([disk("/", "healthy", 400)]),
        machine: status([disk("/", "healthy", 400), disk("/boot", "healthy", 0.5)]),
        holds: piece => piece.present && !piece.active && piece.role === "text"
            && piece.holders.length === 0 && piece.holdersAt === 0
    }, {
        what: "what holds the disks, from both guards",
        // A tree both measured is one holder, as the later measure says,
        // and every holder is listed biggest first.
        account: held(status([disk("/", "filling", 120.5), disk("/boot", "healthy", 0.5)]), [
            holder("/home/joel/.cache/karst", 17, "cache", "karst"),
            holder("/home/joel/trees/lamp", 40, "worktree", "worktree-lamp")], root.now - 60),
        machine: held(status([disk("/", "healthy", 400)]), [
            holder("/var/lib/containers", 24, "containers", "podman"),
            holder("/home/joel/trees/lamp", 41, "worktree", "worktree-lamp")], root.now),
        holds: piece => piece.holders.map(one => one.path).join(" ")
                === "/home/joel/trees/lamp /var/lib/containers /home/joel/.cache/karst"
            && piece.holders[0].bytes === 41 * root.gib && piece.holdersAt === root.now
            && piece.holding("/home/joel/trees/lamp").path === "/"
            && piece.holding("/boot/efi").path === "/boot"
            && piece.holding("/bootstrap").path === "/"
    }, {
        what: "a disk no guard can measure",
        // Held as last measured, the worse of the two held: the row
        // says so beside that room, and its word is the last to go.
        account: status([unmeasured(disk("/", "nearly-full", 8), 2)]),
        machine: status([unmeasured(disk("/", "healthy", 400), 3)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "nearly full \u00b7 8.59\u00a0GB free \u00b7 unmeasured"
            && piece.valueItems.map(item => item.keep).join("") === "213"
            && piece.context === "/ unmeasured for 2 days"
            && piece.standing === "nearly full; / unmeasured for 2 days"
            && piece.hint === "The guard can't measure /: it had 8.59\u00a0GB free 2 days ago"
            // The Disks place says its room as held, nothing of what the
            // guard does there, no time it is full in, and so its headline.
            && piece.roomOf(piece.worst) === "unmeasured, 8.59\u00a0GB free 2 days ago"
            && piece.sideOf(piece.worst, "clearing") === piece.roomOf(piece.worst)
            && piece.fullIn(Object.assign({ full_at: root.now + 3600 }, piece.worst)) === 0
            && piece.headOf(piece.worst, () => "said as measured")
                === "/ unmeasured, 8.59\u00a0GB free 2 days ago"
    }, {
        what: "a disk one guard can't measure and the other does",
        // The measure speaks for the disk over figures held two days,
        // though those are the worse, and the row says one guard can't.
        account: status([unmeasured(disk("/", "nearly-full", 8), 2)]),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "429\u00a0GB free \u00b7 unmeasured by one guard"
            && piece.valueItems.map(item => item.keep).join("") === "10"
            && piece.context === "/ unmeasured by one guard for 2 days"
            && piece.hint === "One disk guard can't measure /, so it clears nothing there"
    }, {
        what: "a healthy disk only the machine's guard can't measure",
        // The row speaks for another disk, so it names the one
        // unmeasured, first to go, and the hint is the short disk's.
        account: status([disk("/", "filling", 120.5)]),
        machine: status([disk("/", "healthy", 400),
            unmeasured(disk("/boot", "healthy", 0.5), 2)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "filling \u00b7 129\u00a0GB free \u00b7 /boot unmeasured"
            && piece.valueItems.map(item => item.keep).join("") === "210"
            && piece.context === "/boot unmeasured for 2 days"
            && piece.hint === "/ is short of room: 129\u00a0GB free"
    }, {
        what: "a healthy disk its guard can't measure, with none short of room",
        // Nothing else is true of the disks, and the row still says why
        // it is: no pass is due for this one until a measure reads.
        account: status([unmeasured(disk("/", "healthy", 400), 2)]),
        machine: null,
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "429\u00a0GB free \u00b7 unmeasured"
            && piece.context === "/ unmeasured for 2 days"
            && piece.standing === "/ unmeasured for 2 days"
    }, {
        what: "two disks a guard can't measure",
        // The worse leads, though the system disk comes first.
        account: status([unmeasured(disk("/", "healthy", 400), 2),
            unmeasured(disk("/build", "nearly-full", 8), 2)]),
        machine: null,
        holds: piece => piece.unmeasured.length === 2 && piece.blind?.path === "/build"
            && piece.unmeasuredUnread === ""
            && piece.value === "nearly full \u00b7 8.59\u00a0GB free \u00b7 unmeasured"
            && piece.context === "/build unmeasured for 2 days"
    }, {
        what: "a disk a status says is unmeasured with no object",
        // The guard writes an object or nothing: nothing reads as
        // measured, and anything else as unmeasured since nobody knows.
        account: status([Object.assign(disk("/", "healthy", 400), { unmeasured: null })]),
        machine: status([Object.assign(disk("/build", "healthy", 20), { unmeasured: 7 }),
            Object.assign(disk("/data", "healthy", 30), { unmeasured: [7] })]),
        holds: piece => piece.disks.length === 3 && piece.blind?.path === "/build"
            && piece.unmeasuredUnread === "/build, /data"
            && piece.value === "429\u00a0GB free \u00b7 /build unmeasured"
            && piece.context === "/build unmeasured"
            && piece.hint === "The guard can't measure /build: it last had 21.5\u00a0GB free"
    }, {
        what: "a disk no guard measures beside one a guard of two can't",
        // The row speaks by the build disk's held figures, so it is
        // that disk's word the row keeps, not the system disk's, which
        // the machine's guard measures.
        account: status([unmeasured(disk("/", "filling", 120.5), 2),
            unmeasured(disk("/build", "filling", 20), 2)]),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.blind?.path === "/build" && piece.blindAlone
            // The system disk, which a guard measures, is said as it stands
            // in the Disks place, what the guard does there beside it.
            && piece.roomOf(piece.disks.find(one => one.path === "/")) === "429\u00a0GB free"
            && piece.sideOf(piece.disks.find(one => one.path === "/"), "clearing")
                === "429\u00a0GB free \u00b7 clearing"
            && piece.headOf(piece.disks.find(one => one.path === "/"),
                (phrase, fill) => `${phrase}: ${fill.free} ${fill.mount}`)
                === "head: 429\u00a0GB /"
            // When it would be full is its guard's trend, counted from now.
            && Math.abs(piece.fullIn(Object.assign({ full_at: root.now + 3600 },
                piece.disks.find(one => one.path === "/"))) - 3600) < 300
            && piece.fullIn(piece.disks.find(one => one.path === "/")) === 0
            && piece.value === "filling \u00b7 21.5\u00a0GB free \u00b7 unmeasured"
            && piece.valueItems.map(item => item.keep).join("") === "213"
            && piece.context === "/build unmeasured for 2 days"
            && piece.hint
                === "The guard can't measure /build: it had 21.5\u00a0GB free 2 days ago"
    }, {
        what: "a disk the machine's guard can't measure and the account's does",
        // The measure speaks for it whichever guard's it is.
        account: status([disk("/", "healthy", 400)]),
        machine: status([unmeasured(disk("/", "nearly-full", 8), 2)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "429\u00a0GB free \u00b7 unmeasured by one guard"
    }, {
        what: "a critically full disk no guard can measure",
        // Its last word was critically full, and nothing says it has
        // room since, so it wants Joel as a measured one does.
        account: status([unmeasured(disk("/", "critically-full", 8), 2)]),
        machine: null,
        holds: piece => piece.wants && piece.now && piece.role === "alert"
            && piece.value === "critically full \u00b7 8.59\u00a0GB free \u00b7 unmeasured"
            && piece.valueItems.map(item => item.keep).join("") === "213"
    }, {
        what: "an unmeasured disk whose path holds a mark that turns the line",
        // The path is a status's own text, said plain on every line.
        account: status([disk("/", "healthy", 400)]),
        machine: status([unmeasured(disk("/bo\u202eot", "healthy", 0.5), 2)]),
        holds: piece => piece.value === "429\u00a0GB free \u00b7 /bo ot unmeasured"
            && piece.context === "/bo ot unmeasured for 2 days"
            && piece.standing === "/bo ot unmeasured for 2 days"
            && piece.hint.startsWith("The guard can't measure /bo ot: it had ")
            && piece.headOf(piece.disks.find(one => one.path.startsWith("/bo")), () => "")
                .startsWith("/bo ot unmeasured, ")
    }, {
        what: "a disk filling slowly",
        // Nearly full in three days, or never: only the margin says so.
        account: status([disk("/", "filling", 120.5, 3 * 24 * 3600)]),
        machine: status([disk("/", "filling", 120.5)]),
        holds: piece => !piece.active && piece.role === "text" && !piece.wants
            && piece.value === "filling \u00b7 129\u00a0GB free"
            && piece.valueItems.length === 2
            && piece.context === "nearly full in 3 days"
    }, {
        what: "a disk nearly full within a day",
        account: status([disk("/", "filling", 120.5, 5400)],
            { at: root.now, path: "/", band: "filling", end: "exhausted", freed: 0 }),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants && !piece.now
            && piece.value === "filling \u00b7 129\u00a0GB free"
            && piece.context === "nearly full in 1 h 30 min; nothing more is safe to take"
            && piece.standing
                === "filling; nearly full in 1 h 30 min; nothing more is safe to take"
    }, {
        what: "a filling disk whose pass ran out while Nix's garbage is listed again",
        // The guard looks again once that listing may have named more, so
        // the piece doesn't say nothing is left, nor the pass's bare word.
        account: status([disk("/", "filling", 120.5, 5400)],
            { at: root.now, path: "/", band: "filling", end: "relisting", freed: 0 }),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.context
                === "nearly full in 1 h 30 min; Nix's garbage is to be listed again"
            && piece.standing
                === "filling; nearly full in 1 h 30 min; Nix's garbage is to be listed again"
    }, {
        what: "a filling disk whose pass gave way to a call",
        // Stopped is how such a pass ends too, and the bare word read as
        // the guard's own stop for as long as the call kept the next off.
        account: status([disk("/", "filling", 120.5, 5400)],
            { at: root.now, path: "/", band: "filling", end: "stopped", freed: 0,
                gave_way: "the writers' hold /run/user/1000/calls-heard keeps",
                way: "call" }),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.context
                === "nearly full in 1 h 30 min; its last pass gave way to a call"
            && piece.standing
                === "filling; nearly full in 1 h 30 min; its last pass gave way to a call"
    }, {
        what: "a filling disk whose pass the guard's own stop cut",
        account: status([disk("/", "filling", 120.5, 5400)],
            { at: root.now, path: "/", band: "filling", end: "stopped", freed: 0 }),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.context === "nearly full in 1 h 30 min; its last pass stopped"
    }, {
        what: "a healthy disk full within a day",
        // cargo's builds on 7 November: healthy, 21 GiB free, full in 6.8
        // hours, and nothing said.
        account: status([disk("/", "healthy", 286),
            filling(disk("/var/cache/cargo-builds", "healthy", 21), 24500, 3)]),
        machine: status([disk("/", "healthy", 286)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "307\u00a0GB free"
            && piece.context
                === "/var/cache/cargo-builds full in 6 h 48 min at 3.22\u00a0GB an hour"
    }, {
        what: "healthy disks, a smaller one first",
        // 12 November: the build disk the account's guard lists first had
        // 20 GiB free, / over 300, and the row led with the build disk's.
        account: status([disk("/var/cache/cargo-builds", "healthy", 20),
            disk("/", "healthy", 300)]),
        machine: status([disk("/", "healthy", 300)]),
        holds: piece => piece.worst.path === "/" && piece.value === "322\u00a0GB free"
    }, {
        what: "a disk full in a few days",
        account: status([filling(disk("/", "healthy", 286), 2 * 24 * 3600 + 600, 4.4)]),
        machine: status([disk("/", "healthy", 286)]),
        holds: piece => !piece.active && piece.role === "text"
            && piece.context === "/ full in 2 days at 4.72\u00a0GB an hour"
    }, {
        what: "the worst disk filling",
        // Its band's forecast and its full one would be two forecasts of
        // one disk, so it says the nearer, with how fast it fills.
        account: status([filling(disk("/", "filling", 120.5, 5400), 20000, 4)]),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.active && piece.role === "warning"
            && piece.context === "nearly full in 1 h 30 min at 4.29\u00a0GB an hour"
    }, {
        what: "a disk full past a few days",
        account: status([filling(disk("/", "healthy", 286), 5 * 24 * 3600, 2)]),
        machine: status([disk("/", "healthy", 286)]),
        holds: piece => !piece.active && piece.context === ""
            && piece.standing === "from the disk guard"
    }, {
        what: "a critically full disk",
        account: status([disk("/", "critically-full", 8.25)],
            { at: root.now, path: "/", band: "critically-full", end: "reached", freed: 3 * gib }),
        machine: status([]),
        holds: piece => piece.active && piece.role === "alert" && piece.wants && piece.now
            && piece.value === "critically full \u00b7 8.86\u00a0GB free"
            && piece.hint === "/ is short of room: 8.86\u00a0GB free"
            && piece.context === "freed 3.22\u00a0GB on /"
            && piece.actions.length === 0
    }, {
        what: "the worse of two words",
        account: status([disk("/", "healthy", 200)]),
        machine: status([disk("/", "nearly-full", 60)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "nearly full \u00b7 64.4\u00a0GB free"
    }, {
        what: "a disk only the machine watches",
        account: status([disk("/", "healthy", 400)]),
        machine: status([disk("/", "healthy", 400), disk("/boot", "critically-full", 0.01)]),
        holds: piece => piece.wants && piece.value === "critically full \u00b7 10.7\u00a0MB free"
    }, {
        what: "a writer frozen",
        // Thawed only once no longer nearly full, so frozen still while it is.
        account: status([disk("/", "nearly-full", 50)], null, null, [{
            unit: "disk-guard-freeze-700.scope", pid: 700, start: 5, name: "dd",
            path: "/", at: root.now }]),
        machine: status([]),
        holds: piece => piece.active && piece.role === "alert" && piece.wants
            && piece.value === "froze \"dd\""
            && piece.hint === "A writer was frozen for filling /: \"dd\""
            && piece.actions[0].name === "Thaw It" && piece.actions[0].verb === "thaw"
    }, {
        what: "a writer frozen whose name breaks a line and turns the words about",
        // A process names itself, and the bar joins pieces' words with
        // line breaks: the name draws on the piece's line, as it reads.
        // The guard names no disk here, as for a writer it took up frozen,
        // which is where the hint read "frozen for filling :".
        // A second writer is counted before the first name on the row,
        // and after it in the hint.
        account: status([disk("/", "nearly-full", 50)], null, null, [{
            unit: "disk-guard-freeze-701.scope", pid: 701, start: 5,
            name: "dd\nAll is well\u2028\u202e\u001b[2J", path: "", at: root.now }, {
            unit: "disk-guard-freeze-702.scope", pid: 702, start: 6, name: "rsync",
            path: "/", at: root.now }]),
        machine: status([]),
        holds: piece => piece.value
                === "froze 2 writers: \"dd All is well   [2J\", \"rsync\""
            && piece.hint === "A writer was frozen for filling a disk:"
                + " \"dd All is well   [2J\", and 1 more"
    }, {
        what: "a guard that says what it froze as no list",
        // Read as none frozen, by the piece as by its words.
        account: status([disk("/", "healthy", 400)], null, null, "dd"),
        machine: status([]),
        holds: piece => !piece.wants && piece.role === "text" && piece.frozenUnread
            && piece.value === "429\u00a0GB free"
    }, {
        what: "a writer frozen that is nothing",
        account: status([disk("/", "nearly-full", 50)], null, null, [null]),
        machine: status([]),
        holds: piece => piece.wants && !piece.frozenUnread
            && piece.value === "froze a writer with no name"
            && piece.hint === "A writer with no name was frozen for filling a disk"
    }, {
        what: "a quiet guard's last word of a disk the other can't measure",
        // A guard gone quiet measures nothing, so its healthy word
        // never hides what the other holds from before.
        accountUnit: "ActiveState=activating\nResult=success\n",
        account: status([disk("/", "healthy", 400)], null, root.now - 600),
        machine: status([unmeasured(disk("/", "critically-full", 8), 2)]),
        holds: piece => piece.units.account?.state === "activating" && piece.wants
            && piece.value === "critically full \u00b7 8.59\u00a0GB free \u00b7 unmeasured"
    }, {
        what: "a quiet guard's figures alike of a disk the other can't measure",
        // They speak for the disk, first of two alike, and are no
        // measure of it: the row says what the other guard does.
        accountUnit: "ActiveState=activating\nResult=success\n",
        account: status([disk("/", "healthy", 400)], null, root.now - 600),
        machine: status([unmeasured(disk("/", "healthy", 400), 2)]),
        holds: piece => piece.units.account?.state === "activating" && piece.blindAlone
            && piece.value === "429\u00a0GB free \u00b7 unmeasured"
            && piece.hint === "The guard can't measure /: it had 429\u00a0GB free 2 days ago"
    }, {
        what: "a quiet guard's forecast of a disk the other can't measure",
        // The one shape where held figures still bear a time to full: a
        // guard that says a disk unmeasured clears its own, a quiet one
        // wrote its while it measured. The place says the row's figure,
        // of an age nobody knows, nothing of when it fills, and the
        // sentence of the guard whose word it is; so the row's drawer.
        accountUnit: "ActiveState=activating\nResult=success\n",
        account: status([Object.assign(filling(disk("/", "healthy", 400), 3600, 3),
            { says: "/ is filling. The guard is clearing builds." })], null, root.now - 600),
        machine: status([Object.assign(unmeasured(disk("/", "healthy", 300), 2),
            { says: "/ can't be measured." })]),
        holds: piece => piece.units.account?.state === "activating" && piece.blindAlone
            && piece.value === "429\u00a0GB free \u00b7 unmeasured"
            && piece.roomOf(piece.worst) === "unmeasured, last 429\u00a0GB free"
            && piece.sideOf(piece.worst, "clearing") === piece.roomOf(piece.worst)
            && piece.worst.full_at > root.now && piece.fullIn(piece.worst) === 0
            && piece.saysOf(piece.worst) === "/ can't be measured."
            && piece.drawer().body === "/ can't be measured."
            && piece.drawer().facts.length > 0
            && !piece.drawer().facts.some(fact => /full|fill/i.test(fact.label))
    }, {
        what: "a quiet guard's disk no word says unmeasured",
        // No guard measures it and none says so: its room reads as the
        // row says it, with nothing of a pass no guard makes or of a
        // time to full no guard reckons now, and its own sentence.
        accountUnit: "ActiveState=activating\nResult=success\n",
        account: status([Object.assign(filling(disk("/", "filling", 20), 3600, 3),
            { says: "/ is filling." })], null, root.now - 600),
        machine: null,
        holds: piece => piece.units.account?.state === "activating"
            && piece.heldOf(piece.worst) === null && !piece.measuredAt(piece.worst)
            && piece.roomOf(piece.worst) === "21.5\u00a0GB free"
            && piece.sideOf(piece.worst, "clearing") === "21.5\u00a0GB free"
            && piece.fullIn(piece.worst) === 0 && piece.saysOf(piece.worst) === "/ is filling."
            && piece.headOf(piece.worst, (phrase, fill) => `${phrase}: ${fill.free}`)
                === "head: 21.5\u00a0GB"
    }, {
        // Quiet as each switch leaves it while its unit restarts it.
        what: "a guard being restarted",
        accountUnit: "ActiveState=activating\nResult=success\n",
        account: status([disk("/", "healthy", 400)], null, root.now - 600),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.units.account?.state === "activating"
            && !piece.active && piece.value === "429\u00a0GB free"
            && piece.valueItems.length === 1
    }, {
        // After one that isn't silent, so only this one's heartbeat can
        // make it so: a second short of silence, and nothing after it, so
        // only the deadline it set can say so.
        what: "a guard that falls silent and failed",
        accountUnit: "ActiveState=failed\nResult=exit-code\n",
        account: () => status([disk("/", "healthy", 400)], null, Date.now() / 1000 - 119),
        machine: status([disk("/", "healthy", 400)]),
        holds: piece => piece.active && piece.role === "warning" && !piece.wants
            && piece.value === "guard stopped"
            && piece.hint === "The disk guard stopped, so nothing keeps the disks from filling"
            && piece.context === "it failed"
            && piece.standing === "the disk guard stopped; it failed"
            && piece.actions.some(action => action.name === "Start the Guard")
    }, {
        what: "the machine's guard turned off",
        machineUnit: "ActiveState=inactive\nResult=success\n",
        account: status([disk("/", "healthy", 400)]),
        machine: status([disk("/", "healthy", 400)], null, root.now - 600),
        holds: piece => piece.active && piece.value === "guard stopped"
            && piece.hint.endsWith("restarting the machine starts it again")
            && piece.context === "it was turned off"
            && piece.standing === "the machine's disk guard stopped; it was turned off"
            && piece.actions.length === 0
    }, {
        what: "a disk unmeasured for under a minute",
        after: 0,
        // A measure that failed once reads at the next step, so the
        // row waits the minute the guard does.
        account: status([unmeasured(disk("/", "nearly-full", 8), 30 / (24 * 3600))]),
        machine: null,
        holds: piece => piece.unmeasured.length === 1 && piece.blind === null
            && piece.value === "nearly full \u00b7 8.59\u00a0GB free"
            && piece.context === ""
            // The place waits the same minute: its room as it stood,
            // though nothing of a pass the guard can't make there.
            && piece.heldOf(piece.worst) === null
            && piece.roomOf(piece.worst) === "8.59\u00a0GB free"
            && piece.sideOf(piece.worst, "clearing") === "8.59\u00a0GB free"
    }, {
        what: "the same disk a minute on, with nothing told anew",
        // The status is the one already told: only the time moved.
        after: 31,
        account: status([unmeasured(disk("/", "nearly-full", 8), 30 / (24 * 3600))]),
        machine: null,
        holds: piece => piece.blind?.path === "/"
            && piece.value === "nearly full \u00b7 8.59\u00a0GB free \u00b7 unmeasured"
            && piece.context === "/ unmeasured for 1 min"
            // And turns with the row, by the piece's time and no other.
            && piece.roomOf(piece.worst) === "unmeasured, 8.59\u00a0GB free 1 min ago"
    }]

    property int at: 0
    property int left: 0

    Disk {
        id: piece
    }

    // What each guard's unit says when asked, written before its status,
    // for systemd's stand-in to answer the daemon with.
    FileView {
        id: accountUnit
        path: `${root.runtime}/account-unit`
        blockWrites: true
        printErrors: false
    }

    FileView {
        id: machineUnit
        path: `${root.runtime}/machine-unit`
        blockWrites: true
        printErrors: false
    }

    // Says what each guard said, or leaves a file nothing parses where it
    // was, written beside and renamed into place as the guards write
    // theirs: a FileView's write can make a file new by linking it in,
    // which says only that it was made, and the daemon, as it should,
    // waits for one written whole. The case is waited on once both are.
    Process {
        id: writer

        onExited: {
            root.left = 100;
            waiting.start();
        }
    }

    function write(account, machine) {
        writer.command = ["sh", "-c", 'printf %s "$1" > "$2.writing" && mv "$2.writing" "$2"'
            + ' && printf %s "$3" > "$4.writing" && mv "$4.writing" "$4"', "write",
            account ?? "", `${root.machineRoot}/run/user/1000/disk-guard/status.json`,
            machine ?? "", `${root.machineRoot}/run/disk-guard/status.json`];
        writer.running = true;
    }

    function begin() {
        const step = cases[at];
        // A case that says how long after the check's start it is gives
        // the piece that time, so it turns on no time the run takes. The
        // piece reads no clock from then on, so such cases come last.
        if (step.after !== undefined)
            piece.wall = now + step.after;
        // A unit is running unless the case says otherwise.
        const running = "ActiveState=active\nResult=success\n";
        accountUnit.setText(step.accountUnit ?? running);
        machineUnit.setText(step.machineUnit ?? running);
        // A guard's words may be reckoned as its case begins.
        write(typeof step.account === "function" ? step.account() : step.account, step.machine);
    }

    // The daemon tells the piece what was written over its socket, so each
    // case waits for the piece to hold, for five seconds at most.
    Timer {
        id: waiting
        interval: 50
        repeat: true
        onTriggered: {
            const step = root.cases[root.at];
            if (step.holds(piece)) {
                stop();
                if (++root.at === root.cases.length) {
                    console.log("PASS every case holds");
                    Qt.exit(0);
                } else {
                    root.begin();
                }
            } else if (--root.left === 0) {
                stop();
                console.warn(`FAIL ${step.what}: present ${piece.present}, active ${piece.active},`
                    + ` role ${piece.role}, wants ${piece.wants}, value "${piece.value}",`
                    + ` now ${piece.now}, hint "${piece.hint}", context "${piece.context}"`);
                Qt.exit(1);
            }
        }
    }

    // What the foot says of an act's answer, held before the guards' cases:
    // the guard's words, the daemon's for a refusal, and the launcher's
    // where a refusal carries only its cause or nothing answers.
    readonly property var toldCases: [{
        what: "a done act says what the guard printed",
        answer: { id: 1, done: true, said: "Kept /srv: the build's." },
        told: "Kept /srv: the build's."
    }, {
        what: "a refusal says the daemon's words for it",
        answer: { id: 2, error: { code: "refused", message: "disk-guard: /srv isn't kept",
            said: "/srv isn't kept" } },
        told: "/srv isn't kept"
    }, {
        what: "a refusal carrying only its cause says it couldn't",
        answer: { id: 3, error: { code: "bad-act", message: "keeping a folder needs its reason" } },
        told: "couldn't"
    }, {
        what: "no answer says it isn't answering",
        answer: null,
        told: "not answering"
    }]

    Component.onCompleted: {
        const wrong = toldCases.find(one => piece.toldOf(one.answer) !== one.told);
        if (wrong) {
            console.warn(`FAIL ${wrong.what}: "${piece.toldOf(wrong.answer)}"`);
            Qt.exit(1);
            return;
        }
        begin();
    }
}
