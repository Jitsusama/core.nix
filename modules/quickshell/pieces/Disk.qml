// The disks the guard keeps from filling (modules/disk-guard): how much room
// the worst of them has left and how the guard stands. It hears what the
// account's guard and the machine's write in their status files from the
// machine daemon (Watchers.qml), so it reads no file and asks nothing, and a
// disk both watch is as the worse of them says, or as the one that
// measures it does where the other can't. While a disk is filling the
// guard is only doing its routine
// work, so the piece just says how much is free, unless the disk will be
// nearly full within a day, when it's true and Now shows it with when
// (Joel, 2026-10-26: Now shows a filling disk with its forecast). Any disk
// that will be full within a few days says so, how fast it fills and when,
// whatever its band, and within a day it's true: on 7 November cargo's
// builds were healthy with 21 GiB free, filling 3 GiB an hour and full in
// 6.8 hours, and nothing said so. From
// nearly full it's true and takes the warning colour, and at critically
// full the alert colour, when it wants Joel now:
// the guard is taking all it safely can. A writer the guard froze for
// filling a disk wants him now too, with Thaw It to let it carry on. It's true
// as well when a guard has stopped, since then nothing watches the disks: its
// status going quiet is only the cue for the machine daemon to ask its unit,
// once, and only a unit that says it isn't running shows, since every switch
// restarts the guards
// (Joel, 2026-10-28: "why do i sometimes see disks not watching, wtf does
// that mean?"). It's true as well once a guard has gone a minute
// unable to measure a disk, which gets no pass from it until it can:
// the row says so, beside the room the disk last had where no guard
// measures it, and its words how long. Nothing else asks for
// him, since nothing else needs him. It also
// holds what the guards measured filling the disks, for the launcher's
// Disk to list. Keep, Release and Clear are acts the machine daemon carries
// out with the account's guard, so the piece spawns nothing.
import qs
import Quickshell
import QtQuick
import "../FileFacts.js" as FileFacts
import "DiskWords.js" as DiskWords
import "Drawers.js" as Drawers
import "../launcher/ReadyRows.js" as Ready

Piece {
    id: piece

    readonly property var bands: ["healthy", "filling", "nearly-full", "critically-full"]
    readonly property var said: [account.said, machine.said].filter(status => status !== null)
    // Each disk as the guards say it, one entry a path: { disk, measured },
    // the entry that speaks for it and whether its guard measures it.
    readonly property var merged: {
        const byPath = {};
        for (const status of [account, machine])
            for (const disk of status.said?.filesystems ?? []) {
                // A guard gone quiet measures nothing now, whatever its
                // status last said.
                const told = { disk: disk,
                    measured: !status.silent && !DiskWords.unmeasured(disk) };
                if (!(disk.path in byPath) || tells(told, byPath[disk.path]))
                    byPath[disk.path] = told;
            }
        return Object.values(byPath);
    }
    readonly property var disks: merged.map(told => told.disk)
    // The disk that speaks for the rest: the worst band's, and in one band
    // the system disk's, so a small build disk with room never reads as a
    // nearly full machine (VKCF3Z, 2026-11-12: 20 GB free on the build
    // disk led while / had over 300).
    readonly property var worst: disks.reduce(
        (worst, disk) => worst === null || leads(disk, worst) ? disk : worst, null)
    readonly property bool short: worst !== null && worst.band !== "healthy"
    readonly property bool pressed: short && worst.band !== "filling"
    // A filling disk that will be nearly full within a day.
    readonly property real day: 24 * 60 * 60
    readonly property bool soon: short && worst.band === "filling"
        && typeof worst.forecast === "number" && worst.forecast < day
    readonly property bool criticallyFull: short && worst.band === "critically-full"
    // The disk soonest full, of those either guard says will be within
    // `few` seconds at the fill's trend, or null: { path, full_at,
    // fill_per_hour }. Each guard's own figure counts, since each watches
    // over its own two hours.
    readonly property real few: 3 * day
    readonly property var filling: {
        const now = Date.now() / 1000;
        return said.reduce((all, status) => all.concat(status.filesystems ?? []), [])
            .filter(disk => typeof disk.full_at === "number" && disk.fill_per_hour > 0
                && disk.full_at - now <= few)
            .reduce((soonest, disk) => soonest === null || disk.full_at < soonest.full_at
                ? disk : soonest, null);
    }
    readonly property bool fullSoon: filling !== null
        && filling.full_at - Date.now() / 1000 < day
    // Each guard's own word of each disk it says no step of its can
    // measure.
    readonly property var unmeasured: DiskWords.unmeasuredAmong(said)
    // The disks a status says so of as other than the object a guard
    // writes, each by its path: the row then says the disk unmeasured
    // with no time, and the journal says which and why.
    readonly property string unmeasuredUnread: unmeasured
        .filter(disk => typeof disk.unmeasured !== "object" || Array.isArray(disk.unmeasured))
        .map(disk => DiskWords.pathSaid(disk.path)).join(", ")
    onUnmeasuredUnreadChanged: {
        if (unmeasuredUnread !== "")
            console.warn(`disk: a guard's status says ${unmeasuredUnread} unmeasured as no`
                + " object; the row says it unmeasured, with no time");
    }
    // The disks no guard measures, as `disks` says them: by figures a
    // guard holds from before, or a guard gone quiet left.
    readonly property var dark: merged.filter(told => !told.measured).map(told => told.disk)
    // The one of them the row says unmeasured, or null: of those a
    // guard says so of, gone their minute, the one that leads.
    readonly property var unseen: DiskWords.unmeasuredUnseen(dark, unmeasured, wall,
        (one, other) => leads(one, other))
    // The unmeasured disk the row says, or null: one no guard measures
    // first, since its figures are the old ones, and else one that a
    // guard of two can't.
    readonly property var blind: unseen
        ?? DiskWords.unmeasuredLead(unmeasured, wall, (one, other) => leads(one, other))
    // Whether no guard measures it, so the room said of it is as old;
    // where another still does, the room is that guard's and measured.
    readonly property bool blindAlone: unseen !== null
    // Whether it is the disk the row speaks for, by figures held from
    // before: its word then outlasts them, and leads the hint.
    readonly property bool blindLeads: unseen !== null && unseen.path === worst?.path
    // Its path as the piece's lines say it: a status's own text, so in
    // plain characters.
    readonly property string blindAt: blind === null ? "" : DiskWords.pathSaid(blind.path)
    // Each guard writes its status at least every 30 seconds while it runs,
    // so a quiet one's unit is asked about, and it counts only once its unit
    // says it stopped.
    readonly property bool accountStopped: account.silent && account.unit?.stopped === true
    readonly property bool machineStopped: machine.silent && machine.unit?.stopped === true
    readonly property bool silent: accountStopped || machineStopped
    // What each guard's unit said as it fell silent, for its tests.
    readonly property var units: ({ account: account.unit, machine: machine.unit })
    readonly property var last: account.said?.last ?? null
    // What the account's guard froze for filling a disk, if anything.
    readonly property var frozen: DiskWords.frozenOf(account.said)
    // Whether the account's guard says its frozen as no list, which
    // reads as none: a guard newer than this shell may shape it another
    // way, and the journal then says why the row shows no writer frozen.
    readonly property bool frozenUnread: !Array.isArray(account.said?.frozen ?? [])
    onFrozenUnreadChanged: {
        if (frozenUnread)
            console.warn("disk: the guard's status says what it froze as no list;"
                + " the row shows no writer frozen");
    }
    // What holds the disks, as each guard measured it, biggest first; a
    // folder both measured is one holder, as the later says. A guard
    // measures in its hours once a disk was short of room since its last,
    // so it's empty until one has: { path, name, bytes, clears, owner: { kind, name }, clearable,
    // why, says, kept }, and `ours` where the account's guard measured it,
    // since only that guard keeps what Joel asks it to.
    readonly property var holders: {
        const byPath = {};
        for (const status of said.slice().sort((a, b) => (a.holders_at ?? 0)
            - (b.holders_at ?? 0)))
            for (const holder of status.holders ?? [])
                byPath[holder.path] = Object.assign({}, holder,
                    { ours: status === account.said });
        return Object.values(byPath).sort((a, b) => b.bytes - a.bytes);
    }
    // When they were last measured, in wall seconds, or 0.
    readonly property real holdersAt: said.reduce((latest, status) => Math.max(latest,
        status.holders_at ?? 0), 0)

    present: said.length > 0
    active: pressed || soon || fullSoon || silent || frozen.length > 0 || blind !== null
    role: criticallyFull || frozen.length > 0 ? "alert" : active ? "warning" : "text"
    // Only critically full or frozen wants Joel, and then at once.
    wants: criticallyFull || frozen.length > 0
    now: wants
    value: frozen.length > 0 ? DiskWords.froze(frozen)
        : short || !silent ? valueItems.map(item => item.said).join(" \u00b7 ")
        : "guard stopped"
    // How the worst disk stands, then its room, "nearly full \u00b7 8.59 GB
    // free": a row gives way by whole items, its room first, never cut, and
    // which disk is its drawer's to say (VKCF3Z, 2026-11-08).
    valueItems: worst === null || frozen.length > 0 || !(short || !silent) ? []
        : (short ? [{ said: banded(worst.band), keep: 2 }] : []).concat([{
            said: Drawers.filled((Words.of("on:disk").said ?? {}).free,
                { amount: shown(worst.free) }),
            keep: 1
        }]).concat(blind === null ? [] : [{
            // Held figures never stand without it. Said of another
            // disk, or of one guard of two, it is the first to go: the
            // figures beside it are measured, and the worst disk's.
            said: DiskWords.unmeasuredSaid(blind.path, blind.path === worst.path, blindAlone),
            keep: blindLeads ? 3 : 0
        }])

    title: "Disks"
    // The piece's own words lead: a line takes its direction from its
    // first letter, and a name that opened it in a script read from the
    // right would lay the whole hint out from the right. Only an arrival's
    // notice says a piece's hint (Arrivals.qml), and this piece sends
    // none, so no screen draws these words: they are held to the same
    // reading as the row's for whatever reads a piece's hint.
    hint: frozen.length > 0 ? DiskWords.frozenFor(frozen)
        : blindLeads ? blindHint()
        : short ? `${worst.path} is short of room: ${shown(worst.free)} free`
        : accountStopped ? "The disk guard stopped, so nothing keeps the disks from filling"
        : machineStopped ? "The machine's disk guard stopped, so nothing keeps the disks"
            + " from filling; restarting the machine starts it again"
        : blind !== null ? blindHint()
        : value
    context: {
        const parts = [];
        const next = short ? bands[bands.indexOf(worst.band) + 1] : undefined;
        const banding = next && typeof worst.forecast === "number";
        // The worst disk filling says one forecast, its band's, which is the
        // nearer, with how fast it fills.
        const same = banding && filling !== null && filling.path === worst.path;
        if (blind !== null) {
            const lasted = DiskWords.unmeasuredFor(blind, wall);
            parts.push(`${blindAt} unmeasured` + (blindAlone ? "" : " by one guard")
                + (lasted === null ? "" : ` for ${duration(lasted)}`));
        }
        if (banding)
            parts.push(`${banded(next)} in ${duration(worst.forecast)}`
                + (same ? ` at ${shown(filling.fill_per_hour)} an hour` : ""));
        if (filling !== null && !same)
            parts.push(`${filling.path} full in ${duration(Math.max(0, filling.full_at
                - Date.now() / 1000))} at ${shown(filling.fill_per_hour)} an hour`);
        if (last !== null && last.band !== "healthy") {
            parts.push(last.end === "reached" ? `freed ${shown(last.freed)} on ${last.path}`
                : last.end === "exhausted" ? "nothing more is safe to take"
                : last.end === "stalled" ? "deleting stopped freeing space"
                : last.end === "relisting" ? "Nix's garbage is to be listed again"
                : DiskWords.ended(last));
        }
        if (silent)
            parts.push(stoppedFor((accountStopped ? account : machine).unit.result));
        return parts.join("; ");
    }
    // How the guard stands, in a phrase, beside the launcher's Disk: the
    // band the worst file system is in and what its last pass did, such as
    // "filling; nothing more is safe to take", so Joel sees why the disk is
    // still short.
    readonly property string standing: {
        if (silent)
            return [accountStopped ? "the disk guard stopped"
                : "the machine's disk guard stopped", context]
                .filter(part => part !== "").join("; ");
        const said = [worst && worst.band !== "healthy" ? banded(worst.band) : "", context]
            .filter(part => part !== "");
        return said.length > 0 ? said.join("; ") : "from the disk guard";
    }
    actions: (frozen.length > 0 ? [{
        glyph: Theme.glyph.resume,
        name: "Thaw It",
        verb: "thaw",
        stays: true,
        // The guard's status says it's thawed, which takes the row away.
        run: () => Watchers.act({ act: "disk-thaw" }, null)
    }] : []).concat(accountStopped ? [{
        glyph: Theme.glyph.resume,
        name: "Start the Guard",
        stays: true,
        // Its status beating again is what says it started.
        run: () => Watchers.act({ act: "restart-unit", unit: "disk-guard.service" }, null)
    }] : [])

    // Everything the guards say of the disk shortest of room, under Now's
    // row (Drawers.js), each figure said as the Disks place says it, and
    // what either guard cleared last.
    drawer: worst === null ? null : () => Drawers.disk({
        worst: piece.worst,
        unmeasured: !piece.measuredAt(piece.worst),
        says: piece.saysOf(piece.worst),
        holders: piece.holders,
        cleared: piece.said.reduce((all, status) => all.concat(status.cleared ?? []), [])
            .sort((one, other) => other.at - one.at)
    }, {
        now: Date.now() / 1000,
        named: id => Words.name(id),
        said: Words.of("on:disk").said,
        shown: bytes => piece.shown(bytes),
        duration: seconds => piece.duration(seconds),
        within: path => Files.within(path),
        time: at => Qt.formatDateTime(new Date(at * 1000), "HH:mm")
    })

    // What the guard said of the last Keep or Release, for the foot: the
    // one sentence it prints, or why it couldn't.
    property string told: ""

    // Keeps a folder from the guard's clearing, for Joel's reason, or lets
    // it go again; the account's guard rewrites its status before it
    // answers, so the row has flipped by the time the foot says so.
    function keep(path, reason) {
        tell("disk-keep", { path: path, reason: reason });
    }

    function release(path) {
        tell("disk-unkeep", { path: path });
    }

    // Asks the account's guard to clear what it would take of a folder
    // now, which it starts on its next step, marking the holder clearing.
    function clear(path) {
        tell("disk-clear", { path: path });
    }

    // One at a time, as the guard's foot says one sentence.
    property bool guardAsked: false

    function tell(act, said) {
        if (guardAsked)
            return;
        guardAsked = true;
        told = "\u2026";
        Watchers.act(Object.assign({ act: act }, said), answer => {
            piece.guardAsked = false;
            piece.told = piece.toldOf(answer);
        });
    }

    // The foot's words for an act's answer, as every place words one: what
    // the guard printed where it was done, the daemon's words for a
    // refusal, else "couldn't", and "not answering" where nothing came. A
    // refusal's cause goes to the journal, never the foot.
    function toldOf(answer) {
        if (answer === null || answer === undefined)
            return (Words.of("on:disk").said ?? {}).silent ?? "";
        if (answer.error)
            console.info(`disk: the guard's act was refused: ${answer.error.code}: `
                + `${answer.error.message ?? ""}`);
        return Ready.refusal(answer, Words.field.becoming ?? {}) || (answer.said ?? "");
    }

    // Why a guard stopped, in a phrase, from what its unit's Result says.
    function stoppedFor(result) {
        return result === "success" ? "it was turned off"
            : result === "oom-kill" ? "it ran out of memory"
            : result === "timeout" ? "it took too long to start or stop"
            : result === "start-limit-hit" ? "it failed too often to start again"
            : "it failed";
    }

    // A band in Joel's words, the glossary's: filling, nearly full and
    // critically full, never as the guard's status file spells them.
    function banded(band) {
        return (Words.of("machine:disk").said ?? {})[band] ?? band;
    }

    // The watched disk a path is on: the one whose path holds it longest.
    function holding(path) {
        return disks.filter(disk => path === disk.path || path.startsWith(disk.path === "/" ? "/"
            : `${disk.path}/`)).reduce((best, disk) => best === null
            || disk.path.length > best.path.length ? disk : best, null);
    }

    function worse(one, other) {
        return bands.indexOf(one.band) > bands.indexOf(other.band);
    }

    // Whether `one` speaks for a disk another guard says `other` of,
    // each a { disk, measured }: the one whose guard measures it, over
    // figures held from before a measure failed or a guard went quiet,
    // and of two alike the worse.
    function tells(one, other) {
        return one.measured === other.measured ? worse(one.disk, other.disk) : one.measured;
    }

    // The hint for the disk a guard can't measure: the room it last had
    // and how long ago where no guard measures it, and else that one
    // guard clears nothing there, the room being the other's to say.
    function blindHint() {
        if (unseen === null)
            return `One disk guard can't measure ${blindAt}, so it clears nothing there`;
        const lasted = DiskWords.unmeasuredFor(unseen, wall);
        return `The guard can't measure ${blindAt}: it ` + (lasted === null
            ? `last had ${shown(unseen.free)} free`
            : `had ${shown(unseen.free)} free ${duration(lasted)} ago`);
    }

    // What the Disks place says of each disk the guards watch (Machine.qml),
    // asked here so the place and the row say one thing of a disk. One no
    // guard measures is said as held: the guard keeps its figures as last
    // measured, and the place said them as the room now, with what the
    // guard was doing there and when it would be full.
    // Whether some guard measures `disk` now. One none does is in `dark`:
    // held as last measured, or left by a guard gone quiet, and no guard
    // makes a pass there or says when it fills.
    function measuredAt(disk) {
        return !dark.some(one => one.path === disk.path);
    }
    // What is held of `disk` once the row says it unmeasured, or null.
    function heldOf(disk) {
        return DiskWords.heldOf(disk, { dark: dark, words: unmeasured, now: wall });
    }
    // The room of `disk`, beside it: its entry's own, the figure the row
    // says, and of one held how long ago where that entry's guard says.
    function roomOf(disk) {
        const held = heldOf(disk);
        return DiskWords.roomSaid(shown(disk.free), held !== null,
            held === null || held.lasted === null ? "" : duration(held.lasted));
    }
    // The side of a short disk's row: its room and what the guard is doing
    // about it (`doing`), or the band it's in where the place has no words
    // for that. Of a disk no guard measures, its room alone: the guard
    // makes no pass there.
    function sideOf(disk, doing) {
        return measuredAt(disk) ? `${roomOf(disk)} \u00b7 ${doing ?? banded(disk.band)}`
            : roomOf(disk);
    }
    // How many seconds until `disk` is full at its fill's trend, 0 where
    // its guard gives none or no guard measures it now.
    function fullIn(disk) {
        return measuredAt(disk) && typeof disk.full_at === "number"
            ? disk.full_at - Date.now() / 1000 : 0;
    }
    // The guard's own sentence of `disk`, for its drawer: its entry's,
    // or, of one held by another guard's word over a quiet guard's
    // figures, that guard's, since the quiet one wrote its while it
    // measured.
    function saysOf(disk) {
        if (heldOf(disk) === null || DiskWords.unmeasured(disk))
            return disk.says ?? "";
        return unmeasured.find(word => word.path === disk.path)?.says ?? "";
    }
    // The place's headline for the disk that speaks for the rest, in the
    // place's own words, which `says` fills by the phrase's name; of one
    // no guard measures, which disk and its room as held, its path a
    // status's own text and so said in plain characters.
    function headOf(disk, says) {
        return heldOf(disk) === null ? says("head", { free: shown(disk.free), mount: disk.path })
            : `${DiskWords.pathSaid(disk.path)} ${roomOf(disk)}`;
    }

    // The time, in wall seconds, for what counts how long a disk has
    // gone unmeasured. It is read again as a status is told and as the
    // minute's clock turns, and what reads it is worked out again with
    // it: a guard's status is told only as it changes, and an
    // unmeasured disk's is the one that doesn't. The clock turns on the
    // minute, so a disk no status is told of is first said between one
    // minute and two after its measure failed.
    property real wall: {
        void clock.date;
        void said;
        return Date.now() / 1000;
    }

    SystemClock {
        id: clock
        enabled: piece.unmeasured.length > 0
        precision: SystemClock.Minutes
    }

    function leads(one, other) {
        return worse(one, other) || (!worse(other, one) && one.path === "/");
    }

    // Sizes as every size reads, decimal at three figures, "19.3 GB", for
    // this piece and the Disks place both (VKCF3Z, 2026-11-08).
    function shown(bytes) {
        return FileFacts.weighed(bytes);
    }

    // How long, "5 h 57 min", and past a day in days (Drawers.js), for
    // this piece and the Disks place both.
    function duration(seconds) {
        return Drawers.span(seconds, Words.of("on:disk").said ?? {});
    }

    // Each guard's status, the account's and the machine's, as the machine
    // daemon tells it: what it says, whether it's gone quiet, and how its
    // unit stood as it did.
    component Status: QtObject {
        property var said: null
        property bool silent: false
        property var unit: null
    }

    Status {
        id: account
        said: Watchers.guard
        silent: Watchers.guardSilent
        unit: Watchers.guardUnit
    }

    Status {
        id: machine
        said: Watchers.machineGuard
        silent: Watchers.machineGuardSilent
        unit: Watchers.machineGuardUnit
    }
}
