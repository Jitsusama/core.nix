// The looks a session's presence says it has standing (`presence.looks`, the harness's
// presence-looks.ts), read as the looks folder's files are, so To Look At lists what any
// session on any machine points him at (Joel, 2026-12-11: "we really need to make the look
// list work cleanly across any node that triggers them"). Until this, a room's look reached
// his list only as its session's want (LookWants.js), which lives in the session's process
// alone: a seat started again said its look in its presence and no want, and the look left
// his list unanswered (2026-12-11, 2AF2DH's, as its room took a new harness).
//
// Each is made into the text of a look's file, so everything that reads, lists and opens a
// look does so by the one road. A presence is whatever its session's machine wrote, and
// every peer reads every presence, so nothing one says is taken past its own session:
//
// - It's held to its shape again here, its id to the plain word the to-do daemon holds a
//   file's to, so none is an id the shell makes for itself (a want's look, one of these).
// - It's listed under an id of this file's making that names its session, and answered,
//   talked to and gone to at that session's own address alone (`answer`, `cellOf`), never
//   by a quest or a pi id it claims: his pick on a row one session worded went, by those,
//   to another session's look (#9723's round).
// - Only a page or a pull request on the web is opened here, and a page naming a place
//   of the launcher's own is shown that place inside the launcher, as its session's want
//   of it is (LookPlaces.js): read as its session alone, it led to its session's window
//   once its want was gone, or was no row at all (V668RG, 2026-12-18). A file, a diff or
//   a terminal names something on the session's machine, so its look leads to its
//   session, as a want's does (LookWants.js's leadsThere). A file that says where a copy of it lies
//   under its session's own quest's folder here, with the sum of its bytes, has that
//   copied out and opened (LookCopies.js's whole; Joel, 2026-12-11: "any machine that i
//   can control from should get a copy of these files"); anything else an entry says is
//   passed over.
//
// Kept apart from the view, so the `a-look-leads-to-its-cell` check runs it in Qt's own
// engine (tests/look-cells.qml).
.pragma library
.import "LookCopies.js" as LookCopies
.import "LookPlaces.js" as LookPlaces
.import "Looks.js" as Looks

// The most looks read of one presence, as the harness says at most (MOST_LOOKS_SAID).
const MOST = 16;
// The most characters of a look's title, thread, act or choice, and of what it opens.
const NAME_MOST = 200;
const TARGET_MOST = 2000;
// The most of what happened and of why it matters that's kept, each on one line.
const TOLD_MOST = 600;
// How a look stands while a presence says it, unopened or opened (the harness's
// SAID_STATES): either way it stands on his list, since one he's done with is said no more.
const STATES = ["waiting", "opened"];
// What one may be about, and of those what opens here: a page or a pull request, on the
// web, at an address naming no account ahead of its host and holding no backslash, either
// of which reads as another host than it opens; and a page of this machine's own sites
// (LookCopies.js's sitePage).
const KINDS = ["pr", "page", "file", "diff", "terminal"];
const ON_THE_WEB = ["pr", "page"];
const WEB = /^https:\/\/[^\s/@\\]+(?:\/[^\s\\]*)?$/u;
// The files whose copy is opened here: a picture by its name (LookCopies.js), and words
// by these endings. A file of any other kind leads to its session, since nothing here is
// asked to open a file of no known kind (LookCopies.js's wordless holds a want's to that).
const WORDS = /\.(?:md|markdown|txt)$/iu;
// A look's id as its session says it: a plain word, as the to-do daemon holds a file's
// (its stream.rs's own_file), at most as long as the portal sends one back.
const PLAIN = /^[A-Za-z0-9_-]{1,128}$/u;
const BLANKS = /\s+/gu;
// What a look read from a presence is named and known by here, ahead of its session's
// address and its own id: no file of the looks folder is named so, and no want's look.
const NAMED = "presence:";
const KNOWN = "stood:";
// How many of a look's choices are offered, as Looks.js's OFFERED.
const OFFERED = 4;

// Words on one line with no character a list wouldn't show (LookCopies.js's unseen), cut
// to `most`; "" for anything but words.
function told(value, most) {
    if (typeof value !== "string") {
        return "";
    }
    return Array.from(value.replace(BLANKS, " "))
        .filter(letter => !LookCopies.unseen(letter.codePointAt(0))).join("").trim()
        .slice(0, most);
}

// What names a thing exactly, as it was said: "" where it runs past `most` or holds a
// character a list wouldn't show, which could make it read unlike what it names, since a
// cut name is the name of something else.
function exact(value, most) {
    const name = typeof value === "string" ? value.trim() : "";
    const hidden = name.length <= most
        && Array.from(name).some(letter => LookCopies.unseen(letter.codePointAt(0)));
    return name.length > most || hidden ? "" : name;
}

// A look's choices as its file would say them, each answered by the value its session
// gave it, its label where it gave none (the harness says a presence's by its label),
// with what follows it.
function choicesOf(given) {
    return (Array.isArray(given) ? given : []).slice(0, OFFERED)
        .map(one => ({ value: exact(one?.value, NAME_MOST), label: told(one?.label, NAME_MOST),
            follows: told(one?.description, TOLD_MOST) }))
        .filter(one => one.label !== "")
        .map(one => ({ value: one.value || one.label, label: one.label,
            follows: one.follows }));
}

// Whether a look of `kind` at `target` is opened here by its address: a page or a pull
// request on the web, or a page of this machine's own sites, whichever of the two its
// session called it, as a want's look is read (LookCopies.js's kindAt).
function opensHere(kind, target) {
    return ON_THE_WEB.includes(kind) && (WEB.test(target) || LookCopies.sitePage(target));
}

// The look's record, as its file would hold it, that `given`, one of `session`'s
// presence's looks, says; null where it names no plain id, no title, time, state or kind a
// look has, nothing its kind opens, or its session goes by no address. One about anything
// but the web leads to its session: a terminal's look whose cell is that session; but a
// file naming a copy in shape under its session's quest stays a file, with no words of
// its own and that copy to open (`whole`), and a page naming a place of the launcher's
// stays a page of that place (`place`), its link whole as its session gave it. It waits
// whether or not he opened it, and is known by its session and its id (`said`) together.
function record(session, given) {
    const address = String(session?.address ?? "");
    const own = typeof given?.id === "string" && PLAIN.test(given.id) ? given.id : "";
    const title = told(given?.title, NAME_MOST);
    const target = exact(given?.target, TARGET_MOST);
    const at = Date.parse(typeof given?.at === "string" ? given.at : "");
    if (address === "" || own === "" || title === "" || target === "" || Number.isNaN(at)
        || !STATES.includes(given.state) || !KINDS.includes(given.kind)) {
        return null;
    }
    const web = opensHere(given.kind, target);
    const named = given.kind === "file"
        ? LookCopies.whole(given.copy, Looks.questOf(session)) : null;
    const whole = named !== null && (named.picture || WORDS.test(named.path)) ? named : null;
    const raised = Number.isInteger(given.raised) && given.raised > 0 ? given.raised : null;
    const shown = whole === null ? "terminal" : given.kind;
    const kind = web ? LookCopies.kindAt(given.kind, target) : shown;
    const place = given.kind === "page" ? LookPlaces.placeOf(given.target) : null;
    const one = {
        v: 1,
        id: `${KNOWN}${address}:${own}`,
        said: own,
        title,
        kind: place === null ? kind : "page",
        target: web || place !== null ? target : address,
        state: "waiting",
        at: new Date(at).toISOString(),
        asks: given.asks !== false,
        happened: told(given.happened, TOLD_MOST),
        matters: told(given.matters, TOLD_MOST),
        act: told(given.act, NAME_MOST),
        thread: told(given.thread, NAME_MOST),
        choices: choicesOf(given.choices),
        address,
        cell: address,
        quest: Looks.questOf(session)
    };
    one.why = one.happened;
    if (place !== null) {
        one.place = place;
    }
    if (given.words === true) {
        one.wants = { words: true };
    }
    if (whole !== null) {
        Object.assign(one, { whole, text: "", cut: false, form: "" });
    }
    return raised === null ? one : Object.assign(one, { raised });
}

// Whether two records are one look said twice, as two sessions of a quest both say the
// look of their quest: the same id about the same thing under the same title, on one quest.
// The same thing is a page's address on the web, and else the copy named, if any, by its
// path and its sum both: by the sum alone, a session saying another's look under a path
// of its choosing was one row with it, and where its name came first that path was the
// one copied (#9754's round).
function alike(one, other) {
    const copied = look => `${look.whole?.path ?? ""}\n${look.whole?.sum ?? ""}`;
    return one.said === other.said && one.kind === other.kind && one.title === other.title
        && one.quest !== "" && one.quest === other.quest
        && (ON_THE_WEB.includes(one.kind) ? one.target === other.target
            : copied(one) === copied(other));
}

// The looks `sessions`' presences say stand, each as the looks folder tells a file,
// `{ file, text }`: the first `MOST` of each presence, and of one look two sessions of a
// quest both say one alone, the one whose name here comes first, so it's the same row
// whatever order the sessions are listed in. One another session says under the same id
// that reads otherwise, or on another quest, is a look of its own, under its own session,
// so no session takes another's row by saying its id.
function files(sessions) {
    const all = [];
    for (const session of Array.isArray(sessions) ? sessions : []) {
        const given = session?.presence?.looks;
        for (const each of (Array.isArray(given) ? given : []).slice(0, MOST)) {
            const one = record(session, each);
            if (one !== null && !all.some(other => other.id === one.id)) {
                all.push(one);
            }
        }
    }
    const kept = [];
    for (const one of all) {
        const at = kept.findIndex(other => alike(one, other));
        if (at < 0) {
            kept.push(one);
        } else if (one.id < kept[at].id) {
            kept[at] = one;
        }
    }
    return kept.map(one => ({ file: `${NAMED}${one.address}:${one.said}`,
        text: JSON.stringify(one) }));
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

// Whether look `one` is a presence's file whose whole copy lies in its quest's folder
// here, so its Open copies that out and opens it, as a want's look naming one does
// (Now.qml's openLook). Only one read from a presence: a file of the looks folder that
// says a copy is any session's word, and opens what it points at as before.
function opensWhole(one) {
    return stood(one) && one.kind === "file" && typeof one.whole?.sum === "string"
        && one.text === "";
}

// Which of the drawer's words say what such a look's Open opens: its picture, or its file,
// which has no carried start to open in its place; "" for any other look.
function opensSaid(one) {
    if (!opensWhole(one)) {
        return "";
    }
    return one.whole.picture ? "opensPicture" : "opensFile";
}

// A split of looks (Looks.js's looks) with each one a presence says left out where the
// looks folder holds a look of the id it says: the folder's is the look itself, with its
// file to settle, and a session of this machine says the same look both ways.
function once(split) {
    const all = split.waiting.concat(split.reading, split.history);
    const filed = all.filter(one => !stood(one)).map(one => one.id);
    const kept = list => list.filter(one => !(stood(one) && filed.includes(one.said)));
    return { waiting: kept(split.waiting), reading: kept(split.reading),
        history: kept(split.history) };
}

// A split with each look a presence says left out while its session's want is the same
// look (`wanted`, LookWants.js's looks), told by its session and its title, each read on
// one line: said once anew it is raised as a want too, and the want's row is the one with
// its file's words and the choices that lower it, so that row is the one.
function besideWants(split, wanted) {
    const raised = wanted.waiting.concat(wanted.reading)
        .map(one => `${one.want?.address ?? ""}\n${told(one.title, NAME_MOST)}`);
    const kept = list => list.filter(one => !(stood(one)
        && raised.includes(`${one.address}\n${one.title}`)));
    return { waiting: kept(split.waiting), reading: kept(split.reading),
        history: split.history };
}

// What a session's want's look `one` is told by beside the same look in its presence: its
// session and its title, each on one line; "" for a look that is no want's.
function twinNamed(one) {
    return one?.want === undefined ? ""
        : `${one.want.address}\n${told(one.title, NAME_MOST)}`;
}

// `answered` (each look a presence says that he answered as its session's want, by its id
// with the instant its session said it as) with each look of `split` a presence says that
// is the look `one` he just answered (twinNamed) laid in, and each let go that no presence
// says as it stood any more, so it never holds more than the presences say. By the
// presence's own id and instant, never his answer's: his clock and its session's are two
// machines', and another look of that session under the same title is another id.
function answeredAs(answered, split, one) {
    const twin = twinNamed(one ?? null);
    const still = {};
    for (const look of split.waiting.concat(split.reading).filter(stood)) {
        if (twin !== "" && `${look.address}\n${look.title}` === twin) {
            still[look.id] = look.since;
        } else if (answered?.[look.id] === look.since) {
            still[look.id] = look.since;
        }
    }
    return still;
}

// A split with each look a presence says left out where he answered it already as its
// session's want (`answered`, answeredAs's): its session lowers the want at his answer
// and may say the look in its presence long after, where it read as one unanswered, its
// choices his to press a second time (2026-12-12: one stood so 48 minutes after his
// answer). One its session said anew since, at another instant or under another id, is
// another showing, and stays.
function besideAnswers(split, answered) {
    const given = answered ?? {};
    const done = one => stood(one) && Object.keys(given).includes(one.id)
        && given[one.id] === one.since;
    const kept = list => list.filter(one => !done(one));
    return { waiting: kept(split.waiting), reading: kept(split.reading),
        history: split.history };
}

// The session look `one` leads to, among those heard, running before parked: the one at
// the address that says it, and no other, whatever quest or pi id its presence claims.
function cellOf(one, running, parked) {
    const held = (Array.isArray(running) ? running : [])
        .concat(Array.isArray(parked) ? parked : []);
    return held.find(session => String(session?.address ?? "") === one.address) ?? null;
}

// Joel's answer to look `one`, as the steer that tells it to the session that says it,
// `{ address, steer }`, at `at`: by the look's own id and the count of its showing, which
// that session's harness takes from its own looks whether or not a want stands.
function answer(one, choice, at) {
    const steer = { act: "answer", look: one.said, value: choice.value, from: "joel",
        at: new Date(at).toISOString() };
    return { address: one.address,
        steer: Number.isInteger(one.raised) ? Object.assign(steer, { raised: one.raised })
            : steer };
}

// The answer that tells look `one`'s session he saw it, labelled as the harness labels
// the same answer of a want's look (look-want.ts): by what the look calls its act.
function seen(one) {
    return { value: "seen", label: told(one?.act, NAME_MOST) || "Seen" };
}

// Whether look `one` takes nothing of his: it takes no words and `offered`, the choices he
// can press now, are none, so that he saw it is all there is to give it, and no session
// waits on that. One that wants a choice it offers none for still takes one, as its row
// says it asks (LookForm.js's asksBack), where one whose every choice was held back doesn't.
function takesNothing(one, offered) {
    const wanted = Array.isArray(one?.wants?.choices) && one.wants.choices.length > 0;
    return one?.wants?.words !== true && offered.length === 0
        && !(wanted && (one?.offers ?? []).length === 0);
}

// Whether telling its session he saw it is all look `one` waits for: one a presence says
// that takes nothing of his by the choices it was written with (the harness's seen word,
// taken only for such a look).
function seenSettles(one) {
    return stood(one) && takesNothing(one, one?.offers ?? []);
}

// Whether look `one` can be cleared from his list: any look with a file to settle, and
// one a presence says only where being seen settles it, since nothing else reaches it.
function clears(one) {
    return !stood(one) || seenSettles(one);
}

// Whether look `one` only says news and opens nothing of its own: it waits, asks nothing
// of him, and all it would open is its session's window, where nothing says why he is
// there (Joel, 2026-12-11: "it just goes to the pi session, and does nothing, and never
// goes away"). Such a look is no row (openable). One that names a page, a pull request or
// a copy of a file opens that still.
// One a presence says is taken at more than its word: saying it asks nothing while it
// offers a choice or takes his words, it is no such look, and leads to its session as before.
function readsWhole(one) {
    return one?.state === "waiting" && one.asks === false && one.kind === "terminal"
        && (!stood(one) || takesNothing(one, one.offers ?? []));
}

// A split of looks with each left off `waiting` and `reading` that asks nothing of him
// and would open only its session's window (readsWhole): a row that asks nothing opens
// the thing it reports or is no row (WCJQSG, 2026-12-16), since that window says nothing
// of why he is there (Joel, that day, of four such rows in an hour: "why was i sent to
// this cell through the look list?"). What he opened before stays in History.
function openable(split) {
    const kept = list => list.filter(one => !readsWhole(one));
    return { waiting: kept(split.waiting), reading: kept(split.reading ?? []),
        history: split.history ?? [] };
}

// The looks of `listed` that are look `one`, a session's want, said by that session's
// presence too (besideWants): read, they leave his list with it, since its session lowers
// the want once he saw it and may say the look in its presence long after. Only those
// his seeing settles: one of that title that waits on a choice or his words stays.
function twins(one, listed) {
    if (one?.want === undefined) {
        return [];
    }
    const named = `${one.want.address}\n${told(one.title, NAME_MOST)}`;
    return listed.filter(other => seenSettles(other)
        && `${other.address}\n${other.title}` === named);
}
