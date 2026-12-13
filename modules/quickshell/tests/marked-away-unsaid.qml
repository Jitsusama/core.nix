// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, as tests/marked-away.qml does, where the
// piece is given less than it says with.
//
// A mark whose day can't be said has why written in the journal, once
// the event that changed the mark is over and only for what then stands.
// The marks here are this stage's own, each step taken up as the piece
// says it has settled, so what the journal holds is what these steps
// left and nothing a case about something else happened to
// (tests/marked-away-said.sh reads it): a line for a mark with no time,
// none as it comes off, a line again for the next such mark, as each
// mark on a desktop is an event of its own, none again where that mark
// goes and is back inside one event, none once a day can be
// said, one line for a mark that arrives in parts inside one event, of
// the time it ends with, and none once no mark stands.
//
// Run over a vocabulary with no words for the mark at its row, one
// sentence of its own for the drawer and a word of its own for the
// press's walk (the check sets MARKED_AWAY_WORDS to "bare"), it holds
// that the piece says its own where it is given none, through the piece
// itself, the rest of its drawer's sentences among them, and the
// vocabulary's where it is given one: such a vocabulary is a machine's
// to set whole. Each stage first holds that the vocabulary is the one
// it is for, so a run paired with the other's fails. It exits 0 once
// every step holds, and otherwise 1, saying which didn't; a step the
// piece never settles for is ended by the check's own bound, and the
// last line here that opens "marked-away-unsaid: waiting" names it.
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

    function mark(away, since) {
        Sessions.markedAway = away;
        Sessions.markedSince = since;
    }
    // The row's side and note, and its drawer's body as Now draws it
    // under the note (launcher/Now.qml's line, which tests/marked-away.qml
    // copies and says why).
    function says() {
        return [piece.value, piece.context, Showing.noted(piece.drawer(), piece.context).body];
    }

    // What follows the piece's next word of a mark's day ("told") or its
    // next look for the door ("looked"): taken up once the event that
    // told of it is over, never after a time, so a slow machine only
    // takes longer.
    property var next: null
    function after(change, then) {
        root.next = { change: change, then: then };
    }
    function changed(change) {
        const one = root.next;
        if (one === null || one.change !== change)
            return;
        root.next = null;
        try {
            one.then();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
    function toldSettled() {
        root.changed("told");
    }
    function lookedSettled() {
        root.changed("looked");
    }
    function eventOver() {
        root.changed("event");
    }
    Connections {
        target: piece
        function onUndatedToldChanged() {
            Qt.callLater(root.toldSettled);
        }
        function onLookedChanged() {
            Qt.callLater(root.lookedSettled);
        }
    }

    // The journal's stage. What says the mark and what says its time are
    // made again one after the other, so inside an event a mark may stand
    // for a moment with no time, or the last one's: the fifth step is
    // such an event, and only what it ends with is written. The stage
    // once shared its marks with the press's cases, and what it held of
    // the journal moved with how those were grouped into events; one
    // step could not fail for the fault it named (two councils,
    // 2026-12-12 and 2026-12-13). A step that leaves what was told as
    // it was changes nothing to wait on, and is taken up as its event
    // ends: the piece settles first, having been called on before.
    function unsaid() {
        Expect.same("the vocabulary the journal's stage is run over bears the mark's words, "
            + "as the shipped one does (the stage over a bare one is another, which "
            + "MARKED_AWAY_WORDS names)", typeof Words.of("on:away").said?.on, "string");
        const none = "the mark bears no time the shell takes: none, no number, or one from "
            + "before 2020";
        const long = new Date(2021, 2, 14, 22, 10).getTime();
        const ahead = Date.now() + 600000;
        const steps = [{
            does: () => mark(true, 0),
            what: "a mark with no time has that written once it has settled",
            meant: none
        }, {
            does: () => mark(false, 0),
            what: "the mark coming off leaves the piece no reason told",
            meant: ""
        }, {
            does: () => mark(true, 0),
            what: "the next mark with no time has it written again, each mark being one "
                + "of its own",
            meant: none
        }, {
            does: () => {
                mark(false, 0);
                mark(true, 0);
            },
            ends: "event",
            what: "a mark that goes and is back inside one event, its day unsaid for the "
                + "reason already told, is told of no more (the journal holds no third line)",
            meant: none
        }, {
            does: () => mark(true, long),
            what: "a mark whose day can be said, after one whose couldn't, leaves no reason",
            meant: ""
        }, {
            does: () => {
                mark(false, 0);
                Sessions.markedAway = true;
                mark(true, ahead);
            },
            what: "a mark that arrives in parts inside one event is told of what it ends "
                + "with, a time ahead of the clock, with the time it bears",
            meant: `the mark's time, ${new Date(ahead).toISOString()}, is more than a minute `
                + "ahead of this clock's"
        }, {
            does: () => mark(false, 0),
            what: "no mark, after one whose day couldn't be said, leaves no reason",
            meant: ""
        }];
        const take = at => {
            if (at === steps.length) {
                Qt.callLater(Qt.exit, 0);
                return;
            }
            root.after(steps[at].ends ?? "told", () => {
                Expect.same(steps[at].what, piece.undatedTold, steps[at].meant);
                take(at + 1);
            });
            // A step the piece stays quiet for is never taken up, and the
            // check's bound then ended the run with no step named (a
            // council, 2026-12-13): the last of these lines names it. Its
            // number is what the script reads each of the journal's lines
            // after, so a line too many is laid to the step that left it.
            console.info(`marked-away-unsaid: waiting on the piece for step ${at + 1}: `
                + steps[at].what);
            steps[at].does();
            if (steps[at].ends === "event")
                Qt.callLater(root.eventOver);
        };
        take(0);
    }

    readonly property string usual: "The usual way to take the mark off is to tell a session on "
        + "this machine you're back."
    readonly property string holds: "no bell rings and no message knocks, but for your safe word"
    // The word the check's vocabulary says for the press's walk, and the
    // one sentence it keeps for the drawer: the shipped ones and the
    // piece's own are the same, and so told nothing of which was read
    // (two councils, 2026-12-13).
    readonly property string theirs: "a word this machine set for a walk"
    readonly property string pressed: "A sentence this machine set for the press."

    // Over a vocabulary whose mark bears no words at its row and one
    // sentence for the drawer, as one a machine sets whole and wrote
    // before the mark had the rest (one with no sentence at all reaches
    // only the function, tests/away-mark.qml): the piece's own stand,
    // through the piece itself and not a copy of its wiring (a council,
    // 2026-12-12). Without them a mark with no time had no side, last
    // night's read as tonight's, the row said nothing of what the mark
    // holds, and its drawer nothing of a node that hadn't answered. The
    // premise is held first: the words said are the shipped ones letter
    // for letter, so a run over the shipped vocabulary would pass too.
    function bare() {
        const thing = Words.of("on:away");
        Expect.same("the vocabulary this run is over bears no words for the mark at its "
            + "row, one sentence of its own for the drawer, and a word of its own for the "
            + "press's walk", [thing.said === undefined, thing.tells,
                Words.of("verb:on:away:back").said.outside],
            [true, { press: root.pressed }, root.theirs]);
        const night = new Date();
        night.setDate(night.getDate() - 1);
        night.setHours(22, 10, 0, 0);
        const days = {
            yesterday: "yesterday",
            date: (date, format) => Qt.formatDate(date, format)
        };
        const before = Date.now();
        mark(true, 0);
        const timeless = says();
        mark(true, night.getTime());
        const side = [before, Date.now()].map(now =>
            `since ${When.moment(night.getTime(), now, days)}`).includes(piece.value);
        PiSource.markKind = { state: "not answering", answeredThisWatch: false };
        const unheard = says()[2];
        PiSource.markKind = { state: "answering", answeredThisWatch: true };
        Options.sounds = { addressed: "" };
        mark(true, 0);
        Expect.same("over a vocabulary whose mark bears no words the piece says its own: on "
            + "for a mark with no time, last night's as yesterday's, what the mark holds "
            + "where a knock has a sound and where it has none, how it comes off, and "
            + "first that the node hasn't answered",
            [timeless, side ? "dated" : piece.value, unheard, says().slice(1)],
            [["on", holds, `${usual} No bell rings and no message knocks, but for your safe `
                + "word."], "dated",
                "This machine's node hasn't answered, so the mark is as it was last read "
                    + `and may have come off since. ${usual} No bell rings and no message `
                    + "knocks, but for your safe word.",
                ["no bell rings, and this machine has no knock sound set, so not even your "
                    + "safe word knocks", `${usual} No bell rings, and this machine has no `
                    + "knock sound set, so not even your safe word knocks."]]);
        walked();
    }

    // A walk from outside is told the vocabulary's word for it where the
    // vocabulary has one, and the drawer says the vocabulary's sentence
    // for the press beside the piece's own for the rest: a piece that
    // said its own whatever a machine set held every case (a council,
    // 2026-12-13). The door is stood in, found there and never asked:
    // the press is offered only once it is found.
    function walked() {
        const told = [];
        mark(false, 0);
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "exit 1"] };
        root.after("looked", () => {
            piece.actions[0].run({ launcher: {
                cataloguing: false,
                walking: true,
                walkRefused: why => told.push(why)
            } });
            Expect.same("a walk of the press is told the vocabulary's own word for it, and "
                + "the drawer says the press in the vocabulary's sentence",
                [told, piece.asking, says()[2]], [[root.theirs], false, `${root.pressed} No `
                    + "bell rings, and this machine has no knock sound set, so not even your "
                    + "safe word knocks."]);
            Qt.callLater(Qt.exit, 0);
        });
        console.info("marked-away-unsaid: waiting on the piece to look for its door");
        mark(true, 0);
    }

    Component.onCompleted: {
        try {
            PiSource.markKind = { state: "answering", answeredThisWatch: true };
            // Anything but "bare" once ran the journal's stage, which
            // holds over any vocabulary, so a name that drifted left the
            // bare stage unrun and the check green (a council,
            // 2026-12-13).
            const over = Quickshell.env("MARKED_AWAY_WORDS") ?? "";
            if (over === "bare")
                bare();
            else if (over === "")
                unsaid();
            else
                throw new Error(`MARKED_AWAY_WORDS is "${over}", which names no stage of `
                    + "this test: it is \"bare\" or unset");
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
