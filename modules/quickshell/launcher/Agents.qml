// pi's sessions, a collection: every pi running in a window, the one used
// last first, each named by the quest it has loaded and beside it its
// address, whether it's working, waiting on Joel or its turn in the
// machine's queue (Jobs.qml), what it spent today as spend-watch says
// (SpendWatch.qml), never while the screen is shared, and the folder it
// works in.
// Return goes to its window; the right arrow steps into what's known of it,
// each fact a row Return copies: its quest, its addresses, when it started,
// what it spent today and what of that its councils and fleets cost, the
// heavy work it has running or waiting, what it works on and what it
// hears. What runs, and
// how each is doing, is Sessions.qml's.
//
// Sessions on the realm's other machines are in the same list, drawn the
// same, their machine leading the note (VKCF3Z, 2026-10-29, G8 of
// mycelium's plan), in the one order every list of sessions keeps
// (the agents daemon's standing.rs): those needing Joel, then those working, in line,
// listening and paused, then those parked, this machine's first in each,
// then the others by when each last changed. Go To joins one elsewhere
// through its node; one on a machine out of reach stays, dimmed, saying
// so, and does nothing. One parked has given its memory back until it's
// wanted (Sessions.parked), so Return wakes it in its own window, and
// talking to it wakes it too.
//
// Each session sits under the one orchestrating it, a step in, and two
// under that one's orchestrator, with no line or box: the step alone says
// it, and an orchestration stands where its most urgent row would
// (QEST-20261026-15J7N3's agents-tree-look.md). Only typing ranks, so
// while Joel types every row is at no depth, its orchestrator's address
// leading its note, as a row that arrives while the list is open is
// (Steady.js). An orchestrator says what its whole orchestration spent
// today, as spend-watch sums it by quest, and its drawer what of that was
// its own and its sessions'. Those closed stand at the tree's end,
// dimmed, the one last live first, and Return reopens one where it left
// off (VKCF3Z, 2026-11-07 [9a4b1dd0]), so the tree is the one place an
// orchestrator is listed. After the tree, Budgets steps in to how each
// budget the sessions draw on stands, as AI spend lists them.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import KeyTimes
import "../Fuzzy.js" as Fuzzy
import "../HeardOf.js" as HeardOf
import "../Places.js" as Places
import "../QuestId.js" as QuestId
import "../Rehearsals.js" as Rehearsals
import "../SessionTalks.js" as Said
import "../When.js" as When
import "ActsSaid.js" as ActsSaid
import "AnswerIds.js" as AnswerIds
import "AnswersUngiven.js" as AnswersUngiven
import "CarryBack.js" as CarryBack
import "Cloud.js" as Cloud
import "ForYouAsks.js" as ForYouAsks
import "KeysServed.js" as KeysServed
import "Landed.js" as Landed
import "Moment.js" as Moment
import "Mycelium.js" as Mycelium
import "Numbers.js" as Numbers
import "Openings.js" as Openings
import "Order.js" as Order
import "Presented.js" as Presented
import "Pressed.js" as Pressed
import "ReopenTally.js" as ReopenTally
import "SessionDrawer.js" as SessionDrawer
import "SessionRow.js" as SessionRow
import "SpendDrawer.js" as SpendDrawer
import "Sprouting.js" as Sprouting
import "StartSaid.js" as StartSaid
import "StartsStopped.js" as StartsStopped
import "TalkAnswers.js" as TalkAnswers
import "TalkReceipts.js" as TalkReceipts
import "TalkSentOn.js" as TalkSentOn
import "TalkTo.js" as TalkTo
import "Wheres.js" as Wheres
import "Wanted.js" as Wanted

Provider {
    id: provider

    what: Words.of("agents").what

    // Named, and found, as the vocabulary says (Words.qml): its tasks,
    // helpers and spend are its parts there.
    collection: Words.collection("agents")
    // A node not answering is said where he stands, in the ask's place (MyceliumPlaces).
    heading: places.headSaid


    // Agents as the daemon serves it: eight parts at its top, each stepping
    // to a place watched while it's held, and ahead of the step once the
    // selection has rested on its row, a cell's page among them
    // (MyceliumPlaces.qml, modules/agents/contract/README.md). Nothing
    // here sorts, words or lays out a cell (Joel, 2026-11-10: "the daemons
    // need to be the data layer, and they need to serve the launcher").
    MyceliumPlaces {
        id: places

        maker: provider
        open: provider.opened()
        shutPace: provider.shutPace
        actMade: (ready, key, one, row) => provider.placeAct(ready, key, one, row)
        lent: ours => provider.lentTo(ours)
        lenderOf: name => provider.source(name)
        leads: row => provider.placeLeads(row)
        returns: (row, acts) => provider.placeReturns(row, acts)
        under: row => provider.placeUnder(row)
        also: place => provider.placeAlso(place)
        worded: (row, ready) => provider.keptMarked(
            SessionRow.worded(row, provider.topSaid, ready.actsOf))
        pressSaid: line => Report.say(line)
        stepSaid: line => Report.say(line)
    }
    // The launcher's own rows the top stands in are made again as they change.
    onLandedChanged: places.lentMoved()
    onStartNewWorkChanged: places.lentMoved()
    onSpecChanged: places.lentMoved()
    // A page's row of a landing stands on Landed's own, held as the daemon tells it.
    onLandedMovesChanged: Qt.callLater(places.lentCame)
    onLandedDayMovesChanged: Qt.callLater(places.lentCame)
    // A closed orchestrator served no act holds only its talks, and is a line while it
    // has none (MyceliumPlaces.qml's beneath): it's made again as its talks come or go.
    onTalksMovesChanged: places.underMoved()
    onSaidToChanged: places.underMoved()

    // An act of a served row that is the shell's own to do, in its own
    // making, or null for one sent as served: the ask a cell waits on,
    // answered as For You answers it; Wake, since a cell asleep in pi's host
    // wakes only as the shell views it; Reopen, a machine's Start a Session
    // Here and Update It, and Pause All Agents, each done as it is today;
    // and those the top's rows had before.
    function placeAct(ready, key, one, row) {
        return placeAnswer(ready, key, one, row) ?? placeWake(one) ?? placeReopen(one, row)
            ?? placeClosed(ready, key, one, row) ?? placeMachine(one) ?? placePauseAll(one)
            ?? topTalk(ready, key, one, row) ?? topGoTo(one)
            ?? topCarryBack(ready, key, one, row) ?? topLetStart(ready, key, one);
    }

    // Reopening opens a window, which the daemon doesn't, so it serves no
    // Reopen (the seam's lens of the ended): the shell leads with its own on
    // a session there is to reopen, unless its folder is gone, and on an
    // ended cell that says the folder it ran in. The act it leads with
    // carries the session as an ask would, read here and never sent.
    readonly property string reopens: "verb:agents:to-reopen:one"
    readonly property string reopensAll: "verb:agents:to-reopen:all"
    function placeLeads(row) {
        const held = row?.held ?? {};
        // Reopen Them All is served as a row with no act, since the daemon
        // can do none of it: its one act is the shell's.
        if (row?.kind === "act" && held.act === reopensAll)
            return { key: reopensAll, ask: { ask: "reopen" } };
        if (row?.kind === "closed-orchestrator")
            return closedLeads(held.closed);
        const session = String(held.session ?? "");
        if (row?.kind !== "cell" || held.standing !== "ended" || session === "")
            return null;
        const may = held.reopen ? Sessions.reopenRows[session]?.gone !== true
            : String(held.folder ?? "") !== "";
        return may ? { key: reopens, ask: { ask: "reopen", session: session } } : null;
    }
    // What Reopen brings back: the session as Sessions offers it, read as
    // it's pressed, or for an ended cell the node still holds what its row
    // says of it, opened here in the folder it ran in, as Recent's was.
    function reopened(row) {
        const held = row?.held ?? {};
        if (held.reopen)
            return Sessions.toReopen.find(one => one.id === held.session) ?? null;
        return {
            id: String(held.session ?? ""),
            address: String(held.address ?? ""),
            name: String(row?.name ?? ""),
            quest: held.quest,
            cwd: String(held.folder ?? "")
        };
    }
    // A folder gone since its row was listed is said once the launcher
    // opens next, never as a notice.
    function reopenGone(cwd) {
        const home = Sessions.home;
        const homely = cwd === home || cwd.startsWith(`${home}/`)
            ? `~${cwd.slice(home.length)}` : cwd;
        provider.launcher?.tellOnOpen([[homely,
            String((Words.of(reopens).said ?? {}).isGone ?? ""), Theme.alert]]);
    }
    // Every session to reopen whose folder is still there, each back where
    // it sat, and how it went said once the launcher opens next
    // (ReopenTally.js).
    function reopenAll() {
        const said = Words.of("agents:to-reopen").said ?? {};
        Sessions.reopenThemAll(Sessions.toReopen
            .filter(one => Sessions.reopenRows[one.id]?.gone !== true), now => {
            const [gone, reopened] = ReopenTally.told(now, said);
            provider.launcher?.tellOnOpen([[...gone, Theme.alert], reopened], false,
                "reopen them all");
        });
    }
    // A closed orchestrator at rest under Orchestrations is served with no
    // act and its record, which the shell reopens it from: Reopen, or Start
    // Afresh in its quest's start folder where the folder it ran in is gone
    // (Orchestrators.qml's goneFrom), and neither where that's gone too.
    function closedLeads(one) {
        const gone = one ? source("orchestrators")?.goneFrom(one) ?? null : null;
        if (!one || (gone !== null && !gone.afresh))
            return null;
        return { key: `verb:orchestrator:${gone === null ? "reopen" : "afresh"}`,
            ask: { ask: "reopen" } };
    }
    // What a closed orchestrator holds beyond its act: its talks, as Talk's field lists
    // them on a cell's page, each read whole in its drawer, so what he said to one and
    // what it answered is read without reopening it (B3QV1X, 3eb1d1e1), and whether it
    // has none, which one served no act is a line by. Null for any other row, which
    // holds what the daemon serves it.
    function placeUnder(row) {
        const closed = row?.held?.closed;
        if (!closed)
            return null;
        const said = talking(closed.address, row.name ?? "");
        return { rows: acts => acts.concat(said.rows()), none: () => !said.any() };
    }
    // What a cell's page holds beyond what the daemon serves of it: the words of his
    // kept for it while it lives on a machine this one only hears of, each a row read
    // and copied, and last the act that lets them go (keptRows, sessionAct's forget).
    // None for any other place, and for a cell nothing is kept for.
    function placeAlso(place) {
        const session = String(place).startsWith("cell/")
            ? sessionAt(String(place).slice("cell/".length)) : null;
        if (session === null || keptFor(session.address).length === 0)
            return [];
        return keptRows(session).concat([sessionAct(session, "forget")]);
    }
    // A cell's row as served where words of his are kept for it so: its side led by
    // the mark of them (HeardOf.js's marked). Any other row as it is.
    function keptMarked(row) {
        const address = row?.kind === "cell" ? String(row.held?.address ?? "") : "";
        if (address === "" || keptFor(address).length === 0)
            return row;
        return Object.assign({}, row,
            { side: HeardOf.marked(row.side, Words.of("agents:machine").said, true) });
    }
    function placeClosed(ready, key, one, row) {
        const closed = row?.held?.closed;
        if (!/^verb:orchestrator:(?:reopen|afresh)$/u.test(one.key) || !closed)
            return null;
        const orchestrators = source("orchestrators");
        // The key its row is made with, which is its thing's wherever it's listed: at rest
        // under Networks and found by typing alike, so both read as reopening once
        // either is reopened, and Return on the other starts no second.
        const drawn = KeysServed.keyMade(row, key, ready.servedBy);
        return thing({
            key: `${one.key}:${closed.address}`,
            verb: Words.verb(one.key),
            name: Words.name(one.key),
            glyph: Words.glyph(one.key),
            hue: "action",
            run: () => {
                const afresh = orchestrators?.goneFrom(closed)?.afresh ?? null;
                if (afresh !== null)
                    afresh();
                else if (orchestrators)
                    provider.reopenNow(closed, orchestrators, drawn);
            }
        });
    }
    function placeReopen(one, row) {
        if (one.key !== reopens && one.key !== reopensAll)
            return null;
        const all = one.key === reopensAll;
        return thing({
            key: all ? one.key : `${one.key}:${row?.held?.session ?? ""}`,
            verb: Words.verb(one.key),
            name: Words.name(one.key),
            glyph: Words.glyph(one.key),
            hue: "action",
            later: true,
            run: () => {
                const lost = all ? null : provider.reopened(row);
                if (all)
                    provider.reopenAll();
                else if (lost !== null)
                    Sessions.reopen(lost, cwd => provider.reopenGone(cwd));
            }
        });
    }

    // Start a Session Here and Update It, on a machine's page, as Machines
    // does each today: a start opens its window here and an update is
    // asked of the machine's realm's node, neither of the agents daemon.
    // Null for a machine Machines doesn't list, whose act is sent as served.
    function placeMachine(one) {
        const does = ({
            "verb:machines:start": "startHere",
            "verb:machines:update": "updateIt"
        })[one.key];
        if (does === undefined)
            return null;
        const machines = source("machines");
        const record = (machines?.records ?? [])
            .find(each => each.name === one.ask?.machine) ?? null;
        return record === null ? null : machines[does](record);
    }

    // Pause All Agents is the safe word's own row, since its daemon takes
    // the ask only from this shell and its row arms, asks and says how it
    // went (modules/pineapple/SafeWord.qml).
    function placePauseAll(one) {
        return one.key === "agents:pause-all"
            ? provider.launcher?.resolved?.(one.key) ?? null : null;
    }
    // A cell's Answer is the shell's to make, and never sent as served: the daemon serves
    // it as a step into the cell's page, which answers nothing. While the shell's own
    // record of its session hasn't come, as in the shell's first moments, where the row is
    // the daemon's and listed ahead of it, Return goes to the cell by its address: a Go To
    // that finds its session as it's pressed and says so where none has come (topGoTo),
    // which is all a Return can do of a session it knows nothing of. Left as served until
    // then, the foot said Answer and a Return stepped into its page (B3QV1X's ruling,
    // 2026-12-14). What it's made of is kept with the row (answersKept), since the
    // session, what it asks and the row each come to the shell apart, so the row is made
    // again as any of them comes (answersCome).
    function placeAnswer(ready, key, one, row) {
        if (one.key !== "verb:agent:answer")
            return null;
        const address = String(row?.held?.address ?? "");
        const made = answerMade(address);
        Mycelium.noted(answersKept, ready.place, key, { address: address, line: made });
        if (made === "unheard")
            return sessionAct({ address: address, unheard: true }, "switch");
        // One whose ask his words here can't answer, a question with no choices to pick,
        // is gone to, where it asks, its question in sight on its row: one Return answers a
        // session however it asks (Joel, 19 November), and a step into its page answers none.
        const asking = sessionAt(address);
        return made === "answers" ? sessionAct(asking, "talk", one.key)
            : sessionAct(asking, "switch");
    }
    // What the Return of the cell at `address` is made of now (Mycelium.js's answerMade).
    function answerMade(address) {
        const asking = sessionAt(address);
        return Mycelium.answerMade(asking !== null, asking !== null && answerable(asking));
    }
    // The served act Return does on a cell that leads with its answer and is gone to instead,
    // as placeAnswer makes it, "" for every other row: its drawer's line names that one by
    // ↵, where it said Answer over a foot saying go to (a hand run, 2026-12-14). One whose
    // session hasn't come is gone to as well, so its line says Go To until it has. Read
    // as the Return is made (answerMade), so the two can't say otherwise of one moment.
    function placeReturns(row, acts) {
        if (acts[0]?.key !== "verb:agent:answer")
            return "";
        return answerMade(String(row?.held?.address ?? "")) === "answers" ? ""
            : "verb:agent:switch";
    }
    // The rows that lead with an answer, by the place and the key each was made at, each
    // with its session's address and what its Return was made of (placeAnswer).
    readonly property var answersKept: ({})
    // Those whose Return would be made of something else now are let go with their acts,
    // so each is made again as it's next read, its Return what the session asks of him and
    // its drawer's line the same: the sessions' first hearing lets every row go
    // (onHeardChanged), but a session heard after the rest came to a row nothing made
    // again. Only one whose session was unheard was kept, so a row made with its session
    // heard and what it asks not yet come, which the daemon tells on another link, stood
    // as a Go To under a drawer saying Answer until the daemon next told the row (a check
    // on niri, 2026-12-15). One its place holds no more is forgotten, so a cell that
    // ended unheard is kept for no longer than its row is.
    function answersCome() {
        const turned = Mycelium.forgot(answersKept, (one, place, key) =>
            places.holds(place, key) ? provider.answerMade(one.address) : null);
        let gone = 0;
        for (const [place, keys] of turned)
            gone += places.remadeAt(place, keys);
        if (gone === 0)
            return;
        // A row made again for its Return alone says the line it said before, which tells
        // the launcher nothing (Provider.qml's changedTo), and one found by typing is in
        // no list of the top's. Said here, or the launcher listed the row it had, its foot
        // saying go to, until his next key.
        Report.say(`rows let go as what their answer is made of came: ${gone}`);
        provider.changedWhy = "its own rows";
        provider.changed();
        provider.changedWhy = "";
    }
    function placeWake(one) {
        if (one.key !== "verb:agent:wake")
            return null;
        const asleep = sessionAt(String(one.ask?.address ?? ""));
        return asleep ? sessionAct(asleep, "wake") : null;
    }

    // The launcher's own row for a step the daemon serves to a place of the
    // launcher's (Mycelium.ours): one of Agents' own, another collection's
    // whole row, or the row that collection has for one thing by its id, as
    // its own place serves it; null where the launcher holds none, as for
    // a quest ended, which Quests lists only once it's searched for. A
    // landing is one of Landed's own rows, held only while it is of the
    // last day or of the day he is in: what a page's row of it holds is
    // read as it's stepped into, so it is made no sooner than Landed's is.
    function lentTo(ours) {
        if (ours.own !== undefined)
            return ({ landed: landed, start: startNewWork, spec: spec })[ours.own] ?? null;
        if (ours.landing !== undefined)
            return landingRecord(ours.landing) === null ? null
                : { verbs: () => landingRow(ours.landing)?.verbs?.() ?? [] };
        if (ours.place !== undefined)
            return provider.launcher?.resolved?.(ours.place) ?? null;
        const held = source(ours.collection);
        if (ours.quest !== undefined)
            return held?.served?.rowAt(`row:quests:${ours.quest}`) ?? null;
        if (ours.repository !== undefined)
            return held?.served?.rowAt(`row:code:${ours.repository}`) ?? null;
        if (ours.budget === undefined)
            return provider.launcher?.resolved?.(ours.collection) ?? null;
        // A budget is a row of the place AI Spend reads now, the quiet one
        // while the screen is shared, which holds no budget.
        const spent = held?.place ?? null;
        return spent?.rowAt?.(`row:${spent.place}:budget:${ours.budget}`) ?? null;
    }
    // An act's name by its key, as the words say it: the key back where
    // they don't know it. A function of the provider's, so making a row
    // makes no closure to ask it by.
    function topSaid(key) {
        return Words.name(key);
    }

    // The realm's node, asked only Carry Back (CarryBack.js), on a
    // connection of the shell's own, since the node carries a quest only
    // for the person's own login and tells that by who asks. Nothing of it
    // is watched.
    Daemon {
        id: node

        socket: Quickshell.env("XDG_RUNTIME_DIR") && Sessions.realm !== ""
            ? `${Quickshell.env("XDG_RUNTIME_DIR")}/mycelium/${Sessions.realm}.sock` : ""
        kind: "carry"
        readBy: "carries"
        live: false
        connects: socket !== ""
    }

    // Landed's rows are kept as the shell starts, in Agents' turn of it
    // (Launcher.qml's warmNext).
    onWarmingChanged: {
        if (!provider.warming)
            return;
        landedWarming.from = 0;
        landedWarming.start();
    }

    // A row an opening made before the sessions were heard, in the shell's
    // first moments or while the node was down, took the acts the shell
    // makes of a session (its answer, its Wake, its Talk) with no session
    // known, and nothing made it again until the daemon next told the row
    // (the round on #9124). As the sessions are first heard, the rows made
    // by then are let go, so each is made again with its session known as
    // it's next read. Its Go To needs none of this, finding its session as
    // it's pressed (topGoTo). A session that comes later than the rest has the
    // rows owed its answer made again as it comes (answersCome).
    Connections {
        target: Sessions

        function onRunningChanged() {
            provider.answersCome();
            provider.keptMoved(true);
        }
        // He's been to it, by whichever road, so For You holds it no more.
        function onVisited(address) {
            startsLeft.visited(address);
        }

        function onParkedChanged() {
            provider.answersCome();
            provider.keptMoved(true);
        }

        function onHeardChanged() {
            if (!Sessions.heard)
                return;
            // Only now is a session with no row one whose row is gone (keptMoved).
            provider.keptMoved(true);
            const early = places.remade();
            if (early > 0)
                Report.say(`rows let go as the sessions were heard: ${early}`);
        }
    }

    // Landed's rows are kept as the shell starts too, a few milliseconds a
    // frame while the launcher's shut, so the first step through Landed
    // finds them kept, as every later one does. Made by that step instead,
    // each of Joel's first To Try Returns after a switch made all 2,600 of
    // them, 350 to 376 ms of its work against 34 to 50 for each later one
    // (his journal, 2026-11-15). The launcher open, it waits: what it hasn't
    // kept by then is made as it's wanted, as before.
    Timer {
        id: landedWarming

        property int from: 0
        readonly property real budget: 8

        interval: 16
        repeat: true
        onTriggered: {
            if (provider.launcher?.open)
                return;
            const began = KeyTimes.now();
            const all = provider.landings;
            const kept = provider.landedKept(String(Calendars.today ?? ""));
            let at = from;
            while (at < all.length && KeyTimes.now() - began < budget) {
                kept(all[at]);
                at += 1;
            }
            from = at;
            if (at < all.length)
                return;
            stop();
            Report.say(`landings kept as the shell started: ${all.length}`);
        }
    }

    // Talk to It on a served row, asking for Joel's words as the tree's
    // Talk does, then sending the daemon's ask with them; null for any
    // other act, which is served whole.
    function topTalk(ready, key, one, row) {
        if (one.key !== "verb:agent:talk" || !one.ask)
            return null;
        // One asking Joel something he can answer here gets the tree's own Talk, which shows
        // what it asks and answers it, as its inbox goes unread until its ask ends.
        const asking = provider.sessionAt(one.ask.address);
        const act = TalkAnswers.topTalkAct(provider.isVoid(one.ask.address),
            !!asking && provider.answerable(asking));
        if (act === "line")
            return provider.lineOpened(KeysServed.keyServed(one.key, ready.servedBy));
        if (act === "answer")
            return provider.sessionAct(asking, "talk");
        const whom = talkedTo(ready, row);
        const talk = provider.talking(one.ask.address, whom);
        return thing({
            key: KeysServed.keyServed(one.key, ready.servedBy),
            verb: Words.verb(one.key),
            name: Words.name(one.key),
            glyph: Words.glyph(one.key),
            hue: "action",
            ask: Words.of(one.key).ask ?? "",
            chip: row.name ?? "",
            // Kept by whom it goes to until its talk is delivered, as the tree's Talk kept
            // them, so a switch of the shell loses nothing he was typing.
            draft: String(one.ask.address).toUpperCase(),
            state: () => provider.told,
            talks: talk.talks,
            talkRead: talk.read,
            heard: talk.heard,
            given: words => {
                const text = words.trim();
                if (text === "")
                    return undefined;
                // Its session came to live where no words reach it since the row was
                // served: they go nowhere, and stay in the field (wordsStay).
                if (provider.livesOn(one.ask.address) !== "")
                    return provider.wordsStay(one.ask.address, "a served Talk");
                // Its answer is judged as a talk's too (Sessions' refusedTalk), the row
                // itself saying a refusal as any served act's is said.
                ready.asked(key, Object.assign({}, one, {
                    ask: Object.assign({}, one.ask, { text }),
                    heard: answer => Sessions.refusedTalk(one.ask.address, text, answer)
                }));
                talk.said(text);
                provider.told = (Words.of("orchestrators").said ?? {}).sent
                    ?.replace("{name}", whom) ?? "";
                return undefined;
            }
        });
    }
    // Whom a served row's Talk is with, by name: the row's own where the
    // row is the cell, and its page's head where the Talk is a row of the
    // cell's page, which is named for the act, so an answer there is said
    // to be the cell's and never Talk's.
    function talkedTo(ready, row) {
        const named = String(row?.name ?? "");
        if (row?.kind !== "act")
            return named;
        return String(ready?.held[`head:${ready.place}`]?.head?.name ?? "") || named;
    }

    // Let Them Start lifts Joel's stop on agents' starts, so only his own
    // Return in the launcher asks it (StartsStopped.mayLift). Null for any
    // other act.
    function topLetStart(ready, key, one) {
        if (!StartsStopped.lifts(one))
            return null;
        return thing({
            key: KeysServed.keyServed(one.key, ready.servedBy),
            verb: Words.verb(one.key),
            name: Words.name(one.key),
            glyph: Words.glyph(one.key),
            hue: "action",
            stays: true,
            run: () => provider.letThemStart(ready, key, one)
        });
    }

    function letThemStart(ready, key, one) {
        const launcher = provider.launcher ?? null;
        if (!StartsStopped.mayLift(launcher)) {
            const outside = (Words.of("agents:starts-stopped").said ?? {}).outside ?? "";
            launcher?.walkRefused(outside);
            // Only the journal says it, as a refused sprout's is: a notice
            // would let any program put one on his screen.
            console.info(`launcher: agents' starts weren't let start: ${outside}`);
            return;
        }
        ready.asked(key, one);
    }

    // Carry Back on a carry under Carried is the shell's, asked of the
    // realm's node, never the daemon (CarryBack.js): its row reads as
    // carrying back until the node says the carry has ended, and a refusal
    // is said in place in the node's own words, both on the row keyed as
    // ReadyRows keyed it from its record's key. Null for any other act.
    // Every Carry Back is taken here, its ask as served, and CarryBack.carry
    // sends only the carry it rebuilds from it, refusing one that isn't:
    // left null for an ask that isn't a carry, the act fell through to
    // ReadyRows' own row, whose Return asked the daemon it whole
    // (council-20261130T163541066-000002, F1).
    // Carry Home inside an orchestration is served on an act's own row,
    // whose key and name every such row shares, so its session's row is
    // the one that reads as carrying and is named, as on its own step:
    // the session at the address served beside the ask, where the shell
    // holds one.
    function topCarryBack(ready, key, one, row) {
        if (one.key !== "verb:carry:back" && one.key !== "verb:agent:carry")
            return null;
        const session = one.key === "verb:agent:carry" ? sessionAt(one.ask?.address) : null;
        const its = session ? { row: { name: session.title },
            shown: `agent:${session.address}` } : { row };
        return thing({
            key: KeysServed.keyServed(one.key, ready.servedBy),
            verb: Words.verb(one.key),
            name: Words.name(one.key),
            glyph: Words.glyph(one.key),
            hue: "action",
            stays: true,
            note: CarryBack.sends(one.ask, Words.of(one.key).said ?? {}),
            run: () => provider.carryBack(Object.assign({ key, ask: one.ask,
                daemon: ready.servedBy }, its,
                one.key === "verb:agent:carry" ? { home: homes() } : {}), one.key)
        });
    }

    // This machine, as the node names it on a session it says is here,
    // read from the shell's own watch of the node: where Carry Home may
    // send a quest, and nowhere else (CarryBack.carry). None where the
    // node holds no session here, so nothing is carried.
    function homes() {
        const home = Sessions.machineByNode();
        return home === "" ? [] : [home];
    }

    // The carries asked of the node and not yet answered, by quest and
    // machine, so none is asked twice while it runs (CarryBack.carry).
    readonly property var carriesAsked: ({})

    // `served` carried as its act `verb` words it: Carry Back on a carry,
    // or Carry Home on a session of a quest on another machine, whose
    // foot says where it went once the node has carried it, as the
    // launcher next opens if it's shut by then. Only Joel's own Return
    // carries, as only his starts new work (Sprouting.fromJoel): the node
    // takes whatever the shell asks for his own, so a walk from outside
    // is told why and only the journal says it.
    function carryBack(served, verb) {
        const asked = Object.assign({ asking: carriesAsked }, served);
        CarryBack.carry(asked, Words.of(verb).said ?? {}, {
            own: () => Sprouting.fromJoel(provider.launcher ?? null),
            outside: why => {
                provider.launcher?.walkRefused?.(why);
                console.info(`launcher: a hypha wasn't carried: ${why}`);
            },
            becomes: (shown, side, name, doing, until) =>
                provider.becomes(shown, side, name, doing, until),
            refused: (shown, why, named) => provider.refused(shown, why, named),
            find: (asked, answered) => node.find(asked, answered),
            says: tells => provider.launcher?.tellOnOpen(tells),
            settled: () => provider.launcher?.heldAgreed?.([provider])
        });
    }

    // Carry Home on a session's own row: its quest carried to this machine
    // from the one it runs on, in one press, whoever started it there
    // (Joel, 2026-12-08, told to type the node's command: "why are you
    // telling me to type commands in windows?"). The ask is the one its
    // row was served (row.rs's act), sent to the node by the shell itself
    // as Carry Back's is, and its row reads as carrying home until the
    // node answers, a refusal said on it in the node's own words: a quest
    // whose sessions run on two machines is the node's to refuse.
    // `served` is the ask its act was made with, so what its row said it
    // sends is what goes.
    function carryHome(session, served) {
        carryBack({
            row: { name: session.title },
            shown: `agent:${session.address}`,
            ask: served,
            home: homes()
        }, "verb:agent:carry");
    }

    // The ask a session's row was served with its Carry Home, as its row
    // stands now; undefined where it serves none.
    function carryServed(session) {
        return CarryBack.servedWith(rowsKind?.held?.[`row:agents:${session.address}`]?.row?.acts,
            "verb:agent:carry");
    }

    // Go To on a served orchestration is the shell's, as a session's own is
    // (sessionAct), since only the shell moves niri's focus (acts.rs): asked
    // of the daemon, it answered nothing and said it couldn't
    // (moves-keep-their-window, 2026-11-13). Close is the daemon's, served
    // saying what stays (ReadyRows.js's asking). Null for any other act, or
    // one naming no session.
    //
    // A session not heard as the row is made has the shell's Go To all the
    // same, which finds its session as it's pressed (sessionAct's current):
    // left the daemon's, it did nothing for as long as the row stood, and a
    // row is made once and kept, ahead of any opening or by one in the
    // shell's first moments. Letting every row go as the sessions were first
    // heard (onHeardChanged) made those again, but not the acts of a row he
    // had stepped into by then, which stayed dead until he stepped out and
    // in, nor a row made for a session heard later than the rest (the round
    // on #9133; the first measured in the lab, 2026-12-09).
    function topGoTo(one) {
        if (one.key !== "verb:agent:switch")
            return null;
        const address = String(one.ask?.address ?? "");
        if (address === "")
            return null;
        return sessionAct(sessionAt(address) ?? { address: address, unheard: true }, "switch");
    }

    function opened() {
        const launcher = provider.launcher;
        return !!launcher && (launcher.open || launcher.cataloguing);
    }

    // Whether its own rows after its sessions' are read now: at home, which
    // shows them, walked from outside, or held in Agents, or in one of the
    // `others` places that read them. A stopgap until the agents daemon
    // makes them ready (Fri 13 Nov), so a chord into another place makes
    // none.
    function readable(others) {
        const launcher = provider.launcher;
        if (!launcher || typeof launcher.wants !== "function")
            return opened();
        return Wanted.readAt({ cataloguing: launcher.cataloguing, open: launcher.open,
            held: launcher.held, becoming: Object.values(launcher.becoming ?? {}),
            typing: launcher.typing, entering: launcher.entering ?? null,
            viewing: launcher.viewing ?? false },
            [provider].concat(others));
    }
    // Held as a bool, so a step made again while it stays readable remakes
    // none of them: each change to Agents remakes the steps held
    // (Launcher.qml's relive), and read as the function, every new step
    // made Landed, Recent and Start again (LR3WMN, 2026-11-12).
    readonly property bool readNow: readable([])
    // Sessions to Reopen is read in Now too, whose For You draws it; the
    // rest aren't, since Now shows none of them. Now is the source named
    // "on" (home.nix): asked for as "now", it was never found, so held in
    // Now none were read, and each step out to home made all of them
    // again, 47 to 72 ms of Joel's (2026-11-21, 13:13).
    readonly property bool reopenRead: readable([source("on")])
    // Asleep in a kept opening's waking until its turn, like any source
    // home's rows read (Launcher.qml's wakingOrder), so its own are read
    // as it wakes, after the open's turn: in a slice of its own when Now's
    // takes up the slice's budget, in Now's when Now's is short.
    readsHome: true

    // Agents' own rows (toReopen, landed, start, startNewWork and
    // budgets), as each was last made while anything could read it
    // (readable): at home, in Agents, or its catalogue walked, and Sessions
    // to Reopen in Now too (reopenRead). Shut,
    // or opened into another place, nothing does, so
    // each gives what it last made and reads nothing else, and a change
    // nobody sees makes none of them. Joel's shut launcher made 312
    // of Agents' rows in 240 s (YQZGPC, 2026-11-10). Read again, each is
    // kept while everything it's made from is as it was (keptAlike), so
    // an opening or a step out of Now makes one again only if that changed
    // while nothing read it: each - out of Now made 4 to 6 of them anew as
    // home was held, 47 to 72 ms of Joel's (2026-11-21, 13:13). Budgets
    // is kept by AI spend's row it's made of, and Spec by what
    // cadence-spec's head says, since each is another place's. For
    // You's (forYou)
    // are made shut too, since the tray counts what waits there, but only
    // as a landing comes, goes or changes. A keeper (Provider.qml's), so
    // keeping one notifies nothing.
    readonly property var ownMade: keeper()
    function madeBefore(name) {
        return ownMade.rows[name]?.row ?? null;
    }
    // Made here and kept by its name while `parts` are as they were.
    function ownKept(name, parts, make) {
        return keptAlike(ownMade, name, parts, make);
    }

    // The daemon's rows of Agents, each record held by its key, its fields
    // under `row` (Y2YBTS's ready-rows.md), watched whether or not the
    // launcher's open, so it opens on rows already held. Shut, the watch
    // is paced (`shutPace`): the daemon holds back what moves and tells
    // it all in one line a pace, since a spend side ticking or a session
    // turning to listen moved a row about every three seconds, each line
    // waking the shut shell for nothing it shows (RO9YDD, 21 lines in 60 s
    // on 2026-11-11). Paced by the launcher, its Daemon asks again once the
    // opening's next frame is drawn,
    // the same watch is told at once what it held back, never every row
    // whole, so an opening draws from rows at most a pace old and is
    // brought up to now a frame later, its fill not waiting on the line.
    readonly property var rowsKind: rowsLink.item
    readonly property int shutPace: 10000
    // So an opening draws what it held then, and each change soon after
    // is it catching up: Agents opened just after sessions ended and one
    // began showed the ended dimmed on top and the one begun last.
    catchesUp: true
    // Its rows are the daemon's eight (the seam's top), so Quests, Queue, Runs, AI
    // Spend, Budgets and Spec are found by typing here, never listed after them. The one
    // row of the shell's own after them is his words that stand with no row, while any
    // do (keptStanding).
    partsListed: false
    LazyLoader {
        id: rowsLink
        active: !!Quickshell.env("XDG_RUNTIME_DIR")

        Daemon {
            id: agentsRows

            socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
            kind: ["row", "landed", "landed-days", "try", "want", "talks", "start"]
            watching: provider.opened() ? ({ place: "agents" })
                : ({ place: "agents", every: provider.shutPace })
            paced: provider.launcher
            ahead: provider.drawersWatched.concat(provider.landingDrawersAhead)
            answersWhole: true
            // A want bearing a rehearsal's mark is never held here either, so no row,
            // Talk or answer reads one (wantOf), and Sessions says it once for both.
            turnsAway: Rehearsals.turnedAway
            onTurnedAway: record => Sessions.rehearsalKeptOff(record)
            onHeard: (changed, gone) => provider.placed(changed, gone)
            // Told as it answers, and again as sharing changes, whether the
            // screen is shared, which only the shell knows from niri's
            // casts, so the daemon says no amount while it is.
            onStateChanged: {
                provider.tellSharing();
                // The starts kept are looked at again with the one saying
                // hello now, so a told it never answered is said again: the
                // records it serves come alike to those held through the
                // gap, so tell no change that would.
                if (state === "answering")
                    provider.sproutsKept(held);
            }
        }
    }
    // The day Joel is in under Landed, watched alone, each landing it
    // tells moving that day's rows (landingsOn); no watch at all while
    // he's in none, so what it held goes with it.
    readonly property var landedDayKind: landedDayLink.item
    LazyLoader {
        id: landedDayLink
        active: !!Quickshell.env("XDG_RUNTIME_DIR") && provider.landedDayIn !== ""

        Daemon {
            socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
            kind: ["landed"]
            watching: ({ place: provider.landedDayIn })
            answersWhole: true
            onHeard: () => provider.landedDayMoves += 1
        }
    }
    // His answers that reached nobody, watched alone. A daemon refuses whole a watch
    // naming a kind it doesn't know, its rows with it, so named among the rows' kinds
    // this one emptied Agents before a daemon from before the record (24 of the
    // desktop's cases, 2026-12-17), as it would after a revert of the daemon's half:
    // apart, such a daemon refuses this watch and nothing else. Paced as the rows'
    // watch is while the launcher is shut, since nothing shows a row then, and open
    // by this source's own following of the launcher (`launcherOpen`), where the
    // rows' watch still asks `opened`, which reads the launcher's own open and waits
    // to be moved off it.
    readonly property var ungivenKind: ungivenLink.item
    LazyLoader {
        id: ungivenLink
        active: !!Quickshell.env("XDG_RUNTIME_DIR")

        Daemon {
            socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
            kind: [AnswersUngiven.KIND]
            watching: provider.launcherOpen ? ({ place: "agents" })
                : ({ place: "agents", every: provider.shutPace })
            paced: provider.launcher
            answersWhole: true
            onHeard: () => provider.ungivenMoves += 1
            onTold: answer => provider.ungivenTold(answer)
        }
    }
    // That watch refused is said once a hello of its connection, never at each
    // opening that sends it again (AnswersUngiven.js's refusedOnce): until this a
    // refused watch said no line at all.
    property bool ungivenRefusalSaid: false
    function ungivenTold(answer) {
        const refused = AnswersUngiven.refusedOnce(answer, ungivenRefusalSaid);
        ungivenRefusalSaid = refused.said;
        if (refused.why !== null)
            console.info("launcher: the agents daemon refused the watch of answers that reached"
                + " nobody, so none is shown until a daemon that serves them starts: "
                + Presented.quoted(refused.why));
    }

    function tellSharing() {
        if (rowsKind?.state === "answering")
            rowsKind.ask({ ask: "sharing", sharing: Quiet.sharing });
    }
    Connections {
        target: Quiet

        function onSharingChanged() {
            provider.tellSharing();
        }
    }

    // Each session's row as last wrapped, by its record's key, for Now and
    // Ask, which show one (made). Plain, so keeping them notifies nothing;
    // `placings` says they moved.
    readonly property var wrapped: ({})
    // What each row was wrapped from, all but its order, so a row the
    // daemon tells again only for its place, as a session turning moves
    // every row after it, keeps its wrap: 96 of the 124 rows told in 90 s
    // on Joel's laptop moved only their order (2026-11-12).
    readonly property var wrappedFrom: ({})
    function wrapSign(served) {
        return served ? JSON.stringify(Object.assign({}, served, { order: 0 })) : "";
    }
    property int placings: 0
    // Says a session's talks moved, as the field showing them reads them.
    property int talksMoves: 0

    // Takes what the daemon said moved: each row's wrap let go where its
    // record is gone or says other than it was wrapped from. A drawer
    // moves no row. Its lists come through the signal converted, so
    // they're read by index.
    function placed(changed, gone) {
        const held = rowsKind?.held ?? {};
        const rowKey = key => String(key).startsWith("row:");
        const moved = [];
        for (let at = 0; at < changed.length; at += 1)
            moved.push(changed[at]);
        for (let at = 0; at < gone.length; at += 1)
            moved.push(gone[at]);
        // A landing's drawer told apart moves no landing, so it makes none
        // of Landed's rows again: its drawer, drawn, reads it as it comes.
        if (moved.some(key => /^landed(?:-days)?:/u.test(String(key))))
            landedMoves += 1;
        if (moved.some(key => String(key).startsWith("try:")))
            triesMoves += 1;
        if (moved.some(key => String(key).startsWith("talks:"))) {
            talksMoves += 1;
            for (const key of moved.filter(each => String(each).startsWith("talks:agents:"))) {
                receiptsHeard(String(key).slice("talks:agents:".length));
                sentOnArrived(String(key).slice("talks:agents:".length));
            }
        }
        if (changed.some(key => String(key).startsWith("start:")))
            sproutsKept(held);
        // What a session asks comes apart from its row, so a row made before it is made
        // again as it comes or goes.
        if (moved.some(key => String(key).startsWith("want:")))
            answersCome();
        if (!moved.some(rowKey))
            return;
        for (const key of moved) {
            if (wrappedFrom[key] !== wrapSign(held[key]?.row)) {
                delete wrapped[key];
                delete wrappedFrom[key];
            }
        }
        placings += 1;
    }

    // His answers that were let go with no ask left to bear them, as the daemon
    // serves each beside the wants (kind `answer-ungiven`, a record with no `row`,
    // so no row of Agents is made of one): what he was asked, by whom, what he
    // answered and why it reached nobody, the longest let go first
    // (AnswersUngiven.js). For You lists each to read (Now.qml's ungivenRow); it
    // asks nothing of him, so the watch that holds it is its own (ungivenKind),
    // and never the bell's (Sessions.qml).
    property int ungivenMoves: 0
    readonly property var answersUngiven: {
        void ungivenMoves;
        return AnswersUngiven.listed(ungivenKind?.held ?? {});
    }
    // Asks the daemon to clear those of `keys`, each a record's key whole, as he has
    // read them: `then` hears its answer, how many it read or why not, or null where
    // no daemon was there to ask. A key it cleared is served no more, so its row
    // goes as the watch tells it.
    function clearUngiven(keys, then) {
        if (!ungivenKind) {
            then(null);
            return;
        }
        ungivenKind.ask({ ask: "answer-ungiven-read", keys: keys }, then);
    }

    // The session a row is of, by its address, running or parked.
    function sessionAt(address) {
        return Sessions.running.find(one => one.address === address)
            ?? Sessions.parked.find(one => one.address === address) ?? null;
    }

    // A session's row of the daemon's, wrapped with what doing it needs:
    // its acts and drawer are read from its session as they're shown. None
    // for a session Sessions doesn't hold yet.
    function addressServed(served) {
        return String(served.row).replace(/^agent:/, "");
    }
    function sessionServed(served) {
        return sessionAt(addressServed(served));
    }
    function rowOf(key, held) {
        const served = held[key]?.row;
        if (!served || served.kind === "fold")
            return null;
        if (!(key in wrapped)) {
            const session = sessionServed(served);
            if (session === null)
                return null;
            wrapped[key] = sessionRow(session, served);
            wrappedFrom[key] = wrapSign(served);
        }
        return wrapped[key];
    }

    // Said as every row it shows moves, the sessions' and those after
    // them, so a step held in Landed loses a landing as it's read; and
    // only while they're wanted, so a change nobody sees refreshes
    // nothing. Wanted again, it says whatever moved meanwhile. The parts
    // it makes itself, Budgets and Spec, are said too, though listed as
    // parts, so a new head or axes from their daemons shows where it's held.
    // A place a step holds says its rows a round trip after it's held, so
    // each change in one says them again too (everything's `places.moved`).
    readonly property var everyRow: provider.wanted
        ? everything().concat([budgets, spec].filter(row => row !== null)) : null
    onEveryRowChanged: {
        if (everyRow !== null)
            changedTo(everyRow);
    }

    // How a session stands as the agents daemon's row says it, in the one
    // rule and order every list keeps (modules/agents/src/standing.rs), so
    // nothing here works it out a second way; "off" before it's said.
    function stateOf(session) {
        void placings;
        const served = rowsKind?.held?.[`row:agents:${session.address}`]?.row;
        return String(served?.held?.state ?? "off");
    }

    // Where a session stands in that order, as the daemon's row says it,
    // so Ask's pick keeps the order Agents lists in; after them all before
    // it's said (SessionRow.rankOf).
    function rankOf(session) {
        void placings;
        return SessionRow.rankOf(rowsKind?.held?.[`row:agents:${session.address}`]?.row);
    }

    // One of the vocabulary's words for a session, filled in.
    function word(key, fill) {
        let said = String((Words.of("agents").said ?? {})[key] ?? "");
        for (const name of Object.keys(fill ?? {}))
            said = said.replace(`{${name}}`, fill[name]);
        return said;
    }

    // What's said of a session elsewhere, in the vocabulary's words, its
    // machine by what the daemon's row of the session says it is called
    // (SessionRow.machineSaid), as that row's own note says it.
    function elsewhere(key, session, why) {
        const row = rowsKind?.held?.[`row:agents:${session.address}`]?.row;
        return SessionRow.elsewhereSaid((Words.of("agents:machine").said ?? {})[key], row,
            session.machine, why);
    }

    // Says why a Go To, a reopen or a start Joel pressed opened nothing, by
    // the session's name and `why` in the alert colour: in the foot at once
    // while the launcher's open, else by opening it on Agents to say so
    // (Launcher.qml's toldHere), since every act shuts the launcher before
    // it runs, and a why held for its next opening was told to nobody
    // (KP0L6A, 2026-11-24 [00902e94]): a press that did nothing, unsaid.
    // Only a Go To asked for this session moments ago opens it; any other
    // waits in the foot, and one a wake reopens is unsaid
    // (SessionRow.refusalTold). Not Provider's refused, which takes back a
    // row by its key. One asked from the void's line's thread (refusalQuiet)
    // is said there, on the thread's foot, so the launcher is told nothing
    // and stays shut: the why is only kept for goToFor to hand back.
    function refusedGoing(session, why) {
        const told = provider.refusalTold(session);
        if (told === "unsaid")
            return;
        const name = provider.footName(session);
        const said = provider.elsewhere(why, session);
        provider.refusedWhy = `${name}: ${said}`;
        provider.refusedSaid = said;
        if (provider.refusalQuiet)
            return;
        // One refused as an act asked from outside runs is the walk's to
        // hear, so it answers why rather than done (Launcher.qml's
        // walkRefused, which takes it only while a walk runs).
        provider.launcher?.walkRefused?.(provider.refusedWhy);
        provider.launcher?.tellOnOpen([[name, said, Theme.alert]]);
        provider.openedForPress(told);
    }
    // How a refusal of `session` is told (SessionRow.refusalTold).
    function refusalTold(session) {
        return SessionRow.refusalTold(session.address, { waking: Sessions.waking,
            goneTo: Sessions.goneTo, opened: provider.refusalOpened,
            walked: provider.goneWalked }, Date.now());
    }
    // The Go To an act asked from outside stamped, by when (Launcher.qml's
    // walking, read as Sessions stamps each): a program's walk, or the run
    // it left for the launcher to be gone, is no press of Joel's, so a
    // refusal of it never opens the launcher over what he types in
    // (SessionRow.refusalTold): one told as the act runs goes to the walk
    // and is dropped from the foot as a walked act's telling is, and one
    // that comes later waits in the foot for his next opening.
    property real goneWalked: 0
    // Opens the launcher on what the foot was just told, where `told` says a
    // Go To Joel pressed moments ago asked for it, once for that press.
    function openedForPress(told) {
        if (provider.refusalQuiet)
            return;
        if (told === "opens" && provider.launcher?.toldHere?.())
            provider.refusalOpened = Sessions.goneTo.at;
    }
    // The Go To press a refusal last opened the launcher for, by when it
    // was pressed, so that press opens it once (SessionRow.refusalTold).
    property real refusalOpened: 0
    // The last refusal said, as refusedGoing says it, so a Go To asked from
    // outside answers with the why it was given (goToFor), never one read
    // back from the launcher's foot, which its opening has taken.
    property string refusedWhy: ""
    // Its why alone, without the session's name, for the void's line's
    // thread, whose pinned step already names the session it goes to.
    property string refusedSaid: ""
    // Whether the Go To being asked right now came from that thread, which
    // says a refusal on its own foot and keeps Joel in it (goToFor's
    // `quiet`): true only while Sessions answers the press, so a refusal
    // that comes later, the line by then put away, is told as any other.
    property bool refusalQuiet: false
    // What a wake refused at once told while a thread asked (refusalQuiet),
    // the foot's name and words, until that press says whether it went.
    property var refusalKept: null

    // What the foot names a session by (SessionRow.footNameOf): its row's
    // name, else its quest's title, its address only when neither is known.
    function footName(session) {
        return SessionRow.footNameOf(provider.standingOf(session.address)?.name, session,
            presence => Sessions.named(presence).title);
    }

    // A session elsewhere that couldn't be joined, a hosted one with no
    // window to go to, or any the node couldn't tell, is said in the foot,
    // by its name (footName) in the alert colour, but for a viewer asked for
    // a moment ago, which nothing refused, where the act was pressed: at
    // once while the launcher's open, or else once it opens next, never as
    // a notice (VKCF3Z, 2026-11-07 [4a00987e]).
    Connections {
        target: Sessions

        // New work Joel started opens as soon as its session is up.
        function onRunningChanged() {
            provider.openSprouted();
        }

        // A Go To stamped while an act asked from outside runs is that
        // walk's, and no press (goneWalked).
        function onGoneToChanged() {
            if (provider.launcher?.walking === true)
                provider.goneWalked = Sessions.goneTo.at;
        }

        function onUnjoined(session) {
            provider.refusedGoing(session, session.reachable ? "unheld" : "unreached");
        }

        // Said by why it held, in words of its own (Sessions' unhosted),
        // plainly where it tells of a viewer opening or viewed, the alert
        // kept for a press that didn't view (SessionRow.viewedWhy). A
        // viewer opening or viewed, or opened beside a stray window holding
        // its name ("unowned"), went, so it's told without opening the
        // launcher over the window Joel went to.
        function onUnhosted(session, why) {
            const viewed = SessionRow.viewedWhy(why);
            if (viewed || why === "unowned")
                provider.launcher?.tellOnOpen([[provider.footName(session),
                    provider.elsewhere(why, session),
                    viewed ? Theme.text : Theme.alert]]);
            else
                provider.refusedGoing(session, why);
        }

        function onUnopened(session) {
            provider.refusedGoing(session, "unopened");
        }

        function onRefusedAfar(address, words, machine) {
            provider.refusedAfar(address, words, machine);
        }

        // A Wake refused or never answered whose row was becoming woken is
        // taken back at once, said as not done, rather than reading done for
        // as long as Becoming waits (a refused Wake read listening for
        // 30 s). Only a Wake: another steer refused meanwhile, a talk say, is
        // said as itself and leaves the Wake's row be (SessionRow.takesBack,
        // SessionRow.unsteered).
        function onUnsteered(session, why, act) {
            const called = provider.footName(session);
            const told = SessionRow.unsteered(provider.launcher,
                Words.of("agents:machine").said ?? {}, {
                act, actName: SessionRow.actName(act, Words.name), why,
                address: session.address, name: called === session.address ? "" : called,
                called, held: Boolean(provider.launcher?.becoming?.[`agent:${session.address}`]),
                quiet: provider.refusalQuiet
            }, Theme.alert);
            if (provider.refusalQuiet && told !== null)
                provider.refusalKept = told;
            // A Wake a Go To asked for is refused only once goTo has gone
            // back, so Sessions' waking no longer holds it: the press that
            // woke it is answered as any Go To's refusal is, rather than
            // reading done with the launcher shut (#6519's third review).
            // Its words are kept as refusedWhy too, so a link's Go To whose
            // wake was refused at once answers why, not "" (#6519's F147).
            if (act === "wake") {
                if (told !== null) {
                    provider.refusedWhy = `${told[0]}: ${told[1]}`;
                    provider.refusedSaid = told[1];
                }
                provider.openedForPress(provider.refusalTold(session));
            }
        }

        // A Go To's wake refused while its press decided, held then, is
        // answered once that press didn't go (Sessions' wakeRefusedAtOnce).
        function onWakeRefusedAtOnce(session) {
            provider.openedForPress(provider.refusalTold(session));
        }

        // A parked session Wake would reopen with no fence it can say,
        // which might bring it back looser than it ran, is left asleep and
        // said so, rather than as the node's refusal, which blames its
        // missing holder (#5901's F16). A Wake pressed here, whose row was
        // becoming woken, is taken back at once, as a refused Wake is, so
        // the row doesn't read listening until Becoming gives up on it.
        function onUnfenced(session) {
            const key = `agent:${session.address}`;
            if (provider.launcher?.becoming?.[key]) {
                provider.refused(key, provider.elsewhere("unfencedWhy", session));
                return;
            }
            // Said so to the launcher's foot whoever asked: the node's
            // answer that shows it comes after a press has gone back, so the
            // void's line's thread, asking no longer, can't say it itself.
            provider.launcher?.tellOnOpen([[provider.footName(session),
                provider.elsewhere("unfenced", session), Theme.alert]]);
            provider.openedForPress(provider.refusalTold(session));
        }
    }

    // What a session spent today as spend-watch says, and, for one that
    // `orchestrates`, its whole orchestration's as spend-watch sums its
    // quest and those under it, or nothing to say either by while sharing.
    function spendOf(presence, quest, place) {
        const spent = presence && presence.session && !Quiet.sharing
            ? SpendWatch.sessions[presence.session] ?? "" : "";
        const family = place?.orchestrates && quest !== "" && !Quiet.sharing
            ? SpendWatch.families[quest] ?? null : null;
        return { spent, family };
    }

    // A session's row as the daemon made it ready, its fields as given,
    // with what its acts, drawer and copies do. Typing ranks it flat, as
    // the daemon made it read at no depth too.
    function sessionRow(session, served) {
        const held = served.held ?? {};
        const presence = session.presence;
        const quest = QuestId.of(session);
        const place = { depth: served.depth, orchestrates: !!held.orchestrates };
        const said = items => (items ?? []).map(item => item.said).join(" \u00b7 ");
        // One that words of his are kept for leads its side with the mark of them, for
        // as long as they are (HeardOf.js's marked; keptMoved wraps it again).
        const marked = items => HeardOf.marked(items, Words.of("agents:machine").said,
            provider.keptFor(session.address).length > 0);
        const returning = String(held.returns ?? "").replace(/^verb:agent:/, "");
        const row = member({
            thing: true,
            key: served.row,
            kind: SessionRow.KIND,
            // The session is its window, which the windows and its quest
            // also find, and it says the most of the three, so it's the
            // one row left of them (Launcher.qml's compose).
            is: Sessions.isOf(session),
            rich: 2,
            name: served.name,
            // Its address, folder and quest's id, as the daemon words them,
            // made ready to match, since a member keeps its words as given.
            also: Fuzzy.prepare(String(held.also ?? "")),
            glyph: Theme.glyph[served.glyph] ?? Theme.glyph.agent,
            // The mark and hue it wears not waiting on Joel, which For You
            // keeps; none served, For You keeps the row's own.
            mark: Theme.glyph[held.mark],
            markHue: held.markHue,
            hue: served.hue,
            // Waiting on Joel, parked with his want open too, so a wake
            // keeps his mark's hue (wakeNow).
            waitsOnJoel: held.waitsOnJoel === true,
            side: said(marked(served.side)),
            sideItems: marked(served.side),
            note: String(held.note ?? ""),
            depth: served.depth,
            gone: !!held.gone,
            // Return does the act its state makes harmless, one of those
            // its step in holds.
            returns: returning !== "" ? provider.sessionAct(session, returning) : null,
            verbs: () => {
                const { spent, family } = provider.spendOf(presence, quest, place);
                return provider.verbs(session, quest, spent, family);
            },
            // Its parts, its acts and facts, are read as they're made, the
            // queue's jobs and its talks among them, and found only from
            // inside it, so the walk for where rows live never makes them
            // (Catalogue.js's followsInto): walked on each change, it made
            // every session's, about nine rows each, 6,733 in twelve seconds
            // at home over 300 sessions (2026-11-09).
            parted: true,
            // What y takes: the first of its facts, as its verbs list them.
            operands: () => [quest !== "" ? copyOperand("fact:agent:quest", quest)
                : copyOperand("fact:agent:address",
                    (session.presence?.addresses ?? [session.address]).join(", "))],
            // Its drawer reads the session as it stands, since its row is
            // kept while only its step moves.
            drawer: () => provider.actsNamed(provider.drawerOf(session.address), session)
        });
        // Itself as it reads ranked flat: at no depth, whom it's under
        // leading its note and what it says at its right (15J7N3,
        // 2026-11-04). It isn't named flat, which Quickshell's JavaScript
        // would read as the arrays' method it lacks.
        const ranked = held.ranked ?? {};
        row.ranked = () => Object.assign({}, row, {
            depth: 0,
            note: String(ranked.note ?? ""),
            side: said(marked(ranked.side)),
            sideItems: marked(ranked.side),
            belongs: String(ranked.belongs ?? "")
        });
        return row;
    }

    // The words of his kept for the session at `address` while it lives on a machine
    // this one only hears of, each piece whole, what he was typing first (Drafts.js's
    // held); none for any other session, whose Talk opens on its own.
    function keptFor(address) {
        return livesOn(address) === "" ? []
            : launcher?.drafts?.held(String(address).toUpperCase()) ?? [];
    }
    // The addresses words are kept for, and those of them whose rows are marked for
    // it, as last read, so only a change of either does anything.
    property string keptKeys: ""
    property string keptMarks: ""
    // Reads what is kept for sessions that live on such a machine again, as the words
    // kept change or, `rows`, the sessions' rows do: each address that reads far while
    // words are kept for it is named so beside them, and never aged out (Drafts.qml's
    // livesFar), with the title its row gives, and a row whose mark comes or goes is
    // wrapped again. Once the sessions have been heard, and never before, when a shell
    // starting holds no row at all, the words kept for an address so named that no row
    // holds are said to stand with no row (keptStanding), once in the journal as they
    // come to, never a word of his. What he types in a field moves no address, and
    // reads nothing.
    function keptMoved(rows) {
        const drafts = launcher?.drafts ?? null;
        if (drafts === null)
            return;
        const keys = Object.keys(drafts.state.drafts)
            .concat(Object.keys(drafts.state.sending)).join(" ");
        if (!rows && keys === keptKeys)
            return;
        keptKeys = keys;
        drafts.livesFar(key => Sessions.livesOn(key), key => String(heldAt(key)?.title ?? ""));
        if (Sessions.heard) {
            for (const key of drafts.rowsGone(key => heldAt(key) !== null)) {
                console.info(HeardOf.stoodGone(key, String(drafts.state.far[key] ?? ""),
                    drafts.held(key).length, Sessions.wordsShown));
            }
        }
        const marked = Object.keys(drafts.state.far ?? {})
            .filter(key => keptFor(key).length > 0);
        const moved = marked.concat(keptMarks === "" ? [] : keptMarks.split(" "))
            .filter((key, _at, all) => all.indexOf(key) === all.lastIndexOf(key));
        keptMarks = marked.join(" ");
        if (moved.length === 0)
            return;
        for (const key of Object.keys(wrapped)) {
            if (moved.includes(key.slice("row:agents:".length).toUpperCase())) {
                delete wrapped[key];
                delete wrappedFrom[key];
            }
        }
        placings += 1;
        // Its cell's row, wherever a place lists it, and its page are made again too,
        // and the launcher told, as rows made again for what they read are (answersCome).
        places.remade();
        changedWhy = "its own rows";
        changed();
        changedWhy = "";
    }
    Connections {
        target: provider.launcher?.drafts ?? null
        function onStateChanged() {
            provider.keptMoved(false);
        }
    }
    // He let go of the words kept for `session`, by his own key on its page, or on the
    // row that stands for it once its own is gone (keptStanding): every piece goes, the
    // foot says so and the journal says for whom and how many, never a word of his.
    // It tells no session and sends nothing.
    function forgetKept(session) {
        const to = String(session.address).toUpperCase();
        const pieces = (launcher?.drafts?.held(to) ?? []).length;
        const on = livesOn(to) || String(launcher?.drafts?.state.far?.[to] ?? "");
        launcher?.drafts?.letGo(to);
        told = (Words.of("verb:agent:forget").said?.done ?? "")
            .replace("{name}", () => session.title);
        launcher?.tellOnOpen([[told, ""]], true, to);
        console.info(HeardOf.forgot(to, on, pieces, Sessions.wordsShown));
    }
    // Each piece kept for `session` as a row of its page: named as a fact is, the
    // words at its right and read whole in its drawer, Return and y copying it, which
    // leaves it kept, since a clipboard forgets (DM2UB0's ruling, 2026-12-18). `pieces`
    // are those of a session with no row, which reads far by none.
    function keptRows(session, pieces) {
        const name = Words.name("agents:kept");
        return (pieces ?? keptFor(session.address)).map((words, at) => copyRow({
            key: `fact:agent:kept:${at}`,
            name,
            side: words.replace(/\s+/gu, " "),
            copy: words,
            glyph: Theme.glyph.agent,
            drawer: () => ({ eyebrow: name, title: session.title,
                facts: [{ label: name, value: words, words: true }] })
        }));
    }

    // His words kept for sessions on other machines whose rows have gone, as a session
    // ends or its machine does: they hung on those rows, so no key of his reached them
    // (#15392's first known wrong). One row after Agents' parts while any stand, named
    // as each piece is and found by that name from home, its side saying for how many
    // sessions. A step in holds a row for each, named by the title its row last gave
    // and saying where it was and how many are kept, and that row holds what its page
    // did: each piece, read whole and copied, which leaves it kept, then Forget Your
    // Words, asked first and never d's. A session whose row comes back holds its words
    // on its page again. It is no row of his list: For You, the bar's count and the
    // head never hold it, and it rings and notifies nothing, as it comes to be and as
    // a shell starts alike (DM2UB0's ruling; the words are Y2YBTS's, 2026-12-18).
    //
    // The sessions it holds a row for, as one text, null where it isn't listed: those
    // words stand for, and a session's row he stands in, offered until he leaves it
    // though its words went under him, so the rows he reads show gone where they left
    // (HeardOf.js's stoodListed). The row is kept while this says the same, as each
    // of Agents' own rows is, so a step in or out while the words stand makes none.
    readonly property string keptListed: JSON.stringify(HeardOf.stoodListed(
        launcher?.drafts?.standing() ?? [], (launcher?.held ?? []).map(step => ({
            key: String(step.row?.key ?? ""), name: String(step.row?.name ?? "") }))))
    readonly property var keptStanding: readNow ? ownKept("keptStanding",
        [Words.all, provider.weight, keptListed], keptStandingMade) : madeBefore("keptStanding")
    onKeptStandingChanged: {
        changedWhy = "its own rows";
        changed();
        changedWhy = "";
    }
    function keptStandingMade() {
        const listed = JSON.parse(keptListed);
        if (listed === null)
            return null;
        const stood = listed.filter(one => one.pieces.length > 0);
        const words = Words.of("agents:kept");
        const name = Words.name("agents:kept");
        const gone = String(Words.of("verb:agent:forget").said?.done ?? "");
        // The session a row stands for, as far as the acts of its page ask: whose
        // words go, and by what name the ask and the foot say it.
        const session = one => ({ address: one.address, title: HeardOf.stoodName(one) });
        const of = one => {
            const items = HeardOf.stoodSide(words.said, one.machine, one.pieces.length);
            return thingRow(Object.assign({
                key: HeardOf.stoodKey(one.address),
                name: HeardOf.stoodName(one),
                side: items.map(item => item.said).join(" \u00b7 "),
                glyph: Theme.glyph.agent,
                // A place stepped into however little it holds (Held.js's offers), so
                // one whose words went as he read them keeps its rows, each gone.
                empty: gone.replace("{name}", () => HeardOf.stoodName(one))
            }, items.length > 1 ? { sideItems: items } : {}),
                () => (one.pieces.length === 0 ? [] : keptRows(session(one), one.pieces)
                    .concat([sessionAct(session(one), "forget")])));
        };
        return thingRow({
            key: HeardOf.STOOD,
            name,
            side: stood.length === 0 ? "" : HeardOf.standsFor(words.said, stood.length),
            drawer: () => ({
                eyebrow: (Words.field.drawer ?? {}).place ?? "",
                title: name,
                body: (words.tells ?? {}).holding ?? ""
            }),
            glyph: Theme.glyph.agent
        }, () => listed.map(of));
    }

    // How a session stands as its row serves it, its name and how the
    // daemon words its state without its figures, as For You's heading over
    // the cell says it (Now.qml's cellHeading), or none before it's told.
    // Read from the record, never a made row, since the headings are heard
    // with the launcher shut, where a row made for nobody is work a held
    // key waits on (vm-desktop-launcher-keeps-up, ZINAWZ).
    function standingOf(address) {
        void placings;
        const served = rowsKind?.held?.[`row:agents:${address}`]?.row;
        return served ? { name: String(served.name ?? ""),
            doing: String(served.held?.doing ?? "") } : null;
    }

    // A session's row at no depth, as Now and Ask show one, or none while
    // the daemon hasn't said it.
    function made(session) {
        void placings;
        const row = rowOf(`row:agents:${session.address}`, rowsKind?.held ?? {});
        return row === null ? null : Object.assign({}, row, { depth: 0 });
    }

    // A session's drawer as the agents daemon made it ready
    // (modules/agents/src/drawer.rs), what matters first: watched by its
    // key only while it's shown or beside the one shown (drawersWatched),
    // since its figures move every turn, so the drawer names its key just
    // after it first asks, and fills as the daemon answers. Only its times are worded here, by the clock
    // (SessionDrawer.js), so one left open never waits on the daemon to
    // turn a minute.
    property string drawerWanted: ""
    // The session drawers watched: the one drawn, then those of the
    // sessions' rows beside it, watched ahead as Landed's are
    // (landingDrawerOf), so an arrow to either finds its drawer held and
    // draws it with its key. Watched only once drawn, each session's came a
    // round trip after its row, 23 to 71 ms after its key (Joel's journal,
    // 18 and 19 November). Set whole, so an arrow tells the daemon one watch.
    property var drawersWatched: []
    function watchDrawers() {
        const drawn = drawerWanted.slice("drawer:agents:".length);
        const watched = drawerWanted === "" ? []
            : [drawerWanted].concat(sessionDrawersBeside(drawn));
        if (watched.join("\n") !== drawersWatched.join("\n"))
            drawersWatched = watched;
    }

    function drawerOf(address) {
        const key = `drawer:agents:${address}`;
        if (key !== drawerWanted)
            Qt.callLater(() => {
                if (provider.drawerWanted === key)
                    return;
                provider.drawerWanted = key;
                provider.watchDrawers();
            });
        void rowsKind?.revision;
        const made = rowsKind?.held?.[key]?.drawer ?? null;
        return made === null ? null : SessionDrawer.shown(made, {
            clock: at => started(at),
            since: word("since")
        });
    }

    // The drawers' keys of the sessions' rows either side of the session at
    // `address` in the list the launcher shows (SessionDrawer.beside), each
    // a session here.
    function sessionDrawersBeside(address) {
        return SessionDrawer.beside(launcher?.matches ?? [], launcher?.current ?? -1, address)
            .filter(beside => sessionAt(beside) !== null)
            .map(beside => `drawer:agents:${beside}`);
    }

    // A session's drawer with its acts by name, Return's by ↵, read from
    // which its state holds rather than made: the drawer's own list of a
    // row's acts makes its verbs, and a session's are its facts and talks
    // besides, about nine rows for each arrow resting on one, 891 in a
    // held arrow's turns (keeps-up, 2026-11-12), each fact named an act.
    function actsNamed(drawer, session) {
        if (drawer === null)
            return null;
        // Return marked on the act it does, which for one paused is Resume,
        // not the first.
        const { ids, marked } = offeredOf(session);
        // Those that stand on its line and the words know (SessionRow.named):
        // Map is a step inside, and an act this shell has no word for is
        // none it can do.
        return Object.assign({}, drawer, {
            acts: SessionRow.named(ids, marked, key => Words.name(key))
        });
    }

    // Joel has read what a session answered him: by a key of his alone, his
    // Go To the session or his Talk showing the answer under the field. A
    // drawer kept on its row reads nothing, however long: it follows the
    // selection unasked, and where that rests is no act of his (Joel,
    // 2026-12-18: "some just hovering over them marks them as read").
    function heard(address) {
        rowsKind?.ask({ ask: "heard", address });
    }

    // The machine the session at `address` lives on, where this machine only hears of it
    // (HeardOf.js), else "": the node hands such a session a pick of a choice it shows and
    // no other word, so no field for words is made for it, and words handed for it all the
    // same are sent nowhere (wordsStay).
    function livesOn(address) {
        return Sessions.livesOn(address);
    }
    // What is said of words kept from going to the session at `address`, which lives on
    // such a machine (HeardOf.js's stays): on a row of its own, that Go To opens it too,
    // where its row offers that; on any other line, as Disk's talk row and the talk line
    // are, where no Go To is at hand, that they are kept and where it lives (keptSaid).
    function staysSaid(address) {
        const session = heldAt(address);
        return HeardOf.stays(Words.of("agents:machine").said, String(address).toUpperCase(),
            livesOn(address), session ? offeredOf(session).ids : []);
    }
    function keptSaid(address) {
        return HeardOf.stays(Words.of("agents:machine").said, String(address).toUpperCase(),
            livesOn(address), []);
    }
    // Words handed for such a session went nowhere: its row says so from then on (`told`),
    // the journal says that it happened, for whom and `through` which hand, never a word
    // of his, and the field that asked is told they stay in it (Launcher.qml's give),
    // whole and with their caret, kept as typed.
    function wordsStay(address, through) {
        told = footKept(address, staysSaid(address));
        console.info(HeardOf.keptBack(String(address).toUpperCase(), livesOn(address), through,
            Sessions.wordsShown));
        return HeardOf.STAYS;
    }
    // Says `said` of words given for the session at `address` where he reads it as his
    // Return lands: on the foot, in the keys' place until his next key, since a field that
    // asks draws no row to say it on, and only while the launcher is up, where he typed
    // them (a line elsewhere says it itself). Gives `said`. So are said what a Talk takes
    // only, where his words named none of it, and what became of an answer that didn't go
    // as sent (answerIn).
    function footSays(address, said) {
        if (launcher?.open === true)
            launcher.tellOnOpen([[said, ""]], true, String(address));
        return said;
    }
    // Says so of words kept from going to such a session. A walk from a terminal is told
    // so, as nothing went. Gives `said`. keptOnFoot says so of words typed on a line that
    // is no row of the session's own, as Disk's talk row is (Machine.qml).
    function footKept(address, said) {
        launcher?.walkRefused?.(footSays(address, said));
        return said;
    }
    function keptOnFoot(address) {
        return footKept(address, keptSaid(address));
    }

    // A talk's `words` the node refused for the session at `address`, which lives on
    // `machine` and whose row here didn't say so as they were sent (Sessions'
    // refusedAfar): they show as no talk sent, and the launcher lays them back in the
    // field they were typed in where it still asks for that session and is empty, else
    // keeps them as its draft or under what he typed since (its refusedBack). The foot
    // says they are kept, as it says of words a field kept, or where they are read
    // where no field shows them, now or as the launcher next opens, and the journal says
    // which, never a word of his.
    function refusedAfar(address, words, machine) {
        const to = String(address).toUpperCase();
        const sent = String(words).trim();
        if ((saidTo[to] ?? []).some(one => one.words === sent))
            saidTo = Object.assign({}, saidTo,
                { [to]: saidTo[to].filter(one => one.words !== sent) });
        const laid = launcher?.refusedBack(to, sent) === true;
        told = laid ? staysSaid(to) : HeardOf.held(Words.of("agents:machine").said, to, machine);
        launcher?.tellOnOpen([[told, ""]], true, to);
        // A line said over a window says it under his words too (TalkLine.qml).
        line?.refusedAfar(to, sent, told);
        console.info(HeardOf.refusedBack(to, machine, laid, Sessions.wordsShown));
    }

    // What the foot says once words have gone to a session.
    property string told: ""

    // The talks said to each session from the launcher, by its address in capitals, newest
    // first, until its talks say each was delivered (SessionTalks.js's toSession), so Return shows
    // the words sent at once.
    property var saidTo: ({})

    // The answer last said in the journal as heard for having been shown, by its session's
    // address and its own id (talking's heard).
    property string heardUnpressed: ""

    // What a talk to the session at `address` asks with its words, for the launcher to show
    // the talk under the field as Super+S's line does: the talks shown, newest first
    // (SessionTalks.js's spoken), named by `name`; the words sent once he's said them; and, once
    // it shows an answer he hasn't heard, that he has, so the daemon keeps it no longer open.
    function talking(address, name) {
        const to = String(address).toUpperCase();
        const served = () => Said.sessionTalks(saidTo[to] ?? [], servedTalks(to));
        const stages = Words.of("orchestrators:talk").said ?? {};
        const words = Object.assign({}, Words.of("agents:line").said ?? {}, {
            unsent: stages.failed ?? "",
            stages
        });
        const days = { yesterday: String(words.yesterday ?? ""),
            date: (date, format) => Qt.formatDate(date, format) };
        const spoken = one => Said.spoken(one, name, words,
            since => When.day(since, Date.now(), days));
        const parts = { yours: Words.name("orchestrators:talk:yours"),
            went: Words.name("orchestrators:talk:went") };
        // A talk as a row, its drawer the talk read whole (SessionTalks.js's read): the one
        // row and the one drawer wherever a talk is read, under Talk's field and inside a
        // closed orchestrator alike.
        const marks = source("orchestrators")?.stageMarks ?? {};
        const row = one => thing({
            thing: true,
            key: `talk:${to}:${one.id || one.at}`,
            name: one.words,
            glyph: Theme.glyph[marks[one.stage] ?? "pending"],
            hue: "voice",
            side: spoken(one).side,
            drawer: () => Said.read(spoken(one), name, parts)
        });
        const said = (text, at) => {
            saidTo = Object.assign({}, saidTo, { [to]: [Said.toSession(text, at ?? Date.now())]
                .concat((saidTo[to] ?? []).slice(0, 2)) });
        };
        return {
            talks: () => served().map(spoken),
            // Whether there is any, said without wording or making one.
            any: () => served().length > 0,
            // Each talk shown as a row, in the order they're shown.
            rows: () => served().map(row),
            // The talk `at` in those shown as the row selected while it's picked under the
            // field: none for one gone since it was picked.
            read: at => {
                const one = served()[at] ?? null;
                return one === null ? null : row(one);
            },
            // Said at `at` where that's given, as words handed on a moment before the node
            // said it put them (sendOn), else now.
            said,
            // Said from a row that keeps no draft of its own, as Disk's talk row is:
            // kept as sent and not delivered from its Return too, as a field's words are
            // (Launcher.qml's give), so a refusal judged after its answer holds them.
            sent: text => {
                provider.launcher?.drafts?.saidBeside(to, text);
                said(text);
            },
            heard: () => {
                const unheard = served().find(Said.unheard) ?? null;
                if (unheard === null)
                    return;
                provider.heard(to);
                // It's read with no key or click of his on it, which the journal says once
                // for each answer, however often it's told again (Now.qml's
                // noticesSteppedInto).
                const which = `${to} ${unheard.id || unheard.at}`;
                if (which === heardUnpressed)
                    return;
                heardUnpressed = which;
                console.info("Now: marked heard with no key or click of his: "
                    + `${Presented.quoted(to)} by its answer shown under the field`);
            }
        };
    }

    // Joel's answers to what each session asks, given in its Talk, by its address in capitals,
    // newest first (TalkAnswers.js's said), so the Talk shows each as sent, then answered.
    property var answeredTo: ({})
    // What each session's Talk last drew it asking that his words answer, by its address in
    // capitals, null where it asked nothing he can answer: his Return answers what he was
    // shown, not what's held by the time he presses it. Changed in place, so drawing it
    // notifies nothing.
    readonly property var answersShown: ({})

    // What the session `session` asks Joel that its Talk answers (TalkAnswers.js's asked): its
    // want's answers while it asks and isn't parked, as Now's rows read it (Now.qml's asking).
    function answersOf(session) {
        const asking = SessionRow.asks(session.presence) && !Sessions.parkedAs(session.address);
        return { want: wantOf(session.address), asking };
    }

    // Whether `session` asks Joel something his words in a Talk answer (TalkAnswers.asked).
    function answerable(session) {
        const now = answersOf(session);
        return TalkAnswers.asked(now.want, now.asking) !== null;
    }

    // What a Talk to `session` shows before its talks: what it asks in full while it asks, first
    // so it has the first exchange's eight lines (TalkSpoken.qml), then Joel's answers to it,
    // newest first (Joel at 13:15 on 2026-11-24, of a cell asking him from the realm's map: "no
    // feedback at all"), each in TalkLine.js's exchange shape.
    function answerTalks(session) {
        return answersLaid(session).talks;
    }

    // Those exchanges (`talks`) with, at each one's place, the answer of his it shows
    // (`kept`), null for what it asks: a pick under the field is a place among them, and
    // the answer there may offer a Return of its own (answerRead).
    function answersLaid(session) {
        // A want that comes while the Talk is open draws it again (wantOf reads the held rows).
        void rowsKind?.revision;
        const to = String(session.address).toUpperCase();
        const said = Words.of("verb:agent:talk").said ?? {};
        const stages = Words.of("orchestrators:talk").said ?? {};
        const words = Object.assign({}, said, { sent: stages.sent ?? "",
            unsent: stages.failed ?? "" });
        const days = { yesterday: String((Words.of("agents:line").said ?? {}).yesterday ?? ""),
            date: (date, format) => Qt.formatDate(date, format) };
        const dayOf = since => When.day(since, Date.now(), days);
        const working = stateOf(session) === "working";
        const now = answersOf(session);
        const asked = TalkAnswers.question(now, session.title, words, dayOf);
        const answers = TalkAnswers.asked(now.want, now.asking);
        // His Return answers what the Talk drew (TalkAnswers.answering), which question draws
        // whenever it asks him something he can answer here, if only what it takes.
        answersShown[to] = answers;
        // While it asks, only answers to what it asks show, and those not delivered in the last
        // quarter hour.
        const want = TalkAnswers.shownWant(now, answers);
        // Words given back for an ask it no longer asks go, as the refusal may have come before
        // the want that replaced it; later, since this runs as the Talk draws. While it asks
        // and its want isn't held, as for a moment after the daemon restarts, which want it
        // asks isn't known, so none go.
        const standsFor = answers?.want ?? "";
        const stale = now.asking === true && answers === null ? []
            : TalkAnswers.stale(answeredTo[to], standsFor, answers?.says);
        if (stale.length > 0)
            Qt.callLater(() => {
                launcher?.drafts?.settle({ [to]: stale
                    .map(typed => ({ words: typed, stage: "answered" })) });
                answeredTo = Object.assign({}, answeredTo,
                    { [to]: TalkAnswers.letGo(answeredTo[to], standsFor, answers?.says) });
            });
        // His answers stand right under the question they answer; after them, in one short
        // exchange, what else it asks, each answered on its own row.
        const rowed = ForYouHolds.besideOf(session).map(one => String(one.known ?? ""));
        const also = TalkAnswers.alsoAsked(now, session.title, words, rowed);
        const stood = TalkAnswers.standing(answeredTo[to] ?? [], want, Date.now(),
            answers?.says);
        // One refused for naming a want replaced says, where it stands not delivered, that
        // Return there sends it on, or what came of that Return (TalkSentOn.js's standsOf);
        // any other reads as ever.
        const gone = sessionAt(session.address) === null;
        const shown = one => {
            const told = TalkAnswers.shown(one, working, words, dayOf);
            const stands = TalkSentOn.standsOf(one, gone, words,
                at => TalkAnswers.sideOf(at, dayOf));
            return stands === null ? told : Object.assign(told, { stands, waiting: "" });
        };
        return { talks: (asked === null ? [] : [asked]).concat(stood.map(shown),
            also === null ? [] : [also]),
            kept: (asked === null ? [] : [null]).concat(stood, also === null ? [] : [null]) };
    }

    // The row selected while the exchange at `at` of a Talk to `session` is picked under its
    // field, where that is an answer of his that offers its Return (TalkSentOn.js's offers)
    // and its session still stands: Send It On As a Line, whose drawer is his words whole,
    // letter for letter what goes (VV0WMB's term of 2026-12-18). Null for any other, which
    // selects nothing, as ever. He picks it himself: no pick is made for him, so a Return
    // meant for something else never reaches it.
    function answerRead(session, at) {
        const one = answersLaid(session).kept[at] ?? null;
        if (one === null || !TalkSentOn.offers(one) || sessionAt(session.address) === null)
            return null;
        const to = String(session.address).toUpperCase();
        const id = "verb:agent:talk:sendOn";
        return thing({
            thing: true,
            key: `talk:${to}:sendOn:${one.at}`,
            name: Words.name(id),
            verb: Words.verb(id),
            glyph: Words.glyph(id),
            hue: "action",
            stays: true,
            drawer: () => ({ eyebrow: session.title, title: Words.name(id),
                body: one.ownWords }),
            run: () => sendOn(session.address, one, Pressed.his(provider.launcher))
        });
    }

    // His Return on such an entry (answerRead): his words of the answer `one` to the session
    // at `address`, as the shell holds them from that send, go whole as a plain line of his
    // by the road a line typed in its Talk takes (talked's), saying the words alone, so they
    // name no want and no raising and are never the answer to what it asks now. The entry
    // turns first, its key gone, so no second Return sends them again, whatever comes of
    // this one; then it says what the node said: sent, with the words standing below as a
    // talk of his; not known, where nothing said, which its served talks settle later
    // (sentOnArrived); or not sent, and why, as the foot says a refused talk's. A session
    // ended by now is told on the entry, and nothing goes. His field is given none of the
    // words back (Drafts.qml): there they could answer what it asks now. The journal says
    // each end once, never the words. `his` is whether a key of his made it (Pressed.his),
    // and only his own Return does: a walk from outside sends nothing.
    function sendOn(address, one, his) {
        const to = String(address).toUpperCase();
        const lay = list => {
            if (list !== answeredTo[to])
                answeredTo = Object.assign({}, answeredTo, { [to]: list });
        };
        if (his !== true)
            return;
        const session = sessionAt(address);
        if (session === null) {
            lay(TalkSentOn.ended(answeredTo[to], one));
            return;
        }
        const at = Date.now();
        const going = TalkSentOn.handing(answeredTo[to], one, at);
        if (going === null)
            return;
        lay(going.list);
        launcher?.drafts?.settle({ [to]: [{ words: String(one.typed ?? one.words),
            stage: "answered" }] });
        const wired = rowsKind ? rowsKind.wire !== null : false;
        const ends = reply => {
            const end = TalkSentOn.endOf(wired, reply);
            lay(TalkSentOn.handed(answeredTo[to], one, Object.assign({}, end, { why:
                SessionRow.reasonOf(end.error?.message, to, session.title) })));
            if (end.stage !== "unsent")
                talking(address, session.title).said(going.words, at);
            console.info(TalkSentOn.journalled(to, end.stage, end.error === null
                || end.error === undefined ? ActsSaid.errorShown("no daemon", true)
                : ActsSaid.errorShown(end.error, Options.reports)));
            // Never its own: the steer is said as any talk's is, a refusal on the foot.
            return false;
        };
        actOn(session, "talk", TalkSentOn.lineOf(going.words), ends, true);
        // With no daemon to ask, actOn says so as a steer's and hears no reply.
        if (!rowsKind)
            ends(null);
    }

    // The served talks of the session at `address` moved: an entry handed on with nothing
    // said of whether it went reads sent once its words stand among them, or not sent with
    // that talk's why (TalkSentOn.js's arrived), and the journal says which, so the one
    // not known is no end (VV0WMB's term of 2026-12-18).
    function sentOnArrived(address) {
        const to = String(address).toUpperCase();
        const now = TalkSentOn.arrived(answeredTo[to], servedTalks(to));
        if (now.turned.length === 0)
            return;
        answeredTo = Object.assign({}, answeredTo, { [to]: now.list });
        for (const end of now.turned)
            console.info(TalkSentOn.journalled(to, end.stage,
                ActsSaid.errorShown(String(end.why ?? ""), Options.reports)));
    }

    // Joel's `text` to `session`, which asks `answers`, answering it: shown sent at once, then
    // answered once the node has put it in the session's inbox, or why not (answerWant), naming
    // the want he was shown so a newer ask is never answered by it. His words stay kept under
    // its address, as a talk's do until delivered (Drafts.qml), so the field gives them back
    // where they never went while their ask stands, the foot saying why. Words naming none of
    // the choices it takes only are let go, the foot saying what it takes, so they're never
    // given back to answer a later ask.
    function answerIn(session, text, answers, his) {
        // Nothing typed goes to a session this machine only hears of, a choice's name
        // included: what it asks is picked from on its row in For You. Sent on, words
        // naming no choice were let go below, typed and gone.
        if (livesOn(session.address) !== "")
            return wordsStay(session.address, "an answer in Talk");
        const to = String(session.address).toUpperCase();
        const said = Words.of("verb:agent:talk").said ?? {};
        const answer = TalkAnswers.answerOf(text, answers);
        if (answer === null) {
            told = footSays(session.address, TalkAnswers.filled(said.takesOnly ?? "", {
                choices: answers.choices.map(one => String(one.label ?? one.value))
                    .join(" \u00b7 ") }));
            launcher?.drafts?.settle({ [to]: [{ words: text.trim(), stage: "answered" }] });
            // A walk from a terminal is told so, as nothing went (Launcher.qml's walkedRun).
            launcher?.walkRefused?.(told);
            return undefined;
        }
        told = TalkAnswers.filled((Words.of("orchestrators").said ?? {}).sent ?? "",
            { name: session.title });
        const fields = Object.assign(TalkAnswers.naming(answers), answer.value !== undefined
            ? { value: answer.value } : { other: answer.other });
        const chose = { label: answer.label, typed: text, answers };
        answerKept(session.address, fields, chose, (put, why, unheard, refused, held) => {
            // What it heard, each word by its name from here on: what the foot says of it
            // and whether his words went are TalkReceipts.js's (footOf, went).
            const heard = { put, why, unheard, refused, held };
            // His words stay only for the ask they were meant for: once it asks something else,
            // given back they'd answer the new ask with words for the old one, so they show
            // only as not delivered, and the foot says why. Words not known to have arrived
            // go too, as they may have, so a second Return isn't laid out for him. One the
            // daemon kept (answerKept's held) is owed its session, so his words go as words
            // that went do, and the foot says it's kept.
            const stay = () => {
                const now = answersOf(sessionAt(session.address) ?? session);
                return TalkAnswers.keepsWords(TalkReceipts.went(heard),
                    TalkAnswers.asked(now.want, now.asking), answers);
            };
            // A second Return to an ask he answered goes nowhere, as it takes his first
            // (answerKept), so his words go and the foot says why rather than sent. So
            // with one its session took nothing of before the node said it was put: its
            // Talk reads not delivered, and left in his field they'd answer its next ask.
            if (refused === true || !stay())
                launcher?.drafts?.settle({ [to]: [{ words: text.trim(), stage: "answered" }] });
            const foot = TalkReceipts.footOf(heard, { unheardWhy: said.unheardWhy,
                answerKept: (Words.of("on:waiting").said ?? {}).answerKept },
            { name: session.title, label: answer.label });
            if (foot !== null)
                told = footSays(session.address, foot);
        }, his);
        return undefined;
    }

    // Who hears a line said from anywhere (TalkLine.qml), `{ to, name }`: the one standing at
    // Agents' top, the void, which passes it to whoever owns it (QCXZEB, 2026-11-13
    // [ae5dfdb6]); null while none stands there.
    function voidOf() {
        const top = Sessions.running.concat(Sessions.parked)
            .find(one => !!one.presence?.standsAtTop?.name);
        return top ? { to: String(top.address), name: String(top.presence.standsAtTop.name) }
            : null;
    }

    // Super+S's line, which TalkLine.qml sets here, so talking to the void from its row opens
    // that line rather than an ask of its own: one place to say anything to it (QCXZEB,
    // 2026-11-13 [ae5dfdb6], d).
    property var line: null

    // Whether the session at `address` is the void.
    function isVoid(address) {
        const heard = voidOf();
        return heard !== null && String(address ?? "").toUpperCase() === heard.to.toUpperCase();
    }

    // Talk to It on the void: the launcher goes, and the line comes up over the window it
    // leaves, once niri has given that window back the keys, so the line attaches it.
    function lineOpened(key) {
        return thing({
            key,
            verb: Words.verb(key),
            name: Words.name(key),
            glyph: Words.glyph(key),
            hue: "action",
            later: true,
            run: () => provider.line?.open()
        });
    }

    // The session in `window`, `{ to, name }`, as the daemon's tell answers without words
    // (modules/agents/src/tell.rs), or null where it's none's: what a line attaches of the
    // window it's said over, for the void to route it by.
    function sessionIn(window, then) {
        if (!rowsKind || window === null || window === undefined) {
            then(null);
            return;
        }
        // tell says the window's session as `in` beside the void it answers (KP0L6A's #4043),
        // and as the answer itself, `why` "window", before it.
        rowsKind.ask({ ask: "tell", window }, answer => {
            const session = answer?.in ?? (answer?.why === "window" ? answer : null);
            then(typeof session?.to === "string" && session.to !== ""
                ? { to: session.to, name: String(session.name || session.to) } : null);
        });
    }

    // Says `text` to whom a line goes, as a talk does. The talk line says it went and what
    // came back inside itself, never on a card elsewhere (VKCF3Z, 2026-11-13 [092d52ca]).
    // The line is no press in the launcher, so what it says bears no word of a key
    // (Pressed.js), as what Take It Back tells the void bears none (talkTo).
    // Said `now`, it goes into the run under way after its tool rather than waiting for the
    // turn to end (modules/agents/src/acts.rs). Nothing is said to one this machine only
    // hears of, which the node hands no words: the line is told they stay with it
    // (HeardOf.STAYS), and lays them back where they were typed.
    function say(heard, text, now) {
        const on = livesOn(heard.to);
        if (on !== "") {
            console.info(HeardOf.keptBack(String(heard.to).toUpperCase(), on, "the talk line",
                Sessions.wordsShown));
            return HeardOf.STAYS;
        }
        const said = Object.assign({ ask: "talk", address: heard.to, text },
            now ? { now: true } : {});
        Sessions.visit(heard.to);
        // Its answer is judged as a talk's: one the node refuses for a session come to
        // live elsewhere meanwhile is kept, and said so (Sessions' talked).
        if (rowsKind)
            rowsKind.ask(said, answer => Sessions.talked(heard.to, text, answer, ""));
        else
            Sessions.steered(heard.to, null);
        return undefined;
    }

    // Joel's talks with the session at `address`, as Orchestrators.qml folds them.
    function talksOf(address) {
        return provider.source("orchestrators")?.talks?.[String(address).toUpperCase()] ?? [];
    }

    // The talks of the session at `address` as the agents daemon picks and orders them for the
    // field (modules/agents/src/inboxes.rs), read again as they move.
    function servedTalks(address) {
        void talksMoves;
        return (rowsKind?.held ?? {})[`talks:agents:${String(address).toUpperCase()}`]?.talks ?? [];
    }

    // Says `text` to the session at `address` as Talk does: what Take It Back tells the void.
    function talkTo(address, text) {
        provider.actOn({ address }, "talk", { text });
    }

    // Talk to It for whom `said` names, as `qs ipc call launcher talkTo` asks it (Launcher.qml's
    // talkTo): `whom`, as TalkTo.js finds it, and `act`, the session's own Talk, as its row's
    // is, or the void's line; none for anyone else, who may yet be a network, which only the
    // daemon can tell (networkNamed).
    function talkFor(said) {
        const held = heldAt;
        const whom = TalkTo.whom(said, {
            isVoid: address => provider.isVoid(address),
            session: address => held(address) !== null
        });
        const act = whom.to === "session" ? sessionAct(held(whom.address), "talk")
            : whom.to === "void" ? lineOpened("verb:agent:talk") : null;
        // One this machine only hears of has no Talk: what asked is told where it is
        // talked to, and no field opens.
        const far = whom.to === "session" ? held(whom.address).address : "";
        const stays = livesOn(far) === "" ? "" : HeardOf.lives(Words.of("agents:machine").said,
            String(far).toUpperCase(), livesOn(far));
        return { whom, act, stays };
    }

    // The session running or parked at `address`, in capitals, as a link names it: the one
    // whose own address it is, else one that goes by it (TalkTo.js's sessionAt), since the
    // void names a cell by the address its owner's reply gave, which needn't be its first
    // (8GYNJ6 [fe9ee10c]), and Super+S says a cell not found ended. Null for none here.
    function heldAt(address) {
        return TalkTo.sessionAt(Sessions.running.concat(Sessions.parked), address);
    }

    // Goes to the session whom `said` names, as `qs ipc call launcher goTo` asks it
    // (Launcher.qml's goToCell), as its row's Switch does: raises its window, or opens one on it
    // where it has none, held here, hosted or on another machine (Sessions.goTo), waking it
    // first where it's parked, as a look's Go To does. Only the first word said names one
    // (TalkTo.goesTo), and nothing is typed or sent. Gives the session and whether it went
    // (Sessions.wakeToGo), with the why it was told where it didn't (refusedGoing), or null for
    // nobody here: the void and a network have no window to go to. `quiet`, the void's line's
    // thread asking, keeps a refusal off the launcher's foot and the launcher shut, and the
    // thread says `said`, the why without the name, on its own foot (TalkLine's goFollowed).
    function goToFor(said, quiet) {
        const address = TalkTo.goesTo(said, {
            isVoid: address => provider.isVoid(address),
            session: address => heldAt(address) !== null
        });
        if (address === "")
            return null;
        const session = heldAt(address);
        heard(session.address);
        provider.refusedWhy = "";
        provider.refusedSaid = "";
        provider.refusalQuiet = quiet === true;
        provider.refusalKept = null;
        let went = false;
        try {
            // Woken where the session found is itself parked, as the thread
            // says of it before the press (TalkLine's followsSaid): another
            // parked one that only goes by its address isn't the one asked.
            went = Sessions.wakeToGo(Sessions.parked.includes(session) ? session : null,
                sessionAt(session.address) ?? session);
        } finally {
            provider.refusalQuiet = false;
        }
        // A wake refused at once, kept off the launcher's foot for the thread
        // to say, on a press that still went: the thread puts its line away
        // and says nothing, so the launcher's foot holds it for its next
        // opening, as it holds any refusal on a press that went.
        const kept = provider.refusalKept;
        provider.refusalKept = null;
        if (went && kept !== null)
            provider.launcher?.tellOnOpen([[kept[0], kept[1], Theme.alert]]);
        return { session, went, why: went ? "" : provider.refusedWhy,
            said: went ? "" : provider.refusedSaid };
    }

    // Whether a network is called `name`, which only the daemon can say, the shell holding
    // no list of every network: `then` is given true, false, or null where it can't be
    // told yet (MyceliumPlaces' networkNamed). It comes a round trip on, so nothing asked
    // from outside is told at once whether it names one.
    function networkNamed(name, then) {
        places.networkNamed(name, place => then(place === null ? null : place !== ""));
    }

    // The rows a walk into Agents takes for the network called `name`, as `qs ipc call
    // launcher network` asks it (Launcher.qml's showNetwork): Networks and then its page
    // where the daemon said there is one (`known`), and Networks alone where it couldn't
    // tell, so no page of a network that may not be is opened. None where the daemon
    // serves no Networks.
    function networkWalk(name, known) {
        if (known)
            return places.networkWalk(name);
        const networks = places.partRow("networks");
        return networks === null ? [] : [networks];
    }

    // The rows a walk into Agents takes to the Carry Home of the session `said` names, as `qs
    // ipc call launcher carryTo` asks it (Launcher.qml's carryTo): Cells, then its page,
    // and `spot`, the act's row on that page, by the key the daemon serves it with. Only the
    // first word said names one (TalkTo.js), by its address in either case. `session` is
    // null for nobody here, and `rows` is empty where no walk reaches a Carry Home of it:
    // its row serves none (carryServed), as one that runs on this machine or one the daemon
    // has no name of this machine to carry to, or the daemon serves no Cells. Nothing is
    // carried or asked: the rows are only made.
    function carryWalk(said) {
        const session = heldAt(TalkTo.named(said).toUpperCase());
        if (session === null)
            return { session: null, rows: [], spot: "" };
        return { session,
            rows: carryServed(session) === undefined ? []
                : places.cellWalk(session.address, footName(session)),
            spot: `row:cell/${session.address}:act:carry` };
    }

    // The rows a walk into Agents takes to `session`'s page, Cells and then the page, where
    // its talks stand under Talk and its acts after what's known of it: where the launcher
    // goes once something outside Agents talked to it, as Ask's Talk to It does. None where
    // the daemon serves no Cells.
    function pageWalk(session) {
        return places.cellWalk(session.address, footName(session));
    }

    // The rows a door from one of the launcher's other places walks into Agents
    // (Doors.qml): to the page of the cell at `address`, called `name` until its head is
    // read, whether or not the shell holds a session of it, as a landing's cell may have
    // ended; to the page of the machine the node calls `name`; and to the cells of the
    // network the node calls `name`, which are its page's Cells, stepped to through that
    // page so `-` climbs to it. None where the daemon serves no such part of the top. A
    // name is written into a place as the daemon writes one (Mycelium.js's part).
    function cellWalk(address, name) {
        return places.cellWalk(address, name);
    }
    // The row a walk takes to Footprint, as Traffic's door in Network asks
    // it (Doors.qml): its part of the top, which the walk ends in. None
    // where the daemon serves no Footprint, or the top isn't read yet.
    function footprintWalk() {
        const part = places.partRow("footprint");
        return part === null ? [] : [part];
    }
    function machineWalk(name) {
        return places.pageWalk("machines", `machine/${Mycelium.part(name)}`, {
            key: `machine:${name}`,
            name: name,
            glyph: Theme.glyph.computer,
            hue: "machine"
        });
    }
    // The place that lists the cells drawing on the budget named `name`,
    // and the walk to it, under Cells as every lens of them stands, its
    // row saying `label` until the place's head is read.
    function budgetLens(name) {
        return `lens/budget/${Mycelium.part(name)}`;
    }
    function budgetCellsWalk(name, label) {
        return places.pageWalk("cells", budgetLens(name), {
            key: `lens:budget:${name}`,
            name: label || name,
            glyph: Words.glyph("agents:cells")
        });
    }
    function networkCellsWalk(name) {
        const walk = places.networkWalk(name);
        if (walk.length === 0)
            return [];
        const cells = Mycelium.networkCells(name);
        return walk.concat([places.partWalk(cells.page, cells.to, {
            key: cells.key,
            name: Words.name("agents:cells"),
            glyph: Words.glyph("agents:cells")
        })]);
    }

    // Where a link to one of Agents' places leads, as `qs ipc call launcher place` asks it
    // (Launcher.qml's showPlace), by what follows the link's scheme (Mycelium.js's linked):
    // `collection`, the place of the launcher's it opens; `rows`, the walk under it, none
    // for the top, a part's row for Health and Footprint, Footprint then the node's cost
    // for that part of it, offered there as a door's row is (Mycelium.js's nodeCost), and
    // Cells then its page for a cell; and `lands`, the row to rest on there, a quest's in
    // Quests or a budget's in AI Spend, which are the launcher's own. Null for a link that names no place, a part the
    // daemon doesn't serve, a cell nobody here has, or a quest or a budget not listed.
    function placeWalk(said) {
        const place = Mycelium.linked(said)?.place ?? "";
        const here = (rows, lands) => ({ collection: "agents", rows, lands: lands ?? null });
        if (place === "mycelium")
            return here([]);
        const kind = place.split("/")[0];
        if (kind === "cell") {
            const session = heldAt(place.slice(kind.length + 1));
            const rows = session === null ? []
                : places.cellWalk(session.address, footName(session));
            return rows.length === 0 ? null : here(rows);
        }
        const ours = Mycelium.ours(place);
        if (ours !== null) {
            // A landing and the launcher's Machine are stepped to from a page's row
            // alone: a link names neither, so none opens on what isn't a row here.
            const linked = ours.landing === undefined && ours.place === undefined;
            const lands = linked ? lentTo(ours) : null;
            return lands === null ? null
                : { collection: ours.collection, rows: [], lands };
        }
        const cost = Mycelium.nodeCost();
        const part = place === "" ? null : places.partRow(place === cost.to ? cost.page : place);
        if (part === null || place !== cost.to)
            return part === null ? null : here([part]);
        return here([part, places.partWalk(cost.page, cost.to, {
            key: cost.key,
            name: Words.name("agents:footprint:node"),
            glyph: Words.glyph("agents:footprint:node")
        })]);
    }

    // What the foot says when carryTo names a session with no Carry Home a walk could open:
    // that the link named one with none to open, and all that must hold for Agents to list
    // one, in the act's own words.
    function carryless() {
        const said = Words.of("verb:agent:carry").said ?? {};
        return { what: said.unoffered ?? "", why: said.unofferedWhy ?? "" };
    }

    // What the foot says when talkTo names a network: that it didn't talk, and why, since a
    // network has no one lead to say anything to (VKCF3Z, [e1eb0ebe]).
    function leadless() {
        const said = Words.of("verb:agent:talk").said ?? {};
        return { what: said.didNot ?? "", why: said.leadless ?? "" };
    }

    // Words a talk delivered, or anything after, are let go of the field's
    // keeping (Drafts.qml); one that failed stays, for Joel to send again.
    Connections {
        target: provider.source("orchestrators")
        function onTalksChanged() {
            provider.launcher?.drafts?.settle(provider.source("orchestrators").talks);
        }
    }

    // The acts a session's row offers and the one its Return does, as the
    // agents daemon serves its row (SessionRow.offered), so its drawer and
    // its step in list the same; while its row isn't held, SessionRow.js's
    // own for how it stands.
    // One this machine only hears of is offered no act that steers it, whatever its row
    // serves, and Go To alone while its row isn't held (HeardOf.js).
    function offeredOf(session) {
        const row = rowsKind?.held?.[`row:agents:${session.address}`]?.row ?? null;
        const on = HeardOf.livesOn(session.presence);
        const offered = SessionRow.offered(row?.acts, row?.held?.returns, on !== ""
            ? HeardOf.acts(windowedOf(session))
            : SessionRow.acts(stateOf(session), windowedOf(session), session.here));
        const ids = offered.ids.filter(id => HeardOf.offers(on, id));
        // While words of his are kept for it, its page lets them go too (forgetKept),
        // which no Return on its row ever does.
        return { ids: ids.concat(keptFor(session.address).length > 0 ? ["forget"] : []),
            marked: ids.includes(offered.marked) ? offered.marked : ids[0] ?? "" };
    }

    // A session's own acts, in the order its row offers them, each steering
    // it through its inbox but Go To; an orchestrator's row is its
    // session's, with its talks after them. One the daemon serves that
    // this shell has no making of is passed over, and said once in the
    // journal (SessionRow.madeOf), its id quoted, being the daemon's.
    function sessionActs(session) {
        return SessionRow.madeOf(offeredOf(session).ids, id => sessionAct(session, id),
            actsUnmade, id => console.info("launcher: agents was served an act this shell "
                + `has no making of, and passed over it: ${Presented.quoted(String(id))}`));
    }

    // The served acts sessionActs passed over and said so of, by their ids.
    readonly property var actsUnmade: ({})

    // What Close leaves of a session, its worktree or folder and its quest's
    // to-dos, as the agents daemon serves it with its row's Close (row.rs's
    // act); "" before its row is told.
    function leaves(session) {
        return String(served(session)?.leaves ?? "");
    }

    // Whether Close costs enough to ask first, as the agents daemon serves
    // it by the work a session has in flight: costly while a turn is under
    // way, not while it listens, is paused or parked (row.rs's act). Before
    // its row is told, nothing, which asks as long as Close says what stays
    // (Operators.asks).
    function costly(session) {
        const said = served(session)?.costly;
        return typeof said === "boolean" ? { costly: said } : {};
    }

    // A session's Close as its row serves it, or undefined before it's told.
    function served(session) {
        const acts = rowsKind?.held?.[`row:agents:${session.address}`]?.row?.acts ?? [];
        return acts.find(one => one.key === "verb:agent:close");
    }

    // Whether a session has a window to go to: its own here, or one its
    // machine's node attaches elsewhere.
    function windowedOf(session) {
        return !!(session.window || session.kitty || (!session.here && session.attach));
    }

    // Wakes a parked session, its row reading as listening from this key's
    // frame (Joel, 2026-11-07: "it should show right away") until it's
    // parked no more, however it comes back, listening or at work.
    function wakeNow(session) {
        const key = `agent:${session.address}`;
        const his = Pressed.his(provider.launcher);
        // One already waking is waited for, a pi taking seconds to start: a Return more on
        // Wake, which stands on its page until the daemon tells it again, asks no second.
        if (provider.launcher?.becoming?.[key])
            return;
        const id = String(session.presence?.session ?? "");
        const asleep = word("parked");
        const awake = word("listening");
        // Its row as Now and Ask show it, where the daemon has said it, so
        // the waking row keeps what it spent.
        const now = made(session);
        const items = now ? now.sideItems.map(item => (item.said === asleep
            ? Object.assign({}, item, { said: awake }) : item))
            : SessionRow.side(awake, "");
        // How full it is, as its row from the agents daemon says it: the
        // shell isn't told what a session used (PiSource.qml).
        const warns = SessionRow.saysFull(now?.sideItems, Words.of("agents").said?.full);
        // Its row in a place, a lens or what's typed, is its cell's, which the daemon
        // says dormant until its pi is up: held as quiet meanwhile, the rest of its side
        // kept, so Wake reads as done where it's found again. One that says something
        // else first, as needing him, is left to say it.
        const dormant = Words.name("agents:standing:dormant").toLowerCase();
        const quiet = Words.name("agents:standing:quiet").toLowerCase();
        const woken = row => {
            const side = row?.sideItems ?? [];
            if (!side.some(item => item.said === dormant))
                return {};
            const stands = side.map(item => (item.said === dormant
                ? Object.assign({}, item, { said: quiet }) : item));
            return { side: stands.map(item => item.said).join(" \u00b7 "), sideItems: stands,
                hue: SessionRow.hue("listening", false) };
        };
        provider.becomesAll([{ key: key, row: {
            side: items.map(item => item.said).join(" \u00b7 "),
            sideItems: items,
            // Woken, one waiting on Joel still waits on him, so his mark
            // keeps the alert's hue rather than a program's.
            hue: SessionRow.hue(now?.waitsOnJoel ? "needs" : "listening", warns)
        } }, { key: KeysServed.keyServed(`cell:${session.address}`), row: woken, beside: key }],
            provider.footName(session), "wake", {
            done: () => !Sessions.parked.some(one => String(one.presence?.session ?? "") === id),
            within: Sessions.startsWithin
        });
        // One asleep in pi's host wakes as it's viewed, which is the
        // shell's to do, as Go To is; the daemon's wake reaches a holder.
        // One the node refuses, since no holder keeps it this boot, is
        // reopened where it left off, as Sessions' own Wake does.
        // Either way it's his being at it, which the shell's wake, the
        // walk's too, doesn't say.
        if (Sessions.wokenByViewing(session)) {
            Sessions.visit(session.address);
            Sessions.wake(session);
        } else {
            provider.actOn(session, "wake", null,
                answer => Sessions.reopensUnwoken(session, answer), his);
        }
    }

    // Does one of a session's acts as the daemon serves it: its row's ask
    // for it, sent back as it is with what the act says, which the daemon
    // does by steering the session through the node (modules/agents/src/
    // acts.rs), so the shell steers none itself. The answer is said as a
    // steer's is, a refusal by Sessions' unsteered.
    // `took`, where given, may take the answer as its own, saying true,
    // before it's said as the steer's. `his` is whether a key of his made
    // it in the launcher (Pressed.his), which its caller reads as its act
    // starts: only true says so to the daemon, so one that reads nothing,
    // or acts in a later turn, says no key made it.
    // Words for a session this machine only hears of are sent nowhere, and their field
    // is told they stay in it (wordsStay).
    function actOn(session, id, fields, took, his) {
        if (typeof fields?.text === "string" && livesOn(session.address) !== "")
            return wordsStay(session.address, "Talk");
        const acts = rowsKind?.held?.[`row:agents:${session.address}`]?.row?.acts ?? [];
        const ask = acts.find(one => one.key === `verb:agent:${id}`)?.ask
            ?? { ask: id, address: session.address };
        const said = Pressed.sent(Object.assign({}, ask, fields ?? {}), his);
        // An act of his on a session is his being at it (Sessions.qml's
        // visit), as one the shell steers itself says.
        Sessions.visit(session.address);
        if (!rowsKind) {
            Sessions.steered(session.address, null, id);
            return undefined;
        }
        provider.pressSaid(said);
        // Words are a talk, whose answer is judged as one: those the node refuses for a
        // session come to live elsewhere meanwhile are kept, and said so (Sessions'
        // talked).
        const words = typeof fields?.text === "string" ? fields.text : null;
        rowsKind.ask(said, answer => took?.(answer) || (words === null
            ? Sessions.steered(session.address, answer, id)
            : Sessions.talked(session.address, words, answer, id)));
        return undefined;
    }

    // Says in the shell's report what a press goes as, as it's sent
    // (Pressed.reported), for a check that watches a key and a walk.
    function pressSaid(said) {
        const line = Pressed.reported(said);
        if (line !== "")
            Report.say(line);
    }

    // Reopens a closed orchestrator, its row reading as quiet, as a cell
    // that listens stands, until its session is up, so Return on it then
    // goes to that session rather than starting a second while the first
    // is still loading. One with no session to resume starts afresh on its
    // quest, under a new address; one up and parked since is up too.
    function reopenNow(one, orchestrators, key) {
        const its = session => session.address === one.address
            || (!!one.quest && session.presence?.quest === one.quest);
        const up = () => Sessions.running.find(its);
        const awake = Words.name("agents:standing:quiet").toLowerCase();
        provider.becomes(key, {
            side: awake,
            sideItems: [{ said: awake, keep: 3 }],
            hue: SessionRow.hue("listening", false),
            verb: Words.verb("verb:agent:switch"),
            // The row the daemon serves does its Reopen by its first act (ReadyRows.qml's
            // `returns`), which Return and the foot read ahead of the row's own, so it's put
            // by here: left, Return on the row while its pi loads started a second.
            returns: undefined,
            run: () => {
                const session = up();
                if (session)
                    Sessions.goTo(session);
            }
        }, one.name, "reopen", {
            done: () => up() !== undefined || Sessions.parked.some(its),
            within: Sessions.startsWithin
        });
        orchestrators.start(one);
    }

    // One of a session's acts, by its id in SessionRow.js's acts, or null
    // for an id this shell makes nothing of, as a newer daemon's. Go To
    // and Wake take the session as it stands when pressed, since its row
    // is kept while its window moves, and Switch would otherwise go to
    // the old one (Y2YBTS's review of #2521).
    // `as` is the act it's worded as where that isn't its own, as the Talk
    // that answers what a cell asks is served as its Answer.
    // One this machine only hears of has no act that steers it, Talk among them: no field
    // is made for words the node would hand nobody (HeardOf.js's offers).
    function sessionAct(session, id, as) {
        if (!HeardOf.offers(HeardOf.livesOn(session?.presence), id)
            || !HeardOf.offers(livesOn(session?.address), id))
            return null;
        const current = () => provider.sessionAt(session.address) ?? session;
        const act = (id, fields) => thing(Object.assign({
            key: as ?? `verb:agent:${id}`,
            verb: Words.verb(as ?? `verb:agent:${id}`),
            name: Words.name(as ?? `verb:agent:${id}`),
            glyph: Words.glyph(as ?? `verb:agent:${id}`),
            hue: "action"
        }, fields));
        const steered = what => () => provider.actOn(current(), what, null, null,
            Pressed.his(provider.launcher));
        const talked = () => {
            const talk = provider.talking(session.address, session.title);
            const talkWords = Words.of("verb:agent:talk");
            // While it asks Joel something, Return answers it, as its inbox goes unread until
            // its ask ends, and the Talk shows what it asks first (answerTalks).
            const asks = () => {
                const now = provider.answersOf(current());
                return TalkAnswers.asked(now.want, now.asking);
            };
            const draft = String(session.address).toUpperCase();
            return act("talk", {
                ask: asks() !== null ? talkWords.said?.answerAsk ?? "" : talkWords.ask ?? "",
                chip: session.title,
                // Kept by whom it goes to until its talk is delivered.
                draft,
                state: () => provider.told,
                talks: () => provider.answerTalks(current()).concat(talk.talks()),
                // What it asks and his answers to it stand first and whole already; the
                // talks after them are read as any session's.
                // An answer of his that a Return sends on as a line is the one among
                // those first that selects a row (answerRead).
                talkRead: at => provider.answerRead(current(), at)
                    ?? talk.read(at - provider.answerTalks(current()).length),
                heard: talk.heard,
                given: words => {
                    const text = words.trim();
                    if (text === "")
                        return undefined;
                    // What the Talk showed it asking when he pressed Return, while that Talk is
                    // the one held, else what it asks now. An answer goes as Joel's, so only
                    // his own Return gives one: a walk from outside, which any program of his
                    // may ask, is refused (TalkAnswers.onReturn).
                    const his = Pressed.his(provider.launcher);
                    const ret = TalkAnswers.onReturn(TalkAnswers.answering(
                        provider.launcher?.asking?.draft, draft, provider.answersShown, asks()),
                        his);
                    if (ret.act === "refused") {
                        provider.told = TalkAnswers.filled(talkWords.said?.answerWalked ?? "",
                            { name: session.title });
                        provider.launcher?.walkRefused?.(provider.told);
                        return undefined;
                    }
                    if (ret.act === "answer")
                        return provider.answerIn(current(), text, ret.answers, his);
                    // Words that went nowhere stay in the field, and show as no talk.
                    if (provider.actOn(session, "talk", { text }, null, his) === HeardOf.STAYS)
                        return HeardOf.STAYS;
                    talk.said(text);
                    provider.told = (Words.of("orchestrators").said ?? {}).sent
                        ?.replace("{name}", session.title) ?? "";
                    return undefined;
                }
            });
        };
        const made = {
            // Going to the session is reading its answer there. One made
            // for a session not heard yet (topGoTo) and still not heard as
            // it's pressed has nowhere to go, and says so on Agents as a
            // notice's Go To does for a session no longer here, the
            // launcher having shut for it by then, in the words the
            // launcher has for it (its goneSaid: not heard yet while no
            // session here was), heard by the launcher's one rule for an
            // act that did nothing (its toldGone): over a launcher he's
            // opened again by then its foot says so, and over his talk
            // line it waits for his next opening, where it was said to
            // nobody (Y2YBTS's ruling, 2026-12-10 [fd69d5aa]). The
            // journal says the key went nowhere, what was known and who
            // heard, whoever did, so a report of a Go To that did
            // nothing has its why: a word that waits lapses unread a
            // quarter hour on, and one that stayed goes at his next key
            // (#9482's round).
            switch: () => act("switch", { later: true, run: () => {
                const going = current();
                if (going.unheard === true) {
                    const heard = provider.launcher?.toldGone?.() ?? "nobody, with no launcher";
                    // Said whoever heard: a word that waits may lapse unread.
                    console.info("launcher: Go To found no session at "
                        + `${JSON.stringify(String(session.address).toUpperCase())},`
                        + ` the sessions here ${Sessions.heard ? "heard" : "not heard yet"},`
                        + ` heard by: ${heard}`);
                    return;
                }
                provider.heard(session.address);
                Sessions.goTo(going);
                // Only the shell knows he went, so it says so (the seam's
                // Cells): Lately is kept from it.
                places.went(session.address);
            } }),
            // The void is talked to on Super+S's line, its one place (lineOpened).
            talk: () => provider.isVoid(session.address) ? lineOpened("verb:agent:talk")
                : talked(),
            // Its place on the realm's map, in the browser, the launcher closing
            // as Go To's does: what its row was served to open as it's pressed,
            // the link the daemon's, so one served none opens nothing (Joel,
            // 2026-12-05: "go from it to the web or a terminal").
            map: () => act("map", { later: true, run: () => {
                const served = rowsKind?.held?.[`row:agents:${session.address}`]?.row?.acts;
                // The launcher has closed by now, so one that opened
                // nothing, its row gone or served no link since the step
                // in, says so in the journal.
                if (!SessionRow.opened(served, "map", command => Niri.spawn(command)))
                    console.info(`launcher: ${session.address}'s Map was served nothing to open`);
            } }),
            // Wake keeps the launcher, its row reading as it will be at once,
            // since the session wakes in its own window without the focus.
            wake: () => act("wake", { stays: true, run: () => provider.wakeNow(current()) }),
            pause: () => act("pause", { run: steered("pause") }),
            // Carry Home keeps the launcher, its row reading as carrying
            // home at once, since the node takes minutes to end its
            // sessions there and start them here.
            // It says the quest and the machine it sends, so what he
            // presses is what goes.
            carry: () => {
                const served = provider.carryServed(session);
                return act("carry", {
                    stays: true,
                    note: CarryBack.sends(served, Words.of("verb:agent:carry").said ?? {}),
                    run: () => provider.carryHome(current(), served)
                });
            },
            resume: () => act("resume", { run: steered("resume") }),
            // Forget Your Words lets go what is kept for a session no words reach, which
            // nothing puts back, so it ends by its own command, asked first, and is
            // never d's (Y2YBTS, 2026-12-18). Its ask says whose words go, in words of
            // its own, since asked by the session's name it read as forgetting the
            // session. It keeps the launcher, its page showing gone the rows that held them.
            forget: () => act("forget", Object.assign({ stays: true,
                run: () => provider.forgetKept(current()),
                asked: () => String(Words.of("verb:agent:forget").asked ?? "")
                    .replace("{name}", () => session.title) },
                Words.ending("verb:agent:forget"))),
            // Stop ends the turn under way, which nothing puts back, so it's
            // an ending: Return writes :interrupt and a second runs it, as d
            // does. It doesn't ask, as :interrupt is guarded, since the turn
            // lost is the one stopped for going wrong.
            stop: () => act("stop", Object.assign({ run: steered("stop"),
                askedAs: session.address }, Words.ending("verb:agent:stop"))),
            // Close ends the session as /exit does, its window with it,
            // asked first, saying what stays (Confirm.question). The ask
            // names it by its address, since the step-in's path above
            // already says its title, which left no room for the ask.
            close: () => act("close", Object.assign({ run: steered("close"),
                leaves: leaves(session), askedAs: session.address }, costly(session),
                Words.ending("verb:agent:close")))
        };
        // Not made[id]?.(): with that, on niri, every act of a session
        // came back as nothing and its row's Return read "open"
        // (2026-12-05).
        return SessionRow.madeBy(made, id);
    }

    // When a session started, as a clock says it, with its day when that
    // wasn't today.
    function started(at) {
        const when = new Date(at);
        const today = new Date().toDateString() === when.toDateString();
        return Qt.formatDateTime(when, today ? "HH:mm" : "ddd d MMM, HH:mm");
    }

    function verbs(session, quest, spent, family) {
        const presence = session.presence ?? {};
        // Each fact a part, named first (agents:task and the rest), saying
        // its value and copying it.
        const fact = (key, name, side) => copyRow({
            key: `fact:agent:${key}`,
            name: name,
            side: side,
            copy: side,
            glyph: Theme.glyph.agent
        });
        const named = (id, state) => Words.name(`agents:${id}`, state);
        const addresses = presence.addresses ?? [session.address];
        // What of its spend went on its councils and fleets, hidden with it,
        // each named by what it went on.
        const helpers = spent === "" ? []
            : (SpendWatch.helpers[presence.session] ?? [])
                .map(helper => fact(`on:${helper.on}`,
                    helper.on.charAt(0).toUpperCase() + helper.on.slice(1), helper.spent));
        // Its heavy work, what runs and then what waits, as the queue says.
        const jobs = presence.session ? Jobs.of(presence.session).map(job => copyRow({
            key: `fact:agent:job:${job.id}`,
            name: job.what,
            side: job.state === "waiting" ? `${Numbers.ordinal(job.place)} in line` : "running",
            glyph: Theme.glyph[job.state === "waiting" ? "queued" : "running"]
        })) : [];
        const facts = [
            quest !== "" ? fact("quest", named("task"), quest) : null,
            fact("address", named("address", addresses.length === 1 ? "" : "several"),
                addresses.join(", ")),
            presence.owner?.startedAt
                ? fact("started", named("started"), started(presence.owner.startedAt)) : null,
            family ? fact("spent", named("spent"), word("allOf", { spent: family.all }))
                : spent !== "" ? fact("spent", named("spent"), spent) : null,
            family ? fact("own", named("own"), family.own) : null,
            family ? fact("under", named("under"), family.under) : null
        ].concat(helpers, jobs, [
            presence.worksOn ? fact("works", named("works"), presence.worksOn) : null,
            (presence.groups ?? []).length > 0
                ? fact("hears", named("hears"), presence.groups.join(", ")) : null
        ]).filter(row => row !== null);
        // Its acts, then what's known of it, then what Joel said to it and
        // what came of each, newest first.
        const talks = source("orchestrators")?.talksOf(session.address) ?? [];
        return sessionActs(session).concat(keptRows(session), facts, talks);
    }

    function search(typed, learned) {
        return places.search(typed, learned);
    }

    // A cell is found from home by the daemon's search of Cells, which the
    // launcher waits on a moment and lets go as it closes.
    function awaits(letters) {
        return places.awaits(letters);
    }
    function searchRests() {
        places.searchRests();
    }
    // The cells listed while the answer is asked are the last words' finds that still hold
    // the letters (MyceliumPlaces.qml's search), which only stand for it: an answer come
    // late takes their place rather than coming in under them. Taken in place, «lat 4999»
    // typed among 5,000 cells stood on the fifty «lat 49» found for as long as it stayed
    // typed, the one cell asked for never listed (a hand run, 2026-12-14). Only while they
    // stand, though: an answer to words already answered, as one asked again when a found
    // cell changes or a found cell's drawer comes, is said in place, where taken afresh
    // the cells found were listed again in the daemon's order under his cursor with no key
    // pressed (a council, 2026-12-14).
    standsForItsAnswer: places.stoodIn

    // Starting a session on a quest, Start New Work's second row (Joel,
    // 2026-10-28: "i'm also not able to start an orchestrator agent
    // session from the launcher ... it is also a bit non-intuitive"): one
    // row listing the unfinished quests with no session, each the quest's
    // own row, whose Return starts one on it and whose step in holds Start
    // Here (Quests.qml), never a question asked first (VKCF3Z, 2026-11-07
    // [9a4b1dd0]).
    function source(name) {
        return (provider.launcher?.sources ?? []).find(one => one.settings.name === name) ?? null;
    }

    // Made of its words alone, what it holds read as it's stepped into.
    readonly property var start: readNow ? ownKept("start", [Words.all, provider.weight],
        startMade) : madeBefore("start")
    function startMade() {
        const quests = () => (source("quests")?.everything() ?? [])
            .filter(row => row.unfinished && row.verb !== "go to");
        // Its drawer says what it holds, as every row's does (Joel,
        // 2026-11-11 22:00), never the quests, which may be many; a thing,
        // so it's drawn, as Capture's acts are.
        const words = Words.of("agents:start");
        return thingRow({
            key: "agents:start",
            name: Words.name("agents:start"),
            thing: true,
            drawer: () => ({
                eyebrow: (Words.field.drawer ?? {}).place ?? "",
                title: Words.name("agents:start"),
                body: (words.tells ?? {}).holding ?? ""
            }),
            glyph: Theme.glyph.agent,
            hue: "action"
        }, quests);
    }

    // Start New Work (Joel, 16 November: starting new work was too hard to
    // do at all): From a Link, With No Repository, On a Hypha, then one row
    // for each repository the open quests work in, each asking for a link or
    // a few words and asking the agents daemon to sprout them (Sprouting.js), a
    // quest of its own whose session starts held, its window opened for him
    // once it's up (openSprouted). Folded, found by its name.
    // Its rows are made only when it's stepped into (inside), so it costs
    // the first letter typed at home one folded row.
    readonly property var startNewWork: readNow ? ownKept("startNewWork",
        [Words.all, provider.weight], startNewWorkMade) : madeBefore("startNewWork")
    function startNewWorkMade() {
        const words = Words.of("agents:start-new-work");
        const inside = () => {
            provider.askPlaces();
            const named = Words.name("verb:agents:start-new-work:in");
            // A few words alone, which name no place, begin in a folder of their own
            // that the node makes (mycelium's sprout.rs), so nothing asks him where
            // (Joel, 10 December: "it is possible that I will sometimes need to sprout
            // something with no repo associated with it").
            return [newWorkAct("link", "", Words.name("verb:agents:start-new-work:link")),
                newWorkAct("words", "", Words.name("verb:agents:start-new-work:words"))]
                .concat(provider.start !== null ? [provider.start] : [],
                    provider.cloudOffers.length > 0 ? [inTheCloud()] : [])
                .concat(Wheres.acts(provider.startKept, startWheres(),
                    [Words.all, provider.weight], one => newWorkAct("in", one.folder,
                        named.replace("{folder}", () => one.name), one.start)));
        };
        return Object.assign(thingRow({
            key: "agents:start-new-work",
            name: Words.name("agents:start-new-work"),
            thing: true,
            drawer: () => ({
                eyebrow: (Words.field.drawer ?? {}).place ?? "",
                title: Words.name("agents:start-new-work"),
                body: (words.tells ?? {}).holding ?? ""
            }),
            glyph: Theme.glyph.agent,
            hue: "action"
        }, inside), {
            folded: true
        });
    }

    // In the Cloud, Start New Work's row for work on a machine that costs
    // money, which the node picks (Cloud.js), listed only while the node's
    // providers say they could make one (askOffers): a step in to the same
    // places as the In rows, those another machine knows by name, each
    // started by that name. Its drawer says the cheapest machine's price
    // by the hour, where a provider gives one.
    function inTheCloud() {
        const words = Words.of("agents:start-new-work:cloud");
        const cheapest = Cloud.cheapest(provider.cloudOffers);
        const tells = words.tells ?? {};
        const body = cheapest === null ? tells.holding ?? ""
            : String(tells.costs ?? "").replace("{hourly}", () => cheapest.hourly)
                .replace("{currency}", () => cheapest.currency);
        return thingRow({
            key: "agents:start-new-work:cloud",
            name: Words.name("agents:start-new-work:cloud"),
            thing: true,
            drawer: () => ({
                eyebrow: (Words.field.drawer ?? {}).place ?? "",
                title: Words.name("agents:start-new-work:cloud"),
                body: body
            }),
            glyph: Theme.glyph.elsewhere,
            hue: "action"
        }, () => Wheres.acts(provider.cloudKept, Cloud.wheres(startWheres(), startPlaces),
            [Words.all, provider.weight], one => newWorkAct("cloud", one.folder,
                Words.name("verb:agents:start-new-work:cloud")
                    .replace("{folder}", () => one.name), one.start)));
    }
    // Start New Work's In acts and In the Cloud's, each kept while its place
    // says the same (Wheres.acts), so a list landing or a session's move
    // while Joel is inside makes anew only the rows that changed.
    readonly property var startKept: ({ rows: new Map(), parts: [] })
    readonly property var cloudKept: ({ rows: new Map(), parts: [] })

    // One of Start New Work's acts: `id` link, words, in or cloud, at `folder` where
    // one is given, as `name`, sprouting in `start`, the folder unless said,
    // and `on` where it starts elsewhere: "cloud", or a machine by its name
    // (Cloud.ask). In the Cloud's acts start in the cloud, each at a place's
    // name, read again at Return as an In act's start is.
    // Keyed by its folder, never its start, so a list of places landing
    // while Joel is on a row that changes how it starts (a quest's folder
    // found to be a zone) leaves him on the same row, not a dimmed one. Its
    // start is read again at Return, so a field entered before the list
    // landed starts as the row now says.
    function newWorkAct(id, folder, name, start, on) {
        const key = folder === "" ? `verb:agents:start-new-work:${id}`
            : `verb:agents:start-new-work:${id}:${folder}`;
        const elsewhere = id === "cloud" ? "cloud" : String(on ?? "");
        return thing({
            key: key,
            verb: Words.verb(`verb:agents:start-new-work:${id}`),
            name: name,
            glyph: Words.glyph(`verb:agents:start-new-work:${id}`),
            hue: "action",
            // One of a run of them is weighed for the foot (Wheres.alike).
            keysAlike: Wheres.alike(id),
            ask: Words.of(`verb:agents:start-new-work:${id}`).ask ?? "",
            // A folder's field opens on words a start refused for want of
            // one carried here (askWhere).
            offered: () => id === "in" || id === "cloud" ? provider.sproutCarried : "",
            state: () => provider.sproutSaid[key] ?? "",
            // The mark its state wears under the words: a glyph's name, running
            // while it's under way, done once started, failed when refused.
            mark: () => provider.sproutMarked[key] ?? "",
            // Words to start work are a sentence or two, so they take lines
            // of their own under the path (Prompt's composes), and stay in
            // muted ink once given while the start is under way, with the
            // moment it began, so the launcher says it took and counts
            // the seconds since (Joel, 2026-11-25 14:33: "no confirmation
            // that it took my enter").
            composes: true,
            taken: () => provider.underWay(key),
            since: () => provider.underWay(key) ? provider.sproutSince : 0,
            given: said => provider.sprout(key, said, start === undefined ? folder
                : Wheres.startAt(id === "cloud" ? Cloud.wheres(startWheres(), startPlaces)
                    : startWheres(), folder, start), elsewhere)
        });
    }

    // New work a mycelium: link offers, as `qs ipc call launcher newWork`
    // hands it (Launcher.qml's newWork): From a Link's act, the words to
    // fill its field with and what the foot says over them, naming the
    // session it came from by its quest's name where one here has that
    // address (Sprouting.offered); or null where it offers no plain words.
    // Its act starts nothing until Joel's own Return (sprout's fromJoel).
    // `on` says where the link's page would start it: "" where it's left to
    // the node, "cloud", or a machine by its name, which its act's name says.
    function newWorkFor(words, from, on) {
        const offer = Sprouting.offered(words, from, address => {
            const session = heldAt(address);
            return session === null ? null : Sessions.named(session).title;
        });
        if (offer === null)
            return null;
        // A link's act opens over Agents' rows, never through Start New
        // Work's, so it asks for the places itself: refused for want of a
        // repository, it steps back onto them (askWhere).
        provider.askPlaces();
        const said = sproutWords();
        // A link that names nowhere starts where Start New Work's From a Link does.
        const where = String(on ?? "") === "" ? {} : Cloud.onOf(Cloud.linked(on));
        const elsewhere = where === null ? "" : where.needs !== undefined ? "cloud"
            : where.on ?? "";
        // Its Return asks the cloud, so the offers are asked now too rather
        // than only by the opening after it, which may be up to half a
        // minute behind (Cloud.refused says so until they come).
        if (elsewhere === "cloud")
            provider.askOffers();
        const suffix = elsewhere === "" ? "" : elsewhere === "cloud" ? said.inTheCloud ?? ""
            : String(said.onMachine ?? "").replace("{machine}", () => elsewhere);
        const link = Words.name("verb:agents:start-new-work:link");
        // A misshaped `on` still fills the field, so Joel sees what the page
        // offered, but its Return is refused (Cloud.ask refuses "-"), as is the cloud's
        // while it offers nothing this node can take.
        const act = newWorkAct("link", "", suffix === "" ? link : `${link}, ${suffix}`,
            undefined, where === null ? "-" : elsewhere);
        // Fresh words, so how the last start ended is no longer theirs to show,
        // unless one is still starting, or the page offers again the words of a
        // start still coming up: its Return keeps that start's receipt and its
        // window's keys (sproutHeardAgain), which a stamp here would take.
        const offered = { key: act.key, words: String(offer.words ?? ""), on: elsewhere };
        if (sprouting !== act.key
            && StartSaid.underWayAgain(sproutsUnderWay(), offered) === null) {
            sproutPressed = Openings.pressedAt(sproutPressed, act.key, Date.now());
            sproutSays(act.key, "");
        }
        return {
            act: act,
            words: offer.words,
            from: offer.from,
            said: Sprouting.offeredSaid(offer, Words.of("agents:start-new-work").said)
        };
    }

    // How each Start New Work act stands, by its key, as that act says it:
    // starting, how it ended (Sprouting.js), why it asked nothing, or that
    // the last is still starting. One runs at a time; `sprouting` is the
    // key of the act it's for, "" while none runs, and `sprouts` counts
    // them, so an answer heard after its patience ran out says nothing.
    property var sproutSaid: ({})
    property var sproutMarked: ({})
    property string sprouting: ""
    property int sprouts: 0
    // How the start asked as the act `key` stands, said as it ends (Sprouting.ended's
    // `how`), then, for one that started held, once more: `{ started: true, up: true,
    // address, machine, held }` as its session comes up, the address it goes by then,
    // which the node's answer never names, or `{ started: false, why, held }` where it
    // wasn't up in time, each by the hold it started under, so a listener that asked
    // several on one key tells whose it is. For a start asked from outside Start New
    // Work's rows, which no row's state
    // says: the void's line tells the void by it (TalkLine.qml's startStood).
    signal sproutStood(string key, var how)
    // When each act was last pressed, by its key, so a start still coming
    // up never says over what a later Return on its act says (said, below).
    property var sproutPressed: ({})
    // When the start running began, as Date.now() said it.
    property real sproutSince: 0
    // Whether the start `key` asked is under way: asked of the node, or started and
    // waiting for its session to come up before its window opens, which took three
    // minutes on 25 November. A window opened sooner was blank all that while.
    function underWay(key) {
        return sprouting === key || openings.some(one => one.key === key);
    }
    // The starts made this hour, started or unanswered (StartSaid.made), so
    // the same words given again to the same act say when they started
    // rather than starting the work twice (Joel, 2026-11-25: "no clue if i
    // did it once, twice, thrice or not at all"). Kept for the shell's life
    // alone, since the daemon keeps none of Joel's words (starts.rs).
    property var sproutsMade: []
    function sproutSays(key, text, mark) {
        sproutSaid = Object.assign({}, sproutSaid, { [key]: String(text ?? "") });
        sproutMarked = Object.assign({}, sproutMarked,
            { [key]: text ? mark ?? "failed" : "" });
    }
    // The start `one` under way (the one asked, which holds no `held`, or
    // an opening) given again by Joel's Return: what's pressed and typed
    // counts from this Return, so its window still opens and takes the keys
    // once it's up (Openings.takesKeys) rather than being left for Go To.
    function sproutHeardAgain(one) {
        const launcher = provider.launcher ?? null;
        const asked = one.held === undefined;
        const mark = given => Object.assign({}, given, { keys: launcher?.keysTaken ?? -1,
            letters: launcher?.lettersAt ?? 0 });
        const marking = () => {
            if (asked)
                sproutGiven = mark(sproutGiven);
            else
                openings = openings.map(each => each.held === one.held
                    && each.machine === one.machine ? mark(each) : each);
        };
        marking();
        // Marked again once the Return is through (Launcher.qml's give), as a
        // start's first Return is.
        Qt.callLater(marking);
    }
    // The starts under way, each { key, words, on }: the one asked of the
    // node, then every opening whose session is still coming up.
    function sproutsUnderWay() {
        return (sprouting === "" ? []
            : [Object.assign({ key: sprouting }, sproutGiven)]).concat(openings);
    }
    // `on` is "" for work started here, or where it starts elsewhere:
    // "cloud", or a machine by its name (Cloud.ask). `door` is "line" where the talk
    // line asked it, which the daemon says to the node as the start's surface where
    // the shell asks (modules/agents/src/sprout.rs's door), so the cell begun is told
    // it came of a line said there; left out, it is the launcher's own. `under` is
    // the id the void's program minted for the hypha of a cell that line starts
    // (TalkVoid.js's unheld), which the daemon says to the node as `quest_as`.
    // Gives what it did, for a caller that must say so itself (StartsLeft.qml's
    // startAgain): "asked",
    // or which of its refusals it came to.
    function sprout(key, said, folder, on, door, under) {
        const elsewhere = String(on ?? "");
        const words = Words.of("agents:start-new-work").said ?? {};
        // Asked from outside, or with no launcher to say whose Return it
        // was, it starts nothing (Sprouting.fromJoel).
        const launcher = provider.launcher ?? null;
        if (!Sprouting.fromJoel(launcher)) {
            sproutSays(key, words.outside);
            launcher?.walkRefused(words.outside);
            // The walk is told, and it isn't Joel's, so only the journal
            // says it: a notice would let any program put one on his screen.
            console.info(`launcher: new work wasn't started: ${words.outside}`);
            return "outside";
        }
        const pressed = Date.now();
        // The same row's Return again while its own start is under way,
        // asked or its session still coming up, keeps the receipt it
        // already says rather than saying it's busy or started over it: a
        // start in the cloud can take minutes, and Joel must still see it
        // took (2026-11-25 14:33: "no clue if i did it once, twice,
        // thrice"). Other words on the same row, as another page's link,
        // or the same for another place, are new work (StartSaid.underWayAgain).
        const asked = { key, words: said, on: elsewhere };
        const same = StartSaid.underWayAgain(sproutsUnderWay(), asked);
        if (same !== null) {
            sproutHeardAgain(same);
            console.info("launcher: new work's Return was heard again while it starts");
            return "heard";
        }
        if (sprouting !== "") {
            // The start still asked says on as it comes up, over the busy words its
            // answer takes the place of, so its own act is left unstamped; any other
            // is stamped, so an older start's late words don't write over them.
            if (key !== sprouting)
                sproutPressed = Openings.pressedAt(sproutPressed, key, pressed);
            sproutSays(key, words.busy, "pending");
            sproutReaches({ started: false, why: words.busy });
            sproutEnded(pressed, { why: words.busy });
            return "busy";
        }
        // A walk's Return, refused above, stamps nothing, so no walk from
        // outside quiets a start still coming up. A link offer, which any
        // program may make while the launcher is free, stamps its own act's
        // row, which it gives fresh words (newWorkFor); the start is still
        // told in the foot or as a notice.
        sproutPressed = Openings.pressedAt(sproutPressed, key, pressed);
        const again = StartSaid.again(sproutsMade, asked, Date.now());
        if (again !== null) {
            sproutsMade = StartSaid.told(sproutsMade, again, Date.now());
            const told = again.answered ? words.again : words.againUnanswered;
            sproutSays(key, String(told ?? "").replace("{at}", StartSaid.clock(again)),
                again.answered ? "done" : "pending");
            console.info("launcher: new work wasn't started again: the same words were "
                + `asked at ${StartSaid.clock(again)}`);
            return "again";
        }
        // A Return to the cloud with none offered asks again first
        // (Cloud.asksNow), in case what held them passed, and is then
        // said as what is known: the why the last ask came back with, or,
        // with nothing heard yet, that they haven't come (Cloud.offeredNow).
        // A daemon missing answers at once, so its why is said this Return
        // (Cloud.returning).
        const offersKept = () => ({ asking: provider.cloudAsking, at: provider.cloudOffersAt,
            offers: provider.cloudOffers, unoffered: provider.cloudUnoffered });
        const offered = Cloud.onOf(elsewhere)?.needs === undefined
            ? Cloud.offeredNow(provider.cloudOffersAt, provider.cloudOffers,
                provider.cloudUnoffered)
            : Cloud.returning(offersKept, () => provider.askOffers(true), Date.now());
        const ask = elsewhere === "" ? Sprouting.ask(said, folder)
            : Cloud.ask(said, folder, elsewhere, offered);
        if (ask === null) {
            const why = elsewhere === "" || Sprouting.ask(said, "") === null
                ? Sprouting.refused(said, elsewhere === "" ? folder : "", words)
                : Cloud.refused(folder, elsewhere, offered, words);
            sproutSays(key, why);
            sproutReaches({ started: false, why: why });
            sproutEnded(pressed, { why: why });
            return "refused";
        }
        sprouting = key;
        sproutSince = Date.now();
        sprouts += 1;
        // Its Return already counted in keysTaken (Prompt.qml), so only a key after counts.
        sproutGiven = { words: String(said), on: elsewhere, letters: launcher.lettersAt,
            keys: launcher.keysTaken, at: pressed };
        sproutCarried = "";
        sproutOn = elsewhere;
        const sprout = sprouts;
        // Marked again once the Return that gave the words is through (Launcher.qml's
        // give), so only a key after it counts.
        Qt.callLater(() => {
            if (sprouts === sprout)
                sproutGiven = Object.assign({}, sproutGiven, { letters: launcher.lettersAt });
        });
        sproutSays(key, elsewhere === "" ? words.starting : elsewhere === "cloud"
            ? words.startingCloud : String(words.startingOn ?? "")
                .replace("{machine}", () => elsewhere), "running");
        // Work elsewhere may wait on a machine being made (Cloud.PATIENCE_MS).
        sproutPatience.interval = elsewhere === "" ? Sprouting.PATIENCE_MS : Cloud.PATIENCE_MS;
        sproutPatience.restart();
        const token = Sprouting.token(Date.now(), Math.random());
        sproutTokens[token] = "asking";
        sproutToken = token;
        // Kept until it's seen through (StartsLeft.js); the talk line says its own.
        if (door !== "line")
            startsLeft.asked({ asked: pressed, token, key, words: said, folder, on: elsewhere });
        const heard = answer => {
            // Dropped with the daemon as it asked: the daemon kept the start before it
            // asked the node, so the record it serves again is the answer (sproutsKept),
            // or the patience's, never one of each. Told here at once, this shell's
            // "unanswered" and the record's end would both reach Joel. So too one the
            // patience ended unanswered, whose record answers it late (sproutsKept):
            // said told here, the daemon would drop that record unserved.
            if (answer === null && (sproutTokens[token] === "asking"
                || Object.keys(sproutUnanswered).includes(token))) {
                console.info("launcher: the agents daemon went as a start asked; "
                    + "awaiting its record");
                return;
            }
            const how = Sprouting.ended(answer, sproutWords());
            sproutTokens[token] = "ended";
            const late = sproutUnanswered[token];
            delete sproutUnanswered[token];
            if (sprout === sprouts && sprouting !== "")
                sprouted(how);
            else if (late !== undefined)
                lateEnded(how, late);
            else
                // Its record ended it first (sproutsKept), and was told then.
                console.info(`launcher: heard after its record, ${Sprouting.reach(how,
                    sproutWords()).journal}`);
            sproutTold([token]);
        };
        // With no daemon to send it to, nothing is kept, so none is to come.
        if (rowsKind && rowsKind.wire !== null)
            rowsKind.ask(Object.assign({ start: token }, ask,
                door === "line" ? { surface: door } : {},
                typeof under === "string" && under !== "" ? { quest_as: under } : {}),
                heard);
        else
            sprouted(Sprouting.ended(null, sproutWords()));
        return "asked";
    }
    // No answer at all is none (Sprouting.PATIENCE_MS).
    Timer {
        id: sproutPatience
        interval: Sprouting.PATIENCE_MS
        onTriggered: {
            if (provider.sprouting === "")
                return;
            // Ended here unanswered, so it may yet end, late (lateEnded).
            provider.sproutUnanswered[provider.sproutToken] = { key: provider.sprouting,
                asked: provider.sproutGiven.at };
            provider.sprouted(Sprouting.ended(null, provider.sproutWords()));
        }
    }
    function sproutWords() {
        return Words.of("agents:start-new-work").said ?? {};
    }

    // The daemon keeps each start from its ask until this shell says it
    // told Joel how it ended (starts.rs), so a start outlives a shell or a
    // daemon started again under it. `sproutTokens` is how this shell
    // stands on each it named, by token: "asking", "ended" or "told". One
    // kept that it never heard the end of, asked by a shell before it or
    // cut off by a restart, is told as a start's end is, and opens no
    // window, since nobody waits on it, once it has stood kept a moment
    // (`sproutSeen`, when first seen), its asker has surely told it, and
    // the daemon, asked again, still keeps it (sproutsChecked); every one
    // but those still asked or waited on is then said told
    // (Sprouting.untold). One still asked whose answer went with the
    // daemon is answered by its record. A told the daemon didn't take is
    // said again (sproutAgain).
    property var sproutTokens: ({})
    // Those the patience ended unanswered (sproutPatience), by token, each the
    // act it was asked from (`{ key, asked }`): each is ended late, once, by
    // whichever of its answer and its record comes first (lateEnded). One the
    // daemon said unanswered, or its record ended, was told as it ended.
    property var sproutUnanswered: ({})
    property var sproutSeen: ({})
    // The tokens of those to tell being asked for again (sproutsChecked).
    property var sproutChecking: ({})
    // The token of the start running, "" while none runs.
    property string sproutToken: ""
    // The tokens of the starts the daemon serves a record of now, each of
    // which that record ends (StartsLeft.heard).
    function sproutsServed() {
        return Object.values(rowsKind?.held ?? {}).filter(one => one?.kind === "start")
            .map(one => String(one.start?.token ?? ""));
    }
    function sproutsKept(held) {
        const kept = Object.values(held).filter(one => one?.kind === "start")
            .map(one => one.start ?? {});
        const now = Date.now();
        const stood = Sprouting.untold(kept, sproutTokens, sproutSeen, now);
        const answeredLate = kept.filter(one => Object.keys(sproutUnanswered)
            .includes(one.token));
        answeredLate.forEach(one => {
            const act = sproutUnanswered[one.token];
            delete sproutUnanswered[one.token];
            lateEnded(Sprouting.ended(one.ended, sproutWords()), act);
        });
        stood.waiting.forEach(token => {
            if (!Object.keys(sproutSeen).includes(token))
                sproutSeen[token] = now;
        });
        if (stood.waiting.length > 0)
            sproutAgainIn(Sprouting.SETTLE_MS);
        const checking = token => Object.keys(sproutChecking).includes(token);
        const tell = stood.tell.filter(one => !checking(one.token));
        const telling = tell.map(one => one.token);
        sproutTold(stood.told.filter(token => !checking(token) && !telling.includes(token)));
        if (tell.length > 0 && rowsKind) {
            telling.forEach(token => {
                sproutChecking[token] = true;
            });
            rowsKind.ask({ ask: "sprout-kept", starts: telling },
                answer => sproutsChecked(tell, answer));
        }
        // One the file keeps that neither this shell nor the daemon will end is ended.
        startsLeft.unheard();
        // The start still asked, whose answer went with the daemon, ends as it kept it: last,
        // since sprouted looks at the kept starts again, and those being checked are marked.
        const answered = stood.answered.find(one => one.token === sproutToken);
        if (answered !== undefined && sprouting !== "")
            sprouted(Sprouting.ended(answered.ended, sproutWords()));
    }
    // Tells those of `tell` the daemon still keeps by its `answer` to
    // sprout-kept (Sprouting.stillKept): one its asker told since is kept
    // no more. With no answer, or a refusal, they're asked again in a moment.
    function sproutsChecked(tell, answer) {
        tell.forEach(one => {
            delete sproutChecking[one.token];
        });
        if (!Array.isArray(answer?.kept)) {
            sproutAgainIn(Sprouting.SETTLE_MS);
            return;
        }
        const still = Sprouting.stillKept(tell, answer);
        tell.forEach(one => {
            sproutTokens[one.token] = "ended";
        });
        still.forEach(one => {
            const how = Sprouting.ended(one.ended, sproutWords());
            // One this shell's file holds, asked by the shell before it, ends as its own
            // does: by its act and his Return, so its end is journalled and For You holds it.
            const mine = startsLeft.startBy(one.token);
            sproutReaches(how);
            if (mine !== null) {
                sproutEnded(mine.asked, Openings.endOf(how, false));
                startsLeft.answered(mine.asked, how, Sprouting.told(how, sproutWords()));
            }
            watchFor(how, mine === null ? { key: `start:${one.token}` }
                : { key: mine.key, asked: mine.asked });
        });
        if (still.length > 0)
            openSprouted();
        sproutTold(still.map(one => one.token));
    }
    // Watches for the session of `how`, a start no act waits on, from `act`
    // (Openings.watching), so Joel is told when it's up or lost. Whether it does.
    function watchFor(how, act) {
        const one = Openings.watching(openings, how, act, Date.now());
        if (one === null)
            return false;
        openings = openings.concat([one]);
        return true;
    }
    // How a start the patience ended ended after all, asked from `act`
    // (`{ key, asked }`): no act waits on it, so it's said on its act unless
    // that was pressed since, refused or unheld it's told as a notice, and
    // held it's watched as a kept one is, so Joel hears when it's up; its
    // keys long given back, it's said as one that shows in Agents. Ended
    // unanswered again, it's journalled only: the patience said so.
    function lateEnded(how, act) {
        const reach = Sprouting.reach(how, sproutWords());
        console.info(`launcher: late, ${reach.journal}`);
        sproutEnded(act.asked, Openings.endOf(how, false));
        if (how.unanswered === true)
            return;
        startsLeft.answered(act.asked, how, Sprouting.told(how, sproutWords()));
        if (Openings.saysOnAct(sproutPressed, act.key, act.asked))
            sproutSays(act.key, Sprouting.told(Openings.promised(how, { keys: -1 }),
                sproutWords()), how.started ? "done" : "failed");
        if (reach.told !== null)
            sproutNoticed([reach.told]);
        if (watchFor(how, act))
            openSprouted();
    }
    function sproutTold(tokens) {
        if (tokens.length === 0 || !rowsKind)
            return;
        tokens.forEach(token => {
            sproutTokens[token] = "told";
        });
        rowsKind.ask({ ask: "sprout-told", starts: tokens }, answer => {
            if (answer !== null && answer.error === undefined)
                return;
            // The daemon's words can name a session, so they're said as errorShown
            // says a daemon's error.
            const why = answer?.error === undefined ? "no daemon answered"
                : ActsSaid.errorShown(answer.error, Options.reports);
            console.info(`launcher: a start's told wasn't taken: ${why}`);
            tokens.filter(token => sproutTokens[token] === "told").forEach(token => {
                sproutTokens[token] = "ended";
            });
            sproutAgainIn(Sprouting.TOLD_AGAIN_MS);
        });
    }
    // Looks at the kept starts again in `ms`, or sooner if already due.
    function sproutAgainIn(ms) {
        if (sproutAgain.running && sproutAgain.interval <= ms)
            return;
        sproutAgain.interval = ms;
        sproutAgain.restart();
    }
    Timer {
        id: sproutAgain

        onTriggered: provider.sproutsKept(provider.rowsKind?.held ?? {})
    }
    // How the running act ended, said on it and in the journal; another
    // may start from here. One started opens once its session is up.
    function sprouted(how) {
        const key = sprouting;
        // Ended by this shell's own patience, its answer may yet end it late (lateEnded).
        const mayYet = Object.keys(sproutUnanswered).includes(sproutToken);
        sprouting = "";
        sproutPatience.stop();
        // Ended here, by its answer or by the patience running out, so the
        // daemon's record of it, heard already or to come, is said told.
        if (sproutTokens[sproutToken] === "asking") {
            sproutTokens[sproutToken] = "ended";
        }
        sproutToken = "";
        const where = Sprouting.asksWhere(how) && askWhere(key);
        const text = where ? Sprouting.toldWhere(how, sproutWords())
            : Sprouting.told(Openings.promised(how, sproutGiven), sproutWords());
        sproutSays(key, text, how.started ? how.held !== "" ? "running" : "done" : "failed");
        // Told Joel before the daemon is told it's told, so it's kept until he is.
        sproutReaches(how, where ? text : null);
        startsLeft.answered(sproutGiven.at, how, where ? "" : text);
        sproutEnded(sproutGiven.at, Openings.endOf(how, where || mayYet));
        sproutsKept(rowsKind?.held ?? {});
        Report.say(how.started ? `sprouted new work on ${how.machine}`
            : `couldn't sprout new work: ${how.why}`);
        sproutsMade = StartSaid.made(sproutsMade,
            { key: key, words: sproutGiven.words, on: sproutGiven.on }, how, Date.now());
        sproutStood(key, how);
        if (how.started && how.held !== "") {
            openings = openings.concat([Openings.opening(how, key, sproutGiven, Date.now())]);
            openSprouted();
        }
    }

    // Says how a start ended beyond its own row (Sprouting.reach): in the
    // journal always, and told Joel when it opens no window, so no start
    // he gives ends unseen.
    function sproutReaches(how, toldAs) {
        const reach = Sprouting.reach(how, sproutWords());
        console.info(`launcher: ${reach.journal}`);
        const told = toldAs ?? reach.told;
        if (told !== null)
            sproutTell([told]);
    }

    // The words of the start running, and the launcher's lettersAt and
    // keysTaken and the time at its Return; and the words a start refused
    // for want of a repository carries to the folder Joel picks next, ""
    // when none does.
    property var sproutGiven: ({ words: "", letters: 0, keys: -1, at: 0 })
    property string sproutCarried: ""
    // Where the start running was asked to run: "" where the node picks,
    // "cloud", or a machine by its name (sprout's `on`).
    property string sproutOn: ""
    // Steps Joel out of the act `key`, whose start wanted a repository, back
    // onto Start New Work's folders, its words carried to whichever he picks
    // (Sprouting.asksWhere), only while he's still in its field to be
    // stepped back (Sprouting.stepsBack). Whether it did.
    function askWhere(key) {
        const launcher = provider.launcher ?? null;
        if (!Sprouting.stepsBack(launcher, key, sproutGiven.letters, startWheres().length))
            return false;
        // A link's From a Link (newWorkFor) opens over Agents' rows, not Start New Work's, so
        // stepping out of it steps into Start New Work too.
        // In the Cloud's acts step back to its own rows, so the words then
        // start in the cloud as he meant, not here. A link's act asked to
        // run elsewhere has no rows of its own there, so it stays where it
        // is, its refusal told, and carries no words to a local row.
        const under = launcher.held[launcher.held.length - 2]?.row?.key ?? "";
        if (provider.sproutOn !== "" && under !== "agents:start-new-work:cloud")
            return false;
        sproutCarried = sproutGiven.words;
        launcher.back();
        if (under !== "agents:start-new-work" && under !== "agents:start-new-work:cloud")
            launcher.enter(startNewWorkMade());
        console.info("launcher: new work wanted a repository; asking where it starts");
        return true;
    }
    // Where Start New Work can begin, as the realm's node last listed them
    // (the agents daemon's places.rs), asked again the first time Start New
    // Work is stepped into at an opening, so a zone or checkout made since is
    // there by the next, and read once as each list comes (Wheres.listable).
    // Never as it opens: a node's 2000 places are some 200 KB for the
    // shell's thread to read, which every opening paid, For You's among them,
    // though only Start New Work lists them (25 November). None until it first
    // answers, which leaves the quests' folders; where it can't, the last
    // list stays, why journalled once as each new why comes rather than at
    // every opening (Wheres.heard). One ask is out at a time, so a node
    // that's stuck isn't asked again at each opening; the daemon answers
    // every ask, with none when it goes (Daemon.qml's gone). A new list
    // says the rows changed, so one landing while Joel is inside Start New
    // Work is drawn there and then, not at the next opening.
    property var startPlaces: []
    // Whether the node's list was as long as any is read, so may be short of a
    // place (Wheres.heard's cut): the talk line then leaves a zone he names
    // that isn't listed to the node to judge. It stands with the list it was
    // heard with, so it's set at each list heard, the same rows or not, and
    // kept where the node gave none.
    property bool startPlacesCut: false
    property string startPlacesUnlisted: ""
    property bool startPlacesAsking: false
    // Whether they were asked since the launcher opened, so its rows made
    // again as the list lands don't ask again.
    property bool startPlacesAsked: false
    // `pressed` asks though they were asked since the launcher opened, where none are
    // listed: a start typed on the talk line opens no launcher, so one ask the node
    // didn't answer left every start after it with no place to begin at.
    function askPlaces(pressed) {
        const daemon = rowsKind ?? null;
        const again = pressed === true && provider.startPlaces.length === 0;
        if (daemon === null || provider.startPlacesAsking
            || (provider.startPlacesAsked && !again))
            return;
        provider.startPlacesAsking = true;
        provider.startPlacesAsked = true;
        daemon.ask({ ask: "places" }, answer => {
            provider.startPlacesAsking = false;
            const begun = Date.now();
            const heard = Wheres.heard(provider.startPlacesUnlisted, answer);
            const differs = heard.places !== null
                && Wheres.differs(provider.startPlaces, heard.places);
            // Read outside every opening's own measure, so a list that
            // holds the thread past a frame or three says so itself.
            const took = Date.now() - begun;
            if (took > 50)
                console.info(`launcher: places read in ${took} ms`);
            if (differs) {
                provider.startPlaces = heard.places;
                provider.changed();
            }
            if (heard.places !== null)
                provider.startPlacesCut = heard.cut;
            provider.startPlacesUnlisted = heard.unlisted;
            if (heard.journal !== null)
                console.info(`launcher: no places to start in: ${heard.journal}`);
        });
    }
    // What the node's providers say they could make, as the agents daemon's
    // offers.rs last heard it (Cloud.heard), so In the Cloud is listed only
    // where a machine can be had. A provider's program runs for each ask,
    // for up to half a minute, so it's asked at an opening only once the
    // last answer is ten minutes old (Cloud.stale), one ask out at a time;
    // where it can't say, the last offers stay, why journalled once as each
    // new why comes. New offers, or none where there were some, draw
    // Start New Work's rows again.
    property var cloudOffers: []
    property real cloudOffersAt: 0
    property string cloudUnoffered: ""
    property bool cloudAsking: false
    // `pressed` where a start's Return asks (Cloud.asksNow).
    function askOffers(pressed) {
        const kept = {
            asking: provider.cloudAsking,
            at: provider.cloudOffersAt,
            offers: provider.cloudOffers
        };
        if (!Cloud.asksNow(kept, Date.now(), pressed === true))
            return;
        // With no daemon to ask, no answer comes, so it is heard as none
        // (Cloud.heard's NO_ANSWER), never left as not heard yet for good.
        const daemon = rowsKind ?? null;
        if (daemon === null) {
            provider.offersCame(null);
            return;
        }
        provider.cloudAsking = true;
        daemon.ask({ ask: "offers" }, answer => {
            provider.cloudAsking = false;
            provider.offersCame(answer);
        });
    }
    // What an offers `answer` changes (Cloud.answered), kept and journalled.
    function offersCame(answer) {
        const kept = Cloud.answered({
            offers: provider.cloudOffers,
            at: provider.cloudOffersAt,
            unoffered: provider.cloudUnoffered
        }, answer, Date.now());
        provider.cloudOffersAt = kept.at;
        provider.cloudUnoffered = kept.unoffered;
        if (kept.changed) {
            provider.cloudOffers = kept.offers;
            provider.changed();
        }
        if (kept.journal !== null)
            console.info(`launcher: the cloud offers nothing known: ${kept.journal}`);
    }
    // Start New Work's In rows (Wheres.wheres): his quests' folders, then the
    // node's places, a big repository's zones among them.
    function startWheres() {
        return Wheres.wheres(source("quests")?.folders() ?? [], startPlaces);
    }
    // What each of those names as its folder, which a start's own could be taken for
    // where a row says it short (StartsLeft.folderSaid).
    function startFolders() {
        return startWheres().map(one => one.start);
    }
    // Tells Joel how starts ended: in the foot while the card is up, and
    // as a notice while it's shut or if it shuts soon after the foot said
    // it (sproutFooted, Sprouting.noticedAtShut), since a shut launcher may
    // not open for hours. That's a notice where an act's end is otherwise the
    // foot's alone (Joel, 18 November, of a start he shut the launcher on
    // five seconds after: "things I send in must be seen through").
    function sproutTell(told) {
        const launcher = provider.launcher ?? null;
        const name = Words.name("agents:start-new-work");
        if (launcher !== null && (launcher.open || launcher.opening)) {
            const now = Date.now();
            const unread = Sprouting.noticedAtShut(sproutFooted, launcher.keysTaken, now)
                ? sproutFooted.told : [];
            const shown = unread.concat(told).map(text => [name, text]);
            launcher.tellOnOpen(shown, true);
            sproutFooted = { told: unread.concat(told), keys: launcher.keysTaken, at: now,
                shown };
        } else {
            sproutNoticed(told);
        }
    }
    property var sproutFooted: null
    function sproutNoticed(told) {
        const name = Words.name("agents:start-new-work");
        Niri.spawn(["notify-send", "--app-name=Agents", "--", name,
            Sprouting.noticeBody(told)]);
    }
    // The launcher shut, or its opening was let go: what the foot said of
    // a start, unread by Sprouting.noticedAtShut, is noticed, and the foot
    // forgets it, so the next opening doesn't say it again.
    function sproutShut() {
        const footed = sproutFooted;
        const launcher = provider.launcher ?? null;
        sproutFooted = null;
        sproutCarried = "";
        // No opening takes the keys once he's shut it, one still asked included, so
        // an act that promised a window says instead it shows in Agents once it's up.
        Openings.unpromised(openings).forEach(each => {
            if (Openings.saysOnAct(sproutPressed, each.one.key, Openings.askedOf(each.one)))
                sproutSays(each.one.key, Sprouting.told(each.how, sproutWords()), "pending");
        });
        openings = Openings.shutOn(openings);
        sproutGiven = Openings.spent(sproutGiven);
        if (launcher === null
            || !Sprouting.noticedAtShut(footed, launcher.keysTaken, Date.now()))
            return;
        sproutNoticed(footed.told);
        footCleared(launcher, footed.shown);
    }

    // The sprouts waiting for their sessions, each `{ key, held, machine,
    // since, asked, keys, letters, late, told }` (Openings.opening), `since`
    // the time of its answer, `asked`, `keys` and `letters` the time,
    // keysTaken and lettersAt at its Return (keys -1 once the launcher shut,
    // or with none, so it never takes the keys), `late` true once it's said to
    // be still coming up and `told` the words that said it (Openings.toldOf):
    // Joel asked for each, so each opens for him, on the workspace a session
    // goes to and focused (Sessions.goTo), rather than in no window (Joel,
    // 18 November: "start new work does not seem to work from the
    // launcher"). A list, so a second sprout never loses the first.
    property var openings: []
    // A minute before one still coming up is said to be, and a quarter hour,
    // near three times the slowest start seen (five and a half minutes, on
    // a loaded machine), before it's watched no more.
    readonly property var openingPatience: ({ patience: 60000, watch: 15 * 60000 })
    // Each that's up opens and goes, but takes the keys only while Joel
    // still waits on its act in the launcher (Sprouting.waitsOn): once he's
    // at something else, what he types could land in an agent's prompt, so
    // he's told it's up, by its address and its name, as a notice whose Go To
    // opens it (openOne). One not up within the minute is said to be still
    // coming up, and told again as it comes up, however late, or once it's
    // watched no more (Sprouting.settled): Joel's at 14:30 on 25 November came
    // up five and a half minutes after his Return on a loaded machine, and was
    // said unopened at the minute and never again. What a pass says of one
    // still coming up or lost goes to the foot for the starts Joel still waits
    // on, and as a notice for the rest (Openings.toldWhere).
    function openSprouted() {
        const stood = Sprouting.settled(openings, one => sessionOf(one), Date.now(),
            openingPatience);
        if (stood.late.length + stood.up.length + stood.gone.length === 0)
            return;
        const launcher = provider.launcher ?? null;
        const late = stood.late.map(one => ({ one, text: said(one, "unopened") }));
        openings = Openings.toldOf(stood.waiting, stood.late, late.map(each => each.text));
        stood.late.forEach(one => console.info(`launcher: new work held ${heldSaid(one)} on `
            + `${Presented.quoted(String(one.machine))} is still coming up`));
        stood.gone.forEach(one => {
            console.info(`launcher: new work held ${heldSaid(one)} on `
                + `${Presented.quoted(String(one.machine))} wasn't up in time`);
            sproutEnded(one.asked,
                { machine: one.machine, minutes: openingPatience.watch / 60000 });
            // "Lost" answers its "still coming up", as an up word does.
            takeBack(one);
            // Lost, it no longer counts as made, so the same words again start
            // it rather than say it started and Go To opens it.
            sproutsMade = StartSaid.forgot(sproutsMade, one);
        });
        const told = late.concat(stood.gone.map(one => ({ one, text: said(one, "lost") })));
        told.slice(late.length).forEach(lost => {
            sproutStood(lost.one.key, { started: false, why: lost.text, held: lost.one.held });
            startsLeft.answered(lost.one.asked, { lost: true }, lost.text);
        });
        stood.up.forEach(one => openOne(one));
        const where = Openings.toldWhere(told,
            one => Sprouting.waitsOn(launcher, one.key, one.keys, one.letters));
        if (where.foot.length > 0)
            sproutTell(where.foot);
        if (where.notice.length > 0)
            sproutNoticed(where.notice);
    }
    // One listed before it has an address isn't up yet to be said by it or gone to.
    function sessionOf(one) {
        const found = Sprouting.sproutedOf(Sessions.running, one.held, one.machine);
        return found !== null && String(found.address ?? "") !== "" ? found : null;
    }
    // Says `word` of `one` on its act, unless the act was pressed again
    // since (Openings.saysOnAct), and gives the words for the foot or a
    // notice, its session named by its address and what it's for where it's
    // up (footName).
    function said(one, word) {
        const text = Openings.filled(sproutWords(), word, { machine: Openings.machineSaid(one),
            cell: one.session
                ? Openings.cellSaid(one.session.address, footName(one.session)) : "",
            minutes: String(openingPatience.watch / 60000) });
        // Still coming up, or opening, it's still pending; up, it's done;
        // lost, it failed.
        const mark = word === "lost" ? "failed"
            : word === "unopened" || word === "opening" ? "pending" : "done";
        if (Openings.saysOnAct(sproutPressed, one.key, Openings.askedOf(one)))
            sproutSays(one.key, text, mark);
        return text;
    }
    // Opens `one`'s session if Joel still waits on its act. One he has left is
    // told by its address and what it's for, on its act and as a notice whose Go
    // To opens it (upNoticed): one press wherever he is, where the foot's words
    // went at his next key and sent him to find it in Agents. The journal says
    // which of the two ended the start, and how long after his Return.
    function openOne(one) {
        const launcher = provider.launcher ?? null;
        const late = one.late === true ? " late" : "";
        // Its window, or its up word, answers the foot's "still coming up"
        // of it, so neither says it beside them nor notices it at the shut.
        takeBack(one);
        startsLeft.ended(one.asked);
        // Its session's address only with reports on, as main said it.
        Report.say(`new work held ${one.held} is session ${one.session.address}`);
        sproutStood(one.key, { started: true, up: true, address: one.session.address,
            machine: one.machine, held: one.held });
        const waits = Sprouting.waitsOn(launcher, one.key, one.keys, one.letters);
        const ended = how => sproutEnded(one.asked,
            { address: one.session.address, machine: one.machine, how: how });
        if (!Openings.takesKeys(waits, sproutPressed, one)) {
            console.info(`launcher: new work held ${heldSaid(one)} is up${late}; left for Go To`);
            upNoticed(one.session.address, said(one, Openings.upWord(one)));
            startsLeft.left(Openings.calledAs({ address: one.session.address,
                title: footName(one.session), machine: one.machine, at: Date.now(),
                far: one.session.here === false }, one));
            ended(Openings.SAID);
            return;
        }
        said(one, "opening");
        launcher.open = false;
        Sessions.goTo(one.session);
        console.info(`launcher: opening new work held ${heldSaid(one)}${late}`);
        ended(Openings.OPENED);
    }
    // Journals a start's end, Return at `asked`, where `end` is one this shell can count
    // (Openings.endLine): once a start, however it ends.
    function sproutEnded(asked, end) {
        const line = Openings.endLine(asked, Date.now(), end);
        if (line !== null)
            console.info(`launcher: ${line}`);
    }
    // Tells Joel a start is up as a notice that Go To is what opening does: a click
    // on its card, or Return on it among the notices, goes to its cell. `body` says
    // its address and what it's for. notify-send prints the act he takes, and waits
    // until the notice goes, so each has a process of its own.
    function upNoticed(address, body) {
        upNotice.createObject(provider, { address: address, body: body });
    }
    // Goes to the session at `address` as the launcher goes to any cell asked from
    // outside (Launcher.qml's goToCell): the notice may be taken long after it was
    // told, so one parked since is woken, and one ended opens Agents saying so.
    function goToStarted(address) {
        const went = provider.launcher?.goToCell(address) ?? { done: false, said: "no launcher" };
        if (!went.done)
            console.info(`launcher: new work ${address} wasn't gone to: `
                + Presented.quoted(String(went.said)));
    }
    // The starts he gave, each kept until it's seen through, and the rows For You
    // holds of them: a cell he left before it stood (openOne) and a start that
    // failed (StartsLeft.qml). One still coming up as the shell before this one
    // stopped is watched on, so it's told as it stands or is lost.
    StartsLeft {
        id: startsLeft

        agents: provider
    }
    Component {
        id: upNotice

        Process {
            id: upTelling

            property string address: ""
            property string body: ""

            running: address !== ""
            command: address === "" ? [] : ["notify-send", "--app-name=Agents",
                `--action=default=${Words.name("verb:agent:switch")}`, "--",
                Words.name("agents:start-new-work"), Sprouting.noticeBody([body])]
            stdout: SplitParser {
                onRead: line => {
                    if (Openings.noticeTaken(line))
                        provider.goToStarted(upTelling.address);
                }
            }
            onExited: upTelling.destroy()
        }
    }
    // Takes back what the foot said of `one` late (Openings.takenBack),
    // clearing the foot where nothing is left of it.
    function takeBack(one) {
        const launcher = provider.launcher ?? null;
        const taken = Openings.takenBack(sproutFooted, one);
        sproutFooted = taken.footed;
        if (launcher !== null && taken.cleared !== null)
            footCleared(launcher, taken.cleared);
    }
    // The launcher forgets the foot `shown` (sproutTell's), where it still
    // holds it to say, beside words of others' waiting with it.
    function footCleared(launcher, shown) {
        launcher.untell(shown);
    }
    // A start's hold as the journal says what becomes of it, on any machine,
    // so a slow or lost one can be matched to the node's record by it: quoted
    // whole, as its machine and the node's why are (Sprouting.js's journalled,
    // Openings.js's endLine), each the node's own text, so none can break its
    // line, forge another or read as the launcher's words.
    function heldSaid(one) {
        return Presented.quoted(String(one.held));
    }
    Timer {
        interval: 5000
        repeat: true
        running: provider.openings.length > 0
        onTriggered: provider.openSprouted()
    }

    // The sessions there are to reopen (Sessions.qml's toReopen): those the
    // last boot's end took away, gone on the boot they ran in or once put
    // off, and those other machines carried here or pi's host gave back,
    // offered whatever the boot until each runs here (VKCF3Z's design,
    // [fce929da], [17db838c]; 2QZBX9, [44e65ce0]).
    // One row after the sessions running while any are left, which For You
    // lists as a thing to do (Now.qml's waitingRows). Return steps in with
    // Reopen Them All first, so Return twice brings every one back, each in
    // its own window and folder; then each one, as a closed session,
    // reopening just it, the last boot's and then those apart, newest
    // first; then Not Now, which puts off only the last boot's, so it's
    // there only while any are. Its count is at its side, never in its
    // name, which would change as he reopens them, and its note says where
    // they came from.
    // Made of what Sessions offers and how it words each, Not Now's last
    // boot read as it's stepped into.
    readonly property var toReopen: reopenRead ? ownKept("toReopen", [Words.all, provider.weight,
        Sessions.toReopen, Sessions.reopenRows, Sessions.reopenPlace, reopenMinute], toReopenMade)
        : madeBefore("toReopen")
    // The minute the launcher last opened in while a row says when its window was lost, so
    // its "12 min ago" is said anew at each opening and no clock runs for it while shut; 0
    // while none says so, when nothing is made again for the time.
    property int reopenMinute: 0
    function reopenTimed() {
        const timed = Object.values(Sessions.reopenRows)
            .some(row => ReopenTally.lostAt(row) !== null);
        reopenMinute = timed ? Math.floor(Date.now() / 60000) : 0;
    }
    function toReopenMade() {
        const lost = Sessions.toReopen;
        if (lost.length === 0)
            return null;
        const said = Words.of("agents:to-reopen").said ?? {};
        const act = (id, fields) => thing(Object.assign({
            key: `verb:agents:to-reopen:${id}`,
            verb: Words.verb(`verb:agents:to-reopen:${id}`),
            name: Words.name(`verb:agents:to-reopen:${id}`),
            glyph: Words.glyph(`verb:agents:to-reopen:${id}`),
            hue: "action"
        }, fields));
        // Each row and the place come worded by the agents daemon
        // (modules/agents's reopen.rs): its name, the folder it reopens
        // in from home, or its machine, and the way it came, the last
        // boot, the machine that carried it or pi's host that gave it
        // back. Only the acts are the shell's.
        const rowOf = one => Sessions.reopenRows[one.id] ?? {};
        const place = Sessions.reopenPlace;
        // One given back names its host in its drawer alone, last, as an
        // identifier, since the host's name is no place Joel chose
        // (VKCF3Z, [92a1d30c]).
        const hostOf = one => !rowOf(one).host ? {} : {
            drawer: () => ({
                eyebrow: String(rowOf(one).note ?? ""),
                title: String(rowOf(one).name ?? ""),
                facts: [{ label: Words.name("agents:host"), value: String(rowOf(one).host),
                    identifies: true }]
            })
        };
        // In its own folder only, never the home folder instead. One whose
        // folder is gone says so on its row, looked for as the daemon makes
        // the list, and holds no Reopen (VKCF3Z, 2026-11-07 [4a00987e]);
        // one whose folder went since it was listed is said once the
        // launcher opens next, with how the rest went, never as a notice.
        const oneSaid = Words.of("verb:agents:to-reopen:one").said ?? {};
        const goneHere = one => rowOf(one).gone === true;
        const home = Sessions.home;
        const homely = folder => folder === home || folder.startsWith(`${home}/`)
            ? `~${folder.slice(home.length)}` : folder;
        const reopen = one => Sessions.reopen(one, cwd => provider.launcher?.tellOnOpen([
            [homely(cwd), String(oneSaid.isGone ?? ""), Theme.alert]]));
        // Forgetting one whose folder has gone costs nothing, since it can't
        // be reopened anyway, so d does it at once, though :forget is costly.
        const forget = one => act("forget", { run: () => Sessions.forgetReopen(one),
            costly: false });
        // One whose window shut says what it worked on and when it was lost before its
        // machine, the part kept least as the row narrows: its name and a room's whole name
        // alone didn't tell him which it was (Joel, 2026-12-09: "i don't remember what they
        // were"). When is worded here, against this clock, as mail says when it came.
        const times = Object.assign({ date: (date, format) => Qt.formatDate(date, format) },
            Words.field.times ?? {});
        const lostSaid = one => {
            const at = ReopenTally.lostAt(rowOf(one));
            return at === null ? "" : String(When.came(at, Date.now(), times) ?? "");
        };
        const worded = (one, fields) => {
            const items = ReopenTally.sided(rowOf(one), lostSaid(one));
            return Object.assign({
                key: `agents:to-reopen:${one.id}`,
                name: String(rowOf(one).name ?? one.id),
                side: ReopenTally.sideSaid(items),
                note: String(rowOf(one).note ?? ""),
                glyph: Theme.glyph.agent
            }, items.length > 1 ? { sideItems: items } : {}, fields, hostOf(one));
        };
        const unreopened = one => thingRow(worded(one, { alerts: true, hue: "alert" }),
            () => [forget(one)]);
        const closed = one => goneHere(one) ? unreopened(one) : thing(worded(one, {
            thing: true,
            verb: Words.verb("verb:agents:to-reopen:one"),
            hue: "program",
            later: true,
            run: () => reopen(one)
        }));
        const reopenable = lost.filter(one => !goneHere(one));
        // Reopen Them All reopens those that can be, its side counting them
        // when any can't: "58 of 60 \u00b7 2 folders gone". Each found gone
        // after is counted with how many reopened, by the walk Sessions
        // joins the press to (Reopening.js's tallyOf), and said once the
        // launcher opens next (ReopenTally.js).
        const tellAll = now => {
            const [gone, reopened] = ReopenTally.told(now, said);
            // Each reading is the walk's running tally, so it's about the
            // walk alone, and a newer one takes the older's place.
            provider.launcher?.tellOnOpen([[...gone, Theme.alert], reopened], false,
                "reopen them all");
        };
        // Its count of what failed is drawn in the alert's colour, as the
        // row that failed is, the rest as a side reads (VKCF3Z, 2026-11-07).
        const themAll = () => act("all", {
            later: true,
            side: String(place.allSide ?? ""),
            sideItems: place.allItems ?? [],
            // Each back where it sat (Sessions.qml's reopenThemAll), a
            // carried one beside where Joel is, since it never sat here,
            // and then the windows that reopen themselves. Each is told to
            // carry on as it opens, so none waits to be poked; one reopened
            // alone from its own row isn't, since Joel is there. Each walk
            // counts on its own, though the row is kept, and a press
            // mid-walk joins its count.
            run: () => Sessions.reopenThemAll(reopenable, tellAll)
        });
        return thingRow({
            key: "agents:to-reopen",
            name: Words.name("agents:to-reopen"),
            side: String(place.side ?? ""),
            note: String(place.note ?? ""),
            glyph: Words.glyph("agents:to-reopen"),
            hue: "action",
            // For You's filter knows it as a session's, to be done.
            forYou: { kind: "do", source: "sessions" }
        }, () => (reopenable.length === 0 ? [] : [themAll()]).concat(lost.map(closed),
            // Its ending, so d on the row in For You takes it out of what
            // needs Joel as Not Now does (Operators.js's endingOf).
            Sessions.lastBoot.length === 0 ? [] : [act("notNow", Object.assign({
            run: () => Sessions.putOffLastBoot()
        }, Words.ending("verb:agents:to-reopen:notNow")))]));
    }

    Connections {
        target: provider.launcher

        function onOpenChanged() {
            // Offers are a provider or two, asked at most every ten minutes
            // (Cloud.stale), so unlike the places they're asked at an opening:
            // In the Cloud is then listed the first time Start New Work opens.
            if (provider.launcher.open) {
                provider.startPlacesAsked = false;
                provider.askOffers();
                provider.reopenTimed();
                // A cell he left that has ended since is For You's no more, and one
                // out of reach says so (StartsLeft.qml's judged).
                startsLeft.judged();
            }
            // Shut, no drawer shows, so none is watched.
            if (!provider.launcher.open) {
                provider.drawerWanted = "";
                provider.watchDrawers();
                provider.sproutShut();
            }
        }
        // The rows beside the one drawn move with the list, as a session
        // turns or another place is shown, which watches none beside it.
        function onMatchesChanged() {
            if (provider.drawerWanted !== "")
                provider.watchDrawers();
        }
        // An opening let go before it showed shuts as well: a tell told it
        // waits for an opening that may be hours off.
        function onOpeningChanged() {
            if (!provider.launcher.opening && !provider.launcher.open)
                provider.sproutShut();
        }
    }

    // What sessions landed, as the agents daemon serves them ready
    // (modules/agents/src/landed.rs): Landed, one row always, after
    // the sessions, the landings' own place, as a to-do lives in its app
    // (VKCF3Z, 2026-11-10). A step in, each landing of the past 30 days,
    // newest first: what it is as its name and its ref at the right in the
    // mono; its drawer says who landed it and when, and what to try, a
    // sentence the row has no room for beside its ref. Return goes to the
    // change, or to its session where no link to the change is known, and
    // marks it read, as opening a notice or a mail does: a mark, never an
    // ending, since no Return ends or takes away; its drawer shown reads
    // nothing, since it follows the selection unasked (Joel, 2026-12-18:
    // "some just hovering over them marks them as read"). Its own step in
    // holds Open the Change, Go To the
    // Session and Copy What to Try. Read, it stays, in Landed and in For
    // You's History, so nothing read is lost, and the daemon keeps what he
    // read. What landed is kept 30 days past its session's end, so a
    // session closed leaves what it landed in Landed. Its row says at its
    // right how many landed today, never how many are to read, which For
    // You alone counts (`forYou`), and its drawer, as a place's, what it
    // holds (VKCF3Z, adba1297).
    // Each landing is { key, at, ref, what, person, url, quest, repo,
    // machine, session: { address, title, id }, read }, `read` when Joel
    // read it, `true` before when was kept, or null; held as the daemon
    // tells each move (landedMoves), newest first by its own time, so the
    // shell works none of it out. It had worked out which of the realm's
    // two thousand were worth reading, and whose, at every session's
    // change (PT5P13, 2026-11-10).
    property int landedMoves: 0
    readonly property var landings: {
        void landedMoves;
        const held = Object.values(rowsKind?.held ?? {})
            .filter(one => one?.kind === "landed" && one.landed);
        return Order.sorted(held, Order.smaller(one => one.order)).map(one => one.landed);
    }
    // The landings of a day before the last one, as the day's own watch
    // tells them, newest first. The daemon tells a landing over a day old
    // only to a watch naming its date (landed.rs's landing_place), and the
    // shell watches only the day Joel is in (landedDayIn), so it makes no
    // row of a day he isn't in: all 4,270 of the past 30 days' landings
    // were held and made rows, most of what the shell weighed (WCJQSG,
    // bea3796d; 19 November). Those of the last day are Landed's own,
    // whatever their date, so each landing is listed in one place, the
    // one the daemon keeps it in, and none goes missing as midnight
    // passes before the daemon moves it.
    property int landedDayMoves: 0
    readonly property string landedDayIn: {
        const step = heldKeysHere().find(key => key.startsWith("agents:landed-day:")) ?? "";
        return step.slice("agents:landed-day:".length);
    }
    // A day's rows are let go once Joel leaves it, as its watch is.
    onLandedDayInChanged: {
        if (landedDayIn === "")
            landedDayKeeping.rows = {};
    }
    function landingsOn(day) {
        void landedDayMoves;
        const told = Object.values(landedDayKind?.held ?? {})
            .filter(one => one?.kind === "landed" && one.key.startsWith(`landed:${day}:`));
        return Order.sorted(told, Order.smaller(one => one.order)).map(one => one.landed);
    }
    // A landing's record by its own key, in Agents' place or the day's.
    function landingRecord(key) {
        void landedMoves;
        void landedDayMoves;
        return Landed.recordOf(key, rowsKind?.held ?? {}, landedDayKind?.held ?? {});
    }
    // A landing's own row by its key, as Landed or its day lists it and kept
    // as that list keeps it, so a page's row of it holds the very acts; null
    // for one the shell holds no record of.
    function landingRow(key) {
        const record = landingRecord(key);
        if (!record?.landed)
            return null;
        return landedKept(String(Calendars.today ?? ""),
            Landed.ofOwnPlace(record) ? landedKeeping : landedDayKeeping)(record.landed);
    }
    // The landings listed where Joel is: the day he's in, else the newest.
    readonly property var landingsNear: landedDayIn === "" ? landings : landingsOn(landedDayIn)
    // Where each landing stands among them, by its key, so its drawer drawn
    // finds those beside it.
    readonly property var landingAt: {
        const at = new Map();
        landingsNear.forEach((one, index) => at.set(one.key, index));
        return at;
    }
    // What For You holds of them, as the daemon serves it (landed.rs's
    // `try`): each waiting in To Try, `read` null, and each read since,
    // for its History, with when, its landing beside it (Landed.tries, held
    // by tests/landed.qml). For You had sifted all two thousand for the few
    // at each change.
    property int triesMoves: 0
    readonly property var tries: {
        void triesMoves;
        void landedMoves;
        return Landed.tries(rowsKind?.held ?? {},
            served => Order.sorted(served, Order.smaller(one => one.order)));
    }
    // The keys of the drawers watched ahead, each landing's served apart
    // and told only to a watch naming it (landed.rs): the one drawn and
    // those beside it, so an arrow to the next finds its drawer held.
    property var landingDrawersAhead: []
    function landingDrawerOf(one) {
        const at = landingAt.get(one.key) ?? -1;
        const near = [landingsNear[at - 1], one, landingsNear[at + 1]]
            .filter(beside => typeof beside?.drawer === "string")
            .map(beside => beside.drawer);
        if (near.join("\n") !== landingDrawersAhead.join("\n"))
            Qt.callLater(() => {
                provider.landingDrawersAhead = near;
            });
        // Read by what draws it, so it's drawn again as the daemon tells it.
        void rowsKind?.revision;
        return rowsKind?.held?.[one.drawer]?.drawer ?? null;
    }
    // How many landed each day, by date, as the daemon counts them by
    // Joel's clock, which Landed's row says of today.
    readonly property var landedDays: {
        void landedMoves;
        return (rowsKind?.held ?? {})["landed-days:agents"]?.days ?? {};
    }
    // The session here that landed `one`, by its id, or by its address only
    // for a landing that names no id, or null once it has ended. A landing
    // naming an id no session holds now has no lander: another session at
    // its address never saw it, and Talk would send Joel's words there.
    function landerOf(one) {
        const here = Sessions.running.concat(Sessions.parked);
        provider.tally.sought += here.length;
        if (one.session.id !== "")
            return here.find(session => session.presence?.session === one.session.id) ?? null;
        return here.find(session => session.address === one.session.address) ?? null;
    }
    // What a landing's row in For You offers of the session that landed it,
    // Talk and Go To as its own row does (SessionRow.js's behindActs), so
    // what the mesh said reaches whoever said it; none once it has ended,
    // and no Talk while it asks a question or a yes.
    function landerActs(one) {
        const session = provider.landerOf(one);
        if (session === null)
            return [];
        // One this machine only hears of gives Go To alone: it has no Talk (sessionAct).
        const on = HeardOf.livesOn(session.presence);
        return SessionRow.behindActs(stateOf(session), windowedOf(session),
            SessionRow.asks(session.presence)).filter(id => HeardOf.offers(on, id))
            .map(id => sessionAct(session, id));
    }
    // Joel reads a landing, which the daemon keeps, and tells as its record
    // moves; one read already is asked nothing.
    function readLanding(key) {
        const one = landingRecord(key)?.landed;
        if (!one || one.read !== null)
            return;
        rowsKind.ask({ ask: "read", keys: [key] });
    }
    // His Withdraw on a review a session approved for him: the ask its
    // landing's record carries goes to the daemon whole, which steers the
    // session that approved (modules/agents/src/approval.rs). Only his own
    // Return sends it (Sprouting.fromJoel), since it speaks to the change's
    // host in his name: asked from outside it is refused to the walk and
    // said in the journal alone. Sent, the row says how it went once its
    // session answers; refused, he is told why on the foot. Where no
    // daemon is connected nothing is written, and the foot and the
    // journal say it wasn't sent; where one was and it went before
    // answering, or answered neither that it was sent nor why not, the
    // foot says no answer came and the journal that it isn't known; where
    // the daemon sent it and its node gave no answer, the foot says the
    // same and the journal the daemon's words and the way on. Which line
    // the journal gets, and the name both say the landing by, are
    // Landed.js's (journalled, named).
    function withdrawReview(one) {
        const launcher = provider.launcher ?? null;
        const his = Pressed.his(launcher);
        const doing = Landed.withdrawal(one, his,
            Words.of("verb:agents:landed:withdraw").said?.outside);
        if (doing === null)
            return;
        if (doing.ask === undefined) {
            launcher?.walkRefused(doing.refused);
            console.info(`launcher: a review wasn't taken back: ${doing.refused}`);
            return;
        }
        const said = Words.of("agents:landed").said ?? {};
        const name = Landed.named(one, Words.name("verb:agents:landed:withdraw"));
        const told = (wrote, answer) => {
            const line = Landed.journalled(name, wrote, answer, said);
            if (line !== "")
                console.info(line);
            const foot = Landed.footOf(wrote, answer, said);
            if (foot !== "")
                launcher?.tellOnOpen([[name, foot, Theme.alert]]);
        };
        if (!Landed.written(rowsKind)) {
            told(false, null);
            return;
        }
        // Sent, it is his own Return's (Landed.withdrawal), and says so.
        const ask = Pressed.sent(doing.ask, his);
        provider.pressSaid(ask);
        rowsKind.ask(ask, answer => told(true, answer));
    }
    // Joel's words on a landing go to the quest that landed it, or its
    // session, as a finding the agents daemon sends and keeps
    // (modules/agents/src/feedback.rs), so what he makes of it reaches
    // whoever can act on it (WCJQSG, 2026-11-11). The foot says where they
    // went, by the quest's title or the session's name, never an address,
    // or why they didn't, in words for Joel rather than the plumbing's
    // (VKCF3Z, 2026-11-12).
    // What a session asks Joel, as the agents daemon serves it (wants.rs):
    // what it asked, since when, and the answers it offers, or null.
    function wantOf(address) {
        return (rowsKind?.held ?? {})[`want:agents:${String(address).toUpperCase()}`] ?? null;
    }
    // What a session asks Joel as the daemon's row for it serves it (served.rs's `asked`,
    // among what the row holds): its line on one line, its whole ask cut as a line is
    // where only the line is held back (row.rs's asked_and_noted), and "" where the
    // daemon serves nothing of the ask, serves no row of it or says it asks nothing.
    // What For You's row of the ask types and says of it is this, so the shell draws no
    // line of a presence unweighed.
    function askedOf(address) {
        const served = (rowsKind?.held ?? {})[`row:agents:${String(address)}`]?.row;
        return String(served?.held?.asked ?? "");
    }
    // What the daemon serves of a session's ask, its row and its want, as words, bound to
    // each change the daemon tells: Now hears them with what For You lists from (its
    // wantsServed), since the row it makes of an ask is made of these, and they reach the
    // shell apart from the session's own presence. Words, so it moves only as a record
    // would read otherwise: the row as its wrap is kept by (wrapSign), all but its order,
    // which every session turning before it moves and no row of For You reads.
    function servedSaid(address) {
        void rowsKind?.revision;
        const held = rowsKind?.held ?? {};
        const at = String(address);
        return JSON.stringify([wrapSign(held[`row:agents:${at}`]?.row),
            held[`want:agents:${at.toUpperCase()}`] ?? null]);
    }
    // Answers what a session asks, `fields` its `value` or Joel's own words
    // as `other`: the daemon finds the want by the session's address and
    // steers it there, and `then` hears what its reply made of it, each word by
    // its name (TalkReceipts.js's repliedAs): whether the node put it in
    // the session's inbox, which Sessions says as it does any act's. Not
    // `answer`, which the launcher asks of every source for what's typed.
    // Only answerKept sends one, having refused a walk or a second answer first, and
    // says as `his` whether a key of his made it (Pressed.his).
    function answerWant(address, fields, his, then) {
        const said = Pressed.sent(
            Object.assign({ ask: "answer", address: String(address) }, fields), his);
        Sessions.visit(address);
        const steered = answer => Sessions.steered(address, answer);
        if (!rowsKind) {
            then(TalkReceipts.repliedAs(false, null, steered));
            return;
        }
        // No reply where it was sent is the daemon gone while asked (Daemon.qml's gone), the
        // answer put or not, so it's said unheard rather than not delivered; none where the
        // daemon wasn't there to send to is not delivered. An unheard one isn't Sessions'
        // steered, whose refusal would put "not told" on the foot beside "may not have it".
        const sent = rowsKind.wire !== null;
        provider.pressSaid(said);
        rowsKind.ask(said, reply => {
            // One the daemon kept, the node refusing to hand it its session just then, is
            // neither put nor refused: Sessions says nothing of it as a steer's, and its
            // giver hears it held. Which a reply is, and whether Sessions reads it, are
            // TalkReceipts.js's (repliedAs).
            const heard = TalkReceipts.repliedAs(sent, reply, steered);
            if (heard.held)
                Report.say(`kept answer to ${String(address).toUpperCase()}`);
            else if (heard.unheard)
                Report.say(`unheard answer to ${String(address).toUpperCase()}: ${heard.why}`);
            then(heard);
        });
    }

    // Joel's answer to what the session at `address` asks (`chose.answers`, asked's), shown as
    // `chose.label` and typed as `chose.typed`, sent with `fields` (answerWant's) and kept
    // among its answers (answeredTo) until the node says of it, whichever row gave it, For
    // You's choices too, so its Talk shows it and a second Return there knows it went.
    // `then(put, why, unheard, refused)` hears the node, after it's kept, or `refused` true
    // where it never went, or where its session said, before the node did, that it took
    // nothing of it, with why: a sentence for the foot, naming the session, since the
    // Talk's short why said there alone names nobody. Refused, `put` is true only of one
    // the node put and its session then refused, so its giver knows it went.
    // `his` says whether a key of his made it, read by its giver as its act
    // starts (Pressed.his) and true for nothing else: one sent in a later
    // turn, as Now sends a look's kept answer once its machine is back,
    // goes as his answer still and says no key made it.
    function answerKept(address, fields, chose, then, his) {
        const to = String(address).toUpperCase();
        // An answer goes as Joel's, so it goes only from his own Return, whichever row gives it
        // (Sprouting.fromJoel), and only his first to an ask, For You's choices too. Refused,
        // nothing is kept, so its Talk shows no words he didn't send; a walk is told why
        // (Launcher.qml's walkedRun), and `then` hears it refused, its row saying why. His
        // first to an ask, not to its id: a session's next ask of a kind is said under the
        // id of the last while that one stands, so what it asks is kept beside the id. And
        // to the ask he was shown: what the Talk or row drew (`chose.answers.says`) is what
        // the answer is kept as answering, and where the want held now says otherwise it's
        // refused, as the daemon, reading the id alone, would hand it to an ask he never saw
        // (#9138's round). A row that says nothing of what it drew is held to the want now.
        // The want is the one his answer names: the session's first, or a thing it asks
        // beside it (ForYouAsks.js's answersTo), whose row in For You answers that thing.
        // One refused so is the exception to nothing being kept: they're his words, pressed
        // for an ask that went as he pressed, so its Talk shows them not delivered
        // (TalkAnswers.refusedKept), and the journal says it happened, never what he said.
        // Its line there says why in words of its own, short and true whatever the session
        // asks later, where the foot's whole sentence said twice that it wasn't sent.
        const held = ForYouAsks.heldTo(wantOf(to), chose.answers, TalkAnswers.asksOf);
        const asked = Object.assign({ list: answeredTo[to], nowMs: Date.now() }, held);
        const fromJoel = Sprouting.fromJoel(launcher);
        const refusals = Words.of("verb:agent:talk").said ?? {};
        const refused = TalkAnswers.answerRefused(fromJoel, asked, refusals,
            sessionAt(address)?.title ?? to);
        // His own words are kept as they went, so a Return can send them on as a line
        // where they were refused for naming a want replaced (TalkSentOn.js): by the
        // daemon, which says so in its answer (TalkReceipts.js's toldOf), or here, the
        // one refusal that keeps an answer being that its ask was replaced.
        const one = TalkSentOn.saidAs(TalkAnswers.saidTo(chose, held, Date.now()), fields);
        if (refused !== null) {
            const unsent = TalkSentOn.offeredHere(TalkAnswers.refusedKept(one, fromJoel, asked,
                refusals.answerMovedWhy ?? refused));
            if (unsent !== null) {
                answeredTo = Object.assign({}, answeredTo, { [to]: unsent });
                console.info(`launcher: an answer to ${to} wasn't sent, as it asks something`
                    + " else than he was shown");
            }
            launcher?.walkRefused?.(refused);
            then(false, refused, false, true);
            return;
        }
        const keep = changed => {
            answeredTo = Object.assign({}, answeredTo,
                { [to]: TalkAnswers.kept(answeredTo[to], changed) });
        };
        // It names a talk of its own, which its session says how it went on (receiptsHeard).
        answersNamed += 1;
        const sent = Object.assign({}, one,
            { talk: AnswerIds.minted(Date.now(), answersNamed) });
        keep(sent);
        const named = Object.assign({}, fields, { talk: sent.talk });
        answerWant(address, named, fromJoel && his === true, node => {
            // One the daemon kept for a session the node couldn't tell stands as sent, the
            // node having said nothing of putting it, and `then` hears it held as its
            // fifth word: kept, and owed its session. Any other's session may have said of
            // it before the node did: what it said stands, the node's word laid in its
            // place or not, and where it said it took it, `then` hears it answered, and
            // refused where it said it took nothing of it (TalkAnswers.js's laid). Which,
            // and what is kept, are TalkReceipts.js's toldOf, read by name from what
            // answerWant heard (`node`). A refusal of the node's is said on the foot by
            // Sessions.steered before this all the same.
            const nodes = TalkReceipts.toldOf(answeredTo[to], sent, node,
                untakenSaid(to, (answeredTo[to] ?? []).find(one => one.talk === sent.talk)));
            if (nodes.kept !== answeredTo[to])
                answeredTo = Object.assign({}, answeredTo, { [to]: nodes.kept });
            const told = nodes.told;
            then(told.put, told.why, told.unheard, told.refused === true, told.held === true);
        });
    }

    // The foot's sentence of an answer the session at `to` took nothing of (`one`, as
    // TalkReceipts.js's receipted keeps it, or its turnedBack tells it): naming the session,
    // with the why it gave, whole, where it gave one.
    function untakenSaid(to, one) {
        const said = Words.of("verb:agent:talk").said ?? {};
        const name = sessionAt(to)?.title ?? to;
        const gave = String(one?.gave ?? "");
        return gave === "" ? TalkAnswers.filled(said.answerUntaken ?? "", { name: name })
            : TalkAnswers.filled(said.answerUntakenBecause ?? "", { name: name, why: gave });
    }

    // How many answers have named a talk, each one's own count, so two of one moment name two.
    property int answersNamed: 0
    // An answer of his to the want `want` of the session at `address`, which the node had
    // said it put, was turned back by its session since: what held it as taken lets it go
    // (Now.qml's lookTurnedBack).
    signal answerTurnedBack(string address, string want)
    // How many of his answers a session has turned back since the shell began, and how many
    // of those the foot said at once, the launcher being open: the journal's count of
    // them (VV0WMB, 2026-12-17).
    property var turnedBack: ({ all: 0, shown: 0 })
    // What the session at `address` said came of his answers, as the agents daemon serves it
    // beside its talks (modules/agents/src/receipts.rs): the node says an answer is put as
    // its steer is written, before its session reads it, and a session takes nothing of one
    // to an ask it has raised again or lowered since. Until this nothing came back, and its
    // Talk went on saying answered (#9167's round). One it took nothing of reads not
    // delivered, with why in words of the launcher's own, and one it took reads answered
    // whatever the node said of putting it. The journal says each once, by the talk the
    // answer named, so the line is matched to that talk's file, with what the node had said
    // by then; the session's own why is evidence there alone, cut short, since it's a
    // session's words and the Talk shows none of them. And the words of one the node
    // said it hadn't put, given back to his field then, go from it once its session says
    // it took them (TalkReceipts.js's turned).
    //
    // One it took nothing of is said where he pressed whenever its receipt comes (VV0WMB's
    // ruling of 2026-12-17): heard before the node's word, whoever gave it is told as the
    // node speaks (answerKept); heard after, which is most of them, nobody was, so the foot
    // says it from here, in the alert colour and with the session's why whole, now where
    // the launcher is open and at its next opening where it's shut, and what held the
    // answer as taken is told to let it go (answerTurnedBack).
    function receiptsHeard(address) {
        const to = String(address).toUpperCase();
        const receipts = (rowsKind?.held ?? {})[`talks:agents:${to}`]?.receipts ?? [];
        const why = (Words.of("verb:agent:talk").said ?? {}).answerUntakenWhy ?? "";
        const before = answeredTo[to];
        const now = TalkReceipts.receipted(before, receipts, why);
        if (now === before)
            return;
        answeredTo = Object.assign({}, answeredTo, { [to]: now });
        for (const back of TalkReceipts.turnedBack(before, now)) {
            const open = launcher?.open === true;
            turnedBack = { all: turnedBack.all + 1, shown: turnedBack.shown + (open ? 1 : 0) };
            console.info(`launcher: answers of his a session turned back: ${turnedBack.all};`
                + ` shown at the foot: ${turnedBack.shown}`);
            // The want bell hears of each, late or not: where its ask stands again and
            // nothing here showed it him, it rings once for that answer, told from an
            // older one by when he gave it (Sessions.qml's answerTurned).
            Sessions.answerTurned(String(sessionAt(to)?.address ?? to), back.want,
                { why: back.gave, open: open, at: back.at });
            if (!back.late)
                continue;
            launcher?.tellOnOpen([[untakenSaid(to, back), ""]], true, to);
            answerTurnedBack(String(sessionAt(to)?.address ?? to), back.want);
        }
        for (const one of TalkReceipts.turned(before, now, receipts, to)) {
            console.info(one.line);
            if (one.back !== "")
                launcher?.drafts?.settle({ [to]: [{ words: one.back, stage: "answered" }] });
        }
    }

    property string fedBack: ""
    // What Joel said of each landing here, by its key, newest first, each a talk as
    // SessionTalks.js's toSession makes one with where it went as `stands`: shown until the
    // daemon serves it on the landing, and alone when it went as a finding, which no talk
    // follows.
    property var fedBackOn: ({})
    // What Joel said of the landing at `key` as the launcher shows a talk: the landing's talks
    // as the daemon serves them (modules/agents/src/feedback.rs's told), each said as a
    // session's talk is, after those said here it hasn't served yet.
    function feedbackTalks(key) {
        void landedMoves;
        const served = landingRecord(key)?.landed?.said ?? [];
        const said = Words.of("agents:landed").said ?? {};
        const stages = Words.of("orchestrators:talk").said ?? {};
        const words = Object.assign({}, Words.of("agents:line").said ?? {}, {
            unsent: stages.failed ?? "",
            stages
        });
        const days = { yesterday: String(said.yesterday ?? ""),
            date: (date, format) => Qt.formatDate(date, format) };
        const dayOf = since => When.day(since, Date.now(), days);
        const sentTo = to => to === "" ? String(said.sentAway ?? "")
            : String(said.sent ?? "").replace("{to}", to);
        const here = (fedBackOn[key] ?? []).filter(one => !served.some(kept =>
            Said.delivers(kept, one))).map(one => Object.assign(Said.spoken(one, "", words,
            dayOf), { stands: one.stands }));
        return here.concat(served.map(one => {
            const to = String(one.to ?? "");
            return Said.spoken(one, to, Object.assign({}, words, { sent: sentTo(to) }), dayOf);
        }));
    }
    function feedback(key, words) {
        const text = words.trim();
        if (text === "")
            return;
        const said = Words.of("agents:landed").said ?? {};
        const at = Date.now();
        const since = new Date(at).toISOString();
        const told = stands => {
            const talk = Object.assign(Said.toSession(text, at), { stands });
            fedBackOn = Object.assign({}, fedBackOn, { [key]: [talk].concat(
                (fedBackOn[key] ?? []).filter(one => one.at !== since)).slice(0, 3) });
        };
        fedBack = String(said.sending ?? "");
        told(fedBack);
        const landing = landingRecord(key)?.key ?? `landed:agents:${key}`;
        rowsKind?.ask({ ask: "feedback", landing, words: text },
            answer => {
                const to = String(answer?.to ?? "");
                const why = { "no-one": said.toNoOne, "no-mesh": said.noMesh }[
                    String(answer?.error?.code ?? "")];
                fedBack = answer?.sent
                    ? to === "" ? String(said.sentAway ?? "")
                        : String(said.sent ?? "").replace("{to}", to)
                    : why !== undefined ? String(why)
                    : String(said.unsent ?? "")
                        .replace("{why}", String(answer?.error?.message ?? ""));
                told(fedBack);
            });
    }
    // Where a landing lives, Agents \u203a Landed \u203a it, or through its day
    // where the daemon keeps it in its date's place, which For You's rows
    // step into rather than show a copy of (VKCF3Z, 2026-11-10). What
    // waits in To Try is of the last day, Landed's own.
    function landingTrail(one) {
        const record = String(landingRecord(one.key)?.key ?? "");
        const place = record.split(":")[1] ?? "agents";
        return ["collection:agents", "agents:landed"].concat(
            place === "agents" || place === "" ? [] : [`agents:landed-day:${place}`],
            [`agents:landed:${one.key}`]);
    }
    // A landing as both its rows show it, in Landed and in For You, one
    // component the same in both: when it landed at its side (Landed.js's
    // landedSide), and its drawer, which the daemon serves with all but
    // its time said (modules/agents/src/landed.rs). Its side is kept
    // by its moment for the day Calendars' hourly clock names
    // (landedSides), and the whole moment said only as its drawer is
    // drawn, since saying both for over a thousand landings at every
    // opening was most of the date work pegging the shell after one
    // (H6EDLC's profile, 2026-11-10). Said here, since a time is the
    // shell's to word as the day turns (modules/agents/src/clock.rs).
    readonly property var landedSides: ({ day: "", sides: new Map() })
    function landingShows(one) {
        const said = Words.of("agents:landed").said ?? {};
        const clock = at => Moment.clock(new Date(at));
        const when = {
            approval: said,
            clock: clock,
            day: at => When.day(at, Date.now(), {
                yesterday: String(said.yesterday ?? ""),
                date: (date, format) => Qt.formatDate(date, format)
            })
        };
        return {
            side: Landed.sideOf(one, landedSides, String(Calendars.today ?? ""), when),
            // None until the daemon tells it, a moment after it's first
            // drawn, as a session's drawer comes.
            drawer: () => {
                const made = provider.landingDrawerOf(one);
                return made === null ? null : SessionDrawer.shown(made, {
                    clock: clock,
                    since: word("since"),
                    dated: at => `${Moment.day(new Date(at), Date.now())}, ${clock(at)}`
                });
            }
        };
    }
    // Each landing's row kept while the landing, where its Return goes and
    // the day read the same, so Landed's rows read again make none anew:
    // while Joel is in Landed, every change to Agents reads them twice, to
    // see what it shows and to remake the step (Provider.qml's says and
    // Launcher.qml's relive), which made his 1,683 landings anew each time
    // (LR3WMN, 2026-11-12). Kept by identity, since the daemon's record of
    // an unchanged landing stays the same object.
    readonly property var landedKeeping: keeper()
    // Landed's rows kept whole while what they're made from are the same
    // objects: the landings, the day, and the sessions running and parked,
    // which Sessions makes anew, each session with them, at any change.
    // Landed's rows are read again at each step through it, and each read
    // looked at all 2,600 landings, 27 to 39 ms, four times in To Try's
    // Return (2026-11-14). A plain object, written in place, so keeping
    // them notifies nothing.
    readonly property var landedWhole: ({ rows: null, of: [] })
    // A day's rows kept as Landed's are, apart, so stepping into one day
    // lets go of none of today's.
    readonly property var landedDayKeeping: keeper()
    // The dates whose places hold landings over a day old, newest first,
    // with how many each holds, as the daemon counts them (landed.rs's
    // earlier).
    readonly property var landedEarlier: {
        void landedMoves;
        return (rowsKind?.held ?? {})["landed-days:agents"]?.earlier ?? [];
    }
    // A day's row in Landed: its name the day as a side says one
    // ("Yesterday", "Tuesday", "17 Nov"), its side how many landed, and
    // its landings made rows only as Joel steps into it, which is when
    // the daemon tells them (landedDayIn).
    function landedDayName(day) {
        const named = When.day(new Date(`${day}T00:00:00`).getTime(), Date.now(), {
            yesterday: Words.name("agents:landed:yesterday"),
            date: (date, format) => Qt.formatDate(date, format)
        });
        return named === "" ? day : named;
    }
    function landedDay(each, today) {
        const words = Words.of("agents:landed").said ?? {};
        const day = String(each.day);
        return thingRow({
            key: `agents:landed-day:${day}`,
            name: landedDayName(day),
            side: String(words.count ?? "").replace("{count}", String(each.count)),
            glyph: Words.glyph("agents:landed"),
            hue: "action",
            // Stepped in, it's empty until the day's watch answers, as
            // Applications is while it reads.
            empty: "\u2026"
        }, () => {
            const kept = provider.landedKept(today, landedDayKeeping);
            provider.keepingBegun(landedDayKeeping);
            const rows = provider.landingsOn(day).map(kept);
            provider.keptOnly(landedDayKeeping);
            provider.tally.looked += rows.length;
            return rows;
        });
    }

    // What keeps a landing's row in Landed for the day `today` names: the
    // row kept while the landing, where its Return goes and the day are the
    // same, else made anew. Landed's rows read and the warm below both keep
    // them through it, so a row warmed is the row Landed shows.
    function landedKept(today, keeping = landedKeeping) {
        const read = one => provider.readLanding(one.key);
        const act = (id, fields) => thing(Object.assign({
            key: `verb:agents:landed:${id}`,
            verb: Words.verb(`verb:agents:landed:${id}`),
            name: Words.name(`verb:agents:landed:${id}`),
            glyph: Words.glyph(`verb:agents:landed:${id}`),
            hue: "action"
        }, fields));
        const windowed = one => {
            const session = provider.landerOf(one);
            return session !== null && Sessions.running.includes(session)
                && provider.windowedOf(session);
        };
        // The sessions as they stand while these rows are kept, found by
        // id and by address as landerOf finds them, the first of each
        // winning: each landing's way looked for its session among all of
        // Joel's, twice, then among those running, 2,600 times a build, so
        // each To Try Return, which reads a landing, spent 40 ms of its
        // 87 remaking Landed's ways (2026-11-15).
        const here = Sessions.running.concat(Sessions.parked);
        provider.tally.sought += here.length;
        const byId = new Map();
        const byAddress = new Map();
        here.forEach(session => {
            const id = session.presence?.session;
            if (!byId.has(id))
                byId.set(id, session);
            if (!byAddress.has(session.address))
                byAddress.set(session.address, session);
        });
        const running = new Set(Sessions.running);
        const windowedNow = one => {
            // By its address only for a landing that names no id, as
            // landerOf, so Go To shows only where its Return goes.
            const session = (one.session.id !== "" ? byId.get(one.session.id)
                : byAddress.get(one.session.address)) ?? null;
            return session !== null && running.has(session) && provider.windowedOf(session);
        };
        const toChange = one => () => Niri.spawn(["xdg-open", one.url]);
        const toSession = one => () => Sessions.goTo(provider.landerOf(one));
        // Where Return takes it: the change, else its session, else nowhere
        // but read, its session found as it stands now unless told how.
        const goes = (one, windowedBy = windowed) => one.url !== "" ? "change"
            : windowedBy(one) ? "session" : "";
        const parts = one => [
            one.url !== "" ? act("change", { later: true, run: toChange(one) }) : null,
            Landed.withdrawOf(one) !== null ? act("withdraw", Object.assign({
                run: () => provider.withdrawReview(one)
            }, Words.ending("verb:agents:landed:withdraw"))) : null,
            windowed(one) ? act("session", { later: true, run: toSession(one) }) : null,
            act("feedback", {
                ask: Words.of("verb:agents:landed:feedback").ask ?? "",
                chip: one.name ?? one.what,
                state: () => provider.fedBack,
                talks: () => provider.feedbackTalks(one.key),
                given: words => provider.feedback(one.key, words)
            }),
            one.person !== "" ? copyRow({
                key: "verb:agents:landed:try",
                name: Words.name("verb:agents:landed:try"),
                copy: one.person,
                figure: false,
                glyph: Words.glyph("verb:agents:landed:try")
            }) : null
        ].filter(row => row !== null);
        // Where it goes, `way`, is worked out once as it's kept, and again
        // only as its Return runs, when its session may have gone: each
        // working out looks for its session among all of Joel's, and a row
        // had worked it out five times.
        const landing = (one, way) => thing(Object.assign({
            thing: true,
            key: `agents:landed:${one.key}`,
            // What it asks Joel to do where it asks anything, else what
            // landed, as the daemon names it (landed.rs), the same here
            // and in For You.
            name: one.name ?? one.what,
            verb: Words.verb(`verb:agents:landed:${way || "read"}`),
            glyph: Words.glyph("agents:landed"),
            hue: "action",
            later: way !== "",
            // Read where it goes nowhere, which keeps the launcher, as a
            // setting's change does, so the next landing is under the cursor.
            stays: way === "",
            // Landings going the same way say the same keys where they
            // aren't selected, so the foot weighs one of a run for all
            // (Pacing.toWeigh): weighing each of 2,600 took 270 to 355 ms
            // of every step into Landed, most of To Try's Return.
            keysAlike: `landing:${way}`,
            run: () => {
                if (goes(one) === "change")
                    toChange(one)();
                else if (goes(one) === "session")
                    toSession(one)();
                read(one);
            },
            // What landed is one cell's, which is found from it though
            // it has since ended, as its page is kept: second, after what
            // Return does, which leads the step whichever way it goes.
            verbs: () => provider.withItsCell(parts(one), one.session.address, "",
                Words.verb(`verb:agents:landed:${way || "read"}`))
        }, provider.landingShows(one)));
        return one => {
            const way = goes(one, windowedNow);
            return provider.keptAlike(keeping, one.key, [one, way, today],
                () => landing(one, way));
        };
    }

    // Made again as the day Joel is in is told, so its step is too, and as
    // the day turns, which renames the days before.
    readonly property var landed: readNow ? ownKept("landed", [Words.all, provider.weight,
        landedDayMoves, landedDays, Calendars.today, landings, landedEarlier], landedMade)
        : madeBefore("landed")
    function landedMade() {
        const words = Words.of("agents:landed");
        return thingRow({
            key: "agents:landed",
            name: Words.name("agents:landed"),
            side: Landed.stands(Number(landedDays[String(Calendars.today ?? "")] ?? 0),
                words.said ?? {}),
            // A place's drawer is drawn once it names what it holds, as a
            // Recent's is (Launcher.qml's drawable); with nothing landed,
            // it has nothing to say past its row.
            heldNames: landings.map(one => one.name ?? one.what)
                .concat(landedEarlier.map(each => landedDayName(String(each.day)))),
            drawer: landings.length + landedEarlier.length === 0 ? undefined : () => ({
                eyebrow: (Words.field.drawer ?? {}).place ?? "",
                title: Words.name("agents:landed"),
                body: (words.tells ?? {}).holding ?? ""
            }),
            glyph: Words.glyph("agents:landed"),
            hue: "action"
        }, () => {
            const today = String(Calendars.today ?? "");
            const of = [landings, today, Sessions.running, Sessions.parked, landedEarlier];
            if (landedWhole.rows !== null
                && of.every((part, at) => part === landedWhole.of[at]))
                return landedWhole.rows;
            const kept = provider.landedKept(today);
            provider.keepingBegun(landedKeeping);
            const rows = landings.map(kept)
                .concat(landedEarlier.map(each => provider.landedDay(each, today)));
            provider.keptOnly(landedKeeping);
            // Each landing looked at is counted, as Windows counts each window it
            // hears, for the check that Landed read again looks at none.
            provider.tally.looked += landings.length;
            landedWhole.rows = rows;
            landedWhole.of = of;
            return rows;
        });
    }

    // No carry stands in For You, though an orchestrator made it in Joel's
    // stead: it asks nothing of him, and five there read "A Session on Its
    // Way" hours after they went, naming nothing he could act on (Joel,
    // 2026-11-23 21:52: "how does it provide me with anything useful?").
    // Agents › Carried lists every carry of the day, each by its quest,
    // where it went and when, so he still sees each one (ISXEG8's fourth
    // condition). A refused or stuck one says so there in alert, and rings
    // nowhere else yet.
    // What Landed gives For You (ForYou.js's given): each landing that says
    // what to try and Joel hasn't read, waiting in To Try with its mark,
    // weighed as the rest are, and each read since, in its History with
    // when he read it. Return on either, as its drawer shown, steps into the
    // landing in Agents \u203a Landed, never a copy, and reads it, so one
    // landing is counted once, in For You, and goes from it once read
    // (VKCF3Z and Y2YBTS, 2026-11-10). After them, each cell he started and
    // left before it stood, To Look At until he's been to it (leftRow).
    // Each row kept while its landing, how it's read and the day read the
    // same, so a landing coming makes its own row alone (Provider.qml's
    // keptOr). The day is Calendars' hourly clock's, which turns at
    // midnight, so yesterday's landing stops reading as today's; a day
    // read here from Date would never make forYou again by itself
    // (Y2YBTS, 2026-11-10).
    readonly property var forYouKeeping: keeper()
    readonly property var forYou: {
        const said = Words.of("agents:landed").said ?? {};
        const today = String(Calendars.today ?? "");
        const opens = one => {
            provider.launcher?.goTo({ trail: provider.landingTrail(one), spot: "" });
            provider.readLanding(one.key);
        };
        // Its own Open leads its step, as a look's does, so the ↵ its drawer
        // marks is what Return does and the one Go To is the session's. It
        // keeps the launcher as the row does, since the row always stays
        // (Catalogue.js's closingFirst sets how a staying row's own act runs).
        const own = one => thing({
            key: `verb:agents:landed:open:${one.key}`,
            verb: Words.verb("verb:on:look:open"),
            name: Words.name("verb:on:look:open"),
            glyph: Words.glyph("verb:on:look:open"),
            hue: "action",
            run: () => opens(one)
        });
        const row = (one, fields) => thing(Object.assign({
            thing: true,
            name: one.name ?? one.what,
            // Its own Open's word, so that act leads its step (Catalogue.js's
            // leading) rather than the Go To of the session that landed it.
            verb: Words.verb("verb:on:look:open"),
            glyph: Theme.glyph.toTry,
            trail: provider.landingTrail(one),
            spot: "",
            stays: true,
            changes: false,
            // Its step's Open walks to Landed in the launcher too, so Return
            // there keeps it rather than closing it on nothing.
            alwaysStays: true,
            // Every one says open, so the foot weighs one of a run.
            keysAlike: "landing:for-you",
            // Asked as it's stepped into, since its session may have gone;
            // a read one's in History too, since who landed it is still
            // whom Joel would talk to of it.
            verbs: () => [own(one)].concat(provider.landerActs(one)),
            run: () => opens(one)
        }, provider.landingShows(one), fields));
        const kept = (one, fields) => provider.keptOr(forYouKeeping, fields.key,
            JSON.stringify([one, fields.hue, today]), () => row(one, fields));
        provider.keepingBegun(forYouKeeping);
        const sifted = Landed.sifted(tries);
        const given = sifted.waiting.map(one => ({
            row: kept(one, {
                key: `on:waiting:try:${one.key}`,
                hue: "action",
                forYou: { kind: "try", source: "sessions" }
            }),
            thing: { kind: "try", ready: true, since: one.at }
        })).concat(sifted.read.map(tried => ({
            row: kept(tried.one, { key: `on:waiting:tried:${tried.one.key}`, hue: "muted" }),
            done: { how: String(said.read ?? ""), at: tried.read }
        })));
        const left = startsLeft.rows((key, of, made) => provider.keptOr(forYouKeeping, key,
            of, made));
        provider.keptOnly(forYouKeeping);
        return given.concat(left);
    }

    // What each budget the sessions draw on stands at, the last of its
    // parts, beside AI Spend, wherever the tree is and however many
    // sessions it holds, since a place's rows keep their places (VKCF3Z,
    // 2026-11-08): a thing of Agents the vocabulary names as its part
    // after AI spend (words.json), so the launcher lists it there. It is
    // AI spend's own Budgets row (Spend.qml), so its order, its words and
    // its drawers are the ones AI spend shows, never worked out twice. A
    // step in, All AI Spend in billed dollars first, then each budget
    // nearest its limit first, as spend-watch orders them, a budget with
    // windows stepping in to a row for each, and every one opening the
    // drawer AI spend's opens (SpendDrawer.js). Its glyph is AI spend's
    // row's, wearing the nearest budget's warning, so it reads as the
    // same thing rather than as a session. None where AI spend
    // lists no budgets: with one budget, which its periods already say,
    // with no spend-watch, or while the screen is shared, when AI spend
    // lists only what holds no amount (KP0L6A, 2026-11-08 [f566a31a]).
    readonly property var budgets: readNow ? budgetsKept() : madeBefore("budgets")
    // Kept while AI spend's row is the one it was made of: a row it
    // serves is made again only once its record changes (ReadyRows.qml's
    // rowAt and took), so the same row says the same, and a - out of Now
    // made it again for nothing (core.nix#6037's follow-up).
    function budgetsKept() {
        // AI spend's row as it reads now, since AI spend makes its rows
        // only while it's wanted, which it isn't while Agents is held;
        // found among them where it can't say (1KZFHC, 2026-11-10). Its
        // words and weight are the vocabulary's and the settings', as the
        // other rows kept here are.
        const spend = source("spend");
        const now = spend?.rowNow("spend:budgets");
        const spent = now !== undefined ? now : (spend?.everything() ?? [])
            .find(row => row.key === "spend:budgets") ?? null;
        return ownKept("budgets", [Words.all, provider.weight, spent], () => budgetsOf(spent));
    }
    function budgetsOf(spent) {
        if (spent === null)
            return null;
        return Object.assign(thingRow({
            key: "agents:budgets",
            name: Words.name("agents:budgets"),
            side: spent.side,
            glyph: spent.glyph,
            hue: spent.hue
        }, spent.verbs), {
            ask: "which?",
            // It says it is Budgets as AI Spend's own row does, so the
            // doors watch each budget's cells inside it here too
            // (Doors.qml's budgetSteps).
            doorBudget: spent.doorBudget
        });
    }

    // Spec after Budgets, since it's a reading of the agents as Budgets is
    // (VKCF3Z, 2026-11-14 [efa2d961]): how they deliver against the bars
    // Joel set, its side the head cadence-spec serves, "14 readings out of spec",
    // wearing the daemon's glyph, and a step in its axes, each stepping in
    // to its readings (modules/cadence/Spec.qml). Agents' own row says
    // nothing of it, so it never competes with "needs you". None where
    // cadence-spec hasn't answered or isn't on this machine. Listed as its
    // part, as Budgets is, and never among Agents' own rows as well, where
    // its key twice over moved the cursor between them (2026-11-18).
    readonly property var spec: readNow ? specKept() : madeBefore("spec")
    // Kept while the head says the same. Spec's head() is a new object each
    // time it's asked, so what it says is compared rather than the object.
    function specKept() {
        const place = source("spec");
        const head = place?.head() ?? null;
        const says = head === null ? [null] : [String(head.said ?? ""), head.glyph, head.hue];
        return ownKept("spec", [Words.all, provider.weight, place].concat(says),
            () => specOf(place, head));
    }
    function specOf(place, head) {
        if (head === null)
            return null;
        return thingRow({
            key: "agents:spec",
            name: Words.name("agents:spec"),
            side: String(head.said ?? ""),
            glyph: head.glyph || Words.glyph("agents:spec"),
            hue: head.hue || "agent",
            // Unread, it's served no axis, and a step in says the head's
            // words where it was refused under a path of names alone.
            empty: head.unread ? String(head.said ?? "") : ""
        }, () => place.axes());
    }

    things: [toReopen, landed, budgets, spec, startNewWork, keptStanding]
        .filter(row => row !== null)

    // Asked while they aren't wanted, as a step into Agents asks before it's
    // held, its sessions' rows are laid out as asked, from the daemon's rows
    // held; its own after them only while they're read (readNow), and
    // otherwise as last made, so a step from a place that doesn't read
    // them, as a category Agents is in, shows them made again once held.
    readsAfreshUnwanted: readNow
    function everything() {
        // Read so what binds to its rows hears a change in a place a step holds too.
        void places.moved;
        // His words that stand with no row are listed after the daemon's parts, the
        // one row here the shell alone holds, and only while any stand.
        return opened() ? places.rows().concat(keptStanding !== null ? [keptStanding] : [])
            : [];
    }
    // The names its row says after its own, the top's parts in the
    // daemon's order, read from its records, never from what's made of
    // them, so Home names them without making any.
    function memberNames() {
        return places.names();
    }

    // How they stand together, "1 needs you \u00b7 3 working \u00b7 $214
    // today", as the daemon says it, the day's dollars none while the
    // screen is shared; held while the launcher is shut, as Home's row is
    // read.
    function summary() {
        return String(places.summary?.said ?? "");
    }

    // How many lines it has read of the agents daemon, of home's record and
    // of its rows alike, for the check that the shut shell hears them only
    // once a pace. Read only when asked, so nothing wakes for it.
    function linesHeard(): int {
        return (rowsKind?.linesHeard ?? 0) + (places.home?.linesHeard ?? 0);
    }

    // How its sessions stand together, at its row's right wherever it
    // stands, home included, while its sessions are named in its drawer
    // as every place's are (VKCF3Z, 2a429f67, dae7fb67). Found by its name,
    // "agents", its row is the answer, as
    // Processor's is for "cpu", and Return still opens it, since that's
    // what Joel types its name for.
    function counted() {
        return summary();
    }
    // The found row and Home's are said again as it moves, since the day's
    // dollars and sharing can change it while no session's row changes,
    // and the launcher joins what a place says only when it says it
    // changed (Y2YBTS, 2026-11-07).
    readonly property string standing: places.summary !== null
        ? JSON.stringify(places.summary) : summary()
    onStandingChanged: changed()
    // Home's row as the daemon serves it: its side as items, and its
    // strip, its waiting mark, its drawer's facts and Map over the row the
    // launcher makes (MyceliumPlaces.qml). As before where it's not served.
    function homeItems() {
        return places.homeItems();
    }
    function homeLays(title) {
        return places.homeLays(title);
    }
    // With no session to say, its right says so, "none running", rather
    // than standing bare, since Agents holds sessions (VKCF3Z, 00ca9231).
    function homeSays() {
        const said = summary();
        return said !== "" ? said : collection.none ?? "";
    }
    saysAtHome: true
}
