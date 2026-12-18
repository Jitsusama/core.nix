// What a later start of a session moved of an ask that went by the
// want bell, its sum or its want, against the raisings the bell keeps
// (WantRaisings.js), and the journal's line of each. No bell is judged
// by either answer here: an ask has one bell by its want and its count
// (WantRaisings.js's wantAgain). These say what that leaves unasked,
// so it is counted from the journal: asks whose bell was held came
// back at each start to be judged again, two of them ringing hours
// after they began (his desktop, 2026-12-16), and nothing kept showed
// whether their sums or their wants had moved.
//
// And what an ask raised over another of its want took the place of:
// each has a bell of its own, and without its line the journal said
// the same words twice for two asks (tookSaid), while his row, which
// keeps its place and its beginning, read as one thing standing
// (wantTook).
//
// And the two pains of the bell that it can tell by itself, each a
// line of fixed words the machine's count of its own pains hears
// (pain, painSaid): until the shell said them a session watching his
// journal found them first (Q7BIQQ's count, 2026-12-17).
.pragma library
.import "SessionLines.js" as SessionLines
.import "Viewers.js" as Viewers
.import "WantRaisings.js" as WantRaisings

// The sum the ask that went by the bell of a thing's want said, the
// highest raising of it that did, where the thing says another: ""
// where it says that sum or none, where that ask said none, and where
// none of its want went by. Nor is it another where it is the sum the
// daemon says the thing had before it summed a look otherwise
// (`sumWas`, WantSums.js): the daemon moved that one, and no start.
// Asked of one a start said again (wantAgain), so the journal says
// how often a start moves an ask's sum, which is what the bell asked
// for until it rang late.
function sumWent(heard, address, thing) {
    const was = heard?.[WantRaisings.wantOf(address, thing)];
    const sum = String(thing?.sum ?? "");
    const went = Object.keys(was?.rang ?? {}).find(one => was.rang[one] === was.belled) ?? "";
    return sum === "" || went === sum || went === thing?.sumWas ? "" : went;
}

// The want an ask of a thing's sum went by the bell under, another of
// its session and kind, where none of the thing's own want did: the
// newest such kept, as the harness names one, and "" where there is
// none, where it says no sum, or where its want names no kind. A want
// is named by its kind and its start, so an ask a start says again
// under another start is a want nothing kept meets, judged for a bell
// as a new one is: an approval came back so, 148 ms earlier (DM2UB0's
// read, 2026-12-17). The start is the harness's to keep, and nothing
// is held silent by this: the journal is told, so how often it moves
// is counted. The same words asked again hours on meet it too, a
// want of their own, which the two starts in the line tell apart.
function wantElsewhere(heard, address, thing) {
    const own = WantRaisings.wantOf(address, thing);
    const sum = String(thing?.sum ?? "");
    const kind = own.slice(0, own.indexOf("@") + 1);
    if (kind === "" || sum === "" || heard?.[own]?.belled !== undefined) {
        return "";
    }
    const under = Object.keys(heard ?? {}).filter(want => want !== own && want.startsWith(kind)
        && Number.isFinite(heard[want]?.rang?.[sum]));
    const newest = under[under.length - 1] ?? "";
    return newest.slice(WantRaisings.addressed(address).length + 1);
}

// The raisings with what became of the bell asked for a thing kept
// beside its want: "rung" where it sounded and "held" where his
// absence, the lock, held notices, still keys or a call held it
// (`bell`, as Sessions.qml's sounds is told it). As they were where
// no sound was asked or nothing is kept of that want: a bell told of
// after its ask left makes no want. The newest bell of a want is the
// one kept, so one held and then rung is one he heard. Which raising
// it was the bell of is kept beside it (`soundedOf`), where the thing
// counts one: an ask shown in its window makes no sound, so the
// newest bell of its want is an earlier ask's, and the line of an ask
// that takes its place must not say that bell was its own (tookSaid).
function sounded(heard, address, thing, bell) {
    const want = WantRaisings.wantOf(address, thing);
    if (bell === "" || heard?.[want] === undefined) {
        return heard ?? {};
    }
    const came = bell === "rung" ? "rung" : "held";
    const raised = thing?.answers?.raised;
    return Object.assign({}, heard,
        { [want]: Object.assign({}, heard[want], { sounded: came },
            Number.isFinite(raised) ? { soundedOf: raised } : {}) });
}

// Which pain a bell that rang is, for an ask whose sum went by the
// bell under another want of its session (`under`, wantElsewhere's):
// "held" where that one's bell was held, so he first hears now what
// was asked then, "moved" where it rang, so he is rung twice for one
// act, and "" where no sound was asked for it or there is none.
function pain(heard, address, under) {
    const was = under === "" ? undefined
        : heard?.[`${WantRaisings.addressed(address)} ${under}`]?.sounded;
    if (was === "held") {
        return "held";
    }
    return was === "rung" ? "moved" : "";
}

// The journal's line of each pain: an opening and a sentence that
// never change and name no session, want or sum, since the count
// hears a line by its words and holds them to these very lines
// (Y2YBTS passed the sentences, 2026-12-18).
const PAINS = {
    held: "sessions: own pain: A held bell rang at a later raising",
    moved: "sessions: own pain: An ask the person had heard rang again under another want",
};

// The line of the pain `what` (pain's), "" for none.
function painSaid(what) {
    return what === "held" || what === "moved" ? PAINS[what] : "";
}

// Whose ask a line here is of: its session, and the kind of want it
// asks under, "a want" where it says none.
function asked(address, thing, shown) {
    const kind = (thing?.wants ?? "") === "" ? null : thing.wants;
    return `sessions: an ask of ${Viewers.idSaid(address, shown)} `
        + `(${SessionLines.wantSaid(kind, shown)})`;
}

// Whole seconds since `at`, in milliseconds, and never fewer than
// none: how long ago an ask came to the bell, for the journal alone.
function secondsSince(at) {
    return Math.max(0, Math.floor((Date.now() - at) / 1000));
}

// A panel's remainder (WantRaisings.bareAfter). Time since the first
// bell decision, held or rung, is for the journal alone.
function bareSaid(address, thing, shown, bare) {
    return SessionLines.unrungFor(address, thing.wants, shown)
        + `the same ask said again, which came to the bell ${secondsSince(bare.at)} s before, `
        + `row ${Viewers.wordsSaid(bare.row, shown)}`;
}

// When a thing asked took the place of another ask of its want, in
// milliseconds, and NaN where it took none: it is the highest raising
// of its want that went by the bell, and that one took a lower one's
// place (WantRaisings.js's wantBelled keeps when). Asked of the very
// ask a row shows, so the first, leading its row again once the one
// over it is answered, says nothing of a change, and neither does one
// that counts no raising. One a later start says again is that ask
// still, and keeps the time it had.
function wantTook(heard, address, thing) {
    const was = heard?.[WantRaisings.wantOf(address, thing)];
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && was?.belled === raised && Number.isFinite(was.tookAt)
        ? was.tookAt : Number.NaN;
}

// Each want that keeps such a time, with the raising it is of and the
// time, a line each: words, so what reads them is told only as one
// moves. A row made before the bell weighed its ask is made again by
// this (launcher/Now.qml's forYouHeard).
function wantsTook(heard) {
    return Object.keys(heard ?? {}).filter(want => Number.isFinite(heard[want]?.tookAt))
        .map(want => `${want} ${heard[want].belled} ${heard[want].tookAt}`).join("\n");
}

// An ask that took the place of another of its want (WantRaisings.js's
// wantTakes, asked of the raisings kept before it went by the bell,
// `heard`), said once and before the line of what came of its own
// bell: how long before it the highest raising of its want that went
// by came to the bell, and what came of that one's bell, rung or
// held, where the bell kept of its want is its own (sounded): one
// shown in its window, put off or older than the shell made no sound.
// Then the row both stood on, last, as a panel's remainder says its
// own (bareSaid). Counted from the journal as asks changed under a
// standing want (K205V7, 2026-12-18), so it holds none of the words
// the bell's own lines are counted by. "" where it took no place.
function tookSaid(heard, address, thing, shown) {
    if (!WantRaisings.wantTakes(heard, address, thing)) {
        return "";
    }
    const row = WantRaisings.wantOf(address, thing);
    const was = heard[row];
    const own = was.soundedOf === was.belled ? was.sounded : "";
    const came = { rung: " and rang", held: " and was held" }[own] ?? " with no sound kept";
    return `${asked(address, thing, shown)} took the place of another under one want, `
        + `which came to the bell ${secondsSince(was.belledAt)} s before${came}, row `
        + Viewers.wordsSaid(row, shown);
}

// An ask a later start of its session said again under another sum
// than the one that went by the bell of its want (`went`, sumWent's),
// said beside the line that no bell rang for it, with both sums.
function sumMoved(address, thing, shown, went) {
    return `${asked(address, thing, shown)} that a start said again says the sum `
        + `${Viewers.idSaid(String(thing?.sum ?? ""), shown)}, where the one that went by the `
        + `want bell said ${Viewers.idSaid(went, shown)}`;
}

// An ask whose want never went by the bell, of a sum that did under
// another want of its session and kind (`went`, wantElsewhere's),
// with both wants. Said whatever comes of its bell, which the line
// after says.
function wantMoved(address, thing, shown, went) {
    return `${asked(address, thing, shown)} under the want `
        + `${Viewers.idSaid(String(thing?.answers?.want ?? ""), shown)} says the sum `
        + `${Viewers.idSaid(String(thing?.sum ?? ""), shown)}, as one that went by the want `
        + `bell under ${Viewers.idSaid(went, shown)} did`;
}
