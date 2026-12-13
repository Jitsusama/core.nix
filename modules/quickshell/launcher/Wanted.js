.pragma library

// Whether a source's rows are wanted now, from where the launcher stands, so
// a source whose rows cost much builds them only then and a change nobody
// sees builds none (Provider.qml's wanted). One opening on Joel's shell made
// 6,933 rows, most of them sessions' that home only counts (Joel,
// 2026-11-08: "weird lag can happen").
//
// `stands` is what the launcher says of itself: whether its catalogue is
// walked from outside (`cataloguing`), whether it's `open`, the steps
// `held`, each with the row it stepped into, the acts `becoming`, each with
// the source whose rows it waits on, and whether anything's typed
// (`typing`), never what, so a source's wanted is asked again only as that
// turns rather than on every key: 65 sources' were, about a millisecond of
// each key before it searched (2026-11-11). A source is
// `asleep` while it waits its turn to wake as an opening fills in, and
// `warming` while its home rows are made shut, so the first opening after
// a start draws from what's kept. The source a chord opens into is
// `entering` until its step is held, and the launcher is `viewing` while
// its command line is over a viewer's.
function wanted(stands, source) {
    // Walked from outside, every row is read.
    if (stands.cataloguing) {
        return true;
    }
    if (!(stands.open || source.warming)) {
        return false;
    }
    // Over a viewer, as : in swayimg opens it, the line hides every row, so
    // none is made for it: Joel's two at 23:43 made 84 and 38 home rows, and
    // took 110 and 75 ms to their frames (2026-11-14).
    if (stands.viewing) {
        return false;
    }
    // Opened into a place, only that place is shown, from the opening's
    // first moment: open before its step was held, the launcher stood at
    // home for an instant, and every source home names made its rows for
    // it, put away at once. Each Super+Tab reopening made 35 rows of
    // Capture, Today, Time and Agents (3TXW9E's measure, 2026-11-10).
    if (stands.entering) {
        return source === stands.entering
            || stands.becoming.some(one => one.from === source);
    }
    // Held, or with an act of its own waiting to be agreed, its rows are
    // read for what's shown and for what the act becomes.
    if (stands.held.some(step => step.row?.from === source)
        || stands.becoming.some(one => one.from === source)) {
        return true;
    }
    // In another place, only that place is shown and searched.
    if (stands.held.length > 0) {
        return false;
    }
    // At home, what's typed searches every place, and home names what each
    // holds, unless it says what it holds itself, as Agents does; while a
    // kept opening fills in, only once it's woken (wakingOrder).
    return stands.typing || !(source.saysAtHome || source.asleep);
}

// Whether rows home shows, or a few places read (`readers`), are read now:
// walked from outside, open at home, or with one of those places wanted.
// Opened by a chord straight into another place, as Super+V opens Copies,
// they aren't, where Agents made its own rows (Sessions to Reopen, Landed,
// Recent, Start and Budgets) as any opening began (H6EDLC, 2026-11-11).
// At home, the first reader, whose rows they are, reads them only once it
// wakes in its turn, or something's typed. Read as the launcher opened,
// Agents' made about 6 of its 100 ms over twelve of the keys lab's
// openings (its profile, 2026-11-20), and read as Now woke, they made
// Now's turn the longest.
function readAt(stands, readers) {
    if (stands.cataloguing) {
        return true;
    }
    if (!stands.open || stands.viewing) {
        return false;
    }
    // Opening into a place, nothing is held yet but home isn't shown either.
    const home = stands.held.length === 0 && !stands.entering;
    const dozing = !stands.typing && readers[0]?.asleep === true;
    if (home) {
        return !dozing;
    }
    // Held in the first reader, its rows are shown, so they're read at once.
    if (readers[0] && wanted(stands, readers[0])) {
        return true;
    }
    // In another place that reads them, as Now reads Sessions to Reopen,
    // they wait for the first reader to wake as at home, so a kept opening
    // into Now makes them in that reader's turn, never in its fill.
    return !dozing && readers.slice(1).some(one => one !== null && wanted(stands, one));
}

// Whether a source waits its turn to wake as a kept opening fills in: any
// home's rows read but one that says what it holds itself, whose rows home
// never wants, unless it reads rows home shows of its own as it wakes
// (`readsHome`), as Agents' Sessions to Reopen and Budgets are.
function wakesInTurn(source) {
    return !source.saysAtHome || source.readsHome === true;
}

// The source a step into `from` holds anew, read just before the step is
// held, or null: one no step in `held` holds, whose rows the step read laid
// out as they stand (Provider.qml's readsAfreshUnwanted). Asked once it's
// held, that would be asked of a source wanted by then. One that kept its
// rows while unwanted, as Windows does, says as it's held the rows it made
// at last, and so does Agents stepped into from where its own rows after
// its sessions' aren't read, which the step must show; neither is named.
function heldAnew(from, held) {
    if (from?.readsAfreshUnwanted !== true) {
        return null;
    }
    return held.some(step => step.row?.from === from) ? null : from;
}

// Whether a source's change is only what a step read of it a moment before:
// told by the source itself (no `launchers` reason), while the step that
// holds it anew (heldAnew's `newlyHeld`) is being held. Wanted only from
// then, it compares its rows with what it said when last wanted, so it
// says they changed, and made again, each of Joel's steps into Agents by
// an arrow and Return waited 16 to 25 ms for its frame, where other steps
// as long waited a median 2 (his journal, 2026-11-19 and 20). Any other
// source's change then is its own, and refreshes as ever.
function readByStep(source, newlyHeld, launchers) {
    return newlyHeld !== null && source === newlyHeld && launchers === undefined;
}

// The order a kept opening's sources wake in, a few a frame, rather than
// all at once as it opened, which held Joel's shell 195 to 220 ms past
// its first frame (2026-11-10 20:39): those home's rows read, in home's
// order, a place's own and then those it holds, so the rows shown fill
// first, then every other in `all`'s order, each that waits its turn
// (wakesInTurn). `place(id)` is the place an
// id names, as `{ stands, holds }`, or null, and `source(id)` the source
// an id or a place's `stands` reads, or null.
function wakingOrder(home, place, source, all) {
    const order = [];
    const add = one => {
        if (one && !order.includes(one)) {
            order.push(one);
        }
    };
    // A place holds places, as Machine holds Power, but never itself, so
    // the walk ends; the depth only guards a vocabulary that one day did.
    const walk = (id, depth) => {
        const placed = place(id);
        if (placed === null) {
            add(source(id));
        } else if (depth < 8) {
            add(placed.stands ? source(placed.stands) : null);
            for (const held of placed.holds) {
                walk(held, depth + 1);
            }
        }
    };
    for (const id of home) {
        walk(id, 0);
    }
    for (const one of all) {
        add(one);
    }
    return order.filter(one => wakesInTurn(one));
}

// The source an id names, by the name `provider(id)` gives it, the first in
// `all` whose `nameOf` is that, or null: each source's name read once, and
// each id's asked once. Searched for each id and each source, an opening
// asked the vocabulary about 2,100 times as it filled (H6EDLC's profile,
// 2026-11-12).
function sourceNamed(all, nameOf, provider) {
    const byName = new Map();
    for (const one of all) {
        const name = nameOf(one);
        if (!byName.has(name)) {
            byName.set(name, one);
        }
    }
    return id => byName.get(provider(id)) ?? null;
}

// Whether an opening leaves finding home and joining its sources to a
// slice after its fill's frame (Launcher.qml's fillFound), since the card
// already shows what was kept: only a fill run by `filled()`, and so
// sure of a slice to follow, with a home kept for the card to stand on
// until then (H6EDLC, 2026-11-18). A place's fill does where the place is
// `plain`, a collection's own that leads nowhere deeper and lands on no
// row, the card showing it as its chord drew it until then: its
// joining and its search ran 4 to 10 ms of the one turn its fill is, and
// that turn held Joel's thread 13 to 27 ms in 14 openings past 30 ms in
// one evening (2026-12-11). Any other place's steps into it read what's
// joined, so it and any other opening find and join in the open. Nor
// while the screen may be shared (`shared`, Shared.js's hidden): home kept
// from before a share can name what it hides, an ask or a copy, which its
// first frame would draw on the shared screen (5GLTPH, 2026-11-19). An
// opening that never says counts as shared, as Shared.js fails closed.
function findsLater(opening) {
    return opening.byFill && opening.kept > 0 && opening.shared === false
        && (!opening.intoPlace || opening.plain === true);
}

// Whether a chord may draw home's kept card before it's filled in
// (Launcher.qml's beginOpening), rather than open whole: while nothing
// may see the screen (`shared`, Shared.js's hidden), or with a card a
// share may see (`card`, keptUnderShare). One kept before a share began
// can name a waiting ask or a copy, since a shut launcher doesn't refresh
// it (5GLTPH, 2026-11-19).
function opensKept(shared, card) {
    return shared === false || keptUnderShare(card);
}

// Whether a share may see a card as it was kept, `card` as { spell, now,
// rows }: only one whose rows were made in the share's own spell, so each
// source that hides made its own hidden and has hidden since, as an
// opening made whole under the share would draw them. `spell` is the
// count of the screen's turns between shared and not as the rows were
// made (Launcher.qml's spellNow), -1 for rows made with nothing sharing,
// and `now` that count as it's asked. Every chord under a share opened
// whole, the first of them and each after: Joel's three in a call took 64
// to 74 ms to their frames, where the seven before it drew in 3 to 17
// (2026-12-11). And none of `rows` may be one made showing (its
// `shownBy`, Shared.js's made) all the same, so a source whose hiding
// turned a moment after the screen's did keeps nothing drawn. A card that
// says no spell or no rows is taken as kept before the share.
function keptUnderShare(card) {
    return keptUnseen(card) === "";
}

// Why a share may not see a card as it was kept, for the journal, or ""
// where it may (keptUnderShare). Each chord that opens whole under a
// share says which: the first of a call's is kept with nothing sharing,
// one after the screen turned says so, and a row made showing is the one
// that should never be, a source's hiding having lagged the screen's.
// Said alike they read alike, and a call's slow chords couldn't be told
// from a guard tripping at each (a council, 2026-12-11). An entry that
// is no row's object refuses the card too, since nothing says it was
// made hidden.
function keptUnseen(card) {
    if (!Number.isInteger(card?.spell) || card.spell < 0) {
        return "kept with nothing sharing, or while shut";
    }
    if (card.spell !== card.now) {
        return "kept before the screen last turned";
    }
    if (!Array.isArray(card.rows)) {
        return "saying no rows";
    }
    if (card.rows.some(row => row === null || typeof row !== "object")) {
        return "holding what is no row";
    }
    if (card.rows.some(row => (row.shownBy ?? null) !== null)) {
        return "holding a row made showing";
    }
    return "";
}

// The spell home's kept rows say once `rows` are kept: the one `kept`
// says where they are its own list ({ rows, spell }, home as it was
// kept), the one `found` says where they are the list a search last
// made ({ rows, spell }, -1 where the card was shut), and none (-1) for
// any other, which nothing stamped. Home's rows and their spell were
// written apart, so rows found while shut, as the shell warms after an
// early chord, were drawn under a share by the stamp of the rows they
// replaced (the same council). The lists are told by which they are,
// not by what they hold, since two alike may be made a share apart.
function spellKept(rows, kept, found) {
    if (rows === kept?.rows) {
        return kept.spell;
    }
    return rows === found?.rows ? found.spell : -1;
}

// Every row a kept card draws, for keptUnderShare: those it lists
// (`matches`), and of each step it holds (`held`) the step's own row,
// whose name its crumb draws, and the rows held under it.
function keptRows(held, matches) {
    return (matches ?? []).concat(...(held ?? [])
        .map(step => [step?.row].concat(step?.rows ?? [])));
}

// Why a chord into a place can't draw it as kept, and so opens it whole,
// or "" where it can: none kept yet, home not held, the card still
// parting, or the window under it not the one it was kept over. Three of
// Joel's openings into Agents from an ask, not a chord, opened whole in 148
// to 160 ms, against 13 to 35 for one drawn as kept, and nothing said why
// (2026-12-02, 18:50).
function keptRefused(place) {
    if (!place.kept) {
        return "none was kept";
    }
    if (!place.homeHeld) {
        return "home wasn't held";
    }
    if (place.parting !== "") {
        return `the card was still ${place.parting}`;
    }
    if (place.under !== place.underNow) {
        return "the window under it wasn't the one it was kept over";
    }
    return "";
}

// A place as it was kept over what's under the launcher now (`under`,
// Launcher.qml's keptUnder): the one kept over that (`over`, each by what
// was under it), else the one kept `last`, which keptRefused refuses
// where it was kept over another. Kept once by its chord's name, a place
// whose rows follow the window under it held the last window's alone:
// Shortcuts over a terminal, then a browser, then the terminal again
// opened whole each time. Read by its own keys, since what a source says
// is under it could name a member every object has.
function keptOver(last, over, under) {
    return Object.keys(over ?? {}).includes(under) ? over[under] : last;
}

// The places kept over each window (`over`) with one more (`entry`, kept
// over `under`), the newest last and only the `most` newest, since each
// holds its rows.
function keptOverWith(over, under, entry, most) {
    const rest = Object.entries(over ?? {}).filter(([name]) => name !== under);
    const next = {};
    for (const [name, one] of rest.concat([[under, entry]]).slice(-most)) {
        next[name] = one;
    }
    return next;
}

// What a place is kept ahead over as the shell warms, of `each` it could
// be (`{ under }`, what its rows follow of a window, Launcher.qml's
// oversToWarm): one for each `under`, standing where its last does, so
// the window in front, given last, is kept last and is the newest; and
// only the `most` last, as only so many are kept.
function oversWarmed(each, most) {
    const last = new Map(each.map((one, at) => [one.under, at]));
    return each.filter((one, at) => last.get(one.under) === at).slice(-most);
}

// What a place is kept ahead over, of the `windows` open as the shell
// warms, the bare desktop (null) and the window in `front`, each said by
// what the place's rows follow of it (`under`, of a window). The front's
// is given last, so it's the newest kept, the bare desktop's before it
// and every other before those, so the two surest to be pressed over are
// kept whatever else is open: given first, the bare desktop was the
// first the cap left out.
function oversAhead(windows, front, under, most) {
    const each = windows.concat([null], front === null ? [] : [front])
        .map(window => ({ window, under: under(window) }));
    return oversWarmed(each, most);
}

// How a chord into a kept place lists it as it's drawn (Launcher.qml's
// intoKept), or "" to open it whole: "source" by its source as it stands,
// for one whose source lists it so (`listed`, Windows'); "asItStands" for
// a plain place asked to list now (`asNow`, a margin mark into On);
// "led" as a source leads to it, for one asked for by name (`named`) or
// led to (`led`, Super+N's). Each of those makes its rows now, each
// source hiding its own under a share. Otherwise "kept", its rows as
// they were kept, while nothing may see the screen (`shared`,
// Shared.js's hidden) or where they were kept in the share's own spell
// (`card`, keptUnderShare). Kept before the share began they're never
// drawn under it, since a shut launcher never makes them again: Super+V's
// would show a copy, Super+O's or For You's a waiting ask.
function keptPlaceListed(place) {
    if (place.listed === true) {
        return "source";
    }
    if (place.asNow === true) {
        return "asItStands";
    }
    if (place.named === true || place.led === true) {
        return "led";
    }
    return opensKept(place.shared, place.card) ? "kept" : "";
}

// Which of the places a source leads to have their rows laid in the shut
// card now, ahead of their first opening (Launcher.qml's layLedAhead):
// each kept and not yet laid since the shell started (`places`, each `{
// name, kept, laid }`), once the shell has warmed (`warmed`) and while
// the card is shut with home held (`shut`, `homeHeld`), since laying them
// takes the card from home for a turn. `later` says to ask again once
// it's shut, with some still to lay and the card not theirs to take, or
// with the shell still warming, when none is kept yet to be owed: a
// notice come then would otherwise be asked for once, owe nothing, and
// never be laid. Two shells' first Super+N onto the notices on screen
// laid their rows in 19 and 13 ms, 36 and 51 to the frame, where the five
// other openings onto them laid theirs in 3 to 7 and took 17 to 25, a
// third shell's first among them, which had opened On ten times before
// it (Joel's journal, 2026-12-03 16:21 to 2026-12-04 12:05).
function laidAhead(card) {
    const yet = card.places.filter(place => place.kept && !place.laid).map(place => place.name);
    const free = card.warmed && card.shut && card.homeHeld;
    return { lay: free ? yet : [], later: !free && (yet.length > 0 || !card.warmed) };
}

// What puts a laying off, for the journal, since a first Super+N that
// still lays its rows late has no laying said before it and each cause
// wants another fix: "" when nothing does. A card that isn't shut is up
// for Joel (`up`), being drawn ahead by the shell with nobody looking
// (`drawnAhead`), or on its way down.
function laidAheadWaits(card) {
    if (!card.warmed) {
        return "the shell is still warming";
    }
    if (!card.shut && card.up) {
        return "the card is up";
    }
    if (!card.shut) {
        return card.drawnAhead ? "the card is being drawn ahead" : "the card hasn't fallen clear";
    }
    return card.homeHeld ? "" : "home isn't held";
}

// Whether every led place is laid since the shell started, when what
// comes or is told owes no try: the notices' source tells on each word
// from its daemon for as long as the shell runs, and each try woke the
// shell half a second on to lay nothing.
function ledAllLaid(places) {
    return places.every(place => place.laid === true);
}

// What an ask for a try does, given whether one is owed (`due`), whether
// one is waited for (`running`) and when that one was first asked
// (`askedAt`): whether it starts the half second afresh, and the first
// ask's time to keep. It starts it only within `LED_LATEST` ms of the
// first ask the waiting try answers, so a run of notices closer together
// than the half second, a chat program catching up after a resume, is
// laid within that of its first and not when it goes quiet, which is
// when Super+N is likeliest pressed. An ask with no try waiting is a
// first one.
const LED_LATEST = 2000;

function ledAsk(ask, now) {
    if (!ask.due) {
        return { askedAt: ask.askedAt, restarts: false };
    }
    const askedAt = ask.running ? ask.askedAt : now;
    return { askedAt, restarts: now - askedAt < LED_LATEST };
}

// Whether what a led place lists holds a notice's row, which is what it's
// laid ahead for and what marks it laid. Desktop always lists its History,
// so a place laid for any row would be laid once with that alone as the
// shell started, and no notice come after it laid before its opening.
function holdsNotice(rows) {
    return rows.some(row => row.notice !== undefined);
}

// What a share begun as an opening shows what it kept does (Launcher.qml's
// sharedMidOpening): "fill" fills it in at once, while it's yet to be
// (`unfilled`), and "find" finds home at once, while it's yet to be found
// after the fill (`finding`), so rows kept from before the share go as it
// begins, not as niri presents the kept frame, up to half a second on;
// "" leaves it be, with nothing under way or nothing that may see the
// screen (`shared`, Shared.js's hidden). Each source hides its own rows.
function sharedMidOpening(opening) {
    if (opensKept(opening.shared)) {
        return "";
    }
    if (opening.unfilled === true) {
        return "fill";
    }
    return opening.finding === true ? "find" : "";
}

// Whether that slice, or a key, a click, a chord, a walk or a share run before it,
// searches home again rather than only joining: only where the open would
// have found home, or the place its fill left unsearched (`place`), and
// never for a chord or a walk, which steps away from it at once, or once a
// step taken past where it opened (`held`) or a word typed has found its own.
function findsAgain(by, stands) {
    return (stands.home || stands.place === true) && by !== "chord" && by !== "walk"
        && stands.held === 0 && stands.typed === "";
}

// How a kept opening's sources woke: the longest slice, and the longest
// any waited after the one before ended, or the first after the fill.
// Each is `{ from, took }`, in ms from the fill's end. Home found again
// after the fill, `found`, or null where it was found inside it, is one
// slice more before the sources' first, so its time is counted as a
// slice's and never read as the first's wait (H6EDLC, 2026-11-18).
function wakeTimes(found, slices) {
    const timed = (found === null ? [] : [found]).concat(slices);
    const longest = timed.reduce((most, one) => Math.max(most, Math.round(one.took)), 0);
    const waited = timed.reduce((most, one, at) => Math.max(most, at === 0 ? one.from
        : one.from - timed[at - 1].from - timed[at - 1].took), 0);
    return { longest, waited: Math.round(waited) };
}

// Whether the slice that found home woke behind a frame or fallback of its
// own, so no source woke in it: `after` names what woke the find, the
// frame's number or its fallback's turn, and each slice carries its own.
// One with no name to compare says nothing, so it's never vouched for.
function foundAlone(after, slices) {
    const named = one => one !== null && one !== undefined;
    return named(after) && slices.every(one => named(one.after) && one.after !== after);
}
