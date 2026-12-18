// How the margin cat's walks and plays reached the screen, as niri said it showed each frame:
// which of niri's answers a walk counts, when it has heard them all, and what the journal says
// of them once it sits (MarginCatScreen.qml). Kept apart from MarginCat.js, which works out
// where it goes, since this only reads back how it went.
.pragma library

// The longest a walk that's done waits, in ms, to hear of the frames still on their way to the
// screen as it sat, before it tells of the walk without them. A frame that was never asked of
// is never answered, so this ends the wait for one; a loaded builder's nested niri took up to
// 160 ms between two frames (2026-11-19).
const ANSWERS = 2000;

// Whether niri's answer for `frame` counts toward a walk's frames, and whether it ends the wait
// to tell of it. A frame begun before it set off, its `from`, is the walk before's, still on
// its way when that one was told so this one could set off; it neither counts nor ends the
// wait. While it walks, `last` is null and every later answer counts. Once it's done, `last`
// is the last frame begun as it sat: niri answers the frames in the order it showed them, so its
// answer for `last`, or for any frame after, says every one before is in, and one after isn't
// the walk's. Told at once instead, a walk on a busy screen said too few: four of its 135
// frames were still on their way on a builder, 62 ms apart (2026-11-19).
function heard(frame, from, last) {
    if (frame <= from) {
        return { counts: false, ends: false };
    }
    if (last === null) {
        return { counts: true, ends: false };
    }
    return { counts: frame <= last, ends: frame >= last };
}

// The beats a walk, a move or a play (`route`, as Ways.timed gives one) has gone through `t`
// ms in, by name in order: each its clock has entered, drawn or not, legs of one name on end
// said once; none with no route. Its clock is as far `ahead` as it was told of late, as its
// frames are (Paths.frame). That clock runs on while the screen draws nothing, so a short
// beat can pass with no frame of its own, and a check reading only the beats its frames
// caught then says it never happened (2026-12-14: a puppy's visit on a loaded machine, half
// a second between two frames, drew none of the cat's hop or its landing). This is the
// walk's own word of what it went through, beside what the screen showed of it. A walk
// planned again on its way says its last plan's beats, the ones it was on as it ended.
function entered(route, t) {
    const now = t + (route?.ahead ?? 0);
    const names = (route?.beats ?? []).filter(beat => beat.begins <= now).map(beat => beat.name);
    return names.filter((name, at) => at === 0 || name !== names[at - 1]);
}

// Where a walk or a move between workspaces will sit her and how long till it does, in whole
// ms, `t` ms into its plan `route`: what her puppy is told as she sets off, so it can land by
// her as she sits and not a walk's length after (Joel, 2026-12-15: "follow after the kitty
// when I move windows"). Her clock is as far ahead as the plan was told of late, as her
// frames are. Nothing with no plan, or one that's done.
function bound(route, t) {
    const left = (route?.ends ?? 0) - t - (route?.ahead ?? 0);
    return route?.to && left > 0
        ? { x: route.to.x, y: route.to.y, left: Math.round(left) } : null;
}

// The tops her plan `route` crosses in order, each a tile's { left, top, width }, her own
// first and her seat's last, over `cols` (MarginCatPaths.js's columns()) for a cat `at`
// { wide, tall, air }: what her puppy goes along and jumps between as he follows her in
// sight (Joel, 2026-12-16 16:33Z: "the puppy, when moving across windows, needs to jump
// like the kitty instead of disappearing and reappearing"). Null where her way is anything
// but walks along level tops and leaps over the gaps between them: a climb, a fall, a ride,
// a top at another height, or a stand over no column's top, as on a floating window.
const LEVEL = ["goes", "leaps", "holds"];
function tops(route, cols, at) {
    const under = spot => (cols ?? []).find(one => spot.x + at.wide / 2 >= one.left
        && spot.x + at.wide / 2 <= one.right
        && Math.abs(spot.y - (one.top - at.tall - at.air)) < 1) ?? null;
    const beats = route?.beats ?? [];
    const stood = beats.map(beat => [beat.from, beat.to])
        .reduce((all, ends) => all.concat(ends), []).map(under);
    const level = beats.every(beat => LEVEL.includes(beat.kind)) && !stood.includes(null)
        && stood.every(one => Math.abs(one.top - stood[0].top) < 1);
    return !level || stood.length === 0 ? null
        : stood.filter((one, i) => one !== stood[i - 1])
            .map(one => ({ left: one.left, top: one.top, width: one.right - one.left }));
}

// Every tile of her workspace any of which is on a glass `across` wide, each { left, top,
// width } cut to that glass, from the left and down each stack, over `cols` as tops() takes
// them: the ground her puppy may go by, top to top, where her own way is none of his (a
// climb, a fall, its way in from the screen's edge). A column part off the glass, as niri's
// scroll leaves one, is ground as far as it's seen; one wholly off it is none.
function glass(cols, across) {
    return (cols ?? []).filter(one => one.right > 0 && one.left < across)
        .reduce((all, one) => all.concat(one.rows.map(row => ({ left: Math.max(0, one.left),
            top: row.top, width: Math.min(across, one.right) - Math.max(0, one.left) }))), []);
}

// Whether she's borne by her own window: on a walk (`going`, no play) whose beat now is its
// ride. The beat is the last step's only where that step was `of` this very walk; planned
// anew mid-walk, the step kept is the old walk's until a frame takes one of the new, so it's
// the plan's first beat that says it, as from her seat, and the ledge hears she's borne in
// the turn it hears the tiles moved (a real niri, 2026-12-18: a turn late, the row beside
// her fell to the floor as she rode).
function borne(going, stepped, of) {
    if (!going || going.kind !== undefined) {
        return false;
    }
    const beat = stepped && of === going ? stepped.beat : going.beats[0]?.name;
    return beat === "rides";
}

// How a walk reached the screen, as the journal says it once it sits:
// `shown`, when niri presented each of its frames, in monotonic ms, so
// the gaps between them say whether it moved at the screen's rate;
// `drawing`, how long each took the shell to sync and render, its own
// cost of a frame, said as the typical frame's and the slowest's, since
// a busy machine stretches a frame or two by what else it runs;
// `unseen`, how many niri never showed (Joel,
// 2026-11-12: "we need proper smooth animations with character to them");
// and as `counted`, its `begun`, how many frames the shell began
// meanwhile, so a walk whose frames went unasked of says so rather than
// reading slower than it ran, and `what` it was: a walk, or a hop, said
// the same way. Its `resumed`, each frame in `shown` that came first after
// it was held under the launcher, leaves the hold out of its gaps, and the
// journal says how many times it was held. Beside each, `released` says
// when on the monotonic clock that hold ended, and each gap left out is
// said as the frames either side of it and that end (`across`), so a
// check sees by order that the gap left out is the one across the hold.
// Its `passed`, the beats it went through (entered()), is said as given.
function walked(shown, drawing, unseen, counted) {
    const began = counted?.begun ?? 0;
    const resumed = counted?.resumed ?? [];
    const released = counted?.released ?? [];
    const across = resumed.map((at, i) => ({
        before: shown[at - 1] ?? null,
        released: released[i] ?? null,
        after: shown[at] ?? null
    }));
    const gaps = shown.slice(1).map((at, i) => at - shown[i])
        .filter((_, i) => !resumed.includes(i + 1)).sort((a, b) => a - b);
    const costs = drawing.slice().sort((a, b) => a - b);
    const tenths = ms => Math.round((ms ?? 0) * 10) / 10;
    const said = {
        frames: shown.length,
        median: tenths(gaps[(gaps.length - 1) >> 1]),
        p99: tenths(gaps[Math.max(0, Math.ceil(gaps.length * 0.99) - 1)]),
        slowest: tenths(gaps[gaps.length - 1]),
        typical: tenths(costs[(costs.length - 1) >> 1]),
        drawn: tenths(drawing.reduce((most, ms) => Math.max(most, ms), 0)),
        unseen,
        begun: began,
        stepped: counted?.stepped ?? 0,
        held: resumed.length,
        across,
        passed: counted?.passed ?? []
    };
    const line = `cat: a ${counted?.what ?? "walk"} presented ${said.frames} of its ${began} `
        + `frames a median ${said.median} ms `
        + `apart, the p99 ${said.p99} ms, the slowest ${said.slowest} ms, each drawn in `
        + `${said.typical} ms typically and within ${said.drawn} ms, ${unseen} never shown, `
        + `stepped ${said.stepped} times`
        + (said.held > 0 ? `, held under the launcher ${heldTimes(said.held)}` : "");
    return { said, line };
}

// How many frames a walk began of its own, told as the shell has begun
// `at` on its surface, having set off at `from`: those begun while it was
// held under the launcher are left out, the holds past (`held`) and one
// still open as it's told, from `openFrom` (null when none is).
function begun(at, from, held, openFrom) {
    return at - from - held - (openFrom === null ? 0 : at - openFrom);
}

// Whether niri is asked of every frame the cat's surface begins: while
// it walks, plays or moves (`going`), where the shell can say how frames
// were shown (`available`), unless it's held under the launcher's card
// (`up`), which what Joel's hand set off (`byHand`) never is. Following
// draws no frame of its own, so a held cat stays still.
function follows(available, going, up, byHand) {
    return available && going && (!up || byHand);
}

function heldTimes(times) {
    return times === 1 ? "once" : `${times} times`;
}
