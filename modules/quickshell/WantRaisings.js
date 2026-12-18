// Which raising of its want a thing a session asks Joel is, against the
// raisings the bell has heard (Sessions.qml keeps them, the first heard
// of each want and the newest). It hears every thing a session's record
// asks, whether it rings here or not, and what is heard and what rings
// come in no set order, so no answer here leans on which of those two
// came first. One does lean on what was heard first of a want: an ask
// that offers no answers says no count, so heard before any count of
// its want it is taken for that want's floor (wantHeard), which it is
// not where it was raised over a counted ask that stood before the
// shell began. That one then rings as it comes up, once and for
// nothing; only its session saying an answerless raising's count
// would tell the two apart.
// The harness keeps every ask of a kind under one want and
// counts each raising on across its session's every want, from the
// clock at each start (`answers.raised`, its internal/session/wants.ts),
// so a later raising always counts higher. An ask said anew in place
// keeps its count. One kept through a start of its session's harness
// is said again under the stamp it had and a count from that start's
// clock, the same ask counted a second time: wantAgain holds that
// one, by its want and that count alone. An ask has one bell, sounded
// or held, and no later start of its session gives it another. One
// raised over another of its want is another ask, with a bell of its
// own, and is kept as having taken that one's place (wantTakes), so
// his row and the journal say it changed (WantMoves.js); a start's
// saying of an ask takes no place. The places cases hold each answer
// here.
.pragma library

// How many names or wants of asks no record asks now are kept, the
// newest of them: a presence replaced by rename leaves its folder for
// a moment, so what is kept of an ask outlasts its record, and not for
// the shell's life (wantsKept). Names, not asks: an ask that
// counts a raising is told by two, so about half as many asks.
const KEPT = 256;

// How far past another count one numbered at a later start is, at the
// least: a start numbers from its clock in milliseconds, and a session
// raises far fewer asks than milliseconds go by (the harness's wants.ts
// leans on the same), so two counts of one start are a few apart and
// two starts' the time between them.
const START_APART = 1000;

// How many sums of one want's asks are kept with the count each went
// by the bell at, the newest of them: a want that stands for days, as
// a look's does, sees ask after ask raised over it. No bell is judged
// by a sum: they are kept for what the journal is told of an ask that
// came back otherwise than it went by (WantMoves.js).
const SUMS_KEPT = 8;

// How many names of one ask he put off its line is said for, beside
// the name he put it off under: as many as the daemon is asked of for
// it (WantsLeft.js's dueFor).
const HUSHED_AT_MOST = 8;

// An address as the daemon serves one: letters and digits, twelve at
// most (modules/agents's address.rs).
const ADDRESS = /^[A-Za-z0-9]{1,12}$/u;

// A session's address in capitals, "" where it has no address's shape.
// The daemon serves none out of shape, and that is not leaned on here:
// a letter that capitals turn into another's (the long s reads as S)
// would put one session's asks under another's name.
function addressed(address) {
    const given = String(address ?? "");
    return ADDRESS.test(given) ? given.toUpperCase() : "";
}

// The want a thing a session asks is one ask of, as the harness names
// one (`answers.want`, its kind and when it began, served with what the
// ask offers), under its session's address in capitals: "" where it
// offers nothing and so names none, or its session's address is none.
function wantOf(address, thing) {
    const want = String(thing?.answers?.want ?? "");
    const whose = addressed(address);
    return want === "" || whose === "" ? "" : `${whose} ${want}`;
}

// The want an ask that offers no answers is the topmost of, named as
// the daemon names one for an ask that does (its wants.rs's `want_id`:
// the kind and the start to the millisecond), under its session's
// address in capitals: "" where it says no kind or no time one can
// read, or its session's address is none.
function wantUncounted(address, thing) {
    const kind = String(thing?.wants ?? "");
    const since = Date.parse(String(thing?.since ?? ""));
    const whose = addressed(address);
    return kind === "" || whose === "" || !Number.isFinite(since) ? ""
        : `${whose} ${kind}@${new Date(since).toISOString()}`;
}

// A panel taken back unanswered leaves a bare approval under the
// panel's start. It has no raising to compare, but the counted panel
// went by the bell already. Its want is the same key wantUncounted
// makes, kept while either stands and bounded by wantsKept after.
// Never take an ask offering answers for that remainder: another
// approval can stand over the first under the same start.
function bareAfter(heard, address, thing) {
    if ((thing?.answers ?? null) !== null) {
        return null;
    }
    const row = wantUncounted(address, thing);
    const at = heard?.[row]?.belledAt;
    return Number.isFinite(at) ? { row, at } : null;
}

// Whether a thing asked came up from beneath an ask that went by the
// bell before it; `heard` is the raisings kept of each want (wantHeard
// and wantBelled). The harness says the topmost ask of a want, so an
// ask answered gives the want back to the one beneath it, which the
// daemon serves under that ask's own name (modules/agents's wants.rs).
// He has just answered there, and a pile of asks he works through
// would ring once for each as it came up, where it rang once while
// they shared a name. One that says no count, as an older harness's,
// is none from beneath. Asked of what went by the bell and never of
// what was only heard: an ask raised over this one that never rang
// here, being put off or out of reach, and then went, left this one
// read as answered there, silent on a session nothing had sounded
// for (a council, 2026-12-12).
function wantBeneath(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.belled > raised;
}

// Whether a thing asked went by the bell itself before: the highest
// raising of its want that did is its own (wantBelled). Asked beside
// the names told, which are let go while another ask of its want
// stands over it: the daemon serves the topmost alone, so the one
// beneath read as gone, and come up again past the names kept, under
// an ask that never went by the bell, it rang a second time (a
// council, 2026-12-12). The want's raisings are kept while any ask of
// it stands. Two counts are the same ask only while each is a whole
// number a double holds apart from its neighbours, which the daemon
// sees to: it serves no count past that (its wants.rs's RAISED_MOST),
// and past it a later ask would read as this one, silent with no line.
function wantWent(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.belled === raised;
}

// Whether a thing asked is one that went by the bell before, said
// again at a later start of its session: an ask of its want went by
// (wantBelled), rung or held, and this one's count is past the highest
// that did by what only another start puts between two. The harness
// keeps what a session asks through a start and says it again under
// the stamp it had, numbered from that start's clock, so it came back
// under a new name and a higher count, read as raised over what was
// heard, and an approval two hours old reached the sound a second
// time as its cloud machine took a new harness (K205V7's read at
// home, 2026-12-16). It was told then by its sum too, the daemon's of
// all the ask says but its count (its wants/summed.rs), and asks
// whose bell was held for his absence were judged again at each start
// after, two of them ringing hours after they began (his desktop,
// 2026-12-16; why the sum missed was never shown). A bell held is
// spent as one rung is, and sounds neither at his return nor at a
// later start (VV0WMB's ruling, 2026-12-17), so the want and the
// count are all that is asked.
//
// An ask raised again by the same start while its want stood counts a
// few past what went by and rings as ever. What that leaves wrong: a
// new ask a later start raises over a kept one before the shell is
// served the kept one again reads as that one said again, and makes
// no sound; it stands in his list all the same.
function wantAgain(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const went = heard?.[wantOf(address, thing)]?.belled;
    return Number.isFinite(raised) && Number.isFinite(went) && raised - went >= START_APART;
}

// Whether a thing asked takes the place of another ask of its want
// that went by the bell: it counts a raising, the highest of its want
// that went by counts lower, and by less than another start puts
// between two, so it is no ask a later start says again (wantAgain).
// The harness says the topmost ask of a want alone, so his row for
// the want keeps its place and its beginning and takes the new ask's
// words: a session asked his word to run a change's checks again and,
// nineteen seconds on, his word to merge it, and the row read as one
// thing standing while the journal said one line twice (his laptop,
// 2026-12-18). A changed ask under one want says it changed and keeps
// its own bell, and the same ask said again keeps none (DM2UB0's
// ruling, that day). Told by the count alone, never by words or time
// (VV0WMB, that day): one worded anew at its count is the same ask.
// None where nothing of its want went by, or only an ask that counts
// nothing: a shell's start hears the topmost alone and cannot say
// what that one stands over.
//
// What that leaves wrong: an ask that serves no answers says no
// count, so one that takes another's place is not told from the same
// ask said again, and is kept as none.
function wantTakes(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const went = heard?.[wantOf(address, thing)]?.belled;
    return Number.isFinite(raised) && Number.isFinite(went) && raised > went
        && raised - went < START_APART;
}

// The counts kept by sum of what went by the bell of one want, once an
// ask of `sum` has at `raised`: the newest SUMS_KEPT, this one last.
function sumsRang(rang, sum, raised) {
    const next = {};
    for (const each of Object.keys(rang ?? {}).filter(one => one !== sum).slice(1 - SUMS_KEPT)) {
        next[each] = rang[each];
    }
    next[sum] = raised;
    return next;
}

// Whether a thing asked was raised over one heard here: the first
// raising heard of its want counts lower (wantHeard), so this one came
// after the shell first heard that want, whenever the want itself
// began. Every ask of a want bears the want's stamp, so one raised over
// a want older than the shell read as having stood before it, rang for
// nothing and left no line (a council, 2026-12-12). Asked of the first
// heard and never the newest, which is this ask's own once it is heard.
function wantOver(heard, address, thing) {
    const raised = thing?.answers?.raised;
    return Number.isFinite(raised) && heard?.[wantOf(address, thing)]?.first < raised;
}

// The first raising heard of each want and the newest, once this thing
// is heard too. An ask that offers no answers counts nothing, yet it
// is the topmost of its want: heard before any count of that want, it
// is kept as a floor beneath every count (-1), so a question with
// choices raised over a kept question from before the shell is raised
// over one heard and rings. Unheard, that ask was the first heard of
// its want, read as having stood before the shell, and rang for
// nothing with no line (a council, 2026-12-12).
function wantHeard(heard, address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    const was = heard?.[want];
    if (want === "") {
        const floor = wantUncounted(address, thing);
        return floor === "" || heard?.[floor] !== undefined ? heard ?? {}
            : Object.assign({}, heard, { [floor]: { first: -1, newest: -1 } });
    }
    if (!Number.isFinite(raised) || was?.newest >= raised) {
        return heard ?? {};
    }
    return Object.assign({}, heard,
        { [want]: Object.assign({}, was, { first: was?.first ?? raised, newest: raised }) });
}

// The raisings kept of each want once this thing has gone by the bell,
// rung or not: the highest raising of its want that did (`belled`),
// which from beneath is asked of (wantBeneath), kept beside what was
// heard of it, which a later start's count is weighed against too
// (wantAgain), and the count each sum of its asks went by at (`rang`,
// which only the journal is told from), where the daemon serves a sum.
// Keep when that raising first went by too (bareAfter). A repeated
// reading, even under a later start's count, never moves that time.
// And keep when it took the place of a lower one that went by
// (`tookAt`, wantTakes): one time, which a third over the second moves
// and nothing else does, so a row says one change and never two.
// A later start's count is the same ask, so the bell kept of the
// highest raising goes with it to that count (`soundedOf`, WantMoves.js's
// sounded).
function wantBelled(heard, address, thing, now = Date.now()) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    const was = wantHeard(heard, address, thing);
    if (want === "" || !Number.isFinite(raised)) {
        return was;
    }
    const sum = String(thing?.sum ?? "");
    const kept = was[want]?.rang;
    const rang = sum === "" || kept?.[sum] >= raised ? kept : sumsRang(kept, sum, raised);
    if (was[want]?.belled >= raised && rang === kept) {
        return was;
    }
    const belled = Math.max(raised, was[want]?.belled ?? raised);
    const again = wantAgain(was, address, thing);
    const belledAt = was[want]?.belled >= raised || again ? was[want].belledAt : now;
    return Object.assign({}, was,
        { [want]: Object.assign({}, was[want], { belled, belledAt },
            wantTakes(was, address, thing) ? { tookAt: now } : {},
            again && was[want].soundedOf === was[want].belled ? { soundedOf: raised } : {},
            rang === undefined ? {} : { rang }) });
}

// What a raising is told by beside the daemon's name for its ask: its
// session, its want and its count, "" where it says no count or names
// no want. The daemon's name for an ask has changed with the daemon,
// and a shell kept up beside one started again, as at every switch,
// rang once more for each ask standing under a name it had not told (a
// council, 2026-12-12). A raising is one ask whatever it is named, and
// whatever it says: one worded anew at the raising it had rings for
// nothing, by design. The harness says an ask anew in place under the
// count it had, and one it counts again at a start is wantAgain's, and
// the daemon holds an answer to the want and the count, never to the
// words (its wants.rs's answer_of), so the bell is no looser than
// the answer.
function wantTold(address, thing) {
    const raised = thing?.answers?.raised;
    const want = wantOf(address, thing);
    return want === "" || !Number.isFinite(raised) ? "" : `${want} raised:${raised}`;
}

// What the ask the bell last rang for is kept by: its raising, and the
// daemon's name for it where it says no count. Kept by the name alone,
// the notice of an ask that rang was taken back as the daemon named it
// anew, the ask standing and he not yet at its window, and never said
// again (a council, 2026-12-12).
function wantKeptBy(address, thing) {
    const raising = wantTold(address, thing);
    return raising === "" ? String(thing?.known ?? "") : raising;
}

// What the ask the bell last rang for is kept by (`rung`, wantKeptBy)
// once `thing` goes by the bell: its new raising where it is an ask
// said again at a later start (wantAgain) and `rung` named the
// highest raising of its want that went by, and `rung` as it was
// otherwise. So the notice of an ask that rang stands on through its
// session's start, as it does through a new name of the daemon's.
// Asked of the raisings kept before this one is (wantBelled), which
// holds the count it had.
function wantCarried(heard, address, thing, rung) {
    const want = wantOf(address, thing);
    const went = heard?.[want]?.belled;
    return wantAgain(heard, address, thing) && rung === `${want} raised:${went}`
        ? wantKeptBy(address, thing) : rung;
}

// What the ask the bell last rang for is kept by (`rung`) once he has
// been at the session `address` from the launcher, gone to it or said
// or answered something to it: nothing where it is that session's,
// and as it was otherwise. He has been brought to it, as he has once
// its window has his keys. Kept on, it named the raising he had just
// answered, so the ask its session then said again, under the count
// it had or a later start's, put its notice up a second time (read
// from the source for CIF389, 2026-12-17; no desktop had shown it).
// A name opens with its session's address, the daemon's as a
// raising's does.
function wantVisited(rung, address) {
    const kept = String(rung ?? "");
    const whose = addressed(address);
    return whose !== "" && addressed(kept.slice(0, kept.indexOf(" "))) === whose ? "" : kept;
}

// Whether the notice of the ask the bell last rang for comes up again
// with a thing kept by `kept`: that ask is the one `rung` names, and
// it either stood no longer as the shell last weighed what rings
// (`stood` false: its record left and is back) or is named so only
// now, a later start having said it under a new count (`was`, what
// the bell last rang for before that start was weighed). A notice
// that stands on is none coming up, so what asks this reads the
// window with his keys only then (Sessions.qml's onStoppedChanged).
function wantBack(was, rung, stood, kept) {
    const named = String(rung ?? "");
    return named !== "" && String(kept ?? "") === named && (!stood || String(was ?? "") !== named);
}

// Every name a thing a session asks is kept under here: the daemon's
// name for it, its raising and its want, counted or not.
function wantNames(address, thing) {
    const want = wantOf(address, thing);
    return [String(thing?.known ?? ""), wantTold(address, thing),
        want === "" ? wantUncounted(address, thing) : want].filter(name => name !== "");
}

// What is kept by name of the asks heard (`kept`: what was told, what
// a put-off line was said for, the raisings of each want), less the
// oldest of what no record asks now (`standing`, the names of what
// one does), past the `most` newest of those. Each was kept for the
// shell's life, a key more for every turn's end of every session and
// the whole copied for each (two councils, 2026-12-12). What stands is
// kept whatever its age, since an ask let go while it stood would
// ring again, and is put last: so the oldest is what stood longest
// ago, and an ask whose record left for a moment is the newest of
// what is gone, the last to be let go. That carries a daemon started
// again whose first answers hold some sessions' wants and not yet
// others', as far as the bound goes: what stood is the newest of the
// gone, so it is kept where no more than `most` names are gone at
// once, about half as many asks that count a raising. Past that the
// oldest are let go as at any time, and an ask among them rings
// again as its record comes back, its want's raisings let go with
// its names. With nothing asked at all nothing is let go, which
// carries a whole answer with no want in it however many names stood
// (a reading of this, 2026-12-12). While the daemon doesn't answer the
// shell keeps what it held, and nothing is weighed. What is kept
// grows only by what stands, so the bound holds through it.
function wantsKept(kept, standing, most = KEPT) {
    if (standing.length === 0) {
        return kept ?? {};
    }
    // A set, which holds a name alike a member every object has
    // (`toString`) as any other.
    const stands = new Set(standing);
    const names = Object.keys(kept ?? {});
    const gone = names.filter(name => !stands.has(name));
    const next = {};
    for (const name of gone.slice(Math.max(0, gone.length - most))
        .concat(names.filter(each => stands.has(each)))) {
        next[name] = kept[name];
    }
    return next;
}

// What the count of the put-off lines said for the names of one ask
// he put off, known as `held`, is kept under, beside the names: a
// name no ask has, since it begins with a line break and each of an
// ask's names begins with its session's address, the daemon's own as
// those made here (its wants.rs's `known`). A name may hold a line
// break further in. And a count is a number where a name kept is
// `true`, so neither is read as the other (wantHushed).
function wantCount(held) {
    return `\n${held}`;
}

// What is kept of the put-off lines said (wantHushed), as wantsKept
// keeps it, with the count of each ask still put off standing too;
// `held` is those asks' names. No record names a count, so it read as
// gone from its making and was let go under the very names it
// counted, and the line began again for eight more (a council,
// 2026-12-12). It stands as long as the ask it counts for is put off.
function wantLinesKept(kept, standing, held, most = KEPT) {
    return wantsKept(kept,
        standing.length === 0 ? [] : standing.concat(held.map(wantCount)), most);
}

// Whether the line for an ask he put off is said for `thing` (`says`),
// a thing of its session's record with its address, whether that
// line is the last said for the ask he put off (`last`), and what is
// kept of the lines said once it is (`kept`). `said` is what was kept
// before, `held` the name of the ask he put off that this one is held
// to be (WantsLeft.js's leftAs), and `rang` whether the bell told it
// or it is one no line is said for, having stood before the shell
// began: asked after, that one spent a name of the few and left no
// line (a council, 2026-12-12).
// Said once by its name and its raising, and never for one that rang
// and was put off after. One that stands under another name than the
// ask he put off says it for a few names of that ask: a session
// naming its ask anew at each making left a line for every one, with
// nothing to end it (a council, 2026-12-12). So did one raising it
// anew with a higher count at each, which the daemon sums as the ask
// it was: the few were for asks that count no raising, each counted
// one being a new ask, and a presence is its session's to write (a
// council, 2026-12-12). The last of the few says it is the last, so
// the journal tells lines that stopped from asks that did.
function wantHushed(said, thing, held, rang) {
    const known = String(thing?.known ?? "");
    const raising = wantTold(thing?.address, thing);
    const names = raising === "" ? [known] : [known, raising];
    const was = rang || names.some(name => said?.[name] === true);
    const kept = Object.assign({}, said);
    for (const name of names) {
        kept[name] = true;
    }
    const anew = held !== "" && held !== known ? wantCount(held) : "";
    if (was || anew === "") {
        return { kept, says: !was, last: false };
    }
    const count = Number.isFinite(kept[anew]) ? kept[anew] : 0;
    if (count >= HUSHED_AT_MOST) {
        return { kept, says: false, last: false };
    }
    return { kept: Object.assign(kept, { [anew]: count + 1 }), says: true,
        last: count + 1 === HUSHED_AT_MOST };
}

// What becomes of a want's bell once the calls program has answered
// whether a call is on, `bell` being SessionLines.js's wantBell's word
// as it answers and `ended` how the program ended (Sessions.qml's
// callAsked): "called" where one free to ring meets a call, which holds
// it (Joel, 2026-12-15: "silence the bell in calls for sure"), and else
// `bell` as it is. Only an end of 0 says a call is on. Where the program
// couldn't tell, couldn't be run or never answered, the bell rings as
// with no call on, behind a line saying so (callUntold): the ring is the
// side to fail on, since a bell kept silent by a program that broke is a
// want unheard with nothing to show for it. One held so is never rung
// later, as no held bell is.
function wantBellInCall(bell, ended) {
    return bell === "rung" && ended === 0 ? "called" : bell;
}

// What the journal says where the calls program didn't say whether a
// call is on, by how it ended: "" where it said, 0 for one on and 1 for
// none; else that a sound is made as with none on, and why, null being a
// program that couldn't be run and undefined one that gave no answer in
// time.
function callUntold(ended) {
    if (ended === 0 || ended === 1) {
        return "";
    }
    let why = `it ended with status ${ended}`;
    if (ended === null) {
        why = "it couldn't be run";
    } else if (ended === undefined) {
        why = "it gave no answer in time";
    } else if (ended === -1) {
        why = "a signal ended it";
    }
    return "sessions: the calls program didn't say whether a call is on, "
        + `since ${why}, so a sound is made as with none on`;
}
