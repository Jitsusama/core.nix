// What a session said came of Joel's answers to it (the agents daemon's receipts, by the
// talk each answer named), laid over what the node said of putting them, and the journal's
// line for each that turned: TalkAnswers.js keeps the answers these read, and Agents.qml's
// receiptsHeard lays them. tests/talk-answers.qml holds it to its cases in Qt's own engine.
.pragma library

// How much of a session's own why the journal keeps: its words, of any length.
const WHY_KEPT = 120;
// What the journal says the node had said of an answer, by the stage it stood at.
const NODE_SAID = { sent: "hadn't yet said it put", unheard: "never said it put",
    failed: "said it hadn't put", answered: "said it put" };

// Each run of space in a session's why, a line end among them: said on one line.
const GAPS = /\s+/gu;

// The why a session gave for taking nothing of the answer that named `talk`, by that talk's
// receipt among `receipts`, on one line and whole: "" where it gave none, or one that is
// no text, which the agents daemon serves as none (its receipts.rs).
function gaveOf(receipts, talk) {
    const gave = (receipts ?? []).find(heard => heard?.id === talk)?.why;
    return typeof gave === "string" ? gave.replace(GAPS, " ").trim() : "";
}

// A session's answers (`list`) once it has said what came of them (`receipts`, the agents
// daemon's `{ id, stage, why }`, by the talk each answer named): one it took nothing of is
// not delivered, with the why its session gave (`gave`, gaveOf's) and, where it gave none,
// `why`, the launcher's own words: his Talk read the launcher's alone, and what the session
// said went to the journal, so a press it turned back told him nothing of why (VV0WMB,
// 2026-12-17). Not delivered whatever the node said of putting it, since the node says an answer
// is put as its steer is written and its session reads it after, taking nothing of one to
// an ask it has raised again or lowered by then. Let go already, so its words are never
// given back to answer what it asks since. One it took reads answered, whatever the node
// said of putting it, sent still, unheard or not put, since its session has it: left not
// known to have arrived, it let a second Return go to an ask already answered once
// SENT_STANDS_MS passed, and read by which word came first, one the node said it hadn't
// put stayed not delivered (#9277's round). `list` itself where none of them turns.
function receipted(list, receipts, why) {
    const stageOf = one => (one.talk === undefined ? undefined
        : (receipts ?? []).find(each => each?.id === one.talk)?.stage);
    const untaken = one => stageOf(one) === "failed" && one.untaken !== true;
    const taken = one => stageOf(one) === "taken" && one.untaken !== true
        && one.stage !== "answered";
    if (!(list ?? []).some(one => untaken(one) || taken(one))) {
        return list;
    }
    return list.map(one => {
        if (untaken(one)) {
            const gave = gaveOf(receipts, one.talk);
            return Object.assign({}, one, { stage: "failed", why: gave || String(why ?? ""),
                gave, letGo: true, untaken: true });
        }
        return taken(one) ? Object.assign({}, one, { stage: "answered", why: "", taken: true })
            : one;
    });
}

// The answers of `now` its session took nothing of that `before` didn't say so of: the
// `want` each was to, the why its session gave (`gave`, "" for none) and whether the node
// had spoken of it by then (`late`). One the node hasn't spoken of is told to whoever gave
// it as the node does (TalkAnswers.js's laid); one it had is heard by nobody but this, and
// its row read answered on (F31DTY's read of 2026-12-17).
function turnedBack(before, now) {
    return (now ?? []).map((one, at) => ({ one, was: (before ?? [])[at] }))
        .filter(each => each.one.untaken === true && each.was?.untaken !== true)
        .map(each => ({ want: String(each.one.want ?? ""), gave: String(each.one.gave ?? ""),
            late: (each.was?.stage ?? "sent") !== "sent" }));
}

// The answers receipted turned, `now` against `before`, of the session at `to`: the talk
// each named, the journal's `line` for it, and the words to take `back` from his field.
// The line says what the node had said of it by then and, of one it took nothing of, the
// session's own why, by that talk's receipt among `receipts`, cut to WHY_KEPT letters.
// The words are those of one the node said it hadn't put, given back to his field then,
// which its session took: left there, they'd answer what it asks next (#9285's round).
function turned(before, now, receipts, to) {
    const lineOf = (one, was) => {
        const node = NODE_SAID[was];
        if (one.untaken !== true) {
            return `launcher: ${to} took the answer ${one.talk}, which the node ${node}: its`
                + " Talk says answered";
        }
        const gave = String((receipts ?? []).find(heard => heard?.id === one.talk)?.why ?? "");
        return `launcher: ${to} took nothing of the answer ${one.talk}, which the node ${node}`
            + `, saying ${JSON.stringify(gave.slice(0, WHY_KEPT))}: its Talk says it wasn't`
            + " delivered";
    };
    const backOf = (one, was) => (one.untaken !== true && was === "failed"
        && one.beside === undefined ? String(one.typed ?? one.words) : "");
    return (now ?? []).map((one, at) => ({ one, was: (before ?? [])[at] }))
        .filter(each => each.one !== each.was)
        .map(each => ({ one: each.one, was: each.was?.stage ?? "" }))
        .map(each => ({ talk: each.one.talk, line: lineOf(each.one, each.was),
            back: backOf(each.one, each.was) }));
}

// Whether the agents daemon's `reply` to an answer says the daemon kept it: the node wouldn't
// hand it its session, whose machine is out of reach or which nothing goes by just then, so
// the daemon owes it and hands it on until the node takes it (the daemon's unreached.rs).
// It's neither put nor refused, so nothing a steer's answer says is said of it.
function kept(reply) {
    return reply?.kept !== undefined && reply?.error === undefined;
}
