// The launcher on Super+Space, the desktop's command palette: type what you
// want, a window, an application, an action or what a key does, pick it
// with the arrows, and Return opens it, or lands on it where it would
// change something. The line is modal, as Vim's / line is (Prompt.qml,
// QueryKeys.js): it opens on the find, where letters narrow the rows and
// Ctrl+Y takes the grey completion it shows, and Escape gives normal, where
// nothing types and the keys move through the rows as Vim's do through a
// buffer, with counts. Each action shows its chord, so keys are learned by
// use.
//
// It opens as fast as niri can hand it the keys. Super+Space says "toggle"
// down a socket the shell keeps open (launcher-say, in home.nix), not
// through a second Quickshell that has to start first. Its surface stays
// mapped all along, a single clear pixel that takes neither the keys nor
// the pointer while it's closed. Opening only grows it, gives it the keys
// and shows the card, whose field already holds the focus. A letter typed
// straight after the chord then reaches the field, not the window below.
//
// What it finds comes from its providers, one file each in launcher/, in
// the order jitsusama.quickshell.launcher.providers lists them (rendered
// into Providers.qml), so a kind of thing is added or removed in one line.
//
// Return goes into a place or a thing with acts, and opens a program, a
// window or a file; a row's other acts are its verbs as commands, on the
// : line. What's held shows as chips in the field; - goes up, onto the
// row come from, with its find. Escape leaves a line or cancels what's
// begun, as Vim's does, and at rest does nothing; :q, ZZ or Space w close
// it.
//
// What everything is called is the vocabulary's (Words.qml): its names,
// the words that find it, its parts, and the categories it's in. A
// category is a level too, found by its word, and its word and a space
// step into it, what's typed then searching only inside it; commands is
// the one listing every typed command, Tab putting its start in the field.
//
// What it finds is one row a thing, in an order that changes only when Joel
// changes it (launcher/Rank.js): the same letters land on the same row
// however the desktop changes around them, a list that changes while it's
// shown keeps its order (launcher/Steady.js), and the list keeps its height
// while it's open, so nothing moves under his eyes.
//
// It's the palette kind (docs/design.md, Shape and Kinds): the accent frame,
// since it holds the keys; a command line over a list, split by a hairline;
// every row a glyph in its column, a name, and its chord or what it is.
import Quickshell
import Quickshell.Io
import Quickshell.Services.UPower
import Quickshell.Wayland
import QtQuick
import KeyTimes
import Heap
// Quickshell makes a folder's files types only once something imports it,
// and the providers are made from launcher/ by name, so it's imported here.
import qs.launcher
import "Bands.js" as Bands
import "Columns.js" as Columns
import "Commands.js" as Commands
import "Fuzzy.js" as Fuzzy
import "ListedKeys.js" as ListedKeys
import "Operators.js" as Operators
import "Finding.js" as Finding
import "Confirm.js" as Confirm
import "Contained.js" as Contained
import "Arming.js" as Arming
import "Changes.js" as Changes
import "Hearing.js" as Hearing
import "QueryKeys.js" as QueryKeys
import "KeyActs.js" as KeyActs
import "ModeMarks.js" as ModeMarks
import "Reading.js" as Reading
import "SetWords.js" as SetWords
import "CommandBinding.js" as CommandBinding
import "launcher/Arrowed.js" as Arrowed
import "launcher/Catalogue.js" as Catalogue
import "launcher/Member.js" as Member
import "launcher/Parts.js" as Parts
import "launcher/Rank.js" as Rank
import "launcher/Shared.js" as Shared
import "launcher/SearchStands.js" as SearchStands
import "launcher/Showing.js" as Showing
import "launcher/DrawerSaid.js" as DrawerSaid
import "launcher/Felt.js" as Felt
import "launcher/Flash.js" as Flash
import "launcher/ActForms.js" as ActForms
import "launcher/Spots.js" as Spots
import "launcher/Standing.js" as Standing
import "launcher/Steady.js" as Steady
import "launcher/Found.js" as Found
import "launcher/Held.js" as Held
import "launcher/Joined.js" as Joined
import "launcher/Looks.js" as Looks
import "launcher/RowsKept.js" as RowsKept
import "launcher/Becoming.js" as Becoming
import "launcher/ToldShut.js" as ToldShut
import "launcher/Laps.js" as Laps
import "launcher/Pacing.js" as Pacing
import "launcher/Collector.js" as Collector
import "launcher/Makings.js" as Makings
import "launcher/Presented.js" as Presented
import "launcher/ActsSaid.js" as ActsSaid
import "launcher/ChangesPresented.js" as ChangesPresented
import "launcher/Thrown.js" as Thrown
import "launcher/OnceGone.js" as OnceGone
import "launcher/Wanted.js" as Wanted
import "launcher/Order.js" as Order
import "launcher/PlaceRow.js" as PlaceRow
import "launcher/SystemPart.js" as SystemPart
import "launcher/Weighing.js" as Weighing
import "launcher/WidestVerb.js" as WidestVerb
import "launcher/FootReturn.js" as FootReturn
import "launcher/CommandRow.js" as CommandRow
import "launcher/KeysHeld.js" as KeysHeld
import "launcher/Awaited.js" as Awaited
import "launcher/Thread.js" as Thread
import "launcher/RowsPlace.js" as RowsPlace
import "launcher/Reached.js" as Reached
import "launcher/Headings.js" as Headings
import "launcher/Most.js" as Most
import "launcher/StartSaid.js" as StartSaid

Scope {
    id: root

    required property var lock
    required property var grid
    property bool open: false
    // Whether the card is shown from what it kept while its first frame is
    // drawn: home as the last opening read it, each row saying how it stands
    // as still being read (keepHome). `open` follows once that frame is
    // drawn, and all that wakes as the launcher opens wakes then (filled).
    // Through a storm of windows changing, every core busy, an opening took
    // 81 to 258 ms to its frame in a VM, 25 to 48 of it the shell waking for
    // it before it could draw; on Joel's laptop one took 6,184 ms
    // (2026-11-10).
    property bool opening: false
    // Shown at all: open, or drawing its first frame from what it kept. For
    // bindings only: a handler of open's change can run before this has
    // followed it, so functions ask open || opening themselves.
    readonly property bool cardUp: open || opening
    // Whether it has let go of the keys while still drawn, as Return on a
    // row that acts at once does, so the window has them back in the next
    // frame and the closing's own work waits until after it (run).
    property bool lettingGo: false
    // Whether an act run at once asked, as it ran, to keep the launcher
    // (stayUp): read by the Return that ran it, and by nothing after.
    property bool stayedUp: false
    // Whether an act is running at once in the launcher up (ranNow): his
    // answer to that launcher, by a key or a click, whoever opened it.
    property bool actsNow: false
    function ranNow(choice) {
        actsNow = true;
        try {
            choice.run();
        } finally {
            actsNow = false;
        }
    }
    // Keeps the launcher for an act run at once that did nothing and told
    // the foot why, as a look whose copy couldn't be written (Now.qml's
    // copyUnwritten). Shut a frame on, as that Return shuts it for an act
    // that went, the why went with it to wait for his next opening: his
    // press showed nothing and said nothing, and a word not read within a
    // quarter hour lapsed (#9430's round). Only while it's up, so asked by
    // an act run once it had shut it keeps nothing for a later Return. An
    // act run late over a launcher he has opened again sets it with no
    // Return to read it (heardBy, for a Go To made before its
    // session was heard): safe only because the next Return clears it
    // before its act runs (run), which no case holds. One
    // still opening counts, as his keys are the launcher's before its first
    // frame: read by `open` alone, a Return taken in that window shut it
    // on the why, which waits for the fill to be said (#9446's round).
    function stayUp() {
        stayedUp = open || opening;
    }
    // Whether a row of the selection whose Return is running asked so, and
    // the rows of it that acted at once and went (wentOver): each row runs
    // in turn (ranOver), and one that went had its closing waiting on the
    // next frame, which shut the launcher on the why another had just said
    // (#9446's round). Only ranOver reads them, once those rows have run,
    // and it clears both before any does.
    property bool stayedOver: false
    property var wentOver: []

    // Wide enough for a long action and its chord at the large size, or
    // as wide as a narrow screen gives, the margin the card keeps from the
    // screen's edge (drawerMargin) either side, so a narrow screen never
    // puts its right edge past the screen's.
    readonly property int width: !screenHere ? 680
        : Math.min(680, Math.floor(screenHere.width - 2 * drawerMargin))
    // How many results show at once; the rest are a scroll away. Eight,
    // or as many as keep the card inside a small screen, a screen margin
    // above and below it, three at least (VKCF3Z, 2026-11-05: panels
    // never run off the screen). A page's gap is allowed for whether it
    // shows or not, so what's found never changes how many; the gaps and
    // headings past it the card takes only as far as listRoom holds them
    // (Steady.tallFor), which on a screen too small for three shows what
    // fits rather than run off it.
    readonly property int rows: !screenHere ? 8
        : Math.max(3, Math.min(8, Math.floor((listRoom - groupGap) / rowTall)))
    // How tall the list may stand on this screen: all but its margins
    // above and below the card and the card's own chrome.
    readonly property real listRoom: !screenHere ? Infinity
        : screenHere.height - 2 * Theme.space.rung.screen - cardChrome
    // How tall the card is but for its rows: its frame, the line and its
    // hairline, the ties either side of the rows, and the foot and its
    // hairline, which no screen changes. Summed from its parts rather than
    // read off the card, whose height follows the rows a layout late, so
    // how many rows fit never reads itself (the net, 2026-11-10: Qt warned
    // of a binding loop for rows at bf0d237ec).
    readonly property real cardChrome: 2 * Theme.border + 2 * card.above + headTall
        + Theme.border + 2 * Theme.space.rung.tie + Theme.border + statusLine.tall
    // How tall the drawer stands in the card's place: down to the rows'
    // end, so the foot stays in sight under it, saying how to come back.
    readonly property real rowsEnd: Theme.border + headTall + Theme.border
        + Theme.space.rung.tie + listBox.height
    // The card's words but its foot, which give way to the drawer where it
    // takes their place, fading on the drawer's own curve as it comes.
    property real wordsShown: drawerOver && drawerHolds ? 0 : 1

    Behavior on wordsShown {
        NumberAnimation {
            duration: root.drawerHolds ? Theme.motion.medium : Theme.motion.short
            easing.type: Easing.BezierSpline
            easing.bezierCurve: Theme.motion.curve
        }
    }

    // The vocabulary (Words.qml), handed to the providers' common code
    // (Provider.qml), which can't import qs itself: Provider is the type
    // every provider is made from, and importing the shell's module there
    // made Machine's "what's running" answer nothing in the desktop test,
    // with no warning, as if its Jobs were another, unfed one.
    readonly property var vocabulary: Words
    // The theme's marks, handed over the same way, for a glyph Provider
    // gives of its own.
    readonly property var marks: Theme.glyph

    // The providers, made from their files as the shell starts, each given
    // its settings and weight; one that fails to load is said and skipped.
    property var sources: []
    // The providers by name, made again only as they are, since the rows
    // a key makes look them up by it member by member: a place's row
    // naming what it holds scanned them all for each, 30,552 times in 40
    // of home's keys (2026-11-11).
    readonly property var sourcesNamed: {
        const named = {};
        for (const one of sources) {
            if (named[one.settings.name] === undefined)
                named[one.settings.name] = one;
        }
        return named;
    }

    Component.onCompleted: {
        // Made now, so it hears the first key pressed (key-times/).
        KeyTimes.now();
        const made = [];
        for (const listed of Providers.providers) {
            const file = Qt.createComponent(`launcher/${listed.file}`);
            if (file.status !== Component.Ready) {
                console.error(`The launcher's ${listed.name} couldn't load: ${file.errorString()}`);
                continue;
            }
            const source = file.createObject(root, {
                settings: listed,
                weight: listed.weight,
                launcher: root
            });
            // A program's row asks Sessions before it starts its program:
            // his first press on the Portal after a boot opens the portals
            // the boot ended in place of a bare one (Sessions.portalPressed).
            if (source.startsInstead === null)
                source.startsInstead = entry => Sessions.portalPressed(String(entry?.id ?? ""));
            source.answered.connect(() => root.reanswer(source));
            source.changed.connect(() => root.refreshed(source));
            source.foundMore.connect(fresh => root.foundMore(fresh, source));
            source.answerDropped.connect(came => root.answerDropped(source, came));
            source.leftUnanswered.connect(() => root.leftUnanswered(source));
            source.thingsChanged.connect(root.stale);
            // Counted, so a closing can say which sources changed since
            // the last (madeSaid).
            const name = listed.name;
            const count = () => {
                root.changesIn[name] = (root.changesIn[name] ?? 0) + 1;
            };
            source.thingsChanged.connect(count);
            source.answered.connect(count);
            source.changed.connect(count);
            // After the count, so a making it leaves due finds the place changed.
            source.answered.connect(() => root.spotsOwedBy(name));
            made.push(source);
        }
        sources = made;
        freshen();
    }

    // What the first provider to answer makes of what's typed, or null.
    // The selection starts on its headline, at -1, above the rows.
    property var answer: null
    // What the search found, below an answer's rows.
    property var found: []
    // What the last search of what's typed made each row it found from, by
    // the row's key (Member.js's copiedAgain), so the next letter finding
    // it alike shows the same row, and nothing reading it runs again. Only
    // the last search's, so it holds no row the rows shown don't.
    property var madeLast: ({})

    // The words each source's answer threw over, the last few, by the
    // source's name (launcher/Thrown.js's newlyThrown).
    property var threwOver: Object.create(null)
    // What a source answers to words, or null where its answer throws: said
    // in the journal by the source's name and the throw's kind and place,
    // never the words, which are what was typed. Every source is asked at
    // each key, so a throw left to rise ended the answer and the listing of
    // that text for them all (launcher/Thrown.js's answeredBy, where a case
    // asks stand-in sources through the same lines).
    function saysTo(source, words) {
        return Thrown.answeredBy(source, words, threwOver,
            line => console.warn(`launcher: ${line}`));
    }

    function answering(letters, fresh) {
        if (held.length > 0 && category !== null)
            return answeringIn(category, letters);
        if (held.length > 0 || letters.trim() === "")
            return null;
        for (const source of sources) {
            const said = saysTo(source, letters);
            if (said)
                return heard(said, source, letters);
        }
        // Typed so far, a question's start asks it, as `question` says.
        const text = Fuzzy.plainly(letters);
        if (text.length < 3)
            return null;
        for (const source of sources) {
            const question = source.questions.find(asked => asked.startsWith(text)
                && Words.namesHad(asked).length === 0);
            if (question === undefined)
                continue;
            const said = started(source, question, fresh);
            if (said)
                return Object.assign(heard(said, source, question), { question: question });
        }
        return null;
    }

    // An answer as the launcher keeps it: who gave it, and to what words,
    // so it can be asked again while it's stepped into and say what it says
    // now. Made over the provider's own, rather than copied, so parts it
    // makes only once they're looked at (Machine.qml's fresh) still are.
    function heard(said, source, words) {
        return Object.assign(Object.create(said), { asker: source, heard: words });
    }

    // Whether an answer has parts, without making them: one whose parts are
    // made only once they're looked at says it has some.
    function parted(said) {
        return !!said && (said.parted === true || said.rows.length > 0);
    }

    // The question the answer was asked by when what's typed only starts
    // it, as "batt" starts "battery", or nothing. Its headline is chosen
    // only when nothing found starts a word the same way (compose), and
    // Tab finishes the question.
    readonly property string question: answer ? answer.question ?? "" : ""

    // Each letter of a question's start asks the same question, so its
    // answer is kept a moment rather than read again, as sensors are, on
    // every key. A late answer is always asked afresh.
    property var lastStarted: null
    function started(source, question, fresh) {
        const now = Date.now();
        const last = lastStarted;
        if (fresh && last && last.source === source && last.question === question && now - last.at < 2000)
            return last.said;
        const said = saysTo(source, question);
        lastStarted = { source: source, question: question, said: said, at: now };
        return said;
    }

    // Whether a name has a word starting with what's typed, as a row the
    // search found for that reason would.
    function startsAWord(name, letters) {
        const text = Fuzzy.plainly(letters);
        const folded = String(name).toLowerCase();
        for (let at = folded.indexOf(text); at >= 0; at = folded.indexOf(text, at + 1))
            if (at === 0 || !/[a-z0-9]/.test(folded[at - 1]))
                return true;
        return false;
    }

    // The rows found (`listed`) and each collection's best (`gathered`) as
    // one list in the order it's shown, given the key latched for what's
    // typed, the answer above them and whether it's home. The list's own
    // placing, which `launcher find` reads too (foundToTerminal).
    function placedOf(listed, gathered, { latched, answer, atHome }) {
        // A category named as a thing is, or as an answer asks, gives way to
        // it, so "sound" is Sound and "weather" the weather; its word and a
        // space still step into it.
        // At home, every category is listed, to be browsed.
        const things = new Set(listed.filter(row => !row.category && !row.byMeaning)
            .map(row => Fuzzy.plainly(row.name)));
        const found = listed.filter(row => !row.category || atHome
            || !(things.has(Fuzzy.plainly(row.name)) || (answer && !answer.question)));
        // A thing shows once: a collection found whole stands for what's in
        // it, so neither its own rows, nor the things that live in it
        // (`inside` names it), nor a shortcut that opens it, whose chord its
        // row already draws, are listed beside it.
        const whole = new Set(found.filter(row => row.key.startsWith("collection:"))
            .map(row => row.opens));
        const once = row => row.key.startsWith("collection:")
            || !(whole.has(row.inside ?? "") || whole.has(row.opens ?? ""));
        // And a thing found more than one way is one row, as the one
        // with the most to say.
        // A program's own keys named as it is are the program's, a step in.
        return Rank.keysHeld(Rank.once(Rank.placed(found.filter(once),
            gathered.filter(row => !whole.has(row.from.settings.name)), latched)));
    }

    // An answer with detail is one row above what was found, named by what
    // it says, its detail a step in, so a question never lists a column of
    // bare figures. A sum's, with none, is said in the field. Asked afresh,
    // the selection goes to the top; when a late answer arrives, a
    // selection already moved stays on the row it was on.
    function compose(fresh) {
        const composing = Date.now();
        const before = matches.length > 0 && matches[0].answered ? 1 : 0;
        const said = answering(typed, fresh);
        const askedAll = Date.now();
        const listed = root.found.concat(stillActed(root.found));
        // An answer only there when nothing else is, as asking a model by a
        // question's first word is, gives way to anything found. A thing
        // found by its meaning is a guess below it, not a find: it comes
        // late, and taking the answer away then would move the row above it.
        const gaveWay = !!said && said.fallback === true
            && (listed.some(row => !row.category && !row.byMeaning) || gathered.length > 0);
        answer = gaveWay ? null : said;
        // An answer still being asked for holds its row from the keystroke,
        // saying so, and one that held a row keeps it until a key, even if
        // it comes to nothing: added only once it came, its row pushed
        // every row below it down a moment after typing, twice for the
        // weather (Joel, 2026-10-25: "it needs to be fucking stable").
        const holds = !!answer && (answer.asking === true || (!fresh && before === 1));
        // One that came to nothing is a row too, saying why once, where its
        // asking row was, rather than "= no forecast" in the field beside
        // the aside saying Open-Meteo didn't answer (VKCF3Z, 2026-11-02).
        const missed = !!answer && answer.missed === true;
        const rows = parted(answer) || holds || missed ? [answered(answer)] : [];
        // The row it was on, by what it is, so rows that come late, as a
        // collection's or an answer's do, never move it.
        const was = !fresh && current >= 0 && matches[current]
            ? Rank.identity(matches[current]) : "";
        // The second of two alike stays the second (Steady.selection).
        const nth = was === "" ? 0 : Steady.alikeAbove(matches, current, Rank.identity);
        const below = underFirst(placedOf(listed, gathered,
            { latched: latch, answer: answer, atHome: atHome }));
        // Searched again only to say what's there now, it keeps the order
        // it's shown in (reshow), unless a place still being made is said
        // again in its own order (ordering).
        const placedAll = Date.now();
        // Its showing's parts are timed apart on the rows' finer clock
        // (Trials.showingSplit): listing the rows, the endings, liveness and
        // steadying included; putting them in, which runs their laying and
        // weighing; then selecting a row and scrolling to it. A drawer that
        // joins the key is made in either of the last two, and told apart.
        const listingAt = KeyTimes.now();
        // What ends a search at the top comes after it all, never counted as
        // found, so an answer given only when nothing is still shows.
        const ending = held.length === 0 && typed.trim() !== "" ? endings(typed) : [];
        list.keptLast = null;
        keysWeighing = 0;
        drawerJoining = 0;
        readingBegun();
        const composed = live((steadying && !ordering ? steadied(rows.concat(below), gaveWay)
            : rows.concat(below)).concat(ending));
        const listedRows = listedAs(composed);
        const puttingAt = KeyTimes.now();
        matches = listedRows;
        const selectingAt = KeyTimes.now();
        const drawerPutting = drawerJoining;
        // An answer only started gives way to a name that starts the same,
        // its first word: "pow" is still Power Off. A later word starting
        // so is no name Joel was typing, and gave "batt" to a copy that
        // said "50% · on battery", above the battery's own answer.
        const meant = answer && !(answer.question && below.length > 0
            && String(below[0].name).toLowerCase().startsWith(Fuzzy.plainly(typed)));
        if (fresh || (current === -1 && !answer))
            current = meant ? (rows.length > 0 ? 0 : -1) : answer ? rows.length : 0;
        else if (current === -1 && rows.length > 0)
            current = 0;
        else if (current >= 0)
            current = Steady.selection(matches, { row: was, at: current + rows.length - before,
                lowest: 0, nth: nth }, Rank.identity);
        composeParts = { asking: askedAll - composing, placing: placedAll - askedAll,
            showing: Date.now() - placedAll, kept: RowsKept.keptWhole(list.keptLast),
            weighing: keysWeighing, laying: list.keptLast?.layingFine,
            reading: readingSpent(), listing: puttingAt - listingAt,
            putting: selectingAt - puttingAt, selecting: KeyTimes.now() - selectingAt,
            drawer: { putting: drawerPutting, selecting: drawerJoining - drawerPutting } };
    }

    // The rows with what the first thing found by its name holds listed
    // under it, as a program found from the top lists its open tabs or its
    // folders (`under`): what it holds now first, what it has open and then
    // the first few of its parts, Calendar's today's meetings or Mail's
    // newest, as open windows are for a program, then its Recent, each in
    // its own order, its own row first so Return still does what it does
    // (VKCF3Z, 2026-11-07, c7d9e2bd). Only
    // at the top, for what's typed, and only the first, so a word that
    // names several lists one's.
    readonly property int underMost: 3
    function underFirst(rows) {
        const at = held.length > 0 || typed.trim() === "" ? -1
            : rows.findIndex(row => typeof row.under === "function" && !row.byWord
                && (row.tier ?? 1) <= 1);
        if (at < 0) {
            underListed = "";
            return rows;
        }
        // One found by itself as well stays where it was found, so nothing
        // is listed twice.
        const shown = new Set(rows.map(row => Rank.identity(row)));
        const parts = (partsOfRows[rows[at].key] ?? []).slice(0, underMost);
        const own = rows[at].under();
        const open = own.open.slice(0, underMost);
        const holds = open.concat(parts, own.recent.slice(0, underMost - open.length))
            .filter(row => !shown.has(Rank.identity(row)))
            .map(row => underIt(row, (rows[at].depth ?? 0) + 1));
        underListed = holds.length > 0 ? rows[at].key : "";
        return rows.slice(0, at + 1).concat(holds, rows.slice(at + 1));
    }
    // Which program lists what it holds under it now, by its key, so its
    // own say counts by kind rather than naming a row shown under it
    // (VKCF3Z, 2026-11-07: "a say never names what a row under it names").
    property string underListed: ""
    // A row listed under its program, a depth in, as a session sits under
    // its orchestrator: that alone ties it to the program, with no rule or
    // name repeated (VKCF3Z, 2026-11-07). A copy, so the row stays as it
    // is wherever else it shows, kept on the row itself, so one a source
    // keeps is copied once rather than at every key; a WeakMap crashed the
    // shell once its rows were collected (hiddenWords).
    function underIt(row, depth) {
        if (row.underCopy?.depth !== depth)
            row.underCopy = Object.assign({}, row, { depth: depth, underCopy: undefined });
        return row.underCopy;
    }

    // The rows sources end a search with (Provider.qml's last), each
    // knowing who gave it and for what, so it's asked for again when that
    // source changes.
    function endings(letters) {
        const ending = [];
        for (const source of sources) {
            const row = source.last(letters);
            if (row)
                ending.push(Object.assign({}, row, { endedBy: source, endedFor: letters }));
        }
        return ending;
    }

    // What the last composing spent its time on: the answers asked, the rows
    // placed among them, then the list shown, its rows drawn afresh and
    // everything that reads them; a typical key spent 4 ms on all three
    // together, with nothing to say which (launcher-trials.json, 2026-10-30).
    property var composeParts: null

    // An answer as a row: what it says as its name, Return copying it or
    // doing what it does, and its detail behind the right arrow, each part
    // copied the same way. Its kind says it's an answer.
    function answered(said) {
        // One whose parts wait to be looked at says its own glyph and hue,
        // and one that came to nothing reads as nothing found does.
        const first = said.missed === true
            ? { glyph: Theme.glyph.nothingFound, hue: "voice" }
            : said.parted === true ? {} : said.rows[0] ?? {};
        const asked = said.question ?? Fuzzy.plainly(said.heard ?? typed);
        return {
            // Nothing to learn: an answer is always first for its question.
            key: "",
            // But an opening counts it, by its kind, so Return on one is a
            // pick and never a miss.
            counted: trials.answerCounted(said.asker?.answerKind, said.about),
            is: "answer",
            answered: true,
            nested: parted(said),
            // One whose parts are read only as they're looked at, as
            // Machine's CPU lists the processes, which the walk for where a
            // row lives never makes (Catalogue.js's followsInto).
            parted: said.parted === true,
            // Named by what it says, not by what was typed, so nothing in
            // it is marked as matched.
            plain: true,
            name: said.headline,
            chip: asked,
            // Named as the thing its word asks ("cpu" is Processor), not as
            // what was typed, by the vocabulary's own read of any word.
            title: said.title ?? Words.answerTitled(asked) ?? root.capitalised(asked),
            // Asked by a name it had, it says so, as a row found by one does.
            once: Words.namesHad(asked),
            glyph: said.glyph ?? first.glyph,
            graph: said.graph,
            warns: said.warns === true,
            hue: said.hue ?? first.hue,
            swatch: first.swatch,
            // Who answered, to what, and whether it moves, so a step held
            // in it is asked again as it changes; and what it's about,
            // so a provider with several answers, as Machine's Processor
            // and Memory, knows which is held.
            asker: said.asker ?? null,
            heard: said.heard ?? "",
            // An answer that is a thing, as a pi's whole words are, says so.
            thing: said.thing ?? false,
            // One with more to say than its words, as the desk light's,
            // gives its drawer, as the headline it is when asked does.
            drawer: said.drawer,
            // Its name says why it came to nothing, so nothing else does.
            missed: said.missed === true,
            live: said.live ?? null,
            about: said.about ?? "",
            side: "",
            chord: [],
            verb: said.verb ?? (KeyActs.answerPut(said) === "" ? "close" : "copy"),
            now: true,
            // One whose doing takes a while keeps the launcher open, as
            // asking a question does, its whole words below the rows.
            stays: said.stays ?? false,
            // Whether it says it changes nothing, as asking a question.
            changes: said.changes,
            reads: said.reads ?? "",
            note: said.note ?? "",
            copies: said.run ? "" : KeyActs.answerPut(said),
            run: said.run ?? (() => {
                const copy = KeyActs.answerPut(said);
                if (copy !== "")
                    Quickshell.clipboardText = copy;
            }),
            // One held while it's still asked for has nothing in it yet.
            verbs: parted(said) ? () => said.rows : undefined
        };
    }

    // A provider has more to say: out at the top, its answer is asked
    // again; stepped in, so is whatever of its answers is held or listed.
    // With nothing typed nothing is asked, so home isn't made again: it
    // was, each time the machine's queue changed, and a new list scrolled
    // back to the top with the selection out of sight below it (Joel,
    // 2026-10-25: "jumpy ... at home arrowing around"). An answer asked
    // again keeps the list where it was scrolled, as a refresh does.
    function reanswer(source) {
        // An answer's rows are said only by asking it, so what it holds
        // agrees as it's asked again, shown or not, as the desk light's
        // Brightness does once litra says so.
        heldAgreed([source]);
        // At home nothing is asked again, even of a place that's one answer
        // (Disk), so home is never made again under him.
        if (!open || (held.length === 0 && typed.trim() === ""))
            return;
        // Timed from its daemon's line to the frame niri presents with it,
        // as a change is (refreshed): Power's, Heat's and every answer's
        // moves came here untimed (RCTRF8, 2026-11-11). One that shows
        // nothing new is let go untimed, as a refresh's is.
        const place = source.settings.name;
        updatedFrom(source);
        // Asked again at once, so it waits on no pace. An answer records
        // no act here: one heard within keyedWithin of an acting key
        // leaves the key's acts as they stood, and one past it, or after a
        // move, joins them (Held.changeDoes), so a step its refresh leaves
        // is guessed.
        const refreshedAt = KeyTimes.now();
        const answered = Held.changeDoes({
            ago: Pacing.sinceKey(refreshedAt, keyHeardAt, keyDoneAt), moved: keyMovedOnly(),
            within: keyedWithin, shown: false, waiting: false });
        if (answered.joins)
            Held.mixIn(keyedActs, source);
        Report.say(`asked again by ${place}`);
        if (held.length > 0) {
            updateDrawn(place, relive(source), refreshedAt);
            return;
        }
        // Not under a held key, whose own listing asks every answer afresh
        // within its bound, this one's with the rest: the rows drawn are for
        // the words before the key's, and made again here they were listed
        // over a moment on, at the cost of a listing inside the key's few
        // milliseconds (Awaited.listsAgain; a council, 2026-12-09).
        if (!Awaited.listsAgain(answersAwaited)) {
            updateDrawn(place, false, refreshedAt);
            return;
        }
        const at = current;
        // Said again in place, as a refresh is: composed afresh, the rows
        // took their ranked order and a row d had just closed went, since
        // the waits answer each time the machine's queue moves (the moves-
        // windows walk, 2026-11-05).
        steadying = true;
        try {
            compose(false);
        } finally {
            steadying = false;
        }
        root.showMoved(at);
        updateDrawn(place, true, refreshedAt);
    }

    // After a refresh, the list stays where it was and moves only to show a
    // selection the refresh itself moved, through reveal. Brought to the
    // selection on every refresh instead, the list was pulled about each
    // second inside Machine, and a list scrolled by hand went back under
    // the pointer (Joel, 2026-10-29: "a lot of scrolling focus quirkiness").
    function showMoved(was) {
        if (current >= 0 && current !== was)
            list.reveal(current);
    }

    // An answer row asked again, as it says now, keeping where it's held
    // and how its step is named, or null when it no longer answers.
    function again(row) {
        const said = row.asker ? saysTo(row.asker, row.heard) : null;
        // Held whole or with its parts, as resolved() holds it.
        if (!parted(said) && said?.whole !== true)
            return null;
        return inPlace(Object.assign(answered(heard(said, row.asker, row.heard)), {
            key: row.key,
            is: row.is,
            chip: row.chip,
            title: row.title,
            gone: said.gone === true
        }), row.placed);
    }

    // An answer a category holds, named as the vocabulary names it, what it
    // says beside: a list by name keeps it in one place however its figure
    // changes, where "Sunday 25 October 2026" moved every day. Out at the
    // top, an answer is named by what it says, as it's what was asked.
    function inPlace(row, name) {
        if (!name)
            return row;
        return Object.assign(row, { name: name, side: row.name, placed: name });
    }

    // What a source's answers say now, wherever they're shown below the
    // top: an answer stepped into, its parts and what's held in them made
    // again, or a category's own answers, listed or asked in it. What's
    // shown refreshes in place, as `refreshed` says. It answers whether
    // anything shown was made again, for the updates measure (reanswer).
    function relive(source) {
        if (asking)
            return false;
        const steps = held.slice();
        const at = steps.findIndex(step => step.row.asker === source);
        const last = steps.length - 1;
        if (at >= 0) {
            const was = steps[at];
            const row = again(was.row);
            if (!row)
                return false;
            steps[at] = Object.assign({}, was, {
                row: row,
                rows: Steady.kept(was.rows, led(row, row.verbs()), pairedId)
            });
            // The list it was stepped into from says it as it is now too,
            // for the way back out.
            if (at > 0)
                steps[at - 1] = Object.assign({}, steps[at - 1], {
                    rows: steps[at - 1].rows.map(one => one === was.row ? row : one)
                });
            // A step left shows itself, and counts as made again.
            const below = remade(steps, at + 1, null, source);
            if (below !== "made")
                return below === "left";
        } else if (category !== null && (steps[last].rows.some(row => row.asker === source)
            || (answer && answer.asker === source))) {
            // A row a condition holds back stays dimmed as it's said again,
            // or each new reading would light it for a moment. A row its
            // asker no longer answers is kept as it was, dimmed or not: if
            // the condition moves meanwhile, conditionMoved remakes the step
            // from the place's members, so it lights again once its asker
            // answers, and stays dimmed only while the asker is silent.
            const place = steps[last].row.category ?? category;
            steps[last] = Object.assign({}, steps[last], {
                rows: steps[last].rows.map(row => row.asker === source
                    ? heldBack(place, again(row) ?? row) : row)
            });
        } else {
            // A member that didn't answer as its place was made, as Firmware
            // while fwupd is first asked, or Power's Kept From Resting
            // before its reading, has no row there to say again, so the
            // place is made again from its members, the row in its place.
            const place = steps[last].row.category ?? category;
            const member = !!place && members(place).some(row => row.asker === source);
            if (member)
                placesRead();
            return member;
        }
        held = steps;
        reshow(steps.length);
        return true;
    }

    // The headline as a row of its own, for Return and the footer. Return
    // copies it, unless the answer says what it does instead, as setting
    // the brightness to what was typed does.
    // In a step whose line holds its words, the row those words make, as a
    // save dialog's name: the line is the row Return stands on, rather
    // than the name said again below it (VKCF3Z, #1812). It's made again
    // as the rows are, since the words change it.
    property var lined: null
    // A step's line row stands at -1, above the rows, as an answer's
    // headline does, so a refresh or a folder's read landing keeps it.
    readonly property bool lineHeads: answer === null && headline !== null
    readonly property var headline: !answer ? (holdsWords ? lined : null) : {
        name: answer.headline,
        // Counted by its kind when Return picks it (answered's `counted`).
        counted: trials.answerCounted(answer.asker?.answerKind, answer.about),
        // An answer still being asked for has nothing to copy yet.
        verb: answer.verb ?? (KeyActs.answerPut(answer) === "" ? "close" : "copy"),
        now: true,
        stays: answer.stays ?? false,
        thing: answer.thing ?? false,
        // An answer that's a thing with more to say than its words, as the
        // desk light's is, gives its drawer as any thing's row does.
        drawer: answer.drawer,
        reads: answer.reads ?? "",
        note: answer.note ?? "",
        // Asked by a name it had, it says so, as a row found by one does.
        once: Words.namesHad(Fuzzy.plainly(typed)),
        copies: answer.run ? "" : KeyActs.answerPut(answer),
        run: answer.run ?? (() => {
            const copy = KeyActs.answerPut(answer);
            if (copy !== "")
                Quickshell.clipboardText = copy;
        })
    }
    readonly property var selected: current === -1 ? headline : matches[current] ?? null

    // What sort of thing the selection is, in a word, while something is
    // typed: an answer, a collection, or its provider's kind. Inside a
    // collection or a thing's verbs, what's held already says it.
    readonly property string kind: {
        if (typed === "" || held.length > 0 || !selected)
            return "";
        // One that came to nothing isn't an answer, and says only why.
        if (selected === headline || selected.answered)
            return answer && answer.missed === true ? "" : "answer";
        if (selected.category)
            return "category";
        // A collection's own row has no provider's kind; a shortcut that
        // opens one is still a shortcut.
        if (selected.what)
            return selected.what;
        return selected.opens ? "collection" : "";
    }

    // A collection's members stay out of the main search, but a thing it
    // offers beside them, such as turning Wi-Fi off, is found like any, and
    // so is the collection itself, by its title or any of its words, so
    // typing what it holds goes straight to it.
    // A desktop action another row stands for (Provider.qml's draws) is
    // found only as that row.
    readonly property var standIns: sources.reduce((all, source) => all.concat(source.draws), [])
    // Every source's things, then each collection and category, as one
    // list: what the search finds from, and what keyed, partsOfRows and
    // namedAs are made of. It's joined by hand rather than bound, since a
    // binding subscribes to everything it reads however deep, and every
    // source's things and each collection's note read live state (the
    // machine queue, Niri's focus, the sessions): bound, it was made
    // again whole on each of those with the launcher closed, two thirds
    // of the shell's idle processor (2026-10-29). A change marks it
    // stale; it's joined again as the launcher opens, before anything
    // asks the catalogue from outside, and while open once the changes
    // settle, in one pass, so home, stepping in and a refresh in place
    // always read it whole.
    property var choices: []
    property bool choicesStale: true
    // How many times it's been joined, for the check that a closed
    // launcher joins nothing.
    property int choicesJoined: 0
    // Each source's rows as the last joining made them, by the source.
    property var sourcesJoined: new Map()
    function stale() {
        choicesStale = true;
        // While a kept opening's sources wake, each would join it whole
        // again in its own slice, so it's joined once the last has woken.
        if (open && !waking)
            Qt.callLater(freshen);
    }
    // Takes nothing, as it's queued bare (afterFrame hands its frame's
    // times to what it calls).
    function freshen() {
        freshenAs("joining");
    }
    // A join felt as `felt`: the open handler names its own as its lap
    // (Pacing.lapName), so it isn't added up with a slice's "joining".
    function freshenAs(felt) {
        if (!choicesStale)
            return;
        const began = KeyTimes.now();
        choicesStale = false;
        const out = [];
        // Only the sources whose things changed since are walked again
        // (Joined.js's rowsOf).
        const kept = { before: sourcesJoined, now: new Map() };
        for (const source of sources) {
            for (const row of Joined.rowsOf(source, standIns, kept, withSynonyms))
                out.push(row);
        }
        sourcesJoined = kept.now;
        // One that's no place of its own (`placed: false`), as Notices,
        // whose notices Desktop holds, is never found by its name, though
        // what it holds is (gathering).
        for (const source of collections.filter(one => one.collection.placed !== false))
            out.push(withSynonyms(named(source)));
        for (const source of collections.filter(one => one.collection.placed === false)) {
            const led = ledFound(source);
            if (led !== null)
                out.push(led);
        }
        for (const row of categories)
            out.push(withSynonyms(row));
        choicesJoined += 1;
        choices = out;
        feltSpan(felt, began);
    }

    // Where a collection that's no place of its own leads, as one found row,
    // found by the collection's own words, its name, noun and the names it
    // once had: "notices" and "notifications" find Desktop, where
    // Super+N goes, in For You or among Now's rows, and never by the
    // name it leads to, which that row answers, so there's never two
    // (VKCF3Z, 2026-11-09: a rename never loses a row). It's the leading
    // source's own row, its key and drawer, said where it is, and Return,
    // Tab and Ctrl+] step in as `into` does (`ledBy`, read by `steppedAsLed`).
    function ledFound(source) {
        const name = source.settings.name;
        const { leading, rows } = leadingTo(name) ?? { leading: null, rows: [] };
        const row = rows[rows.length - 1];
        if (row === undefined)
            return null;
        const found = Object.assign({}, row, {
            ledBy: name,
            side: [leading.collection?.title ?? leading.settings.name]
                .concat(rows.slice(0, -1).map(one => one.name)).join(" \u203a "),
            verb: "go to",
            stays: true,
            weight: 1,
            prepared: Fuzzy.kept(""),
            keywords: withSynonyms(named(source)).keywords,
            named: true
        });
        found.run = () => root.into(name);
        return found;
    }

    // A row found for a place that lives deeper, as "notices" finds
    // Now's Desktop inside Now, steps in through the rows above it, by Return, Tab or
    // Ctrl+], so - climbs back out the way it went in. It's asked before
    // the row's own ways in, which it carries from the row it copies.
    function steppedAsLed(row) {
        if (held.length > 0 || row.ledBy === undefined)
            return false;
        root.into(row.ledBy);
        return true;
    }

    // The source that leads a name deeper (`leadsTo`) and the rows it
    // leads through, asked once, or null when none does.
    function leadingTo(name) {
        for (const one of sources) {
            const rows = typeof one.leadsTo === "function" ? one.leadsTo(name) : null;
            if (rows !== null)
                return { leading: one, rows: rows };
        }
        return null;
    }
    readonly property var collections: sources.filter(source => source.collection)

    // Each row by its key, and the rows that are parts of another (`of`
    // names it), such as Slack's theme of Slack, by the key of what they're
    // part of: listed inside it, and found from outside only by a word past
    // its name, so "slack" is Slack and "slack theme" the theme.
    readonly property var keyed: choicesIndexed.keyed
    readonly property var partsOfRows: choicesIndexed.partsOfRows
    // The three made in one walk, each row's name said plainly once for
    // as long as it's there (Joined.js's indexes).
    readonly property var choicesIndexed: Joined.indexes(choices, Rank.plainly, namesPlainly)
    readonly property var namesPlainly: new Map()

    // Whether a part is left out of a search, every word typed only
    // naming what it's part of.
    function partHidden(choice, typedWords) {
        const whole = keyed[choice.of];
        if (!whole)
            return false;
        const named = Fuzzy.words(whole.name);
        return typedWords.every(word => named.some(one => one.startsWith(word)));
    }

    // A spot: a part or a figure a level inside a thing a category holds,
    // a headset's Sample rate or a screen's Colour depth, found from the
    // root by its name, saying where it lives, and Return goes there, the
    // crumbs filled and the spot selected, so ← goes back up through each
    // (Joel, 2026-10-25: "being able to drill right down by typing in the
    // details from a root view that would put me in the hierarchy"). Only
    // what a thing reads or holds is a spot; what it does, such as
    // Disconnect, is said once for each thing and would be found many
    // times over. Made a few seconds after the shell starts and a moment
    // after each closing (spotsLater), and after frames in slices when an
    // opening or a key finds none made yet (spotsBegin), never by a key,
    // of the collections whose things are devices, few and read whole, so
    // a search never reads them again.
    readonly property var spotCollections: ["sound", "bluetooth", "displays", "wifi",
        "keyboard", "cameras"]
    readonly property int spotsFewest: 3
    property var spots: []
    property bool spotsMade: false

    // Each held thing's spots as last made, by where it's held
    // (`computer/sound`, `home/machine:disk`), with how many times its
    // source had changed then (changesIn), so a closing makes again only
    // those whose source changed since. It made all of them each time:
    // Sound's 111 rows on every closing of Joel's, with no change to Sound
    // (2026-11-03). A source that says what its spots are made of, in a
    // `spotsStamp` of its own that a figure moving never changes, as
    // Displays and Wi-Fi do, has them made again only once that changes,
    // so a light or a signal moving remakes nothing as the launcher closes,
    // and their figures a minute later (spotsFreshened), if it stayed
    // closed: closings made Displays' 87 rows and Wi-Fi's 17 to 65 again
    // as Joel went back to typing (2026-11-10), each its lights or its
    // signal read while it showed. A collection made again keeps the spots
    // of each thing whose own stamp holds (Spots.js), where its source says
    // one (spotsStampOf), so a change to one screen or one network makes
    // only its parts: Joel's closing at 14:36 on 2026-11-11 made Displays'
    // 87 rows and Wi-Fi's 17 for a change to one of each. What the last
    // making made and kept, for the closing's report.
    property var spotsKept: ({})
    property var spotsSaid: ({ made: [], kept: [] })

    // An answer's parts are spots too, as Battery's Health is, from the
    // answers a place holds and those home is, such as Disk: asked already
    // as their places are made, so finding them asks nothing more. Each
    // place's collections' spots come before its answers'.
    function spotsFrom(freshening = false, until = Infinity) {
        const kept = {};
        const said = { made: [], kept: [] };
        let short = false;
        const piece = (where, id, make) => {
            const name = Words.of(id).provider ?? id;
            const source = sources.find(one => one.settings.name === name) ?? null;
            const stamp = source !== null ? root.changesIn[name] ?? 0 : -1;
            // A stamp held, as Displays' is, or worked out as it's asked,
            // as Sound's is, since holding it cost each record it heard.
            const told = typeof source?.spotsStamp === "function" ? source.spotsStamp()
                : source?.spotsStamp;
            const shape = source !== null && (told ?? "") !== "" ? told : null;
            const own = typeof source?.spotsStampOf === "function";
            const before = root.spotsKept[where];
            // Closing, its make, where it says one, else any change.
            // Freshening, its figures, as they were when it was last made
            // whole: a source that says neither keeps them, since any
            // change makes it whole as it closes.
            // One its source had said nothing of is never the same once
            // it can be made, whatever its stamp, or it would stay owed
            // and be made again at each answer (spotsOwedBy; Spots.js's
            // late).
            const late = Spots.late(before, one => root.resolved(one) !== null);
            const same = before !== undefined && !late && (freshening
                ? (shape === null || before.shape === shape)
                    && (shape === null && !own || before.figures === stamp)
                : shape === null ? before.stamp === stamp : before.shape === shape);
            // Past a slice's time, left for the next slice (spotsNext),
            // with what it was, if anything.
            if (!same && KeyTimes.now() >= until) {
                short = true;
                if (before !== undefined)
                    kept[where] = before;
                return before ?? { answers: false, spots: [] };
            }
            // A freshening makes a collection whole, so its figures are
            // read again; a closing keeps each thing whose stamp holds.
            const whole = freshening || before === undefined || !own;
            kept[where] = same ? before : Object.assign({ stamp: stamp, shape: shape,
                figures: whole ? stamp : before.figures, from: name, id: id },
                make(whole ? undefined : before, source));
            (same ? said.kept : said.made).push(where);
            return kept[where];
        };
        let out = [];
        for (const shown of categories) {
            const pieces = holdings(shown.category).filter(id => !root.placeNamed(id))
                .map(id => piece(`${shown.category.id}/${id}`, id,
                    (before, source) => root.heldSpots(shown, id, before, source)));
            for (const each of pieces.filter(one => !one.answers))
                out = out.concat(each.spots);
            for (const each of pieces.filter(one => one.answers))
                out = out.concat(each.spots);
        }
        for (const id of Words.home.filter(one => !root.placeNamed(one)))
            out = out.concat(piece(`home/${id}`, id, () => {
                const place = root.resolved(id);
                return { answers: true, unsaid: !place,
                    spots: place && place.answered ? root.answerSpots(place, [place]) : [] };
            }).spots);
        spotsKept = kept;
        spotsSaid = said;
        spotsShort = short;
        return out;
    }

    // Whether the last making left pieces for a later slice.
    property bool spotsShort: false
    property bool spotsSlicing: false
    property int spotsSlices: 0

    // Whether a closing left the spots to make again, until a making ends:
    // one stopped by an opening, as a reopening within half a second of
    // its closing or between the closing's slices stops it, is taken up
    // after the opening's frames (spotsBegin). Nothing took it up while
    // spots had been made once, so a part its daemon served since, as the
    // battery's Health, could stay unfound from the root for the whole
    // opening.
    property bool spotsDue: false
    // Whether a search read the spots before a making ended, so it's said
    // again in place once it does (spotsListedAgain).
    property bool spotsSearchedEarly: false
    // The sources that answered while a making was under way, which may
    // have passed their places already: weighed again as it ends
    // (spotsOwedBy).
    property var spotsOwedWhile: []

    // A place its source had said nothing of when the spots were last made
    // has no parts among them, as Power's has none before the machine
    // daemon first answers, and a making came only with a closing: once
    // its source answered, in an opening or after the closing's making,
    // its parts stayed unfound from the root until the launcher next
    // closed. Battery's Health was unfound on the net in 8 of its 92
    // goes-places runs from 6 to 9 Dec 2026, and in a lab run that held
    // the machine daemon still through a shell's start (9 Dec). So a source
    // answering with such a place, one it can now make, leaves the spots
    // due: made after this opening's frames with the search said again, or
    // while closed as a closing's are. Only such a place does, so a source
    // that answers each second makes nothing more under his keys.
    function spotsOwedBy(name) {
        // A making under way is asked first (Spots.js's owes): the shell's
        // first and an opening's both run before the spots are made or
        // while they're due, and a source answering in one was let go
        // unweighed, its place passed already (round 000087).
        const owes = Spots.owes({ under: spotsSlicing || spotsClosedSlicing,
            stands: spotsMade && !spotsDue }, Object.values(spotsKept), name,
            one => resolved(one) !== null);
        if (owes === "after" && !spotsOwedWhile.includes(name))
            spotsOwedWhile = spotsOwedWhile.concat([name]);
        if (owes !== "now")
            return;
        Report.say(`spots owed by ${name}`);
        // In the journal too, since a report is said only under a test.
        console.info(`launcher: ${name} first said a place after the details were made,`
            + " so they're made again");
        spotsDue = true;
        if (open || opening) {
            spotsSearchedEarly = true;
            spotsBegin();
        } else {
            spotsLater.restart();
        }
    }

    // Weighs again each source that answered while the making just ended
    // was under way.
    function spotsOwedSince() {
        const names = spotsOwedWhile;
        spotsOwedWhile = [];
        for (const name of names)
            spotsOwedBy(name);
    }
    // Every making held where it stands, by a test (holdSpots), so an
    // opening comes before a closing's making and a search before it ends.
    property bool spotsHeld: false
    // A closing's spots held from coming due, by a test (holdSpotsLater).
    property bool spotsLaterHeld: false
    // Whether a making the hold stopped wants taking up once it lets go,
    // so the release takes up only what was asked while held: an
    // opening's, a search's or a slice's.
    property bool spotsRefused: false

    // How many frames a making has waited for the opening's own work
    // since its sources last woke a slice (spotsNext), the slice it last
    // saw, and the most it waits, as openShown waits for its size.
    property int spotsWaited: 0
    property int spotsWakeTurn: 0
    readonly property int spotsWaitedMost: 20

    // The spots, none made yet or left due by a closing, made after frames
    // in slices of the wake's budget, each keeping what those before made,
    // so no key makes them: the first "bat" of a shell's life spent 82 ms
    // making them, every later one 0 to 1 (Y2YBTS's lab, 2026-11-11). A
    // key finds the spots made so far, and the search is said again once
    // they're whole (spotsListedAgain). Only while open, since a closed launcher's frames come
    // at once (afterFrame), so a refresh's search would make them all as
    // the shell starts, reading the places a terminal's ask is still
    // reading cold; closed, spotsLater and the start's timer make them.
    function spotsBegin() {
        if ((spotsMade && !spotsDue) || spotsSlicing || !(open || opening))
            return;
        if (spotsHeld) {
            spotsRefused = true;
            return;
        }
        spotsSlicing = true;
        spotsSlices = 0;
        spotsWaited = 0;
        // Said as it begins, so a check reading the rows made hears a
        // making that's still going, not only one that ended.
        Report.say("spots begun after frames");
        afterFrame(spotsNext);
    }

    function spotsNext() {
        if ((spotsMade && !spotsDue) || spotsHeld || !(open || opening)) {
            spotsRefused = spotsHeld && !(spotsMade && !spotsDue) && (open || opening);
            spotsSlicing = false;
            return;
        }
        // Never in a frame the opening's own work holds, as a reopening
        // soon after a closing makes them then: before an opening asked is
        // drawn and timed, whose frame waits in the same list, or its rows
        // count as the opening's (openDrawn); nor while its fill finds home
        // or its sources wake, whose slices each take half a frame
        // (wakeBudget), so two in one would overrun it. A waking that goes
        // on is waited out whole, each slice it takes counting afresh; a
        // wait that sees nothing move ends at as many frames as openShown
        // waits, so an opening whose handler threw before its frame or its
        // next slice was asked for doesn't keep it asking for more.
        if (wakeTurn !== spotsWakeTurn) {
            spotsWakeTurn = wakeTurn;
            spotsWaited = 0;
        }
        if ((openAsked >= 0 || waking || fillFinding) && spotsWaited < spotsWaitedMost) {
            spotsWaited += 1;
            afterFrame(spotsNext);
            return;
        }
        spots = spotsFrom(false, KeyTimes.now() + wakeBudget);
        spotsSlices += 1;
        if (spotsShort) {
            afterFrame(spotsNext);
            return;
        }
        spotsSlicing = false;
        spotsMade = true;
        spotsDue = false;
        spotsFreshened.restart();
        Report.say(`spots made after frames in ${spotsSlices} slices`);
        // In a frame of its own, since this one spent the budget making.
        afterFrame(spotsListedAgain);
        spotsOwedSince();
    }

    // A search made while the spots were being made found only those made
    // so far, so what's typed is said again in place once they're whole,
    // or a spot made after its key stayed unfound while the letters stood.
    function spotsListedAgain() {
        const searched = spotsSearchedEarly;
        spotsSearchedEarly = false;
        if (searched && open && !asking && Fuzzy.plainly(typed).length >= spotsFewest)
            reshow(held.length);
    }

    // The spots of one thing a place holds: a device collection's, each
    // thing's parts, or an answer's parts. A collection's things are kept
    // from `before`, the last making, while their source's spotsStampOf
    // says the same of each and of where it's said to be.
    function heldSpots(shown, id, before, source) {
        const row = resolved(id);
        let spots = [];
        let things = null;
        if (row && row.from && spotCollections.includes(row.opens)) {
            const all = row.verbs();
            const stampOf = typeof source?.spotsStampOf === "function" ? thing => {
                const stamp = source.spotsStampOf(thing);
                return stamp === null || stamp === undefined ? null
                    : JSON.stringify([shown.name, row.name, thing.name, stamp]);
            } : null;
            things = Spots.eachKept(before?.things, all, stampOf, thing =>
                (thing.verbs ? thing.verbs() ?? [] : []).concat(partsIn(thing))
                    .filter(part => isSpot(part)).map(part => spotOf(part, [shown, row, thing])))
                .kept;
            spots = Spots.spotsOf(all, things);
        }
        const answers = !!row && row.answered === true;
        return { answers: answers, spots: answers ? answerSpots(row, [shown, row]) : spots,
            things: answers ? null : things, unsaid: !row };
    }

    // What's asked whole at the top, by any thing's words: a part named
    // so, as the processor's Cores, is found as that answer, never as a
    // second row beside it.
    readonly property var answerWords: {
        // Read by a part's name, which can be a process's: no prototype, so
        // one named "constructor" is a spot like any other.
        const out = Object.create(null);
        for (const entry of Object.values(Words.things))
            for (const word of entry.answers ?? [])
                out[Fuzzy.plainly(word)] = true;
        return out;
    }

    function answerSpots(said, trail) {
        return (said.verbs ? said.verbs() ?? [] : [])
            .filter(part => isSpot(part) && !answerWords[Fuzzy.plainly(part.name)])
            .map(part => spotOf(part, trail));
    }

    function isSpot(part) {
        return !!part && (part.name ?? "") !== ""
            && (part.figure === true || !!part.targets || !!part.verbs || !!part.nested);
    }

    function spotOf(part, trail) {
        // A place inside another says it: Battery's Health is in Machine,
        // then Power, then Battery.
        const above = trail[0].category
            ? placesAbove(trail[0].category).map(place => place.name ?? place.id) : [];
        const spot = {
            key: `spot:${trail.map(row => steadyId(row)).join("/")}/${steadyId(part)}`,
            name: part.name,
            glyph: part.glyph,
            hue: part.hue,
            graph: part.graph,
            side: above.concat(trail.map(row => row.name)).join(" \u203a "),
            chord: [],
            // Go To, as a window's is, since both take Joel to where it
            // is, and its side already names where (VKCF3Z, 2026-11-07).
            verb: "go to",
            // Where it is, and so where Return goes, by what each step is.
            trail: trail.map(row => steadyId(row)),
            spot: steadyId(part),
            stays: true,
            prepared: Fuzzy.prepare(part.name),
            once: oldNames(part)
        };
        spot.olds = spot.once.length > 0 ? Fuzzy.prepare(spot.once.join(" ")) : null;
        spot.run = () => root.goTo(spot);
        return spot;
    }

    // The spots what's typed names, best first, once it's three letters or
    // more, but for one a row found already says: a thing found at the top
    // is its own row.
    function spotted(letters) {
        spotsBegin();
        if (Fuzzy.plainly(letters).length < spotsFewest)
            return [];
        if (!spotsMade || spotsDue)
            spotsSearchedEarly = true;
        const found = [];
        for (const spot of spots) {
            // By its name, or else by a name it had.
            const byName = Fuzzy.match(spot.prepared, words, false);
            const m = byName.score < 0 && spot.olds ? Fuzzy.match(spot.olds, words, false) : byName;
            if (m.score >= 0)
                found.push({ item: spot.prepared, score: m.score, grade: m.grade, row: spot });
        }
        return Fuzzy.keep(found).map(f => Object.assign({ grade: f.grade, tier: 2 }, f.row));
    }

    // The things what's typed means, from each source that finds by meaning
    // (`meant`), as modules/meaning's does: only ever after everything its
    // letters found, the spots and the collections gathered included, and
    // none of those again, so a guess never hides or outranks a match
    // (Joel, 2026-11-07: "never over truthfulness"). Asked by what a source
    // can do, as Capture asks `takenByText`, since no source is named here.
    function meantBelow(letters, listed) {
        const shown = new Set(listed.map(row => Rank.identity(row)));
        return sources.filter(source => typeof source.meant === "function")
            .reduce((all, source) => all.concat(source.meant(letters, shown)), []);
    }

    // Goes to a spot: from the root into each step of its trail, found again
    // by what it is, then onto the spot itself. A step gone since, such as a
    // headset turned off, stops it where it got to. Each step's row is
    // selected before it's stepped into, and the first step keeps what was
    // typed and selected before it, so - climbs back out
    // through every step and onto the search it came from, as any way in
    // does (Joel, 2026-10-26: every way in climbs back out the same way).
    // The steps are one jump, as Vim's :tag is, so Ctrl+O goes straight
    // back to the search.
    function goTo(spot) {
        oneJump(() => walkTo(spot));
    }

    // Each step's row is found among what the step before offers, never
    // among what's listed, so the steps on the way are passed through:
    // only the last is searched and drawn, and one before it is listed
    // when - climbs back onto it. Listing Landed's 2,600 landings on the
    // way to one took about 40 of To Try's 84 ms Return (2026-11-14).
    function walkTo(spot) {
        // A walk a source begins by itself, as Sound's to a stream it has
        // moved, comes with no key, click or place entered before it, and
        // its first step reads its row's source before anything's held, so
        // each source still waiting to wake follows the open first (a
        // round's finding, 2026-12-08).
        followRest("a walk");
        // Put somewhere from outside, it's no landing a leave guessed.
        guessed = Held.unguessed();
        const came = placeLeft();
        const begun = stepBegun();
        held = [];
        const last = spot.trail.length - 1;
        if (last < 0)
            restart("");
        // Whether what's listed is what the step held offers: only once a
        // step searched, as the last does and a place found deeper does.
        let listed = last < 0;
        for (const [depth, step] of spot.trail.entries()) {
            // From the top, a place or an answer home is, such as Disk;
            // inside a collection, its things and then its parts, as it
            // shows them, so Agents leads on to Quests.
            const from = held.length > 0 ? held[held.length - 1].row.from : null;
            const rows = held.length === 0 ? categories.concat(home())
                : from ? offered.concat(partsOf(from)) : offered;
            const row = rows.find(one => steadyId(one) === step) ?? null;
            const listedAt = listed ? matches.findIndex(one => steadyId(one) === step) : -1;
            if (listedAt >= 0)
                current = listedAt;
            // Where a step passed through stood, for - to stand it there
            // again, since nothing listed it to read it from.
            const stood = listed ? {} : { typed: "", at: Math.max(0, rows.indexOf(row)),
                above: 0 };
            const first = held.length === 0;
            const searchedBefore = root.searched;
            if (row === null || !enter(row, { passing: depth < last, stood: stood, begun })) {
                walkStopped(begun, !listed);
                return;
            }
            listed = depth === last || root.searched !== searchedBefore;
            if (first)
                held = [Object.assign({}, held[0], came)].concat(held.slice(1));
        }
        const at = matches.findIndex(row => steadyId(row) === spot.spot);
        if (at >= 0) {
            current = at;
            list.positionViewAtIndex(at, ListView.Contain);
        }
    }

    // The catalogue (launcher/Catalogue.js): every place and every thing's
    // actions, walked from home by the rows the launcher shows, so what asks
    // from outside does what Return would. Each id is the row's path, its
    // steps' steady ids joined by a "\u203a", which no key holds.
    readonly property string catalogueStep: "\u203a"

    // Set while the catalogue is walked from outside, so a collection that
    // makes its rows only while the launcher is open (Agents) makes them
    // for the walk too.
    property bool cataloguing: false

    // The place a line from outside opened this opening into, by `qs ipc
    // call launcher collection` or the launcher's socket, which any process
    // of the account's can write; empty once it closes. A place that asks
    // its manager as Joel (Passwords) asks as nobody while it's the one
    // told, since only a key niri delivered is surely his.
    property string toldInto: ""

    // The keys the line has taken, the last by name and whether it only
    // moved through the rows (Prompt.qml's), whether keys land on the rows
    // rather than the find, and how many asks to open or walk it came from
    // outside, by its IPC, its socket or the shell, so Asks times a secret ask's line
    // only from one of Joel's own keys: any process of the account's can
    // open it, as niri's chord does.
    readonly property int keysTaken: prompt.keysTaken
    readonly property string keyTaken: prompt.keyTaken
    readonly property bool keyMoved: prompt.keyMoved
    readonly property bool keysOverRows: prompt.overRows
    property int toldFromOutside: 0

    // The rows a terminal's `launcher show` last walked through (`walked`)
    // and listed (`listed`), held a few seconds after it asks, so a
    // provider that reads only while its rows are seen, as Machine reads
    // its daemon and its disks, reads for a terminal with the launcher
    // closed, and the terminal's next ask has the figures (Y2YBTS's
    // review of #2404). Let go once nothing has asked for a while, so a
    // daemon read for one show isn't read for ever.
    property var terminalSees: ({ walked: [], listed: [] })

    Timer {
        id: terminalSeeing

        interval: 3000
        onTriggered: root.terminalSees = { walked: [], listed: [] }
    }

    // A terminal's `launcher find` asks each collection as a key does, but
    // no closing follows it to end their searches, so an answer taken for
    // its words would stand at the next opening for what's typed on from
    // them (ReadyRows.qml's ended). They're ended a moment after it last
    // asked, long past the 300 ms and a qs start it asks again in while
    // an answer is coming, or as the launcher opens, whichever is first.
    // One that fires between two asks of the same find costs that find a
    // search asked again, never a wrong row.
    Timer {
        id: foundResting

        interval: 2000
        onTriggered: root.foundRested()
    }
    function foundRested() {
        for (const source of sources)
            source.searchRests?.();
    }
    function foundRestsNow() {
        if (!foundResting.running)
            return;
        foundResting.stop();
        foundRested();
    }

    function catalogue() {
        cataloguing = true;
        try {
            return catalogueWalked();
        } finally {
            cataloguing = false;
        }
    }

    function catalogueWalked() {
        freshen();
        const out = [];
        const seen = new Set();
        const walk = (rows, above, ids, names, depth) => {
            for (const row of rows.filter(one => Catalogue.listed(one))) {
                const path = ids.concat([steadyId(row)]);
                const id = path.join(catalogueStep);
                if (!seen.has(id)) {
                    seen.add(id);
                    out.push(Catalogue.entry(row, id, names));
                    if (Catalogue.descends(row, depth, above))
                        walk(catalogueHolds(row, above === null || collects({ row: above })),
                            row, path, names.concat([row.name]), depth + 1);
                }
            }
        };
        walk(home(), null, [], [], 0);
        return out;
    }

    // Every row Return does nothing on, and how many rows there were,
    // from home down as stepping in
    // shows them, each with where it sits, for the check that fails any
    // (Joel, 2026-10-26: every row has a Return act). It walks deeper
    // than the catalogue and into each program, window and quest, but not
    // into the long lists, the clipboard's or the emoji, whose rows are
    // all made one way and are proven offscreen.
    readonly property int actlessDeepest: 6

    // Each thing the vocabulary places that is an answer, by its name, as
    // Time, Date and Weather are: its one row is the answer as
    // `resolved` places it, wherever it shows (Joel, 2026-10-28: "we need
    // to not have different versions of these sort of elements"). A part,
    // whose id is its holder's and its own, as a display's Brightness is,
    // shows as its holder makes it, so it isn't one.
    readonly property var answeredThings: {
        const out = {};
        for (const id of Object.keys(Words.things)) {
            const entry = Words.of(id);
            if ((entry.answers ?? []).length > 0 && (entry.in ?? "") !== "" && !id.includes(":"))
                out[entry.name] = id;
        }
        return out;
    }

    // Whether a row bears an answered thing's name without being that
    // thing's own row, which is a surface drawing its own version of it.
    // What an answer holds is its own, as the time's Date is the date
    // where that time is, so it isn't asked of.
    function ownVersion(row, above) {
        const id = answeredThings[row.placed ?? row.name];
        return id !== undefined && above?.answered !== true && row.is !== `answer:${id}`
            && row.key !== `place:${id}`;
    }

    // The kinds made by one component each, by how their rows are keyed,
    // and the component that makes them (docs/design.md, one component per
    // thing): a mail, a meeting, a file, a folder, a site or a Slack
    // conversation row made anywhere but by its component is a version a
    // surface drew of it.
    readonly property var components: [
        { keyed: /^mail:/, made: "mail" },
        { keyed: /^slack:conversation:/, made: "slackConversation" },
        { keyed: /^slack:message:/, made: "slackMessage" },
        { keyed: /^calendar:meeting:/, made: "meeting" },
        { keyed: /^file:/, made: "file" },
        { keyed: /^folder:/, made: "folder" },
        { keyed: /^site:/, made: "site" }
    ]

    // A row of a kind its component makes, made otherwise, or null.
    function uncomposed(row) {
        const kind = components.find(one => one.keyed.test(row.key ?? ""));
        return kind && row.component !== kind.made ? kind.made : null;
    }

    function actless() {
        const out = [];
        const own = [];
        const loose = [];
        let composed = 0;
        // Every step whose first row is a copy where more is held, which
        // docs/design.md's Return rule never allows ("Copy is never the
        // first row of a step, unless it's the only one, and is always the
        // last"; Joel, 2026-10-28: "the copy at the top of most screens is
        // confusing").
        const copyFirst = [];
        // Every row whose Return steps in over an act of its own, where the
        // step doesn't lead with that act, so it couldn't be chosen inside
        // (Joel, 2026-10-28: "enter is supposed to be the default action,
        // but that means that action should be selectable within").
        const skipped = [];
        // What each row's drawer would show beside the row's own words, so
        // a check can judge for itself that none only repeats its row.
        const drawers = [];
        // Every row holding something for the drawer, though it isn't a
        // thing, so the drawer never shows it: a maker that forgot to mark
        // its thing, or words with nowhere to be read (VKCF3Z, 2026-10-29:
        // a row gets no drawer unless it's one of the kinds).
        const undrawn = [];
        const seen = new Set();
        const walk = (rows, above, ids, names, depth) => {
            for (const row of rows.filter(one => !!one && (one.name ?? "") !== "")) {
                const path = ids.concat([steadyId(row)]);
                const id = path.join(catalogueStep);
                if (!seen.has(id)) {
                    seen.add(id);
                    if (!Catalogue.acts(row))
                        out.push({ id, words: row.name, in: names.join(" \u203a ") });
                    if (ownVersion(row, above))
                        own.push(`${names.concat([row.name]).join(" \u203a ")}`
                            + ` (${row.is ?? row.key})`);
                    const kind = uncomposed(row);
                    if (kind !== null)
                        loose.push(`${names.concat([row.name]).join(" \u203a ")}`
                            + ` (${row.key}, not made as a ${kind})`);
                    else if (row.component)
                        composed += 1;
                    const drawn = drawerOf(row);
                    if (drawn)
                        drawers.push({
                            in: names.concat([row.name]).join(" \u203a "),
                            row: [row.name, row.side, row.note]
                                .map(words => String(words ?? "").trim()),
                            title: String(drawn.title ?? "").trim(),
                            // The moment's plate says its words and its
                            // facts, in groups, as a thing's says its own.
                            body: String(drawn.body ?? drawn.say ?? "").trim(),
                            facts: (drawn.facts ?? []).concat(...(drawn.groups ?? []))
                                .filter(fact => fact).length,
                            picture: (drawn.picture ?? "") !== ""
                        });
                    // A plated row, Now at home, and a place naming what
                    // it holds have a drawer as a thing does (drawerOf).
                    if (!drawable(row)
                        && (!!row.drawer || (row.reads ?? "") !== ""
                        || (row.picture ?? "") !== ""))
                        undrawn.push(`${names.concat([row.name]).join(" \u203a ")}`
                            + ` (${row.key ?? row.is})`);
                    const deeper = depth < actlessDeepest
                        && !(row.opens && Catalogue.long(row.opens));
                    const inside = deeper
                        ? catalogueHolds(row, above === null || collects({ row: above })) : [];
                    if (inside.length > 1 && copying(inside[0]))
                        copyFirst.push({ id, words: row.name, in: names.join(" \u203a ") });
                    if (inside.length > 0 && stepsOver(row)
                        && !Catalogue.saysAct(inside[0], verbOf(row).toLowerCase()))
                        skipped.push({
                            id,
                            words: `${row.name} (${verbOf(row)}, led by ${inside[0].name})`,
                            in: names.join(" \u203a ")
                        });
                    // A row whose Return does one of its acts holds that
                    // act in its step too, so it can be chosen there.
                    if (deeper && row.returns
                        && !inside.some(one => one.key === row.returns.key))
                        skipped.push({
                            id,
                            words: `${row.name} (${verbOf(row)}, not held inside)`,
                            in: names.join(" \u203a ")
                        });
                    walk(inside, row, path, names.concat([row.name]), depth + 1);
                }
            }
        };
        walk(home(), null, [], [], 0);
        // How many it walked too, so a check that finds none knows it
        // looked.
        return { walked: seen.size, rows: out, ownVersions: own, copyFirst, skipped,
            uncomposed: loose, composed: composed, drawers, undrawn };
    }

    // Whether Return on a row steps in where the row has an act of its own
    // it would otherwise do, which the step must then lead with: not a
    // copy, which comes after the acts, nor a row that only steps in, asks
    // first or asks for words.
    function stepsOver(row) {
        const verb = verbOf(row).toLowerCase();
        // A row with no act of its own, as a place or a group, steps over
        // nothing: stepping in is all its Return does.
        return !!row.run && stepsIn(row) && !leadsElsewhere(row) && !row.confirm && !row.given
            && !["", "more", "see all", "copy", "close"].includes(verb);
    }

    // Whether a row is an act of copying, as a step's Copy is, rather than
    // a value that copies what it says. One marked `use` is what its thing
    // is for, so it leads, as an entry's Copy the Password does (design.md).
    function copying(row) {
        return !!row && row.figure !== true && !row.answered && verbOf(row) === "copy"
            && /^copy\b/i.test(row.name ?? "") && row.use !== true;
    }

    // What a row holds as `enter` shows it stepped into: from home or a
    // collection (`things`), what can be done to it, then its parts, a
    // collection's own among them, as a step into it lists them (Agents'
    // Quests, Jobs, Runs and AI spend); from a thing's own verbs,
    // what each is done to. One whose rows can't be made out of the
    // launcher's step holds nothing here.
    function catalogueHolds(row, among) {
        try {
            const things = asThing(row, among);
            const making = things ? row.verbs : row.targets;
            const made = making ? making() ?? [] : [];
            const own = things || copiesOnly(row) ? led(row, made) : made;
            const places = things && row.from ? partsOf(row.from) : [];
            return things ? own.concat(places, partsIn(row)) : own;
        } catch (error) {
            return [];
        }
    }

    // The rows an id is the path to, from home (`path`), and whether it
    // names them all (`whole`), or only those found before a step that
    // names nothing.
    function catalogued(id) {
        let rows = home();
        let things = true;
        const path = [];
        for (const step of String(id).split(catalogueStep)) {
            // One held still is found too, so a walk to it is refused with
            // why, as a terminal's do is, rather than said missing; never
            // one gone, as no listed row is, nor held (Arming.holdsStill).
            const row = rows.find(one => (Catalogue.listed(one) || Arming.holdsStill(one))
                && steadyId(one) === step) ?? null;
            if (row === null)
                return { path, whole: false };
            path.push(row);
            rows = catalogueHolds(row, things);
            things = collects({ row: row });
        }
        return { path, whole: path.length > 0 };
    }

    // Does what an id names, as asked from outside, saying what it did: a
    // place opens, an action is done, and one that ends something is shown
    // ready, selected, for Joel's own Return. Said in the journal too, as
    // the launcher's picks are.
    function catalogueRun(id, words) {
        cataloguing = true;
        // A walk from outside is an ask from outside, so no key of Joel's
        // read before it times a secret ask's line it lands on (Asks.qml).
        toldFromOutside += 1;
        try {
            return catalogueRunWalked(id, words);
        } finally {
            cataloguing = false;
        }
    }

    // Opens Agents' talk to whom `said` names, as `qs ipc call launcher talkTo`
    // asks, the way a cell on the realm's map does (XUBK2E, 2026-11-15
    // [2b5c927a]): a session's own Talk, its field asking as Return on its
    // row leaves it, so nothing goes until Joel types and presses Return; the
    // void's line, as its Talk opens it; and for a network, which serves no
    // Talk, Agents, its foot saying once that it didn't talk and why. Only the
    // first word said names anyone (TalkTo.js), so nothing else said is ever
    // typed into the field. Says what it did as JSON, as run does, nobody
    // here as an id the catalogue hasn't. It opens only from closed, and
    // what it opens holds Joel's first keys back (inUse, Prompt.qml's
    // linked), as a link from a page must.
    function talkTo(said) {
        const agents = collections.find(one => one.settings.name === "agents") ?? null;
        const talk = agents ? agents.talkFor(said) : null;
        const whom = talk?.whom ?? { to: "none", said: String(said ?? "") };
        // A link is a page's words, so its line says whom by kind with reports off.
        console.info("launcher: asked from outside to talk to "
            + ActsSaid.whomShown(whom, Options.reports));
        if (whom.to === "none")
            return { error: `the launcher has nothing called ${whom.said}` };
        if (inUse())
            return inUseSaid;
        if (whom.to === "void") {
            talkLine.openLinked();
            return { done: true, said: talk.act.name };
        }
        if (whom.to === "network") {
            const leadless = agents.leadless();
            toldThat(leadless.what, leadless.why);
            into("agents");
            prompt.linked();
            return { done: false, said: `${leadless.what}: ${leadless.why}` };
        }
        into("agents");
        ask(talk.act);
        prompt.linked();
        return { done: true, said: `${talk.act.name} \u203a ${talk.act.chip}` };
    }

    // Opens Start New Work's From a Link, its field holding the words a mycelium: link offers, as
    // `qs ipc call launcher newWork` asks (mycelium-link's sprout), the way the realm's map offers
    // work from a cell. The foot says a page offered it, and from which session by its quest's
    // name where one here has that address; any other is let go (Agents' newWorkFor). It starts
    // nothing: the line holds Joel's first keys back, waits on one typed before Return, and
    // takes Return only with the caret at the words' end, where he's read to (Prompt.qml's
    // linked), and the act starts only on his own Return (Sprouting.fromJoel), so no walk or
    // second link can start it. Like talkTo, it does nothing over a launcher in use, not even
    // forget how his last start went. Says what it did as JSON, as talkTo does. `on` says where
    // the page would start it, "cloud" or a machine by its name, which the act's name says and
    // its Return asks; left out, the node places it as any start.
    function newWork(words, from, on) {
        if (inUse())
            return inUseSaid;
        const agents = collections.find(one => one.settings.name === "agents") ?? null;
        const offer = agents ? agents.newWorkFor(words, from, on ?? "") : null;
        // A link names the session it's from, so with reports off its address is counted, as
        // talkTo's is (ActsSaid.whenceShown).
        const whence = ActsSaid.whenceShown(offer?.from?.address, Options.reports);
        console.info("launcher: asked from outside to start new work, "
            + (offer === null ? "offering no plain words" : whence));
        if (offer === null)
            return { error: "the link offered no plain words to start new work with" };
        const told = toldWhence(offer.said);
        into("agents");
        ask(offer.act, offer.words);
        prompt.linked(true);
        // The foot itself, to say again with its colours, and as words, to know it's said.
        offerHeld = { depth: held.length, foot: told, told: JSON.stringify(told) };
        offerFoot = told;
        return { done: true, said: `${offer.act.name} \u203a ${offer.words}`,
            from: offer.from?.address ?? null };
    }

    // Goes to the session `said` names, as `qs ipc call launcher goTo` asks, the way a notice's
    // Go To does for the session that sent it (mycelium-link's `go` step): its window raised,
    // or one opened on it where it has none, held, hosted or on another machine, woken first
    // where it's parked (Agents' goToFor). Only the first word said names one, and nothing is
    // typed or sent. Like talkTo, it does nothing over a launcher in use, which an open act has
    // closed before its link reaches here. A session no longer here opens Agents, its foot
    // saying so once, so a notice from an ended one never goes nowhere unsaid, and so does one
    // it can't go to, as one on another machine no holder keeps (toldHere). Says what it did
    // as JSON, as talkTo does. Not goTo, which is a spot's within the launcher.
    function goToCell(said) {
        const agents = collections.find(one => one.settings.name === "agents") ?? null;
        console.info("launcher: asked from outside to go to "
            + Presented.typedShown(String(said ?? ""), Options.reports));
        if (inUse())
            return inUseSaid;
        const going = agents ? agents.goToFor(said) : null;
        if (going === null) {
            const gone = goneSaid();
            toldGone();
            return { done: false, said: `${gone.gone}: ${gone.why}` };
        }
        // Agents opened the launcher to say why as it was refused (refusedGoing), so only
        // the why it gave is answered here.
        if (!going.went)
            return { done: false, said: going.why };
        return { done: true, said: String(going.session.title ?? "") };
    }

    // Opens Agents on the Carry Home of the session `said` names, selected, as `qs ipc call
    // launcher carryTo` asks, the way Carry It Home on a room's cell on the realm's map does
    // (mycelium-link's `carry` step): stepped into its row as the right arrow on each row above
    // would step, so - climbs back out the same way. It carries nothing: the act is his own
    // Return's on that row, which what a link opens holds until he's typed a key (Prompt.qml's
    // linked) and which carries only from him (CarryBack.carry's own), so a page can put the act
    // under his hand and no more. Only the first word said names one (Agents' carryWalk). A
    // session no longer here opens Agents saying so, as goToCell does, and so does one with no
    // Carry Home a walk could open, as one running here, one the daemon can't name this machine
    // for or one whose act no step lists (CarryBack.walkedTo), in the act's own words, never the
    // link's, so his click never goes nowhere unsaid. Like talkTo, it does nothing over a launcher
    // in use. Says what it did as JSON, as talkTo does.
    function carryTo(said) {
        const agents = collections.find(one => one.settings.name === "agents") ?? null;
        console.info("launcher: asked from outside to show the carry home of "
            + Presented.typedShown(String(said ?? ""), Options.reports));
        if (inUse())
            return inUseSaid;
        const walk = agents ? agents.carryWalk(said)
            : { session: null, rows: [], spot: "", unlisted: false };
        if (walk.session === null) {
            const gone = goneSaid();
            toldGone();
            return { done: false, said: `${gone.gone}: ${gone.why}` };
        }
        if (walk.rows.length === 0) {
            const none = agents.carryless(walk.unlisted === true);
            toldThat(none.what, none.why);
            intoAgentsToTell();
            prompt.linked();
            return { done: false, said: `${none.what}: ${none.why}` };
        }
        // Walked as showNetwork walks, since Agents makes the rows a step finds only while
        // the launcher is open or walked from outside.
        const trail = ["collection:agents"].concat(walk.rows.map(row => steadyId(row)));
        cataloguing = true;
        try {
            freshen();
            open = true;
            goTo({ trail: trail, spot: walk.spot });
        } finally {
            cataloguing = false;
            // Held whatever the walk did, once it has opened the launcher.
            if (open)
                prompt.linked();
        }
        const named = walk.rows.map(row => row.name).join(" \u203a ");
        if (!Reached.reached(held.map(step => steadyId(step.row)), trail))
            return { done: false, said: `${named} didn't open` };
        // The act's row may come a read later, so the cursor lands on it then.
        landOn = row => steadyId(row) === walk.spot;
        landed();
        return { done: true, said: `opened ${named} \u203a ${Words.name("verb:agent:carry")}` };
    }

    // Opens the launcher on Agents to say what's held for its next opening, a Go To's why it
    // couldn't go (Sessions.goTo, said by Agents' refusedGoing), with Joel's first keys held back,
    // as toldGone does: every act shuts the launcher before it runs, and a link comes with it
    // shut, so the why would otherwise wait until he next opened it himself. Over a launcher
    // in use it says nothing (inUse), the foot having said it. Whether it said so.
    function toldHere() {
        if (inUse())
            return false;
        intoAgentsToTell();
        prompt.linked();
        return true;
    }

    // Opens Agents to say why, drawn from what was kept where it can be, as
    // its chord draws it (intoKept), since only a why is said and nothing
    // steps on into it. Opened whole, home's sources made their rows behind
    // it: Joel's three openings into Agents from an ask, 18:50 to 18:59 on
    // 2 December, came 148 to 160 ms from it, 109 to 128 ms of it settling.
    // Where it can't be drawn as kept, the journal says why and it opens
    // whole, as a chord does.
    function intoAgentsToTell() {
        const asked = !open && !opening && openAsked < 0;
        if (asked)
            askedToOpen();
        if (open || opening || !intoKept("agents"))
            into("agents");
        if (asked)
            askDone();
    }

    // What a Go To whose session isn't held says, `{ gone, why }` (Looks.goneWords), whichever
    // key asked: where it's `moved`, a look's session still held on another quest, that it
    // has moved on; else, while no session here was heard yet (Sessions' heard), that it
    // isn't heard yet, since "ended" is then said on no evidence, a link's Go To, a carry
    // and a look's Go said it there as a row's own Go To once did (#9196's round); else that
    // it has ended.
    function goneSaid(moved) {
        const unheard = moved !== true && !Sessions.heard;
        return Looks.goneWords(Words.of("verb:notice:goTo").said,
            unheard ? "unheard" : moved === true);
    }

    // Says a Go To's session is no longer here, in a notice's Go To's own words, and gives
    // who heard it, by the one rule for an act that did nothing (toldNothing): shut, the
    // launcher opens on Agents to say it with Joel's first keys held back (Prompt.qml's
    // linked), as one he didn't open himself. goToCell's and carryTo's, which a link asks
    // and which answer a launcher in use before they reach here (inUse), and a session's
    // own Go To made before it was heard, which runs once the launcher has shut: a key he
    // pressed himself, so over a launcher he has opened again by then the foot says it
    // once and nothing he typed or selected moves, and over his talk line it waits for his
    // next opening. Asking inUse itself, it threw his word away there, only the journal
    // hearing (Y2YBTS's ruling, 2026-12-10 [fd69d5aa]). Who hears is decided before the
    // word is told, and it is told only where he hears it (Reached.saidAt): a late word
    // takes his foot only where the press was his own and the launcher up is one he
    // opened. As an act asked from outside runs, its walk is told why and nothing is said
    // to him or opens, whether or not he has the launcher up by then; told first, a
    // program's Go To run late wrote on a foot he had opened since. Over a launcher that
    // isn't his yet, one a link opened in the gap with no key of his taken since
    // (Prompt.qml's returnWaits), the word waits for his next opening and that foot
    // stands; told first, it took the place of what the foot said of the link (the same
    // owner's ruling, 2026-12-10 [fe2dd214]). A look's Go To asks this too, and a look
    // whose copy couldn't be written the rule beneath it (toldNothing), each run late as
    // this is (the same owner's ruling, 2026-12-10 [0410d3a1]). A late press is run on
    // niri with the rows that wait for the launcher to be gone held (holdGone), each way
    // its word can go (tests/agents-on-niri-test.py); the rule's rows and these
    // functions' source rows hold the rest (tests/mycelium-links-open-in-the-launcher.sh).
    function toldGone(moved) {
        const gone = goneSaid(moved);
        return toldNothing({ told: failedWords(gone.gone, gone.why), loose: true,
            about: gone.gone, failed: true }, gone.why, gone.gone);
    }

    // Tells the word of an act that did nothing, `tell` (its `told`, whether `loose`
    // and what it's `about`, as tellOnOpen takes them, `failed` where it says a
    // failure), to whoever hears it and nobody else, and gives who heard: who hears is
    // asked first, `why` it did nothing or `what` it was the word a walk is told. An
    // act run at once in the launcher up is his answer to it, so that launcher is his
    // whoever opened it: a click takes no key, and judged a link's still, a look's Open
    // clicked there shut the launcher on a press that showed and said nothing (#9498's
    // round).
    function toldNothing(tell, why, what) {
        const hears = hearsNothing(why, what, prompt.returnWaits && !actsNow);
        wordTold(Reached.saidAt(hears.by), tell);
        return heardBy(hears);
    }

    // Tells `tell` (toldNothing's) `where` he hears it (Reached.saidAt): as the launcher
    // is or comes open, as any word told is, a failure's outranking an operator's
    // (failedNow); at the next opening a key of his makes, the foot left as it stands
    // (toldForHim); or nowhere.
    function wordTold(where, tell) {
        if (where === "open") {
            if (tell.failed === true)
                failedNow();
            tellOnOpen(tell.told, tell.loose, tell.about);
        } else if (where === "next") {
            // No walk's word is said to him (Reached.saidAt), so none comes
            // here; were one to, it waits for no opening, as any walk's.
            toldForHim = ToldShut.toldShut(toldForHim,
                ToldShut.tell(tell.told, tell.loose, tell.about, Date.now()), walking);
        }
    }

    // What waits for the next opening a key of his makes, as tells (ToldShut.tell):
    // the word of a press of his that did nothing over his talk line or a launcher
    // that wasn't his yet. An opening a link makes, or one the launcher makes to say
    // another word, leaves it kept and says its own: said then, a link's opening spent
    // the word on a foot whose keys were still held from him (Y2YBTS's ruling,
    // 2026-12-10 [0410d3a1]). His chord's opening takes it in with what else waits
    // (hisToTell), to lapse as any tell does.
    property var toldForHim: []
    // Takes what waits for an opening of his own in with what waits for any, as his
    // chord asks the launcher open from shut: toggle's and a place's, the two his keys
    // make, down the socket launcher-say writes and by the IPC words it falls back to.
    // Asked by the IPC words alone at first, no chord of his reached it and the word
    // was never said (#9498's round). One that finds the launcher up leaves it kept,
    // and once taken in it waits as any word does: an opening of his shut unread
    // leaves it for whichever opening comes next.
    function hisToTell() {
        if (open || opening || toldForHim.length === 0)
            return;
        console.info(`launcher: ${toldForHim.length} kept for an opening of his own taken in`);
        toldOnOpen = ToldShut.joined(toldOnOpen, toldForHim);
        toldForHim = [];
    }

    // Decides who hears that an act did nothing, and says which, for a
    // caller whose word is told already: one that couldn't go, whose why
    // Agents' refusedGoing tells first (Now.qml's goToCell), on the foot
    // where the launcher is open, under a walk too, as a refusal's word
    // is, and kept for the next opening where it isn't; this says nothing
    // itself. A teller that asks first tells by toldNothing, which gives
    // the rule whether the launcher up is his. The order and the word a walk is
    // told are Reached.heard's, held there by its own rows: an act asked
    // from outside has its walk told `why`, or `what` it was where no why
    // is said, since a walk told nothing reads as done, and nothing stays
    // or opens, and one with no word at all is said in the journal, by
    // the act asked, never its words; a launcher up or
    // still opening stays, its foot saying it (stayUp, which the next
    // Return clears before its act, so one asked with no Return read
    // keeps nothing); over his talk line alone nothing opens and the word
    // waits for his next opening; shut, it opens on Agents to say it, his
    // first keys held back. One rule for
    // a Go To that found no session, one that couldn't go, and a
    // copy that couldn't be written (Now.qml): kept apart there, a walk
    // over his talk line was answered done for a look that opened nothing
    // (#9452's round; Y2YBTS's ruling, 2026-12-10 [1c1cdd1f]).
    function heardNothing(why, what) {
        return heardBy(hearsNothing(why, what, false));
    }

    // Who hears that an act did nothing, as the launcher stands now (Reached.heard's
    // answer), `linked` where its teller says whether the launcher up is his yet.
    function hearsNothing(why, what, linked) {
        return Reached.heard({ walking, late: walkedLate, why, what, open, opening,
            talk: talkLine.up, linked });
    }

    // Does what who `hears` (hearsNothing's) asks of the launcher, and gives who. No check
    // runs the unworded arm: every caller's words come from the words file, so it takes
    // both edited away to reach it.
    function heardBy(hears) {
        if (hears.by === "walk" || hears.by === "late") {
            walkRefused(hears.word);
        } else if (hears.by === "unworded") {
            // Its walk answers done, so the journal alone says it did nothing.
            console.warn(`launcher: ${walkAsked}, asked from outside, did nothing and had `
                + "no word to tell its walk, which answers done");
        } else if (hears.by === "stayed") {
            stayUp();
        } else if (hears.by === "opened") {
            // Opened by the launcher, not by him: his first keys are held as a link's are.
            intoAgentsToTell();
            prompt.linked();
        }
        return hears.by;
    }

    // Whether Joel has the launcher or the void's line up, which a mycelium: link, asking
    // talkTo, goToCell, carryTo, showNetwork, showMachine, showCode or showLook, never opens over: what he's
    // typed, and where he is, stay as they are, and the link opens nothing (ISXEG8's ruling,
    // 2026-11-15 [dd375f5e]). A link opens either only from closed, holding his first keys
    // back (Prompt.qml's linked). One still opening counts, since open is set only once its
    // first frame is drawn, and his keys are already the launcher's before then.
    function inUse() {
        return open || opening || talkLine.up;
    }
    readonly property var inUseSaid: ({
            done: false,
            said: "the launcher is in use, so the link opened nothing"
        })

    // Opens Agents' Networks on the row of the network `said` names, selected, as `qs ipc call
    // launcher network` asks, the way a network on the realm's map does (XUBK2E, 2026-11-15
    // [2b5c927a]): stepped into as Return on Networks, and on the fold it's under, would step,
    // so - climbs back out the same way. Only the first word said names one (Agents'
    // networkWalk). Says what it did as JSON, as talkTo does, a name no network has as an id
    // the catalogue hasn't, opening nothing.
    function showNetwork(said) {
        const agents = collections.find(one => one.settings.name === "agents") ?? null;
        const walk = agents ? agents.networkWalk(said) : { name: String(said ?? ""), rows: [] };
        console.info("launcher: asked from outside to show the network "
            + Presented.typedShown(walk.name, Options.reports));
        if (walk.rows.length === 0)
            return { error: `the launcher has nothing called ${walk.name}` };
        if (inUse())
            return inUseSaid;
        // Walked as the catalogue's run walks a place, since Agents makes the rows a step
        // finds only while the launcher is open or walked from outside.
        const trail = ["collection:agents"].concat(walk.rows.slice(0, -1).map(row => steadyId(row)));
        const spot = steadyId(walk.rows[walk.rows.length - 1]);
        cataloguing = true;
        try {
            freshen();
            open = true;
            goTo({ trail: trail, spot: spot });
        } finally {
            cataloguing = false;
        }
        prompt.linked();
        if (!Reached.reached(held.map(step => steadyId(step.row)), trail))
            return { done: false, said: `${walk.name} didn't open` };
        // Its row may come a read later, so the cursor lands on it then.
        landOn = row => steadyId(row) === spot;
        landed();
        return { done: true, said: `opened ${walk.rows.map(row => row.name).join(" \u203a ")}` };
    }

    // Opens Machines on the row of the machine `said` names, selected, as `qs ipc call launcher
    // machine` asks, the way a machine's Open in the Launcher on the system page does: its
    // row's own acts, Start a Session Here and Update It, are Joel's to pick there, since a page
    // can't act (BMDYSH and XUBK2E, 2026-11-17). Only the first word said names one. A name
    // no node lists, as every other machine is just after the shell starts and before its
    // nodes answer, opens Machines with its foot saying so, as goToCell does for a session
    // gone, so Joel's click never goes nowhere unsaid. The foot's words are Machines' own,
    // never the name, so a page can't put words of its choosing in the launcher. Says what
    // it did as JSON, as talkTo does: "opening", since the row is landed on once Machines
    // lists it. A miss isn't landed on later, when the node lists it: by then Joel's keys
    // may be moving the cursor, and a row jumping under them would take his place.
    function showMachine(said) {
        const machines = collections.find(one => one.settings.name === "machines") ?? null;
        if (machines === null)
            return { error: "the launcher has no Machines" };
        const { name, key } = machines.linked(said);
        console.info("launcher: asked from outside to show the machine "
            + Presented.typedShown(name, Options.reports));
        if (inUse())
            return inUseSaid;
        if (key === null) {
            const words = Words.of("machines").said ?? {};
            toldThat(words.unlisted ?? "", words.unlistedWhy ?? "");
            into("machines");
            prompt.linked();
            return { done: false, said: `${words.unlisted ?? ""}: ${words.unlistedWhy ?? ""}` };
        }
        intoOn("machines", machines.lands(key));
        prompt.linked();
        return { done: true, said: `opening Machines \u203a ${name}` };
    }

    // Opens For You on the row of the look `said` names, selected, as a mycelium:look/ link
    // from a live site asks: the page draws the look whole and hands it here, so Joel's press
    // on the row's own choices is the answer, never the page's (1HE06W, 2026-11-25
    // [b410e73c]). Only the first word said names one. Walked as showNetwork walks, since a
    // look stands in For You, in To Look At, in To Read or in History as it goes (Now.qml's
    // lookPlace). A look For You doesn't hold, settled since or never left on this machine,
    // opens For You with its foot saying so, as showMachine does, so his click never goes
    // nowhere unsaid; the words are For You's own, never the id, so a page can't put words
    // of its choosing in the launcher. Says what it did as JSON, as talkTo does.
    function showLook(said) {
        const now = collections.find(one => one.settings.name === "on") ?? null;
        if (now === null)
            return { error: "the launcher has no Now" };
        const id = String(said ?? "").trim().split(/\s+/)[0];
        console.info("launcher: asked from outside to show the look "
            + Presented.typedShown(id, Options.reports));
        if (inUse())
            return inUseSaid;
        const words = Words.of("on:waiting").said ?? {};
        const found = id === "" ? null : now.lookPlace(id);
        if (found === null && id !== "" && !now.looksAnswered) {
            // The stream hasn't told the looks yet, as just after the shell
            // starts, so For You opens saying so and the look is judged once
            // they're told (lookLinkHeard), never said unheld before it's known.
            const wanted = row => steadyId(row) === `on:look:${id}`;
            // Told before intoOn, which opens a launcher For You isn't kept
            // in at once, so the opening says it beside what was told while
            // shut (sayTold) rather than over it; kept, to be taken back
            // alone (#6583's stack round, 90).
            const told = toldWhence(words.unheard ?? "");
            intoOn("forYou", wanted);
            // After intoOn, which lets any waiting look go.
            lookLanding = { id: id, wanted: wanted, told: told };
            now.awaitLook(id);
            lookUnheard.restart();
            prompt.linked();
            return { done: true, said: words.unheard ?? "" };
        }
        if (found === null) {
            toldThat(words.unlisted ?? "", words.unlistedWhy ?? "");
            into("forYou");
            prompt.linked();
            return { done: false, said: `${words.unlisted ?? ""}: ${words.unlistedWhy ?? ""}` };
        }
        const place = walkToLook(now, id, found);
        prompt.linked();
        if (!Reached.reached(held.map(step => steadyId(step.row)), place.trail))
            return { done: false, said: "the look didn't open" };
        // The look's own id ends it, so a reply says which look it walked to,
        // not only the places walked through.
        const walked = held.map(step => step.row.name).concat([`look ${id}`]);
        return { done: true, said: `opened ${walked.join(" \u203a ")}` };
    }

    // Walks to the look `id` For You holds, `found` where it stood before
    // opening, and lands on its row, giving the place it walked: worked out
    // again once open, since opening splits the looks again and one may
    // have moved from To Look At to For You itself.
    function walkToLook(now, id, found) {
        let place = found;
        cataloguing = true;
        try {
            freshen();
            open = true;
            place = now.lookPlace(id) ?? found;
            goTo(place);
        } finally {
            cataloguing = false;
        }
        // Its row may come a read later, so the cursor lands on it then.
        landOn = row => steadyId(row) === place.spot;
        landed();
        return place;
    }

    // Judges the look a link named before the stream told the looks, now
    // that it has, while the link still waits: walked to where For You
    // holds it, or said unheld. It waits by its own record, never by the
    // landing, which a refresh of For You or its opening from a kept place
    // lets go, and which landing on the row itself ends, so the link was
    // dropped unsaid (#6583's second review). A key pressed since lets it
    // go, the cursor being his (keyPressing), as the launcher shutting
    // does; so nothing's done then. Told while an opening from a kept place
    // still draws, `open` not yet set, it's judged once it is (onOpenChanged),
    // rather than let go with the foot still promising the walk (#6583's
    // stack round, 82). Only the link's own word is taken back, and one
    // saying the look is unheld said beside the rest, since the foot may
    // say what was told while shut with it (#6583's stack round, 90).
    function lookLinkHeard(id) {
        if (lookLanding === null || lookLanding.id !== id)
            return;
        if (!open && opening) {
            lookUnheard.stop();
            lookLanding = Object.assign({}, lookLanding, { heard: true });
            return;
        }
        if (landOn === lookLanding.wanted)
            landOn = null;
        const told = lookLanding.told;
        lookLanding = null;
        lookUnheard.stop();
        untell(told);
        const now = collections.find(one => one.settings.name === "on") ?? null;
        if (!open || now === null)
            return;
        const found = now.lookPlace(id);
        if (found === null) {
            const words = Words.of("on:waiting").said ?? {};
            toldBeside(words.unlisted ?? "", words.unlistedWhy ?? "");
            return;
        }
        walkToLook(now, id, found);
    }

    // Opens Code on a repository's row by its key, selected, as a
    // mycelium:repository/ link from Code's page asks: it runs nothing, and a
    // key no row has opens Code saying so in the foot, never a guess
    // (Y2YBTS, 2026-11-20 [423fc9fa]).
    function showCode(said) {
        const code = collections.find(one => one.settings.name === "code") ?? null;
        if (code === null)
            return { error: "the launcher has no Code" };
        const { key, row, unlisted } = code.linked(said);
        console.info("launcher: asked from outside to show the repository "
            + Presented.typedShown(key, Options.reports));
        if (inUse())
            return inUseSaid;
        if (unlisted) {
            const words = Words.of("code").said ?? {};
            toldThat(words.unlisted ?? "", words.unlistedWhy ?? "");
            into("code");
            prompt.linked();
            return { done: false, said: `${words.unlisted ?? ""}: ${words.unlistedWhy ?? ""}` };
        }
        codeLanding = code.lands(row);
        intoOn("code", codeLanding);
        // Judged again once Code's watch answers whole, as a link followed
        // with the launcher shut is judged before that watch begins.
        code.awaitLink(row);
        prompt.linked();
        return { done: true, said: `opening Code \u203a ${key}` };
    }

    // Says a link's repository unlisted once Code's rows, read whole after
    // it landed, lack it, while the landing still waits, so Joel's click
    // never goes nowhere unsaid. A key pressed since let the landing go,
    // and the cursor is his, so nothing's said then; nor once another
    // landing took its place, which is that one's to say.
    function codeLinkMissed() {
        if (landOn === null || landOn !== codeLanding)
            return;
        landOn = null;
        codeLanding = null;
        const words = Words.of("code").said ?? {};
        toldThat(words.unlisted ?? "", words.unlistedWhy ?? "");
    }

    function catalogueRunWalked(id, words) {
        freshen();
        const walked = catalogued(id);
        if (!walked.whole) {
            // A step missed under one held still, as an ask's Release It
            // under the row a share hides, which holds no acts, is refused
            // for it, saying why, rather than said gone, as it isn't.
            const stillOn = heldWhyOf(walked.path, null);
            if (stillOn === null)
                return { error: `the launcher has nothing called ${id}` };
            console.info(`launcher: refused from outside, held still: ${stillOn}`);
            return { done: false, said: walked.path.map(row => row.name).join(" \u203a ")
                + `: ${stillOn}` };
        }
        const path = walked.path;
        const target = path[path.length - 1];
        const said = path.map(row => row.name).join(" \u203a ");
        const ids = path.map(row => steadyId(row));
        const asked = ActsSaid.pathShown(path, Options.reports);
        console.info(`launcher: asked from outside to ${Catalogue.kindOf(target)} ${asked}`);
        // One held still, as an ask hidden while Joel shares, is refused,
        // saying why, rather than run or said done for nothing: any step on
        // the way, or the last one's Return's act, asked first, so a held
        // row is never opened or offered, nor anything it holds reached,
        // as Return on it does neither.
        const refused = why => ({ done: false, said: why === "" ? said : `${said}: ${why}` });
        const stillHere = heldWhyOf(path, returnOf(target));
        if (stillHere !== null) {
            console.info(`launcher: refused from outside, held still: ${stillHere}`);
            return refused(stillHere);
        }
        if (Catalogue.kindOf(target) === "place") {
            open = true;
            goTo({ trail: ids, spot: "" });
            // Said opened only where the walk got (launcher/Reached.js).
            if (!Reached.reached(held.map(step => steadyId(step.row)), ids))
                return { done: false, said: `${said} didn't open` };
            return { done: true, said: `opened ${said}` };
        }
        if (Catalogue.disruptive(target)) {
            open = true;
            goTo({ trail: ids.slice(0, -1), spot: ids[ids.length - 1] });
            return { done: false, offered: true, said: `${said}, ready for Return` };
        }
        // What Return does with it, as it does from the rows.
        const act = returnOf(target);
        // Said done only where nothing refused it as it ran (walkedRun).
        const ran = why => why === "" ? { done: true, said: said }
            : { done: false, said: `${said}: ${why}` };
        if (act.given) {
            if ((words ?? "") === "")
                return { error: `${said} takes words: ${act.ask ?? ""}` };
            return ran(walkedRun(() => act.given(words), asked));
        }
        // One whose Return's act has nothing to run, which the catalogue
        // lists none of today, does nothing and says so, as a terminal's do
        // does, rather than throw.
        if (typeof act.run !== "function")
            return refused(Words.field.becoming?.idle ?? "");
        // As Return does it, save that what's typed, Ask's question, picks
        // nothing: one whose outcome takes a while keeps the launcher, and
        // the rest close it first, but one into a place of the launcher's
        // own, which steps there as it stands (Piece.qml's actions).
        trials.picked(target, "", path.length - 1);
        if (act.stays || act.into)
            return ran(walkedRun(() => act.run(), asked));
        const now = act.now ? walkedRun(() => act.run(), asked) : "";
        const shown = open;
        open = false;
        if (act.now)
            return ran(now);
        if (act.later) {
            runOnceGone(act, shown, asked);
            return ran("");
        }
        return ran(walkedRun(() => act.run(), asked));
    }

    // What the launcher was told not done while a walk from outside ran an
    // act (toldNot), so the walk says why rather than that it was done, as
    // a yes to a secret ask walked so is withheld (launcher/Reached.js).
    // Only what's told as the act runs counts: a daemon's refusal coming
    // after the walk has answered is told on Joel's next opening instead,
    // since nothing says then whose act it answers. An act that waits for
    // the launcher to be gone (runOnceGone) runs once its walk has answered
    // done, and runs as walked all the same (ranWalkedLater), so what it
    // tells as it runs waits for no opening either: the journal alone says
    // so, that it was refused where it told the walk why (walkRefused) and
    // how many words were dropped where it told the foot (walkDropped).
    // `walkAsked` is the act as the journal names it where the
    // walk was asked (ActsSaid.pathShown), so a line about what it told
    // names the same act, never the words.
    property var walkTold: null
    property string walkAsked: ""
    // Whether an act asked from outside runs now, as its walk runs it or
    // once the launcher is gone: what an act reads to know its Return was
    // none of Joel's (launcher/Sprouting.js's fromJoel) where the walk
    // itself is over, as `cataloguing` says only while it's walked.
    readonly property bool walking: walkTold !== null
    // Whether the act running as walked runs once its walk has answered
    // (ranWalkedLater), so what it tells its walk reaches the journal alone.
    property bool walkedLate: false
    function walkRefused(why) {
        if (walkTold !== null)
            walkTold = walkTold.concat([why]);
    }
    function walkedRun(run, asked) {
        walkTold = [];
        walkAsked = asked;
        try {
            run();
            return Reached.refused(walkTold);
        } finally {
            walkTold = null;
            walkAsked = "";
        }
    }
    // Runs an act a walk from outside left for the launcher to be gone,
    // as walked, whichever road asked it, the catalogue's run or a
    // terminal's do: its walk answered done before it ran, so that it was
    // refused is said in the journal alone, for which act, never the words,
    // which a session may have written.
    function ranWalkedLater(act, asked) {
        laterWalked += 1;
        walkedLate = true;
        let why = "";
        try {
            why = walkedRun(() => act.run(), asked);
        } finally {
            walkedLate = false;
        }
        if (why !== "")
            console.info(`launcher: ${asked}, asked from outside and run once the launcher `
                + "was gone, was refused as it ran, its walk answered already");
    }

    // What a place or a row shows, asked from a terminal
    // (launcher/Showing.js): walked from home as the catalogue walks, by
    // every named row, figures among them, so a terminal says what the
    // launcher would and nothing a provider doesn't. Gives where it is
    // (`in`, its steps' names, and `path`, their steady ids), the row with
    // its drawer (`row`, null at home) and the rows a step into it holds;
    // or, where a step names nothing, that step (`missing`), the names it
    // might have meant (`near`) and where it was looked for. A path is
    // asked starting with a step's mark, since qs takes no empty argument,
    // so home is that mark alone and an empty step is no step.
    // `everyDrawer`, for `launcher show --drawers`, gives each row's
    // drawer too, which is only built where it's asked for. `namesOnly`,
    // for completion, leaves terminalSees as it was, so a Tab starts no
    // daemon reading for figures it never shows (design.md: nothing
    // polled that needn't be).
    function shownToTerminal(path, everyDrawer, namesOnly) {
        cataloguing = true;
        try {
            return shownWalked(path, everyDrawer === true, namesOnly === true);
        } finally {
            cataloguing = false;
        }
    }

    function shownWalked(path, everyDrawer, namesOnly) {
        freshen();
        const walked = walkedByName(String(path ?? "").split(catalogueStep));
        // A row a read makes, as a joined network's Speed is made from
        // wifid's detail of it, is missed until the read comes, so the walk
        // as far as it went is seen too, and the miss says whether what it
        // looked among is still being read, for the terminal to ask again.
        if (walked.missing !== undefined)
            return {
                missing: walked.missing,
                near: walked.near,
                in: walked.in,
                reading: seenByTerminal(walked.trail, walked.looked, namesOnly)
            };
        const { trail, rows, among } = walked;
        const ids = trail.map(one => steadyId(one));
        // Only the row the path names says its drawer, since a listed row's
        // would be built for every row a long place holds, for one show;
        // `everyDrawer` (`launcher show --drawers`) asks for each row's too.
        // A drawer read as it's first asked for, a turn later, as a
        // keyboard's, is still being read until it's in (drawerOf's `told`),
        // so the terminal asks again for it.
        const told = { unread: false };
        const entry = (one, at, drawn) => Showing.shaped(one, {
            id: at.concat([steadyId(one)]).join(catalogueStep),
            kind: Catalogue.kindOf(one),
            verb: verbOf(one),
            holds: showsMore(one),
            drawer: drawn ? drawerOf(one, told) : null
        });
        const last = trail.length > 0 ? trail[trail.length - 1] : null;
        // A thing's own acts are what `launcher do` does rather than rows to
        // read, so they're said apart (Showing.isAct); a place's or a
        // collection's rows are its things.
        const acting = last !== null && asThing(last, among) && !last.category
            && !collects({ row: last });
        const verbs = acting ? led(last, last.verbs?.() ?? []).map(one => steadyId(one)) : [];
        const isAct = one => Showing.isAct(one, verbs, steadyId(one));
        const sayable = rows.filter(one => !!one && !one.gone && (one.name ?? "") !== "");
        // Built before `reading` is reckoned, since building a drawer may
        // start its read.
        const shown = {
            in: trail.map(one => one.name),
            path: ids,
            row: last === null ? null : entry(last, ids.slice(0, -1), true),
            rows: sayable.filter(one => !isAct(one)).map(one => entry(one, ids, everyDrawer)),
            acts: sayable.filter(one => isAct(one)).map(one => entry(one, ids, false))
        };
        const reading = seenByTerminal(trail, sayable, namesOnly) || told.unread;
        return Object.assign({ reading: reading }, shown);
    }

    // Counts what a terminal's show walked through and listed as seen,
    // unless it's completion asking (`namesOnly`), and says whether a
    // provider of a row among them is still reading it for this look, so
    // the terminal asks again for its figures; another's reading never
    // holds it up. A row is the provider's when it's live from it, as
    // Machine's are, or is the collection it opens, as Wi-Fi is for its
    // networks.
    function seenByTerminal(trail, listed, namesOnly) {
        if (!namesOnly) {
            terminalSees = { walked: trail, listed: listed };
            terminalSeeing.restart();
        }
        const seen = trail.concat(listed);
        return sources.some(source => source.stillReading === true
            && seen.some(one => one?.live === source || one?.from === source));
    }

    // What typing `letters` at the top finds, for `launcher find` in a
    // terminal, with the launcher left shut: every place and thing the
    // words find by the search's own rule (choiceFound, orderedOf) and
    // each collection's best (gathering), in the list's own order
    // (placedOf), shaped as a place's rows are for `launcher show`, but
    // for each row's `id`, which is the row's own and no path from home:
    // `show` and `do` walk it only for a row at home.
    // It's walked from outside as the catalogue is, so a place that holds
    // nothing for a walk from outside, as Passwords, is found nothing in.
    // Never an answer made of the words, as a sum is, a spot a level
    // inside a thing, what a source finds by meaning, what the first row
    // lists under it, nor the row that ends a search, each made only for
    // a list that's open; `launcher find` says so. No answer is asked
    // for, so a place the words name is told even where the open list
    // gives it way to their answer, as "weather" lists the weather.
    //
    // Only with the launcher shut: each collection is asked as a key asks
    // it, and one searched by a daemon tells the launcher once its answer
    // comes, which searches an open list again and puts its selection on
    // the first row. Open or opening, nothing is asked, and it says so
    // (`open`) with `reading`, so the terminal asks again until it's shut.
    // An answer still coming is `reading` too, as a collection's first
    // ask finds only what stood before it, with the collections it's
    // coming from by name (`awaits`).
    function foundToTerminal(letters) {
        const typedNow = String(letters ?? "");
        if (open || opening)
            return { reading: true, open: true, awaits: [], found: typedNow, in: [], path: [],
                row: null, rows: [], acts: [] };
        cataloguing = true;
        try {
            freshen();
            return foundFor(typedNow);
        } finally {
            cataloguing = false;
            foundResting.restart();
        }
    }

    function foundFor(letters) {
        const typedWords = Fuzzy.words(letters);
        const need = Fuzzy.letters(typedWords);
        // What's been picked, as it stands now: the search's own is taken
        // as the launcher opens, and shut it's the last opening's, or none
        // in a shell that hasn't opened yet.
        const pickedOften = picks.counts();
        const pickedLately = picks.lately();
        const found = [];
        for (const choice of typedWords.length === 0 ? [] : choices) {
            const as = choiceFound(choice, typedWords, need, letters, pickedLately);
            if (as !== null && as !== keptForMore)
                found.push(as);
        }
        // What each collection took is the last key's to say, never this.
        const took = listsTook;
        const best = typedWords.length === 0 ? [] : gathering(letters);
        listsTook = took;
        // The collections whose answer is still on its way, so whoever
        // asked can say what it waited on: only those gathering asks
        // here, each once by the name the launcher shows it by
        // (Showing.awaited, which tests/showing.qml holds).
        const coming = Showing.awaited(sources, letters);
        const { learned, latched, ordered } = orderedOf(found, best, letters, pickedOften);
        const made = ordered.map(f => Member.copied(f.choice, {
            byWord: f.byWord === true,
            times: (learned[f.choice.key] ?? { times: 0 }).times,
            grade: f.grade,
            tier: f.tier,
            kept: !!learned[f.choice.key]
        }));
        const rows = placedOf(made, best, { latched: latched, answer: null, atHome: false })
            .filter(one => !!one && !one.gone && (one.name ?? "") !== "");
        // Built before `reading` is reckoned, as a place's rows are.
        const shown = {
            found: letters,
            in: [],
            path: [],
            row: null,
            rows: rows.map(one => Showing.shaped(one, {
                id: steadyId(one),
                kind: Catalogue.kindOf(one),
                verb: verbOf(one),
                holds: showsMore(one),
                drawer: null
            })),
            acts: []
        };
        return Object.assign({ reading: seenByTerminal([], rows, false) || coming.length > 0,
            awaits: coming }, shown);
    }

    // The rows steps name from home, each by its steady id or its name as
    // Showing.step finds it, with what the last holds (`trail`, `rows`);
    // or, where a step names nothing, that step, the names it might have
    // meant and where it was looked for, by name (`in`) and as the rows
    // walked (`trail`) and looked among (`looked`). An empty step is no
    // step. `among` says whether the last was found among things, as
    // asThing reads it.
    function walkedByName(steps) {
        let rows = home();
        let things = true;
        let among = true;
        const trail = [];
        for (const said of steps.filter(one => String(one).trim() !== "")) {
            const found = Showing.step(rows.filter(one => !!one && !one.gone), said,
                one => steadyId(one));
            if (!found.row)
                return { missing: said, near: found.near, in: trail.map(one => one.name),
                    trail: trail, looked: rows.filter(one => !!one && !one.gone) };
            trail.push(found.row);
            among = things;
            rows = catalogueHolds(found.row, things);
            things = collects({ row: found.row });
        }
        return { trail, rows, among };
    }

    // The rows a path of steady ids names from home, as walkedByName walks
    // names, for the y a terminal gives (launcher do): each found by its id
    // alone, so a row moved or gone since it was asked about is missed,
    // said by the step it was typed as, and never done in another's place
    // (Y2YBTS's review of #2421).
    function walkedById(ids, steps) {
        let rows = home();
        let things = true;
        let among = true;
        const trail = [];
        for (let at = 0; at < ids.length; at++) {
            const found = rows.find(one => !!one && !one.gone && steadyId(one) === ids[at]);
            if (!found)
                return { missing: String(steps[at] ?? ids[at]), near: [],
                    in: trail.map(one => one.name), trail: trail };
            trail.push(found);
            among = things;
            rows = catalogueHolds(found, things);
            things = collects({ row: found });
        }
        return { trail, rows, among };
    }

    // Does what a terminal names (launcher do), asked as JSON, { steps,
    // path, words, sure }, since qs takes no empty argument: its steps
    // walked by name as show walks them, so it offers what : offers, each
    // act of what it's in. One the line would ask about first, or that
    // ends something, isn't done until the terminal says it's sure: it
    // answers with the launcher's own question (`asks`), asked as the line
    // asks it, naming what it's an act of, and the steady ids of what it
    // asked about (`path`), which the sure ask walks instead. A place opens
    // in the launcher, as the catalogue's run opens one.
    function doneFromTerminal(asked) {
        cataloguing = true;
        toldFromOutside += 1;
        try {
            const said = JSON.parse(asked);
            const steps = said.steps ?? [];
            const path = Array.isArray(said.path) ? said.path : [];
            freshen();
            return doneWalked(path.length > 0 ? walkedById(path, steps) : walkedByName(steps),
                said.words ?? "", said.sure === true);
        } catch (error) {
            // The shell's own failure, said in its log in the engine's words;
            // the terminal says it in words.json's (Y2YBTS's review of #2421).
            console.warn("launcher: a terminal's do failed: "
                + ActsSaid.failureShown(error, Options.reports));
            return { failed: true };
        } finally {
            cataloguing = false;
        }
    }

    // Why a way in from outside, `trail`, or its last step's Return's act,
    // is refused for a row held still on it, so no way in acts where
    // Return holds still; null for one held nowhere.
    function heldWhyOf(trail, act) {
        return Arming.wayHeldWhy(trail, act, Words.field.becoming?.dropped ?? "");
    }

    // Does what's walked, as doneFromTerminal says; none walked, it's
    // `nothing`, which the terminal says in its own words.
    function doneWalked(walked, words, sure) {
        if (walked.missing !== undefined) {
            // A step missed under one held still is refused for it, saying
            // why, as the walk from outside refuses it, rather than said
            // missing: a sure ask's Release It, under an ask a share began
            // to hide since, is still there once the share ends.
            const stillOn = heldWhyOf(walked.trail ?? [], null);
            if (stillOn === null)
                return { missing: walked.missing, near: walked.near, in: walked.in };
            console.info(`launcher: refused from a terminal, held still: ${stillOn}`);
            return { refused: stillOn, in: walked.in };
        }
        const trail = walked.trail;
        if (trail.length === 0)
            return { nothing: true };
        const target = trail[trail.length - 1];
        const holder = trail.length > 1 ? trail[trail.length - 2] : null;
        const names = trail.map(one => one.name);
        const ids = trail.map(one => steadyId(one));
        const asked = ActsSaid.pathShown(trail, Options.reports);
        console.info(`launcher: asked from a terminal to ${Catalogue.kindOf(target)} ${asked}`);
        // One held still on the way, or as the last step's Return's act, is
        // refused, saying why, as the walk refuses it: first, so it's never
        // opened or asked about, and never said done.
        const refused = why => ({ refused: why, in: names });
        const stillHere = heldWhyOf(trail, returnOf(target));
        if (stillHere !== null) {
            console.info(`launcher: refused from a terminal, held still: ${stillHere}`);
            return refused(stillHere);
        }
        if (Catalogue.kindOf(target) === "place") {
            open = true;
            goTo({ trail: ids, spot: "" });
            // A place that refused its step, as Passwords does while it's
            // walked from outside, is `unopened`, which the terminal says in
            // its own words, never that it opened.
            if (!Reached.reached(held.map(step => steadyId(step.row)), ids))
                return { unopened: true, in: names };
            return { done: true, opened: true, in: names };
        }
        const act = returnOf(target);
        // A terminal asks before whatever changes and can't be put back,
        // costly or not, since what types there is as often an agent as
        // Joel, and --yes says it's sure; the launcher's own keys ask only
        // before what costs a lot (Operators.asks).
        const command = commandNamed(act).command;
        const changes = (Options.commands ?? {})[command]?.changes === true
            && !Commands.neverAsks(command) && typeof act.undo !== "function";
        if (!sure && (changes || Catalogue.disruptive(target) || actEnds(target))) {
            // As the line asks it (commandAsked): a row that's its own act,
            // as a window's Close, is an act of what holds it; any other is
            // its own act's thing.
            const of = act === target ? askedOfHolder(holder, target) : target;
            return {
                asks: Confirm.question([{ ends: act.ends || verbOf(act), asked: askedOf(act),
                    name: act.askedAs || of.name, kind: kindOf(of), leaves: act.leaves ?? "" }],
                    Words.field.operators ?? {}),
                in: names,
                path: ids
            };
        }
        // Said done only where nothing refused it as it ran, else why, kept
        // apart from a daemon with no answer (walkedRun, Reached.answered).
        const ran = why => Reached.answered(why, names, Words.field.becoming?.noAnswer ?? "");
        if (act.given) {
            if (words === "")
                return { takes: act.ask ?? "", in: names };
            return ran(walkedRun(() => act.given(words), asked));
        }
        // One with nothing to run, as an answered ask or a figure, does
        // nothing and says so, where Return on it would only close the
        // launcher.
        if (typeof act.run !== "function")
            return refused(Words.field.becoming?.idle ?? "");
        // As the catalogue's run does it, as Return would.
        trials.picked(target, "", trail.length - 1);
        if (act.stays || act.into)
            return ran(walkedRun(() => act.run(), asked));
        const now = act.now ? walkedRun(() => act.run(), asked) : "";
        const shown = open;
        open = false;
        if (act.now)
            return ran(now);
        if (act.later) {
            runOnceGone(act, shown, asked);
            return ran("");
        }
        return ran(walkedRun(() => act.run(), asked));
    }

    // Whether a row holds more to show a step into, by what it is rather
    // than by making what it holds, so a place's rows are said without
    // asking each for its own, as a processor's would list every process.
    function showsMore(row) {
        return !!row.verbs || !!row.targets || !!row.nested || !!row.category || !!row.opens
            || !!row.from || (partsOfRows[row.key] ?? []).length > 0;
    }

    // Whether a row holds its acts alone: its daemon says all of them lie on
    // its row (ReadyRows.qml's actsOnly), and the shell gives it no parts,
    // since a daemon's row knows its acts but not the parts laid in beside
    // them, as a screen's Brightness and Warmth.
    function actsAlone(row) {
        const weighing = actsWeighing.rows;
        if (weighing !== null && weighing.has(row))
            return weighing.get(row);
        if (weighing === null && root.open && row === root.selected)
            return root.selectedActsAlone;
        const alone = root.actsAloneAsked(row);
        if (weighing !== null) {
            weighing.set(row, alone);
            actsRead += 1;
        }
        return alone;
    }
    // While the foot weighs the rows listed (noteKeys), what each row's
    // acts alone were found to be, so a row's keys ask it once: keysFor
    // asks three or four times a row, and a program's actsOnly asks its
    // whole step (Applications.qml's startsOnly), 83 ms of a 116 ms step
    // into Programs under load (vm-desktop-keeps-pace, 2026-11-14). And
    // the command each row is named by (commandNamed), the same way. Plain,
    // so setting it wakes no binding.
    readonly property var actsWeighing: ({ rows: null, named: null })
    // Whether a row holds its acts alone, asked of it afresh, and counted
    // (actsAsked) for the check that the selection is asked once.
    function actsAloneAsked(row) {
        root.actsAsked.alone += 1;
        return row.actsOnly === true && (partsOfRows[row.key] ?? []).length === 0;
    }
    // How many times a row was asked afresh whether it holds its acts
    // alone. A plain field, so counting inside a binding that asked wakes
    // no binding.
    readonly property var actsAsked: ({ alone: 0 })
    // Whether the selection holds its acts alone, asked once a selection
    // while the launcher is open: the foot's keys, whether Return steps in
    // and whether it leads elsewhere each asked it afresh, and a program
    // answers by making its whole step (Applications.qml's startsOnly), 20
    // times on moving onto the next in Programs (2026-11-15). Bound rather
    // than kept, so it's asked again as anything the answer read changes.
    readonly property bool selectedActsAlone: root.open && root.selected !== null
        && root.actsAloneAsked(root.selected)
    // How many times weighings read a row's acts alone, and how many rows
    // they asked of, for the check that each row's is read once a weighing.
    property int actsRead: 0
    property int actsRowsAsked: 0
    // How many times weighings named a row's command, and how many rows
    // they named, for the check that each is named once a weighing.
    property int namedRead: 0
    property int namedRowsAsked: 0

    // A row's parts as they're named inside it: "Theme" in Slack.
    function partsIn(row) {
        return (partsOfRows[row.key] ?? []).map(part => Object.assign({}, part, {
            name: part.part ?? part.name
        }));
    }

    // The categories (Words.qml), each a row found by its word, whose step
    // in lists what it holds; its word and a space step in from anywhere,
    // and what's typed after searches only inside it.
    readonly property var categories: Words.categories.map(category => {
        // A place wears its own mark, as Machine wears the computer's, so
        // home's places aren't one tag three times over (VKCF3Z,
        // 2026-11-08); one the vocabulary gives none wears the tag.
        const mark = Theme.glyph[category.glyph ?? ""] ?? Theme.glyph.category;
        const row = {
            key: `category:${category.id}`,
            name: category.name ?? category.id,
            verb: "open",
            plain: true,
            category: category,
            glyph: mark,
            hue: "voice",
            chord: [],
            side: "",
            chip: category.id,
            ask: "what in it?",
            lead: mark,
            leadHue: "voice",
            // What it holds are things with verbs of their own, as a
            // collection's are.
            nested: true,
            named: true,
            weight: 1,
            verbs: () => root.members(category)
        };
        row.prepared = Fuzzy.prepare(row.name);
        return row;
    })

    // Where Joel is, as the field shows it: each step as its row named it,
    // in the rows' own case (Shortcuts, Desktop), so the path reads as the
    // rows he picked did. A step named as the one before it (the Shortcuts
    // category's Shortcuts) is said once. A collection standing in a place
    // of its own, as the file picker's lists /, says it after its title
    // while nothing below it is held, as each folder below says its own,
    // so the path never loses where he is (VKCF3Z, 2026-11-05).
    readonly property var path: {
        const steps = held.reduce((said, step) => {
            const own = step.row.title ?? step.row.name;
            const last = said.length > 0 ? said[said.length - 1] : "";
            return own.toLowerCase() === last.toLowerCase() ? said : said.concat([own]);
        }, []);
        const place = held.length === 1 ? held[0].row.from?.collection?.place : undefined;
        return typeof place === "string" && place !== "" ? steps.concat([place]) : steps;
    }

    // Words with their first letter a capital, as a row's name starts.
    function capitalised(words) {
        return words === "" ? "" : words[0].toUpperCase() + words.slice(1);
    }

    // The category held, or null.
    readonly property var category: held.length > 0 ? held[held.length - 1].row.category ?? null
        : null

    // When a place holds something only some of the time, as Power holds
    // Kept From Resting only on battery: the vocabulary names the
    // condition (a category's `while`, by what it holds), and this says
    // what each name means, so words.json never carries code and a new
    // condition is one line here. Each is read as a place resolves, never
    // through a provider's answer, so nothing a provider says can loop
    // back into what it's asked for.
    //
    // Whether a thing is there is decided as the place is made
    // (VKCF3Z, 2026-10-29). One whose condition stops holding while it's
    // shown stays where it was, dimmed, as Steady keeps any row gone, and
    // says why in the place's own words (its `said`, by the condition's
    // name). One whose condition starts holding while it's shown comes at
    // the end, after the commands, as anything new in a list does (the
    // Lists rule in docs/design.md), and takes its place the next time
    // the place is opened. That's on purpose: nothing moves under Joel.
    readonly property var conditions: ({
        "on battery": () => UPower.onBattery
    })

    // Whether a place holds this now. A condition with no meaning here
    // holds its thing back, so a word missing from the table shows nothing.
    // The condition is looked up and then called, never called through
    // ?.() on the lookup, which Qt 6's QML compiler crashes compiling.
    function holdsNow(category, id) {
        const named = (category.while ?? {})[id];
        if (named === undefined)
            return true;
        const condition = conditions[named];
        return typeof condition === "function" && condition() === true;
    }

    // What a place holds now, in its order: what its words name, less
    // what a condition holds back.
    function holdings(category) {
        return (category.holds ?? []).filter(id => holdsNow(category, id));
    }

    // What the place shown holds now, by id: for a provider that reads
    // something only while it's shown, as Machine reads the processor's
    // telemetry for Kept From Resting. It's made from the words and the
    // conditions alone, never from an answer.
    readonly property var placed: category === null ? [] : holdings(category)

    // The category a word and a space step into: its own word, or one of
    // its others typed whole.
    // A place by its name, its one word, so its name and a space step into
    // it: "machine " is Machine.
    function categoryFor(word) {
        const said = word.toLowerCase();
        return Words.categories.find(category => category.name.toLowerCase() === said) ?? null;
    }

    // What a place holds, in the order the vocabulary gives, which is by
    // importance and relation (attachments/collection-order.md under the
    // launcher's quest; Joel, 2026-10-25: "ordered intelligently by
    // importance and relation"): each thing as it's found anywhere, only
    // those this machine has, then the typed commands whose answers are
    // this place's, last, so they remind him what can be typed here.
    function members(category) {
        return holdings(category).map(id => resolved(id)).filter(row => row !== null)
            .concat(commandsIn(category));
    }

    // The typed commands a place lists, in its order.
    function commandsIn(category) {
        const named = category.commands ?? [];
        return commands().filter(row => named.includes(row.key))
            .sort((a, b) => named.indexOf(a.key) - named.indexOf(b.key));
    }

    // What a category holds, named in its drawer so one key onto it says
    // what's there: its members' names, as their rows name them ("Agents ·
    // AI spend · Calls"), but for one its own name already says (Sound's
    // Sound), never after its name (VKCF3Z, dae7fb67). Read from the
    // vocabulary as its row is made, so no answer is asked for it. Its typed commands are rows
    // inside it but not named here: the words they start with read as
    // stray lowercase words among the places (VKCF3Z, 2026-11-05: "Wi-Fi,
    // Address, Speed, ip, is, split, mac").
    function holding(category) {
        const names = holdings(category).map(id => heldName(id)).filter(name => name !== "");
        const own = (category.name ?? category.id).toLowerCase();
        return names.filter(name => name.toLowerCase() !== own);
    }

    // How a place stands, where the vocabulary names a provider that says
    // so (a category's `stands`): docs/design.md's "a place that measures
    // something says how it stands instead", as Power's row says the charge and the
    // profile where Machine holds it, the way Processor's says how busy it
    // is (2026-10-28: "having power as a top under machine with just a list
    // of options in the hint instead of treated like cpus and stuff is
    // weird"). Asked as its row is made; "" when nothing says, and its
    // right says nothing, its drawer naming what it holds (VKCF3Z, dae7fb67).
    function standsOf(category) {
        if (!category.stands)
            return "";
        const source = sourcesNamed[category.stands];
        return source?.stands?.() ?? "";
    }

    // How a place tied to a part of the system stands by it (its
    // `systemPart`, never a thing's `part`, which is its name as a part
    // of another), as the system daemon judges it (SystemParts.qml):
    // nothing while all is well or the daemon isn't answering, else the daemon's
    // side, its mark and side in the warning's role or the alert's, and
    // its whole sentence in the foot (launcher/SystemPart.js; VKCF3Z,
    // [a1ef0c0a]). Read as home is made, as it opens, and held while it's
    // open, the daemon having said it already, so the opening waits on
    // nothing. A thing's row, as Agents', is judged by `overCount`, which
    // keeps its count but for a concern Joel can act on from it.
    function partStanding(owner, judge = SystemPart.standing) {
        if (!owner?.systemPart)
            return {};
        const standing = judge(SystemParts.parts[owner.systemPart] ?? null, SystemParts.heard,
            Words.field.notRead ?? "");
        if (standing === null)
            return {};
        const said = standing.state;
        return {
            sideItems: standing.sideItems,
            hue: standing.hue || "voice",
            warns: standing.warns,
            alerts: standing.alerts,
            state: () => said
        };
    }

    // Names as one line, as many whole as fit in `room` characters, as a
    // place's row says them (PlaceRow.js), for Now's rows to say their
    // parts the same way.
    function listed(cased, room) {
        return PlaceRow.listed(cased, room);
    }

    // The name of a thing a category holds, as it's shown now, or "" where
    // this machine has none or its name waits for a fact ("Sign in to
    // {network}").
    function heldName(id) {
        const place = placeNamed(id);
        if (place)
            return place.name;
        const known = keyed[id];
        if (known && !known.category)
            return known.name;
        const entry = Words.of(id);
        const there = sourcesNamed[entry.provider ?? id] !== undefined;
        return there && !entry.name.includes("{") ? entry.name : "";
    }

    // A category another holds, as Machine holds Power, by its id: its own
    // row, stepped into as one at home is. Undefined for anything else.
    function placeNamed(id) {
        return categories.find(row => row.category.id === id);
    }

    // A place's drawer's eyebrow, its kind, as a program's says "program"
    // (VKCF3Z, 00ca9231).
    readonly property string placeSaid: (Words.field.drawer ?? {}).place ?? ""

    // A thing the vocabulary names, as a row: a category, the row of that
    // key, a collection whole, an answer to its question, or a provider's
    // things as one row holding them. Null where this machine has none.
    function resolved(id) {
        const place = placeNamed(id);
        if (place) {
            // How it stands at its right, as Power's charge, or nothing
            // where it only groups others, and what it holds by name in
            // its drawer, at home and inside Machine alike (VKCF3Z,
            // dae7fb67).
            const names = holding(place.category);
            return Object.assign({}, place, {
                side: PlaceRow.side(standsOf(place.category), ""),
                count: "",
                drawer: PlaceRow.drawer(place.name, names, placeSaid)
            }, partStanding(place.category));
        }
        const known = keyed[id];
        if (known && !known.category)
            return known;
        const entry = Words.of(id);
        const source = sourcesNamed[entry.provider ?? id];
        if (!source)
            return null;
        if (source.collection && !entry.question)
            return Object.assign(whole(source, false), partStanding(entry, SystemPart.overCount));
        const question = entry.question ?? source.questions[0];
        if (question !== undefined) {
            const said = saysTo(source, question);
            // An answer is held with its parts, or whole where it says it
            // stands on its own, as Kept From Resting does in Power with
            // nothing keeping it from resting. One that can't be read now
            // stays where it is, dimmed, so the rows under it don't move.
            return parted(said) || said?.whole === true
                ? inPlace(Object.assign(answered(heard(said, source, question)), {
                    is: `answer:${id}`,
                    chip: question,
                    gone: said.gone === true
                }), entry.name.includes("{") ? "" : entry.name) : null;
        }
        const things = source.things.filter(row => !(row.key.startsWith("action:")
            && standIns.includes(row.name)));
        if (things.length === 0)
            return null;
        const row = {
            key: `group:${id}`,
            name: entry.name,
            verb: "open",
            plain: true,
            glyph: Words.glyph(id),
            hue: "voice",
            chord: [],
            // How many at its right, where a row's figure stands (VKCF3Z,
            // 2026-11-05: one place for each kind of fact).
            side: String(things.length),
            chip: entry.name.toLowerCase(),
            title: entry.name,
            nested: true,
            group: true,
            verbs: () => things
        };
        row.prepared = Fuzzy.prepare(row.name);
        return row;
    }

    // Every command that takes something after it, its form shown, from
    // the providers this machine has: Return or Tab puts its start in the
    // field, out at the top, so it's finished there. What it does is said
    // after its form, where a row says what it is or does, never at its
    // right, which holds a figure or a state (VKCF3Z, 2026-11-06).
    function commands() {
        return Words.commands.filter(command => sources.some(source => source.settings.name
            === command.provider)).map(command => {
            const row = {
                key: command.id,
                name: `${command.start}${command.form}`.trim(),
                form: command.form,
                start: command.start,
                verb: "type",
                glyph: Theme.glyph.command,
                hue: "action",
                chord: [],
                side: "",
                count: command.says ?? "",
                plain: true,
                // What it answers and a worked example or two, the
                // vocabulary's fixed words (CommandRow.js), made only once
                // the drawer follows the selection onto it.
                thing: true,
                drawer: () => CommandRow.drawer(command, CommandRow.eyebrowOf(command,
                    Words.categories, Words.field.drawer?.command ?? {}))
            };
            row.prepared = Fuzzy.prepare(row.name);
            return row;
        });
    }

    // A collection's parts the vocabulary names: Agents holds its tasks,
    // helpers and spend, the Keyboard its keyboards and shortcuts.
    function partsOf(source) {
        return Words.of(source.settings.name).parts.map(id => resolved(id))
            .filter(row => row !== null);
    }

    // Rows found by what's typed, inside a step, a category or a
    // collection's parts, in the top level's tiers (Rank.js): a name that
    // is what's typed, then one starting with it, then one with a later
    // word starting with it, and then a row found only by what it holds of
    // its own (hiddenWords), each tier best match first. Such a word isn't
    // said beside the row, since it may be a name the machine knows a thing
    // by, such as tailscale0, that Joel never sees. Within a tier, one
    // picked before for what's typed comes first, as at the top (`picked`,
    // Picks.qml's weights), so the same letters land on the same row inside
    // a step too.
    function within(rows, letters, picked) {
        const typedWords = Fuzzy.words(letters);
        const need = Fuzzy.letters(typedWords);
        const found = [];
        for (const row of rows) {
            const prepared = row.prepared ?? Fuzzy.prepare(row.name);
            const byName = (prepared.mask & need) === need
                ? Fuzzy.match(prepared, typedWords, false) : { score: -1 };
            if (byName.score >= 0) {
                found.push({
                    item: prepared,
                    score: byName.score,
                    grade: byName.grade,
                    tier: Rank.tier(row.name, letters, false),
                    choice: row
                });
                continue;
            }
            const known = hiddenWords(row);
            if (!known || (known.mask & need) !== need)
                continue;
            const byWord = Fuzzy.match(known, typedWords, false);
            if (byWord.score >= 0)
                found.push({
                    item: prepared,
                    score: byWord.score,
                    grade: byWord.grade,
                    tier: Rank.wordTier(known.text, letters, oldNames(row)),
                    choice: row
                });
        }
        return Rank.order(found, { picked: picked ?? {} }).map(f => f.choice);
    }

    // A row's other words, prepared to match: its keywords, which say only
    // what it holds of its own, such as a network card's name, since the
    // vocabulary gives a thing one word, its name. Made once for each row
    // and kept on it, since a step's rows are searched at every key; a
    // WeakMap keeping them crashed the shell once its rows were collected.
    function hiddenWords(row) {
        if (row.hiddenMade !== undefined)
            return row.hiddenMade;
        const words = row.keywords ? row.keywords.text ?? "" : "";
        const made = words === "" ? null : Fuzzy.prepare(words);
        row.hiddenMade = made;
        return made;
    }

    // What's typed in a category: what it holds, and what's held in the
    // things it holds as one row (Programs' programs), found by their
    // words, then each of its collections' best match, as at the top. A
    // row named what's typed, whole, comes first wherever it was found, so
    // "workspaces" in Shortcuts is its Workspaces group, before any chord
    // or act that only uses the word.
    function inCategory(letters) {
        const pool = offered.reduce((all, row) => all.concat([row], row.group ? row.verbs() : []),
            []);
        const inside = offered.filter(row => row.from).map(row => row.from);
        const here = held[held.length - 1].row.key ?? "";
        const picked = Rank.joined(picks.weights(letters),
            picks.weights(Rank.stepped(here, letters)));
        return namedFirst(within(pool, letters, picked).concat(gathering(letters, inside)),
            letters);
    }

    // Rows named what's typed, whole, before the rest, each in its order.
    function namedFirst(rows, letters) {
        const said = Fuzzy.plainly(letters);
        const named = row => Fuzzy.plainly(row.name) === said;
        return rows.filter(named).concat(rows.filter(row => !named(row)));
    }

    // What a category's own answers make of what's typed in it: in
    // computer, "battery".
    function answeringIn(category, letters) {
        if (letters.trim() === "")
            return null;
        // A part another thing holds, as Power holds Processor's Kept From
        // Resting, doesn't make the place answer all its provider's words.
        const names = holdings(category).filter(id => Words.of(id).in === undefined)
            .map(id => Words.of(id).provider ?? id);
        for (const source of sources.filter(one => names.includes(one.settings.name))) {
            const said = saysTo(source, letters);
            if (said)
                return heard(said, source, letters);
        }
        return null;
    }

    // Whether the category's word and what's typed after it ask something
    // whole ("time in tokyo", "time left", "weather tokyo"): a question,
    // not a search inside it, so the field gives it back whole. An answer
    // there only when nothing else is, as Ask's for any two plain words,
    // asks nothing whole, or "network a" would leave Network on its
    // second letter.
    function askedWhole(letters) {
        if (held.length !== 1 || Fuzzy.words(letters).length === 0)
            return "";
        const whole = `${held[0].typed} ${letters}`;
        return sources.some(source => {
            const said = saysTo(source, whole);
            return !!said && !said.fallback;
        }) ? whole : "";
    }

    // The places a category sits in, outermost first, as Machine holds
    // Power; none for one at home.
    function placesAbove(category) {
        const above = Words.categories.find(one => (one.holds ?? []).includes(category.id));
        return above ? placesAbove(above).concat([above]) : [];
    }

    // Steps into a category from a word and a space, or from the top,
    // through the places it sits in, so the path says where it lives and
    // - climbs out through them; what was typed is put back on
    // the way out.
    function intoCategory(category, word) {
        const chain = placesAbove(category).concat([category]);
        const steps = [];
        // Where each step was stepped in from: the field for the first,
        // then the place before it, its row for the next one selected.
        let from = Object.assign(here(), { typed: word });
        chain.forEach((place, at) => {
            const rows = members(place);
            steps.push(Object.assign(from, {
                row: categories.find(one => one.category === place),
                rows: rows
            }));
            const inner = rows.findIndex(one => one.category === chain[at + 1]);
            from = { typed: "", at: Math.max(0, inner), key: inner < 0 ? ""
                : steadyId(rows[inner]), scroll: 0 };
        });
        // When its places were made and held, so a step's line says them
        // apart from the search that drew them.
        const made = Date.now();
        held = steps;
        const pushed = Date.now();
        restart("");
        return { made, pushed };
    }

    // Puts a command's start in the field, out at the top, where it's
    // finished.
    function fill(start) {
        held = [];
        restart(start);
    }

    // Whether Ctrl+Y's completion fills the field with the selected row's
    // start, a command's, rather than finishing what's typed.
    function fillsStart(): bool {
        return current !== -1 && selected?.start !== undefined;
    }

    // What Ctrl+Y's completion does now (KeyActs.completing): the prompt's
    // onCompleted does it, and fillLeaves says it first, by the one rule.
    function completingNow(): string {
        return KeyActs.completing({ completion, fills: fillsStart(), question,
            selected: current !== -1, answered: !!selected?.answered, answer });
    }

    // What a collection says at its right, { side, sideItems }, its items
    // made once: said as items, its side is them joined, as Now's first
    // thing waiting is, else what it says whole (homeSays), null for
    // nothing of its own.
    function sidesOf(source) {
        const items = source.homeItems();
        return items.length > 0
            ? { side: items.map(item => item.said).join(" \u00b7 "), sideItems: items }
            : { side: source.homeSays(), sideItems: [] };
    }

    // A collection as a row the search finds: as it is at home, but naming
    // and counting none of what it holds, which would read all of it at
    // every change. One that says how it stands without reading it, as
    // Agents says how its sessions stand (homeSays), says that at its
    // right, its answer by name, read as the launcher opens, as home is.
    function named(source) {
        const collection = source.collection;
        const says = sidesOf(source);
        const row = Object.assign(whole(source, false, false), { weight: source.weight },
            says.side !== null ? says : {});
        // Made again at each joining, as daemons answer while it opens, so
        // its words are the ones made ready before (Fuzzy.kept), which
        // stay the same while it's called the same.
        row.prepared = Fuzzy.kept(row.name);
        // With the other words the vocabulary gives it, as "eero", the
        // name on the Home Network's boxes, finds the place rather than a
        // node whose model says it.
        row.keywords = Fuzzy.kept([row.name, collection.noun]
            .concat(Words.of(source.settings.name).words ?? []).join(" "));
        // Its words are what a person calls it, so they count as its name.
        row.named = true;
        return row;
    }

    // A row for each collection that has matches: its best, with what's been
    // picked for this query before put first, and a count of the rest. Its
    // verbs are the matches, which Return steps into with what was
    // typed kept. One letter finds too much of a collection to be worth a
    // row.
    property var gathered: []

    function gathering(letters, among) {
        // What each collection took, in milliseconds, for a key that's slow
        // to say which (Trials.qml). Made empty first, so a key too short to
        // search them doesn't say what the key before it took.
        const took = {};
        listsTook = took;
        if (letters.replace(/\s+/g, "").length < 2)
            return [];
        const rows = [];
        // And how many texts each made ready to match, which it should have
        // had made while closed (textsMadeClosed).
        const made = {};
        for (const source of among ?? collections) {
            // One opened only by its own chord adds no row to a search, but
            // does inside a category that holds it.
            // One of its parts may still be gathered, as Capture's Recent
            // is (`gathers`), stepped into on Return with what's typed kept.
            const part = source.collection.searched === false && !among
                ? source.gathers?.(letters) ?? null : null;
            if (source.collection.searched === false && !among && part === null)
                continue;
            const asked = Date.now();
            const madeBefore = Fuzzy.keptSoFar();
            const said = part ?? source.gather(letters);
            took[source.settings.name] = Date.now() - asked;
            if (Fuzzy.keptSoFar() > madeBefore)
                made[source.settings.name] = Fuzzy.keptSoFar() - madeBefore;
            // Inside a category, its best is one named what's typed before
            // one picked for it.
            const learned = learnedFirst(said.rows, letters);
            const found = among ? namedFirst(learned, letters) : learned;
            if (found.length === 0)
                continue;
            const best = found[0];
            const noun = source.collection.noun;
            // What it belongs to leads, as a session ranked flat says whom
            // it's under, the depth that showed it gone (Agents.qml), and its
            // noun only where no kind says it (Rank.gatheredSide).
            // What the launcher gives the row is said in `foundAs` too, so
            // a step held in it keeps these over the source's row as it is
            // now, and nothing else the row held then (Held.js's own).
            // Never `given`, which says a row asks for words.
            const foundAs = {
                side: Rank.gatheredSide(best.belongs ?? "", found.length, noun,
                    kindOf(best) !== ""),
                chip: noun,
                title: source.collection.title,
                ask: source.collection.ask,
                lead: source.collection.glyph,
                leadHue: "voice",
                from: source,
                // Found by its name in the name's tiers, or by what it
                // holds after every name, after the main search's own of
                // the same tier (Rank.js's placed).
                tier: Rank.gatheredTier(best, letters, Fuzzy.match(best.prepared
                    ?? Fuzzy.prepare(best.name ?? ""), Fuzzy.words(letters), false).score >= 0),
                verbs: () => found
            };
            const gathered = Object.assign({}, best, foundAs);
            // One with no act of its own, only more inside (an
            // orchestrator, a device), lands inside it on Return, its
            // collection's crumb before its own, as the approved proposal's
            // one feel has it, and the right arrow lands there too, so
            // Return never goes further in than it (Joel, 2026-10-26).
            if (part !== null)
                Object.assign(foundAs, {
                    stays: true,
                    lands: true,
                    run: () => root.searchIn(source, part.into, letters)
                });
            else if (!best.run && (best.verbs || best.targets))
                Object.assign(foundAs, {
                    stays: true,
                    lands: true,
                    run: () => root.landInside(gathered, best)
                });
            // Ctrl+] on any found thing that holds more goes straight to
            // where it lives, whatever its Return does (VKCF3Z, 2026-10-29:
            // "the crumbs are where it lives").
            else if (best.verbs || best.targets)
                foundAs.landsIn = best;
            rows.push(Object.assign(gathered, foundAs, { foundAs }));
        }
        if (Object.keys(made).length > 0)
            Report.say(`texts made ready on a key ${JSON.stringify(made)}`);
        return rows;
    }

    // Steps into a collection's part, through the collection, and searches
    // it for what was typed, as Return on Recent's matches gathered at the
    // top does: - climbs back out to the search.
    function searchIn(source, part, letters) {
        into(source.settings.name);
        const at = matches.findIndex(one => steadyId(one) === steadyId(part));
        if (at >= 0)
            current = at;
        if (enter(at >= 0 ? matches[at] : part))
            restart(letters);
    }

    // Steps into a collection's matches, and then into the one of them that
    // was found, which stepping in keeps selected.
    function landInside(gathered, best) {
        if (enter(gathered) && selected && steadyId(selected) === steadyId(best)
            && enter(selected))
            // - comes back past the collection to the search.
            held[held.length - 1].through = true;
    }

    // How tall the list is while the launcher's open: always home's rows,
    // as tall as they stand (sizedFor), whatever place it opens on.
    // Set as it opens, from the rows the screen gives.
    property int tall: 8 * rowTall

    // What kind of thing a row is, as it says at its right edge, by what
    // its provider calls its things: a closed set of nouns, so a kind is
    // learned once. An act or a set says what it is by its words, and an
    // answer's rows are the answer's, so they have none.
    // They're jitsusama.quickshell.launcher.kinds, so a machine can say them
    // its own way.
    readonly property var kinds: Providers.launcher.kinds

    function kindOf(row) {
        if (row && row.answered)
            return row.missed ? "" : "answer";
        if (!row || row.opens || row.plain)
            return "";
        return kinds[row.what ?? ""] ?? "";
    }

    // The one word the foot gives Return: the row's own, or else an act's
    // first word ("forget", "disconnect"), which its name starts with, and
    // which way for a turn ("turn off"), or "open" for a thing.
    function verbOf(row) {
        if (!row)
            return "";
        if (row.returns)
            return verbOf(row.returns);
        if ((row.verb ?? "") !== "")
            return oneWord(row.verb);
        return kindOf(row) !== "" ? "open" : oneWord(Rank.verbIn(row.name ?? "") || "open");
    }

    // What the keys do for a row, as the foot says them, a key and its
    // word each: Return's verb, Shift+Return where it can, where the arrows
    // step. Tab is said in the field, at its right edge while there's a
    // completion to take (Prompt.qml), not here: it comes and goes with
    // each letter, so in the foot it moved the keys or took room from how
    // things stand. The left arrow is said only where it goes back: that it
    // takes away what's typed is what any field does, and saying so took
    // room from how things stand as soon as Joel typed. Shift+Return and
    // the right arrow are said wherever they work, a step in too (Joel,
    // 2026-10-26: "the foot shows every key that works on the selection"):
    // the right arrow where `enter` finds somewhere to go, by what it would
    // ask, never by asking it, since the foot is said for every row.
    // Whether Return does something and keeps the launcher, as a setting
    // does, rather than going somewhere inside it, as a spot, a row with
    // more inside, one holding rows (its verbs and targets both, as a
    // meeting's Show in Calendar) or a collection's match does.
    function keepsOpen(choice) {
        return !!choice.stays && !!choice.run && !choice.spot && !choice.from
            && verbOf(choice) !== "more" && !(choice.verbs && choice.targets)
            && !copiesOnly(choice);
    }

    // Whether a row's only act is copying what it shows while it holds
    // more: a figure, as a disk's Space and Power's Battery are; an answer
    // to what was typed, as Memory is, wherever it's asked; or a row that
    // copies its name for want of a window to go to, as a job or a council
    // with no session does (`figure: false`). Return steps in, and y
    // copies, with the copy listed inside after what can be done
    // (Catalogue.js's leading). Return is the one way in now that l steps
    // nowhere, so a copy on it hid the parts (Joel, 2026-11-06: "i type
    // memory in the launcher, hit enter and it copies and does not go into
    // more details"). A sum holds nothing, so its Return still copies, and
    // a thing Return pastes, as an emoji or a copy kept, keeps its Return.
    function copiesOnly(choice) {
        return !!choice && (choice.figure !== undefined || choice.answered === true)
            && verbOf(choice) === "copy" && holdsMore(choice);
    }

    // Whether a row holds a thing's insides (its verbs, Return's act first,
    // then its parts) rather than a verb's targets: wherever things are
    // listed, at the top or in a collection, and anywhere for a row with
    // verbs and no targets, so a row's insides don't depend on the level
    // it's shown at (Joel, 2026-10-26: one thing, one set of insides). Inside
    // a program, its Shortcuts and its windows held nothing.
    function asThing(row, among) {
        return among || (!row.targets && !!row.verbs);
    }

    // Whether a row holds more to step into, as `enter` would find: a thing's
    // insides, a verb's targets in a step, a place found from the top, or an
    // ask.
    function holdsMore(choice) {
        if (held.length > 0 && choice.given)
            return true;
        // A served row whose acts are all the keys' already holds nothing a
        // step in would show but a list of one verb (ReadyRows.qml's
        // actsOnly; Joel, 2026-11-11: "if they have nothing under them, we
        // shouldn't open a submenu for them").
        if (actsAlone(choice))
            return false;
        // One that keeps the launcher holds its own act, which closes it.
        // A copy never keeps it, and asking would ask copiesOnly, which
        // asks this.
        if (verbOf(choice) !== "copy" && keepsOpen(choice)
            && (asThing(choice, held.length === 0 || collecting)
            || !choice.targets))
            return true;
        if (held.length === 0 && (choice.category || choice.inside))
            return true;
        return asThing(choice, held.length === 0 || collecting) ? !!choice.verbs
            : !!choice.targets;
    }

    // Whether a row with nothing inside it goes somewhere else in the
    // launcher on Return: a spot to where it is, a command into the field
    // to be finished, one that opens a collection into it.
    function leadsElsewhere(choice) {
        return !!choice && !choice.gone && !holdsMore(choice)
            && (choice.trail !== undefined || choice.start !== undefined || !!choice.opens);
    }

    // Whether Return steps into a row, as `run` decides: a place or a
    // holder, a verb wanting a target, one that can't be taken back, or one
    // with nothing to do of its own. Such a row says open, so stepping in
    // has one word wherever it's done (Joel, 2026-10-26), where it was
    // choose, go, see or the act asked about.
    function stepsIn(choice) {
        if (leadsElsewhere(choice) || copiesOnly(choice))
            return true;
        // One whose Return does one of its acts does it, never stepping in.
        if (choice.returns)
            return false;
        if (choice.start !== undefined || choice.given || !holdsMore(choice))
            return false;
        if (choice.category || choice.group || choice.lands || !choice.run)
            return true;
        if (held.length > 0 && choice.targets && choice.verb === "more")
            return true;
        return !!choice.confirm && (held.length === 0 || collecting);
    }

    // Whether Return on a row changes how things stand (Catalogue.js's
    // changesState), as the key language flags the command the row is
    // named by, so Return lands where d asks.
    function changesState(choice) {
        const act = returnOf(choice);
        return !!act && Catalogue.changesState(act, commandNamed(act));
    }

    // What Return does on a row: the act it names to (`returns`), as a
    // session's Return does what its state makes harmless, Talk for one
    // listening and Resume for one paused (VKCF3Z, 2026-11-06), while its
    // step in still holds all its acts; or else the row's own. Every way
    // Return is read (run, lands, endsSomething, the foot's word and the
    // report's verb) reads this, so they never disagree.
    function returnOf(row) {
        return row?.returns ?? row;
    }

    // An act's own words for its ask, where it has them (Confirm.question),
    // as Reboot's "Reboot the Machine, Closing 12 Windows", read as it's
    // asked, since what it closes changes.
    function askedOf(act) {
        const asked = typeof act?.asked === "function" ? act.asked() : act?.asked;
        return typeof asked === "string" ? asked : "";
    }

    // What an act asked from its own row is an act of, for its ask
    // (Confirm.actOf): the thing holding it, never a place.
    function askedOfHolder(holder, act) {
        return Confirm.actOf(holder, act, holder ? Catalogue.kindOf(holder) : "");
    }

    // The command a row is named by (Catalogue.js's named), from its words
    // or its verb, as the command line names its act, and the key
    // language's flags for it. While the foot weighs the rows listed, each
    // row's is named once: Return's act, whether it lands and whether it
    // ends something each named it, 204 times for 55 rows on "c" in the
    // launcher's niri check (2026-11-17), each reading the row's words.
    function commandNamed(row) {
        const weighing = actsWeighing.named;
        if (weighing !== null && weighing.has(row))
            return weighing.get(row);
        const named = Catalogue.named(commandWords(row).command, Commands.commandOf(row),
            Options.commands);
        if (weighing !== null) {
            weighing.set(row, named);
            namedRead += 1;
        }
        return named;
    }

    // Whether Return steps into a thing whose own act changes something, as
    // a network or a device is, from the find and from normal alike, where
    // its act is only done from inside it (the vi-paradigm spec's Return):
    // a name typed and Return never joins, disconnects or forgets. Only the
    // thing's own row, found from the top or in its collection: a part
    // inside one, as an output's Muted, is a switch that Return switches.
    function stepsThing(choice) {
        const kind = kindOf(choice);
        return !!choice && prompt.modal && changesState(choice)
            && (kind === "network" || kind === "device") && (held.length === 0 || collecting)
            && holdsMore(choice) && !stepsIn(choice);
    }

    // Whether Return from the find lands on a row rather than doing it: one
    // that changes something, which leaves the line for normal on it, saying
    // what a second Return does (Joel, 2026-11-04: "it is quite dangerous
    // how in insert mode i can type in a name of a wifi network and then
    // hitting enter disconnects from it"). Normal's Return does it.
    // One that asks for words first asks, as Join by Code does, and one
    // asking Joel to be sure is done, since stepping in was the second press.
    // A meeting's row joins, as its row says (Catalogue.js's startsItself).
    function lands(choice) {
        const act = returnOf(choice);
        return !!choice && prompt.modal && prompt.mode === "find" && changesState(choice)
            && !stepsIn(choice) && !stepsThing(choice) && !act.given && !act.sure
            && !sureOf() && !Catalogue.startsItself(act, commandNamed(act))
            && !endsSomething(choice);
    }

    // Whether the step Joel is in asks him to be sure, as Power Off's does.
    function sureOf() {
        return held.length > 0 && !!held[held.length - 1].row?.confirm;
    }

    // Whether a row's act ends, takes away or reaches someone, which no
    // Return runs from any mode (Catalogue.js's endsSomething): the key
    // language's ends flag on its command, or :set's no form for an option
    // whose off ends what it holds (its `ends`, Provider.qml), as Wi-Fi
    // Off's :set nowifi drops the network, where :set nomic ends nothing.
    function endsSomething(choice) {
        return !!choice && prompt.modal && actEnds(choice);
    }

    // Whether a row's act ends something, wherever it's asked from: a
    // terminal's `launcher do` asks it with no line in normal mode.
    function actEnds(choice) {
        const act = returnOf(choice);
        const named = commandNamed(act);
        const set = named.command === "set"
            ? SetWords.setOne(String(commandWords(act).argument ?? ""), setOptions) : null;
        const off = set?.how === "off" && setOptions[set.option]?.ends === true;
        return Catalogue.endsSomething(act, named, off);
    }

    // The line Return writes for a row that ends something, as the menu
    // would write its act chosen: "disconnect", "set nowifi". A step that
    // asked Joel to be sure, as Log Out Now, was the asking, so its line is
    // banged, "logout!", and runs past its confirm rather than asking again.
    function endsLine(choice) {
        const thing = held.length > 0 ? held[held.length - 1].row : choice;
        const line = Commands.actLine(returnOf(choice), true, { called: commandWords,
            table: Options.commands, thing });
        const asked = (!!choice.sure || sureOf()) && line.bang;
        return Commands.written(asked ? Object.assign({}, line, { banged: true }) : line, "");
    }

    // What an ending row's side names for the key that carries it: d with
    // its verb where the row is d's own ending act (Operators.endingOf), else
    // the line Return writes, ":disconnect" (VKCF3Z, 2026-11-05). A row
    // whose side says how it stands rather than what it does, as Sleep's
    // does, says `carries: false`, and the foot alone names its line
    // (VKCF3Z, 2026-11-08).
    function carriedBy(choice) {
        if (!endsSomething(choice) || choice.carries === false)
            return "";
        if (Operators.endingOf(choice, []) === choice) {
            const key = Object.keys(Operators.operators)
                .find(one => Operators.operators[one] === "ending") ?? "";
            return `${key} ${verbOf(choice)}`;
        }
        return `:${endsLine(choice)}`;
    }

    // When the key or button being handled was pressed, on the monotonic
    // clock, or now when it's handling none or its press came with no time
    // (KeyTimes.pressed), so the doubled-key guards time two presses by when
    // they were pressed: timed when the shell got to each, a stall between
    // a bounced pair would part them past the wait, and the second would
    // end the session the first armed.
    function pressedNow() {
        const pressed = KeyTimes.pressed();
        return pressed > 0 ? pressed : KeyTimes.now();
    }

    // When Return last wrote an ending row's line, so a Return doubled
    // with it, a key bounced, doesn't run the line it opened. It's in
    // milliseconds of the monotonic clock, as landedAt is, so a wall clock
    // stepped back can't hold every Return after it as doubled.
    property real linedAt: 0

    // Return on a row that ends something: its command written on the :
    // line, the menu naming what it acts on, for a fresh Return to run.
    function lineFor(choice, at = pressedNow()) {
        commandLine({ typed: endsLine(choice) });
        linedAt = at;
    }

    // Whether a Return pressed at `at` comes so soon after the one that
    // wrote an ending row's line that it's that one doubled, which runs
    // nothing.
    function linedJustNow(at = pressedNow()) {
        return Arming.doubled(at, linedAt, Options.keyTiming.wait);
    }

    // What the last Return did ("ran", "armed", "landed", "entered", "gave", "lined", "held"
    // on a row held still, "waited" when it was taken for one meant for a step that left by
    // itself (guessed), or "" for one doubled), and when it was pressed, heard and done, in
    // milliseconds of the monotonic clock, so a test sees that a name and
    // one Return opens with no wait between.
    property var returned: ({})

    // The row Return last landed on, by its steady id, and the keys the
    // line had taken then, so what it says lasts only until the next key,
    // and when, on the monotonic clock, for landedJustNow.
    property string landedKey: ""
    property int landedKeys: -1
    property real landedAt: 0

    // A landing a step left by itself had to guess, on a row other than
    // the one Joel stepped in from (Held.onItsRow), or on that row until
    // the selection leaves it, or none: the next key, if it's Return,
    // does nothing (the field's onAccepted, as Held.returnUnder says).
    property var guessed: Held.unguessed()

    // A Return held under a guessed landing says so, and what another
    // does, so it never reads as the key lost; after a leave that threw,
    // that another key comes first, as Returns hold until one.
    function heldUnder(broken) {
        console.info(broken
            ? "launcher: Return held, as the step couldn't close by itself"
            : "launcher: Return held, as the step closed by itself under it");
        const hints = Words.field.hints ?? {};
        say([["\u21b5", (broken ? hints.closedBroken : hints.closedUnder) ?? ""]]);
    }

    function land(choice, at = pressedNow()) {
        prompt.toNormal();
        landedKey = steadyId(choice);
        landedKeys = prompt.keysTaken;
        landedAt = at;
    }

    // Whether a row is the one landed on, until the next key.
    function landedOn(choice) {
        return !!choice && landedKey !== "" && prompt.keysTaken === landedKeys
            && steadyId(choice) === landedKey;
    }

    // Whether Return comes so soon after a landing that it's the same
    // Return doubled, a key bounced or pressed twice for one, which does
    // nothing, as a confirm's second Return waits the same while.
    function landedJustNow(at = pressedNow()) {
        return landedKey !== "" && Arming.doubled(at, landedAt, Options.keyTiming.wait);
    }

    // The row that ends the session a first press armed (Arming.js), by
    // its steady id, and the keys the line had taken then, so it stands
    // armed only until the next key.
    property var armed: Arming.rest()

    // Whether a row arms before it's done: Log Out, Reboot and Power Off,
    // each saying what a second press does (`arms`, "logs out").
    function arms(choice) {
        // A gone row arms nothing, by Return or a click, since a second press would do nothing.
        return !!choice && !choice.gone && typeof choice.arms === "string" && choice.arms !== "";
    }

    // Whether a row stands armed, until the next key.
    function armedOn(choice) {
        return arms(choice) && Arming.holds(armed, steadyId(choice), prompt.keysTaken);
    }

    // What an armed row and the foot say a second press does: "again logs
    // out".
    function armedSaid(choice) {
        return String((Words.field.hints ?? {}).again ?? "").replace("{arms}", choice.arms);
    }

    // A press on a row that arms, a Return (`counted` 1, since the line
    // counts it) or a click (0): the first arms it, the next with no key
    // between does it, past its confirm, since arming was the asking, and
    // one doubled with the first does nothing. Says "armed", "ran" or "",
    // as `returned` reads.
    function pressArming(choice, counted, at = pressedNow()) {
        const did = Arming.pressed(armed, steadyId(choice), { keysTaken: prompt.keysTaken,
            counted, now: at, wait: Options.keyTiming.wait });
        armed = did.armed;
        if (did.act === "ends")
            run(Object.assign({}, choice, { confirm: false }), false);
        return did.act === "ends" ? "ran" : did.act;
    }

    // The keys the foot names while the drawer holds them, where the row's
    // Return and arrows do nothing: the way back to the rows and the key
    // list where it's bound there, each as the table first names it
    // (VKCF3Z, 2026-11-05: a lone Return in the drawer named a key that did
    // nothing). Choosing names no way back, since only Escape leaves it,
    // and nothing names Escape, which only ever leaves a mode; VIS and the
    // count already say where you are (VKCF3Z, 2026-11-05).
    function drawerKeys(mode) {
        const words = Words.field.drawer ?? {};
        const named = act => QueryKeys.table.find(one => one.act === act
            && QueryKeys.inMode(one, mode));
        const back = QueryKeys.chosen(mode) ? null : named("rows");
        const list = named("keys");
        return [back ? [ListedKeys.sequenceFace(back.keys[0]), words.back ?? ""] : null,
            list ? [ListedKeys.sequenceFace(list.keys[0]), words.keys ?? ""] : null]
            .filter(key => key !== null);
    }

    // Which way the foot goes, and where Return is dropped, is
    // FootReturn.js's, where tests/safe-word-rows.qml holds it; the keys of
    // each way are the launcher's own, since they read its state. A row
    // whose thing has gone does nothing, so it says no key.
    function keysFor(choice) {
        return FootReturn.keysFor(choice, QueryKeys.paged(prompt.mode) ? prompt.mode : "",
            visual, footWays);
    }
    readonly property var footWays: ({
        drawerKeys: mode => drawerKeys(mode),
        visualKeys: choice => visualKeys(choice),
        rowKeys: choice => rowKeys(choice)
    })

    // Visual's foot, for the selection rather than the cursor row.
    function visualKeys(choice) {
        // In visual, Return opens the selection's rows it can, by count,
        // and the rest is as normal's foot: :, d by the cursor row's ending,
        // y and Space ?, so the way to every key stays (VKCF3Z, 2026-11-05).
        // The colon is drawn furthest from Return, so it gives way first
        // where room is short: Space ? lists it, and d and y are what
        // visual is for.
        const hints = Words.field.hints ?? {};
        const opens = visualRows().filter(row => Catalogue.opens(row, commandNamed(row)));
        return [["\u21b5", Operators.opensSaid(opens.length, Words.field.visual ?? {})],
            [":", hints.commands ?? ""]]
            .concat(operatorKeys(choice), [[hintKey("keys", "visual"), hints.keys ?? ""]]);
    }

    // A row's keys, as the foot says them outside a drawer and visual.
    function rowKeys(choice) {
        // The row landed on says the act a second Return does, its verb in
        // strong and its key in text, as the selected row's name and note
        // are, since it's the one key that changes something now and rank
        // says so where a hue would be one accent too many; the rest is
        // normal's foot, as a landing is normal, so its shape never changes
        // (VKCF3Z, 2026-11-05, its ink 2026-11-13 [df110a81]).
        if (choice === selected && landedOn(choice)) {
            const hints = Words.field.hints ?? {};
            return [["\u21b5", verbOf(choice), Theme.text, Theme.strong],
                [":", hints.commands ?? ""], [hintKey("keys"), hints.keys ?? ""]];
        }
        // A row that arms says its act until a first Return arms it, then
        // what a second does, in strong, as a landing does (VKCF3Z,
        // 2026-11-12, its ink 2026-11-13), normal's foot keeping its shape.
        if (arms(choice)) {
            const hints = Words.field.hints ?? {};
            const first = choice === selected && armedOn(choice)
                ? ["\u21b5", armedSaid(choice), Theme.text, Theme.strong]
                : ["\u21b5", verbOf(choice)];
            return prompt.modal && prompt.mode === "normal"
                ? [first, [":", hints.commands ?? ""], [hintKey("keys"), hints.keys ?? ""]]
                : [first];
        }
        // A row that ends something names the line Return writes at the
        // right end, where Return always is, and before it the key that
        // carries it at once (VKCF3Z, 2026-11-05).
        if (endsSomething(choice))
            return endingKeys(choice);
        // One Return lands on from the find says the act Return leads to,
        // though its first press only lands, since a glyph with no word
        // tells Joel nothing where every other key says what it does
        // (VKCF3Z, 2026-11-07; design.md's Return table), and no arrow,
        // since the find's arrows move the caret.
        if (lands(choice))
            return [["\u21b5", verbOf(choice)]];
        // Going elsewhere keeps Return's own word, where it takes him.
        // Return going in says open, on the find and in normal alike, as
        // oil's Return opens a folder, it being the one way in: stepping in
        // has one word wherever it's done (1JQ9TO, 2026-11-05).
        const more = leadsElsewhere(choice) ? verbOf(choice)
            : ((Words.field.hints ?? {}).open ?? "");
        const stepping = stepsIn(choice) || stepsThing(choice);
        // Normal names its keys by letter and lowercase verb, from the
        // table that does them (the vi-paradigm spec's foot): - up, :
        // commands and Space ?, the way to every key, always.
        if (prompt.modal && prompt.mode === "normal")
            return normalKeys(choice, stepping, more);
        // No arrow is named: where a line is typed they move its caret, and
        // nothing else steps by them (Joel, 2026-11-05). One with nothing to do yet (`still`), as the file chooser's Open
        // the Marked before anything is marked, says no Return at all
        // rather than a word Return wouldn't do (VKCF3Z, 2026-11-03).
        const keys = choice.still ? [] : [["\u21b5", stepping ? more : verbOf(choice)]];
        keys.push(...findTaught(choice));
        // Where the line holds a prompt's words, it says how to get to
        // normal's keys and to the list of them, just before Return
        // (VKCF3Z, 2026-11-05).
        if (holdsWords) {
            const said = Words.field.footKeys ?? {};
            if (prompt.mode === "insert")
                keys.push(["Esc", said.normal ?? ""]);
            keys.push(["Space ?", said.keys ?? ""]);
        }
        return keys;
    }

    // What the find teaches in the foot, by key and lowercase word, since
    // its line holds only the find and how far it narrows (VKCF3Z,
    // 2026-11-05): the key that takes the completion shown; less to type
    // where what's typed is longer than it need be, worked out once, since
    // each start of what's typed asks every pick; and a thing's chord,
    // since its row says its kind where a chord would be. Only the
    // selection's, as the foot says, so the rows' widths never ask it.
    function findTaught(choice) {
        if (!prompt.modal || prompt.mode !== "find" || choice !== selected)
            return [];
        const hints = Words.field.hints ?? {};
        const taught = [];
        // A row Return opens that holds parts, as a program its commands
        // and windows, says Tab goes into them, first, furthest from
        // Return, as normal's foot does, so nothing slides as it comes and
        // goes with the row (Joel, 2026-11-05: "in programs i don't
        // understand how to go to sub commands on a program"). It's the
        // most needed, though, so the others give way before it
        // (footYielding).
        const stepping = stepsIn(choice) || stepsThing(choice);
        if (!stepping && !choice.still && (holdsParts(choice) || !!choice.landsIn))
            taught.push([hintKey("into", "find"), hints.in ?? ""]);
        if (typed !== "" && prompt.ghost !== "")
            taught.push([prompt.completeKey, hints.complete ?? ""]);
        const shorter = enough(choice);
        if (shorter !== "")
            taught.push([shorter, hints.enough ?? ""]);
        else if (taughtChord(choice).length > 0)
            taught.push([chordText(taughtChord(choice)), hints.nextTime ?? ""]);
        return taught;
    }

    // The chord the foot teaches for a row its row doesn't draw: a thing's,
    // whose row says its kind where a chord would be, and a collection's,
    // which opens it straight (whole), at home or not.
    function taughtChord(choice) {
        return kindOf(choice) !== "" ? choice.chord ?? [] : choice.nextTime ?? [];
    }

    // The find's keys that give way first, short of room, in order of
    // need rather than as drawn: the completion, whose ghost the line
    // already shows, then less to type or next time, so Tab in and
    // Return never go (VKCF3Z, 2026-11-06: at "k", "Tab in \u00b7
    // Super+\u21b5 next time \u00b7 \u21b5 start", Tab being Ctrl+]'s
    // named twin since 2026-11-07). Normal's Tab in goes first, as it's
    // drawn furthest, then the operators' d and y, which Space ? lists,
    // so - up and : outlast them: in a step such as a filter of For You,
    // - is the one way back (VKCF3Z, 2026-11-08, on a look's foot at 2
    // saying only "Space ? keys \u00b7 \u21b5 open"). A d marked as lasting
    // gives way after the colon instead (Standing.restYielding). Other
    // modes give way furthest from Return first.
    readonly property var footYielding: {
        const hints = Words.field.hints ?? {};
        if (prompt.mode === "find")
            return [hints.complete, hints.enough, hints.nextTime].filter(word => !!word);
        if (prompt.modal && prompt.mode === "normal" && !visual)
            return Standing.restYielding(hints.in, selected ? operatorKeys(selected) : [],
                hints.commands);
        return [];
    }

    // An ending row's keys: Return and the line it writes, "\u21b5 :disconnect";
    // on the find, how to get to normal's keys; in normal, - up where a step
    // is held, d with its verb where d carries it, else the command line,
    // and the key list.
    function endingKeys(choice) {
        const hints = Words.field.hints ?? {};
        const keys = [["\u21b5", `:${endsLine(choice)}`]];
        if (prompt.mode !== "normal")
            return keys.concat(findTaught(choice));
        if (held.length > 0)
            keys.push([hintKey("out"), hints.up ?? ""]);
        const carried = carriedBy(choice);
        keys.push(carried.startsWith(":") ? [":", hints.commands ?? ""]
            : [carried.slice(0, carried.indexOf(" ")), carried.slice(carried.indexOf(" ") + 1)]);
        keys.push([hintKey("keys"), hints.keys ?? ""]);
        return keys;
    }

    // Normal's keys for a row: Return's act, which goes in where it steps
    // in, - where there's a place to go up to, then : and Space ?.
    function normalKeys(choice, stepping, more) {
        const hints = Words.field.hints ?? {};
        const keys = choice.still ? [] : [["\u21b5", stepping ? more : verbOf(choice)]];
        // A row that opens on Return but holds parts says Tab goes into
        // them, drawn first, furthest from Return, so it is the first to give
        // way, and Space ? stays just before Return (VKCF3Z, 2026-11-07:
        // "Tab in \u00b7 Space ? keys \u00b7 \u21b5 go to").
        if (!stepping && !choice.still && (holdsParts(choice) || !!choice.landsIn))
            keys.push([hintKey("into"), hints.in ?? ""]);
        if (canGoUp)
            keys.push([hintKey("out"), hints.up ?? ""]);
        keys.push(...operatorKeys(choice));
        // The colon opens the command line from rest (QueryKeys.read).
        keys.push([":", hints.commands ?? ""]);
        keys.push([hintKey("keys"), hints.keys ?? ""]);
        // A place's chord, drawn first, furthest from Return, so it gives
        // way first (VKCF3Z, 2026-11-06).
        if ((choice.nextTime ?? []).length > 0)
            keys.splice(1, 0, [chordText(choice.nextTime), hints.nextTime ?? ""]);
        return keys;
    }

    // A key as the foot names it: the first the table gives an act in a
    // mode, normal unless said, drawn as the key list draws it, so a hint
    // names the key that does what it says.
    // Found once an act and mode, since the table never changes and the
    // foot asks it for every listed row as the rows change (2026-11-10).
    function hintKey(act, mode) {
        const asked = `${act}\u241f${mode ?? "normal"}`;
        const known = hintKeys[asked];
        if (known !== undefined)
            return known;
        const row = QueryKeys.table.find(one => one.act === act
            && QueryKeys.inMode(one, mode ?? "normal"));
        const key = row ? ListedKeys.sequenceFace(row.keys[0]) : "";
        hintKeys[asked] = key;
        return key;
    }
    readonly property var hintKeys: ({})

    // d and y where the row has an ending or a copy that its Return isn't,
    // d by the ending's own verb, as docs/design.md's foot says "d
    // disconnect", each by the operator's key (Operators.operators). Only
    // the one row's actions are read, as pendingSaid reads them, and only
    // once it's selected (selectedActions), never in the foot's binding.
    function operatorKeys(choice) {
        return choice === footActions.row ? footActions.keys : [];
    }

    // d and y for a row, from its actions, as operatorKeys says them.
    function operatorKeysOf(choice, actions) {
        const ending = Operators.endingOf(choice, actions);
        const copy = Operators.copyOf(choice, actions,
            one => verbOf(one) === "copy" && !!one.run);
        const keyOf = act => Object.keys(Operators.operators)
            .find(key => Operators.operators[key] === act) ?? "";
        const keys = [];
        // d says what it ends by, as the pending operator's room does
        // (pendingSaid): a window's close, a notice's read or forget, never
        // the verb a row's own action may lack. Marked where it lasts on a
        // foot short of room (Standing.endingKey).
        if (ending !== null && ending !== choice)
            keys.push(Standing.endingKey(keyOf("ending"), ending.ends || verbOf(ending),
                ending));
        // A row whose own act is the copy says y only where Return goes in
        // instead, as an answer holding parts does, since there y is the one
        // way to copy it.
        if (copy && (copy !== choice || copiesOnly(choice)))
            keys.push([keyOf("copy"), (Words.field.hints ?? {}).copy ?? ""]);
        // Each act with a key of its own says it by its name, "e until it's
        // ended" (VKCF3Z, 2026-11-12).
        for (const act of actsWithKeys(choice, actions))
            keys.push([act.actKey, String(act.name ?? "").toLowerCase()]);
        return keys;
    }

    // A row's acts that take a key of their own in normal mode (Words.actKey),
    // never Return's, which is the row's.
    function actsWithKeys(choice, actions) {
        return actions.filter(one => one !== choice && typeof one.actKey === "string"
            && one.actKey !== "");
    }

    // Does the selected row's act keyed by `key`, as the foot names it, and
    // says whether there was one; an act's key means nothing on another row.
    function doKeyed(key) {
        if (selectedActions.row !== selected || selected === null)
            return false;
        const act = actsWithKeys(selected, selectedActions.actions)
            .find(one => one.actKey === key);
        if (act === undefined)
            return false;
        keyActs();
        run(act, false);
        return true;
    }

    // A word the foot says for a key, in place of the keys, until the next
    // key: q's “q does nothing · :q closes”, or “not here” for
    // a key that means nothing in normal, so none is silent.
    property var saying: []
    property int sayingKeys: -1
    readonly property bool sayingNow: saying.length > 0 && (prompt.keysTaken === sayingKeys
        || offerSaid)
    // Where a page offered words (newWork), and what the foot says of it,
    // which stays while its line is held, past the keys Joel types, so he
    // reads where the words came from as he checks them and presses Return
    // (Y2YBTS, 2026-11-20); something else said puts it aside until a held Return says it
    // again (sayOffer), and the line left (onHeldChanged) or its words given (give) ends it,
    // so it never stands over a line it didn't offer.
    property var offerHeld: null
    // What the last page's offer said of where its words came from, kept to
    // the shutting past what ends offerHeld, the closing's own letting go of
    // the line or its words given: the foot may say it still, and shut on, it
    // waited for the next opening as a tell unread (a council, 2026-12-10).
    // A line left while the launcher is up takes it back at once
    // (onHeldChanged).
    property var offerFoot: null
    // Said alone or among the tells an opening said with it (ToldShut.among).
    readonly property bool offerSaid: offerHeld !== null && held.length === offerHeld.depth
        && (JSON.stringify(saying) === offerHeld.told
            || ToldShut.among(toldSaid, saying, offerHeld.foot))
    // Says in the journal that `told`, said or told on a shut launcher as
    // the act asked from outside ran, was dropped: how many words and for
    // which act, as the journal named it where it was asked, never the
    // words, which a session may have written. The walk's own answer says
    // why, where it was still to answer.
    function walkDropped(told) {
        console.info(`launcher: dropped ${told.length} words for no opening, told on a shut `
            + `launcher as ${walkAsked}, asked from outside, ran`);
    }
    // Words that aren't keys, as what an act didn't do and why, say nothing
    // in Return's place, so its last stands at its own width: held there,
    // the why stood a Return's room away from what it was the why of.
    property bool sayingLoose: false
    // Says again where the offered words came from and that Return waits for their end, after
    // another word took the foot's place (Prompt's endWaited).
    function sayOffer() {
        if (offerHeld !== null && held.length === offerHeld.depth)
            say(offerHeld.foot, true);
    }
    // Said while the launcher is shut, as an answer heard after its Return
    // shut it, the word waits for the next opening as a tell does, to lapse
    // as one (ToldShut.saidShut): kept in the foot, it stood on whichever
    // opening came next, since no key comes to a shut launcher to let it go.
    // One said then while a walk from outside runs an act (walkedRun) waits
    // for none: the journal counts it and names the act, never its words,
    // which a session may have written (walkDropped).
    function say(keys, loose) {
        const walked = walkTold !== null;
        const waits = ToldShut.saidShut(toldOnOpen, { up: open || opening, walked },
            { keys, loose }, Date.now());
        if (waits !== null) {
            if (walked)
                walkDropped(keys);
            toldOnOpen = waits;
            return;
        }
        saying = keys;
        sayingLoose = loose === true;
        sayingKeys = prompt.keysTaken;
        toldOutright = null;
    }
    // Lets go of what the foot says as a row is clicked, as a key would: a
    // click on a row is his answer to what the foot says, and no key moved
    // for it, so a refusal he read and then clicked past stood until the
    // shutting, and waited again for the next opening as one unread (a
    // council, 2026-12-10). The line a page offered lists no rows to click,
    // so where its words came from is never the word let go.
    function clickLetsGo() {
        if (sayingNow)
            say([]);
    }
    // The tell said outright while the launcher was open (tellOnOpen), null
    // once anything else is said: kept whole, so one the launcher shuts
    // on unread waits for the next opening as any tell does (closing).
    property var toldOutright: null

    // What an act done once the launcher closed came to, when it wasn't
    // what its row said it would be, as a folder gone between the listing
    // and Return: said once the next time it opens, until the first key,
    // as `say` says a key's word, never as a notice (VKCF3Z, 2026-11-07
    // [4a00987e]). Each tell's words are [mark, word, colour], as the foot's
    // keys are, kept whole beside what it's about and when it was told
    // (ToldShut.js): a newer tell about the same takes its place, another's
    // waits beside it, and one told over a quarter hour before the launcher
    // opens lapses unsaid.
    property var toldOnOpen: []
    // The tells the opening said (sayTold), and the words it said them in,
    // so one can be taken back from the foot while it says them still.
    property var toldSaid: ({ tells: [], said: null })

    // Forgets what's told and not yet read, said in the foot or waiting
    // for the next opening, as a share begins, since it may name what the
    // share hides (secret-asks/Asks.qml). Not yet knowing whether the
    // screen is shared counts as shared, so the journal says how many were
    // forgotten, never their words, for the word lost in a gap to be found.
    // A row kept dimmed where it left (Steady.kept) is its copy as last
    // shown, before the share, so it goes too, from the steps and the
    // rows on screen alike, since a refresh keeps on screen what it shows
    // (Steady.forgottenAt), rather than naming what the share hides until
    // the next key; an arm made before goes, so no Return after the share
    // releases on a line read before it; and every way back goes, since a
    // place held before may be an ask's step, whose name the crumb draws
    // (Steady.shareStarts says what's left).
    function untold() {
        const forgotten = ToldShut.said(toldOnOpen.concat(toldForHim)).length + saying.length;
        toldOnOpen = [];
        toldForHim = [];
        say([]);
        forgetGone();
        const had = wayCounts();
        const wasLetGo = letGoBy;
        const left = Steady.shareStarts({ rows: matches, at: current, back: jumpsBack,
            ahead: jumpsAhead, tags: tagsBack, last: lastPlace }, pairedId);
        if (left.rows.length !== matches.length) {
            matches = left.rows;
            current = left.at;
        }
        jumpsBack = left.back;
        jumpsAhead = left.ahead;
        tagsBack = left.tags;
        lastPlace = left.last;
        markLetGo(wasLetGo, had);
        if (Arming.stood(armed, prompt.keysTaken))
            console.info("launcher: let go of an arm, as the screen may be shared");
        armed = Arming.rest();
        if (forgotten > 0)
            console.info(`launcher: forgot ${forgotten} words told and unread, `
                + "as the screen may be shared");
    }

    // Lets go of the foot's word for a Return held still (run), once what
    // held it may no longer, as a share ending lets an ask arm. Only while
    // the foot still says it (Arming.letsHeldGo): what else it says, or
    // waits to say as the launcher next opens, stays. Any arm goes too
    // (Arming.shareTurns says why). No check reaches this from a share's
    // end, as none shares the screen; closing runs it, but rests the arm
    // itself after (closing, below), so no check sees this arm go.
    property var heldSaying: []
    function unheld() {
        const left = Arming.shareTurns(saying, heldSaying);
        if (left.quiet)
            say([]);
        heldSaying = [];
        // Said in the journal, never the row's name, which a source served;
        // only while open, as closing runs this too, no share having turned.
        if (open && Arming.stood(armed, prompt.keysTaken))
            console.info("launcher: let go of an arm, as a screen share turned");
        armed = left.armed;
        forgetLetGo();
    }
    // Says `told` now if the launcher is open, else keeps it for its next
    // opening as about `about`, the session or act it answers, by default
    // the mark its words open with (ToldShut.aboutOf).
    // Told as an act walked from outside runs (walkedRun), it waits for no
    // opening, shut, and isn't kept as said outright, open: the walk's own
    // answer says it (ToldShut.toldShut, outrightOf).
    function tellOnOpen(told, loose, about) {
        const tell = ToldShut.tell(told, loose, about, Date.now());
        const walked = walkTold !== null;
        if (open) {
            say(told, loose);
            toldOutright = ToldShut.outrightOf(tell, walked);
            return;
        }
        if (walked)
            walkDropped(told);
        toldOnOpen = ToldShut.toldShut(toldOnOpen, tell, walked);
    }
    // Takes back the words `shown` (a tellOnOpen's), from what waits for
    // the next opening and from the foot where it says them still, alone
    // or among what the opening said (ToldShut.untold): the rest said
    // again under the keys they were said under, so they go at the key
    // they'd have gone at.
    // A kept card is up before it's open (cardUp), so it asks open ||
    // opening: asked by open alone, a tell taken back while a kept card
    // waited for its fill cleared every other the card said (#8006's round).
    function untell(shown) {
        toldOnOpen = ToldShut.without(toldOnOpen, shown);
        const left = ToldShut.untold(toldSaid, saying, shown, (open || opening) && sayingNow);
        toldSaid = left.state;
        if (left.foot === null)
            return;
        const keys = sayingKeys;
        say(left.foot, left.loose);
        if (left.foot.length > 0)
            sayingKeys = keys;
    }
    // Says `tells` in the foot, kept as what the opening said.
    function sayTells(tells) {
        const said = ToldShut.said(tells);
        say(said, tells.length > 0 && tells.every(one => one.loose));
        toldSaid = { tells, said };
    }
    // Says `told` beside the tells the opening said, while the foot says
    // them still, as if it had waited with them, else as tellOnOpen says
    // it: under the keys they were said under, so it goes at the key they
    // go at, never saying again what a key let go.
    function tellBeside(told, loose, about) {
        if (!(open || opening) || !sayingNow || saying !== toldSaid.said) {
            tellOnOpen(told, loose, about);
            return;
        }
        const keys = sayingKeys;
        sayTells(ToldShut.waiting(toldSaid.tells,
            ToldShut.tell(told, loose, about, Date.now())));
        sayingKeys = keys;
    }
    // Says what waits to be told as the launcher opens, but for what lapsed,
    // which the journal counts, never its words, which a source served. As
    // a kept card fills in (`beside`), what came since it was drawn is said
    // beside what it said then, while the foot says that still
    // (ToldShut.besides).
    function sayTold(beside) {
        const due = ToldShut.due(toldOnOpen, Date.now());
        toldOnOpen = [];
        if (due.lapsed > 0)
            console.info(`launcher: let ${due.lapsed} words told lapse, `
                + "told over 15 min before it opened");
        if (due.said.length === 0)
            return;
        sayTells(ToldShut.besides(toldSaid, saying, beside === true && sayingNow, due.tells));
        Report.say(`told ${JSON.stringify(due.said)}`);
    }

    // What q says, on the rows and in the drawer alike: with :q at the
    // right end, where Return stands, so it reads q then :q.
    function sayQuit() {
        const hints = Words.field.hints ?? {};
        say([[":q", hints.quits ?? ""], ["q", hints.quit ?? ""]]);
    }

    // What h or l says on a row, which has no line to move along: that it
    // means nothing here, and Vim's way in or out beside it, at the right
    // end where Return stands, so it reads "l not here \u00b7 \u21b5 open" and
    // "h not here \u00b7 - up" (the vi-paradigm spec, Normal). Each key is
    // the table's, so neither names one that does nothing; Backspace is h.
    function sayTheWay(act) {
        const hints = Words.field.hints ?? {};
        const way = act === "intoSaid" ? [hintKey("run"), hints.open ?? ""]
            : [hintKey("out"), hints.up ?? ""];
        say([way, [hintKey(act), hints.notHere ?? ""]]);
    }

    // A key as the foot says it: its mark, then its word where it has one.
    function saidKey(key) {
        return key[1] === "" ? key[0] : `${key[0]} ${key[1]}`;
    }

    // How far in the foot's keys may reach and how wide Return's place is,
    // so they hold still. Said for the selected row alone, the keys moved
    // as the arrows went from a row that opens to one with more behind it,
    // and squeezed how things stand beside them from words to glyphs and
    // back (Joel, 2026-10-25: "jumpy ... at home arrowing around"). So
    // Return, last at the right end, keeps a place as wide as the widest
    // it's been said since the launcher opened, and how things stand keeps
    // clear of where the widest set of keys has reached. The rest sit just
    // before Return, each as wide as it is: a place kept for every key any
    // row had left holes between them as soon as Joel typed ("the
    // whitespacing ... is all fucked up"), and took room from how things
    // stand that no row used. Both only grow while the
    // launcher's open, and only as the rows change, so nothing gives way
    // under the selection. Return's place opens as wide as the widest
    // Return word, so the first letter typed doesn't move it: grown only
    // as rows came, Return moved in as soon as Joel typed, since home's
    // rows say less than what a letter finds. The keys before it hold no
    // room until a row says them.
    // Chosen as each opening's room is set (footReset), since a binding
    // would weigh the verbs once, maybe before the foot's face had loaded
    // and measured them all alike (Y2YBTS, 2026-11-05). Weighed again only
    // once the words file or the face has changed (Pacing.verbRoom): every
    // opening walking 1,803 things' verbs was its slowest part after the
    // first, 8 to 11 ms of the 30 to 39 before it could draw (2026-11-10).
    property string footVerbRoom: "connect"
    // The words and the face the room was last weighed in, with how many
    // things that opening weighed, said with its time (openingsTimed).
    property var footVerbsWeighed: null
    property int openVerbsWeighed: 0

    // The widest verb the words file names, in any of its states, as the
    // foot draws it after Return (VKCF3Z, 2026-11-05: "Hold room at the
    // far end for the widest Return word the words file names"). A room
    // kept for "connect" alone let "\u21b5 brighten" move Return on the
    // first letter; "connect", which a network's source says, stays the
    // least. A source's own wider verb may still move it once. Each
    // distinct verb is weighed once (launcher/WidestVerb.js): the first
    // opening since the shell started, with nothing weighed yet, measured
    // every one of about 1,803 things' verbs twice, against the widest so
    // far, 6 to 8 ms of the 141 and 209 ms before its frame (2026-11-27),
    // though most things share a handful of verbs.
    function widestVerb(things) {
        return WidestVerb.among(things, verb => statusLine.keys.advance("\u21b5", verb));
    }
    // Weighs the foot's verb room where the words or the face changed since it last was
    // (Pacing.verbRoom), and gives how many things it walked, none where the room stood.
    // Each opening asks, and so does the shell as it warms (warmNext), so the first opening
    // since it started finds the room weighed: weighed there, its 8 ms sat in the first 28
    // ms after the card was shown, 5 under what a late tick is (feltPace), and whatever else
    // woke in that gap tipped it over. Joel's first openings after seven switches were
    // usable in 86, 7, 11, 83, 13, 22 and 77 ms (8 and 9 December), and the lab's first
    // openings were past 30 ms in 28 of 42 weighed there and 9 of 70 weighed ahead
    // (LAB_WHOLE = "kept", 2026-12-09), each of those 9 with Agents' rows wrapping in its
    // longest stall. A face that loads after warming is weighed again by the opening that
    // finds it changed.
    function footVerbsWeigh() {
        const weighed = Pacing.verbRoom(footVerbsWeighed, Words.all,
            statusLine.keys.measured, words => widestVerb(words.things ?? []));
        const walked = weighed === footVerbsWeighed ? 0 : (Words.all.things ?? []).length;
        footVerbsWeighed = weighed;
        footVerbRoom = weighed.widest;
        return walked;
    }
    // Return and its widest word on the find, where the launcher opens,
    // and the completion key the first letter brings, since room is held
    // only for what a mode draws (VKCF3Z, 2026-11-05): held for
    // Shift+Return's "below" and the right arrow too, which no foot on the
    // find draws, it cut the date at 1.5 beside an empty stretch; held for
    // Return alone, "Ctrl+Y complete" on the first letter cut it then and
    // slid every fact after it. Tab in is drawn on the find beside a
    // row holding parts, so it's held too: left out, the first letter
    // picking a program slid the keys in by its width. A row's own keys
    // grow it as they come (noteKeys).
    readonly property var footKeysRoom: [["\u21b5", footVerbRoom],
        [hintKey("into", "find"), (Words.field.hints ?? {}).in ?? ""],
        [prompt.completeKey, (Words.field.hints ?? {}).complete ?? ""]]
    // What normal says beside Return at home: the commands and the keys,
    // kept while normal is taken rather than from the opening. Kept from
    // the start, it cut the battery's charge from the glance on the find,
    // which never gives way; - up is said only once a step is held, and
    // Tab in only on a row holding parts, whose rows grow the room as
    // any row does.
    readonly property var footNormalRoom: [["\u21b5", ""], [":", "commands"],
        ["Space ?", "keys"]]
    // Return's place, as wide as the widest Return said since the launcher
    // opened, its marks and its word whole: kept by its word alone, a
    // Return said with the right arrow beside it, as a collection's "see
    // all", was wider than the place and moved its marks along from a
    // category's (Joel, 2026-10-25: "jumpy ... at home arrowing around").
    property real footReturnWidest: 0
    property real footKeysWidest: 0
    // The step and what's typed that the foot's room was last weighed for.
    property string footWeighedFor: ""
    // Each row's keys as the foot weighed them for that and the mode, for
    // it and the last places shown, newest first (Pacing.weighingAmong),
    // with how many rows were weighed afresh in all, for the check that an
    // act changing one row weighs none but it.
    property var footRowsWeighed: []
    property int rowsWeighed: 0
    // How many times the foot weighed any row afresh, so an opening says
    // how often it weighed its rows before its frame (openDrawn).
    property int keysWeighings: 0
    // How many figures the chosen count holds room for: as many as the
    // place has rows, three while the drawer is out, and only ever more
    // within a place, so rows arriving with no key pressed, as a scan's,
    // or the drawer going back in never narrow the facts (Y2YBTS,
    // 2026-11-06: Joel's "nothing moves on its own").
    readonly property int footFiguresNow: drawerCard.out ? 3
        : String(Math.max(1, matches.length)).length
    property int footFiguresWidest: 1
    onFootFiguresNowChanged: footFiguresWidest = Math.max(footFiguresWidest, footFiguresNow)

    // Return's place starts from nothing and grows from the rows it may
    // name, as design.md's foot says: on the find those what's typed lists,
    // weighed afresh as each keystroke changes it (noteKeys); in normal and visual
    // the place's own rows, weighed again as the place changes, since room
    // for a verb no row there can say ranks nothing, and over two windows
    // in visual it cost the foot its y (VKCF3Z, 2026-11-06). Held as wide
    // as the widest verb words.json names, it left a gap before "\u21b5
    // start" on "chrome" (VKCF3Z, 2026-11-07). The keys' room keeps that
    // widest verb all the same (footKeysRoom), so the facts never slide
    // as Return grows; only the keys move, toward it.
    function footReset() {
        footReturnWidest = 0;
        footKeysWidest = keysWide(footKeysRoom);
        footFiguresWidest = footFiguresNow;
    }

    // The keys `told` that fit the foot's `room`, those furthest from
    // Return giving way first (Standing.keysFitted), counted for stepFits
    // with the facts' fittings (standing.fitNow) in a plain object, since a
    // property read and written as they're fitted would fit them again.
    // Several tells an opening said give way a whole tell at a time first
    // (ToldShut.fitting), so one's why never stands beside another's what.
    // What the foot says (say), still too wide then, is cut at a whole word
    // behind an ellipsis, its name first (Standing.toldCut): keys give way
    // whole, and a tell, which has nothing to give way, ran over the facts
    // and past the card, loose or in Return's place as a refusal's is.
    // Anything the foot says in place of the keys is cut so, a key's word
    // ("not here") as a tell is, since each is words that would otherwise
    // run over; a row's own keys, which say nothing, are never cut.
    readonly property var footFitted: ({ keys: 0, facts: 0 })
    function keysFittedIn(told, loose, room) {
        footFitted.keys += 1;
        const wide = keys => keysWide(keys, loose);
        const whole = toldSaid.tells.length > 1 && ToldShut.sameWords(told, toldSaid.said)
            ? ToldShut.fitting(toldSaid.tells, keys => wide(keys) <= room) : told;
        const fitted = Standing.keysFitted(whole, wide, room, footYielding);
        const said = loose === true || (sayingNow && told === saying);
        return said ? Standing.toldCut(fitted, wide, room) : fitted;
    }

    // How wide a row's keys are, Return in its place, or loose (say) at
    // its own width.
    function keysWide(told, loose) {
        if (told.length === 0)
            return 0;
        return told.slice(1).reduce((sum, key) => sum + statusLine.keys.spacing
            + statusLine.keys.advance(key[0], key[1]), loose === true
            ? statusLine.keys.advance(told[0][0], told[0][1]) : returnPlace(told[0]));
    }

    // How wide Return's place is beside what it says now.
    function returnPlace(key) {
        return Math.max(statusLine.keys.advance(key[0], key[1]), footReturnWidest);
    }

    function noteKeys() {
        // A weighing can set off another within it, after a change, so
        // each asks afresh and gives the outer one its answers back.
        const outer = actsWeighing.rows;
        const outerNamed = actsWeighing.named;
        const rows = new Map();
        const named = new Map();
        actsWeighing.rows = rows;
        actsWeighing.named = named;
        try {
            weighKeys();
        } finally {
            actsRowsAsked += rows.size;
            namedRowsAsked += named.size;
            actsWeighing.rows = outer;
            actsWeighing.named = outerNamed;
        }
    }
    function weighKeys() {
        // A keystroke that changes what's typed changes every row, and a row
        // no longer listed can't be named, so it holds no room: the room is
        // weighed afresh for the rows the text now lists, and grows only as
        // more of them come or the cursor moves among them. Held from a
        // letter passed, Sleep's ":suspend" on "s" left a gap before
        // "\u21b5 more" once "swayimg" was typed (VKCF3Z, 2026-11-07).
        const weighing = `${stepsTaken}|${typed}`;
        if (weighing !== footWeighedFor) {
            footWeighedFor = weighing;
            footReset();
        }
        // A row weighed before for these is the same keys at the same
        // widths, so only a row new to them is weighed. The selection says
        // more than its keys elsewhere, and visual's keys move with its
        // rows, so those are weighed each time (keysFor).
        // Held for the last few places shown, so one shown again, as a
        // chord's kept place is, weighs only its rows new since then.
        // Held by the step, not what's typed: a row found alike by the
        // next letter is the same row (Member.js's copiedAgain), and held
        // by what's typed, each letter weighed every row it kept again:
        // the keys lab's "c" and "co" called keysFor 1,400 times over 20
        // letters, 123 ms of their weighing, profiled (2026-11-15). The room is still weighed afresh
        // for each letter's rows, above; only their keys are kept. The
        // place as shown is held apart from a search in it, so a backspace
        // back to it finds its own rows still weighed.
        const searching = typed === "" ? "place" : "search";
        const held = Pacing.weighingAmong(footRowsWeighed,
            `${stepsTaken}|${searching}|${holdsWords}|${prompt.mode}`,
            { words: Words.all, face: statusLine.keys.measured }, typed === "");
        footRowsWeighed = held;
        const kept = held[0];
        const before = kept.weighed;
        const weigh = row => weighedKeys(keysFor(row));
        const afresh = row => {
            Pacing.keptRow(kept, row);
            return weigh(row);
        };
        // A run of rows alike in their keys, as Emoji's, is weighed once.
        // Where they stand is kept with a list shown again, as a backspace
        // back to Emoji's whole list shows it (RowsKept.said).
        const alike = Pacing.weighedWith(matches, RowsKept.said(listedLately, matches,
            "weighedAt", () => Pacing.weighedAt(matches)), selected);
        const listed = asking ? alike.concat([asking]) : alike;
        const said = listed.map(row => row === selected || visual ? afresh(row)
            : Pacing.weighedRow(kept, row, weigh)).filter(one => one.keys.length > 0);
        rowsWeighed += kept.weighed - before;
        if (kept.weighed > before)
            keysWeighings += 1;
        // Room for the drawer's own only once the keys have gone in, so
        // the rows' foot never gives up room to keys they don't show.
        // Choosing, the drawer names no key, so it takes no room.
        const drawn = QueryKeys.paged(prompt.mode) ? drawerKeys(prompt.mode) : [];
        if (drawn.length > 0)
            said.push(weighedKeys(drawn));
        if (prompt.mode === "normal")
            said.push(weighedKeys(footNormalRoom));
        const place = Math.max(footReturnWidest, ...said.map(one => one.returnWide));
        // Said as it grows, so a test sees which row's Return took the
        // room, though the foot shows only the selection's.
        if (place > footReturnWidest) {
            const widest = said.find(one => one.returnWide === place);
            Report.say(`foot room for ${widest.keys[0].join(" ")}`);
            footReturnWidest = place;
        }
        const wide = Math.max(footKeysWidest,
            ...said.map(one => one.restWide + Math.max(one.returnWide, footReturnWidest)));
        if (wide > footKeysWidest)
            footKeysWidest = wide;
    }

    // Keys with how wide Return is, its marks and its word, and how wide
    // the rest are after it, as keysWide adds them.
    function weighedKeys(keys) {
        if (keys.length === 0)
            return { keys, returnWide: 0, restWide: 0 };
        return { keys, returnWide: statusLine.keys.advance(keys[0][0], keys[0][1]),
            restWide: keys.slice(1).reduce((sum, key) => sum + statusLine.keys.spacing
                + statusLine.keys.advance(key[0], key[1]), 0) };
    }

    // The widest that graphed rows have said at their right in this step,
    // in characters, so the graphs' column only ever widens until a key
    // changes the step: worked out afresh from the rows shown, it moved
    // every graph and cut every name somewhere else each time a figure
    // grew or shrank by a digit.
    property int figuresWidest: 0
    property string figuresStep: ""
    // The same for what every row says at its right, so where a name is
    // cut holds still as "working" becomes "needs you" and back: worked out
    // afresh, each title's cut crept left and right as its side changed
    // (the launcher audit's finding 31, Joel's yes on 2026-10-26).
    property int sidesWidest: 0

    function noteFigures() {
        const step = `${held.map(each => steadyId(each.row)).join("/")}|${typed}`;
        // A side that counts on by itself holds room for the widest it
        // reads until it grows a figure (its `sideWidest`), since it's
        // measured only when its row is made.
        const said = row => ((held.length === 0 ? kindOf(row) : "")
            || ((row.chord ?? []).length > 0 ? ""
                : typeof row.counts === "function" ? row.sideWidest ?? row.side ?? ""
                : row.side ?? "")).length;
        const now = Math.max(0, ...matches.filter(row => !!row.graph).map(said));
        const sides = Math.max(0, ...matches.map(said));
        if (step !== figuresStep) {
            figuresStep = step;
            figuresWidest = now;
            sidesWidest = sides;
            return;
        }
        if (now > figuresWidest)
            figuresWidest = now;
        if (sides > sidesWidest)
            sidesWidest = sides;
    }

    // The shortest way the foot's facts have had to read since the launcher
    // opened (Standing.js's fittedFrom), which they never read longer than
    // until it closes.
    property int footStage: 0
    // The room each of the foot's facts has needed since the launcher
    // opened, by its label and the way it reads, which it keeps: the
    // battery going from 100% to 99%, or the agents from "10 working" to
    // "9 working", slid every fact after it (the launcher audit's finding
    // 32, Joel's yes on 2026-10-26). Kept for each way, so a fact shrunk
    // to its glyph doesn't keep the room its words took.
    property var factsWidest: ({})

    // A step of its own has notes of its own, so the field's right end
    // takes the room they need afresh (Prompt.qml's steady). Known by the
    // path, since a refresh makes the same steps again.
    readonly property string stepsTaken: held.map(step => steadyId(step.row)).join("/")
    onStepsTakenChanged: prompt.forget()

    // How many times the rows have been made, and how many rows drawn
    // afresh, for the check that a refresh redraws only what changed.
    property int rowsMade: 0
    property int rowsDrawn: 0
    // And how many of those were built from nothing rather than taken
    // from the rows let go, for the check that a step takes its rows from
    // those it let go.
    property int rowsBuilt: 0
    // The lists shown lately, with what was worked out over their rows
    // (RowsKept.lately), and how many times a key listed one again.
    property var listedLately: []
    property int listedAgain: 0

    // The same rows listed lately are that list again, as a backspace back
    // to a place's whole list lists them, so what was worked out over every
    // one of them is kept (RowsKept.lately).
    function listedAs(given) {
        const rows = unheaded(given);
        const again = RowsKept.again(listedLately, rows, matches);
        if (again !== rows)
            listedAgain += 1;
        return again;
    }

    // Where the rows drawn stand, the glyph and hue an act of its own
    // without them wears and whether they're home's, told as their rows
    // come rather than as held moves (RowsPlace.js), as the list keeps
    // them (list.keep): once the rows of a place left are aside, so they
    // never redraw for the place they give way to, and before the new
    // ones are laid out, so none is laid out twice. A refresh in the
    // place they stay in redraws none. A move of held that brings no
    // new rows tells them once it's done.
    property string rowsGlyph: ""
    property string rowsHue: ""
    property bool rowsAtHome: true
    function rowsPlaced(laid) {
        // Told while the rows drawn are still the last ones, it redraws
        // rows about to go, as home's did for each kept opening, about
        // 3 ms (ZINAWZ, 2026-11-11); counted for the check that it isn't.
        if (list.rows !== matches)
            rowsToldEarly += 1;
        // Told once the rows given were laid out, it lays each out again
        // for its place; counted for the check that it isn't.
        if (laid && !RowsPlace.told(root, held))
            rowsToldLate += 1;
        RowsPlace.tell(root, held);
    }
    property int rowsToldEarly: 0
    property int rowsToldLate: 0
    // How long weighing the keys of the rows just listed took, in ms, which
    // a key's showing says beside its laying: every row's foot is weighed
    // as it's listed, not only those drawn (Trials.qml's composed), on the
    // rows' finer clock, since a showing's putting in is told less it.
    property real keysWeighing: 0
    // How long the drawers that joined the key took to make, in ms, summed
    // since a showing began, each made as the selection moved inside the
    // showing's putting in or selecting (Trials.showingSplit); one made
    // outside a showing is summed, then dropped as the next begins.
    property real drawerJoining: 0

    onMatchesChanged: {
        // Rows that came put a heading where the selection is: it rests on
        // the row under it.
        if (Headings.isHeading(matches[current]))
            current = Headings.off(matches, current, current);
        // The selection's start keeps to the row it began on, as the
        // cursor does (compose's Steady.selection), so rows arriving above it
        // never move what d would take from what's tinted.
        if (visualFrom >= 0)
            visualFrom = Operators.heldFrom(matches, visualId, visualFrom, Rank.identity);
        // Each kept place's rows and home's stay worked out while they're
        // kept, so a chord opening one never works them out again.
        listedLately = RowsKept.lately(listedLately, matches,
            placesKeptEvery().map(kept => kept.matches).concat([homeKept]));
        rowsMade += 1;
        const landing = KeyTimes.now();
        landed();
        // Each part said apart in a kept opening's rows (openSplit).
        openSplit("rows' landing", landing);
        const weighing = KeyTimes.now();
        noteKeys();
        keysWeighing = KeyTimes.now() - weighing;
        openSplit("rows' keys weighed", weighing);
        const noting = KeyTimes.now();
        noteFigures();
        noteDigits();
        openSplit("rows' figures", noting);
    }
    onAskingChanged: noteKeys()
    Connections {
        target: prompt
        function onModeChanged() {
            root.readSelectedActions();
            // The foot's room starts again for each mode, which changes
            // what it draws, so the glance never gives way to keys a mode
            // no longer shows, as normal's once back on the find (QIFT5D);
            // and its facts' forms with it, which within one mode only
            // shorten, or a form normal forced would outlive it (Y2YBTS).
            root.footReset();
            root.footStage = 0;
            root.factsWidest = {};
            root.noteKeys();
        }
    }

    // A verb as the foot says it, one word (Joel, 2026-10-24: "Switch to
    // it" was too many): a turn by the way it goes ("off"), a verb that's
    // one with the way it goes whole ("log out", "put back", whose first
    // word alone says nothing, Go To's "go to", so the foot names the act
    // by its name, as VKCF3Z ruled on 2026-11-07, and "start afresh", which
    // says it won't reopen what was), a verb with how many it takes whole
    // (the file picker's "open 2", which said "open" while it would answer
    // two gathered files), anything else by its first word.
    readonly property var phrasal: ["in", "out", "back", "to", "afresh", "again"]

    function oneWord(verb) {
        const said = verb.split(" ");
        if (said[0] === "turn" && said.length > 1)
            return said[said.length - 1];
        return said.length === 2 && (phrasal.includes(said[1]) || /^\d+$/.test(said[1]))
            ? verb : said[0];
    }

    // A chord as words, for the foot: its keys joined by +, those pressed
    // one after another a space apart, as Chord draws them.
    function chordText(keys) {
        return (keys ?? []).map((key, index) => index === 0 ? key.text
            : `${key.after === true ? " " : "+"}${key.text}`).join("");
    }

    // The word that found a row by what else it's called ("sleep" for
    // Suspend the machine), shown after its name, so a row is never named
    // by a word it doesn't say and Joel can see why it's there. Its
    // keywords hold its name too, so a search can say some words of each;
    // only the others are shown (Fuzzy.js saidAs), read as the find made
    // them ready rather than made ready again on each key.
    function saidAs(row) {
        const words = row?.keywords ?? null;
        return Fuzzy.saidAs(typed, row ? row.name : "",
            words && words.folded !== undefined ? words : words?.text ?? "");
    }

    // The fewest letters that reach a row from what's typed: the shortest
    // start of it that's learned to mean this row. Said in the foot when
    // it's shorter than what was typed, so the habit gets quicker by itself.
    function enough(row) {
        const letters = Fuzzy.plainly(typed);
        if (!row || letters.includes(" "))
            return "";
        // What's found at a shorter start isn't known, so any row picked
        // there counts against this one, and it's said only when sure.
        const there = Rank.maybeThere(foundHere);
        for (let length = 1; length < letters.length; length++) {
            const start = letters.slice(0, length);
            if (picks.latched(start, there, Joined.rowsNamed(namedAs, start)) === row.key)
                return start;
        }
        return "";
    }

    // What's latched for what's typed, worked out once a search, and the
    // rows it found, by key, each with the fewest letters it's learned at
    // (Rank.js's leastOf), so a row that's gone counts for nothing.
    property string latch: ""
    property var foundHere: ({})

    // The keys of the rows named each name, so a name typed whole is first
    // over another row latched there (Rank.js's latched).
    readonly property var namedAs: choicesIndexed.namedAs

    // Every row there is now, by key, each with the fewest letters it's
    // learned at, for forgetting the picks of those that are gone: what the
    // main search finds from, and what each collection holds. Made only
    // when something's picked, from every collection, wanted or not, so a
    // collection that can name its rows' keys without making its rows says
    // them in keysKnown(), as People does.
    function knowing() {
        const out = {};
        const add = row => {
            if (row && row.key)
                out[row.key] = Rank.leastOf(row);
        };
        choices.forEach(add);
        for (const source of collections)
            (source.keysKnown?.() ?? source.everything()).forEach(add);
        return out;
    }

    // The names a row had before the glossary renamed it (words.json's
    // `once`, or the row's own for one whose key isn't a word's, as a
    // connection's): they still find it, and are never shown, so a rename
    // never loses a row (Joel, 2026-10-26: "i didn't know its name had
    // changed, i was used to calling it caffeinate").
    function oldNames(row) {
        const id = String(row.key ?? "").replace(/^(?:category|collection|answer|place):/, "");
        return row.once ?? row.category?.once ?? Words.of(id).once ?? [];
    }

    // "Once called Caffeinate." below a row found by a name it had and not
    // by its own, so the new name is learned as it's used.
    function onceCalled(row) {
        const typed = Fuzzy.plainly(root.typed);
        if (typed === "" || startsAWord(row.name ?? "", typed))
            return "";
        const old = oldNames(row).find(name => {
            const plain = Fuzzy.plainly(name);
            return plain.startsWith(typed) || typed.startsWith(plain);
        });
        return old ? `Once called ${old}.` : "";
    }

    // A row's own words, with the names it had and those a machine adds
    // for it (jitsusama.quickshell.launcher.synonyms), so a habit of Joel's
    // finds it. Made once for each row, and never twice for the same one.
    function withSynonyms(row) {
        if (row.synonymised)
            return row;
        const more = (Providers.launcher.synonyms[row.key] ?? []).concat(oldNames(row));
        if (more.length === 0)
            return row;
        row.keywords = Fuzzy.kept([row.keywords ? row.keywords.text : ""].concat(more)
            .join(" ").trim());
        row.synonymised = true;
        return row;
    }

    // How often each thing's been picked, taken as the launcher opens, so
    // what it orders holds still while it's open.
    property var often: ({})
    // How much each thing's been picked lately, faded as Picks.qml weighs
    // picks and taken with `often`, so a program known by its later words
    // (Rank.js's rowTier) is one Joel opens now, not one he once did.
    property var lately: ({})

    // With nothing typed, home is the same rows every time, each in its
    // one place, as the approved proposal sets them
    // (attachments/launcher-proposal.md under the launcher's quest): Now
    // first, saying what's on or waiting this moment, then each place, a
    // context of its own, saying what it holds, so one glance reminds Joel
    // what there is. Each thing has one home among them, and nothing else
    // is here. What each row says is read as the launcher opens and held
    // while it's open, so nothing moves under him.
    // How many characters a row's name and what it holds have room for.
    function rowRoom() {
        return Math.floor((list.width - 2 * card.inset - glyphColumn
            - Theme.space.rung.groups - Theme.space.rung.apart)
            / Math.max(1, rowFace.advanceWidth("0")));
    }

    function home() {
        // Now is home's first row, not a group of its own, so the rows sit
        // a row apart from the head's hairline to the foot's (VKCF3Z,
        // 2026-11-05).
        return Words.home.map(id => homeRow(id)).filter(row => row !== null);
    }

    // One of home's rows: the row its place is everywhere else, made by
    // the one function that makes it there (VKCF3Z, 2a429f67, on Joel's
    // "i don't like how the title and values on the home screen differ
    // from every other sub-menu"). A place that's one answer, as Disk is,
    // is there by name with nothing after it until the machine can say,
    // as before its first reading is back, so home never gains a row
    // while it's open, and Return leaves it open rather than closing on
    // nothing.
    function homeRow(id) {
        const row = resolved(id);
        if (row)
            return row;
        const entry = Words.of(id);
        if (!entry.name)
            return null;
        return {
            key: `place:${id}`,
            name: entry.name,
            glyph: Words.glyph(id),
            hue: "voice",
            plain: true,
            chord: [],
            side: "",
            count: "",
            verb: "open",
            stays: true,
            run: () => {}
        };
    }

    // A collection as one row, at home and in a place such as Desktop:
    // Return or the right arrow opens all of it. Read whole, it says how it
    // stands at its right, or that it holds none, or how many it holds, and
    // names what it holds in its drawer (PlaceRow.js); a row the search
    // finds isn't read, since naming it would read all of it at every
    // change (`named`).
    function whole(source, gap, read = true) {
        const collection = source.collection;
        const name = source.settings.name;
        const opener = Shortcuts.actions.find(action => action.opens === name);
        const title = collection.title ?? collection.noun;
        // What it holds is read once, for its names and for its count. A
        // place that says how it stands itself (saysAtHome) isn't read for
        // its rows at all, so they wait to be wanted (Wanted.js), and it
        // names what it holds without making them, as Agents does.
        const rowsRead = read && !source.saysAtHome;
        const held = rowsRead ? source.everything() : [];
        const members = !read ? [] : rowsRead ? source.memberNames(held)
            : source.memberNames();
        const none = members.length === 0 ? collection.none ?? "" : "";
        const says = read ? sidesOf(source) : { side: "", sideItems: [] };
        const side = read ? PlaceRow.side(says.side,
            rowsRead ? source.counted(held) : "", none) : "";
        const row = {
            key: `collection:${name}`,
            verb: "open",
            name: title,
            plain: true,
            note: source.noted(),
            glyph: collection.glyph,
            hue: "voice",
            // No row draws the chord that opens it straight: the foot
            // teaches it as the next time's way while it's the cursor row,
            // and the row's far end is its say's. Drawn on Now, Super+O
            // stood alone at the row's end and read as a stray "+ 0"
            // (VKCF3Z, 2026-11-06), and Desktop's collections now read as
            // home's do (2a429f67).
            chord: [],
            nextTime: opener ? opener.chord : [],
            // How it stands, or how many it holds, at its right, where a
            // row's figure stands (VKCF3Z, 2026-11-05); holding none, it
            // says so there as a run, never the sentence an empty place
            // says inside (VKCF3Z, 2026-11-08, dae7fb67).
            side: side,
            // The same as items, where it gives way by them, as Now's first
            // thing waiting does (Now.qml's homeItems).
            sideItems: says.sideItems,
            // Nothing after its name, as no other row says there; what it
            // holds is named in its drawer (VKCF3Z, dae7fb67).
            count: "",
            // Holding none, its drawer says the place's own sentence for it,
            // but only once read, since one not read may hold some.
            drawer: PlaceRow.drawer(title, members, placeSaid, { holding: collection.holding ?? "",
                empty: read ? collection.empty ?? "" : "" }),
            gap: gap,
            opens: name,
            from: source,
            chip: collection.noun,
            title: collection.title,
            ask: collection.ask,
            lead: collection.glyph,
            leadHue: "voice",
            verbs: () => root.everythingOf(source)
        };
        // A collection with a plate of its own, as Now's moment is
        // (Now.qml), shows it beside its row: by `placePlate` alone, since
        // Home Network's and WARP's `plate` make one of their rows' plates
        // and, asked with nothing, threw on every opening that listed them
        // (the net, 2026-11-09).
        return typeof source.placePlate !== "function" ? row
            : Object.assign(row, { plated: true, drawer: () => source.placePlate() });
    }

    readonly property bool atHome: typed === "" && held.length === 0
    // Whether anything's typed, what a source's wanted reads rather than
    // what is, so it's asked again only as this turns (launcher/Wanted.js).
    readonly property bool typing: typed !== ""

    // Whether a source's rows are wanted now (launcher/Wanted.js), which
    // each source's own wanted asks.
    function wants(source) {
        return Wanted.wanted({ cataloguing: cataloguing, open: open, held: held,
            becoming: Object.values(becoming), typing: typing, entering: entering,
            viewing: viewing }, source);
    }
    // Whether the command line is over a viewer's, where no row is shown,
    // so none is wanted (launcher/Wanted.js).
    readonly property bool viewing: over !== null
    // The place into() opens, from before the launcher opens until its
    // step is held, so no source home names is wanted in between.
    property var entering: null

    // A collection's matches with those picked before for what's typed
    // first, most picked first, the rest in their order.
    function learnedFirst(found, letters) {
        const learned = picks.weights(letters);
        const before = found.filter(row => learned[row.key]);
        if (before.length === 0)
            return found;
        return Order.sorted(before, (a, b) => learned[b.key].weight - learned[a.key].weight)
            .concat(found.filter(row => !learned[row.key]));
    }

    // Shift+Return, as a chord beside a verb that does what it does.
    readonly property var belowChord: [
        { text: "\u21e7", wide: false },
        { text: "\u21b5", wide: false }
    ]

    // What's been stepped into, each with the rows it offers and where the
    // step before it was left: what was typed, the row selected and how far
    // the list was scrolled, so stepping back out finds it as it was. A
    // thing and its verbs, then a verb and its targets.
    property var held: []

    // The place used last, as Vim's alternate file: what was held there and
    // where it was left, which Tab goes back to, the place it leaves taking
    // its turn, so Tab again comes back. A place is what's held, so a step
    // in, out or beside makes the one left the last; what a held step
    // says of itself changing, as its rows are found or a refresh renames
    // it, never does, as Held.placeOf tells places apart. It's let go as
    // the launcher opens, since the places before were left.
    property var lastPlace: null
    property var placeHeld: []
    // How many times the steps have been set, counted in place so counting
    // tells no binding, for a fill to say how many of them were its own.
    readonly property var stepsSet: ({ times: 0 })
    // Called as held changes, before the field is set for the new place,
    // so where the launcher is still says where the place left was left.
    onHeldChanged: {
        stepsSet.times += 1;
        Qt.callLater(rowsPlaced);
        // Leaving the line a page offered ends its foot and its Return's wait, so a line
        // reached later at the same depth isn't said to be a page's.
        const leftOffer = offerHeld !== null && held.length !== offerHeld.depth;
        if (leftOffer) {
            const whence = offerHeld.foot;
            offerHeld = null;
            prompt.endWaits = false;
            // Left while the launcher is up, as by a place's chord with no
            // key, the foot lets where the words came from go with the line:
            // it said it still, over a line no page offered (a council,
            // 2026-12-10). Shut on, the closing holds it out of what waits.
            if (open || opening) {
                offerFoot = null;
                untell(whence);
            }
        }
        // A row to land on was for the place it opened into (intoOn).
        landOn = null;
        const left = placeHeld;
        placeHeld = held;
        // Every place's gutter starts as wide as home's, its numbers as
        // few as its own rows need.
        gutterDigits = leastDigits;
        numberDigits = 1;
        if (open && Held.placeOf(left) !== Held.placeOf(held)) {
            // A place opening redraws every row, so its foot's room is
            // weighed afresh then, as its rows come.
            footReset();
            // What y copied flashed where it was, by place, so it's let
            // go with the place, rather than flashing whatever stands
            // there in the next, however Joel moved.
            if (Object.keys(flashing).length > 0) {
                flash.stop();
                flashing = {};
            }
            // The line a page offered keeps none of its words on the way back, so Ctrl+O and
            // Ctrl+I never bring them back without their foot or Return's wait (council F60);
            // jump and oneJump, which keep the place before held moves, ask placeLeft.
            const kept = here();
            if (leftOffer)
                kept.typed = "";
            lastPlace = { held: left, here: kept };
            // A place stepped to afresh goes on the way back, and leaves
            // nothing ahead, as Vim's jump list does.
            if (!jumping) {
                jumpsBack = jumpsBack.concat([{ held: left, here: kept }]);
                jumpsAhead = [];
            }
        }
    }

    // The places stepped into, as Vim's jump list: those left, which Ctrl+O
    // goes back through, and those gone back from, which Ctrl+I and Tab go
    // forward through again. Let go as the launcher opens, with the place
    // used last.
    property var jumpsBack: []
    property var jumpsAhead: []
    property bool jumping: false
    // Lets go of every place on a way back holding a row made showing by
    // a source that hides now, before any way back is taken
    // (Steady.hiddenGone): untold empties them as a share starts, but a
    // key before Asks' rows are remade records the step as it was named,
    // and Copies never says a share began. Each way it empties is let go
    // (letGoBy), for its key to say so.
    function hiddenForgotten() {
        const had = wayCounts();
        const wasLetGo = letGoBy;
        const left = Steady.hiddenGone({ back: jumpsBack, ahead: jumpsAhead, tags: tagsBack,
            last: lastPlace });
        const dropped = jumpsBack.length - left.back.length + jumpsAhead.length
            - left.ahead.length + tagsBack.length - left.tags.length
            + (left.last !== lastPlace ? 1 : 0);
        // How many alone, never which, as untold says what it forgot: one
        // place left is often on several ways back, so these are counted.
        if (dropped > 0)
            console.info(`launcher: let go of ${dropped} ways back, as the screen may be shared`);
        if (left.back.length !== jumpsBack.length)
            jumpsBack = left.back;
        if (left.ahead.length !== jumpsAhead.length)
            jumpsAhead = left.ahead;
        if (left.tags.length !== tagsBack.length)
            tagsBack = left.tags;
        if (left.last !== lastPlace)
            lastPlace = left.last;
        markLetGo(wasLetGo, had);
    }
    // The ways back a share has let go whose keys haven't yet said so
    // (Steady.waysLetGo), none as the launcher opens or closes or the share
    // ends. Any other write to a way is no longer the share's to explain
    // (Steady.wayWritten); untold and hiddenForgotten mark again, after
    // their own writes, from the marks and counts before them.
    property var letGoBy: Steady.noneLetGo()
    onJumpsBackChanged: wayWritten("back")
    onJumpsAheadChanged: wayWritten("ahead")
    onTagsBackChanged: wayWritten("tags")
    onLastPlaceChanged: wayWritten("last")
    function wayWritten(way) {
        const after = Steady.wayWritten(letGoBy, way);
        if (after !== letGoBy)
            letGoBy = after;
    }
    function forgetLetGo() {
        if (Object.values(letGoBy).some(Boolean))
            letGoBy = Steady.noneLetGo();
    }
    function wayCounts() {
        return { back: jumpsBack.length, ahead: jumpsAhead.length, tags: tagsBack.length,
            last: lastPlace !== null ? 1 : 0 };
    }
    function markLetGo(was, had) {
        letGoBy = Steady.waysLetGo(was, had, wayCounts());
    }
    // Says on the foot, as Tab's "not here" is said, that the share let go
    // of `way`, found empty by `act`'s key, at that way's first press since:
    // whether it did.
    function letGoSaid(way, act) {
        const told = Steady.letGoTold(letGoBy, way);
        letGoBy = told.marks;
        if (told.say)
            say([[hintKey(act), (Words.field.hints ?? {}).letGo ?? ""]]);
        return told.say;
    }
    function jump(by) {
        hiddenForgotten();
        const from = by < 0 ? jumpsBack : jumpsAhead;
        if (from.length === 0) {
            letGoSaid(by < 0 ? "back" : "ahead", by < 0 ? "jumpBack" : "jumpForward");
            return;
        }
        const to = from[from.length - 1];
        const left = { held: held, here: placeLeft() };
        if (by < 0) {
            jumpsBack = jumpsBack.slice(0, -1);
            jumpsAhead = jumpsAhead.concat([left]);
        } else {
            jumpsAhead = jumpsAhead.slice(0, -1);
            jumpsBack = jumpsBack.concat([left]);
        }
        traces.began("jump", { from: held.length, to: to.held.length });
        jumping = true;
        held = to.held;
        jumping = false;
        restart(to.here.typed);
        reselect(to.here);
    }
    // Goes somewhere by several steps as one jump, as Vim's :cd or :bnext
    // is one: the place left goes on the jump list and is the place used
    // last, never a step on the way, so Ctrl+O goes back to where Joel
    // was; one that ends where it began, as a place made again in place
    // does, is no jump at all. A walk that opens a collection afresh
    // (into) lets go what was on the way back, which is kept here.
    function oneJump(walk) {
        const left = { held: held, here: placeLeft() };
        const was = { back: jumpsBack, ahead: jumpsAhead, tags: tagsBack, last: lastPlace };
        jumping = true;
        try {
            walk();
        } finally {
            jumping = false;
        }
        const moved = Held.placeOf(left.held) !== Held.placeOf(held);
        jumpsBack = moved ? was.back.concat([left]) : was.back;
        jumpsAhead = moved ? [] : was.ahead;
        tagsBack = was.tags;
        lastPlace = moved ? left : was.last;
    }
    // Whether Ctrl+] goes into a row's own parts. A notice's acts are
    // commands under its card's words, not parts (VKCF3Z, 2026-11-05), so
    // Ctrl+] leaves it to where it lives instead.
    function holdsParts(row) {
        return holdsMore(row) && kindOf(row) !== "notice";
    }
    // Whether Tab goes into a row: one holding parts, as a program's page,
    // or a found act, into its program, as the foot's "Tab in" says.
    function goesIn(row) {
        return !!row && !row.gone && !row.still && (holdsParts(row) || !!row.landsIn);
    }
    // Tab: into the selected row where it goes in, as Ctrl+] would, saying
    // whether it did. Where it doesn't, normal says so, as l does, and the
    // find leaves it to be its next row. On the find it goes in only where
    // the foot says "Tab in", so never on a row Return already steps into,
    // as an answer holding parts, where it stays the next row.
    function tabbedIn(mode) {
        const row = matches[current] ?? null;
        if (tabGoesIn(row, mode)) {
            follow(row);
            return true;
        }
        if (mode === "find")
            return false;
        say([[hintKey("into"), (Words.field.hints ?? {}).notHere ?? ""]]);
        return true;
    }
    // Whether Tab in `mode` goes into `row`, as tabbedIn takes it and the
    // prompt's clock asks it (its intoHere).
    function tabGoesIn(row, mode) {
        const stepping = !!row && (stepsIn(row) || stepsThing(row));
        return goesIn(row) && !(mode === "find" && stepping);
    }
    // Where Ctrl+] takes a row, as the old step in by l did, so no walk is
    // lost (Joel's rule): a found act into its program, a row into its
    // parts, a found place to where it sits, and a spot or a collection
    // that opens to where it leads. A command, which only fills the line,
    // has no place, nor a notice, whose acts are commands.
    function followed(row) {
        if (steppedAsLed(row))
            return true;
        if (row.lands) {
            row.run();
            return true;
        }
        if (row.landsIn) {
            landInside(row, row.landsIn);
            return true;
        }
        if (kindOf(row) === "notice")
            return false;
        if (row.inside && held.length === 0) {
            goTo(row.inside);
            return true;
        }
        if (leadsElsewhere(row) && row.start === undefined) {
            run(row, false);
            return true;
        }
        // One whose acts all lie on its row holds nothing to go into, so
        // Ctrl+] goes where it lives, as a row holding nothing does, and
        // never into a step of its acts (Joel, 2026-11-11: "if they have
        // nothing under them, we shouldn't open a submenu for them").
        if (actsAlone(row))
            return false;
        return enter(row);
    }
    function toLastPlace() {
        hiddenForgotten();
        if (lastPlace === null) {
            letGoSaid("last", "lastPlace");
            return;
        }
        const to = lastPlace;
        traces.began("lastPlace", { from: held.length, to: to.held.length });
        held = to.held;
        restart(to.here.typed);
        reselect(to.here);
    }

    // The places Ctrl+] left, as Vim's tag stack, which Ctrl+T comes back
    // through. Let go as the launcher opens, with the jumps.
    property var tagsBack: []

    function forgetFollows() {
        tagsBack = [];
    }

    // The rows each source has made looking for where a row lives, by its
    // name, for the check that tells them from what a key made: only a
    // Ctrl+] press looks (livesOf), so with none pressed it's none. A
    // plain object, so adding to it notifies nothing.
    readonly property var livesMade: ({})
    // How many rows one look may list before it gives up, saying the row
    // isn't found here: the look is the key's own work, so it's bounded
    // rather than left to hold the key (Y2YBTS, 2026-11-09). Joel's home
    // places listed 344 rows between them, People's 117 the most (the
    // `names` call, 2026-11-09), and a count rather than a time keeps the
    // VM's slow drawing from cutting it short.
    readonly property int livesMost: 3000

    // Where the row `id` lives, looked for on the press that asks
    // (Catalogue.js's livesOf) rather than kept for every row: kept, it was
    // walked again on most openings and after each provider's change, and
    // made 18,693 of People's 19,461 rows and 5,876 of Agents' 9,865 at
    // home in Joel's morning, so keys landed behind it (2026-11-09). The
    // look goes through places first, what home's categories and
    // collections list, where a notice's program or Do Not Disturb lives,
    // and only then on into the things it set aside, each row listed and
    // counted against the budget once. It never goes into a place
    // that says itself at home, as Agents does, whose rows wait to be
    // wanted (Wanted.js), nor a person's insides, which ask every source
    // (People.qml's `parted`). It says `path`, by steady ids from home or
    // null, the rows it listed and made and its ms, and whether it gave up.
    function livesOf(id) {
        const looking = Date.now();
        const before = tallies();
        const said = Catalogue.livesOf(home(), id, {
            idOf: one => steadyId(one),
            holds: (one, above) => catalogueHolds(one,
                above === null || collects({ row: above })),
            enters: one => one.from?.saysAtHome !== true,
            first: one => Catalogue.isPlace(one),
            spent: listed => listed > livesMost
        });
        const after = tallies();
        let made = 0;
        for (const name of Object.keys(after)) {
            const more = after[name] - (before[name] ?? 0);
            livesMade[name] = (livesMade[name] ?? 0) + more;
            made += more;
        }
        return { path: said.path, listed: said.listed, made: made, took: Date.now() - looking,
            spent: said.spent };
    }

    // A row whose side runs on, as a running stopwatch's count, says it as
    // `counts(now)`, which its row draws afresh from this clock each tenth
    // of a second while one is listed: only that side changes, so its
    // provider makes no rows again and the list isn't put together anew
    // (Y2YBTS, 2026-11-08). Its `side` stays what it said when made, for
    // what the tests read, and its `sideWidest` gives the column its room.
    property real tenth: Date.now()
    readonly property bool counting: open
        && matches.some(row => typeof row?.counts === "function")

    Timer {
        interval: 100
        repeat: true
        running: root.counting
        onTriggered: root.tenth = Date.now()
    }

    // Ctrl+] goes to the row's own place, as Vim follows a tag (VKCF3Z,
    // 2026-11-05): first wherever followed() takes it, as the old step in
    // by l did, so a row that holds more goes into its parts, as the
    // foot's Tab in says. A row with no parts living in another place,
    // as a Now row, one found from home or a notice, whose acts are
    // commands, not parts (VKCF3Z, 13:07), goes to that place, onto it
    // there. A row Return takes elsewhere, a spot or a program's act found
    // from home, keeps where it lives; a notice lives as its sender, its
    // program's row; any other is looked for from home, on the key
    // (livesOf), saying it isn't here if the look gives up. The place left
    // goes on the tags' way back, as Vim's tag stack keeps it, and goTo
    // puts it once on the jump list, as a tag is one jump in Vim, not one
    // a step (oneJump). A row with none says so.
    function follow(row) {
        const live = row && !row.gone ? row : null;
        const came = { held: held, here: placeLeft() };
        if (live && followed(live)) {
            traces.began("follow", { from: came.held.length, into: true });
            tagsBack = tagsBack.concat([came]);
            return;
        }
        // The look goes in the trace, found or not, since it runs on the
        // key: its ms, the rows it listed and made, and whether it gave up.
        const to = live ? followedTo(live) : { spot: null, look: null };
        const spot = to.spot;
        if (live)
            traces.began("follow", Object.assign({ from: held.length,
                to: spot ? spot.trail.length : null }, to.look === null ? {} : {
                took: to.look.took, listed: to.look.listed, made: to.look.made,
                spent: to.look.spent }));
        if (spot === null) {
            say([[hintKey("follow"), (Words.field.hints ?? {}).notHere ?? ""]]);
            return;
        }
        goTo(spot);
        tagsBack = tagsBack.concat([came]);
    }

    // Where Ctrl+] goes from a row (`spot`), by steady ids, or null where it
    // lives nowhere but here or the look gave up, and the look made for it
    // (`look`, as livesOf says), or null where the row says where it lives.
    function followedTo(row) {
        const own = row.trail !== undefined ? { trail: row.trail, spot: row.spot } : row.inside;
        const look = own ? null : livesOf(row.follows || steadyId(row));
        const path = own ? own.trail.concat([own.spot]) : look.path;
        return { spot: Catalogue.followed(path, held.map(step => steadyId(step.row))), look };
    }

    // Ctrl+T: back to the place Ctrl+] left last, as it was left, as Vim's
    // pops its tag stack; with none, Vim's E73, the rows staying put, or
    // at the first press since a share let them go, the foot's word.
    function tagBack() {
        hiddenForgotten();
        if (tagsBack.length === 0) {
            if (letGoSaid("tags", "tagBack"))
                return;
            // Where the command line is, as E492 and E21 are.
            commandSay((Words.field.hints ?? {}).E73 ?? "", true);
            return;
        }
        const to = tagsBack[tagsBack.length - 1];
        tagsBack = tagsBack.slice(0, -1);
        traces.began("tagBack", { from: held.length, to: to.held.length });
        held = to.held;
        restart(to.here.typed);
        reselect(to.here);
    }

    // Every key here, as normal's Space ? lists them in the drawer, in
    // place of what the selected row has, until Space ? again or Escape.
    // Pressed in the drawer, it lists the drawer's own keys there, the
    // keys staying in it, until Space ? again or the way back to the rows
    // (VKCF3Z), which puts that list away as :pclose puts a window away.
    property bool listing: false
    property bool listedInDrawer: false
    // Whether the gutter counts from the cursor row or numbers each row
    // as it is, which Space u l switches, as his u l does.
    property bool numbersRelative: true
    // Whether the gutter numbers the rows: wherever a list shows, in every
    // mode (VKCF3Z, 2026-11-05), counting from the cursor in normal and
    // visual and as each row is on the find and the command line, as his
    // numbertoggle does (Joel, 2026-11-05: "it needs to show in find as
    // well as normal mode, showing real numbers in find mode").
    // On the : line, its menu's lines are the rows numbered.
    readonly property bool numbered: prompt.modal && over === null
        && (commanding !== null ? commandRows.count > 0 : matches.length > 0)
    readonly property bool numbersCounted: numbersRelative && commanding === null
        && (prompt.mode === "normal" || prompt.mode === "visual")
    // How many digits the gutter's room holds: three in every place, and
    // more only once a list numbers past 999, so the rows' glyphs and names
    // stand in one place on every page and in every mode. Home's find
    // reaches hundreds; a place that held only its own rows' room stood
    // its glyphs and names a digit left of home's, and stepping in moved
    // every column (Joel, 2026-11-06: "padding is different when on the
    // home launcher screen and a secondary screen").
    readonly property int leastDigits: 3
    property int gutterDigits: leastDigits
    // How many digits its numbers take, as Vim's number column takes as
    // many as its buffer's lines need: the rows a place lists, and while a
    // find is typed, the most it has listed, so its narrowing never
    // shrinks them under the cursor. They start on the inset whatever
    // their count, and the room they don't take lies after them, before
    // the glyphs (VKCF3Z, 2026-11-06, for Joel's "why leave constant room
    // for three when we often have only 1?").
    property int numberDigits: 1

    function noteDigits() {
        const digits = String(Math.max(1, matches.length - headingsAt.length)).length;
        if (digits > gutterDigits)
            gutterDigits = digits;
        numberDigits = typed === "" ? digits : Math.max(numberDigits, digits);
    }
    onNumberedChanged: placeNumbers()
    // The : line's lines numbered while it's open, and the rows again after.
    onCommandingChanged: Qt.callLater(placeNumbers)
    onRowsDrawnChanged: Qt.callLater(placeNumbers)

    // Tells the gutter where each row in view has its name's baseline, from
    // the rows the list has drawn, so its numbers sit on the rows' lines.
    function placeNumbers() {
        if (!numbered) {
            if (rowsGutter.rows.length > 0)
                rowsGutter.rows = [];
            return;
        }
        const shown = commanding !== null ? commandRows : list;
        const from = shown.contentY;
        const placed = [];
        // Rows alone are numbered, and counted, past the headings among
        // them (Headings.js).
        const headings = shown === list ? headingsAt : [];
        for (let at = Math.max(0, shown.indexAt(shown.width / 2, from));
            at < shown.count && placed.length < rowsGutter.slots; at += 1) {
            const entry = shown.itemAtIndex(at);
            if (!entry || entry.y - from >= shown.height)
                break;
            // A heading, or a row the view's edge would cut and so isn't
            // drawn, has no number.
            if (shown === list && (Headings.isHeading(matches[at]) || !list.draws(entry)))
                continue;
            placed.push({ at: headings.length > 0 ? Headings.rank(headings, at) : at,
                base: shown.y + entry.y - from + entry.nameBaseline });
        }
        rowsGutter.rows = placed;
    }
    readonly property var listedPlate: {
        const words = Words.field.listed ?? {};
        const only = listedInDrawer ? ["page", "pageVisual"] : null;
        return { eyebrow: words.eyebrow ?? "",
            title: (listedInDrawer ? words.drawerTitle : words.title) ?? "", keys: true,
            facts: ListedKeys.keyList(QueryKeys.table, words.lines ?? {}, words.modes ?? {},
                only) };
    }
    onListingChanged: drawerSettled()
    // The whole list, listed from the rows before going in, gives way to
    // the drawer's rather than going.
    function listInDrawer() {
        const shown = listing && listedInDrawer;
        listedInDrawer = !shown;
        listing = !shown;
        drawerCard.anew();
    }
    Connections {
        target: prompt
        function onModeChanged() {
            if (!QueryKeys.paged(prompt.mode) && root.listedInDrawer) {
                root.listing = false;
                root.listedInDrawer = false;
            }
        }
    }

    // The command line, the : line (CommandLine.qml), while it's open:
    // { from, range, things, go, menu, options }, the mode : was pressed
    // in, which Escape gives back, the range typed before it, the rows its
    // acts act on, bound as : was pressed so a row arriving can't shift
    // them, what :{n} does, its menu (Commands.js) and :set's options as
    // they stood (standingOptions). Null while it's shut, so nothing of it
    // is made until : is typed.
    property var commanding: null
    // The lines Return ran, as Vim's history keeps them for :his and @:,
    // the newest last (Commands.remembered).
    property var commandEarlier: []
    // What Return on the line said, standing in the line's place for the
    // key that ran it alone: what went wrong, as Vim's command line says
    // E492, or what it asked, as :set volume? says volume=40.
    property string commandSaid: ""
    property bool commandFailed: false
    property int commandSaidFor: -1
    readonly property bool commandSays: commandSaid !== ""
        && commandSaidFor === prompt.keysTaken

    // What the cursor row's acts are, as a step into it lists them,
    // Return's first (stepRows), or the row alone where it's an act
    // itself, as one inside a thing is. Only acts are listed, never the
    // places and parts a step in also holds.
    function actsOf(row) {
        if (!row || row.gone)
            return [];
        const things = asThing(row, held.length === 0 || collecting);
        if (things && row.verbs) {
            return (stepRows(row, true) ?? [])
                .filter(one => !one.gone && Catalogue.kindOf(one) === "action");
        }
        return Catalogue.kindOf(row) === "action" ? [row] : [];
    }

    // Opens the command line over the rows, as : in normal does, or V4's
    // visual with its selection: { range, things, surface, go }, things
    // the rows the acts act on, the cursor row where none are given;
    // surface a surface's own commands (Commands.listed), as a viewer's
    // :rotate; go what :{n} and :$ do, where it isn't the rows'; and goes
    // what its line says that is, as "That picture, by its number".
    function commandLine(opening) {
        const row = selected;
        const things = opening?.things ?? (row ? [row] : []);
        const one = things.length === 1 ? things[0] : null;
        // A selection's acts are each of its things', listed once.
        const acts = one ? actsOf(one) : [].concat(...things.map(thing => actsOf(thing)));
        // An act on the cursor row acts on the thing it's inside.
        const on = one && acts.length === 1 && acts[0] === one && held.length > 0
            ? [held[held.length - 1].row] : things;
        const words = Words.field.command ?? {};
        commanding = {
            from: prompt.mode,
            range: opening?.range ?? "",
            // What it opens with written in, as Return on a row that ends
            // something writes its command.
            typed: opening?.typed ?? "",
            things: on,
            // The rows as they stood, which a range binds to things.
            rows: matches.slice(),
            cursor: current,
            marks: things.length > 1 ? { "<": matches.indexOf(things[0]),
                ">": matches.indexOf(things[things.length - 1]) } : {},
            go: opening?.go ?? null,
            // Given no surface, the place stood in lists its own, as the
            // file picker's folders give :sort and :cd (V3's interface).
            menu: Commands.listed({ acts, surface: opening?.surface
                ?? held[held.length - 1]?.row.commands?.() ?? [],
                table: Options.commands, row: current + 1,
                said: opening?.goes ? Object.assign({}, words, { row: opening.goes }) : words,
                called: commandWords, thing: one,
                earlier: opening?.earlier ? commandEarlier : [] }),
            options: standingOptions(setOptions),
            local: standingOptions(localOptions(on)[0])
        };
        // Its lines are numbered as the rows are, so the gutter holds
        // their digits too.
        gutterDigits = Math.max(gutterDigits, String(commanding.menu.length).length);
    }

    // The command line's opening while the launcher is open over a viewer,
    // so : there opens it again after something went wrong. No rows are
    // drawn behind it, since nothing in the launcher is what its commands
    // act on, and leaving it closes the launcher, back to the viewer. Null
    // while the launcher is over its own rows.
    property var over: null

    // The command line opened over a viewer, as : in swayimg or mpv opens
    // it (launcher-say command-line <viewer> <where> <name>): the viewer's own
    // commands (Options.commandLines, from its module), each carried to it
    // by its program, given where the viewer is, its process or its
    // socket, the command's whole name and what was typed after it, a !
    // after the name where the command says it takes one, as zathura's
    // :write! does; :{n} and a time are its goto. It opens alone, aimed at what the viewer
    // shows, by its name, and :help opens the launcher's Shortcuts at the
    // viewer's own keys, as F1 does. A viewer with none opens nothing.
    function viewerCommandLine(viewer, where, name) {
        const line = Options.commandLines[viewer];
        if (!line)
            return;
        const carry = (name, arg) => Niri.spawn(line.run.concat([where, name, arg]));
        const surface = line.commands.map(own => ({
            command: own.command,
            short: Options.commands[own.command]?.short ?? own.command,
            title: own.title,
            key: own.key ?? "",
            bang: own.bang === true,
            run: call => {
                open = false;
                carry(call.bang ? `${call.name}!` : call.name, call.arg);
            }
        })).concat([{
            command: "help",
            short: Options.commands.help?.short ?? "h",
            title: (Words.field.command ?? {}).help ?? "",
            key: "F1",
            bang: false,
            run: () => into("shortcuts")
        }]);
        // Its commands act on what the viewer shows, never on a row: a
        // thing named for the drawer that holds the viewer's commands
        // rather than being an act of its own (Catalogue.kindOf).
        over = {
            things: name ? [{ name, nested: true }] : [],
            surface,
            goes: line.goes ?? "",
            go: to => {
                open = false;
                carry("goto", String(to));
            }
        };
        // Home is found under it only when none was held, since the line
        // hides every row: searched all the same, each source home names
        // that changed while the card was shut made its rows for nothing,
        // as Joel's over swayimg made 40 and settled 50 ms, 114 to its
        // frame (2026-12-03). Held, home stands under it as the closed
        // card kept it, and is kept again as it closes (keepHome). Its
        // rows may be a while old by then, which nothing shows under the
        // line, and the next opening of home fills them in after its
        // frame, as any kept opening does.
        const homeStood = homeHeld;
        open = true;
        if (!homeStood) {
            held = [];
            restart("");
        }
        commandLine(over);
    }

    // The line let go, the keys back to the find line in the mode it was
    // in, or in normal; over a viewer, the launcher closed, but for what
    // went wrong ("said"), which stays to be read.
    function commandLeft(to) {
        commanding = null;
        if (over !== null && to !== "said") {
            open = false;
            return;
        }
        prompt.resume(to === "said" ? "normal" : to);
    }

    // Whether a line of the menu is chosen, which then wears the selection
    // as the cursor row does, so the foot says Return rather than Tab.
    readonly property bool commandChosen: (commandLoader.item?.chosenLine ?? null) !== null

    // The command line's own keys, as the foot says them while it's open:
    // Return and the command it runs, once one is typed or chosen, since
    // Return on an empty line runs nothing, and Tab while nothing is chosen.
    // Space ? isn't among them, since there Space types a space.
    function commandKeys() {
        const line = commandLoader.item;
        if (!line)
            return [];
        const words = Words.field.command ?? {};
        const keys = [];
        if (line.text.trim() !== "") {
            const read = Commands.ran(line.text, commanding?.menu ?? []);
            keys.push(["\u21b5", read.entry?.command ?? words.run ?? ""]);
        }
        if (!commandChosen && line.shown.length > 0)
            keys.push(["Tab", words.choose ?? ""]);
        return keys;
    }

    // What the drawer says while a line of the menu is chosen: what it
    // acts on, "on Home-5G", or for the several a range or :g binds as
    // typed, how many of the rows, "on 3 of 12".
    function commandPlate(line) {
        if (!commanding)
            return null;
        const aimed = commanding.things.map(thing => thing.name ?? "").filter(name => name);
        // Over a viewer, with nothing chosen, it names what it's aimed at.
        if (!line && over !== null && aimed.length > 0)
            return { title: aimed.join(", "), body: "" };
        if (!line || (line.kind !== "act" && line.kind !== "surface"))
            return null;
        const words = Words.field.command ?? {};
        const read = Commands.ran(commandLoader.item?.text ?? "", commanding.menu);
        const bound = read.error === undefined && read.go === undefined
            ? commandBound(read, commanding) : { things: commanding.things };
        const things = bound.things ?? commanding.things;
        if (things.length > 1) {
            return { title: line.title, body: String(words.onSome ?? "")
                .replace("{some}", things.length).replace("{all}", commanding.rows.length) };
        }
        const names = things.map(thing => thing.name ?? "").filter(name => name);
        if (names.length === 0)
            return null;
        return { title: line.title, body: String(words.on ?? "").replace("{things}", names[0]) };
    }

    function commandSay(words, failed) {
        if (words === "")
            return;
        commandSaid = words;
        commandFailed = failed;
        commandSaidFor = prompt.keysTaken;
    }

    // The options :set takes, by name, as the providers give them (each
    // Provider's setOptions), and the theme's background, which only a
    // switch of the system sets.
    readonly property var setOptions: Object.assign({
        background: { kind: "choice", values: ["light", "dark"], fixed: true,
            now: () => Theme.appearance }
    }, ...sources.map(source => source.setOptions ?? {}))

    // An act's words for the line, by its key and the state its words are
    // in (CommandBinding.wordsFor).
    function commandWords(act) {
        return CommandBinding.wordsFor(act, (id, state) => Words.of(id, state));
    }

    // The options as they stand as : is pressed, each read once, so the menu
    // says where each stands without reading it again on every key: a
    // display's brightness is read from a file, which moves the reader it
    // shares, and read while the menu was worked out, that looped its
    // binding. :set's are the machine's; :setl's those of what it's on.
    function standingOptions(options) {
        const standing = {};
        for (const [name, option] of Object.entries(options)) {
            const now = option.now();
            standing[name] = Object.assign({}, option, { now: () => now });
        }
        return standing;
    }

    // The options :setl sets on each thing it's bound to, those of the
    // things it's inside where it's on one (CommandBinding.localOptions).
    function localOptions(things) {
        return CommandBinding.localOptions(things, held.map(step => step.row));
    }

    // A named command's arguments, as a space after it lists them: :set's
    // options, :setl's of what it's on, a surface command's own, or null
    // for one that has none.
    function commandArguments(entry, arg) {
        if (entry.kind === "set")
            return SetWords.setArguments(arg, commanding?.options ?? {});
        if (entry.kind === "setlocal")
            return SetWords.setArguments(arg, commanding?.local ?? {});
        return entry.kind === "surface" ? Commands.ownArguments(entry, arg) : null;
    }

    // :set's words, each set as its option's row would, or said as Vim's
    // :set volume? says it; :set all says every one, in name order, and one
    // that can't be read says so. Each set is given the change too, so a
    // level only stepped, as a board's lights, steps by it. The first word
    // it can't take says Vim's error and none of them changes. `sets` are
    // the options it sets, the machine's unless :setl gives each thing's.
    // The line's key is timed as acting (`acting`) just before an option
    // changes, since its source then changes; one only said changes none.
    function commandSet(arg, sets, acting) {
        const unread = (Words.field.command ?? {}).unread ?? "";
        const planned = [];
        for (const options of sets ?? [setOptions]) {
            const plan = commandSetPlan(arg, options);
            if (plan.error !== undefined) {
                commandSay(plan.error, true);
                return;
            }
            planned.push(plan);
        }
        if (SetWords.changes(planned))
            acting();
        const said = [];
        for (const { options, steps } of planned)
            said.push(...commandSetSteps(options, steps, unread));
        commandSay(said.filter(words => words !== "").join("  "), false);
    }

    // What :set's words do to a set of options, each change to where it
    // goes from where it stands: { options, steps }, or { error } in Vim's
    // words for the first it can't take.
    function commandSetPlan(arg, options) {
        const read = SetWords.setting(arg, options);
        if (read.error !== undefined)
            return read;
        const steps = read.changes.map(change => change.how === "show" ? { change }
            : { change, to: SetWords.toward(change, options[change.option].now(),
                options[change.option]) });
        const refused = steps.find(step => step.to?.error !== undefined);
        return refused ? refused.to : { options, steps };
    }

    // Sets or says each of a plan's steps, giving what each says. An
    // option whose answer waits, as a screen's setting waits on niri, says
    // nothing at once and its words later, on the line only while the
    // prompt holds the keys that ran it (SetWords.later).
    function commandSetSteps(options, steps, unread) {
        const said = [];
        const ranAt = prompt.keysTaken;
        for (const { change, to } of steps) {
            if (to !== undefined) {
                const later = (words, failed, code) => {
                    const heard = SetWords.later(change.option, words,
                        prompt.keysTaken === ranAt, { code, whole: Options.reports });
                    if (heard?.say !== undefined)
                        commandSay(heard.say, failed);
                    else if (heard?.journal !== undefined)
                        console.info(heard.journal);
                };
                said.push(options[change.option].set(to.to, change, later));
                continue;
            }
            const names = change.option === "all" ? Object.keys(options).sort()
                : [change.option];
            for (const name of names)
                said.push(SetWords.shown(name, options[name].now(), options[name])
                    ?? unread.replace("{option}", name));
        }
        return said;
    }

    // :setl's words, set on each thing the line's bound to, or on what the
    // cursor row is inside, as :set sets the machine's; one with no such
    // option says Vim's E518 and none changes.
    function commandSetLocal(read, opened, acting) {
        const bound = commandBound(read, opened);
        if (bound.error !== undefined) {
            commandSay(bound.error, true);
            return;
        }
        commandSet(read.arg, localOptions(bound.things), acting);
    }

    // Return on the line: exactly what's typed, as Commands.ran read it.
    // From the drawer, :q closes its window, the keys back on the rows, as
    // his Neovim's :q closes a split, and :{n} stays in it.
    function commandRan(read, from) {
        // A Return doubled with the one that wrote an ending row's line is
        // that one press, so it runs nothing; only a fresh Return does.
        if (commanding?.typed && linedJustNow())
            return;
        // The command line's own Return, which the prompt never reads, runs
        // what's typed, or says why not, as E492, closing the line either
        // way. It's timed first as a move, as Down is, since closing the
        // line, a row gone to, an error or :help changes no source: a
        // share's change beside it is then no act of Joel's, and the
        // Return after it is held where that change moved his step
        // (Held.changeDoes). Just before it acts on a source, a player's
        // time, an option set or a row's act, it's timed again as acting
        // (`acting`), so the change it makes is his. An act that asks
        // first is timed by the key that answers.
        lineKeyActs(from, true);
        const acting = () => lineKeyActs(from, false);
        const opened = commanding;
        commandEarlier = Commands.remembered(commandEarlier, read.typed ?? "");
        // What went wrong is said where the line was, over a viewer too,
        // and from the drawer the keys stay in it, as an error leaves his
        // Neovim in the window it was typed in.
        const drawn = QueryKeys.paged(opened.from);
        if (drawn)
            commandLeft(read.error || read.go !== undefined ? "page" : "normal");
        else
            commandLeft(read.error ? "said" : "normal");
        if (drawn && read.error === undefined && read.go === undefined
            && read.entry.kind === "quit")
            return;
        if (read.error !== undefined) {
            commandSay(read.error, true);
            return;
        }
        if (read.go !== undefined && opened.go) {
            acting();
            opened.go(read.go);
            return;
        }
        // A time is a player's to go to; the rows have none.
        if (typeof read.go === "string" && read.go !== "$") {
            commandSaid = `E492: Not an editor command: ${read.go}`;
            commandSaidFor = prompt.keysTaken;
            return;
        }
        if (read.go !== undefined) {
            const last = matches.length - 1;
            arrowed(read.go === "$" ? last : Headings.nth(headingsAt, read.go, last), ":");
            return;
        }
        const entry = read.entry;
        switch (entry.kind) {
        case "quit":
            open = false;
            return;
        case "help":
            listing = true;
            return;
        case "set":
            commandSet(read.arg, undefined, acting);
            return;
        case "setlocal":
            commandSetLocal(read, opened, acting);
            return;
        case "history":
            commandLine({ earlier: true });
            return;
        }
        const bound = commandBound(read, opened);
        if (bound.error !== undefined) {
            commandSay(bound.error, true);
            return;
        }
        if (entry.kind === "surface") {
            acting();
            entry.own.run({ name: entry.command, bang: read.bang, arg: read.arg,
                things: bound.things, count: bound.things.length });
            return;
        }
        if (bound.things.length !== 1 || bound.things[0] !== opened.things[0]) {
            commandAcross(entry, read, bound.things, acting);
            return;
        }
        // An act that asks for a target or for words is stepped into, as
        // Return on it would, from inside the thing it belongs to. Already in
        // it, it's run from the step held: stepped in again, the Internet's
        // :set nosqm held two Internets, the second never drawing its switch
        // turned (PN2VZC, 2026-11-12).
        const act = entry.act;
        const thing = opened.things[0];
        const top = held.length > 0 ? held[held.length - 1].row : null;
        const inThing = !!top && !!thing && (top === thing || steadyId(top) === steadyId(thing));
        if ((act.targets || act.given) && act !== thing && (inThing || enter(thing))) {
            const step = held[held.length - 1];
            const chosen = step.rows.find(one => one.key === act.key) ?? act;
            // Timed as acting only where run acts at once: one that only
            // asks is timed by the key that answers, as commandRan says.
            const still = heldWhyOf([chosen], chosen.returns) !== null;
            if (!Arming.changesNone(chosen, held.length > 0, still))
                acting();
            run(chosen, false);
            return;
        }
        commandAsked(entry, [{ act, thing }], 1, read.bang, acting);
    }

    // Times the command line's key, `from`, as keyActs does an outside
    // key, saying whether it only `moved`. @: comes with no key of its own,
    // since the prompt timed it as commandAgain, so for it only the move
    // is said.
    function lineKeyActs(from, moved) {
        if (from !== "")
            keyActs(from, moved);
        else
            keyHeardMoved = moved;
    }

    // Runs a line's acts on what it's bound to, `found` each act with its
    // thing, asking once first where CommandBinding.asking says, by d's
    // rule, through the one ask (askOnce), in d's words for one thing or
    // many (Confirm.question), the rows it covers tinted: Return runs them
    // past their own confirm, as a ! does; any other key leaves them be.
    // The line's key is timed as acting (`acting`) only where they run at
    // once: a line that finds none, arms a row or asks changes no source.
    function commandAsked(entry, found, all, bang, acting) {
        const words = Words.field.command ?? {};
        const acts = found.map(one => one.act);
        const asked = CommandBinding.asking(entry, acts, { all, bang }, Options.commands ?? {});
        const fill = template => {
            const said = String(template ?? "").replace(/\{command\}/g, entry.command)
                .replace("{some}", acts.length).replace("{all}", all);
            return said.charAt(0).toUpperCase() + said.slice(1);
        };
        if (asked.none) {
            commandSay(fill(words.none), true);
            return;
        }
        // A line that would end the session from the row it stands on, as
        // :reboot on Reboot, arms that row in place, as its Return does,
        // rather than asking (VKCF3Z, 2026-11-12 [b6b6b98d]): the next
        // Return does it and any other key lets it go. A ! still does it.
        // The act is the line's own copy of the row, so it's the row the
        // cursor is on, and the act, that are read.
        const alone = found.length === 1 ? found[0] : null;
        if (!bang && alone !== null && alone.thing === selected && arms(alone.act)
            && arms(alone.thing)) {
            pressArming(alone.thing, 1);
            return;
        }
        const sure = () => commandActs(acts.map(act => act.confirm
            ? Object.assign({}, act, { confirm: false }) : act));
        if (asked.ask !== "") {
            // The ask says the act's own verb, never the line's command,
            // and for an act the cursor is on, what it's an act of.
            const of = one => one.act === one.thing && held.length > 0
                ? askedOfHolder(held[held.length - 1].row, one.thing) : one.thing;
            const question = asked.ask === "some" ? fill(words.some)
                : Confirm.questionParts(found.map(one => ({ ends: one.act.ends || verbOf(one.act),
                    asked: askedOf(one.act),
                    name: one.act.askedAs || (of(one)?.name ?? ""), kind: kindOf(of(one)),
                    leaves: one.act.leaves ?? "" })),
                    Words.field.operators ?? {});
            askOnce(question, sure, () => {}, found.map(one => matches.indexOf(one.thing))
                .filter(at => at >= 0));
            return;
        }
        acting();
        if (bang) {
            sure();
            return;
        }
        commandActs(acts);
    }

    // A line's acts run: one u can take back done where it stands, as d
    // does it, the launcher kept open so u can, as Vim's :g/x/d leaves the
    // buffer in view; the rest as Return does them. Where every one can be
    // taken back, the foot says so, as after d. One done as d does it is
    // a change made where the row stands rather than a thing chosen, so
    // it teaches the find nothing and starts no act's trace, as d from
    // the rows doesn't; Return's acts from the line still do both.
    function commandActs(acts) {
        actsBegun += 1;
        for (const act of acts) {
            if (typeof act.undo === "function")
                Operators.doing(act)();
            else
                run(act, false);
        }
        if (changedBy(acts) === acts.length)
            operatorTells(Operators.doneSaid(acts.length, Words.field.operators ?? {}));
    }

    // @:, the last line Return ran run again on the cursor row as it is
    // now, or Vim's E30 where none has.
    function commandAgain() {
        const last = commandEarlier[commandEarlier.length - 1];
        if (last === undefined) {
            // Saying so changes no source, so the key is a move, as
            // commandRan times E492: a share's change beside it isn't his.
            lineKeyActs("", true);
            commandSay("E30: No previous command line", true);
            return;
        }
        commandLine(null);
        commandRan(Object.assign(Commands.ran(last, commanding.menu), { typed: last }), "");
    }

    // The things a line acts on: those bound as : was pressed, or where a
    // range or :g is typed, the rows it names as they stood then
    // (CommandBinding.bound), so a row arriving after can't shift them.
    function commandBound(read, opened) {
        if ((read.range ?? null) === null && !read.global)
            return { things: opened.things };
        const bound = CommandBinding.bound(read, { names: opened.rows.map(row => String(row.name ?? "")),
            cursor: opened.cursor, marks: opened.marks });
        return bound.error !== undefined ? bound
            : { things: bound.rows.map(at => opened.rows[at]) };
    }

    // A line run on several things, or on one a range or :g found: each
    // thing's own act (CommandBinding.actFor), asked first where it asks.
    function commandAcross(entry, read, things, acting) {
        const found = things.map(thing => ({ act: CommandBinding.actFor(entry, actsOf(thing),
            commandWords), thing }))
            .filter(one => one.act !== undefined);
        commandAsked(entry, found, things.length, read.bang, acting);
    }

    // Where the launcher is now, kept on a way back: the line a page offered keeps none of its
    // words, so no way back brings them back without their foot or Return's wait (F68).
    function placeLeft() {
        const kept = here();
        if (offerHeld !== null && held.length === offerHeld.depth)
            kept.typed = "";
        return kept;
    }

    // Where the launcher is now, for a step into something to keep.
    function here() {
        const row = selected;
        return {
            typed: typed,
            at: current,
            key: row ? steadyId(row) : "",
            // How far below the list's top its row stood, so coming back
            // stands it there again, wherever the rows made again begin.
            above: current >= 0 ? list.rowY(current) - list.contentY : 0
        };
    }

    // Selects what was selected before, by what it is when it's still
    // there, so of two windows titled alike it's the same one, since what
    // was searched again may have moved it, or else by where it was, and
    // scrolls the list back to where it stood.
    function reselect(left) {
        current = leftAt(left, matches);
        if (current >= 0)
            standAt(current, left.above);
    }

    // Where what was selected before stands among these rows.
    function leftAt(left, rows) {
        const byKey = left.key === "" ? -1
            : rows.findIndex(row => steadyId(row) === left.key);
        const lowest = answer || lineHeads ? -1 : 0;
        return left.at === -1 && (answer || lineHeads) ? -1
            : byKey >= 0 ? byKey : Math.max(lowest, Math.min(left.at, rows.length - 1));
    }

    // Scrolls the list so the row stands as far below its top as it did.
    function standAt(at, above) {
        list.positionViewAtIndex(at, ListView.Contain);
        list.contentY = scrollFor(at, above);
    }

    // How far the list scrolls for the row to stand as far below its top
    // as it did, worked out from the rows' heights where it isn't drawn.
    function scrollFor(at, above) {
        const room = Math.max(0, Math.min(above ?? 0, list.height - list.rowHeight(at)));
        return list.clamped(list.rowY(at) - room);
    }

    // Where a step back out lands while its rows are searched again
    // (here()), so they're laid out there and not first from the list's
    // top: laid out at the top, then scrolled twenty rows down to the
    // row left, Joel's - out of a notice took 68 ms, 41 of it after the
    // rows were shown (his journal, 2026-11-17 16:39:52). Null otherwise.
    property var backTo: null

    // The row a step back out lands on among the rows now, or -1 where it
    // lands on none, as on the line, or isn't a step back out: the list
    // goes to its beginning then, as for any search.
    function backRow() {
        return backTo === null || matches.length === 0 ? -1 : leftAt(backTo, matches);
    }
    readonly property var offered: held.length > 0 ? held[held.length - 1].rows : []

    // A row on offer now by its key, as it reads now: in the step held, or
    // at the top. Undefined where it's gone.
    function onOffer(key) {
        return held.length > 0 ? offered.find(row => row.key === key && !row.gone) : keyed[key];
    }

    // The rows shown, said again as they are now (Steady.js), each in its
    // place. One still on offer keeps it as it reads now, though what it
    // says no longer matches what's typed: a Play that Return made a Pause
    // shows Pause, rather than going.
    // The row Return last changed something with, kept among what's found
    // until Joel types or steps again, so Wi-Fi Off that became Wi-Fi On
    // still shows it, though "wifi off" no longer finds it.
    property var acted: null
    function stillActed(found) {
        const row = acted ? onOffer(acted.key) : undefined;
        return row && !found.some(one => one.key === row.key) ? [row] : [];
    }

    // Given `gaveWay`, an answer there only while nothing else was has given
    // way to what was found since, and goes (Steady.js's standing).
    function steadied(found, gaveWay) {
        const shown = Steady.standing(matches, gaveWay === true);
        // As onOffer finds each, but indexed once, so a change to one row
        // isn't a walk of every row offered for every row shown.
        const renamed = Steady.renamed(shown, found,
            held.length > 0 ? Steady.onOfferIn(offered) : key => keyed[key]);
        if (!holdingRows) {
            waitingRows = 0;
            return Steady.kept(shown, found.concat(renamed), pairedId);
        }
        const still = Steady.held(shown, found.concat(renamed), pairedId);
        waitingRows = still.waiting;
        return still.rows;
    }

    // While visual, a pending operator or the command line acts on the
    // rows, they hold still: what arrives waits, counted in the foot as
    // "2 new", and comes in at the end once it ends, as a refresh adds it
    // (VKCF3Z's spec, the foot's fact by VKCF3Z, 2026-11-05).
    readonly property bool holdingRows: open && (visual || pendingSaid !== ""
        || commanding !== null)
    property int waitingRows: 0
    readonly property string waitingSaid: waitingRows === 0 ? ""
        : (Words.field.waiting ?? "").replace("{count}", String(waitingRows))
    onHoldingRowsChanged: {
        if (!holdingRows && waitingRows > 0)
            reshow(held.length);
    }

    // Whether the step held last is a collection, whose members are things
    // with verbs of their own, as at the top; or a row that says its verbs
    // are things too (nested), as a report's rows are, so stepping goes on
    // down as far as it holds anything.
    readonly property bool collecting: held.length > 0 && collects(held[held.length - 1])

    function collects(step) {
        return !!step.row.from || !!step.row.nested;
    }

    // What a row holds, led by Return's own act where it was left out
    // (Catalogue.js), that act's name prepared to be found as a
    // provider's rows are.
    function closingLed(row, made) {
        const own = Catalogue.closingFirst(row, made, Theme.glyph.copy);
        // Its act leads, prepared for searching as the rows beside it are.
        if (!own[0].prepared)
            own[0].prepared = Fuzzy.prepare(own[0].name);
        return own;
    }

    function led(row, made) {
        const own = Catalogue.leading(row, made, Theme.glyph.copy);
        // Return's act leads, or a copy comes after the acts.
        const added = own === made ? undefined
            : own.find(one => String(one.key).startsWith("return:") && !one.prepared);
        if (added)
            added.prepared = Fuzzy.prepare(added.name);
        return own;
    }

    // What a step into a row lists of its own: a thing's verbs, led by
    // Return's act, or a verb's targets; null where it holds none. Made the
    // same way when a step is made again, so a refresh never finds the
    // act it led with gone.
    function stepRows(row, things) {
        // One that keeps the launcher holds its act, which closes it, so
        // the right arrow then Return on it does it and closes.
        if (keepsOpen(row) && (things || !row.targets))
            return closingLed(row, things && row.verbs ? row.verbs() : []);
        const made = things ? (row.verbs ? row.verbs() : null) : row.targets ? row.targets() : null;
        // A row that would only copy gains its copy inside wherever it's
        // stepped into, so the copy is never lost to Return stepping in.
        return made && (things || copiesOnly(row)) ? led(row, made) : made;
    }

    // What a step into a row holds: its own rows, then a thing's parts
    // after what can be done to it. Inside a network or a device whose own
    // act changes something, which Return steps into rather than doing,
    // the first is never one that changes anything, so a Return that steps
    // in and a second after it only ever show (Catalogue.js's quietFirst).
    // Anywhere else its own order stands: a setting's act still leads its
    // step, a sound output's use, and an answer's levels its copy. Null
    // where it holds nothing. `spent`, where given, is told how long its
    // acts, its parts and their ordering took, so a step's line says which
    // of its making to cut (Stepped.steppedMaking), and the laps its acts'
    // maker closed (stepLap).
    function inside(row, things, spent) {
        const began = KeyTimes.now();
        const outer = stepLaps;
        stepLaps = Laps.begun(began);
        let own = null;
        let laps = {};
        try {
            own = stepRows(row, things);
        } finally {
            laps = stepLaps.parts;
            stepLaps = outer;
        }
        const acted = KeyTimes.now();
        const parts = things ? partsIn(row) : [];
        const parted = KeyTimes.now();
        const into = parts.length > 0 ? (own ?? []).concat(parts) : own;
        const ordered = into && things && stepsThing(row)
            ? Catalogue.quietFirst(into, one => root.commandNamed(one)) : into;
        if (spent)
            Object.assign(spent, { acts: acted - began, parts: parted - acted,
                ordering: KeyTimes.now() - parted, laps });
        return ordered;
    }

    // Steps into a row: a thing's verbs, or a verb's targets. Says whether
    // there was anywhere to go.
    // A walk (walkTo) says how each step is taken: one it only passes
    // through (`passing`) isn't searched, and where it stood (`stood`) is
    // kept for -; a walk learns no pick, since nothing was typed for it.
    function enter(row, walk) {
        if (!row || row.gone)
            return false;
        const passing = walk?.passing === true;
        traces.began("step", { into: row.key ?? "", depth: held.length });
        // A step is timed to its frame as a key is, named by the arrow and
        // the row, so a slow place shows in the journal and the trials
        // (Joel, 2026-10-28: "programs from the main launcher screen takes
        // for fucking ever to load").
        // A walk is one step, timed once as the place it ends in from when
        // it began (`begun`), so Machine on the way to Power is no step of
        // its own: timed as each, one walk said two steps, and the first
        // left out what the last took (a council, 2026-11-17).
        const { began, heard, pressed, collected, thread } = walk?.begun ?? stepBegun();
        // The step's own parts are from its own start, and the places a
        // walk passed before it are said as passing (Stepped.stepped).
        const stepAt = Date.now();
        const walked = walk?.begun ? began : undefined;
        if (held.length > 0 && row.given) {
            ask(row);
            // A walk that ends on an ask, as a terminal's go to a
            // password's, is timed as where it ends, its last step's parts
            // saying what it passed.
            if (walked !== undefined && !passing && stepTimed())
                keyTimed(`\u2192 ${row.name}`, began, heard, pressed, collected, true, thread,
                    row.key);
            return true;
        }
        // A step in that Joel's key made is a look, so an opening that
        // only looked inside and left isn't counted a miss (Trials.qml).
        const went = () => {
            trials.wentIn(pressed);
            return true;
        };
        // A step in from what's typed at the top says it was what was meant,
        // as doing it would, so "void" and a step into The Void lands on
        // it next time (VKCF3Z, 2026-11-12), however it was stepped into.
        // One that can't be taken back is learned only once done, so a
        // step into powering off and back out teaches nothing.
        const meant = walk === undefined && held.length === 0 && typed.trim() !== ""
            && !!row.key && !row.confirm;
        // A step taken while an opening is still timed is its opening's, as
        // Super+N steps through For You onto the notices on screen, and
        // timed in the opening's line: open is already true by then, so only
        // the ask held until its frame tells them apart. Timed again, each of
        // Joel's "→ On Screen" took its opening's frame, a median 110 ms,
        // the slowest place in his journal (2026-11-14). The fill's walk
        // into a kept place is its opening's too, though its frame is
        // drawn and the ask let go by then: a kept Super+N timed its fill
        // as "→ On Screen" (a gate, 2026-11-16).
        const timed = stepTimed() && !passing;
        // A place found from the top that sits in another is stepped into
        // through it, so the path says where it lives. Its line says the
        // places it made as a step's does, beside the search that drew it.
        if (held.length === 0 && row.category && placesAbove(row.category).length > 0) {
            if (meant)
                learnAfterFrame(typed, row.key);
            searchParts = null;
            let at = { made: stepAt, pushed: stepAt };
            listedAsStep(() => {
                at = intoCategory(row.category, walk === undefined ? typed : "");
            });
            searchParts = trials.stepped(searchParts, { walked, began: stepAt, made: at.made,
                pushed: at.pushed, opened: at.pushed, ended: Date.now() });
            if (timed)
                keyTimed(`\u2192 ${row.name}`, began, heard, pressed, collected, true,
                    thread, row.key);
            return went();
        }
        if (steppedAsLed(row))
            return went();
        const things = asThing(row, held.length === 0 || collecting);
        const spent = {};
        const into = inside(row, things, spent);
        // A collection with nothing in it still holds the places its
        // vocabulary names, which a step into it shows: Agents with no
        // agent running still leads to its Quests and Runs. A row
        // saying what it holds when empty, as Waiting on You does, is a
        // place stepped into however little it holds.
        const places = things && row.from ? partsOf(row.from).length : 0;
        if (Held.offers(into, places, row.empty) === null)
            return false;
        if (meant)
            learnAfterFrame(typed, row.key);
        const made = Date.now();
        // Going back lands on the row stepped into, as oil's - lands on the
        // folder it came from, though it was stepped into without being
        // selected, as the file picker holds each folder on the way to
        // where it opens; Return steps into the selection, so it's the same.
        //
        // A source no step held before becomes wanted as its step is held,
        // and says its rows changed, which may be only the rows just read
        // for the step (Wanted.readByStep, which refreshed() asks). Whether
        // they were read as they stand is asked now, before it's wanted.
        newlyHeld = Wanted.heldAnew(row.from ?? null, held);
        try {
            held = held.concat([Object.assign(here(), walk?.stood ?? {}, {
                key: steadyId(row), row: row, rows: into ?? [], learned: meant })]);
        } finally {
            newlyHeld = null;
        }
        const pushed = Date.now();
        if (row.from)
            row.from.opened();
        // A step into a place opens it as an opening does, the place made
        // then too: its frame is the opening's while one is awaited, and
        // otherwise taken as now, a step drawing in the frame after.
        if (row.from) {
            const steppedAt = Steady.unawaited(openAsked, KeyTimes.now());
            placeOpened = Steady.opened(prompt.keysTaken, steppedAt, row.from.settings.name,
                steppedAt);
        }
        // A row that marks what it holds once Joel's looked inside, as
        // For You's notices count as seen, says so only on a step in,
        // never when `:` lists its acts (Now.qml's noticesRow).
        if (typeof row.stepped === "function")
            row.stepped();
        const opened = Date.now();
        // What was typed found the row, so it goes: inside, everything the row
        // holds shows, and the left arrow puts it back on the way out. Stepped
        // into from a collection's match, the match stays selected among all
        // it holds (Joel, 2026-10-26: stepping in keeps the match). A step
        // whose line holds its words, as a save's name, puts them back.
        searchParts = null;
        if (!passing)
            listedAsStep(() => listStepped(row));
        // Said as a key's are: making the step's lists, what each part of
        // stepping took, and the search that drew its rows, whose parts
        // restart() left.
        searchParts = trials.stepped(searchParts, { walked, began: stepAt, made, pushed, opened,
            ended: Date.now(), making: spent });
        if (timed)
            keyTimed(`\u2192 ${row.name}`, began, heard, pressed, collected, true, thread,
                row.key);
        return went();
    }

    // When a step began, on each clock its timing reads.
    function stepBegun() {
        return { began: Date.now(), heard: KeyTimes.now(), pressed: KeyTimes.pressed(),
            collected: Heap.collected(), thread: threadNow() };
    }

    // Lists a step's rows, the field emptied or given the row's words as
    // a key's change is searched, but never timed as a key: no key made
    // it, and the step is timed as its own, or as its opening's. Timed,
    // one Return from what was typed counted twice (a council,
    // 2026-11-17).
    function listedAsStep(list) {
        steppingIn = true;
        try {
            list();
        } finally {
            steppingIn = false;
        }
    }

    // Lists what a step into a row holds, the row's words in the line.
    function listStepped(row) {
        restart(row.words?.() ?? "");
        placeCaret(row);
        if (row.from) {
            const matched = matches.findIndex(one => steadyId(one) === steadyId(row));
            if (matched >= 0) {
                current = matched;
                list.positionViewAtIndex(matched, ListView.Contain);
            }
        }
    }

    // A walk that stopped short, a step on its way gone, ends where it
    // stands: what that step holds is listed, if nothing listed it, and
    // the walk is timed as that place from when it began, as one that
    // went all the way is as its last (enter). Without it, a walk
    // stopped short was timed nowhere (a council, 2026-11-17).
    // Its parts are the search's that listed where it stopped, or, where
    // the step it stopped at listed it, that step's, each with what the
    // walk passed before. One whose first step was gone took Joel
    // nowhere, so it's timed as nothing.
    function walkStopped(begun, list) {
        const stoppedAt = Date.now();
        if (list) {
            searchParts = null;
            listedAsStep(() => listHeld());
            searchParts = trials.passed(searchParts, stoppedAt - begun.began);
        }
        if (held.length > 0 && stepTimed())
            keyTimed(`\u2192 ${held[held.length - 1].row.name}`, begun.began, begun.heard,
                begun.pressed, begun.collected, true, begun.thread, held[held.length - 1].row.key);
    }

    // Whether a step taken now is timed as its own: not while an opening
    // is still timed, nor in the fill's walk into a kept place, each its
    // opening's (enter).
    function stepTimed() {
        return openAsked < 0 && !fillingPlace;
    }

    // Lists what the step held holds, where a walk stopped at a step it
    // was only passing through.
    function listHeld() {
        const onto = held.length > 0 ? held[held.length - 1].row : null;
        restart(onto?.words?.() ?? "");
        placeCaret(onto);
    }

    // What the field is asking for words for, such as a password: the step
    // held last, when its row hands what's typed to `given`.
    readonly property var asking: held.length > 0 && held[held.length - 1].row.given
        ? held[held.length - 1].row : null
    // An ask for words of some length, Start New Work's, which writes them on lines of
    // their own under the path, kept from the moment it opens, rather than on the path's
    // line (Joel, 2026-11-25: "i have no room to type once i choose a folder";
    // "growing as i type would look like shit").
    readonly property bool composing: asking !== null && asking.composes === true

    // An ask whose words go to an agent, Talk to It and its kin, shows the talk under the
    // field where the rows go, as Super+S's line does (TalkSpoken.qml), from what its place
    // serves, rather than over an empty box (Joel at 19:30 on 2026-11-13: "they need to feel
    // more like the void"). The card is as tall as its talks, the field and the foot alone
    // before there are any, its top where it was.
    readonly property bool talkAsked: typeof asking?.talks === "function"
    readonly property var talks: talkAsked ? asking.talks() : []
    readonly property bool talkless: talkAsked && talks.length === 0
    // An answer shown under the field two seconds is one Joel has read, as a session's drawer
    // kept that long is (Agents.qml's staying), which its place tells whoever keeps it, so it's
    // open no more after a restart. It's told again each two seconds while one is shown
    // unread, since the daemon may not yet have heard of the answer the shell shows.
    Timer {
        interval: 2000
        repeat: true
        running: root.open && root.talkAsked && root.talks.length > 0
            && typeof root.asking.heard === "function"
        onTriggered: root.asking.heard()
    }

    // Asks for words in the field, with nothing to choose from below it,
    // the field holding `offered` where a link offered words (newWork).
    function ask(row, offered) {
        held = held.concat([Object.assign(here(), { row: row, rows: [] })]);
        // One that keeps its words, as a talk does, opens on what Joel was
        // typing to it, or sent and not yet delivered, a shell started
        // again included (Drafts.qml). Words a link offered open with the
        // caret at their start, where Joel reads them from, rather than
        // past their end (Y2YBTS, 2026-11-20). One a row carries, his own
        // words a start gave it (Agents' askWhere), opens past their end,
        // where Return gives them again.
        const carried = typeof offered === "string" ? "" : String(row.offered?.() ?? "");
        const kept = typeof offered === "string" ? { text: offered, caret: 0 }
            : carried !== "" ? { text: carried, caret: carried.length }
            : row.draft ? drafts.kept(row.draft) : { text: "", caret: 0 };
        restart(kept.text);
        // Words are what it asks for, so the line is typed in at once.
        prompt.typing();
        if (kept.text !== "")
            prompt.caretTo(kept.caret);
    }

    // Hands over what was typed, and empties the field for another try
    // while the footer says how it went, but for words that start work,
    // which stay (below). `pressed` is when its Return was
    // pressed, or heard where no press was stamped, from which the frame
    // showing what became of the words is timed, held to design.md's 50 ms
    // as Super+S's line is.
    function give(pressed) {
        const words = prompt.text;
        if (words === "")
            return;
        // :q leaves the line, back to the row that asked, rather than going
        // as words; a secret's line gives it, as a password may be :q.
        if (asking.secret !== true && CommandBinding.leaves(words, Options.commands ?? {})) {
            prompt.text = "";
            back();
            return;
        }
        // Kept until its talk says they were delivered, never on Return
        // alone, so a switch before then loses nothing.
        if (asking.draft)
            drafts.sent(asking.draft, words);
        // Given, a page's words are his now, and what he types next is his own.
        offerHeld = null;
        prompt.endWaits = false;
        asking.given(words);
        // Words that start work stay where he wrote them, muted while it starts
        // (Prompt's taken), so the screen shows his Return took and what it took,
        // and a second Return of them is told it started rather than lost (Joel,
        // 2026-11-25 14:33: "no confirmation that it took my enter").
        if (!composing)
            prompt.text = "";
        searchNow();
        wordsGiven = { from: pressed, framing: false };
    }
    // Words handed over, until the frame begun after them is swapped.
    property var wordsGiven: null

    // What a talk's field is still asking for, by whom it goes to.
    readonly property string drafting: asking?.draft ?? ""
    function drafted() {
        if (drafting !== "")
            drafts.typed(drafting, prompt.text, prompt.keptCaret());
    }

    // A collection whose things changed while it's open is searched again,
    // and so is anything stepped into below it, each step's rows asked for
    // again, since they can say how a thing stands, as a Wi-Fi network's say
    // its access points; and a category holding it has its members made
    // again, so Agents in "ai" says how they stand. What's shown refreshes
    // in place (Steady.js): the rows keep the order they're shown in, new
    // ones come at the end, the selection stays on its row and the list
    // where it was scrolled, so nothing moves under the cursor. Only what
    // Joel types orders by rank.
    // Taken once the change has settled, since a provider may say it
    // changed from within its own things changing (Session.qml does),
    // before the rows read from them (choices, partsOfRows) have heard;
    // each source heard is made again once, in the order heard.
    property var refreshing: []
    // While a refresh says its places again (refreshDue), each place's
    // rows as it first listed them, so the step it makes again, the rows
    // the step offers and the search over them read one listing
    // (Steady.js's listedOnce); null between refreshes.
    property var refreshListed: null
    // A place's rows, all it holds, listed once a refresh (refreshListed).
    function everythingOf(source) {
        return Steady.listedOnce(refreshListed, { source, kind: "everything" },
            () => source.everything(), held);
    }
    // The source `enter` steps into, only while it puts the step in
    // `held`, when no step held that source before (Wanted.readByStep).
    property var newlyHeld: null
    // The opening a place may still be being made for (Steady.js's
    // making): the launcher's own, or a step into a place. And the
    // sources whose refresh under way is their catching up with it, whose
    // place is said in its own order with the rows gone left out.
    property var placeOpened: null
    property var refreshMaking: []
    // How long after an opening a catch-up is still its making, where a
    // check sets it (the IPC's makingWithin): a builder under load
    // answers later than any bound that suits a desk, and no check judges
    // a time. Steady.js's own otherwise.
    property int makingWithin: -1
    // The bound a check set, or none, for Steady.js's own.
    function makingSet() {
        return makingWithin >= 0 ? makingWithin : undefined;
    }
    // A change told from a daemon's line is timed from it, on the
    // monotonic clock, to the frame niri presents with it (Hearing.js).
    // It's heard when the launcher takes the change its line is timed
    // from, so a change put off to the turn's end says it waited there.
    function updatedFrom(source) {
        const line = Hearing.heardAt();
        if (!(open && line > 0))
            return;
        const place = source.settings.name;
        const was = updatesWaiting[place];
        updatesWaiting = ChangesPresented.heard(updatesWaiting, place, line);
        if (updatesWaiting[place] !== was) {
            updatesHeard[place] = KeyTimes.now();
            updatesBy[place] = Hearing.heardBy();
        }
    }
    // `refreshedFor`, when the launcher refreshes a source itself, says
    // what for.
    function refreshed(source, refreshedFor) {
        updatedFrom(source);
        // Heard while a refresh is held for home's find, it waits on the
        // find, which makes it in the slice after, not on the pace. Only
        // till home's found: one after is made at once or in that slice,
        // a frame or so on, and one asked again (reanswer) waits on nothing.
        updatesHeld = ChangesPresented.heldFrom(updatesHeld, updatesHeard, {
            places: [source.settings.name], at: KeyTimes.now(),
            holding: fillFinding && refreshHeld });
        // A collection's note is read as the corpus is joined, so a source
        // saying it changed marks it stale even when its things are the
        // same.
        choicesStale = true;
        // Its rows are those the step just read, so none is made again;
        // its note may have moved, so the choices are joined after the
        // step's frame rather than in it.
        if (Wanted.readByStep(source, newlyHeld, refreshedFor)) {
            Report.say(`${source.settings.name} said only what its step read`);
            afterFrame(freshen);
            return;
        }
        // Only a key that acted owns a change beside it, to a place on
        // screen (Pacing.keyed), timed from when its work was done
        // (Pacing.sinceKey). What's on screen is read only beside such a
        // key, since it looks through what's listed.
        const now = KeyTimes.now();
        const ago = Pacing.sinceKey(now, keyHeardAt, keyDoneAt);
        const moved = keyMovedOnly();
        const near = open && !moved && ago < keyedWithin;
        // A source's change to rows the launcher doesn't show, its own
        // while a step below one is held (Provider.qml's changedUnseen),
        // is one to a place none of whose rows are on screen, as Pacing
        // has it.
        const unseen = source.changedUnseen === true;
        const byKey = near
            && Pacing.keyed(ago, moved, keyedWithin, !unseen && onScreen(source));
        // A change no key owns joins the acts waiting on its source's
        // refresh, so the leave that refresh makes is guessed, and a
        // key's act whose source already waits, its refresh to take a
        // change heard before the key, is recorded joined
        // (Held.changeDoes), so a share's change never rides on his key.
        const does = Held.changeDoes({ ago, moved, within: keyedWithin, shown: byKey,
            waiting: refreshing.includes(source) });
        if (does.joins)
            Held.mixIn(keyedActs, source);
        // One just past it is said, so a key's change left to the pace is
        // seen for what it was, and one drawn nowhere says so.
        if (open && !byKey && !moved && ago < 1000)
            Report.say(`heard ${source.settings.name} ${Math.round(ago)} ms after a key's work`
                + (unseen ? ", none of it shown" : ""));
        // What moved, as its source says or the launcher refreshed it for
        // (Pacing.movedFor), each telling for the key in turn.
        const told = keyedActs.find(one => one.source === source && one.heard === keyHeardAt);
        if (byKey && told)
            told.why = Pacing.movedFor(told.why, source.changedWhy, refreshedFor, now - told.at);
        if (byKey && !told) {
            // Which key, who told it and when, so a slow one says whether
            // a daemon was late or the shell was (Pacing.actSaid).
            const act = { source: source, name: source.settings.name, key: keyHeardName,
                heard: keyHeardAt, at: now, done: Infinity, by: Hearing.heardBy(),
                collected: keyCollectedAt, mixed: does.mixed,
                why: Pacing.movedFor("", source.changedWhy, refreshedFor, 0) };
            keyedActs = keyedActs.filter(one => one.heard === keyHeardAt).concat([act]);
            // When the key's own work is done, and the change could be shown.
            Qt.callLater(() => act.done = KeyTimes.now());
        }
        // What a key changed is shown at once, whatever else waits on the
        // pacing below, so it's in the key's own frame or the next; and so
        // is a daemon's word on what an act asked it, whenever it comes.
        if (byKey || Object.values(becoming).some(one => one.from === source)) {
            if (byKey)
                refreshesKeyed += 1;
            if (!refreshing.includes(source))
                refreshing = refreshing.concat([source]);
            Qt.callLater(refreshDue);
            return;
        }
        if (refreshing.includes(source))
            return;
        refreshing = refreshing.concat([source]);
        // The first change is taken at once, and those after it within three
        // times the last three refreshes' median cost, a quarter second at
        // most, together (launcher/Pacing.js).
        if (!open) {
            Qt.callLater(refreshDue);
            return;
        }
        const heard = Pacing.heard(pace, Date.now(), refreshPace);
        keepPace(heard.pace);
        if (heard.now)
            Qt.callLater(refreshDue);
    }
    readonly property int refreshPace: 250
    // How many refreshes the open launcher has made, and the wait each
    // earned by its cost (Pacing.apart), for the check that no refresh
    // begins before the last one's wait is out however fast its sources
    // change, so dear ones come at most four a second; and how many
    // changes were taken at once as a key's own, for the check that an
    // arrow takes none.
    property int refreshesDone: 0
    property real refreshesPaced: 0
    property int refreshesKeyed: 0
    property var pace: Pacing.rested()
    // The timer rings when the pace says a refresh is due, and is stopped
    // once none waits.
    function keepPace(now) {
        pace = now;
        if (now.due === null) {
            refreshPacing.stop();
        } else if (!refreshPacing.running) {
            refreshPacing.interval = Math.max(0, now.due - Date.now());
            refreshPacing.start();
        }
    }
    Timer {
        id: refreshPacing
        onTriggered: {
            root.keepPace(Pacing.rang(root.pace));
            root.refreshDue();
        }
    }

    // What a key changed, timed from the key to the frame that shows it
    // (Joel, 2026-11-07: "when i modify something in the launcher, like
    // marking read, snoozing, ignore, whatever, it should show right
    // away"). A source saying it changed within a frame or two of a key
    // changed by what the key did, as Read or Not Now does it; each is
    // kept with when that key was heard and when its work was done, until
    // the refresh that shows it is drawn.
    readonly property int keyedWithin: 50
    property real keyHeardAt: -Infinity
    property real keyDoneAt: -Infinity
    // Which of the prompt's keys that was, and whether it only moved, as
    // the prompt said of it (Held.movedSaid), so a letter typed after
    // it, clearing the prompt's word, leaves its move standing.
    property int keyHeardKeys: 0
    property bool keyHeardMoved: false
    // The last such key by name, and the collector's count as it was heard,
    // so a slow act says which key it was and what collecting took of it.
    property string keyHeardName: ""
    property real keyCollectedAt: 0
    property var keyedActs: []
    property var actsDrawing: Pacing.unframed()

    // Whether the key the clock is timed from only moved.
    function keyMovedOnly(): bool {
        return keyHeardMoved;
    }

    Connections {
        target: prompt

        // Only a key that acted moves the clock, as the prompt says it
        // (its keyActed, before counting the key): a letter typed into
        // the find or a count begun leaves it at the key before, so a
        // source changing beside one is left to the pacing, as Slack's
        // answers arriving while Joel types are. A modifier alone, as the
        // Shift before a capital, is no key taken, so it never comes here
        // and the Return after it is still the first key after a leave.
        function onKeysTakenChanged() {
            if (prompt.keyActed)
                root.keyActs();
        }

        function onKeyMovedChanged() {
            root.keyHeardMoved = Held.movedSaid(root.keyHeardMoved, root.keyHeardKeys,
                prompt.keysTaken, prompt.keyMoved);
        }
    }

    // Times the clock from the key the prompt took last. The prompt calls a
    // key acting by what it read; one it gave over as meaning nothing, or
    // as Escape at rest, acts after all where the launcher does something
    // with it (doKeyed, the prompt's onRested), which times it before it
    // does, so the rows that act changes count as Joel's. A key the
    // prompt's modes never read (`outside`, by its name), as a secret's
    // keys and the command line's Return, is none of the prompt's counted
    // keys, and only a move where its caller says so (`moved`).
    function keyActs(outside = "", moved = false) {
        const heard = KeyTimes.now();
        keyHeardAt = heard;
        keyHeardName = outside === "" ? prompt.keyTaken : outside;
        keyCollectedAt = Heap.collected();
        keyHeardKeys = outside === "" ? prompt.keysTaken : -1;
        keyHeardMoved = outside === "" ? Held.movedSaid(false, prompt.keysTaken,
            prompt.keysTaken, prompt.keyMoved) : moved;
        // Its work is done once its handler has returned.
        Qt.callLater(() => {
            if (root.keyHeardAt === heard)
                root.keyDoneAt = KeyTimes.now();
        });
    }

    // The acts whose refresh has run, begun at `begun`, to be timed by the
    // frame after it. One whose refresh drew nothing (`done`'s `shown`) is
    // said so and not timed: no frame of its own follows it, so the next,
    // drawn for anything else, would be taken for its.
    function actsRefreshed(done, begun) {
        const due = done.map(one => one.source);
        const refreshed = keyedActs.filter(one => due.includes(one.source));
        if (refreshed.length === 0)
            return;
        keyedActs = keyedActs.filter(one => !due.includes(one.source));
        const drew = done.filter(one => one.shown).map(one => one.source);
        const shown = refreshed.filter(one => drew.includes(one.source));
        for (const one of refreshed.filter(each => !drew.includes(each.source)))
            Report.say(`act in ${one.source.settings.name} drew nothing`);
        for (const one of shown)
            one.begun = begun;
        if (shown.length > 0)
            actsDrawing = Pacing.refreshedActs(actsDrawing, shown);
    }

    // Each act a frame showed, `shown`, timed to it, said for the test and,
    // slow enough to feel, in the journal, as a key's is (Trials.qml). Only
    // the last key's: one an earlier key changed, whose refresh drew nothing
    // new, had no frame of its own, and the one now drawn is another key's.
    function actsDrawn(shown) {
        const drawn = KeyTimes.now();
        for (const one of shown.filter(each => each.heard === keyHeardAt)) {
            const took = Math.round(drawn - one.heard);
            const waited = Math.round(one.begun - one.done);
            const name = one.source.settings.name;
            Report.say(`act shown in ${name} after ${took} ms, `
                + `refreshed ${waited} ms after the key's work`);
            // What its source said moved, so a change drawn as the key's
            // names itself.
            Report.say(`act moved in ${name}: ${one.why}`);
            if (took >= 50)
                console.info(Pacing.actSaid(Object.assign({}, one, { by: one.by || "the shell" }),
                    drawn, keyDoneAt, Heap.collected()));
        }
    }
    // A condition a shown place names has moved, as when the charger goes
    // in: its rows are made again, so what it held stays dimmed and says
    // why, rather than freezing as it was (see `conditions`).
    function conditionMoved() {
        if (!open || asking || !held.some(step => !!step.row.category?.while))
            return;
        const steps = held.map(step => step.row.category?.while ? Object.assign({}, step, {
            rows: Steady.kept(step.rows, members(step.row.category), pairedId)
                .map(row => heldBack(step.row.category, row))
        }) : step);
        if (remade(steps, held.length) !== "made")
            return;
        held = steps;
        reshow(steps.length);
    }

    // Each place held said again from its members, as a provider whose
    // rows it holds first hears its daemon: a row it couldn't make before
    // its records came, as Heat's, comes in place, and a place's own row
    // says how it stands now, as Power's charge in Machine. Before, each
    // read its source as it was asked, so the place was whole at once.
    // The place's own order wins over Steady's, which puts a row new to
    // it last: Heat belongs between Memory and Disk, and the place is
    // still being made, a moment after it was stepped into.
    function placesRead() {
        if (!open || asking || !held.some(step => !!step.row.category))
            return;
        const steps = held.map(step => step.row.category ? Object.assign({}, step, {
            rows: members(step.row.category).map(row => heldBack(step.row.category, row))
        }) : step);
        if (remade(steps, held.length) !== "made")
            return;
        held = steps;
        reshow(steps.length, true);
    }

    // A row a condition holds back now, dimmed, saying why in the place's
    // words; any other as it is. It's judged by the row's id alone, so a
    // row said again from a new reading is held back the same as one
    // Steady kept.
    function heldBack(category, row) {
        const asked = "answer:";
        const id = (row.is ?? "").startsWith(asked) ? row.is.slice(asked.length) : "";
        const named = (category.while ?? {})[id];
        if (named === undefined || holdsNow(category, id))
            return row;
        return Object.assign({}, row, { gone: true, note: (category.said ?? {})[named] ?? "" });
    }

    Connections {
        target: UPower
        function onOnBatteryChanged() {
            root.conditionMoved();
        }
    }

    function refreshDue() {
        if (refreshing.length === 0)
            return;
        // One that comes before a kept home's slice waits for it, as it
        // would join and search home inside the fill's frame, or change
        // home before home is found; it's made in a slice of its own after
        // the find (wakeNext), or at once on a shut (refreshesAgain). Shut,
        // nothing's held, so a shut stopped short leaves no source waiting.
        if (fillFinding && open) {
            refreshHeld = true;
            updatesHeld = ChangesPresented.heldFrom(updatesHeld, updatesHeard, {
                places: refreshing.map(source => source.settings.name), at: KeyTimes.now(),
                holding: true });
            return;
        }
        // Any refresh made takes those held with it, so the slice after the
        // find makes one only while one held still waits.
        refreshHeld = false;
        keepPace(Pacing.took(Date.now(), pace));
        const refreshedAt = pace.at;
        const begun = KeyTimes.now();
        const wasOpen = open;
        if (open) {
            refreshesDone += 1;
            freshen();
        }
        const due = refreshing;
        // Those of them catching up with an opening, where the place
        // shown is theirs, are said in their own order, the place still
        // being made (Steady.making, which says how far that reaches).
        refreshMaking = !open ? [] : due.filter(source => Steady.shownPlace(held, source)
            && Steady.making(placeOpened, source.settings.name, {
                catches: source.catchesUp === true, now: KeyTimes.now(),
                keys: prompt.keysTaken, within: makingSet() }));
        // When each began, by the shell's clock, which the pacing goes by:
        // a report said as one ends is moved by its own work.
        if (open)
            for (const source of due)
                Report.say(`refresh of ${source.settings.name} began ${refreshedAt}`);
        refreshing = [];
        // The list is shown again once for every source that changed it,
        // not once each: at home, sessions and people changing together
        // composed it twice a refresh (keeps-up, 48 times in 46 refreshes,
        // 2026-11-09).
        // And each place said again is listed once for all of it, so a
        // change in Agents held open lists its sessions once, not three
        // times (refreshListed), and only while it's said again, so no
        // listing outlives the refresh, however it ends.
        refreshListed = { due: due, listed: [] };
        let done = [];
        try {
            done = due.map(source => {
                const startedAt = Date.now();
                const started = KeyTimes.now();
                // One source that throws leaves the rest still refreshed, and
                // says so, rather than leaving them waiting for a next change.
                // What it changed before it threw is shown again, so the list
                // never shows a step it may have left.
                let shown = false;
                let threw = false;
                try {
                    shown = refreshNow(source);
                } catch (error) {
                    threw = true;
                    console.warn(`launcher: refreshing ${source.settings.name} failed: `
                        + Thrown.shown(error));
                }
                // Asked first, so its name isn't built for every source with
                // nothing listening, as the one fixed name below needn't be.
                if (spansHeard)
                    feltSpan(`${source.settings.name} changing`, started);
                return { source, startedAt, shown, threw, tookMs: KeyTimes.now() - started };
            });
            if (done.some(one => one.shown || one.threw)) {
                const reshown = KeyTimes.now();
                // In their own order only where every source that changed
                // what's shown is still making its place: one that isn't
                // holds its rows still, and they're all one list.
                const shown = done.filter(one => one.shown || one.threw);
                reshow(held.length, shown.every(one => !one.threw
                    && refreshMaking.includes(one.source)) ? "afresh" : false);
                feltSpan("showing again", reshown);
            }
        } finally {
            refreshListed = null;
            refreshMaking = [];
        }
        for (const one of done)
            updateDrawn(one.source.settings.name, one.shown, begun);
        // Each a span of the opening (Traces.qml), saying which source
        // changed, how long its own work took by the shell's clock, and how
        // many rows the list held after (Y2YBTS, 2026-11-07).
        for (const one of done) {
            if (one.shown)
                Report.say(`refreshed ${one.source.settings.name}`);
            traces.did("refresh", one.startedAt, { source: one.source.settings.name,
                tookMs: one.tookMs, rows: matches.length, depth: held.length });
        }
        actsRefreshed(done, begun);
        // A source that threw isn't asked again for what it holds, which
        // would throw again with nothing to catch it; its holds wait for
        // its next change.
        heldAgreed(done.filter(one => !one.threw).map(one => one.source));
        // What it cost sizes how long the next change waits (Pacing.js).
        pace = Pacing.costed(pace, KeyTimes.now() - begun);
        if (wasOpen)
            refreshesPaced += Pacing.apart(pace.cost, refreshPace);
    }

    // What an act's rows will be once the daemon it asks has done it, by
    // each row's key, drawn now and held until its source agrees
    // (launcher/Becoming.js): Wi-Fi's Disconnect reads disconnected on the
    // key's own frame, not once wifid has said so.
    property var becoming: ({})
    readonly property bool anyBecoming: Object.keys(becoming).length > 0
    // How long a daemon has to agree before its row is put back: wifid
    // leaves a network, bluez a device and systemd starts a service well
    // within it.
    readonly property int becomingWithin: 5000

    // A row of `from`'s, by its key, drawn as `row` from now until its source
    // makes it so, or left out where `row` is null. What's said if it never
    // comes names the row as `name` and what was asked by `act`'s verb. One
    // whose outcome can't be foretold says when it's `done`, and one slower
    // than a daemon how long it's waited for, `within` ms (Becoming.js).
    function becomes(from, key, row, said) {
        becomesAll(from, [{ key: key, row: row }], said);
    }

    // Several of `from`'s rows, each { key, row }, held as one act's.
    function becomesAll(from, holds, said) {
        if (holds.length === 0)
            return;
        const now = Object.assign({}, becoming);
        const at = Date.now();
        const how = Object.assign(typeof said.done === "function" ? { done: said.done } : {},
            said.within > 0 ? { within: said.within } : {});
        for (const one of holds) {
            now[one.key] = Object.assign({ key: one.key, from: from, row: one.row,
                name: said.name, act: said.act, at: at }, how);
            Report.say(`becoming ${one.key}`);
        }
        // Its source's rows are wanted from here until it agrees, so one
        // still waiting to wake follows the open first, alone (wantedOf).
        followThose([from ?? null], "a row becoming");
        becoming = now;
        timeBecoming();
        refreshed(from, "a row becoming");
    }

    // Its source wouldn't do what was asked of its row `key`, saying why in
    // its own words, or "" for no word yet. A row held becoming is taken
    // back; one held nowhere is said by `asked`, { name, act }, as its source
    // gives them, rather than dropped: a timer's Pause refused was never
    // said (Becoming.js's refusal).
    function becameNot(key, why, asked) {
        const refusal = Becoming.refusal(becoming, key, asked);
        if (refusal?.held)
            takenBack(refusal.held, why);
        else if (refusal?.told)
            toldNot(refusal.told.name, refusal.told.act, why);
    }

    function takenBack(one, why) {
        letGo([one.key]);
        toldNot(one.name, one.act, why);
        Report.say(`not become ${one.key}${why === "" ? "" : `: ${why}`}`);
        refreshed(one.from, "a row taken back");
    }

    // That an act on `name` wasn't done, `why` in the daemon's words, or
    // with none, that it hasn't been yet: said now while the launcher is
    // open, else as it next opens, as an act that shut it is told.
    function toldNot(name, act, why) {
        walkRefused(why);
        const said = Becoming.notDone(Words.field.becoming, name, act, why);
        toldThat(said.what, said.why);
    }

    // That `what` wasn't done, and `why`, said as toldNot says it: the failed
    // mark beside it in the alert, why muted.
    function toldThat(what, why) {
        tellOnOpen(failedTold(what, why), true, what);
    }
    // As toldThat, but beside what the opening said, where the foot says
    // it still (tellBeside).
    function toldBeside(what, why) {
        tellBeside(failedTold(what, why), true, what);
    }
    // A failure outranks an operator's word, which the foot says ahead of
    // what's said (foot.toldNow): a d, u or line whose act is refused, as
    // it runs or later, shows the refusal rather than its done word: one
    // said as it runs leaves operatorTells silent for that act (failedFor),
    // and one said later clears the word.
    function failedTold(what, why) {
        failedNow();
        return failedWords(what, why);
    }
    function failedNow() {
        operatorSaid = null;
        failedFor = actsBegun;
    }
    // The words a failure is said in, which touch nothing the foot says now.
    function failedWords(what, why) {
        return Becoming.told({ mark: Theme.glyph.failed, what, why },
            { what: Theme.alert, why: Theme.muted });
    }
    // Says where words in the field came from, which nothing failed, and
    // gives what it said.
    function toldWhence(what) {
        const told = Becoming.told({ mark: Theme.glyph.link, what, why: "" },
            { what: Theme.text, why: Theme.muted });
        tellOnOpen(told, true, what);
        return told;
    }

    function letGo(keys) {
        becoming = Becoming.without(becoming, keys);
        timeBecoming();
    }

    // The rows to show, each held row as it will be.
    function live(rows) {
        if (!anyBecoming)
            return rows;
        const laid = Becoming.laid(rows, becoming, reads);
        // What's returned already shows each agreed row as its source made
        // it, so nothing is drawn again for them.
        if (laid.agreed.length > 0)
            settled(laid.agreed);
        return laid.rows;
    }

    function reads(one, row) {
        return one.from.says([row], [], true);
    }

    // Holds let go once their rows agree, or can't be read to tell, each
    // source's rows drawn again: what's drawn is still each row as it was
    // to become, and nothing else redraws a source that hasn't changed.
    // WARP's switch row read Connect for 30 s after its source said
    // connected, on 17 Nov, from a hold let go and never drawn again.
    function agreed(keys) {
        const sources = [...new Set(keys.map(key => becoming[key]?.from).filter(Boolean))];
        settled(keys);
        for (const source of sources)
            refreshed(source, "a row agreed");
    }

    function settled(keys) {
        for (const key of keys)
            Report.say(`became ${key}`);
        letGo(keys);
    }

    // The row a hold's source makes now, wherever the launcher reads it: its
    // things, its collection's members, or a step shown; null where none
    // is, and undefined where it can't be told, as a step's act once the
    // step is left, or a step's row drawn as it will be, which is the
    // hold's own and says nothing of its source (Becoming.made).
    function nowRow(one) {
        const key = one.key;
        const own = one.from.rowNow(key);
        if (own !== undefined)
            return own;
        const found = Becoming.made(one.from.things.concat(one.from.everything())
            .concat(...held.map(step => step.rows ?? [])), key);
        if (found !== null)
            return found;
        return String(key).startsWith("verb:") && !open ? undefined : null;
    }

    // Each hold whose source has just been heard from, let go once its row
    // reads as it was to become, or is gone as it was to go.
    function heldAgreed(sources) {
        if (!anyBecoming)
            return;
        const done = Object.values(becoming).filter(one => sources.includes(one.from))
            .filter(one => {
                const now = nowRow(one);
                return now !== undefined && Becoming.agrees(one, now, reads);
            });
        if (done.length > 0)
            agreed(done.map(one => one.key));
    }

    // A hold no source agreed to in time is put back, saying so, unless its
    // row agrees now, or can't be read to tell. The timer comes again for
    // those still held, as Becoming.fire says, even where it came early
    // and found none late.
    function becameLate() {
        becomeAgainIn(Becoming.fire(() => becoming, Date.now(), becomingWithin, one => {
            const now = nowRow(one);
            if (now === undefined || Becoming.agrees(one, now, reads))
                agreed([one.key]);
            else
                takenBack(one, "");
        }));
    }

    function timeBecoming() {
        becomeAgainIn(Becoming.nextDue(becoming, Date.now(), becomingWithin));
    }

    function becomeAgainIn(due) {
        if (due < 0) {
            becomingDue.stop();
            return;
        }
        becomingDue.interval = Math.max(1, due);
        becomingDue.restart();
    }

    Timer {
        id: becomingDue
        onTriggered: root.becameLate()
    }
    // Whether what's shown is to be said again for the source, which
    // refreshDue does once for all of them; the steps held are made again
    // here, each source's on the last's.
    // Whether any of `source`'s rows are on screen now, as refreshNow reads
    // them: at home its collection's row, or with something typed a row of
    // its own listed; stepped in, a step it gave or holds, or the thing
    // of its own the top found.
    function onScreen(source) {
        if (!open)
            return false;
        if (held.length === 0) {
            if (typed.trim() === "")
                return collections.includes(source);
            const listed = new Set(matches.map(row => row.key));
            return listed.has(`collection:${source.settings.name}`)
                || matches.some(row => row.endedBy === source)
                || source.things.some(own => listed.has(own.key));
        }
        const top = held[0].row;
        const found = own => own.key === top.key;
        return held.some(step => step.row.from === source
            || !!step.row.category && holdsFrom(step.row.category, source))
            || top.endedBy === source
            || !top.from && !top.category
                && (source.things.some(found) || source.looksThrough().some(found));
    }

    function refreshNow(source) {
        if (!open || asking)
            return false;
        // Out at the top, a row the search found from it is said again in
        // place, so a setting Return changed shows how it stands now
        // (Joel, 2026-10-26: an act that changes something stays open and
        // shows the new state on its row at once).
        if (held.length === 0) {
            // Home, with nothing typed, names each collection with what it
            // holds, so a collection that changed says it again in place:
            // Agents makes its rows only once the launcher is open, after
            // home was first drawn from none, and a session can start while
            // home is shown.
            // The collection found by name is said again too, since it can
            // say how what it holds stands (homeSays), as Agents' row does.
            // And what's typed is searched again when the source now holds
            // a thing it finds, though none was shown: a document Drive
            // sent once its daemon answered, after the words were typed,
            // never showed until they changed (2026-11-07, the picker's
            // Drive save in vm-desktop-opens-files, core #2148).
            const home = typed.trim() === "" && collections.includes(source);
            return home || typed.trim() !== "" && (matches.some(row => row.endedBy === source
                || row.key === `collection:${source.settings.name}`
                || source.things.some(own => own.key === row.key)) || reaches(source));
        }
        const from = held.findIndex(step => step.row.from === source);
        const ofSource = step => !!step.row.category && holdsFrom(step.row.category, source);
        // A thing of its own stepped into from the top, as a program is, is
        // made again too, with everything it holds, so its Media and Sound
        // say how its player and its streams stand now. What the top found
        // is one of the rows its source's search looks through
        // (looksThrough), which can be more than its things: People lists
        // none and finds anyone, so its things alone missed a person found
        // by name, whose Write in Slack then never lit where it stood. Those
        // are read only when its things don't hold the row, and only for a
        // step stepped into from the top.
        const fromTop = from < 0 && held.length > 0 && !held[0].row.from && !held[0].row.category;
        const found = row => row.key === held[0].row.key;
        // One a search ended with is asked of its source again, for what
        // was typed then, and kept knowing who gave it.
        const endedFor = held.length > 0 ? held[0].row.endedFor : "";
        const ended = fromTop && held[0].row.endedBy === source ? source.last(endedFor) : null;
        const own = !fromTop ? [] : ended
            ? [Object.assign({}, ended, { endedBy: source, endedFor: endedFor })]
            : source.things.some(found) ? source.things : source.looksThrough();
        const top = fromTop && own.some(found);
        if (from < 0 && !top && !held.some(ofSource))
            return false;
        const steps = held.map(step => ofSource(step) ? Object.assign({}, step, {
            rows: Steady.kept(step.rows, members(step.row.category), pairedId)
                .map(row => heldBack(step.row.category, row))
        }) : step);
        // The step whose row is the source's own is made again too, as
        // enter made it: only the steps below it were, so Now stepped into
        // kept a row that had left it, undimmed, until it was left (PN2VZC,
        // a7b9d465: Work Network's row, past 30 s in one of four runs).
        // The step below is looked for in all the collection lists, its
        // parts too, so one held in Agents' Spec or Budgets is made again
        // rather than left frozen as it was stepped into (2026-11-18).
        const offered = from < 0 ? [] : listedWhole(source);
        // A step left shows itself, so it's shown, and the steps it held
        // aren't put back over where it went. Counted as shown, it's shown
        // once more after the step out's own search, for the updates
        // measure to count it: one search, once a step is left.
        const itself = from < 0 ? "made"
            : heldAgain(steps, Held.own(steps, from, offered, heldWays(source)), source);
        if (itself !== "made")
            return itself === "left";
        const above = top ? own : offered;
        const below = remade(steps, top ? 0 : from < 0 ? held.length : from + 1, above, source);
        if (below !== "made")
            return below === "left";
        held = steps;
        return true;
    }

    // How Held.js finds a held step's row among those offered now, what a
    // row stepped into offers, as enter makes it, and how those rows keep
    // the order the step shows them in; and, for `source`, all it
    // searches, which Held.js reads only for what a search found in it
    // that isn't listed (foundNow).
    function heldWays(source) {
        return {
            looked: () => source ? source.looksThrough() : [],
            same: sameRow,
            into: (thing, at, steps) => {
                const things = asThing(thing, at === 0 || collects(steps[at - 1]));
                return Held.offers(inside(thing, things),
                    things && thing.from ? partsOf(thing.from).length : 0, thing.empty);
            },
            // A place still being made as its source catches up with the
            // opening takes its rows as offered, in its own order.
            keep: (step, into) => source && refreshMaking.includes(source) ? into
                : Steady.kept(step.rows, into, pairedId)
        };
    }

    // Held.js's steps made again put back into `steps`, the array each
    // caller holds, and a step Held.js says to leave, one still offered
    // that now offers nothing, left where Held.leaveTo says: back to the
    // step above it in one step out, as Joel's - would leave it, never past
    // a dialog's own collection (canGoUp).
    // Says, as Held.answer has it, "made" when every step was made again,
    // for the caller to show; "left"
    // when steps were left, which shows itself, so the caller puts nothing
    // back; and "kept" when a step couldn't be made again, so the caller
    // changes nothing. `source` is what changed, for the journal.
    function heldAgain(steps, made, source) {
        const outermost = steps[0]?.row.from?.collection?.outermost === true;
        const leaving = Held.leaveTo(made, { outermost });
        leaving.steps.forEach((step, at) => {
            steps[at] = step;
        });
        const answered = Held.answer(made);
        if (answered !== "left")
            return answered;
        const forgetting = Held.forgets(made, leaving, held, steps);
        // Left by itself, it's no place Joel stepped to, so it goes on
        // neither the way back nor as the place used last, even where the
        // row it's left from was renamed as it was remade; and every place
        // through it, and where it lands, goes from every history, as
        // Held.forgets and Held.afterLeave say, even where the leave throws
        // partway. Both are read first, as onHeldChanged moves lastPlace.
        const last = lastPlace;
        const from = steps[leaving.keep];
        jumping = true;
        const before = steps.length;
        // Guessed until the landing is known to be on its row, so a leave
        // that throws partway, its rows unsearched and the selection where
        // it stood, holds Return until another key (Held.whileLeaving).
        const standing = guessed;
        guessed = Held.whileLeaving(prompt.keysTaken, open, standing);
        // A leave made by the refresh of Joel's last key's act, alone, is
        // one he watched, so it guesses nothing new (Held.keyed).
        // refreshed records an act for a source's change to a place on
        // screen heard within keyedWithin of the work of the key the clock
        // is timed from, that key not a move (Pacing.keyed). A key that
        // acted on nothing leaves the clock at the key before, as the
        // prompt reads it; KeyActs.acts keeps the whole list, among them
        // a letter typed into the find, a caret move or an
        // edit, a count or a sequence begun, and a key that only says a
        // word. So such an act stays his across one, and only a key that
        // acted ends it. A change heard past keyedWithin or after a move,
        // or an answer heard so, joins the act, and an act whose source
        // was already waiting on a refresh is recorded joined, either way
        // no longer his alone (Held.changeDoes). A change heard within
        // keyedWithin of an acting key is his whoever made it, a share's
        // too: the leave off its row goes unheld. An answer heard so
        // records nothing and leaves his acts as they stood, so its leave
        // goes unheld only where his key's act of that source is on record.
        // An answer records an act only through a hold it agrees to
        // (heldAgreed), whose refresh is heard as a change is; past
        // keyedWithin, a daemon's, as Release It's may be, holds one Return
        // should it land off its row.
        const act = Held.actOf(keyedActs, source, keyHeardAt);
        const byKey = Held.keyed(keyedActs, source, keyHeardAt);
        try {
            held = steps;
            back(false, held.length - leaving.keep);
        } finally {
            jumping = false;
            forgetLeft(forgetting, last);
        }
        if (held.length < before) {
            // Its row may be gone from what's shown, as an ask a share
            // hides, so the selection stands on another row (leftAt), one
            // Joel never chose: a Return pressed next, meant for the step
            // that left, waits rather than run it. The selection is read
            // by key, as here() records a step's.
            guessed = Held.landedAfter(standing, from, selected ? steadyId(selected) : "",
                { keys: prompt.keysTaken, open, depth: held.length, byKey });
            // Said in the journal, so a step that closes under Joel by
            // itself can be told from one his key left: what changed,
            // from how deep to how deep, never the row's name, which a
            // source served; whose act it was, or why it was no longer
            // his key's alone (Held.actOf); and whether a Return next now
            // holds (Held.leaveSaid).
            console.info(`launcher: left ${before - held.length} of ${before} steps to `
                + `${held.length} by itself, as what ${source?.settings.name ?? "a place"} `
                + `offered there offers nothing now, ${Held.leaveSaid(act, guessed)}`);
        } else {
            guessed = Held.landedAfter(standing, from, null,
                { keys: prompt.keysTaken, open, depth: held.length, byKey });
        }
        return "left";
    }

    // Each history made to forget what `forgetting` (Held.forgets's answer)
    // says, as Held.afterLeave does, from the place used last as it was
    // before the leave, `last`. Places are told apart by their rows' keys,
    // Held.placeOf, so one recorded under a name a refresh changed since
    // goes too.
    function forgetLeft(forgetting, last) {
        const after = Held.afterLeave(
            { jumps: jumpsBack, ahead: jumpsAhead, tags: tagsBack, last },
            forgetting, Held.placeOf);
        jumpsBack = after.jumps;
        jumpsAhead = after.ahead;
        tagsBack = after.tags;
        lastPlace = after.last;
    }

    // Each step from `from` on made again from the rows the one above it
    // offers now (`above`, or that step's own rows), as enter made it:
    // a thing at the top, a collection's things or a nested row's, asked
    // for their verbs and then their parts, anything else for its targets.
    // A step entered from what was typed is made again from its own row,
    // since what was typed found it, not the rows above, as a place the
    // picker holds at home is found from any folder. Answers as
    // heldAgain does, with one of Held.answer's three answers.
    function remade(steps, from, above, source) {
        const rows = above ?? (from > 0 && from <= steps.length ? steps[from - 1].rows : []);
        return heldAgain(steps, Held.remade(steps, from, rows, heldWays()), source);
    }

    // What's shown searched again under what's held now, `count` steps,
    // and kept in place: the rows in the order they're shown, the
    // selection on its row and the list where it was scrolled.
    // The search is told it's only saying what's there now (steadying), so
    // it keeps the rows in their order itself and leaves the selection and
    // the list alone, rather than starting them afresh to be put back: the
    // rows are made once a refresh, not twice.
    // A source's search found more once asked, as People's does when the
    // people daemon answers, and only then, never on its other changes:
    // what's typed is searched again, ranked as the key's own search when
    // the answer came fresh, so soon that its first frame hardly showed
    // without it, and otherwise in place, holding still what's shown,
    // unless what's shown only stood for the answer (standsForItsAnswer).
    // A key held for this source's answer (awaits) is searched once every
    // source it waits on has answered; one that answers after its key was
    // searched without it says so in the journal, with how late, whether
    // or not another key is held by then (Awaited.answerTakes says why).
    function foundMore(fresh, source) {
        const took = Awaited.answerTakes(answersAwaited, answersLate, source);
        lateTold(took.late, source);
        answersLate = took.lateLeft;
        if (heldWaitsOn(took.waiting))
            return;
        if (!open || asking || typed.trim() === "")
            return;
        lateAnswers.found(fresh, typed);
    }

    // What a source's answer, or its daemon's going, leaves a held key
    // waiting on (answerTakes' and leftTakes' `waiting`, null where it
    // changes nothing): the key is listed once it waits on none. Says
    // whether a key was held. One place for both, where each had a copy, so
    // the two can't come apart (a council, 2026-12-09). What it does is
    // Awaited.heldTakes', where cases hold it; here only what that says is
    // done.
    function heldWaitsOn(waiting) {
        const takes = Awaited.heldTakes(answersAwaited, waiting);
        if (takes.sources !== null)
            answersAwaited.sources = takes.sources;
        if (takes.lists)
            searchAwaited();
        return takes.held;
    }

    // An answer come late to a key listed without it (answerTakes' `late`,
    // or null), said in the journal and counted in the reports.
    function lateTold(late, source) {
        if (late === null)
            return;
        const place = source.settings?.name ?? "";
        console.info(`launcher: ${Presented.answeredLateSaid(place, late.text, {
            late: Date.now() - late.began, waited: answersWaitedFor, whole: Options.reports })}`);
        Report.say(`answered late ${place}`);
    }

    // A source's answer came and was dropped, its words typed over or typed
    // back from (Provider's answerDropped): nothing is searched again, but
    // a key listed without that source's answer waits on it no longer and
    // says how late it came, as one taken does. Unsaid, the mark stood till
    // that source next answered anything, which was then said late by all
    // the seconds since: a letter typed with a daemon slow, then Backspace,
    // left one in a group of Emoji, in Quests and in the notices, and the
    // next letter's answer, come on time, was journalled as late by however
    // long Joel had paused (councils, 2026-12-08). One that never came, its
    // daemon gone or refusing it (`came` false), leaves that key's ask
    // unanswered, said so. A key held is left be either way, its own ask
    // still out and that ask's ending its to hear. Which of the two does
    // what is Awaited.droppedTakes', where cases hold it.
    function answerDropped(source, came) {
        const took = Awaited.droppedTakes(answersLate, source, came);
        lateTold(took.late, source);
        leftTold(took.left, source);
        answersLate = took.lateLeft;
    }

    // An ask left unanswered after its key was listed without its answer
    // (droppedTakes' or leftTakes' `left`, or null), said in the journal
    // and counted in the reports, as how long after the key it ended.
    function leftTold(left, source) {
        if (left === null)
            return;
        const place = source.settings?.name ?? "";
        console.info(`launcher: ${Presented.leftUnansweredSaid(place, left.text, {
            after: Date.now() - left.began, whole: Options.reports })}`);
        Report.say(`left unanswered ${place}`);
    }

    // A source's daemon went, or wouldn't answer, with the ask for what's
    // typed still awaited (Provider's leftUnanswered): no answer is on its
    // way, so a key held for that source waits on it no longer, listed once
    // it waits on none, and a key listed without it is late for nothing.
    // The journal says the ask was left, never that an answer came late.
    // Unsaid, a search's ask ended in silence: a key held ran out its bound
    // and was marked late, or one marked stayed so, till that source next
    // answered anything, which was then called late by all the time since;
    // and inside a row the daemon's going was itself journalled as an
    // answer come late (councils, 2026-12-08). What it does to each key is
    // Awaited.leftTakes', where cases hold it.
    function leftUnanswered(source) {
        const took = Awaited.leftTakes(answersAwaited, answersLate, source);
        leftTold(took.left, source);
        answersLate = took.lateLeft;
        heldWaitsOn(took.waiting);
    }

    // What sources found after a key's search is taken in once, all
    // together (launcher/Gathering.qml says why). Not named gathered, which
    // is the search's own list of rows gathered from collections.
    Gathering {
        id: lateAnswers
        onTakeIn: (fresh, text) => root.moreFoundNow(fresh, text)
    }
    function moreFoundNow(fresh, text) {
        if (text !== typed || !open || asking || typed.trim() === "")
            return;
        // Taken in after a key was held, it's for the words before that
        // key's, which the key's own listing leaves behind.
        if (!Awaited.listsAgain(answersAwaited))
            return;
        // Rows held still take what was found in their order, waiting.
        if (fresh && !holdingRows)
            search(typed);
        else
            reshow(held.length, !holdingRows && standsForItsAnswer() ? "afresh" : false);
    }
    // Whether the place held lists, while its answer is asked, only what
    // stands for it (Provider's standsForItsAnswer). Its answer come late
    // is then listed in the place's own order, the selection on the first
    // row unless Joel moved it to one that still stands: kept in place,
    // what stood for it stayed above it, gone, with the cursor on it.
    // The place is the deepest step held that has a source, since a row
    // of its own stepped into, as a group of Emoji is, has none and is
    // searched by that source all the same (SearchStands.js's placeTurns):
    // asked of the last step alone, a late answer inside a group came in
    // under what stood for it, each still listed as found, since the
    // group offers it, so gr led with Goblin (2026-12-08).
    function standsForItsAnswer() {
        return sourceHeld()?.standsForItsAnswer === true;
    }
    // The source of the place held: the deepest step's that has one, or
    // null at home.
    function sourceHeld() {
        return Awaited.deepestSource(held);
    }

    // Given `ordered`, a place's rows take its own order rather than the
    // order they were shown in, as a place still being made does
    // (placesRead); the selection stays on its row either way. Given it
    // as "afresh", a place caught up with as it opened (Steady.making)
    // or one whose late answer takes the place of what stood for it,
    // a selection on the first row, or one whose row went, is on the first.
    function reshow(count, ordered) {
        // Not under a held key, whose own listing says it all afresh within
        // its bound (Awaited.listsAgain says what listing again then cost).
        if (!Awaited.listsAgain(answersAwaited))
            return;
        const was = current >= 0 && selected ? pairedId(selected) : "";
        const at = current;
        // Rows alike in it above the selection, so it stays on the second of
        // two alike rather than going up to the first (Steady.selection).
        const nth = was === "" ? 0 : Steady.alikeAbove(matches, at, pairedId);
        // A provider that throws mid-search mustn't leave every later search
        // keeping its rows as a refresh does.
        steadying = true;
        ordering = ordered === true || ordered === "afresh";
        list.afresh = false;
        try {
            search(typed);
        } finally {
            steadying = false;
            ordering = false;
        }
        // What's typed asked something whole, out at the top, now it can.
        if (held.length !== count)
            return;
        const lowest = (answer && !parted(answer)) || lineHeads ? -1 : 0;
        const now = at === -1 && (answer || lineHeads) ? -1 : Steady.selection(matches, {
            row: was,
            at: at,
            lowest: lowest,
            nth: nth,
            first: ordered === "afresh"
        }, pairedId);
        // The list stays where it stands: Qt keeps the rows in view still as
        // rows above them come or go. Put back to where it had been scrolled,
        // it was put to a place the rows had left, above the first once rows
        // above it went (Joel, 2026-11-08).
        if (current !== now)
            current = now;
        // Rows listed afresh stand from the list's start, so the selection
        // is put back in view wherever it stands, at once: left there, a row
        // kept in its place sat below the card unseen.
        if (list.afresh && current >= 0)
            list.positionViewAtIndex(current, ListView.Contain);
        else
            root.showMoved(at);
    }

    // Whether the search under way only says again what's there, as a
    // refresh does (reshow).
    property bool steadying: false
    // Whether a place said again takes its own order (reshow).
    property bool ordering: false

    // What a row is, to hold it in place as it changes: what it says it
    // is, or for a part with no key, as an answer's figures have none, its
    // name, so the Cores stay the Cores as their loads move.
    function steadyId(row) {
        return Rank.identity(row) || `named:${row.name ?? ""}`;
    }

    // What a row is to the row it stands in for as the rows change, and
    // only there: Steady's pairing, the selection held and the rows kept
    // drawn. A row taking the place a dimmed one held while it was asked
    // for says so with `steadyAs`, the one it takes over from, as Search
    // Slack's first message takes its stand-in's light. Everything else,
    // a trail, a spot or what follows a row, knows it by what it is, so
    // that message is the one For You lists.
    function pairedId(row) {
        return row.steadyAs ?? steadyId(row);
    }

    // Whether a row offered now is the one held: by its key, or else by
    // what it says it is, or a part with neither by its name.
    function sameRow(row, was) {
        if ((was.key ?? "") !== "")
            return row.key === was.key;
        return (was.is ?? "") !== "" ? row.is === was.is : row.name === was.name;
    }

    // Whether a category holds something of a source's, by the provider
    // each thing it holds comes from, so its members are made again only
    // when one of theirs changed.
    // A place holds a source's row by its word's provider, by the source's
    // own name, or as one of its things: Desktop's Do Not Disturb is the
    // session's, and no word says so, so its act never showed while
    // Desktop was held (2026-11-07).
    function holdsFrom(category, source) {
        const name = source.settings.name;
        return holdings(category).some(id => (Words.of(id).provider ?? id) === name
            || source.things.some(own => own.key === id));
    }

    // The place beside the one held deepest, the next (1) or the one before
    // (-1), where that place says what's beside it (`beside`), as the file
    // picker's folders do; anywhere else ]b and [b do nothing.
    function beside(by) {
        held[held.length - 1]?.row?.beside?.(by);
    }

    // Whether - has a place to go up to: anywhere but home, and but a
    // collection with nothing above it, as a dialog's (`outermost`), which
    // - would leave for a home it never showed, its ask still waiting.
    readonly property bool canGoUp: held.length > 1
        || (held.length === 1 && held[0].row.from?.collection?.outermost !== true)

    // Whether a step out is under way (back), as held, what's typed, the
    // mode and the rows change in turn: the foot's keys and facts are
    // fitted once, where it lands, rather than for each. A step out of
    // Windows fitted the keys three times, and the status line laid out
    // its keys about seven, most of it as held changed, before any row
    // was found (the keys lab's profile, 2026-11-18).
    property bool steppingOut: false
    // How many times the last step out fitted the foot's keys and its
    // facts, for the check that it's once.
    property var stepFits: null
    // What the last step out timed as its own made while it was held
    // (stepBack), for the check that its line says its rows.
    property var stepHolding: null

    // `pressedOut` when - asked for it, the one way out that's timed: a
    // daemon's answer, Escape out of an ask and :q go back too, and were
    // no key of Joel's or are timed as their own.
    // `depth`, how many steps it leaves at once, is for a step that closes
    // by itself, which leaves all it held in one step out (heldAgain).
    function back(pressedOut, depth) {
        if (held.length === 0)
            return;
        // A thing landed in from a search goes back to the search, past the
        // collection it was found in.
        const steps = depth > 0 ? Math.min(depth, held.length)
            : held[held.length - 1].through && held.length > 1 ? 2 : 1;
        traces.began("back", { from: held[held.length - 1].key ?? "", depth: held.length });
        // Timed to its frame as a step in is, named by the arrow and the
        // place left: Joel's - out of Agents and For You took 61 to 67 ms
        // to their frames, 40 to 48 of it its own work, with no line timing
        // the step (his journal, 2026-11-16 18:11:04 and 19:40:19). Words
        // asked for are never timed (Trials.qml), so nor is a step out of
        // an ask.
        const timed = pressedOut === true && !asking;
        const began = Date.now();
        const heard = KeyTimes.now();
        const pressed = KeyTimes.pressed();
        const collected = Heap.collected();
        const thread = threadNow();
        const leaving = held[held.length - 1].row;
        const left = held[held.length - steps];
        // The foot is fitted as the step out ends, before the step's parts
        // are stamped, so its one fitting is timed with them.
        const outer = steppingOut;
        const fits = Object.assign({}, footFitted);
        steppingOut = true;
        let stepped = null;
        try {
            stepped = stepBack(left, steps, timed, { began, heard, pressed, collected, thread,
                name: leaving.name, stepKey: leaving.key });
        } finally {
            steppingOut = outer;
            stepFits = { keys: footFitted.keys - fits.keys,
                facts: footFitted.facts - fits.facts };
            stepHolding = stepped?.holding ?? null;
        }
        if (stepped === null)
            return;
        searchParts = trials.stepped(searchParts, { began, made: began, pushed: stepped.pushed,
            opened: stepped.pushed, ended: Date.now(), making: {}, holding: stepped.holding });
        keyTimed(`\u2190 ${leaving.name}`, began, heard, pressed, collected, true, thread,
            leaving.key);
    }

    // back's step itself, from leaving `left`, `steps` back, to its rows
    // found and its row selected: when the step is timed as back's own,
    // with no words put back to search, when held was set and what holding
    // went on (Stepped.steppedHolding); otherwise null.
    function stepBack(left, steps, timed, key) {
        // A talk's words put away are kept at once, not a moment later.
        if (left.row.draft)
            drafts.flush();
        // Setting held wakes every source's wanting, and a source wanted
        // again makes its rows within it, so a timed step counts the rows
        // each made there: Joel's steps out of Now held 14 to 38 ms with
        // nothing saying where (2026-11-18). A step that can't be timed,
        // being untimed or as a place fills or the launcher opens, walks
        // none; setting held changes neither. One putting words back still
        // does and drops the count, since the field's key times it and its
        // words are read only once held is set. The first walk is timed
        // within the holding and its until held, the second after both.
        const stepTimed = timed && openAsked < 0 && !fillingPlace;
        const holdingFrom = stepTimed ? tallies() : null;
        const holdingBegan = Date.now();
        held = held.slice(0, -steps);
        const pushed = Date.now();
        const holding = stepTimed
            ? { untilHeld: holdingBegan - key.began, rows: madeAfter(holdingFrom) } : null;
        // A step back onto one whose line holds its words puts them back.
        const onto = held.length > 0 ? held[held.length - 1].row : null;
        const words = onto?.words?.() ?? left.typed;
        const wordsBack = words !== prompt.text;
        if (stepTimed && !wordsBack)
            searchParts = null;
        // Words put back in the field search as a key's do, so the key
        // the field times for them is this step, named and begun as one,
        // rather than the words alone and timed only from the field.
        stepOut = stepTimed && wordsBack
            ? { text: `\u2190 ${key.name}`, began: key.began, heard: key.heard,
                pressed: key.pressed, collected: key.collected, thread: key.thread,
                stepKey: key.stepKey } : null;
        backTo = left;
        list.steppedLast = null;
        list.steppedKept = null;
        let restarted = false;
        // Words put back are timed as the field's key, within restart,
        // whether or not the step is timed as back's own, so the foot is
        // fitted as they're searched, in that key's own time, rather than
        // after it was stamped.
        if (wordsBack)
            steppingOut = false;
        try {
            restart(words);
            restarted = true;
        } finally {
            stepOut = null;
            backTo = null;
            // A search that failed leaves reselect unrun, and its
            // selection unshown while backTo was set (onCurrentChanged).
            if (!restarted && current >= 0)
                list.reveal(current);
        }
        placeCaret(onto);
        reselect(left);
        return stepTimed && !wordsBack ? { pushed, holding } : null;
    }

    // A step whose line holds its words, as a save's name, says where the
    // caret starts in them: before a name's extension, so typing renames
    // it (VKCF3Z's vi-paradigm spec, The File Picker).
    function placeCaret(row) {
        if (typeof row?.words === "function")
            prompt.caretTo(row.caretIn?.(prompt.text) ?? prompt.text.length);
    }

    // Whether the step held holds its words in the line rather than a
    // find: then normal edits them, and its rows aren't narrowed by them.
    // ZZ: the place stood in writes what it has to write, by its own :x, as
    // a save dialog saves; with none, the launcher closes.
    function xit() {
        const own = held.length > 0 ? held[held.length - 1].row.commands?.() ?? [] : [];
        const writes = own.find(one => one.command === "xit");
        if (!writes) {
            open = false;
            return;
        }
        writes.run({ name: "xit", bang: false, arg: "", things: [], count: 0 });
    }

    // How the place stood in says it stands, in the mode word's room in
    // normal, as the file picker's "2 gathered": read again as its rows
    // are, since a place says it changed by asking for them again.
    readonly property string placeSays: {
        void matches;
        return held.length > 0 ? held[held.length - 1].row.standing?.() ?? "" : "";
    }

    readonly property bool holdsWords: held.length > 0
        && typeof held[held.length - 1].row.words === "function"

    // Searches afresh for what the field is set to, since what was found
    // before belongs to another step.
    function restart(text) {
        steadying = false;
        typed = "";
        candidates = [];
        if (prompt.text === text)
            search(text);
        else
            prompt.text = text;
        // Whoever set it reads what it finds next.
        searchNow();
    }

    property string typed: ""
    property var matches: []
    // Where the rows' headings stand, which name the rows under them and
    // are never a row (Headings.js): none, for nearly every list.
    readonly property var headingsAt: Headings.placesOf(matches)
    // Whether the list's view rests whole, on a row's top and drawing only
    // the rows wholly in it: one with headings, or a place's own with a gap
    // (Headings.restsWhole); a find's rests as it always has, spaces alone
    // being none. Unlike unheaded, which takes spaces for a find.
    readonly property bool restsWhole: Headings.restsWhole(matches, typed)
    // Where the selection was, which it leaves a heading the way it went
    // from.
    property int currentWas: 0
    // How many more a held place's daemon found for what's typed than it
    // listed, as the notices list 60 of the 971 Joel's "s" finds
    // (modules/notices' search.rs), so the field says so rather than
    // "60 found".
    property int foundPast: 0
    property int current: 0
    // The rows waiting for the launcher to be gone, in the order asked,
    // each with the act as its walk named it where it was asked from
    // outside (walkedRun's `asked`), null where it's his own Return's.
    // Kept as one row, a selection's Return ran only the last of several
    // that wait so, its foot saying each had opened (#9481's round).
    property var pending: []
    // How many acts asked from outside ran so (ranWalkedLater), for the
    // launcher's showing, so a check sees one run as walked.
    property int laterWalked: 0

    // The words typed, and every choice they found before the finest were
    // kept: a longer query can only find fewer, so it searches these.
    property var words: []
    // The words the rows drawn are washed by: what's typed, once the rows
    // it no longer finds are let go (list.keep), so none is washed on its
    // way out. Read from the words themselves, every row drawn washed
    // itself again as they changed, before the search said which stay:
    // 615 names marked again in 40 of home's keys (2026-11-11).
    property var washedBy: []
    property var candidates: []
    // Which joining of the choices the candidates were taken from: a
    // search said again in place looks through them all once they were
    // joined again since, so a thing that came after the words were
    // typed is found, and comes in at the end (Steady.js).
    property int candidatesJoined: 0

    // Whether what's typed at the top finds one of a source's things, by
    // its name or its words, as the search does. Asked only as a source
    // refreshes, never on a key, so typing keeps within its budget.
    function reaches(source) {
        const need = Fuzzy.letters(words);
        const finds = item => (item.mask & need) === need
            && Fuzzy.match(item, words, false).score >= 0;
        return source.things.some(thing => {
            const choice = keyed[thing.key];
            return !!choice && (finds(choice.prepared)
                || !!choice.keywords && finds(choice.keywords));
        });
    }

    // What Joel was typing to whom, kept past the shell (Drafts.qml), so
    // Agents can let go of what a talk delivered.
    readonly property alias drafts: talkDrafts
    Drafts {
        id: talkDrafts
    }

    // Super+S's line, said to whoever the focused window's session is, from over it. Whether
    // it's up, for the arrival line, which stands in the same place (NoticeLine.qml).
    readonly property bool talking: talkLine.up
    TalkLine {
        id: talkLine
        launcher: root
    }

    // What was picked for what was typed, which the ranking leans on.
    Picks {
        id: picks
        learns: Providers.learning.enable
        halfLife: Providers.learning.halfLife
        remember: Providers.learning.remember
    }

    // What each opening took, to tell the homes Joel tries apart.
    Trials {
        id: trials
    }

    Traces {
        id: traces
    }

    // The list has settled: the spans waiting on it end, with how it's laid.
    function settledNow() {
        traces.settled(laidNow());
    }

    // Where the list lays its rows now, for the spans waiting on it to
    // settle: its first row's place below its top (0 at rest, less once
    // scrolled, null when not drawn), where it's scrolled to and how tall
    // what it holds is.
    function laidNow() {
        const first = list.itemAtIndex(0);
        return { firstAt: first ? Math.round(first.y - list.contentY) : null,
            contentY: Math.round(list.contentY), contentHeight: Math.round(list.contentHeight),
            rows: matches.length, depth: held.length };
    }

    // Every choice the words find (Fuzzy.js says how), in Rank.js's order:
    // what's latched for what's typed, then by tier, then what was picked
    // for it, what's picked most and the better match. One found only with
    // its keywords, beside its name or alone, is in the last tier, but for a
    // collection's own words, which are what it's called.
    // Rows gone since they were shown leave every step once a key searches
    // afresh, so a refresh after it doesn't keep them on as gone again. A
    // row its source draws dimmed stays where it stands: stepping into
    // someone searches afresh, and Write in Slack's dimmed row, there until
    // Slack answers, would otherwise leave and come back at the end.
    function forgetGone() {
        if (held.some(step => step.rows.some(row => row.went)))
            held = held.map(step => Object.assign({}, step, {
                rows: Steady.forgotten(step.rows)
            }));
    }

    // One choice as the words typed find it at the top, by its name or else
    // by its other words, with its score, grade and tier for Rank.order;
    // `keptForMore` for one kept for a letter more, and null for one they don't
    // find. The search's own rule, which `launcher find` reads too
    // (foundToTerminal), so a terminal is told what typing finds and never
    // what a rule of its own would.
    // What's been opened lately is the opening's (`lately`) unless it's
    // given, as a find made with the launcher shut gives it.
    readonly property string keptForMore: "kept for more"
    function choiceFound(choice, words, need, letters, opened) {
        // A part whose whole is all that's named is found in it, and kept
        // for a word past the whole's name.
        if (choice.of && partHidden(choice, words))
            return keptForMore;
        const byName = (choice.prepared.mask & need) === need
            ? Fuzzy.match(choice.prepared, words, false) : { score: -1 };
        if (byName.score >= 0)
            return {
                item: choice.prepared,
                score: byName.score * choice.weight,
                grade: byName.grade,
                tier: Rank.rowTier(choice, letters, opened ?? lately),
                choice: choice
            };
        if (!choice.keywords || (choice.keywords.mask & need) !== need)
            return null;
        const byWord = Fuzzy.match(choice.keywords, words, false);
        if (byWord.score < 0)
            return null;
        // A collection's own words are found by their start from three
        // letters, and below that only whole, so "pi" is pi's sessions and
        // not the Clipboard's pictures.
        if (choice.named && Fuzzy.plainly(letters).length < 3
                && !Rank.says(choice.keywords.text ?? "", letters))
            return keptForMore;
        return {
            item: choice.prepared,
            score: byWord.score * choice.weight / (choice.named ? 1 : 4),
            grade: byWord.grade,
            tier: choice.named ? 1
                : Rank.wordTier(choice.keywords.text ?? "", letters, oldNames(choice)),
            choice: choice,
            byWord: true
        };
    }

    // What was found, in Rank.js's order for what's typed: what's been
    // picked for it (`learned`), who's there to count, the collections'
    // matches among them (`here`), the key latched for it (`latched`) and
    // the rows in order (`ordered`). The search's own, as choiceFound is, and
    // as it, counted by the opening's picks (`often`) unless they're given.
    function orderedOf(found, gathered, letters, counted) {
        const learned = picks.weights(letters);
        const here = {};
        for (const f of found)
            here[f.choice.key] = Rank.leastOf(f.choice);
        for (const row of gathered)
            for (const member of row.verbs())
                here[member.key] = Rank.leastOf(member);
        const latched = picks.latched(letters, Rank.foundNow(here),
            Joined.rowsNamed(namedAs, Rank.plainly(letters)));
        const ordered = Rank.order(found, {
            latched: latched,
            picked: learned,
            often: counted ?? often
        });
        return { learned, here, latched, ordered };
    }

    function search(letters) {
        const searchBegan = Date.now();
        lateAnswers.drop();
        // Only what's typed is a search of its own; a list said again in
        // place is a refresh. Its letters are counted, never kept.
        if (!steadying) {
            searched += 1;
            forgetGone();
            traces.began("search", { letters: letters.length, depth: held.length });
        }
        // What the search spent before it searched, by what it set, since
        // each wakes what reads it there and then: Joel's first letters
        // spent 15 and 19 ms there, later ones 6 to 9 (2026-11-11).
        const countedAt = Date.now();
        const narrowing = typed !== "" && letters.startsWith(typed);
        // Inside a step, the row selected as what's typed is taken away,
        // to stay on.
        const cleared = letters === "" && typed !== "" && held.length > 0 && selected
            ? steadyId(selected) : "";
        // The key that starts or ends typing wakes the sources that want rows
        // only while something's typed, and they make them there and then, so
        // only that key counts what each made: Joel's first letter spent 13 ms
        // setting typed where later ones spent 1 (2026-11-11).
        const talliedBefore = (typed === "") !== (letters === "") ? tallies() : null;
        typed = letters;
        const typedOn = Date.now();
        const madeTyping = talliedBefore ? madeAfter(talliedBefore) : null;
        if (acted && (letters !== acted.typed || held.length !== acted.depth))
            acted = null;
        words = Fuzzy.words(letters);
        foundPast = 0;
        const wordedAt = Date.now();
        // A step whose line holds its words is told each change to them.
        if (holdsWords)
            held[held.length - 1].row.worded?.(letters);
        if (asking) {
            matches = [];
            answer = null;
            current = 0;
            return;
        }
        // A category's word and a space step into it, unless a name goes on
        // from that word, as Power off does from Power: then it's searched
        // for here, and nothing moves under what's being typed.
        const chipped = held.length === 0 ? /^(\S+) $/.exec(letters) : null;
        const named = chipped && !choices.some(row => !row.category
            && String(row.name ?? "").toLowerCase().startsWith(letters))
            ? categoryFor(chipped[1]) : null;
        if (named) {
            // The key that typed the space is timed as the step it took,
            // its line saying the places it made beside the search that
            // drew them, and the field it empties not at all (searchedNow).
            // Named once the step is done, since a search under it starts
            // by clearing the name.
            const began = Date.now();
            searchParts = null;
            let at = { made: began, pushed: began };
            listedAsStep(() => {
                at = intoCategory(named, chipped[1]);
            });
            searchParts = trials.stepped(searchParts, { began, made: at.made,
                pushed: at.pushed, opened: at.pushed, ended: Date.now() });
            steppedByKey = named.name;
            steppedByKeyInto = String(held[held.length - 1]?.row?.key ?? "");
            return;
        }
        const whole = category !== null ? askedWhole(letters) : "";
        if (whole !== "") {
            held = [];
            restart(whole);
            return;
        }
        if (category !== null) {
            // What's typed searches only inside it, its answers first. Said
            // as the top level's search is, before it, finding its rows and
            // showing them, so a step into a category says where its time
            // went: Machine's and Desktop's said it all as rows (2026-11-11).
            const searchedAt = Date.now();
            gathered = [];
            root.found = words.length === 0 ? offered.slice() : inCategory(letters);
            const foundAt = Date.now();
            compose(!steadying);
            if (steadying)
                return;
            if (backRow() < 0)
                list.positionViewAtBeginning();
            searchParts = { before: searchedAt - searchBegan, lists: foundAt - searchedAt,
                rows: 0, answers: Date.now() - foundAt, each: {}, within: null,
                composing: composeParts, beforeParts: { counting: countedAt - searchBegan,
                    typed: typedOn - countedAt, made: madeTyping, words: wordedAt - typedOn,
                    readying: searchedAt - wordedAt } };
            return;
        }
        if (held.length > 0) {
            const from = held[held.length - 1].row.from;
            // A collection searches itself, all of it until something's
            // typed, and then its parts: Agents its agents, then their
            // tasks, helpers and spend. A collection whose vocabulary says
            // its parts lead ("lead": "parts") lists them first, so the
            // Keyboard's keyboards aren't below a hundred keys; it's said,
            // not counted, so no list changes order as it grows. A part
            // named leads what's found.
            let found = [];
            if (from && words.length === 0)
                found = listedWhole(from);
            else if (from) {
                const searched = from.search(letters);
                found = within(partsOf(from), letters)
                        .concat(learnedFirst(searched.rows, letters));
                foundPast = Math.max(0, (searched.found ?? 0) - searched.rows.length);
            }
            // A step's rows, all of them in their order until something's
            // typed, then those it finds, best first, and with them the
            // choices of a part that offers them (a display's Scale), so
            // what's typed reaches them without a step in: "scale 150".
            // Found by name or by what it holds, in the top level's tiers.
            // A step that makes rows of what's typed (`typed`), as Move the
            // Meeting makes a time, lists them first. One that finds what's
            // typed past the rows it shows (`finds`), as Capture's Recent
            // finds among everything taken, lists what it finds instead.
            else if (words.length === 0 && !holdsWords)
                found = offered.slice();
            else if (held[held.length - 1].row.finds)
                found = held[held.length - 1].row.finds(letters);
            else
                found = (held[held.length - 1].row.typed?.(letters) ?? [])
                    .concat(within(offered.reduce((all, row) => all.concat([row],
                        row.offers && row.verbs ? row.verbs() : []), []), letters,
                        picks.weights(Rank.stepped(held[held.length - 1].row.key ?? "",
                            letters))));
            found = found.concat(stillActed(found));
            answer = null;
            lined = holdsWords ? held[held.length - 1].row.line?.() ?? null : null;
            // Searched again only to say what's there now, it keeps the
            // order it's shown in, and the selection where it is (reshow).
            if (steadying) {
                matches = unheaded(live(ordering ? found : steadied(found)));
                if (current === -1 && !lined)
                    current = 0;
                return;
            }
            const foundAt = Date.now();
            const lived = live(found);
            const livedAt = Date.now();
            // Its showing's parts, as the top level's (compose), but for its
            // liveness, which a step's placing holds.
            const listingAt = KeyTimes.now();
            list.keptLast = null;
            keysWeighing = 0;
            drawerJoining = 0;
            readingBegun();
            const listedRows = listedAs(lived);
            const puttingAt = KeyTimes.now();
            matches = listedRows;
            const selectingAt = KeyTimes.now();
            const drawerPutting = drawerJoining;
            // What's typed taken away whole leaves the selection on the row
            // it was on, now among them all.
            const kept = cleared ? matches.findIndex(row => steadyId(row) === cleared) : -1;
            current = Math.max(lined ? -1 : 0, kept);
            if (kept >= 0)
                list.positionViewAtIndex(kept, ListView.Contain);
            else if (backRow() < 0)
                list.positionViewAtBeginning();
            // Said as the top level's are: finding the place's rows, then
            // showing them, with how many were new to the list and how long
            // laying them out took, so a letter or a step inside says where
            // its time went. Without the laying, Capture's step said only
            // "showing 138" (Joel, 2026-11-11).
            searchParts = { before: 0, lists: foundAt - searchBegan, rows: 0,
                answers: Date.now() - foundAt, each: {}, within: null,
                composing: { asking: 0, placing: livedAt - foundAt,
                    showing: Date.now() - livedAt, kept: RowsKept.keptWhole(list.keptLast),
                    weighing: keysWeighing, reading: readingSpent(),
                    laying: list.keptLast?.layingFine,
                    listing: puttingAt - listingAt, putting: selectingAt - puttingAt,
                    selecting: KeyTimes.now() - selectingAt,
                    drawer: { putting: drawerPutting,
                        selecting: drawerJoining - drawerPutting } } };
            return;
        }
        // What the search spends its time on, said with a key that's slow
        // (Trials.qml): every collection searched, every row matched, then
        // the answers and the list made of them.
        const began = Date.now();
        gathered = gathering(letters);
        const listed = Date.now();
        latch = "";
        foundHere = {};
        // What the rows' time went on, for a first letter that's slow
        // (Joel's own openings put 215 to 271 ms there): matching every
        // choice, ordering what was found, or making the rows shown.
        let costs = null;
        if (words.length === 0) {
            candidates = [];
            root.found = home();
        } else {
            const need = Fuzzy.letters(words);
            const found = [];
            // What the next letter narrows from: everything found, and a
            // collection held back only for being too short yet.
            const early = [];
            // Said again in place, what was found is each row as it is now,
            // or, the choices joined again since it was found, every choice,
            // so what came since is found too.
            const widened = steadying && candidatesJoined !== choicesJoined;
            const looked = !narrowing || widened ? choices : !steadying ? candidates
                : candidates.map(choice => onOffer(choice.key)).filter(choice => !!choice);
            for (const choice of looked) {
                const as = choiceFound(choice, words, need, letters);
                if (as === keptForMore)
                    early.push(choice);
                else if (as !== null)
                    found.push(as);
            }
            candidates = found.map(f => f.choice).concat(early);
            if (looked === choices)
                candidatesJoined = choicesJoined;
            const matchedAll = Date.now();
            const { learned, here, latched, ordered } = orderedOf(found, gathered, letters);
            foundHere = here;
            latch = latched;
            const orderedAll = Date.now();
            // Made a kind at a time, so a slow key's line says whose rows
            // its making spent on; an answer's rows say no kind. Each
            // choice's getters are copied unread (Member.js's copied), so
            // what a row holds is read only for the rows drawn, and one
            // found alike by the last search is the row it made.
            const madeBefore = root.madeLast;
            const madeNow = Object.create(null);
            const making = Member.madeByKind(ordered, f => f.choice.what || "answer", f => {
                const again = Member.copiedAgain(madeBefore[f.choice.key], f.choice, {
                    byWord: f.byWord === true,
                    times: (learned[f.choice.key] ?? { times: 0 }).times,
                    grade: f.grade,
                    tier: f.tier,
                    kept: !!learned[f.choice.key]
                });
                madeNow[f.choice.key] = again;
                return again.made;
            }, () => Date.now());
            root.madeLast = madeNow;
            const made = making.made;
            const madeAll = Date.now();
            const spots = spotted(letters);
            root.found = made.concat(spots, meantBelow(letters, made.concat(spots, gathered)));
            costs = { matching: matchedAll - listed, ordering: orderedAll - matchedAll,
                making: madeAll - orderedAll, madeBy: making.took,
                spots: Date.now() - madeAll, looked: looked.length,
                found: found.length };
        }
        const matched = Date.now();
        // Said again in place, as each refresh at home is, the selection
        // stays on its row and the list where it stands. Composed afresh,
        // each refresh put the selection on the first row, sent the list to
        // the top and put both back after,
        // a hundred times an opening: the highlight went its own way and
        // the list stopped short of its first row (Joel, 2026-11-08).
        compose(!steadying);
        if (!steadying && backRow() < 0)
            list.positionViewAtBeginning();
        searchParts = { before: began - searchBegan, lists: listed - began, rows: matched - listed,
            answers: Date.now() - matched, each: listsTook, within: costs,
            composing: composeParts, beforeParts: { counting: countedAt - searchBegan,
                typed: typedOn - countedAt, made: madeTyping, words: wordedAt - typedOn,
                readying: began - wordedAt } };
    }

    // What the last search of what's typed spent its time on, at the top
    // or inside a step, or null when the search said nothing of it.
    property var searchParts: null
    // What each collection took in the last search of them.
    property var listsTook: ({})

    // Times each key from its search to the first frame begun after it,
    // the one its new rows are in: the window says when a frame begins and
    // when it's been swapped onto the screen, and it's listened to only
    // while a key waits for one. A key waits as an act does
    // (launcher/Pacing.js's frameSwapped), so a swap of a frame already
    // under way when its handler ran isn't taken for it: a step from
    // normal, just after Escape, was credited with Escape's frame and said
    // 33 to 51 ms, where its own frame came 117 to 158 ms after the key
    // (keeps-pace under load, 2026-11-10). Each key keeps what it is, when
    // it began, its search and the frame's start (`begun`).
    property var keysDrawing: Pacing.unframed()

    // A key is heard when its handler began, read then on the clock its
    // press is stamped by, rather than worked back from the wall clock,
    // whose whole milliseconds could put it before the press it handles.
    // `pressed` is KeyTimes.pressed() read as the key was heard, since a key
    // searched later, with others typed at once, is timed after KeyTimes has
    // let its press go.
    // `collected` is the collector's time as the key was heard (Heap), so
    // its line says how much of the key was the collector's: Joel's
    // slowest keys waited on it, traced in the lab (2026-11-12), and his
    // own line says which.
    // `stepped` when it's a step in or out, which its line says as it
    // is presented, rather than typed words that look like one, or "own"
    // when it's a key the launcher names itself, an arrow or a vi move,
    // which its line says whole, since nobody wrote it.
    // `thread` is the shell thread's clocks as the key began (threadNow), so
    // its line says what of its searching the thread ran, waited for a CPU
    // and slept (launcher/Thread.js). `stepKey` is the key of the row a
    // step took, which its line says where it's the launcher's own place
    // or a program (Presented.timedShown).
    function keyTimed(typed, began, heard, pressed, collected, stepped, thread, stepKey) {
        keysDrawing = Pacing.refreshedActs(keysDrawing, [{ text: typed, began, collected,
            step: stepped === true ? typed : "", own: stepped === "own",
            stepKey: stepped === true ? String(stepKey ?? "") : "",
            searched: Date.now() - began, thread: Thread.spent(thread, threadNow()),
            parts: searchParts, moved: stepped === "own" ? moving.said : null, begun: null,
            rendered: null, pressed: pressed > 0 ? pressed : heard, stamped: pressed > 0,
            heard, done: KeyTimes.now() }]);
        keysPressed.push(pressed > 0 ? pressed : null);
        keysHeard.push(heard);
        // Its handler is done once it's searched or moved, all a key's own
        // work, which design.md holds within 4 ms.
        keysDone.push(KeyTimes.now());
    }

    // A frame begins, so it draws every key that waited, and each is told
    // when, on the monotonic clock.
    function keysFrameBegun() {
        const begun = KeyTimes.now();
        // The frame about to begin, as FramePresentation will number it.
        const frame = surface.FramePresentation.framesBegun + 1;
        // Whether the selection is drawn on its row in this frame, so a
        // check sees the bar and the lit row agree on a key's first frame
        // (Joel, 2026-11-13 23:38: the selection dragged behind its row).
        // A drawn row is measured where it's drawn, its foot as pickOn
        // reads it, so a fillAt gone wrong isn't measured against itself;
        // one Qt hasn't laid yet, which pickOn places as it's laid, only
        // against fillAt.
        const selected = root.current < 0 ? null : list.itemAtIndex(root.current);
        const foot = selected === null ? list.fillAt(root.current)
            : selected.y + selected.height - root.rowTall;
        const onRow = root.current < 0 || Math.abs(list.pickY - foot) < 0.5;
        // How many rows the frame lists, so a check sees what a key's own first frame drew,
        // where what's showing is made once a turn, at its end, and a list drawn for one frame
        // can go unsaid.
        const listed = list.count;
        for (const key of keysDrawing.waiting) {
            key.begun = begun;
            key.frame = frame;
            key.onRow = onRow;
            key.listed = listed;
            keysAwaited += 1;
            presentedAwait(key.pressed, (at, answered) =>
                keyPresented(key.pressed, at, key, answered));
        }
        keysDrawing = Pacing.frameBegun(keysDrawing);
    }

    // The frame those keys are in has been rendered and is being swapped
    // onto the screen, which a check times apart, since a software swap
    // in a test's machine took a median 30 ms a frame under load, where a
    // key took 58 to its frame (keeps-pace, 2026-11-10). The window says
    // so from the render thread, and it's heard here in order before the
    // swap is, so a busy thread can only make the swap seem shorter.
    function keysFrameRendered() {
        const rendered = KeyTimes.now();
        for (const key of keysDrawing.framing)
            key.rendered = rendered;
    }

    // A frame was swapped: the keys it drew are timed by the newest of
    // them, or by a stalled arrow before a newest too quick to be said
    // (keyDrawn's `told`).
    function keysFrameSwapped() {
        const swapped = Pacing.frameSwapped(keysDrawing);
        if (swapped.shown.length === 0)
            return;
        keysDrawing = swapped.acts;
        keyDrawn(swapped.shown);
    }

    // And the acts it drew, each timed to it (actsDrawn).
    function actsFrameSwapped() {
        const swapped = Pacing.frameSwapped(actsDrawing);
        if (swapped.shown.length === 0)
            return;
        actsDrawing = swapped.acts;
        actsDrawn(swapped.shown);
    }

    // A key's drawing said apart by the render thread's own times of its
    // frame (frame-presentation.patch's timesOf): from the frame's start to
    // the end of its sync, the GUI thread's time to the sync and the sync
    // itself (Awaited.syncSplit tells them apart for a held key); then its
    // render and swap; then how long the GUI thread, busy with other work,
    // took to hear the swap, which the frame never waited on. Its swap is
    // sent from the render thread and heard queued, so Joel's "meet" said
    // 77 ms drawing with 3 rows new, and "me" 51 with 11 (2026-11-11). A
    // frame rendered on this thread, as in a sandbox, may be heard swapped
    // before its swap is kept, and was heard as it swapped. None where the
    // frame had no sync or wasn't the one it was numbered.
    function frameSplit(key, shown) {
        const times = surface.FramePresentation.timesOf(key.frame ?? 0);
        if (!times.rendered || !times.synchronized)
            return null;
        const swapped = times.swapped || shown;
        const split = { syncing: Math.round(times.synchronized - key.begun),
            rendering: Math.round(swapped - times.synchronized),
            heard: Math.round(shown - swapped) };
        return split.syncing >= 0 && split.heard >= 0 ? split : null;
    }

    // What each key held past its bound waited behind, kept until its
    // frame is swapped, when the frames synced while it was held have
    // rendered, so its syncs are told apart by the render thread's times
    // (Awaited.behindSplit). Kept apart from its parts, which a felt key's
    // trial keeps. Kept past a close too, since a frame in flight can
    // still be swapped and say its key's line; the HELD_KEPT newest are
    // kept, each matched by its parts, so one never taken, as a search made
    // while asking, never splits a later key.
    property var heldBehind: []

    function keyDrawn(drawnKeys) {
        const drawn = Date.now();
        const shown = KeyTimes.now();
        const newest = drawnKeys[drawnKeys.length - 1];
        const held = Awaited.heldDrawn(heldBehind, newest.parts);
        heldBehind = held.kept;
        if (held.behind !== null)
            newest.parts.behindOn = Awaited.behindSplit(held.behind,
                Awaited.framesTimed(surface.FramePresentation.framesBegun,
                    frame => surface.FramePresentation.timesOf(frame)), answersWaitedFor);
        Report.say(`key framed ${newest.text}`);
        // Which parts of its move an arrow timed, as its key carried them to
        // its frame, and what the frame's line says of its keys' moves, each
        // said for a case to hold the launcher to timing each and to saying
        // a slow one (Arrowed.framed).
        const moved = Arrowed.framed(drawnKeys.map(key => key.moved),
            trials.felt(trials.fromPress(drawn, newest, feltFrom).took));
        if (moved.parts !== null)
            Report.say(`arrow moved ${moved.parts}`);
        if (moved.said !== "")
            Report.say(`arrow said${moved.said}`);
        // The key the frame's line is about: its newest, as ever, wherever
        // that key's line is written at all; else an arrow whose move took
        // long, where one did, since the repeat drawn behind a stall is
        // quick to its frame and the stall would go unsaid.
        const told = drawnKeys[moved.at];
        keyCollecting = Heap.collected() - told.collected;
        // Pressed into an idle collection, a key may have waited for one of
        // its slices before it was heard, which its share above doesn't count.
        for (const key of drawnKeys) {
            if (Collector.idleInto(idleCycle, key.pressed) >= 0)
                keysIntoIdle += 1;
        }
        // Timed from its press, where the compositor stamped one, as Joel
        // feels it: timed from its handler, a key heard 37 ms late behind an
        // opening's work drew within 8 ms of it and was never said (ZINAWZ,
        // 2026-11-27, #6934's arrow case). How late it was heard is said
        // apart; a key no press made, as through IPC, is timed from its
        // handler (Trials.qml's fromPress). When it was pressed is kept from
        // the opening's start, where usable is measured from, so a wait
        // before usable is charged to the opening alone.
        const felt = trials.fromPress(drawn, told, feltFrom);
        // Its time after its own work said apart, as a drawer's is: waiting
        // for the frame that drew it, then drawing it, so a key whose frame
        // came 80 ms after a 30 ms search says which held it (Joel's "ag",
        // 2026-11-11).
        trials.timed(told.searched, felt.took, told.parts, told.text,
            Object.assign({
                heardLate: felt.late,
                pressed: felt.pressed,
                waiting: Math.round(told.begun - told.done),
                drawing: Math.round(shown - told.begun),
                // What an arrow's move spent, where it took long (Arrowed.js).
                moved: moved.said,
                collecting: Math.round(keyCollecting),
                idleInto: Collector.idleIntoSaid(Collector.idleInto(idleCycle, told.pressed)),
                thread: told.thread,
                // The frames before its own, which a slow key's line counts
                // (Trials.js's framesBefore), read only for a key said.
                keyFrame: told.frame ?? 0,
                keyHeard: told.heard,
                timesOf: frame => surface.FramePresentation.timesOf(frame)
            }, frameSplit(told, shown)), told.step ?? "", told.own === true,
            told.stepKey ?? "");
        // Every key the frame drew keeps it as its own, and the list holds
        // one time a key.
        for (const key of drawnKeys) {
            keysFramed.push(shown);
            keysBegun.push(key.begun);
            keysRendered.push(key.rendered);
        }
        keysTimed += drawnKeys.length;
        // The oldest go from all six at once, so each place still holds
        // one key though keys typed as this frame was drawn wait on.
        const over = keysFramed.length - keysKept;
        if (over > 0) {
            for (const kept of [keysFramed, keysBegun, keysRendered, keysHeard, keysDone,
                keysPressed])
                kept.splice(0, over);
        }
    }

    // What waits for the launcher's next frame, as a daemon's watch begun
    // by a step does (Daemon.qml's paced): run once a frame begun after it
    // is drawn, so a swap already under way isn't taken for it, or at once
    // while the launcher is closed, as no frame is coming. A frame is asked
    // for, so one comes though nothing else changed. Each waits in
    // afterFrames until a frame begins, then in afterFramesDrawing until
    // that frame is swapped, so one queued while a frame is drawn waits for
    // the next rather than running on a swap that began before it.
    property var afterFrames: []
    property var afterFramesDrawing: []
    function afterFrame(then) {
        if (!open && !opening) {
            then();
            return;
        }
        afterFrames = afterFrames.concat([then]);
        card.Window.window?.update();
    }
    function afterFramesDue() {
        const due = Thrown.carriedLeft(afterFramesKept).concat(afterFramesDrawing, afterFrames);
        afterFramesDrawing = [];
        afterFrames = [];
        carriedSoon.stop();
        afterFramesRun(due);
    }
    // Each in turn, one that throws said and the rest run still
    // (launcher/Thrown.js's runEach).
    function afterFramesRun(due) {
        Thrown.runEach(due, said => console.warn(
            `launcher: what waited on a frame threw: ${said}`));
    }
    // What a swap's turn had no room for, each already told its own
    // frame, and how many turns have run what waited on a frame. Those
    // due at a swap run in the turn that hears it only while it has room
    // (wakeBudget, half a frame): the rest run a turn each time, the loop
    // let round in between, so a key or a tick is heard between them and
    // not after them all. They keep their order, ahead of whatever the
    // next swap brings, and none runs twice, at a shut either
    // (launcher/Thrown.js's carriedWithin, which holds the rule). A test
    // has each run in a turn of its own (afterFramesAlone, set by
    // frameWorkTried alone), so it reads turns, never a time. Nothing
    // binds to what's kept, so it's changed in place.
    readonly property var afterFramesKept: ({ carried: [] })
    property bool afterFramesAlone: false
    property int afterFramesTurns: 0
    function afterFramesWithin(due) {
        afterFramesTurns += 1;
        const more = Thrown.carriedWithin(afterFramesKept, due, {
            budget: afterFramesAlone ? 0 : wakeBudget,
            clock: () => KeyTimes.now(),
            shut: () => !open && !opening
        }, said => console.warn(`launcher: what waited on a frame threw: ${said}`));
        if (more)
            carriedSoon.restart();
        else
            carriedSoon.stop();
    }
    // On the loop's own clock, not QML's Timer, which ends only as a frame
    // swaps (key-times/walltimer.h): niri sends no frame to a surface it
    // needn't draw, so what was carried would wait for a key. With no
    // interval it ends once the loop has turned, after the keys and the
    // daemons' lines it had in hand.
    WallTimer {
        id: carriedSoon
        interval: 0
        onTriggered: root.afterFramesWithin([])
    }

    // When each of the last keys reached its frame, oldest first, for the
    // check that times each key from the keyboard to the screen under load,
    // and for the machine's own load proof. Every key is kept, however
    // quick, since a time is only a time beside the key that made it, and
    // with how many have been timed in all, so a key is found by its count
    // however many the list has let go. Nothing binds to them, so they're
    // changed in place.
    readonly property int keysKept: 300
    property var keysFramed: []
    // And when the frame each was drawn in began, after its handler was
    // done, so a time is seen to be its own frame's, and when its render
    // ended and its swap began, null where that wasn't heard.
    property var keysBegun: []
    property var keysRendered: []
    // When each of those keys was pressed, as the compositor says, and
    // when the shell's own handler took it, all on the monotonic clock the
    // compositor's times are on, so the machine's load proof can time
    // Joel's own keys with no keyboard of its own: the press counts the
    // kernel's, niri's and a busy main thread's part, the handler only the
    // shell's. A key no press made, as text set when the launcher opens,
    // has no press. A key is kept in both once heard, so they run ahead of
    // the frames by the keys still waiting for one.
    property var keysPressed: []
    property var keysHeard: []
    property var keysDone: []
    property int keysTimed: 0
    // What the collector ran of the key its frame's line is about, the
    // newest framed but behind a stalled arrow (keyDrawn's `told`), from its being
    // heard to its frame, as a slow key's line says it, kept for a key too
    // quick to be said too, so the check that an idle opening collects
    // between keys reads the key after it whatever it took
    // (tests/idle-collection-on-niri-test.py).
    property real keyCollecting: 0

    // The last f or F, which ; and , go again (Finding.js).
    property var lastLetter: null

    // n and N: the find's next row or the one before, `forward` its way,
    // round past an end and saying so, as Vim's wrapscan does; with nothing
    // typed, or nothing found, Vim's E35 or E486, the rows staying put.
    function toMatch(forward, count, key) {
        const went = Finding.matchTo({ at: current, count, forward, last: matches.length - 1,
            typed });
        if (!went.none)
            arrowed(went.to, key);
        saySought(went, typed);
    }

    // What a search says in the foot until the next key, the rows' n and N
    // and the drawer's search alike: E35 or E486 where it went nowhere,
    // `sought` named in E486, or the end it went round, as Vim's do.
    function saySought(went, sought) {
        const hints = Words.field.hints ?? {};
        if (went.none)
            say([[(hints[went.none] ?? "").replace("{typed}", sought), ""]]);
        else if (went.wrapped !== "")
            say([[went.wrapped === "bottom" ? hints.wrappedBottom : hints.wrappedTop, ""]]);
    }

    // f and F to the next row and the one before whose name begins with
    // `letter`, and ; and , again, the same way and the other; with no such
    // row, or no f before ;, it says so and the rows stay put.
    function toLetter(act, count, letter) {
        const hints = Words.field.hints ?? {};
        const sought = Finding.again(lastLetter, act, letter);
        if (sought === null) {
            say([[hints.noAgain ?? "", ""]]);
            return;
        }
        if (act === "toLetter" || act === "toLetterBack")
            lastLetter = sought;
        const to = Finding.letterTo({ at: current, count, sought,
            names: matches.map(row => row?.name ?? "") });
        if (to < 0) {
            say([[(hints.noLetter ?? "").replace("{way}", sought.forward ? hints.below : hints.above)
                .replace("{letter}", sought.letter), ""]]);
            return;
        }
        arrowed(to, QueryKeys.keyOf(act, "normal"));
    }

    // Moves the selection as an arrow does, timing the key to its frame as
    // a typed one is. A key that moves nothing draws nothing, so it isn't
    // timed: its frame would be whatever came next.
    function arrowed(to, arrow) {
        trials.pressed("arrows");
        if (to === current)
            return;
        const began = Date.now();
        const heard = KeyTimes.now();
        const pressed = KeyTimes.pressed();
        const collected = Heap.collected();
        const thread = threadNow();
        searchParts = null;
        // An arrow's drawer follows as it always has, the letters before
        // it done (Pacing.lettersComing), and the drawer they waited for
        // is the arrow's now.
        lettersAt = 0;
        lettersResting.stop();
        // What the drawer it selects is timed from, as the key is.
        movingFrom = pressed > 0 ? pressed : heard;
        // Tallied before the move's clock starts, so the instrument's own
        // walk of the sources isn't said as the move's.
        const made = tallies();
        const move = Arrowed.begun(KeyTimes.now(), made, rowsBuilt);
        moving.move = move;
        // Ended however the write ends, so no later selection is timed
        // into a move long over, nor its drawer from this key's press.
        try {
            current = to;
        } finally {
            moving.move = null;
            movingFrom = 0;
        }
        moving.said = Arrowed.ended(move, KeyTimes.now(),
            () => ({ made: tallies(), built: rowsBuilt }), moving.from);
        keyTimed(arrow, began, heard, pressed, collected, "own", thread);
    }
    property real movingFrom: 0
    // The arrow's move under way, which the handlers its write wakes time
    // their parts into (onCurrentChanged, onSelectedChanged), and what the
    // last one spent, which its key carries to its frame: the parts it
    // timed and what its line says of them (Arrowed.js). The write was one
    // number, and Joel's held ↓ took 110 to 153 ms of it at home with
    // nothing to say where (2026-12-05). `from` is how long a move takes
    // before it's said, every move for a case that asks (arrowsSayEachMove).
    // Plain, so setting it wakes no binding.
    readonly property var moving: ({ move: null, said: null, from: Arrowed.SAID_FROM })

    // Vim's operators over the rows (QueryKeys.js reads them, Operators.js
    // says what each does to a row): d does each row's ending action, as
    // dd deletes a line, and y copies each, as yy yanks one. What d does
    // that can't be put back and costs a lot it asks about once
    // (Confirm.js, Operators.asks): the launcher's one ask, said whole on
    // the line in the find's place (Prompt.qml's asking), as the file
    // picker's "Replace notes.md?" is, one place on every surface (VKCF3Z,
    // 2026-11-05), the foot saying "↵ confirm". While it stands every key
    // is its answer (Prompt.qml's confirming), as an armed row's is: after
    // its first 300 ms, Return does it and any other key lets it go (Joel,
    // 2026-11-13: "having to say y/n for launcher items when others allow a
    // double enter is stupid").
    property var asked: null
    // The rows it covers, by their places, which wear visual's tint while
    // it stands, so every one it would end shows as included.
    property var askedOver: []

    // Asks once, `yes` done on Return and `no` on any other key, or as the
    // launcher closes, `covering` the places of the rows it covers, or none.
    // It's put on the clock the prompt times its keys on, read from the
    // prompt itself (its keyNow, KeyTimes' monotonic clock as given below),
    // so a wall clock stepped back can't hold every key early, and the ask
    // and its keys can never be timed on two clocks: were the prompt's
    // clock lost, both would fall back to the wall's together, rather than
    // a key on the wall's reading as far past an ask on KeyTimes', which
    // would let the Return that asked, bounced, answer yes.
    function askOnce(question, yes, no, covering) {
        asked = Confirm.asked(question, yes, no ?? (() => {}), prompt.keyNow());
        askedOver = covering ?? [];
        askTaking = false;
        askReady.restart();
        Report.say(`asked ${asked.question}`);
    }

    // A key while the ask stands, as Prompt.qml hands it over, with when
    // it came. It answers only as the field times it (Confirm.takes). A
    // key let by as it came with no time, as its ask can't be timed, or as
    // it was timed before its ask, is journalled, naming it only where it's
    // Return or Enter, whether or not reports are on, as none can answer
    // yes (Confirm.letBy); a key that answers is said by the answer alone,
    // and a key with no name, early to every ask, isn't journalled; a
    // modifier alone never comes here (Prompt.qml's modalKey).
    function answerAsk(key, at) {
        const ask = asked;
        const said = askSaid(key, at);
        const why = ask === null ? null : Confirm.letBy(ask, key, at, askReady.interval);
        if (why !== null)
            console.info(`launcher: ${why}`);
        if (ask === null || !Confirm.takes(said))
            return;
        asked = null;
        Report.say(`answered ${said}`);
        if (said === "yes")
            ask.yes();
        else
            ask.no();
    }

    // What the ask standing makes of `key` come `at` (Confirm.said), or ""
    // with none standing: answerAsk answers by it, and the prompt times a
    // key as acting by it too (answerTaken, Confirm.takes of it), each told
    // the one time the prompt read as the key came. The ask and its guard
    // are picked here alone, so the two can't disagree.
    function askSaid(key, at) {
        return Confirm.said(asked, key, at, askReady.interval);
    }

    // When the ask can be answered, the same 300 ms as the key language's
    // wait for a second key, said for the tests, which wait on it.
    Timer {
        id: askReady
        interval: Options.keyTiming.wait
        onTriggered: {
            root.askTaking = root.asked !== null;
            if (root.asked !== null)
                Report.say("ask ready");
        }
    }
    // Whether the ask standing takes an answer yet, once askReady has run:
    // state rather than a binding on the clock, which no binding sees
    // pass, so what the tests are shown turns as the ask does.
    property bool askTaking: false
    onAskedChanged: {
        if (asked === null)
            askTaking = false;
    }
    // An operator's word for the key it was said for, as a search's is:
    // [mark, word, colour], for d over nothing to end or y over nothing to
    // copy.
    property var operatorSaid: null
    property int operatorSaidFor: -1
    // The d, u, Ctrl+R or line's acts under way, counted as each begins,
    // and the one a failure was last said during, whose done word goes
    // unsaid; a failure said between acts holds back none.
    property int actsBegun: 0
    property int failedFor: -1
    // The rows y just copied, by their place, flashed for the key timing's
    // yank-flash as his Neovim's on_yank flashes a yank.
    property var flashing: ({})
    // How many yanks have flashed, so only the last one's frame starts
    // the flash's time.
    property int yanks: 0
    // While y runs a copy's own act, what's done once one whose words are
    // asked for has copied them: its row flashed and the launcher left open,
    // as y does, where Return shuts it (ReadyRows.qml's copyAsked).
    property var yankedAlone: null

    Timer {
        id: flash
        interval: Options.keyTiming["yank-flash"]
        onTriggered: root.flashing = {}
    }

    function operatorSays(word) {
        operatorSaid = [Theme.glyph.nothingFound, word ?? "", Theme.warning];
        operatorSaidFor = prompt.keysTaken;
    }

    // What's done, and how to take it back, in the success colour until the
    // next key, as the spec's "3 done \u00b7 u brings them back".
    // An act begun outside d, u, Ctrl+R and a line, whose done word comes
    // later, as Sound's send says where a program went once it's there:
    // a failure said before it holds back none of its word.
    function actBegins() {
        actsBegun += 1;
    }

    function operatorTells(word) {
        if (failedFor === actsBegun)
            return;
        operatorSaid = [Theme.glyph.done, word, Theme.success];
        operatorSaidFor = prompt.keysTaken;
    }

    // The changes d made that u can take back and Ctrl+R do again, each the
    // undoable actions of one d (Operators.undoable), for as long as the
    // launcher stays open, as the spec has every surface keep them; and
    // the last d, its count and motion, for . to do again.
    property var rowChanges: Changes.changes()
    property var lastChange: null

    // Keeps what u can take back of the actions just run, by d or by a
    // command line, which asks for none of them since u can; how many.
    function changedBy(actions) {
        const undoable = Operators.undoable(actions);
        if (undoable.length > 0)
            rowChanges = Changes.changed(rowChanges, undoable);
        changedRow();
        return undoable.length;
    }

    // The cursor row's actions read again once a change has run, since a
    // change can leave the row standing with other actions, as a notice
    // forgotten until the launcher closes has no d left; read only once
    // selected, its foot would go on naming the d that's done.
    function changedRow() {
        readSelectedActions();
        refreshShown();
    }

    // What an act changed, shown on the frame after its key: every source
    // what's shown is made from is made again at once, whether or not it
    // says it changed, since a source that never says so left d's change
    // unseen until another made the list again (Joel, 2026-11-07: "doing a
    // dd on ntofications does not update the screen wright away"). Each
    // place held and what holds it are read, as refreshNow reads them, and
    // out at the top what a search ended with; a source that changed
    // nothing draws nothing. Every other row out at the top is its
    // source's own, which says when it changes.
    function refreshShown() {
        const first = held.length > 0 ? held[0].row : null;
        const fromTop = first !== null && !first.from && !first.category;
        const shows = source => held.some(step => step.row.from === source
                || step.row.endedBy === source
                || !!step.row.category && holdsFrom(step.row.category, source))
            || fromTop && source.things.some(own => own.key === first.key)
            || first === null && matches.some(row => row.endedBy === source);
        for (const source of sources.filter(shows))
            refreshed(source, "the launcher showing it again");
    }

    // u: the last change taken back, or as many as counted, each action put
    // back by its own undo; with none, Vim's word for it.
    function undoChange(count) {
        const words = Words.field.operators ?? {};
        const back = Changes.undo(rowChanges, count);
        if (back.moved === null) {
            operatorSays(words.oldest);
            return;
        }
        rowChanges = back.history;
        const entries = [].concat(...back.moved);
        actsBegun += 1;
        for (const entry of entries)
            entry.undo();
        changedRow();
        operatorTells((words.undone ?? "").replace("{count}", String(entries.length)));
        Report.say(`undid ${entries.length}`);
    }

    // Ctrl+R: what u took back done again, as many changes as counted.
    function redoChange(count) {
        const words = Words.field.operators ?? {};
        const again = Changes.redo(rowChanges, count);
        if (again.moved === null) {
            operatorSays(words.newest);
            return;
        }
        rowChanges = again.history;
        const entries = [].concat(...again.moved);
        actsBegun += 1;
        for (const entry of entries)
            entry.redo();
        changedRow();
        operatorTells((words.redone ?? "").replace("{count}", String(entries.length)));
        Report.say(`redid ${entries.length}`);
    }

    // .: the last d again from the cursor, as Vim's . repeats a change, with
    // the count typed before it in its own's place; with none yet, nothing.
    function doAgain(count) {
        if (lastChange === null)
            return;
        const next = Operators.again(lastChange, count);
        operated("ending", next.count, next.motion);
    }

    // What a pending d or y will take, for the mode word's room, said at
    // once so d is never pressed blind: the keys typed, then the cursor
    // row's ending verb or copy and its name, or the count's rows ("d \u00b7
    // disconnect Home-5G", "3d \u00b7 close 3"); "" with none waiting. Only
    // the one row's actions are read, and only while an operator waits.
    readonly property string pendingSaid: {
        const hit = Operators.pending(prompt.standing);
        const row = current >= 0 ? matches[current] : headline;
        if (hit === null || !row)
            return "";
        const words = Words.field.operators ?? {};
        const act = Operators.operators[prompt.standing.operator.key];
        const actions = actionsOf(row);
        const copy = act === "copy"
            && Operators.copyOf(row, actions, one => verbOf(one) === "copy" && !!one.run);
        const ending = act === "ending" ? Operators.endingOf(row, actions) : null;
        const verb = copy ? words.copies ?? ""
            : ending !== null ? ending.ends || (words.ends ?? "") : null;
        return Operators.pendingSays(Object.assign(hit, { act, verb, name: row.name ?? "" }),
            words);
    }

    // A row's actions that d and y may take: its operands, where it says
    // them, plain fields a place of hundreds makes in well under the 4 ms
    // a key has; else its actions as the right arrow lists them, each a
    // row made searchable: nine such rows a row, as a window has, took
    // 18 ms over 400 rows when timed alone (2026-11-05).
    // The selected row's actions, read as it's selected rather than in the
    // foot's binding: a row's verbs() may ask its source, as Time's watch
    // chrony, and a binding that read them would loop on what they set.
    // Only in normal and visual, where the foot names d and y, and never a row whose
    // verbs are the things inside it (nested), since reading those asks
    // for them: Search Slack's asked Slack with each letter typed, which
    // Slack allows only a few times a minute. One that says its operands
    // is read all the same, so the foot says d on a row of For You's that
    // holds rows: a nested row's operands must stay plain fields, made
    // with none of what it holds, or this reads its inside at every move
    // onto it, the fault nested keeps out.
    property var selectedActions: ({ row: null, actions: [] })
    function readSelectedActions() {
        const reads = selected && prompt.modal && ["normal", "visual"].includes(prompt.mode)
            && (!selected.nested || typeof selected.operands === "function");
        selectedActions = { row: selected, actions: reads ? actionsOf(selected) : [] };
    }
    // d and y as they stand, worked out again as what they're read from
    // changes, as an answer's parts arriving give it y; and the foot's
    // own, told anew only where it would say something new
    // (Standing.toldAnew), since all it reads them for runs again each time
    // it's told. Else the row they're for changes unsaid: with no keys
    // before or now, no row's keys change.
    readonly property var selectedKeys: selectedActions.row === null ? []
        : operatorKeysOf(selectedActions.row, selectedActions.actions)
    property var footActions: ({ row: null, keys: [] })
    onSelectedKeysChanged: {
        if (Standing.toldAnew(footActions, selectedActions.row, selectedKeys))
            footActions = { row: selectedActions.row, keys: selectedKeys };
        else
            footActions.row = selectedActions.row;
    }

    function actionsOf(row) {
        if (typeof row.operands === "function")
            return row.operands();
        return typeof row.verbs === "function" ? row.verbs() ?? [] : [];
    }

    // d or y (Prompt.qml's operated), over the rows from the selection to
    // where the motion goes, or as many as the count says.
    // Visual line's selection: the row it began on, -1 outside it, and the
    // first and last rows it takes, as places in the rows. It begins on the
    // cursor row as V is pressed, and outlives the command line its colon
    // opens, which gives it back on Escape.
    property int visualFrom: -1
    readonly property bool visual: prompt.mode === "visual"
    readonly property var visualSpan: Operators.selection(visualFrom, current)
    readonly property int visualTop: visualSpan.from
    readonly property int visualBottom: visualSpan.to
    // What the row it began on is, to find it again as the rows change.
    property string visualId: ""
    onVisualFromChanged: visualId = visualFrom >= 0 && matches[visualFrom]
        ? Rank.identity(matches[visualFrom]) : ""

    // The last selection, where it began and where the cursor was, each
    // held by its row, for gv to bring back as Vim's '< and '> keep it;
    // null until there's been one, and again once the launcher closes.
    property var lastVisual: null
    onVisualChanged: {
        if (!visual && visualFrom >= 0)
            lastVisual = Operators.marked(matches, visualFrom, current, Rank.identity);
        visualFrom = !visual ? -1 : visualFrom >= 0 ? visualFrom : current;
    }

    // The run of rows one is in, a paragraph to ip, ap, { and }: rows of
    // one kind, or a notice's of one sender, no gap between (Operators.js).
    function runOf(at) {
        return Operators.runAt(matches, at, row => {
            const kind = kindOf(row);
            return kind === "notice" ? `notice:${row.sender ?? ""}` : kind;
        });
    }

    // Visual's own acts on the rows: o to the selection's other end; ip and
    // ap over the run the cursor's in, and count - 1 after it; and gv, the
    // last selection's rows again wherever they've moved, as Vim's gv
    // keeps its lines.
    function visualStep(act, count) {
        const last = matches.length - 1;
        if (act === "otherEnd") {
            const other = visualFrom;
            visualFrom = current;
            arrowed(other, "o");
        } else if (act === "reselect" && lastVisual !== null && last >= 0) {
            const back = Operators.reselected(matches, lastVisual, Rank.identity);
            visualFrom = back.from;
            arrowed(back.at, "gv");
        } else if (act === "inParagraph" || act === "aParagraph") {
            const run = Operators.spanned(0, { act, count }, {
                at: current, highest: prompt.highest, last, runOf: at => runOf(at)
            });
            visualFrom = run.from;
            arrowed(run.to, act === "inParagraph" ? "ip" : "ap");
        }
    }

    // The rows the selection takes.
    function visualRows() {
        return matches.slice(Math.max(0, visualTop), visualBottom + 1);
    }

    // Whether a row wears the selection's ground: visual's, or what a
    // pending operator will take.
    function tints(at) {
        if (asked !== null) {
            return askedOver.includes(at);
        }
        return visualFrom >= 0 ? at >= visualTop && at <= visualBottom
            : at === current && pendingSaid !== "";
    }

    // Return over the selection: the place stepped into takes the rows
    // itself where it says so (takes(rows) true, as the file picker's
    // marks them); else every row Return takes somewhere is opened, never
    // one that changes something, and what couldn't be is said once
    // ("2 of 3 open"), the cursor left on the first row taken. A row that
    // throws as it acts is one that couldn't be, and keeps the launcher
    // (launcher/Thrown.js's overEnded).
    function ranOver(taken) {
        const rows = taken.map(one => one.row);
        const place = held.length > 0 ? held[held.length - 1].row : null;
        if (place && typeof place.takes === "function" && place.takes(rows) === true)
            return;
        const opening = rows.filter(row => Catalogue.opens(row, commandNamed(row)));
        const said = Operators.openedSaid(opening.length, rows.length,
            Words.field.visual ?? {});
        if (said !== "")
            operatorSays(said);
        Report.say(`opened ${opening.length} of ${rows.length}`);
        // The rows that act at once run first, and the keys go only once
        // each has: one of them may open nothing and ask to keep the
        // launcher (stayUp). Let go by a row before it and taken back a
        // frame on, the keys were a window's for that frame with the card
        // still drawn, and its taking them could shut the launcher on the
        // why; a row run once the launcher is gone shut it outright
        // (#9462's round).
        stayedOver = false;
        wentOver = [];
        // Each in turn though one throws, so the keys are still decided
        // for the rows that ran: left to end the loop, a throw kept the
        // launcher up with those rows unlearned and nothing said.
        const threw = Thrown.runEach(opening.filter(one => one.now)
            .map(row => () => run(row, false, "among")),
            said => console.warn(`launcher: a selection's row threw: ${said}`));
        const went = wentOver;
        const ended = Thrown.overEnded(stayedOver, threw, opening.length);
        const kept = ended.kept;
        wentOver = [];
        stayedOver = false;
        // A row that threw opened nothing, so the launcher stays for him
        // to see which, its foot saying how many truly opened: shut as
        // the rows beside it went, a row he chose did nothing and only
        // the journal said so (a council, 2026-12-10).
        if (threw > 0) {
            operatorSays(Operators.openedSaid(ended.opened, rows.length,
                Words.field.visual ?? {}));
            Report.say(`${threw} of them threw`);
        }
        if (kept) {
            for (const row of went)
                learn(row);
        } else if (went.length > 0) {
            lettingGo = true;
            Report.say("let go of the keys");
            afterFrame(() => {
                for (const row of went)
                    closedAfter(row);
            });
        }
        Thrown.runEach(opening.filter(one => !one.now)
            .map(row => () => run(row, false, kept ? "kept" : "among")),
            said => console.warn(`launcher: a selection's row threw: ${said}`));
        // The list is as it was, so what waits on it to settle for a row
        // that went ends here, as the row that stayed ended its own (run).
        if (kept)
            settledNow();
    }

    function operated(act, count, motion) {
        searchNow();
        if (motion?.act === "visual") {
            const taken = Headings.taken(matches, visualSpan, headline);
            // Visual's d is done again by . over as many rows as it took,
            // from the cursor, as Vim's is, its headings uncounted.
            if (act === "ending")
                lastChange = {
                    count: Headings.rank(headingsAt, visualSpan.to + 1)
                        - Headings.rank(headingsAt, visualSpan.from),
                    motion: null
                };
            if (act === "copy")
                yanked(taken);
            else if (act === "ending")
                ended(taken);
            else
                ranOver(taken);
            return;
        }
        const view = list.inView();
        const span = Headings.spanned(count, motion, {
            at: current,
            highest: prompt.highest,
            last: matches.length - 1,
            top: view.top,
            bottom: view.bottom,
            screen: rows,
            runOf: at => runOf(at)
        }, headingsAt);
        const taken = Headings.taken(matches, span, headline);
        if (act === "copy")
            yanked(taken);
        else {
            lastChange = { count, motion };
            ended(taken);
        }
    }

    // y: every copy over the rows joined a line each and put on the
    // clipboard at once, which takes text while the launcher holds the
    // keys, so the launcher stays as Vim's buffer does. A single copy that
    // says no text, as a picture, is done by its own act. One whose words
    // are asked for at Return (`alone`, ActForms.js's copyAsked) can't be
    // joined, so among others y says so rather than leave it out unsaid,
    // and flashes only what it copied (ActForms.js's yanking).
    function yanked(taken) {
        const words = Words.field.operators ?? {};
        const copies = Operators.copiesIn(taken, actionsOf,
            row => verbOf(row) === "copy" && !!row.run);
        const done = ActForms.yanking(copies,
            Operators.copied(copies.map(copy => copy.action)), words);
        if (done.text !== "")
            Quickshell.clipboardText = done.text;
        else if (done.run !== null) {
            // Flashed by its key, since rows may come above it before it's copied.
            const later = done.later.map(at => matches[at]?.key);
            yankedAlone = later.length > 0 ? () => {
                flashRows(ActForms.placesOf(later, matches));
                Report.say(`yanked ${later.length}`);
            } : null;
            try {
                done.run.run();
            } finally {
                yankedAlone = null;
            }
        }
        if (done.says !== "")
            operatorSays(done.says);
        if (done.flashed.length === 0)
            return;
        flashRows(done.flashed);
        Report.say(`yanked ${done.flashed.length}`);
    }

    // Flashes the rows at these places, as a yank's are.
    function flashRows(places) {
        const flashed = {};
        for (const at of places)
            flashed[at] = true;
        flashing = flashed;
        // The flash is timed from the first frame that draws it, so a frame
        // held back past the flash's length still shows it. An earlier
        // flash's timer stops, and an earlier yank still waiting on its
        // frame starts nothing, so neither ends this one before it's drawn
        // (launcher/Flash.js).
        flash.stop();
        const yank = ++yanks;
        flashFromItsFrame(() => yank === yanks, () => flash.restart());
    }

    // d: every ending action over the rows, asked about once where any
    // costs a lot and can't be put back (Operators.asks), the rows with
    // none passed over.
    function ended(taken) {
        const words = Words.field.operators ?? {};
        const endings = Operators.endings(taken, actionsOf);
        if (endings.length === 0) {
            operatorSays(words.nothing);
            return;
        }
        const actions = endings.map(ending => ending.action);
        // What can be put back is kept for u; where all of it can, the
        // foot says so until the next key.
        const doing = () => {
            actsBegun += 1;
            for (const action of actions)
                Operators.doing(action)();
            if (changedBy(actions) === actions.length)
                operatorTells(Operators.doneSaid(actions.length, words));
            Report.say(`ended ${actions.length}`);
        };
        if (!Operators.asks(actions, Options.commands ?? {})) {
            doing();
            return;
        }
        const rowAt = at => at === -1 ? headline : matches[at];
        const named = endings.map(ending => ({ ends: ending.action.ends,
            asked: askedOf(ending.action),
            name: ending.action.askedAs || (rowAt(ending.at)?.name ?? ""),
            kind: kindOf(rowAt(ending.at)),
            leaves: ending.action.leaves ?? "" }));
        askOnce(Confirm.questionParts(named, words), doing, null,
            endings.map(ending => ending.at));
    }

    // Text typed faster than it's searched, as a program types it, reaches
    // the field in one turn of the event loop: wtype's eight letters came in
    // one (2026-11-02). Searched once a letter, a burst's last letter waited
    // on every search before it (5FWIUS's finding [a0802572]). So each
    // change is kept with when it was heard and pressed. The first in a turn
    // is searched at once, as a key Joel presses always is, so it waits on
    // nothing more than before; any that follow it in the same turn are
    // searched once, for the newest text, as the turn ends or as soon as a
    // key reads what was found, whichever is sooner. Each key is still
    // timed on its own.
    property var keysDue: []
    property bool searchedThisTurn: false
    // The step out whose words the field is being given back, timed as
    // the key the field's change makes (back).
    property var stepOut: null
    // Whether a step in that times itself is listing its rows, so the
    // field's change it makes is searched untimed.
    property bool steppingIn: false
    function searchSoon(text, began, heard, pressed, out, untimed) {
        // Its text stays the field's, which the next key reads as what
        // the field held before it (Awaited.before).
        keysDue = keysDue.concat([out ? { text, began: out.began, heard: out.heard,
            pressed: out.pressed, collected: out.collected, step: out.text,
            stepKey: out.stepKey ?? "", thread: out.thread }
            : { text, began, heard, pressed, collected: Heap.collected(), step: "",
                thread: threadNow(), untimed: untimed === true }]);
        if (searchedThisTurn)
            return;
        searchedThisTurn = true;
        Qt.callLater(turnEnded);
        searchNow(true);
    }
    function turnEnded() {
        searchedThisTurn = false;
        searchNow(true);
    }
    // What every key and setter that reads what was found runs first, so it
    // acts on what's typed now rather than on the rows of a letter before;
    // typing alone (`typing`) holds a key for the answers its search awaits
    // (launcher/Awaited.js says which does what).
    function searchNow(typing) {
        const next = Awaited.next({ due: keysDue, held: answersAwaited, typing: typing === true,
            asking: asking }, () => awaitedFor(prompt.text));
        if (next === null)
            return;
        // A key typed over a held one keeps the frame in flight that the
        // hold was already noting.
        const listening = spansHeard;
        keysDue = [];
        answersAwaited = null;
        answersWaited.stop();
        if (next.hold) {
            // By the shell's clock too, with the collector's count, so what
            // it waited behind past its bound is named (Awaited.behindOn).
            answersAwaited = { text: prompt.text, due: next.due, sources: next.hold,
                began: Date.now(), from: KeyTimes.now(), collected: Heap.collected() };
            heldSpans = [];
            feltFrame = Awaited.frameHeld(feltFrame, listening);
            answersWaited.restart();
            return;
        }
        searchedNow(next.due, next.waited);
    }
    function searchedNow(due, waited) {
        searchParts = null;
        // The wait ends as the search begins, so the search's own time
        // isn't said as time behind the shell's other work.
        const listedAt = KeyTimes.now();
        const collected = Heap.collected();
        steppedByKey = "";
        steppedByKeyInto = "";
        search(prompt.text);
        const into = steppedByKey;
        const intoKey = steppedByKeyInto;
        steppedByKey = "";
        steppedByKeyInto = "";
        // Its key's time holds the wait, said apart in the journal, with
        // what the time past its bound went on, and the frame's work not
        // yet noted (Awaited.frameOpen).
        if (waited && searchParts) {
            const listed = { at: listedAt, collected,
                spans: heldSpans.concat(Awaited.heldOpen(feltFrame, waited, listedAt)) };
            Object.assign(searchParts, Awaited.heldFor(waited, listed, answersWaitedFor));
            if (searchParts.behindOn)
                heldBehind = Awaited.heldKept(heldBehind, searchParts, { held: waited, listed });
        }
        heldSpans = [];
        if (asking)
            return;
        const timed = due.filter(key => key.untimed !== true);
        // A step in by a word and a space is a look, as one by Return or
        // Tab is (enter), so an opening that typed "network ", read it and
        // left isn't kept as a miss. The key that took it is the last timed,
        // and only its press counts: a change no key made, as an opening
        // given its words, says no press and so isn't his look.
        if (into !== "" && timed.length > 0)
            trials.wentIn(timed[timed.length - 1].pressed);
        timed.forEach((key, at) => {
            const last = into !== "" && at === timed.length - 1;
            const step = last ? `\u2192 ${into}` : key.step;
            keyTimed(step || key.text, key.began, key.heard, key.pressed, key.collected, !!step,
                key.thread, last ? intoKey : key.stepKey);
        });
    }
    // The place a key's word and space stepped into as it was searched,
    // so that key is timed as the step: timed as its words, and the field
    // the step emptied as another key, one step counted twice (a council,
    // 2026-11-17).
    property string steppedByKey: ""
    // And its key, which the step's line says where it's the launcher's own
    // (Presented.timedShown).
    property string steppedByKeyInto: ""

    // How long a key's list waits for the sources whose search awaits a
    // daemon's answer (Provider's awaits), from when they're asked, so a
    // key's rows land in one frame and none moves under the cursor as an
    // answer comes (Y2YBTS, 2026-11-11). The notices daemon answers within
    // a millisecond or two, so it nearly always comes well inside; past
    // it, the key is listed without them and they come in as they're
    // answered, the selection held on its row, rather than a slow daemon
    // holding every key: a key's own work is held within 4 ms, and 8 is
    // half a frame at 60 Hz.
    readonly property int answersWaitedFor: 8
    // The key held for answers: what's typed, the keys it times, the
    // sources still to answer and when they were asked; or null.
    property var answersAwaited: null
    // A key listed past its wait: what was typed, the sources that hadn't
    // answered, and when they were asked, so each says how late it came;
    // let go when the launcher closes, since then nobody waits on them.
    property var answersLate: null
    // Kept to the clock, since QML's Timer steps with the frames and ended
    // this hold a median 47 ms in (key-times/walltimer.h).
    WallTimer {
        id: answersWaited
        interval: root.answersWaitedFor
        onTriggered: {
            const waited = root.answersAwaited;
            if (waited === null)
                return;
            // Ended by its bound, so the time past it was the thread's
            // other work, said apart in the key's line (Awaited.waitedOf),
            // a sync still open said up to now (Awaited.frameOpen).
            waited.timedOut = true;
            waited.firedAt = KeyTimes.now();
            // A wait ended after its closing marks nothing late and says no
            // key listed (Awaited.lateOf); the held key is let go as
            // searchAwaited lets one go shut. Only lateOf's choice is pinned
            // (tests/awaited.qml); this call, given root.open, isn't: closing
            // doesn't stop the wait, so it ends here only when a closing
            // lands inside its answersWaitedFor, a timer's least, which no
            // test times.
            root.answersLate = Awaited.lateOf(waited, root.open);
            if (root.answersLate === null) {
                root.searchAwaited();
                return;
            }
            // The words as Trials's slow key says them (Presented.typedShown).
            const places = waited.sources.map(one => one.settings?.name ?? "");
            console.info(`launcher: ${Presented.listedWithoutSaid(waited.text, places,
                root.answersWaitedFor, Options.reports)}`);
            Report.say("listed without answers");
            root.searchAwaited();
        }
    }
    // The held key searched with what has answered.
    function searchAwaited() {
        const waited = answersAwaited;
        answersAwaited = null;
        answersWaited.stop();
        if (waited === null || !open) {
            heldSpans = [];
            return;
        }
        searchedNow(waited.due, waited);
    }
    // The sources whose search of `text` awaits an answer, each asked now:
    // at home, inside a place and inside a row of one, which
    // Awaited.awaitedOf tells apart, so each is held by a case in Qt's own
    // engine rather than on niri alone.
    function awaitedFor(text) {
        return Awaited.awaitedOf(held, sources, text);
    }
    // How many searches of what's typed have run, refreshes aside, for the
    // check that a burst is searched once.
    property int searched: 0

    onCurrentChanged: {
        // Never on a heading, whichever key or refresh put it there: past
        // it the way it went, as a move counting rows alone goes.
        if (Headings.isHeading(matches[current])) {
            current = Headings.off(matches, current, currentWas);
            return;
        }
        currentWas = current;
        const placing = KeyTimes.now();
        list.pick();
        const showing = KeyTimes.now();
        Arrowed.spent(moving.move, "placing", placing, showing);
        // A step back out's search selects its first row, or the line,
        // after keep() has laid the rows out at the row it lands on:
        // showing that one would scroll to the list's top and lay them out
        // there too, and reselect stands the row it lands on anyway.
        if (current >= 0 && backTo === null)
            list.reveal(current);
        Arrowed.spent(moving.move, "showing", showing, KeyTimes.now());
    }

    // The rest of the selected name from where what's typed starts a word in
    // it, so the command line can finish the thought.
    readonly property string completion: {
        // An answer that does something says what, rather than equalling it.
        if (current === -1 && answer) {
            const rest = answer.question ? answer.question.slice(Fuzzy.plainly(typed).length) : "";
            return rest + (answer.run ? ` \u2192 ${answer.headline}` : ` = ${answer.headline}`);
        }
        const choice = matches[current];
        if (!choice || typed === "")
            return "";
        // An answer's row says the answer; the field finishes its question.
        if (choice.answered)
            return answer && answer.question
                ? answer.question.slice(Fuzzy.plainly(typed).length) : "";
        const name = choice.name;
        const at = name.toLowerCase().indexOf(typed.toLowerCase());
        if (at < 0 || (at > 0 && name[at - 1] !== " "))
            return "";
        return name.slice(at + typed.length);
    }

    // Which of a name's letters what's typed matched, in order: none for a
    // row found by another word, or for an answer, named by what it says
    // rather than by what was typed. A collection, a category or a part
    // said plainly is still found by its name, so its letters are washed
    // as any row's are. They're matched in the name drawn, which a place
    // asked by name can say otherwise than the row it stands on. Worked
    // out only for the rows drawn, as each is drawn or what's typed
    // changes, and kept by nothing but the row drawing it, so a list of
    // matches holds no more; only the name's preparing is kept a while
    // (namePrepared).
    function matchedIn(choice) {
        if (choice.byWord || choice.answered)
            return [];
        const drawn = choice.prepared?.text === choice.name ? choice.prepared
            : namePrepared(choice.name);
        return Fuzzy.match(drawn, washedBy, true).positions ?? [];
    }

    // Names drawn lately, prepared to match, since a row found at home
    // carries none of its own, and each row drawn prepared its name again
    // at every key: 594 times over 25 keys typed into home, 34 ms (the
    // keys lab's profile, 2026-11-12). At most 512 are kept, all let go
    // at once past that, so a long session holds no more.
    property var preparedNames: new Map()
    function namePrepared(name) {
        const kept = preparedNames.get(name);
        if (kept !== undefined)
            return kept;
        if (preparedNames.size >= 512)
            preparedNames.clear();
        const made = Fuzzy.prepare(name);
        preparedNames.set(name, made);
        return made;
    }

    // A name with the letters that matched in Search's ink, as styled
    // text, their ground drawn behind them (Wash.qml).
    function marked(choice, at) {
        // Each letter is looked up rather than run through two patterns,
        // which were 11,394 calls and 53 ms over 25 keys typed into home
        // (the keys lab's profile, 2026-11-12).
        const escaped = { "&": "&amp;", "<": "&lt;" };
        let out = "";
        for (let i = 0; i < choice.name.length; i++) {
            const letter = escaped[choice.name[i]] ?? choice.name[i];
            out += at.includes(i)
                ? `<font color="${Theme.wash.ink}">${letter}</font>`
                : letter;
        }
        // A command's form, what's typed after its start, is muted, so
        // what to type reads apart from what to put there.
        if ((choice.form ?? "") !== "")
            out = out.replace(/\u27e8[^\u27e9]*\u27e9/g, said => `<font color="${Theme.muted}">${said}</font>`);
        return out;
    }

    // A step into a place from what's typed learns it once the step's frame
    // is drawn, with what was typed as it was then. Learning reads every
    // row's key and forgets the picks of rows gone, which took 18 to 62 ms
    // over 2,111 keys in a lab's steps into Capture, Windows and Emoji, all
    // of it before their rows showed (ZINAWZ, 2026-11-14); nothing reads it
    // before the next opening's search, and a close runs it at once.
    function learnAfterFrame(said, key) {
        afterFrame(() => picks.picked(said, key, knowing()));
    }

    // Acting on a thing says it was what was meant by what was typed; in a
    // collection or a category, the one picked from it was. Learned before
    // the launcher closes, while what's typed and held is still there.
    function learn(choice) {
        trials.picked(choice, typed, held.length);
        const first = held.length > 0 ? held[0] : { row: choice, typed: typed };
        const picking = !!first.row.from || !!first.row.category;
        const meant = picking ? choice : first.row;
        // One that can't be taken back is latched only once its first word's
        // been typed (Rank.js's leastOf), so a slip of two letters never
        // powers off.
        // A thing stepped into from the top learned it then, so doing
        // what's inside teaches it once, not twice.
        if (picking || first.learned !== true)
            picks.picked(picking ? typed : first.typed, meant.key, knowing());
        // Inside a thing's own page, what was picked is learned for what was
        // typed there too, apart from the top, so the same letters land on
        // it there next time (Rank.js's stepped). A collection or category
        // held alone has just learned it under what's typed, which it reads
        // (inCategory); one stepped into past it learns it here too, so a
        // page inside Machine and Machine reached from a page both find it.
        const step = held.length > 0 ? held[held.length - 1].row : null;
        if (!(picking && held.length === 1) && step && step !== choice && step.key)
            picks.picked(Rank.stepped(step.key, typed), choice.key, null);
    }

    // Arming.changesNone reads this order up to the words asked for, to
    // time a line's key as acting, so a step added or moved there is said
    // there too, with its case in tests/arming.qml. Run `over` a selection
    // (ranOver's word: "among" its rows, or "kept" where one of them keeps
    // the launcher), a row that acts at once leaves the keys and its
    // closing to ranOver, and one run while it's kept opens with the
    // launcher left up.
    function run(choice, below, over) {
        const kept = over === "kept";
        if (!choice) {
            open = false;
            return;
        }
        // Its thing has gone, so there's nothing left to do it to. Journalled, so a Return that
        // did nothing can be told from one that ran: the reason only, which names nothing.
        if (choice.gone) {
            console.info("launcher: Return on a gone row did nothing");
            return;
        }
        // One held still, as a secret ask hidden while Joel shares, keeps
        // the launcher open and does nothing, so a second Return meant for
        // a yes never reaches the window behind; the foot says why, so no
        // Return goes unanswered. A row whose Return's act is held is held
        // with it.
        const stillWhy = heldWhyOf([choice], choice.returns);
        if (stillWhy !== null) {
            // Journalled, so a Return that did nothing can be told from
            // one lost: the reason only, which names nothing hidden.
            console.info(`launcher: Return held still: ${stillWhy}`);
            heldSaying = [["\u21b5", stillWhy]];
            say(heldSaying);
            return;
        }
        traces.began("act", { key: choice.key ?? "", depth: held.length });
        // Taken while its opening is still watched, it's his pick from when
        // its key was heard, which the opening's line says (Felt.picked).
        if (feltTicking.running)
            feltWatch = Felt.picked(feltWatch, KeyTimes.lastInputHeard(), KeyTimes.now());
        // A command puts its start in the field, to be finished there.
        if (choice.start !== undefined) {
            fill(choice.start);
            return;
        }
        // A row whose Return does one of its acts (returnOf) does it: one
        // asking for words asks only now, and the rest close the launcher,
        // the row learned as what was meant, never its act.
        if (choice.returns) {
            ranReturn(choice, choice.returns, kept);
            return;
        }
        // A category, or a row holding a provider's things, steps in.
        if ((choice.category || choice.group) && enter(choice))
            return;
        // A verb that needs a target asks for it, and one that needs words
        // asks for them. A row with an act of its own besides stepping in
        // does it, as a meeting's row joins it (Now.qml), and the
        // right arrow still finds what it holds.
        if (held.length > 0 && choice.targets && (!choice.run || choice.verb === "more")) {
            enter(choice);
            return;
        }
        if (choice.given) {
            ask(choice);
            return;
        }
        // One that would only copy what it says steps into what it holds.
        if (copiesOnly(choice) && enter(choice))
            return;
        // One that can't be taken back, such as powering off, steps into
        // its verbs, which say what it does, so a second Return does it and
        // Escape or the left arrow backs out.
        if (choice.confirm && (held.length === 0 || collecting) && enter(choice))
            return;
        // One with nothing to do of its own, only more inside, steps in.
        if (!choice.run && enter(choice))
            return;
        // One with nothing to do, inside or opened, as an ask once
        // answered, only says something, so Return only closes rather than
        // throw on the run it hasn't, a place no longer giving each such
        // row an empty run; one opened below another needs no run.
        if (!choice.run && !choice.opens && !(below && choice.below)) {
            learn(choice);
            if (!kept)
                open = false;
            return;
        }
        // One into a place of the launcher's own (a piece's `into`) steps
        // into it with the card up, as one opening a collection does below,
        // rather than shut it to open the place whole; it's no setting, so
        // nothing is kept as acted (Piece.qml's actions).
        if (choice.into) {
            learnAfterFrame(typed, choice.key);
            trials.picked(choice, typed, held.length);
            choice.run();
            return;
        }
        // One that changes something, or whose outcome takes a while, keeps
        // the launcher, its row saying how it stands now; the right arrow
        // then Return does it and closes (stepRows).
        if (choice.stays) {
            if (keepsOpen(choice)) {
                learn(choice);
                acted = { key: choice.key, typed: typed, depth: held.length };
            }
            choice.run();
            refreshShown();
            return;
        }
        // One that opens a collection steps into it, the launcher kept open.
        if (choice.opens) {
            learnAfterFrame(typed, choice.key);
            trials.picked(choice, typed, held.length);
            into(choice.opens);
            return;
        }
        // The clipboard takes text only from a program holding the keys,
        // so one that acts at once acts before the keys go. They go back
        // to the window in a frame of their own, before the closing's work,
        // which took a paste's keys 91 ms on Joel's machine (2026-11-10):
        // the clipboard's history presses the paste keys once niri says
        // the launcher let go (clipboard/src/main.rs).
        if (choice.now) {
            stayedUp = false;
            ranNow(choice);
            // One that did nothing and said why keeps the launcher, its
            // foot saying so, and is never learned as what was meant. The
            // list is as it was, so what waits on it to settle ends here:
            // left waiting, the act read as lasting until his next key
            // moved a row (#9446's round).
            if (stayedUp) {
                stayedUp = false;
                stayedOver = over === "among";
                settledNow();
                return;
            }
            if (over === "among") {
                wentOver = wentOver.concat([choice]);
                return;
            }
            lettingGo = true;
            Report.say("let go of the keys");
            afterFrame(() => closedAfter(choice));
            return;
        }
        learn(choice);
        // Kept by another row of the same Return, the launcher stays up
        // with that row's why on its foot, and this one runs as it stands.
        if (kept) {
            if (below && choice.below)
                choice.below();
            else
                choice.run();
            return;
        }
        // Said as the foot's other words are, beside the key they follow.
        if (verbOf(choice) === "copy")
            leaveSaying("copied");
        open = false;
        if (below && choice.below)
            choice.below();
        else if (choice.later)
            runOnceGone(choice, true);
        else
            choice.run();
    }

    // A row that acted at once learned, said and closed for, once the frame
    // giving the keys back has been drawn.
    function closedAfter(choice) {
        learn(choice);
        if (verbOf(choice) === "copy")
            leaveSaying("copied");
        open = false;
    }

    // `kept` where another row of the same Return keeps the launcher (run).
    function ranReturn(row, act, kept) {
        if (act.given) {
            ask(act);
            return;
        }
        learn(row);
        // One that changes something where Joel is, as a session's Wake does,
        // keeps the launcher, the row saying how it stands now, as it would
        // from its step in; as does one into a place of the launcher's own.
        if (act.stays || act.into) {
            act.run();
            return;
        }
        if (kept) {
            act.run();
            return;
        }
        open = false;
        if (act.later)
            runOnceGone(act, true);
        else
            act.run();
    }

    // Runs a row that waits for the launcher to be gone, as a screenshot
    // does, once its surface has drawn itself closed and niri has had a
    // moment to show it so. A fixed wait alone let a loaded machine take
    // the screenshot before the closed frame was drawn, the launcher in it
    // (2026-11-03: drawn 1.9 s after it closed). One closed already draws
    // nothing, so it waits that moment alone, and a frame that never comes
    // is waited for a second at most. Every row waiting runs together, so
    // one asked with it shut joins a frame or a moment waited for already
    // and begins neither again (launcher/OnceGone.js).
    function runOnceGone(choice, shown, walkedAs) {
        pending = pending.concat([{ choice, walkedAs: walkedAs ?? null }]);
        const waits = OnceGone.waitsOn(shown, undrawn.running, later.running);
        // Held rows whose moment ended are due no longer: this row begins
        // a wait, which is theirs too, and left due, a let-go ran a row
        // asked with the launcher up before its closed frame. A rule asked
        // whether they stayed due could answer yes only where none is due
        // (two councils, 2026-12-10).
        goneDue = false;
        if (waits === "frame") {
            closedFrame = false;
            later.stop();
            undrawn.restart();
        } else if (waits === "moment") {
            later.start();
        }
    }

    // Whether a frame has begun since the launcher closed. A frame begun
    // before may still be swapped after, the launcher drawn in it, so only
    // a swap once one has begun is the closed frame's.
    property bool closedFrame: false

    Connections {
        target: card.Window.window
        enabled: undrawn.running

        function onAfterAnimating() {
            root.closedFrame = true;
        }

        function onFrameSwapped() {
            if (!root.closedFrame)
                return;
            undrawn.stop();
            later.restart();
        }
    }

    Timer {
        id: undrawn
        interval: 1000
        onTriggered: later.restart()
    }

    Timer {
        id: later
        interval: Theme.motion.short
        onTriggered: {
            if (root.goneHeld)
                root.goneDue = true;
            else
                root.runGone();
        }
    }

    // Whether the rows waiting for the launcher to be gone are held from
    // running, as a case asks (holdGone), and whether their moment ended
    // while they were. A case lays what happens between a row's asking and
    // its run, a launcher opened by chord or a link followed, which the
    // moment's length gave it no time for, and judges no time by it.
    property bool goneHeld: false
    property bool goneDue: false

    // Runs every row waiting for the launcher to be gone, in the order
    // asked.
    function runGone() {
        // Let go before any runs, so one that asks for another to wait
        // in turn keeps it, and each run though one before it threw.
        const waited = pending;
        pending = [];
        goneDue = false;
        Thrown.runEach(waited.map(one => () => {
            if (one.walkedAs === null)
                one.choice.run();
            else
                ranWalkedLater(one.choice, one.walkedAs);
        }), said => console.warn(`launcher: a row run once it was gone threw: ${said}`));
    }

    // A copy closes with nothing else to show it worked, so the card
    // stays drawn a moment past closing, its foot saying "copied" where
    // Return's key was, then leaves as anything leaving does (Joel,
    // 2026-10-26: "copied" as it closes). The keys go back to the window
    // at once, so nothing waits on it.
    property string parting: ""
    property bool fading: false

    // Whether the card is seen: open, or leaving with a parting word. Qt
    // draws a window for any change inside it, clear or hidden alike, so
    // what the card reads live follows only while it's seen, and catches up
    // as it opens. Closed, the foot's facts changing (the time, the lag,
    // the volume) drew the launcher a frame each that nobody saw
    // (2026-11-01).
    readonly property bool cardSeen: cardUp || parting !== ""

    // The steps the last opening took, let go once its card is gone, so
    // the next opening finds home already there: Joel's opening after one
    // closed two steps deep took 224 ms forgetting them, against 109 to
    // 126 after one closed at home (Y2YBTS, 2026-11-10). Each is written
    // only when it holds something, since every write of held sets off
    // every binding that reads it, the same steps or not.
    //
    // Asked to let them stand, as a kept place's fill does of the steps
    // its chord drew (Held.standsOpened), they're kept, and home is the
    // place the next step leaves, as it was when they were emptied first:
    // the place then set over them weighs the foot's room afresh and lets
    // a flash go, as a place opening does, where over its own steps it
    // would do neither.
    function leaveSteps(stand) {
        if (stand === true)
            placeHeld = [];
        else if (held.length > 0)
            held = [];
        if (jumpsBack.length > 0)
            jumpsBack = [];
        if (jumpsAhead.length > 0)
            jumpsAhead = [];
        if (tagsBack.length > 0)
            forgetFollows();
        forgetLetGo();
        prompt.forget();
    }
    // Long enough for the closing frame to be drawn first, so letting the
    // steps go never holds the card on screen.
    Timer {
        id: leavingLater
        interval: 250
        onTriggered: root.leaveSteps()
    }
    onCardSeenChanged: {
        if (!cardSeen)
            leavingLater.restart();
    }

    // What the closed card held, brought up to now as it opens. The
    // bindings holding it follow cardSeen only once the opening's handler
    // is done, and that handler reports what the foot says.
    function footCatchUp() {
        standing.facts = standing.factsNow;
        foot.said = foot.saidNow.footer;
        foot.saidStands = foot.saidNow.stands;
        foot.saidNote = foot.saidNow.note;
        foot.told = foot.toldNow;
    }
    function leaveSaying(word) {
        parting = word;
        fading = false;
        partingLater.restart();
        Report.say(`parted ${word}`);
    }

    // Long enough to read one word, short of where it would linger.
    Timer {
        id: partingLater
        interval: 600
        onTriggered: {
            root.fading = true;
            root.parting = "";
        }
    }

    // What a key says down the socket, a line each: "toggle", or
    // "collection" and a collection's name. Each connection is closed from
    // this end once its line is read, so launcher-say returns at once and
    // Quickshell has no peer's hang-up to warn of.
    SocketServer {
        active: true
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/launcher.sock`
        handler: Socket {
            id: caller

            parser: SplitParser {
                onRead: line => {
                    caller.connected = false;
                    const said = line.trim().split(/\s+/);
                    // launcher-say ends its line with when the chord ran it
                    // (chordAt), which a line from anything else may leave out.
                    const chord = /^@[0-9.]+$/.test(said[said.length - 1] ?? "") ? said.pop()
                        : "";
                    // The talk line is its own surface, not an opening of the launcher's.
                    if (said[0] === "line") {
                        const at = chord === "" ? -1 : Number(chord.slice(1)) * 1000;
                        if (at > 0)
                            root.chordLate(at);
                        talkLine.toggle(at);
                        return;
                    }
                    if (root.waitedOut(chord))
                        return;
                    if (said[0] === "toggle" || said[0] === "collection")
                        root.hisToTell();
                    root.askedToOpen();
                    root.chordHeard(chord);
                    const words = said;
                    if (words[0] === "toggle")
                        root.toggled();
                    else if (words[0] === "collection") {
                        root.toldInto = words.slice(1).join(" ");
                        root.pressed(root.toldInto);
                    }
                    else if (words[0] === "command-line" && words.length >= 3)
                        root.viewerCommandLine(words[1], words[2], words.slice(3).join(" "));
                    else
                        console.warn(`The launcher was told "${line}", which it doesn't know.`);
                    root.askDone();
                }
            }
        }
    }

    IpcHandler {
        target: "launcher"

        function toggle(): void {
            root.hisToTell();
            root.askedToOpen();
            root.toggled();
            root.askDone();
        }

        // Sets how long after an opening a source's catch-up is still the
        // place being made, for the checks, which judge no time: none
        // switches it off, so no case hangs on how soon a builder heard
        // its change, and less than none puts Steady.js's own back. It
        // answers with the bound it went by until now, so a check holds
        // that a shell nobody asked goes by Steady.js's own.
        function makingWithin(ms: int): string {
            if (!Options.reports)
                return "refused";
            const was = Steady.makingBound(root.makingSet());
            root.makingWithin = Math.max(ms, -1);
            return `was ${was}`;
        }

        // Holds every making of the spots where it stands, for a test to
        // open the launcher before a closing's making, as a quick reopening
        // does, and to search before the making ends; let go, it goes on as
        // it would have.
        function holdSpots(held: bool): void {
            // Only where a test reads reports, so nothing in Joel's own
            // session can stall every making unsaid.
            if (!Options.reports)
                return;
            root.spotsHeld = held;
            if (held)
                return;
            const refused = root.spotsRefused;
            root.spotsRefused = false;
            if (root.open || root.opening) {
                if (refused)
                    root.spotsBegin();
            } else if (root.spotsDue || !root.spotsMade) {
                root.spotsMadeClosed();
            }
        }

        // Holds a closing's spots from coming due (spotsLater), for a test
        // to reopen before they do however long its own calls take; let
        // go, ones still waiting come due at once, as their half second
        // has passed. Only where a test reads reports, as holdSpots.
        function holdSpotsLater(held: bool): void {
            if (!Options.reports)
                return;
            root.spotsLaterHeld = held;
            if (held || !spotsLater.running)
                return;
            spotsLater.stop();
            root.spotsMadeClosed();
        }

        // Says a program outside the shell, asked from the launcher, may put
        // a window up for Joel: its app ids, space apart, and how many ms
        // it may take (handing).
        function handsOver(apps: string, patience: int): void {
            root.handsOver(apps.split(" ").filter(app => app !== ""), patience);
        }

        // Opens the launcher into a collection by its provider's name.
        // Puts Super+S's talk line up, or away, its words kept.
        function line(): void {
            talkLine.toggle(-1);
        }

        function collection(name: string): void {
            root.hisToTell();
            root.askedToOpen();
            root.toldInto = name;
            root.chordInto(name);
            root.askDone();
        }

        // Each of the last openings, from its ask to its first frame, as
        // JSON (openingsTimed).
        function openings(): string {
            return JSON.stringify(root.openingsTimed);
        }

        // Each key presented since it opened, from its press and when
        // niri presented it, on the monotonic clock, as JSON.
        function keysPresented(): string {
            return JSON.stringify(root.keysPresented);
        }

        // Each drawer a key brought since it opened, from that key's press
        // and when niri presented it, with the frame it came in, as JSON.
        function drawersPresented(): string {
            return JSON.stringify(root.drawersPresented);
        }

        // Each daemon change shown since it opened, by its place, from its
        // line and when niri presented it, on the monotonic clock, as JSON.
        function updatesPresented(): string {
            return JSON.stringify(root.updatesPresented);
        }

        // The command line over a viewer, by its name, where it is and the
        // name of what it shows.
        function commandLine(viewer: string, where: string, name: string): void {
            root.viewerCommandLine(viewer, where, name);
        }

        // What the launcher shows, or, where reading it threw, what threw,
        // its kind and where but never its message (Held.js's answered).
        function showing(): string {
            return Held.answered(() => root.showing(),
                threw => console.warn(`launcher: showing threw: ${threw}`));
        }

        // The catalogue, every place and action by id, as one line of JSON.
        function list(): string {
            return JSON.stringify(root.catalogue());
        }

        // Does what an id names, or shows it ready when it ends something,
        // saying what it did as JSON.
        function run(id: string): string {
            return JSON.stringify(root.catalogueRun(id, ""));
        }

        // The same, for an action that takes words, such as Talk.
        function runWith(id: string, words: string): string {
            return JSON.stringify(root.catalogueRun(id, words));
        }

        // Opens Agents' talk to a session by its address, its field empty
        // for Joel's words, as Talk on its row does (root's talkTo). The
        // opening is timed as a collection's is, by into.
        function talkTo(address: string): string {
            return JSON.stringify(root.talkTo(address));
        }

        // Goes to a session by its address, its window raised or opened,
        // as Switch on its row does (root's goTo).
        function goTo(address: string): string {
            return JSON.stringify(root.goToCell(address));
        }

        // Opens Agents on a session's Carry Home by its address, selected
        // for Joel's own Return, which alone carries (root's carryTo).
        function carryTo(address: string): string {
            return JSON.stringify(root.carryTo(address));
        }

        // Opens Start New Work's From a Link with a link's words in its
        // field, "words:" before them, and "from:" before the session it
        // came from, as a sprout link asks (root's newWork).
        function newWork(words: string, from: string): string {
            return JSON.stringify(root.newWork(words, from, ""));
        }

        // newWork, for a link that says where its work starts, "on:"
        // before "cloud" or a machine's name. A function of its own, so a
        // link with no `on` keeps calling newWork with two arguments, as
        // qs refuses a call whose count isn't the one declared.
        function newWorkOn(words: string, from: string, on: string): string {
            return JSON.stringify(root.newWork(words, from, on));
        }

        // Opens Agents' Networks on a network's row by its name, selected,
        // as a step in and down to it would (root's showNetwork).
        function network(name: string): string {
            return JSON.stringify(root.showNetwork(name));
        }

        // Opens Machines on a machine's row by its name, selected, its
        // acts a step in (root's showMachine).
        function machine(name: string): string {
            return JSON.stringify(root.showMachine(name));
        }

        // Opens Code on a repository's row by its key, selected, its acts a
        // step in (root's showCode).
        function code(key: string): string {
            return JSON.stringify(root.showCode(key));
        }

        // Opens For You on a look's row by its id, selected, its choices a
        // step in (root's showLook).
        function look(id: string): string {
            return JSON.stringify(root.showLook(id));
        }

        // What a place or a row shows, its drawer and the rows inside it,
        // for `launcher show` in a terminal, as JSON: the path's steps
        // joined by a "\u203a", each a row's name or its steady id, and
        // none for home. Its `reading` says a provider of a row shown is
        // still reading it, as `--json` prints it, and the program asks
        // again while it's true.
        function show(path: string): string {
            return JSON.stringify(root.shownToTerminal(path, false, false));
        }

        // What typing words at the top finds, with the launcher left shut,
        // for `launcher find` in a terminal, as JSON shaped as `show`'s
        // (foundToTerminal).
        function found(words: string): string {
            return JSON.stringify(root.foundToTerminal(words));
        }

        // The same for completion, which wants names alone, so it's read
        // for nothing (shownToTerminal's namesOnly).
        function names(path: string): string {
            return JSON.stringify(root.shownToTerminal(path, false, true));
        }

        // The same, with each row's drawer, for `launcher show --drawers`.
        function drawers(path: string): string {
            return JSON.stringify(root.shownToTerminal(path, true, false));
        }

        // Does what a terminal names, as launcher do asks it.
        function doing(asked: string): string {
            return JSON.stringify(root.doneFromTerminal(asked));
        }

        // Where every word on the card is drawn, for the check that nothing
        // moves without changing.
        function laidOut(): string {
            return root.laidOut();
        }

        // The list's last keeping and the last step back out's, with whose
        // rows each laying spent on, and whether a laying still listens for
        // rows, so the check can say every row a laying drew was tallied,
        // and none after; and the keeping a key's parts hand the trials
        // file, so it can say the file keeps them whole. Apart from laidOut,
        // as these change with every keeping, where nothing drawn may move.
        function keptOut(): string {
            return root.keptOut();
        }

        // Every word on the card or its drawer that broke out of its room,
        // the card, or onto another's (Contained.js), as JSON: none, for the
        // check that no words, however long, escape.
        function contained(): string {
            return JSON.stringify(root.contained());
        }

        // Every text drawn on the card and its drawer, as JSON, for the
        // check to say what drew the words that broke out.
        function drawnTexts(): string {
            return JSON.stringify(root.drawnAll());
        }

        // Every row Return does nothing on, as JSON, for the check.
        function actless(): string {
            return JSON.stringify(root.actless());
        }

        // How many times the search's rows have been joined, for the check
        // that a closed launcher makes nothing of what changes.
        function joined(): string {
            return String(root.choicesJoined);
        }

        // How many lines the shell has read of niri's windows, Niri.qml's
        // and each source's that hears the windows daemon, by name, for the
        // check that the shut shell hears nothing of a window resized.
        function linesHeard(): string {
            const by = { niri: Niri.linesHeard() };
            for (const source of root.sources) {
                if (typeof source.linesHeard === "function")
                    by[source.settings?.name ?? ""] = source.linesHeard();
            }
            return JSON.stringify(by);
        }

        // How many changes a source has said, open or closed, so that check
        // knows the closed launcher heard one before counting what it made.
        function changes(name: string): string {
            return String(root.changesIn[name] ?? 0);
        }

        // How many changes each source has said since the shell started,
        // by its name, for the check that waits for every source to have
        // answered after a start before counting what an opening made.
        function changed(): string {
            return JSON.stringify(root.changesIn);
        }

        // How many searches of what's typed have run, for the check that
        // text typed at once is searched once.
        function searched(): string {
            return String(root.searched);
        }

        // Begin an idle collection on the next input heard while it's open
        // (idleAsked), for the check of a key pressed into one.
        function collectOnNextInput(): void {
            root.idleAsked = true;
        }

        // Hold the idle timer's collections off, or let them come again,
        // for the idle check to grow the chunks and chord into a place
        // with none beginning between (idleHeld); one asked on the next
        // input still begins.
        function holdIdle(held: bool): void {
            root.idleHeld = held;
        }

        // Holds the rows waiting for the launcher to be gone from running,
        // or lets them run, at once where their moment ended while they
        // were held; only a shell that reports takes it, and another says
        // it didn't. It answers with how many wait and whether their moment
        // has ended, so a case lays its next step by what stands.
        function holdGone(hold: bool): string {
            if (!Options.reports) {
                console.info("launcher: holdGone refused, as this shell doesn't report");
                return "refused";
            }
            const waiting = `${root.pending.length} waiting, ${root.goneDue ? "due" : "not due"}`;
            root.goneHeld = hold;
            console.info(`launcher: rows run once it's gone ${hold ? "held" : "let go"}, ${waiting}`);
            if (!hold && root.goneDue)
                root.runGone();
            return `${hold ? "held" : "let go"}, ${waiting}`;
        }

        // Have every arrow's move say what it spent, however quick, or
        // only one that took long again (Arrowed.js's SAID_FROM), so a case
        // reads the launcher's own sentence without making a move slow;
        // only a shell that reports takes it, and another says it didn't.
        // It answers with how long a move now takes to be said, so a case
        // holds that it was set and set back without judging a move's time.
        function arrowsSayEachMove(each: bool): string {
            if (!Options.reports) {
                console.info("launcher: arrowsSayEachMove refused, as this shell doesn't report");
                return "refused";
            }
            root.moving.from = each ? 0 : Arrowed.SAID_FROM;
            return `said from ${root.moving.from} ms`;
        }

        // Have each source a kept opening wakes charge its slice the whole
        // budget, or the time it took again (wakeAlone); only a shell
        // that reports takes it, and another says it didn't.
        function wakeEachAlone(alone: bool): void {
            if (Options.reports)
                root.wakeAlone = alone;
            else
                console.info("launcher: wakeEachAlone refused, as this shell doesn't report");
        }

        // Have three wait on one frame, each given a turn of its own
        // (afterFramesAlone) until the third has run, and report the turn
        // each ran in, counted from this ask, for a check that what waits
        // on a frame is held to its turn's room (afterFramesWithin). By
        // the road "swap" they wait on the launcher's next frame; by any
        // other they're handed over as a swap's handler hands what it
        // heard, so the two after the first run with no frame at all.
        // Only a shell that reports takes it.
        function frameWorkTried(road: string): void {
            if (!Options.reports) {
                console.info("launcher: frameWorkTried refused, as this shell doesn't report");
                return;
            }
            const from = root.afterFramesTurns;
            const ran = [];
            const noted = () => {
                ran.push(root.afterFramesTurns - from);
                if (ran.length < 3)
                    return;
                root.afterFramesAlone = false;
                Report.say(`three that waited on one frame ran in turns ${ran.join(" ")}`);
            };
            root.afterFramesAlone = true;
            if (road === "swap")
                [noted, noted, noted].forEach(then => root.afterFrame(then));
            else
                root.afterFramesWithin([noted, noted, noted]);
        }

        // When each of the last keys, typed or arrowed, was pressed, when
        // the launcher's handler took it, when that handler was done, when
        // the frame it's drawn in began, when that frame's swap began and
        // when it reached the screen, in milliseconds of the monotonic
        // clock, oldest first, a key at each place in all six, its press
        // null if no press made it; how many keys have reached a frame
        // since the shell started; and what the collector ran of the newest.
        // Beside them, for the idle check, the idle collections, each from
        // its start to its end, -1 while it runs (idleCycle); the last
        // opening's first frame; when it was last shown or asked, which
        // counts as heard (idleShown); when its timer last looked; how many
        // keys since the last closing were pressed into one (keysIntoIdle);
        // and the chunks now and where the room was last left.
        function framed(): string {
            const drawn = root.keysFramed.length;
            return JSON.stringify({ timed: root.keysTimed, clock: "monotonic",
                pressed: root.keysPressed.slice(0, drawn),
                heard: root.keysHeard.slice(0, drawn), done: root.keysDone.slice(0, drawn),
                begun: root.keysBegun, rendered: root.keysRendered,
                frames: root.keysFramed, collecting: root.keyCollecting,
                idle: root.idleCycles.concat(root.idleCycle?.end < 0 ? [root.idleCycle] : []),
                shownFirst: root.shownFirst, shown: root.idleShown, ticked: root.idleTicked,
                marked: root.keysIntoIdle, chunks: Heap.standing().chunks,
                chunksFrom: root.idleChunksFrom });
        }

        // How many rows each source has made since the shell started, by
        // its name, and how many times the open launcher has refreshed,
        // how many changes it took as a key's own, the rows Ctrl+]'s looks
        // for where a row lives made (livesMade), and how often the list was
        // composed and how many rows were drawn afresh, for the check that a
        // source nobody sees makes none, the list refreshes no sooner than
        // its pace lets, and an arrow takes no change as its own, composes
        // nothing and draws no row afresh. The last rows each source made
        // (lately) say which a count past its bar was, only where reports
        // are read: a row is said by its key or its name, which may be what
        // Joel searched for or opened, long after the launcher shut, and a
        // shell that doesn't report tells no process of his that.
        function made(): string {
            return JSON.stringify({ rows: root.tallies(), looked: root.tallies("looked"),
                sought: root.tallies("sought"),
                lately: Options.reports ? root.tallies("lately") : {},
                refreshes: root.refreshesDone, paced: root.refreshesPaced,
                keyed: root.refreshesKeyed, walked: root.livesMade, composed: root.rowsMade,
                drawn: root.rowsDrawn, built: root.rowsBuilt });
        }

        // How the search of the source by this name stands with its daemon
        // (Provider's searchState), or null, for a check waiting on its rows
        // to say why they never came. Only where a test reads reports:
        // Programs, Code, Taken and Tabs never end their search as the
        // launcher shuts, so in Joel's own session this said the words he
        // last searched each by, long after, to any process of his.
        function searching(name: string): string {
            if (!Options.reports) {
                console.info("launcher: searching refused, as this shell doesn't report");
                return "refused";
            }
            return JSON.stringify(root.sourcesNamed[name]?.searchState?.() ?? null);
        }

        // The keys of a kind a pick would know now (knowing), for the check
        // that a shut launcher knows a window come since it last made its
        // rows, with none made.
        function known(kind: string): string {
            return JSON.stringify(Object.keys(root.knowing())
                .filter(key => key.startsWith(`${kind}:`)));
        }

        // How many frames the card has drawn since this was first asked,
        // for the check that a launcher left still draws nothing.
        function frames(): string {
            root.framesCounted = true;
            return String(root.framesDrawn);
        }

        // Asks the card for a frame and gives how many it has drawn, for
        // a check that reads words only once a frame has laid them out.
        function drawAFrame(): string {
            root.framesCounted = true;
            card.Window.window.update();
            return String(root.framesDrawn);
        }

        // The spans of the last openings (Traces.qml), oldest first, as
        // JSON: each opening, and each step, back, act and search in it
        // with where its list laid its first row. Each step and act names
        // its row's key and they're kept long past the shut, so both calls
        // say none but where reports are read, as made's lately does; the
        // collector is still sent each opening whole (Traces.qml).
        function traced(): string {
            return Options.reports ? traces.traced() : "[]";
        }

        // One opening's spans alone, as JSON: the one under way, or with
        // none, the last to close. Every span kept runs past 350 KB, which
        // came back cut short.
        function tracedLatest(): string {
            return Options.reports ? traces.tracedLatest() : "[]";
        }
    }

    // Frames drawn, counted only once a check asks, so a launcher in use
    // pays nothing for it.
    property bool framesCounted: false
    property int framesDrawn: 0

    // Every word drawn in an item, the item itself and all inside it, each
    // with where it's drawn on the card: its box's left and top and where
    // its letters start, which an aligned text moves within its box.
    function wordsIn(item, into) {
        if (!item || !item.visible || item.opacity === 0)
            return [];
        const words = [];
        if (typeof item.text === "string" && typeof item.contentWidth === "number"
            && item.text !== "" && item.width > 0) {
            // A mark is drawn back by its glyph's bearing so its ink starts
            // on the mark column (Mark.qml), so where its ink starts is
            // where it stands, not its drawn-back origin.
            const drawn = item.mapToItem(into, 0, 0);
            const at = { x: drawn.x + (typeof item.drawnBack === "number" ? item.drawnBack : 0),
                y: drawn.y };
            const spare = Math.max(0, item.width - item.contentWidth);
            const inset = item.horizontalAlignment === Qt.AlignRight ? spare
                : item.horizontalAlignment === Qt.AlignHCenter ? spare / 2 : 0;
            // How wide it's drawn and whether it's cut, so a test can say
            // where a name is cut held still. A word in a box that clips it,
            // as a selected name reading on is, is cut by that box rather
            // than by an ellipsis, and the box is the room it holds.
            const clipper = item.parent && item.parent.clip ? item.parent : item;
            const box = clipper.mapToItem(into, 0, 0);
            // Styled words, as a side's of items with its dots muted, are
            // said as they read, which their ReadsOn holds as `plain`.
            const styled = item.textFormat === Text.StyledText
                && typeof item.parent?.plain === "string";
            words.push({ text: styled ? item.parent.plain : item.text,
                // And as it's marked up, so a test can say which ink each
                // of its items wears.
                styled: styled ? item.text : "",
                x: Math.round(at.x), y: Math.round(at.y),
                ink: item.color === undefined ? "" : String(item.color),
                starts: Math.round(at.x + inset), width: Math.round(item.width),
                inked: Math.round(item.contentWidth), cut: item.truncated === true
                    || (clipper !== item && item.implicitWidth > clipper.width),
                room: { x: Math.round(box.x), width: Math.round(clipper.width) } });
        }
        for (const child of item.children)
            for (const word of wordsIn(child, into))
                words.push(word);
        return words;
    }

    // Every text drawn in an item and all inside it, as Contained.js judges
    // them: its ink as it's shown on `into`, from where its alignment sets
    // it in its box, cut by every box clipping it but the card's floor, so
    // words that floor cuts still count as broken out; the box it's laid
    // in; and the texts it's laid inside. Clear or hidden texts are drawn
    // nowhere, and neither are those clipped away whole, nor a list's row
    // let go, kept aside or waiting to be destroyed, which Qt culls rather
    // than hides. `trail` names the items it's inside, for a check to say
    // what drew a word that broke out.
    function drawnTexts(item, into, floor, clipped, within, drawn, trail) {
        if (!item || !item.visible || item.opacity === 0 || item.aside === true
            || (item.index === -1 && item.mark !== undefined))
            return drawn;
        const here = (trail ?? "") + "/" + String(item).replace(/\(0x[0-9a-f]+\)/, "")
            .replace(/_QMLTYPE_[0-9]+/, "");
        // A mark says where its glyph's ink stands down its parent
        // (Mark.qml's inkFrom), which a box its face's line tall, and
        // taller than the name's, leaves empty above and below; judged
        // by that box, a whole mark at a list's foot read as cut.
        const marked = typeof item.inkFrom === "number" && typeof item.inkTo === "number"
            && item.inkTo > item.inkFrom && item.parent !== null;
        // A mark is placed from its parent, whose terms its ink is said in
        // and which its own transform doesn't move: a turned mark's half
        // turn (Mark.qml) maps its own top left to about twice its turn's
        // origin, which put its room, its ink and its x that far off.
        const at = marked ? item.parent.mapToItem(into, item.x, item.y)
            : item.mapToItem(into, 0, 0);
        const own = { x: at.x, y: at.y, width: item.width, height: item.height };
        const shows = item.clip && item !== floor
            ? (clipped === null ? own : Contained.shared(clipped, own)) : clipped;
        if (item.clip && item !== floor && shows === null)
            return drawn;
        let holding = within;
        if (typeof item.text === "string" && typeof item.contentWidth === "number"
            && item.text !== "" && !(item.color !== undefined && item.color.a === 0)) {
            // Lines set at a fixed pitch stand on their baselines, their
            // letters from the first's ascent to the last's descent, which
            // the baseline Qt gives already sets where its alignment puts it
            // (Contained.inkedLines); others are as tall as they lay.
            inkFace.font = item.font;
            const fixed = item.lineHeightMode === Text.FixedHeight;
            const lines = Contained.inkedLines({ fixed, lines: item.lineCount,
                pitch: item.lineHeight, baseline: item.baselineOffset,
                ascent: inkFace.ascent, descent: inkFace.descent, tall: item.contentHeight });
            const across = item.width - item.contentWidth;
            const down = item.height - item.contentHeight;
            const aligned = item.verticalAlignment === Qt.AlignBottom ? down
                : item.verticalAlignment === Qt.AlignVCenter ? down / 2 : 0;
            const inkTop = marked ? item.parent.mapToItem(into, 0, item.inkFrom) : null;
            const inkFoot = marked ? item.parent.mapToItem(into, 0, item.inkTo) : null;
            const inked = {
                x: at.x + (item.horizontalAlignment === Qt.AlignRight ? across
                    : item.horizontalAlignment === Qt.AlignHCenter ? across / 2 : 0),
                y: marked ? inkTop.y
                    : at.y + (fixed && item.lineCount > 0 ? lines.top : aligned),
                width: item.contentWidth,
                height: marked ? inkFoot.y - inkTop.y : lines.height
            };
            const ink = shows === null ? inked : Contained.shared(inked, shows);
            if (ink !== null) {
                const id = drawn.length + 1;
                // `cutDown` where a box it's in cut its letters' top or
                // foot, as a list's box cuts a row it holds in part, so a
                // check can say a row was drawn cut from what's drawn
                // rather than from the rule that placed it.
                drawn.push({ id, ink, room: own, within, from: here,
                    cutDown: ink.height < inked.height - 0.5,
                    said: item.text.replace(/\s+/g, " ").slice(0, 60) });
                holding = within.concat([id]);
            }
        }
        for (const child of item.children)
            drawnTexts(child, into, floor, shows, holding, drawn, here);
        return drawn;
    }

    // Every text drawn on the card and its drawer, as drawnTexts finds it,
    // for a check to say what drew the words that broke out.
    // The face of the text drawnTexts is reading, for its ascent and
    // descent, which a Text doesn't say.
    readonly property FontMetrics inkFace: FontMetrics {}

    function drawnAll() {
        return [card, drawerCard].filter(each => each.visible && each.opacity !== 0)
            .map(each => drawnTexts(each, each, each.floor ?? null, null, [], [], ""));
    }

    // The words on the card, and on its drawer while it's out, that broke
    // out (Contained.js), each judged in its own box. The drawer is a
    // floating surface of its own rather than a card, with no floor.
    function contained() {
        const found = [];
        for (const each of [card, drawerCard]) {
            if (!each.visible || each.opacity === 0)
                continue;
            const box = { x: 0, y: 0, width: each.width, height: each.height };
            for (const fault of Contained.faults(
                drawnTexts(each, each, each.floor ?? null, null, [], [], ""), box))
                found.push(fault);
        }
        return found;
    }

    // Where the card's words are, as JSON: the field's, the foot's, and each
    // row's shown, with what the row is and how it reads, so a test can say
    // a row that reads the same was drawn in the same place (Joel,
    // 2026-10-25: "text alignment and shit constantly shifting around").
    // The keepings' tallies are keptOut's, apart from this.
    function laidOut() {
        const rows = [];
        for (let at = 0; at < root.matches.length; at += 1) {
            const drawn = list.itemAtIndex(at);
            const row = root.matches[at];
            if (drawn && drawn.visible)
                rows.push({ at, is: Rank.identity(row), selected: at === root.current,
                    depth: row.depth ?? 0,
                    reads: [row.name, row.count ?? "", row.side ?? "", root.kindOf(row)]
                        .join(" \u00b7 "), words: wordsIn(drawn, card),
                    // Its band, its own room a gap above it aside.
                    band: Math.round(drawn.mapToItem(card, 0, drawn.height - root.rowTall).y),
                    // Whether its name is what was found, and the name's
                    // letters washed beneath, a run each, as many as its
                    // wash draws: a cut name's last may not.
                    byName: !row.byWord && !row.answered,
                    washed: drawn.drawnRow.finds.slice(0, drawn.drawnRow.washed.length)
                        .map(run => row.name.slice(run[0], run[1])),
                    // How many times its cut words have read on since it
                    // was selected (Choice.qml's readsDone).
                    readsDone: drawn.drawnRow.readsDone });
        }
        // Where the selection is drawn, and where its row is, so a test can
        // say it's drawn on its row.
        const chosen = list.itemAtIndex(root.current);
        const ground = picked.mapToItem(card, 0, 0);
        const selection = !picked.visible || !chosen ? null : {
            y: Math.round(ground.y),
            x: Math.round(ground.x), width: Math.round(picked.width),
            height: Math.round(picked.height), ink: String(picked.color),
            // Where its row's ground would stand, its band's top.
            row: Math.round(chosen.mapToItem(card, 0, chosen.height - root.rowTall).y)
        };
        // Where the first row is drawn below the top of the list, so a test
        // can say a list shown from its start leaves no space above it:
        // 0 there, less once scrolled, and null when it isn't drawn.
        const first = list.itemAtIndex(0);
        const firstAt = first ? Math.round(first.y - list.contentY) : null;
        // The command line's words while it's open, and its menu's, so a
        // test can say where the line stands and where its lines start;
        // and the gutter's numbers, so it can say where they stand.
        // The frame's inside across, and the hairlines' tops, so a test can
        // say where a ground meets them. And how far past the view the list
        // builds rows ahead, and how many it holds, so a test can say a
        // step drew only the rows in reach rather than every one; and how
        // many fact rows the drawer has made and how many it holds, so it
        // can say an arrow keeps them; and how the last step back out laid
        // out its rows (steppedLast), so it can say the step split them,
        // whatever kept them since; and the rows its sources made while it
        // was held (stepHolding), so it can say the line names them.
        const inside = listBox.mapToItem(card, 0, 0);
        return JSON.stringify({ typed: root.typed, field: wordsIn(prompt, card),
            numbers: wordsIn(rowsGutter, card), rowTall: root.rowTall,
            inside: { x: Math.round(inside.x), width: Math.round(listBox.width),
                y: Math.round(inside.y), height: Math.round(listBox.height) },
            hairlines: [headLine, footLine].map(line => ({
                y: Math.round(line.mapToItem(card, 0, 0).y), height: line.height,
                ink: String(line.color) })),
            foot: wordsIn(foot, card), rows, selection, made: root.rowsMade,
            drawn: root.rowsDrawn, built: root.rowsBuilt, stepFits: root.stepFits,
            stepHolding: root.stepHolding,
            factsMade: drawerCard.factsMade,
            factsHeld: drawerCard.facts.length, widthsAsked: drawerCard.widths.asked,
            widthsMade: drawerCard.widths.made,
            ahead: list.cacheBuffer, listed: list.count, firstAt, stepped: list.steppedLast,
            line: wordsIn(commandLoader.item, card),
            lines: wordsIn(commandRows, card) });
    }

    // The list's last keeping, its last step back out's and the last key's
    // parts', for keptOut.
    function keptOut() {
        return JSON.stringify({ kept: list.keptLast, stepped: list.steppedKept,
            composed: root.composeParts?.kept ?? null, tallying: list.laidBy !== null });
    }

    // The drawer beside the card (Drawer.qml): what the selected row shows
    // beyond its line, its own or one made of the picture and the whole
    // words it has. It's out only while the selected row is a thing and the
    // drawer says something the row doesn't, the same at home, in a search
    // and in every place; a switch, a choice and a bare act have none, an
    // act with an outcome has its own (`thing: true` and a `drawer`), and a
    // place's names what it holds (drawable) (VKCF3Z, 2026-10-29, after
    // Joel's "shows when it's not needed, and only shows in certain
    // places"; dae7fb67). Between two rows that both have one it stays, and what it
    // shows changes in place; onto a row without one, or from one, it fades
    // only once the selection has rested, so holding an arrow never
    // flickers it. `told`, where given, is told as `unread` of a drawer
    // read as it's first asked for, a turn later, that isn't in yet (the
    // row's `drawerUnread`, as a keyboard's), so a terminal asks again.
    function drawerOf(row, told, bare) {
        if (!drawable(row))
            return null;
        const own = typeof row.drawer === "function" ? row.drawer()
            : row.drawer ?? heldDrawer(row);
        if (told && typeof row.drawerUnread === "function" && row.drawerUnread())
            told.unread = true;
        const drawer = own ? own : Showing.composed(row);
        // One that would only repeat its row is never shown (Showing.adds);
        // one shown lists its row's acts and their keys (Showing.acted),
        // but not `bare`, as drawerWanted asks it (drawerActed).
        if (!Showing.adds(drawer, row))
            return null;
        if (bare)
            return Object.assign({}, drawer, { actsToCome: true });
        return actsListed(row) ? Showing.acted(drawer, row) : drawer;
    }

    // The drawer wanted with its row's acts, filled as it's shown rather
    // than in drawerWanted: a row's acts are made by asking its verbs, and
    // making them inside that binding read and wrote what it hangs on, a
    // binding loop. Only a row's own drawer is filled, never a command's
    // or a listing's plate.
    function drawerActed(wanted) {
        return wanted?.actsToCome === true && actsListed(drawerRow)
            ? Showing.acted(wanted, drawerRow) : wanted;
    }

    // Whether a row's verbs are its acts: a place's, and a row whose
    // Return steps into what it holds, are the rows inside it, which its
    // drawer names as what it holds, and asking them made a place's every
    // row as the drawer came (For You's, opening-on-niri's made rows).
    function actsListed(row) {
        return !!row && !row.opens && !row.category && !Array.isArray(row.heldNames)
            && verbOf(row) !== "more";
    }

    // Whether a row has a drawer: a thing, a plated row such as Now at
    // home, or a place, whose drawer names what it holds (PlaceRow.js), its
    // row saying nothing after its name, so one key onto it shows what's
    // inside (VKCF3Z, dae7fb67), a Recent or an Unread inside another
    // place included (heldDrawer). A place stays no thing (detailed).
    function drawable(row) {
        return detailed(row) || row?.plated === true
            || (!!(row?.opens || row?.category) && !!row.drawer)
            || (Array.isArray(row?.heldNames) && row.heldNames.length > 0);
    }

    // The drawer of a place inside another, a Recent or an Unread, which
    // gives the names of what it holds as `heldNames` rather than after
    // its name: a place's, with the same eyebrow, since whose it is is
    // the head's path above it (VKCF3Z, dafc2199). Null for any other row.
    function heldDrawer(row) {
        const names = row?.heldNames;
        return Array.isArray(names) ? PlaceRow.drawer(row.name, names, placeSaid) : null;
    }

    // Whether a row is a thing with details, by its kind rather than by
    // what it happens to hold, so the drawer stays out between two things
    // that each have more to say (VKCF3Z, 2026-10-29). A thing's maker says so with `thing`, as each
    // provider's maker of a program, a session, a device and the rest
    // does; a drawer composed for a row never makes it one, or the rule
    // would go by content again. A component's row (a mail, a meeting, a file, a person, a document)
    // is one by its kind, made by it or keyed as one; a value is one only
    // while it has a history, its graph a spark. An act, a switch, a
    // choice, a place and a plain value have none.
    function detailed(row) {
        if (!row || row.opens || row.category)
            return false;
        if (row.thing === true || !!row.component)
            return true;
        if (row.graph?.shape === "spark")
            return true;
        return components.some(one => one.keyed.test(row.key ?? ""));
    }

    // What the selected row has for the drawer, or null: typed to nothing,
    // nothing is selected, and it has none.
    readonly property var drawerWanted: {
        // Asked again each minute it's out, so what it works out from the
        // clock ("2 min ago", a Last) says the time it's read at rather
        // than when it came (Joel, 2026-11-11 20:28: "we also need to make
        // sure that its content is live updated").
        void drawerMinute.turned;
        return !open ? null : listing ? listedPlate
            : commandPlate(commandLoader.item?.chosenLine ?? null)
                ?? (drawerRow ? drawerOf(drawerRow, undefined, true) : null);
    }
    // A minute turning while a drawer is out, and only then: shut or with
    // no drawer it wakes nothing (plan item 12's shut bars).
    Timer {
        id: drawerMinute
        property int turned: 0
        running: root.open && root.drawerOut
        repeat: true
        // To the minute's turn, as the clock's rows turn with it.
        interval: 60000
        onRunningChanged: {
            if (running)
                interval = 60000 - Date.now() % 60000;
        }
        onTriggered: {
            turned += 1;
            interval = 60000 - Date.now() % 60000;
        }
    }
    // The row the drawer is made for: the selection, in the frame after the
    // key's own, so a key's frame draws its highlight and never waits on a
    // drawer being made, and a held arrow's once it's let go, so a walk
    // down the rows makes none on the way (VKCF3Z, 2026-11-11). Made on
    // the key's path, a session's or a program's drawer took 56 to 122 ms a
    // key in a VM (WENUOW, 2026-11-09), and Joel: "the highlight doesn't
    // always perfectly match my keyboard interactions" (2026-11-08). It
    // followed after a 50 ms wait, which with the 150 ms rest after kept
    // the drawer 200 ms and more behind his key against his 50 ms bar.
    // Closed, it's let go at once. One whose kind made cheaply of late comes
    // in the key's own frame instead (Pacing.js's drawerJoinsKey), unless
    // letters still come: then a drawer out of a kind that cheap follows
    // in the frame after each letter, and any other waits for them to
    // rest (Pacing.drawerRestsForLetters).
    property var drawerRow: null
    // Whether a follow waits for the next frame, so keys handled before one
    // comes follow once, for where they left the selection.
    property bool drawerFollowDue: false
    // How long each kind of drawer, by its place and row, took to make of late, by
    // which one out comes in its key's own frame where its kind is cheap
    // (Pacing.js's drawerJoinsKey), and whether the one followed last did.
    // Kept while shut, as the cost is the place's and not the opening's,
    // so the first key of the next opening is decided from evidence too.
    property var drawerMakings: ({})
    property bool drawerJoined: false
    // The makings, kept across the shell's restarts (launcher/Makings.js),
    // read as it starts and written as the launcher shuts having made a
    // drawer since, off the shell's thread. One write goes at a time, and
    // one wanted while another goes follows it with the makings as they
    // are then, as Drafts writes its own, so an older write never lands
    // last. Nothing is written as the shell stops: a switch restarts it
    // well after the launcher shut, so at most an open launcher's lesson
    // is lost.
    property bool drawerMakingsMoved: false
    onDrawerMakingsChanged: drawerMakingsMoved = true
    property bool drawerMakingsWriting: false
    property bool drawerMakingsWanted: false
    FileView {
        id: drawerMakingsFile
        path: Quickshell.statePath("launcher-drawers.json")
        blockLoading: true
        blockWrites: false
        printErrors: false
        Component.onCompleted: root.drawerMakingsRead(text())
        onSaved: root.drawerMakingsWritten()
        onSaveFailed: error => {
            root.drawerMakingsFailed(error);
            root.drawerMakingsWritten();
        }
    }
    // A file there but unreadable is said, and the launcher starts afresh;
    // the next write replaces it.
    function drawerMakingsRead(text) {
        const read = Makings.read(text);
        if (read === null)
            console.warn("launcher: couldn't read launcher-drawers.json, how long drawers took,"
                + " as JSON kinds of lists, so it starts afresh");
        drawerMakings = Makings.joined(read ?? {}, drawerMakings);
        drawerMakingsMoved = false;
    }
    function drawerMakingsKeep() {
        if (!drawerMakingsMoved)
            return;
        if (drawerMakingsWriting) {
            drawerMakingsWanted = true;
            return;
        }
        drawerMakingsMoved = false;
        drawerMakingsWanted = false;
        // What the file already holds is never written again, as Drafts
        // doesn't: FileView says no saved for it, which would leave every
        // write after it waiting.
        const text = JSON.stringify(drawerMakings);
        if (text === drawerMakingsFile.text())
            return;
        drawerMakingsWriting = true;
        drawerMakingsFile.setText(text);
    }
    function drawerMakingsWritten() {
        drawerMakingsWriting = false;
        if (drawerMakingsWanted)
            drawerMakingsKeep();
    }
    // Said once a shell, since each shutting would say it again.
    property bool drawerMakingsFailSaid: false
    function drawerMakingsFailed(error) {
        if (drawerMakingsFailSaid)
            return;
        drawerMakingsFailSaid = true;
        const why = FileViewError.toString(error);
        console.warn(`launcher: couldn't keep how long drawers took: ${why}`);
    }
    function drawerPlaceOf(row) {
        return row?.from?.settings?.name ?? "home";
    }
    function drawerKindOf(row) {
        return Pacing.drawerKind(drawerPlaceOf(row), row);
    }
    // When the key that selected the row the drawer is for was pressed, on
    // KeyTimes's clock, or 0 where no key did, as when a daemon's rows move
    // the selection, so each drawer is timed from Joel's key to the screen
    // as a key is (Joel, 2026-11-11 20:28: "the drawer in the launcher and
    // its time to appear needs to be kept to the same performance
    // requirements as everything else"). A drawer made again for the same
    // row, as one out is when its row changes, isn't from the key. An
    // arrow's is from when it was heard where it came with no press time
    // (arrowed).
    property real drawerKeyAt: 0
    // Whether the drawer followed last is served apart and wasn't told yet,
    // so it's timed from its key as it comes, a round trip on, rather than
    // never (VKCF3Z, 2026-11-12, bcbe9a24).
    property bool drawerAwaited: false
    // When the launcher last shut, on KeyTimes's clock, or 0 where it never
    // has, so no drawer is timed from a key another opening heard
    // (Presented.drawerKeyed).
    property real drawerShutAt: 0
    function drawerUnread(row) {
        return typeof row?.drawerUnread === "function" && row.drawerUnread();
    }
    // The row the selection has rested on (Pacing.selectionRest), or null
    // while it moves, so what a place there holds watches its daemon ahead
    // of a step in (Seen.js) and the step's own frame says how it stands.
    // The same row told again by its daemon, selected anew, keeps resting,
    // so its watch never stops and starts on each telling.
    property var restsOn: null
    function selectionMoved() {
        if (open && selected !== null && restsOn !== null
            && (selected.key ?? "") !== "" && selected.key === restsOn.key) {
            restsOn = selected;
            return;
        }
        // Set only as it changes, so an arrow while nothing rests asks
        // nothing of every provider's Seen.seen again.
        if (restsOn !== null)
            restsOn = null;
        if (open && selected !== null)
            selectionResting.restart();
        else
            selectionResting.stop();
    }
    Timer {
        id: selectionResting
        interval: Pacing.selectionRest()
        onTriggered: root.restsOn = root.open ? root.selected : null
    }
    onSelectedChanged: {
        const following = KeyTimes.now();
        selectionMoved();
        // A row its daemon tells again while its drawer is still to follow,
        // or still to come, is selected anew with no key being handled, and
        // keeps the key that reached it: Every Count, told each second, lost
        // 2 of 131 drawers' times in the lab (2026-11-12).
        drawerRested = 0;
        drawerAfterLetter = false;
        const keyed = movingFrom > 0 ? movingFrom : KeyTimes.pressed();
        if (keyed > 0 || !(drawerFollowDue || drawerAwaited))
            drawerKeyAt = keyed;
        // Once the event that selected it has run, since a step selects
        // its first row and again the row its arriving rows put first, and
        // the first read was thrown away: 4 to 7 ms a step into Desktop in
        // the loaded test machine (2026-11-10).
        Qt.callLater(root.readSelectedActions);
        if (!open || selected === null) {
            drawerFollowDue = false;
            drawerRow = selected;
        } else if (!prompt.keyHeld && Pacing.lettersComing(lettersAt, KeyTimes.now())) {
            // While letters still come, a drawer of a dear kind, or one
            // not yet made, waits until they rest rather than holding the
            // next one; the key's own frame goes on without it
            // (Pacing.typingRests). A cheap one follows in the frame after
            // the letter's, never in it, since up to 13 ms on
            // every letter would be the letters' cost
            // (Pacing.drawerRestsForLetters).
            // One not out yet rests too, since coming out costs more than
            // the makings, timed only for drawers already out, measure.
            drawerJoined = false;
            if (!drawerOut
                || Pacing.drawerRestsForLetters(drawerMakings, drawerKindOf(selected))) {
                drawerFollowDue = false;
                lettersResting.restart();
                afterFrame(drawerWaits);
            } else if (!drawerFollowDue) {
                drawerFollowDue = true;
                afterFrame(drawerFollowOrRest);
            }
        } else if (!prompt.keyHeld && drawerOut
            && Pacing.drawerJoinsKey(drawerMakings, drawerKindOf(selected), prompt.keyHeld)) {
            drawerFollowDue = false;
            drawerJoined = true;
            const making = KeyTimes.now();
            drawerFollow();
            drawerJoining += KeyTimes.now() - making;
        } else if (!prompt.keyHeld && !drawerFollowDue) {
            drawerFollowDue = true;
            drawerJoined = false;
            afterFrame(drawerFollowOrRest);
        } else if (prompt.keyHeld) {
            afterFrame(drawerWaits);
        }
        Arrowed.spent(moving.move, "following", following, KeyTimes.now());
    }
    // While letters rest or an arrow's held, the drawer out names the row
    // selected by only its name and kind, its body empty until it's made:
    // the row before's drawer beside the new highlight spoke of the wrong
    // thing for a whole word (VKCF3Z, c842849d). It's set in the frame
    // after the key's, as a drawer follows, and stays where it is. A row
    // each letter makes again keeps its drawer rather than flickering.
    function drawerWaits() {
        if (!open || !drawerOut || !drawerWaitsOn())
            return;
        drawerShows = { eyebrow: kindOf(selected), title: selected.name ?? "", waits: true };
        // Said for the desktop test, which judges what the drawer out names
        // while the letters rest by this rather than by a showing, made a
        // turn later, which a drawer following first leaves unsaid.
        Report.say(`drawer waits on ${selected.key ?? ""}, titled ${drawerShows.title}`);
    }
    // Whether the drawer's row is another than the one selected while the
    // letters rest or an arrow's held, and the drawer is a row's.
    function drawerWaitsOn() {
        if (selected === null || drawerRow === selected
            || !(prompt.keyHeld || lettersResting.running) || !drawerOfRows())
            return false;
        return (selected.key ?? "") === "" || drawerRow?.key !== selected.key;
    }
    // Whether the drawer is its row's, rather than a listing's plate or a
    // command's.
    function drawerOfRows() {
        return !listing && commandPlate(commandLoader.item?.chosenLine ?? null) === null;
    }
    // A drawer that waited on a row it came back to shows its own again.
    function drawerUnwaits() {
        if (drawerShows?.waits === true)
            drawerShows = drawerWanted === null ? null : drawerActed(drawerWanted);
    }
    // When the last letter was typed, on KeyTimes's clock, and pressed, so
    // a drawer that rested for the letters is timed from the last of them.
    // An arrow sets it back to 0.
    property real lettersAt: 0
    property real lettersPressed: 0
    // How long the drawer following now rested for the letters, said
    // apart from its making in its line (Pacing.drawerCame).
    property real drawerRested: 0
    // Whether the drawer following now followed its letter, cheap enough
    // not to rest, said apart in its line too.
    property bool drawerAfterLetter: false
    function lettersTyped() {
        // Said for the desktop test, which judges only letters that came
        // quicker than the rest: a loaded builder spaced wtype's letters
        // past it, and the drawers that rested between them failed it
        // (Y2YBTS, 2026-11-14, ed99cdc6 and 5dc9f833).
        const typed = KeyTimes.now();
        Report.say(`letter typed ${Math.round(typed - lettersAt)} ms after the one before, `
            + `resting ${Pacing.lettersRest()}`);
        lettersAt = typed;
        const pressed = KeyTimes.pressed();
        lettersPressed = pressed > 0 ? pressed : lettersAt;
        if (lettersResting.running)
            lettersResting.restart();
    }
    Timer {
        id: lettersResting
        interval: Pacing.lettersRest()
        onTriggered: root.drawerAfterLetters()
    }
    // A letter's own row can be selected as its text changes, before the
    // field says a letter came, so whether letters still come is asked
    // again once its frame is begun.
    function drawerFollowOrRest() {
        // A letter since, whose drawer rests, or a follow since, has taken
        // it over, so a dear row a letter reached in the meantime is never
        // made here.
        if (!drawerFollowDue)
            return;
        const typing = !prompt.keyHeld && Pacing.lettersComing(lettersAt, KeyTimes.now());
        if (typing && (!drawerOut
            || Pacing.drawerRestsForLetters(drawerMakings, drawerKindOf(selected)))) {
            drawerFollowDue = false;
            lettersResting.restart();
            drawerWaits();
            return;
        }
        // Said for the desktop test, which takes a drawer made between
        // letters only from a kind the shell judged cheap.
        if (typing && open && selected !== null && drawerRow !== selected) {
            drawerAfterLetter = true;
            Report.say(`letter's drawer is cheap: ${selected.key ?? ""}`);
        }
        drawerFollow();
    }
    function drawerAfterLetters() {
        if (!open || prompt.keyHeld || lettersAt === 0)
            return;
        if (drawerRow === selected) {
            drawerUnwaits();
            return;
        }
        drawerRested = KeyTimes.now() - lettersAt;
        if (drawerKeyAt > 0)
            drawerKeyAt = lettersPressed;
        drawerFollow();
    }
    function drawerFollow() {
        drawerFollowDue = false;
        if (open && !prompt.keyHeld && drawerRow === selected)
            drawerUnwaits();
        if (!open || prompt.keyHeld || drawerRow === selected)
            return;
        const began = KeyTimes.now();
        const was = drawerShows;
        const out = drawerOut;
        drawerSplit = null;
        drawerRow = selected;
        drawerAsked = Math.round(KeyTimes.now() - began);
        drawerAskedFor = drawerRow;
        // A row with none keeps no key for a drawer its row brings later,
        // but one whose drawer apart is still to come keeps it.
        drawerAwaited = drawerWanted === null && drawerUnread(drawerRow);
        if (drawerWanted === null && !drawerAwaited)
            drawerKeyAt = 0;
        // A drawer already out is made again for the row at once; one
        // coming out is made as it settles.
        // Learnt here, it isn't learnt again as the drawer settles.
        if (out && drawerShows !== was) {
            drawerMakings = Pacing.drawerMade(drawerMakings, drawerKindOf(drawerRow),
                drawerAsked);
            drawerAskedFor = null;
            drawerMade(began, drawerAsked);
        }
        Report.say(`drawer follows ${selected?.key ?? ""}`);
    }
    // A held arrow let go: its drawer follows at once, timed from the
    // release, which is when Joel's walk ended.
    function drawerLetGo() {
        if (open && drawerRow === selected)
            drawerUnwaits();
        if (!open || drawerRow === selected)
            return;
        const pressed = KeyTimes.pressed();
        drawerKeyAt = pressed > 0 ? pressed : KeyTimes.now();
        drawerJoined = false;
        drawerFollow();
    }
    // How long working out the drawer's row's drawer took when it was last
    // followed, which a drawer that comes out after resting made first.
    property int drawerAsked: 0
    // The row drawerAsked was timed for, so a drawer settling on another
    // never learns it as its own.
    property var drawerAskedFor: null
    // The drawer last drawn and timed, by its row's key, and how many have
    // been, for the check that times each place's drawer under load; the
    // journal says only those slow enough to feel. It's set anew, once a
    // drawer, so what the launcher shows is said again with it.
    property var drawerTimedLast: ({
        key: "", took: 0, making: 0, waiting: 0, drawing: 0, count: 0
    })
    // Times a drawer from the work begun for it, at `began` on KeyTimes's
    // clock, which keys and openings are timed by and setting the wall clock
    // never moves, to the first frame begun after, as a key is timed, and
    // `making` ms of it the launcher's own. Slow ones are said beside the
    // keys' lines in the journal (Trials.qml's drawerTimed). It's made off
    // the key's path, so the keys' own times never held it, but for one of
    // a kind cheap of late, made in the key's handler (drawerJoinsKey). One whose
    // launcher closes before its frame isn't timed, its frame never coming.
    // One a key brought is timed too from that key to the frame niri
    // presented with it, said as it's presented and by its place as the
    // launcher closes (Presented.js), as a daemon's change is.
    function drawerMade(began, making, cameAs) {
        if (!open)
            return;
        // A place's own answers, as Network's Address, carry no key and
        // a command row no source, so they're named by their name, or as
        // an answer with reports off (Presented.rowShown), and the place
        // held: each was said as `drawer for ""`, in home.
        const key = drawerRow?.key || drawerRow?.name || "";
        // What a source wrote, a window's title or a row's name, kept out
        // of every line this says, as a key's is, unless reports are on;
        // the report itself keeps the key whole.
        const said = Presented.rowShown(drawerRow, Options.reports);
        const made = KeyTimes.now();
        const came = cameAs ?? Pacing.drawerCame(drawerJoined, drawerRested, drawerAfterLetter);
        drawerRested = 0;
        drawerAfterLetter = false;
        const split = drawerSplit;
        drawerSplit = null;
        // Timed only from a key of this opening pressed shortly before, as a
        // drawer awaited can come minutes on or in a later opening, while
        // its key is kept.
        const from = Presented.drawerKeyed(drawerKeyAt, drawerShutAt, made);
        const presenting = from > 0 ? { key: said, from, followed: began,
            place: drawerRow?.from?.settings?.name ?? held[0]?.row?.category?.id ?? "home",
            came } : null;
        drawerKeyAt = 0;
        if (presenting !== null) {
            presentedAwait(presenting.from, (at, answered) => {
                // The screen it was shown on and niri's frame there, as a
                // key's, so a drawer docked to a 60 Hz screen reads as that.
                const one = Object.assign(presenting, { at,
                    swapped: root.swappedOf(presenting.frame),
                    screen: root.screenHere?.name ?? "",
                    refresh: root.refreshOf(answered) });
                root.drawersPresented = root.drawersPresented.concat([one]).slice(-keysKept);
                console.info(Presented.drawerSaid(one));
            });
        }
        // Begun last, so nothing that throws above leaves it listening.
        const framing = drawerFraming();
        afterFrame((begun, frame, heard, carried) => {
            const ran = root.drawerFramed(framing);
            if (presenting !== null && begun !== undefined)
                Object.assign(presenting, { begun, frame });
            if (!root.open)
                return;
            // One its swap's turn had no room for ends its clock where
            // that swap was heard: it was drawn by then, and the turns it
            // waited since are no part of its frame.
            const now = carried && heard !== undefined ? heard : KeyTimes.now();
            const took = Math.round(now - began);
            // Only a slow drawer has the rest worked out, and first, so
            // nothing done here after is counted as its thread's.
            const slow = DrawerSaid.past(took, () => root.drawerSlow(
                { frame, begun, heard, made, now }, ran, framing.clocks));
            const waiting = Math.round(begun - made);
            const drawing = Math.round(now - begun);
            root.drawerTimedLast = {
                key, took, making, waiting, drawing, came,
                count: root.drawerTimedLast.count + 1
            };
            trials.drawerTimed(said, took,
                Object.assign({ making, split, waiting, drawing, came }, slow));
        });
    }
    // The named work run while a drawer waits for its frame, `{ name, from,
    // to }` as an opening's (feltSpans), so a slow one says what ran after
    // its making: Joel's two drawers inside Start New Work took 864 and 820
    // ms "drawing it", with nothing made and nothing waited for, and the
    // line named none of it (2026-12-06). Null while none waits, so nothing
    // is noted for it; the newest drawer's alone, so one made before
    // another's frame says what it had by then; and no more than
    // DrawerSaid.takes lets in, as a frame may be long coming. Nothing
    // binds to its spans, so they're added in place.
    property var drawerSpans: null
    // A drawer begins its wait for its frame: its spans, the daemons' lines
    // heard meanwhile, noted beside the opening's (Hearing.besideBegun), and
    // the thread's clocks. Where nothing listened the frame noted is a
    // fresh one, as an opening's and a held key's are (Awaited.frameHeld),
    // or what a frame laid out while none listened would be said as its.
    function drawerFraming() {
        feltFrame = Awaited.frameHeld(feltFrame, spansHeard);
        const spans = [];
        drawerSpans = spans;
        return { spans, lines: Hearing.besideBegun(), clocks: threadNow() };
    }
    // Its wait over, at its frame or as the launcher shut: what ran in it,
    // the launcher's own spans and the daemons' lines heard.
    function drawerFramed(framing) {
        if (drawerSpans === framing.spans)
            drawerSpans = null;
        return framing.spans.concat(Hearing.besideEnded(framing.lines));
    }
    // What a slow drawer's line says past its parts (DrawerSaid.slow): its
    // frame's drawing apart, as a key's is, to now, so the three add up
    // to the drawing it says; what ran from its making to now by name;
    // and what the thread did meanwhile, its clocks read before the rest
    // is worked out, so that working out is no part of it. "What else its
    // swap told" there is what the swap ran before this drawer's
    // callback, the frame's keys, its acts and whatever else waited on it,
    // which "drawing it" has always held.
    function drawerSlow(at, ran, clocks) {
        const thread = Thread.spent(clocks, threadNow());
        return DrawerSaid.slow(at, ran, frameSplit(at, at.now), thread);
    }
    property bool drawerOut: false
    // A drawer put away ends the time it was read for (Trials.qml).
    onDrawerOutChanged: {
        if (!drawerOut)
            trials.drawer(false);
    }
    property var drawerShows: null
    onDrawerWantedChanged: {
        if (!open) {
            drawerResting.stop();
            lettersResting.stop();
            drawerRested = 0;
            drawerOut = false;
            if (drawerShows?.waits === true)
                drawerShows = null;
        } else if (drawerOut && drawerWanted !== null && drawerShows?.waits === true
            && drawerRow !== selected) {
            // Its row's drawer told again while it waits on another row is
            // shown once it follows.
            drawerResting.stop();
        } else if (drawerOut && drawerWanted !== null) {
            drawerResting.stop();
            drawerShown(false);
            if (drawerAwaited) {
                drawerAwaited = false;
                drawerMade(KeyTimes.now(), 0, "a round trip after its row");
            }
        } else if (drawerWanted !== null && drawerKeyAt > 0) {
            // One a key brought comes with the row it followed, unrested:
            // only its going rests, so walking past rows with none to
            // rows with one never flickers it in and out (VKCF3Z).
            drawerResting.stop();
            Qt.callLater(root.drawerSettled);
        } else {
            drawerResting.restart();
        }
    }
    // Whether two drawers are the same moment's plate, saying the same:
    // home is made again on every refresh, and the plate kept rather than
    // set again keeps its groups rather than remaking them. Its time
    // counts on by itself.
    function sameMoment(shows, wanted) {
        return shows?.now === true && wanted?.now === true
            && JSON.stringify(shows) === JSON.stringify(wanted);
    }
    function drawerSettled() {
        drawerAwaited = false;
        // One the row before brought stays in while another's selected and
        // the letters rest, rather than coming out beside it.
        if (!drawerOut && drawerWaitsOn())
            return;
        const began = KeyTimes.now();
        drawerOut = drawerWanted !== null;
        if (!drawerOut)
            return;
        trials.drawer(true);
        drawerShown(true);
        // Timed with what working out its row's drawer took as it was
        // followed, but not the rest between, which is the drawer's pace.
        // Its making is learnt as a followed one's is, working out its row's
        // drawer alone and not its coming out, or a kind first reached with
        // no drawer out would never come in its key's frame.
        // Learnt once a follow, so a later settle on the same row, its
        // drawer put away and brought out again, adds no copy of it.
        if (drawerAskedFor === drawerRow) {
            drawerMakings = Pacing.drawerMade(drawerMakings, drawerKindOf(drawerRow), drawerAsked);
            drawerAskedFor = null;
        }
        drawerMade(began - drawerAsked, Math.round(KeyTimes.now() - began) + drawerAsked);
        feltSpan("the drawer", began);
    }
    // Shows the drawer wanted with its acts filled in, timing each, so its
    // making's line says what went on which (Trials.makingSplit): Joel's
    // first Google Calendar drawer took 134 ms making against 7 to 12 on
    // repeats (2026-11-13), and only the split says which part to cut.
    // One the same moment's plate is kept unless `anew`.
    function drawerShown(anew) {
        const began = KeyTimes.now();
        const acted = drawerActed(drawerWanted);
        const actedAt = KeyTimes.now();
        if (anew || !root.sameMoment(drawerShows, acted))
            drawerShows = acted;
        drawerSplit = { acted: actedAt - began, shown: KeyTimes.now() - actedAt };
    }
    // The acts' and the showing's ms of the drawer shown last, said with its
    // making, then let go.
    property var drawerSplit: null
    // Return's way into the selected row's drawer, for a row whose Return
    // has nothing else to do, since every row's does something (Y2YBTS,
    // 2026-11-10), as Passwords' off row's: its drawer out at once rather
    // than after the selection's rest, so Return just after a step still
    // finds it, then the keys in it, as Space and Right's drawer act give
    // them. It isn't named intoDrawer, which a ready row's drawer step and
    // a past notice's Return look for before taking a way of their own
    // (ReadyRows.qml, PastNotices.qml), so they keep theirs.
    function drawerAtOnce() {
        if (!open || selected === null)
            return;
        drawerFollowDue = false;
        // Timed only when it moves to the row, since setting the row it's
        // on makes nothing and would teach a making of no time.
        if (drawerRow !== selected) {
            const began = KeyTimes.now();
            drawerRow = selected;
            drawerAsked = Math.round(KeyTimes.now() - began);
            drawerAskedFor = drawerRow;
        }
        drawerResting.stop();
        drawerSettled();
        if (drawerOut)
            prompt.resume("page");
    }
    // How long the selection rests before the drawer comes or goes.
    Timer {
        id: drawerResting
        interval: Theme.motion.medium
        onTriggered: root.drawerSettled()
    }

    // The drawer's room beside the card, and where the card sits (VKCF3Z's
    // ruling, after Joel's "never passes the bound of the screen and
    // resizes to fit there"): the card stays centred, where Super+Space has
    // always opened it, and the drawer takes what's left on its right, up
    // to drawerMost. Only where that's less than drawerLeast, too narrow to
    // hold a line of mail, does the card sit left of centre, the drawer
    // given drawerLeast, or where the screen hasn't that, the card's place
    // (drawerOver). Both are worked out for the
    // screen alone, never for what's shown, so the card never moves.
    readonly property int drawerMost: 520
    // The least holds a screenshot's name, "2026-11-03 00-10-41.png", on one
    // line of the head, its text an inset and a step in from each side; a
    // name is never broken across lines, and its time tells two apart.
    readonly property int drawerLeast: 288
    // Card and drawer are two frames that belong together, so they stand
    // the frames rung apart, wider than the inset either holds its text
    // in, and the pair the screen rung from the screen's edges, wider
    // again, so they read as two frames rather than one box's seam
    // (docs/design.md, The Ladder).
    readonly property real drawerGap: Theme.space.rung.frames
    readonly property real drawerMargin: Theme.space.rung.screen
    // The card's lines the drawer's are set on, down from its top: the
    // field's centre, the field filling the head's band, and the first
    // row's, below the field and its hairline.
    readonly property real fieldLine: Theme.border + prompt.height / 2
    readonly property real fieldBase: headBase
    readonly property real rowLine: Theme.border + headTall + Theme.border
        + Theme.space.rung.tie + rowTall / 2
    // How tall a row is, four beats; its middle is a centre, half of it,
    // rather than a space of its own.
    readonly property real rowTall: 4 * Theme.space.beat
    // The card's columns, from its content's edge, the inset in from the
    // frame (Card.qml), as a notice's are
    // (Columns.js): the gutter's numbers on the content's edge, as wide as
    // the room they hold for the place's list (the gutter keeps it) and a
    // mark after, the glyphs' column, and the text column a mark past a
    // glyph's square cell, so a launcher row differs from a notice by its
    // gutter's width alone (Joel, 2026-11-06: "they need to share more
    // code and UI/UX design to stop them from constantly drifting").
    readonly property var columns: Columns.across(card.contentWidth,
        Columns.gutterOf(rowsGutter.room, Theme.space.rung),
        Columns.ofMark(Theme.level.name.pitch), Theme.space.rung)
    // A glyph's column is a mark's square cell, a line pitch wide, and the
    // mark rung before its text (VKCF3Z, 2026-11-05).
    readonly property real glyphColumn: columns.text - columns.mark
    // Where the rows stand, from the frame's inside edge: a row (Choice.qml)
    // keeps the card's inset inside itself, as the card's content does, so
    // it starts the inset before its glyph, which then stands on the mark
    // column, and the mark column's place counted from the frame is where
    // the row starts.
    readonly property real textAreaAt: columns.mark
    // Where the field's baseline stands, down from the card's top: centred
    // by eye in the head's band, the frame's inside to its hairline, which
    // the field fills (docs/design.md: text in a band centres in it).
    readonly property real headBase: Theme.border + prompt.baselineOffset
    // How tall the head is above its hairline: a row's band, its line
    // centred by the band rule, so the card keeps one rhythm, a head band,
    // the hairline, the rows' bands, the hairline and the status line, now
    // its Title is the line's size (VKCF3Z, 2026-11-06).
    readonly property real headTall: rowTall
    // What words composed under the path take of the rows' room (Prompt's composes).
    readonly property real composedTall: composing ? prompt.wrapsTall : 0
    // How a composed ask's start stands, said under its words: what its act's state
    // says, the mark it wears, and when it began, so the wait is counted out loud.
    readonly property string startSays: composing && typeof asking.state === "function"
        ? asking.state() : ""
    readonly property string startMark: startSays !== "" && typeof asking.mark === "function"
        ? asking.mark() : ""
    readonly property real startSince: startSays !== "" && typeof asking.since === "function"
        ? asking.since() : 0
    property real startNow: Date.now()
    Timer {
        interval: 1000
        repeat: true
        triggeredOnStart: true
        running: root.open && root.startSince > 0
        onTriggered: root.startNow = Date.now()
    }
    // A heading's line, the row's face at the note's size (Choice.qml's
    // heading).
    readonly property real headingTall: Math.ceil(headingFace.height)
    // How tall a row stands in the list, by Steady.tallOf's rule, and the
    // room the card may take for them, which the card's own (tallFor) sums
    // it within, as tests/steady.qml holds them.
    readonly property var rowSizes: ({
            row: rowTall,
            heading: headingTall,
            gap: groupGap,
            rung: Theme.space.rung.groups,
            room: listRoom
        })
    // How tall the card's list stands for `shown`, its last row at its
    // foot (Steady.tallFor).
    function sizedFor(shown) {
        return Steady.tallFor(shown, rows, rowSizes, Headings.isHeading);
    }
    function tallOf(row, at) {
        return Steady.tallOf(Headings.isHeading(row), row?.gap, at, rowSizes);
    }
    // The rows as a search shows them: its ranking mixes the groups, so
    // none is headed (Headings.js).
    function unheaded(rows) {
        return typed === "" ? rows : Headings.without(rows);
    }
    // How tall a row's capitals stand, which its ground is set round.
    readonly property real rowCaps: nameCaps.tightBoundingRect.height
    // Where the foot's baseline stands under its hairline: its capitals
    // centred in a row's height, as a row's are, and an inset above the
    // frame under it (VKCF3Z, 2026-11-05).
    readonly property real footBase: (rowTall + footCaps.tightBoundingRect.height) / 2
    // The gap that sets a page's groups apart, above a row that has one,
    // as Network's does; home has none. The card's height (Steady.tallFor), the rows that
    // fit (rows) and each row's height in the list (tallOf) all read it, so none can take
    // another gap than the rest.
    readonly property real groupGap: Theme.space.beat
    // A length to a hundredth, as reports say one, or null for none.
    function hundredths(length) {
        return length === null || length === undefined ? null : Math.round(length * 100) / 100;
    }
    readonly property real centred: !screenHere ? 0 : (screenHere.width - width) / 2
    readonly property real drawerRoom: !screenHere ? 0
        : screenHere.width - centred - width - drawerGap - drawerMargin
    // Whether the screen can't give the drawer its least beside the card
    // even with the card left of centre, as a 1080p screen at 2 can't.
    // There it isn't squeezed until a word breaks (VKCF3Z, 2026-11-05:
    // "Depl/oy/log"): it waits until the keys go in, then takes the card's
    // place and width, as Vim's preview opens in the one window there is,
    // and gives it back as they come out.
    readonly property bool drawerOver: !!screenHere
        && screenHere.width - width - drawerGap - 2 * drawerMargin < drawerLeast
    // Whether the keys are in the drawer, choosing in it or not.
    readonly property bool drawerHolds: QueryKeys.paged(prompt.mode)
    // The room beside the card the surface holds for the drawer.
    readonly property real drawerBeside: drawerOver ? 0 : drawerGap + drawerWidth
    readonly property real drawerWidth: !screenHere ? 0 : drawerOver ? width
        : drawerRoom >= drawerLeast ? Math.min(drawerMost, drawerRoom) : drawerLeast
    readonly property real cardLeft: !screenHere ? 0 : Math.max(drawerMargin,
        Math.min(centred, screenHere.width - drawerMargin - drawerBeside - width))
    // Centred on its screen; over a viewer low, its foot a twelfth of the
    // screen up, as the lock screen sits, so the picture or the video its
    // line acts on stays in view above it, as Vim's command line sits at
    // the bottom.
    readonly property real cardTop: !screenHere ? 0 : over !== null
        ? Math.round(screenHere.height * 11 / 12 - card.height)
        : frameTop(screenHere, card.height)

    // Where a frame this tall stands on a screen: as far from its foot as
    // from its top, to the device pixel, an odd one going below. Super+S's
    // line takes it too, so the two cards are one box in one place (Joel,
    // 2026-11-14 09:44: "does not have co-equal top and bottom margins";
    // VKCF3Z, 4643352a: centred, since a quarter down read as equal on the
    // laptop but plainly high on the desk). No bar takes an exclusive
    // zone, so the whole screen is free; rows already leave a screen rung
    // either side.
    function frameTop(screen, tall) {
        const ratio = screen.devicePixelRatio > 0 ? screen.devicePixelRatio : 1;
        return Math.floor((screen.height - tall) / 2 * ratio) / ratio;
    }

    // How many rows the : line's menu has made, for the launcher's life, so
    // a case sees a second : make none.
    property int commandRowsMade: 0

    // The : line's row drawn on the selection's ground, -1 for none: read
    // from the rows as drawn, so a case sees what Joel would.
    function commandDrawnChosen() {
        const rows = commandRows.contentItem.children;
        for (let at = 0; at < rows.length; at += 1) {
            if (rows[at].drawnChosen === true)
                return rows[at].at;
        }
        return -1;
    }

    // What the launcher shows, as JSON: whether it holds the keyboard,
    // what's typed and held, the first twenty rows' names in order (a
    // collection holds thousands), and the row Return
    // takes, with its chord and whether an answer is still being asked for. A script waits on this before it
    // presses a key, rather than guessing how long the launcher takes.
    function showing() {
        const row = root.selected;
        const lines = drawerCard.baselines();
        return JSON.stringify({
            open: root.open,
            // Whether it's drawn from what it kept, not yet filled in.
            opening: root.opening,
            keys: root.open && prompt.Window.active,
            // How many keys the line has taken, so a test sees one read before
            // it presses the next: keys read in one turn are read together,
            // and a move read with the Return after it times no ask's line
            // (secret-asks/Shown.js's keyed).
            taken: prompt.keysTaken,
            // How many of them Asks has yet to read, as it reads each a turn
            // after it's taken (secret-asks/Asks.qml's keyed), so a test
            // presses Return only once the move before it is read alone.
            // Null where Asks isn't there or isn't over passwords, as it
            // then reads no keys, so a wait on it fails rather than passes.
            asksUnread: root.sourcesNamed.asks?.overPasswords
                ? root.sourcesNamed.asks.taken.length : null,
            // Whether a frame has drawn the armed ask's line, as it's
            // selected now, since it was armed, so its time runs
            // (secret-asks/Asks.qml's noteSelected): a yes before that frame
            // is refused as unread, which a test waits out rather than
            // racing. A frame of the line before the ask was served anew
            // doesn't count, since a yes counts only a frame of the digest
            // it answers (Shown.js's stamped). Null where asksUnread is.
            asksNoted: root.sourcesNamed.asks?.overPasswords
                ? root.sourcesNamed.asks.armed !== ""
                    && root.sourcesNamed.asks.seen[root.sourcesNamed.asks.armed]?.digest
                        === row?.digest
                : null,
            // Whether a move of his has armed an ask's line at all, set as
            // Asks reads the key and owing nothing to a frame, so a test can
            // say nothing was armed however late the screen draws. Null
            // where asksUnread is. These four, taken, asksUnread, asksNoted
            // and asksArmed, are new to the showing, and are read over the
            // launcher's ungated ipc by any process of his. That's accepted:
            // taken says no more than keysPresented already does, and the
            // three asks fields say only when his own move timed a line and
            // when a frame drew it. An ask from outside forgets that arming
            // (Asks.qml's forget), and a yes is timed only by a frame of the
            // very row it answers (Shown.js's stamped), so knowing the
            // moment releases nothing. The showing's own armed is the
            // launcher's first Return, not asksArmed.
            asksArmed: root.sourcesNamed.asks?.overPasswords
                ? root.sourcesNamed.asks.armed !== "" : null,
            // Super+S's talk line (TalkLine.qml).
            line: talkLine.shown(),
            // How many rows' keys the foot has weighed afresh (noteKeys).
            weighed: root.rowsWeighed,
            // How many times weighing them read a row's acts alone, and
            // how many rows they asked of.
            actsRead: root.actsRead,
            actsRowsAsked: root.actsRowsAsked,
            // How many times weighing them named a row's command, and how
            // many rows they named.
            namedRead: root.namedRead,
            namedRowsAsked: root.namedRowsAsked,
            // How many times a row was asked afresh whether it holds its
            // acts alone (actsAloneAsked).
            actsAsked: root.actsAsked.alone,
            // How many times a key listed a list shown lately again.
            listedAgain: root.listedAgain,
            typed: root.typed,
            // The line's mode, find, insert or normal, and where its caret
            // is, between letters on a line and on one in normal.
            mode: prompt.mode,
            // What leads the line, the find's / at every depth, and its hue
            // by the theme's role, and a held thing's glyph after it.
            sigil: prompt.cellMark,
            sigilHue: Qt.colorEqual(prompt.cellHue, Theme.accent) ? "accent"
                : Qt.colorEqual(prompt.cellHue, Theme.muted) ? "muted" : "",
            lead: prompt.lead,
            // The row Return landed on from the find, until the next key,
            // and whether a Return now would come too soon after it.
            landed: root.landedOn(root.selected) ? root.verbOf(root.selected) : "",
            // What the cursor row a first Return armed says a second does.
            armed: root.armedOn(root.selected) ? root.armedSaid(root.selected) : "",
            // The row standing armed, by its steady id, wherever the cursor
            // is, or "", so a test sees arming let go as the launcher shuts.
            armedRow: Arming.holds(root.armed, root.armed.key, prompt.keysTaken)
                ? root.armed.key : "",
            landedFresh: root.landedJustNow(),
            // Whether a Return now would still be the one that wrote an
            // ending row's line, so a test waits it out before running it.
            linedFresh: root.linedJustNow(),
            returned: root.returned,
            // The landing a step that left by itself guessed, so a test can
            // tell a Return held under it ("waited") from one lost.
            guessed: root.guessed,
            // What the foot says for a key in place of the keys, as q's words
            // or "not here", in the foot's order, until the next key.
            saying: root.sayingNow ? root.saying.slice(1).concat([root.saying[0]])
                .map(key => root.saidKey(key)) : [],
            // How many tells wait for the next opening (tellOnOpen), never
            // their words, and how a look link waits: "waiting" on the
            // looks, "heard" while its opening still draws, else "".
            toldWaiting: root.toldOnOpen.length,
            // How many more wait for an opening a key of his makes (toldForHim).
            toldKept: root.toldForHim.length,
            // How many acts a walk left for the launcher to be gone ran as
            // walked (ranWalkedLater).
            laterWalked: root.laterWalked,
            // How many rows wait for the launcher to be gone, and whether
            // their moment ended while a case held them (holdGone).
            goneWaiting: root.pending.length,
            goneDue: root.goneDue,
            lookLink: root.lookLanding === null ? ""
                : root.lookLanding.heard === true ? "heard" : "waiting",
            // The places Ctrl+O and Ctrl+I go back and forward through.
            jumps: { back: root.jumpsBack.length, ahead: root.jumpsAhead.length },
            // And those Ctrl+] left, which Ctrl+T comes back through.
            tags: root.tagsBack.length,
            caret: prompt.caret,
            // A question asked once in the line's place, or "", and
            // whether it takes keys yet: those in its first moment don't.
            question: prompt.asking,
            takesAnswer: prompt.asking !== "" && root.askTaking,
            questionWhole: prompt.askedWhole,
            questionShown: prompt.askedShown,
            placeSays: root.placeSays,
            // What the mode word's room says: a count, a search, what's
            // chosen; and the foot's start, the mode in three capitals.
            modeSays: modeWord.visible ? modeWord.said : "",
            modeMark: statusLine.marked ? statusLine.mark : "",
            // A count typed in normal, waiting for its move, and the keys
            // of a sequence begun, as gg's first g.
            counted: prompt.standing.count,
            // How many rows wait behind rows held still (holdingRows).
            waiting: root.waitingRows,
            begun: prompt.standing.typed.join(""),
            // The command line, while it's open: what it holds, the line
            // chosen, and each line its menu shows, as its command and
            // title; and what Return on it said went wrong, for that key.
            command: !commandLoader.item ? null : {
                line: commandLoader.item.text,
                caret: commandLoader.item.caret,
                chosen: commandLoader.item.choosing.at,
                // The line drawn on the selection's ground, -1 for none, as
                // the rows draw it rather than as the line says.
                drawnChosen: root.commandDrawnChosen(),
                rowsMade: root.commandRowsMade,
                menu: commandLoader.item.shown.map(line => (line.argument ?? "") === ""
                    ? `${line.command} ${line.title}`
                    : `${line.command} ${line.argument} ${line.title}`),
                from: root.commanding?.from ?? "",
                // The range it was opened with, as visual's '<,'>, and
                // how many rows its acts act on.
                range: root.commanding?.range ?? "",
                things: root.commanding?.things.length ?? 0,
                // What it's aimed at over a viewer, whose rows aren't drawn.
                // After :q over a viewer the line is gone while the viewer
                // stands a moment, so commanding may be null here.
                over: root.over ? (root.commanding?.things ?? []).map(thing => thing.name) : null
            },
            // Where the card's top and foot sit on a screen this tall.
            card: {
                top: root.cardTop,
                foot: root.cardTop + card.height,
                screen: root.screenHere ? root.screenHere.height : 0,
                // And its sides, on a screen this wide.
                left: root.cardLeft,
                right: root.cardLeft + root.width,
                across: root.screenHere ? root.screenHere.width : 0,
                // Its height but for its rows, as summed and as drawn.
                chrome: root.cardChrome,
                drawn: card.height - listBox.height
            },
            commandSaid: root.commandSays ? root.commandSaid : "",
            // How a start stands under the words that began it, and how long it's waited.
            start: { says: root.startSays, mark: root.startMark,
                waited: StartSaid.waited(root.startSince, root.startNow) },
            // Whether Space ? lists the keys in the drawer, and whether
            // there's a place used last for Tab to go back to.
            listing: root.listing,
            // Normal's gutter: whether it shows, its numbers top to bottom,
            // the cursor row's, how many it made and how wide its room is.
            gutter: {
                shown: rowsGutter.shown, relative: rowsGutter.relative,
                numbers: rowsGutter.said().map(number => number.text),
                cursor: (rowsGutter.said().find(number => number.ink === "text") ?? {}).text
                    ?? "",
                made: rowsGutter.made, room: Math.round(rowsGutter.width),
                // One figure's width, which a test measures the numbers by.
                figure: rowsGutter.widest("9")
            },
            lastPlace: root.lastPlace !== null,
            // An operator waiting for its motion, as d's first d, and the
            // foot's word for one done, as d's ask, its mark and its word;
            // and the rows y flashes, by their place.
            operator: prompt.standing.operator?.key ?? "",
            operated: foot.operatorWord === null ? ""
                : `${foot.operatorWord[0]} ${foot.operatorWord[1]}`,
            flashing: Object.keys(root.flashing).map(Number),
            // The mode word's room as it reads, and the rows that wear
            // visual's tint, by their place: visual's, what a pending
            // operator will take, and what an ask covers.
            modeWord: modeWord.visible ? modeWord.said : "",
            tinted: Array.from({ length: root.matches.length }, (_, at) => at)
                .filter(at => root.tints(at)),
            // Which row is selected, counted from 0, -1 for an answer's
            // headline, and the first and last rows wholly in view.
            current: root.current,
            inView: list.inView(),
            // The rows drawn but cut by the view's edge, by their place, and
            // whether the view starts where a row does.
            cut: list.cut(),
            restsOnARow: list.restsOnARow(),
            drawnRows: list.drawnRows(),
            // Whether the selected row's ground is cut by the view's edge,
            // read from where it's laid rather than the rule's extent, and
            // whether the wheel or a flick still moves the view.
            groundCut: list.groundCut(),
            moving: list.moving,
            // How many times it has come to rest, and whether it stands at
            // its top or its foot, where the wheel can't move it that way.
            movements: list.movementsEnded,
            atTop: list.atYBeginning,
            atFoot: list.atYEnd,
            // How wide its caret is drawn, and whether it's drawn: not in
            // normal. How lit it is as it blinks isn't said, since this is
            // said on every change.
            caretWidth: root.hundredths(prompt.caretWidth),
            caretShown: prompt.caretShown,
            // Whether the line has modes: not while it asks for a secret.
            modal: prompt.modal,
            // How the field finishes what's typed, as " = 4" after a sum.
            completion: root.completion,
            // What the field asks while nothing's typed.
            hint: prompt.hint,
            // How many the find found, said after what's typed in normal.
            found: prompt.narrowSaid ? prompt.narrowed : "",
            held: root.held.map(step => step.row.chip ?? step.row.name),
            // How the held place's own search of its daemon stands, by its
            // place and its turns alone, or null at home
            // (SearchStands.placeTurns), so a check whose rows never came
            // inside a place says why. Its link's counters move with every
            // line, so only the searching call says those. It can hold
            // words typed earlier, asked again or lost with the daemon, and
            // for a source that never ends its search as the launcher
            // shuts, those of the opening before, which a place stepped
            // into with nothing typed still holds. So it's said only where
            // a test reads reports, as the searching call is: the showing
            // call answers any process of Joel's.
            placeSearch: Options.reports ? SearchStands.placeTurns(root.held) : null,
            // Whether, closed, it holds home kept for the next opening.
            kept: root.homeHeld,
            // Whether the screen may be shared, as it may until niri has
            // said its casts, so a chord opens home, and every kept place
            // not listed afresh, whole (Wanted.keptPlaceListed), and a case
            // timing one kept waits for this to be false.
            shared: root.screenShared(),
            path: root.path,
            // Whether each of the path's steps is said whole in the field.
            pathWhole: prompt.chipsWhole,
            // How each step is drawn: its words, whether they're cut, and
            // the room past them before the next step's mark.
            pathDrawn: prompt.pathDrawn(),
            rows: root.matches.slice(0, 20).map(row => row.name),
            // The rows the card shows, by what each is and what it says at its
            // right, so a check sees each frame of an opening filling in.
            seen: root.rowsSaid(),
            // How many rows there are in all, beyond the twenty named.
            count: root.matches.length,
            // How many of them are kept dimmed where they were, gone from what
            // their source answers last (Steady.kept's `went`), which the find's
            // head leaves out of what it found (Found.foundSaid); a row its source
            // draws dimmed itself isn't among them.
            went: root.matches.filter(row => row.went).length,
            // What each of those rows is, and how it reads whole, so a
            // test can say no thing is listed twice.
            things: root.matches.slice(0, 20).map(row => ({
                is: Rank.identity(row),
                gone: !!row.gone,
                reads: [row.name, row.count ?? "", row.side ?? "", root.kindOf(row)]
                    .filter(part => part !== "").join(" \u00b7 ")
            })),
            asking: !!root.asking,
            // What an ask for words to a session shows under its field, as the line
            // shows its talks, or null for an ask that shows none.
            talks: root.talkAsked ? root.talks : null,
            // Where the field's caret stands, so a talk's can be seen kept.
            caret: prompt.caret,
            // How many keys a link's quiet dropped since it opened the field
            // (Prompt.qml), so a check knows which of its keys came inside it.
            quietDropped: prompt.quietDropped,
            // What the list says in place of rows, where it has none.
            nothing: nothingShown.visible ? nothingShown.name : "",
            // The cat drawn beside it, if any: which mark's, a cell in the
            // screen's pixels, and where its first cell starts in them, so
            // a test can say it's whole pixels at every scale.
            nothingDrawn: !nothingCat.visible ? null : {
                mark: nothingShown.mark,
                cell: nothingCat.cell * nothingCat.ratio,
                at: nothingCat.drawnAt(),
                // How far its foot stands from the sentence's baseline, in
                // the screen's pixels, snapping included.
                fromBaseline: (nothingCat.y + nothingCat.snapped.y + nothingCat.height
                    - nothingCat.line) * nothingCat.ratio
            },
            selected: !row ? null : {
                name: row.name,
                is: Rank.identity(row),
                verb: root.verbOf(row),
                chord: (row.chord ?? []).map(key => key.text).join(" "),
                side: row.side ?? "",
                // The word that found it, as its drawn row was handed it to
                // say in quotes after its name, so a row that lost its
                // word is seen to have; null while no row is drawn for it.
                also: list.itemAtIndex(root.current)?.drawnRow.also ?? null,
                // What's drawn after its name, what a row holds.
                count: row.count ?? "",
                // Its glyph's role, and whether what it says at its right
                // takes the alert's.
                hue: row.hue ?? "",
                alerts: !!row.alerts,
                // What's said below its name, a collection's note.
                note: row.note ?? "",
                // The whole words drawn below the rows for it, if any.
                reads: row.reads ?? "",
                // What the drawer beside the rows shows of it, if anything,
                // made as drawerOf makes it when the row makes it late.
                drawer: (typeof row.drawer === "function" ? row.drawer() : row.drawer) ?? null,
                // The keys the foot says for it, each a mark and its word.
                told: root.keysFor(row).map(key => root.saidKey(key)),
                // The key its side names where it ends something.
                carried: root.carriedBy(row),
                settled: !(row === root.headline || row.answered)
                    || !(root.answer && root.answer.asking)
            },
            kind: root.kind,
            footer: foot.said,
            // What the cursor row says at its right, and its note as it's
            // drawn after its name, fitted, so a test can hold each where
            // it's said.
            stands: foot.saidStands,
            noted: list.itemAtIndex(root.current)?.drawnRow.noteWhole ?? "",
            glance: standing.said,
            // Where Return's key starts, which holds still as the arrows go.
            keysAt: Math.round(foot.returnAt),
            // Where the status line's last ink should end: the inset in
            // from the frame, as its first starts.
            footEnd: Math.round(foot.mapToItem(card, foot.width - card.inset, 0).x),
            // How far in the keys may reach, room held for keys a row
            // may say included, which the facts are fitted short of.
            keysFrom: Math.round(foot.keysFrom),
            // The room held for the widest keys since opening, and what the
            // keys said now take, so a test can tell which held it; and the
            // room the facts at their least and the mode's word leave them,
            // with what every key told would take, so a key given way can
            // be told short by how much.
            keysRoom: { held: Math.round(Math.min(root.footKeysWidest, foot.keysRoom)),
                said: Math.round(root.keysWide(foot.kept)), left: Math.round(foot.keysRoom),
                told: Math.round(root.keysWide(foot.told, foot.loose)),
                // What's drawn, measured as it's drawn: a tell at its own width,
                // which `said` measures with Return's place held.
                drawn: Math.round(root.keysWide(foot.kept, foot.loose)),
                // Return's place beside what its hint says, wider only
                // while the place is held for keys.
                place: Math.round(foot.returnPlace),
                placeSays: foot.told.length === 0 ? 0
                    : Math.round(statusLine.keys.advance(foot.told[0][0], foot.told[0][1])),
                mode: Math.round(modeWord.room), least: Math.round(standing.least),
                // How much wider the keys' room holds Return than its place
                // draws it: the widest verb the words name, held so the
                // facts never slide, against the rows' own (footReset).
                returnSlack: Math.round(Math.max(0,
                    statusLine.keys.advance("\u21b5", root.footVerbRoom)
                    - root.returnPlace(foot.kept[0] ?? ["\u21b5", ""]))) },
            // The keys the foot says now, each its mark and its word.
            hints: foot.kept.map(key => `${key[0]} ${key[1]}`),
            // And the keys it would say with room for all, before any give way.
            wanted: foot.toldNow.map(key => `${key[0]} ${key[1]}`),
            // How far the list is scrolled, by a key, the wheel or a flick.
            scrolled: Math.round(list.contentY),
            // The drawer: whether it's out, what it's titled and says, the
            // title it draws itself, whether it holds more than fits, and
            // where it and the card sit.
            drawer: {
                out: root.drawerOut,
                // The row it follows, whether that row has one, and the row
                // whose drawer was last drawn and timed.
                row: root.drawerRow?.key ?? "",
                wanted: root.drawerWanted !== null,
                timed: root.drawerTimedLast,
                kinds: Object.keys(root.drawerMakings),
                // Whether there's no room for it beside the card, and
                // whether it's drawn.
                over: root.drawerOver,
                shown: drawerCard.out,
                drawn: drawerCard.title,
                title: root.drawerShows?.title ?? "",
                facts: (root.drawerShows?.facts ?? []).filter(fact => fact)
                    .map(fact => fact.label ?? ""),
                body: root.drawerShows?.body ?? "",
                // Its words as drawn, a run laid in lines (Drawer.qml's bodySaid),
                // with the parts of it laid under them while the keys are in it.
                bodyDrawn: drawerCard.bodyDrawn,
                // How many lines Qt draws them in.
                bodyLines: drawerCard.bodyLines,
                // Whether a run's rest is still being laid.
                laying: drawerCard.runLaying,
                // How wide each line the drawer lays them in measures
                // (Drawer.qml's proseLines), rounded up.
                laidWidths: drawerCard.proseLines.map(line => Math.ceil(line.width)),
                eyebrow: root.drawerShows?.eyebrow ?? "",
                // Whether it's set as written, naming things, or in capitals.
                eyebrowNames: !!root.drawerShows?.eyebrowNames,
                // What of it is drawn in the room it has.
                eyebrowDrawn: drawerCard.eyebrowSaid,
                // Its acts as drawn, each its key and name, and its nerdy
                // bits' names, with whether they're folded.
                acts: drawerCard.acts.map(act => `${act.key ?? ""} ${act.name}`.trim()),
                // How many acts stand on each line (Drawer.qml's actsLaid),
                // and where the last line its words keep fades while the
                // fold has taken the rest (its wordsFade).
                actsLaid: drawerCard.actsLaid,
                wordsFade: drawerCard.wordsFade ?? null,
                fadeDrawn: drawerCard.fadeDrawn ?? false,
                nerd: drawerCard.nerd.map(bit => String(bit.label ?? "")),
                folded: drawerCard.folded,
                // Each open bit's value: how many lines it's drawn on and
                // whether it stands under its name.
                nerdDrawn: drawerCard.nerdDrawn(),
                // How many times the drawer was asked again as a minute
                // turned while it was out.
                minutes: drawerMinute.turned,
                // Where its lines' baselines are and the card's they're
                // set on, down from the top the two share, to a hundredth.
                lines: {
                    eyebrow: root.hundredths(lines.eyebrow),
                    eyebrowMiddle: root.hundredths(lines.eyebrowMiddle),
                    title: root.hundredths(lines.title),
                    titleLast: root.hundredths(lines.titleLast),
                    preview: root.hundredths(lines.preview),
                    previewEnd: root.hundredths(lines.previewEnd),
                    previewLines: lines.previewLines.map(line => root.hundredths(line)),
                    words: root.hundredths(lines.words),
                    nerd: lines.nerd.map(line => root.hundredths(line)),
                    nerdLast: lines.nerdLast.map(line => root.hundredths(line)),
                    facts: lines.facts.map(line => root.hundredths(line)),
                    time: root.hundredths(lines.time),
                    timeMiddle: root.hundredths(lines.timeMiddle),
                    seconds: root.hundredths(lines.seconds),
                    groups: lines.groups.map(group => group.map(line => root.hundredths(line)))
                },
                // What the moment's plate says, line by line.
                moment: drawerCard.moment ? {
                    time: drawerCard.momentTime,
                    seconds: drawerCard.momentSeconds,
                    groups: drawerCard.groups.map(group => group.facts.map(fact =>
                        [fact.label, fact.value, fact.qualifier ?? ""]))
                } : null,
                cardLines: {
                    field: root.hundredths(root.fieldLine),
                    // The field's baseline, which the drawer's eyebrow
                    // sits on.
                    fieldBase: root.hundredths(root.fieldBase),
                    // Each of the first twenty rows' names' baselines,
                    // null for one not drawn.
                    rows: root.matches.slice(0, 20)
                        .map((_, at) => root.hundredths(list.baselineOf(at))),
                    // Each of the same rows' words, where they sit.
                    words: root.matches.slice(0, 20).map((_, at) => list.wordsOf(at))
                },
                // The facts it draws, by name, whether each name is on one
                // line whole, and where its last line's box may end.
                drawnFacts: drawerCard.facts.map(fact => fact.heading ?? fact.label ?? ""),
                // Each fact's value as it's drawn, null while it's asked, in
                // drawnFacts' order: facts above is what was given, by label,
                // and parts from it where the card drops a fact that repeats
                // its title (DrawerValue.factsDrawn), where a fact's heading
                // names it in place of its label, and while the card fades
                // away with what it last showed, given nothing.
                values: drawerCard.facts.map(fact => fact.value ?? null),
                // Each fact's figure drawn beside its value, by its shape,
                // "" for none or one given way.
                figures: drawerCard.figuresDrawn(),
                // Its preview: the picture it's of, or how many lines.
                preview: drawerCard.preview === null ? null : {
                    picture: drawerCard.preview.picture ?? "",
                    lines: (drawerCard.preview.lines ?? []).length
                },
                labelsWhole: drawerCard.labelsWhole(),
                factsWrapped: drawerCard.factsWrapped(),
                factsUnder: drawerCard.factsUnder(),
                // Whether its facts read as a table or a list, never a mix.
                laidOneWay: drawerCard.laidOneWay(),
                // Whether every value keeps its words whole where it's drawn.
                valuesWhole: drawerCard.valuesWhole(),
                // Whether every value beside its name takes one line there.
                besideOnOneLine: drawerCard.besideOnOneLine(),
                // Whether a script's own digits stand as tall as figures.
                digitsStandAsFigures: drawerCard.digitsStandAsFigures(),
                foot: root.hundredths(drawerCard.foot),
                more: drawerCard.more,
                // What its last slot says of the things it hides below, and
                // that slot's baseline, "" and -1 when it hides none.
                moreSays: drawerCard.moreSays,
                // The way in as it's drawn, key by key.
                moreKeys: drawerCard.moreKeys,
                moreBase: drawerCard.moreSays === "" ? -1
                    : root.hundredths(drawerCard.moreBase),
                scrolled: Math.round(drawerCard.scrolled),
                // Whether the view's top cuts a line partway, which it never
                // should, as Vim's topline is always a whole line.
                cut: drawerCard.topCut(),
                // Whether it holds the keys, and its cursor while it does:
                // its line, of how many, the letter along it, the words
                // the line says and where the line is, down from the
                // drawer's top, and where its rule is drawn, in from the
                // drawer's left.
                keys: drawerCard.keys,
                frame: String(drawerCard.keys ? Theme.accent : Theme.edge),
                cursor: drawerCard.block === null ? null : {
                    line: drawerCard.cursor.line,
                    lines: drawerCard.laid.length,
                    letter: drawerCard.cursor.letter,
                    on: drawerCard.block.letter,
                    says: drawerCard.block.said,
                    top: Math.round(Theme.border + drawerCard.block.y - drawerCard.scrolled),
                    height: Math.round(drawerCard.block.height),
                    rule: drawerCard.rule()
                },
                // Its search: what's being typed, the last run, what's
                // washed, and "wrapped" or "missing" for where it landed.
                search: {
                    typing: drawerCard.seeking,
                    last: drawerCard.lastSought ? drawerCard.lastSought.pattern : "",
                    washing: drawerCard.washing,
                    landing: drawerCard.landing,
                    // Which match of how many, [at, of], as the foot counts.
                    found: drawerCard.found ? [drawerCard.found.at, drawerCard.found.of] : null
                },
                // Its visual: what it chooses by, "letters" or "lines", or
                // ""; each line it takes, [line, from, to]; how many the
                // mode word counts; what y copied last, and whether it's
                // flashing what it took.
                chosen: {
                    by: drawerCard.choosing,
                    taken: drawerCard.taken.map(one => [one.line, one.from, one.to]),
                    count: drawerCard.chosenCount,
                    copied: drawerCard.copied,
                    flashing: drawerCard.choosing === "" && drawerCard.flashing.length > 0,
                    // V's bands as drawn, each { x, width, top, height } in
                    // the letters' column, and that column's width.
                    bands: drawerCard.bandsDrawn(),
                    measure: Math.round(drawerCard.measure)
                },
                cardAt: Math.round(card.mapToGlobal(0, 0).x),
                cardWidth: Math.round(card.width),
                at: Math.round(drawerCard.mapToGlobal(0, 0).x),
                width: Math.round(drawerCard.width),
                height: Math.round(drawerCard.height),
                cardHeight: Math.round(card.height)
            }
        });
    }

    // Said each time it changes, while reports are on, so the test hears
    // every step rather than asking over and over. It's said as the event
    // loop's turn ends, which is what a frame can draw: said as it changed,
    // a search was heard partway, what's typed already new and its rows
    // not yet found, which no frame ever showed (the answers test's
    // "came and went", 2026-11-02, once text typed at once was searched
    // once).
    //
    // It's made once a turn too, not once for each thing it reads that
    // moves: as a binding on showing() it was made again for every one, 28
    // times in one arrow in Programs that took 283 ms, each laying the
    // drawer's identifiers again, so keeps-up's keys queued past its 30 s
    // (net a99645168 and a VM's timings, 2026-11-09), a cost Joel's shell,
    // with reports off, never pays. Made, it reads what showing() reads; the first of those
    // to move makes it again cheaply, reading none of them but
    // `showingTurn` and asking for the turn's end, so the rest move
    // unheard, and at the turn's end `showingTurn` moves and it's made
    // whole, once.
    //
    // That turn's end waits for the frame begun after it is drawn, and
    // for the turn after that frame's own handlers, so making it never
    // holds back the frame a key or step is timed to: made as the turn
    // ended, it was 2 to 11 ms of each step into a program's place under
    // load, between its handler and its frame (keeps-pace's scene graph
    // timings, 2026-11-10), time Joel's shell never spends. What it says
    // is still a whole turn's, since nothing is made partway.
    property int showingTurn: 0
    readonly property var showingMade: ({ turn: -1, said: "" })
    readonly property string shown: {
        const turn = showingTurn;
        if (!Options.reports)
            return "";
        if (showingMade.turn === turn) {
            Qt.callLater(showingTurnDue);
            return showingMade.said;
        }
        showingMade.turn = turn;
        showingMade.said = showing();
        return showingMade.said;
    }
    property string shownSaid: ""
    // Starts a yank's flash once a frame has drawn it, if `newest` says no
    // yank has come since, for the rows and the drawer alike.
    function flashFromItsFrame(newest, start) {
        Flash.fromItsFrame(then => Qt.callLater(then), then => afterFrame(then), newest, start);
    }
    function showingTurnDue() {
        afterFrame(() => Qt.callLater(showingTurnEnds));
    }
    function showingTurnEnds() {
        showingTurn += 1;
        sayShown();
    }

    onShownChanged: Qt.callLater(sayShown)
    function sayShown() {
        if (shown === shownSaid)
            return;
        shownSaid = shown;
        Report.say(`showing ${shown}`);
    }

    // The window the launcher opened over, as niri describes it, or null on
    // an empty workspace: what Return pastes into (Pasting.qml), and whose
    // program's keys Shortcuts leads with (launcher/KeyMap.qml).
    function cameFrom() {
        return Pasting.under();
    }

    // A key that opens a collection, pressed (launcher-say): with the
    // launcher closed it opens into the collection, and while it shows, the
    // collection may take the key for what it means there, as Print takes
    // the screen with the launcher in it rather than changing what's shown
    // (Capture.qml). With no shell listening, qs ipc carries the key to
    // into, the launcher being closed then anyway.
    function pressed(name) {
        const source = collections.find(s => s.settings.name === name);
        if (open && source && source.pressedOver(held.length > 0 && held[0].row.from === source))
            return;
        chordInto(name);
    }

    // Opens straight into a collection, all of it shown until something's
    // typed; - steps out to the search. A name no collection
    // has opens the search.
    //
    // Opened from inside the shell, as the portal's file chooser, Super+N
    // with no notice out and the margin's pieces open it, no chord or IPC
    // asked first, so the opening is asked here and timed as theirs are:
    // Joel's file chooser said no opening line, its keys 100 ms each
    // (2026-11-13, 03:45).
    //
    // Given `way`, rows to step through once it's in, as the file chooser's
    // folders on the way to where it opens, they're walked inside the ask,
    // each passed through but the last (walkInto), so only that one is
    // searched and drawn. Opened and then stepped in after the ask, its
    // place and every folder on the way were each searched and listed for
    // a frame showing only the last: 43 of a 108 ms opening went on the
    // place alone (2026-11-25, 23:04).
    function into(name, way) {
        // Put in a place from outside, as a chord does while the launcher
        // is open, it's no landing a leave guessed (walkTo).
        guessed = Held.unguessed();
        // A chord as home's fill is still to be found steps in over the
        // choices joined, as a key would (fillFound).
        fillFound("chord");
        const asked = !open && !opening && openAsked < 0;
        if (asked)
            askedToOpen();
        if (!open && !opening)
            openChord = name;
        if ((way ?? []).length > 0) {
            const begun = stepBegun();
            intoWhole(name, true);
            walkInto(way, begun);
        } else {
            intoWhole(name);
        }
        keepPlace(name);
        if (asked)
            askDone();
    }

    // Opens into a collection as into does, the cursor going to the first
    // row `wanted` takes, as Super+N lands on the notice in front
    // (Notifications.qml). The opening never waits for that row: it's drawn
    // with what's there, and the cursor moves the moment the row is,
    // in the same frame where it's there already (Y2YBTS, 2026-11-13
    // [b712b9f2]). Stepping elsewhere, a key or closing first lets it go
    // (Steady.landing says why). Asked
    // for normal, the line leaves the find it opened on, so j and k move at
    // once, as they did through the held notices (Joel, 2026-11-14), and /
    // finds; the opening took the keys already, so normal holds.
    property var landOn: null
    // The landing a repository's link set, so Code says its miss over
    // that landing alone (codeLinkMissed).
    property var codeLanding: null
    // The look a link named while the looks aren't told, `{ id, wanted }`,
    // its landing among them, until they're told, a key or a shut lets it
    // go, or lookUnheard gives up on it (showLook, lookLinkHeard); `heard`
    // once they're told while its opening still draws.
    property var lookLanding: null
    // The looks never told while a link waits, as with no to-do daemon
    // answering, are said in the foot after a while rather than its "opens
    // once heard" promising a walk that never comes (#6583's second review).
    // The daemon tells the looks it holds within a second of the shell
    // asking, so ten is far past a slow one.
    Timer {
        id: lookUnheard

        interval: 10000
        onTriggered: root.lookNeverHeard()
    }
    function lookNeverHeard() {
        if (lookLanding === null)
            return;
        if (landOn === lookLanding.wanted)
            landOn = null;
        lookLetGo();
        if (!open)
            return;
        const words = Words.of("on:waiting").said ?? {};
        toldBeside(words.neverHeard ?? "", words.neverHeardWhy ?? "");
    }
    // Lets a look a link named before the looks were told go whole: its
    // word that it opens once For You has heard them goes from the foot
    // and from what waits for the next opening, lookUnheard stops and Now
    // awaits it no more. Let go by the landing alone, as a chord, a click
    // on a row or another link's opening did, the word stayed in the foot
    // and lookNeverHeard, finding no landing, never said otherwise, so the
    // foot promised a walk that never came (#6583's stack round of 28 Nov,
    // 42, 92 and 96).
    function lookLetGo() {
        if (lookLanding === null)
            return;
        const told = lookLanding.told;
        lookLanding = null;
        lookUnheard.stop();
        collections.find(one => one.settings.name === "on")?.awaitLook("");
        untell(told);
    }
    // Closed, it draws the place as it kept it, as a chord does
    // (intoKept), landing there and again once the fill has stepped into
    // it anew (filled): Super+N into the notices on screen opened whole
    // every time, 146 ms to its frame and presented 167 ms from the ask
    // (Joel, 2026-11-15, 09:14).
    property var landsOnFill: null
    // Whatever it opens on, Super+N's notices, a margin mark's place or
    // another link's, takes the cursor where it lands, so a look a link
    // named before the looks were told goes too, and its late walk never
    // pulls him out of where this took him (#6583's ninth round, 58, 67
    // and 69).
    function intoOn(name, wanted, normal) {
        lookLetGo();
        const asked = !open && !opening && openAsked < 0;
        if (asked)
            askedToOpen();
        if (!open && !opening && intoKept(name, true))
            landsOnFill = { wanted: wanted, normal: normal };
        else
            into(name);
        landingOn(wanted, normal);
        if (asked)
            askDone();
    }
    function landingOn(wanted, normal) {
        if (normal === true)
            prompt.toNormal();
        landOn = wanted;
        landed();
    }
    function landed() {
        if (landOn === null)
            return;
        const { at, waiting } = Steady.landing(landOn, { rows: matches });
        landOn = waiting;
        if (at < 0)
            return;
        current = at;
        list.positionViewAtIndex(current, ListView.Contain);
    }

    // Opens into a collection as its chord does: closed, a place kept from
    // its last opening is drawn at once and filled in after its frame
    // (intoKept), as home is. Only a chord's opening is, since what else
    // opens one steps on at once, as the file chooser does into its ask's
    // folder, and filling a kept place in opens it whole again, at its
    // top: every ask after the first opened on / (vm-desktop-looks-file-
    // picker, 2026-11-11).
    function chordInto(name) {
        cursorTaken();
        if (!open && !opening && intoKept(name))
            return;
        into(name);
    }

    // Each place a chord opens, as it last opened: the steps to it, its
    // rows, how deep it is and what its rows follow of the window it
    // opened over (keptUnder), by the chord's name. Its chord opened it
    // whole every time, 203 to 597 ms to its frame, while home drew from
    // what was kept in 27 to 56 (Joel, 2026-11-10, 20:39 to 20:43). Plain,
    // so keeping notifies nothing.
    readonly property var placesKept: ({})
    // A place whose rows follow the window it opened over, as Shortcuts'
    // do, as it last opened over each such window (Wanted.keptOverWith),
    // by the chord's name and then by what was under it: kept by its name
    // alone it held the last window's, so Joel's Shortcuts over a
    // terminal, another program and the terminal again opened whole each
    // time, 60 ms to its frame against 12 as kept (2026-12-09). Only so
    // many windows' are kept, since each holds its rows.
    readonly property var placesKeptOver: ({})
    readonly property int keptOverMost: 4
    // Every place kept, each once, so its rows stay worked out.
    function placesKeptEvery() {
        const every = new Set(Object.values(placesKept));
        for (const over of Object.values(placesKeptOver))
            for (const kept of Object.values(over))
                every.add(kept);
        return [...every];
    }
    // The chord a kept opening is to fill in, and the one the opening
    // being timed came by, said in its line.
    property string openInto: ""
    property string openChord: ""
    // A place that marks itself never kept, as asks do, isn't kept
    // (Arming.keepsSteps, by its name's source and its steps'); every
    // other place is, and while the screen may be shared its kept rows are
    // never drawn (Wanted.keptPlaceListed), nor left drawn once a share
    // begins as it opens (sharedMidOpening).
    function keepPlace(name, over) {
        if (held.length === 0
            || !Arming.keepsSteps(collections.find(one => one.settings.name === name) ?? null,
                held))
            return;
        // Kept ahead over a window it isn't opened over, it's told which
        // (warmOver); else it's the one under it now.
        const under = over ?? keptUnder(name);
        placesKept[name] = { held: held, matches: matches, depth: homeDepth,
            under: under, led: ledPlaces.includes(name) };
        if (under !== "")
            placesKeptOver[name] = Wanted.keptOverWith(placesKeptOver[name], under,
                placesKept[name], keptOverMost);
    }
    // What a place's rows follow of the window the launcher opens over, as
    // its source says (keptOver): Shortcuts' the keys that work there. The
    // rest follow none, or are listed afresh as they open (keptListing), so
    // they're drawn as kept over any window: kept with the app
    // opened over, every other chord pressed over another program's window
    // was made whole.
    function keptUnder(name) {
        const source = collections.find(one => one.settings.name === name);
        return typeof source?.keptOver === "function" ? source.keptOver(cameFrom()) : "";
    }
    // Draws a place as it was kept, while the closed card holds home and
    // what its rows follow of the window under it is as it was kept, or
    // was once kept over a window like it (placesKeptOver). It's
    // filled in after its frame by opening it whole (filled), which lands
    // its rows where the kept ones stood. Asked to list its rows now
    // (`listedNow`), a plain place is listed whole as it stands
    // (keptListing) and a place a source leads to by ledListing, rather
    // than drawn as kept.
    function intoKept(name, listedNow) {
        const underNow = keptUnder(name);
        const kept = Wanted.keptOver(placesKept[name], placesKeptOver[name], underNow);
        const refused = Wanted.keptRefused({ kept: !!kept, homeHeld, parting,
            under: kept?.under, underNow });
        if (refused !== "") {
            console.info(`launcher: ${name} opened whole, as ${refused}`);
            return false;
        }
        const source = collections.find(one => one.settings.name === name) ?? null;
        // One Super+N is led to is listed as it stands however it's asked
        // for, since what it holds comes and goes, and one kept as the
        // shell started (warmLed) holds no rows. A plain place asked to list
        // now, as a margin mark opens Now, is listed whole with its rows
        // made as they stand (asItStands), since shut they're as last made
        // and a mark lit since would have no row. Its step is made again
        // too (placeStep), since what its collection says can change: Open
        // With's asks what to open each file with, and the kept step would
        // ask about the last.
        const asNow = listedNow === true && plainPlace(source, name);
        // Its kept rows, made before any share, are drawn only while
        // nothing may see the screen, or it opens whole, saying why, so a
        // call's slower chords read apart from a lost kept place
        // (Wanted.keptPlaceListed).
        const how = Wanted.keptPlaceListed({ listed: source?.keptListed === true, asNow: asNow,
            named: listedNow === true, led: kept.led === true, shared: screenShared() });
        if (how === "") {
            console.info(`launcher: ${name} opened afresh, as ${sharedWhy()}`);
            return false;
        }
        // Making its rows and giving them to the card are lapped apart from
        // the ask, since an opening into a place worked 13 to 18 ms asking
        // where home worked 1 to 3 (Joel's journal, 2026-11-24), and the
        // fix depends on which of the two held it. Their names are their
        // own, as a key's line says "listing" and "placing" of other work.
        // Falling back to opening whole, it says the whole opening's laps
        // instead, and this one is let go with the rest.
        openLap("asking");
        const listed = how === "source" ? keptListing(source)
            : how === "asItStands" ? source.asItStands(() => keptListing(source))
            : how === "led" ? ledListing(name) : how === "kept" ? kept.matches : null;
        if (listed === null)
            return false;
        // The kept steps are only the way into the place, never its rows,
        // so they're drawn under a share too.
        const steps = asNow ? [placeStep(source)] : kept.held;
        openLap("kept rows");
        // Each change the card is given is lapped apart, since each sets
        // off its own bindings at once: two openings asked on 30 November
        // spent 467 and 1,153 ms in them, said as one lap, so nothing said
        // which ran (WCJQSG, 2026-11-30).
        keeping = true;
        try {
            held = steps;
            homeDepth = kept.depth;
            openLap("kept card's steps");
            listing = false;
            listedInDrawer = false;
            steadying = false;
            typed = "";
            candidates = [];
            prompt.text = "";
            openLap("kept card's clearing");
            matches = listed;
            openLap("kept card's rows");
            current = 0;
            openLap("kept card's choice");
            // Home's height, as the closed card already stands and as its
            // fill leaves it (the open handler), so the place is drawn in
            // its first frame at the size it was asked at and the foot
            // never jumps, whatever gaps or headings the place's rows hold.
            tall = sizedFor(homeKept);
            openLap("kept card's height");
        } finally {
            keeping = false;
        }
        // What letting `keeping` go sets off.
        openLap("kept card");
        unhold(`${name} opened from what was kept`);
        openChord = name;
        openInto = name;
        // Lapped too, so "asking" holds only the ask's own work.
        openLap("letting go");
        beginOpening();
        return true;
    }

    // A collection's rows with nothing typed: all of it, and its parts, the
    // parts first where its vocabulary says they lead ("lead": "parts"),
    // so the Keyboard's keyboards aren't below a hundred keys; a part it
    // lists itself is listed once, where it lists it (Parts.js).
    function listedWhole(from) {
        return Steady.listedOnce(refreshListed, { source: from, kind: "whole" },
            () => Parts.withParts(everythingOf(from), partsOf(from),
                Words.of(from.settings.name).lead === "parts"), held);
    }

    // A kept place whose rows its source lists afresh (`keptListed`), as
    // Windows' leave out the window it opens over: listed as they stand
    // now, each row made already, so it's drawn as kept over any window
    // rather than made whole, or null while the source is waiting on its
    // daemon (`waiting`), when it opens whole. Super+Tab is pressed over a
    // window other than the one Windows was kept over, the one it went
    // to, so it opened whole every time, 50 ms to the shell's frame over 86
    // windows on a builder against 10 to 20 for home kept (ZINAWZ,
    // 2026-11-11).
    function keptListing(source) {
        if (source.waiting === true)
            return null;
        return live(listedWhole(source));
    }
    // A kept place no collection is, which a source leads to (leadingTo),
    // as Super+N leads to the notices on screen: the rows its last step
    // holds, listed as they stand now, since what's on screen comes and
    // goes between openings, or null where that step doesn't list them,
    // when it opens whole.
    function ledListing(name) {
        const led = leadingTo(name)?.rows ?? [];
        const last = led[led.length - 1];
        if (typeof last?.targets !== "function")
            return null;
        return live(last.targets());
    }

    function intoWhole(name, passing) {
        openInto = "";
        // Of the sources still waiting to wake, only those asked where the
        // name leads follow the open before they're asked, and the place's
        // own as it's entered (wantedOf): the rest follow as each wakes,
        // so a place a chord opens, two of every three of Joel's openings,
        // carries one source's following in its turn rather than sixty's
        // (his journal, 2026-12-07; Provider.qml's followsOpen).
        followThose(sources.filter(one => typeof one.leadsTo === "function"),
            "a place asked for");
        // A name a source leads somewhere deeper, as Now leads "notices"
        // to Desktop (`leadsTo`), opens on its place and steps
        // through those rows as Joel would, so - climbs back out the same
        // way and Escape at rest closes there. Its place opens first and
        // the steps are passed through, as a walk's are (walkTo), so only
        // the last is searched and drawn: opened as home first, every
        // source home names made its rows, and home, For You and the
        // notices were each searched and laid out for a frame showing
        // only the last. All 19 of Joel's Super+N openings were past 50
        // ms, a median 204 (2026-11-11 to 14).
        const { leading, rows } = leadingTo(name) ?? { leading: null, rows: [] };
        if (leading !== null && leading.settings.name !== name) {
            const begun = stepBegun();
            intoWhole(leading.settings.name, rows.length > 0);
            walkInto(rows, begun);
            return;
        }
        const source = collections.find(s => s.settings.name === name) ?? null;
        // Unless home is to be found as it opens, with none kept yet, since
        // the card's height is home's.
        entering = open || homeKept.length > 0 ? source : null;
        // Opened by it, the place is shown rather than home (openingInto).
        // What reruns as it opens, its place's own opening and its search
        // are felt apart in an opening's stall (filled).
        const opened = KeyTimes.now();
        openingInto = !open;
        open = true;
        openingInto = false;
        feltSpan("opening", opened);
        if (!source) {
            // Steps a fill let stand for a place no collection is any more.
            // Asked for while open, such a name moves nothing, as before.
            if (fillingPlace && held.length > 0)
                held = [];
            return;
        }
        // The one write of the steps a fill makes, felt by its own name: it
        // sits in no other span, so a stall says whether the bindings that
        // read the steps were saved or only moved here.
        const stepped = KeyTimes.now();
        held = [placeStep(source)];
        feltSpan("the place's step", stepped);
        entering = null;
        const placed = KeyTimes.now();
        source.opened();
        feltSpan("the place opening", placed);
        // Opened only to be passed through, it isn't searched: the step
        // after it is.
        if (passing === true)
            return;
        const searched = KeyTimes.now();
        restart("");
        // Every place opens on its first row, the same each time, so Joel
        // knows where the keys are before he looks (VKCF3Z, 2026-10-29). A
        // collection may lead into one of its parts, as Keyboard does into
        // the program in use's keys, which opens on its first row too.
        const lead = source.leading ? source.leading() : null;
        if (lead)
            enter(lead);
        feltSpan("searching", searched);
        openedHere();
    }

    // Steps from the place just opened through `rows`, each passed through
    // but the last, as a walk is (walkTo), standing each where it's among
    // what the step before offers, so - climbs back onto it; a step that
    // can't be taken stops there, listing what's held. Where it ends is
    // where it opened.
    function walkInto(rows, begun) {
        for (const [depth, row] of rows.entries()) {
            const stood = { typed: "", above: 0,
                at: Math.max(0, offered.findIndex(one => steadyId(one) === steadyId(row))) };
            if (!enter(row, { passing: depth < rows.length - 1, stood: stood, begun })) {
                walkStopped(begun, true);
                break;
            }
        }
        openedHere();
    }

    // The step a place opened straight into holds: the collection itself,
    // standing where home stood.
    function placeStep(source) {
        return Object.assign(here(), {
            row: {
                key: "",
                name: source.collection.noun,
                chip: source.collection.noun,
                title: source.collection.title,
                ask: source.collection.ask,
                lead: source.collection.glyph,
                leadHue: "voice",
                from: source
            },
            rows: []
        });
    }

    // Says the place it shows now is where it opened, so normal's Escape at
    // rest closes it here; a collection that leads somewhere deeper than
    // into() does, as the file chooser does into its folder, says so too.
    function openedHere() {
        homeDepth = held.length;
        // A place it never showed on the way is none to go back to.
        lastPlace = null;
        jumpsBack = [];
        jumpsAhead = [];
        forgetFollows();
        forgetLetGo();
    }

    // How deep the place it opened on is: home's 0, or a collection opened
    // straight into, where :q closes it, as it does at home, rather than
    // stepping out to a home it never showed.
    property int homeDepth: 0

    // Whether the open launcher has had the keys since it opened: niri
    // hands them over a frame after it asks, so until then a window still
    // has them and that says nothing (keysMoved).
    property bool keysHeld: false

    // A click or a touch on a window takes the keys from the open launcher
    // (modules/niri/on-demand-when-asked.patch), and one left open that
    // hears nothing reads as broken: a phantom touch on a cracked screen
    // left Joel's keys going nowhere he could see, and Super+Space then
    // closed it rather than giving them back (2026-11-09). So once it has
    // held them, a window taking them closes it, as a click outside a menu
    // puts it away; launcher/KeysHeld.js says when it holds them and when
    // they're taken. Called as the keys or niri's focused window change,
    // in either order.
    function keysMoved(): void {
        if (!open && !opening)
            return;
        const moved = KeysHeld.moved(keysHeld, {
            active: prompt.Window.active,
            focused: Niri.focused,
            lettingGo
        });
        if (moved === "held") {
            keysHeld = true;
        } else if (moved === "taken") {
            console.info("launcher: closed, since a window took the keys");
            if (opening)
                unopened();
            else
                open = false;
        }
    }

    // Says whether the launcher is open, in $XDG_RUNTIME_DIR/quickshell-launcher,
    // so what can't ask the shell, as a switch run by root waiting until
    // Joel isn't in it, can read it: "open" or "closed", written as it
    // changes and once as the shell starts, since one a shell that died left
    // says nothing of this one; the unit removes it as the shell stops.
    FileView {
        id: openMark
        path: `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-launcher`
        printErrors: false
        Component.onCompleted: root.markOpen(root.open)
        onSaved: root.markWritten()
        onSaveFailed: error => root.markFailed(error)
    }
    // What the mark says now, so each word is written once as it changes,
    // and when it last said open, on the clock keys are timed by.
    property string markSays: ""
    property real markedOpenAt: -1
    // The word a write off the shell's thread is still putting down, or
    // none, and how many writes have held the shell while they were done,
    // for the check that an opening makes none.
    property string markWriting: ""
    property int markBlocked: 0
    function markOpen(shown) {
        const word = shown ? "open" : "closed";
        if (word === markSays)
            return;
        markSays = word;
        if (shown)
            markedOpenAt = KeyTimes.now();
        if (markWriting === "")
            markWrite();
    }
    // Open is written off the shell's thread, since written blocking it
    // held a kept opening's fill 3 to 121 ms on a loaded builder (ZINAWZ,
    // 2026-11-11), and a switch reading it a moment late only waits.
    // Closed blocks, so it's said by the time the shell says it closed. A
    // word wanted while another is still being written follows once that
    // one is saved, so the last said is always the last written.
    function markWrite() {
        const blocking = markSays !== "open";
        openMark.blockWrites = blocking;
        markWriting = blocking ? "" : markSays;
        if (blocking)
            markBlocked += 1;
        openMark.setText(`${markSays}\n`);
    }
    // A mark it couldn't write leaves its readers reading the last word,
    // so that's said, once a shell, since each opening would say it again
    // (Y2YBTS, 2026-11-11).
    property bool markFailSaid: false
    function markFailed(error) {
        if (!markFailSaid) {
            markFailSaid = true;
            console.warn(`launcher: couldn't write the open mark: ${FileViewError.toString(error)}`);
        }
        markWritten();
    }
    function markWritten() {
        const written = markWriting;
        markWriting = "";
        if (written !== "" && written !== markSays)
            markWrite();
    }

    Connections {
        target: Niri
        enabled: root.cardUp

        function onFocusedChanged() {
            root.keysMoved();
        }
    }

    // Joel handed to another program's window: what asks a program that
    // may put a window up for him while the launcher stays open, as
    // stepping into Passwords asks 1Password, which shows its unlock,
    // says so first (`provider.launcher?.handsOver(apps, patience)`), naming the program by
    // the app ids its windows carry. The launcher holds the keys above
    // every window, so a window that came up under it waited there
    // unseen (Joel, 2026-11-10: "the unlock screen shows
    // below the launcher. very poor UX"). So a window of one of them
    // opening or coming forward within the patience given closes the
    // launcher and takes the focus, his own Return having asked for it.
    // Only a program named counts, so a window anything else opens, as
    // a session's, never takes it. Null while nothing is handed over;
    // `until` on KeyTimes' monotonic clock.
    property var handing: null

    function handsOver(apps, patience): void {
        if (!open || apps.length === 0)
            return;
        handing = { apps: apps, until: KeyTimes.now() + patience };
    }

    function handedTo(window): void {
        const handed = handing;
        if (handed === null)
            return;
        if (!open || KeyTimes.now() > handed.until) {
            handing = null;
            return;
        }
        if (!handed.apps.includes(window.app_id))
            return;
        handing = null;
        console.info(`launcher: closed for ${window.app_id}'s window, which Joel asked for`);
        Report.say(`handed to ${window.app_id}`);
        open = false;
        Niri.act({ FocusWindow: { id: window.id } });
    }

    Connections {
        target: Niri
        enabled: root.handing !== null

        function onWindowOpenedOrChanged(window) {
            root.handedTo(window);
        }
    }

    // Whether it's shut or walked, written into each source's plain tally
    // rather than read there, so a row a binding makes depends on neither.
    function tallyMarked() {
        for (const source of sources) {
            if (source.tally) {
                source.tally.shut = !open;
                source.tally.walked = cataloguing;
            }
        }
    }
    onCataloguingChanged: tallyMarked()
    onSourcesChanged: tallyMarked()

    // How long the rows shown spent reading what they hold, from each
    // source that keeps a plain `reading` (Applications.qml's), counted
    // afresh for each showing, so a showing's line says it apart from
    // laying the rows out (Trials.readingSaid).
    function readingBegun() {
        for (const source of sources) {
            if (source.reading)
                source.reading.ms = 0;
        }
    }
    function readingSpent() {
        return sources.reduce((sum, source) => sum + (source.reading?.ms ?? 0), 0);
    }

    onOpenChanged: {
        // Each part of an opening's own work, timed as it's done from the
        // handler's start, so the line its frame says names what an opening
        // slow to draw spent its time on (Joel, 2026-11-10: the launcher
        // takes forever to load).
        let lapped = KeyTimes.now();
        // A closing no key of the shell's made is heard here, before its
        // own work, which is no part of an opening still watched.
        if (!open)
            feltHeard(lapped);
        // An opening that never drew from what it kept ends here what a
        // terminal's find left the collections holding (foundResting).
        if (open)
            foundRestsNow();
        const parts = { before: open && openAsked >= 0 ? lapped - openAsked : 0 };
        if (open)
            leaveOpeningRoom();
        // A link's hold on the first keys lasts only the opening it made,
        // and a key listed without answers is late only while its
        // opening waits on them: kept, the next unheld answer, maybe hours
        // on, would say it came that late (answersLate).
        if (!open) {
            prompt.unlinked();
            answersLate = null;
        }
        // Every place is opened with the launcher, for a source catching
        // up with what went on while it was shut (Steady.making); one a
        // step opened as it was asked for keeps its own. Its time is its
        // frame's where one is awaited, and now where none is.
        placeOpened = open ? placeOpened ?? Steady.opened(prompt.keysTaken,
            Steady.unawaited(openAsked, KeyTimes.now())) : null;
        tallyMarked();
        // An opening's selection rests anew, never on the last opening's.
        restsOn = null;
        selectionMoved();
        // Each lap is felt as a span of its own too, so an opening's longest
        // stall names this handler's parts rather than calling them all
        // "opening", with what's left of it the bindings and handlers
        // `open` turning runs besides: in a day of Joel's journal, 1259 ms
        // of 42 openings' longest stalls were "opening", while these laps
        // came to 371 ms over the day's 40 fills (2026-11-21). Each is
        // felt by the opening's name for it (Pacing.lapName).
        const lap = name => {
            const now = KeyTimes.now();
            parts[name] = (parts[name] ?? 0) + now - lapped;
            feltSpan(Pacing.lapName(name), lapped);
            lapped = now;
        };
        // Opened from what it kept, it was shown already, holding the keys
        // since then; what follows fills it in.
        const filling = open && opening;
        // A viewer's command line opens no home, so it isn't one opened
        // whole (viewerCommandLine).
        if (open && !filling && openAsked >= 0 && openChord === "" && !viewing
            && homeMeantKept && !openedShared)
            openedWholeSaid();
        if (open)
            openedShared = false;
        const began = lapped;
        opening = false;
        // However it opened or shut (a chord, a walk from outside, the
        // command line, a wake), what a kept opening left for its fill is
        // spent: its own fill took the place and the landing before
        // opening, and any other way in never fills, so they would send a
        // later kept opening's fill into a place, or onto a row, it never
        // asked for.
        openInto = "";
        landsOnFill = null;
        markOpen(open);
        if (!open) {
            Report.say("closing");
            // A drawer still awaited as it shut is no longer anything Joel
            // waits on, and the key that brought it was this opening's.
            drawerShutAt = KeyTimes.now();
            drawerKeyAt = 0;
            drawerAwaited = false;
            // Why Return held still was about the row it was on: closed,
            // it would come back over another, whose Return runs.
            unheld();
            // Whatever else the foot says goes with the launcher. Only a
            // key the line took let a word go, so q, then the chord to
            // shut it, opened hours on saying "q does nothing" still; and
            // a tell said by an act that shut it a frame on, which no one
            // read, waits for the next opening instead, to lapse as any
            // tell does, as do the tells this opening said that no key let
            // go (ToldShut.shutSaid).
            toldOnOpen = ToldShut.shutSaid({ outright: toldOutright, state: toldSaid,
                offered: offerFoot }, saying, sayingNow, toldOnOpen);
            offerFoot = null;
            toldSaid = { tells: [], said: null };
            say([]);
            drafts.flush();
            drawerMakingsKeep();
            landOn = null;
            lookLetGo();
            toldInto = "";
        }
        else {
            spotsBegin();
            // A look link told its looks while this opening drew is judged
            // now it's open, after the fill this handler sets going.
            if (lookLanding?.heard === true) {
                const id = lookLanding.id;
                Qt.callLater(() => lookLinkHeard(id));
            }
        }
        keysHeld = filling && keysHeld;
        lettingGo = false;
        handing = null;
        // A viewer's line is over once the launcher closes (viewerCommandLine),
        // and gv has nothing to bring back in the rows it opens on; nor is a
        // line Return wrote and Joel left, which would hold the next
        // opening's rows still and take its next line's place.
        if (!open) {
            // Shut while its sources woke, the rest are woken, so a source
            // walked from outside or a closed launcher's check finds it as
            // ever; shut, none of its rows are wanted, so none are made.
            wakeRest();
            // Nor is home found for a fill that's shut before its slice,
            // whose rows are said as the card showed them.
            fillFinding = false;
            refreshesAgain();
            fillSaidLate();
            // What waits on a frame runs, since no frame of the launcher's
            // is coming.
            afterFramesDue();
            over = null;
            lastVisual = null;
            rowChanges = Changes.changes();
            lastChange = null;
            commanding = null;
            // A row armed or landed on is let go as it shuts, by no key the
            // line takes, so a reopening's Return or click arms or lands
            // again rather than doing it (Y2YBTS, 2026-11-12: an hour after
            // Reboot was armed and the launcher shut, a click rebooted).
            armed = Arming.rest();
            landedKey = "";
            guessed = Held.unguessed();
            // Shut in the mode it opens in, so what it keeps is weighed for
            // that mode while shut, and the opening's take() changes no
            // mode. Closed by :q from normal, each reopening weighed its
            // rows' keys for normal as the kept rows landed, then again for
            // the find as take() changed the mode, 5 and 4 ms of Super+Tab's
            // opening over 40 windows on a builder (ZINAWZ, 2026-11-11).
            prompt.mode = prompt.typingMode;
        }
        madeSince(open ? "opening" : "closing");
        if (!open)
            keysPresentedSaid();
        if (open)
            traces.opened({});
        else
            traces.closed({ depth: held.length, rows: matches.length });
        if (open) {
            // All the handler did before the sources wake (the selection
            // resting anew, marking it open, its spots, what's made since,
            // the traces) is a lap of its own, so waking is the waking
            // alone: less than the waking said before 2026-11-22, which
            // held all of this.
            lap("beginning");
            openWoke = wakeEach();
            lap("waking");
            // Joined whole each time it opens, stale or not: a
            // collection's count reads live state (Agents' sessions, the
            // machine's room) that marks nothing stale as it changes, so
            // home would open saying the count of the last join.
            choicesStale = true;
            lap("marking");
            // A fill joins, and finds home, in a slice of its own after its
            // frame (fillFound), since the card already shows what was
            // kept: inside `open` they were a third of the fill's 14 ms on
            // a builder, and the fill's "opening" held a median 27 ms of
            // 32 of Joel's 53 longest stalls (2026-11-18). Only home's
            // fill, with home kept, and never while the screen may be
            // shared, as Asks and Copies hide by (Wanted.findsLater).
            fillFinding = Wanted.findsLater({ byFill: fillOpening, intoPlace: fillingPlace,
                kept: homeKept.length, shared: screenShared() });
            fillFoundBy = "";
            fillFoundThrew = false;
            fillFoundHome = false;
            fillFoundFrom = 0;
            fillFoundTook = 0;
            fillFoundJoined = 0;
            fillFoundAfter = null;
            if (!fillFinding)
                freshenAs(Pacing.lapName("joining"));
            lap("joining");
            trials.opened(KeyTimes.now());
            lap("trials");
            partingLater.stop();
            fading = false;
            parting = "";
            footCatchUp();
            lap("catching up");
            footStage = 0;
            if (Object.keys(factsWidest).length > 0)
                factsWidest = {};
            figuresStep = "";
            homeDepth = 0;
            lastPlace = null;
            listing = false;
            listedInDrawer = false;
            // Left behind once the card is gone (leaveSteps), so an opening
            // finds home already there and pays only for steps taken while
            // shut. A kept place's fill finds the steps its chord drew, and
            // steps into the same place the moment this is done, so they
            // stand: emptied here and set again there, every binding that
            // reads them ran out to home and back, 8 ms of the longest stall
            // in 38 of Joel's 61 openings into a kept place, and in one of
            // his 28 of home (2026-12-03 to 04). They stand only over a home
            // already kept, since with none kept home is found a few lines
            // on, by a search that must not find the place instead.
            leavingLater.stop();
            leaveSteps(Held.standsOpened(held, fillingPlace, homeKept));
            lap("forgetting");
            often = picks.counts();
            lately = picks.lately();
            lap("counting");
            spotsLater.stop();
            spotsFreshened.stop();
            // Home as it's found now, kept for the next opening to draw at
            // once (keepHome). One opening into a place (into) shows the
            // place, so home isn't found only to be put away: Super+V's
            // openings made home's 51 and 60 rows first, in 124 and 138 ms
            // of settling (Joel's journal, 2026-11-10, 20:40). With no home
            // kept yet it's found, since the card's height is home's. Over a
            // viewer no row is shown at all (over), so neither is home.
            const homeFound = !(openingInto || viewing) || homeKept.length === 0;
            fillFindsHome = fillFinding && homeFound;
            if (homeFound && !fillFinding) {
                restart("");
                homeKept = matches;
            }
            unhold("an opening found home");
            lap("finding");
            // Nothing to rest from as it opens, so the drawer is out at once
            // when the first row has details.
            drawerResting.stop();
            drawerSettled();
            lap("drawer");
            // Always the same height, eight of home's rows, kept until it
            // closes, so the card is the same shape however much home
            // holds and its rows fill it to the foot, none held under the
            // last.
            tall = sizedFor(homeFound ? matches : homeKept);
            // Before niri hands over the keys, so the first one lands.
            prompt.take();
            lap("keys");
            // The gutter as wide as every place's.
            gutterDigits = leastDigits;
            numberDigits = 1;
            noteDigits();
            lap("digits");
            // Weighed once an opening, not on every mode change, which
            // walks every thing's verbs.
            openVerbsWeighed = footVerbsWeigh();
            lap("verbs");
            // The foot's room once the line is back on the find: set
            // before, the rows noted their keys while it was still in
            // the normal it closed in, and the find opened with normal's
            // room, cutting the glance's date and charge.
            footReset();
            lap("foot");
            // Into a place, its steps come next (into), and its rows note
            // their keys as they're listed: noted here, with the steps let
            // go, a kept place's rows were weighed under home's key, and
            // home's own weighed again after (ZINAWZ, 2026-11-11).
            if (!openingInto)
                noteKeys();
            lap("noting");
            if (toldOnOpen.length > 0)
                sayTold(filling);
            Report.say(`stands ${standing.said}`);
            lap("telling");
            if (openAsked >= 0) {
                openParts = parts;
                openWorkDone();
                afterFrame(openDrawn);
            } else if (filling) {
                fillParts = parts;
                fillWorked = KeyTimes.now() - began;
            }
        } else {
            // An ask closing with it says no, as Escape would, and is
            // never asked again.
            const closing = asked;
            asked = null;
            if (closing !== null)
                closing.no();
            screenHere = focusedScreen;
            // Words typed for an ask, a talk's or a password, are never kept.
            trials.closed(asking || closing !== null ? "" : prompt.text);
            spotsDue = true;
            spotsLater.restart();
            if (unlooked.length > 0 || unready.length > 0)
                readying.start();
        }
    }

    // What each source made as the launcher opened or closed, and how many
    // texts were made ready to match, said once it has settled. The first
    // opening after each start took the shell's heap from about 60 to 260
    // MB within a second (2026-10-30, 22:50), which a copy of the shell on
    // the same data didn't do, so the shell names it from what it makes.
    // Closing counts the spots made after it too.
    property var madeFrom: ({ rows: {}, texts: 0, changes: {}, when: "" })
    // How often each source has said it changed (its things, an answer or
    // its rows), kept in place so counting tells no binding. The spots a
    // closing remakes come from what changed, if anything did, so the line
    // says which did, to learn from Joel's own shell whether remaking them
    // only after a change would spare most closings (2026-10-31).
    readonly property var changesIn: ({})
    function tallies(counted) {
        const by = {};
        for (const source of sources)
            by[source.settings?.name ?? ""] = source.tally?.[counted ?? "rows"] ?? 0;
        return by;
    }
    // When the launcher was last asked to open, as its chord asks, on the
    // monotonic clock its keys are timed by, or -1 while no opening waits
    // for its frame; how long each part of that opening's own work took,
    // and all of it, from the ask until it could draw; and each of
    // the last openings, from its ask to its first frame, with the rows
    // made by then, said in the journal as it's drawn. The first since the shell
    // started makes every source's rows it reads, which is the one Joel
    // meets after each switch (Y2YBTS, 2026-11-10: the start is slow), so
    // it says so, and the keeps-pace check times it under load.
    property real openAsked: -1
    // Where the heap stood against the collector as the opening was asked,
    // once its room was left, so an opening the collector stalled says how
    // much room each limit had then (Collector.standingSaid). Read without
    // walking the heap, and kept for its own opening as it's felt
    // (Pacing.feltBegun's `asked`), since the next ask reads it again.
    property var openAskedHeap: null
    property var openParts: ({})
    property real openWorked: 0
    // The collector's and the shell thread's clocks at the ask and as its
    // working was done, so its line says what the thread ran, waited for a
    // CPU and slept of it, and what the collector took: Joel's openings
    // into Now asked 15 to 22 ms, six of 19 over 50 ms to the frame, with
    // nothing said of why (2026-11-21).
    property var openAskedClocks: null
    property var openWorkedClocks: null
    property var openingsTimed: []
    property int openingsDrawn: 0
    // Leaves the opening's room over the one left while shut, as an opening
    // is asked and again as `open` turns, since a walk from outside (a
    // link, the terminal, the catalogue's run) opens without an ask and
    // would otherwise open on shutRoom (#7587's council, 2026-11-29). A
    // second ask moves no ceiling (heap.h's leaveRoom). An idle collection
    // still running from before a closing whose own collection hasn't come
    // yet leaves no room of its own over this one (idleCycleEnded). What
    // the time shut cost is said at the first of them (shutFrom).
    function leaveOpeningRoom() {
        if (shutFrom !== null) {
            console.info(Collector.shutSaid(shutFrom, KeyTimes.now(), Heap.collected(),
                Heap.standing().chunks));
            shutFrom = null;
        }
        Heap.leaveRoom(openingRoom);
        if (idleCycle !== null && idleCycle.end < 0)
            idleCycle = Object.assign({}, idleCycle, { leaves: false });
    }
    function askedToOpen() {
        toldFromOutside += 1;
        // A chord into a place while it's open asks here and does the
        // place's work without opening again, so it counts as heard.
        idleShown = KeyTimes.now();
        if (!open && !opening) {
            leaveOpeningRoom();
            openAskedHeap = Heap.standing();
            idleChunksFrom = openAskedHeap.chunks;
            openAsked = KeyTimes.now();
            openAskedClocks = feltClocks();
            openWorkedClocks = null;
            openSettled = -1;
            openSettling = null;
            openBegun = -1;
            forgetFirstFrame();
            openKept = false;
            openAskedWeighings = keysWeighings;
            openAskedRedone = redone();
            presentedBegin(openAsked);
            openChord = "";
            openLaps = Laps.begun(openAsked);
        }
    }
    // The opening's own work from its ask, said in laps, so the first
    // opening since a start says which of it ran slow: it worked 15 to 29
    // ms where later ones worked 4, said only as "showing" (5FWIUS's
    // finding, 2026-11-19). "asking" is all from the ask to the opening's
    // start, but for a kept place's "kept rows", its rows and steps made,
    // what giving the card them sets off at once, as "kept card's steps",
    // "clearing", "rows", "choice" and "height" and then "kept card", and
    // "letting go", the hold let go and the opening named (intoKept).
    // "showing" is now only what `opening` turning moves.
    property var openLaps: Laps.begun(-1)
    // A step's acts in laps, as an opening's are, closed by the provider
    // whose verbs make them: For You's took a median 12 ms of making 2 to
    // 16 rows, with nothing saying which of its bands it went on (Joel's
    // journal from 2026-11-23). Only while inside() makes a step's acts.
    property var stepLaps: Laps.begun(-1)
    function stepLap(name) {
        Laps.lap(stepLaps, name, KeyTimes.now());
    }
    function openLap(name) {
        if (openAsked >= 0)
            Laps.lap(openLaps, name, KeyTimes.now());
    }
    // A part of the lap under way said apart, from `began` to now, and
    // taken out of that lap (Laps.split).
    function openSplit(name, began) {
        if (openAsked >= 0)
            Laps.split(openLaps, name, began, KeyTimes.now());
    }
    // The named work run from the opening's own work being done until its
    // line is said, or null outside it: an ask opening a place whole
    // steps into it there, and three such into Agents spent 109 to 128 ms
    // settling for 13 to 17 working, with nothing saying in what (Joel's
    // journal, 2026-12-02, 18:50). The launcher's "opening" runs each
    // source's own opening inside it, and work still running as the ask is
    // done runs past the settling, so its line gives each moment to the
    // work begun last, cut to the settling (Laps.settlingSaid).
    property var openSettling: null
    function settlingSpan(name, from) {
        if (openAsked >= 0)
            Laps.heard(openSettling, name, from, KeyTimes.now());
    }
    // When the ask that opened it was done, every binding the opening
    // changed made again with it, and when the frame that draws it began:
    // what's left of an opening's time past its own work is the shell
    // settling, then waiting for a frame, then drawing it, said apart so
    // a slow one says which held it (Joel, 2026-11-10: 6,184 ms to the
    // frame for 107 ms of its own work).
    property real openSettled: -1
    // How many times the foot had weighed rows by the ask, and by the
    // opening's first frame, or -1 before it.
    property int openAskedWeighings: 0
    property int openFirstWeighings: -1
    // And how many of the head's words were drawn to be measured, and how
    // often the rows drawn were told a place before they gave way to its
    // own, by the ask and by the first frame, or null before it.
    property var openAskedRedone: ({})
    property var openFirstRedone: null
    function redone() {
        return { measured: prompt.crumbsMade + prompt.stepsMade, toldEarly: rowsToldEarly,
            toldLate: rowsToldLate,
            blocked: markBlocked };
    }
    property real openBegun: -1
    function askDone() {
        if (openAsked >= 0 && openSettled < 0)
            openSettled = KeyTimes.now();
    }

    // When the chord that asked for this opening ran launcher-say, on the
    // wall clock in ms, and how long the shell took to hear it: Joel feels
    // the time from his chord, and a shell busy with other work hears it
    // late, which the time from hearing it can't show (WCJQSG, 2026-11-10:
    // "to its frame" isn't what he feels; he feels how long until it's
    // usable). -1 for an ask that didn't say, as qs ipc's don't.
    property real chordAt: -1
    property real chordHeardAfter: -1

    // A chord pressed while the shell restarts waits in launcher-say until
    // this one listens, and Joel, seeing nothing open, presses it again, so
    // several arrive at once (launcher-say/src/main.rs). Once the first has
    // opened the launcher, one said before this shell started never shuts
    // it, since he can't have seen what it would shut.
    readonly property real startedAt: Date.now()
    function waitedOut(chord) {
        if (chord === "" || !(open || opening) || Number(chord.slice(1)) * 1000 >= startedAt)
            return false;
        console.info("launcher: a chord said before the shell started came after one that"
            + " opened it, so it shuts nothing");
        return true;
    }
    function chordHeard(word) {
        if (word !== "")
            chordLate(Number(word.slice(1)) * 1000);
        if (open || opening || word === "") {
            chordAt = -1;
            return;
        }
        chordAt = Number(word.slice(1)) * 1000;
        chordHeardAfter = Date.now() - chordAt;
    }

    // A chord heard over a second after it ran found the shell's thread
    // held, whatever held it, and is said with when it ran, so the journal
    // beside it can be read for why. Joel's first Super+E after a restart
    // was heard about 17 s late, with two more pressed behind it, and
    // nothing the shell said showed it: its opening, timed from the ask,
    // took 168 ms (2026-11-12, 16:33). Every chord is told, not only one
    // that opens, since those pressed behind it are the ones he waited on.
    readonly property int chordHeldPast: 1000
    function chordLate(at) {
        const late = Math.round(Date.now() - at);
        if (late > chordHeldPast)
            console.info(`launcher: heard a chord ${late} ms after it ran at`
                + ` ${Qt.formatDateTime(new Date(at), "hh:mm:ss.zzz")}, the shell held`);
    }

    // The chord's toggle: shut while shown, and opened while shut, from
    // what's kept where it can be (opening), or else made whole first, as
    // the first opening since the shell started is, with nothing kept.
    function toggled() {
        // While the screen may be shared, home opens whole, never from the
        // card kept before the share, which can name a waiting ask or a
        // copy (Wanted.opensKept); that opening isn't one said whole.
        openedShared = !open && !opening && !Wanted.opensKept(screenShared());
        if (openedShared)
            console.info(`launcher: home opened afresh, as ${sharedWhy()}`);
        if (opening)
            unopened();
        else if (open)
            open = false;
        else if (!openedShared && (homeHeld || homeRescued()))
            beginOpening();
        else
            wakeOpen();
    }
    property bool openedShared: false
    // Whether another program may be seeing the screen, as Asks and Copies
    // hide by (launcher/Shared.js), failing closed until niri has said.
    // Worked out afresh at each gate, so none rests on a binding having
    // heard its inputs change.
    function screenShared() {
        return Shared.hidden(Niri.castsHeard, Niri.casts, Recorder.windowSession);
    }
    // Only for hearing a share begin (sharedMidOpening). It reads the same
    // function, whose every input the binding hears, so the two can't drift.
    readonly property bool screenMayBeShared: screenShared()
    onScreenMayBeSharedChanged: Qt.callLater(sharedMidOpening)
    // A share begun while the card shows what it kept, before its fill or
    // before home is found after it, would be shown those rows, made before
    // it, until niri presents the kept frame, up to half a second on
    // (fillUnpresented), so the opening is filled in, or home found, at once
    // (Wanted.sharedMidOpening). It's done a turn later, once Niri and the
    // daemon have said all they were saying and each source's own hiding
    // has turned, so the fill reads them whole. A card still waiting on
    // niri's size is filled too, as a click fills it, since what it shows
    // may not be seen. The wait for niri is left armed, so a fill that
    // throws before the card opens is still tried again half a second on
    // (presentedFill); one that throws after is as any fill's throw is.
    function sharedMidOpening() {
        const how = Wanted.sharedMidOpening({ shared: screenShared(),
            unfilled: opening && !open, finding: fillFinding });
        if (how === "find") {
            fillFound("share");
            if (fillFoundHome && !fillFoundThrew)
                console.info(`launcher: home found at once, as ${sharedWhy()}`);
            return;
        }
        if (how !== "fill")
            return;
        const name = openInto === "" ? "home" : openInto;
        filled("share");
        console.info(`launcher: ${name} filled in at once, as ${sharedWhy()}`);
    }
    // Why it may be, for the journal: a cast seen, or niri yet to say.
    function sharedWhy() {
        return Shared.why(Niri.castsHeard, Niri.casts, Recorder.windowSession);
    }

    // Home is held again once a closed card is clear, so every chord but
    // the first since a start draws from what's kept. Joel's chords at
    // 15:05 and 15:06 opened whole, in 199 and 160 ms, after one that had
    // made home and closed at 15:00, though no way of closing tried on a
    // nested niri left it unheld (2026-11-12). One found unheld says why,
    // and is held there and then from home as last kept, since that draws
    // as a kept opening does and is filled in after its frame all the same.
    property string homeUnheld: "the shell started"
    // Whether home was meant to be kept by now: after an opening, or once
    // warming's pass has ended, which keeps it for the first. An opening
    // before that is made whole by design, so neither homeRescued nor
    // openedWholeSaid speaks of it.
    readonly property bool homeMeantKept: openingsDrawn > 0 || warmingDone
    function unhold(why) {
        homeHeld = false;
        homeUnheld = why;
    }
    // Each way it opens whole after the first says so too: 19 of Joel's
    // chords into home opened whole over three days, 92 to 247 ms to their
    // frames, with no line saying home wasn't held, so none was kept or it
    // couldn't be held again (2026-11-14).
    function homeRescued() {
        if (homeKept.length === 0) {
            // The first since a start too, once the pass has ended: one it
            // left unheld opened whole unsaid.
            if (homeMeantKept)
                console.warn("launcher: home wasn't held as its chord came, and none was"
                    + ` kept: ${homeUnheld}`);
            return false;
        }
        console.warn(`launcher: home wasn't held as its chord came: ${homeUnheld}`);
        keepHome();
        if (!homeHeld)
            console.warn(`launcher: home couldn't be held again: ${homeUnheld}`);
        return homeHeld;
    }
    // Home opened whole once it was meant to be kept (homeMeantKept) says
    // what opened it and how home stood: Joel's at 17:11 took 114 ms to its frame with neither line
    // homeRescued says, though only it opens one whole (2026-11-14), and
    // his first after the 20:19 start, 224 ms presented, said nothing of
    // who opened it (2026-11-16). Its callers are read from the stack, by
    // file and line.
    function openedWholeSaid() {
        const by = (new Error().stack ?? "").split("\n").slice(1, 7)
            .map(frame => frame.replace(/@.*\//, "@")).join(" < ");
        console.warn(`launcher: home opened whole, held ${homeHeld}, ${homeKept.length} rows`
            + ` kept, last unheld as ${homeUnheld}, by ${by}`);
    }

    // An opening not kept opens with every source asleep (Provider.qml),
    // so each wakes in turn as it opens (wakeEach) rather than all at once,
    // in whichever part first reads them, where the rows they make would be
    // said as that part's: Joel's first opening at 13:04 said 165 ms of
    // forgetting, which was capture's and windows' 159 rows (Y2YBTS,
    // 2026-11-10). Each sleeps on its own flag, so waking one makes only
    // its own wanted again.
    property var openWoke: ({})
    property bool wakingEach: false
    function wakeOpen() {
        for (const source of sources)
            source.asleep = true;
        wakingEach = true;
        open = true;
    }
    function wakeEach() {
        const took = {};
        if (!wakingEach)
            return took;
        wakingEach = false;
        for (const source of sources) {
            const began = KeyTimes.now();
            source.followsOpen = true;
            source.asleep = false;
            took[source.settings?.name ?? ""] = KeyTimes.now() - began;
        }
        return took;
    }
    function wokenSaid(took) {
        const most = Pacing.openingParts(took).split(", ").slice(0, 4).join(", ");
        return Object.values(took).some(ms => ms >= 1) ? ` (${most})` : "";
    }

    // Home made and kept a few seconds after the shell starts, one source
    // a turn so nothing the shell draws waits long on it, so the first
    // opening after a start draws from what's kept as every later one
    // does. Made on its chord instead, Joel's first opening after a switch
    // made 328 rows and took 1,196 ms to its frame (2026-11-10, 13:04). One
    // opened before it's done is made whole, as it was.
    // Each place a chord opens is kept first, a turn each, so the first
    // chord into it draws from what's kept too: only a place a chord had
    // opened before was, so all 22 of Joel's first chords into a place
    // since a start took 70 to 413 ms to the frame, every later one 13 to
    // 35 (2026-11-11, read by the shell's pid). Home is held only once
    // they're kept. This is the one pass that makes rows while shut, once
    // a start, but for the notices' laid ahead (layLedAhead): a source
    // changing later is caught up by the chord's fill.
    // An opening meanwhile puts it off until the launcher is shut again,
    // where it carries on from the turn it reached: it stopped for good,
    // so Joel's first chord 14 s after a start made 1,328 rows and took
    // 1,024 ms to be presented (2026-11-12, 13:16). It begins once the
    // shell's own start is done, about a second and a half after its
    // configuration loads, rather than six: his chord 3 s after one found
    // nothing kept (10:16).
    property int warmed: -1
    // Whether the pass has had its last turn, which keeps home.
    property bool warmingDone: false
    // Whether the card is drawn once, whole, as the pass ends, so its
    // first opening isn't Qt Quick's first drawing of it. Clear, the
    // renderer skips the card's whole tree, so its glyphs, materials and
    // batches were made by the first opening since the shell started:
    // Joel's took 47 and 58 ms, 19 and 24 of it drawing, where later ones
    // drew in 1 to 4 (2026-11-16 and 17). Drawn all but clear, at 0.01,
    // it was drawn see-through, blended as no opening draws it, so what
    // an opening draws whole was still first drawn by the first opening.
    // A builder's nested niri doesn't tell the two apart (both drew a
    // first opening in 1 to 15 ms over nineteen runs, 2026-11-19),
    // so Joel's first opening after the switch says whether it holds. The
    // card is then off the screen for two frames but for the surface's
    // one pixel, its bottom right, which is past the shadows' reach and
    // clear. While the screen may be shared it's drawn all but clear as
    // before (`primedWhole`), since the card can name an ask or a copy.
    property bool priming: false
    property bool primedWhole: false
    // Whether priming is ending, so the card's fall to clear doesn't keep
    // home or collect as a closing would.
    property bool primeEnding: false
    // The frames swapped since priming began: the second has the card.
    property int primedFrames: 0

    // Ends priming, saying `how` it ended, so a first opening that still
    // draws long can be told from one the drawing didn't reach.
    function primeEnd(how) {
        primeOver.stop();
        if (!priming) {
            return;
        }
        console.info(`launcher: drawing the card ahead ended ${how}, `
            + (primedWhole ? "whole" : "all but clear, as the screen may be shared"));
        primeEnding = true;
        try {
            priming = false;
        } finally {
            primeEnding = false;
        }
        ledSoon();
    }

    // An opening while priming ends it, since the card is then drawn
    // anyway, and its closing must fall all the way to clear.
    onCardUpChanged: {
        if (cardUp)
            primeEnd("cut short by an opening");
        else
            feltHeard(KeyTimes.now());
    }

    // Priming ends after three seconds even with no frame swapped, as when
    // niri draws none for an output that's off: the card unseen costs
    // nothing meanwhile, and a loaded builder's two frames can take one.
    Timer {
        id: primeOver
        interval: 3000
        onTriggered: root.primeEnd(`after 3 s, ${root.primedFrames} frames swapped`)
    }
    property real warmedTook: 0
    // Where the pass's time went between its turns, said as it ends: at a
    // switch its 83 turns made rows for 350 ms but ended 10 s after the
    // configuration loaded, against 4 s at the switches before, and
    // nothing said what the shell did meanwhile (2026-11-13, 00:52).
    property real warmedFrom: -1
    property real warmedLast: -1
    property real warmedWaited: 0
    property string warmedWaitedAfter: ""
    property string warmedTurn: ""
    property int warmedPutOff: 0
    function warmedTurnBegins(began) {
        if (warmedFrom < 0)
            warmedFrom = began;
        if (warmedLast >= 0 && began - warmedLast > warmedWaited) {
            warmedWaited = began - warmedLast;
            warmedWaitedAfter = warmedTurn;
        }
    }
    function warmedTurnEnds(turn) {
        warmedLast = KeyTimes.now();
        warmedTurn = turn;
    }
    Timer {
        id: warmingBegins

        interval: 1500
        running: true
        onTriggered: root.warmNext()
    }
    Timer {
        id: warmingOn

        // A frame's room between sources, so the shell's own drawing and a
        // chord pressed meanwhile come between them.
        interval: 16
        repeat: true
        onTriggered: root.warmNext()
    }
    function warmNext() {
        if (open || opening) {
            warmingOn.stop();
            warmingBegins.restart();
            warmedPutOff += 1;
            // A wait an opening made is the opening's, not the shell's.
            warmedLast = -1;
            return;
        }
        const began = KeyTimes.now();
        warmedTurnBegins(began);
        warmed += 1;
        if (warmed < sources.length) {
            sources[warmed].warming = true;
            sources[warmed].warming = false;
            warmedTook += KeyTimes.now() - began;
            warmedTurnEnds(sources[warmed].settings?.name ?? "a source");
            warmingOn.start();
            return;
        }
        const place = warmed - sources.length;
        if (place === 0) {
            choicesStale = true;
            freshen();
        }
        if (place < chordPlaces.length) {
            warmPlace(chordPlaces[place]);
            warmedTook += KeyTimes.now() - began;
            warmedTurnEnds(`${chordPlaces[place]} kept`);
            warmingOn.start();
            return;
        }
        const led = place - chordPlaces.length;
        if (led < ledPlaces.length) {
            warmLed(ledPlaces[led]);
            warmedTook += KeyTimes.now() - began;
            warmedTurnEnds(`${ledPlaces[led]} kept`);
            warmingOn.start();
            return;
        }
        // Read once, as the first is due, so each turn keeps the next. A
        // throw as they're read, or as one is kept (warmOver), is said and
        // passed over, so the pass still ends by keeping home: one thrown
        // here left every opening of a lab shell whole, home never held.
        if (warmedOvers === null) {
            try {
                warmedOvers = oversToWarm();
            } catch (thrown) {
                warmedOvers = [];
                console.warn("launcher: nothing was kept over a window as the shell"
                    + ` started: ${thrown}`);
            }
        }
        const over = led - ledPlaces.length;
        if (over < warmedOvers.length) {
            const one = warmedOvers[over];
            if (warmOver(one))
                warmedOversKept.push(`${one.name} over ${JSON.stringify(one.under)}`);
            warmedTook += KeyTimes.now() - began;
            warmedTurnEnds(`${one.name} kept over ${one.under}`);
            warmingOn.start();
            return;
        }
        // What was kept over, said once: by the count of places alone, a
        // pass that kept none over any window read as one that kept all.
        if (warmedOversKept.length > 0)
            console.info("launcher: kept ahead as the shell started: "
                + warmedOversKept.join(", "));
        warmingOn.stop();
        // Home is found with no place held, as the last place kept left
        // its step held.
        unhold("warming was finding home");
        keeping = true;
        try {
            held = [];
            homeDepth = 0;
            restart("");
        } finally {
            keeping = false;
        }
        keepHome();
        // Ahead of the first opening, which otherwise weighs them as its keys are due.
        footVerbsWeigh();
        warmingDone = true;
        ledSoon();
        // Not after a parting word, whose fade would carry the card's
        // rise and fall past primeEnding's guard, and which was drawn as it
        // opened anyway.
        // Nor after any opening, which drew the card already.
        if (!cardUp && parting === "" && !fading && openingsDrawn === 0) {
            primedFrames = 0;
            priming = true;
            primedWhole = !screenShared();
            primeOver.restart();
        }
        // Home not held as the pass ends says why, since its first chord
        // is then made whole with nothing saying so: Joel's first after
        // the 20:19 switch took 193 ms to its frame, though this pass had
        // said home was kept (2026-11-16).
        if (!homeHeld)
            console.warn(`launcher: home wasn't held as the shell started: ${homeUnheld}`);
        warmedTook += KeyTimes.now() - began;
        // Which sources made them, the most first, as madeSaid says an
        // opening's: the shell's weight follows the rows made as it starts,
        // 45 MB of live script and 150 of jemalloc after starts making
        // about 5,300, 70 and 174 after those making 9,400 (Joel's journal,
        // 17 to 19 November), and only this line can say whose they were.
        // Rows made, not held: one made again, or by an opening meanwhile,
        // counts each time.
        const tallied = tallies();
        const rows = Object.values(tallied).reduce((sum, each) => sum + each, 0);
        const most = Most.said(tallied, 8);
        console.info(`launcher: home and ${Object.keys(placesKept).length} places kept as the`
            + ` shell started, ${rows} rows made${most === "" ? "" : ` (${most})`} in`
            + ` ${Math.round(warmedTook)} ms over`
            + ` ${warmed} turns, spread over ${Math.round(KeyTimes.now() - warmedFrom)} ms,`
            + ` the longest wait between them ${Math.round(warmedWaited)} ms after`
            + ` ${warmedWaitedAfter || "none"}`
            + (warmedPutOff > 0 ? `, put off ${warmedPutOff} times by an opening` : ""));
    }

    // The places a chord opens straight into, as the desktop's binds say
    // (Shortcuts.actions' opens), but one that leads somewhere deeper as
    // it opens, as Keyboard does into the program in use's keys, since
    // what that leads to is known only as its chord is pressed.
    readonly property var chordPlaces: [...new Set(Shortcuts.actions.map(action => action.opens))]
        .filter(name => plainPlace(collections.find(one => one.settings.name === name), name))
    // A place that is a source's own and that no source leads to, nor
    // leads deeper as it opens (`leading`), so what it opens into is known
    // before it's asked: a chord's place is kept, and listed now, by it.
    function plainPlace(source, name) {
        return !!source && typeof source.leading !== "function"
            && !sources.some(one => one.leadsInto?.includes(name));
    }

    // The places a source leads to that Super+N opens (Notifications.qml's
    // history), kept as the chords' are: only a chord's were, so each
    // shell's first Super+N opened them whole, 99 ms to its frame after
    // both of Joel's starts, while every later one drew from what was kept
    // in 13 to 30 (2026-11-15 and 16).
    readonly property var ledPlaces: ["onScreen", "notices"]

    // Keeps a place a source leads to as its walk would leave it, each row
    // it steps through held as a step, but stepping into none, since a
    // step in tells its source it opened, and the notices on screen count
    // as seen once stepped into (Now.qml's onScreenRow). No rows are kept,
    // since they're listed as they stand as it opens (ledListing).
    function warmLed(name) {
        const led = leadingTo(name);
        if (placesKept[name] || led === null)
            return;
        unhold(`warming was keeping ${name}`);
        keeping = true;
        try {
            held = [placeStep(led.leading)].concat(led.rows.map(row =>
                Object.assign(here(), { key: steadyId(row), row: row, rows: [] })));
            homeDepth = held.length;
            matches = [];
            keepPlace(name);
        } finally {
            keeping = false;
        }
    }

    // A place a source leads to is kept with no rows (warmLed), so its
    // first opening laid rows of a kind the card had never held: two
    // shells' first Super+N onto the notices on screen laid them in 19 and
    // 13 ms, where later ones laid them in 3 to 7 (Wanted.laidAhead). So
    // its rows are laid in the shut card once a start, as soon as it lists
    // a notice. Home is put back and held in the same turn, so no chord
    // finds the card on another place, and nothing is stepped into, so the
    // notices stay unseen, as warmLed leaves them. `ledLaid` holds which
    // are laid since the shell started, and `ledDue` whether a try is owed.
    readonly property var ledLaid: ({})
    property bool ledDue: true
    // What a led place lists has come (Notifications.qml's onCame), so
    // it's laid once the shell has had a moment with it. With each laid
    // already it owes nothing (Wanted.ledAllLaid).
    function ledCame() {
        if (Wanted.ledAllLaid(ledPlaces.map(name => ({ laid: ledLaid[name] === true })))) {
            Report.say("laid ahead already");
            return;
        }
        ledDue = true;
        ledSoon();
    }
    // The notices' rows are told on a watch of their own, which may tell
    // one after it came, so each telling asks as its coming does.
    Connections {
        target: root.sourcesNamed.notices ?? null

        function onChanged() {
            root.ledCame();
        }
    }
    // Asked as the pass that keeps the places ends, as the card is drawn
    // ahead and as it falls clear too, each of which leaves it shut.
    function ledSoon() {
        const asked = Wanted.ledAsk({ due: ledDue, running: ledAhead.running,
            askedAt: ledAskedAt }, KeyTimes.now());
        ledAskedAt = asked.askedAt;
        if (!asked.restarts)
            return;
        // Said, so a test holds that what owes no try asks for none.
        Report.say("laying ahead asked");
        ledAhead.restart();
    }
    // When the try now waited for was first asked.
    property real ledAskedAt: 0
    // Half a second on, so what came is drawn first and the notices'
    // daemon has said its rows, and a second one in that time waits its
    // half second from there, though not for ever (Wanted.ledAsk).
    Timer {
        id: ledAhead

        interval: 500
        onTriggered: root.layLedAhead()
    }
    // A try that laid nothing says why in the journal, once until it
    // changes, since that's where a late first laying is looked into.
    property string ledNoted: ""
    function ledNote(why) {
        if (why === ledNoted)
            return;
        ledNoted = why;
        console.info(`launcher: ${why}`);
    }
    function layLedAhead() {
        const stands = {
            places: ledPlaces.map(name => ({ name: name, kept: !!placesKept[name],
                laid: ledLaid[name] === true })),
            warmed: warmingDone,
            // Clear, not `fading`, which stays set from a parting word's
            // close until the next opening, so nothing was laid after a copy.
            shut: !cardUp && parting === "" && !priming && card.opacity === 0,
            homeHeld: homeHeld,
            // Only for what a try put off says of it (Wanted.laidAheadWaits).
            up: cardUp,
            drawnAhead: priming
        };
        const ahead = Wanted.laidAhead(stands);
        ledDue = ahead.later;
        // Each outcome is said, so a test waits on a try rather than a time.
        if (ahead.later) {
            ledNote(`laying ahead put off, ${Wanted.laidAheadWaits(stands)}`);
            Report.say("laying ahead put off");
            return;
        }
        // One that lists no notice yet is left for the next to come or be told.
        const listed = ahead.lay.map(name => ({ name: name, rows: ledListing(name) ?? [] }))
            .filter(place => Wanted.holdsNotice(place.rows));
        if (listed.length === 0) {
            if (ahead.lay.length > 0)
                ledNote(`laid ahead nothing, ${ahead.lay.join(" and ")} listing no notice`);
            Report.say("laid ahead nothing");
            return;
        }
        const began = KeyTimes.now();
        const laid = [];
        unhold("a place's rows were being laid ahead");
        keeping = true;
        try {
            for (const place of listed) {
                held = placesKept[place.name].held;
                homeDepth = placesKept[place.name].depth;
                const drawn = rowsDrawn;
                matches = place.rows;
                current = 0;
                ledLaid[place.name] = true;
                // How many rows the list made or took back for it, which
                // is what laying ahead is for, not how many it was given
                // or its model holds: those are as many with none made.
                laid.push({ name: place.name, rows: rowsDrawn - drawn });
            }
        } finally {
            keeping = false;
            keepHome();
        }
        const each = laid.map(place => `${place.rows} rows of ${place.name}`);
        ledNoted = "";
        console.info(`launcher: laid ahead ${each.join(" and ")} in`
            + ` ${Math.round(KeyTimes.now() - began)} ms, home put back after them`);
        Report.say(`laid ahead ${laid.map(place => `${place.name} ${place.rows}`).join(" ")}`);
    }

    // Keeps a place as its chord would leave it, its rows listed whole,
    // while shut and without telling its source it opened, since a source
    // may mark what it shows as seen (PastNotices.opened).
    function warmPlace(name) {
        const source = collections.find(one => one.settings.name === name);
        if (placesKept[name])
            return;
        // The card holds the place now, not home, until the pass ends by
        // keeping home again, so an opening meanwhile finds home first.
        unhold(`warming was keeping ${name}`);
        keeping = true;
        try {
            held = [placeStep(source)];
            homeDepth = held.length;
            restart("");
            keepPlace(name);
        } finally {
            keeping = false;
        }
    }

    // The chords' places whose rows follow the window they open over, as
    // Shortcuts' do, each over the bare desktop and over each kind of
    // window open as the shell warms, the kind in front last so it's the
    // newest kept (Wanted.oversWarmed). A place that leads deeper as it
    // opens was never kept ahead (chordPlaces), so every shell's first
    // Shortcuts opened whole, as did the first over each kind of window
    // after it: 60 ms to its frame on Joel's machine against 12 as kept,
    // and his shell started seven times that day, once a switch
    // (2026-12-09). The bare desktop's and the front window's are kept
    // whatever else is open (Wanted.oversAhead).
    property var warmedOvers: null
    // Those kept, as the pass's last turn says them.
    readonly property var warmedOversKept: []
    function oversToWarm() {
        const front = cameFrom();
        const windows = Object.values(Niri.windows);
        // Joined by concat: Qt's engine has no flatMap, and with it the
        // whole warm pass threw at this turn and home was never kept.
        return [...new Set(Shortcuts.actions.map(action => action.opens))].reduce((all, name) => {
            const source = collections.find(one => one.settings.name === name);
            if (typeof source?.keptOver !== "function" || typeof source.whileOver !== "function")
                return all;
            return all.concat(Wanted.oversAhead(windows, front, window => source.keptOver(window),
                keptOverMost).map(one => ({ name: name, window: one.window, under: one.under })));
        }, []);
    }

    // Keeps such a place as its chord would leave it over `one.window`:
    // its source told the window, its rows listed whole, and the part it
    // leads into held as a step with its rows listed, as intoWhole's step
    // in leaves them, but stepping into none, since a step in is timed,
    // counted as a look and may teach what was typed (enter). Its source
    // is over the window only while it's kept (KeyMap.qml's whileOver).
    // Says whether the place is held over that now, which keepPlace alone
    // decides: it keeps none whose steps can't be kept, and a throw keeps
    // none.
    function warmOver(one) {
        const source = collections.find(each => each.settings.name === one.name);
        unhold(`warming was keeping ${one.name}`);
        keeping = true;
        try {
            source.whileOver(one.window, () => {
                held = [placeStep(source)];
                restart("");
                const lead = source.leading ? source.leading() : null;
                if (lead) {
                    const into = inside(lead, asThing(lead, collecting), {});
                    held = held.concat([Object.assign(here(),
                        { key: steadyId(lead), row: lead, rows: into ?? [] })]);
                    restart(lead.words?.() ?? "");
                }
                homeDepth = held.length;
                keepPlace(one.name, one.under);
            });
        } catch (thrown) {
            console.warn(`launcher: ${one.name} wasn't kept over ${one.under} as the shell`
                + ` started: ${thrown}`);
        } finally {
            keeping = false;
        }
        return Object.keys(placesKeptOver[one.name] ?? {}).includes(one.under);
    }

    // Whether the opening began from what was kept, and what filled it in:
    // its first frame, or a key, a click or a share begun before that
    // frame was drawn, whose fill's record is made once the frame's is,
    // since it's that opening's; home's, once home is found again after
    // it (fillFound), though each fill is said as it ends. Its sources'
    // waking, done before that frame, waits for the frame's record too.
    property bool openKept: false
    property string openFilledBy: ""
    property var fillEarly: null
    property var wokeEarly: null

    // A second after an opening asked for home as it was kept, rows still
    // unfilled say how they stand as being read (PlaceRow.unfilled), since
    // a reading held that long could mislead: Joel's openings under load
    // took seconds to their frame (2026-11-10).
    Timer {
        id: keptUnfilled

        interval: 1000
        onTriggered: {
            if (root.opening && !root.open)
                root.matches = PlaceRow.unfilled(root.matches);
        }
    }

    // Home as the last opening found it, and whether the closed card holds
    // it, kept (keepHome), so the next opening can draw it at once.
    property var homeKept: []
    // Whether the opening under way is into a place, by its chord (into).
    property bool openingInto: false
    property bool homeHeld: false
    // Whether the card is being put back to home, which searches nothing.
    property bool keeping: false

    // Shows the card as it's kept, taking the keys before niri hands them
    // over so the first one lands, and asks for its frame; nothing else
    // wakes until that frame is drawn (openShown).
    function beginOpening() {
        openLap("asking");
        keptUnfilled.restart();
        openKept = true;
        openFilledBy = "";
        fillEarly = null;
        wokeEarly = null;
        fillPresented = false;
        fillUnpresented.stop();
        openFramesSized = 0;
        openFramesWaited = 0;
        forgetFirstFrame();
        openAskedMade = tallies();
        openLap("tallying");
        // What the last closing left for later is put off, as the opening's
        // own work puts it off once open: its spots made half a second after
        // it, or a minute after that, came between a quick reopening's ask
        // and its first frame, making Network's rows before it (a gate of
        // #2971, 2026-11-10). Shut again unfilled, they're due again.
        spotsLater.stop();
        spotsFreshened.stop();
        leavingLater.stop();
        foundRestsNow();
        openLap("stopping");
        opening = true;
        openLap("showing");
        // Asked once opening, as the card's size follows what it shows.
        openSizedAtAsk = drawnAsAsked();
        openLap("sizing");
        keysHeld = false;
        // Said open from the ask, written off the shell's thread, so a
        // switch waiting on the mark never restarts the shell under the
        // card, which is on the screen before it's filled in (Y2YBTS,
        // 2026-11-11).
        markOpen(true);
        openLap("marking");
        prompt.take();
        openLap("taking");
        // What waits to be told comes with the card, under the keys just
        // taken, as an opening made whole says it: said at the fill, a Go
        // To's why drawn kept stood a frame behind Agents (toldHere). Shut
        // before the fill, it waits again (unopened).
        if (toldOnOpen.length > 0)
            sayTold();
        openLap("telling");
        if (openAsked >= 0) {
            openWorkDone();
            // A copy, and the laps let go, so nothing taken later writes
            // into what this opening says.
            openParts = Object.assign({}, openLaps.parts);
            openLaps = Laps.begun(-1);
        }
        afterFrame(openShown);
    }

    // An opening whose rows changed the card's height grows or shrinks the
    // surface, and niri answers the new size on this thread. A frame can
    // be swapped before that answer is taken, one Joel never sees: filled
    // in on it, the thread was held for seconds before the card stood at
    // its size (Joel, 2026-11-10 15:10: "focus leaves my current window
    // right when I hit the key combo", the card 7 s later). So the fill
    // waits for two frames drawn at the size asked, the second begun after
    // the first was given to niri, or 20 frames at most, so a size niri
    // never gives can't hold it. One already at its size as it was asked
    // for, as the surface keeps it while closed, moves in its first frame,
    // so that one is filled in.
    property int openFramesSized: 0
    property int openFramesWaited: 0
    property bool openSizedAtAsk: false
    // When its first frame was swapped, so its drawing is that frame's
    // own, and the frames waited for niri's size are said apart as sizing.
    property real openFirstDrawn: -1
    // The last opening's first frame, kept past its timing, which forgets
    // openFirstDrawn, so the idle check sees no collection came within
    // 700 ms of it (the framed IPC).
    property real shownFirst: -1
    // And that frame's drawing said apart as a key's is (frameSplit), read
    // as its swap is heard, since the render thread keeps only its last 16
    // frames' times and an opening may wait 20 for its size: Joel's at
    // 10:28 spent 121 ms drawing, unsplit, so nothing said whether its
    // sync or its render held it (2026-11-26). Null where it wasn't read.
    property var openFirstSplit: null
    // The rows each source had made by then, so what's said made before
    // the frame is made before that first one, not by a source while
    // niri's size was awaited. They're counted from the ask, as what the
    // last opening woke can answer after it closed.
    property var openFirstMade: null
    property var openAskedMade: null
    // What an opening's first frame left is let go as it's asked, begun,
    // shut or said, so a whole opening after a kept one shut before its
    // size (unopened), or filled by a key and shut before its record
    // (openDrawn), says its own drawing, not the kept one's frame's.
    function forgetFirstFrame(): void {
        openFirstDrawn = -1;
        openFirstSplit = null;
        openFirstMade = null;
        openFirstWeighings = -1;
        openFirstRedone = null;
    }
    function drawnAsAsked() {
        const window = card.Window.window;
        return window !== null && Math.abs(window.width - surface.implicitWidth) < 1
            && Math.abs(window.height - surface.implicitHeight) < 1;
    }

    // Its first frame drawn, the opening is timed to it; drawn at its size,
    // it's filled in.
    function openShown(begun, frame, swappedAt) {
        if (!opening)
            return;
        const sized = drawnAsAsked();
        openFramesSized = sized ? openFramesSized + 1 : 0;
        // Resized after all, it waits for niri's answer as any other does.
        openSizedAtAsk = openSizedAtAsk && sized;
        // The first frame at its size is the first Joel can see the card
        // in: the fill's own when the card was already at its size, else
        // the one a frame before the fill.
        if (openFramesSized === 1)
            presentedSized(frame);
        openFramesWaited += 1;
        if (openFirstDrawn < 0) {
            openFirstDrawn = swappedAt ?? KeyTimes.now();
            shownFirst = openFirstDrawn;
            openFirstSplit = frameSplit({ frame, begun }, openFirstDrawn);
            openFirstMade = tallies();
            openFirstWeighings = keysWeighings;
            openFirstRedone = redone();
        }
        if (openFramesSized < (openSizedAtAsk ? 1 : 2) && openFramesWaited < 20) {
            afterFrame(openShown);
            return;
        }
        // One never answered at its size is filled anyway, rather than
        // left shut, and said, since it shows at a size it wasn't asked.
        if (openFramesSized === 0)
            Report.say(`filled an opening not at its size, after ${openFramesWaited} frames`);
        openDrawn(undefined, undefined, swappedAt);
        // Filled once niri has presented that frame, not as it's swapped:
        // filled at once, niri presented the kept frame a median 132 ms
        // after it was drawn, against 33 ms for a letter's, since the
        // fill's work held it back, and 20 ms once the fill waited (a lab
        // of 24 kept openings a side on nested niri, 2026-11-11). Joel's
        // wait runs to the frame he sees. A frame niri hasn't said it
        // presented within `fillUnpresented` is filled anyway, and one
        // already presented, or on a surface niri can't say of, at once.
        // Niri always says a frame was presented or discarded, so that
        // wait only guards one that never answers; a key fills at once.
        if (presentedFrom >= 0) {
            fillPresented = true;
            fillUnpresented.restart();
        } else {
            filled("frame");
        }
    }
    property bool fillPresented: false
    // Whether the fill is opening a kept place whole, so its steps aren't
    // timed as Joel's (enter).
    property bool fillingPlace: false
    function presentedFill(by) {
        if (!fillPresented)
            return;
        fillPresented = false;
        fillUnpresented.stop();
        filled(by);
    }
    Timer {
        id: fillUnpresented

        // Past 100 ms, every one of five openings on a builder running
        // the gate's other nested niris beside it filled unpresented,
        // niri slow to present there, though each was presented alone.
        interval: 500
        onTriggered: root.presentedFill("unpresented")
    }

    // A key reaching the line, before it does anything: a card shown from
    // what it kept is filled first, and a landing still waiting goes, so
    // the key acts on what's there and nothing moves the cursor after it.
    function keyPressing() {
        filled("key");
        // Whatever the key does, it does to sources that have followed the
        // open: the line, a mode, an act and a step each read a row's
        // source, some before anything says rows are wanted (a round's
        // findings, 2026-12-08).
        followRest("a key");
        fillFound("key");
        cursorTaken();
    }

    // Joel took the cursor, by a key, a chord or a click on a row: a landing
    // still waiting goes, and so does a look a link named before the looks
    // were told, so nothing walks him back to For You once they are (#6583's
    // first review, F41, F51 and F52).
    function cursorTaken() {
        landOn = Steady.landing(landOn, { key: true }).waiting;
        lookLetGo();
    }

    // Brings a card shown from what it kept up to now: open, every source
    // it reads wakes, home is found again where its rows stand, after its
    // frame (fillFound), and its drawer comes. A key or a click before its
    // first frame is drawn does this first, so it acts on what's there
    // now, never on what was kept, and a share begun before then does it
    // a turn on (sharedMidOpening), so what was kept leaves the screen.
    function filled(by) {
        if (!opening || open)
            return;
        openFilledBy = by;
        const began = KeyTimes.now();
        fillFrom = feltFrom < 0 ? -1 : began - feltFrom;
        // Its sources wake a few a frame from the next (wakeNext), so the
        // place a chord opened is found again here from what each made
        // last, and home in the first slice, before any wakes (fillFound).
        // Each part of the fill is felt by its own name inside filling,
        // which held 31 to 68 ms of Joel's openings' longest stalls with
        // nothing saying which part (BXNMUC, 2026-11-14, 09:18 to 09:45).
        const joinedBefore = choicesJoined;
        const ordering = KeyTimes.now();
        wakeQueue = wakingOrder();
        // Each follows the open as it wakes, not in the turn the launcher
        // opens in (Provider.qml's followsOpen), unless its rows are wanted
        // before then: a place a chord opens has its own follow as it's
        // entered, as the source of each step it's drawn holding does here
        // (wantedOf), and the source of a row held becoming, as a quest
        // being carried home holds its session's for minutes. A share begun
        // fills it with every source following, so each one's hiding is
        // read as an open launcher's.
        const late = !wantedEarly && by !== "key" && by !== "click" && by !== "share";
        for (const source of wakeQueue) {
            source.followsOpen = !late;
            source.asleep = true;
        }
        followThose(wantedOf, "a place, step or act held");
        feltSpan("ordering waking", ordering);
        wakeSlices = [];
        waking = true;
        // A place a chord opened, opened whole now, as its chord would.
        const place = openInto;
        const setBefore = stepsSet.times;
        // Cleared however the fill ends, so no later open defers home
        // with no slice to follow.
        fillOpening = true;
        try {
            if (place !== "") {
                const lands = landsOnFill;
                fillingPlace = true;
                try {
                    into(place);
                } finally {
                    fillingPlace = false;
                }
                if (lands !== null)
                    landingOn(lands.wanted, lands.normal);
            } else {
                const opened = KeyTimes.now();
                open = true;
                feltSpan("opening", opened);
            }
        } finally {
            fillOpening = false;
        }
        fillJoined = choicesJoined - joinedBefore;
        fillStepped = stepsSet.times - setBefore;
        wakeBegan = KeyTimes.now();
        feltSpan("filling", began);
        wakeLater();
        // Said as it ends, but its record takes it, and home's rows, once
        // home is found again after it, so a check reading them, as the
        // storm's does, reads those found, never the kept ones the card
        // showed till then.
        fillEarly = fillSaid(KeyTimes.now() - began);
        fillSaidLate();
    }
    // A fill's record made once its frame's is and home is found again,
    // whichever comes last.
    function fillSaidLate() {
        if (fillEarly === null || fillFinding || openAsked >= 0)
            return;
        filledSaid(fillEarly);
        fillEarly = null;
    }

    // Whether a kept opening's sources are waking, and those still to wake,
    // in order, each `asleep` till then (Provider.qml). Each woke inside
    // `open` at once before, and Joel's kept openings stood 195 to 220 ms
    // past their first frame with the thread busy throughout: a fifth of
    // it was Quests sorting as it woke, and a third the collector (a
    // profile of 20:39 to 20:43, 2026-11-10).
    property bool waking: false
    property var wakeQueue: []
    property var wakeSlices: []
    property real wakeBegan: 0
    // Half a frame, so a slice and its frame's drawing fit in one.
    readonly property real wakeBudget: 8
    // Whether each source woken is charged the whole budget rather than
    // the time it took, for a test to see slices end on their budget
    // however quick the builder, and see none if the budget's never
    // held (wakeEachAlone).
    property bool wakeAlone: false
    // Which wait for the next slice is the live one, so the frame and the
    // fallback after it (wakeFallback) wake it once between them.
    property int wakeTurn: 0
    // What the live slice waits behind: the number of the frame that woke
    // it, or its fallback's turn, so two slices behind the same frame or the
    // same fallback read the same however close in time they run.
    property var wakeAfter: null

    // The next slice waits for the frame that draws this one's rows, or
    // for wakeFallback where that frame doesn't come. Niri sends no frame
    // to a surface it doesn't need drawn, and Joel's opening at 04:56:30
    // (2026-11-13) drew its first frame in 89 ms, then waited 6,962 ms for
    // its second slice, until a key drew one: usable 7,877 ms after its
    // chord, every key in it waiting on what hadn't woken.
    function wakeLater() {
        const turn = wakeTurn + 1;
        wakeTurn = turn;
        afterFrame((begun, frame) => wakeAgain(turn, frame));
        wakeFallback.restart();
    }
    function wakeAgain(turn, frame) {
        if (turn !== wakeTurn)
            return;
        wakeTurn = turn + 1;
        wakeAfter = frame ?? `the fallback for ${turn}`;
        wakeFallback.stop();
        wakeNext();
    }

    // Those home's rows read, in home's order, so the rows shown fill
    // first, then the rest, each that waits its turn (Wanted.js's
    // wakesInTurn): Agents, reading Sessions to Reopen and Budgets, made
    // them in the turn the launcher opened in while it was never asleep.
    function wakingOrder() {
        const named = Wanted.sourceNamed(sources, one => one.settings.name,
            id => Words.of(id).provider ?? id);
        const place = id => {
            const category = placeNamed(id)?.category;
            return category ? { stands: category.stands ?? null, holds: holdings(category) }
                : null;
        };
        return Wanted.wakingOrder(Words.home, place, named, sources);
    }

    // Wakes the next of a filling opening's sources, as many as fit in the
    // budget, then waits for the frame that draws what they made, so no
    // slice holds the thread past a frame and a key between two acts on
    // what's there then. Each slice is said by the sources whose rows end
    // it. Typed into, what's typed searches every source already, so the
    // rest wake in one.
    function wakeNext() {
        if (!open || !waking)
            return;
        const after = wakeAfter;
        // The fill's own finding is the first slice, alone, said apart
        // from the sources' (wokeSaid), whose first waits from its end.
        if (fillFinding) {
            fillFoundAfter = after;
            fillFound("slice");
            wakeLater();
            return;
        }
        // A refresh held for the find is the slice after it, waiting for a
        // frame or the fallback as any slice does, so the sources' first
        // waits for its end. It was due when asked, so it's made as then,
        // its pace kept as any refresh's (Pacing.took). The next slice is
        // asked first, so a throw in it stops no waking, and it's said
        // among the slices, so its time is never read as a wait.
        if (refreshHeld) {
            refreshHeld = false;
            if (refreshing.length > 0) {
                wakeLater();
                const began = KeyTimes.now();
                try {
                    refreshDue();
                } finally {
                    wakeSlices = wakeSlices.concat([{ from: began - wakeBegan,
                        took: KeyTimes.now() - began, woke: [], refreshed: true, after }]);
                    feltSpan("a held refresh", began);
                }
                return;
            }
        }
        const budget = typed === "" ? wakeBudget : Infinity;
        const began = KeyTimes.now();
        const slice = [];
        const from = began - wakeBegan;
        // Whether the slice ended on its budget, rather than on the queue
        // running out, said so a check reads which way it ended, not its
        // time.
        let spent = false;
        while (wakeQueue.length > 0) {
            // Held to its budget as each source charged it whole, for a
            // test (wakeAlone), or on the clock.
            const charged = wakeAlone ? slice.length * wakeBudget : KeyTimes.now() - began;
            if (charged >= budget) {
                spent = true;
                break;
            }
            const source = wakeQueue[0];
            wakeQueue = wakeQueue.slice(1);
            const at = KeyTimes.now();
            source.followsOpen = true;
            source.asleep = false;
            slice.push({ name: source.settings.name, took: KeyTimes.now() - at });
        }
        wakeSlices = wakeSlices.concat([{ from, took: KeyTimes.now() - began, woke: slice,
            after, spent }]);
        feltSpan("waking", began);
        if (wakeQueue.length > 0) {
            wakeLater();
            return;
        }
        waking = false;
        wokeSaid(KeyTimes.now() - wakeBegan);
        if (choicesStale)
            afterFrame(freshen);
    }

    // Whether a fill has still to join the choices, and find home again
    // where it fills home, which the first slice after its frame does
    // (wakeNext), or a key, a click, a chord or a share before that, so each acts
    // on home found now rather than as it was kept; a refresh waits for
    // it. Home is found from what each source made last, as it was inside
    // `open` before, and a row held as it will be that now reads so is let
    // go (heldAgreed), as a source's change would, so none waits on
    // becameLate.
    property bool fillFinding: false
    property bool fillFindsHome: false
    // Whether filled() is opening it, as only a fill it runs has a slice
    // to come, and how many times the choices were joined and the steps
    // set inside it.
    property bool fillOpening: false
    property int fillJoined: 0
    property int fillStepped: 0
    // What ran it, whether it searched home again, when after the fill,
    // what it took and how many times it joined the choices, said with
    // the sources' waking.
    property string fillFoundBy: ""
    property bool fillFoundHome: false
    property real fillFoundFrom: 0
    property real fillFoundTook: 0
    property int fillFoundJoined: 0
    // The frame or fallback the slice that found home ran after, so the
    // waking record says whether a slice ran behind the same frame or the
    // same fallback, however close in time the next frame comes.
    property var fillFoundAfter: null
    function fillFound(by) {
        if (!fillFinding)
            return;
        fillFinding = false;
        fillFoundBy = by;
        const began = KeyTimes.now();
        const joinedBefore = choicesJoined;
        // A key, a click, a chord or a share runs it once filled() has, so it's
        // timed from the fill's end as a slice is.
        fillFoundFrom = began - wakeBegan;
        // A throw is said and goes no further, so the slice still wakes
        // the sources after it, a frame's other callbacks still run, and
        // the key, click, chord or share that ran it still acts.
        try {
            freshen();
            if (Wanted.findsAgain(by, { home: fillFindsHome, held: held.length,
                typed: prompt.text })) {
                restart("");
                homeKept = matches;
                fillFoundHome = true;
                // The card's height is home's as found, as the open
                // handler sized it from before home was found after it.
                tall = sizedFor(matches);
            }
            heldAgreed(sources);
        } catch (error) {
            fillFoundThrew = true;
            // One line, where the journal's other warnings are one each.
            const at = (error.stack ?? "").split("\n")[0];
            const said = String(error.message).split("\n")[0];
            console.warn(`launcher: finding home after the fill threw: ${said}`
                + (at === "" ? "" : ` at ${at}`));
        } finally {
            // Timed with the fill's record it makes, as that's this slice's
            // work too.
            fillFoundJoined = choicesJoined - joinedBefore;
            fillSaidLate();
            fillFoundTook = KeyTimes.now() - began;
            feltSpan(fillFoundThrew ? "a throw finding home"
                : fillFoundHome ? "finding home" : "joining", began);
        }
    }
    // Whether a refresh came while home was still to be found, which is
    // asked again, as a source already waiting is never asked again by
    // its change (refreshed).
    property bool refreshHeld: false
    function refreshesAgain() {
        if (!refreshHeld)
            return;
        refreshHeld = false;
        if (refreshing.length > 0)
            Qt.callLater(refreshDue);
    }
    // Whether finding home after the fill threw, so its span and the
    // waking line say so where they're read, not only the warning.
    property bool fillFoundThrew: false

    // Whether something wants every source's rows before its turn to
    // wake: a word typed or a walk from outside (launcher/Wanted.js).
    // Each source still waiting follows the open then, at once, so none
    // makes rows for a find while it still reads as shut. A step held, a
    // place entered and an act waiting to be agreed want only their own
    // sources' rows (wantedOf). This is told of
    // each before any source's `wanted` is, as the launcher's own bindings
    // are, which a source says if it ever isn't (Provider.qml's wanted).
    // Every one is read each time, never stopping at the first that holds:
    // a binding hears only what it last read, in the order it first read
    // it, so one that stopped at a word typed would hear of a step anew
    // once the word went, after every source's `wanted` (a round's
    // finding, 2026-12-08). A key, a click and a walk may read any
    // source, so each has them all follow first by its own call
    // (keyPressing, the card's click, walkTo).
    readonly property bool wantedEarly: [typing, cataloguing].some(wants => wants)
    onWantedEarlyChanged: {
        if (wantedEarly)
            followRest("rows wanted at once");
    }
    // The sources whose rows a step held, a place being entered or an act
    // waiting to be agreed wants, which are those alone (Wanted.wanted):
    // each still waiting to wake follows the open as its step is held, its
    // place entered or its row held becoming, told before its `wanted` as
    // wantedEarly is, and the rest follow as they wake. Read whole each
    // time, as wantedEarly is; a step put there by no step of the
    // launcher's own, as a place drawn from what was kept is, is so
    // covered too. A step taken with no key, click or walk behind it is
    // one a place's name leads through, each a row of that place's own
    // source, which its entering names before the first is held; no case
    // reaches one of another source's, which only the held steps here
    // would have follow. An act's hold had every source follow each opening
    // until it was agreed, which a carry home's is only minutes on
    // (CarryBack.js's PATIENCE_MS).
    readonly property var wantedOf: held.map(step => step.row?.from ?? null)
        .concat([entering], Object.values(becoming).map(one => one.from ?? null))
    onWantedOfChanged: followThose(wantedOf, "a place, step or act held")
    // Has every source still waiting to wake follow the open now, saying
    // how many did, for what, and which, as the waking's own line names
    // each; said for nothing where nothing's said why, as an opening shut
    // before it opened, whose sources followed no open.
    function followRest(why) {
        followThose(wakeQueue, why);
    }
    // The same of `those` alone, each a source or null, leaving the rest
    // to follow as they wake.
    function followThose(those, why) {
        const late = those.filter(source => source?.followsOpen === false);
        for (const source of late)
            source.followsOpen = true;
        if (late.length === 0 || why === undefined)
            return;
        console.info(`launcher: ${late.length} sources followed its open before their`
            + ` turn to wake, for ${why}: ${late.map(source => source.settings.name).join(" ")}`);
    }

    // Every source still asleep woken at once, as a closing wants none.
    function wakeRest() {
        for (const source of wakeQueue) {
            source.followsOpen = true;
            source.asleep = false;
        }
        wakeQueue = [];
        waking = false;
        wakeTurn += 1;
        wakeFallback.stop();
    }

    // How the sources woke, said once the last has, with the opening it
    // filled in, so its slices, the longest and what ended each are read.
    function wokeSaid(span) {
        const slices = wakeSlices.map(one => Object.assign({ from: Math.round(one.from),
            took: Math.round(one.took), woke: one.woke.map(each => each.name) },
            one.refreshed ? { refreshed: true } : { spent: one.spent }));
        // The fill's finding, run by its own slice, a key, a click, a chord
        // or a share, is a slice of its own before the sources' (wakeTimes).
        const found = fillFoundBy === "" ? null : { from: fillFoundFrom, took: fillFoundTook };
        const { longest, waited } = Wanted.wakeTimes(found, wakeSlices);
        const woke = Object.assign({ slices, longestSlice: longest, longestWake: waited,
            foundBy: fillFoundBy }, found ? { foundFrom: Math.round(found.from),
            foundTook: Math.round(found.took), foundJoined: fillFoundJoined } : {},
            // Only a slice's find waits behind a frame; a key's, a click's
            // or a chord's runs in its event, and a share's in a turn of
            // its own, where this says nothing.
            fillFoundBy === "slice"
                ? { foundAlone: Wanted.foundAlone(fillFoundAfter, wakeSlices) } : {},
            fillFoundThrew ? { foundThrew: true } : {});
        // Woken before its frame made its record, the last is the opening
        // before's, so this one's waking waits for the frame's (openDrawn).
        const last = openingsTimed[openingsTimed.length - 1];
        if (openAsked >= 0)
            wokeEarly = woke;
        else if (last?.kept && last.slices === undefined)
            openingsTimed = openingsTimed.slice(0, -1).concat([Object.assign({}, last, woke)]);
        const said = wakeSlices.map(one => one.refreshed
            ? `a held refresh ${Math.round(one.took)}`
            : one.woke.map(each => `${each.name} ${Math.round(each.took)}`).join(", "))
            .join("; ");
        const foundSaid = fillFoundBy === "" ? ""
            : `, ${fillFoundThrew ? "threw finding home"
                : fillFoundHome ? "home found again" : "joined again"} in`
                + ` ${Math.round(fillFoundTook)} ms`
                + (fillFoundBy === "slice" ? " in a slice of its own" : ` for a ${fillFoundBy}`);
        // The find and a held refresh are slices of their own, as wakeTimes counts them.
        console.info(`launcher: woke the opening's sources in`
            + ` ${slices.length + (found ? 1 : 0)} slices over`
            + ` ${Math.round(span)} ms, the longest ${longest} ms, the longest wait between`
            + ` them ${waited} ms (${said})${foundSaid}`);
    }

    // Shuts it however it's shown, for a source done with it: shut again
    // unfilled while drawn from what it kept, closed once open. Closing
    // alone left a kept opening standing, to be filled in on what no one
    // waited on any more, as Open With's withdrawn ask.
    function shut() {
        if (opening && !open)
            unopened();
        else
            open = false;
    }

    // Shuts it once a copy whose words were asked for has them on the
    // clipboard, saying it copied as every copy's Return does.
    function shutCopied() {
        leaveSaying("copied");
        shut();
    }

    // Shut again before it was filled in, as a second press of the chord
    // does: nothing woke for it, so nothing has to settle.
    function unopened() {
        // What it said as it was drawn waits again for the next opening, to
        // lapse as any tell does, before anything here takes back a tell
        // (lookLetGo), while the card still counts as up; and whatever else
        // the foot says goes, as it does at the closing (ToldShut.shutSaid):
        // left there, a word said while the card was up stood on whichever
        // opening came next, and where a page's words came from waited
        // beside the tells (a council, 2026-12-10).
        toldOnOpen = ToldShut.shutSaid({ outright: toldOutright, state: toldSaid,
            offered: offerFoot }, saying, sayingNow, toldOnOpen);
        offerFoot = null;
        toldSaid = { tells: [], said: null };
        say([]);
        opening = false;
        // Nor does a source told to follow as it wakes wait into the next.
        // A fill opens in the call that tells it so, so only one that threw
        // before opening leaves any; it follows again here, working
        // nothing out while the launcher is shut (Provider.qml's
        // followsOpen). No case reaches it.
        followRest();
        // Nor does a look link it was opened for wait into the next, nor
        // its word, which waited for this opening.
        lookLetGo();
        openInto = "";
        landsOnFill = null;
        spotsDue = true;
        spotsLater.restart();
        if (unlooked.length > 0 || unready.length > 0)
            readying.start();
        openAsked = -1;
        // A kept opening's work is done before it's filled in, and one
        // shut then is never told a frame, so its spans go here.
        openSettling = null;
        openAskedClocks = null;
        openWorkedClocks = null;
        fillEarly = null;
        wokeEarly = null;
        forgetFirstFrame();
        markOpen(false);
        afterFramesDue();
    }

    // Once the closed card is clear, it's put back to home as the last
    // opening found it, or as it was left there, each row as it stood, so
    // the next opening draws it with nothing made and nothing woken. Every
    // row is read again as that opening fills in, landing where it stands,
    // and only what changed is drawn anew.
    // A kept card is drawn at the height it was kept at, never laid out
    // again as it opens, so a screen that shrinks while it's shut (a new
    // scale, another output) keeps it again at as many rows as now fit;
    // kept at 1 and opened at 1.5, its foot ran 30 px off the bottom. Its
    // height reads the room and the rows' sizes as well as how many, so
    // it's kept again as either moves. Both are worked out from the same
    // room, in no order Qt promises, so whichever is worked out last keeps
    // it again with the other already current.
    onRowsChanged: {
        if (homeHeld)
            keepHome();
        Qt.callLater(fitOpen);
    }
    onRowSizesChanged: {
        if (homeHeld)
            keepHome();
        Qt.callLater(fitOpen);
    }

    // An open card keeps the height it opened at, so its rows never jump
    // as Joel reads them, but a screen that shrinks under it (a new
    // scale) fits it again to as many of home's rows as now fit, as
    // every opening sizes it, or it stands taller than the screen
    // (Steady.refitted). Called later, once for both handlers, so it reads
    // rows and their sizes both worked out from the new room, whichever
    // Qt worked out first. The chosen row is shown again, as a card cut
    // short under it would leave it below the foot.
    function fitOpen() {
        if (!open && !opening)
            return;
        const fitted = Steady.refitted(tall, { shown: homeKept, rows, sizes: rowSizes,
            heading: Headings.isHeading });
        if (fitted === tall)
            return;
        tall = fitted;
        if (current >= 0)
            list.reveal(current);
    }

    function keepHome() {
        const unkept = open ? "it was open as home was to be kept"
            : opening ? "it was opening as home was to be kept"
            : parting !== "" ? `it was saying "${parting}" as home was to be kept` : "";
        if (unkept !== "") {
            homeUnheld = homeHeld ? homeUnheld : unkept;
            return;
        }
        const home = held.length === 0 && typed === "" && matches.length > 0 ? matches
            : homeKept;
        if (home.length === 0) {
            homeUnheld = homeHeld ? homeUnheld : "there was no home to keep";
            return;
        }
        // Home found while shut, as the shell starts (warmNext), is kept as
        // an opening's find is, so the first chord after a restart goes into
        // its place alone rather than finding home again on its way.
        homeKept = home;
        keeping = true;
        try {
            held = [];
            homeDepth = 0;
            listing = false;
            listedInDrawer = false;
            steadying = false;
            typed = "";
            candidates = [];
            prompt.text = "";
            matches = home;
            current = 0;
            tall = sizedFor(matches);
        } finally {
            keeping = false;
        }
        homeHeld = true;
    }

    // Once a closing is drawn, the shell's garbage is collected, so the
    // next opening starts with none to collect. A kept opening that set a
    // collection off paid 24 to 30 ms for it, past the 50 ms Joel's
    // openings are held to, where one that didn't drew Emoji in 36
    // (the launcher's lab, 2026-11-11). It waits for the closed card's
    // frame, as the keys go back to the window in it, and for that frame's
    // handlers, so nothing Joel does then waits on it, and it isn't run
    // once an opening has begun. Said in the journal each time, so what
    // it costs, and whether a quick reopening ever waits on it, is read
    // there, with what the collection left live against what the heap
    // holds: from outside the shell only the held pages show, which Qt
    // gives back only once a chunk is empty, so what's cut is chosen by
    // which of the two grows. Of what's held, the resident pages with
    // nothing in them are said too, which is what giving free pages back
    // could save. Weighing walks the heap's chunks, and how long it took
    // is said too. What jemalloc holds outside the heap comes last, in use,
    // resident, and freed but kept, since only the shell can read it and
    // its memory outside the heap is the larger part (heap.cpp).
    property bool collectDue: false
    // How many megabytes the heap may grow by, from an opening's ask to its
    // closing's collection, before a miss in its free lists starts the
    // collector; the closing then leaves shutRoom. Qt starts one at any
    // miss while what's held is over twice what's live, which it always is
    // once the launcher has closed, so
    // Emoji's openings ran one to six passes, 47 to 204 ms of them, and
    // this leaves what the opening makes to the next closing's collection
    // (modules/quickshell/heap/heap.cpp). An opening grows what's held by
    // about 1 MB, so 32 is ample, and bounds what a launcher left open
    // long may grow by before it collects. It's left as an opening is
    // asked, not at the closing, since what the shell makes while the
    // launcher is shut can use a closing's room up: the lab's openings then
    // began a collection of their own, 236 to 377 ms of it (cycle-r1,
    // 2026-11-14). The heap
    // leaves room after every collection that ends later too, but no more
    // than twice the room past what its chunks held at the first ask since
    // one ended, and twice what its sweeps kept beyond what the last kept
    // then (heap.h's leaveRoom), so one the shell starts while the launcher
    // is shut can still leave less. Each closing's collection says how far
    // the opening's chunks, and what's held outside the heap, reached
    // against where the collector would start, weighed before it collects,
    // so whether 32 is still ample is read there.
    readonly property real openingRoom: 32
    // The room left while the launcher is shut, from the closing's
    // collection to the next ask. Qt never moves what survives, so chunks
    // the heap takes while shut stay held once a few survivors land in
    // them: with the opening's 32 MB left over shut hours, Joel's shell
    // grew from 201 to 311 MB held at 66 to 82 MB live in three hours,
    // each closing finding about a room's worth of new chunks and
    // emptying 3 to 9 MB of them (2026-11-29). A few megabytes keep Qt
    // from collecting at every miss, as it would with none, while a
    // collection while shut comes before much new heap is taken. The
    // opening still asks its own room, so its allocations start none.
    readonly property real shutRoom: 4
    // Where the last closing's collection left the heap, read as the next
    // opening is asked, or opens unasked, to say what the time shut cost
    // (Collector.shutSaid).
    property var shutFrom: null
    // While the launcher is open and nobody's at it, it collects once its
    // chunks have grown far enough past where the room was last left, at
    // the ask or its last such collection, so a long opening's collection
    // comes between keys rather than inside one, and leaves the opening's
    // room again, where collectClosed leaves shutRoom
    // (Collector.idleCollectionDue says when, and why then). KeyTimes hears
    // every key, click and scroll however it reaches the launcher, so
    // nothing here marks them, but not the chord that
    // opens it, a chord into a place while it's open, nor : in a viewer,
    // so its being shown and every ask count as heard too (idleShown).
    // Never while it opens or parts, nor until the opening's felt record
    // has settled or while a key waits for answers, which time their own
    // frames and would blame a collection of ours on Qt's.
    property real idleChunksFrom: 0
    property real idleShown: 0
    Timer {
        interval: 100
        repeat: true
        running: root.open && !root.opening && root.parting === "" && !feltTicking.running
            && root.answersAwaited === null
        onRunningChanged: {
            if (running)
                root.idleShown = KeyTimes.now();
        }
        onTriggered: root.collectIdle()
    }
    // It collects in Qt's own slices, a few milliseconds each, with the
    // event loop between them (Heap.collectInSlices), since gc() runs the
    // whole collection at once and a key pressed during it waited all of
    // it, 31 ms at the median and 91 at most in the lab, before it was even
    // heard (#7457's council, 2026-11-28). The room is left once its slices
    // have ended (idleCycleEnded), as collectClosed leaves it after its own.
    // `idleCycle` is the last such collection, its `end` -1 while it runs,
    // so a key pressed into it says so (Collector.idleInto), and
    // `idleCycles` the ones ended since the shell started, the last 20.
    property var idleCycle: null
    property var idleCycles: []
    property int keysIntoIdle: 0
    // When the timer last looked, so the idle check aims a key at a look.
    property real idleTicked: 0
    // Whether the idle check holds the timer's collections off (holdIdle):
    // its keys and IPC calls come slower than 700 ms apart on a loaded
    // builder, so a collection the case didn't ask for began between them
    // and left the room, and the chunks it waited to grow never grew
    // (2026-11-30).
    property bool idleHeld: false
    function collectIdle() {
        const began = KeyTimes.now();
        idleTicked = began;
        if (idleHeld)
            return;
        const quietFrom = Collector.idleQuietFrom(KeyTimes.lastInputHeard(), idleShown);
        const before = Heap.standing().chunks;
        if (!Collector.idleCollectionDue(began, quietFrom, before, idleChunksFrom))
            return;
        idleCollectionBegins(began, quietFrom, before);
    }
    // An idle collection begins, from the monotonic clock at its start,
    // since when it's been quiet and the chunks then, or false where it
    // can't. One still running, or ended with its end not yet heard, grows
    // nothing it hasn't yet freed, so it would be due again at once; the
    // heap refuses a second while one runs, Qt's own included.
    function idleCollectionBegins(began, quietFrom, before) {
        if ((idleCycle !== null && idleCycle.end < 0) || !Heap.collectInSlices())
            return false;
        idleCycle = { began, end: -1, before, quiet: began - quietFrom, leaves: true };
        // A heap small enough to collect in its first slice ends here.
        if (!Heap.standing().collecting)
            idleCycleEnded("");
        return true;
    }
    // Asked through IPC (collectOnNextInput), the next input heard while
    // it's open begins an idle collection before Qt hands that input on,
    // so the input lands inside one as a key pressed into it would, for
    // the desktop test of what such a key is marked: a key aimed by the
    // clock at the timer's start missed every one of 24 on a loaded
    // builder (2026-11-29). It stays asked until one begins.
    property bool idleAsked: false
    Connections {
        target: KeyTimes
        enabled: root.idleAsked

        function onInputArriving() {
            if (root.open && root.idleCollectionBegins(KeyTimes.now(),
                KeyTimes.lastInputHeard(), Heap.standing().chunks))
                root.idleAsked = false;
        }
    }
    Connections {
        target: Heap

        function onSlicesEnded() {
            root.idleCycleEnded("");
        }
    }
    // An idle collection has ended, by its own slices or finished by what
    // `finishedBy` names, so it leaves the opening's room once, unless a
    // room was left over it since by an ask or a closing (`leaves`), whose
    // own room, the opening's or shutRoom, stands, and says its line. Heard again for the same
    // one, as its end is heard after a closing finished it, it does nothing.
    function idleCycleEnded(finishedBy) {
        const cycle = idleCycle;
        if (cycle === null || cycle.end >= 0)
            return;
        const end = KeyTimes.now();
        if (cycle.leaves)
            Heap.leaveRoom(openingRoom);
        const after = Heap.standing().chunks;
        if (cycle.leaves)
            idleChunksFrom = after;
        idleCycle = Object.assign({}, cycle, Heap.slices(), { end, after, finishedBy });
        idleCycles = idleCycles.concat([idleCycle]).slice(-20);
        console.info(Collector.idleCollectedSaid(idleCycle));
    }
    function collectClosed() {
        // A count or a weighing already due would land within a second of
        // this closing, so it waits for the resume below instead; what it
        // was to do stays owed in heapWeighed, as does a resume an earlier
        // closing left.
        resumeLater.stop();
        holdersLater.stop();
        freedLater.stop();
        if (open || opening || parting !== "")
            return;
        // How far the opening went, against where the collector would have
        // started, before this collection resets both: what it stands at,
        // since weighing walks every page of the heap to say what's free
        // and resident, and only the collection's own weighing says those.
        const reached = Heap.standing();
        const began = KeyTimes.now();
        // An idle collection still under way is this one's to finish: gc()
        // finishes the cycle running rather than starting a second
        // (Heap.collectInSlices), and the room is left once, here.
        if (idleCycle !== null && idleCycle.end < 0)
            idleCycle = Object.assign({}, idleCycle, { leaves: false });
        gc();
        Heap.leaveRoom(shutRoom);
        idleCycleEnded(reached.collecting ? "its closing" : "");
        shutFrom = { at: KeyTimes.now(), collected: Heap.collected(),
            chunks: Heap.standing().chunks };
        const collected = KeyTimes.now();
        const weight = Heap.weigh();
        const allocator = Heap.allocator();
        const weighed = KeyTimes.now();
        // The free pages go to the kernel lent, to take only when memory
        // runs short, since a shell four hours on kept 131 to 136 MB of them
        // (2026-11-23); an opening writing one it hasn't taken keeps its
        // frame, where giving them back made every opening fault them in
        // zeroed (heap.h's lendBack). What's lent is counted again at each
        // closing until the kernel takes it, so the line says too how much
        // of the shell the kernel holds lent (heap.h's lent), read after the
        // lending's time is taken, since the kernel walks the whole shell's
        // pages to say it.
        const lent = Math.round(Heap.lendBack());
        const lending = Math.round(KeyTimes.now() - weighed);
        const lentAll = Heap.lent();
        const holding = lentAll < 0 ? "an unknown amount" : `${Math.round(lentAll)} MB`;
        const took = Math.round(collected - began);
        const weighing = Math.round(weighed - collected);
        const live = Math.round(weight.live);
        const held = Math.round(weight.held);
        // What's held in memory, since a lent page the kernel took stays
        // held but costs nothing (heap.h's weigh).
        const resident = weight.resident < 0 ? "an unknown amount"
            : `${Math.round(weight.resident)} MB`;
        const outside = Math.round(weight.outside);
        const free = weight.free < 0 ? "an unknown amount" : `${Math.round(weight.free)} MB`;
        const chunks = Math.round(weight.chunks);
        const reachedChunks = Math.round(reached.chunks);
        const chunksAt = Math.round(reached.collectsAt);
        // Where the rooms alone capped them, and which limit set where the
        // collector started (Collector.limitSaid).
        const limit = Collector.limitSaid(reached);
        const reachedOutside = Math.round(reached.outside);
        const outsideAt = Math.round(reached.collectsOutsideAt);
        console.info(
            `launcher: collected after closing in ${took} ms: ${live} MB live of ${held} MB`
            + ` held, ${resident} of it resident, ${free} of it in free pages,`
            + ` ${outside} MB outside, chunks`
            + ` ${chunks} MB; before it, chunks ${reachedChunks} of ${chunksAt} MB${limit} and`
            + ` outside ${reachedOutside} of ${outsideAt} MB, weighed in ${weighing} ms,`
            + ` ${lent} MB of free pages lent in ${lending} ms, the kernel holding`
            + ` ${holding} of the shell lent`
            + (allocator.used === undefined ? ""
                : `; jemalloc ${Math.round(allocator.used)} MB in use of`
                + ` ${Math.round(allocator.resident)} MB resident,`
                + ` ${Math.round(allocator.kept)} MB freed and kept`)
            + Collector.keysIntoIdleSaid(keysIntoIdle));
        keysIntoIdle = 0;
        const next = Weighing.afterClosing(heapWeighed, KeyTimes.now() >= censusDue);
        if (next === "census")
            censusLater.restart();
        else if (next === "resume")
            resumeLater.restart();
    }

    // What's live is said by kind, from the shell's tenth minute and then
    // hourly, since Joel's shell keeps 62 to 73 MB live against the lab's
    // 18, which sets what each collection costs and what the heap holds,
    // and only his own shell says which of what it keeps holds it. The
    // count walks the whole heap, about 17 ms in the lab and so about 60
    // in his, so it waits 5 s past a closing and isn't run once an opening
    // has begun. It counts twice: once as it finds the heap, and once after
    // a collection, since in Joel's shell the 5 s after a closing's
    // collection made 60 to 110 MB more than was live (146 MB counted
    // against 85 live at 09:00 on 17 Nov, in lines that called it all
    // live), so the first says what was made since the last sweep, and only
    // the second what's live (heap.cpp). The collection between them leaves
    // shutRoom again, as the closing's does, and says how long it
    // took, since a key pressed in those 200 or so milliseconds waits for
    // them, once an hour; no opening can begin between the three, which run
    // in one turn of the shell's thread. Mid-collection it counts nothing,
    // and the next closing tries. Once collected, it counts what's live by
    // the property holding it too, since the counts by class, shape and
    // place can't say who keeps the 273,000 strings and 71,000 shapes live
    // in his shell, and only cutting what the shell keeps has cut what the
    // heap holds. It marks the whole heap again, up to about 300 ms naming
    // and then the rest, so it runs a second later in a turn of its own,
    // only if the launcher is still shut, once a shell, and says how long
    // it took.
    property real censusDue: KeyTimes.now() + 10 * 60 * 1000
    Timer {
        id: censusLater
        interval: 5000
        onTriggered: {
            if (root.open || root.opening || root.parting !== "")
                return;
            const found = Heap.census(12);
            if (found.busy)
                return;
            root.censusDue = KeyTimes.now() + 60 * 60 * 1000;
            const began = KeyTimes.now();
            gc();
            Heap.leaveRoom(root.shutRoom);
            const took = Math.round(KeyTimes.now() - began);
            const live = Heap.census(12);
            console.info(`launcher: what's there before collecting, 5 s after a closing's`
                + ` collection, ${found.said}`);
            const lines = Hearing.heardMost(6);
            console.info(`launcher: whose daemon lines held the most over ${lines.minutes} min,`
                + ` of ${lines.lines} lines, ${lines.characters} characters: `
                + (lines.said || "none"));
            console.info(`launcher: what's live once collected in ${took} ms, `
                + (live.busy ? "not counted, a collection under way" : live.said));
            root.heapWeighed = Weighing.afterCensus(root.heapWeighed);
            holdersLater.restart();
        }
    }
    // Whether the holders are counted and which letting go of is still to be
    // weighed, the largest first (launcher/Weighing.js, which says how many
    // and which). The holders are counted once a shell, since each count stalls its one
    // thread about 180 ms on Joel's heap (2026-11-21, naming for 100 ms of
    // it, so up to about 380 ms at the 300 ms below) beside the margin cat,
    // and a switch starts a new shell after each change worth counting.
    // Each holder counted first takes all it shares with those after it,
    // so what letting go of it frees is weighed apart: every other holder
    // marked first, a whole heap's marking each, so one a turn, a second
    // apart, and only while the launcher is shut. Whatever an opening or a
    // collection put off, the count or a weighing, the next closing takes
    // up 5 s later, as the census waits, and a turn or two on, so none stalls an
    // opening in the seconds after a closing when Joel most often reopens;
    // a closing stops any already due. The count names holders for up to
    // 300 ms rather than holders()' usual 100, which named 1118 of Joel's
    // 2120 (2026-11-21): those it leaves unnamed can't be weighed, and the
    // longer stall is paid once a shell, while shut.
    property var heapWeighed: Weighing.begun()
    Timer {
        id: resumeLater
        interval: 5000
        onTriggered: holdersLater.restart()
    }
    Timer {
        id: holdersLater
        interval: 1000
        onTriggered: {
            if (root.open || root.opening || root.parting !== "")
                return;
            const turn = Weighing.countsTurn(root.heapWeighed);
            if (turn === "weigh")
                freedLater.restart();
            if (turn !== "count")
                return;
            const holders = Heap.holders(12, 300);
            console.info("launcher: what holds what's live, " + (!holders.busy ? holders.said
                : holders.marked ? "not counted, marks were left set outside a collection"
                : "not counted, a collection under way"));
            root.heapWeighed = Weighing.counted(root.heapWeighed, holders);
            if (Weighing.countsTurn(root.heapWeighed) === "weigh")
                freedLater.restart();
        }
    }
    Timer {
        id: freedLater
        interval: 1000
        onTriggered: {
            if (root.open || root.opening || root.parting !== ""
                || Weighing.countsTurn(root.heapWeighed) !== "weigh")
                return;
            const name = root.heapWeighed.queue[0];
            const freed = Heap.freedBy(name);
            root.heapWeighed = Weighing.weighed(root.heapWeighed, freed);
            if (freed.busy) {
                console.info("launcher: what letting go of " + name
                    + " frees, not counted yet, "
                    + (freed.marked ? "marks were left set outside a collection"
                    : "a collection under way"));
                return;
            }
            // A name from holders() is filtered for the journal, so it's
            // safe to say when freedBy() won't say it, its holder emptied.
            // What's outside the heap leaves out text shared with a string
            // no collection has freed yet (Heap.freedBy), which letting go
            // may free too, so the line says so rather than claiming it all.
            console.info("launcher: " + (freed.held ? freed.said
                + "; text shared with a string no collection has freed yet isn't counted"
                : name + " holds nothing now"));
            if (Weighing.countsTurn(root.heapWeighed) === "weigh")
                freedLater.restart();
        }
    }

    // The rows the card shows, by what each is, what each says at its
    // right, where the cursor is and what the field asks, for the check
    // that rows filled in land where the kept ones stood, under the ask
    // of the place drawn.
    function rowsSaid() {
        const seen = matches.slice(0, rows);
        return { keys: seen.map(row => pairedId(row)), sides: seen.map(row => row.side ?? ""),
            at: current, ask: prompt.hint };
    }

    // What filling an opening in took, said once it's done, with the rows
    // it shows then beside those its first frame showed. Home's fill shows
    // home as kept until home is found again after it (fillFound), and is
    // said once it is (fillSaidLate), with what found it: none where home
    // was left kept, a step or a word taken first, a chord or a throw.
    // Its own work's parts and all of it, and the rest, every binding and
    // source that woke as it opened, said apart, so a fill that holds the
    // first keys says which held them.
    property var fillParts: ({})
    property real fillWorked: 0
    // When the fill began, from the chord or the ask, as `presented` is.
    property real fillFrom: -1
    // The fill said as it ends, giving what its record will take.
    function fillSaid(took) {
        const worked = Math.round(fillWorked);
        const figures = { filling: Math.round(took), fillWorked: worked, fillParts: fillParts,
            fillJoined: fillJoined, fillStepped: fillStepped,
            fillFrom: Math.round(fillFrom), verbs: openVerbsWeighed,
            filledBy: openFilledBy,
            woke: openWoke,
            madeBy: madeBy() };
        const made = Object.values(figures.madeBy).reduce((sum, rows) => sum + rows, 0);
        console.info(`launcher: filled the opening in ${figures.filling} ms, ${worked} ms`
            + ` working (${partsSaid(fillParts)}) and the rest waking; ${made} rows made`
            + ` (${Pacing.openingParts(figures.madeBy)})`);
        return figures;
    }
    // The fill's figures kept in its opening's record, with the rows it
    // left and what found them, once home is found again after it.
    function filledSaid(figures) {
        const last = openingsTimed[openingsTimed.length - 1];
        if (!last || !last.kept || last.filling !== undefined)
            return;
        openingsTimed = openingsTimed.slice(0, -1).concat([Object.assign({}, last, figures,
            { filled: rowsSaid(),
                filledFoundBy: fillFoundHome && !fillFoundThrew ? fillFoundBy : "" })]);
    }
    // An opening's parts, with waking's split by the source each woke.
    function partsSaid(parts) {
        return Pacing.openingParts(parts).replace(/\bwaking \d+/,
            part => part + wokenSaid(openWoke));
    }
    // The rows each source has made since the launcher last opened or closed.
    function madeBy() {
        return madeAfter(madeFrom.rows);
    }
    // The rows each source has made since `from`, a tallies() taken before.
    function madeAfter(from) {
        const now = tallies();
        const by = {};
        for (const name of Object.keys(now)) {
            const rows = now[name] - (from[name] ?? 0);
            if (rows > 0)
                by[name] = rows;
        }
        return by;
    }

    // The opening's working done, from its ask, with the clocks it's said by.
    // The clocks are read before the time, as the ask reads them after it,
    // so a wait for a CPU between the two reads falls in the working timed
    // and never in the clocks alone.
    function openWorkDone() {
        openWorkedClocks = feltClocks();
        openWorked = KeyTimes.now() - openAsked;
        openSettling = Laps.settlingBegun(KeyTimes.now());
    }
    // Told when its frame was heard swapped (`swappedAt`), or timed as
    // it's called where it wasn't waiting on a frame.
    function openDrawn(beganAt, frame, swappedAt) {
        const asked = openAsked;
        openAsked = -1;
        // Let go as the ask is, so an opening shut before its frame holds
        // none of its work's spans until the next (as unopened does).
        const settling = openSettling;
        openSettling = null;
        // Shut before its frame, an opening makes no record, so what
        // waited for one goes unsaid rather than onto another's.
        if (asked >= 0 && !open && !opening) {
            fillEarly = null;
            wokeEarly = null;
            openAskedClocks = null;
            openWorkedClocks = null;
            forgetFirstFrame();
        }
        if ((!open && !opening) || asked < 0)
            return;
        const sized = swappedAt ?? KeyTimes.now();
        // A source catching up with this opening is making its place only
        // soon after this frame (Steady.making).
        placeOpened = Steady.drawnAt(placeOpened ?? Steady.opened(prompt.keysTaken, sized), sized);
        const drawn = openFirstDrawn < 0 ? sized : openFirstDrawn;
        const took = Math.round(sized - asked);
        // Joel's wait runs from his chord to the frame niri shows at the
        // card's size, so it's felt from here, not from the first frame,
        // and from as that frame was heard, however late this runs.
        const felt = Presented.chordBefore(chordAt, sized, () => KeyTimes.now(),
            () => Date.now());
        feltBegin(felt < 0 ? asked : sized - felt, felt >= 0);
        const heard = Math.round(chordHeardAfter);
        chordAt = -1;
        const parts = partsSaid(openParts);
        const settled = openSettled < 0 ? asked + openWorked : openSettled;
        // What its settling spent, by name, where any of it was named.
        const settlingSaid = Laps.settlingSaid(settling, settled);
        const begun = openBegun < 0 ? drawn : openBegun;
        // A whole opening's first frame is the one it's told of here, as
        // it's swapped, so it's split as a kept one's is in openShown, but
        // only where its drawing is that frame (Thread.drawingIsFrame).
        const split = openFirstSplit
            ?? (frame === undefined || !Thread.drawingIsFrame(openFirstDrawn, openBegun, beganAt)
                ? null : frameSplit({ frame, begun: beganAt }, sized));
        const after = Object.assign({ settling: Math.round(settled - asked - openWorked),
            waiting: Math.round(begun - settled), drawing: Math.round(drawn - begun),
            sizing: Math.round(sized - drawn) }, split ?? {});
        const worked = Math.round(openWorked);
        const { thread, collecting } = Thread.workingSpent(openAskedClocks, openWorkedClocks);
        const workingSaid = Collector.workingSaid(collecting)
            + Thread.said(openWorked, thread, "its working");
        openAskedClocks = null;
        openWorkedClocks = null;
        const first = openingsDrawn === 0;
        openingsDrawn += 1;
        const now = openFirstMade ?? tallies();
        const from = openFirstMade === null ? madeFrom.rows : openAskedMade;
        const made = Object.keys(now).map(name => ({ name, rows: now[name]
            - (from[name] ?? 0) })).filter(each => each.rows > 0)
            .sort((a, b) => b.rows - a.rows || a.name.localeCompare(b.name));
        const rows = made.reduce((sum, each) => sum + each.rows, 0);
        const most = made.slice(0, 4).map(each => `${each.name} ${each.rows}`).join(", ");
        const kept = openKept;
        const weighings = (openFirstWeighings < 0 ? keysWeighings : openFirstWeighings)
            - openAskedWeighings;
        const redoneBy = openFirstRedone ?? redone();
        const measured = redoneBy.measured - (openAskedRedone.measured ?? 0);
        const toldEarly = redoneBy.toldEarly - (openAskedRedone.toldEarly ?? 0);
        const toldLate = redoneBy.toldLate - (openAskedRedone.toldLate ?? 0);
        const blocked = redone().blocked - (openAskedRedone.blocked ?? 0);
        forgetFirstFrame();
        // How long after the ask the mark said open, or -1 while it hasn't.
        const marked = markSays === "open" && markedOpenAt >= asked
            ? Math.round(markedOpenAt - asked) : -1;
        // Numbered, since only the last 20 are kept, so a check opening more
        // than that still sees each new one come. `unsaid` counts the tells
        // still waiting at its first frame (tellOnOpen), which a check reads
        // to know a why came with the card rather than after it.
        const timed = { nth: openingsDrawn, took, worked, parts: openParts, after, rows, weighings,
            marked, measured, toldEarly, toldLate, blocked, made: most,
            unsaid: toldOnOpen.length,
            verbs: kept ? 0 : openVerbsWeighed, first, kept, felt,
            frames: kept ? openFramesWaited : 1, woke: kept ? {} : openWoke,
            into: openChord, thread, collecting: Math.round(collecting) };
        if (kept)
            Object.assign(timed, { shown: rowsSaid() }, wokeEarly ?? {});
        wokeEarly = null;
        openingsTimed = openingsTimed.concat([timed]).slice(-20);
        if (kept)
            fillSaidLate();
        console.info(`launcher: opening took ${took} ms to its frame, ${worked} ms working`
            + ` (${parts}), then ${after.settling} settling${settlingSaid}, ${after.waiting}`
            + ` waiting for a`
            + ` frame and ${after.drawing} drawing it${Thread.drawingApart(split)}, ${rows} rows`
            + ` made (${most})`
            + (kept ? `, drawn from what was kept, at its size after ${openFramesWaited} frames`
                + ` and ${after.sizing} ms` : "")
            + (first ? ", the first since the shell started" : "")
            + (openChord === "" ? "" : `, into ${openChord}`)
            + (felt < 0 ? "" : `; ${felt} ms from the chord, heard ${heard} ms after it`)
            + workingSaid);
        // Once its record is made, so niri's answer, which may already
        // have come, is kept with this opening.
        presentedDrawn(feltFrom, feltFromChord, frame);
    }

    // How long Joel waited for an opening to be usable, from his chord (or
    // the ask, for one that didn't say when it ran) to the first 100 ms in
    // which the shell's thread answered a 16 ms tick on time, and the
    // longest stall between, which its first frame can't say: his 15:08
    // openings logged 437 ms to their frame and showed the launcher 7 s
    // after his chord, when the thread came free (Joel, 2026-11-10: "It
    // takes 7 seconds for me to see the launcher window"). It ticks only
    // from an opening's first frame until then, or 15 s, never while shut.
    // When niri showed Joel the opening, from his chord (or the ask): the
    // first frame niri presented that was the opening's first frame or
    // after it, as frame-presentation.patch says (Joel, 2026-11-10: "we
    // need 50ms launch ... that is time from trigger to visible on the
    // screen"). Every frame from the ask is followed (the surface's
    // FramePresentation.following), so the frame the opening drew is told
    // even when the thread is busy after it, as asking again on each
    // answer missed it (Presented.shownFirst); the answer is niri's own
    // time, however late the thread reads it. It follows only while an
    // opening waits to be shown, never while shut.
    property real presentedFrom: -1
    property bool presentedFromChord: false
    property int presentedFrame: -1
    // When niri presented the opening's frame, held until the opening is
    // timed and its record made, since a frame drawn at the card's size
    // can be presented before the fill's second frame times it.
    property real presentedAt: -1
    // And which frame that was, whose times say how many of niri's frames
    // it waited after its swap (Presented.shownSaid).
    property int presentedShown: -1
    property bool presentedTimed: false
    // The frames begun before the opening was asked up, the newest of its
    // own niri dropped, and the frames begun when one dropped with none
    // after it last asked for one more, -1 before any (Presented.asksAgain).
    property int presentedBegun: -1
    property int presentedDropped: -1
    property int presentedAskedAgain: -1
    // When the opening was asked up, kept apart from presentedFrom, which
    // its chord can move earlier, so asking stops a set time after the ask.
    property real presentedAskedAt: -1
    // Niri's answers before the opening's frame is known, each
    // `{frame, at}`, which may hold that frame's (Presented.answersWith).
    property var presentedAnswers: []
    // Whether the journal has said niri gives no presentation times, said
    // once a shell: without them no opening, key or change says when niri
    // showed it, and nothing fails silently (Y2YBTS, 2026-11-11).
    property bool presentedUnavailableSaid: false
    function presentedAvailable() {
        if (surface.FramePresentation.available)
            return true;
        if (!presentedUnavailableSaid) {
            presentedUnavailableSaid = true;
            console.warn("launcher: niri gives no presentation times, so no opening, key "
                + "or change says when niri showed it, only when the shell drew it");
        }
        return false;
    }
    function presentedBegin(from) {
        if (!presentedAvailable())
            return;
        presentedFrom = from;
        presentedFromChord = false;
        presentedFrame = -1;
        presentedAt = -1;
        presentedShown = -1;
        presentedTimed = false;
        presentedBegun = surface.FramePresentation.framesBegun;
        presentedDropped = -1;
        presentedAskedAgain = -1;
        presentedAskedAt = from;
        presentedAnswers = [];
        surface.FramePresentation.ask();
    }
    // The frame begun with the card first drawn at its size, numbered as
    // the window counts them.
    function presentedSized(frame) {
        if (presentedFrom >= 0 && presentedFrame < 0 && typeof frame === "number")
            presentedFrameIs(frame);
    }
    // The opening's frame known, niri's answer for it, or for the first
    // after it, is taken if it came first.
    function presentedFrameIs(frame) {
        presentedFrame = frame;
        const shown = Presented.shownFirst(presentedAnswers, frame);
        presentedAnswers = [];
        if (shown === null) {
            presentedAsksAgain();
            return;
        }
        presentedAt = shown.at;
        presentedShown = shown.frame;
    }
    function presentedDrawn(from, fromChord, frame) {
        if (presentedFrom < 0)
            return;
        presentedFrom = from;
        presentedFromChord = fromChord;
        presentedTimed = true;
        if (presentedFrame < 0)
            presentedFrameIs(typeof frame === "number" ? frame
                : surface.FramePresentation.framesBegun);
        if (presentedAt >= 0)
            presentedSaid(Math.round(presentedAt - presentedFrom));
    }
    function framePresented(frame, at) {
        presentedDue(frame, at);
        if (presentedFrom < 0)
            return;
        // An opening is shown from when its card is asked up, before it's
        // open, so only a card put down has nothing left to present.
        if (!cardUp) {
            presentedSaid(-1);
            return;
        }
        if (presentedFrame < 0) {
            presentedAnswers = Presented.answersWith(presentedAnswers, { frame, at });
            return;
        }
        // Taken once, by the first at or after the opening's frame.
        if (frame < presentedFrame || presentedAt >= 0)
            return;
        presentedAt = at;
        presentedShown = frame;
        if (!presentedTimed)
            return;
        presentedSaid(Math.round(at - presentedFrom));
    }
    function frameDiscarded(frame) {
        if (!cardUp)
            presentedWaiting = [];
        else if (Presented.stillAsks(presentedWaiting, KeyTimes.now()))
            surface.FramePresentation.ask();
        if (presentedFrom < 0)
            return;
        if (!cardUp) {
            presentedSaid(-1);
            return;
        }
        presentedDropped = Math.max(presentedDropped, frame);
        presentedAsksAgain();
    }
    function presentedAsksAgain() {
        const begun = surface.FramePresentation.framesBegun;
        const opening = { from: presentedBegun, frame: presentedFrame,
            asked: presentedAskedAgain, shown: presentedAt >= 0,
            waited: KeyTimes.now() - presentedAskedAt };
        if (!Presented.asksAgain(presentedDropped, begun, opening))
            return;
        presentedAskedAgain = begun;
        surface.FramePresentation.ask();
    }
    function presentedSaid(ms) {
        const from = presentedFromChord ? "the chord" : "the ask";
        presentedFrom = -1;
        presentedAnswers = [];
        openingsTimed = Presented.openingsPresented(openingsTimed, presentedTimed, ms,
            presentedAt);
        const shown = ms >= 0 && presentedShown > 0
            ? Presented.shownSaid(surface.FramePresentation.timesOf(presentedShown), presentedAt)
            : "";
        // Followed past its presenting, an opening shut before it was timed
        // was presented all the same, and is said so.
        console.info(ms >= 0
            ? `launcher: opening presented ${ms} ms from ${from}${shown}`
            : presentedAt >= 0
            ? "launcher: opening closed before it was timed, though niri presented it"
            : "launcher: opening closed before niri presented it");
        presentedFill("presented");
    }

    // What a key changed, timed as the opening is, from its press (or,
    // for a key a program typed with no time, from when it was heard) to
    // the frame niri presented with it: each waits for the frame about to
    // begin, numbered as the window counts them, and is told by the first
    // presented at or after it, a frame niri dropped being shown by the
    // next. Asked for only while a key's frame waits, never while shut.
    // Each is told the frame niri answered too, the one whose refresh it
    // timed, which needn't be the frame it waited on. A frame dropped asks
    // for one more while one waits within a second of its ask
    // (Presented.stillAsks), so a screen that presents nothing, as a locked
    // one with the card up, isn't asked forever; past it, each is told by
    // whatever frame next reaches the screen.
    property var presentedWaiting: []
    function presentedAwait(from, said) {
        if (!presentedAvailable())
            return;
        presentedWaiting = presentedWaiting.concat([{ from, said, asked: KeyTimes.now(),
            frame: surface.FramePresentation.framesBegun + 1 }]);
        surface.FramePresentation.ask();
    }
    // When the render thread swapped the frame of that number, from
    // frame-presentation.patch's timesOf, or null where it kept none, so a
    // time from a frame's start to the screen says how much was the shell's
    // swap and how much niri's after it (Presented.js's partsSwapped).
    function swappedOf(frame) {
        if (frame === undefined)
            return null;
        return surface.FramePresentation.timesOf(frame).swapped || null;
    }
    // Niri's frame in ms on the screen a frame it answered was shown on, or 0
    // where it gave none, as on a nested niri's winit screen.
    function refreshOf(frame) {
        return surface.FramePresentation.timesOf(frame).refresh ?? 0;
    }
    function presentedDue(frame, at) {
        if (presentedWaiting.length === 0)
            return;
        const due = presentedWaiting.filter(one => frame >= one.frame);
        presentedWaiting = presentedWaiting.filter(one => frame < one.frame);
        for (const one of due)
            one.said(at, frame);
        if (Presented.stillAsks(presentedWaiting, KeyTimes.now()))
            surface.FramePresentation.ask();
    }

    // Each key presented since the launcher opened, from its press and
    // when niri presented it, on the monotonic clock, for the check that
    // sets it against niri's screen; said in the journal as it closes, with
    // when the shell heard it and its frame began, to say where it went.
    property var keysPresented: []
    // How many keys' frames began since it opened, and how many of those
    // niri presented, so the trial says how many never reached the screen.
    property int keysAwaited: 0
    property int keysReached: 0
    function keyPresented(from, at, key, answered) {
        keysReached += 1;
        const times = surface.FramePresentation.timesOf(key.frame ?? 0);
        // The screen it was shown on and niri's frame there, so a day
        // docked to a 60 Hz screen reads as that (Presented.screensSaid).
        // The frame is read from the one niri answered, as a drawer's is,
        // since niri times only that one and the key's may have been
        // dropped for it.
        // A step in or out says which, by its arrow and place, so a check
        // finds it however fast it was; typed words are never said here.
        // Its clock's line says whether niri timed its press and how many
        // frames after its own niri answered (Presented.keyClockOf).
        // `waited` when its search waited on answers (Awaited.heldFor), so a
        // check tells a key listed by its own frame from one listed as they
        // came, and null where its search recorded no parts to say.
        const waited = key.parts ? typeof key.parts.waited === "number" : null;
        const one = Object.assign({ from, at, heard: key.heard, begun: key.begun,
            onRow: key.onRow, listed: key.listed ?? null, waited },
            Presented.keyClockOf(key, answered), {
            synchronized: times.synchronized ?? null, swapped: times.swapped ?? null,
            screen: root.screenHere?.name ?? "",
            refresh: root.refreshOf(answered),
            step: key.step ?? "" });
        keysPresented = keysPresented.concat([one]).slice(-keysKept);
    }

    // A daemon's change shown since the launcher opened, by its place, from
    // the earliest line its draw showed to when niri presented it, for the
    // check that sets it against niri's screen; said in the journal by
    // place as it closes. A change drawn where nothing shows it is let go,
    // since no frame carries it.
    property var updatesWaiting: ({})
    // When the launcher took each place's waiting change, by place.
    readonly property var updatesHeard: ({})
    // Whose line each place's waiting change came from, by place, so Now,
    // made from many daemons, says whose its changes were.
    readonly property var updatesBy: ({})
    // When each place's waiting change was first held for home's find, by
    // place: as a refresh came due then (refreshDue), or as it was heard
    // while one was held (refreshed), so its line says the hold apart from
    // the pace.
    property var updatesHeld: ({})
    property var updatesPresented: []
    // Each drawer a key brought since the launcher opened, from that key to
    // when niri presented it, said by place as it closes (drawerMade).
    property var drawersPresented: []
    // The keys gone into the drawer, timed from their key to the frame niri
    // presented with them, as a drawer a key brought is, and said then with
    // how many lines that frame laid (Presented.intoSaid): Ctrl+W l into
    // Emoji's laid every name before its frame, and nothing timed it.
    // The key is the one heard as the drawer said the keys were coming, or
    // for a key a program typed with no time, when that was, read before the
    // drawer laid its lines, so the lay is the key's.
    // Each going-in is its own record, made here before the drawer lays its
    // lines, so the after-frame its lay asks for takes this one as it's
    // asked, and a quick second going-in neither silences the first nor
    // takes a frame that began before it.
    property var intoGoing: null
    // When the keys last went in, which a key in the drawer is timed after
    // too (keyInTimed).
    property real intoFrom: 0
    function intoComing() {
        const pressed = KeyTimes.pressed();
        intoGoing = { from: pressed > 0 ? pressed : KeyTimes.now(), laid: -1 };
        intoFrom = intoGoing.from;
    }
    // A key in the drawer, timed from its press to the frame niri presented
    // with it, and from going in, since a key typed just after Ctrl+W l
    // waited on the rest of Emoji's run being laid, a few hundred ms, and
    // nothing timed it. A key a program typed has no press, so it's timed
    // from when it was heard, which a key queued behind that lay is only
    // after it; the time from going in says it whole (Presented.keyInSaid),
    // where it came soon after or reports are on (Presented.intoKept):
    // soon after from its press, as going in is timed, so a key queued
    // behind the lay keeps it.
    function keyInComing() {
        const pressed = KeyTimes.pressed();
        const from = pressed > 0 ? pressed : KeyTimes.now();
        return { from, into: Presented.intoKept(from, intoFrom, Options.reports) };
    }
    function keyInTimed(one, act) {
        if (!open || !drawerCard.keys)
            return;
        one.act = act;
        // A window's row is keyed by its title, which may be a mail's
        // subject or a document's name: unless reports are on, only its
        // app is said, as a slow key may be said for each one typed.
        one.key = Presented.rowShown(drawerRow, Options.reports);
        const frame = surface.FramePresentation.framesBegun + 1;
        presentedAwait(one.from, (at, answered) => {
            Object.assign(one, { at, swapped: root.swappedOf(frame),
                screen: root.screenHere?.name ?? "", refresh: root.refreshOf(answered) });
            // Only one slow enough to feel from its press, so a key queued
            // behind the drawer's lay, which is what this line catches, is
            // said; but every one while reports are on, as the drawer lab
            // times them.
            if (Options.reports || at - one.from >= 50)
                console.info(Presented.keyInSaid(one));
        });
    }
    // The frame awaited is the next to begin, read once the lines are laid
    // and before any frame can sync them, as a key's is.
    function intoTimed() {
        const one = intoGoing;
        intoGoing = null;
        if (!open || !one)
            return;
        // A window's title kept out, as a key's is (keyInTimed), since
        // going in is said each time.
        one.key = Presented.rowShown(drawerRow, Options.reports);
        // The page shown, so going back from the key list reads apart from
        // going into the row's own page, under the same row: only while
        // reports are on, since a window's page is titled by the window.
        one.page = Options.reports ? drawerCard.title : "";
        // The frame presentedAwait waits on, whose swap says the shell's part.
        const frame = surface.FramePresentation.framesBegun + 1;
        presentedAwait(one.from, (at, answered) => {
            Object.assign(one, { at, swapped: root.swappedOf(frame),
                screen: root.screenHere?.name ?? "", refresh: root.refreshOf(answered) });
            intoSay(one);
        });
    }
    // The lines the frame the keys came in laid, counted as its swap is
    // heard and before the rest is laid after it, so a key typed with the
    // chord that laid the whole run before the frame is counted with it.
    // A page shown anew while the keys stay, as going back from the key
    // list, is timed as a going-in too, since it lays its run as one does.
    function intoDrawn(one, laid) {
        if (!one)
            return;
        one.laid = laid;
        intoSay(one);
    }
    // Said once both its presentation and its count are in, whichever is
    // heard last.
    function intoSay(one) {
        if (one.at === undefined || one.laid < 0)
            return;
        console.info(Presented.intoSaid(one));
    }
    // Its frame's start is when the frame presentedAwait waits on began,
    // the next to begin, as a key's is, so its line says where it went.
    // Its refresh began at `refreshed`, so its line says how long it
    // waited on the pace from when the launcher took it.
    function updateDrawn(place, shown, refreshed) {
        const from = updatesWaiting[place];
        if (from === undefined)
            return;
        const one = { place, from, heard: updatesHeard[place], held: updatesHeld[place],
            refreshed, by: updatesBy[place] };
        updatesWaiting = ChangesPresented.drawn(updatesWaiting, place);
        delete updatesHeard[place];
        delete updatesBy[place];
        delete updatesHeld[place];
        if (!(shown && open))
            return;
        afterFrame((begun, frame) => {
            if (begun !== undefined && one.heard !== undefined)
                Object.assign(one, { begun, frame });
        });
        presentedAwait(from, at => {
            const presented = Object.assign(one, { at, swapped: swappedOf(one.frame) });
            updatesPresented = updatesPresented.concat([presented]).slice(-keysKept);
        });
    }

    function keysPresentedSaid() {
        const first = Presented.keysSaid("presented", keysPresented, true);
        const clock = Presented.keysClockSaid(keysPresented);
        const updates = ChangesPresented.changesSaid(updatesPresented)
            .concat(Presented.drawersSaid(drawersPresented));
        // Each key's own time goes with the opening's trial, where health
        // pools a day's keys for their p99 (1JQPPC, 2026-11-12).
        trials.presented(Presented.eachTook(keysPresented), Math.max(0, keysAwaited - keysReached));
        keysAwaited = 0;
        keysReached = 0;
        drawersPresented = [];
        keysPresented = [];
        updatesPresented = [];
        updatesWaiting = {};
        for (const place of Object.keys(updatesHeard))
            delete updatesHeard[place];
        for (const place of Object.keys(updatesBy))
            delete updatesBy[place];
        for (const place of Object.keys(updatesHeld))
            delete updatesHeld[place];
        // A frame shut takes nothing a key changed to the screen.
        presentedWaiting = [];
        for (const said of [first, clock].filter(line => line !== "").concat(updates))
            console.info(said);
    }

    // What a key changed in a place, presented: said when slow enough to
    // feel, as its frame is (actsDrawn).
    function actPresented(one, at) {
        const took = Math.round(at - one.heard);
        if (took > 50)
            console.info(`launcher: what a key changed in ${one.source.settings.name} `
                + `was presented ${took} ms from the key`);
    }

    // Watched for 800 ms from its first frame however calm it began, so a
    // stall after the wake is seen (launcher/Felt.js): the latest of Joel's
    // began 533 ms after its ask. It's about forty more ticks an opening,
    // each reading the collector's count and the thread's clocks, and two
    // seconds at most where the thread never calms.
    // modules/call-under-load/src/launcher.rs reads an opening's line by
    // the times the line says, and holds none of these.
    readonly property var feltPace: ({ every: 16, within: 17, calmFor: 100, watchFor: 800,
        watchMost: 2000 })
    property var feltWatch: Felt.begun(0)
    property var feltTicks: Pacing.feltBegun(0)
    property real feltFrom: -1
    property bool feltFromChord: false
    function feltBegin(from, fromChord) {
        // An opening felt over one still felt, or over a held key, goes on
        // noting the frame in flight, so it's asked before feltSaid ends it.
        const listening = spansHeard;
        if (feltTicking.running)
            feltSaid(true, KeyTimes.now());
        feltWatch = Felt.begun(KeyTimes.now(),
            Object.assign(feltClocks(), { asked: openAskedHeap }));
        feltTicks = feltWatch.first;
        feltCollectedFrom = feltTicks.collected;
        // Each daemon line heard from here is noted too, until it's said.
        Hearing.listen(true);
        feltFrom = from;
        feltFromChord = fromChord;
        feltSpans = [];
        feltFrame = Awaited.frameHeld(feltFrame, listening);
        feltTicking.start();
    }
    // The named work run while an opening is felt, `{ name, from, to }`, so
    // its longest stall says what it ran into (Pacing.stallSpent). Nothing
    // binds to it, so it's added to in place.
    property var feltSpans: []
    // The same, noted while a key is held for its answers, so the time its
    // wait ran past its bound says what it was behind (Awaited.behindOn).
    // Each is noted as its work ends, and only while one of the three
    // listens, so a key typed with none costs nothing more.
    property var heldSpans: []
    readonly property bool spansHeard: feltTicking.running || answersAwaited !== null
        || drawerSpans !== null
    // The collector's count when the opening began, so its line says what
    // collecting took of it.
    property real feltCollectedFrom: 0
    function feltSpan(name, from) {
        settlingSpan(name, from);
        if (!spansHeard)
            return;
        const span = { name, from, to: KeyTimes.now() };
        if (feltTicking.running)
            feltSpans.push(span);
        if (answersAwaited !== null)
            heldSpans.push(span);
        if (DrawerSaid.takes(drawerSpans))
            drawerSpans.push(span);
    }
    // What the frame being drawn has laid out and when its sync began
    // (Pacing.feltFramed).
    property var feltFrame: Pacing.feltUnframed()
    function feltFramed(what, from, to) {
        if (!spansHeard)
            return;
        const noted = Pacing.feltFramed(feltFrame, what, from, to);
        feltFrame = noted.frame;
        for (const span of noted.spans) {
            if (feltTicking.running)
                feltSpans.push(span);
            if (answersAwaited !== null)
                heldSpans.push(span);
            if (DrawerSaid.takes(drawerSpans))
                drawerSpans.push(span);
        }
    }
    // A row made or taken again while an opening is felt, from when it
    // began, giving back the time it read, so a laying can say what the row
    // took without reading the clock again (list.laidBy).
    function feltRow(from) {
        const to = KeyTimes.now();
        if (from >= 0)
            feltFramed("row", from, to);
        return to;
    }
    // Queued at a frame's animating, inside Qt's polishAndSync, it runs
    // once the sync lets the shell's thread go, ahead of the sync's own
    // signals.
    function feltSynced() {
        feltFramed("synced", KeyTimes.now());
    }
    // The collector's and the shell thread's clocks now, as Pacing.feltBegun
    // reads them.
    function feltClocks() {
        return { collected: Heap.collected(), thread: threadNow() };
    }
    // The shell thread's clocks now: what it has run and waited for a CPU,
    // and its major page faults, a few microseconds to read
    // (key-times/keytimes.cpp).
    function threadNow() {
        return { ran: KeyTimes.ran(), waited: KeyTimes.waited(), faulted: KeyTimes.faulted() };
    }
    // What Joel does while an opening is watched, noted as it's heard: his
    // key, button or wheel as the shell hears it, before its own work
    // runs, and at `otherwise` a closing no key of the shell's made
    // (Felt.heard, which keeps the first).
    function feltHeard(otherwise) {
        if (feltTicking.running)
            feltWatch = Felt.heard(feltWatch, KeyTimes.lastInputHeard(), otherwise);
    }
    Connections {
        target: KeyTimes
        enabled: feltTicking.running

        function onInputArriving() {
            root.feltHeard(-1);
        }
    }
    function feltTicked() {
        const now = KeyTimes.now();
        // A key, a click or the closing since its first frame is Joel's
        // own, which the watch past usable leaves out, and before it's
        // usable keeps apart from the opening's own (Felt.ticked).
        const acted = !cardUp || KeyTimes.lastInputHeard() > feltWatch.from;
        feltWatch = Felt.ticked(feltWatch, now, feltPace,
            Object.assign(feltClocks(), { acted }));
        feltTicks = Felt.told(feltWatch);
        if (feltWatch.done || !cardUp || now - feltFrom > feltGiveUp)
            feltSaid(false, now);
    }
    // modules/call-under-load/src/launcher.rs holds this as its GIVES_UP.
    readonly property int feltGiveUp: 15000
    // The opening's line, in Felt.said's words, which the hour's figures
    // are read from (modules/call-under-load/src/launcher.rs): `again`
    // where another opening was asked over this one, and `now` when it's
    // said, the tick's own or the ask's, since a clock read here, after
    // the stall's parts are added up, counted that work as the wait.
    function feltSaid(again, now) {
        feltTicking.stop();
        const usable = feltTicks.usable < 0 ? -1 : Math.round(feltTicks.usable - feltFrom);
        const stalled = Math.round(feltTicks.stall);
        const last = openingsTimed[openingsTimed.length - 1];
        if (last)
            openingsTimed = openingsTimed.slice(0, -1)
                .concat([Object.assign({}, last, { usable, stalled })]);
        const stallAt = feltTicks.stallAt;
        // With the daemon lines heard in it, whose hearing nothing here
        // spans (Hearing.noted).
        const spans = feltSpans.concat(Hearing.listen(false));
        const ranInto = stalled > 0
            ? Pacing.stallSpent(spans, stallAt, stallAt + feltTicks.stall) : "";
        // The turns of the loop that held the thread in a stall, which its
        // ticks alone can't tell from one hold (Thread.turned).
        const loop = { turns: KeyTimes.heldTurns(feltFrom, now),
            since: KeyTimes.turnsKeptSince() };
        const turned = (from, to) => Thread.turned(loop, from, to,
            (began, ended) => Pacing.stallSpent(spans, began, ended));
        // What ran in the stall it was usable only after, worked out only
        // where the line says that stall apart from its head's (Felt.said).
        const held = Felt.heldApart(feltWatch, feltFrom);
        const heldRan = held === null ? ""
            : Pacing.stallSpent(spans, held.stallAt, held.stallAt + held.stall);
        const heldBy = heldRan === "" ? ""
            : heldRan + turned(held.stallAt, held.stallAt + held.stall);
        const tail = Collector.collectorSaid(feltTicks.stallCollected,
            Heap.collected() - feltCollectedFrom)
            + Collector.standingSaid(feltTicks.stallCollected, feltTicks.asked)
            + Thread.said(feltTicks.stall, feltTicks.stallThread, "the stall")
            + (stalled > 0 ? turned(stallAt, stallAt + feltTicks.stall) : "");
        feltSpans = [];
        console.info("launcher: " + Felt.said(feltWatch, { from: feltFrom, chord: feltFromChord,
            now, up: cardUp, again: again === true, ranInto, heldBy, tail }));
    }
    // Kept to the clock, so a tick comes late only where the thread was held past
    // its time: QML's Timer steps with the frames, and on it a frame that came late
    // read as the thread stalled while it slept (key-times/walltimer.h).
    WallTimer {
        id: feltTicking

        interval: root.feltPace.every
        repeat: true
        onTriggered: root.feltTicked()
    }

    function madeSince(when) {
        madeFrom = { rows: tallies(), texts: Fuzzy.keptSoFar(), changes: Object.assign({}, changesIn),
            when: when };
        madeSettling.restart();
    }
    Timer {
        id: madeSettling

        interval: 3000
        onTriggered: root.madeSaid()
    }
    function madeSaid() {
        const now = tallies();
        const made = {};
        for (const name of Object.keys(now))
            made[name] = now[name] - (madeFrom.rows[name] ?? 0);
        const total = Object.values(made).reduce((sum, each) => sum + Math.max(each, 0), 0);
        const texts = Fuzzy.keptSoFar() - madeFrom.texts;
        const most = Most.said(made, 8);
        const changed = {};
        for (const name of Object.keys(changesIn))
            changed[name] = changesIn[name] - (madeFrom.changes[name] ?? 0);
        const times = Object.values(changed).reduce((sum, each) => sum + Math.max(each, 0), 0);
        const which = Most.said(changed, 8);
        console.info(`launcher: ${madeFrom.when} made ${total} rows (${most}) and ${texts} texts,`
            + ` after ${times} changes (${which})`);
    }

    // What's inside things is read again a moment after the launcher
    // closes, from what it just showed, so the next opening has it
    // ready. Read on the third letter instead, as it was, it held that
    // key 115 to 250 ms once every opening (launcher-trials.json,
    // 2026-10-26: "wha" 252 ms, "cpu" 248, "key" 211).
    // A waking opening's next slice where no frame came for the last
    // (wakeLater): two frames at 60 Hz, so a frame that comes wakes it
    // first, and one that doesn't holds the rest back no longer than that.
    Timer {
        id: wakeFallback

        interval: 33
        onTriggered: root.wakeAgain(root.wakeTurn)
    }

    Timer {
        id: spotsLater

        // Held by a test at the longest a Timer waits; Qt starts a running
        // Timer again as its interval changes, so holdSpotsLater stops it.
        interval: root.spotsLaterHeld ? 2147483647 : 500
        onTriggered: root.spotsMadeClosed()
    }

    // And a few seconds after the shell starts, once its devices have been
    // heard, since every switch restarts it and its first opening read them
    // on its third letter: 236 and 183 ms on two keys (launcher-trials.json,
    // 2026-10-29 and 30). One opened sooner still reads them on that letter.
    Timer {
        interval: 5000
        running: true
        onTriggered: {
            if (!root.spotsMade && root.open) {
                root.spotsBegin();
                root.textsMadeClosed();
            } else if (!root.spotsMade) {
                root.textsAfterSpots = true;
                root.spotsMadeClosed();
            } else {
                root.textsMadeClosed();
            }
        }
    }

    // Never as a kept opening waits for its frame either, which beginOpening
    // puts spotsLater off for, but the start's timer above came due in it:
    // every closing reopened within half a second leaves no spots made, so
    // it made them between a reopening's ask and its frame (2026-11-10).
    //
    // Made a slice of the wake's budget a turn, as an opening's are
    // (spotsNext), since made whole in one turn the start's held the
    // shell 62 to 91 ms, a frame or more of keys and whatever it drew
    // missed (XY9H5C's GPU rig, 2026-11-12). Closed, a frame comes at
    // once, so the turns are a timer's. The start's texts wait for the
    // last slice, so the two never share a turn.
    property bool spotsClosedSlicing: false
    property bool textsAfterSpots: false
    property var spotsClosedSaid: ({ made: [], kept: [], slices: 0, took: 0, longest: 0 })

    function spotsMadeClosed() {
        if (open || opening || spotsClosedSlicing || spotsHeld)
            return;
        spotsClosedSlicing = true;
        spotsClosedSaid = { made: [], kept: [], slices: 0, took: 0, longest: 0 };
        freshen();
        spotsClosedNext();
    }

    function spotsClosedNext() {
        if (open || opening) {
            // An opening makes what's left after its frames (spotsBegin).
            spotsClosedSlicing = false;
            if (textsAfterSpots) {
                textsAfterSpots = false;
                textsMadeClosed();
            }
            return;
        }
        // Held, it goes on from here once let go (holdSpots).
        if (spotsHeld) {
            spotsClosedSlicing = false;
            return;
        }
        const began = KeyTimes.now();
        spots = spotsFrom(false, began + wakeBudget);
        const took = KeyTimes.now() - began;
        const so = spotsClosedSaid;
        const made = so.made.concat(spotsSaid.made);
        spotsClosedSaid = { made, kept: spotsSaid.kept.filter(where => !made.includes(where)),
            slices: so.slices + 1, took: Math.round(so.took + took),
            longest: Math.round(Math.max(so.longest, took)) };
        if (spotsShort) {
            spotsClosedSlice.restart();
            return;
        }
        spotsClosedSlicing = false;
        spotsMade = true;
        spotsDue = false;
        spotsSearchedEarly = false;
        spotsFreshened.restart();
        Report.say(`spots made while closed ${JSON.stringify(spotsClosedSaid)}`);
        if (textsAfterSpots) {
            textsAfterSpots = false;
            textsMadeClosed();
        }
        spotsOwedSince();
    }

    // A frame's time between slices, as the texts' turns are (readying).
    Timer {
        id: spotsClosedSlice

        interval: 16
        onTriggered: root.spotsClosedNext()
    }

    // The figures of spots whose make held (spotsFrom), made again a minute
    // after a closing, if the launcher is still closed, so a level moved
    // reads as it is at the next opening, much as a remaking on every
    // closing had it, and never as Joel goes back to what he was doing.
    // Said as the closing is (madeSaid), when it made any.
    Timer {
        id: spotsFreshened

        interval: 60000
        onTriggered: {
            // Held, as every making is (holdSpots).
            if (root.open || !root.spotsMade || root.spotsHeld)
                return;
            root.madeSince("freshening");
            root.spots = root.spotsFrom(true);
            if (root.spotsSaid.made.length === 0)
                madeSettling.stop();
            Report.say(`spots freshened while closed ${JSON.stringify(root.spotsSaid)}`);
        }
    }

    // So is every text a collection's search looks through, which each
    // makes ready to match when first searched, and which a restart
    // forgets: each switch's first search of two letters made them, up to
    // 968 ms of "ol", nearly all People, Quests and notices
    // (launcher-trials.json, 2026-10-29 and 30). They're made a
    // collection a turn, then a few milliseconds at a time, so nothing else
    // the shell draws waits on them, and left while it's open or opening,
    // for the search to make what it needs. Looked through all at once, as
    // the start's timer came due over Joel's first opening, notices made
    // 942 rows and quests 1,084 in the 3 s after its frame (2RCBOJ,
    // 2026-11-10, 21:29).
    property var unlooked: []
    property var unready: []
    property var lookedTook: ({})

    function textsMadeClosed() {
        // Not one searched only once stepped into, as Emoji is, whose
        // thousands would be kept for a search that may never come.
        unlooked = collections.filter(one => one.collection.searched !== false);
        unready = [];
        lookedTook = {};
        if (!(open || opening))
            readying.start();
    }

    // One collection's texts gathered, timed as each source's turn is.
    function lookThroughNext() {
        const source = unlooked.shift();
        const began = KeyTimes.now();
        for (const row of source.looksThrough())
            unready.push({ from: source, row: row });
        lookedTook[source.settings?.name ?? ""] = KeyTimes.now() - began;
        if (unlooked.length === 0)
            console.info("launcher: looked through the searched collections a turn each"
                + wokenSaid(lookedTook));
    }

    Timer {
        id: readying

        interval: 16
        repeat: true
        onTriggered: root.readySome()
    }

    function readySome() {
        if (open || opening) {
            readying.stop();
            return;
        }
        if (unlooked.length > 0) {
            lookThroughNext();
            return;
        }
        const until = Date.now() + 4;
        while (unready.length > 0 && Date.now() < until) {
            const next = unready.pop();
            next.from.readyTexts(next.row);
        }
        if (unready.length === 0) {
            readying.stop();
            Report.say("texts made ready while closed");
        }
    }

    // The screen the keys are on, followed while the launcher is closed so
    // its surface is already there when Super+Space comes, and kept while
    // it's open so it never jumps from under Joel's eyes.
    // With no screen left, Qt lists a stand-in of its own, which has no name
    // and can hold no surface, so it's never one.
    readonly property var focusedScreen: {
        void Niri.revision;
        void Quickshell.screens;
        return screenFocused();
    }

    // The focused screen as the screens stand now, for a handler that runs
    // as they change, before focusedScreen's binding may have heard: read
    // from the binding there, a screen just unplugged came back as the one
    // to make the surface on, and the launcher showed on none.
    function screenFocused() {
        const workspace = Niri.workspace();
        const real = Quickshell.screens.filter(screen => screen.name !== "");
        return real.find(screen => workspace && screen.name === workspace.output)
            ?? real[0] ?? null;
    }
    property var screenHere: focusedScreen

    onFocusedScreenChanged: {
        if (!open)
            screenHere = focusedScreen;
    }

    // A screen coming or going (a dock, the lid, a monitor) can leave the
    // surface nowhere. With no screen left, Qt moves the window onto a
    // stand-in that can hold no layer surface; when a screen comes back, Qt
    // moves the window onto it by itself, so Quickshell sees no change of
    // screen and never makes the surface again, and Super+Space finds
    // nothing. So once the screens have changed, the launcher closes and its
    // surface is made again on the screen the keys are on, as the margin's
    // are made anew for each screen. A screen coming or going beside the one
    // the surface is drawn on moves nothing, so that surface is kept, open
    // or not: remade, a Super+Space pressed just before the shell heard a
    // screen plugged in opened the launcher and closed it at once. With no
    // screen at all, there's nowhere to make it: niri would refuse it and
    // Quickshell warn, so it waits unmade for the next screen, which changes
    // the screens again.
    Connections {
        target: Quickshell

        // A screen still listed is remade from once the change settles. The
        // one the surface is on, gone, is let go at once: until then every
        // binding that reads its size (the card's width, height and place)
        // reads a screen Qt has freed, and Quickshell warns it's dangling
        // whenever one runs first, as a displays refresh did (the net's
        // quarantine of vm-screens-keep-the-launcher, 2026-11-05).
        function onScreensChanged() {
            if (root.screenHere !== null && !Quickshell.screens.includes(root.screenHere))
                root.remake();
            else
                Qt.callLater(root.remake);
        }
    }

    function remake() {
        const real = Quickshell.screens.filter(screen => screen.name !== "");
        const kept = surface.visible && screenHere !== null && real.includes(screenHere);
        // Said for the screens test, which waits on the shell having heard
        // the screens change before it looks at what that did.
        const done = kept ? "kept" : "remade";
        Report.say(`launcher heard ${Quickshell.screens.length} screens, ${done}`);
        if (kept)
            return;
        open = false;
        screenHere = screenFocused();
        surface.visible = false;
        surface.visible = screenHere !== null;
    }

    // Nothing at all: the pointer's reach and niri's blur while closed.
    Region {
        id: nowhere
    }

    // The card and the drawer out beside it, for the pointer and the blur.
    Region {
        id: cardAndDrawer
        regions: [card.area, drawerCard.area]
    }

    // Mapped all along, so opening makes no surface and draws no first
    // frame before niri hands over the keys. It keeps the card's size while
    // closed, so an opening moves it rather than growing it: grown from a
    // pixel, each opening waited on niri's configure and new buffers before
    // a frame at its size, 100 to 150 ms past its own work on Joel's laptop
    // (2026-11-10). Closed, it sits up and left of the screen but for its
    // last pixel, so niri composites no card-sized surface over every
    // frame while there's nothing on it. Wholly off the screen, niri
    // answered its frames once a second, and Qt, waiting on each, took the
    // surface for hidden and drew it again as it was answered, a frame a
    // second for as long as it stayed closed.
    PanelWindow {
        id: surface

        Counted { name: "launcher" }
        visible: true
        screen: root.screenHere
        // Placed from the left, so the card sits where cardLeft says with
        // the drawer's room on its right, sized once for the screen.
        anchors.top: true
        anchors.left: true
        // Quickshell's type files can't place margins, so qmllint can't.
        margins.top: root.cardUp ? root.cardTop - card.reach // qmllint disable unqualified
            : 1 - implicitHeight
        margins.left: root.cardUp ? root.cardLeft - card.reach // qmllint disable unqualified
            : 1 - implicitWidth
        implicitWidth: root.width + root.drawerBeside + 2 * card.reach
        implicitHeight: card.height + 2 * card.reach
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        mask: !root.cardUp ? nowhere : root.drawerOut ? cardAndDrawer : card.area
        BackgroundEffect.blurRegion: !root.cardUp ? nowhere
            : root.drawerOut ? cardAndDrawer : card.area
        WlrLayershell.layer: WlrLayer.Overlay
        // Asked for on demand once niri gives them so (Niri.asksForKeys), so
        // the newest surface Joel opened has the keys and a click on a
        // window takes them, closing the launcher (keysMoved).
        WlrLayershell.keyboardFocus: root.cardUp && !root.lettingGo ? Niri.asksForKeys
            : WlrKeyboardFocus.None
        WlrLayershell.namespace: "launcher"
        // When niri showed an opening's frames (presentedBegin).
        FramePresentation.following: root.presentedFrom >= 0
        FramePresentation.onPresented: (frame, at) => root.framePresented(frame, at)
        FramePresentation.onDiscarded: frame => root.frameDiscarded(frame)

        Connections {
            target: card.Window.window
            enabled: root.cardUp

            function onActiveChanged() {
                root.keysMoved();
            }
        }

        // Each frame's own work on the shell's thread while an opening is
        // felt or a key held, its rows laid out and its sync, so a stall,
        // or a wait past its bound, is told from the frames in it
        // (Pacing.feltFramed).
        Connections {
            target: card.Window.window
            enabled: root.spansHeard

            function onAfterAnimating() {
                root.feltFramed("animating", KeyTimes.now());
                Qt.callLater(root.feltSynced);
            }
        }

        // Words given are shown by the first frame begun after them, so a
        // swap of one already under way isn't taken for it.
        Connections {
            target: card.Window.window
            enabled: root.wordsGiven !== null

            function onAfterAnimating() {
                root.wordsGiven.framing = true;
            }

            function onFrameSwapped() {
                if (!root.wordsGiven.framing)
                    return;
                console.info(`launcher: words given shown ${Math.round(KeyTimes.now()
                    - root.wordsGiven.from)} ms after their Return`);
                root.wordsGiven = null;
            }
        }

        Connections {
            target: card.Window.window
            enabled: root.keysDrawing.waiting.length + root.keysDrawing.framing.length > 0

            function onAfterAnimating() {
                if (root.keysDrawing.waiting.length > 0)
                    root.keysFrameBegun();
            }

            function onAfterRendering() {
                root.keysFrameRendered();
            }

            function onFrameSwapped() {
                root.keysFrameSwapped();
            }
        }

        // An act's refresh is drawn by a frame begun after it, so a swap
        // of one already under way when it ran isn't taken for it, and an
        // act refreshed while a frame is drawn holds back none in that
        // frame (launcher/Pacing.js's frameSwapped).
        Connections {
            target: card.Window.window
            enabled: root.actsDrawing.waiting.length + root.actsDrawing.framing.length > 0

            function onAfterAnimating() {
                if (root.actsDrawing.waiting.length === 0)
                    return;
                for (const one of root.actsDrawing.waiting.filter(each => each.heard
                    === root.keyHeardAt))
                    root.presentedAwait(one.heard, at => root.actPresented(one, at));
                root.actsDrawing = Pacing.frameBegun(root.actsDrawing);
            }

            function onFrameSwapped() {
                root.actsFrameSwapped();
            }
        }

        // The closed card's first frame given to niri, the keys back with
        // the window, is when the closing's garbage is collected.
        Connections {
            target: card.Window.window
            enabled: root.collectDue

            function onFrameSwapped() {
                root.collectDue = false;
                if (!root.cardUp)
                    Qt.callLater(root.collectClosed);
            }
        }

        Connections {
            target: card.Window.window
            enabled: root.afterFrames.length > 0 || root.afterFramesDrawing.length > 0

            // Each is told when its frame began, so a drawer's time says how
            // much of it waited for its frame and how much drew it, and when
            // the shell heard that frame swapped.
            function onAfterAnimating() {
                const begun = KeyTimes.now();
                // The frame about to begin, as FramePresentation will number it.
                const frame = surface.FramePresentation.framesBegun + 1;
                if ((root.afterFrames.includes(root.openDrawn)
                        || root.afterFrames.includes(root.openShown)) && root.openBegun < 0)
                    root.openBegun = begun;
                root.afterFramesDrawing = root.afterFramesDrawing
                    .concat(root.afterFrames.map(then => (heard, carried) =>
                        then(begun, frame, heard, carried)));
                root.afterFrames = [];
            }

            // The keys and acts the frame drew are timed first, as it's
            // swapped, since what waited on it may take a while: Qt calls
            // a handler enabled later after the others, and a drawer that
            // began waiting before its key was made first, its making
            // said as the key's (Joel's down onto Slack, 28 ms before the
            // shell heard its frame swapped, as the drawer made in 28,
            // 2026-11-13). Their own handlers then find nothing to time.
            // What waited on it is told when the swap was heard, read once
            // first, so an opening's time to its frame doesn't count the
            // keys' or the acts' work here as heard late. Another
            // frameSwapped handler Qt calls before this one, as this one
            // enabled again after them is, still counts in it. Each is run
            // as what waits on the frame is, so a throw timing one holds
            // none of it back.
            function onFrameSwapped() {
                const heard = KeyTimes.now();
                Thrown.runEach([() => root.keysFrameSwapped(), () => root.actsFrameSwapped()],
                    said => console.warn(`launcher: timing a frame threw: ${said}`));
                const due = root.afterFramesDrawing;
                root.afterFramesDrawing = [];
                root.afterFramesWithin(due.map(then => carried => then(heard, carried === true)));
                if (root.afterFrames.length > 0)
                    card.Window.window?.update();
            }
        }

        // Each frame while open, so how smoothly it moves is kept with the
        // opening (Trials.qml). Its fade as it closes comes after the
        // opening is kept, so isn't counted.
        Connections {
            target: card.Window.window
            enabled: root.open

            function onFrameSwapped() {
                trials.drew(Date.now(), card.Screen.refreshRate);
            }
        }

        // Priming ends on the second frame swapped, since the first may
        // have been under way before the card was asked for. The second is
        // asked for, so a desktop drawing nothing else still gets it rather
        // than waiting out primeOver.
        Connections {
            target: card.Window.window
            enabled: root.priming

            function onFrameSwapped() {
                root.primedFrames += 1;
                if (root.primedFrames >= 2) {
                    root.primeEnd(`in ${root.primedFrames} frames`);
                } else {
                    card.Window.window.update();
                }
            }
        }

        Connections {
            target: card.Window.window
            enabled: root.framesCounted

            function onFrameSwapped() {
                root.framesDrawn += 1;
            }
        }

        Card {
            id: card
            x: reach
            y: reach
            width: root.width
            // Laid in bands, its head, rows and foot each reaching from the
            // frame's inside edge and centring its own line.
            bands: true
            // Its frame says the keys are here, unless the drawer holds them.
            keys: !QueryKeys.paged(prompt.mode)
            // Clear rather than hidden while closed, since a hidden field
            // can't hold the focus, and a key that came before the card was
            // shown would be lost.
            // Whole while priming unless the screen may be shared, as
            // root.priming says.
            opacity: root.cardUp || root.parting !== "" ? 1
                : root.priming ? (root.primedWhole ? 1 : 0.01) : 0
            // Clear, it's put back to home for the next opening, once the
            // closing's own handler is done (keepHome checks it's still shut).
            onOpacityChanged: {
                if (opacity === 0 && !root.primeEnding) {
                    Qt.callLater(root.keepHome);
                    root.collectDue = true;
                    root.ledSoon();
                }
            }

            // A click before an opening's first frame is drawn fills it in
            // first, then reaches the row beneath as it would have. It fills
            // the bands, not the card's content: the content is as tall as
            // what it holds, this included, so filling that held the card at
            // its tallest, and a card kept on a screen that then shrank ran
            // off its foot (vm-desktop-says-what-happens, 2026-11-10).
            // It stays on while sources still wake, so a click then has
            // each still waiting follow the open before the row beneath
            // acts on its source (a round's finding, 2026-12-08).
            MouseArea {
                anchors.fill: cardBands
                z: 1
                enabled: root.opening || root.fillFinding || root.waking
                onPressed: mouse => {
                    root.filled("click");
                    root.followRest("a click");
                    root.fillFound("click");
                    mouse.accepted = false;
                }
            }

            // Only a parting word's card leaves on the curve; anything
            // else closes on the next frame, as it opens.
            Behavior on opacity {
                enabled: root.fading
                NumberAnimation {
                    duration: Theme.motion.short
                    easing.type: Easing.BezierSpline
                    easing.bezierCurve: Theme.motion.curve
                }
            }

            // From the frame's inside edge to its other, since every band
            // reaches it, each standing its ink on the card's columns.
            Column {
                id: cardBands

                x: -card.inset
                width: card.contentWidth + 2 * card.inset

                // The faces whose capitals set the rows' and the foot's
                // lines (root.rowCaps, root.footBase): TextMetrics rather
                // than a FontMetrics' call, which a binding asks once,
                // before the face has loaded, and reads small ever after
                // (HVD6O3, 2026-11-05).
                TextMetrics {
                    id: nameCaps
                    text: "H"
                    font.family: Theme.level.name.family
                    font.pointSize: Theme.level.name.pointSize
                }

                TextMetrics {
                    id: headingFace
                    text: "H"
                    font.family: Theme.level.name.family
                    font.pointSize: Theme.level.note.pointSize
                }

                TextMetrics {
                    id: footCaps
                    text: "H"
                    font.family: Theme.level.note.family
                    font.pointSize: Theme.level.note.pointSize
                }

                // What's typed, in the band from the frame's inside to its
                // hairline, its line centred there by eye.
                Item {
                    width: parent.width
                    // Words of some length take their lines under the path, which the
                    // rows give up (listBox), so the frame keeps its height.
                    height: root.headTall + root.composedTall
                    opacity: root.wordsShown

                    Prompt {
                        id: prompt
                        // It gives the head to the command line while that's
                        // open, and to what Return on it said until the key
                        // after, as Vim's / and : are one line, keeping the
                        // keys for that key: unseen, not gone.
                        opacity: root.commanding === null && !root.commandSays ? 1 : 0
                        // From the drawer, :{n} and :$ go to its lines,
                        // as they do in his Neovim's window; from visual,
                        // the line takes the rows chosen.
                        onCommanded: range => root.commandLine(root.over
                            ?? (QueryKeys.paged(prompt.mode)
                                ? { go: to => drawerCard.go(to === "$" ? "last" : "first",
                                    to === "$" ? 0 : to) }
                                : root.visual ? { range, things: root.visualRows() }
                                : { range }))
                        steady: true
                        // Vim's / line, opening on the find, but for a
                        // secret, which has no modes, as Vim's inputsecret()
                        // has none (VKCF3Z's vi-paradigm spec, Insert).
                        modal: !prompt.secret
                        // A step holding words, as a save's name, or a row
                        // asking for them, is typed in insert.
                        words: root.holdsWords || !!root.asking
                        editsWords: root.holdsWords && root.selected?.names === true
                        awake: root.open
                        // Shut, it takes no key niri sent before it heard
                        // the launcher let them go (Prompt's taking).
                        taking: root.cardUp
                        fade: Options.caret.fade
                        stopsAfter: Options.caret.stopsAfter
                        wait: Options.keyTiming.wait
                        // From the frame, its own inset inside, at the card's
                        // inset over the gutter's numbers, as Vim's / and :
                        // lines start at column 0, left of its number column:
                        // the line is the screen's, the gutter the buffer's,
                        // and a long ask keeps its room (VKCF3Z, 2026-11-05).
                        // It fills the head's band, so its own centring is
                        // the band's.
                        width: parent.width
                        height: parent.height
                        // A thing held leads the line with its own glyph.
                        readonly property var thing: root.held.length > 0
                            ? root.held[0].row : null
                        // A secret is typed beside the padlock.
                        secret: root.asking !== null && root.asking.secret === true
                        // Start New Work's words on lines of their own under the path, the
                        // path's line keeping its band, and muted once given while it starts.
                        wraps: root.composing
                        composes: root.composing
                        lineTall: root.headTall
                        taken: root.composing && typeof root.asking.taken === "function"
                            && root.asking.taken() === true
                        // The line stands on the rows' columns: a held
                        // thing's glyph, or the padlock, over their glyphs,
                        // where the find's / and the : line's : take its
                        // cell while they last, and what's typed or a
                        // place's name over their names, so nothing moves
                        // between normal, / and : (VKCF3Z, 2026-11-06, on
                        // Joel's "when in normal mode, it shouldn't have a
                        // / at the front"). An ask
                        // leads with nothing, since the line isn't a find
                        // while it stands, its words where the find's are.
                        readonly property bool sigilLeads: !secret && !words && root.asked === null
                        // Home is a place like any other, so its head says
                        // where Joel is as a place's does: its glyph and its
                        // Title, typing after them (VKCF3Z, 2026-11-06: a
                        // bare band said nothing at the top of the screen
                        // he sees most).
                        readonly property bool home: sigilLeads && root.held.length === 0
                        // Nothing in the gutter's column in any mode: the
                        // find's / takes the place glyph's cell while it
                        // lasts, as Vim keeps one cell for its mode, so
                        // normal never shows a bare cell the find fills
                        // (VKCF3Z, 2026-11-06, for Joel's "an extra space
                        // in front of the launcher heading when in command
                        // mode that we don't have in find").
                        glyph: ""
                        cellMark: sigilLeads && mode === "find" ? "/" : ""
                        cellHue: Theme.accent
                        lead: root.asked !== null ? "" : secret ? Theme.glyph.secret
                            : thing ? thing.lead ?? thing.glyph
                            : home ? Theme.glyph.home : ""
                        // Home's mark in a place's own hue, since home's
                        // head is every place's head (VKCF3Z, 2a429f67).
                        leadHue: secret ? Theme.machine
                            : thing ? Theme[thing.leadHue ?? thing.hue] : Theme.voice
                        glyphWidth: root.textAreaAt
                        leadColumn: root.glyphColumn
                        // A folder's path gives way before any other step.
                        // Each step is said on one line, as a name is, so
                        // words carrying lines, as a talk does, never run
                        // down over the rows.
                        chips: home ? [{ text: Words.field.home ?? "", yields: false }]
                            : root.path.map(step => ({ text: step.replace(/\s+/g, " ").trim(),
                                yields: /^[~/]/.test(step) }))
                        // Asked only where the line asks something in
                        // particular, as a name to save by or a file a
                        // program wants: on a find, the mark and the caret
                        // already say "type", so a bare "which?" there was
                        // one more level in a head held to two (VKCF3Z,
                        // 2026-11-06, on Joel's "a bumpy hill").
                        // A place with a head of its own says it here
                        // instead, on any step of its own (Provider.qml's
                        // heading): a collection opened by its chord is
                        // held as no row that opens it.
                        readonly property var standsIn: root.held.length === 0 ? null
                            : root.held[root.held.length - 1].row
                        readonly property string asks: standsIn === null ? ""
                            : (standsIn.from?.heading ?? "") || (standsIn.ask ?? "")
                        hint: asks !== Words.anyAsk ? asks : ""
                        ghost: root.completion
                        // An answer's headline, which y copies, is said in
                        // its ghost, so that flashes in its row's place.
                        ghostFlashed: root.flashing[-1] === true
                        // Nothing at its right: what the selection has to
                        // say is said on its row, at the far end (Choice's
                        // `say`), and where the cursor is, by the gutter's
                        // numbers and the status line, so the head holds
                        // the mark, the path and what's typed alone.
                        aside: ""
                        // A find narrowing the rows says how many it found,
                        // in normal, never counting a row kept where it went.
                        narrowed: root.typed === "" ? ""
                            : Found.foundSaid(root.matches, root.foundPast, Words.field)
                        onPressing: root.keyPressing()
                        // A talk's caret is kept with its words, moved by
                        // a vi motion as much as by typing, as insert would
                        // take it back: as it moves, and as i or I types
                        // where it rests, but never as the launcher shuts,
                        // which goes back to typing with the caret where
                        // normal left it and kept it one letter short again.
                        onCaretChanged: root.drafted()
                        onTypingNowChanged: {
                            if (root.open)
                                root.drafted();
                        }
                        // How the place it's in stands, where its source
                        // says that presses, as People's down daemon, or
                        // stands in part: the place he's in however he
                        // walked there (PlaceRow.js's entered).
                        placeStands: PlaceRow.entered(root.held)?.pressing ?? ""
                        placeInPart: PlaceRow.entered(root.held)?.inPart ?? ""
                        onTextChanged: {
                            // Put back to home while closed, nothing is
                            // searched or timed (keepHome).
                            if (root.keeping)
                                return;
                            // From what the field read before this key, a
                            // key held for answers included (Awaited.js).
                            trials.retyped(Awaited.before({ due: root.keysDue,
                                held: root.answersAwaited }, root.typed), text,
                                !!root.asking);
                            root.drafted();
                            root.lettersTyped();
                            root.searchSoon(text, Date.now(), KeyTimes.now(),
                                KeyTimes.pressed(), root.stepOut, root.steppingIn);
                        }
                        // Return, as the vi-paradigm spec's table has it:
                        // words asked for are handed over; a thing whose
                        // act changes something is stepped into; from the
                        // find, a row that changes something is landed on,
                        // leaving the line for normal; anything else opens
                        // or is done, so a name and one Return opens it;
                        // and one that ends something, from either, only
                        // writes its command on the : line.
                        onAccepted: {
                            // A secret's Return, which its line never reads,
                            // hands over words, so it's timed as acting; with
                            // none typed it hands over nothing (give).
                            if (prompt.secret && prompt.text !== "")
                                root.keyActs("Return");
                            const heard = KeyTimes.now();
                            const pressed = KeyTimes.pressed();
                            // When this Return was pressed, or heard when
                            // its press came with no time, which every
                            // guard below times it by (pressedNow).
                            const at = pressed > 0 ? pressed : heard;
                            root.searchNow();
                            trials.pressed("returns");
                            // A held row is held before all else
                            // (Arming.returnAct); one that ends the session
                            // arms first, and a second Return does it
                            // (pressArming).
                            const one = root.selected;
                            // The first key after a step left by itself
                            // under a row it had to guess, as an ask a
                            // share hides, is a Return meant for that
                            // step: it does nothing to the row, whatever
                            // that row's Return would do, arming Power
                            // Off included. Words asked for are still
                            // given. Only Return is held here, as the
                            // key that step's own act took: a click chose
                            // its row, and another key, as r or an act's
                            // chord, is one Joel pressed with the row
                            // before him, so it acts on it.
                            // Timed from the press, on its own clock, so
                            // a doubled Return is told by when it was
                            // pressed, not when the shell got to it.
                            // The selection is read by key as the Return
                            // comes, as a find searching again since the
                            // leave may have taken the step's row.
                            const under = Held.returnUnder(root.guessed, {
                                keys: prompt.keysTaken,
                                at, depth: root.held.length, asking: !!root.asking,
                                selected: one ? root.steadyId(one) : ""
                            }, Options.keyTiming.wait);
                            const broken = root.guessed.broken;
                            root.guessed = under.next;
                            if (under.holds) {
                                root.heldUnder(broken);
                                root.returned = { act: "waited",
                                    pressed: pressed > 0 ? pressed : null, heard: heard,
                                    done: KeyTimes.now() };
                                return;
                            }
                            const chosen = Arming.returnAct({
                                asking: !!root.asking,
                                landed: root.landedJustNow(at),
                                gone: !!one?.gone,
                                held: root.heldWhyOf([one], one?.returns) !== null,
                                arming: !!root.arms(one),
                                steps: root.stepsThing(one),
                                ends: root.endsSomething(one),
                                lands: root.lands(one)
                            });
                            const arming = chosen === "arming";
                            const act = arming ? root.pressArming(one, 1, at) : chosen;
                            // Arming did its own press, armed or done, and
                            // any landing before it is over.
                            if (arming)
                                root.landedKey = "";
                            else if (act === "gave")
                                root.give(pressed > 0 ? pressed : heard);
                            else if (act === "entered")
                                root.enter(root.selected);
                            else if (act === "lined")
                                root.lineFor(root.selected, at);
                            else if (act === "landed")
                                root.land(root.selected, at);
                            // Held still, run says why and does nothing.
                            else if (act === "ran" || act === "held")
                                root.run(root.selected, false);
                            // A doubled Return is the landing's own press,
                            // so the landing still says what a second does.
                            else
                                root.landedKeys = prompt.keysTaken;
                            root.returned = { act: act, pressed: pressed > 0 ? pressed : null,
                                heard: heard, done: KeyTimes.now() };
                        }
                        // Ctrl+Y on an answer puts the answer in place of
                        // the question, so a sum can be carried on; one
                        // still being asked for leaves the question as it is.
                        onCompleted: {
                            root.searchNow();
                            trials.pressed("tabs");
                            // Ctrl+Y does something only while the field
                            // shows a grey completion, and only takes it, as
                            // his Neovim's completion menu does; stepping in
                            // is normal's right arrow's (Joel, 2026-10-26).
                            // At home there's none, since nothing is typed.
                            // A command puts its start in the field, and a
                            // question only started is finished first.
                            // Nothing to put returns at once: the search
                            // above left nothing due, so another finds
                            // nothing.
                            const does = root.completingNow();
                            switch (does) {
                            case "":
                                return;
                            case "start":
                                root.fill(root.selected.start);
                                break;
                            case "question":
                                text = root.question;
                                break;
                            case "rest":
                                text = text + root.completion;
                                break;
                            case "answer":
                                text = KeyActs.answerPut(root.answer);
                                break;
                            default:
                                // KeyActs.completing said what no case
                                // here does, so Ctrl+Y would quietly do
                                // nothing; said, so it's seen. Each of
                                // KeyActs.completions has its case above.
                                console.warn(`launcher: Ctrl+Y's completion said "${does}", `
                                    + "which the field doesn't do");
                                return;
                            }
                            root.searchNow();
                        }
                        // Normal's Escape at rest: the key list let go, or
                        // the launcher closed, a popup, from any depth, as
                        // his Neovim closes its floats; it never steps out
                        // (the vi-paradigm spec, Normal).
                        onCancelled: key => {
                            root.keyActs(key);
                            if (root.listing)
                                root.listing = false;
                            // Words asked for, as a password, are given up,
                            // back to the row that asked, as Vim's
                            // inputsecret() gives up on Escape.
                            else if (root.asking)
                                root.back();
                            else
                                root.open = false;
                        }
                        // Escape at rest lets the key list go, and words
                        // asked for, as it leaves what's begun, and closes
                        // nothing (Joel, 2026-11-05: "fuck escape quitting").
                        onRested: {
                            if (root.listing) {
                                root.keyActs();
                                root.listing = false;
                            } else if (root.asking) {
                                root.keyActs();
                                root.back();
                            }
                        }
                        // A held arrow's drawer comes as it's let go.
                        onLetGo: root.drawerLetGo()
                        // A Return held short of the offered words' end says
                        // why again, so it is never dropped unexplained.
                        onEndWaited: root.sayOffer()
                        // A key with no meaning here says so, until the next.
                        // A key of the row's own acts does it first.
                        onIdled: key => {
                            if (!root.doKeyed(key))
                                root.say([[ListedKeys.face(key),
                                    (Words.field.hints ?? {}).notHere ?? ""]]);
                        }
                        // - goes up, as his oil's; at home, with nothing
                        // above, it says so, as any key meaning nothing does.
                        onBackward: {
                            root.searchNow();
                            trials.pressed("backs");
                            if (!root.canGoUp)
                                root.say([[root.hintKey("out"),
                                    (Words.field.hints ?? {}).notHere ?? ""]]);
                            else
                                root.back(true);
                        }
                        onOperated: (act, count, motion) => root.operated(act, count, motion)
                        onLettered: (act, count, letter) => {
                            root.searchNow();
                            root.toLetter(act, count, letter);
                        }
                        // The ask, while it stands, takes every key, and one
                        // no keys asked is said in the line's place.
                        confirming: root.asked !== null
                        asking: root.asked?.question ?? ""
                        askingParts: root.asked?.parts ?? null
                        onAnswered: (key, at) => root.answerAsk(key, at)
                        // There's a drawer to go into while it's out with
                        // words to sit on.
                        drawerHere: root.drawerOut && drawerCard.lined
                        reselectable: root.lastVisual !== null
                        // Where Tab goes into the row and - goes up, so
                        // a key that only says it can't acts on nothing.
                        // Tab is asked of the row it will find: a search
                        // held back runs first, as onStepped runs it.
                        intoHere: mode => {
                            root.searchNow();
                            return root.tabGoesIn(root.matches[root.current] ?? null, mode);
                        }
                        // Ctrl+Y on a command's row in a place leaves it,
                        // asked of the row it will find, as intoHere is.
                        fillLeaves: () => {
                            root.searchNow();
                            return root.held.length > 0 && root.completingNow() === "start";
                        }
                        upHere: root.canGoUp
                        // The ask takes a key as answerAsk does, through
                        // askSaid, timed on the clock askOnce puts it on.
                        answerTaken: (key, at) => Confirm.takes(root.askSaid(key, at))
                        keyNow: () => KeyTimes.now()
                        // A search run in the drawer puts its cursor on
                        // the match.
                        onSought: (pattern, forward, count) => {
                            const went = drawerCard.seek(pattern, forward, count);
                            root.saySought(went, went.pattern);
                        }
                        // The highest the selection goes: an answer's headline,
                        // or the row a step's line holds, sits above the rows,
                        // at -1.
                        readonly property int highest: (root.answer && !root.parted(root.answer))
                            || root.lineHeads ? -1 : 0
                        // The rows' keys, in either mode (QueryKeys.js).
                        // Every one is a move, which Operators.moved
                        // says the end of from the rows in view, as the
                        // list has them. Ctrl+D and Ctrl+U scroll the rows
                        // as far as they move the selection, so it keeps
                        // its place in view, as Vim's do.
                        // In the drawer, every one is the drawer's: where
                        // its cursor goes and its view with it, n and N
                        // going on with its search, and o, gv and y its
                        // visual's, y's copy going on the clipboard.
                        onStepped: (act, count) => {
                            root.searchNow();
                            if (QueryKeys.paged(mode)) {
                                const keyIn = root.keyInComing();
                                if (act === "seekNext" || act === "seekPrevious") {
                                    const went = drawerCard.seekOn(act, count);
                                    root.saySought(went, went.pattern);
                                }
                                else if (act === "otherEnd")
                                    drawerCard.otherEnd();
                                else if (act === "reselect")
                                    drawerCard.reselect();
                                else if (act === "copy" || act === "copyLines")
                                    Quickshell.clipboardText = drawerCard.copy(act === "copyLines");
                                else if (act === "keys")
                                    root.listInDrawer();
                                else if (act === "quitSaid")
                                    root.sayQuit();
                                // A page can't be changed, so d c p x say
                                // Vim's E21 where the line was, as E492 is.
                                else if (act === "cannotChange")
                                    root.commandSay((Words.field.hints ?? {}).E21 ?? "", true);
                                else
                                    drawerCard.go(act, count);
                                root.keyInTimed(keyIn, act);
                                return;
                            }
                            switch (act) {
                            case "xit":
                                root.xit();
                                return;
                            case "undoChange":
                                root.undoChange(count);
                                return;
                            case "redoChange":
                                root.redoChange(count);
                                return;
                            case "again":
                                root.doAgain(count);
                                return;
                            case "close":
                                root.open = false;
                                return;
                            case "commandAgain":
                                root.commandAgain();
                                return;
                            case "fold":
                                drawerCard.fold();
                                return;
                            case "numbers":
                                root.numbersRelative = !root.numbersRelative;
                                return;
                            case "keys":
                                root.listing = !root.listing;
                                return;
                            case "lastPlace":
                                root.toLastPlace();
                                return;
                            case "jumpBack":
                                root.jump(-1);
                                return;
                            case "jumpForward":
                                root.jump(1);
                                return;
                            // Tab goes into a row holding parts; on any other
                            // the find's is its next row, and normal's says
                            // it isn't here.
                            case "into":
                                if (root.tabbedIn(mode))
                                    return;
                                act = "next";
                                break;
                            case "follow":
                                root.follow(root.matches[root.current] ?? null);
                                return;
                            case "tagBack":
                                root.tagBack();
                                return;
                            // h and l on a row say Vim's way out and in,
                            // and Backspace as h, read as the one beside
                            // :q is: "l not here \u00b7 \u21b5 open".
                            case "intoSaid":
                            case "outSaid":
                                root.sayTheWay(act);
                                return;
                            case "quitSaid":
                                root.sayQuit();
                                return;
                            case "nextFile":
                                root.beside(1);
                                return;
                            case "previousFile":
                                root.beside(-1);
                                return;
                            case "openOwn":
                                root.matches[root.current]?.openOwn?.();
                                return;
                            // n goes the find's way and N against it.
                            case "matchNext":
                            case "matchBack":
                                root.toMatch((act === "matchNext") !== findsBack, count,
                                    QueryKeys.keyOf(act, "normal"));
                                return;
                            case "letterAgain":
                            case "letterAgainBack":
                                root.toLetter(act, count, "");
                                return;
                            case "otherEnd":
                            case "reselect":
                            case "inParagraph":
                            case "aParagraph":
                                root.visualStep(act, count);
                                return;
                            }
                            const view = list.inView();
                            const to = Headings.moved(act, count, {
                                at: root.current,
                                highest,
                                last: root.matches.length - 1,
                                top: view.top,
                                bottom: view.bottom,
                                screen: root.rows,
                                runOf: at => root.runOf(at)
                            }, root.headingsAt);
                            if (act === "halfDown" || act === "halfUp")
                                list.scrollRows(to - root.current);
                            // Timed under the arrows' names, as they were
                            // before the rows had vi's moves, and the
                            // rest under their first key.
                            const timedAs = { previous: "\u2191", next: "\u2193",
                                pageUp: "page up", pageDown: "page down" };
                            root.arrowed(to, timedAs[act] ?? QueryKeys.keyOf(act, "normal"));
                        }
                    }

                    // The command line, in the find line's place while : is
                    // open, its : where the find's / stands and what's typed
                    // on the rows' names, over the name it completes.
                    Loader {
                        id: commandLoader
                        anchors.fill: parent
                        active: root.commanding !== null
                        onLoaded: item.take(root.commanding?.range ?? "",
                            root.commanding?.typed ?? "")

                        sourceComponent: CommandLine {
                            // Its : in the place glyph's cell, as the find's
                            // / stands, and nothing in the gutter's column.
                            markMiddle: prompt.cellMiddle
                            typedAt: card.inset + root.columns.text
                            menu: root.commanding?.menu ?? []
                            argued: (entry, arg) => root.commandArguments(entry, arg)
                            onRan: read => root.commandRan(read, "Return")
                            // Let go from the drawer, the keys go back onto
                            // its page however it was let go, choosing
                            // nothing, as Vim's visual ends at its : line.
                            // The key that let it go, which the prompt
                            // never reads, closes the line, changing no
                            // source, so it's timed as a move, as the
                            // line's Return is until it acts.
                            onLetGo: (how, key) => {
                                root.keyActs(key, true);
                                root.commandLeft(
                                    QueryKeys.paged(root.commanding?.from ?? "") ? "page"
                                    : how === "dropped" ? root.commanding?.from ?? "normal"
                                    : "normal");
                            }
                        }
                    }

                    // What Return on the command line said, in its place
                    // for the next key alone, as Vim's command line says
                    // E492 or volume=40: its words in text where what's
                    // typed stood, and for what went wrong the failed mark
                    // in the alert where the : stood.
                    Item {
                        anchors.fill: parent
                        visible: root.commandSays

                        Text {
                            x: card.inset
                            anchors.baseline: commandSaidText.baseline
                            visible: root.commandFailed
                            text: Theme.glyph.failed
                            color: Theme.alert
                            font.family: Theme.level.figure.family
                            font.pointSize: Theme.level.figure.pointSize
                        }

                        Text {
                            id: commandSaidText
                            x: card.inset + root.columns.text
                            width: parent.width - x - card.inset
                            y: Bands.baseline(parent.height, saidCaps.tightBoundingRect.height,
                                saidSmalls.tightBoundingRect.height) - baselineOffset
                            text: root.commandSaid
                            textFormat: Text.PlainText
                            elide: Text.ElideRight
                            color: Theme.text
                            font.family: Theme.level.figure.family
                            font.pointSize: Theme.level.figure.pointSize
                            font.weight: Theme.level.figure.weight
                            font.features: Theme.level.figure.features
                        }

                        TextMetrics {
                            id: saidCaps
                            text: "H"
                            font: commandSaidText.font
                        }
                        TextMetrics {
                            id: saidSmalls
                            text: "x"
                            font: commandSaidText.font
                        }
                    }
                }

                // What it reaches, split from what's typed by a hairline,
                // inset to inset, so it spans the ink and never cuts the
                // card into boxes against the frame (VKCF3Z, 2026-11-05).
                Rectangle {
                    id: headLine
                    x: card.inset
                    width: parent.width - 2 * x
                    height: Theme.border
                    color: Theme.edge
                    opacity: root.wordsShown
                }

                // The rows and the foot, from frame to frame: the rows' bands
                // a tie from the head's hairline and from the foot's, so a
                // ground never touches a rule (VKCF3Z, 2026-11-06), and the
                // foot's baseline an inset above the frame.
                Column {
                    width: parent.width

                    // A talk not yet begun has no rows' band, the head's
                    // hairline the one between the field and the foot.
                    Item {
                        width: parent.width
                        height: root.talkless ? 0 : Theme.space.rung.tie
                    }

                    // As tall as it opened, whatever's found, so the foot
                    // never jumps and a row never moves because others
                    // came or went: the rows it doesn't fill are space.
                    Item {
                        id: listBox
                        width: parent.width
                        // Over a viewer only the line's menu, as tall as its
                        // lines, ten at most, as his pumheight; a talk as
                        // tall as its talks, as many as the rows' room holds.
                        height: root.over !== null
                            ? Math.min(commandRows.count, 10) * root.rowTall
                            : root.talkAsked ? Math.min(root.tall, talksShown.tall)
                            : root.tall - root.composedTall
                        opacity: root.wordsShown
                        // It cuts the rows at its edges rather than the list
                        // at its own, so a row's ground reaches out over the
                        // gutter to the frame.
                        clip: true

                        // How a start stands, on the first row's band under the words that
                        // began it: its mark where a row's glyph stands, what it says where a
                        // row's name does, and how long it has waited at the far end, as a
                        // row's figure, so Return is seen to take, once, and the wait to
                        // run rather than hang (Joel, 2026-11-25 14:33: "no confirmation
                        // that it took my enter, no feedback at all").
                        Item {
                            objectName: "startSays"
                            width: parent.width
                            // Two lines at most, so what it says is read whole rather than cut
                            // at its point, a long folder's name with it; the second a Figure
                            // pitch under the first, as a drawer's lines are, not a row's band.
                            height: root.rowTall + Theme.level.figure.pitch
                                * Math.max(0, startSaysText.lineCount - 1)
                            visible: root.startSays !== ""

                            // On the rows' glyph column, so the words under the path and the
                            // start's own line both stand on the column the head's mark does.
                            Text {
                                x: card.inset + root.columns.mark
                                width: Theme.level.name.pitch
                                horizontalAlignment: Text.AlignHCenter
                                y: startSaysText.y + startSaysText.baselineOffset - baselineOffset
                                text: Theme.glyph[root.startMark] ?? ""
                                color: root.startMark === "failed" ? Theme.alert
                                    : root.startMark === "done" ? Theme.success : Theme.muted
                                font.family: Theme.level.figure.family
                                font.pointSize: Theme.level.figure.pointSize
                            }

                            Text {
                                id: startSaysText
                                x: card.inset + root.columns.text
                                width: startWaited.x - x - Theme.space.rung.groups
                                y: Bands.baseline(root.rowTall, startCaps.tightBoundingRect.height,
                                    startSmalls.tightBoundingRect.height) - baselineOffset
                                text: root.startSays
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                maximumLineCount: 2
                                lineHeightMode: Text.FixedHeight
                                lineHeight: Theme.level.figure.pitch
                                elide: Text.ElideRight
                                color: Theme.text
                                font.family: Theme.level.figure.family
                                font.pointSize: Theme.level.figure.pointSize
                                font.weight: Theme.level.figure.weight
                                font.features: Theme.level.figure.features
                            }

                            Text {
                                id: startWaited
                                objectName: "startWaited"
                                x: parent.width - card.inset - implicitWidth
                                anchors.baseline: startSaysText.baseline
                                text: StartSaid.waited(root.startSince, root.startNow)
                                textFormat: Text.PlainText
                                color: Theme.muted
                                font.family: Theme.level.figure.family
                                font.pointSize: Theme.level.figure.pointSize
                                font.features: Theme.level.figure.features
                            }

                            TextMetrics {
                                id: startCaps
                                text: "H"
                                font: startSaysText.font
                            }
                            TextMetrics {
                                id: startSmalls
                                text: "x"
                                font: startSaysText.font
                            }
                        }

                        // The command line's menu, while : is open: its lines
                        // are the list, in the rows' place, each a row as any
                        // other is, its glyph, its command in Vim's help
                        // notation on the names' column under what's typed,
                        // the act it names in its words and its key at its
                        // right, rather than a menu indented under the line
                        // (Joel, 2026-11-06: "i don't like how auto
                        // completions are indented, they signal the wrong
                        // organizational concept"). The place's rows stay
                        // as they were beneath it, the cursor on its row, so
                        // they come back as the line is let go.
                        //
                        // Its rows are made once, as many as the room shows,
                        // and kept for the launcher's life, each showing the
                        // line at its place in the menu, so a : rebinds them
                        // rather than making them again. A row is a Choice,
                        // about 3 ms to make, and a list making a menu's anew
                        // on every : spent most of Joel's 48 to 72 ms on the
                        // key (his journal, 15 November); a ListView's reuse
                        // drops what it keeps within a layout or two, so a :
                        // minutes on made them all again. It answers what the
                        // gutter, the containment judge and the cases read of
                        // a ListView: count, contentY, indexAt, itemAtIndex
                        // and contentItem.
                        Item {
                            id: commandRows
                            x: root.textAreaAt
                            width: parent.width - x
                            height: parent.height
                            visible: root.commanding !== null
                            clip: true

                            readonly property var shown: commandLoader.item?.shown ?? []
                            readonly property int count: shown.length
                            // The line Tab or an arrow chose, -1 for none, read
                            // from the command line rather than a list's own
                            // current row, which a ListView set to its first
                            // row as a model came, so a line stood chosen
                            // before any key chose it.
                            readonly property int chosen: commandLoader.item?.choosing.at ?? -1
                            // How far down the menu it shows, as a list's
                            // contentY: the chosen line kept whole in view.
                            property real contentY: 0
                            readonly property int first: Math.floor(contentY / root.rowTall)
                            // As many rows as the tallest room shows, the
                            // card's or a viewer's ten, and one a scroll cuts.
                            readonly property int room: Math.ceil(Math.max(root.tall,
                                10 * root.rowTall) / root.rowTall) + 1
                            readonly property alias contentItem: commandLines

                            function indexAt(x, y) {
                                const at = Math.floor(y / root.rowTall);
                                return at >= 0 && at < count ? at : -1;
                            }
                            function itemAtIndex(at) {
                                const row = commandSlots.itemAt(at - first);
                                return row && row.at === at && row.visible ? row : null;
                            }
                            // Kept in bounds, as a list stops at its own.
                            function bounded(y) {
                                return Math.max(0, Math.min(y, count * root.rowTall - height));
                            }
                            function keepChosen() {
                                if (chosen < 0) {
                                    contentY = 0;
                                    return;
                                }
                                const top = chosen * root.rowTall;
                                if (top < contentY)
                                    contentY = top;
                                else if (top + root.rowTall > contentY + height)
                                    contentY = top + root.rowTall - height;
                                contentY = bounded(contentY);
                            }
                            // Rows are made only as a menu first needs more
                            // than it has, so a launcher that never sees :
                            // makes none.
                            function makeRows() {
                                const wanted = Math.min(count, room);
                                while (commandMade.count < wanted)
                                    commandMade.append({ slot: commandMade.count });
                            }
                            onChosenChanged: keepChosen()
                            // A room grown under the same menu makes the rows
                            // it now shows, and a box grown or shrunk keeps
                            // the chosen line whole, as a list's would.
                            onRoomChanged: makeRows()
                            onHeightChanged: keepChosen()
                            onCountChanged: {
                                makeRows();
                                contentY = bounded(contentY);
                                Qt.callLater(root.placeNumbers);
                            }
                            onContentYChanged: Qt.callLater(root.placeNumbers)

                            ListModel {
                                id: commandMade
                            }

                            Item {
                                id: commandLines
                                y: -commandRows.contentY
                                width: commandRows.width
                                height: commandRows.count * root.rowTall

                                Repeater {
                                    id: commandSlots
                                    model: commandMade

                                    delegate: Item {
                                        id: commandRow

                                        required property int index
                                        // The menu's line it shows, as a
                                        // list's delegate's index.
                                        readonly property int at: commandRows.first + index
                                        readonly property var modelData: commandRows.shown[at]
                                            ?? null
                                        readonly property var act: modelData?.act ?? null
                                        readonly property string named: modelData === null ? ""
                                            : Commands.called(modelData) + (modelData.after ?? "")

                                        visible: modelData !== null
                                        y: at * root.rowTall
                                        width: commandRows.width
                                        height: root.rowTall
                                        // Its name's baseline, down from its top,
                                        // which the gutter sets its number on.
                                        readonly property real nameBaseline:
                                            commandChoice.nameBaseline
                                        readonly property bool drawnChosen: visible
                                            && commandChoice.selected
                                        Component.onCompleted: root.commandRowsMade += 1

                                        Choice {
                                            id: commandChoice
                                            anchors.fill: parent
                                            groundFrom: commandRows.x
                                            selected: commandRow.at === commandRows.chosen
                                            shown: card.opacity > 0 && !root.priming
                                                && commandRow.visible
                                            glyph: commandRow.modelData?.glyph
                                                || (commandRow.act?.glyph ?? "")
                                            hue: Theme[commandRow.modelData?.hue
                                                || (commandRow.act?.hue ?? "")] ?? Theme.text
                                            name: commandRow.named
                                            count: commandRow.modelData?.title ?? ""
                                            side: commandRow.modelData?.key ?? ""
                                        }
                                    }
                                }
                            }
                        }

                        // A talk's talks, newest first, on the rows' names'
                        // column out to the inset, the room under the last
                        // baseline the room over the first capital, as the
                        // line keeps its own. Being few, they stand whole, with
                        // no room set to bound them.
                        TalkSpoken {
                            id: talksShown
                            readonly property real tall: root.talkless ? 0
                                : whole + Theme.level.words.pitch
                                    - talkCaps.tightBoundingRect.height
                            visible: root.talkAsked && !root.talkless
                            width: parent.width - card.inset
                            textAt: card.inset + root.columns.text
                            gap: Theme.level.figure.pitch
                            up: root.open
                            exchanges: root.talks

                            TextMetrics {
                                id: talkCaps
                                text: "H"
                                font.family: Theme.level.words.family
                                font.pointSize: Theme.level.words.pointSize
                            }
                        }

                        // The rows' numbers (Gutter.qml), in every mode, in
                        // the room the place's list can number, so no row
                        // moves on a mode change or a letter.
                        Gutter {
                            id: rowsGutter
                            x: card.inset
                            // Over the rows' grounds, which reach under it.
                            z: 1
                            height: parent.height
                            clip: true
                            slots: Math.ceil(height / root.rowTall) + 1
                            // On the : line, its menu's chosen line, which
                            // its numbers count as the rows' are counted.
                            current: root.commanding !== null ? commandRows.chosen
                                : root.headingsAt.length > 0
                                ? Headings.rank(root.headingsAt, root.current) : root.current
                            relative: root.numbersCounted
                            digits: root.gutterDigits
                            // On the : line, as many as its lines need.
                            figures: root.commanding !== null
                                ? String(Math.max(1, commandRows.count)).length
                                : root.numberDigits
                            shown: root.numbered
                        }

                        // Where the rows are drawn moves the gutter's numbers
                        // with them, wherever it scrolls.
                        Connections {
                            target: list
                            function onContentYChanged() { root.placeNumbers(); }
                            function onContentHeightChanged() { root.placeNumbers(); }
                            function onOriginYChanged() { root.placeNumbers(); }
                            function onYChanged() { root.placeNumbers(); }
                        }

                        ListView {
                            id: list

                            visible: root.over === null && root.commanding === null
                            // Beside the gutter, which numbers its rows in
                            // normal and keeps its room everywhere else, out
                            // to the frame, its rows keeping their own inset.
                            x: root.textAreaAt
                            width: parent.width - x
                            anchors.top: parent.top
                            // Below the empty line, where it says a place
                            // holds nothing but ways elsewhere. With no row
                            // to show it holds still: Qt's list drops every
                            // row it laid aside whenever it moves, so a find
                            // finding nothing threw them away, and taking it
                            // back, or - after it, built 3 to 9 rows afresh,
                            // 14 to 21 ms laying them out (2026-11-17).
                            anchors.topMargin: nothingShown.visible && root.matches.length > 0
                                ? root.rowTall : 0
                            anchors.bottom: parent.bottom
                            // How many characters the widest of what graphed rows
                            // have said at their right in this step, as Choice
                            // says it, so their graphs stand in one column that
                            // holds still as 9% becomes 10% (root.figuresWidest).
                            readonly property int figures: root.figuresWidest
                            // And the widest any row has said there.
                            readonly property int sides: root.sidesWidest
                            boundsBehavior: Flickable.StopAtBounds
                            // How many times the wheel or a flick has come to
                            // rest, so a check can tell a turn that rested
                            // where it set off from one not yet heard.
                            property int movementsEnded: 0
                            // Where the wheel or a flick leaves a list that
                            // rests whole, it rests on a row's top, the way
                            // it went from where it began, so a turn up of
                            // less than a row isn't undone (Headings.rested).
                            property real movedFrom: 0
                            onMovementStarted: list.movedFrom = list.contentY
                            onMovementEnded: {
                                if (root.restsWhole)
                                    list.contentY = Headings.rested(list.contentY, list.headed(),
                                        list.movedFrom);
                                list.movementsEnded += 1;
                            }
                            // A row built past the view each way, so the
                            // next an arrow reaches is drawn before it's
                            // shown. Qt's own cache, about seven rows, made
                            // a first letter or a step into a place draw 15
                            // rows where 8 are shown, and a letter's layout
                            // took 27 ms where one row ahead took 14 to 17
                            // in the sandbox (2026-11-10). Held arrows still
                            // draw one row a step either way. A pixel short
                            // of a row, since Qt builds a row whose top
                            // meets the cache's edge, and a view a whole
                            // number of rows tall drew a row with no pixel
                            // in reach (qquicklistview.cpp's pos <= fillTo).
                            cacheBuffer: root.rowTall - 1
                            // The rows by what each is (steadyId), each
                            // drawn once and kept while it's there: a refresh,
                            // each second inside Machine and four times a
                            // second while Sound's meter runs, made every row
                            // afresh, restarting whatever moved on it (the
                            // launcher audit's finding 30, Joel's yes on
                            // 2026-10-26). A row kept reads what it says now
                            // from root.matches by its place.
                            model: ListModel {
                                id: rowsKept
                            }
                            // A row let go is kept aside and given to the
                            // next row new to the list, rather than each
                            // being built from nothing: a step into Desktop
                            // or Machine built every row it showed, 2.5 to 3
                            // ms each, two thirds of the step's own work,
                            // and taking them from those let go took that
                            // from 40 ms to 14 under load (2026-11-10). A row
                            // kept aside says nothing and is selected by
                            // nothing, so it takes nothing of what it was
                            // to the row it's given (entry.aside).
                            reuseItems: true

                            // What each kept row is, in the order they stand,
                            // so keeping them never reads the model back.
                            property var keptKeys: []
                            // Each kept row's mark, in the order they stand,
                            // given as it's put in and kept while it stays
                            // (RowsKept.marked); the row each mark shows now;
                            // and how many marks have been given.
                            property var keptMarks: []
                            property var rowOf: ({})
                            property int marksGiven: 0
                            // How many rows the last keeping drew afresh, and
                            // how long laying them out took, which a key's
                            // showing says beside its own time, or null
                            // until the rows it composed were kept.
                            property var keptLast: null
                            // What the last step back out's keeping said
                            // of the row it came to (keptLast's split),
                            // kept past the keepings after it, or null
                            // until one is kept, those that change no
                            // row included.
                            property var steppedLast: null
                            // The last step back out's keeping whole
                            // (keptLast), kept past those after it as
                            // steppedLast is, for the check that its
                            // split's rows were tallied.
                            property var steppedKept: null
                            // What the laying in hand spent on each kind of
                            // row it built or took back, `{ kind: { rows, ms
                            // } }`, and when its last row was done or its
                            // part began, so a row begun before, such as one
                            // made ahead and only finished now, counts only
                            // what it took since (RowsKept.begunLaying); or
                            // null outside one, so no other row's drawing
                            // adds to it.
                            property var laidBy: null
                            // Whether keeping them last put every row in
                            // again (RowsKept.afresh), so they stand from
                            // the list's start, whatever it was scrolled to.
                            property bool afresh: false

                            // Brings the kept rows into line with these, by
                            // what each is (RowsKept.js): a row listed before
                            // stays wherever it moves, and only a row new to
                            // the list is drawn afresh. Says whether they
                            // were all the same. The rows go in between the
                            // removing and the rest, so no kept row ever
                            // reads past the end of the rows it reads: the
                            // removing leaves none past the old ones' end,
                            // and the new ones reach as far as what's left
                            // and what's added.
                            function keep(rows) {
                                const keying = KeyTimes.now();
                                const keys = RowsKept.said(root.listedLately, rows, "keys",
                                    () => rows.map(row => root.pairedId(row)));
                                root.openSplit("rows' ids", keying);
                                // More rows moving than the card shows are
                                // listed afresh, which reads each row in view
                                // once, where each move read them again.
                                const steps = RowsKept.steps(list.keptKeys, keys, root.rows);
                                list.afresh = RowsKept.whole(list.keptKeys, steps);
                                list.keptKeys = keys;
                                let given = list.marksGiven;
                                const marking = RowsKept.marked(list.keptMarks, steps,
                                    () => given++);
                                list.marksGiven = given;
                                list.keptMarks = marking.marks;
                                const rowOf = Object.create(null);
                                marking.marks.forEach((mark, at) => {
                                    rowOf[mark] = rows[at];
                                });
                                // Where a step back out lands, said of every
                                // one, those that keep every row included.
                                const landing = root.backTo === null || rows.length === 0 ? -1
                                    : root.leftAt(root.backTo, rows);
                                const arrival = { back: landing, stepping: root.backTo !== null,
                                    empty: rows.length === 0 };
                                if (steps.length === 0) {
                                    root.washedBy = root.words;
                                    list.rows = rows;
                                    list.rowOf = rowOf;
                                    list.keptLast = { fresh: 0, laying: 0, split: arrival };
                                    if (root.backTo !== null) {
                                        list.steppedLast = arrival;
                                        list.steppedKept = list.keptLast;
                                    }
                                    return true;
                                }
                                for (const step of steps.filter(one => one.remove !== undefined))
                                    rowsKept.remove(step.remove, step.count);
                                root.washedBy = root.words;
                                list.rows = rows;
                                list.rowOf = rowOf;
                                // Whenever rows go and others come, those
                                // let go are laid aside before the new ones
                                // are put in, so those are given them: a
                                // view lets go of the rows a change removed
                                // only after it has made the rows it put
                                // in, so with none aside yet it built every
                                // row anew, as on a shell's first key,
                                // Joel's "m" 8 of them in 15 ms
                                // (2026-11-11), and on a letter keeping a
                                // few rows, which isn't listed afresh, his
                                // "m" from home 8 in 43 ms (2026-11-14).
                                // Its laying is said with the rest.
                                // Read on the rows' own clock, so the laying
                                // begins where their times do (laidBy).
                                const asideFrom = KeyTimes.now();
                                const built = root.rowsBuilt;
                                const drawn = root.rowsDrawn;
                                // Whose rows it spends on is said too, since
                                // Joel's "aq" took 8 rows back in 112 ms, 14
                                // a row, where the keys lab's take 0.9
                                // (2026-11-18), and the lab holds his agents
                                // only given LAB_AGENTS, and none of his runs
                                // or people.
                                const laidBy = RowsKept.begunLaying(asideFrom);
                                list.laidBy = laidBy;
                                let aside = 0;
                                let laying = 0;
                                let placed = null;
                                try {
                                    if (steps.some(one => one.remove !== undefined)
                                        && steps.some(one => one.insert !== undefined))
                                        list.forceLayout();
                                    aside = KeyTimes.now() - asideFrom;
                                    placed = list.placeAll(steps, marking, rows, landing, laidBy);
                                    // Laid out now rather than at the next
                                    // frame, so the rows drawn stand where
                                    // they will and the selection is placed
                                    // from them (rowY). How many rows the
                                    // laying built and took back from those
                                    // let go are said beside it, since Joel's
                                    // "ca" laid for 191 ms with 15 rows new
                                    // and "batt" for 1 with 1 (2026-11-11):
                                    // rows moving into view are drawn too,
                                    // and a laying long for the rows it drew
                                    // is spent elsewhere. A row finished from
                                    // here is given none of the placing before,
                                    // which the laying leaves out too.
                                    laying = KeyTimes.now();
                                    RowsKept.restarted(laidBy, laying);
                                    // A step back out lays them out around
                                    // the row it comes back to (root.backTo),
                                    // scrolled there alone: positionViewAtIndex
                                    // would lay them out where the list stood
                                    // first, and then again there. Where rows
                                    // are kept, those drawn still stand where
                                    // they stood until laid out, so a row put
                                    // in or moved above it puts this off by
                                    // its height, and reselect lays them out
                                    // again where the row stands: twice, as
                                    // before.
                                    if (landing >= 0)
                                        list.contentY = root.scrollFor(landing, root.backTo.above);
                                    list.forceLayout();
                                } finally {
                                    list.laidBy = null;
                                    // As a kept opening's rows say it
                                    // (openSplit): built or taken back.
                                    root.openSplit("rows' laying", asideFrom);
                                }
                                const { from, whole, split } = placed;
                                // One reading of the clock, said whole and fine.
                                const layingTook = KeyTimes.now() - laying + aside + split;
                                list.keptLast = {
                                    fresh: steps.reduce((all, step) => all
                                        + (step.keys ?? []).length, 0),
                                    // Whole milliseconds, as the journal has
                                    // always said it, though the rows' clock
                                    // reads finer.
                                    laying: Math.round(layingTook),
                                    // And fine, which a showing's putting
                                    // in is told less (Trials.showingSplit).
                                    layingFine: layingTook,
                                    // Whole too, as its time was before the
                                    // rows' clock timed it.
                                    split: Object.assign({ from, took: Math.round(split), whole },
                                        arrival),
                                    built: root.rowsBuilt - built,
                                    reused: root.rowsDrawn - drawn - (root.rowsBuilt - built),
                                    laidBy: laidBy.kinds
                                };
                                if (root.backTo !== null) {
                                    list.steppedLast = list.keptLast.split;
                                    list.steppedKept = list.keptLast;
                                }
                                return false;
                            }

                            // Puts the rows `steps` move or bring in where
                            // they go, each new run given its marks
                            // (`marking`), once those they replace are
                            // aside, and says where a step back out to
                            // `landing` among `rows` split them, whether
                            // it put every row in, and what its split took,
                            // its rows tallied in `laidBy`'s laying.
                            function placeAll(steps, marking, rows, landing, laidBy) {
                                // Told where they stand before they go in,
                                // once those they replace are aside, so each
                                // is laid out once, wearing its place: told
                                // after, every row of a step in from home
                                // was laid out again for it.
                                root.rowsPlaced(false);
                                const puts = steps.filter(one => one.remove === undefined);
                                const whole = landing >= 0
                                    && RowsKept.allAfresh(puts, rows.length);
                                const from = landing > 0 && whole
                                    ? RowsKept.splitFrom(landing,
                                        root.scrollFor(landing, root.backTo.above)
                                            - list.rowY(0),
                                        at => root.tallOf(rows[at], at))
                                    : 0;
                                let put = 0;
                                let split = 0;
                                for (const step of puts) {
                                    if (step.move !== undefined) {
                                        rowsKept.move(step.move, step.to, 1);
                                    } else {
                                        const marks = marking.given[put++];
                                        const entries = step.keys.map((key, at) =>
                                            ({ key, mark: marks[at] }));
                                        // A step back out to a row well down
                                        // a list put in afresh puts in the
                                        // rows from the view's top first, then
                                        // those above them (RowsKept.splitFrom):
                                        // rows put in above those drawn make
                                        // only those in its buffer, the view
                                        // held still (Qt's QQuickListViewPrivate
                                        // ::applyInsertionChange). Above those
                                        // in view, not merely drawn: so the
                                        // first go in scrolled a row down,
                                        // more than the buffer's row less a
                                        // pixel. Coming back to a notice
                                        // sixteen rows down drew 18 rows for
                                        // the 10 it shows. Each row reads
                                        // what it shows by its mark, so the
                                        // rows below, a moment at places
                                        // `from` short of their own, read
                                        // their own rows, and no frame comes
                                        // between the two. What a row keys
                                        // on its place, its height and
                                        // whether it's selected, is worked
                                        // out again at the second.
                                        if (from > 0) {
                                            // Its rows are given none of
                                            // the placing before, which the
                                            // laying leaves out (laidBy).
                                            const splitting = KeyTimes.now();
                                            RowsKept.restarted(laidBy, splitting);
                                            list.contentY = list.rowY(0)
                                                + list.rowHeight(from);
                                            rowsKept.insert(0, entries.slice(from));
                                            list.forceLayout();
                                            rowsKept.insert(0, entries.slice(0, from));
                                            list.forceLayout();
                                            split = KeyTimes.now() - splitting;
                                        } else {
                                            rowsKept.insert(step.insert, entries);
                                        }
                                    }
                                }
                                return { from, whole, split };
                            }

                            // Whether the rows shown have been laid out since
                            // they last came afresh, so reveal can read where
                            // a row stands rather than leave it to Qt's
                            // estimate.
                            property bool settled: false
                            readonly property var shown: root.matches
                            property string typedWas: ""
                            // The rows as the kept ones read them, set by
                            // keep partway through, so none reads past the end.
                            property var rows: []
                            onShownChanged: {
                                const same = list.keep(root.matches);
                                // Told where they stand once they're the
                                // rows drawn, so those they replace aren't.
                                root.rowsPlaced(!same);
                                // The selection goes where its row now
                                // stands, should a row above it have changed
                                // height.
                                list.pick();
                                if (same && root.typed === list.typedWas) {
                                    Qt.callLater(root.settledNow);
                                    return;
                                }
                                list.typedWas = root.typed;
                                list.settled = false;
                                Qt.callLater(() => list.settled = true);
                                Qt.callLater(root.settledNow);
                            }

                            // The selection stands on its row, and the list
                            // scrolls to show it, in the frame after the key
                            // that moved it, as Vim's cursorline does: the
                            // bar gliding while the row's words lit at once
                            // put the two on different rows for a frame or
                            // two (Joel, 2026-11-13 23:38: "the selection
                            // can drag behind what is actually currently
                            // active"; VKCF3Z, 9d5caf24).
                            //
                            // Where the selection is drawn, set by pick as
                            // the selection or its rows change, and by
                            // pickOn as Qt lays the selected row, since
                            // where a row stands is read from the rows
                            // drawn, which no binding hears.
                            property real pickY: 0

                            // Where the fill sits on a row, in the list's
                            // own place, as its rows' y is.
                            function fillAt(at) {
                                return list.rowY(at) + list.rowHeight(at) - root.rowTall;
                            }

                            // Where a row's own place starts in the list,
                            // its gap above it included, counted from a row
                            // the list has drawn. Qt places what it hasn't
                            // drawn by the average height of what it has,
                            // so with a gap above some rows the origin and
                            // the heights summed from it put the fill off
                            // its row and aimed the list above its first,
                            // leaving an empty band at the top (Joel,
                            // 2026-11-08). With nothing drawn, the estimate
                            // is all there is.
                            function rowY(at) {
                                const drawn = list.itemAtIndex(at) !== null ? at
                                    : list.indexAt(list.width / 2, list.contentY + 1);
                                const item = drawn >= 0 ? list.itemAtIndex(drawn) : null;
                                return item === null ? list.originY + list.rowTop(at)
                                    : item.y + list.rowTop(at) - list.rowTop(drawn);
                            }

                            // A place to scroll to, kept within the rows:
                            // never above the first nor past the last.
                            function clamped(to) {
                                const last = root.matches.length - 1;
                                const least = list.rowY(0);
                                const most = last < 0 ? least : Math.max(least,
                                    list.rowY(last) + list.rowHeight(last) - list.height
                                        + list.bottomMargin);
                                return Math.max(least, Math.min(to, most));
                            }

                            // Room under the last row where the list rests
                            // whole, so at its end too its view rests on a
                            // row's top (Headings.rested), the list's own
                            // bounds holding it there: less than a row's,
                            // and never drawn on.
                            bottomMargin: root.restsWhole ? list.restRoom() : 0
                            function restRoom() {
                                const last = root.matches.length - 1;
                                const most = last < 0 ? 0
                                    : list.rowTop(last) + list.rowHeight(last) - list.height;
                                if (most <= 0)
                                    return 0;
                                return Math.max(0, Headings.rested(most, {
                                    count: root.matches.length,
                                    top: one => list.rowTop(one)
                                }) - most);
                            }

                            function pick() {
                                list.pickY = list.fillAt(root.current);
                            }

                            // The selection onto its row, from where Qt has
                            // just laid it and how tall it's drawn, as its
                            // words sit on its foot.
                            function pickOn(entry) {
                                list.pickY = entry.y + entry.height - root.rowTall;
                            }

                            // Where a row's own place starts and ends in the
                            // list, its gap above it included.
                            function rowTop(at) {
                                let top = 0;
                                for (let each = 0; each < at && each < root.matches.length; each += 1)
                                    top += root.tallOf(root.matches[each], each);
                                return top;
                            }

                            function rowHeight(at) {
                                return root.tallOf(root.matches[at], at);
                            }

                            // Where a row's name has its baseline, down
                            // from the card's top, or null while it isn't
                            // drawn: the line the drawer's title sits on.
                            function baselineOf(at) {
                                const entry = list.itemAtIndex(at);
                                return entry ? entry.mapToItem(card, 0, entry.nameBaseline).y : null;
                            }
                            // A drawn row's words, what it holds or its
                            // note: their baseline on the card, how far
                            // they stand from its name, and their face;
                            // null for a row not drawn or saying none.
                            function wordsOf(at) {
                                const entry = list.itemAtIndex(at);
                                const row = entry?.drawnRow;
                                return row && row.detail !== "" ? {
                                    baseline: root.hundredths(
                                        entry.mapToItem(card, 0, row.y + row.detailBaseline).y),
                                    gap: root.hundredths(row.detailGap),
                                    face: row.detailFace
                                } : null;
                            }

                            // The first and last rows wholly in view, read
                            // from the rows the list has drawn, as H M L
                            // take them.
                            function inView() {
                                const from = list.contentY;
                                const whole = at => {
                                    const entry = list.itemAtIndex(at);
                                    return entry !== null && entry.y >= from - 0.5
                                        && entry.y + entry.height <= from + list.height + 0.5;
                                };
                                // From the row at the view's top, past one
                                // cut by it, to the last that ends in it.
                                let top = Math.max(0, list.indexAt(list.width / 2, from));
                                const most = Math.min(root.matches.length, top + 2 * root.rows);
                                while (top < most && !whole(top))
                                    top += 1;
                                if (top >= most)
                                    return { top: root.current, bottom: root.current };
                                let bottom = top;
                                while (bottom + 1 < most && whole(bottom + 1))
                                    bottom += 1;
                                return { top, bottom };
                            }

                            // Scrolls by a number of rows, down or up, as
                            // far as the rows go, so the selection moved as
                            // far keeps its place.
                            function scrollRows(by) {
                                const top = Math.min(Math.max(0, list.inView().top + by),
                                    Math.max(0, root.matches.length - 1));
                                list.contentY = list.clamped(list.rowY(top));
                            }

                            // Where the list stands to show a row, from
                            // where it stands, moving as little as it can.
                            function showing(at, from) {
                                if (root.restsWhole)
                                    return Headings.rested(list.clamped(Headings.showing(at,
                                        from, list.headed())), list.headed());
                                const top = list.rowY(at);
                                const bottom = top + list.rowHeight(at);
                                return list.clamped(top < from ? top
                                    : bottom > from + list.height ? bottom - list.height : from);
                            }

                            // Whether the list draws `entry` where the view
                            // stands: always where it doesn't rest whole,
                            // and where it does only with what it draws
                            // whole, a heading only with its first row's
                            // too. The gutter asks it too, as the view
                            // moves and before the rows' own bindings have
                            // caught up.
                            function draws(entry) {
                                if (!root.restsWhole || entry.aside)
                                    return true;
                                const span = list.extentOf(entry);
                                const next = entry.index + 1;
                                const below = next < root.matches.length
                                    ? list.itemAtIndex(next) : null;
                                return Headings.drawn({
                                    from: span.from,
                                    to: span.to,
                                    heading: Headings.isHeading(entry.modelData),
                                    under: next >= root.matches.length ? null
                                        : below !== null ? list.extentOf(below)
                                        : { from: entry.y + entry.height, to: entry.y
                                            + entry.height + root.tallOf(root.matches[next],
                                                next) }
                                }, { from: list.contentY, height: list.height });
                            }

                            // Where in the list what `entry` draws starts
                            // and ends: the selected row's whole ground, and
                            // any other row's line, inside its band.
                            function extentOf(entry) {
                                const choice = entry.drawnRow;
                                const top = entry.y + choice.y;
                                if (!entry.aside && entry.index === root.current)
                                    return { from: top, to: entry.y + entry.height };
                                return { from: top + choice.drawnFrom, to: top + choice.drawnTo };
                            }

                            // The list as Headings reads it, to place a
                            // view that rests whole.
                            function headed() {
                                return {
                                    height: list.height,
                                    count: root.matches.length,
                                    top: one => list.rowY(one),
                                    tall: one => list.rowHeight(one),
                                    heading: one => Headings.isHeading(root.matches[one])
                                };
                            }
                            // The rows drawn but cut by the view, by their
                            // place, judged by what each draws where the
                            // list rests whole: none, there.
                            function cut() {
                                const from = list.contentY;
                                const cuts = [];
                                const whole = root.restsWhole;
                                for (let at = 0; at < root.matches.length; at += 1) {
                                    const entry = list.itemAtIndex(at);
                                    if (entry === null || entry.opacity === 0)
                                        continue;
                                    const span = whole ? list.extentOf(entry) : null;
                                    const top = whole ? span.from : entry.y;
                                    const bottom = whole ? span.to : top + entry.height;
                                    if (bottom > from + 0.5 && top < from + list.height - 0.5
                                        && (top < from - 0.5 || bottom > from + list.height + 0.5))
                                        cuts.push(at);
                                }
                                return cuts;
                            }

                            // How many rows, headings aside, are drawn in
                            // the view, as many as the gutter numbers.
                            function drawnRows() {
                                const from = list.contentY;
                                let drawn = 0;
                                for (let at = 0; at < root.matches.length; at += 1) {
                                    const entry = list.itemAtIndex(at);
                                    if (entry === null || !list.draws(entry)
                                        || Headings.isHeading(root.matches[at]))
                                        continue;
                                    if (entry.y + entry.height > from + 0.5
                                        && entry.y < from + list.height - 0.5)
                                        drawn += 1;
                                }
                                return drawn;
                            }

                            // Whether the selection's ground, as drawn
                            // (picked, which follows no row's opacity), is
                            // partly outside the list's box, so a check
                            // sees it cut whatever the rule took its row
                            // for. One wholly out of view is hidden, not
                            // cut.
                            function groundCut() {
                                if (!picked.visible)
                                    return false;
                                const top = picked.mapToItem(listBox, 0, 0).y;
                                const bottom = top + picked.height;
                                return bottom > 0.5 && top < listBox.height - 0.5
                                    && (top < -0.5 || bottom > listBox.height + 0.5);
                            }

                            // Whether the view starts where a row does, with
                            // none cut above it.
                            function restsOnARow() {
                                const at = list.indexAt(list.width / 2, list.contentY + 0.5);
                                const entry = at < 0 ? null : list.itemAtIndex(at);
                                return entry !== null && Math.abs(entry.y - list.contentY) <= 0.5;
                            }

                            // Scrolls just far enough to show the row, as
                            // positionViewAtIndex's Contain does, by where
                            // the rows drawn say it stands once they're laid
                            // out.
                            function reveal(at) {
                                if (!list.settled) {
                                    list.positionViewAtIndex(at, ListView.Contain);
                                    return;
                                }
                                const to = list.showing(at, list.contentY);
                                if (to !== list.contentY)
                                    list.contentY = to;
                            }

                            // The selection itself, under the rows, which
                            // draw no fill of their own here (Choice's fills).
                            Ground {
                                id: picked

                                // Among the rows, so it scrolls with them:
                                // a child of the list itself stayed put as
                                // the list scrolled, and sat as far below
                                // its row as the list had gone down.
                                parent: list.contentItem
                                z: -1
                                // Its row's whole band (Ground.qml). A gap
                                // above a row stays outside its band.
                                from: list.x
                                width: listBox.width
                                height: root.rowTall
                                // Where its row is drawn (fillAt reads the
                                // drawn rows, and pickOn the selected row as
                                // it's laid), so rows coming or going above
                                // a scrolled list, which move its origin and
                                // leave the rows in view where they are,
                                // leave it on its row too (Joel, 2026-10-29:
                                // the highlight sat off the selected text).
                                y: list.pickY
                                visible: root.current >= 0 && root.current < root.matches.length
                                // While the drawer holds the keys the row
                                // stays marked, in the raised role rather
                                // than the selection's, since the keys
                                // aren't here: a mark, not a selection.
                                ink: QueryKeys.paged(prompt.mode) ? "raised" : "selection"
                            }

                            delegate: Item {
                                id: entry

                                // When it began to be made, first of its
                                // bindings, so an opening's frame says how
                                // long its rows took (root.feltRow).
                                readonly property real feltBegun: KeyTimes.now()
                                required property int index
                                required property int mark
                                // What it says now, read by its mark, so a
                                // row kept across a refresh says the new, and
                                // one found again as it was (Member.js's
                                // copiedAgain) is the same row, which nothing
                                // reading it hears as a change. Read by its
                                // place, each row another's going or coming
                                // shifted read a row not its own, then its own
                                // again, every binding on it run twice: the
                                // keys lab's "co" showed one row new in 40 to
                                // 67 ms, 6 to 12 of it laying (2026-11-15). A
                                // row let go has no place (Qt gives it -1)
                                // until it's destroyed, a moment later, and
                                // says what it last said till then, since
                                // read by a place it hasn't, it said nothing
                                // and every binding on it failed.
                                readonly property var modelData: !entry.aside
                                    && entry.index >= 0 ? list.rowOf[entry.mark] ?? entry.said
                                    : entry.said
                                property var said: ({})
                                onModelDataChanged: {
                                    if (!entry.aside && entry.index >= 0)
                                        entry.said = entry.modelData;
                                }
                                // Whether it's kept aside, let go and not yet
                                // given a row (list.reuseItems): it reads
                                // only what it last said, and isn't selected,
                                // so a name reading on stops and rests at its
                                // start, and its turns are counted afresh.
                                property bool aside: false
                                ListView.onPooled: {
                                    entry.aside = true;
                                    choice.letGo();
                                }
                                ListView.onReused: {
                                    const taken = KeyTimes.now();
                                    entry.aside = false;
                                    root.rowsDrawn += 1;
                                    entry.laid(taken, root.feltRow(taken));
                                    entry.placed();
                                }
                                Component.onCompleted: {
                                    root.rowsDrawn += 1;
                                    root.rowsBuilt += 1;
                                    entry.laid(entry.feltBegun, root.feltRow(entry.feltBegun));
                                    entry.placed();
                                }
                                // Where it's laid, told to the selection when
                                // it's the selected row, since Qt lays a row
                                // it hadn't drawn only after the key that
                                // selected it, and pick reads where an undrawn
                                // row stands from those drawn: gg from the
                                // Home Network's foot left the selection's
                                // ground off its row, cut at the list's top
                                // (2026-11-20).
                                // A row whose place in the list changes while
                                // it stays put, as rows come above a scrolled
                                // list, or which gains a gap above it, is laid
                                // anew too.
                                onYChanged: entry.placed()
                                onHeightChanged: entry.placed()
                                onIndexChanged: entry.placed()
                                function placed() {
                                    if (!entry.aside && entry.index >= 0
                                        && entry.index === root.current)
                                        list.pickOn(entry);
                                }
                                // What it took, from `from` to `to`, added to
                                // its kind's while a laying listens, so a
                                // dear one says whose rows were dear. A row
                                // of no kind, as an act, a step's field or an
                                // answer's part, is said by how it's drawn
                                // (sort), never as an answer it isn't.
                                function laid(from, to) {
                                    if (list.laidBy === null)
                                        return;
                                    RowsKept.rowLaid(list.laidBy,
                                        entry.modelData.what || entry.sort, from, to);
                                }
                                // Its own glyph, or the glyph of what it's
                                // inside (rowsGlyph), for an act.
                                readonly property bool own: (modelData.glyph ?? "") !== ""
                                // Holding more (an answer's parts, a row of rows, a
                                // collection, a part whose verb is "more", a figure
                                // that copies and holds more) before doing, and a
                                // figure only once it does nothing else
                                // (Provider.qml's copyRow and holderRow).
                                readonly property bool holds: !!(modelData.opens
                                    || modelData.nested || modelData.verb === "more"
                                    || modelData.figure === true && modelData.targets)
                                readonly property string sort: holds ? "holds"
                                    : modelData.figure === true && !modelData.verbs ? "figure"
                                    : "act"

                                width: list.width
                                height: root.tallOf(modelData, entry.index)
                                // Drawn only wholly in view where the list
                                // rests whole, and a heading only with its
                                // first row, so the view never rests with a
                                // row or a heading cut (VKCF3Z [c09d8222]).
                                opacity: entry.whole ? 1 : 0
                                readonly property bool whole: list.draws(entry)

                                // Its name's baseline, down from its top.
                                readonly property real nameBaseline: choice.y
                                    + choice.nameBaseline
                                // Its row, which the report reads its
                                // words' place from.
                                readonly property alias drawnRow: choice

                                Choice {
                                    id: choice
                                    anchors.bottom: parent.bottom
                                    selected: !entry.aside && entry.index === root.current
                                    flashed: !entry.aside && root.flashing[entry.index] === true
                                    tinted: root.tints(entry.index)
                                    // Seen until the closing card has faded, and
                                    // reading a long name on only while the keys
                                    // are on the rows: with them in the drawer,
                                    // only what they move moves.
                                    // Not while priming, which would read a
                                    // long name on unseen.
                                    shown: card.opacity > 0 && !root.priming
                                        && !QueryKeys.paged(prompt.mode)
                                    fills: false
                                    groundFrom: list.x
                                    glyph: entry.own || entry.sort !== "act"
                                        ? entry.modelData.glyph ?? "" : root.rowsGlyph
                                    // A colour's swatch wears the colour itself.
                                    hue: entry.modelData.swatch
                                        ?? Theme[(entry.own ? entry.modelData.hue
                                            : root.rowsHue) ?? ""] ?? Theme.text
                                    swatch: !!entry.modelData.swatch
                                    // A step in under the row it belongs
                                    // to, as a session under its
                                    // orchestrator (Agents.qml).
                                    depth: entry.modelData.depth ?? 0
                                    heading: entry.modelData.heading === true
                                    sort: entry.sort
                                    graph: entry.modelData.graph ?? null
                                    warns: !!entry.modelData.warns
                                    marked: entry.modelData.marked === true
                                    alerts: !!entry.modelData.alerts
                                    figures: list.figures
                                    sides: list.sides
                                    // A quiet row's name is plain, so its
                                    // marks would read as letters, and its
                                    // letters take no wash.
                                    readonly property var matched: quiet ? []
                                        : root.matchedIn(entry.modelData)
                                    // A row the ask covers wears the tint
                                    // alone, the find's wash giving way, as
                                    // it gives way to the flash (VKCF3Z).
                                    readonly property bool covered: root.asked !== null
                                        && root.askedOver.includes(entry.index)
                                    // A flashed row's name is plain in the
                                    // flash's ink, as a selected one is.
                                    name: entry.modelData.name
                                    markedName: selected || quiet || flashed || covered
                                        ? "" : root.marked(entry.modelData, matched)
                                    finds: covered ? [] : Fuzzy.runs(matched)
                                    chord: entry.modelData.chord
                                    side: typeof entry.modelData.counts === "function"
                                        ? entry.modelData.counts(root.tenth) : entry.modelData.side
                                    sideItems: entry.modelData.sideItems ?? []
                                    count: entry.modelData.count ?? ""
                                    countItems: entry.modelData.countItems ?? []
                                    sideWhole: !!entry.modelData.sideWhole
                                    names: entry.modelData.names === true
                                    countWords: !!entry.modelData.countWords
                                    kind: root.rowsAtHome ? root.kindOf(entry.modelData) : ""
                                    // An armed row reads armed, saying what a
                                    // second Return does (VKCF3Z, 2026-11-12).
                                    landed: selected && root.armedOn(entry.modelData)
                                        ? `\u21b5 ${root.armedSaid(entry.modelData)}`
                                        : selected && root.landedOn(entry.modelData)
                                        ? `\u21b5 ${root.verbOf(entry.modelData)}` : ""
                                    // What the cursor row has to say of how
                                    // it stands, on the row, where the head
                                    // said it before (VKCF3Z, 2026-11-06).
                                    say: selected ? foot.saidStands : ""
                                    // Its note, after its name and what it
                                    // holds, giving way first (VKCF3Z,
                                    // 2026-11-09 [6918348b]).
                                    note: selected ? foot.saidNote : ""
                                    also: entry.modelData.byWord ? root.saidAs(entry.modelData) : ""
                                    // Gone since it was shown, it stays dimmed
                                    // in its place until a key (Steady.js).
                                    // A miss is said as quietly as nothing found.
                                    quiet: !!entry.modelData.gone
                                        || !!entry.modelData.answered && !!entry.modelData.missed
                                    // A click chose its row, so no Return
                                    // after it is one a leave guessed.
                                    onClicked: {
                                        root.clickLetsGo();
                                        root.cursorTaken();
                                        root.guessed = Held.unguessed();
                                        if (root.arms(entry.modelData))
                                            root.pressArming(entry.modelData, 0);
                                        else
                                            root.run(entry.modelData, false);
                                    }
                                }
                            }
                        }

                        // With nothing typed, the shell says what it can do, or an
                        // empty collection says it's empty in its own words, above
                        // its ways elsewhere if it holds them (Showing.js's
                        // saysNothing); with nothing found, it says so. A field
                        // asking for words has only space below it.
                        Choice {
                            id: nothingShown

                            readonly property var holder: root.held.length > 0
                                ? root.held[root.held.length - 1].row : null
                            readonly property var inside: holder?.from ?? null
                            visible: Showing.saysNothing(root.typed, root.matches,
                                holder?.empty) && root.answer === null
                                && root.asking === null && root.commanding === null
                            // The mark its nothing means, and the cat drawn for
                            // it where it's empty: reading by a find that
                            // found nothing, asleep in For You's empty tray,
                            // sitting by any other empty list. The greeting
                            // draws its glyph (Showing.js's nothingMark).
                            readonly property string mark: Showing.nothingMark(root.typed,
                                holder)
                            readonly property var drawing: Theme.pixels[mark] ?? []
                            glyph: drawing.length > 0 ? "" : Theme.glyph[mark]
                            hue: Theme.voice

                            PixelMark {
                                id: nothingCat

                                // Its foot on the sentence's baseline, the
                                // capitals' foot (Choice.qml), so the pixel it
                                // stands taller than a glyph rises as an
                                // ascender would rather than hanging below
                                // the line (VKCF3Z, e5239c50).
                                readonly property real line: (nothingShown.height
                                    + nothingShown.capitals) / 2

                                x: nothingShown.markAt
                                y: line - height
                                visible: rows.length > 0
                                // Its cells are made only once the line
                                // shows, not on every first key typed.
                                rows: nothingShown.visible ? nothingShown.drawing : []
                                hue: nothingShown.hue
                            }
                            quiet: true
                            voiced: true
                            name: root.typed !== ""
                                ? `Nothing answers to \u201c${root.typed}\u201d.`
                                : holder?.empty ? holder.empty
                                : inside?.collection
                                    ? inside.collection.empty ?? `No ${inside.collection.noun} yet.`
                                : "A window, a program, an action, or what a key does."
                        }
                    }

                    // A picture, or a row's whole words, show in the drawer
                    // beside the card, never below the rows, so the card's
                    // height never changes with the selection.

                    Item {
                        width: parent.width
                        height: root.talkless ? 0 : Theme.space.rung.tie
                    }

                    // The foot, one line, the one place that teaches, so the
                    // rows stay clean. On the right, what Return does here,
                    // Shift+Return where it can, and where the arrows step.
                    // How things stand, always, on the left, and the keys on
                    // the right. What the selection has to say (why it's
                    // first when learning put it there, where a held thing
                    // is, where an answer came from) is said at the field's
                    // right end instead, so the glance never gives way to
                    // it: Joel often didn't see the battery or the network.
                    // A region of its own, under a hairline as the head is
                    // over the rows, so no gap among the rows outranks it;
                    // inset to inset, as the head's is.
                    Rectangle {
                        id: footLine
                        x: card.inset
                        width: parent.width - 2 * x
                        height: root.talkless ? 0 : Theme.border
                        color: Theme.edge
                    }

                    Item {
                        id: foot

                        readonly property var choice: root.selected ?? root.asking
                        // An operator's word, for the key that did it; an
                        // ask is the line's to say.
                        readonly property var operatorWord: root.operatorSaid !== null
                            && root.operatorSaidFor === prompt.keysTaken ? root.operatorSaid
                            : null
                        // A parting word stands where Return was, its
                        // mark in the success colour.
                        // A question asked once takes no key of the row's,
                        // saying only the Return that answers it, its key
                        // in text and its verb strong, as an armed row's
                        // is (VKCF3Z's ink ruling, df110a81, keeps the
                        // accent off the foot); nor does an operator
                        // waiting, since no key of the row's does what it
                        // says until it's done: what it will take has
                        // their room (modeWord's pending).
                        readonly property var toldNow: root.parting !== ""
                            ? [[Theme.glyph.done, root.parting, Theme.success]]
                            : operatorWord !== null ? [operatorWord]
                            : prompt.asking !== "" ? [["\u21b5",
                                (Words.field.hints ?? {}).confirm ?? "", Theme.text,
                                Theme.strong]]
                            : root.pendingSaid !== "" ? []
                            : root.commanding !== null ? root.commandKeys()
                            : root.sayingNow ? root.saying : root.keysFor(choice)
                        // As the card last showed them, while it's closed
                        // (root.cardSeen).
                        property var told: []
                        // Whether what it says is loose words (say), its
                        // last at its own width rather than Return's place.
                        readonly property bool looseNow: root.sayingLoose && root.sayingNow
                            && toldNow === root.saying
                        property bool loose: false

                        Binding {
                            target: foot
                            property: "told"
                            value: foot.toldNow
                            when: root.cardSeen
                            restoreMode: Binding.RestoreNone
                        }

                        Binding {
                            target: foot
                            property: "loose"
                            value: foot.looseNow
                            when: root.cardSeen
                            restoreMode: Binding.RestoreNone
                        }

                        Binding {
                            target: foot
                            property: "said"
                            value: foot.saidNow.footer
                            when: root.cardSeen
                            restoreMode: Binding.RestoreNone
                        }
                        Binding {
                            target: foot
                            property: "saidStands"
                            value: foot.saidNow.stands
                            when: root.cardSeen
                            restoreMode: Binding.RestoreNone
                        }
                        Binding {
                            target: foot
                            property: "saidNote"
                            value: foot.saidNow.note
                            when: root.cardSeen
                            restoreMode: Binding.RestoreNone
                        }
                        // As the foot says them: Return last, at the right
                        // end, the rest before it. Return first, in a place
                        // kept for the widest set, left holes after the keys
                        // a row didn't have; at the end, the others come and
                        // go only to its left, as an action bar's main act
                        // does. Its place's room left over stands after its
                        // word, at the frame's side, so the gap before it is
                        // a hint's like every other (VKCF3Z, 2026-11-05:
                        // held room at the far end, never before Return).
                        readonly property var shown: kept.length === 0 ? []
                            : kept.slice(1).concat([kept[0]])
                        // The keys in the room the facts at their least,
                        // what waits and the mode's word leave them, those
                        // furthest from Return giving way first: drawn
                        // whatever their room, they ran over "1 new" and
                        // "2 chosen" in visual over a full list at 2. The
                        // find says no mode word, so its room is the keys'
                        // too, as it is the facts' (room, below): held for
                        // it, the find's Ctrl+] cut the opening's room short,
                        // and the first letter moved the keys.
                        readonly property real keysRoom: width - card.inset
                            - statusLine.factsAt - standing.least - Theme.space.rung.groups
                            - (prompt.mode === "find" ? 0 : modeWord.room)
                        // Fitted once a step out has landed (root.steppingOut):
                        // while it's under way, this reads nothing else, so
                        // nothing it reads changing fits them again. Kept
                        // by its handler, which passes by the step's null:
                        // a Binding's `when` turned after its value did, so
                        // it set kept to null first.
                        readonly property var keptNow: root.steppingOut ? null
                            : root.keysFittedIn(told, foot.loose, keysRoom)
                        property var kept: []
                        onKeptNowChanged: {
                            if (keptNow !== null)
                                kept = keptNow;
                        }
                        Component.onCompleted: kept = keptNow ?? []
                        readonly property real returnPlace: told.length === 0 ? 0
                            : loose ? statusLine.keys.advance(told[0][0], told[0][1])
                            : root.returnPlace(told[0])
                        // Where Return's place starts, which holds still.
                        readonly property real returnAt: width - card.inset - returnPlace
                        // How far in the keys may reach: as far as the
                        // widest of them has needed since the launcher
                        // opened, so the left's room holds still too. The
                        // keys are measured by their advances, as noteKeys
                        // measures them, not by the row's laid-out width,
                        // which lags to its next layout pass: opening from
                        // normal, it still held normal's keys as the facts
                        // were fitted, and the glance opened cut for good.
                        // Only the keys drawn are measured, and the room held
                        // for any never passes theirs, or visual's would run
                        // over "1 new" again.
                        readonly property real keysFrom: width - card.inset
                            - Math.max(Math.min(root.footKeysWidest, keysRoom),
                                root.keysWide(kept, foot.loose))
                        // The room the left has, short of the keys and the
                        // mode's word, which keeps its room in every mode it
                        // speaks in so the facts say the same as it comes and
                        // goes. The find never says one, so its facts take
                        // that room: held there, it sat empty while the facts
                        // gave way to the find's own keys, and a fact may
                        // change its form once as the mode changes (Y2YBTS,
                        // 2026-11-05).
                        readonly property real room: keysFrom - Theme.space.rung.groups
                            - statusLine.factsAt
                            - (prompt.mode === "find" ? 0 : modeWord.room)

                        // As the card last showed it, while it's closed.
                        // Strings, so a pass that says the same signals
                        // nothing: what the report's footer names, what
                        // the cursor row says at its right, and its note.
                        property string said: ""
                        property string saidStands: ""
                        property string saidNote: ""
                        // What the cursor row says beyond its name and its
                        // side: its note, after its name, and how it stands
                        // or where it came from, at its right
                        // (Reading.cursorSays). A row whose drawer says its
                        // note says it once, there, while the drawer is out;
                        // an answer's row says where the answer came from.
                        // The name it was once called by and a held thing's
                        // context are asked for only where nothing before
                        // them is said.
                        readonly property var saidNow: !choice ? Reading.cursorSays({})
                            : Reading.cursorSays({
                                state: choice.state ? choice.state() : undefined,
                                once: () => root.onceCalled(choice),
                                note: choice.note ?? "",
                                noteInDrawer: !!choice.noteInDrawer && drawerCard.out,
                                answer: choice.plain ? root.answer : null,
                                context: () => root.held[0]?.row.context ?? ""
                            })

                        width: parent.width
                        // Its baseline on the rows' rhythm, and the frame's
                        // bottom where the line's text centres under its
                        // hairline (docs/design.md: a frame's bottom is set).
                        height: statusLine.tall

                        // How things stand, the quietest thing here: the
                        // facts the margin's pieces hold that are always
                        // true (the time, the date, the battery, the
                        // network, the volume, the day's AI spend, the
                        // agents), each its glyph and the least that
                        // tells Joel something, as a key hint is its key
                        // and what it does, at the hints' size and step,
                        // all muted but a fact that wants him, which
                        // wears its colour. It's the same whatever's
                        // typed, held or asked, so it's always where he
                        // looks for it. As room runs short, each says its
                        // least, then by collapse rank, lowest first, its
                        // glyph alone, and a glyph never gives way
                        // (launcher/Standing.js). Each keeps the room it
                        // has needed since the launcher opened. Two
                        // facts side by side under one glyph (the day's
                        // AI spend and the agents, both AI's) wear it
                        // once.
                        // What the mode is doing, after the facts, in the
                        // accent, as his Neovim's status line puts its showcmd
                        // after what's already there (modules/neovim/status.lua);
                        // the mark at the foot's start names the mode itself.
                        // It comes and goes without moving anything else.
                        // In normal, a count typed before a move stands in
                        // its place until the move, as Neovim's showcmd
                        // shows it, and a drawer's search after its / or ?
                        // until its Return, as Neovim's command line shows
                        // one, each in the strong ink of what's typed, their
                        // last letters where they're longer than the room.
                        // The command line says its own, in the line's place.
                        // A search counts its match of how many after it, as
                        // his Neovim's search count does, while it's typed
                        // and while the cursor stands on one it found.
                        Text {
                            id: modeWord

                            readonly property var found: drawerCard.found
                            readonly property string ofAll: found === null ? ""
                                : " \u00b7 " + String(Words.field.matched ?? "")
                                    .replace("{at}", found.at).replace("{all}", found.of)
                            readonly property var sought: prompt.standing.seek
                                ?? (prompt.mode === "page" && found !== null
                                    ? drawerCard.lastSought : null)
                            // A pending operator's count is in what it says.
                            readonly property string counted: root.pendingSaid !== ""
                                && !prompt.standing.seek ? ""
                                : prompt.standing.count !== "" && !prompt.standing.seek
                                    ? prompt.standing.count
                                : sought ? `${sought.forward ? "/" : "?"}${sought.pattern}${ofAll}`
                                : ""
                            // A pending operator and what it will take, in
                            // strong as the count is, the row's name
                            // whole in the keys' room as well as its own
                            // (VKCF3Z and Y2YBTS, 2026-11-05: "d \u00b7 close
                            // Notes" read as a whole name where two windows
                            // began so), and given way at a whole word, an
                            // ellipsis after it, only where even that's too
                            // little, as everything cut is.
                            readonly property string pending: root.pendingSaid === "" ? ""
                                : Reading.wholeWords(root.pendingSaid, width,
                                    text => measure.advanceWidth(text))
                            // The mark names the mode, so this says only what
                            // it's doing. A line with no modes, as a secret's,
                            // says nothing, and nor does the command line, which
                            // says its own in the line's place. In normal the
                            // place stood in says how it stands, as the file
                            // picker's "2 gathered"; visual, on the rows or the
                            // drawer's page, how many it's chosen, "3 chosen".
                            readonly property string said: counted !== "" ? counted
                                : pending !== "" ? pending
                                : !prompt.modal || root.commanding !== null ? ""
                                : prompt.mode === "normal" && root.placeSays !== "" ? root.placeSays
                                : root.visual ? Operators.chosenSaid(
                                    root.visualSpan.to - root.visualSpan.from + 1,
                                    Words.field.visual ?? {})
                                : QueryKeys.chosen(prompt.mode)
                                    ? Operators.chosenSaid(drawerCard.chosenCount,
                                        Words.field.visual ?? {})
                                : ""
                            // The widest it says often and its gap, held
                            // whatever shows: visual's count in as many figures
                            // as the place has rows, which hold still while it
                            // chooses, or three while the drawer is out, its
                            // page counting letters too, so a count or an
                            // operator's words never move the facts beside it.
                            // Three figures always held "999 chosen" beside two
                            // rows, and cost visual its y (VKCF3Z, 2026-11-06).
                            // The drawer's out, not what it shows, since it
                            // holds a row's page while it's in. A binding
                            // doesn't see what a call reads, so it reads the
                            // face itself, to be measured again in the theme's
                            // face once that arrives.
                            // Each mode holds only what it says itself:
                            // normal a count typed and what the place says,
                            // the others their count chosen. Normal's held
                            // for visual's "N chosen", which it never says,
                            // and gave its : and - away to it (VKCF3Z,
                            // 2026-11-07: space that ranks nothing). The
                            // facts sit left of it, so they hold still all
                            // the same, and visual brings keys of its own.
                            readonly property real room: {
                                void measure.font;
                                const figures = "9".repeat(root.footFiguresWidest);
                                // What the place says widens it while it says
                                // it, so it's read whole.
                                const widest = prompt.mode !== "normal"
                                    ? measure.advanceWidth(Operators.chosenSaid(figures,
                                        Words.field.visual ?? {}))
                                    : Math.max(measure.advanceWidth(figures),
                                        root.placeSays === "" ? 0
                                            : measure.advanceWidth(root.placeSays));
                                return Theme.space.rung.groups + Math.ceil(widest);
                            }
                            // A group after the facts, since it says the line's
                            // state rather than one more fact, past the room
                            // the facts have held.
                            x: standing.after
                            width: Math.max(0, root.pendingSaid !== ""
                                ? foot.width - card.inset - x
                                : room - Theme.space.rung.groups)
                            anchors.baseline: parent.top
                            anchors.baselineOffset: statusLine.base
                            visible: said !== ""
                            text: said
                            textFormat: Text.PlainText
                            // A mode's word is never cut; a count or an ex
                            // line longer than the room keeps its last letters,
                            // and what the place says its first.
                            elide: counted !== "" ? Text.ElideLeft
                                : said === root.placeSays ? Text.ElideRight : Text.ElideNone
                            // Strong, whatever it says: the accent is only where
                            // the keys go, and NOR's mark keeps it off Normal
                            // (VKCF3Z, 2026-11-13 [df110a81]).
                            color: Theme.strong
                            font: measure.font
                        }

                        // The one status line every card's foot is (StatusLine.qml):
                        // the mode in three capitals first (Joel, 2026-11-05: "the
                        // mode should be 3 letters, in caps, and in a place where
                        // they are more obvious and not lost with other things"),
                        // then the facts and the mode's word, set here from where
                        // it says, then the selected row's keys at the right,
                        // joined by dots, Return last in its place
                        // (footReturnWidest), the rest close by. A line with no
                        // modes, as a secret's, keeps the mark's room with none
                        // shown.
                        StatusLine {
                            id: statusLine

                            anchors.fill: parent
                            // On the rows' rhythm, as #1954 set the foot's.
                            base: root.footBase
                            mark: ModeMarks.mark(prompt.mode, root.commanding !== null)
                            resting: mark === ModeMarks.mark("normal", false)
                            marked: prompt.modal
                            hints: foot.shown
                            widths: foot.shown.map((key, at) => at === foot.shown.length - 1
                                ? foot.returnPlace : 0)
                        }

                        Row {
                            id: standing

                            // Each as it is now, its colour's facts too, so
                            // one held while the card is closed says what
                            // it said rather than reading its piece.
                            readonly property var factsNow: Facts.all
                                .filter(fact => fact.entry.tier !== "when" && fact.piece
                                    && fact.piece.present && fact.piece.value !== "")
                                .map(fact => ({
                                    entry: fact.entry,
                                    sign: fact.piece.sign !== "" ? Theme.glyph[fact.piece.sign] ?? "" : "",
                                    glance: fact.piece.glance ?? "",
                                    least: fact.piece.least ?? "",
                                    wants: !!fact.piece.wants,
                                    role: fact.piece.role ?? "text",
                                    hue: fact.piece.hue ?? ""
                                }))
                                // The network's glyph alone says all is well.
                                .filter(fact => fact.sign !== "" || fact.glance !== "")
                            // As the card last showed them, while it's
                            // closed (root.cardSeen).
                            property var facts: []

                            Binding {
                                target: standing
                                property: "facts"
                                value: standing.factsNow
                                when: root.cardSeen
                                restoreMode: Binding.RestoreNone
                            }

                            // Read no longer than the shortest they've had to
                            // since the launcher opened (root.footStage), so
                            // they change their form once, not back and forth.
                            // The room a fact takes: what it says, or the
                            // most it's said that way since the launcher
                            // opened (root.factsWidest).
                            function place(fact) {
                                return Math.max(measure.advanceWidth(fact.said),
                                    root.factsWidest[`${fact.entry.name}:${fact.way}`] ?? 0);
                            }

                            // What waits behind rows held still, "2 new":
                            // the last fact, beside the mode holding them,
                            // which never gives way, so the rest fit what
                            // it leaves (VKCF3Z, 2026-11-05).
                            readonly property var waiting: root.waitingSaid === "" ? []
                                : [{ entry: { name: "waiting" }, way: "", said: root.waitingSaid }]
                            // Fitted once a step out has landed, as the
                            // keys are (foot.keptNow).
                            readonly property var fitNow: {
                                if (root.steppingOut)
                                    return null;
                                root.footFitted.facts += 1;
                                const wide = facts => facts.reduce((sum, fact) => sum + place(fact), 0)
                                    + Math.max(0, facts.length - 1) * spacing;
                                const left = foot.room - (waiting.length === 0 ? 0
                                    : place(waiting[0]) + spacing);
                                return Standing.fittedFrom(facts, told => wide(told) <= left,
                                    root.footStage);
                            }
                            property var fit: ({ told: [], stage: 0 })
                            onFitNowChanged: {
                                if (fitNow !== null)
                                    fit = fitNow;
                            }
                            readonly property var kept: fit.told.concat(waiting)
                            // The room they take at their least, the glyphs
                            // and the time, with what waits: what the keys
                            // leave them however many a row has.
                            readonly property real least: {
                                const floor = Standing.fittedFrom(facts, () => false, 0).told
                                    .concat(waiting);
                                return floor.reduce((sum, fact) => sum + place(fact), 0)
                                    + Math.max(0, floor.length - 1) * spacing;
                            }

                            // Noted once the binding has settled, since `fit`
                            // reads what this writes.
                            onFitChanged: Qt.callLater(standing.noteStage)

                            function noteStage() {
                                if (root.open && foot.room > 0 && fit.stage > root.footStage)
                                    root.footStage = fit.stage;
                                if (!root.open)
                                    return;
                                const widest = Object.assign({}, root.factsWidest);
                                let grew = false;
                                for (const fact of kept) {
                                    // By its name, which each has and
                                    // none shares: by its label, the time
                                    // and the date, which have none, kept
                                    // one room, and the time kept the
                                    // date's once the date gave way.
                                    const key = `${fact.entry.name}:${fact.way}`;
                                    const now = measure.advanceWidth(fact.said);
                                    if (now > (widest[key] ?? 0)) {
                                        widest[key] = now;
                                        grew = true;
                                    }
                                }
                                if (grew)
                                    root.factsWidest = widest;
                            }
                            // As it's drawn, for a test.
                            readonly property string said: kept.map(fact => fact.said).join("  ")

                            // The room the facts have held, after the last of
                            // them, so the gap between two is always one
                            // item's (docs/design.md, The Ladder: held room at
                            // the far end).
                            readonly property real held: Math.max(width, kept.reduce(
                                (sum, fact) => sum + place(fact), 0)
                                + Math.max(0, kept.length - 1) * spacing)
                            // Where a group after the facts starts, past the
                            // room they've held, as the facts start a group
                            // past the mark (StatusLine.qml's factsAt).
                            readonly property real after: x + held + Theme.space.rung.groups

                            // Where the status line says the facts start, a
                            // group past the mark.
                            x: statusLine.factsAt
                            // On the status line's baseline, as its letters
                            // are, its facts all in the one face.
                            y: statusLine.base - measure.ascent
                            spacing: Theme.space.rung.items

                            // The foot's face: Note, a step under the rows,
                            // its figures tabular.
                            FontMetrics {
                                id: measure
                                font.family: Theme.level.note.family
                                font.pointSize: Theme.level.note.pointSize
                                font.features: { "tnum": 1 }
                            }

                            // A row's name's face, to count the characters
                            // a row has room for.
                            FontMetrics {
                                id: rowFace
                                font.family: Theme.level.name.family
                                font.pointSize: Theme.level.name.pointSize
                                font.weight: Theme.level.name.weight
                            }

                            // How many facts it has drawn, which only grows:
                            // the keys beside them take another room at
                            // nearly every key, so the facts kept are a new
                            // list each time, and a Repeater given one made
                            // each fact's Text again, 68 ms over 25 keys
                            // typed into home (the keys lab's profile,
                            // 2026-11-12). So each Text drawn is kept,
                            // reading its fact by its place, and one past
                            // the facts is hidden, which a Row leaves out.
                            property int made: 0
                            onKeptChanged: made = Math.max(made, kept.length)
                            Component.onCompleted: {
                                fit = fitNow ?? fit;
                                made = Math.max(made, kept.length);
                            }

                            Repeater {
                                model: standing.made

                                Text {
                                    required property int index
                                    visible: index < standing.kept.length
                                    readonly property var modelData: standing.kept[index]
                                        ?? ({ entry: { name: "" }, way: "", said: "" })

                                    // The room it has needed since the launcher
                                    // opened, so one reading shorter moves
                                    // nothing after it; the gap to the next
                                    // counts from that room (VKCF3Z, 2026-11-05).
                                    width: standing.place(modelData)
                                    text: modelData.said
                                    textFormat: Text.PlainText
                                    // Its figures in text, small enough at Note
                                    // to stay quiet; one that wants Joel as the
                                    // margin's mark wears it (Margin.qml).
                                    color: !modelData.wants ? Theme.text
                                        : modelData.role !== "text" ? Theme[modelData.role]
                                        : Theme[modelData.hue]
                                    font: measure.font
                                }
                            }
                        }

                    }
                }
            }
        }

        // Out of the card's right side, top aligned and as tall as it,
        // its lines set on the card's.
        Drawer {
            id: drawerCard
            x: card.reach + (root.drawerOver ? 0 : root.width + root.drawerGap)
            y: card.reach
            width: root.drawerWidth
            tall: root.drawerOver ? root.rowsEnd : card.height
            // Over the card it stands on the card's rows, its sides on the
            // card's, so it meets them square rather than in a notch.
            squareFoot: root.drawerOver
            fieldBase: root.fieldBase
            rowLine: root.rowLine
            rowDrop: root.rowCaps / 2
            out: root.drawerOut && (!root.drawerOver || root.drawerHolds)
            waits: root.drawerOut && root.drawerOver && !root.drawerHolds
            given: root.drawerShows
            // Its frame says the keys are here while they're in it, gone in
            // with Space and the right arrow.
            keys: QueryKeys.paged(prompt.mode)
            onKeysComing: root.intoComing()
            onKeysIn: root.intoTimed()
            // The rest of its run is laid a part a turn from once the frame
            // the keys came in is drawn, not merely at the next turn, which
            // comes before it, and shown whole with its last part; and from
            // once that frame's swap is heard, at the turn after, since laid
            // in the swap's own handler it held the others and the swap's
            // stamp behind it: the drawer lab read its swap some 390 ms
            // after niri presented it (2026-11-19).
            // The going-in it's for, if any, is the one the keys coming made.
            afterFrame: then => {
                const going = root.intoGoing;
                root.afterFrame(() => {
                    root.intoDrawn(going, drawerCard.linesLaid());
                    Qt.callLater(then);
                });
            }
            // The search being typed on the line, washed as it's typed.
            seeking: prompt.standing.seek ? prompt.standing.seek.pattern : ""
            seekingForward: !prompt.standing.seek || prompt.standing.seek.forward
            // Visual in it, by its kind, and y's flash, as long as the rows'.
            choosing: prompt.mode === "pageVisual" ? "letters"
                : prompt.mode === "pageVisualLine" ? "lines" : ""
            flashFor: Options.keyTiming["yank-flash"]
            // Its flash is timed as the rows' is, from the frame that draws it.
            onFlashWaits: yank => root.flashFromItsFrame(() => yank === drawerCard.yanks,
                () => drawerCard.flashStarts())
        }
    }
}
