pragma ComponentBehavior: Bound
// Agents' places as the agents daemon serves them ready, each a watch of its own
// (modules/agents/contract/README.md's The Places): the top's eight parts while the launcher
// is open, each place a step holds for as long as it's held and the one the selection rests
// on ahead of its step, and Home's one record while the launcher is shut. A row is drawn as
// served and nothing here orders, counts or words one. The one thing chosen is where a step
// goes, which Mycelium.js says: under its row, through a door to another thing's page, or to
// a place of the launcher's own, whose row Agents lends. Apart from Agents.qml so
// tests/mycelium-places.qml holds it over the seam's fixture with the provider stood in.
// Long because a step, a door, a row lent and a cell found all read the
// one set of watches held and the rows made of them: split, each part would be handed the
// others' state, and a watch let go would have to be told to them all.
import QtQuick
import Quickshell
import qs
import "Mycelium.js" as Mycelium
import "MyceliumLens.js" as Lens
import "Pressed.js" as Pressed
import "ReadyRows.js" as Ready
import "StartsStopped.js" as StartsStopped
import "../Fuzzy.js" as Fuzzy

Scope {
    id: places

    // Agents' provider, which makes each row as every place's are and holds the launcher.
    required property var maker
    // Whether the launcher shows anything, or its catalogue is walked, so the top is watched.
    property bool open: false
    // Shut, the search is let go, as Quests and Emoji let theirs go: the words last typed
    // otherwise stand through every later opening, which then watches Cells whole and the
    // drawers of the cells last found for a search nobody is making (a council,
    // 2026-12-14).
    onOpenChanged: {
        if (open)
            return;
        drawerOut = "";
        searchRests();
    }
    // Agents' own make of an act, `(ready, key, act, row)` to its row, else null: Go To,
    // Talk and an answer are the shell's to do, which no served act form says.
    property var actMade: null
    // The launcher's own row for a step it serves itself, `(ours, row)` to that row, `ours`
    // as Mycelium.ours says it, else null where the launcher holds none.
    property var lent: null
    // The launcher's collection of a name, `(name)` to the one that says its things
    // `changed` and whose `served` rows say each change `heard`, else null: each a place of
    // the launcher's is held by is heard (lentCame).
    property var lenderOf: null
    // An act of the shell's own a row leads with, `(row)` to the act as one served, else
    // null: the daemon serves no Reopen, since reopening opens a window.
    property var leads: null
    // The key of the served act Return does on a row where the shell does another than the
    // first served, `(row, acts)` to that key, else "": a cell asking what he can't answer
    // here is gone to, and its drawer's line says so as its foot does.
    property var returns: null
    // What a row holds beyond the acts served it, `(row)` to its `rows`, a function of its
    // acts' rows giving the rows a step into it shows, and `none`, whether there are none
    // beyond those acts, said without making any; else null: a closed orchestrator's
    // talks are the shell's to list, as Talk's field is.
    property var under: null
    // The rows of Agents' own a place lists after those the daemon serves of it, `(place)`
    // to them, none for most: what only the shell holds of a thing, as his words kept
    // for a cell no words reach are, read and let go on its page.
    property var also: null
    // A served row as only the acts the shell can say, `(row, ready)` to that row, or null
    // for an act's own row whose act it can't; its `unreturned` says the act left out was
    // Return's (SessionRow.js's worded).
    property var worded: null
    // What the shell's report is told of a press as it's stamped, `(line)`, as Agents says
    // it (Pressed.reported); by default nothing is said.
    property var pressSaid: null
    // What the shell's report is told of a step, `(line)`: as it first holds a place, the
    // line the journal is told (Mycelium.stepSaid), and before it, that the place watched
    // ahead has answered (Mycelium.aheadSaid), which a test waits on where it would guess
    // how long a rest and an answer take. By default only the journal is told, the first.
    property var stepSaid: null
    // How often Home's record is told while the launcher is shut, in milliseconds.
    property int shutPace: 10000

    readonly property string socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/agents.sock`
    // What a step says it holds until its place's rows come, a round trip after it's held.
    readonly property string unread: String(Words.of("agents").said?.unread ?? "")
    // What the foot says at Return on a served row that holds no act and nothing under it.
    readonly property string nothingMore: String(Words.of("agents").said?.nothingMore ?? "")

    // The top: eight parts, never more and never re-ordered, watched while the launcher is
    // open and held meanwhile, so an opening draws them at once and is brought up to now a
    // frame later.
    ReadyRows {
        id: top

        socket: places.socket
        place: "mycelium"
        beside: ["head"]
        live: places.open
        paced: places.maker.launcher
        make: (row, key) => places.made(top, row, key)
        actMade: (key, one, row) => places.own(top, key, one, row)
        stamp: (key, ask) => places.sent(ask)
        maker: places.maker
        drawn: places.maker.launcherOpen
    }
    // An ask as any place here sends it: all but a lift of his stop on starts that isn't
    // his own Return's, which is withheld and told, whatever row carried it; and a press
    // says a key of his made it where one did, read here as its act runs (Pressed.js).
    function sent(ask) {
        const launcher = places.maker?.launcher ?? null;
        const said = Pressed.sent(StartsStopped.sent(ask, launcher), Pressed.his(launcher));
        const line = Pressed.reported(said);
        if (line !== "" && typeof pressSaid === "function")
            pressSaid(line);
        return said;
    }
    // Whether the daemon serves the top, which one built before the places doesn't.
    readonly property bool served: top.keys.length > 0
    function rows() {
        return top.rows();
    }
    // The parts' names in the daemon's order, read from its records, which makes no row.
    function names() {
        void top.placings;
        return top.keys.filter(key => !top.served(key)?.parent)
            .map(key => String(top.served(key)?.name ?? ""));
    }

    // Home's row: the one record watched while the launcher is shut, told once a pace then,
    // so a shut launcher hears one line a pace of all the agents do.
    readonly property var home: homeLink.item
    LazyLoader {
        id: homeLink

        active: !!Quickshell.env("XDG_RUNTIME_DIR")

        Daemon {
            socket: places.socket
            kind: ["summary"]
            watching: places.open ? ({ place: "mycelium" })
                : ({ place: "mycelium", every: places.shutPace })
            paced: places.maker.launcher
            answersWhole: true
            ahead: places.open ? places.foundAhead : []
            onHeard: (changed, gone) => places.foundDrawersHeard(changed.concat(gone))
        }
    }
    readonly property var summary: {
        void home?.revision;
        return home?.held?.["summary:mycelium"]?.summary ?? null;
    }

    // The top is read once as the daemon first tells Home's record, though nothing shows
    // it: a link from outside walks by its parts' rows, and one followed before the launcher
    // was first opened found none to walk by, so it opened nothing. Its parts never change,
    // and an opening brings what each says up to now.
    readonly property bool told: summary !== null
    onToldChanged: {
        if (told && !served)
            top.link?.refresh();
    }

    // What Home's row says at its right as items, each giving way by what it keeps, as a
    // served row's side does; none before the record is told.
    function homeItems() {
        return summary === null ? [] : top.itemsOf({ side: summary.side });
    }
    // What the record lays over Home's row: its strip, the waiting mark while a cell needs
    // him, its drawer titled by its row, since it has no title of its own, and its acts in
    // reach of the row, as Map. Nothing before the record is told, so the row stands as
    // the launcher makes any place's.
    function homeLays(title) {
        if (summary === null)
            return {};
        const acts = (Array.isArray(summary.acts) ? summary.acts : [])
            .filter(one => Ready.actForm(one) !== "");
        return Object.assign({
            graph: summary.graph ?? null,
            drawer: () => top.drawerOf({
                drawer: Object.assign({ title: title }, summary.drawer ?? {})
            })
        }, summary.waits === true ? { glyph: Theme.glyph.waitsOnJoel } : {},
            acts.length === 0 ? {} : {
                operands: () => acts.map(one => top.actRow("summary:mycelium", one,
                    `agents:home:${one.key}`))
            });
    }

    // He went to a cell, which only the shell knows, since Go To is its own doing: the
    // daemon keeps Lately from it (the seam's Cells). A daemon built before the places
    // has no such ask, so it's asked only of one serving them.
    function went(address) {
        if (served)
            home?.ask({ ask: "went", address: String(address) });
    }

    // Whether the node says a network called `name`, asked of the daemon on the link kept
    // to it throughout, since the shell holds no list of every network (the seam's A
    // Network by Its Name): `then` is given its place, "" for none, or null where that
    // can't be told (Mycelium.named). It comes a round trip on, so nothing asked from
    // outside is told at once whether it names one.
    function networkNamed(name, then) {
        if (!served || !home) {
            then(null);
            return;
        }
        // Asked as a search is, its answer given here and nothing of it held.
        home.find({ ask: "named", network: name },
            answer => then(Mycelium.named(answer, name)));
    }

    // A place a step holds, watched while it's held, or the one the selection rests on,
    // watched ahead of its step (`ahead`). A place a step held keeps its rows once it's
    // left, so a step back draws them at once, and past `keptMost` one is let go (`follow`);
    // one only watched ahead keeps none once the watch moves off it (`watchAhead`).
    Component {
        id: stepped

        ReadyRows {
            id: one

            socket: places.socket
            beside: ["head"]
            // Cells is watched while a search stands too: its rows count the cells by
            // how they stand, so they move as any cell does, which is what asks again
            // for the cells found (ReadyRows' `findsApart`).
            live: places.open && (places.shows(one) || places.ahead === one.place)
            make: (row, key) => places.made(one, row, key)
            actMade: (key, act, row) => places.own(one, key, act, row)
            stamp: (key, ask) => places.sent(ask)
            // A cell steered is offered the same act until the node has done it, so a
            // Return more asks nothing until its row is served anew.
            asksOnce: true
            maker: places.maker
            drawn: places.maker.launcherOpen
            onHeard: {
                // A place watched ahead of its step holds what it hears and tells nothing:
                // no step shows its rows, and the step into it reads them as it's taken.
                // But a door a held part lists is named by its page's head, so one that
                // head names anew is told, whoever watches the page.
                const named = places.doorNamed(one);
                if (named || places.shows(one))
                    places.moved += 1;
                else if (places.ahead === one.place && typeof places.stepSaid === "function")
                    places.stepSaid(Mycelium.aheadSaid(one.place));
            }
            onSearched: words => places.answered(one, words)
            onLeftUnanswered: places.maker.leftUnanswered()
        }
    }
    // Each place watched, by its name, and their names from the least lately held. Plain,
    // so holding one notifies nothing; `moved` says a place's rows changed.
    readonly property var watched: ({})
    readonly property var heldLately: []
    readonly property int keptMost: 8
    // Which of them a step has held, by place: the rest were only watched ahead.
    readonly property var steppedInto: ({})
    property int moved: 0

    // Cells is kept from the start, since a cell is found from home by its search, which
    // is asked on its connection whether or not Cells is stepped into. Its search finds
    // among every cell, where its watch lists how many stand each way.
    Component.onCompleted: {
        if (!Quickshell.env("XDG_RUNTIME_DIR"))
            return;
        watched.cells = stepped.createObject(places, { place: "cells", findsApart: true });
        moved += 1;
    }
    readonly property var cells: {
        void moved;
        return watched.cells ?? null;
    }

    // What's typed, as the daemon finds it among every cell, the ended too, fifty at the
    // most (the seam's Cells): no watch serves a row for a cell that isn't shown, so each
    // comes with its row. While its answer is asked, the cells last found that still hold
    // every letter typed stand, and the answer takes their place a moment later.
    property string searchedLast: ""
    // Whether what the launcher last listed of it only stood for an answer still asked.
    // The answer then takes that list's place in the daemon's order; an answer to words
    // already answered, as one asked again when a found cell changes, is said in place,
    // the rows where they stand and the selection on its row. A listing that only says
    // again what's there (the launcher's `steadying`) puts the answer's rows under what
    // stood for it, so what's listed still stands for it until it's listed in the place's
    // own order (`ordering`).
    property bool stoodIn: false
    // Home lists one row of what's found, the best or the one picked before for what's
    // typed (`learned`, as the launcher gives its gathering), so only that row is made
    // there, said with how many more were found, the keys of them all (`keys`), which the
    // launcher counts its picks among, and how to list them all (`whole`), which a step
    // into it does. Every cell an answer found was made at each letter typed at home,
    // fifty at the most and each with its Return (a council, 2026-12-14).
    function search(typed, learned) {
        const ready = cells;
        const asked = Fuzzy.words(typed).join(" ");
        const answer = ready?.link ? ready.search(asked) : null;
        searchedLast = asked;
        const inPlace = maker.launcher?.steadying === true && maker.launcher?.ordering !== true;
        if (answer === null)
            stoodIn = true;
        else if (!inPlace)
            stoodIn = false;
        const one = !!learned;
        const whole = () => places.search(typed).rows;
        if (answer !== null) {
            foundLast.keys = answer.keys;
            const best = one ? [ready.foundBest(answer, learned)].filter(key => key !== null)
                : undefined;
            const rows = ready.foundKeyed(answer, best)
                .map(found => places.foundDoor(found.row, found.key));
            const grade = answer.keys.length > 0 ? 0 : 3;
            return one ? { rows: rows, grade: grade, more: answer.keys.length - rows.length,
                keys: () => ready.foundHolding(answer, 0), whole: whole }
                : { rows: rows, grade: grade };
        }
        const need = Fuzzy.letters(Fuzzy.words(typed));
        const holds = item => !!item && (item.mask & need) === need;
        const standing = found => holds(found.row.prepared) || holds(found.row.also);
        const last = ready && ready.found.words !== null && asked.startsWith(ready.found.words)
            ? ready.found : null;
        // These only stand for the answer asked, which home is told so the best of them
        // gives its place to the answer's (Awaited.js's stoodTakes).
        if (last === null)
            return { rows: [], grade: 3, stands: true };
        if (!one) {
            const rows = ready.foundKeyed(last).filter(standing)
                .map(found => places.foundDoor(found.row, found.key));
            return { rows: rows, grade: rows.length > 0 ? 0 : 3, stands: true };
        }
        // At home the one that stood there stands on while it holds what's typed, made as
        // it is; past it each is made only until one holds. Which stand with it is read
        // from what was served, so its right counts on as it did.
        const holding = ready.foundHolding(last, need);
        const order = [ready.foundBest(last, learned)].concat(last.keys)
            .filter(key => key !== null);
        for (const key of order) {
            const rows = ready.foundKeyed(last, [key]).filter(standing)
                .map(found => places.foundDoor(found.row, found.key));
            if (rows.length > 0)
                return { rows: rows, grade: 0, stands: true, whole: whole, keys: () => holding,
                    more: Math.max(0, holding.length - rows.length) };
        }
        return { rows: [], grade: 3, stands: true };
    }

    // A cell found by typing is a door: it is met outside its own place, so Tab and Ctrl+]
    // go to its page under Cells, from home as from Agents, and Return is what its row's
    // is: its first act where Agents makes that, else the door. Each is kept by its key
    // while the row it stands for is the same one, so a list made again for the next
    // letter holds the rows it held. `served` is the key its row was served by.
    readonly property var foundDoors: ({})
    function foundDoor(row, served) {
        if (!row.watches)
            return places.foundSaying(row);
        const kept = foundDoors[row.key];
        const drawn = foundDrawerHeld(served);
        if (kept?.of === row && kept.drawn === drawn)
            return kept.door;
        // Its own Return, where the row runs it itself rather than naming it: a cell that
        // asks him is answered from where it is found, as from where it is listed.
        const answers = row.returns === undefined && row.returnsFirst === true
            ? row.operands()[0] ?? null : null;
        const door = Object.assign({}, row, {
            lands: true,
            stays: true,
            // Gathered at home, it still says how it stands, which leads what home
            // says at a found row's right as whom a row belongs to does: the old
            // tree's cell said it there, and a cell is found there by this alone.
            belongs: row.side ?? "",
            run: () => places.through(row, cells.place, false)
        }, answers === null ? {} : { returns: answers },
        cells.drawerNamed(served) === "" ? {} : {
            drawer: () => places.foundDrawer(served, row),
            drawerUnread: () => places.foundDrawerHeld(served) === null
        });
        foundDoors[row.key] = { of: row, door: door, drawn: drawn };
        return door;
    }

    // One found that is no door, as a closed orchestrator is, since no cell holds it:
    // gathered at home it still says how it stands, as a cell found does, and is kept by
    // its key as a door is.
    function foundSaying(row) {
        const kept = foundDoors[row.key];
        if (kept?.of === row)
            return kept.door;
        const saying = Object.assign({}, row, { belongs: row.side ?? "" });
        foundDoors[row.key] = { of: row, door: saying, drawn: null };
        return saying;
    }

    // A cell found is met where no watch of Cells runs, from home as from Agents, and a
    // drawer is served only when asked (the seam's records), so the drawer of the one drawn
    // is asked ahead on the link the launcher keeps to the daemon throughout, with those
    // of the cells found beside it, which an arrow reaches next. Its record changing makes
    // its door again, so the drawer drawn is the one served now.
    property var foundAhead: []
    // The keys last found, in the daemon's order. Plain, so a list made again tells no
    // drawer to be made again.
    readonly property var foundLast: ({ keys: [] })
    function foundDrawerHeld(key) {
        const name = cells?.drawerNamed(key) ?? "";
        return name === "" ? null : home?.held?.[name] ?? null;
    }
    function foundDrawer(key, row) {
        const at = foundLast.keys.indexOf(key);
        const near = (at < 0 ? [key] : foundLast.keys.slice(Math.max(0, at - 1), at + 2))
            .map(one => cells.drawerNamed(one)).filter(name => name !== "");
        if (near.join("\n") !== foundAhead.join("\n"))
            Qt.callLater(() => {
                places.foundAhead = near;
            });
        const served = foundDrawerHeld(key)?.drawer ?? null;
        return naming(Ready.drawerOf(served, Date.now(), cells.timeWords),
            typeof row.drawerActs === "function" ? row.drawerActs() : []);
    }
    function foundDrawersHeard(keys) {
        if (keys.some(key => foundAhead.includes(key)))
            maker.foundMore(false);
    }

    // Whether a search of these letters waits on the daemon's answer, asked now if it isn't
    // yet, so the launcher holds the key's list for it a moment.
    function awaits(letters) {
        const ready = cells;
        const asked = Fuzzy.words(letters).join(" ");
        if (asked === "" || !ready?.link || ready.searchless)
            return false;
        searchedLast = asked;
        return ready.search(asked) === null && ready.answerComing(asked);
    }

    // An answer come: the launcher lists again where it answers the words searched last,
    // and is told one to words typed over came, so a key held for it waits no longer.
    function answered(ready, words) {
        if (words === searchedLast)
            maker.foundMore(false);
        else if (ready.asking === "")
            maker.answerDropped(true);
    }

    // What was found let go, as the launcher closing ends its search, and with it a page a
    // walk from outside offered and never reached.
    function searchRests() {
        searchedLast = "";
        stoodIn = false;
        foundAhead = [];
        foundLast.keys = [];
        for (const key of Object.keys(foundDoors))
            delete foundDoors[key];
        for (const part of Object.keys(walked)) {
            delete walked[part];
            delete doors[part];
        }
        cells?.ended();
    }

    // The places the steps held open, in the order held.
    readonly property var wanted: Mycelium.opened(open
        ? (maker.launcher?.held ?? []).map(step => step.row) : [])
    readonly property string wantedSaid: wanted.join("\n")
    onWantedSaidChanged: {
        drawerOut = "";
        follow();
    }

    // What the launcher shows is said to the daemon, which tells its node the sessions a
    // viewer shows, so a session on another machine that none shows is told home far more
    // seldom (the seam's `shown`): the place the last step holds and the key of the
    // drawer served apart for the row the selection rested on last, whole each time. Only
    // the shell knows either, since it watches places ahead of the one on screen. The
    // drawer stands while the selection moves, as the place watched ahead does, so an
    // arrow held down a list says one pair, as it rests; a step taken or left and the
    // launcher shutting take it back, since its row is under the selection no longer. It
    // is said once the shell's turn ends, so a step that moves the steps, the selection
    // and the rest in one turn says the pair they come to and none on the way, only where
    // that differs from the last said, and once on each new connection, since a daemon
    // started again holds none of it. Nothing waits on its answer, as with `went`.
    property string drawerOut: ""
    readonly property var shown: Mycelium.shownOf(inside, wanted, drawerOut)
    readonly property string shownSaid: JSON.stringify(shown)
    property string shownLast: ""
    readonly property var homeWire: home?.wire ?? null
    onShownSaidChanged: Qt.callLater(shownTold)
    onHomeWireChanged: {
        shownLast = "";
        Qt.callLater(shownTold);
    }
    function shownTold() {
        if (homeWire === null || shownSaid === shownLast)
            return;
        shownLast = shownSaid;
        home.ask(shown);
    }

    // The place the selection rests on is watched ahead of the step into it, so Return
    // finds its rows held and draws them in the step's own frame. Watched only once held,
    // a place's first answer came a round trip after that frame and was told as a second
    // change for the key, presented 72 to 83 ms from it on his laptop, past his 50 ms bar
    // (his journal, 2026-12-15; B3QV1X, c52e911a). The rest is the launcher's own, one for
    // every place (its `restsOn`, Pacing.selectionRest), so an arrow tapped or held down a
    // list begins no watch for a row it passes, and a Return sooner after its arrow than
    // that rest and the daemon's answer fills late still (B3QV1X, 46894b01). The place
    // rested on last stays watched while the selection moves, until the next has rested:
    // the step into it moves the selection too, and a watch let go then would be asked
    // anew as the step holds it, and answered a second time. It holds records and makes no
    // row of them, asks what a step's watch would, so reads nothing a shared screen
    // withholds, and is one place at a time, let go with all it holds as the watch moves
    // off it unless a step holds it or held it before (`watchAhead`), so the places kept
    // (`keptMost`) are those he stepped into and a share begins with none he never saw. Only
    // while a step holds Agents (`inside`): a row his typing found at home, rested on,
    // begins no watch, and lets go the one a rest inside Agents left standing. And only a
    // place none of whose records is held (`keeps`): one kept from a step before draws them
    // as it's stepped into and asks no drawer ahead, since only a place shown asks any, so
    // a rest on its row begins no watch either (Mycelium.aheadOf; B3QV1X, c228b58e). It is
    // let go as the steps change or he leaves Agents for home, whatever rests next: kept
    // until the next rest, it stayed watched through a step into another place and through
    // typing at home, for as long as no row rested (a council, 2026-12-16). Retired once
    // on a reading of his journal that took the rows' frame, 69 ms after his Return, for
    // the step's own, which had come at 14 (B3QV1X, cc05fca5, c228b58e).
    property string ahead: ""
    readonly property bool inside: open
        && Mycelium.within((maker.launcher?.held ?? []).map(step => step.row), maker)
    // Shut is not inside either, so a shut launcher holds no place to watch ahead, which
    // it would ask for again as it next opened, of a row nothing rests on.
    onInsideChanged: {
        if (!inside)
            watchAhead("");
    }
    // Moves the watch ahead to `place`, "" for none, and lets the place it leaves go with
    // all it holds where no step holds it or held it before (Mycelium.passedBy): its
    // watch ends here, and what it held would be drawn, as old as it then is, by a step
    // taken later. Cells is kept whatever is held, its search asked on its connection.
    function watchAhead(place) {
        const was = ahead;
        ahead = place;
        const kept = steppedInto[was] === true || was === "cells";
        if (was in watched && Mycelium.passedBy(was, place, wanted, kept))
            forget(was);
    }
    // Whether any record of a place is held, its headline as much as a row: a place that
    // lists nothing now is answered and held all the same.
    function keeps(place) {
        return Object.keys(watched[place]?.held ?? {}).length > 0;
    }
    readonly property var restsOn: open ? maker.launcher?.restsOn ?? null : null
    onRestsOnChanged: {
        if (restsOn !== null)
            drawerOut = String(restsOn.drawerKey ?? "");
        const rests = inside ? Mycelium.rested(restsOn) : "";
        const rested = restsOn === null ? ahead
            : Mycelium.aheadOf(rests, ahead, keeps(rests));
        if (rested === ahead)
            return;
        watchAhead(rested);
        follow();
    }
    // Whether a place's rows are shown: a step holds it, or it is Cells while a search
    // stands, whose rows count the cells by how they stand, so they move as any cell does,
    // which is what asks again for the cells found (ReadyRows' `findsApart`).
    function shows(one) {
        return wanted.includes(one.place) || (one.findsApart && searchedLast !== "");
    }

    // What the field says in its ask's place while he stands in a place whose headline has
    // a side, which it has only while the node doesn't answer: that side as words, so the
    // figures under it are said to be old where he reads them (B3QV1X, 7e8187a6). The top's
    // is said in Agents itself, and "" for a headline with none leaves the ask. Its instant
    // is worded as of now, so it's read again as each minute turns.
    property int minute: 0
    readonly property string headSaid: {
        void moved;
        void minute;
        const stood = (maker.launcher?.held ?? []).slice(-1)[0]?.row;
        const place = String(stood?.watches ?? "")
            || (stood?.from === maker && stood?.opens ? "mycelium" : "");
        const ready = place === "mycelium" ? top : watched[place] ?? null;
        void ready?.placings;
        return ready === null ? "" : ready.sideOf(ready.held[`head:${place}`]?.head);
    }
    Timer {
        running: places.open && places.headSaid !== ""
        repeat: true
        interval: places.minuteLong - Date.now() % places.minuteLong
        onTriggered: {
            places.minute += 1;
            interval = places.minuteLong - Date.now() % places.minuteLong;
        }
    }
    readonly property int minuteLong: 60000

    // The places the steps held as they were last followed, so the one a step newly shows
    // is known, and what is told of it: whether its rows stood for the step's own frame,
    // held ahead or kept from before, or were asked as it was taken and come a round trip
    // on, so the steps that fill late can be counted at home (B3QV1X, c228b58e). Only the
    // place the step shows, the last held: a door holds its part and its page in one step
    // and draws the page alone. An opening onto the steps he left is told as one too, its
    // rows kept from before, which is what its first frame draws.
    readonly property var steppedNow: []
    function stepTold(place) {
        const line = Mycelium.stepSaid(place, keeps(place), place === ahead);
        console.info(line);
        if (typeof stepSaid === "function")
            stepSaid(line);
    }
    // Lets a place go with all that is held of it.
    function forget(place) {
        const at = heldLately.indexOf(place);
        if (at >= 0)
            heldLately.splice(at, 1);
        watched[place].destroy();
        delete watched[place];
        delete actsHeld[place];
        // What a place lent, and each row it made a line for want of one, held the served
        // row after the place went, read at every change of a collection.
        delete lentOut[place];
        delete lentAs[place];
        delete bare[place];
        delete steppedInto[place];
    }

    // Watches each place newly held or rested on, and lets go the doors and the places left
    // longest.
    function follow() {
        const shown = wanted[wanted.length - 1] ?? "";
        if (Mycelium.served(shown) && !steppedNow.includes(shown))
            stepTold(shown);
        // The steps changed: the place watched ahead is one a step holds now, or one he
        // stepped past, and either way is watched ahead no more.
        if (wanted.join("\n") !== steppedNow.join("\n"))
            watchAhead("");
        const before = steppedNow.slice();
        steppedNow.length = 0;
        wanted.forEach(place => steppedNow.push(place));
        // A step put back as it was left, by Ctrl+O, Ctrl+T or an opening onto the steps he
        // left, holds its lens as it was asked then, though the ask was forgotten as he
        // left it: what the step watches is what he sees, so it is what is asked again,
        // and the rows that step to the lens are made again to say so. Unheld, :filter
        // alone judged the lens plain already and did nothing, and the lens turned whole
        // under him at Agents' next change. Only a place the steps newly hold: one held
        // already is the place before an ask, until its step is made again.
        for (const place of wanted) {
            const lens = before.includes(place) ? null : Lens.of(place);
            const whole = lens === null ? "" : Lens.asked(lens.base, lens.filter, lens.order);
            if (lens === null || whole === lens.base || askedOf[lens.base] === whole)
                continue;
            askedOf[lens.base] = whole;
            lensRemade(lens.base);
        }
        // A lens no step holds any longer is asked nothing: stepped into again, it is the
        // lens as served. Only while the launcher is open: shut, it holds no step to read
        // and keeps those he left, which an opening onto them draws as they were asked.
        for (const base of open ? Object.keys(askedOf) : []) {
            if (wanted.some(place => Lens.of(place)?.base === base))
                continue;
            delete askedOf[base];
            lensRemade(base);
        }
        // Read of the steps as they stand, since this runs as they change, before a
        // binding to them is made again.
        const now = Mycelium.watchedWith(wanted, ahead);
        for (const place of now) {
            if (!Mycelium.served(place))
                continue;
            if (!(place in watched))
                watched[place] = stepped.createObject(places, { place: place });
            const at = heldLately.indexOf(place);
            if (at >= 0)
                heldLately.splice(at, 1);
            heldLately.push(place);
            if (wanted.includes(place))
                steppedInto[place] = true;
        }
        // A lens as it was asked before is let go once no step holds it, rather than kept
        // among the places left of late: each ask names another place, so a lens narrowed
        // in four asks pushed out the pages and lists he had come by, which then filled
        // a round trip late as he stepped back. Come back to, it is asked for again. Only
        // while the launcher is open: shut, the steps he left are kept, and an opening
        // onto them draws the lens they hold as it was left.
        for (const place of open ? Object.keys(watched) : []) {
            const lens = now.includes(place) ? null : Lens.of(place);
            if (lens !== null && Lens.asked(lens.base, lens.filter, lens.order) !== lens.base)
                forget(place);
        }
        actsSoon();
        const held = (maker.launcher?.held ?? []).map(step => step.row?.key ?? "");
        // A door stands in its part while that part is held, so - from its page lands on
        // the row he came by, as it does from any step, though the part lists no such row,
        // as Networks lists none of a network at rest; it goes once the part is left.
        for (const part of Object.keys(doors)) {
            if (held.includes(doors[part].key))
                delete walked[part];
            else if (!walked[part] && !held.includes(partRow(part)?.key ?? ""))
                delete doors[part];
        }
        // Cells is kept whatever is held, as its search is asked on its connection.
        const kept = now.concat(["cells"]);
        while (heldLately.length > keptMost) {
            const left = Mycelium.letGo(heldLately, kept, ahead);
            if (left === "")
                break;
            forget(left);
        }
    }

    // The rows of a place as served, none until it's watched and answered. Under a part of
    // the top, the page a door stands on is offered too while it's held there, so the
    // launcher makes its step again as its rows change; and so is the page he holds from
    // this place, whatever it lists now.
    function rowsOf(place) {
        let rows = watched[place]?.rows() ?? [];
        // What Agents itself holds of the place stands after what the daemon serves of
        // it, as words of his kept in the shell for a cell do on its page (`also`).
        if (rows.length > 0 && typeof also === "function")
            rows = rows.concat(also(place) ?? []);
        for (const page of [doors[place], heldFrom(place)]) {
            if (page && !rows.some(row => row.key === page.key))
                rows = rows.concat([page]);
        }
        return rows;
    }

    // The page he holds a step into from `place`, or null. The launcher makes a held step
    // again only from a row the step above offers now (Held.js), and a cell leaves a list
    // as its standing changes, as a door's one slot in its part is taken by the next door,
    // so a page stood as last listed, its Pause never Resume, until he stepped out (a
    // council, 2026-12-14). Offered while it's held, it follows the daemon. Only a row
    // that watches a place of its own: a step into a row's acts is the list's to end.
    function heldFrom(place) {
        const held = maker.launcher?.held ?? [];
        const at = held.findIndex(step => step.row?.watches === place);
        const page = at < 0 ? null : held[at + 1]?.row ?? null;
        return page?.watches ? page : null;
    }

    // What a row stepping to another place holds: that place's rows, read as they're asked
    // for, so a step taken before they come fills a round trip later. Its rows are things,
    // so the foot reads none of them for its keys. The catalogue lists Cells' cells but
    // not what each holds, and a lens only as a place (Catalogue.js).
    function stepping(to) {
        const inside = () => places.rowsOf(to);
        const lists = Mycelium.catalogued(to);
        return Object.assign({ verbs: inside, targets: inside, watches: to, nested: true,
            empty: places.unread }, lists === "" ? {} : { [lists]: true });
    }

    // What each lens he stands in is asked to keep and to order by, by the lens as its row
    // names it: the place the daemon serves it filtered and ordered at (the seam's A Lens
    // Filtered and Ordered), which the row's step watches in the lens's stead. The daemon
    // keeps, orders and counts; the shell only names the place and draws its rows. Held
    // while a step holds the lens and forgotten as it's left (`follow`), so a lens stepped
    // into is the lens as served, as a filter of For You is a step and never a state.
    // Plain, so asking notifies nothing; the rows that step to the lens are made again.
    readonly property var askedOf: ({})

    // What a row stepping to `to` holds where `to` is a lens: the lens as he has asked it
    // here, with :filter and :sort for the line while he stands in it; its fold is the
    // place the daemon named, of the lens as asked already. Any other place as `stepping`.
    function lensStep(to) {
        const lens = Lens.of(to);
        if (lens === null)
            return stepping(to);
        const at = to === lens.base ? askedOf[to] ?? to : to;
        return Object.assign(stepping(at), { commands: () => places.lensCommands(at) });
    }

    // Asks the lens `base` to keep by `filter`'s words and to order by `order`, neither
    // for the lens as served: each row made that steps to it is let go, so the step he
    // holds is made again of a row that watches the place asked for (Held.js's remade),
    // under the key it had. The launcher is told first that the place the step shows is
    // another one, so it draws that place in its own order rather than holding the rows
    // of the one before still under it (Launcher.qml's placeAsked). Says whether what is
    // asked changed.
    function lensAsk(base, filter, order) {
        const to = Lens.asked(base, filter, order);
        if (to === (askedOf[base] ?? base))
            return false;
        if (to === base)
            delete askedOf[base];
        else
            askedOf[base] = to;
        maker.launcher?.placeAsked(maker);
        lensRemade(base);
        return true;
    }
    function lensRemade(base) {
        let gone = 0;
        for (const ready of [top].concat(Object.values(watched))) {
            gone += ready.letGo(ready.keys.filter(key =>
                Mycelium.stepTo(ready.served(key)?.acts)?.to === base));
        }
        if (gone > 0)
            moved += 1;
    }

    // The lines a lens gives the command line while he stands in `place`, the lens or its
    // fold: `:filter` narrows it by a standing, a machine, a repository or a network, and
    // `:sort` orders it by spend, context, age or turn, a ! turning the order round, as
    // the file chooser's does. Either alone puts that half back as the lens serves it.
    // Tab offers what the place's headline says would narrow it, each with how many cells
    // it keeps, and the orders it takes: the values there are now, never a list kept here.
    // From its fold the lens itself is asked, and he stands at its top; the headline
    // read is the lens's, which its fold has none of. An order the headline doesn't offer
    // is refused in Vim's words, since the daemon serves a lens named for one as no
    // place at all; while no headline is held, the lens not yet answered, no order is
    // known to be wrong, so the line says the lens is unread rather than blame the word.
    // A line that asks what the lens is asked already does nothing, and from the fold
    // leaves him in it.
    function lensCommands(place) {
        const lens = Lens.of(place);
        const whole = Lens.asked(lens.base, lens.filter, lens.order);
        const head = watched[whole]?.held?.[`head:${whole}`]?.head ?? null;
        const said = Words.of("agents:cells").said ?? {};
        // What each command does, named beside the line's own commands, as For You's is.
        const titles = Words.field.command ?? {};
        const launcher = maker.launcher;
        const asks = (filter, order) => {
            if (Lens.asked(lens.base, filter, order) === whole)
                return;
            if (lens.folds)
                launcher?.back();
            places.lensAsk(lens.base, filter, order);
        };
        const sorts = (head?.sorts ?? []).map(one => ({ value: String(one.value),
            note: String(one.note ?? "") }));
        return [{
                command: "filter",
                short: "filt",
                title: String(titles.filterCells ?? ""),
                bang: false,
                args: arg => {
                    const typed = Lens.keptBy(arg);
                    return (head?.filters ?? []).filter(one => !typed.includes(one.value));
                },
                run: call => asks(call.arg.trim() === "" ? []
                    : lens.filter.concat(Lens.keptBy(call.arg)), lens.order)
            }, {
                command: "sort",
                short: "sor",
                title: String(titles.sortCells ?? ""),
                bang: true,
                args: sorts,
                run: call => {
                    const order = Lens.ordered(lens.order, call.arg, call.bang);
                    const word = call.arg.trim().toLowerCase();
                    if (order === null)
                        launcher?.commandSay("E471: Argument required", true);
                    else if (word !== "" && head === null)
                        launcher?.commandSay(String(said.sortUnread ?? ""), true);
                    else if (word !== "" && !sorts.some(one => one.value === word))
                        launcher?.commandSay(`E475: Invalid argument: ${call.arg.trim()}`, true);
                    else
                        asks(lens.filter, order);
                }
            }];
    }

    // A cell's acts as rows, made once they're first asked for and kept with its row: what
    // d, an act's own key and the command line reach from its row, its step in being its
    // page.
    function acted(ready, row, key) {
        let made = null;
        return () => {
            if (made === null) {
                const acts = ready.actsOf(row);
                ready.repeats[key] = ready.repeats[key] ?? {};
                const kept = Ready.actKeys(acts, ready.repeats[key]);
                made = acts.map((one, at) => places.own(ready, key, one, row)
                    ?? ready.actRow(key, one, kept[at]));
            }
            return made;
        };
    }

    function own(ready, key, one, row) {
        return typeof actMade === "function" ? actMade(ready, key, one, row) ?? null : null;
    }

    // A cell's acts, kept by its place and key with the served row they're made of. A row
    // is made again as its drawer comes, of the row served before, and a drawer comes for
    // the rows beside the selection as an arrow asks for it: its acts made again with it
    // were owed in the path of the very key that lands there next, eight rows a cell paid
    // by an arrow in a turn of the keeps-up test where nothing changed (2026-12-14). So a
    // row made of the served row it was made of before keeps the acts it had, owed again
    // only where they aren't made yet. A row told anew is another served row, and `remade`
    // forgets them all, what an act of the shell's is made of having changed. Those of
    // rows no longer served go once a place holds past `actsKept`.
    readonly property var actsHeld: ({})
    function cellActs(ready, served, row, key) {
        actsHeld[ready.place] = actsHeld[ready.place] ?? {};
        const held = actsHeld[ready.place];
        if (held[key]?.of !== served) {
            const one = { of: served, made: false, acts: null };
            const acts = acted(ready, row, key);
            one.acts = () => {
                one.made = true;
                return acts();
            };
            held[key] = one;
            const keys = Object.keys(held);
            if (keys.length > actsKept)
                for (const kept of keys)
                    if (!(kept in ready.held))
                        delete held[kept];
        }
        if (!held[key].made)
            owes(ready, key, held[key].acts);
        return held[key].acts;
    }

    // A cell's acts are made as its row is first landed on, eight rows a cell, so a held
    // arrow paid for 40 in one frozen turn of the keeps-up test, its cells told again before
    // it (2026-12-14), where the tree's rows were wrapped ahead of the key that would pay
    // for them. So those of a place he holds are made ahead, a few cells' a frame after the
    // one that drew their rows. A place not held waits until it is; a row let go since is
    // passed over, as is one a search found, which is made apart; and the oldest owed go
    // past `actsKept`, so a place never held again holds nothing. They're counted as a
    // telling's (the provider's tally's `told`), being no key's.
    readonly property var actsOwed: []
    property bool actsWaiting: false
    property int actsEachFrame: 2
    readonly property int actsKept: 512
    function owes(ready, key, acts) {
        if (actsOwed.some(owed => owed.acts === acts))
            return;
        actsOwed.push({ place: ready.place, key: key, acts: acts });
        if (actsOwed.length > actsKept)
            actsOwed.shift();
        // After this turn, the row made by then, which a launcher with no frame to wait for
        // would otherwise be asked of before it is.
        Qt.callLater(actsSoon);
    }
    function actsSoon() {
        if (actsWaiting || !open || typeof maker.launcher?.afterFrame !== "function"
            || !actsOwed.some(owed => wanted.includes(owed.place)))
            return;
        actsWaiting = true;
        maker.launcher.afterFrame(() => {
            actsWaiting = false;
            if (typeof maker.felt === "function")
                maker.felt("ahead", actsAhead);
            else
                actsAhead();
        });
    }
    function actsAhead() {
        if (!open)
            return;
        const before = maker.tally?.rows ?? 0;
        let count = 0;
        for (const owed of actsOwed.splice(0)) {
            if (watched[owed.place]?.made[owed.key]?.operands !== owed.acts)
                continue;
            if (count >= Math.max(1, actsEachFrame) || !wanted.includes(owed.place)) {
                actsOwed.push(owed);
                continue;
            }
            count += 1;
            owed.acts();
        }
        if (maker.tally)
            maker.tally.told += maker.tally.rows - before;
        actsSoon();
    }

    // The rows a step into a row shows where Agents lists more than its acts (`under`).
    function beneath(ready, row, key) {
        const more = typeof under === "function" ? under(row) ?? null : null;
        if (more === null)
            return {};
        const acts = acted(ready, row, key);
        const rows = () => more.rows(acts());
        // One served no act with nothing listed under it either, as a closed orchestrator
        // nothing reopens that he never talked to, holds nothing a step could show: it
        // stepped into an empty list. So it holds none and is a line (lineOf), until
        // something comes under it (underMoved), which is why each such row is kept here
        // with what it was made as (B3QV1X, 2026-12-15). Only one its place serves is
        // kept: one a search found apart is made again with its answer, and is let go by
        // nothing here, so kept it was asked after at every talk and never made again.
        const actless = ready.actsOf(row).length === 0;
        const line = actless && more.none();
        if (actless && ready.held?.[key] !== undefined) {
            bare[ready.place] = bare[ready.place] ?? Object.create(null);
            bare[ready.place][key] = { row: row, line: line };
        } else if (bare[ready.place]) {
            delete bare[ready.place][key];
        }
        return line ? {} : { verbs: rows, targets: rows };
    }
    // Whether Agents lists nothing under a row served no act, or null where its place
    // serves that row no more, which is forgotten.
    function nothingUnder(row, place, key) {
        if (!serves(place, key))
            return null;
        const more = typeof under === "function" ? under(row) ?? null : null;
        return more === null || more.none();
    }
    // What Agents lists under a row has changed, as a talk comes to a closed orchestrator
    // or its last is forgotten: a row made a line for holding nothing was made once and
    // stood, as one lent was (lentCame). Those whose making no longer says what is under
    // them are made again, and no other row, each forgotten before it's let go, as
    // lentMoved forgets, with each its place serves no more. Says how many it let go.
    readonly property var bare: ({})
    function underMoved() {
        const turned = Mycelium.turned(bare,
            (one, place, key) => places.nothingUnder(one.row, place, key));
        let gone = 0;
        for (const [place, keys] of turned)
            keys.forEach(key => delete bare[place][key]);
        for (const [place, keys] of turned) {
            const ready = place === top.place ? top : watched[place];
            gone += ready?.letGo(keys) ?? 0;
        }
        if (gone > 0)
            moved += 1;
        return gone;
    }

    // A served row as Agents draws it: its step taken as Mycelium.js says, a cell's acts
    // within reach of its row, everything else as served.
    function made(ready, served, key) {
        const led = typeof leads === "function" ? leads(served) ?? null : null;
        const whole = led === null ? served
            : Object.assign({}, served, { acts: [led].concat(served.acts ?? []) });
        const said = typeof worded === "function" ? worded(whole, ready) : whole;
        // How it stood on the launcher's own is forgotten as it's made, and kept anew only
        // if it stands on it still (lentRow): one served again with another step, or as
        // no row, was asked after at every collection's change (a council, 2026-12-15).
        if (lentAs[ready.place])
            delete lentAs[ready.place][key];
        if (said === null)
            return null;
        const to = Mycelium.stepTo(ready.actsOf(said))?.to ?? "";
        const how = to === "" ? "" : Mycelium.taken(ready.place, said.thing, to);
        if (how === "ours") {
            lentOut[ready.place] = lentOut[ready.place] ?? Object.create(null);
            lentOut[ready.place][key] = true;
            return lentRow(ready, said, key, Mycelium.ours(to));
        }
        // A step to a place this shell knows none of, as a daemon a release ahead of it
        // serves, is left off the row, as lentRow leaves one the launcher holds no row for:
        // kept, the row stepped into nothing and said nothing, and its other acts were no
        // longer listed under it either (a council, 2026-12-14).
        const row = to === "" || how !== "" ? said : Object.assign({}, said, {
            acts: (said.acts ?? []).filter(one => one.step !== "rows")
        });
        // Whether its Return is an act of its own rather than its step, which a door made of
        // it reads (foundDoor) and its mark is inked by (Choice.qml's actsToo). One that
        // leads with its drawer has none: a door to its page says more than the drawer
        // beside it. Nor has one whose Return act the shell can't say, whose Return steps to
        // its page (stood): read as having one, a door made of it did the act after.
        const first = ready.actsOf(row)[0] ?? null;
        const cell = row.kind === "cell" ? { operands: cellActs(ready, served, row, key),
            returnsFirst: first !== null && first.to !== to && first.step !== "drawer"
                && row.unreturned !== true }
            : beneath(ready, row, key);
        if (how === "under")
            return stood(paged(ready.thing(row, key, Object.assign(lensStep(to), cell)),
                ready, row), row);
        if (how !== "door")
            return stood(ready.thing(row, key,
                Object.assign(lineOf(first, cell), ending(first, cell))), row);
        const door = paged(ready.thing(row, key, Object.assign(stepping(to), cell, {
            lands: true,
            stays: true,
            run: () => places.door(ready, key, to, false)
        })), ready, row);
        if (door === null)
            return null;
        // Return is the first act where Agents makes it, which the row then says itself;
        // else what `returned` says, said here so no row makes its acts to be drawn. A row
        // whose Return act the shell can't say has none, so its Return steps to its page.
        if (row.unreturned === true)
            door.returns = undefined;
        else if (door.returns === undefined)
            door.returns = returned(ready, row, key, to, cell.operands);
        return door;
    }
    // A row with no act and nothing under it, as a part nothing reads yet (Footprint's
    // Traffic saying "…"), is no act: its mark is as quiet as its neighbours' that hold
    // more (Choice.qml's idle), where it alone wore its hue (B3QV1X, 2026-12-14). Its
    // Return holds still, the launcher open and the cursor where it was, and the foot
    // says there's nothing more: Return shut the launcher on a line he'd only come to
    // read, as on any row with no act (B3QV1X, 2026-12-14). What makes such a row a line,
    // and nothing for any other: `first` is its first act, null for none, and `fields`
    // what it is given beside the served row, its rows under it among them, which a row
    // with none under it now is given none of (beneath).
    function lineOf(first, fields) {
        return first === null && typeof fields.verbs !== "function"
            ? { idle: true, still: true, stillWhy: places.nothingMore } : {};
    }
    // What a row's Return ends is its act's to ask for, as on the act's own row: whether a
    // Return ends something is read from the act a row returns, never from a row holding
    // verbs (Catalogue.js's endsSomething). So a session to reopen whose folder is gone,
    // which Return forgets, writes :forget for a second Return to run, rather than
    // forgetting at the first.
    function ending(first, fields) {
        const ends = first !== null && typeof fields.operands === "function"
            && (Words.ending(first.key).ends ?? "") !== "";
        return ends ? Object.assign({}, fields, { returns: fields.operands()[0] }) : fields;
    }

    // A row that steps to a page names no acts on its drawer: the page holds each as a row
    // (the seam's "Where Today's Acts Go"), and the launcher names a row's verbs there
    // where its drawer gives none, which for such a row are its page's rows. A cell's
    // drawer names the acts its row serves, by their words and never by making them, as a
    // session's did: nothing he could read there is lost (Mycelium.js's drawerActs).
    function paged(one, ready, row) {
        const drawn = one?.drawer;
        if (typeof drawn !== "function")
            return one;
        if (row.kind !== "cell")
            return Object.assign(one, { drawer: () => places.naming(drawn(), []) });
        // Named as its drawer is asked for, and by a cell found too, whose drawer comes
        // apart from its row (foundDrawer).
        const acts = () => Mycelium.drawerActs(ready.actsOf(row), places.actNamed,
            typeof returns === "function" ? returns(row, ready.actsOf(row)) : "");
        return Object.assign(one, {
            drawerActs: acts,
            drawer: () => places.naming(drawn(), acts())
        });
    }
    // An act's name as its row says it (ReadyRows.qml's actRow): the daemon's own where it
    // serves one, else its key's words as the act stands.
    function actNamed(act) {
        return typeof act.name === "string" && act.name !== "" ? act.name
            : Words.name(act.key, typeof act.wordState === "string" ? act.wordState : "");
    }
    function naming(drawer, acts) {
        return drawer ? Object.assign({}, drawer, { acts: acts }) : drawer;
    }

    // A cell's drawer kept under the selection reads nothing of what it answered him, however
    // long: only a key of his does, his Go To the cell or his Talk showing the answer (Joel,
    // 2026-12-18: "some just hovering over them marks them as read"). What a cell's row is
    // keyed by, its address after it.
    readonly property string cellKeyed: "cell:"

    // A row whose Return act the shell can't say, and left out, steps in among the acts it
    // has, as the right arrow does, so Return does none of the acts after it. Any other
    // row is as made.
    function stood(one, row) {
        if (one === null || row.unreturned !== true)
            return one;
        return Object.assign(one, { verb: "more", now: false, later: false, stays: true,
            targets: one.verbs, wordsId: undefined, returns: undefined,
            run: () => places.maker.launcher?.enter(one) });
    }

    // A row of the launcher's own, standing where the daemon serves its step: the row that
    // place has, so the step is into the place itself, saying what the daemon serves of it.
    // Where the launcher holds none, the row stands as served without the step, which
    // would lead into nothing: a figure still copies and a part still shows its drawer.
    function lentRow(ready, row, key, ours) {
        const lend = () => typeof lent === "function" ? lent(ours, row) ?? null : null;
        const own = lend();
        // While the launcher holds none, the row as served without its step. One the step
        // was all of is left with no act, so it's a line as any served row with none is
        // (lineOf): made as served it alone wore its hue on its page, and Return on it
        // shut the launcher (B3QV1X, 2026-12-15). So is one left with its drawer's step
        // alone, which this launcher steps into from no row (ReadyRows.qml's actsOf): its
        // drawer still shows beside it. The word is said of now: a place the launcher
        // holds no row for yet, or keeps back while the screen is shared, reads the same.
        if (own === null) {
            lentKept(ready.place, key, { ours: ours, row: row, line: true });
            const left = ready.actsOf(row).filter(one => one.step !== "rows");
            return ready.thing(Object.assign({}, row, { acts: left }), key,
                lineOf(left[0] ?? null, {}));
        }
        // One thing of a collection's, as a cell's quest, stands as served and holds what
        // its own row holds, read as it's asked for: that row is made again as its thing
        // moves, a quest's session parking, which this place isn't told. Kept as a step,
        // so it's made a line once that collection holds its thing no more (lentCame).
        if (Mycelium.oneOf(ours)) {
            lentKept(ready.place, key, { ours: ours, row: row, line: false });
            const inside = () => lend()?.verbs?.() ?? [];
            return ready.thing(row, key, { verbs: inside, targets: inside });
        }
        // Its side is the served row's, so it waits for its first figure of a watch as
        // that row would, and what it draws with that side waits with it (ReadyRows.qml's
        // sideDrawn): Health's page is made of such rows, and each blinked the unread
        // mark as he stepped in.
        const side = ready.sideDrawn(row, key);
        const shown = side.shown;
        // Made anew rather than copied, so its name is made ready to match from the name
        // served (Member.js). It wears the mark its part is served with, as that part's
        // row does on a page, where the launcher's own row wore its place's: the top's AI
        // Spend wore the agent's (B3QV1X, 2026-12-14).
        const marked = shown.glyph === undefined ? {}
            : { glyph: Ready.glyphOf(shown.glyph, Theme.glyph), hue: shown.hue ?? "" };
        return maker.member(Object.assign({}, own, {
            name: row.name ?? own.name,
            side: Ready.sideJoined(side.items),
            sideItems: side.items,
            note: ready.noteOf(shown),
            graph: shown.graph ?? null
        }, side.waits ? { sideWaits: true } : {}, marked,
            row.drawer ? { thing: true, drawer: () => ready.drawerOf(row, key) } : {}));
    }
    // The rows lent are made again, as the launcher's own row for one changes: the top's,
    // and those of each place held, where Health and a cell's page stand on them too. Only
    // those: Landed's row is a new one each time a cell lands something, and every row of
    // every place held was made again for it, a fold of fifty cells and their acts each
    // minute or two of a busy fleet (a council, 2026-12-14). Says how many it let go.
    // What was lent is forgotten before any is let go: the launcher reads a place's rows
    // again as they're let go, inside that call, which lends each anew, and forgotten
    // after it those were lost, so the next change let go none and Landed's row stood
    // without its step from the shell's start (a run on niri, 2026-12-14).
    readonly property var lentOut: ({})
    function lentMoved() {
        let gone = 0;
        const lent = Object.keys(lentOut).map(place => [place, Object.keys(lentOut[place])]);
        for (const [place] of lent)
            delete lentOut[place];
        for (const place of Object.keys(lentAs))
            delete lentAs[place];
        for (const [place, keys] of lent) {
            const ready = place === top.place ? top : watched[place];
            gone += ready?.letGo(keys) ?? 0;
        }
        if (gone > 0)
            moved += 1;
        return gone;
    }
    // A collection of the launcher's says its things changed. A row made a line for want
    // of the launcher's own (lentRow) was made once and stood: Health's Budgets, made while
    // the screen was shared and AI Spend held no budget, still held still and said there
    // was nothing more once the share ended and Spend held it (a council, 2026-12-15).
    // So did a step into a collection's one thing whose thing then went, a step into
    // nothing. Each such row is kept by place and key with whether it was made a `line`,
    // in maps that inherit nothing, a key being the daemon's to choose. Those whose
    // making no longer says whether the launcher holds their own are made again, and no
    // other row lent, so a collection that changes each minute lets go nothing where none
    // turned. Each is forgotten before it's let go, as lentMoved forgets, with each its
    // place serves no more. Says how many it let go.
    // Each collection a place is held by is heard here, a turn after it says so: Spend says
    // it as a share ends, from the same change its own place turns on, and asked inside
    // that change it may still be read as the shared one, holding no budget (a council,
    // 2026-12-15). A turn on, several saying so at once are one reading.
    readonly property var lentAs: ({})
    function lentKept(place, key, how) {
        lentAs[place] = lentAs[place] ?? Object.create(null);
        lentAs[place][key] = how;
    }
    function lender(name) {
        return typeof lenderOf === "function" ? lenderOf(name) ?? null : null;
    }
    Instantiator {
        model: Mycelium.lenders()

        Connections {
            required property string modelData
            target: places.lender(modelData)

            function onChanged() {
                Qt.callLater(places.lentCame);
            }
        }
    }
    // A collection's served rows say each change they hear, which is when a thing named by
    // its id comes or goes. Its own `changed` says less: Code says it for no repository
    // arriving, and Quests only while its own rows are wanted, so a cell's Repository or
    // Quest made a line before the launcher held its thing stood so once it came (a
    // council, 2026-12-15).
    Instantiator {
        model: Mycelium.lenders()

        Connections {
            required property string modelData
            target: places.lender(modelData)?.served ?? null

            function onHeard(changed, gone) {
                Qt.callLater(places.lentCame);
            }
        }
    }
    // Whether the launcher holds no row for what a kept row stands on, or null where its
    // place serves that row no more, which is forgotten.
    function lentGone(one, place, key) {
        if (!serves(place, key))
            return null;
        return (typeof lent === "function" ? lent(one.ours, one.row) ?? null : null) === null;
    }
    function lentCame() {
        const come = Mycelium.turned(lentAs, (one, place, key) => places.lentGone(one, place, key));
        let gone = 0;
        for (const [place, keys] of come)
            keys.forEach(key => delete lentAs[place][key]);
        for (const [place, keys] of come) {
            const ready = place === top.place ? top : watched[place];
            gone += ready?.letGo(keys) ?? 0;
        }
        if (gone > 0)
            moved += 1;
        return gone;
    }
    // The rows named of one place are let go with the acts kept for them, the rest kept as
    // made, so each is made again as it's next read: for a maker that knows which rows read
    // what has come since, as Agents does those made before their session was heard. One
    // a search found apart from the watch is let go with them. Says how many it let go.
    function remadeAt(place, keys) {
        const ready = place === top.place ? top : watched[place];
        if (actsHeld[place] !== undefined)
            for (const key of keys)
                delete actsHeld[place][key];
        const gone = (ready?.letGo(keys) ?? 0) + (ready?.foundLetGo(keys) ?? 0);
        if (gone > 0)
            moved += 1;
        return gone;
    }
    // Whether a place serves a row by this key now.
    function serves(place, key) {
        const ready = place === top.place ? top : watched[place];
        return ready?.held?.[key] !== undefined;
    }
    // Whether a place holds a row by this key now: one its watch serves, or one a search
    // found apart from it, which no watch serves and which is made all the same.
    function holds(place, key) {
        const ready = place === top.place ? top : watched[place];
        return serves(place, key) || ready?.foundMade?.[key] !== undefined;
    }
    // Every row made is let go, so each is made again as it's next read, from what its
    // making reads as that now stands: the launcher's own row lent for it, or the session
    // an act of the shell's is made of. Says how many it let go.
    function remade() {
        const readies = [top].concat(Object.keys(watched).map(place => watched[place]));
        const early = readies.reduce((sum, ready) => sum + Object.keys(ready.made).length, 0);
        for (const place of Object.keys(actsHeld))
            delete actsHeld[place];
        for (const ready of readies)
            ready.remade();
        moved += 1;
        return early;
    }

    // The page each door stands on, by the part of the top it stands under.
    readonly property var doors: ({})
    // The parts whose page a walk from outside offered and hasn't stepped into yet, so the
    // step into the part on its way there doesn't let the page go.
    readonly property var walked: ({})

    // A part of the top's own row, by the name the daemon keys it with, or null where it
    // serves none.
    function partRow(name) {
        return top.served(`row:mycelium:${name}`) ? top.rowAt(`row:mycelium:${name}`) : null;
    }

    // The rows a walk from outside takes to the page of the cell at `address`: Cells, then
    // its page, keyed as every row of the cell is and saying `name` until its head is read
    // (pageWalk). None where the daemon serves no Cells.
    function cellWalk(address, name) {
        return pageWalk("cells", `cell/${address}`, {
            key: `${cellKeyed}${address}`,
            name: name,
            glyph: Theme.glyph.agent
        });
    }

    // The same to the page of the network the node calls `name`: Networks, then its page.
    // One at rest behind its shape's fold is no row of Networks' own, and is still walked
    // to, as a cell Cells doesn't list is. Its name is written as one part of the place, as
    // the daemon writes it: a tree's holds a colon and a slash, which raw read as more
    // parts, a place nothing serves.
    function networkWalk(name) {
        return pageWalk("networks", `network/${Mycelium.part(name)}`, {
            key: `network:${name}`,
            name: name,
            glyph: Theme.glyph.networks
        });
    }

    // The rows a walk from outside takes to a thing's page at the place `to`: the `part` of
    // the top its pages stand under, then the page, offered there as a door's is and keyed
    // as every row of the thing is (`door.key`), so the walk finds it whether or not the
    // part lists the thing. No row of it is served to make it of, so it says `door.name`
    // until its page's head is read (doorNamed). None where the daemon serves no such part.
    function pageWalk(part, to, door) {
        const under = partRow(part);
        if (under === null)
            return [];
        const page = maker.thing(Object.assign({
            thing: true,
            verb: "more",
            hue: "program",
            stays: true
        }, door, { name: headName(watched[to] ?? null) || door.name }, stepping(to)));
        doors[part] = page;
        walked[part] = true;
        moved += 1;
        return [under, page];
    }

    // The row a walk from outside takes on from a thing's page into one part of it, which
    // steps to the place `to`: offered on the page `page` as a door is and keyed as the
    // daemon keys that part's row there (`part.key`), so the walk finds it before the
    // page's rows are read, and the served row takes its place once they are.
    function partWalk(page, to, part) {
        const row = maker.thing(Object.assign({ verb: "more", hue: "program", stays: true },
            part, stepping(to)));
        doors[page] = row;
        walked[page] = true;
        moved += 1;
        return row;
    }

    // A page walked to from outside is named as its head serves it once that's read, as
    // the page of a row found is, so the daemon says what it's called, never the walk.
    function doorNamed(ready) {
        const name = headName(ready);
        let named = false;
        for (const part of Object.keys(doors)) {
            const door = doors[part];
            if (door.watches === ready.place && name !== "" && door.name !== name) {
                doors[part] = Object.assign({}, door, { name: name });
                named = true;
            }
        }
        return named;
    }

    // What a place watched is called in the head it was served, "" before one is read.
    function headName(ready) {
        return String(ready?.held[`head:${ready.place}`]?.head?.name ?? "");
    }

    // A door is another thing's page, met in a place that is some thing's: it is followed
    // as Ctrl+] is, so it stands under its own part of the top and Ctrl+O and Ctrl+T come
    // back to where it was pressed. Tab and Ctrl+] land through the row's `run`, the
    // launcher keeping where they left. This is what Return does on one: a cell's first
    // act, as on any cell's row, and on a network or a machine the door itself, keeping
    // where it was pressed.
    function returned(ready, row, key, to, acts) {
        const first = ready.actsOf(row)[0] ?? null;
        if (typeof acts === "function" && first !== null && first.to !== to)
            return acts()[0];
        return maker.thing({
            key: `${key}:door`,
            verb: "more",
            name: row.name ?? "",
            stays: true,
            run: () => places.door(ready, key, to, true)
        });
    }

    // Goes through a door: to the top's part the thing's pages stand under, then into its
    // page, as one jump. `tagged` keeps where it was pressed for Ctrl+T, which the launcher
    // does itself for Tab and Ctrl+]. Where the top serves no such part, the page opens
    // under its row. It answers whether it went: a row served no more reaches nothing,
    // and Ctrl+], whose way back the launcher keeps, keeps none of a press that stayed
    // (Held.js's ofLanding), as a door from outside Agents answers (Doors.qml).
    function door(ready, key, to, tagged) {
        const row = ready.served(key);
        const page = row ? ready.thing(row, key, stepping(to)) : null;
        return page !== null && through(page, Mycelium.partOf(row.thing), tagged);
    }

    // Lands on `page`, a thing's own, under `part` of the top, as a door does, and
    // answers whether it went.
    function through(page, part, tagged) {
        const launcher = maker.launcher;
        if (!launcher)
            return false;
        const under = partRow(part);
        if (under === null)
            return launcher.enter(page) !== false;
        const came = { held: launcher.held, here: launcher.placeLeft() };
        // The part offers the page before it's stepped into, as a walk from outside
        // leaves it (pageWalk), and the walk ends in the page itself (`onto`): from
        // inside Agents it then goes on from the steps he stands on, where it walked
        // from home and listed the part on its way (B3QV1X, 2026-12-15).
        const before = { door: doors[part], walked: walked[part] };
        doors[part] = page;
        walked[part] = true;
        launcher.oneJump(() => launcher.walkTo({ onto: page, spot: "",
            trail: ["collection:agents", launcher.steadyId(under)] }));
        // Walked to from what he typed, - goes back to that in one, past the steps the
        // walk took, as it did from a session found in the old tree (VKCF3Z, 2026-10-29:
        // "← is where you came from"); a door on a page is climbed out of step by step.
        // Only on the page's own step: a walk that stopped short stands on a step he held
        // before it, which the way back holds too, and marked, - from it led back to
        // itself for good. Nor is the page offered on by a part he never reached it in:
        // the part's door stands as it did before the press.
        const stood = launcher.held;
        const reached = stood.length > 0 && stood[stood.length - 1].row === page;
        if (!reached) {
            for (const [kept, was] of [[doors, before.door], [walked, before.walked]]) {
                if (was === undefined)
                    delete kept[part];
                else
                    kept[part] = was;
            }
            // Still on the steps he pressed it from, the press stayed; moved to a step
            // short of the page, it went, and its way back is kept as any walk's is.
            if (stood === came.held)
                return false;
        } else if ((came.here?.typed ?? "") !== "" && stood !== came.held) {
            stood[stood.length - 1].came = came;
        }
        if (tagged)
            launcher.tagsBack = launcher.tagsBack.concat([came]);
        return true;
    }
}
