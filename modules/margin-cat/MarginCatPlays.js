// What the margin's cat plays at (MarginCat.qml), and when: how lively Joel
// leaves it, how long it rests between scenes, and each scene's beats,
// apart from where it sits and how it walks (MarginCat.js). Imported as
// Plays.
.pragma library

// How lively the cat may be, from how engaged Joel is ("mild movements
// when i'm active, increeeasing as I'm less engaged", 2026-11-12), as
// `heard` says: `paused` ten seconds with no keys, `idle` a minute, `asleep`
// at the doze. It keeps still whatever else is true (VKCF3Z, eb64260b)
// while Do Not Disturb holds (`quiet`), since being left alone means the
// cat too; on a call, a camera in use (`onCamera`); with the screen
// `locked`; where it's drawn on no screen (`unseen`), fullscreen,
// shared or in the overview, since a play there wakes for no one; and while
// the launcher's card is up (`launched`), since his keys are there, and a
// frame drawn for the cat then is one the shell isn't drawing for them;
// what his hand sets off is his, and runs on (MarginCatScreen.qml's byHand).
// Each card, like any change of level, draws a fresh rest once it goes, so a
// launcher opened often while he types makes its plays rarer still: it's
// as much his engagement as a key that changes the level.
function level(heard) {
    if (heard.quiet || heard.onCamera || heard.locked || heard.unseen || heard.launched) {
        return "still";
    }
    if (heard.asleep) {
        return "asleep";
    }
    if (heard.idle) {
        return "idle";
    }
    return heard.paused ? "paused" : "typing";
}

// The rest before its next scene at a level (`lively`), in ms, `chance` (0 to
// 1) choosing where in its span: 20 to 40 s while he types, so a move is
// still a small thing at the edge of his eye, though no longer a rare one;
// 3 to 8 s once he's paused, and 2 to 5 s once he's left the keys (Joel,
// 2026-11-12: "play a bit more and not wait too long"; 2026-11-28: "it also
// seems to be sitting still too much. i need more play"; 2026-12-14: "i
// want her to also be more active", "not so confined and static"); null
// where nothing comes next, asleep or still. Each is one timer, so nothing
// wakes between two plays.
function rest(lively, chance) {
    const spans = { typing: [20_000, 40_000], paused: [3000, 8000], idle: [2000, 5000] };
    const span = spans[lively];
    return span ? Math.round(span[0] + (span[1] - span[0]) * chance) : null;
}

// What a single pose held while he types takes: long enough to be seen at
// the edge of his eye, short of a word's typing.
const GLANCE = 375;
const GLANCES = ["earFlick", "tailSwish", "blinking"];
// One scene in three while he types is more than a glance: one of its
// quiet plays in place, which keep its body where it sits (Joel,
// 2026-11-28: "while he types it stays mild but not frozen"), and never
// two of them running, so it sits still between as often as it plays.
const TYPED_PLAYS = 1 / 3;
const QUIET = ["grooming", "washing", "scratching", "yawn"];
// And one in three a stroll: a short wander along its window's top at an
// amble, a longer sit there, and back (Joel, 2026-12-14: "she should feel
// free to move around even while i am typing"), one to four of its own
// lengths, about every minute and a half, and never two running. His keys
// don't end it, nor does his pausing or leaving them (runsOn). None where
// its settings turn strolls off (`more.strolls` false), as a test whose
// cases count on a cat that keeps its seat while keys come does.
const TYPED_STROLLS = 1 / 3;
const STROLLS = [16, 64];
const STROLL_SITS = 4000;
// One stroll in three goes next door instead: over the gap to the top of
// the window beside its own, one to three of its lengths onto it, a sit
// there and back over the gap (Joel, 2026-12-14: "she needs to jump over
// window bridges"; "not so confined"). Once he's left the keys, half its
// wanders go next door (WANDERS_ACROSS), told from the same draw as the
// way they go, its lower half one way and its upper the other, the upper
// half of each a trip next door, so no draw more is taken than a wander
// took. Where no window stands level beside its own, or none with room,
// it's a wander along its own top (wander).
const STROLLS_ACROSS = 1 / 3;
const WANDERS_ACROSS = 1 / 2;
const ACROSS = [16, 48];
const ACROSS_SITS = 3000;
// How near another column's top is to its own to be level with it, in the
// screen's pixels: a top any higher or lower is a climb, not a stroll.
const LEVEL = 0.5;
// The levels a wander or a trip next door under way runs on through, where
// any other scene ends at once as the level changes: the three he's at his
// keys or lately was, so it walks there and back unhurried whether he
// types or stops; asleep or still it ends as every scene does.
const WANDERS_THROUGH = ["typing", "paused", "idle"];
const WANDERING = ["wander", "across"];

// How far each beat is drawn from its own length, a quarter either way, so
// no two plays run alike; and the quickest any beat may be, so it never
// moves more than eight poses a second.
const VARIES = 0.25;
const QUICKEST = 125;

// Its plays in place, for while he's paused and reading (VKCF3Z,
// eb64260b): the sitting cat's own small moves, each a pose and how long
// it's held, and none over two and a half seconds. Grooming licks its paw,
// its head down to it and its tongue out on it; washing wets the paw and
// draws it down over its face from its ear, twice, a lick between, and
// once more; scratching goes at its cheek with a hind leg, quick strokes;
// and a yawn is one wide one, and a stretch after (Joel, 2026-12-14:
// "licking herself, scratching"). None of those four holds a pose a glance
// is (GLANCES), so while he types a glance is still told from a play by
// its pose alone.
// A paw she plays with is lifted and set down, never there and gone: a
// lick, a wash and a bat each open and close on her fore paw raised in
// front of her chest (RAISED), a scratch on her hind leg half way up
// (HIND), and washing lifts her head by way of grooming's, so no
// drawing is more than a pixel or two of her head from the last
// (Joel, 2026-12-15: "the self cleaning looks bizarre, the batting does
// not look like her paw is attached to her"). A bat is a swipe: her paw
// up by her cheek, down through the middle and out low, and back up the
// way it went for the next.
// A stretch is gone into and come out of, never one pose snapped to and
// from (Joel, 2026-12-14: "the current cat will sometimes go into a cat
// stretch and it looks very unnatural"): she stands, her fore paws step
// out, her chest sinks and her arms reach (BOWS), she's down in it, and
// she rises the way she came (RISES), each drawing between held an eighth
// of a second, the first and last of them her half turned between her sit
// and her stand (MarginCatPosed.js), so neither is snapped to. By itself
// she pushes a little deeper before she rises; after a yawn and as the
// screen unlocks (UNLOCKS) she's down and up.
const RAISED = ["pawRaised", 170];
const HIND = ["hindRaised", 170];
const STROKE = [["scratchingA", 140], ["scratchingB", 140]];
const LICK = [["grooming", 230], ["licking", 230]];
const WIPE = [["washingUp", 170], ["washing", 190]];
const SWIPE = [["batting", 220], ["battingMid", 125], ["battingLeft", 200]];
const BOWS = [["halfTurned", 125], ["standing", 125], ["stretchingA", 125], ["stretchingB", 125]];
const RISES = BOWS.slice().reverse();
const UNLOCKS = [...BOWS, ["stretching", 300], ...RISES];
const IN_PLACE = {
    tailFlick: [["tailSwish", 300], ["sitting", 220], ["tailSwish", 300]],
    batting: [RAISED, ...SWIPE, ["battingMid", 125], ...SWIPE, RAISED],
    stretch: [...BOWS, ["stretching", 380], ["stretchingDeep", 320], ...RISES],
    lookingAbout: [["lookingAbout", 600], ["sitting", 350], ["lookingAbout", 450]],
    grooming: [RAISED, ...LICK, ...LICK, ...LICK, RAISED],
    washing: [RAISED, ["licking", 200], ...WIPE, ...WIPE, ["licking", 200], ...WIPE,
        ["grooming", 170], RAISED],
    scratching: [HIND, ...STROKE, ...STROKE, ...STROKE, ...STROKE, ...STROKE, HIND],
    yawn: [["yawning", 520], ...UNLOCKS]
};

// Its moves, for once he's left the keys, half of its plays then, where
// they were a quarter (Joel, 2026-12-14: "not so confined and static"): a
// hop straight up from a crouch, landing crouched; hops along its
// window's top, two or three; a dash to the end of its window's top and
// back past where it sat; a butterfly that flies in along the top, which
// it runs after and pounces at ("hopping around, chasing string, dashing
// around"; the string he asked for was drawn and he took it for a snake,
// so it's a butterfly she chases); a
// wander of 24 to 128 cells along the margin, a sit, and back over its
// column, on the walk's own steps; its ball of yarn rolling up to it,
// batted, pounced on and sent off; and a pounce at nothing it's sure of
// (Joel, 2026-11-12: "bat balls of yarn and stuff"), each but the hop and
// the wander walking it back over its column from where it lands; and the
// puppy's visit ("And maybe throw in a little puppy too?"), which it
// answers with a hop where it sits. How each moves is MarginCatGames.js's,
// and the puppy MarginCatPuppy.js's; how long it thinks before any but the
// hop and the wander, in ms, is drawn from between THINKS.
const MOVES = 0.5;
const MOVING = ["hop", "hops", "dash", "butterfly", "wander", "yarn", "pounce", "puppy"];
const WALKS_BACK = ["hops", "dash", "butterfly", "yarn", "pounce"];
const THINKS = [150, 450];
const WANDERS = [24, 128];
const WANDER_SITS = 1500;
// The plays that rest a while once played, and how long, drawn each time:
// the yarn, the longest of its own and the costliest, 15 to 30 minutes
// (VKCF3Z 63b08065: "at most one per 15 minutes idle, randomly spaced");
// and the puppy, 20 to 40, so its visit stays a rare thing, a treat at
// the edge of his eye rather than a second animal always about; a dash,
// the fastest thing it does, 1 to 3 minutes, and the butterfly 3 to 6, so
// neither is always crossing the edge of his eye.
const RESTS_BETWEEN = { yarn: [15 * 60_000, 30 * 60_000], puppy: [20 * 60_000, 40 * 60_000],
    dash: [60_000, 3 * 60_000], butterfly: [3 * 60_000, 6 * 60_000] };
// How long, in ms from the first refusal, the cats may turn down scenes
// drawn for a play asked for before the ask is let go: a cat walking back
// refuses for a few seconds (a long gentle walk takes about 8), one with
// no room for the play every time. Timed rather than counted, since a
// test's pace brings scenes fifteen times sooner but walks no faster.
const REFUSED_FOR = 20_000;

// How long the play named `play` rests once it's played, in ms, `chance`
// (0 to 1) choosing where in its RESTS_BETWEEN; 0 for one that never rests.
function restsFor(play, chance) {
    const span = RESTS_BETWEEN[play];
    return span ? Math.round(span[0] + (span[1] - span[0]) * chance) : 0;
}

// What's left of each play's rest at `now`, from `until`, when each ends
// by the clock, as a scene is drawn with them (scene's `more.restsIn`).
// The puppy's visit rests on while the puppy is `onDuty` beside the cat,
// a letter under its paws (MarginCatLetters.js), since there is one puppy.
function restsLeft(until, now, onDuty) {
    const left = {};
    for (const play of Object.keys(until)) {
        left[play] = until[play] - now;
    }
    if (onDuty) {
        left.puppy = Math.max(left.puppy ?? 0, 1);
    }
    return left;
}

// `until` with the rest of `play` begun at `now`, `chance` choosing how
// long (restsFor), as a play that rests begins.
function restStarted(until, play, now, chance) {
    return Object.assign({}, until, { [play]: now + restsFor(play, chance) });
}

// One of `list`, `chance` (0 to 1) choosing which.
function pick(list, chance) {
    return list[Math.min(list.length - 1, Math.floor(chance * list.length))];
}

// A scene at a level (`lively`), its chances drawn from `draw` (0 to 1, as
// Math.random gives them), never the play named `last`: its `name` and its
// beats, each a pose held `ms`, after which it sits again. While he types
// it's a single pose one time in three, an ear flick, a tail swish or a
// blink, a stroll one in three, a short wander, and else one of its quiet
// plays in place, a glance where the same came last; paused, one of all the
// plays in place; idle, those half the time, else a move. A move but a
// wander is a beat with `play`, its kind, and how long it thinks
// (`pause`), those that end away from its seat then walking
// back; a wander's walks are beats with `walk`, `to` "wander", its `cells`
// and `way`, or "column", back. Asleep or still, none. A play that rests
// is drawn only once its rest is over (`more.restsIn`, by its name, in ms
// from now, none where it's 0 or less).
// A play `more.asked` for by name, as a test asks for the one it watches,
// comes in place of the one drawn where the level has it, the draws taken
// as ever.
function scene(lively, draw, last, more) {
    const asked = more?.asked ?? "";
    const resting = play => (more?.restsIn?.[play] ?? 0) > 0;
    const held = (pose, ms) => ({
        pose,
        ms: Math.max(QUICKEST, Math.round(ms * (1 - VARIES + 2 * VARIES * draw())))
    });
    // A play in place keeps one pace from its first drawing to its last, drawn
    // once for all of it, so a lick or a stroke is as long as the one before
    // (Joel, 2026-12-15: "consistent animation speeds").
    const inPlace = play => {
        const pace = 1 - VARIES + 2 * VARIES * draw();
        return { name: play, beats: IN_PLACE[play].map(([pose, ms]) =>
            ({ pose, ms: Math.max(QUICKEST, Math.round(ms * pace)) })) };
    };
    // A wander's beats, or a trip next door's, whose cells are how far onto
    // the top beside its own it goes: next door where `trips` says so, or
    // where it's left to the draw (null), by the draw of its way.
    const wanders = (span, sits, trips) => {
        const far = draw();
        const turn = draw();
        const across = trips ?? (turn % 0.5) >= 0.5 * (1 - WANDERS_ACROSS);
        const reach = across ? ACROSS : span;
        const off = { walk: true, to: "wander", across,
            cells: Math.round(reach[0] + (reach[1] - reach[0]) * far),
            way: turn < 0.5 ? -1 : 1 };
        const sat = held("sitting", across ? ACROSS_SITS : sits);
        return { name: across ? "across" : "wander",
            beats: [off, sat, { walk: true, to: "column" }] };
    };
    if (lively === "typing") {
        const drawn = draw();
        const strolls = 1 - TYPED_PLAYS - TYPED_STROLLS;
        if (drawn >= strolls && drawn < 1 - TYPED_PLAYS
            && !WANDERING.includes(last) && more?.strolls !== false) {
            // The draw's own place among the strolls says which, so no
            // draw more is taken than a stroll took before.
            return wanders(STROLLS, STROLL_SITS,
                drawn >= 1 - TYPED_PLAYS - TYPED_STROLLS * STROLLS_ACROSS);
        }
        const plays = drawn >= 1 - TYPED_PLAYS && !QUIET.includes(last);
        const pose = pick((plays ? QUIET : GLANCES).filter(one => one !== last), draw());
        return plays ? inPlace(pose) : { name: pose, beats: [held(pose, GLANCE)] };
    }
    if (lively !== "paused" && lively !== "idle") {
        return { name: "", beats: [] };
    }
    const moving = lively === "idle" && draw() >= 1 - MOVES;
    // A trip next door is a wander drawn, so neither comes after the other.
    const lately = last === "across" ? "wander" : last;
    const names = (moving ? MOVING : Object.keys(IN_PLACE))
        .filter(play => play !== lately && !resting(play));
    const drawn = pick(names, draw());
    const allowed = lively === "idle" ? [...Object.keys(IN_PLACE), ...MOVING, "across"]
        : Object.keys(IN_PLACE);
    const name = allowed.includes(asked) ? asked : drawn;
    if (name === "hop") {
        return { name, beats: [{ play: name, pause: 0 }] };
    }
    if (WALKS_BACK.includes(name) || name === "puppy") {
        const pause = Math.round(THINKS[0] + (THINKS[1] - THINKS[0]) * draw());
        const back = name === "puppy" ? [] : [{ walk: true, to: "column" }];
        return { name, beats: [{ play: name, pause }, ...back] };
    }
    if (name === "wander" || name === "across") {
        // Asked for by name, as a test asks, it's the one asked for.
        return wanders(WANDERS, WANDER_SITS, asked === name ? name === "across" : null);
    }
    return inPlace(name);
}

// Whether the scene `under` way, by its name ("" for none), runs on as the
// level changes to `lively`, rather than ending for a fresh rest: only a
// wander or a trip next door, between the levels of WANDERS_THROUGH.
function runsOn(under, lively) {
    return WANDERING.includes(under) && WANDERS_THROUGH.includes(lively);
}

// What comes next at a level (`lively`): the rest before it, `after` ms,
// and the `scene` it plays then, drawn from `draw` never as `last`; null
// where nothing comes, asleep or still, so no timer runs at all; the yarn
// and a play asked for come as scene() says of `more`. MarginCat.qml waits
// `after` and plays it, and a change of level draws afresh.
function next(lively, draw, last, more) {
    const after = rest(lively, draw());
    return after === null ? null : { after, scene: scene(lively, draw, last, more) };
}

// What a scene's beat leaves of what it was drawn with (`was`) once it's
// handed out: whether the scene still `answers` the play `asked` for, its
// first beat not yet handed out; that play; when a cat first turned down
// a scene drawn for it (`refusedAt`, by the clock `now`, or null); and
// the play whose rest starts now (`rests`), or "". A screen's cat took the
// beat or none did (`taken`; a pose is always taken). One none took plays
// nothing, as a cat still walking or held turns a play down, so the ask
// waits for a later scene, for REFUSED_FOR, since one no cat can ever
// take would else take every scene; and a play that rests does so only
// once a cat begins it.
function handed(was, beat, taken, now) {
    const refusedAt = was.answers && !taken && was.refusedAt === null ? now : was.refusedAt;
    const spent = was.answers && (taken || now - refusedAt >= REFUSED_FOR);
    // Its own plays alone, as Qt's engine has no Object.hasOwn.
    const rests = taken && Object.keys(RESTS_BETWEEN).includes(beat.play);
    return {
        answers: false,
        asked: spent ? "" : was.asked,
        refusedAt: spent ? null : refusedAt,
        rests: rests ? beat.play : ""
    };
}

// What the shell's ipc asking for `play` next leaves of the ask (`was`, its
// `asked` and `refusedAt` as MarginCat.qml holds them): that play, its
// refusals forgotten, `taken` so the scene waiting is drawn again with it.
// Only a shell that reports (`reports`), as a test's does, takes it; any
// other leaves the ask as it was, so nothing else on Joel's desktop steers
// his cat. It's worked out here rather than in the ipc's handler, which
// no Qt case can reach, so a case fails if the gate goes.
function ipcAsked(reports, was, play) {
    if (!reports) {
        return { asked: was.asked, refusedAt: was.refusedAt, taken: false };
    }
    return { asked: play, refusedAt: null, taken: true };
}

// The level the shell's ipc says, `lively` in a shell that reports
// (`reports`), as a test's does, and "" in any other, so nothing else on
// Joel's desktop reads from his cat how long he's been away.
function ipcLevel(reports, lively) {
    return reports ? lively : "";
}

// What the cat holds of the lock once its file reads `word`, from the word it
// held (`said`): the word now held, and whether it stretches, which it does as
// "unlocked" follows "locked". A file read empty says nothing, so the word
// held stands: taken as a word, it forgot the lock, and the unlock read after
// it stretched nothing. One is read empty between its emptying and its
// writing by a writer that writes in place, as a script's `>` and a test's
// stand-in do; Lock.qml's own FileView swaps it whole, so the lock itself
// never shows one.
function lockHeard(said, word) {
    if (word === "") {
        return { said, stretches: false };
    }
    return { said: word, stretches: said === "locked" && word === "unlocked" };
}

// What the shell's ipc says of the lock, in a shell that reports (`reports`):
// the word the cat holds (`said`) and what its file last read (`read`, null
// until it's read), so a test knows the cat read what it wrote; "" in any
// other shell, as ipcLevel, so nothing else asks his cat whether his screen
// is locked.
function ipcLock(reports, said, read) {
    return reports ? JSON.stringify({ said, read }) : "";
}

// Where a wander goes, from `at` as sits takes it with the `seat` it
// sits at: its `cells`, each `step` across, along the margin the `way` it
// was drawn, or the other where that one's off its window's `column`,
// off the screen or on what it `keeps` off (Games.room), the corner's
// things and the letters beside it, since there it would cover what's
// true or be nowhere, nor past any of that, since the walk there would
// cross it; and where neither fits, as far as the
// shortest wander (WANDERS) each way, so a long one drawn on a narrow
// window is a short one rather than none; null where that fits neither. Kept over its own
// window, a wander needs no tile but the one under it, so the shut shell
// hears no other window's resizing while it plays.
// A trip next door, one given the columns' tops (`at.tops`, as
// Paths.columns says them, where a wander's are null), goes instead onto
// the top of the column beside its own the `way` drawn, or the other way
// where none is there: one of them level with its own, its `cells`
// in from that top's near end, or its fewest (ACROSS), or at the end
// itself, whichever first lies wholly on that top, on the screen and clear
// of what it keeps off. With no such top it's a wander along its own. The
// screen wants every tile while it's away (MarginCat.travels), since the
// top it's on is another window's.
function wander(at) {
    const { seat } = at;
    if (!seat) {
        return null;
    }
    const over = left => !at.column
        || (left >= at.column.left && left + at.wide <= at.column.left + at.column.width);
    // Its walk there and back covers every place between, so none of what
    // it keeps off may lie from where it sits to where it would stop.
    const clear = left => (at.keeps ?? []).every(kept =>
        Math.max(seat.x, left) + at.wide <= kept.from || Math.min(seat.x, left) >= kept.to);
    const fits = left => over(left) && left >= 0 && left + at.wide <= at.across && clear(left);
    if (at.tops && at.column) {
        const mine = { left: at.column.left, right: at.column.left + at.column.width };
        const flush = at.tops.filter(top => Math.abs(top.top - at.column.top) < LEVEL);
        // The nearest level top wholly to one side of its own.
        const beside = way => way > 0
            ? flush.filter(top => top.left >= mine.right)[0]
            : flush.filter(top => top.right <= mine.left).slice(-1)[0];
        for (const way of [at.way, -at.way]) {
            const top = beside(way);
            for (const cells of top ? [at.cells, Math.min(at.cells, ACROSS[0]), 0] : []) {
                const x = way > 0 ? top.left + cells * at.step
                    : top.right - at.wide - cells * at.step;
                if (x >= top.left && x + at.wide <= top.right && x >= 0
                    && x + at.wide <= at.across && clear(x)) {
                    return { x, y: seat.y };
                }
            }
        }
    }
    // Qt's engine has no flatMap.
    const spots = [];
    for (const cells of [at.cells, Math.min(at.cells, WANDERS[0])]) {
        spots.push(seat.x + at.way * cells * at.step, seat.x - at.way * cells * at.step);
    }
    const x = spots.find(fits);
    return x === undefined ? null : { x, y: seat.y };
}

// Whether the `spot` a wander took it to still has a top under all of it:
// its own `at.column`'s, or one of `at.tops` level with that, as wander
// reads them. The screen asks as niri lays the windows out again, since a
// top next door is another window's to move, shrink or close, and one
// that no longer holds it sends it home.
function stands(spot, at) {
    if (!at.column) {
        return false;
    }
    const under = (left, right, top) => Math.abs(top - at.column.top) < LEVEL
        && spot.x >= left && spot.x + at.wide <= right;
    return under(at.column.left, at.column.left + at.column.width, at.column.top)
        || (at.tops ?? []).some(top => under(top.left, top.right, top.top));
}

