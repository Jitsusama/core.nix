// Drives the sign of a copy a session makes to his clipboard
// (modules/quickshell/CopySign.qml) through what a node's act asks of it,
// with the sessions, a call, niri's casts and the recorder stood in for:
// a copy is signed by the name his launcher gives its session, its
// hypha's title or its label, never its address, with how many bytes it
// copied, a byte said as one; a session with no name is «a session» with
// its machine, and an address no session goes by «a session»; a name's
// line ends and controls are spaces and its marks that draw as nothing or
// turn the line are left out, so the sign is one line whose own words
// stand, a joiner or a selector stays only where a character is drawn
// before it to shape, one of a run and no more but the joiner after a
// selector, and a name of such marks alone is no name; a session is found
// by any address it goes by; a copy while a sign shows takes its place
// and begins a moment of its own, unseen until it is told a frame of its
// own was seen; of two frames' numbers only the later is a later frame's,
// which is all of its line's rule this holds, the window that numbers
// them not being driven here; a copy dropped or refused while a sign
// shows leaves that sign as it was; and a sign that goes with no frame of
// it seen, by its moment or for another copy's, is said as unseen, once.
// It is dropped, never held, while his
// desktop marks him away, his screen is locked, a call is heard here or
// his screen is shared, the first of those that holds said, and shows
// nothing then; a screen niri hasn't said the casts of drops it as a
// shared one does, and the shell's own recording of a window does not. An
// ask with no address of six to thirty-two capitals and digits, or no
// whole count of bytes from 1 to 65536, is refused and shows nothing.
// The `each-copy-a-session-makes-is-signed` check reads the lines this
// shell says after it, in the order the cases make them
// (copy-sign-said.sh).
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect

ShellRoot {
    id: root

    // A name written with marks that shape: a man, a woman and a girl
    // joined as one emoji of three parts; a heart, the selector that makes
    // it an emoji and the joiner to a flame; then a word whose letters a
    // non-joiner keeps apart.
    readonly property string joined: "\ud83d\udc68\u200d\ud83d\udc69\u200d\ud83d\udc67 "
        + "\u2764\ufe0f\u200d\ud83d\udd25 \u0645\u06cc\u200c\u062e\u0648\u0627\u0647\u0645"
    // One with such marks where nothing is drawn before them to shape: at
    // its start, after a space, a mark left out and a line end, and after
    // another of them.
    readonly property string lone:
        "\u200dA \ufe0fB\u200b\u200dC\n\u200cD\u200d\u200dE\ufe0f\ufe0f\u200c"

    // A session as Sessions.qml lists one: its own address, those it
    // goes by, its title and its machine.
    function session(address, title, others) {
        return {
            address: address,
            machine: "harbour",
            presence: { addresses: [address].concat(others ?? []), title: title }
        };
    }

    // What an ask answered, and the line it left showing, a frame of
    // which is then seen, as its line says of one niri showed.
    function asked(address, bytes) {
        const made = [CopySign.copied(address, bytes), CopySign.line];
        CopySign.frameSeen();
        return made;
    }

    // What a copy of twelve bytes answers and shows while `hold` says
    // something holds, which it then says no longer does.
    function heldBy(hold) {
        CopySign.spent();
        hold(true);
        const made = asked("NIGHT1", "12");
        hold(false);
        return made;
    }

    // What a copy of nine bytes answers while his screen is locked.
    function whileLocked() {
        Sessions.behindTheLock = true;
        const answered = CopySign.copied("NIGHT1", "9");
        Sessions.behindTheLock = false;
        return answered;
    }

    // An answer and its line with the name as its characters' numbers, so
    // two that differ only in marks that draw as nothing read apart.
    function numbered(made) {
        const numbers = Array.from(made[1].name, mark => mark.codePointAt(0).toString(16));
        return [made[0], numbers.join(" "), made[1].rest];
    }

    function lined(name, counted) {
        return { name: name, rest: ` copied ${counted} to the clipboard` };
    }

    function shows() {
        Sessions.running = [session("NIGHT1", "Night Watch"), session("BARE01", ""),
            session("VOID77", "\u200b\u2066\u202e\u061c\u00ad\u034f\udb40\udc01\ud800\u200d\ufe0f"),
            session("JOIN55", root.joined),
            session("LONE66", root.lone)];
        Sessions.parked = [session("HULL22", "Me\u200bnd\nthe\u0007 \u202eHull ", ["ALSO33"])];
        Expect.same("a copy is signed by the name his launcher gives its session and the "
            + "bytes it copied, grouped in threes",
            asked("NIGHT1", "1234"), ["shown", lined("Night Watch", "1,234 bytes")]);
        Expect.same("one byte is said as one, and the most a copy holds is taken",
            [asked("NIGHT1", "1"), asked("NIGHT1", "65536")],
            [["shown", lined("Night Watch", "1 byte")],
                ["shown", lined("Night Watch", "65,536 bytes")]]);
        Expect.same("a session with no name, or one of nothing but marks of each kind that "
            + "draws as nothing, is a session with its machine, never its address, and an "
            + "address no session goes by is a session",
            [asked("BARE01", "12"), asked("VOID77", "12"), asked("GONE99", "12")],
            [["shown", lined("a session on harbour", "12 bytes")],
                ["shown", lined("a session on harbour", "12 bytes")],
                ["shown", lined("a session", "12 bytes")]]);
        Expect.same("a parked session is found by an address it goes by; its name's line "
            + "ends and controls are spaces and its marks that draw as nothing or turn "
            + "the line are left out, so the sign is one line whose own words stand",
            asked("ALSO33", "12"), ["shown", lined("Mend the Hull", "12 bytes")]);
        Expect.same("a joiner and a selector stay in a name where a character is drawn "
            + "before them to shape, so an emoji of three joined parts, one of a "
            + "selector then the joiner, and a word with a non-joiner draw whole",
            numbered(asked("JOIN55", "12")),
            numbered(["shown", lined(root.joined, "12 bytes")]));
        Expect.same("one with nothing to shape, at a name's start, after a space or a line "
            + "end, after a mark left out, or after another but the joiner after a "
            + "selector, is left out",
            numbered(asked("LONE66", "12")),
            numbered(["shown", lined("A BC D\u200dE\ufe0f", "12 bytes")]));
    }

    function moments() {
        CopySign.spent();
        Expect.same("a sign whose moment is spent is put down", CopySign.line, null);
        const before = CopySign.raised;
        const first = CopySign.copied("NIGHT1", "12");
        const second = [CopySign.copied("HULL22", "40"), CopySign.line, CopySign.seen];
        Expect.same("a copy made while a sign shows takes its place, each begins a moment "
            + "of its own, and the one that gave way with no frame of it seen is said "
            + "unseen, which copy-sign-said.sh reads",
            [first, second, CopySign.raised - before],
            ["shown", ["shown", lined("Mend the Hull", "40 bytes"), false], 2]);
        CopySign.frameSeen();
        CopySign.copied("NIGHT1", "7");
        Expect.same("a sign that takes a seen one's place is unseen until a frame of its "
            + "own is, and the seen one is not said unseen", CopySign.seen, false);
        Expect.same("of a frame's number and the newest begun as a sign took the line, "
            + "only a later one is a frame of it",
            [4, 5, 6].map(frame => CopySign.ownFrame(frame, 5)), [false, false, true]);
        Expect.same("a copy dropped or refused while an unseen sign is up leaves it up, "
            + "unseen and not yet said so",
            [whileLocked(), CopySign.copied("night1", "12"), CopySign.line, CopySign.seen],
            ["dropped locked", "unsigned", lined("Night Watch", "7 bytes"), false]);
        CopySign.spent();
        CopySign.spent();
        Expect.same("a sign spent with no frame of it seen is put down as any is, and "
            + "said unseen once", CopySign.line, null);
        CopySign.frameSeen();
        Expect.same("a frame seen while no sign is up is no sign's", CopySign.seen, false);
        asked("NIGHT1", "12");
        Expect.same("a copy dropped while a seen sign is up leaves it seen",
            [whileLocked(), CopySign.seen], ["dropped locked", true]);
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
        Expect.same("a screen niri hasn't said the casts of drops the sign as a shared one "
            + "does, and the shell's own recording of a window does not",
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
                Sessions.behindTheLock = on;
                CallHeard.on = on;
            }), heldBy(on => {
                CallHeard.on = on;
                Niri.castsHeard = !on;
            })],
            [["dropped away", null], ["dropped locked", null], ["dropped call", null]]);
    }

    function refuses() {
        CopySign.spent();
        Expect.same("an ask with no address of six to thirty-two capitals and digits is "
            + "refused and shows nothing, one that ends its line among them",
            ["night1", "NIGH1", "N".repeat(33), "NIGHT 1", "", "NIGHT1\n"].map(address =>
                asked(address, "12")),
            Array(6).fill(["unsigned", null]));
        Expect.same("an ask with no whole count of bytes from 1 to 65536 is refused and "
            + "shows nothing, one that ends its line among them",
            ["0", "65537", "12a", "", "-1", "1.5", "012", " 12", "12\n"].map(bytes =>
                asked("NIGHT1", bytes)),
            Array(9).fill(["unsigned", null]));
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
