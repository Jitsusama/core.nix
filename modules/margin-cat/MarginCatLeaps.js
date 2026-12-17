// How the margin's puppy goes after her in sight where her way climbs
// (Joel, 2026-12-16: "the puppy, when moving across windows, needs to
// jump like the kitty instead of disappearing and reappearing"): packed,
// it waits on its own top and watches her go, sat once the wait is long,
// since a dog that waits sits; and once she's whole on her new top it
// goes by the legs MarginCatHops.js found: a run along a top, a hop down
// or up beside a window's side, an arc to a window that floats, and the
// run to the bag's place beside her. It can't climb as she does, and it
// never leaves the screen to come back in. Imported as Leaps.
.pragma library
.import "MarginCatFollows.js" as Follows
.import "MarginCatHops.js" as Hops
.import "MarginCatLetters.js" as Letters
.import "MarginCatMail.js" as Mail
.import "MarginCatRests.js" as Rests
.import "MarginCatRounds.js" as Rounds
.import "MarginCatTrots.js" as Trots

// It sat with its bag on, or with a letter in its jaws too: sitting
// down, sat, and sat with its tail wagged. It sits tall before its
// pack, its head a little before where it was stood, and its place
// doesn't move. Its `jaws` in each are how many pixels further out
// before it and how many rows lower the letter is than as it stands
// (Mail.CARRIED), read off those drawings.
const SAT = {
    bag: { downs: "puppyPostingSittingDown", sits: "puppyPostingSat",
        wags: "puppyPostingSatWag" },
    both: { downs: "puppyBearingSittingDown", sits: "puppyBearingSat",
        wags: "puppyBearingSatWag" },
    jaws: { downs: [1, 2], sits: [2, 1], wags: [2, 1] }
};
// Its wait, in frames: stood a second and a half before it sits, a wag
// about every three seconds, which over a climb of ten seconds is a few
// and never a blink in the corner of his eye; no longer than half a
// minute planned, and in holds short enough that it's away within a
// tenth of a second of her landing.
const WAITS = { stands: 90, wags: 180, most: 1800, each: 6 };
// How long a fall or a spring is, in ms, before it's drawn as its drop
// from above is, its bag and tail trailing up, and gathered for longer;
// the frames it takes to come in on a top's end at the foot of a fall
// and to get out from under one as it springs; and the frames it's
// squat before a hop back off an end, so it reads as meant and no slip,
// and before a long spring, a beat longer than for a gap.
const LONG = 500;
const INS = 6;
const OUTS = 6;
const SQUATS = { backs: 6, springs: 10 };
// The rows each of a hop's drawings has clear over its ink, as
// Follows.LEAPS.clear has its jump's: under a screen's top with no room
// over its square each rises that far, its head never cut off: the
// fewest of each with its pack on and with a letter too, which
// tests/margin-cat-leaps.qml reads off the drawings.
const CLEAR = { gathers: 8, springs: 5, rises: Follows.LEAPS.clear,
    tucks: Follows.LEAPS.clear, reaches: Follows.LEAPS.clear, drops: 11, lands: 7 };

// How the ledge `stands` with the puppy on a top `up` its pixels over
// her ground: lifted that far, drawn past her top's end, the letter in
// its jaws as far up with it.
function raised(stands, up) {
    stands.puppy.lifted = up;
    stands.puppy.past = 1;
    if (stands.held !== null) {
        stands.held.y -= up;
    }
    return stands;
}

// A script's steps from `from` on as they stand on a top `up` over her
// ground: each was planned as on hers, and is raised to it once.
function lifts(to, from, up) {
    for (const step of to.steps.slice(from)) {
        raised(step.stands, up);
    }
}

// How far over her ground the top it stands on is, and the script goes
// on as if it stood on hers, so every gesture it has plays there.
function levels(to) {
    const up = to.now.puppy.lifted ?? 0;
    to.now.puppy = Object.assign({}, to.now.puppy, { lifted: 0 });
    if (to.now.held !== null) {
        to.now.held.y += up;
    }
    return up;
}

// Whether it's sat with its bag on, or on its way down to that.
function sat(puppy) {
    return [SAT.bag, SAT.both].some(drawn => [drawn.downs, drawn.sits, drawn.wags]
        .indexOf(puppy.pose) >= 0);
}

// It as it sits where it is the way it `faces`, `how` of SAT's
// drawings, the letter in its jaws where that drawing's jaws are.
function seated(to, how, faces) {
    const x = to.now.puppy.x;
    const bears = to.now.held !== null;
    const [fore, low] = SAT.jaws[how];
    return { puppy: Mail.posed((bears ? SAT.both : SAT.bag)[how], x, "laden", faces),
        held: bears ? Mail.jaws(x + faces * fore, Mail.CARRIED + low, faces) : null };
}

// It waits on its own top for her to be whole on hers, turned the way
// it `faces` as she went: one wag as she sets off, stood a second and a
// half, then sat, still but for a wag about every three seconds; and
// every hold after its turn is one the script may stop at, so it's away
// as she lands.
function waits(to, faces) {
    const up = levels(to);
    const begun = to.steps.length;
    if (!sat(to.now.puppy) && to.now.puppy.faces !== faces) {
        Rounds.about(to);
    }
    const calm = to.steps.length;
    const still = frames => {
        for (let more = frames; more > 0; more -= WAITS.each) {
            Mail.show(to, Math.min(more, WAITS.each), "follows", {});
        }
    };
    let left = WAITS.most;
    if (!sat(to.now.puppy)) {
        const stands = Rests.spread(to, WAITS.stands, 0);
        Rests.halts(to, "follows", {});
        still(stands - 2 * Mail.HELD.halts);
        Mail.show(to, Mail.HELD.eases, "follows", seated(to, "downs", faces));
        Mail.show(to, WAITS.each, "follows", seated(to, "sits", faces));
        left -= stands + Mail.HELD.eases + WAITS.each;
    }
    for (let nth = 1; left > 0; nth += 1) {
        const wags = Rests.spread(to, WAITS.wags, nth);
        left -= wags + 2 * Mail.HELD.halts;
        still(wags);
        Mail.show(to, Mail.HELD.halts, "follows", seated(to, "wags", faces));
        Mail.show(to, Mail.HELD.halts, "follows", seated(to, "sits", faces));
    }
    lifts(to, begun, up);
    raised(to.now, up);
    for (const step of to.steps.slice(calm)) {
        step.rest = true;
    }
}

// One hop's drawings, a frame each (Rounds.held), as `leg` says it
// (Hops.heads): squat, then up to its top and down as a thing thrown
// goes, and its landing. Beside a side it's out to its lane as it
// leaves, straight down or up there, and in on the top's end only once
// it's over that top, or in its last frames at the foot of a fall; an
// arc goes straight across. It rises in its jump's drawings, or in its
// squat where it backs off an end, is tucked about the top, and comes
// down reaching; a long fall is its drop from above, its bag and tail
// trailing up, landed with the bag settling, and a long spring is its
// spring, gathered a beat longer.
function hop(to, leg, bears) {
    const air = bears ? Rounds.ALOFT.both : Rounds.ALOFT.bag;
    const jump = bears ? Follows.JUMPS.both : Follows.JUMPS.bag;
    const off = leg.from;
    const on = leg.to;
    const ceiling = to.screen.top - Letters.SQUARE;
    const top = Math.max(off.up, on.up) + leg.rises;
    const pull = Follows.LEAPS.gravity;
    const ups = Math.sqrt((2 * (top - off.up)) / pull);
    const downs = Math.sqrt((2 * (top - on.up)) / pull);
    const frames = Math.max(Follows.LEAPS.frames, Math.round(60 * (ups + downs)));
    const falls = on.up < off.up;
    const far = { falls: 1000 * downs >= LONG, springs: !falls && 1000 * ups >= LONG };
    const time = count => (count / frames) * (ups + downs);
    const high = count => off.up + pull * (ups * time(count) - (time(count) * time(count)) / 2);
    // Out as it leaves and in as it lands, beside a side.
    const over = Array.from({ length: frames }, (_, nth) => nth)
        .filter(nth => time(nth + 1) >= ups || high(nth + 1) >= on.up + Hops.CLEAR)[0] ?? 0;
    let ins = falls ? INS : Math.max(INS, frames - over);
    let outs = falls ? Math.max(OUTS, Math.round(120 * ups)) : OUTS;
    if (outs + ins > frames) {
        outs = Math.floor(frames / 2);
        ins = frames - outs;
    }
    const across = count => (leg.hops === "arcs" ? off.x + ((on.x - off.x) * count) / frames
        : count <= outs ? off.x + ((leg.lane - off.x) * count) / outs
        : count > frames - ins ? leg.lane + ((on.x - leg.lane) * (count - frames + ins)) / ins
        : leg.lane);
    // Tucked about its top, for no longer than it rises or falls.
    const tuck = Math.min(0.1 * (ups + downs), ups / 2, downs / 2);
    const crouched = leg.hops === "backs" && falls;
    const part = at => {
        if (at < ups - tuck) {
            return crouched ? "gathers" : far.springs ? "springs" : "rises";
        }
        if (at < ups + tuck && !crouched) {
            return "tucks";
        }
        return !far.falls ? "reaches" : (at - ups) / downs < 0.6 ? "drops" : "lands";
    };
    const drawn = {
        gathers: { pose: air.gathers, jaws: air.jaws.gathers },
        springs: { pose: air.springs, jaws: air.jaws.springs },
        rises: { pose: jump.rises, jaws: jump.jaws.rises },
        tucks: { pose: jump.tucks, jaws: jump.jaws.tucks },
        reaches: { pose: jump.reaches, jaws: jump.jaws.reaches },
        drops: { pose: air.drops[0], jaws: air.jaws.drops?.[0] },
        lands: { pose: air.drops[1], jaws: air.jaws.drops?.[1] }
    };
    const stood = (count, pose, where) => Rounds.held(to, count,
        { pose, x: where.x, y: where.up, facing: -1, jaws: air.jaws[pose === air.lands
            ? "lands" : "gathers"] });
    const squat = Rests.spread(to, far.springs ? SQUATS.springs
        : leg.hops === "backs" ? SQUATS.backs : Mail.HELD.squats, 2);
    const flown = Array.from({ length: frames }, (_, nth) => {
        const name = part(time(nth + 0.5));
        const now = drawn[name];
        const arc = nth + 1 === frames ? on.up : Math.round(high(nth + 1));
        return Rounds.held(to, 1, { pose: now.pose, facing: -1, jaws: now.jaws,
            x: Math.round(across(nth + 1)),
            y: Math.min(arc, ceiling + CLEAR[name]) });
    });
    const settles = far.falls ? [Rounds.held(to, Rounds.AIRS.settles,
        { pose: air.settles, x: on.x, y: on.up, facing: -1 })] : [];
    return [stood(squat, air.gathers, off)].concat(flown,
        [stood(Rests.spread(to, Rounds.AIRS.lands, 1), air.lands, on)], settles);
}

// How many frames more a script's steps from `from` on must wait to
// keep off `her` (Follows.lacks): none where it's never within the
// bag's place and Follows.CLEAR of her on her own top as she walks, by
// what her plan said, and stops no sooner than Follows.BEAT after she
// sits. On another top or in the air it's not beside her.
function lacks(to, from, her) {
    let frames = 0;
    for (const step of to.steps.slice(from)) {
        const { puppy } = step.stands;
        for (const on of step.way ?? [{ ms: step.ms, x: puppy.x, y: puppy.lifted ?? 0 }]) {
            frames += on.ms / her.tick;
            const ahead = her.sits > 0 ? her.out * Math.max(0, 1 - frames / her.sits) : 0;
            if (Math.abs(on.y) < 0.5 && frames < her.sits
                && on.x - ahead < Mail.OVER + Follows.CLEAR) {
                return 4;
            }
        }
    }
    return Math.max(0, Math.ceil(her.sits + Follows.BEAT - frames));
}

// Sat with its bag on, it's up through the drawing it sat down by and
// stood a moment.
function rouses(to) {
    if (!sat(to.now.puppy)) {
        return;
    }
    const { x, faces } = to.now.puppy;
    Mail.show(to, Mail.HELD.eases, "follows", seated(to, "downs", faces));
    Rounds.stood(to, x, faces);
    Mail.show(to, Mail.HELD.stands, "follows", {});
}

// Stood or sat on another top than hers with no way to her from it, as
// where her mind changed while it waited, it goes after her by the air
// from where it stands: up from its seat, then its spring over the
// screen's top (Rounds.springs), in sight until it's whole over it.
function quits(to) {
    const up = levels(to);
    const begun = to.steps.length;
    const bears = to.now.held !== null;
    rouses(to);
    lifts(to, begun, up);
    const { x, faces } = to.now.puppy;
    const shim = { slow: to.slow,
        screen: Object.assign({}, to.screen, { top: to.screen.top - up }) };
    const steps = Rounds.springs(shim, { x, facing: faces }, bears)
        .map(step => Object.assign({}, step, { y: step.y + up }));
    to.steps.push({ ms: Trots.lasts(steps), beat: "goes", way: steps, bears, past: 1,
        stands: raised(Mail.copied(to.now), up), rest: false });
    Object.assign(to.now, { puppy: null, held: null, seen: to.now.seen + (bears ? 1 : 0) });
}

// Its legs played from where it stands, after watching her go `wait`
// frames more: up from its seat, each run turned to first where it
// faces the other way, with a jump over each gap (Follows.jumps), and
// at the end it's to turn at, turned to face the window; each hop
// (hop()); and on her top its run after her to the bag's place as on
// any top (Follows.runs), by where her plan has her as it lands.
function plays(to, chase, wait) {
    let up = levels(to);
    let mark = to.steps.length;
    const begun = mark;
    const bears = to.now.held !== null;
    const paced = Object.assign(Rounds.gaited(bears),
        { starts: true, stops: true, slowdown: to.slow });
    const flush = () => {
        lifts(to, mark, up);
        mark = to.steps.length;
    };
    const spent = () => to.steps.slice(begun).reduce((ms, step) => ms + step.ms, 0)
        / chase.tick;
    const trots = (out, gaps, hurries) => {
        const shim = { slow: to.slow, now: to.now,
            screen: Object.assign({}, to.screen, { top: to.screen.top - up }) };
        const steps = Follows.jumps(shim, Trots.way(to.now.puppy.x, out,
            Object.assign({ hurries }, paced)), gaps, bears)
            .map(step => Object.assign({}, step, { y: step.y + up }));
        if (steps.length > 0) {
            Rounds.stood(to, out, steps[0].facing);
            to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears, past: 1,
                stands: Mail.copied(to.now), rest: false });
        }
    };
    const faced = way => {
        if (to.now.puppy.faces !== way) {
            Rounds.about(to);
        }
    };
    rouses(to);
    Follows.watches(to, wait);
    for (const leg of chase.legs) {
        if (leg.hops) {
            flush();
            const steps = hop(to, leg, bears);
            Rounds.stood(to, leg.to.x, -1);
            up = leg.to.up;
            to.steps.push({ ms: Trots.lasts(steps), beat: "follows", way: steps, bears, past: 1,
                stands: Mail.copied(to.now), rest: false });
            continue;
        }
        const from = to.now.puppy.x;
        if (leg === chase.legs[chase.legs.length - 1]) {
            flush();
            const left = Math.max(0, chase.her.sits - spent());
            Follows.runs(to, { gaps: leg.gaps, pace: chase.her.pace, left: left * chase.tick,
                her: chase.her.sits > 0 ? (chase.her.out * left) / chase.her.sits : 0 });
            mark = to.steps.length;
            return;
        }
        const hurries = { out: 0, back: 0, pace: chase.her.pace };
        if (leg.turns) {
            // Out to the end, less the turn's own step, and about there.
            if (from < leg.runs - Mail.TURNS) {
                faced(1);
                trots(leg.runs - Mail.TURNS, [], hurries);
            }
            faced(-1);
            // Stood a moment facing the window, so its turn is over
            // before it squats.
            Mail.show(to, Mail.HELD.stands, "follows", {});
        } else if (leg.runs !== from) {
            faced(leg.runs > from ? 1 : -1);
        }
        if (to.now.puppy.x !== leg.runs) {
            trots(leg.runs, leg.gaps, hurries);
        }
    }
}

// Packed and stood or sat with its bag on, it goes after her by its
// `chase`'s `legs` (plays()), to the bag's place by her seat, where it
// halts, its hail, and the script may stop. The `chase` says how far out
// `her` middle is now, the ms `left` till she sits and her `pace`, as
// Follows.runs takes them: it watches her go and sets off so that it's
// never nearer her than the bag's place on her top and never there
// before her (lacks()).
function goes(to, chase) {
    const tick = Trots.TICK * to.slow;
    const told = { legs: chase.legs, tick,
        her: { tick, out: chase.her, pace: chase.pace ?? Trots.STEP,
            sits: Math.max(0, chase.left / tick) } };
    let wait = 0;
    for (let more = 1; more > 0 && wait <= told.her.sits + Follows.BEAT; wait += more) {
        const trial = Object.assign({}, to, { steps: [], now: Mail.copied(to.now) });
        plays(trial, told, wait);
        more = lacks(trial, 0, told.her);
    }
    plays(to, told, wait);
    to.steps[to.steps.length - 1].rest = true;
}
