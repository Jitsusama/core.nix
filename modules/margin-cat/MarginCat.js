// Where the margin's cat sits and how big it's drawn (MarginCatScreen.qml): on the top edge of the
// column Joel is in, in the gap the windows leave above them, so it covers nothing of his and moves
// only where he already looks; the beats and paces of its walk, which MarginCatPaths.js lays its
// ways with; how niri's motion moves the windows it holds through or rides; and how it's drawn
// turned. How its walks reached the screen is MarginCatShown.js's, and which drawing a moment of
// a walk or a leap is, MarginCatPosed.js's.
.pragma library

// The share of the gap the cat stands in as she sits, so a little of it is left over her ears:
// a good part of the margin and never all of it (Joel, 2026-12-14: "i don't want her to
// completely take up the margin, but i don want her to take up a good portion of it").
const STANDS = 7 / 8;
// How many cells it is across and down. A cell is what its ways, paces and plays are counted in.
const CELLS = 16;
// How many of its drawing's pixels stand along a cell: its drawings are finer than its steps, 32
// pixels across its 16 cells (the theme's `pixels`), so it has a face and shades where a pixel a
// cell had neither (Joel, 2026-12-14: "higher fidelity pixel art").
const FINE = 2;

// How many of the screen's pixels each of its drawing's pixels takes, in a gap `gap` logical
// pixels deep at `ratio` device pixels to one: whole ones, so it's as sharp at 1.5 as at 2, and
// never none. In the theme's gap of 32 that's two at 2, on his laptop, where its square is the
// gap's 64 and she sits 56 of them, each of her pixels big enough to be seen as one (at one
// she stood two and a half millimetres tall there and her shades couldn't be told apart); and
// one at 1.5, where she sits 28 of the gap's 48; at 1 it can be no smaller than the gap itself.
function pixel(gap, ratio) {
    return Math.max(1, Math.round((gap * STANDS * ratio) / (CELLS * FINE)));
}

// How many of the screen's pixels each of its cells takes there: FINE of its drawing's.
function cell(gap, ratio) {
    return FINE * pixel(gap, ratio);
}

// The air under its feet, in logical pixels, for a cat `tall` whose cells are `step`, in a gap
// `gap` deep: a cell, or what the gap has left over it where that's less, as at a scale of 1,
// where it stands as tall as the gap and its outline alone parts its feet from the border.
function air(gap, tall, step) {
    return Math.max(0, Math.min(step, gap - tall));
}

// Where the cat sits, from `at`: the focused `column` ({ left, top, width } in the screen's logical
// pixels, as niri says it will come to rest), the screen's width `across`, the `corner` the made
// things stand in, and the cat's own size, `wide` by `tall`. It sits `air` above
// the column's top edge, one of its own cells where the gap has that (air), since the focused
// border is near its hue in both looks (1.19:1 in the light, 1.94:1 in the dark) and its feet
// would melt into it; over the middle of what's seen of the column, never past the screen's
// edge. Its room ends before the corner's things (MarginCatLetters.js's corner: across from
// `from`, down to `below`), since they say what's true and the cat says nothing: a seat in
// their gap that would reach them is just short of them instead, as far as its column goes. A
// column whose gap above can't hold it and its air, as in fullscreen, has it nowhere: null, as
// with nothing focused; and so has one told at or under the screen's foot (`down`, its height),
// as niri tells a window taken into a column before the row over it has shrunk: a seat on the
// floor, which it rode its window down to and climbed back from by the screen's side.
function sits(at) {
    const { column } = at;
    if (!column || column.top < at.tall + at.air || column.top >= at.down) {
        return null;
    }
    const seenLeft = Math.max(0, column.left);
    const seenRight = Math.min(at.across, column.left + column.width);
    if (seenRight <= seenLeft) {
        return null;
    }
    const middle = (seenLeft + seenRight) / 2;
    let x = Math.min(Math.max(0, middle - at.wide / 2), at.across - at.wide);
    const y = column.top - at.tall - at.air;
    if (at.corner && y < at.corner.below && x + at.wide > at.corner.from) {
        x = Math.max(at.corner.from - at.wide, Math.min(x, seenLeft));
    }
    return { x, y };
}

// How long the keys rest on another column before it sets off for it, in
// ms, so tapping h and l along the columns never sets it walking, and it's
// after the window he stops on at once (Joel, 2026-12-14: "definitely
// chasing after whichever window is active when switching"). It was two
// seconds; its module's setting (home.nix's rests) says another.
const RESTS = 300;

// How long the keys' column may be nowhere before it goes too, in ms: longer
// than niri takes between two events of one move, short of a glance.
const LEAVES = 250;

// How long after the window it sat on closed the next change of its column is still that close's,
// in ms: niri lays the column out again once the windows left have resized, which it waits on for
// at most 300 ms, and a busy machine's shell hears of it later still.
const CLOSING = 1000;

// What a walk set going hears of the window it sat on closing, the `close` the screen keeps (the
// window it was `on`, `at` when, and the windows as it `saw` them then) as it is `now`: within
// CLOSING, that window gone, as the one it stood on, and the windows as they were at the close, so
// every walk the close sets going is the close's, its target moved before its first step or its
// seat laid out again once the windows left have resized, and falls rather than riding the row
// below down sitting (a builder's nested niri, 2026-11-17: niri moved that row up into the closed
// one's place as the cat set off, and it rode, turned and landed). After, as it `stands` now: the
// window it stands on, whether that's `gone`, and the windows it last `seen`; so too a walk that
// rides nothing, its `seen` null (a fall to the floor, or a move cut short), which is never the
// close's.
function closeHeard(close, now) {
    const closes = close.on !== null && close.on !== undefined && close.seen !== null;
    if (closes && now - close.at < CLOSING) {
        return { closed: true, on: close.on, before: close.saw };
    }
    return { closed: close.gone, on: close.stands, before: close.seen };
}

// A walk's beats, in ms at the theme's pace, each a pose of the theme's own (Joel, 2026-11-12:
// "proper smooth animations with character to them"): it stands and turns its head the way it's
// going, stops a moment to think, draws back a cell crouched, as anticipation, then walks, easing
// in over its first stride and out over its last, its strides stepped by the ground it covers so
// its feet never slide. It walks onto its seat and no further, and crouches a moment as it stops,
// before it sits (Joel, 2026-11-14 17:19: "i never want the kitty to skid into place").
const TURNS = 140;
const CROUCHES = 110;
const SETTLES = 180;
const LANDS = 120;
// How far, in its own cells, it draws back.
const DRAWS_BACK = 1;
// Its pace, in cells a second, one of two gaits and nothing between: an amble, `AMBLES`, under
// two lengths of its own a second, as a cat walks, over a way of up to `STROLLS` cells, five of
// its lengths; and past that a trot, `HURRIES`, three and three quarter lengths a second, so a
// long way is a gentle long walk, several seconds across a column, rather than a dash (VKCF3Z,
// 2026-11-12: fast motion at the edge of his eye pulls focus, and a walk blocks nothing of his;
// Joel, 2026-12-14: "i don't want her running at an insane pace unless she is chasing
// somethiyng"). Each gait steps it one of its drawing's pixels, half a cell, on whole frames of
// a screen at 60 Hz or 120: every other frame of 120 at an amble and every frame at a trot,
// where a pace between the two steps it unevenly, two frames and then three, which is seen as a
// shudder (Joel, 2026-12-15: "i want to make sure we have a good amount of frames and
// consistent animation speeds, particularly when traveling over distances"). Each stride
// covers `STRIDE_SECONDS` at its pace and is STEPS drawings, the stride's and the one between
// it and the next (Posed.stepsOn): never under four cells, so its walk's eight drawings cover its
// own length, nor over six at a trot, three a drawing, so its paws are always seen moving
// (Joel, 2026-11-14 17:19: "i always want to see its paws moving when it is walking or
// running"; VKCF3Z d1d1ead2). Three cells a drawing at a trot shows each over 50 ms, three
// frames at 60 Hz, so none flashes.
const AMBLES = 30;
const HURRIES = 60;
const STROLLS = 80;
const STRIDE_SECONDS = 0.1;
const SHORTEST_STRIDE = 4;
const LONGEST_STRIDE = 6;
// How many drawings a stride of hers is shown in. An animal drawn once a stride, as the
// puppy is, strides as far a drawing as she does: a stride of its own is one of her steps.
const STEPS = 2;
const MS = 1000;

// Its pace over a way that walks `cells` in all, in cells a second: its amble or its trot.
function pace(cells) {
    return cells > STROLLS ? HURRIES : AMBLES;
}

// The theme's one ease-out curve (docs/design.md's Motion), for the crouch
// and the steps back, as a cubic Bézier from (0, 0) to (1, 1) through
// (0.23, 1) and (0.32, 1), solved for its time by halving.
const EASE = [0.23, 1, 0.32, 1];
const HALVINGS = 24;

function bezier(a, b, s) {
    const r = 1 - s;
    return 3 * r * r * s * a + 3 * r * s * s * b + s * s * s;
}

function easeOut(p) {
    let low = 0;
    let high = 1;
    for (let i = 0; i < HALVINGS; i++) {
        const mid = (low + high) / 2;
        if (bezier(EASE[0], EASE[2], mid) < p) {
            low = mid;
        } else {
            high = mid;
        }
    }
    return bezier(EASE[1], EASE[3], (low + high) / 2);
}

// The walk's own curve, easing in as well as out, since a cat gathers speed
// from a standstill and the theme's curve sets off at full speed.
function easeInOut(p) {
    return (1 - Math.cos(Math.PI * p)) / 2;
}

// How far niri's workspace slide has gone `t` ms after it set off, from 0 to 1, on the spring
// niri's `workspace-switch` rides (the theme's motion.spring, with niri's mass of 1), slowed as
// niri slows its clock, as a resize's edge goes on the same spring, so the cat rides a window's top
// exactly as it moves, and holds through a slide for as long as it lasts. The spring sets off
// still: the cat never moves before the world does.
function slid(t, spring) {
    const w = Math.sqrt(spring.stiffness);
    const beta = spring.damping * w;
    const s = t / MS / (spring.slowdown ?? 1);
    const envelope = Math.exp(-beta * s);
    if (Math.abs(beta - w) < 1e-6) {
        return 1 - envelope * (1 + beta * s);
    }
    if (beta < w) {
        const w1 = Math.sqrt(w * w - beta * beta);
        return 1 - envelope * (Math.cos(w1 * s) + (beta / w1) * Math.sin(w1 * s));
    }
    const w2 = Math.sqrt(beta * beta - w * w);
    return 1 - envelope * (Math.cosh(w2 * s) + (beta / w2) * Math.sinh(w2 * s));
}

// How long the slide lasts, in ms: until it's within the spring's epsilon of its end and stays
// there, to the millisecond, as niri's clamped duration finds it.
const SLIDES_AT_MOST = 3000;
function slides(spring) {
    const slow = spring.slowdown ?? 1;
    let t = 1;
    while (t < SLIDES_AT_MOST && 1 - slid(t * slow, spring) > spring.epsilon) {
        t += 1;
    }
    return t * slow;
}

// How far into niri's motion the cat's first frame of it shows, in ms, on a screen drawn every
// `frame` ms: niri sets a workspace's slide off before the shell hears of it, and the cat's frames
// reach the screen a frame after niri's own; a resize's layout waits on the window's commit and
// niri's next refresh as well. On a GPU's nested niri a slide's window was 42 ms ahead of a cat
// told nothing of it at 60 Hz and about 33 at 120, and a resize's 22 to 39 ms more
// (PLAN-20261112-V2U3HE, 24).
const HEARS = 25;
const RESIZES = 30;
function behind(frame, kind) {
    return Math.round(HEARS + frame + (kind === "resize" ? RESIZES : 0));
}

// How far niri moved the window `id` between two tilings, `was` and `now`, as { x, y }: null
// where it's in only one, or hasn't moved. niri scrolls a workspace's columns as one strip, so
// as the keys go to a column off the screen's edge the cat's window goes the other way (Joel,
// 2026-11-14 17:24: "focusing to a window off the left or right edge").
function carries(was, now, id) {
    const before = (was ?? []).find(one => one.id === id);
    const after = (now ?? []).find(one => one.id === id);
    if (!before || !after) {
        return null;
    }
    const by = { x: after.left - before.left, y: after.top - before.top };
    return Math.abs(by.x) < 0.01 && Math.abs(by.y) < 0.01 ? null : by;
}

// How far from its place the cat is drawn `t` ms after niri set off the scroll that carried it,
// `from` that far as it did: all of it at once, none once niri's spring settles, on that spring,
// so it goes with its window as niri draws it rather than ahead of it. niri's
// `horizontal-view-movement` rides the theme's spring, as its slide does (modules/niri).
function lags(from, t, spring) {
    const left = 1 - slid(Math.max(0, t), spring);
    return { x: from.x * left, y: from.y * left };
}

// Whether it's drawn over the windows rather than under them: on a leg of a walk `aboard` a
// floating window, onto it, along it or off it (MarginCatFloats.js), in front of the tiled window
// behind, which would hide it and have it pop on (Joel, 2026-11-15 23:34: "the whole kitty
// should not have to be rendered when you are seeing it come on to your screen"); or at rest while
// its `seat`, the column it sits on, is a floating window's, which sits in front of the tiled
// windows, so the one behind would hide it (Joel, 2026-11-13 18:59), and not once it's `leaving`
// that seat on any other leg. Anywhere else it's under them, so a window passing in front of it
// covers it rather than wearing it on its face, however late the shell hears niri: on top, a
// loaded machine showed it on a sliding window's face for two to four frames (VKCF3Z, 3fe38ef5).
function above(seat, leaving, aboard) {
    return aboard === true || (seat?.floats === true && !leaving);
}

// How far into a slide niri says began `began` ms before it told of it the cat's first frame
// shows, rather than a guess at it. As `behind` gives with no word from niri.
function behindTold(frame, began) {
    return typeof began === "number" && began >= 0
        ? Math.round(HEARS + frame + began) : behind(frame, "slide");
}

// Whether it's drawn over the windows, `now` as the screen has it: while Joel's hand `holds` it and
// as it `falls` from his hand, since it's in front of whatever it was carried over, the one
// exception to the rule above (VKCF3Z, 9ead6710), and while the row beside it falls, its ground
// gone (`rowFalls`): the letters, bag and puppy are drawn in its surface, and a window niri grows
// into the place would hide them as they fall. Then, landed from his hand and not walked since,
// by the ledge it `landed` on, floating or not; else as above() says by its seat, `leaving` it, or
// a leg `aboard`: a floating window, or its own fall from a row closed under it (Falls.drops).
function inFront(now) {
    if (now.holds || now.falls || now.rowFalls) {
        return true;
    }
    if (now.landed) {
        return now.landed.floats === true;
    }
    return above(now.seat, now.leaving, now.aboard);
}

// How far a press on the cat moves, in logical pixels, before it picks the
// cat up: a shorter press stays a click, which drops its yarn in (VKCF3Z,
// 9ead6710). The screen's drag handler takes it as its threshold.
const LIFTS = 4;

// The cell of its scruffed drawing Joel's hand holds it by, between its
// ears at the top of its head, so it hangs below the pointer: half a cell
// in, since its head is an even count of pixels wide and its middle falls
// between two cells.
const SCRUFF = { x: 7.5, y: 3 };

// Where its box is as Joel's `hand` holds it, { x, y } in the screen's logical pixels: its scruff
// cell's middle under the pointer, kept wholly on a screen `across` by `height`, its art's `cell`
// and its `wide` and `tall` as a walk takes them.
function held(hand, at) {
    const x = hand.x - (SCRUFF.x + 0.5) * at.cell;
    const y = hand.y - (SCRUFF.y + 0.5) * at.cell;
    return { x: Math.min(Math.max(x, 0), at.across - at.wide),
        y: Math.min(Math.max(y, 0), at.height - at.tall) };
}

// How long her glance at her puppy lasts at least, in ms: its hail as it comes to her is a
// fifth of a second, which alone would be a flicker of her eyes.
const GLANCES = 900;

// The drawing she glances at her puppy in as it hails her from the ledge on `side` of her (1
// her right, -1 her left), by the theme's name: her eyes its way, sat as she is. "" where it
// doesn't hail her, the ledge is on neither side, or she isn't `sat` at rest and watched
// (Joel, 2026-12-16: "the puppy needs more attention on the quality of its animations and
// natural flow of what it does"; come to her and looked at by nobody, it was alone in its
// scene).
function glances(hails, side, sat) {
    if (!hails || !sat || side === 0) {
        return "";
    }
    return side > 0 ? "lookingOver" : "lookingAbout";
}

// The pose Joel's hand gives it, by the theme's name: scruffed while it's `holding`, and falling
// once it's `dropping` from his hand until its walk has `stepped`, the drop's first step being a
// fall's, so no frame between shows it sitting in the air (the GPU rig, 2026-11-16); null
// otherwise, its walk or its seat saying.
function fromHand(holding, dropping, stepped) {
    return holding ? "scruffed" : dropping && stepped === null ? "falling" : null;
}

// Whether a screen's cat wants every tile of the workspaces it crosses, its ways being over them:
// while it's on its way to another column or workspace, `going` (unless a scene's walk
// `handsBack`), `moving` or `resting` before it sets off, and while it's `holding` in Joel's hand,
// since it falls onto whichever is under where he lets go (the GPU rig, 2026-11-16: knowing only
// its own, it fell past a lower top to the floor); and while a trip next door has it `ranging`,
// from its asking where the tops beside its own are until it's home again, since the top it
// crosses to and sits on is another window's to move or close; and while her puppy is `scouting`
// its way in or out over other tops than hers (the ledge's `scouts`), as she sits. At rest, and
// on a scene's wander, which stays over its own window, only the tile under it is, so the shut
// shell hears no other (2026-11-12: watching every tile made it hear each of 20 resizes).
function travels(cat) {
    return (!!cat.going && !cat.handsBack) || !!cat.moving || !!cat.resting
        || !!cat.holding || !!cat.ranging || !!cat.scouting;
}

// A drawing given a quarter turn, clockwise for `turn` 1 and back for -1,
// cell for cell, so a climbing cat stays as sharp as a walking one.
function quartered(drawing, turn) {
    const n = drawing.length;
    const cells = drawing.map(row => row.split(""));
    return turn === 0 ? drawing : cells[0].map((_column, c) => cells.map((_row, r) => turn > 0
        ? cells[n - 1 - r][c]
        : cells[r][cells[0].length - 1 - c]).join(""));
}

// How far along a walk it is at `p` of its time, from 0 to 1: speeding up evenly over its first
// `ramps[0]` of the ground, steady, then slowing evenly over its last `ramps[1]`, its time
// stretched to keep its pace between them (MarginCatWays.js's timed()).
function paced(p, ramps) {
    const [rises, eases] = ramps;
    const steady = 1 + rises + eases;
    const risen = (2 * rises) / steady;
    const easing = 1 - (2 * eases) / steady;
    if (p < risen) {
        return (steady * steady * p * p) / (4 * rises);
    }
    if (p > easing) {
        return 1 - (steady * steady * (1 - p) * (1 - p)) / (4 * eases);
    }
    return rises + steady * (p - risen);
}

// A row of a drawing with ink on it: any letter but the clear one.
const INKED = /[^.]/;

// How many rows of a `drawing` are clear over its ink. None for a drawing with no ink.
function clearOver(drawing) {
    return Math.max(0, drawing.findIndex(row => INKED.test(row)));
}

// The drawings of a leap, in which alone the cat's square may go over the screen's top.
const ALOFT = ["leaping", "tucked", "falling"];

// How many rows over the screen's top the cat's square may be put, drawn as `pose` in
// `drawing`, in a leap that `clears` it (MarginCatWays.js's leap): as many as a leap's
// drawing leaves clear over its ink, so the screen cuts none of her and a leap in a gap no
// deeper than she is tall still rises (ROOM_OVER there). None in any other drawing, nor in a
// leap from or to a top over the screen's, so one on such a top is drawn at the screen's
// top as it was, whatever it does there (MarginCatFloats.js counts on that), and never moves
// as its drawing changes.
function over(pose, drawing, clears) {
    return clears && ALOFT.includes(pose) ? clearOver(drawing) : 0;
}

// How far down the screen the cat's square is drawn, in pixels, where its way has it at `y`:
// no lower than `lowest`, and no more than `rows` of its drawing over the screen's top
// (over), each `deep` pixels.
function drawnDown(y, lowest, rows, deep) {
    return Math.max(-rows * deep, Math.min(y, lowest));
}

// A drawing turned the way the cat faces: the theme draws its profiles
// facing left, so one going right is drawn mirrored, cell for cell.
function turned(drawing, way) {
    return way > 0 ? drawing.map(row => row.split("").reverse().join("")) : drawing;
}

// A pet (VKCF3Z, b8fc852e): a pointer moved onto the cat and resting on it
// PETS ms leans it in, held while it stays and PETTED ms after it goes, so
// a pointer passing over on its way elsewhere has left before it leans.
const PETS = 300;
const PETTED = 600;
// How long the cat has rested before a pointer over it is one that moved
// there rather than one it walked or sat down under: niri tells the shell
// of the pointer over its new place a frame or two after it gets there.
const SETTLED = 200;

// Whether the pointer, last seen over the cat at `was` (null as it comes onto it) and now at `at`,
// both in the screen's pixels, strokes it: moved there once the cat had rested `rested` ms (-1
// while it goes, and until niri has shown it sitting), never a pointer at rest it came to under.
function strokes(was, at, rested) {
    return rested >= SETTLED && (was === null || was.x !== at.x || was.y !== at.y);
}

// What niri's answer for frame `frame` says of a rest the cat asked for as it sat at `satAt`, on
// the monotonic clock, once `satFrom` frames had begun, from `times`, what
// FramePresentation.timesOf kept of that frame. "begins" for one synced after it sat, which holds
// its cells where it sits. "asks" for one that took the ask but synced before it sat, which spent
// the ask on a frame that missed it. "waits" for any other synced before it sat, a walk's frame
// still on its way, whose answer asking again for would draw a frame of its own. Only the frame
// can say it took the ask: the render thread counts a frame begun before it takes the ask, so
// frame `satFrom` may have taken it. One begun before that took any ask before the cat counted,
// and so before it asked, so it waits: one nothing was kept of, its times overwritten by 16
// newer, and one that took an earlier sitting's ask, as the cat stopped and sat again before
// niri answered for it. From frame `satFrom` on, one nothing was kept of, as one niri never had
// a surface for, begins it rather than asking for frame after frame.
function restFrom(frame, times, satFrom, satAt) {
    if (times.synchronizing === undefined) {
        return frame < satFrom ? "waits" : "begins";
    }
    if (times.synchronizing >= satAt) {
        return "begins";
    }
    return times.asked && frame >= satFrom ? "asks" : "waits";
}

// Which way a cat `size` across leans into a pointer `across` it: -1 to its left, 1 to its right.
function leansTo(across, size) {
    return across < size / 2 ? -1 : 1;
}

// The cat leaning `way` (leansTo), in the theme's `pixels`: to its right, toward its tail, or to
// its left, each a drawing of its own with sitting's body and tail under the head, unmoved, so it
// never hops away from the hand (VKCF3Z, 10bacc58).
function leaning(way, pixels) {
    return way > 0 ? pixels.leaning : pixels.leaningLeft;
}

// A swat (VKCF3Z, 73c59942): a pointer crossing the cat on its way elsewhere, gone before a pet
// would lean it in, has it bat after it about one time in three, its paw back down SWATS ms on,
// never twice within SWATS_APART ms, so it plays rather than nags, and never as it dozes, which
// only a pet wakes it from. The hold at full reach is two 60 Hz frames under 200 ms, so with the 83
// ms the screen takes to show it and take it away the paw is back within 250 ms of showing (VKCF3Z,
// 38d40d08).
const SWATS = 166;
const SWATS_APART = 20000;

// Whether a pointer that `crossed` the cat, SINCE ms after its last swat,
// has it swat, by a `roll` in [0, 1); never `asleep`.
function swats(crossed, since, asleep, roll) {
    return crossed && since >= SWATS_APART && !asleep && roll < 1 / 3;
}

// The cat swatting `way` (leansTo), toward the side the pointer left by, in the theme's `pixels`:
// its right fore paw up by its cheek on its tail's side, or its left reached out low from its
// chest on its other side, where no tail is in the way; either is its own leg, off the ground.
function swatting(way, pixels) {
    return way > 0 ? pixels.battingRight : pixels.battingLeft;
}

// How a companion at `at` looks, the yarn (MarginCatGames.js's frame) or
// the puppy (MarginCatPuppy.js's), as a word that changes only as its pose
// or its facing does, so the screen builds its drawing again only then
// rather than each frame it moves; "" with none.
function companionLooks(at) {
    return at ? `${at.pose} ${at.facing}` : "";
}

// A companion's drawing as it `looks` (companionLooks): its pose's in
// `pixels`, the theme's, turned the way it faces.
function companionDrawn(looks, pixels) {
    const [pose, facing] = looks.split(" ");
    return pose ? turned(pixels[pose] ?? [], Number(facing)) : [];
}
