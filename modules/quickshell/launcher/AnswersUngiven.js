// An answer of his that was let go with no ask left to bear it, as the
// agents daemon serves it beside the wants (kind `answer-ungiven`, with no
// `row`): what For You's row of it says, whose it was, what was asked, what
// he answered and why it reached nobody, what came of his clearing it, and
// the shell's own count of those shown and cleared (VV0WMB's ruling of
// 2026-12-17, the names 5Z70LF's, the sentences Y2YBTS's). It asks nothing
// of him: Now.qml lists each under To Read, in no count and with no bell,
// and it leaves by his clearing alone. Apart from the launcher, so
// tests/answers-ungiven.qml holds it in Qt's own engine.
.pragma library

// The kind the daemon serves one as, which Agents.qml names in its watch.
const KIND = "answer-ungiven";

// The most letters of his own words a row's side says back to him, as a
// letter says them (Letters.js's OWN_SAID).
const OWN_SAID = 60;

// Every run of blanks, a line's end among them, which a row says as one
// space.
const BLANKS = /\s+/gu;

// Words on one line.
function oneLine(words) {
    return String(words ?? "").replace(BLANKS, " ").trim();
}

// A phrase of the vocabulary's, its blanks filled, each as it stands.
function filled(words, blanks) {
    let said = String(words ?? "");
    for (const key of Object.keys(blanks)) {
        said = said.replace(`{${key}}`, () => String(blanks[key]));
    }
    return said;
}

// Whether a record is one of them as ruled: of the kind, keyed, and saying
// when he answered. One of another shape is not the record, and makes no
// row.
function ruled(record) {
    return record?.kind === KIND && typeof record.key === "string" && record.key !== ""
        && Number.isFinite(record.answeredAt);
}

// Those the daemon's records `held` hold, by key, the longest let go first
// and those alike by their keys, so the list reads the same however the
// records came.
function listed(held) {
    const all = held ?? {};
    return Object.keys(all).map(key => all[key]).filter(ruled).sort((one, other) =>
        Number(one.letGoAt ?? 0) - Number(other.letGoAt ?? 0)
            || (one.key < other.key ? -1 : Number(one.key > other.key)));
}

// His own words as a row's side says them: whole on one line where they
// fit, else cut at a whole word and ended on an ellipsis.
function cut(words) {
    const all = oneLine(words);
    if (all.length <= OWN_SAID) {
        return all;
    }
    const ends = all.lastIndexOf(" ", OWN_SAID);
    return `${all.slice(0, ends > 0 ? ends : OWN_SAID)}\u2026`;
}

// The words the daemon's mark of a record, `answerRefusedBy`, says of an answer that
// surely reached nobody (the agents daemon's five, 2026-12-17).
const REACHED_NOBODY = ["reworded", "aged", "raised", "ended", "node"];

// Whether a record's answer may have gone, by its mark and never by its why's
// sentence: a record bearing none reached nobody, as each did before the mark; one
// whose mark says any word but those five, the daemon's `sent` or one this
// shell doesn't know, may have arrived, since saying so is true of both and saying it
// reached nobody is not.
function mayHaveGone(record) {
    const by = record?.answerRefusedBy;
    return by !== undefined && by !== null && REACHED_NOBODY.indexOf(by) < 0;
}

// What a record tells, read once: its `key`; the session's `address`, in
// capitals; `name`, its ask's title, else the address; what was `asked` on
// one line, "" where that is only its title; the ask `whole`; his answer
// as its `label` or his own `words`, each "" where the daemon holds it no
// more; when he `answered` and when it was `letGo`; `why` it reached
// nobody, the daemon's line; and whether it `mayHaveGone`.
function told(record) {
    const ask = record?.ask ?? {};
    const address = String(record?.address ?? ask.address ?? "").toUpperCase();
    const name = oneLine(ask.title) || address;
    const asked = oneLine(ask.said || ask.asked);
    const text = part => (typeof part === "string" ? part.trim() : "");
    return {
        key: String(record?.key ?? ""),
        address,
        name,
        asked: asked === name ? "" : asked,
        whole: text(ask.whole),
        label: oneLine(text(record?.answerLabel)),
        words: text(record?.answerWords),
        answered: Number.isFinite(record?.answeredAt) ? record.answeredAt : null,
        letGo: Number.isFinite(record?.letGoAt) ? record.letGoAt : null,
        why: oneLine(record?.answerRefused),
        mayHaveGone: mayHaveGone(record)
    };
}

// What a record is called in its drawer's eyebrow: an answer that reached
// nobody, or one that may not have arrived.
function kindOf(one, said) {
    return String((one.mayHaveGone ? said.kindMay : said.kind) ?? "");
}

// A row's side: what he answered, the choice by its label or his own words
// cut short, and that it reached nobody, or may not have arrived; where the
// daemon holds neither, when he answered. `clock` says a time as For You
// says one.
function sideOf(one, said, clock) {
    const answer = one.label || cut(one.words);
    if (answer === "") {
        return filled(one.mayHaveGone ? said.sideWhenMay : said.sideWhen,
            { clock: clock(one.answered) });
    }
    return filled(one.mayHaveGone ? said.sideMay : said.side, { answer });
}

// What a row's drawer says of his answer: its label, or his words whole,
// and where the daemon holds neither, when he gave it and that its words
// are held no more.
function answerOf(one, said, clock) {
    return one.label || one.words || filled(said.wordsGone, { clock: clock(one.answered) });
}

// The facts of a row's drawer, each `{ id, value }` by the name For You's
// vocabulary gives it: his answer, when he answered, why it reached nobody,
// under the heading of one that may not have arrived where it may not, and
// when it was let go; one saying nothing is left out.
function factsOf(one, said, clock) {
    const at = when => (when === null ? "" : clock(when));
    return [
        { id: "answeredBefore", value: answerOf(one, said, clock) },
        { id: "ungiven:answered", value: at(one.answered) },
        { id: one.mayHaveGone ? "ungiven:whyMay" : "ungiven:why", value: one.why },
        { id: "ungiven:letGo", value: at(one.letGo) }
    ].filter(fact => fact.value !== "");
}

// What came of asking the daemon to clear `sent` keys, from its `reply`:
// `how` it went, `cleared` where it read every one, `fewer` where it read
// fewer, so the row stays, `refused` where it said why not (`why`, its
// message whole) and `unasked` where no daemon was there to ask; and how
// many it `read`, never more than were sent.
function came(reply, sent) {
    if (reply === null || reply === undefined) {
        return { how: "unasked", read: 0, sent, why: "" };
    }
    const why = String(reply.error?.message ?? "");
    if (reply.error !== undefined && why !== "") {
        return { how: "refused", read: 0, sent, why };
    }
    const said = Number(reply.read);
    const read = Number.isFinite(said) && said > 0 ? Math.min(Math.floor(said), sent) : 0;
    return { how: read >= sent ? "cleared" : "fewer", read, sent, why: "" };
}

// What the foot says of a clear once the daemon answered: nothing where it
// cleared, the row leaving; else that the row stays and why, the machine
// first and ending on a way. None of them says a word of his answer.
function footOf(result, said) {
    if (result.how === "cleared") {
        return "";
    }
    if (result.how === "refused") {
        return filled(said.refused, { why: result.why });
    }
    return String((result.how === "unasked" ? said.unasked : said.notCleared) ?? "");
}

// What a telling of the record's own watch means for the one journal line of
// that watch refused, as a daemon from before the record refuses it: the watch
// is sent again at each opening and shutting of the launcher, so its refusal
// is said at the first after a hello and not again until the next hello, a
// daemon's start or the shell's own joining it anew. Gives whether it has been
// `said` since the last hello, given whether it had (`before`), and `why` to
// say now: the daemon's message whole, its code where it gives none, or null
// where nothing is to be said.
function refusedOnce(answer, before) {
    if (answer?.id === "hello") {
        return { said: false, why: null };
    }
    const error = answer?.id === "all" ? answer.error : undefined;
    if (before || error === undefined || error === null) {
        return { said: before, why: null };
    }
    return { said: true, why: String(error.message || error.code || "") };
}

// The shell's own count since it began: how many it has `shown` as a row,
// each key once however often its row is made, and how many he `cleared`,
// as the daemon counted them read.
function counting() {
    return { shown: 0, cleared: 0, seen: {} };
}

// The count once the rows of `keys` are made: the same count where each
// was shown before, so its reader knows nothing moved.
function shownTo(count, keys) {
    const fresh = keys.filter((key, at) => count.seen[key] !== true && keys.indexOf(key) === at);
    if (fresh.length === 0) {
        return count;
    }
    const seen = Object.assign({}, count.seen);
    for (const key of fresh) {
        seen[key] = true;
    }
    return { shown: count.shown + fresh.length, cleared: count.cleared, seen };
}

// The count once the daemon read `read` of them cleared by him: the same
// count where it read none.
function clearedBy(count, read) {
    return read > 0 ? { shown: count.shown, cleared: count.cleared + read, seen: count.seen }
        : count;
}
