// The margin cat's plays that move it, once Joel has left the keys
// (MarginCatPlays.js draws which, MarginCat.qml says when): a hop, a pounce
// at nothing it's sure of, and its ball of yarn rolling up, batted, pounced
// on and sent off (Joel, 2026-11-12: "bat balls of yarn and stuff", "proper
// smooth animations with character to them"). Each is a way of the walk's
// own beats (MarginCatWays.js), so it keeps the rules every way keeps
// (RSCH-20261113-24R2QV): its art lands in whole cells, a leap rises,
// tucks and falls, and no drawing shows for less than two frames at 60 Hz.
// The yarn keeps them too, on a track of its own beside the cat's beats.
// Imported as Games.
.pragma library
.import "MarginCat.js" as MarginCat
.import "MarginCatFalls.js" as Falls
.import "MarginCatPosed.js" as Posed
.import "MarginCatWays.js" as Ways

// How long each of its beats lasts, in ms at the theme's pace: the yarn
// rolling up as it sits, its ears going up, eyeing it (as long as it
// thinks, besides), the bat, watching it go, each wiggle before it leaps,
// holding it under a paw, sending it off, and looking about after a pounce.
// The yarn's roll in and its sending off take at least these, and longer
// from further off (FASTEST).
const ROLLS_IN = 1200;
const NOTICES = 140;
const EYES = 450;
const BATS = 200;
const WATCHES = 700;
const WIGGLES = 70;
const PINS = 360;
const SENDS = 1400;
const LOOKS = 500;
// A hop's crouch and landing (VKCF3Z, 5e211585), and how high it goes, in the cat's cells:
// five, ten rows of her drawing, a third of her height as she sits and as high as her gap
// has room for (Joel, 2026-12-14: "the cat's jump looks very low"; it was one, then three).
const HOP = { crouches: 220, lands: 160, rises: 5 };
// How far things go, in the cat's own cells: where the yarn stops beside
// its paws, how far a bat sends it, how far a pounce leaps, how high it
// leaps, and how much ground the yarn covers for each drawing of its roll,
// so it turns as it goes rather than sliding.
const NEAR = 2;
const KNOCKS = 7;
const POUNCES = 7;
const LEAPS_UP = 3;
const TURNS_EVERY = 2;
// The yarn comes from its window's column's edge, which may be hundreds of
// cells off, so it's set off as fast as this at most, in cells a ms, and
// slows from there; and however fast it goes, each drawing of its roll
// holds this long, two frames at 60 Hz (VKCF3Z, edf2b2c2).
const FASTEST = 0.2;
const HOLDS = 34;
// Its wiggle, back a cell and forth again, so many times.
const TIMES = 2;
// Her bat's drawings by the theme's names, a third of BATS each: her paw lifted, swung
// through the middle, and out low onto what she bats.
const SWIPE = ["pawRaised", "battingMid", "battingLeft"];
// Her stare's two drawings, her face turned to what lies by her paws and her tail's tip
// one way and the other, and about how long she's in each, in ms.
const STARE = ["eyeing", "eyeingSwish"];
const TWITCHES = 160;
// The yarn's drawings by the theme's names, each an eighth of a turn on from the last: it
// turns as a wheel does, one drawing on for each stretch it rolls left and one back for each
// it rolls right, and lies as it stopped.
const DRAWN = { turns: ["yarn", "yarnRollingA", "yarnRollingB", "yarnRollingC"] };
// A click on the yarn rolls it this many cells away from the click, by
// chance, slowing over FOLLOWS ms at the least, and the cat's bat after it
// sends it at most NUDGES more (VKCF3Z 73c59942).
const CLICKED = { least: 4, most: 8 };
const FOLLOWS = 600;
const NUDGES = 3;

// The room past each side of the cat from its `seat`, in logical pixels:
// to its window's column's ends and the screen's, and no further than
// what it `keeps` off on that side, each a stretch `from` and `to` across
// the screen (MarginCatLetters.js's kept): the corner's things, which say
// what's true, and the letters beside it and the puppy leaning on one,
// so nothing it plays with lands on them. Kept over its own window, a
// play needs no tile but the one under it, as a wander does.
function room(at) {
    if (!at.seat) {
        return null;
    }
    let low = Math.max(0, at.column?.left ?? 0);
    let high = Math.min(at.across, at.column ? at.column.left + at.column.width : at.across);
    for (const kept of at.keeps ?? []) {
        if (kept.from >= at.seat.x + at.wide / 2) {
            high = Math.min(high, kept.from);
        } else {
            low = Math.max(low, kept.to);
        }
    }
    return { left: at.seat.x - low, right: high - at.seat.x - at.wide };
}

// Its crouch a cell back from the way it plays, and its wiggle there,
// back a cell and forth again.
function gathers(way, dir) {
    const crouched = { x: way.x - dir * way.at.cell, y: way.y };
    Ways.holds(way, "crouches", MarginCat.CROUCHES, crouched);
    for (let i = 0; i < TIMES; i++) {
        Ways.holds(way, "wiggles", WIGGLES, { x: crouched.x - dir * way.at.cell, y: way.y });
        Ways.holds(way, "wiggles", WIGGLES, crouched);
    }
}

// Her bat at what lies by her paws, a beat of `way` held BATS: her paw comes up, swings
// through and goes out low onto it, a drawing after a drawing by the clock at the theme's
// slowdown, where it was out low from nowhere (Joel, 2026-12-15: "the batting does not
// look like her paw is attached to her"). The beat after it sets the paw down (setsDown()).
// Walked up to what she bats she's half turned first (Posed.ends), and swings in what's left.
function bats(way) {
    const turns = Posed.goesAlong(way.legs[way.legs.length - 1], way.facing) ? Posed.HALF_TURNS : 0;
    const each = (BATS * (way.at.slowdown ?? 1) - turns) / SWIPE.length;
    const drawn = into => Math.floor(Math.max(0, into - turns) / each + 1e-6);
    Ways.leg(way, "holds", way, { name: "bats", pose: SWIPE[2], ms: BATS, ease: null,
        posed: into => SWIPE[Math.min(SWIPE.length - 1, drawn(into))] });
}

// The beat `way` was last given opens on her paw lifted, as long as a drawing of her bat,
// as she sets down the paw she batted or pinned with, and is drawn in `then` from there,
// or as its own pose.
function setsDown(way, then) {
    const beat = way.legs[way.legs.length - 1];
    const each = (BATS / SWIPE.length) * (way.at.slowdown ?? 1);
    beat.posed = into => (into < each ? SWIPE[0] : then ?? beat.pose);
}

// The beat `way` was last given, she has her eye on what lies by her paws: her face turned
// to it and down, and her tail's tip twitching, each of the two drawings about TWITCHES
// and as long as every other, so none is cut short at the beat's end (Joel, 2026-12-14:
// "action in every part of her body"; she stared straight out past it).
function stares(way) {
    const beat = way.legs[way.legs.length - 1];
    const each = (beat.ms / Math.max(1, Math.round(beat.ms / TWITCHES))) * (way.at.slowdown ?? 1);
    beat.posed = into => STARE[Math.floor(into / each + 1e-6) % STARE.length];
}

// A play's way timed, with what it is, the way it plays and the yarn's
// track by the cat's beats, for frame().
function played(kind, way, dir, yarn) {
    return Object.assign(Ways.timed(way), { kind, way: dir, yarn: yarn ?? null });
}

// The yarn: rolling out from `gone`, just behind its room's edge, to lie
// `near` its paws as it sits, batted on to `knocked` as it watches, lying
// there as it leaps on it, and sent back behind the edge to `gone`; drawn
// only `within` its room, so it comes out from behind the edge and goes
// back behind it, never appearing or going in open space (VKCF3Z,
// edf2b2c2). Its track by the cat's beats; lying, it faces the way it
// last rolled, `dir` once batted. Its `thread` is held at the edge it
// came out from (threadFrom).
function yarnOf({ gone, near, knocked }, dir, within) {
    const lies = (still, facing) => ({ from: still, to: still, facing });
    return {
        within,
        thread: threadFrom(within, dir),
        tracks: {
            waits: { from: gone, to: near }, notices: lies(near, -dir), eyes: lies(near, -dir),
            bats: lies(near, -dir), watches: { from: near, to: knocked },
            crouches: lies(knocked, dir), wiggles: lies(knocked, dir),
            leaps: lies(knocked, dir), lands: lies(knocked, dir), pins: lies(knocked, dir),
            sends: { from: knocked, to: gone }
        }
    };
}

// Where the yarn's thread is held: the edge of its room, `within`, that it rolls out from
// behind as it comes the way `dir` plays. The ball pays its thread out from there, so the
// thread lies from that edge to the ball however far it's rolled, and winds back up as it
// rolls back (Joel, 2026-12-14: "having a trailing string that stsays the same length makes
// no sense"; the thread was a few pixels drawn on the ball).
function threadFrom(within, dir) {
    return dir > 0 ? within.right : within.left;
}

// Where the thread of a `yarn` (a frame's) lies across its room, in pixels from the room's
// left edge as the screen `snap`s each to its own pixels: from its `x`, `width` on, between
// the edge it's held at and under the ball's middle, the ball `size` across; and whether it's
// held at the right (`fromRight`), where its squares are laid from. Behind its edge still,
// the ball has none of it lying in the room.
function threadLaid(yarn, size, snap) {
    const left = snap(yarn.within.left);
    const held = snap(yarn.thread) - left;
    const paysOut = snap(yarn.x) + size / 2 - left;
    return { x: Math.min(held, paysOut), width: Math.abs(held - paysOut),
        fromRight: held > paysOut };
}

// How long the yarn takes to roll `cells`, slowing as it goes: `least`, or
// longer where that would set it off faster than FASTEST.
function rolls(cells, least) {
    return Math.max(least, (2 * cells) / FASTEST);
}

// A play from where the cat sits, `at`: its `seat`, the `column` under it,
// the screen's `across` and `height`, what it `keeps` off (room), its
// art's `cell`, its `wide` and `tall`, how
// long it thinks (`pause`) and the theme's `slowdown`, as a walk takes them
// (MarginCatPaths.js). `kind` is "hop", five cells straight up from a crouch,
// landing crouched where it sat; "pounce", a leap at nothing it's sure of;
// or "yarn". It plays toward the more room, and is null where there's too
// little for it, so the scene moves on. It ends where it lands, facing the
// way it played; the scene walks it back from there.
function play(kind, at) {
    const spare = room(at);
    if (spare === null) {
        return null;
    }
    const c = at.cell;
    // It begins turned the way it sat (`at.facedIn`), so it only turns about to play.
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    if (kind === "hop") {
        Ways.holds(way, "crouches", HOP.crouches);
        Ways.leap(way, at.seat, HOP.rises, "hops");
        Ways.holds(way, "lands", HOP.lands);
        return played(kind, way, 0);
    }
    const dir = spare.right >= spare.left ? 1 : -1;
    const ahead = dir > 0 ? spare.right : spare.left;
    const behind = dir > 0 ? spare.left : spare.right;
    const x = at.seat.x;
    // The yarn, drawn as wide as the cat, needs room to lie, be batted on and sent a roll
    // further.
    const needs = kind === "yarn" ? (NEAR + KNOCKS + TURNS_EVERY) * c + at.wide : POUNCES * c;
    if (behind < 2 * c || ahead < needs) {
        return null;
    }
    // Where something `cells` past the cat's side would put its own left,
    // and how far past it the yarn is wholly behind its room's edge.
    const past = cells => (dir > 0 ? x + at.wide + cells * c : x - at.wide - cells * c);
    const far = Math.floor(ahead / c) + 1;
    const within = { left: x - spare.left, right: x + at.wide + spare.right };
    const yarn = kind === "yarn"
        ? yarnOf({ gone: past(far), near: past(NEAR), knocked: past(NEAR + KNOCKS) }, dir, within)
        : null;
    // A pounce lands seven cells on; on the yarn, its front half over the yarn's drawing, so
    // its front paws are on the ball, which lies in the middle of its square.
    const lands = yarn ? yarn.tracks.watches.to - dir * (at.wide / 2) : x + dir * POUNCES * c;
    if (yarn) {
        Ways.holds(way, "waits", rolls(far - NEAR, ROLLS_IN));
    }
    way.facing = dir;
    Ways.holds(way, "notices", NOTICES);
    Ways.holds(way, "eyes", EYES + (at.pause ?? 0));
    if (yarn) {
        stares(way);
        bats(way);
        Ways.holds(way, "watches", WATCHES);
        setsDown(way, "lookingAbout");
    }
    gathers(way, dir);
    Ways.leap(way, { x: lands, y: at.seat.y }, LEAPS_UP);
    Ways.holds(way, "lands", MarginCat.LANDS);
    if (yarn) {
        Ways.holds(way, "pins", PINS);
        Ways.holds(way, "sends", rolls(far - NEAR - KNOCKS, SENDS));
        setsDown(way);
    } else {
        Ways.holds(way, "looks", LOOKS);
    }
    return played(kind, way, dir, yarn);
}

// Its yarn by a click on the cat, `at` as play() takes it (Joel,
// 2026-11-12: "i want to be able to also use my mouse to engage with my
// animals."): rolling in from behind its column's edge toward the more
// room, as the play's does, never appearing at rest, to lie NEAR its paws
// as it notices and eyes it. It sits as it sat, and the yarn `rests` there
// once it's done, for a click on it (chase), with no timer and nothing
// drawn till then. Null where the yarn has no room to lie.
function fetch(at) {
    const spare = room(at);
    if (spare === null) {
        return null;
    }
    const c = at.cell;
    const dir = spare.right >= spare.left ? 1 : -1;
    const ahead = dir > 0 ? spare.right : spare.left;
    if (ahead < (NEAR + 1) * c + at.wide) {
        return null;
    }
    const x = at.seat.x;
    const past = cells => (dir > 0 ? x + at.wide + cells * c : x - at.wide - cells * c);
    const far = Math.floor(ahead / c) + 1;
    const near = past(NEAR);
    const lies = { from: near, to: near, facing: -dir };
    const within = { left: x - spare.left, right: x + at.wide + spare.right };
    const yarn = {
        within,
        thread: threadFrom(within, dir),
        tracks: { waits: { from: past(far), to: near }, notices: lies, eyes: lies },
        rests: { x: near, facing: -dir }
    };
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    Ways.holds(way, "waits", rolls(far - NEAR, ROLLS_IN));
    way.facing = dir;
    Ways.holds(way, "notices", NOTICES);
    Ways.holds(way, "eyes", EYES + (at.pause ?? 0));
    stares(way);
    return played("fetch", way, dir, yarn);
}

// A click on its yarn, lying at `yarn` ({ x, facing }, turned and its thread held as
// frame() last said), on its `side` of
// the yarn (-1 its left, 1 its right), as the cat sits at `at`: the yarn
// rolls 4 to 8 cells away from the click by `chance` (0 to 1), slowing, as
// the cat's eyes follow it; never past a cell short of its room's ends, nor
// nearer the cat than NEAR. The cat walks up to it, NEAR short, where it's
// further off, and bats it on a few cells more, or, with no room for that,
// eyes it; then it sits, the yarn lying where it went, till the next click
// (VKCF3Z 73c59942: "Clicks are not a game loop"). Null where the yarn
// can't roll a cell that way.
function chase(at, yarn, side, chance) {
    const spare = room(at);
    if (spare === null || !yarn) {
        return null;
    }
    const c = at.cell;
    const x = at.seat.x;
    const within = { left: x - spare.left, right: x + at.wide + spare.right };
    const dir = side < 0 ? 1 : -1;
    // The yarn's left may go from a cell inside its room to a cell short of
    // its far end, and no nearer the cat than NEAR.
    const toward = yarn.x >= x ? 1 : -1;
    const low = Math.max(within.left + c, toward > 0 ? x + at.wide + NEAR * c : -Infinity);
    const high = Math.min(within.right - at.wide - c,
        toward < 0 ? x - at.wide - NEAR * c : Infinity);
    const free = Math.floor((dir > 0 ? high - yarn.x : yarn.x - low) / c + 1e-6);
    const wanted = CLICKED.least + Math.round(chance * (CLICKED.most - CLICKED.least));
    const cells = Math.min(wanted, free);
    if (cells < 1) {
        return null;
    }
    const rolledTo = yarn.x + dir * cells * c;
    const lies = (still, facing) => ({ from: still, to: still, facing });
    const tracks = { follows: { from: yarn.x, to: rolledTo } };
    const way = Ways.begun(Object.assign({}, at, { facing: toward }), at.seat);
    Ways.holds(way, "follows", rolls(cells, FOLLOWS));
    const stands = rolledTo - toward * (NEAR * c + at.wide);
    if (toward * (stands - x) > 1e-6) {
        Ways.goes(way, stands, at.seat.y);
        tracks.goes = lies(rolledTo, dir);
    }
    // A bat sends it on, away from the cat, short of its room's end.
    const onward = Math.floor((toward > 0 ? within.right - at.wide - c - rolledTo
        : rolledTo - within.left - c) / c + 1e-6);
    const nudges = Math.min(NUDGES, onward);
    let restsAt = rolledTo;
    let restsFacing = dir;
    if (nudges >= 1) {
        restsAt = rolledTo + toward * nudges * c;
        restsFacing = toward;
        tracks.bats = lies(rolledTo, dir);
        tracks.watches = { from: rolledTo, to: restsAt };
        bats(way);
        Ways.holds(way, "watches", rolls(nudges, WATCHES));
        setsDown(way, "lookingAbout");
    } else {
        tracks.eyes = lies(rolledTo, dir);
        Ways.holds(way, "eyes", EYES);
        stares(way);
    }
    const kept = yarn.within ?? within;
    return played("chase", way, toward, {
        within: kept, tracks, rests: { x: restsAt, facing: restsFacing },
        thread: yarn.thread ?? threadFrom(kept, toward), turn: yarn.turn ?? 0
    });
}

// Let go of by Joel's hand at `at.seat`, `at` as play() takes it with its
// `air` under it (Joel, 2026-11-12: "i want to be able to also use my
// mouse to engage with my animals."): on the instant, it twists from its
// held drawing into the falling one and falls, as a leap's last third
// does, straight down to the nearest edge under it of `cols` (columns())
// or of the `floats` (MarginCatFloats.js's of()), a window's top or the
// gap between two, or to the screen's bottom, never rising to one; then
// lands, flicks an ear, and sits where it landed, for the keys to walk it
// on from (VKCF3Z, 9ead6710). Over a window's face, that's the next
// window's top or the floor. `landsOn` says what it landed on, a column's
// window or a floating one, `floats` or not, with its window's `id`, or
// null for the floor.
function drop(at, cols, floats) {
    const ledges = (cols ?? []).concat((floats ?? []).map(one => ({
        left: one.left, right: one.right, top: one.top, bottom: one.bottom,
        rows: [{ top: one.top, bottom: one.bottom, id: one.id }], floats: true
    })));
    const lands = Falls.under(at.seat, ledges, at, 0);
    const way = Ways.begun(Object.assign({}, at, { facing: at.facedIn ?? 0 }), at.seat);
    if (lands.y > at.seat.y + 1e-6) {
        Ways.falls(way, { x: at.seat.x, y: lands.y });
    }
    Ways.holds(way, "lands", MarginCat.LANDS);
    Ways.holds(way, "looks", LOOKS);
    return Object.assign(played("drop", way, 0), {
        landsOn: lands.c < 0 ? null : { floats: ledges[lands.c].floats === true,
            id: ledges[lands.c].rows[lands.row]?.id ?? null }
    });
}

// How far a ball of yarn has rolled `p` of the way through its beat, as
// rolling slows it at a steady rate: from its fastest as it's set off to
// still as it gets there. The theme's ease-out is steeper, and had it
// cover two cells in under two frames at 60 Hz, then creep.
function rolled(p) {
    return 1 - (1 - p) * (1 - p);
}

// The track a play's thing is on over `beat`: the beat's own, or the one the play holds by the
// beat's name; null where it has none.
function tracked(playing, beat) {
    return beat.track ?? playing.yarn.tracks?.[beat.name] ?? null;
}

// How much ground each drawing of a thing's going covers on `track` over `beat`, in pixels:
// TURNS_EVERY cells, or more where it's set off so fast that a drawing would show for less
// than HOLDS ms; it only slows from there.
function stretch(track, beat, c) {
    const fastest = (2 * Math.abs(track.to - track.from)) / (beat.ends - beat.begins);
    return Math.max(TURNS_EVERY * c, Math.ceil((fastest * HOLDS) / c) * c);
}

// How many stretches of `every` a thing has behind it `gone` pixels along: it changes drawing
// just past each, so never on the cell it stops on.
function stretches(gone, every) {
    return Math.max(0, Math.ceil(gone / every - 1e-6) - 1);
}

// How far the ball had turned as the beat numbered `upTo` began, in eighths of a turn from
// where the play found it (`turn`, as a click's play is handed it): one on for each stretch
// it rolled left in the beats before and one back for each it rolled right, as a wheel
// turns on the ground, so it lies as it stopped and sets off from how it lay.
function wound(playing, upTo) {
    let turn = playing.yarn.turn ?? 0;
    for (const one of playing.beats.slice(0, upTo)) {
        const track = tracked(playing, one);
        if (track && track.to !== track.from) {
            turn -= Math.sign(track.to - track.from)
                * stretches(Math.abs(track.to - track.from), stretch(track, one, playing.cell));
        }
    }
    return turn;
}

// Where a play has the cat `t` ms in, as Ways.frame says, and its `yarn`, or the butterfly in
// its place (MarginCatChases.js): its left `x` and `y`, its drawing by the theme's name, the
// way it faces and the room it's drawn `within`; null where the play has none, or is done, but
// where a click's play leaves it lying (`rests`). Its track is its beat's own, or the one the
// play holds by the beat's name, and its drawings the ones the play names (`drawn`), the
// yarn's where it names none. A thing that `turns`, as the yarn does, is in the drawing it's
// turned to (wound), never mirrored, since its light stays where the lamp is, and says how
// far it's `turn`ed and where its `thread` is held. Any other is in its `still` drawing
// lying, or its `fanned` one through each stretch of the play its `fans` name, facing the
// way it last went, and in its `moving` ones by turns going, a drawing a
// stretch, or each about `beats` ms where it says so, a flight a whole number of times
// through them, so its first is never the one it rested in; one that `flies` is lifted so
// many cells off the ground between where it sets off and where it comes down, quickly up
// and quickly down, in whole cells, and stays up at the end of a track it's `aloft` at, the
// end behind its room's edge, so it flies in and off rather than along the ground.
function frame(playing, t) {
    const now = Ways.frame(playing, t);
    const yarn = playing.yarn;
    const at = yarn ? playing.beats.findIndex(one => t < one.ends) : -1;
    const beat = at < 0 ? null : playing.beats[at];
    const track = beat ? tracked(playing, beat) : null;
    const rests = yarn && !beat ? yarn.rests : null;
    if (!track && !rests) {
        return Object.assign(now, { yarn: null });
    }
    const drawn = yarn.drawn ?? DRAWN;
    const fanned = (yarn.fans ?? []).some(([from, to]) => t >= from && t < to);
    const still = fanned ? drawn.fanned : drawn.still;
    const c = playing.cell;
    const many = drawn.turns?.length ?? 0;
    const turned = turn => ({ pose: drawn.turns[((turn % many) + many) % many], facing: -1,
        turn: ((turn % many) + many) % many, thread: yarn.thread });
    if (rests) {
        const looks = many ? turned(wound(playing, playing.beats.length))
            : { pose: still, facing: rests.facing };
        return Object.assign(now, { yarn: Object.assign(
            { x: rests.x, y: playing.from.y, within: yarn.within }, looks) });
    }
    const p = (t - beat.begins) / (beat.ends - beat.begins);
    const along = track.from + (track.to - track.from) * rolled(p);
    const x = Posed.onCells(along, track.from, track.to, playing.grain ?? c);
    const way = Math.sign(track.to - track.from);
    const turns = stretches(Math.abs(x - track.from), stretch(track, beat, c));
    const up = track.aloft === "from" ? Math.max(p, 0.5)
        : track.aloft === "to" ? Math.min(p, 0.5) : p;
    const lift = way !== 0 && drawn.flies
        ? Math.round(drawn.flies * (1 - (2 * up - 1) ** 4)) * c : 0;
    const each = drawn.beats ? drawn.beats * drawn.moving.length : 0;
    const through = each ? Math.max(1, Math.round((beat.ends - beat.begins) / each)) : 0;
    const shown = each ? Math.floor(Math.min(p, 1 - 1e-9) * through * drawn.moving.length)
        : turns;
    const looks = many ? turned(wound(playing, at) - way * turns)
        : { pose: way !== 0 ? drawn.moving[shown % drawn.moving.length] : still,
            facing: way !== 0 ? way : track.facing };
    return Object.assign(now, { yarn: Object.assign(
        { x, y: playing.from.y - lift, within: yarn.within }, looks) });
}
