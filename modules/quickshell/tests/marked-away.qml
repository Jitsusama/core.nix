// Builds the Marked Away piece (modules/quickshell/pieces/MarkedAway.qml)
// through Quickshell itself, over the shell's own vocabulary, with what the
// sessions say of the mark and the node that says it stood in for. The
// piece is lit while the desktop marks him away and only then, whatever
// time the mark bears; says "on" for a mark with no time and since when,
// with its date, for one long standing; and its drawer, drawn as Now draws
// it with the row's note, says the whole day, how the mark comes off and
// what it holds once each, in the words the shell ships, and first that
// the node hasn't answered where it isn't answering, or hasn't yet
// answered this watch whole, or is none. Where the machine sets no
// knock's sound, as the shell is given it or as none at all, the note
// promises his safe word none; and each word the piece keeps of its own,
// for a vocabulary that leaves one out, is the shipped vocabulary's, the
// drawer's sentences it hands on being every one shipped. What the piece
// reads a mark's time against, its clock and the time its line is made,
// is tests/marked-away-clock.qml's; and what it does given less, a mark
// with no day to say or a vocabulary with no words for the mark, is
// tests/marked-away-unsaid.qml's.
//
// Its row offers a press that says he is back where the machine's door for
// one is there, and only there: the cases press it over doors stood in,
// one that refuses, one that marks him back, one asked wrongly, an older
// one that refuses under its name, a program that crashed with the same
// exit, one that is gone by the time it is pressed, a program a signal
// ended and one on a machine that keeps no mark, and hold what the row
// and its drawer say through each, that a press being asked offers no
// second, that one whose program can't be started ends as a fault, that
// a door gone is offered no press until a look finds it again, at once
// or as the clock's reading moves, the press that found none then
// forgotten, and that
// a machine that keeps no mark is offered none again. The press is his own Return alone: one
// a walk from outside makes asks nothing of the door and tells the walk
// why. A press is the press of the mark it was made over: one whose door
// ends after the mark came off, one made over a mark since said again,
// and one whose door ends after the mark was said again, are forgotten.
// His keys say him back with no press: with what the shell keeps of
// them stood in, and the time a key is heard at, a key asks the door
// once they have been back in use ten minutes after a stillness that
// ended since the mark was said, and never while they are still, in use
// from before it, inside those ten minutes, at a locked screen or over a
// mark with no time, nor by one touch five minutes after five of his
// own; a door that refuses them is asked once for each coming back and
// leaves the row as it was, a press of his that then ends by a fault
// changing nothing of that, one that finds nobody at the keys or a
// mark said since among them, one that failed or was gone is asked
// again a minute on, then two, then four, timed in whole minutes
// from the minute's start nearest its ask's end, at a tick handled
// a moment before its minute as at one after, and as long again from
// a clock since set back, and never after a press the door answered,
// whether that came before his keys' own ask or after one that
// failed, and
// from one anew for another coming back; and the minute's tick reads
// keys in use
// with no key newly come, counting the minute a second before it.
// What the journal holds of each press, and of his keys' asks, is read by
// tests/marked-away-said.sh. It exits 0 once every case holds, and
// otherwise 1, saying which didn't.
//
// Long because a press and his keys ask one door of one piece: a key
// under a press, a refusal of his keys that leaves the press offered and
// a machine that keeps no mark are each held across both, each stage
// takes the piece as the one before left it, and the script reads that
// one run's journal in its order.
import qs
import Quickshell
import QtQuick
import "Expect.js" as Expect
import "launcher/Showing.js" as Showing
import "pieces"
import "pieces/AwayMark.js" as AwayMark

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

    // The piece's own words are said only where a machine's vocabulary
    // leaves one out, so one that drifted from the shipped word, or a
    // word shipped with none of the piece's own beside it, was seen by
    // nobody (a council, 2026-12-13). The eyebrow has none: with no word
    // for it the drawer bears no eyebrow. The drawer's sentences reach it
    // only through what the piece hands on (AwayMark.js's tells), which
    // names each: a fifth shipped and never named there would have been
    // dropped without a word, over the shipped vocabulary too (a later
    // council, that day).
    function ownWords() {
        const each = given => Object.keys(given).sort().map(name => `${name}: ${given[name]}`);
        const mark = Words.of("on:away");
        const shipped = Object.assign({}, mark.said, mark.tells,
            { outside: Words.of("verb:on:away:back").said.outside });
        delete shipped.eyebrow;
        const names = Object.keys(shipped).sort();
        Expect.same("each word the vocabulary ships for the mark and its press, fourteen, "
            + "has one of the piece's own, the same letter for letter, and the sentences "
            + "the piece hands its drawer, given none, are every one the vocabulary ships",
            [names.length, names.map(name => AwayMark.own({}, name)), each(AwayMark.tells({}))],
            [14, names.map(name => shipped[name]), each(mark.tells)]);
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
        ownWords();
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

    // What the cases wait on, a door's answer, and what follows it: a
    // stage is taken up as the piece says its look or its press ended,
    // never after a time, so a slow machine only takes longer (the
    // check's own bound ends a door that never answers). Each is named
    // in the log as it is taken up: a wait that never ended was stopped
    // at the bound with no stage said (two councils, 2026-12-13).
    property var waits: null
    function after(what, until, then) {
        console.info(`marked-away: waiting on the piece for ${what}`);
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
    // press over it ends with. It says its line as the real one does, on
    // stdout where it marked him back and on stderr where it didn't, and
    // something else on the other stream first: with every line on
    // stderr, which stream the piece takes its line from was held by no
    // case (a council, 2026-12-12). Asked with more than a press says,
    // as his keys ask it, its line ends with what more it was told.
    function door(there, code, line) {
        const says = 'said="$1"; if [ "$#" -gt 2 ]; then said="$1, asked $3 $4"; fi; '
            + 'if [ "$2" = 0 ]; then echo "say-back: on the other stream" >&2; '
            + 'echo "pi-here: $said"; else echo "on the other stream"; '
            + 'echo "pi-here: $said" >&2; fi; '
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
        root.after(`a press to end over ${stood.says.slice(-2).join(" ")}`,
            () => piece.press !== null && !piece.asking, () => then(asking));
    }

    readonly property string act: "Say You're Back | say | true"
    readonly property string usual: "The usual way to take the mark off is to tell a session on "
        + "this machine you're back."
    readonly property string holding: "No bell rings and no message knocks, but for your safe word."
    readonly property string holds: "no bell rings and no message knocks, but for your safe word"
    readonly property string pressing: "Say You're Back takes the mark off for every session "
        + "on this machine. Ten minutes back at your keys, after ten or more away from "
        + `them, takes it off too. ${holding}`
    readonly property string alone: "This machine's node hasn't answered, so the mark is as it "
        + "was last read and may have come off since. Say You're Back takes the mark off for "
        + `every session on this machine. ${holding}`
    readonly property string still: "still on: the press didn't take it off"
    readonly property string ours: "The press went wrong by the launcher's own fault, which "
        + `its journal names. ${usual} Still on: the press didn't take it off.`
    readonly property var answers: ({ state: "answering", answeredThisWatch: true })

    // The press is offered only where the door is there, which the piece
    // looks for as it is lit and again as its clock's reading moves (each
    // minute, on a desktop): a row that could do nothing is never offered.
    // The reading is moved here as a tick moves it; the look was once
    // asked for by hand, and the wire from the tick to it run by no case
    // (two councils, 2026-12-13).
    function looks() {
        Options.sounds = { addressed: "knock.oga" };
        marked(false, 0, answers);
        Options.backDoor = door(false, 1, "");
        marked(true, 0, answers);
        root.after("its first look", () => piece.looked === 1, () => {
            Expect.same("a machine whose door for the press isn't there is offered none, and "
                + "is told the usual way", told(),
                [[], "no bell rings and no message knocks, but for your safe word",
                    `${usual} ${holding}`]);
            Options.backDoor = door(true, 20, "nothing was marked: nobody is there");
            piece.stoodAt = piece.readAt + 60000;
            root.after("the look a moved reading asks", () => piece.looked === 2, refuses);
        });
    }

    function refuses() {
        piece.stoodAt = Number.NaN;
        Expect.same("once the door is there the row offers the press, and its drawer says "
            + "what it does", told(),
            [[act], "no bell rings and no message knocks, but for your safe word", pressing]);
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
            [false, null, ["the launcher says you're back at your own Return on Say You're "
                + "Back, or by ten minutes back at your keys \u00b7 nothing asked from outside "
                + "does: a session takes the mark off when you tell it you're back"], [act]]);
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
        root.after("a press to end after its mark came off", () => !piece.asking, () => {
            Expect.same("a press whose door ends after the mark has come off is no press of "
                + "the next mark, which is offered one and says what it holds",
                [piece.press, marked(true, 0, answers)[0], told()],
                [null, true, [[act], "no bell rings and no message knocks, but for your safe "
                    + "word", pressing]]);
            faults();
        });
    }

    function faults() {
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
        Options.backDoor = door(true, 20, "the mark was made again");
        piece.actions[0].run(root.his);
        marked(true, new Date(2021, 2, 15, 9, 0).getTime(), answers);
        root.after("a press to end after its mark was said again", () => !piece.asking, () => {
            Expect.same("a press whose door ends after the mark was said again with another "
                + "time is no press of that mark, which is offered one",
                [piece.press, offers()], [null, [act]]);
            olderDoor();
        });
    }

    // An older door ends 1 where it marked nothing, which is also how
    // node ends where the door never ran: a crash was read as the door's
    // refusal, and the drawer said the last line of its stack as why (a
    // council, 2026-12-12). The exit is the door's word only where the
    // last line on stderr bears the door's name; all a crash left is the
    // journal's (tests/marked-away-said.sh).
    function olderDoor() {
        const crashed = 'echo "pi-here: on the other stream"; printf "%s\\n" '
            + '"file:///stood/pi-here.ts:3" "" "SyntaxError: stood in" "Node.js v22" >&2; exit 1';
        press(door(true, 1, "nothing was marked: an older door"), () => {
            Expect.same("an older door's exit under the door's name is its refusal, and "
                + "the drawer says its line", told(), [[act], still,
                    "Nothing was marked: an older door. Still on: the press didn't take it off."]);
            press({ there: ["sh", "-c", "exit 0"], says: ["sh", "-c", crashed] }, () => {
                Expect.same("the same exit with no line of the door's last on stderr is a "
                    + "program that failed: a fault of the launcher's, and no line of its "
                    + "stack is said as why", told(), [[act], still, ours]);
                goes();
            });
        });
    }

    // A press that found no door ends as say-back alone does. The row
    // went on offering it, each press doing nothing (a council,
    // 2026-12-13): the piece forgets the door is there, and offers the
    // press again once a look finds it, forgetting the press that said
    // there is none: the drawer went on saying so beside the press it
    // offered (a later council, that day). The piece looks at once, which
    // here finds the door still gone, and then as its reading moves: the
    // reading is moved for as long as a look is needed, since one may
    // be on its way with the door still gone, and what is waited on is
    // the door found, however many looks that takes.
    function goes() {
        const none = "say-back: this machine's pi has no door for a press yet: tell a session";
        const gone = `echo "${none}" >&2; exit 69`;
        press({ there: ["sh", "-c", "exit 1"], says: ["sh", "-c", gone] }, () => {
            Expect.same("a press that found no door says say-back's line as a refusal, and "
                + "the row offers no press that could do nothing", told(), [[], still,
                    "This machine's pi has no door for a press yet: tell a session. Still on: "
                        + "the press didn't take it off."]);
            Options.backDoor = door(true, 20, "");
            root.after("the door found as the reading moves", () => {
                piece.stoodAt = piece.readAt + 60000;
                return piece.there;
            }, () => {
                Expect.same("once a look the moved reading asked finds the door again the "
                    + "press is offered again, and the drawer says what it does and no "
                    + "longer that there is no door", told(), [[act], holds, pressing]);
                Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", gone] };
                const looks = piece.looked;
                piece.actions[0].run(root.his);
                back(looks);
            });
        });
    }

    // A door swapped under a press is back within the moment, and the
    // row offered nothing for up to a minute (a council, 2026-12-13): the
    // look asked at once finds it. The reading stays stood in where the
    // case before left it, so no tick of the clock asks for a look, and
    // what is waited on is a look ended since the press: waiting on the
    // door alone held before the press had ended, with no look asked (a
    // hand fault, 2026-12-13).
    function back(looks) {
        const found = () => !piece.asking && piece.looked > looks;
        root.after("the look asked at once as a press found no door", found, () => {
            piece.stoodAt = Number.NaN;
            Expect.same("a door gone only for the moment of a press is found by the look "
                + "asked at once: the press is offered again and the drawer says what it "
                + "does", told(), [[act], holds, pressing]);
            killed();
        });
    }

    // A program a signal ended tells no exit of its own and may leave
    // nothing: the journal had nothing after its colon, which the said
    // script's line holds; this holds only how the row reads it.
    function killed() {
        press({ there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] }, () => {
            Expect.same("a press whose program a signal ended is a fault of the launcher's, "
                + "and is offered again", told(), [[act], still, ours]);
            keysWait();
        });
    }

    // His keys say him back by themselves, through the same door, with
    // no press (Joel, 2026-12-11: "we need to have logic to auto-discover
    // when i am back, and it can't be tied simply to agentic use"): a mark
    // said at 05:25 one night stood until 20:15 the next day, most of an
    // hour after his first key, and came off only once he had typed to a
    // session for ten minutes (2026-12-13). What the shell keeps of his
    // keys is stood in (Still.qml's word, whether a key came since the
    // last second with none, and the lock), and so is the time a key is
    // heard at, so no case waits on a clock. A key is said as the shell
    // hears one: no key in the last second, then one.
    readonly property real minute: 60000
    readonly property real saidAway: Date.UTC(2026, 11, 13, 5, 25, 36)
    readonly property real came: Date.UTC(2026, 11, 13, 19, 19, 0)
    function keysAt(word, since, now, locked) {
        Still.all = { state: { word: word, since: since, stillFrom: root.saidAway + 600000 } };
        Still.locked = locked === true;
        piece.keyedAt = () => now;
    }
    function key() {
        Still.inUse = false;
        Still.inUse = true;
        return piece.asking;
    }
    // A minute's tick handled at `at`, the clock saying the minute
    // `at` lies in, or `clock` where a case says another: each tick
    // here once stood the clock a minute on from the build's own time,
    // which a tick weighed by its clock would read in place of the
    // case's. The piece ticks only as its reading moves, so a lay that
    // stands the minute already stood ticks nothing and fails here: a
    // case that expects a tick to count or ask nothing passed on none
    // (a council, 2026-12-14).
    function ticks(at, clock) {
        const was = piece.readAt;
        piece.keyedAt = () => at;
        piece.stoodAt = clock ?? Math.floor(at / root.minute) * root.minute;
        Expect.same("a tick laid moves the clock's reading, since the piece ticks at "
            + "nothing else", piece.readAt !== was, true);
    }
    // His keys in use from `since`: a key in each of `count` minutes, the
    // first of them `from` minutes after `since`, and whether any asked
    // the door. `locked` says they came at a locked screen.
    function typed(word, since, from, count, locked) {
        let asked = false;
        for (let at = from; at < from + count; at += 1) {
            keysAt(word, since, since + at * root.minute, locked);
            asked = key() || asked;
        }
        return asked;
    }
    // A clock read behind over a tally that holds minutes: his keys
    // heard in three minutes of a coming back at `since`, then a key a
    // minute before it. Each such lay says its name to the log, where
    // marked-away-said.sh reads it and the journal's line under it, or
    // that none follows: lines alike and unnamed couldn't say which lay
    // left them, and six were left by the order the cases ran in (a
    // council, 2026-12-14).
    function setBack(name, since) {
        console.info(`marked-away: a clock read behind, ${name}`);
        typed("here", since, 0, 3);
        return typed("here", since, -1, 1);
    }
    // The same over a shell's own start that found no line kept: it
    // says him here since `since` with no stillness beside it
    // (Stillness.js's `started`), which `keysAt` never stands in.
    function startSetBack(name, since) {
        console.info(`marked-away: a clock read behind, ${name}`);
        for (const at of [0, 1, 2, -1]) {
            Still.all = { state: { word: "here", since: since, stillFrom: 0 } };
            Still.locked = false;
            piece.keyedAt = () => since + at * root.minute;
            key();
        }
    }

    // Nothing is asked of the door until his keys have been back in use
    // ten minutes after a stillness that ended once the mark was said,
    // with a key in five minutes that follow one another: "here since" ten
    // minutes old was all that was first asked, which a mouse nudged three
    // times in a night met (HBZALA, 2026-12-13).
    function keysWait() {
        Options.backDoor = door(true, 0, "marked here at 2026-12-13T19:29:00.000Z");
        marked(false, 0, answers);
        // With no mark standing, minutes dropped for a clock read behind
        // are told to nobody: the line ends on a press that takes a mark
        // off, and there is none. Written all the same, every case
        // passed.
        setBack("with no mark standing", root.saidAway + 100 * root.minute);
        marked(true, root.saidAway, answers);
        const asked = [];
        asked.push(typed("still", root.came, 60, 6));
        asked.push(typed("here", root.saidAway - root.minute, 900, 6));
        const nudged = root.saidAway + 180 * root.minute;
        asked.push([1, 8, 12, 19].some(at => typed("here", nudged, at, 1)));
        // The five minutes follow one another: counted over all the
        // minutes since his keys came back, six touches nine minutes apart
        // took the mark off, and so did five minutes of his own keys with
        // one stray touch after he had left (a council, 2026-12-13).
        const sparse = root.saidAway + 220 * root.minute;
        asked.push([1, 10, 19, 28, 37, 46].some(at => typed("here", sparse, at, 1)));
        // The touch that asks is itself one of the five, so after five
        // minutes of his own keys one touch in the eleventh still took
        // the mark off, with nobody there since the fifth: a key must
        // have come in one of the two minutes before it too. A touch in
        // the fourteenth is nine after the last of his. Both lie inside
        // ten minutes of his last key, as a desk gives them: the case
        // that stood here laid eleven with none, which the shell says as
        // a stillness and no key ever follows (a council, 2026-12-14).
        const left = root.saidAway + 400 * root.minute;
        typed("here", left, 1, 5);
        asked.push(typed("here", left, 11, 1));
        const gone = root.saidAway + 430 * root.minute;
        typed("here", gone, 1, 5);
        asked.push(typed("here", gone, 14, 1));
        // Asked for one more key in the two minutes before the newest,
        // two touches two minutes apart did the same, five minutes after
        // three of his own: the five newest keyed minutes must follow
        // one another (a council, 2026-12-14).
        const pair = root.saidAway + 490 * root.minute;
        typed("here", pair, 1, 3);
        asked.push(typed("here", pair, 8, 1) || typed("here", pair, 10, 1));
        // Five minutes of keys that follow one another, the last in the
        // ninth minute, are hands at the keys and still ask nothing: the
        // ten minutes back are their own rule. The lay named for it
        // had four keyed minutes, and failed for the count before the
        // wait was read (a council, 2026-12-14).
        const early = root.saidAway + 520 * root.minute;
        asked.push(typed("here", early, 5, 5));
        // A clock set back leaves his minutes reading nearer than they
        // were: nine minutes of keys, the clock set back five as the
        // minute's tick finds it, and one touch in the tenth minute it
        // then reads followed them (a council, 2026-12-14).
        const stepped = root.saidAway + 550 * root.minute;
        typed("here", stepped, 0, 9);
        Still.inUse = false;
        piece.keyedAt = () => stepped + 4 * root.minute;
        console.info("marked-away: a clock read behind, found by a tick");
        piece.stoodAt = piece.readAt + 60000;
        piece.stoodAt = Number.NaN;
        asked.push(typed("here", stepped, 10, 1));
        // The same, found first by a key: nine minutes of keys, a tick
        // with none in use reading the fourteenth minute, the clock set
        // back four, and one touch before the next tick. Dropped only
        // where a tick read the clock behind, the touch followed his
        // nine as the tenth minute and asked, five and a half minutes
        // after he left, and every case passed (a council, 2026-12-14).
        const touched = root.saidAway + 580 * root.minute;
        typed("here", touched, 0, 9);
        Still.inUse = false;
        piece.keyedAt = () => touched + 14 * root.minute;
        piece.stoodAt = piece.readAt + 60000;
        piece.stoodAt = Number.NaN;
        console.info("marked-away: a clock read behind, found by a key");
        asked.push(typed("here", touched, 10, 1));
        // Once for a drop, not once for a coming back: five minutes
        // heard anew are hands at the keys again, and a clock set back
        // over those drops what his keys gathered since the line. Kept
        // for good, the coming back the line was told of withheld it
        // at every later set back (a council, 2026-12-14).
        const twice = root.saidAway + 600 * root.minute;
        console.info("marked-away: a clock read behind, a first time in a coming back");
        typed("here", twice, 2, 3);
        typed("here", twice, 1, 1);
        typed("here", twice, 2, 5);
        console.info("marked-away: a clock read behind, again after five minutes heard anew");
        typed("here", twice, 5, 1);
        console.info("marked-away: a clock read behind, and again with one minute heard");
        typed("here", twice, 4, 1);
        // The coming back a line was told of is let go by five minutes
        // heard anew whether or not his keys may ask the door: let go
        // only where they may, a drop made while no door was found,
        // after five minutes heard since the line, was withheld for
        // good once the door was found (a council, 2026-12-14).
        const unlatched = root.saidAway + 450 * root.minute;
        console.info("marked-away: a clock read behind, told before the door went");
        typed("here", unlatched, 2, 3);
        typed("here", unlatched, 1, 1);
        piece.there = false;
        typed("here", unlatched, 2, 5);
        console.info("marked-away: a clock read behind, again while no door was found");
        typed("here", unlatched, 5, 1);
        piece.there = true;
        console.info("marked-away: a clock read behind, and that door then found");
        typed("here", unlatched, 6, 1);
        // And kept short of five: one minute heard since the line, the
        // same drop made with the door gone is owed its line and
        // withheld it, the one told already saying the minutes are
        // asked for anew.
        const withheld = root.saidAway + 470 * root.minute;
        console.info("marked-away: a clock read behind, told a minute before the door went");
        typed("here", withheld, 2, 3);
        typed("here", withheld, 1, 2);
        piece.there = false;
        console.info("marked-away: a clock read behind, again with the door gone");
        typed("here", withheld, 1, 1);
        piece.there = true;
        console.info("marked-away: a clock read behind, and withheld once that door is found");
        typed("here", withheld, 2, 1);
        // Keys at a locked screen are nobody known to be him, so the nine
        // minutes of them count for nothing once it is unlocked.
        const shut = root.saidAway + 300 * root.minute;
        typed("here", shut, 1, 9, true);
        keysAt("here", shut, shut + 10 * root.minute);
        asked.push(key());
        // The line says minutes are asked for anew and names the press.
        // Written wherever a mark stood, it said so of keys in use from
        // before the mark, which no minutes turn into an ask, and on a
        // machine whose door wasn't found or that keeps no mark, where
        // the row offers no press (a council, 2026-12-14).
        setBack("keys in use from before the mark", root.saidAway - 30 * root.minute);
        // A drop made where his keys may not ask is owed its line, as
        // the lays below say of a door not found, and each lay here
        // says what becomes of its own: left to the lay after it,
        // only that one's other coming back kept the line from under
        // its name (a council, 2026-12-14).
        const keepsNone = root.saidAway + 340 * root.minute;
        piece.never = true;
        setBack("a machine that keeps no mark", keepsNone);
        piece.never = false;
        console.info("marked-away: a clock read behind, then on a machine that keeps one");
        typed("here", keepsNone, 0, 1);
        // A shell that found no line kept says him here from its own
        // start, a coming back only ten minutes or more after the mark:
        // one sooner never counts, so no minutes of it are asked for
        // anew (a council, 2026-12-14).
        startSetBack("a start that found no line kept, five minutes after the mark",
            root.saidAway + 5 * root.minute);
        startSetBack("a start that found no line kept, ten minutes after the mark",
            root.saidAway + 10 * root.minute);
        // A drop is weighed again once the door is found: judged only
        // as it happened, minutes dropped while the door was looked for
        // went unsaid, and his keys then waited on them (a council,
        // 2026-12-14). Told then, it is said as one from before.
        const found = root.saidAway + 360 * root.minute;
        piece.there = false;
        setBack("no door found", found);
        piece.there = true;
        console.info("marked-away: a clock read behind, then the door found");
        typed("here", found, 0, 1);
        // And owed no more once its minutes are heard anew: his keys
        // wait on none of them by then, and told however long after,
        // the line was written beside an ask made by those minutes (a
        // later council, that day).
        const regathered = root.saidAway + 365 * root.minute;
        piece.there = false;
        setBack("no door found, then five minutes heard anew before it was", regathered);
        typed("here", regathered, 0, 5);
        piece.there = true;
        typed("here", regathered, 5, 1);
        // The mark off and its time left standing: here only that no
        // mark stands withholds the line, where the first lay is held
        // by the mark's time being none as well (a council,
        // 2026-12-14). The shell says no time where no mark stands
        // (SessionLines.js's markedSince), so only a stand-in holds
        // this; the mark said again, the drop is told as any owed is.
        const unmarked = root.saidAway + 380 * root.minute;
        marked(false, root.saidAway, answers);
        setBack("with the mark off and its time left standing", unmarked);
        marked(true, root.saidAway, answers);
        console.info("marked-away: a clock read behind, then the mark said again at that time");
        typed("here", unmarked, 0, 1);
        // A mark said again is another mark: the line told under the
        // one before withholds none under it (a council, 2026-12-14).
        const remarked = root.saidAway + 420 * root.minute;
        console.info("marked-away: a clock read behind, under one mark");
        typed("here", remarked, 2, 3);
        typed("here", remarked, 1, 1);
        marked(true, root.saidAway + 410 * root.minute, answers);
        console.info("marked-away: a clock read behind, then under a mark said again");
        typed("here", remarked, 0, 1);
        marked(true, root.saidAway, answers);
        // The key that does ask, further down, is the fifth keyed minute,
        // each two after the last: the widest five that follow one
        // another, where a step of one alone finds a gap in each.
        asked.push([2, 4, 6, 8].some(at => typed("here", root.came, at, 1)));
        keysAt("here", root.came, root.came + 10 * root.minute, true);
        asked.push(key());
        keysAt("here", root.came, root.came + 10 * root.minute);
        Still.inUse = false;
        asked.push(piece.asking);
        marked(true, 0, answers);
        asked.push(key());
        marked(false, root.saidAway, answers);
        asked.push(key());
        marked(true, root.saidAway, answers);
        piece.there = false;
        asked.push(key());
        piece.there = true;
        Expect.same("his keys ask nothing of the door while they are still, while in use "
            + "from before he said he's away, where a key came in only four minutes of "
            + "twenty, in six minutes each nine after the last, in five and then one six "
            + "minutes on or nine, "
            + "in three and then two touches five and seven minutes on, in five that "
            + "follow one another before the tenth minute back, in nine and one more "
            + "after a clock set back, which a tick finds or the touch itself, or "
            + "in nine of ten at a locked screen, inside their first ten minutes "
            + "back, at a locked screen, with no key come, over a mark that bears no time, "
            + "over a time no mark stands by, or where no door was found",
            [asked, piece.press, told()],
            [[false, false, false, false, false, false, false, false, false, false, false,
                false, false, false, false, false, false], null, [[act], holds, pressing]]);
        const asking = [key(), offers(), piece.context];
        root.after("his keys to say him back", () => piece.press !== null && !piece.asking, () => {
            const saidBack = "said back, waiting for this machine's node to say so";
            const same = key();
            // Said back, the mark waits on the node's word alone, and
            // on no minutes of his keys: a further key of that
            // coming back tells nothing either.
            setBack("after the door said him back", root.came + 200 * root.minute);
            typed("here", root.came + 200 * root.minute, 0, 1);
            const next = root.came + 20 * root.minute;
            const nextAsked = typed("here", next, 6, 4);
            keysAt("here", next, next + 10 * root.minute);
            Expect.same("a key ten minutes after his keys came back asks the door with no "
                + "press, says so at the row while it is asked, and once the door took it "
                + "says him said back; a key after that asks nothing more, nor does one "
                + "of his keys' next coming back while the mark still stands",
                [asking, told(), same, nextAsked, key()], [[true, [], "saying you're back"],
                    [[], saidBack, "Said back, waiting for this machine's node to say so."],
                    false, false, false]);
            keysRefused();
        });
    }

    // A door that refuses his keys is asked once for each time they come
    // back, never at each key, and the row says nothing of a press he
    // didn't make.
    function keysRefused() {
        Options.backDoor = door(true, 20, "nothing was marked: nobody is there");
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const second = root.came + 40 * root.minute;
        const early = typed("here", second, 6, 4);
        keysAt("here", second, second + 11 * root.minute);
        const first = key();
        root.after("his keys' door to refuse", () => !piece.asking, () => {
            const again = key();
            // The door has answered for this coming back, so his keys
            // ask it no more and no minutes of theirs are waited for.
            console.info("marked-away: a clock read behind, a coming back the door refused");
            typed("here", second, 9, 1);
            const later = root.came + 90 * root.minute;
            // The next coming back is one the door hasn't answered for,
            // though it answered the one before: read as "none asked
            // for yet", the line was withheld from his keys' first ask
            // on, and every case passed (a council, 2026-12-14).
            setBack("the coming back after one the door refused", later);
            const soon = typed("here", later, 6, 4);
            keysAt("here", later, later + 10 * root.minute);
            Expect.same("a door that refused his keys leaves the row as it was, the press "
                + "still offered, and is asked no more by the keys of that coming back, "
                + "then once by those of the next",
                [early, first, again, soon, piece.press, told(), key()],
                [false, true, false, false, null, [[act], holds, pressing], true]);
            root.after("his keys' door to refuse again", () => !piece.asking,
                () => keysRefusedThenPressed(later));
        });
    }

    // Only a fault of his keys' own ask lets them ask again. A press
    // of his that ends by a fault, after the door refused his keys for
    // this coming back, leaves that refusal standing: with the fault
    // read whoever asked, his keys asked the refusing door again a
    // minute on, and every case passed (a council, 2026-12-14).
    function keysRefusedThenPressed(later) {
        press({ there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] }, () => {
            keysAt("here", later, later + 12 * root.minute);
            Expect.same("a press that ends by a fault, after the door refused his keys, "
                + "leaves them asking no more for that coming back",
                [piece.press.kind, key()], ["fault", false]);
            keysAtTheTick();
        });
    }

    // Keys in use with no second's rest tell the shell of no key come,
    // so the minute's tick reads them too, and counts them: a key came
    // in four minutes here, and the tick's is the fifth. With five said
    // before it, a tick that counted nothing passed (a council,
    // 2026-12-13).
    function keysAtTheTick() {
        Options.backDoor = door(true, 0, "marked here at 2026-12-13T22:59:00.000Z");
        const last = root.came + 210 * root.minute;
        typed("here", last, 5, 4);
        ticks(last + 10 * root.minute);
        const asking = piece.asking;
        root.after("the tick to say him back", () => piece.press !== null && !piece.asking, () => {
            Expect.same("keys in use through the minute's tick, ten minutes after they came "
                + "back, say him back with no key newly come, the tick's the fifth minute "
                + "with a key in it, and the door is told the time of the mark they were "
                + "read over", [asking, piece.press.kind, piece.press.line],
                [true, "back", "marked here at 2026-12-13T22:59:00.000Z, asked --marked "
                    + root.saidAway]);
            piece.stoodAt = Number.NaN;
            Still.inUse = false;
            keysAtTheEdge();
        });
    }

    // Keys in use at a tick are a key in the last second, so the tick
    // counts the minute a second ago stood in, and only for keys in use
    // by then. Counted for the tick's own minute, one touch in a minute's
    // last second was two of the five minutes, and so was one in a
    // minute's first second with the tick a little late (a council,
    // 2026-12-13). A tick at a locked screen, or with no key come,
    // counts nothing. Neither does one that finds the machine slept:
    // the tick may be the first thing heard on waking, with keys in use
    // left standing from before the lid closed, so the piece has the
    // shell weigh the gap first, which forgets them. Unweighed, the
    // tick counted a key nobody pressed (a council, 2026-12-14). The
    // tick that counts nothing comes with a keyed minute already kept:
    // counted at no time, it left one minute in place of two, which a
    // count of one couldn't tell from none counted.
    function keysAtTheEdge() {
        const ticked = at => {
            ticks(at);
            return piece.keysTally.keyed.length;
        };
        const edge = root.came + 220 * root.minute;
        keysAt("here", edge, edge + 2 * root.minute + 100);
        key();
        keysAt("here", edge, edge + 3 * root.minute + 59500);
        key();
        const late = ticked(edge + 4 * root.minute);
        const other = root.came + 240 * root.minute;
        keysAt("here", other, other + 5 * root.minute + 100);
        key();
        const early = ticked(other + 5 * root.minute + 500);
        const through = [ticked(other + 6 * root.minute), ticked(other + 7 * root.minute)];
        Still.locked = true;
        const locked = ticked(other + 8 * root.minute);
        Still.locked = false;
        Still.inUse = false;
        const unused = ticked(other + 9 * root.minute);
        keysAt("here", other, other + 10 * root.minute + 100);
        key();
        const awake = JSON.stringify(piece.keysTally);
        Still.asleep = true;
        ticked(other + 500 * root.minute);
        const slept = [JSON.stringify(piece.keysTally) === awake, Still.inUse];
        piece.stoodAt = Number.NaN;
        Expect.same("the minutes a key is counted in: the one before and one for a touch in "
            + "a minute's last second and the tick half a second on, one for a touch in a "
            + "minute's first "
            + "second and a tick after it, then one more at each tick that finds his keys "
            + "in use since the minute before, and none more at a tick at a locked screen "
            + "or with no key come; and whether a tick that finds the machine slept "
            + "leaves the count as it was, and his keys still said in use after it",
            [late, early, through, locked, unused, slept],
            [2, 1, [1, 2], 2, 2, [true, false]]);
        keysFaulted();
    }

    // A door that answered nothing of its own, a program that failed or
    // a door swapped under the ask, is asked again by the keys of the
    // same coming back, a minute on from the minute's start nearest
    // its end and no sooner. It spent the one ask,
    // so he typed all day under a mark only the journal explained (a
    // council, 2026-12-13). One that fails again is left twice as long:
    // asked each minute, a door broken for good was started at every
    // minute he typed (a council, 2026-12-14). And nothing is asked
    // while the node that
    // says the mark is unheard: the mark's time is then the last read.
    // The drawer then says the press alone takes the mark off, and the
    // journal is told once for the coming back that his keys were held
    // back: the drawer went on saying they take it off, and nothing
    // said why they hadn't (a council, 2026-12-14).
    function keysFaulted() {
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        marked(false, 0, answers);
        const fault = root.came + 400 * root.minute;
        // The clock is stood in from here to the file's end: read from
        // the build's own, a real minute turning over while a case
        // waited on a door was a tick weighed far past any time his
        // keys were left to, which asked the door and named no cause
        // (a council, 2026-12-14).
        ticks(fault, fault);
        marked(true, root.saidAway, null);
        typed("here", fault, 6, 4);
        keysAt("here", fault, fault + 10 * root.minute);
        const unheard = [key() || key(), told()];
        marked(true, root.saidAway, answers);
        const first = key();
        // The door ends fifty seconds after it was asked, ten short of
        // the next minute. The minute it is left runs from the
        // minute's start nearest its end: run from its end to the
        // millisecond, a tick's ask was asked again two ticks on, and
        // run from the start of the minute it ended in, a door that
        // failed this late was asked again ten seconds on, by the
        // next key (two councils, 2026-12-14).
        piece.keyedAt = () => fault + 10 * root.minute + 50000;
        root.after("his keys' door to fail", () => !piece.asking, () => {
            const same = key();
            keysAt("here", fault, fault + 11 * root.minute);
            const atStart = key();
            // A tick in that minute, its clock saying the eleventh, is
            // short of the twelfth too: every reading short of a time
            // left was a key's, so a tick weighed a minute on, or one
            // that asked whenever a retry stood, passed (a council,
            // 2026-12-14).
            ticks(fault + 11 * root.minute + 30);
            const ticked = piece.asking;
            // A key is weighed as it is handled, whatever minute the
            // clock says: a tick with no key in use stands the twelfth
            // and asks nothing, and a key handled in the eleventh
            // after it asks nothing either. No key came with the clock
            // ahead of it, so one weighed by the clock as a tick is
            // passed (the same council).
            Still.inUse = false;
            ticks(fault + 11 * root.minute + 40, fault + 12 * root.minute);
            keysAt("here", fault, fault + 11 * root.minute + 50);
            const ahead = [piece.asking, key()];
            keysAt("here", fault, fault + 12 * root.minute - 1);
            const short = [key(), piece.press, told()];
            keysAt("here", fault, fault + 12 * root.minute);
            const again = key();
            root.after("his keys' door to fail again", () => !piece.asking, () => {
                Options.backDoor = door(true, 20, "nothing was marked: nobody is there");
                keysAt("here", fault, fault + 13 * root.minute);
                const soon = key();
                keysAt("here", fault, fault + 14 * root.minute);
                const third = key();
                root.after("his keys' door to refuse after it failed", () => !piece.asking, () => {
                    keysAt("here", fault, fault + 16 * root.minute);
                    Expect.same("his keys ask nothing while the node is unheard, when the "
                        + "drawer says the press alone takes the mark off; a door "
                        + "whose program failed ten seconds short of a minute leaves "
                        + "the row as it was and is asked nothing at that minute's "
                        + "start, at a tick in it, at a key in it once the clock "
                        + "says the next, nor a millisecond short of the next, and "
                        + "is asked "
                        + "again then by the same coming back, then "
                        + "two minutes after it failed again, not one, and no more once "
                        + "it refused",
                        [unheard, first, same, atStart, ticked, ahead, short, again, soon,
                            third, key()],
                        [[false, [[act], holds, alone]], true, false, false, false,
                            [false, false], [false, null, [[act], holds, pressing]], true, false,
                            true, false]);
                    keysLeftWhole();
                });
            });
        });
    }

    // The time a failed ask leaves the same coming back runs in whole
    // minutes, from the minute's start nearest its end. Timed from the
    // ask to the
    // millisecond, the tick after a tick's ask asked again only where
    // it was handled no sooner in its minute than the last, and a door
    // slower to fail than it was left was asked again by the next key
    // (a council, 2026-12-14). The ticks here are handled thirty
    // milliseconds into a minute and then five short of the next,
    // the clock saying that next minute as Quickshell's does of a
    // timer that fires early: weighed as it was handled, that tick
    // was short of the minute it was left to and asked nothing (a
    // council, 2026-12-14). The second ask ends five minutes and forty
    // seconds after it was made, his keys in use throughout: past a
    // minute's half, where the nearest start is the next one's. Ended
    // five milliseconds into a minute, a second failure timed from
    // the start of the minute it ended in passed (a later council,
    // that day).
    function keysLeftWhole() {
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const whole = root.came + 420 * root.minute;
        typed("here", whole, 5, 5);
        const tick = (at, clock) => {
            ticks(at, clock);
            return piece.asking;
        };
        const first = tick(whole + 10 * root.minute + 30);
        root.after("the tick's door to fail", () => !piece.asking, () => {
            const next = tick(whole + 11 * root.minute - 5, whole + 11 * root.minute);
            typed("here", whole, 12, 4);
            piece.keyedAt = () => whole + 16 * root.minute + 40000;
            root.after("the next tick's door to fail, five minutes on", () => !piece.asking, () => {
                Options.backDoor = door(true, 20, "nothing was marked: nobody is there");
                keysAt("here", whole, whole + 16 * root.minute + 40010);
                const atOnce = key();
                keysAt("here", whole, whole + 17 * root.minute + 30000);
                const between = key();
                keysAt("here", whole, whole + 19 * root.minute - 1);
                const short = key();
                keysAt("here", whole, whole + 19 * root.minute);
                const due = key();
                root.after("his keys' door to refuse once it was left", () => !piece.asking, () => {
                    Expect.same("a tick's ask that failed is asked again at the next tick, "
                        + "handled five milliseconds before the minute its clock says; a "
                        + "door that "
                        + "failed forty seconds past his sixteenth minute back, the "
                        + "second in a row, is asked nothing more at the key after its "
                        + "end, a minute on, nor a millisecond short of two minutes "
                        + "from the seventeenth, the minute's start nearest its end, "
                        + "and is asked then",
                        [first, next, atOnce, between, short, due],
                        [true, true, false, false, false, true]);
                    Still.inUse = false;
                    keysPressedBetween();
                });
            });
        });
    }

    // A press the door answered is its word for that coming back, his
    // keys' too: a retry left standing by an ask of theirs that failed
    // outlived the press, and the door was asked again with no press
    // after its own answer to one, up to an hour on (a council,
    // 2026-12-14). A press that ended by a fault is no answer of the
    // door's, so the retry stands through one: ended by any press, a
    // door that failed under his press too was asked no more by his
    // keys, and every case passed. Neither is a press asked wrongly,
    // which isn't the ask his keys make, nor one that found no door:
    // the first ended the retry though the words beside it said a
    // fault leaves it, and no case laid either with a retry standing
    // (a council, 2026-12-14). A key a minute before the time they
    // were left to asks nothing and is heard, so the nothing asked
    // once that time comes is the press's doing and no gap's in the
    // minutes his keys were heard in.
    function keysPressedBetween() {
        const failing = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        const none = "say-back: this machine's pi has no door for a press yet: tell a session";
        const gone = { there: ["sh", "-c", "exit 0"],
            says: ["sh", "-c", `echo "${none}" >&2; exit 69`] };
        Options.backDoor = failing;
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const between = root.came + 440 * root.minute;
        typed("here", between, 6, 4);
        keysAt("here", between, between + 10 * root.minute);
        const first = key();
        const kept = [];
        const still = [];
        const pressed = (stood, then) => press(stood, () => {
            kept.push(`${piece.press.kind} | ${piece.keysAgain > 0}`);
            then();
        });
        const refused = () => press(door(true, 20, "nothing was marked: asked between"), () => {
            keysAt("here", between, between + 13 * root.minute);
            Expect.same("a press that ended by a fault, one asked wrongly and one that "
                + "found no door, after his keys' ask failed, each leave them asking "
                + "again when they were left to, and not a minute before the next "
                + "such time; a press the door refused ends their asking for that "
                + "coming back: the time they were left to comes and nothing is asked",
                [first, kept, still, piece.press.kind, key()],
                [true, ["fault | true", "fault | true", "refused | true"], [true, false],
                    "refused", false]);
            keysPressedFirst();
        });
        const found = () => !piece.asking && !piece.looking && piece.there;
        root.after("his keys' door to fail before a press", () => !piece.asking,
            () => pressed(failing, () => pressed(door(true, 2, "back takes nothing after it"),
                () => pressed(gone, () => root.after("the door found after a press found "
                    + "none, his keys left to ask again", found, () => {
                        Options.backDoor = failing;
                        keysAt("here", between, between + 11 * root.minute);
                        still.push(key());
                        root.after("his keys' door to fail after presses that did",
                            () => !piece.asking, () => {
                                keysAt("here", between, between + 12 * root.minute);
                                still.push(key());
                                refused();
                            });
                    })))));
    }

    // A press the door answered before his keys had asked for that
    // coming back is its word for them as well: it ended only a retry
    // already standing, so whether a refused press silenced his keys
    // turned on whether an ask of theirs had happened to fail first
    // (a council, 2026-12-14). The coming back after it is asked for
    // as any is.
    function keysPressedFirst() {
        const refusing = door(true, 20, "nothing was marked: asked before his keys");
        Options.backDoor = refusing;
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const before = root.came + 460 * root.minute;
        typed("here", before, 3, 2);
        press(refusing, () => {
            const refused = piece.press.kind;
            // The clock read behind while that press ran, further down:
            // the door's answer is its word for the coming back, so
            // his keys never wait on those minutes and nothing is
            // said. Weighed for an ask in flight only after whether
            // they may yet ask, the line was written while the press
            // ran (a council, 2026-12-14).
            const asked = typed("here", before, 5, 6);
            root.after("his keys' door, were it asked after a press it refused",
                () => !piece.asking, () => {
                    const other = root.came + 490 * root.minute;
                    const anew = typed("here", other, 6, 5);
                    root.after("the next coming back's door to refuse after a press",
                        () => !piece.asking, () => {
                            Expect.same("a press the door refused four minutes after he "
                                + "came back is its word for his keys too: ten minutes "
                                + "in, with a key in each of the last six, nothing is "
                                + "asked; and the coming back after it is asked for",
                                [refused, asked, anew], ["refused", false, true]);
                            keysPressedUnanswered();
                        });
                });
        });
        console.info("marked-away: a clock read behind, under a press the door then refused");
        typed("here", before, 3, 1);
    }

    // A press that was no answer of the door's, made before his keys
    // first asked for that coming back, leaves them to ask for it:
    // each such press was laid only after an ask of theirs, where
    // what it kept of the coming back changed nothing, so a press
    // that crashed five minutes in could have silenced his keys for
    // the day and every case passed (a council, 2026-12-14). And a
    // press the door answers is its word for the coming back that
    // stood as it was asked: read as the door ended, a door slow
    // enough to end under the next coming back spent that one's ask
    // (the same council). The door found again after the press that
    // found none is waited on, as keysPressedBetween waits.
    function keysPressedUnanswered() {
        const failing = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        const none = "say-back: this machine's pi has no door for a press yet: tell a session";
        const gone = { there: ["sh", "-c", "exit 0"],
            says: ["sh", "-c", `echo "${none}" >&2; exit 69`] };
        Options.backDoor = failing;
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const un = root.came + 501 * root.minute;
        const next = root.came + 513 * root.minute;
        typed("here", un, 3, 3);
        const kept = [];
        const pressed = (stood, then) => press(stood, () => {
            kept.push(`${piece.press.kind} | ${piece.keysAgain > 0}`);
            then();
        });
        const across = due => {
            press(door(true, 20, "nothing was marked: asked across two"), () => {
                const short = typed("here", next, 6, 4);
                keysAt("here", next, next + 10 * root.minute);
                const anew = key();
                root.after("the next coming back's door to refuse after a press made "
                    + "under the one before", () => !piece.asking, () => {
                        Expect.same("a press that failed, one asked wrongly and one "
                            + "that found no door, each before his keys asked for "
                            + "that coming back, leave no time to ask again at and "
                            + "leave his keys to ask at its tenth minute, not before; "
                            + "and a press the door refused that was made under one "
                            + "coming back and ended under the next leaves the next "
                            + "to be asked for at its tenth minute",
                            [kept, due, short, anew],
                            [["fault | false", "fault | false", "refused | false"],
                                [false, true], false, true]);
                        keysSetBackWhileLeft();
                    });
            });
            keysAt("here", next, next);
        };
        const found = () => !piece.asking && !piece.looking && piece.there;
        pressed(failing, () => pressed(door(true, 2, "back takes nothing after it"),
            () => pressed(gone, () => root.after("the door found after a press found "
                + "none, before his keys had asked", found, () => {
                    Options.backDoor = door(true, 20, "nothing was marked: asked after "
                        + "presses that were no answer");
                    const short = typed("here", un, 6, 4);
                    keysAt("here", un, un + 10 * root.minute);
                    const due = [short, key()];
                    root.after("his keys' door to refuse after presses that were no "
                        + "answer", () => !piece.asking, () => across(due));
                }))));
    }

    // A clock set back while a coming back is left to ask again leaves
    // it as long again from the new reading: the time it was left to
    // stayed under the old one, so the ask came later by as far as
    // the clock went back, with no ceiling (a council, 2026-12-14).
    // The journal is told the minutes are asked for anew, his keys
    // being left to ask again: no lay wrote that line for a coming
    // back already asked for, so one that read only whether any had
    // been asked for passed (a later council, that day). The door
    // fails twice first, so the time left anew is a second failure's
    // two minutes: after one, a count of asks read as none passed (a
    // hand fault, that day).
    function keysSetBackWhileLeft() {
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const left = root.came + 526 * root.minute;
        typed("here", left, 6, 4);
        keysAt("here", left, left + 10 * root.minute);
        const first = key();
        // The clock read behind while the door runs for his keys: no
        // minutes are waited for yet, so nothing is said until the door
        // fails and the same coming back is left to ask again. Judged
        // only as it happened, the drop went unsaid and his keys waited
        // (a council, 2026-12-14). Three minutes are heard before the
        // door fails, so the key in the eleventh finds four, tells the
        // drop as one from before and asks nothing, and the twelfth
        // asks: with five heard by then, the line was written in the
        // call that asked the door by them (a later council, that day).
        console.info("marked-away: a clock read behind, while his keys' ask was in flight");
        typed("here", left, 8, 3);
        const readBehind = second => {
            console.info("marked-away: a clock read behind, a coming back left to "
                + "ask again");
            keysAt("here", left, left + 5 * root.minute);
            const behind = [key(), (piece.keysAgain - left) / root.minute];
            Options.backDoor = door(true, 20, "nothing was marked: asked after a set back");
            const short = typed("here", left, 6, 4);
            keysAt("here", left, left + 10 * root.minute);
            const due = key();
            root.after("his keys' door to refuse once the clock read on", () => !piece.asking,
                () => {
                    Expect.same("a door that failed ten minutes in leaves his keys to "
                        + "the eleventh, where four minutes heard since a set back "
                        + "under the ask ask nothing; the twelfth asks, and its "
                        + "failure leaves them to the fourteenth; the clock then "
                        + "read at the fifth leaves them to the seventh, two minutes "
                        + "on as a second failure is left, and asks nothing, nor do "
                        + "the four minutes after it, short of ten since he came "
                        + "back, and the tenth asks, four before the time first left",
                        [first, second, behind, short, due],
                        [true, [false, true], [false, 7], false, true]);
                    keysTriedAnew();
                });
        };
        root.after("his keys' door to fail before the clock is set back", () => !piece.asking,
            () => {
                keysAt("here", left, left + 11 * root.minute);
                const waited = key();
                keysAt("here", left, left + 12 * root.minute);
                const second = [waited, key()];
                root.after("his keys' door to fail again before the clock is set back",
                    () => !piece.asking, () => readBehind(second));
            });
    }

    // Another coming back starts the count of asks that failed anew,
    // which only the order of these cases held: with the count kept, a
    // later case's wait ran out and named no cause (a council,
    // 2026-12-14). Two asks fail under one coming back and one under
    // the next, which is then left a minute and not four.
    function keysTriedAnew() {
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c", "kill -9 $$"] };
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const twice = root.came + 540 * root.minute;
        typed("here", twice, 6, 4);
        keysAt("here", twice, twice + 10 * root.minute);
        const first = key();
        root.after("his keys' door to fail a first time", () => !piece.asking, () => {
            keysAt("here", twice, twice + 11 * root.minute);
            const second = key();
            root.after("his keys' door to fail a second time", () => !piece.asking, () => {
                const anew = root.came + 580 * root.minute;
                typed("here", anew, 6, 4);
                keysAt("here", anew, anew + 10 * root.minute);
                const other = key();
                root.after("the next coming back's door to fail", () => !piece.asking, () => {
                    Options.backDoor = door(true, 20, "nothing was marked: nobody is there");
                    keysAt("here", anew, anew + 11 * root.minute);
                    const minuteOn = key();
                    root.after("the next coming back's door to refuse", () => !piece.asking, () => {
                        Expect.same("two asks that failed under one coming back leave the "
                            + "next one's first failure a minute, as a first is left, "
                            + "and not the four a third in a row is",
                            [first, second, other, minuteOn], [true, true, true, true]);
                        keysNobody();
                    });
                });
            });
        });
    }

    // A door that finds nobody at the keys, or a mark said since the
    // one his keys were read over, has answered for that coming back:
    // each leaves the row as it was and is asked no more by it, the
    // press still his to make. Read as exits the launcher didn't know,
    // both were faults, asked again each minute, which the door's
    // keeper says never to do for nobody at the keys (XL4N3E,
    // 2026-12-14).
    function keysNobody() {
        Options.backDoor = door(true, 23, "nothing was marked: nobody is at the keys");
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const nobody = root.came + 450 * root.minute;
        typed("here", nobody, 6, 4);
        keysAt("here", nobody, nobody + 10 * root.minute);
        const first = key();
        root.after("his keys' door to find nobody at them", () => !piece.asking, () => {
            const row = [key(), piece.press, told()];
            keysAt("here", nobody, nobody + 11 * root.minute);
            const again = key();
            // The node unheard once the door has answered this coming
            // back: his keys would ask nothing heard either, so none is
            // held back, and the journal, read whole beside this
            // (marked-away-said.sh), is told of none.
            marked(true, root.saidAway, null);
            const answered = key();
            marked(true, root.saidAway, answers);
            Options.backDoor = door(true, 22, "nothing was marked: a mark said since stands");
            marked(false, 0, answers);
            marked(true, root.saidAway, answers);
            const since = root.came + 470 * root.minute;
            typed("here", since, 6, 4);
            keysAt("here", since, since + 10 * root.minute);
            const newer = key();
            root.after("his keys' door to find a mark said since", () => !piece.asking, () => {
                const stood = [piece.press, told()];
                keysAt("here", since, since + 11 * root.minute);
                Expect.same("a door that found nobody at the keys, and one that found a "
                    + "mark said since, each leave the row as it was with the press "
                    + "offered, and are asked no more by the same coming back, the "
                    + "first with its node then unheard no more than heard",
                    [first, row, again, answered, newer, stood, key()],
                    [true, [false, null, [[act], holds, pressing]], false, false, true,
                        [null, [[act], holds, pressing]], false]);
                keysAskedWrongly();
            });
        });
    }

    // A door that says under its name that it was asked wrongly has
    // answered too: the same ask a minute on is as wrong. Read as a
    // program that failed, his keys asked it again at one minute, two,
    // four and on to an hour for as long as he typed (a council,
    // 2026-12-14). The journal still says it as a fault of ours.
    function keysAskedWrongly() {
        Options.backDoor = door(true, 2, "that time is none this door knows");
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const wrongly = root.came + 530 * root.minute;
        typed("here", wrongly, 6, 4);
        keysAt("here", wrongly, wrongly + 10 * root.minute);
        const first = key();
        root.after("his keys' door to say it was asked wrongly", () => !piece.asking, () => {
            const row = [piece.press, told()];
            keysAt("here", wrongly, wrongly + 11 * root.minute);
            const again = key();
            keysAt("here", wrongly, wrongly + 13 * root.minute);
            Expect.same("a door that says his keys asked it wrongly leaves the row as it "
                + "was, the press offered, and is asked no more by the same coming back",
                [first, row, again, key()],
                [true, [null, [[act], holds, pressing]], false, false]);
            keysAskedBare();
        });
    }

    // A door from before it took a mark's time is asked bare, as a
    // press asks, which say-back says under its name (../say-back.sh).
    // The journal says so beside what the door answered: its line for
    // a mark taken off unweighed read as one a weighed ask left (a
    // council, 2026-12-14). The row says nothing of it.
    function keysAskedBare() {
        const bare = "say-back: this door takes no mark's time, so it is asked as a press asks";
        Options.backDoor = { there: ["sh", "-c", "exit 0"], says: ["sh", "-c",
            `echo "${bare}" >&2; echo "pi-here: marked here at 2026-12-14T04:29:00.000Z"`] };
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const older = root.came + 560 * root.minute;
        typed("here", older, 6, 4);
        keysAt("here", older, older + 10 * root.minute);
        const first = key();
        root.after("his keys to say him back by a door asked bare",
            () => piece.press !== null && !piece.asking, () => {
                Expect.same("a door asked bare that took the mark off says him said back "
                    + "at the row as any does, the journal alone saying how it was asked",
                    [first, piece.press.kind, piece.press.line],
                    [true, "back", "marked here at 2026-12-14T04:29:00.000Z"]);
                keysDoorGone();
            });
    }

    // A door swapped under his keys' ask is looked for at once, as
    // under a press, and asked again a minute on once found.
    function keysDoorGone() {
        const none = "say-back: this machine's pi has no door for a press yet: tell a session";
        Options.backDoor = { there: ["sh", "-c", "exit 0"],
            says: ["sh", "-c", `echo "${none}" >&2; exit 69`] };
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const gone = root.came + 500 * root.minute;
        typed("here", gone, 6, 4);
        keysAt("here", gone, gone + 10 * root.minute);
        const looks = piece.looked;
        const first = key();
        root.after("the look asked at once as his keys found no door",
            () => !piece.asking && piece.looked > looks, () => {
                const found = [piece.there, piece.press, told(), key()];
                Options.backDoor = door(true, 0, "marked here at 2026-12-14T03:50:00.000Z");
                keysAt("here", gone, gone + 11 * root.minute);
                const again = key();
                root.after("his keys to say him back once the door is found",
                    () => piece.press !== null && !piece.asking, () => {
                        Expect.same("a door gone only for the moment his keys asked is "
                            + "found by the look asked at once, the row left as it was, "
                            + "and is asked again by the same coming back a minute on",
                            [first, found, again, piece.press.kind],
                            [true, [true, null, [[act], holds, pressing], false], true, "back"]);
                        keysUnderAPress();
                    });
            });
    }

    // A key while a press is being asked asks nothing of its own: asked
    // over it, the press that ended was written as his keys', and one the
    // door refused was kept off the row as a refusal of theirs is.
    function keysUnderAPress() {
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const under = root.came + 250 * root.minute;
        typed("here", under, 6, 4);
        let during = [];
        press(door(true, 20, "nothing was marked: asked by a press"), () => {
            Expect.same("a key ten minutes after his keys came back, come while a press "
                + "is being asked, leaves the press his own and what it became at the row",
                [during, piece.press.kind], [[true, false], "refused"]);
            marked(false, 0, answers);
            marked(true, 0, answers);
            keepsNone();
        });
        keysAt("here", under, under + 10 * root.minute);
        key();
        during = [piece.asking, piece.byKeys];
    }

    function keepsNone() {
        const cloud = "this is a cloud machine: press it there";
        press(door(true, 21, cloud), () => {
            Expect.same("a machine that keeps no mark says so in the door's words and is "
                + "offered no press again, through the next mark too",
                [told(), marked(false, 0, answers)[0], marked(true, 0, answers)[0], told()],
                [[[], still, "This is a cloud machine: press it there. Still on: the press "
                    + "didn't take it off."], false, true,
                    [[], "no bell rings and no message knocks, but for your safe word",
                        `${usual} ${holding}`]]);
            marked(true, root.saidAway, answers);
            const last = root.came + 300 * root.minute;
            typed("here", last, 6, 4);
            keysAt("here", last, last + 10 * root.minute);
            Expect.same("a machine that keeps no mark is asked nothing by his keys either",
                key(), false);
            keysNever();
        });
    }

    // A machine that says so to his keys is asked no more by them, nor
    // offered a press, as one that said so to a press. This holds what
    // the piece already did, so that the answer isn't one day kept for
    // a press alone: it was red before no change, though the comment
    // here once said a council's fault was mended by it (a council,
    // 2026-12-14). The piece is told it may ask again, as a shell
    // newly started may.
    function keysNever() {
        piece.never = false;
        marked(false, 0, answers);
        marked(true, root.saidAway, answers);
        const cloud = root.came + 600 * root.minute;
        typed("here", cloud, 6, 4);
        keysAt("here", cloud, cloud + 10 * root.minute);
        const first = [offers(), key()];
        root.after("his keys' door to say the machine keeps no mark", () => !piece.asking, () => {
            const next = root.came + 700 * root.minute;
            typed("here", next, 6, 4);
            keysAt("here", next, next + 10 * root.minute);
            Expect.same("a machine that tells his keys it keeps no mark is offered no press "
                + "after it and is asked nothing by the keys of his next coming back",
                [first, piece.never, offers(), piece.press, key()],
                [[[act], true], true, [], null, false]);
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
