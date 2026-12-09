// People, the launcher's place for everyone Joel deals with, found by
// typing "people" or a name: one person per email address, however many
// programs know them (Person.js joins them), each the same row wherever
// it shows. The programs are its sources (PersonSource.qml), made from
// the files jitsusama.people.sources names, in their order; none is named
// here.
//
// With nothing typed it holds the favourites, then whoever there's been
// something with, the last first (VKCF3Z's design, RSCH-20261028-2NK1E5,
// waiting on Joel). Typing finds anyone any source knows by name or
// address, those listed first. Each says how they stand at the right,
// when a source says, and their address below. Return steps in, as the
// right arrow does, never calling by itself: inside, every way this
// machine reaches them, in the sources' order (calling before mail before
// chat), their page in each source that keeps one, what waits between
// them, their next meeting, when they last met, what they last wrote each
// other, whether they're a favourite,
// then each address to copy, last as every Copy is. Each thing is drawn
// by its own row, so a mail is Mail's row and a meeting the meeting's.
// Their details, every address and each source's facts, are in the
// drawer beside the row, which the daemon serves ready for anyone it
// lists or finds (drawer.rs).
//
// A source the people daemon holds (`daemonHolds`, as Tuple's, Google's
// and Slack's) is read from the daemon, never held whole here: only those
// it lists with nothing typed, watched as they change, those a search
// finds, asked of the daemon as each text is typed, and whoever Joel
// steps into, asked of every source then. One the daemon serves whole, as
// Slack's, has no file: its acts, what's between them and how they stand
// are drawn as served, no row of its made here.
// Holding Tuple's 7,731 contacts here made 23,276 rows at each opening
// and held Joel's first key a second (2026-10-31, 09:31).
//
// Long because it still merges and ranks the people of a source the
// daemon doesn't hold, as one a machine's own repository brings may be;
// what works on plain values lives apart, in Person.js, Recent.js and
// Zones.js. It shrinks as the daemon serves a person's insides too.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import KeyTimes
import "../Fuzzy.js" as Fuzzy
import "../Hearing.js" as Hearing
import "../When.js" as When
import "Person.js" as Person
import "Placed.js" as Placed
import "ReadyRows.js" as Ready
import "Recent.js" as Recent
import "Zones.js" as Zones

Provider {
    id: provider

    what: "person"

    collection: Words.collection("people")

    // The sources, made from their files as the shell starts; one that
    // fails to load is said and skipped, so the rest still answer.
    property var sources: []

    Component.onCompleted: {
        const made = [];
        for (const listed of settings.sources ?? []) {
            const file = listed.file === false ? servedSource
                : Qt.createComponent(`people/${listed.name}.qml`);
            if (file.status !== Component.Ready) {
                console.error(`People's ${listed.name} couldn't load: ${file.errorString()}`);
                continue;
            }
            // Given its place, which draws what the daemon serves of a
            // source with no file of its own.
            made.push(file.createObject(provider, { settings: listed, place: provider }));
        }
        sources = made;
    }

    // A source the daemon serves whole, its part of someone drawn by
    // PersonSource's own acts, between and firsts from what it served.
    Component {
        id: servedSource

        PersonSource {
            daemonHolds: true
        }
    }

    // What a source serves ready, an act or a thing between them, made a
    // row as every place makes a served row, so its words and acts are
    // the one form's. It watches nothing: the records are the people
    // daemon's, read here.
    ReadyRows {
        id: servedRows

        socket: ""
        place: "people"
        active: false
        maker: provider
    }

    // Whoever Joel steps into, asked of every source through the daemon as
    // he does, and watched while he's inside them, so what a source learns
    // of them only once asked, as Slack's act, comes as it changes. Each
    // address is asked at most once a minute.
    Daemon {
        id: stepper

        socket: book.socket
        kind: "person"
        watching: ({ keys: [] })
        ahead: provider.within
        // Nothing heard with the launcher shut wakes the shell, as one told
        // just after it shut would, since nobody's looking. It's its being open
        // rather than People's being wanted, since a person lent to mail or
        // a meeting is stepped into where People's own rows aren't.
        onHeard: {
            if (provider.launcher?.open)
                provider.changed();
        }
    }
    // The keys of whoever Joel's inside now, wherever they were lent: as he
    // leaves them, or the launcher shuts, their watch goes, so the shell at
    // rest hears nothing of those he looked at.
    readonly property var within: {
        const launcher = provider.launcher;
        const steps = launcher && provider.openHere() ? launcher.held ?? [] : [];
        // Walked by hand, since what the launcher holds is a list QML
        // lends, which has no flatMap.
        const keys = [];
        for (const step of steps) {
            if (step.row?.component !== "person")
                continue;
            for (const email of step.row.person?.emails ?? []) {
                const key = `person:${Person.address(email)}`;
                if (!keys.includes(key))
                    keys.push(key);
            }
        }
        return keys;
    }
    // When each key was last asked as Joel stepped in. Plain, so keeping
    // them notifies nothing.
    readonly property var steps: ({ asked: {} })
    function stepIn(person) {
        if (heldBy.length === 0)
            return;
        const now = Date.now();
        const asked = steps.asked;
        const keys = person.emails.map(email => `person:${Person.address(email)}`)
            .filter(key => !(asked[key] > now - 60000));
        if (keys.length === 0)
            return;
        for (const key of keys)
            asked[key] = now;
        // Answered, or given up on, what each source said of them is drawn.
        stepper.get(keys, 5000, () => provider.changed());
    }

    // The people daemon, asked what a search finds, its answers given to
    // the search alone. It watches nothing: those listed come whole from
    // the lister below.
    Daemon {
        id: book

        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/people.sock`
        kind: "person"
        live: false
    }

    // Those listed with nothing typed, kept ready by the people daemon
    // (its listing kind): each one's row in the form every daemon's rows
    // take (ready-rows.md), and their record, as one person with how they
    // stand and what every source told of them, told whole once and after
    // only what changed. So the shell neither merges nor orders
    // them: with 600 people in Qt's engine, merging everyone took the GUI
    // thread 26 to 38 ms, and ordering those listed 19 more (2026-11-10).
    // It's said when the daemon stops answering, and those it last listed
    // stay listed until it answers again.
    Daemon {
        id: lister

        socket: book.socket
        kind: "listing"
        answersWhole: true
        onStateChanged: {
            if (state === "not answering") {
                console.warn("People: the people daemon isn't answering, "
                    + "so those listed are as it last said");
                quiet.restart();
            } else {
                quiet.stop();
                provider.unanswered = false;
            }
        }
        onHeard: (changed, gone) => provider.nameAll(changed, gone)
    }
    // Who the daemon has named, by key, as their name and addresses, to
    // tell a change to who someone is from a change to how they stand.
    // Plain, so keeping it notifies nothing.
    readonly property var namesHeld: ({})
    // Counts each change to who the daemon names, for a binding asking
    // who an address is (whoIs), so a sender or a guest drawn before
    // People answered is named once it does (Y2YBTS, 2026-11-10); how
    // they stand changes far more often, and isn't counted, so it
    // remakes none of those rows.
    property int namesRevision: 0
    // Each listed person's row as the daemon last told it, by its key, and
    // those keys in the order each row's `order` says, each a change names
    // placed as it comes (Placed.js), never sorted. Plain, so keeping them
    // notifies nothing; listedRevision counts each time they're placed,
    // which is after the lister's revision moves, so nothing reads the
    // order before it's placed.
    readonly property var rowsHeld: ({})
    readonly property var placing: ({ keys: [] })
    property int listedRevision: 0
    function nameAll(changed, gone) {
        const rowsChanged = [];
        const rowsGone = [];
        for (const key of changed) {
            const record = lister.held[key];
            if (record?.kind === "row") {
                rowsHeld[key] = record.row;
                rowsChanged.push(key);
            }
        }
        for (const key of gone) {
            if (key in rowsHeld) {
                delete rowsHeld[key];
                rowsGone.push(key);
            }
        }
        placing.keys = Placed.placed(placing.keys, rowsHeld, rowsChanged, rowsGone);
        listedRevision += 1;
        let renamed = false;
        for (const key of changed) {
            const person = lister.held[key]?.person;
            if (!person)
                continue;
            const named = JSON.stringify([person.name, person.emails]);
            if (namesHeld[key] !== named) {
                namesHeld[key] = named;
                renamed = true;
            }
        }
        for (const key of gone) {
            if (key in namesHeld) {
                delete namesHeld[key];
                renamed = true;
            }
        }
        // Someone newly named may be one a place shows unlent, as a
        // meeting's guest served before google's people came, so each
        // place held is told to ask again: only a lent row shown was,
        // and Guests stayed served rows until the launcher shut
        // (RTOIMQ, 2026-11-12).
        if (renamed) {
            namesRevision += 1;
            heldAboveChanged();
        }
        // Who the daemon told whoIs of is asked again once anything's
        // heard, since what told the listing anew may have told them too,
        // and so is what was typed.
        unlisted.by = {};
        seekAgain();
    }
    // Whether the people daemon has been silent a second, so home says so:
    // a restart or a reconnect answers within it, and saying so at once
    // would blink the count away and back (VKCF3Z, 2026-11-10).
    property bool unanswered: false
    // What the head says of People while it's entered, as home's row says
    // it: the same words in both places, ahead of a find's count, and every
    // person's row as last listed, since a row that isn't someone would
    // throw off the rows' numbers (VKCF3Z, 2026-11-10).
    readonly property string pressing: unanswered ? Words.of("people").said.silent : ""
    Timer {
        id: quiet

        interval: 1000
        onTriggered: provider.unanswered = lister.state === "not answering"
    }
    // Counts each change the daemon says, for a source that keeps
    // something of its own until then (Tuple's favourites changed here).
    readonly property int revision: lister.revision

    // The names of the sources the daemon holds.
    readonly property var heldBy: sources.filter(source => source.daemonHolds)
        .map(source => source.settings.name)

    // What the daemon's search last found, for the words asked, best
    // first; and the words asked last, so each text is asked once.
    property var sought: ({ words: "", records: [] })
    property string seeking: ""
    // Those the search found, by key, for the rows they came with, each
    // the row it's listed as, saying how they stand and their time.
    readonly property var soughtOf: {
        const by = {};
        for (const record of sought.records)
            by[record.key] = record;
        return by;
    }
    // As many as a search is answered with, as the daemon does unasked.
    readonly property int soughtMost: 50

    // Everything the people are made from: the daemon's records, and each
    // source's people and how they stand. A change to any marks what's
    // made of them stale, to be made again only once something asks, so
    // a change nobody looks at merges no one: merging everyone took 26 to
    // 38 ms of the GUI thread at every change to any source's people,
    // open or shut, 600 of them in Qt's engine (2026-11-10).
    readonly property var heard: [listedRevision, sought].concat(sources.map(source =>
        [source.people, source.stands, source.standing]))
    onHeardChanged: {
        merging.stale = true;
        rowsOfEveryone.stale = true;
        heardRevision += 1;
        Qt.callLater(Hearing.putOff(lentTold));
    }
    // Timed from the earliest line whose change it tells (Hearing.js).
    readonly property var lentTold: Hearing.carried(() => provider.lentMoved())

    // A row People lends another place (personOf), as a mail's sender or a
    // meeting's guest, says how they stood as it was made, and stayed so
    // while shown (Y2YBTS, 2026-11-10). So while one shows, each place held
    // above it is told its rows changed as anyone's stand might have, and
    // asks for them again, the launcher pacing it; with none shown, or the
    // launcher shut, nothing is told and nothing made.
    function lentMoved() {
        lentStands += 1;
        const launcher = provider.launcher;
        const steps = launcher?.open ? launcher.held ?? [] : [];
        const lent = step => step.row.from !== provider && (step.rows ?? [])
            .some(row => row.component === "person" && row.person !== undefined);
        if (steps.some(lent))
            heldAboveChanged();
    }
    // Tells each place held above People's that its rows changed, so it
    // asks for them again, the launcher pacing it; with the launcher shut,
    // nothing.
    function heldAboveChanged() {
        const launcher = provider.launcher;
        const steps = launcher?.open ? launcher.held ?? [] : [];
        const holders = steps.map(step => step.row.from)
            .filter((from, at, all) => !!from && from !== provider && all.indexOf(from) === at);
        for (const holder of holders)
            holder.changed();
    }
    // Counts each change heard, for a binding that reads what's made.
    property int heardRevision: 0
    // How many times everyone was merged (`merges`), and how many times
    // one person was made from their records here (`each`), for a test to
    // bound: kept in a plain object, since a property written as `all` is
    // made would be read by it too, and loop.
    readonly property var merging: ({ stale: true, merges: 0, each: 0 })

    // Everyone the sources know as one person each, how they stand, and
    // each record read and each person by address, made again only when
    // asked after a change. Plain, so keeping it notifies nothing.
    function merged() {
        const kept = merging;
        if (!kept.stale)
            return kept;
        kept.records = readRecords();
        kept.recordOf = {};
        for (const record of kept.records)
            kept.recordOf[record.key] = record;
        const daemon = fromDaemon(kept.records);
        kept.persons = Person.merged(sources.map(source => ({
            name: source.settings.name,
            people: source.daemonHolds ? daemon.people[source.settings.name] : source.people
        })));
        kept.stands = sources.map(source => (source.daemonHolds
            ? daemon.stands[source.settings.name] : source.stands));
        kept.byEmail = {};
        for (const person of kept.persons) {
            for (const email of person.emails)
                kept.byEmail[email.toLowerCase()] = person;
        }
        kept.stale = false;
        kept.merges += 1;
        Report.say(`people holds ${kept.persons.length}`);
        return kept;
    }

    // Every record read from the daemon, once each: the latest search's
    // first, in its order, then those listed, the listing's order aside.
    function readRecords() {
        const by = {};
        const all = [];
        for (const record of sought.records.concat(Object.values(lister.held))) {
            if (record.gone || !record.sources || record.key in by)
                continue;
            by[record.key] = record;
            all.push(record);
        }
        return all;
    }

    // The record read for a key, found without making anyone, for a
    // source keeping something of its own until the daemon says it
    // (Tuple's favourites changed here). What a step-in got is read first
    // only while it's watched, as Joel's inside them; once he's left, what
    // the lister watches is newer, and what the step-in got is kept for
    // anyone nobody lists, till the next step-in asks again.
    function recordFor(key) {
        const stepped = stepper.held[key];
        const watched = stepped !== undefined && within.includes(key);
        return (watched ? stepped : null) ?? lister.held[key] ?? stepped
            ?? sought.records.find(record => record.key === key && !record.gone) ?? null;
    }

    // A held source's people and stands, from the records read, as a
    // source of its own gives them.
    function fromDaemon(records) {
        const people = {};
        const stands = {};
        for (const source of sources.filter(each => each.daemonHolds)) {
            const name = source.settings.name;
            people[name] = [];
            stands[name] = {};
            for (const record of records) {
                const entry = record.sources?.[name];
                // One Slack was asked about and knows nobody by is no one
                // of Slack's, so a search for their address finds no
                // person no source knows.
                if (!entry || !source.knows(entry))
                    continue;
                // The daemon keeps someone by their address, in the key,
                // or by the source's id for one who has none.
                const email = Person.address(entry.email || addressOf(record.key));
                const id = String(entry.id ?? "");
                const recent = entry.recent === true;
                // When each thing with them was, as Google's say, so one
                // listed here is listed by it (listedHere).
                const spans = entry.spans ?? [];
                people[name].push(email !== ""
                    ? { emails: [email], name: entry.name ?? "", recent: recent, spans: spans }
                    : { emails: [], id: id, name: entry.name ?? "", recent: recent,
                        spans: spans });
                stands[name][email !== "" ? email : `${name}:${id}`] = source.stood(entry);
            }
        }
        return { people: people, stands: stands };
    }

    // The address a record's key holds, or "" for one kept by a source's
    // id, as `person:tuple:108` is.
    function addressOf(key) {
        const kept = String(key).slice("person:".length);
        return kept.includes("@") ? kept : "";
    }

    // What a held source told the daemon of someone, or null.
    function entryOf(person, name) {
        return entriesOf(person, name)[0] ?? null;
    }

    // What a held source told the daemon of each of someone's addresses.
    function entriesOf(person, name) {
        const keys = person.emails.length > 0 ? person.emails.map(email => `person:${email}`)
            : [`person:${person.key}`];
        return keys.map(key => {
            const entry = recordFor(key)?.sources?.[name];
            return entry ? Object.assign({ email: addressOf(key) }, entry) : null;
        }).filter(Boolean);
    }

    // What a source serves of someone, the entry of an address it knows
    // them by over one it's still asked about, or null.
    function servedEntry(person, name) {
        const all = entriesOf(person, name);
        return all.find(entry => entry.known !== false) ?? all[0] ?? null;
    }

    // A source's served acts for someone, each made as a served row's act
    // is, `main` where it leads the ways to reach them. One with no form
    // holds its place dimmed, saying why at its side, as Slack's Write in
    // Slack does once Slack knows nobody by their address, or while it's
    // asked and hasn't said, the place the people daemon holds for it
    // (its held.rs).
    function servedActs(person, name) {
        const key = `person:${person.key}`;
        return (servedEntry(person, name)?.acts ?? []).map(one => {
            if (Ready.actForm(one) === "")
                return thing({
                    key: one.key,
                    name: Words.name(one.key),
                    verb: Words.verb(one.key),
                    glyph: Words.glyph(one.key),
                    hue: "action",
                    gone: true,
                    side: String(one.side ?? ""),
                    main: one.main === true,
                    later: true,
                    run: () => {}
                });
            const row = servedRows.actRow(key, one);
            row.main = one.main === true;
            return row;
        });
    }

    // What a source serves between Joel and someone, under any of their
    // addresses, each once by its key and the oldest first. The people
    // daemon serves each address's so (its between.rs), so here they're
    // only taken together; one address's alone is already in order.
    // Taking several together is a stopgap that orders rows here: no
    // source the daemon holds says one person goes by several addresses
    // today, so only the tests reach it. The first source that does has
    // the people daemon join that person's addresses and serve what's
    // between them per person, and this sort goes in that change.
    function servedThings(person, name) {
        const entries = entriesOf(person, name);
        if (entries.length === 1)
            return entries[0].between ?? [];
        const by = {};
        for (const entry of entries) {
            for (const one of entry.between ?? []) {
                if (one?.key && !(one.key in by))
                    by[one.key] = one;
            }
        }
        return Object.values(by).sort((one, other) => (one.at ?? 0) - (other.at ?? 0));
    }

    // Whether a served thing waits now: theirs on Joel however long ago,
    // and his on them `until` then.
    function waitsNow(one, now) {
        return !!one.waits && (one.waits.until === undefined || one.waits.until > now);
    }

    // A source's served things with someone as their rows, as its `recent`
    // gives them, or only those that wait, as its `unread` does.
    function servedBetween(person, name, waiting) {
        const now = Date.now();
        return servedThings(person, name).filter(one => !waiting || waitsNow(one, now))
            .map(one => ({
                at: one.at, row: servedRows.thing(one.row, one.key), kind: one.kind,
                mine: one.mine === true, one: one.one === true, what: one.what ?? ""
            }));
    }

    // The first of a source's served things for their drawer, with no row
    // made: the oldest that waits now, the first of those served oldest
    // first, since what waits turns with the clock, and the newest they
    // met at, the newest of each address's `met` as the people daemon
    // serves it ready.
    function servedFirsts(person, name) {
        const now = Date.now();
        const wait = servedThings(person, name).find(one => waitsNow(one, now)) ?? null;
        const met = entriesOf(person, name).map(entry => entry.met).filter(Boolean)
            .reduce((newest, one) => newest && newest.at >= one.at ? newest : one, null);
        return {
            wait: wait ? {
                at: wait.at, name: wait.row?.name ?? "", what: wait.what ?? "",
                mine: wait.mine === true,
                opens: (wait.row?.acts ?? []).find(one => typeof one.open === "string")?.open
            } : null,
            met: met
        };
    }

    // Asks the daemon for whoever the words find, once a text; the answer
    // comes within milliseconds and is searched as the rest are, so a
    // search never waits on it. With the daemon gone the text is asked
    // again once it's back.
    // Asked `again`, the answer is searched again only when it finds
    // others than it found before.
    function seek(typed, again) {
        const words = String(typed).trim().toLowerCase();
        if (heldBy.length === 0 || words === "" || words === seeking)
            return;
        seeking = words;
        seekAt = Date.now();
        book.find({ ask: "search", kind: "person", words: words, limit: soughtMost }, answer => {
            if (seeking !== words)
                return;
            if (answer === null) {
                seeking = "";
                return;
            }
            const before = sought.words === words ? keysOf(sought.records) : null;
            // With how those listed were placed as it came, so a search
            // answered before someone was listed finds them still (gather).
            sought = { words: words, records: answer.records ?? [], listed: listedRevision };
            if (again !== true || keysOf(sought.records) !== before)
                foundMore(Date.now() - seekAt < freshFor);
        });
    }
    function keysOf(records) {
        return records.map(record => record.key).join("\n");
    }
    // Whether the daemon's answer to the words last sought is still on its
    // way, for a terminal's `launcher find` (Provider.qml's findingStill):
    // a search here never waits on it, so it awaits none.
    function findingStill(letters) {
        return seeking !== "" && sought.words !== seeking;
    }
    // The words last asked, asked again as the daemon hears anything while
    // the launcher is open, so someone it comes to know after they were
    // typed is found without typing again: Google's people, which came 14
    // s after a name was typed once google-people's look for Google's
    // daemon had backed off, never showed until the words changed
    // (80ECO2, 2026-11-11, vm-desktop-looks-plates). A stopgap until the
    // people daemon ranks everyone itself and streams a held search's
    // answer as it changes, by Fri 13 Nov 18:00.
    function seekAgain() {
        if (seeking === "" || !provider.launcher?.open)
            return;
        const words = seeking;
        seeking = "";
        seek(words, true);
    }
    property real seekAt: 0
    // How soon an answer is ranked as the key's own search: it most often
    // comes in 2 ms, before the key's first frame (427IH3, 2026-10-31).
    readonly property int freshFor: 50

    // Everyone shown, one person each: those the sources give, and those
    // read from the daemon. How many is said as they're merged, for a
    // test to bound.
    function persons() {
        return merged().persons;
    }

    // And each as a row, by key, its name and addresses made ready to
    // match only when first searched, made only when a search looks
    // through them, never for a change nobody searches: a crowd said anew
    // made every row again each time, the launcher open or not, 813 to
    // 2,595 of them an opening on Joel's shell (2026-11-08). Each is kept
    // while the person reads the same. Plain, so keeping notifies nothing.
    readonly property var rowsOfEveryone: ({ rows: [], stale: true, keeping: keeper() })
    function everyone() {
        const made = rowsOfEveryone;
        if (made.stale) {
            // Those listed are found as their rows are listed, which the
            // shell's start made (warming) and keeps: made again here, a
            // new shell's first letter made every one of them a second
            // time, 136 to 138 of 139 rows on Joel's laptop (his journal,
            // 2026-11-13 06:14 to 14:13).
            const listed = listedRowsOf();
            keepingBegun(made.keeping);
            made.rows = persons().map(person => {
                const row = listed[person.key];
                if (row)
                    return row;
                // One only the daemon's sources know comes with the row a
                // search finds them as, and its drawer, kept while their record says the
                // same, which the daemon stamps (`stamp`) anew only when a source
                // says anything new of them, a restart of it included, so each
                // search's answer remakes none it found before; and let go once
                // no answer holds it.
                // The rest are merged here from what a source the daemon
                // doesn't hold gives: Slack's are the daemon's, so someone
                // Slack found once is held only while listed or found, and
                // a first letter makes no row for them.
                // One saying their time is kept through the minutes, as
                // one listed is, since the time runs on as it's drawn.
                const record = readyFor(person);
                return record ? keptAlike(made.keeping, person.key,
                    [record.key, record.stamp],
                    () => provider.made(person, Person.standing(person, []), record.row,
                        () => record.drawer))
                    : keptOr(made.keeping, person.key, JSON.stringify(person),
                        () => provider.made(person, Person.standing(person, [])));
            });
            keptOnly(made.keeping);
            made.stale = false;
        }
        return made.rows;
    }

    // The rows of those listed, as listed now, by who each is.
    function listedRowsOf() {
        const by = {};
        for (const row of listedNow())
            by[row.person.key] = row;
        return by;
    }

    // The daemon's record for one only its sources know, when it came
    // with their row, or null.
    function readyFor(person) {
        const record = soughtOf[`person:${person.key}`];
        const ready = record?.row && !record.gone;
        return ready && person.from.every(name => heldBy.includes(name)) ? record : null;
    }

    // How each stands, which changes often, read from every source in
    // order, so the first that says is believed.
    function standOf(person) {
        return Person.standing(person, merged().stands);
    }

    // Those listed with nothing typed, as they stand now, the last thing
    // with each measured as they're listed rather than kept up with the
    // clock. Each is kept while the person and how they stand read the
    // same, as everyone's are, so a change remakes only those it changed;
    // and they're made only while they're wanted (Provider.qml's wanted),
    // or as they're asked for, so a change nobody sees makes none and
    // refreshes nothing. Listing them writes into keptListed, a plain
    // object that's never reassigned, so writing it notifies nothing and
    // can't loop (Provider.qml's keeper).
    readonly property var all: provider.wanted && heardRevision >= 0 ? listedNow() : []
    onAllChanged: {
        if (provider.wanted)
            changed();
    }
    function listedNow() {
        // Listed and standing as when last asked, they're the same rows,
        // with no one's text written again to find so.
        const listed = listedPersons();
        if (listedRows.from === listed)
            return listedRows.rows;
        keepingBegun(keptListed);
        const own = ownedHere();
        const rows = listed.map(person => listedRow(person, own));
        keptOnly(keptListed);
        // A listing that changed no one's row leaves the rows as they
        // were, so it tells the launcher nothing.
        const same = rows.length === listedRows.rows.length
            && rows.every((row, at) => row === listedRows.rows[at]);
        listedRows.from = listed;
        if (same)
            return listedRows.rows;
        listedRows.rows = rows;
        return rows;
    }
    // Those a source holds something of its own for, as a favourite
    // changed here until Tuple says it, are the only ones drawn here while
    // they're merged here; everyone else is drawn as the daemon serves them
    // and kept by its stamp either way. Kept by a key of each way's own,
    // every listed row was made again at each Favourite flipped and once
    // more when Tuple said it.
    function ownedHere() {
        const own = {};
        for (const source of sources) {
            for (const id in source.standing ?? {})
                own[source.standing[id].key] = true;
        }
        return own;
    }
    // One listed person's row, kept while it reads the same.
    function listedRow(person, own) {
        // One the daemon listed comes with their row ready, kept while
        // their record says what it said, by the stamp the daemon gives it
        // (listing.rs's `listing`) rather than by the record held: started
        // again, the daemon tells each source's part as it comes, each a
        // new record, though the last says all the first did. So nothing
        // about them is written out again to find it the same, and nothing
        // of the row is worded here. Their row reads only what their
        // record says, but for its order, which places it and is read no
        // further, so it's kept by the record's stamp.
        const record = own[`person:${person.key}`] ? null
            : lister.held[`person:${person.key}`];
        const ready = record ? rowsHeld[`row:people:${person.key}`] : null;
        // One saying their time is kept through the minutes too, since it
        // runs on as it's drawn (`ticking`).
        if (ready)
            return keptAlike(keptListed, person.key, [record.stamp ?? record],
                () => made(person, person.stood, ready,
                    () => Ready.drawerServed(ready, lister.held)));
        const stood = person.stood ?? standOf(person);
        return keptOr(keptListed, person.key, JSON.stringify([person, stood]),
            () => made(person, stood));
    }
    readonly property var keptListed: keeper()
    readonly property var listedRows: ({ from: null, rows: [] })

    // A drawer the daemon served, as the drawer draws one: its times said
    // as of now, a zone as the time there (`there`), and a fact that says
    // nothing, as the time in a zone tzdata doesn't know, left out.
    function drawnFrom(served) {
        const words = Object.assign({ zone: zone => provider.there(zone) },
            Words.field.times ?? {});
        const drawn = Ready.drawerOf(served, Date.now(), words);
        if (drawn)
            drawn.facts = drawn.facts.filter(fact => fact.heading !== undefined
                || fact.value !== "");
        return drawn;
    }

    // The listed rows by key, so a search finds them as they stand.
    readonly property var known: {
        const by = {};
        for (const row of all)
            by[row.key] = row;
        return by;
    }

    // A person's row: their name, how they stand, their first address,
    // and Return the first way a source reaches them, asked as it's used,
    // so a row made for a search costs no source anything until then.
    // One the daemon listed or found is drawn as its ready row says
    // (`ready`), its drawer as the daemon serves it (`served`, read as
    // it's shown), which for anyone else is the one it served with them
    // (servedFor).
    function made(person, stood, ready, served = servedFor(person)) {
        const row = member({
            // A ready row's key is the daemon's; the person it is, which
            // Joel's picks remember, is its `thing`.
            key: ready?.thing ?? `person:${person.key}`,
            component: "person",
            name: ready?.name ?? person.name,
            person: person,
            glyph: ready ? Theme.glyph[ready.glyph]
                : stood.favourite ? Theme.glyph.favourite : Theme.glyph.person,
            hue: ready?.hue ?? "person",
            // A ready row's side is its items (ready-rows.md), said here as
            // one text until ReadyRows.qml draws items (Wed 11 Nov), their
            // zone as their time where it's apart from his.
            side: ready ? Ready.sideSaid(ready.side, Date.now(), rowWords) : stood.said,
            note: ready?.note ?? (person.name === person.email ? "" : person.email),
            nested: true,
            later: true,
            verb: "more",
            stays: true,
            // A person's insides ask every source and are found only from
            // inside them, so Ctrl+]'s look for where a row lives never
            // makes them (Catalogue.js's followsInto): the walk that kept
            // where every row lived made 18,693 of People's 19,461 rows at
            // home in Joel's morning (2026-11-09).
            parted: true,
            // Return answers their message Joel hasn't, where it was said,
            // and otherwise steps into them (VKCF3Z, 6ea9cd26: "Return
            // opens the conversation in Slack").
            run: () => {
                const answering = Person.answering(sources.map(source =>
                    source.firsts(person, provider)));
                if (answering?.opens)
                    Niri.spawn(["xdg-open", answering.opens]);
                else
                    provider.launcher?.enter(row);
            },
            verbs: () => provider.inside(person),
            targets: () => provider.inside(person)
        });
        // Their addresses, made ready to match when first searched, as the
        // name is, and kept while they read the same (Fuzzy.kept): everyone
        // is made again whenever a source knows anyone anew, as each mail
        // and meeting does, and making every address ready again was most
        // of a first search's time, 408 ms of "ma" (2026-10-30), since
        // nearly every address holds both letters.
        let also = null;
        Object.defineProperty(row, "also", {
            enumerable: true,
            get: () => also ?? (also = Fuzzy.kept(person.emails.join(" ")))
        });
        // Their details, made when first shown rather than for everyone each
        // time everyone is made. A source's answer that comes later makes
        // everyone again, and so this row, which reads it then. A row is
        // kept while the person reads the same, so the time where they are
        // is made again once its minute has passed. A function the drawer
        // calls (drawerOf) rather than a getter, which a copy of the row
        // would read, merging everyone for their facts (Y2YBTS, 2026-11-10).
        // The daemon serves every person's drawer, the line under their
        // name with it, so it merges nobody. Until it has served one, as
        // before its answer comes, they have none, since a drawer with
        // nothing in it shouldn't open.
        let details = null;
        let detailsAt = -1;
        row.drawer = () => {
            const minute = Math.floor(Date.now() / 60000);
            if (details === null || detailsAt !== minute) {
                details = drawnFrom(served());
                if (details)
                    details.facts = firstsOf(person).concat(details.facts ?? []);
                detailsAt = minute;
            }
            return details;
        };
        return Object.assign(row, {
            named: Fuzzy.letters([person.name.toLowerCase()]),
            mailed: Fuzzy.letters([person.emails.join(" ")])
        }, clocked(ready) ? ticking(ready.side, row.side) : {});
    }

    // tzdata's zones, as Clocks reads them (Zones.js), read once when a
    // person's time zone is first shown, and never watched, since the list
    // is built with the shell. Kept in a plain object, since the first
    // person whose time is shown is said inside `all`'s binding, and
    // writing a property it had just read looped it (Y2YBTS, 2026-11-12).
    // A person's zone comes from outside, a source's record, so it's read
    // through Zones.zoneOf, which takes only a zone the table holds as its
    // own: read bare, one named for a member every object has was safe only
    // by how the table was made (a council, 2026-12-09). A list that won't
    // read leaves the empty table, as Clocks has it, and is said the once:
    // thrown out of here, nothing was kept, so the file was read again and
    // the throw made again for each person with a zone, inside their row's
    // making (the council on that change).
    readonly property var zonesRead: ({ zones: null })
    function zones() {
        if (zonesRead.zones === null) {
            const list = Zones.tableOf(settings.zones ? read(zonesFile) : "");
            if (list.unread !== "")
                console.warn("People: the time zones' list wouldn't read "
                    + `(${list.unread}), so nobody's time is told`);
            zonesRead.zones = list.table;
        }
        return zonesRead.zones;
    }

    // The time in a zone by tzdata's name, as now, and how far it is from
    // here: "14:05, 5 h ahead", or "" for a zone the list doesn't know.
    function there(id) {
        const zone = Zones.zoneOf(zones(), id);
        if (!zone)
            return "";
        const now = Date.now();
        const [minutes] = Zones.standing(zone, Math.floor(now / 1000));
        const here = -new Date(now).getTimezoneOffset();
        return `${Zones.clock(new Date(now + minutes * 60000))}, ${Zones.apart(minutes - here)}`;
    }

    // Someone's time at their row's side, "London · 17:02", or "" where
    // it's his own or the list doesn't know their zone (Person.js's
    // awaySide).
    function away(id, now = Date.now()) {
        const zone = Zones.zoneOf(zones(), id);
        if (!zone)
            return "";
        const [minutes] = Zones.standing(zone, Math.floor(now / 1000));
        const here = -new Date(now).getTimezoneOffset();
        return Person.awaySide(id, minutes - here, Zones.clock(new Date(now + minutes * 60000)),
            Words.name("people:away"));
    }

    // The words a row's side is said in: the launcher's times, and a zone
    // as `away` says it.
    readonly property var rowWords: Object.assign({ zone: (zone, now) => provider.away(zone, now) },
        Words.field.times ?? {})

    // Whether a ready row says their time, so its side runs on.
    function clocked(ready) {
        return (ready?.side ?? []).some(item => item?.as === "zone");
    }

    // A side saying someone's time runs on as it's drawn, as a running
    // stopwatch's does (Launcher.qml's `counts`), said again only once its
    // minute has passed, so the row is made once rather than as each
    // minute turns: kept by the minute, the first letter after an idle one
    // made every listed row saying a time again, 117 rows in 13 to 20 ms
    // of Joel's first letters (his journal, 2026-11-16 10:18 and 11:13).
    // Its `side` stays what it said when made, and gives the column its
    // room. It's said afresh at its first drawing, since a minute may have
    // turned since it was made, and never as of a clock behind the wall's,
    // as the launcher's is for its first tenth after an opening. Made here
    // rather than in made(), so the closure keeps only the side's items
    // (Member.js's preparing says why).
    function ticking(items, first) {
        let said = first;
        let minute = NaN;
        return {
            sideWidest: first,
            counts: drawn => {
                const now = Math.max(drawn, Date.now());
                const at = Math.floor(now / 60000);
                if (at !== minute) {
                    said = Ready.sideSaid(items, now, rowWords);
                    minute = at;
                }
                return said;
            }
        };
    }

    // The minute, moved on while People is wanted, which only a listing
    // merged here reads (listedHere): someone's call ending moves them in
    // it, so `all` asks again as each minute turns. Rows aren't made again
    // for it, since a time runs on as it's drawn (`ticking`).
    property int minute: Math.floor(Date.now() / 60000)
    Timer {
        running: provider.wanted
        repeat: true
        interval: 60000 - Date.now() % 60000
        onTriggered: {
            provider.minute = Math.floor(Date.now() / 60000);
            interval = 60000 - Date.now() % 60000;
        }
        onRunningChanged: {
            if (!running)
                return;
            interval = 60000 - Date.now() % 60000;
            provider.minute = Math.floor(Date.now() / 60000);
        }
    }

    FileView {
        id: zonesFile
        path: provider.settings.zones ?? ""
        blockLoading: true
        printErrors: false
    }

    // Every source's acts for them, in the one order.
    function acts(person) {
        return Person.acts(sources.map(source => source.acts(person, provider)));
    }

    // What the right arrow lists: what waits between them first, since it
    // needs him (VKCF3Z, 17e0f150), then every way to reach them, their
    // pages, their next meeting, when they last met and what they last
    // wrote each other (VKCF3Z, 0cea8a93), whether they're a favourite,
    // then each address to copy, last as every Copy is. An address wears
    // its mark, though it's a figure, so the page's column of marks never
    // breaks on its last row (VKCF3Z, 2026-11-08).
    function inside(person) {
        stepIn(person);
        const addresses = person.emails.map((email, at) => copyRow({
            key: `fact:person:email:${at}`,
            name: email,
            side: person.emails.length === 1 ? "their email" : "one of their emails",
            glyph: Theme.glyph.email,
            marked: true
        }));
        const had = between(person);
        return had.waiting.concat(acts(person), pages(person), had.since, favourite(person),
            addresses);
    }

    // Their page in each source that keeps one and knows them, in the
    // sources' order, each Open in that source: a look that leaves them as
    // they are, so after the ways to reach them and before what's with
    // them (VKCF3Z, a91b2722). It opens in the browser, closing the
    // launcher. While a source is still finding out, its row stands in
    // place, dimmed, saying so, and lights there once it answers.
    function pages(person) {
        const looking = Words.of("verb:person:page").said?.looking ?? "";
        return sources.map(source => {
            // Asked first, as asking for the page is what starts a look-up.
            const link = source.page(person);
            return { source: source, link: link, looking: link === "" && source.looking(person) };
        }).filter(each => (each.link !== "" || each.looking) && each.source.called !== "")
            .map(each => thing(Object.assign({
                key: `verb:person:page:${each.source.settings.name}`,
                name: Words.name("verb:person:page", "", { source: each.source.called }),
                verb: Words.verb("verb:person:page"),
                glyph: Words.glyph("verb:person:page"),
                hue: "action",
                later: true,
                run: () => Niri.spawn(["xdg-open", each.link])
            }, !each.looking ? {} : {
                // Dimmed, so Return does nothing until it lights.
                gone: true,
                side: looking.replace("{source}", each.source.called),
                run: () => {}
            })));
    }

    // Whether they're a favourite, a switch, from the first source that
    // keeps favourites and knows them.
    function favourite(person) {
        const kept = sources.map(source => source.favourite(person, provider)).find(Boolean);
        return kept ? [kept] : [];
    }

    // The drawer the daemon served for someone, read as it's shown, so a
    // row made in a binding reads nothing more there: their ready row's,
    // listed, else the one a search or a Known ask came with, else null.
    // One served none yet, as someone Slack named that no search found,
    // is asked after as whoIs asks, and the answer remakes their row.
    function servedFor(person) {
        const key = `person:${person.key}`;
        return () => {
            const ready = lister.held[key] ? rowsHeld[`row:people:${person.key}`] : null;
            const listed = ready ? Ready.drawerServed(ready, lister.held) : null;
            const served = listed ?? soughtOf[key]?.drawer ?? unlisted.drawers[key] ?? null;
            if (served === null && person.email)
                unlistedOf(person.email.toLowerCase());
            return served;
        };
    }

    // The person an address is, as their one row, for a thing that names
    // them, as a mail's sender or a meeting's guests (Mail.qml,
    // Calendar.qml): null when no source knows them, so nothing is listed
    // that can't step in. Asked of any provider holding `personOf`, so a
    // machine without People lists no one.
    function personOf(email) {
        const person = whoIs(email);
        return person ? made(person, standOf(person)) : null;
    }

    // The person a row another place's daemon serves stands for, as a
    // meeting's guest or a mail's sender google serves with `"lends":
    // "person:<email>"` (ReadyRows.qml): their own row, as personOf makes
    // it, or null for any other thing or anyone People doesn't know, so the
    // served row stands (RTOIMQ and Y2YBTS, 2026-11-12). It's asked as each
    // such row is made, so it only looks up who's held: never a search,
    // and never the daemon, as whoIs asks after an unlisted address.
    function lent(thing) {
        const said = String(thing ?? "");
        if (!said.startsWith("person:"))
            return null;
        const address = said.slice("person:".length).trim().toLowerCase();
        const person = merged().byEmail[address] ?? unlisted.by[address] ?? null;
        return person ? made(person, standOf(person)) : null;
    }
    // Goes up whenever what lent() answers may have changed: who's named, or
    // how anyone stands while a row of theirs is lent (lentMoved), so
    // ReadyRows makes again only its rows that lend.
    readonly property int lentRevision: namesRevision + lentStands
    property int lentStands: 0

    // Who an address is, as People knows them, { key, name, emails, ... },
    // with no row made: for a count of a meeting's guests or a call's name
    // (Calendar.qml, Transcripts.qml), which made each one's whole row; null
    // when no source knows them.
    // It reads namesRevision, so a binding asking follows who's named.
    function whoIs(email) {
        if (namesRevision < 0)
            return null;
        const address = String(email ?? "").trim().toLowerCase();
        return merged().byEmail[address] ?? unlistedOf(address);
    }

    // Those the daemon holds and doesn't list, as a guest seen only at a
    // meeting still to come, by address, as whoIs asked after them: each
    // asked of the daemon once, with every other address asked in the
    // same turn, and null until it answers, when namesRevision says so.
    // One it doesn't hold is asked again the next time, so someone it
    // learns of later is named. Plain, so keeping it notifies nothing.
    // Each one's drawer, as the daemon served it with them, by their key,
    // is kept while they're asked after again, so one shown stays until
    // the next answer says it anew.
    readonly property var unlisted: ({ by: {}, due: [], drawers: {} })
    function unlistedOf(address) {
        const kept = unlisted;
        if (address in kept.by)
            return kept.by[address];
        if (heldBy.length === 0 || address === "")
            return null;
        kept.by[address] = null;
        kept.due.push(address);
        if (kept.due.length === 1)
            Qt.callLater(askUnlisted);
        return null;
    }
    function askUnlisted() {
        const kept = unlisted;
        const by = kept.by;
        const due = kept.due;
        kept.due = [];
        // Known asks no source, as a step-in would ask Slack about each.
        book.find({ ask: "known", kind: "person", keys: due.map(one => `person:${one}`) },
            answer => {
                const records = (answer?.records ?? []).filter(record => !record.gone);
                for (const record of records) {
                    if (record.drawer)
                        kept.drawers[record.key] = record.drawer;
                }
                const daemon = fromDaemon(records);
                const persons = Person.merged(heldBy.map(name => ({
                    name: name,
                    people: daemon.people[name]
                })));
                let named = false;
                for (const person of persons) {
                    for (const one of person.emails) {
                        if (by[one] === null && by === kept.by) {
                            by[one] = person;
                            named = true;
                        }
                    }
                }
                for (const one of due) {
                    if (by[one] === null)
                        delete by[one];
                }
                // A meeting stepped into counted its guests as it was made,
                // before the daemon answered, so it's told to count again.
                if (named) {
                    namesRevision += 1;
                    heldAboveChanged();
                }
            });
    }

    // Their next meeting, drawn as a meeting is everywhere, the soonest any
    // source has; a meeting to come isn't one they met at.
    function next(person) {
        const coming = sources.map(source => source.next(person, provider))
            .filter(Boolean).sort((a, b) => a.at - b.at)[0];
        return coming ? [coming.row] : [];
    }

    // What's between them, in place of one Recent, which said when rather
    // than what (Person.between): Waiting, what of theirs waits on Joel
    // and what he waits on from them, how many at its side; their next
    // meeting; Last Met, the meetings and calls they shared, its side when
    // the last was; and Messages, what they wrote each other, its side who
    // wrote last and when. Each stands only while it holds anything, and
    // one thing alone stands as itself (Person.placed). Each thing is its
    // own row, as it's drawn everywhere, once, newest first, nine at most
    // (Recent.js). It's gathered once as they're stepped into, and
    // stepping into one lists what was gathered then. One alone says at
    // its side what its heading would have, "needs you \u00b7 mail \u00b7
    // 14:02" or "met \u00b7 yesterday", since nothing above it says why it's
    // there (VKCF3Z, 17e0f150). Waiting is given apart, as it comes first.
    function between(person) {
        const keyed = (which, list) => list.map((one, at) => ({
            key: one.row?.key || `${which}:${at}`, at: one.at, row: one.row,
            kind: one.kind, mine: one.mine, one: one.one, what: one.what
        }));
        const had = Person.between(
            sources.map((source, which) => keyed(which, source.recent(person, provider))),
            sources.map((source, which) => keyed(which, source.unread(person, provider))),
            Recent.listed);
        const now = Date.now();
        const when = at => When.came(at, now, provider.dates);
        const alone = (key, side) => entry => {
            const said = Words.of(key).said ?? {};
            return Object.assign({}, entry.row, { side: side(entry, when, said) });
        };
        const sided = (key, entries, side) => Person.placed(entries, all => holding(key,
            all.map(one => one.row), side(all[0], when, Words.of(key).said ?? {}),
            Recent.once(all.map(one => one.row.name), {})),
            alone(key, (entry, at, said) => Person.aloneSide(side(entry, at, said), said)));
        return {
            waiting: Person.placed(had.waiting, all => {
                const stands = Recent.said(all.map(one => one.row.name), false, {});
                return holding("person:waiting", all.map(one => one.row), stands.side,
                    stands.held);
            }, alone("person:waiting", Person.waitSide)),
            since: next(person).concat(sided("person:met", had.met, Person.metSide),
                sided("person:messages", had.messages, Person.wroteSide))
        };
    }

    // The first of each for their drawer, ahead of its facts: the oldest
    // thing waiting, their next meeting and the last they met at, each
    // source giving its own with no row made (PersonSource's firsts), so a
    // drawer shown on a key makes no rows but the next meeting's and a
    // call's, rather than one for every meeting and mail they shared, and
    // its details hold for the minute (made's drawer).
    function firstsOf(person) {
        const now = Date.now();
        const coming = next(person)[0] ?? null;
        return Person.firsts(sources.map(source => source.firsts(person, provider)),
            coming ? { name: coming.name, side: coming.side ?? "" } : null,
            at => When.came(at, now, provider.dates), {
                waiting: Words.name("person:waiting"),
                from: (Words.of("person:waiting").said ?? {}).from,
                next: Words.name("people:next"),
                met: Words.name("person:met")
            });
    }

    // How People says when, in the vocabulary's words, with the locale's
    // names of days and months, as Mail says it (Mail.qml's dates).
    readonly property var dates: Object.assign({}, Words.of("mail:message").said ?? {}, {
        date: (date, format) => Qt.formatDate(date, format)
    })

    // A row holding some of their things, by the words `key` names. Its
    // rows are both what it holds and what it steps into, as a meeting's
    // Show in Calendar's are, so it steps in at any level: inside People, where a
    // row's insides are its verbs, and inside a person found from the top,
    // where they're its targets.
    // It's a place, stepped into and holding rows, so it says nothing
    // after its name and names what it holds in its drawer, `held`, as a
    // place does (the launcher's `heldNames`; VKCF3Z, dafc2199).
    function holding(key, rows, side, held) {
        const had = () => rows;
        const row = thing({
            key: key,
            name: Words.name(key),
            verb: Words.verb(key),
            glyph: Words.glyph(key),
            hue: "person",
            side: side,
            heldNames: held,
            empty: Words.of(key).empty,
            nested: true,
            stays: true,
            verbs: had,
            targets: had,
            run: () => provider.launcher?.enter(row)
        });
        return row;
    }

    // Inside the place, what's typed finds anyone, as at the top.
    function search(typed) {
        return gather(typed);
    }

    // What the last search showed, for what was typed: a letter more,
    // before the daemon answers it, searches only those, since each word
    // matches where a word starts and so does all it starts with: walking
    // everyone each key was the launcher's dearest list, 8 ms a key and
    // 553 ms at worst (launcher-trials.json, 2026-10-25 to 27).
    readonly property var lately: ({ typed: null, found: [], listed: null, sought: null,
        among: null })

    // The people those sources the daemon doesn't hold give, as Vault's
    // does, merged among themselves only as their people change, each by
    // their addresses with what each source said under each, so one the
    // daemon also found is made from both. Plain, so keeping it notifies
    // nothing.
    readonly property var unheld: ({ from: null, persons: [], byEmail: {}, keeping: keeper() })
    function unheldPeople() {
        const own = sources.filter(source => !source.daemonHolds);
        const lists = own.map(source => source.people);
        const kept = unheld;
        if (kept.from !== null && kept.from.length === lists.length
            && lists.every((list, at) => list === kept.from[at]))
            return kept;
        kept.persons = Person.merged(own.map(source => ({ name: source.settings.name,
            people: source.people })));
        kept.byEmail = {};
        // Each row kept while its person reads the same, and the rest let
        // go, so one who's left holds nothing.
        const before = kept.keeping.rows;
        kept.keeping.rows = {};
        for (const person of kept.persons) {
            const one = { person: person, text: JSON.stringify(person), said: {} };
            for (const email of person.emails)
                kept.byEmail[email.toLowerCase()] = one;
            if (before[person.key]?.from[0] === one.text)
                kept.keeping.rows[person.key] = before[person.key];
        }
        for (const source of own) {
            for (const known of source.people ?? []) {
                const first = (known.emails ?? []).map(Person.address)
                    .find(email => kept.byEmail[email.toLowerCase()] !== undefined);
                const one = first === undefined ? undefined : kept.byEmail[first.toLowerCase()];
                if (one === undefined)
                    continue;
                const name = source.settings.name;
                one.said[name] = (one.said[name] ?? []).concat([known]);
            }
        }
        kept.from = lists;
        return kept;
    }

    // Whether a source the daemon holds knows the one a record is of: one
    // Slack was asked about and knows nobody by is no one (fromDaemon).
    function knownBy(record) {
        return sources.some(source => source.daemonHolds
            && !!record.sources?.[source.settings.name]
            && source.knows(record.sources[source.settings.name]));
    }

    // The row for one the daemon found, kept while their record says the
    // same, which the daemon stamps anew only when a source says anything
    // new of them: made of their record alone, with the ready row it came
    // with, or, for one a source it doesn't hold knows too, merged with
    // what that source said of them and every record the answer holds
    // under their addresses, `records` by address, as everyone() merges
    // them.
    function servedRow(record, among, keeping, records) {
        const one = among.byEmail[addressOf(record.key).toLowerCase()];
        // The daemon serves who they are beside their row (drawer.rs's
        // `found`), so they're made as one listed is, merging nothing;
        // merged here only from a record served without them.
        if (one === undefined && record.row)
            return keptAlike(keeping, record.key, [record.key, record.stamp], () => {
                const person = record.person ?? personMade([record], null);
                return provider.made(person, person.stood ?? Person.standing(person, []),
                    record.row, () => record.drawer);
            });
        const theirs = one === undefined ? [record]
            : one.person.emails.map(email => records[email.toLowerCase()]).filter(Boolean);
        const person = personMade(theirs, one ?? null);
        return person === null ? null : keptOr(keeping, person.key, JSON.stringify(person),
            () => provider.made(person, Person.standing(person, [])));
    }
    // One person of their records and what the sources the daemon doesn't
    // hold said of them, `one`, merged as Person.js merges everyone.
    function personMade(records, one) {
        merging.each += 1;
        const daemon = fromDaemon(records);
        return Person.merged(sources.map(source => ({
            name: source.settings.name,
            people: source.daemonHolds ? daemon.people[source.settings.name]
                : one?.said[source.settings.name] ?? []
        })))[0] ?? null;
    }
    readonly property var servedKept: keeper()
    readonly property int servedKeptMost: 250

    // Whether what's typed finds a row, and how well: the better of its
    // name and its addresses, each tested by its letters first, which
    // passes most over without a call.
    function scoreOf(row, words, need) {
        const byName = (row.named & need) === need ? Fuzzy.match(row.prepared, words, false).score
            : -1;
        const byAddress = (row.mailed & need) === need
            ? Fuzzy.match(row.also, words, false).score : -1;
        return Math.max(byName, byAddress);
    }

    // Those what's typed finds, as the daemon answered it, in its order,
    // which is the order shown (people's `search`): those listed first,
    // then the best found, and among equals the order heard. So an answer
    // merges no one and orders no one here: merged and ranked here,
    // everyone was merged again at each answer, 13 ms of Joel's shell at
    // p90 and 62 at most (his journal, 2026-11-14 to 17). Each found is
    // their listed row if they're listed, or one made of their record
    // alone and kept by its stamp. Those only a source the daemon doesn't
    // hold knows, as Vault's people, are found here and follow, and so do
    // those listed the answer couldn't hold, cut at soughtMost or listed
    // since it came. Before the answer comes, a letter more narrows what
    // the last search showed while what it showed them from is the same,
    // and other words find among those listed, in their order.
    function gather(typed) {
        const begun = Date.now();
        seek(typed);
        const words = Fuzzy.words(typed);
        const need = Fuzzy.letters(words);
        const lower = String(typed).toLowerCase();
        const asked = Date.now();
        const rows = known;
        const among = unheldPeople();
        const listedAt = Date.now();
        const merges = merging.merges;
        const madeBefore = provider.tally.rows;
        const answered = heldBy.length > 0 && sought.words === lower.trim();
        const narrowing = !answered && lately.typed !== null && lower.startsWith(lately.typed)
            && lately.listed === all && lately.sought === sought && lately.among === among.from;
        const fuller = answered
            && (sought.records.length >= soughtMost || sought.listed !== listedRevision);
        // Those shown already, by each of their addresses and their row's
        // key, so no one is shown twice, one with no address (kept by a
        // source's id) included, and none only Vault knows is found again
        // apart.
        const shown = {};
        const shows = row => {
            const emails = row.person?.emails ?? [];
            if (shown[`row:${row.key}`] || emails.some(email => shown[email.toLowerCase()]))
                return false;
            shown[`row:${row.key}`] = true;
            for (const email of emails)
                shown[email.toLowerCase()] = true;
            return true;
        };
        const served = [];
        // Those made for answers before are kept too, up to a few answers'
        // worth, so words typed again, as "c" is all day, remake none:
        // let go at each answer, a first letter's answer made 36 of its
        // 50 rows again each time (a lab over Joel's people, 2026-11-17).
        const trimming = answered && Object.keys(servedKept.rows).length > servedKeptMost;
        if (answered) {
            if (trimming)
                keepingBegun(servedKept);
            const records = {};
            for (const record of sought.records) {
                const email = addressOf(record.key).toLowerCase();
                if (email !== "" && !record.gone && record.sources && knownBy(record))
                    records[email] = record;
            }
            // One listed is shown as listed, by any of their addresses, so a
            // record of theirs ranked ahead of their own doesn't stand in
            // for their listed row.
            const listedBy = covered();
            for (const record of sought.records) {
                if (record.gone || !record.sources || !knownBy(record))
                    continue;
                const row = rows[record.key] ?? listedBy[addressOf(record.key).toLowerCase()]
                    ?? servedRow(record, among, servedKept, records);
                if (row !== null && shows(row))
                    served.push(row);
            }
            if (trimming)
                keptOnly(servedKept);
            // How many people the shell holds, for the desktop test that
            // bounds it: those listed, those the answers kept rows for, and
            // those Vault gives, never the crowd the daemon holds.
            Report.say(`people holds ${all.length + Object.keys(servedKept.rows).length
                + among.persons.length}`);
        }
        const madeAt = Date.now();
        // Before the answer, those listed, and those only Vault knows, are
        // walked; after it, only those only Vault knows, and those listed
        // when the answer may not hold them all.
        const walked = answered ? fuller ? all : [] : narrowing ? lately.found : all;
        const found = [];
        for (const row of walked) {
            if (scoreOf(row, words, need) >= 0 && shows(row))
                found.push(row);
        }
        let tried = walked.length;
        if (!narrowing) {
            const merged = covered();
            for (const person of among.persons) {
                if (person.emails.some(email => shown[email.toLowerCase()]
                    || merged[email.toLowerCase()]))
                    continue;
                const row = keptAlike(among.keeping, person.key,
                    [among.byEmail[person.emails[0]?.toLowerCase()]?.text ?? person],
                    () => provider.made(person, Person.standing(person, [])));
                tried += 1;
                if (scoreOf(row, words, need) >= 0 && shows(row))
                    found.push(row);
            }
        }
        const kept = served.concat(found);
        lately.typed = lower;
        lately.found = kept;
        lately.listed = all;
        lately.sought = sought;
        lately.among = among.from;
        // A search past a frame's worth says where it went, as the
        // launcher's line says only People's whole: Joel's first two
        // letters cost People 5 to 16 ms on 12 searches, and a letter more
        // 1 (2026-11-12), with nothing to say which part was dear.
        const took = Date.now() - begun;
        if (took >= slowSearch)
            console.info(`people: "${typed}" searched in ${took} ms: asking ${asked - begun}, `
                + `listing ${listedAt - asked}, `
                + `${merging.merges > merges
                    ? `merging ${merging.persons.length} ${madeAt - listedAt}, ` : ""}`
                + `making ${provider.tally.rows - madeBefore} of ${served.length} rows `
                + `${madeAt - listedAt}, matching ${tried} of `
                + `${walked.length + (narrowing ? 0 : among.persons.length)}`
                + `${narrowing ? " narrowed" : fuller ? " answered in part"
                    : answered ? " answered" : ""} `
                + `${Date.now() - madeAt}, finding ${kept.length}`);
        return { rows: kept, grade: kept.length > 0 ? 0 : 3 };
    }
    // The rows of those listed, by each of their addresses, whom none only
    // Vault knows is found apart from, since they're merged with them.
    // Kept while those listed are the same.
    readonly property var covering: ({ listed: null, emails: {} })
    function covered() {
        const kept = covering;
        if (kept.listed === all)
            return kept.emails;
        kept.emails = {};
        for (const row of all) {
            for (const email of row.person?.emails ?? [])
                kept.emails[email.toLowerCase()] = row;
        }
        kept.listed = all;
        return kept.emails;
    }
    // A frame at 120 Hz, past which a search says where its time went.
    readonly property int slowSearch: 8

    function everything() {
        return provider.wanted ? all : listedNow();
    }

    // Home names those listed and says how many from the people themselves,
    // making none of their rows, so People isn't wanted there (Wanted.js)
    // and its rows wait to be searched or stepped into. Read for its names,
    // every opening listed them all again, each person's text written to
    // see whether their row could be kept, and the first after each start
    // made every row, 486 on Joel's laptop (2026-11-10).
    saysAtHome: true
    // Yet those listed are made as the shell starts, in People's turn of
    // it (Launcher.qml's warmNext), and kept, so the first letter typed at
    // home finds them made and a change since remakes only those it
    // changed. Made by that letter instead, 121 rows held it 15 ms on
    // Joel's laptop (his journal, 2026-11-11 23:10; RCTRF8's d181771a).
    onWarmingChanged: {
        if (provider.warming)
            listedNow();
    }

    // Those listed, in the daemon's order, each as it told them, read
    // again only once it says a change. While a source keeps something
    // of its own the daemon hasn't heard yet, as a favourite changed here
    // is until Tuple says it, they're merged and ordered here instead, so
    // the row moves at once.
    readonly property var told: ({ revision: -1, listed: [] })
    function listedPersons() {
        if (sources.some(source => Object.keys(source.standing ?? {}).length > 0)) {
            told.revision = -1;
            return listedHere();
        }
        if (told.revision !== listedRevision) {
            told.listed = placing.keys
                .map(key => lister.held[rowsHeld[key]?.thing]?.person).filter(Boolean);
            told.revision = listedRevision;
        }
        return told.listed;
    }

    // Those listed, merged and ordered here, kept while everyone and how
    // they stand are the same and nothing with anyone has started or
    // ended since. Plain, so keeping them notifies nothing.
    readonly property var listing: ({ persons: null, stands: null, until: 0, listed: [] })
    function listedHere() {
        // Read so a call that ended is heard within the minute (`until`).
        const now = Math.max(Date.now(), provider.minute * 60000);
        const kept = listing;
        const everyone = merged();
        if (kept.persons !== everyone.persons || kept.stands !== everyone.stands
            || now >= kept.until) {
            kept.listed = Person.ordered(everyone.persons.filter(person => Person.listed(person,
                standOf(person), now)), person => standOf(person), now);
            kept.persons = everyone.persons;
            kept.stands = everyone.stands;
            kept.until = Person.changesAt(everyone.persons, now);
        }
        return kept.listed;
    }
    // Each listed person's listing stamp, by the daemon's key, so a case
    // can tell when a daemon started again has told every source's part
    // as before: it tells each part as it comes, the first saying less.
    function listedStamps() {
        const stamps = {};
        for (const key of placing.keys) {
            const thing = rowsHeld[key]?.thing;
            if (thing)
                stamps[thing] = lister.held[thing]?.stamp ?? "";
        }
        return stamps;
    }
    // Home says the people daemon isn't answering rather than a count of
    // whom it last listed, so a down daemon is never silent.
    function homeSays() {
        if (pressing !== "")
            return pressing;
        const count = listedPersons().length;
        return count === 0 && (collection.none ?? "") !== "" ? null : countedAs(count);
    }
    function memberNames() {
        return listedPersons().map(person => person.name);
    }

    // Those listed, by their rows' keys alone, for a pick (Launcher.qml's
    // knowing): a person's row asks for no confirming, so its key is all
    // a pick reads. Read for their rows, a pick made every listed person's
    // row while People wasn't wanted, 116 at one of Joel's (2026-11-10).
    function keysKnown() {
        return provider.wanted ? all
            : listedPersons().map(person => ({ key: `person:${person.key}` }));
    }

    // A search looks through what it shows: those listed, whether or not
    // People is wanted, then those the last search found, each once by key,
    // the listed row as it is now for one remade since. So a
    // row found by name is known as People's when it's stepped into, by
    // the key it was shown with, and the launcher readies listed names'
    // texts while it's shut, with nobody merged for either. A found row is
    // as fresh as the answer it came from: a late answer searches again.
    function looksThrough() {
        const listed = provider.wanted ? all : listedNow();
        const seen = new Set(listed.map(row => row.key));
        return listed.concat(lately.found.filter(row => !seen.has(row.key)));
    }

    // As the launcher opens at home, those listed are made the frame after
    // its sources have woken, so one who changed while it was shut is made
    // then, not by the first letter: unwanted, People makes no row, and
    // how people stand changes all day, so first letters made 111 to 154
    // rows and took 57 to 164 ms, against 18 to 35 for letters that made
    // none (Joel's journal, 2026-11-14 to 17; ZINAWZ, 88718678). Waiting
    // out the waking keeps it out of the slices the opening's rows fill
    // in, and it's made a slice a frame within the waking's own budget, on
    // its clock, so a key comes in at most one slice late. A merge the
    // waking left stale (26 to 38 ms) is the one thing a slice can't
    // divide: it's paid here rather than by the letter, and the rows wait
    // for the slice after it. Those that read the same keep their rows, so
    // this makes only those that changed, and the letter's listing finds
    // every row it reached kept. Opened into a place or a viewer's command
    // line, typing searches there alone, so nothing is until Joel comes
    // home: arriving home by any road lists ahead, and leaving ends it.
    property bool listingAhead: false
    // Settable only so a check can make a row a slice.
    property real aheadBudget: 8
    // The listing being made ahead, how far it's got, and which wait for
    // its next slice is the live one, so the frame and the fallback after
    // it (aheadFallback) run it once, and a shut ends any wait; the frames
    // still to let pass before its first slice; and how it's going, for
    // the line it says once it's made or stopped.
    readonly property var ahead: ({
            of: null,
            at: 0,
            turn: 0,
            after: 0,
            began: 0,
            slices: 0,
            fallbacks: 0,
            longest: 0,
            said: true
        })
    readonly property bool home: listingHome()
    onHomeChanged: listAhead(false)
    function listingHome() {
        const launcher = provider.launcher;
        return !!launcher?.open && (launcher.held?.length ?? 0) === 0 && !launcher.entering
            && !launcher.viewing && !provider.wanted;
    }
    // Woken, the launcher freshens its choices the frame after (wakeNext's
    // freshen) where they went stale, so the first slice waits a frame more
    // rather than share that one with it.
    function listAhead(woken) {
        listingAhead = false;
        ahead.turn += 1;
        aheadFallback.stop();
        aheadSaid("stopped");
        if (!listingHome() || typeof provider.launcher.afterFrame !== "function")
            return;
        if (provider.launcher.waking) {
            listingAhead = true;
            return;
        }
        ahead.of = null;
        ahead.after = woken && provider.launcher.choicesStale === true ? 1 : 0;
        ahead.began = KeyTimes.now();
        ahead.slices = 0;
        ahead.fallbacks = 0;
        ahead.longest = 0;
        ahead.said = false;
        listLater();
    }
    // The next slice waits for a frame, or for aheadFallback where none
    // comes, as the waking's do (Launcher.qml's wakeLater): niri sends no
    // frame to a surface it needn't draw.
    function listLater() {
        const turn = ahead.turn + 1;
        ahead.turn = turn;
        provider.launcher.afterFrame(() => listAgain(turn));
        aheadFallback.restart();
    }
    function listAgain(turn, fallen) {
        if (turn !== ahead.turn)
            return;
        ahead.turn = turn + 1;
        aheadFallback.stop();
        if (ahead.after > 0) {
            ahead.after -= 1;
            listLater();
            return;
        }
        if (!listingHome())
            return;
        ahead.slices += 1;
        if (fallen)
            ahead.fallbacks += 1;
        listAheadNext();
    }
    function listAheadNext() {
        if (!listingHome())
            return;
        if (provider.launcher.waking) {
            listingAhead = true;
            return;
        }
        const began = KeyTimes.now();
        const listed = listedPersons();
        if (listed === listedRows.from) {
            // A search made it since, so there's nothing to say.
            ahead.said = true;
            return;
        }
        const fresh = ahead.of !== listed;
        if (fresh) {
            ahead.of = listed;
            ahead.at = 0;
        }
        if (ahead.at >= listed.length)
            return;
        if (fresh && KeyTimes.now() - began >= aheadBudget) {
            listLater();
            return;
        }
        const own = ownedHere();
        do {
            listedRow(listed[ahead.at], own);
            ahead.at += 1;
        } while (ahead.at < listed.length && KeyTimes.now() - began < aheadBudget);
        ahead.longest = Math.max(ahead.longest, KeyTimes.now() - began);
        if (ahead.at < listed.length)
            listLater();
        else
            aheadSaid("made");
    }
    // As the waking says its slices (Launcher.qml's wokeSaid), so the
    // journal shows whether a slow first letter came after a listing made
    // ahead, one stopped part way, or none at all.
    function aheadSaid(how) {
        if (ahead.said || ahead.slices === 0)
            return;
        ahead.said = true;
        const listed = ahead.of?.length ?? 0;
        console.info(`people: ${how} the listing ahead, ${ahead.at} of ${listed} in `
            + `${ahead.slices} slices (${ahead.fallbacks} by the fallback) over `
            + `${Math.round(KeyTimes.now() - ahead.began)} ms, the longest `
            + `${ahead.longest.toFixed(1)} ms`);
    }
    // Whether the listing as it stands now is made, ahead or by a search
    // since, for the check that waits on it.
    function listedAhead() {
        const listed = listedPersons();
        return listed === listedRows.from || ahead.of === listed && ahead.at >= listed.length;
    }
    // Two frames at 60 Hz, as the waking's wakeFallback.
    Timer {
        id: aheadFallback

        interval: 33
        onTriggered: provider.listAgain(provider.ahead.turn, true)
    }

    Connections {
        target: provider.launcher

        // A source that only follows what it knows while someone might
        // look, as Tuple's does, is woken as the launcher opens.
        function onOpenChanged() {
            if (provider.launcher.open)
                for (const source of provider.sources)
                    source.woken();
        }

        function onWakingChanged() {
            if (provider.listingAhead)
                provider.listAhead(true);
        }
    }
}
