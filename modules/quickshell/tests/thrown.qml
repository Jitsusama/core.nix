// How the launcher asks a source what it answers to what's typed, run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `the-launcher-outlives-a-sources-throw` check copies
// modules/quickshell/launcher/Thrown.js and the launcher's own source beside
// this file and runs `qml -platform offscreen thrown.qml`. Every source is
// asked at each key, so one whose answer throws must cost only its own
// answer: twice a word every object has a member by, typed where a unit or a
// base goes, threw in a source and ended the answering of that text for them
// all (a council, 2026-12-09).
import QtQuick
import "Beside.js" as Beside
import "Thrown.js" as Thrown

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function check(failures, what, got, wanted) {
        if (got !== wanted)
            failures.push(`${what}: got ${got}, wanted ${wanted}`);
    }

    // The launcher's own source without its comments, each run of spaces and
    // line ends as one space, so a wiring read from it holds however it's
    // wrapped.
    function viewed() {
        return Beside.text(Qt.resolvedUrl("launcher-view.txt")).split("\n")
            .filter(line => !line.trim().startsWith("//")).join(" ").split(/\s+/u).join(" ");
    }

    function asking(failures) {
        const said = [];
        const say = line => said.push(line);
        const sum = { name: "Sum" };
        check(failures, "what a source answers is given as it came, nothing said",
            [Thrown.tried(() => sum, say) === sum, said.length].join(), "true,0");
        check(failures, "as is its saying nothing",
            [Thrown.tried(() => null, say) === null, said.length].join(), "true,0");
        const broke = Object.assign(Object.create(TypeError.prototype), {
            message: "255 in constructor", stack: "answer@file:///launcher/Numbers.js:88\nf@x:1"
        });
        check(failures, "an answer that throws is none, said once by its kind and place,"
            + " never its message, which holds what was typed",
            JSON.stringify([Thrown.tried(() => {
                throw broke;
            }, say), said]),
            JSON.stringify([null, ["TypeError: thrown at answer@file:///launcher/Numbers.js:88"]]));
        check(failures, "a thrown string is none too, said by its type alone",
            JSON.stringify([Thrown.tried(() => {
                throw "255 in constructor";
            }, say), said[1]]), JSON.stringify([null, "Error: string thrown"]));
    }

    // The same words are asked of a source again at every refresh while
    // they stand, so a throw over them is said once.
    function saying(failures) {
        const told = Object.create(null);
        const sums = "255 in constructor";
        check(failures, "a source's throw over words is new once",
            [Thrown.newlyThrown(told, "calculator", sums),
                Thrown.newlyThrown(told, "calculator", sums)].join(), "true,false");
        check(failures, "the same words thrown over by another source are new, once",
            [Thrown.newlyThrown(told, "units", sums),
                Thrown.newlyThrown(told, "units", sums)].join(), "true,false");
        check(failures, "the next key's words are new for each",
            [Thrown.newlyThrown(told, "calculator", `${sums} `),
                Thrown.newlyThrown(told, "units", `${sums} `)].join(), "true,true");
        check(failures, "and the first words, typed again after them, are said again",
            Thrown.newlyThrown(told, "calculator", sums), true);
    }

    // The launcher's own source, which the check copies beside this file,
    // since no case here runs the launcher itself: its one ask of a source's
    // answer is made through `tried`, and nothing else in it asks one bare.
    function wiring(failures) {
        const view = viewed();
        const wired = "function saysTo(source, words) { return Thrown.tried(() =>"
            + " source.answer(words), threw => { const name = source.settings.name;"
            + " if (Thrown.newlyThrown(threwOver, name, words))"
            + " console.warn(`launcher: ${name}'s answer threw: ${threw}`); }); }";
        check(failures, "the launcher's source asks a source's answer through tried, saying a"
            + " throw once by the source's name", view.includes(wired), true);
        const bare = view.split(".answer(").length - 1 - (view.split("Held.answer(").length - 1);
        check(failures, "and asks no source's answer anywhere else", bare, 1);
    }

    function run() {
        const failures = [];
        asking(failures);
        saying(failures);
        wiring(failures);
        for (const failure of failures)
            console.warn(failure);
        console.log(`thrown: ${failures.length} of the cases failed`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
