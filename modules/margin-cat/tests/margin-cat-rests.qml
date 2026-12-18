// The margin's puppy at rest (Joel, 2026-12-15: "i want more attention on
// the dog", "he just starees at me"; and 2026-12-16: "he still needs a lot
// of refinement"), as MarginCatRests.js scripts it and MarginCatPosts.js
// plays it between its rounds, in Qt's own engine: the small things it
// does where it sits and the larger ones, the same with a letter held
// out, its head going after her as she plays, how little of it is drawn,
// and the spread its round's fixed times get. margin-cat-letters.qml
// holds its round.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRests.js" as Rests
import "MarginCatTrots.js" as Trots

QtObject {
    // What it does sat, with a letter out and lying, its head after her,
    // what it costs and the spread, in turn: Cases.js keeps each that
    // fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            eases(expect);
            cuts(expect);
            offers(expect);
            lies(expect);
            heeds(expect);
            costs(expect);
            spreads(expect);
            slices(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Sat at ease beside three letters, and sat up holding one out.
    readonly property var sat3: Ledge.plan(Mail.bare(), 3, false).done
    readonly property var waiting: Ledge.plan(sat3, 3, true).done
    function idle(from: var, roll: real): var {
        return Posts.idles(from, roll, Ledge.pace);
    }
    function poses(showing: var): var {
        return Ledge.posed(Ledge.drawn(showing));
    }
    function frames(showing: var): var {
        return showing.steps.map(step => Math.round(step.ms / Trots.TICK));
    }
    // A blink's drawings, shut quicker than it opens, and the same turned about.
    readonly property var blink: ["puppyOfferingShut", "puppyOfferingLidded", "puppyOffering"]
    readonly property var away: blink.map(pose => `${pose}>`)

    // Her setting off never waits on an idle of his (E6N55C, 2026-12-18:
    // "let her set-off cut his idle at the next drawing it may stop at").
    function cuts(expect) {
        const tick = Trots.TICK;
        const rolls = Array.from({ length: 50 }, (_, nth) => nth / 50);
        // The most frames any idle holds him yet, whichever frame of it she sets off at.
        const holds = from => Math.max(...rolls.map(roll => idle(from, roll)).map(one =>
            Math.max(...Array.from({ length: Math.round(one.ends / tick) }, (_, nth) =>
                Math.round((Posts.cut(one, (nth + 0.5) * tick).ends - nth * tick) / tick)))));
        const cut = (roll, frame) => Posts.cut(idle(sat3, roll), (frame - 0.5) * tick);
        const [looks, scratches, wags, lain] = [cut(0.85, 10), cut(0.9, 12), cut(0.78, 5),
            cut(0.97, 20)];
        expect("she sets off as an idle of his plays: it holds him 20 frames at the most, sat "
            + "at ease or with a letter out, where a look up at her held him 80",
            [holds(sat3), holds(waiting)], [20, 20]);
        expect("his look up is left the frame she goes, for his sit; his scratch at his next "
            + "leg raised, shown three frames; his wag at his sit between two; lying, he lies",
            [poses(looks), frames(looks), poses(scratches), frames(scratches), poses(wags),
                frames(wags), [looks, scratches, wags].map(one => one.done === sat3
                    || JSON.stringify(one.done) === JSON.stringify(sat3)),
                frames(lain), lain.done.puppy.set],
            [["puppyLookingUp", "puppyOffering"], [10, 8],
                ["puppyScratchingA", "puppyScratchingB", "puppyScratchingA", "puppyOffering"],
                [10, 8, 3, 8], ["puppyOfferingWag", "puppyOffering"], [12, 8],
                [true, true, true], [8, 8, 4], "lying"]);
    }

    // At ease it's never still for long, and never busy (ruling 3): most
    // of what it does is small.
    function eases(expect) {
        expect("sat, he blinks, once or twice: a few frames, and back in his sit",
            [[0.1, 0.5].map(roll => poses(idle(sat3, roll))),
                [0.1, 0.5].map(roll => frames(idle(sat3, roll)))],
            [[blink, blink.concat(blink)], [[8, 8, 1], [8, 8, 9, 8, 8, 1]]]);
        // A dog's ear goes at a sound, and doesn't always go twice.
        const flick = ["puppyOfferingFlicked", "puppyOffering"];
        expect("or an ear twitches, up and back, one time in three twice, with a letter out too",
            [poses(idle(sat3, 0.4)), frames(idle(sat3, 0.4)), poses(idle(sat3, 0.33)),
                frames(idle(sat3, 0.33)), poses(idle(waiting, 0.5)),
                Rests.large(idle(sat3, 0.4)), idle(waiting, 0.5).done],
            [flick, [8, 1], flick.concat(flick), [8, 8, 8, 1], flick, false, waiting]);
        const inward = idle(sat3, 0.6);
        const outward = idle(inward.done, 0.1);
        expect("or he breathes in, a drawing, holds it for a rest of its own with no frame drawn, "
            + "and out at his next whatever its roll",
            [poses(inward), frames(inward), inward.done.puppy.set,
                [Rests.rests(0, 1, inward.done), Rests.rests(0.5, 2, inward.done)]
                    .map(ms => Math.round(ms)),
                poses(outward), frames(outward), outward.done],
            [["puppyOfferingBreath"], [1], "sat", [667, 1667], ["puppyOffering"], [1], sat3]);
        // More of his own to do (Joel, 2026-12-15: "i want more attention on
        // the dog", "he just starees at me"), each begun and ended in his sit.
        const scratch = poses(idle(sat3, 0.9));
        expect("now and then a wag, a look up at her, or a scratch behind his ear, three strokes",
            [poses(idle(sat3, 0.78)), poses(idle(sat3, 0.85)), scratch.slice(0, 3),
                scratch.length, scratch[scratch.length - 1],
                [0.1, 0.5, 0.6, 0.78, 0.85, 0.9].every(roll => Ledge.drawn(idle(sat3, roll))
                    .every(on => on.stands.puppy.x === Letters.SEAT
                        && on.stands.puppy.set === "sat"
                        && JSON.stringify(on.stands.lie) === JSON.stringify(sat3.lie)))],
            [["puppyOfferingWag", "puppyOffering", "puppyOfferingWag", "puppyOffering"],
                ["puppyLookingUp", "puppyOffering"],
                ["puppyScratchingA", "puppyScratchingB", "puppyScratchingA"], 8, "puppyOffering",
                true]);
        // Her top may end where his sit does: what's drawn further out
        // than that is played only where the top goes on under it.
        const short = roll => poses(Posts.idles(sat3, roll,
            Object.assign({}, Ledge.pace, { ends: Letters.REACH })))[0];
        const inks = [Mail.DRAWN.looks].concat(Mail.DRAWN.scratches, [Mail.DRAWN.lies])
            .map(pose => Ledge.across(pose)[1]);
        expect("where her top ends at his sit he looks up at her instead: no paw or rump past it",
            [short(0.9), short(0.97), inks, [Mail.OUT.scratches, Mail.OUT.lies],
                Letters.REACH - Letters.SEAT - 1, Mail.LIES + Ledge.across(Mail.DRAWN.lies)[0]
                    - (Letters.BAG + Letters.BAG_INK.right) - 1],
            ["puppyLookingUp", "puppyLookingUp", [27, 28, 28, 31], [28, 31], 27, 2]);
        expect("his rests between are two and a half to six seconds, at the theme's pace, and "
            + "nobody's there: nothing to play",
            [Rests.rests(0, 1, sat3), Rests.rests(0.5, 1, sat3), Rests.rests(0.5, 2, sat3),
                idle(Mail.bare(), 0.2)], [2500, 4250, 8500, null]);
        // Mostly still with small life in him, not busy: his eye is on his
        // work beside him.
        const calm = Object.assign({}, Ledge.pace, { calm: true });
        expect("after a larger thing his next is a small one, whatever its roll, and his rest "
            + "before it is from the longer half",
            [[0.78, 0.85, 0.9, 0.97, 0.6].map(roll => poses(Posts.idles(sat3, roll, calm))[0]),
                [0.78, 0.85, 0.9, 0.97].map(roll => Rests.large(idle(sat3, roll))),
                [0.1, 0.5, 0.6].map(roll => Rests.large(idle(sat3, roll))),
                [0, 0.5].map(roll => Rests.rests(roll, 1, sat3, true))],
            [[blink[0], blink[0], blink[0], blink[0], "puppyOfferingBreath"],
                [true, true, true, true], [false, false, false], [4250, 5125]]);
    }

    // Holding a letter out he does the same small things, so it's never
    // the stare, and wags now and then; the letter stays out.
    function offers(expect) {
        const letters = showing => Ledge.drawn(showing).map(on => on.stands.held.y);
        const inward = idle(waiting, 0.7);
        expect("holding a letter out he blinks and, one rest in eight, wags, the letter still",
            [[0.1, 0.6, 0.9].map(roll => poses(idle(waiting, roll))),
                [0.1, 0.6, 0.9].every(roll => Ledge.drawn(idle(waiting, roll)).every(on =>
                    JSON.stringify(on.stands.held) === JSON.stringify(waiting.held)
                    && on.stands.offers && on.stands.puppy.set === "offering")),
                [0.87, 0.88].map(roll => Rests.large(idle(waiting, roll)))],
            [[blink, blink.concat(blink),
                ["puppyOfferingWag", "puppyOffering", "puppyOfferingWag", "puppyOffering"]], true,
                [false, true]]);
        // Two wags ten seconds apart are a nag, whatever the average.
        const since = ms => Object.assign({}, Ledge.pace, { since: ms });
        expect("a letter out, he wags no more for 25 seconds after a wag: he blinks instead",
            [[24999, 25000].map(ms => poses(Posts.idles(waiting, 0.9, since(ms)))[0]),
                poses(Posts.idles(waiting, 0.9, Object.assign(since(49999), { slowdown: 2 })))[0]],
            [[blink[0], "puppyOfferingWag"], blink[0]]);
        expect("and breathes, the letter a row up with his head and down again as he lets it out",
            [poses(inward), letters(inward), letters(idle(inward.done, 0.9)),
                idle(inward.done, 0.9).done],
            [["puppyOfferingBreath"], [waiting.held.y - 1], [waiting.held.y], waiting]);
        const more = Posts.shows(inward.done, Ledge.want(4, true), Ledge.pace);
        expect("a letter come as he holds a breath: it's let out first, the letter back in his "
            + "jaws' row, and then he's up to fetch it",
            [poses(more).slice(0, 2), Ledge.drawn(more)[0].stands.held.y, waiting.held.y],
            [["puppyOffering", Mail.DRAWN.heaves], -2, -2]);
    }

    // A dog that lies down stays down: half a minute or so, and what
    // wants him has him up at once.
    function lies(expect) {
        const down = idle(sat3, 0.97);
        const placed = showing => Ledge.drawn(showing)
            .map(on => [on.stands.puppy.pose, on.stands.puppy.x]);
        const after = (from, ms, roll) => Posts.idles(from, roll,
            Object.assign({}, Ledge.pace, { since: ms }));
        // A dog slides his fore paws out from his sit: he never stands to lie.
        expect("or he lies down, chin on his paws: he slides down from his sit, never standing "
            + "for it, and never over two pixels a drawing",
            [placed(down), frames(down), down.done.puppy.set, Rests.large(down)],
            [[["puppySlidingA", 75], ["puppySlidingB", 77], ["puppyLying", 78]], [8, 8, 30],
                "lying", true]);
        // Lain he had no life: his eyes close to a doze and open before he
        // rises. Lids that droop in a blink's time are a blink, so each
        // way they're half down for a rest of their own.
        const droops = idle(down.done, 0.3);
        const dozed = idle(droops.done, 0.99);
        const held = stands => [0, 0.5].map(roll => Math.round(Rests.rests(roll, 1, stands)));
        expect("lain, his lids droop at his first rest, held most of a second with no frame "
            + "drawn, and shut: a doze, the one drawing kept",
            [placed(droops), frames(droops), held(droops.done), placed(dozed), frames(dozed),
                [droops, dozed].map(showing => Rests.large(showing)), held(dozed.done),
                [after(dozed.done, 24999, 0.9), after(dozed.done, 60000, 0.83)]],
            [[["puppyLyingLidded", 78]], [1], [800, 1000], [["puppyLyingShut", 78]], [1],
                [false, false], [2500, 4250], [null, null]]);
        const stirs = after(dozed.done, 25000, 0.9);
        const up = idle(stirs.done, 0);
        expect("he lies on 25 seconds at the least and then through five rests in six; then he "
            + "stirs, his lids half up for half a second, his eyes open, and he's up through "
            + "his slide and sat again",
            [placed(stirs), frames(stirs), held(stirs.done), Rests.large(stirs), placed(up),
                frames(up), up.done.puppy, Rests.large(up)],
            [[["puppyLyingLidded", 78]], [1], [400, 500], false, [["puppyLying", 78],
                ["puppySlidingB", 77], ["puppySlidingA", 75], ["puppyOffering", 74]], [8, 8, 8, 8],
                sat3.puppy, true]);
        const called = Ledge.plan(dozed.done, 4, false);
        expect("a letter has him up at once: his eyes open first, then onto his feet back "
            + "through his slide, his chest first and then his rump, never a crouch backwards",
            [Ledge.beats(called)[0], placed(called).slice(0, 7), frames(called).slice(0, 7),
                Ledge.beats(Ledge.plan(down.done, 4, false))[0],
                placed(Ledge.plan(down.done, 4, false))[0]],
            ["fetches", [["puppyLyingLidded", 78], ["puppyLying", 78], ["puppySlidingB", 77],
                ["puppySlidingA", 75], [Mail.DRAWN.settles, 75], [Mail.DRAWN.squats, 76],
                [Mail.DRAWN.stands, 76]], [8, 8, 8, 8, 8, 7, 8], "fetches", ["puppySlidingB", 77]]);
    }

    // His head goes after her as she plays in sight of him.
    function heeds(expect) {
        const her = (out, up) => ({ out, up });
        const at = Letters.SEAT + Letters.SQUARE / 2;
        const turned = (was, one) => Rests.heeds(
            Object.assign({}, sat3.puppy, was === "" ? {} : { minds: was }), one);
        expect("he looks up as she's twenty over her ground and down under eight; about as "
            + "she's two dozen past his middle and back as she's eight short of it; only at ease",
            [[19, 20].map(up => turned("", her(0, up))), [8, 7].map(up => turned("up", her(0, up))),
                [24, 25].map(past => turned("", her(at + past, 0))),
                [-7, -8].map(past => turned("round", her(at + past, 0))),
                Rests.heeds(waiting.puppy, her(0, 40)), Rests.heeds(null, her(0, 40))],
            [["", "up"], ["up", ""], ["", "round"], ["round", ""], null, null]);
        const up = Rests.turns(sat3, "up", Ledge.pace);
        const round = Rests.turns(up.done, "round", Ledge.pace);
        const back = Rests.turns(round.done, "", Ledge.pace);
        expect("up at her in one drawing; about on his seat through the square-on one, never "
            + "held, to sit side on the other way; and back the same",
            [poses(up), up.done.puppy, poses(round), frames(round), round.done.puppy,
                poses(back), back.done, Ledge.beats(round),
                round.steps.map(step => step.rest)],
            [["puppyLookingUp"],
                Object.assign({}, sat3.puppy, { pose: "puppyLookingUp", minds: "up" }),
                ["puppyOffering", "puppyWaiting", "puppyOffering>"], [6, 5, 6],
                Object.assign({}, sat3.puppy, { faces: 1, minds: "round" }),
                ["puppyWaiting", "puppyOffering"], sat3, ["heeds"], [false, false, true]]);
        expect("turned about he does only the small things, the way he's turned; looking up, "
            + "none",
            [[0.1, 0.6, 0.85, 0.97].map(roll => poses(idle(round.done, roll))),
                idle(round.done, 0.85).done.puppy, idle(up.done, 0.1)],
            [[away, ["puppyOfferingBreath>"], away, away], round.done.puppy, null]);
    }

    // What it costs the laptop at rest: the frames clocked a minute, each
    // thing's over its rest and its own length, by a roll for each.
    function costs(expect) {
        const clocked = from => {
            let [now, ms, clock, seed, calm, large] = [from, 0, 0, 12345, false, -1e9];
            const roll = () => {
                seed = (seed * 1103515245 + 12345) % 2147483648;
                return seed / 2147483648;
            };
            for (let nth = 0; nth < 4000; nth += 1) {
                ms += Rests.rests(roll(), 1, now, calm);
                const next = Posts.idles(now, roll(),
                    Object.assign({}, Ledge.pace, { calm, since: ms - large }));
                calm = next !== null && Rests.large(next);
                if (next !== null) {
                    ms += next.ends;
                    large = calm ? ms : large;
                    clock += Math.round(next.ends / Trots.TICK);
                    now = next.done;
                }
            }
            return Math.round(clock / (ms / 60000));
        };
        // Its idles before this clocked 504 at ease and 226 with a letter out. Held
        // as long as hers in place they clock 220 and 217, where they were 165 and 134.
        expect("at rest he clocks fewer frames a minute than his idles did, at ease and with a "
            + "letter out",
            [clocked(sat3) < 300, clocked(waiting) < 226], [true, true]);
    }

    // The fixed times of his round, spread by its roll.
    function spreads(expect) {
        const rolled = roll => ({ roll });
        const rolls = [0, 0.1, 0.25, 0.5, 0.75, 0.99];
        const each = (frames, nth) => rolls.map(roll => Rests.spread(rolled(roll), frames, nth));
        expect("a script with no roll keeps each time as it is; with one, a wait is a fifth "
            + "either way and a landing or a squat a frame, no two waits alike",
            [Rests.spread({}, 90, 0), each(90, 0).every(frames => frames >= 72 && frames <= 108),
                each(5, 1).every(frames => frames >= 4 && frames <= 6),
                each(4, 2).every(frames => frames >= 3 && frames <= 5),
                new Set(each(180, 1)).size > 3,
                [1, 2, 3].map(nth => Rests.spread(rolled(0.37), 180, nth))],
            [90, true, true, true, true, [208, 207, 149]]);
    }

    // A plan made a turn's room at a time (E6N55C, 2026-12-18: "no one stretch
    // of his planning over a frame").
    function slices(expect) {
        const plans = Rests.plans(10);
        let made = 0;
        const way = name => Rests.kept(plans, name, () => {
            made += 1;
            return name;
        }, 4);
        const thrown = name => {
            try {
                return way(name);
            } catch (late) {
                return late;
            }
        };
        expect("what a plan keeps is made once and costs its turn room; with too little "
            + "left the plan is cut short, nothing made, and what's kept is had for nothing",
            [way("one"), way("one"), way("two"), thrown("three") === Rests.LATER, made,
                plans.room, thrown("two")],
            ["one", "one", "two", true, 2, 2, "two"]);
        const chase = { her: 300, left: 5000 };
        const first = Rests.slices(null, "a row by her", chase, 1000);
        first.memo.room = 0;
        const next = Rests.slices(first, "a row by her", { her: 296, left: 4983 }, 1017);
        const other = Rests.slices(next, "gone", chase, 1034);
        const late = Rests.slices(next, "a row by her", chase, 1000 + Rests.STALE);
        expect("a first turn has a turn's room and her as she is; cut short, the next has "
            + "that room again and all the first made, for her as she was then; another "
            + "want, or the same one half a second on, is planned anew",
            [first.cuts === 1, next === first, next.chase === chase, next.memo.room,
                other === next, other.cuts, late === next, late.memo === next.memo],
            [true, true, true, Rests.ROOM, false, 0, false, false]);
    }
}
