// A look a session can't put on Joel's list, as a cloud room's can't, since no launcher reads a
// room's looks folder: the harness raises it instead as the session's want (its look-want.ts),
// and this reads such a want back into a look, as Looks.js reads one from its file, so For You
// lists it among the looks rather than under what a session asks (WCJQSG, 2026-12-02). Its
// Open opens what it points at and its choices answer the want, the session's own road back,
// as Now.qml's openLook and answerLook do. Kept apart from the view, so the
// `a-look-leads-to-its-cell` check runs it in Qt's own engine (tests/look-cells.qml).
.pragma library
.import "ForYou.js" as ForYou
.import "LookForm.js" as LookForm

// What such a look may be about: a page or a pull request, on the web. A room's path, diff or
// terminal names something on the room, not here, and any other scheme would have this
// machine open what a room picked, so a want pointing at one stays what its session asks,
// unless it asks nothing back, when it is a look that leads to its session (shownThere).
const KINDS = ["pr", "page"];
const WEB = /^https:\/\/[^\s/]+(?:\/\S*)?$/u;
// How many of a look's choices are offered, as Looks.js's OFFERED.
const OFFERED = 4;
// The choice a look asking nothing back offers, saying it was seen (look-want.ts's SEEN).
const SEEN = "seen";
// How the harness words such a want, where it says no look of its own (harness #2650 adds
// `ask.look`; a room's image before it, and a look whose parts held a secret, say only these).
const TITLED = "Look: ";
const OPENS = "Open: ";
// A pull request's address, as ForYou.js's pointsAt reads one.
const PULL = /^[a-z]+:\/\/[^/]+\/[^/]+\/[^/]+\/pull\/\d+/u;

function named(value) {
    return typeof value === "string" && value.trim() !== "";
}

// What its target is, where the want says no kind: a pull request, else a page.
function kindOf(target) {
    return PULL.test(target) ? "pr" : "page";
}

// The look `title` and `target` say, of `kind` where it's one of KINDS, or null where either
// is missing or the target isn't on the web.
function pointing(title, target, kind) {
    const called = String(title ?? "").trim();
    const at = String(target ?? "").trim();
    if (called === "" || !WEB.test(at)) {
        return null;
    }
    return { title: called, target: at, kind: KINDS.includes(kind) ? kind : kindOf(at) };
}

// The look the want carries: its own `ask.look`, else from its words, "Look: <title>" and a
// last line "Open: <target>"; null where it says neither.
function pointedBy(wants) {
    const given = wants.ask?.look;
    if (given !== undefined && given !== null) {
        // A path, diff or terminal a room points at is the room's, so a want naming one
        // stays its session's, and its words aren't read for another.
        return KINDS.includes(given.kind) || given.kind === undefined
            ? pointing(given.title, given.target, given.kind) : null;
    }
    const said = String(wants.said ?? "");
    const lines = String(wants.asked ?? "").split("\n");
    const last = lines.pop() ?? "";
    if (!(said.startsWith(TITLED) && last.startsWith(OPENS))) {
        return null;
    }
    return pointing(said.slice(TITLED.length), last.slice(OPENS.length), undefined);
}

// The want an answer names, as the agents daemon keys it (modules/agents/src/wants.rs's
// answers): `<kind>@<since>`, its time to the millisecond, so one raised since is refused
// rather than answered; "" where its time can't be read.
function keyOf(wants) {
    const since = ForYou.when(wants.since);
    return since === null ? "" : `${wants.kind}@${new Date(since).toISOString()}`;
}

// What a want offers, as a look's choices: each by its value, labelled, with what follows it.
function offersOf(wants) {
    const choices = Array.isArray(wants.ask?.choices) ? wants.ask.choices : [];
    return choices.filter(one => named(one?.value)).slice(0, OFFERED).map(one => ({
        value: one.value,
        label: named(one.label) ? one.label : one.value,
        follows: named(one.description) ? one.description : ""
    }));
}

// Whether a look offers only that it was seen, so it asks nothing back and opening it answers.
function onlySeen(one) {
    return one.offers.length === 1 && one.offers[0].value === SEEN;
}

// The look a want that only shows Joel something is where nothing here opens what it points
// at, a room's path, diff or terminal, or a page off the web: one that leads to its session,
// `address`, where it can be read, as a terminal's look does, so it is a thing to read and
// never what its session asks (Waiting.js's onlyShows; the agents daemon's joels.rs
// only_shows, which leaves its session needing nobody). Titled by its look, else by its
// words; null for one with choices of its own, one taking his words, or one saying no title.
function shownThere(wants, address) {
    const offers = offersOf(wants);
    const said = String(wants.said ?? "");
    const worded = said.startsWith(TITLED) ? said.slice(TITLED.length) : said;
    const called = String(wants.ask?.look?.title ?? worded).trim();
    const plain = offers.length === 1 && offers[0].value === SEEN
        && wants.ask?.allowOther !== true;
    return plain && called !== "" ? { title: called, target: address, kind: "terminal" } : null;
}

// The look a session's want is, or null for any other want: only an approval, which the
// harness raises a look as, saying what it points at on the web, or showing only what its
// session holds (shownThere), from a time it can be answered by. Its id is its session's
// and its want's, so a want raised again is a look of its own. It has no file, so nothing
// settles it but the session lowering its want; `want`
// names the session its answer goes to and the want it answers (`asks`), so an answer never
// reaches a later want, and `cell` the session Talk reaches. It names no `address` of its own,
// by which ForYou.js's lookThing would count it as blocking that session, since raising it
// never stops the session (look-want.ts).
function look(session) {
    const wants = session?.presence?.wants;
    const address = String(session?.address ?? "");
    if (wants?.kind !== "approval" || address === "") {
        return null;
    }
    const pointed = pointedBy(wants) ?? shownThere(wants, address);
    const asks = keyOf(wants);
    if (pointed === null || asks === "") {
        return null;
    }
    // What happened and why it matters, the lines before what it opens, as look-want.ts's
    // askedOf writes them.
    const lines = String(wants.asked ?? "").split("\n").map(line => line.trim());
    const told = lines.filter(line => line !== "" && !line.startsWith(OPENS));
    const { presence } = session;
    const one = Object.assign(pointed, {
        v: 1,
        id: `want:${address}:${asks}`,
        state: "waiting",
        happened: told[0] ?? "",
        matters: told.slice(1).join(" "),
        why: told.join(" "),
        since: ForYou.when(wants.since),
        resolved: null,
        offers: offersOf(wants),
        cell: address,
        quest: String(presence.questInfo?.id ?? presence.quest ?? ""),
        file: "",
        want: { address, asks }
    });
    one.words = LookForm.wordsOf(one);
    one.asks = one.offers.length > 0 && !onlySeen(one);
    return one;
}

// The looks among `sessions`' wants, as Looks.js's looks splits a folder's: `waiting`, those
// that ask something, and `reading`, those that ask nothing, each the oldest first; and
// `addresses`, the sessions they're of, whose want For You lists as a look rather than again
// as what the session asks.
function looks(sessions) {
    const found = (sessions ?? []).map(look).filter(one => one !== null)
        .sort((a, b) => (a.since ?? 0) - (b.since ?? 0));
    return {
        waiting: found.filter(one => one.asks),
        reading: found.filter(one => !one.asks),
        addresses: found.map(one => one.want.address)
    };
}

// The value that answers opening look `one`, where opening answers it: one asking nothing back
// was seen; else null, since a look with choices waits for one of them.
function openAnswers(one) {
    return one.want !== undefined && onlySeen(one) ? SEEN : null;
}

// The looks of `split`, Looks.js's, with `wanted`'s beside them (looks), so Joel's answer to
// one moves it to History as it moves a look from a file (Looks.js's taken).
function joined(split, wanted) {
    return {
        waiting: split.waiting.concat(wanted.waiting),
        reading: (split.reading ?? []).concat(wanted.reading),
        history: split.history ?? []
    };
}

// `sessions` that want Joel, but for those whose want is a look (looks), which count as the
// looks they are instead, so one counts once, and one asking nothing back not at all, as a
// look from a file does (ForYouHolds.qml; Now.qml's sessions).
function asking(sessions) {
    const theirs = looks(sessions).addresses;
    return (sessions ?? []).filter(session => !theirs.includes(String(session?.address ?? "")));
}
