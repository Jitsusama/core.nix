// The margin cat at a run (MarginCatRuns.js) and its plays that cover ground
// (MarginCatChases.js): hops along its window's top, a dash to the far end
// and back, and a string it runs after and pounces on (Joel, 2026-12-14:
// "hopping around, chasing string, dashing around", "definitely chasing
// after whichever window is active when switching"). Each is a way of the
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
import "MarginCatRuns.js" as Runs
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
        strings(expect);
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

    // A run's leg: a gallop's four drawings by the clock, at 300 cells a
    // second at the most, lasting a whole number of them.
    function gallops(expect) {
        const leg = Runs.leg(300, 1, "runs");
        expect("a run goes 300 cells in a second, a whole number of its drawings",
            [leg.ms, leg.ms % 36, leg.kind, leg.ease, leg.name], [1008, 0, "holds", null, "runs"]);
        expect("its drawings turn each 36 ms, in a gallop's order",
            [0, 35, 36, 72, 108, 144].map(ms => leg.posed(ms)),
            ["runningA", "runningA", "runningB", "runningC", "runningD", "runningA"]);
        expect("a short one is a whole gallop at the least", Runs.leg(12, 1, "runs").ms, 144);
        expect("the theme's slowdown slows its paws with its ground",
            [71, 72].map(ms => Runs.leg(12, 2, "runs").posed(ms)), ["runningA", "runningB"]);
        const way = more => Object.assign({ x: 0, y: 20,
            at: { cell: 1, runs: true, slowdown: 1 } }, more);
        expect("after the keys, a level way of five of its lengths is run",
            Runs.over(way(), 60, 20)?.name, "goes");
        expect("a cell nearer, it walks", Runs.over(way(), 59, 20), null);
        expect("as it does up or down", Runs.over(way(), 200, 21), null);
        expect("and on a scene's stroll, however far",
            Runs.over(way({ at: { cell: 1, runs: false } }), 900, 20), null);
    }

    // A walk after the keys to a window far along the same top: it turns,
    // thinks and crouches back as any walk does, then runs the way, and
    // crouches as it stops on its seat.
    function follows(expect) {
        const cat = more => Object.assign({ cell: 1, ratio: 1, wide: 8, tall: 8, air: 1,
            pause: 200 }, more);
        const on = x => ({ x, y: 0 });
        const ran = Paths.walk(on(100), on(700), cat({ runs: true }));
        const walked = Paths.walk(on(100), on(700), cat());
        expect("it sets off after the window he switches to within a third of a second",
            MarginCat.RESTS <= 334, true);
        expect("a long way after the keys has a walk's own beats",
            [ran.beats.map(beat => beat.name), walked.beats.map(beat => beat.name)],
            [["turns", "thinks", "crouches", "goes", "lands"],
                ["turns", "thinks", "crouches", "goes", "lands"]]);
        const going = ran.beats.find(beat => beat.name === "goes");
        const all = [];
        for (let t = Math.ceil(going.begins); t < going.ends; t += 1)
            all.push(Paths.frame(ran, t));
        expect("and runs a long way rather than walking it, in a gallop's drawings",
            Array.from(new Set(all.map(frame => frame.pose))).sort(), gallop);
        expect("three times as fast as its walk's hurry and more",
            [going.ends - going.begins <= 600000 / 300 + 36, walked.ends / ran.ends > 3],
            [true, true]);
        expect("in whole cells, never back, onto its seat and no further",
            [all.every(frame => Number.isInteger(frame.x)),
                all.every((frame, t) => t === 0 || frame.x >= all[t - 1].x),
                Paths.frame(ran, ran.ends).x], [true, true, 700]);
        const drawings = held(all, frame => frame.pose);
        expect("its paws turn the whole way, no drawing under two frames at 60 Hz or over 36 ms",
            [Math.min(...drawings.slice(1, -1)) >= 33, Math.max(...drawings) <= 36],
            [true, true]);
        expect("it stops dead on its seat and crouches, never sliding in",
            [Paths.frame(ran, going.ends).pose, Paths.frame(ran, going.ends).x],
            ["pouncing", 700]);
        const near = Paths.walk(on(100), on(150), cat({ runs: true }));
        expect("a short way after the keys is still walked",
            Paths.frame(near, near.beats.find(beat => beat.name === "goes").begins + 200).pose
                .startsWith("walking"), true);
        expect("and a scene's stroll ambles, however far",
            Paths.frame(walked, walked.beats.find(beat => beat.name === "goes").begins + 200)
                .pose.startsWith("walking"), true);
    }

    // Hops along its window's top: each from a crouch, half its length
    // on and two cells up, to a crouch, three where there's room.
    function hops(expect) {
        const played = Chases.play("hops", Seated.sat());
        const all = frames(played);
        expect("hops' beats, in order, three of them", played.beats.map(each => each.name),
            ["crouches", "hops", "lands", "crouches", "hops", "lands", "crouches", "hops",
                "lands"]);
        expect("toward the more room, six cells each, ending where it lands",
            [played.way, played.to, Chases.play("hops", Seated.sat({ seat: { x: 900, y: 20 } })).to],
            [1, { x: 118, y: 20 }, { x: 882, y: 20 }]);
        expect("each rising two cells and landing on the top again",
            [Math.min(...all.map(frame => frame.y)), all[all.length - 1].y], [18, 20]);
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
        expect("from the cell it drew back to, twenty of its lengths at the most, a second's run",
            [out.from.x, out.to.x - out.from.x, out.ends - out.begins <= 240000 / 300 + 36],
            [99, 240, true]);
        expect("and back past where it sat, two lengths, facing the way it ran",
            [back.to.x - out.from.x, played.to, back.facing], [-24, { x: 75, y: 20 }, -1]);
        expect("each run in a gallop's drawings, its paws turning the whole way",
            [Array.from(new Set(ran.map(frame => frame.pose))).sort(),
                Math.max(...held(ran, frame => frame.pose)) <= 36], [gallop, true]);
        expect("it stops crouched at each end, and never slides",
            [all.find(frame => frame.beat === "lands").pose, neverSlides(all)],
            ["pouncing", true]);
        expect("in whole cells, no drawing for less than two frames at 60 Hz",
            [all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)),
                Math.min(...held(all, frame => frame.pose).slice(1, -1)) >= 33], [true, true]);
        const narrow = Chases.play("dash", Seated.sat({ seat: { x: 20, y: 20 },
            column: { left: 0, top: 30, width: 200 } }));
        expect("on a narrow window it stops a length short of the end, and the cell it drew back",
            200 - (narrow.beats.find(each => each.name === "runs").to.x + 8), 13);
        expect("and runs back no further than its window's other end",
            [narrow.to, Chases.play("dash", Seated.sat({ seat: { x: 2, y: 20 } })).to],
            [{ x: 0, y: 20 }, { x: 0, y: 20 }]);
        expect("the theme's slowdown stretches all of it",
            Chases.play("dash", Seated.sat({ slowdown: 2 })).ends, played.ends * 2);
        expect("with under three lengths to run, no dash",
            Chases.play("dash", Seated.sat({ column: { left: 90, top: 30, width: 60 } })), null);
    }

    // The string: it slides out from behind the edge to lie by its paws,
    // slips away as it reaches for it, and each time the cat runs after
    // it, leaps and pins it, it slips away again; then it's whisked off.
    function strings(expect) {
        const played = Chases.play("string", Seated.sat());
        const all = frames(played);
        const round = ["follows", "runs", "crouches", "wiggles", "wiggles", "wiggles", "wiggles",
            "leaps", "lands", "pins"];
        expect("the string's beats, in order, three rounds of it",
            played.beats.map(each => each.name),
            ["waits", "notices", "eyes", "bats", ...round, ...round, ...round, "sends"]);
        const of = name => all.filter(frame => frame.beat === name);
        expect("it comes from just behind its column's edge, drawn only within it",
            [all[0].yarn.x, all[0].yarn.within], [1001, { left: 0, right: 1000 }]);
        expect("to lie two cells short of its paws as the cat sits",
            [of("notices")[0].yarn.x, of("waits")[0].pose], [110, "sitting"]);
        expect("drawn as a string, wiggling as it goes and lying still between",
            [Array.from(new Set(all.map(frame => frame.yarn.pose))).sort(),
                of("eyes").every(frame => frame.yarn.pose === "string")],
            [["string", "stringWigglingA", "stringWigglingB"], true]);
        const pins = of("pins");
        const pinned = [pins[0], pins[pins.length - 1]];
        expect("it slips three of the cat's lengths on each time, and no nearer",
            [of("eyes")[0].yarn.x, ...Array.from(new Set(pins.map(frame => frame.yarn.x)))],
            [110, 146, 182, 218]);
        expect("the cat runs after it and lands its front paws on it, each time",
            [pinned.map(frame => frame.yarn.x - frame.x), played.to], [[4, 4], { x: 214, y: 20 }]);
        expect("running in a gallop's drawings, never sliding",
            [Array.from(new Set(of("runs").map(frame => frame.pose))).sort(), neverSlides(all)],
            [gallop, true]);
        expect("then it's whisked off behind the edge as the cat sits",
            [of("sends")[of("sends").length - 1].yarn.x > 990, of("sends")[0].pose,
                Games.frame(played, played.ends).yarn], [true, "sitting", null]);
        expect("the cat and the string each move in whole cells",
            all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)
                && Number.isInteger(frame.yarn.x)), true);
        expect("no drawing of either shows for less than two frames at 60 Hz",
            [Math.min(...held(all, frame => frame.pose).slice(1, -1)) >= 33,
                Math.min(...held(all, frame => frame.yarn.pose).slice(1, -1)) >= 33],
            [true, true]);
        const rounds = width => Chases.play("string",
            Seated.sat({ column: { left: 90, top: 30, width } }))?.beats
            .filter(each => each.name === "pins").length ?? null;
        expect("fewer rounds where its window is narrower, and none with no room for one",
            [rounds(120), rounds(80), rounds(60)], [2, 1, null]);
        const left = Chases.play("string", Seated.sat({ seat: { x: 900, y: 20 } }));
        expect("the other way where the room is, the cat's paws on it there too",
            [left.way, left.to], [-1, { x: 786, y: 20 }]);
    }

    // The string's drawings, and the cat's new ones, are the theme's: each
    // 24 square, in the cat's shades.
    function drawn(expect) {
        const shades = ".#=@+'o";
        const whole = pixels => pixels.length === 24 && pixels.every(row => row.length === 24
            && Array.from(row).every(letter => shades.includes(letter)));
        expect("the string and its wiggles are drawn, 24 pixels square",
            ["string", "stringWigglingA", "stringWigglingB"]
                .map(name => whole(Drawings.pixels[name])), [true, true, true]);
        expect("as are a gallop's four, a lick, a wash, a scratch and a yawn",
            [...gallop, "licking", "washing", "scratchingA", "scratchingB", "yawning"]
                .map(name => whole(Drawings.poses[name])), Array(9).fill(true));
    }

    // When each comes: only once he's left the keys, each walking it back
    // over its column after, the dash and the string resting a while
    // between.
    function comes(expect) {
        const draws = (...chances) => {
            let i = 0;
            return () => chances[i++ % chances.length];
        };
        const asked = name => Plays.scene("idle", draws(0), "", { asked: name }).beats
            .map(beat => beat.play ?? beat.to);
        expect("hops, a dash and the string are each a play, then the walk back",
            [asked("hops"), asked("dash"), asked("string")],
            [["hops", "column"], ["dash", "column"], ["string", "column"]]);
        expect("never while he reads or types",
            ["hops", "dash", "string"].map(name =>
                Plays.scene("paused", draws(0), "", { asked: name }).name === name), [false,
                false, false]);
        expect("a dash rests one to three minutes, the string three to six",
            [Plays.restsFor("dash", 0), Plays.restsFor("dash", 1), Plays.restsFor("string", 0),
                Plays.restsFor("string", 1)], [60000, 180000, 180000, 360000]);
        const resting = Array.from({ length: 20 }, (_, i) => Plays.scene("idle",
            draws(0.8, i / 20), "", { restsIn: { dash: 1000, string: 1000 } }).name);
        expect("and neither comes while it rests",
            resting.includes("dash") || resting.includes("string"), false);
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
        expect("it licks its paw, its tongue out on it, and scratches in quick strokes",
            [typed[0].beats.map(beat => beat.pose).slice(0, 3),
                typed[2].beats.map(beat => beat.pose).slice(0, 3)],
            [["grooming", "licking", "grooming"],
                ["scratchingA", "scratchingB", "scratchingA"]]);
        expect("each pose held an eighth of a second or more, and the whole under two seconds",
            typed.map(played => played.beats.every(beat => beat.ms >= 125)
                && played.beats.reduce((all, beat) => all + beat.ms, 0) < 2000),
            [true, true, true, true]);
    }
}
