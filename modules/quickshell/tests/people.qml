// Drives the launcher's People (modules/people/People.qml) with Tuple as
// its source (modules/tuple/TupleSource.qml) through Quickshell itself,
// over the real people daemon running the real tuple-people (people.rs),
// which reads a stand-in for Tuple's `contacts follow`, with niri and the
// launcher stood in. With nothing typed People lists Tuple's favourites
// and then those called lately, saying how each stands, and holds no one
// else; typing finds anyone by name or email through the daemon, those
// listed first, and a stranger saying nothing of how they stand, while
// People holds only those listed and those found; a contact with no
// email is still one person, called by Tuple's id; stepping in, calling
// one who isn't in a call and joining one who is comes first, the
// Favourite switch after, and their address last; flipping Favourite
// tells Tuple and moves their row at once; and a change of presence
// changes how they stand, as Tuple says it, keeping the favourites
// changed here until Tuple says them, and a place holding a row People
// lent it, as a mail its sender, is told to ask for it again. A guest
// asked after before the daemon answers is named once it does, and one
// Tuple comes to know after their name was typed is found without typing
// it again. Slack's part of someone is drawn as the daemon serves it,
// with no file of Slack's: stepped into, Slack is asked about them
// through the daemon, Reply in Slack leads their ways while their message
// waits on Joel, and that conversation is their Waiting; someone Slack
// found once stepped into, whom nobody lists, makes no row at the next
// first letter and is found as Slack says they stand, one it knows
// nobody by is no one, and one it hasn't answered of yet has Write in
// Slack's place held as the daemon serves it. It exits 0 once every case
// holds, and otherwise 1, saying which didn't.
//
// Long because its cases are steps over the one shell, daemon and
// stand-ins, each starting from what the steps before it left, so a
// split would start them all again for each part.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "launcher" as Launcher

ShellRoot {
    id: root

    readonly property string runtime: Quickshell.env("XDG_RUNTIME_DIR")

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    function fail(message) {
        console.warn(`FAIL ${message}`);
        Qt.callLater(() => Qt.exit(1));
    }

    QtObject {
        id: launcher

        property bool open: true
        property var entered: null
        // The steps held, as the launcher's are, each with its rows.
        property var held: []
        // Whether People's rows are wanted (Provider.qml's wanted), as
        // the launcher says from where it stands.
        property bool wanting: true
        // Whether an opening's sources are still waking, as the
        // launcher's are a slice a frame (Launcher.qml's wakeNext).
        property bool waking: false
        // Whether it's a viewer's command line (Launcher.qml's viewing).
        property bool viewing: false
        // The place being stepped into, as Launcher.qml's entering.
        property var entering: null
        // How many frames were asked for, whether they come (niri sends
        // none to a surface it needn't draw), whether they wait for a
        // case's frame(), as one late does, and those still due.
        property int framesAsked: 0
        property bool framesCome: true
        property bool framesHeld: false
        property var framesDue: []
        // Whether choices went stale while it was shut, so it freshens
        // them the frame after the waking (Launcher.qml's wakeNext).
        property bool choicesStale: false

        // Shut, what waits on a frame runs at once, as the launcher's does.
        onOpenChanged: {
            if (!open)
                frame();
        }

        function wants(source) {
            return wanting;
        }

        // The frame after this one, as the launcher's is, here the next
        // turn of the event loop; one asked for while a frame runs waits
        // for the next. Shut, it runs at once.
        function afterFrame(then) {
            framesAsked += 1;
            if (!open) {
                then();
                return;
            }
            if (!framesCome)
                return;
            framesDue = framesDue.concat([then]);
            if (!framesHeld)
                Qt.callLater(frame);
        }
        function frame() {
            const due = framesDue;
            framesDue = [];
            for (const then of due)
                then();
        }

        function enter(row) {
            entered = row;
        }
    }

    Launcher.People {
        id: people

        launcher: launcher
        settings: ({
            name: "people",
            sources: [{ name: "slack", order: 5, file: false, holds: "verb:person:slack" },
                { name: "tuple", order: 10 },
                { name: "pages", order: 20 }],
            zones: Quickshell.shellPath("zones.jsonl")
        })
    }

    // A meeting's guest, asked after as Calendar's rows ask (guesting)
    // before the daemon has answered, and how many merges People had
    // once it was named.
    QtObject {
        id: guest

        property bool asking: true
        readonly property var named: asking ? people.whoIs("ada@example.com") : null
        property int merges: 0
    }

    // A place holding a row People lent it, as Mail holds a mail's
    // sender, and how often it was told its rows changed.
    QtObject {
        id: mailer

        signal changed
        property int told: 0

        onChanged: told += 1
    }

    // A place holding a row it serves for someone People doesn't list
    // yet, as Calendar holds a guest before the people daemon has heard
    // from google, and how often it was told its rows changed.
    QtObject {
        id: guesting

        signal changed
        property int told: 0

        onChanged: told += 1
    }

    // Tuple's next presence, which the stand-in waits for.
    Process {
        id: touching
        command: ["touch", `${root.runtime}/next`]
    }

    // Tuple's presence after that, bringing Gil, whom nobody listed.
    Process {
        id: naming
        command: ["touch", `${root.runtime}/again`]
    }

    // The people daemon stopped, as when it fails, and started again.
    Process {
        id: stopping
        command: ["sh", "-c", `kill "$(cat ${root.runtime}/people.pid)"`]
    }
    Process {
        id: starting
        command: [Quickshell.env("PEOPLE"), `${root.runtime}/daemons/people.sock`,
            Quickshell.env("SOURCES"), Quickshell.env("WORDS")]
    }

    function names(rows) {
        return rows.map(row => row.name).join(", ");
    }

    function sides(rows) {
        return rows.map(row => row.side).join(", ");
    }

    function home(name) {
        return people.all.find(row => row.name === name);
    }

    // What Return does first inside someone: call or join them, after what
    // waits on Joel, which comes before (the stand-in's Lunch on Friday).
    function firstAct(row) {
        return live(row).find(one => one.key !== "mail:lunch");
    }
    // Their rows past Write in Slack's place, which stands dimmed, looking,
    // from a step-in until Slack answers.
    function live(row) {
        return row.verbs().filter(one => !(one.key === "verb:person:slack" && one.gone));
    }
    function reach(row) {
        firstAct(row).run();
        return ran();
    }

    // What was run, argument by argument, so one that runs into the next,
    // as "-- ada" given as one, isn't taken for two.
    function ran() {
        return JSON.stringify(Niri.spawned);
    }
    // Named apart from the stand-ins' own told, which a case's lookup would
    // find first.
    function argv() {
        return JSON.stringify(Array.from(arguments));
    }

    // A search, once the daemon has answered it.
    function found(words) {
        return people.search(words).rows;
    }

    function answered(words) {
        return people.sought.words === words;
    }

    // Asks a search and waits for the daemon's answer, then checks it.
    function seeking(words, what, check) {
        return { what: what, run: () => people.search(words), holds: () => answered(words),
            check: check };
    }

    // Asks a search and says whether a terminal's find was told its answer
    // is coming (People's findingStill): while it's asked, and no longer
    // once it came.
    function comingUntilAnswered(words) {
        const said = [];
        return { what: "a find is told while the daemon's answer is coming",
            run: () => {
                people.search(words);
                said.push(people.findingStill(words));
            },
            holds: () => answered(words),
            check: () => expect("an answer is coming while it's asked, not once it came",
                said[0] === true && people.findingStill(words) === false,
                JSON.stringify([said, people.seeking, people.sought.words])) };
    }

    readonly property var steps: [
        {
            // Who someone is was read with nothing to follow, so a guest
            // or a sender drawn before People answered stayed unnamed
            // (Y2YBTS, 2026-11-10), or known only by their address, as a
            // page that names no one knows them.
            what: "a guest asked after before People answers is named once it does",
            holds: () => guest.named?.name === "Ada Brook",
            check: () => {
                guest.merges = people.merging.merges;
                guest.asking = false;
            }
        },
        {
            what: "with nothing typed, Tuple's favourites, then those called lately",
            holds: () => names(people.all) === "Ada Brook, Ben Carrow, Dee Ellery, Cal Dunmore",
            check: () => {
                const open = people.all;
                // Those listed are the daemon's, merged, standing and in
                // order: with 600 people, merging them here took the GUI
                // thread 26 to 38 ms, and ordering them 19 more
                // (2026-11-10).
                expect("listed as the daemon lists them, with no one merged here",
                    people.merging.merges === guest.merges, `${people.merging.merges} merges`);
                // Everything a row and its person hold read, as a whole
                // copy reads it: a getter for their facts there, or for
                // the row's drawer, merged everyone (Y2YBTS, 2026-11-10),
                // so only a drawer shown reads facts.
                for (const held of [open[0], open[0].person])
                    for (const name of Object.getOwnPropertyNames(held))
                        void held[name];
                expect("reading someone listed merges no one",
                    people.merging.merges === guest.merges,
                    `${people.merging.merges} merges`);
                // Ada's time follows, as Kolkata's isn't the UTC here.
                expect("how each stands",
                    /^available \u00b7 Kolkata \u00b7 \d\d:\d\d, in a call, away, offline$/u
                        .test(sides(open)), sides(open));
                expect("a favourite wears a star",
                    open[0].glyph === String.fromCodePoint(0xf04ce), open[0].glyph);
                expect("one called lately doesn't",
                    open[3].glyph === String.fromCodePoint(0xf0004), open[3].glyph);
                expect("no one else is held", people.persons().length === 4,
                    names(people.persons()));
                // Who an address is, for a meeting's guests counted or a
                // call's name, is known with no row made: counting a
                // meeting's guests by their rows made each one's whole row
                // every time its acts were read (2026-11-09).
                const madeBefore = people.tally.rows;
                // Home counts and names those listed from the people
                // themselves, so it never wants their rows: wanting them
                // listed every row again at every opening (2026-11-10).
                expect("home says itself", people.saysAtHome, people.saysAtHome);
                expect("home counts those listed", people.homeSays() === "4",
                    people.homeSays());
                expect("and names them", people.memberNames().join(", ")
                    === "Ada Brook, Ben Carrow, Dee Ellery, Cal Dunmore",
                    people.memberNames().join(", "));
                const ada = people.whoIs(" ADA@example.com ");
                expect("who an address is, whatever its case", ada?.name === "Ada Brook",
                    ada?.name);
                expect("an address nobody knows is no one",
                    people.whoIs("nobody@example.com") === null, "");
                expect("and knowing them makes no row", people.tally.rows === madeBefore,
                    people.tally.rows - madeBefore);
                expect("while their row is still theirs to step into",
                    people.personOf("ada@example.com")?.name === "Ada Brook", "");
                // A guest google's daemon serves lends People's own row
                // (RTOIMQ and Y2YBTS, 2026-11-12), looked up, never asked.
                const lentAda = people.lent("person:ada@example.com");
                expect("a served guest is lent their own row", lentAda?.name === "Ada Brook"
                    && lentAda.component === "person", `${lentAda?.name} ${lentAda?.component}`);
                expect("anyone else lends nothing, so the served row stands",
                    people.lent("person:stranger@example.com") === null
                    && people.lent("gdoc:ada@example.com") === null
                    && people.lent(undefined) === null, "");
                // An address nothing here asked whoIs after, so only lent()
                // could have asked the daemon.
                expect("and lending asks the daemon after no one",
                    !("stranger@example.com" in people.unlisted.by), "");
                // A pick forgets the picks of rows gone by every row's key
                // (Launcher.qml's knowing), asked of People wanted or not:
                // read as rows, it made every listed person's row while
                // People wasn't wanted, 116 at one of Joel's picks
                // (2026-11-10).
                launcher.wanting = false;
                const unwanted = people.tally.rows;
                const keys = people.keysKnown().map(one => one.key).join(", ");
                expect("a pick knows who's listed with no row made while unwanted",
                    people.tally.rows === unwanted, people.tally.rows - unwanted);
                launcher.wanting = true;
                expect("by the keys their rows have", keys === open.map(row => row.key)
                    .join(", "), keys);
                // The first letter typed finds those listed already made,
                // as the shell's start made them: it made each again, 136
                // to 138 of 139 rows on Joel's laptop at a new shell's
                // first letter (his journal, 2026-11-13 06:14 to 14:13).
                // Dee is listed, so the search adds no one held.
                const typed = people.tally.rows;
                const dee = people.gather("dee").rows;
                expect("the first letter makes no row of those listed",
                    people.tally.rows === typed, `${people.tally.rows - typed} rows made`);
                expect("and finds them by the rows listed", dee.length === 1
                    && dee[0] === open.find(row => row.name === "Dee Ellery"),
                    names(dee));
                // Someone's time runs on as their row is drawn, as the
                // launcher draws a side that counts, so a turning minute
                // makes no row again: kept by the minute, the first letter
                // after one made every listed row saying a time again, 117
                // of them in 13 to 20 ms of Joel's "s" and "m" (his
                // journal, 2026-11-16 10:18 and 11:13).
                const timed = open.find(row => row.name === "Ada Brook");
                const drawn = at => typeof timed?.counts === "function" ? timed.counts(at)
                    : timed?.side;
                const now = Date.now();
                expect("a listed person's time runs on as it's drawn",
                    drawn(now) !== drawn(now + 3600000)
                        && /Kolkata \u00b7 \d\d:\d\d/u.test(drawn(now + 3600000)),
                    `${drawn(now)} then ${drawn(now + 3600000)}`);
                people.minute = people.minute + 1;
                expect("with their row made once, a minute on", people.all
                    .find(row => row.name === "Ada Brook") === timed
                    && people.everything().find(row => row.name === "Ada Brook") === timed,
                    "made again");
            }
        },
        {
            // Someone the daemon holds but doesn't list, as a guest seen
            // only at a meeting still to come, was no one once Google's
            // people were the daemon's rather than merged here, so their
            // meeting counted them out.
            what: "one the daemon holds and doesn't list is known by their address once asked",
            run: () => {
                root.unlistedFirst = people.whoIs("zoe@example.com");
            },
            holds: () => people.whoIs("zoe@example.com") !== null,
            check: () => {
                expect("no one until the daemon answers", root.unlistedFirst === null,
                    root.unlistedFirst?.name);
                const zoe = people.whoIs(" Zoe@Example.com ");
                expect("named as the daemon holds them", zoe?.name === "Zo\u00eb \"Zed\" Quill"
                    && zoe.key === "zoe@example.com", `${zoe?.name} ${zoe?.key}`);
                expect("and still not listed, nor held with those listed",
                    people.persons().length === 4, names(people.persons()));
                expect("and lent once the daemon has named them",
                    people.lent("person:zoe@example.com")?.name === "Zo\u00eb \"Zed\" Quill",
                    people.lent("person:zoe@example.com")?.name);
            }
        },
        {
            // Their drawer is the one the daemon serves, their title under
            // their name, as a search's is: the one the shell worded
            // itself knew only their address (XY9H5C, 2026-11-12).
            what: "one named only by their address is drawn as the daemon serves them",
            run: () => people.whoIs("eli@example.com"),
            holds: () => people.whoIs("eli@example.com") !== null,
            check: () => {
                const drawn = people.lent("person:eli@example.com")?.drawer?.();
                expect("their title under their name, and not among the facts",
                    drawn?.title === "Eli Fenwick"
                        && JSON.stringify(drawn.preview?.lines) === '["Designer"]'
                        && !drawn.facts.some(fact => fact.label === "Title"),
                    JSON.stringify(drawn));
            }
        },
        seeking("eli@example.com", "a stranger found by their email", () => {
            const eli = found("eli@example.com");
            expect("found", names(eli) === "Eli Fenwick", names(eli));
            // Here is UTC, so his Toronto time is apart, and said as one
            // listed says theirs.
            expect("who stands unknown says only their time",
                /^Toronto \u00b7 \d\d:\d\d$/u.test(eli[0].side), eli[0].side);
        }),
        seeking("gus", "one with only an email, named from it", () => {
            const gus = found("gus");
            expect("named from it, and saying it under", names(gus) === "Gus"
                && gus[0].note === "gus@example.com" && gus[0].side === "",
                `${names(gus)} ${gus[0]?.note} ${gus[0]?.side}`);
        }),
        comingUntilAnswered("fenwick"),
        seeking("quill", "a name with a quote and more than ASCII", () => {
            const zoe = found("quill");
            expect("found", names(zoe) === "Zo\u00eb \"Zed\" Quill", names(zoe));
        }),
        seeking("ada", "one listed, found as they stand", () => {
            const ada = found("ada");
            // Here is UTC, so her Kolkata time, five and a half hours on,
            // follows how she stands (VKCF3Z, 0cea8a93: "London · 17:02").
            expect("as they stand, and their time where it's apart from his",
                names(ada) === "Ada Brook"
                    && /^available \u00b7 Kolkata \u00b7 \d\d:\d\d$/u.test(ada[0].side),
                `${names(ada)} ${ada[0]?.side}`);
        }),
        {
            // The daemon's answer comes ranked as the shell ranks, so it's
            // shown as it comes: merged and ranked here, everyone was
            // merged again at each answer, 13 ms of Joel's shell at p90
            // and 62 at most (his journal, 2026-11-14 to 17). Among equals,
            // the daemon's order: each address finds them as well as the
            // next, as gus's does, so in the order the daemon heard them:
            // Eli, whom Tuple and the facts stand-in both name first, then
            // Zoë, whom Tuple lists ahead of Gus, so a shell sorting by name
            // is seen. Those listed are shown as listed, and the rest made
            // of their records.
            what: "those listed first, then the rest, as the daemon finds them, merging no one",
            run: () => {
                root.mergedBefore = people.merging.merges;
                people.search("example");
            },
            holds: () => answered("example"),
            check: () => {
                const all = found("example");
                expect("in order", names(all) === "Ada Brook, Ben Carrow, Cal Dunmore, "
                    + "Dee Ellery, Eli Fenwick, Zo\u00eb \"Zed\" Quill, Gus", names(all));
                expect("merging no one", people.merging.merges === root.mergedBefore,
                    `${people.merging.merges - root.mergedBefore} merges`);
                // Each found comes as the person they are, so not even
                // their own record's sources were merged here, by this
                // search or any before it, since the only source here the
                // daemon doesn't hold knows only Ada, who is listed.
                expect("merging no one's sources", people.merging.each === 0,
                    `${people.merging.each} merged`);
                root.madeBefore = people.tally.rows;
            }
        },
        seeking("ben", "the shell holds only those listed and those found", () => {
            expect("only those", people.persons().length === 4, names(people.persons()));
            expect("found", names(found("ben")) === "Ben Carrow", names(found("ben")));
        }),
        // Words typed again, as "c" is all day, remake none of the rows
        // their answer made: let go at each answer, a first letter's made
        // 36 of its 50 again each time (a lab over Joel's people).
        seeking("example", "words asked again make none of their rows again", () => {
            const all = found("example");
            expect("found as before", names(all) === "Ada Brook, Ben Carrow, Cal Dunmore, "
                + "Dee Ellery, Eli Fenwick, Zo\u00eb \"Zed\" Quill, Gus", names(all));
            expect("making none", people.tally.rows === root.madeBefore,
                `${people.tally.rows - root.madeBefore} rows made`);
            // The launcher finds a row stepped into among these, by the key
            // it was shown with, those not listed (Eli, Gus) included.
            const through = people.looksThrough();
            const keys = through.map(row => row.key);
            expect("looked through", all.every(row => keys.includes(row.key)),
                names(all.filter(row => !keys.includes(row.key))));
            expect("each once", new Set(keys).size === keys.length, keys.join(", "));
        }),
        seeking("ad", "a letter more searches only those the letters before found", () => {
            // What they found is hidden here, so a search that walked
            // everyone again would still find Ada.
            people.gather("ad");
            expect("what the letters found is kept", names(people.lately.found) === "Ada Brook",
                names(people.lately.found));
            people.lately.found = [];
            expect("a letter more searches only those", people.gather("ada").rows.length === 0,
                names(people.gather("ada").rows));
        }),
        {
            what: "stepping into those listed",
            check: () => {
                const open = people.all;
                open[0].run();
                expect("Return steps in, never calling", launcher.entered === open[0]
                    && Niri.spawned.length === 0, ran());
                expect("calling one who's available",
                    reach(open[0]) === argv("tuple", "call", "start", "--", "ada@example.com"),
                    ran());
                expect("one in a call is joined", live(open[1])[0].name === "Join Their Call",
                    live(open[1])[0].name);
                expect("joining one in a call",
                    reach(open[1]) === argv("tuple", "call", "join", "--", "ben@example.com"),
                    ran());
                expect("calling one who's offline",
                    reach(open[3]) === argv("tuple", "call", "start", "--", "cal@example.com"),
                    ran());

                // Past Write in Slack's place, held while Slack is asked
                // of her.
                const steps = live(open[0]);
                expect("their page: what waits first, then the ways to reach them, what's "
                    + "between them, the address last", names(steps) === "Lunch on Friday, "
                    + "Call Them, Open in Pages, Last Met, Messages, Favourite, ada@example.com",
                    names(steps));
                // What's between them, as VKCF3Z ruled it (0cea8a93), and
                // as a show of two people for it: one with mail waiting,
                // one without.
                const shown = rows => rows.map(row => `${row.name}  [${row.side ?? ""}]`
                    + (row.heldNames ? ` holding ${row.heldNames.join("; ")}` : ""));
                console.log(`Ada's page:\n  ${shown(steps).join("\n  ")}`);
                console.log(`Ben's page:\n  ${shown(open[1].verbs()).join("\n  ")}`);
                expect("one thing waiting stands as itself, Return its own act, saying why",
                    steps[0].key === "mail:lunch"
                        && steps[0].side.startsWith("needs you \u00b7 mail \u00b7 "),
                    `${steps[0].key} ${steps[0].side}`);
                expect("Last Met says when the newest was",
                    steps[3].side === "yesterday" && steps[3].verbs().length === 2,
                    `${steps[3].side} ${names(steps[3].verbs())}`);
                expect("Messages says who wrote last and when, leaving out what waits",
                    steps[4].side === "you wrote \u00b7 5 min ago",
                    `${steps[4].side} ${names(steps[4].verbs())}`);
                expect("and holds the rest, newest first",
                    names(steps[4].verbs()) === "See you then, Trip Notes",
                    names(steps[4].verbs()));
                const ben = open[1].verbs();
                const benMet = ben.find(row => row.name === "Last Met");
                expect("nothing waiting, no Waiting; a meeting of the two of them says so",
                    !names(ben).includes("Waiting") && !names(ben).includes("Lunch")
                        && benMet?.side === "yesterday \u00b7 1:1",
                    `${names(ben)} ${benMet?.side}`);
                const thanks = ben.find(row => row.name === "Thanks!");
                expect("one message alone stands as itself, after Last Met, saying who wrote",
                    names(ben).includes("Last Met, Thanks!, Favourite")
                        && thanks?.side === "they wrote \u00b7 yesterday",
                    `${names(ben)} ${thanks?.side}`);
                steps[2].run();
                expect("their page opens", steps[2].verb === "open"
                    && ran() === argv("xdg-open", "https://pages.example.com/ada"), ran());
                expect("one with no page has no row for it",
                    !names(open[1].verbs()).includes("Open in"), names(open[1].verbs()));
                const calls = live(open[3]);
                const waiting = calls[1];
                expect("a page still being found stands in its place, dimmed, saying so",
                    waiting?.name === "Open in Pages" && waiting.gone === true
                        && waiting.side === "looking in Pages",
                    `${names(calls)}; gone ${waiting?.gone}, side ${waiting?.side}`);
                Niri.spawned = [];
                waiting?.run();
                expect("and opens nothing while dimmed", Niri.spawned.length === 0, ran());
                // Their drawer is the daemon's, a source's facts ready in
                // it, so showing it merges no one.
                const merges = people.merging.merges;
                const told = open[0].drawer().facts.map(fact => `${fact.label}: ${fact.value}`);
                // The first of each comes first, what needs him ahead
                // (VKCF3Z, 0cea8a93): her mail unread, where and when first,
                // and the last they met (VKCF3Z, 6ea9cd26).
                console.log(`Ada's drawer: ${told.join("; ")}`);
                expect("their drawer opens on the first of each",
                    told[0] === "Waiting: in mail \u00b7 1 min ago \u00b7 Lunch on Friday"
                        && told[1] === "Last Met: Retro \u00b7 yesterday",
                    told.slice(0, 2).join("; "));
                const facts = told.slice(2);
                expect("a source's facts are theirs, the time there after their zone",
                    facts[0] === "Email: ada@example.com"
                        && facts[1] === "Time Zone: Asia/Kolkata"
                        && /^Time There: \d\d:\d\d, 5 h 30 min ahead$/.test(facts[2]),
                    facts.join("; "));
                // A source's record names a person's zone, so one named for a
                // member every object has is no zone: with no list its table
                // was a plain object, the name read as Object itself, and
                // telling its time threw inside the row's making. People is
                // handed that plain table, then its own back: asked over the
                // tables Zones.js makes alone, either of its two reads put
                // back bare passed, a table with no prototype giving none for
                // such a name whatever reads it, and the second People that
                // asked it was a second client of the daemon the cases count
                // on (a council, 2026-12-09).
                const written = ["constructor", "toString", "__proto__"];
                const members = written.concat(Object.getOwnPropertyNames(Object.prototype)
                    .filter(name => !written.includes(name)));
                const listed = people.zones();
                const saidOver = table => {
                    people.zonesRead.zones = table;
                    try {
                        return JSON.stringify(members.map(member =>
                            [people.there(member), people.away(member, 0)]));
                    } catch (error) {
                        return `a throw, ${error}`;
                    }
                };
                const saidOf = [saidOver({ zones: {}, named: {} }), people.there("Asia/Kolkata"),
                    saidOver(listed), people.there("Asia/Kolkata")];
                const nothing = JSON.stringify(members.map(() => ["", ""]));
                expect("a zone named for a member every object has says no time, a list or none",
                    saidOf[0] === nothing && saidOf[2] === nothing && members.length >= 10,
                    JSON.stringify([saidOf[0], saidOf[2], members.length]));
                expect("and with no list a zone tzdata names says none either",
                    saidOf[1] === "" && saidOf[3] !== "" && people.zones() === listed,
                    JSON.stringify([saidOf[1], saidOf[3]]));
                // Her team is said under her name instead, once (VKCF3Z, a807ddcd).
                const head = open[0].drawer().preview;
                expect("their team under their name, quiet, and not among the facts",
                    JSON.stringify(head?.lines) === '["Shell"]' && head.quiet && head.gives
                        && !facts.some(fact => fact.startsWith("Team:")),
                    JSON.stringify(head));
                expect("showing their drawer merges no one", people.merging.merges === merges,
                    `${people.merging.merges - merges} merges`);
                expect("a favourite says so", steps[5].side === "yes" && steps[5].verb === "unstar",
                    `${steps[5].side} ${steps[5].verb}`);
                expect("their email copies itself", steps[6].verb === "copy", steps[6].verb);
                // Nor is anyone's drawer made with them: it's made when it's
                // first shown, and kept for the minute its time there holds.
                const eager = people.everyone().filter(row => {
                    if (typeof row.drawer !== "function")
                        return true;
                    const shown = row.drawer();
                    return row.drawer() !== shown;
                });
                expect("no drawer made with everyone", eager.length === 0, names(eager));
                // A person's insides ask every source, so Ctrl+]'s look for
                // where a row lives never goes inside one (Catalogue.js's
                // followsInto), which a person's row says by being parted.
                const whole = people.everyone().filter(row => row.parted !== true);
                expect("everyone's row is parted, so no look makes their insides",
                    whole.length === 0, names(whole));
            }
        },
        seeking("hal", "one with no email", () => {
            const hal = found("hal");
            expect("found", names(hal) === "Hal", names(hal));
            expect("called by their id",
                reach(hal[0]) === argv("tuple", "call", "start", "--", "108"), ran());
            expect("and nothing of theirs to copy",
                names(hal[0].verbs()) === "Call Them, Favourite", names(hal[0].verbs()));
        }),
        seeking("eli", "flipping Favourite", () => {
            const making = found("eli")[0].verbs().find(row => row.name === "Favourite");
            expect("a stranger isn't a favourite", making.name === "Favourite"
                && making.side === "no" && making.verb === "star", `${making.side} ${making.verb}`);
            making.run();
            expect("telling Tuple of a favourite",
                ran() === argv("tuple", "contacts", "favorite", "--", "eli@example.com"),
                ran());
            expect("the switch says so at once", making.side === "yes", making.side);
            expect("a new favourite at home at once",
                names(people.all) === "Ada Brook, Ben Carrow, Dee Ellery, Eli Fenwick, Cal Dunmore",
                names(people.all));
            expect("with a star", home("Eli Fenwick").glyph === String.fromCodePoint(0xf04ce),
                home("Eli Fenwick").glyph);

            home("Dee Ellery").verbs().find(row => row.name === "Favourite").run();
            expect("telling Tuple of one no longer a favourite",
                ran() === argv("tuple", "contacts", "unfavorite", "--", "dee@example.com"),
                ran());
            expect("one no longer a favourite, with nothing else between them, isn't listed",
                names(people.all) === "Ada Brook, Ben Carrow, Eli Fenwick, Cal Dunmore",
                names(people.all));
        }),
        // Words that find Eli too, whose favourite changed here is kept
        // while the search holds his record.
        seeking("f", "one Tuple doesn't know yet isn't found", () => {
            expect("not found", !names(found("f")).includes("Fay Gale"), names(found("f")));
            root.foundBefore = root.foundMore;
        }),
        {
            // Tuple's change heard while People's rows aren't wanted, as
            // with the launcher shut: merging everyone at every change
            // took 26 to 38 ms of the GUI thread with nobody looking
            // (2026-11-10), so nobody is merged until someone asks.
            what: "a change heard while nobody looks",
            run: () => {
                launcher.wanting = false;
                // Ada's row lent to a mail shown, which said how she stood
                // as it was made, and stayed so (Y2YBTS, 2026-11-10).
                launcher.held = [{ row: { key: "mail:1", from: mailer },
                    rows: [people.personOf("ada@example.com")] }];
                root.mergedBefore = people.merging.merges;
                root.heardBefore = people.revision;
                touching.running = true;
            },
            holds: () => people.revision > root.heardBefore,
            check: () => {
                const merges = people.merging.merges;
                expect("merges no one", typeof merges === "number" && merges === root.mergedBefore,
                    `${merges} merges, ${root.mergedBefore} before`);
                expect("tells the place a row was lent to, to ask for it again",
                    mailer.told > 0, `told ${mailer.told} times`);
                launcher.held = [];
                // Warmed shut as the shell starts, those listed are made
                // then, so the first letter typed makes none of them: made
                // by it, 121 rows held Joel's 15 ms (2026-11-11 23:10).
                people.warming = true;
                people.warming = false;
                const warmed = people.tally.rows;
                launcher.wanting = true;
                void people.all;
                expect("once warmed, wanting those listed makes no row",
                    people.tally.rows === warmed, `${people.tally.rows - warmed} rows made`);
            }
        },
        {
            // Google's people came 14 s after a name was typed, and the
            // person never showed until the words changed (80ECO2,
            // 2026-11-11, vm-desktop-looks-plates).
            what: "one Tuple comes to know after the words were typed is found, untyped again",
            holds: () => root.foundMore > root.foundBefore,
            check: () => {
                expect("found", names(found("f")).includes("Fay Gale"), names(found("f")));
            }
        },
        {
            // As Tuple says them now, with the favourites changed here,
            // which the stand-in never says, kept as they were asked. Ada,
            // whose favourite didn't change, is the daemon's row as she is
            // when nothing is merged here, her Kolkata time and all.
            what: "a favourite gone into a call, as Tuple says it",
            holds: () => names(people.all) === "Ada Brook, Ben Carrow, Eli Fenwick, Cal Dunmore"
                && /^in a call \u00b7 Kolkata \u00b7 \d\d:\d\d, in a call, , offline$/u
                    .test(sides(people.all)),
            check: () => {
                expect("is joined", firstAct(people.all[0]).name === "Join Their Call",
                    firstAct(people.all[0]).name);
            }
        },
        {
            // Tuple says the favourites changed here within moments, which
            // the stand-in never does, so they're taken as said: those
            // listed are then the daemon's, no longer merged here. Each way
            // kept rows by its own key, so every listed row was made again
            // at each Favourite flipped, and after a restart that came
            // back to the daemon's (2026-11-14, #4545's case).
            what: "a favourite said by Tuple keeps the rows it didn't change",
            run: () => {
                root.rowsBefore = {};
                for (const row of people.all)
                    root.rowsBefore[row.name] = row;
                tuple().favoured = ({});
            },
            holds: () => !names(people.all).includes("Eli Fenwick"),
            check: () => {
                const remade = ["Ada Brook", "Ben Carrow", "Cal Dunmore"]
                    .filter(name => root.rowsBefore[name] !== home(name));
                expect("those it didn't change keep their rows", remade.length === 0,
                    `${remade.join(", ")} made again of ${names(people.all)}`);
            }
        },
        {
            // A down daemon is said at home rather than a count of whom it
            // last listed, which would read as if all were well.
            what: "the people daemon gone",
            run: () => {
                root.stampsBefore = people.listedStamps();
                root.stoppedAt = Date.now();
                stopping.running = true;
            },
            holds: () => people.homeSays() === "not answering",
            check: () => {
                // Only once silent a second, so a restart or a reconnect
                // never blinks it (VKCF3Z, 2026-11-10).
                const silent = Date.now() - root.stoppedAt;
                expect("said only once silent a second", silent >= 1000, `${silent} ms`);
                expect("still lists whom it last listed", people.all.length === 4,
                    names(people.all));
                // Said inside People too, on its head, as home's row says it.
                expect("said on People's head", people.pressing === "not answering",
                    people.pressing);
                // Shut while it's away and comes back, as a switch finds
                // the launcher, so nothing is made until it opens again.
                launcher.wanting = false;
                root.goneRows = people.tally.rows;
            }
        },
        {
            what: "the people daemon back",
            run: () => {
                starting.running = true;
            },
            // Back once every source has told it again what it said of
            // each listed before, as a daemon started again hears each
            // source's part as it comes: Tuple's first, then Slack's.
            // Waiting on Tuple's alone, Gil's step opened People between
            // them, which made each listed row for Tuple's part and again
            // for Slack's, 9 rows rather than Gil's one. Read as People
            // reads it: a person it merges here, beside a source saying
            // how they stand, has no `stood` of the daemon's.
            holds: () => {
                const ada = people.listedPersons()
                    .find(person => person.key === "ada@example.com");
                const stamps = people.listedStamps();
                return people.pressing === "" && ada !== undefined
                    && (ada.stood ?? people.standOf(ada))?.said === "in a call"
                    && Object.keys(root.stampsBefore)
                        .every(key => stamps[key] === root.stampsBefore[key]);
            },
            check: () => {
                expect("home counts again", people.homeSays() !== "not answering",
                    people.homeSays());
            }
        },
        {
            // Gil, served as a guest before anyone lists him, whose row
            // People can lend only once a source lists him: Guests held
            // while google's people came stayed served rows until the
            // launcher shut (RTOIMQ, 2026-11-12), since only a lent row
            // shown was told of a change.
            what: "one newly listed while a place holds them unlent",
            run: () => {
                launcher.held = [{ row: { key: "calendar:meeting:standup", from: guesting },
                    rows: [{ key: "calendar:meeting:standup:guest:gil@example.com",
                        lends: "person:gil@example.com", name: "gil@example.com" }] }];
                guesting.told = 0;
                launcher.wanting = true;
                naming.running = true;
            },
            holds: () => names(people.all).includes("Gil Hart"),
            check: () => {
                // Its listing, told whole again once it was back, made
                // none of those it listed before: told everyone anew, a
                // daemon started again by a switch made 136 and 137 rows
                // at Joel's next first letter (his journal, 2026-11-14).
                // Gil's own row may be made once for each source's part
                // of him as it lands, Tuple's and then Slack's answer when
                // asked about him, so only the others' rows are judged
                // (RCTRF8, 2026-11-16: 2 rows made, 1 run of 40).
                const made = people.tally.rows - root.goneRows;
                const keys = (made > 0 ? people.tally.lately.slice(-made) : [])
                    .map(entry => entry.split(" ")[0]);
                const others = keys.filter(key => key !== "person:gil@example.com");
                expect("the daemon back made Gil's row", made > others.length,
                    `${made} rows made: ${keys.join(", ")}`);
                expect("the daemon back made none of those it listed before",
                    made <= people.tallyKept && others.length === 0,
                    `${made} rows made: ${keys.join(", ")}`);
                launcher.held = [];
                expect("tells the place holding them, to ask for them again",
                    guesting.told > 0, `told ${guesting.told} times`);
            }
        },
        {
            // Slack knows only those it's asked about, as Joel steps into
            // them, through the daemon: Zoë, whom nobody lists, stepped
            // into from a meeting's guests, as Calendar lends her row.
            what: "one Slack is asked about, stepped into",
            run: () => people.whoIs("zoe@example.com"),
            holds: () => people.whoIs("zoe@example.com") !== null,
            check: () => {
                people.personOf("zoe@example.com").verbs();
                launcher.wanting = false;
                launcher.open = false;
                // Everyone made as they stand before Slack answers, so
                // what the first letter after makes is Slack's alone.
                people.everyone();
                root.shutRows = people.tally.rows;
            }
        },
        {
            // Slack's people were its source's own, merged here: a new
            // shell's first letter made a row for each the daemon
            // neither listed nor found, as every one held was before
            // (his journal, 2026-11-13, 139 to 140 rows a first letter).
            what: "one Slack found makes no row at the first letter, open or shut",
            holds: () => slackOf("zoe@example.com")?.id === "U9",
            check: () => {
                expect("Slack's answer, heard shut, makes no row",
                    people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                launcher.open = true;
                launcher.wanting = true;
                void people.all;
                expect("she isn't among those the last search found",
                    !("person:zoe@example.com" in people.soughtOf), people.sought.words);
                const typed = people.tally.rows;
                people.gather("q");
                expect("the first letter makes no row", people.tally.rows === typed,
                    `${people.tally.rows - typed} rows made`);
                expect("and holds only those listed and those found",
                    !people.persons().some(person => person.key === "zoe@example.com"),
                    names(people.persons()));
            }
        },
        // Found, nobody listing her, she says how she stands in Slack, as
        // one listed does.
        seeking("quill", "one Slack found is found as the daemon serves her", () => {
            const zoe = found("quill");
            expect("by Slack's name for her, as she stands there",
                names(zoe) === "Zo\u00eb \"Zed\" Quill" && zoe[0].side === "active",
                `${names(zoe)} ${zoe[0]?.side}`);
        }),
        {
            // Inside her, what Slack served is drawn as served: her
            // conversation, waiting on Joel, first, then Reply in Slack
            // leading her ways, opening it, and Return on her answers it.
            what: "one Slack found is drawn as Slack serves her",
            check: () => {
                const zoe = people.personOf("zoe@example.com");
                const inside = zoe.verbs().map(row => row.name);
                expect("her conversation waits, then Reply in Slack leads her ways",
                    inside[0] === "Lunch on Friday?" && inside[1] === "Reply in Slack",
                    inside.join(", "));
                const reply = zoe.verbs()[1];
                expect("lit, with no form held in its place", reply.gone !== true,
                    String(reply.gone));
            }
        },
        {
            // Someone known by two addresses has what a source serves
            // under each: the daemon makes each address's ready, and
            // People takes them together, so the oldest thing waiting and
            // the newest meeting may be under the one Slack knows nobody by.
            what: "one known by two addresses has what's between them under each",
            run: () => people.stepIn({ key: "zoe@example.com",
                emails: ["zoe@example.com", "zed@example.com"] }),
            holds: () => slackOf("zoe@example.com") !== null
                && slackOf("zed@example.com") !== null,
            check: () => {
                const both = { key: "zoe@example.com",
                    emails: ["zoe@example.com", "zed@example.com"] };
                const firsts = people.servedFirsts(both, "slack");
                expect("the oldest waiting and the newest met, under either",
                    firsts.wait?.name === "Old note" && firsts.met?.name === "Coffee"
                    && firsts.met?.one === true,
                    JSON.stringify(firsts));
                const keys = people.servedThings(both, "slack").map(one => one.key);
                expect("each once, the oldest first",
                    keys.join() === "slack:conversation:D8,slack:huddle:H1,"
                    + "slack:conversation:D9", keys.join());
            }
        },
        {
            // Slack answers an address it knows nobody by with no id and
            // `known` false, and the daemon holds that answer as any other.
            what: "one Slack knows nobody by is asked about",
            run: () => people.stepIn({ key: "noone@example.com",
                emails: ["noone@example.com"] }),
            holds: () => slackOf("noone@example.com") !== null,
            check: () => {
                const said = slackOf("noone@example.com");
                expect("Slack knows nobody by it", !said.id && said.known === false,
                    JSON.stringify(said));
                const held = people.servedActs({ key: "noone@example.com",
                    emails: ["noone@example.com"] }, "slack");
                expect("Write in Slack's place held dimmed, saying so",
                    held.length === 1 && held[0].gone === true
                    && held[0].name === "Write in Slack"
                    && held[0].side === "no one at this address",
                    held.map(row => `${row.name} ${row.side} ${row.gone}`).join(", "));
            }
        },
        {
            // Someone Slack hasn't said a word of yet, as Joel first steps
            // in, has Write in Slack's place held, looking, leading the ways
            // to reach them, so it lights there rather than coming in below.
            // The daemon serves that place for a guest nobody knows, so
            // People makes no row of it.
            what: "Write in Slack's place is held while Slack is asked",
            run: () => {
                launcher.held = [{ row: { component: "person",
                    person: { emails: ["unasked@example.com"] } } }];
            },
            holds: () => slackOf("unasked@example.com") !== null,
            check: () => {
                const held = people.servedActs({ key: "unasked@example.com",
                    emails: ["unasked@example.com"] }, "slack");
                launcher.held = [];
                expect("held dimmed, looking in Slack, and leading",
                    held.length === 1 && held[0].name === "Write in Slack"
                    && held[0].gone === true && held[0].main === true
                    && held[0].side === "looking in Slack",
                    held.map(row => `${row.name} ${row.side} ${row.gone} ${row.main}`)
                        .join(", "));
            }
        },
        {
            // Whoever Joel's inside is watched, lent or not, and let go as
            // he leaves them or the launcher shuts, so the shell at rest
            // hears nothing of those he looked at.
            what: "only whoever Joel's inside is watched",
            check: () => {
                const zoe = people.personOf("Zoe@example.com");
                launcher.held = [{ row: { key: "calendar:meeting:standup" } },
                    { row: zoe }];
                expect("inside her, she's watched",
                    people.within.join() === "person:zoe@example.com", people.within.join());
                launcher.open = false;
                expect("shut, nobody is", people.within.length === 0, people.within.join());
                launcher.open = true;
                launcher.held = [];
                expect("left, nobody is", people.within.length === 0, people.within.join());
            }
        },
        // Such a one is no one of Slack's, so the daemon's record of them
        // makes no person a search finds.
        seeking("noone@example.com", "one Slack knows nobody by is found by no one", () => {
            const noone = found("noone@example.com");
            expect("nobody found", noone.length === 0, names(noone));
            expect("and nobody held",
                !people.persons().some(person => person.key === "noone@example.com"),
                names(people.persons()));
        }),
        {
            // Those listed change while the launcher's shut, as how
            // they stand does all day, and People makes no row unwanted,
            // so the first letter made every one changed: 111 to 154
            // rows, keys of 57 to 164 ms against 18 to 35 for letters
            // that made none (Joel's journal, 2026-11-14 to 17). Opened
            // at home, they're made once its sources have woken. Cal,
            // listed as called lately, favoured here stands for it.
            // Opened over a viewer's command line, where typing never
            // searches People, nobody is made.
            what: "one listed who changed while shut isn't made over a viewer",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                // Tuple's id for him (checks/people.nix's snapshot).
                tuple().favoured = ({ "105": { wanted: true, key: "person:cal@example.com" } });
                root.shutRows = people.tally.rows;
                launcher.viewing = true;
                root.opensAt = Date.now();
                root.framesBefore = launcher.framesAsked;
                launcher.open = true;
            },
            // A few frames' room for what's made after it opens.
            holds: () => Date.now() - root.opensAt > 200,
            check: () => {
                expect("no frame asked for", launcher.framesAsked === root.framesBefore,
                    `${launcher.framesAsked - root.framesBefore} asked`);
                launcher.open = false;
                launcher.viewing = false;
                expect("nobody made", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
            }
        },
        {
            what: "one listed who changed while shut isn't made inside a place",
            run: () => {
                launcher.held = [{ row: { key: "calendar:meeting:standup" } }];
                root.opensAt = Date.now();
                root.framesBefore = launcher.framesAsked;
                launcher.open = true;
            },
            holds: () => Date.now() - root.opensAt > 200,
            check: () => {
                expect("no frame asked for", launcher.framesAsked === root.framesBefore,
                    `${launcher.framesAsked - root.framesBefore} asked`);
                launcher.open = false;
                launcher.held = [];
                expect("nobody made", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
            }
        },
        {
            what: "one listed who changed while shut isn't made stepping into a place",
            run: () => {
                launcher.entering = ({ key: "calendar:meeting:standup" });
                root.opensAt = Date.now();
                root.framesBefore = launcher.framesAsked;
                launcher.open = true;
            },
            holds: () => Date.now() - root.opensAt > 200,
            check: () => {
                expect("no frame asked for", launcher.framesAsked === root.framesBefore,
                    `${launcher.framesAsked - root.framesBefore} asked`);
                launcher.open = false;
                launcher.entering = null;
                expect("nobody made", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
            }
        },
        {
            // As the launcher keeps an opening, its sources wake a slice a
            // frame before it opens and until after, and nobody is made
            // until they have.
            what: "one listed who changed while shut waits out the waking",
            run: () => {
                launcher.waking = true;
                root.opensAt = Date.now();
                launcher.open = true;
            },
            holds: () => Date.now() - root.opensAt > 200,
            check: () => {
                expect("nobody made while waking", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                launcher.waking = false;
            }
        },
        {
            what: "one listed who changed while shut is made once the opening's woken",
            holds: () => people.listedAhead(),
            check: () => {
                const listed = people.listedPersons().map(person => person.key);
                expect("he's listed", listed.includes("cal@example.com"), listed.join(", "));
                expect("opening at home, unwanted, makes their rows ahead",
                    people.tally.rows > root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                const typed = people.tally.rows;
                launcher.wanting = true;
                void people.all;
                people.gather("q");
                expect("so the first letter makes none", people.tally.rows === typed,
                    `${people.tally.rows - typed} rows made: `
                    + people.tally.lately.slice(typed - people.tally.rows).join(", "));
            }
        },
        {
            // With no budget, each slice makes one row, so the listing
            // takes a frame for each of them and is still made whole.
            what: "a listing longer than a slice is made a slice a frame",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({});
                root.shutRows = people.tally.rows;
                people.aheadBudget = 0;
                root.framesBefore = launcher.framesAsked;
                launcher.open = true;
            },
            holds: () => people.listedAhead(),
            check: () => {
                people.aheadBudget = 8;
                const listed = people.listedPersons().length;
                const frames = launcher.framesAsked - root.framesBefore;
                // One for the merge, which spends the budget, then one a
                // row.
                expect("a frame a row", listed > 1 && frames === listed + 1,
                    `${frames} frames for ${listed} listed`);
                expect("his row made", people.tally.rows > root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                const typed = people.tally.rows;
                launcher.wanting = true;
                void people.all;
                people.gather("q");
                expect("so the first letter makes none", people.tally.rows === typed,
                    `${people.tally.rows - typed} rows made`);
            }
        },
        {
            what: "a listing is made ahead where no frame comes",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({ "105": { wanted: true, key: "person:cal@example.com" } });
                root.shutRows = people.tally.rows;
                people.aheadBudget = 0;
                launcher.framesCome = false;
                launcher.open = true;
            },
            holds: () => people.listedAhead(),
            check: () => {
                launcher.framesCome = true;
                people.aheadBudget = 8;
                const listed = people.listedPersons().length;
                expect("the fallback ran every slice",
                    listed > 1 && people.ahead.fallbacks === listed + 1,
                    `${people.ahead.fallbacks} for ${listed} listed`);
                expect("his row made", people.tally.rows > root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
            }
        },
        {
            // A frame niri sends late, after the fallback ran its slice,
            // runs none of its own.
            what: "a frame come late after the fallback runs no slice",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({});
                root.shutRows = people.tally.rows;
                people.aheadBudget = 0;
                launcher.framesHeld = true;
                launcher.open = true;
            },
            holds: () => people.ahead.fallbacks >= 3,
            check: () => {
                // The newest frame is the live wait's, which runs a slice
                // unless the fallbacks already made the listing.
                const live = people.listedAhead() ? 0 : 1;
                root.slicesBefore = people.ahead.slices;
                launcher.frame();
                expect("the late frames ran nothing",
                    people.ahead.slices === root.slicesBefore + live,
                    `${people.ahead.slices - root.slicesBefore} slices more, ${live} live`);
                launcher.framesHeld = false;
            }
        },
        {
            what: "the listing a late frame met is made once",
            holds: () => people.listedAhead(),
            check: () => {
                people.aheadBudget = 8;
                const listed = people.listedPersons().length;
                expect("a slice a row and one for the merge",
                    people.ahead.at === listed && people.ahead.slices === listed + 1,
                    `${people.ahead.slices} slices for ${listed} listed`);
            }
        },
        {
            // Shut part way, what was waiting ends, and opened again
            // while its sources wake, nobody is made until they have.
            what: "a listing shut part way and opened waking makes nobody",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({ "105": { wanted: true, key: "person:cal@example.com" } });
                people.aheadBudget = 0;
                launcher.framesHeld = true;
                launcher.open = true;
                launcher.frame();
                launcher.frame();
                root.shutRows = people.tally.rows;
                launcher.open = false;
                launcher.waking = true;
                launcher.open = true;
                launcher.frame();
                root.opensAt = Date.now();
            },
            // Past the fallback's 33 ms.
            holds: () => Date.now() - root.opensAt > 100,
            check: () => {
                launcher.frame();
                expect("nobody made while waking", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                launcher.framesHeld = false;
                launcher.waking = false;
            }
        },
        {
            what: "a listing shut part way is made whole once woken",
            holds: () => people.listedAhead(),
            check: () => {
                people.aheadBudget = 8;
                expect("listed again since it woke", people.ahead.slices > 0,
                    `${people.ahead.slices} slices`);
            }
        },
        {
            // Woken with its choices stale, the launcher freshens them the
            // frame after, and the first slice waits for the one after
            // that.
            what: "the first slice after the waking leaves the freshen its frame",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({});
                launcher.framesHeld = true;
                launcher.choicesStale = true;
                launcher.waking = true;
                launcher.open = true;
                launcher.waking = false;
                root.slicesBefore = people.ahead.slices;
                launcher.frame();
                root.slicesFreshened = people.ahead.slices;
                launcher.frame();
            },
            holds: () => true,
            check: () => {
                launcher.framesHeld = false;
                launcher.choicesStale = false;
                expect("no slice on the freshen's frame",
                    root.slicesFreshened === root.slicesBefore,
                    `${root.slicesFreshened - root.slicesBefore} slices`);
                expect("a slice on the frame after",
                    people.ahead.slices > root.slicesBefore || people.listedAhead(),
                    `${people.ahead.slices} slices`);
            }
        },
        {
            // Opened into a place, as a chord does, nobody is made; back
            // home, they are.
            what: "back home from a place, the listing is made ahead",
            run: () => {
                launcher.open = false;
                launcher.wanting = false;
                tuple().favoured = ({ "105": { wanted: true, key: "person:cal@example.com" } });
                launcher.held = [{ row: { key: "calendar:meeting:standup" } }];
                root.shutRows = people.tally.rows;
                launcher.open = true;
                root.opensAt = Date.now();
            },
            holds: () => Date.now() - root.opensAt > 100,
            check: () => {
                expect("nobody made in the place", people.tally.rows === root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
                launcher.held = [];
            }
        },
        {
            what: "back home from a place, the listing is made",
            holds: () => people.listedAhead(),
            check: () => {
                expect("his row made", people.tally.rows > root.shutRows,
                    `${people.tally.rows - root.shutRows} rows made`);
            }
        }
    ]

    // What Slack told the daemon of an address, as People reads it, or
    // null.
    function slackOf(address) {
        return people.recordFor(`person:${address}`)?.sources?.slack ?? null;
    }
    // Tuple's source, as People made it.
    function tuple() {
        return people.sources.find(source => source.settings.name === "tuple");
    }
    // How many rows People had made once Slack was asked, the launcher
    // shut.
    property int shutRows: 0
    // When the launcher opened over a listing changed while shut, and
    // how many frames had been asked for by then.
    property real opensAt: 0
    property int framesBefore: 0
    // The listing ahead's slices before a late frame, and before the
    // freshen's frame passed.
    property int slicesBefore: 0
    property int slicesFreshened: 0

    // When the people daemon was stopped, and how many rows People had
    // made once it was gone.
    property real stoppedAt: 0
    property var stampsBefore: ({})
    property int goneRows: 0
    property var rowsBefore: ({})

    // How often People found more once asked, as the launcher hears it,
    // and how often before Tuple came to know Fay.
    property int foundMore: 0
    property int foundBefore: 0
    Connections {
        target: people
        function onFoundMore() {
            root.foundMore += 1;
        }
    }

    // How many merges and changes People had before a change heard while
    // nobody looks.
    property var mergedBefore: null
    // How many rows People had made once a search was first answered.
    property int madeBefore: 0
    // Who an unlisted address was the moment it was first asked after.
    property var unlistedFirst: undefined
    property int heardBefore: 0

    // The steps in order, each waited on up to 30 s from when it starts,
    // so a machine slowed by other work fails no step that came in time.
    property int step: 0
    property int left: 0

    function begin() {
        const now = steps[step];
        left = 600;
        try {
            if (now.run)
                now.run();
        } catch (error) {
            fail(`${now.what}: ${error.message}`);
            return;
        }
        waiting.start();
    }

    Timer {
        id: waiting

        interval: 50
        repeat: true
        onTriggered: {
            const now = root.steps[root.step];
            if (!now.holds || now.holds()) {
                stop();
                try {
                    if (now.check)
                        now.check();
                } catch (error) {
                    root.fail(`${now.what}: ${error.message}`);
                    return;
                }
                root.step += 1;
                if (root.step === root.steps.length)
                    Qt.callLater(() => Qt.exit(0));
                else
                    root.begin();
            } else {
                root.left -= 1;
                if (root.left === 0) {
                    stop();
                    // Those listed too, with how each stands, since a
                    // shut launcher's home lists no one.
                    const listed = people.listedPersons()
                        .map(person => `${person.key} `
                            + `${(person.stood ?? people.standOf(person))?.said ?? "?"}`);
                    root.fail(`never came: ${now.what}: home ${root.names(people.all)}`
                        + ` (${root.sides(people.all)}), sought ${people.sought.words}`
                        + `, pressing "${people.pressing}", listed ${listed.join(", ")}`);
                }
            }
        }
    }

    Component.onCompleted: begin()
}
