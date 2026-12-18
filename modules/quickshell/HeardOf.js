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

// The journal's line of words kept from going to such a session: whose they were for
// and where it lives, `through` naming the hand that kept them, and nothing typed.
// The machine's name is a text the shell was handed, so it is quoted whole
// (every-launcher-sentence-quotes-what-it-was-given); livesOn has cut it already.
function keptBack(address, on, through, shown) {
    return `launcher: words of the person's for a session on another machine, `
        + `${Viewers.idSaid(String(address), shown)} on ${JSON.stringify(String(on))}, `
        + `were sent nowhere and laid back where typed (${through})`;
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
