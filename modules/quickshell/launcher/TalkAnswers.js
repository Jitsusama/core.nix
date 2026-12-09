// Talk to It on a session that asks Joel something (Agents.qml's talked): what it asks shows
// in full as the talk's first exchange, and his Return answers it, rather than going to an
// inbox the session doesn't read while it asks (Joel, 13:15 on 2026-11-24, of a cell asking
// him from the realm's map: "talking to the agent is worse than talking to the void via that
// interface. no feedback at all"). His answer then reads sent, answered once the node has put
// it in the session's inbox, working while the session works on, or why it never went.
// tests/talk-answers.qml holds it to its cases in Qt's own engine.
.pragma library

.import "../TalkLine.js" as Said
.import "Raised.js" as Raised

// How long an answer still shows once its session asks nothing, a quarter hour, so a Talk
// opened later doesn't lead with an answer long done; and how many are kept for a session.
const SHOWN_AFTER_MS = 900000;
const KEPT = 3;
// How long an answer may stand sent, or not known to have arrived, before a second Return is
// let go again: the agents daemon gives the node 5 seconds (acts.rs's PATIENCE), each answer
// on a thread of its own (main.rs's slow), so one still sent after this never heard back, and
// shouldn't hold every later answer; one not known may have gone, so it holds as long.
const SENT_STANDS_MS = 30000;
// How much of a session's own why the journal keeps: its words, of any length.
const WHY_KEPT = 120;
// What the journal says the node had said of an answer, by the stage it stood at.
const NODE_SAID = { sent: "hadn't yet said it put", unheard: "never said it put",
    failed: "said it hadn't put", answered: "said it put" };

// What a session asks that Joel's words to it answer: its want's answers as the agents
// daemon serves them (modules/agents/src/wants.rs), while it runs `asking` him. Null for a
// want he can't answer here, one with no choices or no id, or a session not asking, parked
// among them, whose words go as a talk. With them, what the want says as it's read
// (`says`, asksOf's): whoever draws them keeps it, so his Return is held to the ask he was
// shown, which the want's id doesn't tell from the session's next.
function asked(want, asking) {
    const answers = want?.answers ?? null;
    const answerable = answers !== null && typeof answers === "object"
        && typeof answers.want === "string" && answers.want !== ""
        && Array.isArray(answers.choices) && answers.choices.length > 0;
    return asking === true && answerable
        ? Object.assign({}, answers, { says: asksOf(want) }) : null;
}

// What an answer to `answers` (asked's, or a row's) names to the agents daemon: the want's
// id, and the count of its raising where its session says one, which the daemon passes to
// the session, so one to an ask since raised anew under the id is refused there, by the
// session itself, rather than read as his answer to the newer ask.
function naming(answers) {
    const raised = raising(answers);
    return Object.assign({ want: answers.want }, raised === null ? {} : { raised });
}

// The count of the raising `answers` are of, as the harness says one (Raised.js's count);
// null where they say none.
function raising(answers) {
    return Raised.count(answers?.raised);
}

// What a row drew of an ask it read by its id `want` and the count of its raising `raised`
// elsewhere than off the daemon's want, as a look a session raised as its want is read off
// its presence (LookWants.js): as asked gives it, the id and, where it's a count, the count
// and what an ask of that raising says (asksOf's), so his answer is held to the raising he
// was shown as any other's is. With no count, the id alone, held to the want as it stands.
function drawnAt(want, raised) {
    const count = Raised.count(raised);
    return Object.assign({ want }, count === null ? {}
        : { raised: count, says: saysRaised(count) });
}

// What an ask of the raising counted `count` says, the count alone.
function saysRaised(count) {
    return JSON.stringify({ raised: count });
}

// How `text` answers `answers`: the choice it names by its label, else by its value, in any
// case, as `{ value, label }`; else his own words as `{ other, label }` where it takes them;
// null where it takes neither, or nothing was said.
function answerOf(text, answers) {
    const spoken = String(text ?? "").trim();
    if (spoken === "") {
        return null;
    }
    const folded = spoken.toLowerCase();
    const by = field => answers.choices
        .find(one => String(one[field] ?? "").toLowerCase() === folded);
    const named = by("label") ?? by("value");
    if (named) {
        return { value: String(named.value), label: String(named.label ?? named.value) };
    }
    return answers.own === true ? { other: spoken, label: spoken } : null;
}

// `template` with `{key}` put in from `fills`, each as written, a `$` in it included.
function filled(template, fills) {
    return Object.keys(fills).reduce((text, key) => text.split(`{${key}}`).join(fills[key]),
        String(template ?? ""));
}

// What `answers` takes, as one line: its choices' labels in its order, the one it recommends
// first, and whether his own words go too (`words.choices`, else `words.only`).
function takes(answers, words) {
    const choices = answers.choices.map(one => String(one.label ?? one.value)).join(" \u00b7 ");
    return filled(answers.own === true ? words.choices : words.only, { choices });
}

// When `at` was, as a talk's side says it: its clock, after its day where `dayOf` names one,
// as SessionTalks.js's spoken does; nothing for a time it can't read.
function sideOf(at, dayOf) {
    const since = Date.parse(String(at ?? ""));
    if (Number.isNaN(since)) {
        return "";
    }
    const day = typeof dayOf === "function" ? dayOf(since) : "";
    return day === "" ? Said.clockOf(since) : `${day} ${Said.clockOf(since)}`;
}

// The spaces after a whole question.
const SPACE_AFTER = /\s+$/u;

// What a want asks in full, as the agents daemon passes on the harness's whole question
// (wants.rs's `whole`: its paragraphs, list lines and indentation kept), its blank lines
// before and its spaces after let go; "" where it says no more than its short line. Its
// blank lines are let go line by line, not by a pattern: an anchored /^\s*\n/u kept a
// leading newline in one engine the checks run.
function whole(want) {
    const lines = String(want?.whole ?? "").split("\n");
    const first = lines.findIndex(line => line.trim() !== "");
    return first < 0 ? "" : lines.slice(first).join("\n").replace(SPACE_AFTER, "");
}

// What a session's want asks, as the agents daemon serves it, in words that tell one ask
// from another said under the same id: the harness keeps one id, its kind and when that kind
// first stood, for every ask of a kind raised while another stands (its wants.ts), so a
// second look, a gate over a look, or the one beneath once the topmost is answered is said
// under the id of the first. Its line, its whole and the values it offers; undefined for no
// want, which says nothing of what's asked: read as an ask of its own, a second Return while
// the want's record wasn't held was let through (#9138's round). Where its session counts
// each raising (`answers.raised`, the harness's `ask.raised` as wants.rs passes it on), the
// count alone says it: two asks alike in every word are then two, and one the session only
// worded again is the same, which its words told wrongly both ways.
function asksOf(want) {
    if (want === null || want === undefined) {
        return undefined;
    }
    const raised = raising(want.answers);
    if (raised !== null) {
        return saysRaised(raised);
    }
    const choices = Array.isArray(want.answers?.choices) ? want.answers.choices : [];
    return JSON.stringify([String(want.said ?? ""), whole(want),
        choices.map(one => String(one?.value ?? ""))]);
}

// What the session asks, in TalkLine.js's exchange shape, as the talk's first: who asks,
// muted, with since when at its right, then what it asks, whole where the want says more than
// its short line, and what it takes where it offers answers, from `now`'s want while it's
// `asking` (Agents.qml's answersOf). Null while it asks nothing, or says nothing of what nor
// offers answers: the daemon's `asked` is then the session's title, or blank, which says
// nothing it asks.
function question(now, name, words, dayOf) {
    const want = now?.want ?? null;
    const asking = now?.asking === true;
    const what = whole(want) || String(want?.asked ?? "").trim();
    // A whole question is what it asks, so it's told unless it too is only the title.
    const untold = String(want?.said ?? "").trim() === ""
        && what === String(want?.title ?? "");
    const answers = asked(want, asking);
    const unsaid = untold || what === "";
    if (!asking || (unsaid && answers === null)) {
        return null;
    }
    // What it takes goes in `takes`, apart from the question, which TalkSpoken.qml draws
    // whole under it, wrapped and never elided, so his Return never answers choices he
    // can't see; one that says nothing of what it asks still says what it takes.
    return { line: filled(words.asks, { name: String(name ?? "") }),
        answers: unsaid ? [] : [what], waiting: "", stands: "", by: "",
        takes: answers === null ? "" : takes(answers, words),
        side: sideOf(want?.since, dayOf) };
}

// An answer said in this shell to the want `want`: his words, when, and how it stands:
// "sent" until the node says whether it put it in the session's inbox, then "answered", or
// "failed" with why, or "unheard" where nothing said whether it went. `typed`, what he typed
// where it differs from the words shown (a choice's label), is what his field keeps.
function said(text, at, want, typed) {
    const words = String(text ?? "").trim();
    return { at: new Date(at).toISOString(), want: String(want ?? ""), words,
        typed: typed === undefined ? words : String(typed).trim(), stage: "sent", why: "" };
}

// The answer `now` laid in the place of `was`, with what its session said came of `was`
// (receipted) standing: one it took nothing of stays as that left it, and one it took reads
// answered, whatever `now` says of the node's putting it.
function carrying(was, now) {
    if (was.untaken === true) {
        return was;
    }
    return was.taken === true
        ? Object.assign({}, now, { stage: "answered", why: "", taken: true }) : now;
}

// A session's answers, newest first, once `one` is said or has moved on: in its place where
// it's there already, else first; the newest KEPT, so one dropped never comes back. What
// its session said came of the one in its place stands (carrying): the node's word is of
// the steer written, and where it came after the session's and was laid over it, the
// answer read answered again until its receipts were next read (#9217's round).
function kept(list, one) {
    const same = other => other.at === one.at && other.want === one.want;
    const all = list ?? [];
    if (all.some(same)) {
        return all.map(other => (same(other) ? carrying(other, one) : other));
    }
    return one.stage === "sent" ? [one].concat(all).slice(0, KEPT) : all;
}

// A session's answers (`list`) once the node's word of the answer `sent` (`node`'s put,
// why and unheard) is laid in its place (`kept`), and what whoever gave it is `told`:
// that word, or, where its session had said first that it took it, that it's answered:
// told the node's there, the foot said it may not have arrived under a Talk reading
// answered (#9277's round). One its session took nothing of is told as the node's still,
// that it went: told the session's, his words stayed in his field where its ask still
// read the same, and nothing let them go after (#9285's round).
function laid(list, sent, node) {
    const all = kept(list, put(sent, node.put, node.why, node.unheard));
    const now = all.find(other => other.at === sent.at && other.want === sent.want);
    const took = now !== undefined && now.taken === true && now.untaken !== true;
    return { kept: all, told: took ? { put: true, why: "", unheard: false } : node };
}

// Whether the answer `one` was given to the ask `want` names that says `says` (asksOf's): to
// that id, and to what it asks now where both it and the answer say. An id is its kind's,
// kept through every ask of the kind raised while another stands, so one given to the id
// while it asked something else was given to an ask since replaced.
function sameAsk(one, want, says) {
    return one.want === want
        && (says === undefined || one.says === undefined || one.says === says);
}

// Which of a session's answers its Talk shows at `nowMs`: those to the want it asks, `want`,
// as it asks it (`says`), while it asks one; else, once it asks nothing (""), those said in
// the last SHOWN_AFTER_MS, so one long done, or to an ask since replaced, never leads a later
// Talk: his answer to a session's first ask read answered under its next (#9138's round). One
// not delivered, or not known to be, in that time shows under any ask, a null `want` (one he
// can't answer here) among them, since the node refuses an answer to an ask since replaced,
// and the refusal is shown under the ask that replaced it. One refused before it went
// (refusedKept's) shows in that time alone, the ask it names standing again or not: it says
// what its session asked as he pressed, which stops being news (#9178's round).
function standing(list, want, nowMs, says) {
    const recent = one => nowMs - Date.parse(one.at) < SHOWN_AFTER_MS;
    const unput = one => one.stage === "failed" || one.stage === "unheard";
    const toIt = one => sameAsk(one, want, says) && one.refused !== true;
    return (list ?? []).filter(one => (want === "" ? recent(one)
        : toIt(one) || (unput(one) && recent(one))));
}

// The `want` standing takes for a Talk drawing `answers` (asked's) of what a session asks
// `now` (Agents.qml's answersOf): the id of what it asks while it asks one he can answer
// here, null while it asks one he can't, and "" once it asks nothing.
function shownWant(now, answers) {
    return now?.asking === true ? answers?.want ?? null : "";
}

// What Joel's Return in the Talk kept as `draft` answers: what that Talk last drew it asking
// (`drawnBy`, by draft) while it's the Talk held (`heldDraft`), so he answers what he was shown
// rather than what's held by the time he presses it, and nothing where it drew nothing yet,
// as he was shown no question; else, a walk from a terminal drawing none, what it asks `now`.
// Null where it asks nothing he can answer, and his words go as a talk.
function answering(heldDraft, draft, drawnBy, now) {
    return heldDraft === draft ? drawnBy?.[draft] ?? null : now;
}

// What Joel's Return in a Talk does with his words, given what they answer (`answering`'s):
// `{ act: "talk" }` where they answer nothing, and go to the session's inbox;
// `{ act: "answer", answers }` where they answer what it asks and come from his own Return
// (`fromJoel`, Sprouting.js's); `{ act: "refused" }` where they'd answer it from anywhere
// else, since an answer goes as his.
function onReturn(answers, fromJoel) {
    if (answers === null || answers === undefined) {
        return { act: "talk" };
    }
    return fromJoel === true ? { act: "answer", answers } : { act: "refused" };
}

// Whether a session's answers (`list`) hold one of his to `want` sent or answered, so a second
// Return isn't shown as going: the session takes the first answer to an ask, and one after it
// finds the ask gone (the harness's answerSteered). One not known to be delivered may have
// been, so it holds as one sent does; one not delivered leaves it his to answer again.
// One sent SENT_STANDS_MS before `nowMs` and never heard of since, or not known, is let be.
// An answer holds only the ask it was given to: `says` is what the want asks now (asksOf),
// and one kept to the same id while it asked something else (its own `says`) holds nothing,
// since the id is its kind's, not the ask's, and held by it his answer to a session's second
// ask was refused as his second to the first. Either unsaid, the id alone tells, as before.
function answeredAlready(list, want, nowMs, says) {
    const standsSent = one => (one.stage === "sent" || one.stage === "unheard")
        && !(nowMs - Date.parse(one.at) >= SENT_STANDS_MS);
    return (list ?? []).some(one => sameAsk(one, String(want ?? ""), says)
        && (standsSent(one) || one.stage === "answered"));
}

// Whether what he was shown (`drawn`, asked's as a Talk or a row drew it) is no longer what
// its session asks (`asksNow`, asksOf's of its want as held at his Return): its next ask of
// the kind, said under the same id, which the daemon would hand his answer to. Not known
// where either says nothing, and then the id alone tells, as the daemon reads it.
function askMoved(drawn, asksNow) {
    return drawn?.says !== undefined && asksNow !== undefined && drawn.says !== asksNow;
}

// Whether his words to `answers` stay to be given back once the node has said of them: only
// where they didn't go (`went`, false for one put or not known to have arrived, which may
// have gone, so given back they'd invite a second answer) and the session still asks what
// they answer (`now`, asked's), by its id and what it says, so given back they never answer
// a newer ask.
function keepsWords(went, now, answers) {
    return went !== true && now !== null && now !== undefined && now.want === answers?.want
        && !askMoved(answers, now.says);
}

// The words of a session's answers (`list`) kept to be given back that no longer answer what
// it asks, `want` as standing takes it and `says` what it asks: those not delivered, or not
// known to be, to another ask, and not let go already (letGo's). A refusal can come before
// the want that replaced its ask, so they're let go once that want is drawn, or given back
// they'd answer it. Each is the words he typed, as his field keeps them.
function stale(list, want, says) {
    const isStale = one => (one.stage === "failed" || one.stage === "unheard")
        && !sameAsk(one, want, says) && one.letGo !== true;
    return (list ?? []).filter(isStale).map(one => String(one.typed ?? one.words));
}

// A session's answers (`list`) once stale's are let go, each marked so, so a later draw
// settles none of them again and a later talk in the same words is kept.
function letGo(list, want, says) {
    const isStale = one => (one.stage === "failed" || one.stage === "unheard")
        && !sameAsk(one, want, says);
    return (list ?? []).map(one => (isStale(one) ? Object.assign({}, one, { letGo: true }) : one));
}

// Whether the agents daemon's `reply` to an answer sent (`sent`, a wire there to send it on)
// says nothing of whether it went: none at all, the daemon gone while asked, or the node sent
// it but never answered (acts.rs's "unanswered"), so it may have gone and isn't said not to.
function unheard(sent, reply) {
    return sent === true && (reply === null || reply === undefined
        || reply?.error?.code === "unanswered");
}

// Why an answer from a walk (`fromJoel` false, Sprouting.js's) is refused, `template` filled
// with the session's `name`, since an answer goes as his; null from his own Return.
function walkRefused(fromJoel, template, name) {
    return fromJoel === true ? null : filled(template, { name });
}

// Which refusal an answer to `answer.want` from any row meets before it goes, or null where
// it goes, the first that holds: "walked", from outside (`fromJoel` not true), as an answer
// goes as Joel's; "moved", to an ask he was shown (`answer.drawn`) that its session asks no
// longer (`answer.asksNow`), as it would answer one he never saw; "already", to an ask he
// answered already (`answer.list`, the session's answers, at `answer.nowMs`, the ask being
// what `answer.says` says), as the session takes only his first. The one reading both the
// words said (answerRefused) and what's kept (refusedKept) go by, so neither works out the
// other's again (#9178's round).
function refusal(fromJoel, answer) {
    if (fromJoel !== true) {
        return "walked";
    }
    if (askMoved(answer?.drawn, answer?.asksNow)) {
        return "moved";
    }
    return answeredAlready(answer?.list, answer?.want, answer?.nowMs, answer?.says)
        ? "already" : null;
}

// Why an answer goes nowhere (refusal's), in `refusals`' words (verb:agent:talk's said)
// filled with the session's `name`, or null where it goes. Asked before his answer is kept,
// so none shows in its Talk as sent; one refused as moved is kept there not delivered
// (refusedKept).
function answerRefused(fromJoel, answer, refusals, name) {
    const words = { walked: refusals?.answerWalked, moved: refusals?.answerMoved,
        already: refusals?.answeredAlready };
    const which = refusal(fromJoel, answer);
    return which === null ? null : filled(words[which] ?? "", { name });
}

// A session's answers (`answer.list`) once his answer `one` (said's, with what its ask said)
// was refused before it went, `why`: kept as not delivered where it was refused for its ask
// having moved (refusal's, of the same `fromJoel` and `answer`), so its Talk shows what he
// pressed and that it never went, where his words left the field with only the foot's line
// to say so (#9150's round). Let go already, so they're never given back to answer the ask
// that replaced theirs. One such is kept a session, the newest, in the place of the last:
// each press of a stale row is refused again, and kept one by one they pushed out the
// answers that hold a second Return (#9178's round). Null for any other refusal, which
// keeps nothing: a walk's words aren't his, and a second answer's first shows there already.
function refusedKept(one, fromJoel, answer, why) {
    if (refusal(fromJoel, answer) !== "moved") {
        return null;
    }
    const unsent = Object.assign({}, one, { stage: "failed", why: String(why ?? ""),
        letGo: true, refused: true });
    const went = (answer.list ?? []).filter(other => other.refused !== true);
    return [unsent].concat(went).slice(0, KEPT);
}

// What Talk to It on a top row does: "line" on the void, whose Talk opens the talk line;
// "answer" on one asking him what he can answer here (`answerable`), whose tree's Talk shows
// it and answers it; else "talk", words to its inbox.
function topTalkAct(isVoid, answerable) {
    if (isVoid === true) {
        return "line";
    }
    return answerable === true ? "answer" : "talk";
}

// What the node's put made of the answer `one`: answered where it went, failed with `why`
// where it didn't, and unheard where nothing came back to say (`unsaid`, unheard's), so it
// may have gone or not.
function put(one, went, why, unsaid) {
    if (!went && unsaid === true) {
        return Object.assign({}, one, { stage: "unheard", why: "" });
    }
    return Object.assign({}, one, went ? { stage: "answered", why: "" }
        : { stage: "failed", why: String(why ?? "") });
}

// The id of the talk an answer said at `atMs` names to the agents daemon, the `ordinal`-th
// this shell named, which tells two of one moment apart: its session says how the answer
// went on that talk's lines, and the daemon serves that back by this id
// (modules/agents/src/receipts.rs, which takes only an id that begins so).
function receiptId(atMs, ordinal) {
    return `answer-${Math.round(atMs)}-${ordinal}`;
}

// A session's answers (`list`) once it has said what came of them (`receipts`, the agents
// daemon's `{ id, stage, why }`, by the talk each answer named): one it took nothing of is
// not delivered, `why`, whatever the node said of putting it, since the node says an answer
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
            return Object.assign({}, one, { stage: "failed", why: String(why ?? ""),
                letGo: true, untaken: true });
        }
        return taken(one) ? Object.assign({}, one, { stage: "answered", why: "", taken: true })
            : one;
    });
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
        ? String(one.typed ?? one.words) : "");
    return (now ?? []).map((one, at) => ({ one, was: (before ?? [])[at] }))
        .filter(each => each.one !== each.was)
        .map(each => ({ one: each.one, was: each.was?.stage ?? "" }))
        .map(each => ({ talk: each.one.talk, line: lineOf(each.one, each.was),
            back: backOf(each.one, each.was) }));
}

// How an answer of his reads under the field: his words, with when at their right; sent
// until the node puts it; then, breathing, working while the session `working` works on, else
// answered; or not delivered, and why; or not known to have arrived.
function shown(one, working, words, dayOf) {
    const told = { line: one.words, answers: [], waiting: "", stands: "", by: "",
        side: sideOf(one.at, dayOf) };
    if (one.stage === "failed") {
        const why = String(one.why ?? "");
        return Object.assign(told, { stands: [String(words.unsent ?? "")]
            .concat(why === "" ? [] : [why]).join(" \u00b7 ") });
    }
    if (one.stage === "sent" || one.stage === "unheard") {
        return Object.assign(told, { stands: String(words[one.stage] ?? "") });
    }
    return Object.assign(told, working === true ? { waiting: String(words.working ?? "") }
        : { stands: String(words.answered ?? "") });
}
