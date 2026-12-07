// What the receptors caught and still keep, as For You's rows read it
// (Caught.qml): each change a review is asked of Joel on, or a Slack
// message waiting on him links to, one row however many sources caught
// it, worded from its repository, number and reason alone, since a
// receptor keeps no title (mycelium's PROTOCOL.md). Worked out here, apart
// from the launcher, so tests/caught-rows.qml holds it in Qt's own engine.
.pragma library

// The receptors' items that name a change, by the source that caught
// them. A call's names only its calendar event, which opens nothing and
// names nothing he could read, so it's none of these.
const CHANGES = ["review", "slack-link"];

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

// Whether a record is a change a receptor caught: a kind it names, a
// repository as the receptors name one, a whole number past nought that
// prints as its digits, and a time.
function isChange(one) {
    return one !== null && typeof one === "object" && CHANGES.includes(one.item)
        && isRepository(one.repo) && Number.isSafeInteger(one.number) && one.number > 0
        && when(one.since) !== null;
}

// A record's cell, or null where it names none a cell could be.
function cellOf(one) {
    return typeof one.cell === "string" && CELL.test(one.cell) ? one.cell : null;
}

// The changes, each once, the longest waiting first: { key, repo, number,
// reasons, since, cell }. GitHub reads a repository whatever its case, so
// `key` is its name folded, and `repo` is spelt as it was first caught.
// `reasons` are the items' kinds in the order CHANGES has them, `since`
// the first catch's, since For You weighs a thing by how long it has
// waited, and `cell` the first named, or null. A record that isn't a
// change is left out. Alike in time they go by key, so they keep their
// places from one revision to the next.
function changes(records) {
    const byChange = {};
    for (const one of (Array.isArray(records) ? records : []).filter(isChange)) {
        const key = `${one.repo.toLowerCase()}#${one.number}`;
        const had = byChange[key] ?? { key, repo: one.repo, number: one.number, reasons: [],
            since: null, cell: null };
        const at = when(one.since);
        byChange[key] = {
            key,
            repo: had.repo,
            number: had.number,
            reasons: CHANGES.filter(kind => had.reasons.includes(kind) || kind === one.item),
            since: had.since === null || at < had.since ? at : had.since,
            cell: had.cell ?? cellOf(one)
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

// A change's page, which Return opens.
function link(change) {
    return `https://github.com/${change.repo}/pull/${change.number}`;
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
