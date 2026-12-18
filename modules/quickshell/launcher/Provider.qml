// The shape of one kind of thing the launcher finds: windows, applications,
// actions, the session. Each kind is a file starting from this one, listed
// in jitsusama.quickshell.launcher.providers, so leaving one out of the list
// removes it whole, and a machine can add its own beside them:
//
//     Provider {
//         things: [thing({ key: "mine:hello", verb: "say", name: "Say hello",
//                          glyph: "…", hue: "voice", run: () => … })]
//     }
//
// A thing is a row: what learning knows it by (key), what thing it is now
// (is, when that's not its key: `window:<niri id>` for a window, so a pi
// session's window, its Agents row and its quest are one row, the one
// with the highest `rich`), what Return does to it
// (verb), its name and what else finds it (keywords), its glyph and the
// theme's colour for its kind (hue), its chord or what it is (chord, side),
// what Return and Shift+Return run (run, below), whether running it waits
// for the launcher to be gone (later) or happens while it still holds the
// keys (now, for the clipboard), where it is (context), the collection it
// lives in as well, by its provider's name (inside), so a search that
// finds the collection whole lists it only there, and what else can
// be done to it (verbs, a function giving rows of the same shape), nested
// when those rows are things with verbs of their own, a level down. A verb
// that needs a target asks for one (ask) from the rows `targets` gives,
// each with a `note` for the footer, and is named on Return by `verb`.
// One that needs words instead, such as a password, asks for them (ask)
// in the field, dotted when `secret`, and hands them to `given`. A thing
// whose outcome takes a while `stays`, keeping the launcher open, and its
// `state()` tells the footer how it's going.
//
// A provider can answer rather than find: `answer(typed)` gives what's
// typed plainly asks for, { headline, copy, rows, note }, or null. The
// headline is drawn after what's typed and copied by Return, or, for an
// answer that does something, done by its `run` under its `verb`; the rows,
// made with copyRow, carry the detail. One that has to ask the network
// answers at once with what it has, `asking` true while it waits, and says
// `answered` when more arrives, so the launcher asks again; `ask` keeps
// what a URL said for a while. One asked by words rather than a pattern
// lists them as its `questions`, best first, and answers each read
// plainly; the start of one, three letters or more, shows its answer too,
// asked by the first it starts, so a word half remembered still finds it.
//
// Long because it's the one shape every source is written to: split, a
// source's author would read half of what it promises and miss the rest.
import KeyTimes
import Quickshell
import QtQuick
import "../Fuzzy.js" as Fuzzy
import "../ProgramGlyphs.js" as ProgramGlyphs
import "Asking.js" as Asking
import "HeldWindows.js" as HeldWindows
import "Member.js" as Member
import "Numbers.js" as Numbers
import "RowsTold.js" as RowsTold

Scope {
    id: provider

    // Its settings from Nix, as the option gives them.
    property var settings: ({})
    // How its matches rank against the rest's, as a multiple of their score.
    property real weight: 1
    // The launcher, for what a thing needs of it: the lock, opening below.
    property var launcher: null
    // Its own work as the launcher opens or shuts, run and felt as
    // "<its name> opening" or "shutting", its name the key it's served
    // by ("displays opening"), so an opening's longest stall
    // says which source held it (Launcher.qml's feltSpan). Joel's openings
    // into Now spent 30 and 44 ms of their longest stalls in "opening",
    // the turn of the launcher's open, against 14 the fill's own laps
    // named (2026-11-20). What a binding on the launcher's own `open`
    // does in that turn stays the launcher's "opening", as does the work
    // of a source whose own handler doesn't come through here (Warp's);
    // what binds to `launcherOpen`, below, is felt as its source's.
    // Applications, Capture, Displays, Meaning, Networks, Now (its whole
    // opening, its writes included, each part of it felt by a name of its
    // own inside that, as its opens says), Orchestrators, Quests and Traffic come
    // through here; Agents feels its wraps a frame on, through felt,
    // below. Asleep in a kept opening, Now's comes in its wake's slice,
    // or in the turn a notice is told before then, not the open's.
    function feltOpening(work) {
        return provider.felt(provider.launcher?.open ? "opening" : "shutting", work);
    }
    // Whether the launcher is open, as its `open` says, with what a source
    // binds to it timed as that changes, so the work those bindings do
    // (its rows drawn, its daemon watched, its clock run) is felt as
    // "<its name> opening" rather than left in the launcher's. Its handler
    // through feltOpening, above, says that name too, so a stall's list
    // adds the two up as the source's one figure (Now's is those and its
    // parts' names added up). Over a day
    // of Joel's openings "opening" held 1112 ms of 61 longest stalls,
    // about 18 ms each, in bindings on `open` across some sixty sources
    // with nothing saying whose (2026-12-05); a lab's whole turn took
    // 3.8 ms, so only his journal can say. A binding reads this rather
    // than the launcher's `open`; a handler still reads the launcher's,
    // which has changed before any source hears of it. The few that are
    // true with no launcher at all (Spend's listing, Windows' waiting)
    // keep the launcher's own. every-source-follows-the-launchers-open
    // fails a binding that reads the launcher's own, or reads this beside
    // something else, where openHere, below, is what to ask.
    //
    // It's a binding, so it turns where a source's own bindings on the
    // launcher's open did: Qt was seen to tell a change to bindings in the
    // order they were first read as the source was made, and this is first
    // read by the first of the source's that reads it, so it keeps that
    // one's place before or after `wanted`. Written by a handler instead,
    // from a property here, an object of its own or a Connections, it
    // turned after `wanted` in every source that reads `wanted`, and a
    // source's rows were wanted before its `drawn` had turned. The span
    // begins as the binding is worked out, which is why it stamps the
    // time: nothing else runs as the launcher's open reaches a source
    // and before what's bound here. So it must read nothing that changes
    // but the launcher's open and `followsOpen`, below; anything else read
    // would work it out again and move the span's start. It ends in a
    // function connected to its change, which Qt tells after everything
    // bound to it has run, and nothing else may write it. The launcher's
    // own handler runs before any source, as it always did, so through it
    // this still says the old state: read alone that harms nothing, and
    // beside something else that must hold, a binding asks openHere.
    readonly property var launcherTurn: ({ from: 0 })
    readonly property bool launcherOpen: {
        launcherTurn.from = KeyTimes.now();
        return provider.launcher?.open === true && provider.followsOpen;
    }
    // Whether it follows the launcher's open as that turns, which every
    // source does but one waiting its turn to wake as a kept opening fills
    // in (`asleep`, below): that one follows as it wakes, in its slice,
    // so what's bound to `launcherOpen` runs there and is felt there,
    // rather than every source's in the one turn the launcher opened in.
    // That turn began 4 to 58 ms into Joel's openings and held 49 of 82
    // longest stalls on 2026-12-07, 571 ms of them in sources' following,
    // so none of those was usable before it ended. Only the launcher
    // writes it, false before it opens and true just before it wakes the
    // source, so the turn comes before `wanted` does, and never while
    // what's bound here runs. Read only once the launcher's open says
    // open, so written while it's shut it works nothing out.
    property bool followsOpen: true
    function launcherTurned() {
        if (provider.launcher?.spansHeard === true) {
            const what = provider.launcherOpen ? "opening" : "shutting";
            provider.launcher.feltSpan(`${provider.settings.name} ${what}`, launcherTurn.from);
        }
        provider.launcherFollowed();
    }
    // Told once it has followed the launcher's open or its shutting and
    // that span is said, for what a source does of its own as the launcher
    // opens (a read, a look, a file loaded again): done from here, through
    // feltOpening, one waiting its turn to wake does it in its slice, as
    // what's bound to `launcherOpen` is, where done on the launcher's own
    // open it ran in the turn every opening waits on. The launcher's own
    // open stays what a source hears shutting by, since one that never
    // followed an opening must still let go of what that opening set.
    // It's told as it follows the shutting too, so a handler asks
    // `launcherOpen` first, or it does its opening work at a shut.
    signal launcherFollowed
    Component.onCompleted: launcherOpenChanged.connect(provider.launcherTurned)
    // Whether the launcher is open and this source has followed it there,
    // for a binding that needs something else to hold beside it (a step
    // held, a drawer out, a row selected). As the launcher shuts, its own
    // handler and each source made before this one run while
    // `launcherOpen` still says open, and move what such a binding reads
    // beside it: read with `launcherOpen` alone it would say, shutting,
    // what it never said on the launcher's own open, as Agents' landing
    // drawn naming a row Joel never drew, which marks it read. So this
    // says shut as soon as the launcher does, as that binding on the
    // launcher's open did, and open only once the source has followed, so
    // what it then does is still felt as the source's. A function, since
    // a property here would be told in its own place and be as late. It
    // reads `launcherOpen` first, shut or not, so the binding asking is
    // the one that gives that its place, as one reading it alone would,
    // and reads the launcher's own open only once that says open, so a
    // binding shut hears only `launcherOpen`: nothing but its source's
    // following can work it out as the launcher opens. Reading the
    // launcher's open first, its rows were wanted before it turned; and
    // reading that alone, it drew a row the launcher's handler had moved
    // a turn early, in the launcher's own time.
    function openHere() {
        return provider.launcherOpen && provider.launcher?.open === true;
    }
    // Work run and felt as "<its name> <what>", giving what it gives and
    // throwing what it throws. A launcher that feels nothing, as a test's
    // stand-in, just has it run.
    function felt(what, work) {
        const heard = provider.launcher?.spansHeard === true;
        const from = heard ? KeyTimes.now() : 0;
        try {
            return work();
        } finally {
            if (heard)
                provider.launcher.feltSpan(`${provider.settings.name} ${what}`, from);
        }
    }
    // A row's `acts` with Its Cell second in its step, for a row that is
    // one cell's: the door to the page in Agents of the cell at `address`,
    // called `name` until its page says (Doors.qml). `verb` is the verb
    // the row says, given where its first act may not be what Return does,
    // which the launcher then leads the step with itself. As they are
    // where no address is known, and in a launcher that holds no doors.
    function withItsCell(acts, address, name, verb) {
        const doors = (provider.launcher?.sources ?? [])
            .find(one => one.settings?.name === "doors");
        return doors ? doors.withCell(acts, address, name, verb) : acts;
    }
    // Whether what it shows is still being read for the first time, as
    // Machine's daemon's first answer is, so a terminal's `launcher show`
    // asks again for its figures rather than saying the placeholder
    // (Launcher.qml's shownToTerminal). One that reads nothing it waits
    // on leaves it false.
    property bool stillReading: false
    property var things: []
    // The options :set takes from it, by name, as the command line reads
    // them (SetWords.setting): { kind: "switch" | "number" | "choice",
    // takes, least, most, values, fixed, stepsOnly, ends (a switch whose
    // off ends what it holds, so its no form is never run by Return, as
    // Wi-Fi's drops the network), now: () => where it
    // stands or null where it can't be read, choices: () => the values
    // :set wifi= lists, set: (to, change) => "" or what to say }, so
    // :set nowifi turns off what its Wi-Fi Off row does. Each is still
    // found as a row.
    property var setOptions: ({})
    // The desktop's actions its rows stand for, by what they do (Shortcuts'
    // `does`), each row drawing the action's chord, so the action is listed
    // only here rather than twice under two names: the session's Lock is
    // Super+L's "Lock the screen".
    property var draws: []
    signal answered
    // A thing it holds says something new beside it: its key, its name and
    // its acts stand, and `row` is that thing made anew, saying it. The
    // launcher draws it in place of the one a held step lists, and joins
    // nothing (Launcher.qml's sidedBy): a row whose side moves each second,
    // as Machine's Cells says how busy this machine is, had the launcher
    // join all its choices again at each move while its `things` changed
    // for it (Y2YBTS, 652011ac). The thing in `things` is written in place
    // by its source too, since the launcher's index holds that one.
    signal sided(var row)
    // Its search found more after it was asked, as People's does once the
    // people daemon answers, so what's typed is searched again: ranked as
    // a key's search is when `fresh`, come so soon after the key that it
    // was hardly seen, else in place.
    signal foundMore(bool fresh)
    // An answer of its daemon's came and was dropped, its words typed over or typed back from
    // since, so no foundMore says it came: a key the launcher listed without this source's
    // answer waits on it no longer, and says how late it came (Launcher.qml's answerDropped).
    // `came` is false where the daemon went rather than answered: nothing came late, so the
    // launcher takes that as it takes leftUnanswered below, the two differing only in whose
    // ask ended, one let go here and the one awaited there.
    signal answerDropped(bool came)
    // Its daemon went, or wouldn't answer, with the ask for what's typed still awaited, so
    // neither foundMore nor answerDropped says an answer came: a key the launcher holds for
    // this source's answer, or listed without it, waits on it no longer, and nothing is said
    // to have come late (Launcher.qml's leftUnanswered).
    signal leftUnanswered
    // Whether what its place lists while its answer is asked only stands
    // for that answer, as the emoji of Emoji's last one do
    // (EmojiSearch.js's whileAsked). An answer come late then takes their
    // place rather than coming in under them (Launcher.qml's moreFoundNow).
    // Home lists one row of a source's, its best find, so there its search
    // says of each listing whether that only stands (`stands` beside `rows`),
    // and the answer's best takes the place of the one that stood (Awaited.js's
    // stoodTakes).
    property bool standsForItsAnswer: false
    // Whether its search of these letters waits on an answer it asks a
    // daemon for, asked now if it isn't yet, so the launcher holds the
    // key's list for it a moment (Launcher.qml's answersWaitedFor) and
    // all of the key's rows land at once; it says so with foundMore once
    // the answer comes. Asked of every source at home, and inside a
    // place of the place's own; inside a row of its own that finds
    // what's typed, the row is asked (its `awaits`), as Emoji's groups.
    function awaits(letters) {
        return false;
    }
    // Whether an answer to its search of these letters is still on its
    // way, for a terminal's `launcher find`, which asks again while one
    // is rather than tell what stood before it (Launcher.qml's foundFor):
    // a search it awaits, or one through its ReadyRows whose answer is
    // coming (ReadyRows.qml's searchComing), which an ask left unanswered
    // past its bound isn't. One that asks a daemon another way says so
    // itself, as People does.
    function findingStill(letters) {
        return awaits(letters) === true || (searchedThrough?.searchComing() ?? false);
    }
    // The name a find says its answer is coming by, for a source that is
    // no collection and so has no title: the collection its answer adds
    // rows to, as the launcher names it. None, for a collection.
    property string findingFor: ""
    // Lets go of what a search left it holding, as the launcher closing
    // does, for a search no closing follows: a terminal's `launcher find`
    // (Launcher.qml's foundResting). One that searches a daemon through
    // its ReadyRows ends that search, whose rows never went undrawn to end
    // it: Programs, Code, Capture and Tabs took a find's answer with the
    // launcher shut and listed its words from it at the next opening,
    // unasked, a file deleted since among them (a council, 2026-12-09).
    // Nothing else, for one that holds nothing past a closing.
    function searchRests() {
        searchedThrough?.ended();
    }
    // The ReadyRows its search of a daemon goes through, where it searches
    // one, so the launcher's calls say how that search stands.
    property var searchedThrough: null
    // How its search of a daemon stands (ReadyRows.qml's searchState), for
    // the launcher's searching call, or null where it searches none.
    function searchState() {
        return searchedThrough?.searchState() ?? null;
    }
    // A collection's things changed while it might be open, or what its
    // hooks give a program did (programActs, sentBy): Programs holds
    // whether a closed program starts only until a giver says this. A
    // program with keys of its own is never held, so a giver only to
    // such programs needn't say it, as GIMP's newest screenshot doesn't.
    signal changed

    // An answer worked out too late to say, as the maths' is when the
    // machine stalls past its patience, is asked again a moment later, a
    // few times at most for what's typed, rather than left unsaid until
    // the next key (the net's vm-desktop-looks, 2026-11-07: "12*7" lost).
    readonly property int lateTimes: 3
    property string lateFor: ""
    property int lateAsked: 0
    function late(typed) {
        if (typed !== lateFor) {
            lateFor = typed;
            lateAsked = 0;
        }
        if (lateAsked >= lateTimes || askAgain.running)
            return;
        lateAsked += 1;
        askAgain.restart();
    }

    // The shell's maths as an answer asks it for what's typed, a late sum
    // noted so the answer is asked again.
    function heeding(maths, typed) {
        return {
            calculate: expression => {
                const worked = maths.calculate(expression);
                if (worked.late)
                    late(typed);
                return worked;
            }
        };
    }

    Timer {
        id: askAgain

        interval: 100
        onTriggered: provider.answered()
    }

    // Says `changed` only when what its rows show has, for a collection
    // whose rows are made again whenever anything they're made from moves,
    // as the agents' are every few seconds, since each change searches an
    // open list again. What they show is each row's identity, name, what
    // Return does, words at the right and after it, note, glyph and how
    // far in it sits, as one
    // string; and for the row the launcher has stepped into, what it holds,
    // as far down as it's held, since that can change while the row reads
    // the same, as a window's do when it's floated or moved. Only the rows
    // held are asked what they hold, as the launcher would ask them again,
    // so a change makes no row's verbs that nobody's looking at.
    property string lastSaid: ""
    // What its own rows showed then, and which rows were held below them.
    property string lastOwn: ""
    property string lastHeld: ""
    // What moved, as changedTo last said the rows changed, kept only while
    // `changed` is said, so a key's act the launcher times says what was
    // drawn: a turn timed as Return's act said nothing more (2026-11-16).
    property string changedWhy: ""
    // Whether only its rows other than the one held moved, while the
    // launcher holds a step below one of them, kept only while `changed`
    // is said: then the launcher shows the step's rows and none of the
    // others, so the change is no key's act on screen. A session's work
    // turning just after Return into For You moved another of Now's rows,
    // and was timed as Return's act (seen on niri, 16 November: "its own
    // rows"). A held row that isn't among the rows is never unseen, since
    // what the launcher draws for it can't be read here, as Windows'
    // agents' fold isn't among its things.
    property bool changedUnseen: false
    // Whether its rows are held back while the launcher is shut, heard
    // only once a pace, so each change soon after its place opens is it
    // catching up with what went on meanwhile: the place still being
    // made, said as it stands, not a change under the owner's eyes
    // (Steady.js's making, which says how far that reaches).
    property bool catchesUp: false
    // Whether a step into it lists the parts its vocabulary names after
    // its own rows. One whose rows are all it lists, as Agents' are the
    // eight the agents daemon serves, says false, and its parts are found
    // by typing in it, as they are from home.
    property bool partsListed: true
    // What the held row and what it holds said last, and each row's own
    // line then by its key, so a step compares the held row's own line
    // with what it read before the step, its crumb drawn from it.
    property string lastHeldRow: ""
    property var lastOwnBy: ({})

    // Since the launcher stepped in or out, what it holds below this
    // provider's rows is what it made as it stepped, not what was said
    // last, so that's what the rows are compared with there: said last
    // with nothing held, the first change after Return into For You read
    // For You's rows as new, and the launcher drew them again as Return's
    // act, 73 of 81 times (Joel's journal, 2026-11-15).
    function changedTo(rows) {
        const keys = heldKeys();
        const held = keys.join("\u241f");
        // Each row said once, so no held row is asked its verbs twice.
        const each = saysEach(rows, keys, true);
        const ownEach = keys.length === 0 ? each : saysEach(rows, [], true);
        const now = each.join("\u241e");
        const own = ownEach.join("\u241e");
        const stepped = held !== lastHeld;
        const shown = stepped ? saysEach(rows, keys, true, heldRows()) : [];
        const same = !stepped ? now === lastSaid
            : own === lastOwn && now === shown.join("\u241e");
        const which = own !== lastOwn ? "its own rows" : "the rows it holds";
        const why = stepped ? `${which} as it stepped` : which;
        // The row held and what it holds, the one of its own rows drawn.
        const at = keys.length > 0 ? rows.findIndex(row => row.key === keys[0]) : -1;
        const heldRow = at < 0 ? null : each[at];
        const unseen = heldRow !== null && (stepped
            ? heldRow === shown[at] && ownEach[at] === lastOwnBy[keys[0]]
            : heldRow === lastHeldRow);
        // The first row by each key, as `at` finds it, and no key read as
        // one of an object's own names.
        const ownBy = Object.create(null);
        rows.forEach((row, index) => {
            const key = row.key ?? "";
            if (!(key in ownBy))
                ownBy[key] = ownEach[index];
        });
        lastSaid = now;
        lastOwn = own;
        lastHeld = held;
        lastHeldRow = heldRow ?? "";
        lastOwnBy = ownBy;
        if (!same) {
            changedWhy = why;
            changedUnseen = unseen;
            changed();
            changedWhy = "";
            changedUnseen = false;
        }
    }

    // The keys of the rows held below its collection in the launcher, in
    // order, or none while it's closed or holds none of this provider's;
    // and, held as the first step, the thing it leads by with those below
    // it (stepsBelow).
    function heldKeys() {
        return keysBelow(launcher && launcher.open ? launcher.held ?? [] : []);
    }

    // The same for a binding to ask. heldKeys reads the launcher's own
    // open, so a binding on it is told in the launcher's turn as it opens,
    // with no source named; this one hears the opening as its source
    // follows, and says none as soon as the launcher shuts (openHere).
    function heldKeysHere() {
        return keysBelow(openHere() ? launcher.held ?? [] : []);
    }

    // The keys of the steps held below this provider's own among these.
    function keysBelow(steps) {
        return stepsBelow(steps).map(step => step.row.key ?? "");
    }

    // The key of a thing of its own that is asked what it holds while the
    // launcher holds it as its first step, found by its name from home,
    // as a row held below its collection is. The launcher holds such a
    // row saying no source for it (Launcher.qml's fromTop), so no step
    // held is this provider's own and, with none named here, the steps
    // held are no keys of its: changedTo then compares only its own rows,
    // and what the thing holds moves unsaid. Now names For You, whose
    // one home it is (Now.qml); none otherwise.
    property string leadsBy: ""

    // The steps among these held below this provider's own rows: those
    // after its collection's, or, with none of them its collection's, all
    // of them where the first is the thing it leads by.
    function stepsBelow(steps) {
        const from = steps.findIndex(step => step.row.from === provider);
        if (from >= 0)
            return steps.slice(from + 1);
        const first = steps.length > 0 ? steps[0].row : null;
        const leads = leadsBy !== "" && first !== null && !first.from && !first.category
            && first.key === leadsBy;
        return leads ? steps : [];
    }

    // The rows the launcher shows in each step held below this provider's,
    // in order, those that left since aside, as heldKeys names the steps.
    function heldRows() {
        const steps = launcher && launcher.open ? launcher.held ?? [] : [];
        return stepsBelow(steps).map(step => (step.rows ?? []).filter(row => !row.went));
    }

    // What rows show, as `changedTo` compares them; the first row keyed as
    // the next held step says what it holds too: a thing's verbs, or, below
    // a row that isn't nested, a verb's targets, as the launcher steps in.
    // A side that runs on by itself (`counts`, Launcher.qml) is said by the
    // widest it reads until it grows a figure, since the launcher draws it
    // afresh, so only its growing changes what the rows say.
    // Given `shown`, the rows each held step shows, those are what each
    // holds rather than what it would be asked for now.
    function says(rows, held, things, shown) {
        return saysEach(rows, held, things, shown).join("\u241e");
    }

    // What each row shows, as `says` joins them.
    function saysEach(rows, held, things, shown) {
        let open = held.length > 0;
        return rows.map(row => {
            const own = RowsTold.own(row);
            if (!open || row.key !== held[0])
                return own;
            open = false;
            const asked = things ? row.verbs : row.targets;
            const inside = shown ? shown[0] ?? []
                : typeof asked === "function" ? asked() ?? [] : [];
            const within = says(inside, held.slice(1), !!row.nested, shown?.slice(1));
            return `${own}\u241d${within}\u241c`;
        });
    }

    // A row of its own, by its key, drawn as `row` from now until it makes
    // it so, as an act asking a daemon has it (launcher/Becoming.js); null
    // for a row that goes. If it never comes, the foot names the row as
    // `name` and what was asked by the verb `act` names in words.json's
    // field.becoming.did. An act whose outcome can't be foretold, or that's
    // slower than a daemon, says so in `how`: { done, within } (Becoming.js).
    function becomes(key, row, name, act, how) {
        becomesAll([{ key: key, row: row }], name, act, how);
    }

    // Several rows at once, each { key, row }, as one act changes them all:
    // the desk light's Brightness, the level chosen in its step, and how to
    // put it out.
    function becomesAll(holds, name, act, how) {
        launcher?.becomesAll(provider, holds, Object.assign({ name: name, act: act }, how ?? {}));
    }

    // How a row of its own reads now, by its key, wherever it's shown, or
    // null where it makes none; undefined where it can't say, which leaves
    // the launcher to look for it among what it shows (Launcher.qml's
    // nowRow). An answer's parts are said only by the answer, so the desk
    // light says its own.
    function rowNow(key) {
        return undefined;
    }

    // What an act asked of its row `key` wasn't done, said in its own words,
    // lowercase; "" when it was, which says nothing. A row drawn becoming is
    // taken back, named as becomes named it; one no act drew is said in the
    // foot by `asked`, { name, act }: the row's name, and the verb whose
    // words.json field.becoming.did says what wasn't done. A source gives
    // them, rather than the launcher finding its row by the key, since an
    // act's own word is on no row and the row may be gone or never shown:
    // End on a timer the daemon no longer keeps, or a typed timer's start.
    function refused(key, why, asked) {
        if (why !== "")
            launcher?.becameNot(key, why, asked);
    }

    function answer(typed) {
        return null;
    }

    // How its row says it stands at its right, at home and wherever else
    // it's found, as Agents says how its sessions stand together, or null
    // to say how many it holds (PlaceRow.js).
    function homeSays() {
        return null;
    }
    // The same as items, each `{ said, keep }`, as Choice.qml gives a side
    // way by them, or none to say it as it is.
    function homeItems() {
        return [];
    }
    // Whether homeSays says something, so home reads none of its rows: a
    // property rather than asking it, since what it says may cost a walk
    // of everything it holds. Such a source names what it holds without
    // making its rows, by a memberNames of its own given nothing.
    property bool saysAtHome: false
    // The names it leads deeper into, by rows it walks through from home
    // (Launcher.qml's leadingTo, a function `leadsTo(name)` of its own),
    // said once, so asking whether it leads to a name reads none of its
    // rows: asked through leadsTo, the chords' places read Now's notices
    // whole each time they changed as the launcher opened, about 10 of its
    // 100 ms over twelve of the keys lab's openings (2026-11-20).
    property var leadsInto: []
    // Whether, saying what it holds at home, it still reads rows home shows
    // of its own, and so waits its turn to wake as a kept opening fills in
    // (Wanted.js's wakesInTurn).
    property bool readsHome: false

    // Whether it waits its turn to wake as a kept opening fills in, a few
    // sources a frame (Launcher.qml's wakeNext). Its own, so waking it
    // makes no other source's wanted again.
    property bool asleep: false
    // Whether its home rows are made with the launcher shut, a source a
    // turn as the shell starts (Launcher.qml's warmNext).
    property bool warming: false

    // Whether its rows are wanted now: walked from outside, searched, held,
    // named at home, or an act of theirs waiting to be agreed (Launcher.qml's
    // wants). A source whose rows cost much builds them only then, so a
    // change nobody sees builds none, and builds them once as they're
    // wanted again (Joel, 2026-11-08: "weird lag can happen"). One with no
    // launcher to ask, as a check's, always is.
    readonly property bool wanted: typeof launcher?.wants !== "function"
        || launcher.wants(provider)
    // Wanted in an open launcher whose open it hasn't followed yet, its
    // rows are made as a shut source makes them, which the launcher's
    // order keeps from happening (followsOpen, above): said if it does.
    onWantedChanged: {
        if (wanted && !followsOpen && launcher?.open === true)
            console.warn(`launcher: ${settings.name}'s rows were wanted before it followed`
                + " the launcher's open");
    }
    // Whether its rows, asked now while it isn't wanted, are laid out as
    // they stand, as Agents' are while its own rows are read, rather than
    // kept from when it was last wanted, as whileWanted keeps them and
    // Windows keeps its own until it's wanted. Only then is what it says
    // changed as a step into it is held what the step just read, asked
    // before the step is held (Wanted.js's heldAnew); a source that keeps
    // them says the rows it made at last, which the step must show.
    property bool readsAfreshUnwanted: false

    // Rows a binding makes, by name: made by `make` while wanted, and while not, what it made
    // last, so it reads `wanted` alone and a change nobody sees wakes nothing. One that has made
    // nothing makes it once regardless, for what reads it shut (Sound's spots). Shut on Joel's
    // shell, Sound, Spend and Now made 426 rows in four minutes (YQZGPC, 2026-11-10). Kept in a
    // plain object, so keeping notifies nothing. Each `make` is kept too, for `standing`.
    readonly property var madeLast: ({})
    readonly property var makers: ({})
    function whileWanted(name, make) {
        provider.makers[name] = make;
        if (provider.wanted || !(name in provider.madeLast))
            provider.madeLast[name] = make();
        return provider.madeLast[name];
    }

    // Rows made by `make` while the launcher is open or they're wanted, and otherwise the rows
    // made last, or none before any were made. Open is wider than wanted, since a program's
    // Recent and Programs' counts read a source's rows from Applications' steps (Documents.qml's
    // recentOf), which no walk of its own asks for. Said once here, so each source that needs
    // it keeps to one rule (Y9XISP, 2026-11-16).
    readonly property bool openOrWanted: provider.launcherOpen || provider.wanted
    readonly property var madeWhileOpen: ({ rows: [] })
    function rowsWhileOpenOrWanted(make) {
        if (!provider.openOrWanted)
            return provider.madeWhileOpen.rows;
        provider.madeWhileOpen.rows = make();
        return provider.madeWhileOpen.rows;
    }

    // What whileWanted's `name` makes as it stands while the launcher looks through its rows
    // shut (looksThrough), and otherwise `bound`, the property it made: the first made may have
    // come before what they're made of was heard. Made here, not by its binding, since a
    // binding told to make them again as the launcher looks through them, as a source's change
    // can ask (Launcher.qml's onScreen), was told while it was still telling of its last: Sound
    // warned "Binding loop detected for property all" in a gate under load (2026-11-11).
    readonly property var lookingThrough: ({ now: false })
    function standing(name, bound) {
        if (!provider.lookingThrough.now || provider.wanted || !(name in provider.makers))
            return bound;
        provider.madeLast[name] = provider.makers[name]();
        return provider.madeLast[name];
    }

    // A row kept from the making before while what it's made from says the
    // same, `from` being all of that as text, or else made anew by `make`.
    // A keeper whose `from` is values rather than text passes `same`, how
    // two of them are told alike, such as PiSource.js's alike.
    // So a change remakes only the rows it changed, as Quests keeps its
    // own, rather than every row at every change. A keeper is a plain
    // object, `{ rows: {}, next: null }` (keeper()), held by a property
    // that's never reassigned, so writing into it notifies nothing and a
    // binding that keeps its rows there can't loop. Between keepingBegun
    // and keptOnly, each row asked for is kept in `next` too, and
    // keptOnly lets the rest go.
    function keeper() {
        return { rows: {}, next: null };
    }
    function keptOr(keeping, key, from, make, same) {
        const before = keeping.rows[key];
        const alike = before && (same ? same(before.from, from) : before.from === from);
        const kept = alike ? before : { from: from, row: make() };
        (keeping.next ?? keeping.rows)[key] = kept;
        return kept.row;
    }
    // keptOr for a row made from several things at once, `parts`, kept
    // while each is the same as it was, a row by its identity and a text
    // by what it says, so nothing has to be joined into one text to be
    // compared.
    function keptAlike(keeping, key, parts, make) {
        const before = keeping.rows[key];
        const same = before !== undefined && before.from.length === parts.length
            && parts.every((part, at) => part === before.from[at]);
        const kept = same ? before : { from: parts, row: make() };
        (keeping.next ?? keeping.rows)[key] = kept;
        return kept.row;
    }
    function keepingBegun(keeping) {
        keeping.next = {};
    }
    function keptOnly(keeping) {
        if (keeping.next === null)
            return;
        keeping.rows = keeping.next;
        keeping.next = null;
    }

    // The names its row says after its own: each thing it holds, but for
    // one folded into it, as Agents' Start New Work does something there
    // rather than being one of what it holds. Given what it holds where
    // its row has read it already, so a row reads it once; one that
    // saysAtHome is asked with nothing, and names them from elsewhere.
    function memberNames(held = everything()) {
        return held.filter(one => one.folded !== true).map(one => one.name);
    }

    // The one row a source ends every search at the top with, after
    // everything found, as Search Slack for what's typed is (VKCF3Z,
    // d7c0f933), or null. Asked each time the list is put together, so it
    // reads only what the source already holds.
    function last(typed) {
        return null;
    }

    property var questions: []

    // What's typed, read as answers read it.
    function plainly(typed) {
        return Fuzzy.plainly(typed);
    }

    // Which of its questions what's typed asks, read plainly, or its
    // plural ("fans" asks "fan"), or "", so an answer asked by words
    // answers exactly the words its start is found by.
    function asks(typed) {
        const text = Fuzzy.plainly(typed);
        return questions.find(question => question === text || `${question}s` === text) ?? "";
    }

    // Things worth typing to try it, as its data: the field no longer
    // suggests them at home, since the commands category lists each typed
    // command with its form (Words.qml's commands).
    property var examples: []

    // A provider with too many things to mix into the main search, such as
    // emoji, is a collection: { noun, title, glyph, ask }, its title naming it
    // on the home screen, `words` the others a person might type for it, by
    // which and by its title and noun a search goes straight to it whole,
    // `empty` saying what it says with nothing in it,
    // and searched false if it adds no row to a search, only opened by its
    // chord or from home. Its members stay out of the main list, though its
    // `things` don't. In the main search the launcher asks `gather(typed)`
    // for its matches, best first, with how scattered the best is as
    // Fuzzy.js grades a match, { rows, grade }, and shows the best as one row
    // with a count of the rest, below the main search's matches as tidy and
    // above any looser; the right arrow steps into all of them, with what
    // was typed kept, and `search(typed)` narrows them there. `everything()`
    // gives them all once nothing is typed.
    property var collection: null
    // What the head says in its ask's place while Joel stands in the
    // collection, as On the Selection's head is the text selected: ""
    // leaves its ask.
    property string heading: ""

    function search(typed) {
        return { rows: [], grade: 0 };
    }

    // What a search has to look through: every word typed has to start a
    // word of a row, so typing on only ever finds fewer, and while what's
    // typed goes on from the last search of the same rows, only the rows
    // that one matched are looked at again, as Emoji's are. Rows made
    // anew, as a new notice makes them, are looked at too: when a change
    // makes the list anew but keeps some of its rows, as Runs keeps every
    // finished run's while one at work is made again each update, a kept
    // row the letters before didn't match still can't match while what a
    // search reads of it (`searchRead`) is what they judged. One reworded in
    // place since is looked at again, so a program the launcher's
    // withSynonyms gives more words to as it joins it is found by them at
    // once, and a row a provider later rewords in place can't go missing
    // while typing goes on. Without the kept rows' verdicts, every update
    // the node sent while a run was at work had the next letter search the
    // whole day again (2026-11-26). A search says what it matched, at any
    // grade, with `matchedIn`.
    property var lastMatched: ({ from: null, words: "", rows: [], read: [] })

    function poolFor(rows, typed) {
        const words = Fuzzy.words(typed).join(" ");
        const last = lastMatched;
        if (last.from === null || last.words === "" || !words.startsWith(last.words))
            return rows;
        const matched = byWhat(last.rows);
        // Typed on over the same list, as a key mostly is, a row's place
        // in it is its place in the last, so the whole list is never
        // looked up by key and nothing is made for a row.
        if (last.from === rows)
            return rows.filter((row, at) => among(matched, last.rows, row)
                || !readsAsAt(last.read, at, row));
        const judged = byWhat(last.from);
        return rows.filter(row => among(matched, last.rows, row)
            || !judgedAsItReads(judged, last, row));
    }

    // What a search reads of a row, by part: its name and its other
    // words, each made once and never changed in place but by being given
    // anew, as withSynonyms gives `keywords` (Member.js, Runs' `also`).
    // Read part by part, so recording and comparing them makes no array
    // a row.
    readonly property int searchReadParts: 3
    function searchRead(row, part) {
        if (part === 0)
            return row.prepared;
        return (part === 1 ? row.keywords : row.also) ?? null;
    }

    // Whether the last search read of the row at `at` what it reads now.
    function readsAsAt(read, at, row) {
        for (let part = 0; part < searchReadParts; part += 1) {
            if (read[at * searchReadParts + part] !== searchRead(row, part))
                return false;
        }
        return true;
    }

    // Where in `rows` each row is, by what it is, so asking whether a row
    // is among them looks at its namesakes alone: never a Set, which Qt's
    // engine searches key by key for an object (RowsKept.js), every row
    // against every other. Rows sharing a key, or with none, share one
    // bucket: `among` still asks for the very row, so none is lost or let
    // in, but many of them would bring back every row against every other.
    // Each provider calling poolFor keys its rows apart (Runs by its run,
    // Copies by the history's copy, Applications by its program).
    function byWhat(rows) {
        const by = Object.create(null);
        for (let at = 0; at < rows.length; at += 1) {
            const what = rows[at].key ?? "";
            if (by[what] === undefined)
                by[what] = [];
            by[what].push(at);
        }
        return by;
    }

    function among(by, rows, row) {
        return (by[row.key ?? ""] ?? []).some(at => rows[at] === row);
    }

    // Whether the last search judged this very row, reading of it what it
    // reads now.
    function judgedAsItReads(by, last, row) {
        const at = (by[row.key ?? ""] ?? []).find(one => last.from[one] === row);
        return at !== undefined && readsAsAt(last.read, at, row);
    }

    // What the search read of each of `rows`, part by part, in one list.
    function matchedIn(rows, typed, matched) {
        const read = [];
        for (const row of rows ?? []) {
            for (let part = 0; part < searchReadParts; part += 1)
                read.push(searchRead(row, part));
        }
        lastMatched = { from: rows, words: Fuzzy.words(typed).join(" "), rows: matched, read };
    }

    // Its row in the main search: its matches, unless it answered what's
    // typed, since its answer above them already lists them. At home the
    // launcher lists one of them, the best or the one picked before for
    // what's typed (`learned`, its picks by row key, given only there), so a
    // place whose rows cost their making may make that one alone, saying how
    // many `more` it found, the `keys` of them all, each the key its row is
    // made with, and how to list them all (`whole`), as Agents does.
    function gather(typed, learned) {
        return answer(typed) ? { rows: [], grade: 0 } : search(typed, learned);
    }

    function everything() {
        return [];
    }

    // The rows its search looks through, whose texts the launcher makes
    // ready while it's closed: everything, unless it searches more than it
    // lists, as Sound does. Each is as it stands, not as first
    // made: Sound's, first made before the sound server said any device, were none, so the
    // first search after a restart made every device's text (2026-11-11).
    function looksThrough() {
        return asItStands(everything);
    }
    // What `make` gives with whileWanted's rows made as they stand, as
    // looksThrough's are, even shut: only those it reads through `standing`,
    // so a maker that reads another's rows reads them through it too (Now's
    // `all`). The launcher lists a place it opens from what was kept this
    // way (Launcher.qml's intoKept).
    function asItStands(make) {
        const was = lookingThrough.now;
        lookingThrough.now = true;
        try {
            return make();
        } finally {
            lookingThrough.now = was;
        }
    }

    // Makes ready the texts of one of those rows that its search reads, each
    // made as it's first read: its name, and its other words for one that
    // has them.
    function readyTexts(row) {
        return [row.prepared, row.also];
    }

    // What a collection's row says at its right where it says nothing of
    // how it stands: how many it holds, grouped by thousands, of what its
    // row has read where it's given.
    function counted(held = everything()) {
        return countedAs(held.length);
    }

    // A count as the collection says one, grouped by thousands, with what
    // it counts where its name doesn't say it (VKCF3Z, 2026-11-08: "78
    // keys"), as Numbers.js's counted says it.
    function countedAs(size) {
        return Numbers.counted(size, collection);
    }

    // What a collection's row says below it while it's picked, as the
    // queue says how much room the machine has: nothing, for most.
    function noted() {
        return "";
    }

    // A collection was stepped into, so all of it has been seen.
    function opened() {
    }

    // The key that opens a collection, pressed while the launcher shows,
    // `inside` it or showing anything else. One that answers true has done
    // what the key means there; false steps into it, as the key does with
    // the launcher closed. Capture's takes the screen as it is.
    function pressedOver(inside) {
        return false;
    }

    // What one of its rows is, in a word, said beside the field while one
    // is selected so a completion says what sort of thing it is: "window",
    // "program", "emoji". An answer's rows are called answers wherever they
    // come from, so a provider that only answers leaves it empty.
    property string what: ""

    // What its answers are, in a word ("sum", "ask"), by which an opening
    // counts one Return picked, since an answer's key is empty (Trials.js's
    // answerCounted). One that leaves it empty is counted by what its
    // answer is about, as Machine's are.
    property string answerKind: ""

    // How many rows this source has made since the shell started, so the
    // launcher can say which made what as it opened (Launcher.qml's
    // madeSince), and the records it looked at. Plain counts in an object,
    // so making a row notifies nothing.
    // What it made last, by key, and whether the launcher was shut or its
    // catalogue walked then, is kept too (`lately`), so a check that
    // counts too many says which rows they were and when. The launcher
    // writes shut and walked here as they change, since a row made in a
    // binding that read its open or cataloguing would be made again by
    // every opening. Agents counts the sessions it looks through to find
    // each landing's (`sought`), for the check that a landing read finds
    // them once rather than once a landing. The rows made as a telling of
    // its daemon's was taken, by whoever reads its rows as they change, are
    // counted apart (`told`, ReadyRows.qml's took), so a check of what a
    // key makes can leave out what a daemon's own clock did: Agents' top
    // says the machine's footprint, which moves with nothing changed.
    readonly property var tally: ({
        rows: 0, looked: 0, sought: 0, told: 0, lately: [], shut: true, walked: false
    })
    readonly property int tallyKept: 16
    function tallied(fields) {
        tally.rows += 1;
        // A collection makes thousands of rows as it opens, so a row made
        // open and unwalked is kept by its key alone, building no string.
        const key = fields?.key ?? fields?.name ?? "";
        const shut = tally.shut;
        const walked = tally.walked;
        tally.lately.push(shut || walked
            ? `${key}${shut ? " shut" : ""}${walked ? " walked" : ""}` : key);
        if (tally.lately.length > tallyKept)
            tally.lately.shift();
    }

    // A collection's row: a thing whose name is made ready to match only
    // when it's first drawn, since a collection has thousands. Member.js
    // says why its getter comes first, even for a row made from a row.
    function member(fields) {
        tallied(fields);
        return Member.made({
            what: provider.what,
            chord: [],
            side: "",
            count: "",
            context: "",
            note: "",
            below: null,
            verbs: null,
            plain: false,
            later: false,
            now: false,
            keywords: null,
            weight: provider.weight
        }, fields, Fuzzy.kept);
    }

    // A row made again with each of `getters` read as it's asked for, in
    // place of the field it has. Never turn a field a row has into a getter
    // with Object.defineProperty: Qt 6.12 keeps the slot of a getter's
    // setter once for every shape grown from the one it was first turned
    // in, so the next such turn writes over another field, or past the
    // row's end, which crashed the shell on 2026-11-11. Its other fields'
    // getters are copied unread.
    function gotten(row, getters) {
        const fields = Object.getOwnPropertyDescriptors(row);
        for (const name of Object.keys(getters))
            fields[name] = { enumerable: true, configurable: true, get: getters[name] };
        return Object.defineProperties({}, fields);
    }

    // A file's text as it is now. A FileView blocks only on its first load:
    // after that, a reload or a new path loads in the background and text()
    // still says what the last load read, unless the load is waited for.
    function read(file) {
        file.reload();
        file.waitForJob();
        return file.text();
    }

    // What a JSON file another program writes says, or nothing at all when
    // it's missing, half written or not JSON, so a reader asks only for the
    // fields it needs and finds them or doesn't.
    function parsed(text) {
        try {
            return JSON.parse(text) ?? {};
        } catch (error) {
            return {};
        }
    }

    // A row whose Return copies `copy`, or its name, set while the launcher
    // holds the keys, which a Wayland program needs to set the clipboard.
    // A row with an empty `copy` says something and copies nothing.
    // It's a figure, saying a value, so it wears no glyph unless it does
    // more (verbs) or says it's an act to copy (figure false), as a theme to
    // paste is (Choice.qml).
    // A row that only shows a value copies it (Joel, 2026-10-26: every row
    // has a Return act, and one that only shows a value copies it): what
    // it says to copy, or else its value as it reads when Return comes,
    // so a live figure copies what it shows. One still being read copies
    // nothing yet, and nor does one whose side says how things stand
    // rather than a value (`copiesNothing`, as a reader not answering):
    // pasted, those words would be no use anywhere, so Return only closes.
    function copyRow(fields) {
        const valueOf = side => typeof side === "string" && side !== "\u2026" ? side : "";
        const textOf = from => fields.copiesNothing === true ? ""
            : (from.copy ?? from.name) === "" ? valueOf(from.side)
            : from.copy ?? from.name;
        const row = thing(Object.assign({
            verb: textOf(fields) === "" ? "close" : "copy",
            hue: "voice",
            figure: true,
            plain: true,
            now: true,
            // What it copies as it says it then, for y to join with other
            // rows' copies.
            copies: () => textOf({ copy: fields.copy, name: fields.name, side: row.side }),
            run: () => {
                const text = textOf({ copy: fields.copy, name: fields.name, side: row.side });
                if (text !== "")
                    Quickshell.clipboardText = text;
            }
        }, fields));
        return row;
    }

    // What y takes from a row that copies `text`, as copyRow would: plain
    // fields rather than a row made searchable, since y over hundreds asks
    // every row (Launcher.qml's actionsOf), and each of a row's verbs made
    // searchable costs about 5 microseconds.
    function copyOperand(key, text) {
        return {
            key: key,
            verb: "copy",
            copies: text,
            run: () => {
                if (text !== "")
                    Quickshell.clipboardText = text;
            }
        };
    }

    // A figure holding more, as a CPU's Cores or the weather's Rain: it says
    // a value, wears its glyph dimmed (Choice.qml's "more"), and Return
    // and the right arrow both step into what `inside` gives, made then,
    // its copy a row in there after what can be done (Launcher.qml's
    // copiesOnly; Joel, 2026-10-28: Return steps in where the right arrow
    // would open, and "the copy at the top of most screens is confusing"). A setting, as a display's Scale (`offers`), or one with no
    // value yet steps in on Return as well, choosing being a setting's act.
    // The launcher asks a row for its verbs at the top and for its targets
    // a step in (enter), so it gives the same rows as both, or a part such
    // as Rain, a step inside the weather, would open nothing.
    function holderRow(fields, inside) {
        const row = copyRow(Object.assign({ copy: "", hue: "machine", note: "" }, fields));
        if (!row.offers && row.verb === "copy")
            return Object.assign(row, { verbs: inside, targets: inside });
        return entering(row, inside);
    }

    // A thing holding more, as a Bluetooth device or a camera, whose side
    // says how it stands rather than a figure: Return steps in, as the
    // right arrow does, to what `inside` gives.
    function thingRow(fields, inside) {
        return entering(copyRow(Object.assign({ copy: "", hue: "machine", note: "" }, fields)),
            inside);
    }

    // A row made to step in on Return to what `inside` gives.
    function entering(row, inside) {
        return Object.assign(row, {
            verb: "more",
            stays: true,
            now: false,
            verbs: inside,
            targets: inside,
            run: () => provider.launcher?.enter(row)
        });
    }

    // A part's name as the vocabulary says it within `scope`, as
    // displays:depth is "Colour depth", or the fact's own name capitalised
    // for one it doesn't know yet, so a new fact still reads as a name. It
    // asks the launcher's vocabulary, since this file mustn't import qs
    // (Launcher.qml's vocabulary says why).
    function partNamed(scope, id) {
        const key = `${scope}:${id.toLowerCase().split(" ").join("-")}`;
        const named = provider.launcher?.vocabulary?.name(key) ?? key;
        return named !== key ? named : id.charAt(0).toUpperCase() + id.slice(1);
    }

    // What a daemon says of one of the provider's things, as a list of
    // { name, value }, each a part named first and saying its value, its
    // Return copying the value: the ids in `first` lead, as they're what's
    // asked most, and the rest keep the daemon's order. One place makes
    // them, so every provider's facts read the same way round.
    function factParts(scope, thing, facts, first) {
        const leading = first ?? [];
        const said = (facts ?? []).map(fact => ({ id: fact.name.toLowerCase(), value: fact.value }));
        return said.filter(fact => leading.includes(fact.id))
            .concat(said.filter(fact => !leading.includes(fact.id)))
            .map(fact => copyRow({
                key: `fact:${scope}:${thing}:${fact.id}`,
                name: partNamed(scope, fact.id),
                side: fact.value,
                copy: fact.value
            }));
    }

    // What each URL said, and when: { pending, value, failed, at }.
    property var asked: ({})

    // What a URL said as JSON, asking it again once `fresh` milliseconds
    // have passed, and only then: the value it last gave, if any, comes
    // back at once, and `answered` says when one saying something new has
    // arrived (Asking.js's heard). One
    // that hasn't answered in `patience` milliseconds has failed, and a
    // failure is asked again after ten seconds.
    function ask(url, fresh) {
        const now = Date.now();
        const kept = asked[url];
        if (Asking.stands(kept, now, fresh, 10000))
            return kept;
        const entry = Asking.askedAgain(kept, now);
        asked[url] = entry;
        const request = new XMLHttpRequest();
        request.onreadystatechange = () => {
            // A late answer, once it was given up on, changes nothing.
            if (request.readyState !== XMLHttpRequest.DONE || !entry.pending)
                return;
            delete provider.requests[url];
            if (Asking.heard(entry, { status: request.status, text: request.responseText },
                Date.now()))
                provider.answered();
        };
        requests[url] = request;
        request.open("GET", url);
        request.send();
        if (!deadline.running) {
            deadline.interval = patience;
            deadline.start();
        }
        return entry;
    }

    readonly property int patience: 5000
    // What's still being asked, by URL, to give up on.
    property var requests: ({})

    // Gives up on what's taken its patience, as failed, and waits for the
    // next one still being asked, so it runs only while something is.
    function giveUp() {
        const now = Date.now();
        let soonest = null;
        let gaveUp = false;
        for (const url of Object.keys(asked)) {
            const entry = asked[url];
            const left = Asking.overdueIn(entry, now, patience);
            if (left === 0) {
                if (Asking.gaveUp(entry, now))
                    gaveUp = true;
                requests[url]?.abort();
                delete requests[url];
            } else if (left !== null && (soonest === null || left < soonest)) {
                soonest = left;
            }
        }
        if (soonest !== null) {
            deadline.interval = soonest;
            deadline.start();
        }
        if (gaveUp)
            provider.answered();
    }

    Timer {
        id: deadline
        onTriggered: {
            provider.giveUp();
        }
    }

    // The acts this provider gives programs (programActs) that are found
    // from the top as well, each { program, key }: the program's desktop
    // entry id and the act's key, as Meet's Join by Code is. Programs makes
    // a row of each as this changes, never on a key, so it's changed only
    // as an act comes or goes, as Copy a New Meeting's Link does with
    // Meet's scope; acts that change all the time, as Slack's Unread
    // does, aren't listed (Applications.qml).
    property var foundActs: []

    // The acts foundActs names, as rows, for a program. Programs asks it
    // inside a binding, so it may read only what the rows say and write
    // nothing; by default it's every act the program is given
    // (programActs), and a provider whose programActs asks or makes more,
    // as Neovim's asks open-now and makes each open file's row, gives the
    // listed ones alone.
    function foundActsOf(program) {
        return typeof provider.programActs === "function" ? provider.programActs(program) : [];
    }

    // The programs this provider gives acts to (programActs) whose desktop
    // entries hide themselves, as Tuple's does, having no window to open:
    // Programs lists them all the same, each stepping in on Return rather
    // than starting (Applications.qml).
    property var hiddenPrograms: []

    // An application's own glyph, by its desktop entry's id or a window's
    // app id, from the one table its notices read too (ProgramGlyphs.js),
    // with a machine's own from `settings.glyphs`; anything it doesn't know
    // wears the theme's program mark, through the launcher, since this file
    // mustn't import qs.
    function programGlyph(id) {
        const marks = provider.launcher?.marks ?? {};
        const found = ProgramGlyphs.glyph(id, settings.glyphs, marks);
        return found === "" ? marks.program ?? "" : found;
    }

    // A window's title without its program's name trailing it
    // (HeldWindows.js), for every kind that names a window.
    function tidy(title, program) {
        return HeldWindows.tidy(title, program);
    }

    // Where a window is, as its row says it: its workspace when that isn't
    // the one in front (here), and when other windows read the same (alike,
    // how many do), its column and how far down it, the top one only its
    // column, so no two rows read alike. The Windows collection and a
    // program's own list say it the same way.
    function placeOf(window, workspace, here, alike) {
        const tile = window.layout?.pos_in_scrolling_layout ?? [];
        const column = tile[0];
        const elsewhere = workspace && !(here && workspace.id === here.id);
        const down = tile[1] > 1 ? `, ${Numbers.ordinal(tile[1])} down` : "";
        return [elsewhere ? `workspace ${workspace.idx}` : "",
            alike > 1 && column ? `${Numbers.ordinal(column)} column${down}` : ""]
            .filter(part => part !== "").join(", ");
    }

    // What a desktop entry runs, spelled out for niri to spawn: in kitty
    // when the entry asks for a terminal, and from its own directory when it
    // names one.
    function command(entry) {
        const program = entry.runInTerminal ? ["kitty"].concat(entry.command) : entry.command;
        if (entry.workingDirectory === "")
            return program;
        return ["sh", "-c", "cd -- \"$0\" && exec \"$@\"", entry.workingDirectory].concat(program);
    }

    // A row with what's left unsaid filled in, its name and keywords
    // prepared for matching once rather than on every key.
    function thing(fields) {
        tallied(fields);
        const made = Object.assign({
            // An act done to a thing (its key `verb:`) isn't of the
            // thing's kind: Return does what its name says, so the foot
            // says "go to" for Go To, not a thing's "open".
            what: String(fields.key ?? "").startsWith("verb:") ? "" : provider.what,
            chord: [],
            side: "",
            count: "",
            context: "",
            note: "",
            below: null,
            verbs: null,
            plain: false,
            later: false,
            now: false
        }, fields);
        made.weight = provider.weight;
        made.prepared = Fuzzy.prepare(made.name);
        // Its keywords beside its name, so a search can say some words of
        // each: "wifi radio" finds Wi-Fi off, "radio" being a keyword.
        // A word of its name joined by a hyphen is found closed up too, as
        // it's typed: "wifi" finds Wi-Fi.
        const closed = Fuzzy.words(made.name).filter(word => word.includes("-"))
            .map(word => word.replace(/-/g, ""));
        made.keywords = fields.keywords || closed.length > 0
            ? Fuzzy.prepare([made.name].concat(closed, fields.keywords ? [fields.keywords] : [])
                .join(" "))
            : null;
        return made;
    }
}
