// The margin's puppy visiting the cat (Joel, 2026-11-12: "And maybe throw
// in a little puppy too?"), as MarginCatPuppy.js plays it, in Qt's own
// engine: it comes by the screen's edge or drops in over its top, trots to
// the cat, stands, bows, sits as the cat answers with a hop where it sits,
// and goes the way it came, in whole cells, in its own drawings.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings
import "MarginCatGames.js" as Games
import "MarginCatPuppy.js" as Puppy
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
        // The whole visit, worked out once for the three, as each is some
        // 23,500 frames of the cases' minute of processor time.
        const played = Puppy.visit(Seated.sat());
        const visited = frames(played);
        visits(expect, played, visited);
        trots(expect, played, visited);
        drawings(expect, visited);
        ways(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Each millisecond of a visit, the cat and the puppy as the screen
    // would draw them.
    function frames(played) {
        return Array.from({ length: Math.ceil(played.ends) }, (_, t) =>
            ({ cat: Games.frame(played, t), puppy: Puppy.frame(played, t) }));
    }

    // The visit's beats, the cat's answers and where the puppy is in each.
    function visits(expect, played, visited) {
        const beat = name => played.beats.find(each => each.name === name);
        const puppyAt = t => Puppy.frame(played, t);
        const catAt = t => Games.frame(played, t);
        expect("the visit's beats, in order", played.beats.map(each => each.name),
            ["waits", "notices", "eyes", "crouches", "hops", "lands", "looks", "watches"]);
        expect("a puppy play, with no yarn", [played.kind, played.yarn], ["puppy", null]);
        const left = Puppy.visit(Seated.sat({ seat: { x: 500, y: 20 },
            column: { left: 0, top: 30, width: 528 } }));
        expect("it comes from the side with more room", [played.way, left.way], [1, -1]);
        expect("from just behind the screen's edge where her top ends there, facing the cat",
            [puppyAt(0).x, puppyAt(0).y, puppyAt(0).within, puppyAt(0).facing],
            [1001, 20, { left: 0, right: 1000 }, -1]);
        expect("whichever side it comes from",
            [Puppy.frame(left, 0).x, Puppy.frame(left, 0).facing, Puppy.frame(left, 0).within],
            [-9, 1, { left: 0, right: 528 }]);
        const stops = beat("notices").begins;
        expect("and stops two cells short of the cat, standing, as the cat notices it",
            [puppyAt(stops).x, puppyAt(stops).pose, catAt(stops).pose, catAt(stops).facing],
            [110, "puppyStanding", "earFlick", 1]);
        const eyes = beat("eyes");
        // Its drawings through the cat's beat `name`, each as it faces, in the order shown.
        const shows = name => visited.filter(frame => frame.cat.beat === name)
            .map(frame => (frame.puppy.facing < 0 ? "" : "away:") + frame.puppy.pose.slice(5))
            .filter((pose, i, all) => pose !== all[i - 1]);
        expect("it goes down into its bow as the cat eyes it and wags there, as long as she thinks",
            [shows("eyes"), catAt(eyes.begins).pose, eyes.ends - eyes.begins],
            [["CrouchingA", "CrouchingB", "PlayBowing", "PlayBowingWag", "PlayBowing",
                "PlayBowingWag", "PlayBowing"], "tailSwish", 850]);
        const hopping = visited.filter(frame => frame.cat.beat === "hops");
        expect("the cat answers with a hop where it sits; it gets up, sits and looks up after her",
            [Math.min(...hopping.map(frame => frame.cat.y)),
                hopping.every(frame => frame.cat.x === 100),
                shows("crouches"), shows("hops"), shows("lands")],
            [15, true, ["CrouchingB", "Turning", "Settling"], ["LookingUp"], ["Settling"]]);
        expect("and flicks an ear after, the puppy wagging where it sits",
            [catAt(beat("looks").begins).pose, shows("looks")],
            ["earFlick", ["SettlingWag", "Settling", "SettlingWag", "Settling"]]);
        // Joel, 2026-12-15 19:39Z: "i want more attention on the dog". By her each pose
        // was one drawing held, its bow most of a second and its sit a second more.
        const held = [];
        for (const frame of visited.filter(one => !["waits", "watches"].includes(one.cat.beat))) {
            if (held.length === 0 || held[held.length - 1].pose !== frame.puppy.pose)
                held.push({ pose: frame.puppy.pose, ms: 0 });
            held[held.length - 1].ms += 1;
        }
        expect("by the cat no drawing of it is held a third of a second, nor under two frames",
            held.filter(one => one.ms > 333 || one.ms < 33), []);
        const square = ["puppySitting", "puppyCarryingFacing"];
        expect("all its visit it's side on or turned her way, never sat square on to Joel",
            visited.filter(frame => frame.puppy !== null && (square.includes(frame.puppy.pose)
                || frame.puppy.pose.startsWith("puppyWaiting"))).length, 0);
        const going = visited.filter(frame => frame.cat.beat === "watches");
        expect("then it gets up, turns about and trots back behind the edge as the cat watches",
            [shows("watches").slice(0, 5), going[going.length - 1].puppy.x,
                going[going.length - 1].puppy.x >= going[going.length - 1].puppy.within.right],
            [["Turning", "Veering", "away:Veering", "away:Turning", "away:TrottingA"], 1000,
                true]);
        // Up from its bow and up from its sit it stood side on first, so it swung side on,
        // three quarters round, side on by turns (Joel, 2026-12-16 06:19Z: "the puppy
        // needs more attention on the quality of its animations and natural flow").
        const sideOn = name => shows(name).filter(pose => pose.endsWith("Standing")).length;
        expect("between its bow, its sit and its way off it turns once, never side on between",
            [sideOn("crouches"), sideOn("looks"), sideOn("watches")], [0, 0, 0]);
        const turned = going.filter(frame => !frame.puppy.pose.startsWith("puppyTrotting"));
        expect("turning where it stood, moved not a cell until it trots",
            [turned.length, turned.every(frame => frame.puppy.x === 110)], [310, true]);
        expect("and is gone once the visit's done, the cat where it sat",
            [puppyAt(played.ends), played.to, catAt(played.ends).done],
            [null, { x: 100, y: 20 }, true]);
        expect("the cat never leaves its seat",
            visited.every(frame => frame.cat.x === 100), true);
        // Joel, 2026-12-16 06:19Z: "the puppy needs more attention on the quality of its
        // animations and natural flow of what it does". All its way in and all its way off
        // she sat staring out past it. Which way her eyes are as she's drawn at `t` of
        // `visit`: her drawing's own way, turned where she's mirrored.
        const gazes = (visit, t) => {
            const one = Games.frame(visit, t);
            const drawn = { lookingOver: 1, lookingAbout: -1 }[one.pose] ?? 0;
            return one.facing > 0 ? -drawn : drawn;
        };
        const goes = visit => visit.beats.find(each => each.name === "watches").begins;
        const here = visit => visit.beats.find(each => each.name === "waits").ends;
        expect("her eyes go to it as it nears and follow it as it sets off, on either side of her",
            [gazes(played, here(played) - 1), gazes(played, goes(played)),
                gazes(left, here(left) - 1), gazes(left, goes(left))], [1, 1, -1, -1]);
        expect("while it's far off she looks out front: they're on it a second and a half each way",
            [gazes(played, here(played) - 1510), gazes(played, here(played) - 1490),
                gazes(played, goes(played) + 1800), gazes(played, goes(played) + 1820)],
            [0, 1, 1, 0]);
        expect("the theme's slowdown stretches all of it",
            Puppy.visit(Seated.sat({ slowdown: 2 })).ends, played.ends * 2);
        // Its gap and itself, ten cells, take a column 23 across from 95,
        // the cat at 100 and 8 across.
        const roomed = width => Puppy.visit(Seated.sat({ column: { left: 95, top: 30, width } }));
        expect("with room beside the cat for just it and its gap, a visit; a cell less, none",
            [roomed(23)?.kind, roomed(22)], ["puppy", null]);
        expect("nor without a seat", Puppy.visit(Seated.sat({ seat: null })), null);
    }

    // Its trot: in whole cells, at the pace the cat walks a way that long,
    // a drawing for every two or three cells, its eight in their order
    // (Joel, 2026-12-14, of the four it walked in: "the puppy while walking
    // looks like shit"), and none shown for less than two frames at 60 Hz.
    function trots(expect, played, both) {
        const all = both.map(frame => frame.puppy);
        const waits = played.beats[0];
        expect("its trot in at the cat's hurry, 891 cells at 60 a second",
            waits.ends - waits.begins, 14850);
        const near = Puppy.visit(Seated.sat({ column: { left: 92, top: 30, width: 48 },
            across: 140 }));
        expect("a short way at an amble, never quicker than the cat's",
            near.beats[0].ends - near.beats[0].begins, 31 / 30 * 1000);
        expect("in whole cells",
            all.every(puppy => puppy !== null && Number.isInteger(puppy.x)), true);
        const fine = Puppy.visit(Seated.sat({ grain: 0.5 }));
        const halves = Array.from({ length: Math.ceil(fine.beats[0].ends) },
            (_, t) => Puppy.frame(fine, t).x * 2);
        expect("and by the cat's own pixels, half a cell, where her screen says them",
            [halves.every(Number.isInteger), halves.some(x => x % 2 !== 0)], [true, true]);
        const order = ["A", "AOn", "B", "BOn", "C", "COn", "D", "DOn"]
            .map(on => "puppyTrotting" + on);
        const coming = all.slice(0, Math.ceil(waits.ends));
        // Each drawing it takes on is the next in its trot's order, after a
        // whole stride of three cells; only the first, at the edge, may be
        // short.
        const strode = [];
        for (const [t, puppy] of coming.entries()) {
            if (t === 0 || puppy.pose !== coming[t - 1].pose)
                strode.push({ pose: puppy.pose, cells: new Set() });
            strode[strode.length - 1].cells.add(puppy.x);
        }
        const unordered = strode.filter((one, i) => i > 0 && order.indexOf(one.pose)
            !== (order.indexOf(strode[i - 1].pose) + 1) % order.length);
        expect("a new drawing each three cells it covers, its trot's eight in order",
            [unordered.length, strode.slice(1).every(one => one.cells.size === 3)],
            [0, true]);
        // However long its way in, the drawing it arrives in shows for a
        // whole stride, any short one left behind the room's edge, where at
        // these widths strides measured from the edge left it 1 or 2 cells;
        // and it's the drawing before its standing, so one pair of legs
        // moves into the stand, never both, where its drawings taken in
        // turn from the edge had one of these widths arrive both pairs away
        // and two in the standing. From either side, since its cells round
        // the other way coming in from the left.
        const arrivals = [];
        const sides = width => [Seated.sat({ column: { left: 92, top: 30, width } }),
            Seated.sat({ seat: { x: 892, y: 20 }, column: { left: 908 - width, top: 30, width } })];
        // Both sides of each width, joined by hand, since Quickshell's
        // JavaScript has no flatMap.
        // From 80 to 102 across its way in is 63 to 85 cells, trotted at a
        // stride of two; from 200, at three.
        const widths = [80, 81, 82, 100, 101, 102, 200, 201, 202, 203, 204, 205];
        const inwards = widths.map(sides)
            .reduce((all, pair) => all.concat(pair), []).map(Puppy.visit);
        expect("its ways in trotted at a stride of two and of three",
            Array.from(new Set(inwards.map(inward => inward.puppy.stride))).sort(), [2, 3]);
        for (const inward of inwards) {
            const trotted = Array.from({ length: Math.ceil(inward.beats[0].ends) },
                (_, t) => Puppy.frame(inward, t));
            const arrives = trotted[trotted.length - 1].pose;
            let first = trotted.length - 1;
            while (first > 0 && trotted[first - 1].pose === arrives)
                first -= 1;
            const cellsShown = new Set(trotted.slice(first).map(puppy => puppy.x)).size;
            const stands = Puppy.frame(inward, inward.beats[1].begins).pose;
            if (cellsShown !== inward.puppy.stride || arrives !== "puppyTrottingAOn"
                || stands !== "puppyStanding")
                arrivals.push({ way: inward.way, cellsShown, arrives, stands });
        }
        expect("arriving in a whole stride, the one before its stand, however far it came",
            arrivals, []);
        expect("its trot all eight drawings", Array.from(new Set(coming.map(puppy =>
            puppy.pose))).sort(), order.slice().sort());
        const runs = [];
        for (const [t, puppy] of all.entries()) {
            if (t === 0 || puppy.pose !== all[t - 1].pose)
                runs.push(0);
            runs[runs.length - 1] += 1;
        }
        expect("no drawing shows for less than two frames at 60 Hz",
            Math.min(...runs.slice(1, -1)) >= 33, true);
        // At every pace from an amble to a hurry, a stride rounded up from
        // what its pace covers in STRIDE_SECONDS lasts at least as long.
        const brief = [];
        for (let cells = 1; cells <= 2000; cells += 1) {
            const one = Puppy.trot(cells);
            const pace = cells / (one.ms / 1000);
            if ((one.stride / pace) * 1000 < 1000 / 30)
                brief.push(cells);
        }
        expect("at any pace, a drawing lasts two frames at 60 Hz", brief.slice(0, 3), []);
        const moved = both.map((frame, t) => Object.assign({ t }, frame))
            .filter(frame => frame.t > 0 && frame.puppy.x !== all[frame.t - 1].x);
        // Its last cell in, onto `near`, is drawn on the first frame of the
        // notice, and none after it.
        const noticed = played.beats.find(beat => beat.name === "notices");
        expect("and moves only while it trots in and off",
            [Array.from(new Set(moved.map(frame => frame.cat.beat))).sort(),
                moved.filter(frame => frame.cat.beat === "notices"
                    && frame.t > Math.ceil(noticed.begins)).length],
            [["notices", "waits", "watches"], 0]);
    }

    // Its ways onto her top and off it where her room doesn't end at the
    // screen's edge (Joel, 2026-12-16 06:19Z: "i see things like balls and
    // butterflies disappearing at a window edge instead of a screen edge"):
    // it came out of open desktop at her top's end, and went back into it.
    function ways(expect) {
        const each = played => Array.from({ length: Math.ceil(played.ends) }, (_, t) =>
            ({ beat: Games.frame(played, t).beat, puppy: Puppy.frame(played, t) }));
        const shows = (all, name) => all.filter(frame => frame.beat === name)
            .map(frame => (frame.puppy.facing < 0 ? "" : "away:") + frame.puppy.pose.slice(5))
            .filter((pose, i, poses) => pose !== poses[i - 1]);
        const mid = Puppy.visit(Seated.sat({ column: { left: 0, top: 30, width: 600 } }));
        const dropped = each(mid);
        const first = dropped[0].puppy;
        expect("by an end out in the screen it drops in from wholly over the screen's top",
            [first.y + 8 <= 0, first.x + 8 <= 600, first.within,
                shows(dropped, "waits").slice(0, 5)],
            [true, true, { left: 0, right: 600 }, ["DroppingA", "DroppingB", "Landing",
                "StandingWag", "TrottingB"]]);
        const fall = dropped.filter(frame => frame.puppy.pose.startsWith("puppyDropping"))
            .map(frame => frame.puppy.y);
        // From 8 over the screen's top to her top at 20, its upper half ends at 6.
        expect("falling faster the further it has fallen, and never moving along as it falls",
            [fall.every((y, i) => i === 0 || y >= fall[i - 1]),
                fall.filter(y => y < 6).length > 2 * fall.filter(y => y >= 6).length,
                new Set(dropped.slice(0, fall.length).map(frame => frame.puppy.x)).size],
            [true, true, 1]);
        const falls = more => {
            const one = each(Puppy.visit(Seated.sat(Object.assign({
                column: { left: 0, top: 30, width: 600 } }, more))));
            return one.filter(frame => frame.puppy.pose.startsWith("puppyDropping")).length;
        };
        expect("a fall of its own height takes 150 ms, and the longest 600",
            [falls({ seat: { x: 100, y: 0 } }), falls({ seat: { x: 100, y: 500 } })], [150, 600]);
        const landed = dropped.filter(frame => frame.beat === "waits"
            && frame.puppy.pose.startsWith("puppyTrotting"));
        const next = landed.findIndex(frame => frame.puppy.pose !== landed[0].puppy.pose);
        const stride = new Set(landed.slice(0, next).map(frame => frame.puppy.x)).size;
        expect("landed it's squashed, swings its tail once and sets off in a whole stride",
            [dropped.filter(frame => frame.puppy.pose === "puppyLanding").length,
                dropped.filter(frame => frame.puppy.pose === "puppyStandingWag").length,
                landed[0].puppy.y, stride], [90, 90, 20, mid.puppy.stride]);
        const last = dropped[dropped.length - 1].puppy;
        expect("and it goes where it came by a gather and a spring up over the screen's top",
            [shows(dropped, "watches").slice(-2), last.y + 8 <= 0, last.x === first.x],
            [["away:Squatting", "away:Springing"], true, true]);
        const kept = each(Puppy.visit(Seated.sat({ keeps: [{ from: 700, to: 1000 }] })));
        expect("as it does where what she keeps off ends her room short of her top's end",
            [kept[0].puppy.pose, kept[0].puppy.x + 8 <= 700], ["puppyDroppingA", true]);
        const by = Puppy.visit(Seated.sat({ column: { left: 0, top: 30, width: 990 } }));
        const bounded = each(by);
        const over = bounded.filter(frame => frame.puppy.pose === "puppyBounding"
            && frame.beat === "waits");
        expect("an end within its length and a half of the screen's edge it bounds to from past it",
            [bounded[0].puppy.x >= 1000, bounded[0].puppy.within, shows(bounded, "waits")[0],
                over.every(frame => frame.puppy.x + 4 > 990),
                Math.min(...over.map(frame => frame.puppy.y)), shows(bounded, "watches").pop()],
            [true, { left: 0, right: 1000 }, "Bounding", true, 18, "away:Bounding"]);
        const wide = each(Puppy.visit(Seated.sat({ column: { left: 0, top: 30, width: 980 } })));
        expect("and a wider gap than that it never bounds: it drops in beside the end",
            [wide[0].puppy.pose, wide.filter(frame => frame.puppy.pose === "puppyBounding").length],
            ["puppyDroppingA", 0]);
    }

    // Each pose it takes is one of the theme's drawings, which the screen
    // turns the way it faces (MarginCat.companionDrawn, as the yarn's): the
    // same stride trotting off is the mirror of its trotting in.
    function drawings(expect, visited) {
        const shown = visited.map(frame => frame.puppy);
        const posed = new Set(shown.map(puppy => puppy?.pose));
        posed.delete(undefined);
        expect("every pose it takes is drawn",
            Array.from(posed).filter(pose => (Drawings.poses[pose] ?? []).length === 0), []);
        const drawn = facing => MarginCat.companionDrawn(MarginCat.companionLooks(
            shown.find(puppy => puppy?.facing === facing && puppy.pose === "puppyTrottingA")),
            Drawings.poses);
        const mirrored = drawn(-1).map(row => row.split("").reverse().join(""));
        expect("and turned the way it faces, off as it trots back",
            [JSON.stringify(drawn(1)) === JSON.stringify(mirrored),
                JSON.stringify(drawn(1)) === JSON.stringify(drawn(-1))], [true, false]);
    }
}
