// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, over the shell's own vocabulary, with what the
// sessions say of the mark and the node that says it stood in for. The
// piece is lit while the desktop marks him away and only then, whatever
// time the mark bears; says "on" for a mark with no time and since when,
// with its date, for one long standing; and its drawer, drawn as Now draws
// it with the row's note, says the whole day, how the mark comes off and
// what it holds once each, in the words the shell ships, and first that
// the node isn't answering where it isn't. It exits 0 once every case
// holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "launcher/Showing.js" as Showing
import "pieces"

ShellRoot {
    id: root

    MarkedAway {
        id: piece
    }

    // What the piece says, and its drawer as Now draws it.
    function shown() {
        const plate = Showing.noted(piece.drawer(), piece.context);
        return [piece.active, piece.value, piece.context, plate.eyebrow,
            plate.facts.map(fact => `${fact.label}: ${fact.value}`).join("; "), plate.body];
    }

    function marked(away, since, state) {
        Sessions.markedAway = away;
        Sessions.markedSince = since;
        PiSource.markKind = { state };
        return shown();
    }

    function cases() {
        const off = "The usual way to take the mark off is to tell a session on this machine "
            + "you're back.";
        const holds = "no bell rings and no message knocks, but for your safe word";
        const held = "No bell rings and no message knocks, but for your safe word.";
        const eyebrow = "on this desktop \u00b7 marked away";
        // A day of a year gone by, in the machine's own zone, so what is
        // said of it is the same whenever and wherever the case runs.
        const long = new Date(2021, 2, 14, 22, 10).getTime();
        Expect.same("a mark that isn't there lights nothing, whatever time is said of it",
            marked(false, long, "answering")[0], false);
        Expect.same("a mark with no time is lit and says only that it is on",
            marked(true, 0, "answering"), [true, "on", holds, eyebrow, "", `${off} ${held}`]);
        Expect.same("a mark long standing says its date, and its drawer the whole day",
            marked(true, long, "answering"), [true, "since 14 Mar 2021 22:10", holds, eyebrow,
                "Away Since: Sunday 14 March 2021, 22:10", `${off} ${held}`]);
        Expect.same("a mark whose node isn't answering says so before how it comes off",
            marked(true, long, "not answering")[5],
            "This machine's node isn't answering, so the mark is as it was last read and may "
                + `have come off since. ${off} ${held}`);
    }

    // The cases are done as they return, and the shell is left by a call
    // that waits for the event loop, where Expect.run would exit as the
    // cases return, before Quickshell is ready to.
    Component.onCompleted: {
        try {
            cases();
            Qt.callLater(Qt.exit, 0);
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
