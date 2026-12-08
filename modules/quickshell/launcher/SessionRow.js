.pragma library
// A pi session as the launcher shows it, said once, and named apart from Session.qml, which
// is the desktop session: how it stands and the acts it offers in their order, wherever the
// launcher shows it (Agents, an orchestrator's row, a quest's Go To Its Session). Its drawer,
// figures and all, is the agents daemon's (modules/agents/src/drawer.rs). Joel, 2026-10-28:
// "we need to not have different versions of these sort of elements. they need to be treated
// the same everywhere." The providers turn what this says into rows, each through its `thing`.

// What a session is, as the launcher's components name their kinds.
const KIND = "session";

// How a session stands, and where that comes in the one order every list
// keeps, are the agents daemon's (modules/agents/src/standing.rs), served
// on each row as its `state` and `rank` and read by Agents.qml's stateOf
// and rankOf, so nothing here works them out a second way.

// Where a session stands in that order, from the agents daemon's row for
// it (`row.held.rank`). Only a number is a rank: one not served yet, or
// served as anything else, goes after every one ranked, since Number would
// make null, "" or false 0, the first place, ahead of one needing Joel.
const UNRANKED = Number.MAX_SAFE_INTEGER;
function rankOf(row) {
    const rank = row?.held?.rank;
    return Number.isFinite(rank) ? rank : UNRANKED;
}

// The acts a running session offers, by their vocabulary's ids, in the
// order every kind keeps (docs/design.md, the order of actions): what
// leaves it as it is before what changes it, and what ends it last. Every
// session on the mesh reads its steer inbox, so each can be talked to,
// paused, resumed and stopped; one with no window offers no Go To, and
// only one under way can be stopped. One parked has no process to pause
// or stop and no window known to go to: it can be woken, or talked to,
// which wakes it too. Only one here can be closed, last, since the
// harness ends a session on a close Joel steers it from this machine and
// drops one a node relays (harness #1023).
function acts(standing, windowed, here) {
    if (standing === "parked") {
        return ["wake", "talk"];
    }
    const ids = windowed ? ["switch"] : [];
    ids.push("talk");
    ids.push(standing === "paused" ? "resume" : "pause");
    if (standing === "working" || standing === "inLine") {
        ids.push("stop");
    }
    if (here) {
        ids.push("close");
    }
    return ids;
}

// The acts a session offers from a row it's behind but isn't its own, as a landing's in For
// You: Talk and Go To of its own acts, in their order, so Joel reaches whoever made the thing
// from the thing (Joel, 2026-11-16: "i have no way to go from the thing it shows to engaging
// with the thing working on it"). None steers or ends it, since that row is about what it
// made, not how it runs, so where it runs, which only Close weighs, never changes them. One
// `asking` a question or a yes has no Talk, as What Needs Me gives none (Now.qml's talkTo):
// its ask runs until he answers, so words said to it would come after the answer they were
// meant to shape. Parked, it runs no ask, so Talk stays.
function behindActs(standing, windowed, asking) {
    const talks = !asking || standing === "parked";
    return acts(standing, windowed, false)
        .filter(id => id === "switch" || (id === "talk" && talks));
}

// Whether a session's presence holds an ask open, a question or a yes, the one reading behind
// a landing's acts and What Needs Me's Talk; never a yes that only shows him a look to read
// (Waiting.js's onlyShows, said again here since checks lay this file with nothing beside
// it), whose session his words reach as a talk, not as its answer.
function asks(presence) {
    const wants = presence?.wants;
    const picks = wants?.ask?.choices;
    const shows = wants?.kind === "approval" && Array.isArray(picks) && picks.length === 1
        && picks[0]?.value === "seen" && wants.ask.allowOther !== true;
    return (wants?.kind === "question" || wants?.kind === "approval") && !shows;
}

// The acts a session's row offers, by their ids, and `marked`, the one its
// Return does: those its row serves (`rowActs`), in their order, and its `returns`
// (modules/agents/src/row.rs), else `fallback`, the shell's own list, with
// Return on its first, while its row isn't held. An act Return does that
// the row doesn't list leads it, so nothing marks an act Return won't do.
// Its drawer and its step in read the same list.
const AGENT = "verb:agent:";
function offered(rowActs, returns, fallback) {
    const served = (Array.isArray(rowActs) ? rowActs : [])
        .map(one => String(one?.key ?? ""))
        .filter(key => key.startsWith(AGENT))
        .map(key => key.slice(AGENT.length));
    const ids = served.length > 0 ? served : fallback.slice();
    const said = String(returns ?? "");
    const returning = said.startsWith(AGENT) ? said.slice(AGENT.length) : "";
    if (returning !== "" && !ids.includes(returning)) {
        ids.unshift(returning);
    }
    return { ids, marked: returning === "" ? ids[0] ?? "" : returning };
}

// A session's offered acts made into things by `make`, in their order,
// passing over an id `make` gives nothing for and telling `tell` of it
// the first time, `told` holding those told already. The agents daemon
// restarts at a switch before the shell is handed over, so a shell meets
// acts a newer daemon serves that it has no making of, and one such threw
// the whole step in, the acts it does know with it (Y2YBTS, 2026-12-05).
function madeOf(ids, make, told, tell) {
    const things = [];
    for (const id of ids) {
        const thing = make(id);
        if (thing) {
            things.push(thing);
        } else if (told[id] !== true) {
            told[id] = true;
            tell(id);
        }
    }
    return things;
}

// The thing `id`'s maker among `makers` makes, or null where none is
// its own: an id a newer daemon serves, or a name every object has, as
// "constructor", makes nothing rather than throwing.
function madeBy(makers, id) {
    return Object.keys(makers).includes(id) ? makers[id]() : null;
}

// Opens what the act `id` of a session's row was served to open, through
// `spawn`, which is handed the command: its place on the realm's map, as
// the agents daemon says it whole (modules/agents/src/row.rs's on_map), so
// the shell builds no link of its own and opens only what was served.
// Says whether it opened anything: an act served with nothing to open, or
// not served, as before its row is held, opens nothing.
function opened(rowActs, id, spawn) {
    const act = (Array.isArray(rowActs) ? rowActs : []).find(one => one?.key === AGENT + id);
    const link = typeof act?.open === "string" ? act.open : "";
    if (link === "") {
        return false;
    }
    spawn(["xdg-open", link]);
    return true;
}

// Whether a session's act, by its key, stands on its drawer's line of
// acts: all but Map and Carry Home, each reached a step inside. A session
// here with a window lays Go To, Talk, Pause and Close on one line at 288
// pixels, and a fifth made it two, a line out of the drawer's prose, where
// its turn is read; Go To is the crossing Joel makes most, so it keeps the
// line, and the map and the carry wait inside (Y2YBTS, 2026-12-05).
function lined(key) {
    return key !== `${AGENT}map` && key !== `${AGENT}carry`;
}

// A drawer whose acts were named from the acts of `keys`, in their order,
// with only those that stand on its line, each keeping the mark it was
// named with: named first and left off after, so Return's mark is never
// moved onto an act Return doesn't do.
function linedOnly(drawer, keys) {
    return Array.isArray(drawer?.acts)
        ? Object.assign({}, drawer, { acts: drawer.acts.filter((_, at) => lined(keys[at])) })
        : drawer;
}

// A served row with only the session's acts this shell can say: one of a
// session's that the daemon didn't name and the words don't know, which
// they say back as its key (Words.qml's of), is left out, as a tree's
// step inside passes it over (`madeOf`). A served act is done as it was
// served, whatever it is, so left in it was a row named by a raw key that
// Return did, on the rows Joel looks at most, from a newer daemon's
// restart until the shell's hand-over; left out here it's off the row's
// Return, its step inside, its drawer's line and its foot alike (Y2YBTS,
// 2026-12-06: "Joel should never be offered a raw key, or a row he can
// press without knowing what it does"). Where the one left out is the
// one Return does, the row says so (`unreturned`), so the next act
// isn't made Return's in its place: Return keeps one meaning on a row
// and never quietly becomes Talk or Stop (Y2YBTS, the same day). Return
// does the first of the acts the launcher does on a row, which `kept`
// gives of one (ReadyRows.qml's actsOf), not the first served: a session
// inside an orchestration is served its drawer's step first, which this
// launcher takes no step by, so its Return is the act after. A row left
// with no act the launcher does says nothing, as one served none. An
// act is named only by words, as the rows made of it take a name
// (ReadyRows.js's actWorded). An act's own row, as each act inside an
// orchestration is served, is no row once its act is left out, though the
// daemon named the row: it would read right and do nothing. The row
// itself is given back where none is left out, as nearly every one is.
function worded(row, nameOf, kept) {
    const unsaid = one => typeof one?.key === "string" && one.key.startsWith(AGENT)
        && !(typeof one.name === "string" && one.name !== "") && nameOf(one.key) === one.key;
    if (!(Array.isArray(row?.acts) && row.acts.some(unsaid))) {
        return row;
    }
    const left = row.acts.filter(one => !unsaid(one));
    if (row.kind === "act" && left.length === 0) {
        return null;
    }
    const made = Object.assign({}, row, { acts: left });
    return unsaid(kept(row)[0]) && kept(made).length > 0
        ? Object.assign(made, { unreturned: true }) : made;
}

// Whether a served row's Return act was left out of it (`worded`): its
// Return then steps in among the acts it has, as the right arrow does,
// and does none of them.
function unreturned(row) {
    return row?.unreturned === true;
}

// A drawer whose line of acts marks none as Return's, each named as it
// was, for a row whose Return does none of them (`unreturned`).
function unmarked(drawer) {
    return Array.isArray(drawer?.acts)
        ? Object.assign({}, drawer, { acts: drawer.acts.map(one => ({ name: one.name, key: "" })) })
        : drawer;
}

// The acts a session's drawer names on its line, of those offered, in
// their order: each that stands there (`lined`) and that the launcher's
// words know, by its name, Return's (`marked`) by ↵. Words that don't
// know an act say its key back (Words.qml's of), as they do for one a
// newer agents daemon serves before the shell is handed over, and the
// step inside passes that act over (`madeOf`), so the line names none by
// its raw key. Where the act left off is Return's, no other takes its
// mark: the line then marks none, rather than one Return doesn't do
// (Y2YBTS, 2026-12-05).
function named(ids, marked, nameOf) {
    return ids
        .map(id => ({ id, key: AGENT + id, name: nameOf(AGENT + id) }))
        .filter(one => lined(one.key) && one.name !== one.key)
        .map(one => ({ name: one.name, key: one.id === marked ? "\u21b5" : "" }));
}

// The theme's role its glyph is drawn in: a program's, as a live one
// is, and muted for one paused, parked or closed, which never looks live
// (#2052; VKCF3Z, 2026-11-07), colour going on glyphs while its name
// stays in text and the far-end word says how it stands. One waiting on
// Joel is in the alert's, ahead of a nearing limit, as the agents daemon
// serves its row (modules/agents/src/standing.rs's hue; Joel, 2026-11-20).
function hue(stands, warns) {
    if (stands === "needs") {
        return "alert";
    }
    if (["paused", "parked", "off"].includes(stands)) {
        return "muted";
    }
    // A live one with a tier 2 figure is nearing a limit, in the warning's
    // hue, as a budget near its allowance is; action would say a thing to do
    // (VKCF3Z, 2026-11-07).
    return warns ? "warning" : "program";
}

// What a session's row says at its right, each item with how much it's
// needed, so where room runs short they give way whole (Choice.qml): how
// it stands, then what it spent today, last and kept longest, and nothing
// more (VKCF3Z, 2026-11-06: "working \u00b7 $4.20"). Its address and
// folder are its drawer's eyebrow, and typing its address still finds it.
// A tier 2 figure leads while it's true, "84% full \u00b7 working \u00b7
// $4.20", and is kept longest, since it's why the row asks for a look;
// beside it how the session stands outlasts the money, which gives way
// first, since the drawer and Today say the spend (VKCF3Z, 2026-11-07).
const KEPT_LONGEST = 5;
function side(doing, spent, filled) {
    const tier = filled ?? "";
    const [stands, costs] = tier !== "" ? [4, 3] : [3, 4];
    return [{ said: tier, keep: KEPT_LONGEST }, { said: doing, keep: stands },
        { said: spent, keep: costs }].filter(item => item.said !== "");
}

// Whether a row's side says how full its session is: one of its items
// reads as `full`, the vocabulary's words for it ("{share}% full"), with
// a number for its share, as the agents daemon's rows say it from the
// same words (modules/agents/src/figures.rs's full). Read from the row,
// since the shell isn't told what a session used (PiSource.qml), and by
// its words, never by how long the item is kept: the daemon keeps "1
// needs you" as long on an orchestrator's row, which made its waking row
// read as nearly full.
function saysFull(items, full) {
    const [before, after] = String(full ?? "").split("{share}");
    if (after === undefined) {
        return false;
    }
    return (items ?? []).some(item => {
        const said = String(item.said ?? "");
        const share = said.slice(before.length, said.length - after.length);
        return said.startsWith(before) && said.endsWith(after) && share !== ""
            && Number.isFinite(Number(share));
    });
}

// When a closed session ended, at its right: "closed 23:41" today, and
// with its day before, "closed Fri 23:41", as `day` names a date. `said`
// is the vocabulary's agents words, and `endedAt` when it ended, in
// milliseconds.
function closedAt(endedAt, now, said, day) {
    if (typeof endedAt !== "number" || !Number.isFinite(endedAt)) {
        return String(said.closed ?? "");
    }
    const ended = new Date(endedAt);
    const time = [ended.getHours(), ended.getMinutes()].map(part => String(part).padStart(2,
        "0")).join(":");
    const today = ended.toDateString() === now.toDateString();
    return String(said[today ? "closedAt" : "closedOn"] ?? "").replace("{time}", time)
        .replace("{day}", today ? "" : day(ended));
}

// The glyph and hue a session's row wears in For You, from Agents' row
// `made`: its mark and hue as it'd stand not waiting (the agents daemon's
// held mark and markHue), since every session here waits and the person
// with a clock is a to-do's here, so they aren't all alert and a nearing
// limit still warns. With none served, the row's own.
function unwaited(made) {
    return {
        glyph: made?.mark ?? made?.glyph,
        hue: made?.markHue ?? made?.hue
    };
}

// What the foot names a session by when it says what became of an act on
// it: the agents daemon's name for its row, else its quest's title as its
// record says it, and its address only when neither is known, since an
// address means nothing to someone who never saw the session (WCJQSG, 19
// November: no ids on what reaches Joel).
function footName(served, title, address) {
    return [served, title, address].map(one => String(one ?? "").trim())
        .find(one => one !== "") ?? "";
}

// footName of a session as the shell hands it over. One with no record
// yet, as a start in pi's host is, has no presence to title it by, so its
// quest's name, as the launcher gave it, stands as `name`; `titleOf` is
// the title a presence names (Sessions.named).
function footNameOf(served, session, titleOf) {
    return footName(served, session.presence ? titleOf(session.presence) : session.name,
        session.address);
}

// How the foot says each why Sessions gives a press it can't answer as
// asked (its unhosted): plainly, as of the press's viewer opening or
// viewed, or in the alert's colour, as a press that viewed nothing
// (docs/design.md: colour carries the meaning). foot-words.py holds these
// to the whys the shell gives, both ways, so a why added or renamed there
// fails until its tone is chosen here, rather than meeting the alert's.
const WHY_TONES = {
    opening: "plain", startedOpening: "plain", askedAgain: "plain",
    startedAskedAgain: "plain", cameAgain: "plain", startedCameAgain: "plain",
    cameAfter: "plain", startedCameAfter: "plain", ownAfterAll: "plain",
    startedOwnAfterAll: "plain", stillComing: "plain", startedStillComing: "plain",
    cameAfterAll: "plain", startedCameAfterAll: "plain",
    disowned: "alert", startedDisowned: "alert", untaken: "alert",
    startedUntaken: "alert", unowned: "alert", hosted: "alert", hostless: "alert",
    unnamed: "alert", unworded: "alert", unviewable: "alert", unviewableHost: "alert"
};

// Whether the foot says `why` plainly, as of a viewer opening or viewed;
// one with no tone, which foot-words refuses, in the alert's.
function viewedWhy(why) {
    return WHY_TONES[String(why ?? "")] === "plain";
}

// What an address is made of, the only kind reasonOf looks for in a reason.
const ADDRESS = /^[A-Z0-9]+$/u;

// The node's reason for refusing an act on a session, without the address
// it opens with (mycelium's steer_here says "<ADDRESS> isn't parked ..."),
// since the row or the name beside it already stands for the session, and
// the address anywhere after said as `name`, when there is one, so no id
// reaches the foot.
function reasonOf(why, address, name) {
    const upper = String(address ?? "").toUpperCase();
    const given = String(why ?? "");
    if (upper === "") {
        return given;
    }
    const rest = given.toUpperCase().startsWith(`${upper} `) ? given.slice(upper.length + 1)
        : given;
    const called = String(name ?? "").trim();
    // An address is letters and figures alone, so it needs no escaping.
    return called === "" || !ADDRESS.test(upper) ? rest
        : rest.replace(new RegExp(`\\b${upper}\\b`, "gu"), () => called);
}

// An act's own name as the vocabulary says it ("Wake", "Pause"), by
// `nameOf`, Words.name: none for words talked to a session, and none for an
// act the vocabulary doesn't name, as For You's "fill" or a look's
// "answer", whose id is all Words.name would give.
function actName(act, nameOf) {
    const given = String(act ?? "");
    if (given === "") {
        return "";
    }
    const id = `${AGENT}${given}`;
    const name = String(nameOf(id) ?? "");
    return name === id ? "" : name;
}

// What the foot says of an act a session's node refused or never answered,
// as `[name, words]`. The act is named by actName ("Wake", "Talk"), or none
// for words talked to it or an act the vocabulary doesn't name, and the
// node's reason by reasonOf. With no reason, the node never answered, so
// nothing is said refused or untold, since it may yet have been done.
// `said` is the vocabulary's agents:machine words; `refused` holds the
// act's name, the node's `why`, the session's `address` and its `name`.
// Each value goes in as it is, never read as a replacement's pattern.
function refusal(said, refused) {
    const { act, why, address, name } = refused;
    const upper = String(address ?? "").toUpperCase();
    const called = footName(name, "", upper);
    const reason = reasonOf(why, upper, called === upper ? "" : called);
    if (reason === "") {
        const words = act === "" ? String(said.unanswered ?? "")
            : String(said.unansweredTo ?? "").replace("{act}", () => act);
        return [called, words];
    }
    const words = act === "" ? String(said.untold ?? "")
        : String(said.refused ?? "").replace("{act}", () => act);
    return [called, words.replace("{why}", () => reason)];
}

// Why a row drawn as woken is taken back at once, for a steer its node
// refused or never answered, or null where it's left be. Only a Wake takes
// it back: another act refused meanwhile, a Pause or words talked to it,
// is said as itself (refusal) and leaves the Wake's row as it was to
// become. A Wake with no answer is taken back too, as "", which the
// launcher says as not woken yet, with no answer (becameNot): no answer is
// still coming, but the Wake may still land. From Agents, no answer means
// the agents daemon's line was gone or went while it waited, and it may
// already have sent the steer, so nobody is blamed. Held for Becoming's
// 30 s, the row read woken all that time (#5878's follow-up). `refused` is as refusal
// takes it, the act by its id ("wake"), and `refused.held` whether the row
// is becoming woken.
function takesBack(refused) {
    const { act, why, address, name, held } = refused;
    if (act !== "wake" || !held) {
        return null;
    }
    return reasonOf(why, address, name);
}

// What Agents does with a steer its node refused or never answered, so
// the choice is made here, where its cases reach it. A row takesBack takes
// back goes straight to the launcher's becameNot, "" included, which a
// provider's refused would drop; anything else is said on the foot by
// refusal. `launcher` holds becameNot and tellOnOpen, `said` the
// agents:machine words, `alert` the foot's colour, and `refused` is as
// takesBack takes it, with `actName` the act's name and `called` what the
// foot names the session by. It gives the foot's `[name, words]` it told,
// so a Go To asked from outside answers with them (Agents' goToFor), or
// null for a row taken back, which told the foot nothing. A `refused.quiet`
// one was asked from the void's line's thread, which says the words on its
// own foot, so they're given and the launcher's foot is told nothing.
function unsteered(launcher, said, refused, alert) {
    const back = takesBack(refused);
    if (back !== null) {
        launcher?.becameNot?.(`agent:${refused.address}`, back);
        return null;
    }
    const [name, words] = refusal(said, { act: refused.actName, why: refused.why,
        address: refused.address, name: refused.called });
    if (refused.quiet !== true) {
        launcher?.tellOnOpen?.([[name, words, alert]]);
    }
    return [name, words];
}

// How long after a Go To its refusal still answers that press: a session
// elsewhere is refused once its node answers, in a few seconds. One later,
// as a viewer no kitty took can be told up to 85 s on, is held for the
// launcher's next opening: opening it then would take the keys from
// whatever Joel has gone on to type in, a password prompt among them
// (#6519's fifth round). A press opens the launcher once (`opened`).
const PRESS_TELLS_MS = 15000;

// How Agents' refusedGoing tells a Go To that couldn't go, by `going`,
// Sessions' waking and goneTo: "unsaid" for one a Go To is waking, which
// its wake reopens, so nothing was refused; "opens" for one Joel asked
// Go To for moments ago, opening the launcher to say why, since every act
// shuts it before it runs (KP0L6A, 2026-11-24 [00902e94]); else "held" in
// the foot for his next opening, as a walk's, a kept view's or a start's
// late refusal is, which came of no press just then and mustn't open the
// launcher over his work. A press opens it once: a second refusal of it,
// as a window refused after the terminal was, is held as well (`opened`,
// the press it last opened for), or it would open the launcher again
// after Joel shut it. A press whose Go To went (`goneTo.went`), as one to
// a terminal on the machine a session is parked on, holds its wake's late
// refusal too, since Joel is typing where it took him, perhaps a password
// (#6519's F166). One refused while its press still decides
// (`goneTo.deciding`, a node out of reach refusing inside the wake) is
// held as well, and opened for only once that press didn't go
// (Sessions' wakeRefusedAtOnce).
function refusalTold(address, going, now) {
    const said = String(address ?? "");
    if (said !== "" && going?.waking === said) {
        return "unsaid";
    }
    const gone = going?.goneTo;
    if (said !== "" && gone?.address === said && now - Number(gone.at) < PRESS_TELLS_MS
        && gone.went !== true && gone.deciding !== true && going?.opened !== gone.at) {
        return "opens";
    }
    return "held";
}
