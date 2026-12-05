// Which of Agents' rows a frame wraps ahead of the key that would pay for
// them, run in Qt's own JavaScript engine, the one the shell runs it in:
// a few a turn, each turn asked of what's owed then and run by the frame
// the launcher draws next or the fallback beside it, once between them,
// the run ended once the launcher shuts or leaves who asked, and how it's
// said once it ends. The `agents-wraps-a-few-rows-a-frame-ahead` check
// copies modules/quickshell/launcher/WrapAhead.js and tests/lib/Expect.js
// beside this file and runs it offscreen. A launcher stood in holds each
// frame asked for until the case draws it, and the fallback until the
// case fires it, so every case holds counts and orders, none a time.
import QtQuick
import "Expect.js" as Expect
import "launcher/WrapAhead.js" as WrapAhead

QtObject {
    Component.onCompleted: Expect.run(cases)

    // A launcher and Agents' rows stood in, as Agents.qml gives them to a
    // run that takes `most` rows a turn. What waits on a frame is held
    // until `step` draws one, numbered as the launcher numbers its frames,
    // and the fallback is armed or not as the run asks, run only when
    // `fire` finds it armed. The tree owes each of `keys` not in `wrapped`,
    // the closed orchestrators each of `closed`, and home alone each of
    // `tops`, the lists after the tree's worked out only when asked for
    // (`topsAsked`). A turn's share is read as Agents.qml reads it, a list
    // for the tree, the closed and home each. It notes each frame asked,
    // what each turn wrapped, and how the run ended. A key in `sticks` is
    // taken and never wrapped, as a row its wrapping leaves owed.
    function stood(keys, tops, most) {
        const there = { shown: false, home: true, keys, closed: [], tops, wrapped: [], asks: 0,
            frame: 100, framed: [], armed: false, ends: [], topsAsked: 0, throws: null,
            atOnce: false, sticks: [], keyed: false, gave: 0 };
        there.run = WrapAhead.none();
        const owes = from => from.filter(key => !there.wrapped.includes(key));
        there.ways = {
            most,
            turns: WrapAhead.turns(),
            shown: () => there.shown,
            home: () => there.home,
            keyed: () => there.keyed,
            gave: () => {
                there.gave += 1;
            },
            owed: () => ({ shown: [owes(there.keys), () => owes(there.closed)], home: [() => {
                        there.topsAsked += 1;
                        return owes(there.tops);
                    }] }),
            wrap: now => [now[0], now[1], now[2]].forEach(each => each.forEach(key => {
                    if (key === there.throws)
                        throw new Error(`${key} can't be wrapped`);
                    if (!there.sticks.includes(key))
                        there.wrapped.push(key);
                })),
            // A shut launcher runs what waits on a frame at once, given
            // nothing, as Launcher.qml's afterFrame does.
            frame: then => {
                there.asks += 1;
                if (there.atOnce)
                    then();
                else
                    there.framed.push(then);
            },
            wait: armed => {
                there.armed = armed;
            },
            felt: work => work(),
            ended: (said, run, left) => there.ends.push({ said, left,
                reported: WrapAhead.reported(run, most, left) })
        };
        // Draws a frame, as the launcher does: everything that waited on
        // one runs, given its number; false where nothing waited.
        there.step = () => {
            const waited = there.framed;
            there.framed = [];
            there.frame += waited.length > 0 ? 1 : 0;
            waited.forEach(then => then(0, there.frame));
            return waited.length > 0;
        };
        // The fallback's timer running out; false where it isn't armed.
        there.fire = () => {
            const armed = there.armed;
            if (armed)
                WrapAhead.timed(there.run, there.ways);
            return armed;
        };
        // Draws frames until nothing waits on one.
        there.stepAll = () => {
            for (let at = 0; there.step(); at += 1)
                Expect.expect("the run ends", at < 100, JSON.stringify(there.run));
        };
        return there;
    }

    function wholeRuns() {
        const whole = stood(["a", "b", "c", "d", "e"], ["top:a", "top:b"], 2);
        WrapAhead.ask(whole.run, "typing", whole.ways, "undrawn");
        Expect.same("asking wraps nothing until its frame runs", whole.wrapped, []);
        whole.stepAll();
        Expect.same("a run at home wraps the tree's rows, then the top level's, a turn's count"
            + " at a time", whole.wrapped, ["a", "b", "c", "d", "e", "top:a", "top:b"]);
        Expect.same("and ends whole, saying each turn's count and where it ran", whole.ends,
            [{ said: "agents wrapped 7 rows ahead in 4 frames, at most 2 a frame", left: false,
                reported: "2@101 2@102 2@103 1@104 of 7 at most 2 undrawn" }]);
        Expect.same("one frame asked for each", whole.asks, 4);
        Expect.same("the top level's rows read as the run begins, to count what's owed, then only"
            + " by a turn with room for them: not the second, which the tree's rows more than"
            + " fill", whole.topsAsked, 3);

        const twenty = Array.from({ length: 20 }, (_, at) => `row:${at}`);
        const eights = stood(twenty, [], WrapAhead.EACH);
        WrapAhead.ask(eights.run, "typing", eights.ways, "undrawn");
        eights.stepAll();
        Expect.same("twenty rows are wrapped a turn's count at a time, in their order",
            [eights.run.counts, eights.wrapped], [[8, 8, 4], twenty]);
        const some = stood(twenty, [], 8);
        some.wrapped.push("row:0", "row:9", "row:19");
        WrapAhead.ask(some.run, "typing", some.ways, "undrawn");
        some.stepAll();
        Expect.same("and rows wrapped before are left alone", some.run.counts, [8, 8, 1]);

        // A run after one ended begins anew, its counts its own, and one
        // with nothing owed says nothing.
        whole.keys.push("f");
        WrapAhead.ask(whole.run, "typing", whole.ways, "undrawn");
        whole.stepAll();
        Expect.same("a run after another counts only its own", whole.ends[1],
            { said: "agents wrapped 1 row ahead in 1 frame, at most 2 a frame", left: false,
                reported: "1@105 of 1 at most 2 undrawn" });
        WrapAhead.ask(whole.run, "typing", whole.ways, "undrawn");
        whole.stepAll();
        Expect.same("a run with nothing owed says nothing, and tells a case it wrapped none",
            [whole.ends[2].said, whole.ends[2].reported],
            [null, "none of 0 at most 2 undrawn"]);
    }

    function leftRuns() {
        // The launcher shut, or stepped into a place, between two turns:
        // the next ends the run, wraps nothing more and says the rest was
        // left.
        const left = stood(["a", "b", "c", "d", "e"], ["top:a"], 2);
        WrapAhead.ask(left.run, "typing", left.ways, "undrawn");
        left.step();
        left.home = false;
        left.step();
        Expect.same("a run home is left by wraps nothing more", left.wrapped, ["a", "b"]);
        Expect.same("and says the rest was left, of how many", left.ends,
            [{ said: "agents wrapped 2 of 6 rows owed ahead in 1 frame, at most 2 a frame, the"
                + " rest left as the launcher moved on", left: true,
                reported: "2@101 of 6 at most 2 undrawn and left" }]);
        Expect.same("asking no frame after it, the fallback stopped",
            [left.step(), left.armed], [false, false]);

        // An opening left before its run's first turn counted anything
        // says so to a case, owing none.
        const gone = stood(["a"], [], 2);
        WrapAhead.ask(gone.run, "typing", gone.ways, "undrawn");
        gone.home = false;
        gone.stepAll();
        Expect.same("a run left before its first turn tells a case it wrapped none of none",
            gone.ends.map(end => end.reported), ["none of 0 at most 2 undrawn and left"]);

        // A key that reads every row between two turns leaves the next
        // none owed: the run ends whole, saying how few of those owed it
        // wrapped.
        const read = stood(["a", "b", "c", "d", "e"], [], 2);
        WrapAhead.ask(read.run, "typing", read.ways, "undrawn");
        read.step();
        read.wrapped.push("c", "d", "e");
        read.stepAll();
        Expect.same("a run a key read the rest of says how many it wrapped of those owed",
            read.ends, [{ said: "agents wrapped 2 of 5 rows owed ahead in 1 frame, at most 2 a"
                + " frame", left: false, reported: "2@101 of 5 at most 2 undrawn" }]);

        // While Agents is shown and home isn't, its tree's rows and the
        // closed orchestrators' are wrapped, which the rows shown read, and
        // the top level's aren't, which only home's typing finds.
        const shown = stood(["a"], ["top:a"], 2);
        shown.closed = ["shut:a"];
        shown.home = false;
        shown.shown = true;
        WrapAhead.ask(shown.run, "shown", shown.ways, "");
        shown.stepAll();
        Expect.same("a run for Agents shown wraps the tree's rows and the closed orchestrators',"
            + " no row of the top level's", shown.wrapped, ["a", "shut:a"]);
    }

    function askedAgain() {
        // Asked again while its turn waits, by a placing or an opening,
        // a run asks no second frame and goes on from what isn't wrapped.
        const twice = stood(["a", "b", "c"], [], 2);
        WrapAhead.ask(twice.run, "typing", twice.ways, "undrawn");
        twice.step();
        WrapAhead.ask(twice.run, "shown", twice.ways, "");
        WrapAhead.ask(twice.run, "typing", twice.ways, "undrawn");
        Expect.same("a run asked again mid-run asks no second frame", twice.asks, 2);
        twice.home = false;
        twice.shown = true;
        twice.stepAll();
        Expect.same("and whoever asked since keeps it going, no row wrapped twice",
            [twice.wrapped, twice.run.counts], [["a", "b", "c"], [2, 1]]);

        // A placing between turns lets a wrapped row go and brings a new
        // one: the turns go on from what isn't wrapped, the row let go
        // wrapped once more, no other twice, and none begun again from the
        // top.
        const placed = stood(["a", "b", "c", "d", "e"], [], 2);
        WrapAhead.ask(placed.run, "typing", placed.ways, "undrawn");
        placed.step();
        placed.wrapped.splice(placed.wrapped.indexOf("a"), 1);
        placed.keys.push("f");
        WrapAhead.ask(placed.run, "shown", placed.ways, "");
        placed.stepAll();
        Expect.same("a placing between turns is taken up by the turns after it",
            [placed.wrapped, placed.run.counts],
            [["b", "a", "c", "d", "e", "f"], [2, 2, 2, 1]]);
    }

    function keyedRuns() {
        // A key just heard has its frames to itself at home: the run
        // takes nothing, counts nothing and asks its next turn of the
        // fallback alone, no frame, though its opening's own frame was
        // the one it waited on; in the quiet after it goes on, and says
        // how many turns it gave, having told the first as it gave it.
        const keyed = stood(["a", "b", "c"], ["top:a"], 2);
        WrapAhead.ask(keyed.run, "typing", keyed.ways, "undrawn");
        keyed.keyed = true;
        const left = [keyed.step(), keyed.fire(), keyed.fire(), keyed.step()];
        Expect.same("a turn at home under a key just heard wraps nothing and asks the fallback"
            + " alone for the next",
            [left, keyed.wrapped, keyed.topsAsked, keyed.run.owed, keyed.armed, keyed.asks],
            [[true, true, true, false], [], 0, -1, true, 1]);
        Expect.same("telling the first turn it gave, once", keyed.gave, 1);
        // Asked again while it waits out a key, as a placing asks once
        // something is typed, the run is the same run: nothing of it is
        // begun again, and no second turn is asked.
        WrapAhead.ask(keyed.run, "shown", keyed.ways, "");
        Expect.same("a run asked while it gives way to a key begins nothing again",
            [keyed.run.yielded, keyed.run.opening, keyed.run.typing, keyed.asks],
            [3, "undrawn", true, 1]);
        keyed.keyed = false;
        keyed.fire();
        keyed.stepAll();
        Expect.same("and the run goes on in the quiet after, saying the turns it gave",
            [keyed.wrapped, keyed.ends.map(end => [end.said, end.reported])],
            [["a", "b", "c", "top:a"], [["agents wrapped 4 rows ahead in 2 turns, 1 with no frame"
                        + " drawn, at most 2 a turn, 3 more given to keys",
                        "2@timer 2@102 of 4 at most 2 undrawn past 3 given to keys"]]]);

        // The arrow Joel holds lands on a run already turning: its first
        // share wrapped, every turn under the key wraps nothing, and the
        // run takes the rest once the key is quiet.
        const late = stood(["a", "b", "c", "d", "e"], [], 2);
        WrapAhead.ask(late.run, "typing", late.ways, "undrawn");
        late.step();
        const before = late.wrapped.slice();
        late.keyed = true;
        late.step();
        late.fire();
        late.fire();
        const under = late.wrapped.slice();
        late.keyed = false;
        late.fire();
        late.stepAll();
        Expect.same("a key come once a run has wrapped a share is given every turn under it",
            [before, under, late.wrapped, late.gave,
                late.ends.map(end => end.reported.split(" undrawn")[1])],
            [["a", "b"], ["a", "b"], ["a", "b", "c", "d", "e"], 1, [" past 3 given to keys"]]);

        // An arrow held longer than a run's bound of turns leaves the run
        // whole: a turn given to a key is none of those the bound counts.
        const held = stood(["a", "b"], [], 2);
        WrapAhead.ask(held.run, "typing", held.ways, "drawn");
        held.keyed = true;
        held.step();
        for (let turn = 0; turn < 3 * WrapAhead.bound(2, 2); turn += 1)
            held.fire();
        held.keyed = false;
        held.fire();
        Expect.same("turns given to keys count nothing against a run's bound",
            [held.wrapped, held.ends.map(end => end.left), held.asks], [["a", "b"], [false], 1]);

        // One that gave turns to keys and whose rows then stay owed stops
        // after as many turns of its own as any other: those it gave are
        // none of the turns it says it stopped after.
        const jammed = stood(["a", "b", "c"], [], 2);
        jammed.sticks = ["a", "b"];
        WrapAhead.ask(jammed.run, "typing", jammed.ways, "undrawn");
        jammed.keyed = true;
        jammed.step();
        jammed.fire();
        jammed.keyed = false;
        jammed.fire();
        jammed.stepAll();
        Expect.same("a run stuck after turns it gave to keys says the turns it took alone",
            jammed.ends.map(end => [end.said, end.reported.split(" undrawn")[1]]),
            [["agents stopped wrapping ahead after 13 turns for 3 rows owed, some still owed"
                    + " however often they were wrapped", " past 2 given to keys and stuck"]]);

        // Which key a turn gives way to, as Agents.qml asks of the
        // launcher's clock: one within the quiet, and none from before a
        // case held the quiet open, nor where no key was heard yet.
        Expect.same("a turn gives way to a key within the quiet, heard since it was held open",
            [WrapAhead.justHeard(1000, 800, 250, -Infinity),
                WrapAhead.justHeard(1000, 750, 250, -Infinity),
                WrapAhead.justHeard(1000, 800, 3600000, 900),
                WrapAhead.justHeard(1000, 900, 3600000, 900),
                WrapAhead.justHeard(1000, -Infinity, 250, -Infinity),
                WrapAhead.justHeard(1000, undefined, 250, -Infinity)],
            [true, false, false, true, false, false]);
        // The shell's own quiet counts from no reading, and is said so; one
        // counting from any reading, a late one too, is said as held open.
        Expect.same("a quiet says its length and whether it counts any key or those since",
            [WrapAhead.quietOf(250, -Infinity), WrapAhead.quietOf(3600000, 900),
                WrapAhead.quietOf(250, Infinity)],
            ["250 ms of any key", "3600000 ms of keys since", "250 ms of keys since"]);
        // A held key repeats after the keyboard's delay, which the check
        // hands this file last: a quiet no longer than it would let a run
        // take turns between an arrow's press and its first repeat.
        const delay = Number(Qt.application.arguments[Qt.application.arguments.length - 1]);
        Expect.expect("the keyboard's repeat delay is handed this file last, after --", delay > 0,
            JSON.stringify(Qt.application.arguments));
        Expect.same("the quiet outlasts the wait before a held key repeats",
            [delay > 0, WrapAhead.QUIET > delay], [true, true]);

        // Agents' rows on screen are rows Joel reads, so a run there
        // goes on under his keys.
        const seen = stood(["a", "b", "c"], [], 2);
        seen.home = false;
        seen.shown = true;
        seen.keyed = true;
        WrapAhead.ask(seen.run, "shown", seen.ways, "");
        seen.stepAll();
        Expect.same("a run while Agents is shown gives no turn to a key",
            [seen.wrapped, seen.run.yielded], [["a", "b", "c"], 0]);

        // Something typed at home, Agents' rows are seen there too, and
        // seen wins: the rows Joel arrows through are wrapped under his
        // keys.
        const both = stood(["a", "b", "c"], ["top:a"], 2);
        both.shown = true;
        both.keyed = true;
        WrapAhead.ask(both.run, "typing", both.ways, "drawn");
        WrapAhead.ask(both.run, "shown", both.ways, "");
        both.stepAll();
        Expect.same("nor does a run at home whose rows are seen there",
            [both.wrapped, both.run.yielded, both.gave], [["a", "b", "c", "top:a"], 0, 0]);

        // A launcher shut under a held key ends the run as any does.
        const shut = stood(["a"], [], 2);
        WrapAhead.ask(shut.run, "typing", shut.ways, "drawn");
        shut.keyed = true;
        shut.step();
        shut.home = false;
        shut.fire();
        Expect.same("a run that gave turns to keys ends once home is gone",
            [shut.ends.map(end => end.reported), shut.armed],
            [["none of 0 at most 2 drawn past 1 given to keys and left"], false]);
    }

    function fallbacks() {
        // Niri sends no frame to a surface it needn't draw: every turn of
        // a placing's run is then the fallback's, the run ends as it would
        // by frames, and the frames that come at last run nothing.
        const twenty = Array.from({ length: 20 }, (_, at) => `row:${at}`);
        const held = stood(twenty, [], 8);
        held.shown = true;
        WrapAhead.ask(held.run, "shown", held.ways, "");
        Expect.same("a placing's run arms the fallback beside its first frame", held.armed, true);
        const fired = [held.fire(), held.fire(), held.fire(), held.fire()];
        Expect.same("with no frame drawn the fallback runs every turn, and is stopped once the"
            + " run ends", [fired, held.wrapped.length, held.armed],
            [[true, true, true, false], 20, false]);
        Expect.same("the run saying which turns no frame was drawn for", held.ends,
            [{ said: "agents wrapped 20 rows ahead in 3 turns, 3 with no frame drawn, at most 8 a"
                + " turn", left: false,
                reported: "8@timer 8@timer 4@timer of 20 at most 8 placed" }]);
        Expect.same("the frames asked for, drawn at last, wrap nothing and ask nothing",
            [held.step(), held.wrapped.length, held.ends.length, held.framed.length],
            [true, 20, 1, 0]);

        // A frame drawn runs its turn and stops the fallback beside it, so
        // a turn is run once between them, and the next arms it again.
        // Enough rows that a turn is left after the frame's: a frame that
        // ran the fallback's turn again would take two shares.
        const more = Array.from({ length: 28 }, (_, at) => `row:${at}`);
        const both = stood(more, [], 8);
        both.shown = true;
        WrapAhead.ask(both.run, "shown", both.ways, "");
        both.step();
        Expect.same("a frame drawn runs its turn, the next turn's fallback armed",
            [both.run.counts, both.armed], [[8], true]);
        both.fire();
        both.step();
        Expect.same("a turn the fallback ran isn't run again by its frame, which runs nothing;"
            + " the turn after is that frame's, and one more is asked",
            [both.run.counts, both.run.at, both.ends.length, both.framed.length],
            [[8, 8, 8], [101, "timer", 102], 0, 1]);
        both.stepAll();
        Expect.same("and the run says the turn no frame was drawn for", both.ends,
            [{ said: "agents wrapped 28 rows ahead in 4 turns, 1 with no frame drawn, at most 8 a"
                + " turn", left: false,
                reported: "8@101 8@timer 8@102 4@103 of 28 at most 8 placed" }]);

        // A kept opening fills once its first frame is drawn, so home is on
        // screen as its run is asked, and the frame after the fill is one
        // niri may not send: its first turn has the fallback beside it.
        const kept = stood(twenty, [], 8);
        WrapAhead.ask(kept.run, "typing", kept.ways, "drawn");
        Expect.same("an opening drawn already arms the fallback beside its first frame, which"
            + " runs that turn where no frame comes",
            [kept.armed, kept.fire(), kept.run.counts, kept.run.at],
            [true, true, [8], ["timer"]]);
        kept.fire();
        kept.fire();
        Expect.same("its run said as an opening's that was drawn", kept.ends[0].reported,
            "8@timer 8@timer 4@timer of 20 at most 8 drawn");

        // The first turn of a run asked by an opening not yet drawn waits
        // on the opening's own frame alone, so a slow opening wraps no row
        // before home is drawn; every turn after it has the fallback
        // beside it.
        const opened = stood(twenty, [], 8);
        WrapAhead.ask(opened.run, "typing", opened.ways, "undrawn");
        Expect.same("an opening not yet drawn arms no fallback beside its first frame, so none"
            + " runs before it", [opened.armed, opened.fire(), opened.wrapped.length],
            [false, false, 0]);
        opened.step();
        Expect.same("and arms it beside every frame after", [opened.run.counts, opened.armed],
            [[8], true]);
        Expect.same("a placing's ask while an opening's first turn waits arms none either",
            (() => {
                const first = stood(twenty, [], 8);
                first.shown = true;
                WrapAhead.ask(first.run, "typing", first.ways, "undrawn");
                WrapAhead.ask(first.run, "shown", first.ways, "");
                return first.armed;
            })(), false);
    }

    function mishaps() {
        // A row that throws ends its turn and so its run, nothing said;
        // the run asked again begins anew and asks its frame, rather than
        // waiting for ever on one that was never asked.
        const thrown = stood(["a", "b", "c"], [], 2);
        thrown.throws = "b";
        thrown.shown = true;
        WrapAhead.ask(thrown.run, "shown", thrown.ways, "");
        Expect.same("a placing's turn has the fallback beside it", thrown.armed, true);
        let threw = "";
        try {
            thrown.step();
        } catch (error) {
            threw = error.message;
        }
        Expect.same("a row that throws is thrown to the launcher, which says it", threw,
            "b can't be wrapped");
        Expect.same("leaving no turn asked, no frame waited on and no fallback armed",
            [thrown.run.asked, thrown.framed.length, thrown.armed], [false, 0, false]);
        thrown.throws = null;
        WrapAhead.ask(thrown.run, "shown", thrown.ways, "");
        thrown.stepAll();
        Expect.same("and the run asked again begins anew and wraps what's owed",
            [thrown.wrapped, thrown.run.counts, thrown.ends.length], [["a", "b", "c"], [2], 1]);

        // A launcher that runs what waits on a frame at once, given no
        // frame, as a shut one does: every turn runs inside the ask, each
        // row wrapped once and said as run in no frame, and the run is left
        // asking nothing, so the next ask begins one.
        const atOnce = stood(["a", "b", "c"], [], 2);
        atOnce.atOnce = true;
        WrapAhead.ask(atOnce.run, "typing", atOnce.ways, "undrawn");
        Expect.same("a frame run at once runs the run to its end, each row wrapped once",
            [atOnce.wrapped, atOnce.run.counts, atOnce.run.asked, atOnce.armed],
            [["a", "b", "c"], [2, 1], false, false]);
        Expect.same("its turns said as run with no frame drawn", atOnce.ends,
            [{ said: "agents wrapped 3 rows ahead in 2 turns, 2 with no frame drawn, at most 2 a"
                + " turn", left: false, reported: "2@? 1@? of 3 at most 2 undrawn" }]);
        atOnce.keys.push("d");
        WrapAhead.ask(atOnce.run, "typing", atOnce.ways, "undrawn");
        Expect.same("and the next ask begins another", [atOnce.wrapped.length, atOnce.asks],
            [4, 3]);

        // Rows a turn takes and their wrapping leaves owed are taken again
        // every turn: the run stops past its bound, said so, rather than
        // turning for as long as home stands.
        const stuck = stood(["a", "b", "c"], [], 2);
        stuck.sticks = ["a", "b"];
        WrapAhead.ask(stuck.run, "typing", stuck.ways, "undrawn");
        stuck.stepAll();
        Expect.same("a run whose rows stay owed stops past its bound, wrapping nothing more",
            [stuck.run.counts.length, stuck.wrapped, stuck.ends.length, stuck.ends[0].left],
            [WrapAhead.bound(3, 2), [], 1, "stuck"]);
        Expect.same("and says that it stopped, and after how many turns",
            [stuck.ends[0].said, stuck.ends[0].reported.endsWith(" undrawn and stuck")],
            ["agents stopped wrapping ahead after 13 turns for 3 rows owed, some still owed"
                + " however often they were wrapped", true]);
        Expect.same("asking no frame after it, the fallback stopped",
            [stuck.step(), stuck.armed], [false, false]);
    }

    function cases() {
        wholeRuns();
        leftRuns();
        askedAgain();
        keyedRuns();
        fallbacks();
        mishaps();

        Expect.same("what's owed leaves out what's done, a fold after every session",
            WrapAhead.owed(["fold", "a", "b", "kept", "other", "c"], key => key === "kept",
                key => key === "fold" || key === "other"), ["a", "b", "c", "fold", "other"]);
        Expect.same("nothing owed is none", WrapAhead.owed(["a"], () => true, () => false), []);

        Expect.same("a turn takes its count from the lists in their order",
            WrapAhead.sliced([["a", "b"], ["c", "d"], ["e"]], 3),
            { now: [["a", "b"], ["c"], []], more: true });
        Expect.same("the turn that takes the last says none is left",
            WrapAhead.sliced([["a", "b"], [], ["e"]], 3),
            { now: [["a", "b"], [], ["e"]], more: false });
        Expect.same("a turn its first list fills says whether the next holds any",
            [WrapAhead.sliced([["a", "b"], ["c"]], 2).more, WrapAhead.sliced([["a", "b"], []], 2)
                .more], [true, false]);
        Expect.same("a turn with nothing owed takes none",
            WrapAhead.sliced([[], []], 3), { now: [[], []], more: false });
        Expect.same("a count under one, or none, still takes a row, so a run always ends",
            [WrapAhead.sliced([["a", "b"]], 0), WrapAhead.sliced([["a", "b"]], undefined)],
            [{ now: [["a"]], more: true }, { now: [["a"]], more: true }]);
        let asked = 0;
        const later = () => {
            asked += 1;
            return ["z"];
        };
        Expect.same("a list after one that more than fills the turn isn't worked out",
            [WrapAhead.sliced([["a", "b", "c"], later], 2), asked],
            [{ now: [["a", "b"], []], more: true }, 0]);

        Expect.same("a run not begun was asked by nobody and wrapped nothing", WrapAhead.none(),
            { asked: false, shown: false, typing: false, opening: "", turns: 0, owed: -1,
                yielded: 0, counts: [], at: [] });
        Expect.same("a kept opening filled once its frame was drawn is drawn; one made whole,"
            + " or filled before its frame, is not yet",
            ["frame", "presented", "unpresented", "", "key", "click", "share", undefined]
                .map(by => WrapAhead.opened(by)),
            ["drawn", "drawn", "drawn", "undrawn", "undrawn", "undrawn", "undrawn", "undrawn"]);
        const here = WrapAhead.addressed([{ address: "A1" }, { address: 7 }, {}, null,
            { address: "constructor" }]);
        Expect.same("a session is held by its address only where that's a string, and by no"
            + " name every object has",
            [Object.keys(here), "7" in here, "undefined" in here, "toString" in here],
            [["A1", "constructor"], false, false, false]);
        Expect.same("a run may take twice the turns its rows need and a few more",
            [WrapAhead.bound(20, 8), WrapAhead.bound(3, 2), WrapAhead.bound(0, 0)], [14, 12, 8]);
        Expect.same("a turn wraps at home what an opening asked",
            WrapAhead.still({ shown: false, typing: true }, false, true),
            { home: true, seen: false });
        Expect.same("and the tree's alone while Agents is shown for a placing",
            WrapAhead.still({ shown: true, typing: false }, true, true),
            { home: false, seen: true });
        Expect.same("none for an opening once home is left",
            WrapAhead.still({ shown: false, typing: true }, true, false), null);
        Expect.same("nor for a placing once Agents isn't shown",
            WrapAhead.still({ shown: true, typing: false }, false, true), null);

        const ran = (counts, owed) => ({ counts, owed, at: counts.map((_, nth) => 101 + nth) });
        Expect.same("a run that wrapped nothing says nothing",
            [WrapAhead.said(ran([], 0), 8, false), WrapAhead.said(ran([], 9), 8, true)],
            [null, null]);
        Expect.same("a run says its rows and frames", WrapAhead.said(ran([8, 8, 4], 20), 8, false),
            "agents wrapped 20 rows ahead in 3 frames, at most 8 a frame");
        Expect.same("more than were owed at first, as a placing mid-run brings, are said plain",
            WrapAhead.said(ran([8, 3], 9), 8, false),
            "agents wrapped 11 rows ahead in 2 frames, at most 8 a frame");
        Expect.same("a run is written in the journal where an opening asked it or it took more"
            + " than a turn, a placing's one turn not",
            [WrapAhead.written({ opening: "drawn", counts: [1] }),
                WrapAhead.written({ opening: "", counts: [8, 2] }),
                WrapAhead.written({ opening: "", counts: [1] })], [true, true, false]);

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
