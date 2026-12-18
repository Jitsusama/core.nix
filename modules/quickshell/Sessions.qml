pragma Singleton
// pi's sessions, for the launcher's Agents and the pi piece: every pi
// running, the one whose window was used last first, with its quest's whole
// title, and whether it's working or wants Joel, as each says; and a
// notice once for each want, withdrawn when the want ends.
//
// A session is what its own record says: the file each keeps in the mesh's
// presence folder while it runs. The machine's mycelium node passes each
// record on, and says the moment a session starts, changes or ends, from
// its process rather than a clock (Jitsusama/mycelium), so the sessions
// are the node's, and nothing else: the shell reads no presence file and
// looks at no process. While the node doesn't answer, what it last said
// stays. Nothing is read from a window's title, which a
// program can set, a terminal can cut short and two sessions can share
// (Joel, 2026-10-27: "we should have a better system for agent session
// awareness that isn't so fragile"). Each reader here goes through
// `running` and the functions beside it, so neither way shows past them.
//
// A session's window is the one niri lists by the app id it was opened
// with, which the node's record says with the window (`window.app_id`,
// told it by whoever opened the window), or for a window opened without
// one, through the kitty its record names (`terminal`, or the kitty its
// process was started in), which says which of its windows the session is
// in, while niri lists kitty's windows by its process (windowOf). niri's
// windows come ready from the windows daemon (modules/windows), so a
// retitle, or the keys moving, makes no list here again. Its
// quest's whole title and its folder are as its
// record says them (`questInfo` and `cwd`, which the harness publishes),
// or for a record from before it did, as its window's label cuts them;
// no README is read for them. Nothing is asked of pi;
// For You and the margin say a want, and one stopped on Joel's keys
// sounds and is noticed (onStoppedChanged).
import Quickshell
import Quickshell.Io
import QtQuick
import "PiSource.js" as Pi
import "GivingBack.js" as GivingBack
import "HeardOf.js" as HeardOf
import "Hearing.js" as Hearing
import "HeldListing.js" as HeldListing
import "Kept.js" as Kept
import "Ostioles.js" as Ostioles
import "Places.js" as Places
import "Rehearsals.js" as Rehearsals
import "Reopening.js" as Reopening
import "Rides.js" as Rides
import "SessionLines.js" as SessionLines
import "SessionReturns.js" as SessionReturns
import "SessionWindows.js" as SessionWindows
import "SessionStarts.js" as SessionStarts
import "StartHolder.js" as StartHolder
import "StartRealm.js" as StartRealm
import "Viewers.js" as Viewers
import "Waiting.js" as Waiting
import "WantMoves.js" as WantMoves
import "WantRaisings.js" as WantRaisings
import "WantTurns.js" as WantTurns
import "WantsCleared.js" as WantsCleared
import "WantsLeft.js" as WantsLeft
import "WantsSaved.js" as WantsSaved
import "launcher/Order.js" as Order
import "launcher/Shows.js" as Shows

Singleton {
    id: root

    // Where the harness keeps its state, by the XDG base directories, as it
    // finds them.
    readonly property string home: Quickshell.env("HOME")
    readonly property string state: `${Quickshell.env("XDG_STATE_HOME") || `${home}/.local/state`}/pi/agentic-harness.pi`

    // Each session running: its window or null, its address, its quest's
    // title and its folder as its record says them (named()), its record,
    // its record, the kitty window it runs in or null, the id its holder
    // keeps it by or null, the machine it runs on and whether that's this
    // one, the words that attach it from here or null, whether its
    // machine can be reached, and when it last changed. In inUse's order
    // as it stood when they were last made, which the focus moving doesn't
    // make again (SessionWindows.js), so what shows them in that order, or
    // picks one by it, asks inUse itself. Made in the node's telling of a
    // session's line, it says what it took by name as an opening listens
    // (Hearing.reader), as `wanting` does: "sessions' telling" said every
    // reader of the lists together, 45 ms of one turn in his opening of
    // 18:13:12, 16 Dec 2026, and named none of them. Not made again as a
    // session turns between working and listening: its row is handed its
    // presence in place (stir), so a remote one's place here by when it
    // changed is as of the last change that made them.
    readonly property var running: Hearing.reader("sessions' rows after", () => {
        const windows = niriWindows;
        return inUse(live.map(record => shown(record, windows.pids, windows.opened)));
    })
    // Sessions in the order they're shown and picked in: this machine's
    // first, the one whose window was used last first, then those with
    // none; then those elsewhere, the one that changed last first, which
    // is when what the shell reads of it last moved, as it turned between
    // working and listening, not its last step (PiSource.js's movesRead).
    // When a
    // window was used is read from the daemon's record as it is now, which
    // the daemon changes in place, so nothing reading this is made again
    // as the focus moves (Y2YBTS, 2026-11-10 [dda1b827]).
    function inUse(sessions) {
        const when = window => window ? windowsDaemon.held[window.key]?.order ?? window.order ?? 0
            : 0;
        return sessions.slice().sort((a, b) => Number(b.here) - Number(a.here)
            || (a.here ? when(b.window) - when(a.window) : b.changed - a.changed));
    }
    // Each session parked here (the harness's park-workflow): ended while
    // idle to give back its memory, until its holder starts it again in
    // its window, for a message that gives it a turn or a key typed there.
    // Shown as each running one is, in the window its holder keeps where
    // the node knows it, though its process has gone; in the order the
    // records are. Never among `running`, so nothing counts it as
    // running or starts another session in its place.
    readonly property var parked: resting.map(record => shown(record, {}))
    // Each session here that ended this boot and isn't parked, closed or
    // gone with its process, the one that ended last first, by id when
    // two ended at once: shown as each parked one is, with `id`, its
    // `quest` where it had one, and `ended`, when the node last heard of
    // it, in milliseconds, kept a number since the node gives one and each
    // opening reads it: writing it out as a time only for Agents' Recent
    // to read it back at every change cost a date's sums twice a session
    // (2026-11-10). What a closed session's record can't tell, as
    // when it was lost or whether it was carried, isn't said. Agents'
    // Recent reads it beside toReopen, the last boot's.
    readonly property var closed: ending.map(record => Object.assign(shown(record, {}), {
        id: String(record.presence.session ?? record.file),
        quest: record.presence.questInfo?.id ?? record.presence.quest ?? null,
        ended: record.changed
    })).sort((one, other) => other.ended - one.ended || one.id.localeCompare(other.id))

    // A session as `running` lists it, from its record, with niri's windows
    // by app id when they're at hand (windowOf).
    function shown(record, kitties, opened) {
        const presence = record.presence;
        const address = (presence.addresses ?? [])[0];
        const name = named(presence);
        // What its node says it is stuck on, only where its record says so
        // (PiSource.js's stuckSaid), as For You reads one standing not presenting,
        // and that it was started as a rehearsal, where it says that (rehearsalSaid).
        return Object.assign({
            window: windowOf(record, kitties, opened),
            address: address,
            title: name.title || address,
            folder: name.folder,
            presence: presence,
            kitty: record.kitty,
            held: record.held,
            machine: record.machine ?? machine,
            here: record.here ?? true,
            attach: record.attach ?? null,
            reachable: record.reachable ?? true,
            changed: record.changed ?? 0
        }, record.stuck ? { stuck: record.stuck } : {},
            record.rehearsal === true ? { rehearsal: true } : {});
    }

    // A session parked, by any address it goes by, or null.
    function parkedAs(address) {
        const upper = PiSource.capitals(address);
        return upper === "" ? null : parked.find(one => (one.presence?.addresses
            ?? [one.address]).some(each => PiSource.capitals(each) === upper)) ?? null;
    }
    // Made again as a session turns between working and listening too (`stirs`), which
    // makes no other reader of the lists again.
    readonly property int working: {
        void stirs;
        return running.filter(session => session.presence.busy).length;
    }
    // How many of the node's changes moved only whether sessions work and what moves as
    // they do (relive's stirring), each laid on the lists in place.
    property int stirs: 0
    // Those waiting on Joel, as each says while it does: { kind, since,
    // said }, kind a question, an approval, blocked or an action, and only
    // while it's truly his (Waiting.js): an action while its quest has
    // something he can do now, and a question whoever carries its
    // session. The oldest first, those asking at once by
    // address (Waiting.js's askedBefore). One parked still wants him:
    // its presence keeps its want while its process gives back its memory
    // (the harness's peer.ts), so it waits in For You until he answers.
    // One Joel put off (`putOff`) waits on him again only once its
    // session asks something else (putOffWant). One he can't
    // act on from here (reachable) waits on nobody here: For You, the
    // tray and the margin's pi read this list, and the bell (`stopped`)
    // asks the same. One whose machine's link is being made again keeps
    // its place here for a minute (notReached), though it rings nothing.
    // One whose ask he answered waits on him no more from his answer, though
    // its presence asks until its session reads that (answerHeld).
    readonly property var wanting: Hearing.reader("sessions' wanting after",
        () => running.concat(parked)
            .filter(session => asks(session) && (reachable(session) || notReached(session) > 0)
                && !putOff[String(session.address).toUpperCase()] && !answerHeld(session))
            .sort(Waiting.askedBefore))
    // The asks he answered whole that the agents daemon keeps his answer to, owed their
    // session or taken for it (modules/agents's wants/kept/answer_held.rs): each ask's
    // start by its session's address in capitals, as the daemon says them under a kind
    // of their own, `answer-held`. It serves no want of such an ask, so nothing draws or rings
    // for one; a presence says its ask on all the same until its session reads the
    // answer, seconds for most and minutes for one compacting. It says so too of an ask
    // he answered in reach, whose answer went to its session at once and is kept by
    // nobody, until that session has said it took the answer and a presence of its
    // written after that is heard: that ask's want is served on.
    readonly property var answersHeld: {
        void heldWatch.revision;
        const by = {};
        for (const one of Object.values(heldWatch.held)) {
            if (one.kind !== "answer-held")
                continue;
            const address = String(one.address).toUpperCase();
            by[address] = (by[address] ?? []).concat([String(one.since ?? "")]);
        }
        return by;
    }
    // Whether a session's ask is one of those: the daemon names its address and the very
    // start its presence asks by. Such a session is left out of those wanting him, so of
    // every count, row and mark made of them, from his answer until its session takes
    // it: read from its presence alone, one he answered while its machine was out of
    // reach stood among them again for 4.4 s as its node came back (his laptop,
    // 2026-12-18). Held to the daemon's word and the start, it is never left out for
    // good: an ask raised since shows at once, as does one whose answer the daemon let
    // go, and one the daemon says nothing of is never left out.
    function answerHeld(session) {
        const since = session?.presence?.wants?.since;
        return typeof since === "string" && since !== ""
            && (answersHeld[String(session.address ?? "").toUpperCase()] ?? []).includes(since);
    }
    // Read by its case, which tells an ask held as the daemon does.
    readonly property alias heldKind: heldWatch
    // Watched alone: a daemon refuses whole a watch naming a kind it doesn't know, so
    // named among the wants' kinds this one would take the bell and what is to reopen
    // with it before a daemon from before the record, as after a revert of the
    // daemon's half. Apart, such a daemon refuses this watch and nothing else, no ask
    // is left out, and the journal says so once a watch.
    Daemon {
        id: heldWatch

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        kind: ["answer-held"]
        watching: ({ place: "agents" })
        answersWhole: true
        onTold: answer => {
            const line = WantTurns.answersHeldUnwatched(answer, root.wordsShown);
            if (line !== "")
                console.info(line);
        }
    }
    // For how many seconds, in tens, the want of a session that asks him has kept its place
    // with its machine out of reach (Rides.js's ridesOut says from when), or 0: a redial marks
    // every session on its machine out of reach for some seconds, in which TCX6YP's row left
    // For You and came back (K205V7, 2026-12-12 00:45:59Z). One whose want only shows him
    // something rides nothing, being listed out of reach however long (shownBeyondReach).
    function notReached(session) {
        if (session?.reachable !== false || Shows.only(session.presence?.wants))
            return 0;
        const address = String(session.address ?? "");
        // Weighed at the clock as it reads each time, so nothing rides by an instant read
        // long ago; `redialNow` is read so each list is weighed again as it turns.
        const now = redialNow > 0 ? redialClock() : 0;
        return Rides.ridesOut(session, wants[address.toUpperCase()]?.answers ?? null,
            now, earlierOf(address));
    }
    // The words that joined each session elsewhere while its machine was in reach, by its
    // address (Rides.js's joinedStill), since the node says none once no link reaches it:
    // what a want riding a redial is judged to have been his to act on by; and until when
    // each was last known in reach (reachedStill), which says how much of the time its node
    // put away as out of reach it was in reach for. Kept as the records come (relive) and
    // as the node falls silent (reachedUntilNow), in memory alone, so a shell started
    // mid-redial keeps none.
    readonly property var joinedBy: ({ held: {}, reached: {} })
    // Says every session elsewhere held in reach was known so until this instant. Run as
    // the node stops answering: it tells a mark as it lays one, so what it last said still
    // held then, though the records may have come long before. The node tells the shell
    // only what moves a session's digest (PiSource.qml), which in a minute of his on
    // 2026-11-11 nothing did, and a ride is judged by the last minute before a node stopped.
    function reachedUntilNow() {
        joinedBy.reached = Rides.reachedStill(joinedBy.reached, live.concat(resting),
            redialClock());
    }
    Connections {
        target: PiSource.node
        function onStateChanged() {
            if (PiSource.node.state === "not answering")
                root.reachedUntilNow();
        }
    }
    // What was kept of the session at `address` from while its machine was in reach.
    function earlierOf(address) {
        return { joined: joinedBy.held[address] ?? null, reached: joinedBy.reached[address] };
    }
    // When those riding a redial were last told to be weighed again: as the records come
    // with a mark laid or lifted, before the lists are made from them (relive), and every
    // ten seconds while one rides, so the list lets one go when its minute is over though
    // nothing else of it moved. Each is weighed at the clock itself (notReached), so a
    // want that comes to ask between two turns is never weighed at the earlier one. Only
    // one out of reach reads it, so a session's every move makes nothing again by it. None
    // until a mark is first heard, at which nothing rides.
    property real redialNow: 0
    // The time a ride is weighed at: now, but for a case that says its own.
    property var redialClock: () => Date.now()
    function redialTick() {
        redialNow = redialClock();
    }
    // Each record marked out of reach with its mark, as last heard (relive).
    property string redialMarks: ""
    readonly property bool riding: riddenBeside !== "" || running.concat(parked)
        .some(session => asks(session) && notReached(session) > 0)
    Timer {
        interval: 10000
        repeat: true
        running: root.riding
        onTriggered: root.redialTick()
    }
    // Those riding a redial, by address, said to the journal as each begins to and as each
    // no longer does, back in reach or its minute over, so a redial under a minute, which
    // leaves nobody off what waits on him, still leaves its lines.
    readonly property string ridden: wanting.filter(session => session.reachable === false)
        .map(session => String(session.address)).sort().join(" ")
    property string riddenSaid: ""
    onRiddenChanged: {
        const { left, back } = Waiting.moved(riddenSaid, ridden);
        riddenSaid = ridden;
        for (const line of SessionLines.keptThrough(left, wordsShown))
            console.info(line);
        for (const line of SessionLines.keptNoLonger(back, wordsShown))
            console.info(line);
    }
    // Those of them that need him: all but one whose want only shows him
    // something (launcher/Shows.js), a look to read, which For You
    // lists among his looks from `wanting`. The margin's pi and the marks
    // on windows read this, so a thing to read marks nothing as waiting.
    readonly property var needing: wanting
        .filter(session => !Shows.only(session.presence?.wants))
    // Those `wanting` leaves off only for their machine being out of reach
    // whose want only shows him something: a look to read is his until he
    // opens it or puts its want off, and asks nothing he could be kept
    // from giving, so For You lists it still, said out of reach
    // (Now.qml's wantLooks), in its own order, so these are in none.
    // His laptop fell from wire to wifi, the rooms were out of reach for
    // five minutes, and both his looks to read left For You and came back
    // with them (WCJQSG [76aa7c05], 2026-12-09). Nothing else reads these:
    // they wait on nobody, ring nothing and mark no window.
    // One he has seen, the daemon keeping that for its session, is listed no more.
    readonly property var shownBeyondReach: running.concat(parked)
        .filter(session => session.reachable === false && asks(session)
            && Shows.only(session.presence?.wants)
            && !putOff[String(session.address).toUpperCase()] && !answerHeld(session))
    // The windows of those that need Joel, as one string, so a session's
    // other changes (working or not, its step) leave it the same and don't
    // remake the windows that read it.
    readonly property string waitingWindows: needing
        .filter(session => session.window)
        .map(session => session.window.id).join(" ")

    // How long a pi may take to start, which the launcher waits for on a
    // row it shows as a wake or a start will leave it, before putting it
    // back: pi loads its extensions and its whole log before it says it's
    // up, far slower than a daemon's answer.
    readonly property int startsWithin: 30000

    // Starts a session on a quest, in `folder`, as the harness's own spawn
    // does: in the kitty that holds the sessions, through a login shell,
    // so the session has the account's whole environment, with the quest
    // loaded as it starts. Quests, a closed orchestrator and Agents' Start
    // a Session all start one this way, so a session started anywhere is the
    // same.
    // pi run without a login shell can't reach its model, and exits at
    // once, so a window started that way blinked and went (Joel,
    // 2026-10-28).
    // Where the harness's config says sessions Joel starts run in one of
    // pi's hosts (5KBYD7's start hosted, harness #1434), its decider is
    // asked first, and one it hosts opens only a viewer (startAsked),
    // titled by the quest's name, `title`, where the launcher knows it,
    // since Joel never sees its id.
    // Else, where what the launcher begins is shown in an ostiole
    // (showsHeld), it is begun with no window and shown in an ostiole he
    // has once its pi says it runs, as a row's Reopen is (begunHeld): he
    // asked that the launcher "bring things up in ostiole instead of a
    // new pi window" (Joel, 2026-12-14). With no folder named it begins
    // in his home, where kitty opened one given none. `press` is what the
    // row his Return took showed, as the launcher hands a row it runs
    // (launcher/OnceGone.js's press), by which the start says he chose
    // its realm where two or more are linked (chose); a start no row was
    // pressed for is given none.
    // A start on a quest asks the decider first whatever the config says
    // (startAsked), since a session may hold that quest already, here or
    // on another machine: then that one is gone to, woken first where
    // it is parked, and none is started (holderGoneTo). Joel, 17 Dec
    // 2026: "No session is started onto a hypha another live session
    // extends, except to take that session's place". It costs a start
    // the half second the decider takes to answer, which a start on no
    // quest, asking nothing, still doesn't pay.
    function start(quest, folder, title, press) {
        root.begin(quest, folder, title, root.chose(press));
    }
    // The same for one begun in a resume's place, whose file is gone,
    // which says nothing of its realm: `chose` is what the pi it begins
    // is left to say of it, his start's own (chose) or none.
    function begin(quest, folder, title, chose) {
        // Said by its quest's name as the launcher gave it, else by
        // its folder's, since one on no quest has no other. The press
        // is read here, as he makes it, since the decider's answer
        // comes between it and the start and his keys may move
        // meanwhile.
        const said = { address: quest, machine: "", name: String(title ?? "")
            || (quest ? "" : String(folder || home).split("/").pop()) };
        const what = quest ? `on ${quest}` : `in ${folder || home}`;
        const press = root.pressSaid("his start of a session", what, said);
        if (startsHosted || quest !== "") {
            root.asksStart({ quest, folder, title: String(title ?? ""), chose, press });
            return;
        }
        root.begunHere(quest, folder, chose, press);
    }
    // What asks the decider of a start, given what startAsked takes, and
    // of who holds a quest alone, given the quest and what starts it
    // where nobody does (holderAsked): each a process of its own, off
    // the shell's thread, so the frame of his Return never waits on it.
    // Named apart, as asksNode is, so a case of what a start does once
    // the decider has left it stands in one that answers as it is asked.
    property var asksStart: asked => startAsked.createObject(root, asked)
    property var asksHolder: (quest, none) => holderAsked.createObject(root, { quest, none })
    // A start nothing holds back and no host takes, begun here: with no
    // window where what the launcher begins is shown in an ostiole
    // (showsHeld), by the press begin read, else in its own window.
    function begunHere(quest, folder, chose, press) {
        if (root.showsHeld()) {
            root.begunHeld({ quest, cwd: folder || home, chosen: chose.length > 0 }, press,
                "", () => root.startWindow(quest, folder, chose));
            return;
        }
        startWindow(quest, folder, chose);
    }
    // A start on `quest` that the decider answered by naming the session
    // holding it (`held`, StartHolder.js's said) starts none: the
    // row of that session is gone to as any Go To's is, one parked woken
    // first (wakeToGo), so his Return on a hypha a session holds ends
    // in that session. One the decider names that no row here is, as a
    // presence the node hasn't told the shell of yet, starts none
    // either, since a second session on its hypha is what he forbade:
    // it is said at the launcher's foot by `footed`, as unhosted takes
    // a session, with the machine the decider said it is on where it
    // said one, and whether it went is answered.
    function holderGoneTo(quest, held, footed) {
        const found = StartHolder.among(root.running, root.parked, held);
        const id = Viewers.idSaid(quest, wordsShown);
        if (found === null) {
            console.info(`sessions: started none on ${id}: the harness says a session holds `
                + "it, and none listed here is that one: "
                + Viewers.wordsSaid([held.address, held.machine, held.id]
                    .filter(word => word !== "").join(" "), wordsShown));
            Report.say(`started none on ${quest}, which a session not listed here holds`);
            root.unhosted(Object.assign({}, footed, { machine: held.machine }),
                held.machine !== "" ? "holderUnlisted" : "holderUnplaced");
            return false;
        }
        const address = PiSource.capitals(found.session.address);
        console.info(`sessions: started none on ${id}: ${address} holds it, `
            + (found.resting !== null ? "parked, so it is woken and gone to"
                : "so it is gone to"));
        Report.say(`went to ${address}, which holds ${quest}, and started none`);
        return found.resting !== null ? root.wakeToGo(found.resting, found.resting)
            : root.goTo(found.session);
    }
    // Whether what the launcher begins is begun with no window of its own
    // and shown in an ostiole: where sessions are held, so one begun so
    // lives on with no window, and an Ostiole is installed to show it.
    // A switch kept this road shut while three faults of it stood (a
    // council, 2026-12-15): a start whose pi never runs says so now
    // (startsLooked), a second press of one that is due begins nothing
    // (begunHeld), and one shown is raised over no key or pointer of his
    // that came since the press, in whatever window (rowShown).
    function showsHeld() {
        return holds && portalRuns().length > 0;
    }
    // Whether a key or the pointer of his has come since the last second
    // with none, which shell.qml binds from Still.qml's word of it, and
    // when each such stretch began and ended (Ostioles.touched): what one
    // shown is held against, so nothing is raised over him where either
    // came since his press (Ostioles.touchedSince).
    property bool keysInUse: false
    property var keysTouch: ({ inUse: false, came: 0, went: 0 })
    onKeysInUseChanged: root.keysTouch = Ostioles.touched(root.keysTouch, keysInUse, Date.now())
    // Begins a session afresh with no window, under an id minted here as
    // the harness mints one, since its ostiole is found by that id once
    // its pi says it runs (rowReopened): `one` says its folder, and the
    // quest it loads and whether it orchestrates it where it has one;
    // `press` is his press as pressSaid made it, and `told` its first
    // prompt where it has one. Nothing shows of one begun so until its
    // pi runs, so each end of the press is said at the launcher's foot,
    // by the name the press gives it (a council, 2026-12-15): that it
    // was begun, as it is; that it isn't shown yet, where its pi hasn't
    // said it runs within the time a start is given (startsLooked);
    // and that it never was, as it is let go (rowsUnshown). A press of
    // the same start while one is due begins nothing, said, since with
    // no window to tell him the first took, a second Return began a
    // second session beside it. Once the first is said not shown yet it
    // has had a start's time, and a press then may begin another: a pi
    // that died unseen left every press of that start refused for five
    // minutes (a council, 2026-12-15). But a pi slow to load is not
    // one that died, and begun again at every such press it ended as
    // two sessions on the one quest, so what is held here is listed
    // first: while a hold still runs the first, nothing is begun, said;
    // with none, another is, and the first is let go (passedOver). A
    // listing with no answer tells neither, nor does one that failed,
    // which lists none as one where nothing is held does
    // (HeldListing.unlisted), so nothing is begun. Nor
    // is anything begun while the first's own begin is out: a hold is
    // listed only once its node has begun it, and a start's ask may
    // be out, or ended unanswered and waited on for its node's minute
    // (ownedUnless), well past a start's time. Read as held no more,
    // another was begun beside a first that was begun later too (a
    // council, 2026-12-15); it is listed once its begin has landed
    // (beginLanded). And a listing's answer is for the first as it
    // stood when asked, which it may stand as no more: come to run
    // meanwhile, shown or let go as late (rowsShown), that one is
    // the press's answer and nothing more is begun; another begun
    // since by a later press, this press is judged anew, beside
    // that one; let go, the listing judges it as
    // it would have, so a press the foot answered with start it again
    // begins it where nothing holds it. Where
    // the machine's pi can't be run, or the folder is gone, nothing
    // begun with no window would ever show, so it opens its window as
    // it did (`windowed`), the journal saying why.
    function begunHeld(one, press, told, windowed) {
        if (root.piRuns === false) {
            console.warn(`sessions: opened a window of its own for ${press.act}: the machine's `
                + "pi can't be run, so one begun with no window would never show");
            windowed();
            return;
        }
        const first = root.startsDue[press.key];
        const begins = { one, told, windowed };
        if (first === undefined) {
            root.begunFresh(begins, press, "");
            return;
        }
        const due = root.rowsDue[first.id];
        if (due?.unseen !== true || first.looked === true) {
            console.info(`sessions: began none for ${press.act}: the same was begun a moment `
                + "ago and isn't shown yet");
            root.unhosted(press.said, "heldAlready");
            return;
        }
        if (due.landed !== true) {
            console.info(`sessions: began none for ${press.act}: the one begun before is being `
                + "begun still, no hold of it to list yet: "
                + Viewers.idSaid(first.id, wordsShown));
            root.unhosted(press.said, "heldAlready");
            return;
        }
        // Marked in place, as a press is (pressBegan): a press that
        // comes while what is held is listed begins nothing either.
        first.looked = true;
        root.nodeAsked(SessionStarts.holdsAsked(realm), (listed, ended) => {
            first.looked = false;
            if (root.startsDue[press.key] !== undefined && root.startsDue[press.key] !== first) {
                root.begunHeld(one, press, told, windowed);
                return;
            }
            if (root.rowsDue[first.id] === undefined && root.foundRunning(first.id)) {
                console.info(`sessions: began none for ${press.act}: the one begun before came `
                    + "to run while what is held here was listed: "
                    + Viewers.idSaid(first.id, wordsShown));
                return;
            }
            const holding = SessionStarts.holdResuming(listed, first.id, root.seatedHere());
            const unread = HeldListing.unlisted(listed, ended);
            if (unread === "" && !root.holdResumes(holding)) {
                root.begunFresh(begins, press, first.id);
                return;
            }
            console.info(`sessions: began none for ${press.act}: the one begun before `
                + (root.holdResumes(holding)
                    ? `is held still, as ${root.holdSaid(holding)}, its pi yet to say it runs`
                    : `may be held still, ${unread}`)
                + `: ${Viewers.idSaid(first.id, wordsShown)}`);
            root.unhosted(press.said, "heldAlready");
        });
    }
    // Begins what `begins` says (begunHeld's `one`, `told` and
    // `windowed`) under an id minted here, its folder looked for first.
    // `passed` is the id of one begun before by the same start that
    // nothing holds any more, "" where there is none: it is let go once
    // this one's folder is found, so a start whose folder went since
    // lets nothing go.
    function begunFresh(begins, press, passed) {
        const id = Places.freshId(Date.now(), Math.random);
        root.startsDue = Places.byName(root.startsDue, { [press.key]: { id, begun: false } });
        root.lookFor([begins.one.cwd], there => {
            if (!there[0]) {
                root.startsDue = Reopening.without(root.startsDue, [press.key]);
                console.warn(`sessions: opened a window of its own for ${press.act}: its `
                    + "folder is gone, so one begun with no window would never show");
                begins.windowed();
                return;
            }
            if (passed !== "")
                root.passedOver(passed, press);
            root.startsDue = Places.byName(root.startsDue, { [press.key]: { id, begun: true } });
            root.rowReopened(Object.assign({ id, fresh: true }, begins.one), press, begins.told);
            root.unhosted(press.said, "heldBegun");
        });
    }
    // Lets go of the start `id`, which nothing holds any more, as
    // another is begun in its place by `press`: left due, the foot said
    // at five minutes that it never came up, under the name of the one
    // that did (a council, 2026-12-15). Said to the journal alone,
    // since the foot's line for this press is the one begun.
    function passedOver(id, press) {
        root.rowsDue = Reopening.without(root.rowsDue, [id]);
        console.info(`sessions: began another for ${press.act}, the one begun before being `
            + `held no more, and let that one go: ${Viewers.idSaid(id, wordsShown)}`);
    }
    // Keeps on a start's press the hold its node answered the start
    // with, so one that says the start's id is taken for it only where
    // it sits in that hold (pressBegan). Marked in place, as a press's
    // other marks are. A start its node began none of, begun by a
    // holder of the shell's own, keeps none.
    function startHeld(id, hold) {
        const press = root.rowsDue[id];
        if (hold !== "" && press?.said !== undefined)
            press.hold = hold;
    }
    // Marks the begin of the start `id` as landed: its node answered
    // the start, or a holder of the shell's own begins it, its node
    // having begun none. From then a hold of it can be listed, and a
    // press of the same start is judged by that listing (begunHeld).
    // Marked in place, as a press's other marks are.
    function beginLanded(id) {
        const press = root.rowsDue[id];
        if (press?.said !== undefined)
            press.landed = true;
    }
    // Each start begun with no window that is due an ostiole still, by
    // what it starts (pressSaid's key), to the id minted for it and
    // whether it was begun yet, its folder looked for first: a press of
    // the same while it stands begins nothing (begunHeld), nor does one
    // that comes while what is held is listed for it (`looked`). It goes
    // as its session is due no more, shown or let go (startsLooked).
    property var startsDue: Places.byName()
    // A press of his that starts a session afresh, as pressOf reads it,
    // with what it starts (`key`: its quest, else its words and folder)
    // and what the launcher's foot says it by (`said`, as unhosted takes
    // a session).
    function pressSaid(act, key, said) {
        return Object.assign(root.pressOf(act), { key, said });
    }
    // A press of his that begins a session with no window, as it is made:
    // which it was (`act`, as the journal names it), when, and where his
    // keys were. Read at the press and carried to where the session is
    // begun, since a look for its folder comes between and his keys may
    // move meanwhile (a council, 2026-12-15).
    function pressOf(act) {
        return { act, at: Date.now(), from: root.keysAt() };
    }
    // The pi every session started on this machine runs, as a shell's
    // word (SessionStarts.js's program): the one its account names, which
    // the shell's unit says in MACHINES_PI, so no start of the shell's
    // runs whichever `pi` a folder's PATH leads with.
    property string machinesPi: Quickshell.env("MACHINES_PI") || ""
    readonly property string piWord: SessionStarts.program(machinesPi)
    // Said as the shell starts, so its journal tells which pi its sessions
    // run: a shell its unit didn't start hears no path, and would start
    // pi by name with nothing said. A path named is tried once then, since
    // one a switch or a collection took fails every start with a window
    // that opens and goes, and nothing else said: whether it can be run,
    // null until tried or where none is named.
    property var piRuns: null
    Component.onCompleted: {
        console.info(SessionStarts.said(machinesPi, null));
        piTried.running = machinesPi !== "";
    }
    Process {
        id: piTried
        command: SessionStarts.trying(root.machinesPi)
        onExited: code => {
            root.piRuns = code === 0;
            if (!root.piRuns)
                console.warn(SessionStarts.said(root.machinesPi, false));
        }
    }
    function startWindow(quest, folder, chose) {
        root.inSessions("pi-session", ["--directory", folder,
            "env", `QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`].concat(chose,
            ["zsh", "-lic", held(piWord)]));
        Report.say(`started a session on ${quest}`);
    }

    // Starts a session told `words` as it opens, as Google's sign-in is
    // "/google-auth", Slack's "/slack-auth" and Ask's carried question its
    // own, in `folder`, through a login shell for the same reason. Each
    // runs the machine's pi unless told a `program` of its own, one said
    // empty being none. The words go as the shell's $0, so nothing in
    // them is read as the shell's own. One that runs the machine's pi is
    // begun with no window and shown in an ostiole where a start is
    // (showsHeld); a program of its own can't be begun under an id
    // minted here, so it opens its window as before. `press` is what the
    // row pressed for it showed, as a start's is (start).
    function tell(words, folder, program, press) {
        // Only the machine's pi reads the word that he chose its realm.
        const chose = program ? [] : root.chose(press);
        const chosen = chose.length === 0 ? [] : ["env"].concat(chose);
        const windowed = () => root.inSessions("pi-session", ["--directory", folder].concat(chosen,
            ["zsh", "-lic", held(`${program || piWord} -- "$0"`), words]));
        if (program || !root.showsHeld()) {
            windowed();
            return;
        }
        // Said by how his words begin, since a session not yet begun has
        // no name but them.
        const said = { address: "", machine: "",
            name: Viewers.asText(words).split("\n")[0].slice(0, root.wordsSaid) };
        root.begunHeld({ cwd: folder, chosen: chose.length > 0 },
            root.pressSaid("his words to a new session",
            `told ${words} in ${folder}`, said), words, windowed);
    }
    // How many letters of his words the foot says a session told them by.
    readonly property int wordsSaid: 24

    // Opens a window of the sessions' own kitty, running `rest`, and
    // answers the app id it opens with: `kind` and a number of its own,
    // pi-spawned for one another session started, which niri opens
    // without the focus (modules/niri/config.kdl), and pi-session for the
    // rest (Niri.qml's heard). Its process is told the same app id, in
    // MYCELIUM_APP_ID, so a session held in it says it with its window,
    // and its record names that window as niri lists it (windowOf):
    // one kitty draws every window opened here, so its own ids mean
    // nothing to niri, and ranking its windows against niri's by order
    // went wrong as windows came and went. One opened `into` a workspace
    // and column ({ workspace, column }) has niri told to open it there.
    // Every window of that kitty opens here, so how it's started is said
    // once. It starts in agents.slice (modules/slices), weighed beside
    // Joel's programs rather than among them; kitty puts each window's
    // scope in the slice it runs in, so every session goes with it. One
    // opened aside, or where it goes, goes without the activation token
    // niri hands what it spawns, which kitty would spend on taking the
    // focus once its window shows. One Go To opens `focused` is focused by
    // the shell itself once niri lists it (focusOpened), since taking Joel
    // to it is what he asked, and the token can't take him: the kitty that
    // draws the window was started long before, by its unit, and the token
    // stays with the client asking it, so the window opened where it was
    // told, unfocused (Joel, 2026-11-18 10:44: "it isn't coming to the
    // forefront").
    // They're numbered on from the moment this shell started, in
    // milliseconds, not from nought: a shell started again, as every switch
    // does, would otherwise name its first window as one still open from
    // before, and windowOf would take either for the other. No shell opens
    // a window a millisecond, so a later start counts past every number an
    // earlier one gave.
    readonly property real startedAt: Date.now()
    property real openings: startedAt
    // How a window is asked of that kitty: over its own socket, or the old
    // way only while the unit's own process is a kitty from before it
    // listened, as the script beside this file says, where it's linted and
    // run by a case of its own (the-sessions-kitty-is-asked-only-its-own-way).
    readonly property string opening: String(Qt.resolvedUrl("opens-in-sessions.sh"))
        .replace(/^file:\/\//, "")
    // What a join's words are run under, so the shell hears how they ended
    // (joinEnded), as the script beside this file says.
    readonly property string joinEnds: String(Qt.resolvedUrl("join-ends.sh"))
        .replace(/^file:\/\//, "")
    // The window the last Go To opened focused, until niri lists it: its
    // app id, when it was asked, and where his keys were then (keysAt).
    // Only the last, so a later Go To takes the place of an earlier one
    // still opening, which then opens where it was told and no more.
    property var goingTo: null
    // How long a Go To's window may take to list and still be focused:
    // long enough for the sessions kitty to start again under it, since
    // a Joel who moves the focus himself meanwhile stops it anyway. Cases
    // shorten it to see one too late.
    property int goToPatience: 30000
    // How many times a surface of the shell's own that takes his keys,
    // the launcher's card, the talk line, a question of polkit's or the
    // askpass's, or the region picker, has taken them since the shell
    // began, and those up now, each by its name with which take was
    // its, the newest last: told by the surface as it takes them and as
    // it gives them back. A count and a level can't say which take is
    // up still, so a launcher come and gone while the talk line stayed
    // up read as one taken since. niri says the same of a layer with
    // the keys and of an empty workspace, so a guard on his focus reads
    // these beside what niri says.
    property int layersTaken: 0
    property var layersUp: []
    function layerTook(whose) {
        layersTaken += 1;
        layersUp = layersUp.filter(one => one.whose !== whose)
            .concat([{ whose, take: layersTaken }]);
    }
    function layerLeft(whose) {
        layersUp = layersUp.filter(one => one.whose !== whose);
    }
    // The layer of the shell's own that holds his keys now, by the name
    // it took them under, the newest where one took them over another,
    // or "" while none is up. While one is, no window shows a session
    // to him (focusShows). A layer of another program's is not known
    // here: niri says of one only that no window has the keys, as it
    // says of its own overview, and names none.
    readonly property string keysLayer: layersUp.length > 0
        ? layersUp[layersUp.length - 1].whose : ""
    // The last layer giving his keys back puts the window beneath in
    // front of him again, which is a look at what rang there.
    onKeysLayerChanged: broughtTo()
    // An end of a Go To, said to a test that waits on it (Report) and told
    // to the journal whatever the reports option: on a person's own machine
    // the reports are off, and a press that raised an ostiole, opened one
    // or left a window where it stood said nothing there of how it ended
    // (2026-12-15). One string for both, so the two can't drift: the
    // journal's line opens with Go To where the words don't.
    function goToEnded(words) {
        Report.say(words);
        console.info(`sessions: ${words.startsWith("Go To") ? words : `Go To ${words}`}`);
    }
    // Focuses the window Go To opened once niri lists it, unless the focus
    // has moved since he asked, as when he went on to other work himself,
    // or it came too late, either of which leaves it where it opened, said.
    function focusOpened(window) {
        const going = goingTo;
        if (going === null || window.opened !== going.app || !drawnHere(window))
            return;
        goingTo = null;
        const waited = Date.now() - going.at;
        if (root.keysWent(going.from))
            goToEnded(`Go To's window ${window.id} left where it opened: the focus moved`);
        else if (waited >= goToPatience)
            goToEnded(`Go To's window ${window.id} left where it opened: it took ${waited} ms`);
        else
            Niri.act({ FocusWindow: { id: window.id } });
    }
    function inSessions(kind, rest, into, named) {
        openings++;
        const classed = named ?? `${kind}.${openings}`;
        const placed = into !== null && into !== undefined;
        if (placed) {
            const asked = { app_id: classed, reference: { Id: into.workspace } };
            if (into.column !== null)
                asked.column = into.column;
            Niri.act({ OpenNextWindowOn: asked });
            if (into.focused === true)
                goingTo = { app: classed, at: Date.now(), from: root.keysAt() };
        }
        const untold = kind === "pi-spawned" || (placed && into.focused !== true)
            ? ["env", "-u", "XDG_ACTIVATION_TOKEN", "-u", "DESKTOP_STARTUP_ID"] : [];
        Niri.spawn(untold.concat(["sh", opening,
            `${Quickshell.env("XDG_RUNTIME_DIR")}/pi-sessions/kitty.sock`, classed], rest));
        return classed;
    }

    // What a launcher start's login shell runs: `command`, kept by the
    // realm's mycelium holder, so closing its window leaves the session
    // running and Go To attaches it again; or run as it is on a machine in
    // no realm. Every start goes through here, so each is held the same.
    readonly property bool holds: /^[A-Za-z0-9._-]+$/.test(realm)
    // A realm file naming no realm, as a hand edit could leave it, starts
    // every session unheld, which is said as it's read rather than silently.
    onRealmChanged: {
        if (realm !== "" && !holds)
            console.log(SessionLines.realmUnnamed(realm, wordsShown));
    }
    // One run unheld isn't told its window's app id, which every program
    // it starts would inherit, as a session it spawns would, and say as
    // its own window's; the holder keeps it from its program likewise.
    function held(command) {
        return SessionStarts.kept(holds ? realm : "", command);
    }
    // How many realms this machine's account joins, as the shell's unit
    // says in REALMS_LINKED, and none where it says nothing.
    property int realmsLinked: Number(Quickshell.env("REALMS_LINKED")) || 0
    // What a start of his leaves on the pi it begins, where a realm holds
    // starts here and so the launcher names it in the start's own words:
    // the harness says the word in the session's presence (its
    // presence-realm.ts), and by it the realm's node shows that a
    // session on no hypha, or on one that names no realm, is the realm's
    // work, whose sends it refused till then (mycelium's chosen.rs). Only
    // where his press was a choice of that realm: with one linked it
    // could have meant no other, and with two or more a row that draws no
    // realm's name is no choice of one (2Y6FKC, 2026-12-17 [aed2007a]), so
    // there a start's row draws the realm it starts in, first in its note
    // (realmDrawn), and the word is left only where `press`, what the row
    // he pressed showed, says that realm was drawn: `among`, the realm
    // whose node is asked, or this machine's where none is named. And
    // only a start afresh that a press of his began says it: one
    // reopened, woken, resumed or handed over came to its realm by
    // another start, and on a machine in no realm the launcher names none.
    function chose(press, among) {
        return StartRealm.chose(holds ? realmsLinked : 0, String(press?.noted ?? ""),
            among || realm);
    }
    // The realm a start's row draws, first in its note, as Machines' rows
    // say theirs: the one the start will be in, `among` or this machine's,
    // and only while two or more are linked, since with one its name tells
    // no start from another. First, since a note gives way by whole items
    // from its end, and a realm given way is one no row drew (Y2YBTS,
    // 2026-12-17 [0b50cc34]).
    function realmDrawn(among) {
        return StartRealm.drawn(holds ? realmsLinked : 0, among || realm);
    }
    // The realm a line typed to no session speaks to, which the talk line's
    // foot says (TalkVoid.js's hearer): this machine's, wherever its record
    // names one, however many are linked. A start's row draws its realm
    // only where it is a choice (realmDrawn); this is a disclosure, so that
    // nothing that isn't the realm's is said there by surprise, which
    // matters most on a machine that links one (Y2YBTS, 2026-12-17
    // [4c2abebf]). The record names the node the agents daemon passes such
    // a line to and starts a cell for it through, since the account's
    // modules give the daemon the socket of the realm whose node keeps the
    // record (modules/agents/home.nix, modules/mycelium/home.nix); nothing
    // reads that at run time.
    readonly property string realmSpokenTo: holds ? realm : ""
    // What a hosted session's viewer runs: the node's words, kept by the
    // realm's holder as a start is, so the node knows the window it's in
    // and its host can let the conversation go into plain pi in the same
    // window rather than closing it (OSPHT4, 2026-11-11 [56e0fd87]). On a
    // machine in no realm they run as they are.
    function viewing(words) {
        return holds ? ["mycelium", "--realm", realm, "holds", "add", "--"].concat(words)
            : words;
    }

    // Reopens a session that closed, where it left off: pi told the
    // session, in the folder it ran in, which its file's first line says,
    // as the harness restores one. With no file to say it, a session is
    // started afresh on the quest instead, in `folder`. A session's folder
    // can be gone by now, a tree since given back, and kitty given a
    // missing folder opens in the home folder without a word, where pi
    // starts a new session apart from the old one (one of Joel's
    // orchestrators, 2026-10-29). So the folder is looked for first; when
    // it's gone, the quest starts afresh in `folder` if that's there, and
    // `gone(cwd, startedIn)` is told either way, `startedIn` empty when
    // nothing could be opened, so the caller says so.
    readonly property string sessionFiles: `${home}/.pi/agent/sessions`

    // One at a time, in the order asked, so a second asked before the
    // first's file is read waits rather than taking its place.
    property var resuming: []
    // `kept`, where given, asks only for the session where it left off,
    // never one started afresh in its folder: its `done` is told the
    // folder it reopened in, and `gone` is told "" for where it started
    // when there's no session file, or no folder it ran in, to open.
    // `kept.held` begins it held in no window (reopenedHeld), as his
    // Reopen Them All with an Ostiole installed brings each back.
    // Only an id that's a plain word is looked for, since one a file is
    // found for is then said in a shell's words (reopened), and a file
    // may be named anything; an orchestrator's id comes from its quest's
    // record as written. Any other names no session of pi's, so it goes
    // as one with no session file does: started afresh in its folder, or
    // for `kept`, told as gone; one that's no text goes on as its JSON, so
    // nothing after asks its own toString.
    function resume(id, quest, folder, gone, kept) {
        if (!Reopening.plainId(id)) {
            console.info(`sessions: ${Viewers.wordsSaid(id, wordsShown)} is no `
                + "plain word, so it's resumed as one with no session file");
            resumed({ id: Viewers.asText(id), quest: quest,
                folder: folder, gone: gone, kept: kept ?? null }, "");
            return;
        }
        resuming = resuming.concat([{ id: id, quest: quest, folder: folder, gone: gone,
            kept: kept ?? null, press: root.pressOf("his reopening of it") }]);
        resumeNext();
    }
    function resumeNext() {
        if (resumer.running || resumer.asked !== null || resuming.length === 0)
            return;
        resumer.asked = resuming[0];
        resuming = resuming.slice(1);
        resumer.running = true;
    }

    Process {
        id: resumer
        property var asked: null
        command: ["sh", "-c", 'for f in "$1"/*/*_"$2".jsonl; do head -n 1 "$f"; break; done',
            "resume", root.sessionFiles, asked?.id ?? ""]
        onRunningChanged: Qt.callLater(root.resumeNext)
        stdout: StdioCollector {
            onStreamFinished: {
                const one = resumer.asked;
                resumer.asked = null;
                root.resumed(one, text);
                Qt.callLater(root.resumeNext);
            }
        }
    }

    function resumed(asked, text) {
        if (root.beginOnce(asked.id, "resumed", () => root.resumed(asked, text)) !== "begins")
            return;
        let cwd = "";
        try {
            cwd = JSON.parse(text.trim()).cwd ?? "";
        } catch (error) {
            cwd = "";
        }
        lookFor([cwd, asked.folder], there => {
            root.lookedFor(asked.id);
            if (there[0]) {
                const one = { id: asked.id, env: asked.kept?.env ?? null };
                // One resumed for itself, as a closed orchestrator's
                // Reopen, comes up in an ostiole where a start does
                // (showsHeld).
                if (asked.kept?.held === true)
                    reopenedHeld(one, cwd, "");
                else if (asked.kept === null && root.showsHeld())
                    root.rowReopened(Object.assign({ cwd }, one), asked.press);
                else
                    reopened(one, cwd);
                asked.kept?.done?.(cwd);
                return;
            }
            if (asked.kept) {
                asked.gone?.(cwd, "");
                return;
            }
            if (there[1])
                begin(asked.quest, asked.folder, "", []);
            if (cwd !== "" || !there[1])
                asked.gone?.(cwd, there[1] ? asked.folder : "");
        });
    }

    // Whether each folder is there, told to `then` as a list of yes or no
    // in the same order. Asks made while one look runs wait for the next,
    // so Reopen Them All looks for every folder in one go.
    property var looking: []
    function lookFor(folders, then) {
        looking = looking.concat([{ folders: folders, then: then }]);
        look();
    }
    // Only once the last look has ended and been told, whichever of the
    // two Quickshell says first.
    function look() {
        if (looker.running || looker.asks.length > 0 || looking.length === 0)
            return;
        looker.asks = looking;
        looking = [];
        looker.command = ["sh", "-c",
            'for d; do if [ -n "$d" ] && [ -d "$d" ]; then echo y; else echo n; fi; done',
            "look"].concat(looker.asks.reduce((all, ask) => all.concat(ask.folders), []));
        looker.running = true;
    }
    function looked(asks, text) {
        const said = text.split("\n");
        let at = 0;
        for (const ask of asks) {
            const there = ask.folders.map((_, nth) => said[at + nth] === "y");
            at += ask.folders.length;
            ask.then(there);
        }
        looker.asks = [];
        Qt.callLater(look);
    }
    Process {
        id: looker
        property var asks: []
        onRunningChanged: Qt.callLater(root.look)
        stdout: StdioCollector {
            onStreamFinished: root.looked(looker.asks, text)
        }
    }

    // Opens a closed session again where it left off, in a window of its
    // own in `cwd`, held as every start is. One pi never saved, as it
    // saves none before its first answer, is `fresh` in restore.json
    // (85PKB2, 2026-11-01 [e51c350d]): `pi --session` finds no record of
    // it and exits at once, so it starts under its own id, with its quest
    // loaded as start() loads one, since only a record brings one back.
    // `told`, when given, is pi's first prompt, sent as it opens, as the
    // shell's $0 so nothing in it is read as the shell's own. One its
    // decider kept out of a host starts told why, so its pi says so rather
    // than asking again (decided below).
    // In a realm its pi is begun through the node and its window joins
    // what the node began (begunAgain); its window's app id is chosen
    // here, since the walk waits for its window by that.
    function reopened(one, cwd, told, into) {
        if (!root.wordable(one.id, "not opened"))
            return "";
        // Classed as a session's either way, so a window Joel opens
        // meanwhile isn't taken for it; one another session started opens
        // aside.
        const kind = one.quiet === true ? "pi-spawned" : "pi-session";
        root.markBegun(one.id);
        if (!holds)
            return root.begunInWindow(one, { window: true, cwd, told, into, kind });
        openings++;
        const opens = { window: true, cwd, told, into, kind, classed: `${kind}.${openings}` };
        Qt.callLater(() => root.begunAgain(one, opens));
        return opens.classed;
    }
    // Begins `one` in the window `opens` says, its pi kept there by the
    // realm's holder, or run as it is on a machine in no realm.
    function begunInWindow(one, opens) {
        const { env, pi } = resumeWords(one);
        const telling = typeof opens.told === "string" && opens.told !== "";
        Report.say(`${one.fresh === true ? "started unsaved" : "resumed"} session ${one.id}`);
        return root.inSessions(opens.kind, ["--directory", opens.cwd].concat(env,
            ["zsh", "-lic", held(telling ? `${pi} -- "$0"` : pi)],
            telling ? [opens.told] : []), opens.into, opens.classed);
    }

    // Asks the realm's node, or its holder, by `command`, and tells `then`
    // all it printed, how it ended, as its exit, and all it wrote of its
    // failing, once: nothing and no end, where it couldn't be run at all, which
    // Quickshell says by ending it unstarted, with no stream to finish, so
    // a Reopen whose mycelium isn't found is still begun (begunSaid) rather
    // than left waiting unsaid. The cases put their own in its place.
    property var asksNode: (command, then) => nodeAsk.createObject(root,
        { command: command, then: then })
    Component {
        id: nodeAsk

        Process {
            id: ask

            required property var then
            property bool began: false
            property bool told: false
            // What it printed, how it ended and what it wrote of its
            // failing, told once the three are known: which of them
            // Quickshell says first is not promised
            // (HeldListing.joiner). An end by a signal is no exit of
            // its own, and is told as -1. What it wrote of its
            // failing is the node's word of a hold that ended
            // (endsAsked).
            readonly property var half: HeldListing.joiner((printed, ended, said) =>
                ask.tell(printed, ended, said))

            function tell(text, code, said) {
                if (told)
                    return;
                told = true;
                then(text, code, said);
                destroy();
            }

            running: true
            onStarted: began = true
            onRunningChanged: {
                if (!running && !began)
                    tell("");
            }
            onExited: (code, status) => ask.half("ended", status === 0 ? code : -1)
            stdout: StdioCollector {
                onStreamFinished: ask.half("printed", text)
            }
            stderr: StdioCollector {
                onStreamFinished: ask.half("said", text)
            }
        }
    }
    // Asks as asksNode does, and for no longer than two looks of its
    // patience: a mycelium that runs and never answers, as one whose node
    // hangs, is ended and its ask told null, said, so a Reopen takes
    // the road a node that is down gives it rather than standing unbegun
    // and unsaid while markBegun holds its row.
    property var nodeAsking: []
    function nodeAsked(command, then) {
        const ask = { looked: false, told: false, process: null, command };
        ask.tell = (text, ended, said) => {
            if (ask.told)
                return;
            ask.told = true;
            root.nodeAsking = root.nodeAsking.filter(one => one !== ask);
            then(text, ended, said);
        };
        root.nodeAsking = root.nodeAsking.concat([ask]);
        askPatience.start();
        ask.process = root.asksNode(command, ask.tell) ?? null;
    }
    // Read by its case, that an ask never answered ends.
    readonly property alias askTimer: askPatience
    readonly property int askSpan: 15000
    Timer {
        id: askPatience
        interval: root.askSpan
        repeat: true
        onTriggered: {
            // Those standing as this look began: an ask made as one ends
            // here is new, and has its own two looks.
            const standing = root.nodeAsking;
            for (const ask of standing.filter(one => one.looked)) {
                console.warn("sessions: an ask of the node had no answer in two looks, "
                    + `${root.askSpan / 1000} s apart, so it is ended and taken as `
                    + `unanswered: ${Viewers.wordsSaid(SessionStarts.askSaid(ask.command),
                        folderShown)}`);
                // Told null, not the nothing a mycelium that can't run
                // gives: the node may have taken it (begunSaid). Its
                // process is ended whatever follows the telling.
                try {
                    ask.tell(null);
                } finally {
                    if (ask.process?.running)
                        ask.process.running = false;
                }
            }
            for (const ask of standing)
                ask.looked = true;
            if (root.nodeAsking.length === 0)
                stop();
        }
    }
    // Begins `one` again in a realm: `opens` says its folder, what it's
    // told and whether a window comes. After a boot the node begins each
    // session it kept, held with no window (Joel, 2026-12-10: "we do need
    // to have mycelium persist on every machine through reboots"), and a
    // Reopen that began one of those again put two pis on one log, since
    // its pi hadn't yet said a presence. So the holds here are read first,
    // by their command: one a hold resumes already is begun by nobody, and
    // where a window was asked for, one opens that joins that hold. Any
    // other is begun through the node, which holds each start it is
    // asked against the next, and its window joins what the node began
    // (KP0L6A, 2026-12-10 [b041138e], [6b7919d7]). A node that began
    // none and didn't say the session stands leaves it begun as before,
    // by a holder of its own, said, so no Reopen of Joel's is refused for
    // a node that is down or places nothing here.
    function begunAgain(one, opens) {
        root.nodeAsked(SessionStarts.holdsAsked(realm), listed => {
            const holding = SessionStarts.holdResuming(listed, one.id, root.seatedHere());
            if (root.holdResumes(holding)) {
                console.info(`sessions: ${one.id} not begun, since ${root.holdSaid(holding)} `
                    + `here resumes it already${root.untold(one, opens)}`);
                root.joinsHeld(one.id, holding, opens);
                return;
            }
            // One offered by its hold alone (the daemon's unjoined.rs)
            // names no fence, which only the restore list knew: with its
            // hold gone it is begun by nobody here, since a pi begun from
            // it would come back unfenced, and the node asks its own again.
            if (typeof one.held === "string") {
                console.info(`sessions: ${one.id} not begun, since the hold it was offered by `
                    + "is listed no more, and its entry names no fence to begin it in");
                if (opens.window)
                    root.noWindowComes(one.id);
                return;
            }
            // Who brings it back is asked here, where a session is begun,
            // by its record as it is listed now, and not only where a
            // walk gathers them: whatever road reached this, one nothing
            // here may begin, or that only his press may, is begun by
            // nothing else (#9897's round; `untold` marks the boot's own
            // walk, as nodeBegun reads it). Where its entry says a return,
            // the fence that verdict weighed is the entry's, so it is
            // begun with what the entry was started with, whatever its
            // road brought: a resume brings none, and began one that ran
            // in a fence with no fence (#9926's round).
            const entry = root.reopenEntry(one.id);
            const weighed = entry?.returning !== undefined && entry.env !== undefined;
            const now = entry === undefined ? one : Object.assign({}, one,
                { returning: entry.returning }, weighed ? { env: entry.env } : {});
            if (!SessionReturns.comes(now, one.untold !== true)) {
                root.leftSaid([now], one.untold !== true);
                // Any road but the boot's own walk is somebody's ask, a
                // resume's or a hand-over's, which has answered already:
                // the foot says it, never a press that does nothing.
                if (one.untold !== true)
                    root.unhosted(Viewers.rowSaid(one.id, root.reopenRows[one.id] ?? one),
                        "unbegun");
                // Nothing was begun, so the mark its road laid goes: left
                // standing, his Reopen on its row within the mark's minutes
                // was answered as opening and began nothing (#9926's round).
                root.begunAt = Reopening.without(root.begunAt, [one.id]);
                if (opens.window)
                    root.noWindowComes(one.id);
                return;
            }
            // One its node begins (SessionReturns.js), or whose row names
            // a hold that resumes it, is asked no start and begun by no
            // holder of the shell's, however long its node takes: a
            // second begin would put two pis on its log. His press still
            // tells it (untold), and a window it had joins the hold once
            // its record says it (nodeBegun).
            if (SessionReturns.nodes(now)) {
                console.info(`sessions: ${one.id} not begun and no start asked of its node, `
                    + `since ${SessionReturns.by(now) === "hold" ? "its row names a hold that "
                        + "resumes it" : "its node begins it"}${root.untold(one, opens)}`);
                if (opens.window) {
                    root.noWindowComes(one.id);
                    root.nodeBegun(one, opens);
                }
                return;
            }
            const { env, words } = resumeWords(now);
            const telling = typeof opens.told === "string" && opens.told !== "";
            // Here as the node names this machine, which the kernel's
            // name needn't be; a name it doesn't know begins none, said.
            const here = PiSource.machineByNode() || machine;
            root.nodeAsked(SessionStarts.throughNode(realm, here, opens.cwd,
                env.concat(words, telling ? ["--", opens.told] : [])),
                text => root.begunSaid(one, opens, SessionStarts.begunSaid(text, one.id)));
        });
    }
    // Those a walk left to their node, each with the window it asked for:
    // looked at again as the sessions to reopen change, never by a clock,
    // since its record is told as its node's row of it changes (the
    // agents daemon's returning.rs). One is joined once its record says
    // the hold its node began it in, or the hold it is offered by once
    // its presence stands there: named as its walk reached it, by the
    // place that walk asked; named `later`, by a walk of its own, placed
    // beside what is back by then, since the place its walk asked was
    // found with nothing of that walk open, and two so joined opened in
    // one place (the boot's machine test with the word off, 2026-12-11;
    // KP0L6A the same day: one its node begins once its first look is
    // over holds back nothing, and is placed when its hold is named). It
    // is let go where it is listed no
    // more, since it is back or he forgot it; and where its node comes
    // to leave it to another, as a start refused for good does, it is
    // begun as that record says, if this walk may (SessionReturns.comes).
    // `reopenEntry` gives a session's entry as it is listed now; the
    // cases put their own in its place.
    property var reopenEntry: id => root.toReopen.find(each => each.id === id)
    // The walk of its own one named later is placed by, the cases' too;
    // it tells it nothing, its first walk having told it what his press
    // meant it to hear (begunAgain's untold).
    property var placedLater: one => root.reopenAll([one], undefined, undefined, "")
    property var nodeBegins: []
    onToReopenChanged: Qt.callLater(nodeBegan)
    function nodeBegan() {
        const waiting = root.nodeBegins;
        root.nodeBegins = [];
        for (const each of waiting)
            root.nodeBegun(each.one, each.opens, true);
    }
    function nodeBegun(one, opens, later) {
        const now = root.reopenEntry(one.id);
        if (now === undefined) {
            console.info(`sessions: ${one.id}, left to its node, is listed to reopen no more, `
                + "so this walk joins no window to it");
            return;
        }
        const hold = now.returning?.hold ?? now.held;
        if (SessionStarts.holdNamed(hold) && later === true) {
            console.info(`sessions: ${one.id}'s node names its hold ${hold} after its walk `
                + "went on, so its window is placed by a walk of its own");
            // Its first walk marked it begun, which holds any other walk off it until
            // its pi says it runs: this one begins nothing and joins its hold, so it is
            // handed that mark, as a decider's give-back is (Reopening.handingBack).
            const given = Reopening.handingBack({ begun: root.begunAt,
                handedBack: root.handedBack }, one.id, root.begunAt[one.id], Date.now());
            root.begunAt = given.begun;
            root.handedBack = given.handedBack;
            root.placedLater(Object.assign({}, one,
                { returning: now.returning, held: now.held }));
            return;
        }
        if (SessionStarts.holdNamed(hold)) {
            root.joinsHeld(one.id, { id: hold, windowed: false }, opens);
            return;
        }
        if (SessionReturns.nodes(now)) {
            root.nodeBegins = root.nodeBegins.filter(each => each.one.id !== one.id)
                .concat([{ one, opens }]);
            return;
        }
        if (!SessionReturns.comes(now, one.untold !== true)) {
            leftSaid([now], one.untold !== true);
            return;
        }
        console.info(`sessions: ${one.id}'s node leaves it to another now, so it is begun `
            + "as any its node doesn't begin");
        root.begunAgain(Object.assign({}, one, { returning: now.returning }), opens);
    }
    // Whether `holding`, as SessionStarts.holdResuming gives it, is a
    // hold that resumes its session, and how a journal's line says it:
    // one whose id is no plain word is a hold all the same, so nothing is
    // begun beside it, though no window may join it.
    function holdResumes(holding) {
        return holding.id !== "" || holding.unnamed === true;
    }
    function holdSaid(holding) {
        return holding.unnamed === true ? "a hold whose id is no plain word "
            + `(${Viewers.wordsSaid(String(holding.said), folderShown)})`
            : `the hold ${holding.id}`;
    }
    // What the node's sessions say of this machine: which session sits in
    // each hold here, and which a host here runs (SessionStarts.sits).
    function seatedHere() {
        const here = root.running.concat(root.parked);
        return { seated: SessionStarts.seatedIn(here), hosts: id => SessionStarts.hostedIn(
            here.filter(one => String(one?.presence?.session ?? "") === id),
            owner => Places.hostSays(owner, root.hostList(owner))).length > 0 };
    }
    // One a Reopen would have told `opens.told` that is begun by nobody
    // is told nothing, since it runs already and spends nothing until
    // Joel or a peer speaks to it: it counts as untold, so the carry-ons
    // behind it aren't held back for it, and the journal's line says so
    // with what this gives. But his press tells every one it reaches,
    // whoever began it (KP0L6A, 2026-12-11): one that Reopen Them All
    // would have told to carry on is told so through its inbox once it
    // runs here, at its turn on the uplink, as one the walk queued behind
    // a busy uplink always was. That holds whichever way the shell came
    // to find it begun: a hold here resuming it already, the node saying
    // another start of it lands, or a hold found after the node refused.
    function untold(one, opens) {
        if (typeof opens.told !== "string" || opens.told === "")
            return "";
        carryingOn.told = carryingOn.told.filter(told => told.id !== one.id);
        if (opens.told !== root.carryOn)
            return ", and is told nothing";
        root.carryOnLater(one, null);
        return ", and is told to carry on once it runs here";
    }
    // What follows the node's answer to a start (SessionStarts.begunSaid).
    function begunSaid(one, opens, said) {
        const how = one.fresh === true ? "started unsaved" : "resumed";
        if (said.began !== undefined) {
            opens.racing = false;
            root.beginLanded(one.id);
            root.startHeld(one.id, said.began);
            if (!opens.window && said.began !== "")
                root.heldBegan(one, said.began);
            Report.say(`${how} session ${one.id}${opens.window ? "" : " without a window"}`);
            if (said.began === "")
                root.listedAgain(one, opens, relistTries);
            else
                root.joinsHeld(one.id, { id: said.began, windowed: false }, opens);
            return;
        }
        if (said.stands !== undefined) {
            // One asked again while its node was still beginning it (listedAgain) was
            // said what it is told at its first answer, so it isn't said twice.
            const told = opens.racing === true ? "" : root.untold(one, opens);
            console.info(`sessions: ${one.id} not begun, as its node says: `
                + `${Viewers.wordsSaid(said.stands, folderShown)}${told}`);
            opens.stood = !said.racing;
            opens.racing = said.racing === true;
            root.listedAgain(one, opens, said.racing ? relistTries : 0);
            return;
        }
        // One asked again while its node was still beginning it (listedAgain), whose
        // second ask had no answer, none the shell could read or a refusal in other
        // words, keeps to that road: its node said a begin of it is under way, so a
        // holder of the shell's own would be a second pi on its log once that begin
        // lands. Its holds are looked at again and its node asked after them.
        if (opens.racing === true) {
            console.info(`sessions: ${one.id} isn't begun by a holder of its own, though its `
                + `node, asked again, began none (${Viewers.wordsSaid(said.failed, folderShown)})`
                + ", since its node said it is being begun: its holds are looked at again");
            root.listedAgain(one, opens, relistTries);
            return;
        }
        opens.racing = false;
        if (said.late === true)
            root.lateBegins(one, opens);
        root.ownedUnless(one, opens, said);
    }
    // Begins `one` by a holder of its own, its node having begun none
    // (`said.failed`), unless a hold here resumes it now: a start the
    // node took and answered in words the shell couldn't read, or in
    // none, is a pi begun, and a second would share its log. That pi was
    // told what this ask carried, so it stays counted as told; where the
    // node refused in words it began none, so a hold found was begun by
    // another and told nothing, which his press mends (untold). Where the
    // start's ask was ended
    // unanswered (`said.late`) the node may begin it yet, as one that
    // waits up to a minute for room does (WT3NC4, 2026-12-10 [a019d27a]),
    // so the holds are listed again at the walk's pace for as long as
    // its wait lasts (lateWaits), judged by how long it had waited as
    // each listing was asked: one asked before its wait was over may
    // not show a hold begun since, however late its answer comes. The
    // mark that holds a second Reopen off is set anew as the holder of
    // its own begins, since the one its ask set is by then mostly spent.
    function ownedUnless(one, opens, said) {
        const asked = opens.waited;
        root.nodeAsked(SessionStarts.holdsAsked(realm), listed => {
            const holding = SessionStarts.holdResuming(listed, one.id, root.seatedHere());
            if (!root.holdResumes(holding) && said.late === true
                && root.lateWaits(opens, asked, listed === null)) {
                root.listsAgain(one, () => root.ownedUnless(one, opens, said));
                return;
            }
            root.lateStarts = root.lateStarts.filter(late => late !== opens);
            root.beginLanded(one.id);
            if (root.holdResumes(holding)) {
                const told = said.late === true || said.unread === true ? ""
                    : root.untold(one, opens);
                console.info(`sessions: ${one.id} not begun by a holder of its own, though `
                    + `its node's answer wasn't a start (${Viewers.wordsSaid(said.failed,
                        folderShown)}), since ${root.holdSaid(holding)} here resumes it `
                    + `now${told}`);
                root.joinsHeld(one.id, holding, opens);
                return;
            }
            console.warn(`sessions: ${one.id} begun by a holder of its own, since its node `
                + `began none: ${Viewers.wordsSaid(said.failed, folderShown)}`
                + (listed === null ? "; the last listing of its holds had no answer either" : ""));
            root.markBegun(one.id);
            if (opens.window)
                root.begunInWindow(one, opens);
            else
                root.begunHeldHere(one, opens.cwd, opens.told);
        });
    }
    // The starts whose ask was ended unanswered, each waited on for its
    // node's minute and its holder's start from the end of that ask, which
    // one ticker of the shell's counts for every one waiting, a pace at
    // each tick. So the time a listing takes to answer counts too:
    // counted a pace a look, a wait behind a node slow to answer ran past
    // the mark that holds a second Reopen off (Reopening's begunFor). A
    // start begins a pace behind, since the ticker may be mid-tick as it
    // joins, so no wait is short.
    property var lateStarts: []
    function lateBegins(one, opens) {
        console.info(`sessions: ${one.id}'s start had no answer, so the holds `
            + "here are listed for its node's minute and its holder's start, in "
            + "case its node begins it yet, before a holder of its own");
        opens.waited = -reopenPace;
        root.lateStarts = root.lateStarts.concat([opens]);
    }
    // Whether such a start, of which a listing `asked` so far into its
    // wait found no hold, is waited on yet (SessionStarts.lateAt): where
    // the listing that would end its wait had no answer, the holds are
    // listed once more.
    function lateWaits(opens, asked, unanswered) {
        const at = SessionStarts.lateAt(asked, unanswered, opens.looked === true);
        opens.looked = opens.looked === true || at === "looks";
        return at !== "ends";
    }
    // Read by its case, that a late start's wait is counted by its ticks.
    readonly property alias lateTimer: lateTicks
    Timer {
        id: lateTicks
        interval: root.reopenPace
        repeat: true
        running: root.lateStarts.length > 0
        onTriggered: {
            for (const opens of root.lateStarts)
                opens.waited += root.reopenPace;
        }
    }
    // Lists the holds here again for `one`'s window, and where the node
    // said an ask before this one is beginning it, whose hold needn't be
    // listed yet, up to `again` times more at the walk's pace, so a Reopen
    // pressed while the node begins what it kept still brings its window.
    // A begin that outlasts those looks, as one whose tree the node cuts
    // again first may, isn't given up on by their count: the node says a
    // session is being begun for as long as it is, so it is asked again,
    // and the looks go on until it says otherwise or its hold is listed
    // (KP0L6A, 2026-12-11 [a8d41ce7]: a clock is the wrong cure). A walk
    // waiting on its window goes on meanwhile (noWindowComes), and the
    // window opens at its place whenever its hold is listed. What it was
    // told went with its first answer, so it is asked with none. Each ask
    // says which it is, and from `relistLong` on as a warning: a begin
    // said under way that long may be stuck, which only its node can say.
    readonly property int relistTries: 5
    readonly property int relistLong: 20
    property var relisting: []
    function listedAgain(one, opens, again) {
        root.nodeAsked(SessionStarts.holdsAsked(realm), listed => {
            const holding = SessionStarts.holdResuming(listed, one.id, root.seatedHere());
            if (!root.holdResumes(holding) && again > 0 && opens.window) {
                root.listsAgain(one, () => root.listedAgain(one, opens, again - 1));
                return;
            }
            if (!root.holdResumes(holding) && opens.racing === true && opens.window) {
                opens.asked = (opens.asked ?? 1) + 1;
                const say = opens.asked >= relistLong ? console.warn : console.info;
                say(`sessions: ${one.id} has no hold listed after ${relistTries} looks more, `
                    + "its node having said it is being begun, so its node is asked again, "
                    + `ask ${opens.asked} of it, a walk waiting on its window going on meanwhile`);
                opens.told = "";
                root.noWindowComes(one.id);
                root.listsAgain(one, () => root.begunAgain(one, opens));
                return;
            }
            root.joinsHeld(one.id, holding, opens);
        });
    }
    // Read by its case, that a hold listed late is still joined.
    readonly property alias relistTimer: relists
    Timer {
        id: relists
        interval: root.reopenPace
        onTriggered: {
            const due = root.relisting;
            root.relisting = [];
            // Each by itself: one that fails as it asks mustn't leave
            // those due behind it unasked, their windows never coming.
            // What became of the one that failed isn't known here: an
            // ask of its own that stands is ended at its patience, and
            // it goes on from there.
            for (const each of due) {
                try {
                    each.again();
                } catch (failed) {
                    console.warn(`sessions: ${each.id}'s holds couldn't be listed again, `
                        + `the others due still listed: ${failed}`);
                }
            }
        }
    }
    // Has `again` run at the walk's next pace, for `one`.
    function listsAgain(one, again) {
        root.relisting = root.relisting.concat([{ id: one.id, again }]);
        relists.start();
    }
    // Opens the window `opens` asks for on the hold `holding`, joining it
    // as Go To does, or none: where none was asked for, where no hold of
    // it is listed, or where a window is joined to it already or is being
    // joined by an ask of moments ago (joiningNow), since Go To never
    // makes a second window of a session. A walk waiting for its window
    // is told none comes (noWindowComes). One the node said is held, that
    // no hold here is found to resume, is a hosted one whose viewer's
    // window still stands with its host gone, which the node reads as
    // holding it until its own reading is mended (KP0L6A, 2026-12-10
    // [142a9bf5]): the line says what begins it.
    function joinsHeld(id, holding, opens) {
        if (!opens.window)
            return;
        if (holding.unnamed === true) {
            console.warn(`sessions: ${id} opens no window, since ${root.holdSaid(holding)} `
                + "resumes it, which nothing may join");
            root.noWindowComes(id);
            return;
        }
        if (holding.id === "" || holding.windowed || root.joiningNow(holding.id)) {
            console.info(`sessions: ${id} opens no window, since `
                + (holding.id === "" ? "no hold here is found to resume it"
                    + (opens.stood === true ? "; where a viewer's window of it still stands, "
                        + "closing that window lets a Reopen begin it" : "")
                    : `a window is joined to its hold ${holding.id} already, or is being`));
            root.noWindowComes(id);
            return;
        }
        root.joinedHere(id, holding.id, opens);
    }
    // Whether a window was asked to join the hold `holding` within
    // moments, by Go To's attach or a Reopen's join, before the node
    // could name it: asking again would make a second window of it.
    function joiningNow(holding) {
        return Date.now() - (attaching[holding] ?? 0) < attachPatience;
    }
    // Opens a window on what's held here as `holding`, the session `id`,
    // as `opens` places and names it, and gives its app id.
    function joinedHere(id, holding, opens) {
        attaching = Object.assign({}, attaching, { [holding]: Date.now() });
        Report.say(`joined session ${id} held as ${holding}`);
        return root.inSessions(opens.kind, ["--directory", opens.cwd]
            .concat(SessionStarts.joining(realm, holding)), opens.into, opens.classed);
    }
    // The walk stops waiting for a window of `id`, none coming, and goes
    // on at its pace, rather than waiting out its patience; one its
    // patience gave up on before the node answered is late no more
    // (lateGivenUp), since no window can come to end it and the walk
    // would never end. It's kept as begun in neither, so Reopen Them All
    // pressed again looks at it again rather than taking it as asked.
    function noWindowComes(id) {
        const late = reopening?.late.find(one => one.id === id && one.opened === null);
        if (late)
            root.lateGivenUp(late.classed, "no window comes for it");
        const waiting = reopening?.waiting;
        if (!waiting || waiting.opened !== null || waiting.id !== id)
            return;
        reopening.begun = reopening.begun.filter(known => known !== id);
        if (Array.isArray(reopening.untold))
            reopening.untold = reopening.untold.filter(known => known !== id);
        root.landingLeft(reopening);
        reopening.waiting = null;
        reopenPatience.stop();
        reopenSoon();
    }
    // How much of a word from outside a journal line shows (Viewers.wordsSaid).
    readonly property int wordsShown: 80
    // How much of a folder, or a decider's last words, a journal line shows:
    // more, since those are what a reader goes to look in or acts on, and a
    // tree's folder passes 80 as a matter of course.
    readonly property int folderShown: 512
    // Whether `id` may be said in a shell's words, as reopened and
    // reopenedHeld say it, whoever asks: a Recent row's comes as its
    // presence wrote it, with no rule held to it. One that may not is
    // said in the journal as `left`, since nothing fails silently. Each
    // way in that begins one here asks before it begins, counts or waits
    // for it, so those two ask again only as a backstop, whose no the
    // walk and a resume don't hear.
    function wordable(id, left) {
        if (Reopening.plainId(id))
            return true;
        console.warn(`sessions: ${Viewers.wordsSaid(id, wordsShown)} is ${left}, `
            + "since its id is no plain word and would be said in a shell's words");
        return false;
    }
    // What a model may be: a name led by a letter or a digit, as a dash
    // would pass for a flag, with no word of a shell's in it.
    readonly property var modelWord: /^[A-Za-z0-9][A-Za-z0-9._:/-]*$/
    function modelName(model) {
        return typeof model === "string" && modelWord.test(model);
    }
    // `one`'s model as it may be said, or none: only a name is, since
    // it's said in the shell's words too, and the restore list's comes
    // as the harness wrote it. One left out is said, since its session
    // then opens on whatever model pi takes by itself.
    function modelSaid(one) {
        if (root.modelName(one.model))
            return one.model;
        if (one.model !== undefined && one.model !== null && one.model !== "")
            console.warn(`sessions: ${one.id} opens with no model said, since `
                + `${Viewers.wordsSaid(one.model, wordsShown)} is no name`);
        return "";
    }
    // The words that start `one` again where it left off, as reopened and
    // reopenedHeld run them: `env`, what it's started with, `pi`, as a
    // shell is told it, and `words`, the same as the node is given it.
    function resumeWords(one) {
        const fresh = one.fresh === true;
        const quest = fresh && typeof one.quest === "string" && one.quest !== ""
            ? [`QUEST_WORKFLOW_AUTOLOAD_ID=${one.quest}`] : [];
        const stayed = typeof one.stayed === "string"
            ? [`QUEST_WORKFLOW_SPAWN_STAYED=${one.stayed}`] : [];
        // Only one a press of his began afresh says he chose its realm
        // (begin, tell), as that press was judged when it came (chose).
        const chose = fresh && one.chosen === true ? StartRealm.choseWord() : [];
        const assigned = quest.concat(chose, root.startedWith(one), stayed);
        const named = root.modelSaid(one);
        return { env: assigned.length > 0 ? ["env"].concat(assigned) : [],
            pi: SessionStarts.resuming(piWord, one.id, fresh, named),
            words: SessionStarts.resumingWords(machinesPi, one.id, fresh, named) };
    }
    // Starts `one` again where it left off, held as every start is but
    // detached, so no window opens for it and Go To joins it, as Reopen
    // Them All brings back one that had no window in the boot
    // (Reopening.broughtBack). Its folder goes as the shell's own `$1`, so
    // nothing in it is read as the shell's words, and `told` as `$0`, as
    // reopened sends it. When it started is kept, so it isn't begun again
    // before its pi says it runs (begunAt). It is begun through the node,
    // as one with a window is (begunAgain), and so only where its node
    // began none.
    function reopenedHeld(one, cwd, told) {
        if (!root.wordable(one.id, "not started"))
            return;
        root.markBegun(one.id);
        Qt.callLater(() => root.begunAgain(one, { window: false, cwd, told }));
    }
    function begunHeldHere(one, cwd, told) {
        const { env, pi } = resumeWords(one);
        const telling = typeof told === "string" && told !== "";
        Niri.spawn(env.concat(["zsh", "-lic", `exec mycelium --realm ${realm} holds add `
            + `--detached --folder "$1" -- ${telling ? `${pi} -- "$0"` : pi}`,
            telling ? told : "zsh", cwd]));
        Report.say(`${one.fresh === true ? "started unsaved" : "resumed"} session ${one.id} `
            + "without a window");
    }
    // The sessions begun whose pi hasn't yet said it runs, each to when, in
    // milliseconds (reopened, reopenedHeld). Kept past the walk that began
    // them, since a walk is done once their windows are placed, and their
    // presences come through the node's watch after that: a hand-over in
    // between would begin a second pi on each one's log (KP0L6A on
    // #8037's round). Each goes as its presence comes (onRunningChanged).
    // Marked on a map with no prototype, as the restore list's ids and an
    // orchestrator's reach here unasked: on a plain one, a session named
    // `__proto__` took no mark, so each Reopen of it began another pi.
    property var begunAt: Places.byName()
    function markBegun(id) {
        root.begunAt = Places.byName(root.begunAt, { [id]: Date.now() });
    }
    // Each fresh one its spawn decider gave back to open in a window, by
    // id, to the mark it was handed back under: the one its ask set, or a
    // fresh one where that had gone (Reopening.handingBack). It lets the
    // walk past that mark (Reopening.givenBack), and that alone, until the
    // walk takes it off its queue, begun or not, and it goes. Told as
    // decidedWindow too, which the cases hear.
    property var handedBack: Places.byName()
    signal decidedWindow(string id)
    // Each one left alone as begun moments ago, its pi not yet saying it
    // runs, with what it wasn't (leftAlone), which the cases hear.
    signal leftBegun(string id, string done)
    // Those a row's Reopen or a resume is beginning, whose folder is being
    // looked for (beginOnce), until the look is told.
    property var beginning: []
    // Whether `id` may be begun now by a hand-over, a row's Reopen or an
    // orchestrator's resume, as Reopening.beginAsked judges it: "begun",
    // left alone; "waits", while another ask's look for its folder is out,
    // `again` asked once that look is told, since looks are told in the
    // order asked, so two asks within one look can't both begin it
    // (1OGSE7's rounds on #8040 and #8043) and the second is judged by
    // what the first did; and "begins", held as beginning until its look
    // is told (lookedFor).
    function beginOnce(id, done, again) {
        const may = Reopening.beginAsked(id, { begun: root.begunAt, beginning: root.beginning,
            walk: root.reopening }, Date.now());
        if (may === "begun") {
            root.leftAlone(id, done);
            return "begun";
        }
        if (may === "waits") {
            console.info(`sessions: ${Viewers.idSaid(id, wordsShown)} asked for again as its `
                + "folder is looked for, so it waits for that look");
            lookFor([], again);
            return "waits";
        }
        root.beginning = root.beginning.concat([id]);
        return "begins";
    }
    function lookedFor(id) {
        root.beginning = root.beginning.filter(one => one !== id);
    }
    function leftAlone(id, done) {
        console.info(`sessions: ${Viewers.idSaid(id, wordsShown)} not ${done}, `
            + "since it was begun moments ago and hasn't said it runs");
        root.leftBegun(id, done);
    }

    // What a session was started with that it's started with again, from
    // its record's `env` as the harness writes it in restore.json and hands
    // it over (its #1345): the fence, PI_SANDBOX and PI_SPAWNER alone, each
    // a plain word, so a fenced session never comes back unfenced (85PKB2,
    // 2026-11-11, after Reopen Them All did so at 11:07): the fence comes
    // back as the harness ran it (SessionLines.fenceAgain). Anything else is
    // left out, and said, since nothing fails silently.
    readonly property var passedOn: ["PI_SANDBOX", "PI_SPAWNER"]
    function startedWith(one) {
        const again = SessionLines.startedAgain(one.id, one.env, root.passedOn, wordsShown);
        if (again.said !== "")
            console.warn(again.said);
        return again.kept;
    }

    // Read by its case, which tells a want's record anew as the daemon
    // does.
    readonly property alias wantsKind: reopenKind

    // The sessions the last boot's end took away, to reopen after a cold
    // boot (Joel, 2026-10-26: one act brings back every session live at
    // shutdown, each in its own window and folder, never one from before
    // that boot), as the agents daemon serves them (modules/agents's
    // reopen.rs). It works them out of the harness's restore.json, what
    // runs here and what Joel said of them, so the shell reads no file and
    // works none of it out (Joel, 2026-11-10: "the daemons need to be the
    // data layer"). Each is `reopen:agents:<id>`: the session as
    // restore.json keeps it, the way it came and its place in the list.
    // `restoring:agents` names the boot the file is of, which the places
    // kept are by. Each comes worded as its row says it, under `row`, and
    // `to-reopen:agents` words the place, its folders looked for as the
    // daemon makes the list, so the launcher looks for none as it opens
    // and still says a folder is gone before Return (VKCF3Z, 2026-11-07
    // [4a00987e]). With the daemon not answering, none is offered. The
    // same watch takes each session's `want`, by which the bell rings
    // (`stopped`), unpaced, since the bell means something needs Joel now.
    // A want bearing a rehearsal's mark is never held (Rehearsals.js), so
    // nothing below that reads the wants held meets one, and is said once.
    Daemon {
        id: reopenKind

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        kind: ["reopen", "restoring", "to-reopen", "arrangement", "kept-places", "want"]
        watching: ({ place: "agents" })
        answersWhole: true
        turnsAway: Rehearsals.turnedAway
        onTurnedAway: record => root.rehearsalKeptOff(record)
        // Answering again, it hears the asks it wasn't there for.
        onTold: {
            root.wantsHeardAgain();
            root.joinsSayAgain();
        }
    }
    readonly property var offered: {
        void reopenKind.revision;
        return Order.sorted(Object.values(reopenKind.held).filter(one => one.kind === "reopen"),
            Order.smaller(one => one.order));
    }
    // Each one's row as the daemon words it, by its id: its name, side,
    // note, whether its folder is gone and the host that gave it back.
    // Kept with no prototype, so no id finds a row there that isn't its own.
    readonly property var reopenRows: {
        const rows = Places.byName();
        for (const one of offered)
            rows[one.session?.id] = one.row ?? {};
        return rows;
    }
    // Sessions to Reopen's own words: its count, where they came from,
    // and Reopen Them All's side while any folder is gone.
    readonly property var reopenPlace: {
        void reopenKind.revision;
        return reopenKind.held["to-reopen:agents"]?.toReopen ?? {};
    }
    readonly property var restoring: {
        void reopenKind.revision;
        return { boot: String(reopenKind.held["restoring:agents"]?.restoring?.boot ?? "") };
    }

    // The last boot's sessions not back here. Reopen Them All, or :reopen,
    // brings them back in one act, each where the shell kept it, and the
    // shell's first start in a boot does the same by itself, once
    // (bootBrings). The shell once reopened them by itself as it first
    // saw niri, which he never wanted (Joel, 2026-11-07 20:2x: "no, i
    // never wanted them automatic, you decided that by yourself"); on
    // 11-01 he had chosen to reopen them by hand. After the restart of
    // 2026-12-10 he asked for it (bootBrings has his words).
    readonly property var lastBoot: offered.filter(one => one.way === "boot")
        .map(one => root.wayCame(one))

    // The sessions offered apart from the last boot's, whatever the boot,
    // until each runs here, and never put off with the last boot's
    // (VKCF3Z, [17db838c]): those other machines carried here as they went
    // away, and those pi's host gave back, so they run in plain pi again
    // (2QZBX9, [44e65ce0]). The newest first, as the daemon orders them.
    readonly property var apart: offered.filter(one => one.way !== "boot")
        .map(one => root.wayCame(one))
    // Each offered session with the way it came, which decides whether one
    // kept nowhere comes back without a window (Reopening.broughtBack): on
    // 2026-11-21 the session alone went on, and two kept nowhere got one.
    // No word to open none comes in on one: only a hand-over says it
    // (SessionStarts.wordLeft). Nor does a word to tell it nothing: only
    // a boot's own walk marks one so (SessionStarts.bootsOwn), and with
    // the word on its entry his own press would have left it at rest.
    // What its node says of its return rides it (`returning`), for
    // whoever would begin it (SessionReturns.js).
    function wayCame(one) {
        return Object.assign(SessionStarts.wordLeft(one.session),
            { way: one.way, untold: false, returning: one.returning });
    }

    // Every session there is to reopen: the last boot's, then those apart.
    readonly property var toReopen: lastBoot.concat(apart)

    // After a restart the windows he had come back without a press (Joel,
    // 2026-12-10 23:22Z: "I thought the reboot was supposed to auto-restart
    // sessions? i had to do the reopen all shit."). As the shell first
    // starts in a boot, once, it runs Reopen Them All's own walk over the
    // sessions the boot before ended: one that had a window gets it back
    // on its workspace and one that had none comes back with none
    // (Reopening.broughtBack), and none is told to carry on, which only
    // his press tells: a boot nobody pressed brings each back at rest, to
    // spend nothing until it is spoken to (KP0L6A, 2026-12-11, as on a
    // room, which has no shell to tell one). A session's window opens
    // unfocused, so none takes the keys from
    // what he types in (SessionStarts.bootsOwn): held to its workspace
    // alone, since only a focused column can be moved, so two that sat
    // stacked come back side by side. The boot's other windows are put
    // back to their workspaces without the keys too, those open by the
    // walk's end and none after, so one he opens hours on stays where he
    // opened it (putBack). Those apart, carried here or given back by a
    // host, still wait for him, as do one whose folder is gone and one
    // another machine holds, whose join would open where he is.
    // It decides once the node's sessions are heard, so those running or
    // parked here are known, and the daemon has named the boot it
    // restores: with none of that boot's left to bring, the once is spent
    // all the same, as it is where nothing is decided within bootPatience
    // of the shell's start, so one he stops hours on is never brought
    // back by this. Each way it ends is said in the journal.
    // The boot it last started in is kept in a file, and it runs only where
    // that names another boot than this: a shell started again in the same
    // boot, as each switch starts it, opens nothing, and neither does the
    // first shell to hold this, which finds no boot noted and notes this
    // one. Where another is noted, this one is noted as the once is spent,
    // so a shell that ends before it decides leaves the next to.
    FileView {
        id: bootNoted
        path: Quickshell.statePath("started-in-boot")
        preload: false
        blockLoading: true
        blockWrites: true
        printErrors: false
        onSaveFailed: error => console.warn("sessions: the boot the shell started in couldn't "
            + `be noted (${FileViewError.toString(error)}), so a shell started again in this `
            + "boot may reopen its sessions again")
        Component.onCompleted: root.noteBoot()
    }
    // The boot the shell noted as it last started, "" while none was: only
    // what is shaped as the kernel's id for a boot is one.
    property string bootBefore: ""
    // Held in an object never assigned again, so marking it is no
    // binding's write: `brought`, the sessions this boot's start reopened,
    // by id, none where they were said to wait, and null until either.
    readonly property var bootOnce: ({ brought: null })
    property int bootOnceRevision: 0
    function noteBoot() {
        const noted = bootNoted.text().trim();
        bootBefore = /^[0-9a-f-]{36}$/.test(noted) ? noted : "";
        if (bootBefore === "")
            bootNotes();
        const found = bootBefore === "" || bootId === "" ? "no boot was noted before this start"
            : bootBefore === bootId ? "the shell started in this boot before" : "";
        console.info(found === "" ? "sessions: another boot is noted, so this start reopens what "
            + "that boot ended, once" : `sessions: ${found}, so this start reopens none by itself`);
    }
    function bootNotes() {
        if (bootId !== "")
            bootNoted.setText(`${bootId}\n`);
    }
    // This machine's node's word on its first look of this boot at what
    // the boot before ended (SessionReturns.lookOver), from the machines'
    // records the mark is read from: null in a realm until its node has
    // said its machines once, so a shell that hears its sessions first
    // doesn't take a node that has the word for one from before it.
    readonly property var firstLookOver: {
        void PiSource.markKind?.revision;
        const said = !holds || PiSource.markKind?.answered === true;
        return SessionReturns.lookOver(
            said ? Object.values(PiSource.markKind?.held ?? {}) : null, machine);
    }
    // Nothing is decided while that look isn't over and one the boot ended
    // says no return yet: its node may not have read its line, and may
    // begin it itself (SessionReturns.awaited). bootPatience bounds the
    // wait, as it does the rest.
    readonly property var bootsOwn: {
        void bootOnceRevision;
        if (SessionReturns.awaited(firstLookOver, lastBoot))
            return null;
        return SessionStarts.bootsOwn({ before: bootBefore, boot: bootId,
            done: bootOnce.brought !== null, lost: lastBoot, counted: reopenPlace.lastBoot,
            rows: reopenRows, restoring: restoring.boot,
            kept: arrangement[restoring.boot], heard: !holds || heard });
    }
    onBootsOwnChanged: Qt.callLater(bootBrings)
    function bootSpent(ids) {
        bootOnce.brought = ids;
        bootOnceRevision += 1;
        bootNotes();
    }
    function bootBrings() {
        const own = bootsOwn;
        if (own === null)
            return;
        // By itself it brings only those its node leaves to it that ran
        // in no fence (SessionReturns.comes); each other is said.
        const go = own.go.filter(one => SessionReturns.comes(one, false));
        leftSaid(own.go, false);
        bootSpent(go.map(one => one.id));
        const portals = arrangedPortals[arrangedBefore()];
        portalsDue = Array.isArray(portals) ? portals : [];
        if (own.waits !== "" || go.length === 0) {
            const none = lastBoot.length === 0 ? "the boot before this one ended none still to "
                + "reopen" : "none the boot before this one ended can be reopened here";
            console.info(`sessions: ${own.waits === "" ? none : own.waits}, so this start `
                + `reopens none by itself (${lastBoot.length} wait for Reopen Them All)`);
            return;
        }
        console.info(`sessions: the shell's first start this boot reopens ${go.length} of `
            + `the ${lastBoot.length} sessions the boot before ended, as Reopen Them All does, `
            + "each window unfocused and none told to carry on" + root.lookSaid(go));
        reopenThemAll(go, undefined, undefined, true);
    }
    // What the boot's walk goes by, said with it, so a window that came
    // late says whether its node's look was over as the walk began and
    // how many its node begins named no hold then.
    function lookSaid(go) {
        const over = firstLookOver;
        const unheld = go.filter(one => SessionReturns.nodes(one)
            && typeof one.returning.hold !== "string");
        // Each one's state and why as its row says them, since what the word promises
        // of a row is read from these (KP0L6A, 2026-12-11).
        const rows = unheld.map(one => `${Viewers.idSaid(one.id, wordsShown)} `
            + `${Viewers.wordsSaid(String(one.returning.state ?? "no state"), wordsShown)}`
            + (typeof one.returning.why === "string"
                ? ` (${Viewers.wordsSaid(one.returning.why, wordsShown)})` : ""));
        return `; its node's first look of the boot is ${over === true ? "over"
            : over === false ? "not over" : "unsaid"}, ${unheld.length} its node begins `
            + `naming no hold yet${rows.length > 0 ? `: ${rows.join(", ")}` : ""}`;
    }
    // Says each of `lost` a walk leaves where it is, and why, since
    // nothing fails silently: `pressed` where his press began the walk.
    function leftSaid(lost, pressed) {
        for (const one of lost.filter(each => !SessionReturns.comes(each, pressed)))
            console.info(`sessions: ${Viewers.idSaid(one.id, wordsShown)} not reopened, since `
                + SessionReturns.left(one));
    }
    // How long a shell that found another boot noted waits to decide. A
    // node or daemon that first answers hours on would otherwise have it
    // reopen what he has stopped since; past this they wait for his press.
    property int bootPatience: 300000
    Timer {
        interval: root.bootPatience
        running: {
            void root.bootOnceRevision;
            return root.bootOnce.brought === null && root.bootBefore !== ""
                && root.bootId !== "" && root.bootBefore !== root.bootId;
        }
        onTriggered: {
            root.bootSpent([]);
            console.warn("sessions: what the boot before ended wasn't known within "
                + `${root.bootPatience} ms of the shell's start (the node's sessions `
                + `${!root.holds || root.heard ? "heard" : "not heard"}, its first look of `
                + `the boot ${root.firstLookOver === false ? "not over" : "over or unsaid"}, `
                + `the boot restored "${root.restoring.boot}", ${root.lastBoot.length} listed `
                + `of ${root.reopenPlace.lastBoot}), so any it ended wait for Reopen Them All`);
        }
    }

    // Joel forgets one of them, which the daemon keeps, since restore.json
    // is the harness's to write.
    function forgetReopen(lost) {
        reopenKind.ask({ ask: "forget", session: lost.id });
    }

    // One of them, in its own folder only: when that's gone, nothing is
    // opened, and `gone(cwd)` is told so the caller says so, since there's
    // no quest here to start afresh. Its row said so already unless the
    // folder went since it was listed, so it says so from now on too.
    function reopen(lost, gone) {
        // One another machine holds is joined by its entry's own words,
        // and one a host runs is viewed by its own, as the harness wrote
        // them, so neither says its id to a shell and neither is asked it.
        if (lost.machine !== undefined) {
            rejoin(lost);
            return;
        }
        // A hosted one is gone to, which views it, since its host runs it.
        // One no host serves yet, as just after a crash, is viewed by its
        // entry's own words, focused where Go To would open it, to wait
        // there for its host as the walk's do; or said, never a press that
        // does nothing.
        if (lost.hosted === true) {
            const session = root.hostedHere(lost.id);
            if (session)
                goTo(session);
            else
                reopenWaiting(lost);
            return;
        }
        // One nothing here may begin (SessionReturns.js) is said so, as
        // its row's note says why, never a press that does nothing.
        if (!SessionReturns.comes(lost, true)) {
            leftSaid([lost], true);
            unhosted(Viewers.rowSaid(lost.id, reopenRows[lost.id] ?? lost), "unbegun");
            return;
        }
        // One begun here is said in a shell's words by its id, so one
        // whose id is no plain word is never begun, and its row says so by
        // the name it showed, a Recent row's being its own, never a press
        // that does nothing (wordable).
        if (!root.wordable(lost.id, "not reopened")) {
            unhosted(Viewers.rowSaid(lost.id, reopenRows[lost.id] ?? lost), "unworded");
            return;
        }
        // One begun moments ago is said as its window asked for already,
        // never a press that does nothing.
        const may = root.beginOnce(lost.id, "reopened", () => root.reopen(lost, gone));
        if (may === "begun")
            unhosted(Viewers.rowSaid(lost.id, reopenRows[lost.id]), "opening");
        if (may !== "begins")
            return;
        // Where what the launcher begins is shown in an ostiole
        // (showsHeld) it is begun with no window of its own and shown in
        // one once it runs (rowReopened); else in a window of its own, as
        // it was.
        const press = root.pressOf("its row's Reopen");
        lookFor([lost.cwd], there => {
            root.lookedFor(lost.id);
            if (!there[0])
                gone?.(lost.cwd, "");
            else if (root.showsHeld())
                root.rowReopened(lost, press);
            else
                reopened(lost, lost.cwd);
        });
    }

    // A hosted one asked for by itself before its host serves it: its
    // waiting viewer, raised when niri lists it already, never a second.
    // Its entry's words are run as they are, as Reopen Them All runs them
    // (reopenViewer), since the harness writes the entry whole.
    function reopenWaiting(lost) {
        readKittyPid();
        const named = viewerNamed(lost.id);
        raisedOwn(named);
        const words = Viewers.waitingWords(lost);
        const listed = listedNamed(named);
        if (listed) {
            Niri.act({ FocusWindow: { id: listed.id } });
            return;
        }
        const said = Viewers.rowSaid(lost.id, reopenRows[lost.id]);
        if (named === "") {
            console.info(`sessions: ${Viewers.idSaid(lost.id, wordsShown)} not viewed, since `
                + "no app id could carry its id");
            unhosted(said, "unnamed");
            return;
        }
        if (words === null) {
            console.info(`sessions: ${lost.id} not viewed, since no host serves it `
                + "and its entry gives no words to wait with");
            unhosted(said, "hostless");
            return;
        }
        // Said before any place is worked out, which can name a workspace,
        // for a window that isn't asked for.
        if (disowned(named, said) || heldBack(lost.id, named, said))
            return;
        const into = root.opensOn(lost, null, []);
        const title = Viewers.viewerTitle("", lost.title, lost.cwd);
        viewWith(words, named, into === null ? null
            : Object.assign({}, into, { focused: true }), title, said);
        console.info(`sessions: viewing ${lost.id} to wait for its host`);
    }
    // The viewer of a start pi's host took, as `host` names it and `id`:
    // raised where one is listed, the kitty's pid read first, as Go To
    // reads it, so one drawn by a kitty started again since is raised
    // rather than a second opened beside it; said where one came refused
    // (disowned) or is still coming (heldBack); otherwise opened as any
    // viewer is (viewWith), titled for its quest and folder until pi
    // titles it, rather than a bare attach whose window reads "mycelium".
    // What's said of its viewer is led by the start (startedInHost, a mark
    // no session or row carries), so the foot never reads as the start not
    // taking. Answers the listed one, if any. Its caller holds `host` and
    // `id` to what mycelium can't take for a flag (hostly, viewerNamed),
    // and `named` is viewerNamed(id): none is checked again here.
    function viewStarted(host, id, named, title, folder, footed) {
        readKittyPid();
        raisedOwn(named);
        const said = Object.assign({}, footed, { startedInHost: true });
        const listed = listedNamed(named);
        if (listed)
            Niri.act({ FocusWindow: { id: listed.id } });
        else if (!disowned(named, said) && !heldBack(id, named, said))
            viewWith(["mycelium", "--realm", host.replace(/-attended$/, ""), "attach", "--host",
                host, "--session", id], named, null, Viewers.viewerTitle("", title, folder), said);
        return listed;
    }
    // Whether a viewer `named` is held back, as one asked for moments ago
    // that niri hasn't listed yet (viewerComing), said opening. Asked
    // only once a listed viewer would have been raised. Each caller is a
    // press of Joel's, so the viewer takes the focus once it comes, as Go
    // To's own would (focusOpened), though it was first asked for into a
    // kept place without it.
    // The press takes the ask over too, so a give-up is said to it
    // (untaken), whoever asked first.
    // So is one whose kitty didn't answer moments ago (stillHeld), said
    // may yet come and told if it does: asked again, that kitty could draw
    // both windows once it catches up.
    function heldBack(id, named, said) {
        if (stillHeld(named)) {
            console.info(`sessions: ${Viewers.idSaid(id, wordsShown)} not asked for again, `
                + "since the kitty that didn't "
                + "answer for it may yet draw it");
            goingTo = { app: named, at: Date.now(), from: root.keysAt() };
            stillSaid = Object.assign({}, stillSaid,
                { [named]: Object.assign({}, stillSaid[named], { said }) });
            unhosted(said, said?.startedInHost ? "startedStillComing" : "stillComing");
            return true;
        }
        if (!viewerComing(named))
            return false;
        console.info(`sessions: ${Viewers.idSaid(id, wordsShown)} not viewed again, since its `
            + "viewer is asked for already");
        goingTo = { app: named, at: Date.now(), from: root.keysAt() };
        pressedFor = Object.assign({}, pressedFor, { [named]: said });
        unhosted(said, said?.startedInHost ? "startedOpening" : "opening");
        return true;
    }

    // A window the last boot had joined to a session another machine
    // holds is joined again by its words, in its folder here when that's
    // still there, or gone to if a window here has joined it since, never
    // opened twice.
    // `quiet` when Joel didn't ask for this one by itself, as Reopen Them All
    // rejoins another machine's: its window opens where opensOn says, on its
    // orchestrator's workspace, never on the one he's on (Joel, 2026-11-13).
    function rejoin(lost, quiet) {
        const joined = running.find(one => !one.here && one.address === lost.address
            && (one.window || one.kitty));
        if (joined) {
            // A window is on it already, so it's offered no longer: one
            // niri lists, never the node's word alone, which may still
            // name the window of the join just cut, so the row would go
            // with no window to show for it.
            goTo(joined);
            if (joined.window && listedNow(joined.window))
                joinSay("joined", String(lost.address));
            return;
        }
        const joining = `${lost.machine}:${lost.address}`;
        if (Date.now() - (attaching[joining] ?? 0) < attachPatience)
            return;
        attaching = Object.assign({}, attaching, { [joining]: Date.now() });
        const open = there => {
            const named = root.inSessions("pi-session", (there ? ["--directory", lost.cwd] : [])
                .concat(root.saysItsEnd(lost.address, lost.attach)),
                quiet === true ? root.opensOn(lost, null, null) : null);
            root.joined(lost, named);
            Report.say(`joined session ${lost.address} on ${lost.machine} again`);
        };
        if (lost.cwd === "")
            open(false);
        else
            lookFor([lost.cwd], there => open(there[0]));
    }

    // Joel says Not Now to the last boot's, which the daemon keeps, so they
    // stay put off however often the shell starts on this boot.
    function putOffLastBoot() {
        reopenKind.ask({ ask: "put-off" });
    }

    // Joel puts off what a session asks him, until it asks anew. The
    // daemon holds it an hour (wants.rs's PutOff), and the ask he saw, by
    // its name (`known`) and kind, is kept here beside that (wantsLeft),
    // so it stays out of For You, the tray and the bell while the same ask
    // stands, however long and however often its session raises it again,
    // and a new one needs him at once: what he took out of what needs him
    // came back each hour unchanged (Joel, 2026-12-06). A newer ask the
    // session makes meanwhile is refused by the daemon; its kind is kept
    // only where the ask he names is the one standing, so one named
    // otherwise is held to that name alone. What the one standing says
    // and offers is kept with it as a mark, so an ask its session raises
    // after that offers other answers is known for a new one
    // (WantsLeft.js's another). Each thing a session asks is put off by
    // itself, the first it asks or one standing beside that, and what
    // else he put off there stays put off.
    function putOffWant(address, known) {
        // Asked just now, so not again until the daemon has said it's put
        // off: held before the ask is kept, which looks for what to ask,
        // and before it's asked, which says at once where nothing heard.
        if (String(known ?? "") !== "")
            wantsAgain = Object.assign({}, wantsAgain,
                { [String(known)]: String(address).toUpperCase() });
        wantsAsk(String(address), String(known ?? ""),
            answer => root.wantUnkept(address, known, answer));
        const named = everyAsked(address)
            .find(one => String(one.known ?? "") === String(known ?? "")) ?? null;
        // Its session is owed the telling from this record on, written
        // with the saving (WantsSaved.js), and the journal is told what
        // he saved and how many asks then stand in Later.
        wantsLeave(WantsSaved.owing(WantsLeft.left(wantsLeft, address, { known: known,
            wants: named?.wants ?? "", said: named?.said, whole: named?.whole,
            withheld: named?.withheld, sum: named?.sum, answers: named?.answers },
            wantsClock()), address, known));
        if (named === null)
            return;
        // Saved now, whatever was to be said of its leaving Later before.
        delete savedWhy[`${String(address).toUpperCase()} ${named.wants ?? ""}`];
        console.info(WantsSaved.savedSaid({ address: String(address).toUpperCase(),
            since: String(named.since ?? "") }, savedAsks.length));
    }
    // Joel clears what a session asks him, with dd on its row: he
    // answers nothing, and it leaves what needs him for History until
    // what it asks changes (WantsCleared.js). It is kept in the record
    // of asks put off, marked cleared and owed its telling, written at
    // his side at the press whether or not its machine is in reach. The
    // daemon is asked to hold it by its hour, asked again as each ends
    // (wantsRenew), and never to save it for later, so it takes no place
    // among those. One he had saved is only brought back there: an hour
    // asked before the daemon's records say it saved no more is read as
    // a saving (wants.rs), so its hour is asked once they do, as any
    // that ended is. Gives what the record held in the place of the one
    // cleared (`entry`, null for nothing) and whether it stood saved,
    // which wantUncleared puts back; null, with nothing written or owed,
    // where no ask is served under that name, as one its session
    // lowered at the press.
    function clearWant(address, known) {
        const where = String(address).toUpperCase();
        const name = String(known ?? "");
        const named = everyAsked(where).find(one => String(one.known ?? "") === name) ?? null;
        if (name === "" || named === null)
            return null;
        const saved = named.putOff === true && named.cleared !== true;
        // One held under the name it was put off by leaves for the one
        // cleared, which is kept under the name it stands by now.
        const held = WantsLeft.leftAs(wantsLeft, where, named, wantRecords[where]);
        const was = { saved, entry: WantsSaved.each(wantsLeft[where])
            .find(entry => held !== "" && WantsSaved.named(entry, held)) ?? null };
        if (saved) {
            wantsAgain = WantsLeft.unheard(wantsAgain, where, name);
            reopenKind.ask({ ask: "not-now", address: String(address), known: name, back: true });
            savedWhy[`${where} ${named.wants ?? ""}`] = "cleared";
        } else {
            wantsAgain = Object.assign({}, wantsAgain, { [name]: where });
            wantsAsk(String(address), name, undefined, true);
        }
        const kept = WantsLeft.left(held === "" ? wantsLeft
            : WantsSaved.without(wantsLeft, where, held), where, { known: name,
            wants: named.wants ?? "", said: named.said, whole: named.whole,
            withheld: named.withheld, sum: named.sum, answers: named.answers },
            wantsClock());
        wantsLeave(WantsCleared.fitted(WantsCleared.clearing(kept, where, name),
            Object.keys(wantRecords)));
        console.info(WantsCleared.clearedSaid({ address: where,
            since: String(named.since ?? "") }));
        return was;
    }
    // His u takes a clearing back: the record holds, in the place of
    // the one cleared, what it held there before (`was`, clearWant's),
    // and whatever else he cleared of its session stays cleared, so a
    // d that cleared two of one session's is undone one by one (a
    // council, 2026-12-18). Its session is owed no telling of it, the
    // daemon lets its hold go, and one that stood saved is saved again.
    // It needs him as it did and rings for nothing, being one he has
    // had (wantHadByHim). One the daemon holds for its hour yet reads
    // as saved until it has let go, so the journal is told why it then
    // leaves Later, and nothing says it changed (savedMoved).
    function wantUncleared(address, known, was) {
        if (was === null || was === undefined)
            return;
        const where = String(address).toUpperCase();
        const name = String(known ?? "");
        const one = everyAsked(where).find(ask => String(ask.known ?? "") === name) ?? null;
        reopenKind.ask({ ask: "not-now", address: String(address), known: name, back: true });
        if (one !== null) {
            wantHadByHim(where, one);
            clearsUndone[`${where} ${one.wants ?? ""}`] = true;
            if (was.saved !== true)
                savedWhy[`${where} ${one.wants ?? ""}`] = "uncleared";
            console.info(WantsCleared.undoneSaid({ address: where,
                since: String(one.since ?? "") }));
        }
        wantsLeave(WantsSaved.changed(wantsLeft, where, name, () => was.entry));
        if (was.saved === true)
            wantsAsk(String(address), name);
    }
    // Whether a clearing of an ask of the session at `address` is told
    // as the launcher closes: its session is awake and in reach. One
    // parked or out of reach is told once it is back (clearsTell). By
    // what the node says of its machine, never by whether its want
    // rides a redial out (notReached), which is none again a minute on.
    function clearTellsNow(address) {
        const where = String(address).toUpperCase();
        return running.some(one => String(one.address ?? "").toUpperCase() === where
            && one.reachable !== false);
    }
    // The asks Agents' row held as he took it out of For You, by the
    // names its record kept (`names`), carried into Later as saved, its
    // session told nothing: dd on that row is refused now, that press
    // meant out for now, and nothing he took out returns because the
    // rule changed (WantsSaved.js's carriedIn). Gives the names that are
    // no session's ask, which that row's record keeps.
    function wantsCarry(names) {
        const carried = WantsSaved.carriedIn(wantsLeft, names);
        if (carried.many > 0) {
            wantsLeave(WantsLeft.standing(carried.record, wantRecords));
            console.info(WantsSaved.carriedSaid(carried.many));
        }
        return names.filter(name => !WantsSaved.isAsk(name));
    }
    // Each ask he put off that stands still, with its session,
    // { session, one }, those he cleared (`cleared`) or those he saved
    // for later: by the same test of what he can act on from here as
    // `wanting` lists those that need him by.
    function heldAsks(cleared) {
        const each = [];
        for (const session of running.concat(parked)) {
            const address = String(session.address ?? "").toUpperCase();
            if (wantRecords[address] === undefined
                    || !(reachable(session) || notReached(session) > 0))
                continue;
            for (const one of everyAsked(address).filter(ask => ask.putOff === true
                    && (ask.cleared === true) === cleared))
                each.push({ session, one });
        }
        return each;
    }
    // Those he saved for later: For You's Later lists these, as its
    // Needs You lists those of `wanting`. One the daemon holds for its
    // hour that the record holds none of is among them.
    readonly property var savedAsks: heldAsks(false)
    // Those he cleared, which For You's History lists while each stands,
    // saying when he cleared it (`one.clearedAt`).
    readonly property var clearedAsks: heldAsks(true)
    // The sessions whose first ask is one of those, as savedWanting
    // lists those whose first ask he saved.
    readonly property var clearedWanting: clearedAsks.filter(each => each.one.beside !== true)
        .map(each => each.session).sort(Waiting.askedBefore)
    // The sessions whose first ask is one of them, as `wanting` lists
    // those whose first ask needs him.
    readonly property var savedWanting: savedAsks.filter(each => each.one.beside !== true)
        .map(each => each.session).sort(Waiting.askedBefore)
    // Whether the ask named `known` of the session at `address` is saved
    // for later, and when he saved it, in milliseconds: 0 where the
    // record says no time, or the daemon alone holds it.
    function wantSaved(address, known) {
        return everyAsked(address).some(one => String(one.known ?? "") === String(known ?? "")
            && one.putOff === true && one.cleared !== true);
    }
    function wantSavedAt(address, one) {
        const record = wantRecords[String(address).toUpperCase()];
        return WantsSaved.savedAt(wantsLeft, address,
            WantsLeft.leftAs(wantsLeft, address, one, record));
    }
    // He brings back the ask named `known` of the session at `address`,
    // with ss in Later or with u after saving it (`undone`): the record
    // lets it go, so it needs him again and is owed no telling, and the
    // daemon is asked to take its own hold of it back (wants.rs). Gives
    // what the record held of that session, which wantSavedAgain puts
    // back as it was, its telling as it stood.
    function wantBroughtBack(address, known, undone) {
        reopenKind.ask({ ask: "not-now", address: String(address), known: String(known ?? ""),
            back: true });
        const one = everyAsked(address)
            .find(ask => String(ask.known ?? "") === String(known ?? "")) ?? null;
        if (one !== null)
            wantHadByHim(address, one);
        return wantLetGo(address, known, undone === true ? "undone" : "back");
    }
    // He brought `one`, a thing the session at `address` asks, back
    // himself, so it is one he has had: it has gone by the bell, for
    // nothing, as one rung has, and the notice of the one the bell last
    // rang for is let go where that is it. So its row's return sounds
    // nothing and puts no notice up, whether or not it went by the bell
    // before he saved it: one the daemon alone held saved, or one out of
    // his reach as he saved it, never had, and brought back the daemon
    // serves it ringing as any ask (DM2UB0's terms, 2026-12-18).
    function wantHadByHim(address, one) {
        const raising = WantRaisings.wantTold(address, one);
        told[String(one.known ?? "")] = true;
        if (raising !== "")
            told[raising] = true;
        wentBy += 1;
        if (rung === WantRaisings.wantKeptBy(address, one))
            rung = "";
    }
    // The record lets the ask named `known` of the session at `address`
    // go, the journal told `why` as it leaves Later (savedMoved). Gives
    // what the record held of that session.
    function wantLetGo(address, known, why) {
        const where = String(address).toUpperCase();
        const one = everyAsked(where)
            .find(ask => String(ask.known ?? "") === String(known ?? "")) ?? null;
        const was = wantsLeft[where];
        if (one !== null)
            savedWhy[`${where} ${one.wants ?? ""}`] = why;
        wantsLeave(WantsSaved.without(wantsLeft, where, one === null ? known
            : WantsLeft.leftAs(wantsLeft, where, one, wantRecords[where]) || known));
        return was;
    }
    // The daemon saved an ask he pressed to save not, holding as many as
    // it keeps for later (wants.rs's later-full, with how many that is):
    // nothing leaves, so the record lets it go, it needs him as it did,
    // and what listens says so where he pressed (launcher/Now.qml).
    signal savedFull(int most)
    function wantUnkept(address, known, answer) {
        if (answer?.error?.code !== "later-full")
            return;
        wantLetGo(address, known, "full");
        savedFull(Number(answer.error.most) || savedAsks.length);
    }
    function wantSavedAgain(address, known, was) {
        const where = String(address).toUpperCase();
        wantsAsk(String(address), String(known ?? ""));
        if (was !== undefined)
            wantsLeave(Object.assign({}, wantsLeft, { [where]: was }));
    }
    // Why each ask that leaves Later by a key of his does, by its
    // session's address and its kind, until the journal has said it
    // (savedMoved). Plain, so writing it notifies nothing.
    readonly property var savedWhy: ({})
    // The asks standing in Later as the journal counts them
    // (WantsSaved.js's standingSaid), and what each was as it last
    // stood there: its session, when it was raised and when he saved it.
    readonly property string savedStanding: WantsSaved.standingSaid(savedAsks.map(each => ({
        address: each.session.address, kind: each.one.wants ?? "" })))
    property string savedStood: ""
    property var savedWas: ({})
    onSavedStandingChanged: savedMoved()
    // Tells the journal of each ask that left Later: by his key, by its
    // session asking it no more, or back in what needs him where its
    // session asks something that isn't it, which its row there says at
    // its side (wantReturned). Only what it asks being new brings one
    // back: neither his having been to its session nor the clock does.
    // One whose clearing his u took back was never saved, and says
    // nothing as the daemon lets its hour's hold go.
    function savedMoved() {
        const left = WantsSaved.gone(savedStood, savedStanding);
        const was = savedWas;
        const now = {};
        for (const each of savedAsks) {
            const address = String(each.session.address).toUpperCase();
            now[`${address} ${each.one.wants ?? ""}`] = { address,
                since: String(each.one.since ?? ""), at: wantSavedAt(address, each.one) };
        }
        savedStood = savedStanding;
        savedWas = now;
        const returned = Object.assign({}, wantsReturned);
        for (const key of left) {
            const ask = was[key];
            const why = savedWhy[key] ?? "";
            delete savedWhy[key];
            if (ask === undefined || why === "uncleared")
                continue;
            const anew = (asksStanding[ask.address] ?? [])
                .map(one => Date.parse(String(one.since ?? "")))
                .filter(since => why === "" && since > ask.at);
            if (anew.length === 0) {
                console.info(WantsSaved.leftSaid(ask, why, savedAsks.length));
                continue;
            }
            returned[ask.address] = "saved";
            console.info(WantsSaved.backSaid(ask));
        }
        wantsBack(returned);
    }
    // Holds which sessions' asks are back (`returned`), each said only
    // while its session asks him something that stands.
    function wantsBack(returned) {
        for (const address of Object.keys(returned)) {
            if ((asksStanding[address] ?? []).length === 0)
                delete returned[address];
        }
        if (JSON.stringify(returned) !== JSON.stringify(wantsReturned))
            wantsReturned = returned;
    }
    // The asks he cleared that stand still, said as those in Later are,
    // and what each was as it last stood so.
    readonly property string clearedStanding: WantsSaved.standingSaid(clearedAsks.map(each => ({
        address: each.session.address, kind: each.one.wants ?? "" })))
    property string clearedStood: ""
    property var clearedWas: ({})
    // Those of them his u took back, by session and kind, until read
    // here. Plain, so writing it notifies nothing.
    readonly property var clearsUndone: ({})
    onClearedStandingChanged: clearedMoved()
    // Tells the journal of each ask he cleared that is back in what needs
    // him, its session asking something that isn't it, which its row
    // there says at its side (wantReturned). One that left by his u has
    // said so, and one its session asks no more says nothing.
    function clearedMoved() {
        const left = WantsSaved.gone(clearedStood, clearedStanding);
        const was = clearedWas;
        const now = {};
        for (const each of clearedAsks) {
            const address = String(each.session.address).toUpperCase();
            now[`${address} ${each.one.wants ?? ""}`] = { address,
                at: Number(each.one.clearedAt ?? 0) };
        }
        clearedStood = clearedStanding;
        clearedWas = now;
        const returned = Object.assign({}, wantsReturned);
        for (const key of left) {
            const ask = was[key];
            const undone = clearsUndone[key] === true;
            delete clearsUndone[key];
            const anew = ask === undefined || undone ? []
                : (asksStanding[ask.address] ?? []).filter(
                    one => Date.parse(String(one.since ?? "")) > ask.at);
            if (anew.length === 0)
                continue;
            returned[ask.address] = "cleared";
            console.info(WantsCleared.backSaid(ask));
        }
        wantsBack(returned);
    }
    // Why the ask of the session at `address` is back in what needs him:
    // what it asks changed since he "saved" one of its for later, or
    // since he "cleared" one; "" for one he put none of off. In memory
    // alone, so a shell started again says it of none.
    property var wantsReturned: ({})
    function wantReturned(address) {
        return String(wantsReturned[String(address).toUpperCase()] ?? "");
    }
    // The sessions owed the telling of an ask he saved that are awake to
    // take it, their addresses as one line: what tells them reads it, so
    // one waking is told (launcher/Now.qml).
    readonly property string wantsOwedAwake: {
        const awake = running.map(one => String(one.address ?? "").toUpperCase());
        return WantsSaved.owed(wantsLeft).map(one => one.address)
            .filter(address => awake.includes(address)).sort().join(" ");
    }
    // Tells each session owed it that he saved its ask for later, in
    // `words`, once, as the machine's own line and no going there of his
    // (steerUnasked): one awake is told, and its ask marked told once the
    // node has put the line; one parked is not woken for it, and one the
    // node lists no more can't be, so each stays owed, the journal told
    // why once a shell. One whose line the node didn't put stays owed too
    // and is told at the next asking.
    readonly property var wantsTelling: ({ going: {}, said: {} })
    function wantsTell(words) {
        const awake = running.map(one => String(one.address ?? "").toUpperCase());
        const resting = parked.map(one => String(one.address ?? "").toUpperCase());
        for (const owed of WantsSaved.owed(wantsLeft)) {
            const since = String(everyAsked(owed.address)
                .find(one => String(one.known ?? "") === owed.known)?.since ?? "");
            const ask = { address: owed.address, since };
            tellOnce({ address: owed.address, known: owed.known,
                key: `${owed.address} ${owed.known}`,
                how: WantsSaved.telling(owed.address, awake, resting),
                said: ending => WantsSaved.toldSaid(ask, ending) }, words);
        }
    }
    // Tells one session `words` of an ask of its own he put off, as
    // wantsTell and clearsTell each do: `telling` names it (`address`,
    // `known`, and `cleared` where the line is of a clearing), the `key`
    // its telling is kept under, `how` it stands ("tell" where the line
    // may be put now, else why not) and `said`, the journal's line of
    // each ending, written once a shell. Put, its ask is marked told
    // where it is still what the line was of; one going already is not
    // put twice.
    function tellOnce(telling, words) {
        const key = telling.key;
        const once = ending => {
            if (wantsTelling.said[key] !== ending)
                console.info(telling.said(ending));
            wantsTelling.said[key] = ending;
        };
        if (telling.how !== "tell") {
            once(telling.how);
            return;
        }
        if (wantsTelling.going[key] === true)
            return;
        wantsTelling.going[key] = true;
        steerUnasked(telling.address, { text: words, from: "machine" }, put => {
            delete wantsTelling.going[key];
            if (put)
                wantsLeave(WantsSaved.told(wantsLeft, telling.address, telling.known,
                    telling.cleared === true));
            once(put ? "told" : "untold");
        });
    }
    // The sessions owed the telling of an ask he cleared that are awake
    // and in reach to take it, their addresses as one line, read as
    // those owed a saving's are (wantsOwedAwake).
    readonly property string clearsOwedAwake: WantsCleared.owed(wantsLeft)
        .map(one => one.address).filter(address => clearTellsNow(address)).sort().join(" ")
    // The ask of the session at `address` held to be the one put off
    // under the name `known`, as it stands now, or null: one raised anew
    // stands under another name than the record keeps.
    function askHeldAs(address, known) {
        const record = wantRecords[address];
        return record === undefined ? null : WantsLeft.everyAsked(record).find(
            one => WantsLeft.leftAs(wantsLeft, address, one, record) === known) ?? null;
    }
    // Tells each session owed it that he cleared its ask, in `words`,
    // once, as the machine's own line and no going there of his
    // (steerUnasked), which takes a turn to read it: one awake and in
    // reach is told, and its ask marked told once the node has put the
    // line; one parked is not woken for it, and one out of reach or
    // listed no more can't be told, so each stays owed, the journal told
    // why once a shell, and is told as it is back. Its clearing stands
    // meanwhile, kept at his side.
    function clearsTell(words) {
        const upper = list => list.map(one => String(one.address ?? "").toUpperCase());
        const lists = { awake: upper(running), parked: upper(parked),
            unreached: upper(running.concat(parked).filter(one => one.reachable === false)) };
        for (const owed of WantsCleared.owed(wantsLeft)) {
            const ask = { address: owed.address,
                since: String(askHeldAs(owed.address, owed.known)?.since ?? "") };
            tellOnce({ address: owed.address, known: owed.known, cleared: true,
                key: `cleared ${owed.address} ${owed.known}`,
                how: WantsCleared.telling(owed.address, lists),
                said: ending => WantsCleared.toldSaid(ask, ending) }, words);
        }
    }
    // The asks he put off that the daemon was asked to put off and hasn't
    // yet said are, each name with its session's address: once its hour
    // for one is over it
    // says so, and is asked again, so Agents' own row for that ask stays
    // as quiet as For You is (WantsLeft.js's again says why). Looked for
    // as the daemon's records move and as the asks put off do, though
    // not while it's away with one unheard, which its next words ask.
    // An ask shown to be one he put off raised anew is asked for too, by
    // the name it stands under, and the names asked for so are kept, so
    // no more than a few are for one ask he put off (wantsStood).
    property var wantsAgain: ({})
    property var wantsStood: ({})
    function wantsRenew() {
        if (wantsUnheard)
            return;
        const due = WantsLeft.again(wantsLeft, wantRecords, wantsAgain, wantsStood);
        wantsAgain = due.asked;
        wantsStood = due.stood;
        for (const one of due.ask) {
            // Said as it's asked: whether the daemon heard isn't known
            // yet. And said as what it is: his own ask said again, or a
            // name he never saw, which the journal else told as his. One
            // he cleared is said cleared, never put off.
            const whose = Viewers.idSaid(one.address, wordsShown);
            const asking = "sessions: asking the agents daemon to put off";
            const cleared = one.cleared === true;
            console.info(one.standsFor !== undefined
                ? `${asking} an ask of ${whose} raised anew, the same in whole as the one he `
                    + `${cleared ? "cleared" : "put off"} there`
                : cleared ? `${asking} again the ask of ${whose} he cleared`
                : `${asking} again the ask he put off of ${whose}`);
            wantsAsk(one.address, one.known, undefined, one.cleared === true);
        }
    }
    // Asks the daemon to put an ask off. One it wasn't there to hear is
    // held as asked no longer, and asked again as it next says anything
    // (WantsLeft.js's unheard says why).
    property bool wantsUnheard: false
    // Saved for later, which the daemon holds with no hour to end it
    // (wants.rs), so nothing he saved is served as needing him between
    // its hour's end and the shell's asking again. One he cleared
    // (`hour`) is held by the daemon's hour and is none it saves, so it
    // takes no place among those; the record here keeps it quiet
    // between an hour's end and the asking again (WantsLeft.js's ringing).
    function wantsAsk(address, known, then, hour) {
        const ask = { ask: "not-now", address: address, known: known };
        reopenKind.ask(hour === true ? ask : Object.assign(ask, { later: true }), answer => {
            root.wantsHeard(address, known, answer, hour === true);
            if (then)
                then(answer);
        });
    }
    function wantsHeard(address, known, answer, hour) {
        // One it won't do is said, by its code where that is one: read
        // for nothing, a row left in alert said nowhere why. It is asked
        // no more while that ask stands (WantsLeft.js's again). And one
        // it put off without saving, as a daemon from before it kept any
        // for later answers, is said too: it is back at the hour's end.
        const whose = Viewers.idSaid(String(address).toUpperCase(), wordsShown);
        if (answer?.error !== undefined) {
            const code = String(answer.error?.code ?? "");
            console.info(`sessions: the agents daemon wouldn't put off an ask of ${whose} (`
                + `${/^[a-z][a-z-]{0,31}$/u.test(code) ? code : "no code said"}), so it is asked `
                + `no more while that ask stands`);
        } else if (answer !== null && answer?.later !== true && !hour) {
            console.info(`sessions: the agents daemon put off an ask of ${whose} and did not `
                + `save it for later: its answer names no later, so it is asked again each `
                + `time its put-off ends`);
        }
        if (answer !== null)
            return;
        wantsAgain = WantsLeft.unheard(wantsAgain, address, known);
        wantsUnheard = true;
    }
    function wantsHeardAgain() {
        if (!wantsUnheard)
            return;
        wantsUnheard = false;
        wantsRenew();
    }
    // The time an ask is put off at: now, but for a case that says its own.
    property var wantsClock: () => Date.now()
    // The asks Joel put off, each by its session's address in capitals
    // (WantsLeft.js says what one holds), kept through the shell's
    // restarts and let go as a session asks something else.
    property var wantsLeft: ({})
    function wantsLeave(left) {
        if (JSON.stringify(left) === JSON.stringify(wantsLeft))
            return;
        wantsLeft = left;
        wantsKeep();
        wantsRenew();
    }
    onWantRecordsChanged: {
        wantsLeave(WantsLeft.standing(wantsLeft, wantRecords));
        wantsRenew();
    }
    // Written one at a time, so no key waits on the disk, the last asked
    // for landing last, and a write that fails said once a shell (Kept.js
    // says why).
    property var wantsKeeping: Kept.idle()
    property bool wantsFailSaid: false
    function wantsKeep() {
        const text = JSON.stringify(wantsLeft);
        const asked = Kept.asked(wantsKeeping, text, wantsLeftFile.text());
        wantsKeeping = asked.state;
        if (asked.write)
            wantsLeftFile.setText(text);
    }
    // A write ended, `failed` saying why where it wasn't saved.
    function wantsKept(failed) {
        if (failed !== "" && !wantsFailSaid) {
            wantsFailSaid = true;
            console.warn(`sessions: ${Kept.failedSaid("the asks put off", failed)}`);
        }
        const ended = Kept.ended(wantsKeeping);
        wantsKeeping = ended.state;
        if (ended.again)
            Qt.callLater(() => root.wantsKeep());
    }
    FileView {
        id: wantsLeftFile
        path: Quickshell.statePath("wants-put-off.json")
        // Read once, below, and never behind the shell's back.
        preload: false
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: root.wantsKept("")
        onSaveFailed: error => root.wantsKept(FileViewError.toString(error))
        // Read before anything asks what was put off, waiting on the file
        // this once: read behind the shell's back, every ask put off needed
        // him again until it landed, and one put off before then was
        // written over what the file held.
        Component.onCompleted: root.wantsLeft = WantsLeft.read(wantsLeftFile.text(),
            Date.now())
        // As the shell stops, a write still going or owed is written
        // before it goes.
        Component.onDestruction: {
            if (!Kept.owedAtStop(root.wantsKeeping))
                return;
            wantsLeftFile.blockWrites = true;
            wantsLeftFile.setText(JSON.stringify(root.wantsLeft));
        }
    }
    // Everything the session at `address` asks him, as the daemon serves
    // it: the first it asks, then what stands beside that, whether or not
    // each rings. Each says whether it's put off (`putOff`), by the
    // daemon's hour or as one he put off whose ask still stands, so what
    // lists them shows each by itself (For You's rows); and one he
    // cleared says so (`cleared`) and when (`clearedAt`), as the record
    // here keeps it, which the daemon knows nothing of.
    function everyAsked(address) {
        const record = wantRecords[String(address).toUpperCase()];
        if (record === undefined)
            return [];
        return WantsLeft.everyAsked(record).map(one => {
            const held = WantsLeft.heldBy(wantsLeft, record.address, one, record);
            return Object.assign({}, one, { putOff: one.putOff === true || held !== null },
                held?.cleared === true ? { cleared: true, clearedAt: held.at } : {});
        });
    }
    // Who the daemon says the want of the session at `address` is, or "".
    function wantKnown(address) {
        return String(wantRecords[String(address).toUpperCase()]?.known ?? "");
    }
    // What the want of the session at `address` says as the daemon serves its line
    // (wants.rs's line), "" where it serves no want of it or holds the line back.
    function wantLine(address) {
        return String(wantRecords[String(address).toUpperCase()]?.said ?? "");
    }
    // The daemon's want records by address, in capitals.
    readonly property var wantRecords: {
        void reopenKind.revision;
        const by = {};
        for (const one of Object.values(reopenKind.held)) {
            if (one.kind === "want")
                by[String(one.address).toUpperCase()] = one;
        }
        return by;
    }
    // The addresses whose wants are put off, in capitals: those the daemon
    // says are, for their hour, and those Joel put off whose ask still
    // stands as he saw it (wantsLeft). A session is put off by the first
    // it asks, read as everyAsked reads each, so the two can't differ.
    readonly property var putOff: {
        const by = {};
        for (const address of Object.keys(wantRecords)) {
            if (everyAsked(address)[0].putOff)
                by[address] = true;
        }
        return by;
    }

    // Where each session's window sat, by the session's own id, each boot's
    // (this one's and the one before), and every other window's place beside
    // them by its program and title (`others`), kept by the agents daemon
    // once the windows have been still a moment (modules/agents's
    // arrangement.rs), so Reopen Them All puts every one back on its
    // workspace in its order after a cold boot.
    readonly property var arrangementRead: {
        void reopenKind.revision;
        const read = reopenKind.held["arrangement:agents"]?.arrangement;
        return read?.v === 1 && read.boots && typeof read.boots === "object" ? read : {};
    }
    readonly property var arrangement: arrangementRead.boots ?? {}
    readonly property var arrangedOthers: arrangementRead.others
        && typeof arrangementRead.others === "object" ? arrangementRead.others : {}
    // Each boot's portals, where each sat and the cell it showed (the
    // daemon's portals.rs), which his press on the Portal after a boot opens again.
    readonly property var arrangedPortals: arrangementRead.portals
        && typeof arrangementRead.portals === "object" ? arrangementRead.portals : {}
    // What a reopen puts the sessions by, each boot's places by session id
    // and the boot being restored, said for the test as it changes, since a
    // reopen asked before both are heard puts every session nowhere (at
    // 9bceeeda and a9f253f9, by 2026-11-19). Nothing while reports are off.
    readonly property string placesHeard: {
        if (!Options.reports)
            return "";
        const kept = Object.keys(arrangement).sort()
            .map(boot => `${boot}: ${Object.keys(arrangement[boot] ?? {}).sort().join(" ")}`)
            .join(", ");
        return `heard places kept for ${kept || "no boot"}, restoring ${restoring.boot || "no boot"}`;
    }
    onPlacesHeardChanged: {
        if (placesHeard !== "")
            Report.say(placesHeard);
    }
    // The boot kept beside this one, as the daemon keeps it: the boot being
    // restored when its places are kept, else the other kept.
    function arrangedBefore() {
        if (restoring.boot !== "" && restoring.boot !== bootId && arrangement[restoring.boot])
            return restoring.boot;
        return Object.keys(arrangement).find(boot => boot !== bootId) ?? "";
    }
    // Each connector's screen as niri describes it (Places.js), asked for
    // as the windows settle and as they're reopened, since a dock or a boot
    // can move a screen to another connector. Kept as last said when niri
    // doesn't answer. niri never answers a request it refused, nor one
    // sent on a connection that closed, so Reopen Them All waits no more
    // than screensPatience on it, rather than never reopening at all.
    property var screens: ({})
    // The screens connected now, of those last said (Places.connected), for
    // anything sending a window or a workspace to one.
    function screensThere() {
        return Places.connected(screens, Object.values(Niri.workspaces ?? {}));
    }
    property var screensWaiting: []
    // Those of the looks waiting that begin a walk (reopenAll), answered
    // before the rest, in the order they asked. The looks waiting are let go
    // before any is answered, so a look begun before his press, as the
    // windows settling ask one, was answered ahead of the walk's own with
    // nothing held (placingNow), and put the windows open then back before a
    // session was placed: a chat kept on a workspace of its own landed on
    // the one the sessions were then asked onto
    // (vm-desktop-launcher-finds-sessions, 2026-12-12). Answered first, a
    // walk has begun, and holds, before any other look's answer moves a
    // thing. Kept beside the list rather than as a count of walks to begin,
    // which a throw between its rise and its fall would leave holding every
    // move until the shell started again.
    property var walksWaiting: []
    function lookAtScreens(then, walk) {
        screensWaiting = screensWaiting.concat([then]);
        if (walk === true)
            walksWaiting = walksWaiting.concat([then]);
        if (screensWaiting.length > 1)
            return;
        screensPatience.restart();
        Niri.request("Outputs", answer => {
            screensUnheard = 0;
            if (answer?.Outputs)
                screens = Places.screensOf(answer.Outputs);
            screensLooked();
        });
    }
    function screensLooked() {
        screensPatience.stop();
        const waiting = screensWaiting;
        const walks = walksWaiting;
        screensWaiting = [];
        walksWaiting = [];
        walks.concat(waiting.filter(then => !walks.includes(then))).forEach(then => then());
    }
    // Looks in a row niri has left unanswered. A screen that came while
    // niri lagged, as at a redock on 2026-11-15, was never seen, so the
    // workspaces waiting for it (comeHome) stayed away with nothing to look
    // again: so while any wait, an unanswered look is tried again, for
    // about a minute, a niri that never answers being one gone.
    property int screensUnheard: 0
    Timer {
        id: screensPatience
        interval: 2000
        onTriggered: {
            root.screensLooked();
            if (Object.keys(root.awayFrom).length === 0 || root.screensUnheard >= 15)
                return;
            root.screensUnheard += 1;
            console.info(`sessions: niri didn't say its screens in 2 s, so looking again`);
            arranging.restart();
        }
    }
    Timer {
        id: arranging
        interval: 2000
        onTriggered: root.lookAtScreens(() => {
            root.comeHome();
            root.putBackOpen();
        })
    }
    // A session's window found, as when a kitty has said which of its
    // windows is whose, can be what a session handed over waits for to
    // go beside its kin (placeQuietly), one opened behind the lock among
    // them (placeBehind). One moved onto pi's host has its viewer opened
    // where it was (viewKept).
    onRunningChanged: {
        const listed = owner => Places.hostSays(owner, root.hostList(owner));
        root.begunAt = Reopening.seenRunning(root.begunAt, root.running, listed);
        root.begunIn = Reopening.seenRunning(root.begunIn, root.running, listed);
        root.rowsShown();
        arranging.restart();
        root.placeOpened();
        root.viewKept();
        if (root.placeable() && (root.reopening?.behind.length ?? 0) > 0)
            root.placeBehind();
        root.refusedJudged();
    }
    onParkedChanged: root.refusedJudged()
    // A pi begun that ended since, never having said it runs, may be begun
    // again at once (Reopening.seenEnded).
    onEndingChanged: root.begunAt = Reopening.seenEnded(root.begunAt, root.ending,
        root.handedBack)
    // Joel going away lets a moved session's kept viewer open (viewKept).
    Connections {
        target: Away
        function onNowChanged() {
            root.viewKept();
        }
    }
    Connections {
        target: Niri
        function onLayoutsChanged() {
            arranging.restart();
            root.placeOpened();
            root.settleReopenedSoon();
        }
        // A screen coming or going changes the workspaces alone, and one
        // that comes may be where workspaces wait to go (comeHome), or
        // where a session reopened meanwhile goes.
        function onWorkspacesChanged() {
            root.noteGone();
            if (Object.keys(root.awayFrom).length > 0)
                arranging.restart();
            root.placeOpened();
            root.settleReopenedSoon();
        }
        // niri gives the keys back to a window only once it has let the
        // lock go itself (lockGone).
        function onFocusedChanged() {
            if (!root.behindTheLock && !root.lockLetGo && Niri.focused !== null)
                root.lockGone();
        }
        // A workspace focused or one gone changes where a moved session's
        // viewer may open (viewKept).
        function onRevisionChanged() {
            root.viewKept();
        }
        function onWindowOpenedOrChanged(window) {
            root.windowHeard(window);
        }
    }
    // The window a session being reopened opens in, placed once niri has
    // laid it out, and the next begun; never a terminal of Joel's. Called
    // by the signal's handler, and by a test, where a throw from a signal
    // is only warned of.
    function windowHeard(window) {
        heardWindow(window);
        viewerCame(window);
        portalCame(window);
        focusOpened(window);
        if (reopening && window.session === true)
            reopenedWindow(window.id);
        // Where Joel went before niri listed it, followed now it's known
        // whether it's one of the walk's own.
        if (String(reopening?.unlisted) === String(window.id)
            && String(Niri.current) === String(window.id))
            followJoel(reopening);
        placeOpened();
        settleReopenedSoon();
        if (puttingBack !== null && !placingNow())
            putBack(window);
    }
    // Whose a new window is: the session's opened with its app id
    // (inSessions), the one being reopened now or one given up on before
    // its window came, which goes to its own workspace. Any other, a
    // start or a terminal of Joel's meanwhile, is none of theirs. A slow
    // first kitty after a cold boot once had its window taken for the next
    // one's, by the order they came in, and both misplaced.
    function reopenedWindow(id) {
        const going = reopening;
        const opened = Niri.windows[id]?.opened ?? "";
        // Another program's window under a viewer's name is never the one
        // waited on, as nothing else takes it for a viewer (drawnHere):
        // its place would go to it, and the viewer come unplaced.
        if (opened.startsWith("pi-hosted.") && !drawnHere(Niri.windows[id]))
            return;
        const late = going.late.find(one => one.classed === opened);
        if (opened !== "" && late) {
            console.info(`sessions: window ${id} came late, ${late.id}'s by its app id`);
            going.late = going.late.filter(one => one !== late);
            // One he asked for is where he is only where he can see it,
            // as in time (placeOpened).
            if (late.asked !== true)
                root.openedForWalk(going, id);
            else if (root.placeable())
                root.askedOpened(going, id);
            root.letGoWaitedFor(late);
            root.besideKept(id, late.kept);
            if (!root.placeable()) {
                going.behind.push({ entry: { id, at: late.at, away: late.away,
                    quiet: late.quiet === true }, waiting: late });
                return;
            }
            if (late.quiet && late.at === null) {
                root.placeQuietly(id, late);
                if (going.late.length === 0 && going.queue.length === 0 && !going.waiting
                    && going.looking === null && !going.settling)
                    root.reopenDone();
                return;
            }
            const entry = { id, at: late.at, away: late.away, quiet: late.quiet === true };
            const running = going.queue.length > 0 || going.waiting !== null
                || going.looking !== null;
            // Placed now while the rest are still being reopened, and by
            // the check after them; once that's done, by its own check.
            if (running && entry.at !== null)
                entry.landed = root.placeSession(entry, root.besideOf(going.placed)) === "held";
            if (entry.at !== null)
                going.placed.push(entry);
            if (going.settling)
                root.settleReopenedSoon();
            else if (!running)
                root.settleReopened();
            return;
        }
        const waiting = going.waiting;
        if (waiting && waiting.opened === null && opened !== "" && waiting.classed === opened) {
            waiting.opened = id;
            root.letGoWaitedFor(waiting);
        }
    }
    // Lets go the place kept for a viewer the walk opened to wait for its
    // host, once its window has come: kept, viewKept would open a second
    // one by itself once the host serves it, as on 20 November.
    function letGoWaitedFor(waiting) {
        if (waiting.letGo !== true || keptPlaces[waiting.id] === undefined)
            return;
        const kept = Object.assign({}, keptPlaces);
        delete kept[waiting.id];
        keepPlaces(kept);
    }
    // The session being reopened, once its window is laid out: put where
    // it was kept, beside the sessions back before it, and the next begun.
    // It's placed by those, as niri has them now, never by what's focused
    // or by a workspace's id found before it opened: niri opens a window
    // beside whatever column is focused, which Joel moves as he clicks,
    // types or switches workspaces meanwhile, and a screen that drops and
    // comes back makes its workspaces again. At the 21:55 boot on
    // 2026-11-02 the monitor did so mid-reopen, and the first session of
    // its second workspace stayed at the end of its first. One with no
    // place kept stays beside Joel, where it opened.
    function placeOpened() {
        const waiting = reopening?.waiting;
        if (!waiting || waiting.opened === null || !Niri.windows[waiting.opened])
            return;
        const entry = { id: waiting.opened, at: waiting.at, away: waiting.away,
            quiet: waiting.quiet === true };
        // Behind the lock it's placed once the lock is let go, and the next
        // is begun now, so every session handed over meanwhile runs.
        if (!root.placeable()) {
            // Noted now, as it may take the keys as it opens and fall out
            // of behind with no place kept once the lock lets go.
            if (waiting.asked !== true)
                root.openedForWalk(reopening, entry.id);
            reopening.behind.push({ entry, waiting });
            root.besideKept(entry.id, waiting.kept);
            root.landingLeft(reopening);
            reopening.waiting = null;
            reopenPatience.stop();
            reopenSoon();
            return;
        }
        if (!waiting.said) {
            waiting.said = true;
            console.info(`sessions: ${waiting.id} opened as window ${entry.id} at `
                + root.sitsSaid(entry.id));
            // One handed over to be focused by itself, as Joel's Reopen or
            // a session's spawn asks alike, is where he is now (askedOpened).
            // Any other opened where its place was focused has the keys the
            // walk gave it, given back from as a move's are.
            if (waiting.asked === true) {
                root.askedOpened(reopening, entry.id);
            } else {
                root.openedForWalk(reopening, entry.id);
                if (waiting.focuses === true)
                    root.focusedForWalk([entry.id]);
            }
        }
        if (entry.at !== null) {
            const placed = root.placeSession(entry, root.besideOf(reopening.placed));
            if (placed === "waiting")
                return;
            // One that opened where it goes has landed, and settling never
            // moves it again (settleNextReopened). The entry is the list's
            // own, never bound, so marking it is no binding's write.
            entry.landed = placed === "held";
            reopening.placed.push(entry);
        } else if (entry.quiet && root.placeQuietly(entry.id, waiting) === "waiting") {
            return;
        }
        root.besideKept(entry.id, waiting.kept);
        root.landingLeft(reopening);
        reopening.waiting = null;
        reopenPatience.stop();
        reopenSoon();
    }
    // Puts a session another session started, with no place kept, with its
    // quest's sessions, or beside the one that started it, else leaves it
    // where it opened, beside Joel's column, all without the focus: Joel types on in his
    // window, and his workspace stays (Joel, 2026-11-02: "when quests load
    // up new sessions, i often end up typing into them by accident"). niri
    // puts a window moved so just right of the column last active there.
    // "waiting" while niri hasn't laid it out.
    // A session's kin among `others`: the session that asked for it
    // (`from`), since an orchestrator starts its sessions where it is
    // (Joel, 2026-11-07), else one on its own quest.
    // Its orchestrator comes first, by the address the harness hands it
    // over with, else the one a session on its own quest says: one an
    // orchestrator starts for another's tree goes with that tree, never with
    // the starter (P9R1KI, 2026-11-08 [38061f98]).
    function kinOf(others, one) {
        const by = root.orchestratorOf(others, one);
        return others.find(session => by !== "" && session.presence.orchestrates === by)
            ?? others.find(session => one.from !== "" && session.presence.session === one.from)
            ?? others.find(session => one.quest !== "" && session.presence.quest === one.quest);
    }
    function orchestratorOf(others, one) {
        if (typeof one.orchestratedBy === "string" && one.orchestratedBy !== "")
            return one.orchestratedBy;
        const sibling = others.find(session => one.quest !== ""
            && session.presence.quest === one.quest
            && typeof session.presence.orchestratedBy === "string");
        return sibling?.presence.orchestratedBy ?? "";
    }
    // Where a session sits, as underOrchestrator reads it: its workspace's
    // id, its column and its quest's title, as its window names it.
    function standing(session) {
        return { workspace: session.window.workspace,
            column: session.window.column ?? 0,
            title: root.named(session.presence).title };
    }
    // Where a session reopened or handed over opens, { workspace, column }
    // by the workspace's id and the column from 1, or null to leave it to
    // niri and the moves after. One with an orchestrator goes home to it
    // first, whatever its kept place says (Joel, 2026-11-13 16:32: "agent
    // sessions only land on the workspace of their orchestrator"): its
    // home is the address Places.homeOf reads, and that workspace is the
    // one named for it, else the one its orchestrator's window sits on,
    // found by who it is rather than by any number a boot gave it; one
    // going there is `withKin`, so it's placed there after, never moved
    // back to a place kept on a workspace its orchestrator has left. A
    // home not open yet, as when a session comes back before its
    // orchestrator, is made on the screen's empty workspace and named
    // for it, so the orchestrator and its sessions gather there whichever
    // comes first. With no home: where it was kept, as the column whereBack
    // says on a workspace there now (Places.opensAt), or, for one given a
    // workspace of its own, last on the one at its number on its screen,
    // else on that screen's last, as focusing them by number did; else its kin's
    // workspace, wherever niri puts it there. Each is opened once the one
    // before it is laid out, so the screen's workspaces are as it left them. niri opens a window on a
    // workspace asked for only by OpenNextWindowOn (core's
    // opens-next-window-on.patch), so it never shows where Joel is first
    // and moves, and nothing takes his focus to put it in place (Joel,
    // 2026-11-07: sessions started in the wrong workspaces). One kept on a
    // workspace not there now, or with a kin whose window isn't told apart
    // from its kitty's yet, gives none, and is moved after. One with
    // neither a kept place nor kin opens on the screen's empty workspace,
    // never on the one Joel is on.
    function opensOn(one, at, beside, home) {
        const others = root.inUse(root.running).filter(session => session.here
            && (session.window !== null || session.kitty !== null)
            && session.presence.session !== one.id);
        const address = home ?? Places.homeOf(one, null);
        const homed = root.homeSpace(one, others, address);
        // One put back at its kept place, not sent home (home ""), still
        // names its workspace for its home should it lead there.
        const naming = home === "" ? Places.homeOf(one, null) : address;
        if (homed !== null)
            return homed;
        // An orchestrator back before its home is named names the workspace
        // it opens on, so its sessions back before its pi says who it is
        // join it rather than make a workspace of their own (homeSpace).
        const into = root.keptOrKin(one, at, beside, others);
        const name = into === null ? "" : into.name || Places.homeToName(one, naming,
            into.workspace, Object.values(Niri.workspaces ?? {}));
        if (name !== "")
            Niri.act({ SetWorkspaceName: { name, workspace: { Id: into.workspace } } });
        return into;
    }
    // Where a session with no home to go to opens, as opensOn says: where
    // it was kept, else beside its kin, else on the screen's empty workspace.
    function keptOrKin(one, at, beside, others) {
        if (at !== null) {
            const where = Places.whereBack(at, beside);
            if (!where.make)
                return { workspace: where.join, column: Places.opensAt(where, beside) };
            // One kept on a workspace named for an orchestrator goes back to
            // the one named so now, whatever its number; else to the
            // screen's empty workspace, niri's last, so a workspace kept is
            // never taken for one of Joel's by a number it had last boot,
            // and that one takes the kept name.
            const back = Reopening.namedBack(at, Object.values(Niri.workspaces));
            const named = back?.join !== undefined ? Niri.workspace(back.join) : null;
            const its = Object.values(Niri.workspaces).filter(one => one.output === at.output)
                .sort((a, b) => a.idx - b.idx);
            const empty = root.lastOn(at.output);
            const emptied = empty !== null ? Niri.workspace(empty) : null;
            const there = named ?? emptied ?? its[its.length - 1];
            if (!there)
                return null;
            const columns = Object.values(Niri.windows)
                .filter(one => one.workspace_id === there.id)
                .map(one => one.layout?.pos_in_scrolling_layout?.[0] ?? 0);
            // Only the empty workspace it found takes the kept name, and
            // only unnamed, as homeToName names: the last with windows may
            // be one Joel named. opensOn sends it, so it's sent once.
            const name = Reopening.keptName(back, there, emptied);
            return { workspace: there.id, column: Math.max(0, ...columns) + 1, name };
        }
        const asked = { from: one.from ?? "", quest: one.quest ?? "",
            orchestratedBy: one.orchestratedBy ?? "" };
        const kin = root.kinOf(others, asked);
        if (!kin?.window || !Niri.workspace(kin.window.workspace))
            return root.quietSpace();
        return { workspace: kin.window.workspace, column: null };
    }
    // The workspace a session goes home to, `home` being its orchestrator's
    // address: the one named so, else its orchestrator's, in title order
    // after it, else one made for it. Null with no home, or with one whose
    // orchestrator's window isn't told apart from its kitty's yet, which is
    // placed once it is (placeQuietly). The orchestrator itself goes to the
    // workspace named for it when its sessions came back first, else to
    // its own kept place, which opensOn names for it.
    function homeSpace(one, others, home) {
        if (home === "")
            return null;
        const named = Object.values(Niri.workspaces).find(space => space.name === home);
        if (one.address === home || one.orchestrates === home)
            return named ? { workspace: named.id, column: null, withKin: true } : null;
        const leader = others.find(session => session.presence.orchestrates === home
            || (session.presence.addresses ?? []).includes(home));
        const standing = leader?.window && Niri.workspace(leader.window.workspace)
            ? root.standing(leader) : null;
        const under = others.filter(session => session.window
            && session.presence.orchestratedBy === home).map(root.standing);
        if (standing !== null && (!named || named.id === standing.workspace))
            return Object.assign(Places.underOrchestrator(one.title ?? "", standing, under),
                { withKin: true });
        if (named)
            return { workspace: named.id, column: null, withKin: true };
        if (leader)
            return null;
        const made = root.quietSpace();
        if (made === null)
            return null;
        Niri.act({ SetWorkspaceName: { name: home, workspace: { Id: made.workspace } } });
        return Object.assign(made, { withKin: true });
    }
    // The empty workspace niri keeps last on the screen in use, where a
    // window opens out of Joel's way; null while that's the one he's on.
    function quietSpace() {
        const output = Niri.workspace()?.output ?? null;
        const empty = output !== null ? root.lastOn(output) : null;
        const there = empty !== null ? Niri.workspace(empty) : null;
        return there && !there.is_focused ? { workspace: there.id, column: null } : null;
    }
    function placeQuietly(id, waiting) {
        const window = Niri.windows[id];
        if (!window || !Niri.workspace(window.workspace_id))
            return "waiting";
        // Its kin among the sessions here with a window, or in a kitty whose
        // window isn't known yet: one whose node hasn't said its window,
        // or one with no app id in a kitty that says which window is whose
        // only once asked again, which this one's window opening in it has
        // just made stale. That kin's window is waited for (running, below),
        // rather than the session left where it opened, on whatever
        // workspace Joel is on (P9R1KI, 2026-11-03: nine of ten builder
        // sessions landed there).
        const others = root.inUse(root.running).filter(session => session.here
            && (session.window !== null || session.kitty !== null)
            && session.window?.id !== id && session.presence.session !== waiting.id);
        const kin = root.kinOf(others, waiting);
        if (kin && kin.window === null)
            return "waiting";
        const into = kin?.window.workspace ?? window.workspace_id;
        if (into === window.workspace_id)
            return "held";
        Niri.act({ MoveWindowToWorkspace: { window_id: id, reference: { Id: into },
            focus: false } });
        return "moved";
    }
    // Puts a session reopened where whereBack says, beside the sessions
    // back before it (Places.js), when it isn't there already: "held" when
    // it was, "standing" when it was but on a screen standing in for its
    // own, "moved", or "waiting" while niri hasn't laid it out or its
    // screen has no workspace yet, as while a screen comes back. One
    // another session handed over (`quiet`), as `quest restore` does, goes
    // to its workspace without the focus, and so wherever niri puts it
    // there, since only a column that's focused can be moved.
    function placeSession(entry, beside) {
        const window = Niri.windows[entry.id];
        const workspace = window ? Niri.workspace(window.workspace_id) : null;
        const column = window?.layout?.pos_in_scrolling_layout?.[0];
        if (!workspace || column === undefined)
            return "waiting";
        const found = Places.whereBack(entry.at, beside);
        const where = found.make ? Object.assign({}, found,
            { output: found.output ?? entry.at.output }) : found;
        // One sent to a workspace by its kept name holds there, though
        // that workspace stands on another screen than the one kept.
        const holds = entry.quiet === true && !where.make ? workspace.id === where.join
            : where.make && Reopening.onNamed(entry.at, workspace)
                || Places.holds(where, { workspace, column }, beside);
        // One that holds on a screen standing in for its own, gone as it
        // opened, only stands there: it hasn't landed, so settling places
        // it again once its screen is back. Taken as landed, two sessions
        // kept on the monitor stayed on the laptop's screen after every
        // screen dropped and came back (screens-keep-places, 2026-11-09).
        if (holds) {
            root.noteAway(entry.away, workspace.id);
            const own = entry.at?.output ?? "";
            return own === "" || workspace.output === own ? "held" : "standing";
        }
        root.askedNiri = false;
        root.focusedIds = [];
        const into = entry.quiet === true ? root.moveQuietly(window, where, workspace)
            : root.moveTo(window, where, workspace, column, beside);
        if (into === null)
            return "waiting";
        console.info(`sessions: window ${entry.id} moved from ${workspace.output} `
            + `${workspace.idx}/${column} toward ${JSON.stringify(where)}, kept at `
            + root.keptSaid(entry.at));
        root.noteAway(entry.away, into);
        // Where the move found it, so settling waits for niri to carry it
        // out (settleWaitMs). Only a move that asked niri something is
        // waited for: one that asked nothing, as a window already in the
        // column it'd be moved to, would wait in vain. It notes when it
        // was asked. The windows the move focused are noted for the walk,
        // so the focus is given back from them while a move is waited for,
        // and niri focusing them isn't taken for Joel's doing; putBack's
        // moves, which leave the keys with the window as Joel just opened
        // it, aren't, so going into it is his.
        entry.moved = root.askedNiri ? { workspace: workspace.id, column,
            tile: window.layout.pos_in_scrolling_layout[1], to: into, at: root.settleClock() }
            : undefined;
        root.focusForWalk(root.focusedIds);
        root.focusedForWalk(root.focusedIds);
        return "moved";
    }
    // Notes the windows the walk focused last, so a wait gives the focus
    // back from them (giveBack). Each focus the walk gives takes it from
    // the window it gave it to before, so only the last act's windows can
    // still hold keys the walk gave: going into an earlier one is Joel's
    // doing, and stays his.
    function focusedForWalk(ids) {
        if (reopening !== null && ids.length > 0)
            reopening.focusedBy = ids.slice();
    }
    // Notes the windows the walk asks niri to focus, in order, so niri
    // focusing one isn't taken for Joel going back to where he began
    // (onCurrentChanged): a join's neighbour may be that window.
    function focusForWalk(ids) {
        if (reopening !== null)
            reopening.focusing = (reopening.focusing ?? []).concat(ids);
    }
    // Notes the windows the shell asks niri to focus as it brings
    // workspaces home or puts windows back, and then Joel's window again
    // (comeHome, putBackOpen): the walk's while one is kept, else its own
    // (focusingAlone), so niri carrying them out is never taken for him
    // leaving the window the last walk left the keys in.
    function focusForShell(ids) {
        if (reopening !== null)
            root.focusForWalk(ids);
        else
            root.focusingAlone = root.focusingAlone.concat(ids);
    }
    property var focusingAlone: []
    // What the last walk leaves as its own once niri carries out its end's
    // focus of `to` (reopenDone), till then or till Joel moves first.
    property var leftWhenFocused: null
    // Notes a window the walk opened, kept after it's placed or its entry
    // let go, so the focus on it is never taken as Joel's (joelsWindow).
    function openedForWalk(going, id) {
        going.windows = (going.windows ?? []).concat([id]);
    }
    // Every window the walk opened or gave the keys to: placed, behind the
    // lock, waited on, come late, or focused last; and any whose app id is
    // that of a session it waits on, whose window may have opened before
    // it's heard. A late one opens focused, as niri focuses every new window
    // but a pi-spawned one. The one the last walk left the keys in counts
    // too while they stay there (leftOwn), so a walk begun there doesn't
    // take it as Joel's as it settles at once, with nothing to open. A walk
    // kept idle for its late windows owns only those, what's behind the
    // lock and what it opened since, and the one it left the keys in while
    // they stay there: the sessions it placed are Joel's to go into, however
    // long it's kept. Where it began is never its own: a window once taken
    // as his stays his as it's joined or settled again.
    function walksOwn(going) {
        const classed = going.late.map(one => one.classed)
            .concat([going.waiting?.classed]).filter(one => one);
        const named = Object.values(Niri.windows)
            .filter(window => classed.includes(window.opened)).map(window => window.id);
        return (going.windows ?? []).concat(going.idle ? [] : going.placed.map(one => one.id),
            going.behind.map(one => one.entry.id), going.focusedBy ?? [],
            [going.waiting?.opened ?? null], named, root.leftOwn)
            .filter(id => id !== null && String(id) !== String(going.began ?? null));
    }
    // Whether the focus is on one of `ids`.
    function focusOnOne(ids) {
        return ids.some(id => String(id) === String(Niri.current));
    }
    // The window of its own the walk last let go or kept idle left the keys
    // in, while they stay there: a late window it was kept for takes the
    // keys as it comes, and a walk beginning or joined there would give a
    // session's window the focus back. Only that one, as with no walk
    // running only Joel and the shell's own round trips move the keys, and
    // those are passed (focusForShell), so the next window he goes to,
    // another of its sessions among them, is his.
    property var leftOwn: []
    // Once Joel is back in the window he began in, wherever the focus goes
    // next is his doing, so no window is given back from until the walk
    // focuses one again; once he's left the last walk's windows, where the
    // next begins is his too; and a walk that can't take where he is from
    // its joins follows him (followJoel). niri carrying out a focus the
    // shell asked for is none of his: those before it in the asks are
    // passed, and any other focus ends them all.
    Connections {
        target: Niri
        function onCurrentChanged() {
            const going = root.reopening;
            const now = id => String(id) === String(Niri.current);
            const asked = (going?.focusing ?? []).findIndex(now);
            const alone = root.focusingAlone.findIndex(now);
            // An ask of the window the keys are in moves nothing, so niri
            // tells nothing for it: those straight after the one carried
            // out are spent with it.
            const aloneLeft = alone < 0 ? []
                : root.pastRepeats(root.focusingAlone.slice(alone + 1));
            if (going) {
                // One asked with no walk running was asked before any of
                // the walk's, so carrying it out passes none of them, even
                // where the walk asked the same window since: niri carries
                // the first ask out first.
                going.focusing = alone >= 0
                    ? aloneLeft.length === 0 ? root.pastRepeats(going.focusing) : going.focusing
                    : asked >= 0 ? root.pastRepeats(going.focusing.slice(asked + 1)) : [];
                going.unlisted = null;
                // Back where he began, by his move or a give-back niri
                // carried out, every focus asked before is spent: only
                // those asked after are still the walk's to give back from.
                if ((going.began ?? null) !== null && now(going.began))
                    going.focusedBy = (going.focusedBy ?? [])
                        .filter(id => going.focusing.some(one => String(one) === String(id)));
            }
            if (root.focusingAlone.length > 0)
                root.focusingAlone = aloneLeft;
            // The walk's end focused a window: once niri carries it out,
            // the keys are left there (reopenDone).
            const once = root.leftWhenFocused;
            const ended = once !== null && now(once.to);
            if (ended)
                root.leftOwn = once.own;
            // A walk begun meanwhile took where the keys were for where the
            // last left them: given back to his window, they're his there,
            // and put back in the last walk's own, it's where they're left.
            if (ended && going && (going.leftIn ?? null) !== null) {
                if (once.own.length === 0) {
                    going.began = once.to;
                    going.back = once.to;
                    going.leftIn = null;
                } else {
                    going.leftIn = once.to;
                }
            }
            if (once !== null && (ended || (asked < 0 && alone < 0)))
                root.leftWhenFocused = null;
            // The last walk's end carried out with neither list holding it
            // any more is spent for the landing, but where it puts the keys
            // may still be his, as it was before there were landings.
            if ((ended || asked >= 0 || alone >= 0) && going)
                root.askCarriedOut(going);
            // A focus in neither list, nor the last walk's end, ends them,
            // and with them what a landing waits on before its own asks: a
            // landing told while they were to come is said, as it's over.
            else if (going?.waiting?.landsOn) {
                going.waiting.landsOn.before = [];
                if (going.waiting.landsOn.told === true)
                    root.landingTold(going, going.waiting.landsOn.how, true);
            }
            if (asked >= 0 || alone >= 0)
                return;
            // The walk's own focus of a place, as niri tells it, is none of
            // his, and keeps what the last walk left.
            const landing = going ? root.walksLanding(going) : null;
            if (landing === "last")
                root.landingTold(going, Niri.current === null ? "niri told its empty workspace"
                    : "niri told its last column", true);
            if (landing !== null)
                return;
            if (root.leftOwn.length > 0 && !root.focusOnOne(root.leftOwn))
                root.leftOwn = [];
            root.followJoel(going);
        }
        // From one empty workspace to another, niri tells no focus, so the
        // keys stay nowhere: its landing on an empty one is told by the
        // workspace in front alone, which changes in place and is counted
        // by `revision`. That's counted before Niri.qml follows the keys
        // (follow), so `current` is where they were: it's told here only
        // where they go nowhere, and a window they go to tells it as the
        // keys do.
        function onRevisionChanged() {
            const going = root.reopening;
            if (!going || (going.waiting?.landsOn ?? null) === null)
                return;
            const keys = Niri.focused ?? Niri.workspace()?.active_window_id ?? null;
            if (keys === null && root.walksLanding(going) === "last")
                root.landingTold(going, "niri told its empty workspace", true);
        }
    }
    // A focus the shell asked, carried out while a landing is waited for.
    // Asked before the landing's own two, where it puts the keys is what
    // those two then move from (landsOnFor), since niri carries asks out in
    // order, and those asked before it are passed. Asked after, landing in
    // its last column, the landing's asks were carried out before it, and
    // every one asked before them too.
    function askCarriedOut(going) {
        const on = going.waiting?.landsOn ?? null;
        if (on === null)
            return;
        const now = id => String(id) === String(Niri.current);
        const before = (on.before ?? []).findIndex(now);
        // Told already, an ask after its own ends it as it was told: this
        // one took the keys away from where it landed, not there.
        const how = before < 0 && on.told === true && on.how !== undefined ? on.how
            : "a focus the shell asked put the keys there";
        if (before >= 0) {
            on.before = root.pastRepeats(on.before.slice(before + 1));
            on.told = root.landingAt(on) === "last";
        } else if (on.told !== true && root.landingAt(on) === "last") {
            on.told = true;
        }
        if (on.told === true)
            root.landingTold(going, how, before < 0);
    }
    // Says once per wait how its landing ended, so the journal tells a
    // landing that took his move from one spent before the walk's own.
    // Told by niri carrying out its own asks, or one after them, every ask
    // before them is `spent` too, so none of them carried out later can
    // open it again. Told while asks before it are still to come, it may
    // open again as they move the keys, so it's said only once none are,
    // and the cases hear it (placeFocused).
    // Until then it keeps how it was told, to say as those asks end.
    signal placeFocused(string id, string how)
    function landingTold(going, how, spent) {
        const on = going.waiting.landsOn;
        on.told = true;
        on.how = how;
        if (spent)
            on.before = [];
        if (on.said === true || on.before.length > 0)
            return;
        on.said = true;
        root.landingSaid(going.waiting.id, how);
    }
    // A landing told but not yet said as its wait ends, said now, as an
    // ask before it niri never told (its window closed on the way) would
    // otherwise leave it unsaid; the line says it was said late, and the
    // asks it was still behind. One never told as its wait ends is said
    // too, since niri telling it later is taken for Joel's move, and the
    // journal should say why.
    signal placeLeftUntold(string id, string line)
    function landingLeft(going) {
        const on = going?.waiting?.landsOn ?? null;
        if (on === null || on.said === true)
            return;
        on.said = true;
        const id = going.waiting.id;
        const before = on.before ?? [];
        if (on.told !== true) {
            const line = SessionLines.placeUntold(id, before, root.wordsShown);
            console.info(line);
            root.placeLeftUntold(String(id), line);
            return;
        }
        root.landingSaid(id, `${on.how}, said as its wait ended`
            + (before.length > 0 ? `, behind ${SessionLines.behindSaid(before)}` : ""));
    }
    // The one saying of how session `id`'s landing ended, from here or as
    // reopenNext asks it, so the cases hear the line the journal gets.
    function landingSaid(id, how) {
        console.info(`sessions: ${Viewers.idSaid(id, root.wordsShown)}'s place focused, ${how}`);
        root.placeFocused(String(id), how);
    }
    // A list of asks past those of the window the keys are in, which
    // niri carries out by moving nothing and telling nothing.
    function pastRepeats(asks) {
        if (!Array.isArray(asks))
            return asks;
        const first = asks.findIndex(id => String(id) !== String(Niri.current));
        return first < 0 ? [] : asks.slice(first);
    }
    // Where Joel goes while a walk can't take it from its joins and its
    // settling, as one kept idle, one begun in the window the last left the
    // keys in, or one with a session he asked for by itself: it follows
    // him into a window none of its own, or an empty workspace, so a wait
    // and its end give back there rather than to a prompt he left, and
    // back into a session he asked for. Not into a window niri hasn't
    // listed, which can't be told from a late session's, until it is
    // (windowHeard); and not as niri tells the walk's own focus of a place
    // to open a session on (walksLanding). One kept idle follows him where it
    // begins alone, since it gives nothing back till it settles, and says
    // nothing, since he may move often while it waits. An ordinary walk,
    // begun in his window and joined only while he's there, keeps where it
    // began: a session's window takes the keys by itself as it opens, which
    // no focus change tells from his move, and following it would give the
    // keys back to a prompt rather than to him.
    function followJoel(going) {
        if (!going || !root.placeable() || (going.idle !== true
            && (going.askedFor ?? null) === null && (going.leftIn ?? null) === null))
            return;
        const current = Niri.current;
        if (current !== null && Niri.windows[current] === undefined) {
            going.unlisted = current;
            return;
        }
        if (root.focusOnOne(root.walksOwn(going)))
            return;
        const moved = String(current) !== String(going.began ?? null);
        going.began = current;
        if (going.idle === true)
            return;
        going.back = current;
        going.leftIn = null;
        if (moved)
            console.info(GivingBack.followedSaid(current));
    }
    // Whether the focus is niri telling the walk's own focus of a place, to
    // open the session it waits on there, from its ask until it tells that
    // workspace's last column (landingAt). Once that's told, or the keys
    // were there as it asked (landsOnFor), the landing is over, so going
    // there after is his, wherever the wait ends.
    function walksLanding(going) {
        const on = going.waiting?.landsOn ?? null;
        return on === null || on.told === true ? null : root.landingAt(on);
    }
    // Where the focus is against landing `on`: "last" where niri's last
    // column puts it on that workspace, or with none focused on it, as it
    // may be empty; "on" in another of its windows, as niri may tell its
    // active one between the two asks (reopenNext); and null anywhere
    // else. With a floating window active, niri's last column is the
    // floating one furthest right (Workspace::focus_column_last), so one
    // with another told further right is "on". The shell holds where
    // floating windows sit only while something draws tiles (Niri.qml's
    // tilesWanted), so an untold place reads as furthest right for the
    // focused one and furthest left for another: with none told, as most
    // often, any floating window is "last", a step early where it isn't
    // niri's furthest right, rather than one never told.
    function landingAt(on) {
        const window = Niri.current === null ? null : Niri.windows[Niri.current] ?? null;
        const space = Niri.current === null ? Niri.workspace()
            : window !== null ? Niri.workspace(window.workspace_id) : null;
        if (!space || !(on.outputs ?? [on.output]).includes(space.output)
            || space.idx !== root.landingIdx(on, space.output))
            return null;
        if (window === null)
            return "last";
        const column = one => one.layout?.pos_in_scrolling_layout?.[0] ?? null;
        const left = one => one.layout?.tile_pos_in_workspace_view?.[0] ?? null;
        const here = Object.values(Niri.windows).filter(one => one.workspace_id === space.id);
        const last = column(window) !== null
            ? here.every(one => (column(one) ?? 0) <= column(window))
            : here.filter(one => column(one) === null)
                .every(one => (left(one) ?? -Infinity) <= (left(window) ?? Infinity));
        return last ? "last" : "on";
    }
    // The number niri focuses for landing `on`: its kept one, or the
    // screen's last where that's past it (Monitor::switch_workspace), the
    // empty one niri keeps there. Read from the workspaces as niri tells
    // the focus, not as it was asked, since a screen just gone may still be
    // moving its workspaces onto this one then.
    function landingIdx(on, output) {
        const listed = Object.values(Niri.workspaces)
            .filter(one => one.output === (output ?? on.output) && Number.isInteger(one.idx))
            .map(one => one.idx);
        return listed.length === 0 ? null : Math.min(on.workspace, Math.max(...listed));
    }
    // The landing of a place focused on workspace number `workspace` of the
    // screen in use (landingIdx). It's told already where the keys are
    // there, as niri then has no move to tell, and the focuses the shell
    // asked and niri hasn't carried out yet are kept in the order asked,
    // since each moves the keys before the landing's asks do
    // (askCarriedOut): those asked with no walk running first, then the
    // walk's, a window asked twice kept twice. The last walk's end is
    // asked into one of those lists (reopenDone), so it's added only where
    // neither holds it. niri focuses the number on the screen the keys are
    // on as it comes to the landing's asks: the one in use, or one of
    // those asks', where niri lists that window, since niri carries out
    // the last it can and finds nothing to do for one closed since or one
    // whose window has the keys, so it may land on any of them. Those are
    // left out of the asks it waits on, as niri tells nothing for them: one
    // niri no longer lists, and one at the head for the window the keys are
    // in (pastRepeats), so one told as asked behind them is said at once.
    // A null ask, an empty workspace's (comeHome), is kept, as niri carries
    // it out by taking the keys nowhere.
    // Null with no screen in use known.
    function landsOnFor(workspace, going) {
        const output = Niri.workspace()?.output ?? null;
        if (output === null)
            return null;
        const asked = root.focusingAlone.concat(going?.focusing ?? []);
        const end = root.leftWhenFocused?.to ?? null;
        const before = root.pastRepeats((end === null
            || asked.some(id => String(id) === String(end)) ? asked : asked.concat([end]))
            .filter(id => id === null || Niri.windows[id] !== undefined));
        const outputs = [output];
        for (const id of before) {
            const window = id === null ? undefined : Niri.windows[id];
            const there = window === undefined ? null
                : Niri.workspace(window.workspace_id)?.output ?? null;
            if (there !== null && !outputs.includes(there))
                outputs.push(there);
        }
        const on = { output, outputs, workspace, before, told: false };
        on.told = root.landingAt(on) === "last";
        on.how = "the keys there already";
        on.said = on.told && before.length === 0;
        return on;
    }
    // A session Joel asked for by itself, opened in time or late, is where
    // he is: a wait gives back to it, and the walk's end leaves him there.
    // Its keys take them from every window the walk focused before, and
    // he's followed out of it and back (followJoel). One opened behind the
    // lock is neither this nor the walk's own, as he asked for nothing he
    // saw.
    function askedOpened(going, id) {
        going.began = id;
        going.back = id;
        going.focused = false;
        going.focusedBy = [];
        going.askedFor = id;
    }
    // Whether moveTo or moveQuietly asked niri for anything, and the
    // windows it focused.
    property bool askedNiri: false
    property var focusedIds: []
    function askNiri(action) {
        root.askedNiri = true;
        Niri.act(action);
    }
    // Moves a window where whereBack says, by its id and its neighbours'
    // rather than by what's focused, and answers the workspace it goes to,
    // or null when its screen has none to take it. niri puts a window moved
    // to a workspace just right of the column active there, so the one it
    // goes beside is focused first; and one on that workspace already is
    // moved to its column by number, since a move to the workspace it's on
    // does nothing. These focus, so Joel's window is focused again once
    // every window is placed (focusedToPlace).
    function moveTo(window, where, workspace, column, beside) {
        const id = window.id;
        if (where.make) {
            const into = root.madeFor(id, where, workspace);
            if (into === null)
                return null;
            if (into !== workspace.id) {
                root.focusedToPlace([id]);
                root.askNiri({ MoveWindowToWorkspace: { window_id: id, reference: { Id: into },
                    focus: true } });
            }
            root.askNiri({ MoveWorkspaceToIndex: { index: where.index, reference: { Id: into } } });
            return into;
        }
        if (workspace.id === where.join) {
            // One opened in its column, as opensOn asks, is only taken into
            // the column left of it when it goes under, which needs no focus.
            const to = Places.columnTo(where, column, beside);
            if (to !== column) {
                root.focusedToPlace([id]);
                root.askNiri({ FocusWindow: { id } });
                root.askNiri({ MoveColumnToIndex: { index: to } });
            }
        } else {
            root.focusedToPlace([where.after ?? where.before, id]);
            root.askNiri({ FocusWindow: { id: where.after ?? where.before } });
            root.askNiri({ MoveWindowToWorkspace: { window_id: id, reference: { Id: where.join },
                focus: true } });
            if (where.before !== undefined) {
                root.askNiri({ FocusWindow: { id } });
                root.askNiri({ MoveColumnLeft: {} });
            }
        }
        if (where.under)
            root.askNiri({ ConsumeOrExpelWindowLeft: { id } });
        return where.join;
    }
    // Where a session was kept, a workspace and a window sit, as the
    // placement log says them, so a reopen on Joel's machine says what it
    // asked and what niri did: on 2026-11-07 five of 57 came back misplaced
    // after the reboot, and nothing said why.
    function keptSaid(at) {
        return at ? `${at.output} ${at.workspace}/${at.column}` : "nowhere";
    }
    function spaceSaid(id) {
        const workspace = Niri.workspace(id);
        return workspace ? `${workspace.output} ${workspace.idx}` : `workspace ${id}`;
    }
    function sitsSaid(id) {
        const window = Niri.windows[id];
        const workspace = window ? Niri.workspace(window.workspace_id) : null;
        return workspace ? `${workspace.output} ${workspace.idx}/`
            + `${window.layout?.pos_in_scrolling_layout?.[0] ?? "?"}` : "nowhere yet";
    }

    // Says Reopen Them All moved the focus to put a window in place, so
    // Joel's window is focused again once every one is placed. A session
    // that opened where it goes (opensOn) never moves it.
    function focusedToPlace(ids) {
        root.focusedIds = root.focusedIds.concat(ids);
        if (reopening !== null)
            reopening.focused = true;
    }
    // Moves a window to the workspace whereBack says without the focus,
    // answering it as moveTo does: Joel's window and workspace stay his.
    function moveQuietly(window, where, workspace) {
        const into = where.make ? root.madeFor(window.id, where, workspace) : where.join;
        if (into === null)
            return null;
        if (into !== workspace.id)
            root.askNiri({ MoveWindowToWorkspace: { window_id: window.id,
                reference: { Id: into }, focus: false } });
        if (where.make)
            root.askNiri({ MoveWorkspaceToIndex: { index: where.index, reference: { Id: into } } });
        return into;
    }
    // The workspace a window given one of its own goes to: the one it's on
    // when it's alone there on its screen, else the empty one niri keeps
    // last, or null when its screen has none.
    function madeFor(id, where, workspace) {
        const alone = Object.values(Niri.windows).every(other => other.id === id
            || other.workspace_id !== workspace.id);
        return alone && workspace.output === where.output ? workspace.id
            : root.lastOn(where.output);
    }

    // Once the last is placed, each session reopened is checked again, the
    // lowest kept first, beside those kept before it, and the first not
    // where it goes is moved; then the next round, once niri has said
    // what moved. A window that opened while Joel moved the focus, or that
    // a screen coming back moved, so goes back. It ends when every one
    // holds, or once each is moved a few times (settleTries), so two that
    // can't both be had never move back and forth. Each counts its own,
    // so one that won't go where it's asked is left where it is and the
    // rest are still placed: one counted for all, a window moved seven
    // times to no effect left the two after it on the wrong screen
    // (screens-keep-places, 2026-11-14).
    function settleReopened() {
        if (!reopening || !root.placeable())
            return;
        reopening.idle = false;
        // Each settling has its own waits: one a window ran out before
        // may be carried out now, as when its screen is back. A wait
        // begun before, cut short as sessions were handed over, is begun
        // afresh or dropped, not charged as run out. Called again while
        // settling, as placeBehind does as the running list changes, the
        // waits stand.
        if (!reopening.settling) {
            reopening.ranOutMs = 0;
            reopening.spentSaid = false;
            for (const one of reopening.placed) {
                one.ranOut = false;
                if (one.moved !== undefined)
                    one.moved.waiting = false;
            }
        }
        reopening.settling = true;
        // The settled line's rounds and time both count from the last ask.
        reopening.rounds = 0;
        reopening.settledFrom = root.settleClock();
        // Where Joel is, focused at the end and given the focus back while
        // a move is waited for: never the walk's own window, as its late one
        // that took the keys as it came, but where he began. A walk begun
        // nowhere, or kept and settled again after he's moved on, begins
        // again there.
        root.forgetClosed(reopening);
        if (reopening.back === null) {
            const joel = GivingBack.joelsWindow(Niri.current, null, reopening.began,
                root.walksOwn(reopening));
            reopening.back = joel;
            reopening.began = joel;
        }
        reopenSettling.interval = 150;
        reopenSettling.restart();
    }
    function settleReopenedSoon() {
        if (!reopening?.settling)
            return;
        reopenSettling.interval = 150;
        reopenSettling.restart();
    }
    Timer {
        id: reopenSettling
        onTriggered: root.settleNextReopened()
    }
    // Read by its case, that a wait brings its own next round.
    readonly property alias settleTimer: reopenSettling
    readonly property int settleTries: 3
    // How long a window moved is waited for, from when the move was asked,
    // while niri still lists it where the move found it. niri slow under a
    // screen coming back takes seconds to carry out a move, and each round
    // meanwhile found the window unmoved and moved it again, so its three
    // tries were spent before the first took. The window kept beside it
    // was then judged beside where it no longer was, and left on the wrong
    // screen (screens-keep-places, 5 Dec, at 1b76ffc7eb21: its kin moved
    // three times from one place in three seconds, and sat on its own
    // screen by the test's end). It's a span rather than a count of
    // rounds, since any window's change brings a round 150 ms on. A window
    // niri leaves where it was for the span is taken as one it won't move:
    // its later tries aren't waited for, and come a round apart, as
    // before, so one stuck holds settling about ten seconds. One niri
    // moves elsewhere than asked is moved again a round on, as before.
    readonly property int settleWaitMs: 8000
    // And for the waits of one settling that run out, so a niri that moves
    // none holds comeHome and putBackOpen about this long, not ten seconds
    // a window; a wait that ends as niri moves its window costs none of it.
    readonly property int settleWaitsMs: 30000
    // Added to the clock settling waits by, so its case can move time.
    property real clockShift: 0
    function settleClock() {
        return Date.now() + root.clockShift;
    }
    // How long more one moved is waited for, or 0: while niri lists its
    // window where the move found it, on the workspace it was on by niri's
    // id, so a renumbering doesn't read as a move, in the column and tile
    // it was in, with the workspace it was sent to still there. A move
    // older than its span that was never waited on, as one asked as its
    // window opened, isn't; a wait further off than its span, as when the
    // clock is set back, is taken as run out.
    function waitsOn(entry, going) {
        const moved = entry.moved;
        const window = Niri.windows[entry.id];
        const place = window?.layout?.pos_in_scrolling_layout;
        const spent = (going.ranOutMs ?? 0) >= root.settleWaitsMs;
        if (spent && !going.spentSaid) {
            going.spentSaid = true;
            console.info(`sessions: settling waits no more, ${going.ranOutMs} ms of waits `
                + "having run out");
        }
        if (entry.ranOut || spent || !window || !Niri.workspace(moved.to)
            || window.workspace_id !== moved.workspace
            || place?.[0] !== moved.column || place?.[1] !== moved.tile)
            return 0;
        const left = moved.at + root.settleWaitMs - root.settleClock();
        if (left > 0 && left <= root.settleWaitMs) {
            if (!moved.waiting)
                console.info(`sessions: waiting for niri to move window ${entry.id}`);
            moved.waiting = true;
            return left;
        }
        if (!moved.waiting)
            return 0;
        entry.ranOut = true;
        going.ranOutMs = (going.ranOutMs ?? 0) + root.settleWaitMs;
        console.info(`sessions: window ${entry.id} still sits at `
            + `${root.sitsSaid(entry.id)} as its wait runs out`);
        return 0;
    }
    // Joel's window is given the focus back while a move is waited for,
    // so what he types goes to it rather than to a session's: only the
    // window he was in as the walk began, while it's still there, and
    // only while the focus is on a window the walk focused last, by a move
    // or by opening it there (focusedForWalk). A window he has gone to
    // that the walk never focused stays his, and one it did is given back
    // from once, so a session he goes into after stays his too.
    // Given back, the keys leave `from` and every window focused before it,
    // so only a focus the walk asked after it, not yet carried out, can
    // still be given back from. Where he began, focused first by a join
    // whose move hasn't yet taken the keys, is none to give back from.
    function giveBack(going) {
        const from = Niri.current;
        root.forgetClosed(going);
        const focusedBy = going.focusedBy ?? [];
        if (going.back === null || going.back !== going.began
            || String(from) === String(going.back) || !focusedBy.includes(from))
            return false;
        console.info(`sessions: the focus given back to window ${going.back} from ${from}`);
        root.focusForWalk([going.back]);
        Niri.act({ FocusWindow: { id: going.back } });
        going.focusedBy = focusedBy.slice(focusedBy.indexOf(from) + 1);
        return true;
    }
    // A window the walk gives back to that's closed since, as a session he
    // asked for whose pi exits, is forgotten, so the next settling or
    // joining takes where he is, and niri is never asked to focus it.
    function forgetClosed(going) {
        if (going.back !== null && !Niri.windows[going.back]) {
            console.info(`sessions: window ${going.back}, where the focus goes back to, `
                + "is closed, so the walk takes where Joel is next");
            going.back = null;
        }
        if (going.began !== null && !Niri.windows[going.began])
            going.began = null;
    }
    // Whether one kept after `at` in `ordered` is still to be judged, so
    // a window's last try is waited for to judge it beside where it goes.
    function judgedAfter(ordered, at) {
        return ordered.slice(at + 1)
            .some(one => !one.landed && (one.tries ?? 0) < root.settleTries);
    }
    function settleNextReopened() {
        const going = reopening;
        // Behind the lock every move would be refused; placeBehind settles
        // them once it's let go.
        if (!going?.settling || !root.placeable())
            return;
        const ordered = going.placed.filter(one => Niri.windows[one.id])
            .sort((a, b) => root.keptOrder(a.at, b.at));
        for (let at = 0; at < ordered.length; at += 1) {
            // A window that has landed stays wherever it is now, so a
            // move Joel or a session makes after it lands sticks (Joel,
            // 2026-11-09: one placer, "and his own moves stick"). It
            // still counts beside the ones after it, by its id, as does
            // one given up on.
            const entry = ordered[at];
            // One moved that niri hasn't carried out yet is waited for, so
            // those after it are judged beside where it goes: on its last
            // try only while one after it is still to be judged.
            const spent = (entry.tries ?? 0) >= root.settleTries;
            const left = entry.moved !== undefined
                && (!spent || root.judgedAfter(ordered, at)) ? root.waitsOn(entry, going) : 0;
            if (left > 0) {
                if (!entry.moved.gaveBack)
                    entry.moved.gaveBack = root.giveBack(going);
                reopenSettling.interval = Math.min(1000, left);
                reopenSettling.restart();
                return;
            }
            entry.moved = undefined;
            if (entry.landed || spent)
                continue;
            const beside = root.besideOf(ordered.slice(0, at));
            const placed = root.placeSession(entry, beside);
            entry.landed = placed === "held";
            if (placed === "moved") {
                going.rounds += 1;
                entry.tries = (entry.tries ?? 0) + 1;
                if (entry.tries >= root.settleTries)
                    console.info(`sessions: window ${entry.id} is left where it is after `
                        + `${entry.tries} moves`);
                // Sooner once niri says what moved (settleReopenedSoon).
                reopenSettling.interval = 1000;
                reopenSettling.restart();
                return;
            }
        }
        root.reopenDone();
    }
    // What waited on the last being placed: windows that reopen themselves
    // put back, a gone screen's workspaces taken to it if it came
    // meanwhile, and Joel's window focused again. Kept while a window given
    // up on may still come, or one opened behind the lock waits for its
    // kin's window, to place it.
    function reopenDone() {
        const going = reopening;
        const took = going.settledFrom === undefined ? ""
            : `, ${Math.max(0, Math.round(root.settleClock() - going.settledFrom))} ms settling`;
        // Said once: a walk kept for a late window says no settling it
        // didn't run.
        going.settledFrom = undefined;
        console.info(`sessions: reopening settled after ${going.rounds} rounds of moves${took}`);
        going.settling = false;
        reopenSettling.stop();
        // Sessions handed over meanwhile are reopened first, and this is
        // done once they're placed too: dropped here, they never opened
        // (2026-11-04, a second spawn 0.7 s after the first).
        if (going.waiting !== null || going.looking !== null)
            return;
        if (going.queue.length > 0) {
            if (!reopenPaced)
                reopenSoon();
            return;
        }
        // His press with an Ostiole installed opened no window on any it
        // reached, and the agents daemon offers each the boot ended that
        // the node holds here until a window joins it (its unjoined.rs):
        // left so, the boot's rows would stay for good and each further
        // press would tell them all to carry on again. So the boot's are
        // put off as the walk ends, the once, as his Not Now puts them.
        if (going.ostiole === true) {
            going.ostiole = false;
            if (lastBoot.length > 0) {
                console.info("sessions: the last boot's are put off, his press having "
                    + "reached each with no window to end its offer by");
                putOffLastBoot();
            }
        }
        if (puttingBack?.quiet === true)
            puttingBack.ends = true;
        root.putBackOpen();
        arranging.restart();
        // Only when a session reopened moved it: one another session
        // started leaves Joel's focus where he has it. One begun where the
        // last walk left the keys puts them back there (leftIn).
        // Never a window closed meanwhile, which niri can't focus.
        const to = going.back ?? going.leftIn ?? null;
        const gives = to !== null && going.focused && Niri.windows[to] !== undefined
            && String(to) !== String(Niri.current);
        // Its own ask, none of Joel's once niri carries it out.
        if (gives) {
            root.focusForShell([to]);
            Niri.act({ FocusWindow: { id: to } });
        }
        // The keys stay where they are till niri carries that out, and are
        // left in the window it focused once it does (onCurrentChanged).
        const own = root.walksOwn(going);
        const left = id => own.some(one => String(one) === String(id)) ? [id] : [];
        root.leftOwn = left(Niri.current);
        root.leftWhenFocused = gives ? { to, own: left(to) } : null;
        going.back = null;
        going.leftIn = null;
        going.focused = false;
        going.focusedBy = [];
        if (going.late.length === 0 && going.behind.length === 0) {
            // What it asked niri to focus, as putting windows back does, is
            // still none of Joel's doing once it's carried out.
            root.focusingAlone = root.focusingAlone.concat(going.focusing ?? []);
            reopening = null;
        } else {
            // Kept idle for its late windows: what it opened so far is
            // Joel's to go into once the focus leaves it (walksOwn).
            going.windows = [];
            going.idle = true;
        }
    }
    // The order places are kept in: a screen and its workspaces in the
    // order niri numbers them, each column left to right, each tile top
    // down.
    function keptOrder(a, b) {
        return a.output.localeCompare(b.output) || a.workspace - b.workspace
            || a.column - b.column || a.tile - b.tile;
    }

    // The next is begun no sooner than this after the last was, since
    // every pi starting at once is a load Joel skipped Reopen Them All
    // for (Joel, 2026-10-30: "i would just like about a second or two
    // between each individual launch"). Each still waits for the one
    // before to open first, since niri puts a window beside the column
    // focused as it opens, and the next one's place would be focused by
    // then.
    readonly property int reopenPace: 2000
    property real reopenStartedAt: 0
    // Counts the pace from now, and reports how long after the last this
    // one was begun, by the shell's own clock: the journal stamps each line
    // as it reads it, and on 15 November stamped two begun by this pace
    // 0.98 s apart, the first after the window kitty opened for it.
    function paceFromNow(id) {
        const now = Date.now();
        Report.say(`began ${id} ${now - reopenStartedAt} ms after the last`);
        reopenStartedAt = now;
    }
    // And none is begun while the machine queue says the machine has no
    // room (Reopening.mayBegin), looked at again this often, since eighty
    // sessions begun two seconds apart still swamped it after a boot.
    readonly property int roomPace: 5000
    function reopenSoon() {
        const wait = reopenStartedAt + reopenPace - Date.now();
        const more = !!reopening && reopening.queue.length > 0;
        if (wait > 0 && more) {
            reopenPacing.interval = wait;
            reopenPacing.restart();
        } else if (more && !hasRoom()) {
            if (!reopening.heldForRoom)
                Report.say(`reopening waits for room, ${reopening.queue.length} to go`);
            reopening.heldForRoom = true;
            reopenPacing.interval = roomPace;
            reopenPacing.restart();
        } else {
            // Begun now, no pace stands for the next, so none is said to
            // hold one (reopenPaced) and keep the walk from settling.
            reopenPacing.stop();
            if (more)
                reopening.heldForRoom = false;
            reopenNext();
        }
    }
    // The machine queue's verdict, read as it is now: it's written every few
    // seconds, and only a reopening asks. Every read waits for the file, not
    // only the first: once loaded, a reload reads in the background and
    // text() answers what the look before read, so each reopening was paced
    // by the verdict before its own, and the first after two minutes' quiet
    // by one too old to be heard, which holds nothing back (Reopening.js).
    FileView {
        id: machineQueue
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/jobs/queue.json`
        blockAllReads: true
        printErrors: false
    }
    function hasRoom() {
        machineQueue.reload();
        return Reopening.mayBegin(machineQueue.text(), Date.now() / 1000);
    }
    // It asks again rather than taking the next at once, since a timer
    // this long is a coarse one, which may fire up to a twentieth of its
    // interval early: one did, beginning a session 1.99 s after the last.
    Timer {
        id: reopenPacing
        onTriggered: root.reopenSoon()
    }
    // Whether the pace holds the next begin, which settles nothing
    // meanwhile, as its end asks again (reopenSoon); read by the walk and
    // the lock's end (placeBehind), and by cases, which can't reach the
    // timer itself, to tell its settling from their own.
    readonly property bool reopenPaced: reopenPacing.running

    // Each session Reopen Them All opened is told to carry on only as the
    // uplink has room (Reopening.carryOnsDue), since the words make it send,
    // not its window: an idle pi sends a fraction of a kbit/s, and on
    // 2026-11-14 seventy-two told as each opened sent 6.4 Mbit/s of the
    // home line's 8.2 for 17 minutes, past the builders sharing it. Every
    // window still opens as it did. Each is told through its steer inbox
    // once its pi says it runs, and one that never does within
    // carryOnPatience is let go and said. The holder gives a reopened pi
    // its turn four at a time, a turn lasting up to a minute, so seventy-
    // two can take eighteen minutes to run: half an hour lets each come.
    // The uplink's rate lags the window it's measured over, so about one
    // a look goes before a climb shows; their first requests are small
    // beside the line.
    property var carryingOn: ({ pending: [], told: [] })
    readonly property int carryOnPatience: 1800000
    // A session told counts as working this long, in seconds, before its
    // pi idle says it's done: one just told hasn't begun its turn yet.
    readonly property int carryOnSettles: 15
    function pendingOf(one, kept) {
        return { id: one.id, carried: one.carried, leads: kept?.leads === true,
            opened: Date.now() };
    }
    // What a walk's entry is told as it is begun or woken: its walk's
    // word, but nothing for one a boot's own walk brings (bootsOwn).
    function toTell(next) {
        return next.one.untold === true ? "" : next.told;
    }
    // Whether `one` may be told as it opens: none waits ahead of it, and
    // the uplink has room for one more now.
    function carryOnNow(one, kept) {
        if (carryingOn.pending.length > 0)
            return false;
        const now = Date.now() / 1000;
        // Those told an hour ago are long past counting.
        carryingOn.told = carryingOn.told.filter(told => now - told.at < 3600);
        machineQueue.reload();
        const due = Reopening.carryOnsDue([pendingOf(one, kept)], toldSoFar(now),
            machineQueue.text(), now);
        if (due.length === 0)
            return false;
        carryingOn.told.push({ id: one.id, at: now });
        return true;
    }
    // One waiting already, or told within the hour, isn't queued again:
    // none is told twice (Reopening.carryOnsDue), so a second entry of it
    // would never come due and would hold back every one behind it.
    function carryOnLater(one, kept) {
        const same = known => known.id === one.id;
        if (!carryingOn.pending.some(same) && !carryingOn.told.some(same))
            carryingOn.pending.push(pendingOf(one, kept));
        carryOnSoon();
    }
    function runsHere(id) {
        return running.find(one => one.here && one.presence?.session === id);
    }
    // Those told so far, each idle once its pi has settled and isn't busy.
    function toldSoFar(now) {
        return carryingOn.told.map(one => ({ id: one.id, at: one.at,
            idle: now - one.at > carryOnSettles && !!runsHere(one.id)
                && !runsHere(one.id).presence?.busy }));
    }
    function carryOnSoon() {
        const now = Date.now();
        const runs = runsHere;
        const lost = carryingOn.pending.filter(one => !runs(one.id)
            && now - one.opened > carryOnPatience);
        lost.forEach(one => console.warn(`sessions: ${one.id} never ran, so isn't told to carry on`));
        carryingOn.pending = carryingOn.pending.filter(one => !lost.includes(one));
        const ready = carryingOn.pending.filter(one => runs(one.id));
        const told = toldSoFar(now / 1000);
        machineQueue.reload();
        const asked = ready.map(one => Object.assign({}, one,
            { wants: wanting.some(session => session.presence?.session === one.id) }));
        const due = Reopening.carryOnsDue(asked, told, machineQueue.text(), now / 1000);
        for (const one of due) {
            steerUnasked(runs(one.id).address, carryOnSteer());
            carryingOn.told.push({ id: one.id, at: now / 1000 });
        }
        const telling = due.map(one => one.id);
        carryingOn.pending = carryingOn.pending.filter(one => !telling.includes(one.id));
        if (carryingOn.pending.length > 0) {
            if (due.length === 0 && ready.length > 0 && !carryingOn.heldForRoom)
                Report.say(`carrying on waits for the uplink, ${carryingOn.pending.length} to go`);
            carryingOn.heldForRoom = due.length === 0 && ready.length > 0;
            carryOnPacing.restart();
        } else {
            carryingOn.heldForRoom = false;
        }
    }
    Timer {
        id: carryOnPacing
        interval: root.roomPace
        onTriggered: root.carryOnSoon()
    }

    // Reopens every session the last boot took away, each in its own
    // folder, back where it sat: those held on another machine joined
    // again at once, then this machine's one at a time, a screen and its
    // workspaces in the order niri numbers them and each column after the
    // last, each placed beside those back before it (placeOpened). Each
    // waits for niri to open the one before, or half a minute if it never
    // does, and for two seconds after it began (reopenPace). One with
    // nowhere kept opens beside where Joel was, after the rest, and Joel
    // is taken back there at the end. One whose folder is gone starts its
    // quest afresh where a new session on it starts (reopenAfresh), and
    // `gone(one, cwd)` is told of one with no quest or no such folder,
    // which isn't opened. `keptAt(id)`
    // says where one sat: by default its place this boot while it has one,
    // else the restored boot's (Places.keptFor), so one pi's host gave back
    // this boot opens where its viewer sat, not where the boot before left
    // it (item 11's rollback drill, 2026-11-11). A list given while another
    // is being reopened joins its end, so two never open at once and
    // misplace each other.
    // `told`, when given, is each one's first prompt as it opens
    // (reopened), as Reopen Them All tells each to carry on. `tell`, when
    // given, hears how many of the walk's sessions were found gone and how
    // many reopened, after each found gone (Reopening.tallyOf).
    property var reopening: null
    function reopenAll(lost, gone, keptAt, told, tell) {
        // Its pid first, as a kitty started at login may have written it
        // after the shell last read it, so each viewer is judged by it.
        readKittyPid();
        const boots = { now: arrangement[bootId], restored: arrangement[restoring.boot] };
        const kept = keptAt ?? (id => Places.keptFor(id, boots));
        // The other windows its place's boot kept at once, which say which
        // alike screens were two (Places.js's twinsOf).
        const moments = { now: arrangedOthers[bootId], restored: arrangedOthers[restoring.boot] };
        const momentOf = id => keptAt ? [] : moments[Places.keptFrom(id, boots)];
        // Whether the boot being restored kept its places at all, so one
        // kept nowhere had no window rather than went unrecorded
        // (Reopening.broughtBack).
        const arranged = keptAt !== undefined
            || Object.keys(boots.restored ?? {}).length > 0;
        // Those begun here whose id is no plain word are left out, and
        // said, before any is counted or looked for, since the walk would
        // say each in a shell's words (wordable); the agents daemon holds
        // the restore list's to a word's letters, but not to how it
        // begins. One another machine holds, or a host runs, comes back by
        // its entry's own words, never its id, so it's asked nothing.
        const worded = lost.filter(one => one.machine !== undefined || one.hosted === true
            || root.wordable(one.id, "not reopened"));
        // One another machine holds runs there already: his press with
        // an Ostiole installed joins it by no window, and the daemon is
        // told it's joined, so it's offered no more for a window shut.
        for (const far of worded.filter(one => one.machine !== undefined)) {
            if (far.ostiole !== true) {
                rejoin(far, true);
                continue;
            }
            console.info(`sessions: ${Viewers.idSaid(far.id, wordsShown)} not joined in a `
                + "window, since his press reaches it in the ostiole");
            joinSay("joined", String(far.address));
        }
        const here = worded.filter(one => one.machine === undefined);
        // Those joined again at once count among those reopened too.
        const counted = tell === undefined ? null : { ids: worded.map(one => one.id), tell };
        // Answered before any other look waiting, so its walk holds first.
        // His press with an Ostiole installed, whichever machine holds each.
        const ostiole = worded.some(one => one.ostiole === true);
        lookAtScreens(() => reopenHere(here, gone, kept, told ?? "", momentOf, arranged,
            counted, ostiole), true);
    }
    // One the walk begins, joins or wakes telling it nothing, as a boot's
    // own walk does each, is kept by id for his press to tell, should it
    // join the walk (reopenHere). A walk made without the list, as a
    // test's stand-in is, gains it here.
    function beganUntold(next) {
        if (next.one.untold === true)
            reopening.untold = (reopening.untold ?? []).concat([next.one.id]);
    }
    // His press reaches one that runs here held in no window too, as each
    // the node began after a boot is (KP0L6A, 2026-12-11: "his press tells
    // all it reaches, whoever began them"): joined, it is told to carry on
    // through its inbox, now while the uplink has room, else at its turn
    // (carryOnLater), as one woken is (wakeReopened).
    function carryOnJoined(session, next) {
        if (carryOnNow(next.one, next.kept))
            steerUnasked(session.address, carryOnSteer());
        else
            carryOnLater(next.one, next.kept);
    }
    // What Reopen Them All tells each session it reopens, so a boot never
    // leaves them waiting to be poked one by one (P9R1KI, 2026-11-02
    // [2c47b9fa], after the 14:50 boot left every session idle until Joel
    // poked each by hand). It's said to pi, not shown in the launcher, so
    // it reads as the harness's own automated turns do. It says only what
    // is so of every one the press reaches: one that had run a day in no
    // window, which the press only gave one, was told the machine
    // restarted and it was reopened, and took the restart as that
    // minute's (XY9H5C, 2026-12-11, from R2QYXJ's own next turn). So it
    // names no restart at all: the press reaches one carried here or
    // given back by a host too, which no restart listed (a council, the
    // same day).
    readonly property string carryOnSaid: "Reopen Them All in the launcher reached this "
        + "session, one it listed to bring back, which says nothing of when or why it "
        + "was listed"
    readonly property string carryOnAsked: "Carry on from where you left off: your "
        + "plan's next open item."
    readonly property string carryOn: "[Automated message, no human input: "
        + `${carryOnSaid}.] ${carryOnAsked}`
    // The same through a session's steer inbox, said as the machine's and
    // not as his: a press holds no word of his, and laid as his the line
    // was kept among his own, eighteen of them after the restart of
    // 2026-12-10, six listed as asks of his that no session owned (J7XHQN,
    // 2026-12-11). The harness heads a machine's steer as automated
    // itself, so these words carry no header of their own. No `by` names
    // the launcher: the node refuses one on a steer that is no ordered
    // carry, so until it passes one the session reads the node as the
    // sayer. And it carries no id: an id opens a talk at the node, which
    // the launcher lists under what he said to a session, and a machine's
    // line is no talk of his. So nothing says back that a session took it,
    // which the launcher never read (XL4N3E, 2026-12-11: with no id the
    // harness writes no record of it).
    readonly property string carryOnSteered: `${carryOnSaid}. ${carryOnAsked}`
    function carryOnSteer() {
        return { text: carryOnSteered, from: "machine" };
    }
    // Each kept place found on its own screen as it's connected now, or a
    // gone screen's after the one in use's (Places.js), then in order.
    // `ostiole` where the list is his press's with an Ostiole installed,
    // which the walk's end reads (reopenDone).
    function reopenHere(here, gone, kept, told, momentOf, arranged, counted, ostiole) {
        // Decided by what the walk holds of its own tally's sessions.
        const tally = counted === null ? null
            : Reopening.tallyOf(reopening, counted.ids, counted.tell);
        const order = (a, b) => !a.at || !b.at ? Number(!a.at) - Number(!b.at)
            : root.keptOrder(a.at, b.at);
        const keptPlaces = here.map(one => kept(one.id));
        const placeable = keptPlaces.map(Reopening.placeOf);
        const inUse = Niri.workspace()?.output ?? null;
        // Only Reopen Them All tells each to carry on, which marks its walk.
        const walk = told === root.carryOn;
        const connectedNow = root.screensThere();
        // Placed and given by the one screens answer (Reopening.js's placedGiven).
        const placing = Reopening.placedGiven(placeable, connectedNow, inUse, { moments:
            here.map(one => momentOf(one.id)).map(moment => Array.isArray(moment) ? moment : []),
            before: puttingBack?.given });
        const places = placing.places;
        // Its windows go back by the screen in use as its own sessions are
        // placed, and to the twin connectors they're given, not as a
        // hand-over meanwhile places others, and what windows back before
        // took where the sessions' say nothing.
        if (puttingBack !== null && walk && !("inUse" in puttingBack)) {
            puttingBack.inUse = inUse;
            puttingBack.given = placing.given;
            // So split twins can be read from the journal: with no screen
            // said, no session tells its windows which twin is its own.
            if (Object.keys(connectedNow).length === 0)
                console.info("sessions: no screen said as Reopen Them All placed its "
                    + "sessions, so they give their windows no connector");
        }
        // Those no kept place tells apart stay in the order listed, which
        // Array.sort alone doesn't keep in Qt's engine (Order.sorted).
        const queue = Reopening.leadersFirst(Order.sorted(here.map((one, at) => ({ one,
            at: places[at], kept: placeable[at], unplaced: keptPlaces[at]?.unplaced === true,
            gone, told, back: SessionStarts.backFor(one, one.ostiole === true
                ? { window: false, home: true, ostiole: true }
                : Reopening.broughtBack(walk, keptPlaces[at], arranged === true,
                    Reopening.satHere(one))) })), order));
        if (reopening !== null) {
            if (tally !== null)
                reopening.tally = tally;
            reopening.ostiole = reopening.ostiole === true || ostiole === true;
            // His press as a boot's own walk still goes takes over each
            // that walk holds queued and untold, as his press would open
            // and tell it, and tells each it had begun untold once it
            // runs: a press tells every one it reaches, whoever queued or
            // began it (KP0L6A, 2026-12-11). Only his press does, never a
            // hand-over's list (GivingBack.takenOver), and it is said.
            const his = GivingBack.takenOver(reopening.queue, queue, walk,
                reopening.untold ?? []);
            reopening.queue = his.queue;
            for (const entry of his.tells)
                root.carryOnLater(entry.one, entry.kept);
            const tells = his.tells.map(entry => entry.one.id);
            reopening.untold = (reopening.untold ?? []).filter(id => !tells.includes(id));
            const took = GivingBack.tookSaid(his.taken, tells,
                id => Viewers.idSaid(id, wordsShown));
            if (took !== "")
                console.info(took);
            const joined = Reopening.queuedOnce(reopening.queue, queue, reopening.begun,
                { begun: root.begunAt, handedBack: root.handedBack });
            // One the walk queued or began already stays as the walk has it,
            // and what this list asked of its window is left, which is said.
            for (const left of SessionStarts.leftByWalk(reopening, queue, joined, root.holds))
                console.info(SessionLines.walkLeaves(left.id, left.why, wordsShown));
            reopening.queue = joined;
            // It begins again where Joel is, so a wait gives back to him, or
            // where he was if the focus is on a window of its own, which its
            // sessions left there: one still running, or a late one it was
            // kept for, that took the keys as it came.
            root.forgetClosed(reopening);
            const joel = GivingBack.joelsWindow(Niri.current, reopening.back,
                reopening.began, root.walksOwn(reopening));
            console.info(GivingBack.joinedSaid(here.length, Niri.current, joel));
            reopening.back = joel;
            reopening.began = joel;
            // Running again: what it placed is its own once more.
            reopening.idle = false;
            // Settled again once these are placed too, beside the rest.
            reopening.settling = false;
            reopenSettling.stop();
            if (reopening.waiting === null && reopening.looking === null && !reopenPaced)
                reopenSoon();
            return;
        }
        // Begun in the window the last walk left the keys in, it gives none
        // back while a move is waited for, as that may be a session's
        // prompt, and that counts as its own until the focus leaves it; but
        // its end puts the keys back there if a move took them, as Joel may
        // have sat down to type in it (leftIn).
        const joel = GivingBack.joelsWindow(Niri.current, null, null, root.leftOwn);
        const leftIn = joel === null ? Niri.current : null;
        const begun = GivingBack.begunSaid(joel, leftIn);
        if (begun !== "")
            console.info(begun);
        reopening = {
            queue,
            back: joel,
            // The window Joel was in as the walk began, the only one a
            // wait gives the focus back to (giveBack).
            began: joel,
            leftIn,
            // Each window it opened (openedForWalk).
            windows: [],
            waiting: null,
            // The one whose folder is looked for, or null.
            looking: null,
            late: [],
            placed: [],
            behind: [],
            settling: false,
            rounds: 0,
            focused: false,
            // Each it has begun, by id, so one handed over again isn't.
            begun: [],
            // Those of them it began held with no window, so one handed
            // over again is told what the walk did, not that it began it
            // (SessionStarts.leftByWalk). Keyed by ids from outside, so it
            // has no prototype.
            begunHeld: Object.create(null),
            // Those it began, joined or woke telling nothing, as a boot's
            // own walk does each, so his press joining it tells them.
            untold: [],
            ostiole: ostiole === true,
            // What Reopen Them All's lists found gone, or null for a walk
            // only the harness's lists are in.
            tally
        };
        reopenNext();
    }

    // Sessions the harness hands over to reopen, as `quest restore` and
    // `quest spawn` do rather than open every window at once, so one
    // placer puts each where it belongs (85PKB2, 2026-10-30 [020fe1dd]:
    // six restored at once came out reversed, every pi starting together).
    // A JSON object whose `sessions` lists each {id, cwd}, rather than a bare
    // list, since `qs ipc call` doesn't pass an argument starting with `[`
    // through whole (2026-10-31). Each is reopened as Reopen Them All does, at
    // its place kept this boot or else the restored boot's (reopenAll), else
    // beside where Joel is. One saying `"window": false` comes back held with
    // no window instead, for whoever handed it over to join, as the portal's u
    // does (SessionStarts.opensNone); one never saved (`fresh`) is still its
    // decider's to place, which is said. It answers "taken" at once, so the
    // harness knows the shell has them; a shell that doesn't answer leaves it
    // to open them itself. It's asked through the sessions target below.
    function handedOver(sessions) {
        let read = null;
        try {
            read = JSON.parse(sessions);
        } catch (error) {
            read = null;
        }
        const listed = Array.isArray(read) ? read
            : Array.isArray(read?.sessions) ? read.sessions : null;
        if (listed === null)
            return "refused: not a list of sessions";
        // An id is taken as text without its own toString (handedId), so
        // one shaped to throw there is only left out.
        const whole = one => one !== null && typeof one === "object"
            && Reopening.plainId(Viewers.handedId(one.id))
            && typeof one.cwd === "string" && one.cwd.startsWith("/");
        // Those left out are said in one line, with what the first gave
        // for what it fell short in, since the answer only counts them.
        const left = listed.filter(one => !whole(one));
        if (left.length > 0)
            console.info(Viewers.leftOutSaid(left, listed.length, folderShown));
        const given = listed.filter(whole)
            .map(one => ({ id: Viewers.handedId(one.id), cwd: one.cwd, fresh: one.fresh === true,
                windowless: SessionStarts.opensNone(one),
                quest: typeof one.quest === "string" ? one.quest : "",
                from: typeof one.from === "string" ? one.from : "",
                // Who orchestrates it and its title, as its record will say
                // them, so it opens with its orchestrator's sessions in
                // title order (85PKB2, 2026-11-08 [051e6eea]).
                orchestratedBy: typeof one.orchestratedBy === "string"
                    && /^[A-Z0-9]+$/.test(one.orchestratedBy) ? one.orchestratedBy : "",
                // The workspace it goes home to, named for the orchestrator
                // over its quest, else its quest (Places.homeOf).
                workspace: typeof one.workspace === "string"
                    && /^[A-Z0-9]+$/.test(one.workspace) ? one.workspace : "",
                title: typeof one.title === "string" ? one.title : "",
                // The model a restart asks for (the harness's quest spawn), passed
                // to pi as it's said, and dropped, and said so, when it's
                // anything but a name (modelSaid).
                model: root.modelSaid(one),
                // What it was started with, passed on as reopened says.
                env: one.env,
                quiet: one.focus !== true,
                focused: one.focus === true }));
        if (given.length === 0)
            return "refused: no session with an id and a folder";
        console.info(`sessions: reopening ${given.length} handed over`);
        // The folder quoted, so a line break in it can't forge a line.
        const gone = (one, cwd) =>
            console.info(SessionLines.folderGone(one.id, cwd, wordsShown, folderShown));
        const now = given.filter(one => !one.fresh);
        if (now.length > 0)
            reopenAll(now, gone);
        // A fresh one is marked as its decider is asked, since it may start
        // it in a host, each before the next is looked at, so one handed
        // over twice in the same list is asked of its decider once.
        for (const one of given.filter(each => each.fresh)) {
            if (one.windowless)
                console.info(SessionLines.freshDecides(one.id, wordsShown));
            // Left on the entry too, so one its decider gives back to the
            // walk opens its window, as the line above says.
            root.decideFresh(SessionStarts.wordLeft(one), gone);
        }
        return given.length === listed.length ? "taken"
            : `taken ${given.length} of ${listed.length}`;
    }
    // A fresh one handed over, asked of its decider unless it's begun or
    // being begun already, and marked as it's asked, since the decider may
    // start it in a host.
    function decideFresh(one, gone) {
        if (root.beginOnce(one.id, "reopened", () => root.decideFresh(one, gone)) !== "begins")
            return;
        root.lookedFor(one.id);
        root.markBegun(one.id);
        deciding.createObject(root, { one, gone, askedMark: root.begunAt[one.id] });
    }

    // What asks whether a session the harness starts afresh runs in one of
    // pi's hosts rather than a window of its own (2QZBX9's spawn-decide,
    // harness #1406), given `--session-id` and `--model` after it. It runs
    // through Joel's login shell, as a terminal would, so node is found.
    property var decider: ["zsh", "-lic", 'exec node --no-warnings "$0" "$@"',
        `${home}/.local/share/pi-packages/github.com/Jitsusama/agentic-harness.pi/current`
        + "/scripts/spawn-decide.ts"]
    // How long a decider has to say it's opening one in a host before the
    // window opens as it always did, so a decider that hangs, or isn't
    // installed, costs a spawn three seconds at most (2QZBX9, [00cc6a34]).
    readonly property int decidesWithin: 3000

    // Whether the harness's config says sessions Joel starts run in pi's
    // host: its quest-workflow.startHost, "attended" for it, under sections,
    // where the harness keeps each extension's settings
    // (lib/internal/config/loader.ts; 85PKB2, 2026-11-19 [ff8188f0]). Said
    // nothing of, a start on no quest opens its window at once, never
    // asking, since asking costs a start about 550 ms (5KBYD7: 544, 615
    // and 552 ms); one on a quest asks all the same, for who holds it
    // (start).
    readonly property bool startsHosted: {
        try {
            const said = JSON.parse(harnessConfig.text() || "{}");
            return said?.sections?.["quest-workflow"]?.startHost === "attended";
        } catch (error) {
            return false;
        }
    }
    FileView {
        id: harnessConfig
        path: `${Quickshell.env("XDG_CONFIG_HOME") || `${root.home}/.config`}`
            + "/pi/agentic-harness.pi/config.json"
        blockLoading: true
        printErrors: false
        // Read again whenever it's written, as Joel's settings change it.
        watchChanges: true
        onFileChanged: reload()
    }

    // One start on a quest asked of the decider, in its folder, as the
    // harness's contract says: `held <address> <machine> <session>
    // <live|parked>` last, on exit 0, goes to the session that holds the
    // quest and starts none (holderGoneTo), whatever the config says of
    // hosts; `hosted <host> <session>` last, on exit 0,
    // opens a viewer of it in the host, focused, and no window of pi's;
    // kept out (exit 3), failing, or no word of opening in time, its window
    // opens as it always did, told why where the decider says. Once it's
    // said it's opening, no window opens unless it fails, however long the
    // host takes. Where the config sends no start to a host, one the
    // decider leaves is begun as begin's own would be (begunHere), by the
    // press begin read.
    Component {
        id: startAsked

        Process {
            id: begun

            required property string quest
            // The quest's name, "" where the launcher didn't say it, and
            // what the foot says the start by, as its name.
            property string title: ""
            readonly property var footed: ({ address: quest, machine: "", name: title })
            required property string folder
            // What his start says of its realm (chose), or none.
            property var chose: []
            // His press, as begin read it.
            required property var press
            property bool opening: false
            property bool settled: false
            property string last: ""

            function settle(hosted) {
                if (settled)
                    return;
                settled = true;
                const held = hosted ? StartHolder.said(last) : null;
                if (held !== null) {
                    root.holderGoneTo(quest, held, footed);
                    return;
                }
                const [said, host, id] = last.split(" ");
                const started = hosted && said === "hosted";
                // A host's name begins with a letter or digit, so it can't
                // pass for one of mycelium's flags.
                const hostly = /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(host ?? "");
                const viewer = started && hostly ? root.viewerNamed(id ?? "") : "";
                if (started && viewer === "") {
                    // Its host runs it, so a window here would begin a
                    // second pi on its quest; with no viewer it can name
                    // and attach, it's said started, not viewed.
                    console.info(Viewers.unviewedSaid(quest, host, id, root.folderShown));
                    Report.say(`started a session on ${quest} in pi's host`);
                    // Said by which held, its host's name or its id.
                    root.unhosted(footed, hostly ? "unviewable" : "unviewableHost");
                    return;
                }
                if (started) {
                    const listed = root.viewStarted(host, id, viewer, title || quest, folder,
                        footed);
                    console.info(`sessions: started ${Viewers.idSaid(quest, wordsShown)} in pi's `
                        + `host ${host}, as ${id}`
                        + (listed ? ", its viewer already open" : ""));
                    Report.say(`started a session on ${quest} in pi's host`);
                    return;
                }
                if (!root.startsHosted) {
                    root.begunHere(quest, folder, chose, press);
                    return;
                }
                if (last.startsWith("quest-workflow.startHost ")) {
                    console.info(Viewers.windowStartSaid(quest, last, root.folderShown));
                    Report.say(last);
                }
                root.startWindow(quest, folder, chose);
            }

            workingDirectory: folder
            command: ["env", `QUEST_WORKFLOW_AUTOLOAD_ID=${quest}`].concat(chose, root.decider,
                ["--start"])
            running: true
            stdout: SplitParser {
                onRead: line => {
                    begun.last = line.trim();
                    if (begun.last.startsWith("opening "))
                        begun.opening = true;
                }
            }
            onExited: code => {
                begun.settle(code === 0);
                begun.destroy();
            }

            property Timer patience: Timer {
                running: true
                interval: root.decidesWithin
                onTriggered: {
                    if (begun.opening || begun.settled)
                        return;
                    begun.settle(false);
                    // Ended by the terminate signal, so it opens nothing.
                    begun.running = false;
                }
            }
        }
    }

    // One fresh session's decision, in its folder with what it starts with.
    // Hosted, it opens nothing, since its host runs it; kept out (exit 3),
    // it opens told why on its last line; anything else, or no word of
    // opening in time, opens it as before. Once it's said it's opening,
    // no window opens unless it fails, however long the host takes.
    Component {
        id: deciding

        Process {
            id: decision

            required property var one
            required property var gone
            // The mark its ask set, the one alone it may hand back.
            required property var askedMark
            property bool opening: false
            property bool settled: false
            property string last: ""

            function settle(way) {
                if (settled)
                    return;
                settled = true;
                if (way === "hosted") {
                    console.info(Viewers.decidedSaid(one.id, way, last, root.folderShown));
                    Report.say(`started session ${one.id} in the background`);
                    return;
                }
                // Kept out with no reason after its word of opening says none.
                const why = last.startsWith("opening ") ? "" : last;
                const stayed = way === "stayed" ? { stayed: why } : {};
                console.info(Viewers.decidedSaid(one.id, way, why, root.folderShown));
                // Its mark stays as its decider gives it back, so a second
                // hand-over before the walk begins it leaves it alone, and
                // only the walk is let past it (Reopening.handingBack).
                const given = Reopening.handingBack({ begun: root.begunAt,
                    handedBack: root.handedBack }, one.id, askedMark, Date.now());
                root.begunAt = given.begun;
                root.handedBack = given.handedBack;
                root.decidedWindow(one.id);
                root.reopenAll([Object.assign({}, one, stayed)], gone);
            }

            workingDirectory: one.cwd
            command: {
                const quest = one.quest !== "" ? [`QUEST_WORKFLOW_AUTOLOAD_ID=${one.quest}`] : [];
                const model = one.model !== "" ? ["--model", one.model] : [];
                return ["env"].concat(quest, root.startedWith(one), root.decider,
                    ["--session-id", one.id], model);
            }
            running: true
            stdout: SplitParser {
                onRead: line => {
                    decision.last = line.trim();
                    if (decision.last.startsWith("opening "))
                        decision.opening = true;
                }
            }
            onExited: code => {
                if (code === 0 && last.startsWith("hosted "))
                    settle("hosted");
                else
                    settle(code === 3 ? "stayed" : "failed");
                decision.destroy();
            }

            property Timer patience: Timer {
                running: true
                interval: root.decidesWithin
                onTriggered: {
                    if (decision.opening || decision.settled)
                        return;
                    decision.settle("late");
                    // Ended by the terminate signal, so it opens nothing.
                    decision.running = false;
                }
            }
        }
    }
    function reopenNext() {
        if (!reopening) {
            root.putBackOpen();
            arranging.restart();
            return;
        }
        const next = reopening.queue[0];
        if (!next) {
            root.settleReopened();
            return;
        }
        reopening.queue = reopening.queue.slice(1);
        // Its give-back, if any, is judged as it stood and spent as the
        // walk takes it up, begun or not, so none outlasts its turn.
        const turnHeld = { begun: root.begunAt, handedBack: root.handedBack };
        if (next.one.id in root.handedBack)
            root.handedBack = Reopening.without(root.handedBack, [next.one.id]);
        // His press with an Ostiole installed (reopenThemAll) opens no
        // viewer on one pi's host serves: he reaches it in the ostiole.
        const ostiole = next.back?.ostiole === true;
        if (next.one.hosted === true && ostiole) {
            console.info(`sessions: ${Viewers.idSaid(next.one.id, wordsShown)}'s viewer not `
                + "opened, since his press reaches it in the ostiole");
            reopenNext();
            return;
        }
        if (next.one.hosted === true) {
            reopenViewer(next);
            return;
        }
        // One already running here is never begun again, as a restart
        // watch may have begun it meanwhile, since two pis on one log would
        // each write over the other; but a hosted presence is believed only
        // while its host's own list names it, and one parked here is woken
        // rather than left asleep (Places.foundHere).
        const found = Places.foundHere(next.one.id, root.running, root.parked,
            owner => Places.hostSays(owner, root.hostList(owner)));
        // A hand-over's word to open no window is left where its session is
        // parked here, and below where no realm holds it, and said so.
        if (found.as === "parked") {
            if (SessionStarts.wordBecomes(next.back, found.as, root.holds) === "parked")
                console.info(SessionLines.wordUnkept(next.one.id, "parked", wordsShown));
            root.beganUntold(next);
            root.wakeReopened(found.session, next);
            reopenNext();
            return;
        }
        // One that runs here held in no window, as each the node began
        // after a boot does, has its window opened where the walk would
        // open it, joining its hold, unless it comes back with none: its
        // pi is begun by nobody, and Reopen Them All still brings its
        // window back, and tells it to carry on as it tells one it begins
        // (carryOnJoined), which a boot's own walk never does. One a
        // window was asked to join moments ago, by Go To or a Reopen, is
        // left to that window (joiningNow).
        const unjoined = found.as === "running" && root.holds
            && !SessionStarts.comesHeld(next.back, true)
            ? SessionStarts.heldUnjoined(found.session) : "";
        const joining = root.joiningNow(unjoined) ? "" : unjoined;
        // His press with an Ostiole installed joins it by no window, and
        // tells it to carry on all the same, but for one a window was
        // asked to join moments ago, which is left to that as ever.
        const reach = found.as === "running" && ostiole
            ? SessionStarts.heldUnjoined(found.session) : "";
        const reached = reach !== "" && !root.joiningNow(reach);
        const telling = root.toTell(next) === root.carryOn ? ", told to carry on" : "";
        if (found.as === "running") {
            console.info(`sessions: ${Viewers.idSaid(next.one.id, wordsShown)} not reopened, `
                + (reached ? `since it runs here, held as ${reach} in no window, which his `
                    + `press reaches in the ostiole${telling}`
                    : joining === "" ? "since it runs here"
                    : `since it runs here, held as ${joining} in no window, which one joins`
                        + telling));
            if (reached && telling !== "")
                root.carryOnJoined(found.session, next);
            // The mark its give-back handed the walk goes with it, as the
            // walk began nothing under it (Reopening.passedBy).
            root.begunAt = Reopening.passedBy(turnHeld, next.one.id);
        }
        if (found.as === "running" && joining === "") {
            reopenNext();
            return;
        }
        if (joining === "" && !Reopening.walkBegins(next.one, turnHeld, Date.now())) {
            root.leftAlone(next.one.id, "reopened");
            reopenNext();
            return;
        }
        // One a row's Reopen or a resume is beginning, its folder being
        // looked for, is left to it.
        if (root.beginning.includes(next.one.id)) {
            console.info(`sessions: ${Viewers.idSaid(next.one.id, wordsShown)} not reopened, `
                + "since it's being reopened already");
            reopenNext();
            return;
        }
        if (found.as === "stale")
            console.info(SessionLines.presenceStale(next.one.id,
                found.session.presence.owner.host, wordsShown));
        reopening.begun.push(next.one.id);
        root.beganUntold(next);
        const placed = there => {
            reopening.looking = null;
            if (!there[0]) {
                root.reopenAfresh(next);
                return;
            }
            // One that had no window as the boot ended, or was handed over
            // to open none, comes back without one, held, and the next is
            // begun at the pace; with no realm to hold it in, it opens as
            // any other. Whether a realm holds it is read the once, here,
            // for the word said and for the act, each from its own step of
            // SessionStarts.js: the word was read before the look and the
            // act after it, by a test of its own (a council, 2026-12-09).
            const holds = root.holds;
            if (SessionStarts.wordBecomes(next.back, found.as, holds) === "realm")
                console.info(SessionLines.wordUnkept(next.one.id, "realm", wordsShown));
            if (SessionStarts.comesHeld(next.back, holds)) {
                reopening.begunHeld[next.one.id] = true;
                const waits = root.toTell(next) === root.carryOn
                    && !root.carryOnNow(next.one, next.kept);
                console.info(!ostiole ? SessionLines.heldWithout(next.one.id,
                    next.back.asked === true, wordsShown)
                    : `sessions: reopening ${Viewers.idSaid(next.one.id, wordsShown)} without `
                        + "a window, since his press reaches it in the ostiole");
                root.reopenedHeld(next.one, next.one.cwd, waits ? "" : root.toTell(next));
                if (waits)
                    root.carryOnLater(next.one, next.kept);
                paceFromNow(next.one.id);
                root.reopenSoon();
                return;
            }
            // Placed by its connector and the number it's given now, so it
            // goes beside those given the same screen, a gone one's too.
            // Its workspace's name too, which says where it goes better
            // than the number (Reopening.namedBack).
            const at = Reopening.atOf(next.at);
            // It opens where it goes, its orchestrator's workspace first
            // (opensOn), and never where Joel is unless he asked for it by
            // itself, handed over to be focused with no home and no place.
            // Only with no workspace to open on is where it goes focused
            // first, so it opens there and is seldom seen to move.
            // Reopen Them All puts one back at its kept place, ahead of
            // its orchestrator's workspace (Reopening.broughtBack).
            const quiet = next.one.quiet === true;
            const home = next.back?.home === false ? "" : Places.homeOf(next.one, next.kept);
            const asked = next.one.focused === true && at === null && home === "";
            const into = asked ? null
                : root.opensOn(next.one, at, root.besideOf(reopening.placed), home);
            // One going home is placed beside its kin there (placeQuietly),
            // never moved back to a place kept elsewhere.
            const homed = into?.withKin === true;
            const focuses = !quiet && !homed && into === null;
            console.info(`sessions: reopening ${Viewers.idSaid(next.one.id, wordsShown)}, `
                + `kept at ${root.keptSaid(at)}, `
                + (home !== "" ? `home ${home}, ` : "")
                + (into !== null
                    ? `asked on ${root.spaceSaid(into.workspace)} column ${into.column ?? "last"}`
                    : focuses ? "its place focused" : "beside Joel"));
            // One he asked for keeps the keys at the walk's end (placeOpened).
            if (focuses && !asked)
                reopening.focused = true;
            // The workspace its place is focused on, where the focus lands
            // on its last column: none of Joel's doing till niri tells it
            // there (walksLanding). It's always on the screen in use, since
            // opensOn finds a workspace whenever the kept screen lists one.
            let landsOn = null;
            if (focuses && next.at) {
                landsOn = root.landsOnFor(next.at.workspace, reopening);
                // Said here only with no ask before it to come, else as
                // the last of those ends (landingTold).
                if (landsOn?.said === true)
                    root.landingSaid(next.one.id, landsOn.how);
                Niri.act({ FocusWorkspace: { reference: { Index: next.at.workspace } } });
                Niri.act({ FocusColumnLast: {} });
            } else if (focuses && reopening.back !== null && Niri.windows[reopening.back]) {
                root.focusForWalk([reopening.back]);
                Niri.act({ FocusWindow: { id: reopening.back } });
            }
            reopening.waiting = { classed: null, at: homed ? null : at, opened: null,
                said: false, focuses, asked, landsOn, away: next.at?.away ?? null,
                kept: next.kept ?? null,
                quiet: quiet || homed, quest: next.one.quest ?? "", from: next.one.from ?? "",
                id: next.one.id,
                orchestratedBy: home !== "" ? home : next.one.orchestratedBy ?? "" };
            // The pace is counted from once it's begun and said, so the next
            // is said two seconds after however long this one took to start.
            // Its window's app id, which niri says as it opens, after this.
            // Reopen Them All's carry-on is said as it opens while the
            // uplink has room, else it opens untold and waits its turn
            // (carryOnSoon).
            // One joined runs already, so it is told through its inbox.
            const waits = joining === "" && root.toTell(next) === root.carryOn
                && !root.carryOnNow(next.one, next.kept);
            reopening.waiting.classed = joining === ""
                ? reopened(next.one, next.one.cwd, waits ? "" : root.toTell(next), into)
                : root.joinedHere(next.one.id, joining, { cwd: next.one.cwd, into,
                    kind: quiet ? "pi-spawned" : "pi-session" });
            if (waits)
                root.carryOnLater(next.one, next.kept);
            if (joining !== "" && root.toTell(next) === root.carryOn)
                root.carryOnJoined(found.session, next);
            paceFromNow(next.one.id);
            reopenPatience.restart();
        };
        // One joined is in its folder already, so none is looked for.
        if (joining !== "") {
            placed([true]);
            return;
        }
        reopening.looking = next;
        lookFor([next.one.cwd], placed);
    }
    // A hosted session's turn in the walk: its host brought the
    // conversation back, so only its viewer opens, never its pi, at the
    // place the boot kept, quietly, as any other reopened window does: it
    // goes in the one walk, waited for and placed as theirs are, so the
    // columns after it land beside it (Y2YBTS and KP0L6A, [342c50d4]). One
    // whose viewer is open, or that the boot kept no place of, opens none;
    // one it kept as unplaced, floating or untold, had a window, so it
    // opens going home, as a pi kept so does.
    // One whose host isn't serving it yet, as after a crash, while the host
    // comes back, opens there all the same by the words its restore entry
    // says (Viewers.waitingWords), and waits in the window for its host:
    // kept for later instead, it opened by itself nearly two hours after
    // the walk on 20 November, where Joel had moved on. One whose entry
    // says no words, as an older harness's, or one bound for the workspace
    // Joel is on, where a window would catch his eye, has its place kept
    // for viewKept, and the walk goes on: one with words opens once Joel
    // leaves that workspace, within ASKED_FOR, one without once the host
    // serves it and Joel is away. The walk itself opens with Joel there,
    // and wakes one parked in its host, since it runs only when asked: his
    // Reopen Them All, or `sessions reopen`, or once as the shell first
    // starts in a boot, which he asked for too (bootBrings), and reopening
    // a session carries it on, but for the boot's own walk, which tells
    // none (toTell). Kept back, a parked one would stay offered, and each
    // further Reopen Them All would do nothing he could see (KP0L6A on
    // #3363); only viewKept, which opens by itself, leaves it asleep.
    function reopenViewer(next) {
        const id = next.one.id;
        const session = root.hostedHere(id);
        const at = Reopening.atOf(next.at);
        const opens = at !== null || next.unplaced === true
            ? root.opensOn(next.one, at, root.besideOf(reopening.placed),
                next.back?.home === false ? "" : undefined)
            : null;
        // One kept as unplaced with nowhere quiet to open, as while Joel is
        // on the screen's empty workspace, is bound for his, so it waits for
        // him to leave (joelThere), as a pi kept so opens beside him.
        const joels = Niri.workspace();
        const into = opens ?? (next.unplaced === true && joels
            ? { workspace: joels.id, column: null } : null);
        // Open only as niri lists it, where its list is trusted, so one
        // the windows daemon's index alone still names isn't taken as open.
        const open = root.listedNow(session?.window);
        if (open || into === null) {
            console.info(`sessions: ${id}'s viewer not opened, since `
                + (open ? "it is open" : next.unplaced === true
                    ? "it has nowhere to open" : `none was kept at ${root.keptSaid(at)}`));
            reopenNext();
            return;
        }
        const served = session !== null && Array.isArray(session.attach)
            && session.attach.length > 0 && viewerOf(session.presence) !== "";
        const named = served ? viewerOf(session.presence) : viewerNamed(id);
        // A viewer an earlier walk opened to wait for its host is found by
        // its app id alone, since no record runs for it yet, and the row
        // stays offered until the host serves it: asked again, the walk
        // would open a second one beside it.
        if (!served && root.openNamed(named)) {
            console.info(`sessions: ${id}'s viewer not opened, since it is open, waiting`);
            reopenNext();
            return;
        }
        const words = named === "" ? null : Viewers.waitingWords(next.one);
        const waiting = served ? null : words;
        const title = Viewers.viewerTitle("", next.one.title, next.one.cwd);
        const joelThere = Niri.workspaces[into.workspace]?.is_focused === true;
        if ((!served && waiting === null) || joelThere) {
            // One kept for Joel to leave is marked asked, served or not, so
            // viewKept opens it once he leaves, by its session's words or
            // its own, rather than once he goes away, perhaps hours later;
            // and there, so the time an ask lasts runs only once he has.
            const place = { workspace: into.workspace, column: into.column, at: Date.now() };
            const marks = !joelThere ? {} : Object.assign({ asked: true, there: true },
                words === null ? {} : { waiting: words, named, title });
            keepPlaces(Object.assign({}, keptPlaces, { [id]: Object.assign(place, marks) }));
            console.info(`sessions: ${id}'s viewer waits for `
                + `${joelThere ? "Joel to leave" : "its host"}, kept at `
                + `${root.spaceSaid(into.workspace)} column ${into.column ?? "last"}`);
            reopenNext();
            return;
        }
        // Its own come and refused, none is asked for (viewWith), and the
        // journal says so rather than that one is opening.
        if (root.refusedOwn(named)) {
            console.info(`sessions: ${id}'s viewer not opened, since the window that came `
                + "for it wasn't the sessions kitty's");
            reopenNext();
            return;
        }
        reopening.begun.push(id);
        const asked = served ? view(session, into)
            : viewWith(waiting, named, into, title);
        // One asked of moments ago, by Go To or viewKept, is opening it:
        // that window is the one niri lists, so the walk doesn't wait on it.
        if (!asked) {
            console.info(`sessions: ${id}'s viewer not opened, since `
                + (root.stillHeld(named) ? root.unaskedSaid(named)
                    : "niri lists it open or one asked for is opening"));
            reopenNext();
            return;
        }
        console.info(`sessions: reopening ${id}'s viewer${served ? "" : " to wait for its host"}, `
            + `kept at ${root.keptSaid(at)}, `
            + `asked on ${root.spaceSaid(into.workspace)} column ${into.column ?? "last"}`);
        // A place kept for it before, by a walk Joel was there for or by
        // the cutover, is let go once its window comes (letGoWaitedFor),
        // not as it's asked for: one never come would leave nothing to
        // open it.
        reopening.waiting = { classed: named, at, opened: null, said: false, letGo: !served,
            away: next.at?.away ?? null, kept: next.kept ?? null, quiet: true,
            quest: next.one.quest ?? "", from: next.one.from ?? "", id,
            orchestratedBy: next.one.orchestratedBy ?? "" };
        paceFromNow(id);
        reopenPatience.restart();
    }
    // One parked here, in its holder or in pi's host, which Reopen Them All
    // wakes rather than begins again: told to carry on as it wakes when
    // `next` is told that and the uplink has room, else woken and told
    // once it runs (carryOnLater). Its place is kept as a sleeper's
    // (keepPlaceAsleep), marked asked, since Joel asked for its window, so
    // it opens there as it wakes (Viewers.viewersDue, within ASKED_FOR);
    // where one was kept as it went to sleep, that one is marked asked. Left
    // asleep, 2RCBOJ's parked hold stayed shut after the drill of 15
    // November until it was woken by hand (OSPHT4, [58d7fa8e]).
    // His press with an Ostiole installed (reopenThemAll) wakes it with no
    // place asked for its window, a place kept as it went to sleep marked
    // unasked, so none opens as it wakes and he reaches it in the ostiole;
    // one only a view wakes, asleep in pi's host, is left asleep and said,
    // since its viewer is the window his press no longer opens.
    function wakeReopened(session, next) {
        const id = next.one.id;
        const at = Reopening.atOf(next.at);
        const ostiole = next.back?.ostiole === true;
        if (ostiole && wokenByViewing(session)) {
            console.info(`sessions: ${Viewers.idSaid(id, wordsShown)} left asleep in pi's `
                + "host, since only a view wakes it and his press reaches it in the ostiole");
            return;
        }
        const slept = keptPlaces[id]?.slept === true ? keptPlaces[id] : null;
        const into = slept || ostiole ? null
            : root.opensOn(next.one, at, root.besideOf(reopening.placed),
                next.back?.home === false ? "" : undefined);
        if (slept)
            keepPlaces(Object.assign({}, keptPlaces, { [id]: Object.assign({}, slept,
                { at: Date.now(), asleep: true, asked: !ostiole }) }));
        else if (into !== null)
            keepPlaces(Object.assign({}, keptPlaces, { [id]: { workspace: into.workspace,
                column: into.column, at: Date.now(), slept: true, asleep: true,
                asked: true } }));
        console.info(`sessions: waking ${id}, parked here, `
            + (ostiole ? "with no window" : `kept at ${root.keptSaid(at)}`));
        const telling = root.toTell(next) === root.carryOn;
        // One no hold keeps is never told as its wake: the node takes
        // words for such a one's inbox and answers them put, waking
        // nothing (mycelium's steer_here), so nothing would say it needs
        // beginning. Its wake alone is asked, whose refusal begins it
        // (reopensUnwoken), and it is told at its turn.
        if (telling && session.held && !wokenByViewing(session)
            && carryOnNow(next.one, next.kept)) {
            steerUnasked(session.address, carryOnSteer());
            return;
        }
        wake(session, true, ostiole ? "walk" : undefined);
        if (telling)
            carryOnLater(next.one, next.kept);
    }

    // A pi host's own list of the sessions it runs, as the harness keeps it
    // in its hosts folder, read as it is now for the host `owner` names
    // (Places.hostListOf), or "" for none. Reopen Them All reads it before
    // it believes a hosted presence, since one can outlive its session
    // while its owner, the host's process, runs on.
    Component {
        id: hostListing

        FileView {
            blockAllReads: true
            printErrors: false
        }
    }
    function hostList(owner) {
        const name = Places.hostListOf(owner);
        if (name === "")
            return "";
        const file = hostListing.createObject(root, { path: `${state}/hosts/${name}` }) as FileView;
        const text = file.text();
        file.destroy();
        return text;
    }

    // One whose folder is gone starts its quest afresh in the folder the
    // harness says a new session on it starts in, and is walked again as
    // that, so it lands where the one it stands in for sat; only with no
    // quest, or no start there, is `gone` told and it left shut (OSPHT4's
    // rollback drill, 2026-11-15 [58d7fa8e], where two stayed shut so).
    // pi resumes a session only in its own folder, asking first in any
    // other, so it starts under an id of its own (Places.afresh).
    function reopenAfresh(next) {
        const quest = next.one.quest ?? "";
        const start = quest === "" || next.one.afreshFor !== undefined ? ""
            : Places.questStart(root.questIndex(), quest);
        if (start === "" || start === next.one.cwd) {
            foundGone(next);
            reopenNext();
            return;
        }
        reopening.looking = next;
        lookFor([start], there => {
            reopening.looking = null;
            if (!there[0]) {
                foundGone(next);
                reopenNext();
                return;
            }
            const id = Places.freshId(Date.now(), Math.random);
            console.info(`sessions: ${Viewers.idSaid(next.one.id, wordsShown)}'s folder, `
                + `${Viewers.wordsSaid(next.one.cwd, folderShown)}, is gone, so `
                + `${Viewers.wordsSaid(quest, wordsShown)} starts afresh in `
                + `${Viewers.wordsSaid(start, folderShown)}, as ${id}`);
            reopening.queue = [Object.assign({}, next, { one: Places.afresh(next.one, start, id) })]
                .concat(reopening.queue);
            reopenNext();
        });
    }
    // One left shut, its folder gone, told to the list that asked for it
    // and counted in the walk's tally, whichever list that was.
    function foundGone(next) {
        next.gone?.(next.one, next.one.cwd);
        Reopening.foundGone(reopening?.tally ?? null, next.one);
    }
    // The harness's index of quests, read as it is now, or "" for none.
    // It's big and rewritten often, so it's read, as a host's list is, only
    // as a folder is found gone, never on a timer or a frame.
    function questIndex() {
        const file = hostListing.createObject(root, {
            path: `${state}/quest-workflow/quests.json` }) as FileView;
        const text = file.text();
        file.destroy();
        return text;
    }

    // The session pi's host runs here as `id`, or null.
    function hostedHere(id) {
        return running.find(one => one.here && one.presence?.hosted
            && one.presence.session === id) ?? null;
    }

    // Whether Reopen Them All is about to open, opening or placing one, or
    // looking at the screens first, which any other move would misplace.
    // Not `placing`, which OpenBelow.qml's property of that name would
    // answer to where it's called unqualified.
    function placingNow() {
        return screensWaiting.length > 0 || reopening !== null
            && (reopening.queue.length > 0 || reopening.waiting !== null
                || reopening.looking !== null || reopening.settling);
    }

    // Workspaces given the screen in use in place of a kept screen that was
    // gone, by that screen, each with the number it was kept at there (the
    // `away` Places.js gives a place): taken to the screen when it's
    // connected, once nothing's being placed. A screen can come well after
    // niri starts, as the monitor came 52 s after it on 2026-11-02, and niri
    // keeps a workspace that took a window while its screen was away on the
    // screen it took it on, so without this they'd stay there. Each keeps
    // the other screens as it left (`others`, Places.js's othersAt), said by
    // whoever saw it leave, since a reopen notes one minutes after.
    property var awayFrom: ({})
    function noteAway(away, id) {
        const next = Reopening.notedAway(awayFrom, away, id);
        if (next !== null)
            awayFrom = next;
    }
    // Each workspace's screen and number as last seen with that screen
    // connected, by niri's id. A screen going, as at an undock, sends its
    // workspaces to another, and niri gives one back only if nothing opened
    // in it meanwhile: on 2026-11-03 a session handed over while Joel was
    // undocked made his first workspace the laptop's own. So each workspace
    // moved for its screen going is noted away from it (awayFrom), and goes
    // back in its place when the screen comes. One noted already keeps its
    // first screen, so a laptop shut on its dock never takes the monitor's.
    property var workspacesWere: ({})
    // Says each workspace comeHome holds back once, as it starts to wait,
    // so a screen test that fails shows whether the shell waited.
    property var heldSaid: []
    function sayHeld(waiting) {
        // By the connector it left as well as the screen it waits for,
        // since twins wait for one screen, and one noted on the screen in
        // use before that was heard waits for one that may be it.
        const held = Object.entries(waiting).reduce((all, [screen, kept]) =>
            all.concat(kept.map(one => ({ id: one.id, screen, left: one.output }))), []);
        held.filter(one => !heldSaid.includes(one.id)).forEach(one => console.info(
            `workspace ${one.id} left ${one.left || "a screen"}, `
            + `waits for ${one.screen || "its screen"}`));
        heldSaid = held.map(one => one.id);
    }
    function noteGone() {
        const now = Object.values(Niri.workspaces);
        const outputs = now.map(one => one.output ?? "");
        const noted = Object.values(root.awayFrom)
            .reduce((all, kept) => all.concat(kept.map(one => one.id)), []);
        // Only connectors there as niri last said its workspaces are other
        // screens, since one that comes in the same moment may be the one
        // going, on another connector, and those gone just now are siblings.
        const lefts = root.outputsWere.filter(output => !outputs.includes(output));
        const stayed = outputs.filter(output => root.outputsWere.includes(output));
        const next = {};
        for (const one of now) {
            const was = root.workspacesWere[one.id];
            // One first seen on no screen left none, so it waits for none.
            const left = was !== undefined && was.output !== "" && !outputs.includes(was.output);
            if (left && was.output !== (one.output ?? "") && !noted.includes(one.id))
                root.noteAway({ screen: root.screens[was.output] || was.output, workspace: was.idx,
                    output: was.output,
                    others: Places.othersAt(was.output, stayed, lefts, root.screens) }, one.id);
            next[one.id] = left ? was : { output: one.output ?? "", idx: one.idx };
        }
        root.workspacesWere = next;
        root.outputsWere = [...new Set(outputs)];
    }
    property var outputsWere: []
    function comeHome() {
        if (root.placingNow() || Object.keys(awayFrom).length === 0)
            return;
        const going = Places.homeward(awayFrom, screens, Object.values(Niri.workspaces));
        root.sayHeld(going.waiting);
        if (JSON.stringify(going.waiting) !== JSON.stringify(awayFrom))
            awayFrom = going.waiting;
        going.moves.forEach(move => console.info(move.there === true
            ? `workspace ${move.id} is back on ${move.output}`
            : `workspace ${move.id} goes back to ${move.output}`));
        const back = Niri.current;
        const moving = going.moves.filter(move => move.there !== true);
        // Their order is the windows daemon's to put back, as Joel last had
        // it, since the numbers kept here are from before he moved any while
        // the screen was away (2026-11-11, modules/windows/src/order.rs).
        moving.forEach(move => Niri.act({ MoveWorkspaceToMonitor: { output: move.output,
            reference: { Id: move.id } } }));
        // Each is where it was sent, or found, now, so niri moving it there
        // isn't its screen going again (noteGone), as it was when it went
        // to an alike screen on another connector than the one it left.
        if (going.moves.length > 0) {
            const were = Object.assign({}, root.workspacesWere);
            going.moves.forEach(move => {
                were[move.id] = { output: move.output, idx: Niri.workspace(move.id)?.idx ?? 1 };
            });
            root.workspacesWere = were;
        }
        // A screen just connected keeps its empty workspace while it's the
        // active one there, so the first moved is focused, which lets niri
        // drop the empty one, and then Joel's window again.
        const first = moving[0];
        if (first !== undefined) {
            root.focusForShell([Niri.workspace(first.id)?.active_window_id ?? null]
                .concat(back !== null ? [back] : []));
            Niri.act({ FocusWorkspace: { reference: { Id: first.id } } });
            if (back !== null)
                Niri.act({ FocusWindow: { id: back } });
        }
    }

    // Reopen Them All, as Agents' row runs it: every session the last boot
    // took away, each told to carry on, and then the windows that reopen
    // themselves put back where they sat (P9R1KI, 2026-11-02 [926e389d],
    // after a session that shared Chrome's workspace came back alone, and
    // Joel moved it by hand). Only Reopen Them All puts them back, since a
    // kept place means something only once the sessions are back.
    // `tell` hears what the walk found gone, counted where its list joins
    // the walk (reopenHere). `keptAt`, when given, says where each sat, else
    // where the shell kept it this boot or in the boot being restored
    // (reopenAll). `quiet`, for the walk a boot runs by itself, puts those
    // windows back without the keys, to their workspaces alone, never the
    // one he is in, and only those open by the walk's end (reopenDone, which
    // marks it to end at the pass that follows). His own press spends the
    // boot's once, so a start still undecided takes nothing over from it.
    // Where an Ostiole is installed and a realm holds starts here, his
    // press opens no window on any it reaches (Joel, 2026-12-14: "i want
    // launcher integrations to bring things up in ostiole instead of a new
    // pi window", and his pick the same day: Reopen wakes every session
    // with no window of its own, and he reaches each in one ostiole). Each
    // entry is marked so (`ostiole`), which the walk reads as it takes each
    // up (reopenNext), and one ostiole is opened for them all at the press
    // (ostioleForAll). A boot's own walk stays as it was: it puts back the
    // windows the boot before had, which he never asked to lose.
    function reopenThemAll(lost, tell, keptAt, quiet) {
        if (quiet !== true && bootOnce.brought === null)
            bootSpent([]);
        // His press leaves only one nothing here may begin, said; a
        // boot's own walk comes with those it brings alone (bootBrings).
        const going = lost.filter(one => SessionReturns.comes(one, quiet !== true));
        leftSaid(lost, quiet !== true);
        const boot = root.arrangedBefore();
        const kept = Array.isArray(arrangedOthers[boot]) ? arrangedOthers[boot] : [];
        puttingBack = kept.length > 0
            ? { boot, kept, used: [], back: [], seen: [], given: [], quiet: quiet === true }
            : null;
        const ostiole = quiet !== true && root.holds && portalRuns().length > 0;
        root.reopenAll(!ostiole ? going
            : going.map(one => Object.assign({}, one, { ostiole: true })),
            undefined, keptAt, carryOn, tell);
        if (ostiole && going.length > 0)
            root.ostioleForAll();
    }
    // The one ostiole his Reopen Them All ends in, opened or raised as he
    // presses, never as its walk ends: a window that came a minute later
    // would take the keys from wherever he had gone on to type (Joel,
    // 2026-12-14: "I really don't want my typing stopping anything.").
    // Those the boot before ended and kept come back first, each on its
    // cell where it sat, as his press on the Portal's own row brings them
    // (portalsBack). Else the one he used last is raised, where the desk
    // can tell one (Ostioles.chosen) among those the one address lists
    // (ostiolesAt), never among those a file says: a file outlives an
    // ostiole killed outright, and raised on its word his press ended in
    // a bare terminal and no ostiole (a council, 2026-12-15). With
    // nothing at that address none is listed: the one the shell opened
    // before is raised while the desk has its window, else one is
    // opened, said with why (ostioleSettled); an address there and not
    // answering is waited for, and one last found away is tried again
    // at the press (ostiolesAsked). Else
    // one is opened naming no cell, which goes to the first that needs him,
    // else the one he was in last (the portal's own choice), in a terminal
    // of its own as his press on its row among Programs opens one: drawn
    // by the sessions' kitty it would be one more window of a process that
    // draws them all, which no Go To could then tell from the rest to
    // turn (Ostioles.within). An
    // answer that never came, one that came after his keys had moved or
    // an error in a list's place raises none and opens none, the keys
    // being his by then, and is said to the journal (ostioleSaid); each
    // one his press woke is still a Go To away.
    // The one raised is chosen for no cell at all, never the empty address
    // a Go To would give: by that an ostiole on no cell counted as showing
    // it already, and was raised ahead of the one he used last.
    // A press while the ostiole of one before it is asked for or still
    // coming asks nothing again, as a second Go To on a cell doesn't
    // (ostioleTurning, attaching): a press mid-walk is one the launcher
    // offers, and before this each opened an ostiole of its own. While
    // the address is asked that press is the one his keys are judged by,
    // as a Go To pressed again is (ostioleTurned). Once the one opened
    // has its window a press raises that, the one address not listing it
    // until its program has begun; closed since, a press asks afresh.
    // One that finds the wait for an opened one's window over says that
    // its window never came before it asks afresh: the journal's last
    // word on the press before was that one was opened (a council,
    // 2026-12-15).
    function ostioleForAll() {
        const coming = ostioleComing;
        const fresh = coming !== null && Date.now() - coming.at < viewPatience;
        if (fresh && coming.came === null) {
            coming.from = root.keysAt();
            root.ostioleSaid("asked nothing again", coming.opened
                ? "the one opened is still coming" : "those open are still being listed");
            return;
        }
        if (fresh && String(coming.came) in Niri.windows) {
            Niri.act({ FocusWindow: { id: coming.came } });
            root.ostioleSaid(`raised the ostiole opened in window ${coming.came}`, "");
            return;
        }
        if (portalsDue.length > 0 && portalsBack(root.reopening?.placed ?? []) > 0)
            return;
        // Said as the press asks afresh, and so once: said before the
        // kept ones came back it was said again at the press after, the
        // one opened still held as coming (a council, 2026-12-15).
        if (coming?.opened === true && coming.came === null)
            root.ostioleSaid("gave up on the ostiole opened", "its window never came");
        const asked = { at: Date.now(), from: root.keysAt(), opened: false, came: null,
            had: [], over: false };
        const end = Ostioles.once(answer => root.ostioleSettled(asked, answer));
        asked.settle = answer => {
            asked.over = true;
            end(answer);
        };
        asked.waits = () => root.ostioleSaid("waits to list those open",
            "the one address is not answering");
        ostioleComing = asked;
        root.ostiolesAsked({ ask: "list", kind: "window" }, asked);
        ostioleLapse.createObject(root, { ask: { lapsed: () => asked.settle(undefined) } });
    }
    // Asks the one address `said`, for `asked`: its `settle` is given the
    // answer, once, and is what its own wait calls too, and `over` says
    // it was. An answer of none at all is no daemon there only where
    // the address is away (ostiolesAway): the address is systemd's socket
    // and its daemon starts again at every switch, the shell's link to
    // it down for two seconds or more each time, and read as no daemon a
    // press in that gap opened a second ostiole beside the one he had (a
    // council, 2026-12-15). So an ask the link was down for, or went
    // down under, is held, said (`waits`), and asked again as the address
    // greets (ostiolesHeard), inside the asker's own wait. Once that wait
    // has ended the ask a late answer or the link's going is nothing to
    // it: the link holds every ask until it is answered or goes.
    // Away is what the link's last try found, as long as a minute ago by
    // its own back-off, so an ask that finds the link down and the
    // address away tries the link once and is held for that try's end:
    // read as it stood, an address back at its name was taken for away
    // until the shell's next try, and a press then opened an ostiole
    // beside those he had (a council, 2026-12-15). A name gone or
    // refusing answers a try at once, so the ask waits a turn of the
    // loop and no longer.
    function ostiolesAsked(said, asked) {
        const down = ostiolesAt.wire === null;
        ostiolesAt.find(said, answer => {
            if (asked.over)
                return;
            const away = answer === null && root.ostiolesAway();
            if (answer !== null || (away && (!down || asked.tried === true))) {
                asked.settle(answer);
                return;
            }
            ostiolesHeld = ostiolesHeld.concat([{ said, asked }]);
            if (!away) {
                asked.waits();
                return;
            }
            asked.tried = true;
            ostiolesAt.connectAgain();
        });
    }
    // Whether the address last failed as one with no daemon behind it:
    // nothing at its path, or a name there that refuses a connection. A
    // socket systemd holds takes a connection while its daemon starts
    // again, so a refusal is no daemon on its way: it is the name a
    // stopped socket unit or a service manager that crashed left behind,
    // and waited on it kept his press from opening one until its wait
    // had ended (a council, 2026-12-15).
    function ostiolesAway() {
        const failed = ostiolesAt.failedWith;
        return failed === ostiolesAt.serverNotFound || failed === ostiolesAt.connectionRefused;
    }
    // The asks held for the address to greet, each { said, asked }.
    property var ostiolesHeld: []
    // The address greeted (`there`), or a try of it found it away: each
    // ask held for it is asked now, or answered that no daemon is there.
    // One whose wait ended meanwhile is asked nothing: its asker has gone
    // on.
    function ostiolesHeard(there) {
        const held = ostiolesHeld.filter(one => !one.asked.over);
        ostiolesHeld = [];
        for (const one of held) {
            if (there)
                root.ostiolesAsked(one.said, one.asked);
            else
                one.asked.settle(null);
        }
    }
    Connections {
        target: ostiolesAt

        function onTold(answer) {
            if (answer?.id === "hello")
                root.ostiolesHeard(true);
        }
        // Each try that reached nothing, and not only one that failed
        // another way than the last: an ask held for a try made at its
        // press (ostiolesAsked) ends with that try.
        function onUnreached() {
            if (root.ostiolesAway())
                root.ostiolesHeard(false);
        }
    }
    // The ostiole his Reopen Them All asked for at `asked`, as those open
    // were listed: `answer` the one address's, null with no daemon there
    // and undefined where it never answered. An answer to any ask but the
    // one still held is let go: the wait for an answer and the wait for
    // an opened one's window are read from two clocks, and across a sleep
    // an ask the press after it had replaced could still be answered, and
    // open a second.
    function ostioleSettled(asked, answer) {
        if (ostioleComing !== asked) {
            root.ostioleSaid("let an answer go", "its ask had ended");
            return;
        }
        const unlisted = Ostioles.unlisted(answer);
        const moved = answer === undefined ? "those open were never listed"
            : unlisted !== "" ? `those open were not listed, the address saying ${unlisted}`
            : root.keysWent(asked.from) ? "the focus moved since the press" : "";
        // With nothing at the address none can be listed, and the one the
        // shell opened and took a window for is the one ostiole it knows
        // of: that window is raised for as long as the desk has it,
        // however long since. Let go with the wait for it, as it was,
        // every press past that wait opened one more for as long as the
        // address stayed away (a council, 2026-12-15).
        const away = answer === null ? root.ostiolesGone : "";
        const kept = away !== "" && ostioleTook !== null && String(ostioleTook) in Niri.windows;
        const one = answer === undefined || unlisted !== "" ? null
            : kept ? { window: ostioleTook }
            : Ostioles.chosen(Ostioles.listed(answer?.records), ostioleWindows(), null);
        const named = one === null ? ""
            : `the ostiole${kept ? " opened" : ""} in window ${one.window}`;
        const runs = portalRuns();
        if (one !== null && moved === "") {
            ostioleComing = null;
            Niri.act({ FocusWindow: { id: one.window } });
            root.ostioleSaid(`raised ${named}`, away);
        } else if (one !== null || moved !== "" || runs.length === 0) {
            ostioleComing = null;
            root.ostioleSaid(one !== null ? `left ${named} where it is`
                : "opened no ostiole", moved || "no Ostiole is installed");
        } else {
            // The windows the desk has are read as it is opened, and its
            // wait counted from then: read at the press, a terminal of
            // his own opened while the address was asked was taken for
            // it, and a slow answer ate into the wait.
            ostioleComing = Object.assign({}, asked, { opened: true, at: Date.now(),
                had: Object.keys(Niri.windows) });
            Niri.spawn(["kitty"].concat(runs));
            // Why, where nothing answers: said bare, the line read as
            // the one for none open at an address that answers.
            root.ostioleSaid("opened an ostiole", away);
        }
    }
    // Why an ostiole is opened, or the one opened raised, with no daemon
    // at the one address.
    readonly property string ostiolesGone: "nothing answers at the one address"
    // The window taken for the ostiole the shell last opened for his
    // Reopen Them All (portalCame), null until one is: kept past the
    // wait for it, for a press that finds nothing at the address.
    property var ostioleTook: null
    // What a press of his Reopen Them All did about its ostiole, and why
    // where it did nothing, said to the journal whatever the reports
    // option says: said through Report alone, which writes only for a
    // test, a press that raised none and opened none left no line on his
    // machine to say so (a council, 2026-12-15).
    function ostioleSaid(did, why) {
        const words = `${did} for those his press reopens${why === "" ? "" : `: ${why}`}`;
        console.info(`sessions: ${words}`);
        Report.say(words);
    }
    // A row's own Reopen where what the launcher begins is shown in an
    // ostiole (showsHeld): he asked that the launcher "bring things up in
    // ostiole instead of a new pi window" (Joel, 2026-12-14), so the session is
    // begun held with no window of its own, as his Reopen Them All begins
    // each (reopenedHeld), and shown in an ostiole once its pi says it
    // runs (rowsShown). Until then it is due one, by its id, with the
    // press it was for (`press`, as pressOf read it when he made it): a
    // start, his words to a new session (`told`, its first prompt) and a
    // resume take this road too (begunHeld, resumed), and each end names
    // its act. That it was begun so is said as it is, since nothing
    // shows of it until its pi runs.
    property var rowsDue: Places.byName()
    function rowReopened(lost, press, told) {
        root.rowsDue = Places.byName(root.rowsDue, { [lost.id]: press });
        console.info(`sessions: began one with no window for ${press.act}, to show it in an `
            + `ostiole once it runs: ${Viewers.idSaid(lost.id, wordsShown)}`);
        root.reopenedHeld(lost, lost.cwd, told);
    }
    // One is due an ostiole only while its begin's mark stands or it
    // runs: a begin that came to nothing, or a pi that ended before it
    // said it ran, takes the mark away (begunAgain, seenEnded), and left
    // due, whatever said that id within five minutes was shown and
    // raised as his press's (a council, 2026-12-15). It is let go as
    // the mark goes, said. One begun with no window is looked for
    // only until a later begin lays a mark of its own (begunIn): looked
    // for past it, the end of that begin's hold let go the mark and
    // the press of the later begin of the same session, and said it
    // ended as it began. One whose mark only went is looked for
    // still, so its end is said (HeldListing.unmarked).
    onBegunAtChanged: {
        root.rowsLetGo();
        const stale = HeldListing.unmarked(root.begunIn, root.begunAt);
        if (stale.length > 0)
            root.begunIn = Reopening.without(root.begunIn, stale);
    }
    // Whether the session `id` is found running here, a hosted one by
    // its host's own list.
    function foundRunning(id) {
        const listed = owner => Places.hostSays(owner, root.hostList(owner));
        return Places.foundHere(id, root.running, [], listed).as === "running";
    }
    function rowsLetGo() {
        const due = root.rowsDue;
        const gone = Object.keys(due).filter(id => root.begunAt[id] === undefined
            && !root.foundRunning(id));
        if (gone.length === 0)
            return;
        root.rowsDue = Reopening.without(due, gone);
        for (const id of gone)
            root.rowsUnshown(id, due[id], "nothing is begun for it now", "lost");
    }
    // Each session begun with no window whose node answered the hold
    // it began it in, until its pi says it runs: that hold, when, the
    // mark it was begun under, which it stands no longer than, what
    // began it, and for a start of his the name the foot says it by. A
    // pi that ends as it starts, as one whose session was carried from
    // this machine does, says no presence, so the node tells the shell
    // nothing of it: his first Reopen Them All raised an ostiole and
    // brought nothing up, with no word anywhere (Joel's press,
    // 2026-12-15). Until the node tells of such an end (KP0L6A,
    // 2026-12-15: the kind `start`), what is held here is listed as
    // each is begun and at `endsPace` for as long as any stands here
    // (endsLooked). `seen` is marked in place once a listing names its
    // hold, as a press's marks are.
    property var begunIn: Places.byName()
    function heldBegan(one, hold) {
        const press = root.rowsDue[one.id];
        root.begunIn = Places.byName(root.begunIn, { [one.id]: { hold, one, at: Date.now(),
            seen: false, mark: root.begunAt[one.id], start: press?.said,
            act: press?.act ?? (one.untold === true
                ? "the boot's own walk" : "an ask to reopen it") } });
        Qt.callLater(root.endsLooked);
    }
    // Far under the time a start is given, so one that ended at once
    // is said while he still looks for it, and no faster, each look
    // being a program run.
    readonly property int endsPace: 5000
    // Read by its case, which makes each look itself, and put out of
    // the reach of each case that begins one so, where a look it made
    // mid-step would be a listing the step never asked.
    readonly property alias endsTimer: endsClock
    Timer {
        id: endsClock
        interval: root.endsPace
        repeat: true
        running: Object.keys(root.begunIn).length > 0
        onTriggered: root.endsLooked()
    }
    // Lists what is held here for those begun so, and asks the node of
    // each hold a listing named once and names no more (endsAsked).
    // One whose hold no listing ever named is asked of by nothing, each
    // ask being a program run: its hold may stand where this listing
    // doesn't reach. A listing that failed, had no answer or couldn't
    // be run tells nothing of any (HeldListing.ran). One begun, or
    // begun again, since the listing was asked is left to the next.
    // Looked for no more, unsaid: one that runs by now; one begun
    // longer ago than a begin is taken as begun, whose pi may hang in a
    // hold that stands, said by nothing as before; and a start due an
    // ostiole no more, which was said as it was let go. One look is out
    // at a time, its asks with it: two out at once, the later
    // answered first, the earlier's listing read a hold begun since
    // as named once and named no more, and behind a node that hangs
    // they stood in a row (a council, 2026-12-15). A look wanted
    // meanwhile is owed, and made as this one ends, so one begun as a
    // look was out is listed at once and not a pace on.
    property bool endsOut: false
    property bool endsOwed: false
    function endsLooked() {
        const asked = root.begunIn;
        if (Object.keys(asked).length === 0)
            return;
        if (root.endsOut) {
            root.endsOwed = true;
            return;
        }
        root.endsOut = true;
        root.nodeAsked(SessionStarts.holdsAsked(realm), (listed, ended) => {
            // The look ends whatever fails here: left out, every look
            // after it would only be owed.
            let gone = [];
            try {
                const told = HeldListing.ran(listed, ended);
                const held = HeldListing.ids(listed);
                const now = Date.now();
                const ids = Object.keys(asked).filter(id => root.begunIn[id] === asked[id]);
                const over = ids.filter(id => root.foundRunning(id)
                    || !Reopening.begunLately({ [id]: asked[id].at }, id, now)
                    || (asked[id].start !== undefined && root.rowsDue[id] === undefined));
                const left = ids.filter(id => told && !over.includes(id));
                const named = left.filter(id => held.includes(asked[id].hold));
                for (const id of named)
                    asked[id].seen = true;
                root.begunIn = Reopening.without(root.begunIn, over);
                gone = left.filter(id => asked[id].seen && !named.includes(id));
            } finally {
                root.endsAsked(asked, gone);
            }
        });
    }
    // Asks the node of the hold of each of `gone`, those of `asked`
    // a listing names no more, one at a time, and says ended each the
    // node says ended (HeldListing.endedSaid). A listing that names a
    // hold no more doesn't say it ended: the node's passes one over in
    // silence where its record can't be read as it looks, and taken
    // by that alone a session whose pi was loading had its mark let
    // go, his next press beginning a second on its log (a council,
    // 2026-12-15). One the node says no end of is looked for still,
    // as is one begun again since its ask was made, which stands in
    // another hold by then. The look is over once the last is
    // answered, and one owed meanwhile is made then; the next is
    // asked of whatever fails as an end is said.
    function endsAsked(asked, gone) {
        if (gone.length === 0) {
            root.endsOut = false;
            if (root.endsOwed)
                Qt.callLater(root.endsLooked);
            root.endsOwed = false;
            return;
        }
        const id = gone[0];
        const begun = asked[id];
        root.nodeAsked(HeldListing.oneAsked(realm, begun.hold), (printed, ended, said) => {
            try {
                if (root.begunIn[id] === begun && HeldListing.endedSaid(said, begun.hold)) {
                    root.begunIn = Reopening.without(root.begunIn, [id]);
                    root.endedUnseen(id, begun);
                }
            } finally {
                root.endsAsked(asked, gone.slice(1));
            }
        });
    }
    // Says the session `id`, begun with no window as `begun` keeps it,
    // ended before its pi said it runs: to the journal, and at the
    // launcher's foot where a press of his began it, by the start's own
    // name or its row's, never a press that does nothing; one the
    // boot's own walk began, which nobody pressed for, in the journal
    // alone. It is let go, its mark with it, which is the one it was
    // begun under (onBegunAtChanged), so it may be begun again
    // at once, and due an ostiole no more before that mark goes, so a
    // start is said the once, as ended, and not as nothing running for
    // it beside that (rowsLetGo). The line ends on its id and its
    // hold, a start's being minted, so a case can want the rest.
    function endedUnseen(id, begun) {
        const quiet = begun.one.untold === true;
        console.warn(`sessions: one begun by ${begun.act} ended before its pi said it runs, `
            + `its hold held here no more${quiet ? ", said at no foot, nobody having pressed "
                + "for it" : ""}: ${Viewers.idSaid(id, wordsShown)}, the hold ${begun.hold}`);
        root.rowsDue = Reopening.without(root.rowsDue, [id]);
        root.begunAt = Reopening.without(root.begunAt, [id]);
        if (!quiet)
            root.unhosted(begun.start
                ?? Viewers.rowSaid(id, root.reopenRows[id] ?? begun.one), "heldEnded");
    }
    // Says one due an ostiole let go, shown in none, with why: to the
    // journal, and for a start of his, which has no row to say how it
    // stands, as a warning and at the launcher's foot too. The foot ends
    // on what he can do: with nothing begun for it now, start it again
    // (heldLost); one let go for its pi being slow (`how` "late") may
    // run all the same, so it says to go to it where it is listed
    // (heldLate), since started again it could be two; and one found
    // running as it is let go ("up") is said up, to go to (heldUp),
    // since said never up, as it was across a sleep, his next press
    // began a second beside it (a council, 2026-12-15). A start's line
    // ends on its id, which is minted, so a case can want the rest.
    function rowsUnshown(id, press, why, how) {
        const named = Viewers.idSaid(id, wordsShown);
        if (press.said === undefined) {
            console.info(`sessions: ${named}, begun by ${press.act}, is shown in no ostiole: `
                + why);
            return;
        }
        console.warn(`sessions: one begun by ${press.act} is shown in no ostiole, ${why}: `
            + named);
        root.unhosted(press.said,
            how === "up" ? "heldUp" : how === "late" ? "heldLate" : "heldLost");
    }
    // Looks at the starts due an ostiole as any comes or goes, and as the
    // soonest of them has waited the time a start is given (startsWithin):
    // one whose pi hasn't said it runs by then is said so once, a warning
    // in the journal and a line at the launcher's foot, and stays due,
    // since a pi slow to load still comes and is shown then, said as
    // running after all (rowShown). A start whose session is due no
    // more may be pressed again.
    onRowsDueChanged: root.startsLooked()
    Timer {
        id: startsClock

        onTriggered: root.startsLooked()
    }
    function startsLooked() {
        const due = root.rowsDue;
        const now = Date.now();
        const done = Object.keys(root.startsDue).filter(key => root.startsDue[key].begun
            && due[root.startsDue[key].id] === undefined);
        root.startsDue = Reopening.without(root.startsDue, done);
        const waited = Object.keys(due).filter(id => due[id].said !== undefined
            && due[id].unseen !== true);
        const over = waited.filter(id => now - due[id].at >= root.startsWithin);
        const left = waited.filter(id => !over.includes(id))
            .map(id => due[id].at + root.startsWithin - now);
        startsClock.stop();
        if (left.length > 0) {
            startsClock.interval = Math.min(...left);
            startsClock.start();
        }
        if (over.length === 0)
            return;
        root.rowsDue = over.reduce((all, id) => Places.byName(all,
            { [id]: Object.assign({}, due[id], { unseen: true }) }), due);
        for (const id of over) {
            console.warn(`sessions: one begun by ${due[id].act} is not shown yet, its pi not `
                + `having said it runs: ${Viewers.idSaid(id, wordsShown)}`);
            root.unhosted(due[id].said, "heldUnseen");
        }
    }
    // The clock those due are looked at by (rowsSwept), for as long as
    // any is.
    Timer {
        interval: root.rowsSwept
        repeat: true
        running: Object.keys(root.rowsDue).length > 0
        onTriggered: root.rowsShown()
    }
    // Shows each one a row's Reopen began that runs by now and says its
    // address, and lets go of each that didn't come to run for as long as
    // one begun is taken as begun (Reopening.begunLately), said: shown
    // whenever it came, a session his press began an hour ago would
    // bring a window up by the shell's own hand. Looked at as the node
    // tells of a session moving, and by a clock for one that never does.
    // One that says a start's id is taken for the session it began only
    // where its pi began since the press and it sits in the hold the
    // start answered (pressBegan).
    function rowsShown() {
        const due = root.rowsDue;
        const ids = Object.keys(due);
        if (ids.length === 0)
            return;
        const listed = owner => Places.hostSays(owner, root.hostList(owner));
        const found = ids.map(id => Places.foundHere(id, root.running, [], listed));
        const late = ids.filter(id => !Reopening.begunLately({ [id]: due[id].at }, id,
            Date.now()));
        const said = (id, nth) => found[nth].as === "running"
            && PiSource.capitals(found[nth].session.address) !== ""
            && root.pressBegan(id, due[id], found[nth].session);
        const runs = ids.filter((id, nth) => !late.includes(id) && said(id, nth));
        if (runs.length + late.length === 0)
            return;
        root.rowsDue = Reopening.without(due, runs.concat(late));
        for (const id of late) {
            const up = said(id, ids.indexOf(id));
            root.rowsUnshown(id, due[id], up ? "its pi said it runs too late to show it unasked"
                : "its pi didn't say it runs in time", up ? "up" : "late");
        }
        for (const id of runs) {
            // One said not shown yet is said to run after all, in the
            // place of that line.
            if (due[id].unseen === true)
                root.unhosted(due[id].said, "heldCame");
            root.rowShown(found[ids.indexOf(id)].session, due[id]);
        }
    }
    // How far before it was a process's start may read: the node counts
    // it from the second the machine booted, said whole, so a pi begun
    // at a press can read as begun up to a second before it.
    readonly property int startReadWithin: 2000
    // Whether `session`, which says it is the one `press` began as `id`,
    // may be: a start's id is minted at the press, so nothing that ran
    // before it is the session it began, whatever id it says, and shown
    // as that, anything that learnt the id was raised as his start (a
    // council, 2026-12-15). Read off its presence's own word of when its
    // pi began (Reopening.startedSince), with the slack a process's
    // start is read by; one that names no start is taken as before.
    // On his own machine that word is the presence's own, which any
    // program of his writes, so where the start's node answered which
    // hold it began (startHeld), the session must be said to sit in
    // that hold too, which is the node's word (KP0L6A, 2026-12-15).
    // One a host of pi's runs is never said held, its process being
    // the host's, and one whose pi is a child of what its hold runs is
    // listed in no hold for good, which program a machine names as its
    // pi being the machine's word: each is taken by when its pi began
    // alone, said, so none stays unshown. Only one listed in another
    // hold is refused.
    // Asked only of a start: a row's Reopen and a reopening carry the
    // session's own id, and one living under it is the one to show. One
    // not taken stays due, each why said to the journal once.
    function pressBegan(id, press, session) {
        if (press.said === undefined)
            return true;
        const since = !Reopening.startedSince(session.presence, 0)
            || Reopening.startedSince(session.presence, press.at - root.startReadWithin);
        const hosted = Boolean(session.presence?.hosted);
        const loose = press.hold !== undefined && (hosted || typeof session.held !== "string");
        // Each marked in place: the press stands as it is, and a mark
        // laid by a new map would look at those due again from here.
        if (since && loose && press.loose !== true) {
            press.loose = true;
            console.info(`sessions: one that says it is the session ${press.act} began is `
                + (hosted ? "run by a host, which sits in no hold of its own"
                    : "listed in no hold, as one whose pi is a child of what its hold runs is")
                + `, so it is taken by when its pi began alone: ${Viewers.idSaid(id, wordsShown)}`);
        }
        if (since && (press.hold === undefined || loose || session.held === press.hold))
            return true;
        const why = since ? "unheld" : "before";
        if (press[why] !== true) {
            press[why] = true;
            console.warn(`sessions: one that says it is the session ${press.act} began `
                + (since ? "is held elsewhere than its start answered"
                    : "was running before the press")
                + `, so it is not shown as that: ${Viewers.idSaid(id, wordsShown)}`
                + (since ? `, held as ${Viewers.wordsSaid(session.held, wordsShown)}`
                    + ` where its start answered ${press.hold}` : ""));
        }
        return false;
    }
    // Shows `session`, which a row's Reopen or another press of his
    // (`press`, as pressOf read it) began with no window: in the ostiole
    // the desk can tell among those the one address lists, one on its cell already ahead of the
    // one he used last (Ostioles.chosen), asked by its name to show the
    // cell (modules/portal/contract, Show), and raised once it says it
    // does or has begun to. The window is named because the desk has
    // tied it to one of its own by then: a show that named none could
    // land in one no window here can be told for, and nothing would be
    // raised. Nothing is turned or raised over him, since he doesn't
    // want anything stopping his typing (Joel, 2026-12-14): where his
    // keys moved since the press, where a key or the pointer of his
    // came since it in whatever window (Ostioles.touchedSince, which a
    // window that is no ostiole tells of too, and which reads nothing
    // ever heard of them as in use from before it), or where the list says
    // an ostiole was typed in or begun since (Ostioles.usedSince), read
    // again at each end, so one that began while an ask was out counts.
    // The list is read first all the same: one on the cell already is
    // then left where it is, never given a second beside it, one the
    // show had turned by then is left where it is, and else one opens
    // on the cell without the focus; a window of the session's own is
    // left unraised. Each of those is told the launcher's foot, since
    // nothing came forward to show it (heldBehind). With none open, none
    // the desk can tell, nothing at the address as it is asked to list
    // or to show, no answer in an ask's patience or a refusal, it opens
    // as a Go To with no ostiole to turn does (openedOwn), and a refusal
    // is said with its code. Each end is said with why (rowSaid), since
    // the reports that said some are off on his own machine, and told
    // once to the press where it asks to hear it (`ended`, a function
    // given one word: "raised", "left" for one left where it is,
    // "behind" for one opened without the focus, "own" for one opened
    // with it or asked for before and coming still, and "refused" where
    // none could be). It is told only of a session that came to be
    // shown: one let go while due (rowsUnshown) tells the foot alone.
    function rowShown(session, press) {
        const address = PiSource.capitals(session.address);
        const act = press.act;
        let used = "";
        const away = () => root.keysWent(press.from) ? "the focus moved since the press"
            : !Ostioles.touchedSince(root.keysTouch, press.at, Date.now()) ? used
            : Ostioles.unheard(root.keysTouch) ? "nothing was heard of his keys yet"
            : "his keys or pointer were used since the press";
        // Each road below comes to one end, told to the press, and to
        // the foot where it was shown and nothing raised.
        const end = word => {
            if (word === "left" || word === "behind")
                root.unhosted(press.said ?? session, "heldBehind");
            (press.ended ?? (() => {}))(word);
        };
        const left = did => {
            root.rowSaid(`${did} and left it where it is`, away(), act);
            end("left");
        };
        const own = why => {
            const behind = away();
            root.rowSaid(`showed ${address} in no ostiole`, why, act);
            end(!root.openedOwn(session, behind) ? "refused" : behind === "" ? "own" : "behind");
        };
        // Its own window is Go To's to raise (openedOwn), which raises
        // it whatever his keys did, so it is asked only where they did
        // nothing.
        if (root.windowHere(session) && away() !== "") {
            left(`found ${address} in a window of its own`);
            return;
        }
        if (root.windowHere(session)) {
            own("it has a window of its own here");
            return;
        }
        const waits = () => root.rowSaid(`waits to show ${address}`,
            "the one address is not answering", act);
        root.ostiolesAnswer({ ask: "list", kind: "window" }, waits, answer => {
            const unlisted = Ostioles.unlisted(answer);
            if (answer === undefined || answer === null || unlisted !== "") {
                own(answer === undefined ? "those open were never listed"
                    : answer === null ? root.ostiolesGone
                    : `those open were not listed, the address saying ${unlisted}`);
                return;
            }
            if (Ostioles.usedSince(answer?.records, press.at))
                used = "an ostiole was typed in or begun since the press";
            const one = Ostioles.chosen(Ostioles.listed(answer?.records), ostioleWindows(),
                address);
            if (one === null) {
                own("none is open that the desk can tell");
                return;
            }
            if (away() !== "" && one.shows) {
                left(`found ${address} in the ostiole in window ${one.window}`);
                return;
            }
            if (away() !== "") {
                own(away());
                return;
            }
            const named = { ask: "show", address, window: `window:${one.pid}` };
            root.ostiolesAnswer(named, waits, shown => {
                // The address gone under the show is no refusal of the
                // ostiole's: said as one, his journal named a process
                // that had said nothing.
                if (shown === null) {
                    own(root.ostiolesGone);
                    return;
                }
                const told = Ostioles.shown(shown);
                if (told.refused !== "") {
                    own(`the ostiole of process ${one.pid} said ${told.refused}`);
                    return;
                }
                const did = `${told.state === "shown" ? "showed" : "began to show"} ${address} `
                    + `in the ostiole in window ${one.window}`;
                if (away() !== "") {
                    left(did);
                    return;
                }
                Niri.act({ FocusWindow: { id: one.window } });
                root.rowSaid(`${did} and raised it`,
                    Ostioles.touchSaid(root.keysTouch, press.at, Date.now()), act);
                end("raised");
            });
        });
    }
    // Asks the one address `said` and tells `then` its answer, once: null
    // with nothing at the address, and undefined where none came within
    // the patience an ask of an ostiole is given (ostiolePatience).
    // `waits` is run where the address is there and not answering
    // (ostiolesAsked).
    function ostiolesAnswer(said, waits, then) {
        const asked = { over: false, waits };
        const end = Ostioles.once(then);
        asked.settle = answer => {
            asked.over = true;
            end(answer);
        };
        root.ostiolesAsked(said, asked);
        ostioleLapse.createObject(root, { ask: { lapsed: () => asked.settle(undefined) } });
    }
    // What a row's Reopen, or the press `act` names, came to in an
    // ostiole, and why where it came to none, said to the journal
    // whatever the reports option says, as his Reopen Them All's ends
    // are (ostioleSaid).
    function rowSaid(did, why, act) {
        const words = `${did}, for ${act}${why === "" ? "" : `: ${why}`}`;
        console.info(`sessions: ${words}`);
        Report.say(words);
    }
    // When the ostiole his Reopen Them All ends in was asked for, where
    // his keys were at his last press for it, and the ask's one end
    // (`settle`, `over` once it ran; ostiolesAsked); null once one is
    // raised or none is to come. One opened (`opened`,
    // `at` then when, `had` the windows niri listed then) is coming
    // until a terminal's window the desk didn't have is listed (`came`,
    // by portalCame), and is held as the one to raise for as long as a
    // viewer's window is waited for (viewPatience).
    property var ostioleComing: null
    // The one address every ostiole that runs answers at (modules/portal's
    // contract, The One Address), asked which are open as his Reopen Them
    // All is pressed. Never watched: a window he types in tells a watcher
    // a line a second, and nothing is drawn from them here.
    Daemon {
        id: ostiolesAt

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/ostioles.sock`
        kind: "window"
        live: false
        keptThroughGap: false
    }
    // Each window but kitty's, as it first shows tiled this boot, matched to
    // one kept by its program and title (Places.js's matchOther) and moved
    // once, beside the windows kept with it (whereBack), with the keys going
    // with it, as Joel just opened it. Those already open are put back once
    // the sessions are, and Joel's window focused again after.
    property var puttingBack: null
    function putBackOpen() {
        if (puttingBack === null || root.placingNow())
            return;
        const back = Niri.current;
        const going = puttingBack;
        root.focusedIds = [];
        const moved = Object.values(Niri.windows).sort((a, b) => a.id - b.id)
            .filter(window => root.putBack(window));
        if (going.quiet) {
            if (going.ends === true && puttingBack === going)
                puttingBack = null;
            return;
        }
        if (moved.length > 0 && back !== null) {
            root.focusForShell(root.focusedIds.concat([back]));
            Niri.act({ FocusWindow: { id: back } });
        }
    }
    function putBack(window) {
        const going = puttingBack;
        const key = String(window.id);
        if (going === null || window.app_id === "kitty" || going.seen.includes(key)
            || !window.layout?.pos_in_scrolling_layout
            || going.quiet && window.id === Niri.current)
            return false;
        going.seen.push(key);
        const index = Places.matchOther(going.kept, going.used, window.app_id ?? "",
            window.title ?? "");
        if (index < 0)
            return false;
        going.used.push(index);
        const at = going.kept[index];
        const beside = root.besideOf(going.back);
        // Not beside a twin monitor's windows, though they share its screen.
        const found = Places.whereBack(at, beside, Places.twinsOf(at, going.kept));
        const there = root.screensThere();
        const inUse = Reopening.inUseFor(going.inUse, Niri.workspace()?.output ?? null, there);
        // Each window put back gives its twins' connectors, after its
        // sessions', so twin monitors on new connectors take one each:
        // only one connected now showing its screen (Reopening.js's keptBack).
        const back = Reopening.keptBack(at, going.kept, there, { given: going.given, inUse });
        const kept = back.kept;
        going.given.push(back.gives);
        const output = found.output ?? kept.output ?? inUse;
        const where = found.make ? Object.assign({}, found, { output }) : found;
        const workspace = Niri.workspace(window.workspace_id);
        const column = window.layout.pos_in_scrolling_layout[0];
        let into = workspace?.id ?? null;
        // One kept on a workspace of its own has none while another window
        // shares it: none of those back before it does, or it would join
        // them. Held there, a chat kept alone between two sessions' stayed
        // with Joel's windows on the first, as it opened.
        const shared = where.make && Object.values(Niri.windows)
            .some(other => other.id !== window.id && other.workspace_id === window.workspace_id);
        if (workspace && (shared || !Places.holds(where, { workspace, column }, beside)))
            into = going.quiet ? root.moveQuietly(window, where, workspace)
                : root.moveTo(window, where, workspace, column, beside);
        if (into !== null && kept.away !== null)
            root.noteAway(kept.away, into);
        going.back.push({ id: window.id, at });
        if (going.used.length === going.kept.length)
            puttingBack = null;
        return true;
    }
    // A session's window Reopen Them All placed, with the place it was kept
    // at, for the windows put back beside it. Known by its window, since
    // its pi's record can come a minute and more after the window does.
    function besideKept(id, kept) {
        if (puttingBack !== null && kept)
            puttingBack.back.push({ id, at: kept });
    }
    // Each window given, by its kept place, as niri has it now: those back
    // from the boot being put back, its sessions and the windows put back so
    // far, or the sessions Reopen Them All placed.
    function besideOf(windows) {
        const beside = [];
        for (const one of windows) {
            const window = Niri.windows[one.id];
            const workspace = window ? Niri.workspace(window.workspace_id) : null;
            if (workspace)
                beside.push({ id: one.id, at: one.at, workspace,
                    column: window.layout?.pos_in_scrolling_layout?.[0] ?? 0 });
        }
        return beside;
    }
    // A screen's last workspace, the empty one niri keeps after the rest.
    function lastOn(output) {
        const its = Object.values(Niri.workspaces).filter(one => one.output === output)
            .sort((a, b) => a.idx - b.idx);
        const last = its[its.length - 1];
        return last && last.active_window_id === null ? last.id : null;
    }

    // Whether the lock is held (shell.qml binds it from Lock.qml). niri
    // refuses every move while locked and says nothing of the lock over
    // its socket, and the lock's own word that it's let go comes before
    // niri has had it, so the windows of sessions opened behind it are
    // placed only once niri gives the keys back to a window, or a second
    // after the lock is let go when none takes them, as on a workspace
    // with no window.
    property bool behindTheLock: false
    property bool lockLetGo: true
    // Whether his keys and pointer have been still an hour (shell.qml binds it from
    // Still.qml), which holds the want bell: the away he named beside the one he says
    // himself (2026-12-11: "any time i do not interface with the computer for an hour").
    // Away.qml's ten minutes held it until then, and silenced a bell he'd have heard
    // from across the room.
    property bool stillAnHour: false
    onBehindTheLockChanged: {
        if (behindTheLock) {
            lockLetGo = false;
            lockLettingGo.stop();
        } else {
            lockLettingGo.restart();
        }
    }
    Timer {
        id: lockLettingGo
        interval: 1000
        onTriggered: root.lockGone()
    }
    function lockGone() {
        if (root.behindTheLock || root.lockLetGo)
            return;
        lockLettingGo.stop();
        root.lockLetGo = true;
        root.placeBehind(true);
    }
    function placeable() {
        return !root.behindTheLock && root.lockLetGo;
    }
    // Each session opened behind the lock, placed as it would have been:
    // one with a place kept by the check once the last is placed, one
    // another session started with its quest's sessions. One whose kin is
    // in a kitty that hasn't yet said which window is whose, as one started
    // from the sessions' kitty beside its sender, stays held until it has
    // (onRunningChanged), rather than left wherever Joel's focus was.
    // `afresh` as the lock lets go: a wait niri couldn't carry out behind
    // it is begun again, not charged as run out.
    function placeBehind(afresh) {
        const going = root.reopening;
        if (!going)
            return;
        const behind = going.behind;
        going.behind = [];
        for (const held of behind) {
            if (!Niri.windows[held.entry.id])
                continue;
            if (held.entry.at !== null)
                going.placed.push(held.entry);
            else if (held.entry.quiet
                && root.placeQuietly(held.entry.id, held.waiting) === "waiting")
                going.behind.push(held);
        }
        if (going.queue.length === 0 && going.waiting === null && going.looking === null
            && !root.reopenPaced) {
            if (afresh === true)
                going.settling = false;
            root.settleReopened();
        }
    }

    // A session whose window never opens in half a minute is given up on,
    // and placed if it comes later (reopenedWindow). One whose window opened
    // but couldn't be placed yet, as while its screen is away, is left to
    // the check once the last is placed.
    // Read by its case, that a wait given up on says its landing.
    readonly property alias patienceTimer: reopenPatience
    Timer {
        id: reopenPatience
        interval: 30000
        onTriggered: {
            const waiting = root.reopening?.waiting;
            if (waiting)
                console.info(`sessions: ${waiting.id} ${waiting.opened === null
                    ? "opened no window" : "wasn't placed"} in 30 s`);
            if (waiting && waiting.opened === null)
                root.reopening.late.push(waiting);
            else if (waiting && waiting.at !== null)
                root.reopening.placed.push({ id: waiting.opened, at: waiting.at,
                    away: waiting.away });
            if (root.reopening) {
                root.landingLeft(root.reopening);
                root.reopening.waiting = null;
            }
            root.reopenNext();
        }
    }

    // Go to a session: its window, or, when niri's isn't known, kitty's,
    // which kitty raises if niri lets it. A held session in no window is
    // attached in a new one, and only then: Go To never makes a second
    // window of a session (Joel: "seeing multiples of the same thing
    // gives me executive dysfunction"). A hosted one, which pi's host runs
    // under a unit of its own with no window, is viewed in a new one by the
    // words its node gives (Jitsusama/mycelium: `attach --host H --session
    // ID`), named for it alone (viewerOf), so niri's word on that window is
    // what Go To raises next time; with no words it tells `unhosted`, `why`
    // "hosted", or "unnamed" for an id that can't name a viewer's window;
    // "unowned", told as it opens its own, a window niri lists under the
    // viewer's app id was drawn by another program (heldByAnother), or
    // "disowned", told opening none, the window that came for the one it
    // asked for was refused too (refusedAsks), as a pid read wrong refuses
    // its own; "untaken", told to the press that asked, no kitty took the
    // window it asked for (untaken), or "stillComing" where the kitty only
    // didn't answer, so it may yet come; "askedAgain", told to the press
    // holding the ask, no kitty took it but it's asked for again of a
    // kitty come since (pressedAgain), "startedAskedAgain" for a hosted
    // start, and "cameAgain" or "startedCameAgain" once that viewer comes
    // (viewerCame).
    // A row's Reopen or a hosted start tells it too, why naming the one
    // that held: "hostless", no host serves it and its entry gives no
    // words to wait with; "opening", its viewer was asked for moments ago
    // (heldBack); "unworded", its id is no plain word, so no shell is
    // told it (wordable); "unviewable", started in pi's host under an id
    // it can't view by, or "unviewableHost", a host's name it can't. A
    // start on a quest tells it too: "holderUnlisted", a session holds
    // the quest that no row here is, so none was started (holderGoneTo),
    // or "holderUnplaced" where the decider named no machine it is on.
    // Each is said in the launcher's foot, since a press is never met
    // with nothing.
    signal unhosted(var session, string why)
    // A window Go To opens goes where the session would reopen (goesTo),
    // never on whichever workspace Joel is on. Whether it went: false only
    // where it told why it couldn't (unhosted but for "opening", "stillComing" and
    // "unowned", unjoined, unopened), which its caller says where Joel is, since one asked from
    // a link with the launcher shut was otherwise told to nobody (KP0L6A,
    // 2026-11-24 [00902e94]). A window raised, opened or still coming went.
    // `pressed`, where given, is the press wakeToGo stamped before its wake,
    // kept so one press is one stamp: stamped again here, a wake's refusal
    // opening the launcher read as another press's and opened it twice
    // (#6519's tenth round).
    //
    // It ends in one of three windows, the first that holds (the seam's Go
    // To, modules/agents/contract): the cell's own where one is open on
    // this desk, raised; else the ostiole he used last, where one is open
    // and answers (ostioleTurned), which went as it was asked; else a new
    // ostiole on it, wherever it runs (portalOn), since he asked on
    // 2026-12-14 for "launcher integrations to bring things up in ostiole
    // instead of a new pi window". Only with no Ostiole installed does a
    // cell this desk holds open a window of its own, or one elsewhere its
    // bare join.
    //
    // One this press wakes here to show in an ostiole (`woken`, as
    // wakeToGo says of one with no window to raise) opens nothing by
    // goTo: its wake opens a new ostiole on it once the node says it took
    // the wake (wake), so a wake refused leaves no window. Said false,
    // telling nothing, which wakeToGo answers as woken. Said by the press
    // itself, never kept beside it, so nothing can leave it standing for
    // the next press. One parked here by its holder that a
    // press reaches with no wake of its own, as Deal With It does once its
    // words are in, is not asked of the ostiole used last, which waits for
    // no cell: its new ostiole waits for it (the entry's `--wait`).
    //
    // An ostiole is asked only for a cell the last could open
    // (Ostioles.opensOwn). A press on one they can't is refused as it's
    // made, while what pressed still listens: asked first, it went, and
    // its refusal came once the ostiole had answered, to a thread's line
    // already put away, so the launcher opened over him to say it (a
    // council, 2026-12-14).
    function goTo(session, pressed, woken) {
        root.goneTo = pressed ?? { address: String(session.address ?? ""), at: Date.now() };
        visit(session.address);
        readKittyPid();
        const viewer = session.presence?.hosted ? viewerOf(session.presence) : "";
        if (session.presence?.hosted)
            raisedOwn(viewer);
        if (woken === true)
            return false;
        const napping = session.here !== false && !session.presence?.hosted
            && Viewers.parkedHere(session);
        if (!windowHere(session) && !napping && Ostioles.opensOwn(session, viewer)
            && ostioleTurned(session))
            return true;
        return openedOwn(session);
    }
    // Whether `session` has a window of its own on this desk for Go To to
    // raise: its viewer's where a pi host runs it, else the one it runs in.
    function windowHere(session) {
        if (session.presence?.hosted)
            return (root.listedNow(session.window) && root.drawnHere(session.window))
                || listedNamed(viewerOf(session.presence)) !== undefined;
        return Boolean(session.window) || Boolean(session.kitty);
    }
    // Go To's first and last ends: the cell's own window raised, else a new
    // ostiole on it; or, with no Ostiole installed, its own window opened
    // where this desk holds the cell. A hosted one whose viewer is asked
    // for already, or may yet come, is left to that viewer, said opening,
    // rather than given an ostiole beside it.
    function openedOwn(session, behind) {
        const ostiole = portalRuns().length > 0;
        if (session.presence?.hosted
            && !(root.listedNow(session.window) && root.drawnHere(session.window))) {
            // Its viewer niri lists is raised, never a second
            // (listedNamed); one whose window niri no longer lists is
            // viewed afresh. Each refused is said before any place is
            // worked out, which can name a workspace, in the order a row's
            // Reopen says it: one whose viewer can't be named, rather than
            // raising any window niri lists with no app id, one with no
            // words to view it by, one whose own was refused (disowned),
            // then one held back (heldBack).
            const named = viewerOf(session.presence);
            const listed = listedNamed(named);
            const words = session.attach;
            if (listed && (behind ?? "") !== "") {
                // Listed while an ostiole was asked, his keys gone since.
                goToEnded(`left the viewer of ${session.address} where it is, `
                    + `window ${listed.id}: ${behind}`);
            } else if (listed) {
                Niri.act({ FocusWindow: { id: listed.id } });
            } else if (named === "" || !Array.isArray(words) || words.length === 0) {
                unhosted(session, named === "" ? "unnamed" : "hosted");
                return false;
            } else if (ostiole && !viewerComing(named) && !stillHeld(named)) {
                return portalOn(session, behind);
            } else if (disowned(named, session)) {
                return false;
            } else if (!heldBack(session.address, named, session)) {
                view(session, root.goesTo(session), true);
                // Its own asked for, whose window holds its name is said,
                // so a stray window is seen at the press. One held back is
                // said opening, as its own is. Both went.
                if (heldByAnother(named))
                    unhosted(session, "unowned");
            }
            return true;
        }
        if (!session.window && !session.kitty && (!session.here || (ostiole && session.held)))
            return portalOn(session, behind);
        if (session.window) {
            Niri.act({ FocusWindow: { id: session.window.id } });
        } else if (session.kitty) {
            Niri.spawn(["kitten", "@", "--to", session.kitty.socket, "focus-window",
                "--match", `id:${session.kitty.window}`]);
        } else if (!session.held || !attach(session.held, root.goesTo(session))) {
            unopened(session);
            return false;
        }
        return true;
    }
    // A session here in no window, kitty or holder the shell can reach, as
    // pi run in another terminal is, which Go To can't open: said, never
    // a press that does nothing.
    signal unopened(var session)

    // Where Go To opens a new window of a session, focused, since Joel asked
    // for it: home to its orchestrator's workspace, else beside its kin,
    // else on the screen's empty workspace, as one reopened goes (opensOn).
    // A session held on another machine has no window here for the rule
    // that gathers sessions to find, so one joined where niri opens it
    // stayed on the workspace Joel was on (Joel, 2026-11-15 18:45: "why did
    // this window materialize on my main chrome workspace?"). Null, where
    // niri opens it, only while Joel is on that empty workspace himself.
    function goesTo(session) {
        const presence = session.presence ?? {};
        const word = value => typeof value === "string" ? value : "";
        const one = { id: word(presence.session), address: word(session.address),
            orchestrates: word(presence.orchestrates), title: root.named(presence).title,
            from: "", quest: word(presence.quest), workspace: "",
            orchestratedBy: word(presence.orchestratedBy) };
        const into = root.opensOn(one, null, []);
        return into === null ? null : Object.assign({}, into, { focused: true });
    }

    // Joins a session held on another machine in a new window here, by
    // the words its node gives for it, run as given (Jitsusama/mycelium:
    // `ssh -t -- <machine> mycelium ... attach <id>`), and only once: the
    // node names the window it joins, which Go To then goes to. With no
    // words, as when it isn't held or its machine is out of reach, nothing
    // opens, and the caller is told why, said false. One asked for moments
    // ago is still coming, so a second press went too.
    signal unjoined(var session)
    function joinElsewhere(session) {
        const words = session.attach;
        const joining = `${session.machine}:${session.address}`;
        if (!words || (Array.isArray(words) && words.length === 0)) {
            unjoined(session);
            return false;
        }
        if (Date.now() - (attaching[joining] ?? 0) < attachPatience)
            return true;
        attaching = Object.assign({}, attaching, { [joining]: Date.now() });
        const command = Array.isArray(words) ? words.map(String) : ["zsh", "-lic", String(words)];
        const named = root.inSessions("pi-session",
            root.saysItsEnd(session.address, command), root.goesTo(session));
        root.joined(session, named);
        Report.say(`joined session ${session.address} on ${session.machine}`);
        return true;
    }

    // A join's words as its window runs them: under join-ends.sh, which
    // tells the shell when they end by themselves and badly (joinEnded).
    function saysItsEnd(address, command) {
        return ["sh", joinEnds, String(address)].concat(command);
    }
    // A window here joins `session`, held on another machine: said to the
    // journal, which named no join before, so which windows he had on
    // other machines' sessions couldn't be read back (2026-12-09), and to
    // the agents daemon, which offers it to reopen no longer. The window
    // is only asked for yet, as `named`: where the session was offered for
    // its window shutting, that's kept (joinsComing), so a window that
    // never opens has it offered again (joinUntaken).
    function joined(session, named) {
        const address = String(session.address);
        console.info(`sessions: joined ${Viewers.idSaid(address, wordsShown)} `
            + `on ${Viewers.idSaid(String(session.machine), wordsShown)}`);
        if (offered.some(one => one.way === "shut" && one.session?.address === address))
            joinsComing = joinComing(String(named), address);
        joinSay("joined", address);
    }
    // The sessions offered for their window shutting whose window was
    // asked for again, an address by the app id asked for (joined): the
    // newest `joinsMost`, since a window he closes himself says nothing
    // that would let its own go.
    property var joinsComing: ({})
    readonly property int joinsMost: 32
    function joinComing(named, address) {
        const held = Object.assign({}, joinsComing, { [named]: address });
        for (const old of Object.keys(held).slice(0, -joinsMost))
            delete held[old];
        return held;
    }
    // Whether a join asked as `named` is one of those: by its own name
    // alone, since any program may say one, and `constructor` names
    // something of every plain object (#9073's round).
    function joinIsComing(named) {
        return Object.prototype.hasOwnProperty.call(joinsComing, String(named));
    }
    function joinCome(named) {
        if (!joinIsComing(named))
            return joinsComing;
        const held = Object.assign({}, joinsComing);
        delete held[named];
        return held;
    }
    // Why a join that ended `how` is no window cut under a session, or
    // "" where it is one. Only the codes a way lost ends with count
    // (KP0L6A's reading of mycelium's source, 2026-12-09 [4f23b96a]):
    // 255 is ssh's own, and 69 its pi host gone or out of reach. A join
    // refused ends 1 or 64 and would be refused again, a release back to
    // plain pi ends 3, and Ctrl+C on one waiting to try again 130, each
    // his own doing or nothing a Reopen mends, which a row would only
    // have him clear. And the codes a join ended from outside ends with
    // count: a signal's, 129 to 192 but his own Ctrl+C's 130, and a
    // panic's 101. The attach that joins a room now holds a dropped way
    // itself and tries again for ever, so no join ends 255 by one, and
    // the window that quits by itself is the one whose attach was ended
    // under it: killed on Joel's machine at 07:00 and 07:02 on 9
    // December, two joins ended 143 and 137, their windows shut and
    // nothing was offered (K205V7's run; KP0L6A [6c55d1a0]). A window he
    // closes hangs the script up before it can say any code.
    function joinUncut(how, runsElsewhere) {
        if (how === 0)
            return "it didn't end badly";
        const signalled = how > 128 && how <= 192 && how !== 130;
        if (how !== 255 && how !== 69 && how !== 101 && !signalled)
            return "no way lost ends a join so";
        return runsElsewhere ? "" : "no machine else runs it";
    }
    // The sessions kitty opened no window for a join asked as `named`
    // (untaken): the session was offered for its window shutting until
    // that join was asked, which took it away, so it's offered again
    // rather than lost with nothing to say which it was. Whatever the
    // `cause`, which untaken has held to the ones it knows: a window that
    // comes after all leaves a row one press of Reopen takes away, where
    // a row gone leaves nothing. No window came, so no patience is owed
    // the join asked for: a press on the row offered again joins at once,
    // where it did nothing and said nothing (attachPatience).
    function joinUntaken(named, cause) {
        const address = joinsComing[named];
        joinsComing = joinCome(named);
        const asked = Object.assign({}, attaching);
        for (const joining of Object.keys(asked).filter(one => one.endsWith(`:${address}`)))
            delete asked[joining];
        attaching = asked;
        console.info(`sessions: no window opened to join ${Viewers.idSaid(address, wordsShown)} `
            + `again${cause === "" ? "" : ` (${cause})`}: the agents daemon is asked to offer `
            + "it to reopen again");
        joinSay("join-shut", address);
    }
    // Says of a join to the agents daemon, by its session's address: its
    // window shut under it (`join-shut`) or one joined it (`joined`).
    // One the daemon wasn't there to hear is held, the latest word of
    // each address, and said again as it next says anything: it starts
    // again at each switch, and a cut it never heard of is a window
    // gone with nothing to say which it was. A word it hears lets go any
    // older one held of that address, which said after it would undo it.
    property var joinsUnheard: ({})
    function joinSay(ask, address) {
        reopenKind.ask({ ask: ask, address: address },
            answer => root.joinHeard(ask, address, answer));
    }
    function joinHeard(ask, address, answer) {
        if (answer !== null) {
            if (Object.prototype.hasOwnProperty.call(joinsUnheard, address)) {
                const held = Object.assign({}, joinsUnheard);
                delete held[address];
                joinsUnheard = held;
            }
            return;
        }
        joinsUnheard = Object.assign({}, joinsUnheard, { [address]: ask });
        console.info(`sessions: the agents daemon wasn't there to hear ${ask} of `
            + `${Viewers.idSaid(address, wordsShown)}: said again once it answers`);
    }
    function joinsSayAgain() {
        const held = joinsUnheard;
        if (Object.keys(held).length === 0)
            return;
        joinsUnheard = ({});
        for (const address of Object.keys(held))
            joinSay(held[address], address);
    }
    // A join's words ended by themselves, as join-ends.sh says: `code` how,
    // and `named` its window's app id. Where they ended as a way lost
    // ends them (joinUncut) under a session another machine still runs,
    // with no other window here on it, its window shut under it by no key
    // of Joel's, as when the way to its machine dropped: the agents daemon
    // is told, which offers it in Sessions to Reopen for as long as it
    // runs there (its shut.rs), by the node's own record of it, so this
    // names the address alone. Any program may ask this handler, so the
    // code is held to its shape and the address to one the node says
    // another machine runs a session at, which is all that's passed on;
    // what it can add is a row offering a join Go To already makes, which
    // Forget It takes away. Each is said to the journal, asked or not and
    // why. It answers `unknown` where the join ended as a way lost ends
    // one and no machine else is known to run a session there, as a shell
    // just started knows none before the node has said them: the script
    // tells it once more, where the cut was weighed as nobody's and lost.
    // One Reopen took from the offered whose join then ends any other way
    // stays taken, meant so: a join refused would be refused again, and
    // he saw its window say why.
    function joinEnded(address, code, named) {
        const how = /^[1-9]\d{0,2}$/.test(String(code)) ? Number(code) : 0;
        const said = Viewers.wordsSaid(String(address), wordsShown);
        const at = String(address);
        const session = running.find(one => one.here === false && one.address === at);
        joinsComing = joinCome(String(named));
        const unlike = joinUncut(how, session !== undefined);
        if (unlike !== "") {
            console.info(`sessions: a join of ${said} ended ${how}, offered to reopen no more `
                + `than before: ${unlike}`);
            return session === undefined && joinUncut(how, true) === "" ? "unknown" : "heard";
        }
        const other = session.window ?? null;
        if (other !== null && listedNow(other) && String(other.opened ?? "") !== String(named)) {
            console.info(`sessions: a join of ${said} ended ${how}, and window ${other.id} `
                + "is still on it, so it's offered to reopen no more than before");
            return "heard";
        }
        console.info(`sessions: the window on ${said} shut under it, its join ending ${how}, `
            + `while ${Viewers.idSaid(String(session.machine), wordsShown)} runs it on: `
            + "the agents daemon is asked to offer it to reopen");
        joinSay("join-shut", at);
        return "heard";
    }

    // The words the Portal's entry runs (modules/portal: `portal --hold`), or
    // none where no Portal is installed; read at the press, since entries
    // load after the shell starts. A case gives its own.
    property var portalWords: null
    function portalRuns() {
        return (portalWords ?? DesktopEntries.byId("portal")?.command ?? []).map(String);
    }
    // The portals the boot before this one ended, kept from the shell's
    // first start in a boot until his first press on the Portal: that
    // press opens them again, each where it sat on the cell it showed, in
    // place of a bare one (portalPressed). The shell opens none by its own
    // hand: his words of 2026-12-10 after a restart ("i had to do the
    // reopen all shit") were of sessions, and of windows the shell opened
    // by itself he said on 2026-11-07 "no, i never wanted them automatic".
    // Each opens by the Portal entry's own words, which wait for a node
    // not answering yet and for its cell's session to be back (`portal
    // --hold --wait`), beside the windows a walk still going has placed.
    // Its window is the sessions' kitty's, under the class a press on its
    // cell's Portal finds again (portalNamed), though he typed it in a
    // terminal of his own before. The first takes the keys, as his press
    // opens one. One that showed no cell yet opens on none; one whose kept
    // place isn't a place, or whose cell has a portal open already, is
    // left; and with no Portal installed none is opened, each said to the
    // journal. One the daemon marked closed in the boot's last minutes is
    // opened too, since a boot's end closes a portal before the last keep
    // (arrangement.rs's with_portals). A shell started again before his
    // press forgets them.
    property var portalsDue: []
    // His press on the program `id`'s row among Programs: true where it is
    // the Portal's and the boot before kept portals that are opened now,
    // so the row starts no bare one beside them (the launcher's hook,
    // Applications.qml's startsInstead).
    function portalPressed(id) {
        if (id !== "portal" || portalsDue.length === 0)
            return false;
        return portalsBack(root.reopening?.placed ?? []) > 0;
    }
    // Opens them, giving how many it opened.
    function portalsBack(placed) {
        const due = portalsDue;
        portalsDue = [];
        const runs = portalRuns();
        const beside = root.besideOf(placed);
        let opened = 0;
        for (const kept of due.slice(0, 8)) {
            const cell = typeof kept?.cell === "string" && /^[0-9A-Z]{0,12}$/.test(kept.cell)
                ? kept.cell : null;
            const sat = cell !== null && typeof kept.output === "string"
                && Number.isInteger(kept.workspace) && Number.isInteger(kept.column);
            const named = sat && cell !== "" ? portalNamed(cell) : undefined;
            const into = sat ? root.keptOrKin(null, Reopening.atOf(kept), beside, []) : null;
            const why = runs.length === 0 ? "no Portal is installed"
                : !sat || into === null ? "what was kept of it is no place here"
                : named !== undefined && listedNamed(named) ? "one is open on its cell already"
                : "";
            const on = cell ? `on ${cell}` : "on no cell yet";
            if (why !== "") {
                console.info(`sessions: the portal ${on} isn't opened again, since ${why}`);
                continue;
            }
            root.inSessions("pi-session", runs.concat(cell === "" ? [] : ["--", cell]),
                { workspace: into.workspace, column: into.column, focused: opened === 0 },
                named);
            opened += 1;
            console.info(`sessions: the portal ${on} is opened again at his press, kept at `
                + `${root.keptSaid(kept)}, asked on ${root.spaceSaid(into.workspace)} column `
                + `${into.column ?? "last"}`);
        }
        return opened;
    }
    // The app id a portal opened on `address` goes by, which the portal
    // never sets itself, so its window is found again by the cell it was
    // opened on (U30BT9 [5655b230]); not by its title, which the portal
    // writes and changes as he moves to another cell inside it. It's a
    // session's class, as a join's window is, so every list, mark, key and
    // daemon reads it as kitty's holding a session (NiriRecords.js's
    // isSessionApp, the windows daemon's app_of), where a class of its
    // own would be a program none of them knows. As a join's window, it
    // holds no pi of this machine, which what looks for one under a
    // session's window (jobs-sorter, pi-keys) already meets with a join.
    // Its number is the address, each unit by its code in five digits,
    // as many as the widest takes, so no two addresses write one number,
    // behind a 0 that no number inSessions counts opens with, those
    // being times.
    function portalNamed(address) {
        const coded = String(address).toLowerCase().split("")
            .map(each => String(each.charCodeAt(0)).padStart(5, "0")).join("");
        return `pi-session.0${coded}`;
    }
    // Whether `named` is a portal's window's, as portalNamed writes them
    // and no other: untaken is asked by a handler any program may call.
    function aPortalsName(named) {
        return /^pi-session\.0(\d{5})+$/.test(String(named ?? ""));
    }
    // The address a portal's window was opened on, read back out of its
    // name, in capitals, or "" for a name that is no portal's or whose
    // letters make no address.
    function portalOpenedOn(named) {
        if (!aPortalsName(named))
            return "";
        const coded = String(named).slice("pi-session.0".length);
        const letters = [];
        for (let at = 0; at < coded.length; at += 5)
            letters.push(String.fromCharCode(Number(coded.slice(at, at + 5))));
        return PiSource.capitals(letters.join(""));
    }
    // How long an ask of the one address is waited for (ostiolesAnswer).
    // A window bounds each of its own steps, so this ends only an ask that
    // never would: until it ended, every later Go To on its cell answered
    // as one still being shown and did nothing (a council, 2026-12-14).
    property int ostiolePatience: 20000
    // How often those due an ostiole are looked at by the clock, so one
    // whose pi never says it runs is let go and said (rowsShown): what
    // the node tells moves only when a session does, and such a one
    // moves nothing. Half a minute, since being due costs nothing and a
    // line a little late is all it delays.
    property int rowsSwept: 30000
    // The wait for an ask of the one address, which ends by no answer of
    // its own, as the listing his Reopen Them All asks (ostioleForAll):
    // `ask` is told it lapsed once the patience has passed, answered since
    // or not, and the wait goes.
    Component {
        id: ostioleLapse

        Timer {
            id: lapse

            required property var ask

            running: true
            interval: root.ostiolePatience
            onTriggered: {
                lapse.ask.lapsed();
                lapse.destroy();
            }
        }
    }
    // The desk's windows as Ostioles reads them, each with the cell the
    // launcher opened an ostiole on in it and when it was last used.
    function ostioleWindows() {
        return Object.values(windowsKept).filter(window => root.listedNow(window))
            .map(window => ({ id: window.id, pid: String(window.pid ?? ""),
                opened: String(window.opened ?? ""), on: portalOpenedOn(window.opened),
                order: windowsDaemon.held[window.key]?.order ?? window.order ?? 0 }));
    }
    // The cell a Go To has an ostiole asked to show, "" for none, and the
    // press it is judged by (pressOf's, with what ends it).
    property string ostioleTurning: ""
    property var ostiolePress: null
    // How a Go To's cell is shown in an ostiole: the road a row's Reopen
    // takes (rowShown), so the two can't come to differ, kept as a word a
    // case can stand in for where it lays no address to ask.
    property var ostioleShows: (session, press) => root.rowShown(session, press)
    // Shows the cell of a Go To on `session` in an ostiole, in place of a
    // window opened for it, by the one road anything is shown in one
    // (rowShown): the one already on that cell, else the one he used last,
    // asked at the one address and raised once it says it shows the cell
    // or has begun to; with none to ask, or none that takes it, what Go To
    // opened before (openedOwn). Nothing is raised over him: where his
    // keys moved or were used since the press it is left where it is, or
    // opened without the focus, and the foot says so. Whether it was
    // asked: never with no Ostiole installed, while a press wakes a cell
    // here (waking), whose wake opens an ostiole of its own or a window
    // where it slept, or while the desk lists no window an ostiole could
    // be in, so a press there is answered at once as it was. One asked is
    // still going until that road ends, and a second press on that cell
    // meanwhile asks nothing again: it is the press judged by from then,
    // as a later Go To takes an earlier one's place (goingTo), where his
    // keys were and when; one for another cell since leaves this its own.
    // The road lets the cell go last, after what it opens or raises, so
    // one that threw there would never: a cell asked for longer than the
    // road's two asks can wait is asked afresh (`began`, never renewed),
    // where every later press did nothing until the shell began again.
    function ostioleTurned(session) {
        const address = PiSource.capitals(session.address);
        if (portalRuns().length === 0 || address === "" || root.waking !== ""
            || !ostioleWindows().some(window => window.on !== "" || window.opened === "kitty"))
            return false;
        const going = ostioleTurning === address && ostiolePress !== null
            && Date.now() - ostiolePress.began < 2 * ostiolePatience + goToPatience;
        if (going) {
            Object.assign(ostiolePress, root.pressOf(ostiolePress.act));
            console.info(`sessions: Go To asked nothing more of ${address}: an ostiole is `
                + "still being asked to show it");
            return true;
        }
        const press = root.pressOf("his Go To");
        press.began = press.at;
        press.ended = () => {
            if (root.ostiolePress !== press)
                return;
            root.ostioleTurning = "";
            root.ostiolePress = null;
        };
        ostioleTurning = address;
        ostiolePress = press;
        root.ostioleShows(session, press);
        return true;
    }

    // A Go To on a session with no window here and no ostiole that showed
    // it: the portal on it, in a new window of the sessions' kitty where
    // its join or its own window opened before, since the portal is the
    // one window on a cell he then moves on from (WCJQSG [d769b455], on
    // Joel's "one window, one TUI"), first from the void's line's Ctrl+],
    // then wherever Go To is asked of a cell on another machine, and from
    // 2026-12-14 of one this desk holds too, by its hold or pi's host. A
    // press on one whose portal window niri still lists raises that window,
    // never a second ([13220317]); one asked for is still coming for as
    // long as a viewer's window is waited for (viewPatience), the portal
    // being slower to draw than a join, which reaches its machine first.
    // The window is the one opened on that cell: where he has since moved
    // it to another cell inside, a press on the first still raises it, and
    // one on the other opens a second, which is said to the journal by the
    // cell asked. One on another machine, with no Portal installed, joins
    // as Go To did, and with no words to join by it's refused the same
    // way, by joinElsewhere; one here is joined by the portal from its
    // node's record and needs no words.
    // The address follows a `--`, so one opening with a hyphen is no
    // option to the portal.
    // `behind`, where a wake's answer says why, leaves the focus where it
    // is: the ostiole opens without it, or one listed isn't raised, each
    // said to the journal with the why.
    function portalOn(session, behind) {
        const why = behind ?? "";
        const runs = portalRuns();
        const words = session.attach;
        // With no Ostiole to run, one here opens as Go To opens its own,
        // never a window whose command is the address alone.
        if (session.here && runs.length === 0)
            return openedOwn(session);
        if (!session.here
            && (runs.length === 0 || !words || (Array.isArray(words) && words.length === 0)))
            return joinElsewhere(session);
        const named = portalNamed(session.address);
        const listed = listedNamed(named);
        if (listed && why !== "") {
            goToEnded(`left the ostiole opened on ${session.address} where it is, `
                + `window ${listed.id}: ${why}`);
            return true;
        }
        if (listed) {
            Niri.act({ FocusWindow: { id: listed.id } });
            goToEnded(`raised the ostiole opened on ${session.address}, window ${listed.id}`);
            return true;
        }
        if (Date.now() - (attaching[named] ?? 0) < viewPatience) {
            console.info(`sessions: Go To opened no second ostiole on ${session.address}: `
                + "the one asked for is still coming");
            return true;
        }
        attaching = Object.assign({}, attaching, { [named]: Date.now() });
        const into = root.goesTo(session);
        root.inSessions("pi-session", runs.concat(["--", String(session.address)]),
            why === "" ? into : root.unfocused(into), named);
        goToEnded(`opened an ostiole on ${session.address}, `
            + (session.here ? "held here"
                : `on ${Viewers.idSaid(String(session.machine ?? ""), wordsShown)}`)
            + (why === "" ? "" : `, left where it opened: ${why}`));
        return true;
    }
    // Where his keys are, for a guard on the focus: the window they
    // were in (Niri.current, which a layer taking the keys leaves as it
    // was), whether a layer has them over it, which niri says as no
    // window focused, and how many layers of the shell's own have taken
    // them so far (layerTook).
    function keysAt() {
        return { window: Niri.current, layers: layersTaken,
            layered: Niri.focused === null && Niri.current !== null };
    }
    // Whether his keys went elsewhere since `from`: to another window,
    // or into a layer taken since that is up still, as the launcher or
    // the talk line he types in, or a question that came up over him,
    // which the shell's own takes say
    // wherever he was and niri says of any other over a window. A layer
    // that had them and gave them back, one up since before the press,
    // or one of the shell's that came and went since, took them nowhere,
    // whatever other stays up: a second press through the launcher still
    // brings its window forward.
    function keysWent(from) {
        const now = keysAt();
        return now.window !== from.window || layersUp.some(one => one.take > from.layers)
            || (now.layered && !from.layered);
    }
    // `into` with the focus left where it is; with no place, the
    // workspace he is on, since niri opens a window it is told no place
    // for with the focus.
    function unfocused(into) {
        const on = into ?? (Niri.workspace() ? { workspace: Niri.workspace().id, column: null }
            : null);
        return on === null ? null : Object.assign({}, on, { focused: false });
    }

    // A portal's window, listed, is coming no longer, so one he closes
    // opens again at his next press rather than reading as still coming
    // for what is left of viewPatience.
    function portalCame(window) {
        const named = String(window?.opened ?? "");
        if (aPortalsName(named) && drawnHere(window))
            portalSettled(named);
        // The ostiole opened for those his Reopen Them All reopens opens
        // in a terminal of its own under the terminal's name, so the first
        // window of that name niri didn't list as it was opened is taken
        // for it. A terminal of his own opened in the moment after is
        // taken for it instead, and a press inside the wait then raises
        // that one. Only inside the wait for it, the stretch a press
        // would raise it in: taken whenever it came, a terminal he opened
        // an hour after an ostiole that never showed was written down as
        // that ostiole's window, and the press after then left unsaid
        // that its window never came (a council, 2026-12-15).
        const coming = ostioleComing;
        if (coming?.opened === true && coming.came === null && named === "kitty"
            && Date.now() - coming.at < viewPatience
            && !coming.had.includes(String(window.id))) {
            ostioleComing = Object.assign({}, coming, { came: window.id });
            ostioleTook = window.id;
            root.ostioleSaid(`took window ${window.id} for the ostiole opened`, "");
        }
    }
    // Nor is one the script says no kitty took (untaken), asked for no
    // later than the script began: his next press asks afresh, as a
    // viewer's does, rather than going nowhere for the rest of the wait.
    // One whose kitty only didn't answer (`why`, "unanswered") may yet
    // open its window, as a viewer's may, so it stays coming for the wait:
    // let go, a press would open a second beside the one on its way. The
    // press is told nothing either way, as a join no kitty took tells
    // none; the journal says which it was.
    function portalUntaken(named, asked, why) {
        if (attaching[named] === undefined || attaching[named] > Number(asked))
            return;
        if (why === "unanswered") {
            console.info(`sessions: the sessions kitty didn't answer for the portal asked for as `
                + `${named}; its window may yet come, so it's still coming`);
            return;
        }
        console.info(`sessions: no sessions kitty took the portal asked for as ${named}, `
            + "so a press asks for it afresh");
        portalSettled(named);
    }
    function portalSettled(named) {
        if (attaching[named] === undefined)
            return;
        const still = Object.assign({}, attaching);
        delete still[named];
        attaching = still;
    }

    // Whether `session` is in front of him: the window with his keys
    // shows it (windowShows), and nothing of the shell's stands over
    // that window. While a layer of the shell's holds his keys
    // (keysLayer), or his screen is locked, no window shows a session
    // to him, whichever is beneath: he is in the layer, or away, and
    // not reading the cell. niri goes on naming the window beneath as
    // the one his keys were in, so asked of that window alone a
    // session with a window of its own was spared the bell under the
    // open launcher, where a portal's cell rang, its portal taking its
    // file away as kitty lost the keys (his laptop, 2026-12-18, read
    // from the journal: the bell's line said window 184 had the keys
    // while the portal's own said it had none for twenty seconds); and
    // behind the lock such a session's ask left no notice for his
    // return, where a cell's did (DM2UB0's rulings, 2026-12-18: a look
    // silences a bell only for what is in front of him). What rings,
    // what an answer of his come back rings for and what notice is let
    // go all ask this.
    function focusShows(session, cell) {
        return !behindTheLock && keysLayer === "" && windowShows(session, cell);
    }
    // Whether the window with the keys, or the one they were in as a
    // layer took them, shows `session`: its own window,
    // or a portal showing its cell, `cell` being what focusCell read for
    // this pass. Asked with none, for one session alone, it reads the
    // cell itself, two files on the shell's own thread: a pass over the
    // sessions reads focusCell once and hands it to each, so all are
    // answered from one moment. It's asked at the
    // moment of a want and never bound: nothing tells the engine the
    // file or the portal changed, so a held answer would go stale as he
    // moves. A cell he watches through the portal had no window here,
    // so what asks «is he looking at it» answered no for every room's
    // session and yes for a session of this machine in the same state
    // (Joel, 2026-12-10: "cloud machines and non cloud machines need to
    // be treated the same"). Asked by itself only for where he has
    // been, which a layer over the window doesn't undo (StartsLeft's
    // seen); whether he is shown a session now is focusShows'.
    function windowShows(session, cell) {
        if (session.window && String(session.window.id) === String(Niri.current))
            return true;
        const address = PiSource.capitals(String(session.address ?? ""));
        return address !== "" && (cell ?? focusCell()) === address;
    }
    // The window niri says has the keys, as niri lists it, or else as the
    // windows daemon's records have it; none for none.
    function focusedWindow() {
        const current = String(Niri.current);
        return Niri.windows[current]
            ?? Object.values(windowsKept).find(window => String(window.id) === current);
    }
    // The file the portal in `window` says its cell in, by name, or ""
    // for a window no portal's file is read for. One the launcher opened
    // is known by the address in its name (portalNamed), in the capitals
    // every address is minted in, as the portal was given it. Any other
    // is known by the pid of the kitty drawing it, where he typed `portal`
    // in a terminal of his own, as every join of his on 2026-12-10 began.
    // The shell knows no program by a pid, so that name is given for any
    // window whose pid niri says, a browser's among them, where it reads
    // nothing: held to the app id kitty opens under, a kitty he starts
    // under a class of his own would ring for the cell it shows. Never
    // the sessions' kitty's, whose one pid draws every window the
    // launcher opens, each portal among them writing over that name, nor
    // a window opened under a session's class while that kitty's pid
    // isn't known, nor one whose pid niri doesn't say. While that pid
    // isn't known no window is read as one the launcher opened, since
    // any program can name a window as a portal's and drawnHere then
    // takes every window for the sessions' kitty's: a bell for a cell he
    // looks at, until the pid is read, rather than one spared wrongly.
    // `kitty` is that pid as its asker takes it, "" for unknown.
    function portalFile(window, kitty) {
        const named = String(window?.opened ?? "");
        const pid = String(window?.pid ?? "");
        if (aPortalsName(named) && kitty !== "" && pid === kitty)
            return portalOpenedOn(named);
        const ours = named.startsWith("pi-") || pid === kitty;
        return ours || !SessionWindows.aPid(pid) ? "" : `kitty-${pid}`;
    }
    // The cell the portal in the window with the keys shows now, in
    // capitals, or "" where that window holds no portal the shell can
    // tell of. What this asks of the portal, which its writer is held to
    // (modules/portal, agreed with its owner 2026-12-10, in no tree
    // yet): it keeps its file only while its terminal has the keys, and
    // writes it again as he moves from cell to cell inside, so a tab
    // beside the portal's, or a window held open after its join ended,
    // shows none; and it writes before it first draws, so a window with
    // no line shows none, one the launcher opened included. Its line is
    // believed only whole, and only while the pid it names is a program
    // the kernel names a portal: a portal killed before it took its file
    // away names a pid another program is given in time, as a
    // recording's does (Recorder.qml), and a line naming any pid that
    // runs would be believed for good. The name is one any program can
    // give itself, so it says a portal likely still runs and not that
    // this one wrote the line: a pid handed on is believed again only of
    // a program wearing the name. Read as it's asked, a small file and a
    // line of /proc, once for a pass over the sessions and never
    // watched: a watch on a folder of files that come and go would run
    // for every move he makes. Asked while the sessions' terminal's pid
    // isn't known, it reads that pid's file for this ask alone and takes
    // none as the one windows are judged by (kittyPidNow): an ask comes
    // from inside a pass over the sessions, where a pid taken would make
    // `running` and `stopped` again under the pass. A window opened as a
    // portal's while the file still says none is said unread.
    readonly property string portalProgram: "portal"
    // What the last ask read, for the line a bell that rings says under
    // its own (SessionWindows' keysSaid): on 2026-12-11 a room's want rang
    // with his portal on its cell, every part of this road reading right
    // after, and nothing kept said which window had the keys or what its
    // file read then. The app id that window opened under is kept beside
    // its number (`app`), so the line names a window that isn't kitty's
    // for what it is and never says the file read for it is its portal's.
    // Whether his screen was locked then (`locked`) and which layer of
    // the shell's held his keys (`layer`) are kept too, so the line
    // says the lock had the screen, or the layer the keys, over that
    // window, in place of saying the window had them.
    // Its fields are written over, never the object, so an ask inside a
    // pass makes nothing again.
    readonly property var focusSaw: ({ focused: "", window: null, app: "", name: "", unread: "",
        said: false, cell: "", doubt: "", locked: false, layer: "" })
    function focusCell() {
        const window = focusedWindow();
        const kitty = sessionsKittyPid !== "" || window === undefined
            ? sessionsKittyPid : kittyPidNow();
        const name = portalFile(window, kitty);
        const named = String(window?.opened ?? "");
        Object.assign(focusSaw, { focused: Number.isInteger(Niri.current)
            ? String(Niri.current) : "", window: window === undefined ? null : Number(window.id),
            app: named, name, unread: name !== "" ? "" : SessionWindows.unread(aPortalsName(named),
                named.startsWith("pi-"), String(window?.pid ?? ""), kitty),
            said: false, cell: "", doubt: "", locked: behindTheLock, layer: keysLayer });
        if (name === "") {
            if (kitty === "" && aPortalsName(String(window?.opened ?? "")))
                portalUnread(window);
            return "";
        }
        const text = readNow(`${Quickshell.env("XDG_RUNTIME_DIR")}/portal/shows/${name}`);
        const said = SessionWindows.shown(text);
        const comm = said === null ? "" : readNow(`/proc/${said.pid}/comm`);
        const portals = comm === `${portalProgram}\n`;
        const cell = portals ? PiSource.capitals(said.cell) : "";
        const doubt = cell === "" && text !== ""
            ? SessionWindows.disbelieved(said, comm, portals) : null;
        if (doubt !== null)
            portalTold(name, doubt);
        else if (portalToldFor[name] !== undefined)
            portalToldFor[name] = SessionWindows.believed(portalToldFor[name]);
        Object.assign(focusSaw, { said: text !== "", cell, doubt: doubt?.kind ?? "" });
        return cell;
    }
    // Says that a portal's file wasn't believed, and why: he hears only
    // a bell for a cell on his screen, and a portal laid out under
    // another name, or writing another line, would else leave no word
    // of why. Each kind of reason is said once for a file until it is
    // next read believed or empty, as a portal leaves it whenever its
    // terminal lacks the keys, so a fault that comes back is said again;
    // and a file is given eight lines at most while the shell runs
    // (SessionWindows' told). The line's own words are never said,
    // being any program's.
    readonly property var portalToldFor: ({})
    function portalTold(name, reason) {
        const next = SessionWindows.told(portalToldFor[name], reason.kind);
        portalToldFor[name] = next.kept;
        if (next.says !== null)
            console.info(`sessions: the portal's file ${name} ${reason.why}, so its window `
                + `shows no cell${next.says}`);
    }
    // Says once while the shell runs that a window opened as a portal's
    // was read for no cell for want of the sessions' terminal's pid, by
    // niri's number for the window: its name is its program's to choose,
    // so nothing of it is said or kept.
    property bool portalUnreadSaid: false
    function portalUnread(window) {
        if (portalUnreadSaid)
            return;
        portalUnreadSaid = true;
        console.info(`sessions: window ${Number(window.id)}, opened as a portal's, is read for no `
            + "cell, the sessions' terminal's pid not being known");
    }
    // A file's words as they stand at the ask, or "" for none.
    function readNow(path) {
        const file = hostListing.createObject(root, { path }) as FileView;
        const text = file.text();
        file.destroy();
        return text;
    }

    // Views a hosted session in a new window of the sessions' kitty, by its
    // node's words, once until niri lists its window, as `attach` does;
    // `into` a place kept for it (viewKept, reopenViewer), which opens
    // without the focus, or, for Go To, where goesTo says, focused, since
    // Joel asked for it. Said true once it is asked for. `pressed` for a
    // press of Joel's, which is told if no kitty takes it (untaken); one
    // the shell asked for by itself tells no one.
    function view(session, into, pressed) {
        const words = session.attach;
        const named = viewerOf(session.presence);
        if (!Array.isArray(words) || words.length === 0 || named === "") {
            unhosted(session, named === "" ? "unnamed" : "hosted");
            return false;
        }
        const title = Viewers.viewerTitle(session.presence?.title, session.title,
            session.presence?.cwd);
        const asked = viewWith(words.map(String), named, into, title,
            pressed === true ? session : null);
        if (asked)
            Report.say(`viewing hosted session ${session.address}`);
        return asked;
    }
    // Opens a viewer, `named`, running `words` in a window titled `title`
    // from its first moment, `into` a place or where niri opens one; or
    // nothing, said false, while one asked of it is still opening: until
    // niri lists its window (viewerCame), or for viewPatience, as long as
    // the walk waits for a window, since the sessions' kitty may be
    // starting again after a crash. Within attachPatience alone, a second
    // would open beside a viewer slow to come. Nor while one is open
    // already (openNamed), which a served session's record may not say
    // yet.
    // `said`, the session or row a press asked for, is told if no kitty
    // takes it (untaken). Nor while its own came and was refused, by any
    // asker (refusedOwn), as each ask would open another window of the
    // same session beside it.
    readonly property int viewPatience: 30000
    // How long opens-in-sessions.sh can still answer for an ask: up to 20 s
    // for a kitty starting again, kitten's 60 s, then its 5 s telling the
    // shell, so a refused window the walk's viewer brings within it is
    // taken for that ask's own (heardWindow).
    readonly property int answerPatience: 90000
    function viewWith(words, named, into, title, said) {
        if (root.openNamed(named) || viewerComing(named))
            return false;
        // Nor while the kitty that didn't answer for it may yet draw it
        // (stillHeld), whoever asks: Reopen Them All, viewKept or a wake
        // would have it draw a second beside it, and its press lose the
        // late tell, as heldBack keeps a press from doing.
        if (stillHeld(named)) {
            console.info(`sessions: ${named} not asked for again, as the kitty that didn't `
                + "answer for it may yet draw it");
            return false;
        }
        if (refusedOwn(named)) {
            console.info(`sessions: ${named} not asked for again, its own refused`);
            return false;
        }
        attaching = Object.assign({}, attaching, { [named]: Date.now() });
        pressedFor = Object.assign({}, pressedFor, { [named]: said ?? null });
        listedAtAsk = Object.assign({}, listedAtAsk,
            { [named]: listedAs(named).map(window => String(window.id)) });
        forgetRefusal(named);
        // An ask afresh is no longer the one viewKept let a place go for,
        // so its give-up keeps none again; viewKept marks its own after.
        // Nor is it a re-ask, whose time pressedAgain sets after, nor one
        // the kitty didn't answer, its press told the window may yet come.
        if (named in keptAsks) {
            const asks = Object.assign({}, keptAsks);
            delete asks[named];
            keptAsks = asks;
        }
        forgetAskedAgain(named);
        forgetStill(named);
        root.inSessions("pi-hosted", viewing(Viewers.titled(title, words)), into ?? null, named);
        return true;
    }
    // A viewer's window niri lists is no longer opening, so the next ask
    // of it, once it has closed, opens one (viewWith); while it's open,
    // openNamed finds it.
    // A place kept for a waiting viewer is let go as it comes, whichever
    // press asked for it: kept, viewKept would open another by itself once
    // Joel closes this one. Not as it's asked for, as letGoWaitedFor
    // isn't: one never come would leave nothing to open it.
    function viewerCame(window) {
        const named = window?.opened ?? "";
        if (!named.startsWith("pi-hosted.") || !drawnHere(window))
            return;
        const waited = Object.keys(keptPlaces).filter(id => keptPlaces[id]?.named === named
            && keptPlaces[id]?.waiting !== undefined);
        if (waited.length > 0) {
            const kept = Object.assign({}, keptPlaces);
            for (const id of waited)
                delete kept[id];
            keepPlaces(kept);
            console.info(`sessions: ${waited.join(", ")}'s kept place let go, its viewer come`);
        }
        // The window refused itself, seen as the kitty's once its pid is
        // read again, was its own after all, no other having come. Only a
        // press while the script may still answer for the ask is told, as
        // disowned takes one: one long past would meet Joel's next open of
        // the launcher, whatever he opens it for (tellOnOpen).
        const told = disownedSaid[named];
        const same = refusedAsks[named] === String(window.id);
        const recent = Date.now() - (refusedAt[named] ?? 0) < answerPatience;
        // A press told its viewer was asked for again is told it came, so
        // the launcher, shut meanwhile, doesn't open on those words about a
        // viewer already up; within the script's answer only, as above.
        const again = pressedFor[named] ?? null;
        const againRecent = Date.now() - (askedAgainAt[named] ?? 0) < answerPatience;
        // A press told its window may yet come, as the kitty didn't answer,
        // is told it came, for the same reason, within comingPatience.
        // None was told where no press held the ask.
        const still = stillSaid[named] ?? null;
        const stillRecent = (still?.said ?? null) !== null
            && Date.now() - still.at < comingPatience;
        forgetAsk(named);
        if (told && recent)
            unhosted(told, same && told.startedInHost ? "startedOwnAfterAll"
                : same ? "ownAfterAll" : told.startedInHost ? "startedCameAfter" : "cameAfter");
        else if (again !== null && againRecent)
            unhosted(again, again.startedInHost ? "startedCameAgain" : "cameAgain");
        else if (stillRecent)
            unhosted(still.said, still.said.startedInHost ? "startedCameAfterAll"
                : "cameAfterAll");
    }
    // A press of a viewer whose window came refused and is listed now as
    // the kitty's, its pid read again as each press reads it, is its own
    // come (viewerCame): the press told disowned is told so now, as the
    // window is raised, rather than whenever niri next says it changed.
    // The focus that press took is let go, as the press raising it focuses
    // it: kept, a retitle would take Joel back to it (focusOpened).
    function raisedOwn(named) {
        const listed = named in disownedSaid ? listedNamed(named) : undefined;
        if (!listed)
            return;
        if (goingTo?.app === named)
            goingTo = null;
        viewerCame(listed);
    }
    // A viewer no longer asked for, come or given up on, and what its
    // press and any refused window said of it.
    function forgetAsk(named) {
        forgetRefusal(named);
        if (named in keptAsks) {
            const asks = Object.assign({}, keptAsks);
            delete asks[named];
            keptAsks = asks;
        }
        if (named in pressedFor) {
            const pressed = Object.assign({}, pressedFor);
            delete pressed[named];
            pressedFor = pressed;
        }
        forgetAskedAgain(named);
        forgetStill(named);
        if (named in listedAtAsk) {
            const listed = Object.assign({}, listedAtAsk);
            delete listed[named];
            listedAtAsk = listed;
        }
        if (attaching[named] === undefined)
            return;
        const still = Object.assign({}, attaching);
        delete still[named];
        attaching = still;
    }
    // The session or row each viewer asked for by a press was asked for,
    // by its app id, so a give-up is said to it (untaken).
    property var pressedFor: ({})
    // When each viewer was asked for again for a press told so, in ms, by
    // its app id, not by the press: whoever holds the ask then is told the
    // viewer came, while the script could still answer for it (viewerCame).
    // An ask afresh ends it (viewWith); a re-ask whose window came refused
    // lets its press go (heardWindow), leaving none to tell.
    property var askedAgainAt: ({})
    function forgetAskedAgain(named) {
        if (!(named in askedAgainAt))
            return;
        const again = Object.assign({}, askedAgainAt);
        delete again[named];
        askedAgainAt = again;
    }
    // The press told each viewer's window may yet come (untaken), or told
    // disowned of a refusal so kept (refusedUntaken), by its app id, and
    // when, in ms, told it came if it does (viewerCame) within
    // comingPatience: a kitty that didn't answer may draw it any time it
    // can, and the launcher, shut meanwhile, keeps the words it was told
    // until it opens (tellOnOpen). The 15 minutes an asked place keeps
    // (Viewers.js) bound it, past which a window coming is told nothing.
    // An ask afresh ends it (viewWith), its press holding the ask, and so
    // does another kitty starting (kittyStarted), which can't draw what
    // the one before was asked: under is that one's pid. One no press held,
    // as the walk's, viewKept's or a wake's, is kept with said null, so a
    // press soon after is held as well (stillHeld).
    // Its time is the give-up's, which a held press leaves as it was
    // (heldBack), or each press would hold the viewer anew.
    // Cases shorten comingPatience to see one too late.
    property var stillSaid: ({})
    property int comingPatience: 900000
    function forgetStill(named) {
        if (!(named in stillSaid))
            return;
        const still = Object.assign({}, stillSaid);
        delete still[named];
        stillSaid = still;
    }
    // The ids of the windows niri listed under each viewer's app id as it
    // was asked for: none of them is the one that came for it, however it
    // changes while the ask stands (heardWindow).
    property var listedAtAsk: ({})
    // Whether the window that came for viewer `named` was refused, as a
    // pid read wrong refuses its own, and is still listed: asked again,
    // each ask would open another window of the same session. Once it
    // closes, a stray listed before the ask is no reason to ask none, so
    // Go To opens its own beside it, saying unowned. One kept as the
    // kitty didn't answer (refusedUntaken) holds only within
    // answerPatience of that give-up, as a press it holds opens nothing,
    // as long as one held by that kitty asks none (stillHeld): past it, a
    // stray listed for good would hold the viewer unopened.
    function refusedOwn(named) {
        const kept = refusalKeptAt[named];
        if (kept !== undefined && Date.now() - kept >= answerPatience)
            return false;
        return named in refusedAsks && listedAs(named)
            .some(window => String(window.id) === refusedAsks[named] && !drawnHere(window));
    }
    // A press of a viewer refusedOwn holds is said "disowned", opening
    // none, since a press is never met with nothing; a start's, as
    // started first (viewStarted).
    function disowned(named, said) {
        if (!refusedOwn(named))
            return false;
        // Read ahead of the telling, which opens the launcher to say it:
        // that launcher is taken since the press, not there at it.
        const from = root.keysAt();
        unhosted(said, said?.startedInHost ? "startedDisowned" : "disowned");
        // While the script may still answer for the ask whose window came
        // refused, its own may yet come after a stray: this press takes the
        // focus it would take and is told if it comes (disownedSaid), said
        // in the journal, as it takes the place of any Go To still opening.
        if (Date.now() - (refusedAt[named] ?? 0) < answerPatience) {
            console.info(`sessions: a press of ${named} waits on the refused ask's own window, `
                + "taking the focus");
            goingTo = { app: named, at: Date.now(), from };
            disownedSaid = Object.assign({}, disownedSaid, { [named]: said });
            // Where the kitty didn't answer for it, the press is the one held
            // too, as heldBack's is, so a kitty started since or the window
            // come late tells it rather than the press before or none.
            if (named in stillSaid)
                stillSaid = Object.assign({}, stillSaid,
                    { [named]: Object.assign({}, stillSaid[named], { said }) });
        }
        return true;
    }
    // The press last told disowned of each viewer while its own could still
    // come, by app id, told once it does (viewerCame), as the foot would
    // otherwise keep saying the session isn't viewed.
    property var disownedSaid: ({})
    // Each viewer whose window came while it was asked for and was
    // refused (heardWindow), by its app id, to that window's niri id, so
    // Go To asks for it no more while that window stays.
    property var refusedAsks: ({})
    // When each ask refusedAsks holds was made, in ms, so the script's
    // give-up of that ask still reaches it (refusedUntaken).
    property var refusedAt: ({})
    // When each refusal was kept past an unanswered give-up, in ms, by its
    // app id, bounding it (refusedOwn).
    property var refusalKeptAt: ({})
    function forgetRefusal(named) {
        if (named in refusalKeptAt) {
            const kept = Object.assign({}, refusalKeptAt);
            delete kept[named];
            refusalKeptAt = kept;
        }
        if (named in disownedSaid) {
            const told = Object.assign({}, disownedSaid);
            delete told[named];
            disownedSaid = told;
        }
        if (!(named in refusedAsks) && !(named in refusedAt))
            return;
        const refused = Object.assign({}, refusedAsks);
        delete refused[named];
        refusedAsks = refused;
        const at = Object.assign({}, refusedAt);
        delete at[named];
        refusedAt = at;
    }
    // The ask whose window came refused, given up on by the script as no
    // kitty took it: that window was another program's, not its own drawn
    // by a pid read wrong, which the script would have opened, so the
    // refusal goes and a press asks afresh, opening its own beside it (Go
    // To says unowned), rather than none while it stays. A kitty that only
    // didn't answer in time (`cause`, "unanswered") may yet draw its own,
    // which is taken as come, and may have drawn the refused one under a
    // pid read wrong, so its refusal stays, within answerPatience: only
    // one refused or with no kitty to ask, or a give-up that says no
    // cause, ends it sooner.
    // Only a give-up timed within answerPatience of the ask is that ask's,
    // as the script's always is, so a time outside it, as a stale or
    // malformed call gives, ends none (untaken says what one meant can).
    // The press last told disowned is told no kitty took it, and the focus
    // it took is let go, as nothing it asked for comes: kept, it would
    // carry Joel to a viewer viewKept opens by itself.
    function refusedUntaken(named, asked, cause) {
        if (!(named in refusedAsks) || !(refusedAt[named] <= asked)
            || asked - refusedAt[named] >= answerPatience)
            return;
        if (cause === "unanswered") {
            // Heard again for the same refusal, as no script sends but any
            // caller can, the first give-up's time stands, so its hold ends
            // answerPatience after it (refusedOwn, stillHeld).
            if (named in refusalKeptAt) {
                console.info(`sessions: ${named}'s give-up heard again for the same refusal, `
                    + "taken once");
                return;
            }
            console.info(`sessions: the sessions kitty didn't answer for ${named}, so window `
                + `${refusedAsks[named]}, come refused, may yet be its own`);
            // Kept within answerPatience only (refusedOwn), while the press
            // told disowned is told its own came within comingPatience
            // (viewerCame), as one drawn late comes past answerPatience, the
            // give-up itself a minute after the ask. It's held as untaken's
            // give-up is (stillHeld), a press told disowned or none, since
            // the refusal holds only while its stray is listed: once that
            // closes, a press would ask the quiet kitty again.
            refusalKeptAt = Object.assign({}, refusalKeptAt, { [named]: Date.now() });
            const told = disownedSaid[named] ?? null;
            readKittyPid();
            stillSaid = Object.assign({}, stillSaid,
                { [named]: { said: told, at: Date.now(), under: sessionsKittyPid } });
            // A place viewKept let go for the ask is kept again under the
            // pid asked, as for any give-up, so a kitty come since asks for
            // it once the refused window closes (viewKept keeps it while
            // that window stays); left in keptAsks, it would be lost.
            const back = keptAsks[named];
            if (back !== undefined) {
                const asks = Object.assign({}, keptAsks);
                delete asks[named];
                keptAsks = asks;
                keepAgain(back, named, cause);
            }
            return;
        }
        // The cause is journalled before keepAgain's own lines, and what
        // came of it after, as keepAgain decides it.
        console.info(`sessions: no sessions kitty took ${named}, so window `
            + `${refusedAsks[named]}, come refused, was another program's`);
        const told = disownedSaid[named] ?? null;
        const back = keptAsks[named];
        const going = goingTo?.app === named ? goingTo : null;
        forgetAsk(named);
        if (going !== null)
            goingTo = null;
        const again = keepAgain(back, named, cause);
        console.info(`sessions: ${named} `
            + (again ? "is asked for again of the kitty come since"
                : "is asked afresh by the next press")
            + (told !== null ? "; its press is told" : ""));
        if (again)
            pressedAgain(named, told, going);
        else if (told !== null)
            unhosted(told, told.startedInHost ? "startedUntaken" : "untaken");
    }
    // A press whose viewer keepAgain asked for again, of a kitty come
    // since, takes the new ask over, focus and all, as heldBack would:
    // told it was asked for again, as its viewer is on its way, rather
    // than that the ask is over, or opening, whose words say it wasn't
    // asked again. Its focus keeps the patience it had (focusOpened).
    function pressedAgain(named, said, going) {
        if (said === null)
            return;
        pressedFor = Object.assign({}, pressedFor, { [named]: said });
        askedAgainAt = Object.assign({}, askedAgainAt, { [named]: Date.now() });
        if (going !== null)
            goingTo = going;
        unhosted(said, said.startedInHost ? "startedAskedAgain" : "askedAgain");
    }
    // A window no sessions kitty took, as opens-in-sessions.sh says when
    // it gives up, by the app id it was asked under: no longer opening,
    // so the next press asks for it again rather than saying it's opening
    // for as long as viewPatience, while nothing comes. Only an ask made
    // no later than the script started (`asked`, its ms) is the one it
    // gave up on: a press since, whose window may yet come, stays coming,
    // so the next press opens no second viewer beside it. One whose window
    // came refused, no longer opening, has its refusal ended so
    // (refusedUntaken).
    // Any program of Joel's can call it, so only a viewer's app id and a
    // time in ms are taken, and a cause only as one it knows, which stops a
    // malformed ask, not one meant: the time orders the script's own give-ups against
    // newer presses, and ends a refusal only within answerPatience of its
    // ask. A call meant can so end or keep a refusal, let a press's focus
    // go, keep a place again, have a viewer's asks within answerPatience
    // ask nothing (stillHeld) and have the foot say untaken, may yet come,
    // or asked again where a kitty has come since, none past a boundary:
    // any program of his could start a viewer, or reach the kitty's
    // socket, itself anyway.
    // The press that asked, which saw no window, is told "untaken", and the
    // focus it took is let go, as for a refusal ended (refusedUntaken).
    // Where the kitty asked only didn't answer in kitten's minute
    // (`cause`, "unanswered"), it's told its window may yet come
    // (stillComing), as kitten's cancel does nothing, though it's no
    // longer taken as opening, the shell's own wait long over; one
    // refused or with no kitty to ask ("refused", "none"), or from a
    // script that says no cause, is untaken. A cause it doesn't know, as
    // a later script's may be, is taken as none given, said so, so the
    // ask still ends rather than staying opening for viewPatience.
    // A give-up heard with its cause and then again without, as the
    // script's fallback sends when qs loses the shell's answer to the
    // first (ipc-replies-whole.patch), is taken once: the second would end
    // a refusal the first kept. A portal's is heard the same way and is
    // coming no longer, unless its kitty only didn't answer
    // (portalUntaken). One naming neither, as viewerNamed and portalNamed
    // name them, is no ask of the shell's, so it's let be, its words
    // unsaid.
    function untaken(named, asked, cause) {
        const given = cause === undefined ? "" : String(cause);
        const portal = aPortalsName(named);
        const why = ["", "none", "refused", "unanswered"].includes(given) ? given : "";
        // A join's window that never opened: offered again, where it was,
        // its cause said only where it's one of those known.
        if (joinIsComing(named)) {
            joinUntaken(named, why);
            return;
        }
        if ((!portal && !Viewers.aViewersName(named)) || !/^\d+$/.test(String(asked)))
            return;
        if (why !== given)
            console.info(SessionLines.causeUnknown(named, given, wordsShown));
        if (given === "" && causedAsks[named]?.asked === String(asked)) {
            console.info(SessionLines.causeHeardAgain(named, wordsShown));
            return;
        }
        if (given !== "")
            causedAsks = causedKept(named, String(asked));
        if (portal) {
            portalUntaken(named, asked, why);
            return;
        }
        if (attaching[named] === undefined) {
            refusedUntaken(named, Number(asked), why);
            return;
        }
        if (attaching[named] > Number(asked))
            return;
        // The give-up is journalled before keepAgain's own lines, and what
        // came of it after, as refusedUntaken does.
        const unanswered = why === "unanswered";
        console.info(unanswered
            ? `sessions: the sessions kitty didn't answer for ${named}; its window may yet come`
            : `sessions: no sessions kitty took ${named}`);
        const said = pressedFor[named] ?? null;
        const back = keptAsks[named];
        const going = goingTo?.app === named ? goingTo : null;
        forgetAsk(named);
        if (going !== null)
            goingTo = null;
        const again = keepAgain(back, named, why);
        console.info(`sessions: ${named} `
            + (again ? "is asked for again of the kitty come since"
                : "is no longer taken as opening, and a press asks for it afresh")
            + (said !== null ? "; its press is told" : ""));
        if (again)
            pressedAgain(named, said, going);
        else if (unanswered) {
            if (said !== null)
                unhosted(said, said.startedInHost ? "startedStillComing" : "stillComing");
            // Held under the kitty up as the give-up is heard, its pid read
            // now, as the shell may have missed its word it started: under
            // the one before, a press would ask the quiet one again.
            readKittyPid();
            stillSaid = Object.assign({}, stillSaid,
                { [named]: { said, at: Date.now(), under: sessionsKittyPid } });
        }
        else if (said !== null)
            unhosted(said, said.startedInHost ? "startedUntaken" : "untaken");
        waitedOnNoMore(named, unanswered ? "the sessions kitty didn't answer for it"
            : "no sessions kitty took it");
    }
    // The time of the give-up last heard with a cause, by each viewer's app
    // id, with when it was heard, so its repeat without one is taken once
    // (untaken).
    property var causedAsks: ({})
    // causedAsks with viewer `named`'s give-up of `asked` heard now, and
    // only those heard within answerPatience: the repeat comes within the
    // script's 5 s cut, and a caller naming endless viewers grows nothing.
    function causedKept(named, asked) {
        const now = Date.now();
        const kept = { [named]: { asked, at: now } };
        for (const other of Object.keys(causedAsks)) {
            if (other !== named && now - causedAsks[other].at < answerPatience)
                kept[other] = causedAsks[other];
        }
        return kept;
    }
    // Reopen Them All's walk waits on viewer `named` no more once its
    // window came refused (heardWindow) or no kitty took it (untaken),
    // since none can come for that ask: it goes on as its patience would,
    // rather than 30 s later, viewer after viewer; at its pace and as the
    // machine has room (reopenSoon), as a refusal can come within moments
    // of the ask. It's kept neither late nor begun: nothing would take it
    // out of either, so the walk could never end, and Reopen Them All
    // pressed again asks for it rather than taking it as asked already,
    // as refusedOwn holds off asking while a refused window is listed.
    // The script waits a minute for the kitty's answer, past the walk's
    // 30 s patience, so one no kitty took may be late already (lateGivenUp).
    function waitedOnNoMore(named, why) {
        lateGivenUp(named, why);
        const waiting = reopening?.waiting;
        if (!waiting || waiting.opened !== null || waiting.classed !== named)
            return;
        console.info(SessionLines.viewerGivenUp(waiting.id, why, wordsShown));
        reopening.begun = reopening.begun.filter(id => id !== waiting.id);
        // A viewer's wait has no landing (reopenViewer), so nothing is said
        // of one here.
        reopening.waiting = null;
        reopenPatience.stop();
        reopenSoon();
    }
    // A viewer no kitty took, or whose window came refused, that the walk's
    // patience already gave up on is kept neither late nor begun: no
    // window of its own can come to end it, so it would keep the walk from
    // ending and a press from asking again. With
    // it gone the walk ends if nothing else is left, as one come late does,
    // and as that one, never behind the lock, where niri refuses every move
    // reopenDone's put-back asks: the lock's end settles it (placeBehind).
    function lateGivenUp(named, why) {
        const going = reopening;
        const gone = going?.late.filter(one => one.classed === named && one.opened === null)
            ?? [];
        if (gone.length === 0)
            return;
        console.info(`sessions: ${named}, given up on, is late no more, as ${why}`);
        going.late = going.late.filter(one => !gone.includes(one));
        going.begun = going.begun.filter(id => !gone.some(one => one.id === id));
        if (going.late.length === 0 && going.queue.length === 0 && going.waiting === null
            && going.looking === null && !going.settling && root.placeable())
            root.reopenDone();
    }

    // Where the windows of sessions moving onto pi's host were, by pi's
    // session id, so each one's viewer opens there once it runs hosted,
    // rather than nowhere until Joel goes to it (OSPHT4's cutover; 2QZBX9,
    // [906a6c10]). The cutover asks for each (keepPlace) just before it
    // tells the session to move, which closes its window. Held here, so
    // the cutover is answered at once, and kept by the agents daemon
    // (kept_places.rs), told the whole of them as they change, so a shell
    // started again between the two still opens it: it takes what the
    // daemon kept once, as it first hears it, under any kept since.
    property var keptPlaces: ({})
    property bool keptPlacesTaken: false
    readonly property var keptPlacesServed: {
        void reopenKind.revision;
        return reopenKind.held["kept-places:agents"]?.places ?? null;
    }
    onKeptPlacesServedChanged: {
        if (keptPlacesTaken || keptPlacesServed === null)
            return;
        keptPlacesTaken = true;
        const keptSince = Object.keys(keptPlaces).length > 0;
        keptPlaces = Object.assign({}, keptPlacesServed, keptPlaces);
        if (keptSince)
            keepPlaces(keptPlaces);
    }
    function keepPlaces(kept) {
        keptPlaces = kept;
        reopenKind.ask({ ask: "keep-places", places: kept });
    }
    // The place viewKept let go as it asked for each viewer, by app id,
    // and the kitty's pid as it asked (`under`), so one no kitty took is
    // kept again as it was (keepAgain), to open there once a kitty can,
    // rather than wherever niri puts it next. It's asked for again only
    // once the kitty's pid is other than the one asked (keptUnder, held by
    // viewKept): a kitty down comes back under a new one, while one alive
    // that only didn't answer may yet draw the first ask's window, which a
    // second ask would open another beside, and asked at once, with niri's
    // next move, a kitty down would be asked twice within one outage. The
    // pid asked, not the one at the give-up, as a kitty started again
    // while the script waited never had the ask, the kitty being up as it
    // was asked; one down then (`down`) is kept under the kitty up at the
    // give-up, as the script waits up to 20 s for a socket and asks
    // whichever kitty comes, unless it found none (`cause`, "none"): a
    // kitty that wrote its pid but wasn't listening yet was never asked,
    // so it's kept under the one before, and that kitty asked now.
    // Kept again once: given up on under its new
    // pid too, it's let go, and so is one asked with no pid ever known,
    // since no kitty come again could be told from it.
    // Says whether it asked again, so the press holding the ask is told
    // it was asked for again (pressedAgain).
    property var keptAsks: ({})
    function keepAgain(back, named, cause) {
        if (!back || keptPlaces[back.id] !== undefined)
            return false;
        const gaveUp = cause === "unanswered" ? "as its kitty didn't answer for its viewer"
            : "as no kitty took its viewer";
        if (back.place?.keptUnder !== undefined || !back.under) {
            console.info(`sessions: ${back.id}'s kept place let go, ${gaveUp} `
                + (back.under ? "twice" : "and no kitty's pid is known to tell another by"));
            return false;
        }
        // The file read again, not the pid last heard, as the unit's word
        // may be missed (home.nix journals that); here, outside viewKept.
        const now = readKittyPid();
        const under = back.down && now !== "" && cause !== "none" ? now : back.under;
        keepPlaces(Object.assign({}, keptPlaces,
            { [back.id]: Object.assign({}, back.place, { keptUnder: under }) }));
        console.info(`sessions: ${back.id}'s kept place kept again, ${gaveUp}, `
            + `to be asked for once a kitty other than ${under} draws`);
        // A kitty started again while the script waited, or one it never
        // asked, said so before this give-up (kittyStarted), so it's asked
        // now, as nothing else would while niri is quiet.
        if (under === sessionsKittyPid)
            return false;
        viewKept();
        return attaching[named] !== undefined;
    }
    // Keeps where the window of the session here that pi knows as `id`
    // sits, answering "kept", or "no window to keep" for one with no
    // window niri has laid out, so the cutover can list the viewers it
    // couldn't put back. One parked here keeps its window while its
    // process is gone, and the cutover wakes it to move it, so it's
    // looked for among the parked too (2QZBX9, 2026-11-11: a parked
    // canary's window closed with no place kept). A parked one's window is
    // found here with niri's windows by kitty, as a running one's is, since
    // `parked` finds only those opened with an app id of their own, and
    // one in a kitty opened without, as the oldest are, had none to keep
    // (2QZBX9, 2026-11-11: B8RBNW's window 435 was on workspace 8).
    function keepPlace(id, marks) {
        const windows = niriWindows;
        const resting = root.resting.find(one => one.presence.session === id);
        const window = running.find(one => one.here && one.presence.session === id)?.window
            ?? (resting ? windowOf(resting, windows.pids, windows.opened) : null);
        // Only one whose viewer can be named (viewerNamed), as none other
        // could ever open there again.
        const place = viewerNamed(id) !== "" ? Viewers.placeOf(window, Date.now()) : null;
        if (place === null)
            return "no window to keep";
        keepPlaces(Object.assign({}, keptPlaces, { [id]: Object.assign(place, marks ?? {}) }));
        console.info(`sessions: kept ${id}'s place, ${place.workspace}/${place.column}`
            + (marks?.slept ? ", as it goes to sleep" : ""));
        return "kept";
    }
    // keepPlace, for a session going to sleep in pi's host, its window
    // closing so it costs next to nothing: its viewer opens there again
    // once it wakes, whatever wakes it (Viewers.sleeperDue).
    function keepPlaceAsleep(id) {
        return keepPlace(id, { slept: true });
    }
    // Opens the viewer of each session kept that now runs hosted where it
    // was, never on the workspace Joel is on and never with his focus
    // (Viewers.viewerPlace), and lets go of what's done or a day old
    // (Viewers.viewersDue). Asked again as niri's focus moves, so one waiting
    // for Joel to leave its workspace opens once he has, and as he goes
    // away. Only places kept since this shell started open, and only while
    // he is away (Away.qml), so a shell restarted by a switch opens none;
    // but a sleeper's opens as it wakes, him there or not, since waking is
    // what opens it, and one Reopen Them All kept for him to leave its
    // workspace, or with words to wait for its host by, opens once he has
    // left it, within ASKED_FOR of the ask or of his leaving, since he
    // asked for it, unless its viewer is open already. Asked as each
    // session's record changes too, which is how a sleeper is seen to wake.
    function viewKept() {
        if (Object.keys(keptPlaces).length === 0)
            return;
        const due = Viewers.viewersDue(keptPlaces, running.concat(parked), Date.now(),
            { workspaces: Niri.workspaces, since: startedAt, away: Away.now,
                listed: window => root.listedNow(window) });
        // One waiting for its host, asked of moments ago, stays kept.
        const kept = due.kept;
        for (const one of due.open) {
            // Kept again after a give-up, it waits for a kitty under another
            // pid (keepAgain), unasked and unsaid with every move of niri's,
            // a kitty started again telling the shell so (kittyStarted).
            const keptId = String(one.id ?? one.session?.presence?.session ?? "");
            const under = keptPlaces[keptId]?.keptUnder;
            if (under !== undefined && under === sessionsKittyPid) {
                kept[keptId] = keptPlaces[keptId];
                continue;
            }
            // Its own come and refused, it stays kept unasked (viewWith), as
            // heardWindow journalled once, rather than saying with every
            // move of niri's that one is opening.
            if (one.session === undefined && root.openNamed(one.place.named)) {
                console.info(`sessions: ${one.id}'s kept viewer not opened, since it is open`);
            } else if (one.session === undefined && root.refusedOwn(one.place.named)) {
                kept[one.id] = one.place;
            } else if (one.session === undefined) {
                const asked = viewWith(one.place.waiting, one.place.named, one.into,
                    one.place.title);
                if (!asked)
                    kept[one.id] = one.place;
                const on = root.spaceSaid(one.into.workspace);
                console.info(`sessions: ${one.id}'s kept viewer `
                    + (asked ? `opened to wait for its host, on ${on}`
                        : `kept, since ${root.unaskedSaid(one.place.named)}`));
            } else if (one.session.held && !one.session.presence?.hosted) {
                attach(one.session.held, one.into);
            } else if (root.refusedOwn(viewerOf(one.session.presence))) {
                const id = String(one.session.presence?.session ?? "");
                kept[id] = keptPlaces[id];
            } else if (!view(one.session, one.into)
                && !root.openNamed(viewerOf(one.session.presence))) {
                // Refused while one asked for is opening, it stays kept, so a
                // viewer that never opens still leaves its place to open by.
                const id = String(one.session.presence?.session ?? "");
                kept[id] = keptPlaces[id];
                console.info(`sessions: ${id}'s kept viewer kept, since `
                    + root.unaskedSaid(viewerOf(one.session.presence)));
            }
        }
        // Each viewer asked for now, its place let go, is remembered with
        // that place and the kitty's pid as it was asked (keptAsks), read
        // once for all of them, as an ask is rare.
        const asks = Object.assign({}, keptAsks);
        // A kitty down as it's asked is marked so (keepAgain).
        let askedUnder = null;
        let askedDown = false;
        for (const one of due.open) {
            const id = String(one.id ?? one.session?.presence?.session ?? "");
            const named = one.place?.named ?? viewerOf(one.session?.presence);
            if (kept[id] === undefined && keptPlaces[id] !== undefined
                && attaching[named] !== undefined) {
                if (askedUnder === null) {
                    const pidNow = kittyPidNow();
                    askedDown = pidNow === "";
                    askedUnder = pidNow || sessionsKittyPid;
                }
                asks[named] = { id, place: keptPlaces[id], under: askedUnder, down: askedDown };
            }
        }
        keptAsks = asks;
        // What's let go is said, so a viewer Joel asked for that never
        // opens can be found in the journal.
        const opened = due.open.map(one => one.id ?? one.session?.presence?.session);
        // One kept again that lapses while no kitty other than the one
        // asked was heard from is said so: alive, that kitty never drew the
        // ask's window, or the shell missed the unit's word (home.nix
        // journals that).
        for (const id of Object.keys(keptPlaces).filter(id => kept[id] === undefined
            && !opened.includes(id)))
            console.info(`sessions: ${id}'s kept place let go: its viewer is open, `
                + "its session is back as a plain pi, or it lapsed"
                + (keptPlaces[id]?.keptUnder !== sessionsKittyPid ? ""
                    : `, no kitty other than ${keptPlaces[id].keptUnder} heard from`));
        // A sleeper first seen asleep is marked so in its place, which is
        // kept as any other change is.
        if (JSON.stringify(kept) !== JSON.stringify(keptPlaces))
            keepPlaces(kept);
    }

    // Whether a window opened with app id `named` is open (listedNamed),
    // so a second is never opened beside it.
    function openNamed(named) {
        return listedNamed(named) !== undefined;
    }
    // The window opened with app id `named`, as niri lists it while that
    // list is to be trusted (trustsNiri), else as this file's index of the
    // windows daemon has it. Undefined while neither has it, or for "".
    function listedNamed(named) {
        if (named === "")
            return undefined;
        return trustsNiri()
            ? Object.values(Niri.windows)
                .find(window => window.opened === named && drawnHere(window))
            : (niriWindows.opened[named] ?? []).find(window => drawnHere(window));
    }
    // Whether the sessions' kitty drew `window`, once its pid is known:
    // any Wayland program can give its window a viewer's app id, so one
    // another drew is never raised, focused or counted come as a viewer.
    // That keeps stray windows and ones whose names collide apart, not a
    // program of Joel's own set on forging one, which can reach the
    // kitty's own socket as every session can. Before then, and for a
    // kitty from before its unit wrote one, the app id alone says. It only
    // compares, as running and the rest read it while they're worked out:
    // the pid is read again as windows come (heardWindow), before Go To,
    // and before Reopen Them All's walk.
    function drawnHere(window) {
        return sessionsKittyPid === "" || String(window?.pid) === sessionsKittyPid;
    }
    // A window come with a viewer's app id. The pid file is read again
    // before one is refused, as a kitty started again under a new pid makes
    // a folder its watch can miss, and each refused is journalled once.
    // A window refused once isn't read for again as it changes, as a
    // stray one retitling would read the file on the shell's own thread
    // with every title; a pid changed since is read before Go To and the
    // walk.
    function heardWindow(window) {
        const id = String(window?.id);
        if (!String(window?.opened ?? "").startsWith("pi-hosted.") || drawnHere(window)
            || id in refusedViewers)
            return;
        readKittyPid();
        if (drawnHere(window))
            return;
        refusedViewers[id] = true;
        // Come while its viewer was asked for, within viewPatience, or, for
        // one the walk still waits on or holds late, while the script could
        // still answer for its ask (answerPatience), as a kitty slow to draw
        // at a cold boot brings it past both 30 s patiences, it's taken for
        // that one refused, so nothing asks for more beside it. A stray come
        // inside that is taken for it too; one come after, or one niri
        // listed as the ask was made (listedAtAsk), leaves the ask as it was.
        const named = String(window.opened);
        const walked = [reopening?.waiting ?? null].concat(reopening?.late ?? [])
            .some(one => one?.classed === named && one.opened === null);
        const asked = Date.now() - (attaching[named] ?? 0);
        const own = asked < (walked ? answerPatience : viewPatience)
            && !(listedAtAsk[named] ?? []).includes(id);
        // Nor is it still coming, so a press once that window closes asks
        // afresh rather than saying opening; refusedOwn holds off a second
        // ask while it's listed.
        if (own) {
            refusedAsks = Object.assign({}, refusedAsks, { [named]: id });
            refusedAt = Object.assign({}, refusedAt, { [named]: attaching[named] });
            const still = Object.assign({}, attaching);
            delete still[named];
            attaching = still;
        }
        console.info(`sessions: window ${id} isn't taken as a viewer: pid ${window?.pid} `
            + `drew it, not the sessions kitty's ${sessionsKittyPid}`);
        // One come for a viewer the walk still holds, not taken as its own
        // (past the script's answer, or listed as it was asked), is said,
        // so a walk that never ends can be traced to it.
        if (walked && !own)
            console.info(`sessions: window ${id} came for ${named}, which Reopen Them All `
                + `still waits on, but ${asked < answerPatience ? "was listed as it was asked"
                    : "too late to be its own"}, so the walk waits on`);
        // The press waiting on it is told, as one no kitty took is
        // (untaken), since a press is never met with nothing.
        const said = own ? pressedFor[named] ?? null : null;
        if (said !== null) {
            const pressed = Object.assign({}, pressedFor);
            delete pressed[named];
            pressedFor = pressed;
            unhosted(said, said.startedInHost ? "startedDisowned" : "disowned");
            disownedSaid = Object.assign({}, disownedSaid, { [named]: said });
        }
        if (own)
            waitedOnNoMore(named, "its window wasn't the sessions kitty's");
    }
    // Each window heardWindow refused, by niri's id, journalled once, so a
    // stray window or a pid read wrong is seen rather than a viewer that
    // never came.
    property var refusedViewers: ({})
    // Whether a window niri lists with app id `named` is one the sessions'
    // kitty didn't draw, as Go To says ("unowned").
    function heldByAnother(named) {
        return listedAs(named).some(window => !drawnHere(window));
    }
    // The windows niri lists with app id `named`, whoever drew them, as
    // listedNamed reads the list.
    function listedAs(named) {
        return trustsNiri()
            ? Object.values(Niri.windows).filter(window => window.opened === named)
            : niriWindows.opened[named] ?? [];
    }
    // Whether niri's list says which windows are open: while it lists
    // any, being the windows daemon's own, or while niri's own stream
    // stands in for a daemon that isn't answering, which leaves the index
    // (niriWindows) as it last stood. Only while it lists none, before it
    // has heard the daemon, is the index read instead.
    function trustsNiri() {
        return Object.keys(Niri.windows).length > 0 || Niri.standIn === true;
    }
    // Whether `window`, a session's as the index names it, is one niri
    // lists, when that list is trusted.
    function listedNow(window) {
        return window !== null && window !== undefined
            && (!trustsNiri() || String(window.id) in Niri.windows);
    }
    // Whether the kitty up now is the one that didn't answer for viewer
    // `named`, within answerPatience of that give-up (stillSaid): long
    // enough for a kitty caught up to draw it, short enough that a kitty
    // gone quiet for good costs Joel only a minute and a half.
    // Nor while the pid file says none, as the kitty's unit makes its
    // folder anew: the kitty that didn't answer is gone, and the script
    // waits for the one coming.
    function stillHeld(named) {
        const still = stillSaid[named];
        return still !== undefined && (still.under ?? "") !== ""
            && still.under === sessionsKittyPid && Date.now() - still.at < answerPatience
            && kittyPidNow() !== "";
    }
    // Why viewWith asked none for viewer `named`, open or refused aside,
    // for the journal: a held one is said so, as viewWith's own line is,
    // so whoever reads it after isn't sent after an ask still opening.
    function unaskedSaid(named) {
        return stillHeld(named) ? "the kitty that didn't answer for it may yet draw it"
            : "one asked for is opening";
    }
    // Whether a viewer `named` was asked for within viewPatience and niri
    // hasn't listed it since (viewerCame).
    function viewerComing(named) {
        return named !== "" && Date.now() - (attaching[named] ?? 0) < viewPatience;
    }
    // The app id a hosted session's viewer opens with, by pi's session id,
    // which stays the same as its host restarts, or "" for one not hosted.
    function viewerOf(presence) {
        return viewerNamed(presence?.hosted ? String(presence.session ?? "") : "");
    }
    // The app id of the viewer of session `id` (Viewers.viewerNamed).
    function viewerNamed(id) {
        return Viewers.viewerNamed(id);
    }

    // Attaches what is held as `id` in a new window of the sessions' kitty,
    // `into` a place kept for it (viewKept, as a sleeper wakes), which
    // opens without the focus, or where niri opens one. The node names the
    // window within moments of its joining; until it does, asking again
    // opens nothing more. An id that is no plain word joins nothing, said:
    // it comes from a session's record, and one led by a dash would pass
    // to mycelium as a flag. It answers whether a window joins it, now or
    // by an ask of moments ago, so what called it can say it didn't.
    readonly property int attachPatience: 5000
    property var attaching: ({})
    function attach(id, into) {
        if (!SessionStarts.holdNamed(id)) {
            console.warn("sessions: no window joins a hold whose id is no plain word: "
                + Viewers.wordsSaid(String(id), folderShown));
            return false;
        }
        if (!holds || Date.now() - (attaching[id] ?? 0) < attachPatience)
            return true;
        attaching = Object.assign({}, attaching, { [id]: Date.now() });
        root.inSessions("pi-session", SessionStarts.joining(realm, id), into ?? null);
        Report.say(`attached session ${id}`);
        return true;
    }

    // Where a session may start: each machine the realm's node places work
    // on, this one first and the rest by name, so none moves as reach comes
    // and goes, each saying why it can't take one now, or which condition
    // it would rather not start one under; and `fits`, the machine
    // Wherever It Fits starts it on. All of it from one placement asked of
    // the node with nothing needed, again each time the launcher opens,
    // since a machine's state changes as it goes (Jitsusama/mycelium's
    // `place`). On a machine in no realm it holds nothing, and on one whose
    // node links no other it holds this one alone, so Start a Session has
    // no step there.
    property var places: []
    property string fits: ""
    readonly property bool choosesMachine: places.length > 1
    function lookAround() {
        if (holds && !placing.running)
            placing.running = true;
    }
    Process {
        id: placing
        command: ["mycelium", "--realm", root.realm, "place"]
        stdout: StdioCollector {
            onStreamFinished: root.placed(text)
        }
    }
    function placed(text) {
        let placement;
        try {
            placement = JSON.parse(text)?.Ok?.Placement;
        } catch (error) {
            return;
        }
        if (!placement)
            return;
        const chosen = placement.placed?.machine ?? "";
        const misses = placement.placed?.passed ?? placement.pending?.misses
            ?? placement.refused?.misses ?? [];
        const all = (chosen !== "" ? [{ machine: chosen, because: [] }] : []).concat(misses);
        const next = all.map(one => ({
            name: String(one.machine),
            cannot: (one.because ?? []).map(cannot).filter(why => why !== "")[0] ?? "",
            rather: (one.because ?? []).map(because => because?.rather_not?.why ?? "")
                .filter(why => why !== "")[0] ?? ""
        })).sort((a, b) => Number(b.name === machine) - Number(a.name === machine)
            || a.name.localeCompare(b.name));
        const said = JSON.stringify([next, chosen]);
        if (said === placesSaid)
            return;
        placesSaid = said;
        places = next;
        fits = chosen;
    }
    property string placesSaid: ""

    // Why a machine can't take a session now, as a placement says it, or
    // nothing where it can: out of reach, or a taint of its own refusing.
    function cannot(because) {
        if (because === "unreachable")
            return "out of reach";
        if (because?.refuses)
            return because.refuses.why ?? because.refuses.key ?? "";
        if (because?.lacks)
            return "it isn't what the work needs";
        return "";
    }

    // Starts a session on a quest on `on`, a machine of the realm: here as
    // start() does, or through the node, which starts it held there and
    // answers the words that join it, run in a new window of the sessions'
    // kitty. With `on` empty the node places it, as Wherever It Fits does.
    // The folder is the quest's, found at the same place under the home of
    // the machine it starts on, or none (""), which the node begins at that
    // machine's home: its caller names none for a machine that's lent, which
    // holds none of his folders (RealmMachines.js's startsIn). One the node
    // places names the folder, and is placed only where it is. With `quest`
    // empty it starts on none, as Machines' Start a Session Here does;
    // `to.among` names the realm whose node is asked, this machine's when
    // left out, and `to.press` is what the row pressed for it showed, as
    // a start's is (start).
    // One the node starts runs `pi` by its name, through the login shell
    // of the machine it lands on: the pi this machine's account names is
    // this machine's, and the node may place one asked of no machine here.
    function startOn(on, quest, folder, to) {
        if (on === machine) {
            start(quest, folder, "", to?.press);
            return;
        }
        if (!holds || starting.running)
            return;
        if (quest === "") {
            root.startedThere(on, quest, folder, to);
            return;
        }
        // On a quest, the decider is asked first who holds it, and only
        // that (StartHolder.js's asked): one that holds it is
        // gone to and none is started, there or anywhere (holderGoneTo).
        root.asksHolder(quest, () => root.startedThere(on, quest, folder, to));
    }
    // Asks the node for the start startOn was asked for, one at a time.
    function startedThere(on, quest, folder, to) {
        if (starting.running)
            return;
        starting.asked = { on: on, quest: quest };
        starting.command = root.startsElsewhere(on, quest, folder, to);
        starting.running = true;
    }
    // One ask of the decider for who holds a quest, before a start on
    // another machine or wherever the node places it: `held ...` last, on
    // exit 0, goes to that session (holderGoneTo); anything else, a
    // decider that fails or knows no such ask among them, or no answer
    // in time (decidesWithin), starts it as it was asked (`none`).
    Component {
        id: holderAsked

        Process {
            id: holder

            required property string quest
            // What starts it where no session holds it.
            required property var none
            property bool settled: false
            property string last: ""

            function settle(held) {
                if (settled)
                    return;
                settled = true;
                if (held !== null)
                    root.holderGoneTo(quest, held, { address: quest, machine: "", name: "" });
                else
                    none();
            }

            command: StartHolder.asked(root.decider, quest)
            running: true
            stdout: SplitParser {
                onRead: line => {
                    holder.last = line.trim();
                }
            }
            onExited: code => {
                holder.settle(code === 0 ? StartHolder.said(holder.last) : null);
                holder.destroy();
            }

            property Timer patience: Timer {
                running: true
                interval: root.decidesWithin
                onTriggered: {
                    if (holder.settled)
                        return;
                    holder.settle(null);
                    // Ended by the terminate signal, so it goes nowhere.
                    holder.running = false;
                }
            }
        }
    }
    // The words startOn asks the node with for a start on another machine,
    // or wherever the node places it: its pi left the word that he chose
    // its realm only by what `to.press` says the row showed (chose).
    function startsElsewhere(on, quest, folder, to) {
        const among = to?.among;
        return SessionStarts.elsewhere({ realm: among || realm, on },
            quest, folder, root.chose(to?.press, among));
    }
    Process {
        id: starting
        property var asked: null
        stdout: StdioCollector {
            onStreamFinished: root.started(starting.asked, text)
        }
    }
    // " on QEST-..." for a session started on a quest, or nothing.
    function questNamed(quest) {
        return quest !== "" ? ` on ${quest}` : "";
    }
    function started(asked, text) {
        let answer;
        try {
            answer = JSON.parse(text);
        } catch (error) {
            answer = null;
        }
        const begun = answer?.Ok?.Started;
        if (!begun || !Array.isArray(begun.attach)) {
            const why = typeof answer?.Err === "string" ? answer.Err : "its node didn't answer";
            Report.say(`couldn't start a session${questNamed(asked.quest)}: ${why}`);
            return;
        }
        root.inSessions("pi-session", begun.attach);
        Report.say(`started a session${questNamed(asked.quest)} on ${begun.machine}`);
    }

    // Puts a steer in a session's inbox: `{ text, id }` talks to it,
    // `{ act }` pauses, resumes or stops it. The realm's node is asked on
    // the connection the shell keeps to it, here or elsewhere alike: it
    // writes the inbox of the machine running the session, one parked
    // included, carrying it over the link when that's another machine's
    // (mycelium's PROTOCOL.md, The Daemon Interface). One it refuses, or
    // that finds no node to ask, is said by `unsteered` with the node's
    // reason, or none, and the act refused where its caller names it
    // ("wake", "pause"), else "", so a row becoming what one act asked is
    // taken back only for that act; `then`, when given, is told whether it
    // was put, the node's answer, and whether it was sent: one sent with
    // no answer is the node gone before answering, perhaps having written
    // it, and one unsent never left the shell, both apart from a refusal.
    signal unsteered(var session, string why, string act)
    function steer(address, fields, then) {
        // He was at none by a name out of an address's shape, which
        // names no session (PiSource.capitals).
        visit(PiSource.capitals(address));
        steerUnasked(address, fields, then);
    }
    // The same of the shell's own, which is no going there of Joel's: a
    // session reopened told to carry on. `said`, where given, says what
    // became of it by the node's answer in steered's place, as a talk's
    // does (talked), and gives whether it was put.
    function steerUnasked(address, fields, then, said) {
        const upper = PiSource.capitals(address);
        // One out of an address's shape names no session: nothing is
        // sent, no row is told it was refused, and its caller hears it
        // was neither put nor sent.
        if (upper === "") {
            console.warn("sessions: no steer is sent by an address out of an address's shape");
            if (then)
                then(false, null, false);
            return;
        }
        const sent = PiSource.reaches();
        PiSource.steer(upper, fields, answer => {
            const put = said ? said(answer) : steered(upper, answer, fields?.act ?? "");
            if (then)
                then(put, answer, sent);
        });
    }
    // Says what became of a steer by the node's answer, the agents
    // daemon's to an act it did by one included, and whether it was put.
    function steered(address, answer, act) {
        const upper = PiSource.capitals(address);
        // A name out of an address's shape names no session, so its
        // refusal is said of none: in capitals a long s reads as the S
        // of another's, whose row would be told it was refused.
        if (upper === "") {
            Report.say(`unsteered a name out of an address's shape: ${answer?.error?.message ?? ""}`);
            return false;
        }
        const machine = answer?.steered?.machine;
        if (machine) {
            Report.say(`steered ${upper} on ${machine}`);
            return true;
        }
        const why = String(answer?.error?.message ?? "");
        Report.say(`unsteered ${upper}: ${why}`);
        if (act === "wake")
            root.wakesRefused += 1;
        unsteered(running.find(one => PiSource.capitals(one.address) === upper)
            ?? parkedAs(upper) ?? { address: upper }, why, String(act ?? ""));
        return false;
    }

    // The machine the session at `address` lives on, where this machine only
    // hears of it (HeardOf.js), else "": such a session takes no words from
    // here, so none are sent it.
    function livesOn(address) {
        const upper = PiSource.capitals(address);
        const goes = one => PiSource.capitals(one.address) === upper;
        return upper === "" ? ""
            : HeardOf.livesOn((running.find(goes) ?? parked.find(goes))?.presence);
    }

    // The sessions a field for words may be made for: each running or parked
    // but one this machine only hears of, which takes none from here.
    function takingWords() {
        return running.concat(parked).filter(one => HeardOf.livesOn(one.presence) === "");
    }

    // Talks to a session: the words go with an id, so the session writes
    // what became of them where the launcher reads its talks. None go to a
    // session this machine only hears of, which the node hands no words:
    // its caller, told false, keeps them in its field. One sent in the
    // moment before its row says so is judged by its answer (talked).
    function talk(address, words) {
        const text = words.trim();
        if (text === "")
            return false;
        const on = livesOn(address);
        if (on !== "") {
            console.info(HeardOf.keptBack(address, on, "a talk", wordsShown));
            return false;
        }
        // Talk gives a parked session a turn, as a question would: the node
        // wakes one parked here once its words are in its inbox.
        visit(PiSource.capitals(address));
        steerUnasked(address, { text: text, id: `talk-${Date.now()}` }, null,
            answer => talked(address, text, answer, ""));
        return true;
    }

    // A talk's words the node refused for a session that lives on a machine
    // this one only hears of, as it does in the moment it knows the session
    // far and its row here doesn't say so yet (HeardOf.js): said once for
    // each, with the machine it lives on, for the launcher to lay them back
    // where they were typed or keep them where no field shows them.
    signal refusedAfar(string address, string words, string machine)
    // The talks the node refused whose session doesn't read far yet, by its
    // address in capitals, judged again as its row changes until it reads
    // far or no row holds it (HeardOf.js's judged). Only the judgement
    // waits here: the words are kept on disk from their Return (Drafts.qml),
    // so a shell started meanwhile loses the laying back, never the words.
    property var talksRefused: ({})
    // Says what became of a talk of `words` to the session at `address`, by
    // the answer to it, the node's or the agents daemon's passing the
    // node's on, and whether it was put: as any steer's is said (steered,
    // with the `act` its hand names it by), but for one the node refused in
    // words whose session reads far by then, which is said by refusedAfar
    // alone, never in the node's sentence beside it. One refused so whose
    // session doesn't read far yet is said as the node said it, and waits
    // to be judged again (talksRefused).
    function talked(address, words, answer, act) {
        return refusedTalk(address, words, answer) ? false : steered(address, answer, act);
    }
    // Judges a talk of `words` to the session at `address` by the `answer`
    // to it, and gives whether it was refused for a session that reads far
    // by then, said by refusedAfar: for a hand that says its answer itself,
    // as a served row's Talk does (ReadyRows.qml).
    function refusedTalk(address, words, answer) {
        const upper = PiSource.capitals(address);
        if (upper === "" || !HeardOf.refuses(answer))
            return false;
        const judged = HeardOf.refusedTalk(talksRefused, upper, String(words), livesOn(upper));
        talksRefused = judged.pending;
        if (judged.far.length === 0) {
            Report.say(`refused ${upper}: judged again as its row changes`);
            return false;
        }
        Report.say(`unsteered ${upper}: it lives on another machine, its words kept`);
        refusedSaid(judged.far);
        return true;
    }
    // Judges the talks that wait again, as the sessions' rows change: each
    // by the row livesOn reads its session's machine from, or none.
    function refusedJudged() {
        if (Object.keys(talksRefused).length === 0)
            return;
        const listed = address => running.concat(parked)
            .some(one => PiSource.capitals(one.address) === address);
        const judged = HeardOf.judged(talksRefused,
            address => (listed(address) ? livesOn(address) : null));
        talksRefused = judged.pending;
        refusedSaid(judged.far);
    }
    function refusedSaid(far) {
        for (const one of far)
            refusedAfar(one.address, one.words, one.machine);
    }

    // What a session is, for the launcher to keep one row of it: its window,
    // which the windows and its quest also find, or else itself.
    function isOf(session) {
        return session.window ? `window:${session.window.id}` : `agent:${session.address}`;
    }

    // What a pi window is about beyond its title: its quest's whole title
    // and what its session says it works on, so Joel finds the window by
    // any word he remembers of its work (Joel, 2026-10-25: "i want to make
    // sure i can easily find the windows i care about even with my shit
    // memory"). Asked as a search runs, never bound, for the same reason.
    function aboutOf(id) {
        const session = running.find(one => one.window && one.window.id === id);
        if (!session)
            return "";
        return [session.title, session.presence.worksOn ?? ""]
            .filter(part => part !== "").join(" ");
    }

    // A session stopped on Joel's keys, a question or a yes, as the agents
    // daemon serves its want (modules/agents's wants.rs, `rings`), is new
    // to this shell once: it sounds, softly, and its notice
    // says it with Go To its window first (pieces/Pi.qml, said by
    // Arrivals.qml), so Super+N and Return take him to it. The bell means
    // something needs him now, so a run that ended blocked and an item of
    // a session's own, which For You lists, never ring (WCJQSG's pivot,
    // 2026-11-12, on Joel's "my computer constantly dinging instead of
    // being brought to what i need to interact with"), and the notice
    // goes once he's in that window or the want ends, so it never takes
    // him to a session that has moved on. Neither comes while he's in that
    // window already, nor for one that stood before the shell began. Each
    // is known by its session and its want's own id or start, as the
    // daemon says it (`known`), never by its words, so one rewording itself
    // doesn't sound again. It's kept known: a presence file replaced by
    // rename leaves its folder for a moment, which would otherwise make a
    // want that never ended look new: what is kept of an ask outlasts
    // its record, and not for the shell's life (WantRaisings.js's
    // wantsKept). Each ring is said in the journal, so the sounds can be
    // counted by where they came from.
    //
    // It rings for each thing a session asks him, not once for the
    // session: the daemon serves what stands beside the want a session
    // leads with (`also`), and a look laid while a question stood made no
    // sound, had no notice and left no line (WantsLeft.js's ringing has
    // the day).
    readonly property real began: Date.now()
    property var told: ({})
    // The last ask told of each session this machine only hears of, by its
    // address, so what it asks next is said as that in the journal as it
    // goes by the bell (HeardOf.js's heardNext): such a session's next ask
    // is heard of only once its first has left.
    property var farTold: ({})
    // The raisings heard of each want, its first and its newest, and
    // the highest that went by the bell here, so an ask that comes up
    // from beneath one that did rings for nothing and one raised over a
    // want older than the shell rings (WantRaisings.js's wantBeneath,
    // wantBelled and wantOver). Heard of every thing
    // a session's record asks (onWantsChanged), never only of what rings
    // here: with the ask beneath put off, held by the daemon's hour or
    // out of reach, the one raised over it found nothing lower heard,
    // read as having stood before the shell and rang for nothing, with
    // no line (a council, 2026-12-12).
    property var raisings: ({})
    // The newest want the bell rang for, while it stands and Joel hasn't
    // gone to its window or been at its session from the launcher
    // (visit): by its raising, which it keeps whatever the
    // daemon names it next, and by the daemon's name where it counts
    // none (WantRaisings.js's wantKeptBy).
    property string rung: ""
    // Whether that want stood as the shell last weighed what rings
    // (onStoppedChanged): its notice was up then, so one that stands
    // on is told from one coming up again (WantRaisings.js's wantBack).
    property bool rungStood: false
    // An answer of his that its session took nothing of, as the launcher
    // hears its receipt (Agents.qml's receiptsHeard): to the want `want`
    // of the session at `address`, `word` holding the `why` its session
    // gave, whether the launcher was `open` then, and so said it at its
    // foot, and when he gave that answer (`at`). The ask it was to,
    // standing again, is one he believes he ended, and is the ask he
    // answered said again, which rings for nothing: it rings once for
    // each answer turned back, held as any bell is, and its notice says
    // why it is back (WantTurns.js has the ruling). Weighed now where
    // the ask stands and as it next comes where it doesn't.
    function answerTurned(address, want, word) {
        turnCounts = WantTurns.told(turnCounts);
        turnsHeard = WantTurns.heard(turnsHeard, address, want, word);
        let cell = null;
        for (const session of stopped) {
            for (const thing of things(session))
                turnWeighed(session, thing,
                    () => focusShows(session, cell = cell ?? focusCell()));
        }
        turnsCounted();
    }
    // Those that wait for their ask to stand, by its want; how many came
    // to what since the shell began, for the journal's count of them; and
    // what the notice of the one rung for last says of its answer.
    property var turnsHeard: ({})
    property var turnCounts: WantTurns.none()
    property var rungTurn: ({ key: "", why: "", gone: false })
    // The tellings of one turning back that wait for their other, by
    // row: its session's word and the daemon's letting go (WantTurns.js's
    // paired).
    property var turnsPaired: ({})
    // The count is said as it changes and not again while it stands: a
    // bell may say what became of it at once or after the calls program
    // answered, and the journal's reader takes the newest line.
    property string turnCountsTold: ""
    function turnsCounted() {
        const counted = WantTurns.countsSaid(turnCounts);
        if (counted === turnCountsTold)
            return;
        turnCountsTold = counted;
        console.info(counted);
    }
    // Each answer of his come back that was weighed, by its row and when
    // he gave it, kept through the shell's starts in a file of its state
    // folder: a shell started again, as every update starts it, would
    // ring for one a second time. Read once, waiting on the file that
    // once so none is weighed before it is read; written whole where it
    // changed, one write at a time (Kept.js), and, blocking, as the
    // shell stops with one owed.
    property var turnRows: ({})
    function turnsKeep(next) {
        if (JSON.stringify(next) === JSON.stringify(turnRows))
            return;
        turnRows = next;
        turnsStore();
    }
    property var turnsWriting: Kept.idle()
    property bool turnsFailTold: false
    function turnsStore() {
        const now = JSON.stringify(turnRows);
        const due = Kept.asked(turnsWriting, now, turnsFile.text());
        turnsWriting = due.state;
        if (due.write)
            turnsFile.setText(now);
    }
    function turnsStored(failed) {
        if (failed !== "" && !turnsFailTold) {
            turnsFailTold = true;
            console.warn("sessions: " + Kept.failedSaid(
                "the asks whose session turned an answer of his back", failed));
        }
        const after = Kept.ended(turnsWriting);
        turnsWriting = after.state;
        if (after.again)
            Qt.callLater(() => root.turnsStore());
    }
    FileView {
        id: turnsFile
        path: Quickshell.statePath("want-turns.json")
        preload: false
        printErrors: false
        blockLoading: true
        blockWrites: false
        onSaveFailed: error => root.turnsStored(FileViewError.toString(error))
        onSaved: root.turnsStored("")
        Component.onCompleted: root.turnRows = WantTurns.read(turnsFile.text())
        Component.onDestruction: {
            if (Kept.owedAtStop(root.turnsWriting)) {
                turnsFile.blockWrites = true;
                turnsFile.setText(JSON.stringify(root.turnRows));
            }
        }
    }
    // Weighs the answer turned back that waits for `thing` of `session`,
    // if any does, `shows` saying whether the window with his keys shows
    // that session: true where one did, whose bell is then all the bell
    // that thing has at this look. Once for each answer turned back: a
    // newer answer to the same row, turned back in its turn, rings too,
    // and one no newer than one weighed there rings for nothing.
    function turnWeighed(session, thing, shows) {
        const turn = WantTurns.turnOf(turnsHeard, session.address, thing);
        if (turn === null)
            return false;
        turnsHeard = WantTurns.without(turnsHeard, session.address, thing);
        const row = WantTurns.rowOf(session.address, thing);
        const pair = WantTurns.paired(turnsPaired, row, 1);
        turnsPaired = pair.pairs;
        const what = pair.met ? "paired"
            : WantTurns.weighed(WantTurns.answerNewer(turnRows, row, turn.at), turn,
                WantTurns.rangSince(raisings, session.address, thing), shows);
        turnsKeep(WantTurns.weighedAt(turnRows, [WantTurns.answerRow(row, turn.at)]));
        if (!pair.met)
            turnCounts = WantTurns.tallied(turnCounts, what, turn.times);
        console.info(WantTurns.weighedSaid(session.address, thing, wordsShown, what));
        return turnBelled(session, thing, what, { why: turn.why, gone: false });
    }
    // Weighs the answer of his the agents daemon let go that `thing` of
    // `session` stands again for, if it does for one not weighed yet
    // (WantTurns.js's letGo and letRow): true where one was, whose bell
    // is then all the bell that thing has at this look. Once for each
    // answer let go, kept in the file: a newer answer to the same row,
    // let go in its turn, rings too, whatever that row rang for before,
    // and one no newer than one weighed there rings for nothing. A bell
    // that ask had by itself is no bell of this: it rang before he
    // answered, and what he is told of here came after.
    function letWeighed(session, thing, shows) {
        const name = WantTurns.letRow(session.address, thing);
        if (name === "" || turnRows[name] !== undefined)
            return false;
        if (!WantTurns.begun(turnRows) && !reopenKind.answered) {
            turnsKeep(letsStood([name], false));
            return false;
        }
        const gone = WantTurns.letGo(thing);
        const row = WantTurns.rowOf(session.address, thing);
        const pair = gone.by === "turned" ? WantTurns.paired(turnsPaired, row, -1)
            : { met: false, pairs: turnsPaired };
        turnsPaired = pair.pairs;
        const what = pair.met ? "paired" : WantTurns.weighed(
            WantTurns.answerNewer(turnRows, row, gone.at), null, false, shows);
        turnsKeep(WantTurns.weighedAt(turnRows, [name]));
        turnCounts = WantTurns.letTallied(turnCounts, what, gone.by);
        console.info(WantTurns.letSaid(session.address, thing, wordsShown, what));
        return turnBelled(session, thing, what, { why: gone.why, gone: true });
    }
    // The rows with each of `names` (WantTurns.js's letRow, one for
    // each thing asked, "" for most) kept as weighed where no shell
    // before this one weighed answers let go and the daemon has yet to
    // answer this one whole: such a one stood so as the first shell to
    // weigh them began, and rings for nothing, counted (WantTurns.js's
    // BEGUN has why). `begins` where every thing asked is among them:
    // the file then says that a shell weighs them from here, once the
    // daemon has said what stands or has answered whole.
    function letsStood(names, begins) {
        if (WantTurns.begun(turnRows))
            return turnRows;
        const stood = reopenKind.answered ? []
            : names.filter(name => name !== "" && turnRows[name] === undefined);
        if (stood.length > 0) {
            turnCounts = WantTurns.stoodSo(turnCounts, stood.length);
            turnsCounted();
        }
        return begins && (reopenKind.answered || names.length > 0)
            ? WantTurns.begunWith(turnRows, stood) : WantTurns.weighedAt(turnRows, stood);
    }
    // Asks the bell for `thing` of `session` where an answer of his come
    // back was weighed as `what` asks it, and has its notice say why it
    // is back (`word`: the why, and whether the daemon let it go).
    function turnBelled(session, thing, what, word) {
        const named = WantRaisings.wantKeptBy(session.address, thing);
        if (what === "bell") {
            rung = named;
            rungStood = true;
            raisings = WantTurns.asked(raisings, session.address, thing);
            root.sounds(session, thing, bell => {
                turnCounts = WantTurns.belled(turnCounts, bell);
                turnsCounted();
            });
        }
        turnsCounted();
        // The notice of an ask that came to the bell by itself is up
        // already: it says from now why that ask is back.
        if (what === "bell" || (what === "rang" && rung === named))
            rungTurn = { key: named, why: word.why, gone: word.gone };
        return true;
    }
    // What the notice of the one rung for says beneath its summary where
    // the bell was for an answer of his turned back, in the shell's words
    // as `said` holds them, and "" for any other bell (pieces/Pi.qml).
    function turnSaid(session, said) {
        if (rung === "" || rungTurn.key !== rung || key(session) !== rung)
            return "";
        return rungTurn.gone ? WantTurns.letCardSaid(said, rungTurn.why)
            : WantTurns.cardSaid(said, rungTurn.why);
    }
    // The wants that ring, as the daemon serves them, by their session's
    // address, each session's oldest first: none while it doesn't answer,
    // so the shell judges none.
    readonly property var rings: {
        void reopenKind.revision;
        const by = {};
        for (const one of Object.values(reopenKind.held)) {
            // One Joel put off rings for nothing while its ask stands,
            // past the daemon's hour too (putOffWant).
            const things = one.kind === "want" ? WantsLeft.ringing(one, wantsLeft) : [];
            if (things.length > 0)
                by[String(one.address).toUpperCase()] = things;
        }
        return by;
    }
    // Those of a session's that ring and that he can act on from here, each judged by the
    // answers the daemon serves of it (Waiting.js's reachable).
    function things(session) {
        return (rings[String(session?.address ?? "").toUpperCase()] ?? [])
            .filter(one => Waiting.reachable(session, one.answers ?? null));
    }
    // Every thing each session asks him that he hasn't put off, here or
    // by the daemon's hour, by its session's address, ringing or not:
    // what For You gives a place, where the bell reads `rings` alone. A
    // look that only shows him something and a run that ended blocked
    // ring for nothing, so asked beside a first neither stood anywhere
    // in For You (a session's look, 2026-12-12, laid beside its question
    // and found in no list).
    readonly property var asksStanding: {
        void reopenKind.revision;
        const by = {};
        for (const one of Object.values(reopenKind.held)) {
            if (one.kind === "want")
                by[String(one.address).toUpperCase()] = WantsLeft.everyAsked(one)
                    .filter(each => each?.putOff !== true
                        && !WantsLeft.isLeft(wantsLeft, one.address, each, one));
        }
        return by;
    }
    // What sessions asked him that the agents daemon keeps while each of
    // them is unheard (modules/agents's wants/kept.rs), as its want
    // records say them, the oldest first as it serves them: those he
    // hasn't put off, here or by the daemon's word. No session stands
    // behind one, moved, ended or on a machine that stopped, so For You
    // makes its row of the record alone (Now.qml's unheardRow); before,
    // what a session asked left his list for as long as its move took
    // (his desktop, 2026-12-15, seven minutes). With them, marked
    // `beyondReach`, what a session asks from a machine out of reach
    // past its ride (beyondAsking), whatever its record says of its
    // session: nothing can be handed that one either, and its ask left
    // his list at the ride's end for as long as its machine stayed out.
    readonly property var unheardAsks: {
        void reopenKind.revision;
        const beyond = beyondAsking === "" ? [] : beyondAsking.split(" ");
        const far = one => beyond.includes(String(one.address).toUpperCase());
        return Object.values(reopenKind.held).filter(one => one.kind === "want"
            && (one.unheard === true || far(one)) && one.putOff !== true
            && !WantsLeft.isLeft(wantsLeft, one.address, one, one))
            .map(one => far(one) ? Object.assign({}, one, { beyondReach: true }) : one);
    }
    // Those that ask him from a machine out of reach past its ride, by address, whose ask
    // stands on his list as a row made of its record: one he could act on while its machine
    // was in reach (Rides.js's hisInReach), or one the daemon says unheard, which judges
    // the same by the node's mark. Never one that only shows him something, listed out of
    // reach by its session (shownBeyondReach). Words, so the lists that read it are made
    // again when one comes or goes and not at a session's every move.
    readonly property string beyondAsking: running.concat(parked)
        .filter(session => asks(session) && session.reachable === false
            && !Shows.only(session.presence?.wants) && notReached(session) === 0)
        .filter(session => {
            const address = String(session.address ?? "");
            const served = wants[address.toUpperCase()];
            return served?.unheard === true
                || Rides.hisInReach(session, served?.answers ?? null, earlierOf(address));
        })
        .map(session => String(session.address).toUpperCase()).sort().join(" ")
    // His answer to one of them, `fields` naming its want with the value
    // he chose or his own words: the daemon keeps it and hands it on once
    // that session says the ask again, so it is asked, never steered at
    // a session nothing hears. `heard` is given what the daemon answered,
    // `{ kept }` or its refusal, null where it wasn't there to hear.
    function answerUnheard(address, fields, heard) {
        reopenKind.ask(Object.assign({ ask: "answer", address: String(address) }, fields),
            heard);
    }
    // Those of a session's that he can act on from here, each judged by
    // the answers the daemon serves of it, as `things` judges what rings.
    function standingHere(session) {
        return (asksStanding[String(session?.address ?? "").toUpperCase()] ?? [])
            .filter(one => Waiting.reachable(session, one.answers ?? null));
    }
    // For how many seconds, in tens, a thing a session asks keeps its row while its machine's
    // link is being made again, or 0: weighed as its first is (notReached), but by the
    // answers the daemon serves of that thing, and whatever its first is, since a session
    // whose first only shows him something may ask a question beside it.
    function besideNotReached(session, one) {
        if (session?.reachable !== false)
            return 0;
        const now = redialNow > 0 ? redialClock() : 0;
        return Rides.ridesOut(session, one?.answers ?? null, now,
            earlierOf(String(session.address ?? "")));
    }
    // Those he can act on from here and, for the minute of a redial, those he could before
    // its machine was marked out of reach: what For You gives rows beside a session's first
    // (ForYouHolds.qml's besideOf), so a link made again takes no such row and puts it back.
    function standingThrough(session) {
        return (asksStanding[String(session?.address ?? "").toUpperCase()] ?? [])
            .filter(one => Waiting.reachable(session, one.answers ?? null)
                || besideNotReached(session, one) > 0);
    }
    // The sessions with a thing asked beside their first that rides a redial, by address:
    // while one does, each is weighed again every ten seconds (`riding`), and the journal
    // is told as each begins to and as each no longer does, as it is of a first (ridden):
    // of one whose first only shows him something it said "left off" while a row stood.
    readonly property string riddenBeside: running.concat(parked)
        .filter(session => session.reachable === false
            && (asksStanding[String(session.address ?? "").toUpperCase()] ?? [])
                .some(one => one.beside === true && besideNotReached(session, one) > 0))
        .map(session => String(session.address)).sort().join(" ")
    property string riddenBesideSaid: ""
    onRiddenBesideChanged: {
        const { left, back } = Waiting.moved(riddenBesideSaid, riddenBeside);
        riddenBesideSaid = riddenBeside;
        for (const line of SessionLines.ridesBeside(left, wordsShown))
            console.info(line);
        for (const line of SessionLines.ridesBesideNoLonger(back, wordsShown))
            console.info(line);
    }
    // The one of a session's the bell last rang for, while that stands, and otherwise its
    // oldest that rings: what its notice says (pieces/Pi.qml).
    function rang(session) {
        const all = things(session);
        const kept = rung === "" ? undefined
            : all.find(one => WantRaisings.wantKeptBy(session?.address, one) === rung);
        return kept ?? all[0] ?? null;
    }
    // The wants the daemon says ring that ring for nothing here, their ask
    // being one he put off, by the daemon's name for each. Each is said
    // once in the journal, with why, as one he's looking at is (below):
    // a want that asked for him and made no sound left no line at all, so
    // a bell that failed read the same as one held on purpose (K205V7's
    // reading of his journal, 2026-12-11). One that rang, or stood before
    // the shell began, and was put off after says nothing. The line
    // says he put the ask off, in reach or out of it: one out of reach
    // would have rung for nothing either way, which the line for what
    // is left off what waits on him says by itself.
    readonly property var hushed: {
        void reopenKind.revision;
        const by = {};
        for (const one of Object.values(reopenKind.held)) {
            // Each with the name of the ask he put off it is held to
            // be, worked out here from the record in hand: asked again
            // where the line is said, of what another binding had made
            // of the same answer, it could be weighed against the
            // record before (a council, 2026-12-12).
            for (const thing of one.kind === "want" ? WantsLeft.hushed(one, wantsLeft) : [])
                by[String(thing.known ?? "")] = { thing: thing,
                    held: WantsLeft.leftAs(wantsLeft, one.address, thing, one) };
        }
        return by;
    }
    property var unrung: ({})
    onHushedChanged: {
        for (const known of Object.keys(hushed)) {
            // By its raising too: named anew by the daemon, one that
            // rang and was put off after said this line, and one said
            // already said it again (a council, 2026-12-12). And for
            // a few names of the ask he put off, where it counts no
            // raising (WantRaisings.js's wantHushed).
            const one = hushed[known].thing;
            const raising = WantRaisings.wantTold(one.address, one);
            // Or it went by the bell itself, as the bell asks (below):
            // its names are let go while another ask of its want stands
            // over it, and come up again still put off it said this
            // line, of an ask that had rung (a council, 2026-12-12).
            const rang = told[known] === true || (raising !== "" && told[raising] === true)
                || WantRaisings.wantWent(raisings, one.address, one);
            // One that stood before the shell began would have rung for
            // nothing, but not one raised over an ask heard here, as
            // the bell has it (below): asked of its want's stamp
            // alone, that one made no sound and left no line. Asked
            // before the line is counted, so no name of the few is
            // spent on a line never said.
            const stood = Date.parse(one.since ?? "") < began
                && !WantRaisings.wantOver(raisings, one.address, one);
            const line = WantRaisings.wantHushed(unrung, one, hushed[known].held,
                rang || stood);
            unrung = line.kept;
            if (line.says)
                console.info(SessionLines.wantBellUnrung(one.address, one.wants, wordsShown,
                    line.last ? "put off, last" : "put off"));
        }
    }
    // What the daemon serves of each session's want, by its address, whether it rings or not.
    readonly property var wants: {
        void reopenKind.revision;
        const by = {};
        for (const one of Object.values(reopenKind.held)) {
            if (one.kind === "want")
                by[String(one.address).toUpperCase()] = one;
        }
        return by;
    }
    // How many asks have gone by the bell that had not before: `told`
    // is written in place, so what reads it is asked again by this.
    property int wentBy: 0
    // The sessions, by address in capitals, an ask of whose he has had
    // while it stands: one that went by the bell since this shell
    // began, rung or held from ringing as one shown before him, come
    // up from beneath one that rang or said again by a start is, or
    // one he put off. For You asks it of a session whose end hold it
    // holds back: that to-do rises with no notice of its own only
    // where its session's ask was the hold's one notice
    // (WaitingOnYou.qml's hush; VV0WMB, 2026-12-17: "where the
    // session's `Needs you:` ask rang for it, that was the bell").
    // An ask that stood before the shell began rang for nothing here
    // and nothing kept says it rang in a shell before, so its session
    // is none of these: where it can't be told whether the ask rang,
    // the hold's own notice rings.
    readonly property string wantsNoticed: {
        void wentBy;
        return Object.keys(wants).filter(address => WantsLeft.everyAsked(wants[address])
            .some(one => wantHad(address, one))).sort().join(" ");
    }
    function wantHad(address, one) {
        if (one.putOff === true || WantsLeft.isLeft(wantsLeft, address, one, wants[address]))
            return true;
        // Gone by the bell as the bell itself asks it (onStoppedChanged),
        // and not as one that stood before the shell with nothing
        // raised over it since.
        const raising = WantRaisings.wantTold(address, one);
        const went = told[String(one.known ?? "")] === true
            || (raising !== "" && told[raising] === true)
            || WantRaisings.wantWent(raisings, address, one);
        return went && (!(Date.parse(one.since ?? "") < began)
            || WantRaisings.wantOver(raisings, address, one));
    }
    onWantsChanged: {
        let heard = raisings;
        let standing = [];
        const rows = [];
        const lets = [];
        for (const record of Object.values(wants)) {
            for (const thing of WantsLeft.everyAsked(record)) {
                // One the daemon keeps while its session is unheard goes
                // by the bell for nothing: its session rang for it before
                // it left, or it stood before the shell. Only heard, the
                // ask that session said again as it woke, under a new
                // count, read as raised over one heard, and rang for a
                // shell begun while the session was parked (a read for
                // DM2UB0, 2026-12-16); gone by, it is one a start says
                // again (WantRaisings.js's wantAgain).
                heard = record.unheard === true
                    ? WantRaisings.wantBelled(heard, record.address, thing)
                    : WantRaisings.wantHeard(heard, record.address, thing);
                standing = standing.concat(WantRaisings.wantNames(record.address, thing));
                rows.push(WantTurns.rowOf(record.address, thing));
                lets.push(WantTurns.letRow(record.address, thing));
            }
        }
        // What is kept of asks no record asks now is let go, the oldest
        // first, past the newest few; what one asks now is kept, and
        // the count of the lines said for each ask still put off.
        // Gathered in one pass: joined a session at a time, the list
        // was copied whole for each, at every change of any want.
        const held = [].concat(...Object.values(wantsLeft)
            .map(kept => WantsLeft.entriesOf(kept).map(entry => entry.known)));
        raisings = WantRaisings.wantsKept(heard, standing);
        told = WantRaisings.wantsKept(told, standing);
        unrung = WantRaisings.wantLinesKept(unrung, standing, held);
        // An answer of his come back, once weighed, is kept past its
        // ask's going as those are: an ask he answers leaves while his
        // answer is kept. Each the daemon let go whose ask stands is
        // kept while it does, and those that stood so as the first
        // shell to weigh them began are kept as weighed (letsStood).
        turnsKeep(WantTurns.rowsKept(letsStood(lets, true), lets));
        turnsPaired = WantRaisings.wantsKept(turnsPaired, rows);
    }
    // Whether Joel can act on a session's want from here (Waiting.js's reachable): one he
    // can't neither waits on him nor rings.
    function reachable(session) {
        return Waiting.reachable(session,
            wants[String(session?.address ?? "").toUpperCase()]?.answers ?? null);
    }
    // Those that ask but that Joel can't act on from here, by address, so the journal says
    // which wants were left off what waits on him and the bell: without it a far want gone
    // from For You reads the same as one never asked. Not one whose ask stands there as a
    // row of its record, its machine out of reach (unheardAsks), which is left off nothing
    // but the bell; one of those he put off is no such row, and is named here as before.
    readonly property string unreached: running.concat(parked)
        .filter(session => asks(session) && !reachable(session) && notReached(session) === 0
            && !unheardAsks.some(one => one.beyondReach === true && String(one.address)
                .toUpperCase() === String(session.address).toUpperCase()))
        .map(session => String(session.address)).sort().join(" ")
    // Said as each is left off and as each is no longer, back in reach or no longer asking, by
    // address, so a machine that flaps says only what moved rather than the whole list again.
    property string unreachedSaid: ""
    onUnreachedChanged: {
        const { left, back } = Waiting.moved(unreachedSaid, unreached);
        unreachedSaid = unreached;
        for (const line of SessionLines.leftOff(left, wordsShown))
            console.info(line);
        for (const line of SessionLines.noLongerLeftOff(back, wordsShown))
            console.info(line);
    }
    // A want the agents daemon served bearing a rehearsal's mark, which a watch of its
    // wants turned away, here or in Agents: said as a warning, once an ask between them
    // (Rehearsals.js's said), since the daemon serves a rehearsal's want as no want, and
    // a real ask wrongly marked is found by this line alone.
    function rehearsalKeptOff(record) {
        const line = Rehearsals.said(record, wordsShown);
        if (line !== "")
            console.warn(line);
    }
    // Whether what a session asks is left off what waits on him as a rehearsal's want
    // (Rehearsals.js's leftOut): its node and its presence's want both say rehearsal and
    // the daemon serves no want of it. Where the daemon serves one, it judged the session
    // no rehearsal, and his row shows: the shell judges nothing itself.
    function rehearses(session) {
        return Rehearsals.leftOut(session,
            wants[String(session?.address ?? "").toUpperCase()]);
    }
    // Those left off so, by address, so the journal says which asks never reached his
    // lists and why: without it a real ask wrongly marked reads the same as one never
    // asked. Until the daemon first answers a shell it serves no want, so one it would
    // serve a want of is left off till then, and said back as its want comes.
    readonly property string rehearsed: running.concat(parked)
        .filter(session => session.presence !== null
            && Waiting.asksJoel(session.presence, WaitingOnYou.standing) && rehearses(session))
        .map(session => String(session.address)).sort().join(" ")
    // Said as each is left off, and as each comes back into what waits on him with the one
    // cause that is true. One whose ask ended or was answered while left off says nothing
    // more: the line of its leaving stands as the record.
    property string rehearsedSaid: ""
    onRehearsedChanged: {
        const { left, back } = Waiting.moved(rehearsedSaid, rehearsed);
        rehearsedSaid = rehearsed;
        for (const line of Rehearsals.leftOff(left, wordsShown))
            console.info(line);
        const since = {};
        for (const session of running.concat(parked)) {
            const address = String(session.address);
            if (!back.includes(address) || !asks(session))
                continue;
            const why = Rehearsals.backSince(session, wants[address.toUpperCase()]);
            since[why] = (since[why] ?? []).concat([address]);
        }
        for (const why of Object.keys(since).sort()) {
            for (const line of Rehearsals.back(why, since[why].sort(), wordsShown))
                console.info(line);
        }
    }
    // Those that ring, the oldest want first, as `wanting` lists them, of those he can act on.
    readonly property var stopped: running.concat(parked)
        .filter(session => things(session).length > 0)
        .sort((a, b) => String(things(a)[0].since).localeCompare(String(things(b)[0].since)))
    readonly property var ringing: stopped.find(session => key(session) === rung) ?? null
    function key(session) {
        const one = rang(session);
        return one === null ? "" : WantRaisings.wantKeptBy(session?.address, one);
    }
    onStoppedChanged: {
        // What the window with the keys shows, read once a pass and only
        // for a want that is new: a file's read, so never in a binding.
        let cell = null;
        const stood = rungStood;
        for (const session of stopped) {
            for (const thing of things(session)) {
                const known = String(thing.known ?? "");
                // A raising told is the same ask under whatever name the
                // daemon serves it (WantRaisings.js's wantTold).
                const raising = WantRaisings.wantTold(session.address, thing);
                const beneath = WantRaisings.wantBeneath(raisings, session.address, thing);
                const over = WantRaisings.wantOver(raisings, session.address, thing);
                // Whether it went by the bell itself before, where its
                // names were let go while another ask of its want stood
                // over it (WantRaisings.js's wantWent).
                const went = WantRaisings.wantWent(raisings, session.address, thing);
                // Or as an ask its session's harness, started again, says
                // under a new count (WantRaisings.js's wantAgain), which
                // the one it last rang for is then kept by: by its want
                // and that count, so a bell held for his absence, the
                // lock, held notices or a call is spent as one rung is,
                // and sounds at no later start.
                const again = WantRaisings.wantAgain(raisings, session.address, thing);
                const carried = WantRaisings.wantCarried(raisings, session.address, thing, rung);
                // A notice is for what rang where he wasn't. One coming
                // up again, its ask back after its record left or said
                // again by a later start, for a session the window with
                // his keys shows, its own or a portal on its cell, is
                // let go, as a bell rings for nothing there: an ask he
                // answered in that window, said again by its session,
                // named the raising that rang and put its notice up a
                // second time. Not in a handler of `ringing`, which the
                // binding it would change cannot hear.
                const back = WantRaisings.wantBack(rung, carried, stood,
                    WantRaisings.wantKeptBy(session.address, thing));
                if (back)
                    cell = cell ?? focusCell();
                const rang = rung;
                rung = back && focusShows(session, cell) ? "" : carried;
                // What its notice says of an answer of his come back goes
                // with it to the name a later start gives its ask: kept
                // by the name it rang under, the notice stood on and
                // said no more why it is back.
                if (rang !== "" && rung !== "" && rung !== rang && rungTurn.key === rang)
                    rungTurn = Object.assign({}, rungTurn, { key: rung });
                // Gone by the bell, whatever comes of it below: what
                // comes up from beneath this one is asked of that. What
                // the journal is told of this one is asked of what was
                // kept before it went by.
                const before = raisings;
                raisings = WantRaisings.wantBelled(raisings, session.address, thing);
                const was = told[known] || (raising !== "" && told[raising]) || went;
                // Whether it is the next ask of a session only heard of,
                // read before it is told.
                const far = HeardOf.heardNext(farTold, session.address, thing);
                farTold = far.told;
                told[known] = true;
                if (raising !== "")
                    told[raising] = true;
                // Counted here, before an answer turned back is weighed:
                // that one too has gone by the bell from now.
                if (!was)
                    wentBy += 1;
                // An answer of his to it that its session turned back is
                // weighed first: it is the ask he answered, said again
                // or raised anew, and has the one bell (answerTurned).
                if (turnWeighed(session, thing,
                    () => focusShows(session, cell = cell ?? focusCell())))
                    continue;
                // And so is one the agents daemon let go, which stands
                // again at the raising it had (letWeighed).
                if (letWeighed(session, thing,
                    () => focusShows(session, cell = cell ?? focusCell())))
                    continue;
                if (was)
                    continue;
                // Its want never went by the bell and its sum did, under
                // another want of its session and kind: said with both
                // wants, whatever comes of its bell, since a start that
                // says an ask again under another start comes so, and is
                // judged as a new ask is (WantMoves.js's wantElsewhere).
                const under = WantMoves.wantElsewhere(before, session.address, thing);
                if (under !== "")
                    console.info(WantMoves.wantMoved(session.address, thing, wordsShown, under));
                // One that stood before the shell began rings for nothing,
                // but not one raised over a want that did: it bears that
                // want's stamp and came since (WantRaisings.js's wantOver).
                // One of a session this machine only hears of is weighed
                // by when it reached here: what such a session asks next
                // is heard of once its first has left, however long ago
                // it was raised (HeardOf.js's stoodBefore).
                if (HeardOf.stoodBefore(thing, began) && !over)
                    continue;
                // Nor is such a session's ask ever from beneath one that
                // went by the bell: it rings as the raising it is.
                const hushed = HeardOf.hushed(thing, beneath, again);
                // A panel's bare remainder is no raising, even from afar.
                const bare = WantRaisings.bareAfter(before, session.address, thing);
                if (hushed !== "" || bare) {
                    console.info(bare
                        ? WantMoves.bareSaid(session.address, thing, wordsShown, bare)
                        : SessionLines.wantBellUnrung(session.address, thing.wants,
                            wordsShown, hushed));
                    // One a start said again under another sum than the
                    // one that went by says both, so how often a start
                    // moves a sum is counted (WantMoves.js's sumWent).
                    const summed = again
                        ? WantMoves.sumWent(before, session.address, thing) : "";
                    if (summed !== "")
                        console.info(WantMoves.sumMoved(session.address, thing, wordsShown,
                            summed));
                    continue;
                }
                // He's looking at it: in its own window, or in a portal that
                // shows its cell, which a session of a room has no other way
                // to be looked at here (Joel, 2026-12-10: "cloud machines and
                // non cloud machines need to be treated the same"). Asked
                // of the window alone, a room's want rang while its words
                // stood before him, where a session's of this machine did not.
                // Under a layer of the shell's that holds his keys, or
                // behind the lock, he looks at neither (focusShows).
                cell = cell ?? focusCell();
                // The bell is asked for this raising from here, shown or
                // sounded: an answer turned back to it asks no second.
                raisings = WantTurns.asked(raisings, session.address, thing);
                if (focusShows(session, cell)) {
                    console.info(SessionLines.wantBellUnrung(session.address, thing.wants,
                        wordsShown, "shown"));
                    continue;
                }
                rung = WantRaisings.wantKeptBy(session.address, thing);
                // One that sounds, its sum gone by the bell under another
                // want before, is a pain of the bell's own, said in fixed
                // words for the machine's count (WantMoves.js's pain). A next
                // ask of a session only heard of says so as it goes by the
                // bell, so the hour counts them.
                const address = session.address;
                root.sounds(session, thing, bell => {
                    const pain = bell === "rung" ? WantMoves.pain(before, address, under) : "";
                    if (pain !== "")
                        console.info(WantMoves.painSaid(pain));
                    const line = far.next
                        ? HeardOf.nextSaid(bell, address, thing, wordsShown) : "";
                    if (line !== "")
                        console.info(line);
                });
            }
        }
        rungStood = rung !== "" && stopped.some(session => key(session) === rung);
    }
    // The sound of one thing a session asks him, new and not before him, and its line.
    // Never while notices are held, and Arrivals holds its card; nor while his desktop marks
    // him away, his screen is locked or his keys have been still an hour (Still.qml), when
    // the row stands as ever and only the sound is held.
    // An answer he didn't wait for makes its own softer sound, held the same way, where the
    // presence speaks of the want that rang (SessionLines' wantRung, of what the presence
    // says of that very thing: wantStood).
    // One free to sound is held while a call is on too (Joel, 2026-12-15: "silence the
    // bell in calls for sure"): it rang into four of his calls that day. The calls program
    // is asked only then, and what holds a sound is read again as it answers, since his
    // screen may have locked meanwhile. `heard`, where given, is told what became of it.
    function sounds(session, thing, heard) {
        const wants = SessionLines.wantRung(SessionLines.wantStood(session.presence, thing),
            thing.since);
        const sound = SessionLines.wantSound(wants, Options.sounds);
        const belled = () => SessionLines.wantBell(sound, Quiet.on, markedAway,
            SessionLines.shellSays(root.behindTheLock, root.stillAnHour));
        const said = bell => {
            if (bell !== "")
                console.info(SessionLines.wantSounded(bell, session.address, wants, wordsShown));
            // One that came behind the lock says so under its line,
            // whatever became of its sound, which the lock held unless
            // his mark or held notices did first: each is an ask no
            // window showed him, whose notice stands for his return.
            if (bell !== "" && focusSaw.locked)
                console.info(SessionWindows.keysSaid(focusSaw));
            // Kept beside its want, so a later bell for the same act
            // under another want is told as the pain it is.
            raisings = WantMoves.sounded(raisings, session.address, thing, bell);
            if (heard)
                heard(bell);
        };
        if (belled() !== "rung") {
            said(belled());
            return;
        }
        root.callAsked(ended => {
            const untold = WantRaisings.callUntold(ended);
            if (untold !== "")
                console.warn(untold);
            const bell = WantRaisings.wantBellInCall(belled(), ended);
            if (bell === "rung")
                Niri.spawn([Options.sounds.player, "--volume=0.5", sound]);
            said(bell);
            // What had the keys as it sounded, so a ring for a cell on his
            // screen can be told from one for a cell that wasn't.
            if (bell === "rung" && !focusSaw.locked)
                console.info(SessionWindows.keysSaid(focusSaw));
        });
    }
    // Runs the calls program `command` and tells `then` how it ended, as
    // its exit: -1 where a signal ended it, and null where it couldn't be
    // run at all, which Quickshell says by ending it unstarted. The cases
    // put their own in its place.
    property var asksCalls: (command, then) => callAsk.createObject(root,
        { command: command, then: then })
    Component {
        id: callAsk

        Process {
            id: ask

            required property var then
            property bool began: false

            running: true
            onStarted: began = true
            onRunningChanged: {
                if (!running && !began)
                    then(null);
            }
            onExited: (code, status) => then(status === 0 ? code : -1)
        }
    }
    // Asks the calls program whether a call is on and tells `then` how it
    // ended, once: 0 while one is and 1 while none is, by its own help.
    // One that runs and never ends is ended at the second look of its
    // patience and told as undefined, so a want's sound is never left
    // unmade and unsaid behind it.
    property var callAsking: []
    function callAsked(then) {
        const ask = { looked: false, told: false, process: null };
        ask.tell = ended => {
            if (ask.told)
                return;
            ask.told = true;
            root.callAsking = root.callAsking.filter(one => one !== ask);
            try {
                then(ended);
            } finally {
                if (ask.process?.running)
                    ask.process.running = false;
                ask.process?.destroy();
            }
        };
        root.callAsking = root.callAsking.concat([ask]);
        callPatience.start();
        ask.process = root.asksCalls([Options.sounds.calls], ask.tell) ?? null;
    }
    // Read by its case, that a calls program never answering ends.
    readonly property alias callTimer: callPatience
    readonly property int callSpan: 2000
    Timer {
        id: callPatience
        interval: root.callSpan
        repeat: true
        onTriggered: {
            // Those standing as this look began: one asked as another
            // ends here is new, and has its own two looks.
            const standing = root.callAsking;
            for (const ask of standing.filter(one => one.looked))
                ask.tell(undefined);
            for (const ask of standing)
                ask.looked = true;
            if (root.callAsking.length === 0)
                stop();
        }
    }
    // Whether he has said he's away from this desktop, as the node says of this machine's own
    // record (PiSource's markKind): false until a node has answered and while it says no
    // mark. A mark read stays as read while the node isn't answering.
    readonly property bool markedAway: {
        void PiSource.markKind?.revision;
        return SessionLines.markedAway(Object.values(PiSource.markKind?.held ?? {}), machine);
    }
    // Since when, in milliseconds, or 0 while he isn't: the mark holds the bell and the
    // knock, and a mode never holds unseen, so the margin's mark says it stands and Now's
    // row since when (pieces/MarkedAway.qml).
    readonly property real markedSince: {
        void PiSource.markKind?.revision;
        return SessionLines.markedSince(Object.values(PiSource.markKind?.held ?? {}), machine);
    }
    // Once Joel is in the window of what rang, he's been brought to it:
    // as his keys come to it, or as the last layer of the shell's over
    // it gives them back (onKeysLayerChanged). Not while a layer holds
    // them or his screen is locked, when the window beneath is not in
    // front of him; and his unlocking asks nothing, so a notice of what
    // came behind the lock stands at his return.
    function broughtTo() {
        const window = root.ringing?.window;
        if (window && !behindTheLock && keysLayer === ""
            && String(window.id) === String(Niri.current))
            root.rung = "";
    }
    Connections {
        target: Niri
        function onCurrentChanged() {
            root.broughtTo();
        }
    }

    // What's outside the shell asks of sessions: reopen, as the harness
    // hands over the sessions it restores (handedOver).
    IpcHandler {
        target: "sessions"

        function reopen(sessions: string): string {
            return root.handedOver(sessions);
        }

        // runsHere, for a check that has sessions given back and presses
        // Reopen Them All only once the shell reads none of them as running
        // here, since a walk is spent on one it still does: those among
        // `sessions`, pi's session ids parted by spaces, it reads so now.
        function runsHere(sessions: string): string {
            return JSON.stringify(sessions.split(" ").filter(id => id !== ""
                && root.running.some(one => one.here && one.presence?.session === id)));
        }

        // keepPlace, as the cutover asks it before moving a session onto
        // pi's host, by pi's session id.
        function keepPlace(session: string): string {
            return root.keepPlace(session);
        }

        // keepPlaceAsleep, as pi's host asks it before it closes the
        // window of a session it puts to sleep, by pi's session id.
        function keepPlaceAsleep(session: string): string {
            return root.keepPlaceAsleep(session);
        }

        // untakenFor, as opens-in-sessions.sh says a window it was asked
        // for found no sessions kitty to open in, one that opened nothing,
        // or one that didn't answer, with the ms it was started at and
        // which of those it was. untaken, as a script from before it said
        // which, still running across a switch, says it, until the next.
        function untakenFor(named: string, asked: string, cause: string): void {
            root.untaken(named, asked, cause);
        }
        function untaken(named: string, asked: string): void {
            root.untaken(named, asked);
        }

        // joinEnded, as join-ends.sh says the words that joined a session
        // another machine holds ended by themselves and badly: its
        // address, how they ended and its window's app id.
        function joinEnded(address: string, code: string, named: string): string {
            return root.joinEnded(address, code, named);
        }

        // kittyStarted, as the sessions kitty's unit says it started.
        function kittyStarted(): void {
            root.kittyStarted();
        }
    }

    // Whether a session's want is truly on Joel, rather than one its
    // presence mirrors from a file of things he can't do yet, or a
    // secret asked for, which is put to him elsewhere.
    // Nor is a rehearsal's want (rehearses): this is the one place that
    // leaves one out, so For You, its count, Now and the margin's pi, which
    // all read `wanting`, can't differ on it.
    function asks(session) {
        return session.presence !== null
            && Waiting.asksJoel(session.presence, WaitingOnYou.standing)
            && !rehearses(session);
    }

    // What a want is, in words after the session's name: "needs you",
    // the one phrase for waiting on Joel everywhere, and a yes or a stuck
    // run said within it (VKCF3Z, 2026-11-06), as the vocabulary has them.
    // `kind` is the want's kind, a question, a yes or a stuck run.
    function wanted(kind) {
        const said = Words.of("agents:wants").said ?? {};
        return String(said[kind] ?? said.question ?? "");
    }


    // A session's quest's whole title and its folder's name, as its record
    // says them: `questInfo.title` and the last part of `cwd`, as the
    // harness publishes them from #1006 on. A record from before then, as
    // a parked one's stays until it wakes, is named by its window's label,
    // cut short as it is.
    function named(presence) {
        const label = labelled(typeof presence.title === "string" ? presence.title : "");
        const title = presence.questInfo?.title;
        const cwd = typeof presence.cwd === "string" ? Viewers.unslashed(presence.cwd) : "";
        return {
            title: typeof title === "string" && title !== "" ? title : label.cut,
            folder: cwd !== "" ? cwd.slice(cwd.lastIndexOf("/") + 1) : label.folder
        };
    }

    // The label a session's record gives its window, "π - ", its quest's
    // name and " - " its folder, split at the last " - ", since a quest's
    // name may hold one and a folder's name hyphens. Only ever shown.
    function labelled(title) {
        const rest = title.startsWith("\u03c0 - ") ? title.slice(4) : title;
        const last = rest.lastIndexOf(" - ");
        return {
            cut: (last < 0 ? rest : rest.slice(0, last)).trim(),
            folder: last < 0 ? "" : rest.slice(last + 3).trim()
        };
    }

    // This boot, which a record's owner names the boot it began in, as
    // pi's source reads it.
    readonly property string bootId: PiSource.bootId

    // The kitty window a session runs in, { socket, window }, or null: as
    // the node says a held one's is, or as its record's terminal says. One
    // whose record names no terminal is held, its window the node's
    // (2026-11-06: 43 of the 53 running, and every one of them held).
    readonly property var kittySocket: /^unix:@kitty-(\d+)$/
    // The sessions' kitty listens on a path that names no pid, so its unit
    // writes the pid beside it (home.nix's sessions-kitty). Read again as
    // it's written, as windows come and as the unit says it started
    // (kittyStarted), since a unit started again makes its folder anew,
    // which a watch on the old file misses.
    readonly property string sessionsSocket:
        `unix:${Quickshell.env("XDG_RUNTIME_DIR")}/pi-sessions/kitty.sock`
    FileView {
        id: sessionsKittyFile
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/pi-sessions/kitty.pid`
        // Every read waits for the file, not only the first: once loaded,
        // a reload otherwise reads in the background and text() answers
        // the old pid meanwhile, so a kitty started again had its first
        // viewer refused (readKittyPid).
        blockAllReads: true
        printErrors: false
        watchChanges: true
        onFileChanged: root.readKittyPid()
        Component.onCompleted: root.readKittyPid()
    }
    // The pid last read, kept while the file says none, as while its unit
    // starts again and makes its folder anew, so another program's window
    // isn't taken for a viewer meanwhile: only a kitty that never wrote
    // one is judged by its windows' app ids alone (drawnHere).
    property string kittyPidRead: ""
    readonly property string sessionsKittyPid: kittyPidRead
    // Reads the pid file again, giving the pid it says now, or "" for
    // none, digits alone being a pid.
    function readKittyPid() {
        const pid = kittyPidNow();
        if (pid !== "")
            kittyPidRead = pid;
        return pid;
    }
    // A sessions kitty started, as its unit says once it has written its
    // pid (home.nix's sessions-kitty): its pid is read, a press told its
    // window may yet come of the kitty before is let go of it
    // (stillLostTo), a place kept for a kitty other than the one that
    // didn't take its viewer is asked for (viewKept), and each press let
    // go is told how its ask ended (lostTold). A unit started again
    // makes its folder anew, which the watch on the file misses, and its
    // kitty draws nothing till asked, so with Joel away and niri quiet
    // nothing else would ask.
    function kittyStarted() {
        readKittyPid();
        const lost = stillLostTo(sessionsKittyPid);
        viewKept();
        lostTold(lost);
    }
    // Each press told its window may yet come of a kitty other than the one
    // up now, as that kitty's gone with it, forgotten, so viewKept may ask
    // the new kitty for its viewer, and given back to be told (lostTold).
    // One whose kitty wasn't known is left to comingPatience. Only a press
    // told within comingPatience is given back, as viewerCame tells one:
    // one long past would meet Joel's next open of the launcher, whatever
    // he opens it for (tellOnOpen), and an ask no press held has none.
    // A refusal kept on the same give-up (refusedUntaken) goes with it:
    // the kitty that may have drawn the refused window under a pid read
    // wrong is gone, its windows with it, so one still listed is another
    // program's, and kept, a press would open nothing for answerPatience.
    function stillLostTo(pid) {
        const now = Date.now();
        const gone = Object.keys(stillSaid).filter(named =>
            (stillSaid[named].under ?? "") !== "" && stillSaid[named].under !== pid);
        const lost = gone.filter(named => (stillSaid[named].said ?? null) !== null
                && now - stillSaid[named].at < comingPatience)
            .map(named => ({ named, said: stillSaid[named].said }));
        for (const named of gone) {
            forgetStill(named);
            if (named in refusalKeptAt)
                forgetRefusal(named);
        }
        return lost;
    }
    // Each press stillLostTo let go is told its viewer was asked for again
    // where viewKept has just asked the new kitty for it, as its place was
    // kept again under the kitty before (keepAgain), its focus kept, as
    // untaken's would be (pressedAgain); otherwise that the ask is over,
    // its focus let go, so a viewer viewKept opens later can't take it.
    function lostTold(lost) {
        for (const { named, said } of lost) {
            const going = goingTo?.app === named ? goingTo : null;
            const again = attaching[named] !== undefined;
            console.info(`sessions: ${named}'s kitty started again, so the window it may `
                + "yet have drawn won't come; "
                + (again ? "it's asked for of the new one, " : "") + "its press is told");
            if (again) {
                pressedAgain(named, said, going);
                continue;
            }
            if (going !== null)
                goingTo = null;
            unhosted(said, said.startedInHost ? "startedUntaken" : "untaken");
        }
    }
    // The pid the file says now, read without taking it as the one
    // windows are judged by, so a read can't change what's running while
    // viewKept works through it (onRunningChanged asks it again).
    function kittyPidNow() {
        sessionsKittyFile.reload();
        const read = sessionsKittyFile.text().trim();
        return /^\d+$/.test(read) ? read : "";
    }
    // The pid of the kitty listening on a socket, as niri lists the windows
    // it draws by, or undefined where the socket says none.
    function kittyPid(socket) {
        if (socket === sessionsSocket)
            return sessionsKittyPid || undefined;
        return (kittySocket.exec(socket) ?? [])[1];
    }
    // The kitty window the node says a session is in, from its `window`.
    function kittyOfWindow(window) {
        return window && window.terminal === "kitty" && window.within && Number(window.id) > 0
            ? { socket: window.within, window: Number(window.id) } : null;
    }
    function kittyOf(presence) {
        const terminal = presence.terminal;
        return terminal && typeof terminal === "object" && terminal.driverId === "kitty"
            && terminal.scope && Number(terminal.value) > 0
            ? { socket: terminal.scope, window: Number(terminal.value) } : null;
    }

    // Each running session's record, { file, presence, kitty, opened, held },
    // as pi's source sorts the node's (PiSource.js), `opened` the app id its
    // window was opened with, where the node says it was (inSessions), or
    // "". A held session is in the window the node says joined its holder
    // last, or none, since its process has lost its own. Made again when the source sorts them
    // again or a window comes or goes, and kept as it was when nothing in
    // it did, so what reads it isn't told for nothing; a change moving only
    // whether sessions work is laid on its records in place (stir).
    property var live: []
    // Whether live, resting and ending have been made once, since each is
    // made again only when what it holds moves.
    property bool relived: false
    // Whether the node's sessions were heard once: set as the source first sorts them and
    // nowhere else. `relived` is set by a window's coming too (the windows daemon's first
    // answer), which says nothing of the node's sessions, so what reads a session not here
    // as one gone, as Super+S's line does of a cell, waits on this (council 000006 over
    // #8517).
    property bool heard: false
    // Each parked session's record, { file, presence, kitty, held }, as
    // `live` keeps the running ones'.
    property var resting: []
    // Each record of a session here that ended this boot, unparked, as
    // `resting` keeps the parked ones', with when it changed last.
    property var ending: []
    // Each list's copies as relive last made them, beside the entries they
    // were made from (Pi.keptBy), so only a session the node's change named
    // is copied again, and alike passes the rest at once. In plain objects,
    // so keeping them notifies nothing, with no prototype, so a session
    // keyed "__proto__" is kept as any other.
    readonly property var copied: ({ live: Object.create(null), resting: Object.create(null),
        ending: Object.create(null) })
    // Run inside the node's telling of a session's line (PiSource.qml's
    // resort), it says what it took in two parts while an opening listens:
    // working out what moved, and setting it, which runs every reader of
    // the lists there and then, less what a reader says of itself, with
    // who's present made again and its ask. Run from a window's line too,
    // inside no telling, it says neither there (Hearing.read).
    //
    // A change that moves only whether sessions work, and what of a
    // presence nothing reading the lists reads (PiSource.js's stirred),
    // sets no list: it is laid on what they hold, in place (stir), so each
    // reader finds it as it next reads and only the count of those working
    // is made again. The node tells such a change about as often as every
    // other together, and each had run every reader over every session: 8
    // to 28 ms of one turn in his openings of 17 and 18 Dec 2026, 35 ms
    // before a chord was heard.
    function relive() {
        const from = Hearing.reading();
        // It reads nothing but its record, which Pi.keptBy relies on.
        const kitted = record => {
            const kitty = kittyOfWindow(record.window);
            const kept = Object.assign({}, record, {
                kitty: record.here === false || record.held
                    ? kitty : kitty ?? kittyOf(record.presence),
                opened: String(record.window?.app_id ?? "")
            });
            delete kept.window;
            return kept;
        };
        const next = Pi.keptBy(PiSource.live, copied.live, kitted);
        const sleeping = Pi.keptBy(PiSource.resting, copied.resting, kitted);
        const ended = Pi.keptBy(PiSource.ending, copied.ending, kitted);
        // Only the list a change moved is set again, so what reads the
        // others isn't told: one session's step moving had made the 36
        // parked and 36 closed of Joel's 113 shown again (2026-11-09).
        // Compared in place rather than as text, since the text of his
        // sessions, about 280,000 characters, started a garbage
        // collection each time (as PiSource.js's alike says).
        const first = !relived;
        relived = true;
        const rests = first || !Pi.alike(resting, sleeping);
        const ends = first || !Pi.alike(ending, ended);
        const lives = first || !Pi.alike(live, next);
        const stirring = lives && !first ? Pi.stirred(live, next) : null;
        Hearing.read(() => "sessions' reliving after", from);
        const telling = Hearing.reading();
        const heard = next.concat(sleeping);
        joinedBy.held = Rides.joinedStill(joinedBy.held, heard);
        // A window's line makes them again too, with the node silent: what's held then
        // is no newer than its last word, so no clock is given.
        joinedBy.reached = Rides.reachedStill(joinedBy.reached, heard,
            node?.state === "not answering" ? Number.NaN : redialClock());
        const marks = heard.filter(record => record.reachable === false)
            .map(record => `${record.file}@${record.presence?.unreachableSince ?? ""}`).join(" ");
        if (marks !== redialMarks) {
            redialMarks = marks;
            redialTick();
        }
        if (rests)
            resting = sleeping;
        if (ends)
            ending = ended;
        if (stirring !== null) {
            stir(next, stirring);
        } else if (lives) {
            const by = {};
            for (const record of next) {
                for (const address of record.presence.addresses)
                    by[address] = record.presence;
            }
            present = by;
            live = next;
            ask();
        }
        Hearing.read(() => "sessions' telling after", telling);
    }
    // Lays on the lists, in place, what `next` says of the sessions at `moved` in `live`,
    // each moved only as PiSource.js's stirredAlone says: its presence and when it
    // changed, on its record, on its row among those running, which those wanting him
    // hold too, and under each address it's present by. Nothing is set, so no reader of
    // them runs but the count of those working (`stirs`), and the record kept for its
    // entry is the one `live` holds, so the next change finds it the same thing.
    function stir(next, moved) {
        const now = new Map();
        for (const at of moved)
            now.set(live[at].presence, next[at]);
        for (const row of running) {
            const made = now.get(row.presence);
            if (made !== undefined)
                Object.assign(row, { presence: made.presence, changed: made.changed ?? 0 });
        }
        for (const at of moved) {
            const kept = live[at];
            const made = next[at];
            for (const address of made.presence.addresses)
                present[address] = made.presence;
            Object.assign(kept, { presence: made.presence },
                made.changed === undefined ? {} : { changed: made.changed });
            copied.live[kept.file].made = kept;
        }
        stirs += 1;
    }

    // niri's windows as the windows daemon serves them, each its record
    // (SessionWindows.js says which fields Sessions reads), kept through a
    // gap in the daemon, as what it last said still stands.
    Daemon {
        id: windowsDaemon

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/windows.sock`
        kind: "window"
        answersWhole: true
        onHeard: (changed, gone) => root.windowsHeard(changed, gone)
    }
    readonly property var windowsFrom: windowsDaemon

    // niri's windows by the process drawing them, and by the app id each was
    // opened with, oldest first, for
    // `running`. They're made again only when a window comes, goes or
    // moves, rather than for every change to a session and looked through
    // for every session, which with a hundred sessions made a hundred lists
    // a change; a retitle, or the focus moving, makes nothing again.
    property var niriWindows: SessionWindows.indexed([])
    // The records `niriWindows` was made from, by key, with no prototype,
    // as the daemon holds them, so a key "constructor" is a record's.
    property var windowsKept: Object.create(null)
    function windowsHeard(changed, gone) {
        let came = gone.length > 0;
        let moved = came;
        for (const key of changed) {
            const record = windowsDaemon.held[key];
            came = came || !(key in windowsKept);
            moved = moved || SessionWindows.moved(windowsKept[key], record);
        }
        if (!moved)
            return;
        windowsKept = Object.assign(Object.create(null), windowsDaemon.held);
        niriWindows = SessionWindows.indexed(Object.values(windowsKept));
        // A window that comes or goes can be a session's ending, or a
        // kitty's windows changing, the sessions' kitty started again among
        // them.
        if (came) {
            readKittyPid();
            relive();
            ask();
        }
    }

    // niri's windows by the process drawing them, each kitty's oldest first.
    function kittyWindows() {
        return niriWindows.pids;
    }

    // A session's niri window: the one niri lists by the app id its window
    // was opened with (`opened`), or a hosted one's viewer by its own
    // (viewerOf), since kitty's own ids mean nothing to niri; of several
    // opened with one app id, the one its kitty draws. A window
    // opened without one, before the shell named them or by Joel by hand,
    // is the one window of the kitty it runs in, or of a
    // kitty drawing several, the nth of kitty's as niri's nth of that
    // kitty's, each newer than the last, once kitty has said which of its
    // windows holds the session and has as many as niri shows. That ranking
    // goes wrong as windows come and go, so it's only for windows with no
    // app id, and goes once every session's window has one. Without the
    // windows by app id, as for a parked or closed session, whose lists
    // needn't be made again each time niri's focus moves, the windows
    // daemon's are looked through.
    function windowOf(record, kitties, opened) {
        const named = record.opened || viewerOf(record.presence);
        const kitty = record.kitty;
        const pid = kitty ? kittyPid(kitty.socket) : undefined;
        // A viewer's window, or any session's in the sessions' kitty, is
        // one that kitty drew, never another program's of the same app id
        // (drawnHere).
        const checked = String(named).startsWith("pi-hosted.") || kitty?.socket === sessionsSocket;
        const ours = window => !checked || drawnHere(window);
        if (named !== "" && opened)
            return SessionWindows.named((opened[String(named)] ?? []).filter(ours), pid);
        if (named !== "")
            return SessionWindows.named(Object.values(windowsKept)
                .filter(window => window.opened === named && ours(window))
                .sort((a, b) => a.id - b.id), pid);
        const windows = pid ? kitties[pid] ?? [] : [];
        if (windows.length === 1)
            return windows[0];
        const listed = ranks[kitty?.socket ?? ""];
        if (!listed || listed.windows !== windows.length || listed.of[kitty.window] === undefined)
            return null;
        return windows[listed.of[kitty.window]];
    }

    // What each kitty with several windows, one of them a session's with no
    // app id, says of them: how many, and in which of them each of its
    // windows sits. Asked again only when niri's windows of that kitty
    // change, one kitty at a time.
    property var ranks: ({})
    property var asked: ({})
    property var asking: []
    function ask() {
        const kitties = kittyWindows();
        const sockets = {};
        for (const record of live) {
            if (record.kitty && record.opened === "")
                sockets[record.kitty.socket] = true;
        }
        for (const socket in sockets) {
            const pid = kittyPid(socket);
            const windows = pid ? kitties[pid] ?? [] : [];
            const seen = windows.map(window => window.id).join(" ");
            if (windows.length > 1 && asked[socket] !== seen && !asking.includes(socket)) {
                asked[socket] = seen;
                asking = asking.concat([socket]);
            }
        }
        if (!lister.running && asking.length > 0) {
            lister.socket = asking[0];
            lister.running = true;
        }
    }
    Process {
        id: lister
        property string socket
        command: ["kitten", "@", "--to", socket, "ls"]
        stdout: StdioCollector {
            id: listing
            onStreamFinished: root.ranked(lister.socket, listing.text)
        }
        onExited: {
            root.asking = root.asking.filter(socket => socket !== lister.socket);
            Qt.callLater(root.ask);
        }
    }
    function ranked(socket, text) {
        let windows;
        try {
            windows = JSON.parse(text);
        } catch (e) {
            return;
        }
        if (!Array.isArray(windows))
            return;
        // The hidden window that keeps the sessions' kitty running between
        // sessions (home.nix's sessions-kitty) is one niri never lists, so
        // it's left out, or every window after it would be taken for the
        // next one niri has.
        const shown = windows.filter(window => window.wm_class !== "pi-sessions-kept");
        const of = {};
        shown.sort((a, b) => a.id - b.id).forEach((window, rank) => {
            for (const tab of window.tabs ?? []) {
                for (const inside of tab.windows ?? [])
                    of[inside.id] = rank;
            }
        });
        const next = Object.assign({}, ranks);
        next[socket] = { windows: shown.length, of: of };
        ranks = next;
    }

    // The machine's mycelium node, for the realm the machine is in, as pi's
    // source keeps it: the realm's name and this machine's, which the node
    // names each session's machine by.
    readonly property string realm: PiSource.realm
    readonly property string machine: PiSource.machine
    function machineByNode() {
        return PiSource.machineByNode();
    }

    // The node's sessions, as pi's source holds them (PiSource.qml): its
    // socket, its link, and the folder of parked sessions' markers. Sorted
    // again as the source sorts them, into the windows they run in here.
    readonly property string nodePath: PiSource.nodePath
    readonly property var node: PiSource.node
    Connections {
        target: PiSource
        function onSorted() {
            root.relive();
            root.heard = true;
        }
    }

    // Wakes a parked session by asking the node, on the connection kept to
    // it, to steer it with nothing but the act: the node writes the wake
    // file of the holder keeping it here, which starts it again in its
    // window with its steer inbox read, so words left there first reach it
    // as it wakes (mycelium's PROTOCOL.md, its steer). One the node can't
    // wake, parked on another machine, is said by `unsteered` with the
    // node's reason; one parked here with no holder this boot is reopened
    // where it left off (reopensUnwoken). One asleep in pi's host with
    // no window is viewed instead, since viewing it is what wakes it there
    // and the node's wake reaches only a holder's file: five such sleepers
    // on 14 November had their wake file in the host's own folder, which
    // the node refuses. It opens where its window was as it went to sleep
    // (keepPlaceAsleep), on Joel's own workspace too since he asked for it,
    // or where niri opens one when no place was kept. One a holder keeps
    // has its place marked asked, since every caller here is Joel's own
    // act (a quest's Return, a Go To) or the walk's, which marks it too
    // (wakeReopened), so its window opens there as it
    // wakes (Viewers.viewersDue); a wake nobody here asked for, the node's
    // or a restart's, opens none.
    // `unasked` for the walk's wake (wakeReopened), which a handover makes
    // too, with Joel nowhere near: it's said to no one and takes no focus.
    // `shown` for a Go To's of one with no window here, an Ostiole
    // installed: once the node says it took the wake a new ostiole opens on
    // it (portalOn), which waits for the cell to run. Its place is marked
    // unasked as the wake is sent, an earlier ask of it too, so no window
    // of its own opens beside, whichever the node tells first, its answer
    // or the cell running; a wake refused puts that ask back. The ostiole
    // takes the focus only where his keys have not moved since the press
    // (keysWent): a layer that had them and gave them back, as the talk
    // line does, moved nothing, and one taken since, which he types in,
    // did,
    // and the answer came within a Go To's wait (goToPatience): else it
    // opens without the focus, said to the journal, since he went on to
    // other work and a press is never met with nothing. One no
    // holder keeps this boot is reopened as any is (reopensUnwoken), in a
    // window of its own. "walk" for his Reopen Them All's with one
    // installed (wakeReopened): its place is left unasked, as that walk
    // marked it, and no ostiole opens on it, his press having opened one
    // for them all; one no holder keeps is then reopened held, in no
    // window.
    function wake(session, unasked, shown) {
        if (wokenByViewing(session)) {
            readKittyPid();
            const id = String(session.presence?.session ?? "");
            const into = sleptPlace(id);
            const named = viewerOf(session.presence);
            const pressed = unasked !== true;
            // Joel's press, said as Go To's is: refused (disowned), keeping
            // where it slept for the press that can open it once that
            // window closes; held back while its viewer comes (heldBack);
            // or told if no kitty takes it (untaken). The walk's, refused,
            // keeps its place too, said to no one.
            if (pressed ? disowned(named, session) : refusedOwn(named)) {
                console.info(`sessions: ${id} not woken, its own refused`);
                return;
            }
            // Nor while the kitty that didn't answer for it may yet draw it
            // (stillHeld), keeping where it slept too: let go, nothing would
            // open it there once the hold lapses. Joel's press is told it may
            // yet come (heldBack).
            if (stillHeld(named)) {
                if (pressed)
                    heldBack(session.address, named, session);
                else
                    console.info(`sessions: ${id} not woken, as the kitty that didn't answer `
                        + "for it may yet draw it");
                return;
            }
            if (keptPlaces[id] !== undefined) {
                const kept = Object.assign({}, keptPlaces);
                delete kept[id];
                keepPlaces(kept);
            }
            if (!pressed || !heldBack(session.address, named, session))
                view(session, into, pressed);
            return;
        }
        const id = String(session?.presence?.session ?? "");
        if (shown !== true && keptPlaces[id]?.slept === true)
            keepPlaces(Object.assign({}, keptPlaces, { [id]: Object.assign({}, keptPlaces[id],
                { at: Date.now(), asked: shown !== "walk" }) }));
        // One at a name out of an address's shape is no session to wake,
        // as one with no address is: nothing is sent, and no row is told
        // a wake was refused.
        const upper = PiSource.capitals(session?.address);
        if (upper === "")
            return;
        const marks = asked => keepPlaces(Object.assign({}, keptPlaces, { [id]: Object.assign({},
            keptPlaces[id], { asked }) }));
        const askedBefore = shown === true && keptPlaces[id]?.asked === true;
        if (askedBefore)
            marks(false);
        const sent = Date.now();
        const from = root.keysAt();
        PiSource.steer(upper, { act: "wake" }, answer => {
            if (reopensUnwoken(session, answer, shown === "walk")
                || !steered(upper, answer, "wake")) {
                if (askedBefore && keptPlaces[id] !== undefined)
                    marks(true);
                return;
            }
            if (shown !== true)
                return;
            const waited = Date.now() - sent;
            portalOn(session, waited >= goToPatience
                ? `its wake answered ${Math.round(waited / 1000)} s after the press`
                : root.keysWent(from) ? "the focus moved since the press" : "");
        });
    }
    // Reopens where it left off one parked here that the node says no
    // holder keeps this boot, as when the holder died or the machine started
    // again, since nothing else will ever wake it and Joel asked for it:
    // left to the node's refusal alone, it stayed asleep, said only on the
    // launcher's foot. Only that refusal, and only here, since one a holder
    // still keeps, or one on another machine, opened again here would be
    // the same session run twice. Whether it does is answered.
    // The node says why only in words, so its refusal is known by them
    // (mycelium's steer_here); any other refusal is said as it was.
    // `held` for his Reopen Them All's with an Ostiole installed, which
    // opens no window: it's begun held, through the node, and so said.
    readonly property string unheld: "isn't parked with a holder to wake it this boot"
    // Each session reopened so, by its id, with when, so a second Wake
    // before pi is up opens no second: held until it runs here, or for
    // unwokenPatience, far past the slowest pi to load its log.
    property var unwokenReopening: ({})
    readonly property int unwokenPatience: 300000
    // One nothing holds whose record names no fence it can come back under
    // is left asleep and said by this, not as the node's refusal, which
    // blames only its missing holder (#5901's F16).
    signal unfenced(var session)
    function reopensUnwoken(session, answer, held) {
        const id = String(session?.presence?.session ?? "");
        const why = String(answer?.error?.message ?? "");
        // Only one whose presence names its fence: "none" reopens as it
        // is, and "fence" or "strict" with that word as its PI_SANDBOX, in
        // the reopened pi's own environment alone, so it never comes back
        // looser than it ran; a stage's listing by id keeps it fenced too
        // (the harness's fence-stage.ts). The word is the session's own, so
        // it only ever tightens; any other is left asleep (ISXEG8, 20 Nov
        // [0d92dfe3]) and said as one it might bring back unfenced. And
        // only an id that's a plain word, as handedOver holds it, since
        // it's said in a shell's words.
        const fence = session.presence?.fence;
        const fenced = fence === "fence" || fence === "strict";
        if (!Reopening.plainId(id) || session.here === false || !why.endsWith(unheld))
            return false;
        const upper = String(session.address).toUpperCase();
        if (running.some(one => one.here && one.presence?.session === id)) {
            Report.say(`left ${upper} alone, which runs here already`);
            return true;
        }
        if (fence !== "none" && !fenced) {
            Report.say(`left ${upper} asleep, whose record names no fence it can come back under`);
            unfenced(session);
            return true;
        }
        const asked = unwokenReopening[id];
        if (asked !== undefined && Date.now() - asked < unwokenPatience) {
            Report.say(`left ${upper} alone, which is reopening`);
            return true;
        }
        unwokenReopening = Object.assign({}, unwokenReopening, { [id]: Date.now() });
        const quest = session.presence?.questInfo?.id ?? session.presence?.quest ?? "";
        // Only its own session file, never one started afresh; with none,
        // or no folder to open it in, it's said as the refusal was.
        resume(id, String(quest), String(session.folder ?? ""), () => {
            const left = Object.assign({}, unwokenReopening);
            delete left[id];
            unwokenReopening = left;
            Report.say(`couldn't reopen ${upper}: no session file or folder of its own`);
            unsteered(session, why, "wake");
        }, { done: cwd => Report.say(`reopened ${upper}, which nothing held, in ${cwd}`
                + (fenced ? `, under its fence, ${fence}` : "")),
            env: fenced ? { PI_SANDBOX: fence } : null, held: held === true });
        if (held === true)
            console.info(`sessions: ${Viewers.idSaid(id, wordsShown)}, which nothing held, `
                + "is reopened with no window, since his press reaches it in the ostiole");
        return true;
    }
    // Go To on `session`, waking `resting` first, its parked record, when
    // it's parked. One only viewing wakes is left to goTo's own viewer,
    // which opens where Joel is and takes focus: wake's would open where it
    // slept, unfocused, and hold goTo's off while it came. Agents' Go To,
    // What's On's and For You's Deal With It all go through here. Whether it
    // went, as goTo says, or woke one parked here, since that wake opens
    // an ostiole on it once the node takes it (wake), or with no Ostiole installed
    // opens its own window here, which goTo can't yet see. One woken on another
    // machine opens its window there, which takes Joel nowhere, so only
    // goTo's answer counts for it, and a can't-go is said rather than hidden.
    function wakeToGo(resting, session) {
        const woke = Boolean(resting) && !wokenByViewing(resting);
        // This press is stamped before the wake, which a node out of reach
        // refuses at once (PiSource's steer), so that refusal is told as
        // this press's, never judged by the press before it (#6519's fifth
        // round); goTo keeps that stamp rather than making another.
        const pressed = woke ? { address: String(session.address ?? ""), at: Date.now() }
            : undefined;
        const refusedBefore = root.wakesRefused;
        // While the wake is asked the press is still deciding, so a refusal
        // told inside it is held (SessionRow.refusalTold) until goTo says
        // whether this press went (#6519's twelfth round); goTo's own stamp
        // ends it.
        // Its wake shows it in an ostiole only where it has no window here
        // to raise, one the windows daemon still names that niri no longer
        // lists being none, and the cell pressed is the one woken, never
        // another that goes by its address.
        const windowed = resting?.window ? root.listedNow(resting.window)
            : woke && windowHere(resting);
        const shown = woke && resting.here !== false && !windowed
            && portalRuns().length > 0
            && String(resting.presence?.session ?? "") === String(session.presence?.session ?? "");
        if (woke) {
            root.goneTo = Object.assign({ deciding: true }, pressed);
            wake(resting, false, shown);
        }
        // One refused at once, by a node out of reach, was said as it was refused, so
        // it didn't go (#6519's tenth round); one refused later still counts, since
        // the wake was asked and its why comes to the foot.
        const refusedAtOnce = root.wakesRefused !== refusedBefore;
        // A session woken here reopens by its wake, so what goTo can't open meanwhile is
        // nothing refused, and isn't said as a press that did nothing (waking).
        root.waking = woke && resting.here !== false ? String(session.address ?? "") : "";
        const went = goTo(session, pressed, shown);
        // Gone, Joel types where it took him, so the wake's late refusal is
        // held for his next opening (SessionRow.refusalTold; #6519's F166).
        if (woke && went)
            root.goneTo = Object.assign({ went: true }, pressed);
        const wakes = root.waking !== "" && !refusedAtOnce;
        root.waking = "";
        // One refused at once that didn't go is this press's to answer, now
        // that goTo has had its say.
        if (woke && refusedAtOnce && !went)
            wakeRefusedAtOnce(session);
        return went || wakes;
    }
    // A Go To's wake refused while its press decided, which then didn't go,
    // so Agents opens the launcher on the why it held, once for that press.
    signal wakeRefusedAtOnce(var session)
    // How many wakes the node has refused, counted as each is told
    // (steered), so wakeToGo knows one refused before its wake() returned.
    property int wakesRefused: 0
    // The session a Go To is waking, while goTo runs for it, so its refusals go unsaid.
    property string waking: ""
    // The session Go To was last asked for, and when, so a refusal can tell one Joel just
    // pressed for from one that came of no press, a walk's or a start's (Agents' refusedGoing).
    property var goneTo: ({ address: "", at: 0 })
    // Joel was at the session `address` from here: he went to it, or said
    // or answered something to it. He has been brought to what rang
    // there, so its notice is let go (WantRaisings.js's wantVisited).
    // Nothing he put off or cleared is brought back by it: only what an
    // ask says being new does (WantsLeft.js).
    signal visited(string address)
    function visit(address) {
        const upper = PiSource.capitals(address);
        if (upper === "")
            return;
        rung = WantRaisings.wantVisited(rung, upper);
        raisings = WantTurns.visited(raisings, upper);
        visited(upper);
    }
    // Whether `session` sleeps in pi's host with no window, which only
    // viewing it wakes.
    // A window only the windows daemon's index names, which niri, its list
    // trusted, no longer lists, is none, as Go To and the walk read it.
    function wokenByViewing(session) {
        return !!session?.presence?.hosted && !root.listedNow(session.window)
            && Viewers.parkedHere(session);
    }
    // Where the session pi knows as `id` had its window as it went to
    // sleep, while that workspace is still there, or null.
    function sleptPlace(id) {
        const place = keptPlaces[id];
        const workspace = place ? (Niri.workspaces ?? {})[place.workspace] : undefined;
        return workspace ? { workspace: workspace.id, column: place.column ?? null } : null;
    }
    // Each running session's record, by every address it answers to.
    property var present: ({})
}
