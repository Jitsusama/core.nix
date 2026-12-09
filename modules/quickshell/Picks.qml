// What was picked for what was typed, so the launcher learns: whatever you
// pick for "sl" becomes what "sl" means, with no alias to set up. It is
// LaunchBar's way, and Firefox's address bar's, rather than counting how
// often a thing is opened whatever was typed.
//
// Each pick is kept against the query it answered, as a count that halves
// every halfLife days, so habits that change are followed and old ones
// fade, beside every pick, which never does. It lives in a small file in
// the shell's state folder, written when a pick is made, and nothing else
// is spawned or stored.
//
// The latch (launcher/Rank.js), the one thing each string lands on, is
// worked out from every pick each time it's asked, so a mistake latched
// before heals by the same rule. Only the row each was left on is kept,
// in a file of its own, so a near thing stays put until another leads by
// two.
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher/Fading.js" as Fading
import "launcher/Rank.js" as Rank

Scope {
    id: root

    // Whether it learns at all; off, nothing is kept or leaned on.
    property bool learns: true
    // Days until a pick counts half as much.
    property real halfLife: 14
    // How many queries to remember; the least recently used go first.
    property int remember: 500

    // query -> { key -> { n: the fading count when last picked, c: every
    // pick, t: when, in milliseconds } }, in a table with no prototype
    // (Rank.js's byTyped), as `latches` is: a query is what was typed, which
    // can name a member every object has.
    property var picks: Rank.byTyped({})

    readonly property real day: 24 * 60 * 60 * 1000

    function fade(entry, now) {
        return Fading.fade(entry, now, halfLife * day);
    }

    // A query as it is kept: in lower case, its spaces collapsed.
    function key(typed) {
        return typed.trim().toLowerCase().replace(/\s+/g, " ");
    }

    // How strongly each thing answers what's typed, by what was picked
    // before: fully for picks made for exactly this, and half for picks
    // made for something this starts, since you'd typed more to mean it.
    // Each answer is { weight, times }, times being how often it was picked
    // for exactly this.
    function weights(typed) {
        const query = key(typed);
        const now = Date.now();
        const out = {};
        if (!learns || query === "")
            return out;
        for (const asked in picks) {
            const exact = asked === query;
            if (!exact && !asked.startsWith(query))
                continue;
            const answers = picks[asked];
            for (const thing in answers) {
                const found = out[thing] ?? (out[thing] = { weight: 0, times: 0 });
                found.weight += fade(answers[thing], now) * (exact ? 1 : 0.5);
                if (exact)
                    found.times += answers[thing].c;
            }
        }
        return out;
    }

    // How often each thing's been picked at all, whatever for, never
    // fading, so what it orders stays put: key -> picks.
    function counts() {
        const out = {};
        if (!learns)
            return out;
        for (const asked in picks) {
            // A pick inside a step was of the step's own row too, which is
            // counted for what opened it, so home's likely picks stay those
            // it lists.
            if (Rank.isStepped(asked))
                continue;
            const answers = picks[asked];
            for (const thing in answers)
                out[thing] = (out[thing] ?? 0) + answers[thing].c;
        }
        return out;
    }

    // How much each thing's been picked lately, whatever for, each pick
    // fading as weights() has it: key -> picks.
    function lately() {
        return learns ? Fading.lately(picks, Date.now(), halfLife * day) : {};
    }

    // query -> the row its latch was left on, as Rank.js's relatch keeps it.
    property var latches: Rank.byTyped({})

    // The thing latched for what's typed, or "". `there(key)` says who can
    // count (Rank.js's foundNow and maybeThere), and `whole` the keys of
    // rows named what's typed.
    function latched(typed, there, whole) {
        return learns ? Rank.latched(picks, typed, {
            there: there,
            whole: whole,
            held: Rank.heldAt(latches, typed)
        }) : "";
    }

    // Remember that this thing was picked for what was typed, and forget
    // the picks of rows no longer in `known` (key -> the fewest letters it's
    // learned at, for every row there now), as Rank.js's forget says, unless
    // picked within a half-life, since some rows, such as a call's, come and
    // go.
    function picked(typed, thing, known) {
        const query = key(typed);
        if (!learns || query === "" || !thing)
            return;
        const now = Date.now();
        Fading.pickedFor(picks, query, thing, { now: now, halfLife: halfLife * day });
        const there = known ? Rank.standing(known) : Rank.maybeThere({});
        if (known)
            picks = Rank.forget(picks, known, now, halfLife * day);

        // Forget the queries least recently answered once there are too many.
        const queries = Object.keys(picks);
        if (queries.length > remember) {
            const latest = asked => Math.max(...Object.values(picks[asked]).map(e => e.t));
            queries.sort((a, b) => latest(a) - latest(b));
            for (const asked of queries.slice(0, queries.length - remember))
                delete picks[asked];
        }
        if (!unloaded.includes(file))
            file.setText(JSON.stringify(picks));
        latches = Rank.relatch(latches, picks, query, there);
        if (!unloaded.includes(latching))
            latching.setText(JSON.stringify(latches));
    }

    FileView {
        id: file
        path: Quickshell.statePath("launcher-picks.json")
        blockLoading: true
        printErrors: false
        onLoadFailed: error => root.loadFailed(file, "picks", error)
    }

    FileView {
        id: latching
        path: Quickshell.statePath("launcher-latches.json")
        blockLoading: true
        printErrors: false
        onLoadFailed: error => root.loadFailed(latching, "latches", error)
    }

    // What a file held that wasn't read whole, kept beside it, each written
    // only then.
    FileView {
        id: fileAside
        path: Quickshell.statePath("launcher-picks.json.unread")
        preload: false
        printErrors: false
    }

    FileView {
        id: latchingAside
        path: Quickshell.statePath("launcher-latches.json.unread")
        preload: false
        printErrors: false
    }

    // The files that are there and couldn't be loaded, which are told with
    // where they are and never written: read as a first start, as one that
    // isn't there is, the first pick wrote one query over all the file
    // held, with nothing in the journal (a council, 2026-12-09).
    property var unloaded: []
    function loadFailed(view, what, error) {
        if (error === FileViewError.FileNotFound)
            return;
        unloaded = unloaded.concat([view]);
        console.warn(`launcher: the ${what} at ${view.path} couldn't be loaded, so they start `
            + `afresh and the file is left as it is: ${FileViewError.toString(error)}`);
    }

    // One file's table, read as Fading.js's readTyped has it, where cases
    // hold the table it makes, what it leaves out and its starting afresh;
    // what holds that these two reads are made of these two files is
    // tests/picks-kept.qml, through Quickshell. `rows` says which rows the
    // file keeps. A file not read whole is told with where it is, and what
    // it held is kept beside it first, since the next pick writes the file:
    // a slip of the hand in it cost every learnt query, with one line that
    // named no file (the same council). How many rows were left out is
    // said, never the rows, which are what was typed.
    function readFrom(view, aside, rows) {
        const text = view.text();
        const told = why => {
            aside.setText(text);
            console.warn(`launcher: ${why}; what ${view.path} held is kept as ${aside.path}`);
        };
        return Fading.readTyped(text, {
            keeps: rows.keeps,
            unread: error => told(`the ${rows.what} couldn't be read, so they start afresh: `
                + `${error}`),
            dropped: queries => told(`${queries.length} of the ${rows.what}' queries held `
                + "no row that can be read, and are left out")
        });
    }

    Component.onCompleted: {
        picks = readFrom(file, fileAside, { what: "picks", keeps: Fading.isPicked });
        // None at first: what's latched is worked out from the picks.
        latches = readFrom(latching, latchingAside,
            { what: "latches", keeps: Fading.isLatch });
    }
}
