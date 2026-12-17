// Where the margin's cat sits and how big it's drawn, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-margin-cat-sits-above-its-column` check copies
// modules/margin-cat's scripts beside this file, with the theme's drawings
// (MarginCatDrawings.js), and runs
// `qml -platform offscreen margin-cat.qml`. What it plays, and when, is
// margin-cat-scenes.qml's.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings
import "MarginCatPaths.js" as Paths
import "MarginCatPosed.js" as Posed
import "MarginCatWays.js" as Ways
import "Seated.js" as Seated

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
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        // A screen 1,000 across, with nothing in its corner, and a cat 8
        // square standing a cell of 1 clear of its column's border.
        const at = (column, more) => Object.assign({
            column, across: 1000, corner: null, wide: 8, tall: 8, air: 1
        }, more ?? {});
        const column = (left, top, width) => ({ left, top, width });

        expect("with nothing focused it's nowhere", MarginCat.sits(at(null)), null);
        expect("it sits a cell above its column's top edge, over its middle",
            MarginCat.sits(at(column(100, 12, 400))), { x: 296, y: 3 });
        expect("fullscreen leaves no gap, so it's gone",
            MarginCat.sits(at(column(0, 0, 1000))), null);
        expect("a gap shallower than it is holds it nowhere",
            MarginCat.sits(at(column(100, 6, 400))), null);
        // The border under its feet is near its hue in both looks (1.19:1 and
        // 1.94:1), so with no air between them it melts into it.
        expect("a gap with no room for the air under it holds it nowhere",
            MarginCat.sits(at(column(100, 8, 400))), null);
        // niri tells a window taken into a column there for a moment, the row over it not
        // shrunk yet, and she rode that word down to the floor (a pictured run, 2026-12-17).
        expect("a column told at the screen's foot, or under it, holds it nowhere",
            [600, 640].map(top => MarginCat.sits(at(column(100, top, 400), { down: 600 }))),
            [null, null]);
        expect("and one a pixel over the foot is sat on as any",
            MarginCat.sits(at(column(100, 599, 400), { down: 600 })), { x: 296, y: 590 });
        expect("a column half off the screen has it over the half that's seen",
            MarginCat.sits(at(column(-200, 12, 400))), { x: 96, y: 3 });
        expect("and never past the screen's edge",
            MarginCat.sits(at(column(996, 12, 400))), { x: 992, y: 3 });
        // The corner's things stand from 900 across, in a gap 12 deep
        // (MarginCatLetters.js's corner, whose cases are
        // margin-cat-letters.qml's).
        const corner = { from: 900, below: 12 };
        expect("its room ends before the corner: a seat that would reach it is just short",
            MarginCat.sits(at(column(800, 12, 200), { corner })), { x: 892, y: 3 });
        expect("a corner far off leaves it over its column",
            MarginCat.sits(at(column(0, 12, 200), { corner })), { x: 96, y: 3 });
        expect("on a window under the gap the corner is nothing to it",
            MarginCat.sits(at(column(800, 300, 200), { corner })), { x: 896, y: 291 });
        expect("a column all under the corner has it at its near end, never off it",
            MarginCat.sits(at(column(950, 12, 40), { corner })), { x: 950, y: 3 });

        // Its drawing is finer than its steps (Joel, 2026-12-14: "higher
        // fidelity pixel art"): 32 pixels across its 16 cells, each a whole
        // number of the screen's, and big enough on his laptop to be seen
        // as a pixel: at one of the screen's each, she stood two and a
        // half millimetres tall there and read as a smudge (the same day:
        // "I want the kitty to look cuter, and details to be better").
        expect("its drawing is twice as fine as its steps, 32 pixels across",
            [MarginCat.FINE, MarginCat.CELLS * MarginCat.FINE], [2, 32]);
        expect("in the gap of 32 each is two of the screen's pixels at 2, and one at 1.5",
            [MarginCat.pixel(32, 2), MarginCat.pixel(32, 1.5)], [2, 1]);
        expect("so it steps by cells of two of its own pixels, whole on both",
            [MarginCat.cell(32, 2), MarginCat.cell(32, 1.5)], [4, 2]);
        // A good portion of the margin and not all of it: sitting, her
        // ears reach seven eighths of the gap, the rest left over them.
        const sat = Drawings.poses.sitting;
        const earsAt = sat.findIndex(row => /[^.]/.test(row));
        expect("sitting she takes seven eighths of the gap, never all of it",
            [sat.length, (sat.length - earsAt) / sat.length, MarginCat.STANDS], [32, 7 / 8, 7 / 8]);
        expect("a wider gap draws it bigger, in whole pixels still",
            [MarginCat.pixel(48, 1.5), MarginCat.pixel(48, 2)], [2, 3]);
        expect("a gap too small still draws it",
            [MarginCat.pixel(24, 1), MarginCat.pixel(4, 1)], [1, 1]);
        // More room round the windows gives it air to stand in (Joel,
        // 2026-12-14: "larger margins and in-between window padding to give
        // my kitty some more room").
        expect("it stands a cell clear of the border where the gap has the room",
            [MarginCat.air(24, 16, 4 / 3), MarginCat.air(24, 12, 1)], [4 / 3, 1]);
        expect("and on it where it's as tall as the gap, as at a scale of 1",
            [MarginCat.air(24, 24, 2), MarginCat.air(12, 24, 2)], [0, 0]);

        walks(expect);
        ways(expect);

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // A walk of 100 cells of 1 to the right, thinking 200 ms: it turns,
    // thinks, crouches back, walks easing in over its first stride and out
    // over its last, its strides stepped by the ground it covers, onto its
    // seat and no further, and crouches as it stops (Joel, 2026-11-14 17:19:
    // "i never want the kitty to skid into place, i always want to see its
    // paws moving when it is walking or running").
    function walks(expect) {
        const cat = more => Object.assign({ cell: 1, ratio: 1, wide: 8, tall: 8, air: 1 }, more);
        const on = x => ({ x, y: 0 });
        const going = Paths.walk(on(100), on(200), cat({ pause: 200 }));
        const at = t => Paths.frame(going, t);
        const beats = going.beats.map(beat => beat.name);
        expect("its beats, in order", beats,
            ["turns", "thinks", "crouches", "goes", "lands"]);
        const begins = name => going.beats.find(beat => beat.name === name).begins;
        const ends = name => going.beats.find(beat => beat.name === name).ends;
        expect("it turns its head the way it's going first, standing where it sat",
            [at(0).pose, at(0).x, at(0).facing], ["walkingB", 100, 1]);
        expect("it thinks a moment, still",
            [at(begins("thinks") + 100).beat, at(begins("thinks") + 100).x], ["thinks", 100]);
        expect("it thinks as long as it was given", ends("thinks") - begins("thinks"), 200);
        expect("it draws back a cell, crouched, before it sets off",
            [at(ends("crouches") - 1e-6).pose, Math.round(at(ends("crouches") - 1e-6).x)],
            ["pouncing", 99]);

        // Its walk, sampled each frame at 60 Hz.
        const frames = [];
        for (let t = begins("goes"); t < ends("goes"); t += 1000 / 60)
            frames.push(at(t));
        const xs = frames.map(frame => frame.x);
        expect("it only moves forward as it walks",
            xs.every((x, i) => i === 0 || x >= xs[i - 1]), true);
        // How far it goes in each tenth of a second wholly past its first
        // stride and short of its last.
        const tenths = xs.slice(6).map((x, i) => [xs[i], x]).filter(([from, to]) =>
            from >= 99 + going.stride && to <= 200 - going.stride).map(([from, to]) => to - from);
        expect("it eases in over its first stride, from a standstill", xs[1] - xs[0] < 1, true);
        expect("then goes at an even pace, never faster midway",
            Math.max(...tenths) - Math.min(...tenths) <= 2, true);
        expect("and eases out over its last", xs[xs.length - 1] - xs[xs.length - 2] < 1, true);
        // Each pair of legs apart two strides and gathered two, the hind pair
        // a stride behind (RSCH-20261113-24R2QV's rule 4), from the one a
        // pair on from its stand, stride B (WCJQSG b1034f36).
        const walk = ["walkingA", "walkingC", "walkingB", "walkingD"];
        const first = walk.indexOf("walkingB") + 1;
        expect("in its four strides, in turn, from D",
            frames.filter((frame, i) => i === 0 || frame.pose !== frames[i - 1].pose)
                .slice(0, 5).map(frame => frame.pose), [walk[3], ...walk]);
        expect("each stride a stretch of ground, never a frame's time",
            frames.every(frame => frame.pose === walk[
                (Math.floor((frame.x - 99) / going.stride) + first) % walk.length]), true);
        // A stride each 40 ms, A's from 40 and again from 200: stopping on
        // A, it steps on to C when A's been seen a SHOWN, to the ms; when it
        // hasn't, it steps into A early enough, at 199 for a walk to 232,
        // if D's been seen as long by then, or else stops on D, though not
        // on the lap before; it counts none of A's time from before its
        // strides began.
        const strideAt = (t, more) => Posed.striding(walk, Object.assign({
            stand: "walkingB", shown: 33, since: 0, joins: false,
            count: time => Math.floor(time / 40) }, more), t);
        expect("a walk starts a pair on from its stand, and stops at most a pair off it",
            [strideAt(0, { last: 235 }), strideAt(40, { last: 235 }),
                strideAt(220, { last: 235 }), strideAt(235, { last: 235 }),
                strideAt(300, { last: 235 }), strideAt(205, { last: 210 }),
                strideAt(210, { last: 210 }), strideAt(235, { last: 235, joins: true }),
                strideAt(275, { last: 275 }), strideAt(233, { last: 233 }),
                strideAt(232, { last: 232 }), strideAt(50, { last: 210 }),
                strideAt(232, { last: 232, since: 205 }), strideAt(199, { last: 232 }),
                strideAt(198, { last: 232 })],
            ["walkingD", "walkingA", "walkingA", "walkingC", "walkingC", "walkingD",
                "walkingD", "walkingA", "walkingC", "walkingC", "walkingC", "walkingA",
                "walkingD", "walkingA", "walkingD"]);
        // Set off from A, as from a walk begun again, it still stops into B:
        // ending on A it steps on to C, and ending on B it stays there.
        // Set off from D into A, too briefly to step on, it holds D, as it
        // does A when it set off in A and has yet to step.
        const setOff = (t, stand, more) => strideAt(t, Object.assign({ stand,
            stops: "walkingB" }, more));
        expect("set off from another stride, it's never both pairs off the one it stops into",
            [setOff(155, "walkingA", { last: 155 }), setOff(75, "walkingA", { last: 75 }),
                setOff(10, "walkingD", { last: 20 }), setOff(25, "walkingD", { last: 20 }),
                setOff(10, "walkingA", { last: 20, count: () => -1 }),
                setOff(20, "walkingA", { last: 20, count: () => -1 })],
            ["walkingC", "walkingB", "walkingD", "walkingD", "walkingA", "walkingC"]);
        const changes = frames.filter((frame, i) => i > 0 && frame.pose !== frames[i - 1].pose);
        expect("as many strides as its way holds, the last ending as it stops",
            changes.length, Math.ceil((200 - 99) / going.stride) - 1);
        expect("it walks onto its seat, never past it", Math.max(...xs) <= 200, true);
        const lastStride = frames.filter((frame, i) => i > 0 && frame.pose !== frames[i - 1].pose)
            .pop();
        expect("and in its last drawing goes no more than a stride and a cell",
            200 - lastStride.x <= going.stride + 1, true);
        expect("and crouches as it stops, where it'll sit",
            [at(begins("lands")).pose, at(begins("lands")).x], ["pouncing", 200]);
        expect("then sits, done", [at(going.ends).done, at(going.ends).x, at(going.ends).pose],
            [true, 200, null]);
        // Its eases cost time rather than quicken its pace (VKCF3Z d1d1ead2),
        // so a walk's pace is told between them.
        const eased = beat => (beat.ends - beat.begins) / (1 + beat.ramps[0] + beat.ramps[1]);
        // One of two gaits and nothing between, by all the ground it walks (Joel, 2026-12-15:
        // "consistent animation speeds, particularly when traveling over distances").
        const paceOf = cells => {
            const went = Paths.walk(on(100), on(99 + cells), cat({ pause: 0 }));
            return Math.round(cells / eased(went.beats.find(beat => beat.name === "goes")) * 1000);
        };
        expect("up to five of her lengths she ambles, 30 cells a second, and past it trots at 60",
            [16, 48, 80, 81, 160].map(paceOf), [30, 30, 30, 60, 60]);

        const back = Paths.walk(on(200), on(100), cat({ pause: 0 }));
        expect("back the other way it faces left", back.facing, -1);
        expect("drawing back to the right",
            Math.round(Paths.frame(back, back.beats[1].ends - 1e-6).x), 201);
        expect("with no thought it doesn't stop to think",
            back.beats.map(beat => beat.name), ["turns", "crouches", "goes", "lands"]);
        expect("where it already sits, to the screen's pixel, it doesn't walk",
            Paths.walk(on(40), on(40.2), cat({ ratio: 1.5 })), null);
        const hurried = Paths.walk(on(150), on(300), cat({ hurried: true, facing: 1 }));
        expect("a walk begun on the way neither turns nor thinks nor crouches",
            hurried.beats.map(beat => beat.name), ["goes", "lands"]);
        expect("and sets off from where it is", Paths.frame(hurried, 0).x, 150);
        const turned = Paths.walk(on(150), on(50), cat({ hurried: true, facing: 1 }));
        expect("one going back the way it came turns first", turned.beats[0].name, "turns");
        const slowed = Paths.walk(on(100), on(200), cat({ pause: 200, slowdown: 2 }));
        expect("the theme's slowdown stretches all of it", slowed.ends, going.ends * 2);
        const far = Paths.walk(on(0), on(1000), cat({ pause: 0 }));
        const goes = far.beats.find(beat => beat.name === "goes");
        // Drawn back no further than the screen's left edge, it goes 1000.
        expect("far, it trots, never more than 60 cells a second",
            Math.round(eased(goes)), Math.round(1000 / 60 * 1000));
        expect("at a trot, at most six cells a stride, three a drawing",
            [far.stride, far.stride / MarginCat.STEPS], [6, 3]);
        const held = [];
        for (let t = goes.begins, run = null; t < goes.ends; t += 1) {
            const pose = Paths.frame(far, t).pose;
            if (run === null || pose !== run.pose) {
                held.push(run);
                run = { pose, begins: t };
            }
            run.ends = t + 1;
        }
        expect("each stride of its trot held two frames at 60 Hz", held.slice(2)
            .every(run => run.ends - run.begins >= 33), true);
        const near = Paths.walk(on(0), on(20), cat({ cell: 2, pause: 0 }));
        expect("near, it ambles, four cells a stride, two a drawing", near.stride, 8);
        // Its place steps by its drawing's own pixels, half a cell, where its screen says them,
        // and each gait puts a step on whole frames of 60 Hz or 120, read mid-frame (Joel,
        // 2026-12-15: "i want to make sure we have a good amount of frames").
        const stepsOf = (cells, hz, grain) => {
            const fine = Paths.walk(on(0), on(cells * 2), cat({ cell: 2, grain, pause: 0 }));
            const beat = fine.beats.find(one => one.name === "goes");
            const xs = [];
            for (let t = beat.begins + 500 / hz; t < beat.ends; t += 1000 / hz)
                xs.push(Paths.frame(fine, t).x);
            const steps = xs.slice(1).map((x, i) => x - xs[i]);
            // In turn, the first as often as it comes: a step and then a frame held is "1 0".
            const mid = steps.slice(steps.length / 4, -steps.length / 4);
            return [...new Set(mid.map((step, i) => `${step} ${mid[i + 1] ?? mid[i - 1]}`))]
                .sort().join(", ");
        };
        expect("at a trot she's a pixel of her drawing on each frame of 120 Hz, half a cell",
            stepsOf(200, 120, 1), "1 1");
        expect("at an amble a pixel on every other frame of 120 Hz, which is each of 60",
            [stepsOf(60, 120, 1), stepsOf(60, 60, 1)], ["0 1, 1 0", "1 1"]);
        expect("with no word of her pixels she steps by whole cells, as she did",
            stepsOf(200, 120, undefined), "0 2, 2 0");
        // How a walk says its frames were shown is margin-cat-shown.qml's.

        // niri's own spring, as Joel's niri rides it between workspaces.
        const spring = { damping: 1, stiffness: 1600, epsilon: 0.001 };
        expect("a slide sets off still", MarginCat.slid(0, spring), 0);
        expect("and critically damped, it's a quarter way after 24 ms",
            Math.round(MarginCat.slid(24, spring) * 100) / 100, 0.25);
        expect("it never goes past its end", [10, 50, 100, 200, 400].every(t =>
            MarginCat.slid(t, spring) <= 1), true);
        expect("and slows to it, never back", [10, 50, 100, 200, 400].every((t, i, ts) =>
            i === 0 || MarginCat.slid(t, spring) > MarginCat.slid(ts[i - 1], spring)), true);
        expect("a looser spring overshoots, as niri's would",
            [60, 80, 100, 120].some(t =>
                MarginCat.slid(t, { damping: 0.5, stiffness: 1600 }) > 1), true);
        expect("it's done within its epsilon, about a quarter second",
            MarginCat.slides(spring), 231);
        expect("the theme's slowdown slows it as niri's clock",
            [MarginCat.slides(Object.assign({ slowdown: 2 }, spring)),
                MarginCat.slid(48, Object.assign({ slowdown: 2 }, spring))],
            [462, MarginCat.slid(24, spring)]);

        expect("a quarter turn clockwise", MarginCat.quartered(["#.", ".."], 1), [".#", ".."]);
        expect("and back", MarginCat.quartered(["#.", ".."], -1), ["..", "#."]);
        expect("a profile facing left faces up, a quarter turn clockwise",
            MarginCat.quartered(["...", "#..", "..."], 1), [".#.", "...", "..."]);
        expect("none leaves it as it is", MarginCat.quartered(["#.", ".."], 0), ["#.", ".."]);

        expect("facing right, a profile is drawn mirrored",
            MarginCat.turned(["#..", ".##"], 1), ["..#", "##."]);
        expect("facing left, as the theme draws it",
            MarginCat.turned(["#..", ".##"], -1), ["#..", ".##"]);
    }

    // Its ways through the world: a screen 1,248 by 800 with two columns,
    // a gap of 16 between them and above them, the right one two windows
    // stacked; its workspaces stacked 880 apart; and a cat of 8 cells of
    // 1, seated a cell above the tops (Joel, 2026-11-13: "it should stay
    // on top of the previous workspaces window ... climb up ...
    // pathfinding through the spaces between windows"; "when crossing
    // across gaps between windows, the kitty should jump").
    function ways(expect) {
        const spring = { damping: 1, stiffness: 1600, epsilon: 0.001 };
        const tiles = [
            { left: 16, top: 16, width: 600, height: 768, column: 0 },
            { left: 632, top: 16, width: 600, height: 376, column: 1 },
            { left: 632, top: 408, width: 600, height: 376, column: 1 },
            { left: 300, top: 300, width: 100, height: 100, column: null }
        ];
        const world = more => Object.assign({
            cell: 1, ratio: 1, wide: 8, tall: 8, air: 1, across: 1248, height: 800, facing: 1,
            spring, now: tiles, cols: Paths.columns(tiles, 0)
        }, more);
        const seat = x => ({ x, y: 7 });
        const cols = Paths.columns(tiles, 0);
        expect("each column once, its windows stacked top to bottom, none floating",
            cols.map(column => [column.left, column.right, column.top, column.bottom,
                column.rows.length]), [[16, 616, 16, 784, 1], [632, 1232, 16, 784, 2]]);
        // Each frame at 120 Hz of all of a way that's seen on the screen.
        const seen = way => {
            const frames = [];
            for (let t = 0; t <= way.ends; t += 1000 / 120) {
                const at = Paths.frame(way, t);
                if (at.y > -8 && at.y < 800 && at.x > -8 && at.x < 1248)
                    frames.push(Object.assign({ t }, at));
            }
            return frames;
        };
        const smooth = frames => frames.every((at, i) => i === 0 || frames[i - 1].beat === "rides"
            || Math.hypot(at.x - frames[i - 1].x, at.y - frames[i - 1].y) <= 4);

        const across = Paths.walk(seat(300), seat(900), world({ pause: 0 }));
        const names = across.beats.map(beat => beat.name);
        const leaps = across.beats.find(beat => beat.name === "leaps");
        // Walked up to, a gap is bounded in her stride: no stop to crouch before it and none
        // to land after, her walk at its pace into it and out of it (Joel, 2026-12-15: "her
        // hop across window boundaries looks choppy"; "consistent animation speeds,
        // particularly when traveling over distances"). From a stand at its edge she
        // crouches, and stopping just past it she lands.
        const about = names.indexOf("leaps");
        expect("across a gap she walks up to she leaps in her stride, and walks on from it",
            [names.slice(about - 1, about + 2), across.beats[about - 1].ramps[1],
                across.beats[about + 1].ramps[0]], [["goes", "leaps", "goes"], 0, 0]);
        // Into a leap she takes in her stride she strides to its edge as she has all along:
        // she isn't stopping, so she takes none of a stop's last steps, which had her skip
        // a drawing and show two for a frame or two each (Joel, 2026-12-14: "ensure every
        // frame transition looks beautiful"). Each drawing is told by the ms it's shown.
        const shownIn = (way, beat) => {
            const runs = [];
            for (let t = Math.ceil(beat.begins); t < beat.ends; t += 1) {
                const drawing = Paths.frame(way, t).drawing;
                if (runs.length > 0 && runs[runs.length - 1][0] === drawing)
                    runs[runs.length - 1][1] += 1;
                else
                    runs.push([drawing, 1]);
            }
            return runs;
        };
        const order = ["walkingA", "walkingAOn", "walkingC", "walkingCOn", "walkingB",
            "walkingBOn", "walkingD", "walkingDOn"];
        const inOrder = runs => runs.every(([drawing], i) => i === 0
            || drawing === order[(order.indexOf(runs[i - 1][0]) + 1) % order.length]);
        const strode = [300, 303, 306, 309, 312, 315, 318, 321].map(from => {
            const way = Paths.walk(seat(from), seat(900), world({ pause: 0 }));
            const leap = way.beats.findIndex(beat => beat.name === "leaps");
            return shownIn(way, way.beats[leap - 1]);
        });
        expect("into a leap in her stride she skips no drawing and shows none under 33 ms",
            strode.map(runs => [inOrder(runs), Math.min(...runs.map(run => run[1])) >= 33]),
            strode.map(() => [true, true]));
        const stood = Paths.walk(seat(606), seat(634), world({ pause: 0 })).beats
            .map(beat => beat.name);
        expect("from a stand at its edge it crouches, leaps and lands",
            stood.slice(stood.indexOf("leaps") - 1, stood.indexOf("leaps") + 2),
            ["crouches", "leaps", "lands"]);
        expect("from the edge of one to the edge of the next",
            [leaps.from.x, leaps.to.x, leaps.to.y], [608, 632, 7]);
        const flight = seen(across).filter(at => at.beat === "leaps");
        expect("up and down again in an arc, never a glide",
            Math.min(...flight.map(at => at.y)) < 7 - 1, true);
        expect("as high as the room above has, over the screen's top only as far as it's drawn whole",
            flight.every(at => at.y >= -Ways.ROOM_OVER), true);
        // As long as a thing thrown that high is in the air, and no dart: it lasted 160 ms at
        // most, whatever it rose, over ground it walks at a fifth of that pace (Joel,
        // 2026-12-15: "her hop across window boundaries looks choppy and weird and not very
        // natural. the speed is also off").
        expect("in the air as long as falling the 8 it rises takes, twice over: 400 ms",
            Math.round(leaps.ends - leaps.begins), 400);
        // It rises a third of what it crosses, at least 2 cells, held to
        // five cells over the screen's top, where its leap's drawings are
        // still whole on it (Joel, 2026-12-14: "the cat's jump looks very
        // low"; held to the top itself, a cat as tall as its gap rose
        // nowhere); its height is a thrown thing's arc, the same coming down
        // as going up, and its pose goes with it: stretched as it rises,
        // tucked over the top, reaching as it comes down.
        expect("a third of the 24 it crosses is 8, a cell over the screen's top from its seat at 7",
            Math.min(...flight.map(at => at.y)), -1);
        const arc = (from, to, ceiling) => {
            const hop = Ways.begun({ cell: 1, wide: 8, tall: 8, height: 800 }, from);
            Ways.across(hop, to, undefined, ceiling);
            const route = Ways.timed(hop);
            const frames = [];
            for (let t = 0; t < route.ends; t += 1000 / 120)
                frames.push(Ways.frame(route, t));
            return frames;
        };
        const thirds = frames => ["leaping", "tucked", "falling"].map(pose =>
            frames.filter(at => at.pose === pose));
        const open = arc({ x: 100, y: 400 }, { x: 124, y: 400 });
        expect("with room above, it rises 8 over 24", Math.min(...open.map(at => at.y)), 392);
        const [rising, topped, coming] = thirds(open);
        expect("tucked for the fifth of it about its top, stretched before and reaching after",
            [Math.abs(topped.length - open.length / 5) <= 1,
                Math.abs(rising.length - coming.length) <= 1,
                open.map(at => at.pose).filter((pose, i, all) => pose !== all[i - 1])],
            [true, true, ["leaping", "tucked", "falling"]]);
        expect("rising as it stretches, within a cell of its top tucked, falling as it reaches",
            [rising.every((at, i) => i === 0 || at.y <= rising[i - 1].y),
                topped.every(at => at.y <= 393),
                coming.every((at, i) => i === 0 || at.y >= coming[i - 1].y),
                rising[0].y, coming[coming.length - 1].y > 392], [true, true, true, 400, true]);
        expect("an arc, as high a frame from its end as that frame from its start, within a cell",
            open.every((at, i) => Math.abs(at.y - open[open.length - 1 - i].y) <= 1), true);
        const high = arc({ x: 100, y: 2 }, { x: 124, y: 2 });
        expect("on the top row it rises to five cells over the screen's top and no further",
            [Math.min(...high.map(at => at.y)), thirds(high)[1].every(at => at.y <= -4)],
            [-5, true]);
        expect("held low by a row over it, it still takes as long as a run across would",
            Math.round(Ways.timed((hop => {
                Ways.across(hop, { x: 124, y: 400 }, undefined, 400);
                return hop;
            })(Ways.begun({ cell: 1, wide: 8, tall: 8, height: 800 }, { x: 100, y: 400 }))).ends),
            200);
        expect("on a ledge under a row, no higher than the row's bottom",
            Math.min(...arc({ x: 100, y: 400 }, { x: 124, y: 400 }, 397).map(at => at.y)), 397);
        expect("a short gap still rises 2",
            Math.min(...arc({ x: 100, y: 400 }, { x: 103, y: 400 }).map(at => at.y)), 398);
        // Each pose a beat of the route shows, in order, and for how many ms.
        const posed = (route, name) => {
            const beat = route.beats.find(one => one.name === name);
            const shown = [];
            for (let t = beat.begins; t < beat.ends; t++) {
                const pose = Paths.frame(route, t).pose;
                if (shown.length && shown[shown.length - 1].pose === pose)
                    shown[shown.length - 1].ms += 1;
                else
                    shown.push({ pose, ms: 1 });
            }
            return shown;
        };
        const aloft = posed(across, "leaps");
        expect("rising, tucked at the top, then reaching down, never mid-stride",
            aloft.map(one => one.pose), ["leaping", "tucked", "falling"]);
        expect("each seen two frames at 60 Hz", aloft.every(one => one.ms >= 33), true);
        const top = across.beats.find(beat => beat.name === "leaps");
        // Level, its arc is highest halfway.
        expect("tucked at the top of its arc",
            [top.from.y, Paths.frame(across, (top.begins + top.ends) / 2).pose], [7, "tucked"]);
        expect("rising before it and falling after",
            [Paths.frame(across, top.begins).pose, Paths.frame(across, top.ends - 1).pose],
            ["leaping", "falling"]);
        // The shortest hop, level: a fifth of it is under two 60 Hz frames.
        const hop = Ways.begun({ cell: 1, wide: 8, tall: 8 }, { x: 100, y: 400 });
        Ways.leap(hop, { x: 110, y: 400 }, 0);
        expect("a hop too short to hold the tuck skips it rather than flash it",
            posed(Ways.timed(hop), "leaps").map(one => [one.pose, one.ms >= 33]),
            [["leaping", true], ["falling", true]]);
        expect("never a jump between two frames", smooth(seen(across)), true);
        expect("a walk along one column leaps nothing",
            Paths.walk(seat(100), seat(400), world({ pause: 0 })).beats
                .some(beat => beat.name === "leaps"), false);

        // The row of marks at the top centre is gone (Joel, 2026-12-14:
        // "I am not a fan of the icons on the top of my screen"), so a
        // walk across the top's middle is a walk and nothing else.
        const one = [{ left: 16, top: 16, width: 1216, height: 768, column: 0 }];
        expect("across the top's middle it only walks, with nothing there to hop",
            Array.from(new Set(Paths.walk(seat(300), seat(900),
                world({ pause: 0, cols: Paths.columns(one, 0) })).beats
                .map(beat => beat.name))),
            ["turns", "crouches", "goes", "lands"]);

        // A move between workspaces holds its ground through niri's slide,
        // on the glass as the bar is, and walks only once the slide
        // settles, from where it held: riding its window off the screen
        // brought it back in somewhere else (VKCF3Z 4138e938, 4d18ade4).
        const down = Paths.moves(seat(100), seat(900), world({ way: 1 }));
        const held = down.beats[0];
        expect("a move holds where it sat first, as long as the slide",
            [held.name, held.ends], ["rides", 231]);
        const sat = t => [Paths.frame(down, t).x, Paths.frame(down, t).y, Paths.frame(down, t).pose];
        expect("as it sat, still, the whole slide",
            [0, 10, 50, 100, 230].map(sat), [0, 10, 50, 100, 230].map(() => [100, 7, null]));
        const late = Paths.moves(seat(100), seat(900), world({ way: 1, ahead: 50 }));
        expect("told of the slide late, it holds only what's left of it",
            [Paths.frame(late, 180).beat === "rides", Paths.frame(late, 182).beat === "rides",
                Paths.frame(late, down.ends - 50).done], [true, false, true]);
        // On a screen drawing slowly, told of the slide later than it holds,
        // a move yet to take a step is still where it began: it finds its way
        // again as niri says the new columns, never cut short before it's
        // moved at all (Y2YBTS, 2026-11-14, a0cd2ad5: a builder drawing every
        // 112 ms, 249 ms behind a 231 ms hold).
        const slow = Paths.moves(seat(100), seat(900),
            world({ way: 1, frame: 112, ahead: MarginCat.behind(112, "slide") }));
        expect("a move told of its slide too late to hold, yet to step, finds its way again",
            [slow.ahead > held.ends, Paths.replans(slow, 0, false)], [true, true]);
        expect("stepped past its hold, it's cut short; still holding, it isn't",
            [Paths.replans(slow, 0, true), Paths.replans(down, 100, true),
                Paths.replans(down, 240, true)], [false, true, false]);
        // Its seat said only once the hold is over, as niri can on a
        // loaded machine, the way there begins where the hold left it,
        // then, never part way along it: cut into a walk, the move was
        // never its own (the-margin-cat-follows-the-keys-on-niri, a
        // builder drawing 87 ms apart, 2026-11-14).
        const resumed = Paths.resumed(down, 300);
        expect("its seat said late, its way there begins as it's said",
            [Paths.frame(resumed, 299).x, Paths.frame(resumed, 299).beat,
                Paths.frame(resumed, 300 + down.ends - 231).done], [100, "rides", true]);
        expect("its seat said as it holds, nothing of the move is moved",
            Paths.resumed(down, 100).ahead, down.ahead);
        const seatless = Paths.moves(seat(100), null, world({ way: 1 }));
        expect("with no seat yet, it holds on a little past the slide, then no more",
            [Paths.holdsOn(seatless, 231 + 200), Paths.holdsOn(seatless, 231 + 300)],
            [true, false]);
        const still = frames => frames.every((at, i) => i === 0
            || Math.hypot(at.x - frames[i - 1].x, at.y - frames[i - 1].y) <= 4);
        for (const [way, name] of [[1, "down"], [-1, "up"]]) {
            const move = Paths.moves(seat(100), seat(900), world({ way }));
            expect(`${name} a workspace, none of it cut by the screen, and on to its seat`,
                [seen(move).length > 0
                    && seen(move).every(at => (at.y >= 0 || (at.y >= -Ways.ROOM_OVER
                        && ["leaping", "tucked", "falling"].includes(at.pose)))
                        && at.y + 8 <= 800),
                    Paths.frame(move, move.ends)],
                [true, { x: 900, y: 7, pose: null, turn: 0, facing: 1, beat: "sits",
                    done: true }]);
            expect(`${name}, all it shows is smooth, from the hold on`, still(seen(move)), true);
        }
        // Settled over a new window's face, it leaves by that face's
        // nearest edge, the shortest way, and never falls down through it.
        const faced = Paths.moves({ x: 948, y: 399 }, seat(900), world({ way: -1, now: one }));
        const out = faced.beats.find(beat => beat.name !== "rides"
            && Math.hypot(beat.to.x - beat.from.x, beat.to.y - beat.from.y) > 0);
        expect("over a face once it settles, out by its nearest edge first",
            [out.name, out.to.x, out.to.y], ["shoved", 1232, 399]);
        const inFace = at => Seated.faced(at, { left: 16, top: 16, width: 1216, height: 768 }, 8);
        expect("and in no face from there to its seat, never a fall",
            [seen(faced).filter(at => at.t >= out.ends).some(inFace),
                faced.beats.some(beat => beat.kind === "falls"), Paths.frame(faced, faced.ends).done],
            [false, false, true]);

        // Three columns: one window, two stacked with a gap at 300, and
        // two with one at 500 (Joel, 2026-11-13, by WCJQSG fbb80ff0: "i
        // might be on a window in the second row and it needs to travel
        // to it. or I am in a column on the left and change workspaces
        // where the last focused window is on the right").
        const three = [
            { left: 16, top: 16, width: 400, height: 768, column: 0 },
            { left: 432, top: 16, width: 400, height: 284, column: 1 },
            { left: 432, top: 316, width: 400, height: 468, column: 1 },
            { left: 848, top: 16, width: 384, height: 484, column: 2 },
            { left: 848, top: 516, width: 384, height: 268, column: 2 }
        ];
        const among = more => world(Object.assign({ pause: 0, now: three,
            cols: Paths.columns(three, 0) }, more));
        // Never gliding: each walk level, each climb straight up or down,
        // and every beat begun where the last one ended.
        const glides = way => way.beats.some((beat, i) =>
            (beat.name === "goes" && beat.from.y !== beat.to.y)
            || (beat.name === "climbs" && beat.from.x !== beat.to.x)
            || (i > 0 && Math.hypot(beat.from.x - way.beats[i - 1].to.x,
                beat.from.y - way.beats[i - 1].to.y) > 0.01));
        const gapsLeapt = way => way.beats.filter(beat => beat.name === "leaps"
            && Math.abs(beat.to.x - beat.from.x) >= 16).length;
        const ends = way => [Paths.frame(way, way.ends).x, Paths.frame(way, way.ends).y];
        const lower = { x: 532, y: 307 };
        const downTo = Paths.walk(seat(100), lower, among({}));
        expect("to a window under another it goes down a side and leaps the gap to it",
            [downTo.beats.some(beat => beat.name === "climbs" && beat.to.y > beat.from.y),
                gapsLeapt(downTo) > 0, ends(downTo), glides(downTo)],
            [true, true, [532, 307], false]);
        const under = Paths.walk(seat(532), lower, among({}));
        expect("from the top of its own column too, down past the window over it",
            [under !== null, under ? ends(under) : null, under ? glides(under) : null],
            [true, [532, 307], false]);
        const outOf = Paths.walk(lower, { x: 948, y: 507 }, among({}));
        expect("and from one to another", [ends(outOf), glides(outOf), gapsLeapt(outOf) > 0],
            [[948, 507], false, true]);
        expect("all of it smooth", [downTo, under, outOf].every(way => smooth(seen(way))), true);
        for (const [way, name] of [[1, "down"], [-1, "up"]]) {
            const sideways = Paths.moves(seat(100), seat(1100), among({ way }));
            expect(`${name} a workspace from the left to the right, it leaps each gap it meets`,
                [gapsLeapt(sideways) >= 2, ends(sideways), glides(sideways), smooth(seen(sideways))],
                [true, [1100, 7], false, true]);
        }
        const deep = Paths.moves(seat(100), { x: 948, y: 507 }, among({ way: 1 }));
        expect("down a workspace to a window under another, never gliding",
            [ends(deep), glides(deep), smooth(seen(deep))], [[948, 507], false, true]);

        // How it rides, falls and climbs back as the windows under it
        // change is margin-cat-rides.qml's.
        expect("with nothing on the new workspace it only holds",
            Paths.moves(seat(100), seat(100), world({ way: 1, now: [] })).beats
                .map(beat => beat.name), ["rides"]);
        // An empty workspace: it falls to the screen's floor, across only
        // the backdrop, and sits there; windows come, it climbs to its seat
        // by an edge, never up a face (VKCF3Z, 2026-11-14, e5a3ee44).
        const bare = Paths.walk(seat(100), { x: 100, y: 792 }, world({ pause: 0, hurried: true,
            now: [], cols: [], before: cols }));
        expect("its workspace emptied, it falls straight down to the floor and sits",
            [bare.beats.some(beat => beat.kind === "falls"), seen(bare).every(one => one.x === 100),
                Paths.frame(bare, bare.ends)],
            [true, true, { x: 100, y: 792, pose: null, turn: 0, facing: 1, beat: "sits",
                done: true }]);
        expect("reaching down all the way",
            posed(bare, "falls").map(one => one.pose), ["falling"]);
        const risen = Paths.walk({ x: 300, y: 792 }, seat(300), world({ pause: 0 }));
        const onFace = at => Seated.faced(at, { left: 16, top: 16, width: 600, height: 768 }, 8);
        expect("windows come, it climbs to its seat by an edge, never up a face",
            [risen.beats.some(beat => beat.name === "climbs"), seen(risen).some(onFace),
                Paths.frame(risen, risen.ends).x, Paths.frame(risen, risen.ends).y],
            [true, false, 300, 7]);
        expect("the theme's slowdown stretches all of a move",
            Math.round(Paths.moves(seat(100), seat(900), world({ way: 1, slowdown: 2 })).ends),
            Math.round(down.ends * 2));
    }
}
