// The four kinds of entry For You holds, run in Qt's own JavaScript
// engine, the one the shell runs it in. The `for-you-names-four-kinds`
// check copies modules/quickshell/launcher/ForYouKinds.js beside this file
// and runs `qml -platform offscreen for-you-kinds.qml`. Each case is a row
// of the design's table of kinds (O3RDTN, ruled by VV0WMB, 2026-12-18):
// what becomes an ask, a to-do, a look and a notice, each as Now.qml's
// forYouItems lists it, and the mark each kind wears.
import QtQuick
import "ForYouKinds.js" as Kinds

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

    function run() {
        const failures = [];
        const expect = (what, got, wanted) => {
            if (JSON.stringify(got) !== JSON.stringify(wanted))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(wanted)}`);
        };

        expect("the four kinds, in the design's order, by the words :filter takes",
            Kinds.KINDS, ["ask", "to-do", "look", "notice"]);

        // An ask: he answers it.
        expect("what a session asks is an ask",
            Kinds.of({ kind: "agent", thing: { kind: "todo", blocks: 1 } }), "ask");
        expect("what a session asks beside its first is an ask",
            Kinds.of({ kind: "agent", wants: "approval" }), "ask");
        expect("a look that waits on a pick of his is an ask",
            Kinds.of({ kind: "look", look: "one", picks: true }), "ask");
        expect("a look left to read that waits on a pick of his is an ask",
            Kinds.of({ kind: "read", look: "two", picks: true }), "ask");

        // A to-do: he does it, then says done.
        expect("a to-do is a to-do", Kinds.of({ kind: "do", toDo: { title: "File" } }), "to-do");
        expect("the sessions to reopen are a to-do",
            Kinds.of({ kind: "do", thing: { kind: "todo", ready: true, blocks: 3 } }), "to-do");
        expect("what a source gives as one to do is a to-do",
            Kinds.of({ kind: "do", is: "given:passwords" }), "to-do");
        expect("an item that says no kind is his to do", Kinds.of({}), "to-do");
        expect("no item is his to do, never a throw", Kinds.of(undefined), "to-do");

        // A look: he opens it.
        expect("a look that only shows is a look",
            Kinds.of({ kind: "look", look: "three", picks: false }), "look");
        expect("a look that says nothing of a pick is a look",
            Kinds.of({ kind: "look", look: "four" }), "look");
        expect("a look left to read is a look", Kinds.of({ kind: "read", look: "five" }), "look");
        expect("a thing to try is a look", Kinds.of({ kind: "try", is: "given:landed" }), "look");

        // A notice: he reads it.
        expect("a session's own notice is a notice",
            Kinds.of({ kind: "notice", thing: { kind: "notice" } }), "notice");
        expect("an answer of his that reached nobody is a notice, though listed to read",
            Kinds.of({ kind: "read", unreached: true }), "notice");
        expect("a notice is never an ask, whatever it says of a pick",
            Kinds.of({ kind: "notice", picks: true }), "notice");

        // What a source gives For You says its own kind where it knows
        // better than where it stands does: the offer to choose a
        // microphone by ear stands among the things to try and is his to
        // do (O3RDTN, 2026-12-18). A word that is no kind says nothing.
        expect("what a source says is a to-do is one, wherever it stands",
            Kinds.of({ kind: "try", entry: "to-do" }), "to-do");
        expect("a source may say any of the four",
            Kinds.KINDS.map(entry => Kinds.of({ kind: "do", entry })), Kinds.KINDS);
        expect("a word that is no kind says nothing of it",
            ["agent", "", null, "constructor"].map(entry => Kinds.of({ kind: "try", entry })),
            ["look", "look", "look", "look"]);

        // Each kind's mark, the theme's name for it, and no two alike.
        expect("each kind's mark", Kinds.KINDS.map(kind => Kinds.markOf(kind)),
            ["reply", "waitsOnJoel", "look", "notifications"]);
        expect("a word that is no kind wears no mark",
            ["agent", "do", "try", "read", "", undefined, "constructor", "__proto__"]
                .map(kind => Kinds.markOf(kind)), ["", "", "", "", "", "", "", ""]);
        expect("every item's kind is one of the four",
            ["agent", "do", "look", "try", "read", "notice", "other"]
                .map(kind => Kinds.KINDS.includes(Kinds.of({ kind }))),
            [true, true, true, true, true, true, true]);

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
