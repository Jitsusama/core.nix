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
// both watch, a disk only the machine's guard watches counts, a disk full
// within a few days says when and how fast whatever its band, and is a
// warning within a day, with one forecast when it's the worst disk too, a
// writer frozen wants Joel with a way to let it go on, its name said
// quoted on the piece's line whatever it holds, with words that read whole
// where it has no name or the guard names no disk, a pass that gave way
// says what to in the
// piece's own words by its kind and never the guard's phrase, a guard gone quiet
// whose unit says it's starting again shows nothing, one whose heartbeat
// ages past silence with nothing written after it and whose unit failed is
// a warning of its own saying why, with a way to start it, and the
// machine's guard stopped says a restart starts it, with no way of its
// own, what holds the disks is one list from both guards, biggest first,
// and a guard that never wrote leaves no piece. It exits 0 once every case
// holds, and otherwise 1, saying which
// case didn't.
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
        account: status([disk("/", "nearly-full", 50)], null, null, [{
            unit: "disk-guard-freeze-701.scope", pid: 701, start: 5,
            name: "dd\nAll is well\u2028\u202e\u001b[2J", path: "", at: root.now }]),
        machine: status([]),
        holds: piece => piece.value === "froze \"dd All is well   [2J\""
            && piece.hint
                === "A writer was frozen for filling a disk: \"dd All is well   [2J\""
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

    // What a pass that reached nothing says of its end, held before the
    // guards' cases: each kind of giving way in the piece's own words, a
    // giving way of no kind known here without the guard's phrase, and a
    // status that names none, by a null or by nothing said, as a stop of
    // the guard's own.
    readonly property var endedCases: [{
        what: "a pass that gave way to a disk shorter of room",
        last: { end: "stopped", gave_way: "/builds grown short of room", way: "short" },
        says: "its last pass gave way to a disk shorter of room"
    }, {
        what: "a pass that gave way to a call",
        last: { end: "stopped", gave_way: "the writers' hold /run/user/1000/calls-heard keeps",
            way: "call" },
        says: "its last pass gave way to a call"
    }, {
        // The writer chose its name, and the guard's phrase holds it: the
        // piece draws neither, only its own words for a thaw.
        what: "a pass that gave way to the thaw of a writer named as markup",
        last: { end: "stopped", gave_way: "the thaw of \"<a href='x'>y</a>\" (app.scope),"
            + " frozen for /builds, which has room again", way: "thaw" },
        says: "its last pass gave way to a thaw"
    }, {
        what: "a pass that gave way to a mark's hold",
        last: { end: "stopped", gave_way: "the writers' hold /run/holds/build keeps",
            way: "mark" },
        says: "its last pass gave way to a writers' hold"
    }, {
        what: "a pass a guard from before the kinds says gave way",
        last: { end: "stopped", gave_way: "the writers' hold <b>/run/holds/build</b> keeps" },
        says: "its last pass gave way"
    }, {
        what: "a pass that gave way to a kind this piece doesn't know",
        last: { end: "stopped", gave_way: "the moon", way: "constructor" },
        says: "its last pass gave way"
    }, {
        what: "a pass that gave way to a kind this piece doesn't know, with no phrase",
        last: { end: "stopped", way: "moon" },
        says: "its last pass gave way"
    }, {
        what: "a pass whose giving way is null",
        last: { end: "stopped", gave_way: null, way: null },
        says: "its last pass stopped"
    }, {
        what: "a pass whose giving way is said with nothing",
        last: { end: "stopped", gave_way: "", way: "" },
        says: "its last pass stopped"
    }, {
        what: "a pass whose giving way is no text",
        last: { end: "stopped", gave_way: 7, way: { call: true } },
        says: "its last pass stopped"
    }]

    // A frozen writer's name as the piece says it. Which characters a
    // line doesn't say as written is the away mark's list, held at each
    // range's edges by its own cases (away-mark.qml): these hold that a
    // name goes through it, one character of several ranges each, a
    // character past the first plane and half a pair among them, which a
    // list kept here by hand would most likely miss, that letters of other
    // scripts come through as written, between the marks that keep their
    // direction to themselves, that a name is quoted with nothing in it
    // that closes the quotation or parts the row, a run of such marks
    // said as one, that markup is said as written, and what stands for a
    // name with nothing to draw.
    readonly property var namedCases: [{
        name: "a\u0085b\u061cc\u200fd\u2067e\ufefff\u007fg", says: "\"a b c d e f g\""
    }, {
        name: "a\udb40\udc01b\ud83dc\ud80d\udc30d", says: "\"a b c d\""
    }, {
        name: "caf\u00e9 \u65e5\u672c \u05d0\u05d1",
        says: "\"\u2068caf\u00e9 \u65e5\u672c \u05d0\u05d1\u2069\""
    }, {
        // The name's own such marks are the away mark's to say as spaces.
        name: "\u05d0\u2069\u2068\u05d1", says: "\"\u2068\u05d0  \u05d1\u2069\""
    }, {
        name: "x \u00b7 9 GB \u00b7 free", says: "\"x . 9 GB . free\""
    }, {
        name: "dd\u201d, \"cargo\uff02\u2033", says: "\"dd', 'cargo'\""
    }, {
        // Two apostrophes side by side draw as the mark they stand for.
        name: "dd'', ''cargo", says: "\"dd', 'cargo\""
    }, {
        name: "dd\u2019\u2032`, it's", says: "\"dd', it's\""
    }, {
        name: "<a href='x'>y</a>", says: "\"<a href='x'>y</a>\""
    }, {
        name: "\u3164\u2800\u200b", says: "a writer with no name"
    }, {
        name: "", says: "a writer with no name"
    }, {
        name: undefined, says: "a writer with no name"
    }, {
        name: null, says: "a writer with no name"
    }, {
        name: 7, says: "a writer with no name"
    }]

    // Each mark a name's quotation could seem to close at, which the piece
    // says as an apostrophe, and the characters on either side of each
    // stretch of them, which it says as written: a stretch cut short or
    // reaching too far fails here.
    readonly property string closing: "\"'`\u00a8\u00b4\u02b9\u02ba\u02bb\u02bc\u02c8\u02dd"
        + "\u02ee\u02f6\u05f3\u05f4\u2018\u2019\u201a\u201b\u201c\u201d\u201e\u201f\u2032"
        + "\u2033\u2034\u2035\u2036\u2037\u2057\u275b\u275c\u275d\u275e\u2e42\u3003\u301d"
        + "\u301e\u301f\uff02\uff07"
    readonly property string beside: "\u00a7\u00a9\u00b3\u00b5\u02b8\u02bd\u02c7\u02c9"
        + "\u02dc\u02de\u02ed\u02ef\u02f5\u02f7\u05f2\u2017\u2020\u2031\u2038\u2056\u2058"
        + "\u275a\u275f\u2e41\u2e43\u3002\u3004\u301c\u3020\uff01\uff03\uff06\uff08"

    // What the row and its hint say of the writers frozen, each sentence
    // read whole: two writers are two quotations, one with no name ends no
    // sentence on a colon, and a writer the guard took up frozen, with no
    // disk to its name, is frozen for a disk and not for nothing.
    readonly property var frozenCases: [{
        what: "two writers frozen, one named as two",
        frozen: [{ name: "dd, cargo", path: "/" }, { name: "rsync", path: "/builds" }],
        value: "froze \"dd, cargo\", \"rsync\"",
        hint: "A writer was frozen for filling /: \"dd, cargo\""
    }, {
        // Quoted, it is a name: the words for a writer that has none are
        // told from it.
        what: "a writer frozen that is named as one with no name is",
        frozen: [{ name: "a writer with no name", path: "/" }],
        value: "froze \"a writer with no name\"",
        hint: "A writer was frozen for filling /: \"a writer with no name\""
    }, {
        what: "a writer frozen with no name",
        frozen: [{ name: "\u3164", path: "/" }],
        value: "froze a writer with no name",
        hint: "A writer with no name was frozen for filling /"
    }, {
        what: "a writer the guard took up frozen, with no disk",
        frozen: [{ name: "dd", path: "" }],
        value: "froze \"dd\"",
        hint: "A writer was frozen for filling a disk: \"dd\""
    }, {
        what: "a writer frozen with neither a name nor a disk said",
        frozen: [{}],
        value: "froze a writer with no name",
        hint: "A writer with no name was frozen for filling a disk"
    }, {
        what: "a writer frozen for a disk whose path breaks a line",
        frozen: [{ name: "dd", path: "/mnt/a\nb" }],
        value: "froze \"dd\"",
        hint: "A writer was frozen for filling /mnt/a b: \"dd\""
    }]

    Component.onCompleted: {
        const wrong = toldCases.find(one => piece.toldOf(one.answer) !== one.told);
        if (wrong) {
            console.warn(`FAIL ${wrong.what}: "${piece.toldOf(wrong.answer)}"`);
            Qt.exit(1);
            return;
        }
        const unsaid = endedCases.find(one => piece.ended(one.last) !== one.says);
        if (unsaid) {
            console.warn(`FAIL ${unsaid.what}: "${piece.ended(unsaid.last)}"`);
            Qt.exit(1);
            return;
        }
        const misnamed = namedCases.find(one => piece.named(one.name) !== one.says);
        if (misnamed) {
            console.warn(`FAIL a name said as "${piece.named(misnamed.name)}",`
                + ` not "${misnamed.says}"`);
            Qt.exit(1);
            return;
        }
        const kept = [...closing].find(mark => piece.named(`a${mark}b`) !== "\"a'b\"");
        const taken = [...beside].find(mark => piece.named(`a${mark}b`)
            !== `"\u2068a${mark}b\u2069"`);
        if (kept !== undefined || taken !== undefined) {
            const mark = kept ?? taken;
            console.warn(`FAIL the mark U+${mark.codePointAt(0).toString(16)} in a name is`
                + ` said as "${piece.named(`a${mark}b`)}"`);
            Qt.exit(1);
            return;
        }
        const frozen = frozenCases.find(one => piece.froze(one.frozen) !== one.value
            || piece.frozenFor(one.frozen[0]) !== one.hint);
        if (frozen) {
            console.warn(`FAIL ${frozen.what}: value "${piece.froze(frozen.frozen)}",`
                + ` hint "${piece.frozenFor(frozen.frozen[0])}"`);
            Qt.exit(1);
            return;
        }
        begin();
    }
}
