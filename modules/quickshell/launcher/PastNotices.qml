// The session's notifications, a collection: everything that arrived,
// newest first, as the notices daemon serves their rows ready
// (modules/notices, row.rs; ReadyRows.qml), and found by it (search.rs),
// so nothing is sorted, merged, matched or worded here (Joel, 2026-11-10:
// "the daemons need to be the data layer, and they need to serve the
// launcher"). It's no place of its
// own: For You holds the unread under Desktop and the read in History,
// each the daemon's place of that name, and "notices" asked from outside
// leads there (Now.qml's leadsTo); here, a search with a match adds one
// row, whose Return shows all it found (VKCF3Z, 2026-11-09). Return on one
// still open does what its sender does when it's chosen, as clicking it
// does, asked of the daemon with a token while the launcher holds the
// keys, which lets the sender bring its window forward; on one closed, it
// goes to the program that sent it, its window if it has one open, or
// steps into its drawer when nothing sent it that can be gone to. What
// else can be done is a command on the : line, as on its card, each an
// act the daemon serves: its own actions while it's still open, its
// links, marking it read or unread, letting it go and copying what it
// said. Each says whether it's unread beside its age, and acting on one
// reads it.
import qs
import Quickshell
import QtQuick
import KeyTimes
import "../Fuzzy.js" as Fuzzy
import "ActsSaid.js" as ActsSaid
import "Awaited.js" as Awaited
import "Notice.js" as Notice

Provider {
    id: provider

    what: "notice"

    // Named Notifications, Joel's word, as the vocabulary says (Words.qml),
    // and never found by it, since it's no place of its own.
    collection: Words.collection("notices", { placed: false })

    readonly property string socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/notices.sock`

    // Every notice, the unread saying so, for search, Notifications and a
    // program's own row (Applications.qml). The daemon serves a page of it, the unread, the live and the newest read
    // (row.rs's paged), with beside it how many it has rows for; the rest
    // are asked for by those that list them (every).
    ReadyRows {
        id: mixed

        socket: provider.socket
        place: "notices"
        beside: ["summary"]
        paced: provider.launcher
        maker: provider
        make: (row, key) => provider.made(mixed, row, key)
        drawn: provider.launcherOpen
    }
    // Now's Desktop, the unread and those read while Joel looks, each
    // read one saying so. Watched only while the launcher is open, since
    // the daemon keeps one read here only while it's watched, so it goes
    // to History once the launcher closes.
    ReadyRows {
        id: desktop

        socket: provider.socket
        place: "notices-desktop"
        live: provider.launcherOpen
        paced: provider.launcher
        maker: provider
        make: (row, key) => provider.made(desktop, row, key)
        drawn: provider.launcherOpen
    }
    // For You's History, the read, each saying how and when it was done
    // with, "read here 14:02", newest done first, a page at a time as the
    // mixed place is, with beside it how many it keeps of each source, so
    // History counts and orders them as the daemon says rather than
    // working it out from every notice (2RCBOJ, 2026-11-13).
    ReadyRows {
        id: past

        socket: provider.socket
        place: "notices-history"
        beside: ["summary"]
        paced: provider.launcher
        maker: provider
        make: (row, key) => provider.made(past, row, key)
        drawn: provider.launcherOpen
    }
    Connections {
        target: past
        function onHeard() {
            provider.changed();
        }
        function onActed(key, one) {
            provider.forwarding(past, key, one);
        }
    }
    Connections {
        target: mixed
        function onHeard() {
            provider.changed();
        }
        function onActed(key, one) {
            provider.forwarding(mixed, key, one);
        }
    }
    Connections {
        target: desktop
        function onHeard() {
            provider.changed();
        }
        function onActed(key, one) {
            provider.forwarding(desktop, key, one);
        }
    }

    // An act done with a token, as Return opening one still open, brings its sender forward
    // where it didn't come by itself, since Slack and Chrome ask niri for a token of their own,
    // which niri refuses, and would open behind the launcher's window (Notices.qml). The
    // daemon has no hand on niri's windows, so the shell does it beside the ask.
    function forwarding(ready, key, one) {
        const app = ready.served(key)?.held?.app ?? "";
        if (one.token === true && one.ask?.ask === "invoke" && app !== "")
            Notices.bringForward(app);
    }

    // A served row as the launcher holds a notice's, the place's `ready`.
    // Its note is the line of its body that holds what was typed (VKCF3Z,
    // 2026-11-08), as each search says it (lined), and its sender's name
    // says once, in its drawer's eyebrow, while the drawer is out, so the
    // cursor row's side is its age alone (VKCF3Z, 2026-11-09).
    function made(ready, row, key) {
        const held = row.held ?? {};
        const said = String(held.said ?? "");
        const cut = said.indexOf("\n");
        const one = ready.thing(row, key, {
            notice: held.id,
            count: typeof row.note === "string" ? row.note : "",
            // Its note gives way by whole words, never an ellipsis (Choice.qml).
            countWords: true,
            // Its body, which its note is a line of as each search says it.
            wrote: cut < 0 ? "" : said.slice(cut + 1),
            // Stepped into, the head says its title alone, its words being
            // the drawer's (VKCF3Z, 2026-11-08).
            title: row.name ?? "",
            note: held.app ?? "",
            noteInDrawer: true,
            // Who sent it, which ends a paragraph of rows (Launcher.qml's
            // runOf), so dip takes away what one sender sent.
            sender: held.app ?? "",
            at: held.at ?? 0,
            unread: held.read !== true,
            // The word the foot weighs one row of each shape by.
            keysAlike: Notice.alike(row, held, ready === past),
            operands: () => provider.operands(ready, row, key, held)
        });
        if (one === null)
            return null;
        // History's says when it was done with and which source it's
        // History's for, as the daemon holds them, and is muted and For
        // You's as the daemon serves it (row.rs), so Now lists it as is.
        if (ready === past)
            Object.assign(one, { doneAt: held.readAt ?? held.at ?? 0,
                pastSource: held.source ?? "", forYou: row.forYou ?? null });
        // With nothing to open or go to, the daemon serves its details
        // first, which a launcher with no drawer to step into can't show,
        // so Return steps in among its acts, as the right arrow does,
        // rather than doing the next act: copying is never first (Joel,
        // 2026-10-28: "having the separate copy option at the top is very
        // confusing"), nor is marking it read. Its command is then no
        // act's, so Return from the find steps in rather than landing, as
        // one that would mark it read does (Launcher.lands).
        if ((row.acts ?? [])[0]?.step === "drawer"
            && typeof provider.launcher?.intoDrawer !== "function") {
            Object.assign(one, { verb: "more", now: false, later: false, stays: true,
                targets: one.verbs, wordsId: undefined,
                run: () => provider.launcher?.enter(one) });
        }
        // Where Ctrl+] goes from it, as Vim follows a tag: its sender's own
        // row, among Programs (Applications.qml), or nowhere for a sender
        // no program is, as the daemon found its entry.
        one.follows = typeof held.entry === "string" && held.entry !== ""
            ? `program:${held.entry}` : "";
        return one;
    }

    // What d and y take of a notice: done with it while it's live, and
    // copying what it said, as plain fields rather than rows made
    // searchable, since d or y over a history of hundreds asks every row
    // (Launcher.qml's actionsOf).
    function operands(ready, row, key, held) {
        const acts = row.acts ?? [];
        const copying = acts.find(one => one.key === "verb:notice:copy") ?? null;
        const copy = copying === null ? [] : [{
            key: "verb:notice:copy",
            verb: Words.verb("verb:notice:copy"),
            copies: copying.copy,
            run: () => ready.act(key, copying)
        }];
        const forgetting = acts.find(one => one.key === "verb:notice:forget") ?? null;
        if (forgetting === null || parting.some(one => one.id === held.id))
            return copy;
        // d reads it, at its sender where it offers Read, as the daemon's
        // Mark It Read does then, and only forgets it where not, so it
        // says which.
        const marking = held.read === true ? null
            : acts.find(one => one.key === "verb:notice:read") ?? null;
        const read = marking?.ask?.ask === "invoke"
            ? { ends: Words.field.operators?.read ?? "" } : {};
        return [Object.assign({ key: "verb:notice:forget" }, Words.ending("verb:notice:forget"),
            read, done(held, forgetting, marking))].concat(copy);
    }

    // d's done: read at once, at its sender too where it offers Read, and
    // let go as the launcher closes, a dismissed notice being gone for good, so u brings
    // it back until then, its read state staying, as the spec's notices do.
    // Each is asked through the place every notice is in, which stays
    // watched as the launcher closes, where Desktop's is let go.
    function done(held, forgetting, marking) {
        const key = `row:${mixed.place}:${held.id}`;
        return {
            run: () => {
                if (marking !== null)
                    mixed.act(key, marking);
                provider.parting = provider.parting.concat([
                    { id: held.id, key: key, act: forgetting }]);
            },
            undo: () => {
                provider.parting = provider.parting.filter(one => one.id !== held.id);
            }
        };
    }

    // The notices d is done with, each with how it's let go, as the
    // launcher closes.
    property var parting: []

    Connections {
        target: provider.launcher

        function onOpenChanged() {
            if (provider.launcher.open)
                return;
            // A sender's Read closes a notice it doesn't keep, so only one
            // still open, still offering to be let go, is let go.
            for (const one of provider.parting) {
                if ((provider.servedRow(one.key)?.acts ?? []).some(act => act.key === one.act.key))
                    mixed.act(one.key, one.act);
            }
            provider.parting = [];
            provider.pastPageLetGo();
        }

        // Shut again before its first frame was drawn, as a second press
        // of the chord does, `open` never changed, so what came while it
        // opened goes here.
        function onOpeningChanged() {
            if (provider.launcherShut())
                provider.pastPageLetGo();
        }
    }

    // The rows past the page go, kept only while they're listed, and
    // Desktop's copies with them, so a copy outlives its row by no more
    // than an opening. Keeping them past the shut was tried and bought
    // nothing: the next opening's step into Desktop took as long in the
    // lab over 668 unread, the launcher laying only the rows it shows
    // (2026-12-06).
    function pastPageLetGo() {
        desktopKept.copies = Object.create(null);
        for (const state of [whole, pastWhole]) {
            state.kept = null;
            state.of = null;
            state.rows = [];
        }
    }

    // Those a program sent, newest first, as the daemon orders them, so a
    // program's own row (Applications.qml) holds them and Return on one
    // does what it does here. `sent` says whether a sender's name is the
    // program.
    function sentBy(sent) {
        return lined(every().filter(row => sent(row.sender)), []);
    }

    // A notice's row as last served, by the place or past its page by an
    // answer still kept: null for one no longer served.
    function servedRow(key) {
        return mixed.served(key) ?? whole.kept?.rows[key]
            ?? answers.kept.map(one => one.rows[key]).find(row => !!row) ?? null;
    }

    // Every notice's row, those past the page too, in the daemon's order:
    // the page alone while the daemon has nothing past it, and until it's
    // answered the `rows` it's asked for once it's needed, as
    // Notifications and a program's own row list them, and History's own
    // as History lists them (pastRows). It's asked again only once the
    // notices changed past what the answer can list, a notice new to it or
    // one it didn't bring that the page no longer serves, rather than at every change, each answer being about
    // 1.3 MB of Joel's. Those past the page are made once and let go as
    // the launcher closes: held while it's closed, all 1,000 of Joel's
    // cost the shell about 8 MB of its live heap in the lab, of 45
    // (2026-11-12).
    readonly property string summaryKey: "summary:notices"
    readonly property var whole: ({ ready: mixed, summary: "summary:notices",
        ask: { ask: "rows" }, kept: null, asking: false, of: null, at: -1, rows: [] })
    // History's, asked of its own place, in its order.
    readonly property var pastWhole: ({ ready: past, summary: "summary:notices-history",
        ask: { ask: "rows", place: "notices-history" },
        kept: null, asking: false, of: null, at: -1, rows: [] })
    function every() {
        return paged(whole, all());
    }

    // How many notices each sender sent, and how many of those are unread,
    // by its name, for a program's own row (Applications.qml), as the
    // notices daemon counts them beside its rows, those past the page too
    // (row.rs's senders), so counting asks for no rows past the page and
    // makes none: counted from the rows, all 1,000 of Joel's were made
    // for two fields each, 97 ms of Google Calendar's acts (2026-11-14).
    // One object until the daemon says it changed, so a count kept by it
    // holds.
    readonly property var noSenders: Object.create(null)
    function sentCounts() {
        return mixed.held[summaryKey]?.summary?.senders ?? noSenders;
    }

    // A paged place's every row, `state` its whole or History's, `page`
    // the rows its watch serves.
    function paged(state, page) {
        const ready = state.ready;
        const count = ready.held[state.summary]?.summary?.count ?? page.length;
        if (count <= page.length)
            return page;
        const kept = state.kept;
        if (kept === null) {
            wholeAsked(state);
            return page;
        }
        if (state.of !== kept || state.at !== ready.placings) {
            const rows = kept.keys.map(key => foundRow(kept, key, ready));
            state.rows = rows.filter(row => row !== null);
            state.of = kept;
            state.at = ready.placings;
            behind(state, page, state.rows.length < rows.length);
        }
        return state.rows;
    }

    // Asks again for every row of a paged place once what's kept falls
    // behind: a row it listed is `missing`, or the page serves a notice it
    // doesn't list.
    function behind(state, page, missing) {
        const kept = state.kept;
        if (!kept.listed)
            kept.listed = new Set(kept.keys);
        const listed = row => kept.listed.has(`row:${state.ready.place}:${row.notice}`);
        if (missing || !page.every(listed))
            wholeAsked(state);
    }

    // Asks the daemon for every row of a paged place, unless it's being
    // asked, or the launcher's shut, since an answer come while it's shut
    // is let go (wholeAnswered). History's rows are made ahead while it's
    // shut at each change the to-do daemon or the notices tell, so each
    // asked for its 1.7 MB past the page and threw it away, about once a
    // minute on Joel's shell: notices sent it 125 MB of the 206 MB it read
    // in 69 minutes (the census, 2026-11-18). Made shut, History holds its
    // page alone, as it did when each answer was let go.
    function wholeAsked(state) {
        const link = state.ready.link;
        if (state.asking || !link || link.wire === null || launcherShut())
            return;
        state.asking = true;
        link.find(state.ask, answer => provider.wholeAnswered(state, answer));
    }

    // Whether the launcher's shut, so nothing it's asked for would be
    // shown. One drawing its first frame isn't, though `open` follows only
    // once that's drawn: what it asks then, and what comes then, is kept.
    function launcherShut() {
        const launcher = provider.launcher;
        return launcher?.open === false && launcher?.opening !== true;
    }

    // Every row answered is kept, and what lists them told, so a list
    // shown from the page alone fills in; one come once the launcher
    // closed is let go at once.
    function wholeAnswered(state, answer) {
        state.asking = false;
        if (!Array.isArray(answer?.keys) || launcherShut())
            return;
        // A row past the page that reads as it did is kept as made, so a
        // notice read, which History asks again for, remakes none of the
        // rest it already held.
        const rows = answer.rows ?? {};
        const was = state.kept;
        const made = {};
        for (const key of Object.keys(rows)) {
            if (was !== null && key in was.made
                && JSON.stringify(was.rows[key]) === JSON.stringify(rows[key]))
                made[key] = was.made[key];
        }
        state.kept = { keys: answer.keys, rows: rows, made: made, listed: null };
        provider.changed();
    }

    // History's rows of `sources` (Lately.js's pastSources), every one, as
    // the daemon serves them ready: newest done with first, muted, each
    // saying whose For You it's in, and its note its body's first line, so
    // each is listed as it's made, once, rather than copied (row.rs). Each
    // list is kept while the page it's taken from is the same, so stepping
    // into History again hands back the rows it held: lining every one
    // anew at each step made all 594 to 679 of Joel's new each time, 81 to
    // 152 ms to the frame (2026-11-13).
    readonly property var pastPage: ({ at: -1, rows: [] })
    readonly property var pastLists: ({ page: null, lists: ({}) })
    function pastRows(sources) {
        if (pastPage.at !== past.placings) {
            pastPage.rows = past.rows();
            pastPage.at = past.placings;
        }
        const page = paged(pastWhole, pastPage.rows);
        const kept = pastLists;
        if (kept.page !== page) {
            kept.page = page;
            kept.lists = {};
        }
        const asked = sources.join(" ");
        if (asked in kept.lists)
            return kept.lists[asked];
        const wanted = new Set(sources);
        const rows = page.filter(row => wanted.has(row.pastSource));
        kept.lists[asked] = rows;
        return rows;
    }

    // How many History keeps, as the daemon counts them, by source; told
    // again each time its rows move.
    readonly property var pastSummary: past.placings >= 0
        ? past.held["summary:notices-history"]?.summary ?? null : null

    // Every notice's row, one list until the daemon's places move, since
    // the daemon's rows() gives a new list each time, for the program's
    // own row, For You and everything a collection holds.
    readonly property var everyRow: ({ at: -1, rows: [] })
    function all() {
        if (everyRow.at !== mixed.placings) {
            everyRow.rows = mixed.rows();
            everyRow.at = mixed.placings;
            // A search's copies of rows the daemon no longer serves go.
            const copies = Object.create(null);
            for (const row of everyRow.rows) {
                if (searched.copies[row.key]?.row === row)
                    copies[row.key] = searched.copies[row.key];
            }
            searched.copies = copies;
        }
        return everyRow.rows;
    }

    // The notices of `ids`, as Now's Desktop (Now.qml) holds the
    // unread: each read one says so, as one read while Joel looks stays
    // where it was (VKCF3Z, 2026-11-09), as the daemon words it.
    // Desktop's are in the order of `ids`, each its own place's row once
    // that's told of it, and until then, while unread, the one every
    // notice has: Desktop is watched again only as the launcher opens, so
    // one come while it was closed would be missing from the step into
    // it, then put at its end once told, rather than where it belongs. A
    // read one is Desktop's only once it's been watched, so it's told.
    // Whether Desktop holds the notice of `id` as its own watch told it,
    // rather than desktopRows taking it from every notice while that watch
    // hasn't told it yet, as it waits on a frame drawn.
    function desktopHolds(id) {
        return `row:${desktop.place}:${id}` in desktop.held;
    }

    // Each is its one copy while its row is the same (Notice.js's
    // linedOnce), so Desktop listed again, as it is at each step into it
    // and each time a notice moves, holds the rows it held.
    readonly property var desktopKept: ({ copies: Object.create(null) })
    function desktopRows(ids) {
        const rows = ids.map(id => desktop.rowAt(`row:${desktop.place}:${id}`)
            ?? [mixed.rowAt(`row:${mixed.place}:${id}`)].find(row => row?.unread === true));
        return Notice.linedOnce(desktopKept.copies, rows.filter(row => !!row), provider.holds,
            !launcherShut());
    }

    // Whether a text holds a word typed, as the daemon's search finds it,
    // for the line of a notice's body its note is: worked out here only
    // for the rows read, a screen's twenty, a stopgap until the daemon's
    // answer says each found notice's line.
    function holds(text, word) {
        return Fuzzy.match(Fuzzy.prepare(text), [word], false).score >= 0;
    }

    // Each row's note, the line of its body that holds the words typed,
    // or its first line with none. Not `noted`, which is Provider's own,
    // what a collection's row says below it. Each is a copy, its note
    // worked out once it's read (Notice.js's lined).
    function lined(rows, words) {
        return Notice.lined(rows, words, provider.holds);
    }

    // What a search lists: each row's one copy (Notice.js's lining), its
    // note for the words typed last, kept by its key while its row is the
    // same, so a key copies only rows it hasn't seen. Its copies sit in an
    // object with no prototype, never a Map, which Qt's engine looks a key
    // up in by walking them all (RowsKept.js).
    readonly property var searched: ({ words: [], copies: Object.create(null) })
    function listed(rows, words) {
        searched.words = words;
        const copies = searched.copies;
        return rows.map(row => {
            const kept = copies[row.key];
            if (kept?.row === row)
                return kept.copy;
            const copy = Notice.lining(row, searched, provider.holds);
            copies[row.key] = { row: row, copy: copy };
            return copy;
        });
    }

    // The daemon finds the notices what's typed holds, by their titles,
    // which name them and show where, else by anything else they said,
    // closest first and newest first among equals (modules/notices'
    // search.rs), and nothing is matched here: matching them in Qt's
    // engine took 64 of the 89 ms "ca" spent on Joel's (2026-11-11).
    // Its answer comes a moment after the key, which the launcher waits
    // for a little (`awaits`, Launcher.qml's answersWaitedFor); until it
    // comes, what's typed finds no notice, and once it does, the launcher
    // is told it found more. One kept from before the notices changed is
    // asked again and not listed meanwhile: it can list a notice the
    // daemon no longer finds, which stays, with the selection on it, once
    // the new answer lands what it does find under it. A notice found
    // whose row the place doesn't serve comes with its row in the answer
    // (ready-rows.md's search), so the place needn't hold every notice for
    // search: all 1,000 of Joel's rows were about 11 MB kept live in the
    // lab (2026-11-12).
    function search(typed) {
        const words = Fuzzy.words(typed);
        const asked = words.join(" ");
        const kept = answers.kept.find(one => one.words === asked
            && one.at === mixed.placings) ?? null;
        // The words listed are the ones wanted, whether the listing asks or
        // lists a kept answer: the launcher lists nothing but a held key's
        // own words while one is held (Awaited.js's listsAgain), so a
        // listing's words are never ones typed over. Left as they were
        // while their ask was out, words typed back to with no `awaits`
        // before them had the ask typed over said as found, and what's
        // typed was listed once more for nothing (a council, 2026-12-09).
        answers.wanted = asked;
        if (kept === null) {
            searchAsked(asked);
            return { rows: [], grade: 3 };
        }
        all();
        const rows = kept.keys.map(key => foundRow(kept, key)).filter(row => row !== null);
        // With how many the daemon found, as it lists at most 60.
        return { rows: listed(rows, words), grade: rows.length > 0 ? 0 : 3, found: kept.found };
    }

    // The row of `key` a kept answer found: the place's where it serves
    // one, else the answer's own, made as the place makes one the first
    // time it's listed and let go with the answer; null for neither.
    function foundRow(kept, key, ready = mixed) {
        if (key in ready.held)
            return ready.rowAt(key);
        if (!(key in kept.made)) {
            const row = kept.rows[key];
            kept.made[key] = row ? ready.make(row, key) : null;
        }
        return kept.made[key];
    }

    // Whether a search of these letters waits on the daemon's answer, asked
    // now if it isn't yet: none is kept for them as the notices are now,
    // and the daemon is there to ask.
    function awaits(letters) {
        const asked = Fuzzy.words(letters).join(" ");
        answers.wanted = asked;
        if (asked === "" || answers.kept.some(one => one.words === asked
            && one.at === mixed.placings))
            return false;
        return searchAsked(asked);
    }

    // The daemon's answers to the last few searches, each with the place's
    // placings when it was asked, so one from before a change is asked
    // again, with the rows it found that the place doesn't serve and those
    // made of them; the words being asked, with theirs; and the words
    // searched last, the only ones an answer is worth searching again for
    // (`wanted`, set by every listing and every `awaits`, whether it asks
    // or a kept answer serves it).
    // The last few, so typing back over what was typed finds it at once.
    // `told` is the wanted words an ending has spoken for since a wait last
    // began (Awaited.js's endSays), or null. `marks` holds each ask's own
    // mark by its words, `{ at, again, placed }`: when it was asked, whether
    // it was an ask made again, and the placings it was asked at; and once
    // it's left, that its leaving was said (`leftSaid`).
    readonly property var answers: ({ kept: [], asking: Object.create(null), wanted: "",
        told: null, marks: Object.create(null) })
    readonly property int answersKept: 8

    // Whether the daemon said it can't search, said once in the journal with
    // its error, and asked again only a minute on, as ReadyRows' `searchless`
    // is: a daemon an old shell asked while a switch put a new one in its
    // place can search once it's back. Unsaid, a daemon refusing every
    // search left no line at all, its refusal ending a key's wait inside
    // the hold with nothing called late, and it was asked again at every
    // listing (a council, 2026-12-08). The minute, and what a stamp ahead
    // of the clock means, are ReadyRows' (`refusedLately`, read through
    // `mixed`, which holds the minute's length too). `searchlessFrom`
    // is when the refusing began, a later refusal going on from it, or
    // nought with none standing: it stands through a hello till an answer
    // comes, as ReadyRows' does and for its reasons.
    property bool searchless: false
    property double searchlessAt: 0
    property double searchlessFrom: 0

    // How long the refusing has stood, in whole seconds, as the journal's
    // lines say it.
    function refusedFor() {
        return Math.max(0, Math.round((Date.now() - searchlessFrom) / 1000));
    }
    // The daemon answered a search, so the refusing has ended, whether or
    // not a hello had it asked: said in the journal once, as the refusing
    // was, with how long it stood, so its reader knows the refusing ended
    // and when (a council, 2026-12-09).
    function searchesAgain() {
        if (!searchless && searchlessFrom === 0)
            return;
        const stood = refusedFor();
        searchless = false;
        searchlessFrom = 0;
        console.warn("launcher: the notices daemon answered a search, "
            + `${stood} s after it first refused`);
    }
    // A daemon said hello, so it's asked again: one put in a refusing
    // daemon's place by a switch went unasked for the rest of the old one's
    // minute, the notices having nothing of their own to search with
    // meanwhile. The journal says that it's asked, and no more: whether it
    // can search is its answer's to say.
    Connections {
        target: mixed.link
        ignoreUnknownSignals: true

        function onTold(answer) {
            if (answer?.id !== "hello" || !provider.searchless)
                return;
            provider.searchless = false;
            console.warn("launcher: the notices daemon said hello and is asked again, "
                + `${provider.refusedFor()} s after it first refused`);
        }
    }

    // Asks the daemon what `asked` finds, unless it's being asked already,
    // and says whether an answer is coming: none is from a daemon that
    // can't search, till it's asked again. Named apart from Provider's
    // `ask` and `answered`, which are a URL's. An ask out is weighed as the
    // rows' are (ReadyRows' `askStands`): past its bound it's asked again
    // and said in the journal, and an ask made again that goes unanswered
    // too is left a minute from its making, no answer coming meanwhile.
    // Unweighed, words a live daemon never answered were never asked
    // again while the shell ran, nothing letting these asks go at a
    // closing, and each key typed back to them was held for an answer
    // that wasn't coming (a council, 2026-12-09).
    function searchAsked(asked) {
        const given = answers.marks[asked];
        const stands = !(asked in answers.asking) ? ""
            : given === undefined ? "out" : mixed.askStands(given);
        // A wait on an ask already out is one no ending has spoken for yet.
        // Left as `told` stood, what the wanted words' earlier ending said
        // silenced this ask's own, come once typed back from it, and a key
        // listed without the notices kept its mark till the daemon next
        // answered anything, which was called late (a council, 2026-12-09).
        if (stands === "out")
            answers.told = null;
        // An ask left is given up on for its minute, and says so once, in
        // the journal and to the launcher, as one that never came: unsaid,
        // words unlisted for most of a minute had no line to say why, the
        // line before it saying they were asked again, and a key listed
        // without the notices kept its mark till the daemon next answered
        // anything, which was called late (a council, 2026-12-09). Said as
        // dropped, not as left unanswered, since no key is held for an ask
        // left and a dropped one touches none: this is said inside the
        // launcher's choosing of what to hold. Its giving up speaks for
        // the words, so no other ask's ending ends the same wait again.
        if (stands === "left" && !given.leftSaid) {
            given.leftSaid = true;
            answers.told = asked;
            console.warn("launcher: the notices' search went unanswered a second time, asked "
                + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is left a minute `
                + "from then");
            provider.answerDropped(false);
        }
        if (stands === "out" || stands === "left")
            return stands === "out";
        const link = mixed.link;
        if (!link || link.wire === null)
            return false;
        if (searchless && mixed.refusedLately(searchlessAt))
            return false;
        if (stands === "again")
            console.warn("launcher: the notices' search went unanswered, asked "
                + `${Math.round(KeyTimes.now() - given.at)} ms ago, and is asked again`);
        const mark = { at: KeyTimes.now(), again: stands === "again", placed: mixed.placings };
        answers.asking[asked] = mark.placed;
        answers.marks[asked] = mark;
        answers.told = null;
        link.find({ ask: "search", words: asked },
            answer => provider.searchAnswered(asked, answer, mark));
        return true;
    }

    // An answer is kept, and the launcher told it found more when it's for
    // what was searched last. One to words typed back from, with nothing
    // asked since, is kept too and said as dropped, so a key listed without
    // it waits on it no longer (Launcher.qml's answerDropped); one to words
    // typed over says nothing, the answer to what was asked after still to
    // come. One the daemon couldn't give is let go, to be asked again by the
    // next search, and said as left unanswered where it was for what was
    // searched last, or was typed back from with nothing asked since, so a
    // key held for it or listed without it waits on it no longer
    // (Launcher.qml's leftUnanswered): unsaid, the mark stood till the
    // daemon next answered anything, which was then called late. Which
    // ending says what, and that one wait is ended once, is Awaited.js's
    // endSays, where cases hold it. One the daemon refused, an answer that
    // came without what it found, is said in the journal the first time
    // (`searchless`); one that never came, the daemon gone, is the link's
    // to say. `mark` is the ask's own. Words asked again have two asks
    // out, the link holding each till it's answered: the answer to the
    // one before ends the wait where it came and was asked as the notices
    // are now, and is let go otherwise, unsaid, the newer ask's own still
    // to come; with the words answered already it's let go too, so one
    // wait is never ended twice.
    function searchAnswered(asked, answer, mark) {
        const came = Array.isArray(answer?.keys);
        if (mark !== undefined && answers.marks[asked] !== mark
            && !(asked in answers.asking && came && mark.placed === mixed.placings))
            return;
        const at = mark?.placed ?? answers.asking[asked];
        delete answers.asking[asked];
        delete answers.marks[asked];
        if (came) {
            searchesAgain();
            answers.kept = answers.kept.filter(one => one.words !== asked)
                .concat([{ words: asked, keys: answer.keys, rows: answer.rows ?? {}, made: {},
                    found: answer.found ?? answer.keys.length, at: at }]).slice(-answersKept);
        } else if (answer !== null) {
            if (!searchless) {
                console.warn("launcher: the notices daemon can't search, asked again a minute "
                    + `on: ${ActsSaid.errorShown(answer.error ?? null, Options.reports)}`);
                if (searchlessFrom === 0)
                    searchlessFrom = Date.now();
            }
            searchless = true;
            searchlessAt = Date.now();
        }
        const ends = Awaited.endSays({ wanted: answers.wanted, asked,
            out: asksOut(), told: answers.told }, came);
        answers.told = ends.told;
        if (ends.says === "found")
            provider.foundMore(false);
        else if (ends.says === "dropped")
            provider.answerDropped(true);
        else if (ends.says === "left")
            provider.leftUnanswered();
    }
    // How many asks have an answer on its way still: those inside their
    // bound, and any with no mark. One past its bound is given up on, to
    // be asked again or left a minute, and nothing lets these asks go at
    // a closing: counted as out, one the daemon never answered silenced
    // every other ask's ending, typed back from, for as long as the
    // connection lived, each key listed without the notices keeping its
    // mark till the daemon next answered anything (a council, 2026-12-09).
    function asksOut() {
        return Object.keys(answers.asking).filter(words => {
            const mark = answers.marks[words];
            return mark === undefined || mixed.askStands(mark) === "out";
        }).length;
    }

    function everything() {
        return listed(every(), []);
    }

    // Its rows' keys for a pick (Launcher.qml's knowing), as everything()
    // gives them but asking for none: a pick learns as the launcher
    // closes, so the rows past the page it asked for came once the
    // launcher was shut and were let go, 1.7 MB of Joel's each pick. Until
    // they're held, it's the page alone, as everything() then gave. A step
    // learns once its frame is drawn, still open (learnAfterFrame), where
    // its ask was kept, but asking 1.7 MB there to know which old picks of
    // notices past the page to keep costs more than those picks are worth;
    // the first pick of each opening read the page alone already. Once
    // held, it's everything(), which asks again only if what's held has
    // fallen behind the page, as it did before.
    function keysKnown() {
        return whole.kept === null ? listed(all(), []) : everything();
    }

    function looksThrough() {
        return all();
    }

    function counted() {
        const held = mixed.held[summaryKey]?.summary?.count ?? all().length;
        return Notices.waiting.length > 0 ? `${Notices.waiting.length} missed`
            : held === 0 ? "none" : countedAs(held);
    }

    function opened() {
        Notices.seen();
    }

    // The notices on screen step aside while the launcher holds a place
    // listing them, so each is in one place: where the keys reach it. That's
    // a row that says it gathers them, as Now's Desktop does, where
    // every way to the notices goes (Now.qml's leadsTo), or one of these.
    Binding {
        target: Notices
        property: "gathered"
        value: provider.launcher !== null && provider.openHere()
            && provider.launcher.held.some(step => step.row.from === provider
                || step.row.gathers === true)
    }
}
