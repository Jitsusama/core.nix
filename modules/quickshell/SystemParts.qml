pragma Singleton
// How each part of the system stands, as the system daemon judges it
// (modules/system): its `part:<name>` records, by name, so a place the
// vocabulary ties to a part (a category's `part`) says from it how it
// stands (launcher/SystemPart.js). Beside them, as `machine`, is this
// machine's own record, the one the summary names, so Machine says only
// what's wrong here and never another machine's trouble, which Agents
// holds (VKCF3Z, [efcaeaf0]); the daemon's own part of every machine is
// `machines`, so the two names never meet. Empty while the daemon isn't
// answering, so no old judgement is shown as current, and a machine
// without the daemon has nothing to say.
//
// The shell holds the daemon's socket from the moment it starts, as it
// holds every daemon's (Daemon.qml), and watches parts always, so home
// is made from what's held. The daemon asks the parts' owners each
// fifteen seconds only while a watch of the machines, as this one is,
// is told at once, since asking them whoever watched cost it 39 to 47
// CPU seconds an hour on a laptop at rest
// (modules/system/src/serve/pace.rs, 2026-12-18). Nothing shows a
// part while the launcher's card is down, so the watch is paced then
// (`shutPace`) and the owners are left be, and asked again with no pace
// as the card comes up, at which the daemon asks them at once where
// what it holds is more than fifteen seconds old.
import Quickshell
import QtQuick

Singleton {
    id: root

    // Each part's record as the daemon last told it, by its name, and this
    // machine's as `machine`.
    property var parts: ({})
    // Whether the daemon is answering, so a part it hasn't said yet reads
    // as unsaid rather than as not read.
    readonly property bool heard: daemon.answeredThisWatch
    // How often the watch is told what moved while the launcher's card is
    // down, in milliseconds: as long as the daemon ever leaves its owners
    // be, so the shut shell never has it ask them sooner.
    readonly property int shutPace: 120000

    Daemon {
        id: daemon

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/system.sock`
        kind: ["summary", "part", "machine"]
        watching: Launched.up ? ({}) : ({ every: root.shutPace })
        keptThroughGap: false
        onHeard: (changed, gone) => {
            const parts = {};
            for (const key in daemon.held) {
                const record = daemon.held[key];
                if (record?.kind === "part" && typeof record.part === "string")
                    parts[record.part] = record;
            }
            const here = daemon.held.summary?.machine;
            const machine = typeof here === "string" ? daemon.held[`machine:${here}`] : null;
            if (machine?.kind === "machine")
                parts.machine = machine;
            root.parts = parts;
            // What it heard, so a test sees the launcher's half apart from
            // the daemon's.
            Report.say(`system parts ${Object.keys(parts).sort().map(name =>
                `${name} ${parts[name].health}`).join(", ")}`);
        }
    }
}
