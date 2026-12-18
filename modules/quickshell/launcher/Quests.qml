// pi's quests, a collection: every quest in the store, its rows made
// ready by the quests daemon (modules/quests) from the realm's mycelium
// node's two lists of them, the open ones and the ended ones, and its
// sessions. The open ones are all of it with nothing typed, the one
// driving first, as the quest workflow ranks them, and the only ones its
// watch serves; a concluded or retired one comes as typing finds it,
// after the open ones that match as well, the daemon finding it among
// every quest and sending its row with the answer.
// Each wears its status's glyph, and says its kind unless it's a quest,
// its priority while it's open or when it was last touched once it's not,
// whether its session waits, and how long, or is parked, and the session
// that has it loaded, if one does, all as the daemon says it. The selected
// one reads below the rows what its cell is for and what its session says
// it waits on, does now and last landed, so he asks no cell; one that
// states no purpose opens on its summary's first paragraph in its place,
// and one that has ended reads that alone.
// Return goes to that session's window, or opens pi on it in a new
// terminal, autoloaded as the harness's spawn does, in the folder the
// harness picks and its lists say; the right arrow steps into what's known
// of it, its purpose and each line its session says among them, each fact
// a row Return copies, how many of its changes are merged and how many of
// those aren't on his machines yet, then its parts, the open hyphae under
// it and those its cell asked for, those held up first, each its own row
// to step into, how many parts ended, and who asked for it. Start a Session there lists the
// machines the node places on, each saying how it stands as Machines says
// it, from the same records.
import qs
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../When.js" as When
import "Order.js" as Order
import "RealmMachines.js" as Listed
import "RowsTold.js" as RowsTold

Provider {
    id: provider
    searchedThrough: ready

    // Quests, Agents' one word for them (Words.qml), a part of Agents.
    what: Words.of("quests").what

    collection: Words.collection("quests")

    // While the daemon can't search, or isn't there to ask, only the open
    // quests it served are matched (`matched`), so the head says so in
    // Quests rather than a finished one going unfound in silence (VKCF3Z,
    // 2026-11-13).
    heading: ready.searchless || !ready.link
        ? String((Words.of("quests").said ?? {}).unsearched ?? "") : ""

    // Every open quest's row, in Quests' order, as the quests daemon makes them
    // ready: the order, open before ended by priority and rank, then the
    // newest, then A to Z, and every word a row says are the daemon's, so
    // nothing here sorts, words or lays out a quest (Joel, 2026-11-10: "the
    // daemons need to be the data layer, and they need to serve the
    // launcher"). Sorting Joel's 1,084 quests here, with their titles in
    // pieces and their rows laid out, was a third of the stall after an
    // opening's frame (H6EDLC's profile, 2026-11-10). Its rows are held and
    // placed as the daemon tells each change (ReadyRows.qml), each wrapped
    // with its acts only as it changes, and laid out only while they're
    // wanted (Provider.qml's wanted), giving those last laid out otherwise.
    readonly property var all: provider.wanted ? laidOut() : lastLaidOut.rows ?? []
    readonly property var lastLaidOut: ({})

    // The daemon's rows of Quests, watched whether or not the launcher's
    // open, so it opens on rows already held. Its acts are made here from
    // what each row holds until the quests daemon serves them (RCTRF8).
    ReadyRows {
        id: ready
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/quests.sock`
        place: "quests"
        beside: ["summary", "folders", "moved"]
        make: (row, key) => provider.made(row, key)
        maker: provider
        drawn: provider.launcherOpen
        // A row's session parks, wakes or moves about a minute and a half apart, so the rows
        // a step back to Now finds told are made while Joel is elsewhere in the launcher.
        madeAhead: true
        // The daemon's answer to what's typed now, the ended quests it
        // found among it, is searched again (Launcher.qml's foundMore). One
        // to words typed back from, with nothing asked since, is said as
        // dropped, so a key listed without it waits on it no longer
        // (answerDropped); one to words typed over says nothing, since the
        // answer to what was asked after is still to come and says it.
        onSearched: words => {
            if (words === provider.searchedLast)
                provider.foundMore(false);
            else if (ready.asking === "")
                provider.answerDropped(true);
        }
        onLeftUnanswered: provider.leftUnanswered()
        // What moved, told to Now's What Moved as it changes, and as a
        // quest's own row does, which each of its rows is made from.
        onHeard: (changed, gone) => {
            if (Array.from(changed).concat(Array.from(gone)).some(key => key === "moved:quests"
                || key.startsWith("row:quests:")))
                provider.movedRevision += 1;
        }
    }
    // Moves each time the daemon says what moved again, or a quest's row,
    // so a binding reading moved() is told.
    property int movedRevision: 0
    // The words searched last, the only ones an answer is worth searching
    // again for.
    property string searchedLast: ""
    // What the daemon serves, for a reader told of each change it hears.
    readonly property alias served: ready
    readonly property string summaryKey: "summary:quests"

    // The realm's machines, as Machines reads them, so a machine Start a
    // Session offers says how it stands in the same words.
    readonly property var machineKind: machineLink.item
    LazyLoader {
        id: machineLink
        active: Sessions.nodePath !== ""

        Daemon {
            socket: Sessions.nodePath
            kind: "machine"
            readBy: "quests' machines"
            changesDiffer: true
            answersWhole: true
        }
    }

    // A machine's record by its name, or this machine's, said as here, from
    // a node too old to list it.
    function machineOf(name) {
        void machineKind?.revision;
        const record = Object.values(machineKind?.held ?? {}).find(one => one.name === name);
        return record ?? (name === Sessions.machine ? { here: true } : null);
    }

    // What RealmMachines.js needs to say a machine as Start a Session lists
    // it: Machines' words, now, and a moment as When says it, as Machines
    // says one out of reach since.
    function startPlace() {
        const said = Words.of("machines").said ?? {};
        return {
            said: said,
            now: Date.now(),
            day: (at, now) => When.day(at, now, {
                yesterday: said.yesterday ?? "",
                date: (date, format) => Qt.formatDate(date, format)
            }),
            clock: at => Qt.formatDateTime(new Date(at), "HH:mm")
        };
    }

    // Every quest's row, in the daemon's order.
    function laidOut() {
        const rows = ready.rows();
        lastLaidOut.rows = rows;
        return rows;
    }
    function rowsNow() {
        return provider.wanted ? all : laidOut();
    }
    // Its rows told to the launcher as they change. Laid out again at each waking, they're a
    // new list of mostly the same rows, and saying every one as text to find what moved
    // (changedTo) was 4 of the 5 ms a waking of 849 quests cost on a cloud machine, where
    // Quests held 10 to 24 ms of each of Joel's openings' waking (2026-12-08). So each row's
    // line is kept while it's the very row, all but what it is, which reads its session's
    // window and is read at each telling: the rest is fixed as a row is made (RowsTold.js).
    // A waking with nothing told then took 1.3 to 1.65 ms there, 4.2 to 5.45 before.
    // With a step held below one, or one held at the last telling, they're said whole as
    // every place's are, from what was told last, since what a held row holds is asked each
    // time. `saidKept.worked` counts the lines worked out, for the check.
    readonly property var saidKept: ({ told: null, worked: 0 })
    onAllChanged: tellRows(all)
    function tellRows(rows) {
        const before = saidKept.told;
        if (lastHeld !== "" || heldKeys().length > 0) {
            saidUpTo(before);
            saidKept.told = null;
            changedTo(rows);
            return;
        }
        const now = RowsTold.told(before ?? RowsTold.none(), rows);
        saidKept.told = now;
        saidKept.worked += now.worked;
        if (before === null ? RowsTold.whole(now) === lastSaid : !now.changed)
            return;
        changedWhy = "its own rows";
        changed();
        changedWhy = "";
    }

    // What changedTo keeps of the last saying, brought up to what was told since: it compares
    // a step's rows with these.
    function saidUpTo(told) {
        if (told === null)
            return;
        lastSaid = RowsTold.whole(told);
        lastOwn = lastSaid;
        lastHeldRow = "";
        lastOwnBy = RowsTold.byKey(told);
    }

    // A quest's title by its id, for a place naming the quest a session
    // has loaded, or what's filling the disk, as Machine does: an open
    // one's as its row says it, an ended one's, which the watch doesn't
    // serve, as the daemon answers it, asked once for the ids named
    // together (`titling`) and kept; `titlesHeard` tells a place to name
    // them again. Until then, or when it's no quest, undefined.
    function titleOf(id) {
        const served = ready.served(`row:quests:${id}`)?.name;
        if (served !== undefined || !id)
            return served;
        if (id in titled)
            return titled[id] || undefined;
        if (!(id in titling)) {
            titling[id] = true;
            Qt.callLater(askTitles);
        }
        return undefined;
    }
    // Named before the daemon answered, as the guard's holders are as the
    // shell starts, a title is asked once it does.
    Connections {
        target: ready

        function onLinkChanged() {
            if (ready.link)
                Qt.callLater(provider.askTitles);
        }
    }
    // Ended quests' titles by id, as the daemon answered them; "" for one
    // it has none of, forgotten as the launcher closes, since its ended
    // list may not have landed when it was asked.
    property var titled: ({})
    // The ids named whose titles aren't answered yet, and those asked now.
    property var titling: ({})
    property var asking: ({})
    signal titlesHeard

    function askTitles() {
        const ids = Object.keys(titling).filter(id => !(id in titled) && !(id in asking));
        if (ids.length === 0 || !ready.link)
            return;
        for (const id of ids)
            asking[id] = true;
        ready.link.ask({ ask: "titles", ids: ids }, answer => {
            for (const id of ids)
                delete asking[id];
            // The daemon gone leaves them to be asked again as it comes
            // back (onLinkChanged).
            const titles = answer?.titles;
            if (!titles)
                return;
            for (const id of ids) {
                delete titling[id];
                titled[id] = String(titles[id] ?? "");
            }
            if (ids.some(id => titled[id] !== ""))
                titlesHeard();
        });
    }

    // The repositories the open quests work in, as `{ folder, name }`, each
    // once, in Quests' order and home never, for Start New Work's rows to
    // say words in (Agents.qml), as the daemon serves them
    // (modules/quests/src/folders.rs).
    function folders() {
        return ready.held["folders:quests"]?.folders ?? [];
    }

    // Each workstream that moved since Joel last looked, for Now's What
    // Moved, as the daemon serves them (modules/quests/src/moved.rs): its
    // quest's own row, its acts and drawer, saying what landed or that a
    // date moved where its note was, and the next date it owes at its
    // side; and as `movedAsks`, how many of its asks moved and how many of
    // those landed, for What Moved's drawer, left off where the daemon
    // gave either count as no number, so Now can tell unknown from
    // nought. One whose quest isn't served is left out, as nothing could
    // go to it. Each is kept while its quest's row, what it says and its
    // counts are the same, and the day its quest was touched reads the
    // same: Now asks at every opening and every step back to it, and sixty
    // quests' rows were made again each time, the longest slice of an
    // opening's waking on Joel's laptop (2026-12-06).
    readonly property var movedKept: keeper()
    function moved() {
        keepingBegun(movedKept);
        const rows = (ready.held["moved:quests"]?.moved ?? []).map(one => {
            const served = ready.served(`row:quests:${one.held?.id}`);
            const { landed, moved } = one.held ?? {};
            const day = ready.timeSaid({ at: served?.held?.touched, as: "day" });
            // Its side by what it says now, not by the array served: a
            // next date is worded as the row is made, "next tomorrow
            // 09:00", so a row kept past midnight would say the day wrong,
            // and the array is another at every telling, whatever moved.
            const side = JSON.stringify(ready.itemsOf(one));
            return !served ? null : keptAlike(movedKept, one.key,
                [served, one.note, side, landed, moved, day], () => movedMade(one, served));
        }).filter(row => row !== null);
        keptOnly(movedKept);
        return rows;
    }
    function movedMade(one, served) {
        const row = provider.made(Object.assign({}, served,
            { key: one.key, note: one.note, side: one.side }), one.key);
        const { landed, moved } = one.held ?? {};
        if (Number.isFinite(landed) && Number.isFinite(moved))
            row.movedAsks = { landed, moved };
        return row;
    }

    // What showing what moved shows of each ask, as the daemon serves it,
    // for looked() to give back once Joel has seen it.
    function movedSeen() {
        return ready.held["moved:quests"]?.seen ?? [];
    }

    // Counts what he was shown, `seen` as movedSeen() gave it, as looked
    // at, so each workstream's row goes until it moves again; nothing
    // where the daemon doesn't answer.
    function looked(seen) {
        ready.link?.ask({ ask: "looked", seen: seen }, () => {});
    }

    // What a row's acts need of its quest, from what the daemon holds
    // under its `held`.
    function questOf(served) {
        const held = served.held ?? {};
        return {
            id: held.id,
            title: served.name,
            kind: held.kind,
            status: held.status,
            priority: held.priority,
            updated: held.updated,
            day: ready.timeSaid({ at: held.touched, as: "day" }),
            folder: held.folder,
            open: held.open,
            parent: held.parent ?? null,
            session: held.session ?? null,
            // Where it stands, as the daemon read its session's presence and
            // its own record: what it is for and what ends it, and what it
            // waits on, does now and last landed, each with when it was said.
            stands: held.stands ?? {},
            // Who asked for it, the person or the hypha whose cell did, and
            // its parts by their ids, those held up first, with how many
            // more it has than it lists.
            asked: held.asked ?? null,
            parts: held.parts?.parts ?? [],
            partsMore: held.parts?.more ?? 0,
            partsEnded: held.parts?.ended ?? 0,
            // How many of the changes it proposed are merged and how far
            // those came against his machines, in the daemon's words.
            changes: held.changes ?? ""
        };
    }

    // The session a quest's row names, by its address, running or parked.
    function sessionAt(address) {
        return Sessions.running.find(one => one.address === address)
            ?? Sessions.parked.find(one => one.address === address) ?? null;
    }

    // `press` is what the row pressed showed, where that row is Start Here,
    // which draws the realm a start is in (verbs); the quest's own row, its
    // words the daemon's, draws none and hands none.
    function go(quest, press) {
        const session = quest.session;
        const ongoing = session
            ? Sessions.running.find(one => one.address === session.address) : undefined;
        // One parked is woken and gone to as any Go To's is (wakeToGo): in
        // an ostiole, or with none installed in its own window, never a second.
        const resting = session && !ongoing
            ? Sessions.parked.find(one => one.address === session.address) : undefined;
        if (ongoing) {
            Sessions.goTo(ongoing);
        } else if (resting) {
            starting(quest, "wake");
            Sessions.wakeToGo(resting, resting);
        } else {
            starting(quest, "start");
            Sessions.start(quest.id, quest.folder, quest.title, press);
        }
    }

    // A quest woken or started on reads from this key's frame as it will once
    // its session is up, which Return then goes to, until it is: a second
    // Return while pi still loads went on to start a second session (Joel,
    // 2026-11-07: "it should show right away").
    function starting(quest, act) {
        const up = () => Sessions.running.find(session => session.presence?.quest === quest.id);
        provider.becomes(`quest:${quest.id}`, {
            verb: Words.verb("verb:quest:switch"),
            run: () => {
                const session = up();
                if (session)
                    Sessions.goTo(session);
            }
        }, quest.title || quest.id, act, {
            done: () => up() !== undefined,
            within: Sessions.startsWithin
        });
    }

    // A quest's row as the daemon serves it, made as every place's ready
    // rows are (ReadyRows.qml's thing), with what only a quest's session
    // knows over it until the daemon serves its acts (RCTRF8).
    function made(served, key) {
        const quest = questOf(served);
        const session = quest.session;
        const row = ready.thing(served, key, {
            thing: true,
            rich: 1,
            // Return does the first of its acts (verbs), so it says that
            // act's verb, and a step in lifts no second act before them.
            verb: session ? (session.parked ? Words.verb("verb:quest:wake") : "go to")
                : Words.verb("verb:quest:open"),
            glyph: Theme.glyph[served.glyph] ?? Theme.glyph.pending,
            hue: served.hue ?? "program",
            later: true,
            run: () => provider.go(quest),
            verbs: () => provider.verbs(quest),
            // What y takes: its id, the first of its facts, as its verbs
            // list them.
            operands: () => [copyOperand("fact:quest:id", quest.id)]
        });
        // A quest a session has loaded is that session's window, which its
        // Agents row says more of (Launcher.qml's compose), read as it's
        // asked, since the window can change while the row doesn't.
        Object.defineProperty(row, "is", {
            enumerable: true,
            get: () => {
                const one = session ? provider.sessionAt(session.address) : null;
                return one ? Sessions.isOf(one) : `quest:${quest.id}`;
            }
        });
        // Its id and kind, made ready to match when first searched, as its
        // name is, and kept while they read the same (Fuzzy.kept).
        let also = null;
        Object.defineProperty(row, "also", {
            enumerable: true,
            get: () => also ?? (also = Fuzzy.kept(served.held?.also ?? quest.id))
        });
        return row;
    }

    function verbs(quest) {
        const session = quest.session;
        // Each fact a part, named first (quests:id and the rest), saying its
        // value and copying it, or what `copy` gives.
        const fact = (key, side, note, copy) => copyRow({
            key: `fact:quest:${key}`,
            name: Words.name(`quests:${key}`),
            side: side,
            note: note ?? "",
            copy: copy ?? side,
            glyph: Theme.glyph.agent
        });
        // A folder at home reads from ~, as a shell says it; the copy is whole.
        const home = Sessions.home;
        const homely = quest.folder === home || quest.folder.startsWith(`${home}/`)
            ? `~${quest.folder.slice(home.length)}` : quest.folder;
        // Start a Session says where its Return starts one, and, where the
        // realm has another machine, the right arrow steps into each.
        const choosing = !session && Sessions.choosesMachine;
        // And first the realm it starts in, while two or more are linked,
        // by which the start says he chose it (Sessions.qml's realmDrawn).
        const into = session ? "" : Sessions.realmDrawn();
        // Return goes to its session, wakes the one parked, or starts one.
        const first = !session ? "verb:quest:open"
            : session.parked ? "verb:quest:wake" : "verb:quest:switch";
        // What it is for and where it stands, each a fact as its own session
        // says it, so nothing is asked of its cell to learn it (Joel, 17 and
        // 18 December 2026: "what is stalling you", "what is the purpose of
        // this cell?"). A line's words are its note and its side when they
        // were said, since a line is only as true as its last saying; a
        // mission's words have no time to say. Return copies the words.
        const stands = quest.stands ?? {};
        const stated = (key, words) => words ? fact(key, "", words, words) : null;
        const line = (key, said) => said?.text
            ? fact(key, ready.timeSaid({ at: said.at, as: "came" }), said.text, said.text) : null;
        // A quest with a session is that cell's, found after what Return does.
        return provider.withItsCell([thing({
            key: first,
            verb: Words.verb(first),
            name: Words.name(first),
            glyph: Words.glyph(first),
            hue: "action",
            note: Listed.startsNoted(into, choosing ? "this machine" : ""),
            later: true,
            verbs: choosing ? () => provider.machines(quest) : null,
            run: press => provider.go(quest, press)
        }),
            fact("id", quest.id),
            fact("status", [provider.saidAs("status", quest.status),
                quest.open ? provider.saidAs("priority", quest.priority) : ""]
                .filter(part => part !== "").join(" \u00b7 ")),
            stated("for", stands.purpose),
            stated("done", stands.doneWhen),
            stands.standsAs ? fact("stands", stands.standsAs) : null,
            line("waiting", stands.waiting),
            line("now", stands.now),
            line("landed", stands.landed),
            // A merge is not a delivery: beside what its cell says it
            // landed, what the records hold of every change it proposed.
            quest.changes ? fact("changes", quest.changes) : null
        ].concat(provider.partsOf(quest), [
            quest.partsMore > 0 ? fact("more", String(quest.partsMore)) : null,
            quest.partsEnded > 0 ? fact("ended", String(quest.partsEnded)) : null,
            quest.updated ? fact("updated", quest.day) : null,
            quest.parent ? fact("parent", quest.parent.name, quest.parent.id) : null,
            quest.asked?.person ? fact("asked", provider.saidAs("asked", "person"))
                : quest.asked?.id ? fact("asked", quest.asked.name, quest.asked.id) : null,
            fact("folder", homely, "where a session starts", quest.folder)
        ]).filter(row => row !== null), session?.address, quest.title ?? "");
    }

    // A hypha's parts, each its own row as Hyphae lists it, its side saying
    // that it waits or is parked and who holds it, and its note what its
    // cell is for where it says, so where the whole of what he asked for
    // stands is read one step in, and each part is stepped into in turn
    // (Joel, 6 December 2026: "break work down … let me know where they
    // are"). It is the hypha it is wherever it's listed, so it keeps its
    // row's key, as one that moved does. One whose row isn't served, as
    // one that ended since, is left out.
    function partsOf(quest) {
        return quest.parts.map(id => {
            const key = `row:quests:${id}`;
            const served = ready.served(key);
            if (!served)
                return null;
            const purpose = served.held?.stands?.purpose;
            return provider.made(Object.assign({}, served,
                { note: purpose || served.note }), key);
        });
    }

    // A status or priority a hypha's record keeps, in the hypha tool's
    // words as Hyphae's vocabulary gives them (`status-active` is said
    // growing); one the vocabulary lacks is said as it is kept.
    function saidAs(group, kept) {
        const said = Words.of("quests").said ?? {};
        return String(said[`${group}-${kept}`] ?? kept ?? "");
    }

    // Where a session on `quest` may start, as Start a Session's right
    // arrow shows it (VKCF3Z and Y2YBTS, 2026-10-29): this machine first,
    // where its Return starts one, then each other machine the realm
    // links, then Wherever It Fits, which the node places. One that can't
    // take a session now stays in its place, dimmed, its note saying why,
    // and does nothing: a gone row says no key and its Return runs
    // nothing (Launcher.qml's keysFor and run), though it keeps its run.
    // Each that starts one says first the realm it starts in, while two
    // or more are linked, as Start Here does (verbs).
    function machines(quest) {
        const into = Sessions.realmDrawn();
        const on = one => thing({
            key: `quest:${quest.id}:start:${one.name}`,
            verb: "start",
            name: one.name,
            glyph: Theme.glyph.agent,
            hue: "action",
            note: Listed.startsNoted(one.cannot !== "" ? "" : into,
                Listed.startNote(one, machineOf(one.name), startPlace())),
            gone: one.cannot !== "",
            later: true,
            run: press => {
                provider.starting(quest, "start");
                Sessions.startOn(one.name, quest.id,
                    Listed.startsIn(machineOf(one.name), quest.folder), { press });
            }
        });
        const anywhere = thing({
            key: `quest:${quest.id}:start:anywhere`,
            verb: Words.verb("verb:quest:start-anywhere"),
            name: Words.name("verb:quest:start-anywhere"),
            glyph: Words.glyph("verb:quest:start-anywhere"),
            hue: "action",
            note: Sessions.fits !== "" ? Listed.startsNoted(into, `on ${Sessions.fits}`)
                : "no machine can take one now",
            gone: Sessions.fits === "",
            later: true,
            run: press => {
                provider.starting(quest, "start");
                // Its folder, named: the node places it only where that folder is, so
                // it begins in the quest's tree or is refused in words. Named none, one
                // placed on a machine of his own began at its home with nothing said
                // (a council, 2026-12-10).
                Sessions.startOn("", quest.id, quest.folder, { press });
            }
        });
        return Sessions.places.map(on).concat([anywhere]);
    }

    // What's typed, as the quests daemon finds it among every quest, the
    // open first (modules/quests' search.rs): the watch serves only the
    // open ones, 230 of Joel's 1,237, since holding every ended one whole
    // cost the shell's collector a walk over them all (BXNMUC, 2026-11-13),
    // so the ended ones are found where they're kept, and come with their
    // rows. While its answer is asked, the rows that still hold every
    // letter typed stand: the last answer's, when what's typed goes on
    // from it, else the open ones; the answer, a moment later, takes their
    // place (`onSearched`). A daemon that can't search, or none to ask,
    // leaves the open ones matched here (`matched`). One that can't is
    // searched all the same, as Programs' is, and the rows decide whether
    // that asks it: turned away here by its refusal alone, it was asked
    // again by nothing but a hello, however long ago it refused, and the
    // rows never learnt what was typed, to ask it at that hello (a
    // council, 2026-12-09).
    function search(typed) {
        const asked = Fuzzy.words(typed).join(" ");
        const answer = ready.link ? ready.search(asked) : null;
        // The words listed are the ones searched last, whether the listing
        // asks or lists an answer held: the launcher lists nothing but a
        // held key's own words while one is held (Awaited.js's listsAgain),
        // so a listing's words are never ones typed over. Left as they
        // were while another ask was out, words typed back to with no
        // `awaits` before them, as Return's listing inside the key's turn,
        // had the ask typed over said as found, and what's typed was
        // listed once more for nothing (a council, 2026-12-09).
        searchedLast = asked;
        if (answer !== null)
            return { rows: ready.foundRows(answer), grade: answer.keys.length > 0 ? 0 : 3 };
        if (ready.searchless || !ready.link)
            return matched(typed);
        const need = Fuzzy.letters(Fuzzy.words(typed));
        const holds = item => !!item && (item.mask & need) === need;
        const last = ready.found.words !== null && asked.startsWith(ready.found.words)
            ? ready.foundRows(ready.found) : all;
        const rows = last.filter(row => holds(row.prepared) || holds(row.also));
        return { rows: rows, grade: rows.length > 0 ? 0 : 3 };
    }

    // Whether a search of these letters waits on the daemon's answer, asked
    // now if it isn't yet, so the launcher holds the key's list for it a
    // moment (Launcher.qml's answersWaitedFor).
    function awaits(letters) {
        const asked = Fuzzy.words(letters).join(" ");
        if (asked === "" || ready.searchless || !ready.link)
            return false;
        searchedLast = asked;
        return ready.search(asked) === null && ready.answerComing(asked);
    }

    // The open quests matched here, the best grade first, for a daemon that
    // can't search.
    function matched(typed) {
        const words = Fuzzy.words(typed);
        const need = Fuzzy.letters(words);
        // Only the quests at the finest grade any reaches are kept, so one
        // found finer starts the list again, and a letter typed costs no
        // more than the quests it keeps.
        let grade = 3;
        let kept = [];
        for (const row of all) {
            const byName = (row.prepared.mask & need) === need
                ? Fuzzy.match(row.prepared, words, false) : null;
            const byWord = (row.also.mask & need) === need
                ? Fuzzy.match(row.also, words, false) : null;
            const best = !byWord || (byName && byName.score >= byWord.score) ? byName : byWord;
            if (!best || best.score < 0 || best.grade > grade)
                continue;
            if (best.grade < grade) {
                grade = best.grade;
                kept = [];
            }
            kept.push({ score: best.score, row: row });
        }
        const ranked = Order.sorted(kept, (a, b) =>
            Number(b.row.unfinished) - Number(a.row.unfinished) || b.score - a.score);
        return { rows: ranked.map(f => f.row), grade: grade };
    }

    // The open quests, and after them the ended ones what's typed found,
    // which the daemon doesn't serve: a match found from home is followed,
    // by Tab or Ctrl+], through Quests and found among what it holds
    // (Launcher.qml's enter), so an ended one is held there too.
    function everything() {
        const open = rowsNow().filter(row => row.unfinished);
        if (ready.found.words === null)
            return open;
        const ended = ready.foundRows(ready.found).filter(row => !row.unfinished);
        return ended.length === 0 ? open : open.concat(ended);
    }

    // How many are open and driving, as the daemon says it, so saying how
    // many makes no row.
    function counted() {
        void ready.placings;
        return String(ready.held[summaryKey]?.summary?.said ?? "");
    }

    // What was found let go, so the ended quests' rows are held only
    // while a search shows them.
    function searchRests() {
        ready.ended();
    }

    Connections {
        target: provider.launcher

        // Closing lets go of what was found.
        function onOpenChanged() {
            if (provider.launcher.open)
                return;
            provider.searchRests();
            for (const id of Object.keys(titled)) {
                if (titled[id] === "")
                    delete titled[id];
            }
        }
    }

    onLauncherFollowed: {
        if (provider.launcherOpen)
            provider.feltOpening(() => Sessions.lookAround());
    }

    Component.onCompleted: Sessions.lookAround()
}
