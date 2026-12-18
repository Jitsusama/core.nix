// An answer of his that the agents daemon kept and gave to the same ask once
// its session raised it again, as the daemon serves it beside the wants (kind
// `answer-passed`, with no `row`): what History's row of it says, whose ask it
// was, what he answered, when he answered and when it was used, and, where
// the record says an earlier giving of that answer was taken with no word that
// its session read it, that the act may have run twice (VV0WMB's ruling that
// a kept yes passes the same-worded ask raised anew, and that he can see it
// after; the record's names 3XUXT3's, the sentences Y2YBTS's). It asks
// nothing of him: Now.qml lists each in History, where nothing counts it as
// needing him, rings for it or clears it. Apart from the launcher, so
// modules/quickshell/tests/answers-passed.qml holds it in Qt's own engine.
.pragma library

// The kind the daemon serves one as, which Agents.qml names in its watch.
const KIND = "answer-passed";

// Every run of blanks, a line's end among them, which a row says as one
// space.
const BLANKS = /\s+/gu;

// How many digits a clock's seconds are said in.
const DIGITS = 2;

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

// Whether a record is one of them as its names were agreed: of the kind,
// keyed, and saying both when he answered and when his answer was used. One
// of another shape is not the record, and makes no row.
function ruled(record) {
    return record?.kind === KIND && typeof record.key === "string" && record.key !== ""
        && Number.isFinite(record.answeredAt) && Number.isFinite(record.passedAt);
}

// Those the daemon's records `held` hold, by key, the latest used first, as
// History reads, and those alike by their keys, so the list reads the same
// however the records came.
function listed(held) {
    const all = held ?? {};
    return Object.keys(all).map(key => all[key]).filter(ruled).sort((one, other) =>
        other.passedAt - one.passedAt
            || (one.key < other.key ? -1 : Number(one.key > other.key)));
}

// What a record tells, read once: its `key`; the session's `address`, in
// capitals; `name`, its ask's title, else the address; what was `asked` on
// one line, "" where that is only its title; the ask `whole`; his answer's
// `label`, "" where the record bears none; when he `answered` and when his
// answer was `used`; and whether the act may have run `twice`, only where
// the record says so outright.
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
        answered: Number.isFinite(record?.answeredAt) ? record.answeredAt : null,
        used: Number.isFinite(record?.passedAt) ? record.passedAt : null,
        twice: record?.handedAgain === true
    };
}

// A row's side, what he must not lose first, since a side too long gives way
// whole from its end: that the act may have run twice, where it may, then
// when his answer was used, then what he answered and when. `clock` says a
// time as For You says one.
function sideOf(one, said, clock) {
    const labelled = one.twice ? said.sideTwice : said.side;
    const unlabelled = one.twice ? said.sideTwiceWhen : said.sideWhen;
    return filled(one.label === "" ? unlabelled : labelled, { used: clock(one.used),
        answer: one.label, answered: clock(one.answered) });
}

// A moment's seconds as a clock says them after its minutes, ":07". A zone
// moves no moment's seconds, so it reads the same wherever it is read.
function seconds(at) {
    return `:${String(new Date(at).getSeconds()).padStart(DIGITS, "0")}`;
}

// The facts of a row's drawer, each `{ id, value }` by the name For You's
// vocabulary gives it: his answer, when he answered and when it was used,
// each to its second, since an answer and its use can stand in one minute,
// why it was used, and where the act may have run twice, why it may; one
// saying nothing is left out. `second` says a time as For You says one,
// with its seconds.
function factsOf(one, said, second) {
    const at = when => (when === null ? "" : second(when));
    return [
        { id: "answeredBefore", value: one.label },
        { id: "ungiven:answered", value: at(one.answered) },
        { id: "passed:used", value: at(one.used) },
        { id: "passed:why", value: String(said.why ?? "") },
        { id: "passed:twice", value: one.twice ? String(said.twice ?? "") : "" }
    ].filter(fact => fact.value !== "");
}

// Those of `records` whose act may have run twice, which the journal counts
// beside how many there are.
function twice(records) {
    return (records ?? []).filter(one => one?.handedAgain === true);
}
