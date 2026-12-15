// Drives the launcher's Documents (modules/google/Documents.qml) through
// Quickshell itself, with the real ReadyRows.qml making each row from the
// one the google daemon serves ready, and Google's account, the mail and
// the saves stood in. Its daemon is told records as the google daemon
// tells them (src/document_rows.rs), through ReadyRows' own Daemon.qml's
// took, with no daemon to answer: every case runs in one turn, before a
// refused connection could let them go. With the launcher shut, rows
// told and the clock's turn make no row, though each row says when it
// was opened against the clock; opened, it makes them once, in the
// daemon's order; opened again, it makes only those that changed; a row
// told ahead of the rest goes first, and one gone goes; and shut again,
// it keeps the rows it made. A copy of a row makes no drawer, and its
// drawer reads its record as it is now. Another place serving a document
// as a row of its own, lending it, shows Documents' row for it, or its
// own while Documents holds none, and only that row is made again as
// Documents' change. What's typed inside a step is asked of its daemon
// within it, and its answer's rows held beside the watch's, the same key
// the same row, and one not answered is said as none. A search's answer
// to words typed over is held, and one asked before the search ended is
// let go, what's typed after asked anew. Words whose answer is on its
// way are asked once, whatever they name, and again only past their
// bound, still the words asked or come back to, or once refused; an ask
// given up on, answering late, leaves the mark of the one made in its
// place. An answer that gives way to another, or comes
// with nothing asked, is kept by its words and found again unasked, the
// last few of them, till rows move under them, the search ends or is told
// to rest, the rows go undrawn or a daemon says hello. What was typed
// inside a row goes at a closing too, and at a hello with the rows drawn
// the words found and those answered inside a row are asked of the daemon
// come, their rows standing till it answers, and so are the words a
// refusing daemon was left unasked of. It exits 0 once every case
// holds, and otherwise 1, saying which didn't. Long because every case
// runs in that one turn, on one borrower and its link, each counting its
// asks from those the last one made, so a part split from it would need
// a check, a daemon stood in and a turn of its own.
import qs
import Quickshell
import QtQuick
import "launcher" as Launcher
import "Expect.js" as Expect

ShellRoot {
    id: root

    // A document's ready row, Joel's, opened an hour ago, at `order`.
    function row(id, title, order) {
        const key = `row:documents:${id}`;
        const link = `https://docs.google.com/document/d/${id}/edit`;
        const viewed = Date.now() - 3600000;
        return { key, kind: "row", row: {
            key, thing: `gdoc:${id}`, place: "documents", kind: "document", name: title,
            glyph: "googleDocument", hue: "program", depth: 0,
            side: [{ at: viewed, as: "opened", keep: 1 }], drawer: `drawer:documents:${id}`,
            acts: [{ key: "verb:docs:open", open: link, in: "google-opens" },
                { key: "verb:docs:link", copy: link }],
            held: { link, viewed, mime: "" }, order
        } };
    }

    function drawer(id, title) {
        const key = `drawer:documents:${id}`;
        return { key, kind: "drawer", drawer: { eyebrow: "in My Drive \u00b7 Document", title,
            facts: [{ name: "Owner", said: "Ada Lovelace" }], body: "" } };
    }

    function tell(records, gone) {
        documents.served.link.took(records, gone ?? []);
    }

    QtObject {
        id: standIn

        property bool open: false
        // The places the launcher holds, as Launcher.qml's sources, so a
        // place serving a document as its own row borrows Documents'.
        property var sources: [documents]
        // Whether Documents' rows are wanted (Provider.qml's wanted), as
        // the launcher says from where it stands: never while it's shut.
        function wants(source) {
            return open;
        }
    }

    Launcher.Documents {
        id: documents

        launcher: standIn
        settings: ({ name: "documents" })
    }

    // A place that searches its daemon through the borrower's rows and says
    // nothing of its own about a search resting, as Programs, Code, Capture
    // and Tabs are.
    Launcher.Provider {
        id: searcher

        launcher: standIn
        settings: ({ name: "calendar" })
        searchedThrough: borrower
    }

    // Another place's rows, as a meeting's attachments are served, each
    // made as served (ReadyRows.qml's make) unless a place lends it.
    Launcher.ReadyRows {
        id: borrower

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/borrower.sock`
        place: "calendar"
        maker: QtObject {
            readonly property var launcher: standIn
        }
    }

    // A row of the borrower's at `order`, lending the document `id`, or
    // with `id` empty, one of its own.
    function borrowed(name, id, order) {
        const key = `row:calendar:${name}`;
        const lends = id === "" ? {} : { thing: `gdoc:${id}`, lends: `gdoc:${id}` };
        return { key, kind: "row", row: Object.assign({
            key, place: "calendar", kind: "attachment", name, glyph: "", hue: "program",
            depth: 0, side: [], acts: [], order
        }, lends) };
    }

    function titles() {
        return documents.things.map(made => made.name).join(", ");
    }

    // The cases run once Quickshell has read the entry each row opens
    // through (google-opens, the act's `in`), which it may read after the
    // shell starts, since a row whose entry is gone offers no open.
    property bool begun: false
    Component.onCompleted: begin()
    Connections {
        target: DesktopEntries.applications
        function onValuesChanged() {
            root.begin();
        }
    }

    function begin() {
        if (begun || DesktopEntries.byId("google-opens") === null)
            return;
        begun = true;
        try {
            const shut = documents.tally.rows;
            tell([row("d1", "Quarterly Plan", 1024), drawer("d1", "Quarterly Plan")]);
            Expect.expect("shut, rows told make no row", documents.tally.rows === shut,
                documents.tally.rows - shut);
            // Every row says when it was opened, as minutes ago, so the
            // clock's minute remade them all with the launcher shut, 27 a
            // minute on Joel's shell (2026-11-10).
            documents.served.turned();
            tell([row("d2", "Roadmap", 2048), drawer("d2", "Roadmap")]);
            Expect.expect("nor the clock turning and another told", documents.tally.rows === shut,
                documents.tally.rows - shut);
            standIn.open = true;
            Expect.expect("opened, it holds every document in the daemon's order",
                titles() === "Quarterly Plan, Roadmap", titles());
            Expect.expect("made once", documents.tally.rows - shut === 2, documents.tally.rows - shut);
            Expect.expect("each the thing it was, opening its link",
                documents.things[0].key === "gdoc:d1"
                && documents.things[0].verb === Words.verb("verb:docs:open"),
                JSON.stringify([documents.things[0].key, documents.things[0].verb]));
            Expect.expect("and its program's Recent holds them",
                documents.recentOf("google-docs").map(made => made.name).join(", ")
                === "Quarterly Plan, Roadmap", "");
            // Opened again, it makes only what changed: every opening made
            // all 27 of Joel's again (2026-11-10).
            standIn.open = false;
            const opened = documents.tally.rows;
            standIn.open = true;
            Expect.expect("opened again, it makes none that reads the same",
                documents.tally.rows === opened, documents.tally.rows - opened);
            const toldBy = documents.tally.told;
            tell([row("d2", "Roadmap, Revised", 2048), drawer("d2", "Roadmap, Revised")]);
            Expect.expect("and one changed, only it", documents.tally.rows - opened === 1,
                documents.tally.rows - opened);
            // A row made as its telling is taken is counted as the telling's, so a check of
            // what a key makes can leave it out: a held arrow in a fold of Agents' cells was
            // held to the two rows the daemon's own clock told again (2026-12-14).
            Expect.same("counted as the telling's", documents.tally.told - toldBy, 1);
            const afterTold = documents.tally.told;
            void titles();
            Expect.same("and a read after it is no telling's", documents.tally.told, afterTold);
            Expect.expect("as it reads now", titles() === "Quarterly Plan, Roadmap, Revised",
                titles());
            const ahead = documents.tally.rows;
            tell([row("d3", "Archive", 512)]);
            Expect.expect("one told ahead goes first",
                titles() === "Archive, Quarterly Plan, Roadmap, Revised", titles());
            Expect.expect("made alone", documents.tally.rows - ahead === 1,
                documents.tally.rows - ahead);
            tell([], ["row:documents:d3"]);
            Expect.expect("and gone, goes", titles() === "Quarterly Plan, Roadmap, Revised",
                titles());
            // A copy of a row reads all it holds, so a drawer it held as
            // a getter would be made with every copy (Y2YBTS, 2026-11-10).
            const copied = documents.things.map(made => Object.assign({}, made));
            Expect.expect("a copy of every row makes no drawer",
                copied.every(made => typeof made.drawer === "function"),
                copied.map(made => typeof made.drawer).join(", "));
            const shown = documents.things[1].drawer();
            Expect.expect("its drawer as it reads now",
                shown?.title === "Roadmap, Revised"
                && shown.facts[0].value === "Ada Lovelace", JSON.stringify(shown));
            // A document another place serves is Documents' own row, its
            // drawer with it, and one Documents doesn't hold stands as
            // served, until Documents holds it (Y2YBTS, 2026-11-12).
            borrower.link.took([borrowed("plan", "d1", 1024), borrowed("late", "d9", 2048),
                borrowed("own", "", 3072)], []);
            const lentPlan = borrower.rowAt("row:calendar:plan");
            Expect.expect("a row lent is its lender's own",
                lentPlan === documents.things.find(made => made.key === "gdoc:d1"),
                JSON.stringify([lentPlan?.key, lentPlan?.name]));
            Expect.expect("one nobody lends stands as served",
                borrower.rowAt("row:calendar:late")?.name === "late",
                borrower.rowAt("row:calendar:late")?.name);
            const own = borrower.rowAt("row:calendar:own");
            tell([row("d9", "Late Plan", 4096)]);
            Expect.expect("a lender arriving late lends it",
                borrower.rowAt("row:calendar:late")?.key === "gdoc:d9",
                borrower.rowAt("row:calendar:late")?.key);
            Expect.expect("and the rows it lends nothing are kept as made",
                borrower.rowAt("row:calendar:own") === own, "");
            tell([], ["row:documents:d9"]);
            Expect.expect("and gone, the served row stands again",
                borrower.rowAt("row:calendar:late")?.name === "late",
                borrower.rowAt("row:calendar:late")?.name);
            // A row that stands only where it's lent is none where nobody
            // lends it, so a meeting offers no Open the Transcript for a
            // call nobody wrote down, nor on a machine without
            // call-transcripts (Y2YBTS's 2b6b2cc5).
            const inMeeting = (name, id, order) => {
                const made = borrowed(name, id, order);
                Object.assign(made.row, { parent: "row:calendar:meet", depth: 1 },
                    id === "" ? {} : { lentOnly: true });
                return made;
            };
            borrower.link.took([borrowed("meet", "", 5120), inMeeting("opened", "d1", 6144),
                inMeeting("unwritten", "d8", 7168), inMeeting("guests", "", 8192)], []);
            const inside = () => borrower.rows("row:calendar:meet").map(made => made.name)
                .join(", ");
            Expect.expect("one standing only where lent is its lender's row",
                borrower.rowAt("row:calendar:opened")?.key === "gdoc:d1",
                borrower.rowAt("row:calendar:opened")?.key);
            Expect.expect("and none where nobody lends it, the row it's in holding one less",
                borrower.rowAt("row:calendar:unwritten") === null
                && inside() === "Quarterly Plan, guests", inside());
            tell([row("d8", "Meeting Notes", 8192)]);
            Expect.expect("until a lender holds it",
                inside() === "Quarterly Plan, Meeting Notes, guests", inside());
            tell([], ["row:documents:d8"]);
            Expect.expect("and none again once it's gone", inside() === "Quarterly Plan, guests",
                inside());
            // What's typed inside a step is asked of its daemon within the
            // step, and the rows answered held beside the watch's, the
            // same key the same row, so none moves under the cursor; one
            // not answered is none, for the place to say so (Y2YBTS's
            // bf11aae8).
            const move = "row:calendar:plan:move";
            const asking = borrower.link.asked;
            Expect.expect("with no daemon to ask, what's typed is said unanswered at once",
                borrower.typedIn(move, "thu 2") === null && borrower.link.asked === asking + 1,
                borrower.link.asked - asking);
            Expect.expect("and isn't asked again for the same words",
                borrower.typedIn(move, "thu 2") === null && borrower.link.asked === asking + 1,
                borrower.link.asked - asking);
            const time = `${move}:2026-11-19T19:00:00Z`;
            const timed = (key, parent, name) => ({ key, kind: "row", row: { key, parent, name,
                place: "calendar", kind: "time", depth: 2, glyph: "", hue: "action", side: [],
                acts: [] } });
            const answer = words => ({ id: "found", words, keys: [time], rows: {
                [time]: timed(time, move, "Thursday"),
                [`${time}:sure`]: timed(`${time}:sure`, time, "Move It") } });
            // As a daemon that answers would be asked.
            borrower.typedAsking = `${move}\nthu 2pm`;
            borrower.typedAnswered(move, "thu 2", answer("thu 2"));
            Expect.expect("an answer to words typed over is let go, the last one standing",
                borrower.typedIn(move, "thu 2pm") === null, "");
            borrower.typedAnswered(move, "thu 2pm", answer("thu 2pm"));
            const typed = borrower.typedIn(move, "thu 2pm");
            Expect.expect("what's typed is the daemon's rows",
                typed?.map(made => made.name).join(", ") === "Thursday", JSON.stringify(typed));
            Expect.expect("and inside one, the row it holds",
                borrower.rows(time).map(made => made.name).join(", ") === "Move It", "");
            Expect.expect("and none of them inside the step itself",
                borrower.rows(move).length === 0, borrower.rows(move).length);
            borrower.typedAsking = `${move}\nthu 2 pm`;
            borrower.typedAnswered(move, "thu 2 pm", answer("thu 2 pm"));
            Expect.expect("the same time typed on is the same row",
                borrower.typedIn(move, "thu 2 pm")?.[0] === typed[0], "");
            borrower.typedAsking = `${move}\nthu 2 pm,`;
            Expect.expect("and stays while what's typed on is asked",
                borrower.typedIn(move, "thu 2 pm,")?.[0] === typed[0], "");
            borrower.typedAsking = `${move}\nsoon`;
            borrower.typedAnswered(move, "soon", { id: "no",
                error: { code: "unknown-ask", message: "no" } });
            Expect.expect("one refused is none", borrower.typedIn(move, "soon") === null, "");
            Expect.expect("and its rows let go", borrower.rows(time).length === 0, "");
            // A search's answer to words typed over is held, as Emoji and
            // Code show it while what's typed on is asked; one asked
            // before the search ended, as the launcher shutting ends it,
            // is let go, or it stood at the next opening for what's typed
            // on from it. What's typed after is asked anew. Each is
            // answered as the daemon would, through what the link awaits,
            // so what search() kept when it asked is what's weighed.
            const link = borrower.link;
            link.wire = { write: line => {}, flush: () => {} };
            const asked = words => {
                borrower.search(words);
                const id = `find-${link.asked}`;
                return () => link.awaited[id]({ id, words, keys: ["row:calendar:own"] });
            };
            const typedOver = asked("pla");
            const late = asked("plan");
            typedOver();
            Expect.expect("a search's answer to words typed over is held, still asking",
                borrower.found.words === "pla" && borrower.asking === "plan",
                JSON.stringify([borrower.found.words, borrower.asking]));
            borrower.ended();
            const searching = link.asked;
            const anew = asked("plan");
            Expect.expect("ended, what's typed after is asked anew",
                link.asked === searching + 1, link.asked - searching);
            late();
            Expect.expect("and an answer asked before it ended is let go, the live ask still asked",
                borrower.found.words === null && borrower.asking === "plan",
                JSON.stringify([borrower.found.words, borrower.asking]));
            anew();
            Expect.expect("while the one asked after is taken",
                borrower.found.words === "plan", borrower.found.words);
            borrower.ended();
            // Words whose answer is on its way aren't asked a second time, by a refresh of
            // the words last listed or by Backspace to them: the ask on its way is the one
            // awaited, its time kept. Asked over, two keys made four asks, each stamped as a
            // key's. And the answer to the words typed on, come once what's typed was
            // answered, is kept beside it unsaid, or it stood in that answer's place: let
            // go, a key's own answer come before its listing searched it was asked again.
            const twice = link.asked;
            const first = asked("pla");
            const typedOn = asked("plan");
            borrower.askedAt = 1;
            borrower.search("pla");
            Expect.expect("words searched again with their answer on its way aren't asked twice",
                link.asked === twice + 2 && borrower.asking === "pla" && borrower.askedAt === 1,
                JSON.stringify([link.asked - twice, borrower.asking, borrower.askedAt]));
            borrower.search("plan");
            Expect.expect("nor are the words typed on from them, the ask theirs again",
                link.asked === twice + 2 && borrower.asking === "plan" && borrower.askedAt === 1,
                JSON.stringify([link.asked - twice, borrower.asking, borrower.askedAt]));
            borrower.search("pla");
            const saidOf = [];
            const heard = words => saidOf.push(words);
            borrower.searched.connect(heard);
            first();
            Expect.expect("typed back to, the answer on its way is the one taken",
                borrower.found.words === "pla" && borrower.asking === ""
                    && JSON.stringify(saidOf) === '["pla"]',
                JSON.stringify([borrower.found.words, borrower.asking, saidOf]));
            typedOn();
            Expect.expect("one to the words typed on, come with nothing asked, is kept unsaid",
                borrower.found.words === "pla" && JSON.stringify(saidOf) === '["pla"]'
                    && borrower.foundKept.has("plan"),
                JSON.stringify([borrower.found.words, saidOf, [...borrower.foundKept.keys()]]));
            const keptOn = borrower.search("plan");
            Expect.expect("and its words, typed again, take that answer with nobody asked",
                link.asked === twice + 2 && keptOn?.words === "plan"
                    && borrower.found.words === "plan" && borrower.asking === ""
                    && JSON.stringify(saidOf) === '["pla"]',
                JSON.stringify([link.asked - twice, keptOn?.words, borrower.found.words,
                    borrower.asking, saidOf]));
            // Typed back to words whose answer gave way to another, that answer is found
            // again: each Backspace over what was answered a moment ago asked the daemon.
            const keptBack = borrower.search("pla");
            Expect.expect("words typed back to find the answer that gave way, unasked",
                link.asked === twice + 2 && keptBack?.words === "pla"
                    && borrower.found.words === "pla" && borrower.foundKept.has("plan"),
                JSON.stringify([link.asked - twice, keptBack?.words, borrower.found.words]));
            // The answer to words typed over, their ask still out as what's typed is found,
            // takes what's found, as it did; the words typed are found again, unasked.
            const onwards = asked("plant");
            borrower.search("pla");
            onwards();
            const backAgain = borrower.search("pla");
            Expect.expect("an answer to words typed over leaves those typed back to unasked",
                link.asked === twice + 3 && backAgain?.words === "pla"
                    && JSON.stringify(saidOf) === '["pla","plant"]',
                JSON.stringify([link.asked - twice, backAgain?.words, saidOf]));
            // Only the last few are kept, the oldest let go first, and all of them wherever
            // what's found is: rows moving under them, and the search's end.
            const keptFrom = link.asked;
            ["p1", "p2", "p3"].forEach(words => asked(words)());
            const oldest = borrower.foundKept.has("plan");
            const oldestAsk = asked("plan");
            Expect.expect("past the few kept, the oldest is let go and its words asked",
                !oldest && link.asked === keptFrom + 4 && borrower.foundKept.has("plant"),
                JSON.stringify([oldest, link.asked - keptFrom, [...borrower.foundKept.keys()]]));
            borrower.letFoundGo();
            const letGoAsk = asked("plant");
            Expect.expect("and what's found let go, so are the answers kept beside it",
                borrower.foundKept.size === 0 && link.asked === keptFrom + 5,
                JSON.stringify([borrower.foundKept.size, link.asked - keptFrom]));
            // Kept with nothing found, an answer landing once rows had moved under the one
            // found before it, they're let go as a row moves all the same.
            const lateOne = asked("p4");
            asked("p5")();
            borrower.letFoundGo();
            lateOne();
            const keptAlone = borrower.foundKept.has("p4") && borrower.found.words === null;
            borrower.link.took([borrowed("mover", "", 9216)], []);
            Expect.expect("kept with nothing found, they're let go as a row moves under them",
                keptAlone && borrower.foundKept.size === 0,
                JSON.stringify([keptAlone, [...borrower.foundKept.keys()]]));
            borrower.link.took([], ["row:calendar:mover"]);
            asked("p4")();
            asked("p5")();
            borrower.searched.disconnect(heard);
            borrower.ended();
            Expect.expect("as they are when the search ends",
                borrower.foundKept.size === 0 && borrower.found.words === null,
                JSON.stringify([borrower.foundKept.size, borrower.found.words]));
            [oldestAsk, letGoAsk].forEach(answer => answer());
            Expect.expect("and an answer asked before the end is kept no more than taken",
                borrower.foundKept.size === 0, [...borrower.foundKept.keys()].join(" "));
            // A search that finds among more than its watch's rows, as Cells' finds among
            // every cell while its watch counts them, keeps what it found as those rows
            // move and asks its words again with nothing said: let go, the cells found
            // went from under the cursor at every cell's turn, and never asked again, a
            // cell come since the words were typed was never found (ZE2DMZ, 2026-12-14).
            borrower.findsApart = true;
            const apart = link.asked;
            asked("cell")();
            const saidApart = [];
            const heardApart = words => saidApart.push(words);
            borrower.searched.connect(heardApart);
            const afresh = keys => {
                const id = `find-${link.asked}`;
                link.awaited[id]({ id, words: "cell", keys });
            };
            borrower.link.took([borrowed("mover", "", 9216)], []);
            Expect.expect("a search apart keeps what it found as rows move, asked again",
                borrower.found.words === "cell" && link.asked === apart + 2,
                JSON.stringify([borrower.found.words, link.asked - apart]));
            borrower.link.took([], ["row:calendar:mover"]);
            Expect.expect("rows moving again while that's asked ask nothing more yet",
                link.asked === apart + 2, link.asked - apart);
            afresh(["row:calendar:own"]);
            Expect.expect("the same found again says nothing, and is asked once more for "
                + "the move that came meanwhile",
                saidApart.length === 0 && link.asked === apart + 3,
                JSON.stringify([saidApart, link.asked - apart]));
            afresh(["row:calendar:own", "row:calendar:far"]);
            Expect.expect("another found takes its place and is said, nothing more asked",
                borrower.found.keys.length === 2 && JSON.stringify(saidApart) === '["cell"]'
                    && link.asked === apart + 3 && borrower.foundKept.size === 0,
                JSON.stringify([borrower.found.keys, saidApart, link.asked - apart]));
            // Rows moving under a key's own ask may move after the daemon answered it, so
            // its words are asked again once its answer is taken, and not before.
            const keyed = asked("cells");
            borrower.link.took([borrowed("mover", "", 9216)], []);
            const held = link.asked === apart + 4 && borrower.found.words === "cell";
            keyed();
            Expect.expect("rows moving under a key's ask ask its words again once answered",
                held && borrower.found.words === "cells" && link.asked === apart + 5,
                JSON.stringify([held, borrower.found.words, link.asked - apart]));
            // That last ask is left unanswered, as by a daemon that drops one: it held back
            // every later one for the shell's life, the cells found following the fleet
            // no more (a council, 2026-12-14).
            borrower.searched.disconnect(heardApart);
            borrower.ended();
            borrower.link.took([], ["row:calendar:mover"]);
            Expect.expect("and with the search ended, rows moving ask nothing",
                link.asked === apart + 5, link.asked - apart);
            asked("cell")();
            borrower.link.took([borrowed("mover", "", 9216)], []);
            Expect.expect("an ask afresh left unanswered holds back none of the next search",
                link.asked === apart + 7, link.asked - apart);
            afresh(["row:calendar:own"]);
            borrower.ended();
            borrower.link.took([], ["row:calendar:mover"]);
            // A found row no watch serves tells nothing as it changes, so the place's
            // headline says a stamp for them all, read only for whether it differs: a
            // cell found outside Cells' own rows kept the money it was found with until
            // the next letter typed.
            const headed = head => borrower.link.took(
                [{ key: "head:calendar", kind: "head", head }], []);
            asked("cell")();
            const stampFrom = link.asked;
            headed({ moved: 5000 });
            const stampFirst = link.asked - stampFrom;
            headed({ moved: 5000 });
            const stampSame = link.asked - stampFrom;
            headed({ moved: 4000 });
            Expect.same("a headline's stamp unlike the one held asks the words found again, an "
                + "earlier one too; the first heard and one said again ask nothing",
                [stampFirst, stampSame, link.asked - stampFrom], [0, 0, 1]);
            afresh(["row:calendar:own"]);
            headed({});
            headed({ moved: 4000 });
            Expect.same("a headline with no stamp says nothing moved, nor the one held after it",
                link.asked - stampFrom, 1);
            // A found row the watch serves is drawn from the watch's record, and a headline
            // comes before the rows it speaks of: the answer asked at the headline was
            // drawn over the row as it stood, and the row told a moment on, its answer the
            // same by then, read without its fullness until the next key. One told with only
            // its order moved keeps what was made of it, so it is drawn no more than before.
            const saidTold = [];
            const toldFrom = link.asked;
            const heardTold = words => saidTold.push(words);
            borrower.searched.connect(heardTold);
            const fuller = borrowed("own", "", 3072);
            fuller.row.side = [{ said: "84% full" }];
            borrower.link.took([fuller], []);
            afresh(["row:calendar:own"]);
            const toldAnew = saidTold.slice();
            const drawnFuller = borrower.rowAt("row:calendar:own")?.side?.[0]?.said;
            const shifted = borrowed("own", "", 3584);
            shifted.row.side = fuller.row.side;
            borrower.link.took([shifted], []);
            afresh(["row:calendar:own"]);
            borrower.searched.disconnect(heardTold);
            Expect.same("a found row its watch tells anew is said again though the answer asked "
                + "for it finds the same, and one that only moved is not",
                [toldAnew, saidTold, drawnFuller, link.asked - toldFrom],
                [["cell"], ["cell"], "84% full", 2]);
            borrower.link.took([borrowed("own", "", 3072)], []);
            afresh(["row:calendar:own"]);
            const stampEnded = link.asked;
            borrower.ended();
            headed({ moved: 6000 });
            Expect.same("and with the search ended, a stamp moving asks nothing",
                link.asked - stampEnded, 0);
            borrower.link.took([], ["head:calendar"]);
            borrower.findsApart = false;
            // A place that never says its search ended, as Programs, Code and Capture don't,
            // ends it by its rows going undrawn: what it found and kept stood for the shell's
            // life, and words typed at a later opening were listed from them unasked, a file
            // deleted since among them (a council, 2026-12-09). An answer asked before the
            // closing is let go as well, or it stood at the next opening.
            borrower.drawn = true;
            ["u1", "u2"].forEach(words => asked(words)());
            const shutLate = asked("u3");
            const openWith = borrower.found.words === "u2" && borrower.foundKept.has("u1");
            borrower.drawn = false;
            Expect.expect("rows going undrawn let go what was found, kept and asked",
                openWith && borrower.found.words === null && borrower.foundKept.size === 0
                    && borrower.asking === "",
                JSON.stringify([openWith, borrower.found.words, [...borrower.foundKept.keys()],
                    borrower.asking]));
            shutLate();
            Expect.expect("and an answer asked before they did is neither taken nor kept",
                borrower.found.words === null && borrower.foundKept.size === 0,
                JSON.stringify([borrower.found.words, [...borrower.foundKept.keys()]]));
            const reopened = link.asked;
            borrower.drawn = true;
            const openedAnew = asked("u1");
            Expect.expect("so words answered before the closing are asked at the next opening",
                link.asked === reopened + 1 && borrower.asking === "u1",
                JSON.stringify([link.asked - reopened, borrower.asking]));
            borrower.drawn = false;
            openedAnew();
            // A terminal's `launcher find` asks with the launcher shut, so no rows go undrawn
            // after it to end the search: the launcher tells each place its search rests
            // (Provider.qml's searchRests), and one that searches through its rows and says
            // nothing more of it, as Programs, Code, Capture and Tabs do, ends that search.
            // It held the find's answers till the next opening, and listed their words from
            // them unasked (a council, 2026-12-09).
            ["f1", "f2"].forEach(words => asked(words)());
            const foundShut = !borrower.drawn && borrower.found.words === "f2"
                && borrower.foundKept.has("f1");
            searcher.searchRests();
            Expect.expect("a search told to rest lets go what a find took with the rows undrawn",
                foundShut && borrower.found.words === null && borrower.foundKept.size === 0,
                JSON.stringify([foundShut, borrower.found.words,
                    [...borrower.foundKept.keys()]]));
            const restedFrom = link.asked;
            borrower.drawn = true;
            const afterRest = asked("f2");
            Expect.expect("so the find's words are asked at the next opening",
                link.asked === restedFrom + 1 && borrower.asking === "f2",
                JSON.stringify([link.asked - restedFrom, borrower.asking]));
            borrower.drawn = false;
            afterRest();
            // A daemon's hello lets them go too: one come back that serves the same rows
            // moves none, so the answers of the daemon before stood, and words typed back to
            // were listed from them with the new one never asked. Run as a restart is, the
            // rows drawn and the link gone first: let go and no more, the rows drawn of the
            // words found stood till the next key, so the one come is asked them, and its
            // answer tells the place to list again.
            const greeting = () => link.said(JSON.stringify({ id: "hello", state: link.state,
                sources: link.sources, kinds: link.offered }));
            borrower.drawn = true;
            asked("h1")();
            // Asked for at most two rows, as Capture asks for no more than it shows.
            borrower.search("h2", 2);
            const h2Ask = `find-${link.asked}`;
            link.awaited[h2Ask]({ id: h2Ask, words: "h2", keys: ["row:calendar:own"] });
            const heldBefore = borrower.found.words === "h2" && borrower.foundKept.has("h1");
            link.gone();
            const sentAtHello = [];
            link.wire = { write: line => sentAtHello.push(JSON.parse(line)), flush: () => {} };
            const greetedFrom = link.asked;
            // Its key as long ago as a restart, so an ask stamped as a key's would be seen.
            borrower.askedAt = 1;
            greeting();
            Expect.expect("a daemon's hello lets go what the one before it found and kept",
                heldBefore && borrower.found.words === null && borrower.foundKept.size === 0,
                JSON.stringify([heldBefore, borrower.found.words,
                    [...borrower.foundKept.keys()]]));
            Expect.expect("and asks the one come the words found, their rows being drawn",
                link.asked === greetedFrom + 1 && borrower.asking === "h2"
                    && borrower.askedAt === 1,
                JSON.stringify([link.asked - greetedFrom, borrower.asking, borrower.askedAt]));
            Expect.expect("for as many rows as they were asked for",
                sentAtHello.length === 1 && sentAtHello[0].words === "h2"
                    && sentAtHello[0].most === 2, JSON.stringify(sentAtHello));
            link.wire = { write: line => {}, flush: () => {} };
            let listedAgain = "";
            const relists = words => {
                listedAgain = words;
            };
            borrower.searched.connect(relists);
            const helloAsk = `find-${link.asked}`;
            link.awaited[helloAsk]({ id: helloAsk, words: "h2", keys: ["row:calendar:own"] });
            borrower.searched.disconnect(relists);
            Expect.expect("whose answer is taken and said, for the place to list again",
                borrower.found.words === "h2" && listedAgain === "h2",
                JSON.stringify([borrower.found.words, listedAgain]));
            const askedOfNew = asked("h1");
            Expect.expect("and words it answered and kept are asked of the one come",
                link.asked === greetedFrom + 2 && borrower.asking === "h1",
                JSON.stringify([link.asked - greetedFrom, borrower.asking]));
            askedOfNew();
            // An ask already out at the hello is the one come's own, and its answer the
            // newer words': the words found aren't asked over it.
            const outAtHello = asked("h3");
            const outFrom = link.asked;
            greeting();
            Expect.expect("words found aren't asked over an ask already out at the hello",
                link.asked === outFrom && borrower.asking === "h3",
                JSON.stringify([link.asked - outFrom, borrower.asking]));
            outAtHello();
            // Words lost as the daemon went are the ones typed last: the hello asks them,
            // never the older words found before them.
            borrower.search("h5");
            link.gone();
            link.wire = { write: line => {}, flush: () => {} };
            const lostFrom = link.asked;
            greeting();
            Expect.expect("words lost are asked at the hello, rather than older ones found",
                link.asked === lostFrom + 1 && borrower.asking === "h5",
                JSON.stringify([link.asked - lostFrom, borrower.asking]));
            const h5Ask = `find-${link.asked}`;
            link.awaited[h5Ask]({ id: h5Ask, words: "h5", keys: ["row:calendar:own"] });
            // With the rows undrawn nobody reads them: what a find took is let go and the
            // one come is asked nothing.
            borrower.drawn = false;
            asked("h4")();
            const undrawnFrom = link.asked;
            greeting();
            Expect.expect("undrawn, a hello lets go what was found and asks nothing",
                borrower.found.words === null && link.asked === undrawnFrom
                    && borrower.asking === "",
                JSON.stringify([borrower.found.words, link.asked - undrawnFrom,
                    borrower.asking]));
            borrower.ended();
            // What's typed can name a member every object has. Kept in a plain object, such
            // words read as on their way before they were asked, and never were (a council,
            // 2026-12-09).
            const membersFrom = link.asked;
            const memberAnswers = ["constructor", "valueOf", "__proto__"]
                .map(words => asked(words));
            Expect.expect("words naming a member every object has are asked as any are",
                link.asked === membersFrom + 3, link.asked - membersFrom);
            borrower.search("constructor");
            Expect.expect("and on their way, aren't asked twice",
                link.asked === membersFrom + 3 && borrower.asking === "constructor",
                JSON.stringify([link.asked - membersFrom, borrower.asking]));
            memberAnswers.forEach(answer => answer());
            Expect.expect("their answer the one taken", borrower.found.words === "constructor",
                borrower.found.words);
            borrower.ended();
            // An answer asked before the search ended leaves alone the mark of the same
            // words asked after it: dropped by it, those words were asked a third time.
            const staleFrom = link.asked;
            const staleAnswer = asked("tea");
            borrower.ended();
            const anewAnswer = asked("tea");
            staleAnswer();
            const awayAnswer = asked("teas");
            borrower.search("tea");
            Expect.expect("an answer asked before the end leaves the same words on their way",
                link.asked === staleFrom + 3 && borrower.asking === "tea",
                JSON.stringify([link.asked - staleFrom, borrower.asking]));
            anewAnswer();
            awayAnswer();
            Expect.expect("whose own answer is the one taken", borrower.found.words === "tea",
                borrower.found.words);
            borrower.ended();
            // An ask not answered within its bound is asked again: one a live daemon never
            // answered left its words unasked till the daemon went.
            const slowFrom = link.asked;
            const slowAnswer = asked("slow");
            const slowerAnswer = asked("slower");
            borrower.onTheirWay.get("slow").at -= borrower.onTheirWayFor;
            const againAnswer = asked("slow");
            Expect.expect("words whose answer is past its bound are asked again",
                link.asked === slowFrom + 3 && borrower.asking === "slow",
                JSON.stringify([link.asked - slowFrom, borrower.asking]));
            borrower.search("slower");
            borrower.search("slow");
            Expect.expect("and are on their way anew, asked no third time",
                link.asked === slowFrom + 3, link.asked - slowFrom);
            borrower.ended();
            [slowAnswer, slowerAnswer, againAnswer].forEach(answer => answer());
            // The bound is weighed for words still the ones asked too: weighed only for
            // words come back to from others, the words still typed were never asked
            // again. Asked again, they keep their key's time, being no new key.
            const stillFrom = link.asked;
            const givenUpOn = asked("still");
            borrower.search("still");
            Expect.expect("words still asked inside their bound aren't asked again",
                link.asked === stillFrom + 1, link.asked - stillFrom);
            borrower.askedAt = 5;
            const givenUpMark = borrower.onTheirWay.get("still");
            givenUpMark.at -= borrower.onTheirWayFor;
            const inItsPlace = asked("still");
            // Stamped as the ask made in its place is, so only a mark told by itself keeps
            // the two apart: their times a moment apart, a comparison of times passed too.
            givenUpMark.at = borrower.onTheirWay.get("still").at;
            Expect.expect("words still asked past their bound are asked again",
                link.asked === stillFrom + 2 && borrower.asking === "still",
                JSON.stringify([link.asked - stillFrom, borrower.asking]));
            Expect.expect("and keep their key's time", borrower.askedAt === 5,
                borrower.askedAt);
            // The ask given up on, answering late, is taken, and leaves alone the mark of
            // the ask made in its place: dropped by it, the words were asked a third time.
            givenUpOn();
            Expect.expect("the answer to an ask given up on is taken as it comes",
                borrower.found.words === "still" && borrower.asking === "",
                JSON.stringify([borrower.found.words, borrower.asking]));
            borrower.letFoundGo();
            borrower.search("still");
            Expect.expect("and leaves the ask made in its place on its way",
                link.asked === stillFrom + 2 && borrower.asking === "still",
                JSON.stringify([link.asked - stillFrom, borrower.asking]));
            inItsPlace();
            Expect.expect("whose answer is taken, no mark left",
                borrower.found.words === "still" && borrower.onTheirWay.size === 0,
                JSON.stringify([borrower.found.words, borrower.onTheirWay.size]));
            borrower.ended();
            // Both answers to the same words come, the second isn't kept beside the first.
            const twiceGivenUpOn = asked("twice");
            borrower.onTheirWay.get("twice").at -= borrower.onTheirWayFor;
            const twiceInItsPlace = asked("twice");
            [twiceGivenUpOn, twiceInItsPlace].forEach(answer => answer());
            Expect.expect("a second answer to the words found isn't kept beside the first",
                borrower.found.words === "twice" && borrower.foundKept.size === 0,
                JSON.stringify([borrower.found.words, [...borrower.foundKept.keys()]]));
            borrower.ended();
            // The answer to an ask given up on says the daemon answers these words, so the
            // ask made in its place is no longer one a live daemon sat on twice: past its
            // bound it's asked again. Left a minute, words a row moving had let go stayed
            // unlisted for it, though the daemon had just answered them.
            const slowFirst = asked("slowly");
            borrower.onTheirWay.get("slowly").at -= borrower.onTheirWayFor;
            const slowSecond = asked("slowly");
            slowFirst();
            borrower.letFoundGo();
            borrower.onTheirWay.get("slowly").at -= borrower.onTheirWayFor;
            const slowThirdFrom = link.asked;
            const slowThird = asked("slowly");
            Expect.expect("the ask made in the place of one answered late is asked again "
                + "past its bound, not left",
                link.asked === slowThirdFrom + 1 && borrower.answerComing("slowly"),
                JSON.stringify([link.asked - slowThirdFrom, borrower.onTheirWay.get("slowly")]));
            borrower.ended();
            [slowSecond, slowThird].forEach(answer => answer());
            // An ask made again that goes unanswered past its bound too is left a minute
            // from its making, then asked once more: asked at every search past the bound,
            // words a live daemon sat on were sent it every ten seconds while they stayed
            // typed, the link holding every one of those asks till it's answered.
            const spacedFrom = link.asked;
            const spaced = [asked("spaced")];
            // An answer is coming only to the words asked, inside their ask's bound: what a
            // place holds a key for and tells a terminal's find. One left is awaited by
            // neither, where `asking` alone held every key typed back to its words for an
            // answer that wasn't coming (a council, 2026-12-09).
            const coming = () => JSON.stringify([borrower.answerComing("spaced"),
                borrower.answerComing("spacer"), searcher.findingStill("spaced")]);
            const comes = coming();
            borrower.onTheirWay.get("spaced").at -= borrower.onTheirWayFor;
            const pastBound = coming();
            spaced.push(asked("spaced"));
            const madeAgainAt = borrower.onTheirWay.get("spaced").at;
            borrower.onTheirWay.get("spaced").at -= borrower.onTheirWayFor;
            borrower.search("spaced");
            Expect.expect("an ask made again, unanswered past its bound too, is left",
                link.asked === spacedFrom + 2 && borrower.asking === "spaced",
                JSON.stringify([link.asked - spacedFrom, borrower.asking]));
            Expect.expect("an answer is coming to the words asked inside their bound, and to "
                + "none past it or left",
                comes === "[true,false,true]" && pastBound === "[false,false,false]"
                    && coming() === "[false,false,false]",
                JSON.stringify([comes, pastBound, coming()]));
            spaced.push(asked("spacer"));
            const otherWords = coming();
            borrower.search("spaced");
            Expect.expect("come back to from other words as it is while still asked",
                link.asked === spacedFrom + 3 && borrower.asking === "spaced"
                    && otherWords === "[false,true,true]" && coming() === "[false,false,false]",
                JSON.stringify([link.asked - spacedFrom, borrower.asking, otherWords, coming()]));
            // The minute is from the ask's making and no longer: a second short of it the
            // words are left still, and a moment past it they're asked. Aged by a minute
            // on top of the bound, any leaving from just over the bound to seventy
            // seconds passed (a council on the minute, 2026-12-09). Each age is set from
            // when the ask was made, read as it was: summed on top of the ageing above,
            // it held only while that ageing stayed the bound (a later council). The
            // minute is pinned once, here: read from the launcher everywhere, a minute
            // of any length passed.
            Expect.expect("a daemon refusing, or an ask left, is left a minute",
                borrower.searchlessFor === 60000, borrower.searchlessFor);
            borrower.onTheirWay.get("spaced").at = madeAgainAt - borrower.searchlessFor + 1000;
            borrower.search("spaced");
            Expect.expect("and is left still a second short of a minute from its making",
                link.asked === spacedFrom + 3 && borrower.asking === "spaced",
                JSON.stringify([link.asked - spacedFrom, borrower.asking]));
            borrower.onTheirWay.get("spaced").at = madeAgainAt - borrower.searchlessFor - 1;
            spaced.push(asked("spaced"));
            Expect.expect("and is asked once more a minute from its making",
                link.asked === spacedFrom + 4 && borrower.onTheirWay.get("spaced").again,
                JSON.stringify([link.asked - spacedFrom, borrower.onTheirWay.get("spaced")]));
            // The ask made a minute on is weighed as the one before it was: unanswered past
            // its bound too it's left, and says so itself, once, the saying kept on the
            // ask's own mark. Kept by its words, the first leaving said was the last,
            // however many minutes a daemon sat on them, and no case asked: every one
            // ended at the fourth ask (a council, 2026-12-09). The check reads both
            // lines, each by how long ago its ask was made (documents-heard.sh).
            const fourth = borrower.onTheirWay.get("spaced");
            const saidFresh = fourth.leftSaid;
            fourth.at -= borrower.onTheirWayFor;
            borrower.search("spaced");
            borrower.search("spaced");
            Expect.expect("and that ask, unanswered past its bound too, is left and says so itself",
                link.asked === spacedFrom + 4 && saidFresh === undefined
                    && fourth.leftSaid === true && borrower.onTheirWay.get("spaced") === fourth
                    && coming() === "[false,false,false]",
                JSON.stringify([link.asked - spacedFrom, saidFresh, fourth, coming()]));
            borrower.ended();
            spaced.forEach(answer => answer());
            link.wire = null;
            // Ended, what was typed inside a row is asked anew too, and its
            // answer still to come let go.
            link.wire = { write: line => {}, flush: () => {} };
            // The answer to the last ask made, dropped, is said (typedDropped), with whether
            // the daemon gave one, since `searched` never says it: not one asked before the
            // search ended, nor one to an ask made before the last.
            let dropped = 0;
            let cameLast = null;
            const gone = came => {
                dropped += 1;
                cameLast = came;
            };
            borrower.typedDropped.connect(gone);
            borrower.typedIn(move, "lunch");
            const typedAsk = `find-${link.asked}`;
            borrower.ended();
            link.awaited[typedAsk]({ id: typedAsk, keys: [], rows: {} });
            Expect.expect("ended, an answer to what was typed inside a row is let go, unsaid",
                borrower.typing.words === null && borrower.typedAsking === "" && dropped === 0,
                JSON.stringify([borrower.typing.words, borrower.typedAsking, dropped]));
            // Listed first thing after the search's end, the words last listed before it are
            // asked, nothing being asked then. Only that outcome is held: read as the same
            // words again or as a key's, they ask alike here, so whether the words last
            // listed stand through the end (typedListed) isn't told (a council, 2026-12-09).
            const relisted = link.asked;
            borrower.typedIn(move, "lunch");
            Expect.expect("words last listed before the search ended are asked once listed after",
                link.asked === relisted + 1 && borrower.typedAsking === `${move}\nlunch`,
                JSON.stringify([link.asked - relisted, borrower.typedAsking]));
            // Words typed inside a row have the search's bound. They had none: an ask a live
            // daemon never answered was never made again while its words stayed typed, and
            // each key weighing them was held for an answer that wasn't coming.
            const boundFrom = link.asked;
            const lunches = [`find-${link.asked}`];
            borrower.typedAt = 1;
            Expect.expect("words typed inside a row, still asked inside their bound, wait unasked",
                borrower.typedAwaits(move, "lunch") && link.asked === boundFrom,
                link.asked - boundFrom);
            borrower.typedAsks.mark.at -= borrower.onTheirWayFor;
            borrower.typedIn(move, "lunch");
            lunches.push(`find-${link.asked}`);
            Expect.expect("and past it are asked again as they're listed, their key's time kept",
                link.asked === boundFrom + 1 && borrower.typedAsks.mark.again
                    && borrower.typedAt === 1 && borrower.typedAwaits(move, "lunch"),
                JSON.stringify([link.asked - boundFrom, borrower.typedAsks.mark,
                    borrower.typedAt]));
            const typedAgainAt = borrower.typedAsks.mark.at;
            borrower.typedAsks.mark.at -= borrower.onTheirWayFor;
            const leftListed = borrower.typedIn(move, "lunch");
            Expect.expect("an ask made again, unanswered past its bound too, is left, unawaited",
                !borrower.typedAwaits(move, "lunch") && link.asked === boundFrom + 1
                    && leftListed.length === 0 && borrower.typedAsking === `${move}\nlunch`,
                JSON.stringify([link.asked - boundFrom, leftListed, borrower.typedAsking]));
            borrower.typedAsks.mark.at = typedAgainAt - borrower.searchlessFor + 1000;
            borrower.typedIn(move, "lunch");
            Expect.expect("and is left still a second short of a minute from its making",
                link.asked === boundFrom + 1 && !borrower.typedAwaits(move, "lunch"),
                JSON.stringify([link.asked - boundFrom, borrower.typedAsks.mark]));
            borrower.typedAsks.mark.at = typedAgainAt - borrower.searchlessFor - 1;
            borrower.typedIn(move, "lunch");
            lunches.push(`find-${link.asked}`);
            Expect.expect("and is asked once more a minute from its making",
                link.asked === boundFrom + 2 && borrower.typedAsks.mark.again
                    && borrower.typedAwaits(move, "lunch"),
                JSON.stringify([link.asked - boundFrom, borrower.typedAsks.mark]));
            // Of the answers to words asked again, the first to come is taken, whichever
            // ask's it is, and the rest are let go unsaid, the last ask's too: said as
            // dropped, it told whoever waits that words answered went unanswered.
            link.awaited[lunches[1]]({ id: lunches[1], keys: [], rows: {} });
            Expect.expect("the answer to an ask given up on inside a row is taken as it comes",
                borrower.typing.words === "lunch" && borrower.typedAsking === ""
                    && borrower.typedAsks.mark === null && !borrower.typedAwaits(move, "lunch"),
                JSON.stringify([borrower.typing.words, borrower.typedAsking,
                    borrower.typedAsks.mark]));
            [lunches[2], lunches[0]].forEach(ask => link.awaited[ask]({ id: ask, keys: ["x"] }));
            Expect.expect("and the answers after it are let go, said by nothing",
                dropped === 0 && borrower.typing.keys.length === 0
                    && link.asked === boundFrom + 2,
                JSON.stringify([dropped, borrower.typing, link.asked - boundFrom]));
            // What's typed inside a row says whether it waits on the daemon,
            // asking it as typedIn does, so a place can have the launcher
            // hold a key's list for the answer, as Emoji does in a group.
            const awaitedFrom = link.asked;
            Expect.expect("words typed inside a row wait on the daemon, asked as they're weighed",
                borrower.typedAwaits(move, "dinner") && link.asked === awaitedFrom + 1,
                link.asked - awaitedFrom);
            Expect.expect("and weighed again, wait still and aren't asked twice",
                borrower.typedAwaits(move, "dinner") && link.asked === awaitedFrom + 1,
                link.asked - awaitedFrom);
            const dinner = `find-${link.asked}`;
            link.awaited[dinner]({ id: dinner, keys: [], rows: {} });
            Expect.expect("answered, they wait on nothing and aren't asked again",
                !borrower.typedAwaits(move, "dinner") && link.asked === awaitedFrom + 1,
                JSON.stringify([borrower.typedAsking, link.asked - awaitedFrom]));
            // Words typed over while asked: their answer tells of no rows
            // changed, so it ends no hold the launcher keeps for the words
            // typed on, which rests on typedAnswered's order alone. Typed
            // back to words already answered, those wait on nothing and
            // the ask typed over is let go: taken, its rows stood as the
            // answered words' own, which were then asked a second time.
            let toldOf = 0;
            const counted = () => {
                toldOf += 1;
            };
            borrower.searched.connect(counted);
            borrower.typedAwaits(move, "supper");
            const supper = `find-${link.asked}`;
            borrower.typedAwaits(move, "suppers");
            const suppers = `find-${link.asked}`;
            link.awaited[supper]({ id: supper, keys: [], rows: {} });
            Expect.expect("an answer to words typed over tells of no rows changed",
                toldOf === 0 && borrower.typedAsking === `${move}\nsuppers`,
                JSON.stringify([toldOf, borrower.typedAsking]));
            Expect.expect("nor is it said as dropped, the answer to the ask after still to come",
                dropped === 0, dropped);
            Expect.expect("typed back to words already answered, they wait on nothing, unasked",
                !borrower.typedAwaits(move, "dinner") && link.asked === awaitedFrom + 3,
                link.asked - awaitedFrom);
            Expect.expect("which says nothing till the ask let go is answered", dropped === 0,
                dropped);
            link.awaited[suppers]({ id: suppers, keys: [], rows: {} });
            Expect.expect("and the answer to the words typed over is let go, those answered kept",
                toldOf === 0 && borrower.typing.words === "dinner"
                    && !borrower.typedAwaits(move, "dinner") && link.asked === awaitedFrom + 3,
                JSON.stringify([toldOf, borrower.typing.words, link.asked - awaitedFrom]));
            Expect.expect("which is said as an answer come and dropped",
                dropped === 1 && cameLast === true, JSON.stringify([dropped, cameLast]));
            borrower.typedAwaits(move, "tea");
            const tea = `find-${link.asked}`;
            link.awaited[tea]({ id: tea, keys: [], rows: {} });
            Expect.expect("while an answer to the words typed now tells of its rows, once",
                toldOf === 1 && borrower.typing.words === "tea" && borrower.typedAsking === "",
                JSON.stringify([toldOf, borrower.typing.words, borrower.typedAsking]));
            // The words answered listed again while the next key's are asked, as a refresh
            // or a late answer's take-in lists them inside that key's hold, let nothing go:
            // only a key types back. Let go there, the held key's answer was dropped, the
            // key listed without it and its words asked again.
            borrower.typedIn(move, "tea");
            borrower.typedAwaits(move, "teas");
            const teas = `find-${link.asked}`;
            borrower.typedIn(move, "tea");
            link.awaited[teas]({ id: teas, keys: [], rows: {} });
            Expect.expect("the words answered, listed again, let the next key's ask stand",
                toldOf === 2 && borrower.typing.words === "teas" && link.asked === awaitedFrom + 5
                    && dropped === 1,
                JSON.stringify([toldOf, borrower.typing.words, link.asked - awaitedFrom, dropped]));
            // A key that wasn't weighed, as one Return follows isn't, types back by its
            // listing: other words than those last listed.
            borrower.typedIn(move, "teas");
            borrower.typedIn(move, "teaset");
            const teaset = `find-${link.asked}`;
            borrower.typedIn(move, "teas");
            link.awaited[teaset]({ id: teaset, keys: [], rows: {} });
            Expect.expect("and words listed after others were, typed back to, let the ask go",
                toldOf === 2 && borrower.typing.words === "teas" && borrower.typedAsking === ""
                    && link.asked === awaitedFrom + 6 && dropped === 2,
                JSON.stringify([toldOf, borrower.typing.words, link.asked - awaitedFrom, dropped]));
            // A key weighed types back whatever was last listed: a letter held is never
            // listed, so Backspace inside its hold weighs the very words last listed.
            borrower.typedAwaits(move, "teasp");
            const teasp = `find-${link.asked}`;
            const weighedBack = borrower.typedAwaits(move, "teas");
            link.awaited[teasp]({ id: teasp, keys: [], rows: {} });
            Expect.expect("a key weighed back to the words last listed lets the ask go too",
                !weighedBack && toldOf === 2 && borrower.typing.words === "teas"
                    && borrower.typedAsking === "" && link.asked === awaitedFrom + 7
                    && dropped === 3,
                JSON.stringify([weighedBack, toldOf, borrower.typing.words, borrower.typedAsking,
                    link.asked - awaitedFrom, dropped]));
            // Words never answered, as a slow daemon leaves a key whose hold ran out, listed
            // again inside the next key's hold ask nothing over that key's ask: asked there,
            // they took its place and its answer was dropped. With nothing asked, they're
            // asked, as after the rows changed.
            borrower.typedIn(move, "teapot");
            borrower.typedAwaits(move, "teapots");
            const teapots = `find-${link.asked}`;
            // The key's time is set to a moment no clock gives, so a stamp is told from none.
            borrower.typedAt = 1;
            borrower.typedIn(move, "teapot");
            const askedOver = borrower.typedAsking;
            const timedOver = borrower.typedAt;
            link.awaited[teapots]({ id: teapots, keys: [], rows: {} });
            Expect.expect("words never answered, listed again, ask nothing over the next key's",
                askedOver === `${move}\nteapots` && toldOf === 3
                    && borrower.typing.words === "teapots" && link.asked === awaitedFrom + 9,
                JSON.stringify([askedOver, toldOf, borrower.typing.words,
                    link.asked - awaitedFrom]));
            Expect.expect("nor stamp that key's time over", timedOver === 1, timedOver);
            borrower.typedIn(move, "teapot");
            Expect.expect("and are asked once listed again with nothing asked",
                borrower.typedAsking === `${move}\nteapot` && link.asked === awaitedFrom + 10,
                JSON.stringify([borrower.typedAsking, link.asked - awaitedFrom]));
            // Each read of the key's time above wants it left alone, which a copy that
            // never stamps it gives too (a council, 2026-12-09).
            Expect.expect("and that ask stamps its key's time", borrower.typedAt !== 1,
                borrower.typedAt);
            const teapot = `find-${link.asked}`;
            link.awaited[teapot]({ id: teapot, keys: [], rows: {} });
            // A key's listing of other words, unweighed as Code's keys are and one Return
            // follows is, asks over an ask that still stands: held back till that ask was
            // answered, such a key was asked a round trip behind.
            borrower.typedIn(move, "kettle");
            const kettle = `find-${link.asked}`;
            borrower.typedIn(move, "kettles");
            const kettles = `find-${link.asked}`;
            const askedOn = borrower.typedAsking;
            link.awaited[kettle]({ id: kettle, keys: [], rows: {} });
            link.awaited[kettles]({ id: kettles, keys: [], rows: {} });
            Expect.expect("a key's listing of other words asks over an ask that still stands",
                askedOn === `${move}\nkettles` && borrower.typing.words === "kettles"
                    && link.asked === awaitedFrom + 12 && toldOf === 5 && dropped === 3,
                JSON.stringify([askedOn, borrower.typing.words, link.asked - awaitedFrom, toldOf,
                    dropped]));
            // Words the daemon refused aren't answered: typed back to, the ask typed over
            // stands, and its answer coming is what has them asked again.
            borrower.typedAwaits(move, "soon");
            const soon = `find-${link.asked}`;
            link.awaited[soon]({ id: soon, error: { code: "unknown-ask", message: "no" } });
            borrower.typedAwaits(move, "sooner");
            const sooner = `find-${link.asked}`;
            borrower.typedAwaits(move, "soon");
            const askKept = borrower.typedAsking;
            link.awaited[sooner]({ id: sooner, keys: [], rows: {} });
            Expect.expect("typed back to words refused, the ask typed over stands and is taken",
                askKept === `${move}\nsooner` && borrower.typing.words === "sooner"
                    && !borrower.typing.refused && link.asked === awaitedFrom + 14
                    && dropped === 3,
                JSON.stringify([askKept, borrower.typing, link.asked - awaitedFrom, dropped]));
            Expect.expect("and the words refused are asked again once listed",
                borrower.typedIn(move, "soon") !== null && link.asked === awaitedFrom + 15
                    && borrower.typedAsking === `${move}\nsoon`,
                JSON.stringify([borrower.typedAsking, link.asked - awaitedFrom]));
            // An ask let go that the daemon went from, as its going answers each with
            // nothing, is said as no answer come.
            borrower.typedAwaits(move, "soonest");
            const soonest = `find-${link.asked}`;
            borrower.typedAwaits(move, "sooner");
            link.awaited[soonest](null);
            Expect.expect("an ask let go that the daemon went from is said as not come",
                dropped === 4 && cameLast === false && link.asked === awaitedFrom + 16,
                JSON.stringify([dropped, cameLast, link.asked - awaitedFrom]));
            // An ask still awaited that the daemon went from is said as left unanswered
            // (leftUnanswered), and before its rows are said changed, which lists the words
            // as refused: said after, whoever marked a key as waiting took `searched` as an
            // answer come, and the daemon's going was journalled as one come late.
            let ends = [];
            const leftSaid = () => {
                ends = ends.concat(["left"]);
            };
            const rowsSaid = () => {
                ends = ends.concat(["searched"]);
            };
            borrower.leftUnanswered.connect(leftSaid);
            borrower.searched.connect(rowsSaid);
            borrower.typedAwaits(move, "soonish");
            const soonish = `find-${link.asked}`;
            link.awaited[soonish](null);
            Expect.expect("an ask awaited that the daemon went from is said left, then its rows",
                JSON.stringify(ends) === '["left","searched"]' && dropped === 4
                    && borrower.typing.refused && link.asked === awaitedFrom + 17,
                JSON.stringify([ends, dropped, borrower.typing, link.asked - awaitedFrom]));
            // One typed over says nothing as the daemon goes from it, the ask after still to
            // end, and one answered was never left.
            ends = [];
            borrower.typedAwaits(move, "soonishe");
            const soonishe = `find-${link.asked}`;
            borrower.typedAwaits(move, "soonisher");
            const soonisher = `find-${link.asked}`;
            link.awaited[soonishe](null);
            Expect.expect("an ask typed over that the daemon went from is said by nothing",
                ends.length === 0 && dropped === 4, JSON.stringify([ends, dropped]));
            link.awaited[soonisher]({ id: soonisher, keys: [], rows: {} });
            Expect.expect("and one answered tells of its rows alone",
                JSON.stringify(ends) === '["searched"]' && link.asked === awaitedFrom + 19,
                JSON.stringify([ends, link.asked - awaitedFrom]));
            // A daemon that refuses, answering with an error, leaves its ask as unanswered
            // as one that went, inside a row and in the search: taken as an answer come,
            // its refusal was journalled as one come late.
            const no = { code: "unknown-ask", message: "no" };
            // The refusal after a hello and the second refusing's are each said in words
            // of their own length, which the journal's line gives, so the script reading
            // the lines tells each from the first refusing's two: counted as one, a line
            // said twice and one unsaid were the four wanted (a council, 2026-12-09).
            const noStill = { code: "unknown-ask", message: "still no" };
            const noYet = { code: "unknown-ask", message: "not yet" };
            ends = [];
            borrower.typedAwaits(move, "soonishest");
            const refusedIn = `find-${link.asked}`;
            link.awaited[refusedIn]({ id: refusedIn, error: no });
            Expect.expect("an ask awaited that the daemon refused is said left, then its rows",
                JSON.stringify(ends) === '["left","searched"]' && borrower.typing.refused,
                JSON.stringify([ends, borrower.typing]));
            ends = [];
            borrower.search("refuser");
            const refusedOf = `find-${link.asked}`;
            link.awaited[refusedOf]({ id: refusedOf, error: no });
            Expect.expect("and so is a search it refused",
                JSON.stringify(ends) === '["left","searched"]' && borrower.searchless
                    && link.asked === awaitedFrom + 21,
                JSON.stringify([ends, borrower.searchless, link.asked - awaitedFrom]));
            // The refusing's beginning is the launcher's own stamp, made at this first
            // refusal. It's aged 42 s here and written by no case again till an answer
            // ends it, so the four refusals after it go on from it and the journal's
            // lines say how long it stood by it. Every case wrote the beginning by hand
            // after the refusing's last refusal, so the stamping could go, or be made at
            // each refusal, and every check stay green (a council, 2026-12-09). The flag
            // is cleared by hand below with the beginning left standing, which is how a
            // hello leaves the two.
            const stampedBy = Date.now() - borrower.searchlessFrom;
            borrower.searchlessFrom -= 42000;
            const began = borrower.searchlessFrom;
            Expect.expect("a refusing is stamped as it begins",
                stampedBy >= 0 && stampedBy < 5000, stampedBy);
            borrower.searchless = false;
            // Refused, the words are on their way no longer: kept so, they were asked of
            // nobody once the daemon was asked again.
            borrower.search("refuser");
            Expect.expect("and words refused are asked again once the daemon is asked anything",
                link.asked === awaitedFrom + 22, link.asked - awaitedFrom);
            // A refusal of an ask let go, its words typed back from to ones answered, is
            // no answer come either: said as one, it ended a key's mark as answered late,
            // where the notices say theirs left (a council, 2026-12-09).
            borrower.typedAwaits(move, "late");
            const lateAsk = `find-${link.asked}`;
            link.awaited[lateAsk]({ id: lateAsk, keys: [], rows: {} });
            borrower.typedAwaits(move, "later");
            const laterAsk = `find-${link.asked}`;
            borrower.typedAwaits(move, "late");
            ends = [];
            link.awaited[laterAsk]({ id: laterAsk, error: no });
            Expect.expect("an ask let go that the daemon refused is said dropped, as not come",
                dropped === 5 && cameLast === false && ends.length === 0
                    && link.asked === awaitedFrom + 24,
                JSON.stringify([dropped, cameLast, ends, link.asked - awaitedFrom]));
            // A search's refusal to words typed over says nothing, as one that never came
            // does, the ask made after still to end: said as searched, Emoji took it as an
            // answer found and a key listed without it was called late (the same council).
            borrower.search("refus");
            const refusOf = `find-${link.asked}`;
            borrower.search("refuse");
            const refuseOf = `find-${link.asked}`;
            link.awaited[refusOf]({ id: refusOf, error: no });
            Expect.expect("a search typed over that the daemon refused is said by nothing",
                ends.length === 0 && borrower.searchless && borrower.asking === "refuse",
                JSON.stringify([ends, borrower.searchless, borrower.asking]));
            link.awaited[refuseOf]({ id: refuseOf, error: no });
            Expect.expect("and the one asked after it, refused, is said left, then its rows",
                JSON.stringify(ends) === '["left","searched"]'
                    && link.asked === awaitedFrom + 26,
                JSON.stringify([ends, link.asked - awaitedFrom]));
            // A daemon that refused is left unasked for a minute from its refusal. A stamp
            // ahead of the clock, as one is once the clock is set back, reads as the minute
            // gone: weighed by the stamp alone, the daemon went unasked for the minute and
            // however far the clock had stepped (a council, 2026-12-09). The minute runs
            // out by the clock, too: a refusal a second short of it still leaves the daemon
            // unasked, and one just past it is asked. No case aged a refusal, so the
            // minute's far end could go and every check stay green (a later council, the
            // same day). Refused, that ask begins another minute, as the one below does.
            borrower.searchlessAt = Date.now() - borrower.searchlessFor + 1000;
            borrower.search("refusing");
            const shortOf = link.asked === awaitedFrom + 26;
            borrower.searchlessAt = Date.now() - borrower.searchlessFor - 1;
            borrower.search("refusing");
            Expect.expect("a refusal a second short of its minute leaves the daemon unasked, "
                + "and one just past it is asked",
                shortOf && link.asked === awaitedFrom + 27,
                JSON.stringify([shortOf, link.asked - awaitedFrom]));
            const pastOf = `find-${link.asked}`;
            link.awaited[pastOf]({ id: pastOf, error: no });
            borrower.search("refused");
            const heldUnasked = link.asked === awaitedFrom + 27;
            borrower.searchlessAt = Date.now() + 3600000;
            borrower.search("refused");
            Expect.expect("a daemon that refused is left unasked inside its minute, and "
                + "asked where its stamp is ahead of the clock",
                heldUnasked && link.asked === awaitedFrom + 28,
                JSON.stringify([heldUnasked, link.asked - awaitedFrom]));
            // Refused again past its minute, it's left unasked for another: stamped by the
            // first refusal alone, one refusing for good was asked at every key from then.
            const aheadOf = `find-${link.asked}`;
            link.awaited[aheadOf]({ id: aheadOf, error: no });
            borrower.search("refusedly");
            Expect.expect("a refusal past the minute begins another",
                borrower.searchless && link.asked === awaitedFrom + 28,
                JSON.stringify([borrower.searchless, link.asked - awaitedFrom]));
            // A daemon's hello ends the minute: one put in a refusing daemon's place by a
            // switch was left unasked for the rest of the old one's minute, and for good by
            // a place that asked nothing while it was searchless. Its hello says the daemon
            // stands as it did, so no later case finds it changed. The refusing stands from
            // its first refusal still, four refusals on, the launcher's own stamp aged 42 s
            // there, so the journal's line for its end, and the one for the answer after
            // it, say how long it stood by when it began: the script reading them wants
            // 42 or 43 s, where any number passed (the later council).
            Expect.expect("a refusing goes on from its first refusal, each one after it refused",
                borrower.searchlessFrom === began, borrower.searchlessFrom - began);
            // Aged anew here, beside the hellos and the answer that say its lines, as the
            // notices' case ages its own: aged the once, some ninety lines back, a
            // builder stalled a second and a half between had a line read 44 s and the
            // script fail as a miscount. That the stamp was made, and stood, the expects
            // before this hold; the lines hold that they're told by it (a council,
            // 2026-12-09).
            borrower.searchlessFrom = Date.now() - 42000;
            const stoodFrom = borrower.searchlessFrom;
            const stood = { state: link.state, sources: link.sources, offered: link.offered };
            const hello = () => link.said(JSON.stringify(
                { id: "hello", state: stood.state, sources: stood.sources, kinds: stood.offered }));
            hello();
            // A second hello with nothing asked between, the refusing standing and the
            // daemon held as refusing no longer, says nothing more and moves nothing: a
            // daemon reconnecting over and over with the launcher shut said it was asked
            // again at every one, and no case said hello twice (a council, 2026-12-09).
            // The script counts the hellos said.
            hello();
            const greetedAsks = !borrower.searchless && link.asked === awaitedFrom + 28
                && borrower.searchlessFrom === stoodFrom;
            borrower.search("refusedly");
            Expect.expect("a daemon's hello ends the minute, and the next search asks it",
                greetedAsks && link.asked === awaitedFrom + 29,
                JSON.stringify([greetedAsks, borrower.searchless, link.asked - awaitedFrom,
                    borrower.searchlessFrom - stoodFrom]));
            // A hello has the daemon asked and ends no refusing: whoever is there says it,
            // the same daemon come back as readily as a new one. Refusing still, it's said
            // so again and the refusing goes on from when it first began: ended at the
            // hello, the journal told of a mending that hadn't happened and counted the
            // next refusing from the hello (a council, 2026-12-09).
            const greetedOf = `find-${link.asked}`;
            link.awaited[greetedOf]({ id: greetedOf, error: noStill });
            Expect.expect("a refusal after a hello goes on from when the refusing began",
                borrower.searchless && borrower.searchlessFrom === stoodFrom,
                JSON.stringify([borrower.searchless, borrower.searchlessFrom - stoodFrom]));
            // An answer come ends the refusing, and says so though a hello had the daemon
            // asked and it's held as refusing no longer.
            hello();
            borrower.search("refusedly");
            const answeredOf = `find-${link.asked}`;
            link.awaited[answeredOf]({ id: answeredOf, words: "refusedly", keys: [] });
            Expect.expect("and an answer come ends it, a hello before it or none",
                !borrower.searchless && borrower.searchlessFrom === 0
                    && link.asked === awaitedFrom + 30,
                JSON.stringify([borrower.searchless, borrower.searchlessFrom,
                    link.asked - awaitedFrom]));
            // Its minute out, a refusing daemon is asked with no hello before, and its
            // answer ends the refusing and has it held as refusing no longer. Every
            // answer to a refusing daemon here came after a hello, which had it held so
            // already, so nothing held the stamp cleared by the answer's own clearing,
            // nor its line in the journal: the Quests' case holds the flag alone
            // (modules/quickshell/tests/quests.qml). With the clearing gone, a daemon
            // mended with no reconnection went unasked from then by each place that
            // reads `searchless` alone (a council, 2026-12-09). The refusing is the
            // launcher's own, begun by a refusal and aged 42 s for the script.
            borrower.search("mended");
            const mendingOf = `find-${link.asked}`;
            link.awaited[mendingOf]({ id: mendingOf, error: noYet });
            borrower.searchlessFrom -= 42000;
            borrower.searchlessAt = Date.now() - borrower.searchlessFor - 1;
            borrower.search("mended");
            const heldTill = borrower.searchless;
            const mendedOf = `find-${link.asked}`;
            link.awaited[mendedOf]({ id: mendedOf, words: "mended", keys: [] });
            Expect.expect("an answer to a refusing daemon asked once its minute is out ends "
                + "the refusing, no hello before it",
                heldTill && !borrower.searchless && borrower.searchlessFrom === 0
                    && link.asked === awaitedFrom + 32,
                JSON.stringify([heldTill, borrower.searchless, borrower.searchlessFrom,
                    link.asked - awaitedFrom]));
            // Words a refusing daemon was left unasked of are asked at its hello, while
            // their rows are drawn: the hello ended the unasked minute and nothing more,
            // so a place's head said it was searched again over rows the place had matched
            // by itself, till the next key (a council, 2026-12-09). Searched with the rows
            // undrawn, as a find from a terminal searches them, nobody reads them and
            // nothing is asked, nor once the search has ended. They're the words searched
            // last, so they're asked before older words' finding, and words typed back
            // from to ones found are left unasked no longer. Each refusing is set to have
            // begun 42 s back, for the script reading the journal's lines.
            // What a hello asks, and how often, once the daemon refuses and `searches` runs.
            const helloAsks = searches => {
                borrower.searchless = true;
                borrower.searchlessAt = Date.now();
                borrower.searchlessFrom = Date.now() - 42000;
                searches();
                const from = link.asked;
                hello();
                return `${link.asked - from} ${borrower.asking}`;
            };
            const answers = words => {
                const id = `find-${link.asked}`;
                link.awaited[id]({ id: id, words: words, keys: [] });
            };
            const undrawn = helloAsks(() => borrower.search("unaskedly"));
            borrower.drawn = true;
            const over = helloAsks(() => {
                borrower.search("unaskedly");
                borrower.ended();
            });
            Expect.expect("a hello asks nothing of words a refusing daemon was left unasked "
                + "of with the rows undrawn, or once the search ended",
                undrawn === "0 " && over === "0 ", JSON.stringify([undrawn, over]));
            borrower.search("foundly");
            answers("foundly");
            const last = helloAsks(() => borrower.search("unaskedly"));
            ends = [];
            answers("unaskedly");
            Expect.expect("a hello asks the words left unasked, their rows drawn, before any "
                + "found, and the answer tells of the rows and ends the refusing",
                last === "1 unaskedly" && JSON.stringify(ends) === '["searched"]'
                    && !borrower.searchless && borrower.searchlessFrom === 0,
                JSON.stringify([last, ends, borrower.searchless, borrower.searchlessFrom]));
            const back = helloAsks(() => {
                borrower.search("unaskedlier");
                borrower.search("unaskedly");
            });
            answers("unaskedly");
            Expect.expect("words typed back from to ones found aren't the ones a hello asks",
                back === "1 unaskedly" && link.asked === awaitedFrom + 35,
                JSON.stringify([back, link.asked - awaitedFrom]));
            borrower.drawn = false;
            borrower.searched.disconnect(rowsSaid);
            borrower.typedDropped.disconnect(gone);
            borrower.ended();
            link.wire = null;
            // With no daemon to ask, the link answers at once, with nothing, and
            // that answer says the rows changed: weighed there, it said so from
            // inside the launcher's choice of whether to hold the key.
            toldOf = 0;
            Expect.expect("with no daemon to ask, words typed inside a row wait on nothing",
                !borrower.typedAwaits(move, "lunches"), borrower.typedAsking);
            borrower.searched.disconnect(counted);
            Expect.expect("and weighing them asks nothing and tells of no rows changed",
                link.asked === awaitedFrom + 35 && toldOf === 0 && borrower.typedAsking === "",
                JSON.stringify([link.asked - awaitedFrom, toldOf, borrower.typedAsking]));
            // An ask the link refuses at once, its wire gone, was never out: nobody waits
            // on it, and nothing is said left, or it was said from inside the launcher's
            // own weighing and listing at every key typed while the daemon was down. Each
            // ask is shown made and ended there: the words inside the row read as refused,
            // and the search's, its rows drawn, are kept to ask again (`lost`).
            ends = [];
            borrower.typedIn(move, "lunches");
            borrower.drawn = true;
            borrower.search("roadless");
            Expect.expect("an ask the link refuses at once is said left by neither",
                ends.length === 0 && borrower.asking === "" && borrower.typedAsking === ""
                    && borrower.typing.words === "lunches" && borrower.typing.refused
                    && borrower.lost?.words === "roadless",
                JSON.stringify([ends, borrower.asking, borrower.typedAsking, borrower.typing,
                    borrower.lost]));
            borrower.leftUnanswered.disconnect(leftSaid);
            // One the daemon couldn't answer, gone or not yet there, is
            // asked again once it says hello, since nothing else asks it
            // till the next key, while its rows are drawn; one whose search
            // ended or whose words were typed over since isn't.
            borrower.drawn = true;
            borrower.search("road");
            Expect.expect("asked of no daemon, it's answered with nothing",
                borrower.asking === "" && borrower.found.words === null,
                JSON.stringify([borrower.asking, borrower.found.words]));
            link.wire = { write: line => {}, flush: () => {} };
            // The daemon before was refusing as this one says hello: it's held as refusing
            // no longer before what was lost is asked again, or, held so still inside its
            // minute, the one come was left unasked of it (the later council; only the
            // code's comment held that order). Its answer below ends the refusing.
            borrower.searchless = true;
            borrower.searchlessAt = Date.now();
            borrower.searchlessFrom = Date.now() - 42000;
            const greeted = link.asked;
            hello();
            // With it, the words a row's daemon couldn't answer, typed before the rows were
            // drawn and so never kept as lost: refused, they're still what the row lists.
            Expect.expect("and is asked again once the daemon says hello, as are the words a "
                + "row's daemon couldn't answer",
                link.asked === greeted + 2 && borrower.asking === "road"
                    && borrower.typedAsking === `${move}\nlunches` && !borrower.searchless,
                JSON.stringify([link.asked - greeted, borrower.asking, borrower.typedAsking,
                    borrower.searchless]));
            const again = `find-${link.asked}`;
            link.awaited[again]({ id: again, words: "road", keys: ["row:calendar:own"] });
            Expect.expect("its answer taken", borrower.found.words === "road",
                borrower.found.words);
            // Answered once asked again, its words are asked as any are once rows moving under
            // them let the answer go; only words lost again after it wait for the next key.
            borrower.letFoundGo();
            const unheld = link.asked;
            borrower.search("road");
            Expect.expect("answered once asked again, its words are asked anew",
                link.asked === unheld + 1, link.asked - unheld);
            // SearchStands.js reads each part off the rows and their link by name, so one
            // renamed there would read as nothing rather than throw. Asked and unanswered
            // on a wired link, each part reads as something a missing name wouldn't give.
            const state = borrower.searchState();
            const named = ["asking", "reasked", "lostTwice", "foundWords", "keysHeld", "foundAll",
                "lost", "typedAsking", "typedReasked", "typedLost", "ended", "searchless", "asked",
                "awaiting", "wire", "heard"];
            Expect.expect("a real place's search says each of its sixteen parts, none left unsaid",
                JSON.stringify(Object.keys(state)) === JSON.stringify(named)
                    && named.every(part => state[part] !== undefined)
                    && state.asking === "road" && state.asked === link.asked
                    && state.awaiting.includes(`find-${link.asked}`) && state.wire === true
                    && state.heard === link.linesHeard && typeof state.heard === "number",
                JSON.stringify(state));
            // Its answer let go of what was asked again, so lost now, it waits for the next
            // hello as any lost search does rather than being held back as lost twice.
            link.gone();
            Expect.expect("lost after its answer, it waits for the hello as any lost search does",
                borrower.searchState().lost === "road" && borrower.lostTwice === "",
                JSON.stringify(borrower.searchState()));
            link.wire = { write: line => {}, flush: () => {} };
            const regained = link.asked;
            hello();
            Expect.expect("and is asked once it says hello",
                link.asked === regained + 1 && borrower.asking === "road",
                JSON.stringify([link.asked - regained, borrower.asking]));
            const roadAgain = `find-${link.asked}`;
            link.awaited[roadAgain]({ id: roadAgain, words: "road", keys: ["row:calendar:own"] });
            const unasked = (what, set) => {
                link.wire = null;
                set();
                link.wire = { write: line => {}, flush: () => {} };
                const before = link.asked;
                hello();
                Expect.expect(what, link.asked === before, link.asked - before);
            };
            // Typed back from to words whose answer is held, the lost ones are let go: what
            // the hello asks is the words found, once, as it asks any found with rows drawn.
            link.wire = null;
            borrower.search("roads");
            borrower.search("road");
            link.wire = { write: line => {}, flush: () => {} };
            const typedBackFrom = link.asked;
            hello();
            Expect.expect("one typed back from to words whose answer is held is asked as the "
                + "words found, never as the lost ones",
                link.asked === typedBackFrom + 1 && borrower.asking === "road",
                JSON.stringify([link.asked - typedBackFrom, borrower.asking]));
            const roadFound = `find-${link.asked}`;
            link.awaited[roadFound]({ id: roadFound, words: "road", keys: ["row:calendar:own"] });
            unasked("one whose search ended isn't asked again", () => {
                borrower.search("rows");
                borrower.ended();
            });
            unasked("one whose rows went undrawn isn't asked again", () => {
                borrower.search("rows");
                borrower.drawn = false;
            });
            unasked("nor one lost while they're undrawn", () => borrower.search("rides"));
            // A connection that goes with the search asked loses it to be
            // asked again, and a line that isn't JSON is said once a
            // connection: two here and one after it goes again are said
            // twice in the log, which checks/documents.nix counts.
            borrower.drawn = true;
            // The search's ask says nothing else as it ends unanswered, so it's said as left
            // (leftUnanswered), once, for the words asked last: unsaid, a key held for it ran
            // out its bound and was marked late till the daemon next answered anything.
            let searchLeft = 0;
            const searchLeftSaid = () => {
                searchLeft += 1;
            };
            borrower.leftUnanswered.connect(searchLeftSaid);
            borrower.search("rid");
            borrower.search("ride");
            link.gone();
            Expect.expect("a connection gone with the search asked, it waits for the next",
                borrower.asking === "" && borrower.searchState().lost === "ride",
                JSON.stringify(borrower.searchState()));
            Expect.expect("and is said as left unanswered, once, the words typed over unsaid",
                searchLeft === 1, searchLeft);
            link.said("{\"id\": \"find-");
            link.said("{\"id\": \"find-");
            Expect.expect("a line that isn't JSON is said", link.unreadSaid, "");
            link.wire = { write: line => {}, flush: () => {} };
            const regreeted = link.asked;
            hello();
            Expect.expect("and the search is asked once it's back",
                link.asked === regreeted + 1 && borrower.asking === "ride",
                JSON.stringify([link.asked - regreeted, borrower.asking]));
            link.gone();
            Expect.expect("gone again, the next line that isn't JSON is said too",
                !link.unreadSaid, "");
            Expect.expect("and the search lost again is said as left again", searchLeft === 2,
                searchLeft);
            borrower.leftUnanswered.disconnect(searchLeftSaid);
            link.said("{\"id\": \"find-");
            // Lost again once it was asked again, it waits for the next key, so a search that
            // is what takes the daemon down isn't asked at every restart till systemd gives up.
            link.wire = { write: line => {}, flush: () => {} };
            const restarted = link.asked;
            hello();
            Expect.expect("lost again after it was asked again, it isn't asked a third time",
                link.asked === restarted && borrower.searchState().lost === null,
                JSON.stringify([link.asked - restarted, borrower.searchState()]));
            borrower.search("ride");
            Expect.expect("nor by a refresh of what's typed",
                link.asked === restarted && borrower.asking === "",
                JSON.stringify([link.asked - restarted, borrower.asking]));
            borrower.search("rid");
            borrower.search("ride");
            link.gone();
            link.wire = { write: line => {}, flush: () => {} };
            const retyped = link.asked;
            hello();
            Expect.expect("while typed again, it's asked again once more",
                link.asked === retyped + 1 && borrower.asking === "ride",
                JSON.stringify([link.asked - retyped, borrower.asking]));
            // Held back once lost twice, its words searched after the search ends, or after the
            // rows go undrawn and are drawn again, are a new search: lost, they're asked again
            // once the daemon says hello, as any are.
            const anewOnce = (what, renew) => {
                link.gone();
                Expect.expect(`${what}: lost twice first`, borrower.lostTwice === "ride",
                    JSON.stringify(borrower.searchState()));
                renew();
                Expect.expect(`${what}, nothing is held back or was asked again`,
                    borrower.lostTwice === "" && borrower.reasked === "",
                    JSON.stringify(borrower.searchState()));
                link.wire = { write: line => {}, flush: () => {} };
                const renewed = link.asked;
                borrower.search("ride");
                Expect.expect(`${what}, its words are asked`, link.asked === renewed + 1,
                    link.asked - renewed);
                link.gone();
                Expect.expect(`${what}, lost, they wait for the hello`,
                    borrower.searchState().lost === "ride", JSON.stringify(borrower.searchState()));
                link.wire = { write: line => {}, flush: () => {} };
                const rehello = link.asked;
                hello();
                Expect.expect(`${what}, and are asked once it says hello`,
                    link.asked === rehello + 1 && borrower.asking === "ride",
                    JSON.stringify([link.asked - rehello, borrower.asking]));
            };
            anewOnce("once the search ended", () => borrower.ended());
            anewOnce("once the rows went undrawn and came back", () => {
                borrower.drawn = false;
                borrower.drawn = true;
            });
            // What's typed inside a row, lost as the daemon goes, is asked again once it says
            // hello, as the search is, since no refresh asks words already answered, even with
            // nothing: an Emoji group said it couldn't answer till the next key. Lost again once
            // asked again, it's left for the next key; typed again, it's asked again once more.
            borrower.ended();
            link.wire = null;
            const typedState = () => JSON.stringify([borrower.typedLost, borrower.typedReasked,
                borrower.typedAsking, borrower.typing.words, borrower.typing.refused]);
            const typedLost = words => borrower.typedLost?.within === move
                && borrower.typedLost?.words === words;
            Expect.expect("what's typed in a row, lost, says it can't answer",
                borrower.typedIn(move, "thu 3") === null && typedLost("thu 3"), typedState());
            link.wire = { write: line => {}, flush: () => {} };
            const typedGreeted = link.asked;
            Expect.expect("and isn't asked again by a refresh",
                borrower.typedIn(move, "thu 3") === null && link.asked === typedGreeted,
                link.asked - typedGreeted);
            // Its key as long ago as a daemon's restart, so asking again anew would be seen.
            borrower.typedAt = 1;
            hello();
            Expect.expect("but once the daemon says hello",
                link.asked === typedGreeted + 1 && borrower.typedAsking === `${move}\nthu 3`,
                typedState());
            Expect.expect("still timed from its key", borrower.typedAt === 1, borrower.typedAt);
            const typedAgainAsk = `find-${link.asked}`;
            link.awaited[typedAgainAsk](Object.assign(answer("thu 3"), { id: typedAgainAsk }));
            Expect.expect("its answer taken, what's typed is the daemon's rows",
                borrower.typedIn(move, "thu 3")?.map(made => made.name).join(", ") === "Thursday",
                typedState());
            link.wire = null;
            borrower.typedIn(move, "thu 4");
            link.wire = { write: line => {}, flush: () => {} };
            hello();
            link.gone();
            link.wire = { write: line => {}, flush: () => {} };
            const typedRestarted = link.asked;
            hello();
            Expect.expect("lost again once asked again, it isn't asked a third time",
                link.asked === typedRestarted && borrower.typedLost === null, typedState());
            Expect.expect("nor by a refresh of what's typed",
                borrower.typedIn(move, "thu 4") === null && link.asked === typedRestarted,
                link.asked - typedRestarted);
            link.wire = null;
            borrower.typedIn(move, "thu");
            borrower.typedIn(move, "thu 4");
            link.wire = { write: line => {}, flush: () => {} };
            const typedRetyped = link.asked;
            hello();
            Expect.expect("while typed again, it's asked again once more",
                link.asked === typedRetyped + 1 && borrower.typedAsking === `${move}\nthu 4`,
                typedState());
            // Each let go before the hello, so each rule is seen to do it, and the hello then
            // asks nothing.
            const typedUnasked = (what, set) => {
                link.wire = null;
                set();
                const kept = borrower.typedLost;
                link.wire = { write: line => {}, flush: () => {} };
                const before = link.asked;
                hello();
                Expect.expect(what, kept === null && link.asked === before, typedState());
            };
            typedUnasked("one typed over since isn't asked again", () => {
                borrower.typedIn(move, "fri");
                link.wire = { write: line => {}, flush: () => {} };
                borrower.typedIn(move, "fri 2");
            });
            Expect.expect("and what's typed over it is still asked",
                borrower.typedAsking === `${move}\nfri 2`, typedState());
            typedUnasked("one whose search ended isn't asked again", () => {
                borrower.typedIn(move, "sat");
                borrower.ended();
            });
            typedUnasked("one whose rows went undrawn isn't asked again", () => {
                borrower.typedIn(move, "sun");
                borrower.drawn = false;
            });
            typedUnasked("nor one lost while they're undrawn", () => borrower.typedIn(move, "mon"));
            // The search and what's typed inside a row, both lost, are both asked at the hello.
            borrower.drawn = true;
            borrower.ended();
            link.wire = null;
            borrower.search("tue");
            borrower.typedIn(move, "wed");
            link.wire = { write: line => {}, flush: () => {} };
            const bothLost = link.asked;
            hello();
            Expect.expect("the search and what's typed in a row, both lost, are both asked again",
                link.asked === bothLost + 2 && borrower.asking === "tue"
                    && borrower.typedAsking === `${move}\nwed`, typedState());
            // What was typed inside a row goes with a closing, as what was found does: Code's
            // files by name are found this way alone, and left, the last opening's answer
            // listed the same words at the next unasked, a file deleted since among them (a
            // council, 2026-12-09). An answer still out at the closing is let go with it.
            borrower.ended();
            const typedNamed = words => borrower.typedIn(move, words)?.map(made => made.name)
                .join(", ");
            // The last ask made answered, as `answer` says it but for what `otherwise` holds.
            const typedAnswers = (words, otherwise) => {
                const id = `find-${link.asked}`;
                link.awaited[id](Object.assign(answer(words), { id }, otherwise));
            };
            borrower.typedIn(move, "thu 5");
            typedAnswers("thu 5", {});
            const listedOpen = typedNamed("thu 5");
            borrower.typedIn(move, "thu 6");
            const outAtShut = `find-${link.asked}`;
            borrower.drawn = false;
            link.awaited[outAtShut](Object.assign(answer("thu 6"), { id: outAtShut }));
            Expect.expect("rows going undrawn let go what was typed inside a row, and an "
                + "answer still out",
                listedOpen === "Thursday" && borrower.typing.words === null
                    && borrower.typedAsking === "", `${listedOpen} ${typedState()}`);
            borrower.drawn = true;
            const reopenedTyped = link.asked;
            const listedAnew = typedNamed("thu 5");
            Expect.expect("so the same words inside the same row are asked at the next opening",
                link.asked === reopenedTyped + 1 && listedAnew === ""
                    && borrower.typedAsking === `${move}\nthu 5`,
                `${link.asked - reopenedTyped} ${listedAnew} ${typedState()}`);
            typedAnswers("thu 5", {});
            // At a hello it's the daemon before's finding, as what was found is, and no
            // refresh asks answered words again: the one come is asked them, the rows
            // standing till its answer takes their place, still timed from their key.
            link.gone();
            link.wire = { write: line => {}, flush: () => {} };
            const typedHello = link.asked;
            borrower.typedAt = 1;
            hello();
            Expect.expect("answered inside a row, its words are asked of a daemon come, the "
                + "rows standing",
                borrower.typedAsking === `${move}\nthu 5` && borrower.typedAt === 1
                    && typedNamed("thu 5") === "Thursday" && link.asked === typedHello + 1,
                `${link.asked - typedHello} ${borrower.typedAt} ${typedState()}`);
            typedAnswers("thu 5", { keys: [] });
            Expect.expect("till its answer takes their place", typedNamed("thu 5") === "",
                typedState());
            // Answered again, they're asked of the next daemon come as well.
            const typedNext = link.asked;
            hello();
            Expect.expect("and are asked of the next one come too",
                link.asked === typedNext + 1 && borrower.typedAsking === `${move}\nthu 5`,
                `${link.asked - typedNext} ${typedState()}`);
            // An ask still out at a hello is the one come's own: it isn't asked over.
            const typedOut = link.asked;
            hello();
            Expect.expect("words still asked inside a row aren't asked over at a hello",
                link.asked === typedOut, link.asked - typedOut);
            typedAnswers("thu 5", {});
            // An answer taken with the rows undrawn is read by nobody: a hello lets it go,
            // and its words are asked as they're next typed.
            borrower.drawn = false;
            borrower.typedIn(move, "thu 7");
            typedAnswers("thu 7", {});
            const typedShut = link.asked;
            const heldShut = borrower.typing.words;
            hello();
            Expect.expect("undrawn, a hello lets go what was typed inside a row and asks nothing",
                heldShut === "thu 7" && borrower.typing.words === null
                    && link.asked === typedShut, `${heldShut} ${typedState()}`);
            borrower.drawn = true;
            borrower.ended();
            borrower.drawn = false;
            link.wire = null;
            standIn.open = false;
            const closed = documents.tally.rows;
            documents.served.turned();
            Expect.expect("shut again, it keeps what it made",
                titles() === "Quarterly Plan, Roadmap, Revised", titles());
            Expect.expect("and makes none", documents.tally.rows === closed,
                documents.tally.rows - closed);
            Qt.callLater(() => Qt.exit(0));
        } catch (failed) {
            Expect.fail(failed.message);
        }
    }
}
