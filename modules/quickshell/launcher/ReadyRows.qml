pragma ComponentBehavior: Bound
// One place's rows as its daemon serves them ready (ready-rows.md, the ready-row form): held
// over one socket kept open, each record as the crate's Kept wraps it, `{ key, kind: "row", row
// }`, placed by its `order` as a change names it and never sorted, and made into what the place
// draws once a change to it, never once an ask (Joel, 2026-11-10: "the daemons need to be the
// data layer, and they need to serve the launcher"). What reads the clock, a time at a row's
// side or in its drawer, is worded here (ReadyRows.js), and only the rows that say one are made
// again as the minute turns, and only while they're drawn. Records of other kinds the place
// watches beside its rows, a summary, a head or a drawer served apart, are held by key and never
// placed. A row is made as every place's are by `thing`, its served acts its verbs, which ask
// back on the same socket, copy, open a link or step within the launcher, so a place moving
// onto it keeps no act of its own. Long because holding, placing, making and acting all read
// the one map of what's held, as a change remakes only the rows it touched: split, each part
// would be handed the others' state and a change would cross them all.
import QtQuick
import Quickshell
import qs
import KeyTimes
import "FirstRead.js" as FirstRead
import "Found.js" as Found
import "ReadyRows.js" as Ready
import "SearchStands.js" as SearchStands
import "ActForms.js" as Forms
import "Moved.js" as Moved
import "Presented.js" as Presented
import "KeysServed.js" as KeysServed
import "ActsSaid.js" as ActsSaid
import "Beneath.js" as Beneath
import "Thrown.js" as Thrown
import "../Confirm.js" as Confirm
import "../Fuzzy.js" as Fuzzy

Scope {
    id: ready

    // The daemon's socket, and the place its rows are watched for.
    required property string socket
    required property string place
    // Which daemon serves them, by its socket below the runtime folder (KeysServed.servedBy), so
    // every key it serves comes in as KeysServed.keyServed keys it: a `program:` key whole only
    // from the programs daemon.
    readonly property string servedBy: KeysServed.servedBy(ready.socket,
        Quickshell.env("XDG_RUNTIME_DIR") ?? "")
    // The kinds of record watched beside the rows, as `summary`.
    property var beside: []
    // What else narrows the watch, as the daemon reads it.
    property var watching: ({})
    // What the daemon makes the rows of, held until it changes, as Daemon.qml's settings says.
    property var settings: null
    // Another place's connection its rows come over, as Asks' come over Passwords' where its
    // daemon answers them, so one daemon is watched once: set, no connection of its own is
    // made, and what that one hears is taken as its own would be.
    property var over: null
    // What an act's ask is sent as, `(key, ask)` to the ask, as Asks says how long its line was
    // shown; by default the ask as served.
    property var stamp: null
    // What an act withheld or refused names its row by, `(key)` to a name, as Asks names only
    // that an ask is hidden while the screen is shared; by default the name as served.
    property var toldAs: null
    // Why an act the stamp withheld wasn't sent, `(key)` to its words or undefined, as Asks
    // says the share withholds a yes; by default that it wants Joel's own key press.
    property var whyWithheld: null
    // Whether an act refuses a walk from outside itself, `(act)` to true, as Asks withholds a
    // yes in its own words; such an act, and a row whose Return does it, is left to run for
    // a walk and be told, never offered (Reached.js's hisAlone). By default none does.
    property var walkWithheld: null
    // The keys of rows the place is about to draw more of, its selected row's, so the daemon
    // reads their drawers and inside rows only while they're ahead (ready-rows.md's Notes).
    property var ahead: []
    // The keys of the drawers served apart rather than in their rows that are watched ahead
    // while the place is live: those of the rows beside the one last drawn and inside it. Their
    // kernel counts move on every read, so they're told only while they can be reached, never to
    // every watcher of the place (VKCF3Z, 2026-11-12, d136b0dd), and a key to the next row, or a
    // step into it, finds its drawer held, so it comes in its own frame rather than a round trip
    // after its row (bcbe9a24).
    property var drawersAhead: []
    // Whether it's watched: false where there's no runtime folder, as in
    // a test with no session, so nothing is asked of a socket never made.
    property bool active: !!Quickshell.env("XDG_RUNTIME_DIR")
    // Whether the rows are watched now, as Daemon.qml's `live`: a place
    // whose daemon reads only while watched, as Heat's reads its sensors
    // each second, is live only while it's seen, and keeps its rows held
    // meanwhile. `paced` waits a watch begun by a key on the next frame.
    property bool live: true
    property var paced: null
    // Whether what it held stays through a gap in the daemon, as Daemon.qml's: a place whose
    // records may not be Joel's to see once it answers again, as Google's, lets them go.
    property bool keptThroughGap: true
    // Whether what it makes is drawn now, so a row saying a time is said
    // again as the minute turns: the place's launcher open.
    property bool drawn: false
    // What the place makes of a row, given the row the record holds and the
    // record's key; by default the row as served.
    property var make: (row, key) => row
    // A place's own make of an act, `(key, act, row)` to its row, else null: Agents' Talk
    // asks for words before its ask is sent, which no served act form says.
    property var actMade: null
    // A place's own make of a row's drawer, `(row)` to its drawer, for a row saying only
    // `drawer: true` as its row holds all its drawer says: Emoji's, so 1,914 drawers aren't
    // held for the one shown (EmojiDrawer.js).
    property var drawerMaker: null
    // Whether a row's acts come before the rows inside it among its verbs, the first of those
    // set apart, as a Wi-Fi network's Connect It and Forget It come before its Signal, so it
    // always holds its parts (2026-11-13); otherwise a row stepping into rows holds only those.
    property bool insideAfterActs: false
    // What each row's streamed ask last said of how it's going, by its served key, so the row
    // says it in the foot (ready-rows.md's `streams`), let go as the launcher closes; and the
    // words a row's act asks for under way, `{ key, sent }`, so a step out of them before the
    // last is sent lets every answer go and says so (ready-rows.md's `fields`). `refilling` is
    // set while one field gives way to the next, so that step is never taken for leaving.
    property var saying: ({})
    property var filling: null
    property bool refilling: false
    // How many streamed asks each row has made, so the answers of one given way to a newer
    // are let go, as the daemon gives it way.
    readonly property var asksMade: ({})
    // The place's provider, which makes its rows as every place's are (`thing`) and holds what
    // an act asks drawn until it's done. Not named `provider`, which would hide the place's own
    // id of that name inside its ReadyRows.
    property var maker: null

    // Each record by its key, as the daemon last said it, and its state. Over another place's
    // connection, only this place's own records, copied as they change (`tookOver`), so that
    // place's records changing reads as nothing here.
    readonly property var link: over ?? daemon.item
    readonly property var held: over === null ? (link?.held ?? ({})) : heldOver
    property var heldOver: ({})
    readonly property string state: link?.state ?? "starting"
    // The rows' keys in their order, a new list each change.
    property var keys: []
    // Counts the changes, so a binding reading `rows()` is told of each.
    property int placings: 0
    // Each row as last made, by key, made again only once its record
    // changes or its time is said anew.
    readonly property var made: ({})
    // Each row as it was served when it was last made, by key, so one told
    // again with only its order moved keeps what was made (Moved.js).
    readonly property var madeFrom: ({})
    // The acts served in a form the launcher refuses, by key, each
    // journalled once (ActForms.js's misformed).
    readonly property var misformed: ({})
    // Which row names each drawer served apart, by the drawer's key, so
    // the row is made again once its drawer changes.
    readonly property var drawers: ({})
    // The act keys each row has served more than once, by the row's key, so they're told apart
    // for as long as it's held (ReadyRows.js's actKeys).
    readonly property var repeats: ({})
    // The rows that say a time, by key, each saying how often it says a
    // new one, "minute" or "day" (ReadyRows.js's ticks), and how many say
    // one at all and how many each minute, so a binding is told.
    readonly property var ticking: ({})
    property int timed: 0
    property int eachMinute: 0
    // The day the rows were last said on, so those saying a day are said
    // again once it turns.
    property string saidOn: Qt.formatDate(new Date(), "yyyy-MM-dd")

    // A change to the records, past placing: the keys changed and gone.
    signal heard(var changed, var gone)
    // An act of a row's asked of the daemon, as it's sent, so a place can do what no served
    // act form says beside it, as a notice opened brings its sender forward (PastNotices.qml).
    signal acted(string key, var one)

    LazyLoader {
        id: daemon
        active: ready.active && ready.over === null

        Daemon {
            socket: ready.socket
            kind: ["row"].concat(ready.beside)
            watching: Object.assign({ place: ready.place }, ready.watching)
            settings: ready.settings
            answersWhole: true
            keptThroughGap: ready.keptThroughGap
            live: ready.live
            paced: ready.paced
            ahead: ready.live && ready.drawersAhead.length > 0
                ? ready.ahead.concat(ready.drawersAhead) : ready.ahead
            onHeard: (changed, gone) => ready.took(changed, gone)
            // A watch's whole answer is its first whether or not it changed a row. Heard only
            // as a change, the wait for a first figure began at the first change after an
            // answer that changed nothing, so a row gone unread long after it kept its count
            // for the wait rather than saying so at once (a council, 2026-12-15).
            onAnsweredThisWatchChanged: {
                if (answeredThisWatch)
                    FirstRead.heard(ready.firstRead, KeyTimes.now());
            }
        }
    }

    Connections {
        target: ready.over
        function onHeard(changed, gone) {
            ready.tookOver(changed, gone);
        }
    }
    // What the connection held before it was handed over is placed as it is, since no change
    // will name it. Put off a turn, since `over` can first be worked out inside a binding
    // reading the rows, which would then take what this reads of the connection as its own.
    onOverChanged: Qt.callLater(ready.placedOver)
    function placedOver() {
        if (over !== null)
            tookOver(Object.keys(over.held ?? {}), []);
    }
    Component.onCompleted: {
        if (over !== null)
            tookOver(Object.keys(over.held ?? {}), []);
    }

    // Of what another place's connection heard, only this place's own records: its rows, what
    // it watches beside them, and the drawers they name. The rest is that place's, as the
    // entries Passwords' manager lists in batches, and taking it would place the rows again
    // for nothing, each time pushing back the frame a selected line waits on.
    function ownOf(keys) {
        const own = [];
        for (let at = 0; at < keys.length; at += 1) {
            const key = keys[at];
            if (key.startsWith(`row:${place}:`) || key in drawers
                || beside.some(kind => key === `${kind}:${place}`)) {
                own.push(key);
            }
        }
        return own;
    }

    function tookOver(changed, gone) {
        const said = ownOf(changed);
        const dropped = ownOf(gone);
        if (said.length === 0 && dropped.length === 0) {
            return;
        }
        const all = over.held ?? {};
        const own = {};
        for (const key of ownOf(Object.keys(all))) {
            own[key] = all[key];
        }
        heldOver = own;
        took(said, dropped);
    }

    function toldName(key) {
        return typeof toldAs === "function" ? toldAs(key) : served(key)?.name ?? "";
    }

    // An act's ask as it's sent, stamped where the place says.
    function stamped(key, ask) {
        return typeof stamp === "function" ? stamp(key, ask) : ask;
    }

    // Whether a row it made, let go as a change told it, is made again ahead, a few a turn,
    // while the launcher is open and these rows aren't wanted, rather than all at the step back
    // to them. A step back to Now made 31 to 37 of Quests' rows after 20 minutes of changes to
    // their sessions, and 224 after its daemon started again (2026-11-23). Never for a
    // launcher with no frames to pace them by, and only rows made before. Shut, they're made
    // on a slow clock instead (`makingShut`). A place whose rows change each second leaves it off,
    // since each change would be made with nobody seeing it.
    property bool madeAhead: false
    // The rows owed so, by key, and how many are made a turn, at least one, which a case sets
    // lower to see a batch span turns; no place sets it.
    readonly property var owedAhead: ({})
    property int aheadEachTurn: 8
    // Elsewhere is a step held in another place, settled, not only these rows unwanted: they're
    // unwanted too as a kept opening fills in at home, before their turn to wake, and under a
    // viewer's command line (Wanted.js), and a chord or a kept opening holds its place's step
    // as it opens, before that place has woken. Rows made then would land in the frames those
    // keep short, so none is made while the launcher opens or wakes its sources, and the first
    // waits for the frame after.
    readonly property bool elsewhere: maker?.wanted === false
        && (maker?.launcher?.held?.length ?? 0) > 0 && maker?.launcher?.viewing !== true
        && maker?.launcher?.opening !== true && maker?.launcher?.waking !== true
    readonly property bool makingAhead: madeAhead && drawn && elsewhere
    onMakingAheadChanged: aheadSoon()

    function owe(key) {
        if (!(madeAhead && key in made))
            return;
        owedAhead[key] = true;
        shutSoon();
    }

    // Shut, the rows owed are made too, off any frame, so an opening's waking finds them
    // made: told while shut, each was made as the launcher woke its place, in the turns an
    // opening keeps short: with 50 of Quests' rows owed a waking took 5.5 to 6.3 ms on a cloud
    // machine, and 1.3 to 2.2 with them made shut before (2026-12-08). They wait
    // `aheadShutAfter` from the first owed, so a burst of tellings is made as one batch,
    // and an opening owes only the rows told since they were last made. It is kept short:
    // a row told again once made is made again whatever the while, about 0.07 ms each on
    // that machine, and a longer one only leaves more owed at an opening (Joel's shut
    // launcher once made 184 rows in 240 s, 2026-11-10, which a minute's while would leave
    // 46 of). Then a turn's worth go each `aheadShutTurn`, the shell's other work between
    // them. An opening stops it as it begins, before its first frame, the rest still owed,
    // and one that ends unopened starts their while again: the launcher's `open` follows
    // that frame, 81 to 258 ms on in a VM under load (Launcher.qml), and a turn in that
    // while would make its rows in the turns an opening keeps shortest. Shut is read from
    // `drawn`, the place's own word for the launcher's open, and only by a place that makes
    // its rows ahead, so no other place's binding hears an opening for it.
    property int aheadShutAfter: 10000
    property int aheadShutTurn: 50
    readonly property bool makingShut: madeAhead && active && !drawn
        && maker?.launcher?.opening !== true
    onMakingShutChanged: {
        aheadShut.stop();
        aheadShutMore = false;
        shutSoon();
    }
    // Whether a turn's worth made shut left more owed, which go a turn on, and whether any
    // waits its while or its turn now.
    property bool aheadShutMore: false
    readonly property bool aheadShutWaiting: aheadShut.running
    Timer {
        id: aheadShut

        interval: ready.aheadShutMore ? ready.aheadShutTurn : ready.aheadShutAfter
        onTriggered: ready.makeShut()
    }
    function shutSoon() {
        if (makingShut && !aheadShut.running && Object.keys(owedAhead).length > 0)
            aheadShut.start();
    }
    function makeShut() {
        if (!makingShut)
            return;
        aheadShutMore = makeOwed();
        shutSoon();
    }

    // Each turn after the launcher's next frame (its afterFrame), so no one frame makes them
    // all. Every launcher Quests is drawn in has one, the shell's and each case's stand-in.
    function aheadSoon() {
        if (!makingAhead || aheadWaiting || Object.keys(owedAhead).length === 0
            || typeof maker?.launcher?.afterFrame !== "function")
            return;
        aheadWaiting = true;
        maker.launcher.afterFrame(() => {
            aheadWaiting = false;
            aheadFelt();
        });
    }
    property bool aheadWaiting: false

    // Felt as "<its name> ahead", so a frame its rows stall says who held it, as Agents'
    // wraps do.
    function aheadFelt() {
        if (typeof maker?.felt === "function")
            maker.felt("ahead", makeAhead);
        else
            makeAhead();
    }

    // A close runs what waits on a frame in its own turn, which can come before `drawn` has
    // followed the launcher's open, so its open is read here too.
    function makeAhead() {
        if (!makingAhead || maker?.launcher?.open === false)
            return;
        if (makeOwed())
            aheadSoon();
    }

    // A turn's worth of the rows owed, made; whether more are owed after.
    function makeOwed() {
        let count = 0;
        for (const key of Object.keys(owedAhead)) {
            if (count >= Math.max(1, aheadEachTurn))
                return true;
            delete owedAhead[key];
            if (key in made || served(key) === null)
                continue;
            count += 1;
            // One row that throws is said, where it was thrown, and what it made of the row
            // let go, so its step back makes it whole; the rest owed are made still, rather
            // than waiting for the next row told. Its key is quoted as a search's is, being a
            // daemon's.
            try {
                rowAt(key);
            } catch (error) {
                const row = Presented.quoted(Presented.rowShown({ key }, Options.reports));
                console.warn(`launcher: ${place}'s ${row} not made ahead: ${Thrown.shown(error)}`);
                unmade(key);
            }
        }
        return false;
    }

    // Not watched, nothing is held, so nothing it made stands.
    onActiveChanged: {
        if (active)
            return;
        for (const store of [made, madeOf, madeFrom, drawers, ticking, clocked, repeats, lending,
            typedHeld, owedAhead, sideWaiting, firstRead.figured, firstRead.last]) {
            for (const key of Object.keys(store))
                delete store[key];
        }
        afresh.stamp = null;
        timed = 0;
        eachMinute = 0;
        keys = [];
        placings += 1;
        ended();
        typedAgain();
    }

    // Each key a change names let go of what was made of it, and the rows placed again; a row
    // told with only its order moved keeps what was made of it and only moves. Its lists come
    // through the signal converted, so they're copied by index.
    function took(changed, gone) {
        FirstRead.heard(firstRead, KeyTimes.now());
        // Its two parts are noted inside the line's hearing (Daemon's
        // noting): its rows placed again, then every reader of them told.
        // Only over its own connection, whose lines are named by this
        // place: over another's they'd be given to that place, and its
        // rows are placed there with no line heard too (placedOver). A
        // connection stood in for that notes nothing gives no time.
        const notes = over === null && typeof link?.noting === "function";
        const placing = notes ? link.noting() : -1;
        // The rows its readers make as they're told, before this returns, are the telling's
        // and no key's, so its provider counts them apart (its tally's `told`).
        const madeBefore = maker?.tally?.rows ?? 0;
        const said = [];
        const dropped = [];
        const moved = {};
        for (let at = 0; at < changed.length; at += 1) {
            const key = changed[at];
            if (key in made && Moved.movedOnly(madeFrom[key], served(key))) {
                moved[key] = true;
                madeFrom[key] = served(key);
            }
            said.push(key);
        }
        for (let at = 0; at < gone.length; at += 1)
            dropped.push(gone[at]);
        for (const key of dropped) {
            delete repeats[key];
            FirstRead.gone(firstRead, key);
            delete sideWaiting[key];
        }
        // A found row the watch serves is drawn from the watch's record, not the answer's,
        // so one made and told anew is owed a drawing whatever the answer asked for it finds.
        const anew = key => moved[key] !== true && (key in made || key in foundMade)
            && found.keys.includes(key);
        if (findsApart && found.words !== null && said.concat(dropped).some(anew))
            afresh.told = true;
        for (const key of said.concat(dropped)) {
            if (key in drawers) {
                owe(drawers[key]);
                delete made[drawers[key]];
            }
            if (moved[key] === true)
                continue;
            owe(key);
            delete made[key];
            delete madeFrom[key];
            delete lending[key];
            delete clocked[key];
            if (ticking[key] === "minute")
                eachMinute -= 1;
            if (key in ticking)
                timed -= 1;
            delete ticking[key];
        }
        for (const key of said) {
            if (moved[key] === true)
                continue;
            const drawer = Ready.rowOf(held[key])?.drawer;
            if (typeof drawer === "string")
                drawers[drawer] = key;
            const every = Ready.ticks(Ready.rowOf(held[key]));
            if (every !== "") {
                ticking[key] = every;
                timed += 1;
            }
            if (every === "minute")
                eachMinute += 1;
        }
        const before = keys;
        keys = Ready.placed(keys, held, said, dropped);
        placings += 1;
        // What was found was found among the rows before, so it's asked
        // again of these, unless none of them moved (Found.reranks). A
        // search that finds among more than these keeps what it found
        // while it's asked again (`foundMoved`).
        const rerank = Found.reranks(before, keys, said.concat(dropped));
        // A found row no watch serves tells nothing as it changes, so the headline's stamp
        // says it for them all (Found.stamped): a cell found outside Cells' own rows kept
        // the money it was found with until the next letter typed.
        const stamp = held[`head:${place}`]?.head?.moved ?? null;
        const stamped = findsApart && Found.stamped(afresh.stamp, stamp);
        if (findsApart && stamp !== null)
            afresh.stamp = stamp;
        if (findsApart && (rerank || stamped))
            foundMoved();
        else if (rerank && (found.words !== null || foundKept.size > 0))
            letFoundGo();
        if (notes)
            link.noted("placing", placing);
        const telling = notes ? link.noting() : -1;
        heard(said, dropped);
        aheadSoon();
        if (notes)
            link.noted("telling", telling);
        if (maker?.tally)
            maker.tally.told += maker.tally.rows - madeBefore;
    }

    // The row the record of `key` holds, as served or typed for, or null.
    function served(key) {
        return Ready.rowOf(held[key] ?? typedHeld[key]);
    }

    // What was made of the rows inside others let go, as a place asks once
    // the launcher closes where those are made only as a step shows them:
    // the emoji of each of Emoji's groups stepped into were otherwise held
    // for the shell's life. Its rows and their places stand, so nothing is
    // placed again, and a row inside is made again once it's shown. The
    // launcher keeps its last four lists (RowsKept.js's LATELY), and any a
    // place is kept on, so a list of them shown last goes only once four
    // more have been; its view keeps only each row's mark, never the row.
    function letGoInside() {
        for (const key of Beneath.madeInside(made, served))
            unmade(key);
    }
    // What it made of a row let go, so the next to want it makes it afresh.
    // Its made row's key is read last and in a try, since a row whose key throws is what rowAt
    // was making when it threw, so letting it go throws nothing in turn; nothing names it then.
    function unmade(key) {
        const row = made[key];
        delete made[key];
        delete madeFrom[key];
        delete lending[key];
        delete clocked[key];
        let named;
        try {
            named = row?.key;
        } catch (unread) {
            return;
        }
        if (named !== undefined && madeOf[named] === key)
            delete madeOf[named];
    }

    // Which record each row made was made of, by the row's key, for its
    // stamp. A plain object, so writing it as a row's made notifies nothing.
    readonly property var madeOf: ({})

    // What a row made here and its parts are made of (ReadyRows.js's
    // stampOf), for a place's spotsStampOf: null for a row not the one
    // made of its record now, so a row left from before is never kept.
    function stampOf(row) {
        return madeNow(row) ? Ready.stampOf(keys, held, madeOf[row.key]) : null;
    }

    // Whether a row is the one made of its record now, which is all a
    // place that says its own stamp asks of stampOf: Sound and Wi-Fi asked
    // stampOf for it, which looked through every key and wrote each record
    // out, once a device or a network at each slice of a closing.
    function madeNow(row) {
        const key = madeOf[row?.key];
        return key !== undefined && made[key] === row && Ready.rowOf(held[key]) !== null;
    }

    // What the place made of the row of `key`, made now if not yet: the
    // row another place lends for it, where one does, else its own.
    function rowAt(key) {
        if (!(key in made)) {
            const row = served(key);
            // Said while the list's own row of the key is made, and put back after, since
            // a place's `make` may ask for another row inside it (sideDrawn).
            const outer = listing.key;
            listing.key = key;
            const lent = row ? lentOf(row, key) : null;
            made[key] = lent ?? (row && row.lentOnly !== true ? ready.make(row, key) : null);
            listing.key = outer;
            if (made[key])
                madeOf[made[key].key] = key;
            madeFrom[key] = row;
            if (key in ticking)
                clocked[key] = clockSaid(row);
        }
        return made[key];
    }

    // A row served with `lends` is one thing another place makes the row of, as a meeting's
    // guest is People's person (ready-rows.md's lends): the first lender's row, so one thing has
    // one row, made by its own place; where none lends it the served row stands, or with
    // `lentOnly` none does. Asked once as the row is made, each lender answering from what it
    // holds, never by asking anyone.
    readonly property var lending: ({})
    function lentOf(row, key) {
        if (typeof row.lends !== "string" || row.lends === "")
            return null;
        lending[key] = true;
        for (const source of lenders) {
            const lent = source.lent(row.lends);
            if (lent)
                return lent;
        }
        return null;
    }

    // The launcher's places that lend rows, and what each says of what it
    // lends, so a lender arriving, or what one lends changing, makes again
    // only the rows lent, the rest kept as they were made.
    readonly property var lenders: (maker?.launcher?.sources ?? [])
        .filter(source => source && source !== maker && typeof source.lent === "function")
    readonly property string lentSaid: lenders.map(source => source.lentRevision ?? 0).join(",")
    onLentSaidChanged: {
        const lent = Object.keys(lending);
        if (lent.length === 0)
            return;
        for (const key of lent) {
            delete lending[key];
            delete made[key];
            delete madeFrom[key];
        }
        placings += 1;
    }

    // What each row saying a time said of the clock as it was made, by key,
    // so a turn of the clock makes again only the rows whose words it
    // moved: a document opened two days ago reads the same all day, and
    // every opening made all 27 of Joel's again (2026-11-10).
    readonly property var clocked: ({})
    function clockSaid(row) {
        return `${sideOf(row)}\u0000${noteOf(row)}`;
    }

    // Every row of the place's own as the place made it, in the daemon's
    // order, or with `parent` the key of a row, the rows inside it.
    function rows(parent) {
        void placings;
        const typed = parent in typedHeld && !(parent in held)
            ? Ready.inside(Object.keys(typedHeld), typedHeld, parent) : [];
        return Ready.inside(keys, held, parent ?? "").concat(typed).map(key => rowAt(key))
            .filter(row => row !== null);
    }

    // The rows inside the row of `key`, as `rows` gives them.
    function inside(key) {
        return rows(key);
    }

    // What the daemon last found for what was typed, as it ranks it (ready-rows.md's search):
    // the words it answered, the keys of the rows it found, best first, and the letters of each
    // one's name to bring forward. Each key's words are asked at once, never waiting on the
    // answer before, so a key costs no round trip behind another; `search` gives only an answer
    // to what's typed now, though one to words typed over is held, as Emoji shows what it found
    // while what's typed on from them is asked. Its words are null until an answer comes, and
    // again once the rows change or go undrawn, the search ends or a daemon says hello. The
    // rows it found that the watch never served come with it, each made as the place makes a
    // row (`foundMade`) and let go with the answer.
    property var found: Found.foundOf(null, null)
    readonly property var foundMade: ({})
    // Whether the search finds among more than the rows the watch serves, as Cells' finds
    // among every cell while its watch serves how many stand each way. Those rows moving
    // then says the things searched changed, never that what was found is wrong: let go,
    // as a search among the watch's own rows is, the cells found went from under the
    // cursor at every cell's turn. So what was found stands while its words are asked
    // again, quietly, and the answer is drawn only where it differs (`foundAfresh`).
    property bool findsApart: false
    // How that asking again stands, kept in place: whether an ask is out, whether the rows
    // moved since it was made, so it's made once more as it's answered, whether they
    // moved under a key's own ask, whose answer may then be older than the change, the
    // headline's stamp last heard, null with none heard since it was last watched, and
    // whether the watch told a row found anew since what's found was last drawn.
    readonly property var afresh: ({ out: false, again: false, under: false, stamp: null,
        told: false })
    // The last few answers that aren't `found`, by their words: one `found` gave way to, and
    // one that came with nothing asked. Words searched that one of them answered take it
    // (`foundTakes`) rather than ask again, so typing back over what was typed lists at once,
    // as the notices' search does (PastNotices' `answers.kept`). Let go, each was asked a
    // second time: Backspace to words answered a moment ago cost a round trip, and a key's own
    // answer, come once a refresh's had ended the ask and before the key's listing searched
    // it, was dropped and its words asked a third time (a council, 2026-12-09). In a Map, as
    // `onTheirWay` is, and let go wherever `found` is but for another answer taking its place.
    readonly property var foundKept: new Map()
    readonly property int foundKeptMost: 4
    property string asking: ""
    // When the words asked were asked, for a place to tell an answer come within a frame of
    // its key from one come late. Stamped once, as the ask is made: a place stamping it at each
    // search of words still asked took a late answer as its key's own wherever anything
    // searched again meanwhile, as the answer to the letters before does, and the cursor left
    // a row moved to for the first (a council, 2026-12-08). Words asked again at a hello keep
    // their key's time, as those typed inside a row do (`typedAt`), and so do words lost that
    // a refresh searches again with the daemon still gone: the link answers that ask at once,
    // with nothing, and stamped there, the hello's answer was timed from the refresh.
    property double askedAt: 0
    // The words asked whose answers are still on their way, since the search last ended.
    // Words among them aren't asked a second time: searched again, the ask on its way is
    // the one awaited. Any search of words not yet answered asked them over whatever was
    // asked, so a refresh of the words last listed, come inside the hold of a key typed
    // on from them, asked those words again and the key's own a second time once its hold
    // ended, four asks for two keys, each stamped as a key's (a council, 2026-12-08), and
    // Backspace to words still asked did the same. Kept in place, as `typedAsks` is, and
    // in a Map, each with when it was asked and whether it was an ask made again
    // (`{ at, again }`, `askStands`), and once left, that it was said (`leftSaid`):
    // what's typed can name a member every object has ("constructor"), which a plain
    // object read as on its way before it was asked, so such words never were (a council,
    // 2026-12-09).
    readonly property var onTheirWay: new Map()
    // How long an ask is taken as on its way. Past it the words are asked again: an ask
    // a live daemon never answers had no other end, the search's closing apart, and its
    // words went unasked till the daemon went (the same council). Far past any answer
    // that comes, the slowest being a history stopped for a second or two. Weighed at
    // every search of the words, those still asked among them: weighed only for words
    // come back to from others, the words still typed were never asked again. Nothing
    // searches at the bound by itself: it's the next key, or the next refresh a source's
    // change brings, that finds the bound passed. Each ask made again is said in the
    // journal, since it's a live daemon dropping an ask (a council on the bound itself,
    // 2026-12-09). Timed on the launcher's monotonic clock (KeyTimes), which no setting
    // of the wall clock moves: timed on the wall clock, a step forward was journalled as
    // a live daemon dropping an ask, and one back as an ask made a negative time ago (the
    // same council).
    readonly property int onTheirWayFor: 10000
    // How an ask marked `mark` stands: "out" inside its bound, its answer on its way;
    // "again" past it, to be asked again; and "left" where it was itself an ask made
    // again and went unanswered past its bound too, till a minute from its making, as a
    // refusing daemon is left (`searchlessFor`). Asked again at every search past the
    // bound, words a live daemon sat on were sent it every ten seconds for as long as
    // they stayed typed, the link holding each ask till it's answered, where words lost
    // to a daemon gone are asked once more and left (`lostTwice`) (a council, 2026-12-09).
    function askStands(mark) {
        const age = KeyTimes.now() - mark.at;
        if (age < onTheirWayFor)
            return "out";
        return mark.again && age < searchlessFor ? "left" : "again";
    }
    // Whether an answer to `words` is on its way: they're the words asked, and their ask
    // stands inside its bound. What a place holds a key for and tells a terminal's find
    // is coming. Read from `asking` alone, an ask made again and left, unanswered past its
    // bound too, held every key typed back to its words for an answer that wasn't coming,
    // and had a find wait on it, where the notices and words typed inside a row hold none
    // for one left (a council, 2026-12-09).
    function answerComing(words) {
        if (asking !== words)
            return false;
        const given = onTheirWay.get(words);
        return given !== undefined && askStands(given) === "out";
    }
    // Whether an answer to the words asked, whichever they are, is on its way.
    function searchComing() {
        return asking !== "" && answerComing(asking);
    }
    // How many times the search has ended, so an answer asked before it
    // last did is let go.
    property int searchesEnded: 0
    // What was being asked when the daemon couldn't answer, gone or not yet there, as
    // `{ words, most }`, asked again once it says hello, or null. Nothing else asks it till the
    // next key, so the rows held from an answer before would stand for what's typed, as Emoji
    // holds those of a word what's typed goes on from while it's asked. Kept only while the
    // rows are drawn, as Programs, Code and Capture never end their search as the launcher
    // shuts, and only while its words are what's searched, so a backspace to words whose
    // answer is held lets it go.
    property var lost: null
    // The words last asked again at a hello, till they're answered or other words are
    // searched. Lost again, they're held back (`lostTwice`) till the next key, neither the
    // hello nor a refresh of what's typed asking them, so a search that is what takes the
    // daemon down isn't asked at every restart till systemd gives the unit up.
    property string reasked: ""
    property string lostTwice: ""
    // How many rows the last ask was made for (`most`), so words asked again at a hello with
    // nothing lost are asked for as many. Kept in place, as `typedAsks` is. With it, the
    // words the last search left unasked, its daemon refusing and its rows drawn, for a
    // hello to ask: a hello ended the unasked minute and nothing more, so a place's head
    // said it was searched again over rows the place had matched by itself, till the next
    // key (a council, 2026-12-09). Null once any search after it runs or the search ends.
    readonly property var searchAsks: ({ most: 0, unasked: null })

    // Whether the daemon said it can't search, so a place that can matches
    // its rows itself, as it did before, said once in the journal. It's
    // asked again a minute on, as a daemon an old shell asked while a
    // switch put a new one in its place can search once it's back, and
    // Emoji has nothing of its own to match with.
    property bool searchless: false
    property double searchlessAt: 0
    readonly property int searchlessFor: 60000
    // When the refusing began, a later refusal going on from it, so its end says how long
    // it stood, or nought with none standing. It stands through a hello, till an answer
    // comes: a hello is said by whoever is there, the same daemon come back as readily
    // as a new one, so ended there the journal told of a mending that hadn't happened,
    // and a daemon refusing since the morning was said to have first refused at its
    // last hello (a council, 2026-12-09).
    property double searchlessFrom: 0
    // How long the refusing has stood, in whole seconds, as the journal's lines say it.
    function refusedFor() {
        return Math.max(0, Math.round((Date.now() - searchlessFrom) / 1000));
    }

    // Whether a refusal stamped `at` still leaves its daemon unasked, as it does for a minute.
    // A stamp ahead of the clock, as one is once the clock is set back, reads as the minute
    // gone: weighed by the stamp alone, the daemon went unasked for the minute and however
    // far the clock had stepped (a council, 2026-12-09). The notices weigh their own stamp
    // here too (PastNotices.qml), so the rule is written once.
    function refusedLately(at) {
        const since = Date.now() - at;
        return since >= 0 && since <= searchlessFor;
    }

    // A daemon said hello, so it's asked again: one put in a refusing daemon's place by a
    // switch was left unasked for the rest of the old one's minute, and for good by Quests
    // and Capture, which asked nothing while it was searchless. The journal says that it's
    // asked, and no more: whether it can search is its answer's to say.
    function askedAtHello() {
        if (!searchless)
            return;
        searchless = false;
        console.warn(`launcher: ${place}'s daemon said hello and is asked again, `
            + `${refusedFor()} s after it first refused`);
    }
    // The daemon answered a search, so the refusing has ended, whether or not a hello had
    // it asked: said in the journal once, as the refusing was, with how long it stood, so
    // its reader knows the refusing ended and when (the same council).
    function searchesAgain() {
        if (!searchless && searchlessFrom === 0)
            return;
        const stood = refusedFor();
        searchless = false;
        searchlessFrom = 0;
        console.warn(`launcher: ${place}'s daemon answered a search, ${stood} s after it `
            + "first refused");
    }
    // Said once an answer to `words` is held, for the place to show it.
    signal searched(string words)
    // Said as the answer to the last ask made for words typed inside a row comes and is
    // dropped, the ask let go since (typedTaken): `searched` never says it, so whoever marked
    // a key as waiting on this place has nothing else to end the mark by, and it's said as
    // the answer comes rather than as its ask is let go, so the mark can say how late it
    // came. `came` is false where the daemon went rather than answered. An answer to an ask
    // made before the last says nothing, since the last one's is still to come and says it,
    // and neither does one asked before the search ended: nobody waits past a closing.
    signal typedDropped(bool came)
    // Said as an ask still awaited ends with no answer, the daemon gone, in the search and
    // inside a row alike: the search's says nothing else, and inside a row `searched`
    // follows to list the words as refused, which reads as an answer come. So whoever
    // marked a key as waiting on this place ends the mark here, with nothing called late,
    // and holds no key for an answer that isn't on its way till the daemon's next hello.
    // A daemon that refuses, answering with an error, leaves the ask as unanswered as one
    // that went: its refusal is no answer come late. An ask the link refuses at once, its
    // wire gone already, says nothing: it was never out, so nobody waits on it, and said
    // there, it was said from inside the launcher's own weighing of a key and its listing,
    // at every key and refresh while the daemon was down (a council, 2026-12-08).
    signal leftUnanswered
    // How many asks for words typed inside a row were made or ended, which tells the last.
    // Counted in place, so no binding a listing runs inside is made again by a count. With
    // it, the mark of the ask still out (`{ at, again }`, as `onTheirWay` keeps for the
    // search's), or null: weighed by `askStands`, it gives words typed inside a row the
    // search's bound. They had none, so an ask a live daemon never answered was never made
    // again while its words stayed typed, and every key weighing them was held for an
    // answer that wasn't coming (a council, 2026-12-09).
    readonly property var typedAsks: ({ made: 0, mark: null })
    // The keys found before their rows were served, each said once.
    readonly property var unserved: ({})

    // The daemon's answer to `words` if it's held, else null, asking it,
    // for at most `most` rows where the place shows no more.
    function search(words, most) {
        if (lost !== null && lost.words !== words)
            lost = null;
        if (reasked !== words) {
            reasked = "";
            lostTwice = "";
        }
        searchAsks.unasked = null;
        if (found.words === words)
            return found;
        if (foundKept.has(words)) {
            foundTakes(foundKept.get(words));
            return found;
        }
        const asks = !searchless || !refusedLately(searchlessAt);
        if (!asks && link && drawn)
            searchAsks.unasked = { words, most };
        const given = onTheirWay.get(words);
        const stands = given === undefined ? "" : askStands(given);
        const still = asking === words;
        // An ask left is said once, as each one made again is: a place whose words stayed
        // unlisted for most of a minute had nothing in the journal to say why, the line
        // before it saying they were asked again (a council, 2026-12-09).
        if (stands === "left" && !given.leftSaid) {
            given.leftSaid = true;
            console.warn(`launcher: ${place}'s search went unanswered a second time, asked `
                + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is left a minute `
                + "from then");
        }
        if ((!still || stands === "again") && lostTwice !== words && asks && link) {
            asking = words;
            if (stands === "out" || stands === "left")
                return null;
            if (stands === "again")
                console.warn(`launcher: ${place}'s search went unanswered, asked `
                    + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is asked again`);
            // The ask's own mark, told from another's by itself, never by its time: a case
            // stamps two alike, which a comparison of times would take for one. `again`
            // says it's an ask made again, which is left longer once it too goes unanswered.
            const mark = { at: KeyTimes.now(), again: stands === "again" };
            onTheirWay.set(words, mark);
            // Words still lost here are these words, others having let it go above. Words
            // still asked, asked again past their bound, keep their key's time.
            const keyed = lost === null && reasked !== words && !still;
            lost = null;
            if (keyed)
                askedAt = Date.now();
            const ask = { ask: "search", place: ready.place, words: words };
            searchAsks.most = most;
            const ending = searchesEnded;
            // Whether the answer comes inside the asking itself, the link's wire gone.
            let atOnce = true;
            link.find(most > 0 ? Object.assign(ask, { most: most }) : ask,
                answer => ready.answered(words, answer, ending, most, atOnce, mark));
            atOnce = false;
        }
        return null;
    }

    // What was being asked as the daemon went, asked again as it comes back.
    Connections {
        target: ready.link
        ignoreUnknownSignals: true

        function onTold(answer) {
            if (answer?.id !== "hello")
                return;
            // What was found was the daemon before's finding: one come back that serves the
            // same rows moves none, so nothing else let its answers go, and words typed
            // back to were listed from them with the new daemon never asked (a council,
            // 2026-12-09). Let go and no more, the rows drawn of it stood till the next
            // key, nothing telling the place to list again: so while the rows are drawn the
            // words found are asked of the one come, as lost ones are, and its answer says
            // `searched` (the council on that change). Not over an ask already out, which
            // is the one come's own and whose answer is the newer words'.
            const stood = ready.drawn && ready.found.words !== null && ready.asking === ""
                ? { words: ready.found.words, most: ready.searchAsks.most } : null;
            ready.letFoundGo();
            // Before what was lost is asked again: held as refusing still, the daemon
            // would be left unasked of it.
            ready.askedAtHello();
            ready.typedAtHello();
            // Words lost are the ones asked last, and words left unasked the ones searched
            // last, so either is asked before any found, which may be older words' finding.
            const was = ready.lost ?? ready.searchAsks.unasked ?? stood;
            if (was === null)
                return;
            ready.lost = null;
            ready.reasked = was.words;
            ready.search(was.words, was.most);
        }
    }

    // How the search stands, for a check that fails waiting on it to say why: its turns, then
    // its link's counters, each as SearchStands.js says them, which the launcher's showing
    // report and call say apart.
    function searchState() {
        return Object.assign(SearchStands.turns(ready), SearchStands.link(ready));
    }

    // The search over, as the launcher closing ends it, so what it found
    // is let go, and so is an answer still to come: taken once the
    // launcher had shut, it stood at the next opening for what's typed on
    // from its words, Emoji making as many as a hundred rows of it. What's
    // typed next is asked anew, inside a row as at home, so an answer to
    // what was typed inside one is let go too (typedAgain).
    function ended() {
        searchOver();
        typedAgain();
    }

    // The search's own half of an ending, which the rows going undrawn bring about by
    // themselves: Programs, Code and Capture never say their search ended, so what they
    // found and the answers kept beside it stood for the shell's life, and words typed at a
    // later opening were listed from them unasked, a file deleted since among them (the
    // same council).
    function searchOver() {
        letFoundGo();
        onTheirWay.clear();
        asking = "";
        lost = null;
        reasked = "";
        lostTwice = "";
        searchAsks.unasked = null;
        searchesEnded += 1;
        // An ask afresh still out is waited for no longer: one the daemon never answers
        // held back every later one for the shell's life, and its answer, should it
        // come, is of a search ended and taken by nothing.
        afresh.out = false;
        afresh.again = false;
        afresh.under = false;
        afresh.told = false;
    }

    // The things a search apart finds among changed (`findsApart`): the answers kept beside
    // what's found are let go, found among them as they were, and what's found is asked
    // again, once a key's own ask still out is answered where there is one.
    function foundMoved() {
        foundKept.clear();
        if (asking !== "")
            afresh.under = true;
        else
            foundAfresh();
    }

    // The words found asked again with nothing said of it, no key waiting on the answer:
    // one ask out at a time, a change come meanwhile asking once more as it's answered,
    // since the daemon answers a search apart from what it tells of its rows, so an
    // answer can be older than a change told before it. The answer takes what's found
    // only where it differs and its words are still the ones found, and is then said as
    // any answer is, so the place lists again; nothing stands kept of the one it follows.
    function foundAfresh() {
        if (found.words === null || !link)
            return;
        if (afresh.out) {
            afresh.again = true;
            return;
        }
        const words = found.words;
        const most = searchAsks.most;
        const ending = searchesEnded;
        const ask = { ask: "search", place: ready.place, words: words };
        afresh.out = true;
        afresh.again = false;
        link.find(most > 0 ? Object.assign(ask, { most: most }) : ask, answer => {
            afresh.out = false;
            const stands = ending === searchesEnded && found.words === words;
            const one = stands && answer && !answer.error
                ? Found.foundOf(words, answer) : null;
            // One that finds the same is drawn all the same where the watch told a found
            // row anew: a headline comes before the rows it speaks of, so the answer asked
            // for it was drawn over the watch's row as it stood, and the row told a moment
            // later, its answer the same by then, stood stale until the next key.
            if (one !== null && (afresh.told || !Found.same(found, one))) {
                // Only the rows it writes otherwise: the rest are drawn as they stand.
                for (const key of Found.rewritten(found, one))
                    delete foundMade[key];
                found = one;
                afresh.told = false;
                searched(words);
            }
            if (afresh.again)
                foundAfresh();
        });
    }

    // What was found let go, as rows moving under it ask it again, with the answers kept
    // beside it, found among the same rows; an answer still to come is taken all the same.
    function letFoundGo() {
        found = Found.foundOf(null, null);
        foundKept.clear();
        for (const key of Object.keys(foundMade))
            delete foundMade[key];
    }

    // An answer kept beside `found`, the newest last and the oldest let go past a few.
    function foundKeeps(one) {
        foundKept.delete(one.words);
        foundKept.set(one.words, one);
        if (foundKept.size > foundKeptMost)
            foundKept.delete(foundKept.keys().next().value);
    }

    // An answer taking `found`'s place, which is kept beside it, the rows made of it let go.
    function foundTakes(one) {
        if (found.words !== null)
            foundKeeps(found);
        foundKept.delete(one.words);
        for (const key of Object.keys(foundMade))
            delete foundMade[key];
        found = one;
        afresh.told = false;
    }

    // An answer taken, even one to words typed over since, while what was
    // typed on is asked, unless it was asked before the search last ended.
    // One to words typed over that comes with nothing asked is kept beside
    // what's found (`foundKept`), and nothing said of it: what's typed was
    // answered before it, words asked before these and typed back to
    // (`onTheirWay`), and taken, this one would stand in that answer's
    // place. One that didn't come, the daemon gone, is asked again once
    // it's back (`lost`), if it's still what's asked and the rows are
    // drawn, and only once (`reasked`). The words' mark goes only where
    // it's this ask's own (`mark`): an ask given up on past its bound,
    // answered late, dropped the mark of the ask made in its place, and
    // the words were asked a third time.
    function answered(words, answer, ending, most, atOnce, mark) {
        if (ending !== searchesEnded)
            return;
        if (onTheirWay.get(words) === mark)
            onTheirWay.delete(words);
        const awaited = asking === words;
        const wanted = awaited || asking !== "";
        if (awaited)
            asking = "";
        if (answer === null) {
            if (awaited && drawn && reasked !== words)
                lost = { words, most };
            else if (awaited && drawn && lostTwice !== words) {
                lostTwice = words;
                console.warn(`launcher: ${place}'s search went unanswered again once asked `
                    + "again, left for the next key");
            }
            if (awaited && !atOnce)
                leftUnanswered();
            return;
        }
        // Answered once asked again, its words get one more asking again if lost later. Nothing
        // for them is ever on its way once they're lost twice, so that waits on what's searched.
        if (reasked === words)
            reasked = "";
        if (answer.error) {
            if (!searchless) {
                console.warn(`launcher: ${place}'s daemon can't search, asked again a `
                    + `minute on: ${ActsSaid.errorShown(answer.error, Options.reports)}`);
                if (searchlessFrom === 0)
                    searchlessFrom = Date.now();
            }
            searchless = true;
            searchlessAt = Date.now();
            // One to words typed over says nothing, as one that never came does: the ask
            // made after is still out and its ending speaks. Said as searched, Emoji took
            // it as an answer found, and a key marked as listed without it was called late.
            if (!awaited)
                return;
            leftUnanswered();
            searched(words);
            return;
        }
        searchesAgain();
        // A mark still standing is the ask's made in this one's place, this one given up on
        // and answering late. Its answer says the daemon answers these words, so that ask
        // is no longer one a live daemon sat on twice: past its bound it's asked again,
        // where, left a minute, words let go by a row moving stayed unlisted for it though
        // the daemon had just answered them (a council, 2026-12-09).
        const inItsPlace = onTheirWay.get(words);
        if (inItsPlace !== undefined)
            inItsPlace.again = false;
        const one = Found.foundOf(words, answer);
        if (!wanted) {
            // The answer to an ask made again, come once the first ask's was taken, is
            // these words' second: kept, it stood beside itself.
            if (found.words !== words)
                foundKeeps(one);
            return;
        }
        foundTakes(one);
        searched(words);
        // Rows that moved while this was asked may have moved after it was answered.
        if (afresh.under) {
            afresh.under = false;
            foundAfresh();
        }
    }

    // What the daemon made of words typed inside a step (ready-rows.md's within), read by
    // `served` and `rows` beside the watch's, its keys steady so no row moves under the cursor.
    property var typing: ({ within: "", words: null, keys: [], refused: false })
    readonly property var typedHeld: ({})
    property string typedAsking: ""
    property double typedAt: 0
    // What was typed inside a row when the daemon couldn't answer, as `{ within, words }`,
    // asked again once it says hello, as the search is (`lost`), or null: its words are
    // never asked again by a refresh, so the place said it can't answer till the next key.
    // Kept while the rows are drawn, till other words are typed inside a row or the search
    // ends; stepped out of its row, it's still asked again, so a step back in finds the
    // daemon's rows. Lost again once asked again (`typedReasked`), it's left for the next
    // key, as the search is.
    property var typedLost: null
    property string typedReasked: ""
    // What was last listed inside a row, as `within` and its words, which tells words typed
    // back to from the same words listed again (typedIn).
    property string typedListed: ""

    // The rows made of `words` typed inside `within`'s row, or null where it
    // can't answer; its last answer there stays till the next (`searched`). Listing words
    // other than those last listed is a key's doing; the same again is a refresh's, a late
    // answer's take-in or the rows let go, which may come while the next key is held for its
    // answer and lets no ask go: let go there, that key's answer was dropped, the key listed
    // without it and its words asked a second time (a council, 2026-12-08). Nor does it ask
    // over that key's ask where the words listed again were never answered, as they aren't
    // once a slow daemon has let two keys' holds run out: asked again there, the ask took the
    // held key's place and its answer was dropped the same way.
    function typedIn(within, words) {
        const asked = `${within}\n${words}`;
        const rows = typedTaken(within, words, typedListed !== asked);
        typedListed = asked;
        return rows;
    }

    // typedIn's rows, asking the daemon where the words aren't answered or asked. `typedBack`
    // says a key brought these words, by its weighing (typedAwaits) or its listing.
    function typedTaken(within, words, typedBack) {
        const asked = `${within}\n${words}`;
        if (typedLost !== null && `${typedLost.within}\n${typedLost.words}` !== asked)
            typedLost = null;
        if (typedReasked !== asked)
            typedReasked = "";
        const answered = typing.within === within && typing.words === words;
        if (typedAsking !== asked && !answered) {
            if (!link)
                return null;
            if (typedBack || typedAsking === "") {
                typedAt = Date.now();
                typedAsk(within, words, false);
            }
        } else if (typedAsking === asked && link && typedStands() === "again") {
            // Still asked past its bound, it's asked again, keeping its key's time, and said
            // in the journal, as the search's is.
            const typed = Presented.typedInSaid(words, within, Options.reports);
            console.warn(`launcher: ${place}'s ${typed} went unanswered, asked `
                + `${Math.round(KeyTimes.now() - typedAsks.mark.at)} ms ago, and is asked again`);
            typedAsk(within, words, true);
        } else if (answered && !typing.refused && typedBack && typedAsking !== asked) {
            // Typed back to words already answered, as a letter and a Backspace are, the ask
            // for the words typed over is let go: taken, its answer stood as these words',
            // which were then asked and taken a second time, so a group of Emoji listed gra's
            // few for gr, the cursor sent to the first, until gr's own came back (a council,
            // 2026-12-08). Words the daemon refused aren't answered: the ask typed over is
            // kept, since its answer coming is what has them asked again.
            typedAsking = "";
        }
        if (typing.within !== within)
            return [];
        return typing.refused ? null
            : typing.keys.map(key => rowAt(key)).filter(row => row !== null);
    }

    // Whether `words` typed inside `within`'s row wait on the daemon's answer, asked now if they
    // aren't yet, as typedIn asks them, so a place can have the launcher hold a key's list for
    // it a moment (Provider.qml's awaits). None waits once answered, or with no daemon to ask:
    // its wire gone, nothing is asked here, since the link answers such an ask at once, with
    // nothing, and that answer tells the launcher its rows changed (`searched`) from inside the
    // very weighing of whether to hold the key (a council, 2026-12-08). The search asks it then,
    // as it did before any key here was held. Nor does any wait on an ask made again and left,
    // unanswered past its bound too: no answer to it is on its way that a key should be held
    // for.
    function typedAwaits(within, words) {
        if (!link || link.wire === null)
            return false;
        typedTaken(within, words, true);
        return typedAsking === `${within}\n${words}` && typedStands() !== "left";
    }

    // How the ask still out for words typed inside a row stands, as `askStands` says it. One
    // with no mark is one a case set by hand: out.
    function typedStands() {
        return typedAsks.mark === null ? "out" : askStands(typedAsks.mark);
    }

    // `again` says it's an ask made again past its bound, left longer once it goes
    // unanswered too.
    function typedAsk(within, words, again) {
        typedAsking = `${within}\n${words}`;
        typedAsks.made += 1;
        typedAsks.mark = { at: KeyTimes.now(), again };
        const ask = typedAsks.made;
        // As the search's: whether the answer comes inside the asking itself.
        let atOnce = true;
        link.find({ ask: "search", place: ready.place, words: words, within: within },
            answer => ready.typedAnswered(within, words, answer, ask, atOnce));
        atOnce = false;
    }

    // What was typed inside a row as the daemon went, asked once more as it comes back. It's
    // still timed from its key (`typedAt`), so its answer says how long after the key it
    // came, and Emoji takes it as an answer come late, never as its key's own search, as for
    // a search asked again.
    function typedReask() {
        const was = typedLost;
        typedLost = null;
        if (!link)
            return;
        typedReasked = `${was.within}\n${was.words}`;
        typedAsk(was.within, was.words, false);
    }

    // What was typed inside a row, at a daemon's hello. Lost, it's asked once more
    // (typedReask). Answered, it was the daemon before's finding, as what was found is, and
    // nothing else asks it again: a refresh lists answered words unasked, so Code's files by
    // name stood from a daemon gone, one deleted since among them, till the next key (a
    // council, 2026-12-09). So the one come is asked the same words, the rows standing
    // till its answer takes their place, so none leaves the list for the moment that
    // takes. Words lost again once asked again are left for the next key, as they were; an
    // ask still out is already the new daemon's; and with the rows undrawn nobody reads
    // them, so they're let go and asked as they're next typed.
    function typedAtHello() {
        if (typedLost !== null) {
            typedReask();
            return;
        }
        if (typing.words === null || typedAsking !== "")
            return;
        if (!drawn) {
            typedAgain();
            return;
        }
        const asked = `${typing.within}\n${typing.words}`;
        if (typing.refused && typedReasked === asked)
            return;
        typedReasked = asked;
        typedAsk(typing.within, typing.words, false);
    }

    // An answer taken, and how long it took, unless typed over since. One that didn't come,
    // the daemon gone, is asked again once it's back (`typedLost`), while the rows are drawn,
    // and only once (`typedReasked`), which stands till other words are typed: answered, its
    // words are what's typed, never asked again till then. The line timing an answer asked
    // again says so, as its time from the key holds the daemon's whole restart, and one that
    // didn't come is timed by none, as nothing answered it: its warnings say so. Of the two
    // answers to words asked again past their bound, the first to come is taken, whichever
    // ask's it is, and the second let go unsaid: the words were answered, so nothing was
    // dropped that anybody waits on.
    function typedAnswered(within, words, answer, ask, atOnce) {
        const asked = `${within}\n${words}`;
        if (typedAsking !== asked) {
            const had = typing.within === within && typing.words === words;
            // A refusal is no answer come: said as one, it ended a key's mark as late.
            if (ask === typedAsks.made && !had)
                typedDropped(answer !== null && !answer.error);
            return;
        }
        typedAsking = "";
        const pastBound = typedAsks.mark !== null && typedAsks.mark.again;
        typedAsks.mark = null;
        const typed = Presented.typedInSaid(words, within, Options.reports);
        const again = typedReasked === asked;
        if (answer === null && drawn && !again)
            typedLost = { within, words };
        else if (answer === null && drawn)
            console.warn(`launcher: ${place}'s ${typed} went unanswered again once asked `
                + "again, left for the next key");
        if (answer !== null) {
            // Asked again past its bound, its time from the key holds the bound and more.
            const saidBound = pastBound ? ", asked again past its bound" : "";
            const saidAgain = again ? ", asked again at its hello" : saidBound;
            console.info(`launcher: ${place} answered ${typed} `
                + `${Date.now() - typedAt} ms after its key${saidAgain}`);
        }
        const refused = answer === null || !!answer.error;
        if (refused && !typing.refused)
            console.warn(`launcher: ${place}'s daemon didn't answer ${typed}: `
                + `${ActsSaid.errorShown(answer?.error ?? null, Options.reports)}`);
        const records = refused ? {} : answer.rows ?? {};
        for (const key of Object.keys(typedHeld)) {
            if (!(key in records) && !(key in held))
                delete made[key];
            delete typedHeld[key];
        }
        Object.assign(typedHeld, records);
        typing = { within, words, keys: refused ? [] : answer.keys ?? [], refused };
        if (refused && !atOnce)
            leftUnanswered();
        searched(words);
    }

    // What's typed asked of the daemon again. The words last listed stand (`typedListed`):
    // nothing is asked once this ends, so the next listing asks whether it reads as a key's
    // or as the same words again, and by the listing after it they're this search's own.
    function typedAgain() {
        typing = { within: "", words: null, keys: [], refused: typing.refused };
        typedAsking = "";
        typedAsks.made += 1;
        typedAsks.mark = null;
        typedLost = null;
        typedReasked = "";
    }

    // The rows an answer found, in its order, each as the place made it.
    // A key whose row is served by neither the watch nor the answer is
    // passed over, said once.
    function foundRows(answer) {
        return foundKeyed(answer).map(one => one.row);
    }
    // The same rows, each with the key it was served by, which a row keyed as its thing
    // doesn't say itself; of `only` those keys where it's given, so a place that lists
    // one of them makes one.
    function foundKeyed(answer, only) {
        const out = [];
        for (const key of only ?? answer.keys) {
            const record = Found.foundRecord(answer, held, key);
            let row = null;
            if (record !== null && record === held[key]) {
                row = rowAt(key);
            } else if (record !== null) {
                if (!(key in foundMade))
                    foundMade[key] = ready.make(Ready.rowOf(record), key);
                row = foundMade[key];
            }
            if (row !== null) {
                out.push({ key: key, row: row });
            } else if (!(key in unserved)) {
                unserved[key] = true;
                // Quoted, as a drawer's row is, since a search's key is a daemon's.
                const found = Presented.quoted(Presented.rowShown({ key }, Options.reports));
                console.warn(`launcher: ${place}'s search found ${found}, which isn't served yet`);
            }
        }
        return out;
    }

    // The key a found row is made with, said without making it, or "" for one not served.
    function foundMadeAs(answer, key) {
        const row = Ready.rowOf(Found.foundRecord(answer, held, key));
        return row === null ? "" : KeysServed.keyMade(row, key, ready.servedBy);
    }
    // The one key of an answer whose row home makes (Found.best), or null with none found.
    function foundBest(answer, learned) {
        return Found.best(answer.keys, learned, key => foundMadeAs(answer, key));
    }
    // The keys the rows of an answer are made with, of those that hold every letter of
    // `need` (Fuzzy.letters; none, and each does) in their name or in the words they're
    // also found by, read from what's served, so no row is made to say which were found
    // or how many stand for an answer asked.
    function foundHolding(answer, need) {
        const holds = text => need === 0
            || (Fuzzy.letters([String(text ?? "").toLowerCase()]) & need) === need;
        const out = [];
        for (const key of answer.keys) {
            const row = Ready.rowOf(Found.foundRecord(answer, held, key));
            if (row !== null && (holds(row.name) || holds(Ready.keywordsOf(row.keywords))))
                out.push(KeysServed.keyMade(row, key, ready.servedBy));
        }
        return out;
    }

    // The key a row names its drawer by where it's served apart, the row the watch serves or
    // one a search found; "" where it names none, or holds its own.
    function drawerNamed(key) {
        const drawer = Ready.rowOf(Found.foundRecord(found, held, key))?.drawer;
        return typeof drawer === "string" ? drawer : "";
    }

    // The words a time is said in, the launcher's own for each form (words.json's field.times),
    // with the calendar's names of days and months and, for a time somewhere else, `zoneSaid`
    // where the place gives one, else the zone's name.
    property var zoneSaid: null
    readonly property var timeWords: Object.assign({
        date: (date, format) => Qt.formatDate(date, format),
        zone: (zone, now) => ready.zoneSaid ? ready.zoneSaid(zone, now) : String(zone ?? "")
    }, Words.field.times ?? {})

    // A time in the ready-row form, said as of now; "" for none.
    function timeSaid(time) {
        const told = typeof time?.at === "number" || !!time?.zone;
        return told ? Ready.timeSaid(time, Date.now(), timeWords) : "";
    }

    // A row's side as one line, its times said as of now.
    function sideOf(row) {
        return Ready.sideSaid(row?.side, Date.now(), timeWords);
    }

    // A row's side as its items, each drawn as it is, its times said as of
    // now.
    function itemsOf(row) {
        return Ready.sideItems(row?.side, Date.now(), timeWords);
    }

    // What each of the watch's rows last drew at its side and whether it has drawn a figure
    // of the watch now standing (FirstRead.js), and the rows whose unread side waits for one,
    // by key. Plain objects, so a row made notifies nothing by writing them.
    readonly property var firstRead: FirstRead.unwatched()
    readonly property var sideWaiting: ({})
    // The key whose row the list is making now (rowAt), null outside it.
    readonly property var listing: ({ key: null })
    onLiveChanged: {
        if (live)
            FirstRead.begun(firstRead);
    }
    // The side the row of `key` draws, `{ items, waits, shown }`: its served items, but for
    // a row the list makes saying only that its figure isn't read, which keeps what it last
    // drew for a moment after the watch's first answer (FirstRead.js) and is made again once
    // that has passed. `shown` holds what it draws with that side, its `glyph`, `hue`,
    // `graph` and `note`: the served row's, or those it last drew while it waits, since a
    // row served unread is served another mark and hue and no graph, and would blink them
    // under a side that stood still. A row that can't wait is its own `shown`, read for
    // those four alone, so none is copied for it; one that can has beside them, as `own`,
    // those its place gave it in `fields`. Only the list's own row waits, whatever a place's
    // `make` makes of it (MyceliumPlaces.qml's made): a row found by typing, one an act
    // becomes and a page a place makes of a row and keeps itself are drawn as served, since
    // the wait's end makes only the list's rows again. The wait is read on the launcher's
    // monotonic clock (KeyTimes), so a clock set back holds no figure for the length of its
    // step. `waits` tells the launcher's walk a row whose side is withheld from one saying
    // nothing (Catalogue.js's acts).
    function sideDrawn(row, key, fields) {
        const items = itemsOf(row);
        if (listing.key !== key)
            return { items: items, waits: false, shown: row };
        const side = FirstRead.drawn(firstRead, key,
            { items: items, parts: FirstRead.partsOf(row, fields) }, KeyTimes.now());
        if (side.wait > 0) {
            sideWaiting[key] = true;
            Qt.callLater(ready.sideWaitBegun, side.wait);
        } else {
            delete sideWaiting[key];
        }
        return { items: side.items, waits: side.wait > 0, shown: side.parts };
    }
    // Asked a turn on, never as a row is made inside a binding reading the rows.
    function sideWaitBegun(wait) {
        if (sideWaited.running)
            return;
        sideWaited.interval = wait;
        sideWaited.start();
    }
    // One wait for every row of the watch, since each runs from its first answer: the rows
    // still waiting are made again, their figure not come, to say the mark. They're told
    // as a change is, since what they draw has changed: a place that lists again only as
    // it hears one, as a place a step holds does (MyceliumPlaces.qml's `moved`), kept the
    // figure withheld until the daemon next told it (a council, 2026-12-15).
    Timer {
        id: sideWaited
        onTriggered: {
            const keys = Object.keys(ready.sideWaiting);
            for (const key of keys)
                delete ready.sideWaiting[key];
            if (ready.letGo(keys) > 0)
                ready.heard(keys, []);
        }
    }

    // A row's note, words or a time said as of now.
    function noteOf(row) {
        return Ready.noteSaid(row?.note ?? "", Date.now(), timeWords);
    }

    // A row's drawer as Drawer.qml draws one, its times said as of now, its
    // own or the one served beside it. With `key`, its row's, the drawers
    // apart of the rows inside it are watched ahead too.
    function drawerOf(row, key) {
        const near = Ready.inside(keys, held, row?.parent ?? "")
            .concat(key === undefined ? [] : Ready.inside(keys, held, key))
            .map(one => Ready.rowOf(held[one])?.drawer)
            .filter(drawer => typeof drawer === "string" && drawer !== "");
        // Asked once drawn, not while it's made, so a row only passed
        // over asks nothing; one not yet told comes a round trip on,
        // remaking its row.
        if (near.join("\n") !== drawersAhead.join("\n"))
            Qt.callLater(() => {
                ready.drawersAhead = near;
            });
        return Ready.drawerOf(Ready.drawerServed(row, held, drawerMaker), Date.now(), timeWords);
    }

    // A drawer naming its row's acts by their words, Return's by its mark, never making one a row
    // for it: arrows between Agents' sessions made theirs (keeps-up, 2026-11-12).
    function actsNamed(drawer, acts, first) {
        const named = (one, at) => at === 0 && first ? first.name : one.name || Words.name(one.key);
        return !drawer || acts.length === 0 ? drawer : Object.assign({}, drawer,
            { acts: acts.map((one, at) => ({ name: named(one, at), key: at ? "" : "\u21b5" })) });
    }

    // A served row, the record of `key`'s, as a place draws one, made by its provider: its
    // words, its drawer read as it's shown, and its acts as its verbs, Return doing the first.
    // A row whose acts step into rows steps into those, Return's `into` first. `fields` are the
    // place's own, over these, so a place's `make` is `(row, key) => ready.thing(row, key,
    // {...})`; the row is given rather than looked up, as an act's `becomes` is made by it too.
    // It's a collection's member, its name made ready to match only once it's searched
    // (Provider.qml's member). Null without a provider or a row.
    function thing(row, key, fields) {
        if (!row || !maker)
            return null;
        // No closure is made here: Qt's engine keeps every argument and
        // local of a function alive with any closure made in it
        // (qv4compilerscanfunctions.cpp's argumentsCanEscape), so each
        // row's would keep all thing() made, 580 bytes of every ready row
        // (the launcher's lab, 2026-11-13). Each is made in a function
        // holding only what it reads.
        const acts = actsOf(row);
        const ofActs = rowActs(row, key, acts);
        const first = ofActs.first;
        const steps = ofActs.steps;
        const firstOwn = ofActs.firstOwn;
        const verbs = ofActs.verbs;
        // How a Return leaves the launcher is ReadyRows.js's leaving's. A row whose Return asks
        // is that act's for the key language, so its command is read from the act's words
        // (CommandBinding.wordsFor), as Firmware's Install Now ends something and writes
        // `install!` on the line rather than running at the first Return (RCTRF8, 2026-11-11),
        // unless it shuts the launcher (ReadyRows.js's wordsOf).
        const words = Ready.wordsOf(first, row.kind);
        const asking = words === "" ? {} : { wordsId: words };
        // One holding only what the keys reach opens no list of its acts:
        // Return does the first, and its acts are still y's and d's.
        const acting = acts.length === 0 ? {} : Object.assign({
            verb: verbOf(first),
            run: ofActs.run,
            actsOnly: !insideAfterActs && Beneath.actsOnly(acts, row.actsOnly)
        }, Ready.leaving(first), firstOwn ? { returns: firstOwn }
            // Return does the first act served, so the row refuses a walk where that act's
            // own row does (actRow): unmarked, an ask's row was offered on his screen for
            // the yes its Release It refused (a council, 2026-12-14).
            : { refusesWalks: refusesWalk(first) },
            // Return's act asking for words asks the first in the field, the row its chip.
            firstOwn || Forms.fieldsOf(first).length === 0 ? {}
                : fieldOf(key, first, 0, first.ask, row.name ?? ""),
            // A row that is an act is asked as the place makes it, else as it's served, Close
            // saying what stays.
            row.kind !== "act" ? {}
                : firstOwn ? { askedAs: firstOwn.askedAs, leaves: firstOwn.leaves }
                : Confirm.asking(first));
        // A row asking Joel to be sure, or that is an act (an orchestration's Stop), holds its
        // act alone, as the shell's own do, so the key language reads that act's command
        // (Catalogue.endsSomething) rather than a row of verbs; an act stepping into rows, as a
        // meeting's Show in Calendar or Cancel the daemon serves, holds those (RTOIMQ, 2026-11-12).
        if (acts.length > 0 && row.sure !== true && (row.kind !== "act" || steps))
            Object.assign(acting, { verbs: verbs, targets: verbs });
        // A row whose Return copies is a value, drawn as Provider.qml's
        // copyRow draws one, and what it copies is what y joins, unless its
        // words are asked for, which y says it can't join (`alone`), and
        // which keeps the launcher until they're copied (ReadyRows.js's leaving).
        const copying = Ready.actForm(first) !== "copy" ? {} : {
            figure: true,
            plain: true,
            now: !Forms.copyAsked(first),
            copies: ofActs.copies,
            alone: Forms.copyAsked(first)
        };
        const side = sideDrawn(row, key, fields);
        const items = side.items;
        const shown = side.shown;
        // What it wears with its side, made ready to draw: the foot says the note the row
        // does, so one kept is kept for both.
        const worn = {
            // Made its characters once, here (ReadyRows.js's glyphOf).
            glyph: Ready.glyphOf(shown.glyph ?? "", Theme.glyph),
            hue: shown.hue ?? "",
            note: noteOf(shown),
            // Its bar, strip or spark, { shape, values, warn }, as served.
            graph: shown.graph ?? null
        };
        return maker.member(Object.assign({
            key: KeysServed.keyMade(row, key, ready.servedBy),
            thing: !!row.drawer,
            name: row.name ?? "",
            // A heading names the rows under it and is never one: no move
            // rests on it, and a search shows none (launcher/Headings.js).
            heading: row.kind === "heading"
        }, worn, {
            side: Ready.sideJoined(items),
            // Each item, so the row keeps an item's width and draws its hue.
            sideItems: items,
            reads: row.reads ?? "",
            state: sayingOf(key, acts, Ready.stateOf(row), worn.note),
            unfinished: row.unfinished === true,
            // A row a step in that asks Joel to be sure, so its Return does
            // its act (Launcher.lands), as an act that can't be taken back is.
            sure: row.sure === true,
            // An act done with, drawn dimmed, its acts none, so Return asks
            // nothing (RCTRF8's Firmware, 2026-11-11).
            gone: row.gone === true,
            // Only a row serving a drawer holds one, so a row without, as
            // Power's Charger is, isn't taken for a thing missing its say
            // (goes-places' undrawn, KP0L6A's 439b18d9).
            drawer: row.drawer ? drawing(row, key, acting.verbs && !steps ? acts : [], firstOwn)
                : undefined,
            // One served apart is asked as it's drawn and in a round trip on,
            // so a terminal's show asks again (Launcher.qml's drawerOf).
            drawerUnread: typeof row.drawer === "string" ? unread(row) : undefined,
            // And named by its key, which a place says to its daemon as what is out while
            // the selection rests on the row (MyceliumPlaces.qml's shown).
            drawerKey: typeof row.drawer === "string" ? row.drawer : undefined
        }, side.waits ? { sideWaits: true } : {}, acting, asking, copying, fields ?? {},
            // A place's own mark, hue, note or graph for the row is made of the row served,
            // so while the side waits what the place gave it last stands over them.
            side.waits ? FirstRead.over(worn, shown.own, fields) : {}, {
            // A place giving the row its own rows to step into, as a screen its light, holds
            // more than the daemon's acts, which alone say whether it holds them only.
            actsOnly: typeof fields?.verbs === "function" ? fields.actsOnly === true
                : fields?.actsOnly ?? acting.actsOnly,
            // The words it's found by beyond its name, the daemon's and the
            // place's, made ready to match as the search reads them
            // (Launcher.qml's hiddenWords), once for each text.
            keywords: keywordsMade(Ready.keywordsOf(row.keywords, fields?.keywords))
        }));
    }

    // What thing() reads of a row's acts, and the closures it holds them
    // by: its acts as rows, made once it's first asked for them and kept
    // with the row, so an opening asking the cursor's row for its keys
    // again makes none, a row made again making its acts again; its
    // Return; and what a Return that copies copies.
    function rowActs(row, key, acts) {
        const first = acts[0] ?? null;
        const steps = acts.some(one => one.step === "rows");
        const own = one => typeof actMade === "function" ? actMade(key, one, row) : null;
        const firstOwn = first ? own(first) : null;
        let acted = null;
        return {
            first: first,
            steps: steps,
            firstOwn: firstOwn,
            verbs: () => {
                if (steps && !insideAfterActs)
                    return Beneath.led(inside(key), first?.into ? rowAt(first.into) : null);
                if (acted === null) {
                    repeats[key] = repeats[key] ?? {};
                    const kept = Ready.actKeys(acts, repeats[key]);
                    acted = acts.map((one, at) => (at === 0 ? firstOwn : own(one))
                        ?? actRow(key, one, kept[at]));
                }
                if (!insideAfterActs)
                    return acted;
                // The step into its rows is what listed them, so it's no row among them:
                // Code's Switch Branch listed one named by its key, `verb:more`, and nothing
                // else (2026-12-16, pressed in a VM).
                const listed = acted.filter((_, at) => acts[at].step !== "rows");
                const parts = inside(key);
                if (parts.length > 0)
                    parts[0].gap = listed.length > 0;
                return listed.concat(parts);
            },
            run: () => act(key, first),
            copies: () => Ready.copyOf(first, Date.now(), timeWords)
        };
    }

    // A row's drawer, made as it's asked for, its acts listed beside it.
    function drawing(row, key, listed, firstOwn) {
        return () => actsNamed(drawerOf(row, key), listed, firstOwn);
    }

    // Whether a drawer served apart is yet to come.
    function unread(row) {
        return () => !(row.drawer in held);
    }

    // How a row stands in the foot: as the daemon serves it, or, where one of its acts says how
    // it goes or asks for words, what that last said, until the launcher closes.
    function sayingOf(key, acts, served, note) {
        if (!acts.some(one => one.streams === true || Forms.fieldsOf(one).length > 0))
            return served;
        return () => saying[key] ?? (served ? served() : note);
    }

    function said(key, words) {
        const now = Object.assign({}, saying);
        if (words === undefined)
            delete now[key];
        else
            now[key] = words;
        saying = now;
    }

    // What makes a row ask the `at`th of the words `one` asks for, in the field, the prompt its
    // words key's `ask`, typed as Prompt draws a secret where it's one, `chip` said beside it
    // (ready-rows.md's `fields`). Each answer is set in `ask` at its `into`, held only here.
    function fieldOf(key, one, at, ask, chip) {
        const field = Forms.fieldsOf(one)[at];
        return {
            ask: Words.of(field.ask).ask ?? "",
            secret: field.secret === true,
            chip: chip,
            fills: { ready: ready, key: key },
            given: answer => fieldAnswered(key, one, at,
                Forms.answeredInto(ask, field.into, answer),
                field.secret === true ? chip : answer)
        };
    }

    // An answer given: the next field asked in this one's place, so one step out leaves them
    // all, or, after the last, the ask sent. The chip of the next is the answer before it,
    // never a secret.
    function fieldAnswered(key, one, at, ask, chip) {
        const fields = Forms.fieldsOf(one);
        if (at + 1 >= fields.length) {
            if (filling?.key === key)
                filling.sent = true;
            asked(key, one, ask);
            return;
        }
        const launcher = maker?.launcher;
        const next = maker.thing(Object.assign({
            key: `${key}:${fields[at + 1].into}`,
            what: "",
            verb: at + 2 >= fields.length ? verbOf(one) : "next",
            name: served(key)?.name ?? "",
            stays: true,
            state: () => saying[key] ?? ""
        }, fieldOf(key, one, at + 1, ask, chip)));
        refilling = true;
        if (fillsHere(launcher?.asking, key))
            launcher.back();
        launcher?.ask(next);
        refilling = false;
        filling = { key: key, sent: false };
    }

    function fillsHere(row, key) {
        return row?.fills?.ready === ready && (key === undefined || row.fills.key === key);
    }

    // The field asking or let go: a row of these asking is the words under way, said anew; a
    // step out of them before the last was sent lets every answer go, and the foot says so.
    function askingMoved() {
        if (refilling)
            return;
        const asking = maker?.launcher?.asking ?? null;
        if (filling !== null && !fillsHere(asking, filling.key)) {
            if (!filling.sent)
                said(filling.key, (Words.field.becoming ?? {}).dropped ?? "");
            filling = null;
        }
        if (filling === null && fillsHere(asking)) {
            filling = { key: asking.fills.key, sent: false };
            said(filling.key, undefined);
        }
    }
    Connections {
        target: ready.maker?.launcher ?? null
        ignoreUnknownSignals: true

        function onAskingChanged() {
            ready.askingMoved();
        }
    }

    function keywordsMade(words) {
        return words === "" ? null : Fuzzy.kept(words);
    }

    // The acts of a row the launcher can do here: a step into the drawer only where the launcher
    // steps into one, so nothing offered does nothing. Going to a program is always offered,
    // since the daemon serves it only where it found the program's entry. An open in a program
    // keeps that program's name as Programs shows it (`program`), read while its entry's here,
    // so one gone by Return is named in saying it opened nothing.
    function actsOf(row) {
        const launcher = maker?.launcher;
        for (const one of row?.acts ?? []) {
            const why = Forms.misformed(one);
            if (why !== "" && !(one.key in misformed)) {
                misformed[one.key] = true;
                console.info(`launcher: ${actSaid(one)} refused: ${why}`);
            }
        }
        const named = {};
        const here = id => {
            const entry = DesktopEntries.byId(id);
            if (entry)
                named[id] = entry.name;
            return entry !== null;
        };
        return Ready.actsOf(row, here)
            .filter(one => one.step !== "drawer" || typeof launcher?.intoDrawer === "function")
            .map(one => Ready.openedIn(one) in named
                ? Object.assign({ program: named[Ready.openedIn(one)] }, one) : one);
    }

    // What a program a link opens in runs, by its desktop entry's id, as
    // the launcher runs it (Provider.qml's command), or null where it's gone.
    function commandOf(id) {
        const entry = DesktopEntries.byId(id);
        return entry && maker ? maker.command(entry) : null;
    }

    // The verb an act says, words.json's for its key.
    function verbOf(one) {
        return Ready.verbOf(one, Words.verb(one.key));
    }

    // An act as a row of its own, among a row's verbs, kept by `kept`
    // (ReadyRows.js's actKeys), its words by its own key.
    // Its words are read in the state it's served in (`wordState`), as Trust It reads once
    // trusted, so the : line names the command for it too; one its words say ends something in
    // use, as Disconnect It does, is d's or carries `ends`, as the shell's own are
    // (Words.ending), so Return found on it writes its command rather than doing it. One served
    // with an `undo`, an ask of its own, is one u takes back by asking that, as Disconnect It's
    // joins again (2026-11-13).
    function actRow(key, one, kept) {
        const state = typeof one.wordState === "string" ? one.wordState : "";
        const worded = Ready.actWorded(one, { name: Words.name(one.key, state),
            glyph: Words.glyph(one.key, state), actKey: Words.actKey(one.key, state),
            note: Words.of(one.key, state).note }, Theme.glyph);
        // `worded` gives its name, glyph, side and note, and the key normal does it
        // by on its row, as Asks' r refuses (Launcher.qml's doKeyed).
        const asks = Forms.fieldsOf(one).length === 0 ? {}
            : fieldOf(key, one, 0, one.ask, served(key)?.name ?? "");
        const stands = sayingOf(key, [one], undefined, worded.note ?? "");
        return maker.thing(Object.assign({
            key: KeysServed.keyServed(kept ?? one.key, ready.servedBy),
            wordsId: one.key,
            wordState: state,
            state: stands,
            what: "",
            verb: Ready.verbOf(one, Words.verb(one.key, state)),
            hue: "action",
            // An ask stays open, as a row's first act does, so its row shows what it changed
            // and the foot how it goes (ready-rows.md; 2026-11-13).
            stays: Ready.leaving(one).stays,
            now: Ready.leaving(one).now,
            later: Ready.leaving(one).later,
            copies: Ready.actForm(one) === "copy"
                ? () => Ready.copyOf(one, Date.now(), timeWords) : undefined,
            alone: Forms.copyAsked(one),
            refusesWalks: refusesWalk(one),
            undo: Ready.actForm(one.undo) === "ask" ? () => act(key, one.undo) : undefined,
            run: () => act(key, one)
        }, Confirm.asking(one), Words.ending(one.key), worded, asks));
    }

    // Whether a served act refuses a walk from outside itself, as its place says
    // (walkWithheld): read of Return's act before every other ground a walk is held by
    // (launcher/Reached.js's hisAlone), so only true itself says so.
    function refusesWalk(one) {
        return typeof walkWithheld === "function" && walkWithheld(one) === true;
    }

    // Does an act the row of `key` serves: copies its words, opens its link
    // through niri, steps within the launcher, or asks it of the daemon.
    function act(key, one) {
        const launcher = maker?.launcher;
        switch (Ready.actForm(one)) {
        case "copy": {
            if (Forms.copyAsked(one)) {
                copyAsked(key, one);
                return;
            }
            const words = Ready.copyOf(one, Date.now(), timeWords);
            if (words !== "")
                Quickshell.clipboardText = words;
            alsoAsked(one);
            return;
        }
        case "open": {
            const opened = Ready.opened(one, id => commandOf(id), Words.field.becoming ?? {});
            if (opened.run === null) {
                notOpened(key, one, opened.why);
                return;
            }
            Niri.spawn(opened.run);
            alsoAsked(one);
            return;
        }
        case "go": {
            // The entry's looked up here, at Return, never as rows are
            // made, and only where no window of it is open.
            const where = Ready.going(one, Niri.byApp, Niri.byApp[one.go.toLowerCase()]
                ? null : DesktopEntries.byId(one.go));
            if (where?.window !== undefined)
                Niri.act({ FocusWindow: { id: where.window } });
            else if (where?.entry && maker)
                Niri.spawn(maker.command(where.entry));
            alsoAsked(one);
            return;
        }
        case "step":
            if (one.step === "rows")
                launcher?.enter(Beneath.entered(rowAt(key), one.into ? rowAt(one.into) : null));
            else
                launcher?.intoDrawer(rowAt(key));
            return;
        case "ask":
            if (Ready.closes(one))
                shut(key, one);
            else if (asksAgain(key, one))
                asked(key, one);
        }
    }

    // Whether Return on a row's act is asked once for the row as it's served: a Return more
    // sends nothing until the daemon serves that row anew, which says the act stands to be
    // done again, or the ask is refused, or goes unanswered as long as a hold waits. For a
    // place whose acts take a moment to show: a cell parked is offered Park until its page
    // is told again, and each Return until then steered it once more (a council,
    // 2026-12-14). Off elsewhere, where a level stepped by a held key is asked each time.
    // An ask the place makes itself, as its Talk does with his words, is never held back.
    property bool asksOnce: false
    readonly property var askedOnce: ({})
    // How long an ask is waited on where no launcher says how long it holds a row becoming.
    readonly property int answeredWithin: 5000
    function asksAgain(key, one) {
        const was = askedOnce[`${key}\n${one.key}`];
        if (!asksOnce || was === undefined || was.row !== served(key))
            return true;
        const waits = maker?.launcher?.becomingWithin ?? answeredWithin;
        return !was.answered && Date.now() - was.at >= waits;
    }

    // An act as its lines in the journal say it: by its key with reports on, and
    // otherwise by its verb alone (ActsSaid.actShown), since what follows may be
    // an agent's id or a calendar's words.
    function actSaid(one) {
        return ActsSaid.actShown(one.key, Options.reports);
    }

    // Why an act was refused or withheld, as its line in the journal says it: quoted
    // with reports on, and otherwise by how many letters, as typed words are
    // (Presented.typedShown), since a daemon's words can name a row (Y2YBTS,
    // 2026-11-20, 41ca61c4). With them off, a refusal's `answer` gives its code, or
    // that none came, beside the count (ActsSaid.codeShown), so the line still
    // tells a daemon refusing from one gone. A code, no one's words, is said whole,
    // by the rule the : line's late refusals are said by (ActsSaid.refusalShown).
    function whySaid(why, answer) {
        const code = answer === undefined ? "" : ActsSaid.codeShown(answer);
        return ActsSaid.refusalShown(why, code, Options.reports);
    }

    // An open whose program went between its rows being listed and Return opens nothing and says
    // so as a refused ask does, on the next opening, since the launcher has gone by then; nothing
    // was done, so nothing else it asks is sent.
    function notOpened(key, one, why) {
        const row = served(key);
        const shown = KeysServed.keyMade(row ?? {}, key, ready.servedBy);
        const gone = Presented.quoted(Ready.openedIn(one));
        console.info(`launcher: ${actSaid(one)} opened nothing, its ${gone} gone`);
        maker?.becomes(shown, rowAt(key), row?.name ?? "", verbOf(one), { done: () => false });
        maker?.refused(shown, why);
    }

    // Copies a copy whose words its daemon gives only at Return, asked on the rows' own
    // connection, then put on the clipboard as every copy is, so a shared screen hides it as it
    // hides any (Shared.js). A Wayland program sets the clipboard only while it holds the keys,
    // so Return keeps the launcher until the words are on it, then shuts it saying it copied;
    // y keeps it, flashing the row once copied (Launcher.qml's yanked). A refusal, or no answer
    // within ActForms.js's COPY_WAIT, is said at once while it's open. Closing it ends the wait,
    // said on its next opening, and its words then copy nothing, since the keys and the
    // clipboard may be another's by then; so a walk from outside (Launcher.qml's walkTold), told
    // done once its act has run, is told it copies only from the launcher, with Return. A newer
    // one ends the wait of one before it quietly, as nothing went wrong. Moved on since (standing),
    // it copies nothing and says so, rather than copy over his or shut the launcher under his keys.
    property var copyWaiting: null
    // How many times the clipboard changed, counted rather than read, since reading it may wait
    // on the program that holds it.
    property int clipped: 0
    Connections {
        target: Quickshell
        ignoreUnknownSignals: true

        function onClipboardTextChanged() {
            ready.clipped += 1;
        }
    }
    function copyAsked(key, one) {
        const launcher = maker?.launcher;
        const words = Words.field.becoming ?? {};
        const name = toldName(key);
        const yanked = launcher?.yankedAlone;
        if (launcher && (launcher.open !== true || Array.isArray(launcher.walkTold))) {
            console.info(`launcher: ${actSaid(one)} asked nothing: walked, or the launcher's shut`);
            launcher.toldNot(name, "copy", words.onlyOpen ?? "");
            return;
        }
        copyWaiting?.(true);
        copyWait.stop();
        copyWaiting = null;
        const stood = Forms.standing(launcher, clipped);
        copyWait.restart();
        const ender = Forms.askCopy(one, link, copy => {
            copyWait.stop();
            copyWaiting = null;
            if (launcher && launcher.open !== true) {
                console.info(`launcher: ${actSaid(one)} copied nothing: the launcher closed first`);
                launcher.toldNot(name, "copy", words.closedFirst ?? "");
                return;
            }
            if (launcher && Forms.movedOn(stood, Forms.standing(launcher, clipped))) {
                console.info(`launcher: ${actSaid(one)} copied nothing: moved on first`);
                launcher.toldNot(name, "copy", words.movedOn ?? "");
                return;
            }
            console.info(`launcher: ${actSaid(one)} copied`);
            Quickshell.clipboardText = copy;
            alsoAsked(one);
            if (typeof yanked === "function")
                yanked();
            else
                launcher?.shutCopied();
        }, answer => {
            copyWait.stop();
            copyWaiting = null;
            const why = Ready.refusal(answer, words);
            console.info(`launcher: ${actSaid(one)} refused: ${ActsSaid.codeShown(answer)}`);
            launcher?.toldNot(name, "copy", why);
        });
        // Ended at once, as with no connection, it has no wait left to end.
        copyWaiting = copyWait.running ? ender : null;
    }
    Timer {
        id: copyWait
        interval: Forms.COPY_WAIT
        onTriggered: {
            const waited = ready.copyWaiting;
            ready.copyWaiting = null;
            console.info(`launcher: a copy's wait ran out ${waited ? "waiting" : "with none"}`);
            waited?.();
        }
    }
    // The launcher closing ends a copy's wait, told as closed first, so a late answer neither
    // copies into what Joel did since nor shuts an opening he began after.
    Connections {
        target: ready.maker?.launcher ?? null
        ignoreUnknownSignals: true

        function onOpenChanged() {
            const launcher = ready.maker?.launcher;
            const waited = ready.copyWaiting;
            if (launcher?.open === true || !waited)
                return;
            copyWait.stop();
            ready.copyWaiting = null;
            // Shut by another copy he chose instead, it ends quietly, as a newer asked one does.
            if (launcher?.parting === "copied") {
                waited(true);
                return;
            }
            console.info("launcher: a copy's wait ended: the launcher closed first");
            waited({ error: { code: "closed", said: Words.field.becoming?.closedFirst ?? "" } });
        }
    }

    // Sends what an act the shell did asks besides, once it's done, as a
    // notice gone to is read (ReadyRows.js's alsoOf). Nothing waits on it:
    // its row moves as the daemon tells the change, so a refusal goes to
    // the journal alone, the row as it was saying it on screen.
    function alsoAsked(one) {
        const also = Ready.alsoOf(one);
        if (also === null)
            return;
        link.ask(also, answer => {
            const why = Ready.refusal(answer, Words.field.becoming ?? {});
            if (why !== "")
                console.info(`launcher: ${actSaid(one)}'s also refused: ${whySaid(why, answer)}`);
        });
    }

    // An act the place's stamp won't send as it's asked, as a yes to a
    // secret ask walked from outside the launcher, which only Joel's own
    // key press grants: nothing is sent or drawn, and it's journalled and
    // told as Joel next opens the launcher, as a shut act's refusal is.
    function withheld(key, one) {
        const why = (typeof whyWithheld === "function" ? whyWithheld(key) : undefined)
            ?? Words.field.becoming?.keyed ?? "";
        console.info(`launcher: ${actSaid(one)} withheld: ${whySaid(why)}`);
        maker?.launcher?.toldNot(toldName(key), one.ask.act ?? verbOf(one), why);
    }

    // Asks an act that shuts the launcher, as a paste does, which holds
    // nothing drawn, since nothing is drawn by the time it's answered. A
    // refusal is journalled at once and told as Joel next opens the
    // launcher, in the daemon's words, so nothing fails silently.
    function shut(key, one) {
        const name = toldName(key);
        const refused = (why, answer) => {
            console.info(`launcher: ${actSaid(one)} refused: ${whySaid(why, answer)}`);
            maker?.launcher?.toldNot(name, one.ask.act ?? verbOf(one), why);
        };
        const words = Words.field.becoming ?? {};
        const ask = stamped(key, one.ask);
        if (ask === null) {
            withheld(key, one);
            return;
        }
        if (!link) {
            refused(Ready.refusal(null, words), null);
            return;
        }
        link.ask(ask, answer => {
            const why = Ready.refusal(answer, words);
            if (why !== "")
                refused(why, answer);
        });
    }

    // Asks an act of the daemon on the rows' own connection, its row drawn at once as the act
    // says it becomes, made as the place makes its rows, until the daemon serves it so. An act
    // that says nothing of how its row reads holds the row as it is until it's answered. Either
    // is taken back with the daemon's words if it's refused, or the launcher's if it isn't
    // answered, so nothing fails silently (launcher/Becoming.js). `given` is the ask with the
    // words its fields asked for set in it, else the act's own is sent.
    function asked(key, one, given) {
        const ask = stamped(key, given ?? one.ask);
        if (ask === null) {
            withheld(key, one);
            return;
        }
        if (one.streams === true) {
            streamed(key, one, ask);
            return;
        }
        const row = served(key);
        if (!row || !link) {
            // Nothing is sent, so a walk from outside isn't answered done
            // (Launcher.qml's walkedRun).
            const becoming = Words.field.becoming ?? {};
            maker?.launcher?.walkRefused?.(link ? becoming.couldNot ?? ""
                : Ready.refusal(null, becoming));
            return;
        }
        acted(key, one);
        // What it becomes may be another row, as a charge limit's stop
        // becomes the limit's own row, so that row is the one held.
        const into = one.becomes ?? null;
        const becomesKey = into?.key ?? key;
        const shown = into ? KeysServed.keyMade(into, becomesKey, ready.servedBy)
            : KeysServed.keyMade(row, key, ready.servedBy);
        // The row as it was served when asked, which says whether a Return more asks again
        // (asksAgain), and whether the ask was answered.
        const once = { row: row, at: Date.now(), answered: false };
        const act = `${key}\n${one.key}`;
        askedOnce[act] = once;
        const notDone = why => {
            if (askedOnce[act] === once)
                delete askedOnce[act];
            maker?.refused(shown, why);
        };
        const becomes = into ? ready.make(into, becomesKey) : rowAt(key);
        const how = one.becomes ? undefined : { done: () => once.answered };
        maker?.becomes(shown, becomes, toldName(key), one.ask.act ?? verbOf(one), how);
        const words = Words.field.becoming ?? {};
        // An act that reads its own answer too, as a Talk whose words may have to be
        // kept does (Agents' topTalk), is handed it once the row has said it.
        const send = ask => link.ask(ask, answer => {
            const why = Ready.refusal(answer, words);
            if (why === "")
                once.answered = true;
            else
                notDone(why);
            one.heard?.(answer);
        });
        if (one.token !== true) {
            send(ask);
            return;
        }
        // Asked as the act is done, never ahead, since niri gives a token
        // only for the input just made; without one it isn't sent, as its
        // sender couldn't come forward, and says so.
        Quickshell.activationToken(token => {
            const tokened = Forms.tokened(Object.assign({}, one, { ask: ask }), token);
            if (tokened === null)
                notDone(words.couldNot ?? "");
            else
                send(tokened);
        });
    }

    // Asks an act whose daemon says how it goes as it goes, as a Wi-Fi join's stages: nothing
    // is held drawn, and its row says in the foot each step's `said`, then how it ended, a
    // refusal in the daemon's words or the launcher's, never a card (ready-rows.md's
    // `streams`). Done, the words it asked for are put away, back to the row that asked. The
    // journal names the act and why, never what was asked, which may hold a password.
    function streamed(key, one, ask) {
        const words = Words.field.becoming ?? {};
        if (!link) {
            said(key, Ready.refusal(null, words));
            maker?.launcher?.walkRefused?.(Ready.refusal(null, words));
            return;
        }
        asksMade[key] = (asksMade[key] ?? 0) + 1;
        const mine = asksMade[key];
        said(key, undefined);
        link.ask(ask, answer => {
            if (asksMade[key] !== mine)
                return;
            const why = Ready.refusal(answer, words);
            if (why !== "") {
                console.info(`launcher: ${actSaid(one)} refused: ${ActsSaid.codeShown(answer)}`);
                said(key, why);
                return;
            }
            if (typeof answer.said === "string" && answer.said !== "")
                said(key, answer.said);
            const launcher = maker?.launcher;
            if (answer.done !== false && fillsHere(launcher?.asking, key))
                launcher.back();
        });
    }

    // As the minute turns while drawn, the rows saying a time that can read
    // differently by then are made again, and only those, and those saying
    // a day once the day has turned too; started at the next whole minute,
    // so the words turn as the clock does. Nothing runs while it's shut.
    Timer {
        running: ready.drawn && ready.timed > 0
        repeat: true
        interval: 60000 - Date.now() % 60000
        onTriggered: {
            ready.turned();
            interval = 60000 - Date.now() % 60000;
        }
    }
    onDrawnChanged: {
        if (drawn) {
            turned();
            return;
        }
        saying = {};
        filling = null;
        // What was typed inside a row goes with what was found (`ended` lets both go): left,
        // Code's files by name for the last opening's words were listed at the next unasked,
        // a file deleted since among them (a council, 2026-12-09).
        ended();
    }

    // Lets go of every row made, so each is made again as it's next asked
    // for, when what the place makes of a record has changed though no
    // record has, as Copies' do while the screen is shared.
    function remade() {
        for (const key of Object.keys(made))
            delete made[key];
        placings += 1;
    }

    // Lets go of the rows made of `keys` alone, the rest kept as made, where a place knows
    // which of its rows read what changed; says how many it let go.
    function letGo(keys) {
        const gone = keys.filter(key => key in made);
        for (const key of gone)
            unmade(key);
        if (gone.length > 0)
            placings += 1;
        return gone.length;
    }

    // Lets go of the rows of `keys` that a search found apart from the watch (`foundMade`),
    // and says how many. Made of its answer, such a row went only as another answer took
    // that one's place, so a cell found before its session was heard kept the Return it
    // was made with for as long as its words stayed typed. Apart from letGo, whose other
    // callers name rows of the watch's own and let none of these go.
    function foundLetGo(keys) {
        const gone = keys.filter(key => key in foundMade);
        for (const key of gone)
            delete foundMade[key];
        if (gone.length > 0)
            placings += 1;
        return gone.length;
    }

    // The rows whose words the clock has moved on since they were made,
    // let go of, so they're made again as they're next drawn: those saying
    // a minute, and once the day has turned every one saying a time.
    function turned() {
        const daily = dayTaken();
        if (eachMinute > 0 || daily)
            staleLetGo(key => daily || ticking[key] === "minute");
    }

    // The day's turn alone, for a place whose clock tells it while the
    // launcher is shut: only the rows saying a day are walked, and only
    // once the day has turned, so no minute makes a row shut; how many it
    // let go of, or -1 while the day stands. Left to the next opening,
    // the first after midnight walks every row held inside what Joel
    // feels. Seen of it: Now's whole turn took 37 and 33 ms in the two
    // such openings of 2026-12-12 and 13, where no other of 133 gave it
    // 8, and the walk alone over 1127 rows saying a moment, as many as
    // his looks done with, took 18 ms on a build machine. Not timed on
    // his. An opening that comes before a turn is heard shut in the new
    // day, as in its first minute or straight after a resume, still
    // walks them. The rows saying a minute wait for the opening, whose
    // turn walks them whatever the day.
    function dayTurned() {
        return dayTaken() ? staleLetGo(key => ticking[key] === "day") : -1;
    }

    // Takes the day's turn: whether the day has turned since the rows
    // were last said on one, which from here is the day they're said on,
    // so it answers yes once a day. Only the two turns above ask it,
    // each walking as it does; asked by anything else, the rows saying a
    // day would keep yesterday's words until the next.
    function dayTaken() {
        const today = Qt.formatDate(new Date(), "yyyy-MM-dd");
        const moved = today !== saidOn;
        saidOn = today;
        return moved;
    }

    // Lets go of each row made that's `due` and reads differently by the
    // clock now than as it was made, and says how many.
    function staleLetGo(due) {
        let gone = 0;
        for (const key of Object.keys(ticking)) {
            if (!(key in made) || !due(key))
                continue;
            if (key in clocked && clocked[key] === clockSaid(served(key)))
                continue;
            delete made[key];
            gone += 1;
        }
        if (gone > 0)
            placings += 1;
        return gone;
    }
}
