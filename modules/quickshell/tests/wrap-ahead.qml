// Which of Agents' rows a frame wraps ahead of the key that would pay for
// them, run in Qt's own JavaScript engine, the one the shell runs it in:
// a few a frame, each frame asked of what's owed then, the run ended once
// the launcher shuts or leaves who asked, and how it's said once it ends.
// The `agents-wraps-a-few-rows-a-frame-ahead` check copies
// modules/quickshell/launcher/WrapAhead.js and tests/lib/Expect.js beside
// this file and runs it offscreen. A launcher stood in holds each frame
// asked for until the case runs it, so every case holds counts and orders,
// none a time.
import QtQuick
import "Expect.js" as Expect
import "launcher/WrapAhead.js" as WrapAhead

QtObject {
    Component.onCompleted: Expect.run(cases)

    // Runs frames over the tree's `keys` as Agents does, each wrapping what
    // it's given by marking it in `wrapped`, with `between` run after each
    // frame as a placing would be; gives each frame's keys.
    function frames(keys, wrapped, folds, most, between) {
        const ran = [];
        for (let at = 0; at < 100; at += 1) {
            const slice = WrapAhead.sliced([WrapAhead.owed(keys, key => key in wrapped,
                key => folds.includes(key))], most);
            for (const key of slice.now[0])
                wrapped[key] = true;
            ran.push(slice.now[0]);
            if (!slice.more)
                return ran;
            between?.(at);
        }
        throw new Error(`the frames never ended: ${JSON.stringify(ran)}`);
    }

    // A launcher and Agents' rows stood in, as Agents.qml gives them to a
    // run: `soon` holds the frame asked for until `step` runs it, the tree
    // owes each of `keys` not in `wrapped`, and at home the top level each
    // of `tops` not made. It notes each frame asked, what each wrapped, and
    // how the run ended.
    function stood(keys, tops) {
        const there = { shown: false, home: true, keys, tops, wrapped: [], asks: 0,
            waiting: null, ends: [] };
        there.run = WrapAhead.none();
        there.ways = {
            shown: () => there.shown,
            home: () => there.home,
            owed: home => [there.keys.filter(key => !there.wrapped.includes(key)),
                home ? there.tops.filter(key => !there.wrapped.includes(key)) : []],
            wrap: now => now.forEach(each => each.forEach(key => there.wrapped.push(key))),
            soon: () => {
                there.asks += 1;
                there.waiting = () => WrapAhead.frame(there.run, there.ways, 2);
            },
            ended: (said, counts, left) => there.ends.push({ said, counts: counts.slice(), left })
        };
        // Runs the frame asked for, as the launcher does once one is drawn;
        // false where none is.
        there.step = () => {
            const frame = there.waiting;
            there.waiting = null;
            frame?.();
            return frame !== null;
        };
        return there;
    }

    function stepped() {
        const whole = stood(["a", "b", "c"], ["top:a", "top:b"]);
        WrapAhead.ask(whole.run, "typing", whole.ways);
        Expect.same("asking wraps nothing until its frame runs", whole.wrapped, []);
        while (whole.step()) {
            // Each frame asks the next until none is owed.
        }
        Expect.same("a run at home wraps the tree's rows, then the top level's, a frame's count"
            + " at a time", whole.wrapped, ["a", "b", "c", "top:a", "top:b"]);
        Expect.same("and ends whole, saying each frame's count", whole.ends,
            [{ said: "agents wrapped 5 rows ahead in 3 frames, at most 2 a frame",
                counts: [2, 2, 1], left: false }]);
        Expect.same("one frame asked for each", whole.asks, 3);

        // The launcher shut, or stepped into a place, between two frames:
        // the next ends the run, wraps nothing more and says the rest was
        // left.
        const left = stood(["a", "b", "c", "d", "e"], ["top:a"]);
        WrapAhead.ask(left.run, "typing", left.ways);
        left.step();
        left.home = false;
        left.step();
        Expect.same("a run home is left by wraps nothing more", left.wrapped, ["a", "b"]);
        Expect.same("and says the rest was left", left.ends,
            [{ said: "agents wrapped 2 rows ahead in 1 frame, at most 2 a frame, the rest left"
                + " as the launcher moved on", counts: [2], left: true }]);
        Expect.same("asking no frame after it", left.step(), false);

        // Asked again while its frame waits, by a placing or an opening,
        // a run asks no second frame and goes on from what isn't wrapped.
        const twice = stood(["a", "b", "c"], []);
        WrapAhead.ask(twice.run, "typing", twice.ways);
        twice.step();
        WrapAhead.ask(twice.run, "shown", twice.ways);
        WrapAhead.ask(twice.run, "typing", twice.ways);
        Expect.same("a run asked again mid-run asks no second frame", twice.asks, 2);
        twice.home = false;
        twice.shown = true;
        while (twice.step()) {
            // Home left, Agents shown: the placing's ask keeps the run going.
        }
        Expect.same("and whoever asked since keeps it going, no row wrapped twice",
            [twice.wrapped, twice.ends.map(end => end.counts)], [["a", "b", "c"], [[2, 1]]]);

        const shown = stood(["a"], ["top:a"]);
        shown.home = false;
        shown.shown = true;
        WrapAhead.ask(shown.run, "shown", shown.ways);
        shown.step();
        Expect.same("a run for Agents shown wraps the tree's rows alone", shown.wrapped, ["a"]);

        // A run after one ended begins anew, its counts its own, and one
        // with nothing owed says nothing.
        whole.keys.push("d");
        WrapAhead.ask(whole.run, "typing", whole.ways);
        whole.step();
        Expect.same("a run after another counts only its own", whole.ends[1],
            { said: "agents wrapped 1 row ahead in 1 frame, at most 2 a frame", counts: [1],
                left: false });
        WrapAhead.ask(whole.run, "typing", whole.ways);
        whole.step();
        Expect.same("a run with nothing owed says nothing", whole.ends[2],
            { said: null, counts: [], left: false });
    }

    function cases() {
        stepped();
        Expect.same("what's owed leaves out what's done, a fold after every session",
            WrapAhead.owed(["fold", "a", "b", "kept", "other", "c"], key => key === "kept",
                key => key === "fold" || key === "other"), ["a", "b", "c", "fold", "other"]);
        Expect.same("nothing owed is none", WrapAhead.owed(["a"], () => true, () => false), []);

        Expect.same("a frame takes its count from the lists in their order",
            WrapAhead.sliced([["a", "b"], ["c", "d"], ["e"]], 3),
            { now: [["a", "b"], ["c"], []], more: true });
        Expect.same("the frame that takes the last says none is left",
            WrapAhead.sliced([["a", "b"], [], ["e"]], 3),
            { now: [["a", "b"], [], ["e"]], more: false });
        Expect.same("a frame with nothing owed takes none",
            WrapAhead.sliced([[], []], 3), { now: [[], []], more: false });
        Expect.same("a count under one still takes a row, so a run always ends",
            WrapAhead.sliced([["a", "b"]], 0), { now: [["a"]], more: true });
        Expect.same("a frame's count is eight", WrapAhead.EACH, 8);

        const twenty = Array.from({ length: 20 }, (_, at) => `row:${at}`);
        Expect.same("twenty rows are wrapped eight a frame, in their order",
            frames(twenty, {}, [], WrapAhead.EACH).map(each => each.length), [8, 8, 4]);
        Expect.same("and rows wrapped before are left alone",
            frames(twenty, { "row:0": true, "row:9": true, "row:19": true }, [], 8)
                .map(each => each.length), [8, 8, 1]);

        // A placing between frames lets a wrapped row go and brings a new
        // one: the frames go on from what isn't wrapped, the row let go
        // wrapped once more, no other twice, and none begun again from the
        // top.
        const keys = ["a", "b", "c", "d", "e"];
        const wrapped = {};
        const ran = frames(keys, wrapped, [], 2, at => {
            if (at === 0) {
                delete wrapped.a;
                keys.push("f");
            }
        });
        Expect.same("a placing between frames is taken up by the frames after it", ran,
            [["a", "b"], ["a", "c"], ["d", "e"], ["f"]]);

        const run = WrapAhead.none();
        Expect.same("a run not begun was asked by nobody and wrapped nothing", run,
            { asked: false, shown: false, typing: false, counts: [] });
        Expect.same("a frame wraps at home what an opening asked",
            WrapAhead.still({ shown: false, typing: true }, false, true), { home: true });
        Expect.same("and the tree's alone while Agents is shown for a placing",
            WrapAhead.still({ shown: true, typing: false }, true, true), { home: false });
        Expect.same("none for an opening once home is left",
            WrapAhead.still({ shown: false, typing: true }, true, false), null);
        Expect.same("nor for a placing once Agents isn't shown",
            WrapAhead.still({ shown: true, typing: false }, false, true), null);
        run.counts.push(1);
        Expect.same("and each is its own", WrapAhead.none().counts, []);

        Expect.same("a run that wrapped nothing says nothing", WrapAhead.said([], 8, false),
            null);
        Expect.same("nor one that left before it wrapped any", WrapAhead.said([], 8, true),
            null);
        Expect.same("a run says its rows and frames", WrapAhead.said([8, 8, 4], 8, false),
            "agents wrapped 20 rows ahead in 3 frames, at most 8 a frame");
        Expect.same("one frame is said as one", WrapAhead.said([3], 8, false),
            "agents wrapped 3 rows ahead in 1 frame, at most 8 a frame");
        Expect.same("one stopped says the rest was left", WrapAhead.said([8, 8], 8, true),
            "agents wrapped 16 rows ahead in 2 frames, at most 8 a frame, the rest left as the"
            + " launcher moved on");
    }
}
