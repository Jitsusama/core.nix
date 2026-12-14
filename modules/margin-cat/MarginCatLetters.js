// What the margin's cat shares her ledge with (Joel, 2026-12-14, of the
// letters, the puppy and the corner's things: "i actually like that quite
// a bit more than what i have now"): a letter for each thing that's for
// him, lying in a row on her ground line beside her seat, whole and never
// overlapped, so they count at a glance; the puppy on duty, up on its hind
// legs with its forepaws on the letter nearest her, while somebody waits
// on his answer to one; and the corner the made things stand in, which her
// room ends before. The margin says how many letters and whether one is
// waited on (modules/quickshell/MarginSays.qml), already held back while he
// types; this works out where each lies, when it's laid and how it comes
// and goes: up from behind the windows' edge and back down behind it, as
// the corner's things do, nothing sliding along and nothing blinking.
// MarginCatLedge.qml draws what it says. Imported as Letters.
.pragma library
.import "MarginCat.js" as MarginCat

// A drawing's side, in its own pixels, the cat's and every made thing's.
const SQUARE = 32;
// What's clear in that square around a made thing and the puppy, each
// drawn 24 square and stood in it on the ground line: the columns each
// side of it, and the rows over it.
const BESIDE = 4;
const OVER = 8;
// Where a letter's ink lies in its drawing (modules/theme/things.nix):
// from its `left` column to its `right`, and `tall` on the ground line.
const INK = { left: 7, right: 24, tall: 11 };
// The row, in drawing pixels along the ledge from her middle: the first
// letter's drawing begins FIRST past it, and each next NEXT past the last,
// its ink and a pixel of air. Leaning, the puppy's drawing begins LEANS
// past the first letter's, so its forepaws rest on that letter's top
// edge, and the letter after the puppy PAST the first's, a pixel of air
// between the puppy's tail and its outline, as the letters have between
// them. On all fours, as it comes, bows and goes, its drawing begins
// STANDS past the first letter's, its nose at that letter's edge and the
// letter whole before it: over the letter its head hid the flap and the
// seal, and what was left read as a blank card. No more than MOST lie
// there: past four a row is counted, not seen.
const FIRST = 14;
const NEXT = 19;
const LEANS = 10;
const STANDS = 20;
const PAST = 32;
const MOST = 4;
// How far the puppy reaches from her middle on all fours, to the end of
// what's drawn of it: its room, which the row needs to have it at all.
const PUPPY = FIRST + STANDS + SQUARE - BESIDE;
// How far short of the corner's things her room ends, in drawing pixels:
// what they stand apart by themselves (modules/quickshell/Marks.js).
const CLEAR = 4;
// How far short of the row what she plays with stops: one of her cells.
const SHY = 2;

// The puppy on duty, by the theme's names for its drawings: a letter in
// its mouth as it comes, bowing as it sets the letter down and as it takes
// its leave, and up on its hind legs between, its forepaws on the letter.
const CARRYING = "puppyCarrying";
const BOWING = "puppyBowing";
const LEANING = "puppyPawsUp";
// How long it stands with the letter in its mouth once it's up, how long
// it bows setting it down, and how long it bows before it goes, in ms at
// the theme's pace: each long enough to be read as what it is, and all of
// its coming under a second and a half.
const CARRIES = 450;
const SETS = 220;
const BOWS = 500;

// The corner the made things stand in on a screen `across` wide, from
// `at`: the `gap` the windows leave above them, how far `inside` the
// windows' right edge the corner keeps, both in logical pixels, how `wide`
// the things stand in a row, in drawing pixels (MarginSays.corner), and
// each drawing pixel's size, `pixel`. Across from `from`, CLEAR short of
// their first ink, and down to `below`, the gap's depth; null with nothing
// standing there.
function corner(at) {
    if (!(at.wide > 0)) {
        return null;
    }
    return {
        from: at.across - at.gap - at.inside - (at.wide + CLEAR) * at.pixel,
        below: at.gap
    };
}

// Where each of `count` letters' drawings begins along the ledge, in
// drawing pixels from her middle, laid `past` the puppy or closed up.
function places(count, past) {
    const found = [];
    for (let i = 0; i < Math.min(count, MOST); i++) {
        found.push(i === 0 ? FIRST : found[i - 1] + (i === 1 && past ? PAST : NEXT));
    }
    return found;
}

// How far the row reaches from her middle, in drawing pixels: to the last
// letter's ink, or the puppy's drawing where that's further; none for none.
function reach(count, duty) {
    const row = places(count, duty);
    if (row.length === 0) {
        return 0;
    }
    return Math.max(row[row.length - 1] + INK.right + 1, duty ? PUPPY : 0);
}

// The most letters that lie whole within `room` drawing pixels of her
// middle, with the puppy among them or without.
function most(room, duty) {
    let count = MOST;
    while (count > 0 && reach(count, duty) > room) {
        count -= 1;
    }
    return count;
}

// The row as it lies beside her, from `at`: her `seat`, { x, y }, and how
// `wide` and `tall` she is, in logical pixels; each drawing pixel's size,
// `pixel`, and the `air` under her feet; the `column` under her, the
// screen's width `across` and the `corner` (corner()); how many letters
// the margin says (`count`), whether the puppy is on `duty`, and whether
// the row is laid `past` it now. It lies on her right, or on her left
// where only that has the room, within her window's top, the screen and
// short of the corner, and where neither has it all, as many as lie whole
// on the side with more, the puppy with them or none. With some of it up
// it keeps the `side` it's on (1 her right, -1 her left, 0 for either),
// so a count that changes moves nothing across her.
//
// It gives the `side`, how many `fit`, where each of those `letters`'
// drawings begins, and where each of the `places` a letter may lie in
// begins as the row is laid now, so one taken away goes down where it
// lay; the `puppy`'s place, where it `leans`, where it `stands` and the
// way it faces, or null with no room for it; the `y` they share with
// her, how far a `letter` and the `puppy` each `sinks` to be wholly
// behind the windows' `edge`, and the stretch the row `spans` across the
// screen, SHY short of its ink, which nothing she plays with crosses;
// null where she has no seat.
function laid(at) {
    if (!at.seat) {
        return null;
    }
    const middle = at.seat.x + at.wide / 2;
    const cornered = at.corner && at.seat.y < at.corner.below;
    const low = Math.max(0, at.column?.left ?? 0);
    const high = Math.min(at.across, at.column ? at.column.left + at.column.width : at.across,
        cornered ? at.corner.from : Infinity);
    const room = { "1": (high - middle) / at.pixel, "-1": (middle - low) / at.pixel };
    const asked = Math.min(Math.max(at.count, 0), MOST);
    const all = reach(asked, at.duty);
    const roomier = room[1] >= room[-1] ? 1 : -1;
    const side = at.side || (room[1] >= all ? 1 : room[-1] >= all ? -1 : roomier);
    const fit = Math.min(asked, most(room[side], at.duty));
    const from = begins => (side > 0 ? middle + begins * at.pixel
        : middle - (begins + SQUARE) * at.pixel);
    const far = reach(fit, at.duty || at.past);
    const near = FIRST + INK.left - SHY;
    return {
        side,
        fit,
        y: at.seat.y,
        edge: at.seat.y + at.tall + at.air,
        sinks: { letter: INK.tall * at.pixel + at.air,
            puppy: (SQUARE - OVER) * at.pixel + at.air },
        letters: places(fit, at.past).map(from),
        places: places(most(room[side], at.past), at.past).map(from),
        puppy: room[side] >= PUPPY ? { leans: from(FIRST + LEANS),
            stands: from(FIRST + STANDS), facing: -side } : null,
        spans: fit === 0 ? null : side > 0
            ? { from: middle + near * at.pixel, to: middle + far * at.pixel }
            : { from: middle - far * at.pixel, to: middle - near * at.pixel }
    };
}

// What she keeps off from her `seat` as she plays and wanders (Games.room,
// Plays.wander): the `corner`, where she's in its gap, across to the
// screen's edge at `across`, and the stretch her row `spans` (laid()).
function kept(seat, across, cornered, spans) {
    const found = [];
    if (seat && cornered && seat.y < cornered.below) {
        found.push({ from: cornered.from, to: across });
    }
    if (spans) {
        found.push(spans);
    }
    return found;
}

// Whether something `wide` at `x` lies on any of what she keeps off.
function covers(keeps, x, wide) {
    return (keeps ?? []).some(one => x < one.to && x + wide > one.from);
}

// Her seat on the screen's floor, from her `place` and `at`: where her
// workspace is `emptied` she has no window to sit on and sits `still` on
// the bottom of a screen `height` high, she `tall`; null anywhere else.
// What's for him is for him with nothing open (Joel, 2026-12-14: "i need
// to have some indication that something needs me"), so the row lies
// beside her there too, up from below the screen's own edge.
function floor(place, at) {
    const rests = place && at.emptied && at.still && Math.abs(place.y + at.tall - at.height) < 0.5;
    return rests ? { x: place.x, y: place.y } : null;
}

// Where the row lies, from where it was `laidAt` (null for nowhere) and
// what she does `now`: it lies beside her `home`, her seat on the window
// she sits on or on the floor (floor()), and comes there once she's
// `sitting` at it. It stays while
// that seat does, whatever she plays from it, a hop, her yarn, a wander
// and back (Joel, 2026-12-14: "i don't want to disable the animals
// playing"), and goes as she leaves it: `departing` for another window,
// `moving` between workspaces, `held` in his hand or `landed` where he let
// her go, `riding` her window as niri scrolls it, or her seat moved under
// her, which she walks to before it's laid again.
function holds(laidAt, now) {
    const gone = now.departing || now.moving || now.held || now.landed || now.riding;
    if (!now.home || !now.place || gone) {
        return null;
    }
    if (laidAt && there(laidAt, now.home)) {
        return laidAt;
    }
    return now.sitting && there(now.place, now.home) ? { x: now.home.x, y: now.home.y } : null;
}

// Whether two places are one, to half a pixel.
function there(one, other) {
    return Math.abs(one.x - other.x) < 0.5 && Math.abs(one.y - other.y) < 0.5;
}

// Where the row is `laid` and where it's `drawn`, from where each `was`
// and whether anything of it is `up`, as she does what she does `now`
// (holds()), and whether it's laid `here`, where it's drawn, so it may
// come up. Her seat moved with her sitting on it, as a window dragged
// carries her, the row goes with her at once. Laid anywhere else, it's
// drawn where it lay until it has gone down there, and only then where
// she sits now, so nothing crosses the ledge to follow her.
function lays(was, now) {
    const held = holds(was.laid, now);
    const carried = was.laid !== null && held !== null;
    const drawn = !was.up || carried ? held : was.drawn;
    return { laid: held, drawn, here: held !== null && drawn !== null && there(held, drawn) };
}

// The ledge with nothing on it: how far `up` each letter's place is, from
// 0, wholly behind the edge, to 1, lying; whether the row is laid `past`
// the puppy; the puppy, its `pose` and how far `up`, or null; whether
// the puppy has `met` this duty, brought its letter and set it down; and
// the `side` of her the row is up on, 0 with nothing up.
function bare() {
    return { up: [0, 0, 0, 0], past: false, puppy: null, met: false, side: 0 };
}

// Whether nothing of the row is up.
function down(stands) {
    return shown(stands.up) === 0 && stands.puppy === null;
}

// What's wanted of the ledge as it `stands` (shows()): whether it's laid
// `here` beside her, the puppy on `duty`, and how many letters on which
// side. With some of it up it keeps the side it's on, as it's laid there
// (`rows.held`, laid() on that side); with nothing up, or the puppy
// coming, before which every letter goes down, it's laid afresh
// (`rows.free`, laid() on either).
function wants(stands, here, duty, rows) {
    const fresh = down(stands) || (duty && stands.puppy === null);
    const lay = fresh ? rows.free : rows.held;
    return { laid: here, count: here ? lay?.fit ?? 0 : 0, duty, side: lay?.side ?? 0 };
}

function lying(count) {
    return bare().up.map((_, place) => (place < count ? 1 : 0));
}

// How the ledge gets from how it stands, `from` (bare(), or frame() of
// the showing under way), to what's `wanted`: how many letters lie
// (`count`, as many as fit) and on which `side` of her (her right, said
// none), whether the puppy is on `duty`, and whether the row is `laid`
// beside her at all (holds()). `at` gives how long a
// thing `rises` and `sinks`, in ms, and the theme's `slowdown`. Its
// `stages`, in turn, each from one standing to the next over its time,
// and how it stands once they're `done`.
//
// A letter rises where it lies and sinks where it lay, the last first.
// The puppy comes for an ask that's waiting on him: any letters lying go
// down, it comes up carrying one, stands a moment, bows to set it down
// nearest her, and is up with its forepaws on it as the rest come up past
// it. It stays until he answers or sends it off: then the letters past it
// go down, it bows, goes down itself, and they come up closed to the
// first. Where the row was down, as she walked to another window, it
// comes up as it stood, the puppy leaning already, since it brings a
// letter once. Not laid, everything goes down at once, with no bow. The
// row takes the side wanted only as it comes up from nothing.
function shows(from, wanted, at) {
    const stages = [];
    let now = copied(from);
    let t = 0;
    const side = wanted.side ?? 1;
    if (down(now)) {
        now.side = wanted.laid ? side : 0;
    }
    const slow = at.slowdown ?? 1;
    // A stage: what's so from its start (`sets`), and how far up each is
    // by its end (`to`). One that takes no time only changes how it stands.
    const stage = (name, ms, sets, to) => {
        const begun = Object.assign(copied(now), sets ?? {});
        const ended = copied(begun);
        ended.up = to?.up ?? ended.up;
        if (to?.puppy !== undefined && ended.puppy !== null) {
            ended.puppy.up = to.puppy;
        }
        if (ms > 0) {
            stages.push({ name, begins: t, ends: t + ms, from: begun, to: ended });
            t += ms;
        }
        now = ended;
    };
    const posed = pose => ({ puppy: { pose, up: now.puppy?.up ?? 0 } });
    const moves = to => (same(now.up, to) ? 0 : shown(to) > shown(now.up) ? at.rises : at.sinks);
    const count = wanted.laid ? Math.min(Math.max(wanted.count, 0), MOST) : 0;
    const duty = wanted.duty && count > 0;
    if (!wanted.laid) {
        const up = shown(now.up) > 0 || now.puppy !== null;
        stage("goes", up ? at.sinks : 0, null, { up: lying(0), puppy: 0 });
        stage("", 0, { puppy: null, past: false, met: now.met && wanted.duty });
    } else if (!duty && now.puppy !== null) {
        const first = [now.up[0], 0, 0, 0];
        stage("clears", moves(first), { met: false }, { up: first });
        stage("bows", BOWS * slow, posed(BOWING));
        stage("goes", at.sinks, null, { up: count > 0 ? first : lying(0), puppy: 0 });
        stage("lies", moves(lying(count)), { puppy: null, past: false }, { up: lying(count) });
    } else if (!duty) {
        stage("lies", moves(lying(count)), { past: false, met: false }, { up: lying(count) });
    } else if (now.puppy === null && now.met) {
        stage("returns", at.rises, Object.assign({ past: true }, posed(LEANING)),
            { up: lying(count), puppy: 1 });
    } else {
        if (now.puppy === null) {
            stage("clears", moves(lying(0)), null, { up: lying(0) });
            stage("", 0, Object.assign({ past: true, side }, posed(CARRYING)));
        }
        if (now.puppy.pose === CARRYING) {
            stage("comes", at.rises * (1 - now.puppy.up), null, { puppy: 1 });
            stage("carries", CARRIES * slow);
            stage("sets", SETS * slow, Object.assign({ up: [1, 0, 0, 0] }, posed(BOWING)));
        }
        const up = now.puppy.up < 1 ? at.rises : moves(lying(count));
        stage("leans", up, Object.assign({ met: true }, posed(LEANING)),
            { up: lying(count), puppy: 1 });
    }
    if (down(now)) {
        now.side = 0;
    }
    return { stages, ends: t, done: now };
}

// How many letters are up at all.
function shown(up) {
    return up.filter(one => one > 0).length;
}

function same(one, other) {
    return one.every((each, place) => Math.abs(each - other[place]) < 1e-6);
}

function copied(stands) {
    return {
        up: stands.up.slice(),
        past: stands.past,
        puppy: stands.puppy === null ? null : { pose: stands.puppy.pose, up: stands.puppy.up },
        met: stands.met,
        side: stands.side ?? 0
    };
}

// How the ledge stands `t` ms into a `showing` (shows()), as bare() says
// it, each thing on the theme's curve between its stage's two standings,
// with the stage's name as `beat` and whether the showing is `done`.
function frame(showing, t) {
    const stage = showing.stages.find(one => t < one.ends);
    if (!stage) {
        return Object.assign(copied(showing.done), { beat: "", done: true });
    }
    // Its start is where it stood, to the last place: the curve is solved
    // by halving, and says a hair more than nothing of none.
    const into = (t - stage.begins) / (stage.ends - stage.begins);
    const p = into <= 0 ? 0 : MarginCat.easeOut(into);
    const between = (from, to) => from + (to - from) * p;
    const stands = copied(stage.from);
    stands.up = stage.from.up.map((one, place) => between(one, stage.to.up[place]));
    if (stands.puppy !== null) {
        stands.puppy.up = between(stage.from.puppy.up, stage.to.puppy.up);
    }
    return Object.assign(stands, { beat: stage.name, done: false });
}

// Where the puppy's drawing begins in a `pose`, from laid()'s `puppy`:
// where it leans, up on its hind legs, and where it stands in any other.
function stood(puppy, pose) {
    return pose === LEANING ? puppy.leans : puppy.stands;
}

// What her report says of the ledge as it `stands` (frame()), `lies`
// (laid()) and was `asked` (the margin's count): how many letters the
// margin says, how many lie whole and how many are drawn at all, the side
// they lie on, where each drawn begins, and the puppy on duty, its pose
// and place, or null; so a case on niri reads what's drawn beside her.
function said(stands, lies, asked) {
    const drawn = lies === null ? 0 : Math.min(shown(stands.up), lies.places.length);
    return {
        asked,
        letters: lies === null ? 0 : stands.up.filter((one, place) =>
            one >= 1 && place < lies.places.length).length,
        drawn,
        side: lies?.side ?? 0,
        at: lies === null ? [] : lies.places.slice(0, drawn),
        puppy: stands.puppy === null || !lies?.puppy ? null
            : { pose: stands.puppy.pose, x: stood(lies.puppy, stands.puppy.pose),
                up: stands.puppy.up },
        beat: stands.beat ?? ""
    };
}
