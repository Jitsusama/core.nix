// How the launcher asks a source what it answers to what's typed, run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `the-launcher-outlives-a-sources-throw` check copies
// modules/quickshell/launcher/Thrown.js and the launcher's own source beside
// this file and runs `qml -platform offscreen thrown.qml`. Every source is
// asked at each key, so one whose answer throws must cost only its own
// answer: twice a word every object has a member by, typed where a unit or a
// base goes, threw in a source and ended the answering of that text for them
// all (a council, 2026-12-09). A throw's place under Quickshell's own
// addresses is held by thrown-in-the-shell.qml, which the check runs after.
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
        const placed = first => Thrown.shown(Object.assign(Object.create(TypeError.prototype),
            { stack: `${first}\nf@x:1` }));
        check(failures, "a frame at one of Quickshell's own addresses, which hold an @, keeps"
            + " its place", placed("answer@qs:@/qs/launcher/Numbers.js:88"),
            "TypeError: thrown at answer@qs:@/qs/launcher/Numbers.js:88");
        check(failures, "a first line that is a message is left out, shaped as a frame after"
            + " a space or not, the space before its @ or after",
            [placed("TypeError: 255 in constructor"),
                placed("TypeError: typed@qs:@/qs/x.js:1"), placed("na me@qs:@/qs/x.js:1"),
                placed("answer@box:22 255 in constructor:1")].join(),
            "TypeError: thrown,TypeError: thrown,TypeError: thrown,TypeError: thrown");
        check(failures, "nor is a message with no space in it, shaped as a frame but for the"
            + " colon after its kind, which no frame's name holds",
            placed("TypeError:typed@box:22"), "TypeError: thrown");
        // Written down as the rule's limit, not as wanted: Qt's engine
        // writes no message into a stack, and that alone keeps one out.
        const unnamed = Object.assign(Object.create(Error.prototype),
            { name: "", stack: "typed@box:22\nf@x:1" });
        check(failures, "a message alone, no kind before it and shaped as a frame, is said"
            + " as a place still, with a kind or with none: the shape can't tell them apart",
            [placed("typed@box:22"), Thrown.shown(unnamed)].join(),
            "TypeError: thrown at typed@box:22,Error: thrown at typed@box:22");
    }

    // The same words are asked of a source again at every refresh while
    // they stand, so a throw over them is said once, the last few words
    // remembered for each source.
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
        check(failures, "two words a refresh asks one source in turn are each said once,"
            + " however many refreshes ask them",
            [Thrown.newlyThrown(told, "calculator", sums),
                Thrown.newlyThrown(told, "calculator", `${sums} `),
                Thrown.newlyThrown(told, "calculator", sums),
                Thrown.newlyThrown(told, "calculator", `${sums} `)].join(),
            "false,false,false,false");
        Thrown.answeredSince(told, "calculator", sums);
        check(failures, "words answered since are new when thrown over again, once, the"
            + " source's other words and the other source's still held",
            [Thrown.newlyThrown(told, "calculator", sums),
                Thrown.newlyThrown(told, "calculator", sums),
                Thrown.newlyThrown(told, "calculator", `${sums} `),
                Thrown.newlyThrown(told, "units", sums)].join(), "true,false,false,false");
        Thrown.answeredSince(told, "clock", sums);
        check(failures, "an answer from a source that never threw notes nothing",
            told.clock, undefined);
        // Thirty-two words a source: Thrown.js's thrownKept, written down here.
        // In a table of its own, so no case above sets how many it starts
        // with, and judged by what is said new rather than by how the table
        // holds it, so another way of holding the words passes as this does.
        const bound = Object.create(null);
        const kept = [];
        for (let word = 0; word < 32; word += 1)
            kept.push(Thrown.newlyThrown(bound, "calculator", `word ${word}`));
        check(failures, "a source's words are remembered up to the bound, the oldest"
            + " still held at it", [kept.every(said => said),
                Thrown.newlyThrown(bound, "calculator", "word 0")].join(), "true,false");
        // The held ends are asked before the oldest: asking that one again
        // holds it anew and lets the next oldest go.
        check(failures, "and one more lets the oldest go and no other, the next oldest and"
            + " the newest held still, the oldest new again when thrown over next",
            [Thrown.newlyThrown(bound, "calculator", "one more"),
                Thrown.newlyThrown(bound, "calculator", "word 1"),
                Thrown.newlyThrown(bound, "calculator", "word 31"),
                Thrown.newlyThrown(bound, "calculator", "word 0")].join(),
            "true,false,false,true");
    }

    // Three sources asked in turn as the launcher asks them, the middle one
    // throwing over words that hold "constructor", the last answering.
    function sourcesAsked() {
        const source = (name, answer) => ({ settings: { name: name }, answer: answer });
        const mended = { now: false };
        return {
            mended: mended,
            all: [
                source("clock", () => null),
                source("units", words => {
                    if (!mended.now && words.includes("constructor"))
                        return words.none.length;
                    return null;
                }),
                source("calculator", words => ({ headline: words }))
            ]
        };
    }

    // What the launcher's loop over its sources hears for words: the first
    // answer that isn't nothing (Launcher.qml's answering).
    function heardFrom(sources, words, told, say) {
        for (const source of sources) {
            const said = Thrown.answeredBy(source, words, told, say);
            if (said)
                return said.headline;
        }
        return null;
    }

    // The lines the launcher asks a source through, run over stand-in
    // sources: a throw costs the source its own answer and stops none after
    // it, and is said once for its words till the source answers them.
    function answering(failures) {
        const asked = sourcesAsked();
        const told = Object.create(null);
        const said = [];
        const say = line => said.push(line);
        const sums = "255 in constructor";
        const refresh = () => [heardFrom(asked.all, sums, told, say),
            heardFrom(asked.all, `${sums} `, told, say)].join("|");
        check(failures, "a source that throws gives no answer and stops none after it",
            heardFrom(asked.all, sums, told, say), sums);
        check(failures, "its throw said once by its name, kind and place, never the words",
            [said.length, /^units's answer threw: TypeError: thrown at \S+:\d+$/.test(said[0]),
                said.join().includes("constructor")].join(), "1,true,false");
        check(failures, "two words asked of it at every refresh are each said once, three"
            + " refreshes on", [refresh(), refresh(), refresh(), said.length].join(),
            [`${sums}|${sums} `, `${sums}|${sums} `, `${sums}|${sums} `, 2].join());
        asked.mended.now = true;
        check(failures, "mended, it is asked as any other and nothing is said",
            [refresh(), said.length].join(), `${sums}|${sums} ,2`);
        asked.mended.now = false;
        check(failures, "and broken again over the same words it is said again, once each",
            [refresh(), refresh(), said.length].join(),
            [`${sums}|${sums} `, `${sums}|${sums} `, 4].join());
    }

    // Every line of the launcher's source that asks an answer of something:
    // `.answer` called, called if there, called through call, apply or bind,
    // those too if there, or read by its name in brackets. Held.js's own
    // `answer` is no source's. Not seen: a name read out of a source by its
    // braces, one read into a name and called later (`root.answer` is the
    // launcher's own property, read so), one called inside brackets after a
    // comma, and a call whose bracket opens on the next line.
    function bareAsks(source) {
        const asks = /\.\s*answer\s*(\?\.)?\s*\(|\.\s*answer\s*(\?\.|\.)\s*(call|apply|bind)\b/;
        const named = /\[\s*["'`]answer["'`]\s*\]/;
        const helds = /(^|[^\w.$])Held\.answer\(/g;
        return source.split("\n").map((line, at) => `${at + 1}: ${line.trim()}`)
            .filter(line => !/^\d+: \/\//.test(line))
            .filter(line => {
                const rest = line.replace(helds, "$1");
                return asks.test(rest) || named.test(rest);
            });
    }

    // The launcher's own source, which the check copies beside this file,
    // since no case here runs the launcher itself: its one ask of a source's
    // answer is made through `answeredBy`, and no line of it asks one bare,
    // each that does named by its number.
    function wiring(failures) {
        const address = Qt.resolvedUrl("launcher-view.txt");
        const wired = "function saysTo(source, words) { return Thrown.answeredBy(source,"
            + " words, threwOver, line => console.warn(`launcher: ${line}`)); }";
        check(failures, "the launcher's source asks a source's answer through answeredBy,"
            + " its line said in the journal", Beside.viewed(address).includes(wired), true);
        check(failures, "and no line of it asks an answer bare",
            bareAsks(Beside.text(address)).join(" ; "), "");
        // Each spelling by its own line, the lines seen named by their
        // numbers: counted, two slips that cancelled passed (a council,
        // 2026-12-09).
        check(failures, "a bare ask is seen in each spelling the read claims, Held.js's own,"
            + " a comment and a name only read left be",
            bareAsks(["// source.answer(words)", "a = source.answer(words);",
                "b = source . answer ?.(words);", "c = source.answer.call(source, words);",
                "d = source[\"answer\"](words);", "e = Held.answer(made);",
                "f = unHeld.answer(made);", "g = root.answer;",
                "h = source.answer.apply(source, [words]);", "i = source.answer.bind(source);",
                "j = source['answer'](words);", "k = source[`answer`](words);",
                "l = source.answer?.call(source, words);",
                "m = source.answer ?. apply(source, [words]);"].join("\n"))
                .map(line => line.split(":")[0]).join(), "2,3,4,5,7,9,10,11,12,13,14");
    }

    function run() {
        const failures = [];
        asking(failures);
        saying(failures);
        answering(failures);
        wiring(failures);
        for (const failure of failures)
            console.warn(failure);
        console.log(`thrown: ${failures.length} of the cases failed`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
