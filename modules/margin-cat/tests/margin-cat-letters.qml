// The letters beside the margin's cat and the puppy that brings them (Joel,
// 2026-12-15: "i want more attention on the dog. i hate how he just appears
// when the kitty picks a spot, and he just starees at me. i also think he
// should have like a mailbag and follow after the kitty when I move
// windows"), as MarginCatLetters.js lays them, MarginCatMail.js,
// MarginCatPosts.js and MarginCatRounds.js script the puppy's round and
// MarginCatTrots.js its ways,
// in Qt's own engine, with the theme's own drawings: the one pile and
// where the bag and the puppy have their places, his coming, the bar his
// every drawing keeps, what he does while somebody waits, how he follows
// her and what he does as letters are dealt with, and what her plays keep
// off.
import QtQuick
import "Cases.js" as Cases
import "MarginCatDrawings.js" as Drawings
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPlays.js" as Plays
import "MarginCatPosts.js" as Posts
import "MarginCatTrots.js" as Trots

QtObject {
    // Cases.js runs them and keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            lies(expect);
            sides(expect);
            comes(expect);
            bar(expect);
            waits(expect);
            follows(expect);
            along(expect);
            answers(expect);
            seats(expect);
            plays(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // A cat 32 across, a pixel of its drawing a pixel of the screen, its
    // middle at 600 on a window across the whole of a screen 1,000 wide,
    // with `more` over that.
    function sat(more) {
        return Object.assign({
            seat: { x: 584, y: 0 }, wide: 32, pixel: 1,
            column: { left: 0, top: 34, width: 1000 }, across: 1000, corner: null,
            count: 0, side: 0
        }, more ?? {});
    }

    // The theme's pace, and her top ending 140 of her pixels out on the
    // pile's side and 300 on her other.
    readonly property var pace: ({ slowdown: 1, ends: 140, back: 300 })

    // What's wanted of a ledge on her right: so many letters, somebody
    // waited on or not, with `more` over that.
    function want(count, waited, more) {
        return Object.assign({ laid: true, count, waited, side: 1, gone: false, leaves: null,
            enters: 0 }, more ?? {});
    }

    function plan(from, count, waited) {
        return Posts.shows(from, want(count, waited), pace);
    }

    // Every drawing of a showing in turn, each frame of a way among them:
    // its gesture, how long it holds and how the ledge stands in it.
    function drawn(showing) {
        const all = [];
        for (const step of showing.steps) {
            for (const on of step.way ?? [null]) {
                const stands = on === null ? Mail.copied(step.stands) : Posts.strode(step, on);
                all.push({ beat: step.beat, ms: on?.ms ?? step.ms, stands });
            }
        }
        return all;
    }

    // A showing's gestures in turn, each named once as it begins.
    function beats(showing) {
        return showing.steps.map(step => step.beat)
            .filter((beat, at, all) => at === 0 || beat !== all[at - 1]);
    }

    // How long a showing takes to the puppy sat, short of the wag it
    // settles with, in ms.
    function seated(showing) {
        const last = showing.steps.map(step => step.rest).lastIndexOf(true);
        return showing.steps.slice(0, last).reduce((ms, step) => ms + step.ms, 0);
    }

    // The puppy's pose in each of some drawings, with a mark where it
    // faces away from her.
    function posed(drawings) {
        return drawings.map(on => on.stands.puppy.pose + (on.stands.puppy.faces > 0 ? ">" : ""));
    }

    // The columns of a drawing's row that are inked, and the first and the
    // last column a pose is inked in, in its square.
    function inked(row) {
        return Array.from(row).map((pixel, x) => (pixel === "." ? -1 : x)).filter(x => x >= 0);
    }

    function across(pose) {
        const cols = Drawings.poses[pose].map(inked).filter(found => found.length > 0);
        return [Math.min(...cols.map(found => found[0])),
            Math.max(...cols.map(found => found[found.length - 1]))];
    }

    // One pile beside her (Joel, 2026-12-14: "i think i would like to see
    // the letters overlapping when there is more than one"), the bag past
    // it and the puppy past the bag, each where it stays.
    function lies(expect) {
        const row = count => Letters.laid(sat({ count }));
        expect("a letter for each thing that's for him, up to four",
            [0, 1, 2, 3, 4, 5, 9].map(count => row(count).fit), [0, 1, 2, 3, 4, 4, 4]);
        const pile = Letters.places(4);
        expect("one pile: the top letter 14 pixels past her middle, a sliver of five of each under",
            [pile, Letters.places(9), Letters.places(0)], [[14, 19, 24, 29], [14, 19, 24, 29], []]);
        const letter = Drawings.things.letter;
        const ink = letter.map(inked).filter(found => found.length > 0);
        const left = Math.min(...ink.map(found => found[0]));
        const right = Math.max(...ink.map(found => found[found.length - 1]));
        expect("the letter's ink is where the pile counts on it: 18 across, 11 on the ground line",
            [left, right, ink.length, inked(letter[letter.length - 1]).length > 0],
            [Letters.INK.left, Letters.INK.right, Letters.INK.tall, true]);
        const bagEnds = Letters.BAG + Letters.BAG_INK.right;
        expect("the bag's mouth two clear pixels past a full pile, the puppy sat two clear of it",
            [Letters.LIP - (pile[3] + Letters.INK.right) - 1,
                Letters.BAG + Letters.BAG_INK.left - Letters.LIP,
                Letters.SEAT + across(Mail.DRAWN.sits)[0] - bagEnds - 1], [2, 0, 2]);
        const sat4 = [1, 2, 3, 4].map(count => plan(Mail.bare(), count, false).done);
        expect("so the pile grows toward the bag and nothing else shifts as the count changes",
            [sat4.map(done => [done.bag, done.puppy.x]), Letters.LIP],
            [[[46, 66], [46, 66], [46, 66], [46, 66]], 56]);
        const sits = [Mail.DRAWN.sits, Mail.DRAWN.wags, Mail.DRAWN.perks].map(across);
        expect("and the room a ledge needs is out to the last ink of the puppy as it sits",
            [Math.max(...sits.map(inks => inks[1])), Letters.REACH - Letters.SEAT - 1], [27, 27]);
        const onLeft = Letters.laid(sat({ count: 4, side: -1 }));
        expect("each drawing is put by how far out it begins, on her left as far the other way",
            [Letters.put(row(4), 14), Letters.put(onLeft, 14)], [614, 554]);
        // Each begins a whole number of her pixels from her seat. Her
        // pixels are whole ones of the screen at 1.5 and at 2 and she sits
        // on one (margin-cat.qml), so each begins on one too.
        const whole = ratio => {
            const scaled = Letters.laid(sat({ seat: { x: 584 / ratio, y: 4 / ratio },
                wide: 32 / ratio, pixel: 1 / ratio, count: 4 }));
            return pile.map(out => Letters.put(scaled, out) * ratio)
                .every(x => Math.abs(x - Math.round(x)) < 1e-9);
        };
        expect("each a whole number of her pixels from her seat, at 1.5 and at 2",
            [whole(1.5), whole(2)], [true, true]);
        expect("drawn no further than her top goes either way: the puppy comes from behind an end",
            [row(2).ends, row(2).back, row(2).top, onLeft.ends, onLeft.back, row(2).y],
            [400, 600, { from: 0, to: 1000 }, 600, 400, 0]);
        expect("with no seat, in fullscreen, the overview or a shared screen, nothing lies",
            Letters.laid(sat({ seat: null, count: 3 })), null);
    }

    // On the side of her that has the room, the nearer end's where both
    // have, short of the corner's things.
    function sides(expect) {
        const side = more => Letters.laid(sat(Object.assign({ count: 4 }, more))).side;
        expect("where both sides have room, on the side whose end is nearer, so his way is short",
            [side({}), side({ seat: { x: 384, y: 0 } }), side({ seat: { x: 484, y: 0 } })],
            [1, -1, 1]);
        expect("where one side alone has room for the pile, the bag and the puppy, on that side",
            [side({ column: { left: 0, top: 34, width: 640 } }),
                side({ column: { left: 0, top: 34, width: 694 } }),
                side({ column: { left: 520, top: 34, width: 480 } })], [-1, 1, 1]);
        const tight = Letters.laid(sat({ count: 4, column: { left: 555, top: 34, width: 80 } }));
        expect("with room on neither side for all, as many as lie whole on the side with more",
            [tight.side, tight.fit, tight.ends], [-1, 2, 45]);
        // The bag and the puppy are past that top's end, unseen: no way in
        // or out is drawn, and nobody's letter is held out where he can't
        // see it, so it stays on the pile.
        const short = { slowdown: 1, ends: tight.ends, back: 35 };
        const cramped = Posts.shows(Mail.bare(), want(2, false), short);
        expect("on a top too short for the puppy the letters lie, and none is held out unseen",
            [beats(cramped)[0], beats(Posts.shows(cramped.done, want(0, false), short)),
                Letters.wants(false, { here: true, waited: true, stands: true },
                    { held: tight, free: tight }).waited], ["unloads", ["loads"], false]);
        // Things 50 pixels across stand 8 inside the right window's edge,
        // itself a gap of 32 from the screen's: their ink from 910.
        const corner = Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 50, pixel: 1 });
        expect("the corner the made things stand in: across from 4 short of their ink, a gap deep",
            [corner, Letters.corner({ across: 1000, gap: 32, inside: 8, wide: 0, pixel: 1 })],
            [{ from: 906, below: 32 }, null]);
        const near = sat({ seat: { x: 838, y: 0 }, count: 4, corner });
        const under = Letters.laid(sat({ count: 4, corner }));
        expect("short of the corner's things, or her top cut short by them, it's on her other side",
            [Letters.laid(near).side, under.side, under.top], [-1, -1, { from: 0, to: 906 }]);
        // Their clear line is no end of her top: he'd come out of the open
        // gap beside them. So he goes by her top's other end, however far.
        const kept = Letters.laid(sat({ count: 4, corner, side: 1 }));
        const cornered = closed => drawn(Posts.shows(Mail.bare(), want(1, false, { enters: -1 }),
            { slowdown: 1, ends: 140, back: 3000, closed }))[0].stands.puppy;
        expect("he never comes from behind the corner's line, which is no end of her top",
            [under.closed, kept.closed, Letters.laid(sat({ count: 4 })).closed,
                cornered(kept.closed).x < -3000, cornered(under.closed).x > 138],
            [{ ends: false, back: true }, { ends: true, back: false },
                { ends: false, back: false }, true, true]);
        expect("on a window under the gap the corner takes no room from it",
            Letters.laid(Object.assign({}, near, { seat: { x: 838, y: 300 } })).side, 1);
        expect("she keeps off the corner and her ledge, the bag and the puppy's seat too",
            [Letters.kept(near.seat, 1000, corner, Letters.laid(near).spans),
                Letters.kept({ x: 388, y: 300 }, 1000, corner, null),
                Letters.laid(sat({ count: 0 })).spans],
            [[{ from: 906, to: 1000 }, { from: 760, to: 835 }], [], null]);
        const rows = { held: Letters.laid(sat({ count: 4, side: -1 })),
            free: Letters.laid(sat({ count: 4 })) };
        expect("with something on it the ledge keeps its side, as many as lie whole there",
            [rows.held.side, rows.held.fit, rows.free.side, rows.free.fit], [-1, 4, 1, 4]);
        const here = { here: true, waited: true, stands: true, left: null, came: -1 };
        const away = more => Object.assign({ here: false, waited: true, stands: true, left: null,
            came: -1 }, more);
        expect("what's wanted: laid afresh on either side, kept on its side with something up",
            [Letters.wants(false, here, rows), Letters.wants(true, here, rows),
                Letters.wants(true, away({}), rows), Letters.wants(true, away({ left: 1 }), rows),
                Letters.wants(true, away({ stands: false }), rows)],
            [{ laid: true, count: 4, waited: true, side: 1, gone: false, leaves: null, enters: -1 },
                { laid: true, count: 4, waited: true, side: -1, gone: false, leaves: null,
                    enters: -1 },
                { laid: false, count: 0, waited: false, side: -1, gone: false, leaves: null,
                    enters: -1 },
                { laid: false, count: 0, waited: false, side: -1, gone: false, leaves: 1,
                    enters: -1 },
                { laid: false, count: 0, waited: false, side: -1, gone: true, leaves: null,
                    enters: -1 }]);
        expect("and what lies on either is on what she keeps off",
            [Letters.covers([{ from: 415, to: 473 }], 440, 24),
                Letters.covers([{ from: 415, to: 473 }], 391, 24),
                Letters.covers([], 440, 24)], [true, false, false]);
    }

    // He brings them (Joel, 2026-12-14: "I want to make sure that things
    // don't ever just pop into view, I want them to be brought in").
    function comes(expect) {
        const one = plan(Mail.bare(), 1, false);
        const all = drawn(one);
        const during = name => all.filter(on => on.beat === name);
        expect("in with his bag, the bag set down, the letter out, carried, set, nudged; he sits",
            beats(one), ["comes", "unloads", "takes", "carries", "lowers", "sets", "backs",
                "crouches", "nudges", "sits", "wags"]);
        const first = all[0].stands;
        expect("nothing appears: he comes along her top from behind its end, facing her",
            [pace.ends - first.puppy.x <= 2, first.puppy.faces,
                Mail.DRAWN.posts.includes(first.puppy.pose), during("comes").every(on => on.stands
                    .lie.length === 0 && on.stands.bag === null && on.stands.held === null)],
            [true, -1, true, true]);
        expect("his trot stops over two shorter steps, and the bag is set down where it stays",
            [during("comes").slice(-3).map(on => on.stands.puppy.x),
                during("unloads").map(on => on.stands.bag), one.done.bag],
            [[56, 55, 54], [null, null, 46], 46]);
        const taken = during("takes").map(on => on.stands.held);
        expect("the letter comes out of the bag in his jaws, seen nowhere before",
            [taken.map(held => held !== null), taken[3], posed(during("takes"))],
            [[false, false, false, true, true], { x: 41, y: -3, over: false },
                Mail.DRAWN.bagNoses.concat(["puppyCarryingA", "puppyCarryingB"])]);
        const set = during("sets")[0].stands;
        expect("an empty ledge's letter is carried to her side and seated with three short nudges",
            [during("lowers").map(on => [on.stands.held.x, on.stands.held.y]), set.lie,
                during("nudges").map(on => on.stands.lie[0])],
            [[[20, -2], [20, 0]], [20], [20, 18, 18, 16, 16, 14]]);
        expect("he backs eight pixels off it, and crouches through each drawing between",
            [during("backs").slice(-1)[0].stands.puppy.x - set.puppy.x, posed(during("crouches"))],
            [8, ["puppyStanding", "puppyCrouchingA", "puppyCrouchingB", "puppyCrouchingC"]]);
        const sits = posed(during("sits"));
        expect("to his seat he turns about through his sit, trots forwards and sits square on",
            [sits.slice(0, 7), sits.slice(7, -3).every(pose => pose.endsWith(">")
                && Mail.DRAWN.trots.includes(pose.slice(0, -1))), sits.slice(-3)],
            [["puppyCrouchingC", "puppyCrouchingB", "puppyCrouchingA", "puppyStanding",
                "puppySettling", "puppyWaiting", "puppySettling>"], true,
                ["puppyStanding>", "puppySettling>", "puppyWaiting"]]);
        expect("and there he sits, his bag beside him, for as long as a letter lies",
            one.done, { side: 1, lie: [14], shut: null,
                puppy: { pose: "puppyWaiting", x: 66, faces: -1, set: "sat" },
                held: null, bag: 46, offers: false, seen: 0 });
        const several = [2, 3, 4].map(count => plan(Mail.bare(), count, false));
        expect("of several he lays all but the last out of the bag in one go",
            [beats(several[0]), several.map(showing =>
                drawn(showing).filter(on => on.beat === "sets").length),
                several.map(showing => showing.done.lie)],
            [["comes", "unloads", "unpacks", "takes", "carries", "lowers", "sets", "backs",
                "crouches", "nudges", "sits", "wags"], [1, 1, 1],
                [[14, 19], [14, 19, 24], [14, 19, 24, 29]]]);
        const under = several.map(showing => drawn(showing).filter(on => on.beat === "nudges")
            .map(on => on.stands.lie[on.stands.lie.length - 1]).filter((out, at) => at % 2 === 1));
        expect("the last is set down clear of the bag's mouth and nudged under the pile's edge",
            [under, several.map(showing => drawn(showing).find(on => on.beat === "sets").stands.lie
                .slice(-1)[0] + Letters.INK.right < Letters.LIP)],
            [[[29, 27, 25, 23, 21, 19], [28, 26, 24], [29]], [true, true, true]]);
        expect("once he's in, no laying takes over seven seconds to the puppy sat",
            [one].concat(several).map(showing => seated(showing) - showing.steps[0].ms < 7000),
            [true, true, true, true]);
        expect("every drawing he's shown in is one the theme has",
            [].concat(...Object.values(Mail.DRAWN)).filter(pose => pose !== ""
                && Drawings.poses[pose] === undefined), []);
    }

    // The bar every drawing keeps (Joel, 2026-12-14: "we also need to make
    // sure animation speeds feel right, transitions between frames are
    // smooth. we need to this to feel insanely polished and joyous"), over
    // a round that has every gesture in it.
    function bar(expect) {
        const away = want(0, false, { laid: false, leaves: -1 });
        const round = [want(2, false), want(3, false), want(3, true), away, want(3, true),
            want(2, false), want(1, false), want(4, false), want(4, true), want(2, true),
            want(3, true), away, want(4, false, { enters: -1 }), want(1, true), want(1, false),
            want(0, false)];
        const square = [Mail.DRAWN.fronts, Mail.DRAWN.offers, Mail.DRAWN.bearsAbout];
        const moves = [Mail.DRAWN.noses[1], Mail.DRAWN.bagNoses[2]];
        const broken = [];
        let furthest = 0;
        let backed = 0;
        let from = Mail.bare();
        for (const wanted of round) {
            const showing = Posts.shows(from, wanted, pace);
            let was = from;
            for (const on of drawn(showing)) {
                const now = on.stands;
                const told = `${on.beat}, ${now.puppy?.pose}`;
                if (Math.abs(on.ms / Trots.TICK - Math.round(on.ms / Trots.TICK)) > 1e-6)
                    broken.push(`${told}: held a part of a frame`);
                const stepped = was.puppy && now.puppy ? now.puppy.x - was.puppy.x : 0;
                // Far off on his way he goes at her chase's pace (follows()).
                const far = was.puppy
                    && Math.abs(was.puppy.x - Mail.NOSES) >= Trots.FAR - Mail.TURNS;
                if (Math.abs(stepped) > (far ? 4 : 2))
                    broken.push(`${told}: the puppy moves ${stepped}`);
                const backs = was.puppy?.faces === now.puppy?.faces
                    && stepped * now.puppy.faces < 0;
                backed = backs ? backed + Math.abs(stepped) : stepped === 0 ? backed : 0;
                furthest = Math.max(furthest, backed);
                const turned = square.includes(was.puppy?.pose) || square.includes(now.puppy?.pose);
                // In his jaws it goes as far as he does, far off too.
                if (was.held && now.held && !turned
                    && (Math.abs(now.held.x - was.held.x) > (far ? 4 : 2)
                        || Math.abs(now.held.y - was.held.y) > 2))
                    broken.push(`${told}: the letter in his jaws jumps`);
                if (was.lie.length === now.lie.length) {
                    const slid = now.lie.map((out, at) => Math.abs(out - was.lie[at]));
                    if (slid.some(by => by > 2))
                        broken.push(`${told}: a letter slides ${slid}`);
                    // But out of the bag as he holds one out (waits()).
                    if (slid.some(by => by > 0) && !moves.includes(now.puppy?.pose) && !now.offers)
                        broken.push(`${told}: a letter moves with no nose on it or on the flap`);
                }
                // From the pile to his jaws or back, it's where it was.
                const laid = now.lie.length - was.lie.length;
                const jaws = laid === 1 && !now.held ? was.held
                    : laid === -1 && !was.held ? now.held : null;
                const lain = (laid === 1 ? now : was).lie.slice(-1)[0];
                if (jaws && !jaws.over && (Math.abs(lain - jaws.x) > 2 || Math.abs(jaws.y) > 2))
                    broken.push(`${told}: the letter jumps as it changes hands`);
                was = now;
            }
            from = showing.done;
        }
        expect("every drawing holds whole frames, nothing by the pile moves over two pixels a "
            + "drawing, nor on his way within 240 of it over two a frame, "
            + "and a letter moves only in his jaws, by his nose, or as it holds the flap",
            broken, []);
        expect("he never backs more than eight pixels: any further he turns for",
            [furthest, Mail.BACKS], [8, 8]);
        const leaving = drawn(Posts.shows(plan(Mail.bare(), 1, false).done, want(0, false), pace))
            .filter(on => on.beat === "goes");
        expect("turned from her, his trot starts over two shorter steps, as it stops",
            leaving.slice(0, 3).map(on => on.stands.puppy.x), [51, 52, 54]);
        expect("the theme's slowdown stretches every drawing's hold",
            Posts.shows(Mail.bare(), want(2, false), { slowdown: 2, ends: 140 }).ends,
            2 * plan(Mail.bare(), 2, false).ends);
        const whole = plan(Mail.bare(), 2, false);
        const caught = Posts.frame(whole, 500);
        expect("a showing is read a frame at a time, on his way in as beside the pile",
            [caught.beat, caught.done, caught.puppy.faces, caught.puppy.x < 140, caught.lie],
            ["comes", false, -1, true, []]);
        expect("and it ends: read at its end it's done, and stands as it was planned to",
            [Posts.frame(whole, whole.ends - 1).done, Posts.frame(whole, whole.ends)],
            [false, Object.assign(Mail.copied(whole.done), { beat: "", done: true })]);
    }

    // Somebody waits on his answer: he sits up holding that letter out,
    // rather than staring (Joel, 2026-12-15: "he just starees at me").
    function waits(expect) {
        const sat3 = plan(Mail.bare(), 3, false).done;
        const waiting = plan(sat3, 3, true);
        expect("he fetches the pile's outermost letter, takes it up, and sits up holding it out",
            [beats(waiting), waiting.done.lie, waiting.done.held, waiting.done.offers,
                waiting.done.puppy],
            [["fetches", "lifts", "sits", "offers"], [14, 19], { x: 55, y: -2, over: false }, true,
                { pose: Mail.DRAWN.offers, x: 66, faces: -1, set: "offering" }]);
        const carried = posed(drawn(waiting).filter(on => on.beat === "sits"));
        expect("with it in his jaws he turns through the drawing that holds it square on",
            [carried[0], carried.slice(1, -1).every(pose => pose.endsWith(">")
                && Mail.DRAWN.carries.includes(pose.slice(0, -1))), carried[carried.length - 1]],
            [Mail.DRAWN.fronts, true, `${Mail.DRAWN.fronts}>`]);
        const row = Letters.laid(sat({ count: 3, side: 1 }));
        expect("her report says the letters his to see, where they lie, and that he's offered one",
            [Letters.said(Object.assign({ beat: "" }, waiting.done), row, 3),
                Letters.said(Object.assign({ beat: "sits" }, sat3), row, 3)],
            [{ asked: 3, letters: 3, drawn: 3, side: 1, at: [614, 619],
                puppy: { pose: Mail.DRAWN.offers, x: 666, up: 1, offers: true }, beat: "" },
                { asked: 3, letters: 3, drawn: 3, side: 1, at: [614, 619, 624],
                    puppy: { pose: "puppyWaiting", x: 666, up: 1, offers: false }, beat: "sits" }]);
        expect("and nothing where she's nowhere",
            Letters.said(Mail.bare(), null, 2),
            { asked: 2, letters: 0, drawn: 0, side: 0, at: [], puppy: null, beat: "" });
        expect("it stays as it is while nothing changes: he's sat as he should be",
            [plan(waiting.done, 3, true).steps, plan(sat3, 3, false).steps], [[], []]);
        const straight = plan(Mail.bare(), 3, true);
        expect("coming to somebody waiting, he has that letter in his jaws already as he comes in",
            [beats(straight), straight.done.lie, straight.done.offers],
            [["comes", "unloads", "sits", "offers", "slips"], [14, 19], true]);
        const coming = drawn(straight).filter(on => on.beat === "comes");
        const dipped = on => /(AOn|COn)$/.test(on.stands.puppy.pose);
        expect("on his way in his bag is on and the letter at his mouth, a row lower as he dips",
            [coming.every(on => Mail.DRAWN.bears.includes(on.stands.puppy.pose)
                && on.stands.bag === null && on.stands.held.x === on.stands.puppy.x - Mail.JAWS
                && on.stands.held.y === (dipped(on) ? Mail.DIPS : Mail.CARRIED)),
                coming.some(dipped), coming[0].stands.puppy.x, coming[coming.length - 1].stands],
            [true, true, 139, Object.assign(Mail.bare(), { side: 1, held: Mail.jaws(54, Mail.DIPS),
                puppy: { pose: "puppyBearingAOn", x: 54, faces: -1, set: "afoot" } })]);
        const shrugs = drawn(straight).filter(on => on.beat === "unloads");
        expect("he shrugs the bag off before him where it lies, the letter in his jaws throughout",
            [posed(shrugs), shrugs.map(on => on.stands.bag),
                shrugs.every(on => on.stands.puppy.x === 54 && on.stands.held.x === 41
                    && on.stands.held.y === Mail.CARRIED)],
            [[Mail.DRAWN.bears[Trots.STOOD], "puppyUnslingingA", "puppyUnslingingB",
                Mail.DRAWN.carries[Trots.STOOD]], [null, null, null, Letters.BAG], true]);
        // The rest come out by themselves as he holds it, as one more does
        // later: once in, it's held out as soon as a puppy can sit down.
        const offered = showing => showing.steps.slice(0, showing.steps.findIndex(step =>
            step.stands.offers)).reduce((ms, step) => ms + step.ms, 0) - showing.steps[0].ms;
        expect("once he's in, it's held out inside two seconds, however many more are in his bag",
            [offered(straight) < 2000, offered(straight), straight.steps[0].beat],
            [true, offered(plan(Mail.bare(), 1, true)), "comes"]);
        // The corner's line is no end to come by: he comes by her other
        // side and turns to her at the bag's place, square on to him a
        // moment, the letter laid over him as he turns with one alone.
        const round = Posts.shows(Mail.bare(), want(3, true), { slowdown: 1, ends: 140, back: 300,
            closed: { ends: true, back: false } });
        const about = drawn(round).filter(on => on.beat === "turns");
        expect("come by her other side, he turns to her with his bag on and the letter in his jaws",
            [beats(round), round.done.lie, round.done.offers,
                drawn(round).every(on => on.stands.held !== null || on.beat === "slips"
                    || on.stands.offers), posed(about),
                about.map(on => [on.stands.puppy.x, on.stands.puppy.faces, on.stands.held])],
            [["comes", "turns", "unloads", "sits", "offers", "slips"], [14, 19], true, true,
                [`${Mail.DRAWN.bearsAbout}>`, Mail.DRAWN.bearsAbout],
                [[51, 1, Mail.fronts(51)], [53, -1, Mail.fronts(53)]]]);
        // Far off he gallops with both, the letter a row lower with him
        // where he's stretched out.
        const rushing = drawn(Posts.shows(Mail.bare(), want(1, true),
            { slowdown: 1, ends: 700, back: 300 })).filter(on =>
            Mail.DRAWN.rushes.includes(on.stands.puppy.pose));
        expect("far off he gallops with the letter in his jaws too, a row lower stretched out",
            [rushing.length > 8, rushing.every(on => on.stands.held.x === on.stands.puppy.x
                - Mail.JAWS && on.stands.held.y === (on.stands.puppy.pose.endsWith("B")
                ? Mail.DIPS : Mail.CARRIED))], [true, true]);
        const joined = plan(waiting.done, 4, true);
        const slipping = drawn(joined);
        expect("one more as he holds one out: he keeps holding it, and it slides out to the pile",
            [beats(joined), slipping.every(on => on.stands.offers && on.stands.held.x === 55
                && on.stands.puppy.set === "offering"), slipping[0].stands.lie,
                slipping.slice(0, -1).every(on => on.stands.shut === Letters.LIP), joined.done.lie,
                joined.done.shut, joined.steps[joined.steps.length - 1].rest,
                plan(plan(waiting.done, 2, true).done, 3, true).done.lie],
            [["slips"], true, [14, 19, 48], true, [14, 19, 24], null, true, [19, 24]]);
        // At ease he's never still for long, and never busy (ruling 3).
        const idle = (from, roll) => posed(drawn(Posts.idles(from, roll, pace)));
        expect("sat, he wags or pricks his ears now and then; holding a letter out, he wags",
            [idle(sat3, 0.2), idle(sat3, 0.3), idle(waiting.done, 0.8),
                Posts.idles(Mail.bare(), 0.2, pace)],
            [["puppyWaitingWag", "puppyWaiting", "puppyWaitingWag", "puppyWaiting"],
                ["puppyWaitingPerked", "puppyWaiting"],
                [Mail.DRAWN.offersWag, Mail.DRAWN.offers, Mail.DRAWN.offersWag, Mail.DRAWN.offers],
                null]);
        // More of his own to do (Joel, 2026-12-15: "i want more attention on
        // the dog", "he just starees at me"), each begun and ended in his sit.
        const scratch = idle(sat3, 0.8);
        expect("or he looks up at her, or scratches behind his ear, his paw's three strokes",
            [idle(sat3, 0.5), scratch.slice(0, 3), scratch.length, scratch[scratch.length - 1],
                [0.5, 0.8].every(roll => drawn(Posts.idles(sat3, roll, pace)).every(on =>
                    on.stands.puppy.x === Letters.SEAT && on.stands.puppy.set === "sat"))],
            [["puppyLookingUp", "puppyWaiting"],
                ["puppyScratchingA", "puppyScratchingB", "puppyScratchingA"], 8, "puppyWaiting",
                true]);
        const down = Posts.idles(sat3, 0.9, pace);
        const lain = drawn(down).map(on => [on.stands.puppy.pose, on.stands.puppy.x]);
        const up = Posts.idles(down.done, 0.9, pace);
        expect("or he lies down by his crouch, chin on his paws, and is up and sat at his next",
            [lain, down.done.puppy.set, posed(drawn(up)).slice(0, 4), up.done.puppy,
                beats(plan(down.done, 4, false))[0]],
            [[["puppySettling", 67], ["puppyStanding", 68], ["puppyCrouchingA", 68],
                ["puppyCrouchingB", 69], ["puppyCrouchingC", 70], ["puppyLying", 72]], "lying",
                ["puppyCrouchingC", "puppyCrouchingB", "puppyCrouchingA", "puppyStanding"],
                sat3.puppy, "fetches"]);
        // Her top may end where his sit does: what's drawn further out
        // than that is played only where the top goes on under it.
        const short = roll => posed(drawn(Posts.idles(sat3, roll,
            Object.assign({}, pace, { ends: Letters.REACH }))))[0];
        const inks = [Mail.DRAWN.looks].concat(Mail.DRAWN.scratches, [Mail.DRAWN.lies])
            .map(pose => across(pose)[1]);
        expect("where her top ends at his sit he looks up at her instead: no paw or rump past it",
            [short(0.8), short(0.9), inks, [Mail.OUT.scratches, Mail.OUT.lies],
                Letters.REACH - Letters.SEAT - 1, Mail.LIES + across(Mail.DRAWN.lies)[0]
                    - (Letters.BAG + Letters.BAG_INK.right) - 1],
            ["puppyLookingUp", "puppyLookingUp", [27, 28, 28, 31], [28, 31], 27, 2]);
        expect("his rests between are four to eight seconds, at the theme's pace",
            [Posts.rests(0, 1), Posts.rests(0.5, 1), Posts.rests(0.5, 2)], [4000, 6000, 12000]);
    }

    // The letter somebody waits on never leaves his jaws as he follows her
    // (Joel, 2026-12-14: "i need to have some indication that something
    // needs me"): out of sight only for as long as he is.
    function keeps(expect, away) {
        const waited = plan(Mail.bare(), 3, true).done;
        const leaves = Posts.shows(waited, away({}), pace);
        const all = drawn(leaves);
        const bearing = { pose: Mail.DRAWN.bears[Trots.STOOD], x: 54, faces: -1, set: "laden" };
        const slid = all.filter(on => on.beat === "packs");
        expect("she leaves as he holds one out: the pile goes into the bag as he sits holding it",
            [beats(leaves), slid.every(on => on.stands.offers && on.stands.held.x === 55
                && on.stands.puppy.set === "offering"), slid[0].stands.lie,
                slid[slid.length - 1].stands.lie, slid[slid.length - 1].stands.shut],
            [["packs", "loads"], true, [14, 21], [], null]);
        const loading = all.filter(on => on.beat === "loads");
        expect("he shrugs his bag on with that letter in his jaws, and stands with both",
            [posed(loading).slice(-3), loading.every(on => on.stands.held !== null),
                loading.slice(-3).map(on => on.stands.bag), leaves.done,
                leaves.steps[leaves.steps.length - 1].rest],
            [["puppyUnslingingB", "puppyUnslingingA", bearing.pose], true, [null, null, null],
                Object.assign(Mail.bare(), { side: 1, puppy: bearing, seen: 2,
                    held: Mail.jaws(54, Mail.CARRIED) }), true]);
        const going = by => {
            const goes = Posts.shows(leaves.done, away({ leaves: by }), pace);
            return [beats(goes), drawn(goes).every(on => on.stands.held !== null), goes.done];
        };
        const packed = Object.assign(Mail.bare(), { seen: 3 });
        expect("he goes after her with it in his jaws, by either end, and he's seen it once gone",
            [going(1), going(-1)],
            [[["turns", "goes"], true, packed], [["goes"], true, packed]]);
        const back = plan(leaves.done, 3, true);
        expect("she sits down again where she was: the bag comes off and he holds it out again",
            [beats(back), drawn(back).every(on => on.stands.held !== null), back.done.lie,
                back.done.offers, plan(leaves.done, 3, false).done.lie,
                plan(leaves.done, 3, false).done.held],
            [["unloads", "sits", "offers", "slips"], true, [14, 19], true, [14, 19, 24], null]);
        // Her seat moved along his top (Letters.onward): counted from
        // there, the letter is where his mouth is, and goes with him.
        const moved = Mail.relaid(leaves.done, 1, { x: 214, faces: 1 });
        const along = Posts.shows(moved, want(3, true), pace);
        expect("along her top he walks to her with it in his jaws, turned about with both",
            [moved.held, moved.puppy, beats(along),
                drawn(along).every(on => on.stands.held !== null), along.done.offers],
            [Mail.jaws(214, Mail.CARRIED, 1), Object.assign({}, bearing, { x: 214, faces: 1 }),
                ["turns", "follows", "unloads", "sits", "offers", "slips"], true, true]);
        const answered = Posts.shows(leaves.done, want(0, false), pace);
        expect("answered as he stands with it, it's gone from his jaws and he goes with his bag",
            [beats(answered), drawn(answered)[0].stands.held, drawn(answered)[0].stands.puppy.pose,
                answered.done], [["loads", "turns", "goes"], null,
                Mail.DRAWN.posts[Trots.STOOD], Mail.bare()]);
        expect("the ground gone from under him as he stands with it, he keeps count of it too",
            Posts.shows(leaves.done, away({ gone: true }), pace).done, packed);
    }

    // She leaves her seat and he follows with the mail (Joel, 2026-12-15:
    // "follow after the kitty when I move windows").
    function follows(expect) {
        const held = plan(Mail.bare(), 3, false).done;
        const away = more => want(0, false, Object.assign({ laid: false }, more));
        const leaves = Posts.shows(held, away({}), pace);
        const all = drawn(leaves);
        const packing = all.filter(on => on.beat === "packs" && on.stands.shut !== null);
        const laden = { pose: Mail.DRAWN.posts[Trots.STOOD], x: 54, faces: -1, set: "laden" };
        expect("she leaves her seat: the pile goes into his bag, and he takes it up and stands",
            [beats(leaves), leaves.steps[leaves.steps.length - 1].rest, leaves.done],
            [["packs", "loads"], true,
                Object.assign(Mail.bare(), { side: 1, puppy: laden, seen: 3 })]);
        keeps(expect, away);
        expect("he's seen to pack: his nose holds the flap up from the first slide to the last",
            [posed(packing.slice(0, 1)), Array.from(new Set(posed(packing.slice(1)))),
                packing.every(on => on.stands.shut === Letters.LIP),
                all[all.indexOf(packing[packing.length - 1]) + 1].stands.shut],
            [[Mail.DRAWN.bagNoses[1]], [Mail.DRAWN.bagNoses[2]], true, null]);
        const slid = packing.slice(1).map(on => on.stands.lie);
        expect("the outermost goes in first, and the one after it only once that meets the lip",
            [slid.slice(0, 5), slid[slid.length - 1]],
            [[[14, 19, 26], [14, 19, 28], [14, 19, 30], [14, 19, 32], [14, 21, 34]], []]);
        const met = slid.findIndex(lie => lie[0] > 14);
        expect("each is gone once it's wholly under the lip",
            [slid[met - 1][1] >= Letters.LIP - Letters.INK.right - 1,
                slid.every(lie => lie.every(out => out + Letters.INK.left < Letters.LIP))],
            [true, true]);
        // He stands with his bag on until she's off his top, and goes by
        // the end on the side she left by: her right is the pile's side.
        const going = by => {
            const goes = Posts.shows(leaves.done, away({ leaves: by }), pace);
            const last = drawn(goes).slice(-1)[0].stands.puppy;
            return [beats(goes), last.faces, last.x, goes.done];
        };
        const packed = Object.assign(Mail.bare(), { seen: 3 });
        expect("she left by the pile's side: he turns from her and trots out past that end",
            going(1), [["turns", "goes"], 1, 140, packed]);
        expect("she left by her other side: he trots after her, out past the end on that side",
            going(-1), [["goes"], -1, -332, packed]);
        expect("not knowing which, or with that end over five seconds off, by the pile's end",
            [going(0)[0], beats(Posts.shows(leaves.done, away({ leaves: -1 }),
                { slowdown: 1, ends: 140, back: 2000 }))], [["turns", "goes"], ["turns", "goes"]]);
        const arriving = by => {
            const comes = Posts.shows(packed, want(3, false, { enters: by }), pace);
            const first = drawn(comes)[0].stands.puppy;
            return [beats(comes), first.faces, first.x, comes.done.lie,
                comes.done.seen, comes.done.puppy.faces];
        };
        // His first drawing is a step in from behind the end: the pile's,
        // 140 out, or her other side's, his square whole past 300.
        expect("where she sits next he comes by the end she came from and lays out what he's seen",
            [arriving(1), arriving(-1)],
            [[["comes", "unloads", "unpacks", "sits", "wags"], -1, 139, [14, 19, 24], 0, -1],
                [["comes", "turns", "unloads", "unpacks", "sits", "wags"], 1, -330, [14, 19, 24],
                    0, -1]]);
        const out = drawn(Posts.shows(packed, want(3, false), pace))
            .filter(on => on.beat === "unpacks").map(on => on.stands.lie);
        expect("out of the bag as they went in, the one nearest her first",
            [out[2], out[out.length - 1]], [[48], [14, 19, 24]]);
        const more = Posts.shows(packed, want(4, false), pace);
        expect("one more for him since, and only that one is brought with the whole ceremony",
            [beats(more).includes("nudges"), more.done.lie], [true, [14, 19, 24, 29]]);
        expect("with new mail and nothing packed, he comes by the pile's end whatever her way",
            drawn(Posts.shows(Mail.bare(), want(1, false, { enters: -1 }), pace))[0].stands.puppy
                .faces, -1);
        expect("she sits down again where she was: he sets his bag down and lays it all out again",
            [beats(plan(leaves.done, 3, true)), plan(leaves.done, 3, true).done.offers,
                plan(leaves.done, 3, true).done.lie],
            [["unloads", "takes", "sits", "offers", "slips"], true, [14, 19]]);
        const gone = [held, leaves.done].map(from =>
            Posts.shows(from, away({ gone: true }), pace));
        expect("the ground itself gone from under it, all of it is gone at once; he keeps count",
            gone.map(showing => [showing.steps, showing.done]), [[[], packed], [[], packed]]);
        // Her laptop's widest top, 1,280 of her pixels: the ledge lies on
        // the side whose end is nearer, 640 off at the most.
        const ways = [1, -1].map(by => [100, 240, 400, 640].map(ends => Posts.shows(packed,
            want(1, false, { enters: by }), { slowdown: 1, ends, back: 1280 - ends }).steps[0].ms));
        expect("no way in is over five seconds there, by the pile's end or the one she came by",
            [ways.map(by => by.every(ms => ms <= 5000)), ways[1][0] > ways[0][0]],
            [[true, true], true]);
        // His monitor's widest top, 3,840 of her finer pixels: its nearer end
        // 1,920 off at the most.
        const far = Trots.way(1920, 54, { gait: Mail.DRAWN.posts, gallops: Mail.DRAWN.gallops,
            stops: true, slowdown: 1 });
        const sizes = far.map((step, at) => (at === 0 ? 1920 : far[at - 1].x) - step.x);
        const within = off => Math.max(...sizes.filter((size, at) => far[at].x - 54 < off));
        expect("far off he goes at her chase's pace, further off he bolts: no way there over six",
            [Math.max(...sizes), within(480), within(240), Trots.lasts(far) <= 6000,
                far.filter(step => step.x - 54 < 240)
                    .every(step => Mail.DRAWN.posts.includes(step.pose))], [10, 4, 2, true, true]);
        // The run the theme drew for his far way, his bag on (Joel, 2026-12-15:
        // "i want more attention on the dog"), where his trot's drawings
        // skated: each of its four shown three frames, in turn.
        const leaps = far.map(step => Mail.DRAWN.gallops.indexOf(step.pose));
        const leapt = leaps.filter((leap, at) => leap >= 0 && leap !== leaps[at - 1]);
        const off = Trots.way(54, 1920, { gait: Mail.DRAWN.posts, gallops: Mail.DRAWN.gallops,
            stops: false, slowdown: 1 }).map(step => Mail.DRAWN.gallops.indexOf(step.pose));
        expect("past 240 pixels he gallops, his four drawings in turn, to his trot from the last",
            [far.filter(step => step.x - 54 >= 264).every(step =>
                Mail.DRAWN.gallops.includes(step.pose)),
                leapt.every((leap, at) => at === 0 || leap === (leapt[at - 1] + 1) % 4),
                leapt[leapt.length - 1], off.find(leap => leap >= 0),
                far[0].x - far[1].x, Trots.way(1920, 54, { gait: Mail.DRAWN.bears, stops: true,
                    slowdown: 1 }).every(step => Mail.DRAWN.bears.includes(step.pose))],
            [true, true, 3, 0, 10, true]);
        // A drawing's frames, counted as the paces change under it.
        const each = far.reduce((runs, step, at) => {
            const frames = Math.round(step.ms / Trots.TICK);
            return at > 0 && far[at - 1].pose === step.pose
                ? runs.slice(0, -1).concat([runs[runs.length - 1] + frames])
                : runs.concat([frames]);
        }, []).slice(1);
        expect("his trot keeps its beat where two paces meet: three frames a drawing, then four",
            [Math.min(...each), Math.max(...each), each.indexOf(4) === each.lastIndexOf(3) + 1],
            [3, 4, true]);
        // She leaves as he's still about a letter: he stops at his next
        // rest, never mid-gesture.
        const coming = plan(Mail.bare(), 4, false);
        const cut = Posts.cut(coming, 3000);
        expect("a showing is cut short only where he rests, and planned on from there",
            [cut.steps.length < coming.steps.length, cut.steps[cut.steps.length - 1].rest,
                cut.steps.slice(0, -1).every(step => !step.rest || step.ms === 0),
                beats(Posts.shows(cut.done, away({}), pace))[0],
                Posts.cut(coming, coming.ends).steps.length],
            [true, true, true, "packs", coming.steps.length]);
        // She's off his top before his bag is on, the usual way of it.
        expect("cut as he packs or as he lays out again, he keeps count of what he's seen laid",
            [Posts.cut(leaves, 100).done.seen,
                Posts.cut(Posts.shows(packed, want(3, false), pace), 100).done.seen], [3, 0]);
    }

    // Her seat only moves along the top he stands on (Joel, 2026-12-15:
    // "follow after the kitty when I move windows"): he walks to her along
    // it with his bag on, where going out behind an end of it and coming in
    // again kept what's for him off the ledge some ten seconds.
    function along(expect) {
        const top = Letters.laid(sat({ count: 3, side: 1 }));
        const laden = { pose: Mail.DRAWN.posts[Trots.STOOD], x: 54, faces: -1, set: "laden" };
        const moved = (x, more) => sat(Object.assign({ seat: { x, y: 0 }, count: 3 }, more));
        expect("her seat moved along his top, he stands where he stood, counted from her new seat",
            [Letters.put(top, 54), Letters.onward(top, moved(284), laden),
                Letters.onward(top, moved(884), laden)],
            [654, { side: 1, puppy: { x: 354, faces: -1 } },
                { side: -1, puppy: { x: 214, faces: 1 } }]);
        // Her top 700 across, she now sits 60 short of its end and he in
        // that 60: the pile goes to her other side, and he round behind her.
        const short = { left: 0, top: 34, width: 700 };
        const tight = Letters.laid(sat({ count: 3, side: 1, column: short }));
        expect("the pile lies next on the side he's on, or where that has no room, on her other",
            [Letters.onward(top, moved(284), laden).side,
                Letters.onward(top, moved(884), laden).side,
                Letters.onward(tight, moved(624, { column: short }), laden)],
            [1, -1, { side: -1, puppy: { x: -46, faces: 1 } }]);
        const other = { left: 710, top: 34, width: 290 };
        expect("another window's top, another ground line, or a top he stood past the end of: none",
            [Letters.onward(tight, moved(834, { column: other }), laden),
                Letters.onward(top, moved(284, { seat: { x: 284, y: 40 } }), laden),
                Letters.onward(Letters.laid(sat({ count: 3, side: 1,
                    column: { left: 0, top: 34, width: 680 } })), moved(284), laden),
                Letters.onward(top, moved(284), null), Letters.onward(null, moved(284), laden)],
            [null, null, null, null, null]);
        const walking = { home: { x: 284, y: 0 }, place: { x: 500, y: 0 }, sitting: false,
            departing: false, moving: false, held: false, landed: false, riding: false };
        expect("the seat she's bound for is hers as she walks to it, none as she leaves her window",
            [Letters.bound(walking), Letters.bound(Object.assign({}, walking, { departing: true })),
                Letters.bound(Object.assign({}, walking, { riding: true }))],
            [{ x: 284, y: 0 }, null, null]);
        const stood = (x, faces) => Object.assign(Mail.bare(),
            { side: 1, puppy: Object.assign({}, laden, { x, faces }), seen: 3 });
        const walked = (x, faces) => Posts.shows(stood(x, faces), want(3, false), pace);
        // His every drawing before the bag is down, and how far each is
        // from the one before.
        const trotted = (x, faces) => drawn(walked(x, faces))
            .filter(on => on.beat === "follows" || on.beat === "turns");
        const strides = (x, faces) => trotted(x, faces).map(on => on.stands.puppy.x)
            .map((at, drawing, all) => Math.abs(at - (drawing > 0 ? all[drawing - 1] : x)));
        const straight = trotted(354, -1);
        expect("he walks to her along it with his bag on, and lays out again what he's seen laid",
            [beats(walked(354, -1)), straight.every(on => Mail.DRAWN.posts.includes(
                on.stands.puppy.pose) && on.stands.puppy.faces < 0 && on.stands.bag === null
                && on.stands.puppy.x >= 54 && on.stands.puppy.x < 354),
                walked(354, -1).done.lie, walked(354, -1).done.puppy.set],
            [["follows", "unloads", "unpacks", "sits", "wags"], true, [14, 19, 24], "sat"]);
        expect("his trot there starts and stops over shorter steps, and no step is over two pixels",
            [strides(354, -1).slice(0, 3), strides(354, -1).slice(-3, -1),
                Math.max(...strides(354, -1)), Math.max(...strides(-246, -1))],
            [[1, 1, 2], [1, 1], 2, 2]);
        const turned = (x, faces) => posed(trotted(x, faces))
            .filter(pose => pose.startsWith(Mail.DRAWN.abouts)).length / 2;
        expect("her new seat behind him, he turns about with his bag on, and to her where he stops",
            [beats(walked(214, 1)).slice(0, 3), beats(walked(-46, 1)).slice(0, 4),
                beats(walked(-246, -1)).slice(0, 5), [turned(354, -1), turned(214, 1),
                    turned(-46, 1), turned(-246, -1)]],
            [["turns", "follows", "unloads"], ["follows", "turns", "follows", "unloads"],
                ["turns", "follows", "turns", "follows", "unloads"], [0, 1, 1, 2]]);
        // Round behind her from 246 on her other side, he's never further
        // out than he stood, nor past the bag's place.
        const reach = trotted(-246, -1).map(on => on.stands.puppy.x);
        expect("he never goes out behind an end of her top on his way: only from where he stood",
            [Math.min(...reach) >= -246 - Mail.TURNS, Math.max(...reach)], [true, 54]);
        const stopped = Posts.cut(walked(354, -1), 100);
        expect("her seat moves again as he trots: he stops where the bag goes, his bag on yet",
            [stopped.done, beats(Posts.shows(stopped.done, want(3, false), pace))[0]],
            [stood(54, -1), "unloads"]);
        // A stand at each end: 300 pixels, a top's width on his laptop at
        // most 1,280, and across his monitor's 3,840 finer ones.
        const between = span => Trots.way(54 + span, 54, { gait: Mail.DRAWN.posts,
            gallops: Mail.DRAWN.gallops, starts: true, stops: true, slowdown: 1 });
        // A drawing's place in his trot's eight or his gallop's four, and
        // whether one follows another in the same gait.
        const placed = pose => [Mail.DRAWN.posts, Mail.DRAWN.gallops]
            .map(gait => gait.indexOf(pose));
        const next = (was, now) => [8, 4].every((turns, gait) => placed(was)[gait] < 0
            || placed(now)[gait] < 0 || placed(now)[gait] === (placed(was)[gait] + 1) % turns);
        const runs = steps => steps.reduce((all, step, at) => {
            const frames = Math.round(step.ms / Trots.TICK);
            return at > 0 && steps[at - 1].pose === step.pose
                ? all.slice(0, -1).concat([[step.pose, all[all.length - 1][1] + frames]])
                : all.concat([[step.pose, frames]]);
        }, []);
        const spans = Array.from({ length: 1200 }, (_, span) => span + 25);
        const beat = spans.map(span => runs(between(span)));
        expect("between two stands no stride is skipped, none shown under two frames or over five",
            [beat.every(all => all.every(([pose], at) => at === 0 || next(all[at - 1][0], pose))),
                Math.min(...beat.map(all => Math.min(...all.map(run => run[1])))),
                Math.max(...beat.map(all => Math.max(...all.map(run => run[1]))))],
            [true, 2, 5]);
        const leapt = span => runs(between(span)).map(run => Mail.DRAWN.gallops.indexOf(run[0]))
            .filter(leap => leap >= 0);
        expect("a wide top's middle he gallops, off in its first drawing and down from its last",
            [spans.every(span => leapt(span).length === 0 || (leapt(span).length >= 4
                && leapt(span)[0] === 0 && leapt(span)[leapt(span).length - 1] === 3)),
                leapt(480).length, leapt(700).length > 8], [true, 0, true]);
        expect("300 pixels along her top take him under four seconds, 1,200 under eight",
            [Trots.lasts(between(300)) < 4000, Trots.lasts(between(1200)) < 8000,
                between(300)[between(300).length - 1].pose], [true, true,
                Mail.DRAWN.posts[Trots.ARRIVES]]);
    }

    // A letter read or answered is gone at once and the pile closes up
    // (ruling 5); with none left he takes his bag and goes.
    function answers(expect) {
        const held = plan(Mail.bare(), 3, true).done;
        const answered = plan(held, 2, false);
        expect("answered, the letter he held out goes back in his bag, and he sits at ease",
            [beats(answered), answered.done.lie, answered.done.held, answered.done.puppy.set],
            [["tucks", "sits", "wags"], [14, 19], null, "sat"]);
        const read = plan(answered.done, 1, false);
        const closing = drawn(read);
        expect("one read from the pile is gone at once, and one gesture closes it to her side",
            [closing[0].stands.lie, Array.from(new Set(closing.filter(on => on.beat === "nudges")
                .map(on => on.stands.lie[0]))), read.done.lie], [[19], [19, 17, 15, 14], [14]]);
        const kept = plan(plan(Mail.bare(), 4, true).done, 2, true);
        expect("with a letter in his jaws the pile waits to close until they're free",
            [kept.steps, kept.done.lie, kept.done.offers,
                plan(kept.done, 1, false).done.lie], [[], [24], true, [14]]);
        const last = plan(read.done, 0, false);
        expect("his last dealt with, the letter is gone and he takes his bag and trots out",
            [beats(last), drawn(last)[0].stands.lie, last.done],
            [["loads", "turns", "goes"], [], Mail.bare()]);
        const lastHeld = plan(plan(Mail.bare(), 1, true).done, 0, false);
        expect("and the one in his jaws goes back in the bag first",
            [beats(lastHeld), lastHeld.done], [["tucks", "loads", "turns", "goes"], Mail.bare()]);
    }

    // The ledge lies where she sits, and goes as she leaves her seat.
    function seats(expect) {
        const home = { x: 388, y: 0 };
        const doing = more => Object.assign({ home, place: home, sitting: true, departing: false,
            moving: false, held: false, landed: false, riding: false }, more ?? {});
        expect("the ledge is laid beside her once she sits at her seat",
            [Letters.holds(null, doing()), Letters.holds(null, doing({ sitting: false })),
                Letters.holds(null, doing({ place: { x: 300, y: 0 } }))], [home, null, null]);
        expect("with no edge to stand on it's gone with her",
            [Letters.holds(home, doing({ home: null })),
                Letters.holds(home, doing({ place: null }))],
            [null, null]);
        // Her workspace empty, she sits on the floor of a screen 800 high,
        // where something for him is for him still (Joel, 2026-12-14: "i need
        // to have some indication that something needs me").
        const floor = { x: 484, y: 768 };
        const empty = more => Object.assign({ emptied: true, still: true, height: 800, tall: 32 },
            more ?? {});
        expect("on the screen's floor, with no window open, it lies beside her there",
            [Letters.floor(floor, empty()), Letters.floor(floor, empty({ emptied: false })),
                Letters.floor(floor, empty({ still: false })),
                Letters.floor({ x: 484, y: 300 }, empty()), Letters.floor(null, empty())],
            [floor, null, null, null, null]);
        const low = Letters.laid(sat({ seat: floor, column: null, count: 2 }));
        expect("there the whole floor is its top, the puppy coming from the screen's own edge",
            [low.y, low.side, low.ends, low.top], [768, 1, 500, { from: 0, to: 1000 }]);
        expect("walking to another window, moved, held, let go or carried by a scroll, it goes",
            ["departing", "moving", "held", "landed", "riding"].map(what =>
                Letters.holds(home, doing({ [what]: true, sitting: false }))),
            [null, null, null, null, null]);
        expect("he packs and trots off only where the top he's on stays put",
            [Letters.grounded(doing({ departing: true })), Letters.grounded(doing({ held: true })),
                Letters.grounded(doing({ moving: true })),
                Letters.grounded(doing({ riding: true })), Letters.grounded(doing({ home: null })),
                Letters.grounded(doing({ place: null }))],
            [true, true, false, false, false, false]);
        const walked = [388, 392, 392, 380].map(x => ({ place: { x, y: 0 } }));
        const trail = walked.reduce((all, now) =>
            all.concat([Letters.trails(all[all.length - 1], now)]), [{ x: 388, way: 0 }]);
        expect("her way across the screen is read from where she's been, none as niri moves her",
            [trail.map(at => at.way), Letters.trails({ x: 388, way: 1 }, doing({ moving: true })),
                Letters.trails({ x: 388, way: 1 }, doing({ place: null })),
                Letters.trails({ x: null, way: 0 }, walked[1])],
            [[0, 0, 1, 1, -1], { x: 388, way: 0 }, { x: null, way: 0 }, { x: 392, way: 0 }]);
        const top = Letters.laid(sat({ count: 2 }));
        const walks = x => doing({ place: { x, y: 0 }, sitting: false, departing: true });
        expect("he sets off only once she's off his top: past an end, off its line, sat elsewhere",
            [Letters.off(top, walks(700), 32), Letters.off(top, walks(990), 32),
                Letters.off(top, walks(-20), 32),
                Letters.off(top, doing({ place: { x: 700, y: -9 }, sitting: false }), 32),
                Letters.off(top, doing({ home: { x: 700, y: 0 }, place: { x: 700, y: 0 } }), 32),
                Letters.off(top, doing({ place: null }), 32)],
            [false, true, true, true, true, true]);
        const went = (was, now, way) => Letters.went(was, top, now, { wide: 32, way });
        const risen = doing({ place: { x: 700, y: -9 }, sitting: false });
        const sitting = doing({ home: { x: 700, y: 0 }, place: { x: 700, y: 0 } });
        expect("the end she left by is said once she's off his top and her way is known, and kept",
            [went(null, walks(700), 1), went(null, walks(990), 1), went(null, risen, 0),
                went(null, sitting, 0), went(-1, walks(990), 1)], [null, 1, null, 0, -1]);
        const moved = { x: 500, y: 0 };
        expect("her seat moved under her, it goes till she sits there",
            [Letters.holds(home, doing({ home: moved, sitting: false })),
                Letters.holds(null, doing({ home: moved, place: moved }))], [null, moved]);
        const up = { laid: home, drawn: home, up: true };
        expect("she walks to another window: it's drawn where it lay while he packs up",
            Letters.lays(up, doing({ departing: true, sitting: false })),
            { laid: null, drawn: home, here: false });
        expect("drawn where she sat before, the ledge keeps the column it lay on, not her new one",
            [Letters.bears(home, home, "hers", "kept"), Letters.bears(home, moved, "hers", "kept"),
                Letters.bears(home, null, "hers", "kept")], ["hers", "kept", "kept"]);
        expect("he's still packing as she sits, so it waits to be laid beside her",
            Letters.lays({ laid: null, drawn: home, up: true },
                doing({ home: moved, place: moved })), { laid: moved, drawn: home, here: false });
        expect("and it's laid beside her new seat once he has gone from the old",
            Letters.lays({ laid: moved, drawn: home, up: false },
                doing({ home: moved, place: moved })), { laid: moved, drawn: moved, here: true });
        expect("her window dragged with her on it, it goes with her at once",
            Letters.lays(up, doing({ home: moved, place: moved })),
            { laid: moved, drawn: moved, here: true });
    }

    // Play stays whole (Joel, 2026-12-14: "i don't want to disable the
    // animals playing"): the ledge keeps its place whatever she does from
    // her seat, and there is one puppy.
    function plays(expect) {
        const home = { x: 388, y: 0 };
        const playing = { home, place: { x: 340, y: -2 }, sitting: false, departing: false,
            moving: false, held: false, landed: false, riding: false };
        expect("her plays go on beside it: a hop, her yarn, a wander and back leave it lying",
            [Letters.holds(home, playing),
                Letters.holds(home, Object.assign({}, playing, { sitting: true }))], [home, home]);
        expect("so the puppy sat by his bag keeps his place whatever she does",
            Letters.lays({ laid: home, drawn: home, up: true }, playing),
            { laid: home, drawn: home, here: true });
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
