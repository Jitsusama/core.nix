// Drives the launcher's timers (modules/quickshell/launcher/Timers.qml)
// through Quickshell itself, over a timer as the timers daemon serves it,
// with HeldTimers.qml stood in. A timer's row is keyed as its record is,
// but never as one of the launcher's own kinds, while its acts still ask
// the daemon by the record's own key; and an act the daemon refuses, with
// no row of it held becoming, is told in the foot by the timer's name and
// what wasn't done, a typed start's and the stopwatch's too, rather than
// dropped (launcher/Becoming.js's refusal).
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
import qs
import Quickshell
import QtQuick
import "launcher" as Launcher
import "launcher/Becoming.js" as Becoming
import "Expect.js" as Expect

ShellRoot {
    id: root

    readonly property var same: Expect.same

    // The launcher as Timers asks it, shut. A refusal is decided as the
    // launcher decides it, over no row held becoming, and what's told is
    // worded by Becoming.notDone, as its toldNot words it.
    QtObject {
        id: theLauncher

        property bool open: false
        // Each refusal, as its row's key, why, and the name and act given.
        property var refusals: []
        // What the foot was told wasn't done, as "what · why".
        property var told: []

        function wants(source) {
            return true;
        }

        function becameNot(key, why, asked) {
            refusals = refusals.concat([[key, why, asked?.name ?? null, asked?.act ?? null]]);
            const refusal = Becoming.refusal({}, key, asked);
            if (refusal?.told)
                toldNot(refusal.told.name, refusal.told.act, why);
        }

        function toldNot(name, act, why) {
            const said = Becoming.notDone(Words.field.becoming, name, act, why);
            told = told.concat([`${said.what} \u00b7 ${said.why}`]);
        }
    }

    Launcher.Timers {
        id: timers

        launcher: theLauncher
        settings: ({ name: "timers" })
    }

    Component.onCompleted: Qt.callLater(() => Expect.run(root.cases))

    // A timer the daemon keeps under a key shaped as one of the launcher's
    // own, running ten minutes from now.
    function claiming(state) {
        const now = Date.now();
        return { key: "place:x", kind: "timer", name: "tea", state: state, span: 600000,
            set: now, ends: now + 600000, left: 600000 };
    }

    function cases() {
        HeldTimers.timers = [claiming("running")];
        const row = timers.everything()[0];
        same("a timer claiming a place is kept under the node's row:", row.key, "row:place:x");

        // Return pauses it, asked by the record's own key, and the daemon's
        // refusal is said in the foot in the vocabulary's words.
        HeldTimers.refusal = { error: "not running", reason: "pausesRunning" };
        row.run();
        same("its pause asks the daemon by the record's key", HeldTimers.asked,
            ["pause place:x"]);
        same("refused, by the row's key, with its name and act", theLauncher.refusals,
            [["row:place:x", "only a running timer pauses", "Tea", "pause"]]);
        same("and told in the foot, though nothing held it becoming", theLauncher.told,
            ["Tea not paused \u00b7 only a running timer pauses"]);

        // Each of its acts inside is told so too, End's on a timer gone.
        theLauncher.told = [];
        HeldTimers.refusal = { error: "no such timer", reason: "gone" };
        for (const act of row.verbs().filter(one => typeof one.run === "function"
            && one.key !== "verb:timer:copy"))
            act.run();
        same("every act inside is told, by what it would have done", theLauncher.told, [
            "Tea not paused \u00b7 that timer is gone",
            "Tea not started again \u00b7 that timer is gone",
            "Tea not given a minute \u00b7 that timer is gone",
            "Tea not ended \u00b7 that timer is gone"
        ]);

        // A typed start the daemon isn't there for is told by the timer's
        // name, as its answer named it.
        theLauncher.told = [];
        HeldTimers.started = null;
        timers.answer("timer 10m tea").run();
        same("a typed start with the daemon away is told", theLauncher.told,
            ["Tea not started \u00b7 the timers aren't answering"]);

        // The stopwatch's Return, refused, is told as the Start its row says.
        theLauncher.told = [];
        HeldTimers.refusal = { error: "running", reason: "runningAlready" };
        HeldTimers.stopwatch = { key: "stopwatch", kind: "stopwatch", state: "unstarted",
            counted: 0, laps: [] };
        timers.everything().find(one => one.key === "stopwatch").run();
        same("the stopwatch's refusal is told", theLauncher.told,
            ["Stopwatch not started \u00b7 the stopwatch is running already"]);

        // Paused, its Return is the Resume its row says, and so is its refusal.
        theLauncher.told = [];
        HeldTimers.stopwatch = { key: "stopwatch", kind: "stopwatch", state: "stopped",
            counted: 1000, laps: [] };
        timers.everything().find(one => one.key === "stopwatch").run();
        same("a paused stopwatch's refusal is told as its Resume", theLauncher.told,
            ["Stopwatch not resumed \u00b7 the stopwatch is running already"]);

        // Taken, nothing is said.
        theLauncher.told = [];
        HeldTimers.refusal = claiming("paused");
        row.run();
        same("an act taken says nothing", theLauncher.told, []);

        // No record back while the daemon answers is a timer ended, said
        // nothing of; with the daemon gone, it's told as not answering.
        HeldTimers.refusal = null;
        row.run();
        same("no record back from a daemon answering says nothing", theLauncher.told, []);
        HeldTimers.answering = false;
        row.run();
        timers.everything().find(one => one.key === "stopwatch").run();
        same("an act with the daemon gone is told", theLauncher.told, [
            "Tea not paused \u00b7 the timers aren't answering",
            "Stopwatch not resumed \u00b7 the timers aren't answering"
        ]);
        HeldTimers.answering = true;

        // d's undo starts it again, told by its name where the start fails,
        // and a paused one's pause after, told where that's refused. The
        // timer started again has a key of its own, as the daemon gives
        // it, so its pause is seen asking by that key, not the ended one's.
        theLauncher.told = [];
        const undo = state => timers.operands(claiming(state))[0].undo();
        const startedAgain = Object.assign(claiming("running"), { key: "timer:again" });
        HeldTimers.started = null;
        undo("running");
        HeldTimers.started = { error: "zero", reason: "nothing" };
        undo("running");
        HeldTimers.started = startedAgain;
        HeldTimers.refusal = { error: "not running", reason: "pausesRunning" };
        HeldTimers.asked = [];
        undo("paused");
        same("an undone end that fails is told", theLauncher.told, [
            "Tea not started \u00b7 the timers aren't answering",
            "Tea not started \u00b7 a timer counts more than nothing",
            "Tea not paused \u00b7 only a running timer pauses"
        ]);
        // Each start by what it had left, to the second, and its name.
        const asks = () => HeldTimers.asked.map(one => one.replace(/^start (\d+)/,
            (_, span) => `start ${Math.round(Number(span) / 1000)}s`));
        same("a paused one's undo pauses the timer started again", asks(),
            ["start 600s tea", "pause timer:again"]);

        // A running one's undo starts it and asks nothing more.
        theLauncher.told = [];
        HeldTimers.asked = [];
        undo("running");
        same("a running one's undo starts it and leaves it running", asks(),
            ["start 600s tea"]);
        same("and says nothing", theLauncher.told, []);

        // A paused one's start refused is told, and asks no pause.
        HeldTimers.asked = [];
        HeldTimers.started = { error: "zero", reason: "nothing" };
        undo("paused");
        same("a paused one's refused start is told", theLauncher.told,
            ["Tea not started \u00b7 a timer counts more than nothing"]);
        same("and asks no pause", asks(), ["start 600s tea"]);

        // A reason the vocabulary has no words for, even one named as an
        // object's own field, is said in the daemon's words.
        theLauncher.told = [];
        HeldTimers.refusal = { error: "it went", reason: "constructor" };
        row.run();
        same("an unworded reason is said as the daemon said it", theLauncher.told,
            ["Tea not paused \u00b7 it went"]);
    }
}
