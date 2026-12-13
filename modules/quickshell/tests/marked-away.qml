// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, over the shell's own vocabulary, with what the
// sessions say of the mark and the node that says it stood in for. The
// piece is lit while the desktop marks him away and only then, whatever
// time the mark bears; says "on" for a mark with no time and since when,
// with its date, for one long standing; and its drawer, drawn as Now draws
// it with the row's note, says the whole day, how the mark comes off and
// what it holds once each, in the words the shell ships, and first that
// the node hasn't answered where it isn't answering, or hasn't yet
// answered this watch whole, or is none. A mark just said, lighting the
// piece anew, is dated, and the piece's clock then reads its minute's
// start and runs while the piece is lit and only then; where the machine
// sets no knock's sound, as the shell is given it or as none at all, the
// note promises his safe word none; and a mark whose day can't be said
// has why written in the journal once it has settled, never for a time
// that only arrives a moment after the mark.
//
// Run again over a vocabulary whose mark bears no words (the check sets
// MARKED_AWAY_WORDS to "bare"), it holds that the piece then says its
// own: such a vocabulary is a machine's to set whole.
//
// Its row offers a press that says he is back where the machine's door for
// one is there, and only there: the cases press it over doors stood in,
// one that refuses, one that marks him back, one asked wrongly and one on
// a machine that keeps no mark, and hold what the row and its drawer say
// through each, that a press being asked offers no second, that one whose
// program can't be started ends as a fault, and that a machine that keeps
// no mark is offered none again. The press is his own Return alone: one
// a walk from outside makes asks nothing of the door and tells the walk
// why. A press is the press of the mark it was made over: one whose door
// ends after the mark came off, one made over a mark since said again,
// and one whose door ends after the mark was said again, are forgotten.
// What the journal holds of each press, and of a
// mark with no day to say, is read by tests/marked-away-said.sh. It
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

    // What When.js's day takes to say a mark's day, as the piece gives it.
    readonly property var days: ({
        yesterday: "yesterday",
        date: (date, format) => Qt.formatDate(date, format)
    })
    // What a mark's side may say of `since`: read at `before`, a time
    // taken before the piece was asked, or at now, after it. The piece
    // reads its line between the two, so a day that turns there fails
    // nothing.
    function sides(since, before) {
        return [before, Date.now()].map(now => `since ${When.moment(since, now, root.days)}`);
    }

    // A mark said a second ago that lights the piece anew, as a mark
    // does on a desktop, where the piece has stood unlit for hours: its
    // clock is read as it is lit. That reading is the minute's start, the
    // grain the piece's clock is set to, and no time of the shell's own
    // taken as the piece was made (a council, 2026-12-12). A clock left
    // at an old reading is beyond a case: none can set the clock, and a
    // reading milliseconds old dates this mark the same.
    function fresh(heard) {
        marked(false, 0, heard);
        const before = Date.now();
        const said = marked(true, before - 1000, heard)[1];
        const starts = [before, Date.now()].map(now => now - now % 60000);
        Expect.same("a mark just said that lights the piece is dated, and the piece's "
            + "clock reads its minute's start and runs while the piece is lit and only then",
            [sides(before - 1000, before).includes(said) ? "dated" : said,
                starts.includes(piece.readAt) ? "the minute's start" : piece.readAt,
                piece.ticking, marked(false, 0, heard)[0], piece.ticking],
            ["dated", "the minute's start", true, false, false]);
    }

    // The node's link as the cases leave it, and what a council found
    // said nothing (2026-12-12): a hello before the watch's whole answer,
    // when what is held is still the mark as last read. The third, no
    // node at all, is a guard and no sighting: the shell reads the mark
    // from the node, so with none the piece is never lit; the case holds
    // only that the piece doesn't throw over it and warns rather than
    // vouches.
    function links(long, off, held) {
        const lead = "This machine's node hasn't answered, so the mark is as it was last read "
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
        Expect.same("a mark whose time is ten minutes ahead of the clock says only that it "
            + "is on", marked(true, Date.now() + 600000, heard).slice(0, 2), [true, "on"]);
        fresh(heard);
        // The knock's sound is the machine's to set, and with none set
        // his safe word knocks no more than a message does: the note
        // promised him a sound that was never made (a council,
        // 2026-12-12). The shell is given "" for a machine that sets none
        // (home.nix writes the option through `toString`), so that is
        // the one a desktop bears, and null the one a later hand might.
        const soundless = "no bell rings, and this machine has no knock sound set, so not even "
            + "your safe word knocks";
        const unsounded = given => {
            Options.sounds = { addressed: given };
            return marked(true, 0, heard).slice(2);
        };
        const noted = [soundless, eyebrow, "",
            `${off} No bell rings, and this machine has no knock sound set, so not even `
                + "your safe word knocks."];
        Expect.same("where the machine sets no knock's sound, as the shell is given it and "
            + "as none at all, the note says his safe word makes none either, at the row "
            + "and in the drawer", [unsounded(""), unsounded(null)], [noted, noted]);
    }

    // Over a vocabulary whose mark bears no words, as one a machine sets
    // whole and wrote before the mark had any: the piece's own stand,
    // through the piece itself and not a copy of its wiring (a council,
    // 2026-12-12). Without them a mark with no time had no side, last
    // night's read as tonight's, and the row said nothing of what the
    // mark holds.
    function bareCases() {
        const night = new Date();
        night.setDate(night.getDate() - 1);
        night.setHours(22, 10, 0, 0);
        const before = Date.now();
        const said = [marked(true, 0, answers), marked(true, night.getTime(), answers)];
        Options.sounds = { addressed: "" };
        said.push(marked(true, 0, answers));
        const side = sides(night.getTime(), before).includes(said[1][1]) ? "dated" : said[1][1];
        Expect.same("over a vocabulary whose mark bears no words the piece says its own: on "
            + "for a mark with no time, last night's as yesterday's, and what the mark "
            + "holds, where a knock has a sound and where it has none",
            [said[0][1], said[0][2], said[0][5], side, said[2][2], said[2][5]],
            ["on", "no bell rings and no message knocks, but for your safe word", holding,
                "dated", "no bell rings, and this machine has no knock sound set, so not "
                    + "even your safe word knocks",
                "No bell rings, and this machine has no knock sound set, so not even your "
                    + "safe word knocks."]);
    }

    // Why a mark's day can't be said is written in the journal, once the
    // event that changed the mark is over: what says the mark and what
    // says its time are made again one after the other, so a mark whose
    // time arrives a moment after it is told of no missing time. Here a
    // mark with no time, then its time, then one ahead of the clock, are
    // all one event, and only the last is written, which
    // tests/marked-away-said.sh reads.
    function undated() {
        const ahead = Date.now() + 600000;
        marked(false, 0, answers);
        Sessions.markedAway = true;
        Sessions.markedSince = new Date(2021, 2, 14, 22, 10).getTime();
        marked(true, ahead, answers);
        root.after(() => piece.undatedTold !== "", () => {
            Expect.same("a mark whose time is ahead of the clock has that written, with "
                + "the time it bears", piece.undatedTold,
                `the mark's time, ${new Date(ahead).toISOString()}, is more than a minute `
                    + "ahead of this clock's");
            looks();
        });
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
        function onUndatedToldChanged() {
            Qt.callLater(root.turn);
        }
    }

    // A door stood in: whether it is there, and the line and the exit a
    // press over it ends with. It says its line as the real one does, on
    // stdout where it marked him back and on stderr where it didn't, and
    // something else on the other stream first: with every line on
    // stderr, which stream the piece takes its line from was held by no
    // case (a council, 2026-12-12).
    function door(there, code, line) {
        const says = 'if [ "$2" = 0 ]; then echo "say-back: on the other stream" >&2; '
            + 'echo "pi-here: $1"; else echo "on the other stream"; echo "pi-here: $1" >&2; fi; '
            + 'exit "$2"';
        return {
            there: ["sh", "-c", `exit ${there ? 0 : 1}`],
            says: ["sh", "-c", says, "door", line, String(code)]
        };
    }
    // The shell as Now gives it to a piece's act (launcher/Now.qml), with
    // a launcher that says the Return was his, and one that says a walk
    // from outside asked, keeping what the walk is told.
    readonly property var his: ({ launcher: { cataloguing: false, walking: false } })
    property var walkTold: []
    readonly property var walked: ({ launcher: {
        cataloguing: false,
        walking: true,
        walkRefused: why => root.walkTold = root.walkTold.concat([why])
    } })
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
        piece.actions[0].run(root.his);
        const asking = [piece.asking, offers(), piece.context];
        piece.say(root.his.launcher);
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
        // The press is his own Return alone. A walk from outside, which
        // any program of his can ask, an agent's among them, pressed it
        // as he does, so the mark came off and the desk was marked as
        // someone's with nobody at the keys (a council, 2026-12-12).
        piece.actions[0].run(root.walked);
        piece.actions[0]?.run({});
        piece.actions[0]?.run();
        Expect.same("a press a walk from outside makes, and one that comes with no launcher "
            + "to say whose Return it was, ask nothing of the door, and the walk is told "
            + "why, and that nothing asked from outside does it",
            [piece.asking, piece.press, root.walkTold, offers()],
            [false, null, ["the launcher says you're back only at your own Return on Say "
                + "You're Back \u00b7 nothing asked from outside does: a session takes the mark "
                + "off when you tell it you're back"], [act]]);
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
            lateEnd();
        });
    }

    // The door takes the mark off by a file the node reads, so the node's
    // word that it is off may come before the door has ended. A press that
    // ended then was kept, with no mark to be the press of, and the next
    // mark opened as said back and offered no press (a council,
    // 2026-12-12). Its end is still written in the journal.
    function lateEnd() {
        Options.backDoor = door(true, 0, "marked here at 2026-12-12T22:00:00.000Z");
        piece.actions[0].run(root.his);
        marked(false, 0, answers);
        root.after(() => !piece.asking, () => {
            Expect.same("a press whose door ends after the mark has come off is no press of "
                + "the next mark, which is offered one and says what it holds",
                [piece.press, marked(true, 0, answers)[0], told()],
                [null, true, [[act], "no bell rings and no message knocks, but for your safe "
                    + "word", "Say You're Back takes the mark off for every session on this "
                    + `machine. ${holding}`]]);
            faults();
        });
    }

    function faults() {
        const ours = "The press went wrong by the launcher's own fault, which its journal "
            + `names. ${usual} Still on: the press didn't take it off.`;
        press(door(true, 2, "back takes nothing after it"), () => {
            Expect.same("a press asked wrongly says the fault is the launcher's, then the "
                + "usual way, and never the line a fault left", told(), [[act], still, ours]);
            // A mark said again, with a time of its own, while the last
            // still stood is another mark: the press was forgotten only
            // as the mark came off, so one said again while the node was
            // unheard kept the last one's press (a council, 2026-12-12).
            const again = marked(true, new Date(2021, 2, 14, 22, 10).getTime(), answers);
            Expect.same("a mark said again with another time is no mark the last press was "
                + "made over: the press is forgotten and the row says what the mark holds",
                [again[0], piece.press, piece.context],
                [true, null, "no bell rings and no message knocks, but for your safe word"]);
            // A program that isn't there ends no stream and tells no exit,
            // so a press that waited on those was asked for ever.
            press({ there: [], says: ["/stood/no-such/say-back", "door"] }, () => {
                Expect.same("a press whose program can't be started is a fault of the "
                    + "launcher's too, and is offered again", told(), [[act], still, ours]);
                saidAgain();
            });
        });
    }

    // A press belongs to the mark it was made over, by the mark's time.
    // Only a mark that came off while its door was asked was held: with
    // the two times never compared, a press whose door ended after the
    // mark was said again with another time was kept as that mark's,
    // and every case passed (a hand fault, 2026-12-12). Its end is still
    // written in the journal.
    function saidAgain() {
        Options.backDoor = door(true, 1, "the mark was made again");
        piece.actions[0].run(root.his);
        marked(true, new Date(2021, 2, 15, 9, 0).getTime(), answers);
        root.after(() => !piece.asking, () => {
            Expect.same("a press whose door ends after the mark was said again with another "
                + "time is no press of that mark, which is offered one",
                [piece.press, offers()], [null, [act]]);
            keepsNone();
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
            settles();
        });
    }

    // Once a mark's day can be said again, and once no mark stands, the
    // journal is told nothing: the last cases left a mark with no time,
    // which was written, and here a mark with a day follows it and then
    // none at all. A line with no reason for the first, or the missing
    // time of no mark for the second, passed every case (a hand fault,
    // 2026-12-12). Each is read once the piece has settled, which it does
    // by a call made after the event, as these are, and after its own.
    function settles() {
        marked(true, new Date(2021, 2, 14, 22, 10).getTime(), answers);
        Qt.callLater(() => {
            const dated = piece.undatedTold;
            marked(false, 0, answers);
            Qt.callLater(() => {
                Expect.same("a mark whose day can be said, after one whose couldn't, and no "
                    + "mark after that, each leave the piece with no reason told",
                    [dated, piece.undatedTold], ["", ""]);
                Qt.callLater(Qt.exit, 0);
            });
        });
    }

    // The cases that wait on nothing are done as they return; the press's
    // follow them, each stage taken up as a door answers, and the shell is
    // left by a call that waits for the event loop, where Expect.run would
    // exit as the cases return, before Quickshell is ready to.
    Component.onCompleted: {
        try {
            if (Quickshell.env("MARKED_AWAY_WORDS") === "bare") {
                bareCases();
                Qt.callLater(Qt.exit, 0);
                return;
            }
            cases();
            undated();
        } catch (error) {
            Expect.fail(Expect.thrown(error));
        }
    }
}
