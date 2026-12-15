// A moment of one of the margin cat's ways as it's drawn (MarginCatWays.js's frame): which
// stride of its walk it's in and the drawing between that and the next, how it steps from
// one stand to another, a leap's pose by its arc, and the whole cells its art keeps to. It
// imports nothing. Imported as Posed.
.pragma library

// What the drawing between a stride and the next is named, by the theme's names: the
// stride's own with this after it (walkingA's is walkingAOn).
const ON = "On";

// What a walk's frame is drawn as: the `stride` its code steps by, or, once it's half a
// stride `into` it, the drawing between that stride and the next, so each leg is seen
// planted, drawn under it, pushed behind and carried through, and no part of it holds
// still as it goes (Joel, 2026-12-14: "i don't want any part of her to look stiff when she
// is moving"). Held past its ground, as it eases to a stop, it stays a step on rather than
// step back.
function stepsOn(stride, into) {
    return into >= 0.5 ? stride + ON : stride;
}

// How far `beat` has walked at `spot`, by the ground drawn, from the start of the beats it
// strides on through, up a side as along a top (Joel, 2026-11-14 22:40: "the kitten when
// crawling up or across window edges still often does not look like its paws are moving").
function went(beat, spot) {
    return (beat.walked ?? 0) + Math.abs(spot.x - beat.from.x) + Math.abs(spot.y - beat.from.y);
}

// How many strides of `beat` it's taken at `spot`, a whole one counted
// where floating point leaves it a hair short.
function strode(beat, spot) {
    return Math.floor(went(beat, spot) / beat.stride + 1e-6);
}

// What she's drawn as between facing Joel and in profile, by the theme's name, and for how
// long, in ms, four frames at 60 Hz: sat still, her chest up and her head half round, so
// getting up and sitting down are gone through and neither is snapped to (Joel, 2026-12-14:
// "ensure every frame transition looks beautiful").
const HALF_TURNED = "halfTurned";
const HALF_TURNS = 66;
// The poses she holds facing Joel, by the theme's names: her sit, and each glance, bat and
// shake she makes from it.
const FACING = ["sitting", "earFlick", "tailSwish", "batting", "battingLeft", "grooming"];
// The poses she holds in profile, by the theme's names: stood, which is a stride's own
// drawing, and crouched.
const PROFILE = ["walkingB", "pouncing"];

// Whether she goes along in `one`, a beat, the way `facing`: walked, climbed or run, so in
// profile from its first frame to its last.
function goesAlong(one, facing) {
    const walks = one?.kind === "goes" || one?.kind === "climbs";
    return Boolean(walks || one?.pose?.startsWith("running")) && one.facing === facing;
}

// Whether `beat` of `route`, a hold, is drawn half turned `t` ms in. One in a pose in PROFILE
// is for its first HALF_TURNS where she came to it facing Joel, sat before the route began
// or in the beat before, and for its last where she goes on from it facing him, in the beat
// after or sat at the route's end. One in a pose in FACING is at the end she sets off
// walking or running from, or stops at, with no stand between, the way she's turned to;
// beside a hold in profile, that hold turns for both. Only in a hold long enough to show its
// own pose `shown` ms besides; too short for both ends, it's the first alone.
function halfTurned(route, beat, t, shown) {
    const profile = PROFILE.includes(beat.pose);
    if (beat.kind !== "holds" || !(profile || FACING.includes(beat.pose))) {
        return false;
    }
    const i = route.beats.indexOf(beat);
    const [was, next] = [route.beats[i - 1], route.beats[i + 1]];
    const [from, to] = profile
        ? [FACING.includes(was ? was.pose : route.drawnIn ?? FACING[0]),
            FACING.includes(next ? next.pose : FACING[0])]
        : [goesAlong(was, beat.facing), goesAlong(next, beat.facing)];
    const lasts = beat.ends - beat.begins;
    const leads = from && lasts >= HALF_TURNS + shown;
    const trails = to && lasts >= HALF_TURNS * (leads ? 2 : 1) + shown;
    return (leads && t - beat.begins < HALF_TURNS) || (trails && beat.ends - t <= HALF_TURNS);
}

// Set off in `drawnIn`, one of `strides`, into holds on the spot, as a turn then a think, it
// holds that stride through the first of `beats`, then steps on to each next stand a pair of
// feet at a time, the stride between drawn `shown` ms, or all of a hold too short for both,
// rather than both pairs jumping to it. Each notes as `kept` the stride it holds, not a stand.
function standsFrom(beats, drawnIn, strides, shown) {
    const many = strides.length;
    for (const [i, beat] of beats.entries()) {
        const [drawn, pose] = [i === 0 ? drawnIn : beats[i - 1].pose, beat.pose];
        if (beat.kind !== "holds" || !strides.includes(drawn) || !strides.includes(pose)) {
            return;
        }
        const apart = (strides.indexOf(pose) - strides.indexOf(drawn) + many) % many === many / 2;
        const between = strides[(strides.indexOf(drawn) + 1) % many];
        if (i === 0) {
            Object.assign(beat, { pose: drawn, kept: drawn === pose ? null : drawn });
        } else if (apart && beat.ends - beat.begins < 2 * shown) {
            Object.assign(beat, { pose: between, kept: between });
        } else if (apart) {
            Object.assign(beat, { kept: between, posed: ms => (ms < shown ? between : pose) });
        }
    }
}

// Which of `strides` a walk is drawn in `t` ms in, each step from the last moving one pair of
// feet (Joel, 2026-11-14 17:19: "i never want the kitty to skid into place"). `walk.count`
// says how many strides it's taken by a time from `walk.since`, held from `walk.last` on;
// `walk.stand` is the one it stood in then, so it starts a pair on from that, and `walk.stops`
// the one it stops into, its stand unless said. One about to stop in the stride both pairs
// away from that steps on to the one between for its last `walk.shown` ms, or, when it shows
// that stride for less and wasn't set off in it, steps into it that much early, when the one
// before has been seen as long by then, or else, too short to show all three, stops in the one
// before (WCJQSG b1034f36); an odd number has none both pairs away. One that `joins` strides on.
function striding(strides, walk, t) {
    const many = strides.length;
    const stand = strides.indexOf(walk.stand);
    const rest = strides.indexOf(walk.stops ?? walk.stand);
    const at = time => (walk.count(Math.min(time, walk.last)) + stand + 1) % many;
    // Every way of stopping draws its count until its last `walk.shown` ms, so none is read.
    const end = t < walk.last - walk.shown || walk.joins ? null : at(walk.last);
    if (end === null || (end - rest + many) % many !== many / 2) {
        return strides[at(t)];
    }
    const seen = Math.max(walk.since, walk.last - walk.shown);
    if (at(seen) === end && (walk.last - walk.shown >= walk.since || end === stand)) {
        return strides[t < walk.last ? at(t) : (end + 1) % many];
    }
    const [before, early] = [(end - 1 + many) % many, walk.last - 2 * walk.shown];
    if (early >= walk.since && at(early) === before) {
        return strides[t < walk.last ? end : (end + 1) % many];
    }
    const stopping = t >= walk.last - walk.shown && at(t) === end;
    return strides[stopping ? before : at(t)];
}

// A leap's pose `ms` into it, `whole` ms long, `peak` its share of the way at the top: the
// stretched drawing rising, tucked about the top for a fifth of it, then reaching down, each
// pose seen at least `shown` ms or folded into the tuck (RSCH-20261113-24R2QV, finding 3). A hop
// whose fifth is under that skips the tuck rather than flash it (VKCF3Z c234c1d4).
function aloft(ms, whole, peak, shown) {
    const tuck = whole / 5 < shown ? 0 : whole / 5;
    let tucks = Math.min(Math.max(0, peak * whole - tuck / 2), whole - tuck);
    let untucks = tucks + tuck;
    if (tucks < shown) {
        tucks = 0;
    }
    if (whole - untucks < shown) {
        untucks = whole;
        tucks = tuck === 0 ? whole : tucks;
    }
    return ms < tucks ? "leaping" : ms < untucks ? "tucked" : "falling";
}

// `v` on one axis of a beat from `a` to `b`, on its art's own pixels, `cell`
// apart (RSCH-20261113-24R2QV, finding 1): whole cells short of where it
// ends, so it gets there as the beat does, and never short of where it
// starts, so its first step takes up the part-cell a ride left it at. One
// grid, so it never steps back and steps in whole cells. Where it ends
// where it starts, as a level hop, any part of a cell off it is a whole one,
// so an arc keeps its height.
function onCells(v, a, b, cell) {
    if (!(cell > 0)) {
        return v;
    }
    if (Math.abs(b - a) < 1e-9) {
        const cells = (v - a) / cell;
        return a + Math.sign(cells) * Math.ceil(Math.abs(cells) - 1e-6) * cell;
    }
    const on = Math.sign(b - a);
    const short = b - on * Math.ceil((on * (b - v)) / cell - 1e-6) * cell;
    // Gone back past where it started, as a leap rising off its ledge.
    if (on * (v - a) < 0) {
        return short;
    }
    return on * Math.max(on * a, on * short);
}
