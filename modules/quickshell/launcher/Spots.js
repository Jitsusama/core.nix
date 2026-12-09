// The spots of each thing a collection holds, kept thing by thing across
// closings (Launcher.qml's spotsFrom). A collection whose source changed
// made every thing's parts again: Joel's closing at 14:36 on 2026-11-11
// made 249 rows, Sound's 111 and Displays' 87, for a change to one
// device or one screen's level. A source that says what one thing's
// parts are made of (its spotsStampOf) has only the things whose stamp
// moved made again. It's a stopgap: each place's daemon serving the
// parts ready ends it, Screens' (F8TT8O) by 12 November and Sound's
// (1KZFHC) by 13 November.
.pragma library

// Each of `things` with its spots, kept from `before` (what the last
// making kept, by the thing's key) while `stampOf` says the same of it,
// or made by `make`. With no `stampOf`, or a stamp of null, every thing
// is made, as it was. Gives what's kept for the next making, by key, and
// how many things were made.
function eachKept(before, things, stampOf, make) {
    const kept = {};
    let made = 0;
    for (const thing of things) {
        const stamp = stampOf ? stampOf(thing) ?? null : null;
        const was = before?.[thing.key];
        if (stamp !== null && was !== undefined && was.stamp === stamp) {
            kept[thing.key] = was;
            continue;
        }
        kept[thing.key] = { stamp, spots: make(thing) };
        made += 1;
    }
    return { kept, made };
}

// Whether a kept piece (`piece`, one place's among Launcher.qml's
// spotsFrom) wants making again whatever its stamp says: its place
// couldn't be made at the last making (`unsaid`), its source having said
// nothing of it, and `canMake` says of its `id` that it can be now. Asked
// only of an unsaid piece, so a place that was made costs no reading.
function late(piece, canMake) {
    return piece?.unsaid === true && canMake(piece.id) === true;
}

// Whether an answer from the source `name` leaves the spots owed: one of
// the `pieces` kept is its own and late. Any other answer owes nothing,
// so a source that answers each second makes nothing more.
function owed(pieces, name, canMake) {
    return pieces.some((one) => one.from === name && late(one, canMake));
}

// What an answer from the source `name` does to the spots, as `making`
// stands: "after" while one is `under` way, whichever it is, the shell's
// first and one that was due among them, since it may have passed the
// source's place already, so the answer is weighed again once it ends;
// "now" where the last making `stands`, made with none due, and the answer
// leaves the spots owed; else "no", as none made yet, or one due, makes the
// place as it comes to it.
function owes(making, pieces, name, canMake) {
    if (making.under === true) {
        return "after";
    }
    return making.stands === true && owed(pieces, name, canMake) ? "now" : "no";
}

// The spots of everything kept, in the things' order.
function spotsOf(things, kept) {
    let spots = [];
    for (const thing of things) {
        spots = spots.concat(kept[thing.key]?.spots ?? []);
    }
    return spots;
}
