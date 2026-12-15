// What a press says of the key that made it, run in Qt's own JavaScript
// engine, the one the shell runs it in. The
// `a-press-says-a-key-made-it-only-where-his-did` check copies
// modules/quickshell/launcher/Pressed.js, launcher/Sprouting.js,
// tests/lib/Expect.js and tests/lib/Beside.js beside this file, with the
// agents daemon's acts.rs as acts.txt and its approval.rs as approval.txt,
// and runs it offscreen.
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
        const served = { ask: "pause", address: "TIDE01" };
        Expect.same("a press a key of his made says so, the ask served left as it was",
            [Pressed.sent(pause, true), pause],
            [{ ask: "pause", address: "TIDE01", keyed: true }, served]);
        Expect.same("a press no key of his made is sent as asked",
            [Pressed.sent(pause, false), Pressed.sent(pause, undefined),
                Pressed.sent(pause, "true"), Pressed.sent(pause, 1)],
            [served, served, served, served]);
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

        // Every press the daemon lists is one here, and no other: each entry of its
        // list is read from its source, one it names by a constant by that constant's
        // own word, Withdraw's from the file that holds it.
        const acts = Beside.text(Qt.resolvedUrl("acts.txt"));
        const approval = Beside.text(Qt.resolvedUrl("approval.txt"));
        const listed = /pub const PRESSED: \[&str; (\d+)\] = \[([^\]]*)\];/u.exec(acts);
        Expect.expect("the daemon's list of presses is read from its source",
            listed !== null, acts.slice(0, 200));
        const worded = (source, name) =>
            new RegExp(`const ${name}: &str = "([^"]+)";`, "u").exec(source)?.[1]
                ?? `${name}, which its source doesn't word`;
        const words = listed[2].split(",").map(one => one.trim()).filter(one => one !== "")
            .map(one => one.startsWith("\"") ? one.slice(1, -1)
                : one === "approval::WITHDRAW" ? worded(approval, "WITHDRAW")
                : worded(acts, one));
        Expect.same("as many are read as the daemon's list declares",
            words.length, Number(listed[1]));
        Expect.same("the presses here are the daemon's, each by its own word",
            [...Pressed.PRESSES].sort(), [...words].sort());
        Expect.same("and each of the daemon's says a key of his where his made it",
            words.filter(ask => Pressed.sent({ ask }, true).keyed !== true), []);

        // What the report says of one.
        Expect.same("the report says which press went and whether it said a key made it",
            [Pressed.reported(Pressed.sent(pause, true)), Pressed.reported(pause),
                Pressed.reported({ ask: "let-them-start" }), Pressed.reported(null)],
            ["pressed pause keyed", "pressed pause unkeyed", "", ""]);
    }
}
