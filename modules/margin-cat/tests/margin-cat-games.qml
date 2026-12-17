// The margin cat's plays that move it (MarginCatGames.js): a hop, a pounce
// at nothing and its ball of yarn, by itself or by Joel's clicks, each a
// way of the walk's own beats, so
// they keep the rules a walk keeps (RSCH-20261113-24R2QV): whole cells, a
// leap that rises, tucks and falls, and no drawing seen for less than two
// frames at 60 Hz, and how often the yarn comes (MarginCatPlays.js). Run in
// Qt's own JavaScript engine, the one the shell
// runs it in: the `the-margin-cat-sits-above-its-column` check copies
// modules/margin-cat's scripts beside this file and runs `qml -platform
// offscreen margin-cat-games.qml`.
import QtQuick
import "MarginCat.js" as MarginCat
import "MarginCatDrawings.js" as Drawings
import "MarginCatGames.js" as Games
import "MarginCatPlays.js" as Plays
import "MarginCatWays.js" as Ways
import "MarginCatYarn.js" as Yarn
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
        rooms(expect);
        yarn(expect);
        falls(expect);
        rests(expect);
        turnedDown(expect);
        drawn(expect);
        pounce(expect);
        hop(expect);
        clicks(expect);
        drops(expect);
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // Each millisecond of a play, as the screen would draw it.
    function frames(played) {
        return Array.from({ length: Math.ceil(played.ends) }, (_, t) => Games.frame(played, t));
    }

    // The frames of the beat named `name`, every one it has.
    function during(played, name) {
        return frames(played).filter(frame => frame.beat === name);
    }

    // The shortest any drawing of `of` holds, in ms, but the first and the
    // last, which the sitting cat holds on either side.
    function shortest(all, of) {
        const runs = [];
        for (const [t, frame] of all.entries()) {
            if (t === 0 || of(frame) !== of(all[t - 1]))
                runs.push(0);
            runs[runs.length - 1] += 1;
        }
        return Math.min(...runs.slice(1, -1));
    }

    // Where it may play from its seat: within its window's column and the
    // screen, and no further than what it keeps off, the corner's things
    // and the letters beside it (MarginCatLetters.js's kept).
    function rooms(expect) {
        expect("its room runs to its column's ends", Games.room(Seated.sat()),
            { left: 100, right: 892 });
        expect("and no further than its window",
            Games.room(Seated.sat({ column: { left: 50, top: 30, width: 200 } })),
            { left: 50, right: 142 });
        // Letters lying from 113 to 160 on its right, and the corner's
        // things standing from 900 across.
        const letters = { from: 113, to: 160 };
        const corner = { from: 900, to: 1000 };
        expect("and stops short of what it keeps off, on the side each is",
            [Games.room(Seated.sat({ keeps: [corner] })),
                Games.room(Seated.sat({ keeps: [letters, corner] })),
                Games.room(Seated.sat({ keeps: [{ from: 40, to: 87 }, corner] }))],
            [{ left: 100, right: 792 }, { left: 100, right: 5 }, { left: 13, right: 792 }]);
        expect("so nothing it plays with lands on a letter: its yarn comes from the other side",
            [Games.play("yarn", Seated.sat({ keeps: [letters] })).way,
                Games.play("yarn", Seated.sat()).way], [-1, 1]);
        expect("nowhere without a seat", Games.room(Seated.sat({ seat: null })), null);
    }

    // The yarn drops in beside it, it bats it on, crouches, wiggles, leaps
    // on it, holds it and sends it off, keeping its thread's end (Joel,
    // 2026-12-16: "the ball of yarn should drop down from above"; falls()
    // has it going over her window's side).
    function yarn(expect) {
        const played = Games.play("yarn", Seated.sat());
        const all = frames(played);
        const at = t => Games.frame(played, t);
        const beat = name => played.beats.find(each => each.name === name);
        const last = name => at(beat(name).ends - 1e-6);
        expect("the yarn's beats, in order", played.beats.map(each => each.name),
            ["waits", "waits", "waits", "notices", "eyes", "bats", "watches", "crouches",
                "wiggles", "wiggles", "wiggles", "wiggles", "leaps", "lands", "pins", "pays",
                "sends"]);
        const left = Games.play("yarn", Seated.sat({ seat: { x: 500, y: 20 },
            column: { left: 0, top: 30, width: 528 } }));
        expect("it plays toward the more room", [played.way, left.way], [1, -1]);
        const coming = played.beats.filter(each => each.name === "waits");
        const through = each => all.slice(Math.ceil(each.begins), Math.ceil(each.ends));
        const dropping = through(coming[0]);
        expect("the yarn drops in from wholly over the screen's top, two cells short of its paws",
            [at(0).yarn.x, at(0).yarn.y, at(0).yarn.within], [110, -8, { left: 0, right: 1000 }]);
        expect("on either side of it, drawn over the whole screen",
            [Games.frame(left, 0).yarn.x, Games.frame(left, 0).yarn.within],
            [490, { left: 0, right: 1000 }]);
        expect("straight down, quickening, a quarter of the way in half the time",
            [dropping.every(frame => frame.yarn.x === 110),
                dropping.every((frame, i) => i === 0 || frame.yarn.y >= dropping[i - 1].yarn.y),
                dropping[Math.floor(dropping.length / 2)].yarn.y], [true, true, -1]);
        expect("to the ground she sits on, where it bounces six cells up, then two, and lies",
            [coming.map(each => Math.min(...through(each).map(frame => frame.yarn.y))),
                coming.map(each => at(each.ends - 1e-6).yarn.y)], [[-8, 14, 18], [20, 20, 20]]);
        const low = Games.play("yarn", Seated.sat({ seat: { x: 100, y: 300 } }));
        expect("from the same height a ms each ms faster, so the lower she sits the longer",
            [Math.round(coming[0].ends), Math.round(low.beats[0].ends)], [237, 785]);
        expect("it comes wound, in its one drawing, with no thread",
            [Array.from(new Set(coming.reduce((them, each) => them.concat(through(each)), [])
                .map(frame => frame.yarn.pose))), at(0).yarn.thread], [["yarn"], undefined]);
        const rolling = during(played, "pays");
        const turns = ["yarn", "yarnRollingA", "yarnRollingB", "yarnRollingC"];
        expect("it turns as it rolls, through all four of its drawings, never mirrored",
            [Array.from(new Set(rolling.map(frame => frame.yarn.pose))).sort(),
                all.every(frame => frame.yarn.facing === -1),
                frames(left).every(frame => frame.yarn === null || frame.yarn.facing === -1)],
            [turns, true, true]);
        // Rolling right it turns back, as a wheel does, and rolling left on: each
        // from how its bat left it lying.
        const turned = them => them.map(frame => frame.yarn.pose)
            .filter((pose, i, all) => i === 0 || pose !== all[i - 1]).slice(0, 5);
        expect("rolling the other way it turns the other way through them",
            [turned(rolling), turned(during(left, "pays"))],
            [["yarnRollingA", "yarn", "yarnRollingC", "yarnRollingB", "yarnRollingA"],
                ["yarnRollingC", "yarn", "yarnRollingA", "yarnRollingB", "yarnRollingC"]]);
        // Each of the four is a drawing of its own: the wheel's turn shows.
        const differ = (one, other) => Drawings.pixels[one].reduce((count, row, y) => count
            + row.split("").filter((shade, x) => shade !== Drawings.pixels[other][y][x]).length, 0);
        expect("each drawing of its turn differs from every other in forty pixels or more",
            turns.every(one => turns.every(other => one === other || differ(one, other) >= 40)),
            true);
        // How many cells each drawing of a roll covers but its first and last, which
        // start and stop part way through one.
        const strides = them => {
            const changes = them.filter((frame, i) => i > 0
                && frame.yarn.pose !== them[i - 1].yarn.pose).map(frame => frame.yarn.x);
            return Array.from(new Set(changes.slice(1).map((x, i) => Math.abs(x - changes[i]))));
        };
        expect("each drawing of a roll the same ground, two cells batted, more the further sent",
            [strides(during(played, "watches")), strides(rolling), strides(during(left, "pays"))],
            [[2], [21], [12]]);
        // Joel, 2026-12-14: "having a trailing string that stsays the same length makes no
        // sense". Her paw keeps its end where she pinned the ball, and the ball pays it out.
        expect("its thread starts under her paw as she sends it, where the ball's middle lay",
            [last("pins").yarn.thread, at(beat("pays").begins).yarn.thread,
                at(beat("pays").begins).pose],
            [undefined, { from: 121, to: 121, y: 20, hangs: null }, "battingLeft"]);
        const paid = rolling[1500].yarn;
        const leftPaid = during(left, "pays")[1500].yarn;
        const whole = x => x;
        expect("and lies from there to under the ball's middle as it rolls off, either way",
            [paid, leftPaid].map(yarn => [yarn.x, Yarn.laid(yarn.thread, whole)]),
            [[779, { x: 121, width: 662, fromRight: false }],
                [115, { x: 119, width: 368, fromRight: true }]]);
        expect("and no end is drawn on the ball, which stands in the middle of its square",
            turns.map(name => [Drawings.pixels[name].map(row => row.search(/[^.]/))
                .filter(from => from >= 0).reduce((least, from) => Math.min(least, from)),
                Drawings.pixels[name].map(row => row.length - 1 - row.search(/[^.]\.*$/))
                    .filter(from => from < 32).reduce((least, from) => Math.min(least, from))]),
            [[8, 8], [8, 8], [8, 8], [8, 8]]);
        expect("the cat sits as it sat while it comes",
            [at(100).pose, at(100).facing, at(100).x], ["sitting", 0, 100]);
        expect("then turns its head to it, ears up",
            [at(beat("notices").begins).pose, at(beat("notices").begins).facing],
            ["earFlick", 1]);
        expect("and eyes it as long as it thinks, the yarn lying as it stopped",
            [beat("eyes").ends - beat("eyes").begins, at(beat("eyes").begins).yarn.turn,
                at(beat("eyes").begins).yarn.pose], [650, 0, "yarn"]);
        expect("batted on, it turns as it rolls, and lies as it stopped again",
            [during(played, "watches").map(frame => frame.yarn.turn)
                .filter((turn, i, them) => i === 0 || turn !== them[i - 1]),
                last("watches").yarn.turn, at(beat("crouches").begins).yarn.pose],
            [[0, 3, 2, 1], 1, "yarnRollingA"]);
        expect("a bat sends it seven cells on",
            [last("bats").pose, last("watches").yarn.x], ["battingLeft", 117]);
        // Her eye is on it, her face turned to it and her tail's tip twitching; her bat brings
        // her paw up, through and out low, and she sets it down as she watches the yarn go,
        // and after she's pinned it (Joel, 2026-12-15: "the batting does not look like her
        // paw is attached to her"; 2026-12-14: "action in every part of her body").
        const drawnIn = name => during(played, name).map(frame => frame.drawing)
            .filter((drawing, i, them) => i === 0 || drawing !== them[i - 1]);
        expect("eyeing her yarn her face is turned to it and her tail's tip twitches",
            drawnIn("eyes"), ["eyeing", "eyeingSwish", "eyeing", "eyeingSwish"]);
        expect("her bat brings her paw up, through and out low, and she sets it down after",
            [drawnIn("bats"), drawnIn("watches").slice(0, 2), drawnIn("sends").slice(0, 2)],
            [["pawRaised", "battingMid", "battingLeft"], ["pawRaised", "lookingAbout"],
                ["pawRaised", "sitting"]]);
        expect("it crouches a cell back",
            [at(beat("crouches").begins).pose, last("crouches").x], ["pouncing", 99]);
        const wiggling = played.beats.filter(each => each.name === "wiggles");
        expect("and wiggles a cell back and forth, crouched",
            [wiggling.map(each => at(each.begins).x), wiggling.map(each => at(each.begins).pose)],
            [[99, 98, 99, 98], ["pouncing", "pouncing", "pouncing", "pouncing"]]);
        const leaping = during(played, "leaps");
        expect("it leaps three cells high, rising and reaching down",
            [Math.min(...leaping.map(frame => frame.y)), leaping[0].pose,
                leaping[leaping.length - 1].pose], [17, "leaping", "falling"]);
        // The yarn lies from 117; its front half is over it from 113.
        expect("and lands crouched, its front paws on the yarn",
            [at(beat("lands").begins).pose, at(beat("lands").begins).x, at(beat("lands").begins).y],
            ["pouncing", 113, 20]);
        expect("holds it with the paw on its side", at(beat("pins").begins).pose,
            "battingLeft");
        // Her window's side is the screen's here, both ways: it rolls off the screen.
        const gone = one => [Games.frame(one, one.beats[one.beats.length - 1].begins).yarn.x,
            Games.frame(one, one.ends - 1e-6).yarn.thread];
        expect("and sends it off the screen's edge, slowing, never back",
            [rolling.every((frame, i) => i === 0 || frame.yarn.x >= rolling[i - 1].yarn.x),
                paid.x - rolling[0].yarn.x > rolling[2999].yarn.x - paid.x,
                rolling.every(frame => frame.yarn.y === 20)], [true, true, true]);
        expect("wholly off it, then lets its thread go to run off after it along the top",
            [gone(played), gone(left)],
            [[1000, { from: 1004, to: 1004, y: 20, hangs: null }],
                [-8, { from: -4, to: -4, y: 20, hangs: null }]]);
        expect("it's done where it landed, the yarn gone",
            [at(played.ends).done, at(played.ends).x, played.to, at(played.ends).yarn],
            [true, 113, { x: 113, y: 20 }, null]);
        expect("the cat and the yarn each move in whole cells",
            all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)
                && Number.isInteger(frame.yarn.x) && Number.isInteger(frame.yarn.y)), true);
        // Half a cell where the screen says her drawing's pixels (Joel, 2026-12-15: "i want to
        // make sure we have a good amount of frames").
        const fine = frames(Games.play("yarn", Seated.sat({ grain: 0.5 })));
        const halves = pick => fine.map(frame => pick(frame) * 2);
        expect("and by her drawing's pixels, half a cell, where her screen says them",
            [halves(frame => frame.x), halves(frame => frame.yarn.x)]
                .map(all => [all.every(Number.isInteger), all.some(x => x % 2 !== 0)]),
            [[true, true], [true, true]]);
        expect("no drawing of either shows for less than two frames at 60 Hz",
            [shortest(all, frame => frame.pose) >= 33,
                shortest(all, frame => frame.yarn.pose) >= 33], [true, true]);
        expect("the theme's slowdown stretches all of it",
            Games.play("yarn", Seated.sat({ slowdown: 2 })).ends, played.ends * 2);
        expect("with no room for the yarn, there's no play",
            Games.play("yarn", Seated.sat({ column: { left: 95, top: 30, width: 16 } })), null);
    }

    // Sent off a window's side in view (Joel, 2026-12-16: "when knocked off
    // the side it should unravel and disappear off the edge of the window
    // down to the bottom of the screen where it disappears"): it rolls to
    // the side, tips over the corner and falls beside the window, unwinding,
    // its thread from her paw along the top and down the side; then she
    // lets go. Her window here ends at 400, and playing leftward at 300.
    function falls(expect) {
        const played = Games.play("yarn", Seated.sat({ column: { left: 0, top: 30, width: 400 } }));
        const leftward = Games.play("yarn", Seated.sat({ seat: { x: 700, y: 20 },
            column: { left: 300, top: 30, width: 500 } }));
        const all = frames(played);
        const stretch = (one, nth) => {
            const each = one.beats.filter(beat => beat.name === "pays")[nth];
            return frames(one).slice(Math.ceil(each.begins), Math.ceil(each.ends));
        };
        const [rolling, tipping, falling] = [0, 1, 2].map(nth => stretch(played, nth));
        const final = them => them[them.length - 1].yarn;
        expect("sent off her window's side she pays its thread out in three beats, then lets go",
            played.beats.slice(-5).map(each => each.name),
            ["pins", "pays", "pays", "pays", "sends"]);
        const half = Math.floor(rolling.length / 2);
        expect("it rolls to the side, slowing, till its middle is over the corner",
            [tipping[0].yarn.x + 4, final(rolling).y,
                rolling[half].yarn.x - rolling[0].yarn.x > final(rolling).x - rolling[half].yarn.x],
            [400, 20, true]);
        const steps = them => them.every((frame, i) => i === 0
            || (frame.yarn.x >= them[i - 1].yarn.x && frame.yarn.y >= them[i - 1].yarn.y));
        expect("tips over it, on and down and never back, till its art is clear of the side",
            [steps(tipping), falling[0].yarn.x + 8 * 0.25, final(tipping).y, tipping.length],
            [true, 400, 24, 200]);
        const fell = falling.map(frame => frame.yarn.y);
        const midway = fell[Math.floor(fell.length / 2)];
        expect("and falls from there to under the screen's bottom, quickening",
            [fell[0], final(falling).y, fell.every((y, i) => i === 0 || y >= fell[i - 1]),
                midway - fell[0] < final(falling).y - midway], [24, 600, true, true]);
        // Each drawing's art is narrower than the last, so its square moves in to keep
        // its art against the side.
        const looks = them => them.map(frame => [frame.yarn.pose, frame.yarn.x])
            .filter((look, i, all) => i === 0 || look[0] !== all[i - 1][0]);
        const inset = pose => Yarn.UNWINDS.find(one => one.pose === pose).inset * 0.25;
        expect("unwinding through its drawings, smaller each, its art against the window's side",
            [looks(falling).map(look => look[0]),
                looks(falling).map(look => look[1] + inset(look[0])),
                looks(stretch(leftward, 2)).map(look => look[1] + 8 - inset(look[0]))],
            [Yarn.UNWINDS.map(one => one.pose), [400, 400, 400, 400], [300, 300, 300, 300]]);
        const spans = Yarn.UNWINDS.map(one => falling.filter(frame =>
            frame.yarn.pose === one.pose).length);
        expect("each for as long as the others, none under two frames at 60 Hz",
            [Math.max(...spans) - Math.min(...spans) <= 1, Math.min(...spans) >= 33], [true, true]);
        // What the theme drew: where each one's art starts from its square's side, either
        // side alike, and how far down from its top.
        const drawn = Yarn.UNWINDS.map(one => {
            const rows = Drawings.pixels[one.pose];
            const lit = rows.map(row => row.split("").map((shade, x) => (shade === "." ? -1 : x))
                .filter(x => x >= 0));
            const across = lit.reduce((them, row) => them.concat(row), []);
            return { pose: one.pose, inset: Math.min(...across),
                top: lit.findIndex(row => row.length),
                even: Math.min(...across) === 31 - Math.max(...across) };
        });
        expect("the insets and tops it hangs by are its drawings' own, as far in either side",
            drawn, Yarn.UNWINDS.map(one => Object.assign({}, one, { even: true })));
        const hung = falling[600].yarn;
        expect("its thread lies from her paw to the corner and hangs down the side to the ball",
            [hung.pose, hung.thread.from, hung.thread.to, hung.thread.hangs.x,
                hung.thread.hangs.from, hung.thread.hangs.to - hung.y],
            ["yarnUnwindingB", 121, 400.75, 400.375, 28, (23 + Yarn.MEETS) * 0.25]);
        expect("over the ball's middle till it's past the corner, with none hanging",
            [rolling[100].yarn.thread.to - rolling[100].yarn.x, rolling[100].yarn.thread.hangs],
            [4, null]);
        const hangs = tipping.map(frame => frame.yarn.thread.hangs).filter(one => one !== null);
        expect("and none hanging up from the corner while the ball is still tipping over it",
            [hangs.length > 0, hangs.every(one => one.to >= one.from)], [true, true]);
        const slipping = during(played, "sends").map(frame => frame.yarn.thread);
        const along = slipping.map(thread => thread.from);
        const down = slipping.map(thread => thread.hangs.from);
        expect("let go, its end runs along the top and down the side after it, never back",
            [along[0], Math.max(...along), down[0], down[down.length - 1] > 590,
                along.every((x, i) => i === 0 || x >= along[i - 1]),
                down.every((y, i) => i === 0 || y >= down[i - 1]),
                down.find((y, i) => along[i] < 400.75)],
            [121, 400.75, 28, true, true, true, 28]);
        expect("the ball under the screen's bottom all that while, and gone when she's done",
            [during(played, "sends").every(frame => frame.yarn.y >= 600),
                Games.frame(played, played.ends).yarn, Games.frame(played, played.ends).done],
            [true, null, true]);
        expect("she sits where she landed, her paw set down as she lets go",
            [played.to, during(played, "sends")[0].drawing, all.every(frame => frame.y === 20
                || frame.beat === "leaps")], [{ x: 113, y: 20 }, "pawRaised", true]);
        expect("it hangs by its drawing's pixels, a quarter cell here, and rolls in whole cells",
            [all.every(frame => Number.isInteger(frame.yarn.x * 4)
                && Number.isInteger(frame.yarn.y * 4)),
                rolling.every(frame => Number.isInteger(frame.yarn.x))], [true, true]);
    }

    // The yarn, its costliest play, comes at most once in 15 minutes,
    // spaced at random, never twice running (VKCF3Z 63b08065): each idle
    // scene drawn from a run of chances (`draws`), as Math.random would
    // give them.
    function rests(expect) {
        const draws = (...chances) => {
            let i = 0;
            return () => chances[i++ % chances.length];
        };
        const long = beats => beats.reduce((all, beat) => all + (beat.ms ?? 0), 0);
        // Enough to draw each of the eight moves, or of the fewer not resting.
        const chances = [0, 0.13, 0.26, 0.38, 0.51, 0.63, 0.76, 0.99];
        expect("the yarn rests 15 to 30 minutes once it's played",
            [Plays.restsFor("yarn", 0), Plays.restsFor("yarn", 1)], [15 * 60_000, 30 * 60_000]);
        expect("the puppy 20 to 40, and a play that never rests, none",
            [Plays.restsFor("puppy", 0), Plays.restsFor("puppy", 1), Plays.restsFor("hop", 1)],
            [20 * 60_000, 40 * 60_000, 0]);
        // A wander drawn may go next door (margin-cat.qml), a wander still.
        const move = played => played.name === "across" ? "wander" : played.name;
        const lately = chances.map(chance => move(Plays.scene("idle", draws(0.8, chance), "",
            { restsIn: { yarn: 1 } })));
        expect("while it rests, its other moves, never the yarn",
            Array.from(new Set(lately)).sort(),
            ["butterfly", "dash", "hop", "hops", "pounce", "puppy", "wander"]);
        const bothRest = chances.map(chance => move(Plays.scene("idle", draws(0.8, chance), "",
            { restsIn: { yarn: 1, puppy: 1 } })));
        expect("while both rest, neither",
            Array.from(new Set(bothRest)).sort(),
            ["butterfly", "dash", "hop", "hops", "pounce", "wander"]);
        expect("its rest over, the yarn again", Plays.scene("idle", draws(0.8, 0.7), "",
            { restsIn: { yarn: 0 } }).name, "yarn");
        expect("one's rest begun keeps the other's, and what's left of each runs down by the clock",
            [Plays.restStarted({ yarn: 5 }, "puppy", 10, 0),
                Plays.restsLeft({ yarn: 100, puppy: 30 }, 40)],
            [{ yarn: 5, puppy: 1_200_010 }, { yarn: 60, puppy: -10 }]);
        let seed = 11;
        const random = () => {
            seed = (seed * 16_807) % 2_147_483_647;
            return seed / 2_147_483_647;
        };
        const played = { yarn: [], puppy: [] };
        let restsUntil = {};
        let clock = 0;
        let lastPlay = "";
        while (clock < 4 * 3_600_000) {
            const coming = Plays.next("idle", random, lastPlay,
                { restsIn: Plays.restsLeft(restsUntil, clock) });
            clock += coming.after;
            lastPlay = coming.scene.name;
            if (played[lastPlay]) {
                played[lastPlay].push(clock);
                restsUntil = Plays.restStarted(restsUntil, lastPlay, clock, random());
            }
            clock += long(coming.scene.beats) + (coming.scene.beats[0]?.play ? 17_000 : 0);
        }
        const apart = times => times.slice(1).map((at, i) => at - times[i]);
        const spaced = (times, fewest, least) => [times.length >= fewest,
            apart(times).every(gap => gap >= least),
            Math.max(...apart(times)) - Math.min(...apart(times)) > 5 * 60_000];
        expect("four idle hours, the yarn a few times, 15 minutes apart at the least, unevenly",
            spaced(played.yarn, 4, 15 * 60_000), [true, true, true]);
        expect("and the puppy a few times, 20 minutes apart at the least, unevenly",
            spaced(played.puppy, 3, 20 * 60_000), [true, true, true]);
    }

    // A play a cat turns down, still walking or held as its beat comes, is
    // neither spent nor rested from: the yarn asked for comes in a later
    // scene, and its rest starts only once a cat begins its play (a test on
    // niri waited a minute for a yarn its first scene's cat had turned
    // down); though an ask no cat takes for 20 s from its first refusal is
    // let go, however many scenes a test's pace brings in that time.
    function turnedDown(expect) {
        const yarn = { play: "yarn", pause: 200 };
        const back = { walk: true, to: "column" };
        const now = 100_000;
        const answering = { answers: true, asked: "yarn", refusedAt: null };
        const refused = Plays.handed(answering, yarn, false, now);
        expect("the yarn asked for, turned down, still asked, and not rested from",
            refused, { answers: false, asked: "yarn", refusedAt: now, rests: "" });
        expect("nor spent by the walk back no cat takes after it",
            Plays.handed(refused, back, false, now + 10), refused);
        expect("the yarn asked for, begun, spent, and its rest begun",
            Plays.handed(answering, yarn, true, now),
            { answers: false, asked: "", refusedAt: null, rests: "yarn" });
        expect("the puppy, begun, its own rest begun, and a pounce none",
            [Plays.handed(answering, { play: "puppy", pause: 200 }, true, now).rests,
                Plays.handed(answering, { play: "pounce", pause: 200 }, true, now).rests],
            ["puppy", ""]);
        expect("begun after it was turned down, spent and its refusal forgotten",
            Plays.handed(Object.assign({}, answering, { refusedAt: now }), yarn, true,
                now + 5_000), { answers: false, asked: "", refusedAt: null, rests: "yarn" });
        expect("a yarn drawn at random, begun, rests and leaves another play asked",
            Plays.handed({ answers: false, asked: "pounce", refusedAt: now }, yarn, true, now),
            { answers: false, asked: "pounce", refusedAt: now, rests: "yarn" });
        expect("a play asked for in place, spent by its first pose",
            Plays.handed({ answers: true, asked: "batting", refusedAt: null },
                { pose: "batting" }, true, now).asked, "");
        expect("asked again while one plays, kept through that one's walk back",
            Plays.handed({ answers: false, asked: "yarn", refusedAt: null }, back, true,
                now).asked, "yarn");
        let left = refused;
        const quick = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map(scene => {
            left = Plays.handed(Object.assign({}, left, { answers: true }), yarn, false,
                now + 300 * scene);
            return left.asked;
        });
        expect("turned down in ten scenes 300 ms apart, still asked", quick,
            Array(10).fill("yarn"));
        const late = [19_999, 20_000].map(after => Plays.handed(
            Object.assign({}, answering, { refusedAt: now }), yarn, false, now + after).asked);
        expect("turned down 20 s after its first refusal, the ask let go", late, ["yarn", ""]);
    }

    // The yarn drawn once a look (MarginCat.companionLooks), as the screen draws
    // it, lights the same device pixels as the drawing it made afresh each
    // frame before, at a cell of 1 and of 2, every frame of a play either
    // way and at whatever it faces (VKCF3Z, f3ca0bb2), the theme's own
    // drawings (MarginCatDrawings.js, from modules/theme/glyphs.nix).
    function drawn(expect) {
        const lit = (drawing, cell) => drawing.reduce((all, row, y) => {
            for (let x = 0; x < row.length; x++)
                for (let n = 0; row[x] === "#" && n < cell * cell; n++)
                    all.push((y * cell + Math.floor(n / cell)) * 64 + x * cell + n % cell);
            return all;
        }, []).join(",");
        const afresh = yarn => MarginCat.turned(Drawings.pixels[yarn.pose] ?? [], yarn.facing);
        const once = yarn => MarginCat.companionDrawn(MarginCat.companionLooks(yarn),
            Drawings.pixels);
        const rolled = [Games.play("yarn", Seated.sat()), Games.play("yarn", Seated.sat({
            seat: { x: 500, y: 20 }, column: { left: 0, top: 30, width: 528 } })),
        Games.play("yarn", Seated.sat({ column: { left: 0, top: 30, width: 400 } }))]
            .reduce((all, played) => all.concat(frames(played)), [])
            .filter(frame => frame.yarn !== null).map(frame => frame.yarn);
        const facings = [1, -1, 0, -0, undefined];
        const posed = Object.keys(Drawings.pixels).reduce((all, pose) =>
            all.concat(facings.map(facing => ({ pose, facing }))), []);
        // Told once for each pose and facing, -0 apart from 0, since tens of thousands of
        // frames share a handful and a drawing is 32 pixels square.
        const told = new Map();
        const differs = yarn => {
            const look = `${yarn.pose} ${yarn.facing} ${1 / yarn.facing}`;
            if (!told.has(look))
                told.set(look, [1, 2].some(cell =>
                    lit(afresh(yarn), cell) !== lit(once(yarn), cell)));
            return told.get(look);
        };
        const differ = [...rolled, ...posed].filter(differs);
        expect("the yarn drawn once a look lights the pixels it lit drawn each frame",
            [rolled.length > 20_000, differ.slice(0, 3)], [true, []]);
        expect("and it lights some, each way it faces",
            [lit(once({ pose: "yarn", facing: 1 }), 2).length > 0,
                lit(once({ pose: "yarn", facing: 1 }), 1)
                    !== lit(once({ pose: "yarn", facing: -1 }), 1)], [true, true]);
        expect("none where there's no yarn",
            MarginCat.companionDrawn(MarginCat.companionLooks(null), Drawings.pixels), []);
    }

    // A pounce at nothing it's sure of: it eyes it, crouches, wiggles,
    // leaps seven cells, lands and looks about.
    function pounce(expect) {
        const played = Games.play("pounce", Seated.sat());
        const all = frames(played);
        expect("a pounce's beats, in order", played.beats.map(each => each.name),
            ["notices", "eyes", "crouches", "wiggles", "wiggles", "wiggles", "wiggles", "leaps",
                "lands", "looks"]);
        expect("it leaps seven cells on from where it sat, with no yarn, and looks",
            [played.to, all.every(frame => frame.yarn === null),
                Games.frame(played, played.ends - 1).pose], [{ x: 107, y: 20 }, true, "earFlick"]);
        expect("in whole cells, no drawing for less than two frames",
            [all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.y)),
                shortest(all, frame => frame.pose) >= 33], [true, true]);
        expect("with no room for its leap, there's no pounce",
            Games.play("pounce", Seated.sat({ column: { left: 95, top: 30, width: 16 } })), null);
    }

    // Its yarn by a click (VKCF3Z 73c59942; Joel, 2026-11-12: "i want to be
    // able to also use my mouse to engage with my animals."): a click on
    // the cat drops it in, and one on the yarn rolls it away from the
    // click, the cat walking after it and batting it on, then sitting.
    function clicks(expect) {
        const fetched = Games.fetch(Seated.sat());
        const at = (played, t) => Games.frame(played, t);
        expect("a click on the cat drops its yarn in, bounced, noticed and eyed",
            fetched.beats.map(each => each.name), ["waits", "waits", "waits", "notices", "eyes"]);
        expect("from wholly over the screen's top, wound, with no thread",
            [at(fetched, 0).yarn.x, at(fetched, 0).yarn.y, at(fetched, 0).yarn.thread],
            [110, -8, undefined]);
        expect("and lies by its paws once it's done, as it landed, the cat sitting where it sat",
            [at(fetched, fetched.ends + 5000).yarn, fetched.to, at(fetched, fetched.ends).pose],
            [{ x: 110, y: 20, within: { left: 0, right: 1000 }, pose: "yarn",
                facing: -1, turn: 0 }, { x: 100, y: 20 }, null]);
        const lain = at(fetched, fetched.ends + 5000).yarn;
        const on = at(Games.chase(Seated.sat(), lain, -1, 0), 0).yarn;
        expect("a click's play takes it up as it lay, still with no thread",
            [on.turn, on.pose, on.thread], [0, "yarn", undefined]);
        expect("with no room to lie, no yarn",
            Games.fetch(Seated.sat({ column: { left: 95, top: 30, width: 16 } })), null);
        const lying = { x: 110, facing: -1 };
        const chased = chance => Games.chase(Seated.sat(), lying, -1, chance);
        const rested = played => at(played, played.ends + 5000).yarn.x;
        const followed = played => played.beats.find(each => each.name === "follows");
        const rolledTo = played => at(played, followed(played).ends - 1e-6).yarn.x;
        expect("a click on the yarn's near side rolls it four to eight cells away",
            [rolledTo(chased(0)), rolledTo(chased(1))], [114, 118]);
        const rolling = frames(chased(1)).filter(frame => frame.beat === "follows")
            .map(frame => frame.yarn.x);
        const half = Math.floor(rolling.length / 2);
        expect("slowing as it goes, never back",
            [rolling.every((x, i) => i === 0 || x >= rolling[i - 1]),
                rolling[half] - rolling[0] > rolling[rolling.length - 1] - rolling[half]],
            [true, true]);
        const played = chased(0);
        expect("the cat's eyes follow it, it walks up to it and bats it on",
            played.beats.map(each => each.name), ["follows", "goes", "bats", "watches"]);
        // She walks up to it straight from watching it roll, sat, and bats it
        // as she stops, with no stand at either end, so the watch's last
        // frames and the bat's first are the half turn (Joel, 2026-12-14:
        // "ensure every frame transition looks beautiful").
        const walks = played.beats.find(each => each.name === "goes");
        const drawnAt = t => at(played, t).drawing;
        expect("she turns half round out of her watch to walk up to it, and into her bat",
            [drawnAt(walks.begins - 67), drawnAt(walks.begins - 66), drawnAt(walks.begins - 1),
                drawnAt(walks.ends), drawnAt(walks.ends + 65), drawnAt(walks.ends + 66)],
            ["earFlick", "halfTurned", "halfTurned", "halfTurned", "halfTurned", "pawRaised"]);
        const swung = frames(played).filter(frame => frame.beat === "bats")
            .map(frame => frame.drawing);
        expect("and half turned first she still swings through each of her bat's drawings",
            ["pawRaised", "battingMid", "battingLeft"]
                .map(drawing => swung.filter(one => one === drawing).length >= 33),
            [true, true, true]);
        expect("two cells short of it, and the bat sends it three more",
            [played.to, rested(played), at(played, played.ends).done],
            [{ x: 104, y: 20 }, 117, true]);
        const short = Games.chase(Seated.sat({ column: { left: 0, top: 30, width: 125 } }), lying,
            -1, 1);
        expect("a cell short of its column's end, and with no room for a bat, it eyes it",
            [rolledTo(short), rested(short), short.beats.map(each => each.name)],
            [116, 116, ["follows", "goes", "eyes"]]);
        const back = Games.chase(Seated.sat(), { x: 130, facing: 1 }, 1, 0);
        expect("clicked on its far side, it rolls back toward the cat, and is batted away",
            [rolledTo(back), back.to, rested(back)], [126, { x: 116, y: 20 }, 129]);
        expect("never nearer the cat than two cells",
            rolledTo(Games.chase(Seated.sat(), { x: 113, facing: 1 }, 1, 1)), 110);
        expect("nor at all where it can't roll a cell",
            Games.chase(Seated.sat(), { x: 110, facing: 1 }, 1, 1), null);
        const all = [fetched, played, short, back].reduce((them, one) =>
            them.concat(frames(one)), []);
        expect("the cat never on the yarn", all.every(frame => frame.yarn === null
            || frame.x + 8 <= frame.yarn.x || frame.yarn.x + 8 <= frame.x), true);
        expect("in whole cells, no drawing of either for less than two frames at 60 Hz",
            [all.every(frame => Number.isInteger(frame.x) && Number.isInteger(frame.yarn.x)),
                [fetched, played, short, back].every(one =>
                    shortest(frames(one), frame => frame.pose) >= 33
                    && shortest(frames(one), frame => frame.yarn.pose) >= 33)], [true, true]);
    }

    // Let go of by Joel's hand (VKCF3Z, 9ead6710; Joel, 2026-11-12: "i
    // want to be able to also use my mouse to engage with my animals."):
    // it falls in its falling drawing, never rising, to the nearest edge
    // under it, or the floor, lands and flicks an ear, and sits there. A
    // window across 0 to 400 from 100 to 300, a cell of air over each top.
    function drops(expect) {
        const top = { left: 0, right: 400, top: 100, bottom: 300, rows: [{ top: 100, bottom: 300 }] };
        const lower = { left: 0, right: 400, top: 100, bottom: 500,
            rows: [{ top: 100, bottom: 300, id: 1 }, { top: 320, bottom: 500, id: 2 }] };
        const from = (x, y) => Seated.sat({ seat: { x, y }, air: 1 });
        const gap = Games.drop(from(100, 20), [top], []);
        const falling = during(gap, "falls");
        expect("let go over a window, it falls onto its top, lands and flicks an ear",
            [gap.beats.map(each => each.name), gap.to, gap.landsOn],
            [["falls", "lands", "looks"], { x: 100, y: 91 }, { floats: false, id: null }]);
        expect("falling the whole way, straight down and never up",
            [falling.every(frame => frame.pose === "falling"),
                falling.every(frame => frame.x === 100),
                falling.every((frame, i) => i === 0 || frame.y >= falling[i - 1].y)],
            [true, true, true]);
        expect("over a window's face, onto the next window's top, never up onto its own",
            [Games.drop(from(100, 150), [lower], []).to, Games.drop(from(100, 150), [lower], [])
                .landsOn, Games.drop(from(100, 150), [top], []).to],
            [{ x: 100, y: 311 }, { floats: false, id: 2 }, { x: 100, y: 592 }]);
        expect("two pixels under a top, it scrambles up nothing and falls to the floor",
            [Games.drop(from(100, 93), [top], []).to, Games.drop(from(100, 93), [top], []).landsOn],
            [{ x: 100, y: 592 }, null]);
        expect("over a floating window, onto its top",
            [Games.drop(from(100, 20), [top], [{ left: 50, right: 300, top: 60, bottom: 200,
                id: 9 }]).to, Games.drop(from(100, 20), [top], [{ left: 50, right: 300,
                top: 60, bottom: 200, id: 9 }]).landsOn], [{ x: 100, y: 51 }, { floats: true, id: 9 }]);
        expect("let go on a top, it only lands and flicks an ear",
            Games.drop(from(100, 91), [top], []).beats.map(each => each.name), ["lands", "looks"]);
        // From the top of the screen to its floor, at 60 Hz: a fall past a
        // third of the screen's height moves its first cell from rest
        // within 100 ms, and on every frame from 200 ms, when it falls a
        // cell a frame, never a cut, each step no more
        // than the fastest fall goes, 54 heights a second, and a cell for
        // whole cells.
        const long = Games.drop(from(100, 0), [], []);
        const ys = Array.from({ length: Math.floor(long.beats[0].ends / (1000 / 60)) + 1 },
            (_, i) => Games.frame(long, i * (1000 / 60)).y);
        const moving = ys.slice(Math.ceil(200 / (1000 / 60)));
        expect("a long fall moves every frame, as far each as the fastest fall goes",
            [ys.indexOf(1) * (1000 / 60) < 100, moving.every((y, i) => i === 0 || y > moving[i - 1]),
                moving.every((y, i) => i === 0 || y - moving[i - 1] <= 54 * 8 / 60 + 1),
                long.to.y],
            [true, true, true, 592]);
    }

    // A hop five cells straight up from a crouch, landing crouched where it
    // sat (VKCF3Z, 5e211585), as a leap's arc and drawings (Joel, 2026-12-14:
    // "the cat's jump looks very low and also seems like the cat's geometry is
    // off, like it is getting squished down"; it was a cell, and at his
    // laptop's scale the screen's top held it to none; then three, as high
    // as her rising and falling drawings, taller then, left room for).
    function hop(expect) {
        const played = Games.play("hop", Seated.sat());
        const hopping = during(played, "hops");
        expect("a hop's beats, in order", played.beats.map(each => each.name),
            ["crouches", "hops", "lands"]);
        expect("five cells up and back where it sat, never along",
            [Math.min(...hopping.map(frame => frame.y)),
                hopping.every(frame => frame.x === 100), played.to], [15, true, { x: 100, y: 20 }]);
        expect("drawn as a leap is",
            hopping.every(frame => ["leaping", "tucked", "falling"].includes(frame.pose)), true);
        // From her sit into her crouch, and from her landing back to her
        // sit, she's half turned between (Joel, 2026-12-14: "ensure every
        // frame transition looks beautiful").
        const drawn = t => Games.frame(played, t).drawing;
        expect("she goes into its crouch and comes out of its landing half turned",
            [drawn(0), drawn(65), drawn(66), drawn(played.ends - 67), drawn(played.ends - 66),
                drawn(played.ends - 1)],
            ["halfTurned", "halfTurned", "pouncing", "pouncing", "halfTurned", "halfTurned"]);
        const pounced = Games.play("pounce", Seated.sat());
        const [crouch, land] = ["crouches", "lands"].map(name =>
            pounced.beats.find(each => each.name === name));
        expect("as she does from watching her yarn into a crouch, and from landing on it to pin it",
            [Games.frame(pounced, crouch.begins).drawing, Games.frame(pounced, crouch.ends - 1).drawing,
                Games.frame(pounced, land.begins).drawing, Games.frame(pounced, land.ends - 1).drawing],
            ["halfTurned", "pouncing", "pouncing", "halfTurned"]);
        expect("crouched either side of it",
            [Games.frame(played, 0).pose, Games.frame(played, played.ends - 1).pose],
            ["pouncing", "pouncing"]);
        // A cat as tall as its gap, as she is on his laptop, has no room
        // above her square: her hop still leaves the ground, her square over
        // the screen's top as far as her leap's drawings are clear in theirs,
        // so the screen cuts none of her.
        expect("with no room above its square, it still hops five cells",
            Math.min(...frames(Games.play("hop", Seated.sat({ seat: { x: 100, y: 0 } })))
                .map(frame => frame.y)), -5);
        const aloft = ["leaping", "tucked", "falling"];
        expect("and its leap's drawings are clear that far over its ears, and more",
            [Ways.ROOM_OVER, aloft.every(name => MarginCat.over(name, Drawings.poses[name], true)
                > Ways.ROOM_OVER * MarginCat.FINE)], [5, true]);
        // Where the screen draws each frame of a way, a row of her drawing half
        // a cell deep: no lower than the screen's bottom, and over its top only in
        // a leap that clears it, by the rows that drawing leaves clear.
        const drawnAt = way => frames(way).map(frame => MarginCat.drawnDown(frame.y, 592,
            MarginCat.over(frame.pose, Drawings.poses[frame.pose] ?? [], frame.clears), 0.5));
        expect("so the screen draws that hop whole, five cells over its top",
            Math.min(...drawnAt(Games.play("hop", Seated.sat({ seat: { x: 100, y: 0 } })))), -5);
        // Sitting on a top over the screen's she's drawn at the screen's top,
        // whatever she does there, a leap from it too, so she never moves as
        // her drawing changes (a review, 2026-12-15: its leap snapped up and down).
        const overTop = Ways.begun(Object.assign(Seated.sat(), { facing: 0 }), { x: 100, y: -5 });
        Ways.holds(overTop, "crouches", 100);
        Ways.leap(overTop, { x: 100, y: -5 }, 3);
        Ways.holds(overTop, "lands", 100);
        expect("in no other drawing is its square put over the screen's top",
            [Object.keys(Drawings.poses).filter(name => !aloft.includes(name)
                && MarginCat.over(name, Drawings.poses[name], true) !== 0),
                aloft.map(name => MarginCat.over(name, Drawings.poses[name], false))],
            [[], [0, 0, 0]]);
        expect("and a leap from a top over the screen's is drawn at the screen's top throughout",
            Array.from(new Set(drawnAt(Games.played("hop", overTop, 0)))), [0]);
    }
}
