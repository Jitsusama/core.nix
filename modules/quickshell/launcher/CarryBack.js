.pragma library
.import "KeysServed.js" as KeysServed
.import "../QuestId.js" as QuestId

// Carry Back on a carry Agents lists under Carried, which an orchestrator
// made in Joel's stead: one act, asked of the realm's node by the shell
// itself (ISXEG8's fourth condition, 26dbc61f). The node judges who asks
// by what the kernel says of them, and carries a quest only for the
// person's own login, so the ask goes from the shell, never through the
// agents daemon, which would ask in a daemon's name (KP0L6A's DCU5J4).
//
// The daemon serves the act with the node's ask in it. Only that ask's
// own shape is sent, rebuilt from its parts, so a row can never have the
// shell ask the node anything else: `carry`, a quest's id, and a machine's
// name.
const MACHINE = /^[A-Za-z0-9][A-Za-z0-9._-]*$/u;

// How long a row reads as carrying before the launcher says no answer came: the node limits
// no carry, which waits minutes for its sessions to end and start again, and the five seconds
// an act is given by default (Launcher.qml's becomingWithin) said "not carried" of one still
// under way. A carry asked is held as asked for as long, so one the node never answers can be
// asked again after it.
const PATIENCE_MS = 900000;

// The act a carrying row is held by, either way: the launcher's words say what it did.
const ACT = "carry";

// The key a carried row reads as carrying back under, and has its refusal
// said on: the one ReadyRows.qml made it with from its record's key
// (KeysServed.js's keyMade), by the agents daemon's socket, `daemon`, as
// servedBy names it, so what it becomes is that row, and a thing claiming a
// kind of the launcher's own, or a program, stays under `row:`.
function keyed(row, key, daemon) {
    return KeysServed.keyMade(row, key, daemon);
}

// Carry Back as `served` holds it, its `row` served under `key` by
// `daemon` with the node's `ask`: the row, keyed as keyed says, reads as carrying back in
// `said`'s words until the node says the carry has ended, and a refusal is
// said on it in the node's own words. A session's own row, which the shell keys itself, says
// its key as `shown`, and carries its quest home by the same ask (Agents.qml's carryHome). Once
// carried, `shell.says`, where it has one, is given the row's name and where it went, for
// the foot, and `shell.settled` is called, so its row is let go then. Only his own Return
// carries (`shell.own`): a walk from outside, which any program
// of his can ask, an agent's among them, sends nothing and is told so (`shell.outside`),
// since the node takes whatever the shell asks for his own. Only the ask asked rebuilds is
// sent;
// one that isn't a carry is never sent, and is refused on the row in
// `said`'s words, since only a row carrying back has a refusal said on it.
// All of it is here, where carry-back.qml reaches it, so Agents.qml
// only hands over the provider's becomes and refused and the node's find;
// left in Agents.qml, the key it chose went unchecked (core.nix#7099's round).
function carry(served, said, shell) {
    if (shell.own?.() !== true) {
        shell.outside?.(said.outside ?? "");
        return;
    }
    const { row, key, daemon } = served;
    const shown = served.shown ?? keyed(row, key, daemon);
    const ask = asked(served.ask);
    const once = ask === null ? "" : `${ask.quest} ${ask.to}`;
    // Asked once: a carry takes the node minutes, and a Return held down or pressed again
    // meanwhile would ask it the same carry again, so one still unanswered, kept in the
    // caller's `asking`, is not asked twice. Another row of its quest offers the same carry,
    // and reads as it did, so the foot says why its Return did nothing.
    const now = shell.now ? shell.now() : Date.now();
    if (now - (served.asking?.[once] ?? -PATIENCE_MS) < PATIENCE_MS) {
        if ((said.already ?? "") !== "") {
            shell.says?.([[row.name ?? "", said.already]]);
        }
        return;
    }
    // A refusal is said by the row's name where its row is held no longer, as one answered
    // after its minutes, rather than dropped (Provider.qml's refused). The act is `carry`,
    // which the vocabulary's `did` words "carried", so one refused reads "not carried":
    // as "carry back", a word `did` never held, it read "not done".
    const named = { name: row.name ?? "", act: ACT };
    let answered = false;
    shell.becomes(shown, {
        side: said.carrying ?? "",
        sideItems: [{ said: said.carrying ?? "", keep: 4 }]
    }, row.name ?? "", ACT, { done: () => answered, within: PATIENCE_MS });
    if (ask === null) {
        shell.refused(shown, said.unasked ?? "", named);
        return;
    }
    // Carry Home goes to this machine alone, as the node itself names it (`home`, the
    // machines of the sessions it says are here): a row naming any other sends nothing, so
    // no row, whatever another machine said to make it, carries a quest anywhere but home.
    // A caller that says `home` is held to it whatever it gave, so one that isn't a list of
    // names carries nowhere rather than anywhere; with none named yet, as before the node
    // has said a session here, the row says that rather than blaming what it named.
    if (served.home !== undefined) {
        const homes = Array.isArray(served.home) ? served.home : [];
        if (!homes.includes(ask.to)) {
            shell.refused(shown, (homes.length === 0 ? said.unnamed : undefined)
                ?? said.elsewhere ?? "", named);
            return;
        }
    }
    if (served.asking) {
        served.asking[once] = now;
    }
    // A session's own row is the one that reads as carrying, a step out from the act he
    // pressed, so the foot says it went where he stands.
    if (served.shown !== undefined) {
        shell.says?.([[row.name ?? "", said.carrying ?? ""]]);
    }
    let sent = false;
    shell.find(ask, answer => {
        // No answer once it was sent is the link to this machine's node gone, not the node's
        // no: the carry may still run there, so it stays asked for its minutes, and the row
        // says the link went rather than that its machine didn't answer.
        const dropped = sent && (answer === null || answer === undefined);
        // Only its own record: one answered after its minutes leaves a later ask's standing.
        if (!dropped && served.asking?.[once] === now) {
            delete served.asking[once];
        }
        const end = dropped ? { done: false, why: said.dropped ?? said.unanswered ?? "" }
            : ended(answer, said);
        if (end.done) {
            answered = true;
            const where = landed(answer, said);
            if (where !== "") {
                shell.says?.([[row.name ?? "", where]]);
            }
            // Its row is let go now, rather than when its source next makes rows.
            shell.settled?.();
            return;
        }
        // Answered after its own minutes, its hold has lapsed and been said, and whatever
        // holds its row now is another act's: the refusal is said by name, taking none back.
        const lapsed = (shell.now ? shell.now() : Date.now()) - now >= PATIENCE_MS;
        shell.refused(lapsed ? "" : shown, end.why, named);
    });
    sent = true;
}

// Where a carry that ended carried went, in `said`'s words, naming the machine the node says
// its sessions started on; "" where it names none or the words have none for it.
function landed(answer, said) {
    const machine = answer?.carried?.machine;
    return typeof machine === "string" && MACHINE.test(machine)
        ? String(said.carried ?? "").replace("{machine}", machine) : "";
}

// What a carry's row says beside its name, so what Joel presses is what goes: the quest and
// the machine the ask rebuilt from `served` names, in `said`'s words; "" for anything but a
// carry, which is never sent.
function sends(served, said) {
    const ask = asked(served);
    return ask === null ? ""
        : String(said.sends ?? "").replace("{quest}", ask.quest).replace("{machine}", ask.to);
}

// The ask a session's row was served with its act `key` (modules/agents/src/row.rs's act), or
// undefined where its row serves none, as before its row is held. Only a carry is rebuilt from
// it (asked), so anything else there is refused on the row.
function servedWith(rowActs, key) {
    return (Array.isArray(rowActs) ? rowActs : []).find(one => one?.key === key)?.ask;
}

// The act a session's row serves its Carry Home by (row.rs's act).
const HOME = "verb:agent:carry";

// The keys of the rows a walk takes to the Carry Home of the session at `address`, as `qs ipc
// call launcher carryTo` asks it (Launcher.qml's carryTo), the way the realm's map offers
// Carry It Home on a cell a room holds: from the top of `place`, the agents daemon's top
// level, down to the session's own row, last, each the `parent` of the one after as
// `served(key)` gives a row or null. None where its row serves no Carry Home, as one that
// runs here, where the place serves no row of it, or where a row above it isn't served or
// names one below it as its parent, so a walk never stops short on a row that isn't its own.
// None either where a step into its row would list no Carry Home: a row that steps into
// rows lists those and not its acts (ReadyRows.qml's rowActs), so its act is in reach only
// where the daemon serves it as a row inside, keyed by the row's own key and `carry`, as it
// does for an orchestration's own row with sessions under it and for one with talks (top.rs's
// acts_inside and talks_inside), and not for a session inside one that has sessions under
// it. An address is a session's alone, so one holding a colon, which
// could name such a row of an act, names nothing. It reads rows and nothing more: the walk
// steps into them, and the carry is his own Return's on the act's row (carry).
function walkedTo(address, place, served) {
    const own = `row:${place}:${address}`;
    const acts = served(own)?.acts;
    if (address === "" || address.includes(":") || servedWith(acts, HOME) === undefined) {
        return [];
    }
    const inside = served(`${own}:carry`);
    const listed = inside?.parent === own && servedWith(inside.acts, HOME) !== undefined;
    if (acts.some(one => one?.step === "rows") && !listed) {
        return [];
    }
    const keys = [];
    for (let key = own; key !== ""; key = served(key).parent ?? "") {
        if (served(key) === null || keys.includes(key)) {
            return [];
        }
        keys.unshift(key);
    }
    return keys;
}

// Whether the session at `address` is served a Carry Home in `place` at all, whatever walk
// reaches it: what tells one no step lists (walkedTo) from one served none.
function offered(address, place, served) {
    return servedWith(served(`row:${place}:${address}`)?.acts, HOME) !== undefined;
}

// The node's ask `served` names, or null for anything but a carry of a
// quest to a machine.
function asked(served) {
    const quest = String(served?.quest ?? "");
    const to = String(served?.to ?? "");
    if (served?.ask !== "carry" || !QuestId.shaped(quest) || !MACHINE.test(to)) {
        return null;
    }
    return { ask: "carry", quest, to };
}

// How the node's answer to it ended: `{ done: true }` once the carry has
// ended carried, else `{ done: false, why }` with the node's own words
// for its refusal, or `said`'s where it gave none or never answered.
function ended(answer, said) {
    if (answer === null || answer === undefined) {
        return { done: false, why: said.unanswered ?? "" };
    }
    if (answer.carried?.state === "done") {
        return { done: true };
    }
    const why = answer.error?.message;
    return { done: false, why: typeof why === "string" && why !== "" ? why : said.unread ?? "" };
}
