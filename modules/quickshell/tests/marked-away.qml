// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, over the shell's own vocabulary, with what the
// sessions say of the mark and the node that says it stood in for. The
// piece is lit while the desktop marks him away and only then, whatever
// time the mark bears; says "on" for a mark with no time and since when,
// with its date, for one long standing; and its drawer, drawn as Now draws
// it with the row's note, says the whole day, how the mark comes off and
// what it holds once each, in the words the shell ships, and first that
// the node isn't answering where it isn't, or hasn't yet answered this
// watch whole, or is none. A mark just said is dated by the piece's own
// clock, which runs while the piece is lit and only then; and where the
// machine sets no knock's sound the note promises his safe word none. It
// exits 0 once every case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "launcher/Showing.js" as Showing
import "pieces"
import "When.js" as When

ShellRoot {
    id: root

    MarkedAway {
        id: piece
    }

    // What the piece says, and its drawer as Now draws it. The note is
    // laid as launcher/Now.qml lays a piece's (its `Showing.noted` of the
    // drawer and the piece's context): a copy of that line, since Now
    // itself isn't built here, so a change to how Now lays the note wants
    // the same change here.
    function shown() {
        const plate = Showing.noted(piece.drawer(), piece.context);
        return [piece.active, piece.value, piece.context, plate.eyebrow,
            plate.facts.map(fact => `${fact.label}: ${fact.value}`).join("; "), plate.body];
    }

    // The same with the mark and the node that says it stood in: `link`
    // is the node's link, its word and whether this watch has answered
    // whole, or none, as on a machine with no node.
    function marked(away, since, link) {
        Sessions.markedAway = away;
        Sessions.markedSince = since;
        PiSource.markKind = link;
        return shown();
    }

    // A mark said a second ago, on the piece's own clock. The side is
    // said against now as it was read before or after the piece was
    // asked, whichever the piece's clock stood at, so a minute or a day
    // that turns between the two fails nothing.
    function fresh(heard, words) {
        const since = Date.now() - 1000;
        const before = Date.now();
        const said = marked(true, since, heard)[1];
        const meant = [before, Date.now()].map(now => `since ${When.moment(since, now, words)}`);
        Expect.same("a mark just said is dated by the piece's own clock, which runs while "
            + "the piece is lit and stops once it isn't",
            [meant.includes(said) ? "dated" : said, piece.ticking,
                marked(false, since, heard)[0], piece.ticking],
            ["dated", true, false, false]);
    }

    // The node's link as the cases leave it, and the faults a council
    // found said nothing (2026-12-12): a hello before the watch's whole
    // answer, when what is held is still the mark as last read, and no
    // node at all, where reading its word threw.
    function links(long, off, held) {
        const lead = "This machine's node isn't answering, so the mark is as it was last read "
            + `and may have come off since. ${off} ${held}`;
        Expect.same("a mark whose node isn't answering says so before how it comes off, and "
            + "so does one whose node has said hello and not yet answered whole, and one "
            + "with no node to ask",
            [marked(true, long, { state: "not answering", answeredThisWatch: false })[5],
                marked(true, long, { state: "answering", answeredThisWatch: false })[5],
                marked(true, long, null)[5]],
            [lead, lead, lead]);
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
        const heard = { state: "answering", answeredThisWatch: true };
        Expect.same("a mark that isn't there lights nothing, whatever time is said of it",
            marked(false, long, heard)[0], false);
        Expect.same("a mark with no time is lit and says only that it is on",
            marked(true, 0, heard), [true, "on", holds, eyebrow, "", `${off} ${held}`]);
        Expect.same("a mark long standing says its date, and its drawer the whole day",
            marked(true, long, heard), [true, "since 14 Mar 2021 22:10", holds, eyebrow,
                "Away Since: Sunday 14 March 2021, 22:10", `${off} ${held}`]);
        links(long, off, held);
        fresh(heard, {
            yesterday: "yesterday",
            date: (date, format) => Qt.formatDate(date, format)
        });
        // The knock's sound is the machine's to set, and with none set
        // his safe word knocks no more than a message does: the note
        // promised him a sound that was never made (a council,
        // 2026-12-12).
        const soundless = "no bell rings, and this machine has no knock sound set, so not even "
            + "your safe word knocks";
        Options.sounds = { addressed: null };
        Expect.same("where the machine sets no knock's sound the note says his safe word "
            + "makes none either, at the row and in the drawer",
            marked(true, 0, heard).slice(2), [soundless, eyebrow, "",
                `${off} No bell rings, and this machine has no knock sound set, so not even `
                    + "your safe word knocks."]);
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
