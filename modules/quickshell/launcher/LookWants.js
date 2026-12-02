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

// What a look is about, as Looks.js reads them.
const KINDS = ["pr", "page", "file", "diff", "terminal"];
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

// What its target is, where the want says no kind: a pull request, a file by its path, else a
// page.
function kindOf(target) {
    if (PULL.test(target)) {
        return "pr";
    }
    return target.startsWith("/") ? "file" : "page";
}

// The look the want carries: its own `ask.look`, else from its words, "Look: <title>" and a
// last line "Open: <target>"; null where it says neither.
function pointed(wants) {
    const given = wants.ask?.look;
    if (named(given?.title) && named(given?.target)) {
        return { title: given.title.trim(), target: given.target.trim(),
            kind: KINDS.includes(given.kind) ? given.kind : kindOf(given.target.trim()) };
    }
    const said = String(wants.said ?? "");
    const lines = String(wants.asked ?? "").split("\n");
    const last = lines[lines.length - 1] ?? "";
    if (!said.startsWith(TITLED) || !last.startsWith(OPENS)) {
        return null;
    }
    const title = said.slice(TITLED.length).trim();
    const target = last.slice(OPENS.length).trim();
    return title === "" || target === "" ? null : { title, target, kind: kindOf(target) };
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

// The look a session's want is, or null for any other want: only an approval, which the
// harness raises a look as, saying what it points at. Its id is its session's and its want's,
// so a want raised again is a look of its own. It has no file, so nothing settles it but
// the session lowering its want; `want` names the session its answer goes to, and `cell` the
// session Talk reaches. It names no `address` of its own, by which ForYou.js's lookThing would
// count it as blocking that session, since raising it never stops the session (look-want.ts).
function look(session) {
    const wants = session?.presence?.wants;
    const address = String(session?.address ?? "").toUpperCase();
    if (wants?.kind !== "approval" || address === "") {
        return null;
    }
    const pointing = pointed(wants);
    if (pointing === null) {
        return null;
    }
    // What happened and why it matters, the lines before what it opens, as look-want.ts's
    // askedOf writes them.
    const lines = String(wants.asked ?? "").split("\n").map(line => line.trim());
    const told = lines.filter(line => line !== "" && !line.startsWith(OPENS));
    const presence = session.presence;
    const one = Object.assign(pointing, {
        v: 1,
        id: `want:${address}:${String(wants.id ?? wants.since ?? "")}`,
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
        want: { address: address }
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
