// The margin's puppy on its feet along the cat's ledge (MarginCatMail.js lays its
// script with these): a short trot beside the pile, each drawing a step, and its way
// in from the end of her window's top and back out to it. Joel, 2026-12-15, of the
// puppy that rose from behind the windows' edge where the cat sat: "i hate how he
// just appears when the kitty picks a spot", so it comes along the ledge and goes
// along it, and of the page that showed it coming (2026-12-14): "we also need to make
// sure animation speeds feel right, transitions between frames are smooth." Its way
// is read a frame at a time (read()), so a way that follows the cat's own route can
// take this one's place behind the same read. Imported as Trots.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatPuppy.js" as Puppy
.import "MarginCatRuns.js" as Runs

// One clock for the ledge: a display's frame, sixty to the second, in ms. Every drawing
// is held a whole number of them, so none shows a frame short one pass and long the next.
const TICK = 1000 / 60;
// A step beside the pile, as the page he saw stepped it: two of the drawing's pixels a
// drawing, each held four frames. Nothing there moves further between two drawings.
const STEP = 2;
const HOLDS = 4;
// The frames each is held as it hurries after her (near()): no stride's drawing is shown
// under 50 ms, as none of hers is (E6N55C, 2026-12-18); or, PACES, it goes a pixel a frame.
const BRISK = 3;
const PACES = 1;
// A trot's eight drawings, and the two a stop and a start count from: it stops in the
// stride before the one its stand takes the place of (Puppy.STOOD), and sets off in the next.
const STRIDES = Puppy.TROTS.length;
const STOOD = Puppy.TROTS.indexOf(Puppy.STOOD);
const ARRIVES = (STOOD + STRIDES - 1) % STRIDES;
const LEAVES = (STOOD + 1) % STRIDES;
// Its way in and out, in drawing pixels: the last NEAR of it stepped as beside the
// pile, the EASE before that at the cat's amble, a pixel a frame, and before that, to
// FAR from where it stops, at the gait its visit at play has (Puppy.trot), her amble or,
// on a long way, her trot, two pixels a frame. Hurrying after her, no pile where it
// stops, it's at its trot to BRAKES of there (E6N55C, 2026-12-18: the pile's bands
// with no pile lying "reads as wading"). Her trot would take a quarter of a minute
// from the end of the widest top, with no letter shown until it's in: so
// what's further off than FAR it covers at her chase's pace (Runs.PACE), four pixels a
// frame, its trot's drawings turning by the clock as her gallop's do, slowing over
// SLOWS to its trot. Nothing moves over two pixels a frame within FAR of the pile.
// A window across his monitor, 3,840 finer pixels, would keep him eleven seconds at
// that. So past FURTHER it bolts, six pixels a frame over QUICKENS, and
// on a long way races past that at eight, 480 a second and 24 pixels a drawing, its
// fastest over the ground (E6N55C, 2026-12-18; at ten its drawings turned too slowly
// for the ground under them, Joel, 2026-12-17: "way less care and attention than the
// kitty in so many ways, timing, sizing, animation quality"; and at six all the way
// it was no dog that races, Joel, 2026-12-16: "the puppy is not racing across the
// screen"). A bound flies at its own pace, FLIES, pushed off into and eased out of. At
// those paces it gallops (galloped()), in the theme's four drawings of it with its bag on.
const NEAR = 12;
const EASE = 16;
const BRAKES = 4;
const FAR = 240;
const SLOWS = 24;
const FURTHER = 480;
const QUICKENS = 42;
const RUNS = Math.round((Runs.PACE * MarginCat.FINE * TICK) / Runs.MS);
const BOLTS = 6;
const RACES = 8;
const FLIES = 10;
// Her walk's pace in its pixels a frame, each `pixel` that many of the screen's: two
// on his laptop's own screen and three on his desk's, where a pixel of its is two
// thirds of one (Joel, 2026-12-15: "follow after the kitty"). It trails her at that,
// never under its own trot nor over the pace next above it.
function hers(pixel) {
    const walks = (Runs.PACE * TICK) / Runs.MS / pixel;
    return Math.max(STEP, Math.min((RUNS + STEP) / 2, Math.floor(walks + 1e-6)));
}
const TURNS = Math.round(Runs.EACH / TICK);
// How far from a stand it's at its gallop at the nearest where it `hurries` after her
// with the pile in its bag (Joel, 2026-12-16: "the puppy, when moving across windows,
// needs to jump like the kitty instead of disappearing and reappearing"): FAR is for
// a pile that lies there, and none does as it runs after her.
const HURRIES = 64;

// The steps of a short trot from `from` to `to`, where its drawing begins along the
// ledge in drawing pixels: each { x, stride, frames }, the stride one of the trot's
// eight by its place in them. Where it `starts` from a stand its first two steps are a
// pixel and not two, and where it `stops` its last two, a shorter step on the same
// clock; an odd pixel is one more short step as it sets off. `backing`, it steps away
// from where it faces, the same strides in the other order. It stops in ARRIVES, or
// backing in LEAVES; going on, it strides from `first`. `brisk`, it hurries after her
// (Joel, 2026-12-15: "follow after the kitty when I move windows"): the same steps,
// each drawing held three frames and its first and last four, so it sets off and
// stops a little slower than it goes; or, `brisk` as PACES, each step between those four
// pixels, one a frame in the one drawing: half her walk's pace, as its trot further off.
function near(from, to, how) {
    const along = to > from ? 1 : -1;
    const span = Math.abs(to - from);
    const head = how.starts ? [1, 1] : [];
    const tail = how.stops ? [1, 1] : [];
    const short = head.length + tail.length;
    const paced = how.brisk === PACES;
    const unit = paced ? 2 * STEP : STEP;
    let sizes = [];
    if (span <= short) {
        sizes = Array.from({ length: span }, () => 1);
    } else {
        const odd = (span - short) % unit;
        const whole = Array.from({ length: (span - short - odd) / unit }, () => unit);
        sizes = head.concat(odd ? [paced ? odd : 1] : [], whole, tail);
    }
    const turn = how.backing ? -1 : 1;
    const last = how.backing ? LEAVES : ARRIVES;
    const first = how.stops ? last - turn * (sizes.length - 1)
        : how.first ?? (how.backing ? ARRIVES : LEAVES);
    let x = from;
    return sizes.reduce((steps, size, step) => {
        const edge = step === 0 || step === sizes.length - 1;
        const held = how.brisk ? (edge ? BRISK + 1 : BRISK) : HOLDS;
        // A pixel a frame, its last of them as long as leaves the drawing held whole.
        const frames = Array.from({ length: paced ? size : 1 }, (_, nth) =>
            (!paced ? held : nth < size - 1 ? 1 : Math.max(1, held - size + 1)));
        return steps.concat(frames.map(each => {
            x += along * (paced ? 1 : size);
            return { x, stride: wrapped(first + turn * step), frames: each };
        }));
    }, []);
}

// A stride's place in the trot's eight, whatever it's counted to.
function wrapped(stride) {
    return ((stride % STRIDES) + STRIDES) % STRIDES;
}

// How far from a stand each of its paces goes, the last without end, where it's at
// its gallop from `runs` off; and which of them it has that far `off` one. Told the
// ground it has `within` which to be at its bolt, as her top's end is where it bounds off
// or lands, its run is so much the shorter: it neither surges off nor brakes on it.
function banded(runs, within) {
    const run = Math.max(0, Math.min(FURTHER - FAR - SLOWS,
        (within ?? Number.POSITIVE_INFINITY) - runs - SLOWS - QUICKENS));
    return [NEAR + EASE, runs, runs + SLOWS, runs + SLOWS + run,
        runs + SLOWS + run + QUICKENS];
}
function band(off, reach) {
    return (off >= reach[0]) + (off >= reach[1]) + (off >= reach[2]) + (off >= reach[3])
        + (off >= reach[4]);
}

// A drawing's place in its gallop's four (Joel, 2026-12-15: "follow after the kitty";
// the theme draws it pushing off its hind legs, stretched out, landing on its fore legs
// and gathered): it sets off in the first, whatever its trot's stride, and slows from the last.
const GALLOPS = 4;
function galloped(drawing) {
    return ((drawing % GALLOPS) + GALLOPS) % GALLOPS;
}

// The steps of its way from `from` to `to`, far along the ledge, as near() gives them,
// `how` said: coming to a stop where it `stops`, or where it `rounds` into a turn there
// that carries it the rest, at its trot to the last; else setting off from a stand, or out
// of the turn it has just `turned` through a step, at its trot from the first. The far part is a
// frame a step, a pixel or two each, its drawing the next stride each few pixels it
// covers, as its visit at play is drawn. Its gait is the one for the ground it trots
// `over`, this way's unless said: half a way goes at the whole way's. Where it
// `hurries` it gallops from that near the stand at this end, and at none of its paces
// past `hurries.most`, the one the other half of its way has where the two meet; its
// steps beside the stand are the brisk ones (near()); and its trot is `hurries.pace`
// pixels a frame, hers, its drawings turning by the ground so no foot skates. Its
// run and its bolt are as fast to the eye on every `glass`, as her walk is (hers()):
// that many times RUNS and BOLTS, one and a half where a pixel of its is two thirds
// of one of the screen's, its drawings turning by the clock there as ever.
function far(from, to, how) {
    const { stops, over, hurries } = how;
    const run = Math.round(RUNS * (how.glass ?? 1));
    const bolt = Math.round(BOLTS * (how.glass ?? 1));
    const along = to > from ? 1 : -1;
    const span = Math.abs(to - from);
    const close = Math.min(span, hurries ? BRAKES : NEAR);
    const trotted = over ?? Math.max(0, Math.min(span, FAR) - NEAR - EASE);
    const gait = Puppy.trot(trotted / MarginCat.FINE);
    const fast = hurries?.pace
        ?? (gait.ms > 0 ? Math.max(1, Math.round((trotted / gait.ms) * TICK)) : 1);
    // Each pace from the pile out: how far from where it stops the pace goes `to`,
    // a frame's ground at it, and the ground a drawing covers at it.
    const clocked = frame => ({ frame, drawing: frame * TURNS });
    const runs = hurries?.from ?? FAR;
    const reach = [hurries ? close : NEAR + EASE].concat(banded(runs, hurries?.within).slice(1));
    const paces = [
        { frame: 1, drawing: 2 * STEP },
        { frame: fast, drawing: gait.stride * MarginCat.FINE },
        clocked(Math.round((run + STEP * (how.glass ?? 1)) / 2)),
        clocked(run),
        clocked(bolt),
        clocked(Math.round(RACES * (how.glass ?? 1)))
    ].slice(0, 1 + (hurries?.most ?? reach.length)).map((pace, at, all) =>
        Object.assign({ to: at < all.length - 1 ? reach[at] : span }, pace));
    // The ground covered frame by frame from the near end out, each with how many
    // drawings off the near end's it is, whichever way it's then walked. A drawing's
    // share of ground is carried from one pace into the next, so none is held longer
    // where two paces meet, and the one cut short is the furthest off. Past FAR it
    // gallops: each drawing begun there is one of its gallop's, counted from the first
    // (`gallop`), and one of its trot's begun short of FAR is shown out. Short of its
    // bolt that's its `canter`, the same count in the drawings the theme has for the
    // easier run (E6N55C, 2026-12-18: "the canter at 3 to 5, the gallop at 6"): a
    // drawing with no frame of its at the bolt.
    const ground = [];
    const bolted = [];
    let drawings = 0;
    let share = 0;
    let gone = close;
    let gallops = null;
    for (const pace of paces) {
        const till = Math.min(span, pace.to);
        while (gone < till) {
            // Hurrying, a pace's last frame runs on into the next one's ground, so
            // none is a short frame's check where two paces meet.
            const size = Math.min(pace.frame, (hurries ? span : till) - gone);
            if (gallops === null && paces.length > 2 && gone >= runs) {
                gallops = share > 1e-9 ? drawings + 1 : drawings;
            }
            const gallop = gallops !== null && drawings >= gallops ? drawings - gallops : null;
            ground.push({ size, drawings, gallop });
            bolted[drawings] = bolted[drawings] || pace.frame >= bolt;
            gone += size;
            share += size / pace.drawing;
            if (share > 1 - 1e-9) {
                drawings += 1;
                share -= 1;
            }
        }
    }
    const steps = [];
    if (stops) {
        const beside = near(to - along * close, to,
            { stops: !how.rounds, brisk: Boolean(hurries) });
        const joins = (beside[0]?.stride ?? ARRIVES) - 1;
        let x = from;
        for (const frame of ground.reverse()) {
            x += along * frame.size;
            steps.push({ x, stride: wrapped(joins - frame.drawings), frames: 1,
                canter: !bolted[frame.drawings],
                gallop: frame.gallop === null ? null : galloped(-1 - frame.gallop) });
        }
        return steps.concat(beside);
    }
    const beside = near(from, from + along * close,
        { starts: !how.turned, brisk: Boolean(hurries) });
    const joins = (beside[beside.length - 1]?.stride ?? LEAVES) + 1;
    let x = from + along * close;
    for (const frame of ground) {
        x += along * frame.size;
        steps.push({ x, stride: wrapped(joins + frame.drawings), frames: 1,
            canter: !bolted[frame.drawings],
            gallop: frame.gallop === null ? null : galloped(frame.gallop) });
    }
    return beside.concat(steps);
}

// How many frames the drawing at one end of some `steps` is shown: the first's, or the `last`'s.
function shown(steps, last) {
    const run = last ? steps.slice().reverse() : steps;
    const held = run.findIndex(step => step.stride !== run[0].stride);
    return run.slice(0, held < 0 ? run.length : held).reduce((sum, step) => sum + step.frames, 0);
}

// The steps of its way between two places on the ledge with a stand at each, as far()
// gives one with a stand at one end: it sets off as it does on its way out and comes to
// a stop as it does on its way in, the two halves met in the middle, where they go at
// one pace. Its strides are counted back from its stop, as a short trot's are (near()),
// so none is skipped where the halves meet; the drawing each half is cut short in there
// is one drawing where the two together are shown no longer than MEETS frames, so none
// flickers by in a frame. A short way is the trot beside the pile. Where the middle is
// far enough off to gallop, it sets off in its gallop's first drawing and comes down
// from its last as on any way, so it trots on a drawing or three longer before it sets
// off, however many its gallop then counts; and with no ground there for all four of
// them it trots through. Where it `hurries` after her it's told how far `out` from
// the stand it sets off from it trots before its gallop, and how far `back` from its
// stop it has come down to its trot, neither under HURRIES: the halves then meet
// where the first is as fast as the second is yet. `how` says its `glass` and whether it
// has just `turned` into this way through a step or `rounds` out of it into one (far()).
const MEETS = 5;
function between(from, to, hurries, how) {
    const along = to > from ? 1 : -1;
    const span = Math.abs(to - from);
    const { glass } = how;
    if (span <= 2 * NEAR) {
        return near(from, to,
            { starts: !how.turned, stops: !how.rounds, brisk: Boolean(hurries) });
    }
    const eased = NEAR + EASE;
    const runs = { out: Math.max(HURRIES, hurries?.out ?? 0),
        back: Math.max(HURRIES, hurries?.back ?? 0) };
    const reach = { out: banded(runs.out), back: banded(runs.back) };
    let meets = Math.floor(span / 2);
    if (hurries && span > 2 * eased) {
        meets = eased;
        while (meets < span - eased && band(meets, reach.out) < band(span - meets, reach.back)) {
            meets += 1;
        }
    }
    const middle = from + along * meets;
    // After her, its trot is her walk's pace however short the way.
    const over = Math.max(0, (hurries ? 2 * FAR : Math.min(span, 2 * FAR)) - 2 * eased);
    const back = far(middle, to, { stops: true, over, glass, rounds: how.rounds,
        hurries: hurries ? { from: runs.back, most: Math.max(1, band(meets, reach.out)),
            pace: hurries.pace } : undefined });
    const out = far(from, middle, { stops: false, over, glass, turned: how.turned,
        hurries: hurries ? { from: runs.out, most: Math.max(1, band(span - meets, reach.back)),
            pace: hurries.pace } : undefined });
    const one = shown(out, true) + shown(back, false) <= MEETS;
    const last = out[out.length - 1];
    const turned = back[0].stride - (one ? 0 : 1) - last.stride;
    const leaps = (last.gallop ?? null) !== null && (back[0].gallop ?? null) !== null;
    const late = leaps ? galloped(last.gallop + (one ? 0 : 1) - back[0].gallop) : 0;
    // Each step of the way out with how many of its gallop's drawings came before its.
    let before = -1;
    // A step with another stride and gallop, its fields named: Object.assign cost ten times it.
    const kept = (step, stride, gallop) =>
        ({ x: step.x, stride, frames: step.frames, canter: step.canter, gallop });
    const counted = out.map((step, at) => {
        const leapt = (step.gallop ?? null) !== null;
        before += leapt && step.stride !== out[at - 1]?.stride ? 1 : 0;
        return kept(step, wrapped(step.stride + turned),
            leapt && before >= late ? galloped(before - late) : null);
    });
    const whole = leaps && before + 1 - late >= GALLOPS;
    const steps = counted.concat(back).map(step => whole ? step : kept(step, step.stride, null));
    // Each half ends on what was left of a frame's ground where they meet: hurrying,
    // the two are one frame where that's no drawing lost, so it never checks a frame
    // mid-gallop, and else they share that ground evenly, so neither is a frame's jerk.
    const seam = out.length - 1;
    const size = at => Math.abs(steps[at].x - steps[at - 1].x);
    const drawn = at => `${steps[at].stride} ${steps[at].gallop}`;
    if (hurries && seam > 1 && seam + 2 < steps.length && drawn(seam) === drawn(seam - 1)
        && steps[seam].frames + steps[seam + 1].frames === 2
        && size(seam) + size(seam + 1) <= Math.max(size(seam - 1), size(seam + 2))) {
        steps.splice(seam, 1);
    } else if (hurries && seam > 0 && seam + 1 < steps.length
        && steps[seam].frames + steps[seam + 1].frames === 2
        && Math.abs(size(seam) - size(seam + 1)) > 1) {
        steps[seam].x = steps[seam - 1].x + along * Math.round((size(seam) + size(seam + 1)) / 2);
    }
    return steps;
}

// As she crouches back before her first stride and stands a moment after her last
// (MarginCat.CROUCHES, SETTLES; Joel, 2026-12-17: "way less care and attention than
// the kitty in so many ways, timing"), so does it on a way longer than a trot beside
// the pile: so many frames in its crouch, that far back, as she's drawn back (E6N55C,
// 2026-12-18: one pixel isn't seen), and so many stood.
const SETS = { crouches: 7, back: 2, settles: 11 };

// His way along the ledge from `from` to `to` as the ledge reads it: each step's time
// in `ms`, his `pose` by the theme's name, where his drawing begins (`x`), how far up
// off the ground line (`y`, none as he trots) and the way he `faces` (1 out from her,
// -1 toward her). `at` gives the eight drawings of the `gait` he goes in, whether he
// `stops` or sets off, or `starts` from a stand and stops at one too (between()), the
// four drawings it `gallops` in far off, where it's drawn galloping as it goes (else
// its trot's turn by the clock there), the ground its gait is for where this way is
// part of a longer one (`over`, far()), how it hurries after her with a stand at one
// end only (`trails`, as far() takes it), the `glass` it runs on and whether it has just
// `turned` into this way or `rounds` out of it (far()), and the theme's `slowdown`. Told the
// crouch it `sets` off in, it's in that before its first stride, a turn being its own
// way in; and where it `settles`, stood after its last, but into a turn. A way that
// follows her route has only to give steps of this shape.
let made = 0;
function spent() {
    return made;
}
function way(from, to, at) {
    made += 1 + Math.floor(Math.abs(to - from) / 100);
    const facing = to > from ? 1 : -1;
    const steps = at.starts && at.stops ? between(from, to, at.hurries, at)
        : far(from, to, { stops: at.stops, over: at.over, hurries: at.trails, glass: at.glass,
            turned: at.turned, rounds: at.rounds });
    const held = (frames, pose, x) => ({ ms: frames * TICK * (at.slowdown ?? 1), pose, x, y: 0,
        facing });
    const strides = steps.map(step => held(step.frames,
        at.gallops && (step.gallop ?? null) !== null
            ? ((step.canter && at.canters) || at.gallops)[step.gallop]
            : at.gait[step.stride], step.x));
    const long = Math.abs(to - from) > 2 * NEAR;
    const sets = long && Boolean(at.sets) && !at.turned;
    const halts = long && Boolean(at.settles) && !at.rounds;
    // Its first stride is drawn where it stood, the push out of its crouch, so
    // nothing moves over two pixels between that drawing and the crouch's.
    if (sets && strides.length > 0) {
        strides[0].x = from;
    }
    return (sets ? [held(SETS.crouches, at.sets, from - facing * SETS.back)] : []).concat(
        strides, halts ? [held(SETS.settles, at.gait[STOOD], to)] : []);
}

// How high off the ground it lands on it is through each of a long bound's `frames`,
// and what share of the bound its peak is at: a thing thrown that tops out `high`, at
// `how.gravity`. Where that's lower than so long a fall rises, as right under the
// screen's top, it starts low rather than fly flat (2026-12-17, the first real pictures:
// flat, it hung at one height and slid): from under that ground, up to its peak late
// and down onto it; no further under than `how.low`, past which it falls the lighter.
// Where it `how.falls` it's the same turned about: up, its peak early, and away down.
function arcs(frames, high, how) {
    const span = frames / 60;
    const even = (8 * high) / (span * span);
    const light = Math.pow((Math.sqrt(2 * (how.low + high)) + Math.sqrt(2 * high)) / span, 2);
    const gravity = even >= how.gravity ? even : Math.min(how.gravity, light);
    const down = Math.sqrt((2 * high) / gravity);
    const top = span - down;
    const ys = Array.from({ length: frames }, (_, frame) =>
        Math.round(high - (gravity * Math.pow((frame + 0.5) / 60 - top, 2)) / 2));
    return { ys: how.falls ? ys.reverse() : ys, peak: (how.falls ? down : top) / span };
}

// Which of its air drawings a `share` of a jump is in, its `peak` at that share of it
// and `frames` long: tucked about its peak, rising before and reaching down after;
// and where the rise or the fall is over AIRS frames, as a long bound's from under
// her top's level is, the half of it further from the peak is in the drawing the theme
// has for that (`soars`, `stoops`), so none is held half a second (2026-12-17).
const AIRS = 20;
function aired(share, peak, frames) {
    if (Math.abs(share - peak) < 0.1) {
        return "tucks";
    }
    if (share < peak) {
        return (peak - 0.1) * frames > AIRS && share < (peak - 0.1) / 2 ? "soars" : "rises";
    }
    return (0.9 - peak) * frames > AIRS && share > (peak + 1.1) / 2 ? "stoops" : "reaches";
}

// How long a way takes, in ms.
function lasts(steps) {
    return steps.reduce((ms, step) => ms + step.ms, 0);
}

// The run `up` to where a jump leaves the ground (Follows.jumps), ending in a whole
// drawing: one it had been in under TURNS frames of `tick` is the one before's, so none
// flickers by as it takes off, and that last drawing is `calmed`, one it can leave the
// ground from.
function launched(up, calmed, tick) {
    const out = up.slice();
    const last = out.length - 1;
    const begins = at => out.slice(0, at + 1).reduce((began, step, nth) =>
        (step.pose === out[at].pose ? began : nth + 1), 0);
    let from = last < 0 ? 0 : begins(last);
    const short = from > 0 && lasts(out.slice(from)) < (TURNS - 0.5) * tick;
    const pose = last < 0 ? null : out[short ? from - 1 : last].pose;
    from = short ? begins(from - 1) : from;
    for (let at = from; at <= last; at += 1) {
        out[at] = Object.assign({}, out[at], { pose: calmed(pose) });
    }
    return out;
}

// The run `rest` from where a jump lands. From a long bound, landed at `land`, it
// eases out of the pace it flew at (E6N55C, 2026-12-18: "ease 10, 8, 6 and on down
// to his halt, no frame faster than the one before"): the ground of its first frame
// goes to the two after, the first of them EASES of the glass's pixels where there's
// that much, since the frame it landed in was whatever was left of a stride, a pixel
// or five. And a drawing it lands in for under TURNS frames is the next one's.
const EASES = 8;
function alit(rest, land, how) {
    let out = rest.slice();
    const single = at => out[at].ms < 1.5 * how.tick;
    if (land !== null && out.length > 3 && single(0) && single(1) && single(2)) {
        out = out.slice(1);
        const total = land - out[1].x;
        const first = Math.max(Math.ceil(total / 2),
            Math.min(Math.round(EASES * how.glass), total - (out[1].x - out[2].x)));
        out[0] = Object.assign({}, out[0], { x: land - first });
    }
    const ends = out.findIndex(step => step.pose !== out[0].pose);
    if (ends > 0 && lasts(out.slice(0, ends)) < (TURNS - 0.5) * how.tick) {
        for (let at = 0; at < ends; at += 1) {
            out[at] = Object.assign({}, out[at], { pose: out[ends].pose });
        }
    }
    return out;
}

// Landed, its strides play as it eases (E6N55C, 2026-12-18: "legs turning the whole
// way down to the stand"), where it had held its gather, as far as eleven frames, until
// the next push of the gallop its `rest` counts back from its stop: the gather a
// drawing's hold, then its four in turn, three frames or four each, up to such a push;
// flat out (`how.gallops`) from its bolt up, upright (`how.canters`) short of it.
function strode(rest, how) {
    const [pushes, flies, lights, gathers] = how.gallops;
    const starts = rest.map((_, at) => at).filter(at => at >= TURNS
        && rest[at].pose === pushes && rest[at - 1].pose !== pushes);
    const turns = starts.findIndex((to, nth) => to >= TURNS * (1 + GALLOPS * nth)
        && to <= (TURNS + 1) * (1 + GALLOPS * nth));
    const span = turns < 0 ? 0 : starts[turns];
    const short = TURNS * ((TURNS + 1) * (1 + GALLOPS * turns) - span);
    const first = at => at - (at < short ? at % TURNS : (at - short) % (TURNS + 1));
    const drawn = at => (at < short ? at / TURNS : short / TURNS + (at - short) / (TURNS + 1));
    const bolts = at => Math.abs(rest[at].x - rest[at - 1].x) > BOLTS * how.glass - 0.5;
    const turned = at => [gathers, pushes, bolts(at) ? flies : how.canters[1], lights][
        Math.round(drawn(at)) % GALLOPS];
    return rest.map((step, at) => (at < span
        ? Object.assign({}, step, { pose: first(at) > 0 ? turned(first(at)) : gathers }) : step));
}

// Where he is `t` ms into a way's `steps` (way()): his `pose`, `x`, `y` and `facing`,
// and whether the way is `done`, when he's where its last step left him.
function read(steps, t) {
    let ends = 0;
    for (const step of steps) {
        ends += step.ms;
        if (t < ends) {
            return Object.assign({}, step, { done: false });
        }
    }
    const last = steps[steps.length - 1];
    return Object.assign({}, last, { done: true });
}
