// When a to-do's notice is given, for WaitingOnYou.qml: as its row rises
// on Joel's list, once, and at no other time, by one rule for a to-do
// the folder holds and one a session on another machine says (DM2UB0,
// 2026-12-18). Before it a folder's to-do rang once a week's memory of
// its key, so one that left and rose again inside the week was silent,
// and a far one rang anew at each later raising its session said, though
// its row had stood all along: two rules, one keyed on a week and one on
// a raising's time.
// - A row rises as its key enters the list he is told and he can do it
//   now. Its notice is given then, and remembered by its key for as long
//   as that key is told, so a start of the shell, an update, a daemon
//   heard again or the whole list told again is no rising.
// - One said again while its row stands rings nothing, whenever its
//   session says it raised it.
// - One told no longer is forgotten as that is heard, whole. Rising
//   again in a later telling it is a new row, and rings: nothing is
//   guessed across tellings.
// - One its session took back, and one of the same hypha that rises in
//   that very telling asking the same of him (WaitingWord.js's asksOf),
//   are one row renamed, which rings nothing. Asking otherwise it is
//   new.
// - One back under his word rings where a bell is owed that return
//   (WaitingWord.js's tended): raised anew since his word, his done
//   asking otherwise or turned back by its session, or his put-off's
//   time moved to one that has come. A put-off whose ask changed
//   otherwise stays silent (VV0WMB, 2026-12-17).
// - The journal is told each notice given, and each withheld once a
//   rising, with why (0AC8C136, 2026-12-18).
// Once the to-do daemon says on a row why it rose, that is read in this
// memory's place. Kept apart from Quickshell's types, so the
// `needs-you-is-true` check runs it in Qt's own engine
// (tests/waiting-rises.qml).
.pragma library
.import "Waiting.js" as Waiting
.import "WaitingAfar.js" as Afar
.import "WaitingWord.js" as Word

// A to-do as the journal names it: by its key and who says it, a far
// one's session or this machine's folder.
function named(item) {
    return Word.named(Waiting.identity(item),
        item.far === undefined ? "this machine's folder" : Afar.sayer(item));
}

// A row as it is remembered until the next weighing: its hypha, what it
// asks of him, the raising it says, whether he could do it now, and how
// the journal names it.
function rowOf(item, now) {
    return { quest: item.quest, asks: Word.asksOf(item), raised: item.raisedAt ?? null, now,
        name: named(item) };
}

// How long ago a notice was given, as the journal says a length of time.
function ago(since, now) {
    return `${((now - since) / 1000).toFixed(1)} s before`;
}

// Which source tells a key now, the folder ("home") before the daemon
// ("afar"), since a key both tell is the folder's; undefined for none.
function toldBy(told, key) {
    return ["home", "afar"].find(source => told[source][key] === true);
}

// What is remembered as said (`noticed`, by key, when) of the keys still
// told, with the rows that `left`: each remembered one told no longer,
// as it was drawn at the last weighing (`was`). One whose source isn't
// heard whole now is kept, since it is unread rather than gone; a key
// never seen told in this run may be either source's, and waits for
// both.
function kept(was, noticed, told, whole) {
    const next = {};
    const left = [];
    for (const key of Object.keys(noticed)) {
        const source = toldBy(told, key);
        const last = source ?? was?.from[key];
        const unread = last === undefined ? !(whole.home && whole.afar) : !whole[last];
        if (source !== undefined || unread) {
            next[key] = noticed[key];
        } else if (was?.rows[key] !== undefined) {
            left.push({ key, row: was.rows[key] });
        }
    }
    return { noticed: next, left };
}

// Which source each key remembered was last told by, for the next
// weighing: the one that tells it now, else the one that did (`was`).
function sources(was, noticed, told) {
    const from = {};
    for (const key of Object.keys(noticed)) {
        const source = toldBy(told, key) ?? was?.from[key];
        if (source !== undefined) {
            from[key] = source;
        }
    }
    return from;
}

// Why no notice is given for a row he can do now that is remembered as
// said, as the journal's line ends, or null where nothing rose: it
// stood under now at the last weighing (`before`) saying the raising it
// says. `since` is how long ago its notice was given, and `hushed`
// whether this raising of it was held back for an ask of its session's
// that he has had, so it was drawn in no row before.
function withheld(item, before, hushed, since) {
    if (before !== undefined && before.raised !== (item.raisedAt ?? null)) {
        return `, said again while its row stands, its notice given ${since}`;
    }
    if (before?.now === true) {
        return null;
    }
    return before === undefined && hushed
        ? ": it is that session's ask, and the ask's notice, which the person has had, was its one"
        : `, its row had its notice ${since}`;
}

// What is given and what is withheld as what waits is weighed at
// `heard.at`. `was` is what the weighing before gave back as `stood`,
// null at the first of a run, when nothing is told of a row remembered:
// it stood before the shell began. `heard` is `lists`, what he can do
// `now` and `later`; `noticed`, each key remembered as said, and when;
// `told`, the keys the folder (`home`) and the daemon (`afar`) tell now,
// and `whole`, whether each was heard whole; `owed`, the letter of each
// return a bell is owed, by key; `first`, whether the daemon's are heard
// for the first time ever, when those standing ring nothing;
// `farRead`, whether his words on the far ones are read, before which
// none of them is weighed; and `hushed`, the raising of each end hold
// seen held back for an ask of its session's he has had, by key. It
// gives back `give`, the items to say as a notice; `rung`, the keys
// whose owed bell that pays; `noticed`, what is remembered after, the
// same object where nothing moved; `hushedFirst`, how many far ones
// stood at the first hearing; `lines` for the journal; and `stood`, for
// the next weighing.
function weighed(was, heard) {
    const stays = kept(was, heard.noticed, heard.told, heard.whole);
    const rows = {};
    for (const item of heard.lists.later) {
        rows[Waiting.identity(item)] = rowOf(item, false);
    }
    const said = { give: [], rung: [], lines: [], hushedFirst: 0, noticed: stays.noticed,
        moved: Object.keys(stays.noticed).length !== Object.keys(heard.noticed).length };
    for (const item of heard.lists.now) {
        const key = Waiting.identity(item);
        rows[key] = rowOf(item, true);
        if (item.far === undefined || heard.farRead) {
            weighOne(said, item, { key, row: rows[key], left: stays.left, heard,
                before: was === null ? null : was.rows[key] });
        }
    }
    return { give: said.give, rung: said.rung, lines: said.lines, hushedFirst: said.hushedFirst,
        noticed: said.moved ? said.noticed : heard.noticed,
        stood: { rows, from: sources(was, said.noticed, heard.told) } };
}

// One row he can do now, added to what is `said`. `one` is its `key`,
// its `row` as it is remembered, how it stood at the weighing before
// (`before`, undefined where it was drawn in no row and null at the
// first weighing of a run), the rows that `left` in this telling, and
// what was `heard`.
function weighOne(said, item, one) {
    const { key, heard } = one;
    const name = one.row.name;
    if ((item.back ?? null) !== null) {
        if (heard.owed[key] !== undefined) {
            said.noticed[key] = heard.at;
            said.moved = true;
            said.give.push(item);
            said.rung.push(key);
            said.lines.push(`a notice was given for ${name}, back under the person's`
                + ` ${Word.wordSaid(item.back.how)} (${heard.owed[key]})`);
        }
        return;
    }
    if (said.noticed[key] === undefined) {
        said.noticed[key] = heard.at;
        said.moved = true;
        rises(said, item, one);
        return;
    }
    if (one.before === null) {
        return;
    }
    const hushed = typeof item.raisedAt === "string" && heard.hushed[key] === item.raisedAt;
    const why = withheld(item, one.before, hushed, ago(said.noticed[key], heard.at));
    if (why !== null) {
        said.lines.push(`no notice was given for ${name}${why}`);
    }
}

// A row newly risen, added to what is `said`: a far one standing as the
// daemon's are heard for the first time ever is counted and rings
// nothing; one that takes the place of a row that left in this telling
// (`one.left`), of its hypha and asking the same, is that row renamed;
// any other is new, and is given its notice.
function rises(said, item, one) {
    if (item.far !== undefined && one.heard.first) {
        said.hushedFirst += 1;
        return;
    }
    const twin = one.left.findIndex(gone => gone.row.quest === one.row.quest
        && gone.row.asks === one.row.asks);
    if (twin >= 0) {
        const [old] = one.left.splice(twin, 1);
        said.lines.push(`no notice was given for ${one.row.name}, one row renamed: it took the`
            + ` place of ${old.row.name} and asks the same`);
        return;
    }
    said.give.push(item);
    said.lines.push(`a notice was given for ${one.row.name}, new on the person's list`);
}
