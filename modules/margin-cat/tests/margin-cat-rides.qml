// The margin cat as the windows under it change, resized or closed, in
// Qt's own JavaScript engine, the one the shell runs it in: riding niri's
// spring with the edge it stands on, falling when that edge goes, and
// its own motion on its art's pixels around a ride. The
// `the-margin-cat-sits-above-its-column` check copies
// modules/margin-cat's scripts beside this file and runs
// `qml -platform offscreen margin-cat-rides.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatPaths.js" as Paths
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
        resized(expect);
        takenIn(expect);
        putOut(expect);
        closed(expect);
        cutShort(expect);
        ridden(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // A screen 1,248 across and 800 down, a cat 8 square a cell of 1 clear
    // of what it stands on, so it stands 9 above a window's top, on three
    // columns: one window, two stacked with a gap at 300, and two with one
    // at 500, each window with its own id.
    function world() {
        const spring = { damping: 1, stiffness: 1600, epsilon: 0.001 };
        const three = [
            { left: 16, top: 16, width: 400, height: 768, column: 0 },
            { left: 432, top: 16, width: 400, height: 284, column: 1 },
            { left: 432, top: 316, width: 400, height: 468, column: 1 },
            { left: 848, top: 16, width: 384, height: 484, column: 2 },
            { left: 848, top: 516, width: 384, height: 268, column: 2 }
        ];
        const ided = three.map((tile, i) => Object.assign({ id: i + 1 }, tile));
        const among = more => Object.assign({
            cell: 1, ratio: 1, wide: 8, tall: 8, air: 1, across: 1248, height: 800, facing: 1,
            spring, pause: 0, now: three, cols: Paths.columns(three, 0)
        }, more);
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
        // Never gliding: each walk level, each climb straight up or down,
        // and every beat begun where the last one ended.
        const glides = way => way.beats.some((beat, i) =>
            (beat.name === "goes" && beat.from.y !== beat.to.y)
            || (beat.name === "climbs" && beat.from.x !== beat.to.x)
            || (i > 0 && Math.hypot(beat.from.x - way.beats[i - 1].to.x,
                beat.from.y - way.beats[i - 1].to.y) > 0.01));
        const ends = way => [Paths.frame(way, way.ends).x, Paths.frame(way, way.ends).y];
        return { spring, ided, among, seen, smooth, posed, glides, ends };
    }

    // The window over its own resized, as niri does: it rides the top it
    // stands on, on niri's own spring, as the window's edge goes, never
    // across or through a window (Joel, 2026-11-13, by WCJQSG 2bd7c7c6:
    // "the kitten also needs to handle resizing windows").
    function resized(expect) {
        const { spring, ided, among, seen } = world();
        const split = top => ided.map(tile => tile.column !== 2 ? tile : Object.assign({},
            tile, tile.id === 4 ? { height: top - 32 } : { top, height: 784 - top }));
        const rideTo = (now, to) => Paths.walk({ x: 948, y: 507 }, to, among({ hurried: true,
            cols: Paths.columns(now, 0), before: Paths.columns(ided, 0) }));
        for (const [top, name] of [[316, "shrunk, it rides up"], [616, "grown, it rides down"]]) {
            const rode = rideTo(split(top), { x: 948, y: top - 9 });
            expect(`the window over its own ${name} with its own window's top`,
                [rode.beats[0].name, rode.beats[0].to.y, Paths.frame(rode, 40).y,
                    seen(rode).every(one => one.x === 948)],
                ["rides", top - 9, 507 + (top - 516) * MarginCat.slid(40, spring), true]);
        }
        const heard = Paths.walk({ x: 948, y: 507 }, { x: 948, y: 307 }, among({ hurried: true,
            cols: Paths.columns(split(316), 0), before: Paths.columns(ided, 0), ahead: 30 }));
        expect("told of the resize late, it rides as far into niri's spring as the edge has gone",
            [Paths.frame(heard, 0).y, Math.round(heard.beats[0].ends)],
            [507 - 200 * MarginCat.slid(30, spring), MarginCat.slides(spring) - 30]);
        // Sitting, it hears only its own window's tile (24a136dde), so the
        // window over it is known by niri's row for its own, the second.
        const own = top => [Object.assign({ row: 2 }, split(top).find(tile => tile.id === 5))];
        const alone = Paths.walk({ x: 948, y: 507 }, { x: 948, y: 607 }, among({
            hurried: true, cols: Paths.columns(own(616), 0), before: Paths.columns(own(516), 0),
            ahead: 63, frame: 8.2 }));
        expect("the window over its own grown, heard alone and late, it rides flush, never in it",
            [0, 16, 64].map(t => [Paths.frame(alone, t).y, Paths.frame(alone, t).pose]),
            [0, 16, 64].map(t => [507 + 100 * MarginCat.slid(t + 63, spring), null]));
        // Its own window made narrower or wider where it is (his Super+R through a third, a
        // half and two thirds), it keeps its share across it: sat at its middle it rides
        // with the middle to its seat and walks nowhere, so the puppy's row rides with it
        // (it walked to the new middle at each press, two and a half seconds, and the puppy
        // packed, followed and laid out again; narrowed from under it, it fell).
        const sized = width => ided.map(tile => tile.column !== 2 ? tile
            : Object.assign({}, tile, { width }));
        const at = (x, width, seat) => Paths.walk({ x, y: 507 }, { x: seat, y: 507 }, among({
            hurried: true, cols: Paths.columns(sized(width), 0),
            before: Paths.columns(ided, 0) }));
        for (const [width, seat] of [[60, 874], [200, 944]]) {
            const rode = at(1036, width, seat);
            expect(`its window made ${width} wide under it, it rides its middle to its seat`,
                [rode.beats.map(beat => beat.name), rode.beats[0].to],
                [["rides", "lands"], { x: seat, y: 507 }]);
        }
        const off = at(940, 60, 874);
        expect("off its seat it keeps its share across its narrowed window, and walks the rest",
            [off.beats.map(beat => beat.name), off.beats[0].to],
            [["rides", "goes", "lands"], { x: 859, y: 507 }]);
    }

    // Its window taken into the column beside it, under that column's window (Joel,
    // 2026-12-16 06:19Z: "instead of staying fixed on the window it is perched on"): it
    // rides its window's top across and down to its new row on niri's spring, as it does
    // put out of a column, never left in the air to fall and walk after it. Told that
    // its window came from the screen's foot, where niri parks it a word first, it knew
    // no top under it and fell (MarginCatTiles.js's before).
    function takenIn(expect) {
        const { among } = world();
        const beside = { id: 1, left: 16, top: 16, width: 400, height: 768, column: 0 };
        const hers = { id: 2, left: 432, top: 16, width: 400, height: 768, column: 1 };
        const stacked = [Object.assign({}, beside, { height: 376 }),
            Object.assign({}, hers, { left: 16, top: 408, height: 376, column: 0 })];
        const walked = (from, now) => Paths.walk({ x: 732, y: 7 }, { x: 400, y: 399 }, among({
            hurried: true, cols: Paths.columns(now ?? stacked, 0),
            before: Paths.columns(from, 0) }));
        const rode = walked([beside, hers]);
        expect("its window taken into the column beside it, it rides with it to its new row",
            [rode.beats[0].name, rode.beats[0].to, rode.beats.some(beat => beat.name === "falls")],
            ["rides", { x: 316, y: 399 }, false]);
        const fell = walked([beside, Object.assign({}, hers, { top: 800 })]);
        expect("told its window came from the screen's foot, it knows no top under it and falls",
            fell.beats[0].name, "falls");
        // Wanting every tile, the shell hears its window's row a word before the window over
        // it shrunk, which so lies over its place: no row of a column lies over the next,
        // so that word is no window's face in its way (a real niri at a sixteenth,
        // 2026-12-18: it rode nothing, stood in the air and climbed down after its window).
        const early = walked([beside, hers], [beside, stacked[1]]);
        const names = way => way.beats.map(beat => beat.name);
        expect("the window over its row not told shrunk yet, it rides with its own all the same",
            [names(early), early.beats[0].to], [names(rode), { x: 316, y: 399 }]);
        // Its window wider than the column that takes it, it keeps its share across its
        // window: sat at its middle it rides to its seat at the middle of the narrower top
        // and walks nowhere after (his laptop's sizes, a window two thirds across taken
        // into a third: it rode nothing, grabbed the column's corner as its window left
        // and climbed down the side; and where it did ride it walked to its seat after, so
        // the puppy packed and followed). Off its seat it's set down as far across, a
        // quarter here, and walks the rest.
        const wide = Object.assign({}, hers, { width: 900 });
        const taken = from => Paths.walk({ x: from, y: 7 }, { x: 212, y: 399 }, among({
            hurried: true, cols: Paths.columns(stacked, 0),
            before: Paths.columns([beside, wide], 0) }));
        expect("sat at the middle of a wider window taken in, it rides to its seat and no further",
            [names(taken(878)), taken(878).beats[0].to], [["rides", "lands"], { x: 212, y: 399 }]);
        expect("off its seat it keeps its share across its window, and walks the rest",
            [names(taken(653)), taken(653).beats[0].to],
            [["rides", "goes", "lands"], { x: 112, y: 399 }]);
    }

    // Its window put out of its stack into a column of its own, every tile heard, as on a
    // walk (sat, it hears only its own): it rides its window's top across and up, on the
    // top whatever its beat (E6N55C, 2026-12-18), and a step short of its seat ends at its
    // seat. Put out to the right, the column it left comes first and holds the window
    // that was over it, not its own: it rode nothing and fell to the floor, its puppy
    // after it (a real niri, 2026-12-18, a pixel short of its seat on a walk). The
    // windows as they were are as its seat last moved: taken into the stack, its own
    // window's word came before the one over it was told shrunk, so that one is kept
    // across its own still, and it fell the same (a real niri, the same day). And niri
    // tells the put-out in four words: its window's new column number first, the window
    // still where it lay, so kept from that word it's a column of its own under the one
    // it was stacked with, and the window beside the stack hasn't moved over yet. The
    // first column there held no row at its top, and it fell again (the same niri, each
    // word printed).
    function putOut(expect) {
        const { among } = world();
        const over = { id: 1, left: 16, top: 16, width: 400, height: 376, column: 0 };
        const hers = { id: 2, left: 16, top: 408, width: 400, height: 376, column: 0 };
        const full = { top: 16, height: 768 };
        const right = [Object.assign({}, over, full),
            Object.assign({}, hers, full, { left: 432, column: 1 })];
        const left = [Object.assign({}, hers, full),
            Object.assign({}, over, full, { left: 432, column: 1 })];
        const out = (x, now, seat, was) => Paths.walk({ x, y: 399 }, { x: seat, y: 7 }, among({
            hurried: true, cols: Paths.columns(now, 0),
            before: Paths.columns(was ?? [over, hers], 0) }));
        const told = way => [way.beats.map(beat => beat.name), way.beats[0].to];
        for (const [x, name] of [[212, "sat at its seat"], [213, "a step short of its seat"]])
            expect(`${name}, its window put out to the right, it rides to its seat there`,
                told(out(x, right, 628)), [["rides", "lands"], { x: 628, y: 7 }]);
        expect("well short of its seat it rides as far across its window, and walks the rest",
            told(out(172, right, 628)), [["rides", "goes", "lands"], { x: 588, y: 7 }]);
        expect("the window that was over it not told grown yet, it rides with its own the same",
            told(out(213, [over, right[1]], 628)), [["rides", "lands"], { x: 628, y: 7 }]);
        const kept = [Object.assign({}, over, full), hers];
        for (const [now, name] of [[[over, right[1]], "its own window's word first"],
            [right, "both told at once"]])
            expect(`the window over it kept from before it shrank, ${name}, it rides the same`,
                told(out(213, now, 628, kept)), [["rides", "lands"], { x: 628, y: 7 }]);
        const beside = Object.assign({}, right[1], { id: 3, column: 2 });
        expect("its new column told a word before its new place, it rides the same",
            told(out(212, [over, beside, right[1]].map(one => one.id === 2
                ? Object.assign({}, one, { height: 376 }) : one), 628,
            [over, beside, Object.assign({}, hers, { column: 1 })])),
            [["rides", "lands"], { x: 628, y: 7 }]);
        expect("put out to the left, its window where the stack was, it rides straight up",
            told(out(212, left, 212)), [["rides", "lands"], { x: 212, y: 7 }]);
    }

    // A row of its column closed under it, and the window over it grown
    // down over where it sat, as niri lays a column out again (Joel,
    // 2026-11-14 17:24: "when a row in a column is deleted, it seems to
    // hang out in the middle then walk across, that is not believable"):
    // at once, it falls onto what's under where that window's edge stops,
    // lands, and climbs to its seat by an edge, never shoved across a
    // face, never gliding. It falls by its weight from where it sat, as
    // any fall of its does, drawn over the windows for the fall alone: it
    // rode that window's edge down on niri's spring, told of it late, and
    // its first frame was three quarters of the way to the floor.
    function closed(expect) {
        const { spring, ided, among, seen, smooth, posed, glides, ends } = world();
        const rowGone = ided.filter(tile => tile.id !== 3).map(tile => tile.id !== 2 ? tile
            : Object.assign({}, tile, { height: 768 }));
        const dropsOut = Paths.walk({ x: 532, y: 307 }, { x: 532, y: 7 }, among({
            hurried: true, closed: true, cols: Paths.columns(rowGone, 0),
            before: Paths.columns(ided, 0), ahead: 72, frame: 1000 / 60 }));
        const dropBeats = dropsOut.beats.map(beat => beat.name);
        expect("a row closed under it, it falls at once onto the floor, never shoved or thinking",
            [dropBeats[0], dropsOut.beats[0].to.y, dropBeats.includes("shoved"),
                dropBeats.includes("thinks")], ["falls", 792, false, false]);
        const dropping = seen(dropsOut).filter(at => at.beat === "falls");
        expect("from where it sat, only ever down, falling, landing",
            [Paths.frame(dropsOut, 0).y, Paths.frame(dropsOut, 1000 / 60).y < 308,
                dropping.every((at, i) => i === 0 || at.y >= dropping[i - 1].y),
                dropBeats.includes("falls") ? posed(dropsOut, "falls").map(one => one.pose)
                    : dropBeats, dropBeats.slice(1, 3)],
            [307, true, true, ["falling"], ["lands", "shakes"]]);
        // Over the windows as it falls, the one grown into its place behind it, and under
        // them again from its landing on, where it stands in no window's face.
        expect("drawn over the windows for its fall alone",
            [dropping.every(at => at.aboard), seen(dropsOut).filter(at => at.beat !== "falls")
                .some(at => at.aboard)], [true, false]);
        const grownFace = at => Seated.faced(at,
            { left: 432, top: 16, width: 400, height: 768 }, 8);
        const climbedOut = seen(dropsOut).filter(at => at.t >= dropsOut.beats[0].ends);
        expect("and from the floor to its seat by an edge, in no face, never gliding",
            [climbedOut.some(grownFace), dropBeats.includes("climbs"), glides(dropsOut),
                smooth(seen(dropsOut)), ends(dropsOut)], [false, true, false, true, [532, 7]]);

        // niri says the window over it grew before it says its own closed,
        // so for a moment its row is still there, under the grown window
        // (a nested niri, 2026-11-14): it falls at once all the same.
        const overlapped = ided.map(tile => tile.id !== 2 ? tile
            : Object.assign({}, tile, { height: 768 }));
        const fallsFirst = Paths.walk({ x: 532, y: 307 }, { x: 532, y: 7 }, among({
            hurried: true, on: 3, cols: Paths.columns(overlapped, 0),
            before: Paths.columns(ided, 0), ahead: 72, frame: 1000 / 60 }));
        expect("its row still listed under the window grown over it, it falls at once all the same",
            [fallsFirst.beats[0].name, fallsFirst.beats[0].to.y,
                fallsFirst.beats.some(beat => beat.name === "shoved"), ends(fallsFirst)],
            ["falls", 792, false, [532, 7]]);
        // Or it says its own closed first, the window over it not grown yet,
        // so nothing is where it sat: it falls over the windows all the same,
        // in front of the edge to come.
        const closedFirst = Paths.walk({ x: 532, y: 307 }, { x: 532, y: 7 }, among({
            hurried: true, closed: true, on: 3,
            cols: Paths.columns(ided.filter(tile => tile.id !== 3), 0),
            before: Paths.columns(ided, 0), ahead: 72, frame: 1000 / 60 }));
        const firstBeats = closedFirst.beats.map(beat => beat.name);
        expect("its row closed before the window over it grows, it falls in front all the same",
            [firstBeats[0], closedFirst.beats[0].to?.y, closedFirst.beats[0].aboard,
                firstBeats.includes("falls") ? posed(closedFirst, "falls").map(one => one.pose)
                    : firstBeats, ends(closedFirst)],
            ["falls", 792, true, ["falling"], [532, 7]]);
        // Sitting, it heard only its own tile, niri's second in its column,
        // and hears nothing of the column yet: it falls all the same.
        const ownRow = [Object.assign({ row: 2 }, ided.find(tile => tile.id === 3))];
        const aloneFirst = Paths.walk({ x: 532, y: 307 }, { x: 532, y: 7 }, among({
            hurried: true, closed: true, on: 3, cols: [],
            before: Paths.columns(ownRow, 0), ahead: 72, frame: 1000 / 60 }));
        const aloneBeats = aloneFirst.beats.map(beat => beat.name);
        expect("its row closed, heard alone, before the window over it grows, it falls",
            [aloneBeats[0], aloneBeats.includes("falls")
                ? posed(aloneFirst, "falls").map(one => one.pose) : aloneBeats,
                aloneBeats.includes("shoved")], ["falls", ["falling"], false]);
        // The middle of three rows closed, niri moves the row below up
        // before the one over it grows (the GPU rig, 2026-11-15: it fell
        // through the row below's face to the floor, and climbed back):
        // it falls onto the row below where it now stands.
        const rows = [
            { id: 6, left: 432, top: 16, width: 400, height: 234, column: 1 },
            { id: 7, left: 432, top: 266, width: 400, height: 234, column: 1 },
            { id: 8, left: 432, top: 516, width: 400, height: 268, column: 1 }
        ];
        const movedUp = [rows[0], Object.assign({}, rows[2], { top: 408, height: 376 })];
        const ontoBelow = Paths.walk({ x: 532, y: 257 }, { x: 532, y: 399 }, among({
            hurried: true, closed: true, on: 7, cols: Paths.columns(movedUp, 0),
            before: Paths.columns(rows, 0), ahead: 72, frame: 1000 / 60 }));
        const belowBeats = ontoBelow.beats.map(beat => beat.name);
        expect("the middle row closed, the row below moved up first, it falls onto that row",
            [belowBeats.slice(0, 3), ontoBelow.beats[0].to?.y, belowBeats.includes("climbs"),
                ends(ontoBelow)], [["falls", "lands", "shakes"], 399, false, [532, 399]]);
        // Landed, she shakes it off on her feet, in profile as she fell: crouched, then her
        // shake's two drawings turn and turn about, each seen, and she's never frozen facing
        // Joel in the drawing she washes in (Joel, 2026-12-15: "the self cleaning looks
        // bizarre"; "jumping on to any surface makes sense too").
        const drawnIn = beats => {
            const route = ontoBelow;
            const shown = [];
            for (const beat of beats) {
                for (let t = Math.ceil(beat.begins); t < beat.ends; t++) {
                    const drawing = Paths.frame(route, t).drawing;
                    if (shown.length && shown[shown.length - 1][0] === drawing)
                        shown[shown.length - 1][1] += 1;
                    else
                        shown.push([drawing, 1]);
                }
            }
            return shown;
        };
        const shaken = drawnIn(ontoBelow.beats.slice(1, 3));
        expect("landed from a fall she shakes it off on her feet, never frozen in a wash",
            [shaken.map(run => run[0]), shaken.every(run => run[1] >= 33)],
            [["pouncing", "shakingA", "shakingB", "shakingA", "shakingB", "shakingA",
                "shakingB"], true]);
        // And the window over it grown down over where it sat, told late as
        // the shell is: it falls from where it sat at its own weight, 142 px
        // in 843 ms at 400 cells a second each second, however far niri's
        // spring has that window's edge, and never holds still falling.
        const grown = [Object.assign({}, rows[0], { height: 367 }), movedUp[1]];
        const underIt = Paths.walk({ x: 532, y: 257 }, { x: 532, y: 399 }, among({
            hurried: true, closed: true, on: 7, cols: Paths.columns(grown, 0),
            before: Paths.columns(rows, 0), ahead: 63, frame: 1000 / 120 }));
        const falls = seen(underIt).filter(at => at.beat === "falls");
        expect("the window over it grown down too, it falls by its weight from where it sat",
            [falls[0].y, Math.round(underIt.beats[0].ends), falls.every(at => at.aboard),
                falls.every((at, i) => i === 0 || at.y >= falls[i - 1].y), ends(underIt)],
            [257, 843, true, true, [532, 399]]);
        expect("how far into a scroll: niri's word, heard late and drawn a frame after",
            [MarginCat.behindTold(1000 / 120, 10), MarginCat.behindTold(1000 / 60, null)],
            [43, 42]);
        // Heard to close late, niri's row below already moved up into its
        // place under the cat as the shell last saw the column: it falls
        // ahead of the window over it all the same, never riding the row
        // below down sitting (a builder's nested niri, 2026-11-15: rides,
        // turns, lands).
        const belowInPlace = [rows[0], Object.assign({}, rows[2], { top: 266 })];
        const heardLate = Paths.walk({ x: 532, y: 257 }, { x: 532, y: 399 }, among({
            hurried: true, closed: true, on: 7, cols: Paths.columns(grown, 0),
            before: Paths.columns(belowInPlace, 0), ahead: 63, frame: 1000 / 120 }));
        expect("heard to close once the row below moved into its place, it falls all the same",
            [heardLate.beats.map(beat => beat.name).slice(0, 3),
                posed(heardLate, "falls").every(one => one.pose === "falling"), ends(heardLate)],
            [["falls", "lands", "shakes"], true, [532, 399]]);
        // Every walk the close sets going is the close's, its target moved
        // before its first step or its seat laid out again: the shell walks
        // it as closed under it, even seated on the row below once that
        // moved into place, never as sat on a row that then goes down, which
        // it rides (a builder's nested niri, every gate from 2026-11-17
        // 06:26: rides, turns, lands).
        const closeKept = { on: 7, at: 1000, saw: rows, gone: false, stands: 8,
            seen: belowInPlace };
        const keptHeard = MarginCat.closeHeard(closeKept, 1999);
        expect("a walk the close set going, its target moved, hears the close as at the close",
            [keptHeard.closed, keptHeard.on, keptHeard.before === rows,
                MarginCat.closeHeard(Object.assign({}, closeKept, { on: null }), 1001).on,
                MarginCat.closeHeard(closeKept, 2000).closed,
                MarginCat.closeHeard(closeKept, 2000).before === belowInPlace],
            [true, 7, true, 8, false, true]);
        // A walk that rides nothing is never the close's, and after it the
        // window it stood on gone is closed under it all the same.
        const nullSeen = MarginCat.closeHeard(Object.assign({}, closeKept, { seen: null }),
            1001);
        expect("a walk riding nothing within the close hears none of it; after, its window gone",
            [nullSeen.closed, nullSeen.on, nullSeen.before,
                MarginCat.closeHeard(Object.assign({}, closeKept, { gone: true }), 2000).closed],
            [false, 8, null, true]);
        // Set again partway down its fall, as niri lays the column out: in
        // the window over it grown down, it falls on to the row below, over
        // the windows still and at the speed it had, as the frame it's set
        // off from says how long it has fallen: 43 px down is 464 ms into
        // the 843, so it lands 379 ms on, 3 px down a frame at 60 Hz where a
        // fall begun anew there hung in the air.
        const partway = Paths.setOffFrom(Paths.frame(underIt, 464));
        const midFall = Paths.walk({ x: 532, y: 300 }, { x: 532, y: 399 }, among(
            Object.assign({ hurried: true, closed: keptHeard.closed, on: keptHeard.on,
                cols: Paths.columns(grown, 0), before: Paths.columns(keptHeard.before, 0),
                ahead: 63, frame: 1000 / 120 }, partway)));
        expect("set again partway down its fall, it falls on onto the row below",
            [midFall.beats.map(beat => beat.name).slice(0, 3),
                posed(midFall, "falls").every(one => one.pose === "falling"), ends(midFall)],
            [["falls", "lands", "shakes"], true, [532, 399]]);
        expect("and at the speed it had, never hung in the air where it was set again",
            [Paths.frame(underIt, 464).y, partway.drawnAboard,
                Math.round(partway.drawnFell * 1000), Math.round(midFall.beats[0].ends),
                Paths.frame(midFall, 1000 / 60).y, midFall.beats[0].aboard],
            [300, true, 464, 379, 303, true]);
        // ...and in the row below, risen into the closed one's place, it
        // is set on that row's top, never through its face to the floor
        // and climbing back.
        const risenInto = Paths.walk({ x: 532, y: 300 }, { x: 532, y: 257 }, among({
            hurried: true, closed: true, on: 7, cols: Paths.columns(belowInPlace, 0),
            before: Paths.columns(rows, 0), ahead: 63, frame: 1000 / 120 }));
        expect("set again inside the row below risen into its place, it goes up onto it",
            [risenInto.beats.some(beat => beat.name === "climbs"),
                seen(risenInto).every(at => at.y <= 300), ends(risenInto)],
            [false, true, [532, 257]]);
        const opened = ided.concat([{ id: 9, left: 432, top: 500, width: 400, height: 284,
            column: 1 }]);
        const staysOn = Paths.walk({ x: 532, y: 307 }, { x: 532, y: 7 }, among({
            hurried: true, on: 3, cols: Paths.columns(opened, 0),
            before: Paths.columns(ided, 0) }));
        expect("a window just opened over its row a moment, before niri shrinks it, it stays on",
            staysOn.beats.filter(beat => beat.kind === "falls" || beat.kind === "rides")
                .map(beat => beat.name), []);
    }

    // A key ends a play mid-leap, and its walk home is planned from the
    // air over its window's top: it comes down onto it as the leap would
    // have and lands, never grabbing at a corner or shaking a fall off,
    // however near its window's end it was (Joel, 2026-12-14: "I really
    // don't want my typing stopping anything"; a hop is five cells high).
    function cutShort(expect) {
        const { among } = world();
        const named = way => way.beats.map(beat => beat.name);
        const midHop = Paths.walk({ x: 600, y: 7 - Ways.ROOM_OVER }, { x: 532, y: 7 },
            among({ hurried: true }));
        expect("cut at the top of a hop, it comes down onto its window and lands, then walks",
            [named(midHop).slice(0, 2), midHop.beats[0].to, named(midHop).includes("shakes"),
                named(midHop).includes("grabs")],
            [["falls", "lands"], { x: 600, y: 7 }, false, false]);
        const byTheEnd = Paths.walk({ x: 822, y: 7 - Ways.ROOM_OVER }, { x: 532, y: 7 },
            among({ hurried: true }));
        expect("by its window's end too, where a corner is in reach",
            [named(byTheEnd).slice(0, 2), named(byTheEnd).includes("grabs")],
            [["falls", "lands"], false]);
        const higher = Paths.walk({ x: 600, y: 7 - Ways.ROOM_OVER - 2 }, { x: 532, y: 7 },
            among({ hurried: true }));
        expect("from higher than a leap rises there it falls, and shakes it off",
            named(higher).includes("shakes"), true);
    }

    // Heard late, a resize's ride catches niri's edge up without a jump
    // (VKCF3Z, 2026-11-13 a36e05f9): carried up within two frames in the
    // pose it had, left in the air a fall that sits flush by the time the
    // edge stops, never so far behind that what follows passes through it.
    function ridden(expect) {
        const { spring } = world();
        expect("heard 25 ms and a frame late of a slide, and 30 ms more of a resize",
            [MarginCat.behind(1000 / 60, "slide"), MarginCat.behind(1000 / 60, "resize"),
                MarginCat.behind(1000 / 120, "slide"), MarginCat.behind(1000 / 120, "resize")],
            [42, 72, 33, 63]);
        const hz120 = 1000 / 120;
        const edgeAt = (dy, t) => 400 + dy * MarginCat.slid(t + 40, spring);
        const riding = (dy, more) => {
            const way = Ways.begun({ cell: 1, wide: 8, tall: 8 }, { x: 100, y: 400 });
            Ways.rides(way, { x: 100, y: 400 + dy }, Object.assign({ ms: 191, frame: hz120,
                edge: t => MarginCat.slid(t + 40, spring) }, more ?? {}));
            return Ways.timed(way);
        };
        const each = (route, ends) => {
            const all = [];
            for (let t = 0; t < ends; t++)
                all.push(Object.assign({ t }, Ways.frame(route, t)));
            return all;
        };
        const runs = frames => frames.reduce((all, one) => {
            const last = all[all.length - 1];
            if (last && last.pose === one.pose)
                last.ms += 1;
            else
                all.push({ pose: one.pose, ms: 1 });
            return all;
        }, []);
        const lifted = riding(-300);
        expect("carried up, it starts where it sat", Ways.frame(lifted, 0).y, 400);
        // On the GPU rig at 120 Hz niri drew a resize's frames 16.3 ms apart,
        // so its two frames are never shorter than two at 60 Hz.
        const hz60 = 1000 / 60;
        expect("halfway to the edge a 60 Hz frame in, though it walked at 120",
            Math.round(Ways.frame(lifted, hz60).y), Math.round((400 + edgeAt(-300, hz60)) / 2));
        expect("and on the edge two such frames in, and after",
            [2 * hz60, 3 * hz60, 100].map(t => Math.round(Ways.frame(lifted, t).y)),
            [2 * hz60, 3 * hz60, 100].map(t => Math.round(edgeAt(-300, t))));
        expect("in the pose it had", each(lifted, 191).every(one => one.pose === null), true);
        const dropped = riding(300, { away: true });
        const stops = each(dropped, 191).find(one => 300 - (edgeAt(300, one.t) - 400) < 1).t;
        expect("left in the air, it starts where it sat, and never sinks into the window",
            [Ways.frame(dropped, 0).y, each(dropped, 191).every(one =>
                one.y <= edgeAt(300, one.t) + 1e-6)], [400, true]);
        expect("it sits flush by the time the edge stops",
            Math.abs(Ways.frame(dropped, stops).y - edgeAt(300, stops)) < 0.5, true);
        const falling = runs(each(dropped, 191)).filter(one => one.pose !== null);
        expect("falling in the falling drawing, landing crouched, each seen two frames at 60 Hz",
            [falling.map(one => one.pose), falling.every(one => one.ms >= 33)],
            [["falling", "pouncing"], true]);
        const pressed = riding(300, { away: true, room: 20 });
        expect("never more than its room behind, before what follows passes through it",
            each(pressed, 191).every(one => edgeAt(300, one.t) - one.y <= 20 + 1e-6), true);
        expect("a gap under two cells closes with no pose",
            each(riding(1.5, { away: true }), 191).every(one => one.pose === null), true);

        // Its own motion lands on its own cells, of 2 here,
        // carrying the part-cell a ride leaves it at (RSCH-20261113-24R2QV,
        // finding 1); the ride keeps niri's pixels.
        const stepped = Ways.begun({ cell: 2, wide: 16, tall: 16 }, { x: 101, y: 400 });
        Ways.rides(stepped, { x: 101, y: 413.3 }, { ms: 100, frame: hz120, edge: t => t / 100 });
        Ways.goes(stepped, 160, 413.3);
        Ways.leap(stepped, { x: 175, y: 380.7 }, 2);
        Ways.falls(stepped, { x: 175, y: 431 });
        const byItself = Ways.timed(stepped);
        const cells = v => Math.abs(v / 2 - Math.round(v / 2)) < 1e-6;
        const stepping = each(byItself, byItself.ends).map(one => Object.assign(one,
            { on: byItself.beats.find(beat => one.t < beat.ends) }));
        expect("each frame of its own a whole number of cells from where its beat starts or ends",
            stepping.filter(one => one.on.kind !== "rides").every(one => ["x", "y"].every(axis =>
                cells(one[axis] - one.on.from[axis]) || cells(one[axis] - one.on.to[axis]))),
            true);
        expect("never stepping back to get there",
            stepping.every((one, i) => i === 0 || one.x >= stepping[i - 1].x), true);
        expect("walking flush on the part-cell the ride left it at, and ending where it's going",
            [stepping.filter(one => one.beat === "goes").every(one => one.y === 413.3),
                Ways.frame(byItself, byItself.ends - 1e-6).y, Ways.frame(byItself, byItself.ends).y],
            [true, 431, 431]);
        expect("the ride on niri's own pixels",
            Math.round(Ways.frame(byItself, 50).y * 100), 40665);
    }
}
