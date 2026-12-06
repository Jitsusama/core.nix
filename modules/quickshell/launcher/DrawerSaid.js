.pragma library
.import "Pacing.js" as Pacing
.import "Presented.js" as Presented
.import "Thread.js" as Thread

// A drawer's own line in the journal, and what a slow one says past its
// parts: its frame's drawing apart, what ran from its making to its frame
// by name and what the shell's thread did of it, as an opening's stall
// says all three. Joel's two drawers inside Start New Work took 864 and
// 820 ms "drawing it", with nothing made and nothing waited for, and the
// line named none of it, so the cause was found in a lab instead
// (2026-12-06). Launcher.qml's drawerMade notes the work while a drawer
// waits for its frame and hands it here with the times, so these are held
// on given times and no case judges one.

// The most of the launcher's own spans a drawer's wait keeps, as a
// listening keeps of the daemons' lines (Hearing.js's NOTED_MOST): its
// wait ends only at a frame or the shut, and a frame may be long coming
// with the screen off, while every refresh adds to them.
const SPANS_MOST = 512;

// What the frame's swap ran before a drawer's own turn at it: the frame's
// keys, its acts and whatever else waited on it, which a drawer's "drawing
// it" has always held. Named so where no work inside it has a name.
const TOLD = "what else its swap told";

// What Pacing.stallSpent says of a span none of whose work had a name.
const NONE_NAMED = /^\d+ unnamed$/u;

// Whether a drawer that took `ms` to its frame says more than its parts:
// one past the bar each of the launcher's menus is held to
// (Presented.inBar). His drawers took a median 14 ms, and each already
// says its parts past 8 (Trials.felt), so saying the rest for those would
// lengthen every line to explain none.
function asks(ms) {
    return !Presented.inBar(ms);
}

// What `work` gives of a drawer that took `ms` to its frame, where it asks
// for it, so none of it is worked out for one that doesn't.
function past(ms, work) {
    return asks(ms) ? work() : {};
}

// Whether a drawer's wait, `spans` or null where none waits, takes another.
function takes(spans) {
    return spans !== null && spans.length < SPANS_MOST;
}

// A drawer's time from the work begun for it to the frame that drew it,
// said as a slow key is, by its row's key, quoted so a title in it can't
// end the line early or forge another: `parts` what of it went on making
// it, `split` what of that went on which, as Trials.makingSplit says it,
// then waiting for its frame and drawing it, and how it came; and for one
// past the bar its drawing `apart` and its `tail` (`slow`), after those,
// so a line up to the bar reads as it always has.
function took(key, ms, parts, split) {
    return `launcher: drawer for ${Presented.quoted(key)} took ${ms} ms to its frame,`
        + ` ${parts.making} ms making${split}, ${parts.waiting} waiting for its frame,`
        + ` ${parts.drawing} drawing it${parts.apart ?? ""}, ${parts.came}${parts.tail ?? ""}`;
}

// What is said of the `all` ms after a drawer's making, its wait for its
// frame and the frame's drawing: the named work that ran then (`ranInto`,
// as Pacing.stallSpent says it) and what its thread did of it (`inSpan`,
// as Thread.spent gives it). Nothing of either where it wasn't read,
// nothing of the work where none of it had a name, as a frame waited for
// has none, and nothing at all of a wait that wasn't timed.
function afterMaking(all, ranInto, inSpan) {
    const whole = Math.round(all);
    if (!(whole >= 1)) {
        return "";
    }
    const named = ranInto && !NONE_NAMED.test(ranInto);
    return (named ? `; the ${whole} ms after its making ran into ${ranInto}` : "")
        + Thread.said(all, inSpan, `the ${whole} after its making`);
}

// A slow drawer's `apart` and `tail`, as `took` says them. `at` holds
// when it was made, when its frame's swap was heard, where it was, and
// now, on one clock; `ran` the spans noted between, `{ name, from, to }`;
// `split` its frame's times apart (Launcher.qml's frameSplit), to now, so
// its three add up to the drawing the line says; `thread` what its thread
// spent.
function slow(at, ran, split, thread) {
    const told = at.heard === undefined ? [] : [{ name: TOLD, from: at.heard, to: at.now }];
    return {
        apart: Thread.drawingApart(split),
        tail: afterMaking(at.now - at.made,
            Pacing.stallSpent(told.concat(ran), at.made, at.now), thread),
    };
}
