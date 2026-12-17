// What a later start of a session moved of an ask that went by the
// want bell, its sum or its want, against the raisings the bell keeps
// (WantRaisings.js), and the journal's line of each. No bell is judged
// by either answer here: an ask has one bell by its want and its count
// (WantRaisings.js's wantAgain). These say what that leaves unasked,
// so it is counted from the journal: asks whose bell was held came
// back at each start to be judged again, two of them ringing hours
// after they began (his desktop, 2026-12-16), and nothing kept showed
// whether their sums or their wants had moved.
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

// Whose ask a line here is of: its session, and the kind of want it
// asks under, "a want" where it says none.
function asked(address, thing, shown) {
    const kind = (thing?.wants ?? "") === "" ? null : thing.wants;
    return `sessions: an ask of ${Viewers.idSaid(address, shown)} `
        + `(${SessionLines.wantSaid(kind, shown)})`;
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
