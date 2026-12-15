// Which letter Super+N opens next and what an opened one says, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `super-n-opens-the-next-letter` check copies
// modules/quickshell/launcher/Letters.js and Order.js, which it imports,
// beside this file and runs `qml -platform offscreen letters.qml`. Each case
// is one of E6N55C's rulings of 2026-12-15 on Joel's words of the day before:
// what a thing wants of him sets its kind, never where it came from; his
// answers open first, the oldest leading, then what only he can do, then
// what is only to read; the pile holds still while the launcher is open, a
// newcomer joining at its end; ending a letter opens the next, and ]b and [b
// step and leave it lying; only what can say all six parts opens as a
// letter; and one whose session left out what led to it says so.
import QtQuick
import "Letters.js" as Letters

QtObject {
    // A case that throws fails the run, where qml would else stay up waiting.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    // The words a letter is said in, as words.json's `on:waiting:next` holds
    // them.
    readonly property var said: ({
            count: "{at} of {of}",
            next: "{count} \u00b7 {chord} next",
            holds: "holds up {name}",
            began: "began {ago}",
            from: "{kind} \u00b7 from {from}",
            ledLeftOut: "{name} didn't say what led to this"
        })

    function check(failures, what, got, want) {
        const [had, wanted] = [JSON.stringify(got), JSON.stringify(want)];
        if (had !== wanted)
            failures.push(`${what}: got ${had}, wanted ${wanted}`);
    }

    function names(things) {
        return things.map(thing => thing.is).join(" ");
    }

    function kinds(failures) {
        const cases = [
            ["somebody waiting on his word wants his answer", { asks: true }, "answer"],
            ["and still his answer where only he can give it", { asks: true, does: true },
                "answer"],
            ["what only he can do wants an act", { does: true }, "do"],
            ["what wants neither is only to read", {}, "read"],
            ["as is nothing at all", null, "read"]
        ];
        for (const [what, thing, kind] of cases)
            check(failures, what, Letters.kindOf(thing), kind);
        check(failures, "an answer and an act are filed in what needs him, a read in what's "
            + "important", ["answer", "do", "read"].map(Letters.filedIn),
            ["needs", "needs", "important"]);
        check(failures, "what a session asks, a thing to do, a meeting and the machine's own "
            + "open as letters; Slack, mail and a look open where they came from",
            ["session", "todo", "meeting", "machine", "slack", "mail", "look", "", undefined]
                .map(from => Letters.opened({ from })),
            [true, true, true, true, false, false, false, false, false]);
    }

    function order(failures) {
        const at = minutes => Date.parse("2026-12-15T12:00:00Z") - minutes * 60000;
        const things = [
            { is: "battery", does: true, since: at(1) },
            { is: "timer", since: at(50) },
            { is: "receipts", asks: true, since: at(12) },
            { is: "sign-in", does: true, since: at(60) },
            { is: "backup", asks: true, since: "2026-12-15T09:00:00Z" },
            { is: "lease", since: at(5) }
        ];
        check(failures, "his answers open first, then what only he can do, then what is only to "
            + "read, the one that has waited longest leading each",
            names(Letters.pile(things)), "backup receipts sign-in battery timer lease");
        check(failures, "each says its kind",
            Letters.pile(things).map(thing => thing.kind).join(" "),
            "answer answer do do read read");
        check(failures, "one saying no time follows every one that does, and those alike keep "
            + "the order they came",
            names(Letters.pile([{ is: "a", asks: true }, { is: "b", asks: true, since: at(1) },
                { is: "c", asks: true }, { is: "d", asks: true, since: at(1) }])), "b d a c");
        check(failures, "among what only he can do, what people wait on leads the machine's "
            + "own, however long that has waited, as a meeting begun leads a battery about to go",
            names(Letters.pile([{ is: "battery", does: true, from: "machine", since: at(30) },
                { is: "disk", does: true, from: "machine" },
                { is: "meeting", does: true, from: "meeting", since: at(2) },
                { is: "sign-in", does: true, from: "todo" }])), "meeting sign-in battery disk");
        check(failures, "a thing named twice is one letter, and one with no name is none",
            names(Letters.pile([{ is: "a" }, { is: "a", asks: true }, { is: "" }, {}])), "a");
        check(failures, "no thing is an empty pile", Letters.pile(null), []);
    }

    function stillness(failures) {
        const first = Letters.held([], ["a", "b", "c", "d"]);
        check(failures, "the pile is held as it first opened", first, ["a", "b", "c", "d"]);
        // b was answered and left; e came and would sort ahead of everything.
        const later = Letters.held(first, ["e", "a", "c", "d"]);
        check(failures, "a newcomer joins at the end and one that left is counted no more, the "
            + "rest in the order they stood", later, ["a", "c", "d", "e"]);
        check(failures, "so the one after an answered 1 of 3 is 1 of 2",
            Letters.placed(Letters.held(["a", "b", "c"], ["b", "c"]), "b"), { at: 1, of: 2 });
        check(failures, "where he is counts from one, among all it holds",
            [Letters.placed(first, "a"), Letters.placed(later, "c"), Letters.placed(later, "e")],
            [{ at: 1, of: 4 }, { at: 2, of: 4 }, { at: 4, of: 4 }]);
        check(failures, "and one it never held is nowhere", Letters.placed(first, "z"), null);
        const chord = Letters.chordSaid([{ text: "Super" }, { text: "N" }]);
        check(failures, "a chord is said as the launcher draws one, a key pressed after "
            + "another a space apart",
            [chord, Letters.chordSaid([{ text: "g" }, { text: "t", after: true }]),
                Letters.chordSaid(undefined)], ["Super+N", "g t", ""]);
        check(failures, "said as the place says it, with the key that opens the next while "
            + "one stands after it",
            [Letters.countSaid(Letters.placed(first, "a"), said, chord),
                Letters.countSaid(Letters.placed(first, "d"), said, ""),
                Letters.countSaid(null, said, chord)],
            ["1 of 4 \u00b7 Super+N next", "4 of 4", ""]);
    }

    function steps(failures) {
        const held = ["a", "b", "c", "d"];
        check(failures, "Super+N opens the first still standing",
            [Letters.nextOf(held, held), Letters.nextOf(held, ["c", "d"]),
                Letters.nextOf(held, [])],
            ["a", "c", ""]);
        check(failures, "ending a letter opens the next still standing after it",
            [Letters.nextOf(held, ["a", "c", "d"], "b"), Letters.nextOf(held, ["a", "d"], "b")],
            ["c", "d"]);
        check(failures, "after the last, one he stepped past is come back to, and with none "
            + "left nothing opens",
            [Letters.nextOf(held, ["a", "b"], "d"), Letters.nextOf(held, [], "d")], ["a", ""]);
        check(failures, "a newcomer is after all it held, and the first for a pile not yet held",
            [Letters.nextOf(held, ["a", "e"], "d"), Letters.nextOf([], ["e", "f"], "")],
            ["e", "e"]);
        check(failures, "]b steps to the next still standing and [b to the one before, past any "
            + "that left",
            [Letters.besideOf(held, ["a", "c", "d"], { from: "a", by: 1 }),
                Letters.besideOf(held, ["a", "c", "d"], { from: "c", by: -1 })], ["c", "a"]);
        check(failures, "a step never wraps, so the pile has an end, and from a letter it "
            + "doesn't hold it goes nowhere",
            [Letters.besideOf(held, held, { from: "d", by: 1 }),
                Letters.besideOf(held, held, { from: "a", by: -1 }),
                Letters.besideOf(held, held, { from: "z", by: 1 })], ["", "", ""]);
    }

    function parts(failures) {
        const whole = "Eleven of March's receipts name two trips.\n\n"
            + "Nothing on them says which trip paid.\n\n"
            + "Where does a receipt go that names two trips?\n";
        const line = "Where does a receipt go that names two trips?";
        check(failures, "what led to an ask is its whole question but its own line",
            Letters.ledBy(line, whole),
            "Eleven of March's receipts name two trips.\n\nNothing on them says which trip paid.");
        check(failures, "its line found in the middle leaves what stood around it, a paragraph "
            + "apart", Letters.ledBy("Which?", "Before.\nWhich?\nAfter."), "Before.\n\nAfter.");
        check(failures, "a whole that doesn't hold the line is all of what led to it",
            Letters.ledBy("Which trip?", "The receipts name two."), "The receipts name two.");
        check(failures, "and one saying no more than the line led to nothing",
            [Letters.ledBy(line, line), Letters.ledBy(line, ""), Letters.ledBy(line, undefined),
                Letters.ledBy(line, `  ${line}\n`)], ["", "", "", ""]);

        const noon = Date.parse("2026-12-15T12:00:00Z");
        const ago = at => `${Math.round((noon - at) / 60000)} min ago`;
        check(failures, "it says what it holds up and since when",
            Letters.holdsSaid({ holds: "Receipts Filed by Trip", since: "2026-12-15T11:48:00Z" },
                said, ago), "holds up Receipts Filed by Trip \u00b7 12 min ago");
        check(failures, "one holding nobody up names nobody, one saying no time says no time, "
            + "and one saying neither says nothing",
            [Letters.holdsSaid({ since: "2026-12-15T11:48:00Z" }, said, ago),
                Letters.holdsSaid({ holds: "The Cloud Machines" }, said, ago),
                Letters.holdsSaid({}, said, ago)],
            ["12 min ago", "holds up The Cloud Machines", ""]);
        check(failures, "what began says when and who is in it, never what it holds up",
            [Letters.holdsSaid({ began: true, holds: "Ana Lima and 2 others",
                since: "2026-12-15T11:58:00Z" }, said, ago),
                Letters.holdsSaid({ began: true, since: "2026-12-15T11:58:00Z" }, said, ago)],
            ["began 2 min ago \u00b7 Ana Lima and 2 others", "began 2 min ago"]);
        check(failures, "and what says what he's to do says only that",
            Letters.holdsSaid({ does: "plug in to keep going", holds: "Reef Quest",
                since: "2026-12-15T11:48:00Z" }, said, ago), "plug in to keep going");
        check(failures, "since when is said with how long ago",
            Letters.sinceSaid(Date.parse("2026-12-15T11:48:00Z"), () => "11:48", ago),
            "11:48 \u00b7 12 min ago");
        const names = { holds: "Holds Up", since: "Waiting Since", by: "With", began: "Began" };
        check(failures, "a drawer's facts are what it holds up and since when, a meeting's who "
            + "it's with and when it began, and a part it lacks no fact",
            [Letters.factsSaid({ holds: "Reef Quest" }, names, "11:48 \u00b7 12 min ago"),
                Letters.factsSaid({ began: true, holds: "Ana Lima" }, names, "11:58"),
                Letters.factsSaid({ began: true }, names, "11:58"),
                Letters.factsSaid({}, names, "")],
            [[{ label: "Holds Up", value: "Reef Quest" },
                    { label: "Waiting Since", value: "11:48 \u00b7 12 min ago" }],
                [{ label: "With", value: "Ana Lima" }, { label: "Began", value: "11:58" }],
                [{ label: "Began", value: "11:58" }], []]);
        check(failures, "its small line names what triggered it, but not a second time",
            [Letters.fromSaid({ triggered: "Battery", is: "8% left" }, "yours to do", said),
                Letters.fromSaid({ triggered: "Design Review", is: "Design Review now" },
                    "yours to do", said),
                Letters.fromSaid({ is: "8% left" }, "yours to do", said)],
            ["yours to do \u00b7 from Battery", "yours to do", "yours to do"]);

        const letter = { triggered: "Receipts Filed by Trip", is: line, led: "Eleven name two.",
            holds: "Receipts Filed by Trip", ends: [{ name: "The First Trip" }], way: "Go To" };
        check(failures, "a letter saying all six leaves nothing out",
            [Letters.leftOut(letter), Letters.leftSaid(letter, said)], [[], ""]);
        const bare = Object.assign({}, letter, { led: "  ", ends: [] });
        check(failures, "one saying a part as nothing, or no end at all, leaves those out, "
            + "named in the order they're read", Letters.leftOut(bare), ["led", "ends"]);
        check(failures, "and nothing at all leaves out all six", Letters.leftOut(null),
            ["triggered", "is", "led", "holds", "ends", "way"]);
        check(failures, "an ask that doesn't say what led to it says plainly who left it out",
            Letters.leftSaid(bare, said), "Receipts Filed by Trip didn't say what led to this");
    }

    function ways(failures) {
        const key = id => ({ key: `verb:on:waiting:${id}:on:waiting:want:AB12CD` });
        const asked = [key("answer:0"), key("deal"), key("own"), key("go"), key("notNow")];
        check(failures, "what a session asks is gone into at its session, never by an answer",
            Letters.wayOf("session", asked), key("go"));
        check(failures, "a thing to do is gone into where it's done, and else at its session",
            [Letters.wayOf("todo", [key("deal"), key("go"), key("done")]),
                Letters.wayOf("todo", [key("deal"), key("done")]),
                Letters.wayOf("todo", [key("done"), key("notNow")])],
            [key("go"), key("deal"), null]);
        check(failures, "a meeting is gone into by its first act, its call",
            Letters.wayOf("meeting", [{ name: "Join" }, { name: "Open in Calendar" }]),
            { name: "Join" });
        check(failures, "the machine's own is gone into at a place of the launcher's, never "
            + "by an act that changes how things stand",
            [Letters.wayOf("machine", [{ name: "Save Power", into: "" }]),
                Letters.wayOf("machine", [{ name: "Stop" }, { name: "Show", into: "timers" }]),
                Letters.wayOf("machine", [])],
            [null, { name: "Show", into: "timers" }, null]);
    }

    function run() {
        const failures = [];
        ways(failures);
        kinds(failures);
        order(failures);
        stillness(failures);
        steps(failures);
        parts(failures);
        for (const failure of failures)
            console.warn(failure);
        console.log(`letters: ${failures.length} of the cases failed`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
