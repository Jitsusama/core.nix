.pragma library
.import "Pacing.js" as Pacing
.import "Trials.js" as Trials

// What a search of what's typed does about the sources whose answers it
// waits for (Launcher.qml's searchNow). A source such as the notices,
// found by their daemon, answers a moment after the key, and a key's list
// waits for it a little so its rows land in one frame (Y2YBTS,
// 2026-11-11). Typing holds such a key and drops one held before it, whose
// search is never made, so no stale search runs. Every other key and
// setter that reads what was found searches the held key at once, without
// the answers not come, so Return acts on what the text finds rather than
// waiting for them or acting on the rows of the letters before.
//
// `now` is the launcher as the search comes: `due`, the keys not yet
// searched, which time it; `held`, the key held for answers, { due, ... },
// or null; `typing`, whether typing asked; and `asking`, whether a question
// is open, which waits on no answer. `waitingOn()` asks the sources whose
// search awaits an answer and gives them, called only when one could be
// held.
//
// Answers null when there's nothing to search; { hold: sources, due } to
// hold the key for them; or { due, waited } to search now, `waited` the
// held key whose wait this ends, or null where typing went over it.
// What the field read before the key now coming, so a trial counts only the
// letters it brought: the text the last key not yet searched left there,
// `due`'s or the held key's, or else `searched`, what was last searched.
function before(now, searched) {
    const keys = (now.held?.due ?? []).concat(now.due);
    return keys.length > 0 ? keys[keys.length - 1].text : searched;
}

function next(now, waitingOn) {
    if (now.due.length === 0 && (now.typing || now.held === null)) {
        return null;
    }
    const timed = (now.held?.due ?? []).concat(now.due);
    if (now.typing && !now.asking) {
        const sources = waitingOn();
        if (sources.length > 0) {
            return { hold: sources, due: timed };
        }
    }
    return { due: timed, waited: now.typing ? null : now.held };
}

// The source of the place held (`steps`, Launcher.qml's held): the deepest
// step's that has one, or null at home. A row of its own stepped into, as
// a group of Emoji is, has none, and is searched by that source all the
// same.
function deepestSource(steps) {
    const sources = steps.map(step => step.row.from ?? null).filter(from => from !== null);
    return sources[sources.length - 1] ?? null;
}

// The sources whose search of `text` awaits an answer, each asked now
// (`next`'s waitingOn, as Launcher.qml's awaitedFor gives it): every one
// of `sources` at home, as a search there gathers each collection, from
// two letters on; or inside a place, the place's own. Inside a row of a
// place that finds what's typed itself, as a group of Emoji does, the row
// says whether that waits (`awaits`) and its place's source is what's
// waited on, since that source says when it's answered (foundMore): asked
// of a source alone, no key in a group was held, so each listed what
// stood for its answer and then, a frame on, the answer. A row that says
// so with no place above it isn't asked, as nothing would say its answer
// came and every key would wait its whole bound.
function awaitedOf(steps, sources, text) {
    if (steps.length === 0) {
        if (text.replace(/\s+/g, "").length < 2) {
            return [];
        }
        return sources.filter(source => source.awaits?.(text) === true);
    }
    const row = steps[steps.length - 1].row;
    if (row.from) {
        return row.from.awaits?.(text) === true ? [row.from] : [];
    }
    const place = deepestSource(steps);
    return place !== null && row.awaits?.(text) === true ? [place] : [];
}

// What a source's answer does about the key held for answers (`held`, or
// null) and the key listed without them (`late`, lateOf's, or null), as
// { late, lateLeft, waiting }. `late` is what that answer comes late to,
// { text, began }, or null, and `lateLeft` the mark without that source.
// It's said whether or not another key is held by now: read only where
// none was, a mark whose key was typed over stood through the next key's
// hold, its answer taken there, and called a later answer late by all the
// seconds since (a council, 2026-12-08). So what's said is the first
// answer that source gave since the key, which inside a row is the next
// key's where the late one's was typed over by words asked in their turn.
// An answer the source doesn't take ends the mark the same way
// (droppedTakes), as an ask left unanswered does (leftTakes). `waiting` is
// the sources the held key still waits on, or null where none is held or
// it doesn't wait on this one.
function answerTakes(held, late, source) {
    const came = late?.sources.includes(source) === true;
    const still = came ? late.sources.filter(one => one !== source) : [];
    const left = { text: late?.text, sources: still, began: late?.began };
    return {
        late: came ? { text: late.text, began: late.began } : null,
        lateLeft: !came ? late : still.length === 0 ? null : left,
        waiting: held?.sources.includes(source) === true
            ? held.sources.filter(one => one !== source) : null,
    };
}

// What the end of an ask the source let go does about the key listed
// without that source, as { late, left, lateLeft }: its words were typed
// over or typed back from, and its answer came and was dropped (`came`),
// or never came, its daemon gone or refusing it. Either ends the mark. One
// that came is `late` to that key, as one taken is. One that never came is
// late for nothing: the marked key is given as `left`, to be said as an
// ask left unanswered. Neither reads a key held: it waits on its own ask,
// never on one let go, and that ask's own ending speaks for it. Let go of
// here by one that never came, a key held on the place's search was listed
// as a live daemon refused an older ask made inside a row, without the
// answer still coming and again with it, the two frames a hold is there to
// prevent (a council, 2026-12-09). Chosen here, where a case reaches it: in
// the launcher's handler no case held a daemon's going from being
// journalled as an answer come late (a council, 2026-12-08).
function droppedTakes(late, source, came) {
    const took = answerTakes(null, late, source);
    return {
        late: came ? took.late : null,
        left: came ? null : took.late,
        lateLeft: took.lateLeft,
    };
}

// What an ask left unanswered does about both keys, as { left, lateLeft,
// waiting }: the ask for what's typed, its daemon gone or refusing it. No
// answer of its being on its way, a key held for that source waits on it
// no longer (`waiting`), and a key listed without it is given as `left`,
// late for nothing.
function leftTakes(held, late, source) {
    const took = answerTakes(held, late, source);
    return { left: took.late, lateLeft: took.lateLeft, waiting: took.waiting };
}

// What an answer taken or an ask left does next about the key held for
// answers (`held`, or null), given what that ending leaves it waiting on
// (answerTakes' and leftTakes' `waiting`, null where it changes nothing),
// as { held, sources, lists }: whether a key is held at all, which the
// launcher's handler reads to list nothing more itself while one is; the
// sources it now waits on, or null where they stand as they were; and
// whether it's listed now, which is once it waits on none. Worked out
// here, where cases reach it: in the launcher no case held the listing,
// so with it gone every held key waited out its whole bound and every
// check stayed green (a council, 2026-12-09).
function heldTakes(held, waiting) {
    if (held === null) {
        return { held: false, sources: null, lists: false };
    }
    if (waiting === null) {
        return { held: true, sources: null, lists: false };
    }
    return { held: true, sources: waiting, lists: waiting.length === 0 };
}

// Whether what's shown may be listed again under the words listed last,
// as a refresh, a place made again or an answer come late lists it (the
// launcher's reshow and moreFoundNow): never while a key is held for its
// answers (`held`, or null). The held key's words are typed and not yet
// listed, so a listing made again then asked every source for the words
// before them, with the key's own ask still out: a source wanting only
// the words asked last took the key's answer for one to other words, and
// the key waited out its bound with its answer come, or the older words'
// answer ended its wait (councils, 2026-12-09). Nothing shown is lost by
// it: the held key is listed within its bound, every source asked afresh
// under whatever is held by then.
function listsAgain(held) {
    return held === null;
}

// What a source's one row at home is to the row that stood for its answer.
// While its answer is asked, what a source lists may only stand for it
// (`stands`), as Agents lists the cells its last answer found that still
// hold the letters, and home shows the best of those as that source's row.
// An answer come late is said again in place, where a row gone stays,
// dimmed, and what was found comes in after it: "lat 1998" typed at home
// among 2,000 cells led with Lat 1990 Quest, dimmed and under the cursor,
// the cell asked for below it, so Return went nowhere (a hand run,
// 2026-12-14). So the row listed for a source takes the place of the one
// that stood for it at the key's own listing, the cursor with it. `stood`
// is that row's id, undefined where none of the source's has been listed
// since the key, and `id` the id of its row now. Says `stood`, what to
// keep as having stood, and `as`, the id the row takes the place of, or
// null where it is its own.
function stoodTakes(stood, stands, id) {
    return {
        stood: stood ?? (stands ? id : undefined),
        as: stood === undefined || stood === id ? null : stood,
    };
}

// The rows shown, but for one that only stood for its source's answer and
// that nothing listed now takes the place of: the source answered with
// nothing, so it goes, where a row that went stays dimmed. `id` is what
// pairs a row with the one it takes the place of.
function stoodLeft(shown, now, id) {
    if (!shown.some(row => row.stands === true)) {
        return shown;
    }
    const listed = Object.create(null);
    for (const row of now) {
        listed[id(row)] = true;
    }
    return shown.filter(row => row.stands !== true || listed[id(row)] === true);
}

// What the end of one of a source's asks says to whoever waits on that
// source, where several may be out at once and only the words searched
// last are wanted (NoticeAsks.qml's searchAnswered), as { says, told }:
// "found" for an answer to the wanted words, "dropped" for one to other
// words, "left" for one that never came, its daemon gone or refusing, or
// null. The ask is { wanted, asked, out, told }: the words wanted, those
// this ask was for, how many asks have an answer on its way still, and
// the wanted words an ending has spoken for since a wait last began, on
// an ask made then or one already out (the caller clears it at both),
// given back as `told` now stands. The wanted words' own ending always
// speaks. Another's speaks only as the last out, and only where no ending
// has spoken for the wanted words yet: typed on from and back to with
// both asks out, each ending spoke, and one wait was ended twice (a
// council, 2026-12-08). Whichever ending speaks, it speaks for the wanted
// words: an ask past its bound counts as out no longer, so its answer can
// come after the last out has spoken, and spoke again where only the
// wanted words' own ending was kept (a council, 2026-12-09).
function endSays(ask, came) {
    const own = ask.wanted === ask.asked;
    if (!own && (ask.out > 0 || ask.told === ask.wanted)) {
        return { says: null, told: ask.told };
    }
    const told = ask.wanted;
    if (!came) {
        return { says: "left", told };
    }
    return { says: own ? "found" : "dropped", told };
}

// What a held key whose bound ran out leaves late, so each source still to
// answer says how late it came: what was typed, those sources and when
// they were asked. Null where the launcher closed first, since closing
// doesn't stop the wait and nobody waits on answers once it's shut, so
// none is late and no key was listed without them (Launcher.qml).
function lateOf(waited, open) {
    return open ? { text: waited.text, sources: waited.sources, began: waited.began } : null;
}

// How long a held key waited for its answers, from when they were asked
// (`held.began`) to `now`, and how much of that came past its `bound`
// when the bound's timer ended it (`timedOut`): a timer fires only once
// the shell's thread is free, so time past the bound is time the key
// waited behind the shell's other work, such as frames being drawn,
// rather than on any answer. An answer ending the wait is behind nothing.
function waitedOf(held, now, bound, timedOut) {
    const waited = Math.max(0, Math.round(now - held.began));
    return { waited, behind: timedOut ? Math.max(0, waited - bound) : 0 };
}

// What a held key waited behind once its bound was out, from the work the
// launcher noted while it was held (Launcher.qml's heldSpans), as
// `listed`, `{ at, spans, collected }`, says them as it's listed: each span
// `{ name, from, to }` by the shell's own clock, as `held.from` and `at`,
// when the wait ended, are; most first, then what none named, as an
// opening's stall is (Pacing.stallSpent). Joel's fastest letters spent
// 730 of their 1,054 ms past 50 behind the shell's other work, which said
// nothing of what (RTOIMQ, 2026-11-17). The collector's time, from
// `held.collected` to `collected`, is said after as the whole wait's,
// since the count is read only as the key is held and listed, and it runs
// inside whatever was running; left out where it took none. Ended on its
// bound, or before, it names nothing.
function behindOn(held, listed, bound) {
    const { at, spans, collected } = listed;
    const past = held.from + bound;
    if (!(at > past)) {
        return "";
    }
    const collecting = Math.round(collected - held.collected);
    return [Pacing.stallSpent(spans, past, at),
        collecting > 0 ? `collecting ${collecting} over the whole wait` : ""]
        .filter(part => part !== "").join("; ");
}

// A held key's wait as its line says it, once it's listed (behindOn's
// `listed`): how long, how far past its bound, and what that was behind,
// all from `held.from` by the shell's clock, so the time behind and what
// it names add up. Timed from `held.began`, the wall clock's, one said
// 2 ms behind and named 1 (the keys lab, 2026-11-18).
function heldFor(held, listed, bound) {
    const timedOut = held.timedOut === true;
    return Object.assign(waitedOf({ began: held.from }, listed.at, bound, timedOut),
        { behindOn: timedOut ? behindOn(held, listed, bound) : "" });
}

// The frame a key held, or an opening felt, goes on noting: the one in
// flight where a hold or an opening was already `listening`, as a key
// typed over a held one is, since a frame begun then was being noted;
// else a fresh one, as a frame begun while nothing listened would be
// noted from then.
function frameHeld(frame, listening) {
    return listening ? frame : Pacing.feltUnframed();
}

// What the frame being drawn has run that Pacing.feltFramed hasn't said
// yet, as of `at`: rows laid out for a frame not yet animating, and a sync
// not yet heard to end, said up to `at`, the bound's timer firing, the
// first the shell's thread is heard after it. A key's bound can end on the
// timer queued behind a sync, ahead of the call that notes it, so the work
// it waited behind would otherwise be said as unnamed (a council,
// 2026-11-18).
function frameOpen(frame, at) {
    const open = frame.syncFrom < 0 ? [] : [{ name: "syncing", from: frame.syncFrom, to: at }];
    if (frame.rows !== null) {
        open.push({ name: "laying out", from: frame.rows.from, to: frame.rows.to });
    }
    return open;
}

// What a held key's frame still had open when its wait ended: said up to
// the bound's timer firing, where the bound ended it, since the timer's
// own work after that isn't the sync; else up to the listing `at`.
function heldOpen(frame, held, at) {
    return frameOpen(frame, held.firedAt ?? at);
}

// The render thread's steps of each frame in `frames`, as
// FramePresentation's timesOf says them with the frame's number, that
// held the shell's thread from `from` to `to`: its render, then its swap,
// which waits on the compositor, and can wait on the GPU drawing what the
// render handed it.
function drawingHeld(frames, from, to) {
    const steps = [];
    for (const frame of frames) {
        steps.push(
            { name: "waiting on the last render", from: frame.rendering, to: frame.rendered },
            { name: "waiting on the last swap", from: frame.rendered, to: frame.swapped });
    }
    return steps.filter(step => step.from > 0 && step.to > step.from)
        .map(step => ({ name: step.name, from: Math.max(step.from, from),
            to: Math.min(step.to, to) }))
        .filter(step => step.to > step.from)
        .sort((one, other) => one.from - other.from);
}

// One span the shell's thread was said syncing, told apart by the render
// thread's times. Qt's threaded loop polishes before it says animating,
// then posts the sync and waits (qsgthreadedrenderloop.cpp's
// polishAndSync), so until the render thread takes the sync the shell's
// thread waits on it: on a frame before's render or swap where that ran,
// else before the sync, which holds both the render thread beginning the
// frame, where it can wait for a buffer (syncAndRender's beginFrame), and
// the shell's own handlers of animating run after the span opened, and so
// names neither's owner. Those handlers can run while a frame before
// still renders or swaps, so those waits are at most what it held. Then
// the sync itself, then what the shell's thread ran after it let go (its
// animations advanced, and what was queued ahead of the call ending the
// span); on a loop rendering on the shell's thread, as in a sandbox, that
// also holds the frame's own render and swap. Where no frame's sync began
// within it, as one whose window wasn't ready to render, whose slot a
// newer frame took, or one synced longer before the key's frame than the
// ring's sixteen, what no step names is said as untimed syncing. Its own
// step isn't said as syncing, which names the whole span where it isn't
// told apart, as an opening's stall does (Pacing.stallSpent).
function syncSplit(span, frames) {
    const own = frames.filter(frame => frame.synchronizing >= span.from
        && frame.synchronizing <= span.to)
        .sort((one, other) => one.synchronizing - other.synchronizing)[0];
    const took = own === undefined ? span.to : own.synchronizing;
    const rest = own === undefined ? "untimed syncing" : "before the sync";
    const parts = [];
    let at = span.from;
    for (const step of drawingHeld(frames.filter(frame => frame !== own), span.from, took)) {
        if (step.from > at) {
            parts.push({ name: rest, from: at, to: step.from });
        }
        // A step wholly inside one already said is passed over, so no
        // millisecond is said twice.
        if (step.to > at) {
            parts.push({ name: step.name, from: Math.max(step.from, at), to: step.to });
            at = step.to;
        }
    }
    if (took > at) {
        parts.push({ name: rest, from: at, to: took });
    }
    if (own === undefined) {
        return parts;
    }
    // The patch sets both sync times on the render thread at once, so a
    // sync with no end comes only from a read gone wrong; it's said as
    // taking none, so the time after isn't put back under the sync.
    const synced = own.synchronized > took ? Math.min(own.synchronized, span.to) : took;
    if (synced > took) {
        parts.push({ name: "the sync itself", from: took, to: synced });
    }
    if (span.to > synced) {
        parts.push({ name: "after the sync", from: synced, to: span.to });
    }
    return parts;
}

// Each span said syncing told apart (syncSplit), the rest as they were.
// The shell's thread is said syncing from its frame's animating to the
// sync letting it go, so "sta" said syncing 68 where its own frame's sync
// took 1 by the render thread (Joel, 2026-11-18).
function syncsSplit(spans, frames) {
    const split = [];
    for (const span of spans) {
        split.push(...(span.name === "syncing" ? syncSplit(span, frames) : [span]));
    }
    return split;
}

// What a held key waited behind (behindOn), with its syncs told apart by
// the render thread's times of the frames around it, read as its line is
// said, once the frames synced while it was held have rendered.
function behindSplit(behind, frames, bound) {
    return behindOn(behind.held, Object.assign({}, behind.listed,
        { spans: syncsSplit(behind.listed.spans, frames) }), bound);
}

// The frames FramePresentation still has the times of, oldest first, each
// with its number, read back from `last`, the newest begun. The newest
// may be begun and not yet rendered, so has no times, and is passed over;
// its slot then still holds the frame the ring's size before it, so the
// ring's frames are counted from the newest rendered. The read ends at the
// first a newer frame's slot took, as Trials.begunBefore's does, or at the
// ring's size, should timesOf ever give a slot's times for a frame not its
// own.
function framesTimed(last, timesOf) {
    const frames = [];
    const newest = last > 0 && timesOf(last).rendered > 0 ? last : last - 1;
    for (let frame = newest; frame > 0 && newest - frame < Trials.FRAMES_KEPT; frame--) {
        const times = timesOf(frame);
        if (!(times.rendered > 0)) {
            break;
        }
        frames.unshift(Object.assign({ frame }, times));
    }
    return frames;
}

// How many held keys' waits are kept for their frames' swaps: more than a
// burst types before the first's frame is swapped, which took 57 ms behind
// a compositor's swap (Joel's "sta", 2026-11-18).
const HELD_KEPT = 8;

// The held keys' waits kept until each key's frame is swapped, with one
// more, `behind` ({ held, listed }, as behindSplit takes it) for the key
// whose search made `parts`; the oldest goes past HELD_KEPT. Each is kept
// by its key's parts, so a key typed before an earlier one's frame was
// swapped doesn't take its place.
function heldKept(kept, parts, behind) {
    return kept.slice(-(HELD_KEPT - 1)).concat([Object.assign({ parts }, behind)]);
}

// The wait kept for the key whose search made `parts`, as its frame is
// swapped, or null, and what's kept without it.
function heldDrawn(kept, parts) {
    const behind = kept.find(one => one.parts === parts) ?? null;
    return { behind, kept: kept.filter(one => one !== behind) };
}
