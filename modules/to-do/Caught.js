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

// A repository as GitHub names one, owner and name, and nothing else, so
// what's opened and drawn is only ever a change's own page.
const REPOSITORY = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\/[A-Za-z0-9._-]{1,100}$/u;

// A time as the receptors write one, in milliseconds since the epoch, or
// null for one that isn't.
function when(since) {
    const at = typeof since === "string" ? Date.parse(since) : Number.NaN;
    return Number.isFinite(at) ? at : null;
}

// Whether a record is a change a receptor caught: a kind it names, a
// repository as GitHub names one, a whole number past nought and a time.
function isChange(one) {
    return one !== null && typeof one === "object" && CHANGES.includes(one.item)
        && typeof one.repo === "string" && REPOSITORY.test(one.repo)
        && Number.isInteger(one.number) && one.number > 0 && when(one.since) !== null;
}

// The changes, newest first, each once: { repo, number, reasons, since,
// cell }, `reasons` the items' kinds in the order CHANGES has them,
// `since` the newest catch's and `cell` the first named, or null. A
// record that isn't a change is left out.
function changes(records) {
    const byChange = {};
    for (const one of (Array.isArray(records) ? records : []).filter(isChange)) {
        const key = `${one.repo}#${one.number}`;
        const had = byChange[key] ?? { repo: one.repo, number: one.number, reasons: [],
            since: null, cell: null };
        const at = when(one.since);
        byChange[key] = {
            repo: had.repo,
            number: had.number,
            reasons: CHANGES.filter(kind => had.reasons.includes(kind) || kind === one.item),
            since: had.since === null || at > had.since ? at : had.since,
            cell: had.cell ?? (typeof one.cell === "string" && one.cell !== "" ? one.cell : null)
        };
    }
    return Object.keys(byChange).map(key => byChange[key])
        .sort((one, other) => other.since - one.since);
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
