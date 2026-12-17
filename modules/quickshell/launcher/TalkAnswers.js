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
// How much of a thing's line an answer to it keeps: a session's words, of any length.
const BESIDE_KEPT = 80;
// How many lines say what a session asks beside its first: as many as TalkSpoken.qml draws
// of an exchange after a talk's first.
const ALSO_SHOWN = 3;
// How long an answer may stand sent, or not known to have arrived, before a second Return is
// let go again: the agents daemon gives the node 5 seconds (acts.rs's PATIENCE), each answer
// on a thread of its own (main.rs's slow), so one still sent after this never heard back, and
// shouldn't hold every later answer; one not known may have gone, so it holds as long.
const SENT_STANDS_MS = 30000;
// What a session asks that Joel's words to it answer: its want's answers as the agents
// daemon serves them (modules/agents/src/wants.rs), while it runs `asking` him. Null for a
// want he can't answer here, one with no id, or with no choices that takes no words of his
// own either, or a session not asking, parked among them, whose words go as a talk. With
// them, what the want says as it's read (`says`, asksOf's): whoever draws them keeps it, so
// his Return is held to the ask he was shown, which the want's id doesn't tell from the
// session's next.
function asked(want, asking) {
    const answers = want?.answers ?? null;
    const answerable = answers !== null && typeof answers === "object"
        && typeof answers.want === "string" && answers.want !== ""
        && Array.isArray(answers.choices)
        && (answers.choices.length > 0 || answers.own === true);
    return asking === true && answerable
        ? Object.assign({}, answers, { says: asksOf(want) }) : null;
}

// What an answer to `answers` (asked's, or a row's) names to the agents daemon: the want's
// id, and the count of its raising where its session says one, which the daemon passes to
// the session, so one to an ask since raised anew under the id is refused there, by the
// session itself, rather than read as his answer to the newer ask. His own words to an ask
// of no choices name the count it says for them (wordsRaising).
function naming(answers) {
    const raised = raising(answers) ?? wordsRaising(answers);
    return Object.assign({ want: answers.want }, raised === null ? {} : { raised });
}

// The count of the raising `answers` say for his own words to name, where they list no
// choice and take his words (the agents daemon's wants/own_words.rs, `ownRaised`); null for
// any other, and where it's no count. Under a name of its own and read by naming alone: such
// an ask's raising moves where the ask doesn't, as when its session starts again, so read as
// `raised` is, by the bell and by what holds his Return (asksOf), the same ask rang anew and
// his words were held back for a count (VV0WMB's ruling, 2026-12-17).
function wordsRaising(answers) {
    const alone = answers?.own === true && Array.isArray(answers?.choices)
        && answers.choices.length === 0;
    return alone ? Raised.count(answers.ownRaised) : null;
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
// first, and whether his own words go too (`words.choices`, else `words.only`); his own
// words alone where it lists no choice (`words.ownOnly`).
function takes(answers, words) {
    if (answers.choices.length === 0) {
        return String(words.ownOnly ?? "");
    }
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

// What the session asks beside its first (the agents daemon's `also`, wants.rs), as one
// exchange in TalkLine.js's shape, to stand after his answers to the first: its Talk said
// nothing of a thing asked beside until he had answered it. Who asks and where each is
// (`words.alsoAsks`), muted, then each thing's line, its first line cut short, ALSO_SHOWN
// lines at most, the last saying how many more where there are more (`words.alsoMore`): the
// launcher's Talk is clipped and doesn't scroll, so it's one short exchange however many
// stand. No choices are drawn, since his Return here answers the first alone and each is
// answered on its row in For You; so one he put off, which For You holds no row of, and
// one saying nothing of what it asks aren't said. Nor, where `rowed` lists the daemon's
// names of those For You holds rows of, is one not among them, as one he can't act on
// from here. Null where none is, or it asks nothing.
function alsoAsked(now, name, words, rowed) {
    const things = now?.asking === true && Array.isArray(now.want?.also) ? now.want.also : [];
    const lines = things.filter(one => one?.putOff !== true
        && (!Array.isArray(rowed) || rowed.includes(String(one?.known ?? ""))))
        .map(one => (String(one?.said ?? "").trim() || whole(one)).split("\n")[0].trim()
            .slice(0, BESIDE_KEPT))
        .filter(line => line !== "");
    if (lines.length === 0) {
        return null;
    }
    const more = { more: String(lines.length - ALSO_SHOWN + 1) };
    const told = lines.length > ALSO_SHOWN
        ? lines.slice(0, ALSO_SHOWN - 1).concat([filled(words.alsoMore, more)]) : lines;
    return { line: filled(words.alsoAsks, { name: String(name ?? "") }), answers: told,
        waiting: "", stands: "", by: "", takes: "", side: "" };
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

// His answer `chose` (its label, what he typed and the answers it was drawn from) said at
// `at`, kept as answering what `held` (ForYouAsks.js's heldTo) says its ask says, and, where
// its row says it's to a thing asked beside its session's first (`chose.beside`, the line
// the row drew, so what he was shown and never what the session asks by his press), with
// that line's first line, cut to BESIDE_KEPT: given on its row in For You, its Talk showed
// nothing of it while it went, and showed it as not delivered under the first's question
// where it didn't. A row that drew no line says none.
function saidTo(chose, held, at) {
    const line = String(chose.beside ?? "").split("\n")[0].trim().slice(0, BESIDE_KEPT);
    return Object.assign(said(chose.label, at, chose.answers.want, chose.typed),
        { says: held.says }, line === "" ? {} : { beside: line });
}

// The answer `now` laid in the place of `was`, with what its session said came of `was`
// (TalkReceipts.js's receipted) standing: one it took nothing of stays as that left it, and
// one it took reads answered, whatever `now` says of the node's putting it.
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
// answered (#9277's round). Where it had said first that it took nothing of it, that it
// was `refused`, with `foot`, the foot's sentence of it, or the why its Talk reads where
// none is given, and whether the node put it: told the node's alone, the foot said sent
// over a Talk reading not delivered (#9285's round).
function laid(list, sent, node, foot) {
    const all = kept(list, put(sent, node.put, node.why, node.unheard));
    const now = all.find(other => other.at === sent.at && other.want === sent.want);
    if (now !== undefined && now.untaken === true) {
        return { kept: all, told: { put: node.put === true, why: foot || now.why,
            unheard: false, refused: true } };
    }
    const took = now !== undefined && now.taken === true;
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
// what its session asked as he pressed, which stops being news (#9178's round). One to a
// thing asked beside its first (saidTo's `beside`) shows in that time under any ask too,
// saying what it was to (shown), since the Talk draws only the first's question whole.
function standing(list, want, nowMs, says) {
    const recent = one => nowMs - Date.parse(one.at) < SHOWN_AFTER_MS;
    const apart = one => one.stage === "failed" || one.stage === "unheard"
        || one.beside !== undefined;
    const toIt = one => sameAsk(one, want, says) && one.refused !== true;
    return (list ?? []).filter(one => (want === "" ? recent(one)
        : toIt(one) || (apart(one) && recent(one))));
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
// they'd answer it. Each is the words he typed, as his field keeps them. Never one to a
// thing asked beside its first (saidTo's `beside`): it was given on a row, so his field
// kept nothing of it, and let go it took from his field the same words kept for the first.
function stale(list, want, says) {
    const isStale = one => (one.stage === "failed" || one.stage === "unheard")
        && !sameAsk(one, want, says) && one.letGo !== true && one.beside === undefined;
    return (list ?? []).filter(isStale).map(one => String(one.typed ?? one.words));
}

// A session's answers (`list`) once stale's are let go, each marked so, so a later draw
// settles none of them again and a later talk in the same words is kept.
function letGo(list, want, says) {
    const isStale = one => (one.stage === "failed" || one.stage === "unheard")
        && !sameAsk(one, want, says) && one.beside === undefined;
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

// How an answer of his reads under the field: his words, with when at their right; sent
// until the node puts it; then, breathing, working while the session `working` works on, else
// answered; or not delivered, and why; or not known to have arrived. One to a thing asked
// beside its session's first says what it was to after his words (`words.answeredTo`),
// each laid where the words name it and nowhere in the other.
function shown(one, working, words, dayOf) {
    const line = one.beside && words.answeredTo
        ? String(words.answeredTo).split("{asked}")
            .map(part => part.split("{words}").join(one.words)).join(one.beside)
        : one.words;
    const told = { line, answers: [], waiting: "", stands: "", by: "",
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
