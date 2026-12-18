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
//   heard again or the whole list told again is no rising: nothing is
//   told of a row remembered that is drawn as its source is first read
//   in a run, whatever raising it says.
// - One said again while its row stands rings nothing, whenever its
//   session says it raised it. One raised anew while its key was told
//   and its row was off his list, as one the daemon found done or held
//   back for its session's ask, rises with that raising and rings: it
//   says a raising later than any weighed for it. Where it comes back
//   as one he can't do yet, it rings as he can.
// - One told no longer is forgotten at the second weighing of the
//   withdrawing moment (`heard.forget`) that finds it gone, its source
//   heard whole. Rising again after that it is a new row, and rings.
//   Before it, it is the row it was: a writer replaces a file whole by
//   rename and the node reads it whole, so a rewrite takes nothing
//   away, but a node that serves its folder short for one read tells
//   every to-do in it gone and back, which is no rising, whatever
//   raising it says as it is back (MJ1XJC and DM2UB0, 2026-12-18). A
//   source that tells a standing to-do gone for longer, as the to-do
//   daemon does of a session reloaded in place, or as either source
//   may where it answers before it has read what it tells, has it ring
//   again as it is told anew.
// - A notice is withdrawn at the second end of that moment to find
//   its row not one he can do now (`ending`), so a row off his list
//   for an instant, told or not, keeps it.
// - One its session took back, and one that rises before that one is
//   forgotten, of its hypha, said by whom it was and asking the same
//   of him (WaitingWord.js's asksOf), are one row renamed, which rings
//   nothing and keeps the notice it had (`standing`) until the shell
//   starts again: which key a row took the place of is remembered in
//   this run alone, so a start withdraws that notice. Asking otherwise
//   it is new. A far session's to-do the daemon tells gone only a
//   saying after the new one came is told still as that one rises, so
//   it is no rename here.
// - What is told is weighed as the shell comes round to it, so two
//   tellings heard in one turn of its loop are one weighing.
// - One back under his word rings where a bell is owed that return
//   (WaitingWord.js's tended): raised anew since his word, his done
//   asking otherwise or turned back by its session, or his put-off's
//   time moved to one that has come. A put-off whose ask changed
//   otherwise stays silent (VV0WMB, 2026-12-17), and a return whose
//   time alone moves as it stands rings nothing more.
// - One he never answered, remembered, that asks him to do otherwise
//   than as its last notice was given (its title, its steps, how it is
//   known done; never its time or deadline alone) is given one notice
//   for each such change, as he can do it, and what changed is kept for
//   its row to say until he answers it (WaitingAsked.js; DM2UB0 and VV0WMB,
//   2026-12-18: a changed thing to do with no word was the dear side).
//   What it asked is kept across a start of the shell, so a change made
//   while none ran rings as the next begins.
// - The journal is told each notice given, and each withheld once a
//   rising, with why (0AC8C136, 2026-12-18).
// Once the to-do daemon says on a row why it rose, that is read in this
// memory's place. Kept apart from Quickshell's types, so the
// `needs-you-is-true` check runs it in Qt's own engine
// (tests/waiting-rises.qml).
.pragma library
.import "Waiting.js" as Waiting
.import "WaitingAfar.js" as Afar
.import "WaitingAsked.js" as Asked
.import "WaitingWord.js" as Word

// Who says a to-do, as the journal names them: a far one's session, or
// this machine's folder.
function sayer(item) {
    return item.far === undefined ? "this machine's folder" : Afar.sayer(item);
}

// A row as it is remembered until the next weighing: its hypha, what it
// asks of him, the raising it says, whether he could do it now, who
// says it as the journal names them (`who`) and, a far one, as the
// daemon does (`of`), which tells apart two the journal names alike,
// and how the journal names it.
function rowOf(item, now) {
    const who = sayer(item);
    return { quest: item.quest, asks: Word.asksOf(item), raised: item.raisedAt ?? null, now,
        who, of: item.far?.of ?? null, name: Word.named(Waiting.identity(item), who) };
}

// How long ago a notice was given, as the journal says a length of
// time: none where it is remembered as later than now. Of one said
// again since, it is how long ago that raising was (`stamped`).
function ago(since, now) {
    return `${(Math.max(0, now - since) / 1000).toFixed(1)} s before`;
}

// When a to-do counts as said, weighed at `at`: then, or as the raising
// its row says where that is later, as a far machine whose clock runs
// ahead of this one's says it. No raising weighed is then ever later
// than what is remembered, so none is read as raised anew after.
function stamped(at, item) {
    const raised = Date.parse(item.raisedAt);
    return Number.isNaN(raised) ? at : Math.max(at, raised);
}

// Which source tells a key now, the folder ("home") before the daemon
// ("afar"), since a key both tell is the folder's; undefined for none.
function toldBy(told, key) {
    return ["home", "afar"].find(source => told[source][key] === true);
}

// What is remembered as said (`heard.noticed`, by key, when) after
// this weighing, with what is `gone`: each remembered one told no
// longer, by key, with its row as it was last drawn (`was`), none
// where it never was, when its notice was given, and whether a
// weighing that forgets has found it gone (`marked`). One whose source
// isn't heard whole now is kept, since it is unread rather than gone; a
// key never seen told in this run may be either source's, and waits
// for both. One gone is forgotten at the second weighing that forgets
// (`heard.forget`) to find it so, a whole moment after it went at the
// least, however often what is told moves meanwhile.
function kept(was, heard) {
    const { noticed, told, whole } = heard;
    const next = {};
    const gone = {};
    for (const key of Object.keys(noticed)) {
        const source = toldBy(told, key);
        const last = source ?? was?.from[key];
        const unread = last === undefined ? !(whole.home && whole.afar) : !whole[last];
        const before = was?.gone[key];
        if (source !== undefined || unread) {
            next[key] = noticed[key];
        } else if (!(heard.forget && before?.marked === true)) {
            next[key] = noticed[key];
            gone[key] = { row: was?.rows[key] ?? before?.row, at: noticed[key],
                marked: heard.forget || before?.marked === true };
        }
    }
    return { noticed: next, gone };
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

// The keys whose place a row he can do now took, each with that row's
// key, for the next weighing: those the weighing before held (`was`)
// and those `renamed` in this one, for as long as that row is one he
// can do now, or was as it went and is not forgotten yet (`gone`). One
// renamed again is followed to the key it has now.
function tookPlace(was, renamed, rows, gone) {
    const places = {};
    const before = was?.took ?? {};
    for (const old of Object.keys(before).concat(Object.keys(renamed))) {
        const first = renamed[old] ?? before[old];
        const to = renamed[first] ?? first;
        if ((rows[to] ?? gone[to]?.row)?.now === true) {
            places[old] = to;
        }
    }
    return places;
}

// The keys whose notice stands as `rows` are drawn: each row he can do
// now, and each key such a row took the place of (`places`), whose
// notice is that row's one.
function standing(rows, places) {
    const stands = {};
    for (const key of Object.keys(rows).filter(one => rows[one].now)) {
        stands[key] = true;
    }
    for (const old of Object.keys(places).filter(one => rows[places[one]]?.now === true)) {
        stands[old] = true;
    }
    return stands;
}

// What the withdrawing moment's end withdraws by: the keys whose
// notice `stands`, with those that stood at the end before (`was`) and
// stand no longer, which keep theirs until the next end, so a row off
// his list for an instant, told or not, loses none. `again` is whether
// the moment begins again, for those and for what is `gone` and yet to
// be forgotten.
function ending(was, stands, gone) {
    const lingers = Object.keys(was?.ended ?? {}).filter(key => stands[key] !== true);
    const all = Object.assign({}, stands);
    for (const key of lingers) {
        all[key] = true;
    }
    return { stands: all, again: lingers.length > 0 || Object.keys(gone).length > 0 };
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
// null at the first of a run. `heard` is `lists`, what he can do `now`
// and `later`; `noticed`, each key remembered as said, and when;
// `noticedAs`, what each of those asked him to do as its last notice
// was given, by key, { doing, changed, at }, the last two where it has
// changed since, unanswered: which things, and when the last did;
// `told`, the keys the folder (`home`) and the daemon (`afar`) tell
// now, and `whole`, whether each was heard whole; `forget`, whether
// this is a weighing of the withdrawing moment, at which what is told
// no longer is forgotten; `owed`, the letter of each return a bell is
// owed, by key; `first`, whether the daemon's are heard for the first
// time ever, when those standing ring nothing; `farRead`, whether his
// words on the far ones are read and their first hearing can be
// written down, before which none of them is weighed; `wants`,
// whether the sessions' wants are heard, before which every end hold
// is held back; and `hushed`, the raising of each end hold seen held
// back for an ask of its session's he has had, by key. It gives back
// `give`, the items to say as a notice; `rung`, the keys whose owed
// bell that pays; `noticed`, what is remembered after, the same object
// where nothing moved, and `noticedAs` alike, of those remembered
// alone; `hushedFirst`, how many far ones stood at the
// first hearing; `lines` for the journal; and `stood`, for the next
// weighing, whose `ends` the withdrawing moment's end withdraws by
// (`ending`), null at any other weighing.
function weighed(was, heard) {
    const stays = kept(was, heard);
    const rows = {};
    const said = { give: [], rung: [], lines: [], hushedFirst: 0, noticed: stays.noticed,
        gone: stays.gone, renamed: {}, noticedAs: heard.noticedAs, asMoved: false,
        moved: Object.keys(stays.noticed).length !== Object.keys(heard.noticed).length };
    for (const item of heard.lists.now) {
        draw(said, rows, item, { was, heard, now: true });
    }
    for (const item of heard.lists.later) {
        draw(said, rows, item, { was, heard, now: false });
    }
    const places = tookPlace(was, said.renamed, rows, said.gone);
    const stands = standing(rows, places);
    return { give: said.give, rung: said.rung, lines: said.lines, hushedFirst: said.hushedFirst,
        noticed: said.moved ? said.noticed : heard.noticed, noticedAs: Asked.kept(said),
        stood: { rows, begun: begunBy(was, heard), gone: said.gone,
            from: sources(was, said.noticed, heard.told), took: places,
            ended: heard.forget ? stands : was?.ended ?? null,
            ends: heard.forget ? ending(was, stands, said.gone) : null } };
}

// One item drawn, he can do it `now` or not, added to `rows` and to
// what is `said`. The first drawn of a key is its row, so one he can't
// do yet that another file says under the key of one he can takes
// nothing from it. A far one isn't weighed before his words on them
// are read. How it stood at the weighing before goes with it: `before`,
// its row then, undefined where it was drawn in none and null where its
// source had not been weighed whole in this run, and `went`, what was
// kept of it where it was told no longer then and is back before it
// was forgotten.
function draw(said, rows, item, drawn) {
    const { was, heard } = drawn;
    const key = Waiting.identity(item);
    if (rows[key] !== undefined) {
        return;
    }
    rows[key] = rowOf(item, drawn.now);
    if (item.far !== undefined && !heard.farRead) {
        return;
    }
    const begun = was?.begun[item.far === undefined ? "home" : "afar"] === true;
    const one = { key, row: rows[key], heard, before: begun ? was.rows[key] : null,
        went: was?.gone[key] };
    if (drawn.now) {
        weighOne(said, item, one);
    } else {
        waits(said, item, one);
    }
}

// Whether the raising a remembered row says is one a notice is owed:
// later than any weighed for it (`at`), as its row comes onto his list
// from off it, its key told all the while, or owed already as its row
// waited under later. One held back for an ask of its session's that
// he has had is owed none, nor is one told no longer for a moment and
// back whose row stood; one that had no row then was off his list all
// the same.
function owes(item, one, at) {
    const anew = one.before === undefined && one.went?.row === undefined
        && Date.parse(item.raisedAt) > at;
    return !hushedOf(item, one) && (anew || (one.before ?? one.went?.row)?.owed === true);
}

// Whether the raising a row says was seen held back for an ask of its
// session's that he has had, whose notice was its one.
function hushedOf(item, one) {
    return typeof item.raisedAt === "string" && one.heard.hushed[one.key] === item.raisedAt;
}

// Whether each source's rows have been weighed whole in this run, for
// the next weighing: a row remembered that is first drawn as they are
// stood before the run. The far ones are whole only once his words on
// them are read and the sessions' wants are heard, since every end hold
// is held back until then and is drawn after with nothing new of it.
function begunBy(was, heard) {
    return { home: was?.begun.home === true || heard.whole.home,
        afar: was?.begun.afar === true || (heard.whole.afar && heard.farRead && heard.wants) };
}

// One row he can't do yet, added to what is `said` (`one` as `draw`
// gives it). Where it is remembered under no key of its own and takes
// the place of a row gone, it is that row renamed and takes its
// notice's time with it, so it rings nothing as he can do it. One
// remembered that came from off his list raised anew is owed its
// notice as he can do it (`owes`), and its row says so until then; of
// any other the raising it says is remembered as weighed.
function waits(said, item, one) {
    const at = said.noticed[one.key];
    if (at === undefined) {
        const old = took(said, one.key, one.row);
        if (old !== null) {
            said.noticed[one.key] = stamped(old.at, item);
        }
        return;
    }
    one.row.owed = owes(item, one, at);
    if (!one.row.owed && stamped(at, item) !== at) {
        said.noticed[one.key] = stamped(at, item);
        said.moved = true;
    }
}

// One row he can do now, added to what is `said` (`one` as `draw`
// gives it). One remembered that rings nothing has the raising it says
// remembered as weighed (`stamped`). One with no word of his on it
// that asks him to do otherwise than as its last notice was given is
// given a notice for that change, and the journal is told which things
// changed.
function weighOne(said, item, one) {
    const { key, heard } = one;
    const name = one.row.name;
    if ((item.back ?? null) !== null) {
        Asked.asksNow(said, key, item);
        if (heard.owed[key] !== undefined) {
            said.noticed[key] = stamped(heard.at, item);
            said.moved = true;
            said.give.push(item);
            said.rung.push(key);
            said.lines.push(`a notice was given for ${name}, back under the person's`
                + ` ${Word.wordSaid(item.back.how)} (${heard.owed[key]})`);
        }
        return;
    }
    const at = said.noticed[key];
    if (at === undefined) {
        said.noticed[key] = stamped(heard.at, item);
        said.moved = true;
        rises(said, item, one);
        return;
    }
    if (owes(item, one, at)) {
        Asked.asksNow(said, key, item);
        said.noticed[key] = stamped(heard.at, item);
        said.moved = true;
        said.give.push(item);
        said.lines.push(`a notice was given for ${name}, raised anew while its row was off the`
            + " person's list");
        return;
    }
    const changed = Asked.changed(said, key, item, heard.at);
    if (changed.length > 0) {
        said.noticed[key] = stamped(heard.at, item);
        said.moved = true;
        said.give.push(item);
        said.lines.push(`a notice was given for ${name} that stands unanswered, since what it`
            + ` asks the person to do changed: ${Word.askedSaid(changed)}`);
        return;
    }
    const why = one.before === null ? null
        : withheld(item, one.before, hushedOf(item, one), ago(at, heard.at));
    if (why !== null) {
        said.lines.push(`no notice was given for ${name}${why}`);
    }
    if (stamped(at, item) !== at) {
        said.noticed[key] = stamped(at, item);
        said.moved = true;
    }
}

// What is gone whose place the `row` of `key` takes: a row of its
// hypha, said by whom it is and asking the same. That row is renamed,
// forgotten under its old key as the journal is told, so it lends its
// place once, and what is kept of what it asked goes with it. Null
// where none is.
function took(said, key, row) {
    const left = Object.keys(said.gone).find(gone => {
        const one = said.gone[gone].row;
        return one?.quest === row.quest && one.of === row.of && one.asks === row.asks;
    });
    if (left === undefined) {
        return null;
    }
    const old = said.gone[left];
    Asked.renamed(said, left, key);
    delete said.gone[left];
    delete said.noticed[left];
    said.renamed[left] = key;
    said.moved = true;
    said.lines.push(`no notice was given for ${row.name}, one row renamed: it took the`
        + ` place of ${old.row.name} and asks the same`);
    return old;
}

// A row newly risen, added to what is `said`: a far one standing as the
// daemon's are heard for the first time ever is counted and rings
// nothing; one that takes the place of a row gone, not yet forgotten,
// is that row renamed (`took`), remembered as said when that one was,
// or as the raising it says where that is later (`stamped`); any other
// is new, and is given its notice.
function rises(said, item, one) {
    Asked.asksNow(said, one.key, item);
    if (item.far !== undefined && one.heard.first) {
        said.hushedFirst += 1;
        return;
    }
    const old = took(said, one.key, one.row);
    if (old !== null) {
        said.noticed[one.key] = stamped(old.at, item);
        return;
    }
    said.give.push(item);
    said.lines.push(`a notice was given for ${one.row.name}, new on the person's list`);
}
