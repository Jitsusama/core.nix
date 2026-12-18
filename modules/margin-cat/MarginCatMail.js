// What the margin's puppy does with the mail on the cat's ledge, a gesture
// at a time (Joel, 2026-12-15: "i want more attention on the dog. i hate how
// he just appears when the kitty picks a spot, and he just starees at me. i
// also think he should have like a mailbag and follow after the kitty when I
// move windows"; and 2026-12-14, of the page that showed it bringing them:
// "I want to make sure that things don't ever just pop into view, I want
// them to be brought in", "i like the puppy nudging the lteters in", "the
// letter should remain the same size"). Each gesture adds its drawings to a
// script: the puppy's pose and place, where each letter lies, the one in
// its jaws and the bag, each drawing held a whole number of frames, nothing
// moved more than two pixels from the drawing before, and a letter moved
// only by its nose or its jaws. MarginCatPosts.js chooses the gestures for
// what the margin says; MarginCatLedge.qml draws them. Places are drawing
// pixels out from her middle, as MarginCatLetters.js lays them, where a
// drawing begins. Imported as Mail.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatPuppy.js" as Puppy
.import "MarginCatTrots.js" as Trots

// A trot's eight drawings under another name, in its order.
const STRIDES = ["A", "AOn", "B", "BOn", "C", "COn", "D", "DOn"];
function strides(named) {
    return STRIDES.map(on => named + on);
}

// Every drawing the ledge's puppy is shown in, by what it does, as the
// theme names it (modules/theme/animals.nix), in this one table. At the
// bag's mouth (MOUTH) its head is down in the drawings it lowers a letter in.
const DRAWN = {
    trots: Puppy.TROTS,
    posts: strides("puppyPosting"),
    gallops: ["puppyBoltingA", "puppyBoltingB", "puppyBoltingC", "puppyBoltingD"],
    canters: ["puppyBoltingA", "puppyBoltingUpright", "puppyBoltingC", "puppyBoltingD"],
    carries: strides("puppyCarrying"),
    stands: "puppyStanding", faced: "puppyFacing",
    lowers: ["puppyLoweringA", "puppyLoweringB"],
    crouches: ["puppyCrouchingA", "puppyCrouchingB", "puppyCrouchingC"],
    noses: ["puppyNosingA", "puppyNosingB"],
    settles: "puppySettling",
    sits: "puppyOffering", wags: "puppyOfferingWag",
    turned: "puppyWaiting", looks: "puppyLookingUp",
    scratches: ["puppyScratchingA", "puppyScratchingB"],
    lies: "puppyLying",
    fronts: "puppyCarryingFacing",
    shoulders: ["puppyShoulderingA", "puppyShoulderingSquatting", "puppyShoulderingSettling"],
    bears: strides("puppyBearing"),
    rushes: ["puppyRushingA", "puppyRushingB", "puppyRushingC", "puppyRushingD"],
    lopes: ["puppyRushingA", "puppyRushingUpright", "puppyRushingC", "puppyRushingD"],
    unslings: ["puppyUnslingingB", "puppyUnslingingSquatting", "puppyUnslingingSettling"],
    abouts: "puppyPostingAbout",
    bearsAbout: "puppyBearingAbout",
    // The drawings between, so no change of its body is a jump (Joel,
    // 2026-12-16: "the puppy needs more attention on the quality of its
    // animations and natural flow of what it does"): its haunches going
    // down between its stand and its half-sit; half-risen with a letter
    // held out; three quarters round, with nothing, a letter, its bag, or both,
    // before and after the one drawing square on to him; and one of
    // follow-through where it stops, its tail the other way, stood with
    // nothing, its bag, or its bag and a letter.
    squats: "puppySquatting", heaves: "puppyOfferingRising",
    // What it's seen to do it with, so nothing on the ledge goes by
    // itself: its head right down at the bag's lip and then drawn back
    // over planted legs, a letter coming with it; a forepaw reached out
    // and drawn back, a letter kept in its jaws; its breath after a
    // shove of its nose; and its slide between its sit and lying, its fore
    // paws out under its head and then its chest nearly down.
    tugs: ["puppyTuggingA", "puppyTuggingB"], sweeps: ["puppySweepingA", "puppySweepingB"],
    eases: "puppyNosingEasing", sinks: ["puppySlidingA", "puppySlidingB"],
    veers: { none: "puppyVeering", letter: "puppyCarryingVeering", bag: "puppyPostingVeering",
        both: "puppyBearingVeering" },
    halts: { none: "puppyStandingWag", bag: "puppyPostingWag", both: "puppyBearingWag" },
    bag: "mailbag"
};

// Where the puppy's drawing begins for each thing it does at a fixed
// place. The bag it wears is drawn WORN columns into its square and
// comes down its far side to lie where it was worn, so it stands OVER
// the bag's place to put it on and take it off (Joel, 2026-12-16: "the
// mailbag is smaller than the letters"; the bigger one is worn on its
// back, where it hides none of the puppy). On its feet at its seat and
// half down onto it (STANDS, SETTLES), so its head keeps its place.
const WORN = 12;
const OVER = Letters.BAG + Letters.BAG_INK.left - WORN;
const STANDS = Letters.SEAT + 2;
const SETTLES = Letters.SEAT + 1;
// And lying down at ease, its forepaws two clear pixels off the bag as its sit is, so
// its head keeps its place as it slides down from its crouch; with how far past where
// each drawing begins its last ink is where that's further out than its sit's, a hind
// paw as it scratches and its rump as it lies, since her top may end where its sit does.
const LIES = Letters.SEAT + 4;
const OUT = { scratches: 28, lies: 31 };
// How far out each drawing of its slide is, between its seat and where
// it lies: its fore paws stay off the bag as its rump goes back, never
// over two pixels a drawing.
const SINKS = [Letters.SEAT + 1, Letters.SEAT + 3];
// A letter in its jaws: the drawing of the letter begins JAWS short of the
// puppy's, so the last ink of the letter's top edge is at its mouth, column
// 10 of its square; and how many rows off the ground line that edge is in
// each drawing that holds one, as glyphs.nix says of them: three in a
// stride, two where its trunk dips, then down to the ledge as it lowers.
const JAWS = 13;
// Where it stands for what goes into the bag and comes out of it, a step
// nearer her than it wore it: a letter in its jaws there is just clear
// of the bag's lip, so one comes out from under the lip to its jaws and
// goes in from them with nothing popping into sight.
const MOUTH = Letters.MEETS + JAWS;
const CARRIED = -3;
const DIPS = -2;
const LOWERED = [-2, 0];
// Square on to him as it turns about, the letter is laid over the puppy,
// as in its jaws: where its drawing begins past the puppy's, and its rows
// off the ground. Sat up holding it out, the letter is in its jaws where
// it was as it stood facing her (STANDS), a row lower: the sit's mouth
// is drawn where that stand's is.
const FRONTED = { x: 0, y: -2 };
const OFFERED = -2;
// How far it sinks back off a letter as it crouches, to get its nose behind
// it, which is as far as it ever trots backwards too, four drawings: a puppy
// trotting backwards for longer reads as a tape run the wrong way. Any way
// longer than that from her it turns for, about its seat, which brings its
// drawing TURNS nearer the way it faced. It turns through a step and
// not on the spot (Joel, 2026-12-16: "natural flow of what it does"):
// how far the way it faced each of a turn's three drawings is, setting
// off (`away`) and coming round to a stop (`round`), which is the ease
// its trot has no need of then. And how far past a letter's drawing its
// own begins with its nose pushed up to that letter's outer edge.
const BACKS = 8;
const TURNS = 4;
const TURNED = { spot: [0, 0, 0], away: [0, -1, -2], round: [1, 2, 2] };
const REACHES = 23;
// A push of its nose is two pixels, and how many bring a letter home: the
// first letter is set down six pixels out and nudged to her side, and each
// after it a clear pixel off the pile and nudged under until a sliver
// shows, or as far out as it lies clear of the bag's mouth (CLEARS, where
// its drawing then begins) where the pile has grown toward the bag: one
// nudge at least. And the most drawings of letters one tug brings out of
// the bag (TUG): one letter's worth, so a fan of them takes two.
const PUSH = 2;
const PUSHES = { first: 3, under: 7 };
const CLEARS = Letters.LIP - 1 - Letters.INK.right;
const TUG = 10;
// How long each drawing holds, in frames (Trots.TICK): lowering in two
// drawings and the stand after letting go; the stand before it crouches
// and each drawing of the crouch; the nudge, gathering before the first
// shove and the breath before each later one, each drawing of a shove as
// its nose glides, the hold at a shove's end, and the rest after the
// last; and sitting down, each drawing of the wag after, and its glance
// up at her, so the stop is content and not a freeze. A letter slides
// out of the bag or into it two pixels a drawing. In a turn,
// three quarters round and the one drawing square on; its haunches going
// down; its tail's follow-through where it stops. At ease, its look up
// at her, and its hind paw raised to its ear and then each stroke of the
// scratch, five a second. Its head down at the lip before each tug, a
// forepaw's wind-up before each sweep, and its breath after a shove.
// Each drawing of its slide down, and back up the other way about.
// Nothing it does in place shows under 125 ms, eight frames, the floor of her plays in
// place, a wag's drawing longer and the drawing it comes back to; its squat is her crouch's
// 110 ms (Joel, 2026-12-17: "the puppy currently has way less care and attention than the
// kitty in so many ways, timing, sizing, animation quality": on the spot it was two and
// three times quicker than she is). A turn's drawings are hers; a shove's and a slide's
// step with what moves, as a stride's; and down to its nose-push and up from it (`noses`)
// its three drawings are twelve frames, hers seven (E6N55C, 2026-12-18, of twenty-four).
const HELD = {
    lowers: [8, 8], lets: 8, stands: 8, crouches: 8, gathers: [10, 16], pushes: 4, shoves: 3,
    rests: 10, settles: 10, sits: 30, wags: [12, 8], glances: 24, slides: 2,
    turns: 5, veers: 4, squats: 7, halts: 8, looks: 72, scratches: [10, 8],
    tugs: 8, sweeps: 8, eases: 8, sinks: [8, 8], heaves: 4, noses: 4
};

// The ledge with nothing on it: the `side` of her it's on, 0 for neither;
// where each letter that lies begins (`lie`), the top one first; past where
// lying letters aren't drawn, as they go under the bag's lip (`shut`), or
// null; the `puppy`, its `pose`, where its drawing begins (`x`), the way it
// `faces` (-1 toward her, 1 away) and how it's `set` ("afoot", "sat",
// "offering", "nosing", "bowed", "lying" or, its bag on, "laden"), or null;
// the letter in its jaws (`held`: where it begins, its rows off the ground
// and whether it's laid `over` the puppy), or null; where the `bag` lies,
// or null as it's worn or away; whether it `offers` him a letter; and how
// many letters it has packed that he has `seen` laid out already.
function bare() {
    return { side: 0, lie: [], shut: null, puppy: null, held: null, bag: null,
        offers: false, seen: 0 };
}

function copied(stands) {
    return {
        side: stands.side,
        lie: stands.lie.slice(),
        shut: stands.shut,
        puppy: stands.puppy === null ? null : Object.assign({}, stands.puppy),
        held: stands.held === null ? null : Object.assign({}, stands.held),
        bag: stands.bag,
        offers: stands.offers,
        seen: stands.seen
    };
}

// How the ledge `stands` once it's laid at her new seat along the top the
// puppy stands on with its bag on (Letters.onward): on that `side` of
// her, no gesture under way, the puppy where it's counted from there (its
// `x` and the way it `faces`), and the letter in its jaws there with it.
function relaid(stands, side, puppy) {
    return Object.assign(copied(stands), { side, beat: "",
        puppy: Object.assign({}, stands.puppy, puppy),
        held: stands.held === null ? null : jaws(puppy.x, CARRIED, puppy.faces) });
}

// How many letters are on the ledge, lying or in its jaws.
function count(stands) {
    return stands.lie.length + (stands.held === null ? 0 : 1);
}

// A script begun from how the ledge `stands`, for the gestures to add
// their drawings to: its `steps`, how it stands `now`, the theme's `slow`
// and how far out her top `ends` on the pile's side and how far `back` on
// her other, which of those is `closed`, no end to go by, and how far
// off the `screen`'s edges are (Letters.laid), and the `glass` its run
// is scaled to (Trots.far). A step is the ledge for its `ms`, with the
// gesture's name as its `beat`; one it may stop at, the puppy at rest,
// says `rest`.
function script(from, at) {
    return { steps: [], now: copied(from), slow: at.slowdown ?? 1, ends: at.ends,
        back: at.back ?? 0, closed: at.closed ?? { ends: false, back: false }, screen: at.screen,
        roll: at.roll, glass: at.glass ?? 1 };
}

// Adds a drawing held `frames`: what `sets` it apart from the one before.
function show(to, frames, beat, sets) {
    Object.assign(to.now, sets);
    to.steps.push({ ms: frames * Trots.TICK * to.slow, beat, stands: copied(to.now), rest: false });
}

// The puppy in `pose` at `x`, `set` so, facing her or, where it `faces`
// 1, away from her.
function posed(pose, x, set, faces) {
    return { pose, x, faces: faces ?? -1, set: set ?? "afoot" };
}

// The letter in the jaws of a puppy at `x`, its top edge `y` rows off the ground, out before
// it the way it `faces`, toward her unless said; over it, so none is hidden (Joel, 16 Dec).
function jaws(x, y, faces) {
    return { x: x + (faces ?? -1) * JAWS, y, over: true };
}

// The letter held square on to him by a puppy at `x`, laid over it.
function fronts(x) {
    return { x: x + FRONTED.x, y: FRONTED.y, over: true };
}

// The letter in the jaws of a puppy striding in `pose` at `x`, a row lower
// in the two strides its trunk dips in and landed at a gallop, a row up launched.
const DIPPED = /(AOn|COn|RushingC)$/;
function borne(pose, x, faces) {
    const up = pose.endsWith("RushingA") ? 1 : 0;
    return jaws(x, DIPPED.test(pose) ? DIPS : CARRIED - up, faces);
}

// It steps to `x` beside the pile the way it faces, or backwards where
// that's behind it, the letter in its jaws going with it; nothing where
// it's there already; backwards in whole steps, four at the most (BACKS);
// in a hurry where the script is `brisk` (Trots.near, Follows.packs);
// `turned` at both ends, its trot is whole, the turns its ease.
function steps(to, x, beat, turned) {
    const { x: from, faces } = to.now.puppy;
    const carrying = to.now.held !== null;
    const gait = carrying ? DRAWN.carries : DRAWN.trots;
    const backing = (x > from ? 1 : -1) !== faces;
    const back = Math.ceil(Math.abs(x - from) / Trots.STEP);
    const how = backing ? { backing, first: Trots.wrapped(Trots.LEAVES + back - 1) }
        : { starts: !turned, stops: !turned, brisk: to.brisk };
    for (const step of Trots.near(from, x, how)) {
        show(to, step.frames, beat, {
            puppy: posed(gait[step.stride], step.x, "afoot", faces),
            held: carrying ? borne(gait[step.stride], step.x, faces) : null
        });
    }
}

// It turns about where it stands, through the one drawing that's square
// on to him, since a puppy drawn in profile has no other way round:
// three quarters round, square on, and three quarters the other way,
// its head where its tail was; with a letter in its jaws, through the
// drawings that hold it. It's left on its feet TURNS nearer the way it
// faced, and as much further on as the turn `goes` (TURNED).
function turns(to, beat, goes) {
    const { x, faces } = to.now.puppy;
    const carrying = to.now.held !== null;
    const veer = carrying ? DRAWN.veers.letter : DRAWN.veers.none;
    const [first, square, last] = goes.map((on, nth) => x + (nth + 1 + on) * faces);
    show(to, HELD.veers, beat, { puppy: posed(veer, first, "afoot", faces),
        held: carrying ? jaws(first, CARRIED, faces) : null });
    // Stood square on to him for the one drawing between, never held or
    // sat (Joel, 2026-12-15: "he just starees at me").
    show(to, HELD.turns, beat, carrying
        ? { puppy: posed(DRAWN.fronts, square, "afoot", faces), held: fronts(square) }
        : { puppy: posed(DRAWN.faced, square, "afoot", faces) });
    show(to, HELD.veers, beat, { puppy: posed(veer, last, "afoot", -faces),
        held: carrying ? jaws(last, CARRIED, -faces) : null });
    const stood = x + (TURNS + goes[2]) * faces;
    to.now.puppy = posed(carrying ? DRAWN.carries[Trots.STOOD] : DRAWN.stands, stood, "afoot",
        -faces);
    to.now.held = carrying ? jaws(stood, CARRIED, -faces) : null;
}

// It goes to `x` beside the pile and stands there facing her, the letter
// in its jaws going with it: forwards toward her, backwards a few steps
// from her, and any further from her turned about, trotted forwards, and
// turned to her again, the two turns and the trot between one movement.
function walks(to, x, beat) {
    if (x - to.now.puppy.x <= BACKS) {
        steps(to, x, beat);
        return;
    }
    turns(to, beat, TURNED.away);
    steps(to, x - TURNS - TURNED.round[2], beat, true);
    turns(to, beat, TURNED.round);
}

// It gets to its feet from however it's set: up off its seat, the letter
// it held out back in its jaws as it trots; up from its nose-push,
// through its crouch backwards, its nose keeping its place; or up from
// where it lay as a dog gets up, back through its slide (Rests.lies),
// its chest first and then its rump, a drawing each on to its feet.
function rises(to, beat) {
    const { set, x } = to.now.puppy;
    if (set === "lying" || set === "sat") {
        for (const nth of set === "lying" ? [1, 0] : []) {
            show(to, HELD.sinks[0], beat, { puppy: posed(DRAWN.sinks[nth], SINKS[nth]) });
        }
        show(to, set === "sat" ? HELD.settles : HELD.stands, beat,
            { puppy: posed(DRAWN.settles, SETTLES) });
        show(to, HELD.squats, beat, { puppy: posed(DRAWN.squats, STANDS) });
        show(to, HELD.stands, beat, { puppy: posed(DRAWN.stands, STANDS) });
    } else if (set === "offering") {
        show(to, HELD.squats, beat, { puppy: posed(DRAWN.heaves, SETTLES),
            held: jaws(STANDS, OFFERED), offers: false });
        show(to, HELD.stands, beat, { puppy: posed(DRAWN.carries[Trots.STOOD], STANDS),
            held: jaws(STANDS, CARRIED) });
    } else if (set === "bowed") {
        show(to, HELD.lowers[0], beat, { puppy: posed(DRAWN.lowers[0], x) });
    } else if (set === "nosing") {
        for (const pose of DRAWN.crouches.slice().reverse()) {
            show(to, HELD.noses, beat, { puppy: posed(pose, x - PUSH) });
        }
        show(to, HELD.noses, beat, { puppy: posed(DRAWN.stands, x - PUSH) });
    }
}

// It crouches down to its nose-push, sinking `back` that far off a letter
// as it goes down, the last of it as its nose comes to the ground
// (pushes()): it never trots backwards to get its nose behind one.
function crouches(to, beat, back) {
    const { x, set } = to.now.puppy;
    const by = (back ?? 0) / (DRAWN.crouches.length + 1);
    if (set !== "bowed") {
        show(to, HELD.noses, beat, { puppy: posed(DRAWN.stands, x) });
    }
    DRAWN.crouches.forEach((pose, down) => {
        show(to, HELD.noses, beat, { puppy: posed(pose, x + Math.round(by * (down + 1))) });
    });
    to.now.puppy.x = x + (back ?? 0);
}

// How it shoves a letter `total` pixels home: in two or three shoves of
// unequal length, the longest first, where six alike read as a ratchet
// and not as a dog (Joel, 2026-12-16: "the puppy needs more attention on
// the quality of its animations and natural flow of what it does").
function shoved(total) {
    const even = px => PUSH * Math.round(px / PUSH);
    if (total <= 2 * PUSH) {
        return total > PUSH ? [PUSH, total - PUSH] : [total];
    }
    if (total <= 4 * PUSH) {
        return [even(total * 0.65), total - even(total * 0.65)];
    }
    const [first, second] = [even(total * 0.5), even(total * 0.3)];
    return [first, second, total - first - second].filter(px => px > 0);
}

// Shoves of its nose along the ground, each as far as `spans` says, on the
// letters from `from` on, which move only while its nose does: it gathers,
// shoves two pixels a drawing with no hold between, a long shove slower
// in its first drawing and over its last two pixels, a pixel each, so it
// eases in and out, and eases off it for a breath after each, its nose
// drawn back and its tail down a row; the script may stop at the last.
function pushes(to, spans, from) {
    let { x } = to.now.puppy;
    spans.forEach((span, push) => {
        show(to, HELD.gathers[Math.min(push, 1)] - (push > 0 ? HELD.eases : 0), "nudges",
            { puppy: posed(DRAWN.noses[0], x, "nosing") });
        const long = span >= 3 * PUSH;
        for (let done = 0; done < span;) {
            const by = long && span - done <= PUSH ? 1 : Math.min(PUSH, span - done);
            done += by;
            const frames = done === span ? HELD.pushes
                : long && done > by ? HELD.slides : HELD.shoves;
            show(to, frames, "nudges", {
                puppy: posed(DRAWN.noses[1], x + PUSH - done, "nosing"),
                lie: to.now.lie.map((out, under) => (under < from ? out : out - by))
            });
        }
        x -= span;
        show(to, HELD.eases, "nudges", { puppy: posed(DRAWN.eases, x + PUSH, "nosing") });
    });
    to.steps[to.steps.length - 1].rest = true;
}

// Its head goes down to the bag's mouth, where it isn't down there
// already: it goes there (its way's gesture named `walk`), and bows
// before the bag, which lies behind it. It stays "bowed" for whatever
// comes out or goes in, and is up again at its next gesture (rises()).
// About to tug, it only dips its head: the tug takes it down from there.
function bows(to, walk, beat, dips) {
    if (to.now.puppy.set === "bowed") {
        return;
    }
    rises(to, walk);
    walks(to, MOUTH, walk);
    show(to, HELD.lowers[0], beat, { puppy: posed(DRAWN.lowers[0], MOUTH) });
    if (!dips) {
        show(to, HELD.crouches, beat, { puppy: posed(DRAWN.lowers[1], MOUTH, "bowed") });
    }
}

// It tugs letters out of the bag, the pile as it lies in each of `piles`:
// its head goes right down to the lip and it draws back over planted
// legs, the letters coming out two pixels a frame only while it draws,
// in one tug for a letter and two for more (Joel, 2026-12-16: "the puppy
// needs more attention on the quality of its animations and natural flow
// of what it does"; they slid out under a head that didn't move).
function tugs(to, piles, beat) {
    const [grips, draws] = DRAWN.tugs;
    bows(to, "fetches", beat, true);
    const each = Math.ceil(piles.length / (piles.length > TUG ? 2 : 1));
    piles.forEach((lie, at) => {
        if (at % each === 0) {
            show(to, HELD.tugs, beat, { puppy: posed(grips, MOUTH, "bowed") });
        }
        show(to, 1, beat, { puppy: posed(draws, MOUTH, "bowed"), lie, shut: Letters.LIP });
    });
}

// It takes a letter out of the bag: tugged out from under the lip to its
// jaws, and up with it, whole and the size it stays.
function takes(to) {
    const [dips] = DRAWN.lowers;
    const lain = to.now.lie;
    const outs = Array.from({ length: (Letters.UNDER - Letters.MEETS) / PUSH - 1 },
        (_, at) => lain.concat([Letters.UNDER - PUSH * (at + 1)]));
    tugs(to, outs, "takes");
    show(to, HELD.crouches, "takes",
        { lie: lain, shut: null, held: jaws(MOUTH, LOWERED[1]) });
    show(to, HELD.lowers[0], "takes",
        { puppy: posed(dips, MOUTH), held: jaws(MOUTH, LOWERED[0]) });
    // On its feet with it from its next drawing: no stand is held here.
    to.now.puppy = posed(DRAWN.carries[Trots.STOOD], MOUTH);
    to.now.held = jaws(MOUTH, CARRIED);
}

// It puts the letter in its jaws back in the bag: the taking, backwards,
// its head left down at the bag's mouth for what goes in next.
function tucks(to) {
    rises(to, "tucks");
    walks(to, MOUTH, "tucks");
    const [dips, down] = DRAWN.lowers;
    const lain = to.now.lie;
    show(to, HELD.lowers[0], "tucks",
        { puppy: posed(dips, MOUTH), held: jaws(MOUTH, LOWERED[0]) });
    show(to, HELD.lowers[0], "tucks",
        { puppy: posed(down, MOUTH), held: jaws(MOUTH, LOWERED[1]) });
    for (let out = Letters.MEETS + PUSH; out < Letters.UNDER; out += PUSH) {
        show(to, HELD.slides, "tucks",
            { held: null, lie: lain.concat([out]), shut: Letters.LIP });
    }
    show(to, HELD.slides, "tucks",
        { puppy: posed(down, MOUTH, "bowed"), lie: lain, shut: null });
}

// It lays the letter in its jaws on the pile: carries it to where it sets
// it down, lowers it and lets go, sinks back off it into its crouch and
// nudges it home, to her side where none lies and else under the pile's
// outer edge until a sliver of it shows.
function lays(to) {
    rises(to, "carries");
    const under = to.now.lie.length;
    const home = under === 0 ? Letters.FIRST : to.now.lie[under - 1] + Letters.FAN;
    const room = Math.max(1, Math.floor((CLEARS - home) / PUSH));
    const nudges = under === 0 ? PUSHES.first : Math.min(PUSHES.under, room);
    const stop = home + PUSH * (nudges - 1) + REACHES - BACKS;
    walks(to, stop, "carries");
    LOWERED.forEach((y, lower) => {
        show(to, HELD.lowers[lower], "lowers",
            { puppy: posed(DRAWN.lowers[lower], stop), held: jaws(stop, y) });
    });
    show(to, HELD.lets, "sets", { puppy: posed(DRAWN.stands, stop), held: null,
        lie: to.now.lie.concat([stop - JAWS]) });
    crouches(to, "crouches", BACKS);
    pushes(to, shoved(PUSH * nudges), under);
}
