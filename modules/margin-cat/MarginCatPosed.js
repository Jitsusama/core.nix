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
// drawing, crouched, and shaking a fall off (MarginCatFalls.js's shakes()).
const PROFILE = ["walkingB", "pouncing", "shakingA"];

// Whether she holds `beat` on her feet, in profile: in one of PROFILE, or in the stride she
// was walking in as she came to it (standsFrom(), below).
function onHerFeet(beat) {
    return PROFILE.includes(beat.pose) || (beat.pose ?? "").startsWith("walking");
}

// Whether she goes along in `one`, a beat, the way `facing`: walked, climbed or run, so in
// profile from its first frame to its last.
function goesAlong(one, facing) {
    const walks = one?.kind === "goes" || one?.kind === "climbs";
    return Boolean(walks || one?.pose?.startsWith("running")) && one.facing === facing;
}

// What she's drawn as between sat turned one way and sat turned the other, by the theme's
// name, for HALF_TURNS: facing Joel in the middle of her square, her tail swung behind her,
// so it's carried round her and never jumps from one side of her to the other (Joel,
// 2026-12-14: "I want to make sure that things don't ever just pop into view").
const TURNED_ABOUT = "turnedAbout";

// Whether she's turned the other way between facing `one` way and `other`.
function turnsAbout(one, other) {
    return one !== null && one !== undefined && (one > 0) !== (other > 0);
}

// What `beat` of `route`, a hold, is drawn as at its ends, as [what it opens on, what it
// closes on], each a list of drawings held HALF_TURNS apiece. One in a pose in PROFILE opens
// half turned where she came to it facing Joel, sat before the route began or in the beat
// before, and closes so where she goes on from it facing him, in the beat after or sat at
// the route's end. One in a pose in FACING is half turned at the end she sets off walking
// or running from, or stops at, with no stand between, the way she's turned to; beside a
// hold in profile, that hold turns for both. And where she turns about, she's turned about
// first: a route's first hold, sat the other way before it (`route.facedIn`), opens so,
// ahead of its half turn if it has one, and a hold facing Joel closes so where the beat
// after faces the other way. On her feet too: a hold in profile that faces the other way
// from the beat before it, or from the way she was drawn as the route began, opens turned
// about and then half round, where she was mirrored in the one frame, her head leaping
// across her square (Joel, 2026-12-14: "ensure every frame transition looks beautiful").
// On a window's side as on the level, where the two are turned alike: there it's her front
// with her feet to the window. Not between a side and the level, where she twists coming
// onto it or off it (rounds()).
function ends(route, beat) {
    const profile = onHerFeet(beat);
    const i = route.beats.indexOf(beat);
    const [was, next] = [route.beats[i - 1], route.beats[i + 1]];
    const [from, to] = profile
        ? [FACING.includes(was ? was.pose : route.drawnIn ?? FACING[0]),
            FACING.includes(next ? next.pose : FACING[0])]
        : [goesAlong(was, beat.facing), goesAlong(next, beat.facing)];
    const alike = !was || (was.turn ?? 0) === (beat.turn ?? 0);
    const before = was ? was.facing : route.facedIn;
    const round = alike && (profile || !was) && turnsAbout(before, beat.facing);
    const about = round ? [TURNED_ABOUT] : [];
    const away = !profile && next && turnsAbout(next.facing, beat.facing);
    return [about.concat(from || (profile && round) ? [HALF_TURNED] : []),
        away ? [TURNED_ABOUT] : to ? [HALF_TURNED] : []];
}

// What `beat` of `route` is drawn as `t` ms in where it's turning, half round or about (ends,
// above), or null where it's drawn as its own pose. Only in a hold long enough to show its
// own pose `shown` ms besides: too short for all of its turns, it keeps the last of those
// it opens on, then the first it closes on; but a turn about ahead of a half turn, in a hold
// with `shown` ms to spare for it, is held that long rather than dropped, since a tail that
// jumps sides is the worse of the two.
function turning(route, beat, t, shown) {
    if (beat.kind !== "holds" || !(onHerFeet(beat) || FACING.includes(beat.pose))) {
        return null;
    }
    const [opens, closes] = ends(route, beat);
    const spare = beat.ends - beat.begins - shown;
    const room = Math.floor(spare / HALF_TURNS);
    const head = opens.slice(Math.max(0, opens.length - Math.max(0, room)));
    const tail = closes.slice(0, Math.max(0, room - head.length));
    const brief = opens.length > head.length && room > 0 && spare >= HALF_TURNS + shown;
    const [into, left] = [t - beat.begins - (brief ? shown : 0), beat.ends - t];
    if (into < 0) {
        return opens[0];
    }
    if (into < head.length * HALF_TURNS) {
        return head[Math.floor(into / HALF_TURNS)];
    }
    return left <= tail.length * HALF_TURNS
        ? tail[tail.length - Math.max(1, Math.ceil(left / HALF_TURNS))] : null;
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

// The drawings she goes through between standing level, facing `faces`, and clung to a side
// (`clung`, its facing and quarter turn), in the order she takes them `onto` it or off it, so
// her nose leads round the corner a part of the way at a time and she is never slid sideways
// in a drawing that points another way (Joel, 2026-12-15: "her animation to jump on to the
// sides of windows looks very awkward"). Level her nose is at 0 degrees; her reaching drawing
// has it 35 down and her stretched one 20 up, and a quarter turn takes either on to 55 or 70.
// So down a side she tips into the reach, then dives stretched; up one she stretches, then
// rears in the reach; and off one she takes the same two the other way about. Each is drawn
// facing as she does level: a side she's on belly to the far wall she twists onto or off
// where she's all but upright.
function rounds(faces, clung, onto) {
    const facing = faces > 0 ? 1 : -1;
    const up = clung.facing * clung.turn < 0;
    const level = { pose: up ? "leaping" : "falling", facing, turn: 0 };
    const sided = { pose: up ? "falling" : "leaping", facing, turn: up ? -facing : facing };
    return onto ? [level, sided] : [sided, level];
}

// The drawings she goes over the end of a window's top and down its side in, head first, each
// by the theme's name with where the window's corner is in its square, across and down in the
// drawing's own pixels, as it's drawn at a top's left end: crouched at the edge, then her
// body bent over the corner a part more in each, till all of her but a hind paw is on the side
// (Joel, 2026-12-15: "i do fine her wrapping around window corners looking stupid"). Seven,
// each a step on from the last, where four leapt from one to the next (Joel, 2026-12-16:
// "the corners are better, but not good enough").
const ROUNDS = [["pouncing", 10, 32], ["roundingA", 16, 30], ["roundingB", 20, 28],
    ["roundingC", 21, 22], ["roundingD", 21, 17], ["roundingE", 24, 13], ["roundingF", 24, 8]];
// How many pixels square each of her drawings is.
const DRAWN = 32;
// How far, in her drawing's pixels, she strides at a corner past where her square is clear of
// it, so the first and last drawing bent over it are a step from her stride, as each is from
// the next, and not a lunge (Joel, 2026-12-16: "the corners are better, but not good
// enough"). Going down she walks on along the top till her head's as far past its end as her
// crouch leans out, and climbs on `down` the side from that far short of clear of the top.
// Coming up she climbs `up` that much further than her crouch's lean, and walks on `along`
// the top from that far short of clear of the side.
const STRIDES = { up: 4, down: 5, along: 6 };

// The drawings she rounds a window's `corner` ({ x, y } on the screen) in, in turn, each with
// its facing and turn and where her square is while she's in it, so the corner stays where
// it's drawn and she's never slid along in a drawing: `side` says which end of the top it is,
// -1 its left, and `wide` how wide her square is. `down` over it she's as she's drawn,
// mirrored at a right end; up over it she's in the same three bent ones turned over the
// corner's diagonal, her head first onto the top and her hind paw last off the side, all
// but the crouch.
function rounding(corner, side, down, wide) {
    const px = wide / DRAWN;
    return ROUNDS.slice(down ? 0 : 1).map(([pose, across, under]) => {
        const [cx, cy] = down ? [across, under] : [under, across];
        return { pose, facing: down ? side : -side, turn: down ? 0 : side,
            x: corner.x - (side < 0 ? cx : DRAWN - cx) * px, y: corner.y - cy * px };
    });
}

// How far short of the place level with a top she stops climbing up to it, `tall` as she is,
// to come up over it: her head as far past its corner as she leans out over one going down.
function reaches(tall) {
    return tall * (1 - (ROUNDS[0][1] + STRIDES.up) / DRAWN);
}

// The leg a way was last given is drawn in each of `stages` in turn, if there are any, and is
// whatever `more` says of it: that it `flows`, the walk or climb before it going into it at
// its own pace with no easing to a stop, and the one after it setting off at its pace; and
// that it's `paced`, over the ground as fast as she walks and no faster, so she goes round
// a corner at one speed (Joel, 2026-12-15: "consistent animation speeds, particularly when
// traveling over distances").
function staged(way, stages, more) {
    Object.assign(way.legs[way.legs.length - 1], stages.length > 0 ? { stages } : {}, more);
}

// The leg `way` was last given is her way round the corner at the top of `stop`, the place
// on a window's side level with its top: `down` over it onto the side or up over it onto the
// top, in the drawings bent over it (rounding). Come up to `inStride` she rounds it at
// her pace over the ground her square goes, along the top and down the side, and the walk or
// climb before goes into it and the one after sets off from it with no easing (Joel,
// 2026-12-15: "consistent animation speeds"). Till 2026-12-16 it was her own length of
// ground, half of what she covers, so she went round at twice her pace.
function bends(way, stop, down, inStride) {
    const { wide, tall } = way.at;
    const leg = way.legs[way.legs.length - 1];
    const walked = way.legs[way.legs.length - 2];
    if (down && inStride && walked?.kind === "goes") {
        const on = (stop.side * ROUNDS[0][1] * wide) / DRAWN;
        walked.to.x += on;
        leg.from.x += on;
    }
    const { from, to } = leg;
    const corner = { x: stop.x + (stop.side < 0 ? wide : 0), y: stop.y + tall };
    planted(way, rounding(corner, stop.side, down, wide),
        inStride ? Math.abs(to.x - from.x) + Math.abs(to.y - from.y) : 0);
    Object.assign(leg, inStride ? { bent: down ? "down" : "along" } : {});
}

// The corner `way` was last brought round in her stride (bends) she strides on from a little
// before her square is clear of it (STRIDES), where she has her own length or more of `ground`
// to go from it: on down the side, or on along the top.
function stridesFrom(way, ground) {
    const leg = way.legs[way.legs.length - 1];
    if (leg?.bent === undefined || ground < way.at.wide) {
        return;
    }
    const short = (STRIDES[leg.bent] * way.at.wide) / DRAWN;
    if (leg.bent === "down") {
        leg.to.y -= short;
    } else {
        leg.to.x -= Math.sign(leg.to.x - leg.from.x) * short;
    }
    Object.assign(way, { x: leg.to.x, y: leg.to.y });
    Object.assign(leg, { crossed: leg.crossed - short / way.at.cell,
        apex: Math.max(leg.from.y, leg.to.y) });
}

// What's left of the beat `route` has her in `t` ms in, where she's set against a corner
// in it, planted: how long (`ms`), its `stages` and the share of them she's `begun`, where
// it ends (`to`), where and how she `was` on its way, and the way she faces and is turned
// once it's done, as the beat after it has her. Null in any other beat. A walk set off
// again from there can finish the corner first: a leg of those `stages` that says the
// share `begun` is drawn from that share on (MarginCatWays.js's frame).
function remains(route, t) {
    const i = route.beats.findIndex(one => t < one.ends);
    const beat = route.beats[i];
    if (beat?.stages?.[0]?.x === undefined) {
        return null;
    }
    const p = Math.max(0, (t - beat.begins) / (beat.lasts ?? beat.ends - beat.begins));
    const next = route.beats[i + 1];
    const along = axis => beat.from[axis] + (beat.to[axis] - beat.from[axis]) * p;
    const had = beat.begun ?? 0;
    return { name: beat.name, to: beat.to, ms: beat.ends - t, flows: beat.flows === true,
        was: { x: along("x"), y: along("y"), facing: beat.facing, turn: beat.turn },
        stages: beat.stages, begun: had + (1 - had) * p,
        facing: next?.facing ?? route.facing, turn: next?.turn ?? 0 };
}

// The leg `way` was last given is drawn in `stages`, each planted where it says. It's no
// leap, so it lasts as her drawings need and not as a fall of its height would; come up to
// in her stride it takes her as long as `ground` that far at her pace (0: she'd stopped).
function planted(way, stages, ground) {
    const leg = way.legs[way.legs.length - 1];
    Object.assign(leg, { stages, apex: Math.max(leg.from.y, leg.to.y) },
        ground > 0 ? { flows: true, paced: true, crossed: ground / way.at.cell } : {});
}

// How far across and how far down her step off a side she's planted in each drawing of it:
// diving off it, reaching for the ledge, landed on it. Each is under half her height from
// the one before, a cell of her climb to it besides, as her first stride on from it is.
const ALIGHTS = [[0.1, 0.36], [0.42, 0.7], [0.75, 1]];

// The leg `way` was last given is her step off a side she came down head first (`clung`)
// onto a ledge beside her, level or her height below: she dives off it, reaches for the
// ledge and lands on it crouched (rounds()), planted in each drawing and never slid in
// one, and `inStride` at her pace over the ground between (Joel, 2026-12-15: "when she
// climbs down the side of something and drops to a window below, it looks very sloppy").
function alights(way, clung, inStride) {
    const { from, to } = way.legs[way.legs.length - 1];
    const [dx, dy] = [to.x - from.x, to.y - from.y];
    const drawn = rounds(dx, clung, false);
    planted(way, drawn.concat([Object.assign({}, drawn[1], { pose: "pouncing" })])
        .map((one, i) => Object.assign(one,
            { x: from.x + dx * ALIGHTS[i][0], y: from.y + dy * ALIGHTS[i][1] })),
    inStride ? Math.hypot(dx, dy) : 0);
}

// How far across and how far up her reach off a ledge's end onto the side over it she's
// planted in each drawing of it: stretched out past the end, upright with her belly to the
// side, reaching for it, and on it head up. She goes out before she goes up, so no pixel of
// her is in the corner of the window over her, each under half her height from the last.
const BOARDS = [[0.3, 0], [0.7, 0], [1, 0.35], [1, 0.7]];

// The leg `way` was last given is her reach off the end of a ledge up onto the side over
// it, which she's set to climb (Ways.clings): she stretches out past the end, comes upright
// with her belly to the side and never her back, reaches for it and is on it in her climb's
// first stride, planted in each drawing and never slid in one, and `inStride` at her pace
// over the ground between, as she steps down (alights).
function boards(way, inStride) {
    const { from, to } = way.legs[way.legs.length - 1];
    const [dx, dy] = [to.x - from.x, to.y - from.y];
    const on = pose => ({ pose, facing: way.facing, turn: way.turn });
    const out = { pose: "leaping", facing: Math.sign(dx), turn: 0 };
    planted(way, [out, on("leaping"), on("falling"), on("walkingD")].map((one, i) =>
        Object.assign(one, { x: from.x + dx * BOARDS[i][0], y: from.y + dy * BOARDS[i][1] })),
    inStride ? Math.hypot(dx, dy) : 0);
}

// The leg `way` was last given is off a side she `clung` to in the drawings that round its
// corner (rounds()), and reaching once more where she `leapt` off it head up; a leap flows.
function leaves(way, clung, leapt, down) {
    const stages = rounds(way.facing, clung, false);
    staged(way, !leapt || down ? stages
        : stages.concat([Object.assign({}, stages[1], { pose: "falling" })]),
    leapt ? { flows: true } : {});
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
