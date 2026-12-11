// The looks a session's presence says it has standing (`presence.looks`, the harness's
// presence-looks.ts), read as the looks folder's files are, so To Look At lists what any
// session on any machine points him at (Joel, 2026-12-11: "we really need to make the look
// list work cleanly across any node that triggers them"). Until this, a room's look reached
// his list only as its session's want (LookWants.js), which lives in the session's process
// alone: a seat started again said its look in its presence and no want, and the look left
// his list unanswered (2026-12-11, 2AF2DH's, as its room took a new harness).
//
// Each is made into the text of a look's file, so everything that reads, lists, opens and
// answers a look does so by the one road: its answer is the same steer to its session, by
// the look's own id and the count of its showing (Looks.js's answer), which the session's
// harness takes from its own looks folder whether or not a want stands. A presence is
// whatever its session's machine wrote, so each is held to its shape again here, and only
// a page or a pull request on the web is opened; a file, a diff or a terminal names
// something on the session's machine, so its look leads to its session, as a want's does
// (LookWants.js's leadsThere), until a look says where a copy of its file lies.
//
// Kept apart from the view, so the `a-look-leads-to-its-cell` check runs it in Qt's own
// engine (tests/look-cells.qml).
.pragma library
.import "LookCopies.js" as LookCopies

// The most looks read of one presence, as the harness says at most (MOST_LOOKS_SAID).
const MOST = 16;
// The most characters of a look's id, title, thread, act or choice, and of what it opens.
const NAME_MOST = 200;
const TARGET_MOST = 2000;
// The most of what happened and of why it matters that's kept, each on one line.
const TOLD_MOST = 600;
// How a look stands while a presence says it, and what one may be about.
const STATES = ["waiting", "opened"];
const KINDS = ["pr", "page", "file", "diff", "terminal"];
// What opens here: a page or a pull request, on the web (LookWants.js's WEB).
const ON_THE_WEB = ["pr", "page"];
const WEB = /^https:\/\/[^\s/]+(?:\/\S*)?$/u;
const BLANKS = /\s+/gu;
// What a file made of a presence's look is named, ahead of its session and the look's id:
// no file of the looks folder is named so, since the to-do daemon names each by its id.
const NAMED = "presence:";
// How many of a look's choices are offered, as Looks.js's OFFERED.
const OFFERED = 4;

// Words on one line, cut to `most`; "" for anything but words.
function told(value, most) {
    return typeof value === "string" ? value.replace(BLANKS, " ").trim().slice(0, most) : "";
}

// What names a thing exactly, as it was said: "" where it runs past `most` or holds a
// character a list wouldn't show (LookCopies.js's unseen), which could make it read unlike
// what it names, since a cut name is the name of something else.
function exact(value, most) {
    const name = typeof value === "string" ? value.trim() : "";
    const hidden = name.length <= most
        && Array.from(name).some(letter => LookCopies.unseen(letter.codePointAt(0)));
    return name.length > most || hidden ? "" : name;
}

// A look's choices as its file would say them, each answered by its label, as the
// harness says a presence's (`value` its label), with what follows it.
function choicesOf(given) {
    return (Array.isArray(given) ? given : []).slice(0, OFFERED)
        .map(one => ({ label: told(one?.label, NAME_MOST),
            follows: told(one?.description, TOLD_MOST) }))
        .filter(one => one.label !== "")
        .map(one => ({ value: one.label, label: one.label, follows: one.follows }));
}

// The look's record, as its file would hold it, that `given`, one of `session`'s
// presence's looks, says; null where it names no id, title, time, state or kind a look
// has, nothing its kind opens, or its session goes by no address. One about anything but
// the web leads to its session: a terminal's look whose cell is that session.
function record(session, given) {
    const address = String(session?.address ?? "");
    const id = exact(given?.id, NAME_MOST);
    const title = told(given?.title, NAME_MOST);
    const target = exact(given?.target, TARGET_MOST);
    const at = Date.parse(typeof given?.at === "string" ? given.at : "");
    if (address === "" || id === "" || title === "" || target === "" || Number.isNaN(at)
        || !STATES.includes(given.state) || !KINDS.includes(given.kind)) {
        return null;
    }
    const web = ON_THE_WEB.includes(given.kind) && WEB.test(target);
    const raised = Number.isInteger(given.raised) && given.raised > 0 ? given.raised : null;
    const presence = session.presence ?? {};
    const one = {
        v: 1,
        id,
        title,
        kind: web ? given.kind : "terminal",
        target: web ? target : address,
        state: given.state,
        at: new Date(at).toISOString(),
        asks: given.asks !== false,
        happened: told(given.happened, TOLD_MOST),
        matters: told(given.matters, TOLD_MOST),
        act: told(given.act, NAME_MOST),
        thread: told(given.thread, NAME_MOST),
        choices: choicesOf(given.choices),
        address,
        cell: address,
        session: typeof presence.session === "string" ? presence.session : "",
        quest: String(presence.questInfo?.id ?? presence.quest ?? "")
    };
    one.why = one.happened;
    if (given.words === true) {
        one.wants = { words: true };
    }
    return raised === null ? one : Object.assign(one, { raised });
}

// The looks `sessions`' presences say stand, each as the looks folder tells a file,
// `{ file, text }`: the first `MOST` of each presence, one for an id, the first session
// that says it, since a quest's sessions all say the looks of their quest.
function files(sessions) {
    const first = {};
    for (const session of Array.isArray(sessions) ? sessions : []) {
        const given = session?.presence?.looks;
        for (const each of (Array.isArray(given) ? given : []).slice(0, MOST)) {
            const one = record(session, each);
            if (one !== null && !Object.keys(first).includes(one.id)) {
                first[one.id] = { file: `${NAMED}${one.address}:${one.id}`,
                    text: JSON.stringify(one) };
            }
        }
    }
    return Object.values(first);
}

// What `files` gives as one string, the same while no presence says its looks otherwise,
// so a session working, which tells its presence again, makes no look anew.
function said(sessions) {
    return JSON.stringify(files(sessions));
}

// Whether look `one` was read from a presence, by the name its file was given here.
function stood(one) {
    return String(one?.file ?? "").startsWith(NAMED);
}

// A split of looks (Looks.js's looks) with each one a presence says left out where the
// looks folder holds a look of its id: the folder's is the look itself, with its file to
// settle, and a session of this machine says the same look both ways.
function once(split) {
    const all = split.waiting.concat(split.reading, split.history);
    const filed = all.filter(one => !stood(one)).map(one => one.id);
    const kept = list => list.filter(one => !(stood(one) && filed.includes(one.id)));
    return { waiting: kept(split.waiting), reading: kept(split.reading),
        history: kept(split.history) };
}

// A split with each look a presence says left out while its session's want is the same
// look (`wanted`, LookWants.js's looks), told by its session and its title: said once
// anew it is raised as a want too, and the want's row is the one with its file's words
// and the choices that lower it, so that row is the one.
function besideWants(split, wanted) {
    const raised = wanted.waiting.concat(wanted.reading)
        .map(one => `${one.want?.address ?? ""}\n${one.title}`);
    const kept = list => list.filter(one => !(stood(one)
        && raised.includes(`${one.address}\n${one.title}`)));
    return { waiting: kept(split.waiting), reading: kept(split.reading),
        history: split.history };
}

// Whether telling its session he saw it is all look `one` waits for: it offers no choice
// and takes no words of his (the harness's seen word, taken only for such a look).
function seenSettles(one) {
    return stood(one) && (one.offers ?? []).length === 0 && one.wants?.words !== true;
}

// The answer that tells look `one`'s session he saw it, labelled as the harness labels
// the same answer of a want's look (look-want.ts): by what the look calls its act.
function seen(one) {
    return { value: "seen", label: told(one?.act, NAME_MOST) || "Seen" };
}

// Whether look `one` can be cleared from his list: any look with a file to settle, and
// one a presence says only where being seen settles it, since nothing else reaches it.
function clears(one) {
    return !stood(one) || seenSettles(one);
}
