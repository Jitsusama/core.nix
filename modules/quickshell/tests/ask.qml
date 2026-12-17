// Drives the launcher's Ask row (modules/quickshell/launcher/Ask.qml)
// through Quickshell itself, over two stand-ins for pi-ask. One ends at once
// with an error, as pi-ask did without its proxy's key: the row says it
// can't start and why before anything is asked, and a question asked says
// why within 3 s, Return asking again rather than closing. The other speaks
// pi's RPC as the work machine's pi does (tests/desktop/stand-ins/stand-in-ask.py):
// a question is thought about at once and answered in place; a second gets
// a pi of its own, never one that carries the first; and closing the
// launcher while it answers stops it, the next answered whole. It exits 0
// once every case holds, and otherwise 1, saying which didn't. A request in
// plain words is offered after anything found, and a word alone isn't; one
// done through a tool says what was done, not what was said before the call.
import Quickshell
import QtQuick
import "launcher" as Launcher

ShellRoot {
    id: root

    readonly property string fjord: "A fjord is a long, narrow inlet of the sea."
    property var pending: null

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${JSON.stringify(said)}`);
    }

    function fail(error) {
        console.warn(`FAIL ${error.message}`);
        pending = null;
        Qt.callLater(() => Qt.exit(1));
    }

    // Goes on once what's waited for holds, looked at each time an Ask says
    // it has more, and at once.
    function until(what, holds, then) {
        pending = { what: what, holds: holds, then: then };
        heard();
    }

    function heard() {
        const waiting = pending;
        if (waiting === null)
            return;
        try {
            if (!waiting.holds())
                return;
            pending = null;
            waiting.then();
        } catch (error) {
            fail(error);
        }
    }

    // The launcher as Ask reaches it: whether it's open.
    QtObject {
        id: launcher

        property bool open: true
        property var held: []
        property string typed: ""
    }

    Launcher.Ask {
        id: broken

        launcher: launcher
        settings: ({ name: "ask", command: Quickshell.env("ASK_BROKEN") })
        onAnswered: root.heard()
    }

    Launcher.Ask {
        id: ask

        launcher: launcher
        settings: ({ name: "ask", command: Quickshell.env("ASK_STAND_IN") })
        onAnswered: root.heard()
    }

    function cantStart() {
        const offered = broken.answer("what is a fjord?");
        expect("before it's asked, it says it can't start and why",
            offered.note === "it can't start: Failed to get a token." && offered.hue === "alert"
            && offered.stays === true, offered);
        const asked = Date.now();
        offered.run();
        until("the question says why", () => broken.stage === "failed", () => {
            const took = Date.now() - asked;
            expect("it says why within 3 s", took < 3000, took);
            const said = broken.answer("what is a fjord?");
            expect("the reason is the row's name, and Return asks again",
                said.headline === "Failed to get a token." && said.verb === "ask"
                && said.stays === true && said.hue === "alert", said);
            answers();
        });
    }

    // A request in plain words is offered, giving way to anything found; a
    // word alone is left to the search, and a question keeps its own note.
    function offers() {
        const request = ask.answer("brightness to 40%");
        expect("a request is offered, after anything found",
            request !== null && request.fallback === true
            && request.note === "done through the launcher, where it can be", request);
        expect("a word alone is left to the search", ask.answer("brightness") === null,
            ask.answer("brightness"));
        const question = ask.answer("what is a fjord?");
        expect("a question is answered", question.fallback !== true
            && question.note === "a quick answer, in a sentence or two", question);
        // A question by its first word alone, with no "?": "what's" is one however its
        // apostrophe is written, since a phone's keyboard and a pasted line curl it.
        for (const [written, typed] of [["a keyboard's", "what's a fjord made of"],
            ["a curled", "What\u2019s a fjord made of"], ["no", "whats a fjord made of"]]) {
            const worded = ask.answer(typed);
            expect(`what's with ${written} apostrophe asks a question, after anything found`,
                worded !== null && worded.fallback === true
                && worded.note === "a quick answer, in a sentence or two", worded);
        }
        const possessed = ask.answer("fjord's water level");
        expect("and a word that only holds an apostrophe is a request still",
            possessed !== null && possessed.note === "done through the launcher, where it can be",
            possessed);
    }

    function answers() {
        offers();
        ask.answer("what is a fjord?").run();
        const thinking = ask.answer("what is a fjord?");
        expect("a question is thought about at once", thinking.note === "thinking"
            && thinking.stays === true, thinking);
        until("it's answered in place", () => ask.stage === "answered", () => {
            const said = ask.answer("what is a fjord?");
            expect("its first sentence named, the whole below", said.headline === root.fjord
                && said.reads.includes("Glaciers carved") && said.note.startsWith("answered in")
                && said.stays === undefined, said);
            ask.answer("what is a glacier?").run();
            until("a second is answered", () => ask.stage === "answered", () => {
                const second = ask.answer("what is a glacier?");
                expect("a second gets a pi of its own", second.headline === root.fjord, second);
                stopped();
            });
        });
    }

    function stopped() {
        ask.answer("what is a moraine?").run();
        until("it's answering", () => ask.stage === "answering", () => {
            launcher.open = false;
            expect("closing stops it", ask.stage === "stopped", ask.stage);
            launcher.open = true;
            ask.answer("what is a tarn?").run();
            until("the next is answered", () => ask.stage === "answered", () => {
                const said = ask.answer("what is a tarn?");
                expect("the next is answered whole", said.headline === root.fjord, said);
                acts();
            });
        });
    }

    // A request done through a tool says what was done, not what the model
    // said it would do before the call.
    function acts() {
        ask.answer("open kitty").run();
        until("the request is done", () => ask.stage === "answered", () => {
            const said = ask.answer("open kitty");
            expect("it says only what was done", said.copy === "It's open.", said);
            // Carried on, it's told to a session under no program of its
            // own, so Sessions starts the machine's pi for it.
            const onward = ask.onward("open kitty", "It's open.");
            onward.run();
            expect("carried on, the session is told it under no program of its own, and with"
                + " one realm linked its row notes nothing",
                Sessions.told.length === 1 && Sessions.told[0][1] === Sessions.home
                && Sessions.told[0][2] === undefined && onward.note === "",
                [Sessions.told, onward.note]);
            // With two realms linked its note is the realm the session
            // starts in, and the start is handed what the row showed as
            // his Return took it, by which it says he chose that realm
            // (Sessions.qml's chose).
            Sessions.drawn = "harbour";
            const press = { noted: "harbour" };
            const drawing = ask.onward("open kitty", "It's open.");
            drawing.run(press);
            expect("with two realms linked Ask in a Session says the realm it starts in, and"
                + " hands the start the press it was run with",
                drawing.note === "harbour" && Sessions.told.length === 2
                && Sessions.told[1][3] === press, [drawing.note, Sessions.told]);
            Sessions.drawn = "";
            Qt.callLater(() => Qt.exit(0));
        });
    }

    Component.onCompleted: until("the broken pi ends", () => broken.failures > 0,
        () => root.cantStart())

    Timer {
        interval: 30000
        running: true
        onTriggered: root.fail(new Error(`timed out: ${root.pending?.what ?? "nothing"}`))
    }
}
