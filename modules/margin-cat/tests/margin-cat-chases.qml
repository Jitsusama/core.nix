// The margin cat at a run (MarginCatRuns.js) and its plays that cover ground
// (MarginCatChases.js): hops along its window's top, a dash to the far end
// and back, and a butterfly it runs after and pounces at (Joel, 2026-12-14:
// "hopping around, chasing string, dashing around", "definitely chasing
// after whichever window is active when switching"), and that it runs
// nowhere else (the same day, once he'd seen it gallop after the keys: "i
// don't want her running at an insane pace unless she is chasing
// somethiyng"). Each is a way of the
// walk's own beats, so it keeps the rules a walk keeps: whole cells, and no
// drawing seen for less than two frames at 60 Hz; and a run never slides,
// its paws turning for as long as it moves (Joel, 2026-11-14 17:19: "i
// never want the kitty to skid into place, i always want to see its paws
// moving when it is walking or running"). Last, the quiet plays it makes
// where it sits, even while he types ("licking herself, scratching"). Run
// in Qt's own JavaScript
// engine, the one the shell runs it in: the
// `the-margin-cat-sits-above-its-column` check copies modules/margin-cat's
// scripts beside this file and runs `qml -platform offscreen
// margin-cat-chases.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatChases.js" as Chases
import "MarginCatDrawings.js" as Drawings
import "MarginCatGames.js" as Games
import "MarginCatPaths.js" as Paths
import "MarginCatPlays.js" as Plays
import "MarginCatPosed.js" as Posed
import "MarginCatRuns.js" as Runs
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

    readonly property var gallop: ["runningA", "runningB", "runningC", "runningD"]

    function run() {
        const failures = [];
        const expect = (name, got, want) => {
            if (JSON.stringify(got) !== JSON.stringify(want))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };
        gallops(expect);
        follows(expect);
        hops(expect);
        dashes(expect);
        butterflies(expect);
        drawn(expect);
        comes(expect);
        grooms(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Each millisecond of a play, as the screen would draw it.
    function frames(played) {
        return Array.from({ length: Math.ceil(played.ends) }, (_, t) => Games.frame(played, t));
    }

    // How long each drawing of `of` holds, in ms, one after another.
    function held(all, of) {
        const runs = [];
        for (const [t, frame] of all.entries()) {
            if (t === 0 || of(frame) !== of(all[t - 1]))
                runs.push(0);
            runs[runs.length - 1] += 1;
        }
        return runs;
    }

    // Whether `all` only ever moves while it's drawn in a gallop's drawing
    // or a leap's, or draws back into its crouch and wiggles there, so
    // nothing held still slides it along. A beat's first frame is where
    // the beat before it ended, which is that beat's last step.
    function neverSlides(all) {
        const moving = [...gallop, "leaping", "tucked", "falling"];
        return all.every((frame, t) => t === 0 || frame.x === all[t - 1].x
            || frame.beat !== all[t - 1].beat || moving.includes(frame.pose)
            || frame.beat === "crouches" || frame.beat === "wiggles");
    }

    // A run's leg: a gallop's four drawings by the clock, at 120 cells a
    // second at the most, lasting a whole number of them.
    function gallops(expect) {
        const leg = Runs.leg(120, 1, "runs");
        expect("a run goes 120 cells in a second, a whole number of its drawings",
            [leg.ms, leg.ms % 50, leg.kind, leg.ease, leg.name], [1000, 0, "holds", null, "runs"]);
        expect("its drawings turn each 50 ms, three frames at 60 Hz, in a gallop's order",
            [0, 49, 50, 100, 150, 200].map(ms => leg.posed(ms)),
            ["runningA", "runningA", "runningB", "runningC", "runningD", "runningA"]);
        expect("a short one is a whole gallop at the least", Runs.leg(12, 1, "runs").ms, 200);
        expect("the theme's slowdown slows its paws with its ground",
            [99, 100].map(ms => Runs.leg(12, 2, "runs").posed(ms)), ["runningA", "runningB"]);
    }

    // A walk after the keys to a window far along the same top: it turns,
    // thinks and crouches back as any walk does, then walks the way,
    // however far, at a trot at the most and never in a gallop, every
    // part of it moving, and stands where it stops.
    function follows(expect) {
        const cat = more => Object.assign({ cell: 1, ratio: 1, wide: 8, tall: 8, air: 1,
            pause: 200 }, more);
        const on = x => ({ x, y: 0 });
        const walked = Paths.walk(on(100), on(700), cat());
        expect("it sets off after the window he switches to within a third of a second",
            MarginCat.RESTS <= 334, true);
        expect("a long way after the keys has a walk's own beats",
            walked.beats.map(beat => beat.name),
            ["turns", "thinks", "crouches", "goes", "lands"]);
        const going = walked.beats.find(beat => beat.name === "goes");
        const all = [];
        for (let t = Math.ceil(going.begins); t < going.ends; t += 1)
            all.push(Paths.frame(walked, t));
        const across = Paths.walk(on(0), on(1400), cat());
        const crossing = across.beats.find(beat => beat.name === "goes");
        const crossed = [];
        for (let t = Math.ceil(crossing.begins); t < crossing.ends; t += 1)
            crossed.push(Paths.frame(across, t).pose);
        expect("after the keys she walks however far, never in a gallop's drawings",
            [Array.from(new Set(all.map(frame => frame.pose))).sort(),
                crossed.some(pose => gallop.includes(pose))],
            [["walkingA", "walkingB", "walkingC", "walkingD"], false]);
        expect("at a trot at the most, 60 cells a second, never an insane pace",
            [going.ends - going.begins >= 600000 / 60,
                crossing.ends - crossing.begins >= 1400000 / 60], [true, true]);
        expect("in whole cells, never back, onto its seat and no further",
            [all.every(frame => Number.isInteger(frame.x)),
                all.every((frame, t) => t === 0 || frame.x >= all[t - 1].x),
                Paths.frame(walked, walked.ends).x], [true, true, 700]);
        // Each stride is drawn twice, its own drawing and the one between
        // it and the next, so her walk is eight drawings in order.
        expect("a stride is its own drawing, and from half its ground the one a step on",
            [0, 0.49, 0.5, 0.99, 1.2].map(into => Posed.stepsOn("walkingA", into)),
            ["walkingA", "walkingA", "walkingAOn", "walkingAOn", "walkingAOn"]);
        const eight = ["walkingA", "walkingAOn", "walkingC", "walkingCOn", "walkingB",
            "walkingBOn", "walkingD", "walkingDOn"];
        const steps = all.map(frame => frame.drawing)
            .filter((drawing, t, drawings) => t === 0 || drawing !== drawings[t - 1]);
        const paced = all.filter(frame => frame.atPace);
        expect("her walk is eight drawings in order, each of them drawn",
            [steps.slice(2, -2).every((drawing, i, mid) => i === 0
                || eight.indexOf(drawing) === (eight.indexOf(mid[i - 1]) + 1) % 8),
                eight.every(drawing => Drawings.poses[drawing]?.length === 32)], [true, true]);
        expect("at her trot each shows three frames at 60 Hz, three cells on",
            [Math.min(...held(paced, frame => frame.drawing).slice(1, -1)),
                Math.max(...held(paced, frame => frame.drawing).slice(1, -1))], [50, 50]);
        // Where she turns and thinks she stands, a drawing of its own,
        // rather than a stride of her walk frozen.
        const thinks = walked.beats.find(beat => beat.name === "thinks");
        expect("where she stops to turn or think she stands, all four paws under her",
            [Paths.frame(walked, 67).drawing, Paths.frame(walked, thinks.begins + 1).drawing,
                Paths.frame(walked, thinks.begins + 1).pose, Drawings.poses.standing.length],
            ["standing", "standing", "walkingB", 32]);
        // Between facing Joel as she sits and in profile as she stands or
        // crouches she's drawn half turned, sat still with her chest up and
        // her head half round, so neither is snapped to (Joel, 2026-12-14:
        // "ensure every frame transition looks beautiful").
        const drawings = (route, from, to) => [from, to].map(t => Paths.frame(route, t).drawing);
        const lands = walked.beats[walked.beats.length - 1];
        expect("getting up from her sit she's half turned for four frames, then stands",
            [drawings(walked, 0, 65), drawings(walked, 66, 139), Paths.frame(walked, 0).pose,
                Drawings.poses.halfTurned.length],
            [["halfTurned", "halfTurned"], ["standing", "standing"], "walkingB", 32]);
        expect("sitting down she's crouched, then half turned for her last four frames",
            [drawings(walked, lands.begins, lands.ends - 67),
                drawings(walked, lands.ends - 66, lands.ends - 1),
                Paths.frame(walked, lands.ends - 1).pose],
            [["pouncing", "pouncing"], ["halfTurned", "halfTurned"], "pouncing"]);
        const between = walked.beats.find(beat => beat.name === "crouches");
        expect("and never between two drawings in profile, as her stand and her crouch",
            drawings(walked, between.begins, between.ends - 1), ["pouncing", "pouncing"]);
        const again = Paths.walk(on(150), on(50), cat({ facing: -1, facedIn: -1,
            drawnIn: "walkingA", drawnInto: 0.2 }));
        expect("nor set off again mid-stride the way she was going, when she wasn't sat",
            [again.beats[0].name, Paths.frame(again, 0).drawing], ["turns", "walkingA"]);
        // Turned back mid-stride she was mirrored in the one frame, her head leaping from
        // one end of her square to the other. She turns about through her front as she
        // does sat: facing him, then half round, then in the stride she goes on from
        // (Joel, 2026-12-14: "ensure every frame transition looks beautiful").
        const turnsBack = Paths.walk(on(150), on(50), cat({ hurried: true, facing: 1,
            facedIn: 1, drawnIn: "walkingA", drawnInto: 0.2 }));
        expect("turned back mid-stride she turns about through her front, never mirrored at once",
            [turnsBack.beats[0].name, drawings(turnsBack, 0, 32), drawings(turnsBack, 33, 98),
                Paths.frame(turnsBack, 99).drawing, Paths.frame(turnsBack, 0).facing],
            ["turns", ["turnedAbout", "turnedAbout"], ["halfTurned", "halfTurned"], "walkingA",
                -1]);
        const quick = Paths.walk(on(100), on(700), cat({ slowdown: 0.5 }));
        expect("nor where a hold is too short to show its own drawing besides",
            [quick.beats[0].ends < 99, Paths.frame(quick, 0).drawing], [true, "standing"]);
        // Sat turned one way and setting off the other she's turned about
        // first: facing him in the middle of her square, her tail swung
        // behind her, so it's carried round her and never jumps from one
        // side of her to the other (Joel, 2026-12-14: "I want to make sure
        // that things don't ever just pop into view").
        const back = Paths.walk(on(700), on(100), cat({ facedIn: 1 }));
        expect("sat turned the other way she turns about, then half round, then stands",
            [drawings(back, 0, 32), drawings(back, 33, 98), Paths.frame(back, 99).drawing,
                Drawings.poses.turnedAbout.length],
            [["turnedAbout", "turnedAbout"], ["halfTurned", "halfTurned"], "standing", 32]);
        const same = Paths.walk(on(700), on(100), cat({ facedIn: -1 }));
        expect("and sat turned the way she goes she only turns half round",
            drawings(same, 0, 65), ["halfTurned", "halfTurned"]);
        // It flies in from her right, where there's the more room.
        const sat = Chases.play("butterfly", Seated.sat({ facedIn: 1 }));
        const turned = Chases.play("butterfly", Seated.sat({ facedIn: -1 }));
        const watch = route => route.beats.find(beat => beat.facing !== route.beats[0].facing);
        expect("a play begins turned the way she sat, and she turns about only to play",
            [sat.beats[0].facing, turned.beats[0].facing, watch(sat) === undefined,
                Games.frame(turned, watch(turned).begins - 1).drawing,
                Games.frame(turned, watch(turned).begins).drawing !== "turnedAbout"],
            [1, -1, true, "turnedAbout", true]);
        expect("it stops on its seat and crouches, never sliding in",
            [Paths.frame(walked, going.ends).pose, Paths.frame(walked, going.ends).x],
            ["pouncing", 700]);
    }

    // Hops along its window's top: each from a crouch, half its length
    // on and four cells up, to a crouch, three where there's room.
    function hops(expect) {
        const played = Chases.play("hops", Seated.sat());
        const all = frames(played);
        expect("hops' beats, in order, three of them", played.beats.map(each => each.name),
            ["crouches", "hops", "lands", "crouches", "hops", "lands", "crouches", "hops",
                "lands"]);
        expect("toward the more room, eight cells each, ending where it lands",
            [played.way, played.to, Chases.play("hops", Seated.sat({ seat: { x: 900, y: 20 } })).to],
            [1, { x: 124, y: 20 }, { x: 876, y: 20 }]);
        // Four cells is a cell under what her leap's drawings leave clear over
        // her ears (margin-cat-games.qml), so a hop on the screen's top row
        // rises its whole height and is never cut by its edge (Joel,
        // 2026-12-14: "the cat's jump looks very low").
        expect("no higher than her leap's drawings leave clear over her ears",
            [["leaping", "tucked", "falling"].every(name => Chases.HOPS.rises * MarginCat.FINE
                <= MarginCat.clearOver(Drawings.poses[name])),
                all.filter(frame => frame.beat === "hops").every(frame => frame.clears)],
            [true, true]);
        expect("each rising four cells and landing on the top again",
            [Math.min(...all.map(frame => frame.y)), all[all.length - 1].y], [16, 20]);
        expect("in whole cells, no drawing for less than two frames at 60 Hz",
            [all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)),
                Math.min(...held(all, frame => frame.pose).slice(1, -1)) >= 33], [true, true]);
        expect("with room for two, two",
            Chases.play("hops", Seated.sat({ column: { left: 90, top: 30, width: 34 } }))
                .beats.filter(each => each.name === "hops").length, 2);
        expect("with room for one, no hops at all",
            Chases.play("hops", Seated.sat({ column: { left: 95, top: 30, width: 20 } })), null);
    }

    // A dash: it eyes the far end, gathers itself, runs for it and stops
    // dead a length short; looks about, turns, and runs back past where
    // it sat.
    function dashes(expect) {
        const played = Chases.play("dash", Seated.sat());
        const all = frames(played);
        expect("a dash's beats, in order", played.beats.map(each => each.name),
            ["notices", "eyes", "crouches", "wiggles", "wiggles", "wiggles", "wiggles", "runs",
                "lands", "looks", "turns", "runs", "lands", "looks"]);
        const [out, back] = played.beats.filter(each => each.name === "runs");
        const ran = all.filter(frame => frame.beat === "runs");
        expect("from the cell it drew back to, 240 cells at the most, two seconds' run",
            [out.from.x, out.to.x - out.from.x, out.ends - out.begins <= 240000 / 120 + 50],
            [99, 240, true]);
        expect("and back past where it sat, 32 cells, facing the way it ran",
            [back.to.x - out.from.x, played.to, back.facing], [-32, { x: 67, y: 20 }, -1]);
        expect("each run in a gallop's drawings, its paws turning the whole way",
            [Array.from(new Set(ran.map(frame => frame.pose))).sort(),
                Math.max(...held(ran, frame => frame.pose)) <= 50], [gallop, true]);
        expect("it stops crouched at each end, and never slides",
            [all.find(frame => frame.beat === "lands").pose, neverSlides(all)],
            ["pouncing", true]);
        expect("in whole cells, no drawing for less than two frames at 60 Hz",
            [all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)),
                Math.min(...held(all, frame => frame.pose).slice(1, -1)) >= 33], [true, true]);
        const narrow = Chases.play("dash", Seated.sat({ seat: { x: 20, y: 20 },
            column: { left: 0, top: 30, width: 200 } }));
        expect("on a narrow window it stops a length short of the end, and the cell it drew back",
            200 - (narrow.beats.find(each => each.name === "runs").to.x + 8), 17);
        expect("and runs back no further than its window's other end",
            [narrow.to, Chases.play("dash", Seated.sat({ seat: { x: 2, y: 20 } })).to],
            [{ x: 0, y: 20 }, { x: 0, y: 20 }]);
        expect("the theme's slowdown stretches all of it",
            Chases.play("dash", Seated.sat({ slowdown: 2 })).ends, played.ends * 2);
        expect("with under three lengths to run, no dash",
            Chases.play("dash", Seated.sat({ column: { left: 90, top: 30, width: 60 } })), null);
    }

    // The butterfly (Joel, 2026-12-14, of the string drawn for his "chasing
    // string": "there was also something that looked like a snake or
    // something? not a fan of that"): it flies in over the screen's edge to
    // come down by its paws, flits away as it reaches for it, and each time
    // the cat runs after it and leaps at it, it's off again; then it flies
    // off. It's never pinned.
    function butterflies(expect) {
        const played = Chases.play("butterfly", Seated.sat());
        const all = frames(played);
        const round = ["follows", "runs", "crouches", "wiggles", "wiggles", "wiggles", "wiggles",
            "leaps", "lands"];
        expect("the butterfly's beats, in order, three rounds of it",
            played.beats.map(each => each.name),
            ["waits", "notices", "eyes", "bats", ...round, ...round, ...round, "sends"]);
        const of = name => all.filter(frame => frame.beat === name);
        // Joel, 2026-12-16: "i see things like balls and butterflies disappearing at a
        // window edge instead of a screen edge". Her window here ends at 400 and at 300.
        const narrow = frames(Chases.play("butterfly",
            Seated.sat({ column: { left: 0, top: 30, width: 400 } })));
        const leftward = frames(Chases.play("butterfly", Seated.sat({ seat: { x: 700, y: 20 },
            column: { left: 300, top: 30, width: 500 } })));
        const ends = them => [them[0].yarn.x, them[them.length - 1].yarn.x, them[0].yarn.within];
        expect("the butterfly flies in over the screen's edge, not her window's, and off over it",
            [ends(narrow), ends(leftward)],
            [[1000, 999, { left: 0, right: 1000 }], [-8, -7, { left: 0, right: 1000 }]]);
        expect("and it's drawn all the way there, past her window's side",
            [narrow.some(frame => frame.yarn.x > 400 && frame.yarn.x < 992),
                leftward.some(frame => frame.yarn.x < 292 && frame.yarn.x > 0)], [true, true]);
        expect("to come down two cells short of its paws as the cat sits",
            [of("notices")[0].yarn.x, of("waits")[0].pose], [110, "sitting"]);
        const flying = ["butterflyHalf", "butterflyOpen", "butterflyUp"];
        const perched = ["butterfly", "butterflyFanned"];
        const shown = these => Array.from(new Set(these.map(frame => frame.yarn.pose))).sort();
        expect("drawn as a butterfly, its wings beating as it flies",
            [shown(all), shown(of("follows"))], [[...perched, ...flying], flying]);
        // Joel, 2026-12-16: "it often still reminds me of a beetle" (it rested
        // seen from above, its wings spread flat on the ground).
        expect("perched its wings are shut over its back, parted a moment, never spread flat",
            [shown([...of("notices"), ...of("eyes"), ...of("wiggles")]),
                held([...of("notices"), ...of("eyes")], frame => frame.yarn.pose)],
            [perched, [500, 240, 50]]);
        expect("it flies six cells off the ground, up from where it rested and down to rest",
            [Math.min(...of("follows").map(frame => frame.yarn.y)), of("follows")[0].yarn.y,
                of("eyes").every(frame => frame.yarn.y === 20),
                all.some(frame => frame.yarn.thread !== undefined)], [14, 20, true, false]);
        // Flying in and off it's up already as it crosses the screen's edge, never
        // along the ground there, and its wings beat by the clock, 60 ms a
        // drawing or within half of that, so it never glides on still wings
        // as it slows (a review, 2026-12-15).
        const inRoom = of("sends").filter(frame => frame.yarn.x < 1000);
        expect("it flies in over the edge six cells up and off over it as high",
            [of("waits")[0].yarn.y, inRoom[inRoom.length - 1].yarn.y,
                of("waits")[of("waits").length - 1].yarn.y, of("sends")[0].yarn.y],
            [14, 14, 20, 20]);
        let run = 0;
        let longest = 0;
        for (const [t, frame] of all.entries()) {
            const same = t > 0 && frame.yarn.y < 20 && all[t - 1].yarn.pose === frame.yarn.pose;
            run = same ? run + 1 : 0;
            longest = Math.max(longest, run);
        }
        expect("off the ground its wings never hold still longer than a beat and a half",
            longest <= 90, true);
        const lands = of("lands");
        const landed = [lands[0], lands[lands.length - 1]];
        expect("it flits three of the cat's lengths on each time, and no nearer",
            [of("eyes")[0].yarn.x, ...Array.from(new Set(lands.map(frame => frame.yarn.x)))],
            [110, 158, 206, 254]);
        expect("the cat runs after it and lands at it, its front paws on its square, each time",
            [landed.map(frame => frame.yarn.x - frame.x), played.to], [[4, 4], { x: 250, y: 20 }]);
        expect("running in a gallop's drawings, never sliding",
            [Array.from(new Set(of("runs").map(frame => frame.pose))).sort(), neverSlides(all)],
            [gallop, true]);
        // She bolts straight from watching it, sat, with no stand between, so
        // her watch's last frames are the half turn (Joel, 2026-12-14: "ensure
        // every frame transition looks beautiful").
        const flits = played.beats.find(each => each.name === "follows");
        const drawnAt = t => Games.frame(played, t).drawing;
        expect("from watching it flit she turns half round for four frames, then bolts",
            [drawnAt(flits.ends - 67), drawnAt(flits.ends - 66), drawnAt(flits.ends - 1),
                drawnAt(flits.ends)],
            ["earFlick", "halfTurned", "halfTurned", "runningA"]);
        expect("then it flies off over the edge as the cat sits",
            [of("sends")[of("sends").length - 1].yarn.x > 990, of("sends")[0].pose,
                Games.frame(played, played.ends).yarn], [true, "sitting", null]);
        expect("the cat and the butterfly each move in whole cells",
            all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)
                && Number.isInteger(frame.yarn.x) && Number.isInteger(frame.yarn.y)), true);
        expect("no drawing of either shows for less than two frames at 60 Hz",
            [Math.min(...held(all, frame => frame.pose).slice(1, -1)) >= 33,
                Math.min(...held(all, frame => frame.yarn.pose).slice(1, -1)) >= 33],
            [true, true]);
        const rounds = width => Chases.play("butterfly",
            Seated.sat({ column: { left: 90, top: 30, width } }))?.beats
            .filter(each => each.name === "leaps").length ?? null;
        expect("fewer rounds where its window is narrower, and none with no room for one",
            [rounds(150), rounds(80), rounds(60)], [2, 1, null]);
        const left = Chases.play("butterfly", Seated.sat({ seat: { x: 900, y: 20 } }));
        expect("the other way where the room is, the cat's paws by it there too",
            [left.way, left.to], [-1, { x: 750, y: 20 }]);
    }

    // The butterfly's drawings, and the cat's new ones, are the theme's: each
    // 32 square, in the cat's shades.
    function drawn(expect) {
        const shades = ".#=@+'o-w";
        const whole = pixels => pixels.length === 32 && pixels.every(row => row.length === 32
            && Array.from(row).every(letter => shades.includes(letter)));
        expect("the butterfly is drawn, perched and flying, 32 pixels square",
            ["butterfly", "butterflyFanned", "butterflyHalf", "butterflyOpen", "butterflyUp"]
                .map(name => whole(Drawings.pixels[name])), Array(5).fill(true));
        expect("as are a gallop's four, a lick, a wash, a scratch and a yawn",
            [...gallop, "licking", "washing", "scratchingA", "scratchingB", "yawning"]
                .map(name => whole(Drawings.poses[name])), Array(9).fill(true));
        // Her head keeps near level through her gallop, as a running cat's does: her ears' tips
        // are never more than two rows apart from one drawing to the next, where they fell six
        // from her launch to her flight; and each is drawn whole, where her head's edge and her
        // tail's tip were cut off at the drawing's side (Joel, 2026-12-14: "even then i want it
        // to look nicer"; "ensure every frame transition looks beautiful").
        const ears = gallop.map(name => Drawings.poses[name]
            .findIndex(row => Array.from(row.slice(0, 19)).some(letter => letter !== ".")));
        expect("through her gallop her head keeps within two rows from a drawing to the next",
            [ears, ears.every((row, i) => Math.abs(row - ears[(i + 1) % 4]) <= 2)],
            [[9, 8, 10, 10], true]);
        expect("and none of its four is cut off at her drawing's side",
            gallop.filter(name => Drawings.poses[name].some(row =>
                [row[0], row[31]].some(letter => letter !== "." && letter !== "@"))), []);
        expect("and a paw raised, fore and hind, a wash's top, a bat's middle and a swat to her tail",
            ["pawRaised", "hindRaised", "washingUp", "battingMid", "battingRight"]
                .map(name => whole(Drawings.poses[name])), Array(5).fill(true));
        // It's a butterfly and no beetle (Joel, 2026-12-15: "the butterflies
        // resting state look like a beetle"): spread, down some column on
        // each side of its body its pale wing, spots and all, is drawn
        // twice, an upper and a lower with its outline between them; and
        // perched it's taller than it's long, a wing stood up over a body.
        const wings = (rows, x) => rows.map(row => "w'#".includes(row[x]) ? "w" : row[x])
            .join("").split(/[^w]+/).filter(run => run !== "").length;
        // Its wings up were one pale slab a side with a line between, a beetle's wing
        // cases from above (Joel, 2026-12-16: "it often still reminds me of a beetle"),
        // so each of its beat's three drawings is waisted now, not its spread one alone.
        const paired = name => {
            const rows = Drawings.pixels[name];
            const middle = rows.find(row => row.includes("o")).indexOf("o");
            return [-1, 1].every(side =>
                [3, 4, 5, 6].some(off => wings(rows, middle + side * off) === 2));
        };
        expect("flying, each side of its body shows two wings, an upper and a lower",
            ["butterflyUp", "butterflyHalf", "butterflyOpen"].map(paired), [true, true, true]);
        const pale = Drawings.pixels.butterfly.map(row => Array.from(row)
            .map((letter, x) => (letter === "w" ? x : -1)).filter(x => x >= 0));
        const across = pale.reduce((all, row) => all.concat(row), []);
        expect("perched, its wing stands taller over its back than it's long",
            [pale.filter(row => row.length > 0).length,
                Math.max(...across) - Math.min(...across) + 1], [12, 11]);
        // And an insect one can make out (Joel, 2026-12-16: "it often still reminds me of a
        // beetle"): its body and its two feelers were drawn in the outline's dark, which
        // the gap's ground swallows, leaving a pale shape with no head. They're teal now.
        const teal = row => Array.from(row).filter(letter => "#+=".includes(letter)).length;
        const clubs = row => Array.from(row).filter(letter => letter === "+").length;
        expect("perched, a teal body lies under its wings and two feelers reach out before it",
            [teal(Drawings.pixels.butterfly[30]), clubs(Drawings.pixels.butterfly[26])], [7, 2]);
    }

    // When each comes: only once he's left the keys, each walking it back
    // over its column after, the dash and the butterfly resting a while
    // between.
    function comes(expect) {
        const draws = (...chances) => {
            let i = 0;
            return () => chances[i++ % chances.length];
        };
        const asked = name => Plays.scene("idle", draws(0), "", { asked: name }).beats
            .map(beat => beat.play ?? beat.to);
        expect("hops, a dash and the butterfly are each a play, then the walk back",
            [asked("hops"), asked("dash"), asked("butterfly")],
            [["hops", "column"], ["dash", "column"], ["butterfly", "column"]]);
        expect("never while he reads or types",
            ["hops", "dash", "butterfly"].map(name =>
                Plays.scene("paused", draws(0), "", { asked: name }).name === name), [false,
                false, false]);
        expect("a dash rests one to three minutes, the butterfly three to six",
            [Plays.restsFor("dash", 0), Plays.restsFor("dash", 1),
                Plays.restsFor("butterfly", 0), Plays.restsFor("butterfly", 1)],
            [60000, 180000, 180000, 360000]);
        const resting = Array.from({ length: 20 }, (_, i) => Plays.scene("idle",
            draws(0.8, i / 20), "", { restsIn: { dash: 1000, butterfly: 1000 } }).name);
        expect("and neither comes while it rests",
            resting.includes("dash") || resting.includes("butterfly"), false);
    }

    // While he types, one scene in three is a quiet play where it sits,
    // in poses no glance is, and never two of them running.
    function grooms(expect) {
        const draws = (...chances) => {
            let i = 0;
            return () => chances[i++ % chances.length];
        };
        const quiet = ["grooming", "washing", "scratching", "yawn"];
        const typed = [0, 0.3, 0.6, 0.9].map(chance =>
            Plays.scene("typing", draws(0.67, chance), ""));
        expect("else a quiet play where it sits: a lick, a wash, a scratch or a yawn",
            typed.map(played => played.name), quiet);
        expect("its body staying put, in no pose a glance is",
            typed.every(played => played.beats.every(beat => beat.walk !== true
                && beat.play === undefined
                && !["earFlick", "tailSwish", "blinking"].includes(beat.pose))), true);
        expect("and never two of them running, so it sits still between",
            quiet.map(name => Plays.scene("typing", draws(0.99, 0), name).beats.length),
            [1, 1, 1, 1]);
        const poses = played => played.beats.map(beat => beat.pose);
        expect("it lifts its paw and licks it, its tongue out on it, and scratches in quick strokes",
            [poses(typed[0]).slice(0, 4), poses(typed[2]).slice(0, 4)],
            [["pawRaised", "grooming", "licking", "grooming"],
                ["hindRaised", "scratchingA", "scratchingB", "scratchingA"]]);
        // A paw is lifted and set down, and her head goes down to it and comes
        // up by drawings between (Joel, 2026-12-15: "the self cleaning looks
        // bizarre").
        expect("a wash wets its paw, wipes down from its ear twice, wets it and wipes again",
            poses(typed[1]),
            ["pawRaised", "licking", "washingUp", "washing", "washingUp", "washing", "licking",
                "washingUp", "washing", "grooming", "pawRaised"]);
        expect("a lick, a wash and a bat each end setting the paw down, and a scratch her hind leg",
            [typed[0], typed[1], Plays.scene("paused", draws(0.5), "", { asked: "batting" }),
                typed[2]].map(played => poses(played).pop()),
            ["pawRaised", "pawRaised", "pawRaised", "hindRaised"]);
        expect("a bat is a swipe: up by its cheek, down through the middle, out low, and back up",
            poses(Plays.scene("paused", draws(0.5), "", { asked: "batting" })).slice(0, 6),
            ["pawRaised", "batting", "battingMid", "battingLeft", "battingMid", "batting"]);
        // One pace through a play ("consistent animation speeds"): its draws
        // differ here, 0.67 and another by turns, and each beat still lasts
        // as long as its like.
        const lasts = (played, pose) => new Set(played.beats.filter(beat => beat.pose === pose)
            .map(beat => beat.ms)).size;
        expect("a play in place keeps one pace: each lick, wipe and stroke as long as the last",
            [lasts(typed[0], "licking"), lasts(typed[1], "washing"),
                lasts(typed[2], "scratchingA"), lasts(typed[2], "scratchingB")], [1, 1, 1, 1]);
        expect("each pose held an eighth of a second or more, the whole under two and a half seconds",
            typed.map(played => played.beats.every(beat => beat.ms >= 125)
                && played.beats.reduce((all, beat) => all + beat.ms, 0) < 2500),
            [true, true, true, true]);
    }
}
