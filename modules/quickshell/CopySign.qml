pragma Singleton
// The sign of a copy a session makes to his clipboard: a node's act puts
// a session's text on the clipboard of the desktop he is at
// (modules/desktop-acts' copy-text), for a session on any machine of the
// realm, and the same run asks here first, `qs ipc call clipboard copied
// ADDRESS BYTES`, so no copy is made that he had no chance to see. It
// answers `shown` once its line is put up (CopySignLine.qml draws it, for
// its moment), `dropped` and why while he couldn't see it (CopySign.js's
// dropped), or `unsigned` for an ask it can't read; the act copies on
// `shown` alone, and on no answer at all it refuses the copy.
//
// It is the shell's own line and no notice: the notices daemon keeps what
// it's sent and may knock for it, and a copy is neither kept nor rung for.
// It lays no row and counts nowhere. Each ask is one line in the journal,
// and a sign that went with no frame of it seen one more.
//
// Whether he could see it is read where the want bell reads it: his away
// mark and the lock from Sessions, a call heard on this machine from
// CallHeard, as the knock reads it, and a shared screen as the copies'
// hiding reads it (launcher/Shared.js), which takes a screen niri hasn't
// said the casts of as shared.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "CopySign.js" as Sign
import "launcher/Shared.js" as Shared

Singleton {
    id: root

    // The line the sign shows, its `name` and the `rest`, or null while
    // none is up.
    property var line: null
    // The ask that line signs, for what the journal says of it after.
    property var signed: null
    // Whether a frame of that sign has been seen, as its line says of the
    // frames niri shows (CopySignLine.qml).
    property bool seen: false
    // How many signs have been put up, so one that takes another's place
    // begins a moment of its own, unseen until a frame of its own is.
    property int raised: 0

    // What the shell answers an act that says the session at `address`
    // copies `bytes` bytes, each as the words it was asked with.
    function copied(address, bytes) {
        const ask = Sign.asked(address, bytes);
        if (ask.lacks) {
            console.warn(Sign.refused(ask.lacks));
            return Sign.UNSIGNED;
        }
        const casts = [Niri.castsHeard, Niri.casts, Recorder.windowSession];
        const why = Sign.dropped({
            away: Sessions.markedAway,
            locked: Sessions.behindTheLock,
            calling: CallHeard.on,
            shared: Shared.hidden(...casts)
        });
        if (why === "")
            root.gone();
        console.info(Sign.said(ask, why, Shared.why(...casts)));
        if (why === "") {
            const name = Sign.named(Sessions.running.concat(Sessions.parked), ask.address,
                presence => Sessions.named(presence));
            root.signed = ask;
            root.line = Sign.line(name, ask.bytes);
            root.raised += 1;
        }
        return Sign.answer(why);
    }

    // Whether a `frame` niri says it showed is one of the sign that's up,
    // which took the line when `after` was the newest frame its window had
    // begun (CopySign.js's ownFrame).
    function ownFrame(frame, after) {
        return Sign.ownFrame(frame, after);
    }

    // A frame of the sign that's up was seen.
    function frameSeen() {
        root.seen = root.line !== null;
    }

    // The sign that's up goes, as its moment is spent or another copy's
    // takes its place. One no frame of was seen is said in the journal,
    // which otherwise says only that it was shown: a screen that showed
    // nothing of it left the copy unseen all the same.
    function gone() {
        if (root.line !== null && !root.seen)
            console.warn(Sign.unseen(root.signed));
        root.seen = false;
    }

    // The sign's moment is over, which puts it down.
    function spent() {
        root.gone();
        root.line = null;
    }

    IpcHandler {
        target: "clipboard"

        function copied(address: string, bytes: string): string {
            return root.copied(address, bytes);
        }
    }
}
