// Now, a collection, and Super+O's: a row for each glyph in the
// margin (Margin.qml), saying in words what the glyph only pictures. Each
// row is the glyph in the colour the margin gives it, the piece's name, and
// how it stands at the right, with what more there is to know in the footer
// while it's picked. They're listed in Now's groups, what wants Joel first,
// then what reaches other people, what's playing and the modes left on, and
// by name within each (NowGroups.js), so what can need him leads and one keeps
// its place while its group stands. Now's top never changes (docs/design.md,
// home is a few places): what waits on Joel first, then Now's own rows, the
// time, the date, the location, the weather and the next meeting, and only
// then what else is on, which comes and goes below them. What each asks
// of Joel shows in its glyph's colour too. Return does a piece's first
// action, and the
// right arrow steps into the rest.
//
// It holds nothing of its own: the pieces are the margin's (Facts.qml), so
// a glyph and its row come and go together, and it adds no row to a search.
// It's home's first row, Now, saying what's in it by name.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../Hearing.js" as Hearing
import "../Kept.js" as Kept
import "../Marks.js" as Marks
import "../WaitingCleared.js" as Cleared
import "../When.js" as When
import "Ago.js" as Ago
import "AnswersUngiven.js" as AnswersUngiven
import "AskChanged.js" as AskChanged
import "AskLife.js" as AskLife
import "ForYou.js" as ForYou
import "ForYouCells.js" as Cells
import "ForYouDrawers.js" as ForYouDrawers
import "ForYouFilter.js" as Filter
import "ForYouAsks.js" as ForYouAsks
import "ForYouClears.js" as ForYouClears
import "ForYouGone.js" as ForYouGone
import "ForYouLater.js" as ForYouLater
import "Lately.js" as Lately
import "Letters.js" as Letters
import "LookForm.js" as LookForm
import "Looks.js" as Looks
import "LookCopies.js" as LookCopies
import "LookPlaces.js" as LookPlaces
import "LookStands.js" as LookStands
import "LookWants.js" as LookWants
import "NowGroups.js" as Groups
import "Showing.js" as Showing
import "Order.js" as Order
import "Moment.js" as Moment
import "NeedsYou.js" as NeedsYou
import "NotPresenting.js" as NotPresenting
import "Here.js" as Here
import "Keeping.js" as Keeping
import "PlaceRow.js" as PlaceRow
import "ActsSaid.js" as ActsSaid
import "Presented.js" as Presented
import "SessionRow.js" as SessionRow
import "Sprouting.js" as Sprouting
import "TalkAnswers.js" as TalkAnswers
import "TalkSentOn.js" as TalkSentOn
import "../pieces/Holding.js" as Holding

Provider {
    id: provider

    what: "on"

    // Named Now, as the vocabulary says (Words.qml), under the calendar
    // clock.
    collection: Words.collection("on", { searched: false })
    // What waits on Joel is found by its words too, since Now is its one
    // home: the rest of what's on each has a place of its own to be found
    // in, which is why the collection adds no row to a search.
    things: [waiting, location]
    // Found by those words from home, For You is the first step the
    // launcher holds, its row saying no source for it, so no step is Now's
    // own. It's asked what it holds there as it is held under Now's own
    // rows (Provider.qml's leadsBy): with For You's key no key held of
    // Now's, nothing Now heard in such a For You was listed again or said
    // to the launcher, and what he read moved only as the launcher showed
    // again after an act of his (SJG6VB's run on niri, 2026-12-18).
    leadsBy: "on:waitingOnYou"

    // What the thing is where the launcher has a row of its own for it, by
    // its mark, so one found in both is listed once (Rank.identity).
    readonly property var same: ({
        awake: "session:awake",
        quiet: "session:quiet",
        saver: "session:profile",
        recording: "session:recording"
    })

    // Made only while Now's rows are wanted (Provider.qml's whileWanted),
    // as are its location's, For You's own, Later's and History's, since
    // a piece moving, the minute turning and anything For You counts each
    // made them again: 199 in four minutes with the launcher shut on
    // Joel's shell (YQZGPC, 2026-11-10). The tray's number is needsNow's,
    // and home's row says what homeItems reads, so neither waits on them.
    readonly property var all: whileWanted("all", () => Hearing.reader("Now's rows after", () => {
        const lit = Facts.all.filter(fact => fact.entry.mark !== null && fact.piece
            && fact.piece.present && fact.piece.active && above(fact) === "");
        // What waits on Joel, then this moment's rows, which are always
        // there, so the top never moves; then what came for him that asks
        // nothing of him (latelyInForYou); then the rest by group, what wants
        // Joel first, and by name within each, so a row keeps its place
        // while its group stands (NowGroups.js).
        keepingBegun(piecesKept);
        for (const mark of Object.keys(piecesNow))
            delete piecesNow[mark];
        for (const fact of lit)
            piecesNow[fact.entry.mark] = fact.piece;
        const rows = lit.map(fact => ({
            group: fact.piece.group,
            name: fact.piece.title,
            row: own(fact) ?? keptOr(piecesKept, fact.entry.mark, pieceSays(fact),
                () => made(fact))
        }));
        keptOnly(piecesKept);
        // What sessions landed that says what to try waits in For You, so
        // it's counted once there and never lifted here too (VKCF3Z,
        // 2026-11-10). For You's row and the location are whileWanted's
        // own, so each is read through `standing`, which makes it as it
        // stands when the launcher lists Now shut (Provider's asItStands).
        return [standing("waiting", waiting)].concat(momentAt(standing("location", location)),
            [standing("moved", movedRow)].filter(row => row !== null),
            latelyRows(Date.now()).filter(row => !latelyInForYou(row)),
            Groups.ordered(rows).map(each => each.row));
    }))
    // Said only when what the rows show has changed (Provider's
    // changedTo), since `all` is made again whenever any fact moves, and
    // each change said makes the launcher refresh (Joel, 2026-11-08: "weird
    // lag can happen").
    onAllChanged: changedTo(all)

    // Each piece's row, with its acts, kept while what it shows reads the
    // same: `all` is made again whenever any fact moves, and made every
    // lit piece's rows anew each time, about 12 a change on Joel's shell
    // (2026-11-10). What its row says is read from the piece as text
    // (pieceSays); what it does and draws is asked of the piece as it's
    // done, the piece by its mark as `all` last read it (piecesNow), since
    // a thing a piece stands for is made anew as its piece moves
    // (Facts.js). Written into, never reassigned, so it notifies nothing.
    readonly property var piecesKept: keeper()
    readonly property var piecesNow: ({})
    function pieceSays(fact) {
        const piece = fact.piece;
        return JSON.stringify([provider.same[fact.entry.mark] ?? "", piece.title, piece.value,
            piece.valueItems ?? [], piece.counts ?? null, parted(piece), piece.heldNames ?? null,
            piece.widest ?? null, piece.context ?? "", piece.markGlyph ?? "", Marks.tone(piece),
            Groups.actsRead(piece.actions), Groups.actsRead(piece.every), typeof piece.rows,
            typeof piece.drawer,
            piece.drawnBy ?? null]);
    }

    // This moment, Now's own rows, right after what waits on Joel and
    // before what else is on: the
    // Time, the Date, the Weather here and the next meeting today, each
    // a row of Now itself rather than inside a Today to step into (Joel,
    // 2026-10-28: "what is the difference between top level now and
    // today? it feels incongruent ... i want time in now also"). Each is
    // that thing's one row, the same wherever it shows (Joel, 2026-10-28:
    // "in now, time and date should be their fully interactive version
    // ... they need to be treated the same everywhere"): the time, the
    // date and the weather as the launcher places an answer
    // (Launcher.qml's resolved), named by the thing, what it says beside,
    // its parts a step in and Return copying it; the meeting as the
    // calendar provider's own row (`next`), whose Return joins it, or
    // steps into it where it can't be joined yet. A machine without the
    // calendar, or a day with no meeting left, has no meeting row, and one
    // that can't say the weather has none of it.
    readonly property var calendar: source("calendar")
    readonly property var weatherSource: source("weather")
    readonly property var meeting: calendar?.next ?? null

    function source(name) {
        return (provider.launcher?.sources ?? []).find(one => one.settings.name === name) ?? null;
    }

    // The reader's program, as the reader's own provider is given it and falls back
    // (ReaderProgram.qml), "" on a machine that has no reader: what reads the markdown
    // copy of a room's file (openLook).
    readonly property string readerProgram: {
        const reads = source("reader");
        return reads === null ? "" : String(reads.settings.reader ?? "reader");
    }

    // The weather here, as its answer says it, kept from one asking to the
    // next: read when the launcher opens, so it's there before Joel steps
    // into Now, and again whenever the weather hears from Open-Meteo. Its
    // answer asks again only once what it holds is a quarter of an hour
    // old, so opening often asks nothing.
    property var weather: null

    function reweather() {
        const row = weatherSource ? provider.launcher?.resolved?.("weather") ?? null : null;
        // Still asking, failed, or not knowing where here is, it keeps what
        // it last knew rather than blinking out.
        if (row)
            weather = row;
    }

    // An item with neither a window nor a session here is said in the foot where Go To or
    // Deal With It was pressed, never a press that does nothing (Joel,
    // 2026-11-17 00:12: "when i hit deal with it when a window is not
    // loaded from the launcher, nothing happens"). What goTo itself can't
    // open, Agents says (Sessions' unjoined, unhosted and unopened).
    Connections {
        target: WaitingOnYou

        function onUnfound(item) {
            provider.launcher?.tellOnOpen([[Words.name("on:waiting"),
                waitingSaid("unfound", {}), Theme.alert]]);
        }

        // His word on a to-do a session on another machine says that the
        // to-do daemon refused as no press mends: its row stands again, so
        // it says why here rather than coming back with nothing said.
        function onUnkept(item, how) {
            provider.launcher?.tellOnOpen([[Words.name("on:waiting"),
                waitingSaid("unkept", {}), Theme.alert]]);
        }

        // A clear on a to-do that the to-do daemon didn't keep, or didn't
        // take back: its row is where the daemon has it, so the foot says
        // which and what he can press, never a row back with nothing said.
        function onUncleared(item, how, code) {
            provider.launcher?.say([[Cleared.refusedSaid(how, code,
                Words.of("on:waiting").said ?? {}), ""]], true);
        }
    }

    Connections {
        target: provider.launcher

        function onOpenChanged() {
            if (!provider.launcher.open) {
                // What he saved for later is told its session as this
                // closes, so a u before then tells nothing (laterTells).
                provider.laterTells();
                // And so is what he cleared (clearsTells).
                provider.clearsTells();
                // A look he cleared is settled as this closes, so a u
                // before then wrote nothing (clearedSettle).
                provider.clearedSettle();
                // What Moved stepped into is looked at once he's done, as
                // it was shown as he stepped in.
                if (provider.movedStepped) {
                    provider.movedStepped = false;
                    provider.source("quests")?.looked(provider.movedSeen);
                    provider.movedSeen = [];
                }
                // Shut before Now woke, when it opened never left infinity,
                // so nothing else puts Desktop back where a shut launcher
                // keeps it (replaceLately), and the next opening would
                // start from where this one left it.
                const neverOpened = provider.openedAt === Number.POSITIVE_INFINITY;
                provider.openingAt = -1;
                provider.openedAt = Number.POSITIVE_INFINITY;
                if (neverOpened)
                    provider.replaceLately();
                // One open across an hour's turn held the looks' hour still;
                // it turns as it shuts, so an opening within the minute
                // finds it turned (hourTurnedShut).
                provider.hourTurnedShut(Date.now());
                return;
            }
            provider.openingAt = Date.now();
            if (!provider.asleep)
                provider.feltOpening(() => provider.opens());
        }
    }

    // When the launcher opened while Now slept, kept till Now wakes in its
    // turn (Launcher.qml's wakeNext), so its opening work runs in its own
    // slice, not in the turn the launcher opened in: the bindings on when
    // it opened, the notices over every one held, ran there inside the
    // launcher's unnamed "opening", about 12 of its 100 ms over twelve of
    // the keys lab's openings (its profile, 2026-11-20). -1 when shut, or
    // once its opening work has run.
    property real openingAt: -1
    onAsleepChanged: {
        if (!asleep)
            opensIfWaiting();
    }
    // Its opening work run now, while it waits for Now to wake in an open
    // launcher, as the notices' history is given again, which every change
    // to what it holds of a notice does. A notice come or read before then would be
    // held still from no opening (latelyNotices), so a row read under the
    // cursor would drop and come back as Now woke.
    function opensIfWaiting() {
        if (openingAt >= 0 && provider.launcher?.open)
            provider.feltOpening(() => provider.opens());
    }
    Connections {
        target: Notices

        function onHistoryChanged() {
            provider.opensIfWaiting();
        }
    }

    // Its work as the launcher opens, felt whole: the bindings on when it
    // opened and the hour its looks are split by run as they're set. When
    // it opened is when the launcher did, however late Now woke, so a
    // notice read since still holds still. Each part is felt by its own
    // name inside that, so a stall says which held it, "on opening's
    // weather 9", and "on opening" keeps only what follows the launcher's
    // open: in his journal "on opening" led the longest stalls of two of
    // the 23 openings past 30 ms on 2026-12-09, 25 ms between them, with
    // nothing saying which part, where a lab's whole turn is too short to
    // tell. So Now's figure in a stall is those names added up, and "on
    // opening" alone reads smaller than it did before them. Each is named
    // for what's written, and holds all that the write runs: the moment
    // it opened, the notices held still since and Lately placed again;
    // the hour, the looks split by it and what's given judged at it, and
    // only as an hour turns; the weather read; the time and the date
    // placed, which the launcher makes Time's and Today's rows for.
    function opens() {
        // Taken before it's set, so what setting it runs finds none waiting.
        const kept = provider.openingAt;
        provider.openingAt = -1;
        provider.felt("opening's moment", () => {
            provider.openedAt = kept >= 0 ? kept : Date.now();
        });
        provider.felt("opening's hour", () => {
            provider.looksHour = Math.floor(Date.now() / 3600000);
        });
        provider.felt("opening's weather", () => provider.reweather());
        // Placing the time and the date makes Time's and Today's rows, so
        // an opening into a place that shows none of Now's leaves them
        // stale until Now is wanted (H6EDLC, 2026-11-11), and one onto
        // Now's rows places them only once a minute has turned since they
        // were placed: each opening into For You made all 17 again with
        // nothing changed (2026-11-11). An opening elsewhere leaves them
        // for when Now's rows are wanted (onWantedChanged), which asks the
        // same: marking them stale as it opened made all 17 again within
        // the minute, whenever it came before Now fell asleep, as a loaded
        // machine's openings into For You did (2026-11-12).
        if (provider.wanted)
            provider.timePlacedIfStale();
    }

    // The time and the date placed if they're stale, felt by a name of its
    // own on both roads to it, an opening onto Now's rows and Now's rows
    // come to a turn later, so neither's placing is left unnamed in a
    // stall: a kept opening at home may hear it's wanted only after its
    // opening work has run.
    function timePlacedIfStale() {
        provider.felt("placing the time", () => provider.retimeIfStale());
    }

    // When the launcher last opened, so a notice read since stays where
    // Joel read it until it closes (latelyNotices).
    property real openedAt: Number.POSITIVE_INFINITY

    // The time and the date as the launcher places them, read rather than
    // bound: the launcher's answers are made from every provider's rows,
    // Now's among them, so a binding here would read itself back (a loop
    // Quickshell warns of as it starts). Read as the clock turns a minute,
    // as the launcher opens onto Now's rows or comes to them, and once the
    // shell has started.
    property var timeRow: null
    property var dateRow: null

    function retime() {
        const placed = id => provider.launcher?.resolved?.(id) ?? null;
        timeRow = placed("time");
        dateRow = placed("today");
        timedMinute = provider.minuteNow();
        timeStale = false;
    }

    // The minute the time and the date were last placed in, so an opening
    // within it keeps them, and the minute it is now.
    property real timedMinute: -1

    function minuteNow() {
        return Math.floor(Date.now() / 60000);
    }

    // Whether the clock said a minute turned while Now's rows weren't
    // wanted, so it's read as they are again. Placing the time and
    // the date makes Time's and Today's rows, so an opening onto Now's
    // rows places them once, and only if they're stale or a minute has
    // turned since.
    property bool timeStale: false

    function retimeIfStale() {
        if (timeStale || timedMinute !== minuteNow())
            retime();
    }

    Connections {
        target: clock

        // Said for the opening test, which reopens For You only within a
        // minute the shell heard no turn of, since a turn rightly makes
        // Time's and Today's rows again however late it's heard.
        function onDateChanged() {
            provider.minuteTurned();
        }
    }

    // A turn heard after the time was placed in the minute it turned to
    // leaves nothing stale: a loaded machine can hear the clock's turn
    // late, after an opening placed it, and marking it stale then made
    // Time's and Today's rows again within the minute as Now's rows were
    // come to (the-launcher-places-the-time-only-when-now-is-wanted,
    // "said 1, meant 0", 2026-11-12).
    function minuteTurned(said = clock.date.getTime()) {
        Report.say("the clock turned a minute");
        hourTurnedShut(said);
        if (timedMinute !== minuteNow()) {
            if (wanted)
                Qt.callLater(retime);
            else
                timeStale = true;
        }
        // Last, so nothing the looks' rows do in it costs the time its minute.
        dayTurnedShut();
    }

    // The looks' hour turned as the clock turns a minute, while the
    // launcher is shut: the first opening of an hour turned it inside what
    // he feels, the looks split again and what's given judged again as he
    // typed (at home 2026-12-11, 37 s past an hour: "on opening's hour 12"
    // in a stall of 38 ms, 12 of a turn of 25). An opening still sets it,
    // which changes nothing once a turn heard shut has. The hour is that
    // of the minute the clock said (`at`), not of the moment its turn is
    // heard: the clock's timer may fire up to half a second early and says
    // the minute it was set for all the same (Quickshell's clock.cpp,
    // "timer skew"), so a turn to an hour heard a few ms before it would
    // have left the old hour till the minute after. Open, or drawing its
    // first frame from what it kept (Launcher.qml's opening), a minute's
    // turn leaves the hour, so no look goes quiet under his cursor on a
    // minute and none is split inside a kept opening; it turns as the
    // launcher shuts. The looks' stream telling them turns it open or
    // shut, as before. Still inside an opening: the first after a resume,
    // where it comes before the clock's late turn is heard.
    function hourTurnedShut(at) {
        const launcher = provider.launcher;
        if (!(launcher?.open || launcher?.opening))
            looksHour = Math.floor(at / 3600000);
    }

    // The day's turn told to the looks done with as the clock turns a
    // minute, while the launcher is shut: each says the moment it was done
    // with, which reads differently once its day is past, so the first
    // opening after midnight walked them all (ReadyRows.qml's dayTurned
    // says what was seen of that). History is made again in the same
    // turn, since it holds the rows let go of and is kept by the day, and
    // neither daemon tells of a day's turn: left, they're made at his
    // first step into it. The day is the one it is as the turn is heard, not the
    // said minute's, since each row's words are read by the clock as it
    // is: a turn heard just before midnight walks nothing, and the minute
    // after does. Open, or drawing its first frame from what it kept,
    // it's left to the rows' own turn, as the hour is. The journal says
    // each day's turn taken here and what it took, so an opening that
    // walked them instead is told apart by its absence.
    function dayTurnedShut() {
        const launcher = provider.launcher;
        if (launcher?.open || launcher?.opening)
            return;
        const began = Date.now();
        const gone = doneLooks.dayTurned();
        if (gone < 0)
            return;
        const walked = Date.now();
        historyMadeAhead();
        console.info(`Now: the day's turn, heard with the launcher shut, took ${walked - began}`
            + ` ms over the looks done with, ${gone} let go of, and ${Date.now() - walked}`
            + " ms making History again");
    }

    // The looks the stream already holds, as a launcher made after the
    // shell's first answer hears no change until the next.
    Component.onCompleted: {
        Qt.callLater(retime);
        Qt.callLater(looksHeard);
        Qt.callLater(armLift);
        replaceLately();
        // What Agents' row held of sessions' asks as he took it out is
        // saved for later from here on, once what he took out and what
        // he put off are both read (heldCarried).
        Qt.callLater(heldCarried);
        // A shell that stopped before a telling it owed still owes it.
        Qt.callLater(laterTells);
        Qt.callLater(clearsTells);
    }
    onLauncherChanged: Qt.callLater(retime)

    // A walk from outside, as a terminal reads Date (`launcher show`),
    // reads the time and the date placed as it begins, since those placed
    // shut were made as a showing would ask: a calendar reader's standing
    // refusal reached a terminal as still asking, for good. As it ends
    // they're placed shut again, at once, so neither an opening's first
    // frame nor Now's kept rows hold a row the walk made: with a refusal
    // standing, that one's Calendars only closes.
    Connections {
        target: provider.launcher

        function onCataloguingChanged() {
            provider.retime();
        }
    }
    onWantedChanged: {
        if (wanted)
            Qt.callLater(timePlacedIfStale);
    }

    Connections {
        target: provider.weatherSource

        function onAnswered() {
            provider.reweather();
        }
    }

    // The time to the minute, which the Time row says, read as the clock
    // turns, never polled.
    SystemClock {
        id: clock
        precision: SystemClock.Minutes
    }

    // What a piece's drawer says can move each second, as a song's
    // position does, so its drawer is read again each second, but only
    // while the launcher is open, where it can be seen: a clock running
    // all day would wake the shell each second for nothing (Y2YBTS,
    // 2026-11-08). Whether it runs is said for the tests.
    readonly property bool drawing: drawnClock.enabled

    SystemClock {
        id: drawnClock
        enabled: provider.launcherOpen
        precision: SystemClock.Seconds
    }

    // Where the laptop is, as Location says it, the one place the weather
    // and everything else that depends on it reads here from (Joel,
    // 2026-10-28: "a location area in now ... tied to what weather and
    // any other geo-conscious options pull from"): its town, else its
    // position, and how sure it is, saying so where the place keeps another
    // zone than the clock. Inside, in the design's order (VKCF3Z's design,
    // "Location. Inside: Town, How It Knows, Set It by Hand, Find It Again,
    // Copy"): its town and its country, how it knows and when it was
    // located, setting it by hand and finding it again, and Copy, of its
    // position, last. Its plate says when, how near, where on a map, its
    // country and its zone (Here.js; VKCF3Z, 2026-11-08). Found by typing
    // its name too, since Now is its home. Put It Back after the clock
    // followed it is Time's (Clocks.qml), since the zone is the clock's.
    //
    // GeoClue's altitude, speed and heading are on the plate where its
    // source gives them, as GPS does; Wi-Fi and a network's address give none,
    // and the plate's body names what's missing and the source that
    // couldn't give it, as design.md has what's left out named on screen
    // with its reason. The source is the plate's eyebrow (VKCF3Z,
    // 2026-11-09).
    readonly property var location: whileWanted("location", () => {
        const here = Location.here;
        const position = here ? `${here.latitude.toFixed(2)}, ${here.longitude.toFixed(2)}` : "";
        // A place Joel set himself says so, since GeoClue no longer moves it.
        const byHand = here?.hand === true;
        const said = hereSaid;
        const within = !here ? "" : byHand ? said.hand : Here.within(here.accuracy, said, hereTold);
        const side = here ? here.place ?? position : Location.read ? said.unknown : "\u2026";
        const differs = Location.zoneDiffers;
        // Said plainly where it's unknown, never guessed, as a run that
        // gives way by whole items: the zone it keeps, then that the
        // clock isn't following it, then why.
        const elsewhere = !differs ? "" : [
            said.elsewhere.replace("{zone}", here.zone),
            Here.unfollowed(here, said, hereTold)
        ].filter(item => item !== "").join(" \u00b7 ");
        // How near it is, its source being the plate's eyebrow, and the
        // machinery that found it named nowhere (VKCF3Z, 2026-11-09).
        const unfound = Location.read ? said.notFound : "";
        const placed = differs ? elsewhere : within;
        const note = here ? placed : unfound;
        const now = clock.date.getTime();
        // Its rows inside, as whereabouts serves them (`whereabouts`).
        const inside = () => whereabouts.inside("row:on:location");
        // Its plate: how it was found, then its kind, as an eyebrow says
        // where then what, and what of it the side doesn't say; with
        // nothing found, none. It reads here as it's drawn, since the
        // launcher keeps a row that reads the same, and a source or GPS's
        // measures can change while the town and its note don't.
        const plate = !here ? null : () => plateOf(Location.here ?? here, now, differs);
        // Kept while it says the same of the same place in the same minute,
        // since Now wanted again remade it at every opening into For You
        // with nothing changed (2026-11-11).
        return keptAlike(ownKept, "location", [here, side, note, differs, now],
            () => thingRow(Object.assign({
                key: "on:location",
                name: Words.name("location"),
                side: side,
                note: note,
                hue: differs ? "strong" : "voice",
                glyph: Theme.glyph.location
            }, plate ? { thing: true, drawer: plate } : {}), inside));
    })

    // Location's own rows, inside its row, as whereabouts serves them
    // worded and placed (whereabouts/src/rows.rs), held over a connection
    // of their own whether or not the launcher's open, so stepping in finds
    // them held. Each is made as every place's are, a figure copying what
    // it says and an act asked back on the same socket (ReadyRows.qml).
    ReadyRows {
        id: whereabouts
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/location.sock`
        place: "location"
        maker: provider
        drawn: provider.launcherOpen
        make: (row, key) => whereabouts.thing(row, key, provider.locationsOwn(row))
    }
    // What whereabouts serves, for a reader told of each change it hears.
    readonly property alias whereaboutsRows: whereabouts

    // What a row of Location's own takes of the launcher's past what's
    // served: Set It by Hand asks Joel for a town first, in the words its
    // key has, and says how it went at the foot; Copy reads as an act
    // rather than a figure; and when it was found, a time the shell words,
    // copies it as said.
    function locationsOwn(row) {
        switch (row.thing) {
        case "verb:location:set":
            return {
                ask: Words.of(row.thing).ask ?? "",
                chip: Words.name("location"),
                state: () => Location.told,
                given: words => Location.setByHand(words),
                stays: false,
                run: undefined
            };
        case "verb:location:copy":
            return { figure: false, plain: false };
        case "location:located": {
            const said = () => whereabouts.sideOf(row);
            return {
                verb: "copy",
                figure: true,
                plain: true,
                now: true,
                copies: said,
                run: () => {
                    if (said() !== "")
                        Quickshell.clipboardText = said();
                }
            };
        }
        }
        return {};
    }

    // Location's plate for here, as `location` says it.
    function plateOf(here, now, differs) {
        return {
            eyebrow: Here.eyebrow(here, hereSaid),
            eyebrowNames: true,
            // Its town, the place's first part, as the plate names the
            // thing it's about.
            title: (here.place ?? "").split(",")[0] || Words.name("location"),
            facts: Here.besideNote(Here.facts(here, now, hereSaid, hereTold), !differs)
                .map(fact => ({
                    label: Words.name(`location:${fact.id}`),
                    value: fact.value,
                    identifies: fact.identifies === true
                })),
            // What its source couldn't say of it.
            body: Here.leftOut(here, hereSaid, Words.of("location").tells ?? {})
        };
    }

    // How Location says a time, a day and how long ago, as the launcher
    // says them everywhere.
    readonly property var hereSaid: Words.of("location").said ?? {}
    readonly property var hereTold: ({
        ago: (at, now) => Ago.ago(at, now),
        day: (at, now) => When.day(at, now, {
            yesterday: provider.hereSaid.yesterday ?? "",
            date: (date, format) => Qt.formatDate(date, format)
        }),
        clock: at => When.clock(at),
        number: (value, decimals) => Qt.locale().toString(value, "f", decimals)
    })

    // This moment's rows, with `here` as the location: `all`, which reads
    // them, is made again as the clock turns a minute, so the time says it.
    function momentAt(here) {
        const rows = [timeRow, dateRow, here];
        if (weather)
            rows.push(weather);
        if (meeting)
            rows.push(meeting);
        return rows.filter(row => row !== null);
    }

    // Home's Now as a plate beside the card (Launcher.qml's whole): the
    // date as its eyebrow, the time large with its seconds (Drawer.qml
    // keeps them, counting), and the facts behind the moment in two
    // groups, as the card's rows fall in groups: the day's weather, the
    // next meeting and where here is, then how the clock is kept and the
    // week. Each fact's figure leads, and
    // what qualifies it follows, quieter (VKCF3Z's look 3, for Joel's
    // "for time i want to be able to dig into ntp server details", 29
    // October). A fact nothing can say yet is left out rather than guessed.
    // Named for the place it stands beside, so another source's own plate,
    // as Home Network's for one of its rows, is never taken for it.
    function placePlate() {
        const said = key => String((Words.of("on:plate").said ?? {})[key] ?? key);
        // Each fact named as its thing is: the weather and the week by
        // their own, the rest by the plate's.
        const fact = (thing, value, qualifier) => value === "" ? null
            : { label: Words.name(thing), value: value, qualifier: qualifier ?? "" };
        const now = new Date();
        // The weather as its answer heads it, "4\u00b0 \u00b7 rain to 23:00".
        const [degrees, ...weatherRest] = String(weather?.side ?? "").split(" \u00b7 ");
        // The next meeting by its name, then when it starts.
        const starts = String(meeting?.side ?? "").match(/\d{1,2}:\d\d/);
        const here = Location.here;
        const how = !here ? "" : here.hand === true ? said("byHand")
            : Here.within(here.accuracy, hereSaid, hereTold);
        // How the clock is kept, in Time's word for it (Clocks.qml), and
        // how far off it was at the clock's last update, signed, as Time
        // says it (Clocks.qml's clockParts). A clock never yet updated
        // has no offset of its own, chrony giving 0 in its place, so it's
        // said only once the clock has a last update.
        // Chrony is asked only while home shows, so until the reader
        // answers it's left out, but for a reading kept from the minute
        // before (Timekeeping.qml); that nothing keeps the time is said
        // only once the reader refused, as on a machine without chrony.
        const time = source("time");
        const kept = time?.kept ?? null;
        const offset = kept?.clock?.lastSync
            ? Keeping.seconds(kept.clock.lastOffset, true, time.clockSaid?.point ?? ".") : "";
        const step = kept ? said(kept.synchronised ? "synchronised" : "unsynchronised")
            : Timekeeping.refused ? said("unkept") : "";
        return {
            now: true,
            eyebrow: Moment.eyebrow(now, now),
            title: Words.name("on"),
            // How the seconds are said after the time, "and 12 s".
            seconds: said("seconds"),
            // The plate says nothing of what waits: home's row says it at
            // its right (homeItems), and no drawer repeats its row; calm,
            // it says nothing either, as the row does, so it holds only
            // the moment (VKCF3Z, 2026-11-09).
            groups: [
                [fact("weather", degrees ?? "", weatherRest.join(" \u00b7 ")),
                    fact("on:plate:next", meeting?.name ?? "", starts ? starts[0] : ""),
                    fact("on:plate:here", here ? here.place ?? "" : "", how)],
                [fact("on:plate:clock", step, offset),
                    fact("on:plate:week", String(Moment.isoWeek(now).week),
                        said("day").replace("{day}", String(Moment.ordinal(now))))]
            ].map(group => group.filter(one => one !== null))
        };
    }

    function waitingSaid(id, fill) {
        return filledIn((Words.of("on:waiting").said ?? {})[id] ?? id, fill);
    }

    // The line Deal With It fills a session's prompt with: a sentence of
    // its own, so it's told rather than said.
    function readyToDeal(title) {
        return filledIn((Words.of("on:waiting").tells ?? {})["ready-to-deal"] ?? title,
            { title: title });
    }

    // Each placeholder given by a function, so a `$` in what fills it, as a
    // look's own choice label may hold, is read as itself, not a pattern.
    function filledIn(words, fill) {
        for (const key of Object.keys(fill))
            words = words.replace(`{${key}}`, () => String(fill[key]));
        return words;
    }

    // What one not ready yet waits for, in words (Waiting.waitsFor), or its
    // owner's own words in a file older than that.
    function waitsSaid(each) {
        const waits = WaitingOnYou.waitsFor(each);
        if (waits === null)
            return "";
        if (typeof waits.words === "string")
            return waits.words;
        return waitingSaid(waits.check ? "check" : waits.signal, { value: waits.value ?? "" });
    }

    // What an item's note tells beyond its title, worked out apart from the
    // view (NeedsYou.js) from what this says in words: its times as the
    // clock says them, the machine it's done on, whether anything will see
    // it done, and its side, so its note never says the side again; and
    // which things one he never answered asks otherwise than when it
    // first asked, each of which it rang for (WaitingOnYou.changedOf).
    // In For You, its side is the strongest reason it's there (`reason`).
    function toldOf(each, reason) {
        return {
            changed: WaitingOnYou.changedOf(each)?.names ?? [],
            watched: WaitingOnYou.watched(each),
            side: (reason ?? "") !== "" ? reason : sideOf(each),
            ready: each.ready === true && !each.putOff,
            now: Date.now()
        };
    }

    // Where and by when it's done, each where its owner said, that nobody's
    // watching it when only Joel can say it's done and the session that
    // raised it has gone (VKCF3Z, 2026-10-30), led by its owner's words for
    // when and ended by how long it's waited (VKCF3Z, 2026-11-07).
    function noteOf(each, reason) {
        return NeedsYou.note(each, Words.of("on:waiting").said ?? {}, toldOf(each, reason));
    }

    // Its drawer: where it's from and that it's a thing to do, its title,
    // then its facts, what it weighs and why, since when it has waited, how
    // it'll be known done, its session, and who it is last; then
    // its steps, numbered, and why only Joel can do it (VKCF3Z, 2026-10-31
    // and 2026-11-08), each only when it says it. How it's known done is a
    // fact now, so the words don't say it again.
    // `reason` is the weighed row's side, "" for one not weighed, such as
    // Later's, whose side says what it waits for.
    function drawerOf(each, reason) {
        const steps = (Array.isArray(each.steps) ? each.steps : [])
            .filter(step => typeof step === "string" && step !== "")
            .map((step, at) => `${at + 1}. ${step}`);
        const why = typeof each.why === "string" ? each.why : "";
        const now = Date.now();
        const say = forYouSaid(now);
        const session = WaitingOnYou.session(each);
        const quest = WaitingOnYou.questOf(each) ?? "";
        const since = ForYou.when(each.raisedAt);
        const checked = ForYou.when(each.checkedAt);
        const owner = ForYou.figures(each, {
            now,
            sideSaysDue: (reason ?? "") !== "" && itemThing(each).blocks === 0
                && ForYou.when(each.deadline) !== null,
            window: WaitingOnYou.windowOf(each)?.title ?? ""
        }, say);
        // An identifier is set in the Name face; a check's command stands
        // under its name, wrapping at its own punctuation (Drawer.qml).
        const identifier = (id, value, under) => Object.assign(fact(id, value),
            { identifies: true }, under ? { words: true } : {});
        // One back under his word says why and when he gave it, before
        // its other facts: it is what tells this row from the one he
        // answered (WaitingWord.js). One he never answered whose ask
        // changed says what changed and when the last did, in their
        // place: the two never stand together (O3RDTN, 2026-12-18).
        const back = each.back ?? null;
        const changed = WaitingOnYou.changedOf(each);
        const facts = [
            fact("weight", ForYou.weightSaid(itemThing(each), now, say)),
            fact("back", NeedsYou.backWhy(back, say)),
            fact(back?.how === "done" ? "saidDone" : "putOff",
                back === null ? "" : say.clock(back.at)),
            fact("changed", NeedsYou.changedWhy(changed?.names, say)),
            fact("changedAt", changed === null ? "" : say.clock(changed.at)),
            fact("due", owner.due),
            fact("set-for", owner.setFor),
            fact("takes", typeof each.minutes === "number"
                ? waitingSaid("takes", { minutes: each.minutes }) : ""),
            fact("since", since === null ? "" : say.clock(since)),
            // When the session that raised it last found it still true, so
            // Joel can tell an ask that's gone stale (Joel, 2026-11-08: "i
            // don't know if it is still relevant").
            fact("checked", checked === null ? "" : say.clock(checked)),
            // A sentence, so it's set in Words, under its name.
            Object.assign(fact("clears", knownSaid(each)), { words: true }),
            fact("machine", owner.machine),
            fact("where", owner.where),
            identifier("address", owner.address, false),
            identifier("check", owner.check, true),
            Object.assign(fact("item", WaitingOnYou.identity(each)), { identifies: true })
        ].filter(one => one.value !== "");
        return {
            // Its quest by its title (VKCF3Z, 2026-11-08), and how it
            // stands where it isn't active, in place of a Session fact
            // saying it again (Y2YBTS, 2026-11-12); its owner's address is
            // a fact of its own.
            eyebrow: waitingSaid("from", { from: ForYou.sessionSaid(quest || session?.title || "",
                WaitingOnYou.owners[each.quest]?.status), kind: say.todo }),
            eyebrowNames: true,
            title: each.title,
            facts: facts,
            body: steps.concat(why === "" ? [] : ["", why]).join("\n").trim()
        };
    }

    // Whether the session or quest that raised an item is gone or out of
    // reach, as its record says (harness: `owner.state`; NeedsYou.js's
    // ownerWord), or "" while it's there.
    function ownerSaid(each) {
        const word = NeedsYou.ownerWord(each);
        return word === "" ? "" : waitingSaid(word, {});
    }

    // Takes Joel to the session an item is from, ready to deal with it: its
    // window comes forward with its prompt filled in, never sent, naming
    // the item and asking the session to check it still holds before it
    // asks him anything (Joel, 2026-11-08: "it should give me a prompt that
    // gets filled into it stating i'm reayd to deal with it if it is still
    // valid"). The harness fills a prompt only while it's empty. Going
    // comes first, so a parked session's wake reaches its inbox before
    // the fill it then reads.
    function dealWith(each) {
        const session = WaitingOnYou.session(each);
        WaitingOnYou.go(each);
        if (session)
            Sessions.steer(session.address, {
                act: "fill",
                text: readyToDeal(each.title)
            });
    }

    // A fact of For You's drawers, named in the vocabulary.
    function fact(id, value) {
        return { label: Words.name(`on:waiting:${id}`), value: String(value ?? "") };
    }

    // The words For You's rows and drawers are said in, with the clock and
    // how long ago as the launcher says them (Ago.js), at `now`.
    function forYouSaid(now) {
        const said = Words.of("on:waiting").said ?? {};
        const say = Object.assign({}, said, {
            ago: at => Ago.ago(at, now),
            day: (at, today) => When.day(at, today, {
                yesterday: said.yesterday,
                tomorrow: said.tomorrow,
                date: (date, format) => Qt.formatDate(date, format)
            }),
            time: at => When.clock(at)
        });
        // Every moment For You says, one way (ForYou.js's moment): When's
        // rule, with When's day and clock handed in, which its UTC case gives
        // in their place.
        say.clock = at => ForYou.moment(at, now, say);
        return say;
    }

    // An item as ForYou.js weighs it: a thing to do, ready while Joel can do
    // it and hasn't put it off, due by its deadline, waiting since it was
    // raised, and blocking each session whose want is it. One a session on
    // another machine says blocks none here: its quest and its owner are
    // that session's own words, which name no session of this machine's.
    function itemThing(each) {
        return {
            kind: "todo",
            blocks: each.far === undefined ? ForYou.blocked(each, provider.wantingHeard) : 0,
            due: each.deadline ?? null,
            ready: each.ready === true && !each.putOff,
            since: each.raisedAt ?? null
        };
    }

    // How an item will be known done, in words (Waiting.doneBy): by its
    // check or signal, in the phrases what it waits for is said in, or by
    // Joel alone; "" when it doesn't say.
    function knownSaid(each) {
        const done = WaitingOnYou.doneBy(each);
        if (done === null)
            return "";
        // Sentences of the drawer's own, as words.json's `tells` holds them.
        const tells = Words.of("on:waiting").tells ?? {};
        if (done.person)
            return tells.person ?? "";
        const how = waitingSaid(done.check ? "check" : done.signal, { value: done.value ?? "" });
        return how === "" ? "" : (tells.known ?? "").replace("{how}", how);
    }

    // What its side says: for one not ready, what it waits for, else how
    // long it takes.
    function sideOf(each) {
        const now = each.ready && !each.putOff;
        return !now && waitsSaid(each) !== "" ? waitsSaid(each)
            : typeof each.minutes === "number"
            ? waitingSaid("minutes", { minutes: each.minutes }) : "";
    }

    // Where an item is done, by name: the session its window is, else the
    // window's own title, else the session it's from in no window, which
    // Go To opens one on (WaitingOnYou.go); "" when it has neither.
    function whereOf(each) {
        const window = WaitingOnYou.windowOf(each);
        const own = WaitingOnYou.session(each);
        if (window === null)
            return own?.title ?? "";
        if (own !== null && own.window?.id === window.id)
            return own.title;
        // A session in no window, as one held or elsewhere is, isn't it.
        const session = Sessions.running.find(one => one.window?.id === window.id);
        return session ? session.title : window.title ?? "";
    }

    // Talk to a session, Agents' own act, as a look's row offers it
    // (cellActs), so the session working on what Joel's asked is reached
    // from the ask itself (Joel, 2026-11-16: "i have no way to go from the
    // thing it shows to engaging with the thing working on it"); null with
    // no session, or with Agents not there to talk through.
    // A session asking a question or a yes has no Talk from any row in What
    // Needs Me (Agents' own row is its own to say): its ask tool runs until
    // he answers, and words said to it wait for its run to end (the
    // harness's lib/mesh/steer.ts), so they'd come after the answer they
    // were meant to shape; its answer is what reaches it, In Your Own Words
    // where its question takes words. Parked, it runs no ask, and woken it
    // reads its inbox as it starts, so Talk stays.
    function talkTo(session) {
        const agents = provider.source("agents");
        return !session || !agents || asking(session) ? null
            : agents.sessionAct(session, "talk");
    }

    // Whether a session wanting Joel asks him something still open, a
    // question or a yes (the harness's WantKind), rather than having
    // ended blocked: the kinds the agents daemon rings for (wants.rs's
    // rings), which keep its session on Joel's keys; parked, none runs.
    function asking(session) {
        return SessionRow.asks(session.presence) && !Sessions.parkedAs(session.address);
    }

    // An act on an item, named in the vocabulary.
    function act(each, id, fields) {
        return thing(Object.assign({
            key: `verb:on:waiting:${id}:${WaitingOnYou.identity(each)}`,
            verb: Words.verb(`verb:on:waiting:${id}`),
            name: Words.name(`verb:on:waiting:${id}`),
            glyph: Words.glyph(`verb:on:waiting:${id}`),
            hue: "action"
        }, fields));
    }

    // One thing only Joel can do, as its owner wrote it (WaitingOnYou.qml,
    // VKCF3Z, 2026-10-30): its title, the act; at its side how long it
    // takes, or, for one not ready yet, what it waits for; in its note where
    // and by when; and in its drawer its steps and why only he can. One he
    // can do now is strong, one for later muted. Return goes where it's
    // done, its window or its session's, and with nowhere to go steps in, as
    // the right arrow does: Deal With It and Talk where it has a session,
    // Go To first where it's done in a window of its own and after them
    // where not, then Done and Not Now, which stay open as the item leaves
    // its place, then its quest.
    // In For You's weighed list (`weighed`, the time it's weighed at), its
    // side says the strongest reason it's there instead (ForYou.js's reason),
    // and its row is kept while what it says reads the same (itemsKept).
    // Listed with no weighing it is one of Later's (laterRows), which says
    // at its side how it is kept for later, by whom and when or what its
    // owner waits for (ForYouLater.js's side), kept the same way.
    function item(each, weighed) {
        const now = each.ready && !each.putOff;
        const kept = weighed === undefined ? laterOf(each) : null;
        const reason = weighed === undefined ? ""
            : ForYou.reason(itemThing(each), weighed, forYouSaid(weighed));
        // An ended session or concluded quest is a state, so it leads the
        // side, said once (VKCF3Z, 2026-11-08).
        const side = [ownerSaid(each), reason !== "" ? reason
            : kept !== null ? ForYouLater.side(kept, Date.now(), forYouSaid(Date.now()),
                Words.of("on:waiting").said ?? {})
            : !now && waitsSaid(each) !== "" ? waitsSaid(each)
            : typeof each.minutes === "number"
            ? waitingSaid("minutes", { minutes: each.minutes }) : ""]
            .filter(part => part !== "").join(" \u00b7 ");
        const note = noteOf(each, reason);
        const identity = WaitingOnYou.identity(each);
        itemsNow[identity] = each;
        const said = { now, side, note, reason };
        const made = () => itemRow(each, () => provider.itemsNow[identity] ?? each, said, kept);
        return kept === null ? keptAlike(itemsKept, identity, [each.title, now, side, note], made)
            : keptAlike(laterKept, `item:${identity}`, [each.title, side, note], made);
    }
    // How a to-do not his to do now is kept for later (ForYouLater.js's
    // side): by him, at the moment the to-do daemon kept his word, where
    // it says one; or by its owner, with its owner's own words for what
    // it waits for (`waits`) or the launcher's phrase for the check or
    // sign it waits on (`when`). One he saved that isn't ready is its
    // owner's to bring back, since his taking it back would leave it here.
    function laterOf(each) {
        if (each.putOff && each.ready)
            return { by: "you", at: Number((each.far === undefined
                ? WaitingOnYou.settled?.notNow?.[WaitingOnYou.identity(each)]
                : WaitingOnYou.afarWords?.[each.far.key])?.at ?? 0) };
        const waits = WaitingOnYou.waitsFor(each);
        const words = typeof waits?.words === "string" ? waits.words : "";
        return { by: "owner", waits: words, when: waits === null || words !== "" ? ""
            : waitingSaid(waits.check ? "check" : waits.signal, { value: waits.value ?? "" }) };
    }
    // A drawer with what Later says of its entry as its first fact
    // (laterFact); one that is no drawer as it is.
    function laterDrawn(drawer, kept, toDo) {
        return drawer === null || typeof drawer !== "object" ? drawer
            : Object.assign({}, drawer, { facts: [fact("later",
                laterFact(kept, Date.now(), toDo))].concat(drawer.facts ?? []) });
    }
    // What the drawer of an entry kept for later says first, after
    // "Later": by whom and when, and what brings it back. ss brings back
    // what he saved, which else comes back when what it asks changes, or
    // for a to-do (`toDo`) when its owner says something new of it.
    function laterFact(kept, now, toDo) {
        const said = Words.of("on:waiting").said ?? {};
        if (kept.by === "you") {
            const words = toDo ? [said.laterFactToDo, said.laterFactToDoAt]
                : [said.laterFactYours, said.laterFactYoursAt];
            return kept.at > 0 ? filledIn(words[1] ?? "", { when: forYouSaid(now).clock(kept.at) })
                : words[0] ?? "";
        }
        return kept.waits !== "" ? filledIn(said.laterFactWaits ?? "", { waits: kept.waits })
            : kept.when !== "" ? filledIn(said.laterFactWhen ?? "", { when: kept.when })
            : said.laterFactUnready ?? "";
    }

    // Each to-do's row in For You, by its identity, kept while its title,
    // whether Joel can do it now, its side and its note read the same,
    // which is all its row says; what's inside is made as it's stepped
    // into. For You is asked what it holds at each refresh while it's
    // held, and the node says its to-dos anew at each revision, so each
    // was made anew, its acts too, at every change in Now (2026-11-10).
    // Each to-do as For You last read it (itemsNow) is what a kept row's
    // acts and drawer read. Plain, so keeping notifies nothing.
    readonly property var itemsKept: keeper()
    readonly property var itemsNow: ({})

    // An item's row, `current()` giving the item as it is now and `said`
    // what its row says: whether he can do it `now`, its `side`, its
    // `note` and the `reason` it is there. `kept`, where not null, is how
    // it is kept for later (laterOf).
    function itemRow(each, current, said, kept) {
        const { now, side, note, reason } = said;
        // One kept for later is in Later, where d clears it as it does
        // anywhere. His own is kept already, and s brings it back
        // (bringBackItem); its owner's says what it waits for to s
        // (ForYouLater.js). Its drawer says how it is kept first.
        const why = kept === null || kept.by === "you" ? "" : ForYouLater.ownersRefusal(kept);
        const later = kept === null ? {}
            : kept.by === "you" ? { saves: () => provider.bringBackItem(current) }
            : { unsaved: why, waits: kept.waits || kept.when };
        // One the to-do daemon gives no way to clear, as one it hasn't
        // told yet, says so to d, ending on what he can press: s where
        // it can be saved, else Return.
        const clearless = WaitingOnYou.clearAsk(each, "clear") !== null ? {}
            : { unended: kept === null ? "unclearedSave" : "unclearedOpen" };
        // Go To, where it goes at its side, as going to anything open is
        // said everywhere, so the word never changes shape.
        const does = one => {
            const where = whereOf(one);
            return where === "" ? null : act(one, "go", {
                side: where,
                later: true,
                run: () => WaitingOnYou.go(one)
            });
        };
        // Dealing with it in its session leads, when it has one to go to.
        const deal = one => WaitingOnYou.session(one) === null ? null : act(one, "deal", {
            side: WaitingOnYou.session(one).title,
            later: true,
            run: () => provider.dealWith(one)
        });
        // Its quest, said as the act it is (VKCF3Z, 2026-11-08: acts are
        // imperatives), its title at its side; Return opens the quest's row
        // as Quests has it, which never closes the launcher. It stands for
        // the quest, a thing, so the quest's drawer is its own: the one its
        // row holds or, as a quest's holds none, the one the launcher makes
        // of that row's name and whole words (Showing.js's composed). Given
        // the row's own alone, it showed none for any quest Quests lists.
        const quest = one => {
            const found = (source("quests")?.everything() ?? [])
                .find(row => row.key === `quest:${one.quest}`) ?? null;
            return found === null ? null : act(one, "quest", {
                side: found.name,
                stays: true,
                thing: true,
                drawer: () => (typeof found.drawer === "function" ? found.drawer()
                    : found.drawer) ?? Showing.composed(found),
                run: () => provider.launcher?.enter(found)
            });
        };
        // An item done in a window of its own leads with going there, its
        // app; one done in its session leads with dealing with it there.
        const inside = () => {
            const one = current();
            const own = typeof one.window === "string" && one.window !== "";
            const session = WaitingOnYou.session(one);
            const talk = talkTo(session);
            // The page of the cell that left it, ahead of Talk to it.
            const cell = session === null ? []
                : provider.itsCell(session.address, session.title ?? "");
            // One a session on another machine says offers Done only where
            // the to-do daemon does: a session that gives no address and
            // name has nobody a done could be told to (modules/to-do).
            const told = one.far === undefined || one.far.asks.done !== null;
            return (own ? [does(one), deal(one)].concat(cell, [talk])
                : [deal(one)].concat(cell, [talk, does(one)])).concat([
                !told ? null : act(one, "done", { stays: true,
                    run: () => WaitingOnYou.settle(one, "done") }),
                // What s does on the row (ForYouLater.js's saveOf): it
                // leaves what needs Joel now for Later until its owner
                // says something new of it (Waiting.js's sorted) or he
                // brings it back, as u does here by taking his put-off
                // back (WaitingOnYou.takeBack). It is d's no longer,
                // since d clears. None on one in Later already.
                kept !== null ? null : act(one, "notNow", Object.assign({ stays: true,
                    run: () => WaitingOnYou.settle(one, "notNow"),
                    undo: () => WaitingOnYou.takeBack(current()) },
                    provider.endingInside(Words.ending("verb:on:waiting:notNow")))),
                // Its ending, which d does on the row.
                provider.clearItem(current),
                quest(one)
            ]).filter(row => row !== null);
        };
        const row = member(Object.assign({
            thing: true,
            // Under `item:`, since its identity is its quest and id as its
            // session wrote them, and a quest named want, done, came, try or
            // screen would otherwise take the key of a want's row, or
            // another's of For You's own.
            key: `on:waiting:item:${WaitingOnYou.identity(each)}`,
            // What it is and where it's from, which For You filters by; not
            // `kind`, which a row says beside its side (Choice.qml).
            forYou: { kind: "do", source: "needs-you" },
            // Return steps in, to what it is, why and how, never straight
            // into a session past what's asked (Joel, 2026-11-08: "Selecting
            // one brings me often into a pi session that is so far past what
            // i'm being asked that i don't know if it is still relevant").
            verb: "more",
            stays: true,
            name: each.title,
            glyph: Theme.glyph.waitsOnJoel,
            hue: now ? "strong" : "muted",
            side: side,
            note: note,
            drawer: () => kept === null ? provider.drawerOf(current(), reason)
                : provider.laterDrawn(provider.drawerOf(current(), reason), kept, true),
            // Its verbs and targets both make it a row holding rows, which
            // Return's own act never leads (Catalogue.js's leading).
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        }, later, clearless));
        return row;
    }
    // Clear It on a to-do, which d does on its row: he will not do it,
    // so it leaves For You and every count at once and stands in
    // History, and the to-do daemon keeps the clear and tells its owner
    // it was cleared, never done (WaitingOnYou.clear). The foot says
    // nothing of that telling: the daemon's answer to the press says
    // only that the clear is kept. u takes it back. Null where the
    // daemon's record of it gives no way to clear it.
    function clearItem(current) {
        if (WaitingOnYou.clearAsk(current(), "clear") === null)
            return null;
        return thing(Object.assign({
            key: `verb:on:look:clear:item:${WaitingOnYou.identity(current())}`,
            verb: Words.verb("verb:on:look:clear"),
            name: Words.name("verb:on:look:clear"),
            glyph: Words.glyph("verb:on:look:clear"),
            hue: "action",
            stays: true,
            cleared: true,
            run: () => WaitingOnYou.clear(current(), "clear"),
            undo: () => WaitingOnYou.clear(current(), "back")
        }, Words.ending("verb:on:look:clear")));
    }
    // Bring It Back on a to-do he saved for later, which s does on its
    // row in Later: his put-off is taken back, the shell's keeping of it
    // and the to-do daemon's (WaitingOnYou.takeBack), so it needs him
    // again, in Needs You, and rings for nothing; u saves it again.
    function bringBackItem(current) {
        const said = Words.of("on:waiting").said ?? {};
        return {
            key: `verb:on:waiting:back:item:${WaitingOnYou.identity(current())}`,
            name: Words.name("verb:on:waiting:back"),
            verb: Words.verb("verb:on:waiting:back"),
            saves: said.bringsBack,
            back: true,
            tells: filledIn(said.broughtBack ?? "", { menu: Words.name("for-you:menu:needs") }),
            undone: said.backInLater,
            run: () => WaitingOnYou.takeBack(current()),
            undo: () => WaitingOnYou.settle(current(), "notNow")
        };
    }

    // The entries he saved for later that keep no record of their own, as
    // a to-do's is the to-do daemon's and an ask's is Sessions': each by
    // its item's name (forYouItems' `is`) with when, kept through the
    // shell's restarts (ForYouLater.js's read). One named here is left out
    // of the bands, so For You's menus, its counts and the tray leave it
    // out as they do a row he took out (bandsShown), and stands in Later.
    property var laterSaved: ({})
    function laterLeaves(saved) {
        if (JSON.stringify(saved) === JSON.stringify(laterSaved))
            return;
        laterSaved = saved;
        laterKeep();
    }
    // Written one at a time, so no key waits on the disk, the last asked
    // for landing last, and a write that fails said once a shell (Kept.js
    // says why).
    property var laterKeeping: Kept.idle()
    property bool laterFailSaid: false
    function laterKeep() {
        const text = JSON.stringify(laterSaved);
        const asked = Kept.asked(laterKeeping, text, laterSavedFile.text());
        laterKeeping = asked.state;
        if (asked.write)
            laterSavedFile.setText(text);
    }
    // A write ended, `failed` saying why where it wasn't saved.
    function laterWritten(failed) {
        if (failed !== "" && !laterFailSaid) {
            laterFailSaid = true;
            console.warn(`Now: ${Kept.failedSaid("the entries saved for later", failed)}`);
        }
        const ended = Kept.ended(laterKeeping);
        laterKeeping = ended.state;
        if (ended.again)
            Qt.callLater(() => provider.laterKeep());
    }
    FileView {
        id: laterSavedFile
        path: Quickshell.statePath("for-you-later.json")
        // Read once, below, and never behind the shell's back, as what he
        // took out is (givenGoneFile says why).
        preload: false
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: provider.laterWritten("")
        onSaveFailed: error => provider.laterWritten(FileViewError.toString(error))
        Component.onCompleted: provider.laterSaved = ForYouLater.read(laterSavedFile.text())
        // As the shell stops, a write still going or owed is written
        // before it goes.
        Component.onDestruction: {
            if (!Kept.owedAtStop(provider.laterKeeping))
                return;
            laterSavedFile.blockWrites = true;
            laterSavedFile.setText(JSON.stringify(provider.laterSaved));
        }
    }
    // The entries he cleared that keep no record of their own, as a
    // to-do's clear is the to-do daemon's: each by its item's name
    // (forYouItems' `is`) with when, kept through the shell's restarts as
    // those saved for later are (ForYouLater.js's read). One named here
    // is left out of the bands, so For You's menus, its counts and the
    // tray leave it out (bandsShown), and stands in History, which says
    // when he cleared it (clearedRows). A row For You takes out by its
    // key that History lists, what a source gives and the sessions to
    // reopen, is back once it says something new (clearIt), so it is
    // named here only for that moment, under a name no item has
    // (clearedStamp), while it is out (clearedSettle).
    property var clearedAt: ({})
    function clearedLeaves(cleared) {
        if (JSON.stringify(cleared) === JSON.stringify(clearedAt))
            return;
        clearedAt = cleared;
        clearedKeep();
    }
    property var clearedKeeping: Kept.idle()
    property bool clearedFailSaid: false
    function clearedKeep() {
        const text = JSON.stringify(clearedAt);
        const asked = Kept.asked(clearedKeeping, text, clearedFile.text());
        clearedKeeping = asked.state;
        if (asked.write)
            clearedFile.setText(text);
    }
    // A write ended, `failed` saying why where it wasn't saved.
    function clearedWritten(failed) {
        if (failed !== "" && !clearedFailSaid) {
            clearedFailSaid = true;
            console.warn(`Now: ${Kept.failedSaid("the entries cleared from For You", failed)}`);
        }
        const ended = Kept.ended(clearedKeeping);
        clearedKeeping = ended.state;
        if (ended.again)
            Qt.callLater(() => provider.clearedKeep());
    }
    FileView {
        id: clearedFile
        path: Quickshell.statePath("for-you-cleared.json")
        // Read once, below, and never behind the shell's back, as what he
        // took out is (givenGoneFile says why).
        preload: false
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: provider.clearedWritten("")
        onSaveFailed: error => provider.clearedWritten(FileViewError.toString(error))
        Component.onCompleted: provider.clearedAt = ForYouLater.read(clearedFile.text())
        // As the shell stops, a write still going or owed is written
        // before it goes.
        Component.onDestruction: {
            if (!Kept.owedAtStop(provider.clearedKeeping))
                return;
            clearedFile.blockWrites = true;
            clearedFile.setText(JSON.stringify(provider.clearedAt));
        }
    }
    // Names `name` as cleared now (`out`), or no longer.
    function clearedNamed(name, out) {
        clearedLeaves(out ? ForYouLater.kept(clearedAt, name, keysClock())
            : ForYouLater.without(clearedAt, name));
    }
    // The name the moment of a clear is kept under for a row For You
    // takes out by its `key`, which no item is named by.
    function clearedStamp(key) {
        return `at:${key}`;
    }
    // What tells a row taken out by its `key` that it is out, or back:
    // the moment is kept under its stamp, or kept no longer.
    function clearedStamps(key) {
        return out => provider.clearedNamed(provider.clearedStamp(key), out);
    }
    // Clear It on an entry that keeps no record of its own, which d does
    // on its row: it is cleared here by its name, and u takes that back.
    // `key` tells its act from every other row's, and `fields`, where
    // given, are laid over it, as an entry that clears in its own way.
    function clearBy(name, key, fields) {
        return thing(Object.assign({
            key: `verb:on:look:clear:${key}`,
            verb: Words.verb("verb:on:look:clear"),
            name: Words.name("verb:on:look:clear"),
            glyph: Words.glyph("verb:on:look:clear"),
            hue: "action",
            stays: true,
            cleared: true,
            run: () => provider.clearedNamed(name, true),
            undo: () => provider.clearedNamed(name, false)
        }, Words.ending("verb:on:look:clear"), fields ?? {}));
    }
    // A row's acts with none of them an ending, so d on a row of For
    // You finds Clear It alone and never another act the row brought,
    // as the safe word's Resume was: each stays an act inside the row,
    // and one that saves for later is still what s does.
    function unending(acts) {
        return acts.map(one => one?.act === "ending" ? provider.endingInside(one) : one);
    }
    // An ending's fields with what makes it d's taken off. What it ends
    // and its command stay, so Return on it still writes its line and
    // waits, as before any act that ends something (Catalogue.js's
    // ends), and s still finds a save by its command.
    function endingInside(fields) {
        const plain = Object.assign({}, fields);
        delete plain.act;
        delete plain.lasts;
        return plain;
    }
    // The row of an ask he cleared as History keeps it: with no Clear It
    // and no save among what d and s take or its inside lists. Left
    // there, dd on it cleared the ask again, its record owed a telling
    // anew and its session told twice, and ss saved for later what he
    // had cleared (a council, 2026-12-18).
    function clearedAsk(row) {
        const kept = acts => (acts ?? []).filter(one => one?.cleared !== true
            && one?.command !== "snooze");
        const over = {};
        for (const reads of ["operands", "verbs", "targets"]) {
            if (typeof row[reads] === "function")
                over[reads] = () => kept(row[reads]());
        }
        return Object.assign({}, row, over);
    }
    // An entry he cleared as History lists it: the row its menu held,
    // drawn muted, its side saying he cleared it and when, as every row
    // there says how it went. Kept while it reads the same.
    function clearedEntry(name, row, at, say) {
        const side = ForYou.historySide({ how: say.clearedHow, resolved: at, since: null }, say);
        return keptAlike(doneKept, `cleared:${name}`, [row, side],
            () => Object.assign({}, row, { hue: "muted", side: side }));
    }
    // What he cleared that the shell alone keeps, for History, each
    // { at, row }: the entries cleared by name, as they stand among the
    // bands whole, a notice left out, since the notices daemon serves
    // History its own; and the rows For You took out by key at a d of
    // his, what a source gives and the sessions to reopen; and the asks
    // of sessions he cleared, which Sessions keeps, each while it stands.
    function clearedRows(now) {
        const at = clearedAt;
        const rows = [];
        const say = forYouSaid(now);
        heldAskRows({ asks: Sessions.clearedAsks, wanting: Sessions.clearedWanting }, now,
            (name, row, one) => {
                const when = Number(one.clearedAt ?? 0);
                if (row !== null)
                    rows.push({ at: when, row: () => provider.clearedEntry(`ask:${name}`,
                        provider.clearedAsk(row), when, say) });
            });
        if (Object.keys(at).length === 0)
            return rows;
        const whole = bandsWhole(now);
        const lay = (name, when, row) => {
            if (when !== undefined && row !== null)
                rows.push({ at: when, row: () => provider.clearedEntry(name, row(), when, say) });
        };
        for (const band of ["all", "due", "look", "try", "read"]) {
            for (const one of whole[band].filter(each => each.kind !== "notice"))
                lay(one.is, at[one.is], () => one.make(now));
        }
        for (const one of givenWhole.waiting.filter(
                each => ForYouGone.isGone(givenGone, each.row)))
            lay(`given:${one.row.key}`, at[clearedStamp(one.row.key)],
                () => provider.givenRow(one.row));
        if (toReopen !== null && reopenOut)
            lay(ForYouGone.reopenItem(), at[clearedStamp(ForYouGone.reopenKey())],
                () => provider.reopenRow(provider.toReopen));
        return rows;
    }
    // The looks he cleared are settled by the to-do daemon as the
    // launcher closes, and at the shell's start for one it stopped
    // before: the daemon then keeps each in History as cleared by him,
    // so its name is kept here no longer. A notice he cleared was read
    // at the press, so its name goes with them, as do a look's that is
    // listed no longer once the looks were heard whole, which nothing
    // is left to settle, and the moment of a row taken out by its key
    // that is out no longer. Never while the launcher is open, where u
    // takes a clear back and nothing was written.
    function clearedSettle() {
        if (provider.launcher?.open === true || Object.keys(clearedAt).length === 0)
            return;
        let left = clearedAt;
        for (const one of looks.waiting.concat(looks.reading)) {
            const name = ForYouAsks.lookNamed(one);
            if (left[name] === undefined || one.want !== undefined)
                continue;
            settleLook(one, "cleared", waitingSaid("clearedHow", {}));
            left = ForYouLater.without(left, name);
        }
        const stamp = clearedStamp("");
        const spent = name => name.startsWith("notice:")
            || looksWhole && name.startsWith("look:")
            || name.startsWith(stamp) && givenGone[name.slice(stamp.length)] === undefined;
        for (const name of Object.keys(left).filter(spent))
            left = ForYouLater.without(left, name);
        clearedLeaves(left);
    }
    // What s does on an entry with no save among its acts: it is saved
    // here by its name, and u takes that back.
    function laterSave(name) {
        return {
            key: `verb:on:waiting:notNow:later:${name}`,
            name: Words.name("verb:on:waiting:notNow"),
            verb: Words.verb("verb:on:waiting:notNow"),
            run: () => provider.laterLeaves(ForYouLater.kept(provider.laterSaved, name,
                provider.keysClock())),
            undo: () => provider.laterLeaves(ForYouLater.without(provider.laterSaved, name))
        };
    }
    // Bring It Back on one of those, which s does in Later: it is saved no
    // longer, so it stands in the menu its band is, which the foot names;
    // u saves it again as it was.
    function laterBack(name, band) {
        const said = Words.of("on:waiting").said ?? {};
        const menu = band === "all" ? "needs" : band === "due" ? "important" : "interest";
        const held = { at: 0 };
        return {
            key: `verb:on:waiting:back:later:${name}`,
            name: Words.name("verb:on:waiting:back"),
            verb: Words.verb("verb:on:waiting:back"),
            saves: said.bringsBack,
            back: true,
            tells: filledIn(said.broughtBack ?? "", { menu: Words.name(`for-you:menu:${menu}`) }),
            undone: said.backInLater,
            run: () => {
                held.at = provider.laterSaved[name] ?? 0;
                provider.laterLeaves(ForYouLater.without(provider.laterSaved, name));
            },
            undo: () => provider.laterLeaves(ForYouLater.kept(provider.laterSaved, name,
                held.at))
        };
    }
    // A band's row with its save for later, for an item with no save
    // among its acts (`saved` on the item says it has one, as a to-do and
    // a session's ask do): set on the row itself, which Now made or
    // copied, so what is stepped into is the row s was read from.
    function savedBy(item, row) {
        if (row !== null && item.saved !== true && row.saves === undefined)
            row.saves = () => provider.laterSave(item.is);
        return row;
    }
    // An entry as it stands in Later: the row its menu would hold, drawn
    // muted, its side saying it is kept for later, by whom and when
    // (ForYouLater.js's side), and its drawer saying so first. `entry`
    // is its `name`, its `row` and how it is `kept`. One saved by its
    // name (`band`, the band it came from) gives Bring It Back to s and
    // keeps its own ending, so d clears it there as anywhere; an ask
    // brings its own Bring It Back (putOffWant), and d clears it there
    // where it clears it in Needs You (askEnds), and where it doesn't
    // says it is kept already and that ss brings it back, since the
    // row's own refusal names ss as saving it.
    function laterEntry(entry, now) {
        const { name, row, kept, band } = entry;
        const side = ForYouLater.side(kept, now, forYouSaid(now),
            Words.of("on:waiting").said ?? {});
        return keptAlike(laterKept, name, [row, side, band], () => {
            const reads = () => typeof row.operands === "function" ? row.operands()
                : row.nested === true || typeof row.verbs !== "function" ? [] : row.verbs() ?? [];
            const drawn = () => provider.laterDrawn(
                typeof row.drawer === "function" ? row.drawer() : row.drawer, kept, false);
            return Object.assign({}, row, { hue: "muted", side, drawer: drawn },
                band === undefined ? (row.unended ? { unended: "saved" } : {}) : {
                    saves: () => provider.laterBack(name, band),
                    operands: reads
                });
        });
    }
    readonly property var laterKept: keeper()
    // Later's entries, as its menu holds them: what sessions ask that he
    // saved, each as its row in Needs You was, a look among them as the
    // look it is (Sessions.savedAsks, read as `sessions` and the looks
    // read those wanting him); the to-dos not his to do now, his own
    // saved and those their owners keep (WaitingOnYou.later); and each
    // entry saved by its name, wherever among the bands it would stand.
    function laterRows(whole, now) {
        const rows = [];
        const lay = (name, row, kept, band) => {
            if (row !== null)
                rows.push(laterEntry({ name, row, kept, band }, now));
        };
        heldAskRows({ asks: Sessions.savedAsks, wanting: Sessions.savedWanting }, now,
            (name, row, one) => lay(name, row,
                { by: "you", at: Sessions.wantSavedAt(one.address, one) }));
        for (const each of WaitingOnYou.later)
            rows.push(item(each));
        const named = laterSaved;
        if (Object.keys(named).length === 0)
            return rows;
        // One he cleared since is History's, and Later's again on u.
        const stays = each => named[each.is] !== undefined && clearedAt[each.is] === undefined;
        for (const band of ["all", "due", "look", "try", "read"]) {
            for (const one of whole[band].filter(stays))
                lay(one.is, one.make(now), { by: "you", at: named[one.is] }, band);
        }
        return rows;
    }
    // The asks he put off that stand still, `held` those he saved or
    // those he cleared (Sessions' `asks` and, `wanting`, the sessions
    // whose first ask is one), each laid by `lay` as the row it was in
    // Needs You, under a name, with the ask itself: a session's first
    // ask as its row, a look among them as the look it is, and what a
    // session asks beside its first as that one's row. None without
    // Agents, whose rows they are.
    function heldAskRows(held, now, lay) {
        const agents = provider.source("agents");
        if (!agents)
            return;
        const first = address => Sessions.everyAsked(address)[0] ?? { address };
        for (const session of LookWants.asking(Holding.wanting(held.wanting))) {
            const made = agents.made(session);
            lay(`want:${session.address}`, made ? wantRow(made, session) : null,
                first(session.address));
        }
        const looked = Looks.taken(LookWants.joined({ waiting: [], reading: [], history: [] },
            LookWants.looks(held.wanting)), lookAnswers,
            label => waitingSaid("answering", { choice: label }));
        for (const one of looked.waiting.concat(looked.reading))
            lay(`look:${one.id}`, keptLook(one, now), first(one.want.address));
        for (const each of held.asks) {
            if (each.one.beside !== true || String(each.one.known ?? "") === "")
                continue;
            const made = agents.made(besideNow(each.session));
            lay(ForYouAsks.besideKey(each.session.address, each.one),
                made ? besideRow(made, each.session, each.one) : null, each.one);
        }
    }
    // Tells each session owed it that he cleared its ask
    // (Sessions.clearsTell), as those he saved are told (laterTells):
    // as the launcher closes, as the shell starts and as one owed it
    // is awake and in reach again, never while the launcher is open,
    // where u takes a clearing back and its session was told nothing.
    function clearsTells() {
        if (provider.launcher?.open === true)
            return;
        Sessions.clearsTell((Words.of("on:waiting").tells ?? {}).cleared ?? "");
    }
    readonly property string clearsOwed: Sessions.clearsOwedAwake ?? ""
    onClearsOwedChanged: Qt.callLater(provider.clearsTells)
    // Tells each session owed it that he saved its ask for later
    // (Sessions.wantsTell), as the launcher closes, as the shell starts
    // and as one owed it wakes, never while the launcher is open: a u
    // there takes the saving back, and its session was told nothing.
    function laterTells() {
        if (provider.launcher?.open === true)
            return;
        Sessions.wantsTell((Words.of("on:waiting").tells ?? {})["saved-for-later"] ?? "");
    }
    readonly property string laterOwed: Sessions.wantsOwedAwake ?? ""
    onLaterOwedChanged: Qt.callLater(provider.laterTells)
    // What moved for each workstream since Joel last looked, one row
    // stepping into a row for each quest, as the quests daemon serves them
    // (Quests.qml's moved), so he needn't ask for updates (Joel,
    // 2026-11-16: "i ask for updatees all the time. that is a waste"). It
    // asks nothing of him, so it stands among Now's own rows, never in For
    // You or its count (2026-11-19: a row asking nothing comes off For
    // You). Stepping in counts what it showed then as looked at once the
    // launcher shuts, so no row goes while he reads, and what moved after
    // he stepped in is said again; until then it stays, though it then
    // holds nothing.
    property bool movedStepped: false
    property var movedSeen: []
    readonly property var movedRow: whileWanted("moved", () => {
        void source("quests")?.movedRevision;
        const rows = source("quests")?.moved() ?? [];
        if (rows.length === 0 && !provider.movedStepped)
            return null;
        // Kept while the quests that moved are the same rows, so an
        // opening that finds nothing moved again makes none.
        return keptAlike(ownKept, "moved", rows, () => movedMade(rows));
    })
    function movedMade(rows) {
        const said = Words.of("on:moved").said ?? {};
        return member({
            key: "on:moved",
            verb: "more",
            stays: true,
            name: Words.name("on:moved"),
            glyph: Words.glyph("on:moved"),
            hue: "muted",
            side: ForYou.filled(said.count ?? "{count}", { count: rows.length }),
            // A row holding parts names its members, by whole names
            // (VKCF3Z, 2026-11-08).
            note: rows.map(one => one.name).join(", "),
            empty: Words.of("on:moved").empty,
            nested: true,
            thing: true,
            drawer: () => provider.movedDrawer(rows),
            verbs: () => rows,
            targets: () => rows,
            stepped: () => {
                provider.movedStepped = true;
                provider.movedSeen = source("quests")?.movedSeen() ?? [];
            },
            run: () => provider.launcher?.enter(provider.movedRow)
        });
    }

    // What Moved's drawer: how many of the asks that moved landed, and the
    // workstream where most moved, since its note already names each one
    // (Joel, 2026-11-11 22:00: every row has a drawer giving a little more
    // than its line). Holding none, once he's stepped in and it was all
    // looked at elsewhere, it says nothing moved. While the daemon gave
    // no count for one workstream, every fact is left out rather than
    // said as nought, since a total or a busiest without it would be
    // wrong. Busiest is said only where one workstream moved more than
    // every other: with one, it would say the note again, and on a tie it
    // would call one busiest that isn't. Leading alone among two, it
    // moved at least two, so its count is always said as many.
    function movedDrawer(rows) {
        const title = Words.name("on:moved");
        if (rows.length === 0)
            return { title, body: Words.of("on:moved").empty ?? "" };
        const said = Words.of("on:moved").said ?? {};
        if (rows.some(row => !row.movedAsks))
            return null;
        const asks = rows.map(row => row.movedAsks);
        const total = which => asks.reduce((sum, one) => sum + one[which], 0);
        const most = Math.max(...asks.map(one => one.moved));
        const busiest = asks.findIndex(one => one.moved === most);
        const alone = asks.filter(one => one.moved === most).length === 1;
        const facts = [total("moved") === 0 ? null : {
            label: Words.name("on:moved:landed"),
            value: String(total("landed")),
            qualifier: ForYou.filled(said.ofMoved, { count: total("moved") })
        }, most === 0 || rows.length < 2 || !alone ? null : {
            label: Words.name("on:moved:busiest"),
            value: rows[busiest].name,
            qualifier: ForYou.filled(said.asks, { count: asks[busiest].moved })
        }].filter(fact => fact !== null);
        return facts.length === 0 ? null : { title, facts };
    }

    // For You's own rows, Later and For You itself, each kept while what
    // it says reads the same: each was made anew as anything it counts
    // moved, and For You's with it all of what's on (2026-11-10). Plain,
    // so keeping notifies nothing.
    readonly property var ownKept: keeper()

    // What the agents left for Joel to look at: a pull request, a page, a
    // file, a diff or a terminal, with why. The to-do daemon (modules/to-do)
    // watches the harness's looks folder and streams each look whole, and
    // settles one as Joel asks, so nothing here lists, reads or writes a
    // file: one Rust daemon per domain (WCJQSG, 2026-11-09), and one copy
    // of the looks rather than the 421 files the shell read and parsed on
    // Joel's machine (2026-11-13). The stream is ForYouHolds', heard while
    // the shell runs, so an opening draws from what it holds and never
    // waits on it. A machine without the daemon has no looks to show.
    readonly property var lookStream: ForYouHolds.lookStream
    // Each look's text, by its file's name, as the stream last told it,
    // with each Joel settled laid over it until the stream says so too.
    property var lookTexts: ({})
    // Each look is kept by its text, in looksParsed.by, so only a look that changed is
    // parsed again. Beside the folder's, the looks each session's presence says stand, a
    // room's and a session's on any machine (LookStands.js), each read as a file's is and
    // left out where the folder holds it. Said as one string, the same while no presence
    // says its looks otherwise, so a session working makes no look anew. One that asks
    // nothing and would open only its session's window is on neither list (openable).
    readonly property string looksStoodSaid: LookStands.said(
        Sessions.running.concat(Sessions.parked))
    readonly property var looksSplit: LookStands.openable(LookStands.once(Looks.looks(
        Object.keys(lookTexts).map(file => ({ file: file, text: lookTexts[file] }))
            .concat(JSON.parse(looksStoodSaid)), looksParsed, looksHour * 3600000)))
    // An answer kept for another showing of a file's look than the one it now names is let
    // go (LookWants.js's shownAgain), so the look shown again is his to read and answer:
    // kept, it stood in History as answered, though its session had refused the answer.
    onLooksSplitChanged: looksShownAgain()
    function looksShownAgain() {
        const again = LookWants.shownAgain(looksSplit.waiting.concat(looksSplit.reading),
            lookAnswers);
        if (again.length === 0)
            return;
        const left = Object.assign({}, lookAnswers);
        for (const id of again) {
            delete left[id];
            console.info(`Now: look ${Presented.quoted(id)} was shown again since he answered `
                + "it, so that answer is let go: it's on his list as it now reads");
        }
        lookAnswers = left;
    }
    // Those read, and those sessions raised as their wants (wantLooks), each
    // one Joel's answer has handled in History (Looks.js's taken), so it
    // leaves To Look At once the node takes the answer.
    // One a presence says is left out while its session's want is the same look, which a
    // look said once anew is (LookStands.js's besideWants), so it's one row; and once he
    // answered that want, however long its presence goes on saying it (besideAnswers).
    readonly property var looks: Looks.taken(LookWants.joined(LookStands.besideAnswers(
        LookStands.besideWants(looksSplit, wantLooksHeard), looksAnsweredAs), wantLooks),
        lookAnswers, label => waitingSaid("answering", { choice: label }))
    // Each look a presence said beside a want's look he answered that the node took, by
    // its id with the instant its session said it as (LookStands.js's answeredAs): what
    // a presence still saying it so is left out by. In memory alone, so a shell started
    // again lists such a one until its session lets it go; and by the node's word, so
    // one whose session never acted on his answer is off his list until its session
    // says it anew, or turns that answer back (lookTurnedBack).
    property var looksAnsweredAs: ({})
    // The want's look each of those was answered as, by the kept look's id: what a
    // session turning that answer back lets go of, and nothing answered as another.
    property var looksAnsweredFor: ({})
    // Lays the looks a presence says that are want's look `one`, just answered, among
    // those kept off his list, and tells the journal each newly kept.
    function twinsAnswered(one) {
        const kept = LookStands.answeredAs(looksAnsweredAs, looksSplit, one);
        const fresh = Object.keys(kept).filter(id => looksAnsweredAs[id] !== kept[id]);
        const answeredFor = {};
        for (const id of Object.keys(kept))
            answeredFor[id] = fresh.includes(id) ? one.id : looksAnsweredFor[id] ?? one.id;
        looksAnsweredFor = answeredFor;
        looksAnsweredAs = kept;
        if (fresh.length > 0)
            console.info(`Now: answered as look ${Presented.quoted(one.id)}, `
                + `${fresh.map(id => Presented.quoted(id)).join(", ")} is kept off his `
                + "list while its session's presence says it as it stood");
    }
    // An answer of his to a look its session raised as its want, which the node had put
    // and this held as taken, was turned back by its session since (Agents.qml's
    // answerTurnedBack): the look is let go of, so its row stands again unanswered, with
    // its choices, as one its session refused before the node spoke does (lookAnswered's
    // heard). Before, it stayed held as taken until its session lowered the want or raised
    // another under its id, so a press its session turned back read as taken (VV0WMB's
    // ruling of 2026-12-17: nothing stays held as taken that was not). With it go the
    // looks its presence says that were kept off his list as answered by that answer
    // (twinsAnswered): its session lowers the want as it reads his answer, so where it
    // then took nothing of it and went on saying the look, nothing of the ask stood on
    // his list at all.
    function lookTurnedBack(address, want) {
        const id = LookWants.idOf(address, want);
        const twins = Object.keys(looksAnsweredAs).filter(twin => looksAnsweredFor[twin] === id);
        if (twins.length > 0) {
            const left = Object.assign({}, looksAnsweredAs);
            for (const twin of twins)
                delete left[twin];
            looksAnsweredAs = left;
            console.info(`Now: ${twins.map(twin => Presented.quoted(twin)).join(", ")}, kept `
                + `off his list as answered as look ${Presented.quoted(id)}, is on his list `
                + "again: its session turned that answer back");
        }
        if (lookAnswers[id]?.taken !== true)
            return;
        const unheld = Object.assign({}, lookAnswers);
        delete unheld[id];
        lookAnswers = unheld;
        console.info(`Now: look ${Presented.quoted(id)}, answered and put, was turned back by`
            + " its session since: it's on his list again");
    }
    Connections {
        target: provider.source("agents")
        // A source standing in for Agents where no session answers bears no such signal.
        ignoreUnknownSignals: true

        function onAnswerTurnedBack(address, want) {
            provider.lookTurnedBack(address, want);
        }
    }
    readonly property var looksParsed: ({})
    // The hour the looks were last listed in, which a look that has waited
    // three days goes quiet by (Looks.js's quieted): set as the launcher
    // opens or shuts, as the stream tells the looks again and as the clock
    // turns a minute while the launcher is shut (hourTurnedShut), it changes
    // at most once an hour, so the looks are split again then and never on
    // each opening or minute.
    property int looksHour: Math.floor(Date.now() / 3600000)

    // The stream's looks are taken a turn after it tells them, so a burst
    // of changes, as a restart's whole answer, is taken once: taken one by
    // one, each look parsed every other again and banded For You afresh,
    // 166 times in each of Joel's openings, 60 to 82% of the 6.5 s his
    // shell's thread was pegged (H6EDLC's profile, 2026-11-10).
    Connections {
        target: provider.lookStream

        function onRevisionChanged() {
            Qt.callLater(provider.looksHeard);
        }
    }

    function looksHeard() {
        looksTold(lookStream?.held ?? {});
        lookJudged();
    }
    // Whether the looks the stream holds are a whole answer of the watch
    // now running, from a daemon that has read its looks' folder, so a
    // look they lack has ended rather than not been read (heldListed).
    // The daemon says a source by its word alone (docs/daemons.md), and
    // one just started answers the watch before it has read, its looks'
    // source not yet answering. Read as the stream stands, so it falls
    // the moment the daemon goes: what's held through a gap is the watch
    // before's.
    readonly property bool looksWhole: lookStream?.answeredThisWatch === true
        && lookStream?.sources?.looks === "answering"
    // A whole answer holding no looks changes no revision, so its being
    // answered judges a waiting link too: queued after the revision's
    // looksHeard where both come, so the looks are taken first.
    onLooksAnsweredChanged: Qt.callLater(lookJudged)

    // Hands the launcher the look a link waits on, once the looks are told.
    function lookJudged() {
        if (lookWaiting === "" || !looksAnswered)
            return;
        const id = lookWaiting;
        lookWaiting = "";
        launcher?.lookLinkHeard?.(id);
    }

    // Whether the stream has told the looks once, so a look For You lacks
    // is known not held rather than not yet heard, as just after the shell
    // starts or while the to-do daemon has never answered.
    property bool looksAnswered: lookStream?.answered === true
    // The look a link named before the stream told the looks, judged once
    // it has (Launcher.qml's lookLinkHeard); none while no link waits.
    property string lookWaiting: ""

    // Keeps the look a link names to judge once the looks are told,
    // unless they're told already, as lookPlace judged it then.
    function awaitLook(id) {
        lookWaiting = looksAnswered ? "" : String(id ?? "");
    }

    // The looks as `records` tells them, the stream's records by key, with
    // each Joel settled laid over its record until the record says it too
    // or is gone. Told as they stand, they change nothing.
    function looksTold(records) {
        looksHour = Math.floor(Date.now() / 3600000);
        const next = {};
        for (const one of Holding.lookFiles(records))
            next[one.file] = one.text;
        for (const file of Object.keys(looksSettling)) {
            const told = records[`look:${looksSettling[file].id}`]?.look;
            if (told !== undefined && told?.state !== looksSettling[file].state) {
                next[file] = looksSettling[file].text;
                continue;
            }
            if (told !== undefined && Looks.settledAlike(looksSettling[file].text, next[file]))
                looksAsShown[file] = { told: next[file], text: looksSettling[file].text };
            delete looksSettling[file];
        }
        // The daemon's text of a look settled just as the act showed it is
        // the same look, so the act's text stands while the stream tells it
        // so (Looks.settledAlike).
        for (const file of Object.keys(looksAsShown)) {
            if (next[file] === looksAsShown[file].told)
                next[file] = looksAsShown[file].text;
            else
                delete looksAsShown[file];
        }
        const files = Object.keys(next);
        if (files.length === Object.keys(lookTexts).length
            && files.every(file => lookTexts[file] === next[file]))
            return;
        lookTexts = next;
    }

    // Each look Joel settled, by its file's name, `{ id, state, text }`,
    // while the stream still tells it as it was.
    readonly property var looksSettling: ({})
    // Each look the stream told settled as the act showed it, by its
    // file's name, `{ told, text }`: the stream's text, and the act's, which
    // stands for it while the stream tells it so.
    readonly property var looksAsShown: ({})

    // A look Joel is done with, shown so in the act's own frame and asked
    // of the to-do daemon, which writes its file whole (#4012's
    // settle-look). One it doesn't settle, refused or not there to ask, is
    // put back as it read before the act and said in the journal, since a
    // look shown cleared that comes back later would say nothing of why
    // (Y2YBTS, 2026-11-10).
    function settleLook(one, state, how) {
        if (one.file === "")
            return;
        // One a session's presence says has no file here to settle: its session is told
        // he saw it, which settles one that asks nothing more (the harness's seen word),
        // and it leaves his list as its presence says it no longer. One offering choices
        // or taking his words waits for them, opened or not. The word goes as his, so it
        // goes as any answer of his does, from his own Return alone (answerLook): sent
        // from here, a walk's Clear or Open told a session he saw what no key of his
        // opened (#9723's round).
        if (LookStands.stood(one)) {
            if (LookStands.seenSettles(one)) {
                answerLook(one, LookStands.seen(one), state !== "cleared");
                lookLeaves(one);
            }
            return;
        }
        const was = lookTexts[one.file] ?? "";
        const text = Looks.rewritten(one, state, how, Date.now());
        delete looksAsShown[one.file];
        looksSettling[one.file] = { id: one.id, state: state, text: text };
        lookTexts = Object.assign({}, lookTexts, { [one.file]: text });
        lookStream.ask({ ask: "settle-look", look: one.id, state: state, how: how },
            answer => provider.lookSettled(one.file, text, was, answer));
    }

    // Put back only while nothing has settled or told the look since.
    function lookSettled(file, text, was, answer) {
        if (answer?.done === true)
            return;
        // A look's file is named for what Joel wrote, and the daemon's words
        // may quote it, so they're said by letters and as errorShown says them.
        const why = answer?.error === undefined ? "not there to ask"
            : ActsSaid.errorShown(answer.error, Options.reports);
        const named = Presented.typedShown(file, Options.reports);
        console.warn(`Now: the to-do daemon didn't settle ${named} (${why}),`
            + " so its look stands as it was");
        if (looksSettling[file]?.text !== text)
            return;
        delete looksSettling[file];
        if (lookTexts[file] === text && was !== "")
            lookTexts = Object.assign({}, lookTexts, { [file]: was });
    }

    // Opening a look: a terminal's session gone to, a place of the
    // launcher's own that a session's want names shown inside it
    // (placeShown), anything else opened by what opens its link or its
    // file. Opened, it no longer needs Joel,
    // so a waiting one is written so and moves to History, as does one
    // gone quiet there, whose file still says it waits. A terminal whose
    // session is gone opened nothing, so it stays as it was. Whether it
    // opened, so a caller settling it elsewhere settles only what opened.
    // Nor did one whose session's window can't be raised or opened
    // (Sessions.goTo), which stays as it was too.
    function openLook(one) {
        if (one.kind === "terminal") {
            if (!goToCell(one))
                return false;
        } else if (LookWants.opensCopy(one) || LookStands.opensWhole(one)) {
            // One its session's presence says, naming its whole file here, carries no
            // words: its copy opens, or it leads to its session, as a room's picture.
            // A room's file, its words carried by its want (LookWants.js's carried): the
            // room's path names nothing here, so they're written to a file of this
            // machine's own and that is opened, once it's whole (lookCopied). One that
            // couldn't be written opened nothing, so it's answered nothing and stays his
            // to open: answered as seen, its session was told he read words that never
            // reached his screen, and the look left his list (#9420's round). He's told
            // so at once, or the walk that asked is (copyUnwritten).
            // Written, it's opened by what LookWants.js's copied names for it: the reader
            // by its own program for markdown, never what the desktop takes the file for.
            const copy = LookWants.copied(one, readerProgram);
            const at = `${Quickshell.env("XDG_RUNTIME_DIR")}/${copy.name}`;
            // One that names its whole file in a quest's folder here has that copied
            // out and opened instead, off the shell's own thread, and is answered as
            // that ends (wholeAsked): he asked for it opened, which it is being. Every
            // Open asks, one whose file wasn't here at his last too, since a quest's
            // folder may come home seconds after a press (2026-12-12: three).
            if (one.whole) {
                wholeAsked(one, copy, at);
                return true;
            }
            // A picture that names no file here carries no words to open in its place:
            // it leads to its session, as it did before a look named its file, and is
            // answered as seen below, so it is never a row he can't clear.
            if (one.text === "") {
                if (!goToCell(one))
                    return false;
            } else if (!lookCopied(one, at)) {
                copyUnwritten(one);
                return false;
            } else {
                Niri.spawn(copy.by.concat([at]));
            }
        } else if (LookPlaces.goesTo(one)) {
            // One that couldn't be shown opened nothing, so it's answered nothing
            // and stays his to press, as a copy that couldn't be written does.
            if (!placeShown(one))
                return false;
        } else {
            Niri.spawn(["xdg-open", one.target]);
        }
        return lookSeenOpened(one);
    }

    // What follows look `one` opening before him, or leading him to its session.
    function lookSeenOpened(one) {
        // One raised as a want has no file to settle: one asking nothing back is answered as
        // seen, which lowers it, and one with choices waits for one of them. One whose
        // session's machine is out of reach is seen all the same: he has read it, so it
        // leaves his list, and its session is told once its machine is back (answerLook).
        if (one.want !== undefined) {
            const seen = LookWants.openAnswers(one);
            if (seen !== null) {
                answerLook(one, { value: seen, label: one.offers[0].label }, true);
                lookLeaves(one);
            }
            return true;
        }
        // Its file says he opened it, with when, so it's settled only at his
        // own Return: a walk's Open opened it before him by no key of his, and
        // what reads the file takes its settling as seen by him (B619F2B9,
        // 2026-12-15). It stands as it was, his to open or clear.
        const his = Sprouting.fromJoel(provider.launcher ?? null);
        if ((one.state === "waiting" || one.state === "quiet") && his)
            settleLook(one, "opened", waitingSaid("openedHow", {}));
        else if (!his)
            console.info(`Now: look ${Presented.quoted(one.id)} was opened by a walk from outside`
                + " the launcher and is left as it stood: no key of the person's opened it");
        return true;
    }

    // What the foot at rest says of Return on look `one` where opening it is what ends it,
    // "open, seen" (Launcher.qml's returnSaid): one with a file of its own that waits is
    // settled as opened at his Return, and one raised as a want that asks nothing back is
    // answered as seen (lookSeenOpened), so the key says it before it does it. Nothing for
    // any other, whose Return says its verb alone: one in History, read already, and one
    // that asks, which opening leaves his to answer.
    function lookSeenSaid(one, opens) {
        const ends = one.want !== undefined ? LookWants.openAnswers(one) !== null
            : one.state === "waiting";
        const said = String((Words.of(opens).said ?? {}).seen ?? "");
        return ends && said !== "" ? { verbSaid: said } : {};
    }

    // A look he read or cleared that waits only on its session hearing so leaves his list
    // at that press, kept out as what d takes out of its row is (ForYouGone.js), so through
    // a shell started again and whatever its session does after: one a session's presence
    // says stood until that session said it no more, and one raised as a want until its
    // session lowered it, so a seat that was slow, parked or deaf to the word kept on his
    // list a row he had read, with nothing he could do to it (Joel, 2026-12-11: "it just
    // goes to the pi session, and does nothing, and never goes away"). With it go the
    // looks its session's presence says of the same thing (LookStands.js's twins), which
    // stood in its place the moment its want was lowered. Each is kept out under the row
    // that holds it now, else the one it would stand in. Only at his own Return, as its
    // answer goes: a walk takes nothing off his list.
    // A want's look heard now under its id that reads otherwise than the row
    // he pressed is another its session raised over it, which he never saw
    // and his answer was refused for (answerLook): it stays. Each row keeps
    // out what it kept before that it holds still, beside the one added.
    function lookLeaves(one) {
        if (!Sprouting.fromJoel(provider.launcher ?? null))
            return;
        if (one.want !== undefined && LookWants.saysOf(LookWants.heardAs(wantLooksHeard, one))
            !== LookWants.saysOf(one))
            return;
        const held = heldIn(bandsWhole(Date.now()), null);
        const listed = looksSplit.waiting.concat(looksSplit.reading);
        let gone = givenGone;
        for (const look of [one].concat(LookStands.twins(one, listed))) {
            const name = ForYouAsks.lookNamed(look);
            const holding = Object.keys(held).filter(key => held[key].includes(name));
            const own = `on:waitingOnYou:kind:${Looks.asksNothing(look) ? "read" : "look"}`;
            const before = gone;
            for (const key of holding.length > 0 ? holding : [own]) {
                const still = ForYouAsks.among(held[key] ?? []);
                gone = ForYouGone.heldTaken(gone, key, (ForYouGone.heldThen(gone, key) ?? [])
                    .filter(still).concat([name]));
            }
            // Said once, where it wasn't out already: read and settled both ask this.
            if (JSON.stringify(gone) !== JSON.stringify(before))
                console.info(`Now: look ${Presented.quoted(look.id)} leaves his list as he `
                    + "read it, whatever its session says of it after");
        }
        givenLeaves(gone);
    }

    // Says that look `one`'s copy couldn't be written, so nothing opened, where he
    // reads it at once. Left for his next opening, a press that showed nothing said
    // nothing either, and the word lapsed unread a quarter hour on (ToldShut.js's
    // LAPSES_MS; #9430's round). Return on its row or its Open runs this with the
    // launcher still up, which then stays, its foot saying so. An Open that waits
    // for the launcher to be gone, as a look done with is opened from History
    // (openServed), runs this with it shut, so it's opened to say so, his first
    // keys held back. Asked from outside (the launcher's walking) nothing stays or
    // opens, as no press of his asked it, and the walk is told why, so it answers
    // refused: told nothing, it answered done for a look that opened nothing. Who
    // hears is the launcher's one rule, asked before the word is told and the
    // word told only where he hears it (its toldNothing), as for a look's Go To
    // that went nowhere (goToCell): told first, a program's walk wrote on a foot
    // he had up, and his own late Open over a launcher a link had opened took
    // that foot (Y2YBTS's ruling, 2026-12-10 [0410d3a1]).
    function copyUnwritten(one) {
        const why = waitingSaid("copyUnwritten", {});
        provider.launcher?.toldNothing({ told: [[why, ""]], loose: true, about: one.id }, why);
    }

    // Where quests' folders lie on this machine, as the harness keeps them and the
    // node's share brings a room's home: the one folder a look's whole file is read
    // under, made here and never said by a look (LookCopies.js).
    readonly property string questsFolder: `${Quickshell.env("XDG_DATA_HOME")
        || `${Quickshell.env("HOME")}/.local/share`}/pi/agentic-harness.pi/quest-workflow/quests`
    // What copies a look's whole file out: look-whole (modules/looks), the
    // program the account's path holds too, so a look opens by one rule here
    // and in a terminal; a case of its own runs it through each door
    // (a-looks-whole-file-is-copied-through-no-link).
    readonly property string wholeCopier: Options.lookWhole
    // How long a copy may take, in seconds, before `timeout` ends it (124): a folder
    // whose store has stopped answering, or a pipe traded in for the file, would hold
    // a copier for good, the press unanswered and unsaid.
    readonly property int wholePatience: 20
    // The looks whose whole file is being copied out now, by id: a second Open of one,
    // as a press that has shown nothing yet invites, rides the first's copy, so no two
    // copiers write one look's file at once.
    property var wholeGoing: ({})
    // The wordless looks whose session was told its file opened nothing at his Open
    // (wholeEnded), each by id to every sum it named and way the copier ended that its
    // session was told of: told once for each, not at every press, nor again where the
    // copier ends now one way and now another. One opened since is as one never told,
    // and one whose line the node didn't take is told at his next press. A look whose
    // place couldn't be shown is kept here the same, by how its press went (placeShown).
    property var wholeTold: ({})
    // Tells the session of look `one`, as the machine's own line, that his Open of its
    // whole file opened nothing (LookCopies.js's unopenedTold), and says for the journal
    // whether it was told. It is no going there of his, and no word of his.
    function unopenedTells(one, code) {
        return pressTells(one, `${one.whole.sum} ${code}`, LookCopies.unopenedTold(one.title,
            one.whole, code), "its file opened nothing, its line not taken");
    }
    // Tells the session of look `one` the line `text`, the machine's own, of a press of
    // his that showed him nothing, once for each `said`, what the press came to (kept
    // in wholeTold), and says for the journal whether it was told; `unsaid` is what the
    // journal says of a line the node didn't take, which his next press then tells.
    function pressTells(one, said, text, unsaid) {
        if ((wholeTold[one.id] ?? []).includes(said))
            return "was told so before";
        // One raised as a want is its session's own, at the address that raised it.
        const address = one.want?.address ?? lookCell(one)?.address ?? null;
        if (address === null)
            return "isn't held here to be told";
        wholeTold[one.id] = (wholeTold[one.id] ?? []).concat([said]);
        Sessions.steerUnasked(address, { text: text, from: "machine" }, put => {
            if (put)
                return;
            wholeTold[one.id] = (wholeTold[one.id] ?? []).filter(each => each !== said);
            console.warn(`Now: look ${Presented.quoted(one.id)}'s session wasn't told `
                + `${unsaid}, so his next press tells it`);
        });
        return "is being told so";
    }

    // The vocabulary's word for each step to a place a look may name, by the step as
    // LookPlaces.js names it.
    readonly property var placeNames: ({
        agents: Words.name("agents"),
        cells: Words.name("agents:cells"),
        health: Words.name("agents:health"),
        footprint: Words.name("agents:footprint"),
        node: Words.name("agents:footprint:node"),
        quests: Words.name("quests"),
        spend: Words.name("spend")
    })
    // Shows the place of the launcher's own that look `one`, a session's want, names,
    // inside the launcher, as a door goes through (Doors.qml's toPlace), and says
    // whether it did. Its Return runs with the launcher up, and the desktop's handler
    // for its link would ask the launcher from outside, which opens nothing over a
    // launcher in use: so it never goes by the link. Only his own Return shows it: a
    // walk from outside would move his launcher to a place under his next Return, so
    // it is refused and told why, as a pick is (pickFrom). A place this launcher has
    // none of now, as a cell no session here goes by or a part Agents hasn't read
    // yet, or a walk that stopped short of it, showed him nothing: the look stays on
    // his list, answered nothing, his foot says so, in the launcher's words alone and
    // never a name its session chose, and its session is told once for each way it
    // went, where the look stands still as he pressed it (LookPlaces.js's awayTold).
    // The foot says its session is told only where this press tells it.
    function placeShown(one) {
        const launcher = provider.launcher ?? null;
        const named = `look ${Presented.quoted(one.id)}`;
        if (!Sprouting.fromJoel(launcher)) {
            const outside = (Words.of("verb:on:look:place").said ?? {}).outside ?? "";
            launcher?.walkRefused?.(outside);
            console.info(`Now: ${named} wasn't shown its place: ${outside}`);
            return false;
        }
        const doors = (launcher?.sources ?? []).find(each => each.settings?.name === "doors");
        const how = doors?.toPlace?.(one.place) ?? "unlisted";
        if (how === "went") {
            delete wholeTold[one.id];
            // What becomes of its row, so a reader of a leaving knows why it left.
            console.info(`Now: ${named} was shown its place ${Presented.quoted(one.target)} `
                + "in the launcher, and it " + (LookWants.openAnswers(one) === null
                    ? "stays on his list for his pick" : "is answered as seen"));
            return true;
        }
        const tells = standsAsRead(one) ? pressTells(one, `place ${how}`,
            LookPlaces.awayTold(one.title, one.place, how, placeNames),
            "its place wasn't shown, since its line wasn't taken") : "";
        console.warn(`Now: ${named} names the place ${Presented.quoted(one.target)}, which `
            + "the launcher couldn't show, so nothing opened, " + (tells === ""
                ? "and it stands on his list no longer as he pressed it, so its session "
                    + "is told nothing"
                : `it stays on his list unseen, and its session ${tells}`));
        const its = { cell: "placeCell", quest: "placeQuest", budget: "placeBudget" };
        const naming = LookPlaces.namingOf(one.place);
        const why = waitingSaid(tells === "is being told so" ? "placeAwayTold" : "placeAway", {
            what: naming === "" ? LookPlaces.saidOf(one.place, placeNames)
                : waitingSaid(its[naming], {})
        });
        launcher?.toldNothing({ told: [[why, ""]], loose: true, about: one.id }, why);
        return false;
    }
    // Runs `command` and tells `then` how it ended, -1 where it couldn't be run at
    // all, its own words of why journalled. The cases put their own in its place.
    property var copiesWhole: (command, then) => wholeCopying.createObject(provider,
        { command: command, then: then })
    Component {
        id: wholeCopying

        Process {
            id: copier

            required property var then
            property bool began: false
            property bool told: false

            function tell(code) {
                if (told)
                    return;
                told = true;
                then(code);
                destroy();
            }

            running: true
            stderr: SplitParser {
                onRead: line => console.warn("Now: a look's whole file: "
                    + Presented.typedShown(line, Options.reports))
            }
            onStarted: began = true
            onRunningChanged: {
                if (!running && !began)
                    tell(-1);
            }
            onExited: code => tell(code)
        }
    }

    // Opens the whole file look `one` names (LookCopies.js's whole): a room's long
    // file, of which its want carries only the start, or its picture, of which it
    // carries nothing, where the node's share has brought it home under its quest's
    // folder. The script copies it out through no link and holds its bytes to the sum
    // the look named, off the shell's own thread, and how it ended says what opens
    // (wholeEnded). Whether the press was his is read now, as the act runs, never as
    // the copy ends, when a walk from outside that asked it would have ended and its
    // opening would be answered as seen by him (answerLook's guard). Such a walk is
    // told now that the copy is under way, since it ends before the copy does: told
    // nothing, it answered done for a look that may yet open nothing.
    function wholeAsked(one, copy, at) {
        const his = Sprouting.fromJoel(provider.launcher ?? null);
        if (!his)
            provider.launcher?.walkRefused?.(waitingSaid("wholeOpening", {}));
        if (wholeGoing[one.id] === true)
            return;
        wholeGoing[one.id] = true;
        const whole = LookCopies.wholeCopied(one, copy.name, readerProgram);
        const to = { copy, at, whole, his,
            dest: `${Quickshell.env("XDG_RUNTIME_DIR")}/${whole.name}` };
        copiesWhole(["timeout", String(wholePatience), wholeCopier, questsFolder,
            one.whole.quest, one.whole.path, one.whole.sum, to.dest], code => {
            delete wholeGoing[one.id];
            wholeEnded(one, to, code);
        });
    }

    // What follows the copy of look `one`'s whole file ending as `code`: copied, it
    // opens; else the words its want carried open in its place, as they did before a
    // look named its whole file, only its start where its room cut it, and the
    // journal says why the whole didn't, and he's told at his next opening that only
    // its start opened, where its drawer said the whole would; and with no words, as
    // a picture has none, nothing opens, which he's told with why, only a file not
    // found said as not here yet; the look stays on his list, answered nothing, and its
    // session is told once that it opened nothing and what brings it (unopenedTells),
    // where the press was his. It never leads to its session in the file's place: his
    // second press did, and answered the look as seen, so on 2026-12-12 a session was
    // told he saw a picture that had opened nowhere. d takes such a row off his list:
    // Clear It on one kept as a file, Save It for Later on one raised as a want (lookRow).
    // Opened either way, one asking nothing back is answered as seen, where the
    // press was his. A walk's copy that fails tells its session nothing: no press of
    // his found the file missing. Nor is one told whose look left his list, or was
    // raised anew, while its copy ran: what it would be told stands no longer.
    function wholeEnded(one, to, code) {
        const fell = LookCopies.fellTo(code, one.text !== "");
        const gone = ", and it stands on his list no longer as he pressed it, so its "
            + "session is told nothing";
        const tells = () => standsAsRead(one)
            ? `, it stays on his list unseen, and its session ${unopenedTells(one, code)}` : gone;
        const stays = fell === "none" && to.his ? tells() : "";
        if (fell !== "whole")
            console.warn(`Now: look ${Presented.quoted(one.id)}'s whole file wasn't opened, `
                + `since ${LookCopies.whySaid(code)}, so `
                + (fell === "start" ? "the words its want carried open in its place"
                    : `nothing opened${stays}`));
        if (fell === "whole")
            delete wholeTold[one.id];
        if (fell === "none" || (fell === "start" && !lookCopied(one, to.at))) {
            // Told only where the press was his: a walk from outside has ended by now,
            // and a word told then would open his launcher for a press he never made.
            const why = waitingSaid(fell === "none" ? LookCopies.shortSaid(code, fell)
                : "copyUnwritten", {});
            if (to.his)
                provider.launcher?.toldNothing({ told: [[why, ""]], loose: true,
                    about: one.id }, why);
            return;
        }
        Niri.spawn(fell === "whole" ? to.whole.by.concat([to.dest]) : to.copy.by.concat([to.at]));
        // Said where it opened too, so a reader of the journal needn't infer it.
        if (fell === "whole")
            console.info(`Now: look ${Presented.quoted(one.id)}'s whole file opened`);
        if (fell === "start" && to.his)
            provider.launcher?.tellOnOpen([[waitingSaid(LookCopies.shortSaid(code, fell), {}),
                ""]], true, one.id);
        // One a presence says is settled as any look opened is, which tells its session
        // he saw it where that is all it waits for (settleLook).
        if (to.his && LookStands.stood(one)) {
            settleLook(one, "opened", waitingSaid("openedHow", {}));
            return;
        }
        const seen = to.his ? LookWants.openAnswers(one) : null;
        if (seen !== null)
            answerLook(one, { value: seen, label: one.offers[0].label }, true);
    }

    // Whether look `one` stands on his list still, reading as it did when its row was
    // made (LookWants.js's saysOf): one lowered, or raised anew under its id, doesn't.
    function standsAsRead(one) {
        const now = looks.waiting.concat(looks.reading ?? []).find(each => each.id === one.id);
        return now !== undefined && LookWants.saysOf(now) === LookWants.saysOf(one);
    }

    // Writes the copy of a room's file that carried look `one` opens to `at`, in the
    // shell's runtime folder, which is his alone. Whether it was written: whole before
    // it's opened, the shell waiting on it, so what opens it never reads half. Each
    // copy is written by a FileView of its own. One kept for them all wrote nothing,
    // and said nothing, where the words were those it last wrote, whatever its path:
    // a second Open of one look opened nothing, nor did a look carrying the same words
    // as the last, whose file was never made; and both its words, written or not, come
    // before setText returns (Quickshell 0.3.2, tried 2026-12-10). One that couldn't
    // be written is said in the journal with the look it was of and where.
    function lookCopied(one, at) {
        const copy = lookCopying.createObject(provider, { path: at });
        let failed = null;
        let wrote = false;
        copy.saved.connect(() => {
            wrote = true;
        });
        copy.saveFailed.connect(error => {
            failed = FileViewError.toString(error);
        });
        copy.setText(one.text);
        copy.destroy();
        if (!wrote)
            console.warn(`Now: the copy of look ${Presented.quoted(one.id)}'s file wasn't `
                + `written to ${Presented.quoted(at)} (${failed ?? "no word of the write"}),`
                + " so nothing opened and the look stays unanswered");
        return wrote;
    }
    Component {
        id: lookCopying
        FileView {
            preload: false
            blockWrites: true
            printErrors: false
        }
    }

    // Which live session each cell is now, as the agents daemon serves it
    // (modules/agents/src/cells.rs). A look's row is kept by the address
    // its cell goes to (keptLook), so only a look whose cell moved is made
    // again; Talk and Go To read the cell again as they're pressed.
    Daemon {
        id: cellsDaemon

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
        kind: "agent-cell"
        watching: ({ place: "agents" })
        answersWhole: true
        // Where a cell goes is only true while the daemon answers, so its
        // records go with it and cellFor's search on the look's quest decides.
        keptThroughGap: false
    }

    // The cell a look leads to, running or parked, as the agents daemon
    // names it (Looks.js's cellFor): the session that left it, else its
    // quest's own, else one on its quest. It reads the daemon's revision,
    // since `held` changes in place, so a binding over it hears a cell move.
    // One a session's presence says leads to that session alone, at the address that says
    // it (LookStands.js's cellOf): led by the quest or the pi id its presence claims, its
    // Talk, Go To and answer went to another quest's session.
    function lookCell(one) {
        if (LookStands.stood(one))
            return LookStands.cellOf(one, Sessions.running, Sessions.parked);
        void cellsDaemon.revision;
        return Looks.cellFor(one, cellsDaemon.held, Sessions.running, Sessions.parked);
    }

    // Goes to the window of the cell a look leads to, as it stands when
    // pressed, waking it first where it's parked, as a want's Go To does.
    // Where none is held it says so in a notice's Go To's own words: that
    // its session has ended, has moved on to another quest where it's
    // still held (Looks.js's movedOn), or isn't heard yet while no session
    // here was (the launcher's goneSaid). Who hears it is the launcher's
    // one rule for an act that did nothing (its toldGone): a walk is told
    // why, whatever is up, and nothing is said to him; a launcher up, as
    // it is when a look raised as a want runs its Open (lookRow's `now`),
    // stays with it on its foot,
    // where the Return that ran the act shut it on a press that showed
    // nothing (Y2YBTS's finding, #9446's round); over a talk line Joel has
    // up nothing opens over what he's typing and it waits for his next
    // opening; and shut, as a press run late finds it, the launcher opens
    // to say it, his first keys held back. The journal names what the
    // look led by and who heard, so a report reads why. One held that
    // can't be gone to, as one on another machine no holder keeps, is
    // heard the same way, its why said by Agents' refusedGoing. Whether it
    // went: a parked one whose wake is refused later says why on the foot,
    // and still counts, since the wake was asked; one refused at once, by
    // a node out of reach, didn't go (Sessions.wakeToGo).
    function goToCell(one) {
        const launcher = provider.launcher ?? null;
        const cell = lookCell(one);
        if (cell === null) {
            const moved = Looks.movedOn(one, Sessions.running, Sessions.parked);
            const heard = heardGone(moved);
            console.warn(`Now: no session held for look ${JSON.stringify(one.id)} to go to:`
                + ` cell ${JSON.stringify(one.cell ?? null)}`
                + ` (led by ${JSON.stringify(Looks.cellNamed(one))}),`
                + ` hypha ${JSON.stringify(one.quest ?? null)},`
                + ` session ${JSON.stringify(one.session ?? null)}, the daemon says`
                + ` ${JSON.stringify(Looks.cellGoes(one, cellsDaemon.held))},`
                + ` ${moved ? "moved on" : "gone"}, heard by: ${heard}`);
            return false;
        }
        const up = launcher?.open === true || launcher?.opening === true;
        const toldBefore = launcher?.walkTold?.length ?? 0;
        if (!Sessions.wakeToGo(Sessions.parkedAs(cell.address), cell)) {
            // Agents' refusedGoing says why: to the walk that asked, which is
            // no press of his, so nothing opens over what he types in; else on the
            // foot, or kept for his next opening, and may have opened the launcher
            // to say it, so the journal says whether it was up before the asking.
            // It tells a walk nothing where it holds its word back, as for a wake
            // refused at once, and a walk told nothing answers done: so one told
            // no why as the going was asked is told Now's own. Only a walk still
            // waiting on its act is refused so: one that answered before the act
            // ran (the launcher's walkedLate), as for a look's Go To and a filed
            // look's Open, has read done, and the journal alone hears.
            const told = launcher?.walking === true
                && (launcher.walkTold ?? []).slice(toldBefore).some(why => why !== "");
            const toldTo = launcher?.walkedLate === true
                ? "the journal alone, its walk answered already" : "its walk";
            const heard = told ? `${toldTo}, as Agents told it`
                : launcher?.heardNothing("", waitingSaid("notGoneTo", {}))
                    ?? "nobody, with no launcher";
            console.warn(`Now: look ${JSON.stringify(one.id)}'s session`
                + ` ${JSON.stringify(cell.address ?? null)} couldn't be gone to, the`
                + ` launcher ${up ? "up" : "not up"} as it was asked, heard by: ${heard}`);
            return false;
        }
        return true;
    }
    // Says a look's session is gone, `moved` on or not, and gives who heard
    // it, for the journal: the launcher's own telling of a session gone
    // (its toldGone), which asks who hears before it tells, so a walk's
    // word goes to its walk alone and his own waits where the launcher up
    // isn't his. Told first, as it was here, a walked look's word was
    // written on a foot he had up (Y2YBTS's ruling, 2026-12-10 [0410d3a1]).
    function heardGone(moved) {
        return provider.launcher?.toldGone(moved) ?? "nobody, with no launcher";
    }

    // What a look's row does with the cell behind it (Joel, 2026-11-16:
    // "the look list is useless. i have no way to go from the thing it
    // shows to engaging with the thing working on it"): Talk, Agents' own,
    // whose words go to that cell unless it's asking (talkTo), and Go To
    // its window, which a terminal's Open already is, offered as Agents
    // offers it: where it has a window, or is parked and wakes into one;
    // then Explain It, which says what the cell works on in a sentence or
    // two and, where it waits on Joel, which act on the row answers it
    // (explainAct), where the machine has Ask's pi to answer it: Talk and Go
    // To, which reach the cell, and a terminal look's own Open, which is Go
    // To, under the name its row shows (LookForm.presses). Any other look's
    // Open, and its choices, answer the look, not what the cell asks now,
    // which may be another question, and Clear It answers nothing. None
    // while no cell is held for it, or Agents isn't there to talk through.
    function cellActs(one) {
        const cell = lookCell(one);
        const agents = provider.source("agents");
        if (cell === null || !agents)
            return [];
        const talk = [talkTo(cell)].filter(act => act !== null);
        const reachable = agents.windowedOf(cell) || !!Sessions.parkedAs(cell.address);
        const leads = one.kind === "terminal";
        const acts = leads || !reachable ? talk : talk.concat([thing({
            // Under Go To's own word, so the : line names it as a want's is.
            key: `verb:on:waiting:go:on:look:${one.id}`,
            verb: Words.verb("verb:on:waiting:go"),
            name: Words.name("verb:on:waiting:go"),
            glyph: Words.glyph("verb:on:waiting:go"),
            hue: "action",
            side: cell.title,
            later: true,
            run: () => provider.goToCell(one)
        })]);
        const names = acts.map(act => act.name);
        const beside = leads ? LookForm.presses(one, names, lookOpenName(one)) : names;
        return source("ask") === null ? acts : acts.concat([explainAct(
            `verb:on:waiting:explain:on:look:${one.id}`, cell, beside)]);
    }
    // A look's `acts` with Its Cell, the door to the page in Agents of the
    // cell behind it, where the doors place it in the row's step
    // (Provider.qml's withItsCell), `verb` the verb its row says: a look
    // led to its cell's window and never to its page, where every other
    // row of one cell does (VQWU3R, 2026-12-15). As they are while no
    // cell is held for it.
    function withLookCell(one, acts, verb) {
        const cell = lookCell(one);
        return cell === null ? acts
            : provider.withItsCell(acts, cell.address, cell.title ?? "", verb);
    }
    // Its Cell alone, in a list, for a row that places it itself among
    // its acts: the door to the page in Agents of the cell at `address`,
    // called `name` until its page says. None in a launcher that holds
    // no doors.
    function itsCell(address, name) {
        return provider.withItsCell([], address, name);
    }

    // What a look's Open is named on its row, waiting or in History: in the
    // look's own words where it says them, else Go To for a terminal's and
    // Open for any other's.
    function lookOpenName(one) {
        return LookForm.actOf(one, lookActNames) || Words.name(lookOpens(one), undefined,
            LookPlaces.goesTo(one) ? { place: LookPlaces.stepsOf(one.place, placeNames)[0] } : {});
    }
    // The launcher's word for what Return does on a look: goes to a terminal's
    // session, shows a place of the launcher's own that a session's want names,
    // which it names by the collection it's in, and opens any other.
    function lookOpens(one) {
        if (LookPlaces.goesTo(one))
            return "verb:on:look:place";
        return one.kind === "terminal" ? "verb:on:waiting:go" : "verb:on:look:open";
    }

    // Explain It on `cell`, under `key`: the machine's quick model asked
    // what the session works on, why and how it stands, its answer then
    // standing in the act's place (Explainer.qml), so Joel needn't open a
    // session to know what a short line is about (WCJQSG, 2026-11-17).
    // `beside` names the acts on its row, which its answer may point to,
    // so it goes once they change (Explainer.qml's shown).
    function explainAct(key, cell, beside) {
        const shown = explainer.shown(key, beside);
        return thing(Object.assign({
            key: key,
            verb: Words.verb("verb:on:waiting:explain"),
            name: Words.name("verb:on:waiting:explain"),
            glyph: Words.glyph("verb:on:waiting:explain"),
            hue: "action",
            side: cell.title,
            stays: true,
            changes: false,
            run: () => explainer.explain(key, cell.address, beside)
        }, shown === null ? {} : {
            name: shown.name,
            reads: shown.reads,
            note: shown.note,
            hue: shown.hue
        }));
    }

    // Explain It's asking and answering, for every row with it.
    Explainer {
        id: explainer

        realm: Sessions.realm
        launcher: provider.launcher
        said: Words.of("verb:on:waiting:explain").said ?? {}
        onChanged: provider.changed()
    }

    // The answers Joel gave looks, `{ [look id]: { label, at, sent, taken,
    // failed } }`, each shown as given while the node is asked (Looks.js's
    // answering), then, once it took it, in History (Looks.js's taken), or
    // said not to have gone (Looks.js's unanswered). Replaced whole, so
    // what reads it hears, and again as its 5 s comes, so one shown on an
    // idle For You changes when it should (answersLapse).
    property var lookAnswers: ({})
    // How many answers have been sent, each answer's `sent` its count, so
    // two are told apart however close in time.
    property int answersSent: 0

    onLookAnswersChanged: {
        const wait = Looks.answersChange(lookAnswers, Date.now());
        if (wait === null) {
            answersLapse.stop();
        } else {
            answersLapse.interval = Math.max(1, wait);
            answersLapse.restart();
        }
    }

    Timer {
        id: answersLapse

        onTriggered: provider.lookAnswers = Object.assign({}, provider.lookAnswers)
    }

    // How long until the sides next change, in ms, or -1 while nothing
    // waits: for a case to see the timer armed as answers come and go.
    readonly property int answersDue: answersLapse.running ? answersLapse.interval : -1

    // Answers a look with one of its choices where it is, rather than in a
    // session that has moved on (Joel, 2026-11-11: "engaging with drops me
    // into a pi sessino that has already moved on from it is a waste of my
    // time"): a steer tells the session that left it, where that is the
    // look's cell (lookCell) and left it (Looks.leftIt), at the address
    // Talk reaches, or the look's own where the cell only lists that, never
    // one on another quest that lists its address, or else its quest's, which
    // writes the look resolved (Looks.js's answer). One the node took
    // leaves what waits at once. One with nobody to tell, never sent, that
    // the node couldn't give or went before saying it took, or that no word came
    // for, says so at its side (Looks.js's unanswered), the journal saying
    // why where it ended. Its choices stay away only while no word has come
    // on a connection still open (Looks.js's awaiting), and one run then,
    // from acts drawn before it was given, sends nothing; the connection
    // going ends that wait, as every ask's (Daemon.qml's gone). A word for
    // an answer since replaced changes nothing (`sent`). An answer goes as
    // Joel's, so it goes only from his own Return (Sprouting.fromJoel),
    // never from a walk (`launcher do`), which any program of his can ask,
    // an agent's among them (Y2YBTS, 2026-11-30). Refused, nothing is kept,
    // so its choices stay, and the walk is told why (Launcher.qml's
    // walkedRun), in words of its own where the words say none, since an
    // empty why reads as done; only the journal says it, since a notice
    // would let any program put one on his screen. The guard reads the
    // walk as the act runs, so an answer's act stays (lookRow), never
    // later, which would run once the walk had ended.
    function answerLook(one, choice, opened) {
        if (!Sprouting.fromJoel(provider.launcher ?? null)) {
            const outside = (Words.of("verb:on:look:answer").said ?? {}).outside
                || "not answered from outside the launcher";
            provider.launcher?.walkRefused?.(outside);
            console.info(`Now: look ${Presented.quoted(one.id)} wasn't answered: ${outside}`);
            return;
        }
        // One whose session's machine is out of reach has nowhere to send it: what he
        // gave is kept, the look leaves his list at once, and it's sent as the machine
        // comes back (looksSeenAway). A choice pressed then went out as any answer and
        // was said unsent, and one opened stayed to read with nothing he could do to
        // take it away (2026-12-09). Only that he saw it is kept so: a choice among
        // several is neither kept nor sent, and its look stays (LookWants.js's saysSeen).
        // Its reach, and that it only shows him something, are read as it's heard now, never
        // from the row, which may have been made before its machine went or came back: one
        // held on a row's old word after its machine was back was sent at no later change.
        const heardNow = LookWants.heardAs(wantLooksHeard, one);
        if (one.want !== undefined && heardNow.unreached === true) {
            if (heardNow.shows !== true || !LookWants.saysSeen(choice)) {
                // One whose want rides out its machine's redial (lookRides) keeps its row,
                // his to press, so its press is answered on the foot as its ask's own row
                // answers a Return. Its session is found as the look is heard now, which
                // may lead where the row was drawn beside a first, and it's said while
                // that session is heard at all: its minute just over and the lists not
                // yet weighed again, a press did nothing and said nothing. One whose
                // session is heard no longer says nothing here, as before.
                const from = lookRaisedBy(heardNow);
                if (from) {
                    provider.launcher?.say([[waitingSaid("notReachedYet",
                        { name: from.title ?? one.want.address }), ""]], true);
                }
                console.info(`Now: look ${Presented.quoted(one.id)} wasn't answered: its `
                    + "session's machine is out of reach, and only that he saw it is kept");
                return;
            }
            // What he read is what the row showed: where the look heard now under its id
            // reads otherwise, its session raised another over it, and kept as that one's,
            // his read took a look he never saw off his list (#9138's round). Nothing is
            // kept then, and the look as it now reads stays his to open.
            const says = LookWants.saysOf(one);
            if (LookWants.saysOf(heardNow) !== says) {
                console.info(`Now: look ${Presented.quoted(one.id)} wasn't kept as read: `
                    + "its session raised another under its id since its row was made");
                return;
            }
            looksSeenAway = LookWants.readAway(looksSeenAway, one.id,
                Object.assign({ says: says }, choice));
            console.info(`Now: look ${Presented.quoted(one.id)} was read while its session's `
                + "machine is out of reach: off his list, and said so to it once it's back");
            return;
        }
        lookSent(one, choice, opened === true ? "opening" : "press");
    }
    // What Joel gave each look he read while its session's machine was out of reach, by the
    // look's id, kept in memory alone: a shell started again lists the look anew. Each is
    // sent as its session is in reach again with the same want still standing; one whose
    // want was lowered meanwhile is named by no look again, so it's sent nothing. It's held,
    // and its look kept off his list, until the node took the answer and its session lowered
    // the want: let go as it was sent, one the node didn't take, or took no word of, came
    // back on his list said unanswered and was never said again, and one taken came back
    // until its session lowered it (#9078's round). One that doesn't go is said again as
    // its sessions are next heard, a few times at most (LookWants.js's AWAY_TRIES), and is
    // then his to read again. One whose want came to ask him something under the same id
    // is let go, so it's on his list as the ask it is: held, it was neither sent, let go
    // nor listed until the shell next started (#9099's round).
    property var looksSeenAway: ({})
    onWantLooksHeardChanged: {
        looksReworded();
        looksSeenBack();
    }
    // A session's want keeps one id through every look it raises while another stands (the
    // harness's wants.ts: its kind, and when that kind first stood), so its second look, or
    // the one beneath once he answered the topmost, is heard under the id his answer to the
    // first is kept by. Kept on, the new look was off his list as one answered, and nothing
    // he pressed reached it: "answered already", to the journal alone. An answer, or a read
    // kept while its machine was away, is for the look as it then read, and is let go once
    // the look heard under its id reads otherwise, so that one is his to read and answer.
    function looksReworded() {
        const moved = LookWants.reworded(wantLooksHeard, lookAnswers, looksSeenAway);
        if (moved.length === 0)
            return;
        const left = Object.assign({}, lookAnswers);
        for (const id of moved) {
            delete left[id];
            looksSeenAway = LookWants.readAway(looksSeenAway, id, null);
            console.info(`Now: look ${Presented.quoted(id)} reads otherwise than when he `
                + "answered it, its session having raised another under its id: it's on his "
                + "list as the look it now is");
            // One he read left his list by its id (lookLeaves), so the look it now is
            // is put back, as a link puts back one taken out with its row.
            for (const kind of ["read", "look"])
                givenLeaves(ForYouGone.heldBack(givenGone, `on:waitingOnYou:kind:${kind}`,
                    `look:${id}`));
        }
        lookAnswers = left;
    }
    function looksSeenBack() {
        for (const id of LookWants.saidBack(wantLooksHeard, looksSeenAway, lookAnswers))
            looksSeenAway = LookWants.readAway(looksSeenAway, id, null);
        for (const id of LookWants.askedBack(wantLooksHeard, looksSeenAway)) {
            looksSeenAway = LookWants.readAway(looksSeenAway, id, null);
            console.info(`Now: look ${Presented.quoted(id)}, read while its session's machine `
                + "was out of reach, asks him something now: it's on his list again");
        }
        for (const one of LookWants.dueBack(wantLooksHeard, looksSeenAway, lookAnswers)) {
            const kept = looksSeenAway[one.id];
            // Left for the next time this runs, with no try counted, and not given up on
            // either: its last send may yet have arrived (#9146's round).
            if (LookWants.tooSoon(LookWants.keptOf(lookAnswers, one.id), Date.now(),
                TalkAnswers.SENT_STANDS_MS))
                continue;
            if (kept.tries >= LookWants.AWAY_TRIES) {
                looksSeenAway = LookWants.readAway(looksSeenAway, one.id, null);
                console.warn(`Now: look ${Presented.quoted(one.id)}, read while its session's `
                    + `machine was out of reach, wasn't taken in ${kept.tries} tries: it's on `
                    + "his list again");
                continue;
            }
            looksSeenAway = LookWants.tried(looksSeenAway, one.id);
            console.info(`Now: look ${Presented.quoted(one.id)}, read while its session's `
                + "machine was out of reach, is said so to it now it's back");
            lookSent(one, { value: kept.value, label: kept.label }, "later");
        }
    }
    // One whose send back didn't go is said again a while on too, whether or not its
    // sessions are heard anew: on a quiet realm nothing changed what's heard, so it stayed
    // off his list and unsaid with no bound in time (#9099's round). It runs only while
    // one is due. A turn inside the hold of a send that went unheard (tooSoon) costs
    // nothing, so it turns as often as a send the node refused can go again: three of
    // those end in a minute, three unheard in two.
    Timer {
        id: seenBackAgain

        interval: 20000
        repeat: true
        running: LookWants.dueBack(provider.wantLooksHeard, provider.looksSeenAway,
            provider.lookAnswers).length > 0
        onTriggered: provider.looksSeenBack()
    }

    // Whether a look read away is owed another try, for a case to see the timer armed.
    readonly property bool looksBackOwed: seenBackAgain.running
    // Sends `choice` as the answer to look `one`: answerLook's, once it's his own Return's
    // and its session can be reached, then or since. `by` says whose send it is, and only a
    // "press" of his on a choice is told on his foot why nothing went. An "opening" is one
    // given by his opening a look that asks nothing back (openLook), which opened what he
    // asked for, so no more is said, whether the look still stands or has left his list:
    // told only where it stood, an opening of a row held still said it was answered
    // already once its session had lowered the want his first opening answered (#9289's
    // round). But for one its session has raised another over, under its id: what he
    // opened is the row's, no longer what stands on his list, and the foot's word is the
    // one sign of it (#9296's round). It's told as an act's word is once the launcher is
    // gone (tellOnOpen): Return on its row shuts the launcher before the look opens, and
    // said outright it stood on the foot of whichever opening came next, however late.
    // Opened from the acts he stepped into, the launcher is still up as it's said and
    // shuts a frame on, so there it's said outright as before. One "later" is sent since,
    // at no Return of his, so a
    // refusal of it is said to the journal alone. Any other word, or none, says nothing.
    function lookSent(one, choice, by) {
        // Whether a key of his sends it, read as the press runs: one sent "later" is his
        // answer still, and no key's (Agents.qml's answerKept).
        const his = by !== "later" && Sprouting.fromJoel(provider.launcher ?? null);
        // The answer kept for it till now, put back where this one is refused.
        const before = LookWants.keptOf(lookAnswers, one.id);
        // A row held still on screen (Steady.js) can offer a want-look's choices after its
        // session lowered its want, its machine went out of reach or he put it off, so one
        // is answered only while For You still lists it. One read away is off his list
        // while it's held, so it's asked of those heard. One listed under its id that reads
        // otherwise is another look of its session's, which an answer to this one would
        // answer where it offers the same choice. A file's look told as another showing
        // than the row was drawn at is one its session would refuse the answer for, and
        // it's read as told, whether or not an answer to it is kept (LookWants.js's
        // staleAs), and one told no longer is off his list. Each is said on his foot where
        // the press was his, since a Return that did nothing and said nothing read as one
        // unheard; it's asked before anything else, so a stale press lays nothing over the
        // answer kept for what now stands, and says so though that answer is still on its
        // way: asked after, it was refused with no word (#9227's round). A send made since,
        // at no Return of his, is of a look drawn from those heard as it's sent
        // (looksSeenBack), so it's none of these; were it ever one, the journal alone says.
        const stale = LookWants.staleAs(one,
            (listed => listed.waiting.concat(listed.reading))(
                looksSeenAway[one.id] === undefined ? looks : wantLooksHeard),
            looksSplit.waiting.concat(looksSplit.reading));
        // A file's look the stream doesn't tell is off his list only where what it tells
        // is whole (looksWhole): through a gap, as while the to-do daemon starts again at
        // a switch, a look it lacks may only not be read yet, so his answer is sent, as it
        // was before a look told no longer was refused.
        const unread = stale === "unlisted" && one.want === undefined && !looksWhole
            && !LookStands.stood(one);
        if (stale !== "" && !unread) {
            console.info(`Now: look ${Presented.quoted(one.id)} `
                + `${stale === "again" ? "was shown again as another" : "is no longer listed"}`
                + ", so it wasn't answered");
            const told = [[waitingSaid(LookWants.staleSaid(stale, before), {}), ""]];
            if (by === "press")
                provider.launcher?.say(told, true);
            else if (by === "opening" && stale === "again")
                provider.launcher?.tellOnOpen(told, true, one.id);
            return;
        }
        // A want answered once is done with, as its session lowers it, though To Read keeps
        // one asking nothing back until it does; one refused or unsent may be answered again.
        // A file's look whose answer was taken is done with too, though its file waits
        // until its session writes it resolved: a second press on its row, held still,
        // sent again and laid an answer still out over the one taken (#9261's round). The
        // answer kept is to the showing the row names, one to another being let go as the
        // look is told again (looksShownAgain) and a row of another refused above, but
        // for one not told while the looks told aren't whole, which is refused here. And
        // none follows an answer still on its way, which may yet reach its session. His
        // foot says which for a press of his (LookWants.js's spentAs). One out past when
        // a word of it comes is warned of, with how long it's been out, the journal's one
        // trace of a node that never answers; a second Return inside the node's answering
        // is no fault, and was warned of in the same words. One dated after the clock, as
        // a clock stepped back leaves it, reads as on its way till the clock passes it.
        const at = Date.now();
        const spent = LookWants.spentAs(one, lookAnswers, at);
        if (spent !== "") {
            const unsent = `Now: not sending ${Presented.quoted(choice.label)} to look`
                + ` ${Presented.quoted(one.id)}, `;
            if (spent === "answerUnheard")
                console.warn(`${unsent}whose answer has been out `
                    + `${Math.round((at - before.at) / 1000)} s with no word of it`);
            else
                console.info(unsent + (spent === "answeredAlready"
                    ? "which was answered already" : "whose answer may still reach its session"));
            if (by === "press")
                provider.launcher?.say([[waitingSaid(spent, {}), ""]], true);
            return;
        }
        answersSent += 1;
        const sent = answersSent;
        // What it said as he answered it, kept with the answer (looksReworded); a file's
        // look, settled by its file, keeps none, and keeps which showing it was instead,
        // where its record counts them (looksShownAgain).
        const says = one.want !== undefined ? LookWants.saysOf(one) : undefined;
        const shown = one.want !== undefined ? null : LookWants.shownAt(one);
        const keeping = fields => Object.assign({ label: choice.label, at: at, sent: sent,
            says: says }, shown === null ? {} : { raised: shown }, fields);
        // One a session raised as its want goes back through that want (wantAnswered).
        // One a presence says goes to the session that says it, by the id it says.
        const told = one.want !== undefined ? Object.assign({ steer: null }, one.want)
            : LookStands.stood(one) ? LookStands.answer(one, choice, at)
            : Looks.answer(one, choice, lookCell(one), at);
        if (told === null) {
            console.warn(`Now: nobody to tell the answer to look ${Presented.quoted(one.id)}:`
                + ` address ${Presented.quoted(one.address ?? null)},`
                + ` hypha ${Presented.quoted(one.quest ?? null)}`);
            lookAnswers = Object.assign({}, lookAnswers,
                { [one.id]: keeping({ failed: "nobody" }) });
            return;
        }
        lookAnswers = Object.assign({}, lookAnswers, { [one.id]: keeping({}) });
        const heard = (put, answer, reached, refused) => {
            const left = Object.assign({}, provider.lookAnswers);
            if (left[one.id]?.sent !== sent)
                return;
            // Refused here before it went (answerKept's walk or second answer): what it
            // stood as before is kept, an earlier failure still said, so its choices stay,
            // and the foot says the shell's why, as For You's own want answers do, never
            // the node's. Or refused by its session, which said it took nothing of it
            // before the node said it was put (`put` true): it went, so no earlier failure
            // of the node's is said over it, and its why comes after the node's answer,
            // when the launcher may have shut, so it's told as an act's word is
            // (tellOnOpen). One sent since, at no Return of his, is then his to read
            // again at once: said again as one that didn't go is, each try was a steer
            // its session refused and an answer kept in the place of one of his.
            if (refused !== undefined) {
                console.info(`Now: look ${Presented.quoted(one.id)} wasn't answered: ${refused}`);
                if (before === undefined || put)
                    delete left[one.id];
                else
                    left[one.id] = before;
                provider.lookAnswers = left;
                if (put && by === "later") {
                    provider.looksSeenAway = LookWants.readAway(provider.looksSeenAway,
                        one.id, null);
                    console.info(`Now: look ${Presented.quoted(one.id)}, read while its `
                        + "session's machine was out of reach, was refused by its session as "
                        + "it was said so: it's on his list again");
                }
                if (refused !== "" && by === "press" && put)
                    provider.launcher?.tellOnOpen([[refused, ""]], true, one.id);
                else if (refused !== "" && by === "press")
                    provider.launcher?.say([[refused, ""]], true);
                return;
            }
            if (put) {
                left[one.id] = Object.assign({}, left[one.id], { taken: true });
                provider.lookAnswers = left;
                if (one.want !== undefined)
                    provider.twinsAnswered(one);
                // One the daemon kept is owed its session, not with it: his press is told
                // so on the foot in the words its ask's own row says it in, where saying
                // nothing read as an answer that arrived. One sent at no Return of his
                // says nothing, as a refusal of one doesn't.
                if (answer?.kept === true && by === "press")
                    provider.launcher?.say([[
                        waitingSaid("answerKept", { label: choice.label }), ""]]);
                return;
            }
            const failed = provider.answerFailed(reached, answer);
            const words = {
                unsent: "never sent, with no node connected",
                dropped: "sent, but the node went before saying it took it",
                // The node's refusal by its codes, its words said only by how
                // many letters while reports are off, which the journal
                // doesn't keep (#5949); one with words and no code is still
                // a refusal that said why.
                untaken: answer?.error
                    ? `not given by the node, which refused it as ${ActsSaid.errorShown(
                        answer.error, Options.reports)}`
                    : "not given by the node, which said nothing of why"
            };
            // Its id and address quoted with the line ends JSON leaves raw
            // escaped too, since a reader may split on any of them.
            console.warn(`Now: the answer to look ${Presented.quoted(one.id)} for`
                + ` ${Presented.quoted(told.address)} was ${words[failed]}`);
            left[one.id] = keeping({ at: Date.now(), failed: failed });
            provider.lookAnswers = left;
        };
        if (told.steer === null)
            wantAnswered(told, choice, heard, one, his);
        else
            Sessions.steer(told.address, told.steer, heard);
    }

    // The answer to a look a session raised as its want (LookWants.js), given as For You's
    // choices answer a want, through Agents' answerKept: it refuses a walk and a second answer
    // to one want, whichever row gives it, keeps it so the session's Talk shows it went, and
    // the agents daemon steers it by the session's address. It names the want the look was
    // read from (`told.asks`), never the one asked now, so the daemon refuses it once the
    // session asks something else, a gate's yes among them, and the raising the look was
    // read at where its session counts them (`told.raised`), so its second look alike in
    // every word, raised under the same id, is never answered by his answer to the first
    // (#9167's round); `heard(put, answer, reached,
    // refused)` hears it as a steer's is, one gone unheard as dropped, one the node refused
    // with its why, and one answerKept refused before it went, or whose session took nothing
    // of it first, with the shell's own, `put` saying which: true of one that went. A
    // session's refusal heard after the node's word reaches no look here: it stays held as
    // taken until its session lowers the want or raises another under its id. One to a
    // look its session raised beside what it leads with (`look.besides`) says the look's
    // title as what it was to, so its session's Talk says so (TalkAnswers.js's saidTo).
    function wantAnswered(told, choice, heard, look, his) {
        const agents = provider.source("agents");
        if (!agents) {
            heard(false, null, false);
            return;
        }
        const drawn = TalkAnswers.drawnAt(told.asks, told.raised);
        const fields = Object.assign(TalkAnswers.naming(drawn), { value: choice.value },
            bidShown(choice));
        const chose = Object.assign({ label: choice.label, typed: choice.label, answers: drawn },
            look?.besides === true ? { beside: String(look.title ?? "") } : {});
        agents.answerKept(told.address, fields, chose, (put, why, unheard, refused, held) => {
            if (refused === true)
                heard(put === true, null, true, String(why ?? ""));
            else if (held === true)
                // Kept by the daemon for a session the node couldn't tell just then, and
                // owed it: heard as one that went, and named kept so his foot says so.
                heard(true, { kept: true }, true);
            else
                heard(put, put || unheard ? null : { error: { message: String(why ?? "") } },
                    true);
        }, his);
    }

    // Why an answer the node didn't put failed: never sent, with no node
    // connected; the node gone before answering one it was sent, which may
    // be in the session's inbox all the same (Daemon.qml's gone gives
    // none); or else not given, refused or its machine out of reach, which
    // is also what an answer of no known shape is taken for, so its
    // choices come back saying so.
    function answerFailed(reached, answer) {
        if (reached === false)
            return "unsent";
        return reached === true && answer === null ? "dropped" : "untaken";
    }

    // A look as ForYou.js weighs it, blocking the session that left it
    // while that session waits on Joel (ForYou.js's lookThing). One that
    // asks nothing, To Read's, blocks none, wherever it was read from, a
    // file of the looks folder or a session's presence: its session waits
    // on something else, and a look only to be read said "blocks 1
    // session" at its side (K205V7's read at home, 2026-12-11). Nor does
    // one that takes nothing of his, no choice and no words, whatever its
    // act is called: three such, hours old, each said "blocks 1 session"
    // under their seat's row the minute that seat asked him something
    // else, and left To Look At for it (the same day, 15:03Z). What it
    // takes is what he can give it now, the choices its row offers
    // (lookOffers), so it blocks where its row says it asks and nowhere
    // else; one in its first form that words an ask and offers no choice
    // takes nothing either. One that takes a choice or his words is
    // weighed as it was, so what lifts it and lights the tray is; but
    // one a session raised as its want (LookWants.js) is his to answer
    // (`asks`) though raising it stops no session, so it stands among
    // what needs him now and the tray counts it: one with two choices
    // rang, and stood under Might Interest You counted nowhere
    // (K205V7's read at home, 2026-12-16). A file's look that takes a
    // choice rings nothing yet, and stays lifted only by its session.
    function lookThing(one) {
        const waitsOnNone = Looks.asksNothing(one)
            || LookStands.takesNothing(one, lookOffers(one));
        return Object.assign(ForYou.lookThing(one, waitsOnNone ? [] : wantingHeard),
            { asks: one.want !== undefined && !waitsOnNone });
    }

    // A look's drawer: its quest, by its title in the index, and that it's
    // to look at, its title, what it weighs while it waits, since when,
    // what clears it, how it went once it has, its session, then who it is
    // and what it points at; and why, whole.
    function lookDrawer(one) {
        const now = Date.now();
        const say = forYouSaid(now);
        const waits = one.state === "waiting";
        const target = ["pr", "page", "diff"].includes(one.kind) ? one.target : "";
        const place = one.kind === "page" ? LookPlaces.placeOf(one.target) : null;
        // Its choices and what happens if Joel does nothing, in place of a
        // weight and when it clears, which told him a score and nothing to
        // do (Joel, 2026-11-19): in its second form, where it says what
        // follows any, one fact a choice, its label and what follows it or
        // that it doesn't say (QGB4ON's layout of 2026-11-22), so none is
        // left out; else the labels together. They're said while an answer
        // is out too, so Joel still reads what he chose and what else there
        // was, though none can be pressed (lookChoices).
        const offered = lookOffers(one);
        const worded = offered.map(choice => provider.bidWorded(choice));
        const followed = LookForm.secondForm(one) && worded.some(choice => choice.follows !== "")
            ? worded.map(choice => ({ label: choice.label,
                value: choice.follows || waitingSaid("followsUnsaid", {}) }))
            : [];
        const choices = followed.length > 0 ? []
            : [fact("choices", worded.map(choice => choice.label).join(" \u00b7 "))];
        // A choice held back is named as left out, with why, rather than
        // gone without a word (docs/design.md, a figure shown or named as
        // left out), each cause counted apart so each says only what's true
        // of its own (#6562, 229 and 235): most are held for a character the
        // launcher can't vouch for, not for their words.
        const held = waits ? one.offers.filter(choice => !offered.includes(choice)) : [];
        const heldSaid = [["worded", "heldBack"], ["character", "heldUnvouched"],
            ["length", "heldLong"]].map(([cause, id]) => {
            const count = held.filter(choice => LookForm.heldFor(choice.label) === cause).length;
            return count > 0 ? waitingSaid(id, { count: count }) : "";
        }).filter(part => part !== "").join(" \u00b7 ");
        const facts = followed.concat(choices, [
            fact("heldBack", heldSaid),
            fact("ifNothing", waits ? Looks.ifNothingOf(one) || lookLapses(one, say) : ""),
            fact("since", one.since === null ? "" : say.clock(one.since)),
            fact("resolved", waits ? "" : ForYou.historySide(one, say)),
            // What it points at, short; its whole address with its id in
            // the nerdy bits, where y copies it (Y2YBTS, 2026-11-12). A
            // room's file carried by its want points at nothing here, so
            // it says what its Open opens: a copy, or only its start.
            // One naming its whole file here says that opens, and one carrying words
            // shows how they begin, so what it is reads before it's opened.
            // A place of the launcher's own is said by its steps, as its crumbs
            // are, where its link's last step said "page" of a cell's.
            fact("target", LookWants.opensSaid(one) !== "" || LookStands.opensWhole(one)
                ? waitingSaid(LookStands.opensSaid(one) || LookCopies.opensSaid(one)
                    || LookWants.opensSaid(one), {})
                : place === null ? ForYou.pointsAt(one.kind, target, say)
                    : LookPlaces.saidOf(place, placeNames)),
            fact("begins", LookWants.opensCopy(one) ? LookCopies.firstLines(one.text) : "")
        ]).filter(each => each.value !== "");
        return Object.assign(lookFrom(one, say), {
            title: one.title,
            facts: facts,
            nerd: [fact("target", target), fact("look", one.id)],
            body: one.words
        });
    }

    // Who a look is from, its drawer's eyebrow, and how that stands where
    // it isn't active, in place of a Session fact saying it again.
    function lookFrom(one, say) {
        return {
            eyebrow: ForYou.sessionSaid(lookAsker(one), lookQuest(one)?.status),
            eyebrowNames: true
        };
    }

    // Who asks, in plain words (Looks.js's askerOf), else the title of the
    // cell Talk goes to (lookCell) where that left it (Looks.leftIt), never
    // an id: "from Trunkd Disk Saturation During Compaction (INV-31016)
    // \u00b7 to look at" told Joel nothing (2026-11-19), and a session Talk
    // won't reach, or one that never asked, misleads him.
    function lookAsker(one) {
        const title = one.quest ? WaitingOnYou.titles?.[one.quest] : undefined;
        const cell = lookCell(one);
        return Looks.askerOf(one, title === undefined ? null : { title: title })
            || (Looks.leftIt(one, cell) ? cell.title ?? "" : "");
    }

    // What becomes of a look its session says nothing of: it expires at its
    // expiresAt, which the harness gives one asking nothing, else it goes
    // quiet three days after it came, as Looks.js's quieted has it.
    function lookLapses(one, say) {
        const expires = ForYou.when(one.expiresAt);
        return expires === null ? say.ifNothing
            : waitingSaid("expires", { clock: say.clock(expires) });
    }

    function lookQuest(one) {
        return one.quest ? WaitingOnYou.ownerOf(one.quest) : null;
    }

    // The names of the launcher's own acts on a look, which neither its act
    // nor a choice may pass for (LookForm.js's actOf and poses).
    readonly property var lookActNames: ["verb:on:look:open", "verb:on:look:answer",
        "verb:on:look:clear", "verb:on:waiting:go", "verb:on:waiting:explain",
        "verb:agent:talk"].map(id => Words.name(id)).concat(["agents", "quests", "spend"]
        .map(id => Words.name("verb:on:look:place", undefined, { place: Words.name(id) })))

    // The choices a look offers while it waits, but for one named as the
    // launcher's own acts are, which a look's writer could word to pass for
    // Clear It.
    function lookOffers(one) {
        return one.state === "waiting"
            ? one.offers.filter(choice => !LookForm.poses(choice.label, lookActNames)) : [];
    }

    // Those Joel can press: none while an answer given is out (Looks.js's
    // awaiting). Each is as its row says it, one that bids in the
    // launcher's own words (bidWorded).
    function lookChoices(one, now) {
        return Looks.awaiting(one, lookAnswers) ? []
            : lookOffers(one).map(choice => bidWorded(choice));
    }

    // A choice as its row says it: one whose pick bids of a post in his name on a change,
    // in the launcher's words alone, the change at its side (ForYouAsks.js's bidWorded).
    function bidWorded(choice) {
        return ForYouAsks.bidWorded(choice, Object.assign({}, Words.of("on:waiting").said ?? {}, {
            bidPost: Words.name("on:waiting:bidPost"),
            bidDecline: Words.name("on:waiting:bidDecline")
        }));
    }

    // What an answer of `choice` says with its value: the bid its row showed him, where it
    // bids, which the agents daemon holds his pick to (wants/bid.rs's picked).
    function bidShown(choice) {
        const bid = ForYouAsks.bidOf(choice);
        return bid === null || bid === false ? {} : { bid: bid };
    }

    // A look's row: its title, who asks in its note, its kind's mark, and
    // at its side what it asks, else the strongest reason it's there, or,
    // in History, how it went and when. Return opens it, or goes to a
    // terminal's session (lookOpens), and never answers: an answer is one Return only
    // once Joel has stepped into what asks (modules/keys/language.toml's
    // answer), and nothing holds a look's writer to putting the safe choice
    // first. One that waits on a pick of his is stepped into at Return
    // (pickFrom), resting on its choices with Open the row after them:
    // Return there opened what it points at time after time, answered
    // nothing, and nothing said the row leaves only at a pick (Joel,
    // 2026-12-11: "i visit this, 20 times, and it doesn't go away").
    // Its acts, stepped into with Tab as any row holding rows is
    // (QueryKeys.js's into), hold its choices first, then Open, then Talk
    // and Go To on the cell behind it (cellActs), then Clear It, an ending
    // act d does and Return never does (attachments/what-needs-me-table.md's
    // shape, Y2YBTS's ccbc1a56). Its note says who asks while it waits, and
    // why once in History, as the to-do daemon's History rows say it.
    function lookRow(one, now) {
        const say = forYouSaid(now);
        const waits = one.state === "waiting";
        // One raised as a want that asks, or names a whole file with no words or a place
        // of the launcher's, is saved for later by ss and cleared by no dd, its question
        // being its session's to close, which dd on one says; one that only shows him
        // something (`shows`) dd clears as it clears a session's ask (askEnds;
        // ForYouClears.js); and any other is the yes it was raised as, which only its
        // window answers.
        const placed = LookPlaces.goesTo(one);
        const putsOff = waits && one.want !== undefined
            && (one.asks || one.whole && one.text === "" || placed);
        const wantKnown = () => one.besides ? ForYouHolds.knownBeside(one)
            : Sessions.wantKnown(one.want.address);
        const ends = verb => !waits || one.want === undefined ? { act: null, row: {} }
            : provider.askEnds(`on:look:${one.id}`, { address: one.want.address,
                known: wantKnown(), kind: "approval", shows: one.shows === true,
                answers: putsOff, verb,
                far: ForYouAsks.livesOn(
                    provider.source("agents")?.wantOf(one.want.address) ?? null) !== "" });
        const choices = lookChoices(one, now);
        const opens = lookOpens(one);
        // answerLook refuses an answer from outside in its own words and
        // opens nothing, so a walk is left to run it and be told
        // (Reached.js's hisAlone), rather than have it offered.
        const answering = choice => ({
            verb: Words.verb("verb:on:look:answer"),
            stays: true,
            refusesWalks: true,
            run: () => provider.answerLook(one, choice)
        });
        // One raised as a want may answer it as it opens (openLook), so it runs while a walk
        // that pressed it still holds (`now`), where answerLook refuses an answer from outside;
        // the rest wait for the launcher to be gone. One that shows a place of the
        // launcher's keeps the launcher and only goes somewhere, as a door's Return does
        // (Doors.js's goesOnly), changing no row where it stands; the : line names it
        // by its own words, filled with the collection its place is in.
        const wanted = one.want !== undefined;
        const when = placed ? { stays: true, changes: false, through: true, wordsId: opens,
            fill: { place: LookPlaces.stepsOf(one.place, placeNames)[0] } }
            : { later: !wanted, now: wanted };
        // One that waits on a pick he can make now steps in (pickFrom); one that only shows
        // him something, its one choice that he saw it, is answered as it opens. Only one
        // that waits offers any (lookOffers). Its verb is its own, so the row stays an act
        // to what reads a row by its verb (Catalogue.js's kindOf): a place's mark, drawer
        // and walk aren't a look's.
        const returns = !Looks.asksNothing(one) && choices.length > 0 ? {
            verb: Words.verb("verb:on:look:pick"),
            stays: true,
            run: () => provider.pickFrom(one, row)
        } : Object.assign({
            verb: Words.verb(opens),
            run: () => provider.openLook(one)
        }, lookSeenSaid(one, opens), when);
        // A choice's drawer says what follows it, where the look says, so
        // Joel reads what his Return does before he presses it.
        const followsOf = choice => choice.follows === "" || !LookForm.secondForm(one) ? {} : {
            drawer: () => Object.assign(lookFrom(one, say), {
                title: choice.label,
                facts: [],
                body: choice.follows
            })
        };
        const inside = () => choices.map(choice => thing(Object.assign({
            key: `verb:on:look:answer:${one.id}:${choice.value}`,
            name: choice.label,
            glyph: Words.glyph("verb:on:look:answer"),
            hue: "action"
        // Its Cell comes after Open, never among the choices a pick rests on.
        }, choice.side ? { side: choice.side } : {}, answering(choice),
            followsOf(choice)))).concat(provider.withLookCell(one, [thing(
            Object.assign({
            key: `verb:on:look:open:${one.id}`,
            verb: Words.verb(opens),
            // What Joel presses, in the look's own words where it says them;
            // the verb stays the launcher's, since the foot and the : line
            // read a verb as what an act does, never a look's to choose.
            name: provider.lookOpenName(one),
            glyph: Words.glyph(opens),
            hue: "action",
            run: () => provider.openLook(one)
        // One raised as a want has no file to clear: it goes as its session lowers it,
        // or as he clears its want (clearWant). One of those that asks is saved for
        // later, as what its session asks is: its want rings still, and a row in what
        // needs him is one he can take out (putOffWant).
        // So does one with no words that names a whole file, a picture: its Open may open
        // nothing and then answers nothing (wholeEnded), and before it ended so its row
        // had no ending at all where its file never came. So does one naming a place of
        // the launcher's, which may not be here to show (placeShown).
        // Nor has one a presence says that waits on a choice or his words (LookStands.js).
        }, when))].concat(provider.cellActs(one),
            // One with a file of its own is cleared here by its name, which u takes
            // back, and settled as the launcher closes (clearedSettle).
            !waits || one.want !== undefined || !LookStands.clears(one) ? []
            : !LookStands.stood(one) ? [clearBy(ForYouAsks.lookNamed(one), one.id)]
            : [thing(Object.assign({
            key: `verb:on:look:clear:${one.id}`,
            verb: Words.verb("verb:on:look:clear"),
            name: Words.name("verb:on:look:clear"),
            glyph: Words.glyph("verb:on:look:clear"),
            hue: "action",
            stays: true,
            run: () => provider.settleLook(one, "cleared", waitingSaid("clearedHow", {}))
        }, Words.ending("verb:on:look:clear")))],
            [ends("").act].filter(act => act !== null),
            putsOff ? [putOffWant(one.want.address, `on:look:${one.id}`, wantKnown())] : []),
            Words.verb(opens)));
        const row = member(Object.assign({
            thing: true,
            key: `on:look:${one.id}`,
            forYou: { kind: "look", source: "looks" },
            name: one.title,
            glyph: Theme.glyph[ForYou.glyphOf(one.kind)],
            hue: waits ? "strong" : "muted",
            side: lookSide(one, now, say),
            note: waits ? lookAsker(one) || one.why : one.why,
            drawer: () => provider.lookDrawer(one),
            verbs: inside,
            targets: inside
        }, ends(returns.verb).row, returns));
        return row;
    }

    // His Return on a look that waits on a pick: landed on, as a row that changes
    // something is (Launcher.qml's land), then stepped into. Landed first, so that
    // Return doubled, a key bounced or pressed twice for one, does nothing on the
    // choice it comes to rest on (landedJustNow), which is the writer's first and may
    // not be the safe one. Only his own Return steps in: for a walk from outside it
    // would raise the launcher on that choice, under his next Return, so it is refused
    // and told why, as an answer is (answerLook); a walk naming its Open still opens.
    function pickFrom(one, row) {
        if (!Sprouting.fromJoel(provider.launcher ?? null)) {
            const outside = (Words.of("verb:on:look:pick").said ?? {}).outside ?? "";
            provider.launcher?.walkRefused?.(outside);
            console.info(`Now: look ${Presented.quoted(one.id)} wasn't stepped into: ${outside}`);
            return false;
        }
        provider.launcher?.land?.(row);
        provider.launcher?.enter(row);
        return true;
    }

    // The session a look came from, as For You hears it: led by the look where it raised
    // it beside its first (ledHeard), else wanting him by it.
    function lookRaisedBy(one) {
        const heard = one.besides === true ? ledHeard : wantingHeard;
        return heard.find(session => session.address === one.want?.address);
    }
    // For how many seconds a look rides out its machine's redial, or 0: one a session
    // leads with as its want does (Sessions.notReached), one raised beside a first by
    // the ask it came in (ForYouHolds.ridesBeside), which its first's answers say nothing of.
    function lookRides(one) {
        const from = lookRaisedBy(one);
        if (from === undefined)
            return 0;
        return one.besides === true ? ForYouHolds.ridesBeside(from) : Sessions.notReached(from);
    }
    // What a look's side says first of a session out of reach: for how long
    // it hasn't been reached while its want rides out its machine's redial
    // (lookRides), as its ask's own row says it, else that it is
    // out of reach; nothing of one in reach.
    function lookAway(one) {
        if (one.unreached !== true)
            return "";
        const seconds = lookRides(one);
        return seconds > 0 ? waitingSaid("notReached", { seconds })
            : waitingSaid("outOfReach", {});
    }

    // What a look's row says at its side: the answer given, while it may
    // yet take, or that it didn't go, else, while it waits, in its second
    // form "asks you" where it wants an answer, then the strongest reason it
    // waits, so those that want something read apart down the column
    // (QGB4ON's layout), and in its first form what it asks, else that
    // reason; or, in History, how it went and when. One whose session's
    // machine is out of reach says so first (lookAway), since a look that
    // leads to its session opens none then, and what he gives it waits.
    function lookSide(one, now, say) {
        const given = Looks.answering(one, lookAnswers, now);
        if (given !== "")
            return waitingSaid("answering", { choice: given });
        const failed = Looks.unanswered(one, lookAnswers, now);
        if (failed !== "")
            return waitingSaid(`unanswered:${failed}`,
                { choice: LookWants.keptOf(lookAnswers, one.id).label });
        if (one.state !== "waiting")
            return ForYou.historySide(one, say);
        const reason = ForYou.reason(lookThing(one), now, say);
        // One that opening answers only shows him something, so it never says it asks.
        const asked = LookWants.openAnswers(one) === null
            && LookForm.asksBack(one, lookOffers(one));
        const away = lookAway(one);
        const said = LookForm.secondForm(one)
            ? [away, asked ? waitingSaid("asksYou", {}) : "", reason]
            : [away, Looks.askOf(one) || reason];
        return said.filter(part => part !== "").join(" \u00b7 ");
    }

    // A look's row, kept while its file reads the same and its side says
    // the same, which is all a row reads besides: For You is asked what
    // it holds as it's stepped into and again as anything in Now changes
    // while it's held, and making every look anew each time made 2,535
    // rows in one opening of Joel's (2026-11-09). Its side is what the
    // minute and who wants Joel change, and only for some looks, so the
    // rest are kept through both. Plain, so keeping notifies nothing.
    readonly property var looksKept: keeper()

    function keptLook(one, now) {
        const text = lookTexts[one.file];
        if (one.file === "" || typeof text !== "string")
            return lookRow(one, now);
        looksWeighed.times += 1;
        return keptAlike(looksKept, one.file,
            // Kept by the session it leads to too, the one Talk was made
            // for, so Talk goes to the cell it is now rather than the one it
            // was when the row was made, the lists a beat behind included.
            [text, lookSide(one, now, forYouSaid(now)), lookAsker(one),
                lookCell(one)?.address ?? ""],
            () => lookRow(one, now));
    }

    // The to-dos Joel said were done, while their quest's file
    // still tells of them (ForYou.js's settledItems).
    readonly property var doneItems: ForYou.settledItems(WaitingOnYou.asked,
        WaitingOnYou.settled, each => WaitingOnYou.identity(each))
    // The to-dos he cleared, the folder's and those said on other
    // machines, while the to-do daemon still tells of them
    // (WaitingOnYou.cleared).
    readonly property var clearedItems: WaitingOnYou.cleared
    // Those a session on another machine says that he said done, as the
    // to-do daemon's records alone tell them (WaitingOnYou.afarDone), each
    // with where his done stands: his row stays away from the moment he
    // says it, so History is where he reads whether it reached its
    // session (DM2UB0, 2026-12-18). Nothing of it rings or is counted as
    // waiting. One the folder holds too is the folder's, as For You
    // weighs it (WaitingAfar.js's weighed): one row for one to-do.
    readonly property var farDone: {
        const folders = WaitingOnYou.asked.map(each => WaitingOnYou.identity(each));
        return WaitingOnYou.afarDone
            .filter(one => !folders.includes(WaitingOnYou.identity(one)))
            .map(one => ({ item: one, resolved: one.far.answered.at,
                stands: one.far.answered.stands }));
    }

    // A done item's row in History: its title, how it went and when at its
    // side, and its drawer as it had, with when it was resolved. Return
    // goes where it was done, while that's open. One a session on another
    // machine says leads its side with where his done stands
    // (NeedsYou.js's doneSide), as its record says.
    // Kept while the item, its side and its note read the same, as
    // History's other done rows are (doneKept).
    // One he cleared says so in place of done (`cleared`).
    function doneRow(one, cleared) {
        const each = one.item;
        const say = forYouSaid(Date.now());
        const side = NeedsYou.doneSide(one.stands, say, ForYou.historySide({
            how: cleared === true ? say.clearedHow : say.doneByYou, resolved: one.resolved,
            since: null }, say));
        const note = noteOf(each);
        return keptAlike(doneKept, `${cleared === true ? "cleared" : "done"}:${
            Cleared.named(each, WaitingOnYou.identity(each))}`,
            [JSON.stringify(each), side, note], () => madeDone(each, side, note));
    }
    function madeDone(each, side, note) {
        return member({
            thing: true,
            key: `on:waiting:done:${WaitingOnYou.identity(each)}`,
            verb: Words.verb("verb:on:waiting:go"),
            name: each.title,
            glyph: Theme.glyph.waitsOnJoel,
            hue: "muted",
            side: side,
            note: note,
            later: true,
            drawer: () => {
                const drawn = provider.drawerOf(each);
                // What it weighed, when it was due and what would clear it
                // no longer matter once it's done, so how it went stands in
                // their place, as a look's does.
                const gone = ["weight", "due", "clears", "check"]
                    .map(id => Words.name(`on:waiting:${id}`));
                const facts = drawn.facts.filter(part => !gone.includes(part.label));
                const since = facts.findIndex(part => part.label
                    === Words.name("on:waiting:since"));
                facts.splice(since + 1, 0, fact("resolved", side));
                return Object.assign(drawn, { facts: facts });
            },
            run: () => WaitingOnYou.go(each)
        });
    }

    // Every look no longer waiting and every item done, the newest first,
    // one row at the very end of For You, so what's resolved can still be
    // found (Joel, 2026-11-08: "have a history so i can see anything
    // resolved in case i want to see it later").
    // Narrowed to a `source` of Lately's, only what came from it, as the
    // desktop's row ends on its own History (VKCF3Z, 2026-11-09).
    // Its rows are kept while all they're made of is the same, the notices
    // as PastNotices.qml keeps them, the rest by identity, and the day,
    // since each says when it was done as a moment the day's turning
    // moves. Both verbs and targets ask for them at each step, and making
    // all 594 to 679 of Joel's anew took 43 to 92 ms of steps of 81 to 152
    // (2026-11-13). The notices' rows come ready from the notices daemon
    // (row.rs's notices-history) and the looks' from the to-do daemon
    // (doneLooks), each listed as served, and joined as each is ordered
    // rather than sorted again: making Joel's 470 looks done with took
    // 104 to 226 ms of a fresh shell's first step (2026-11-14). Joining
    // them with the rest is a stopgap until For You's rows are served
    // whole.
    readonly property var historyKept: keeper()
    // Each done row History holds, kept while what it's made of is the
    // same, since History is made again at any change it hears, a notice's
    // or a to-do's, and each made every done row anew: 10 to-dos' rows
    // about every 4 minutes on Joel's shell with the launcher shut
    // (RCTRF8, 2026-11-15). Made here only until the notices daemon
    // serves them, as it serves the notices' and the looks' (row.rs).
    readonly property var doneKept: keeper()
    function historyRows(from) {
        const now = Date.now();
        const served = source("notices")?.pastRows(pastOf(from)) ?? [];
        const ours = from === undefined;
        const looked = ours ? lookedRows() : null;
        return keptAlike(historyKept, from ?? "", [served, looked, cameDone,
            ours ? looks.history : null, ours ? doneItems : null, ours ? farDone : null,
            ours ? given.done : null, ours ? clearedItems : null, ours ? clearedAt : null,
            ours ? Sessions.clearedStanding : null, ours ? forYouItems : null,
            new Date(now).toDateString()], () => ours ? madeWhole(served, looked, now)
            : madeHistory(from, served, looked, now));
    }
    // The whole History, keeping only the done rows it still holds.
    function madeWhole(served, looked, now) {
        keepingBegun(doneKept);
        const made = madeHistory(undefined, served, looked, now);
        keptOnly(doneKept);
        return made;
    }
    function madeHistory(from, served, looked, now) {
        const came = from === undefined ? cameDone
            : cameDone.filter(one => one.source === from);
        const say = forYouSaid(now);
        // The looks done with that the shell holds and the to-do daemon
        // doesn't serve: one answered while its session hasn't written it
        // so (Looks.js's taken), or settled while the daemon hasn't told it
        // yet, and every one while the daemon serves none. Few, they're made
        // here and sorted with what else the shell holds, each led to its
        // cell as a served one is (Looks.js's cellFor).
        const apart = from === undefined ? lookedApart(looked) : [];
        const ours = from === undefined ? apart.map(one => ({
            at: one.resolved ?? one.since, row: () => provider.keptLook(one, now) }))
            .concat(doneItems.concat(farDone).map(one => ({ at: one.resolved,
                row: () => provider.doneRow(one) })),
                clearedItems.map(one => ({ at: one.resolved,
                    row: () => provider.doneRow(one, true) })),
                clearedRows(now),
                given.done.map(one => ({ at: one.done.at,
                    row: () => provider.givenDone(one, say) })))
            : [];
        const own = Order.sorted(ours.concat(came.map(one => ({ at: one.at,
            row: () => provider.cameDoneRow(one) }))), Order.stream(one => one.at))
            .map(one => ({ at: one.at, row: one.row() }));
        const done = list => list.map(row => ({ at: row.doneAt, row: row }));
        return Order.merged([done(looked ?? []), done(served), own],
            Order.stream(one => one.at)).map(one => one.row);
    }
    // A served look as the shell holds it, by its id, since the daemon's
    // names no file, or as the daemon read it where the shell holds none.
    function lookHeld(held) {
        return looks.history.find(each => each.id === held.id)
            ?? Object.assign({}, held, { file: "" });
    }
    // Opening a served look: as the shell opens its own, and one the shell
    // holds no file of, still waiting or gone quiet, settled by the daemon
    // by its id (FEH1HE, 2026-11-14), once it opened: a terminal whose
    // session is gone stays as it was there too.
    function openServed(one) {
        if (Looks.servedSettles(one, openLook(one)))
            lookStream.ask({ ask: "settle-look", look: one.id, state: "opened",
                how: waitingSaid("openedHow", {}) }, () => {});
    }
    // The looks done with in the shell's own split that doneLooks doesn't
    // serve, by their ids.
    function lookedApart(looked) {
        const served = new Set(looked.map(row => row.look));
        return looks.history.filter(one => !served.has(one.id));
    }
    // How many times a look's side has been worked out, which a step
    // that changed no look adds nothing to.
    readonly property var looksWeighed: ({ times: 0 })

    // The looks done with, each its History row as the to-do daemon
    // serves it ready (FEH1HE, 2026-11-14), newest done with first, held
    // over a connection of their own whether or not the launcher's open,
    // so a fresh shell's first step into History finds them made. Only
    // what the shell alone knows is its own: who a look is from, as the
    // index names its quest, and going to a terminal's session.
    ReadyRows {
        id: doneLooks
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/to-do.sock`
        place: "looks-history"
        beside: ["summary"]
        maker: provider
        drawn: provider.launcherOpen
        make: (row, key) => doneLooks.thing(row, key, provider.lookServed(row, key))
    }
    // Those rows' place, for a check to tell them and read the day they're said on.
    readonly property alias doneLookRows: doneLooks
    // One list of the served rows while their places stand, as the
    // daemon's rows() gives a new list each time.
    readonly property var lookedPage: ({ at: -1, rows: [] })
    function lookedRows() {
        if (lookedPage.at !== doneLooks.placings) {
            lookedPage.rows = doneLooks.rows();
            lookedPage.at = doneLooks.placings;
        }
        return lookedPage.rows;
    }
    // History's rows made while the launcher is shut, so a step into it
    // finds them made: on Now's turn as the shell starts (Launcher.qml's
    // warmNext), and once the to-do daemon or the notices tell a change,
    // after the turn, since the daemon's first answer may come later. A
    // served row is made only as it's listed, so a fresh shell's first
    // step still made Joel's 564 and took 137 ms, 80 of them making
    // (his journal, 2026-11-14 16:29). Open, a change waits for the step.
    onWarmingChanged: {
        if (warming)
            historyRows();
    }
    function historyAhead() {
        if (!(launcher?.open ?? false))
            Qt.callLater(provider.historyMadeAhead);
    }
    function historyMadeAhead() {
        if (!(launcher?.open ?? false))
            historyRows();
    }
    Connections {
        target: doneLooks

        function onHeard() {
            provider.historyAhead();
        }
    }
    Connections {
        target: provider.source("notices")

        function onChanged() {
            provider.historyAhead();
        }
    }
    // A served look's row, its key the one the shell's own gave it, so
    // the launcher keeps its place: Return opens it as the shell's own
    // does, the look as the shell holds it, so one gone quiet is written
    // opened, and its drawer says who it's from. Its acts hold Open, then
    // Talk, Go To and Explain It on the cell behind it (cellActs), with
    // Its Cell where the doors place it (withLookCell), as a
    // waiting look's do, so a look done with still leads to the cell that
    // sent it, as it is now; one naming no cell, by the one its session
    // goes by (Looks.js's cellNamed).
    function lookServed(row, key) {
        const held = row.held ?? {};
        // Open and Return lead where Talk does, a terminal look's Open being
        // its only way to its cell.
        const one = () => provider.lookHeld(held);
        const opens = held.kind === "terminal" ? "verb:on:waiting:go" : "verb:on:look:open";
        const inside = () => provider.withLookCell(one(), [thing({
            key: `verb:on:look:open:${held.id}`,
            verb: Words.verb(opens),
            // As its waiting row named it, so Explain It points to it by
            // what it shows (cellActs).
            name: provider.lookOpenName(one()),
            glyph: Words.glyph(opens),
            hue: "action",
            later: true,
            run: () => provider.openServed(one())
        })].concat(provider.cellActs(one())), Words.verb(opens));
        return {
            key: `on:look:${held.id}`,
            look: held.id,
            doneAt: held.doneAt ?? 0,
            forYou: row.forYou ?? { kind: "look", source: "looks" },
            verb: Words.verb(opens),
            later: true,
            run: () => provider.openServed(one()),
            verbs: inside,
            targets: inside,
            actsOnly: false,
            drawer: () => Object.assign({}, doneLooks.drawerOf(row, key),
                provider.lookFrom(one(), forYouSaid(Date.now())))
        };
    }
    // What a source gave that's done, in History as its source made it,
    // saying at its side how it went and when, "read 14:02", as every row
    // there does.
    function givenDone(one, say) {
        const side = ForYou.historySide({ how: one.done.how, resolved: one.done.at,
            since: null }, say);
        return keptAlike(doneKept, `given:${one.row.key}`, [one.row, side],
            () => Object.assign({}, one.row, { side: side, later: true }));
    }
    readonly property int resolvedCount: looks.history.length + doneItems.length + farDone.length
        + clearedItems.length + clearedCount + cameDone.length + given.done.length + pastKept()
    // How many History lists of what he cleared that the shell alone
    // keeps (clearedRows), read as the bands or what he cleared change.
    readonly property int clearedCount: {
        void forYouItems;
        void givenGone;
        return clearedRows(Date.now()).length;
    }

    // Whose notices History holds (Lately.js's pastSources), narrowed to
    // `from`, one of them, as a source's own History is.
    readonly property var pastSources: Lately.pastSources(finishedOf("slack"))
    function pastOf(from) {
        return from === undefined ? pastSources : pastSources.filter(one => one === from);
    }
    // How many notices done with History keeps of `from`, or of all it
    // holds, as the notices daemon counts them.
    function pastKept(from) {
        return Lately.pastCount(source("notices")?.pastSummary ?? null, pastOf(from));
    }
    // There with nothing resolved too, saying none, as the last of For
    // You's five menus, which never move (waitingRows). Kept while it
    // says the same, as Location's row is and for its reason: there at
    // every opening, Now wanted again made it anew each time.
    readonly property var historyRow: whileWanted("history", () => {
        const side = provider.kept(resolvedCount);
        return keptAlike(ownKept, "history", [side], () => member({
            key: "on:waiting:history",
            verb: "more",
            stays: true,
            name: Words.name("on:waiting:history"),
            glyph: Words.glyph("on:waiting:history"),
            hue: "muted",
            side: side,
            note: (Words.of("on:waiting:history").said ?? {}).note ?? "",
            empty: Words.of("on:waiting:history").empty,
            nested: true,
            thing: true,
            drawer: () => provider.historyDrawer(),
            verbs: () => provider.historyRows(),
            targets: () => provider.historyRows(),
            run: () => provider.launcher?.enter(provider.historyRow)
        }));
    })
    // History's drawer, a place's (ForYouDrawers.js's historyDrawer): how
    // many it keeps from each source, as resolvedCount counts them, For
    // You's own first, its to-dos and looks, then the mail, Slack and the
    // desktop's notices, then what other sources gave it, each named as
    // :filter's head names it, and last those naming no source, under a
    // word of their own: dropped as named nothing, the drawer said fewer
    // than its row (#7188's review, finding 5).
    function historyDrawer() {
        const came = from => cameDone.filter(one => one.source === from).length;
        const gave = {};
        for (const one of given.done) {
            const from = String(one.row.forYou?.source ?? "");
            gave[from] = (gave[from] ?? 0) + 1;
        }
        const named = Object.keys(gave).filter(from => from !== "");
        const unnamed = { name: Words.name("on:waiting:history:elsewhere"),
            count: (gave[""] ?? 0) + clearedCount };
        const kept = [
            { name: Words.name("for-you:kind:do"),
                count: doneItems.length + farDone.length + clearedItems.length },
            { name: Words.name("on:waiting:history:looks"), count: looks.history.length },
            { name: Words.name("for-you:source:mail"), count: came("mail") },
            { name: Words.name("for-you:source:slack"),
                count: came("slack") + pastKept("slack") },
            { name: Words.name("for-you:source:desktop"), count: pastKept("desktop") }
        ].concat(named.map(from => ({ name: Filter.sourceName(from, filterSaid),
            count: gave[from] })), [unnamed]);
        return ForYouDrawers.historyDrawer(Words.name("on:waiting:history"), kept,
            (Words.field.drawer ?? {}).place ?? "");
    }

    // How many History keeps, said as what it counts, "1 kept", never a
    // bare number, and "none" while it keeps nothing, as every place says
    // (docs/design.md; VKCF3Z, 2026-11-09).
    function kept(count) {
        const said = Words.of("on:waiting:history").said ?? {};
        return count === 0 ? said.none ?? "" : ForYou.filled(said.count ?? "{count}",
            { count: count });
    }

    // History narrowed to what came from one source, the last row inside
    // its row, there with nothing in it too, so the way to what's read
    // never moves (VKCF3Z, 2026-11-09). It's a way elsewhere, so a place
    // holding only it says it holds nothing above it (Showing.js's
    // saysNothing).
    function historyOf(from) {
        const count = cameDone.filter(one => one.source === from).length + pastKept(from);
        const row = member({
            key: `on:waiting:history:${from}`,
            verb: "more",
            stays: true,
            name: Words.name("on:waiting:history"),
            glyph: Words.glyph("on:waiting:history"),
            hue: "muted",
            side: provider.kept(count),
            empty: Words.of("on:waiting:history").empty,
            elsewhere: true,
            nested: true,
            verbs: () => provider.historyRows(from),
            targets: () => provider.historyRows(from),
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // Where a place named from outside leads, by the rows Joel would step
    // through from home: "notices", as Super+N with none on screen and the
    // margin's Show Them ask, is Desktop, one key to one place whatever it
    // holds (VKCF3Z, 2026-11-09), never the Notices place it once was,
    // found where it stands: in For You while a critical notice waits
    // there, else among Now's own rows (latelyInForYou). The notices stay
    // found by `/` (PastNotices.qml). "forYou",
    // as the margin's tray is pressed, is For You itself. "onScreen", as
    // Super+N with notices on screen, is those notices alone (onScreenRow),
    // passing through where Desktop stands, so - climbs to the notices'
    // own place rather than a For You that may hold nothing of them.
    // "next", as Super+N with none on screen, is the next thing that needs
    // him, opened as a letter (LetterPile.qml) inside Needs You, so its
    // path says where it's filed and - climbs to where it's listed among
    // the rest (E6N55C's brief, 2026-12-15: "For You › Needs You ›
    // Receipts Filed by Trip"). "needsYou", as Super+N on a thing
    // that opens where it came from, is Needs You inside For You, where
    // what needs him now stands since For You went under its menus.
    leadsInto: ["forYou", "notices", "onScreen", "next", "needsYou"]
    // The pile Super+N goes through and the letter it has open
    // (Notifications.qml's history).
    readonly property LetterPile letters: LetterPile {
        now: provider
    }
    function leadsTo(name) {
        // Only those it says, so the chords' places, which read the list
        // alone, never disagree with where it leads.
        if (!leadsInto.includes(name))
            return null;
        if (name === "forYou")
            return [waiting];
        // For You is listed for them, as stepping into it lists it, since
        // what Needs You holds is written as For You is listed (menuHolds)
        // and a walk only passes For You on its way.
        if (name === "next" || name === "needsYou") {
            const needs = waitingRows().find(row => row.key === needsYouKey);
            return name === "next" ? [waiting, needs, letters.place] : [waiting, needs];
        }
        const { holding } = latelyBands(Date.now());
        const desktop = keptNoticesRow("desktop", Lately.members(holding.desktop, one => one.who),
            { kind: "notice", source: "desktop" });
        const through = latelyInForYou(desktop) ? [waiting] : [];
        return through.concat(name === "onScreen" ? [onScreenRow()] : [desktop]);
    }

    // Everything that wants Joel, For You, one row however many: the pi
    // sessions that want him, each the row it is in Agents (Agents.qml's
    // made), whose Return goes to its window, what the agents have
    // waiting on him that he can do now, and what they left him to look
    // at, weighed by ForYou.js, the heaviest first, since what blocks a
    // session or is due bubbles up whatever kind it is (VKCF3Z,
    // 2026-11-08); the mark and the drawer's eyebrow say the kind. What
    // needs him now leads, one by one, and what's to look at or to try
    // and doesn't is each kind's one row after it (waitingRows). Then
    // what's for later and the history, each one row. It counts and
    // colours only what he can do now, its note names the first of
    // those, else the first for later. With
    // only later things, the row is muted and says how many. With nothing
    // waiting it's still there, muted, saying so, since Now's top never
    // changes shape (the launcher's shape, RSCH-20261028-2NK1E5, landing
    // 5). It's a place, so Return steps in, as the right arrow does, to the
    // five menus it always holds, Needs You first: the row acts the same
    // whatever waits, so Super+O and three Returns reach the pressing
    // thing, through Needs You, and each press can be foreseen (VKCF3Z,
    // 2026-10-29; a menu for each category is Joel's, 2026-12-14).
    // Not a session whose want is an action, though, which is one of its
    // own items (Holding.js's wanting). It's counted once for For You's
    // count, in ForYouHolds.qml, which its row says (Y2YBTS,
    // 2026-11-09); here it's the same rule over the same sessions, as For
    // You hears them (wantingHeard).
    // One whose want is a look stands among the looks instead (wantLooks).
    readonly property var sessions: LookWants.asking(Holding.wanting(wantingHeard))
    // The looks sessions raised as their wants, as a cloud room's session does, since no
    // launcher reads its own looks folder (LookWants.js): listed among the looks, not as
    // what those sessions ask. Those that only show him something are listed though their
    // session's machine is out of reach (Sessions.qml's shownBeyondReach), each said so, so
    // a link that drops takes no look to read from his list.
    // One of those he read while its machine was away is listed no longer (looksSeenAway).
    // A look a session raised beside what it leads with is one too, its session as led by
    // it (ForYouHolds.qml's ledBeside), the same list while none of them moved or turned
    // the count of a redial it rides, weighed by its own ask.
    readonly property var wantLooksHeard: LookWants.looks(
        wantingHeard.concat(beyondHeard, ledHeard))
    readonly property var ledKept: ({ said: null, held: [] })
    readonly property var ledHeard: toldAlike(ledKept, ForYouHolds.ledBeside, true)
    readonly property var wantLooks: LookWants.unseen(wantLooksHeard, looksSeenAway)
    readonly property var beyondKept: ({ said: null, held: [] })
    readonly property var beyondHeard: toldAlike(beyondKept, Sessions.shownBeyondReach, false)
    // The sessions wanting Joel, the same list while none of them moved
    // what For You reads (ForYou.js's toldOf), so a session working or
    // stepping, its want the same, weighs, bands and counts nothing again:
    // each move made For You's own row and every one of what's on's again,
    // and the node says one every few seconds (2026-11-10). What a row
    // does goes to the session as it is then (wantingNow). One riding a
    // redial says for how long beside what For You reads, so its row is
    // made again as it begins, at each ten seconds and as it ends.
    readonly property var wantingKept: ({ said: null, held: [] })
    readonly property var wantingHeard: toldAlike(wantingKept, Sessions.wanting, false)
    // `sessions`, or the list `kept` holds while each says what that one's said; `led`
    // where they are led by looks raised beside their firsts. Kept as a list of its own,
    // so one said anew is another list though the sessions' own list hadn't moved: a count
    // that turns while no session moves is heard by what reads it. Each says whether its
    // machine is in reach too: a look that only shows him something rides nothing, and
    // heard as it stood in reach, its "seen" went out to a machine no link reached.
    function toldAlike(kept, sessions, led) {
        const said = sessions.map(session => `${ForYou.toldOf(session)} `
            + `${led ? ForYouHolds.ridesBeside(session) : Sessions.notReached(session)} `
            + `${session.reachable !== false}`).join("\n");
        if (said !== kept.said) {
            kept.said = said;
            kept.held = sessions.slice();
        }
        return kept.held;
    }
    function wantingNow(session) {
        return Sessions.wanting.find(one => one.address === session.address) ?? session;
    }
    // Each thing a session asks him beside what it leads with that he can act on from
    // here and hasn't put off (Sessions.standingThrough), but a look (ForYouAsks.js's beside), with
    // its session: a row of its own in For You, under its session's first where that
    // stands there too. The same list while none says another thing, as wantingHeard is,
    // since the sessions move every few seconds. Read from every session that runs or is
    // parked, not from those wanting him: one whose first ask he put off, or only shows
    // him something, is in neither list and may still ask this, whether it rings or not.
    // While its machine's link is being made again it keeps its row for a minute, held
    // still and saying for how long (ForYouHolds.besideOf's seconds), as its first's does;
    // the list is said anew as that count turns, so a held For You makes its row again.
    readonly property var besideKept: ({ said: null, held: [] })
    readonly property var besideAsks: besideAlike(besideKept, ForYouHolds.besideEach)
    function besideAlike(kept, all) {
        const said = all.map(each => [each.session.address, each.session.title, each.one.known,
            each.one.since, each.one.said, each.one.whole, each.one.seconds,
            JSON.stringify(each.one.answers ?? null)].join(" ")).join("\n");
        if (said !== kept.said) {
            kept.said = said;
            kept.held = all;
        }
        return kept.held;
    }
    function besideNow(session) {
        return Sessions.running.concat(Sessions.parked)
            .find(one => one.address === session.address) ?? session;
    }
    // What the launcher's other sources give For You, each its own row
    // made as its figures change (ForYou.js's given), as Passwords gives
    // its one to-do for what its last check found: read once as each
    // changes, those to do weighed beside the rest, those done in History.
    // A thing to try a day old is done as not tried, judged at the looks'
    // hour (looksHour), so it goes within the hour and never on a minute.
    readonly property var givenWhole: ForYou.given(provider.launcher?.sources ?? [],
        looksHour * 3600000, (Words.of("on:waiting").said ?? {}).notTried)
    // Without those Joel took out with d (givenRow), which stay out of
    // For You and the tray's count while they say what they did then.
    readonly property var given: ForYouGone.without(givenWhole, givenGone)
    // What he took out, what each said by its row's key (ForYouGone.js),
    // kept through the shell's restarts and let go as a row says
    // something else.
    property var givenGone: ({})
    function givenLeaves(gone) {
        if (JSON.stringify(gone) === JSON.stringify(givenGone))
            return;
        givenGone = gone;
        givenKeep();
    }
    onGivenWholeChanged: givenLeaves(ForYouGone.standing(givenGone,
        givenWhole.waiting.map(one => one.row)))
    // Written one at a time, so no key waits on the disk, the last asked
    // for landing last, and a write that fails said once a shell (Kept.js
    // says why).
    property var givenKeeping: Kept.idle()
    property bool givenFailSaid: false
    function givenKeep() {
        const text = JSON.stringify(givenGone);
        const asked = Kept.asked(givenKeeping, text, givenGoneFile.text());
        givenKeeping = asked.state;
        if (asked.write)
            givenGoneFile.setText(text);
    }
    // A write ended, `failed` saying why where it wasn't saved.
    function givenKept(failed) {
        if (failed !== "" && !givenFailSaid) {
            givenFailSaid = true;
            console.warn(`Now: ${Kept.failedSaid("the rows taken out of For You", failed)}`);
        }
        const ended = Kept.ended(givenKeeping);
        givenKeeping = ended.state;
        if (ended.again)
            Qt.callLater(() => provider.givenKeep());
    }
    FileView {
        id: givenGoneFile
        path: Quickshell.statePath("for-you-taken-out.json")
        // Read once, below, and never behind the shell's back.
        preload: false
        blockLoading: true
        blockWrites: false
        printErrors: false
        onSaved: provider.givenKept("")
        onSaveFailed: error => provider.givenKept(FileViewError.toString(error))
        // Read before anything asks what was taken out, waiting on the
        // file this once: read behind the shell's back, every row taken
        // out stood in For You again until it landed, and one taken out
        // before then was written over what the file held.
        Component.onCompleted: provider.givenGone = ForYouGone.read(givenGoneFile.text())
        // As the shell stops, a write still going or owed is written
        // before it goes.
        Component.onDestruction: {
            if (!Kept.owedAtStop(provider.givenKeeping))
                return;
            givenGoneFile.blockWrites = true;
            givenGoneFile.setText(JSON.stringify(provider.givenGone));
        }
    }
    // A row another source gives, as For You lists it: Clear It is the
    // one ending among what d reads of it (Launcher's actionsOf), so
    // every row asking for him here goes on one key, and u puts it back
    // (Joel, 2026-12-06: rows "that are not removable"). An ending the
    // row brought of its own, as the safe word's Resume, stays an act
    // inside it and is d's no longer (unending): d on its row resumed
    // every stopped session (O3RDTN's design, 2026-12-18). A row holding
    // rows, as Passwords' to-do holds its logins, says Clear It alone,
    // so d never reaches into what it holds. When he cleared it is kept
    // for History (clearedStamp). Where the row brought an ending whose
    // word his fingers know d by there, the foot says what the clear
    // didn't do, by that ending's own word (`ends`), as "nothing
    // resumed". One whose own ending is a clear already keeps it, as a
    // start that failed drops what the agents daemon keeps of it, and
    // says it cleared as every clear does; its source keeps nothing of
    // it for History. Kept while the source's row is the same one.
    function givenRow(row) {
        return keptAlike(itemsKept, `given:${row.key}`, [row], () => {
            const said = () => typeof row.verbs === "function" ? row.verbs() ?? [] : [];
            const reads = () => typeof row.operands === "function" ? row.operands() : said();
            const own = () => row.nested === true ? [] : provider.unending(reads());
            const brought = row.nested === true ? null
                : reads().find(one => one?.act === "ending") ?? null;
            if (brought?.ends === Words.ending("verb:on:look:clear").ends)
                return Object.assign({}, row, { operands: () => reads().map(one =>
                    one?.act === "ending" ? Object.assign({}, one, { cleared: true }) : one) });
            const clear = clearIt(row.key, gone => ForYouGone.taken(gone, row),
                provider.clearedStamps(row.key));
            const not = brought === null ? undefined
                : (Words.of("on:waiting").said ?? {})[`clearedNot:${brought.ends}`];
            if (not !== undefined)
                clear.tells = not;
            const plain = Object.assign({}, row, { operands: () => own().concat([clear]) });
            delete plain.act;
            return plain;
        });
    }
    // Clear It on a row For You takes out itself, a given row or one that
    // holds rows: `taking` gives those taken out with it (ForYouGone.js),
    // and u puts back what that d took out and no more, so what an
    // earlier d took out of a kind's row stays out (ForYouGone.js's
    // heldUntaken).
    // `moved`, where given, is told once it's out (true) or back (false),
    // as one of Lately's rows changes where it stands at once: a row
    // History lists has the moment kept so (clearedStamps).
    // Its d lasts on a foot short of room, the colon giving way before it
    // (Standing.restYielding), since taking a row out is what For You's
    // rows are for beside opening them: its words say so, as the words of
    // each ending a row here brings of its own do (Words.ending).
    function clearIt(key, taking, moved) {
        const before = { said: undefined, took: undefined };
        return thing(Object.assign({
            key: `verb:on:look:clear:given:${key}`,
            verb: Words.verb("verb:on:look:clear"),
            name: Words.name("verb:on:look:clear"),
            glyph: Words.glyph("verb:on:look:clear"),
            hue: "action",
            stays: true,
            cleared: true,
            run: () => {
                before.said = provider.givenGone[key];
                const taken = taking(provider.givenGone);
                before.took = taken[key];
                provider.givenLeaves(taken);
                moved?.(true);
            },
            undo: () => {
                provider.givenLeaves(ForYouGone.heldUntaken(provider.givenGone, key,
                    before.said, before.took));
                moved?.(false);
            }
        }, Words.ending("verb:on:look:clear")));
    }
    // What the sources give, as Now reads them, counted with the rest where
    // the tray counts them too; and the looks that wait, as Now takes them
    // from the to-do daemon's stream, Joel's own acts laid over it, so the
    // tray and For You say one number and parse the looks once.
    // The want-looks answered and taken, which leave the tray's count as they leave For You's
    // (Looks.taken), though their sessions lower them later.
    Binding {
        target: ForYouHolds
        property: "wantsTaken"
        value: Object.keys(provider.lookAnswers)
            .filter(id => provider.lookAnswers[id]?.taken === true && id.startsWith("want:"))
    }
    Binding {
        target: ForYouHolds
        property: "looks"
        // Those sessions raised as their wants it reads itself (LookWants.js's asking).
        value: provider.looks.waiting.filter(one => one.want === undefined)
    }
    Binding {
        target: ForYouHolds
        property: "given"
        value: provider.given.waiting
    }
    // A session's own notices listed under its cell, which the tray counts
    // as For You does, each once (Holding.js's joined).
    Binding {
        target: ForYouHolds
        property: "joined"
        value: provider.cellNotices
    }
    // What waits on Joel now, among it a critical notice unread, which
    // waits in For You in the Lately row holding it, as the tray says
    // (ForYouHolds.qml; latelyInForYou).
    readonly property int waitsNow: ForYouHolds.count
    readonly property var criticalNotices: ForYouHolds.holds.notices
    // Those of them For You still asks him for: not the ones in a row of
    // Lately's he took out of For You (latelyOut), which its counts and
    // home's row leave out as the tray does (takenOut). The same list
    // while he took none out.
    readonly property var criticalShown: {
        const gone = givenGone;
        if (!ForYouGone.anyLately(gone))
            return criticalNotices;
        const whole = latelyCriticalWhole;
        const hidden = {};
        for (const source of Lately.SOURCES.filter(each => latelyOut(gone, whole, each))) {
            for (const name of latelyNames(whole, source))
                hidden[name] = true;
        }
        return criticalNotices.filter(
            notice => hidden[ForYouGone.noticeNamed(notice)] !== true);
    }
    // The sessions there are to reopen, Agents' own row, drawn the same as
    // there, which For You lists as a thing to do while any are left (Joel
    // said yes to For You as the one place for what wants him, 2026-11-08),
    // and the tray counts as one (ForYouHolds.qml's reopen).
    readonly property var toReopen: source("agents")?.toReopen ?? null
    // The sessions it holds, each by its id and the offer it came in
    // (ForYouGone.js's reopenNamed), which it's kept out of For You by.
    function reopenNames() {
        const boot = Sessions.restoring.boot;
        return Sessions.toReopen.map(one => ForYouGone.reopenNamed(one, boot));
    }
    // Whether he took it out of For You and it holds no session that
    // wasn't there then. Read from the sessions themselves, so it holds
    // while Agents hasn't made its row, as in a shell not yet opened.
    readonly property bool reopenOut: ForYouGone.holdsOnly(givenGone, ForYouGone.reopenKey(),
        reopenNames())
    // Sessions to Reopen as For You lists it. d on it is Clear It, which
    // takes the row out of For You and its counts until a session comes
    // that wasn't there, puts nothing off or forgotten, and u puts the
    // row back (Joel, 2026-12-06: rows "that are not removable"). Its
    // own Not Now, which puts off the last boot's alone and has no way
    // back, stays an act inside it and is d's no longer (unending;
    // O3RDTN's design, 2026-12-18). Agents lists what is left.
    function reopenRow(row) {
        return keptAlike(itemsKept, ForYouGone.reopenKey(), [row], () => Object.assign({}, row,
            { operands: () => provider.reopenOperands(row) }));
    }
    function reopenOperands(row) {
        const own = typeof row.verbs === "function" ? row.verbs() ?? [] : [];
        const key = ForYouGone.reopenKey();
        return unending(own).concat([clearIt(key,
            gone => ForYouGone.heldTaken(gone, key, provider.reopenNames()),
            provider.clearedStamps(key))]);
    }
    readonly property string first: toReopen !== null ? toReopen.name
        : sessions.length > 0
        ? `${sessions[0].title} ${Sessions.wanted(sessions[0].presence?.wants?.kind)}`
        : WaitingOnYou.foremost ? WaitingOnYou.titled(WaitingOnYou.foremost)
        : looks.waiting.length > 0 ? looks.waiting[0].title
        : given.waiting.length > 0 ? given.waiting[0].row.name
        : criticalShown.length > 0 ? String(criticalShown[0].summary ?? "") : ""
    // What's inside, made and weighed as it's stepped into, so the order
    // is the one it had then; Steady.js keeps the rows still while it's
    // open. A session wanting him blocks one, itself.
    // A session that wants Joel, its row as Agents draws it, but Return steps
    // into what it asks rather than into the session, which may have moved
    // past it (Joel, 2026-11-08: "Selecting one brings me often into a pi
    // session that is so far past what i'm being asked that i don't know if
    // it is still relevant"). Inside, Deal With It brings its window forward
    // with the prompt filled in, naming what it asked, then Talk to it,
    // Agents' own, once its run has ended blocked (asking, it has none:
    // talkTo), then Go To. One parked is woken by any of them, its window
    // showing it come back, as a key typed there would; Deal With It and
    // Talk wake it once what they say is in its inbox, which it reads as
    // it starts (Sessions.talk). One that asks a question or a yes and serves no
    // answers is the one row whose Return goes to its session: its panel stands
    // until he answers it there, so it can't have moved past it (madeWantRow).
    // Each is kept while Agents' row for it, what it asked, its title,
    // whether it's parked, its answers and its want's kind are the same,
    // the kind deciding Talk (talkTo), as Agents keeps its own row while
    // its window and how it stands are (wantsKept).
    // One of a session this machine only hears of, which its want says by the machine
    // it lives on (the daemon's wants/relayed.rs), gives only what crosses to it: the
    // choices its ask shows, and Go To, its cell and Save It for Later. No Deal With It, no words
    // of his and no Talk, each a steer the node refuses for such a session, so a press
    // spent on nothing (DM2UB0, 2026-12-18). One that offers no choice is answered in its
    // window, where the node says how to open it, whatever kind it is.
    function wantRow(made, session) {
        // What it asked, as the agents daemon weighed it for its row (Agents.qml's
        // askedOf), its whole ask cut as a line is where only its line is held back,
        // or the session by its name where the daemon serves nothing of the ask.
        // Read here from its presence as written, a line the daemon holds back on
        // every row of its own, a secret's payload or one past what it reads, was
        // drawn on this one (Y2YBTS, 2026-12-11).
        const asked = String(source("agents")?.askedOf?.(session.address) || session.title);
        const resting = Sessions.parkedAs(session.address);
        // Its answers as the agents daemon serves them (wants.rs), the one
        // it recommends first, or none; with them what the want says as the row is made
        // (TalkAnswers.asksOf), so a Return on a row made for one ask never answers the
        // session's next, said under the same id (Agents.qml's answerKept). Where it
        // lists none and takes his words, the one it would choose goes with them
        // (Letters.goesWith), so the row is made anew when that moves.
        const want = source("agents")?.wantOf(session.address) ?? null;
        const answers = (want?.answers ?? null) === null ? null
            : Object.assign({}, want.answers, { says: TalkAnswers.asksOf(want),
                goes: Letters.goesWith(want, Words.of("on:waiting:goWith").tells?.yes) });
        // What became of an answer he gave this very raising before (gaveBefore), or
        // nothing where the want says none. Nearly every want says none.
        // Where it takes an answer here, with his words refused unheard for the ask this
        // one replaced, kept beside its address (refusedBefore); and with why it is back
        // where he saved one of its for later (returnedBefore).
        const before = returnedBefore(session.address, asked, answers === null
            ? gaveBefore(want) : refusedBefore(gaveBefore(want), session.address,
                Sessions.wantKnown(session.address)));
        const put = askAnswered(session.address);
        const afar = ForYouAsks.livesOn(want);
        wantsNow[session.address] = session;
        return keptAlike(wantsKept, session.address,
            [made, asked, resting, session.title, JSON.stringify(answers),
                Sessions.wantKnown(session.address), session.presence?.wants?.kind,
                Sessions.notReached(session), before.whole, before.words,
                before.wordsCut, before.sameAsk, JSON.stringify(before.turned), put,
                before.changed.whole, before.changed.side, afar,
                ForYouClears.heldByPanel(session.presence, session.presence?.wants?.kind,
                    session.presence?.wants?.since)],
            () => madeWantRow(made, session, asked, resting, answers, undefined, before, put,
                afar));
    }
    // `before`, what an ask's row says of an answer given before (gaveBefore), saying at
    // its side why the ask of the session at `address` is back in what needs him where
    // he saved one of its for later or cleared one (Sessions.wantReturned): what it
    // asks changed, with what it asks now (`asked`), which alone brings one back
    // (WantsLeft.js). As it was for a session he put no ask of off.
    function returnedBefore(address, asked, before) {
        const why = Sessions.wantReturned(address);
        if (why === "")
            return before;
        const said = Words.of("on:waiting").said ?? {};
        const side = filledIn((why === "cleared" ? said.clearedChanged : said.laterChanged)
            ?? "", { title: asked });
        return Object.assign({}, before, { changed: { side, there: side, whole: "" } });
    }
    // Whether the node has put his answer to what the session at `address` asks in its
    // inbox, the session asking it still, or he has written to it, by Super+N's pile's
    // own test (LetterPile's answered, which is Letters.withSession over the answers
    // Agents keeps for the session), so the pile, this row and the count
    // can't part: the ask left the pile at the node's word while For You listed and
    // counted it until its session stopped asking, one more than the pile for those
    // seconds (E6N55C, 2026-12-16: "his count is one number everywhere"). A thing asked
    // beside a session's first is never read so.
    function askAnswered(address) {
        return letters.answered(address);
    }
    // The sessions whose ask he has answered so, their addresses as one line, which For
    // You's items read: a line tells its readers only as it changes, where the wants and
    // the kept answers it's read off are said again as they were at every hearing, and
    // would have For You banded again for nothing each time. The pile's stamps of the
    // answers taken are read with it, so it's read again as one is stamped and as its
    // hold ends.
    readonly property string answeredAsks: sessions.map(session => String(session.address))
        .filter(address => askAnswered(address)).join(" ")
    readonly property var answeredNow: answeredAsks === "" ? [] : answeredAsks.split(" ")
    // Whether `item` of For You's bands is among what needs him: all but a session's ask
    // he has answered (askAnswered), whose row stands, saying so, until its session
    // takes his answer.
    function needsHim(item) {
        return item.answered !== true;
    }
    readonly property var wantsKept: keeper()
    // What a session asks him beside its first (besideAsks), as a row of its own: Agents'
    // row for its session, saying that ask's line, under a key of its own (ForYouAsks.js's
    // besideKey), so the cursor and a put-off find it and never the first. Inside it is
    // Deal With It, which names that ask, Talk, Go To and Save It for Later, which puts off that
    // ask alone; and where the daemon serves answers of it, each answer first, as its
    // session's first has them (answerRow), named by that ask's own want, which the daemon
    // finds among what the session asks beside its first (wants.rs's offered) and the
    // shell holds his answer to (Agents.qml's answerKept).
    function besideRow(made, session, one) {
        const asked = String(one.said || session.title);
        const resting = Sessions.parkedAs(session.address);
        const key = ForYouAsks.besideKey(session.address, one);
        const answers = (one.answers ?? null) === null ? null
            : Object.assign({}, one.answers, { says: TalkAnswers.asksOf(one) });
        const seconds = Number(one.seconds ?? 0);
        wantsNow[session.address] = session;
        return keptAlike(besidesKept, key,
            [made, asked, resting, session.title, one.known, JSON.stringify(answers),
                one.whole, seconds, one.changedAfterPersonsWord,
                ForYouClears.heldByPanel(session.presence, one.wants, one.since)],
            () => madeWantRow(made, session, asked, resting, answers, { key, known: one.known,
                note: asked, whole: TalkAnswers.whole(one), seconds, kind: one.wants,
                since: one.since },
                gaveBefore({ changedAfterPersonsWord: one.changedAfterPersonsWord })));
    }
    readonly property var besidesKept: keeper()
    // Each session wanting Joel as For You last read it, which a kept
    // row's acts go to: Go To finds its window, its kitty and where it
    // runs from the session, which can move while its row reads the same
    // (Y2YBTS, 2026-11-10). Plain, so holding it notifies nothing.
    readonly property var wantsNow: ({})

    // `beside`, where given, is a thing asked beside the session's first (besideRow): its
    // own key, the name Save It for Later puts off, its line as the row's note, its whole
    // question, for how many seconds it rides its machine's redial, its kind and since when
    // it is asked. `before`, where
    // given and not "", is when he answered the session's first ask before, the answer
    // lost with the daemon that held it (answerRow). `afar`, where given and not "", is
    // the machine its session lives on, one this machine only hears of (wantRow).
    function madeWantRow(made, madeFrom, asked, resting, answers, beside, before, put, afar) {
        const seconds = beside ? beside.seconds : Sessions.notReached(madeFrom);
        const far = String(afar ?? "") !== "";
        // What dd weighs of the ask (askEnds): whose it is, its kind, whether it is
        // served with answers, whether its session is one only heard of here, and
        // whether it is a question a panel holds in its window (heldByPanel).
        const kind = String(beside?.kind ?? madeFrom.presence?.wants?.kind ?? "");
        const ask = { address: madeFrom.address,
            known: beside?.known ?? Sessions.wantKnown(madeFrom.address),
            kind, answers: answers !== null, far,
            panel: ForYouClears.heldByPanel(madeFrom.presence, kind,
                beside ? beside.since : madeFrom.presence?.wants?.since) };
        if (seconds > 0)
            return notReachedRow(made, madeFrom, { seconds, ask }, beside);
        if (answers !== null)
            return answerRow(made, madeFrom, asked, resting, answers, beside,
                before ?? gaveBefore(null), put === true, far);
        const key = beside?.key ?? `on:waiting:want:${madeFrom.address}`;
        const address = madeFrom.address;
        // The ask this row shows, which Save It for Later names (wantRow remakes
        // the row when it changes).
        const known = beside?.known ?? Sessions.wantKnown(address);
        const session = () => provider.wantsNow[address] ?? madeFrom;
        // One that asks a question or a yes and serves no answers is settled in its
        // session's window alone, as a guard's panel is, which takes no answer from
        // outside it: its row says so and its Return goes to that window, where it
        // stepped in and said nothing of where it's answered (VV0WMB, 2026-12-17).
        // Parked, it runs no panel, and one asked beside its session's first says no
        // kind of its own, so each keeps the row it had. One of a session this machine
        // only hears of that offers no choice is settled in its window too, whatever it
        // asks, since nothing said from here but a pick reaches it.
        const there = !beside && (asking(madeFrom) || far);
        // What dd does on it, and says where it clears nothing, by its Return's own
        // word (askEnds).
        const ends = () => provider.askEnds(key, Object.assign({}, ask,
            { verb: there ? Words.verb("verb:on:waiting:go") : Words.field.hints?.in }));
        // Raised changed after a word of his reached its session, it says so in place
        // of what its side said (changedSaid).
        const changed = before?.changed ?? changedSaid(null);
        const named = id => ({
            verb: Words.verb(`verb:on:waiting:${id}`),
            name: Words.name(`verb:on:waiting:${id}`),
            glyph: Words.glyph(`verb:on:waiting:${id}`),
            hue: "action",
            side: madeFrom.title,
            later: true
        });
        // One answered in its window alone that no window could be opened for is an ask
        // he can reach by no road: counted and journalled, its row staying as it is.
        const goes = () => {
            const went = Sessions.wakeToGo(resting, session());
            if (there && !went)
                provider.askUnreached(address);
            return went;
        };
        const inside = () => [
            // None on one answered in its window: its line, laid in the prompt
            // unsubmitted, lay under a panel that can't show it.
            there ? null : thing(Object.assign(named("deal"), {
                key: `verb:on:waiting:deal:${key}`,
                run: () => {
                    // The node wakes one parked once its words are in.
                    Sessions.steer(address, {
                        act: "fill",
                        text: readyToDeal(asked)
                    });
                    Sessions.goTo(session());
                }
            })),
            // Go To first on one answered in its window, as its Return is.
            there ? thing(Object.assign(named("go"), {
                key: `verb:on:waiting:go:${key}`,
                run: goes
            })) : null,
            // The page of the cell that asks, after dealing with it and
            // ahead of the ways to reach it (VQWU3R, 2026-12-15).
            ...provider.itsCell(address, madeFrom.title),
            far ? null : talkTo(session()),
            there ? null : thing(Object.assign(named("go"), {
                key: `verb:on:waiting:go:${key}`,
                run: goes
            })),
            putOffWant(address, key, known)
        ].filter(row => row !== null);
        // The mark and hue it wears not waiting (SessionRow.unwaited).
        const row = member(Object.assign({}, made, SessionRow.unwaited(made), {
            key: key,
            forYou: { kind: "agent", source: "sessions" },
            operands: () => provider.wantOperands(made,
                [ends().act, putOffWant(address, key, known)]),
            // Its Return is stepping in, not Agents' own act on the session.
            returns: null,
            verb: "more",
            stays: true,
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        }, ends().row, there ? {
            // One that only waits, as one ended blocked, says nothing of an answer.
            side: changed.there
                || (asking(madeFrom) ? waitingSaid("answerThere", {}) : made.side),
            verb: Words.verb("verb:on:waiting:go"),
            // The foot at rest says where its Return goes whole, "go to it",
            // as an answer that reached nobody says it; going there reads
            // nothing, an ask being ended only by its answer.
            verbSaid: (Words.of("verb:on:waiting:go").said ?? {}).there ?? "",
            stays: false,
            run: goes
        } : changed.side !== "" ? { side: changed.side } : {},
        beside ? { note: beside.note } : {}));
        return row;
    }
    // How many times his Return on an ask answered in its window alone could open no
    // window for it, an ask before him that he can reach by no road, which the hour's
    // watch counts from the line said here: by its address and how long it has stood,
    // where its presence says since when.
    property int asksUnreached: 0
    function askUnreached(address) {
        asksUnreached += 1;
        const since = Date.parse(String(wantsNow[address]?.presence?.wants?.since ?? ""));
        console.info(`Now: an ask he could reach by no road: ${Presented.quoted(address)}`
            + " is answered in its window alone, and no window could be opened for it"
            + (Number.isFinite(since)
                ? `; it has stood ${Math.round((Date.now() - since) / 1000)} s` : ""));
    }

    // What a session asks Joel while its machine's link is being made again
    // (Sessions.notReached): its row under its own key, so it keeps its
    // place and the cursor on it, saying for how long it hasn't been
    // reached. Nothing he pressed would reach it, so it is held still as
    // the launcher holds a row with nothing to do yet (Arming.js): it has
    // no run and nothing to step into, its Return keeps the launcher and
    // says why on the foot, and a walk from outside is refused with the
    // same words. Save It for Later, which is kept here, still takes it,
    // and so does dd where it clears such an ask in reach: the clearing is
    // kept at his side, its session told once its machine is back, and
    // the foot's why says both keys (DM2UB0's terms, 2026-12-18: out of
    // reach is no refusal). The row
    // with its answers is made again the moment its machine is back
    // (wantRow). One asked beside its session's first (`beside`) keeps its own key and
    // the name its Save It for Later puts off, and says its ask's line before the count, which
    // alone tells its row from its first's. `away` says for how many `seconds` it
    // hasn't been reached and what dd weighs of its `ask` (madeWantRow's).
    function notReachedRow(made, madeFrom, away, beside) {
        const key = beside?.key ?? `on:waiting:want:${madeFrom.address}`;
        const address = madeFrom.address;
        const known = away.ask.known;
        const said = Words.of("on:waiting").said ?? {};
        const ends = () => provider.askEnds(key, Object.assign({}, away.ask, { verb: "" }));
        return member(Object.assign({}, made, SessionRow.unwaited(made), {
            key: key,
            forYou: { kind: "agent", source: "sessions" },
            note: [beside?.note ?? "", filledIn(said.notReached ?? "",
                { seconds: away.seconds })].filter(part => part !== "").join(" \u00b7 "),
            operands: () => [ends().act, putOffWant(address, key, known)]
                .filter(act => act !== null),
            // Not gone, whatever Agents' row says of one out of reach: a
            // gone row's Return does nothing and says nothing.
            gone: false,
            still: true,
            stillWhy: ends().act !== null ? said.notReachedClears ?? ""
                : filledIn(said.notReachedYet ?? "", { name: madeFrom.title ?? address }),
            run: undefined,
            returns: null,
            verb: "",
            verbs: null,
            targets: null,
            stays: false
        }, ends().row));
    }

    // What d, s and y take on a session's ask (Launcher.qml's actionsOf):
    // what Agents' row for it copies, and `ends`, Clear It where dd clears
    // it (askEnds) and Save It for Later, which a row made of Agents'
    // would otherwise leave out, saying operands of its own.
    function wantOperands(made, ends) {
        return (typeof made.operands === "function" ? made.operands() : [])
            .concat(ends.filter(act => act !== null));
    }

    // What dd does on a session's ask, under its row's `key`: Clear It
    // (`act`) where it clears one (ForYouClears.js's askRefusal says
    // which), else null and what the row says in its place (`row`): which
    // refusal, and the word its Return goes by (`ask.verb`), which the
    // refusal names as the way on. One the agents daemon has named no
    // ask of yet has no name to be cleared by, so it has no ending.
    function askEnds(key, ask) {
        if (String(ask.known ?? "") === "")
            return { act: null, row: {} };
        const refused = ForYouClears.askRefusal(ask);
        return refused === "" ? { act: clearWant(ask.address, key, ask.known), row: {} }
            : { act: null, row: { unended: refused, unendedVerb: String(ask.verb ?? "") } };
    }
    // Clear It on what a session asks Joel, which d does on its row: he
    // answers nothing, it leaves For You, its counts and the bell at
    // once and stands in History, and stays out until what it asks
    // changes (Sessions.clearWant). Its session is told so once the
    // launcher closes (clearsTells), as the machine's own line: where it
    // is awake and in reach at the press the foot says as this closes,
    // else once it is back. u before then takes the clearing back, its
    // session told nothing.
    function clearWant(address, key, known) {
        const said = Words.of("on:waiting").said ?? {};
        const held = { was: undefined };
        // Cleared at Sessions and by no name kept here (clearBy's "").
        return clearBy("", key, {
            tells: Sessions.clearTellsNow(address) ? said.clearedTold : said.clearedToldBack,
            run: () => {
                held.was = Sessions.clearWant(address, known);
            },
            undo: () => Sessions.wantUncleared(address, known, held.was)
        });
    }

    // Save It for Later, on what a session asks Joel, until it asks something
    // new: it leaves For You and rings for nothing while the ask it names
    // stands or is raised again (Sessions.putOffWant), and comes back only
    // once what it asks is new, since every row that stands in what needs
    // him must be one he can take out, and stay out until the thing itself
    // changes (Joel, 2026-12-06); before, it came back after an hour if it
    // still stood. It names the ask the row showed (`known`), so one of
    // another kind asked meanwhile still needs him. It is an act inside
    // its row and s's as the row's save (ForYouLater.js's saveOf), never
    // d's: dd clears an ask or says why it can't (askEnds). It stays open,
    // as a to-do's does, as its row leaves for
    // Later. Its session is told once the launcher closes (laterTells),
    // which the foot says, and u before then brings it back untold. On an
    // ask he saved already, read as it's asked for, it is Bring It Back.
    function putOffWant(address, key, known) {
        const said = Words.of("on:waiting").said ?? {};
        if (Sessions.wantSaved(address, known))
            return bringBackWant(address, key, known);
        return thing(Object.assign({
            key: `verb:on:waiting:notNow:${key}`,
            verb: Words.verb("verb:on:waiting:notNow"),
            name: Words.name("verb:on:waiting:notNow"),
            glyph: Words.glyph("verb:on:waiting:notNow"),
            hue: "action",
            side: said.untilAnew ?? "",
            gap: true,
            stays: true,
            tells: said.savedTold,
            run: () => Sessions.putOffWant(address, known),
            undo: () => Sessions.wantBroughtBack(address, known, true)
        }, provider.endingInside(Words.ending("verb:on:waiting:notNow"))));
    }
    // Bring It Back, on an ask he saved for later: it needs him again, in
    // Needs You, as it did before he saved it, and its session is told
    // nothing more. It is the row's save, so s on the row does it, and u
    // saves it again as it was, its telling as it stood
    // (Sessions.wantSavedAgain).
    function bringBackWant(address, key, known) {
        const said = Words.of("on:waiting").said ?? {};
        const held = { was: undefined };
        return thing({
            key: `verb:on:waiting:back:${key}`,
            verb: Words.verb("verb:on:waiting:back"),
            name: Words.name("verb:on:waiting:back"),
            glyph: Words.glyph("verb:on:waiting:back"),
            command: Words.of("verb:on:waiting:back").command,
            hue: "action",
            gap: true,
            stays: true,
            saves: said.bringsBack,
            back: true,
            tells: filledIn(said.broughtBack ?? "",
                { menu: Words.name("for-you:menu:needs") }),
            undone: said.backInLater,
            run: () => {
                held.was = Sessions.wantBroughtBack(address, known, false);
            },
            undo: () => Sessions.wantSavedAgain(address, known, held.was)
        });
    }

    // A session asking Joel one question with its answers given, answered
    // where he finds it (harness #1394; VKCF3Z's ruling, 2026-11-12): a
    // place, its side saying it needs his answer and how many it offers,
    // its drawer the question and each answer. Inside, each answer is a
    // row, the recommended first and the cursor on it, whose Return
    // answers at once, since stepping in and picking a labelled answer is
    // already deliberate, and y copies its words; then, set apart, Deal
    // With It, and In Your Own Words where it takes them; then Talk, only
    // while it's parked, its ask being open otherwise (talkTo), and Go To
    // the session, which answers nothing. The session
    // says it took the answer by its want leaving, which takes the row
    // out of For You. Its answers are the agents daemon's, which takes the
    // answer too, naming the want this row was made from; the rows are still made here
    // until it serves For You's rows ready, as it does Agents'. `beside`, where given, is
    // a thing asked beside the session's first (madeWantRow's): the row stands under its
    // key, says its line, and puts off and answers that thing alone. `far` says its
    // session is one this machine only hears of (wantRow): its answers, Go To, its cell
    // and Save It for Later are all it gives, and the node's own line is what the foot says of
    // a pick another machine's node turned back, which ends on where he answers instead.
    function answerRow(made, madeFrom, asked, resting, answers, beside, before, put, far) {
        const key = beside?.key ?? `on:waiting:want:${madeFrom.address}`;
        const address = madeFrom.address;
        const known = beside?.known ?? Sessions.wantKnown(address);
        const said = Words.of("on:waiting").said ?? {};
        // His answer to this raising went with the daemon that held it, or was let go by
        // it: the row says which and to answer again, at its side and in its drawer
        // (`before`, gaveBefore's), as an unheard session's does (madeUnheardRow), since
        // the session is back and asks all the same.
        const session = () => provider.wantsNow[address] ?? madeFrom;
        // What it asks in full, read as its drawer is drawn, where the want says more than
        // its short line (wants.rs's `whole`), so its drawer says the question as it was put,
        // paragraphs and list lines kept (Joel's bar of 2026-11-24, that any surface he's in
        // answers a question in full); "" where it says no more.
        const whole = () => (beside ? beside.whole
            : TalkAnswers.whole(provider.source("agents")?.wantOf(address) ?? null));
        // Said answered only once the node has put it in the session's
        // inbox, since one it couldn't put never reached the session. It names the want this
        // row was made from (a changed one makes it anew), so the node refuses it once the
        // session asks something else (wants.rs's answer_of), as a Talk's answer is. It's kept
        // among the session's answers as a Talk's is (Agents.qml's answerKept), so its Talk
        // shows it, and a Return there right after doesn't send a second; one to a thing
        // beside the first is kept with the line this row drew (TalkAnswers.js's saidTo).
        const answer = (fields, label) => {
            const agents = provider.source("agents");
            // One nothing said of may have arrived, so the foot says so rather than nothing;
            // one refused (a second, as answerKept refuses) says why, as it never went. So
            // does one that went (`put`) and its session took nothing of before the node
            // spoke, which is heard after the node's answer, when the launcher may have
            // shut: it's told as an act's word is, at its next opening then, where said
            // outright it was lost.
            // One the daemon kept, the node refusing to hand it on just then (Agents.qml's
            // answerKept's held), says it's kept: it's owed its session, not yet heard by it.
            const answered = (put, why, unheard, refused, held) => {
                if (refused === true && put)
                    provider.launcher?.tellOnOpen([[why, ""]], true, address);
                else if (refused === true)
                    provider.launcher?.say([[why, ""]], true);
                else if (held === true)
                    provider.launcher?.say([[filledIn(said.answerKept ?? "", { label }), ""]]);
                else if (put)
                    provider.launcher?.say([[filledIn(said.answered ?? "", { label }), ""]]);
                else if (unheard === true)
                    provider.launcher?.say([[filledIn(
                        Words.of("verb:agent:talk").said?.unheardWhy ?? "",
                        { name: session().title ?? address }), ""]]);
            };
            // His answer on the row that says words of his kept beside it (refusedBefore),
            // laid in before him, lets them go, and nothing else does: no row that never
            // said them drops them (DM2UB0, 2026-12-18, d0596317).
            if (agents && before.here === true && Sprouting.fromJoel(provider.launcher ?? null))
                provider.refusedNow(address, null);
            if (agents)
                agents.answerKept(address, Object.assign(TalkAnswers.naming(answers), fields),
                    Object.assign({ label, typed: label, answers },
                        beside ? { beside: beside.note } : {}), answered,
                    Sprouting.fromJoel(provider.launcher ?? null));
        };
        const named = waitingVerb;
        const of = { title: madeFrom.title, body: () => whole() || asked, answer: answer };
        const choice = (one, at) => answerChoice(one, at, key, of);
        // Its first answer where it lists none and says the one it would choose.
        const agreed = answers.goes ? [goWith(answers.goes, key, of)] : [];
        const count = answers.choices.length;
        // His words of an answer let go, first: what became of his own act comes
        // before what the ask offers.
        const again = answers.own ? sendAgain(before, key, of) : [];
        const inside = () => again.concat(agreed, answers.choices.map(choice), far ? [] : [
            thing(Object.assign(named("deal"), {
                key: `verb:on:waiting:deal:${key}`,
                // Set apart from the answers over it, where it has any.
                gap: count + agreed.length > 0,
                later: true,
                run: () => {
                    // The node wakes one parked once its words are in.
                    Sessions.steer(address, { act: "fill", text: readyToDeal(asked) });
                    Sessions.goTo(session());
                }
            }))
        ], answers.own ? [thing(Object.assign(named("own"), {
            key: `verb:on:waiting:own:${key}`,
            ask: Words.of("verb:on:waiting:own").ask ?? "",
            chip: madeFrom.title,
            // Refused to a walk as a choice is, by the same answer.
            refusesWalks: true,
            given: words => {
                const text = words.trim();
                if (text !== "")
                    answer({ other: text }, text);
            }
        // Its Cell after the answers and Deal With It, never among them.
        }, laidBefore(before)))] : [], provider.itsCell(address, madeFrom.title),
            [far ? null : talkTo(session()), thing(Object.assign(named("go"), {
            key: `verb:on:waiting:go:${key}`,
            side: madeFrom.title,
            later: true,
            run: () => Sessions.wakeToGo(resting, session())
        })), putOffWant(address, key, known)].filter(row => row !== null));
        // dd clears none served with answers, and its row says so by the word its
        // Return goes by, stepping in (askEnds).
        const ends = provider.askEnds(key, { address, known, kind: "", answers: true, far,
            verb: Words.field.hints?.in });
        const row = member(Object.assign({}, made, SessionRow.unwaited(made), ends.row, {
            key: key,
            forYou: { kind: "agent", source: "sessions" },
            operands: () => provider.wantOperands(made, [putOffWant(address, key, known)]),
            // One listing no choice says it takes his words, never a count of none
            // (0AC8C136, 2026-12-16: "it wants a line of its own for none").
            // One he has answered, the node having put it, says so and that its session
            // is yet to take it, in place of how many answers it has (askAnswered).
            side: put ? said.answeredWaiting ?? ""
                : before.side || before.changed.side || (count === 0 ? said.answerOwn ?? ""
                : count === 1 ? said.answerOne ?? ""
                : filledIn(said.answer ?? "", { count: String(count) })),
            // Its question whole as its body where the want says more than its short line,
            // which it then doesn't say again as a fact.
            drawer: () => {
                const put = whole();
                return {
                    title: madeFrom.title,
                    body: put,
                    facts: (put === "" ? [fact("asked", asked)] : []).concat(
                        answers.choices.map(one => provider.bidWorded(one)).map(one => ({
                            label: Words.name(
                                `on:waiting:${one.recommended ? "recommended" : "choice"}`),
                            value: one.description ? `${one.label} \u00b7 ${one.description}`
                                : one.label
                        })), before.whole === "" ? []
                            : [fact("answeredBefore", before.whole)], before.turned,
                        answers.own || before.here === true ? typedFact(before) : [],
                        before.changed.whole === "" ? []
                            : [fact("changedAfter", before.changed.whole)],
                        [fact("session", madeFrom.title)])
                };
            },
            // Its Return is stepping in, not Agents' own act on the session.
            returns: null,
            verb: "more",
            stays: true,
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        }, beside ? { note: beside.note } : {}));
        return row;
    }

    // An act of what waits on him, worded as its verb is.
    function waitingVerb(id) {
        return {
            verb: Words.verb(`verb:on:waiting:${id}`),
            name: Words.name(`verb:on:waiting:${id}`),
            glyph: Words.glyph(`verb:on:waiting:${id}`),
            hue: "action"
        };
    }

    // One answer an ask offers, as a row inside that ask's row (answerRow's and
    // unheardRow's), under `key`, that row's: `of` gives the `title` of who asks,
    // `body()`, the ask as the choice's drawer says it where the choice describes
    // nothing, and `answer(fields, label)`, which answers it.
    //
    // One whose pick bids of a post in his name is named and described in the launcher's
    // words alone, the change at its side (bidWorded), and its answer says the bid it
    // showed (bidShown).
    function answerChoice(asked, at, key, of) {
        const said = Words.of("on:waiting").said ?? {};
        const one = bidWorded(asked);
        return thing(Object.assign(waitingVerb("answer"), {
            key: `verb:on:waiting:answer:${at}:${key}`,
            name: one.label,
            side: one.side || (one.recommended ? said.recommended ?? "" : ""),
            copies: one.label,
            stays: true,
            // Stepping into what a session asks was the asking, so one
            // Return answers, from the find too, rather than landing first
            // as a change does (VKCF3Z, 2026-11-12: "Return on a choice
            // answers at once").
            sure: true,
            // Its answer refuses a walk in its own words and opens nothing
            // (Agents.qml's answerKept, and unheardRow's answer), so a walk
            // is left to run it and be told, never offered it (Reached.js's
            // hisAlone).
            refusesWalks: true,
            drawer: () => ({
                title: one.label,
                body: one.description || of.body(),
                facts: [fact("answers", of.title)].concat(one.recommended
                    ? [fact("recommended", said.recommended ?? "")] : [])
            }),
            run: () => of.answer(Object.assign({ value: one.value }, bidShown(asked)), one.label)
        }));
    }

    // The row that agrees to the choice of an ask listing no answers (`goes`,
    // Letters.goesWith), first inside that ask's row as a recommended answer
    // is, under `key`, that row's: one Return on it sends his yes, the choice
    // in it as its session wrote it, as his own words (E6N55C, 2026-12-16:
    // "an ask he can only answer by leaving the card is the very thing the
    // card is for"). `of` is answerChoice's. What follows it is that choice,
    // which a letter says after its name (LetterPile.qml's rows). It's the
    // answer verb's row, as a choice's is, so its name is no verb's of its own.
    function goWith(goes, key, of) {
        const name = Words.name("on:waiting:goWith");
        return thing(Object.assign(waitingVerb("answer"), {
            key: `verb:on:waiting:goWith:${key}`,
            name,
            copies: goes.words,
            goesWith: goes.choice,
            stays: true,
            // As any answer, stepping in was the asking, and it refuses a walk
            // itself (answerChoice).
            sure: true,
            refusesWalks: true,
            drawer: () => ({
                title: name,
                body: goes.choice,
                facts: [fact("answers", of.title)]
            }),
            run: () => of.answer({ other: goes.words }, name)
        }));
    }

    // What a session asked Joel that the agents daemon keeps while that
    // session is unheard (Sessions.unheardAsks), its row made of the
    // daemon's record alone: no session stands for Agents to draw, moved,
    // ended or on a machine that stopped, and what it asked waits on him
    // all the same (his desktop, 2026-12-15: a question off his list for
    // the seven minutes its session took to move). It stands under the
    // key its session's row has, so the cursor keeps its place as the
    // session comes back, and says at its side that its session isn't
    // heard. Inside, each answer the record offers, whose Return has the
    // daemon keep it for when the session says the ask again, the foot
    // saying so; In Your Own Words where it takes them, which the line a
    // reply ends on does though it offers no answers, the daemon serving
    // it so while unheard (wants/kept.rs's own_words), and whose prompt
    // says where his words go, so typing there never reads as typing into
    // nothing; and Save It for Later.
    // It has no Deal With It, Talk or Go To, each needing a session to
    // reach. The row leaves as the daemon keeps his answer, and is kept
    // while its record reads the same.
    //
    // The daemon holds his answer in memory alone, so one it held when it
    // stopped is gone, and the ask stands again. A press that came to
    // nothing with not a word is the silent loss he won't have, so the
    // record then carries when he gave it (`answeredAt`, wants/kept.rs)
    // and the row says so at its side in place of its session's state,
    // which its drawer still says: when he answered, that it was lost
    // before its session got it, and to answer again (VV0WMB's ruling,
    // 2026-12-16). The moment is said as For You says every moment, so it
    // is kept by what that reads as, a day turning making it anew; a mark
    // that is no time is said as none (ForYou.js's when).
    //
    // One its session holds for its wake, parked or on its way back, says
    // that in place of unheard, at its side, in its drawer, on its words'
    // prompt and on the foot his answer leaves: the daemon's record says
    // `parked` only for such a one (wants/kept.rs), and hands his answer
    // to the node at once, which wakes the session. Said as unheard, the
    // row read as one to wait out, and a session parked for hours waits
    // on him alone (DM2UB0's shape, VV0WMB's ruling, 2026-12-16). Where
    // the wake can't happen the record says no `parked`, and the row is
    // as any unheard one.
    //
    // One whose session's machine is out of reach (`beyondReach`, which
    // Sessions.qml's unheardAsks marks) says that, in the words a look
    // out of reach is said by, whatever its record reads of its session:
    // no wake is coming, and nothing reaches it until its machine does.
    //
    // One the daemon let go, in place of losing it, says why it could not
    // be given in the daemon's own line (gaveBefore).
    function unheardRow(record) {
        const address = String(record.address).toUpperCase();
        const before = refusedBefore(gaveBefore(record), address, String(record.known ?? ""));
        return keptAlike(unheardKept, address,
            [JSON.stringify(record), before.whole, before.words],
            () => madeUnheardRow(record, address, before));
    }
    // What a row says of an answer he gave to the ask it shows, which never
    // reached its session: at its `side` and, `whole`, in its drawer, each ""
    // where the record marks no such answer. The daemon marks when he gave it
    // (`answeredAt`, wants/kept.rs), and where it let the answer go itself,
    // why, in one line of its own (`answerRefused`): the ask changed under his
    // answer, his yes grew old, its session ended, the node refused it. With a
    // why the row says that his answer could not be given and why; with none
    // it was lost with the daemon that held it, and to answer again. Read as
    // though he had said nothing, a press of his came to nothing with not a
    // word (VV0WMB's rulings, 2026-12-16 and 2026-12-17). A why is followed by
    // no "answer again": the row standing is the asking, and under a why such
    // as its session having ended a press comes back the same. The moment is said
    // as For You says every moment; a mark that is no time says no moment, and
    // a why with no moment is said in the drawer as at the side.
    //
    // Beside a why the daemon says his own `words` of that answer where he gave
    // it in words (`answerWords`, wants/kept/let_words.rs), as he typed them, and
    // whether they are all he typed (`answerWordsCut`): false says they are, true
    // that they are not, and nothing, as a daemon from before that mark says, that
    // it is not known (`wordsCut`, null). Words beside no why, or that say nothing,
    // are none. Beside the why the daemon says its kind, one word of its own set
    // (`answerRefusedBy`), `reworded` where what it asks changed after he answered.
    // Only a kind the daemon names as leaving what it asks as it was (keptToTheAsk)
    // says his words were typed to what it asks now (`sameAsk`): a daemon from
    // before the mark says none, and an unknown is held as changed, since a yes is
    // only ever to the same thing asked, and a kind this shell doesn't know must
    // never send for him (VV0WMB, 2026-12-17).
    //
    // One its session turned back (`turned`) bears a mark of it beside the why
    // (`turnedBack`, wants/kept/turned.rs): when the first was, how many were and
    // the session's own why of the newest. Its drawer says those after his answer
    // (`turned`, turnedFacts), read from the mark alone, so a shell begun since the
    // receipt says them as one that heard it does.
    readonly property var keptToTheAsk: ["aged", "raised", "ended", "node", "turned"]
    function gaveBefore(record) {
        const said = Words.of("on:waiting").said ?? {};
        const changed = changedSaid(record);
        const clock = (record?.answeredAt ?? null) === null ? ""
            : forYouSaid(Date.now()).clock(record.answeredAt);
        const why = typeof record?.answerRefused === "string"
            ? record.answerRefused.replace(/\s+/g, " ").trim() : "";
        if (why !== "") {
            const side = filledIn(said.answerRefused ?? "", { why });
            const typed = typeof record.answerWords === "string"
                && record.answerWords.trim() !== "" ? record.answerWords : "";
            return { side, whole: clock === "" ? side
                : filledIn(said.answerRefusedWhole ?? "", { clock, why }),
                words: typed, wordsCut: typed === "" ? null
                    : typeof record.answerWordsCut === "boolean" ? record.answerWordsCut : null,
                sameAsk: keptToTheAsk.includes(record.answerRefusedBy),
                turned: record.answerRefusedBy === "turned"
                    ? turnedFacts(record.turnedBack, said) : [], changed };
        }
        const lost = words => clock === "" ? "" : filledIn(words ?? "", { clock });
        return { side: lost(said.answerLost), whole: lost(said.answerLostWhole),
            words: "", wordsCut: null, sameAsk: false, turned: [], changed };
    }
    // The lines of an ask's drawer that say its session turned his answer back, from
    // the mark the daemon serves (gaveBefore): when, or how many times and when the
    // first was, and what its session said of it, whole and on one line, where it
    // said anything. A mark that says no time says no when, and none that is no
    // mark says nothing.
    function turnedFacts(mark, said) {
        if (typeof mark !== "object" || mark === null)
            return [];
        const clock = Number.isFinite(mark.at) ? forYouSaid(Date.now()).clock(mark.at) : "";
        const when = clock === "" ? "" : Number.isInteger(mark.times) && mark.times > 1
            ? filledIn(said.turnedTimes ?? "", { times: mark.times, clock }) : clock;
        const why = typeof mark.why === "string" ? mark.why.replace(/\s+/g, " ").trim() : "";
        return (when === "" ? [] : [fact("turnedBack", when)]).concat(
            why === "" ? [] : [fact("turnedWhy", why)]);
    }
    // What a want says of being one its session raised in place of another, saying
    // something else after a word of his reached it: a line he typed there, a pick or
    // his key (`changedAfterPersonsWord`, the agents daemon's wants.rs: when it came). He has
    // reason to think the ask done, so its row says it changed (VV0WMB's ruling,
    // 2026-12-17): at its `side`, at the side of one answered in its window alone
    // (`there`) and `whole` in its drawer, the moment said as For You says every
    // moment. Each is "" where the want says no such time, as nearly every want does.
    function changedSaid(record) {
        const said = Words.of("on:waiting").said ?? {};
        const clock = forYouSaid(Date.now()).clock;
        return { side: AskChanged.said(record, said.changedAfter, clock),
            there: AskChanged.said(record, said.changedAfterThere, clock),
            whole: AskChanged.said(record, said.changedAfterWhole, clock) };
    }
    // His words of an answer let go (gaveBefore's), on one line, as a side and a
    // drawer's line say them.
    function typedBefore(before) {
        return before.words.replace(/\s+/g, " ").trim();
    }
    // The row that sends his words of an answer let go again as they are, first
    // inside the ask they were given to (answerRow's and unheardRow's), under `key`,
    // that row's; `of` is answerChoice's. None where the ask takes no words of his,
    // where he gave none, where they are not known to be all he typed and where
    // nothing says it asks what it asked then, which no one Return sends: those are
    // laid in his own words' line (laidBefore), to send once he has read it. It's
    // the answer verb's row, as a choice's is, and as any answer it refuses a walk.
    function sendAgain(before, key, of) {
        if (before.words === "" || before.wordsCut !== false || !before.sameAsk)
            return [];
        const name = Words.name("on:waiting:sendAgain");
        return [thing(Object.assign(waitingVerb("answer"), {
            key: `verb:on:waiting:sendAgain:${key}`,
            name,
            side: typedBefore(before),
            copies: before.words,
            stays: true,
            sure: true,
            refusesWalks: true,
            drawer: () => ({
                title: name,
                body: before.words,
                facts: [fact("answers", of.title)]
            }),
            run: () => of.answer({ other: before.words }, typedBefore(before))
        }))];
    }
    // What his own words' line of an ask bears where words of his were let go: it
    // opens on them (`offered`, as Launcher.qml's ask reads it), to send or change,
    // and says at its side that they are laid in and whether they are all he typed.
    function laidBefore(before) {
        if (before.words === "")
            return {};
        const said = Words.of("on:waiting").said ?? {};
        return { offered: () => before.words,
            side: (before.here === true ? said.wordsLaidEarlier
                : before.wordsCut === false ? said.wordsLaid
                : before.wordsCut === true ? said.wordsLaidCut : said.wordsLaidMaybe) ?? "" };
    }
    // His own words typed to a session not heard that the agents daemon refused for
    // naming a want replaced, by its address in capitals (TalkSentOn.js's keptUnheard):
    // they left his field at their Return, the daemon keeps nothing of them and no
    // Talk shows them, so they were lost. Kept here, and among his drafts under a key
    // no field opens by (Drafts.qml), so a shell started again holds them still, they
    // are said on the row of the ask that replaced theirs as an answer the daemon let
    // go is (refusedBefore), and no row sends them (DM2UB0, 2026-12-18). Words refused
    // so again are kept with them, and only his answer on the row that says them lets
    // them go. Null says the drafts were read and hold none. Plain, so holding it
    // notifies nothing.
    readonly property var refusedUnheard: ({})
    function refusedKept(address) {
        const to = String(address).toUpperCase();
        const drafts = provider.launcher?.drafts ?? null;
        if (refusedUnheard[to] === undefined && drafts !== null)
            refusedUnheard[to] = TalkSentOn.keptRead(drafts.kept(TalkSentOn.keptKey(to)).text);
        return refusedUnheard[to] ?? null;
    }
    // Those words of the session at `address` are now `kept`, null letting them go, as
    // his answer on the row that says them does. Written once this turn has ended: a row
    // made inside a binding reads the drafts, and writing them there would loop it.
    function refusedKeep(address, kept) {
        const to = String(address).toUpperCase();
        if (refusedKept(to) === kept)
            return;
        refusedUnheard[to] = kept;
        Qt.callLater(() => provider.launcher?.drafts?.typed(TalkSentOn.keptKey(to),
            TalkSentOn.keptText(refusedUnheard[to] ?? null), 0));
    }
    // The same from an act of his, a refusal heard or his answer there, with For You asked
    // again where it changed them: the row that says them is one already listed, which
    // nothing else would have made anew.
    function refusedNow(address, kept) {
        if (refusedKept(address) === kept)
            return;
        refusedKeep(address, kept);
        Qt.callLater(Hearing.putOff(forYouTold));
    }
    // What the row of the ask its record names `known`, of the session at `address`,
    // says of an answer before (`before`, gaveBefore's), with those words where they
    // are kept beside it: the first ask after the one they were typed to is the one
    // that replaced it, and they are pinned to it as its row is made, so no later ask
    // says them (TalkSentOn.js's besideAsk and unheardBefore).
    function refusedBefore(before, address, known) {
        const beside = TalkSentOn.besideAsk(refusedKept(address), known);
        refusedKeep(address, beside);
        return TalkSentOn.unheardBefore(before, beside, known, {
            said: Words.of("on:waiting").said ?? {},
            clock: at => forYouSaid(Date.now()).clock(at)
        });
    }
    // The line of an ask's drawer that says his words of an answer let go, after
    // the line saying what became of it; none where he gave none.
    function typedFact(before) {
        return before.words === "" ? [] : [fact("answeredWords", typedBefore(before))];
    }
    readonly property var unheardKept: keeper()
    function madeUnheardRow(record, address, before) {
        const key = `on:waiting:want:${address}`;
        const said = Words.of("on:waiting").said ?? {};
        const title = String(record.title || address);
        const asked = String(record.said || record.asked || title);
        const known = String(record.known ?? "");
        const answers = record.answers ?? null;
        const whole = TalkAnswers.whole(record);
        const beyond = record.beyondReach === true;
        const wakes = !beyond && (record.parked === true || record.parked === false);
        const stands = (beyond ? said.outOfReach : record.parked === true ? said.sessionParked
            : wakes ? said.sessionWaking : said.sessionUnheard) ?? "";
        // The foot says what the daemon did with his answer: kept, its own
        // refusal, or that it wasn't there to hear, which keeps nothing.
        // Words of his own typed here (`typed`) that the daemon refused for
        // naming a want replaced (TalkSentOn.js's refusedBy) left his field at
        // their Return, and this road keeps no Talk of them and offers no
        // Return that sends them on: they are kept beside this address
        // (refusedNow) before the foot says so, and said on the row of the
        // ask that replaced theirs, which the foot points at where the daemon
        // serves that ask by now, and else says they wait for (VV0WMB and
        // Y2YBTS, 2026-12-18). The line he is still in is this row's, whose
        // answer names the want replaced, so laid back in it they were
        // refused again at every Return.
        const heard = (label, typed) => reply => {
            const kept = reply?.kept !== undefined;
            const why = String(reply?.error?.message ?? "");
            const keeps = (wakes ? said.answerWakes : said.answerKept) ?? "";
            if (typed !== undefined && TalkSentOn.refusedBy(reply) !== "") {
                const beside = TalkSentOn.besideAsk(TalkSentOn.keptWith(
                    provider.refusedKept(address), TalkSentOn.keptUnheard(typed, why,
                        Date.now(), known)), Sessions.wantKnown(address));
                provider.refusedNow(address, beside);
                provider.launcher?.say([[filledIn((beside.on === null
                    ? said.wordsKeptForNext : said.wordsKeptOnRow) ?? "", { why }), ""]],
                    true);
                console.info(TalkSentOn.keptSaid(address));
                return;
            }
            provider.launcher?.say([[kept ? filledIn(keeps, { label })
                : why !== "" ? why : said.answerNotKept ?? "", ""]], !kept);
        };
        // His alone, as an answer to a session that is heard is (Agents.qml's
        // answerKept): a walk is told why, and nothing is kept of it.
        const answer = (fields, label, typed) => {
            if (!Sprouting.fromJoel(provider.launcher ?? null)) {
                provider.launcher?.walkRefused?.(filledIn(
                    Words.of("verb:agent:talk").said?.answerWalked ?? "", { name: title }));
                return;
            }
            // His answer on the row that says words of his kept beside it lets them go,
            // and no other row's does (answerRow's answer says why).
            if (before.here === true)
                provider.refusedNow(address, null);
            Sessions.answerUnheard(address,
                Object.assign(TalkAnswers.naming(answers), fields), heard(label, typed));
        };
        const of = { title: title, body: () => whole || asked, answer: answer };
        const choice = (one, at) => answerChoice(one, at, key, of);
        // dd clears one that offers no answers, kept at his side until its session
        // is heard again and told, and says why it clears none that does (askEnds).
        const ends = () => provider.askEnds(key, { address, known,
            kind: String(record.wants ?? ""), answers: answers !== null, far: false,
            verb: Words.field.hints?.in });
        const inside = () => (answers?.own ? sendAgain(before, key, of) : []).concat(
            answers === null ? [] : answers.choices.map(choice),
            answers?.own ? [thing(Object.assign(waitingVerb("own"), {
                key: `verb:on:waiting:own:${key}`,
                ask: (wakes ? said.ownWordsWake : said.ownWordsKept) ?? "",
                chip: title,
                refusesWalks: true,
                given: words => {
                    const text = words.trim();
                    if (text !== "")
                        answer({ other: text }, text, text);
                }
            }, laidBefore(before)))] : [],
            [putOffWant(address, key, known)]);
        const row = member(Object.assign({
            key: key,
            name: title,
            glyph: Words.glyph("verb:on:waiting:answer"),
            hue: "muted",
            forYou: { kind: "agent", source: "sessions" },
            side: before.side || stands,
            note: asked,
            operands: () => [ends().act, putOffWant(address, key, known)]
                .filter(act => act !== null),
            drawer: () => ({
                title: title,
                body: whole,
                facts: (whole === "" ? [fact("asked", asked)] : []).concat(
                    (answers?.choices ?? []).map(one => provider.bidWorded(one)).map(one => ({
                        label: Words.name(
                            `on:waiting:${one.recommended ? "recommended" : "choice"}`),
                        value: one.description ? `${one.label} \u00b7 ${one.description}`
                            : one.label
                    })), before.whole === "" ? [] : [fact("answeredBefore", before.whole)],
                    before.turned, answers?.own || before.here === true ? typedFact(before) : [],
                    [fact("session", stands)])
            }),
            returns: null,
            verb: "more",
            stays: true,
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        }, ends().row));
        return row;
    }

    // The sessions whose node says they stand not presenting and that
    // matter (NotPresenting.js): each a thing to do, his to go and see,
    // blocking every session that waits on it, so it lies as a letter and
    // the tray lights for it with nothing looked for (KP0L6A's ruling,
    // 2026-12-16, after a lead stood 32 minutes unseen). The same list
    // while it says the same, since the sessions move every few seconds
    // and For You bands its items only as they change. Each says its
    // session's title as it stood when listed, so what's made of one
    // reads no session.
    readonly property var stoodKept: ({ said: null, held: [] })
    readonly property var stoodWhole: {
        const all = NotPresenting.stood(Sessions.running.concat(Sessions.parked));
        const said = NotPresenting.said(all);
        if (said !== stoodKept.said) {
            stoodKept.said = said;
            stoodKept.held = all;
        }
        return stoodKept.held;
    }
    // Without those he put off before a save went to Later (laterSave),
    // which stay out while they have stood since the same moment: one that
    // presents and then stands again is back, as every row he takes out
    // stays out until the thing itself changes (Joel, 2026-12-06). Kept
    // with the rows he took out of For You, by its row's key and since when.
    readonly property var stood: stoodWhole.filter(one =>
        !ForYouGone.isGone(givenGone, NotPresenting.kept(one)))
    Binding {
        target: ForYouHolds
        property: "stands"
        value: provider.stood.length
    }
    // The session one of them is, as it stands now, running or parked, or
    // null once the node lists it no more.
    function standsCell(one) {
        return Sessions.running.concat(Sessions.parked)
            .find(session => String(session.address ?? "").toUpperCase() === one.address) ?? null;
    }
    // One as ForYou.js weighs it: a thing to do he can do now, waiting
    // since it stood, and blocking each session that waits on it.
    function standsThing(one) {
        return { kind: "todo", ready: true, blocks: one.blocks, since: one.since };
    }
    // Goes to its session as a cell's Go To does, which shows its own
    // terminal and so what its program waits at; one the node lists no
    // more is said gone, never a press that does nothing (Joel,
    // 2026-11-15). What Go To itself can't open, Agents says.
    function standsGo(one) {
        const session = standsCell(one);
        if (session === null) {
            console.warn(`Now: no session held for ${one.address}, which stood not presenting,`
                + ` to go to, heard by: ${heardGone(false)}`);
            return;
        }
        Sessions.wakeToGo(Sessions.parkedAs(session.address), session);
    }
    // Its row in For You, a thing to do's: what he's to do, how many sessions
    // it blocks at its side, or how long ago it stood where it blocks
    // none, and how long it has waited in its note where its side doesn't
    // say. Kept while it reads the same. Inside are Go To, the door to its
    // cell's page, Save It for Later and Clear It; no Talk and no Deal With It,
    // since words said to a session that isn't answering wait unread, and no
    // Mark It Done, since it leaves by itself the moment its session presents.
    function standsRow(one, weighed) {
        const side = ForYou.reason(standsThing(one), weighed, forYouSaid(weighed));
        const note = one.blocks === 0 ? ""
            : waitingSaid("waitedFor", { span: Ago.span(one.since, weighed) });
        return keptAlike(itemsKept, one.key, [one, side, note],
            () => madeStandsRow(one, side, note));
    }
    function madeStandsRow(one, side, note) {
        const words = Words.of("on:waiting:stands");
        const go = thing({
            // Under Go To's own word, which a letter's Return finds as its
            // way in (Letters.js's wayOf).
            key: `verb:on:waiting:go:${one.key}`,
            verb: Words.verb("verb:on:waiting:go"),
            name: Words.name("verb:on:waiting:go"),
            glyph: Words.glyph("verb:on:waiting:go"),
            hue: "action",
            side: one.title,
            later: true,
            run: () => provider.standsGo(one)
        });
        // What s does on the row: it is saved for later by its name
        // (laterSave), and u brings it back. d clears it, by its name too.
        const save = laterSave(NotPresenting.named(one));
        const putOff = thing(Object.assign({
            key: `verb:on:waiting:notNow:${one.key}`,
            verb: Words.verb("verb:on:waiting:notNow"),
            name: Words.name("verb:on:waiting:notNow"),
            glyph: Words.glyph("verb:on:waiting:notNow"),
            hue: "action",
            side: words.said?.untilAnew ?? "",
            gap: true,
            stays: true,
            run: save.run,
            undo: save.undo
        }, provider.endingInside(Words.ending("verb:on:waiting:notNow"))));
        const clear = clearBy(NotPresenting.named(one), one.key);
        const inside = () => [go].concat(provider.itsCell(one.address, one.title),
            [putOff, clear]);
        const row = member({
            thing: true,
            key: one.key,
            // A thing to do that a session left him, as :filter reads it,
            // and since when it has stood, which one put off stays out by.
            forYou: { kind: "do", source: "sessions", says: NotPresenting.says(one) },
            verb: "more",
            stays: true,
            name: words.name,
            glyph: Theme.glyph.waitsOnJoel,
            hue: "strong",
            side: side,
            note: note,
            drawer: () => provider.standsDrawer(one),
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }
    // Its drawer, a thing to do's: whose it is, what it is, then what it
    // weighs and why, since when it has stood, who waits on it by name,
    // where it runs and its address, and its node's own line of what it
    // stands on, the working a step away; then what to press and why.
    // Those waiting are named as the node named the first of them, by
    // title where a session here goes by that address, and how many more
    // there are is said after them.
    function standsDrawer(one) {
        const now = Date.now();
        const say = forYouSaid(now);
        const words = Words.of("on:waiting:stands");
        const session = standsCell(one);
        const held = Sessions.running.concat(Sessions.parked);
        const titled = address => held.find(each =>
            String(each.address ?? "").toUpperCase() === address)?.title || address;
        const names = one.first.map(titled).join(", ");
        const more = one.blocks - one.first.length;
        const waiters = names === "" || more <= 0 ? names
            : filledIn(words.said?.andMore ?? "", { names: names, count: more });
        const toDo = NotPresenting.toDo(one, words);
        const identifier = (id, value) => Object.assign(fact(id, value), { identifies: true });
        return {
            eyebrow: waitingSaid("from", { from: one.title, kind: say.todo }),
            eyebrowNames: true,
            title: toDo.title,
            facts: [
                fact("weight", ForYou.weightSaid(standsThing(one), now, say)),
                fact("since", say.clock(one.since)),
                fact("waiters", waiters),
                fact("machine", session?.machine ?? ""),
                identifier("address", one.address),
                // A sentence of the node's, so it's set in Words, under its name.
                Object.assign(identifier("node-says", one.of), { words: true })
            ].filter(each => each.value !== ""),
            body: toDo.steps.map((step, at) => `${at + 1}. ${step}`)
                .concat(toDo.why === "" ? [] : ["", toDo.why]).join("\n").trim()
        };
    }

    // An answer of his that was let go with no ask left to bear it, as the agents
    // daemon serves it beside the wants (Agents.qml's answersUngiven): until this
    // nothing showed him one, and what he had answered was gone with no word of
    // it (VV0WMB's ruling, 2026-12-17). Each is a row to read under To Read: whose
    // it was, what he was asked, and at its side what he answered, or when where
    // the daemon holds his answer no more, and that it reached nobody; its drawer
    // says the ask whole, his answer, when, why and when it was let go. It asks
    // nothing of him, so it is in no count, lies as no letter and rings no bell
    // (ForYou.js's NEVER_LIFTED; forYouItems), and it leaves by his d alone,
    // since it holds his typed words (O3RDTN's design, 2026-12-18): cleared, it
    // is cleared at his side by its key (clearBy), so the row goes at once and
    // stands in History, its drawer still saying what he answered, and u takes
    // that back whole. The daemon is never asked to drop one, so nothing here
    // lets his words go. Return goes to its session, while that still runs with
    // a window or is parked, and clears nothing; where it has ended the foot
    // says so and that d clears this. Only his own d clears one: a walk from
    // outside is told why not. Inside are Go To and Clear It. His own words
    // stand on the row and in its drawer and nowhere else: no foot, refusal or
    // journal line says them. Kept while it reads the same.
    readonly property var ungivenSaid: Words.of("on:waiting:ungiven").said ?? {}
    readonly property var ungiven: provider.source("agents")?.answersUngiven ?? []
    readonly property var ungivenKept: keeper()
    // The shell's own count of them since it began (AnswersUngiven.js's counting),
    // journalled as either moves. A plain object never reassigned, so counting a
    // row as it's made notifies nothing.
    readonly property var ungivenCount: ({ now: AnswersUngiven.counting() })
    function ungivenCounted(next) {
        if (next === ungivenCount.now)
            return;
        ungivenCount.now = next;
        console.info("launcher: answers of his that reached nobody, shown as a row:"
            + ` ${next.shown}; cleared by him: ${next.cleared}`);
    }
    function ungivenRow(record, now) {
        const one = AnswersUngiven.told(record);
        const side = AnswersUngiven.sideOf(one, ungivenSaid, forYouSaid(now).clock);
        ungivenCounted(AnswersUngiven.shownTo(ungivenCount.now, [one.key]));
        return keptAlike(ungivenKept, one.key, [JSON.stringify(record), side],
            () => madeUngivenRow(one, side));
    }
    // Its session as it stands now, where Go To can open its window: running
    // with one, or parked and woken into one, as a look's Go To is offered
    // (cellActs); null for one gone, or with nothing to open.
    function ungivenCell(address) {
        const agents = provider.source("agents");
        const cell = Sessions.running.concat(Sessions.parked)
            .find(session => String(session.address ?? "").toUpperCase() === address) ?? null;
        return cell !== null && agents
            && (agents.windowedOf(cell) || !!Sessions.parkedAs(cell.address)) ? cell : null;
    }
    function madeUngivenRow(one, side) {
        const key = `on:ungiven:${one.key}`;
        // It refuses a walk in its own words (Reached.js's hisAlone).
        const clear = clearBy(one.key, key, { refusesWalks: true,
            run: () => provider.clearUngiven(one, true),
            undo: () => provider.clearUngiven(one, false) });
        const go = cell => thing({
            // Under Go To's own word, so the : line names it as a want's is.
            key: `verb:on:waiting:go:${key}`,
            verb: Words.verb("verb:on:waiting:go"),
            name: Words.name("verb:on:waiting:go"),
            glyph: Words.glyph("verb:on:waiting:go"),
            hue: "action",
            side: cell.title,
            later: true,
            run: () => Sessions.wakeToGo(Sessions.parkedAs(cell.address), cell)
        });
        // Read as it's stepped into, so Go To is there only while its session is.
        const inside = () => [provider.ungivenCell(one.address)]
            .filter(cell => cell !== null).map(go).concat([clear]);
        return member({
            thing: true,
            key: key,
            // Only to read, a session's, as :filter reads it.
            forYou: { kind: "read", source: "sessions" },
            // Return goes to its session, which the foot says whole.
            verb: Words.verb("verb:on:waiting:go"),
            verbSaid: ungivenSaid.goes ?? "",
            later: true,
            run: () => provider.ungivenGo(one),
            name: one.name,
            glyph: Words.glyph("on:waiting:ungiven"),
            hue: "muted",
            side: side,
            note: one.asked,
            drawer: () => provider.ungivenDrawer(one),
            verbs: inside,
            targets: inside
        });
    }
    // His Return on one: to its session, as its Go To goes; where that
    // has ended or has nothing to open, the foot says so and which key
    // clears the row, never a press that does nothing.
    function ungivenGo(one) {
        const cell = ungivenCell(one.address);
        if (cell === null) {
            provider.launcher?.say([[String(ungivenSaid.ended ?? ""), ""]], true);
            return;
        }
        Sessions.wakeToGo(Sessions.parkedAs(cell.address), cell);
    }
    function ungivenDrawer(one) {
        const facts = AnswersUngiven.factsOf(one, ungivenSaid, forYouSaid(Date.now()).clock);
        return {
            eyebrow: waitingSaid("from", { from: one.name,
                kind: AnswersUngiven.kindOf(one, ungivenSaid) }),
            eyebrowNames: true,
            title: one.asked || one.name,
            facts: facts.map(each => fact(each.id, each.value)),
            body: one.whole === one.asked ? "" : one.whole
        };
    }
    // His d on one (`out`), or his u after it: cleared at his side by its key,
    // or cleared no longer, and counted. Only his own key clears one: a walk from
    // outside is told why not, in words a session reads, and nothing is cleared.
    function clearUngiven(one, out) {
        const launcher = provider.launcher ?? null;
        if (out && !Sprouting.fromJoel(launcher)) {
            launcher?.walkRefused?.(String(ungivenSaid.outside ?? ""));
            console.info("launcher: an answer that reached nobody wasn't cleared: "
                + `${Presented.quoted(one.key)} was asked from outside, and only the `
                + "person's own dd on its row clears one");
            return;
        }
        if ((clearedAt[one.key] !== undefined) === out)
            return;
        clearedNamed(one.key, out);
        ungivenCounted(AnswersUngiven.clearedBy(ungivenCount.now, out ? 1 : -1));
    }

    // Everything For You weighs, each as ForYou.js bands it, { kind, thing,
    // make }, `make(now)` giving its row as it's stepped into, and `is`
    // naming it among what a row holds (heldIn): the sessions
    // to reopen, while any are; the sessions wanting Joel, each blocking
    // one, itself; what he can do now; the sessions standing not
    // presenting that others wait on; what he's to look at; what the
    // launcher's sources give, by the kind its row says, a to-do where it
    // says none; and each notice unread that names the session which raised
    // it, its row Desktop's, so it stands under that session (What Needs
    // Me, 42P0R4, 2026-11-19), weighed by how long it's waited
    // (cellNotices). A session's row is Agents',
    // so without Agents there is none, and none is counted. Each `cell`
    // finds the session behind it, or null, a notice's by what it's handed
    // (behind), read only as its rows are made
    // (cellRows) and its headings heard (cellsTold), since the sessions
    // move far oftener than the items and the bands are kept while the
    // items are the same.
    readonly property var forYouItems: (toReopen === null ? [] : [{
            // Each session to reopen waits on him until he does, so the row
            // blocks as many as there are, and he can do it now: after a
            // boot it's the first thing to do.
            kind: "do",
            is: ForYouGone.reopenItem(),
            thing: { kind: "todo", ready: true, blocks: Sessions.toReopen.length },
            cell: () => null,
            make: () => provider.reopenRow(provider.toReopen)
        }]).concat((provider.source("agents") ? sessions : [])
        .map(session => ({
            // Gathered in Agents once two ask (ForYou.js).
            kind: "agent",
            // Its row brings its own save for later (putOffWant).
            saved: true,
            // Its session and the ask itself (heldIn); which is the same
            // ask once he took Agents out is ForYouAsks.js's to say.
            is: ForYouAsks.wantNamed(session.address, session.presence?.wants?.kind,
                session.presence?.wants?.since),
            // Weighed from when it was first asked, where it says so, as
            // each ask below is (ForYouAsks.js's waitedSince).
            thing: { kind: "todo", blocks: 1, since: ForYouAsks.waitedSince(
                session.presence?.wants?.kind, session.presence?.wants) },
            // He has answered it and the node has put his answer, so it's counted among
            // what needs him no more, its row standing until its session takes it.
            answered: answeredNow.includes(String(session.address)),
            cell: () => session,
            make: () => {
                const agents = provider.source("agents");
                const now = provider.wantingNow(session);
                const row = agents ? agents.made(now) : null;
                return row ? provider.wantRow(row, now) : null;
            }
        })).concat((provider.source("agents") ? besideAsks : []).map(each => ({
            // What its session asks beside its first, a row as that one is, and the
            // kind of ask it is, which home's line says where it leads (homeItems).
            kind: "agent",
            saved: true,
            wants: each.one.wants,
            is: ForYouAsks.wantNamed(each.session.address, each.one.wants, each.one.since),
            thing: { kind: "todo", blocks: 1,
                since: ForYouAsks.waitedSince(each.one.wants, each.one) },
            cell: () => each.session,
            make: () => {
                const agents = provider.source("agents");
                const now = provider.besideNow(each.session);
                const row = agents ? agents.made(now) : null;
                return row ? provider.besideRow(row, now, each.one) : null;
            }
        })), ForYouHolds.unheardAsks.map(record => ({
            // What a session asked that the daemon keeps while it is unheard,
            // counted and weighed as any session's ask is.
            kind: "agent",
            wants: record.wants,
            is: ForYouAsks.wantNamed(record.address, record.wants, record.since),
            thing: { kind: "todo", blocks: 1,
                since: ForYouAsks.waitedSince(record.wants, record) },
            // No session is heard behind it, so what reads an ask's session
            // reads its record instead (LetterPile.qml's wantOf).
            cell: () => null,
            unheard: record,
            make: () => provider.unheardRow(record)
        })), WaitingOnYou.now.map(each => ({
            kind: "do",
            // Named with what it says, as each look and notice below: one
            // he took out with its row is back once that changes
            // (ForYouAsks.js's named).
            is: provider.itemNamed(each),
            // Home's Now row names it by its title where it leads.
            toDo: each,
            // Its row brings its own save, the to-do daemon's (itemRow).
            saved: true,
            thing: provider.itemThing(each),
            cell: () => WaitingOnYou.session(each),
            make: now => provider.item(each, now)
        })), stood.map(one => ({
            // A session standing not presenting, his to go and see: named by
            // its session and since when, so one that stands anew is another.
            kind: "do",
            is: NotPresenting.named(one),
            // As home's Now row and its letter say it (LetterPile.qml's saysOf).
            toDo: NotPresenting.toDo(one, Words.of("on:waiting:stands")),
            thing: provider.standsThing(one),
            // Its session as it stands now, or null once the node lists it no more.
            cell: () => provider.standsCell(one),
            make: now => provider.standsRow(one, now)
        })), looks.waiting.map(one => ({
            kind: "look",
            is: ForYouAsks.lookNamed(one),
            // Its id, so a link finds where it stands (lookPlace).
            look: one.id,
            thing: provider.lookThing(one),
            cell: () => provider.lookCell(one),
            // Read here so an answer given relists it, saying so.
            answered: LookWants.keptOf(provider.lookAnswers, one.id) ?? null,
            make: now => provider.keptLook(one, now)
        })), looks.reading.map(one => ({
            // A look that asks nothing, To Read's, its row a look's as any.
            kind: "read",
            is: ForYouAsks.lookNamed(one),
            look: one.id,
            thing: provider.lookThing(one),
            cell: () => provider.lookCell(one),
            answered: null,
            make: now => provider.keptLook(one, now)
        })), ungiven.map(record => ({
            // An answer of his that reached nobody, only to read: never lifted,
            // in no count, and behind no cell's heading, as a look is none.
            kind: "read",
            is: record.key,
            thing: { kind: "look", since: record.letGoAt ?? null },
            cell: () => null,
            answered: null,
            make: now => provider.ungivenRow(record, now)
        })), given.waiting.map(one => ({
            kind: one.row.forYou?.kind ?? "do",
            is: `given:${one.row.key}`,
            thing: one.thing,
            cell: () => null,
            make: () => provider.givenRow(one.row)
        })), cellNotices.map(notice => ({
            kind: "notice",
            is: ForYouAsks.noticeNamed(notice),
            thing: Cells.noticeThing(notice),
            cell: raised => raised(notice),
            make: () => noticeRow(notice)
        }))))
    // A session's own notice's row, Desktop's own (PastNotices.qml), saying
    // it's to do from the desktop, as :filter reads every row's (ForYouFilter.js),
    // kept while the daemon's row is the same one. d on it is Clear It here: the
    // notice is read as cleared, so History says he cleared it, and its row leaves
    // at once by its name (clearedNamed); u puts it back unread. Where the daemon's
    // row brings an ending of its own, as one still open does, which reads it and
    // lets it go as the launcher closes, the clear does that too and is d's in its
    // place; one no longer open brings none and is cleared all the same.
    function noticeRow(notice) {
        const row = provider.source("notices")?.desktopRows([notice.id])[0] ?? null;
        return row === null ? null : keptAlike(itemsKept, `on:notice:${notice.id}`, [row],
            () => Object.assign({}, row, { forYou: { kind: "do", source: "desktop" },
                operands: () => provider.noticeClears(notice, row) }));
    }
    function noticeClears(notice, row) {
        const name = ForYouAsks.noticeNamed(notice);
        const own = typeof row.operands === "function" ? row.operands() : [];
        const ending = own.find(one => one?.act === "ending") ?? null;
        return [clearBy(name, `notice:${notice.id}`, {
            run: () => {
                Notices.mark(notice.id, true, "cleared");
                ending?.run();
                provider.clearedNamed(name, true);
            },
            undo: () => {
                ending?.undo();
                Notices.mark(notice.id, false);
                provider.clearedNamed(name, false);
            }
        })].concat(own.filter(one => one !== ending));
    }
    // How many each band holds, as they stand now (ForYou.js's banded):
    // what needs Joel now, the looks and things to try that block a session
    // among them; those only their deadline lifts; then what To Look At and
    // To Try hold. For You's row says them as a run, "1 to do \u00b7 44 to
    // look at \u00b7 2 to try", one a deadline lifts among those to look at
    // or to try, and home's Now row says the last two of while nothing needs
    // Joel now (VKCF3Z, 3a92c450).
    // Being bound, they're banded as the items change, and again as time
    // alone lifts one, a deadline coming within the day (liftedAt), so the
    // counts say it then; For You's rows are banded again as it's stepped
    // into a minute on too, for their order.
    readonly property var forYouBands: {
        const from = Hearing.reading();
        const bands = bandsAt(Math.max(liftedAt, Date.now()));
        Hearing.read(() => "Now's banding after", from);
        return bands;
    }

    // When time alone last lifted a row into what needs Joel now, and when it
    // next will (ForYou.js's liftsAt), with one timer set for then rather
    // than a wake each minute: banded only as its items changed, a look due
    // tomorrow stayed in To Look At, and For You's count left it out, past
    // the hour it was due within the day (2026-11-14). A timer runs no more
    // than a day at once, then sets itself again.
    property real liftedAt: 0
    readonly property var liftsAt: ForYou.liftsAt(forYouItems, Math.max(liftedAt, Date.now()))
    onLiftsAtChanged: armLift()
    function armLift() {
        if (liftsAt === null) {
            lift.stop();
            return;
        }
        lift.interval = Math.min(86400000, Math.max(0, liftsAt - Date.now()));
        lift.restart();
    }
    Timer {
        id: lift

        onTriggered: {
            provider.liftedAt = Date.now();
            provider.armLift();
        }
    }

    // For You's items banded, once for each change of them and each
    // minute: its count, its rows and its filter each banded them afresh,
    // three to five times for each act in it and each step into it, as
    // many milliseconds each as it holds items (2026-11-10). The agents
    // daemon takes the banding over once it serves them banded, with the
    // time each changes (KP0L6A, 2026-11-14).
    // A read at another minute than this one, as a case reading home later
    // makes, is banded apart, so it never puts the live bands out of the
    // kept (#7014's review, F4).
    function bandsAt(now) {
        return bandsShown(bandsWhole(now));
    }
    function bandsWhole(now) {
        const items = forYouItems;
        const minute = Math.floor(now / 60000);
        if (minute !== Math.floor(Math.max(liftedAt, Date.now()) / 60000)) {
            return ForYou.banded(items, now);
        }
        // Made again as a lift comes too: one that came in the minute they
        // were made in found the same items in the same minute, and the look
        // it was for stayed unlifted until something else moved.
        if (bandsKept.items !== items || bandsKept.minute !== minute
                || bandsKept.lifted !== liftedAt) {
            bandsKept.items = items;
            bandsKept.minute = minute;
            bandsKept.lifted = liftedAt;
            bandsKept.bands = ForYou.banded(items, now);
            bandsKept.times += 1;
        }
        return bandsKept.bands;
    }
    readonly property var bandsKept: ({
            items: null,
            minute: -1,
            lifted: 0,
            bands: null,
            times: 0
        })
    // The bands without what the rows Joel took out hold (ForYouGone.js's
    // shown), so For You lists no such row, and its counts, home's Now row
    // and the tray leave out what it holds, as a count he can't clear is
    // the same demand as a row he can't remove (Y2YBTS, 2026-12-06). The
    // same bands while he took none out, nothing asked of what each holds.
    function bandsShown(bands) {
        const gone = givenGone;
        // What he cleared by its name is left out as what he saved is.
        const later = Object.keys(laterSaved).concat(Object.keys(clearedAt));
        if (!ForYouGone.anyHeld(gone) && later.length === 0)
            return bands;
        // The same bands while they and what's left out are the same: with
        // Agents out this reads the session behind every item, so every
        // session's move asks it again, and one that changes neither must
        // reach nothing that reads the bands, as with nothing out. What he
        // saved for later by its name is left out with them (laterSaved).
        const hidden = ForYouGone.anyHeld(gone)
            ? ForYouGone.hiddenBy(gone, heldIn(bands, gone)) : {};
        for (const name of later)
            hidden[name] = true;
        const said = Object.keys(hidden).sort().join("\u241f");
        if (shownKept.bands !== bands || shownKept.said !== said) {
            shownKept.bands = bands;
            shownKept.said = said;
            shownKept.shown = ForYouGone.shown(bands, hidden);
        }
        return shownKept.shown;
    }
    readonly property var shownKept: ({ bands: null, said: "", shown: null })
    // The names of what each row that holds rows holds, by its key, as
    // `bands` stand: To Look At, To Try and To Read their bands, and Agents
    // every item with a cell behind it (cellRows). Agents' is read only
    // while he keeps anything out of it, or for taking it out (`gone`
    // null), since it asks the session behind every item, which move far
    // oftener than the items.
    function heldIn(bands, gone) {
        const names = items => items.map(item => item.is);
        const held = {};
        for (const kind of ["look", "try", "read"])
            held[`on:waitingOnYou:kind:${kind}`] = names(bands[kind]);
        if (gone === null || "on:waitingOnYou:kind:agent" in gone)
            held["on:waitingOnYou:kind:agent"] = cellsOf(bands.all)
                .filter(group => group.cell !== null)
                .reduce((all, group) => all.concat(names(group.items)), []);
        // Sessions to Reopen holds its sessions, read only while it's out.
        if (gone !== null && ForYouGone.reopenKey() in gone)
            held[ForYouGone.reopenKey()] = reopenNames();
        return held;
    }
    // A row that is one thing, Sessions to Reopen or one of Lately's, is
    // let go once it holds something that wasn't there (ForYouGone.js's
    // heldStanding), so it can't go out again as that leaves; it's back
    // whole before then, the bands leaving nothing of it out. A kind's row
    // is never let go here: what he took out of it stays out as other
    // things arrive, and it's back holding those alone. Asked after the
    // bands change, never inside it, since what's let go is what they're
    // read from, and as For You's rows are asked.
    onForYouBandsChanged: Qt.callLater(provider.heldLetGo)
    function heldLetGo() {
        // A thing that ended is kept no more, so the same id listed again
        // is one that wasn't there (heldListed): one unlisted from one
        // asking to another half a minute on, so this is asked again by
        // then, nothing else needing to change meanwhile.
        const ended = ForYouGone.anyHeld(givenGone) ? ForYouGone.heldEnded(givenGone,
            heldListed(), heldAbsent, keysClock()) : { gone: givenGone, absent: {} };
        heldAbsent = ended.absent;
        if (Object.keys(ended.absent).length > 0 && !heldEndedSoon.running)
            heldEndedSoon.start();
        const gone = ended.gone;
        const lately = ForYouGone.anyLately(gone);
        const reopen = ForYouGone.reopenKey() in gone;
        if (!lately && !reopen) {
            // Nothing is written, or compared, where nothing ended.
            if (gone !== givenGone)
                givenLeaves(gone);
            return;
        }
        // What a kind's row holds is never read here, and nothing of it is
        // let go for what arrives: Agents' asks the session behind every
        // item, and its record stands while he keeps anything out of it.
        const held = reopen ? { [ForYouGone.reopenKey()]: reopenNames() } : {};
        // One of Lately's rows holds its source's critical notices unread.
        for (const source of lately ? Lately.SOURCES : [])
            held[ForYouGone.latelyKey(source)] = latelyNames(latelyCriticalWhole, source);
        givenLeaves(ForYouGone.heldStanding(gone, held));
    }
    // As a notice comes or goes too, since the bands hold none of it: the
    // one let-go that runs with the launcher shut, where the tray alone
    // says the count.
    onLatelyCriticalWholeChanged: Qt.callLater(provider.heldLetGo)
    // The names found unlisted and since when (ForYouGone.js's
    // heldEnded), by the keys' clock. Kept in memory alone: a shell
    // started again waits its half minute anew.
    property var heldAbsent: ({})
    Timer {
        id: heldEndedSoon

        interval: ForYouGone.endedAfter()
        onTriggered: provider.heldLetGo()
    }
    // The names each source lists now, by what its names start with, for
    // those that say when their read was whole: every to-do the node
    // serves, wherever it's weighed, and the looks in the daemon's folder
    // that wait or are to read. A source whose last read wasn't whole
    // isn't listed, and one not listed ends nothing. The node says no
    // word of having read, so its to-dos are listed only while it serves
    // one: serving none, it may not have read yet. The daemon does say
    // so, and its looks listing none is every look he took out ended.
    // They are its files alone: a session's ask shown as a look, and a
    // look its presence says stands (LookStands.js), are listed from the
    // sessions' presence, which says nothing of a whole read, so neither
    // is let go as unlisted (ForYouGone.js). A row another source gives and
    // a notice say no such thing, so their names are kept as they were,
    // the newest two hundred a row holds no more. The to-dos sessions on
    // other machines say are the to-do daemon's to list (WaitingOnYou's
    // afar), which says when its read is whole: while it isn't, no to-do
    // is listed, or each of those he took out would end as unlisted and
    // come back once the daemon answered.
    function heldListed() {
        const listed = {};
        const items = WaitingOnYou.asked.concat(WaitingOnYou.afar ?? []);
        if (WaitingOnYou.heardNow === true && WaitingOnYou.afarNow !== false && items.length > 0)
            listed["item:"] = items.map(itemNamed);
        if (looksWhole)
            listed["look:"] = looksSplit.waiting.concat(looksSplit.reading ?? [])
                .map(ForYouAsks.lookNamed);
        return listed;
    }
    // The name a to-do is kept by: who it is and the stamp of what it
    // says, whether it's ready apart: For You weighs a copy saying what
    // the daemon found, its source lists the record its owner wrote, and
    // the two must name it alike or one kept before names were stamped
    // would come back at its first whole read.
    function itemSaid(each) {
        return WaitingOnYou.said(Object.assign({}, each, { ready: null }));
    }
    function itemNamed(each) {
        return ForYouAsks.named(`item:${WaitingOnYou.identity(each)}`, each, itemSaid);
    }
    // A thing he took out may end with For You's rows as they were, out
    // as it is, so the let-go is asked as each of those sources changes
    // too, or the same id listed again would find its name still kept.
    // And as a source's read turns whole: a whole answer the same as
    // what was held, or holding none, changes nothing else, and a thing
    // that ended while its source wasn't heard would wait on some other
    // change for its half minute to begin. And a look he cleared while
    // the shell wasn't there to settle it as the launcher closed is
    // settled once the looks are heard (clearedSettle).
    onLooksChanged: {
        Qt.callLater(provider.heldLetGo);
        Qt.callLater(provider.clearedSettle);
    }
    onLooksWholeChanged: Qt.callLater(provider.heldLetGo)
    Connections {
        target: WaitingOnYou
        function onAskedChanged() {
            Qt.callLater(provider.heldLetGo);
        }
        function onHeardNowChanged() {
            Qt.callLater(provider.heldLetGo);
        }
    }
    // The asks of sessions that Agents' row held as he took it out of For
    // You, while dd on that row took out what it held, are saved for
    // later from here on: carried into Later, where he sees each and can
    // bring it back, its session told nothing (Sessions.wantsCarry), and
    // out of the row's record, which keeps what else it held. So nothing
    // he took out returns because dd on a row that holds rows is refused
    // now, and no being at a session nor any clock brings one back. Asked
    // once a shell, as it starts; a record that holds none is left as it is.
    function heldCarried() {
        const key = ForYouGone.agentsKey();
        const held = ForYouGone.heldThen(givenGone, key);
        if (held === null)
            return;
        const left = Sessions.wantsCarry(held);
        if (left.length !== held.length)
            givenLeaves(ForYouGone.heldWithout(givenGone, key, left));
    }
    Connections {
        target: Sessions
        // An ask he pressed to save that the daemon, full, saved not
        // (Sessions.wantUnkept): it stands where it stood, and the foot
        // says why, in place of its saying it was saved.
        function onSavedFull(most) {
            provider.launcher?.say([[provider.filledIn(
                (Words.field.operators ?? {}).savedFull ?? "", { most: Number(most) }), ""]], true);
        }
    }
    // The time a clear or a save of his is kept at: now, but for a case
    // that says its own times.
    property var keysClock: () => Date.now()
    // How many things For You's count holds sit inside rows he took out,
    // which it takes off (ForYouHolds.qml's out), so For You's row and
    // its rows say one number. What To Read holds is never
    // counted. The critical notices in a row of Lately's he took out are
    // among them, and so is Sessions to Reopen while Agents hasn't made
    // its row: the count holds the sessions themselves, and no band holds
    // the row then to be the fewer for it.
    readonly property int takenOut: {
        const shown = forYouBands;
        const whole = bandsWhole(Math.max(liftedAt, Date.now()));
        const fewer = band => whole[band].length - shown[band].length;
        return (shown === whole ? 0 : fewer("all") + fewer("look") + fewer("try"))
            + criticalNotices.length - criticalShown.length
            + (toReopen === null && reopenOut ? 1 : 0);
    }
    Binding {
        target: ForYouHolds
        property: "out"
        value: provider.takenOut
    }
    // A critical notice unread is among what needs him now, as For You's
    // count holds it (ForYouHolds.qml), though the Lately row holding it does;
    // one standing under its cell is a row among the bands, which the count
    // holds as one too, and never again as critical (Holding.js's joined),
    // so every row in the band is counted, once, and the two never differ.
    readonly property int toDoCount: forYouBands.now.filter(needsHim).length
        + forYouBands.agent.filter(needsHim).length + criticalShown.length
    // How many need him now as the margin's tray says it, lit for these
    // alone: those to do, with the sessions to reopen read from the
    // sessions themselves and never from Agents' row. Agents makes that
    // row only while it's read, so with the launcher shut there is none
    // after a boot, and the one last made stands after its last session
    // is back, which would keep the tray lit for nothing. What To Look At
    // and To Try hold only waits, and lights nothing (pieces/ForYou.qml
    // says why). Counted from the bands themselves, as toDoCount is, and
    // not from toDoCount less the row: the two are told of new bands one
    // after the other, and a number made of the new bands and the old
    // count would darken the tray and light it again in one turn.
    readonly property int needsNow: {
        const bands = forYouBands;
        const row = ForYouGone.reopenItem();
        return bands.now.filter(item => item.is !== row && needsHim(item)).length
            + bands.agent.filter(needsHim).length + criticalShown.length
            + (Sessions.toReopen.length > 0 && !reopenOut ? 1 : 0);
    }
    Binding {
        target: ForYouHolds
        property: "needs"
        value: provider.needsNow
    }
    // How many of what needs him now are somebody waiting on his answer:
    // what a session asks him, and a thing to do that blocks one, as
    // cellsOf tells an ask, with the sessions to reopen, each waiting on
    // him until he does, read from the sessions themselves as needsNow
    // reads them and for its reason; and a look that takes an answer of
    // his, as the letter pile says one (LetterPile.qml's things), which
    // stood as a letter to answer with no puppy. The puppy stands while
    // there's any (pieces/ForYou.qml's waited), so a letter with no puppy
    // is something to read with nobody held up.
    readonly property int asksNow: {
        const row = ForYouGone.reopenItem();
        const asks = item => item.kind === "agent"
            || item.kind === "do" && Number(item.thing?.blocks ?? 0) > 0
            || item.kind === "look" && item.thing?.asks === true;
        return forYouBands.all.filter(item => item.is !== row && asks(item) && needsHim(item))
            .length
            + (Sessions.toReopen.length > 0 && !reopenOut ? 1 : 0);
    }
    Binding {
        target: ForYouHolds
        property: "asks"
        value: provider.asksNow
    }
    Binding {
        target: ForYouHolds
        property: "noticed"
        value: provider.criticalShown.map(notice => String(notice.app ?? "").toLowerCase())
    }
    // The notices standing under the cell that raised them, as For You
    // holds them while it's open (latelyNotices), so one read there stays
    // put; those of a cell wanting Joel, or whose want he put off, are its
    // want's to say (ForYouCells.js's joining), and none while no notices
    // source makes their rows, so none is counted with no row. The wanting as For You
    // reads them (wantingHeard), and the same list while it holds the same
    // notices (ForYouCells.js's alike), so a session working, its want the
    // same, or a notice said anew bands nothing again. A row is made from
    // the notice as it is then.
    readonly property var cellNoticesKept: ({ held: [] })
    // Run as the notices' history is set while an opening listens, it says
    // what the join took and over how many (Hearing.js's telling,
    // ForYouCells.js's joiningSaid), as the banding and the saying they
    // moved below do, so a stall keeping a line from notices names who.
    readonly property var cellNotices: {
        const from = Hearing.reading();
        const held = provider.source("notices")
            ? [].concat(Sessions.running ?? [], Sessions.parked ?? []) : null;
        const joined = held === null ? [] : Cells.joining(latelyNotices, held, wantingHeard,
            { putOff: Sessions.putOff, reachable: Sessions.reachable
                ? session => Sessions.reachable(session) : undefined });
        if (held !== null)
            Hearing.read(() => Cells.joiningSaid(latelyNotices, held), from);
        cellNoticesKept.held = Cells.alike(cellNoticesKept.held, joined);
        return cellNoticesKept.held;
    }
    // How many wait to be looked at and to be tried, wherever among the menus:
    // one only its deadline lifts is still one of them, though it stands in
    // Important and nothing counts it as needing him (VV0WMB, 2026-12-15).
    readonly property int toLookAtCount: forYouBands.look.length + dueOf(forYouBands, "look")
    readonly property int toTryCount: forYouBands.try.length + dueOf(forYouBands, "try")
    function dueOf(bands, kind) {
        return bands.due.filter(item => item.kind === kind).length;
    }
    // For You's row's side, the bands as a run (ForYou.js's bandsRun): its
    // to-do count is Needs You's inside, the one count of what needs him.
    readonly property var bandsSaid: ForYou.bandsRun({ now: toDoCount, look: toLookAtCount,
        try: toTryCount }, Words.of("on:waiting").said ?? {})

    // The rows of a band, made now, as they're stepped into, each with
    // its save for later (savedBy).
    function bandRows(band, now) {
        return band.map(one => savedBy(one, one.make(now))).filter(row => row !== null);
    }

    // What needs Joel now: his own rows loose, and what the sessions raised
    // gathered into Agents, standing among his own by its heaviest,
    // inside it a heading for each cell behind it and its rows, the cells by
    // their heaviest row and each one's rows by weight but for what it asks,
    // which leads it as what holds it up (ForYouCells.js's byCell and
    // laidOut; Joel, 2026-11-16: "one 'what needs me' view grouped by
    // cell", and 2026-11-25 21:52: "it also makes no sense for the agents
    // to be top level"). What a cell asks is its want's row, or a to-do of
    // its own it blocks on, as a session whose want is an action asks it
    // (ForYou.js's blocked). A look is no session's row: it stands loose
    // among his own by its title, whichever session left it (behind).
    function cellRows(band, now) {
        return Cells.laidOut(cellsOf(band),
            items => bandRows(items, now), cellHeading,
            inside => keptAlike(kindsKept, "agent", inside, () => madeKindRow("agent", inside)));
    }

    function cellsOf(band) {
        const asks = one => one.kind === "agent" || one.kind === "do" && one.thing.blocks > 0;
        return Cells.byCell(band, behind(), asks);
    }

    // What reads the session behind an item for byCell, a notice's found
    // among the sessions running and parked by what its `cell` is handed:
    // those are read once for the list, as its first notice asks, where
    // each notice searched them all again (ForYouCells.js's raisedBy), and
    // not at all for a list with no notice, which hears nothing of them.
    // Made for each list and never kept, so no session come since is missed.
    // A look has none behind it here, so it's laid under no cell's heading
    // inside Agents: what a session points him at is found by its own
    // title in For You, where its session said it would be. Under its
    // session's heading, behind that session's other ask, a look with his
    // choices stood 32 minutes unfound while its session wrote "on your
    // look list" (Joel, 2026-12-12 01:55Z, of For You showing Agents and
    // History alone: "what is causing extreme lag or failures with
    // sessions putting things on my look list?"). Its row still leads to
    // its session (lookCell), and says whose it is.
    function behind() {
        let found = null;
        const raised = notice => {
            if (found === null) {
                found = Cells.raisedBy([].concat(Sessions.running ?? [], Sessions.parked ?? []));
            }
            return found(notice);
        };
        return one => one.kind === "look" ? null : one.cell(raised);
    }

    // A cell's heading, its name and how it stands as the agents daemon
    // words them for Agents' own row (ForYouCells.js's headingName), and
    // Joel's own heading where no cell is. Kept while it says the same. Its
    // key sits outside on:waiting's, where a to-do's quest could be "cell".
    function cellHeading(cell) {
        const name = cellSaid(cell);
        const key = `on:heading:cell:${cell === null ? "yours"
            : String(cell.address).toUpperCase()}`;
        return keptAlike(cellsKept, key, [name], () => member({ key, name, heading: true }));
    }
    readonly property var cellsKept: keeper()

    function cellSaid(cell) {
        const agents = cell === null ? null : provider.source("agents");
        return Cells.headingName(cell, agents ? agents.standingOf(cell.address) : null,
            Words.of("on:waiting").said ?? {});
    }

    // What the headings over what needs Joel now say, heard with what For
    // You lists from (forYouHeard), so a cell's standing moving asks For
    // You again while only Agents' row for it moved: a cell behind a to-do
    // or a look and wanting nothing went on saying how it stood when For
    // You was made. Words, so it moves only as a heading would read
    // otherwise. It moves as a session turns, working to listening and
    // back, which remakes For You while it's held, as a heading must to say
    // it true; shut, it's only these words made again.
    readonly property string cellsTold: Cells.byCell(forYouBands.all, behind())
        .map(group => cellSaid(group.cell)).join("\n")

    // A kind's own row, To Look At, To Try or To Read, holding what of that kind
    // doesn't need Joel now (VKCF3Z, 2026-11-09; Joel: "there is no to look
    // at section"), none when it holds nothing: at its side how many, in
    // its note the heaviest's title, and inside each, heaviest first. It's
    // a place, so Return steps in, as the right arrow does, and its head
    // says "For You \u203a To Look At", as :filter look's does. It's a
    // place's row, so nothing stands beside its name and its side is a bare
    // count; its drawer names the heaviest. Its mark is muted, as any row
    // that holds more draws one, its name in text, so what needs him now
    // leads by its order (VKCF3Z, 2026-11-09).
    // Kept while it holds the same rows, each kept as it is (kindsKept).
    // Agents is such a row too, gathering what the sessions raised
    // for Joel under each one's heading (cellRows), though each needs him
    // now, so it stands among what does where its heaviest weighs, its mark
    // in the hue of what it holds rather than muted (Joel, 2026-11-18
    // 10:18: "they are all loose amongst other things properly categorized").
    function kindRow(kind, rows) {
        kindHolds[kind] = rows;
        if (rows.length === 0)
            return foldLeft(kind);
        return [keptAlike(kindsKept, kind, rows, () => madeKindRow(kind, rows))];
    }
    // A kind's row with nothing left in it, offered still while Joel
    // stands in it: its last row gone, as d on the one ask in Agents takes
    // it, the launcher kept the step as it was, its row undimmed, as though
    // the key had done nothing, and For You went on listing the row until
    // it was shut. Offered holding nothing, the launcher leaves the step
    // for For You, as his - would (Held.js's remade), and For You is said
    // again once it has (foldsLeft), without the row. None otherwise.
    function foldLeft(kind) {
        if (!heldKeys().includes(`on:waitingOnYou:kind:${kind}`))
            return [];
        foldsLeft.any = true;
        return [keptAlike(kindsKept, kind, [], () => madeKindRow(kind, []))];
    }
    // Whether a kind's row was offered holding nothing since For You was
    // last said again; read as the steps held change. Never bound to.
    readonly property var foldsLeft: ({ any: false })
    Connections {
        target: provider.launcher
        ignoreUnknownSignals: true

        function onHeldChanged() {
            if (!provider.foldsLeft.any)
                return;
            provider.foldsLeft.any = false;
            Qt.callLater(provider.forYouMoved);
        }
    }
    readonly property var kindsKept: keeper()
    // What each kind's row holds as For You was last listed, by kind, read
    // by the row as it's stepped into rather than kept by it as it was
    // made: the launcher keeps the row it holds while what For You's rows
    // say reads the same (changedTo), so two looks leaving as two others
    // came, To Read's count standing at 2, left it holding a row that
    // listed the two that were gone and neither that came (Y2YBTS's run
    // on niri, 2026-12-10). Written as For You is listed (waitingRows)
    // and never as its filter is, which lists Agents whole, with what he
    // took out, and reads that from the row as made (`made`). Its side
    // and its mark's hue stay as it was made: another count is another
    // row to the launcher, and the hue is left. A plain object never
    // reassigned, as a keeper is, so writing into it notifies nothing.
    readonly property var kindHolds: ({})

    function madeKindRow(kind, rows) {
        const id = `for-you:kind:${kind}`;
        const held = () => provider.kindHolds[kind] ?? rows;
        // Agents holds each cell's heading over its rows, which says
        // whose they are but is none of them to count or weigh.
        const things = rows.filter(one => one.heading !== true);
        const key = `on:waitingOnYou:kind:${kind}`;
        const row = member({
            key: key,
            verb: "more",
            stays: true,
            name: Words.name(id),
            glyph: Words.glyph(id),
            hue: kind === "agent" ? things[0]?.hue ?? "" : "muted",
            side: String(things.length),
            nested: true,
            thing: true,
            drawer: () => ({
                title: Words.name(id),
                facts: [provider.fact("heaviest",
                    held().find(one => one.heading !== true)?.name ?? "")]
            }),
            // What d reads of it (Launcher's actionsOf): Clear It alone, so
            // d takes the row out and never reaches into what it holds,
            // which stays as it is, found by :filter. What
            // it held is out, off every count, as other rows arrive
            // inside, which it's back holding alone, and u puts back what
            // that d took (Joel, 2026-12-06: every row at the top goes on
            // one key). Agents' gives none: what it holds are sessions'
            // asks, each cleared on its own row where its session is told
            // (clearWant), so dd on Agents is refused as on any menu
            // (ForYouClears.js), and what an earlier dd on it took out is
            // carried into Later as saved (heldCarried).
            operands: () => kind === "agent" ? []
                : [provider.clearIt(key, gone => ForYouGone.heldTaken(gone, key,
                    provider.heldIn(provider.bandsWhole(Date.now()), null)[key] ?? []))],
            verbs: held,
            targets: held,
            made: () => rows,
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // For You's own rows, its five menus, always all five and in this
    // order, each a place he steps into (Joel, 2026-12-14 18:23Z: "the for
    // you list with the groupings is not how launcher works, we would want
    // a menu for each category"): Needs You, where somebody is stuck until
    // he answers or acts; Important, his to read today with nobody stuck;
    // Might Interest You, what was left for him to see or try; Later, what
    // he saved for later and what its owner keeps until it is ready, which
    // nothing counts (laterRows; O3RDTN's design, 2026-12-18); and History
    // (VV0WMB's table of what each sender's things are, 2026-12-15). Inside
    // each stand the rows For You listed in one run until then, the
    // heaviest first in each (ForYou.js's bands). Needs You: Desktop first
    // while it holds a critical notice (latelyInForYou), since what's
    // pressing leads, so a low battery stands before any question (42P0R4
    // and Y2YBTS, 2026-11-20), then what needs him now under the cell
    // behind each (cellRows). Important: each look and thing to try that only its
    // deadline lifts (ForYou.js's bandBy). Might Interest You: To Look At,
    // To Try and To Read (VKCF3Z, 2026-11-09, and 2026-11-12 for To Read).
    // Each asking is a pass of the to-dos', sessions' and kinds' keeping,
    // so what's no longer there is let go; a look is let go once its file
    // is, since History's looks are kept beside them.
    // Each part is lapped for the step that asks (Launcher's stepLap), so
    // a slow step into For You says which part made it slow.
    function waitingRows() {
        const lap = name => provider.launcher?.stepLap?.(name);
        const now = Date.now();
        heldLetGo();
        const bands = bandsAt(now);
        const keeps = [itemsKept, wantsKept, besidesKept, kindsKept, cellsKept, laterKept];
        keeps.forEach(keeping => keepingBegun(keeping));
        for (const identity of Object.keys(itemsNow))
            delete itemsNow[identity];
        for (const address of Object.keys(wantsNow))
            delete wantsNow[address];
        lap("banding");
        const lately = latelyRows(now).filter(latelyComingIn);
        lap("lately");
        // What needs him now, Agents among it with each cell's rows
        // inside, so the agents' rows are made as part of it (cellRows).
        const made = cellRows(bands.all, now);
        kindHolds.agent = made.find(row => row.key === "on:waitingOnYou:kind:agent")?.made() ?? [];
        // Agents stepped into is offered still once its last row has gone
        // (foldLeft), standing last among what needs him.
        const cells = made.some(row => row.key === "on:waitingOnYou:kind:agent") ? made
            : made.concat(foldLeft("agent"));
        lap("cells");
        const lookRows = kindRow("look", bandRows(bands.look, now));
        const tryRows = kindRow("try", bandRows(bands.try, now));
        const readRows = kindRow("read", bandRows(bands.read, now));
        lap("kinds");
        const due = bandRows(bands.due, now);
        const later = laterRows(bandsWhole(now), now);
        lap("later");
        menuHolds.needs = lately.concat(cells);
        menuHolds.important = due;
        menuHolds.interest = lookRows.concat(tryRows, readRows);
        menuHolds.later = later;
        // What needs him is counted as For You's own row counts it (toDoCount), and
        // led by what home's Now row names, never Agents' own row or Later's.
        const needing = bands.all.filter(needsHim).length + criticalShown.length;
        const seen = [kindHolds.look, kindHolds.try, kindHolds.read];
        const rows = [
            menuRow("needs", needing, needing === 0 ? ""
                : homeItems(now).find(item => item.words === true)?.said ?? ""),
            menuRow("important", due.length, due[0]?.name ?? ""),
            menuRow("interest", seen.reduce((sum, held) => sum + held.length, 0),
                seen.find(held => held.length > 0)?.[0].name ?? ""),
            menuRow("later", later.length, later[0]?.name ?? ""),
            historyRow];
        keeps.forEach(keeping => keptOnly(keeping));
        for (const file of Object.keys(looksKept.rows)) {
            if (!(file in lookTexts))
                delete looksKept.rows[file];
        }
        lap("letting go");
        return rows;
    }

    // One of For You's menus, a place's row kept while it says the same:
    // after its name what leads it and how many more it holds, as home's
    // Now row says them ("Receipts Filed by Trip \u00b7 2 more"), and at its
    // side how many, a bare count as a kind's row has. Holding none of
    // what it counts it is there still and says so in its own words, and
    // its list stepped into says its own empty line (Held.js's offers), so
    // the five never move under his cursor. Needs You alone is drawn
    // strong, while it counts any: how many For You's own row says are to
    // do, and the tray's count, are of what it holds. What it holds is
    // read as it's stepped into (menuHolds), written as For You is listed,
    // as a kind's row reads its own (kindHolds) and for its reason.
    function menuRow(menu, count, lead) {
        const more = count > 1 ? waitingSaid("more", { count: count - 1 }) : "";
        const note = count === 0 ? (Words.of(`for-you:menu:${menu}`).said ?? {}).none ?? ""
            : [lead, more].filter(one => one !== "").join(" \u00b7 ");
        const hue = menu === "needs" && count > 0 ? "strong" : "muted";
        return keptAlike(menusKept, menu, [note, count, hue],
            () => madeMenuRow(menu, note, count > 0 ? String(count) : "", hue));
    }
    readonly property var menusKept: keeper()
    readonly property var menuHolds: ({})
    // Needs You's row, by its key (leadsTo, LetterPile.qml).
    readonly property string needsYouKey: "on:waitingOnYou:menu:needs"
    function madeMenuRow(menu, note, side, hue) {
        const id = `for-you:menu:${menu}`;
        const held = () => provider.menuHolds[menu] ?? [];
        const row = member({
            key: `on:waitingOnYou:menu:${menu}`,
            verb: "more",
            stays: true,
            name: Words.name(id),
            glyph: Words.glyph(id),
            hue: hue,
            side: side,
            note: note,
            empty: Words.of(id).empty,
            nested: true,
            // The path never folds the menu a thing is filed in (Crumbs.js).
            keeps: true,
            // It regroups what For You listed in one run, so the catalogue
            // counts no step for it (Launcher.qml's catalogueWalked).
            regroups: true,
            verbs: held,
            targets: held,
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // Where the row of the look `id` stands in Now, as a mycelium:look/ link
    // asks to open it (Launcher.qml's showLook): the steady ids of the rows
    // stepped through from home, and the look's own, or null where For You
    // holds no look of that id. Among what needs Joel now it stands in
    // Needs You, whichever session left it, as cellRows lays it out
    // (behind); lifted by its deadline alone, in Important; else in To Look
    // At or To Read, inside Might Interest You, or in History. Read from the
    // bands For You lists (waitingRows) and from History's looks, never by
    // listing For You, since each asking of it is a pass of its keeping.
    function lookPlace(id) {
        const bands = bandsWhole(Date.now());
        const holds = band => band.some(item => item.look === id);
        const menu = name => `on:waitingOnYou:menu:${name}`;
        const kind = holds(bands.look) ? "look" : holds(bands.read) ? "read" : null;
        // One he saved for later stands in Later, whichever band it is of.
        const saved = ["all", "due", "look", "read"].some(band => bands[band]
            .some(item => item.look === id && laterSaved[item.is] !== undefined));
        // One he cleared stands in History, as one settled does.
        const cleared = ["all", "due", "look", "read"].some(band => bands[band]
            .some(item => item.look === id && clearedAt[item.is] !== undefined));
        const through = cleared ? ["on:waiting:history"] : saved ? [menu("later")]
            : holds(bands.all) ? [menu("needs")]
            : holds(bands.due) ? [menu("important")]
            : kind !== null ? [menu("interest"), `on:waitingOnYou:kind:${kind}`]
            : looks.history.some(one => one.id === id)
                || lookedRows().some(row => row.look === id) ? ["on:waiting:history"] : null;
        // A link that leads to a look he took out with its row puts that
        // look back, since he asked for it; the rest of what he took out
        // there stays out.
        if (kind !== null && !saved && !cleared)
            givenLeaves(ForYouGone.heldBack(givenGone, through[1], `look:${id}`));
        return through === null ? null : {
            trail: ["collection:on", "on:waitingOnYou"].concat(through),
            spot: `on:look:${id}`
        };
    }

    // Every row For You's :filter narrows, each one by one, as For You
    // orders them: a filter steps past the rows that hold a kind, so
    // :filter look holds what To Look At does, and any lifted (VKCF3Z,
    // 2026-11-09). Agents is opened where it stands, its headings left
    // out as a filter draws none, and each row it holds is told as an
    // agent's too, beside its own kind, so :filter agent holds what Agents
    // does (round 5, F26) and :filter do still holds a session's to-do
    // (round 6).
    function filterable() {
        const now = Date.now();
        // Whole, so what a row he took out holds is still found here.
        const bands = bandsWhole(now);
        const opened = row => row.key !== "on:waitingOnYou:kind:agent" ? [row]
            : Array.from(row.made()).filter(one => one.heading !== true).map(agentsOwn);
        return latelyRows(now).filter(latelyComingIn).concat(
            cellRows(bands.all, now).reduce((rows, row) => rows.concat(opened(row)), []),
            bandRows(bands.due, now), bandRows(bands.look, now), bandRows(bands.try, now),
            bandRows(bands.read, now));
    }
    // A row inside Agents as :filter tells it, an agent's as well as its
    // own kind, from where it came, kept while the row is.
    function agentsOwn(row) {
        return keptAlike(itemsKept, `agent:${row.key}`, [row], () => Object.assign({}, row,
            { forYou: Object.assign({}, row.forYou, { also: "agent",
                source: row.forYou?.source ?? "sessions" }) }));
    }

    // Whether one of Lately's rows stands in For You: only while its own
    // notices hold a critical one unread, which is one to do (toDoCount),
    // so the row For You counts it in is one For You lists. Mail, Slack
    // and Desktop otherwise ask nothing of Joel, so they stand in Now's
    // own rows, after the moment's, and leave For You to what needs him
    // (Joel, 2026-11-19: "I almost never know what I am supposed to do
    // with it"; Y2YBTS, 2026-11-19). Each asking of `all`, For You and its
    // filter is a pass of all of Lately's rows, so each keeps every row
    // (latelyKept) whichever it shows.
    function latelyInForYou(row) {
        return latelyPlaced[row.forYou?.source] === true;
    }
    // Whether For You's own list holds one of Lately's rows: where it's
    // placed, or one that comes in once Joel is there. The launcher asks
    // a step's rows before it holds the step, so as he steps into For You
    // the row is listed in its place at once, not a refresh later at the
    // end (round 5, F73). Only For You and its filter ask this.
    function latelyComingIn(row) {
        const source = row.forYou?.source;
        return latelyInForYou(row) || latelyCritical?.[source] === true
            && !latelySteps().inside.includes(source);
    }
    // Which sources hold a critical notice unread, each asking its own
    // notices by the tray's rule (Holding.js's held), so a critical one of
    // Slack's lifts Slack's row, not Desktop. They're asked whether or not
    // a source's daemon answers, as the tray counts them, and from the
    // history as it is, not as Now holds it still while open, so a notice
    // Joel read here lifts nothing the tray no longer counts (round 5,
    // F66).
    readonly property var latelyCritical: {
        const up = {};
        for (const source of Lately.SOURCES)
            up[source] = (latelyCriticalHeld[source] ?? []).length > 0;
        return up;
    }
    // Each source's critical notices unread, as latelyCritical asks them,
    // so home names the one leading the row For You leads with: none of a
    // source whose row he took out of For You, until one comes that
    // wasn't there (latelyOut), so its row stands in Now's own rows and
    // nothing counts it.
    readonly property var latelyCriticalHeld: {
        const whole = latelyCriticalWhole;
        const gone = givenGone;
        if (!ForYouGone.anyLately(gone))
            return whole;
        const up = {};
        for (const source of Lately.SOURCES)
            up[source] = latelyOut(gone, whole, source) ? [] : whole[source] ?? [];
        return up;
    }
    // The names a source's critical notices unread are kept by, each
    // saying when it came and was last raised (ForYouGone.js's
    // noticeNamed), so one raised again is one that wasn't there.
    function latelyNames(whole, source) {
        return (whole?.[source] ?? []).map(ForYouGone.noticeNamed);
    }
    // Whether he took a source's row out of For You and it holds no
    // critical notice that wasn't there then (ForYouGone.js's holdsOnly).
    function latelyOut(gone, whole, source) {
        return ForYouGone.holdsOnly(gone, ForYouGone.latelyKey(source), latelyNames(whole, source));
    }
    // What d reads of one of Lately's rows (Launcher's actionsOf): its own
    // acts where it isn't a row that holds rows, and Clear It while it
    // stands in For You saying no ending of its own, so the one row at
    // For You's top that took no d goes on it too (Joel, 2026-12-06).
    // Clear It takes it out of For You at once, back among Now's own rows
    // with nothing read, and u puts it back. It's kept by the critical
    // notices the count holds as he presses, none whose card is up: one
    // live and off its rest may never have been drawn, the line showing
    // one at a time, so its card put away brings the row back rather
    // than leave a notice he never saw out of every count.
    function latelyOperands(source, row) {
        const own = row.nested === true || typeof row.verbs !== "function" ? [] : row.verbs() ?? [];
        if (latelyPlaced[source] !== true || ForYouGone.endsItself(row, own))
            return own;
        const key = ForYouGone.latelyKey(source);
        const taking = gone => ForYouGone.heldTaken(gone, key,
            provider.latelyNames(provider.latelyCriticalWhole, source));
        return own.concat([clearIt(key, taking, out => provider.latelyMoved(source, out))]);
    }
    // Out, one of Lately's rows leaves For You now, not at the next opening
    // as one whose notice was read does. Back, it stands where it stood
    // when he pressed d, in For You, though its notice was read since and
    // nothing would place it; standing under Now's own rows or inside the
    // row he's left where he is, and his next step places it as any is
    // (replaceLately). For You is told, since nothing it lists from moved.
    function latelyMoved(source, out) {
        const { inside, underNow } = latelySteps();
        const back = !out && !underNow && !inside.includes(source);
        if (out || back)
            latelyPlaced = Object.assign({}, latelyPlaced, { [source]: back });
        Qt.callLater(provider.forYouMoved);
    }
    // Each source's critical notices unread, whether or not he took its
    // row out of For You.
    readonly property var latelyCriticalWhole: Hearing.reader("Now's critical held after", () => {
        const onScreen = Object.keys(Notices.live).filter(id => !(id in Notices.resting));
        // Only the critical are weighed (Holding.js's held), a few of
        // the hundreds kept, so the rest are passed over first.
        const lone = notice => ForYouHolds.lone(notice);
        const of = Lately.held(Notices.history.filter(
            notice => notice?.urgency === "critical"), [], lone);
        const up = {};
        for (const source of Lately.SOURCES)
            up[source] = Holding.held({ notices: of[source] ?? [], onScreen: onScreen, lone })
                .notices;
        return up;
    })
    // Where Lately's rows stand. While the launcher is open a row comes
    // into For You when one of its notices turns critical, so what For
    // You counts it lists, but not while Joel stands inside that row or
    // anywhere under Now's own rows but For You, since Now's rows list it,
    // so it never leaves the list he's reading or one - climbs back to
    // (round 4, F51, F61; round 5, F68); it comes in once he steps into
    // For You or out of Now. None
    // leaves until the next opening, so a notice read, withdrawn, woken
    // onto the screen or put away never moves it out from under him. A
    // row left holding nothing still goes (Lately.js's bands).
    // Never bound, since a binding would follow every notice while open.
    property var latelyPlaced: ({})
    onLatelyCriticalChanged: replaceLately()
    onOpenedAtChanged: replaceLately()
    Connections {
        target: provider.launcher
        ignoreUnknownSignals: true

        function onHeldChanged() {
            provider.replaceLately();
        }
    }
    function replaceLately() {
        // Asked as the shell starts too, before latelyCritical is first read.
        const critical = latelyCritical;
        if (critical === undefined)
            return;
        // Open once the launcher is, though Now's opening work waits for it
        // to wake (openingAt), so Desktop keeps its place as it would.
        const shut = openedAt === Number.POSITIVE_INFINITY && openingAt < 0;
        const { inside, underNow } = latelySteps();
        const placed = {};
        for (const source of Lately.SOURCES)
            placed[source] = shut ? critical[source] : latelyPlaced[source] === true
                || (critical[source] === true && !underNow && !inside.includes(source));
        if (Lately.SOURCES.some(source => latelyPlaced[source] !== placed[source]))
            latelyPlaced = placed;
    }
    // Where Joel stands, for Lately's rows: the sources of the rows he's
    // inside, and whether he's under Now's own rows but not in For You,
    // which is the step after Now's own (Provider.qml's heldKeys). Found
    // by name from home, For You is the first step and none is Now's own
    // (leadsBy), so he stands under none of Now's rows there (round 6,
    // F75).
    function latelySteps() {
        const steps = launcher?.held ?? [];
        const nowAt = steps.findIndex(step => step.row?.from === provider);
        const forYou = step => String(step?.row?.key ?? "").startsWith("on:waitingOnYou");
        return {
            inside: steps.map(step => step.row?.forYou?.source),
            underNow: nowAt >= 0 && !forYou(steps[nowAt + 1])
        };
    }

    // What came for Joel, Lately, in Now's own rows after the moment's, or
    // For You's (latelyInForYou; Joel: "a notice stays until read or
    // forgotten"): a row for each source holding something unread. Mail
    // and Slack are their pieces' rows (NewMail.qml, NewSlack.qml), each
    // piece saying what it holds (Piece.qml's lately
    // and came), and Desktop is the notices unread, the shell's own for
    // what For You lists left out. The rows stand by the heaviest each
    // holds, a thing to look at weighed by how long it's waited, as For
    // You weighs one, and each note names who it's from, the newest first
    // (VKCF3Z, 2026-11-08). Each leaves once its source says all it held
    // is done, and what's done goes to History.
    readonly property var latelyPieces: Facts.all.filter(fact => fact.piece
        && Lately.SOURCES.includes(fact.piece.lately) && fact.piece.present
        && fact.piece.active)
    // The notices as For You holds them: one read since the launcher
    // opened is still unread here, so Desktop holds still while Joel looks
    // at it (VKCF3Z, 2026-11-08) and u brings back what d did there; it
    // goes to History once the launcher closes. One withdrawn goes at once.
    readonly property var latelyNotices: Lately.holdingStill(Notices.history, openedAt)
    // The sources whose own piece says what's done with by itself, Slack
    // while its daemon answers whether or not anything's unread, so their
    // notices stand for nothing (Piece.qml's answers).
    readonly property var answering: Facts.all.filter(fact => fact.piece?.present
        && fact.piece.answers).map(fact => fact.piece.lately)
    // The unread notices of each source (Lately.js's held): the desktop's,
    // and Slack's, which stand for Slack's row only while its daemon can't.
    readonly property var heldNotices: Hearing.reader("Now's held after",
        () => Lately.held(latelyNotices, answering, notice => ForYouHolds.lone(notice)))
    readonly property var unreadNotices: heldNotices.desktop
    // What the rows say of them (Lately.js's heldSaid), and the lists by
    // what they say, written into and never reassigned, so they notify
    // nothing: a row reads the lists through noticesOf, which reads what
    // they say, so it's made again only when that differs. What they say
    // is read first there, since reading it is what writes the lists.
    // It says each notice's id, when it came and who sent it, which is
    // all a row reads of one: a field a row comes to read goes into
    // heldSaid with it, or the row stands stale while that field moves.
    readonly property var heldBySaid: ({ lists: {} })
    readonly property string heldSaid: {
        const said = Lately.heldSaid(heldNotices);
        const lists = {};
        lists[said] = heldNotices;
        heldBySaid.lists = lists;
        return said;
    }
    function noticesOf(from) {
        const said = heldSaid;
        return heldBySaid.lists[said]?.[from] ?? [];
    }

    // Desktop and History are Now's, Desktop in For You while it holds a
    // critical notice unread (latelyInForYou), so a notice
    // forgotten, brought back or read is said again in them: the launcher
    // makes a place again only when what it was entered from changes.
    Connections {
        target: Notices

        function onHistoryChanged() {
            const from = Hearing.reading();
            provider.noticesMoved("the notices' history");
            Hearing.read(() => "Now's saying they moved after", from);
        }
    }
    // History lists a notice past the notices place's page from the rows
    // asked for once it's stepped into (PastNotices.qml's every), plain
    // until they come, and Desktop lists every notice's row until its own
    // place tells, a frame after the launcher opens, so each is said again
    // whenever the notices' rows change: heard only from History's
    // answers, Desktop's row went on saying "unread" after its own came.
    Connections {
        target: provider.source("notices")

        function onChanged() {
            provider.noticesMoved("the notices' rows");
        }
    }

    // The rows that show the notices themselves: Desktop's, Slack's while
    // its piece can't speak (noticesRow), and what's on screen.
    readonly property var noticesShown: ["on:waiting:desktop", "on:waiting:slack",
        "on:waiting:screen"]

    // The notices moved, as `why` says. While one of Now's rows is held, and
    // nothing below it, For You found by its name among them (leadsBy), it's
    // asked with For You's own, after the change
    // (forYouMoved): said outright there, a session's notice updated as its
    // work turned just after Return into For You was drawn as Return's act,
    // though no row For You showed had moved (seen on niri, 2026-11-18:
    // "the notices' history, then the notices' rows"). What such a step
    // shows is rows of places or a thing's acts, whose every drawn line
    // changedTo compares. Where the notices themselves are shown, in
    // Desktop, History or what's on screen (leadsTo), changedTo doesn't
    // reach their rows or compare their hue and drawer, so there, as with
    // nothing held, it's said outright and the places a notice is listed
    // in are made again. Desktop and what's on screen are right under Now
    // while no critical notice waits (latelyInForYou), so it's the step's
    // key that says which, not only its depth (rounds 7 and 8, F77, F80).
    // One of For You's menus held below it shows rows of places and
    // things as For You did before it had menus, so it's asked as For You
    // is; History, the last, shows the notices themselves.
    function noticesMoved(why) {
        const held = heldKeys();
        const inMenu = held.length === 2 && held[1].startsWith("on:waitingOnYou:menu:");
        if (inMenu || held.length === 1 && !noticesShown.includes(held[0])) {
            Qt.callLater(Hearing.putOff(forYouTold));
            return;
        }
        changedWhy = why;
        changed();
        changedWhy = "";
    }

    // What each source holds, { holding, bands }: who each thing it holds
    // is from and when it came, newest first, and Lately's rows, heaviest
    // first (Lately.js's bands).
    function latelyBands(now) {
        const holding = {};
        for (const source of Lately.SOURCES)
            holding[source] = noticesOf(source).map(notice => ({ who: notice.app,
                at: notice.at }));
        for (const fact of latelyPieces)
            holding[fact.piece.lately] = holding[fact.piece.lately].concat(fact.piece.came);
        for (const source of Lately.SOURCES)
            holding[source] = Order.sorted(holding[source].map(one => ({ who: one.who,
                at: Lately.when(one.at) })), Order.stream(one => one.at));
        const weigh = one => ForYou.weigh({ kind: "look", ready: true, since: one.at }, now)
            .weight;
        return { holding, bands: Lately.bands(holding, weigh) };
    }

    // What For You's drawer names as its heaviest (ForYou.js's heaviest).
    function heaviestSaid() {
        return ForYou.heaviest(toDoCount > 0 ? homeItems() : [],
            forYouBands.look[0]?.make(Date.now())?.name);
    }

    // Each is a place's row, stepped into for rows of its own (VKCF3Z,
    // 2026-11-09, fef0c4d5): nothing after its name, as no place says
    // there since #2600, its side how many to read, and its drawer a
    // place's, naming who it holds is from, the newest first, as a run that
    // wraps between names (PlaceRow.js's drawer). It names them as
    // `heldNames`, as a place inside another does, which is what gives a
    // row that's no thing its drawer (Launcher.qml's drawable and
    // heldDrawer); a drawer of its own was held for one never shown.
    // Each is kept while what it says reads the same, a piece's by what
    // its piece shows (pieceSays) and Desktop's by the notices it holds,
    // with who they're from: each asking of For You made every one anew,
    // a piece's acts too, 7 rows an asking with nothing changed
    // (2026-11-10). A kept piece's acts read the piece as it is now
    // (latelyNow), as what's on reads piecesNow.
    function latelyRows(now) {
        const { holding, bands } = latelyBands(now);
        keepingBegun(latelyKept);
        for (const mark of Object.keys(latelyNow))
            delete latelyNow[mark];
        const rows = bands.map(band => {
            const senders = Lately.members(holding[band.source], one => one.who);
            const forYou = { kind: "notice", source: band.source };
            const fact = latelyPieces.find(one => one.piece.lately === band.source);
            if (fact === undefined)
                return provider.keptNoticesRow(band.source, senders, forYou);
            latelyNow[fact.entry.mark] = fact.piece;
            return keptAlike(latelyKept, `piece:${band.source}`, [pieceSays(fact),
                senders.join("\u241f")], () => {
                const row = made(fact, { forYou: forYou, count: "", note: "", heldNames: senders,
                    operands: () => provider.latelyOperands(band.source, row) });
                return row;
            });
        });
        // Desktop's row is asked for whatever it holds (leadsTo), so it's
        // kept with nothing to read too, where its band is left out: let
        // go at each asking, it was made again at each opening into For
        // You with no notice come (2026-11-11).
        const desktop = latelyKept.rows["notices:desktop"];
        if (desktop !== undefined && !("notices:desktop" in latelyKept.next))
            latelyKept.next["notices:desktop"] = desktop;
        keptOnly(latelyKept);
        return rows;
    }
    readonly property var latelyKept: keeper()
    readonly property var latelyNow: ({})

    // A source's unread notices' row (noticesRow), kept while it holds the
    // same notices from the same senders and its History as many, which is
    // all it and what it holds of its own say.
    function keptNoticesRow(from, senders, forYou) {
        const ids = noticesOf(from).map(notice => notice.id).join(" ");
        const done = cameDone.filter(one => one.source === from).length + pastKept(from);
        return keptAlike(latelyKept, `notices:${from}`, [ids, senders.join("\u241f"), done],
            () => noticesRow(from, senders, forYou));
    }

    // A Lately source's drawer, a place's: its eyebrow saying so, as every
    // place's does, and who it holds is from.
    function latelyDrawer(name, senders) {
        return PlaceRow.drawer(name, senders, (Words.field.drawer ?? {}).place ?? "");
    }

    // A source's unread notices' row, the desktop's, or Slack's while its
    // piece can't speak: how many to read, and its drawer from whom.
    // Return steps in to each, the row it is in
    // Notices, then Mark Them Read, and last its History, what's read.
    // With none unread it says so where an empty place does, over its
    // History alone, the cursor on it: a row Return does nothing on would
    // be a fake one (VKCF3Z, 2026-11-09). Stepping in marks none of them:
    // a notice there is read by Return on it, whose foot says so, by dd
    // on it or where it lives, and the margin says how many were missed
    // until then, or until Mark Them Read (O3RDTN's design, 2026-12-18:
    // nothing is marked by where he rests).
    function noticesRow(from, senders, forYou) {
        const words = Words.of(`for-you:source:${from}`);
        const said = Words.of("for-you:source:desktop").said ?? {};
        const notices = noticesOf(from);
        const ids = notices.map(notice => notice.id);
        const act = (key, words, more) => thing(Object.assign({
            key: key,
            verb: Words.verb(words),
            name: Words.name(words),
            glyph: Words.glyph(words),
            hue: "action"
        }, more));
        const none = words.empty ?? "";
        // Its own act and its History made once, as it's first stepped
        // into, since the row is made again whenever the notices it holds
        // change.
        let own = null;
        const owned = () => own ?? (own = (ids.length === 0 ? [] : [
            act(`verb:on:waiting:${from}:read`, "verb:on:waiting:desktop:read", {
                stays: true,
                run: () => Notices.markRead(ids)
            })]).concat([provider.historyOf(from)]));
        const listed = () => (ids.length > 0 ? (source("notices")?.desktopRows(ids) ?? [])
            : []).concat(owned());
        const row = member({
            key: `on:waiting:${from}`,
            forYou: forYou,
            verb: "more",
            stays: true,
            name: Words.name(`for-you:source:${from}`),
            glyph: Words.glyph(`for-you:source:${from}`),
            hue: "muted",
            side: ForYou.filled(said.count ?? "{count}", { count: ids.length }),
            empty: none,
            nested: true,
            thing: true,
            drawer: () => latelyDrawer(Words.name(`for-you:source:${from}`), senders),
            // What d reads of it: Clear It alone, and only in For You.
            operands: () => provider.latelyOperands(from, row),
            verbs: listed,
            targets: listed,
            // The desktop's lists the notices the screen shows, so the arrival
            // line steps aside while it's open (NoticeLine.js's up), each in
            // one place; Slack's, standing in while its daemon doesn't answer,
            // lists Slack's alone, so the rest stay on screen.
            gathers: from === "desktop",
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // The notices on screen, as Super+N lists them, so Joel goes through
    // those the arrival line holds and acts on each where it is (Joel,
    // 2026-11-14: "navigate through the onscreen ones and directly
    // engage, while keeping them a part of the launcher"): those waiting,
    // in the order the line takes them, the one it shows first, as the
    // daemon orders them (front.rs's order). Each is Desktop's row, so its
    // keys, acts and drawer are. One read or come while it's open stays,
    // the new at the end, so no row moves under the cursor: a stopgap
    // merging ids until the notices daemon serves this place's rows whole.
    // No place lists it; it's Super+N's alone, and - climbs to where
    // Desktop stands (leadsTo). The line steps aside while it's open, each
    // in one place.
    function onScreenRow() {
        let ids = (Notices.front.order ?? []).slice();
        const listed = () => {
            const now = Notices.front.order ?? [];
            ids = ids.concat(now.filter(id => !ids.includes(id)));
            return source("notices")?.desktopRows(ids) ?? [];
        };
        const words = Words.of("for-you:source:screen");
        const row = member({
            key: "on:waiting:screen",
            forYou: { kind: "notice", source: "desktop" },
            verb: "more",
            stays: true,
            name: Words.name("for-you:source:screen"),
            glyph: Words.glyph("for-you:source:screen"),
            hue: "muted",
            side: ForYou.filled(words.said?.count ?? "{count}", { count: ids.length }),
            empty: words.empty ?? "",
            nested: true,
            thing: true,
            verbs: listed,
            targets: listed,
            gathers: true,
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // What came and is done with, each { title, how, at, source, of }, for
    // History (Lately.js's done): a notice read here, or withdrawn by its
    // sender, as "read here 14:02" (VKCF3Z, 2026-11-08), mail read or
    // archived in Gmail or here, as Google's daemon says, and a Slack
    // message read in Slack, as its daemon says, "read in Slack 14:02",
    // while the daemon holds every one (Piece.qml's finished), each how
    // worded from its source's words. A piece holding nothing more to read
    // is asked too, since what it finished outlasts its row.
    function finishedOf(source) {
        return Facts.all.find(fact => fact.piece?.lately === source && fact.piece.present)
            ?.piece.finished ?? null;
    }
    readonly property var cameDone: Lately.done({
        messages: finishedOf("slack"), finished: finishedOf("mail") ?? [] },
        { mail: Words.of("mail:message").said ?? {},
            slack: Words.of("slack:message").said ?? {} })

    // A done one's row in History: the row its piece gives it, as a piece
    // of mail's or a Slack message's, with how and when it was done with
    // at its side.
    function cameDoneRow(one) {
        const side = ForYou.historySide({ how: one.how, resolved: one.at, since: null },
            forYouSaid(Date.now()));
        const own = typeof one.of.row === "function";
        return keptAlike(doneKept, `came:${one.source}:${one.at}`,
            [own ? one.of : null, one.title, side], () => madeCameDone(one, side, own));
    }
    function madeCameDone(one, side, own) {
        const given = own ? one.of.row(thing) : null;
        const row = given ?? member({
            key: `on:waiting:came:${one.source}:${one.at}`,
            name: one.title,
            glyph: Words.glyph("for-you:source:desktop"),
            plain: true
        });
        // Its side is how it went and when, never the notice's own items.
        return Object.assign({}, row, { side: side, sideItems: [], hue: "muted",
            forYou: { kind: "notice", source: one.source } });
    }
    readonly property var waiting: whileWanted("waiting", () => {
        const glyph = Theme.glyph[ForYou.markOf(provider.waitsNow, WaitingOnYou.later.length)];
        const hue = provider.waitsNow > 0 ? "strong" : "muted";
        const bands = provider.bandsSaid;
        const side = bands.length > 0 ? bands.map(item => item.said).join(" \u00b7 ")
            : WaitingOnYou.later.length > 0
                ? waitingSaid("later", { count: WaitingOnYou.later.length })
                : waitingSaid("none", {});
        return keptAlike(ownKept, "waiting", [glyph, hue, side, JSON.stringify(bands)],
            () => madeWaiting(glyph, hue, bands, side));
    })

    function madeWaiting(glyph, hue, bands, side) {
        return member({
            // Not `on:waiting`, which its rows within are keyed under.
            key: "on:waitingOnYou",
            verb: "more",
            stays: true,
            // What its list says when it holds nothing (Launcher.qml).
            empty: Words.of("on:waiting").empty,
            name: Words.name("on:waiting"),
            glyph: glyph,
            hue: hue,
            // How many each band holds, "1 to do \u00b7 44 to look at \u00b7 2
            // to try", or with none, whether anything comes later (VKCF3Z,
            // 3a92c450).
            sideItems: bands,
            side: side,
            // A place's row, so nothing stands after its name; its drawer
            // names the heaviest it holds, as To Look At's does, and the
            // bands keep the row's room (VKCF3Z, 16efb1dc). Holding only
            // things to try, it names none, so it has no drawer.
            nested: true,
            thing: true,
            drawer: () => {
                const heaviest = heaviestSaid();
                return heaviest === "" ? null : {
                    title: Words.name("on:waiting"),
                    facts: [provider.fact("heaviest", heaviest)]
                };
            },
            verbs: () => provider.waitingRows(),
            targets: () => provider.waitingRows(),
            commands: () => provider.filterCommands(null),
            run: () => provider.launcher?.enter(provider.waiting)
        });
    }

    // The shell's check of its own list (AskLife.js): each ask of his the agents daemon
    // serves that he hasn't put off, held against the items For You gives a place before
    // what he took out is taken off, the looks standing among his looks and those he
    // answered. Those on none, as words, so a session's move that changes neither reaches
    // nothing here. Asked only once the node's sessions were heard, since every ask reads
    // as off his list until they are, and where Agents gives the sessions their rows.
    readonly property string asksUndrawn: !Sessions.heard || !provider.source("agents") ? ""
        : AskLife.undrawn(AskLife.served(Sessions.asksStanding, asksLive.split(" ")),
            AskLife.drawn(forYouItems, looks.waiting.concat(looks.reading), looks.history))
            .join("\n")
    // The addresses of the sessions the shell holds, running or parked, as words: the
    // sessions move every few seconds, and who is held far less often.
    readonly property string asksLive: Sessions.running.concat(Sessions.parked)
        .map(session => String(session.address ?? "").toUpperCase()).sort().join(" ")
    // How long an ask may stand on no row before it is said, in milliseconds: a minute
    // and a half. The daemon's record and its session's presence are two feeds, one a
    // pace ahead of the other at every turn, and a machine's link being made again rides
    // a minute; what hurt him was minutes long.
    readonly property int asksBound: 90000
    // Since when each has stood on none, and whether the journal was told (AskLife.js's
    // weighed): one past its bound is said once, as the shell's own pain, which the
    // journal's follower counts under `ask-life`. One timer is set for the next to pass,
    // and none while his list is whole.
    property var asksUndrawnKept: ({})
    onAsksUndrawnChanged: asksWeighed()
    function asksWeighed() {
        const weighed = AskLife.weighed(asksUndrawnKept,
            asksUndrawn === "" ? [] : asksUndrawn.split("\n"), Date.now(), asksBound);
        asksUndrawnKept = weighed.kept;
        for (const key of weighed.said)
            console.info(AskLife.saidOf(key, Presented.quoted));
        if (weighed.due === null) {
            askLife.stop();
            return;
        }
        askLife.interval = weighed.due;
        askLife.restart();
    }
    Timer {
        id: askLife

        onTriggered: provider.asksWeighed()
    }

    // What For You lists from, so a change in any while For You or a step
    // in it is held asks whether what's held reads otherwise (changedTo),
    // since its own row, kept while its count reads the same, no longer
    // moves all of Now for it. Asked after the change, never inside it.
    readonly property var forYouHeard: [forYouItems, WaitingOnYou.later, given, latelyPieces,
        Sessions.wanting, cellsTold, wantsServed, laterSaved, Sessions.savedStanding, clearedAt,
        clearedItems]
    // What the agents daemon serves of each session wanting him, heard with the rest: a
    // session's row here is made of the daemon's row and want for it (wantRow), which reach
    // the shell apart from its presence, and where they came after it a level held went on
    // saying the ask before, its drawer already the new one (a builder's run, 2026-12-11).
    // Words, so it moves only as one of those records would read otherwise.
    readonly property string wantsServed: (source("agents") ? sessions : [])
        .map(session => source("agents").servedSaid?.(session.address) ?? "").join("\n")
    onForYouHeardChanged: Qt.callLater(Hearing.putOff(forYouTold))
    // Timed from the earliest line whose change it tells (Hearing.js).
    readonly property var forYouTold: Hearing.carried(() => provider.forYouMoved())

    // Asked with For You held however he came to it, under Now's own rows
    // or as the first step, found by its name from home (leadsBy): the
    // asking lists For You again, which is what tells each kind's row
    // what it holds now (kindHolds), and says it changed only where what
    // it holds reads otherwise.
    function forYouMoved() {
        if (heldKeys().length > 0)
            changedTo(all);
    }

    // The words a filter's kinds and sources are said in, for its head.
    readonly property var filterSaid: Filter.saidFrom(Object.keys(Words.things),
        id => Words.name(id))

    // For You's :filter, from For You or from a filter inside it, `from`:
    // a step into the rows of a kind, a source or both (ForYouFilter.js),
    // as VKCF3Z ruled it (2026-11-08). From inside a filter it narrows that
    // one and takes its place, so `-` is always one step back out to
    // everything. Tab offers the kinds and sources there, with how many.
    // The rows are read once, as the line opens, so a key typed after it
    // weighs none of them again, as :set's options are (Launcher.qml's
    // standingOptions).
    function filterCommands(from) {
        const rows = filterable();
        return [{
                command: "filter",
                short: "filt",
                title: (Words.field.command ?? {}).filter ?? "",
                bang: false,
                args: arg => Filter.offered(rows, arg, filterSaid, from)
                    .map(one => Object.assign({ glyph: filterGlyph(one) }, one)),
                run: call => {
                    const filter = Filter.asked(call.arg, rows, filterSaid, from);
                    if (filter.error !== undefined) {
                        provider.launcher?.commandSay(filter.error, true);
                        return;
                    }
                    if (from !== null)
                        provider.launcher?.back();
                    provider.launcher?.enter(filterRow(filter));
                }
            }];
    }

    // The mark a kind or source wears in :filter's menu (ForYouFilter.js).
    function filterGlyph(one) {
        const mark = Filter.markOf(one);
        return mark.program !== undefined ? provider.programGlyph(mark.program)
            : Theme.glyph[mark.glyph] ?? "";
    }

    // A filter's place, named for what it keeps, which the head shows after
    // For You. What it holds is For You's rows as they stand when it's
    // stepped into, in For You's order as it stands with no heading, which
    // a filter draws none of (ForYou.js's agentAt).
    function filterRow(filter) {
        const rows = () => Filter.filtered(filterable(), filter);
        const row = member({
            key: `on:waitingOnYou:filter:${Filter.keyOf(filter)}`,
            verb: "more",
            stays: true,
            empty: Words.of("on:waiting").empty,
            name: Filter.heading(filter, filterSaid),
            // For You's own tray, as its head is For You's with a filter.
            glyph: Theme.glyph[ForYou.markOf(provider.waitsNow, WaitingOnYou.later.length)],
            hue: "strong",
            nested: true,
            verbs: rows,
            targets: rows,
            commands: () => filterCommands(filter),
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }
    // The launcher, as a piece's actions are given it, so one that opens a
    // collection opens it here.
    readonly property var shell: ({ launcher: provider.launcher })

    // A thing a place of the launcher's own lists, such as a Bluetooth
    // device running low, is that place's own row, by its mark: drawn and
    // stepped into as it is there, never a second way (VKCF3Z, 2026-10-29).
    // Null for any other, or while the place doesn't list it.
    function own(fact) {
        const place = fact.piece.place ? source(fact.piece.place) : null;
        return place?.all.find(row => row.key === fact.entry.mark) ?? null;
    }

    // The drawer of a place's row a piece names as its own (Piece.qml's
    // drawnBy), as that place draws it, or none while it doesn't list it:
    // a place keeps its rows in `all` where it works them out, as Sound
    // does, else in a provider's `things`, as Cameras does.
    // The drawer of the row a piece stands for, without what the piece's
    // own row says (Showing.besides), as `by` gives it.
    // A place whose rows aren't wanted, as Sound's aren't while Now is
    // held, makes the one row as it reads now (Provider.qml's rowNow).
    function borrowed(drawnBy, by) {
        const place = source(drawnBy.place);
        const now = typeof place?.rowNow === "function" ? place.rowNow(drawnBy.key) : undefined;
        const row = now !== undefined ? now
            : (place?.all ?? place?.things ?? []).find(each => each.key === drawnBy.key);
        // A drawer made as it's drawn, or one a row holds made, as
        // Power's parts do (Launcher.qml's drawerOf takes both).
        const drawer = typeof row?.drawer === "function" ? row.drawer() : row?.drawer ?? null;
        return Showing.besides(drawer, by ?? {});
    }

    // Every act a piece has as a row, where it keeps more than its notice
    // can offer (pieces/Pi.qml's every): its own row's, and an opened
    // letter's, which lists them however few (LetterPile.qml).
    function acts(fact) {
        const piece = fact.piece;
        const now = () => piecesNow[fact.entry.mark] ?? latelyNow[fact.entry.mark] ?? piece;
        return (piece.every ?? piece.actions).map((action, at) => thing({
            // Where it goes, too, since acts of one name, Go To, can
            // differ by where (pieces/Pi.qml).
            key: [`verb:on:${fact.entry.mark}`, action.name].concat(action.side ? [action.side] : [])
                .join(":"),
            name: action.name,
            side: action.side ?? "",
            glyph: action.glyph,
            hue: "action",
            chord: action.chord ?? [],
            // One that changes how things stand, such as Let It Sleep,
            // keeps the launcher, which shows it changed (Piece.qml).
            stays: action.stays ?? false,
            // One into a place of the launcher's own steps into it with
            // the card up, never a setting (Piece.qml).
            into: action.into ?? "",
            // What the foot says its Return ends, where it ends something
            // beside what its verb names, as Show Them does (Waiting.qml).
            verbSaid: action.verbSaid,
            // The piece's act as it is when run, since its row may be kept
            // while the act was made again saying the same.
            run: () => ((now().every ?? now().actions)[at] ?? action).run(provider.shell)
        }));
    }

    // `over` holds what a row made elsewhere says in place of the piece's
    // own, as Lately's rows do.
    function made(fact, over) {
        const piece = fact.piece;
        const now = () => piecesNow[fact.entry.mark] ?? latelyNow[fact.entry.mark] ?? piece;
        const actions = acts(fact);
        // A piece standing for things of the launcher's own, such as the
        // mail that wants Joel, lists them on Return, each the row it is
        // everywhere else, and its own acts after them (Piece.qml's rows).
        // Its rows say what they hold after their names as its own row
        // does, giving way by whole items (listedAfter).
        const holding = piece.rows ? () => now().rows(thing, listedAfter).concat(actions) : null;
        // Everything its source says, under the row, where the piece gives
        // it (Piece.qml's drawer), as the network allows, read again as the
        // drawn clock turns. Its note is said there, once, while the drawer
        // is out, so its side reads on the row as its neighbours' do
        // (Showing.noted; VKCF3Z, 2026-11-09).
        const drawn = typeof piece.drawer === "function" ? {
            thing: true,
            noteInDrawer: true,
            drawer: () => {
                void drawnClock.date;
                return Showing.noted(now().drawer({ lookups: settings.lookups !== false }),
                    now().context);
            }
        } : piece.drawnBy ? {
            thing: true,
            noteInDrawer: true,
            // Which row it draws, so a place reading more of a thing
            // while it's selected, as Wi-Fi does, reads it here too.
            borrows: piece.drawnBy,
            drawer: () => Showing.noted(provider.borrowed(now().drawnBy, {
                side: now().value,
                note: now().context
            }), now().context)
        } : {};
        return member(Object.assign({
            key: `on:${fact.entry.mark}`,
            is: provider.same[fact.entry.mark] ?? `on:${fact.entry.mark}`,
            // What Return does, said in the foot: the first action's own
            // verb where it gives one, else its name ("let it sleep").
            verb: piece.actions.length === 0 ? "close"
                : piece.actions[0].verb ?? piece.actions[0].name.toLowerCase(),
            verbSaid: piece.actions[0]?.verbSaid,
            name: piece.title,
            side: piece.value,
            sideItems: piece.valueItems ?? [],
            counts: piece.counts ?? undefined,
            // A thing's detail after its name, as a call names who's in
            // it; a piece that's a place says nothing there, naming what
            // it holds in its drawer instead (VKCF3Z, 5fa2cbda).
            count: parted(piece),
            heldNames: piece.heldNames ?? undefined,
            sideWidest: piece.widest,
            note: piece.context,
            glyph: Theme.glyph[piece.markGlyph || fact.entry.mark],
            hue: Marks.tone(piece),
            plain: !holding && actions.length === 0,
            stays: !holding && actions.length > 0 && actions[0].stays,
            into: !holding && actions.length > 0 ? actions[0].into : "",
            // Return's act leads the right arrow, then the rest, so every
            // act is there; a piece standing for things holds them instead,
            // and with no act of its own, Return steps in to them too.
            verbs: holding ?? (actions.length > 1 ? () => actions : null),
            run: holding ? null : () => {
                if (actions.length > 0)
                    actions[0].run();
            }
        }, drawn, over ?? {}));
    }

    // A piece's parts as its row says them after its name: as many whole
    // names as the row leaves room for beside its name and its side, cut
    // from the end as a place's are (Launcher.qml's listed), or all of them
    // where no launcher says the room.
    function parted(piece) {
        return listedAfter(piece.parts ?? [], piece.title, piece.value);
    }

    // Parts said after a row's name, in the room its name and side leave,
    // giving way by whole parts.
    function listedAfter(parts, name, side) {
        const launcher = provider.launcher;
        if (parts.length === 0 || !launcher)
            return parts.join(", ");
        const beside = name.length + side.length + "  ".length;
        return launcher.listed(parts, launcher.rowRoom() - beside);
    }

    // What's typed inside Now narrows its rows by name, as every place's
    // search does: with none, typing "time" found nothing, Time a row
    // there. A moment's row placed as an answer is made ready to match
    // here, as the launcher does for such rows.
    function search(typed) {
        const words = Fuzzy.words(typed);
        const need = Fuzzy.letters(words);
        const found = [];
        for (const row of all) {
            const prepared = row.prepared ?? Fuzzy.prepare(row.name);
            if ((prepared.mask & need) !== need)
                continue;
            const m = Fuzzy.match(prepared, words, false);
            if (m.score >= 0)
                found.push({ item: prepared, score: m.score, grade: m.grade, row: row });
        }
        const kept = Fuzzy.keep(found);
        return { rows: kept.map(f => f.row), grade: kept.length > 0 ? kept[0].grade : 0 };
    }

    function everything() {
        return standing("all", all).slice();
    }

    // Now's row says at its right how Now stands, what waits on Joel first:
    // the thing For You's own row leads with and its minutes, then how many
    // more need him now, "Answer the ask \u00b7 2 min \u00b7 2 more"; with
    // nothing needing him now, what To Look At and To Try hold, "44 to look
    // at \u00b7 2 to try"; and with none of those, nothing, since a calm home
    // says nothing (VKCF3Z, bd5cb965, a31a0e1b, 3a92c450). For You is his
    // one place for attention, so home leads with it.
    function homeSays(clock = Date.now()) {
        return homeItems(clock).map(item => item.said).join(" \u00b7 ");
    }

    // Never how many rows it holds, which tells Joel nothing: calm, its
    // right is empty (VKCF3Z, bd5cb965).
    function counted() {
        return "";
    }

    // The same, as items: short of room its title gives way from its end
    // by whole words, behind an ellipsis, and its minutes and how many more
    // never give way (Reading.js's keptItems).
    // It leads with what needs him now, never a later item as `first`
    // falls back to, so "N more" counts the rest of what needs him now,
    // never what To Look At and To Try hold. It's read at `clock`, now but
    // for a case reading it later, as time alone moves what leads: what
    // leads, how many more and whether any need him, all from one banding
    // at it (#7014's review, F2).
    function homeItems(clock = Date.now()) {
        const bands = bandsAt(clock);
        const toDo = bands.now.filter(needsHim).length + bands.agent.filter(needsHim).length
            + criticalShown.length;
        if (toDo === 0) {
            // As For You's own row counts them (toLookAtCount).
            return ForYou.bandsRun({ look: bands.look.length + dueOf(bands, "look"),
                try: bands.try.length + dueOf(bands, "try") }, Words.of("on:waiting").said ?? {});
        }
        // The row of Lately's that leads Needs You (waitingRows) leads home
        // too, by the same test over the same bands, never making its rows,
        // so home names what stepping in reaches first: its critical notice,
        // or the row's own name once that's read or has no summary.
        const leading = latelyBands(clock).bands.map(band => band.source)
            .find(source => latelyComingIn({ forYou: { source: source } })) ?? null;
        const held = leading === null ? [] : latelyCriticalHeld[leading] ?? [];
        const critical = leading === null ? ""
            : String(held[0]?.summary ?? "") || Words.name(`for-you:source:${leading}`);
        // Else what leads what needs him now as For You lays it out
        // (ForYouCells.js's leading): a session's ask, his to-do, or a look
        // or a landing lifted, by its own row's name. Agents leading, it's
        // the heaviest Agents holds, which a Return on Agents steps in to, a
        // to-do of a session asking nothing among them (round 5, F43).
        // Banded at this minute, as waitingRows is, since time alone moves a
        // to-do's weight and forYouBands isn't banded again for it (round 6).
        const led = critical === "" ? Cells.leading(cellsOf(bands.all)) : null;
        const asker = led?.item.kind === "agent" ? led.item.cell() : null;
        const lead = led?.item.toDo ?? null;
        const title = critical !== "" ? critical
            : asker ? `${asker.title} ${Sessions.wanted(led.item.wants
                ?? asker.presence?.wants?.kind)}`
            // A thing to do that names no session where it's read under one says
            // whose it is here, where it stands alone (NotPresenting.js's toDo).
            : lead ? lead.atHome || lead.title : led?.item.make(clock)?.name ?? "";
        if (title === "") {
            return [];
        }
        const minutes = typeof lead?.minutes === "number"
            ? waitingSaid("minutes", { minutes: lead.minutes }) : "";
        // What it names is one of what needs him now, but for a row whose
        // notice is read while the launcher is open, which nothing counts.
        const more = toDo - (critical !== "" && held.length === 0 ? 0 : 1);
        return [{ said: title, keep: 1, words: true, stays: true },
            { said: minutes, keep: 2, stays: true },
            { said: more > 0 ? waitingSaid("more", { count: more }) : "", keep: 3, stays: true }]
            .filter(item => item.said !== "");
    }

    // What its drawer names, the rest of what's on, never For You, whose
    // first thing it already says at its right.
    function memberNames(held = all) {
        return held.filter(one => one.key !== waiting.key && one.folded !== true)
            .map(one => one.name);
    }

    // The key of the row above, Now's top, that already stands for what's
    // on, or "": never a second row beside it (Joel, 2026-10-28: "seeing
    // multiples of the same thing gives me executive dysfunction"). The
    // sessions wanting Joel are in Waiting on You. The meeting coming
    // (Starting.qml) is the calendar's next one but for the few minutes one
    // runs on past its start, and is then the moment's meeting row.
    function above(fact) {
        // What came for Joel is Lately's, whose rows stand after the
        // moment's or in For You (latelyInForYou), and the notices missed
        // are among its Desktop row's (latelyRows), whose piece wears a
        // mark only to lie as a letter where no card is drawn
        // (pieces/Waiting.qml). The margin's tray is For You's own.
        if (fact.entry.mark === "forYou" || fact.entry.mark === "waiting"
            || Lately.SOURCES.includes(fact.piece.lately))
            return waiting.key;
        if (fact.entry.mark === "meeting" && meeting !== null
            && meeting.key === `calendar:meeting:${fact.piece.meeting?.id ?? ""}`)
            return meeting.key;
        return "";
    }
}
