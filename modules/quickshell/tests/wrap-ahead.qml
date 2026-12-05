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

    // A launcher and Agents' rows stood in, as Agents.qml gives them to a
    // run that takes `most` rows a frame: `soon` holds the frame asked for
    // until `step` runs it, numbered as the launcher numbers its frames,
    // the tree owes each of `keys` not in `wrapped`, and at home the top
    // level each of `tops` not made, worked out only when asked for
    // (`topsAsked`). It notes each frame asked, what each wrapped, and how
    // the run ended.
    function stood(keys, tops, most) {
        const there = { shown: false, home: true, keys, tops, wrapped: [], asks: 0, frame: 100,
            waiting: null, ends: [], topsAsked: 0, throws: null, atOnce: false };
        there.run = WrapAhead.none();
        there.ways = {
            shown: () => there.shown,
            home: () => there.home,
            owed: home => [there.keys.filter(key => !there.wrapped.includes(key)), () => {
                    there.topsAsked += 1;
                    return home ? there.tops.filter(key => !there.wrapped.includes(key)) : [];
                }],
            wrap: now => now.forEach(each => each.forEach(key => {
                    if (key === there.throws)
                        throw new Error(`${key} can't be wrapped`);
                    there.wrapped.push(key);
                })),
            soon: () => {
                there.asks += 1;
                there.frame += 1;
                const at = there.frame;
                there.waiting = () => WrapAhead.frame(there.run, there.ways, most, at);
                if (there.atOnce)
                    there.step();
            },
            ended: (said, run, left) => there.ends.push({ said, left,
                reported: WrapAhead.reported(run, most, left) })
        };
        // Runs the frame asked for, as the launcher does once one is drawn;
        // false where none is.
        there.step = () => {
            const frame = there.waiting;
            there.waiting = null;
            frame?.();
            return frame !== null;
        };
        // Runs every frame asked for until none is.
        there.stepAll = () => {
            for (let at = 0; there.step(); at += 1)
                Expect.expect("the run ends", at < 100, JSON.stringify(there.run));
        };
        return there;
    }

    function wholeRuns() {
        const whole = stood(["a", "b", "c"], ["top:a", "top:b"], 2);
        WrapAhead.ask(whole.run, "typing", whole.ways);
        Expect.same("asking wraps nothing until its frame runs", whole.wrapped, []);
        whole.stepAll();
        Expect.same("a run at home wraps the tree's rows, then the top level's, a frame's count"
            + " at a time", whole.wrapped, ["a", "b", "c", "top:a", "top:b"]);
        Expect.same("and ends whole, saying each frame's count and where it ran", whole.ends,
            [{ said: "agents wrapped 5 rows ahead in 3 frames, at most 2 a frame", left: false,
                reported: "2@101 2@102 1@103 of 5 at most 2" }]);
        Expect.same("one frame asked for each", whole.asks, 3);
        Expect.same("the top level's rows read as the run begins, to count what's owed, then only"
            + " once a frame has room for them", whole.topsAsked, 3);

        const twenty = Array.from({ length: 20 }, (_, at) => `row:${at}`);
        const eights = stood(twenty, [], WrapAhead.EACH);
        WrapAhead.ask(eights.run, "typing", eights.ways);
        eights.stepAll();
        Expect.same("twenty rows are wrapped a frame's count at a time, in their order",
            [eights.run.counts, eights.wrapped], [[8, 8, 4], twenty]);
        const some = stood(twenty, [], 8);
        some.wrapped.push("row:0", "row:9", "row:19");
        WrapAhead.ask(some.run, "typing", some.ways);
        some.stepAll();
        Expect.same("and rows wrapped before are left alone", some.run.counts, [8, 8, 1]);

        // A run after one ended begins anew, its counts its own, and one
        // with nothing owed says nothing.
        whole.keys.push("d");
        WrapAhead.ask(whole.run, "typing", whole.ways);
        whole.stepAll();
        Expect.same("a run after another counts only its own", whole.ends[1],
            { said: "agents wrapped 1 row ahead in 1 frame, at most 2 a frame", left: false,
                reported: "1@104 of 1 at most 2" });
        WrapAhead.ask(whole.run, "typing", whole.ways);
        whole.stepAll();
        Expect.same("a run with nothing owed says nothing", whole.ends[2].said, null);
    }

    function leftRuns() {
        // The launcher shut, or stepped into a place, between two frames:
        // the next ends the run, wraps nothing more and says the rest was
        // left.
        const left = stood(["a", "b", "c", "d", "e"], ["top:a"], 2);
        WrapAhead.ask(left.run, "typing", left.ways);
        left.step();
        left.home = false;
        left.step();
        Expect.same("a run home is left by wraps nothing more", left.wrapped, ["a", "b"]);
        Expect.same("and says the rest was left, of how many", left.ends,
            [{ said: "agents wrapped 2 of 6 rows owed ahead in 1 frame, at most 2 a frame, the"
                + " rest left as the launcher moved on", left: true,
                reported: "2@101 of 6 at most 2 and left" }]);
        Expect.same("asking no frame after it", left.step(), false);

        // A key that reads every row between two frames leaves the next
        // none owed: the run ends whole, saying how few of those owed it
        // wrapped.
        const read = stood(["a", "b", "c", "d", "e"], [], 2);
        WrapAhead.ask(read.run, "typing", read.ways);
        read.step();
        read.wrapped.push("c", "d", "e");
        read.stepAll();
        Expect.same("a run a key read the rest of says how many it wrapped of those owed",
            read.ends, [{ said: "agents wrapped 2 of 5 rows owed ahead in 1 frame, at most 2 a"
                + " frame", left: false, reported: "2@101 of 5 at most 2" }]);

        const shown = stood(["a"], ["top:a"], 2);
        shown.home = false;
        shown.shown = true;
        WrapAhead.ask(shown.run, "shown", shown.ways);
        shown.stepAll();
        Expect.same("a run for Agents shown wraps no row of the top level's", shown.wrapped,
            ["a"]);
    }

    function askedAgain() {
        // Asked again while its frame waits, by a placing or an opening,
        // a run asks no second frame and goes on from what isn't wrapped.
        const twice = stood(["a", "b", "c"], [], 2);
        WrapAhead.ask(twice.run, "typing", twice.ways);
        twice.step();
        WrapAhead.ask(twice.run, "shown", twice.ways);
        WrapAhead.ask(twice.run, "typing", twice.ways);
        Expect.same("a run asked again mid-run asks no second frame", twice.asks, 2);
        twice.home = false;
        twice.shown = true;
        twice.stepAll();
        Expect.same("and whoever asked since keeps it going, no row wrapped twice",
            [twice.wrapped, twice.run.counts], [["a", "b", "c"], [2, 1]]);

        // A placing between frames lets a wrapped row go and brings a new
        // one: the frames go on from what isn't wrapped, the row let go
        // wrapped once more, no other twice, and none begun again from the
        // top.
        const placed = stood(["a", "b", "c", "d", "e"], [], 2);
        WrapAhead.ask(placed.run, "typing", placed.ways);
        placed.step();
        placed.wrapped.splice(placed.wrapped.indexOf("a"), 1);
        placed.keys.push("f");
        WrapAhead.ask(placed.run, "shown", placed.ways);
        placed.stepAll();
        Expect.same("a placing between frames is taken up by the frames after it",
            [placed.wrapped, placed.run.counts],
            [["b", "a", "c", "d", "e", "f"], [2, 2, 2, 1]]);
    }

    function mishaps() {
        // A row that throws ends its frame and so its run, nothing said;
        // the run asked again begins anew and asks its frame, rather than
        // waiting for ever on one that was never asked.
        const thrown = stood(["a", "b", "c"], [], 2);
        thrown.throws = "b";
        WrapAhead.ask(thrown.run, "typing", thrown.ways);
        let threw = "";
        try {
            thrown.step();
        } catch (error) {
            threw = error.message;
        }
        Expect.same("a row that throws is thrown to the launcher, which says it", threw,
            "b can't be wrapped");
        Expect.same("leaving no frame asked", [thrown.run.asked, thrown.waiting], [false, null]);
        thrown.throws = null;
        WrapAhead.ask(thrown.run, "typing", thrown.ways);
        thrown.stepAll();
        Expect.same("and the run asked again begins anew and wraps what's owed",
            [thrown.wrapped, thrown.run.counts, thrown.ends.length], [["a", "b", "c"], [2], 1]);

        // A launcher that runs what waits on a frame at once, as a shut
        // one does: every frame runs inside the ask, each row wrapped once,
        // and the run is left asking nothing, so the next ask begins one.
        const atOnce = stood(["a", "b", "c"], [], 2);
        atOnce.atOnce = true;
        WrapAhead.ask(atOnce.run, "typing", atOnce.ways);
        Expect.same("a frame run at once runs the run to its end, each row wrapped once",
            [atOnce.wrapped, atOnce.run.counts, atOnce.run.asked, atOnce.ends.length],
            [["a", "b", "c"], [2, 1], false, 1]);
        atOnce.keys.push("d");
        WrapAhead.ask(atOnce.run, "typing", atOnce.ways);
        Expect.same("and the next ask begins another", [atOnce.wrapped.length, atOnce.asks],
            [4, 3]);
    }

    function cases() {
        wholeRuns();
        leftRuns();
        askedAgain();
        mishaps();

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
        Expect.same("a frame its first list fills says whether the next holds any",
            [WrapAhead.sliced([["a", "b"], ["c"]], 2).more, WrapAhead.sliced([["a", "b"], []], 2)
                .more], [true, false]);
        Expect.same("a frame with nothing owed takes none",
            WrapAhead.sliced([[], []], 3), { now: [[], []], more: false });
        Expect.same("a count under one, or none, still takes a row, so a run always ends",
            [WrapAhead.sliced([["a", "b"]], 0), WrapAhead.sliced([["a", "b"]], undefined)],
            [{ now: [["a"]], more: true }, { now: [["a"]], more: true }]);
        let asked = 0;
        const later = () => {
            asked += 1;
            return ["z"];
        };
        Expect.same("a list after one that more than fills the frame isn't worked out",
            [WrapAhead.sliced([["a", "b", "c"], later], 2), asked],
            [{ now: [["a", "b"], []], more: true }, 0]);

        Expect.same("a run not begun was asked by nobody and wrapped nothing", WrapAhead.none(),
            { asked: false, shown: false, typing: false, owed: -1, counts: [], at: [] });
        Expect.same("a frame wraps at home what an opening asked",
            WrapAhead.still({ shown: false, typing: true }, false, true), { home: true });
        Expect.same("and the tree's alone while Agents is shown for a placing",
            WrapAhead.still({ shown: true, typing: false }, true, true), { home: false });
        Expect.same("none for an opening once home is left",
            WrapAhead.still({ shown: false, typing: true }, true, false), null);
        Expect.same("nor for a placing once Agents isn't shown",
            WrapAhead.still({ shown: true, typing: false }, false, true), null);

        const ran = (counts, owed) => ({ counts, owed, at: counts.map(() => "timer") });
        Expect.same("a run that wrapped nothing says nothing",
            [WrapAhead.said(ran([], 0), 8, false), WrapAhead.said(ran([], 9), 8, true)],
            [null, null]);
        Expect.same("a run says its rows and frames", WrapAhead.said(ran([8, 8, 4], 20), 8, false),
            "agents wrapped 20 rows ahead in 3 frames, at most 8 a frame");
        Expect.same("more than were owed at first, as a placing mid-run brings, are said plain",
            WrapAhead.said(ran([8, 3], 9), 8, false),
            "agents wrapped 11 rows ahead in 2 frames, at most 8 a frame");
        Expect.same("a frame the fallback ran is reported as the timer's",
            WrapAhead.reported(ran([8, 1], 9), 8, false), "8@timer 1@timer of 9 at most 8");
        Expect.same("a run is written in the journal where an opening asked it or it took more"
            + " than a frame, a placing's one frame not",
            [WrapAhead.written({ typing: true, counts: [1] }),
                WrapAhead.written({ typing: false, counts: [8, 2] }),
                WrapAhead.written({ typing: false, counts: [1] })], [true, true, false]);

        // A frame and the fallback beside it run a turn once between them.
        const taken = WrapAhead.turns();
        const first = WrapAhead.turned(taken);
        Expect.same("a turn asked is due once, to the frame or the fallback, whichever comes"
            + " first", [WrapAhead.due(taken, first), WrapAhead.due(taken, first)],
            [true, false]);
        const second = WrapAhead.turned(taken);
        Expect.same("a frame come for a turn after a later one was asked runs nothing",
            [WrapAhead.due(taken, first), WrapAhead.due(taken, second)], [false, true]);
    }
}
