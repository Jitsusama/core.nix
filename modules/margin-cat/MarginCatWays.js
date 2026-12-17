// The beats the margin cat's ways are made of (MarginCatPaths.js), and how long each lasts: the
// legs a way adds as it goes (a walk, a run, a hold, a leap or a climb), their timing as beats,
// and where a way has it at each moment of one. MarginCatPaths.js says where its ways go.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatPosed.js" as Posed

// How fast it falls, in its cells a second each second: a hop of a cell and a half over a gap lasts
// about a sixth of a second, a drop between workspaces about two thirds.
const GRAVITY = 400;
// The fastest it falls, in its heights a second: half its body between two
// frames at 120 Hz, near enough, so a long fall is never a jump.
const FALLS_AT_MOST = 54;
// The shortest a leap may last, so even a small one is seen.
const LEAPS_AT_LEAST = 160;
// A leap across a gap: the fewest cells it rises, and the fastest it flies over the ground, in
// its cells a second, a run's pace, so one a window over it holds low lasts as one with room to
// rise does and is never a dart (Joel, 2026-12-15: "her hop across window boundaries looks
// choppy and weird and not very natural. the speed is also off").
const ACROSS = { rises: 2, flies: 120 };
// The least each drawing onto or off a side is shown, in ms, but walked through at her pace.
const ROUNDS = 110;
// The shortest a pose may show, in ms: two frames at 60 Hz, so no drawing flashes for one.
const SHOWN = 33;
// How far over the screen's top a leap may carry her square, in her cells: her leap's three
// drawings stand low in theirs, eleven rows clear over her ears (margin-cat-games.qml
// holds them to it), and the screen puts her as far over its top as a leap's drawing is clear
// (MarginCat.over). So in a gap no deeper than she is tall, as on his laptop, she
// still leaves the ground: held to the screen's top she only changed drawings, flat ones
// (Joel, 2026-12-14: "the cat's jump looks very low and also seems like the cat's geometry
// is off, like it is getting squished down"). It was three while her rising and falling
// drawings stood seven and eight rows clear; five is all the gap's height she doesn't fill.
const ROOM_OVER = 5;
// The least of a cell a walk set off again still has to go before its first step: a thousandth,
// so the part of one it carries from the frame before (timed()'s lead) never takes that step.
const PART = 0.001;
// It climbs in bounds, as a cat goes up a tree rather than a lift up a shaft: one each `BOUNDS`
// of its heights, surging and gripping by `SURGES` either side of the pace it walks, so a climb
// reads as quick as a walk along a top and no quicker (Joel, 2026-11-13 17:22, by WCJQSG
// fc3f716a: "Going up the side of a window should be at the same speed roughly as walking on
// top"). Its paws step by the ground, as on a top, so the surge is slight: at the hurry's
// stride a drawing at its peak still holds SHOWN.
const BOUNDS = 6;
const SURGES = 0.1;
// The longest all the beats nobody can see may take together, in ms: off the screen, on a workspace
// above or below it, it hurries, since only where it comes back into sight is seen, and a cat gone
// for seconds reads as lost.
const UNSEEN = 360;
// The beats it walks or climbs, its strides stepped by the ground it
// covers, and each stride's poses: each pair of legs apart two strides
// and gathered two, the hind pair a stride behind. Frozen, so the walk the
// theme's checks read here (modules/theme/walk-read.nix) is the one walked.
const WALKS = Object.freeze(["walkingA", "walkingC", "walkingB", "walkingD"]);
const STRIDING = Object.freeze({ goes: WALKS, climbs: WALKS });
// What it's drawn as where it holds the stride it stands in: all four paws under it, a
// drawing of its own, so a stop is a stand and not a stride frozen.
const STAND = "standing";
// The pose of each beat it holds still, or nearly: standing as it turns,
// thinks or settles; crouched as it gathers itself, lands or is shoved
// by a window; batting at what it plays with; and shaking itself off after a fall. Hanging by
// its claws from a top's corner it's caught, it holds its side as it climbs one. At play
// (MarginCatGames.js): sitting as the yarn comes, as it watches it go and
// as it sends it off; its ears up as it notices, its tail going as it
// eyes it, crouched as it wiggles, a paw on the yarn, and its ears again
// as it looks about, or as it follows the yarn a click sent rolling.
// Peeking in over the screen's edge, it peers, then looks about. Its paw goes up where it faces.
const HOLDS = { turns: "walkingB", thinks: "walkingB", settles: "walkingB", grabs: "walkingB",
    crouches: "pouncing", lands: "pouncing", shoved: "pouncing",
    bats: "battingLeft", shakes: "shakingA", waits: "sitting", watches: "sitting",
    sends: "sitting", notices: "earFlick", eyes: "tailSwish", wiggles: "pouncing",
    pins: "battingLeft", looks: "earFlick", follows: "earFlick", peers: "sitting" };

// A way begun at `from`, the legs it takes added as it goes, each from
// where the last left it, or over the screen's top where both are drawn.
function begun(at, from) {
    return { at, x: from.x, y: from.y, facing: at.facing ?? 0, turn: 0, legs: [] };
}

function leg(way, kind, to, more) {
    way.legs.push(Object.assign({
        kind,
        from: { x: way.x, y: way.y },
        to: { x: to.x, y: to.y },
        facing: way.facing,
        turn: way.turn
    }, more));
    way.x = to.x;
    way.y = to.y;
}

// A beat held `ms`, moving it to `to` on the theme's ease-out if it's given, as a crouch does.
function holds(way, name, ms, to) {
    leg(way, "holds", to ?? way, { name, pose: HOLDS[name], ms, ease: to ? "out" : null });
}

// Walking to `x` on the ground there, however far: it runs only inside a chase
// (MarginCatChases.js), never after the keys (Joel, 2026-12-14: "i don't want her running at
// an insane pace unless she is chasing somethiyng").
function goes(way, x, y) {
    if (Math.abs(x - way.x) < 1e-6 && Math.abs(y - way.y) < 1e-6) {
        return;
    }
    leg(way, "goes", { x, y });
}

// A leap to `to`, as a thing thrown falls, its height `rises` cells above the higher end, and
// where both ends are on the screen never more than ROOM_OVER cells above its top, where her
// leap's drawings are still whole, but by the cell every leap leaves the ground by. Only such
// a leap `clears` the screen's top; one with an end over it is held at the top throughout.
function leap(way, to, rises, name) {
    const highest = Math.min(way.y, to.y);
    const top = highest - rises * way.at.cell;
    const held = Math.min(highest - Math.min(rises, 1) * way.at.cell,
        Math.max(-ROOM_OVER * way.at.cell, top));
    const apex = highest >= 0 ? held : top;
    leg(way, "leaps", to, { name: name ?? "leaps", apex, pose: "leaping", clears: highest >= 0 });
}

// A leap across a gap to `to`, a beat named `name` or leaps: as high as a third of the ground
// it crosses and never under ACROSS.rises cells, held to the screen as every leap is and to
// the `ceiling`, the bottom of any window over it, so on a ledge under a row it never rises
// into the row above. It's an arc as a thing thrown makes, as long as falling its height
// takes: stretched as it rises, tucked over the top and reaching as it comes down
// (Posed.aloft), and never faster over the ground than ACROSS.flies.
function across(way, to, name, ceiling) {
    const crossed = Math.abs(to.x - way.x) / way.at.cell;
    leap(way, to, Math.max(ACROSS.rises, crossed / 3), name);
    const one = way.legs[way.legs.length - 1];
    one.apex = Math.min(Math.max(one.apex, ceiling ?? -Infinity), Math.min(one.from.y, to.y));
    one.crossed = crossed;
}

// Straight down to `to`, gathering speed as a thing dropped does, up to
// the fastest it falls; a beat named `name`, or falls.
function falls(way, to, name) {
    const speed = falling(way.at);
    const ground = Math.abs(to.y - way.y);
    const seconds = ground <= speed.reaches ? Math.sqrt((2 * ground) / speed.gravity)
        : speed.until + (ground - speed.reaches) / speed.most;
    const ms = Math.max(LEAPS_AT_LEAST, seconds * MarginCat.MS);
    leg(way, "falls", to, { name: name ?? "falls", pose: "falling", speed, ms });
}

// A fall's speed: its gravity and the fastest it falls, in pixels a second,
// and how long it takes to reach it and how far it falls till then.
function falling(at) {
    const gravity = GRAVITY * at.cell;
    const most = FALLS_AT_MOST * at.tall;
    return { gravity, most, until: most / gravity, reaches: (most * most) / (2 * gravity) };
}

// How far a fall has fallen `s` seconds in.
function fallen(speed, s) {
    return s <= speed.until ? (speed.gravity * s * s) / 2
        : speed.reaches + speed.most * (s - speed.until);
}

// Riding niri's motion to `to` over `ride.ms`, `ride.edge` its share of the way at each ms of the
// leg. Its first frames catch up to the edge without a jump (VKCF3Z, 2026-11-13 a36e05f9). Carried,
// its seat coming up into it, it closes within two frames in the pose it has. Left in the air, its
// seat going from under it (`ride.away`), it goes on with the edge and falls the gap the edge
// opened before it heard, at gravity's pace or faster where it must sit flush by the time the edge
// stops, and never more than `ride.room` behind, before what follows would pass through it; past
// two cells in the falling drawing, landing crouched, and no pose for less than two frames at
// 60 Hz. Fallen from a row gone under it (`ride.falls`), it's in the falling drawing the whole
// way, and lands after.
function rides(way, to, ride) {
    const at = way.at;
    const edge = ride.edge;
    const ms = ride.ms;
    const ground = Math.hypot(to.x - way.x, to.y - way.y);
    // Carried, it closes over two frames, never shorter than two at 60 Hz:
    // niri drew a resize's frames 16 ms apart on a 120 Hz rig.
    const closes = 2 * Math.max(ride.frame, MarginCat.MS / 60);
    let slide = t => edge(t) * (ride.frame > 0 ? Math.min(1, t / closes) : 1);
    let posed = () => null;
    // Pushed down by a window's edge growing over it, it goes exactly as
    // that edge from its first frame: any catching up, by weight or over
    // two frames, is spent in that window's face (VKCF3Z, 3bc784ec).
    // Where it starts under that edge and lands under where it stops, so
    // is every frame between, since both go on the one spring.
    if (ride.leads && ground > 0) {
        slide = edge;
        posed = () => "falling";
    } else if (ride.away && ground > 0) {
        let stops = ms;
        while (stops > 1 && ground * (1 - edge(stops - 1)) < 1) {
            stops -= 1;
        }
        const left = ground * edge(0);
        const gravity = Math.max(GRAVITY * at.cell, (2 * left) / (stops / MarginCat.MS) ** 2);
        const behind = t => Math.min(ride.room ?? Number.POSITIVE_INFINITY,
            Math.max(0, left - (gravity * (t / MarginCat.MS) ** 2) / 2));
        const flies = 2 * at.cell;
        let lifts = null;
        let lands = stops;
        for (let t = 0; t <= stops; t++) {
            if (lifts === null && behind(t) > flies) {
                lifts = t;
            } else if (lifts !== null && behind(t) < 0.5) {
                lands = t;
                break;
            }
        }
        slide = t => (ground * edge(t) - behind(t)) / ground;
        if (ride.falls) {
            posed = () => "falling";
        } else if (lifts !== null && lands - lifts >= SHOWN) {
            const crouches = ms - lands >= SHOWN ? lands + MarginCat.LANDS : lands;
            posed = t => t >= lifts && t < lands ? "falling"
                : t >= lands && t < crouches ? "pouncing" : null;
        }
    }
    leg(way, "rides", to, { ms, slide, posed });
}

// Up or down a column's side to `y`, the top of its box, each gap between
// two of its rows leapt `rises` cells above.
function climb(way, column, y, rises) {
    const at = way.at;
    const dir = Math.sign(y - way.y);
    const rows = dir > 0 ? column.rows : column.rows.slice().reverse();
    for (let i = 1; i < rows.length; i++) {
        const leaves = dir > 0 ? rows[i - 1].bottom - at.tall : rows[i - 1].top;
        const reaches = dir > 0 ? rows[i].top : rows[i].bottom - at.tall;
        if ((leaves - way.y) * dir > 0 && (y - reaches) * dir >= 0 && (reaches - leaves) * dir > 0) {
            leg(way, "climbs", { x: way.x, y: leaves });
            leap(way, { x: way.x, y: reaches }, rises);
        }
    }
    leg(way, "climbs", { x: way.x, y });
}

// How it hangs on a side: head the way it climbs (`dir`, 1 down), belly to the window, on its left
// side (-1) or right (1). The theme's profile faces left, belly down: mirrored for 1, then a
// quarter turn, clockwise for 1 and back for -1.
function clings(way, side, dir) {
    way.facing = side * dir;
    way.turn = side;
}

// How long a leg lasts at `pace`, its cells a second, before the theme's slowdown: a leap as long
// as falling its height takes, its `min` at least; a leg given its own `ms`, as a hold, that long.
function lasts(one, pace, at) {
    if (one.kind === "holds" || one.kind === "falls"
        || (one.kind === "climbs" && one.ms !== undefined)) {
        return one.ms;
    }
    if (one.kind === "leaps") {
        const fall = from => Math.sqrt((2 * Math.max(0, from - one.apex)) / at.cell / GRAVITY);
        const ms = (fall(one.from.y) + fall(one.to.y)) * MarginCat.MS;
        const flies = one.paced ? pace : ACROSS.flies;
        return Math.max(one.min ?? LEAPS_AT_LEAST, ms, ((one.crossed ?? 0) / flies) * MarginCat.MS,
            new Set(one.stages).size * (1 - (one.begun ?? 0)) * (one.paced ? SHOWN : ROUNDS));
    }
    const ground = Math.abs(one.to.x - one.from.x) + Math.abs(one.to.y - one.from.y);
    return (ground / at.cell / pace) * MarginCat.MS;
}

// Whether any of a leg can be seen on the screen, `across` by `height`.
function seen(one, at) {
    if (at.height === undefined) {
        return true;
    }
    const xs = [one.from.x, one.to.x];
    const ys = [one.from.y, one.to.y, one.apex ?? one.from.y];
    return Math.max(...xs) + at.wide > 0 && Math.min(...xs) < at.across
        && Math.max(...ys) + at.tall > 0 && Math.min(...ys) < at.height;
}

// Whether `beat` strides on from `was`, round a corner or straight on; one turning back on the
// other starts over, easing out and in, as it turns.
function joined(was, beat) {
    return was !== undefined && beat !== undefined
        && Boolean(STRIDING[was.kind] && STRIDING[beat.kind])
        && (was.to.x - was.from.x) * (beat.to.x - beat.from.x)
            + (was.to.y - was.from.y) * (beat.to.y - beat.from.y) >= 0;
}

// A way's legs as beats in time: its pace by all the ground it walks, an amble or a trot
// (MarginCat.pace()); its stride by that pace; the theme's slowdown on all of it but the ride,
// which niri's own clock already slows.
function timed(way) {
    const at = way.at;
    const slow = at.slowdown ?? 1;
    const walked = way.legs.filter(one => one.kind === "goes" || one.kind === "climbs")
        .reduce((all, one) =>
        all + Math.abs(one.to.x - one.from.x) + Math.abs(one.to.y - one.from.y), 0) / at.cell;
    const pace = MarginCat.pace(walked);
    // What its place steps by: its drawing's own pixels where the screen says them, else cells.
    const grain = at.grain ?? at.cell;
    // Whole cells, as it's drawn on them: a stride part of a cell long
    // would end some drawings a cell early, held for two cells' time.
    const stride = Math.min(Math.max(Math.ceil(pace * MarginCat.STRIDE_SECONDS - 1e-6),
        MarginCat.SHORTEST_STRIDE), MarginCat.LONGEST_STRIDE) * at.cell;
    // A walk eases in over its first stride from a standstill and out over its last, at
    // its pace between: each ramp its share of the leg's ground, costing time rather than
    // quickening, so no drawing is held for less than its stride. It keeps its pace through
    // a leg joined to another (VKCF3Z d1d1ead2), and set off mid-stride at it, not easing.
    // A climb eases the same, or its last part-stride, too quick to see, is a glide.
    const mid = STRIDING[way.legs[0]?.kind]?.includes(at.drawnIn) && Number.isFinite(at.drawnInto);
    const going = mid && at.drawnAtPace === true;
    const ramps = way.legs.map((one, i) => {
        const ground = Math.abs(one.to.x - one.from.x) + Math.abs(one.to.y - one.from.y);
        if (!STRIDING[one.kind] || ground === 0) {
            return [0, 0];
        }
        const ramp = Math.min(stride, ground / 2) / ground;
        const on = joined(way.legs[i - 1], one) || (i === 0 && going) || way.legs[i - 1]?.flows;
        return [on ? 0 : ramp, joined(one, way.legs[i + 1]) || way.legs[i + 1]?.flows ? 0 : ramp];
    });
    const natural = way.legs.map((one, i) => one.kind === "rides" ? 0
        : lasts(one, pace, at) * (1 + ramps[i][0] + ramps[i][1]));
    const unseen = way.legs.reduce((all, one, i) =>
        one.kind === "rides" || seen(one, at) ? all : all + natural[i], 0);
    const hurries = Math.min(1, UNSEEN / Math.max(unseen, 1));
    const beats = [];
    // Set off at its pace along a top, it has already walked the part of a cell it had gone
    // past where it was drawn (frame()'s past), so a walk begun again every frame, after a
    // seat that moves each one, keeps its pace where it covers less than a cell a frame,
    // rather than losing that part each time and standing still until its seat does. Never
    // as far as its first step, which its art takes whole steps short of where the leg ends
    // (Posed.onCells()), so its first frame is drawn where the last one was; and only a walk's,
    // whose ground is even in time where a climb's surges.
    const opens = way.legs[0];
    const over = opens ? (Math.abs(opens.to.x - opens.from.x)
        + Math.abs(opens.to.y - opens.from.y)) / grain % 1 : 0;
    const part = !going || opens.kind !== "goes" ? 0 : (grain / at.cell)
        * Math.max(0, Math.min((at.drawnPast ?? 0) / grain, (over > PART ? over : 1) - PART));
    const lead = (part / pace) * MarginCat.MS * slow * (part > 0 && !seen(opens, at) ? hurries : 1);
    let ends = -lead;
    for (const [i, one] of way.legs.entries()) {
        const ms = one.kind === "rides" ? one.ms
            : natural[i] * (seen(one, at) ? 1 : hurries) * slow;
        if (ms > 0) {
            const ground = Math.abs(one.to.x - one.from.x) + Math.abs(one.to.y - one.from.y);
            beats.push(Object.assign({}, one, { name: one.name ?? one.kind, begins: ends,
                ends: ends + ms, stride: STRIDING[one.kind] ? stride : 0, ramps: ramps[i],
                bounds: one.kind === "climbs"
                    ? one.bounds ?? Math.max(1, Math.round(ground / (BOUNDS * at.tall))) : 0 }));
            ends += ms;
        }
    }
    // Set off mid-stride into holds on the spot, it steps to their stands a pair at a time.
    Posed.standsFrom(beats, at.drawnIn, STRIDING.goes, SHOWN);
    const from = way.legs[0]?.from ?? { x: way.x, y: way.y };
    const route = { from, to: { x: way.x, y: way.y }, facing: way.facing, stride, beats, ends,
        cell: at.cell, grain, drawnIn: at.drawnIn ?? null, facedIn: at.facedIn ?? null };
    // Striding beats joined, a walk onto a climb or a climb onto a walk, stride on as one
    // round the corner, rather than each starting its strides over or holding a drawing
    // across a short one (joined()). One set off mid-stride holds the drawn stride for the
    // rest of its ground, so walks begun again and again stride by the ground; from a hold
    // seen SHOWN, or one held past its stride, at once.
    const carried = mid ? Math.min(at.drawnInto, 1) : 1;
    for (const [i, beat] of beats.entries()) {
        const was = beats[i - 1];
        beat.walked = joined(was, beat) ? was.walked + Math.abs(was.to.x - was.from.x)
            + Math.abs(was.to.y - was.from.y) : i === 0 ? (carried - 1) * stride : 0;
        beat.since = joined(was, beat) ? was.since : beat.begins;
        beat.joins = joined(beat, beats[i + 1]);
        beat.on = beat.joins || beats[i + 1]?.flows === true;
    }
    // A striding beat too short to be seen, joined to none before it, holds the pose before it:
    // if first, the stride it set off in, not a pose that would slide; those joined stride from it.
    for (const [i, beat] of beats.entries()) {
        const first = i === 0 && !mid && STRIDING.goes.includes(route.drawnIn);
        if ((first || (i > 0 && !STRIDING[beats[i - 1].kind])) && STRIDING[beat.kind]
            && beat.ends - beat.begins < SHOWN) {
            beat.held = first ? route.drawnIn : frame(route, beat.begins - 1e-6).pose;
            const on = beats.filter((one, j) => j > i && one.since === beat.since);
            const [held, since] = [on[0]?.walked, on[0]?.begins];
            for (const one of on) {
                Object.assign(one, { walked: one.walked - held, since });
            }
        }
    }
    return route;
}

// Where a way has it `t` ms in: its `x` and `y`, the top left of its box; its `pose` by the
// theme's name, or null for its own as it rides; its `turn`, a quarter turn clockwise (1) or
// back (-1) as it climbs; the way it's `facing`; the `beat` it's on, whether it's `aboard` a
// floating window there or `planted` where a drawing of it is set (Posed.rounding); striding,
// how far `into` its stride and whether `atPace`, between its ramps; and at its end, `done`.
function frame(route, t) {
    const beat = route.beats.find(one => t < one.ends);
    if (!beat) {
        return { x: route.to.x, y: route.to.y, pose: null, turn: 0, facing: route.facing,
            beat: "sits", done: true };
    }
    const spot = placed(route, beat, t);
    // No stride is seen alone (RSCH-20261113-24R2QV, finding 4): none but the one stopped
    // on starts in a beat's last SHOWN, and one too short for a stride goes on in the pose
    // it came in; joined to another, its last strides are that one's first, and into a leap
    // in its stride (`on`) it stops in none. It strides on from the stride drawn before.
    const strides = STRIDING[beat.kind];
    const counted = strides && t >= beat.since ? Posed.strode(beat, spot) : null;
    const last = beat.joins ? beat.ends : Math.max(beat.begins, beat.ends - SHOWN);
    const was = strides && route.beats[route.beats.findIndex(one => one.since === beat.since) - 1];
    const before = was ? was.held ?? was.pose : route.drawnIn;
    const walk = strides && { shown: SHOWN, last, since: beat.since, joins: beat.on,
        stops: HOLDS.turns, stand: strides.includes(before) ? before : HOLDS.turns,
        count: time => (time === t && counted !== null ? counted : strodeBy(route, beat, time)) };
    // Onto a side or off one, it's in each of the drawings that round the corner in turn, from
    // the share of them `begun` (Posed.remains); where one says its place (Posed.rounding), there.
    const stage = beat.stages?.[Math.min(beat.stages.length - 1, Math.floor(((beat.begun ?? 0)
        + (1 - (beat.begun ?? 0)) * Math.max(0, spot.p)) * beat.stages.length))];
    const pose = strides
        ? beat.held ?? Posed.striding(strides, walk, t)
        : stage?.pose ?? spot.leaps ?? beat.posed?.(t - beat.begins) ?? beat.pose ?? null;
    const ramps = beat.ramps ?? [0, 0];
    const half = (1 + ramps[0] + ramps[1]) / 2;
    // A stride held on the spot counts as a whole one walked once seen SHOWN, so a walk set off
    // from it steps on then, and holds it a stride before.
    const drawn = strides && !beat.held ? drawnFor(route, beat, t, { walk, pose, spot }) : null;
    const kept = beat.kept === pose ? Number(t - beat.begins >= SHOWN) : null;
    // Its drawing: a stride walked is the stride's or the one a step on from it; the stride
    // it stands in, held as it turns, thinks or settles, is its stand, and half turned as it
    // comes to a stand or a crouch from facing Joel or goes from one to, or turned about as
    // it turns from sat one way to the other (Posed.turning); any other pose its own.
    const stands = !strides && pose === HOLDS.turns && beat.kept !== pose;
    const stood = stands ? STAND : strides && !beat.held ? Posed.stepsOn(pose, drawn) : pose;
    const drawing = Posed.turning(route, beat, t, SHOWN) ?? stood;
    return { x: stage?.x ?? spot.x, y: stage?.y ?? spot.y, planted: stage?.x !== undefined,
        turn: stage?.turn ?? beat.turn, facing: stage?.facing ?? beat.facing, beat: beat.name,
        aboard: beat.aboard === true, done: false, into: drawn ?? kept, pose, drawing,
        clears: beat.clears === true, past: strides ? spot.past : 0, rest: Posed.remains(route, t),
        atPace: Boolean(strides) && spot.p >= ramps[0] / half && spot.p <= 1 - ramps[1] / half };
}

// How far into `pose`, drawn `t` ms in `walk` at `spot`, it is, in strides: since it began by
// the count, since it stepped on at `walk.last`, or since the last SHOWN began, if drawn then.
function drawnFor(route, beat, t, { walk, pose, spot }) {
    const strides = STRIDING[beat.kind];
    const counted = walk.count(Math.min(t, walk.last));
    const plain = strides[(counted + strides.indexOf(walk.stand) + 1) % strides.length];
    const ahead = pose === strides[(strides.indexOf(plain) + 1) % strides.length];
    const shown = Math.max(walk.since, walk.last - walk.shown);
    const on = route.beats.find(one => one.since === beat.since && shown < one.ends) ?? beat;
    const fromShown = t >= shown && t < walk.last && !walk.joins && Posed.striding(strides,
        walk, shown) === pose ? Posed.went(on, placed(route, on, shown)) : Infinity;
    const from = Math.min(fromShown, ahead ? Posed.went(beat, placed(route, beat, walk.last))
        : (counted - (pose === plain ? 0 : 1)) * beat.stride);
    const held = walk.joins && t > walk.last ? placed(route, beat, walk.last) : spot;
    return Math.max(0, Posed.went(beat, held) - from) / beat.stride;
}

// How many strides `beat` has taken by `time`, read on whichever beat
// it strides on through was drawn then, none before they began.
function strodeBy(route, beat, time) {
    const on = route.beats.find(one => one.since === beat.since && time < one.ends) ?? beat;
    return Posed.strode(on, placed(route, on, Math.max(time, beat.since)));
}

// Where `beat` of `route` has it `t` ms in, drawn, its share `p` of the beat
// and, in a leap, the pose its arc gives.
function placed(route, beat, t) {
    // A beat cut short out of sight (MarginCatStacked.js) keeps the pace of all of it.
    const whole = beat.lasts ?? beat.ends - beat.begins;
    const p = (t - beat.begins) / whole;
    const { from, to } = beat;
    let s = p;
    if (beat.kind === "rides") {
        s = beat.slide(t - beat.begins);
    } else if (beat.kind === "holds") {
        s = beat.ease ? MarginCat.easeOut(p) : p;
    } else if (beat.kind === "climbs") {
        // Each bound a surge and a grip, its pace about its mean.
        const turns = 2 * Math.PI * beat.bounds;
        s = MarginCat.paced(p - (SURGES * Math.sin(turns * p)) / turns, beat.ramps);
    } else if (beat.kind === "falls") {
        // As far as it falls by now, of all it falls, its slowdown aside.
        const drop = Math.abs(to.y - from.y);
        const seconds = (p * beat.ms) / MarginCat.MS;
        s = drop === 0 ? 1 : Math.min(fallen(beat.speed, seconds) / drop, 1);
    } else if (beat.kind === "goes") {
        s = MarginCat.paced(p, beat.ramps);
    } else if (beat.kind !== "leaps") {
        s = MarginCat.easeInOut(p);
    }
    const x = from.x + (to.x - from.x) * s;
    let y = from.y + (to.y - from.y) * s;
    let leaps = null;
    if (beat.kind === "leaps") {
        // A parabola through both ends and its apex, as a thing thrown.
        const rise = Math.sqrt(Math.max(0, from.y - beat.apex));
        const fall = Math.sqrt(Math.max(0, to.y - beat.apex));
        const peak = rise + fall === 0 ? 0.5 : rise / (rise + fall);
        y = beat.apex + (rise + fall) ** 2 * (p - peak) ** 2;
        leaps = Posed.aloft(t - beat.begins, whole, peak, SHOWN);
    }
    // A window carrying or pushing it keeps the window's pixels.
    if (beat.kind === "rides" || beat.pushed) {
        return { x, y, p, leaps, past: 0 };
    }
    // And how far `past` where it's drawn it has gone, the part of a step its art waits on.
    const on = { x: Posed.onCells(x, from.x, to.x, route.grain ?? route.cell),
        y: Posed.onCells(y, from.y, to.y, route.grain ?? route.cell) };
    return { x: on.x, y: on.y, p, leaps, past: Math.abs(x - on.x) + Math.abs(y - on.y) };
}
