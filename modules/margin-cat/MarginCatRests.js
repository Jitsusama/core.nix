// The margin's puppy at rest (Joel, 2026-12-15: "i want more attention on
// the dog", "he just starees at me"; and 2026-12-16: "he still needs a lot
// of refinement"): sat beside the pile for nearly all of every hour he
// looks at it, it's never a statue and never busy. It blinks and
// breathes at uneven times, the same sat up holding a letter out; now
// and then it does something larger at ease, a wag, a look up
// at her, a scratch, a lie down; its head goes after her as she plays in
// sight of it; and where it stops on its feet beside her it hails her
// with its tail. The fixed times of its round get a little spread from
// here too, so no two waits are alike. MarginCatPosts.js plans its round
// and MarginCatLedge.qml plays this: one thing for each rest, and no
// frame drawn between two. Imported as Rests.
.pragma library
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatTrots.js" as Trots

// How long it rests between two things it does as it sits, in ms at the
// theme's pace, from the least to the most: never still for more than a
// few seconds, and never so busy it draws his eye from his work. The
// view plays none while she sleeps or is kept still (MarginCatLedge.qml).
const RESTS = { least: 2500, most: 6000 };

// What it does of its own as it sits, each with the roll its share of
// them ends under. At ease, most are small: a blink, an ear's twitch,
// two blinks, and a breath, one rest in five, which at this size is a
// sigh and is never regular; then a wag, a look up at her, a scratch
// behind its ear, and lying down with its chin on its paws. Holding a
// letter out it does the small ones, so it's never the stare, and wags
// about once in half a minute, no more, since a letter held out must
// not nag; the letter stays out. None has it square on to him.
const EASES = {
    sat: [["blinks", 0.32], ["flicks", 0.44], ["winks", 0.54], ["breathes", 0.74],
        ["wags", 0.8], ["looks", 0.88], ["scratches", 0.94], ["lies", 1]],
    offering: [["blinks", 0.44], ["flicks", 0.56], ["winks", 0.66], ["breathes", 0.88],
        ["wags", 1]]
};
// The small ones, which it does whichever way it's turned, and which
// are all it does next after a larger one, so no two of those come back
// to back and it's mostly still with small life in it: his eye is on
// his work beside it. Its doze as it lies is small too.
const SMALL = ["blinks", "flicks", "winks", "breathes", "dozes"];
// How many strokes a scratch is. A dog that lies down stays down: how
// long it lies on at the least, in ms at the theme's pace, and from
// which roll a rest after that has it up, one in six, so it's mostly
// down for half a minute to a minute; what wants it has it up at once.
// And how long after a wag it wags no more with a letter out, since two
// wags ten seconds apart are a nag.
const STROKES = 3;
const LIES = { least: 25000, ends: 5 / 6 };
const WAGS = 25000;

// Its sit with its lids half down and shut, its chest and head a row
// up on a breath in, and an ear lifted at its root; and lying, its
// lids half down and shut in a doze, as the theme names them. Its
// slide between its sit and lying is Mail's, which gets it up by it.
const DRAWN = {
    lids: "puppyOfferingLidded",
    shuts: "puppyOfferingShut",
    breathes: "puppyOfferingBreath",
    flicks: "puppyOfferingFlicked",
    dozes: ["puppyLyingLidded", "puppyLyingShut"]
};

// How many frames each is held: a blink's lids and its shut, and the
// gap before a second; a breath in, from its least by as much more as a
// roll says, which is a rest of its own with no frame drawn (rests());
// its head's turn after her, held that long before it may turn again;
// an ear's twitch, up, and one time in three down and up again; its
// lids half down as a doze comes on and as it stirs of its own, each
// a rest of its own as a breath is, since lids that droop in a
// blink's time are a blink; and its lids and its open eyes as it's
// called from a doze.
const HELD = { lids: 8, shuts: 8, opens: 9, breath: [40, 20], heeds: 6, flicks: [8, 8, 8],
    droops: [48, 24], stirs: [24, 12], wakes: 8 };
const TWICE = 1 / 3;

// How far over her ground she must be for it to look up at her and how
// far before it looks down again, and how far past its middle for it to
// turn about on its seat after her and how far back before it turns to
// the pile again, in its pixels: the gap between each pair keeps it
// from nodding as she hovers at one.
const HEEDS = { up: 20, down: 8, past: 24, back: 8 };
// The ways it's turned, in the order it goes through them.
const TURNED = ["up", "", "round"];

// What each of a roll's shares is multiplied by for one of its own, and
// how wide a fixed time's spread is, as a share of it.
const SHARES = [53, 97, 151, 211, 269];
const SPREAD = 0.2;

// How long it rests before the next thing it does as it `stands`, by a
// `roll` in [0, 1), in ms at the theme's `slowdown`: a breath in is
// held for its own short while, and let out as its next; and `calm`
// after a larger thing, its rest is from the longer half.
function rests(roll, slowdown, stands, calm) {
    const { pose, wakes: stirring } = stands?.puppy ?? {};
    const held = pose === DRAWN.breathes ? HELD.breath
        : pose !== DRAWN.dozes[0] ? null : stirring ? HELD.stirs : HELD.droops;
    const ms = held === null
        ? RESTS.least + (calm ? (1 + roll) / 2 : roll) * (RESTS.most - RESTS.least)
        : (held[0] + roll * held[1]) * Trots.TICK;
    return ms * (slowdown ?? 1);
}

// Whether a `showing` of its own (Posts.idles) is one of the larger
// things, after which it's calm for a rest (EASES).
function large(showing) {
    return SMALL.indexOf(showing.steps[0].beat) < 0;
}

// A roll of its own in [0, 1) from `roll`, the `nth` such.
function shared(roll, nth) {
    return (roll * SHARES[nth % SHARES.length]) % 1;
}

// A fixed time of `frames`, the `nth` in a script, spread a little by
// the script's roll so no two of its waits are alike; as it is where the
// script has none, which the cases plan by.
function spread(to, frames, nth) {
    if (to.roll === undefined || to.roll === null) {
        return frames;
    }
    const by = Math.max(1, frames * SPREAD) * (2 * shared(to.roll, nth) - 1);
    return frames + Math.round(by);
}

// The puppy where it sits, in `pose`, turned as it is.
function seated(to, pose) {
    return { puppy: Object.assign({}, to.now.puppy, { pose }) };
}

// A blink, so many `times`: shut at once and open through its lids half
// down, as an eye shuts quicker than it opens; each drawing is held as long
// as hers in place (Joel, 2026-12-17: "way less care and attention than the
// kitty in so many ways, timing"), so there are two and not three.
function blinks(to, times) {
    const open = to.now.puppy.pose;
    for (let time = 0; time < times; time += 1) {
        Mail.show(to, HELD.shuts, "blinks", seated(to, DRAWN.shuts));
        Mail.show(to, HELD.lids, "blinks", seated(to, DRAWN.lids));
        Mail.show(to, time + 1 < times ? HELD.opens : 1, "blinks", seated(to, open));
        leaves(to, time + 1 < times);
    }
}

// The drawing just added is one it `may` leave at any frame for its
// showing's last, where she sets off as it's played (Posts.cut): its
// sit between two blinks or two twitches, its look up at her, its hind
// leg raised, its lie. Her setting off waited on its whole idle, up to
// 80 frames of a look, and it packed 0.8 s late one time in four
// (E6N55C, 2026-12-18).
function leaves(to, may) {
    if (may) {
        to.steps[to.steps.length - 1].lets = true;
    }
}

// A breath in, or out where it's in: its head and chest a row up, and
// the letter in its jaws with them, which moves only as its nose does.
// It's one drawing each way and the rest between them is the view's
// (rests()), so a breath held clocks two frames and not fifty.
function breathes(to) {
    const held = to.now.held;
    const out = to.now.puppy.pose === DRAWN.breathes;
    Mail.show(to, 1, "breathes", Object.assign(
        seated(to, out ? Mail.DRAWN.sits : DRAWN.breathes),
        { held: held === null ? null : Object.assign({}, held, { y: held.y + (out ? 1 : -1) }) }));
}

// A wag where it sits, so many `times` out and back.
function wags(to, times) {
    const { x, set } = to.now.puppy;
    for (let time = 0; time < times; time += 1) {
        Mail.show(to, Mail.HELD.wags[0], "wags", { puppy: Mail.posed(Mail.DRAWN.wags, x, set) });
        Mail.show(to, Mail.HELD.wags[1], "wags", { puppy: Mail.posed(Mail.DRAWN.sits, x, set) });
        to.steps[to.steps.length - 1].rest = time + 1 < times;
    }
}

// An ear's twitch where it sits, as a dog's goes at a sound: up at its
// root and back, and `twice` down and up again for less, since an ear
// doesn't always go twice.
function flicks(to, twice) {
    const open = to.now.puppy.pose;
    for (const [nth, frames] of HELD.flicks.slice(0, twice ? 3 : 1).entries()) {
        Mail.show(to, frames, "flicks", seated(to, nth === 1 ? open : DRAWN.flicks));
        leaves(to, nth === 1);
    }
    Mail.show(to, 1, "flicks", seated(to, open));
}

// It lies down from its seat as a dog does, never standing for it: its
// fore paws slide out under its head, its chest comes down, and its
// chin is on its paws.
function lies(to) {
    for (const [nth, pose] of Mail.DRAWN.sinks.entries()) {
        Mail.show(to, Mail.HELD.sinks[nth], "lies", { puppy: Mail.posed(pose, Mail.SINKS[nth]) });
    }
    Mail.show(to, Mail.HELD.sits, "lies",
        { puppy: Mail.posed(Mail.DRAWN.lies, Mail.LIES, "lying") });
    leaves(to, true);
}

// It lying in `pose`, its eyes open, half shut or shut.
function lain(pose) {
    return { puppy: Mail.posed(pose, Mail.LIES, "lying") };
}

// Dozing, its eyes open before anything else it's called to, on a
// `beat`: at once, as one woken is.
function wakes(to, beat) {
    if (DRAWN.dozes.indexOf(to.now.puppy?.pose) >= 0) {
        Mail.show(to, HELD.wakes, beat, lain(DRAWN.dozes[0]));
        Mail.show(to, HELD.wakes, beat, lain(Mail.DRAWN.lies));
    }
}

// What it does next as it lies, one drawing at each of its rests: its
// lids half down as a doze comes on, held a rest of their own
// (rests()), and shut, the drawing kept; and by a `roll` once it has
// lain long enough (rouses()), its lids half up as it stirs, held so,
// then its eyes open and it's up through its slide the other way
// about and sat again.
function dozes(to, roll, at) {
    const { pose, wakes: stirring } = to.now.puppy;
    const [lids, shut] = DRAWN.dozes;
    if (pose === Mail.DRAWN.lies) {
        Mail.show(to, 1, "dozes", lain(lids));
    } else if (pose === lids && !stirring) {
        Mail.show(to, 1, "dozes", lain(shut));
    } else if (pose === shut && rouses(to, roll, at)) {
        Mail.show(to, 1, "dozes", { puppy: Object.assign(lain(lids).puppy, { wakes: true }) });
    } else if (pose === lids) {
        Mail.show(to, HELD.wakes, "sits", lain(Mail.DRAWN.lies));
        for (const nth of [1, 0]) {
            Mail.show(to, Mail.HELD.sinks[1 - nth], "sits",
                { puppy: Mail.posed(Mail.DRAWN.sinks[nth], Mail.SINKS[nth]) });
        }
        Mail.show(to, Mail.HELD.wags[1], "sits",
            { puppy: Mail.posed(Mail.DRAWN.sits, Letters.SEAT, "sat") });
    }
}

// A scratch behind its ear: its hind leg up, three strokes, and down.
function scratches(to) {
    const { x, set } = to.now.puppy;
    const sat = pose => ({ puppy: Mail.posed(pose, x, set) });
    const [raised, stroke] = Mail.HELD.scratches;
    Mail.show(to, raised, "scratches", sat(Mail.DRAWN.scratches[0]));
    leaves(to, true);
    for (let strokes = 0; strokes < STROKES; strokes += 1) {
        Mail.show(to, stroke, "scratches", sat(Mail.DRAWN.scratches[1]));
        Mail.show(to, stroke, "scratches", sat(Mail.DRAWN.scratches[0]));
        leaves(to, true);
    }
    Mail.show(to, Mail.HELD.wags[1], "scratches", sat(Mail.DRAWN.sits));
}

// Whether, lain down, it's up at a rest with this `roll`: `at.since` ms
// after it lay down, which is the last larger thing it did, as the view
// counts them, and never where that isn't said.
function rouses(to, roll, at) {
    return (at.since ?? 0) >= LIES.least * to.slow && roll >= LIES.ends;
}

// What a `roll` gives it to do where it sits, at ease or holding a letter
// out (EASES), all but its lying down done on its seat. Turned about
// after her, or `at.calm` after a larger thing, it does only the small
// ones, as it does with a letter out until WAGS after its last wag
// (`at.since` ms ago, long ago where that isn't said), and looking up at
// her none. Where her top ends short of its hind paw or its rump, it
// looks up at her and neither scratches nor lies down.
function eases(to, roll, at) {
    const { x, set, minds, pose } = to.now.puppy;
    if (minds === "up") {
        return;
    }
    if (pose === DRAWN.breathes) {
        breathes(to);
        return;
    }
    const table = EASES[set];
    const [rolled] = table.find(([, under]) => roll < under) ?? table[0];
    const nags = set === "offering" && (at.since ?? WAGS * to.slow) < WAGS * to.slow;
    const small = at.calm || nags || minds === "round";
    const ease = small && SMALL.indexOf(rolled) < 0 ? "blinks" : rolled;
    if (ease === "blinks" || ease === "winks") {
        blinks(to, ease === "winks" ? 2 : 1);
    } else if (ease === "flicks") {
        flicks(to, shared(roll, 1) < TWICE);
    } else if (ease === "breathes") {
        breathes(to);
    } else if (ease === "wags") {
        wags(to, 2);
    } else if (ease === "scratches" && to.ends > x + Mail.OUT.scratches) {
        scratches(to);
    } else if (ease === "lies" && to.ends > Mail.LIES + Mail.OUT.lies) {
        lies(to);
    } else {
        Mail.show(to, Mail.HELD.looks, "looks", seated(to, Mail.DRAWN.looks));
        leaves(to, true);
        Mail.show(to, Mail.HELD.wags[1], "looks", seated(to, Mail.DRAWN.sits));
    }
}

// Which way it's turned after her as it sits at ease, `puppy` as it's
// turned now and `her` middle so far `out` from her seat's on the pile's
// side and so far `up` over her ground, in its pixels: "up" at her as
// she hops or leaps, "round" on its seat after her where she's gone past
// it, "" to her seat and the pile; null where it isn't sat at ease.
function heeds(puppy, her) {
    if (puppy?.set !== "sat") {
        return null;
    }
    const was = puppy.minds ?? "";
    const past = her.out - (puppy.x + Letters.SQUARE / 2);
    if (past > (was === "round" ? -HEEDS.back : HEEDS.past)) {
        return "round";
    }
    return her.up >= (was === "up" ? HEEDS.down : HEEDS.up) ? "up" : "";
}

// Its head goes after her from how it sits to `turned` (heeds()), as a
// showing (Posts.shows): up at her and down in the one drawing, and about
// on its seat through the drawing that has it square on, which is never
// held, to sit side on the other way. It keeps how it's turned, so
// what's planned next is planned once it's turned back to the pile.
function turns(from, turned, at) {
    const to = Mail.script(from, at);
    const { x } = to.now.puppy;
    const end = TURNED.indexOf(turned);
    for (let now = TURNED.indexOf(to.now.puppy.minds ?? ""); now !== end;) {
        const next = now + Math.sign(end - now);
        if (TURNED[now] === "round" || TURNED[next] === "round") {
            Mail.show(to, Mail.HELD.turns, "heeds",
                { puppy: Mail.posed(Mail.DRAWN.turned, x, "sat") });
        }
        const sat = Mail.posed(TURNED[next] === "up" ? Mail.DRAWN.looks : Mail.DRAWN.sits, x, "sat",
            TURNED[next] === "round" ? 1 : -1);
        Mail.show(to, HELD.heeds, "heeds",
            { puppy: TURNED[next] === "" ? sat : Object.assign(sat, { minds: TURNED[next] }) });
        now = next;
    }
    if (to.steps.length > 0) {
        to.steps[to.steps.length - 1].rest = true;
    }
    const ends = to.steps.reduce((ms, step) => ms + step.ms, 0);
    return { steps: to.steps, ends, done: Mail.copied(to.now) };
}

// Where it has stopped on its feet beside her, its hail: one drawing of
// its tail the other way and back, stood with nothing in its jaws, or
// with its bag on, and a letter too. It's kept for her (Joel, 2026-12-16:
// "he still needs a lot of refinement": at every stop it was a tic), and
// for its wait as it watches her go. With a letter and no bag it has
// none, since what it does next with the letter begins at once.
function halts(to, beat, sets) {
    const { x, faces, set } = to.now.puppy;
    const laden = set === "laden";
    if (to.now.held !== null && !laden) {
        return;
    }
    const pose = laden ? (to.now.held === null ? Mail.DRAWN.halts.bag : Mail.DRAWN.halts.both)
        : Mail.DRAWN.halts.none;
    const still = to.now.puppy.pose;
    Mail.show(to, Mail.HELD.halts, beat, { puppy: Mail.posed(pose, x, set, faces) });
    Mail.show(to, Mail.HELD.halts, beat,
        Object.assign({ puppy: Mail.posed(still, x, set, faces) }, sets));
}

// The fewest steps, one or more and `most` at the most, at which `passes`
// holds, taken to hold at `most` and at every step after the first it
// holds at: found by halving, so a long wait costs a few askings and not
// one a step.
function fewest(passes, most) {
    let [fails, holds] = [0, most];
    while (holds - fails > 1) {
        const half = Math.floor((fails + holds) / 2);
        [fails, holds] = passes(half) ? [fails, half] : [half, holds];
    }
    return holds;
}

// How much of a plan is made in one turn of the shell's main thread, which hears
// Joel's keys: sixty hundreds of pixels of way (costs()), some 15 ms in a lab VM
// (E6N55C, 2026-12-18: "no one stretch of his planning over a frame"; a slow walk of
// hers took a tenth of a second whole, a way round a stack more). A plan cut short
// is thrown LATER and made on a frame on from what it keeps, for her as she was at
// its first turn while that's no older than STALE ms.
const ROOM = 60;
const STALE = 500;
const LATER = { later: true };

// What a way from so far out costs a plan's turn: one for each hundred pixels begun.
function costs(from) {
    return 1 + Math.floor(from / 100);
}

// What a plan keeps from turn to turn: what it `made`, by name, and its `room` left.
function plans(room) {
    return { made: {}, room };
}

// What a plan `holds` under `name`: made now where it isn't kept yet and there's room
// for its `cost` (a way's, costs()); LATER is thrown where there isn't.
function kept(holds, name, make, cost) {
    if (!(name in holds.made)) {
        if (holds.room < cost) {
            throw LATER;
        }
        holds.room -= cost;
        holds.made[name] = make();
    }
    return holds.made[name];
}

// What a turn at `now`, in ms, plans with for what the ledge `wants` and her `chase`:
// what the turn before `held` where it was cut short on the same want, her chase as
// it was then and all it made, with a turn's room again; else anew. Made over the
// turns it takes, a plan is for her as she was at its first, so it's shown that much
// behind her, never ahead: a frame for most, a third of a second for the longest.
function slices(held, wants, chase, now) {
    const same = held !== null && held.wants === wants && now - held.at < STALE;
    const sliced = same ? held : { wants, chase, at: now, memo: plans(ROOM), cuts: -1 };
    sliced.memo.room = ROOM;
    sliced.cuts += 1;
    return sliced;
}

// It stands with its bag on and watches her go, `frames` long, its tail
// wagging now and then so it's never a dead hold (halts()), LOOKS frames
// stood between the wags of a long wait.
const LOOKS = 24;
function watches(to, frames) {
    let left = frames;
    while (left > 0) {
        const wag = 2 * Mail.HELD.halts;
        const still = left >= LOOKS + wag ? LOOKS : left;
        Mail.show(to, still, "follows", {});
        left -= still;
        if (left >= wag) {
            halts(to, "follows", {});
            left -= wag;
        }
    }
}
