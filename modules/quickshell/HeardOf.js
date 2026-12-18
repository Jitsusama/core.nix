// A session this machine only hears of: one on a machine reached through another's
// node alone, told here by a stub whose presence names that machine (`relayedFrom`;
// the agents daemon's wants/relayed.rs). The node passes on to such a session a pick
// of a choice it shows and refuses every other word, and typed words cross no link.
// So what Joel types for one is lost unless the shell keeps it from going:
//
// - Its row offers no act that steers it, Talk first among them, and no field for
//   words is made for it anywhere (`offers`, `acts`): Go To, where the node gives the
//   words to open it, and Map are all that leave it as it is. Its row says where it
//   is acted on (the daemon's row.rs), so the acts missing read as «act on it there».
// - Where words are handed for one all the same, as a field opened before its session
//   moved has them, nothing is sent (`given`): they are laid back whole in the field
//   they were typed in, its row saying that they are kept and where the session lives
//   (`stays`), and the journal says that it happened and for whom, never a word of
//   his (`keptBack`). The daemon refuses such a talk itself, should a hand miss this.
// - In the moment the node knows a session is far and its row here doesn't say so
//   yet, a talk is sent and the node refuses it in words that name no machine
//   (`refuses`). Such a talk is judged as its answer comes and, where its session
//   doesn't read far yet, again as that session's row changes, until it reads far or
//   no row holds it (`refusedTalk`, `judged`): only the judgement waits in memory,
//   the words being kept on disk from their Return (launcher/Drafts.js). Judged far,
//   they are laid back as a field's are, or kept where no field can show them, the
//   foot saying where they are read (`held`), their session's row marked (`marked`),
//   and the journal saying which (`refusedBack`). A refusal of a session that never
//   reads far is said as the node said it (DM2UB0's ruling, 2026-12-18).
// - Words kept for such a session are never aged out, and leave by his own Return
//   once it can be typed to, or by his own key on its page (`forgot`).
// - A session's row goes, as it ends or its machine does, and the words kept for it
//   hung on that row. They stand then on a row of their own after Agents' parts,
//   named as each piece is, which holds a row for each such session (`standsFor`,
//   `stoodName`, `stoodSide`), and that row what its page held: each piece, read and
//   copied, and the one act that lets them go. The journal says once that they came
//   to stand so (`stoodGone`). It is no row of his list: it counts nowhere, rings
//   nothing and asks nothing of him (DM2UB0's ruling, 2026-12-18).
//
// And what such a session asks next is heard of here only once its first ask has
// left, bearing the time its session raised it, which may be before the shell began
// (the daemon's wants/kept/reached.rs). The bell weighs such an ask by when it reached
// this machine (`stoodBefore`), and rings for it whatever it is counted, since the
// laptop cannot know he is at that session's window (`hushed`): a next ask of a far
// session is a new raising on his list (DM2UB0's ruling, 2026-12-18). One line in the
// journal says each that went by the bell (`nextSaid`), so the hour counts them.
//
// Kept apart from Quickshell's types, so the `a-far-session-loses-no-words` check
// runs it in Qt's own engine (tests/heard-of.qml).
.pragma library
.import "Viewers.js" as Viewers

// What a field's `given` answers where the words handed it went nowhere and stay in
// the field (Launcher.qml's give).
const STAYS = "words-stay";

// The acts that steer a session, by their vocabulary's ids: each goes through its
// inbox, which the node writes for no session of a machine only heard of.
const STEERS = ["answer", "talk", "pause", "resume", "park", "wake", "carry", "stop", "close"];

// The code the node answers a steer by where it refuses it in words (mycelium's
// node/session_made/passed.rs), which the agents daemon passes on as it came.
const REFUSED = "refused";

// The most letters of a machine's name that are said, as the daemon holds it
// (wants/relayed.rs): a name is another machine's word.
const NAME_MOST = 64;

// The most sessions whose last ask told is kept (`heardNext`), the oldest let go
// first: a session's first ask leaves before its next comes, so none is let go for
// asking nothing now.
const TOLD_MOST = 64;

// The machine a session lives on, where this machine only hears of it, as its
// `presence` says, or a want's record of it does (both name it `relayedFrom`); ""
// for any other session, and for a word that names nothing. On one line.
function livesOn(said) {
    const on = said?.relayedFrom;
    if (typeof on !== "string") {
        return "";
    }
    return Array.from(on, one => (controls(one.codePointAt(0)) ? " " : one)).join("")
        .trim().slice(0, NAME_MOST);
}

// Whether the character at code point `code` is a control, which breaks or hides a
// line: those under a space, and delete to the last of the second block of them.
// Asked by its number, since Qt's engine reads no class of them in a pattern.
const SPACE = 0x20;
const DELETE = 0x7f;
const CONTROLS_END = 0x9f;
function controls(code) {
    return code < SPACE || (code >= DELETE && code <= CONTROLS_END);
}

// Whether the act `id` is offered of a session that lives `on` a machine only heard
// of ("" for any other session, which is offered every act).
function offers(on, id) {
    return on === "" || !STEERS.includes(id);
}

// The acts the shell itself lists for such a session while its row isn't held
// (SessionRow.js's acts, for any other): Go To where a window can be opened on it.
function acts(windowed) {
    return windowed ? ["switch"] : [];
}

// What is said of words kept from going to the session at `address`, which lives `on`
// such a machine, `said` being the vocabulary's sentences (agents:machine's `said`) and
// `ids` the acts the row they were typed on offers: that they are kept, first, since a
// row's say gives way by whole items from its end (Reading.js's wholeItemsFromEnd),
// then where the session lives, and last that Go To opens it, said only where that row
// does offer Go To (Y2YBTS, 2026-12-18).
function stays(said, address, on, ids) {
    return filled((ids ?? []).includes("switch") ? said?.stays : said?.kept, address, on);
}

// What an ask from outside to talk to such a session is answered: where it lives and
// what it takes from here. No words were typed, so none are said to be kept.
function lives(said, address, on) {
    return filled(said?.lives, address, on);
}

// A sentence of the vocabulary's with the session's address and its machine's name in
// it, each put as it is: a name is another machine's word, and may hold a pattern's.
function filled(words, address, on) {
    return String(words ?? "").replace(/\{name\}/gu, () => String(address))
        .replace(/\{machine\}/gu, () => on);
}

// What a field for words to one session does with the `words` given it, and what its
// `given` answers: nothing with none; else `hands.talk` sends them and says whether
// they went, and `hands.went` is told they did, or `hands.stayed` that they went
// nowhere, as words for a session that came to live on such a machine since the field
// opened do, and the field is answered that they stay in it.
function given(words, hands) {
    if (String(words ?? "").trim() === "") {
        return undefined;
    }
    if (hands.talk()) {
        hands.went();
        return undefined;
    }
    hands.stayed();
    return STAYS;
}

// What is said of words kept for the session at `address`, which lives `on` such a
// machine, where no field can show them, as one gone or typed in since: that they
// are kept, first, then where it lives, and last where they are read (Y2YBTS,
// 2026-12-18).
function held(said, address, on) {
    return filled(said?.held, address, on);
}

// How long the mark of words kept is kept on a row's side as it narrows: longer than
// anything the agents daemon's rows say there (launcher/SessionRow.js's KEPT_LONGEST).
const MARK_KEPT = 6;

// A session's row's side (`items`, each `{ said, keep }`) where words are kept for it
// and it lives on such a machine: led by the vocabulary's word for that
// (`said.marked`), which gives way last as the row narrows; `items` itself for any
// other row.
function marked(items, said, kept) {
    const word = String(said?.marked ?? "");
    return kept && word !== "" ? [{ said: word, keep: MARK_KEPT }].concat(items ?? [])
        : items ?? [];
}

// The journal's line of words kept from going to such a session: whose they were for
// and where it lives, `through` naming the hand that kept them, and nothing typed.
// The machine's name is a text the shell was handed, so it is quoted whole
// (every-launcher-sentence-quotes-what-it-was-given); livesOn has cut it already.
function keptBack(address, on, through, shown) {
    return `launcher: words of the person's for a session on another machine, `
        + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
        + `were sent nowhere and laid back where typed (${through})`;
}

// The journal's line of a talk's words the node refused for such a session: for whom
// and where it lives, never a word typed, and `laid` where they stand again in the
// field they were typed in, else kept where no field shows them, which the hour
// counts apart. Each sentence here is written whole, as keptBack's is, so the check
// of what a sentence says bare reads every part of it.
function refusedBack(address, on, laid, shown) {
    if (laid) {
        return `launcher: words of the person's for a session on another machine, `
            + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
            + "were refused by its node and laid back where typed (a talk)";
    }
    return `launcher: words of the person's for a session on another machine, `
        + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
        + "were refused by its node and are kept, shown in no field (a talk)";
}

// The journal's line of words kept for such a session that he let go by his own key,
// `pieces` of them.
function forgot(address, on, pieces, shown) {
    return `launcher: words of the person's kept for a session on another machine, `
        + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
        + `were deleted at the person's own key (${Number(pieces)} pieces)`;
}

// The journal's line of words kept for such a session that came to stand with no
// row, `pieces` of them: for whom and where it lived, never a word typed, nor its
// title, which is its session's word.
function stoodGone(address, on, pieces, shown) {
    return `launcher: words of the person's kept for a session on another machine, `
        + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
        + `stand though its row is gone (${Number(pieces)} pieces)`;
}

// What the row of the words that stand with no row says at its right, `said` being
// the vocabulary's sentences (agents:kept's `said`): for how many sessions they
// stand, one or many.
function standsFor(said, count) {
    return String((count === 1 ? said?.one : said?.many) ?? "")
        .replace(/\{count\}/gu, () => String(count));
}

// The name of a session's row among them, `stood` as launcher/Drafts.js's standing
// gives it: the title its row last gave, and its address where none was kept.
function stoodName(stood) {
    return String(stood?.title ?? "") || String(stood?.address ?? "");
}

// The key of the row of the words that stand with no row, and of the row in it of
// the session at `address`.
const STOOD = "agents:kept";
function stoodKey(address) {
    return `${STOOD}:${address}`;
}

// The sessions that row holds a row for, or null where it isn't listed: each that
// words stand for (`stood`, launcher/Drafts.js's standing), and after them each he
// holds a step into (`steps`, the launcher's from the top, each its row's `key`
// and `name`) whose words went under him, forgotten or its row come back, named as
// its row was and holding nothing. A step whose row is offered no more is kept as
// it was, its rows as live as before (launcher/Held.js's remade), so such a one is
// offered until he leaves it: its rows show gone where they left, as a page's do.
// Listed while any words stand, or while he holds a step into it.
function stoodListed(stood, steps) {
    const under = steps.filter(step => step.key === STOOD || step.key.startsWith(`${STOOD}:`));
    if (stood.length === 0 && under.length === 0) {
        return null;
    }
    const left = under.filter(step => step.key !== STOOD)
        .map(step => ({ address: step.key.slice(STOOD.length + 1), machine: "",
            title: step.name, pieces: [] }))
        .filter(one => !stood.some(each => each.address === one.address));
    return stood.concat(left);
}

// That row's side as its items: the `machine` it was on, left out where no name of
// it was kept, then how many `pieces` are kept, which gives way last as the row
// narrows, since a machine's name tells him least; nothing for one that holds
// none. A name is another machine's word, put as it is.
function stoodSide(said, machine, pieces) {
    if (pieces === 0) {
        return [];
    }
    const on = String(machine ?? "");
    const kept = String((pieces === 1 ? said?.keptOne : said?.keptMany) ?? "")
        .replace(/\{count\}/gu, () => String(pieces));
    return [
        { said: on === "" ? "" : String(said?.wasOn ?? "").replace(/\{machine\}/gu, () => on),
            keep: 1 },
        { said: kept, keep: 2 }
    ].filter(item => item.said !== "");
}

// Whether the node's `answer` to a steer refuses it in words, as it does a talk for a
// session it holds only as a stub: an answer that never came, or failed otherwise,
// refuses nothing so.
function refuses(answer) {
    return answer?.error?.code === REFUSED;
}

// What becomes of a talk's `words` the node refused for the session at `address`,
// which lives `on` such a machine by its row here, or "" where its row doesn't say so
// yet: `far`, the talks judged far, each `{ address, words, machine }`, and `pending`,
// those still to be judged, by address, oldest first. One whose session reads far is
// far at once; any other waits on its session's row (`judged`).
function refusedTalk(pending, address, words, on) {
    if (on !== "") {
        return { pending, far: [{ address, words, machine: on }] };
    }
    const waits = (pending[address] ?? []).concat([words]);
    return { pending: Object.assign({}, pending, { [address]: waits }), far: [] };
}

// The talks waiting to be judged (`pending`, refusedTalk's) as the sessions' rows
// change, `where` giving the machine the session at an address lives on, "" where its
// row doesn't read far, and null where no row holds it: one that reads far now is
// `far`, one no row holds is let go, a refusal of a session that was never far, and
// the rest wait on. `pending` itself where none moved.
function judged(pending, where) {
    const waits = {};
    const far = [];
    for (const address of Object.keys(pending)) {
        const on = where(address);
        if (on === "") {
            waits[address] = pending[address];
        } else if (on !== null) {
            far.push(...pending[address].map(words => ({ address, words, machine: on })));
        }
    }
    const moved = Object.keys(waits).length !== Object.keys(pending).length;
    return { pending: moved ? waits : pending, far };
}

// Whether a thing a session asks stood before the shell `began`, so it rings for
// nothing: by when it reached this machine where its record says so, as one of a
// session only heard of does, and by when its session raised it otherwise.
function stoodBefore(thing, began) {
    const far = livesOn(thing) !== "" && typeof thing?.reachedHere === "string";
    return Date.parse((far ? thing.reachedHere : thing?.since) ?? "") < began;
}

// Why a thing new to the bell rings for nothing, "" where it rings: said `again` by a
// later start of its session, or come up from `beneath` an ask that went by the bell
// (WantRaisings.js's wantAgain and wantBeneath). One of a session only heard of is
// never from beneath: what it asks next comes only once its first has left, and is
// counted by a session whose window he may never have been at.
function hushed(thing, beneath, again) {
    if (again) {
        return "again";
    }
    return beneath && livesOn(thing) === "" ? "beneath" : "";
}

// What is kept of the last ask told of each session only heard of, once `thing` of the
// session at `address` is told: `told`, by address, the daemon's name for it, and
// `next`, whether it is another ask than the one told of that session before. A thing
// of any other session moves nothing.
function heardNext(told, address, thing) {
    const known = String(thing?.known ?? "");
    if (livesOn(thing) === "" || known === "") {
        return { told, next: false };
    }
    const at = String(address ?? "").toUpperCase();
    const before = told?.[at];
    if (before === known) {
        return { told, next: false };
    }
    const kept = {};
    const others = Object.keys(told ?? {}).filter(each => each !== at);
    for (const each of others.slice(Math.max(0, others.length - (TOLD_MOST - 1)))) {
        kept[each] = told[each];
    }
    kept[at] = known;
    return { told: kept, next: before !== undefined };
}

// The journal's line of a next ask of a session only heard of that went by the bell,
// `bell` being what became of its sound (SessionLines.js's wantBell): rung, or kept
// from sounding and by what, the bell's own word for it. "" where nothing became of it.
function nextSaid(bell, address, thing, shown) {
    if (bell === "") {
        return "";
    }
    return "sessions: a next ask of a session on another machine went by the want bell, "
        + `${Viewers.idSaid(String(address), shown)} on `
        + `${Viewers.wordsSaid(livesOn(thing), shown)}: `
        + (bell === "rung" ? "rung" : `kept from sounding (${bell})`);
}
