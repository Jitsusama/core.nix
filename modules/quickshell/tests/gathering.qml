// How a key's late answers are taken in, run in Qt's own engine, the one
// the shell runs them in. The `late-answers-are-taken-in-once` check copies
// modules/quickshell/launcher/Gathering.qml, tests/lib/Expect.js and
// tests/lib/Beside.js beside this file, and Launcher.qml as
// launcher-view.txt, and runs it offscreen. Three sources answering in one
// turn can't be made to on niri, which holds one that answers late, nor can
// a refresh made in the turn an answer came, so each case here is answers
// as Launcher.qml's foundMore hears them, a turn at a time.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect

QtObject {
    id: test

    // What was taken in, in order, as Launcher.qml's moreFoundNow is asked.
    property var taken: []

    property Gathering gathering: Gathering {
        onTakeIn: (fresh, text) => test.taken.push({ fresh: fresh, text: text })
    }

    // Each turn's cases, run once the turn before has ended, as the shell's
    // event loop comes round.
    property var turns: [heardTogether, takenTogether, droppedBySearch, notTakenAfterSearch,
        saidAgainInItsTurn, takenAfterSaidAgain, heardApart, takenApart, bothTakenApart,
        searchSaysWhose]
    property int turn: 0

    Component.onCompleted: next()

    // A case that doesn't hold throws, and ends the test as a failure.
    function next() {
        try {
            if (turn === turns.length) {
                console.info(`${turns.length} turns of late answers taken in as they should`);
                Qt.exit(0);
                return;
            }
            turns[turn]();
            turn += 1;
            Qt.callLater(test.next);
        } catch (error) {
            Expect.fail(error.message ?? String(error));
        }
    }

    // Notices, screen text and quests answer "kee" in the one turn, only the
    // second fresh.
    function heardTogether() {
        gathering.found(false, "kee");
        gathering.found(true, "kee");
        gathering.found(false, "kee");
        Expect.same("answers heard in a turn aren't taken in as they come", taken, []);
    }
    function takenTogether() {
        Expect.same("three answers heard in a turn are taken in once, fresh as one came",
            taken, [{ fresh: true, text: "kee" }]);
        taken = [];
    }

    // A key's own search, come after an answer in its turn, took it in, a
    // list said again between the two or not: left for a turn on, the answer
    // would be listed a second time, after the key had listed it.
    function droppedBySearch() {
        gathering.found(true, "keep");
        gathering.searched(false);
        gathering.searched(true);
    }
    function notTakenAfterSearch() {
        Expect.same("an answer a key's search took in isn't taken in again", taken, []);
    }

    // A refresh made in the turn an answer came says the list again in place,
    // which is no key's search: the answer is taken in all the same, a turn
    // on, so the place lists it in its own order. Dropped there, a cell's
    // name typed in Agents kept the cell that stood for the answer, gone,
    // under the cursor, and the cell asked for below it.
    function saidAgainInItsTurn() {
        gathering.found(false, "neap 13");
        gathering.searched(false);
        Expect.same("a list said again doesn't take an answer in as it's made", taken, []);
    }
    function takenAfterSaidAgain() {
        Expect.same("an answer come in the turn of a list said again is still taken in",
            taken, [{ fresh: false, text: "neap 13" }]);
        taken = [];
    }

    // Answers a turn apart are each taken in, for what was typed as each came.
    function heardApart() {
        gathering.found(false, "kee");
    }
    function takenApart() {
        Expect.same("an answer heard in its own turn is taken in on its own", taken,
            [{ fresh: false, text: "kee" }]);
        gathering.found(false, "keep");
    }
    function bothTakenApart() {
        Expect.same("the answer heard a turn after is taken in on its own too", taken,
            [{ fresh: false, text: "kee" }, { fresh: false, text: "keep" }]);
    }

    // Which of the two a search is, is the launcher's to say, and in one
    // place: a search made while it steadies (Launcher.qml's reshow) says
    // the list again in place. A second call, dropping whatever the search,
    // would bring the fault back with the first still as it should be. The
    // call is search's own where no other function begins between the two.
    function searchSaysWhose() {
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        Expect.same("the launcher tells the gathering of a search in one place alone",
            view.split("lateAnswers.searched(").length - 1, 1);
        const begins = view.indexOf("function search(letters) {");
        const says = view.indexOf("lateAnswers.searched(!steadying);");
        Expect.same("the launcher's search drops what's gathered only as a key's own",
            begins >= 0 && says > begins, true);
        Expect.same("it's the launcher's search that says whose a search is",
            view.slice(begins + 1, says).includes("function "), false);
    }
}
