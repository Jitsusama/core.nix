// An opening's felt record (Pacing.js's feltBegun and feltTicked) watched
// on past the moment it became usable, so a stall that comes later is
// still seen. The record stops at the first `calmFor` ms with no late
// tick, and an opening whose first tenth of a second was calm said its
// longest stall then, whatever the thread ran after: 16 of Joel's 54
// openings from 3 to 4 Dec 2026 stalled 60 to 219 ms, 116 ms or more
// after the ask, and each was seen only because its start wasn't calm,
// its fill and its wake still running, so nothing says how many of the
// other 38 stalled unseen. Watched, it's `{ first, late, from, done }`:
// `first` the record as it was, kept once usable; `late` one begun then,
// which only counts stalls; `from` when it began; and `done` once
// `pace.watchFor` ms have passed since and the thread has been calm
// `pace.calmFor`, or `pace.watchMost` have, calm or not, so a thread that
// never calms doesn't hold the record open. A pace with no `watchFor` is
// done as it's usable, as before. Once usable, what Joel does is his own:
// a key, a click or the card's closing, read with the tick's clocks as
// `acted`, ends the watch before
// that tick is counted, since a letter's search or a pick's closing holds
// the thread as a stall of the opening's would, and each has a line of
// its own that times it.
//
// Before it's usable the record goes on counting whatever he does, as it
// always did, and the watch keeps beside it what was the opening's own:
// `before`, the earliest it could have been usable as its last tick of
// its own found it, which is when its thread was last late; `heard`,
// when what he first did was heard (`heard` below); `acted`, from when
// the thread's work may be his, as the tick after took it; `behind`,
// the longest stall that was the opening's own, as `{ stall, stallAt }`,
// which is what his key sat behind; and
// `picked`, when Return was heard on a row that wasn't held still, with
// the launcher up, whether the row then ran, asked or stepped in. Each
// time is -1 until known, and `behind` is null until he acts and where
// no tick of its own came late: the record keeps only its longest gap,
// so a fill that held the thread 140 ms was lost to his pick's closing
// of 160, and the line said nothing his keys had waited on (Y2YBTS,
// 2026-12-06). His key is heard only once the thread is free to
// hear it, so the opening's own time runs to `heard`, and to the tick
// before where a tick only says he acted: a close pressed while the
// thread still hung is so timed as late as the hang, where the tick
// that found the launcher shut read as a quick pick's (CGFUHT,
// 2026-12-06). Only the first is kept, since his own key's work holds
// the thread as the opening's would, and a second key heard after it
// would count that work the opening's.
.pragma library
.import "Pacing.js" as Pacing

function begun(now, clocks = {}) {
    return { first: Pacing.feltBegun(now, clocks), late: null, from: now, done: false,
        before: -1, heard: -1, acted: -1, picked: -1, behind: null, held: null };
}

// When what Joel did is heard, of the two the launcher can read: `input`,
// the key, button or wheel the shell last heard, where that's since the
// watch began, and `otherwise` where it isn't, as the moment the card
// fell to a closing no key of the shell's made, or -1 for neither.
function heardAt(felt, input, otherwise) {
    return input > felt.from ? input : otherwise;
}

// The watch with what Joel did heard, the first kept, and none before
// the watch began or once it's done.
function heard(felt, input, otherwise = -1) {
    const at = heardAt(felt, input, otherwise);
    return felt.done || felt.heard >= 0 || at < felt.from ? felt
        : Object.assign({}, felt, { heard: at });
}

// What was the opening's own of a tick that left it not yet usable
// (`first`), as `{ before, acted, behind }`: its record ticked once more
// at what he did, so a stall his key ended, or ran on from, counts up to
// the key and no further. A longest gap that was a tick on time is no
// stall to say.
function own(felt, first, pace, clocks) {
    if (felt.acted >= 0) {
        return { before: felt.before, acted: felt.acted, behind: felt.behind };
    }
    if (felt.heard < 0 && clocks.acted !== true) {
        return { before: first.calm, acted: -1, behind: null };
    }
    const at = Math.max(felt.heard, felt.first.last);
    const his = Pacing.feltTicked(felt.first, at, pace);
    const late = his.stall - pace.every > pace.within;
    return { before: his.calm, acted: at,
        behind: late ? { stall: his.stall, stallAt: his.stallAt } : null };
}

function ticked(felt, now, pace, clocks = {}) {
    if (felt.done) {
        return felt;
    }
    const first = Pacing.feltTicked(felt.first, now, pace, clocks);
    // The late tick it was last calm from, as `{ stall, stallAt }`: the
    // gap its usable time ends, whoever's work ran in it, which is the
    // record's longest only where no longer one came before or after.
    const held = first.calm === felt.first.calm ? felt.held
        : { stall: now - felt.first.last, stallAt: felt.first.last };
    if (first.usable < 0) {
        return Object.assign({ first, late: null, from: felt.from, done: false,
            heard: felt.heard, picked: felt.picked, held }, own(felt, first, pace, clocks));
    }
    const kept = { from: felt.from, before: felt.before, heard: felt.heard,
        acted: felt.acted, picked: felt.picked, behind: felt.behind, held };
    if (clocks.acted === true) {
        return Object.assign({ first, late: felt.late, done: true }, kept);
    }
    // Calm since the first was, so a watch already past is done at once,
    // and never usable itself, so it counts stalls for as long as it's
    // ticked. It begins at the clocks the first last read where this tick
    // gave none, so a stall's share is what passed in it, not their whole.
    const late = felt.late === null
        ? Object.assign(Pacing.feltBegun(now, { collected: clocks.collected ?? first.collected,
            thread: clocks.thread ?? first.thread }), { calm: first.calm })
        : Pacing.feltTicked(felt.late, now,
            { every: pace.every, within: pace.within, calmFor: Infinity }, clocks);
    const watched = now - felt.from;
    const done = watched >= (pace.watchMost ?? Infinity)
        || (watched >= (pace.watchFor ?? 0) && now - late.calm >= pace.calmFor);
    return Object.assign({ first, late, done }, kept);
}

// The watch with Return taken on a row while the launcher was up, heard
// as `heard` says, at `now` where no key of the shell's made it: it's
// what he did, and his pick where the opening isn't yet usable, the
// first such kept. One taken once it's usable or done is no part of it.
function picked(felt, input, now) {
    const noted = heard(felt, input, now);
    return noted.done || noted.first.usable >= 0 || noted.picked >= 0 ? noted
        : Object.assign({}, noted, { picked: heardAt(noted, input, now) });
}

// The record to say: the first's, with the longest stall of the whole
// watch, what the collector and the thread did in it, and when it began.
function told(felt) {
    const late = felt.late;
    if (late === null || late.stall <= felt.first.stall) {
        return felt.first;
    }
    return Object.assign({}, felt.first, { stall: late.stall, stallAt: late.stallAt,
        stallCollected: late.stallCollected, stallThread: late.stallThread });
}

// A stall as the line says one, each time by `since`, or nothing where
// it's the stall the line's head names from `ticks`, as long and begun
// where it was, to the ms.
function stallSaid(one, ticks, since) {
    const ran = Math.round(one.stall);
    const began = since(one.stallAt);
    const named = ran === Math.round(ticks.stall) && began === since(ticks.stallAt);
    return named ? "" : `after a stall of ${ran} ms begun ${began} ms in`;
}

// The stall his key sat behind, for the line: nothing where there was
// none, or where the line's head names it.
function behindSaid(behind, ticks, since) {
    return behind === null ? "" : stallSaid(behind, ticks, since);
}

// The stall an opening told usable was usable only after, as `{ stall,
// stallAt }`, where its line says it apart from its head, each time
// since `from`: null where it wasn't told usable, where no tick came
// late and where the head names that stall. What ran in it is worked out
// only for one this gives (Launcher.qml's feltSaid).
function heldApart(felt, from) {
    const ticks = told(felt);
    const held = felt.held ?? null;
    if (ticks.usable < 0 || held === null) {
        return null;
    }
    return stallSaid(held, ticks, at => Math.round(at - from)) === "" ? null : held;
}

// `, he having acted A ms in`, each time by `since`, where he did before
// stall `one` ended: what ran in it from then was his key's work and not
// the opening's. Nothing where he hadn't.
function actedSaid(felt, one, since) {
    const his = felt.acted >= 0 && felt.acted < one.stallAt + one.stall;
    return his ? `, he having acted ${since(felt.acted)} ms in` : "";
}

// The same for the line's head, where the stall the head names is the one
// an opening told usable was usable only after, so heldApart leaves it
// to the head: the head said nothing of his key there, and its stall
// read as the opening's own (#9016's round).
function headActed(felt, from) {
    const held = felt.held ?? null;
    if (told(felt).usable < 0 || held === null || heldApart(felt, from) !== null) {
        return "";
    }
    return actedSaid(felt, held, at => Math.round(at - from));
}

// The stall an opening told usable was usable only after, for the line's
// end, with what ran in it (`ranInto`): nothing where heldApart gives
// none. The head names the longest of the whole watch, which may come
// long after: Joel's chord openings of 8 Dec 2026 were usable 77 to 144
// ms in, each line naming only a drawer's stall 327 to 679 ms in, so
// nothing said what to cut. Where he acted before that stall ended, what
// ran in it from then was his key's work and not the opening's, so the
// line says when he did (#8991's round).
function heldSaid(felt, from, ranInto) {
    const held = heldApart(felt, from);
    if (held === null) {
        return "";
    }
    const since = at => Math.round(at - from);
    return `; usable only ${stallSaid(held, told(felt), since)}`
        + actedSaid(felt, held, since) + (ranInto === "" ? "" : `: ${ranInto}`);
}

// The opening's line for the journal, past the launcher's tag, each time
// in whole ms since `how.from`, its chord where `how.chord` and its ask
// otherwise. One told usable says when, its longest stall and, where it
// had one, how far in that began, `, he having acted A ms in` where that
// stall is the one it was usable only after and he did before it ended,
// and what ran in it (`how.ranInto`). One
// not told usable says how long it waited to `how.now`, the same of its
// stall, `, closed first` unless the launcher is still `how.up`, and
// then, after a `;`, what the watch knows of it: `not usable before N
// ms`, `after a stall of S ms begun I ms in` where the stall his key sat
// behind isn't the one the line already names, `picked N ms in` and
// `asked again` where another opening was asked over it (`how.again`).
// `how.tail` ends either, the collector's and the thread's words, each
// opening with a `;` of its own, and after it one told usable says the
// stall it was usable only after, where that isn't the one its head
// names: `; usable only after a stall of S ms begun I ms in`, then
// `, he having acted A ms in` where he did before it ended, then `: `
// and what ran in it (`how.heldBy`).
//
// Four read a line told usable, each its first time alone, so what
// follows that is free to say more: launcher.rs in modules/health/src
// and modules/call-under-load/src, modules/pain-points/src/pain.rs and
// modules/cadence/src/speed.rs, the second of which holds such a line.
// modules/call-under-load/src/launcher.rs reads these words for the
// hour's figures, and takes `, closed first` only at the line's end or
// before a `;`, which is why what the watch knows follows one. It holds
// the three that may open that part as its KNOWN, and in `known` the
// order of all four and each time's `N ms` or `N ms in`: a word moved
// on either side of that `;` moves its reader in the same change, and
// tests/pacing.qml holds every form. What follows the watch's part
// (`how.tail`) is the collector's, the thread's and the loop's turns'
// to word, and holds no `;` but the one each opens with: a span's name
// said there has its own taken out (Thread.js's turned), since the
// reader takes the last part that opens as the watch's for the watch's.
function said(felt, how) {
    const ticks = told(felt);
    const since = at => Math.round(at - how.from);
    const stalled = Math.round(ticks.stall);
    const acted = headActed(felt, how.from);
    const stall = `, its longest stall ${stalled} ms`
        + (stalled > 0 ? `, ${since(ticks.stallAt)} ms in${acted}: ${how.ranInto}` : "");
    const whence = how.chord ? "the chord" : "the ask";
    if (ticks.usable >= 0) {
        return `opening usable ${since(ticks.usable)} ms from ${whence}${stall}${how.tail}`
            + heldSaid(felt, how.from, how.heldBy ?? "");
    }
    const known = [felt.before < 0 ? "" : `not usable before ${since(felt.before)} ms`,
        behindSaid(felt.behind, ticks, since),
        felt.picked < 0 ? "" : `picked ${since(felt.picked)} ms in`,
        how.again ? "asked again" : ""].filter(part => part !== "");
    return `opening not usable ${since(how.now)} ms from ${whence}${stall}`
        + (how.up ? "" : ", closed first")
        + (known.length > 0 ? `; ${known.join(", ")}` : "") + how.tail;
}
