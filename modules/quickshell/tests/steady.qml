// How a list the launcher shows takes a change under it, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-launcher-holds-still-as-it-refreshes` check copies
// modules/quickshell/launcher/Steady.js and PlaceAsked.js beside this file and runs
// `qml -platform offscreen steady.qml`. Each case is a promise Joel leans on
// while a dozen agents change around him: rows keep the order they're shown
// in, and the selection stays on its row.
import QtQuick
import "Steady.js" as Steady
import "PlaceAsked.js" as PlaceAsked

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function rows(said) {
        return said.split(" ").filter(one => one !== "").map(one => {
            const gone = one.endsWith("-");
            const [key, side] = (gone ? one.slice(0, -1) : one).split(":");
            return gone ? { key: key, side: side ?? "", gone: true } : { key: key, side: side ?? "" };
        });
    }

    // Each row as it reads, a row gone marked by a dash after it.
    function read(list) {
        return list.map(row => (row.side === "" ? row.key : `${row.key}:${row.side}`)
            + (row.gone ? "-" : "")).join(" ");
    }

    function run() {
        const failures = [];
        const id = row => row.key;
        // [what, the rows shown, the rows now, how they're shown after]
        const orders = [
            ["nothing changed is as it was", "a b c", "a b c", "a b c"],
            ["a row that would rank first stays where it's shown", "a b c", "c a b", "a b c"],
            ["each row says what it says now", "a:working b c", "c a:waiting b",
                "a:waiting b c"],
            ["a new row comes at the end", "a b", "c a b", "a b c"],
            ["new rows come in their own order", "a", "d c a b", "a d c b"],
            ["a row gone stays where it was, gone", "a b c", "c a", "a b- c"],
            ["and says what it said", "a b:working", "a", "a b:working-"],
            ["everything gone stays, gone", "a b", "", "a- b-"],
            ["a row gone is still gone", "a b-", "a", "a b-"],
            ["a row gone and back is there again", "a b-", "b a", "a b"],
            ["nothing shown takes the rows as they are", "", "b a", "b a"],
            ["rows alike keep their places", "x:1 x:2 y", "y x:3 x:4", "x:3 x:4 y"]
        ];
        for (const [what, shown, now, want] of orders) {
            const got = read(Steady.kept(rows(shown), rows(now), id));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }

        // [what, the rows shown, the rows now, how they're shown while
        // held, how many wait]: in visual, operator-pending or on the
        // command line the rows hold still and a new one waits behind
        // "2 new" until it ends (VKCF3Z's spec), each shown row saying
        // what it says now and one gone staying, as ever.
        const holding = [
            ["nothing new waits for nothing", "a b", "b a", "a b", 0],
            ["a new row waits", "a b", "c a b", "a b", 1],
            ["and two", "a", "d c a", "a", 2],
            ["a row gone stays, gone, a new one waiting", "a b", "c a", "a b-", 1],
            ["each says what it says now", "a:working b", "b a:waiting", "a:waiting b", 0]
        ];
        for (const [what, shown, now, want, waiting] of holding) {
            const held = Steady.held(rows(shown), rows(now), id);
            const got = [read(held.rows), held.waiting];
            if (JSON.stringify(got) !== JSON.stringify([want, waiting]))
                failures.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify([want, waiting])}`);
        }

        // [what, the rows shown, the rows now, what's left once a key makes
        // the list afresh]: Write in Slack's dimmed row, there until Slack
        // answers, stands where it is through the search a step-in makes.
        const forgets = [
            ["a row that left is forgotten", "a b c", "c a", "a c"],
            ["a row its source dims stays where it stands", "a b c", "a b- c", "a b- c"],
            ["and is forgotten once it leaves", "a b- c", "a c", "a c"],
            ["a row that left stays forgotten", "a b c", "a", "a"]
        ];
        for (const [what, shown, now, want] of forgets) {
            const got = read(Steady.forgotten(Steady.kept(rows(shown), rows(now), id)));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }

        // [what, the rows shown, the rows now, where the selection was, what's
        // shown after and where the selection goes]: a share's start takes
        // what left off the screen at once, since its copy names what the
        // share hides (Launcher.qml's untold), and the cursor keeps to its
        // row as a refresh keeps it.
        const forgetsAt = [
            ["a row that left goes, the cursor kept on its row", "a b c", "a c", 2, "a c", 1],
            ["on the row that left, it stays where it stood", "a b c", "a c", 1, "a c", 1],
            ["a row its source dims stays", "a b c", "a b- c", 2, "a b- c", 2],
            ["nothing selected stays so", "a b c", "a c", -1, "a c", -1],
            ["everything gone, it goes to the top", "a b", "", 1, "", 0]
        ];
        for (const [what, shown, now, at, want, wantAt] of forgetsAt) {
            const left = Steady.forgottenAt(Steady.kept(rows(shown), rows(now), id), at, id);
            const got = JSON.stringify([read(left.rows), left.at]);
            const wanted = JSON.stringify([want, wantAt]);
            if (got !== wanted)
                failures.push(`${what}: ${got}, not ${wanted}`);
        }

        // A share's start forgets every way back to what was shown before
        // it, since a step there may be an ask's, whose name the crumb
        // draws: Ctrl+O's and Ctrl+I's places, Ctrl+T's, and Tab's last,
        // as well as the rows that left (Launcher.qml's untold). An
        // ordinary place goes with an ask's, so a filter keeping the
        // places it thinks safe fails here: none is told apart.
        const step = { held: [{ row: { key: "ask", name: "the bank's password" } }],
            here: { typed: "bank" } };
        const plain = { held: [{ row: { key: "music", name: "Music" } }], here: { typed: "" } };
        const began = Steady.shareStarts({ rows: Steady.kept(rows("a b c"), rows("a c"), id),
            at: 2, back: [plain, step], ahead: [step, plain], tags: [plain, step], last: plain },
            id);
        const forgot = JSON.stringify([read(began.rows), began.at, began.back, began.ahead,
            began.tags, began.last]);
        const forgetting = JSON.stringify(["a c", 1, [], [], [], null]);
        if (forgot !== forgetting)
            failures.push(`a share's start forgets the ways back: ${forgot}, not ${forgetting}`);

        // While a source hides, no way back goes to a place holding a row
        // it made showing, as a step or among a step's rows, which the
        // place draws as they were: one recorded after the share began but
        // before the source's rows were remade holds the name from before
        // it, and a source that never says a share began (Copies alone)
        // forgets nothing (Launcher.qml's jump, toLastPlace and tagBack).
        // Each place is held as the launcher holds it: a collection step is
        // `from` its source, and a source's own row says it was made showing
        // (`shownBy`) wherever it's held, as For You holds an ask under Now.
        // A place whose rows were made hidden, a showing source's, and one
        // of no source stay, in order.
        const hiding = { hiding: true };
        const showing = { hiding: false };
        const asks = { row: { key: "collection:Asks", name: "Asks", from: hiding }, rows: [] };
        const copies = { row: { key: "collection:Copies", name: "Copies", from: hiding } };
        const asked = { row: { key: "ask", name: "the bank's password", shownBy: hiding },
            rows: [] };
        const place = (name, held) => ({ name, held, here: { typed: "" } });
        const inAsks = place("inAsks", [asks, asked]);
        const forYou = place("forYou", [{ row: { key: "collection:Now", from: {} }, rows: [] },
            asked]);
        const listed = place("listed", [Object.assign({ rows: [{ key: "copy", name: "hunter2",
            shownBy: hiding }] }, copies)]);
        const remade = place("remade", [Object.assign({ rows: [{ key: "copy",
            name: "A copied text" }] }, copies)]);
        const music = place("music", [{ row: { key: "song", shownBy: showing }, rows: [] }]);
        const home = place("home", [{ row: { key: "home" } }]);
        const gone = Steady.hiddenGone({ back: [music, inAsks, forYou, remade, home],
            ahead: [listed, music], tags: [home, forYou, remade], last: inAsks });
        const names = list => list.map(one => one.name).join(" ");
        const hidden = JSON.stringify([names(gone.back), names(gone.ahead), names(gone.tags),
            gone.last]);
        const hiddenWant = JSON.stringify(["music remade home", "music", "home remade", null]);
        if (hidden !== hiddenWant)
            failures.push(`a place showing what hides now can't be gone back to: ${hidden}, `
                + `not ${hiddenWant}`);
        const kept = Steady.hiddenGone({ back: [music], ahead: [], tags: [], last: remade });
        if (kept.last !== remade || kept.back[0] !== music)
            failures.push("a place showing nothing that hides now is gone back to as it was");
        // As each opening leaves it, with no last place yet.
        if (Steady.hiddenGone({ back: [], ahead: [], tags: [], last: null }).last !== null)
            failures.push("with no last place, none is made");

        // A way back a share has let go says so at its own key's first
        // press, where it would otherwise say nothing or E73, and its next
        // press says what Vim says. untold empties all four at a share's
        // start, and one press's hiddenGone can empty several, so each way
        // keeps its own mark until its key is pressed; one that never held
        // a place, still holds one or holds one again isn't let go.
        const counts = (back, ahead, tags, last) => ({ back, ahead, tags, last });
        const marked = marks => Object.keys(marks).filter(way => marks[way]).join(" ");
        const none = Steady.noneLetGo();
        const started = Steady.waysLetGo(none, counts(2, 0, 1, 1), counts(0, 0, 0, 0));
        if (marked(started) !== "back tags last")
            failures.push(`a share's start lets go of each way that held a place: `
                + `${marked(started)}`);
        const pressed = Steady.letGoTold(started, "back");
        const again = Steady.letGoTold(pressed.marks, "back");
        const tagged = Steady.letGoTold(Steady.waysLetGo(pressed.marks, counts(0, 0, 0, 0),
            counts(0, 0, 0, 0)), "tags");
        const told = [pressed.say, again.say, tagged.say, marked(tagged.marks)];
        const toldWant = JSON.stringify([true, false, true, "last"]);
        if (JSON.stringify(told) !== toldWant)
            failures.push(`each way says it was let go once, at its own key: `
                + `${JSON.stringify(told)}, not ${toldWant}`);
        const stillHeld = Steady.waysLetGo(none, counts(2, 1, 0, 1), counts(1, 0, 0, 1));
        if (marked(stillHeld) !== "ahead")
            failures.push(`only a way left empty is let go: ${marked(stillHeld)}`);
        const refilled = Steady.waysLetGo(started, counts(0, 0, 0, 0), counts(1, 0, 0, 0));
        if (marked(refilled) !== "tags last")
            failures.push(`a way holding a place again isn't let go: ${marked(refilled)}`);
        if (Steady.letGoTold(none, "ahead").say)
            failures.push("a way that never held a place says what Vim says");
        // A way written by anything but a share's letting go (a step, a
        // jump, Ctrl+], a step leaving by itself) is no longer the share's
        // to explain, though no key looked while it held a place; one not
        // let go is left as it was, so nothing that reads the marks moves.
        const written = Steady.wayWritten(started, "tags");
        if (marked(written) !== "back last")
            failures.push(`a way written since isn't the share's to explain: ${marked(written)}`);
        if (Steady.wayWritten(written, "ahead") !== written)
            failures.push("a way not let go leaves the marks as they were");

        // A row that arrives while the list is shown comes at the end, out
        // of the place a tree would give it, so it reads as it would ranked
        // flat, as a session a step in under its orchestrator does once
        // typed: at no depth, saying whom it's under (Agents.qml). One kept
        // in place, and every row of a list shown afresh, keep their own.
        const nested = key => ({ key: key, side: "", depth: 1,
            ranked: () => ({ key: key, side: "under", depth: 0 }) });
        const depths = list => list.map(row => `${row.key}${row.depth ?? 0}:${row.side}`)
            .join(" ");
        const flats = [
            ["a row arriving late reads flat", [{ key: "a", side: "" }],
                [{ key: "a", side: "" }, nested("b")], "a0: b0:under"],
            ["a row kept in place keeps its depth", [nested("b")], [nested("b")], "b1:"],
            ["a list shown afresh keeps every row's depth", [], [nested("b")], "b1:"]
        ];
        for (const [what, shown, now, want] of flats) {
            const got = depths(Steady.kept(shown, now, id));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }

        // [what, the rows shown, whether an answer gave way, those that may
        // stand]: an ending is made again, and an answer given only while
        // nothing else was goes once something comes, rather than standing
        // dimmed above it with the selection on it (80ECO2, 2026-11-12).
        const ask = { key: "", side: "", answered: true };
        const ending = { key: "e", side: "", endedBy: {} };
        const standings = [
            ["an ending never stands", [ask, ending], false, ""],
            ["an answer that holds stands", [ask, { key: "a", side: "" }], false, " a"],
            ["one that gave way goes", [ask, { key: "a", side: "" }], true, "a"]
        ];
        for (const [what, shown, gaveWay, want] of standings) {
            const got = read(Steady.standing(shown, gaveWay));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }

        const after = rows("a b c d");
        // [what, the row it was on, where it was, the lowest it goes, where it goes]
        const selections = [
            ["it stays on its row", "c", 1, 0, 2],
            ["on the first row too", "a", 0, 0, 0],
            ["its row gone, it stays where it was", "z", 2, 0, 2],
            ["and no further than the last row", "z", 9, 0, 3],
            ["with none, it stays where it was", "", 1, 0, 1],
            ["above the rows, an answer's headline stays", "", -1, -1, -1],
            ["but never above the lowest", "", -1, 0, 0]
        ];
        for (const [what, was, at, lowest, want] of selections) {
            const got = Steady.selection(after, { row: was, at: at, lowest: lowest }, id);
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }
        if (Steady.selection([], { row: "a", at: 0, lowest: 0 }, id) !== 0)
            failures.push("an empty list leaves the selection at the top");
        // Said in their own order, a place still being made: [what, the row
        // it was on, where it was, the lowest it goes, where it goes]
        const afresh = [
            ["a place made afresh keeps the selection on its row", "c", 1, 0, 2],
            // An opening rested it on the first row and no key has moved it
            // (Steady.making), so nobody chose that row: following it took
            // the cursor and the view to row 150 of Agents' 309 (the net,
            // 2026-12-08).
            ["but one on the first row stays on the first, its row moved", "c", 0, 0, 0],
            ["as it does where its row stayed", "a", 0, 0, 0],
            ["its row gone, it goes to the first", "z", 2, 0, 0],
            ["or to the headline above the rows, where one stands", "z", 2, -1, 0],
            ["with none selected, it stays where it was", "", 1, 0, 1]
        ];
        for (const [what, was, at, lowest, want] of afresh) {
            const got = Steady.selection(after,
                { row: was, at: at, lowest: lowest, first: true }, id);
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }

        // A source catching up with an opening makes its place, said in
        // its own order, only as Steady.making has it. The launcher's
        // opening, three keys taken before it, asked for at 980 and its
        // frame at 1,000; and one nobody asked for, opened at 8,800.
        const awaited = Steady.opened(3, Steady.unawaited(980, 990));
        const whole = Steady.drawnAt(awaited, 1000);
        const undrawn = Steady.opened(3, Steady.unawaited(-1, 8800));
        const soon = { catches: true, now: 1200, keys: 3 };
        const stepped = Steady.opened(4, 2000, "agents", 2000);
        // [what, the opening, the source, what was heard, whether it makes]
        const makings = [
            ["a change soon after the frame makes the place", whole, "agents", soon, true],
            ["a source that holds nothing back holds still", whole, "agents",
                { catches: false, now: 1200, keys: 3 }, false],
            ["a key taken since holds still", whole, "agents",
                { catches: true, now: 1200, keys: 4 }, false],
            ["a change late holds still", whole, "agents",
                { catches: true, now: 1501, keys: 3 }, false],
            ["one at the bound makes", whole, "agents",
                { catches: true, now: 1500, keys: 3 }, true],
            ["a check's own bound is the one read", whole, "agents",
                { catches: true, now: 9000, keys: 3, within: 60000 }, true],
            ["and none switches it off", whole, "agents",
                { catches: true, now: 1000, keys: 3, within: 0 }, false],
            ["soon after an opening nobody asked for, a change makes", undrawn, "agents",
                { catches: true, now: 9000, keys: 3 }, true],
            ["a frame that never comes holds it still from when it opened", undrawn, "agents",
                { catches: true, now: 9301, keys: 3 }, false],
            ["and the frame's time is the one gone by once it's drawn",
                Steady.drawnAt(undrawn, 9200), "agents",
                { catches: true, now: 9301, keys: 3 }, true],
            ["one whose frame is awaited makes however long it's in coming", awaited, "agents",
                { catches: true, now: 60000, keys: 3 }, true],
            ["and holds still on a key all the same", awaited, "agents",
                { catches: true, now: 60000, keys: 4 }, false],
            ["and where it's switched off, though it has no time to go by", awaited, "agents",
                { catches: true, now: 60000, keys: 3, within: 0 }, false],
            ["with nothing opened, none makes", null, "agents", soon, false],
            ["a step into a place makes that place", stepped, "agents",
                { catches: true, now: 2100, keys: 4 }, true],
            ["and no other", stepped, "people", { catches: true, now: 2100, keys: 4 }, false]
        ];
        for (const [what, opening, source, heard, want] of makings) {
            const got = Steady.making(opening, source, heard);
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }
        // A place the step is asked to watch in another's stead is made by
        // its source's next change, whatever was pressed since, however
        // late and with the bound switched off: by no time and no key, so
        // Steady.making, which goes by both, never takes it for its own.
        const lensAsked = PlaceAsked.opening("agents");
        const late = { catches: true, now: 90000, keys: 9, within: 0 };
        const lensMade = [PlaceAsked.makes(lensAsked, "agents", true),
            PlaceAsked.makes(lensAsked, "people", true),
            PlaceAsked.makes(lensAsked, "agents", false),
            PlaceAsked.makes(stepped, "agents", true), PlaceAsked.makes(null, "agents", true),
            Steady.making(lensAsked, "agents", late),
            Steady.making(lensAsked, "agents", { catches: true, now: 0, keys: 0 })];
        if (lensMade.join(" ") !== "true false false false false false false")
            failures.push("a place asked isn't made by its own source's change alone, one "
                + `that holds back while shut: ${lensMade.join(" ")}`);
        // Made once: its source made, it's spent, and the change after
        // holds still as any does. A step's opening is spent by none, and
        // a place asked by no other source's making.
        const spends = [PlaceAsked.spent(lensAsked, ["agents"]),
            PlaceAsked.spent(lensAsked, ["people"]), PlaceAsked.spent(lensAsked, []),
            PlaceAsked.spent(stepped, ["agents"]), PlaceAsked.spent(null, [])];
        if (spends[0] !== null || spends[1] !== lensAsked || spends[2] !== lensAsked
            || spends[3] !== stepped || spends[4] !== null)
            failures.push("a place asked isn't spent by its source's making alone, or a "
                + "step's opening is spent");
        // The place asked, not yet answered, holds no row, so its answer
        // comes into an empty step and stands as served, however late.
        const answer = [{ key: "row:asked" }, { key: "cell:b" }, { key: "cell:a" }];
        if (Steady.kept([], answer, id).map(one => one.key).join(" ")
            !== "row:asked cell:b cell:a")
            failures.push("rows that come into an empty step don't stand as served");
        if (Steady.makingBound(undefined) !== 500 || Steady.makingBound(0) !== 0)
            failures.push("the bound isn't half a second where none is set, or isn't the one set");
        if (Steady.drawnAt(whole, 5000).drawn !== 1000 || Steady.drawnAt(null, 5000) !== null)
            failures.push("a frame drawn already, or no opening, takes no later frame");
        if (awaited.at !== null || undrawn.at !== 8800)
            failures.push("an opening asked for has a time before its frame, or one unasked none");
        // The place shown is a source's where the last step alone is its
        // own: [what, whose each step is, whether]
        const places = [
            ["with nothing held, as at home, no source's place is shown", "", false],
            ["in its own place", "agents", true],
            ["a step below its own place", "agents agents", false],
            ["another's place", "people", false],
            ["its own under another's", "people agents", true],
            ["a place of its own watched while it's held", "agents - watched", true],
            ["one watched under another's place", "people - watched", false],
            ["one watched under a source below its own", "agents people watched", false],
            ["a step below its own that watches nothing", "agents watched -", false]
        ];
        // A step that is no source's own is "-", and "watched" where its row
        // watches a place while it's held.
        const stepOf = from => from === "watched" ? { row: { watches: "carried" } }
            : from === "-" ? { row: {} } : { row: { from } };
        const overs = [["agents - watched", "agents"], ["agents people -", "people"], ["-", null]];
        for (const [whose, want] of overs) {
            const got = Steady.sourceOver(whose.split(" ").map(stepOf));
            if (got !== want)
                failures.push(`the source over "${whose}" is ${got}, not ${want}`);
        }
        for (const [what, whose, want] of places) {
            const steps = whose === "" ? [] : whose.split(" ").map(stepOf);
            const got = Steady.shownPlace(steps, "agents");
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }
        // Two rows alike in their id, as two windows titled alike or a key
        // listed twice: [what, the rows, how many alike stood above, where it goes]
        const alike = [
            ["on the second of two alike, it stays on the second", "s a s b", 1, 2],
            ["on the first, it stays on the first", "s a s b", 0, 0],
            ["a row coming above both, it stays on the second", "n s a s b", 1, 3],
            ["with one alike left, it goes onto that one", "a s b", 1, 1]
        ];
        // [what, the rows, where the selection is, how many alike stand above it]
        const above = [
            ["the second of two alike has one above", "s a s b", 2, 1],
            ["the first has none", "s a s b", 0, 0],
            ["a row with no twin has none", "s a s b", 1, 0],
            ["nothing selected has none", "s a s b", -1, 0],
            ["nor past the last row", "s a s b", 9, 0]
        ];
        for (const [what, now, at, want] of above) {
            const got = Steady.alikeAbove(rows(now), at, id);
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }
        for (const [what, now, nth, want] of alike) {
            const got = Steady.selection(rows(now), { row: "s", at: 2, lowest: 0, nth: nth }, id);
            if (got !== want)
                failures.push(`${what}: ${got}, not ${want}`);
        }

        // [what, what came in turn, where each landed, whether it waits after]
        const wantsB = row => row.key === "b";
        const landings = [
            ["rows holding the row it wants land on it", ["a b c"], [1], false],
            ["rows without it wait for it", ["a c"], [-1], true],
            ["and land once it comes", ["a c", "a b c"], [-1, 1], false],
            ["landed, it never lands again", ["a b c", "b a c"], [1, -1], false],
            ["a key lets it go, so the row coming after never moves the cursor",
                ["a c", "key", "a b c"], [-1, -1, -1], false]
        ];
        for (const [what, came, want, waits] of landings) {
            let waiting = wantsB;
            const got = came.map(one => {
                const next = Steady.landing(waiting,
                    one === "key" ? { key: true } : { rows: rows(one) });
                waiting = next.waiting;
                return next.at;
            });
            if (JSON.stringify(got) !== JSON.stringify(want) || (waiting !== null) !== waits)
                failures.push(`${what}: landed ${JSON.stringify(got)}, waiting ${waiting !== null}`);
        }
        if (Steady.landing(null, { rows: rows("b") }).at !== -1)
            failures.push("with no landing asked, rows land nowhere");

        // A row in the list stands its band high, with the gap above one
        // that stands apart wherever in the list it stands, and a heading its
        // line, with the groups' rung above it but for the list's first. The
        // screen's room for the list is all but endless here, but for the
        // cases that give their own.
        const rowSizes = { row: 16, heading: 10, gap: 8, rung: 4, room: 1000 };
        const headed = one => one?.heading === true;

        // The card's list is as tall as the rows it shows first stand, and
        // the headings among them, `rows` rows of them, so its last row ends
        // at its foot: every gap among them counted, and none below them. It
        // never passes the screen's room, and stops at the last row that
        // fits in it, a heading never left alone at its foot. A list with
        // fewer rows than that is sized for the room. Each case says how
        // many of the list's first it shows.
        const sizings = [
            ["rows with no gap", [{}, {}, {}], 2, 2, 32],
            ["a gap among those shown", [{}, { gap: true }, {}], 2, 2, 40],
            ["a gap on the first row", [{ gap: true }, {}, {}], 2, 2, 40],
            ["a gap just past those shown", [{}, {}, { gap: true }], 2, 2, 32],
            ["a gap past those shown", [{}, {}, {}, { gap: true }], 2, 2, 32],
            ["fewer rows than room", [{ gap: true }], 2, 1, 40],
            ["no rows at all", [], 2, 0, 32],
            ["two rows standing apart", [{ gap: true }, {}, { gap: true }, {}], 3, 3, 64],
            ["a headed list", [{ heading: true }, {}, { heading: true }, {}, {}, {}], 3, 5, 72],
            ["a heading among a card's rows", [{}, { heading: true }, {}, {}], 2, 3, 46],
            ["rows past the screen's room", [{ gap: true }, { gap: true }, { gap: true }, {}],
                3, 2, 48, 56],
            ["a heading the room leaves at the foot", [{}, { heading: true }, {}, {}], 3, 1, 16,
                40],
            ["fewer rows than room, two apart", [{ gap: true }, { gap: true }], 3, 2, 64],
            ["rows that fill the room to the pixel", [{ gap: true }, { gap: true },
                { gap: true }, {}], 3, 3, 72, 72],
            ["a short list on a small screen", [{ gap: true }], 3, 1, 40, 40]
        ];
        for (const [what, shown, fit, shows, want, room] of sizings) {
            const sizes = Object.assign({}, rowSizes, room === undefined ? {} : { room: room });
            const sized = Steady.tallFor(shown, fit, sizes, headed);
            if (sized !== want)
                failures.push(`${what}: sized ${sized}, not ${want}`);
            // Where the list runs past the card, the rows it shows stand as
            // tall as the card, so the last ends at its foot.
            const stood = shown.slice(0, shows).reduce((sum, row, at) =>
                sum + Steady.tallOf(headed(row), row.gap, at, sizes), 0);
            if (shown.length > shows && stood !== sized)
                failures.push(`${what}: its rows stand ${stood}, the card ${sized}`);
        }

        // An open card keeps its height while the screen's room holds it,
        // however much the room grows, and is sized again by tallFor's rule
        // once the room drops below it, whole rows to the foot, home or none.
        // The heights kept, 40 and 32, are ones tallFor wouldn't give in
        // those rooms (it gives 32 and 48), so a refit that always sized
        // again would fail them.
        const refits = [
            ["a room that just holds the card", 40, [{}, {}, {}], 3, 40, 40],
            ["a room grown under the card", 32, [{}, {}, {}], 3, 1000, 32],
            ["a room shrunk below the card", 48, [{}, {}, {}], 3, 40, 32],
            ["a room shrunk with home not yet found", 48, [], 3, 40, 32],
            // Sized from home's rows, a heading (10), a row (16) and a row
            // standing apart (24), to 50: whole bands would stand 48, and
            // the row apart counted as a plain row would leave 42.
            ["a room shrunk below a headed card", 64, [{ heading: true }, {}, { gap: true }, {}], 3, 50, 50],
            ["a room too small for a row", 48, [{}, {}, {}], 3, 10, 0]
        ];
        for (const [what, tall, shown, fit, room, want] of refits) {
            const sizes = Object.assign({}, rowSizes, { room: room });
            const refitted = Steady.refitted(tall, { shown, rows: fit, sizes, heading: headed });
            if (refitted !== want)
                failures.push(`${what}: stands ${refitted}, not ${want}`);
        }

        const rowHeights = [
            ["a row", false, undefined, 1, 16],
            ["a row standing apart", false, true, 1, 24],
            ["the first row standing apart", false, true, 0, 24],
            ["a heading among the rows", true, undefined, 2, 14],
            ["the list's first heading", true, undefined, 0, 10],
            ["a heading with a gap", true, true, 2, 14]
        ];
        for (const [what, heading, gap, at, want] of rowHeights) {
            const tall = Steady.tallOf(heading, gap, at, rowSizes);
            if (tall !== want)
                failures.push(`${what}: stands ${tall}, not ${want}`);
        }

        // A row shown that's still offered, though not found, shows as
        // it's offered now, in the order shown; one gone, or found, or no
        // longer offered, doesn't. [what, shown, found, offered, want]
        const renamings = [
            ["a row offered but not found shows as it is now", "a b:play c", "a c",
                "a b:pause c", "b:pause"],
            ["a row found isn't said twice", "a b", "a b", "a b", ""],
            ["a row gone from the list isn't", "a b-", "a", "a b", ""],
            ["nor one no longer offered", "a b", "a", "a", ""],
            ["nor one offered only gone", "a b", "a", "a b-", ""],
            ["the first not gone of its key is the one offered", "a b", "a",
                "a b:1- b:2 b:3", "b:2"],
            ["rows keep the order shown", "c b a d", "d", "a b c d", "c b a"]
        ];
        for (const [what, shown, found, offered, want] of renamings) {
            const got = read(Steady.renamed(rows(shown), rows(found),
                Steady.onOfferIn(rows(offered))));
            if (got !== want)
                failures.push(`${what}: "${got}", not "${want}"`);
        }
        // A row with no key is offered as before, found among all of them.
        const keyless = { side: "now" };
        const unkeyed = Steady.renamed([{ side: "then" }], [], Steady.onOfferIn([keyless]));
        if (unkeyed.length !== 1 || unkeyed[0] !== keyless)
            failures.push(`a row with no key: ${JSON.stringify(unkeyed)}, not ["now"]`);

        // One session among 135 changing, as Agents held open sees, looks
        // at each row a few times, never every row offered for every row
        // shown: 448,490 looks over 52 such refreshes in the keys lab
        // (2026-11-29). Counted by each read of a row's key.
        let looks = 0;
        const looked = (key, side) => {
            const row = { side: side };
            Object.defineProperty(row, "key", { get: () => {
                looks += 1;
                return key;
            } });
            return row;
        };
        const sessions = Array.from({ length: 135 }, (_, at) => `session:${at}`);
        const offeredRows = sessions.map(key => looked(key, key === "session:67" ? "working" : ""));
        const shownRows = sessions.map(key => looked(key, ""));
        const foundRows = sessions.filter(key => key !== "session:67").map(key => looked(key, ""));
        looks = 0;
        const lookups = Steady.renamed(shownRows, foundRows, Steady.onOfferIn(offeredRows));
        const most = 2 * (shownRows.length + foundRows.length + offeredRows.length);
        if (lookups.length !== 1 || lookups[0] !== offeredRows[67])
            failures.push(`one session changed among 135: ${lookups.length} rows, not its own`);
        if (looks > most)
            failures.push(`one session changed among 135 looked ${looks} times, more than ${most}`);

        // A refresh lists a place it says again once, however often its
        // step, the step's rows and the search over them ask: a change in
        // Agents held open listed every session three times. A place it
        // doesn't say again, and any outside a refresh, is listed afresh.
        let listings = 0;
        const agentsPlace = { name: "agents" };
        const peoplePlace = { name: "people" };
        const lister = place => () => {
            listings += 1;
            return [place.name];
        };
        const inAgents = [{ row: { from: agentsPlace } }];
        const refresh = { due: [agentsPlace], listed: [] };
        const listedRows = ["everything", "everything", "whole", "everything", "whole"]
            .map(kind => Steady.listedOnce(refresh, { source: agentsPlace, kind },
                lister(agentsPlace), inAgents));
        if (listings !== 2 || listedRows.some(rows => rows[0] !== "agents"))
            failures.push(`a refresh listed its place ${listings} times, not once a listing`);
        listings = 0;
        const peopleEverything = { source: peoplePlace, kind: "everything" };
        const agentsEverything = { source: agentsPlace, kind: "everything" };
        Steady.listedOnce(refresh, peopleEverything, lister(peoplePlace), inAgents);
        Steady.listedOnce(refresh, peopleEverything, lister(peoplePlace), inAgents);
        Steady.listedOnce(null, agentsEverything, lister(agentsPlace), inAgents);
        Steady.listedOnce(null, agentsEverything, lister(agentsPlace), inAgents);
        if (listings !== 4)
            failures.push(`a place not said again was listed ${listings} times, not 4`);

        // A listing holds only while the steps held stay in the places it
        // was listed under, since whether a place is wanted, and so what
        // Agents lists, turns on them: a step another place's refresh left
        // lists it again, once, and a step made again in the same place
        // keeps it.
        listings = 0;
        const relisted = { due: [agentsPlace], listed: [] };
        const madeAgain = [{ row: { from: agentsPlace, key: "again" } }];
        Steady.listedOnce(relisted, agentsEverything, lister(agentsPlace), inAgents);
        Steady.listedOnce(relisted, agentsEverything, lister(agentsPlace), madeAgain);
        Steady.listedOnce(relisted, agentsEverything, lister(agentsPlace), []);
        Steady.listedOnce(relisted, agentsEverything, lister(agentsPlace), []);
        if (listings !== 2 || relisted.listed.length !== 1)
            failures.push(`a step left listed its place ${listings} times, not twice`);

        // A place's whole lists its everything as it lists, as Launcher.qml's
        // listedWhole does, so a step left lists both again and keeps each
        // once: the whole, put back, never drops the everything listed
        // inside it.
        listings = 0;
        const relistedWhole = { due: [agentsPlace], listed: [] };
        const agentsWholeOf = { source: agentsPlace, kind: "whole" };
        const wholeLister = steps => () => Steady.listedOnce(relistedWhole, agentsEverything,
            lister(agentsPlace), steps).concat(["parts"]);
        Steady.listedOnce(relistedWhole, agentsWholeOf, wholeLister(inAgents), inAgents);
        Steady.listedOnce(relistedWhole, agentsWholeOf, wholeLister([]), []);
        Steady.listedOnce(relistedWhole, agentsEverything, lister(agentsPlace), []);
        const keptKinds = relistedWhole.listed.map(one => one.kind).sort().join(" ");
        if (listings !== 2 || keptKinds !== "everything whole")
            failures.push(`a whole listed again kept ${keptKinds} after ${listings} listings,`
                + " not each once after 2");

        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
