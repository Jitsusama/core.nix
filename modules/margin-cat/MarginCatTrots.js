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

// One clock for everything on the ledge: a display's frame at sixty to the second, in
// ms. Every drawing is held a whole number of them, so none is shown a frame short
// on one pass and a frame long on the next.
const TICK = 1000 / 60;
// A step beside the pile, as the page he saw stepped it: two of the drawing's pixels a
// drawing, each held four frames, fifteen drawings a second. Nothing on the ledge
// moves further than this between two drawings.
const STEP = 2;
const HOLDS = 4;
// How many of a trot's eight drawings there are, and the two a stop and a start are
// counted from: it stops in the stride before the one its stand takes the place of
// (Puppy.STOOD), so the stand is its next step, and sets off in the stride after it.
const STRIDES = Puppy.TROTS.length;
const STOOD = Puppy.TROTS.indexOf(Puppy.STOOD);
const ARRIVES = (STOOD + STRIDES - 1) % STRIDES;
const LEAVES = (STOOD + 1) % STRIDES;
// Its way in and out, in drawing pixels: the last NEAR of it stepped as beside the
// pile, the EASE before that at the cat's amble, a pixel a frame, and before that, to
// FAR from where it stops, at the gait its visit at play has (Puppy.trot), which is
// her amble or, on a long way, her trot, two pixels a frame. The page's step alone
// would take half a minute from the end of a wide window's top, and her trot a
// quarter of one from the end of the widest, with no letter shown until it's in: so
// what's further off than FAR it covers at her chase's pace (Runs.PACE), four pixels a
// frame, its trot's drawings turning by the clock as her gallop's do, slowing over
// SLOWS to its trot. Nothing moves over two pixels a frame within FAR of the pile.
const NEAR = 12;
const EASE = 16;
const FAR = 240;
const SLOWS = 24;
const RUNS = Math.round((Runs.PACE * MarginCat.FINE * TICK) / Runs.MS);
const TURNS = Math.round(Runs.EACH / TICK);

// The steps of a short trot from `from` to `to`, where its drawing begins along the
// ledge in drawing pixels: each { x, stride, frames }, the stride one of the trot's
// eight by its place in them. Where it `starts` from a stand its first two steps are a
// pixel and not two, and where it `stops` its last two, a shorter step on the same
// clock; an odd pixel is one more short step as it sets off. `backing`, it steps away
// from where it faces, the same strides in the other order. It stops in ARRIVES, or
// backing in LEAVES; going on, it strides from `first`.
function near(from, to, how) {
    const along = to > from ? 1 : -1;
    const span = Math.abs(to - from);
    const head = how.starts ? [1, 1] : [];
    const tail = how.stops ? [1, 1] : [];
    const short = head.length + tail.length;
    let sizes = [];
    if (span <= short) {
        sizes = Array.from({ length: span }, () => 1);
    } else {
        const odd = (span - short) % STEP;
        const whole = Array.from({ length: (span - short - odd) / STEP }, () => STEP);
        sizes = head.concat(odd ? [1] : [], whole, tail);
    }
    const turn = how.backing ? -1 : 1;
    const last = how.backing ? LEAVES : ARRIVES;
    const first = how.stops ? last - turn * (sizes.length - 1)
        : how.first ?? (how.backing ? ARRIVES : LEAVES);
    let x = from;
    return sizes.map((size, step) => {
        x += along * size;
        return { x, stride: wrapped(first + turn * step), frames: HOLDS };
    });
}

// A stride's place in the trot's eight, whatever it's counted to.
function wrapped(stride) {
    return ((stride % STRIDES) + STRIDES) % STRIDES;
}

// The steps of its way from `from` to `to`, far along the ledge, as near() gives them:
// coming to a stop where it `stops`, else setting off from a stand. The far part is a
// frame a step, a pixel or two each, its drawing the next stride each few pixels it
// covers, as its visit at play is drawn.
function far(from, to, stops) {
    const along = to > from ? 1 : -1;
    const span = Math.abs(to - from);
    const close = Math.min(span, NEAR);
    const eased = Math.min(span - close, EASE);
    const trotted = Math.min(span - close - eased, FAR - NEAR - EASE);
    const slowed = Math.min(span - close - eased - trotted, SLOWS);
    const gait = Puppy.trot(trotted / MarginCat.FINE);
    const fast = gait.ms > 0 ? Math.round((trotted / gait.ms) * TICK) : 1;
    const slows = (RUNS + STEP) / 2;
    // A frame's ground at each pace from the pile out, and the ground a drawing
    // covers at it.
    const paces = [
        { span: eased, frame: 1, drawing: 2 * STEP },
        { span: trotted, frame: Math.max(1, fast), drawing: gait.stride * MarginCat.FINE },
        { span: slowed, frame: slows, drawing: slows * TURNS },
        { span: span - close - eased - trotted - slowed, frame: RUNS, drawing: RUNS * TURNS }
    ];
    // The ground covered frame by frame from the near end out, each with how many
    // drawings off the near end's it is, whichever way it's then walked. A drawing's
    // share of ground is carried from one pace into the next, so none is held longer
    // where two paces meet, and the one cut short is the furthest off.
    const ground = [];
    let drawings = 0;
    let share = 0;
    for (const pace of paces) {
        for (let done = 0; done < pace.span; done += pace.frame) {
            const size = Math.min(pace.frame, pace.span - done);
            ground.push({ size, drawings });
            share += size / pace.drawing;
            if (share > 1 - 1e-9) {
                drawings += 1;
                share -= 1;
            }
        }
    }
    const steps = [];
    if (stops) {
        const beside = near(to - along * close, to, { stops: true });
        const joins = (beside[0]?.stride ?? ARRIVES) - 1;
        let x = from;
        for (const frame of ground.reverse()) {
            x += along * frame.size;
            steps.push({ x, stride: wrapped(joins - frame.drawings), frames: 1 });
        }
        return steps.concat(beside);
    }
    const beside = near(from, from + along * close, { starts: true });
    const joins = (beside[beside.length - 1]?.stride ?? LEAVES) + 1;
    let x = from + along * close;
    for (const frame of ground) {
        x += along * frame.size;
        steps.push({ x, stride: wrapped(joins + frame.drawings), frames: 1 });
    }
    return beside.concat(steps);
}

// His way along the ledge from `from` to `to` as the ledge reads it: each step's time
// in `ms`, his `pose` by the theme's name, where his drawing begins (`x`), how far off
// the ground line (`y`, none on a ledge) and the way he `faces` (1 out from her, -1
// toward her). `at` gives the eight drawings of the `gait` he goes in, whether he
// `stops` or sets off, and the theme's `slowdown`. A way that follows her route has
// only to give steps of this shape.
function way(from, to, at) {
    const facing = to > from ? 1 : -1;
    return far(from, to, at.stops).map(step => ({
        ms: step.frames * TICK * (at.slowdown ?? 1),
        pose: at.gait[step.stride],
        x: step.x,
        y: 0,
        facing
    }));
}

// How long a way takes, in ms.
function lasts(steps) {
    return steps.reduce((ms, step) => ms + step.ms, 0);
}

// Where he is `t` ms into a way's `steps` (way()): his `pose`, `x`, `y` and `facing`,
// and whether the way is `done`, when he's where its last step left him.
function read(steps, t) {
    let ends = 0;
    for (const step of steps) {
        ends += step.ms;
        if (t < ends) {
            return { pose: step.pose, x: step.x, y: step.y, facing: step.facing, done: false };
        }
    }
    const last = steps[steps.length - 1];
    return { pose: last.pose, x: last.x, y: last.y, facing: last.facing, done: true };
}
