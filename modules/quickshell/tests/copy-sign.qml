// Drives the sign of a copy a session makes to his clipboard
// (modules/quickshell/CopySign.qml) through what a node's act asks of it,
// with the sessions, a call, niri's casts and the recorder stood in for:
// a copy is signed by the name his launcher gives its session, its
// hypha's title or its label, never its address, with how many bytes it
// copied, a byte said as one; a session with no name is «a session» with
// its machine, and an address no session goes by «a session»; a name's
// line ends and controls are spaces, so the sign is one line; a session
// is found by any address it goes by; a copy while a sign shows takes
// its place and begins its moment again; and the sign is put down once
// its moment is spent, one no frame of was seen said as unseen, once. It
// is dropped, never held, while his desktop
// marks him away, his screen is locked, a call is heard here or his
// screen is shared, the first of those that holds said, and shows
// nothing then; a screen niri hasn't said the casts of is shared, and
// the shell's own recording of a window is not. An ask with no address
// of six to thirty-two capitals and digits, or no whole count of bytes
// from 1 to 65536, is refused and shows nothing.
// The `each-copy-a-session-makes-is-signed` check reads the lines this
// shell says after it, in the order the cases make them
// (copy-sign-said.sh).
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    // A session as Sessions.qml lists one: its own address, those it
    // goes by, its title and its machine.
    function session(address, title, others) {
        return {
            address: address,
            machine: "harbour",
            presence: { addresses: [address].concat(others ?? []), title: title }
        };
    }

    // What an ask answered, and the line it left showing.
    function asked(address, bytes) {
        return [CopySign.copied(address, bytes), CopySign.line];
    }

    // What a copy of twelve bytes answers and shows while `hold` says
    // something holds, which it then says no longer does.
    function heldBy(hold) {
        CopySign.spent(true);
        hold(true);
        const made = asked("NIGHT1", "12");
        hold(false);
        return made;
    }

    function lined(name, counted) {
        return { name: name, rest: ` copied ${counted} to the clipboard` };
    }

    function shows() {
        Sessions.running = [session("NIGHT1", "Night Watch"), session("BARE01", "")];
        Sessions.parked = [session("HULL22", "Mend\nthe\u0007 Hull ", ["ALSO33"])];
        Expect.same("a copy is signed by the name his launcher gives its session and the "
            + "bytes it copied, grouped in threes",
            asked("NIGHT1", "1234"), ["shown", lined("Night Watch", "1,234 bytes")]);
        Expect.same("one byte is said as one, and the most a copy holds is taken",
            [asked("NIGHT1", "1"), asked("NIGHT1", "65536")],
            [["shown", lined("Night Watch", "1 byte")],
                ["shown", lined("Night Watch", "65,536 bytes")]]);
        Expect.same("a session with no name is a session with its machine, never its "
            + "address, and an address no session goes by is a session",
            [asked("BARE01", "12"), asked("GONE99", "12")],
            [["shown", lined("a session on harbour", "12 bytes")],
                ["shown", lined("a session", "12 bytes")]]);
        Expect.same("a parked session is found by an address it goes by, and its name's "
            + "line ends and controls are spaces, so the sign is one line",
            asked("ALSO33", "12"), ["shown", lined("Mend the Hull", "12 bytes")]);
    }

    function moments() {
        CopySign.spent(true);
        Expect.same("a sign whose moment is spent is put down", CopySign.line, null);
        const before = CopySign.raised;
        asked("NIGHT1", "12");
        const second = asked("HULL22", "40");
        Expect.same("a copy made while a sign shows takes its place, and each begins a "
            + "moment of its own",
            [second, CopySign.raised - before],
            [["shown", lined("Mend the Hull", "40 bytes")], 2]);
        CopySign.spent(false);
        CopySign.spent(false);
        Expect.same("a sign spent with no frame of it seen is put down as any is, and "
            + "said unseen once, which copy-sign-said.sh reads", CopySign.line, null);
    }

    function drops() {
        Expect.same("his away mark, his locked screen, a call heard here and a shared "
            + "screen each drop the sign, which then shows nothing",
            [heldBy(on => { Sessions.markedAway = on; }),
                heldBy(on => { Sessions.behindTheLock = on; }),
                heldBy(on => { CallHeard.on = on; }),
                heldBy(on => { Niri.casts = on ? { 4: { kind: "PipeWire" } } : {}; })],
            [["dropped away", null], ["dropped locked", null], ["dropped call", null],
                ["dropped shared", null]]);
        Expect.same("a screen niri hasn't said the casts of is shared, and the shell's own "
            + "recording of a window is not",
            [heldBy(on => { Niri.castsHeard = !on; }),
                heldBy(on => {
                    Niri.casts = on ? { 4: { kind: "PipeWire", session_id: 9 } } : {};
                    Recorder.windowSession = on ? 9 : null;
                })],
            [["dropped shared", null], ["shown", lined("Night Watch", "12 bytes")]]);
        Expect.same("with several holding, the first of his mark, the lock, a call and a "
            + "share is the one said",
            [heldBy(on => {
                Sessions.markedAway = on;
                Sessions.behindTheLock = on;
                CallHeard.on = on;
            }), heldBy(on => {
                CallHeard.on = on;
                Niri.castsHeard = !on;
            })],
            [["dropped away", null], ["dropped call", null]]);
    }

    function refuses() {
        CopySign.spent(true);
        Expect.same("an ask with no address of six to thirty-two capitals and digits is "
            + "refused and shows nothing",
            ["night1", "NIGH1", "N".repeat(33), "NIGHT 1", ""].map(address =>
                asked(address, "12")),
            Array(5).fill(["unsigned", null]));
        Expect.same("an ask with no whole count of bytes from 1 to 65536 is refused and "
            + "shows nothing",
            ["0", "65537", "12a", "", "-1", "1.5", "012", " 12"].map(bytes =>
                asked("NIGHT1", bytes)),
            Array(8).fill(["unsigned", null]));
    }

    // Quickshell hears an exit only once its shell is made, so the exit
    // waits for the event loop, where Expect.run would exit as the cases
    // return and never be heard.
    Component.onCompleted: {
        try {
            shows();
            moments();
            drops();
            refuses();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
