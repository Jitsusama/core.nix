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
// machine sets no knock's sound the note promises his safe word none.
//
// Its row offers a press that says he is back where the machine's door for
// one is there, and only there: the cases press it over doors stood in,
// one that refuses, one that marks him back, one asked wrongly and one on
// a machine that keeps no mark, and hold what the row and its drawer say
// through each, that a press being asked offers no second, that one whose
// program can't be started ends as a fault, and that a machine that keeps
// no mark is offered none again. What the journal
// holds of each press is read by tests/marked-away-said.sh. It exits 0
// once every case holds, and otherwise 1, saying which didn't.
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

    // What the cases wait on, a door's answer, and what follows it: a
    // stage is taken up as the piece says its look or its press ended,
    // never after a time, so a slow machine only takes longer (the
    // check's own bound ends a door that never answers).
    property var waits: null
    function after(until, then) {
        root.waits = { until: until, then: then };
        root.turn();
    }
    function turn() {
        const one = root.waits;
        if (one === null || !one.until())
            return;
        root.waits = null;
        try {
            one.then();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
    // Taken up once the event that told of the change is over, when
    // everything the piece says of it has been made again: inside it the
    // row's acts may still be those of a moment before.
    Connections {
        target: piece
        function onLookedChanged() {
            Qt.callLater(root.turn);
        }
        function onAskingChanged() {
            Qt.callLater(root.turn);
        }
        function onPressChanged() {
            Qt.callLater(root.turn);
        }
    }

    // A door stood in: whether it is there, and the line and the exit a
    // press over it ends with.
    function door(there, code, line) {
        return {
            there: ["sh", "-c", `exit ${there ? 0 : 1}`],
            says: ["sh", "-c", 'echo "pi-here: $1" >&2; exit "$2"', "door", line, String(code)]
        };
    }
    // The row's acts as Now lists them, and what it and its drawer say.
    function offers() {
        return piece.actions.map(act => `${act.name} | ${act.verb} | ${act.stays}`);
    }
    function told() {
        return [offers(), piece.context, shown()[5]];
    }
    // A press over `stood`, then `then` once the door has answered.
    function press(stood, then) {
        Options.backDoor = stood;
        piece.actions[0].run();
        const asking = [piece.asking, offers(), piece.context];
        piece.say();
        root.after(() => piece.press !== null && !piece.asking, () => then(asking));
    }

    readonly property string act: "Say You're Back | say | true"
    readonly property string usual: "The usual way to take the mark off is to tell a session on "
        + "this machine you're back."
    readonly property string holding: "No bell rings and no message knocks, but for your safe word."
    readonly property string still: "still on: the press didn't take it off"
    readonly property var answers: ({ state: "answering", answeredThisWatch: true })

    // The press is offered only where the door is there, which the piece
    // looks for as it is lit and again when asked (each minute, on a
    // desktop): a row that could do nothing is never offered.
    function looks() {
        Options.sounds = { addressed: "knock.oga" };
        marked(false, 0, answers);
        Options.backDoor = door(false, 1, "");
        marked(true, 0, answers);
        root.after(() => piece.looked === 1, () => {
            Expect.same("a machine whose door for the press isn't there is offered none, and "
                + "is told the usual way", told(),
                [[], "no bell rings and no message knocks, but for your safe word",
                    `${usual} ${holding}`]);
            Options.backDoor = door(true, 1, "nothing was marked: nobody is there");
            piece.look();
            root.after(() => piece.looked === 2, refuses);
        });
    }

    function refuses() {
        Expect.same("once the door is there the row offers the press, and its drawer says "
            + "what it does", told(),
            [[act], "no bell rings and no message knocks, but for your safe word",
                "Say You're Back takes the mark off for every session on this machine. "
                    + holding]);
        press(Options.backDoor, asking => {
            Expect.same("a press being asked says so and offers no second; refused, the row "
                + "says it is still on, its drawer the door's own line, and the press is "
                + "offered again", [asking, told()],
                [[true, [], "saying you're back"], [[act], still,
                    "Nothing was marked: nobody is there. Still on: the press didn't take "
                        + "it off."]]);
            marks();
        });
    }

    function marks() {
        press(door(true, 0, "marked here at 2026-12-12T21:00:00.000Z"), () => {
            const said = "said back, waiting for this machine's node to say so";
            Expect.same("a press the door took says he is said back while the mark still "
                + "stands, and offers no second", told(),
                [[], said, "Said back, waiting for this machine's node to say so."]);
            Expect.same("the mark coming off forgets the press, and the next mark is offered "
                + "one afresh", [marked(false, 0, answers)[0], piece.press,
                    marked(true, 0, answers)[0], offers()], [false, null, true, [act]]);
            faults();
        });
    }

    function faults() {
        const ours = "The press went wrong by the launcher's own fault, which its journal "
            + `names. ${usual} Still on: the press didn't take it off.`;
        press(door(true, 2, "back takes nothing after it"), () => {
            Expect.same("a press asked wrongly says the fault is the launcher's, then the "
                + "usual way, and never the line a fault left", told(), [[act], still, ours]);
            // A program that isn't there ends no stream and tells no exit,
            // so a press that waited on those was asked for ever.
            press({ there: [], says: ["/stood/no-such/say-back", "door"] }, () => {
                Expect.same("a press whose program can't be started is a fault of the "
                    + "launcher's too, and is offered again", told(), [[act], still, ours]);
                keepsNone();
            });
        });
    }

    function keepsNone() {
        const cloud = "this is a cloud machine: press it there";
        press(door(true, 3, cloud), () => {
            Expect.same("a machine that keeps no mark says so in the door's words and is "
                + "offered no press again, through the next mark too",
                [told(), marked(false, 0, answers)[0], marked(true, 0, answers)[0], told()],
                [[[], still, "This is a cloud machine: press it there. Still on: the press "
                    + "didn't take it off."], false, true,
                    [[], "no bell rings and no message knocks, but for your safe word",
                        `${usual} ${holding}`]]);
            Qt.callLater(Qt.exit, 0);
        });
    }

    // The cases that wait on nothing are done as they return; the press's
    // follow them, each stage taken up as a door answers, and the shell is
    // left by a call that waits for the event loop, where Expect.run would
    // exit as the cases return, before Quickshell is ready to.
    Component.onCompleted: {
        try {
            cases();
            looks();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
