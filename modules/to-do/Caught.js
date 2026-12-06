// What the receptors caught and still keep, as For You's rows read it
// (Caught.qml): each change a review is asked of Joel on, on GitHub or
// on the host the reviews receptor reads, or a Slack message waiting on
// him links to, one row however many sources caught it, worded from its
// repository, number and reason alone, since a receptor keeps no title
// and no host (mycelium's PROTOCOL.md). Worked out here, apart
// from the launcher, so tests/caught-rows.qml holds it in Qt's own engine.
.pragma library

// The receptors' items that name a change, by the source that caught
// them. A call's names only its calendar event, which opens nothing and
// names nothing he could read, so it's none of these.
const CHANGES = ["review", "slack-link"];

// A review asked on the host the reviews receptor reads, as the daemon
// tells one: in a word of its own, so a reader from before that host
// takes it for nothing, where `review` it would take for GitHub's.
const ELSEWHERE = "review-elsewhere";

// The word each source's change is told in. A record is a change only
// where its source is one of these and its word is that source's, so a
// source not known here opens nothing, and never GitHub by default.
const TOLD = new Map([["github", "review"], ["slack", "slack-link"], ["reviews", ELSEWHERE]]);

// An owner or a repository's name as the receptors take one
// (receptor-say's `named`): its letters, digits, dashes, underscores and
// dots, at most 100, not opening with a dash and not dots alone, so
// neither half can climb out of a change's own page.
const NAME = /^[A-Za-z0-9._-]{1,100}$/u;
const NOT_DOTS = /[^.]/u;

// A cell as the node names one, so what's drawn beside a row is a name
// and never a line of its own or a part of the side.
const CELL = /^[A-Za-z0-9_-]{1,64}$/u;

// A time as the receptors write one, RFC 3339, read only in that shape,
// since Qt's Date.parse tries forty other forms of any other string.
const STAMPED = /^\d{4}-\d{2}-\d{2}T/u;

// Where a change opens that isn't GitHub's, as the daemon holds what
// its machine said (caught.rs's `place`): https, a host's name and
// nothing after it, so a link is that, a repository and a number.
const PLACE = /^https:\/\/[a-z0-9](?:[a-z0-9.-]{0,251}[a-z0-9])?$/u;

function isName(word) {
    return NAME.test(word) && !word.startsWith("-") && NOT_DOTS.test(word);
}

// A repository as owner and name, each named, and nothing else.
function isRepository(repo) {
    const halves = typeof repo === "string" ? repo.split("/") : [];
    return halves.length === 2 && halves.every(isName);
}

// A time in milliseconds since the epoch, from a number or a time as the
// receptors write one, as ForYou.js's `when` reads either, or null.
function when(since) {
    if (typeof since === "number") {
        return Number.isFinite(since) ? since : null;
    }
    const at = typeof since === "string" && STAMPED.test(since) ? Date.parse(since) : Number.NaN;
    return Number.isFinite(at) ? at : null;
}

// Whether a record's word is its source's own, of a source known here.
function isTold(one) {
    return TOLD.has(one.source) && TOLD.get(one.source) === one.item;
}

// Where a record's change opens: null for GitHub, the place its record
// says for the reviews receptor's, and undefined where that says none,
// or what is no place. Only the reviews receptor's record is asked
// where, so no other source's can send a row anywhere but GitHub.
function placeOf(one) {
    if (one.item !== ELSEWHERE) {
        return null;
    }
    return typeof one.at === "string" && PLACE.test(one.at) ? one.at : undefined;
}

// How a record's change was caught, as CHANGES names it: a review asked
// is that on whichever host.
function kindOf(one) {
    return one.item === ELSEWHERE ? "review" : one.item;
}

// Whether a record is a change a receptor caught: a source known here
// telling it in its own word, a repository as the receptors name one, a
// whole number past nought that prints as its digits, a time, and, of
// the reviews receptor's, a place it opens at, since one with none has
// no page to open.
function isChange(one) {
    return one !== null && typeof one === "object" && isTold(one)
        && isRepository(one.repo) && Number.isSafeInteger(one.number) && one.number > 0
        && when(one.since) !== null && placeOf(one) !== undefined;
}

// A record's cell, or null where it names none a cell could be.
function cellOf(one) {
    return typeof one.cell === "string" && CELL.test(one.cell) ? one.cell : null;
}

// The changes, each once, the longest waiting first: { key, repo, number,
// reasons, since, cell, at }. GitHub reads a repository whatever its case, so
// `key` is its name folded, and `repo` is spelt as it was first caught.
// `at` is where it opens when that isn't GitHub, and null when it is; a
// change elsewhere is keyed by its place too, so one named as a change
// of GitHub's is never the same row.
// `reasons` are the items' kinds in the order CHANGES has them, `since`
// the first catch's, since For You weighs a thing by how long it has
// waited, and `cell` the first named, or null. A record that isn't a
// change is left out. Alike in time they go by key, so they keep their
// places from one revision to the next.
function changes(records) {
    const byChange = {};
    for (const one of (Array.isArray(records) ? records : []).filter(isChange)) {
        const at = placeOf(one);
        const folded = `${one.repo.toLowerCase()}#${one.number}`;
        const key = at === null ? folded : `${at}/${folded}`;
        const had = byChange[key] ?? { key, repo: one.repo, number: one.number, reasons: [],
            since: null, cell: null, at };
        const first = when(one.since);
        byChange[key] = {
            key,
            repo: had.repo,
            number: had.number,
            reasons: CHANGES.filter(kind => had.reasons.includes(kind) || kind === kindOf(one)),
            since: had.since === null || first < had.since ? first : had.since,
            cell: had.cell ?? cellOf(one),
            at
        };
    }
    return Object.keys(byChange).map(key => byChange[key]).sort(earlier);
}

function earlier(one, other) {
    if (one.since !== other.since) {
        return one.since - other.since;
    }
    return one.key < other.key ? -1 : 1;
}

// How a change's row is named, by its words' state: a review asked by its
// own, and one only linked in Slack otherwise, since nothing asked him to
// review it.
function asked(change) {
    return change.reasons.includes("review") ? "review" : "slack-link";
}

// A change's page, which Return opens: GitHub's, or the one at its place.
function link(change) {
    return `${change.at ?? "https://github.com"}/${change.repo}/pull/${change.number}`;
}

// A change as its row names it, "owner/name#12".
function named(change) {
    return `${change.repo}#${change.number}`;
}

// Fills a phrase's {name} parts from `parts`, as ForYou.js's filled does,
// leaving any it isn't given.
function filled(phrase, parts) {
    return Object.keys(parts).reduce((words, name) =>
        words.split(`{${name}}`).join(String(parts[name])), String(phrase ?? ""));
}

// What a row says at its side, from the launcher's words (`said`): how it
// was caught, each reason in CHANGES' order, then which cell has it, or
// that none does yet, since the node can't yet say which cell it fed.
function side(change, said) {
    const how = change.reasons.map(kind => said[kind] ?? kind).join(", ");
    const cell = change.cell === null
        ? said.noCell ?? "" : filled(said.cell, { cell: change.cell });
    return [how, cell].filter(part => part !== "").join(" \u00b7 ");
}
