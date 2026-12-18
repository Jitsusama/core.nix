// How lively the margin's cat is and what it plays: its level from how
// engaged Joel is, the rest before each scene, which scene comes and its
// beats, and where a wander or a stroll takes it (MarginCatPlays.js), run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `the-margin-cat-sits-above-its-column` check copies modules/margin-cat's
// scripts beside this file and runs
// `qml -platform offscreen margin-cat-scenes.qml`. Where it sits, its walk
// and its ways are margin-cat.qml's.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatPlays.js" as Plays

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

        plays(expect, at, column);

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // How lively the cat is, from how engaged Joel is, and what it plays
    // (Joel, 2026-11-12: "mild movements when i'm active, increeeasing as
    // I'm less engaged"; 2026-11-12: "play a bit more and not wait too
    // long. it's play should be a bit random, gentle, but playful").
    function plays(expect, at, column) {
        const heard = more => Object.assign({
            paused: false, idle: false, asleep: false, quiet: false
        }, more ?? {});
        expect("while he types it's mild", Plays.level(heard()), "typing");
        expect("ten seconds with no keys, a little more",
            Plays.level(heard({ paused: true })), "paused");
        expect("a minute with none, livelier",
            Plays.level(heard({ paused: true, idle: true })), "idle");
        expect("asleep it does nothing",
            Plays.level(heard({ paused: true, idle: true, asleep: true })), "asleep");
        expect("in Do Not Disturb it keeps still at any level",
            Plays.level(heard({ paused: true, idle: true, quiet: true })), "still");
        expect("as on a call, with a camera in use",
            Plays.level(heard({ paused: true, idle: true, onCamera: true })), "still");
        expect("as with the screen locked",
            Plays.level(heard({ paused: true, locked: true })), "still");
        expect("as where it's drawn on no screen, fullscreen or shared",
            Plays.level(heard({ paused: true, unseen: true })), "still");
        expect("as while the launcher's card is up, his keys in it",
            Plays.level(heard({ paused: true, idle: true, launched: true })), "still");

        // Five minutes with no keys, as MarginCat.qml's timers take them:
        // paused at 10 s, idle at a minute and asleep at three, each change
        // drawing what comes next afresh, and each scene played out before
        // the next rest. Its chances are drawn the same way every run.
        const alone = more => {
            let seed = 7;
            const draw = () => {
                seed = (seed * 16_807) % 2_147_483_647;
                return seed / 2_147_483_647;
            };
            const changes = [10_000, 60_000, 180_000];
            const played = [];
            let t = 0;
            while (t < 300_000) {
                const level = Plays.level(heard(Object.assign({
                    paused: t >= changes[0], idle: t >= changes[1], asleep: t >= changes[2]
                }, more)));
                const coming = Plays.next(level, draw, played[played.length - 1] ?? "");
                const change = changes.find(when => when > t) ?? 300_000;
                if (coming === null || t + coming.after >= change) {
                    t = change;
                } else {
                    played.push(coming.scene.name);
                    t += coming.after
                        + coming.scene.beats.reduce((all, beat) => all + (beat.ms ?? 0), 0);
                }
            }
            return played;
        };
        const fullscreen = MarginCat.sits(at(column(0, 0, 1000)));
        expect("left five minutes it plays, then dozes", alone({}).length > 5, true);
        expect("but none in them with a camera in use", alone({ onCamera: true }), []);
        expect("nor under a fullscreen window, which leaves it on no screen",
            alone({ unseen: fullscreen === null }), []);
        expect("nor in Do Not Disturb", alone({ quiet: true }), []);

        // The rest before each scene: about half a minute while he types,
        // since the keys are his; a few seconds once he pauses, and fewer
        // once he's left them, each drawn at random.
        expect("typing rests 20 s at the least", Plays.rest("typing", 0), 20000);
        expect("and 40 s at the most", Plays.rest("typing", 1), 40000);
        expect("a pause rests 3 to 8 s",
            [Plays.rest("paused", 0), Plays.rest("paused", 1)], [3000, 8000]);
        expect("a minute with no keys rests 2 to 5 s",
            [Plays.rest("idle", 0), Plays.rest("idle", 1)], [2000, 5000]);
        expect("asleep there's no next scene", Plays.rest("asleep", 0.5), null);
        expect("nor in Do Not Disturb", Plays.rest("still", 0.5), null);

        scenes(expect);

        // Where a short wander goes: along the margin from its seat, the
        // way it was drawn, or the other where that one's off its window,
        // off the screen or on what it keeps off, the corner's things and
        // the letters beside it; nowhere where neither fits.
        const seat = { x: 296, y: 3 };
        const wanders = more => Plays.wander(at(column(100, 12, 400),
            Object.assign({ seat, step: 1, cells: 20, way: 1 }, more)));
        expect("it wanders its cells the way drawn", wanders(), { x: 316, y: 3 });
        expect("or the other way", wanders({ way: -1 }), { x: 276, y: 3 });
        expect("each cell its own", wanders({ step: 2 }), { x: 336, y: 3 });
        expect("the other way where its window ends",
            wanders({ seat: { x: 480, y: 3 } }), { x: 460, y: 3 });
        expect("nowhere off a window narrower than its wander",
            wanders({ seat: { x: 110, y: 3 }, column: column(100, 12, 30) }), null);
        expect("the other way where the screen ends",
            wanders({ seat: { x: 980, y: 3 }, column: column(700, 12, 300) }), { x: 960, y: 3 });
        expect("the other way where its letters lie, or the corner's things stand",
            [wanders({ keeps: [{ from: 306, to: 340 }] }),
                wanders({ seat: { x: 460, y: 3 }, keeps: [{ from: 485, to: 1000 }] })],
            [{ x: 276, y: 3 }, { x: 440, y: 3 }]);
        expect("and the other way where it would stop past them, since it would walk across",
            wanders({ cells: 50, keeps: [{ from: 306, to: 340 }] }), { x: 246, y: 3 });
        expect("a long wander on a narrow window is its shortest rather than none",
            wanders({ cells: 90, column: column(250, 12, 100) }), { x: 320, y: 3 });
        expect("nowhere where neither way fits",
            wanders({ seat: { x: 10, y: 3 }, across: 30 }), null);
        expect("nor with no seat", wanders({ seat: null }), null);

        // A trip next door: over the gap onto the top of the column beside
        // its own (Joel, 2026-12-14: "she needs to jump over window
        // bridges"), its cells in from that top's near end. Its own column
        // is 100 to 500, and a cat is 8 across.
        const top = (left, right, level) => ({ left, right, top: level ?? 12 });
        const mine = top(100, 500);
        const across = more => wanders(Object.assign({ tops: [mine, top(520, 900)] }, more));
        expect("next door, it goes over the gap onto the top beside its own, its cells in",
            [across(), across({ cells: 48 })], [{ x: 540, y: 3 }, { x: 568, y: 3 }]);
        expect("the way drawn where a top lies each side, in from the end nearest its own",
            wanders({ way: -1, tops: [top(0, 80), mine, top(520, 900)] }), { x: 52, y: 3 });
        expect("the other way where none lies the way drawn",
            across({ way: -1 }), { x: 540, y: 3 });
        expect("the nearest where two lie that way",
            wanders({ tops: [mine, top(520, 700), top(720, 900)] }), { x: 540, y: 3 });
        expect("only onto a top level with its own: a higher or a lower is a climb",
            [wanders({ tops: [mine, top(520, 900, 40)] }),
                wanders({ tops: [mine, top(520, 900, 4)] })],
            [{ x: 316, y: 3 }, { x: 316, y: 3 }]);
        expect("with no top beside its own it wanders along its own",
            wanders({ tops: [mine] }), { x: 316, y: 3 });
        expect("onto a narrow top, its fewest cells in, or at its end",
            [wanders({ cells: 40, tops: [mine, top(520, 548)] }),
                wanders({ cells: 40, tops: [mine, top(520, 530)] })],
            [{ x: 536, y: 3 }, { x: 520, y: 3 }]);
        expect("never onto one too narrow to hold it, nor past the screen's end",
            [wanders({ tops: [mine, top(520, 526)] }),
                wanders({ across: 525, tops: [mine, top(520, 900)] })],
            [{ x: 316, y: 3 }, { x: 316, y: 3 }]);
        expect("nor across its letters or the corner's things, wandering short of them instead",
            across({ keeps: [{ from: 400, to: 440 }] }), { x: 316, y: 3 });
        // And whether a top still holds it, asked as niri lays the windows out again.
        const stands = (x, tops) => Plays.stands({ x, y: 3 },
            { wide: 8, column: column(100, 12, 400), tops });
        expect("next door it stands while that top is under all of it, as on its own",
            [stands(540, [mine, top(520, 900)]), stands(316, [])], [true, true]);
        expect("and no longer once that top has moved, shrunk, risen, fallen or gone",
            [stands(540, [mine, top(560, 940)]), stands(540, [mine, top(520, 545)]),
                stands(540, [mine, top(520, 900, 2)]), stands(540, [mine, top(520, 900, 30)]),
                stands(540, [mine])],
            [false, false, false, false, false]);
    }

    // Each scene, drawn from a run of chances (`draws`), as Math.random
    // would give them: what it is, its beats, each a pose held, and that
    // it sits again after.
    function scenes(expect) {
        const draws = (...chances) => {
            let i = 0;
            return () => chances[i++ % chances.length];
        };
        const long = beats => beats.reduce((all, beat) => all + (beat.ms ?? 0), 0);
        const inPlace = ["tailFlick", "batting", "stretch", "lookingAbout", "grooming",
            "washing", "scratching", "yawn"];
        const moves = ["butterfly", "dash", "hop", "hops", "pounce", "puppy", "wander", "yarn"];
        const chances = [0, 0.13, 0.26, 0.38, 0.51, 0.63, 0.76, 0.99];

        // One time in three; another is a quiet play (margin-cat-chases.qml).
        const glanced = [0, 0.4, 0.7].map(chance => Plays.scene("typing", draws(0.33, chance), ""));
        expect("while he types it's one pose and back, one time in three",
            glanced.map(played => played.beats.length), [1, 1, 1]);
        // And the third a stroll: a short wander that his keys don't end.
        const strolled = chance => Plays.scene("typing", draws(chance, 0, 0.4, 0.5), "");
        expect("one in three it strolls: off along its window's top, a sit, and back",
            [strolled(0.34), strolled(0.55)].map(played => [played.name,
                ...played.beats.map(beat => beat.to ?? beat.pose)]),
            [["wander", "wander", "sitting", "column"], ["wander", "wander", "sitting", "column"]]);
        // One stroll in three is a trip next door, the top third of the
        // strolls' own draws.
        expect("one stroll in three goes next door: over the gap, a sit, and back",
            [strolled(0.56), strolled(0.66)].map(played => [played.name,
                ...played.beats.map(beat => beat.to ?? beat.pose), played.beats[0].across]),
            [["across", "wander", "sitting", "column", true],
                ["across", "wander", "sitting", "column", true]]);
        const trips = chance => Plays.scene("typing", draws(0.6, chance, 0.6, 0.5), "").beats;
        expect("one to three of its lengths onto that top, sitting about three seconds there",
            [trips(0)[0].cells, trips(1)[0].cells, trips(0)[1].ms], [16, 48, 3000]);
        expect("never a trip next door just after a stroll, nor a stroll after one",
            [Plays.scene("typing", draws(0.6, 0), "wander").beats.length,
                Plays.scene("typing", draws(0.5, 0), "across").beats.length], [1, 1]);
        const strolls = chance => Plays.scene("typing", draws(0.5, chance, 0.6, 0.5), "").beats;
        expect("one to four of its lengths, either way, sitting about four seconds there",
            [strolls(0)[0].cells, strolls(1)[0].cells, strolls(0)[0].way, strolls(0)[1].ms],
            [16, 64, 1, 4000]);
        expect("never two strolls running, a glance where one came last",
            Plays.scene("typing", draws(0.5, 0), "wander").beats.map(beat => beat.pose),
            ["earFlick"]);
        expect("nor any where its settings turn them off, as a test on niri does",
            Plays.scene("typing", draws(0.5, 0), "", { strolls: false }).beats.length, 1);
        expect("a stroll runs on as he types, stops typing or leaves the keys",
            ["typing", "paused", "idle"].map(level => Plays.runsOn("wander", level)),
            [true, true, true]);
        expect("as a trip next door does",
            ["typing", "paused", "idle", "asleep", "still"]
                .map(level => Plays.runsOn("across", level)),
            [true, true, true, false, false]);
        expect("and ends as every scene does asleep or kept still",
            ["asleep", "still"].map(level => Plays.runsOn("wander", level)), [false, false]);
        expect("any other scene ends at a key, and none runs on from a rest",
            ["hops", "dash", "butterfly", "yarn", "puppy", "grooming", ""]
                .map(name => Plays.runsOn(name, "typing")),
            [false, false, false, false, false, false, false]);
        expect("an ear flick, a tail swish or a blink",
            glanced.map(played => played.beats[0].pose), ["earFlick", "tailSwish", "blinking"]);
        expect("held about 375 ms",
            glanced.every(played => played.beats[0].ms >= 281 && played.beats[0].ms <= 469), true);

        const paused = chances.map(chance => Plays.scene("paused", draws(chance), ""));
        expect("paused, it plays in place, each of them",
            Array.from(new Set(paused.map(played => played.name))).sort(),
            inPlace.slice().sort());
        expect("never walking or hopping while he reads",
            paused.every(played => played.beats.every(beat => typeof beat.pose === "string"
                && beat.walk !== true && beat.hop !== true)), true);
        expect("each play short, under two and a half seconds",
            paused.every(played => long(played.beats) > 0 && long(played.beats) <= 2500), true);
        // Joel, 2026-12-14: "the current cat will sometimes go into a cat
        // stretch and it looks very unnatural."
        const poses = name => Plays.scene("paused", draws(0.5), "", { asked: name })
            .beats.map(beat => beat.pose);
        const bows = ["halfTurned", "standing", "stretchingA", "stretchingB"];
        const rises = bows.slice().reverse();
        expect("a stretch is gone into and come out of, a drawing at a time, pushed deeper between",
            poses("stretch"), [...bows, "stretching", "stretchingDeep", ...rises]);
        expect("after a yawn she bows into it and rises the way she came",
            poses("yawn"), ["yawning", ...bows, "stretching", ...rises]);
        expect("as the screen unlocks she bows, holds it and rises, a second and a third in all",
            [Plays.UNLOCKS.map(([pose]) => pose),
                Plays.UNLOCKS.reduce((all, [, ms]) => all + ms, 0)],
            [[...bows, "stretching", ...rises], 1300]);
        expect("each drawing between held an eighth of a second, never snapped past",
            Plays.UNLOCKS.filter(([pose]) => pose !== "stretching").map(([, ms]) => ms),
            [125, 125, 125, 125, 125, 125, 125, 125]);

        const again = inPlace.every(name => chances.every(chance =>
            Plays.scene("paused", draws(chance), name).name !== name));
        expect("never the same play twice running", again, true);

        const idle = chances.map(chance => Plays.scene("idle", draws(0.49, chance), ""));
        expect("idle, half of its plays are in place",
            idle.every(played => inPlace.includes(played.name)), true);
        const moved = chances.map(chance => Plays.scene("idle", draws(0.5, chance), ""));
        expect("and half a move, each of them",
            Array.from(new Set(moved.map(played => played.name))).sort(), moves);
        // How each moves is MarginCatGames.js's, tested beside it.
        expect("a hop is a play, where it sat",
            moved.find(played => played.name === "hop").beats, [{ play: "hop", pause: 0 }]);
        const yarn = moved.find(played => played.name === "yarn").beats;
        expect("the yarn is a play, then the walk back over its column",
            [yarn[0].play, yarn[1].walk, yarn[1].to], ["yarn", true, "column"]);
        expect("as a pounce is",
            moved.find(played => played.name === "pounce").beats.map(beat => beat.play ?? beat.to),
            ["pounce", "column"]);
        expect("the puppy's visit a play, with no walk back, since the cat stays sat",
            moved.find(played => played.name === "puppy").beats.map(beat => beat.play ?? beat.to),
            ["puppy"]);
        expect("each thinking 150 to 450 ms first",
            [Plays.scene("idle", draws(0.8, 0.9, 0), "").beats[0].pause,
                Plays.scene("idle", draws(0.8, 0.9, 1), "").beats[0].pause], [150, 450]);
        const wander = moved.find(played => played.name === "wander").beats;
        expect("a wander walks off, sits a moment, and walks back",
            [wander[0].to, wander[1].pose, wander[2].to], ["wander", "sitting", "column"]);
        const wandered = chance => Plays.scene("idle", draws(0.5, 0.51, chance), "").beats[0];
        expect("24 to 128 cells, either way",
            [wandered(0).cells, wandered(1).cells, Math.abs(wander[0].way)], [24, 128, 1]);
        // Half its wanders away go next door, by the draw of their way: its
        // lower half goes left and its upper right, the upper half of each
        // a trip next door.
        const away = turn => Plays.scene("idle", draws(0.5, 0.51, 0, turn), "");
        expect("away, half its wanders go next door, either way",
            [0.1, 0.3, 0.6, 0.8].map(turn => [away(turn).name, away(turn).beats[0].way,
                away(turn).beats[0].cells]),
            [["wander", -1, 24], ["across", -1, 16], ["wander", 1, 24], ["across", 1, 16]]);
        expect("never a wander just after a trip next door",
            chances.map(chance => Plays.scene("idle", draws(0.5, chance), "across").name)
                .some(name => name === "wander" || name === "across"), false);

        // Each beat drawn a quarter shorter or longer than its own.
        const low = Plays.scene("paused", draws(0.1, 0, 0, 0, 0, 0, 0), "").beats;
        const high = Plays.scene("paused", draws(0.1, 0.999, 0.999, 0.999, 0.999, 0.999,
            0.999), "").beats;
        expect("its beats vary a quarter either way",
            low.every((beat, i) => Math.abs(high[i].ms / beat.ms - 1.25 / 0.75) < 0.05), true);
        // Eight poses a second at the most: no beat under 125 ms.
        expect("no beat is quicker than an eighth of a second",
            [...glanced, ...paused, ...idle, ...moved].every(played => played.beats.every(beat =>
                beat.walk === true || beat.play !== undefined || beat.ms >= 125)), true);
        expect("asleep there's no scene", Plays.scene("asleep", draws(0), "").beats, []);
        expect("nor in Do Not Disturb", Plays.scene("still", draws(0), "").beats, []);

        // A play asked for by name, as a test asks for the one it watches,
        // comes next where its level has it, whatever the draw, and the
        // draws are taken as ever, so the rest of the scene varies alike.
        const asked = name => Plays.scene("idle", draws(0), "", { asked: name });
        expect("a play asked for comes next",
            [asked("hop").name, asked("wander").name, asked("yarn").name, asked("pounce").name,
                asked("puppy").name, asked("grooming").name],
            ["hop", "wander", "yarn", "pounce", "puppy", "grooming"]);
        const sure = (name, turn) => Plays.scene("idle", draws(0.5, 0, 0, turn), "",
            { asked: name }).name;
        expect("a trip next door asked for is one, and a wander asked for a wander, whatever the draw",
            [sure("across", 0.1), sure("across", 0.3), sure("wander", 0.1), sure("wander", 0.3)],
            ["across", "across", "wander", "wander"]);
        expect("even just after the same one",
            Plays.scene("idle", draws(0), "hop", { asked: "hop" }).name, "hop");
        expect("but never a move while he reads",
            inPlace.includes(Plays.scene("paused", draws(0), "", { asked: "hop" }).name), true);
        expect("nor anything while he types",
            Plays.scene("typing", draws(0), "", { asked: "wander" }).beats.length, 1);
        expect("and the yarn asked for comes however lately it played",
            Plays.scene("idle", draws(0), "", { asked: "yarn", restsIn: { yarn: 60_000 } }).name,
            "yarn");
        // How often the yarn comes is margin-cat-games.qml's, beside the yarn.

        // Only a shell that reports, as a test's does, takes an ask or says
        // its level over the shell's ipc (MarginCat.qml's IpcHandler), so
        // nothing else on his desktop steers his cat or reads from it how
        // long he's been away. Any other leaves the ask as it was, none or
        // one a cat turned down 5 s in.
        const fresh = { asked: "", refusedAt: null };
        const standing = { asked: "yarn", refusedAt: 5000 };
        expect("a shell that doesn't report takes no ask",
            Plays.ipcAsked(false, fresh, "puppy"), { asked: "", refusedAt: null, taken: false });
        expect("nor forgets the refusals of one under way",
            Plays.ipcAsked(false, standing, "puppy"),
            { asked: "yarn", refusedAt: 5000, taken: false });
        expect("one that reports takes it, its refusals forgotten",
            Plays.ipcAsked(true, standing, "puppy"),
            { asked: "puppy", refusedAt: null, taken: true });
        expect("a shell that doesn't report says no level", Plays.ipcLevel(false, "idle"), "");
        expect("one that reports says it", Plays.ipcLevel(true, "idle"), "idle");
        expect("the lock's word is held, and nothing stretches as it locks",
            Plays.lockHeard("", "locked"), { said: "locked", stretches: false });
        expect("an unlock after a lock is held and stretches",
            Plays.lockHeard("locked", "unlocked"), { said: "unlocked", stretches: true });
        expect("its file read empty holds the lock still, stretching nothing",
            Plays.lockHeard("locked", ""), { said: "locked", stretches: false });
        expect("as it holds an unlock still, whichever word was held",
            Plays.lockHeard("unlocked", ""), { said: "unlocked", stretches: false });
        expect("and holds nothing where nothing was held",
            Plays.lockHeard("", ""), { said: "", stretches: false });
        expect("an unlock with no lock held stretches nothing",
            Plays.lockHeard("", "unlocked"), { said: "unlocked", stretches: false });
        expect("nor one read again",
            Plays.lockHeard("unlocked", "unlocked"), { said: "unlocked", stretches: false });
        expect("a shell that doesn't report says nothing of the lock",
            Plays.ipcLock(false, "locked", ""), "");
        expect("one that reports says the word held and what its file last read",
            Plays.ipcLock(true, "locked", ""), "{\"said\":\"locked\",\"read\":\"\"}");
        expect("and a file not yet read apart from one read empty",
            Plays.ipcLock(true, "", null), "{\"said\":\"\",\"read\":null}");
        // There is one puppy (Joel, 2026-12-14: "i don't want to disable the
        // animals playing").
        // Every scene of a minute away, drawn over a spread of chances.
        const visits = withMail => {
            const names = new Set();
            let state = 20261214;
            const draw = () => {
                state = (state * 1103515245 + 12345) % 2147483648;
                return state / 2147483648;
            };
            for (let i = 0; i < 4000; i++)
                names.add(Plays.scene("idle", draw, "",
                    { restsIn: Plays.restsLeft({}, 0, withMail) }).name);
            return names.has("puppy");
        };
        expect("the puppy's visit at play waits while he's by his mail, since there is one puppy",
            [visits(true), visits(false), Plays.restsLeft({ puppy: 5000, yarn: 9000 }, 1000, true),
                Plays.restsLeft({ yarn: 9000 }, 1000, false)],
            [false, true, { puppy: 4000, yarn: 8000 }, { yarn: 8000 }]);
    }
}
