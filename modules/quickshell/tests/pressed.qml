// What a press says of the key that made it, run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `a-press-says-a-key-made-it-only-where-his-did` check copies
// modules/quickshell/launcher/Pressed.js, launcher/Sprouting.js,
// tests/lib/Expect.js and tests/lib/Beside.js beside this file, with the
// agents daemon's acts.rs as acts.txt, and runs it offscreen.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "launcher/Pressed.js" as Pressed

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    readonly property var returned: ({ cataloguing: false, walking: false })

    function cases() {
        // Whose key it is, failing closed.
        Expect.same("his own Return in the launcher is a key of his",
            Pressed.his(returned), true);
        Expect.same("the catalogue's run, a walk's act run once the launcher is gone, no"
            + " launcher and one that doesn't say it isn't walked are none",
            [Pressed.his({ cataloguing: true, walking: false }),
                Pressed.his({ cataloguing: false, walking: true }), Pressed.his(null),
                Pressed.his({})],
            [false, false, false, false]);

        // What a press goes as.
        const pause = { ask: "pause", address: "TIDE01" };
        Expect.same("a press a key of his made says so, the ask served left as it was",
            [Pressed.sent(pause, true), pause],
            [{ ask: "pause", address: "TIDE01", keyed: true }, pause]);
        Expect.same("a press no key of his made is sent as asked",
            [Pressed.sent(pause, false), Pressed.sent(pause, undefined),
                Pressed.sent(pause, "true"), Pressed.sent(pause, 1)],
            [pause, pause, pause, pause]);
        const said = { ask: "talk", address: "TIDE01", text: "words", keyed: true };
        Expect.same("one that came saying a key made it, as a record or a walk's words"
            + " might, says it only where his did",
            [Pressed.sent(said, false), Pressed.sent(said, true)],
            [{ ask: "talk", address: "TIDE01", text: "words" }, said]);
        Expect.same("an ask that is no press says none, his key or not",
            [Pressed.sent({ ask: "let-them-start" }, true),
                Pressed.sent({ ask: "read", keys: ["a"], keyed: true }, true)],
            [{ ask: "let-them-start" }, { ask: "read", keys: ["a"] }]);
        Expect.same("what is no ask is given back as it came",
            [Pressed.sent(null, true), Pressed.sent("pause", true), Pressed.sent([], true)],
            [null, "pause", []]);

        // Every press the daemon lists is one here, and no other: its list's quoted
        // names are read from its source, and its two named by a constant are held by
        // their count and by name below.
        const acts = Beside.text(Qt.resolvedUrl("acts.txt"));
        const listed = /pub const PRESSED: \[&str; (\d+)\] = \[([^\]]*)\];/u.exec(acts);
        Expect.expect("the daemon's list of presses is read from its source",
            listed !== null, acts.slice(0, 200));
        const quoted = (listed[2].match(/"[^"]+"/gu) ?? []).map(one => one.slice(1, -1));
        Expect.same("each press the daemon lists by its word says a key of his",
            quoted.filter(ask => Pressed.sent({ ask }, true).keyed !== true), []);
        Expect.same("the daemon's quoted presses are the seven read, so the read holds",
            quoted.length, 7);
        Expect.same("as many are presses here as the daemon lists",
            Pressed.PRESSES.length, Number(listed[1]));
        Expect.same("Park and Withdraw, which the daemon names by a constant, are presses",
            [Pressed.sent({ ask: "park" }, true).keyed,
                Pressed.sent({ ask: "withdraw-review" }, true).keyed],
            [true, true]);

        // What the report says of one.
        Expect.same("the report says which press went and whether it said a key made it",
            [Pressed.reported(Pressed.sent(pause, true)), Pressed.reported(pause),
                Pressed.reported({ ask: "let-them-start" }), Pressed.reported(null)],
            ["pressed pause keyed", "pressed pause unkeyed", "", ""]);
    }
}
