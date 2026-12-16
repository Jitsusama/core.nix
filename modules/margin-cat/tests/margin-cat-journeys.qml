// Journeys over generated layouts, run in Qt's own JavaScript engine,
// the one the shell runs the cat in: the rules every way it finds must
// keep, whatever the windows, apart from margin-cat.qml's cases written
// by hand. The `the-margin-cat-sits-above-its-column` check copies
// modules/margin-cat's scripts beside this file and runs
// `qml -platform offscreen margin-cat-journeys.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatPaths.js" as Paths
import "MarginCatStacked.js" as Stacked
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
        journeys(expect);
        fullWidth(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Joel's own layout, 16 December: columns the screen's width less a gap
    // each side, the gaps as wide as she is, so the strip at the screen's
    // edge is the side of the window in view and of the one past the edge
    // alike ("i still see the cat climbing up the side of the screen instead
    // of the window often"). A session's window, narrower, has a workspace
    // of its own.
    function fullWidth(expect) {
        const spring = { damping: 1, stiffness: 1600, epsilon: 0.001 };
        const tile = (left, width, column) => ({ id: column + 1, left, top: 32, width,
            height: 836, column, row: 1 });
        const three = [tile(-1376, 1376, 0), tile(32, 1376, 1), tile(1440, 1376, 2)];
        const at = more => Object.assign({ cell: 2, grain: 1, ratio: 2, wide: 32, tall: 32,
            air: 0, across: 1440, height: 900, facing: 1, pause: 0, slowdown: 1, spring,
            ahead: 42, frame: 1000 / 60, floats: [], cols: Paths.columns(three, 0) }, more);
        const frames = way => {
            const all = [];
            for (let t = 0; t < way.ends; t += 1000 / 60)
                all.push(Paths.frame(way, t));
            return all;
        };
        // Hung by the middle window's left side her paws are to her right,
        // a quarter turn back; by its right side, a quarter turn on.
        const hung = (way, x) => frames(way).filter(one => one.beat === "climbs"
            && Math.abs(one.x - x) < 0.5).map(one => one.turn)
            .filter((turn, i, all) => all.indexOf(turn) === i);
        const seat = { x: 704, y: 0 };
        const up = Stacked.moves(seat, seat, at({ way: -1, now: three,
            was: [tile(384, 672, 0)] }));
        expect("up a workspace by the screen's edge, she climbs the window in view, paws on it",
            hung(up, 0), [-1]);
        expect("from the floor she climbs the window in view by either edge of the screen",
            [hung(Stacked.walkAlong({ x: 300, y: 868 }, seat, at()), 0),
                hung(Stacked.walkAlong({ x: 1100, y: 868 }, seat, at()), 1408)], [[-1], [1]]);
        expect("caught hanging in that strip, she climbs on by the window in view",
            hung(Stacked.walkAlong({ x: 0, y: 600 }, seat, at()), 0), [-1]);
        // Every quarter turn she's drawn at in that strip, climbing or not: sprung up into
        // it from the floor, where she reared to the screen's edge and then twisted round to
        // the window, and come in from the workspace above, where she hung by that edge.
        const clung = (way, x) => frames(way).filter(one => one.turn !== 0
            && Math.abs(one.x - x) < 0.5).map(one => one.turn)
            .filter((turn, i, all) => all.indexOf(turn) === i);
        const sprung = Stacked.walkAlong({ x: 300, y: 868 }, seat, at());
        expect("sprung up from the floor by the screen's edge her paws are to her window",
            [clung(sprung, 0), clung(Stacked.walkAlong({ x: 1100, y: 868 }, seat, at()), 1408)],
            [[-1], [1]]);
        expect("come along the floor with her back to it, she turns about before she crouches",
            sprung.beats.map(beat => beat.name).join(" ").includes("goes turns crouches leaps"),
            true);
        const lower = Stacked.moves(seat, seat, at({ way: 1, now: three, was: three }));
        expect("down a workspace she comes in hung to her window's side, not the screen's edge",
            [clung(lower, 0), clung(lower, 1408)], [[], [1]]);
        const down = frames(Stacked.walkAlong(seat, { x: 300, y: 868 }, at()));
        expect("down its side to the floor she lands on her feet and walks it upright",
            [down.some(one => one.beat === "climbs"), down.filter(one => one.y > 867
                && one.turn !== 0).length, down[down.length - 1].x], [true, 0, 300]);
        // Come to a corner in her stride she's a step from her stride into the first drawing
        // bent over it and a step out of the last, as each of those is from the next, and no
        // lunge: the middle of her ink goes under a fifth of her length in a frame, where it
        // went a quarter to two fifths (Joel, 2026-12-16: "the corners are better, but not
        // good enough").
        const bent = one => Seated.cornered(one)
            && (one.drawing.startsWith("rounding") || one.beat === "over");
        const stepped = all => all.map((one, i) => [all[i - 1] ?? one, one])
            .filter(([was, one]) => bent(was) !== bent(one)).map(([was, one]) => {
                const [a, b] = [was, one].map(each => Seated.middle(each, 32));
                return Math.hypot(b.x - a.x, b.y - a.y) < 32 / 5;
            });
        const round = [[seat, 300], [seat, 1100], [300, seat], [1100, seat]].map(ends =>
            ends.map(end => end === seat ? seat : { x: end, y: 868 }));
        expect("into a corner in her stride and out of it her ink goes under a fifth of her length",
            round.map(([from, to]) => stepped(frames(Stacked.walkAlong(from, to, at())))),
            [[true, true], [true, true], [true, true], [true, true]]);
    }

    // Journeys thrown at it, the same each run: layouts of one to four
    // columns of one to three windows, scrolled or not, at Joel's laptop's
    // size and scale, and the keys shifting to any window of them, on the
    // same workspace or the one above or below. Every one must end on the
    // window's seat, never jump between two frames at 120 Hz, never go
    // into a window or off the screen's sides (Joel,
    // 2026-11-13, by WCJQSG bd480983: "the cat should always be moving
    // from where it is to where my focus shifts, in a believable and
    // adorable way. the windows are the walls and roofs it is climbing or
    // jumping off of").
    function journeys(expect) {
        let state = 20261113;
        const random = () => {
            state = (state * 1103515245 + 12345) % 2147483648;
            return state / 2147483648;
        };
        const cell = 4 / 3;
        const at = { cell, ratio: 1.5, wide: 8 * cell, tall: 8 * cell, air: cell, across: 1276,
            height: 773, facing: 1, pause: 0,
            spring: { damping: 1, stiffness: 1600, epsilon: 0.001 } };
        const layout = () => {
            const tiles = [];
            let left = 16 - (random() < 0.3 ? Math.floor(random() * 500) : 0);
            const count = 1 + Math.floor(random() * 4);
            for (let c = 0; c < count; c++) {
                const width = 200 + Math.floor(random() * 700);
                const rows = 1 + Math.floor(random() * 3);
                const shares = [];
                for (let r = 0; r < rows; r++)
                    shares.push(random());
                const spare = 741 - 16 * (rows - 1) - 100 * rows;
                const all = shares.reduce((sum, share) => sum + share, 0);
                let top = 16;
                for (let r = 0; r < rows; r++) {
                    const height = r === rows - 1 ? 757 - top
                        : 100 + Math.floor((spare * shares[r]) / all);
                    tiles.push({ left, top, width, height, column: c, id: tiles.length });
                    top += height + 16;
                }
                left += width + 16;
            }
            return tiles;
        };
        const seatOn = tiles => {
            const tile = tiles[Math.floor(random() * tiles.length)];
            return MarginCat.sits({ column: tile, across: at.across, corner: null,
                wide: at.wide, tall: at.tall, air: at.air });
        };
        const wrong = [];
        const climbs = [];
        const corners = [];
        const leapt15 = [];
        const strode = { off: 0, up: 0, wrong: [] };
        const sided = { strode: 0, stood: 0, wrong: [] };
        const turnedBack = { seen: 0, wrong: [] };
        const bent = { seen: {}, wrong: [] };
        const stepped = { seen: {}, wrong: [] };
        const reached = { seen: 0, wrong: [] };
        // Where her nose points in a frame, in degrees round from level to her right:
        // level in a stride, a stand or a crouch, 20 up stretched, 35 down reaching, a
        // sixth of a quarter turn more in each drawing bent over a corner, and a quarter
        // on for each quarter she's turned onto a side.
        const leans = { leaping: 20, falling: -35, roundingA: -15, roundingB: -30,
            roundingC: -45, roundingD: -60, roundingE: -75, roundingF: -90 };
        const nose = one => {
            const lean = (leans[one.pose] ?? 0) * Math.PI / 180;
            const level = [one.facing * Math.cos(lean), -Math.sin(lean)];
            const [x, y] = one.turn > 0 ? [-level[1], level[0]]
                : one.turn < 0 ? [level[1], -level[0]] : level;
            return Math.atan2(y, x) * 180 / Math.PI;
        };
        const swung = (one, other) => Math.abs((nose(one) - nose(other) + 540) % 360 - 180);
        const rounding = ["goes", "climbs", "crouches", "leaps", "over", "tips", "mantles",
            "hops", "lands"];
        const leapt = ["leaps", "over", "tips", "mantles", "hops"];
        const offASide = ["mantles", "hops", "leaps"];
        // No drawing alone (RSCH-20261113-24R2QV, finding 4): outside a
        // ride, each pose it's seen in holds two frames at 60 Hz or more,
        // but its first and its last, which go on from and into what's
        // before and after the journey. And no skid (Joel, 2026-11-14 17:19:
        // "i never want the kitty to skid into place, i always want to see
        // its paws moving when it is walking or running"): walking, no
        // drawing held while it goes more than its stride and a cell, and
        // nothing backward in a drawing held as it walks, stops or turns;
        // climbing up or down a side the same (Joel, 2026-11-14 22:40: "the
        // kitten when crawling up or across window edges still often does
        // not look like its paws are moving").
        const walking = ["goes", "climbs", "turns", "thinks", "settles", "lands",
            "shakes"];
        const striding = ["goes", "climbs"];
        // And each change between two strides moves one pair of feet, never
        // both, nor a pair back but onto its stand as it holds there, drawn
        // as stride B, as margin-cat-floats.qml holds a walk alone to.
        const strideOrder = ["walkingA", "walkingC", "walkingB", "walkingD"];
        const standsIn = ["turns", "thinks", "settles", "grabs"];
        const stepsBadly = (before, one) => {
            const on = (strideOrder.indexOf(one.pose) - strideOrder.indexOf(before) + 4) % 4;
            return strideOrder.includes(before) && strideOrder.includes(one.pose)
                && (on % 2 === 0 || (on === 3
                    && !(one.pose === "walkingB" && standsIn.includes(one.beat))));
        };
        // A journey set off from `from`, a frame of another, is judged
        // from it, so the step across the change is held too, and the
        // first pose it changes to is held to the 33 ms the others are.
        const posed = one => (one.y + at.tall > 0 && one.y < at.height && one.beat !== "rides"
            ? one.pose : undefined);
        const flashes = (journey, said, from) => {
            let run = from && { pose: posed(from), begins: 0, ends: 0, first: from, last: from,
                walks: walking.includes(from.beat), goes: striding.includes(from.beat) };
            const skids = () => {
                const went = Math.abs(run.last.x - run.first.x)
                    + Math.abs(run.last.y - run.first.y);
                if (run.walks && run.goes && went > journey.stride + at.cell + 0.01)
                    wrong.push(`${said} glides ${Math.round(went / at.cell)} cells in one `
                        + `${run.pose} at ${run.begins} ms, ${run.first.beat} to ${run.last.beat}`);
                if (run.walks && (run.last.x - run.first.x) * run.first.facing < -0.01)
                    wrong.push(`${said} slides back in one ${run.pose} at ${run.begins} ms`);
            };
            for (let t = 0; t <= journey.ends; t += 1) {
                const one = Paths.frame(journey, t);
                const pose = posed(one);
                if (run !== null && pose === run.pose) {
                    run.ends = t;
                    run.last = one;
                    run.walks = run.walks && walking.includes(one.beat);
                    run.goes = run.goes || striding.includes(one.beat);
                    continue;
                }
                const ms = run === null ? 0 : run.ends - run.begins + 1;
                if (run !== null && (run.begins > 0 || (from && run.first !== from)) && run.pose
                    && ms < 33)
                    wrong.push(`${said} shows ${run.pose} ${ms} ms at ${run.begins} ms, `
                        + `${run.first.beat} to ${run.last.beat}`);
                if (run !== null && run.pose)
                    skids();
                if (run !== null && stepsBadly(run.pose, { pose, beat: one.beat }))
                    wrong.push(`${said} skids from ${run.pose} into ${pose} at ${t} ms, `
                        + `${run.last.beat} to ${one.beat}`);
                run = { pose, begins: t, ends: t, first: one, last: one,
                    walks: walking.includes(one.beat), goes: striding.includes(one.beat) };
            }
        };
        // Every frame of `journey` a cat's, in none of `solid`'s windows
        // but where a window shoved it, and ending on `to`.
        const check = (journey, solid, said, to, from = null) => {
            flashes(journey, said, from);
            const last = Paths.frame(journey, journey.ends);
            if (Math.abs(last.x - to.x) > 0.01 || Math.abs(last.y - to.y) > 0.01)
                wrong.push(`${said} ends at ${last.x},${last.y}`);
            // Up or down a side at about the pace it walks a top (Joel,
            // 2026-11-13 17:22, by WCJQSG fc3f716a: "Going up the side of
            // a window should be at the same speed roughly as walking on
            // top, it seems accelerated in the video"), each pace its
            // cells a second, of the beats seen; each between the eases
            // over its first and last strides (MarginCatWays.js's timed).
            const seenOn = beat => Math.max(beat.from.y, beat.to.y) + at.tall > 0
                && Math.min(beat.from.y, beat.to.y) < at.height;
            const pace = beat => (Math.abs(beat.to.x - beat.from.x)
                + Math.abs(beat.to.y - beat.from.y)) / at.cell / ((beat.ends - beat.begins) / 1000);
            const cruises = beat => pace(beat) * (1 + beat.ramps[0] + beat.ramps[1]);
            const walks = journey.beats.filter(beat => beat.kind === "goes" && seenOn(beat)
                && pace(beat) > 0).map(cruises);
            for (const beat of journey.beats.filter(one => one.kind === "climbs" && seenOn(one)))
                if (walks.some(walked => Math.abs(cruises(beat) - walked) > walked / 5))
                    climbs.push(`${said} climbs at ${Math.round(cruises(beat))} cells a second, `
                        + `walking at ${walks.map(Math.round).join(", ")}`);
            // Every fall straight down onto what's under it, never across
            // the air (Joel, 2026-11-13 17:22, by WCJQSG fc3f716a: "it
            // would not be able to drop down near the center of a window
            // below").
            for (const beat of journey.beats.filter(one => one.kind === "falls"))
                if (Math.abs(beat.to.x - beat.from.x) > 0.01)
                    wrong.push(`${said} falls from ${Math.round(beat.from.x)} `
                        + `to ${Math.round(beat.to.x)}`);
            // No leap darts: none goes faster over its way than a run does, 120 cells a
            // second (Joel, 2026-12-15: "consistent animation speeds, particularly when
            // traveling over distances").
            for (const beat of journey.beats.filter(one => leapt.includes(one.name)))
                if (pace(beat) > 120.5)
                    corners.push(`${said} ${beat.name} at ${Math.round(pace(beat))} cells a `
                        + `second at ${Math.round(beat.begins)} ms`);
            // Walked off a top's end and down its side she keeps her pace: the walk goes
            // out over the edge with no easing to a stop, the step out is at its pace,
            // and the climb sets off at it from her dive. Climbed up a side to its top
            // the same: over it at her pace and walking on, with no landing between
            // (Joel, 2026-12-15, as above). Each where she came her own length or more,
            // so at her pace; from less she's as good as stood, and gathers first.
            journey.beats.forEach((beat, i) => {
                const [was, next, third] = [-1, 1, 2].map(by => journey.beats[i + by]);
                // Bent over the corner she covers the ground her square goes, along the top
                // and down the side, wherever each drawing is set against the corner.
                const bends = beat.stages?.[0]?.x !== undefined;
                const off = beat.name === "over" && was?.kind === "goes"
                    && beat.to.y > beat.from.y - 0.01 && (bends || next?.name === "tips");
                const up = beat.name === "mantles" && was?.kind === "climbs"
                    && was.to.y < was.from.y;
                const went = pace(beat);
                if (!(off || up) || !seenOn(beat) || !seenOn(was) || Math.abs(was.to.x - was.from.x)
                    + Math.abs(was.to.y - was.from.y) < at.wide)
                    return;
                strode[off ? "off" : "up"] += 1;
                const on = off && !bends ? third : next;
                const halts = on?.kind === "holds" && journey.beats[i + 2]?.kind === "goes";
                if (was.ramps[1] > 0 || halts || (striding.includes(on?.kind) && on.ramps[0] > 0)
                    || Math.abs(went - cruises(was)) > cruises(was) / 5)
                    strode.wrong.push(`${said} ${beat.name} at ${Math.round(went)} cells a `
                        + `second from ${Math.round(cruises(was))} at ${Math.round(beat.begins)} `
                        + `ms, eased ${was.ramps[1]} and ${on?.ramps?.[0]}, on to ${on?.name}`);
            });
            const drawnIn = beat => (beat.stages ?? []).map(one =>
                (one.x === undefined ? "slid in " : "") + one.pose).join();
            // Off a ledge's end up onto the side over it, with her length or more of it to
            // climb, she reaches up: stretched out past the end, upright with her belly to
            // the side, reaching for it, then on it in a stride of her climb, each drawing
            // planted; and walked up to the end her own length or more it's at her pace
            // (Joel, 2026-12-15, of the same way taken down: "it looks very sloppy").
            journey.beats.forEach((beat, i) => {
                const [was, next] = [journey.beats[i - 1], journey.beats[i + 1]];
                const rose = beat.from.y - beat.to.y > 0.01;
                const climbs = next?.kind === "climbs" ? next.from.y - next.to.y : 0;
                if (beat.name !== "over" || !seenOn(beat) || !(rose || climbs >= at.tall))
                    return;
                reached.seen += 1;
                const went = Math.hypot(beat.to.x - beat.from.x, beat.to.y - beat.from.y)
                    / at.cell / ((beat.ends - beat.begins) / 1000);
                const long = was?.kind === "goes" && seenOn(was)
                    && Math.abs(was.to.x - was.from.x) >= at.wide;
                const paced = !long || (was.ramps[1] === 0
                    && Math.abs(went - cruises(was)) <= cruises(was) / 5);
                if (drawnIn(beat) !== "leaping,leaping,falling,walkingD" || !paced)
                    reached.wrong.push(`${said} over in ${drawnIn(beat)} at ${Math.round(went)} `
                        + `cells a second after ${long ? Math.round(cruises(was)) : was?.name}`);
            });
            // Come down a side head first to a ledge right beside her, level with her or
            // her height below, she steps down onto it: she dives off the side, reaches for
            // the ledge and lands on it, each drawing planted; and climbed down to it her own
            // length or more she does it at her pace and walks on, with no landing between
            // (Joel, 2026-12-15: "when she climbs down the side of something and drops to a
            // window below, it looks very sloppy").
            journey.beats.forEach((beat, i) => {
                const [was, next] = [journey.beats[i - 1], journey.beats[i + 1]];
                const [dx, dy] = [beat.to.x - beat.from.x, beat.to.y - beat.from.y];
                if (was?.kind !== "climbs" || was.to.y < was.from.y || !seenOn(beat)
                    || !offASide.includes(beat.name) || Math.abs(dx) > at.wide + 0.01
                    || Math.abs(dy) > at.tall + 0.01)
                    return;
                stepped.seen[Math.abs(dy) > 0.01 ? "below" : "level"] = true;
                const went = Math.hypot(dx, dy) / at.cell / ((beat.ends - beat.begins) / 1000);
                const halts = next?.kind === "holds" && journey.beats[i + 2]?.kind === "goes";
                const drawn = drawnIn(beat);
                if (drawn !== "leaping,falling,pouncing" || (was.to.y - was.from.y >= at.wide
                    && (was.ramps[1] > 0 || halts
                        || Math.abs(went - cruises(was)) > cruises(was) / 5)))
                    stepped.wrong.push(`${said} ${beat.name} in ${drawn} at ${Math.round(went)} `
                        + `cells a second from ${Math.round(cruises(was))}, on to ${next?.name}`);
            });
            // Across a gap onto the side facing her, to go up it, she's stretched for two
            // thirds of the way and rears to it only as she reaches it, rather than reared
            // from half way and slid in upright; and walked up to the gap her own length
            // or more she leaps it in her stride, with no crouch, and climbs on at her pace
            // (Joel, 2026-12-15: "her animation to jump on to the sides of windows looks
            // very awkward"; "consistent animation speeds"). And leapt off a side across a
            // gap she lands only where she stops: with her own length or more to walk, she
            // walks on from the leap.
            const far = one => one?.kind === "goes" && Math.abs(one.to.x - one.from.x) >= at.wide;
            journey.beats.forEach((beat, i) => {
                const [was, next] = [journey.beats[i - 1], journey.beats[i + 1]];
                const level = beat.stages?.[0];
                if (beat.name === "leaps" && level !== undefined && level.turn !== 0
                    && next?.name === "lands" && far(journey.beats[i + 2]))
                    sided.wrong.push(`${said} lands at ${Math.round(next.begins)} ms and walks on`);
                if (beat.name !== "leaps" || next?.kind !== "climbs" || level?.turn !== 0
                    || level.pose !== "leaping" || !seenOn(beat) || was === undefined)
                    return;
                const long = far(was);
                sided[long ? "strode" : "stood"] += 1;
                const [first, second, third] = beat.stages;
                if (beat.stages.length !== 3 || first !== second || third.turn === 0
                    || (long ? was.ramps[1] > 0 || next.ramps[0] > 0 : was.name !== "crouches"))
                    sided.wrong.push(`${said} at ${Math.round(beat.begins)} ms, after ${was.name} `
                        + `eased ${was.ramps?.[1]}, in ${beat.stages.map(one => one.pose)}`);
            });
            let before = null;
            for (let t = 0; t <= journey.ends && wrong.length < 5; t += 1000 / 120) {
                const one = Paths.frame(journey, t);
                const shown = one.y + at.tall > 0 && one.y < at.height;
                // Never gone from the screen, holding through a slide
                // rather than riding off it (VKCF3Z 4138e938); a hop off
                // the bar may still arc past its top.
                if (!shown)
                    wrong.push(`${said} is off the screen at ${t} ms, ${one.beat}`);
                else if (one.beat !== "rides" && one.beat !== "shoved"
                    && solid.some(tile => Seated.faced(one, tile, at.wide)))
                    wrong.push(`${said} is inside a window at ${t} ms, ${one.beat}`);
                else if (shown && (one.x < -0.01 || one.x + at.wide > at.across + 0.01))
                    wrong.push(`${said} is off the screen's side at ${t} ms, ${one.beat}`);
                else if (shown && before !== null && before.beat !== "rides"
                    && Math.hypot(one.x - before.x, one.y - before.y) > at.tall / 2 + 1e-6)
                    wrong.push(`${said} jumps at ${t} ms, ${before.beat} to ${one.beat}`);
                // Round a corner nose first, a part of the way in each drawing: between
                // a top and a side, either way up, from either way she faced (Joel,
                // 2026-12-15: "profiles for walking up and down the screens from various
                // mirrored positions"; "her animation to jump on to the sides of windows
                // looks very awkward"). So a crouch on a side is drawn as the climb was.
                if (shown && before !== null && rounding.includes(one.beat)
                    && rounding.includes(before.beat) && swung(one, before) > 60)
                    corners.push(`${said} swings her nose ${Math.round(swung(one, before))} `
                        + `degrees at ${Math.round(t)} ms, ${before.beat} to ${one.beat}`);
                // Bent over a corner she's planted: a drawing of it never slides, and each
                // end of a top is seen gone down over and come up over. Stepping down off a
                // side she's planted the same.
                const round = shown && (one.pose ?? "").startsWith("rounding");
                if (shown && Seated.cornered(one) && round) {
                    const down = one.turn === 0;
                    bent.seen[`${down ? "down" : "up"} ${down ? one.facing : one.turn}`] = true;
                }
                // And each drawing of it is a small step on from the one before, none
                // passed over, so she's never seen to jump between two (Joel, 2026-12-16:
                // "the corners are better, but not good enough").
                if (round && before !== null && rounding.includes(before.beat)
                    && swung(one, before) > 15.5)
                    leapt15.push(`${said} turns ${Math.round(swung(one, before))} degrees into `
                        + `${one.drawing} at ${Math.round(t)} ms, from ${before.drawing}`);
                if (shown && Seated.cornered(one) && before?.drawing === one.drawing
                    && before.beat === one.beat
                    && Math.hypot(one.x - before.x, one.y - before.y) > 0.01)
                    (round ? bent : stepped).wrong.push(`${said} slides in ${one.drawing} at `
                        + `${Math.round(t)} ms, ${one.beat}`);
                before = shown ? one : null;
            }
        };
        let made = 0;
        for (let n = 0; n < 400 && made < 150; n++) {
            const way = [0, 1, -1][Math.floor(random() * 3)];
            const was = layout();
            const now = way === 0 ? was : layout();
            const from = seatOn(was);
            const to = seatOn(now);
            if (from === null || to === null)
                continue;
            const journey = way === 0
                ? Paths.walk(from, to, Object.assign({ cols: Paths.columns(now, 0) }, at))
                : Paths.moves(from, to, Object.assign({ way, now }, at));
            if (journey === null)
                continue;
            made += 1;
            const said = `${n} (${way}, ${JSON.stringify(from)} to ${JSON.stringify(to)})`;
            check(journey, now, said, to);
            // And the windows changed under it somewhere on its way past
            // the slide, its way found again from where it's got to, in
            // the stride it's drawn in as the screen sets it off
            // (MarginCatScreen.qml's walkTo()).
            const t = journey.beats[0].ends + random() * (journey.ends - journey.beats[0].ends);
            const here = Paths.frame(journey, t);
            const changed = changes(now, random);
            const then = seatOn(changed);
            const again = then === null ? null : Paths.walk({ x: here.x, y: here.y }, then,
                Object.assign({ cols: Paths.columns(changed, 0), hurried: true,
                    before: Paths.columns(now, 0), facedIn: here.facing }, at,
                    Paths.setOffFrom(here)));
            const starts = again === null ? here : Paths.frame(again, 0);
            if (Math.hypot(starts.x - here.x, starts.y - here.y) > 0.01)
                wrong.push(`${said} changed jumps from ${here.x},${here.y}`);
            if (again !== null)
                check(again, changed, `${said} changed at ${Math.round(t)} ms`, then, here);
            // Set off again on a side the other way along it, she turns about there first.
            if (again !== null && here.turn && starts.turn === here.turn
                && starts.facing === -here.facing) {
                turnedBack.seen += 1;
                if (starts.drawing !== "turnedAbout")
                    turnedBack.wrong.push(`${said} at ${Math.round(t)} ms is mirrored from `
                        + `${here.beat} into ${starts.beat}, drawn ${starts.drawing}`);
            }
        }
        // Turned back partway up a window's side she turns about there, through her front
        // with her feet to the window, then half round, then climbs down: she was mirrored
        // head for tail in the one frame (Joel, 2026-12-15: "profiles for walking up and
        // down the screens from various mirrored positions and that it looks natural").
        const three = [{ left: 16, top: 16, width: 600, height: 741, column: 0, id: 0 },
            { left: 632, top: 16, width: 600, height: 362, column: 1, id: 1 },
            { left: 632, top: 394, width: 600, height: 363, column: 1, id: 2 }];
        const seatOf = tile => MarginCat.sits({ column: tile, across: at.across, corner: null,
            wide: at.wide, tall: at.tall, air: at.air });
        const world = Object.assign({ cols: Paths.columns(three, 0) }, at);
        const setOff = drawn => Object.assign({ hurried: true, facedIn: drawn.facing }, world,
            Paths.setOffFrom(drawn));
        const up = Paths.walk(seatOf(three[2]), seatOf(three[1]), world);
        const climb = up.beats.find(beat => beat.name === "climbs");
        // Partway up it, where she's drawn in the stride she stands in.
        const partway = Array.from({ length: 400 }, (_one, ms) => Paths.frame(up,
            (climb.begins + climb.ends) / 2 + ms)).find(one => one.pose === "walkingB");
        const down = Paths.walk({ x: partway.x, y: partway.y }, seatOf(three[2]),
            setOff(partway));
        const drawnAt = ms => {
            const one = Paths.frame(down, ms);
            return [one.drawing, one.facing, one.turn, one.y === partway.y];
        };
        // Windows her own length apart, as Joel's laptop has them: down the lane between
        // two columns the ledge across it is level with her and right beside her, and down
        // the side of a window the one under it is her height below.
        const close = [{ left: 16, top: 16, width: 600, height: 741, column: 0, id: 0 },
            { left: 616 + at.wide, top: 16, width: 600, height: 360, column: 1, id: 1 },
            { left: 616 + at.wide, top: 376 + at.tall + at.air, width: 600, height: 360,
                column: 1, id: 2 }];
        for (const tile of close.slice(0, 2))
            check(Paths.walk(seatOf(tile), seatOf(close[2]),
                Object.assign({ cols: Paths.columns(close, 0) }, at)), close,
            `apart her own length, from ${tile.id}`, seatOf(close[2]));
        expect("down a side to a ledge right beside her she steps onto it, planted, at her pace",
            [Object.keys(stepped.seen).sort(), stepped.wrong.slice(0, 5)],
            [["below", "level"], []]);
        // The gap between the two no taller than she is, as his laptop has it, and by the
        // screen's edge, where no window stands beside the gap: from a stand at the
        // ledge's end and from her stride along it.
        const snug = close.map(tile => (tile.id < 2 ? tile
            : Object.assign({}, tile, { top: 376 + at.tall })));
        const flush = Object.assign({ cols: Paths.columns(snug, 0) }, at, { air: 0 });
        const back = (tile, lengths) => ({ x: tile.left + tile.width - lengths * at.wide,
            y: tile.top - at.tall });
        for (const lengths of [1, 20])
            check(Paths.walk(back(snug[2], lengths), back(snug[1], 1), flush), snug,
                `a gap her height, up from ${lengths} back`, back(snug[1], 1));
        expect("off a ledge's end up onto the side over it she reaches up, planted, at her pace",
            [reached.seen > 0, reached.wrong.slice(0, 5)], [true, []]);
        // Set off again on a side she keeps to it. In a lane as wide as she is, as his
        // laptop's are, she hangs by a side of each window along it, and was taken for one
        // on the other window's: flipped belly for back in the one frame, then climbed it.
        // And at the foot of a side over a ledge, head up, she was mirrored head for tail
        // into her step down off it; she turns about there first (Joel, 2026-12-15, as
        // above).
        const apart = Object.assign({ cols: Paths.columns(close, 0) }, at);
        const setOffIn = (there, drawn) => Object.assign({ hurried: true,
            facedIn: drawn.facing }, there, Paths.setOffFrom(drawn));
        const lane = Paths.walk(seatOf(close[1]), seatOf(close[2]), apart);
        const inLane = lane.beats.find(beat => beat.name === "climbs");
        const hung = Array.from({ length: 400 }, (_one, ms) => Paths.frame(lane,
            (inLane.begins + inLane.ends) / 2 + ms)).find(one => one.pose === "walkingB");
        const backUp = Paths.walk({ x: hung.x, y: hung.y }, seatOf(close[1]),
            setOffIn(apart, hung));
        const reach = Paths.walk(back(snug[2], 20), back(snug[1], 1), flush);
        const foot = Paths.frame(reach, reach.beats.find(beat => beat.name === "climbs").begins);
        const backDown = Paths.walk({ x: foot.x, y: foot.y }, back(snug[2], 20),
            setOffIn(flush, foot));
        check(backUp, close, "back up a lane her width", seatOf(close[1]), hung);
        check(backDown, snug, "back down off a side's foot", back(snug[2], 20), foot);
        const opens = route => [route.beats.slice(0, 2).map(beat => beat.name)]
            .concat([0, 33, 99].map(ms => {
                const one = Paths.frame(route, ms);
                return [one.drawing, one.facing, one.turn];
            }));
        expect("set off again up a lane her width she keeps her side of it, turning about there",
            [[hung.facing, hung.turn], opens(backUp)], [[-1, -1], [["turns", "climbs"],
                ["turnedAbout", 1, -1], ["halfTurned", 1, -1], ["standing", 1, -1]]]);
        expect("and at a side's foot, head up, she turns about before she steps down off it",
            [[foot.facing, foot.turn], opens(backDown)], [[-1, 1], [["turns", "mantles"],
                ["turnedAbout", 1, 1], ["halfTurned", 1, 1], ["walkingD", 1, 1]]]);
        // Set against a corner a frame says what's left of it, for a walk set off again
        // there to finish it by: the beat, how long it has, the share of its drawings
        // begun, where it ends, and the way she faces and is turned before and after it.
        // In any other beat it says nothing.
        const bend = lane.beats.find(beat => beat.name === "over");
        const halfway = Paths.frame(lane, (bend.begins + bend.ends) / 2);
        const left = halfway.rest;
        expect("midway round a corner a frame says what's left of it, as a walk set off there has",
            [left.name, Math.round(left.begun * 100),
                Math.round(left.ms * 2 / (bend.ends - bend.begins)),
                left.stages.map(one => one.pose), left.to, left.was.turn, left.turn,
                Paths.setOffFrom(halfway).rounding === left, hung.rest,
                Paths.setOffFrom(hung).rounding],
            ["over", 50, 1, ["pouncing", "roundingA", "roundingB", "roundingC", "roundingD",
                "roundingE", "roundingF"], bend.to, -1, -1, true, null, null]);
        // Set off again while she's set against a corner, back to where she came from or
        // on to where she was going, she finishes it first, in the drawings left of it and
        // planted where they were: cut off midway she was shoved out of the window crouched
        // and snapped onto her way (Joel, 2026-12-15 19:39Z: "i do fine her wrapping around
        // window corners looking stupid"; 2026-12-14: "things don't ever just pop into view").
        const midway = { seen: {}, wrong: [] };
        const cutShort = (tiles, there, ends) => {
            const route = Paths.walk(ends[0], ends[1], there);
            const cuts = [];
            for (const beat of route.beats.filter(one => Paths.frame(route, one.begins).planted))
                cuts.push([beat, 0.25], [beat, 0.75]);
            for (const [beat, share] of cuts) {
                const here = Paths.frame(route, beat.begins + share * (beat.ends - beat.begins));
                for (const end of ends) {
                    const on = Paths.walk({ x: here.x, y: here.y }, end, setOffIn(there, here));
                    const said = `${JSON.stringify(ends)} cut ${share} into ${beat.name} to `
                        + `${end.x},${end.y}`;
                    const first = Paths.frame(on, 0);
                    midway.seen[beat.name] = true;
                    if (on.beats[0].name !== beat.name || first.drawing !== here.drawing
                        || first.x !== here.x || first.y !== here.y
                        || Math.abs(on.beats[0].ends - (beat.ends - beat.begins) * (1 - share))
                        > 0.01)
                        midway.wrong.push(`${said} sets off ${on.beats[0].name} in `
                            + `${first.drawing} at ${first.x},${first.y}, not ${here.drawing}, `
                            + `for ${on.beats[0].ends} ms`);
                    if (on.beats.some(one => ["shoved", "grabs", "falls"].includes(one.name)))
                        midway.wrong.push(`${said} goes ${on.beats.map(one => one.name)}`);
                    check(on, tiles, said, end, here);
                }
            }
        };
        cutShort(three, world, [seatOf(three[2]), seatOf(three[1])]);
        cutShort(three, world, [seatOf(three[1]), seatOf(three[0])]);
        cutShort(close, apart, [seatOf(close[1]), seatOf(close[2])]);
        cutShort(snug, flush, [back(snug[2], 20), back(snug[1], 1)]);
        expect("set off again midway round a corner she finishes it, planted, then goes her way",
            [Object.keys(midway.seen).sort(), midway.wrong.slice(0, 5)],
            [["hops", "mantles", "over"], []]);
        // Its window closed under her, or moved from under the corner, she's shoved clear or
        // falls as she did: there's nothing left to go round.
        const gone = Paths.walk({ x: halfway.x, y: halfway.y }, seatOf(close[0]),
            Object.assign(setOffIn(apart, halfway), { cols: Paths.columns(close.slice(0, 1), 0) }));
        expect("but not where the window's gone from under the corner: she falls as she did",
            [gone.beats[0].name === "over", gone.beats.some(beat => beat.kind === "falls")],
            [false, true]);
        expect("turned back partway up a side she turns about there, half round, then climbs down",
            [[partway.facing, partway.turn], down.beats.slice(0, 2).map(beat => beat.name),
                [0, 33, 99].map(drawnAt), Paths.frame(down, 400).y > partway.y],
            [[1, -1], ["turns", "climbs"], [["turnedAbout", -1, -1, true],
                ["halfTurned", -1, -1, true], ["standing", -1, -1, true]], true]);
        expect("and set off again on a side the way she was climbing, she climbs on",
            Paths.walk({ x: partway.x, y: partway.y }, seatOf(three[1]), setOff(partway))
                .beats[0].name, "climbs");
        expect("as in every journey thrown at it that's turned back on a side",
            [turnedBack.seen > 0, turnedBack.wrong.slice(0, 5)], [true, []]);
        expect("150 journeys thrown at it", made, 150);
        expect("each ends on its seat, every frame of it a cat's", wrong.slice(0, 5), []);
        expect("it climbs a side at about its walking pace, within a fifth",
            climbs.slice(0, 5), []);
        expect("round each corner her nose leads, no drawing 60 degrees on, no leap past a run",
            corners.slice(0, 5), []);
        expect("bent over a corner each drawing is at most 15 degrees on from the one before",
            leapt15.slice(0, 5), []);
        expect("off a top's end and down its side, or up one and over its top, she keeps her pace",
            [strode.off > 0, strode.up > 0, strode.wrong.slice(0, 5)], [true, true, []]);
        expect("over each end of a top, down it and up it, she's bent over its corner and planted",
            [Object.keys(bent.seen).sort(), bent.wrong.slice(0, 5)],
            [["down -1", "down 1", "up -1", "up 1"], []]);
        expect("across a gap onto a side she leaps in her stride, rearing to it as she reaches it",
            [sided.strode > 0, sided.stood > 0, sided.wrong.slice(0, 5)], [true, true, []]);
    }

    // `tiles` changed as niri changes them: a column grown or shrunk, a
    // split between two windows moved, a window closed or opened, or
    // the columns scrolled.
    function changes(tiles, random) {
        const moved = tiles.map(tile => Object.assign({}, tile));
        const by = span => Math.floor((random() - 0.5) * 2 * span);
        const pick = list => list[Math.floor(random() * list.length)];
        const tile = pick(moved);
        const own = moved.filter(one => one.column === tile.column);
        const right = (shift, column) => moved.filter(one => one.column > column)
            .forEach(one => { one.left += shift; });
        const kind = Math.floor(random() * 5);
        if (kind === 0) {
            const width = Math.max(100, tile.width + by(300));
            right(width - tile.width, tile.column);
            own.forEach(one => { one.width = width; });
        } else if (kind === 1 && own.length > 1) {
            const r = own.indexOf(tile) > 0 ? own.indexOf(tile) : 1;
            const shift = Math.min(Math.max(by(150), 60 - own[r - 1].height),
                own[r].height - 60);
            own[r - 1].height += shift;
            own[r].top += shift;
            own[r].height -= shift;
        } else if (kind === 2 && moved.length > 1) {
            const gone = own.indexOf(tile);
            moved.splice(moved.indexOf(tile), 1);
            if (own.length === 1)
                right(-tile.width - 16, tile.column);
            else if (gone > 0)
                own[gone - 1].height += tile.height + 16;
            else
                Object.assign(own[1], { top: tile.top, height: own[1].height + tile.height + 16 });
        } else if (kind === 3 && tile.height >= 216) {
            const half = Math.floor((tile.height - 16) / 2);
            moved.push(Object.assign({}, tile, { top: tile.top + half + 16,
                height: tile.height - half - 16, id: 1000 + moved.length }));
            tile.height = half;
            moved.sort((one, other) => one.column - other.column || one.top - other.top);
        } else {
            right(by(400), -1);
        }
        return moved;
    }
}
