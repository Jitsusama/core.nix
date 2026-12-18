// Lately, Now's rows after the moment's (Now.qml): what came for
// him and is still unread, one row for each source, the mail, Slack and
// the desktop's other notices, each done once its source says so (Joel,
// 2026-11-08: "i shouldn't be required to mark a notice as read if I
// looked at the slack message in slack"). What's done goes to For You's
// History, saying how: mail as Google's daemon says it went, and notices
// as read here or withdrawn, and Slack's messages as its daemon says
// (NewSlack.qml). Slack's notices stand for them only while the daemon
// doesn't answer (held).
// Kept apart from the QML so Qt's own engine holds it (tests/lately.qml).
.pragma library
.import "Order.js" as Order

// The sources, in the order rows alike in weight stand: mail and Slack
// first, since a person wrote each, then what programs said.
const SOURCES = ["mail", "slack", "desktop"];
// The senders the shell signs its own notices for what For You lists above
// Lately itself with, so neither is counted twice: a Needs You item's
// (Y2YBTS, 2026-11-08) and a pi session's want, For You's Agents row
// (Sessions.qml). Each is marked read once its item stops waiting.
const LISTED = ["waiting", "pi"];
// Slack's sender, by the name its program gives and by its desktop entry.
const SLACK = "slack";

// A time as milliseconds, from a number or an ISO time, or null.
function when(at) {
    if (typeof at === "number") {
        return Number.isFinite(at) ? at : null;
    }
    if (typeof at !== "string" || at === "") {
        return null;
    }
    const read = Date.parse(at);
    return Number.isNaN(read) ? null : read;
}

// Which source a notice is from: Slack's, by its program's name or its
// desktop entry, else the desktop's.
function sourceOf(notice) {
    const named = value => String(value ?? "").toLowerCase();
    return named(notice.app) === SLACK || named(notice.entry) === SLACK ? "slack" : "desktop";
}

// Whether a notice is one of Lately's: not the shell's own for something
// For You lists. One forgotten is gone from the history, so it isn't here
// either. A critical one of pi's that never had a card (`held`, as every
// notice is where the machine draws none) and whose session is neither
// here nor to reopen (`lone`, ForYouCells.js's) is Lately's too: nothing
// else lists it, and what waits on Joel always has a row (Y2YBTS,
// 2026-12-14). With a card, the card is where it's read, as before.
function ours(notice, lone) {
    if (notice === null || typeof notice !== "object") {
        return false;
    }
    if (!LISTED.includes(notice.app)) {
        return true;
    }
    return notice.app === "pi" && notice.urgency === "critical" && notice.held === true
        && notice.read !== true && typeof lone === "function" && lone(notice);
}

// How a Slack message or a piece of mail was done with, as its daemon says
// it, { how, at }, or null while it still wants Joel.
function doneOf(thing) {
    const ended = thing?.done;
    return ended !== null && typeof ended === "object" && typeof ended.how === "string"
        ? ended : null;
}

// The unread notices of each source, as { slack, desktop }, newest first
// as Notices' history holds them. A source in `answering`, one whose own
// piece says what's done with by itself, holds none: Slack's notices
// stand for Slack's row only while its daemon doesn't answer, away or not
// there, never because it has nothing unread, since what Joel read in
// Slack mustn't come back as notices (Y2YBTS, 2026-11-08).
// Read in one pass, each notice's source asked once: it runs at every
// line the notices daemon sends, over all it keeps. `lone` says whether a
// notice of pi's has no session to stand under (ours).
function held(notices, answering, lone) {
    const answered = answering ?? [];
    const holding = { slack: [], desktop: [] };
    for (const notice of notices ?? []) {
        if (ours(notice, lone) && notice.read !== true) {
            const source = sourceOf(notice);
            if (!answered.includes(source)) {
                holding[source].push(notice);
            }
        }
    }
    return holding;
}

// Whether any notice missed (Notices.qml's waiting) lays the calm letter
// that says one came where no card is drawn (pieces/Waiting.qml): one
// Desktop lists that isn't critical, since a critical one is For You's
// letter. The shell's own for what For You lists and Slack's while its
// daemon answers (`answering`) lay none, as Desktop lists none of them:
// a to-do's notice is that to-do's letter already, and a post he asked
// to be only counted isn't post for him, so every letter leads to a row.
// None lies under Do Not Disturb (`quiet`), where the moon stands for
// what's held.
function calm(missed, answering, quiet) {
    const answered = answering ?? [];
    return quiet !== true && (missed ?? []).some(notice => notice.urgency !== "critical"
        && !LISTED.includes(notice.app) && !answered.includes(sourceOf(notice)));
}

// The journal's line of a Show Them that ended `waited` notices' waiting,
// the margin's act or its chord (Notices.qml's shown): how many, and that
// none was read, so no reader of the journal takes it for a marking made
// with no key of his. "" where none waited, since it ended nothing.
function shownSaid(waited) {
    return waited > 0 ? `Now: waiting notices ended by Show Them, none read: ${waited}` : "";
}

// What Now's rows say of the notices each source holds (`held`): each
// one's id, when it came and who sent it, in their order, which is all
// they read of one. A string, so a binding on it runs again only when it
// differs: the lists themselves are new at every line the notices daemon
// sends, and Now's rows, read from them, were made again inside each,
// 26 to 61 ms of Joel's openings (2026-12-05).
function heldSaid(holding) {
    return SOURCES.map(source => (holding?.[source] ?? [])
        .map(notice => `${notice.id} ${notice.at} ${notice.app}`).join("\u241f"))
        .join("\u241e");
}

// The notices as For You holds them while the launcher is open, since
// `since`, when it opened (Infinity while it's closed): one Joel read
// since is unread still, so Desktop holds still while he looks at it
// (VKCF3Z, 2026-11-08) and u brings back what d did there. One withdrawn
// goes at once, since Joel never read it (Y2YBTS, 2026-11-08). With none
// read since, it's the list it was given and no new one: `since` moves at
// every opening and every shut, and a new list each time ran all that
// reads it again, the notices joined to their cells among it, 5 and 6 ms
// of the longest stall of each of his first three openings on a shell
// (2026-12-10), with no notice changed.
function holdingStill(notices, since) {
    const all = notices ?? [];
    const still = notice => notice.read === true && readHow(notice) === "read"
        && when(notice.readAt) >= since;
    return all.some(still)
        ? all.map(notice => still(notice) ? Object.assign({}, notice, { read: false }) : notice)
        : all;
}

// The rows Lately shows, { source, count, weight }, a source holding
// nothing left out, as Now's own pieces go once none want him. They stand
// by the heaviest each holds, as `weigh(thing, source)` (ForYou.js's)
// weighs it, so Lately orders as the rest of For You does, and those
// alike in the sources' order (VKCF3Z, 2026-11-08).
function bands(holding, weigh) {
    const rows = SOURCES.filter(source => holding[source].length > 0)
        .map(source => ({ source, count: holding[source].length,
            weight: Math.max(...holding[source].map(thing => weigh(thing, source))) }));
    return Order.sorted(rows, Order.larger(row => row.weight));
}

// Who a source's things are from, newest first, each once, as its row's
// note names them (VKCF3Z, 2026-11-08): `nameOf(thing)` says who, and one
// who says nothing is left out.
function members(things, nameOf) {
    const named = [];
    for (const thing of things) {
        const name = String(nameOf(thing) ?? "");
        if (name !== "" && !named.includes(name)) {
            named.push(name);
        }
    }
    return named;
}

// How a notice read was done with: withdrawn, by its sender or the shell;
// read elsewhere, as one of Slack's whose message was read in Slack
// (Notices.qml's readHow), "read in Slack 14:02" (VKCF3Z, 2026-11-09);
// read, here, when the history says when; or read before it kept when.
function readHow(notice) {
    if (notice.withdrawn === true || notice.left === "withdrawn") {
        return "withdrawn";
    }
    if (typeof notice.readHow === "string" && notice.readHow !== "") {
        return notice.readHow;
    }
    return when(notice.readAt) === null ? "earlier" : "read";
}

// The mail and Slack messages done with, for History, each { title, how,
// at, source, of }, newest first: `of` is what it was, `how` its source's
// word for how it went, worded by `say` ({ mail, slack }, words.json's,
// each keyed by the source's own id for it), or as the source said it
// where `say` has no word. `given` is { messages, finished }: the
// messages Slack's daemon holds or null while it can't say, and the mail
// done with (Google's). The notices done with are the notices daemon's
// to say (row.rs's notices-history), of the sources pastSources names.
function done(given, say) {
    const worded = (words, how) => words?.[how] ?? how;
    const messages = Array.isArray(given.messages) ? given.messages : null;
    const mail = (Array.isArray(given.finished) ? given.finished : [])
        .filter(one => doneOf(one) !== null)
        .map(one => ({ title: String(one.subject ?? ""), how: worded(say.mail, one.done.how),
            at: when(one.done.at), source: "mail", of: one }));
    const slack = (messages ?? []).filter(one => doneOf(one) !== null)
        .map(one => ({ title: String(one.who ?? ""), how: worded(say.slack, one.done.how),
            at: when(one.done.at), source: "slack", of: one }));
    return Order.sorted(mail.concat(slack), Order.stream(one => one.at));
}

// Whose notices History holds, of those the notices daemon keeps there:
// the desktop's always, and Slack's only while Slack's daemon can't say
// what's read (`messages` null), since while it answers, its read
// messages are Slack's history and its notices aren't, so none is told
// twice.
function pastSources(messages) {
    return Array.isArray(messages) ? ["desktop"] : ["desktop", "slack"];
}

// How many notices History keeps of `sources`, as the notices daemon
// counts them by source beside its rows (summary:notices-history), so
// what's past the page it serves is counted too; none while it hasn't
// said.
function pastCount(summary, sources) {
    const by = summary?.sources ?? {};
    return sources.reduce((count, source) => count
        + (Number.isFinite(by[source]) ? by[source] : 0), 0);
}
