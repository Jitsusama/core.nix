// The puppy following the margin's cat with the mail (Joel, 2026-12-15: "i
// also think he should have like a mailbag and follow after the kitty when
// I move windows"), as MarginCatPosts.js and MarginCatRounds.js script it
// and MarginCatTrots.js its ways, in Qt's own engine, with the theme's own
// drawings: what he does as she leaves her seat, the letter somebody waits
// on kept in his jaws, and his walk along her top where her seat only
// moves along it. margin-cat-letters.qml holds the rest of his round.
import QtQuick
import "Cases.js" as Cases
import "Ledge.js" as Ledge
import "MarginCatDrawings.js" as Drawings
import "MarginCatLetters.js" as Letters
import "MarginCatMail.js" as Mail
import "MarginCatPosts.js" as Posts
import "MarginCatRounds.js" as Rounds
import "MarginCatTrots.js" as Trots

QtObject {
    // Cases.js runs them and keeps each that fails or throws, so qml ends failed on one.
    Component.onCompleted: {
        const failures = Cases.failed(expect => {
            follows(expect);
            along(expect);
            airs(expect);
            after(expect);
        });
        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }

    // The letter somebody waits on never leaves his jaws as he follows her
    // (Joel, 2026-12-14: "i need to have some indication that something
    // needs me"): out of sight only for as long as he is.
    function keeps(expect, away) {
        const waited = Ledge.plan(Mail.bare(), 3, true).done;
        const leaves = Posts.shows(waited, away({}), Ledge.pace);
        const all = Ledge.drawn(leaves);
        const bearing = { pose: Mail.DRAWN.bears[Trots.STOOD], x: 44, faces: -1, set: "laden" };
        const slid = all.filter(on => on.beat === "packs" || on.beat === "sweeps");
        // The pile goes in only once he's up and at the bag with the
        // letter, raked in under the lip by his forepaw inside a third of
        // a second: gathered up by him, never by itself (Joel,
        // 2026-12-16: "natural flow of what it does").
        const whisked = slid.filter(on => on.stands.shut !== null);
        expect("she leaves as he holds one out: at the bag he rakes the pile in with a forepaw",
            [Ledge.beats(leaves), slid.every(on => on.stands.held !== null),
                slid.slice(0, slid.indexOf(whisked[0])).every(on =>
                    on.stands.lie.join() === "14,19"),
                Array.from(new Set(Ledge.posed(whisked))),
                whisked.reduce((ms, on) => ms + on.ms, 0) < 334,
                whisked.every(on => on.stands.puppy.x === Mail.OVER), whisked[0].stands.lie,
                whisked[whisked.length - 1].stands.lie, slid[slid.length - 1].stands.lie,
                slid[slid.length - 1].stands.shut],
            [["packs", "sweeps", "loads"], true, true, Mail.DRAWN.sweeps, true, true, [15, 19],
                [47, 47], [], null]);
        const loading = all.filter(on => on.beat === "loads");
        expect("he shrugs his bag on with that letter in his jaws, and stands with both",
            [Ledge.posed(loading), loading.every(on => on.stands.held !== null),
                loading.map(on => on.stands.bag), leaves.done,
                leaves.steps[leaves.steps.length - 1].rest],
            [Mail.DRAWN.unslings.concat(Rounds.SLINGS.both, [bearing.pose]), true,
                [null, null, null, null, null, null, null], Object.assign(Mail.bare(), { side: 1, puppy: bearing, seen: 2,
                    held: Mail.jaws(44, Mail.CARRIED) }), true]);
        const going = by => {
            const goes = Posts.shows(leaves.done, away({ leaves: by }), Ledge.pace);
            return [Ledge.beats(goes), Ledge.drawn(goes).every(on => on.stands.held !== null),
                goes.done];
        };
        const packed = Object.assign(Mail.bare(), { seen: 3 });
        expect("he goes after her with it in his jaws, by either end, and he's seen it once gone",
            [going(1), going(-1)],
            [[["turns", "goes"], true, packed], [["goes"], true, packed]]);
        const back = Ledge.plan(leaves.done, 3, true);
        expect("she sits down again where she was: the bag comes off and he holds it out again",
            [Ledge.beats(back), Ledge.drawn(back).every(on => on.stands.held !== null),
                back.done.lie, back.done.offers, Ledge.plan(leaves.done, 3, false).done.lie,
                Ledge.plan(leaves.done, 3, false).done.held],
            [["unloads", "sweeps", "sits", "offers"], true, [14, 19], true, [14, 19, 24], null]);
        // Her seat moved along his top (Letters.onward): counted from
        // there, the letter is where his mouth is, and goes with him.
        const moved = Mail.relaid(leaves.done, 1, { x: 214, faces: 1 });
        const along = Posts.shows(moved, Ledge.want(3, true), Ledge.pace);
        expect("along her top he walks to her with it in his jaws, turned about with both",
            [moved.held, moved.puppy, Ledge.beats(along),
                Ledge.drawn(along).every(on => on.stands.held !== null), along.done.offers],
            [Mail.jaws(214, Mail.CARRIED, 1), Object.assign({}, bearing, { x: 214, faces: 1 }),
                ["turns", "follows", "hails", "unloads", "sweeps", "sits", "offers"], true,
                true]);
        const answered = Posts.shows(leaves.done, Ledge.want(0, false), Ledge.pace);
        expect("answered as he stands with it, it's gone from his jaws and he goes with his bag",
            [Ledge.beats(answered), Ledge.drawn(answered)[0].stands.held,
                Ledge.drawn(answered)[0].stands.puppy.pose, answered.done],
            [["loads", "turns", "goes"], null,
                Mail.DRAWN.posts[Trots.STOOD], Mail.bare()]);
        expect("the ground gone from under him as he stands with it, he keeps count of it too",
            Posts.shows(leaves.done, away({ gone: true }), Ledge.pace).done, packed);
    }

    // She leaves her seat and he follows with the mail (Joel, 2026-12-15:
    // "follow after the kitty when I move windows").
    function follows(expect) {
        const held = Ledge.plan(Mail.bare(), 3, false).done;
        const away = more => Ledge.want(0, false, Object.assign({ laid: false }, more));
        const leaves = Posts.shows(held, away({}), Ledge.pace);
        const all = Ledge.drawn(leaves);
        const packing = all.filter(on => on.beat === "packs" && on.stands.shut !== null);
        const bowed = all.filter(on => on.beat === "packs" && on.stands.puppy.set === "bowed");
        const laden = { pose: Mail.DRAWN.posts[Trots.STOOD], x: 44, faces: -1, set: "laden" };
        expect("she leaves her seat: the pile goes into his bag, and he takes it up and stands",
            [Ledge.beats(leaves), leaves.steps[leaves.steps.length - 1].rest, leaves.done],
            [["packs", "loads"], true,
                Object.assign(Mail.bare(), { side: 1, puppy: laden, seen: 3 })]);
        keeps(expect, away);
        expect("he's seen to pack: his head is down at his bag from the first slide to the last",
            [Array.from(new Set(Ledge.posed(bowed))), bowed[0].stands.puppy.x,
                packing.every(on => bowed.includes(on) && on.stands.shut === Letters.LIP),
                all[all.indexOf(packing[packing.length - 1]) + 1].stands.shut],
            [[Mail.DRAWN.lowers[1]], Mail.MOUTH, true, null]);
        const slid = bowed.slice(1).map(on => on.stands.lie);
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
            const goes = Posts.shows(leaves.done, away({ leaves: by }), Ledge.pace);
            const last = Ledge.drawn(goes).slice(-1)[0].stands.puppy;
            return [Ledge.beats(goes), last.faces, last.x, goes.done];
        };
        const packed = Object.assign(Mail.bare(), { seen: 3 });
        expect("she left by the pile's side: he turns from her and trots out past that end",
            going(1), [["turns", "goes"], 1, 140, packed]);
        expect("she left by her other side: he trots after her, out past the end on that side",
            going(-1), [["goes"], -1, -332, packed]);
        expect("not knowing which, or with that end over six seconds off, by the pile's end",
            [going(0)[0], Ledge.beats(Posts.shows(leaves.done, away({ leaves: -1 }),
                { slowdown: 1, ends: 140, back: 2000 }))], [["turns", "goes"], ["turns", "goes"]]);
        const arriving = by => {
            const comes = Posts.shows(packed, Ledge.want(3, false, { enters: by }), Ledge.pace);
            const first = Ledge.drawn(comes)[0].stands.puppy;
            return [Ledge.beats(comes), first.faces, first.x, comes.done.lie,
                comes.done.seen, comes.done.puppy.faces];
        };
        // His first drawing is a step in from behind the end: the pile's,
        // 140 out, or her other side's, his square whole past 300.
        expect("where she sits next he comes by the end she came from and lays out what he's seen",
            [arriving(1), arriving(-1)],
            [[["comes", "hails", "unloads", "unpacks", "crouches", "nudges", "sits", "wags",
                "looks"], -1, 139, [14, 19, 24], 0, -1],
                [["comes", "turns", "hails", "unloads", "unpacks", "crouches", "nudges", "sits",
                    "wags", "looks"], 1, -330, [14, 19, 24], 0, -1]]);
        // In by her other side his trot stopped short of his bag's place,
        // crept its last two pixels, and he pivoted where he stood. It's
        // whole into the turn, which carries him the rest (Mail.TURNED).
        const inward = Posts.shows(packed, Ledge.want(3, false, { enters: -1 }), Ledge.pace);
        const frames = on => Math.round(on.ms / Trots.TICK);
        expect("in by her other side he trots into his turn to her: no creep, no pivot",
            [inward.steps[0].way.slice(-3).map(on => [on.x, frames(on)]),
                inward.steps.slice(1, 5).map(step => [step.stands.puppy.pose,
                    step.stands.puppy.x, step.stands.puppy.faces, frames(step)])],
            [[[34, 4], [36, 4], [38, 4]],
                [[Mail.DRAWN.veers.bag, 40, 1, 4], [Mail.DRAWN.abouts, 42, 1, 5],
                    [Mail.DRAWN.veers.bag, 43, -1, 4], [Mail.DRAWN.halts.bag, 44, -1, 8]]]);
        const tugged = Ledge.drawn(Posts.shows(packed, Ledge.want(3, false), Ledge.pace))
            .filter(on => on.beat === "unpacks");
        const out = tugged.map(on => on.stands.lie).filter(lie => lie.length > 0);
        // His head goes right down to the lip and he draws back, and they
        // come only as he draws (Joel, 2026-12-16: "natural flow of what
        // it does"): they slid out under a head that didn't move.
        const [dips] = Mail.DRAWN.tugs;
        const grips = tugged.map((on, at) => (on.stands.puppy.pose === dips ? at : -1))
            .filter(at => at >= 0);
        expect("he tugs them out of his bag, twice for a fan of them, none moving but as he draws",
            [grips.length, grips[0], Array.from(new Set(Ledge.posed(tugged))),
                grips.slice(1).every(at =>
                    tugged[at].stands.lie.join() === tugged[at - 1].stands.lie.join())],
            [2, 0, Mail.DRAWN.tugs, true]);
        expect("out of the bag one behind another, the one nearest her first",
            [out[0], out[2], out[out.length - 1]], [[47], [43, 48], [21, 26, 31]]);
        const more = Posts.shows(packed, Ledge.want(4, false), Ledge.pace);
        expect("one more for him since comes out behind them and goes home with them",
            [Ledge.beats(more).includes("nudges"), more.done.lie], [true, [14, 19, 24, 29]]);
        expect("with new mail and nothing packed, he comes by the pile's end whatever her way",
            Ledge.drawn(Posts.shows(Mail.bare(), Ledge.want(1, false, { enters: -1 }),
                Ledge.pace))[0].stands.puppy.faces, -1);
        expect("she sits down again where she was: he sets his bag down and lays it all out again",
            [Ledge.beats(Ledge.plan(leaves.done, 3, true)),
                Ledge.plan(leaves.done, 3, true).done.offers,
                Ledge.plan(leaves.done, 3, true).done.lie],
            [["unloads", "takes", "sweeps", "sits", "offers"], true, [14, 19]]);
        const gone = [held, leaves.done].map(from =>
            Posts.shows(from, away({ gone: true }), Ledge.pace));
        expect("the ground itself gone from under it, all of it is gone at once; he keeps count",
            gone.map(showing => [showing.steps, showing.done]), [[[], packed], [[], packed]]);
        // Her laptop's widest top, 1,280 of her pixels: the ledge lies on
        // the side whose end is nearer, 640 off at the most.
        const ways = [1, -1].map(by => [100, 240, 400, 640].map(ends => Posts.shows(packed,
            Ledge.want(1, false, { enters: by }),
            { slowdown: 1, ends, back: 1280 - ends }).steps[0].ms));
        expect("no way in is over six seconds there, by the pile's end or the one she came by",
            [ways.map(by => by.every(ms => ms <= 6000)), ways[1][0] > ways[0][0]],
            [[true, true], true]);
        // His monitor's widest top, 3,840 of her finer pixels: its nearer end
        // 1,920 off at the most, on glass where a pixel of his is two thirds of one.
        const desk = Object.assign(Rounds.gaited(false, { glass: 1.5 }),
            { stops: true, slowdown: 1 });
        const far = Trots.way(1920, 46, desk);
        const sizes = far.map((step, at) => (at === 0 ? 1920 : far[at - 1].x) - step.x);
        const within = off => Math.max(...sizes.filter((size, at) => far[at].x - 46 < off));
        expect("far off he goes at her chase's pace, further off he bolts: no way there over six",
            [Math.max(...sizes), within(480), within(240), Trots.lasts(far) <= 6000,
                far.filter(step => step.x - 46 < 240)
                    .every(step => Mail.DRAWN.posts.includes(step.pose))], [12, 6, 2, true, true]);
        // The run the theme drew for his far way, his bag on (Joel, 2026-12-15:
        // "i want more attention on the dog"), where his trot's drawings
        // skated: each of its four shown three frames, in turn.
        const leaps = far.map(step => Math.max(Mail.DRAWN.gallops.indexOf(step.pose),
            Mail.DRAWN.canters.indexOf(step.pose)));
        const leapt = leaps.filter((leap, at) => leap >= 0 && leap !== leaps[at - 1]);
        const off = Trots.way(46, 1920, Object.assign({}, desk, { stops: false }))
            .map(step => Mail.DRAWN.gallops.indexOf(step.pose));
        // Short of his bolt, 360 pixels a second to the eye, he canters (E6N55C,
        // 2026-12-18: "the canter at 3 to 5, the gallop at 6"): the same four in
        // turn but the stretched one, upright in its place.
        const outs = pose => far.filter(step => step.pose === pose).map(step => step.x - 46);
        const upright = outs(Mail.DRAWN.canters[1]);
        const flat = outs(Mail.DRAWN.gallops[1]);
        expect("past 240 pixels he gallops, his four drawings in turn, to his trot from the "
            + "last; short of his bolt it's his canter, upright where flat out he's stretched",
            [far.filter(step => step.x - 46 >= 264).every(step =>
                Mail.DRAWN.gallops.concat(Mail.DRAWN.canters).includes(step.pose)),
                leapt.every((leap, at) => at === 0 || leap === (leapt[at - 1] + 1) % 4),
                leapt[leapt.length - 1], off.find(leap => leap >= 0),
                far[0].x - far[1].x, Trots.way(1920, 46, { gait: Mail.DRAWN.bears, stops: true,
                    slowdown: 1 }).every(step => Mail.DRAWN.bears.includes(step.pose)),
                [Math.min(...upright), Math.max(...upright), Math.min(...flat)]],
            [true, true, 3, 0, 12, true, [288, 444, 516]]);
        // A drawing's frames, counted as the paces change under it.
        const each = far.reduce((runs, step, at) => {
            const frames = Math.round(step.ms / Trots.TICK);
            return at > 0 && far[at - 1].pose === step.pose
                ? runs.slice(0, -1).concat([runs[runs.length - 1] + frames])
                : runs.concat([frames]);
        }, []).slice(1);
        expect("his run keeps its beat where two paces meet: no drawing under three frames, "
            + "none over four", [Math.min(...each), Math.max(...each)], [3, 4]);
        // She leaves as he's still about a letter: he stops at his next
        // rest, never mid-gesture.
        const coming = Ledge.plan(Mail.bare(), 4, false);
        const cut = Posts.cut(coming, 3000);
        expect("a showing is cut short only where he rests, and planned on from there",
            [cut.steps.length < coming.steps.length, cut.steps[cut.steps.length - 1].rest,
                cut.steps.slice(0, -1).every(step => !step.rest || step.ms === 0),
                Ledge.beats(Posts.shows(cut.done, away({}), Ledge.pace))[0],
                Posts.cut(coming, coming.ends).steps.length],
            [true, true, true, "packs", coming.steps.length]);
        // She's off his top before his bag is on, the usual way of it.
        expect("cut as he packs or as he lays out again, he keeps count of what he's seen laid",
            [Posts.cut(leaves, 100).done.seen,
                Posts.cut(Posts.shows(packed, Ledge.want(3, false), Ledge.pace), 100).done.seen],
            [3, 0]);
    }

    // Her seat only moves along the top he stands on (Joel, 2026-12-15:
    // "follow after the kitty when I move windows"): he walks to her along
    // it with his bag on, where going out behind an end of it and coming in
    // again kept what's for him off the ledge some ten seconds.
    function along(expect) {
        const top = Letters.laid(Ledge.sat({ count: 3, side: 1 }));
        const laden = { pose: Mail.DRAWN.posts[Trots.STOOD], x: 46, faces: -1, set: "laden" };
        const moved = (x, more) => Ledge.sat(Object.assign({ seat: { x, y: 0 }, count: 3 }, more));
        expect("her seat moved along his top, he stands where he stood, counted from her new seat",
            [Letters.put(top, 46), Letters.onward(top, moved(284), laden),
                Letters.onward(top, moved(884), laden)],
            [646, { side: 1, puppy: { x: 346, faces: -1 } },
                { side: -1, puppy: { x: 222, faces: 1 } }]);
        // Her top 700 across, she now sits 60 short of its end and he in
        // that 60: the pile goes to her other side, and he round behind her.
        const short = { left: 0, top: 34, width: 700 };
        const tight = Letters.laid(Ledge.sat({ count: 3, side: 1, column: short }));
        expect("the pile lies next on the side he's on, or where that has no room, on her other",
            [Letters.onward(top, moved(284), laden).side,
                Letters.onward(top, moved(884), laden).side,
                Letters.onward(tight, moved(624, { column: short }), laden)],
            [1, -1, { side: -1, puppy: { x: -38, faces: 1 } }]);
        const other = { left: 710, top: 34, width: 290 };
        expect("another window's top, another ground line, or a top he stood past the end of: none",
            [Letters.onward(tight, moved(834, { column: other }), laden),
                Letters.onward(top, moved(284, { seat: { x: 284, y: 40 } }), laden),
                Letters.onward(Letters.laid(Ledge.sat({ count: 3, side: 1,
                    column: { left: 0, top: 34, width: 672 } })), moved(284), laden),
                Letters.onward(top, moved(284), null), Letters.onward(null, moved(284), laden)],
            [null, null, null, null, null]);
        // The view draws the ledge where this says (MarginCatLedge.qml's
        // settle()): at her seat from the turn she sits with nothing up,
        // where it lay as he packs, and at her new seat as he walks to it.
        const seat = { x: 584, y: 0 };
        const onto = { x: 284, y: 0 };
        const sits = Letters.lays({ laid: null, drawn: null, up: false }, { home: seat,
            place: seat, sitting: true, departing: false, moving: false, held: false,
            landed: false, riding: false });
        const packs = { laid: onto, drawn: seat, here: false };
        expect("drawn at her seat with nothing up, where it lay as he packs, hers as he walks",
            [Letters.draws(sits, false), Letters.draws(packs, false), Letters.draws(packs, true),
                Letters.draws({ laid: null, drawn: seat, here: false }, true)],
            [{ walks: false, drawn: seat, here: true }, { walks: false, drawn: seat, here: false },
                { walks: true, drawn: onto, here: true },
                { walks: false, drawn: seat, here: false }]);
        const walking = { home: { x: 284, y: 0 }, place: { x: 500, y: 0 }, sitting: false,
            departing: false, moving: false, held: false, landed: false, riding: false };
        expect("the seat she's bound for is hers as she walks to it, none as she leaves her window",
            [Letters.bound(walking), Letters.bound(Object.assign({}, walking, { departing: true })),
                Letters.bound(Object.assign({}, walking, { riding: true }))],
            [{ x: 284, y: 0 }, null, null]);
        const stood = (x, faces) => Object.assign(Mail.bare(),
            { side: 1, puppy: Object.assign({}, laden, { x, faces }), seen: 3 });
        const walked = (x, faces) => Posts.shows(stood(x, faces), Ledge.want(3, false), Ledge.pace);
        // His every drawing before the bag is down, and how far each is
        // from the one before.
        const trotted = (x, faces) => Ledge.drawn(walked(x, faces))
            .filter(on => on.beat === "follows" || on.beat === "turns");
        const strides = (x, faces) => trotted(x, faces).map(on => on.stands.puppy.x)
            .map((at, drawing, all) => Math.abs(at - (drawing > 0 ? all[drawing - 1] : x)));
        const straight = trotted(354, -1);
        expect("he walks to her along it with his bag on, and lays out again what he's seen laid",
            [Ledge.beats(walked(354, -1)), straight.every(on => Mail.DRAWN.posts.concat(
                [Rounds.ALOFT.bag.winds]).includes(on.stands.puppy.pose)
                && on.stands.puppy.faces < 0 && on.stands.bag === null
                && on.stands.puppy.x >= 44 && on.stands.puppy.x <= 356),
                walked(354, -1).done.lie, walked(354, -1).done.puppy.set],
            [["follows", "hails", "unloads", "unpacks", "crouches", "nudges", "sits", "wags",
                "looks"], true, [14, 19, 24], "sat"]);
        // As she does (Joel, 2026-12-17: "way less care and attention than the kitty
        // in so many ways, timing"): a crouch two pixels back, 110 ms, his first
        // stride drawn where he stood, and stood 180 ms after his last, before his hail.
        expect("his trot there sets off from a crouch and stops over shorter steps into a stand, "
            + "and no step is over two pixels",
            [strides(354, -1).slice(0, 3), strides(354, -1).slice(-2),
                Math.max(...strides(354, -1)), Math.max(...strides(-246, -1)),
                [straight[0], straight[straight.length - 1]].map(on =>
                    [on.stands.puppy.pose, Math.round(on.ms / Trots.TICK)])],
            [[2, 2, 2], [1, 0], 2, 2,
                [[Rounds.ALOFT.bag.winds, 7], [Mail.DRAWN.posts[Trots.STOOD], 11]]]);
        const turned = (x, faces) => Ledge.posed(trotted(x, faces))
            .filter(pose => pose.startsWith(Mail.DRAWN.abouts)).length;
        expect("her new seat behind him, he turns about with his bag on, and to her where he stops",
            [Ledge.beats(walked(214, 1)).slice(0, 3), Ledge.beats(walked(-46, 1)).slice(0, 4),
                Ledge.beats(walked(-246, -1)).slice(0, 5), [turned(354, -1), turned(214, 1),
                    turned(-46, 1), turned(-246, -1)]],
            [["turns", "follows", "hails"], ["follows", "turns", "hails", "unloads"],
                ["turns", "follows", "turns", "hails", "unloads"], [0, 1, 1, 2]]);
        // Both turns through a step, his trot whole between them (Joel,
        // 2026-12-16: "natural flow of what it does"): he pivoted, crept,
        // trotted, crept and pivoted.
        const round = trotted(-246, -1);
        const trot = round.filter(on => on.beat === "follows").map(on => on.stands.puppy.x);
        expect("round behind her he turns into his trot and out of it, each turn through a step",
            [round.filter(on => on.beat === "turns").map(on => on.stands.puppy.x),
                trot[0], trot.slice(-2)],
            [[-247, -247, -247, 40, 42, 43], -246, [36, 38]]);
        // Round behind her from 246 on her other side, he's never further
        // out than he stood, nor past the bag's place.
        const reach = trotted(-246, -1).map(on => on.stands.puppy.x);
        expect("he never goes out behind an end of her top on his way: only from where he stood",
            [Math.min(...reach) >= -246 - Mail.TURNS, Math.max(...reach) <= Mail.OVER],
            [true, true]);
        const stopped = Posts.cut(walked(354, -1), 100);
        expect("her seat moves again as he trots: he stops where the bag goes, his bag on yet",
            [stopped.done,
                Ledge.beats(Posts.shows(stopped.done, Ledge.want(3, false), Ledge.pace))[0]],
            [stood(44, -1), "unloads"]);
        // A stand at each end: 300 pixels, a top's width on his laptop at
        // most 1,280, and across his monitor's 3,840 finer ones.
        const between = span => Trots.way(46 + span, 46, { gait: Mail.DRAWN.posts,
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

    // He comes over the screen's edge or down from over its top and goes
    // the same ways, never out of bare desktop at her window's corner or
    // into it (Joel, 2026-12-15: "i hate how he just appears when the
    // kitty picks a spot").
    function airs(expect) {
        const screened = (ends, top, more) => Object.assign({}, Ledge.pace,
            { screen: { ends, back: ends, top } }, more ?? {});
        const came = (at, waited) => Posts.shows(Mail.bare(), Ledge.want(1, waited ?? false), at);
        const went = at => Posts.shows(came(at).done, Ledge.want(0, false), at);
        const way = showing => showing.steps.find(step => step.way);
        const named = steps => steps.map(on => on.pose)
            .filter((pose, at, all) => pose !== all[at - 1]);
        const frames = on => Math.round(on.ms / Trots.TICK);
        const [pushes, flies, lights, gathers] = Mail.DRAWN.gallops;
        expect("the ledge says how far off the screen's edges and its top are",
            Letters.laid(Ledge.sat({ column: { left: 32, top: 34, width: 936 } })).screen,
            { ends: 32, back: 32, top: 32 });
        const leapt = way(came(screened(32, 32)));
        const aloft = leapt.way.filter(on => on.y > 0);
        expect("her top ending near the screen's edge, he bounds in over the gap between",
            [leapt.past, leapt.way[0].x, aloft.length, aloft.every(on => on.pose === flies),
                Math.max(...aloft.map(on => on.y)),
                leapt.way.every(on => (on.x >= Ledge.pace.ends - 16) === (on.y > 0)),
                aloft.every((on, at) => at === 0 || aloft[at - 1].x - on.x === 3)],
            [1, 169, 16, true, 8, true, true]);
        expect("he comes down through the gallop's landing and gather: no drawing is skipped",
            [named(leapt.way).slice(0, 4), named(way(went(screened(32, 32))).way).slice(-3),
                way(went(screened(32, 32))).way.slice(-1)[0].x],
            [[flies, lights, gathers, "puppyPostingBOn"], [gathers, pushes, flies], 172]);
        const far = screened(32, 32, { ends: 330 });
        expect("galloping, he's in the air until its own count lands him, off from its push",
            [named(way(came(far)).way).slice(0, 2), named(way(went(far)).way).slice(-2),
                way(came(far)).way.filter(on => on.y > 0).length],
            [[flies, lights], [pushes, flies], 16]);
        const borne = Ledge.drawn(came(far, true)).filter(on => on.beat === "comes");
        expect("the letter in his jaws is lifted over the gap with him",
            [borne[0].stands.puppy.pose, borne.some(on => on.stands.puppy.lifted === 8),
                borne.every(on => on.stands.held.y === Mail.borne(on.stands.puppy.pose, 0, -1).y
                    - on.stands.puppy.lifted)],
            [Mail.DRAWN.rushes[1], true, true]);
        const fell = way(came(screened(384, 32)));
        expect("further from the edge he drops in from over the screen's top, gathering speed",
            [fell.past, fell.way.slice(0, 10).map(on => on.y),
                fell.way.slice(0, 10).every(on => on.x === 108 && on.facing === -1)],
            [0, [32, 31, 30, 27, 24, 20, 15, 10, 3, 0], true]);
        const each = on => on.drops.concat([on.lands, on.gathers, on.springs]);
        const theirs = each(Rounds.ALOFT.bag).concat(each(Rounds.ALOFT.both));
        expect("his legs are out as he falls, then down for the ground, in the theme's drawings",
            [named(fell.way).slice(0, 4), fell.way.filter(on => /DroppingA$/.test(on.pose)).length,
                theirs.length, new Set(theirs).size,
                theirs.every(pose => Boolean(Drawings.poses[pose]))],
            [["puppyPostingDroppingA", "puppyPostingDroppingB", "puppyPostingLanding",
                Mail.DRAWN.posts[Trots.STOOD]], 5, 10, 10, true]);
        // His wag is his hail beside her (Joel, 2026-12-16: "he still needs a
        // lot of refinement": it ended every stop, a tic).
        expect("he lands, is up out of his squash and trots on: no dead stop and no wag",
            fell.way.slice(9, 12).map(on => [on.pose, frames(on), on.x]),
            [["puppyPostingLanding", 7, 108], [Mail.DRAWN.posts[Trots.STOOD], 8, 108],
                [Mail.DRAWN.posts[Trots.STOOD], 4, 107]]);
        const bears = Ledge.drawn(came(screened(384, 32), true)).filter(on => on.beat === "comes");
        expect("the letter falls in his jaws, as high in them as each drawing has it",
            bears.slice(0, 10).map(on => on.stands.held.y + on.stands.puppy.lifted)
                .filter((row, at, all) => row !== all[at - 1]), [-2, -3, 0]);
        const falls = top => way(came(screened(384, top))).way.filter(on => on.y > 0).length;
        expect("a long fall is a fast one, none over 0.6 s; he lands two widths from his bag",
            [falls(32), falls(128), falls(2000),
                way(came(screened(384, 32, { ends: 600 }))).way[0].x], [9, 18, 36, 108]);
        const rose = way(went(screened(384, 32))).way.slice(-10);
        expect("he springs out there: a gather, then up till he's whole over the screen's top",
            [rose.map(on => on.y), frames(rose[0]), rose.every(on => on.x === 108), named(rose)],
            [[0, 3, 10, 15, 20, 24, 27, 30, 31, 32], 7, true,
                ["puppyPostingSquatting", "puppyPostingSpringing"]]);
        expect("her top reaching the screen's edge, he trots in from behind that as ever",
            [JSON.stringify(way(came(screened(0, 32))).way) === JSON.stringify(
                way(came(Ledge.pace)).way), way(came(screened(0, 32))).past], [true, 0]);
        const short = way(came(screened(32, 32, { ends: 80 })));
        expect("with no ground past a bound's landing to slow on, he drops in there instead",
            [short.past, short.way[0].y, short.way[0].x], [0, 32, 48]);
        // Along her top wherever it reaches the screen's edge, run: at its
        // trot a coming from the far end of a wide top ran to 9.2 seconds,
        // and then it dropped in instead wherever its way was over 2.88
        // (Joel, 2026-12-16 19:24Z: "the puppy is not racing across the
        // screen, he jumps up and down from the top").
        // The news is told once the last letter lies still at its place: his
        // sit after it tells Joel nothing, and may run past the bound.
        const told = showing => Math.round(showing.steps.slice(0,
            showing.steps.map(step => step.beat).lastIndexOf("nudges") + 1)
            .reduce((ms, on) => ms + on.ms, 0));
        const whole = at => told(came(at));
        const ran = at => way(at).way.some(on => Mail.DRAWN.gallops.includes(on.pose));
        const wide = Array.from({ length: 34 }, (_, at) => 60 + 20 * at);
        const longest = gap => Math.max(...wide.map(ends => whole(screened(gap, 32, { ends }))));
        const dropped = at => way(came(at)).way[0].y > 8;
        expect("no coming's news is over 8.5 s wherever she sits: a long way along her top is run, "
            + "in at his gallop and out at it, and never a drop where her top reaches the edge",
            [[0, 32, 384].map(gap => longest(gap) <= 8500),
                whole(Object.assign({}, Ledge.pace, { ends: 688 })) <= 5900,
                [0, 32].map(gap => [dropped(screened(gap, 32)),
                    dropped(screened(gap, 32, { ends: 688 }))]),
                dropped(screened(384, 32, { ends: 688 })),
                [0, 32].map(gap => [ran(came(screened(gap, 32, { ends: 688 }))),
                    ran(went(screened(gap, 32, { ends: 688 }))), ran(came(screened(gap, 32)))]),
                whole(screened(32, 32)) - whole(Ledge.pace)],
            [[true, true, true], true, [[false, false], [false, false]], true,
                [[true, true, false], [true, true, true]], 0]);
    }

    // She changes windows and he goes after her by the air: the pile was
    // gone twelve or thirteen seconds while he packed, stood, trotted out
    // and came in again (Joel, 2026-12-15: "follow after the kitty when
    // I move windows").
    function after(expect) {
        const at = Object.assign({}, Ledge.pace, { screen: { ends: 384, back: 384, top: 32 } });
        const frames = on => Math.round(on.ms / Trots.TICK);
        const off = Ledge.want(0, false, { laid: false, after: true });
        const sat = (count, waited) => Posts.shows(Mail.bare(), Ledge.want(count, waited), at);
        const packs = (count, waited) => Posts.shows(sat(count, waited).done, off, at);
        const comes = (count, waited) => Posts.shows(packs(count, waited).done,
            Ledge.want(count, waited, { enters: 1 }), at);
        // How long into a showing its last drawing of a gesture ends, in ms.
        const by = (showing, beat) => {
            const last = showing.steps.map(step => step.beat).lastIndexOf(beat);
            return Math.round(showing.steps.slice(0, last + 1).reduce((ms, on) => ms + on.ms, 0));
        };
        const one = packs(1, false);
        const trots = Ledge.drawn(one).filter(on => /Trotting/.test(on.stands.puppy.pose));
        const rose = one.steps[one.steps.length - 1];
        expect("she sets off for another window: he packs in one rake and springs from his bag",
            [Ledge.beats(one), Math.round(one.ends), one.steps.some(step => step.rest),
                rose.way.every(on => on.x === Mail.OVER && on.facing === -1),
                rose.way[rose.way.length - 1].y, one.done],
            [["packs", "sweeps", "loads", "goes"], 2150, false, true, 32,
                Object.assign(Mail.bare(), { seen: 1 })]);
        // Each stride's drawing, however many pixels it's shown over, and its frames.
        const strides = trots.reduce((all, on) => {
            const last = all[all.length - 1];
            return last && last[0] === on.stands.puppy.pose
                ? all.slice(0, -1).concat([[last[0], last[1] + frames(on)]])
                : all.concat([[on.stands.puppy.pose, frames(on)]]);
        }, []);
        // Two pixels each three frames, it was 56 frames for these 30 pixels, a quarter
        // of her walk's pace (E6N55C, 2026-12-18: "slower than she is for no reason a
        // dog has").
        expect("he hurries to his bag at his trot, a pixel a frame between its first two "
            + "steps and its last two, no stride's drawing under 50 ms, and nothing jumps",
            [trots.map(frames).join(""), strides.map(one => one[1]).join(""),
                trots.every((on, step) => step === 0
                    || Math.abs(on.stands.puppy.x - trots[step - 1].stands.puppy.x) <= 1),
                trots[trots.length - 1].stands.puppy.x],
            ["43111111111111111111111111111134", "43444444434", true, Mail.OVER]);
        const kept = packs(3, true);
        expect("the letter somebody waits on goes with him in his jaws, the rest raked in",
            [Ledge.beats(kept), Ledge.drawn(kept).every(on => on.stands.held !== null),
                Math.round(kept.ends), kept.done],
            [["packs", "sweeps", "loads", "goes"], true, 2150,
                Object.assign(Mail.bare(), { seen: 3 })]);
        const back = comes(1, false);
        const fell = back.steps[0].way;
        expect("he lands beside her a quarter of a second after she sits, at his bag's place",
            [Ledge.beats(back).slice(0, 3), Math.round(back.steps[0].ms), frames(fell[0]),
                fell[0].y, fell.every(on => on.x === Mail.OVER && on.facing === -1),
                back.steps[1].way.map(on => [on.pose, frames(on), on.y])],
            [["comes", "hails", "unloads"], 250, 6, 32, true, [["puppyPostingLanding", 7, 0]]]);
        // Her ink ends a column short of her square's edge, half her width
        // from her middle; his begins where his landing's drawing does.
        const hers = Ledge.across("sitting")[1] - Letters.SQUARE / 2;
        const lands = (top, waited) => {
            const under = Object.assign({}, at, { screen: { ends: 384, back: 384, top } });
            const down = Posts.shows(Object.assign(Mail.bare(), { seen: 2 }),
                Ledge.want(2, waited, { enters: 1 }), under);
            return down.steps.slice(0, 2).every(step => step.way.every(on =>
                on.x + Ledge.across(on.pose)[0] - hers >= Letters.SQUARE));
        };
        expect("he lands clear of her by his own width, however far he falls",
            [[8, 32, 450, 2000].map(top => lands(top, false) && lands(top, true)),
                Mail.OVER + Ledge.across("puppyPostingLanding")[0] - hers],
            [[true, true, true, true], 32]);
        const shoves = showing => Ledge.drawn(showing)
            .filter(on => on.stands.puppy.pose === Mail.DRAWN.noses[0]).length;
        const tugs = showing => Ledge.drawn(showing)
            .filter(on => on.stands.puppy.pose === Mail.DRAWN.tugs[0]).length;
        expect("come after her he lays the pile out again in one shove, inside 2.4 seconds",
            [[1, 4].map(count => [tugs(comes(count, false)), shoves(comes(count, false)),
                by(comes(count, false), "nudges") < 2400, comes(count, false).done.lie.length]),
                shoves(sat(1, false))],
            [[[1, 1, true, 1], [2, 1, true, 4]], 3]);
        const held = comes(3, true);
        expect("the letter somebody waits on is held out again inside 2.6 seconds of her sitting",
            [Ledge.beats(held), Ledge.drawn(held).every(on => on.stands.held !== null),
                by(held, "sits") < 2600, by(comes(1, true), "sits") < 2300, held.done.offers,
                held.done.lie],
            [["comes", "hails", "unloads", "sweeps", "sits", "offers"], true, true, true, true,
                [14, 19]]);
        // Under a screen with no room over her top, or one that says
        // nothing of itself, he goes and comes by her tops' ends.
        const low = Object.assign({}, at, { screen: { ends: 384, back: 384, top: 0 } });
        const stood = Posts.shows(sat(1, false).done, off, low);
        expect("with no room over her top he packs, stands and goes by its ends, as ever",
            [Ledge.beats(stood), stood.steps[stood.steps.length - 1].rest,
                stood.done.puppy.set, Ledge.beats(Posts.shows(packs(1, false).done,
                    Ledge.want(1, false, { enters: 1 }), low))[0]],
            [["packs", "loads"], true, "laden", "comes"]);
        // Her top ending by his bag's place, his last letter read: turned
        // from her through a step he stood two pixels short of where he
        // sprang from and crept them, a pixel a drawing, before his squat.
        const springs = ends => {
            const brink = Object.assign({}, at, { ends });
            const out = Posts.shows(Posts.shows(Mail.bare(), Ledge.want(1, false), brink).done,
                Ledge.want(0, false), brink);
            return out.steps[out.steps.length - 1].way.slice(0, 3)
                .map(on => [on.pose.replace("puppyPosting", ""), on.x, frames(on)]);
        };
        expect("turned from her to go by the air he springs from where his turn leaves him, "
            + "and trots to his spring only where there's room for a trot",
            [springs(60).slice(0, 2), springs(79).slice(0, 1), springs(80)],
            [[["Squatting", 42, 7], ["Springing", 42, 1]], [["Squatting", 42, 7]],
                [["D", 44, 4], ["DOn", 46, 4], ["A", 47, 4]]]);
    }
}
