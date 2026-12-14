// Keys pressed on a modal Prompt.qml through its own handlers, as Qt hands
// them to the launcher's line, each held to saying it acted (keyActed,
// KeyActs.acts) exactly where it did something: changed the mode, said a
// signal the launcher acts on, or went where the line was told it could.
// So the line's word for a key can't drift from what its handler does
// with it, which tests/query-keys.qml can't see, holding KeyActs to the
// table alone. Tab asks where it goes (intoHere) and no other key does,
// the find's Tab going on to the next row is a move, Ctrl+Y acts only
// where it leaves a place (fillLeaves),
// gv takes back what there is and acts only then, an ask takes the
// operator pressed again before the operator does and is asked and
// answered at the one time the key came, and a register's keys
// and a letter typed act on nothing, while a modifier alone is no key at
// all: uncounted, passed on to nothing, answering no ask and rewriting
// nothing said of the key before it. A secret, which has
// no modes, names Escape or Ctrl+C giving it up and says its Return, the
// keys the launcher times there. It runs in Qt's test runner, which fails
// naming each case that doesn't hold.
import QtQuick
import QtTest
import "Confirm.js" as Confirm

Item {
    id: root

    width: 640
    height: 48

    // How often the line asked whether Tab goes in, in which mode, and
    // what it was told: the launcher reads the mode to know which row.
    property int intoAsked: 0
    property string intoMode: ""
    property bool intoGoes: false
    // How often it asked whether Ctrl+Y leaves a place, and what it was told.
    property int fillAsked: 0
    property bool leaving: false
    // How many presses the line left for what holds it, as it leaves a key
    // that isn't its own.
    property int passedOn: 0

    Keys.onPressed: root.passedOn += 1

    Prompt {
        id: line

        anchors.fill: parent
        modal: true
        intoHere: mode => {
            root.intoAsked += 1;
            root.intoMode = mode;
            return root.intoGoes;
        }
        fillLeaves: () => {
            root.fillAsked += 1;
            return root.leaving;
        }
    }

    SignalSpy {
        id: answered

        target: line
        signalName: "answered"
    }
    SignalSpy {
        id: commanded

        target: line
        signalName: "commanded"
    }
    SignalSpy {
        id: dismissed

        target: line
        signalName: "dismissed"
    }
    SignalSpy {
        id: operated

        target: line
        signalName: "operated"
    }
    SignalSpy {
        id: registered

        target: line
        signalName: "registered"
    }
    SignalSpy {
        id: stepped

        target: line
        signalName: "stepped"
    }

    TestCase {
        name: "PromptKeys"
        when: windowShown

        function init() {
            line.confirming = false;
            line.answerTaken = () => true;
            line.keyNow = () => Date.now();
            // A link's quiet left by a case that failed inside it would
            // drop the next case's keys.
            line.unlinked();
            line.drawerHere = false;
            line.dismisses = false;
            line.reselectable = false;
            line.registers = false;
            line.words = false;
            line.visualOperated = null;
            line.wait = 300;
            line.text = "";
            root.intoAsked = 0;
            root.intoMode = "";
            root.intoGoes = false;
            root.fillAsked = 0;
            root.leaving = false;
            line.take();
            answered.clear();
            commanded.clear();
            dismissed.clear();
            operated.clear();
            registered.clear();
            stepped.clear();
        }

        // The find's Escape, which leaves it for normal.
        function toNormal() {
            keyClick(Qt.Key_Escape);
            compare(line.mode, "normal", "Escape leaves the find for normal");
        }

        function test_aLetterTypedActsOnNothing() {
            keyClick("a");
            compare(line.text, "a");
            verify(!line.keyActed, "a letter typed on the find");
        }

        // Taking the keys stays in a mode only where the line stands in it.
        function test_takingStaysOnlyInTheModeItStandsIn() {
            toNormal();
            line.take("normal");
            compare(line.mode, "normal", "taken as normal while in normal");
            line.take("visual");
            compare(line.mode, "find", "taken as a mode it didn't stand in");
        }

        function test_backspaceActsOnlyOnAnEmptyFind() {
            keyClick("a");
            keyClick(Qt.Key_Backspace);
            compare(line.text, "");
            compare(line.mode, "find");
            verify(!line.keyActed, "Backspace deleting a letter");
            keyClick(Qt.Key_Backspace);
            compare(line.mode, "normal");
            verify(line.keyActed, "Backspace leaving an empty find for normal");
        }

        // Each of KeyActs.js's typing names, by the key the find reads as
        // it, moving or editing what's typed and acting on nothing.
        function test_theFindsEditsAndCaretMovesActOnNothing() {
            keyClick("a");
            keyClick("b");
            keyClick(Qt.Key_Space);
            keyClick("c");
            keyClick(Qt.Key_Left);
            compare(line.caret, 3, "Left moves back");
            verify(!line.keyActed, "Left");
            keyClick(Qt.Key_Right);
            compare(line.caret, 4, "Right moves on");
            verify(!line.keyActed, "Right");
            keyClick(Qt.Key_Home);
            compare(line.caret, 0, "Home moves to the start");
            verify(!line.keyActed, "Home");
            keyClick(Qt.Key_End);
            compare(line.caret, 4, "End moves to the end");
            verify(!line.keyActed, "End");
            keyClick(Qt.Key_Y, Qt.ControlModifier);
            verify(!line.keyActed, "Ctrl+Y");
            keyClick(Qt.Key_W, Qt.ControlModifier);
            compare(line.text, "ab ", "Ctrl+W takes the word");
            verify(!line.keyActed, "Ctrl+W");
            keyClick(Qt.Key_U, Qt.ControlModifier);
            compare(line.text, "", "Ctrl+U takes the line");
            verify(!line.keyActed, "Ctrl+U");
            compare(line.mode, "find", "the find stays a find");
        }

        function test_ctrlYActsOnlyLeavingAPlace() {
            keyClick("a");
            keyClick(Qt.Key_Y, Qt.ControlModifier);
            compare(root.fillAsked, 1, "Ctrl+Y asks whether it leaves a place");
            verify(!line.keyActed, "Ctrl+Y finishing what's typed");
            root.leaving = true;
            keyClick(Qt.Key_Y, Qt.ControlModifier);
            verify(line.keyActed, "Ctrl+Y putting a command's start out at the top");
        }

        function test_theFindsTabOnToTheNextRowIsAMove() {
            keyClick(Qt.Key_Tab);
            verify(line.keyActed, "Tab on the find");
            verify(line.keyMoved, "Tab going on to the next row, said as a move");
            compare(root.intoMode, "find", "the find's Tab asks of the find");
            root.intoGoes = true;
            keyClick(Qt.Key_Tab);
            verify(line.keyActed, "Tab into a row");
            verify(!line.keyMoved, "Tab into a row, more than a move");
        }

        // Each of KeyActs.js's editing names, by its key on a prompt's words
        // in normal, changing what's typed or its caret and acting on nothing.
        function test_normalsEditsOnWordsActOnNothing() {
            line.words = true;
            keyClick("a");
            keyClick("b");
            keyClick(Qt.Key_Space);
            keyClick("c");
            keyClick("d");
            toNormal();
            const keys = [["0", 0], ["$", 4], ["b", 3], ["h", 2], ["l", 3], ["0", 0],
                ["w", 3], ["0", 0], ["e", 1]];
            for (const [key, caret] of keys) {
                keyClick(key);
                compare(line.caret, caret, key + " moves the caret");
                verify(!line.keyActed, key);
            }
            keyClick("x");
            compare(line.text, "a cd", "x takes the letter");
            verify(!line.keyActed, "x");
            keyClick("u");
            compare(line.text, "ab cd", "u takes it back");
            verify(!line.keyActed, "u");
            keyClick("0");
            keyClick("d");
            keyClick("w");
            compare(line.text, "cd", "dw takes the word");
            verify(!line.keyActed, "dw");
            compare(line.mode, "normal", "normal stays normal");
        }

        function test_escapeActsLeavingTheFindAndNotAtRest() {
            toNormal();
            verify(line.keyActed, "Escape leaving the find");
            keyClick(Qt.Key_Escape);
            compare(line.mode, "normal");
            verify(!line.keyActed, "Escape at rest in normal");
        }

        function test_aMoveActs() {
            toNormal();
            keyClick("j");
            compare(stepped.count, 1);
            compare(stepped.signalArguments[0][0], "next");
            verify(line.keyActed, "j moving down the rows");
            verify(line.keyMoved, "j said as a move");
        }

        function test_hOnlySaysTheWayOut() {
            toNormal();
            keyClick("h");
            verify(!line.keyActed, "h saying the way out");
        }

        function test_onlyTabAsksWhereItGoes() {
            toNormal();
            keyClick("j");
            keyClick("k");
            keyClick("h");
            compare(root.intoAsked, 0, "no key but Tab asks where Tab goes");
            compare(root.fillAsked, 0, "nor where Ctrl+Y goes");
            keyClick(Qt.Key_Tab);
            compare(root.intoAsked, 1, "Tab asks, once");
            compare(root.intoMode, "normal", "and of the mode it's pressed in");
            verify(!line.keyActed, "Tab with nothing to go into");
            root.intoGoes = true;
            keyClick(Qt.Key_Tab);
            verify(line.keyActed, "Tab into a row with parts");
        }

        function test_theDrawerActsOnlyWhenOut() {
            toNormal();
            keyClick(Qt.Key_W, Qt.ControlModifier);
            verify(!line.keyActed, "Ctrl+W begun");
            keyClick("l");
            compare(line.mode, "normal");
            verify(!line.keyActed, "Ctrl+W l with no drawer out");
            line.drawerHere = true;
            keyClick(Qt.Key_W, Qt.ControlModifier);
            keyClick("l");
            compare(line.mode, "page");
            verify(line.keyActed, "Ctrl+W l into the drawer");
        }

        function test_gvOnTheRowsActsOnlyWithASelection() {
            toNormal();
            keyClick("g");
            verify(!line.keyActed, "g begun");
            keyClick("v");
            compare(line.mode, "normal");
            verify(!line.keyActed, "gv with no selection to take back");
            line.reselectable = true;
            keyClick("g");
            keyClick("v");
            compare(line.mode, "visual");
            verify(line.keyActed, "gv taking a selection back");
        }

        function test_gvInTheDrawerActsOnlyWithAChoice() {
            line.drawerHere = true;
            toNormal();
            keyClick(Qt.Key_W, Qt.ControlModifier);
            keyClick("l");
            keyClick("g");
            keyClick("v");
            compare(line.mode, "page");
            verify(!line.keyActed, "the drawer's gv with nothing chosen before");
            keyClick("v");
            compare(line.mode, "pageVisual");
            keyClick(Qt.Key_Escape);
            compare(line.mode, "page");
            keyClick("g");
            keyClick("v");
            compare(line.mode, "pageVisual");
            verify(line.keyActed, "the drawer's gv taking its choice back");
        }

        // What's said of the last key, its name and whether it moved and
        // acted, is read a turn after it (secret-asks' keyed), so a modifier
        // pressed alone in that turn rewrites none of it: rewritten, a move
        // pressed just before a Shift read as no move.
        function test_aModifierAloneLeavesWhatWasSaidOfTheKeyBefore() {
            toNormal();
            keyClick("j");
            // As the launcher says of a key that moved through the rows.
            line.keyMoved = true;
            const said = JSON.stringify([line.keyTaken, line.keyMoved, line.keyActed]);
            compare(said, JSON.stringify(["j", true, true]), "j, a move that acted");
            keyPress(Qt.Key_Shift);
            keyRelease(Qt.Key_Shift);
            keyPress(Qt.Key_Control);
            keyRelease(Qt.Key_Control);
            compare(JSON.stringify([line.keyTaken, line.keyMoved, line.keyActed]), said,
                "what was said of j, after Shift and Ctrl alone");
        }

        // Under an ask taking every key, a modifier alone answers nothing,
        // is no key taken and goes no further than the line.
        function test_aModifierAloneAnswersNoAsk() {
            toNormal();
            line.confirming = true;
            const before = root.passedOn;
            const taken = line.keysTaken;
            keyPress(Qt.Key_Shift);
            keyRelease(Qt.Key_Shift);
            compare(answered.count, 0, "Shift alone answers no ask");
            compare(line.keysTaken, taken, "Shift alone under an ask is no key taken");
            compare(root.passedOn, before, "Shift alone under an ask is passed on to nothing");
        }

        // Counted as a key, or left to the field beneath the line, Ctrl's
        // press drew a frame of the launcher's, and the key of its chord
        // waited that frame out.
        function test_aModifierAloneIsNoKeyTakenAndGoesNoFurtherThanTheLine() {
            const before = root.passedOn;
            const taken = line.keysTaken;
            keyPress(Qt.Key_Control);
            keyRelease(Qt.Key_Control);
            toNormal();
            keyPress(Qt.Key_Control);
            keyRelease(Qt.Key_Control);
            keyPress(Qt.Key_Shift);
            keyRelease(Qt.Key_Shift);
            compare(root.passedOn, before, "a modifier alone, on the find and in normal");
            // toNormal's own key is the one counted between.
            compare(line.keysTaken, taken + 1, "a modifier alone is no key taken");
            // A key that's none of the line's is left for what holds it, so
            // the count above could have moved.
            keyClick(Qt.Key_F5);
            verify(root.passedOn > before, "a key the line leaves is passed on");
        }

        // Where keys are only let go of, as over a viewer once its command
        // line has said what went wrong: a key says so once and is no key
        // taken, so what the launcher holds to the count, as what a
        // command said, stands as it did, and nothing said of the key
        // before it is rewritten.
        function test_whereKeysAreOnlyLetGoOfAKeyLetsGoAndIsNoKeyTaken() {
            toNormal();
            keyClick("j");
            compare(dismissed.count, 0, "a key where keys act lets nothing go");
            line.dismisses = true;
            const taken = line.keysTaken;
            // The j above, pressed where keys act, is the one step counted.
            const steps = stepped.count;
            const said = JSON.stringify([line.keyTaken, line.keyActed, line.mode]);
            const keys = ["k", Qt.Key_Return, Qt.Key_Escape, Qt.Key_Tab];
            for (let at = 0; at < keys.length; at += 1) {
                keyClick(keys[at]);
                compare(dismissed.count, at + 1, `key ${at} let go once`);
            }
            compare(line.keysTaken, taken, "a key that lets go is no key taken");
            compare(JSON.stringify([line.keyTaken, line.keyActed, line.mode]), said,
                "what was said of the key before, after four that let go");
            compare(stepped.count, steps, "a key that lets go steps nowhere");
        }

        // Shift comes before the colon on a keyboard: letting go at it,
        // the command line could never be asked for again.
        function test_whereKeysAreOnlyLetGoOfAModifierAloneLetsNothingGo() {
            toNormal();
            line.dismisses = true;
            keyPress(Qt.Key_Shift);
            keyRelease(Qt.Key_Shift);
            keyPress(Qt.Key_Control);
            keyRelease(Qt.Key_Control);
            compare(dismissed.count, 0, "Shift and Ctrl alone let nothing go");
        }

        function test_whereKeysAreOnlyLetGoOfAColonStillOpensTheCommandLine() {
            toNormal();
            line.dismisses = true;
            keyPress(Qt.Key_Shift);
            keyClick(":");
            keyRelease(Qt.Key_Shift);
            compare(commanded.count, 1, "a colon goes on to the command line");
            compare(dismissed.count, 0, "and lets nothing go");
        }

        function test_aColonOpeningTheCommandLineActs() {
            toNormal();
            keyClick(":");
            compare(commanded.count, 1);
            verify(line.keyActed, "a colon opening the command line");
        }

        function test_aRegistersKeysActOnNothing() {
            line.registers = true;
            line.words = true;
            compare(line.mode, "insert");
            keyClick(Qt.Key_R, Qt.ControlModifier);
            verify(!line.keyActed, "Ctrl+R waiting for a register");
            keyClick("a");
            compare(registered.count, 1);
            compare(registered.signalArguments[0][0], "a");
            compare(line.text, "", "the register's letter typed nothing");
            verify(!line.keyActed, "the register's letter");
            // Return, which acts in insert, is held idle only by the
            // register's guard once Ctrl+R waits for a name.
            keyClick(Qt.Key_R, Qt.ControlModifier);
            keyClick(Qt.Key_Return);
            compare(registered.count, 2, "Return names a register after Ctrl+R");
            verify(!line.keyActed, "Return naming a register");
        }

        // Under an ask taking every key, so only the register's own guard
        // holds its keys idle: in insert both read idle anyway.
        function test_aRegistersKeysActOnNothingUnderAnAsk() {
            line.registers = true;
            line.words = true;
            line.confirming = true;
            keyClick(Qt.Key_R, Qt.ControlModifier);
            verify(!line.keyActed, "Ctrl+R waiting for a register, though the ask takes it");
            keyClick("a");
            compare(registered.count, 1);
            // Control, pressed alone before R, is the ask's to hear as a key
            // with no name (init's ask takes even that; the launcher's says
            // it's early), so only named keys are held to the register.
            const heard = [];
            for (let i = 0; i < answered.count; ++i)
                heard.push(answered.signalArguments[i][0]);
            compare(heard.filter(key => key !== ""), [],
                "the register takes its keys before the ask");
            verify(!line.keyActed, "the register's letter, though the ask takes it");
        }

        // Each operator-again case waits as long as it takes for the second
        // d. Here that keeps a slow runner from failing it, as a late d
        // begins an operator j would end; in the ask's case below it keeps
        // a slow runner from passing it whichever of the two heard d first.
        function test_theOperatorAgainIsSwallowed() {
            line.wait = 60000;
            toNormal();
            keyClick("V");
            compare(line.mode, "visual");
            keyClick("d");
            compare(operated.count, 1);
            compare(line.mode, "normal");
            verify(line.keyActed, "visual's d taking the selection");
            keyClick("d");
            compare(operated.count, 1, "d again is taken with visual's");
            compare(stepped.count, 0);
            verify(!line.keyActed, "d again, swallowed");
            // Unswallowed, d again would begin an operator, idle too, which j
            // would then end as dj.
            keyClick("j");
            compare(operated.count, 1, "j after it only moves");
            compare(stepped.count, 1);
            compare(stepped.signalArguments[0][0], "next");
        }

        // The prompt's timing, given the launcher's rule (Confirm.takes of
        // Confirm.said, as Launcher.qml's answerTaken reads through askSaid),
        // not the launcher's own binding: any named key past its guard answers, x as no, and a
        // key inside the guard is early and taken as nothing.
        function test_anAskActsWhereItTakesTheKey() {
            toNormal();
            line.confirming = true;
            const ask = { at: Date.now() };
            let guard = 0;
            line.answerTaken = (key, at) => Confirm.takes(Confirm.said(ask, key, at, guard));
            keyClick("x");
            compare(answered.count, 1);
            verify(line.keyActed, "x past the guard, answering no");
            guard = 60000;
            keyClick(Qt.Key_Return);
            compare(answered.count, 2);
            verify(!line.keyActed, "Return inside the guard, early");
            guard = 0;
            keyClick(Qt.Key_Return);
            compare(answered.count, 3);
            compare(answered.signalArguments[2][0], "Return");
            verify(line.keyActed, "Return answering the ask");
        }

        // Whether the ask takes a key and its answer are read at one time,
        // so a key on the ask's ready edge can't be timed idle and answer.
        function test_anAskIsAskedAndAnsweredAtOneTime() {
            toNormal();
            line.confirming = true;
            const asked = [];
            // The ask takes a few milliseconds, so a clock read again after
            // it, rather than the key's own time, would answer later.
            line.answerTaken = (key, at) => {
                asked.push(at);
                // Its turns are capped too, so a clock stepped back fails
                // the case by name rather than spinning to the check's end.
                const until = Date.now() + 3;
                for (let turn = 0; turn < 1e7 && Date.now() < until; turn += 1) {}
                return true;
            };
            const before = Date.now();
            keyClick(Qt.Key_Return);
            const after = Date.now();
            compare(asked.length, 1, "the ask asked once");
            compare(answered.count, 1);
            verify(asked[0] >= before && asked[0] <= after, "asked with when the key came");
            compare(answered.signalArguments[0][1], asked[0], "answered at that time");
        }

        // The ask and visual's operator are timed on the clock the prompt is
        // given, as the launcher gives KeyTimes' and puts its ask on it, never
        // the wall clock: a clock read nowhere else gives each key its time.
        function test_aKeyIsTimedOnTheClockThePromptIsGiven() {
            line.keyNow = () => 5000;
            toNormal();
            keyClick("V");
            keyClick("d");
            compare(line.visualOperated?.at, 5000, "visual's operator timed on it");
            line.confirming = true;
            const asked = [];
            line.answerTaken = (key, at) => {
                asked.push(at);
                return true;
            };
            line.keyNow = () => 5400;
            keyClick(Qt.Key_Return);
            compare(asked.join(" "), "5400", "the ask asked with the key's time on it");
            compare(answered.count, 1);
            compare(answered.signalArguments[0][1], 5400, "and answered at that time");
        }

        // A link's quiet is timed on that clock too, so a wall clock
        // stepped back inside it can't drop every key for as long as the
        // step: a key in its 700 ms is dropped, and one after is taken. The
        // clock moves on as it's read, the quiet reading the one it was set
        // on (the case after).
        function test_aLinksQuietIsTimedOnTheClockThePromptIsGiven() {
            let now = 5000;
            line.keyNow = () => now;
            line.linked(false);
            now = 5100;
            keyClick(Qt.Key_Left);
            compare(line.quietDropped, 1, "a key inside the quiet, dropped");
            now = 5800;
            keyClick(Qt.Key_Left);
            compare(line.quietDropped, 1, "and one after it, taken");
            line.unlinked();
        }

        // The quiet stays on the clock it was set on, whatever keyNow is
        // given while it stands: set on the wall's (about 1.8e12 ms) and read
        // on KeyTimes' (about 1e8), it would drop every key, Escape among
        // them, for decades, and set on KeyTimes' and read on the wall's, it
        // would drop none.
        function test_aLinksQuietEndsThroughASwapOfClock() {
            let since = 0;
            line.keyNow = () => 1.8e12 + since;
            line.linked(false);
            line.keyNow = () => 1e8 + since;
            since = 800;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 0, "Escape past the quiet, taken");
            verify(line.keyActed, "and it acts, leaving the find");
            compare(line.mode, "normal");
        }

        // And the other way round, a key inside it is still dropped.
        function test_aLinksQuietHoldsThroughASwapOfClock() {
            let since = 0;
            line.keyNow = () => 1e8 + since;
            line.linked(false);
            line.keyNow = () => 1.8e12 + since;
            since = 100;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 1, "Escape inside the quiet, dropped");
            compare(line.mode, "find", "so it leaves nothing");
            since = 800;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 1, "and one after it, taken");
            compare(line.mode, "normal");
        }

        // The quiet is ISXEG8's 700 ms from the link, to the millisecond:
        // a key one short of it is dropped, and one on it is taken, so
        // neither a quiet a millisecond shorter nor one that also holds
        // its last millisecond passes.
        function test_aLinksQuietEndsOnItsEdge() {
            let now = 5000;
            line.keyNow = () => now;
            line.linked(false);
            now = 5699;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 1, "Escape a millisecond short of 700 ms, dropped");
            compare(line.mode, "find", "so it leaves nothing");
            now = 5700;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 1, "Escape on 700 ms, taken");
            compare(line.mode, "normal");
        }

        // Once the quiet is over, its clock is read no more, so a clock
        // going back after it can't bring the quiet back: a wall clock
        // stepped back an hour past the quiet's end would otherwise drop
        // every key, Escape among them, for that hour.
        function test_aLinksQuietStaysOverThoughItsClockGoesBack() {
            let now = 5000;
            line.keyNow = () => now;
            line.linked(false);
            now = 5800;
            keyClick(Qt.Key_Left);
            compare(line.quietDropped, 0, "a key past the quiet, taken");
            now = 5100;
            keyClick(Qt.Key_Escape);
            compare(line.quietDropped, 0, "Escape once the clock went back, taken");
            compare(line.mode, "normal");
        }

        // A line put away (unlinked) lets go of the clock its quiet was
        // set on, so no key after reads it: the clock given since is the
        // only one a key is timed on, and a stale one can't drop a key.
        function test_unlinkingLetsGoOfTheQuietsClock() {
            let stale = 0;
            line.keyNow = () => {
                stale += 1;
                return 5000;
            };
            line.linked(false);
            line.unlinked();
            line.keyNow = () => 5100;
            stale = 0;
            keyClick(Qt.Key_Escape);
            compare(stale, 0, "the unlinked quiet's clock, read for a key");
            compare(line.quietDropped, 0, "Escape, taken");
            compare(line.mode, "normal");
        }

        // The operator again is timed on that clock too, both its own time
        // and the one it's taken against. d 100 ms after visual's, on that
        // clock, is still taken with it, where the wall's would read it as
        // long after. d 400 ms after, past the wait on that clock though
        // the wall's barely moved, begins an operator, which j then ends
        // as dj, so neither read can go back to the wall unseen.
        function test_theOperatorAgainIsTimedOnTheClockThePromptIsGiven() {
            line.keyNow = () => 5000;
            toNormal();
            keyClick("V");
            keyClick("d");
            compare(operated.count, 1);
            line.keyNow = () => 5100;
            keyClick("d");
            verify(!line.keyActed, "d again, swallowed on the given clock");
            keyClick("j");
            compare(operated.count, 1, "j after it only moves");
            compare(stepped.count, 1);
            line.keyNow = () => 6000;
            keyClick("V");
            keyClick("d");
            compare(operated.count, 2);
            line.keyNow = () => 6400;
            keyClick("d");
            keyClick("j");
            compare(operated.count, 3, "d past the wait on the given clock, an operator");
        }

        // Unhurried, the ask hears d again only if it's asked before the
        // operator is, so this fails were the two asked the other way.
        function test_anAskTakesTheOperatorAgainBeforeTheOperator() {
            line.wait = 60000;
            toNormal();
            keyClick("V");
            keyClick("d");
            line.confirming = true;
            keyClick("d");
            compare(answered.count, 1, "the ask hears d again");
            compare(operated.count, 1);
            verify(line.keyActed, "d again, the ask's answer");
        }
    }

    // A secret, a line with no modes, which names the key giving it up and
    // says Return, as the launcher times both (Launcher.qml's onCancelled
    // and onAccepted), and says nothing of the keys that only delete.
    Prompt {
        id: secret

        width: parent.width
        height: parent.height
        secret: true
    }

    SignalSpy {
        id: cancelled

        target: secret
        signalName: "cancelled"
    }
    SignalSpy {
        id: accepted

        target: secret
        signalName: "accepted"
    }

    TestCase {
        name: "SecretKeys"
        when: windowShown

        function init() {
            secret.text = "";
            secret.take();
            cancelled.clear();
            accepted.clear();
        }

        // That the secret was given up once, by the key named `key`.
        function givenUpBy(key) {
            compare(cancelled.count, 1, `${key} gives the secret up once`);
            compare(cancelled.signalArguments[0][0], key, "the key named as the prompt names it");
            compare(accepted.count, 0, `${key} hands over nothing`);
        }

        function test_escapeGivesTheSecretUpNamingIt() {
            keyClick("a");
            keyClick(Qt.Key_Escape);
            givenUpBy("Escape");
        }

        function test_ctrlCGivesTheSecretUpNamingIt() {
            keyClick("a");
            keyClick(Qt.Key_C, Qt.ControlModifier);
            givenUpBy("Ctrl+c");
        }

        function test_returnHandsTheSecretOverOnce() {
            keyClick("a");
            keyClick(Qt.Key_Return);
            compare(accepted.count, 1, "Return hands the secret over once");
            compare(cancelled.count, 0, "Return gives nothing up");
        }

        function test_deletingKeysGiveNothingUp() {
            keyClick("a");
            keyClick("b");
            keyClick("c");
            keyClick(Qt.Key_H, Qt.ControlModifier);
            compare(secret.text, "ab", "Ctrl+H deletes the letter before");
            keyClick(Qt.Key_U, Qt.ControlModifier);
            compare(secret.text, "", "Ctrl+U deletes back to the start");
            keyClick(Qt.Key_Backspace);
            keyClick(Qt.Key_W, Qt.ControlModifier);
            compare(cancelled.count, 0, "deleting keys give nothing up");
            compare(accepted.count, 0, "deleting keys hand nothing over");
        }
    }
}
