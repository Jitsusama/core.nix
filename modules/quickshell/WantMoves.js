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
// daemon says the thing had before a look or a gate summed otherwise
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
// one kept, so one held and then rung is one he heard.
function sounded(heard, address, thing, bell) {
    const want = WantRaisings.wantOf(address, thing);
    if (bell === "" || heard?.[want] === undefined) {
        return heard ?? {};
    }
    const came = bell === "rung" ? "rung" : "held";
    return Object.assign({}, heard,
        { [want]: Object.assign({}, heard[want], { sounded: came }) });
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

// A panel's remainder (WantRaisings.bareAfter). Time since the first
// bell decision, held or rung, is for the journal alone.
function bareSaid(address, thing, shown, bare) {
    const seconds = Math.max(0, Math.floor((Date.now() - bare.at) / 1000));
    return SessionLines.unrungFor(address, thing.wants, shown)
        + `the same ask said again, which came to the bell ${seconds} s before, `
        + `row ${Viewers.wordsSaid(bare.row, shown)}`;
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
